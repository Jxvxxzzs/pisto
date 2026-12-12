use crate::error::AppError;
use crate::models::*;
use chrono::{Datelike, Local, NaiveDate};
use rusqlite::types::Value;
use rusqlite::{Connection, OptionalExtension, Row, params, params_from_iter};
use std::collections::BTreeMap;
use std::path::Path;

const SCHEMA: &str = r#"
PRAGMA foreign_keys = ON;

CREATE TABLE IF NOT EXISTS settings (
  key TEXT PRIMARY KEY,
  value TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS accounts (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  name TEXT NOT NULL,
  kind TEXT NOT NULL DEFAULT 'cash',
  currency TEXT NOT NULL DEFAULT 'USD',
  initial_balance_cents INTEGER NOT NULL DEFAULT 0,
  color TEXT NOT NULL DEFAULT '#2b3a8f',
  archived INTEGER NOT NULL DEFAULT 0,
  created_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS categories (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  name TEXT NOT NULL,
  kind TEXT NOT NULL CHECK(kind IN ('expense','income')),
  color TEXT NOT NULL DEFAULT '#6b7280',
  icon TEXT NOT NULL DEFAULT 'dot',
  archived INTEGER NOT NULL DEFAULT 0,
  UNIQUE(name, kind)
);

CREATE TABLE IF NOT EXISTS transactions (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  account_id INTEGER NOT NULL REFERENCES accounts(id) ON DELETE CASCADE,
  category_id INTEGER REFERENCES categories(id) ON DELETE SET NULL,
  kind TEXT NOT NULL CHECK(kind IN ('expense','income')),
  amount_cents INTEGER NOT NULL CHECK(amount_cents > 0),
  rate REAL NOT NULL DEFAULT 1.0,
  amount_base_cents INTEGER NOT NULL,
  note TEXT NOT NULL DEFAULT '',
  occurred_on TEXT NOT NULL,
  created_at TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS idx_tx_date ON transactions(occurred_on);
CREATE INDEX IF NOT EXISTS idx_tx_account ON transactions(account_id);
CREATE INDEX IF NOT EXISTS idx_tx_category ON transactions(category_id);

CREATE TABLE IF NOT EXISTS budgets (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  month TEXT NOT NULL,
  category_id INTEGER NOT NULL REFERENCES categories(id) ON DELETE CASCADE,
  limit_cents INTEGER NOT NULL CHECK(limit_cents >= 0),
  UNIQUE(month, category_id)
);

CREATE TABLE IF NOT EXISTS goals (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  name TEXT NOT NULL,
  target_cents INTEGER NOT NULL CHECK(target_cents > 0),
  saved_cents INTEGER NOT NULL DEFAULT 0,
  deadline TEXT,
  color TEXT NOT NULL DEFAULT '#b4762a',
  created_at TEXT NOT NULL,
  archived INTEGER NOT NULL DEFAULT 0
);

CREATE TABLE IF NOT EXISTS rates (
  currency TEXT PRIMARY KEY,
  rate REAL NOT NULL
);
"#;

const SEED_CATEGORIES: &[(&str, &str, &str, &str)] = &[
    ("Comida", "expense", "#c2410c", "food"),
    ("Transporte", "expense", "#0e7490", "bus"),
    ("Hogar", "expense", "#4d7c0f", "home"),
    ("Servicios", "expense", "#7c3aed", "bolt"),
    ("Salud", "expense", "#be123c", "heart"),
    ("Ocio", "expense", "#b45309", "sparkles"),
    ("Educación", "expense", "#1d4ed8", "book"),
    ("Ropa", "expense", "#a21caf", "shirt"),
    ("Mascotas", "expense", "#15803d", "paw"),
    ("Otros", "expense", "#6b7280", "dot"),
    ("Salario", "income", "#15803d", "wallet"),
    ("Negocio", "income", "#0e7490", "briefcase"),
    ("Remesas", "income", "#b45309", "coins"),
    ("Regalos", "income", "#a21caf", "gift"),
    ("Otros ingresos", "income", "#6b7280", "dot"),
];

const SEED_RATES: &[(&str, f64)] = &[
    ("USD", 1.0),
    ("EUR", 1.08),
    ("MXN", 0.058),
    ("GTQ", 0.130),
    ("HNL", 0.040),
    ("NIO", 0.027),
    ("CRC", 0.0019),
    ("COP", 0.00025),
    ("PEN", 0.270),
    ("DOP", 0.017),
    ("BRL", 0.190),
    ("ARS", 0.0010),
    ("CLP", 0.00105),
];

pub fn today() -> String {
    Local::now().format("%Y-%m-%d").to_string()
}

pub fn current_month() -> String {
    Local::now().format("%Y-%m").to_string()
}

pub fn month_bounds(month: &str) -> Result<(String, String), AppError> {
    let start = NaiveDate::parse_from_str(&format!("{month}-01"), "%Y-%m-%d")
        .map_err(|_| AppError::msg("Mes inválido, usa el formato AAAA-MM"))?;
    let next = if start.month() == 12 {
        NaiveDate::from_ymd_opt(start.year() + 1, 1, 1)
    } else {
        NaiveDate::from_ymd_opt(start.year(), start.month() + 1, 1)
    }
    .ok_or_else(|| AppError::msg("Mes fuera de rango"))?;
    Ok((
        start.format("%Y-%m-%d").to_string(),
        next.format("%Y-%m-%d").to_string(),
    ))
}

pub fn shift_month(month: &str, delta: i32) -> String {
    let start = NaiveDate::parse_from_str(&format!("{month}-01"), "%Y-%m-%d")
        .unwrap_or_else(|_| Local::now().date_naive());
    let total = start.year() * 12 + start.month0() as i32 + delta;
    let year = total.div_euclid(12);
    let m = total.rem_euclid(12) + 1;
    format!("{year:04}-{m:02}")
}

fn round_rate(amount_cents: i64, rate: f64) -> i64 {
    (amount_cents as f64 * rate).round() as i64
}

fn flag(v: i64) -> bool {
    v != 0
}

pub fn open(path: &Path) -> Result<Connection, AppError> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let conn = Connection::open(path)?;
    conn.pragma_update(None, "journal_mode", "WAL")?;
    conn.pragma_update(None, "synchronous", "NORMAL")?;
    conn.pragma_update(None, "foreign_keys", "ON")?;
    migrate(&conn)?;
    Ok(conn)
}

pub fn migrate(conn: &Connection) -> Result<(), AppError> {
    conn.execute_batch(SCHEMA)?;
    seed(conn)?;
    Ok(())
}

fn seed(conn: &Connection) -> Result<(), AppError> {
    let defaults = [
        ("base_currency", "USD"),
        ("locale", "es-SV"),
        ("onboarded", "0"),
        ("theme", "light"),
        ("month_start_day", "1"),
    ];
    for (k, v) in defaults {
        conn.execute(
            "INSERT OR IGNORE INTO settings(key, value) VALUES (?1, ?2)",
            params![k, v],
        )?;
    }

    let cats: i64 = conn.query_row("SELECT COUNT(*) FROM categories", [], |r| r.get(0))?;
    if cats == 0 {
        for (name, kind, color, icon) in SEED_CATEGORIES {
            conn.execute(
                "INSERT INTO categories(name, kind, color, icon) VALUES (?1, ?2, ?3, ?4)",
                params![name, kind, color, icon],
            )?;
        }
    }

    let accounts: i64 = conn.query_row("SELECT COUNT(*) FROM accounts", [], |r| r.get(0))?;
    if accounts == 0 {
        conn.execute(
            "INSERT INTO accounts(name, kind, currency, initial_balance_cents, color, created_at)
             VALUES ('Efectivo', 'cash', 'USD', 0, '#2b3a8f', ?1)",
            params![today()],
        )?;
    }

    for (currency, rate) in SEED_RATES {
        conn.execute(
            "INSERT OR IGNORE INTO rates(currency, rate) VALUES (?1, ?2)",
            params![currency, rate],
        )?;
    }
    Ok(())
}

// ---------------------------------------------------------------- settings

pub fn get_settings(conn: &Connection) -> Result<BTreeMap<String, String>, AppError> {
    let mut stmt = conn.prepare("SELECT key, value FROM settings ORDER BY key")?;
    let rows = stmt.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)))?;
    let mut map = BTreeMap::new();
    for row in rows {
        let (k, v) = row?;
        map.insert(k, v);
    }
    Ok(map)
}

