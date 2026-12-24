<script lang="ts">
  import Icon from "./Icon.svelte";
  let { level, charging = false }: { level: number; charging?: boolean } = $props();
</script>

<span class={["bat num", { low: level < 20 && !charging }]}><i><u style="width:{Math.max(8, level)}%"></u></i>{#if charging}<Icon name="lightning" size={11} />{/if}{level} %</span>

<style>
  .bat { display: inline-flex; align-items: center; gap: 4px; white-space: nowrap; }
  i { display: block; width: 21px; height: 10.5px; border-radius: 3.5px; border: 1px solid currentColor; padding: 1.5px; }
  u { display: block; height: 100%; border-radius: 1.5px; background: currentColor; }
  .low { color: var(--bad); }
</style>
