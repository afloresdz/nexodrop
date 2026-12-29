<script lang="ts">
  import { slide } from "svelte/transition";
  import { bridge } from "./lib/bridge";
  import { platformName, viaName } from "./lib/format";
  import { devices, drawing, fit } from "./lib/art";
  import type { Device, Prefs } from "./lib/types";
  import Icon from "./Icon.svelte";
  import Mini from "./Mini.svelte";
  import Panel from "./Panel.svelte";
  import Sure from "./Sure.svelte";
  import Switch from "./Switch.svelte";

  let { device: d, run, close, say }: {
    device: Device; run: (p: Promise<unknown>) => Promise<boolean>; close: () => void; say: (t: string) => void;
  } = $props();
  let url = $state("");
  let linking = $state(false);
  const set = (p: Partial<Prefs>) => run(bridge.setPrefs(d.id, { ...d.prefs, ...p }));
  const sub = $derived([platformName[d.platform], !d.online ? "desconectado" : d.via ? viaName[d.via].replace("Por", "por") : "", d.online && d.battery != null ? `${d.battery} % de batería` : ""].filter(Boolean).join(", "));

  const look = $derived(d.trusted ? {
    id: d.id, shelves: devices, value: drawing(d), custom: d.customLook, note: "Solo cambia cómo lo ves en este equipo.",
    pick: (look: string | null) => void run(bridge.setLook(d.id, look)),
  } : undefined);

  async function open(e: SubmitEvent) {
    e.preventDefault();
    const target = /^https?:\/\//i.test(url.trim()) ? url.trim() : `https://${url.trim()}`;
    if (await run(bridge.openUrl(d.id, target))) { say(`Abierto en ${d.name}`); close(); }
  }
</script>

<Panel title={d.name} {sub} {close} {look}>
  {#snippet art()}<Mini {d} size={fit(drawing(d), 236, 132)} />{/snippet}
  <div class="send">
  <h2>Enviar</h2>
  <div class="acts">
    <button disabled={!d.online} onclick={() => run(bridge.pickAndSend(d.id, false))}><Icon name="file" size={22} />Archivos</button>
    <button disabled={!d.online} onclick={() => run(bridge.pickAndSend(d.id, true))}><Icon name="folder-simple" size={22} />Carpeta</button>
    {#if d.trusted}<button disabled={!d.online} aria-expanded={linking} class={{ on: linking }} onclick={() => (linking = !linking)}><Icon name="link-simple" size={22} />Enlace</button>{/if}
  </div>
  </div>
  {#if linking}
    <form onsubmit={open} transition:slide={{ duration: 200 }}>
      <!-- svelte-ignore a11y_autofocus -->
      <input class="field" id="url" bind:value={url} placeholder="Pega un enlace" autocomplete="off" spellcheck="false" aria-label="Enlace para abrir en {d.name}" autofocus />
      <button class="btn main" disabled={!d.online || !url.trim()}>Abrir allí</button>
    </form>
  {/if}
  {#if d.trusted}
    <div class="group">
      <Switch label="Compartir lo que copio" on={d.prefs.clipboard} set={(clipboard) => set({ clipboard })} />
      <Switch label="Aceptar sus archivos" note="Sin preguntar cada vez" on={d.prefs.autoAccept} set={(autoAccept) => set({ autoAccept })} />
      <Switch label="Compartir los cascos" note="Para usarlos en uno o en otro. Nunca se mueven durante una llamada" on={d.prefs.headsets} set={(headsets) => set({ headsets })} />
    </div>
    {#if d.online && d.via}<p class="soft note">No está en tu red local. Mientras tanto no se turnan los cascos, y las imágenes de más de 1 MB no se copian solas.</p>{/if}
    {#if !d.family}
      <button class="group join" disabled={!d.online} onclick={() => { void run(bridge.pair(d.id)); close(); }}>
        <span><strong>Es uno de mis equipos</strong><span class="soft">Quedará emparejado con todos. Se confirma en los dos.</span></span>
        <Icon name="caret-right" size={13} />
      </button>
    {/if}
    <div class="last">
      <Sure label={d.family ? "Quitar de mis equipos" : "Olvidar este equipo"} yes={d.family ? `Sí, quitar ${d.name} de todos` : `Sí, olvidar ${d.name}`}
        act={() => { void run(bridge.forget(d.id)); close(); }} />
    </div>
  {:else}
    <button class="btn main big" onclick={() => { run(bridge.pair(d.id)); close(); }}>Emparejar</button>
    <p class="soft note">Sin emparejar puedes enviarle archivos, y tendrá que aceptarlos.</p>
  {/if}
</Panel>

<style>
  .send { flex: none; }
  h2 { margin: 0 0 7px 6px; font-size: 14px; font-weight: 580; letter-spacing: 0; color: var(--soft); }
  .acts { display: grid; grid-auto-flow: column; grid-auto-columns: minmax(0, 1fr); gap: 8px; flex: none; }
  .acts button { display: grid; justify-items: center; align-content: center; gap: 6px; height: 74px; border-radius: 16px; background: var(--fill); font-size: 14px; font-weight: 560; transition: background .15s, scale .2s var(--out); }
  .acts button:hover { background: var(--fill2); }
  .acts button:active { scale: .965; }
  .acts button.on { background: var(--accent); color: var(--on-accent); }
  .acts button:disabled { opacity: .4; }
  form { display: grid; grid-template-columns: minmax(0, 1fr) auto; gap: 8px; flex: none; }
  form .btn { min-height: 40px; }
  .btn.big { flex: none; }
  .join { display: flex !important; align-items: center; justify-content: space-between; gap: 16px; padding: 11px 14px; text-align: left; }
  .join:hover { background: var(--fill2) !important; }
  .join:disabled { opacity: .5; }
  .join span { display: grid; gap: 1px; }
  .join strong { font-weight: 510; }
  .join .soft { font-size: 14px; line-height: 1.35; }
  .last { display: grid; margin-top: auto; }
  .note { text-align: center; font-size: 14px; padding: 0 12px; }
</style>
