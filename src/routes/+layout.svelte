<script lang="ts">
  import "../app.css";
  import { page } from "$app/state";
  import { app, loadApp } from "#lib/state.svelte";
  import { monthLabel } from "#lib/format";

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
      <div class="brand-box">
        <span class="logo">🪙</span>
        <div>
          <strong>Pisto</strong>
          <div class="small muted">{monthLabel(app.month)}</div>
        </div>
      </div>
      <nav>
        {#each nav as item (item.href)}
          <a href={item.href} class:active={active(item.href)} aria-current={active(item.href) ? "page" : undefined}>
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

  <nav class="bottom-nav" aria-label="Secciones">
    {#each nav as item (item.href)}
      <a href={item.href} class:active={active(item.href)} aria-current={active(item.href) ? "page" : undefined}>
        <span class="ico">{item.icon}</span>
        <span class="lbl">{item.label}</span>
      </a>
    {/each}
  </nav>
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
    padding: 1rem 0.8rem;
  }
  .side :global(.muted) { color: #cfe3da; }
  .brand-box {
    display: flex; align-items: center; gap: 0.6rem; padding: 0.2rem 0.4rem;
  }
  .logo { font-size: 1.6rem; }
  nav {
    display: flex; flex-direction: column; gap: 0.15rem; flex: 1;
  }
  nav a {
    color: var(--brand-ink);
    text-decoration: none;
    padding: 0.55rem 0.7rem;
    border-radius: 12px;
    font-weight: 500;
    display: flex; align-items: center; gap: 0.5rem;
  }
  nav a:hover { background: rgba(255, 255, 255, 0.12); }
  nav a.active { background: rgba(255, 255, 255, 0.22); font-weight: 700; }
  .ico { width: 1.3rem; display: inline-block; }
  .side-note { padding: 0 0.4rem; opacity: 0.8; font-size: 0.75rem; }
  main { overflow-y: auto; padding: 1.2rem 1.4rem 2.4rem; }

  /* Bottom nav (solo móvil) */
  .bottom-nav {
    position: fixed;
    left: 0; right: 0; bottom: 0;
    display: none;
    background: var(--surface);
    border-top: 1px solid var(--line);
    padding-bottom: env(safe-area-inset-bottom);
    z-index: 6;
    box-shadow: var(--shadow-sm);
  }
  .bottom-nav a {
    flex: 1;
    border: none;
    background: transparent;
    padding: 0;
    min-height: 56px;
    flex-direction: column;
    justify-content: center;
    align-items: center;
    gap: 0.25rem;
    color: var(--muted);
    font-size: 0.72rem;
    font-weight: 600;
    text-decoration: none;
    transition: color 0.2s;
  }
  .bottom-nav a .ico { font-size: 1.35rem; line-height: 1; }
  .bottom-nav a.active { color: var(--brand); }

  @media (max-width: 720px) {
    .shell { grid-template-columns: 1fr; grid-template-rows: auto 1fr; }
    .side { display: none; }
    main { padding: 1rem 1rem 3.5rem; }
    .bottom-nav { display: flex; }
  }
</style>