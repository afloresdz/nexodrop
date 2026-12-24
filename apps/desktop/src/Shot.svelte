<script lang="ts">
  import type { Snippet } from "svelte";
  import { art, bodyRatio, corners, picture, type ArtName } from "./lib/art";

  /** Un aparato renderizado. Ocupa lo que mide su cuerpo; la sombra sobresale. */
  let { name, screen }: { name: ArtName; screen?: Snippet } = $props();
  const a = $derived(art[name]);
  const at = $derived.by(() => {
    const [x, y, w, h] = a.body;
    return `left:${(-x / w) * 100}%;top:${(-y / h) * 100}%;width:${1e4 / w}%;height:${1e4 / h}%`;
  });
</script>

<span class="art" style="aspect-ratio:{bodyRatio(name)}">
  <span class="shot" style={at}>
    {#if a.screen}
      <span class="screen" style="left:{a.screen[0]}%;top:{a.screen[1]}%;width:{a.screen[2]}%;height:{a.screen[3]}%;border-radius:{corners[name] ?? 0}">{@render screen?.()}</span>
    {/if}
    <img src={picture(name)} alt="" draggable="false" />
  </span>
</span>

<style>
  .art { display: block; position: relative; width: var(--art-w, 100%); height: var(--art-h, auto); }
  .shot { position: absolute; display: block; pointer-events: none; }
  .shot > img { position: absolute; inset: 0; width: 100%; height: 100%; }
  /* La imagen tapa los bordes: el hueco del render recorta la pantalla. */
  .screen { position: absolute; overflow: hidden; container-type: size; background: linear-gradient(160deg, #1b1b1f, #060607 55%); color: #fff; }
</style>
