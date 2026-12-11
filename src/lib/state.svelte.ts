// Estado global de la app: arranque, moneda base y mes seleccionado.
import { api } from "./api";
import { currentMonth } from "./format";
import type { AccountRow, Bootstrap, Category, Rate } from "./types";

export const app = $state({
  ready: false,
  error: "",
  settings: {} as Record<string, string>,
  accounts: [] as AccountRow[],
  categories: [] as Category[],
  rates: [] as Rate[],
  month: currentMonth(),
});

export function baseCurrency(): string {
  return app.settings.base_currency ?? "USD";
}

export function rateFor(currency: string): number {
  if (!currency || currency === baseCurrency()) return 1;
  const r = app.rates.find((x) => x.currency === currency);
  return r ? r.rate : 1;
}

export async function loadApp(): Promise<void> {
  try {
    const boot: Bootstrap = await api.bootstrap();
    app.settings = boot.settings;
    app.accounts = boot.accounts;
    app.categories = boot.categories;
    app.rates = boot.rates;
    app.ready = true;
    app.error = "";
  } catch (e) {
    app.error = String(e);
  }
}

/** Refresca cuentas tras crear/editar/borrar. */
export async function refreshAccounts(): Promise<void> {
  app.accounts = await api.listAccounts();
}

export async function refreshCategories(): Promise<void> {
  app.categories = await api.listCategories();
}

export async function refreshRates(): Promise<void> {
  app.rates = await api.listRates();
}

export async function refreshSettings(): Promise<void> {
  app.settings = await api.getSettings();
}
