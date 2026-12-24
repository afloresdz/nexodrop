<script lang="ts">
  import { bridge } from "./lib/bridge";
  import type { Device, Prefs } from "./lib/types";
  import Sheet from "./Sheet.svelte";
  import Switch from "./Switch.svelte";

  let { device: d, run, close, say }: {
    device: Device; run: (p: Promise<unknown>) => Promise<boolean>; close: () => void; say: (t: string) => void;
  } = $props();
  let url = $state("");
  let sure = $state(false);
  const set = (p: Partial<Prefs>) => run(bridge.setPrefs(d.id, { ...d.prefs, ...p }));

  async function open(e: SubmitEvent) {
    e.preventDefault();
    const target = /^https?:\/\//i.test(url.trim()) ? url.trim() : `https://${url.trim()}`;
    if (await run(bridge.openUrl(d.id, target))) { say(`Abierto en ${d.name}`); close(); }
  }
</script>

<Sheet title={d.name} {close}>
  <div class="send">
    <button class="btn main" disabled={!d.online} onclick={() => { run(bridge.pickAndSend(d.id, false)); close(); }}>Enviar archivos</button>
    <button class="btn" disabled={!d.online} onclick={() => { run(bridge.pickAndSend(d.id, true)); close(); }}>Enviar carpeta</button>
  </div>
  {#if d.trusted}
    <form onsubmit={open}>
      <input class="field" id="url" bind:value={url} placeholder="Pega un enlace para abrirlo allí" autocomplete="off" spellcheck="false" aria-label="Enlace" />
      <button class="btn" disabled={!d.online || !url.trim()}>Abrir</button>
    </form>
    <div>
      <Switch label="Compartir portapapeles" on={d.prefs.clipboard} set={(clipboard) => set({ clipboard })} />
      <Switch label="Aceptar sus archivos sin preguntar" on={d.prefs.autoAccept} set={(autoAccept) => set({ autoAccept })} />
      <Switch label="Turnarse los cascos" note="Puede traerlos o llevárselos, nunca durante una llamada" on={d.prefs.headsets} set={(headsets) => set({ headsets })} />
    </div>
    {#if sure}
      <button class="btn bad" onclick={() => { run(bridge.forget(d.id)); close(); }}>Sí, olvidar {d.name}</button>
    {:else}
      <button class="btn bad" onclick={() => (sure = true)}>Olvidar este equipo</button>
    {/if}
  {:else}
    <p class="soft">No está emparejado: le puedes enviar archivos y tendrá que aceptarlos.</p>
    <button class="btn" onclick={() => { run(bridge.pair(d.id)); close(); }}>Emparejar</button>
  {/if}
</Sheet>

<style>
  .send { display: grid; grid-template-columns: 1fr 1fr; gap: 8px; }
  .send .btn { min-height: 48px; }
  form { display: grid; grid-template-columns: minmax(0, 1fr) auto; gap: 8px; }
  form .btn { min-height: 40px; }
</style>
