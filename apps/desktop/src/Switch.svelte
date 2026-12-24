<script lang="ts">
  let { label, note = "", on, set }: { label: string; note?: string; on: boolean; set: (v: boolean) => void } = $props();
</script>

<button class="row" role="switch" aria-checked={on} onclick={() => set(!on)}>
  <span><strong>{label}</strong>{#if note}<span class="soft">{note}</span>{/if}</span>
  <i class={{ on }}></i>
</button>

<style>
  .row { display: flex; width: 100%; justify-content: space-between; align-items: center; gap: 16px; text-align: left; padding: 11px 14px; min-height: 46px; }
  .row + :global(.row) { box-shadow: 0 -.5px 0 var(--line); }
  span { display: grid; gap: 1px; }
  strong { font-weight: 510; }
  .soft { font-size: 12.5px; line-height: 1.35; }
  i { flex: none; width: 40px; height: 24px; border-radius: 24px; background: var(--fill2); padding: 2px; transition: background .25s; }
  i::before { content: ""; display: block; width: 20px; height: 20px; border-radius: 20px; background: #fff; box-shadow: 0 1px 3px rgb(0 0 0 / .3); transition: translate .3s var(--out); }
  i.on { background: var(--accent); }
  i.on::before { translate: 16px 0; }
</style>
