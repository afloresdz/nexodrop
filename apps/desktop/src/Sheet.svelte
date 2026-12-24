<script lang="ts">
  import type { Snippet } from "svelte";
  let { title, close, children }: { title: string; close: () => void; children: Snippet } = $props();
  let el: HTMLDialogElement;
  $effect(() => { el.showModal(); });
</script>

<dialog bind:this={el} aria-label={title} onclose={close} onclick={(e) => { if (e.target === el) el.close(); }}>
  <div class="in">
    <header><h1 class="cut">{title}</h1><button class="btn" onclick={() => el.close()}>Cerrar</button></header>
    {@render children()}
  </div>
</dialog>

<style>
  dialog { width: min(440px, calc(100% - 24px)); max-height: calc(100% - 24px); padding: 0; border: 0; border-radius: 22px; background: var(--cab); color: var(--ink); box-shadow: 0 30px 80px -10px var(--shade); animation: rise .28s cubic-bezier(.2, .9, .3, 1); }
  dialog::backdrop { background: rgb(40 12 10 / .38); }
  .in { display: grid; gap: 16px; padding: 22px; }
  header { display: flex; justify-content: space-between; align-items: center; gap: 12px; }
  h1 { font-size: 23px; line-height: 1.15; font-weight: 680; font-stretch: 114%; letter-spacing: -.012em; padding-bottom: 2px; }
  @keyframes rise { from { translate: 0 18px; opacity: 0; } }
</style>