pub fn get_setting(conn: &Connection, key: &str, fallback: &str) -> String {
    conn.query_row(
        "SELECT value FROM settings WHERE key = ?1",
        params![key],
        |r| r.get::<_, String>(0),
    )
    .optional()
    .ok()
    .flatten()
    .unwrap_or_else(|| fallback.to_string())
}

pub fn set_setting(conn: &Connection, key: &str, value: &str) -> Result<(), AppError> {
    conn.execute(
        "INSERT INTO settings(key, value) VALUES (?1, ?2)
         ON CONFLICT(key) DO UPDATE SET value = excluded.value",
        params![key, value],
    )?;
    Ok(())
}

// ---------------------------------------------------------------- rates

pub fn list_rates(conn: &Connection) -> Result<Vec<Rate>, AppError> {
    let mut stmt = conn.prepare("SELECT currency, rate FROM rates ORDER BY currency")?;
    let rows = stmt.query_map([], |r| {
        Ok(Rate {
            currency: r.get(0)?,
            rate: r.get(1)?,
        })
    })?;
    let mut out = Vec::new();
    for row in rows {
        out.push(row?);
    }
    Ok(out)
}

pub fn rate_for(conn: &Connection, currency: &str) -> Result<f64, AppError> {
    let rate = conn
        .query_row(
            "SELECT rate FROM rates WHERE currency = ?1",
            params![currency],
            |r| r.get::<_, f64>(0),
        )
        .optional()?;
    Ok(rate.unwrap_or(1.0))
}

pub fn set_rate(conn: &Connection, currency: &str, rate: f64) -> Result<(), AppError> {
    if !(rate.is_finite() && rate > 0.0) {
        return Err(AppError::msg("La tasa debe ser un número mayor que cero"));
    }
    conn.execute(
        "INSERT INTO rates(currency, rate) VALUES (?1, ?2)
         ON CONFLICT(currency) DO UPDATE SET rate = excluded.rate",
        params![currency, rate],
    )?;
    Ok(())
}

// ---------------------------------------------------------------- accounts

fn map_account(r: &Row<'_>) -> rusqlite::Result<Account> {
    Ok(Account {
        id: r.get(0)?,
        name: r.get(1)?,
        kind: r.get(2)?,
        currency: r.get(3)?,
        initial_balance_cents: r.get(4)?,
        color: r.get(5)?,
        archived: flag(r.get(6)?),
        created_at: r.get(7)?,
    })
}

pub fn list_accounts(conn: &Connection) -> Result<Vec<AccountRow>, AppError> {
    let mut stmt = conn.prepare(
        "SELECT a.id, a.name, a.kind, a.currency, a.initial_balance_cents, a.color,
                a.archived, a.created_at,
                COALESCE((SELECT SUM(CASE WHEN t.kind = 'income' THEN t.amount_cents
                                          ELSE -t.amount_cents END)
                          FROM transactions t WHERE t.account_id = a.id), 0),
                (SELECT COUNT(*) FROM transactions t WHERE t.account_id = a.id)
         FROM accounts a
         WHERE a.archived = 0
         ORDER BY a.id",
    )?;
    let rows = stmt.query_map([], |r| {
        let account = map_account(r)?;
        let delta: i64 = r.get(8)?;
        let count: i64 = r.get(9)?;
        Ok((account, delta, count))
    })?;
    let mut out = Vec::new();
    for row in rows {
        let (account, delta, count) = row?;
        let balance = account.initial_balance_cents + delta;
        let rate = rate_for(conn, &account.currency)?;
        out.push(AccountRow {
            balance_cents: balance,
            balance_base_cents: round_rate(balance, rate),
            txn_count: count,
            account,
        });
    }
    Ok(out)
}

pub fn create_account(
    conn: &Connection,
    name: &str,
    kind: &str,
    currency: &str,
    initial_balance_cents: i64,
    color: &str,
) -> Result<AccountRow, AppError> {
    let name = name.trim();
    if name.is_empty() {
        return Err(AppError::msg("La cuenta necesita un nombre"));
    }
    conn.execute(
        "INSERT INTO accounts(name, kind, currency, initial_balance_cents, color, created_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
        params![
            name,
            kind,
            currency.trim().to_uppercase(),
            initial_balance_cents,
            color,
            today()
        ],
    )?;
    let id = conn.last_insert_rowid();
    list_accounts(conn)?
        .into_iter()
        .find(|a| a.account.id == id)
        .ok_or_else(|| AppError::msg("No se pudo leer la cuenta creada"))
}

pub fn update_account(
    conn: &Connection,
    id: i64,
    name: &str,
    kind: &str,
    currency: &str,
    initial_balance_cents: i64,
    color: &str,
) -> Result<AccountRow, AppError> {
    if name.trim().is_empty() {
        return Err(AppError::msg("La cuenta necesita un nombre"));
    }
    conn.execute(
        "UPDATE accounts SET name = ?2, kind = ?3, currency = ?4,
                initial_balance_cents = ?5, color = ?6 WHERE id = ?1",
        params![
            id,
            name.trim(),
            kind,
            currency.trim().to_uppercase(),
            initial_balance_cents,
            color
        ],
    )?;
    list_accounts(conn)?
        .into_iter()
        .find(|a| a.account.id == id)
        .ok_or_else(|| AppError::msg("Cuenta no encontrada"))
}

pub fn delete_account(conn: &Connection, id: i64) -> Result<(), AppError> {
    let rest: i64 = conn.query_row(
        "SELECT COUNT(*) FROM accounts WHERE archived = 0 AND id <> ?1",
        params![id],
        |r| r.get(0),
    )?;
    if rest == 0 {
        return Err(AppError::msg("Debe quedar al menos una cuenta"));
    }
    conn.execute("DELETE FROM accounts WHERE id = ?1", params![id])?;
    Ok(())
}

// ---------------------------------------------------------------- categories

fn map_category(r: &Row<'_>) -> rusqlite::Result<Category> {
    Ok(Category {
        id: r.get(0)?,
        name: r.get(1)?,
        kind: r.get(2)?,
        color: r.get(3)?,
        icon: r.get(4)?,
        archived: flag(r.get(5)?),
    })
}

