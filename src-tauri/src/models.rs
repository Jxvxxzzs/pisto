use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Account {
    pub id: i64,
    pub name: String,
    pub kind: String,
    pub currency: String,
    pub initial_balance_cents: i64,
    pub color: String,
    pub archived: bool,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AccountRow {
    #[serde(flatten)]
    pub account: Account,
    pub balance_cents: i64,
    pub balance_base_cents: i64,
    pub txn_count: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Category {
    pub id: i64,
    pub name: String,
    pub kind: String,
    pub color: String,
    pub icon: String,
    pub archived: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CategorySpend {
    pub category_id: Option<i64>,
    pub name: String,
    pub color: String,
    pub total_cents: i64,
    pub pct: f64,
    pub count: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TxnRow {
    pub id: i64,
    pub account_id: i64,
    pub account_name: String,
    pub account_currency: String,
    pub category_id: Option<i64>,
    pub category_name: Option<String>,
    pub category_color: Option<String>,
    pub category_icon: Option<String>,
    pub kind: String,
    pub amount_cents: i64,
    pub rate: f64,
    pub amount_base_cents: i64,
    pub note: String,
    pub occurred_on: String,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TxnRaw {
    pub id: i64,
    pub account_id: i64,
    pub category_id: Option<i64>,
    pub kind: String,
    pub amount_cents: i64,
    pub rate: f64,
    pub amount_base_cents: i64,
    pub note: String,
    pub occurred_on: String,
    pub created_at: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct TxnInput {
    pub account_id: i64,
    pub category_id: Option<i64>,
    pub kind: String,
    pub amount_cents: i64,
    pub rate: Option<f64>,
    pub note: Option<String>,
    pub occurred_on: String,
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct TxnFilter {
    pub month: Option<String>,
    pub account_id: Option<i64>,
    pub category_id: Option<i64>,
    pub kind: Option<String>,
    pub search: Option<String>,
    pub limit: Option<i64>,
    pub offset: Option<i64>,
}

#[derive(Debug, Clone, Serialize)]
pub struct TxnList {
    pub rows: Vec<TxnRow>,
    pub income_cents: i64,
    pub expense_cents: i64,
    pub total: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BudgetRow {
    pub category_id: i64,
    pub category_name: String,
    pub category_color: String,
    pub category_icon: String,
    pub limit_cents: i64,
    pub spent_cents: i64,
    pub remaining_cents: i64,
    pub pct: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BudgetRaw {
    pub id: i64,
    pub month: String,
    pub category_id: i64,
    pub limit_cents: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Goal {
    pub id: i64,
    pub name: String,
    pub target_cents: i64,
    pub saved_cents: i64,
    pub deadline: Option<String>,
    pub color: String,
    pub created_at: String,
    pub archived: bool,
    pub pct: f64,
}

#[derive(Debug, Clone, Deserialize)]
pub struct GoalInput {
    pub name: String,
    pub target_cents: i64,
    pub deadline: Option<String>,
    pub color: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Rate {
    pub currency: String,
    pub rate: f64,
}

#[derive(Debug, Clone, Serialize)]
pub struct DayPoint {
    pub day: String,
    pub expense_cents: i64,
}

#[derive(Debug, Clone, Serialize)]
pub struct MonthPoint {
    pub month: String,
    pub income_cents: i64,
    pub expense_cents: i64,
}

#[derive(Debug, Clone, Serialize)]
pub struct Dashboard {
    pub month: String,
    pub base_currency: String,
    pub today: String,
    pub income_cents: i64,
    pub expense_cents: i64,
    pub net_cents: i64,
    pub prev_income_cents: i64,
    pub prev_expense_cents: i64,
    pub txn_count: i64,
    pub budgeted_cents: i64,
    pub budget_spent_cents: i64,
    pub safe_to_spend_cents: i64,
    pub daily_average_cents: i64,
    pub projected_cents: i64,
    pub budgets: Vec<BudgetRow>,
    pub categories: Vec<CategorySpend>,
    pub recent: Vec<TxnRow>,
    pub daily: Vec<DayPoint>,
    pub goals_saved_cents: i64,
    pub goals_target_cents: i64,
}

#[derive(Debug, Clone, Serialize)]
pub struct Bootstrap {
    pub settings: std::collections::BTreeMap<String, String>,
    pub accounts: Vec<AccountRow>,
    pub categories: Vec<Category>,
    pub rates: Vec<Rate>,
}

#[derive(Debug, Clone, Serialize)]
pub struct ImportSummary {
    pub filas: i64,
    pub insertados: i64,
    pub duplicados: i64,
    pub invalidos: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Backup {
    pub app: String,
    pub version: u32,
    pub exported_at: String,
    pub settings: std::collections::BTreeMap<String, String>,
    pub accounts: Vec<Account>,
    pub categories: Vec<Category>,
    pub transactions: Vec<TxnRaw>,
    pub budgets: Vec<BudgetRaw>,
    pub goals: Vec<Goal>,
    pub rates: Vec<Rate>,
}
