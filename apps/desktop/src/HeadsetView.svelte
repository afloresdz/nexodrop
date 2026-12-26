<script lang="ts">
  import { cans } from "./lib/art";
  import type { Headset } from "./lib/types";
  import type { View } from "./Stage.svelte";
  import Battery from "./Battery.svelte";
  import Shot from "./Shot.svelte";

  let { headset: h, place, view, slid, onopen, ondrag, ondrop }: {
    headset: Headset; place: string; view: View;
    /** Lo que se ha movido la escena por debajo desde que se arrastran. */
    slid: { x: number; y: number }; onopen: () => void;
    ondrag: (x: number, y: number) => void; ondrop: (x: number, y: number) => void;
  } = $props();

  let from: { x: number; y: number } | null = null;
  let at = $state<{ x: number; y: number } | null>(null);
  /** El navegador manda un «click» al soltar: tras arrastrar no debe abrir el menú. */
  let dragged = false;

  function down(e: PointerEvent) {
    if (e.button || h.moving) return;
    from = { x: e.clientX, y: e.clientY };
    dragged = false;
    (e.currentTarget as HTMLElement).setPointerCapture(e.pointerId);
  }
  function move(e: PointerEvent) {
    if (!from) return;
    const x = e.clientX - from.x, y = e.clientY - from.y;
    if (!at && Math.hypot(x, y) < 6) return;
    at = { x, y };
    ondrag(e.clientX, e.clientY);
  }
  function up(e: PointerEvent) {
    dragged = at !== null;
    from = at = null;
    if (dragged) ondrop(e.type === "pointerup" ? e.clientX : -1, e.clientY);
  }
  const label = $derived(`${h.name}, ${h.on ? `en ${place}` : "sin conectar"}. Pulsa para cambiar de equipo`);
</script>

<button class={["headset figure", view, { held: at, moving: h.moving, idle: !h.on }]} aria-label={label}
  style={at ? `translate:${at.x + slid.x}px ${at.y + slid.y}px` : ""}
  onpointerdown={down} onpointermove={move} onpointerup={up} onpointercancel={up}
  onclick={() => { if (!dragged) onopen(); dragged = false; }}>
  <span class="body"><Shot name={cans(h)} /></span>
  <span class="cap">
    <strong class="cut">{h.name}</strong>
    <span class="sub num">{#if h.moving}Cambiando{:else if !h.on}Sin conectar{:else if view === "list"}<span class="cut">En {place}</span>{#if h.battery != null}<Battery level={h.battery} />{/if}{:else if h.battery != null}<Battery level={h.battery} />{:else}Conectados{/if}</span>
  </span>
</button>

<style>
  .headset { touch-action: none; cursor: grab; }
  .body { transform-origin: 50% 80%; }
  .held { cursor: grabbing; z-index: 10; pointer-events: none; }
  .held .body { scale: .82; rotate: -8deg; translate: 0 -18px; }
  .cap { transition: opacity .2s; }
  .held .cap { opacity: 0; }
  .grid.held, .list.held { background: none; box-shadow: none; }
  .idle .body { opacity: .45; }
  .moving .body { animation: float .7s ease-in-out infinite alternate; }
  @keyframes float { from { translate: 0 0; } to { translate: 0 -14px; rotate: 3deg; } }
</style>
