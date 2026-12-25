<script lang="ts">
  import { linear } from "svelte/easing";
  import { prefersReducedMotion, Tween } from "svelte/motion";
  import { left, percent, speed } from "./lib/format";
  import type { Transfer } from "./lib/types";

  /** La transferencia dibujada: a lo ancho, cuánto ha pasado; a lo alto, a qué velocidad iba en ese momento. */
  let { t, seen = $bindable(null) }: { t: Transfer; seen?: { v: number; at: number } | null } = $props();
  /** Los mismos tramos en que lo parte el motor. */
  const STRETCHES = 60, H = 100;

  const top = $derived(Math.max(t.rate, ...t.speeds, 1));
  // Entre dos medidas, la punta y la escala se deslizan en vez de saltar.
  const head = Tween.of(() => ({ x: t.size ? t.done / t.size : 0, y: t.rate, top }), { duration: () => (prefersReducedMotion.current ? 0 : 180), easing: linear });
  const up = (v: number) => H - (H * v) / head.current.top;

  const line = $derived.by(() => {
    // Lo que ya estaba de un intento anterior vale 0: ahí no hay velocidad que contar.
    const from = t.speeds.findIndex((v) => v > 0);
    if (from < 0) return null;
    const pts: [number, number][] = t.speeds.slice(from, -1).map((v, i) => [(from + i + .5) / STRETCHES * 100, up(v)]);
    const end: [number, number] = [head.current.x * 100, up(head.current.y)];
    const start = from / STRETCHES * 100;
    pts.unshift([start, pts[0]?.[1] ?? end[1]]);
    while (pts.length > 1 && pts[pts.length - 1]![0] >= end[0]) pts.pop();
    pts.push(end);
    // Curvas por los puntos medios: suavizan sin pasarse nunca de lo medido.
    let d = `M${pts[0]}`;
    for (let i = 1; i < pts.length - 1; i++) {
      const [x, y] = pts[i]!, [nx, ny] = pts[i + 1]!;
      d += `Q${x},${y} ${(x + nx) / 2},${(y + ny) / 2}`;
    }
    d += `L${end}`;
    return { d, area: `${d}V${H}H${start}Z`, end };
  });

  // Al pasar por encima se lee la velocidad de cualquier tramo.
  let at = $state<number | null>(null);
  const mark = $derived.by(() => {
    if (at === null || !t.speeds.length) return null;
    const i = Math.min(at, t.speeds.length - 1);
    const v = t.speeds[i]!;
    return v ? { x: Math.min((i + .5) / STRETCHES * 100, head.current.x * 100), y: up(v), v, at: Math.round(((i + .5) / STRETCHES) * 100) } : null;
  });
  $effect(() => { seen = mark && { v: mark.v, at: mark.at }; });
  const point = (e: PointerEvent & { currentTarget: HTMLElement }) => {
    const box = e.currentTarget.getBoundingClientRect();
    at = Math.max(0, Math.floor(((e.clientX - box.x) / box.width) * STRETCHES));
  };
</script>

<!-- El lector de pantalla recibe lo mismo en palabras. -->
<span class="flow" role="progressbar" aria-label={t.title} aria-valuemin="0" aria-valuemax="100" aria-valuenow={percent(t)}
  aria-valuetext={[`${percent(t)} %`, t.rate ? `a ${speed(t.rate)}` : "", left(t) && `quedan ${left(t)}`].filter(Boolean).join(", ")}
  onpointermove={point} onpointerleave={() => (at = null)}>
  <span class="plot">
    {#if line}
      <svg viewBox="0 0 100 {H}" preserveAspectRatio="none" aria-hidden="true">
        <defs><linearGradient id="flow{t.id}" x1="0" y1="0" x2="0" y2="1"><stop offset="0" /><stop offset="1" class="low" /></linearGradient></defs>
        <path d={line.area} fill="url(#flow{t.id})" />
        <path class="line" d={line.d} />
      </svg>
      {#if mark}<i class="hair" style="left:{mark.x}%"></i>{/if}
      <i class="dot" style="left:{mark?.x ?? line.end[0]}%;top:{mark?.y ?? line.end[1]}%"></i>
    {/if}
  </span>
  <span class="bar"><i style="width:{head.current.x * 100}%"></i></span>
</span>

<style>
  .flow { display: flex; flex-direction: column; height: 100%; }
  .plot { flex: 1; min-height: 0; position: relative; margin-top: 5px; }
  svg { display: block; width: 100%; height: 100%; overflow: visible; }
  stop { stop-color: var(--go); stop-opacity: .34; }
  .low { stop-opacity: .06; }
  .line { fill: none; stroke: var(--go); stroke-width: 2px; stroke-linejoin: round; stroke-linecap: round; vector-effect: non-scaling-stroke; }
  .bar { flex: none; height: 5px; border-radius: 9px; background: var(--track); overflow: hidden; }
  .bar i { display: block; height: 100%; background: var(--go); }
  .dot { position: absolute; width: 9px; height: 9px; margin: -4.5px; border-radius: 50%; background: var(--go); box-shadow: 0 0 0 2px var(--card); }
  .hair { position: absolute; top: -3px; bottom: 0; width: 1px; margin-left: -.5px; background: var(--faint); }
</style>
