<script lang="ts">
  import { api } from "#lib/api";
  import {
    amountToCents, centsToAmount, money, monthLabel, shiftMonth,
    todayISO, errMsg, dayLabel,
  } from "#lib/format";
  import { app, baseCurrency, refreshAccounts } from "#lib/state.svelte";
  import { askConfirm } from "#lib/ask";
  import Modal from "#lib/components/Modal.svelte";
  import type { TxnList, TxnRow } from "#lib/types";

  let list = $state<TxnList | null>(null);
  let err = $state("");
  let busy = $state(false);
  let seq = $state(0); // guarda contra respuestas fuera de orden

  // filtros
  let fAccount = $state<number | null>(null);
  let fCategory = $state<number | null>(null);
  let fKind = $state<string | null>(null);
  let fSearch = $state("");

  async function load() {
    const my = ++seq;
    err = "";
    try {
      const res = await api.listTransactions({
        month: app.month,
        account_id: fAccount,
        category_id: fCategory,
        kind: fKind,
        search: fSearch || null,
        limit: 300,
        offset: null,
      });
      if (my !== seq) return; // llegó una respuesta más nueva
      list = res;
    } catch (e) {
      if (my !== seq) return;
      err = errMsg(e);
    }
  }

  $effect(() => {
    void app.ready; void app.month;
    void fAccount; void fCategory; void fKind; void fSearch;
    void load();
  });

  // formulario
  let open = $state(false);
  let editingId = $state<number | null>(null);
  let fDate = $state(todayISO());
  let fKind2 = $state<"expense" | "income">("expense");
  let fAmt = $state("");
  let fAcc2 = $state<number | null>(null);
  let fCat2 = $state<number | null>(null);
  let fNote = $state("");
  let formErr = $state("");

  const expCats = $derived(app.categories.filter((c) => c.kind === "expense"));
  const incCats = $derived(app.categories.filter((c) => c.kind === "income"));
  const formCats = $derived(fKind2 === "expense" ? expCats : incCats);

  function openNew() {
    editingId = null;
    fDate = todayISO();
    fKind2 = "expense";
    fAmt = "";
    fAcc2 = app.accounts[0]?.id ?? null;
    fCat2 = formCats[0]?.id ?? null;
    fNote = "";
    formErr = "";
    open = true;
  }

  function openEdit(t: TxnRow) {
    editingId = t.id;
    fDate = t.occurred_on;
    fKind2 = t.kind === "income" ? "income" : "expense";
    fAmt = centsToAmount(t.amount_cents);
    fAcc2 = t.account_id;
    fCat2 = t.category_id;
    fNote = t.note;
    formErr = "";
    open = true;
  }

  async function save() {
    if (!fAcc2) { formErr = "Primero crea una cuenta."; return; }
    const cents = amountToCents(fAmt);
    if (cents === null || cents === 0) { formErr = "Escribe un monto válido."; return; }
    busy = true; formErr = "";
    const input = {
      account_id: fAcc2,
      category_id: fCat2,
      kind: fKind2,
      amount_cents: cents,
      rate: null,
      note: fNote.trim() || null,
      occurred_on: fDate,
    };
    try {
      if (editingId) await api.updateTransaction(editingId, input);
      else await api.createTransaction(input);
      open = false;
      await load();
      await refreshAccounts();
    } catch (e) {
      formErr = errMsg(e);
    } finally {
      busy = false;
    }
  }

  async function remove(t: TxnRow) {
    if (!(await askConfirm(`¿Borrar el movimiento "${t.note || t.category_name || t.id}"?`))) return;
    try {
      await api.deleteTransaction(t.id);
      await load();
      await refreshAccounts();
    } catch (e) {
      err = errMsg(e);
    }
  }

  function move(delta: number) {
    app.month = shiftMonth(app.month, delta);
  }
</script>

<div class="spread">
  <div>
    <h1>Movimientos</h1>
    <p class="muted small">{monthLabel(app.month)}</p>
  </div>
  <div class="row controls">
    <button class="ghost" onclick={() => move(-1)} aria-label="Mes anterior">←</button>
    <button class="ghost" onclick={() => move(1)} aria-label="Mes siguiente">→</button>
    <button class="primary" onclick={() => openNew()}>+ Añadir</button>
  </div>
</div>

