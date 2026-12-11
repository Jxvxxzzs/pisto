<script lang="ts">
  import "../app.css";
  import { page } from "$app/state";
  import { app, loadApp } from "$lib/state.svelte";
  import { monthLabel } from "$lib/format";

  let { children } = $props();

  let mounted = $state(false);
  $effect(() => {
    if (!mounted) {
      mounted = true;
      void loadApp();
    }
  });

  const nav = [
    { href: "/", label: "Inicio", icon: "🏠" },
    { href: "/movimientos", label: "Movimientos", icon: "🧾" },
    { href: "/presupuestos", label: "Presupuestos", icon: "🧮" },
    { href: "/metas", label: "Metas", icon: "🎯" },
    { href: "/cuentas", label: "Cuentas", icon: "👛" },
    { href: "/informes", label: "Informes", icon: "📊" },
    { href: "/ajustes", label: "Ajustes", icon: "⚙️" },
  ];

  function active(href: string): boolean {
    return href === "/" ? page.url.pathname === "/" : page.url.pathname.startsWith(href);
  }
</script>

{#if !app.ready}
  <div class="boot">
    {#if app.error}
      <div class="card error-box">No se pudo abrir la base de datos: {app.error}</div>
    {:else}
      <p class="muted">Abriendo Pisto…</p>
    {/if}
  </div>
{:else}
  <div class="shell">
    <aside class="side">
      <div class="brand">
        <span class="logo">🪙</span>
        <div>
          <strong>Pisto</strong>
          <div class="small muted">{monthLabel(app.month)}</div>
        </div>
      </div>
      <nav>
        {#each nav as item (item.href)}
          <a href={item.href} class:active={active(item.href)}>
            <span class="ico">{item.icon}</span> {item.label}
          </a>
        {/each}
      </nav>
      <div class="small muted side-note">Tus datos viven solo en esta computadora.</div>
    </aside>
    <main>
      {@render children()}
    </main>
  </div>
{/if}

<style>
  .boot {
    display: grid;
    place-items: center;
    height: 100vh;
    padding: 1rem;
  }
  .shell {
    display: grid;
    grid-template-columns: 210px 1fr;
    height: 100vh;
  }
  .side {
    background: var(--brand);
    color: var(--brand-ink);
    display: flex;
    flex-direction: column;
    gap: 1rem;
    padding: 1rem .8rem;
  }
  .brand {
    display: flex;
    align-items: center;
    gap: .6rem;
    padding: .2rem .4rem;
  }
  .logo { font-size: 1.6rem; }
  .side :global(.muted) { color: #cfe3da; }
  nav {
    display: flex;
    flex-direction: column;
    gap: .15rem;
    flex: 1;
  }
  nav a {
    color: var(--brand-ink);
    text-decoration: none;
    padding: .5rem .6rem;
    border-radius: 10px;
    font-weight: 500;
  }
  nav a:hover { background: rgba(255, 255, 255, 0.12); }
  nav a.active { background: rgba(255, 255, 255, 0.22); font-weight: 700; }
  .ico { width: 1.3rem; display: inline-block; }
  .side-note { padding: 0 .4rem; opacity: .8; }
  main {
    overflow-y: auto;
    padding: 1.2rem 1.4rem 2.4rem;
  }
  @media (max-width: 720px) {
    .shell { grid-template-columns: 1fr; grid-template-rows: auto 1fr; }
    .side {
      flex-direction: row;
      align-items: center;
      overflow-x: auto;
      padding: .5rem;
    }
    .brand { display: none; }
    nav { flex-direction: row; }
    .side-note { display: none; }
  }
</style>
