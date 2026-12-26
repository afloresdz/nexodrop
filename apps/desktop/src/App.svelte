<script lang="ts">
  import { flushSync } from "svelte";
  import { cubicOut } from "svelte/easing";
  import { prefersReducedMotion } from "svelte/motion";
  import { MediaQuery } from "svelte/reactivity";
  import { fly, scale } from "svelte/transition";
  import { bridge } from "./lib/bridge";
  import type { Headset, Snapshot, Visibility } from "./lib/types";
  import DevicePanel from "./DevicePanel.svelte";
  import FileIcon from "./FileIcon.svelte";
  import HeadsetPanel from "./HeadsetPanel.svelte";
  import Icon from "./Icon.svelte";
  import PairSheet from "./PairSheet.svelte";
  import Prompts from "./Prompts.svelte";
  import Recent from "./Recent.svelte";
  import SettingsPanel from "./SettingsPanel.svelte";
  import Stage, { type View } from "./Stage.svelte";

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
    if (e.type === "leave") return drop();
    dragging = "files";
    at = { x: e.x, y: e.y };
    aim();
    if (e.type !== "drop") return;
    if (over) { throwInto(e.x, e.y, over, e.files); void run(bridge.send(over, e.files)); }
    else say("Suelta los archivos encima de un equipo conectado.", true);
    drop();
  });
  let at = $state.raw<{ x: number; y: number } | null>(null);
  /** El equipo que hay debajo de lo que se arrastra, si vale para soltarlo. */
  function aim() {
    const id = at && deviceAt(at.x, at.y);
    const can = dragging === "files" ? s?.devices.find((d) => d.id === id)?.online : id && dragging && id !== dragging.on && dragging.known.includes(id);
    over = can ? id : null;
  }
  const drop = () => { dragging = over = at = null; };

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

  const narrow = new MediaQuery("max-width: 700px");
  const looks: { id: View; icon: string; title: string }[] = [
    { id: "row", icon: "devices", title: "En fila" }, { id: "grid", icon: "squares-four", title: "En cuadrícula" }, { id: "list", icon: "list-bullets", title: "En lista" },
  ];
  let look = $state<View>(looks.find((l) => l.id === localStorage.getItem("vista"))?.id ?? "row");
  /** Cada aparato viaja de su sitio en una vista al que tiene en la otra. */
  function show(next: View) {
    localStorage.setItem("vista", next);
    const change = () => flushSync(() => (look = next));
    if (!document.startViewTransition || prefersReducedMotion.current) return change();
    const all = [...document.querySelectorAll<HTMLElement>(".slot")];
    // Solo los que se ven: los demás saldrían volando por encima del resto de la ventana.
    const tag = () => {
      const s = document.querySelector(".stage")!.getBoundingClientRect(), bottom = Math.min(s.bottom, innerHeight);
      all.forEach((el, i) => {
        const r = el.getBoundingClientRect();
        el.querySelector<HTMLElement>(".body")!.style.viewTransitionName = r.top < bottom && r.bottom > s.top && r.left < s.right && r.right > s.left ? `equipo-${i}` : "";
      });
    };
    tag();
    void document.startViewTransition(() => { change(); tag(); }).finished.then(() => {
      for (const el of all) el.querySelector<HTMLElement>(".body")?.style.removeProperty("view-transition-name");
    });
  }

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
    drop();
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

