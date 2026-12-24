<script lang="ts">
  import { art, fit, skin, type Shelf } from "./lib/art";
  import Icon from "./Icon.svelte";
  import Shot from "./Shot.svelte";

  /** Escaparate para elegir cómo se ve un equipo o unos cascos. */
  let { id, shelves, value, custom, note, pick }: {
    id: string; shelves: Shelf[]; value: string; custom: boolean; note: string; pick: (look: string | null) => void;
  } = $props();
  // Se abre por donde está el aspecto actual.
  // svelte-ignore state_referenced_locally
  let shelf = $state(Math.max(0, shelves.findIndex((s) => s.items.some(([look]) => look === value))));
</script>

<div class="picker">
  <button class={["auto", { on: !custom }]} aria-pressed={!custom} onclick={() => pick(null)}>
    <span><strong>Automático</strong><span class="soft">El que corresponde a su modelo</span></span>
    {#if !custom}<Icon name="check" size={16} />{/if}
  </button>
  <div class="tabs">
    {#each shelves as s, i (s.name)}
      <button class={{ on: i === shelf }} aria-pressed={i === shelf} onclick={() => (shelf = i)}>{s.name}</button>
    {/each}
  </div>
  <div class="grid">
    {#each shelves[shelf]!.items.filter(([look]) => look in art) as [look, label] (look)}
      <button class={{ on: custom && look === value }} aria-pressed={custom && look === value} onclick={() => pick(look)}>
        <span class="pic" style="--art-w:auto;--art-h:{fit(look, 118, 78)}px"><Shot name={look}>{#snippet screen()}<img src={skin(id).wall} alt="" />{/snippet}</Shot></span>
        <span class="cut">{label}</span>
      </button>
    {/each}
  </div>
  <p class="soft">{note}</p>
</div>

<style>
  /* Solo se desliza la cuadrícula: el aparato y «Listo» quedan a la vista. */
  .picker { flex: 1 1 0; min-height: 380px; display: flex; flex-direction: column; gap: 12px; }
  .picker > :not(.grid) { flex: none; }
  .auto { display: flex; align-items: center; justify-content: space-between; gap: 12px; padding: 10px 16px; border-radius: 16px; background: var(--fill); text-align: left; }
  .auto span { display: grid; }
  .auto strong { font-weight: 580; }
  .auto .soft { font-size: 13px; }
  .auto.on, .auto.on .soft { color: var(--accent); }
  .tabs { display: flex; flex-wrap: wrap; gap: 6px; }
  .tabs button { padding: 5px 11px; border-radius: 99px; background: var(--fill); font-size: 13px; font-weight: 560; }
  .tabs .on { background: var(--accent); color: var(--on-accent); }
  .grid { display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); grid-auto-rows: max-content; gap: 8px; flex: 1 1 0; min-height: 0; margin: 0 -18px; padding: 0 18px; overflow-y: auto; scrollbar-width: none; }
  .grid button { display: grid; grid-template-rows: 88px auto; justify-items: center; align-items: end; gap: 10px; padding: 12px 8px 9px; border-radius: 16px; background: var(--fill); font-size: 12.5px; font-weight: 540; transition: background .15s; }
  .auto:hover, .tabs button:not(.on):hover, .grid button:hover { background: var(--fill2); }
  .grid .on { color: var(--accent); box-shadow: inset 0 0 0 2px var(--accent); }
  .cut { max-width: 100%; }
  .pic { display: block; }
  img { position: absolute; inset: 0; width: 100%; height: 100%; object-fit: cover; }
  p { font-size: 13px; text-align: center; padding: 0 12px; }
</style>
