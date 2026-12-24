<script lang="ts">
  import { untrack } from "svelte";
  import { bridge } from "./lib/bridge";
  import { look, platformName } from "./lib/format";
  import type { Snapshot } from "./lib/types";
  import Sheet from "./Sheet.svelte";

  let { s, run, close }: { s: Snapshot; run: (p: Promise<unknown>) => Promise<boolean>; close: () => void } = $props();
  let address = $state("");
  let busy = $state(false);
  let mine = $state<string[]>([]);
  const strangers = $derived(s.devices.filter((d) => !d.trusted));
  $effect(() => {
    void run(bridge.setVisibility("everyone"));
    void bridge.addresses().then((a) => (mine = a));
  });
  // Cierra también si es el otro equipo quien inicia el emparejado.
  const paired = $derived(s.devices.filter((d) => d.trusted).length);
  const before = untrack(() => paired);
  $effect(() => { if (paired > before) close(); });
  async function pair(p: Promise<unknown>) {
    busy = true;
    const ok = await run(p);
    busy = false;
    if (ok) close();
  }
</script>

<Sheet title="Añadir equipo" {close}>
  <p class="soft">Abre esta misma pantalla en el otro equipo, en la misma red. Este será visible para todos durante diez minutos.</p>
  <ul>
    {#each strangers as d (d.id)}
      <li style={look(d.id)}>
        <i></i>
        <span><strong class="cut">{d.name}</strong><span class="soft">{platformName[d.platform]}</span></span>
        <button class="btn main" disabled={busy} onclick={() => pair(bridge.pair(d.id))}>Emparejar</button>
      </li>
    {:else}
      <li class="wait"><i></i><span>Buscando equipos cerca</span></li>
    {/each}
  </ul>
  <details>
    <summary>No aparece</summary>
    <p class="soft">Algunas redes de empresa y de invitados impiden que los equipos se encuentren. Escribe la dirección que muestra el otro.</p>
    <form onsubmit={(e) => { e.preventDefault(); void pair(bridge.pairAddress(address.trim())); }}>
      <input class="field num" id="address" bind:value={address} placeholder="192.168.1.20:47821" autocomplete="off" spellcheck="false" aria-label="Dirección del otro equipo" />
      <button class="btn" disabled={busy || !address.trim()}>Conectar</button>
    </form>
    {#if mine.length}<p class="soft num">La de este equipo: {mine.join(" o ")}</p>{/if}
  </details>
</Sheet>

<style>
  ul { list-style: none; margin: 0; padding: 0; display: grid; gap: 10px; }
  li { display: grid; grid-template-columns: 40px minmax(0, 1fr) auto; gap: 14px; align-items: center; min-height: 56px; }
  li > span { display: grid; }
  i { width: 40px; height: 40px; border-radius: 12px; background: radial-gradient(circle at 78% 112%, var(--c2) 0 46%, transparent 47%), var(--c); }
  .wait { color: var(--soft); }
  .wait i { background: none; border: 2.5px dashed currentColor; animation: turn 9s linear infinite; border-radius: 50%; }
  @keyframes turn { to { rotate: 1turn; } }
  summary { font-weight: 580; cursor: pointer; padding: 6px 0; }
  details form { display: grid; grid-template-columns: minmax(0, 1fr) auto; gap: 8px; margin: 12px 0 10px; }
  details .btn { min-height: 40px; }
</style>
