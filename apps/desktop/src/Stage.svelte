<script lang="ts" module>
  /** Cómo se colocan los equipos: en fila y grandes, en cuadrícula o en lista. */
  export type View = "row" | "grid" | "list";
</script>

<script lang="ts">
  import { untrack } from "svelte";
  import { flip } from "svelte/animate";
  import { cubicInOut, cubicOut } from "svelte/easing";
  import { prefersReducedMotion } from "svelte/motion";
  import { scale } from "svelte/transition";
  import { art, bodyRatio, cans, drawing, fit } from "./lib/art";
  import { bridge } from "./lib/bridge";
  import type { Device, Headset, Snapshot } from "./lib/types";
  import DeviceView from "./DeviceView.svelte";
  import HeadsetView from "./HeadsetView.svelte";
  import Icon from "./Icon.svelte";
  import Logo from "./Logo.svelte";

  let { s, view, narrow, over, dragging, at, chosen, nameOf, run, add, aim, onopen, ondrag, ondrop }: {
    s: Snapshot; view: View; narrow: boolean; over: string | null; dragging: "files" | Headset | null;
    /** Por dónde va lo que se está arrastrando. */
    at: { x: number; y: number } | null;
    chosen: string | null; nameOf: (id: string | null) => string; run: (p: Promise<unknown>) => Promise<boolean>; add: () => void;
    /** Al moverse la escena por debajo, lo arrastrado puede estar ya sobre otro equipo. */
    aim: () => void;
    onopen: (kind: "device" | "headset", id: string) => void;
    ondrag: (h: Headset, x: number, y: number) => void; ondrop: (h: Headset, x: number, y: number) => void;
  } = $props();

  type Item = { key: string; device: Device | null; headset?: Headset; name: string; w: number; ratio: number };
  /** Los cascos van justo detrás del equipo que los tiene; así, al cambiar, se deslizan. */
  const items = $derived.by<Item[]>(() => {
    const out: Item[] = [];
    const size = (name: string) => ({ name, w: art[name]!.w, ratio: bodyRatio(name) });
    const wear = (h: Headset) => out.push({ key: h.address, device: null, headset: h, ...size(cans(h)) });
    const put = (device: Device | null, d: Snapshot["me"] | Device) => {
      out.push({ key: d.id, device, ...size(drawing(d)) });
      for (const h of s.headsets) if (h.on === d.id) wear(h);
    };
    put(null, s.me);
    for (const d of s.devices) put(d, d);
    for (const h of s.headsets) if (!out.some((i) => i.headset === h)) wear(h);
    return out;
  });

  // La foto de familia se encuadra sola: todos los equipos, lo más grandes que quepan. Si para caber tuvieran que quedarse
  // pequeños, mejor grandes y que la fila se deslice.
  const CAPTION = 84, SMALL = .6, LARGE = .82;
  let w = $state(1000), h = $state(400), long = $state(0), tall = $state(0), x = $state(0), y = $state(0);
  // En una ventana grande, más aire entre ellos y a los lados.
  const air = $derived(Math.max(0, w - 1100)), gap = $derived(46 + air * .06), pad = $derived(narrow ? 24 : 36 + air * .1);
  const k = $derived.by(() => {
    const extra = s.devices.length ? 0 : 360;
    const widest = Math.max(...items.map((i) => i.w));
    const high = (h - CAPTION - 16) / Math.max(...items.map((i) => i.w / i.ratio));
    // En una ventana estrecha manda el alto, sin que un equipo la llene.
    if (narrow) return Math.min(high, (w * .74) / widest);
    const all = (w - 2 * pad - extra - gap * (items.length - 1)) / items.reduce((n, i) => n + i.w, 0);
    return Math.max(.3, Math.min(high, all < SMALL && !extra ? Math.max(LARGE, Math.min(1.1, high / 2)) : Math.min(1.32, all)));
  });
  // Hacia dónde quedan equipos por ver.
  const less = $derived(view === "row" ? x > 4 : !narrow && y > 4);
  const more = $derived(view === "row" ? x + w < long - 4 : !narrow && y + h < tall + (view === "list" ? 38 : 0) - 4);

  let stage: HTMLElement;
  const smooth = () => (prefersReducedMotion.current ? "instant" : "smooth");
  const slots = () => [...stage.querySelectorAll<HTMLElement>(".slot")];
  const center = (el?: HTMLElement) => el?.scrollIntoView({ inline: "center", block: "nearest", behavior: smooth() });
  /** Al siguiente equipo que no se ve entero. */
  function go(to: 1 | -1) {
    const { left, right } = stage.getBoundingClientRect();
    const cut = (el: HTMLElement) => { const r = el.getBoundingClientRect(); return to > 0 ? r.right > right - 8 : r.left < left + 8; };
    center(to > 0 ? slots().find(cut) : slots().reverse().find(cut));
  }
  function keys(e: KeyboardEvent) {
    const all = slots().map((el) => el.querySelector("button")!), now = all.indexOf(document.activeElement as HTMLButtonElement);
    const side = { ArrowLeft: -1, ArrowRight: 1 }[e.key], up = { ArrowUp: -1, ArrowDown: 1 }[e.key];
    if (now < 0 || !(side || up)) return;
    e.preventDefault();
    const columns = view === "grid" ? all.filter((b) => b.getBoundingClientRect().top === all[0]!.getBoundingClientRect().top).length : 1;
    const next = all[now + (side ?? up! * columns)];
    next?.focus({ preventScroll: true });
    center(next?.parentElement ?? undefined);
  }

  /** Con ratón, la fila se mueve con la rueda y arrastrándola. Con el dedo y el trackpad ya se desliza sola. */
  const slide = (el: HTMLElement) => {
    let from: { x: number; left: number } | null = null, moved = false;
    const wheel = (e: WheelEvent) => {
      // En una ventana estrecha, la rueda baja por la página.
      if (view !== "row" || narrow || e.ctrlKey || Math.abs(e.deltaY) <= Math.abs(e.deltaX) || el.scrollWidth <= el.clientWidth) return;
      e.preventDefault();
      el.scrollLeft += e.deltaY;
    };
    const down = (e: PointerEvent) => {
      moved = false;
      if (view !== "row" || e.button || e.pointerType !== "mouse" || (e.target as Element).closest(".headset") || el.scrollWidth <= el.clientWidth) return;
      from = { x: e.clientX, left: el.scrollLeft };
    };
    const move = (e: PointerEvent) => {
      if (!from) return;
      const dx = e.clientX - from.x;
      if (!moved && Math.abs(dx) < 6) return;
      if (!moved) { moved = true; el.setPointerCapture(e.pointerId); el.classList.add("pan"); }
      el.scrollLeft = from.left - dx;
    };
    const up = () => { from = null; el.classList.remove("pan"); };
    // Al soltar, el navegador manda un «click» al equipo que hubiera debajo.
    const click = (e: MouseEvent) => { if (moved) { e.stopPropagation(); e.preventDefault(); } moved = false; };
    el.addEventListener("wheel", wheel, { passive: false });
    el.addEventListener("pointerdown", down);
    el.addEventListener("pointermove", move);
    el.addEventListener("pointerup", up);
    el.addEventListener("pointercancel", up);
    el.addEventListener("click", click, true);
  };

  // Al arrastrar algo hasta un borde, la escena se mueve para enseñar los equipos que no se ven.
  let slid = $state({ x: 0, y: 0 });
  const busy = $derived(dragging !== null);
  $effect(() => {
    if (!busy) return;
    slid = { x: 0, y: 0 };
    let last = performance.now();
    let frame = requestAnimationFrame(function step(now) {
      frame = requestAnimationFrame(step);
      const time = Math.min(.1, (now - last) / 1000);
      last = now;
      const box = view !== "row" && narrow ? stage.parentElement!.parentElement! : stage, r = box.getBoundingClientRect();
      if (!at || at.y < r.top || at.y > r.bottom) return;
      const push = (p: number, from: number, to: number) => (p < from + 64 ? p - from - 64 : p > to - 64 ? p - to + 64 : 0) * 14 * time;
      const [left, top] = [box.scrollLeft, box.scrollTop];
      if (view === "row") box.scrollLeft += push(at.x, r.left, r.right);
      else {
        const go = push(at.y, r.top, r.bottom);
        // En una ventana estrecha baja la página entera. Pasado el último equipo ya no hay dónde soltar nada.
        box.scrollTop += box === stage ? go : Math.min(go, Math.max(0, stage.getBoundingClientRect().bottom - r.bottom));
      }
      const dx = box.scrollLeft - left, dy = box.scrollTop - top;
      if (dx || dy) { slid = { x: slid.x + dx, y: slid.y + dy }; aim(); }
    });
    return () => cancelAnimationFrame(frame);
  });

  // El panel lateral deja menos sitio: que el equipo elegido siga a la vista.
  $effect(() => {
    if (!chosen) return;
    const t = setTimeout(() => center(stage.querySelector<HTMLElement>(`[data-key="${CSS.escape(chosen)}"]`) ?? undefined), 460);
    return () => clearTimeout(t);
  });
  /** Al cambiar de vista, cada aparato viaja de su sitio en una al que tiene en la otra. Si no se veía, aparece. */
  let before = new Map<string, DOMRect>();
  const bodies = () => slots().map((el) => [el.dataset.key!, el.querySelector<HTMLElement>(".body")!] as const);
  $effect.pre(() => {
    void view;
    if (stage) before = new Map(bodies().map(([key, el]) => [key, el.getBoundingClientRect()]));
  });
  $effect(() => {
    void view;
    untrack(() => {
      if (!before.size || prefersReducedMotion.current) return;
      for (const [, el] of bodies()) for (const a of el.getAnimations()) if (a.id === "viaje") a.cancel();
      // Primero se mide todo y luego se mueve: intercalarlo obligaría a recolocar la ventana con cada uno.
      const trips = bodies().map(([key, el]) => ({ el, from: before.get(key), to: el.getBoundingClientRect() }));
      for (const { el, from, to } of trips) {
        const seen = from && from.right > 0 && from.left < innerWidth && from.bottom > 0 && from.top < innerHeight;
        const away = seen ? { transform: `translate(${from.left - to.left}px, ${from.top - to.top}px) scale(${from.width / to.width})` } : { opacity: 0 };
        const still = { transformOrigin: "0 0", zIndex: 5 };
        el.animate([{ ...still, ...away }, { ...still, ...(seen ? { transform: "none" } : { opacity: 1 }) }], { id: "viaje", duration: 460, easing: "cubic-bezier(.32, .72, 0, 1)" });
      }
    });
  });
  const ms = (n: number) => (prefersReducedMotion.current ? 0 : n);
  /** Tamaño de cada dibujo en las fichas y en la lista. En la fila manda el ancho. */
  const sized = (i: Item) => view === "row" ? `width:${i.w * k}px` : `--art-w:auto;--art-h:calc(${view === "grid" ? fit(i.name, 152, 108) : fit(i.name, 76, 46)}px * var(--z))`;
