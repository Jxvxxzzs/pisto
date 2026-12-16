<script lang="ts">
  import { api } from "#lib/api";
  import { amountToCents, errMsg } from "#lib/format";
  import { app, loadApp } from "#lib/state.svelte";

  let step = $state(1);
  let currency = $state("USD");
  let accountName = $state("Efectivo");
  let initial = $state("0");
  let err = $state("");
  let busy = $state(false);

  const COMMON = ["USD", "EUR", "BTC", "MXN", "CRC", "GTQ", "HNL", "NIO", "PAB", "COP"];

  async function finish() {
    const cents = amountToCents(initial);
    if (cents === null) {
      err = "Escribe un monto válido, por ejemplo 125.50";
      return;
    }
    busy = true;
    err = "";
    try {
      await api.setSetting("base_currency", currency);
      await api.createAccount({
        name: accountName.trim() || "Efectivo",
        kind: "cash",
        currency,
        initial_balance_cents: cents,
        color: "#0f5c4c",
      });
      await loadApp();
    } catch (e) {
      err = errMsg(e);
    } finally {
      busy = false;
    }
  }
</script>

<div class="card onb">
  <h1>👋 Bienvenido a Pisto</h1>
  <p class="muted">
    Finanzas personales locales: sin banco, sin anuncios y sin cuenta.
    Todo se guarda en esta computadora.
  </p>

  {#if step === 1}
    <h2>¿Con qué moneda administras?</h2>
    <div class="row chips">
      {#each COMMON as c (c)}
        <button class="chip-btn" class:sel={currency === c} onclick={() => (currency = c)}>
          {c}
        </button>
      {/each}
    </div>
    <div class="grid mt">
      <div>
        <label for="cur-custom">Otra moneda (código)</label>
        <input
          id="cur-custom"
          maxlength="6"
          placeholder="USD"
          value={currency}
          onchange={(e) => (currency = e.currentTarget.value.toUpperCase())}
        />
      </div>
      <div class="spread acciones">
        <span class="muted">Podrás cambiar esto luego en Ajustes.</span>
        <button class="primary" onclick={() => (step = 2)}>Siguiente</button>
      </div>
    </div>
  {:else}
    <h2>Tu primera cuenta</h2>
    <div class="grid mt">
      <div>
        <label for="acc-name">Nombre</label>
        <input id="acc-name" bind:value={accountName} placeholder="Efectivo" />
      </div>
      <div>
        <label for="acc-init">Saldo actual ({currency})</label>
        <input id="acc-init" bind:value={initial} inputmode="decimal" placeholder="0.00" />
      </div>
      {#if err}<div class="error-box">{err}</div>{/if}
      <div class="row spread acciones">
        <button class="ghost" onclick={() => (step = 1)}>Atrás</button>
        <button class="primary" disabled={busy} onclick={() => void finish()}>
          {busy ? "Creando…" : "Empezar a usar Pisto"}
        </button>
      </div>
    </div>
  {/if}
</div>

<style>
  .onb { max-width: 520px; margin: 8vh auto 0; }
  .chips { gap: 0.5rem; flex-wrap: wrap; }
  .chip-btn {
    border-radius: 999px;
    padding: 0.35rem 0.9rem;
    font-size: 0.9rem;
  }
  .chip-btn.sel {
    background: var(--brand);
    color: var(--brand-ink);
    border-color: var(--brand);
  }
  .mt { margin-top: 0.8rem; }
  .acciones { gap: 0.6rem; }
</style>
