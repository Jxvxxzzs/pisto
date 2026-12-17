<script lang="ts">
  import { api } from "#lib/api";
  import { amountToCents, centsToAmount, money, errMsg } from "#lib/format";
  import { app, baseCurrency, refreshAccounts, refreshRates } from "#lib/state.svelte";
  import { askConfirm, isValidCurrency } from "#lib/ask";
  import Modal from "#lib/components/Modal.svelte";
  import type { AccountRow } from "#lib/types";

  let err = $state("");
  let busy = $state(false);

  let open = $state(false);
  let editingId = $state<number | null>(null);
  let aName = $state("");
  let aKind = $state("cash");
  let aCurrency = $state("USD");
  let aInit = $state("0");
  let aColor = $state("#0f5c4c");
  let formErr = $state("");

  const KINDS = [
    { id: "cash", label: "Efectivo", icon: "💵" },
    { id: "bank", label: "Banco", icon: "🏦" },
    { id: "card", label: "Tarjeta", icon: "💳" },
    { id: "savings", label: "Ahorro", icon: "🐖" },
  ];

  const COLORS = ["#0f5c4c", "#2b3a8f", "#e8a13a", "#c0392b", "#6d4fa1", "#5b6b73"];
  const SWATCH_NAMES = ["Verde", "Azul", "Ámbar", "Rojo", "Morado", "Gris"];

  const totalBase = $derived(app.accounts.reduce((s, a) => s + a.balance_base_cents, 0));
  const missingRates = $derived(
    [...new Set(app.accounts.map((a) => a.currency))].filter(
      (c) => c !== baseCurrency() && !app.rates.some((r) => r.currency === c),
    ),
  );

  function kindIcon(kind: string): string {
    return KINDS.find((k) => k.id === kind)?.icon ?? "👛";
  }
  function kindLabel(kind: string): string {
    return KINDS.find((k) => k.id === kind)?.label ?? kind;
  }

  function openNew() {
    editingId = null;
    aName = "";
    aKind = "cash";
    aCurrency = baseCurrency();
    aInit = "0";
    aColor = COLORS[app.accounts.length % COLORS.length];
    formErr = "";
    open = true;
  }

  function openEdit(a: AccountRow) {
    editingId = a.id;
    aName = a.name;
    aKind = a.kind;
    aCurrency = a.currency;
    aInit = centsToAmount(a.initial_balance_cents);
    aColor = a.color;
    formErr = "";
    open = true;
  }

  async function save() {
    const cents = amountToCents(aInit);
    if (!aName.trim()) { formErr = "Ponle un nombre a la cuenta."; return; }
    if (cents === null) { formErr = "Escribe un saldo inicial válido."; return; }
    if (!isValidCurrency(aCurrency)) { formErr = "La moneda debe ser 3 a 6 letras (USD, EUR…)."; return; }
    busy = true; formErr = "";
    const input = {
      name: aName.trim(),
      kind: aKind,
      currency: aCurrency.toUpperCase(),
      initial_balance_cents: cents,
      color: aColor,
    };
    try {
      if (editingId) await api.updateAccount(editingId, input);
      else await api.createAccount(input);
      open = false;
      await refreshAccounts();
      await refreshRates();
    } catch (e) {
      formErr = errMsg(e);
    } finally {
      busy = false;
    }
  }

  async function remove(a: AccountRow) {
    const n = a.txn_count;
    const extra = n > 0 ? ` Tiene ${n} movimientos que también se borrarán.` : "";
    if (!(await askConfirm(`¿Borrar la cuenta "${a.name}"?${extra}`))) return;
    err = "";
    try {
      await api.deleteAccount(a.id);
      await refreshAccounts();
    } catch (e) {
      err = errMsg(e);
    }
  }
</script>

<div class="spread">
  <div>
    <h1>Cuentas</h1>
    <p class="muted small">Efectivo, banco, tarjetas… sin conectar nada a internet</p>
  </div>
  <button class="primary" onclick={() => openNew()}>+ Nueva cuenta</button>
</div>

