<script lang="ts">
  let { value }: { value: number | null } = $props();
</script>

<svg viewBox="0 0 100 100" class={{ spin: value === null }} aria-hidden="true">
  <circle cx="50" cy="50" r="44" pathLength="100" />
  <circle cx="50" cy="50" r="44" pathLength="100" class="on" stroke-dasharray="{value ?? 22} 100" />
</svg>

<style>
  svg { display: block; width: 100%; height: 100%; rotate: -90deg; }
  circle { fill: none; stroke: rgb(255 255 255 / .25); stroke-width: 7; }
  .on { stroke: #fff; stroke-linecap: round; transition: stroke-dasharray .2s linear; }
  .spin { animation: spin 1.1s linear infinite; }
  @keyframes spin { to { rotate: 270deg; } }
</style>
