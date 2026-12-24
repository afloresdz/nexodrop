<script lang="ts">
  import { cans } from "./lib/art";
  import type { Headset } from "./lib/types";
  import Battery from "./Battery.svelte";
  import Shot from "./Shot.svelte";

  let { headset: h, place, onopen, ondrag, ondrop }: {
    headset: Headset; place: string; onopen: () => void;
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

<button class={["headset", { held: at, moving: h.moving, idle: !h.on }]} aria-label={label}
  style={at ? `translate:${at.x}px ${at.y}px` : ""}
  onpointerdown={down} onpointermove={move} onpointerup={up} onpointercancel={up}
  onclick={() => { if (!dragged) onopen(); dragged = false; }}>
  <span class="body"><Shot name={cans(h)} /></span>
  <span class="cap">
    <strong class="cut">{h.name}</strong>
    <span class="sub cut num">{#if h.moving}Cambiando{:else if !h.on}Sin conectar{:else if h.battery != null}<Battery level={h.battery} />{:else}Conectados{/if}</span>
  </span>
</button>

<style>
  .headset { display: block; position: relative; width: 100%; touch-action: none; border-radius: 18px; cursor: grab; }
  .headset:focus-visible { outline-offset: 10px; }
  .body { display: block; transform-origin: 50% 80%; transition: scale .45s var(--out), rotate .45s var(--out), translate .45s var(--out); }
  .headset:hover .body { translate: 0 -5px; }
  .held { cursor: grabbing; z-index: 10; pointer-events: none; }
  .held .body { scale: .82; rotate: -8deg; translate: 0 -18px; }
  .cap { position: absolute; top: 100%; left: 50%; translate: -50% 0; width: calc(100% + 40px); margin-top: 18px; display: grid; justify-items: center; line-height: 1.35; transition: opacity .2s; }
  .cap strong { max-width: 100%; font-size: 15px; font-weight: 610; letter-spacing: -.01em; }
  .sub { max-width: 100%; color: var(--soft); font-size: 13px; }
  .held .cap { opacity: 0; }
  .idle .body { opacity: .45; }
  .moving .body { animation: float .7s ease-in-out infinite alternate; }
  @keyframes float { from { translate: 0 0; } to { translate: 0 -14px; rotate: 3deg; } }
</style>
