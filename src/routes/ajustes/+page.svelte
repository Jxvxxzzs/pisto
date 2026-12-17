<script lang="ts">
  import { api } from "#lib/api";
  import { errMsg } from "#lib/format";
  import { app, baseCurrency, refreshCategories, refreshRates, refreshSettings, refreshAccounts } from "#lib/state.svelte";
  import { askConfirm, isValidCurrency } from "#lib/ask";
  import Modal from "#lib/components/Modal.svelte";
  import type { ImportSummary } from "#lib/types";

  let err = $state("");
  let ok = $state("");
  let busy = $state(false);
  let dbPath = $state("");

  // moneda base
  let newBase = $state("");

  // tasas
  let rCurrency = $state("");
  let rRate = $state("");

  // importador de recibos (recibos-sv)
  let importOpen = $state(false);
  let importAcc = $state<number | null>(null);
  let importRes = $state<ImportSummary | null>(null);
  let importBusy = $state(false);
  let importPath = $state("");
  let importErr = $state("");

  async function abrirImportador() {
    err = ""; importRes = null; importErr = "";
    const path = await api.elegirCsvRecibos();
    if (!path) return;
    importPath = path;
    importAcc = app.accounts[0]?.id ?? null;
    importOpen = true;
  }

  async function doImport() {
    if (!importAcc) { importErr = "Elige la cuenta donde asentar los recibos."; return; }
    busy = true; importErr = "";
    try {
      importRes = await api.importarRecibos(importPath, importAcc);
      await refreshAccounts();
    } catch (e) {
      importErr = errMsg(e);
    } finally { busy = false; }
  }

  // categorías
  let cName = $state("");
  let cKind = $state("expense");
  let cColor = $state("#0f5c4c");
  let cIcon = $state("🏷️");

  const ICONS = ["🏷️", "🍔", "🚌", "🏠", "💡", "📱", "💊", "🎓", "🎮", "🛒", "✈️", "🎁", "💼", "💰", "🏦", "🛠️"];

  $effect(() => {
    void app.ready;
    void api.dbPath().then((p) => (dbPath = p)).catch(() => {});
  });

  function flash(msg: string) {
    ok = msg; err = "";
    setTimeout(() => (ok = ""), 4000);
  }

  async function saveBase() {
    const cur = newBase.trim().toUpperCase();
    if (!isValidCurrency(cur)) { err = "La moneda debe ser 3 a 6 letras (USD, EUR…)."; return; }
    try {
      await api.setSetting("base_currency", cur);
      await refreshSettings();
      newBase = "";
      flash("Moneda base actualizada a " + cur);
    } catch (e) { err = errMsg(e); }
  }

  async function saveRate() {
    const cur = rCurrency.trim().toUpperCase();
    const rate = Number(rRate.replace(",", "."));
    if (!isValidCurrency(cur)) { err = "La moneda debe ser 3 a 6 letras (USD, EUR…)."; return; }
    if (!Number.isFinite(rate) || rate <= 0) { err = "La tasa debe ser un número mayor que cero."; return; }
    try {
      await api.setRate(cur, rate);
      rCurrency = ""; rRate = "";
      await refreshRates();
      flash(`Tasa guardada: 1 ${baseCurrency()} = ${rate} ${cur}`);
    } catch (e) { err = errMsg(e); }
  }

  async function addCategory() {
    if (!cName.trim()) { err = "Escribe el nombre de la categoría."; return; }
    try {
      await api.createCategory(cName.trim(), cKind, cColor, cIcon);
      cName = "";
      await refreshCategories();
      flash("Categoría creada.");
    } catch (e) { err = errMsg(e); }
  }

  async function removeCat(id: number, name: string) {
    if (
      !(await askConfirm(`¿Borrar la categoría "${name}"? Los movimientos quedarán sin categoría.`))
    )
      return;
    err = "";
    try {
      await api.deleteCategory(id);
      await refreshCategories();
    } catch (e) { err = errMsg(e); }
  }

  async function doCsv() {
    busy = true; err = ""; ok = "";
    try {
      const p = await api.exportCsv(null);
      flash("CSV guardado en " + p);
    } catch (e) {
      if (!String(e).includes("cancelado")) err = errMsg(e);
    } finally { busy = false; }
  }

  async function doBackup() {
    busy = true; err = ""; ok = "";
    try {
      const p = await api.backupSave();
      flash("Respaldo guardado en " + p);
    } catch (e) {
      if (!String(e).includes("cancelado")) err = errMsg(e);
    } finally { busy = false; }
  }

  async function doRestore() {
    if (
      !(await askConfirm(
        "Restaurar un respaldo REEMPLAZA todos los datos actuales. ¿Continuar?",
        "Restaurar",
      ))
    )
      return;
    busy = true; err = ""; ok = "";
    try {
      await api.backupLoad();
      location.reload();
    } catch (e) {
      if (!String(e).includes("cancelado")) err = errMsg(e);
      busy = false;
    }
  }