{#if app.accounts.length === 0}
  <div class="card empty">Primero <a href="/cuentas">crea una cuenta</a> para registrar movimientos.</div>
{:else}
  <div class="card filters">
    <div class="row">
      <select bind:value={fAccount} onchange={() => {}}>
        <option value={null}>Todas las cuentas</option>
        {#each app.accounts as a (a.id)}<option value={a.id}>{a.name}</option>{/each}
      </select>
      <select bind:value={fCategory}>
        <option value={null}>Todas las categorías</option>
        {#each app.categories as c (c.id)}<option value={c.id}>{c.icon} {c.name}</option>{/each}
      </select>
      <select bind:value={fKind}>
        <option value={null}>Ingresos y gastos</option>
        <option value="income">Solo ingresos</option>
        <option value="expense">Solo gastos</option>
      </select>
      <input placeholder="Buscar en notas…" bind:value={fSearch} />
    </div>
  </div>

  {#if err}<div class="error-box">{err}</div>{/if}

  {#if list}
    <div class="row totals small muted">
      <span>Ingresos: <b class="amount-pos">{money(list.income_cents, baseCurrency())}</b></span>
      <span>Gastos: <b class="amount-neg">{money(list.expense_cents, baseCurrency())}</b></span>
      <span>{list.total} movimientos</span>
    </div>
    <div class="card">
      {#if list.rows.length === 0}
        <p class="empty">No hay movimientos con estos filtros.</p>
      {:else}
        <table>
          <thead>
            <tr><th>Fecha</th><th>Detalle</th><th>Cuenta</th><th class="right">Monto</th><th></th></tr>
          </thead>
          <tbody>
            {#each list.rows as t (t.id)}
              <tr>
                <td class="small muted">{dayLabel(t.occurred_on)}</td>
                <td>
                  {t.category_icon ?? "•"} {t.note || t.category_name || "Sin categoría"}
                  {#if t.category_name}<span class="small muted">· {t.category_name}</span>{/if}
                </td>
                <td class="small">{t.account_name}</td>
                <td class="right" class:amount-pos={t.kind === "income"} class:amount-neg={t.kind !== "income"}>
                  {t.kind === "income" ? "+" : "−"}{money(t.amount_base_cents, baseCurrency())}
                  {#if t.account_currency !== baseCurrency()}
                    <span class="small muted">({money(t.amount_cents, t.account_currency)})</span>
                  {/if}
                </td>
                <td class="right actions">
                  <button class="ghost" aria-label="Editar movimiento" onclick={() => openEdit(t)}>✏️</button>
                  <button class="ghost danger" aria-label="Borrar movimiento" onclick={() => void remove(t)}>🗑️</button>
                </td>
              </tr>
            {/each}
          </tbody>
        </table>
      {/if}
    </div>
  {/if}
{/if}

<Modal bind:open title={editingId ? "Editar movimiento" : "Nuevo movimiento"}>
  <div class="grid">
    <div class="row kind-row">
      <button class="chip-btn" class:sel={fKind2 === "expense"} onclick={() => (fKind2 = "expense", fCat2 = expCats[0]?.id ?? null)}>Gasto</button>
      <button class="chip-btn" class:sel={fKind2 === "income"} onclick={() => (fKind2 = "income", fCat2 = incCats[0]?.id ?? null)}>Ingreso</button>
    </div>
    <div class="grid2">
      <div>
        <label for="tx-amt">Monto</label>
        <input id="tx-amt" bind:value={fAmt} inputmode="decimal" placeholder="0.00" />
      </div>
      <div>
        <label for="tx-date">Fecha</label>
        <input id="tx-date" type="date" bind:value={fDate} />
      </div>
    </div>
    <div class="grid2">
      <div>
        <label for="tx-acc">Cuenta</label>
        <select id="tx-acc" bind:value={fAcc2}>
          {#each app.accounts as a (a.id)}<option value={a.id}>{a.name} ({a.currency})</option>{/each}
        </select>
      </div>
      <div>
        <label for="tx-cat">Categoría</label>
        <select id="tx-cat" bind:value={fCat2}>
          <option value={null}>Sin categoría</option>
          {#each formCats as c (c.id)}<option value={c.id}>{c.icon} {c.name}</option>{/each}
        </select>
      </div>
    </div>
    <div>
      <label for="tx-note">Nota</label>
      <input id="tx-note" bind:value={fNote} placeholder="Opcional" />
    </div>
    {#if formErr}<div class="error-box">{formErr}</div>{/if}
    <div class="row spread acciones">
      <button class="ghost" onclick={() => (open = false)}>Cancelar</button>
      <button class="primary" disabled={busy} onclick={() => void save()}>
        {busy ? "Guardando…" : "Guardar"}
      </button>
    </div>
  </div>
</Modal>

<style>
  .filters select, .filters input { width: auto; flex: 1; min-width: 130px; }
  .controls { gap: 0.4rem; }
  .controls button { min-height: 36px; padding: 0 0.7rem; font-size: 1.1rem; }
  .totals { margin: 0.6rem 0.2rem; gap: 1.2rem; }
  .right { text-align: right; white-space: nowrap; }
  .actions button { min-height: 34px; padding: 0 0.6rem; font-size: 1rem; }
  .grid2 { display: grid; grid-template-columns: 1fr 1fr; gap: 0.7rem; }
  .chip-btn { border-radius: 999px; padding: 0.3rem 0.9rem; }
  .chip-btn.sel { background: var(--brand); color: var(--brand-ink); border-color: var(--brand); }
</style>