{#if missingRates.length > 0}
  <div class="card warn-box">
    Hay cuentas en {missingRates.join(", ")} pero falta la tasa de cambio.
    <a href="/ajustes" class="small">Definir tasas</a>
  </div>
{/if}

{#if err}<div class="error-box">{err}</div>{/if}

{#if app.accounts.length === 0}
  <div class="card empty">Aún no hay cuentas. Crea la primera para empezar.</div>
{:else}
  <div class="grid cards">
    {#each app.accounts as a (a.id)}
      <div class="card acc" style="border-top: 3px solid {a.color}">
        <div class="spread">
          <h2 style="font-size:0.95rem">{kindIcon(a.kind)} {a.name}</h2>
          <span class="chip">{a.currency}</span>
        </div>
        <div class="small muted">{kindLabel(a.kind)}</div>
        <div class="bal" class:amount-neg={a.balance_base_cents < 0}>
          {money(a.balance_base_cents, baseCurrency())}
        </div>
        <div class="small muted">
          {#if a.currency !== baseCurrency()}
            {money(a.balance_cents, a.currency)} · tasa {a.currency}→{baseCurrency()}:
            {(app.rates.find((r) => r.currency === a.currency)?.rate ?? 0).toFixed(4)}
          {:else}
            saldo actual
          {/if}
          · {a.txn_count} movimientos
        </div>
        <div class="row mt">
          <button class="ghost" onclick={() => openEdit(a)}>Editar</button>
          <button class="ghost danger" onclick={() => void remove(a)}>Borrar</button>
        </div>
      </div>
    {/each}
  </div>
  <div class="card total mt2">
    <span>Patrimonio total ({baseCurrency()})</span>
    <b class:amount-neg={totalBase < 0}>{money(totalBase, baseCurrency())}</b>
  </div>
{/if}

<Modal bind:open title={editingId ? "Editar cuenta" : "Nueva cuenta"}>
  <div class="grid">
    <div>
      <label for="a-name">Nombre</label>
      <input id="a-name" bind:value={aName} placeholder="Ej. Efectivo en casa" />
    </div>
    <div class="grid2">
      <div>
        <label for="a-kind">Tipo</label>
        <select id="a-kind" bind:value={aKind}>
          {#each KINDS as k (k.id)}<option value={k.id}>{k.icon} {k.label}</option>{/each}
        </select>
      </div>
      <div>
        <label for="a-cur">Moneda</label>
        <input id="a-cur" bind:value={aCurrency} maxlength="6" />
      </div>
    </div>
    <div>
      <label for="a-init">Saldo inicial ({aCurrency})</label>
      <input id="a-init" bind:value={aInit} inputmode="decimal" />
    </div>
    <div>
      <span class="lbl">Color</span>
      <div class="row swatches">
        {#each COLORS as c, i (c)}
          <button
            class="swatch" class:sel={aColor === c}
            style="background: {c}" onclick={() => (aColor = c)}
            aria-label={SWATCH_NAMES[i]}
          ></button>
        {/each}
      </div>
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
  .cards { grid-template-columns: repeat(auto-fill, minmax(250px, 1fr)); }
  .bal { font-size: 1.4rem; font-weight: 700; margin: 0.3rem 0; }
  .mt { margin-top: 0.5rem; }
  .mt2 { margin-top: 0.8rem; display: flex; justify-content: space-between; align-items: center; }
  .grid2 { display: grid; grid-template-columns: 1fr 1fr; gap: 0.7rem; }
  .warn-box { border-left: 4px solid var(--accent); margin-bottom: 0.8rem; }
  .swatches { gap: 0.5rem; }
  .swatch { width: 32px; height: 32px; border-radius: 12px; border: 2px solid transparent; padding: 0; cursor: pointer; }
  .lbl { font-size: 0.8rem; color: var(--muted); display: block; margin-bottom: 0.2rem; text-transform: uppercase; letter-spacing: 0.05em; }
  .swatch.sel { border-color: var(--ink); box-shadow: 0 0 0 2px var(--surface); }
</style>
