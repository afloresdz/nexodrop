<script lang="ts">
  import type { Headset } from "./lib/types";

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
  <span class="tag"><strong class="cut">{h.name}</strong><span class="soft">{h.moving ? "Cambiando" : h.battery != null ? `Batería al ${h.battery} %` : h.on ? "Conectados" : "Sin conectar"}</span></span>
  <svg viewBox="0 0 120 128" width="104" height="111" aria-hidden="true">
    <path d="M20 84C8 20 38 7 60 7s52 13 40 77" fill="none" stroke="var(--hs)" stroke-width="9" stroke-linecap="round" />
    <path d="M26 58C24 24 42 13 60 13s36 11 34 45" fill="none" stroke="#5a4f52" stroke-width="3" stroke-linecap="round" />
    <path d="M13 70h13v26H13zM94 70h13v26H94z" fill="var(--hs2)" />
    <rect x="5" y="72" width="29" height="55" rx="13.5" fill="var(--hs2)" />
    <rect x="86" y="72" width="29" height="55" rx="13.5" fill="var(--hs)" />
    <rect x="28" y="77" width="13" height="45" rx="6.5" fill="#6d5f62" />
    <rect x="79" y="77" width="13" height="45" rx="6.5" fill="#574b4e" />
    <path d="M11 84v28" stroke="#76686b" stroke-width="2.5" stroke-linecap="round" />
  </svg>
</button>

<style>
  .headset { display: grid; justify-items: center; gap: 10px; width: 124px; cursor: grab; touch-action: none; border-radius: 14px; position: relative; color: var(--ink); }
  .tag { display: grid; max-width: 100%; text-align: center; line-height: 1.3; }
  .tag strong { font-weight: 600; font-size: 14.5px; }
  .tag .soft { font-size: 13.5px; }
  svg { display: block; filter: drop-shadow(11px 3px 7px var(--shade)); transition: rotate .3s var(--spring), scale .3s var(--spring); transform-origin: 50% 90%; }
  .headset:hover svg { rotate: -3deg; }
  .held { cursor: grabbing; z-index: 10; pointer-events: none; }
  .held svg { scale: 1.1; rotate: -7deg; }
  .held .tag { opacity: 0; }
  .idle svg { opacity: .6; }
  .moving svg { animation: hop .55s ease-in-out infinite alternate; }
  @keyframes hop { from { translate: 0 0; } to { translate: 0 -9px; rotate: 4deg; } }
</style>