pub fn list_categories(conn: &Connection) -> Result<Vec<Category>, AppError> {
    let mut stmt = conn.prepare(
        "SELECT id, name, kind, color, icon, archived FROM categories
         WHERE archived = 0 ORDER BY kind DESC, name",
    )?;
    let rows = stmt.query_map([], map_category)?;
    let mut out = Vec::new();
    for row in rows {
        out.push(row?);
    }
    Ok(out)
}

pub fn create_category(
    conn: &Connection,
    name: &str,
    kind: &str,
    color: &str,
    icon: &str,
) -> Result<Category, AppError> {
    if name.trim().is_empty() {
        return Err(AppError::msg("La categoría necesita un nombre"));
    }
    if kind != "expense" && kind != "income" {
        return Err(AppError::msg("Tipo de categoría inválido"));
    }
    conn.execute(
        "INSERT INTO categories(name, kind, color, icon) VALUES (?1, ?2, ?3, ?4)",
        params![name.trim(), kind, color, icon],
    )
    .map_err(|e| match e {
        rusqlite::Error::SqliteFailure(err, _)
            if err.code == rusqlite::ErrorCode::ConstraintViolation =>
        {
            AppError::msg("Ya existe una categoría con ese nombre")
        }
        other => AppError::Db(other),
    })?;
    let id = conn.last_insert_rowid();
    let cat = conn.query_row(
        "SELECT id, name, kind, color, icon, archived FROM categories WHERE id = ?1",
        params![id],
        map_category,
    )?;
    Ok(cat)
}

pub fn delete_category(conn: &Connection, id: i64) -> Result<(), AppError> {
    conn.execute("DELETE FROM categories WHERE id = ?1", params![id])?;
    Ok(())
}

// ---------------------------------------------------------------- transactions

fn map_txn(r: &Row<'_>) -> rusqlite::Result<TxnRow> {
    Ok(TxnRow {
        id: r.get(0)?,
        account_id: r.get(1)?,
        account_name: r.get(2)?,
        account_currency: r.get(3)?,
        category_id: r.get(4)?,
        category_name: r.get(5)?,
        category_color: r.get(6)?,
        category_icon: r.get(7)?,
        kind: r.get(8)?,
        amount_cents: r.get(9)?,
        rate: r.get(10)?,
        amount_base_cents: r.get(11)?,
        note: r.get(12)?,
        occurred_on: r.get(13)?,
        created_at: r.get(14)?,
    })
}

const TXN_SELECT: &str = "SELECT t.id, t.account_id, a.name, a.currency, t.category_id,
        c.name, c.color, c.icon, t.kind, t.amount_cents, t.rate, t.amount_base_cents,
        t.note, t.occurred_on, t.created_at
    FROM transactions t
    JOIN accounts a ON a.id = t.account_id
    LEFT JOIN categories c ON c.id = t.category_id";

pub fn get_txn(conn: &Connection, id: i64) -> Result<TxnRow, AppError> {
    conn.query_row(
        &format!("{TXN_SELECT} WHERE t.id = ?1"),
        params![id],
        map_txn,
    )
    .optional()?
    .ok_or_else(|| AppError::msg("Movimiento no encontrado"))
}

pub fn list_transactions(conn: &Connection, f: &TxnFilter) -> Result<TxnList, AppError> {
    let mut where_sql = String::from(" WHERE 1 = 1");
    let mut vals: Vec<Value> = Vec::new();

    if let Some(month) = f.month.as_deref().filter(|m| !m.is_empty()) {
        let (start, end) = month_bounds(month)?;
        where_sql.push_str(" AND t.occurred_on >= ? AND t.occurred_on < ?");
        vals.push(Value::Text(start));
        vals.push(Value::Text(end));
    }
    if let Some(account_id) = f.account_id {
        where_sql.push_str(" AND t.account_id = ?");
        vals.push(Value::Integer(account_id));
    }
    if let Some(category_id) = f.category_id {
        where_sql.push_str(" AND t.category_id = ?");
        vals.push(Value::Integer(category_id));
    }
    if let Some(kind) = f
        .kind
        .as_deref()
        .filter(|k| *k == "income" || *k == "expense")
    {
        where_sql.push_str(" AND t.kind = ?");
        vals.push(Value::Text(kind.to_string()));
    }
    if let Some(search) = f.search.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        where_sql.push_str(" AND (t.note LIKE ? OR c.name LIKE ? OR a.name LIKE ?)");
        let like = format!("%{search}%");
        vals.push(Value::Text(like.clone()));
        vals.push(Value::Text(like.clone()));
        vals.push(Value::Text(like));
    }

    let total: i64 = conn.query_row(
        &format!(
            "SELECT COUNT(*) FROM transactions t
             JOIN accounts a ON a.id = t.account_id
             LEFT JOIN categories c ON c.id = t.category_id{where_sql}"
        ),
        params_from_iter(vals.iter()),
        |r| r.get(0),
    )?;

    let sums: (i64, i64) = conn.query_row(
        &format!(
            "SELECT
               COALESCE(SUM(CASE WHEN t.kind = 'income' THEN t.amount_base_cents ELSE 0 END), 0),
               COALESCE(SUM(CASE WHEN t.kind = 'expense' THEN t.amount_base_cents ELSE 0 END), 0)
             FROM transactions t
             JOIN accounts a ON a.id = t.account_id
             LEFT JOIN categories c ON c.id = t.category_id{where_sql}"
        ),
        params_from_iter(vals.iter()),
        |r| Ok((r.get(0)?, r.get(1)?)),
    )?;

    // Sin límite explícito = sin paginación (lo usa la exportación CSV);
    // el frontend siempre manda un límite explícito para las vistas paginadas.
    let limit = f.limit.unwrap_or(1_000_000_000).clamp(1, 1_000_000_000);
    let offset = f.offset.unwrap_or(0).max(0);
    let mut page_vals = vals;
    page_vals.push(Value::Integer(limit));
    page_vals.push(Value::Integer(offset));

    let mut stmt = conn.prepare(&format!(
        "{TXN_SELECT}{where_sql} ORDER BY t.occurred_on DESC, t.id DESC LIMIT ? OFFSET ?"
    ))?;
    let rows = stmt.query_map(params_from_iter(page_vals.iter()), map_txn)?;
    let mut out = Vec::new();
    for row in rows {
        out.push(row?);
    }

    Ok(TxnList {
        rows: out,
        income_cents: sums.0,
        expense_cents: sums.1,
        total,
    })
}

fn validate_txn(conn: &Connection, input: &TxnInput) -> Result<(f64, String, String), AppError> {
    if input.kind != "expense" && input.kind != "income" {
        return Err(AppError::msg("Tipo de movimiento inválido"));
    }
    if input.amount_cents <= 0 {
        return Err(AppError::msg("El monto debe ser mayor que cero"));
    }
    let currency: String = conn
        .query_row(
            "SELECT currency FROM accounts WHERE id = ?1",
            params![input.account_id],
            |r| r.get(0),
        )
        .optional()?
        .ok_or_else(|| AppError::msg("La cuenta no existe"))?;
    NaiveDate::parse_from_str(&input.occurred_on, "%Y-%m-%d")
        .map_err(|_| AppError::msg("Fecha inválida"))?;
    if let Some(category_id) = input.category_id {
        let exists: i64 = conn.query_row(
            "SELECT COUNT(*) FROM categories WHERE id = ?1 AND kind = ?2",
            params![category_id, input.kind],
            |r| r.get(0),
        )?;
        if exists == 0 {
            return Err(AppError::msg(
                "La categoría no corresponde al tipo de movimiento",
            ));
        }
    }
    let rate = match input.rate {
        Some(r) if r.is_finite() && r > 0.0 => r,
        _ => rate_for(conn, &currency)?,
    };
    let note = input.note.clone().unwrap_or_default().trim().to_string();
    Ok((rate, note, currency))
}

