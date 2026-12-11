// Confirmación nativa (funciona también en Android, a diferencia de window.confirm).
import { confirm } from "@tauri-apps/plugin-dialog";

export async function askConfirm(message: string, okLabel = "Sí"): Promise<boolean> {
  const res = await confirm(message, {
    title: "Pisto",
    kind: "warning",
    okLabel,
    cancelLabel: "Cancelar",
  });
  return res === true;
}

/** Valida un código de moneda: 3 a 6 letras. */
export function isValidCurrency(code: string): boolean {
  return /^[A-Za-z]{3,6}$/.test(code.trim());
}
