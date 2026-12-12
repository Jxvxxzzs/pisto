// Envoltorios tipados para los comandos Tauri de Pisto.
import { invoke } from "@tauri-apps/api/core";
import type {
  AccountRow,
  Account,
  Bootstrap,
  Category,
  Dashboard,
  Goal,
  GoalInput,
  Rate,
  Report,
  TxnFilter,
  TxnInput,
  TxnList,
  TxnRow,
} from "./types";

export const api = {
  bootstrap: () => invoke<Bootstrap>("bootstrap"),

  dashboard: (month: string) => invoke<Dashboard>("dashboard", { month }),

  report: (month: string, months?: number) =>
    invoke<Report>("report", { month, months: months ?? null }),

  listTransactions: (filter: TxnFilter) =>
    invoke<TxnList>("list_transactions", { filter }),

  createTransaction: (input: TxnInput) =>
    invoke<TxnRow>("create_transaction", { input }),

  updateTransaction: (id: number, input: TxnInput) =>
    invoke<TxnRow>("update_transaction", { id, input }),

  deleteTransaction: (id: number) => invoke<void>("delete_transaction", { id }),

  listAccounts: () => invoke<AccountRow[]>("list_accounts"),

  createAccount: (input: {
    name: string;
    kind: string;
    currency: string;
    initial_balance_cents: number;
    color: string | null;
  }) => invoke<Account>("create_account", { input }),

  updateAccount: (
    id: number,
    input: {
      name: string;
      kind: string;
      currency: string;
      initial_balance_cents: number;
      color: string | null;
    },
  ) => invoke<Account>("update_account", { id, input }),

  deleteAccount: (id: number) => invoke<void>("delete_account", { id }),

  listCategories: () => invoke<Category[]>("list_categories"),

  createCategory: (name: string, kind: string, color: string, icon: string) =>
    invoke<Category>("create_category", { name, kind, color, icon }),

  deleteCategory: (id: number) => invoke<void>("delete_category", { id }),

  listBudgets: (month: string) => invoke<import("./types").BudgetRow[]>("list_budgets", { month }),

  setBudget: (month: string, category_id: number, limit_cents: number) =>
    invoke<void>("set_budget", { month, categoryId: category_id, limitCents: limit_cents }),

  copyBudgets: (from: string, to: string) =>
    invoke<number>("copy_budgets", { from, to }),

  listGoals: () => invoke<Goal[]>("list_goals"),

  createGoal: (input: GoalInput) => invoke<Goal>("create_goal", { input }),

  contributeGoal: (id: number, delta_cents: number) =>
    invoke<Goal>("contribute_goal", { id, deltaCents: delta_cents }),

  deleteGoal: (id: number) => invoke<void>("delete_goal", { id }),

  listRates: () => invoke<Rate[]>("list_rates"),

  setRate: (currency: string, rate: number) =>
    invoke<void>("set_rate", { currency, rate }),

  getSettings: () => invoke<Record<string, string>>("get_settings"),

  setSetting: (key: string, value: string) =>
    invoke<void>("set_setting", { key, value }),

  exportCsv: async (month: string | null) => {
    const path = await saveCsvDialog();
    return invoke<string>("export_csv", { path, month });
  },

  importarRecibos: (path: string, account_id: number) =>
    invoke<import("./types").ImportSummary>("importar_recibos", {
      path,
      accountId: account_id,
    }),

  elegirCsvRecibos: async (): Promise<string | null> => {
    const { open } = await import("@tauri-apps/plugin-dialog");
    const p = await open({
      title: "Elegir CSV de recibos (recibos-sv)",
      multiple: false,
      filters: [{ name: "CSV", extensions: ["csv"] }],
    });
    return (p as string) ?? null;
  },

  backupSave: async () => {
    const path = await saveBackupDialog();
    return invoke<string>("backup_save", { path });
  },

  backupLoad: async () => {
    const path = await openBackupDialog();
    return invoke<void>("backup_load", { path });
  },

  dbPath: () => invoke<string>("db_path"),
};

async function saveCsvDialog(): Promise<string> {
  const { save } = await import("@tauri-apps/plugin-dialog");
  const path = await save({
    title: "Exportar movimientos a CSV",
    defaultPath: "pisto-movimientos.csv",
    filters: [{ name: "CSV", extensions: ["csv"] }],
  });
  if (!path) throw "cancelado";
  return path;
}

async function saveBackupDialog(): Promise<string> {
  const { save } = await import("@tauri-apps/plugin-dialog");
  const path = await save({
    title: "Guardar respaldo",
    defaultPath: "pisto-respaldo.json",
    filters: [{ name: "JSON", extensions: ["json"] }],
  });
  if (!path) throw "cancelado";
  return path;
}

async function openBackupDialog(): Promise<string> {
  const { open } = await import("@tauri-apps/plugin-dialog");
  const path = await open({
    title: "Abrir respaldo",
    multiple: false,
    filters: [{ name: "JSON", extensions: ["json"] }],
  });
  if (!path) throw "cancelado";
  return path as string;
}
