<script lang="ts">
  import { api } from "#lib/api";
  import { amountToCents, centsToAmount, money, errMsg } from "#lib/format";
  import { baseCurrency } from "#lib/state.svelte";
  import { askConfirm } from "#lib/ask";
  import Modal from "#lib/components/Modal.svelte";
  import type { Goal } from "#lib/types";

  let goals = $state<Goal[]>([]);
  let err = $state("");
  let busy = $state(false);

  // nueva meta
  let open = $state(false);
  let gName = $state("");
  let gTarget = $state("");
  let gDeadline = $state("");
  let gColor = $state("#0f5c4c");
  let formErr = $state("");

  // aporte
  let contribGoal = $state<number | null>(null);
  let contribAmt = $state("");

  const COLORS = ["#0f5c4c", "#e8a13a", "#2b3a8f", "#c0392b", "#6d4fa1", "#2e7d32"];
  const SWATCH_NAMES = ["Verde", "Ámbar", "Azul", "Rojo", "Morado", "Verde claro"];

  async function load() {
    err = "";
    try {
      goals = await api.listGoals();
    } catch (e) {
      err = errMsg(e);
    }
  }

  $effect(() => {
    void load();
  });

  function openNew() {
    gName = ""; gTarget = ""; gDeadline = "";
    gColor = COLORS[goals.length % COLORS.length];
    formErr = "";
    open = true;
  }

  async function save() {
    const cents = amountToCents(gTarget);
    if (!gName.trim()) { formErr = "Ponle un nombre a la meta."; return; }
    if (cents === null || cents <= 0) { formErr = "Escribe un monto objetivo válido."; return; }
    busy = true; formErr = "";
    try {
      await api.createGoal({
        name: gName.trim(),
        target_cents: cents,
        deadline: gDeadline || null,
        color: gColor,
      });
      open = false;
      await load();
    } catch (e) {
      formErr = errMsg(e);
    } finally {
      busy = false;
    }
  }

  async function contribute(g: Goal, sign: 1 | -1) {
    const cents = amountToCents(contribAmt);
    if (cents === null || cents <= 0) { err = "Escribe cuánto quieres aportar."; return; }
    busy = true; err = "";
    try {
      await api.contributeGoal(g.id, sign * cents);
      contribGoal = null; contribAmt = "";
      await load();
    } catch (e) {
      err = errMsg(e);
    } finally {
      busy = false;
    }
  }

  async function remove(g: Goal) {
    if (!(await askConfirm(`¿Borrar la meta "${g.name}"?`))) return;
    try {
      await api.deleteGoal(g.id);
      await load();
    } catch (e) {
      err = errMsg(e);
    }
  }

  function daysLeft(deadline: string | null): string {
    if (!deadline) return "";
    const d = Math.ceil((new Date(deadline + "T23:59:59").getTime() - Date.now()) / 86400000);
    if (d < 0) return "vencida";
    if (d === 0) return "¡hoy!";
    return `${d} días`;
  }
</script>

<div class="spread">
  <div>
    <h1>Metas de ahorro</h1>
    <p class="muted small">Aparta pisto poco a poco para lo que importa</p>
  </div>
  <button class="primary" onclick={() => openNew()}>+ Nueva meta</button>
</div>

{#if err}<div class="error-box">{err}</div>{/if}

{#if goals.length === 0}
  <div class="card empty">
    Aún no tienes metas. Crea una: un viaje, un colchón de emergencia, un teléfono…
  </div>
{:else}
  <div class="grid cards">
    {#each goals as g (g.id)}
      <div class="card goal" style="border-top: 3px solid {g.color}">
        <div class="spread">
          <h2>{g.name}</h2>
          <span class="chip" class:ok-chip={g.pct >= 100}>{Math.round(g.pct)}%</span>
        </div>
        <div class="bar"><span style="width: {Math.min(100, Math.round(g.pct))}%; background: {g.color}"></span></div>
        <div class="row small muted spread mt">
          <span>{money(g.saved_cents, baseCurrency())} de {money(g.target_cents, baseCurrency())}</span>
          {#if g.deadline}<span>📅 {daysLeft(g.deadline)}</span>{/if}
        </div>

        {#if contribGoal === g.id}
          <div class="row mt">
            <input bind:value={contribAmt} inputmode="decimal" placeholder="Monto" />
            <button class="primary" disabled={busy} onclick={() => void contribute(g, 1)}>Apartar</button>
            <button class="ghost" aria-label="Retirar monto" title="Retirar" onclick={() => void contribute(g, -1)}>−</button>
            <button class="ghost" aria-label="Cerrar aportación" onclick={() => (contribGoal = null)}>✕</button>
          </div>
        {:else}
          <div class="row mt">
            <button onclick={() => (contribGoal = g.id, contribAmt = "")}>Apartar…</button>
            <button class="ghost" aria-label="Borrar meta" title="Borrar" onclick={() => void remove(g)}>🗑️</button>
          </div>
        {/if}
      </div>
    {/each}
  </div>
{/if}

<Modal bind:open title="Nueva meta">
  <div class="grid">
    <div>
      <label for="g-name">Nombre</label>
      <input id="g-name" bind:value={gName} placeholder="Ej. Colchón de emergencia" />
    </div>
    <div class="grid2">
      <div>
        <label for="g-target">Monto objetivo ({baseCurrency()})</label>
        <input id="g-target" bind:value={gTarget} inputmode="decimal" placeholder="0.00" />
      </div>
      <div>
        <label for="g-deadline">Fecha límite (opcional)</label>
        <input id="g-deadline" type="date" bind:value={gDeadline} />
      </div>
    </div>
    <div>
      <span class="lbl">Color</span>
      <div class="row">
        {#each COLORS as c, i (c)}
          <button
            class="swatch"
            class:sel={gColor === c}
            style="background: {c}"
            onclick={() => (gColor = c)}
            aria-label={SWATCH_NAMES[i]}
          ></button>
        {/each}
      </div>
    </div>
    {#if formErr}<div class="error-box">{formErr}</div>{/if}
    <div class="row spread">
      <button class="ghost" onclick={() => (open = false)}>Cancelar</button>
      <button class="primary" disabled={busy} onclick={() => void save()}>
        {busy ? "Guardando…" : "Crear meta"}
      </button>
    </div>
  </div>
</Modal>

<style>
  .cards { grid-template-columns: repeat(auto-fill, minmax(260px, 1fr)); }
  .mt { margin-top: .5rem; }
  .ok-chip { background: var(--brand); color: var(--brand-ink); }
  .grid2 { display: grid; grid-template-columns: 1fr 1fr; gap: .7rem; }
  .lbl { font-size: .85rem; color: var(--muted); display: block; margin-bottom: .2rem; }
  .swatch {
    width: 28px; height: 28px;
    border-radius: 50%;
    border: 2px solid transparent;
    padding: 0;
  }
  .swatch.sel { border-color: var(--ink); }
  .goal input { width: 110px; }
</style>
