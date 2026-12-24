<script lang="ts">
  import { flip } from "svelte/animate";
  import { cubicInOut } from "svelte/easing";
  import { bridge } from "./lib/bridge";
  import type { Device, Headset, Snapshot, Visibility } from "./lib/types";
  import Clips from "./Clips.svelte";
  import DeviceView from "./DeviceView.svelte";
  import DeviceSheet from "./DeviceSheet.svelte";
  import HeadsetSheet from "./HeadsetSheet.svelte";
  import HeadsetView from "./HeadsetView.svelte";
  import PairSheet from "./PairSheet.svelte";
  import Prompts from "./Prompts.svelte";
  import SettingsSheet from "./SettingsSheet.svelte";
  import Transfers from "./Transfers.svelte";

  let s = $state.raw<Snapshot | null>(null);
  let over = $state<string | null>(null);
  let dragging = $state<"files" | Headset | null>(null);
  let sheet = $state<{ kind: "device"; id: string } | { kind: "pair" } | { kind: "settings" } | { kind: "headset"; address: string } | null>(null);
  let toast = $state("");
  let timer: ReturnType<typeof setTimeout>;

  bridge.onState((next) => (s = next));
  bridge.onFileDrag((e) => {
    if (e.type === "leave") { dragging = over = null; return; }
    const id = deviceAt(e.x, e.y);
    const d = s?.devices.find((d) => d.id === id);
    over = d?.online ? d.id : null;
    dragging = "files";
    if (e.type !== "drop") return;
    if (over) void run(bridge.send(over, e.files));
    else say("Suelta los archivos encima de un equipo conectado.");
    dragging = over = null;
  });

  function deviceAt(x: number, y: number) {
    return document.elementFromPoint(x, y)?.closest<HTMLElement>("[data-device]")?.dataset.device ?? null;
  }
  function say(text: string) {
    toast = text;
    clearTimeout(timer);
    timer = setTimeout(() => (toast = ""), 4200);
  }
  async function run(action: Promise<unknown>) {
    try { await action; return true; } catch (e) {
      const text = typeof e === "string" ? e : "No se ha podido completar";
      say(text.charAt(0).toUpperCase() + text.slice(1));
      return false;
    }
  }

  type Item = { key: string; device: Device | null; headset?: Headset };
  /** Los cascos van justo detrás del equipo que los tiene; así, al cambiar, se deslizan. */
  const shelf = $derived.by<Item[]>(() => {
    if (!s) return [];
    const items: Item[] = [];
    const add = (device: Device | null, id: string) => {
      items.push({ key: id, device });
      for (const h of s!.headsets) if (h.on === id) items.push({ key: h.address, device: null, headset: h });
    };
    add(null, s.me.id);
    for (const d of s.devices) add(d, d.id);
    for (const h of s.headsets) if (!items.some((i) => i.headset === h)) items.push({ key: h.address, device: null, headset: h });
    return items;
  });

  const nameOf = (id: string | null) => (id === s?.me.id ? s?.me.name : s?.devices.find((d) => d.id === id)?.name) ?? "";
  const views: [Visibility, string][] = [["hidden", "Nadie"], ["trusted", "Mis equipos"], ["everyone", "Todos"]];

  function dropHeadset(h: Headset, x: number, y: number) {
    const to = deviceAt(x, y);
    over = null; dragging = null;
    if (!to || to === h.on) return;
    moveHeadset(h, to);
  }
  function moveHeadset(h: Headset, to: string) {
    if (!h.known.includes(to)) return say(`Empareja antes ${h.name} con ${nameOf(to)} por Bluetooth.`);
    void run(bridge.moveHeadset(h.address, to));
  }
  const current = $derived(sheet?.kind === "device" ? s?.devices.find((d) => d.id === (sheet as { id: string }).id) : undefined);
  const headset = $derived(sheet?.kind === "headset" ? s?.headsets.find((h) => h.address === (sheet as { address: string }).address) : undefined);
</script>