pub fn create_transaction(conn: &Connection, input: &TxnInput) -> Result<TxnRow, AppError> {
    let (rate, note, _currency) = validate_txn(conn, input)?;
    let base = round_rate(input.amount_cents, rate);
    conn.execute(
        "INSERT INTO transactions(account_id, category_id, kind, amount_cents, rate,
                                  amount_base_cents, note, occurred_on, created_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
        params![
            input.account_id,
            input.category_id,
            input.kind,
            input.amount_cents,
            rate,
            base,
            note,
            input.occurred_on,
            today()
        ],
    )?;
    get_txn(conn, conn.last_insert_rowid())
}

pub fn update_transaction(
    conn: &Connection,
    id: i64,
    input: &TxnInput,
) -> Result<TxnRow, AppError> {
    let (rate, note, _currency) = validate_txn(conn, input)?;
    let base = round_rate(input.amount_cents, rate);
    let changed = conn.execute(
        "UPDATE transactions SET account_id = ?2, category_id = ?3, kind = ?4,
                amount_cents = ?5, rate = ?6, amount_base_cents = ?7, note = ?8,
                occurred_on = ?9 WHERE id = ?1",
        params![
            id,
            input.account_id,
            input.category_id,
            input.kind,
            input.amount_cents,
            rate,
            base,
            note,
            input.occurred_on
        ],
    )?;
    if changed == 0 {
        return Err(AppError::msg("Movimiento no encontrado"));
    }
    get_txn(conn, id)
}

pub fn delete_transaction(conn: &Connection, id: i64) -> Result<(), AppError> {
    conn.execute("DELETE FROM transactions WHERE id = ?1", params![id])?;
    Ok(())
}

// ---------------------------------------------------------------- budgets

pub fn list_budgets(conn: &Connection, month: &str) -> Result<Vec<BudgetRow>, AppError> {
    let (start, end) = month_bounds(month)?;
    let mut stmt = conn.prepare(
        "SELECT c.id, c.name, c.color, c.icon,
                COALESCE(b.limit_cents, 0),
                COALESCE((SELECT SUM(t.amount_base_cents) FROM transactions t
                          WHERE t.kind = 'expense' AND t.category_id = c.id
                            AND t.occurred_on >= ?1 AND t.occurred_on < ?2), 0)
         FROM categories c
         LEFT JOIN budgets b ON b.category_id = c.id AND b.month = ?3
         WHERE c.kind = 'expense' AND c.archived = 0
         ORDER BY c.name",
    )?;
    let rows = stmt.query_map(params![start, end, month], |r| {
        let limit: i64 = r.get(4)?;
        let spent: i64 = r.get(5)?;
        Ok(BudgetRow {
            category_id: r.get(0)?,
            category_name: r.get(1)?,
            category_color: r.get(2)?,
            category_icon: r.get(3)?,
            limit_cents: limit,
            spent_cents: spent,
            remaining_cents: limit - spent,
            pct: if limit > 0 {
                spent as f64 * 100.0 / limit as f64
            } else {
                0.0
            },
        })
    })?;
    let mut out = Vec::new();
    for row in rows {
        out.push(row?);
    }
    Ok(out)
}

pub fn set_budget(
    conn: &Connection,
    month: &str,
    category_id: i64,
    limit_cents: i64,
) -> Result<(), AppError> {
    month_bounds(month)?;
    if limit_cents < 0 {
        return Err(AppError::msg("El límite no puede ser negativo"));
    }
    if limit_cents == 0 {
        conn.execute(
            "DELETE FROM budgets WHERE month = ?1 AND category_id = ?2",
            params![month, category_id],
        )?;
    } else {
        conn.execute(
            "INSERT INTO budgets(month, category_id, limit_cents) VALUES (?1, ?2, ?3)
             ON CONFLICT(month, category_id) DO UPDATE SET limit_cents = excluded.limit_cents",
            params![month, category_id, limit_cents],
        )?;
    }
    Ok(())
}

pub fn copy_budgets(conn: &Connection, from: &str, to: &str) -> Result<usize, AppError> {
    month_bounds(from)?;
    month_bounds(to)?;
    let changed = conn.execute(
        "INSERT INTO budgets(month, category_id, limit_cents)
         SELECT ?2, category_id, limit_cents FROM budgets WHERE month = ?1
         ON CONFLICT(month, category_id) DO UPDATE SET limit_cents = excluded.limit_cents",
        params![from, to],
    )?;
    Ok(changed)
}

// ---------------------------------------------------------------- goals

fn map_goal(r: &Row<'_>) -> rusqlite::Result<Goal> {
    let target: i64 = r.get(2)?;
    let saved: i64 = r.get(3)?;
    Ok(Goal {
        id: r.get(0)?,
        name: r.get(1)?,
        target_cents: target,
        saved_cents: saved,
        deadline: r.get(4)?,
        color: r.get(5)?,
        created_at: r.get(6)?,
        archived: flag(r.get(7)?),
        pct: if target > 0 {
            saved as f64 * 100.0 / target as f64
        } else {
            0.0
        },
    })
}

pub fn list_goals(conn: &Connection) -> Result<Vec<Goal>, AppError> {
    let mut stmt = conn.prepare(
        "SELECT id, name, target_cents, saved_cents, deadline, color, created_at, archived
         FROM goals WHERE archived = 0 ORDER BY id DESC",
    )?;
    let rows = stmt.query_map([], map_goal)?;
    let mut out = Vec::new();
    for row in rows {
        out.push(row?);
    }
    Ok(out)
}

pub fn create_goal(conn: &Connection, input: &GoalInput) -> Result<Goal, AppError> {
    if input.name.trim().is_empty() {
        return Err(AppError::msg("La meta necesita un nombre"));
    }
    if input.target_cents <= 0 {
        return Err(AppError::msg("La meta debe ser mayor que cero"));
    }
    if let Some(deadline) = input.deadline.as_deref().filter(|d| !d.is_empty()) {
        NaiveDate::parse_from_str(deadline, "%Y-%m-%d")
            .map_err(|_| AppError::msg("Fecha límite inválida"))?;
    }
    conn.execute(
        "INSERT INTO goals(name, target_cents, saved_cents, deadline, color, created_at)
         VALUES (?1, ?2, 0, ?3, ?4, ?5)",
        params![
            input.name.trim(),
            input.target_cents,
            input.deadline.clone().filter(|d| !d.is_empty()),
            input.color.clone().unwrap_or_else(|| "#b4762a".into()),
            today()
        ],
    )?;
    let id = conn.last_insert_rowid();
    conn.query_row(
        "SELECT id, name, target_cents, saved_cents, deadline, color, created_at, archived
         FROM goals WHERE id = ?1",
        params![id],
        map_goal,
    )
    .map_err(AppError::from)
}

