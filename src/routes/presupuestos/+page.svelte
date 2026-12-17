<script lang="ts">
  import { api } from "#lib/api";
  import { amountToCents, centsToAmount, money, monthLabel, shiftMonth, errMsg } from "#lib/format";
  import { app, baseCurrency } from "#lib/state.svelte";
  import { askConfirm } from "#lib/ask";
  import type { BudgetRow } from "#lib/types";

  let rows = $state<BudgetRow[]>([]);
  let err = $state("");
  let busy = $state(false);
  let seq = $state(0);

  // nuevo presupuesto
  let newCat = $state<number | null>(null);
  let newAmt = $state("");

  // edición inline
  let editCat = $state<number | null>(null);
  let editAmt = $state("");

  const expCats = $derived(app.categories.filter((c) => c.kind === "expense"));
  const budgeted = $derived(rows.reduce((s, r) => s + r.limit_cents, 0));
  const spent = $derived(rows.reduce((s, r) => s + r.spent_cents, 0));

  async function load() {
    const my = ++seq;
    err = "";
    try {
      const res = await api.listBudgets(app.month);
      if (my !== seq) return;
      rows = res;
    } catch (e) {
      if (my !== seq) return;
      err = errMsg(e);
    }
  }

  $effect(() => {
    void app.ready; void app.month;
    void load();
  });

  function move(delta: number) {
    app.month = shiftMonth(app.month, delta);
  }

  async function add() {
    const cents = amountToCents(newAmt);
    if (!newCat) { err = "Elige una categoría."; return; }
    if (cents === null || cents <= 0) { err = "Escribe un límite válido."; return; }
    busy = true; err = "";
    try {
      await api.setBudget(app.month, newCat, cents);
      newCat = null; newAmt = "";
      await load();
    } catch (e) {
      err = errMsg(e);
    } finally {
      busy = false;
    }
  }

  async function saveEdit(catId: number) {
    const cents = amountToCents(editAmt);
    if (cents === null || cents <= 0) { err = "Escribe un límite válido."; return; }
    busy = true; err = "";
    try {
      await api.setBudget(app.month, catId, cents);
      editCat = null;
      await load();
    } catch (e) {
      err = errMsg(e);
    } finally {
      busy = false;
    }
  }

  async function remove(b: BudgetRow) {
    if (
      !(await askConfirm(`¿Quitar el presupuesto de "${b.category_name}"? (no borra movimientos)`))
    )
      return;
    try {
      await api.setBudget(app.month, b.category_id, 0);
      await load();
    } catch (e) {
      err = errMsg(e);
    }
  }

  async function copyPrev() {
    busy = true; err = "";
    try {
      const n = await api.copyBudgets(shiftMonth(app.month, -1), app.month);
      if (n === 0) err = "El mes anterior no tiene presupuestos que copiar.";
      await load();
    } catch (e) {
      err = errMsg(e);
    } finally {
      busy = false;
    }
  }
</script>

<div class="spread">
  <div>
    <h1>Presupuestos</h1>
    <p class="muted small">{monthLabel(app.month)} · límites de gasto por categoría</p>
  </div>
  <div class="row controls">
    <button class="ghost" onclick={() => move(-1)} aria-label="Mes anterior">←</button>
    <button class="ghost" onclick={() => move(1)} aria-label="Mes siguiente">→</button>
    <button class="ghost" disabled={busy} onclick={() => void copyPrev()}>Copiar del mes anterior</button>
  </div>
</div>

{#if err}<div class="error-box">{err}</div>{/if}

<div class="card add">
  <h2>Añadir presupuesto</h2>
  <div class="row">
    <select bind:value={newCat}>
      <option value={null}>Categoría de gasto…</option>
      {#each expCats as c (c.id)}<option value={c.id}>{c.icon} {c.name}</option>{/each}
    </select>
    <input placeholder={`Límite en ${baseCurrency()}`} bind:value={newAmt} inputmode="decimal" />
    <button class="primary" disabled={busy} onclick={() => void add()}>Definir</button>
  </div>
</div>

<div class="card">
  {#if rows.length === 0}
    <p class="empty">
      Sin presupuestos este mes. Define límites para controlar en qué se va tu pisto.
    </p>
  {:else}
    <div class="summary small muted">
      Presupuestado: <b>{money(budgeted, baseCurrency())}</b> ·
      Gastado: <b>{money(spent, baseCurrency())}</b> ·
      Disponible: <b class:amount-neg={budgeted - spent < 0} class:amount-pos={budgeted - spent >= 0}>
        {money(budgeted - spent, baseCurrency())}
      </b>
    </div>
    {#each rows as b (b.category_id)}
      <div class="brow">
        <div class="spread">
          <span class="name">{b.category_icon} {b.category_name}</span>
          <span class="row small">
            {#if editCat === b.category_id}
              <input
                class="edit"
                bind:value={editAmt}
                inputmode="decimal"
                onkeydown={(e) => e.key === "Enter" && void saveEdit(b.category_id)}
              />
              <button class="primary" disabled={busy} onclick={() => void saveEdit(b.category_id)}>OK</button>
              <button class="ghost" aria-label="Cancelar edición" onclick={() => (editCat = null)}>✕</button>
            {:else}
              <span class="muted">
                {money(b.spent_cents, baseCurrency())} / {money(b.limit_cents, baseCurrency())}
              </span>
              <span
                class="chip"
                class:bad={b.pct >= 100}
                class:warn={b.pct >= 80 && b.pct < 100}
              >{Math.round(b.pct)}%</span>
              <button class="ghost" aria-label="Editar límite" onclick={() => (editCat = b.category_id, editAmt = centsToAmount(b.limit_cents))}>✏️</button>
              <button class="ghost danger" aria-label="Quitar presupuesto" onclick={() => void remove(b)}>🗑️</button>
            {/if}
          </span>
        </div>
        <div class="bar">
          <span
            style="width: {Math.min(100, Math.round(b.pct))}%;
                   background: {b.pct >= 100 ? 'var(--danger)' : b.pct >= 80 ? 'var(--accent)' : 'var(--brand)'}"
          ></span>
        </div>
      </div>
    {/each}
  {/if}
</div>

<style>
  .add { margin-bottom: .8rem; }
  .add select { flex: 2; }
  .add input { flex: 1; min-width: 140px; }
  .summary { margin-bottom: .8rem; }
  .brow { margin-bottom: .8rem; }
  .name { font-weight: 600; }
  .edit { width: 110px; text-align: right; }
</style>