{#if s}
  <main>
    <section class="wall" aria-label="Equipos">
      <header>
        <div class="seen" role="radiogroup" aria-label="Quién puede encontrar este equipo">
          <span class="cap">Me ven</span>
          {#each views as [v, label] (v)}
            <button role="radio" aria-checked={s.me.visibility === v} class={{ on: s.me.visibility === v }}
              title={v === "everyone" ? "Durante diez minutos" : undefined}
              onclick={() => run(bridge.setVisibility(v))}>{label}</button>
          {/each}
        </div>
        <div class="acts">
          <button class="btn" onclick={() => (sheet = { kind: "settings" })}>Ajustes</button>
          <button class="btn main" onclick={() => (sheet = { kind: "pair" })}>Añadir equipo</button>
        </div>
      </header>

      <div class="scene">
        <div class="row">
          {#each shelf as item (item.key)}
            <div class="slot" animate:flip={{ duration: 520, easing: cubicInOut }}>
              {#if item.headset}
                <HeadsetView headset={item.headset} place={nameOf(item.headset.on)}
                  onopen={() => (sheet = { kind: "headset", address: item.headset!.address })}
                  ondrag={(x, y) => { dragging = item.headset!; const id = deviceAt(x, y); over = id && item.headset!.known.includes(id) ? id : null; }}
                  ondrop={(x, y) => dropHeadset(item.headset!, x, y)} />
              {:else}
                <DeviceView device={item.device} me={s.me} over={over === item.key}
                  dim={dragging !== null && (dragging === "files" ? !item.device?.online : !dragging.known.includes(item.key))}
                  hint={dragging === "files" ? "Enviar aquí" : "Escuchar aquí"}
                  transfer={s.transfers.find((t) => t.device === item.key && (t.state === "active" || t.state === "waiting"))}
                  onopen={() => (sheet = item.device ? { kind: "device", id: item.key } : { kind: "settings" })} />
              {/if}
            </div>
          {/each}
          {#if !s.devices.length}
            <button class="ghost" onclick={() => (sheet = { kind: "pair" })}>
              <span class="outline"></span>
              <strong>Añade tu primer equipo</strong>
              <span class="soft">Abre Nexo en el otro equipo, en la misma red</span>
            </button>
          {/if}
        </div>
      </div>
      <div class="board"></div>
    </section>

    <section class="cabinet">
      <Clips clips={s.clips} on={s.me.clipboard} {nameOf} me={s.me.id} {run} />
      <Transfers transfers={s.transfers} {run} />
    </section>
    {#if bridge.demo}<p class="demo">Demostración con equipos simulados. Suelta un archivo sobre un equipo o arrastra los cascos.</p>{/if}
  </main>

  {#if current}<DeviceSheet device={current} {run} close={() => (sheet = null)} {say} />{/if}
  {#if sheet?.kind === "pair"}<PairSheet {s} {run} close={() => (sheet = null)} />{/if}
  {#if sheet?.kind === "settings"}<SettingsSheet me={s.me} {run} close={() => (sheet = null)} />{/if}
  {#if headset}
    <HeadsetSheet {headset} place={nameOf(headset.on)} close={() => (sheet = null)} move={moveHeadset}
      targets={[s.me, ...s.devices].filter((d) => headset.known.includes(d.id) && d.id !== headset.on)} />
  {/if}
  <Prompts prompts={s.prompts} me={s.me} {run} />
  {#if toast}<div class="toast" role="status">{toast}</div>{/if}
{/if}

<style>
  main { height: 100%; display: grid; grid-template-rows: minmax(330px, 58%) minmax(0, 1fr) auto; }
  .wall { position: relative; display: grid; grid-template-rows: auto minmax(0, 1fr) auto; background: radial-gradient(120% 90% at 30% 10%, var(--wall), var(--wall2)); }
  header { display: flex; flex-wrap: wrap; gap: 8px 16px; justify-content: space-between; align-items: center; padding: 16px 22px 0; }
  .seen { display: flex; align-items: center; gap: 2px; }
  .cap { margin-right: 8px; color: var(--soft); }
  .seen button { min-height: 34px; padding: 0 11px; border-radius: 9px; font-weight: 550; color: var(--soft); }
  .seen button:hover { color: var(--ink); }
  .seen button.on { background: var(--ink); color: var(--wall); }
  .acts { display: flex; gap: 8px; }

  .scene { overflow: auto hidden; display: flex; scrollbar-width: none; }
  .row { display: flex; align-items: flex-end; gap: clamp(20px, 3.6vw, 52px); margin: auto auto 0; padding: 12px 34px 0; }
  .slot { flex: none; }
  /* La balda: canto iluminado y labio en sombra. */
  .board { height: 30px; background: linear-gradient(var(--edge) 0 12px, var(--lip) 12px); box-shadow: 0 10px 18px -8px var(--shade); z-index: 1; }

  .ghost { display: grid; justify-items: center; gap: 2px; padding: 0 12px; color: var(--ink); }
  .ghost .outline { order: 3; width: 74px; height: 142px; margin-top: 14px; border: 2.5px dashed currentColor; border-bottom-width: 0; border-radius: 16px 16px 0 0; opacity: .45; }

  .cabinet { display: grid; grid-template-columns: minmax(0, 1fr) minmax(0, 1fr); background: var(--cab); min-height: 0; }
  .demo { padding: 8px 22px; font-size: 13px; color: var(--soft); border-top: 1px solid var(--rule); background: var(--cab); }

  .toast { position: fixed; left: 50%; bottom: 26px; translate: -50% 0; max-width: calc(100% - 32px); padding: 12px 18px; border-radius: 14px; background: var(--ink); color: var(--cab); font-weight: 550; z-index: 40; }

  @media (max-width: 700px) {
    main { grid-template-rows: minmax(330px, 54%) minmax(0, 1fr) auto; }
    header { padding: 12px 16px 0; }
    .cap { display: none; }
    .acts .btn { padding: 0 12px; }
    .cabinet { grid-template-columns: minmax(0, 1fr); grid-auto-rows: max-content; overflow-y: auto; }
    .seen { flex: 1 0 100%; }
    .row { padding: 12px 20px 0; }
  }
</style>