</script>

<!-- Las flechas se van al arrastrar algo: taparían al equipo que tienen debajo. -->
<div class="wrap">
  <!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
  <section class={["stage", view, { less, more, still: dragging }]} aria-label="Equipos" bind:this={stage} bind:clientWidth={w} bind:clientHeight={h}
    onscroll={() => { x = stage.scrollLeft; y = stage.scrollTop; }} onkeydown={keys} {@attach slide}>
    <div class="items" style="--gap:{gap}px;--pad:{pad}px" bind:offsetWidth={long} bind:offsetHeight={tall}>
      {#each items as item (item.key)}
        <div class={["slot", { top: item.headset && dragging === item.headset, chosen: chosen === item.key || over === item.key }]} data-key={item.key} style={sized(item)} animate:flip={{ duration: ms(620), easing: cubicInOut }}
          in:scale={{ duration: ms(500), start: .8, easing: cubicOut }}>
          {#if item.headset}
            <HeadsetView headset={item.headset} place={nameOf(item.headset.on)} {view} {slid}
              onopen={() => onopen("headset", item.key)} ondrag={(x, y) => ondrag(item.headset!, x, y)} ondrop={(x, y) => ondrop(item.headset!, x, y)} />
          {:else}
            <DeviceView device={item.device} me={s.me} {view} over={over === item.key} chosen={chosen === item.key}
              dim={dragging !== null && (dragging === "files" ? !item.device?.online : !dragging.known.includes(item.key))}
              hint={dragging === "files" ? "Enviar aquí" : "Escuchar aquí"} icon={dragging === "files" ? "arrow-down" : ""}
              transfers={s.transfers.filter((t) => t.device === item.key)} onopen={() => onopen("device", item.key)} />
            {#if view === "list" && item.device?.online}
              <button class="btn send" aria-label="Enviar archivos a {item.device.name}" onclick={() => run(bridge.pickAndSend(item.key, false))}><Icon name="paper-plane-tilt" size={15} /><span>Enviar</span></button>
            {/if}
          {/if}
        </div>
      {/each}
      {#if !s.devices.length}
        <div class="hello">
          <Logo />
          <h1>Trae aquí tus otros equipos</h1>
          <p class="soft">Instala NexoDrop en ellos y conéctalos a la misma red. Podrás pasarles archivos, copiar en uno y pegar en otro, y turnarte los cascos.</p>
          <button class="btn main big" onclick={add}><Icon name="plus" size={15} />Añadir equipo</button>
        </div>
      {/if}
    </div>
  </section>
  {#if less && view === "row" && !dragging}<button class="btn round go back" aria-label="Equipos anteriores" transition:scale={{ start: .7, duration: ms(180) }} onclick={() => go(-1)}><Icon name="caret-left" size={16} /></button>{/if}
  {#if more && view === "row" && !dragging}<button class="btn round go" aria-label="Más equipos" transition:scale={{ start: .7, duration: ms(180) }} onclick={() => go(1)}><Icon name="caret-right" size={16} /></button>{/if}
</div>

<style>
  .wrap { position: relative; display: grid; min-height: 0; }
  /* Donde la escena sigue, se funde en lugar de cortarse. */
  .stage { position: relative; isolation: isolate; min-height: 0; scrollbar-width: none; --z: 1; --l: 0px; --r: 0px; --fade: linear-gradient(var(--to), transparent, #000 var(--l), #000 calc(100% - var(--r)), transparent); }
  .less, .more { -webkit-mask-image: var(--fade); mask-image: var(--fade); }
  .stage::-webkit-scrollbar { display: none; }
  .slot { position: relative; }
  .top { z-index: 9; }

  /* ---- Fila ---- */
  .row { display: flex; overflow: auto hidden; --to: 90deg; }
  .row.less { --l: 72px; }
  .row.more { --r: 72px; }
  .row .items { display: flex; flex: none; align-items: flex-end; gap: var(--gap); margin: auto; padding: 12px var(--pad) 78px; }
  .row .slot { flex: none; transition: width .42s var(--out); }
  .row:global(.pan) { cursor: grabbing; }
  .row:global(.pan) .slot { pointer-events: none; }
  .go { position: absolute; z-index: 6; top: calc(50% - 52px); right: 14px; width: 42px; height: 42px; min-height: 0; background: var(--glass); -webkit-backdrop-filter: blur(30px) saturate(1.8); backdrop-filter: blur(30px) saturate(1.8); box-shadow: var(--lift); }
  .go:hover { background: var(--card); }
  .back { right: auto; left: 14px; }

  /* ---- Cuadrícula y lista ---- */
  .grid, .list { overflow: hidden auto; scroll-padding: 20px; margin-bottom: 8px; --to: 180deg; }
  .grid.less, .list.less { --l: 30px; }
  .grid.more, .list.more { --r: 54px; }
  .grid .items { display: grid; grid-template-columns: repeat(auto-fill, minmax(calc(168px * var(--z)), 1fr)); gap: 14px; padding: 14px 28px 26px; }
  .list .items { position: relative; max-width: 940px; margin: 12px auto 26px; width: calc(100% - 56px); }
  .list .items::before { border-radius: 22px; background: var(--card); box-shadow: var(--lift); }
  .list .slot { display: flex; align-items: center; }
  .list .slot + .slot { box-shadow: 0 -.5px 0 var(--line); }
  .list .slot:first-child { border-radius: 22px 22px 0 0; }
  .list .slot:last-child { border-radius: 0 0 22px 22px; }
  .list .slot:hover { background: var(--fill); }
  .list .slot.chosen { background: color-mix(in srgb, var(--accent) 13%, transparent); }
  .grid .slot.chosen { border-radius: 22px; box-shadow: 0 0 0 2.5px var(--tint); }
  .list .slot > :global(:first-child) { flex: 1; }
  .send { margin-right: 14px; }
  @media (min-width: 1400px) and (min-height: 860px) { .grid { --z: 1.28; } }

  .hello { width: 330px; margin-left: 30px; align-self: center; display: grid; justify-items: start; gap: 12px; }
  .hello h1 { font-size: 32px; line-height: 1.08; font-weight: 700; letter-spacing: -.028em; }
  .hello :global(.logo) { margin-bottom: 12px; }
  .hello p { font-size: 16px; }
  .hello .btn { margin-top: 6px; }

  @media (max-width: 700px) {
    .row { height: 324px; scroll-snap-type: x proximity; }
    .row.still, .row:global(.pan) { scroll-snap-type: none; }
    .row .slot { scroll-snap-align: center; }
    .row.less { --l: 48px; }
    .row.more { --r: 48px; }
    .go { right: 8px; }
    .back { right: auto; left: 8px; }
    .grid, .list { overflow: visible; margin: 0; -webkit-mask-image: none; mask-image: none; }
    .grid .items { grid-template-columns: repeat(auto-fill, minmax(158px, 1fr)); gap: 12px; padding: 10px 18px 24px; }
    .list .items { width: calc(100% - 36px); margin: 10px auto 24px; }
    .send { width: 36px; padding: 0; margin-right: 12px; }
    .send span { display: none; }
    .hello { width: 250px; margin-left: 20px; }
    .hello h1 { font-size: 25px; }
  }
</style>
