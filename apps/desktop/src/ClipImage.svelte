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

{#if src}<img {src} alt="Imagen copiada" draggable="false" />{/if}

<style>
  img { position: absolute; inset: 0; width: 100%; height: 100%; object-fit: cover; }
</style>
