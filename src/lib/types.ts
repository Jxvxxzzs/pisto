// Tipos que reflejan los modelos de Rust (src-tauri/src/models.rs).
// Todos los importes son enteros en centavos.

export interface Account {
  id: number;
  name: string;
  kind: string; // cash | bank | card | savings
  currency: string; // USD | EUR | BTC ...
  initial_balance_cents: number;
  color: string;
  archived: boolean;
  created_at: string;
}

export interface AccountRow extends Account {
  balance_cents: number;
  balance_base_cents: number;
  txn_count: number;
}

export interface Category {
  id: number;
  name: string;
  kind: string; // income | expense
  color: string;
  icon: string;
  archived: boolean;
}

export interface CategorySpend {
  category_id: number | null;
  name: string;
  color: string;
  total_cents: number;
  pct: number;
  count: number;
}

export interface TxnRow {
  id: number;
  account_id: number;
  account_name: string;
  account_currency: string;
  category_id: number | null;
  category_name: string | null;
  category_color: string | null;
  category_icon: string | null;
  kind: string; // income | expense
  amount_cents: number;
  rate: number;
  amount_base_cents: number;
  note: string;
  occurred_on: string; // YYYY-MM-DD
  created_at: string;
}

export interface TxnInput {
  account_id: number;
  category_id: number | null;
  kind: string;
  amount_cents: number;
  rate: number | null;
  note: string | null;
  occurred_on: string;
}

export interface TxnFilter {
  month: string | null;
  account_id: number | null;
  category_id: number | null;
  kind: string | null;
  search: string | null;
  limit: number | null;
  offset: number | null;
}

export interface TxnList {
  rows: TxnRow[];
  income_cents: number;
  expense_cents: number;
  total: number;
}

export interface BudgetRow {
  category_id: number;
  category_name: string;
  category_color: string;
  category_icon: string;
  limit_cents: number;
  spent_cents: number;
  remaining_cents: number;
  pct: number;
}

export interface Goal {
  id: number;
  name: string;
  target_cents: number;
  saved_cents: number;
  deadline: string | null;
  color: string;
  created_at: string;
  archived: boolean;
  pct: number;
}

export interface GoalInput {
  name: string;
  target_cents: number;
  deadline: string | null;
  color: string | null;
}

export interface Rate {
  currency: string;
  rate: number;
}

export interface DayPoint {
  day: string;
  expense_cents: number;
}

export interface MonthPoint {
  month: string;
  income_cents: number;
  expense_cents: number;
}

export interface Dashboard {
  month: string;
  base_currency: string;
  today: string;
  income_cents: number;
  expense_cents: number;
  net_cents: number;
  prev_income_cents: number;
  prev_expense_cents: number;
  txn_count: number;
  budgeted_cents: number;
  budget_spent_cents: number;
  safe_to_spend_cents: number;
  daily_average_cents: number;
  projected_cents: number;
  budgets: BudgetRow[];
  categories: CategorySpend[];
  recent: TxnRow[];
  daily: DayPoint[];
  goals_saved_cents: number;
  goals_target_cents: number;
}

export interface Report {
  month: string;
  base_currency: string;
  income_cents: number;
  expense_cents: number;
  categories: CategorySpend[];
  trend: MonthPoint[];
}

export interface ImportSummary {
  filas: number;
  insertados: number;
  duplicados: number;
  invalidos: number;
}

export interface Bootstrap {
  settings: Record<string, string>;
  accounts: AccountRow[];
  categories: Category[];
  rates: Rate[];
}
