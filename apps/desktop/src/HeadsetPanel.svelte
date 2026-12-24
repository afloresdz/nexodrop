<script lang="ts">
  import type { Device, Headset, Me } from "./lib/types";
  import Icon from "./Icon.svelte";
  import Mini from "./Mini.svelte";
  import Panel from "./Panel.svelte";
  import Shot from "./Shot.svelte";

  let { headset: h, all, me, move, close }: {
    headset: Headset; all: (Me | Device)[]; me: string; move: (h: Headset, to: string) => void; close: () => void;
  } = $props();
  const usable = (d: Me | Device) => h.known.includes(d.id) && (!("online" in d) || d.online);
</script>

<Panel title={h.name} sub={h.battery != null ? `${h.battery} % de batería` : ""} {close}>
  {#snippet art()}<span style="--art-w:auto;--art-h:132px"><Shot name="headphones" /></span>{/snippet}
  <div class="group">
    {#each all as d (d.id)}
      <button disabled={h.moving || !usable(d)} aria-pressed={h.on === d.id} onclick={() => { if (h.on !== d.id) move(h, d.id); }}>
        <span class="pic"><Mini {d} size={26} /></span>
        <span><strong class="cut">{d.name}</strong><span class="soft">{h.on === d.id ? "Suenan aquí" : !h.known.includes(d.id) ? "Sin emparejar por Bluetooth" : !usable(d) ? "Desconectado" : d.id === me ? "Este equipo" : "Escuchar aquí"}</span></span>
        {#if h.on === d.id}<Icon name="check" size={16} />{/if}
      </button>
    {/each}
  </div>
  <p class="soft">También puedes arrastrar los cascos hasta otro equipo.</p>
</Panel>

<style>
  .group button { display: grid; grid-template-columns: 44px minmax(0, 1fr) auto; gap: 12px; align-items: center; width: 100%; min-height: 60px; padding: 8px 16px 8px 12px; text-align: left; transition: background .15s; }
  .group button:hover:not(:disabled) { background: var(--fill); }
  .group button + button { box-shadow: 0 -.5px 0 var(--line); }
  .group button:disabled { opacity: .5; }
  .group button[aria-pressed="true"] { color: var(--accent); }
  .pic { display: grid; place-items: center; }
  span { display: grid; }
  strong { font-weight: 580; }
  .soft { font-size: 13px; }
  p { text-align: center; }
</style>