pub fn contribute_goal(conn: &Connection, id: i64, delta_cents: i64) -> Result<Goal, AppError> {
    let changed = conn.execute(
        "UPDATE goals SET saved_cents = MAX(0, saved_cents + ?2) WHERE id = ?1",
        params![id, delta_cents],
    )?;
    if changed == 0 {
        return Err(AppError::msg("Meta no encontrada"));
    }
    conn.query_row(
        "SELECT id, name, target_cents, saved_cents, deadline, color, created_at, archived
         FROM goals WHERE id = ?1",
        params![id],
        map_goal,
    )
    .map_err(AppError::from)
}

pub fn delete_goal(conn: &Connection, id: i64) -> Result<(), AppError> {
    conn.execute("DELETE FROM goals WHERE id = ?1", params![id])?;
    Ok(())
}

// ---------------------------------------------------------------- reports

pub fn month_category_spend(
    conn: &Connection,
    month: &str,
) -> Result<Vec<CategorySpend>, AppError> {
    let (start, end) = month_bounds(month)?;
    let mut stmt = conn.prepare(
        "SELECT t.category_id, COALESCE(c.name, 'Sin categoría'),
                COALESCE(c.color, '#6b7280'), SUM(t.amount_base_cents), COUNT(*)
         FROM transactions t
         LEFT JOIN categories c ON c.id = t.category_id
         WHERE t.kind = 'expense' AND t.occurred_on >= ?1 AND t.occurred_on < ?2
         GROUP BY t.category_id
         ORDER BY SUM(t.amount_base_cents) DESC",
    )?;
    let rows = stmt.query_map(params![start, end], |r| {
        Ok((
            r.get::<_, Option<i64>>(0)?,
            r.get::<_, String>(1)?,
            r.get::<_, String>(2)?,
            r.get::<_, i64>(3)?,
            r.get::<_, i64>(4)?,
        ))
    })?;
    let mut collected = Vec::new();
    let mut total = 0i64;
    for row in rows {
        let (id, name, color, sum, count) = row?;
        total += sum;
        collected.push((id, name, color, sum, count));
    }
    Ok(collected
        .into_iter()
        .map(|(id, name, color, sum, count)| CategorySpend {
            category_id: id,
            name,
            color,
            total_cents: sum,
            pct: if total > 0 {
                sum as f64 * 100.0 / total as f64
            } else {
                0.0
            },
            count,
        })
        .collect())
}

pub fn trend(conn: &Connection, end_month: &str, months: i64) -> Result<Vec<MonthPoint>, AppError> {
    let months = months.clamp(1, 36);
    let mut out = Vec::new();
    for i in (0..months).rev() {
        let month = shift_month(end_month, -(i as i32));
        let (start, end) = month_bounds(&month)?;
        let (income, expense): (i64, i64) = conn.query_row(
            "SELECT
               COALESCE(SUM(CASE WHEN kind = 'income' THEN amount_base_cents ELSE 0 END), 0),
               COALESCE(SUM(CASE WHEN kind = 'expense' THEN amount_base_cents ELSE 0 END), 0)
             FROM transactions WHERE occurred_on >= ?1 AND occurred_on < ?2",
            params![start, end],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )?;
        out.push(MonthPoint {
            month,
            income_cents: income,
            expense_cents: expense,
        });
    }
    Ok(out)
}

pub fn dashboard(conn: &Connection, month: &str) -> Result<Dashboard, AppError> {
    let (start, end) = month_bounds(month)?;
    let base_currency = get_setting(conn, "base_currency", "USD");

    let (income, expense, count): (i64, i64, i64) = conn.query_row(
        "SELECT
           COALESCE(SUM(CASE WHEN kind = 'income' THEN amount_base_cents ELSE 0 END), 0),
           COALESCE(SUM(CASE WHEN kind = 'expense' THEN amount_base_cents ELSE 0 END), 0),
           COUNT(*)
         FROM transactions WHERE occurred_on >= ?1 AND occurred_on < ?2",
        params![start, end],
        |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
    )?;

    let prev = shift_month(month, -1);
    let (pstart, pend) = month_bounds(&prev)?;
    let (prev_income, prev_expense): (i64, i64) = conn.query_row(
        "SELECT
           COALESCE(SUM(CASE WHEN kind = 'income' THEN amount_base_cents ELSE 0 END), 0),
           COALESCE(SUM(CASE WHEN kind = 'expense' THEN amount_base_cents ELSE 0 END), 0)
         FROM transactions WHERE occurred_on >= ?1 AND occurred_on < ?2",
        params![pstart, pend],
        |r| Ok((r.get(0)?, r.get(1)?)),
    )?;

    let budgets: Vec<BudgetRow> = list_budgets(conn, month)?
        .into_iter()
        .filter(|b| b.limit_cents > 0)
        .collect();
    let budgeted: i64 = budgets.iter().map(|b| b.limit_cents).sum();
    let budget_spent: i64 = budgets.iter().map(|b| b.spent_cents).sum();
    let safe = if budgeted > 0 {
        budgeted - budget_spent
    } else {
        income - expense
    };

    let mut stmt = conn.prepare(&format!(
        "{TXN_SELECT} WHERE t.occurred_on >= ?1 AND t.occurred_on < ?2
         ORDER BY t.occurred_on DESC, t.id DESC LIMIT 8"
    ))?;
    let recent: Vec<TxnRow> = stmt
        .query_map(params![start, end], map_txn)?
        .collect::<Result<Vec<_>, _>>()?;

    let start_date = NaiveDate::parse_from_str(&start, "%Y-%m-%d")
        .map_err(|_| AppError::msg("Fecha inválida"))?;
    let end_date =
        NaiveDate::parse_from_str(&end, "%Y-%m-%d").map_err(|_| AppError::msg("Fecha inválida"))?;
    let days_in_month = (end_date - start_date).num_days();

    let mut daily_map: BTreeMap<String, i64> = BTreeMap::new();
    {
        let mut stmt = conn.prepare(
            "SELECT occurred_on, SUM(amount_base_cents) FROM transactions
             WHERE kind = 'expense' AND occurred_on >= ?1 AND occurred_on < ?2
             GROUP BY occurred_on",
        )?;
        let rows = stmt.query_map(params![start, end], |r| {
            Ok((r.get::<_, String>(0)?, r.get::<_, i64>(1)?))
        })?;
        for row in rows {
            let (day, sum) = row?;
            daily_map.insert(day, sum);
        }
    }

    let mut daily = Vec::new();
    let mut cursor = start_date;
    while cursor < end_date {
        let key = cursor.format("%Y-%m-%d").to_string();
        daily.push(DayPoint {
            day: key.clone(),
            expense_cents: *daily_map.get(&key).unwrap_or(&0),
        });
        cursor += chrono::Duration::days(1);
    }

    let today_str = today();
    let elapsed_days = if month == current_month() {
        Local::now().day() as i64
    } else {
        days_in_month
    };
    let daily_average = if elapsed_days > 0 {
        expense / elapsed_days
    } else {
        0
    };
    let projected = if month == current_month() {
        daily_average * days_in_month
    } else {
        expense
    };

    let (goals_saved, goals_target): (i64, i64) = conn.query_row(
        "SELECT COALESCE(SUM(saved_cents), 0), COALESCE(SUM(target_cents), 0)
         FROM goals WHERE archived = 0",
        [],
        |r| Ok((r.get(0)?, r.get(1)?)),
    )?;

    Ok(Dashboard {
        month: month.to_string(),
        base_currency,
        today: today_str,
        income_cents: income,
        expense_cents: expense,
        net_cents: income - expense,
        prev_income_cents: prev_income,
        prev_expense_cents: prev_expense,
        txn_count: count,
        budgeted_cents: budgeted,
        budget_spent_cents: budget_spent,
        safe_to_spend_cents: safe,
        daily_average_cents: daily_average,
        projected_cents: projected,
        budgets,
        categories: month_category_spend(conn, month)?,
        recent,
        daily,
        goals_saved_cents: goals_saved,
        goals_target_cents: goals_target,
    })
}