</script>

<h1>Ajustes</h1>
{#if err}<div class="error-box">{err}</div>{/if}
{#if ok}<div class="card ok-box">{ok}</div>{/if}

<div class="grid two">
  <div class="card">
    <h2>Moneda base</h2>
    <p class="muted small">Moneda en la que se muestran todos los totales.</p>
    <div class="row">
      <span class="chip">Actual: {baseCurrency()}</span>
      <input bind:value={newBase} placeholder="USD" maxlength="6" style="width: 110px" />
      <button class="primary" onclick={() => void saveBase()}>Cambiar</button>
    </div>
  </div>

  <div class="card">
    <h2>Tasas de cambio</h2>
    <p class="muted small">
      Manual: cuántos unidades de la moneda equivalen a 1 {baseCurrency()}.
      Pisto nunca consulta internet.
    </p>
    {#if app.rates.length > 0}
      <table>
        <thead><tr><th>Moneda</th><th>Tasa</th><th></th></tr></thead>
        <tbody>
          {#each app.rates as r (r.currency)}
            <tr>
              <td>{r.currency}</td>
              <td>{r.rate}</td>
              <td class="right">
                <button
                  class="ghost"
                  aria-label="Editar tasa"
                  onclick={() => (rCurrency = r.currency, rRate = String(r.rate))}
                >✏️</button>
              </td>
            </tr>
          {/each}
        </tbody>
      </table>
    {/if}
    <div class="row mt">
      <input bind:value={rCurrency} placeholder="Moneda (EUR)" maxlength="6" style="width: 120px" />
      <input bind:value={rRate} placeholder="Tasa" inputmode="decimal" style="width: 100px" />
      <button class="primary" onclick={() => void saveRate()}>Guardar tasa</button>
    </div>
  </div>
</div>

<div class="card mt2">
  <div class="card-head spread">
    <h2>Categorías</h2>
    <span class="small muted">{app.categories.length} en total</span>
  </div>
  <div class="row chips">
    {#each app.categories as c (c.id)}
      <span class="chip cat" style="border-color: {c.color}">
        {c.icon} {c.name}
        <button class="ghost danger mini" aria-label="Borrar categoría" onclick={() => void removeCat(c.id, c.name)}>✕</button>
      </span>
    {/each}
  </div>
  <div class="row mt2">
    <select bind:value={cKind} style="width: 110px">
      <option value="expense">Gasto</option>
      <option value="income">Ingreso</option>
    </select>
    <select bind:value={cIcon} style="width: 70px">
      {#each ICONS as i (i)}<option value={i}>{i}</option>{/each}
    </select>
    <input bind:value={cName} placeholder="Nueva categoría" style="flex: 1" />
    <input type="color" bind:value={cColor} style="width: 46px; padding: 2px" />
    <button class="primary" onclick={() => void addCategory()}>Añadir</button>
  </div>
</div>

<div class="card mt2">
  <div class="card-head">
    <h2>Datos</h2>
  </div>
  <p class="muted small">
    Todo vive en tu computadora. Haz respaldos con frecuencia.
  </p>
  <p class="small muted mono">{dbPath}</p>
  <div class="row controls">
    <button class="ghost" disabled={busy} onclick={() => void doCsv()}>⬇ Exportar CSV</button>
    <button class="ghost" disabled={busy} onclick={() => void doBackup()}>💾 Guardar respaldo</button>
    <button class="ghost danger" disabled={busy} onclick={() => void doRestore()}>♻️ Restaurar respaldo</button>
    <button class="ghost" disabled={busy} onclick={() => void abrirImportador()}>🧾 Importar recibos (CSV)</button>
  </div>
</div>

<Modal bind:open={importOpen} title="Importar recibos de recibos-sv">
  <div class="grid">
    <p class="small muted">
      CSV generado por recibos-sv: cada fila válida se convierte en un gasto
      con la fecha y el total del recibo. Los duplicados se omiten.
      Archivo: <code>{importPath.split("\\").pop() || importPath}</code>
    </p>
    {#if importAcc !== null}
      {@const acc = app.accounts.find((a) => a.id === importAcc)}
      {#if acc && acc.currency !== baseCurrency()}
        <div class="error-box">
          ⚠ La cuenta está en {acc.currency} pero los recibos están en USD
          (se convertirá con la tasa {acc.currency}→{baseCurrency()}).
          Recomendado: usa una cuenta en USD.
        </div>
      {/if}
    {/if}
    {#if importErr}<div class="error-box">{importErr}</div>{/if}
    {#if importAcc === null || app.accounts.length === 0}
      <p class="error-box">Primero <a href="/cuentas">crea una cuenta</a>.</p>
    {:else}
      <div>
        <label for="imp-acc">Cuenta a asentar</label>
        <select id="imp-acc" bind:value={importAcc}>
          {#each app.accounts as a (a.id)}<option value={a.id}>{a.name} ({a.currency})</option>{/each}
        </select>
      </div>
    {/if}
    {#if importRes}
      <div class="card ok-box">
        Filas: {importRes.filas} · Insertados: {importRes.insertados} ·
        Duplicados: {importRes.duplicados} · Inválidos: {importRes.invalidos}
      </div>
    {/if}
    <div class="row spread acciones">
      <button class="ghost" onclick={() => (importOpen = false)}>Cerrar</button>
      <button
        class="primary"
        disabled={busy || importAcc === null || importRes !== null}
        onclick={() => void doImport()}
      >{busy ? "Importando…" : "Importar"}</button>
    </div>
  </div>
</Modal>

<div class="card mt2 about">
  <div class="card-head">
    <h2>Acerca de Pisto</h2>
  </div>
  <p class="small muted">
    Finanzas personales locales para El Salvador y Latinoamérica.
    Sin banco, sin anuncios, sin cuentas y sin internet: tus datos son tuyos.
    Creado con Rust + Tauri + Svelte. Licencia MIT.
  </p>
</div>

<style>
  .two { grid-template-columns: 1fr 1fr; margin-bottom: 0.8rem; }
  @media (max-width: 860px) { .two { grid-template-columns: 1fr; } }
  .mt { margin-top: 0.6rem; }
  .mt2 { margin-top: 0.8rem; }
  .ok-box { border-left: 4px solid var(--ok); margin-bottom: 0.8rem; word-break: break-all; }
  .right { text-align: right; }
  .chips { gap: 0.4rem; }
  .cat { gap: 0.1rem; }
  .mini { padding: 0 0.25rem; font-size: 0.75rem; }
  .mono { font-family: ui-monospace, Consolas, monospace; word-break: break-all; }
  .card-head { display: flex; align-items: center; justify-content: space-between; margin-bottom: 0.75rem; }
  .card-head h2 { font-size: 1rem; margin: 0; }
  .about { border-top: 1px solid var(--line); padding-top: 0.6rem; }
</style>
