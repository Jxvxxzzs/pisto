<script lang="ts">
  // Diálogo modal real: showModal(), cierre con Escape y focus atrapado.
  import type { Snippet } from "svelte";

  let {
    open = $bindable(false),
    title = "",
    children,
  }: {
    open?: boolean;
    title?: string;
    children: Snippet;
  } = $props();

  let dlg: HTMLDialogElement | null = $state(null);

  $effect(() => {
    if (!dlg) return;
    if (open && !dlg.open) dlg.showModal();
    else if (!open && dlg.open) dlg.close();
  });
</script>

<dialog
  bind:this={dlg}
  aria-label={title || undefined}
  oncancel={(e) => {
    // Escape: evitamos el cierre directo y pasamos por el estado del padre.
    e.preventDefault();
    open = false;
  }}
>
  <div class="dlg-body">
    {#if title}<h2>{title}</h2>{/if}
    {@render children()}
  </div>
</dialog>
