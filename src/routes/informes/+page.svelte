<script lang="ts">
  import { api } from "#lib/api";
  import { money, monthLabel, shiftMonth, errMsg, monthLabel as ml } from "#lib/format";
  import { app } from "#lib/state.svelte";
  import type { Report } from "#lib/types";

  let rep = $state<Report | null>(null);
  let monthsBack = $state(6);
  let err = $state("");
  let busy = $state(false);
  let csvMsg = $state("");
  let seq = $state(0); // guarda contra respuestas fuera de orden

  async function load() {
    const my = ++seq;
    err = "";
    try {
      const res = await api.report(app.month, monthsBack);
      if (my !== seq) return;
      rep = res;
    } catch (e) {
      if (my !== seq) return;
      err = errMsg(e);
    }
  }

  $effect(() => {
    void app.ready; void app.month; void monthsBack;
    void load();
  });

  const maxTrend = $derived(
    rep ? Math.max(1, ...rep.trend.map((t) => Math.max(t.income_cents, t.expense_cents))) : 1,
  );
  const maxCat = $derived(
    rep ? Math.max(1, ...rep.categories.map((c) => c.total_cents)) : 1,
  );

  async function exportCsv() {
    busy = true; err = ""; csvMsg = "";
    try {
      const path = await api.exportCsv(null);
      csvMsg = "CSV guardado en " + path;
    } catch (e) {
      const m = String(e);
      if (!m.includes("cancelado")) err = errMsg(e);
    } finally {
      busy = false;
    }
  }

  function move(delta: number) {
    app.month = shiftMonth(app.month, delta);
  }
</script>

<div class="spread">
  <div>
    <h1>Informes</h1>
    <p class="muted small">{rep ? monthLabel(rep.month) : ""} · en {rep?.base_currency ?? ""}</p>
  </div>
  <div class="row controls">
    <button class="ghost" onclick={() => move(-1)} aria-label="Mes anterior">←</button>
    <button class="ghost" onclick={() => move(1)} aria-label="Mes siguiente">→</button>
    <select bind:value={monthsBack}>
      <option value={6}>Últimos 6 meses</option>
      <option value={12}>Últimos 12 meses</option>
    </select>
    <button class="primary" disabled={busy} onclick={() => void exportCsv()}>⬇ Exportar CSV</button>
  </div>
</div>

{#if err}<div class="error-box">{err}</div>{/if}
{#if csvMsg}<div class="card ok-box small">{csvMsg}</div>{/if}

{#if rep}
  <div class="grid two">
    <div class="card">
      <h2>Ingresos vs gastos</h2>
      <div class="kv">
        <span class="muted">Ingresos</span>
        <b class="amount-pos">{money(rep.income_cents, rep.base_currency)}</b>
      </div>
      <div class="kv">
        <span class="muted">Gastos</span>
        <b class="amount-neg">{money(rep.expense_cents, rep.base_currency)}</b>
      </div>
      <div class="kv">
        <span class="muted">Resultado</span>
        <b class:amount-pos={rep.income_cents - rep.expense_cents >= 0}
           class:amount-neg={rep.income_cents - rep.expense_cents < 0}>
          {money(rep.income_cents - rep.expense_cents, rep.base_currency)}
        </b>
      </div>
      <div class="kv">
        <span class="muted">Tasa de ahorro</span>
        <b>{rep.income_cents > 0
          ? Math.round(((rep.income_cents - rep.expense_cents) / rep.income_cents) * 100)
          : 0}%</b>
      </div>
    </div>

    <div class="card">
      <h2>Tendencia de {rep.trend.length} meses</h2>
      {#if rep.trend.length === 0}
        <p class="empty">Sin datos todavía.</p>
      {:else}
        <div class="trend">
          {#each rep.trend as t (t.month)}
            <div class="tcol" title="{ml(t.month)}: +{money(t.income_cents, rep!.base_currency)} / −{money(t.expense_cents, rep!.base_currency)}">
              <div class="pairs">
                <div class="bar vert"><span class="inc" style="height: {Math.round((t.income_cents / maxTrend) * 100)}%"></span></div>
                <div class="bar vert"><span class="exp" style="height: {Math.round((t.expense_cents / maxTrend) * 100)}%"></span></div>
              </div>
              <div class="small muted lbl">{t.month.slice(5)}/{t.month.slice(2, 4)}</div>
            </div>
          {/each}
        </div>
        <div class="legend small muted">
          <span class="dot inc-dot"></span> ingresos
          <span class="dot exp-dot"></span> gastos
        </div>
      {/if}
    </div>
  </div>

  <div class="card">
    <h2>Gastos por categoría</h2>
    {#if rep.categories.length === 0}
      <p class="empty">Sin gastos este mes.</p>
    {:else}
      {#each rep.categories as c (c.category_id ?? c.name)}
        <div class="brow">
          <div class="spread">
            <span><span class="dot cat-dot" style="background: {c.color}"></span>{c.name} <span class="small muted">({c.count})</span></span>
            <span>{money(c.total_cents, rep!.base_currency)} · {c.pct.toFixed(0)}%</span>
          </div>
          <div class="bar">
            <span style="width: {Math.round((c.total_cents / maxCat) * 100)}%; background: {c.color}"></span>
          </div>
        </div>
      {/each}
    {/if}
  </div>
{/if}

<style>
  .two { grid-template-columns: 1fr 1fr; margin-bottom: .8rem; }
  @media (max-width: 860px) { .two { grid-template-columns: 1fr; } }
  .kv {
    display: flex; justify-content: space-between;
    padding: .35rem 0; border-bottom: 1px solid var(--line);
  }
  .kv:last-child { border-bottom: none; }
  .trend { display: flex; gap: 6px; align-items: flex-end; height: 130px; margin-top: .5rem; }
  .tcol { flex: 1; display: flex; flex-direction: column; height: 100%; }
  .pairs { flex: 1; display: flex; gap: 2px; align-items: flex-end; }
  .pairs .bar { flex: 1; display: flex; align-items: flex-end; }
  .bar.vert > span { width: 100%; min-height: 2px; }
  .inc { background: var(--ok); }
  .exp { background: var(--danger); }
  .lbl { text-align: center; font-size: .62rem; }
  .legend { margin-top: .4rem; display: flex; gap: 1rem; align-items: center; }
  .dot { display: inline-block; width: 9px; height: 9px; border-radius: 10px; }
  .controls { gap: 0.4rem; }
  .controls button { min-height: 36px; padding: 0 0.7rem; font-size: 1.1rem; border-radius: 11px; }
  .cat-dot { margin-right: 4px; }
  .inc-dot { background: var(--ok); }
  .exp-dot { background: var(--danger); }
  .brow { margin-bottom: .7rem; }
  .ok-box { border-left: 4px solid var(--ok); margin-bottom: .8rem; word-break: break-all; }
</style>
