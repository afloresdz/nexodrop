<script lang="ts">
  import { flip } from "svelte/animate";
  import { cubicInOut, cubicOut } from "svelte/easing";
  import { prefersReducedMotion } from "svelte/motion";
  import { MediaQuery } from "svelte/reactivity";
  import { fly, scale } from "svelte/transition";
  import { art, bodyRatio, cans, drawing } from "./lib/art";
  import { bridge } from "./lib/bridge";
  import type { Device, Headset, Snapshot, Visibility } from "./lib/types";
  import DevicePanel from "./DevicePanel.svelte";
  import DeviceView from "./DeviceView.svelte";
  import FileIcon from "./FileIcon.svelte";
  import HeadsetPanel from "./HeadsetPanel.svelte";
  import HeadsetView from "./HeadsetView.svelte";
  import Icon from "./Icon.svelte";
  import Logo from "./Logo.svelte";
  import PairSheet from "./PairSheet.svelte";
  import Prompts from "./Prompts.svelte";
  import Recent from "./Recent.svelte";
  import SettingsPanel from "./SettingsPanel.svelte";

  type Open = { kind: "device" | "headset"; id: string } | { kind: "pair" | "settings" } | null;
  let s = $state.raw<Snapshot | null>(null);
  let over = $state<string | null>(null);
  let dragging = $state<"files" | Headset | null>(null);
  let open = $state<Open>(null);
  let menu = $state(false);
  let toast = $state<{ text: string; bad: boolean } | null>(null);
  let timer: ReturnType<typeof setTimeout>;

  bridge.onState((next) => {
    // Con la app de verdad, la barra deja sitio a los botones de ventana del Mac.
    if (!s && !bridge.demo) document.documentElement.dataset.os = next.me.platform;
    s = next;
  });
  bridge.onFileDrag((e) => {
    if (e.type === "leave") { dragging = over = null; return; }
    const id = deviceAt(e.x, e.y);
    const d = s?.devices.find((d) => d.id === id);
    over = d?.online ? d.id : null;
    dragging = "files";
    if (e.type !== "drop") return;
    if (over) { throwInto(e.x, e.y, over, e.files); void run(bridge.send(over, e.files)); }
    else say("Suelta los archivos encima de un equipo conectado.", true);
    dragging = over = null;
  });

  function deviceAt(x: number, y: number) {
    return document.elementFromPoint(x, y)?.closest<HTMLElement>("[data-device]")?.dataset.device ?? null;
  }
  function say(text: string, bad = false) {
    toast = { text, bad };
    clearTimeout(timer);
    timer = setTimeout(() => (toast = null), 3800);
  }
  async function run(action: Promise<unknown>) {
    try { await action; return true; } catch (e) {
      const text = typeof e === "string" ? e : "No se ha podido completar";
      say(text.charAt(0).toUpperCase() + text.slice(1), true);
      return false;
    }
  }

  /** El archivo soltado cae dentro de la pantalla del equipo. */
  let thrown = $state<{ key: number; x: number; y: number; dx: number; dy: number; title: string; files: number } | null>(null);
  function throwInto(x: number, y: number, id: string, files: string[]) {
    if (prefersReducedMotion.current) return;
    const box = document.querySelector(`[data-device="${id}"]`)?.getBoundingClientRect();
    if (!box) return;
    const title = files[0]?.split(/[\\/]/).pop() ?? "";
    thrown = { key: Date.now(), x, y, dx: box.x + box.width / 2 - x, dy: box.y + box.height * .4 - y, title, files: files.length };
  }
  const falling = (el: HTMLElement) => {
    const { dx, dy } = thrown!;
    el.animate([
      { transform: "translate(-50%,-50%) scale(1.15)", opacity: 1 },
      { transform: `translate(calc(-50% + ${dx * .3}px), calc(-50% + ${dy * .3 - 26}px)) scale(1.05) rotate(-4deg)`, opacity: 1, offset: .35 },
      { transform: `translate(calc(-50% + ${dx}px), calc(-50% + ${dy}px)) scale(.12)`, opacity: .2 },
    ], { duration: 560, easing: "cubic-bezier(.5, 0, .3, 1)", fill: "forwards" }).onfinish = () => (thrown = null);
  };

  type Item = { key: string; device: Device | null; headset?: Headset; w: number; ratio: number };
  /** Los cascos van justo detrás del equipo que los tiene; así, al cambiar, se deslizan. */
  const row = $derived.by<Item[]>(() => {
    if (!s) return [];
    const items: Item[] = [];
    const size = (name: string) => ({ w: art[name]!.w, ratio: bodyRatio(name) });
    const wear = (h: Headset) => items.push({ key: h.address, device: null, headset: h, ...size(cans(h)) });
    const add = (device: Device | null, d: Snapshot["me"] | Device) => {
      items.push({ key: d.id, device, ...size(drawing(d)) });
      for (const h of s!.headsets) if (h.on === d.id) wear(h);
    };
    add(null, s.me);
    for (const d of s.devices) add(d, d);
    for (const h of s.headsets) if (!items.some((i) => i.headset === h)) wear(h);
    return items;
  });

  // La foto de familia se encuadra sola: todos los equipos, lo más grandes que quepan.
  const GAP = 46, CAPTION = 84;
  let w = $state(1000), h = $state(400);
  const narrow = new MediaQuery("max-width: 700px");
  const k = $derived.by(() => {
    if (!row.length) return 1;
    const extra = s?.devices.length ? 0 : 360;
    const width = row.reduce((n, i) => n + i.w, 0) + GAP * (row.length - 1) + extra;
    const height = Math.max(...row.map((i) => i.w / i.ratio));
    const tall = (h - CAPTION - 16) / height;
    // En un móvil la fila se desliza: manda el alto, sin que un equipo llene la pantalla.
    if (narrow.current) return Math.min(tall, (w * .74) / Math.max(...row.map((i) => i.w)));
    return Math.min(1.32, Math.max(.5, Math.min((w - 72) / width, tall)));
  });

  /** Hay una versión nueva que no se va a instalar sola. */
  const news = $derived(s?.me.update?.stage === "manual" || (s?.me.update?.stage === "ready" && !s.me.update.auto));
  const nameOf = (id: string | null) => (id === s?.me.id ? s?.me.name : s?.devices.find((d) => d.id === id)?.name) ?? "";
  const views: { id: Visibility; icon: string; title: string; note: string }[] = [
    { id: "hidden", icon: "eye-slash", title: "Oculto", note: "Nadie puede encontrar este equipo" },
    { id: "trusted", icon: "eye", title: "Mis equipos", note: "Solo los que ya has emparejado" },
    { id: "everyone", icon: "globe-hemisphere-west", title: "Todos", note: "Cualquiera cerca, durante diez minutos" },
  ];
  const view = $derived(views.find((v) => v.id === s?.me.visibility) ?? views[1]!);

  function dropHeadset(h: Headset, x: number, y: number) {
    const to = deviceAt(x, y);
    over = null; dragging = null;
    if (to && to !== h.on) moveHeadset(h, to);
  }
  async function moveHeadset(h: Headset, to: string) {
    if (!h.known.includes(to)) return say(`Empareja antes ${h.name} con ${nameOf(to)} por Bluetooth.`, true);
    if (await run(bridge.moveHeadset(h.address, to))) say(`${h.name} en ${nameOf(to)}`);
  }
  const device = $derived(open?.kind === "device" ? s?.devices.find((d) => d.id === (open as { id: string }).id) : undefined);
  const headset = $derived(open?.kind === "headset" ? s?.headsets.find((h) => h.address === (open as { id: string }).id) : undefined);
  const side = $derived(!!device || !!headset || open?.kind === "settings");
  const close = () => (open = null);
  const ms = (n: number) => (prefersReducedMotion.current ? 0 : n);
