<script lang="ts">
  import { onMount, untrack } from "svelte";
  import { scale, slide } from "svelte/transition";
  import { bridge } from "./lib/bridge";
  import { drawing, fit } from "./lib/art";
  import { platformName } from "./lib/format";
  import type { Snapshot } from "./lib/types";
  import DeviceArt from "./DeviceArt.svelte";
  import Icon from "./Icon.svelte";
  import Mini from "./Mini.svelte";

  let { s, run, close }: { s: Snapshot; run: (p: Promise<unknown>) => Promise<boolean>; close: () => void } = $props();
  let el: HTMLDialogElement;
  let address = $state("");
  let busy = $state(false);
  let manual = $state(false);
  let mine = $state<string[]>([]);
  const strangers = $derived(s.devices.filter((d) => !d.trusted));
  onMount(() => {
    el.showModal();
    el.focus();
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

<!-- El foco empieza en el diálogo, no en un botón. -->
<!-- svelte-ignore a11y_no_noninteractive_tabindex -->
<dialog bind:this={el} tabindex="-1" class={{ behind: s.prompts.length }} aria-label="Añadir equipo" onclose={close} onclick={(e) => { if (e.target === el) el.close(); }}>
  <div class="in">
    <button class="btn round x" onclick={() => el.close()} aria-label="Cerrar"><Icon name="x" size={14} /></button>
    <div class="radar">
      <span class="waves" aria-hidden="true"><i></i><i></i><i></i></span>
      <span class="self"><Mini d={s.me} size={fit(drawing(s.me), 160, 92)} /></span>
      <div class="found">
        {#each strangers as d (d.id)}
          <button disabled={busy} onclick={() => pair(bridge.pair(d.id))} in:scale={{ duration: 450, start: .5 }}>
            <span class="pic" style="--art-w:auto;--art-h:{fit(drawing(d), 118, 92)}px"><DeviceArt {d} /></span>
            <strong class="cut">{d.name}</strong><span class="soft">{platformName[d.platform]}</span>
          </button>
        {/each}
      </div>
    </div>
    <h1>{strangers.length ? "Toca el equipo que quieres añadir" : "Buscando equipos cerca"}</h1>
    <p class="soft">Abre Nexo en el otro equipo, en la misma red, y pulsa «Añadir». Este será visible para todos durante diez minutos.</p>
    <button class="more" aria-expanded={manual} onclick={() => (manual = !manual)}>¿No aparece?</button>
    {#if manual}
      <div class="manual" transition:slide={{ duration: 220 }}>
        <p class="soft">Algunas redes de empresa y de invitados impiden que los equipos se encuentren. Escribe la dirección que muestra el otro.</p>
        <form onsubmit={(e) => { e.preventDefault(); void pair(bridge.pairAddress(address.trim())); }}>
          <input class="field num" id="address" bind:value={address} placeholder="192.168.1.20:47821" autocomplete="off" spellcheck="false" aria-label="Dirección del otro equipo" />
          <button class="btn main" disabled={busy || !address.trim()}>Conectar</button>
        </form>
        {#if mine.length}<p class="soft num">La de este equipo es {mine.join(" o ")}</p>{/if}
      </div>
    {/if}
  </div>
</dialog>

<style>
  dialog { width: min(480px, calc(100% - 24px)); max-height: calc(100% - 24px); padding: 0; border: 0; border-radius: 30px; background: var(--card); color: var(--ink); box-shadow: var(--float); animation: rise .42s var(--out); overflow: hidden auto; outline: none; }
  dialog::backdrop { background: var(--veil); -webkit-backdrop-filter: blur(10px); backdrop-filter: blur(10px); animation: fade .3s; }
  /* Mientras se responde a una pregunta, esta hoja no estorba detrás. */
  .behind, .behind::backdrop { visibility: hidden; }
  @keyframes rise { from { translate: 0 24px; scale: .96; opacity: 0; } }
  @keyframes fade { from { opacity: 0; } }
  .in { display: grid; justify-items: center; text-align: center; padding: 0 28px 22px; }
  .x { position: absolute; top: 16px; right: 16px; z-index: 2; }
  .radar { position: relative; justify-self: stretch; height: 330px; margin: 0 -28px 18px; overflow: hidden; background: linear-gradient(var(--fill), transparent); }
  .self { position: absolute; left: 50%; bottom: 16px; translate: -50% 0; }
  .waves i { position: absolute; left: 50%; bottom: 54px; width: 620px; height: 620px; margin: 0 0 -310px -310px; border-radius: 50%; border: 3px solid var(--accent); background: radial-gradient(closest-side, transparent 55%, color-mix(in srgb, var(--accent) 16%, transparent)); scale: .2; opacity: 0; animation: wave 3.6s cubic-bezier(.2, .5, .5, 1) infinite; }
  .waves i:nth-child(2) { animation-delay: 1.2s; }
  .waves i:nth-child(3) { animation-delay: 2.4s; }
  @keyframes wave { 14% { opacity: .6; } to { scale: 1; opacity: 0; } }
  .found { position: absolute; inset: 42px 24px auto; display: flex; flex-wrap: wrap; justify-content: center; gap: 10px 14px; }
  .found button { display: grid; justify-items: center; width: 124px; padding: 12px 6px 8px; border-radius: 18px; line-height: 1.35; transition: background .15s, scale .2s var(--out); }
  .found button:hover { background: var(--fill); }
  .found button:active { scale: .96; }
  .pic { display: flex; align-items: flex-end; height: 94px; margin-bottom: 12px; }
  .found strong { max-width: 100%; font-weight: 610; }
  .found .soft { font-size: 12.5px; }
  h1 { font-size: 23px; line-height: 1.2; font-weight: 690; }
  .in > p { margin-top: 8px; max-width: 40ch; }
  .more { margin-top: 10px; min-height: 36px; padding: 0 10px; font-weight: 560; color: var(--accent); }
  .manual { justify-self: stretch; display: grid; gap: 12px; padding: 6px 0 4px; }
  form { display: grid; grid-template-columns: minmax(0, 1fr) auto; gap: 8px; }
  form .btn { min-height: 40px; }
</style>
