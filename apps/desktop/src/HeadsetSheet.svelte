<script lang="ts">
  import type { Headset } from "./lib/types";
  import Sheet from "./Sheet.svelte";

  let { headset: h, place, targets, move, close }: {
    headset: Headset; place: string; targets: { id: string; name: string }[];
    move: (h: Headset, to: string) => void; close: () => void;
  } = $props();
</script>

<Sheet title={h.name} {close}>
  <p class="soft">{h.on ? `Conectados a ${place}` : "Sin conectar"}{h.battery != null ? `, batería al ${h.battery} %` : ""}</p>
  {#each targets as d (d.id)}
    <button class="btn main" disabled={h.moving} onclick={() => { close(); move(h, d.id); }}>Escuchar en {d.name}</button>
  {:else}
    <p>Empareja estos cascos por Bluetooth con otro de tus equipos y podrás pasarlos de uno a otro.</p>
  {/each}
</Sheet>