</script>

<svelte:window onclick={() => (menu = false)} onkeydown={(e) => { if (e.key === "Escape") menu = false; }} />

{#if s}
  <main class={{ side }}>
    <div class="view">
      <header data-tauri-drag-region>
        <div class="who">
          <button class="btn" aria-haspopup="menu" aria-expanded={menu} onclick={(e) => { e.stopPropagation(); menu = !menu; }}>
            <Icon name={view.icon} size={17} />{narrow.current ? view.title : `Visible para ${view.id === "hidden" ? "nadie" : view.title.toLowerCase()}`}<Icon name="caret-down" size={11} />
          </button>
          {#if menu}
            <div class="menu" role="menu" transition:scale={{ start: .94, duration: ms(160), easing: cubicOut }}>
              {#each views as v (v.id)}
                <button role="menuitemradio" aria-checked={v.id === view.id} onclick={() => run(bridge.setVisibility(v.id))}>
                  <Icon name={v.icon} size={20} /><span><strong>{v.title}</strong><span class="soft">{v.note}</span></span>
                  {#if v.id === view.id}<Icon name="check" size={15} />{/if}
                </button>
              {/each}
            </div>
          {/if}
        </div>
        {#if s.me.lanHidden}<p class="hush"><Icon name="warning-circle" size={17} /><span>La VPN de este equipo tapa tu red local. <span class="soft">Permite en ella el acceso a la red local para ver a los demás.</span></span></p>
        {:else if bridge.demo}<p class="demo">Demo con equipos simulados</p>{/if}
        <div class="right">
          <button class="btn main" onclick={() => (open = { kind: "pair" })}><Icon name="plus" size={14} />Añadir</button>
          <button class="btn round" aria-label={news ? "Ajustes de este equipo. Hay una versión nueva" : "Ajustes de este equipo"} onclick={() => (open = open?.kind === "settings" ? null : { kind: "settings" })}><Icon name="gear-six" size={19} />{#if news}<b class="news"></b>{/if}</button>
        </div>
      </header>

      <section class="stage" aria-label="Equipos" bind:clientWidth={w} bind:clientHeight={h} style="--k:{k}">
        <div class="row">
          {#each row as item (item.key)}
            <div class={["slot", { top: item.headset && dragging === item.headset }]} style="width:{item.w * k}px" animate:flip={{ duration: ms(620), easing: cubicInOut }}
              in:scale={{ duration: ms(500), start: .8, easing: cubicOut }}>
              {#if item.headset}
                <HeadsetView headset={item.headset} place={nameOf(item.headset.on)}
                  onopen={() => (open = { kind: "headset", id: item.headset!.address })}
                  ondrag={(x, y) => { dragging = item.headset!; const id = deviceAt(x, y); over = id && id !== item.headset!.on && item.headset!.known.includes(id) ? id : null; }}
                  ondrop={(x, y) => dropHeadset(item.headset!, x, y)} />
              {:else}
                <DeviceView device={item.device} me={s.me} over={over === item.key} chosen={device?.id === item.key}
                  dim={dragging !== null && (dragging === "files" ? !item.device?.online : !dragging.known.includes(item.key))}
                  hint={dragging === "files" ? "Enviar aquí" : "Escuchar aquí"} icon={dragging === "files" ? "arrow-down" : ""}
                  transfers={s.transfers.filter((t) => t.device === item.key)}
                  onopen={() => (open = item.device ? { kind: "device", id: item.key } : { kind: "settings" })} />
              {/if}
            </div>
          {/each}
          {#if !s.devices.length}
            <div class="hello">
              <Logo />
              <h1>Trae aquí tus otros equipos</h1>
              <p class="soft">Instala NexoDrop en ellos y conéctalos a la misma red. Podrás pasarles archivos, copiar en uno y pegar en otro, y turnarte los cascos.</p>
              <button class="btn main big" onclick={() => (open = { kind: "pair" })}><Icon name="plus" size={15} />Añadir equipo</button>
            </div>
          {/if}
        </div>
      </section>

      <Recent {s} {run} />
      {#if bridge.demo}<p class="demo end">Demo con equipos simulados</p>{/if}
    </div>

    {#if device}{#key device.id}<DevicePanel {device} {run} {close} {say} />{/key}
    {:else if headset}{#key headset.address}<HeadsetPanel {headset} {run} all={[s.me, ...s.devices.filter((d) => d.trusted)]} me={s.me.id} {close} move={moveHeadset} />{/key}
    {:else if open?.kind === "settings"}<SettingsPanel me={s.me} {run} {close} />{/if}
  </main>

  {#if open?.kind === "pair"}<PairSheet {s} {run} {close} />{/if}
  <Prompts prompts={s.prompts} me={s.me} devices={s.devices} {run} {say} />
  {#if thrown}{#key thrown.key}<div class="thrown" style="left:{thrown.x}px;top:{thrown.y}px" {@attach falling}><FileIcon title={thrown.title} files={thrown.files} /></div>{/key}{/if}
  {#if toast}<div class="toast" role="status" transition:fly={{ y: 24, duration: ms(300) }}><Icon name={toast.bad ? "warning-circle" : "check"} size={16} />{toast.text}</div>{/if}
{/if}

<style>
  .news { position: absolute; top: 5px; right: 5px; width: 9px; height: 9px; border-radius: 9px; background: var(--accent); box-shadow: 0 0 0 2px var(--bg); }
  .btn:has(.news) { position: relative; }
  main { position: relative; height: 100%; overflow: hidden;
    background: radial-gradient(62% 58% at 50% 30%, var(--lit), transparent), linear-gradient(var(--bg) 26%, var(--floor) 45%, var(--bg) 74%); }
  .view { height: 100%; display: grid; grid-template-rows: auto minmax(0, 1fr) auto; transition: padding .42s var(--out); }
  @media (min-width: 701px) { .side .view { padding-right: 352px; } }

  header { position: relative; z-index: 5; display: flex; justify-content: space-between; align-items: center; gap: 10px; padding: 12px 16px 0 16px; min-height: 52px; }
  :global([data-os="macos"]) header { padding-left: 86px; }
  .right { display: flex; gap: 8px; }
  .demo { position: absolute; left: 50%; translate: -50% 0; font-size: 14px; color: var(--soft); white-space: nowrap; pointer-events: none; }
  .end { display: none; }
  .hush { flex: 0 1 auto; display: flex; align-items: center; gap: 9px; padding: 7px 16px 7px 12px; border-radius: 18px; background: var(--card); box-shadow: var(--lift); font-size: 14px; line-height: 1.3; }
  .hush :global(svg), .hush :global(.icon) { flex: none; }
  .who { position: relative; }
  .menu { position: absolute; top: calc(100% + 8px); left: 0; width: 312px; padding: 6px; border-radius: 20px; background: var(--glass); -webkit-backdrop-filter: blur(40px) saturate(1.8); backdrop-filter: blur(40px) saturate(1.8); box-shadow: var(--float); transform-origin: 20% 0; }
  .menu button { display: grid; grid-template-columns: 24px minmax(0, 1fr) auto; align-items: center; gap: 12px; width: 100%; padding: 9px 12px; border-radius: 14px; text-align: left; }
  .menu button:hover { background: var(--fill); }
  .menu span { display: grid; }
  .menu strong { font-weight: 590; }
  .menu .soft { font-size: 14px; }
  .menu [aria-checked="true"] { color: var(--tint); }

  .stage { position: relative; display: flex; overflow: auto hidden; scrollbar-width: none; }
  .stage::-webkit-scrollbar { display: none; }
  .row { display: flex; align-items: flex-end; gap: calc(46px * var(--k)); margin: auto; padding: 12px 36px 78px; }
  .slot { flex: none; position: relative; transition: width .42s var(--out); }
  .top { z-index: 9; }

  .hello { width: 330px; margin-left: 30px; align-self: center; display: grid; justify-items: start; gap: 12px; }
  .hello h1 { font-size: 32px; line-height: 1.08; font-weight: 700; letter-spacing: -.028em; }
  .hello :global(.logo) { margin-bottom: 12px; }
  .hello p { font-size: 16px; }
  .hello .btn { margin-top: 6px; }

  .thrown { position: fixed; z-index: 60; height: 74px; pointer-events: none; }
  .toast { position: fixed; z-index: 70; left: 50%; bottom: 24px; translate: -50% 0; max-width: calc(100% - 32px); display: flex; align-items: center; gap: 9px; padding: 11px 18px 11px 14px; border-radius: 99px; background: var(--ink); color: var(--bg); font-weight: 560; box-shadow: 0 16px 40px -12px rgb(0 0 0 / .5); }

  @media (max-width: 700px) {
    .view { display: block; overflow-y: auto; }
    .stage { height: 348px; scroll-snap-type: x proximity; }
    .slot { scroll-snap-align: center; }
    .row { padding-inline: 24px; }
    header .demo { display: none; }
    header { flex-wrap: wrap; }
    .hush { order: 3; flex: 1 0 100%; margin-top: 2px; }
    .end { display: block; position: static; translate: none; text-align: center; padding: 0 0 26px; }
    .hello { width: 250px; margin-left: 20px; }
    .hello h1 { font-size: 25px; }
  }
</style>
