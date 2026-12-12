use crate::db;
use crate::error::AppError;
use crate::models::*;
use crate::Db;
use serde::{Deserialize, Serialize};
use tauri::State;

#[derive(Debug, Clone, Deserialize)]
pub struct AccountInput {
    pub name: String,
    pub kind: String,
    pub currency: String,
    pub initial_balance_cents: i64,
    pub color: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct Report {
    pub month: String,
    pub base_currency: String,
    pub income_cents: i64,
    pub expense_cents: i64,
    pub categories: Vec<CategorySpend>,
    pub trend: Vec<MonthPoint>,
}

#[tauri::command]
pub fn bootstrap(state: State<'_, Db>) -> Result<Bootstrap, AppError> {
    let conn = state.conn.lock().map_err(poisoned)?;
    db::bootstrap(&conn)
}

#[tauri::command]
pub fn dashboard(state: State<'_, Db>, month: String) -> Result<Dashboard, AppError> {
    let conn = state.conn.lock().map_err(poisoned)?;
    db::dashboard(&conn, &month)
}

#[tauri::command]
pub fn report(state: State<'_, Db>, month: String, months: Option<i64>) -> Result<Report, AppError> {
    let conn = state.conn.lock().map_err(poisoned)?;
    let (start, end) = db::month_bounds(&month)?;
    let (income, expense): (i64, i64) = conn.query_row(
        "SELECT
           COALESCE(SUM(CASE WHEN kind = 'income' THEN amount_base_cents ELSE 0 END), 0),
           COALESCE(SUM(CASE WHEN kind = 'expense' THEN amount_base_cents ELSE 0 END), 0)
         FROM transactions WHERE occurred_on >= ?1 AND occurred_on < ?2",
        rusqlite::params![start, end],
        |r| Ok((r.get(0)?, r.get(1)?)),
    )?;
    Ok(Report {
        month: month.clone(),
        base_currency: db::get_setting(&conn, "base_currency", "USD"),
        income_cents: income,
        expense_cents: expense,
        categories: db::month_category_spend(&conn, &month)?,
        trend: db::trend(&conn, &month, months.unwrap_or(6))?,
    })
}

#[tauri::command]
pub fn list_transactions(state: State<'_, Db>, filter: TxnFilter) -> Result<TxnList, AppError> {
    let conn = state.conn.lock().map_err(poisoned)?;
    db::list_transactions(&conn, &filter)
}

#[tauri::command]
pub fn create_transaction(state: State<'_, Db>, input: TxnInput) -> Result<TxnRow, AppError> {
    let conn = state.conn.lock().map_err(poisoned)?;
    db::create_transaction(&conn, &input)
}

#[tauri::command]
pub fn update_transaction(
    state: State<'_, Db>,
    id: i64,
    input: TxnInput,
) -> Result<TxnRow, AppError> {
    let conn = state.conn.lock().map_err(poisoned)?;
    db::update_transaction(&conn, id, &input)
}

#[tauri::command]
pub fn delete_transaction(state: State<'_, Db>, id: i64) -> Result<(), AppError> {
    let conn = state.conn.lock().map_err(poisoned)?;
    db::delete_transaction(&conn, id)
}

#[tauri::command]
pub fn list_accounts(state: State<'_, Db>) -> Result<Vec<AccountRow>, AppError> {
    let conn = state.conn.lock().map_err(poisoned)?;
    db::list_accounts(&conn)
}

#[tauri::command]
pub fn create_account(state: State<'_, Db>, input: AccountInput) -> Result<AccountRow, AppError> {
    let conn = state.conn.lock().map_err(poisoned)?;
    db::create_account(
        &conn,
        &input.name,
        &input.kind,
        &input.currency,
        input.initial_balance_cents,
        input.color.as_deref().unwrap_or("#2b3a8f"),
    )
}

#[tauri::command]
pub fn update_account(
    state: State<'_, Db>,
    id: i64,
    input: AccountInput,
) -> Result<AccountRow, AppError> {
    let conn = state.conn.lock().map_err(poisoned)?;
    db::update_account(
        &conn,
        id,
        &input.name,
        &input.kind,
        &input.currency,
        input.initial_balance_cents,
        input.color.as_deref().unwrap_or("#2b3a8f"),
    )
}

#[tauri::command]
pub fn delete_account(state: State<'_, Db>, id: i64) -> Result<(), AppError> {
    let conn = state.conn.lock().map_err(poisoned)?;
    db::delete_account(&conn, id)
}

#[tauri::command]
pub fn list_categories(state: State<'_, Db>) -> Result<Vec<Category>, AppError> {
    let conn = state.conn.lock().map_err(poisoned)?;
    db::list_categories(&conn)
}

#[tauri::command]
pub fn create_category(
    state: State<'_, Db>,
    name: String,
    kind: String,
    color: String,
    icon: String,
) -> Result<Category, AppError> {
    let conn = state.conn.lock().map_err(poisoned)?;
    db::create_category(&conn, &name, &kind, &color, &icon)
}

#[tauri::command]
pub fn delete_category(state: State<'_, Db>, id: i64) -> Result<(), AppError> {
    let conn = state.conn.lock().map_err(poisoned)?;
    db::delete_category(&conn, id)
}

#[tauri::command]
pub fn list_budgets(state: State<'_, Db>, month: String) -> Result<Vec<BudgetRow>, AppError> {
    let conn = state.conn.lock().map_err(poisoned)?;
    db::list_budgets(&conn, &month)
}

#[tauri::command]
pub fn set_budget(
    state: State<'_, Db>,
    month: String,
    category_id: i64,
    limit_cents: i64,
) -> Result<(), AppError> {
    let conn = state.conn.lock().map_err(poisoned)?;
    db::set_budget(&conn, &month, category_id, limit_cents)
}

#[tauri::command]
pub fn copy_budgets(state: State<'_, Db>, from: String, to: String) -> Result<usize, AppError> {
    let conn = state.conn.lock().map_err(poisoned)?;
    db::copy_budgets(&conn, &from, &to)
}

#[tauri::command]
pub fn list_goals(state: State<'_, Db>) -> Result<Vec<Goal>, AppError> {
    let conn = state.conn.lock().map_err(poisoned)?;
    db::list_goals(&conn)
}

#[tauri::command]
pub fn create_goal(state: State<'_, Db>, input: GoalInput) -> Result<Goal, AppError> {
    let conn = state.conn.lock().map_err(poisoned)?;
    db::create_goal(&conn, &input)
}

#[tauri::command]
pub fn contribute_goal(state: State<'_, Db>, id: i64, delta_cents: i64) -> Result<Goal, AppError> {
    let conn = state.conn.lock().map_err(poisoned)?;
    db::contribute_goal(&conn, id, delta_cents)
}

#[tauri::command]
pub fn delete_goal(state: State<'_, Db>, id: i64) -> Result<(), AppError> {
    let conn = state.conn.lock().map_err(poisoned)?;
    db::delete_goal(&conn, id)
}

#[tauri::command]
pub fn list_rates(state: State<'_, Db>) -> Result<Vec<Rate>, AppError> {
    let conn = state.conn.lock().map_err(poisoned)?;
    db::list_rates(&conn)
}

#[tauri::command]
pub fn set_rate(state: State<'_, Db>, currency: String, rate: f64) -> Result<(), AppError> {
    let conn = state.conn.lock().map_err(poisoned)?;
    db::set_rate(&conn, &currency, rate)
}

#[tauri::command]
pub fn get_settings(
    state: State<'_, Db>,
) -> Result<std::collections::BTreeMap<String, String>, AppError> {
    let conn = state.conn.lock().map_err(poisoned)?;
    db::get_settings(&conn)
}

#[tauri::command]
pub fn set_setting(state: State<'_, Db>, key: String, value: String) -> Result<(), AppError> {
    let conn = state.conn.lock().map_err(poisoned)?;
    db::set_setting(&conn, &key, &value)
}

#[tauri::command]
pub fn export_csv(state: State<'_, Db>, path: String, month: Option<String>) -> Result<String, AppError> {
    let conn = state.conn.lock().map_err(poisoned)?;
    let csv = db::csv_export(&conn, month.as_deref())?;
    std::fs::write(&path, csv)?;
    Ok(path)
}

#[tauri::command]
pub fn importar_recibos(
    state: State<'_, Db>,
    path: String,
    account_id: i64,
) -> Result<ImportSummary, AppError> {
    let conn = state.conn.lock().map_err(poisoned)?;
    db::importar_recibos(&conn, &path, account_id)
}

#[tauri::command]
pub fn backup_save(state: State<'_, Db>, path: String) -> Result<String, AppError> {
    let conn = state.conn.lock().map_err(poisoned)?;
    let json = db::backup_json(&conn)?;
    std::fs::write(&path, json)?;
    Ok(path)
}

#[tauri::command]
pub fn backup_load(state: State<'_, Db>, path: String) -> Result<(), AppError> {
    let json = std::fs::read_to_string(&path)?;
    let mut conn = state.conn.lock().map_err(poisoned)?;
    db::restore_backup(&mut conn, &json)
}

#[tauri::command]
pub fn db_path(state: State<'_, Db>) -> String {
    state.path.display().to_string()
}

fn poisoned(_: std::sync::PoisonError<std::sync::MutexGuard<'_, rusqlite::Connection>>) -> AppError {
    AppError::msg("La base de datos está ocupada, intenta de nuevo")
}
