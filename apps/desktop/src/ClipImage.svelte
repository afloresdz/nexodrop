<script lang="ts">
  import { bridge } from "./lib/bridge";
  /** Depende solo del identificador: el estado se refresca a menudo y la imagen no cambia. */
  let { id }: { id: number } = $props();
  let src = $state<string | null>(null);
  $effect(() => {
    let url: string | null = null;
    let gone = false;
    void bridge.clipImage(id).then((u) => {
      if (gone) { if (u) URL.revokeObjectURL(u); } else src = url = u;
    });
    return () => { gone = true; if (url) URL.revokeObjectURL(url); };
  });
</script>

{#if src}<img {src} alt="Imagen copiada" />{:else}<span>Imagen</span>{/if}

<style>
  img { display: block; max-width: 100%; max-height: 92px; border-radius: 8px; justify-self: start; }
</style>
