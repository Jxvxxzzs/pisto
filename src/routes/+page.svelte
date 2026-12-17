<script lang="ts">
  import { api } from "#lib/api";
  import { money, monthLabel, shiftMonth, dayLabel, errMsg } from "#lib/format";
  import { app, baseCurrency } from "#lib/state.svelte";
  import Onboarding from "#lib/components/Onboarding.svelte";
  import type { Dashboard } from "#lib/types";

  let data = $state<Dashboard | null>(null);
  let err = $state("");
  let seq = $state(0); // guarda contra respuestas fuera de orden

  async function load() {
    const my = ++seq;
    err = "";
    try {
      const res = await api.dashboard(app.month);
      if (my !== seq) return;
      data = res;
    } catch (e) {
      if (my !== seq) return;
      err = errMsg(e);
    }
  }

  $effect(() => {
    void app.ready;
    void app.month;
    void app.accounts.length;
    void load();
  });

  function move(delta: number) {
    app.month = shiftMonth(app.month, delta);
  }

  const maxDaily = $derived(
    data ? Math.max(1, ...data.daily.map((d) => d.expense_cents)) : 1,
  );
</script>

{#if app.accounts.length === 0}
  <Onboarding />
{:else if data}
  <div class="hero">
    <span class="eyebrow">Resumen del mes</span>
    <h1>{monthLabel(data.month)}</h1>
    <p class="lead">
      Finanzas en {baseCurrency()} — sin banco, sin anuncios, sin internet.
    </p>
  </div>

  <div class="row controls">
    <button class="ghost" onclick={() => move(-1)} aria-label="Mes anterior">←</button>
    <button class="ghost" onclick={() => app.month = shiftMonth(app.month, 0)} aria-label="Mes actual" title="Mes actual">●</button>
    <button class="ghost" onclick={() => move(1)} aria-label="Mes siguiente">→</button>
  </div>

  {#if err}<div class="error-box">{err}</div>{/if}

  <div class="grid cards">
    <div class="card">
      <div class="kicker">Ingresos del mes</div>
      <div class="big amount-pos">{money(data.income_cents, data.base_currency)}</div>
      <div class="small muted">Mes anterior: {money(data.prev_income_cents, data.base_currency)}</div>
    </div>
    <div class="card">
      <div class="kicker">Gastos del mes</div>
      <div class="big amount-neg">{money(data.expense_cents, data.base_currency)}</div>
      <div class="small muted">Mes anterior: {money(data.prev_expense_cents, data.base_currency)}</div>
    </div>
    <div class="card">
      <div class="kicker">Balance del mes</div>
      <div class="big" class:amount-pos={data.net_cents >= 0} class:amount-neg={data.net_cents < 0}>
        {money(data.net_cents, data.base_currency)}
      </div>
      <div class="small muted">{data.txn_count} movimientos</div>
    </div>
    <div class="card safe">
      <div class="kicker">Seguro para gastar</div>
      <div class="big">{money(data.safe_to_spend_cents, data.base_currency)}</div>
      <div class="small muted">Proyección: {money(data.projected_cents, data.base_currency)}</div>
    </div>
  </div>

  <div class="grid two">
    <div class="card">
      <div class="card-head">
        <h2>Gasto por día</h2>
      </div>
      {#if data.daily.length === 0}
        <p class="empty">Sin movimientos este mes.</p>
      {:else}
        <div class="days">
          {#each data.daily as d (d.day)}
            <div class="day" title="{dayLabel(d.day)}: {money(d.expense_cents, data!.base_currency)}">
              <div class="bar vert">
                <span style="height: {Math.round((d.expense_cents / maxDaily) * 100)}%"></span>
              </div>
              <div class="small muted dl">{d.day.slice(-2)}</div>
            </div>
          {/each}
        </div>
      {/if}
    </div>

    <div class="card">
      <div class="card-head">
        <h2>Presupuestos del mes</h2>
      </div>
      {#if data.budgets.length === 0}
        <p class="empty">
          Sin presupuestos.
          <a href="/presupuestos">Definir uno</a>
        </p>
      {:else}
        {#each data.budgets.slice(0, 5) as b (b.category_id)}
          <div class="brow">
            <div class="spread">
              <span>{b.category_icon} {b.category_name}</span>
              <span class="small muted">
                {money(b.spent_cents, data!.base_currency)} / {money(b.limit_cents, data!.base_currency)}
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
        {#if data.budgets.length > 5}
          <p class="small"><a href="/presupuestos">Ver todos ({data.budgets.length})</a></p>
        {/if}
      {/if}
    </div>
  </div>

  <div class="grid two">
    <div class="card">
      <div class="card-head">
        <h2>Mayores categorías</h2>
      </div>
      {#if data.categories.length === 0}
        <p class="empty">Aún no hay gastos registrados.</p>
      {:else}
        {#each data.categories.slice(0, 6) as c (c.category_id ?? c.name)}
          <div class="brow">
            <div class="spread">
              <span><span class="dot" style="background: {c.color}"></span> {c.name}</span>
              <span>{money(c.total_cents, data!.base_currency)} · {c.pct.toFixed(0)}%</span>
            </div>
            <div class="bar">
              <span style="width: {Math.round(c.pct)}%; background: {c.color}"></span>
            </div>
          </div>
        {/each}
      {/if}
    </div>

    <div class="card">
      <div class="card-head spread">
        <h2>Últimos movimientos</h2>
        <a class="small ghost" href="/movimientos">Ver todo</a>
      </div>
      {#if data.recent.length === 0}
        <p class="empty">
          Nada registrado todavía.
          <a href="/movimientos">Añadir un movimiento</a>
        </p>
      {:else}
        <table>
          <tbody>
            {#each data.recent as t (t.id)}
              <tr>
                <td class="small muted">{dayLabel(t.occurred_on)}</td>
                <td>
                  {t.category_icon ?? "•"} {t.note || t.category_name || "Movimiento"}
                  <span class="small muted">· {t.account_name}</span>
                </td>
                <td class="right" class:amount-pos={t.kind === "income"} class:amount-neg={t.kind !== "income"}>
                  {t.kind === "income" ? "+" : "−"}{money(t.amount_base_cents, data!.base_currency)}
                </td>
              </tr>
            {/each}
          </tbody>
        </table>
      {/if}
      <div class="goals small muted">
        🎯 Metas: {money(data.goals_saved_cents, data.base_currency)} ahorrados
        {#if data.goals_target_cents > 0}
          de {money(data.goals_target_cents, data.base_currency)}
        {/if}
      </div>
    </div>
  </div>
{/if}

<style>
  .hero { margin: 0 0 1.4rem; }
  .eyebrow {
    display: inline-flex; align-items: center; gap: 0.4rem;
    font-size: 0.68rem; font-weight: 700; letter-spacing: 0.14em; text-transform: uppercase;
    color: var(--brand); background: var(--brand-soft);
    padding: 0.3rem 0.65rem; border-radius: 9px;
    margin-bottom: 0.75rem;
  }
  .hero h1 {
    font-size: clamp(2.1rem, 7vw, 2.8rem);
    line-height: 1;
    letter-spacing: -0.045em;
    margin: 0 0 0.55rem;
  }
  .lead { max-width: 56ch; margin: 0; font-size: 0.95rem; color: var(--ink-soft); }

  .cards { grid-template-columns: repeat(auto-fit, minmax(170px, 1fr)); margin-top: 0.5rem; }
  .big { font-size: 1.5rem; font-weight: 700; margin-top: 0.15rem; }
  .safe { border-top: 3px solid var(--accent); }
  .two { grid-template-columns: 1fr 1fr; }
  @media (max-width: 860px) { .two { grid-template-columns: 1fr; } }

  .kicker { font-size: 0.72rem; color: var(--muted); text-transform: uppercase; letter-spacing: 0.05em; margin-bottom: 0.25rem; }
  .card-head { display: flex; align-items: center; justify-content: space-between; margin-bottom: 0.75rem; }
  .card-head h2 { font-size: 1rem; margin: 0; font-family: var(--display); }
  .card-head a.ghost { font-size: 0.78rem; padding: 0.2rem 0.5rem; min-height: auto; border-radius: 9px; }

  .controls { gap: 0.4rem; }
  .controls button { min-height: 36px; padding: 0 0.7rem; font-size: 1.1rem; border-radius: 11px; }

  .days {
    display: flex;
    gap: 4px;
    align-items: flex-end;
    height: 110px;
    margin-top: 0.6rem;
  }
  .day { flex: 1; display: flex; flex-direction: column; align-items: center; gap: 2px; height: 100%; }
  .bar.vert { flex: 1; width: 100%; display: flex; align-items: flex-end; }
  .bar.vert > span { width: 100%; background: var(--brand); min-height: 2px; }
  .dl { font-size: 0.65rem; }

  .brow { margin-bottom: 0.7rem; }
  .dot {
    display: inline-block;
    width: 9px; height: 9px;
    border-radius: 10px;
    margin-right: 6px;
  }
  .right { text-align: right; white-space: nowrap; }
  .goals { margin-top: 0.8rem; border-top: 1px solid var(--line); padding-top: 0.5rem; }
</style>
