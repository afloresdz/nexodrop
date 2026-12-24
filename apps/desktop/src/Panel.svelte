<script lang="ts">
  import type { Snippet } from "svelte";
  import { cubicOut } from "svelte/easing";
  import { prefersReducedMotion } from "svelte/motion";
  import { fly } from "svelte/transition";
  import Icon from "./Icon.svelte";

  /** Panel lateral. No bloquea la escena: se puede arrastrar mientras está abierto. */
  let { title, sub = "", close, art, children }: { title: string; sub?: string; close: () => void; art?: Snippet; children: Snippet } = $props();
  const focus = (el: HTMLElement) => {
    const before = document.activeElement as HTMLElement | null;
    el.focus({ preventScroll: true });
    return () => before?.focus?.({ preventScroll: true });
  };
</script>

<svelte:window onkeydown={(e) => { if (e.key === "Escape") close(); }} />

<!-- svelte-ignore a11y_no_noninteractive_tabindex -->
<div class="panel" role="dialog" aria-label={title} tabindex="-1" {@attach focus} transition:fly={{ x: 40, duration: prefersReducedMotion.current ? 0 : 320, easing: cubicOut }}>
  <button class="btn round x" onclick={close} aria-label="Cerrar"><Icon name="x" size={14} /></button>
  <header>
    {#if art}<div class="art">{@render art()}</div>{/if}
    <h1 class="cut">{title}</h1>
    {#if sub}<p class="soft num">{sub}</p>{/if}
  </header>
  {@render children()}
</div>

<style>
  .panel { position: absolute; z-index: 20; top: 12px; right: 12px; bottom: 12px; width: 340px; padding: 24px 18px 18px; display: flex; flex-direction: column; gap: 16px; overflow-y: auto; border-radius: 26px; background: var(--glass); -webkit-backdrop-filter: blur(40px) saturate(1.8); backdrop-filter: blur(40px) saturate(1.8); box-shadow: var(--float); outline: none; }
  .x { position: absolute; top: 14px; right: 14px; z-index: 1; }
  header { display: grid; justify-items: center; text-align: center; }
  .art { height: 132px; margin: 6px 0 20px; display: flex; align-items: flex-end; justify-content: center; }
  h1 { max-width: calc(100% - 20px); font-size: 24px; line-height: 1.2; font-weight: 690; padding-bottom: 1px; }
  .panel :global(.group) { display: block; border-radius: 16px; background: var(--fill); overflow: hidden; flex: none; }
  @media (max-width: 700px) {
    .panel { top: auto; left: 0; right: 0; bottom: 0; width: auto; max-height: 88%; border-radius: 28px 28px 0 0; padding-bottom: max(18px, env(safe-area-inset-bottom)); }
  }
</style>