// ---------------------------------------------------------------- export / backup

/// Importa recibos exportados por recibos-sv (CSV con `;`).
/// Cabecera esperada: fecha;comercio;NIT;tipo_doc;iva;fovial;total;...
/// Crea un gasto por fila válida en la cuenta indicada; salta duplicados
/// (misma fecha + monto + nota) y filas sin fecha o total.
pub fn importar_recibos(
    conn: &Connection,
    path: &str,
    account_id: i64,
) -> Result<ImportSummary, AppError> {
    let existe: i64 = conn.query_row(
        "SELECT COUNT(*) FROM accounts WHERE id = ?1",
        params![account_id],
        |r| r.get(0),
    )?;
    if existe == 0 {
        return Err(AppError::msg("La cuenta indicada no existe"));
    }
    let categoria: Option<i64> = conn
        .query_row(
            "SELECT id FROM categories WHERE kind = 'expense'
               AND name IN ('Otros gastos', 'Otros')
             ORDER BY CASE name WHEN 'Otros gastos' THEN 0 ELSE 1 END
             LIMIT 1",
            [],
            |r| r.get(0),
        )
        .optional()
        .unwrap_or(None);

    let mut rdr = csv::ReaderBuilder::new()
        .delimiter(b';')
        .flexible(true)
        .from_path(Path::new(path))
        .map_err(|e| AppError::msg(format!("No se pudo abrir el CSV: {e}")))?;

    let mut res = ImportSummary { filas: 0, insertados: 0, duplicados: 0, invalidos: 0 };
    for fila in rdr.records() {
        res.filas += 1;
        let Ok(rec) = fila else { res.invalidos += 1; continue };
        let get = |i: usize| rec.get(i).map(str::trim).unwrap_or("");
        let fecha = get(0);
        let comercio = get(1);
        let nit_txt = get(2);
        let total_txt = get(6);

        let Ok(fecha_norm) = NaiveDate::parse_from_str(fecha, "%Y-%m-%d") else {
            res.invalidos += 1;
            continue;
        };
        let Some(total_cents) = a_centavos(total_txt) else {
            res.invalidos += 1;
            continue;
        };
        if total_cents <= 0 {
            res.invalidos += 1;
            continue;
        }
        let note = match (comercio.is_empty(), nit_txt.is_empty()) {
            (false, false) => format!("{comercio} (recibo NIT {nit_txt})"),
            (false, true) => comercio.to_string(),
            (true, _) => "Recibo importado".to_string(),
        };

        let ya_existe: i64 = conn.query_row(
            "SELECT COUNT(*) FROM transactions
             WHERE account_id = ?1 AND kind = 'expense' AND occurred_on = ?2
               AND amount_cents = ?3 AND note = ?4",
            params![account_id, fecha_norm.format("%Y-%m-%d").to_string(), total_cents, note],
            |r| r.get(0),
        )?;
        if ya_existe > 0 {
            res.duplicados += 1;
            continue;
        }

        let input = TxnInput {
            account_id,
            category_id: categoria,
            kind: "expense".to_string(),
            amount_cents: total_cents,
            rate: None,
            note: Some(note),
            occurred_on: fecha_norm.format("%Y-%m-%d").to_string(),
        };
        create_transaction(conn, &input)?;
        res.insertados += 1;
    }
    Ok(res)
}

/// "$1,234.56" / "23.75" -> centavos i64 (formato USD de recibos-sv).
/// Rechaza cadenas con coma decimal ambigua ("23,75") para no corromper
/// montos en silencio: recibos-sv siempre emite punto decimal.
fn a_centavos(txt: &str) -> Option<i64> {
    let s: String = txt.chars().filter(|c| !c.is_whitespace()).collect();
    if !s.contains('.') && s.contains(',') {
        let after = s.rsplit(',').next().unwrap_or("");
        if after.len() <= 2 {
            return None; // probable coma decimal, no separador de miles
        }
    }
    let s = s.replace(',', "");
    if s.is_empty() {
        return None;
    }
    let v: f64 = s.trim_start_matches('$').parse().ok()?;
    if !v.is_finite() {
        return None;
    }
    Some((v * 100.0).round() as i64)
}

pub fn csv_export(conn: &Connection, month: Option<&str>) -> Result<String, AppError> {
    // Sin límite: la exportación debe incluir todos los movimientos.
    let f = TxnFilter {
        month: month.map(str::to_string),
        limit: None,
        ..Default::default()
    };
    let list = list_transactions(conn, &f)?;
    let mut writer = csv::WriterBuilder::new()
        .delimiter(b';')
        .from_writer(Vec::new());
    writer.write_record([
        "Fecha",
        "Tipo",
        "Cuenta",
        "Moneda",
        "Monto",
        "Tasa a moneda base",
        "Monto en moneda base",
        "Categoría",
        "Nota",
    ])?;
    for t in &list.rows {
        writer.write_record([
            t.occurred_on.clone(),
            if t.kind == "income" {
                "Ingreso".to_string()
            } else {
                "Gasto".to_string()
            },
            t.account_name.clone(),
            t.account_currency.clone(),
            money(t.amount_cents),
            format!("{:.4}", t.rate).replace('.', ","),
            money(t.amount_base_cents),
            t.category_name
                .clone()
                .unwrap_or_else(|| "Sin categoría".into()),
            t.note.clone(),
        ])?;
    }
    writer.flush()?;
    let bytes = writer
        .into_inner()
        .map_err(|e| AppError::msg(format!("No se pudo cerrar el CSV: {e}")))?;
    let text = String::from_utf8_lossy(&bytes).to_string();
    Ok(format!("\u{feff}{text}"))
}

fn money(cents: i64) -> String {
    format!("{:.2}", cents as f64 / 100.0).replace('.', ",")
}

