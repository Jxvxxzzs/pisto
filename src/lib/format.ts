// Utilidades de formato: centavos -> texto, fechas y meses en español.

const MESES = [
  "enero", "febrero", "marzo", "abril", "mayo", "junio",
  "julio", "agosto", "septiembre", "octubre", "noviembre", "diciembre",
];

/** 12345 -> "123.45" (sin símbolo). */
export function centsToAmount(cents: number): string {
  const neg = cents < 0;
  const abs = Math.abs(Math.trunc(cents));
  const whole = Math.floor(abs / 100);
  const frac = (abs % 100).toString().padStart(2, "0");
  return (neg ? "-" : "") + whole + "." + frac;
}

/** "123.45" o "123,45" -> 12345 centavos. Devuelve null si no es válido. */
export function amountToCents(text: string): number | null {
  const clean = text.trim().replace(/[,\s]/g, (m) => (m === "," ? "." : ""));
  if (!/^-?\d+(\.\d{0,2})?$/.test(clean)) return null;
  const n = Number(clean);
  if (!Number.isFinite(n)) return null;
  return Math.round(n * 100);
}

/** Formatea centavos con símbolo de moneda. */
export function money(cents: number, currency = "USD"): string {
  const symbol = symbolFor(currency);
  return symbol + " " + centsToAmount(cents);
}

export function symbolFor(currency: string): string {
  switch (currency.toUpperCase()) {
    case "USD": return "$";
    case "EUR": return "€";
    case "BTC": return "₿";
    default: return currency + " ";
  }
}

/** "2026-12" -> "diciembre 2026". */
export function monthLabel(month: string): string {
  const [y, m] = month.split("-").map(Number);
  if (!y || !m || m < 1 || m > 12) return month;
  return MESES[m - 1] + " " + y;
}

/** "2026-12-05" -> "5 dic". */
export function dayLabel(date: string): string {
  const [y, m, d] = date.split("-").map(Number);
  if (!y || !m || !d) return date;
  return d + " " + MESES[m - 1].slice(0, 3);
}

/** Mes actual en formato YYYY-MM (hora local). */
export function currentMonth(): string {
  const now = new Date();
  return (
    now.getFullYear() +
    "-" +
    (now.getMonth() + 1).toString().padStart(2, "0")
  );
}

/** Fecha de hoy en formato YYYY-MM-DD (hora local). */
export function todayISO(): string {
  const now = new Date();
  return (
    now.getFullYear() +
    "-" +
    (now.getMonth() + 1).toString().padStart(2, "0") +
    "-" +
    now.getDate().toString().padStart(2, "0")
  );
}

/** Suma (o resta) meses a "YYYY-MM". */
export function shiftMonth(month: string, delta: number): string {
  const [y, m] = month.split("-").map(Number);
  const d = new Date(y, m - 1 + delta, 1);
  return d.getFullYear() + "-" + (d.getMonth() + 1).toString().padStart(2, "0");
}

/** Porcentaje entero para barras. */
export function pct(p: number): string {
  return Math.round(p) + "%";
}

/** Mensaje de error legible a partir de un rechazo de invoke. */
export function errMsg(e: unknown): string {
  if (typeof e === "string") return e;
  if (e && typeof e === "object" && "message" in e) {
    return String((e as { message: unknown }).message);
  }
  return String(e ?? "Error desconocido");
}