{#snippet choose()}
  <div class="looks" role="radiogroup" aria-label="Cómo ver los equipos">
    {#each looks as l (l.id)}
      <button role="radio" aria-checked={look === l.id} aria-label={l.title} title={l.title} class={{ on: look === l.id }} onclick={() => show(l.id)}><Icon name={l.icon} size={17} /></button>
    {/each}
  </div>
{/snippet}

{#if s}
  <main class={{ side }}>
    <div class="view">
      <header data-tauri-drag-region>
        <div class="who">
          <button class="btn" aria-label="Visible para {view.id === "hidden" ? "nadie" : view.title.toLowerCase()}" aria-haspopup="menu" aria-expanded={menu} onclick={(e) => { e.stopPropagation(); menu = !menu; }}>
            <Icon name={view.icon} size={17} /><span class="long">Visible para {view.id === "hidden" ? "nadie" : view.title.toLowerCase()}</span><span class="short">{view.title}</span><Icon name="caret-down" size={11} />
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
          {#if !narrow.current && s.devices.length}{@render choose()}{/if}
          <button class="btn main add" aria-label="Añadir equipo" onclick={() => (open = { kind: "pair" })}><Icon name="plus" size={14} /><span>Añadir</span></button>
          <button class="btn round" aria-label={news ? "Ajustes de este equipo. Hay una versión nueva" : "Ajustes de este equipo"} onclick={() => (open = open?.kind === "settings" ? null : { kind: "settings" })}><Icon name="gear-six" size={19} />{#if news}<b class="news"></b>{/if}</button>
        </div>
      </header>

      {#if narrow.current && s.devices.length}<div class="bar"><h2>Equipos</h2>{@render choose()}</div>{/if}
      <Stage {s} view={s.devices.length ? look : "row"} narrow={narrow.current} {over} {dragging} {at} chosen={device?.id ?? headset?.address ?? null} {nameOf} {run} {aim}
        add={() => (open = { kind: "pair" })}
        onopen={(kind, id) => (open = id === s!.me.id ? { kind: "settings" } : { kind, id })}
        ondrag={(h, x, y) => { dragging = h; at = { x, y }; aim(); }} ondrop={dropHeadset} />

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

  header { position: relative; z-index: 5; container-type: inline-size; display: flex; flex-wrap: wrap; justify-content: space-between; align-items: center; gap: 0 10px; padding: 12px 16px 0 16px; min-height: 52px; }
  :global([data-os="macos"]) header { padding-left: 86px; }
  .right { order: 1; display: flex; gap: 8px; }
  .demo { position: absolute; left: 50%; translate: -50% 0; font-size: 14px; color: var(--soft); white-space: nowrap; pointer-events: none; }
  .end, .short, .side .demo { display: none; }
  /* Un aviso largo va debajo, en su propia línea, mientras no quepa entre los botones. */
  header::before { content: ""; order: 2; flex: 0 0 100%; }
  .hush { order: 2; margin: 8px auto 0; display: flex; align-items: center; gap: 9px; padding: 7px 16px 7px 12px; border-radius: 18px; background: var(--card); box-shadow: var(--lift); font-size: 14px; line-height: 1.3; }
  .hush :global(svg), .hush :global(.icon) { flex: none; }
  .who { position: relative; }
  .menu { position: absolute; top: calc(100% + 8px); left: 0; width: 312px; padding: 6px; border-radius: 20px; background: var(--glass); -webkit-backdrop-filter: blur(40px) saturate(1.8); backdrop-filter: blur(40px) saturate(1.8); box-shadow: var(--float); transform-origin: 20% 0; }
  .menu button { display: grid; grid-template-columns: 24px minmax(0, 1fr) auto; align-items: center; gap: 12px; width: 100%; padding: 9px 12px; border-radius: 14px; text-align: left; }
  .menu button:hover { background: var(--fill); }
  .menu span { display: grid; }
  .menu strong { font-weight: 590; }
  .menu .soft { font-size: 14px; }
  .menu [aria-checked="true"] { color: var(--tint); }

  .looks { display: flex; padding: 2px; border-radius: 99px; background: var(--fill); }
  .looks button { display: grid; place-items: center; width: 38px; height: 32px; border-radius: 99px; color: var(--soft); transition: color .15s; }
  .looks button:hover { color: var(--ink); }
  .looks .on { background: var(--thumb); color: var(--ink); box-shadow: 0 1px 3px rgb(0 0 0 / .16); }
  .bar { display: flex; align-items: center; justify-content: space-between; padding: 16px 18px 0; }
  .bar h2 { font-size: 22px; font-weight: 700; }

  .thrown { position: fixed; z-index: 60; height: 74px; pointer-events: none; }
  .toast { position: fixed; z-index: 70; left: 50%; bottom: 24px; translate: -50% 0; max-width: calc(100% - 32px); display: flex; align-items: center; gap: 9px; padding: 11px 18px 11px 14px; border-radius: 99px; background: var(--ink); color: var(--bg); font-weight: 560; box-shadow: 0 16px 40px -12px rgb(0 0 0 / .5); }

  @media (max-width: 700px) {
    .view { display: block; overflow-y: auto; }
    header .demo { display: none; }
    .end { display: block; position: static; translate: none; text-align: center; padding: 0 0 26px; }
  }
  /* La cabecera se aprieta según lo que le dejen el panel y los botones de ventana del Mac. */
  @container (min-width: 1360px) { .hush { order: 0; margin-top: 0; } }
  @container (max-width: 620px) { .long, .demo { display: none; } .short { display: inline; } }
  @container (max-width: 410px) { .add { width: 36px; padding: 0; } .add span { display: none; } }
  @media (min-width: 701px) {
    @container (max-width: 366px) { .short { display: none; } }
    @container (max-width: 275px) { .looks { display: none; } }
  }
</style>