pub fn backup_json(conn: &Connection) -> Result<String, AppError> {
    let mut settings = BTreeMap::new();
    for (k, v) in get_settings(conn)? {
        if k != "onboarded" {
            settings.insert(k, v);
        }
    }
    let accounts: Vec<Account> = {
        let mut stmt = conn.prepare(
            "SELECT id, name, kind, currency, initial_balance_cents, color, archived, created_at
             FROM accounts ORDER BY id",
        )?;
        stmt.query_map([], map_account)?
            .collect::<Result<Vec<_>, _>>()?
    };
    let categories = {
        let mut stmt = conn
            .prepare("SELECT id, name, kind, color, icon, archived FROM categories ORDER BY id")?;
        stmt.query_map([], map_category)?
            .collect::<Result<Vec<_>, _>>()?
    };
    let transactions = {
        let mut stmt = conn.prepare(
            "SELECT id, account_id, category_id, kind, amount_cents, rate,
                    amount_base_cents, note, occurred_on, created_at
             FROM transactions ORDER BY id",
        )?;
        stmt.query_map([], |r| {
            Ok(TxnRaw {
                id: r.get(0)?,
                account_id: r.get(1)?,
                category_id: r.get(2)?,
                kind: r.get(3)?,
                amount_cents: r.get(4)?,
                rate: r.get(5)?,
                amount_base_cents: r.get(6)?,
                note: r.get(7)?,
                occurred_on: r.get(8)?,
                created_at: r.get(9)?,
            })
        })?
        .collect::<Result<Vec<_>, _>>()?
    };
    let budgets = {
        let mut stmt =
            conn.prepare("SELECT id, month, category_id, limit_cents FROM budgets ORDER BY id")?;
        stmt.query_map([], |r| {
            Ok(BudgetRaw {
                id: r.get(0)?,
                month: r.get(1)?,
                category_id: r.get(2)?,
                limit_cents: r.get(3)?,
            })
        })?
        .collect::<Result<Vec<_>, _>>()?
    };
    let goals = list_goals(conn)?;
    let rates = list_rates(conn)?;

    let backup = Backup {
        app: "pisto".into(),
        version: 1,
        exported_at: chrono::Local::now().to_rfc3339(),
        settings,
        accounts,
        categories,
        transactions,
        budgets,
        goals,
        rates,
    };
    Ok(serde_json::to_string_pretty(&backup)?)
}

pub fn restore_backup(conn: &mut Connection, json: &str) -> Result<(), AppError> {
    let backup: Backup = serde_json::from_str(json)
        .map_err(|_| AppError::msg("El archivo no es un respaldo válido de Pisto"))?;
    if backup.app != "pisto" {
        return Err(AppError::msg("El archivo no pertenece a Pisto"));
    }
    if backup.version > 1 {
        return Err(AppError::msg("El respaldo es de una versión más nueva"));
    }
    let tx = conn.transaction()?;
    tx.execute_batch(
        "DELETE FROM budgets; DELETE FROM transactions; DELETE FROM goals;
         DELETE FROM categories; DELETE FROM accounts; DELETE FROM rates;
         DELETE FROM settings WHERE key <> 'onboarded';
         DELETE FROM sqlite_sequence;",
    )?;
    for a in &backup.accounts {
        tx.execute(
            "INSERT INTO accounts(id, name, kind, currency, initial_balance_cents, color,
                                  archived, created_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
            params![
                a.id,
                a.name,
                a.kind,
                a.currency,
                a.initial_balance_cents,
                a.color,
                a.archived as i64,
                a.created_at
            ],
        )?;
    }
    for c in &backup.categories {
        tx.execute(
            "INSERT INTO categories(id, name, kind, color, icon, archived)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![c.id, c.name, c.kind, c.color, c.icon, c.archived as i64],
        )?;
    }
    for t in &backup.transactions {
        tx.execute(
            "INSERT INTO transactions(id, account_id, category_id, kind, amount_cents, rate,
                                      amount_base_cents, note, occurred_on, created_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
            params![
                t.id,
                t.account_id,
                t.category_id,
                t.kind,
                t.amount_cents,
                t.rate,
                t.amount_base_cents,
                t.note,
                t.occurred_on,
                t.created_at
            ],
        )?;
    }
    for b in &backup.budgets {
        tx.execute(
            "INSERT INTO budgets(id, month, category_id, limit_cents) VALUES (?1, ?2, ?3, ?4)",
            params![b.id, b.month, b.category_id, b.limit_cents],
        )?;
    }
    for g in &backup.goals {
        tx.execute(
            "INSERT INTO goals(id, name, target_cents, saved_cents, deadline, color,
                               created_at, archived)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
            params![
                g.id,
                g.name,
                g.target_cents,
                g.saved_cents,
                g.deadline,
                g.color,
                g.created_at,
                g.archived as i64
            ],
        )?;
    }
    for r in &backup.rates {
        tx.execute(
            "INSERT INTO rates(currency, rate) VALUES (?1, ?2)",
            params![r.currency, r.rate],
        )?;
    }
    for (k, v) in &backup.settings {
        tx.execute(
            "INSERT INTO settings(key, value) VALUES (?1, ?2)
             ON CONFLICT(key) DO UPDATE SET value = excluded.value",
            params![k, v],
        )?;
    }
    tx.execute(
        "UPDATE settings SET value = '1' WHERE key = 'onboarded'",
        [],
    )?;
    tx.commit()?;
    seed(conn)?;
    Ok(())
}

pub fn bootstrap(conn: &Connection) -> Result<Bootstrap, AppError> {
    Ok(Bootstrap {
        settings: get_settings(conn)?,
        accounts: list_accounts(conn)?,
        categories: list_categories(conn)?,
        rates: list_rates(conn)?,
    })
}

#[cfg(test)]
mod import_tests {
    use super::*;

    #[test]
    fn importador_recibos_inserta_duplica_y_descarta() {
        let conn = Connection::open_in_memory().unwrap();
        migrate(&conn).unwrap();
        let acc = create_account(&conn, "Efectivo", "cash", "USD", 10000, "#0f5c4c").unwrap();
        let acc_id = acc.account.id;
        create_category(&conn, "Otros gastos", "expense", "#6b7280", "🛒").unwrap();

        let csv = "fecha;comercio;NIT;tipo_doc;iva;fovial;total;confianza;archivo;avisos\n\
                   2026-12-05;DESPENSA DON BOSCO;0614-050707-104-8;consumidor_final;2.73;;23.75;0.93;a.png;[]\n\
                   2026-12-04;GASOLINERA PUMA;0614-090291-107-1;credito_fiscal;1.63;0.20;14.33;0.92;b.png;[]\n\
                   ;SIN FECHA;;;0.00;;9.99;0.90;c.png;[]\n\
                   2026-12-06;SIN TOTAL;;;0.00;;no-numero;0.90;d.png;[]\n";
        let dir = std::env::temp_dir().join("pisto-test-import.csv");
        std::fs::write(&dir, csv).unwrap();

        let r1 = importar_recibos(&conn, dir.to_str().unwrap(), acc_id).unwrap();
        assert_eq!(r1.filas, 4);
        assert_eq!(r1.insertados, 2);
        assert_eq!(r1.invalidos, 2);
        assert_eq!(r1.duplicados, 0);

        // Reimportar: los 2 validos ya existen -> duplicados, no inserta de nuevo
        let r2 = importar_recibos(&conn, dir.to_str().unwrap(), acc_id).unwrap();
        assert_eq!(r2.insertados, 0);
        assert_eq!(r2.duplicados, 2);

        let list = list_transactions(
            &conn,
            &TxnFilter { account_id: Some(acc_id), ..Default::default() },
        )
        .unwrap();
        assert_eq!(list.total, 2);
        let nota = &list.rows[0].note;
        assert!(nota.contains("DESPENSA DON BOSCO") && nota.contains("0614-050707-104-8"));

        // Cuenta inexistente -> error claro
        assert!(importar_recibos(&conn, dir.to_str().unwrap(), 999).is_err());
        std::fs::remove_file(&dir).ok();
    }

