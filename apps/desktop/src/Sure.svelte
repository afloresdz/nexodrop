<script lang="ts">
  // Lo que no tiene vuelta atrás pide un segundo toque en el mismo sitio.
  let { label, yes, act }: { label: string; yes: string; act: () => void } = $props();
  let sure = $state(false);
</script>

<button class={["btn bad big", { sure }]} onclick={() => { if (sure) act(); else sure = true; }}>{sure ? yes : label}</button>

<style>
  .btn { flex: none; }
  .btn.sure { background: var(--bad); color: var(--card); }
</style>
