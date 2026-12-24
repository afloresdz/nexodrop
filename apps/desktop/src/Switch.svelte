<script lang="ts">
  let { label, note = "", on, set }: { label: string; note?: string; on: boolean; set: (v: boolean) => void } = $props();
</script>

<button class="row" role="switch" aria-checked={on} onclick={() => set(!on)}>
  <span><strong>{label}</strong>{#if note}<span class="soft">{note}</span>{/if}</span>
  <i class={{ on }}></i>
</button>

<style>
  .row { display: flex; width: 100%; justify-content: space-between; align-items: center; gap: 18px; text-align: left; padding: 5px 0; min-height: 44px; }
  span { display: grid; }
  strong { font-weight: 580; }
  .soft { font-size: 13.5px; line-height: 1.35; }
  i { flex: none; width: 44px; height: 26px; border-radius: 26px; background: color-mix(in srgb, var(--ink) 24%, transparent); padding: 3px; transition: background .2s; }
  i::before { content: ""; display: block; width: 20px; height: 20px; border-radius: 20px; background: #fff; transition: translate .25s var(--spring); }
  i.on { background: var(--accent); }
  i.on::before { translate: 18px 0; }
</style>