    #[test]
    fn a_centavos_formatos_usd() {
        assert_eq!(a_centavos("$1,234.56"), Some(123456));
        assert_eq!(a_centavos("23.75"), Some(2375));
        assert_eq!(a_centavos("0.20"), Some(20));
        assert_eq!(a_centavos(""), None);
        assert_eq!(a_centavos("abc"), None);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_conn() -> Connection {
        let conn = Connection::open_in_memory().expect("memoria");
        migrate(&conn).expect("migrar");
        conn
    }

    fn first_account(conn: &Connection) -> i64 {
        conn.query_row("SELECT id FROM accounts LIMIT 1", [], |r| r.get(0))
            .unwrap()
    }

    fn first_category(conn: &Connection, kind: &str) -> i64 {
        conn.query_row(
            "SELECT id FROM categories WHERE kind = ?1 LIMIT 1",
            params![kind],
            |r| r.get(0),
        )
        .unwrap()
    }

    #[test]
    fn seeds_starting_data() {
        let conn = test_conn();
        let b = bootstrap(&conn).unwrap();
        assert_eq!(b.settings.get("base_currency").unwrap(), "USD");
        assert!(!b.accounts.is_empty());
        assert!(b.categories.len() >= 10);
        assert!(b.rates.iter().any(|r| r.currency == "USD" && r.rate == 1.0));
    }

    #[test]
    fn creates_and_lists_transactions() {
        let conn = test_conn();
        let account = first_account(&conn);
        let category = first_category(&conn, "expense");
        let tx = create_transaction(
            &conn,
            &TxnInput {
                account_id: account,
                category_id: Some(category),
                kind: "expense".into(),
                amount_cents: 2550,
                rate: Some(1.0),
                note: Some("Pupusas".into()),
                occurred_on: "2026-12-05".into(),
            },
        )
        .unwrap();
        assert_eq!(tx.amount_base_cents, 2550);
        let list = list_transactions(
            &conn,
            &TxnFilter {
                month: Some("2026-12".into()),
                ..Default::default()
            },
        )
        .unwrap();
        assert_eq!(list.total, 1);
        assert_eq!(list.expense_cents, 2550);
        assert_eq!(list.rows[0].category_name.as_deref(), Some("Comida"));
    }

    #[test]
    fn converts_foreign_currency() {
        let conn = test_conn();
        let account = create_account(&conn, "Banco EUR", "bank", "EUR", 10000, "#123456").unwrap();
        let category = first_category(&conn, "expense");
        let tx = create_transaction(
            &conn,
            &TxnInput {
                account_id: account.account.id,
                category_id: Some(category),
                kind: "expense".into(),
                amount_cents: 1000,
                rate: None,
                note: None,
                occurred_on: "2026-12-06".into(),
            },
        )
        .unwrap();
        assert_eq!(tx.rate, 1.08);
        assert_eq!(tx.amount_base_cents, 1080);
        let accounts = list_accounts(&conn).unwrap();
        let eur = accounts
            .iter()
            .find(|a| a.account.currency == "EUR")
            .unwrap();
        assert_eq!(eur.balance_cents, 9000);
        assert_eq!(eur.balance_base_cents, 9720);
    }

    #[test]
    fn budgets_track_spending() {
        let conn = test_conn();
        let account = first_account(&conn);
        let category = first_category(&conn, "expense");
        set_budget(&conn, "2026-12", category, 50000).unwrap();
        create_transaction(
            &conn,
            &TxnInput {
                account_id: account,
                category_id: Some(category),
                kind: "expense".into(),
                amount_cents: 12000,
                rate: Some(1.0),
                note: None,
                occurred_on: "2026-12-07".into(),
            },
        )
        .unwrap();
        let budgets = list_budgets(&conn, "2026-12").unwrap();
        let row = budgets.iter().find(|b| b.category_id == category).unwrap();
        assert_eq!(row.limit_cents, 50000);
        assert_eq!(row.spent_cents, 12000);
        assert!((row.pct - 24.0).abs() < 0.01);
        let dash = dashboard(&conn, "2026-12").unwrap();
        assert_eq!(dash.safe_to_spend_cents, 38000);
        assert_eq!(dash.txn_count, 1);
    }

    #[test]
    fn goal_contributions_never_go_negative() {
        let conn = test_conn();
        let goal = create_goal(
            &conn,
            &GoalInput {
                name: "Fondo de emergencia".into(),
                target_cents: 100000,
                deadline: None,
                color: None,
            },
        )
        .unwrap();
        let goal = contribute_goal(&conn, goal.id, 25000).unwrap();
        assert_eq!(goal.saved_cents, 25000);
        let goal = contribute_goal(&conn, goal.id, -90000).unwrap();
        assert_eq!(goal.saved_cents, 0);
    }

    #[test]
    fn backup_roundtrip_preserves_rows() {
        let mut conn = test_conn();
        let account = first_account(&conn);
        let category = first_category(&conn, "expense");
        create_transaction(
            &conn,
            &TxnInput {
                account_id: account,
                category_id: Some(category),
                kind: "expense".into(),
                amount_cents: 999,
                rate: Some(1.0),
                note: Some("Prueba".into()),
                occurred_on: "2026-12-08".into(),
            },
        )
        .unwrap();
        let json = backup_json(&conn).unwrap();
        conn.execute("DELETE FROM transactions", []).unwrap();
        restore_backup(&mut conn, &json).unwrap();
        let list = list_transactions(&conn, &TxnFilter::default()).unwrap();
        assert_eq!(list.total, 1);
        assert_eq!(list.rows[0].note, "Prueba");
    }

    #[test]
    fn csv_has_header_and_rows() {
        let conn = test_conn();
        let account = first_account(&conn);
        let category = first_category(&conn, "expense");
        create_transaction(
            &conn,
            &TxnInput {
                account_id: account,
                category_id: Some(category),
                kind: "expense".into(),
                amount_cents: 150050,
                rate: Some(1.0),
                note: Some("Súper; semanal".into()),
                occurred_on: "2026-12-09".into(),
            },
        )
        .unwrap();
        let out = csv_export(&conn, Some("2026-12")).unwrap();
        assert!(out.starts_with('\u{feff}'));
        assert!(out.contains("Fecha;Tipo;Cuenta"));
        assert!(out.contains("1500,50"));
    }

    #[test]
    fn month_math_crosses_years() {
        assert_eq!(shift_month("2026-12", 1), "2027-01");
        assert_eq!(shift_month("2026-01", -1), "2025-12");
        let (start, end) = month_bounds("2026-12").unwrap();
        assert_eq!(start, "2026-12-01");
        assert_eq!(end, "2027-01-01");
    }

    #[test]
    fn rejects_invalid_transactions() {
        let conn = test_conn();
        let account = first_account(&conn);
        let bad = create_transaction(
            &conn,
            &TxnInput {
                account_id: account,
                category_id: None,
                kind: "expense".into(),
                amount_cents: 0,
                rate: None,
                note: None,
                occurred_on: "2026-12-01".into(),
            },
        );
        assert!(bad.is_err());
    }
}
