<script lang="ts">
  import type { ComponentProps, Snippet } from "svelte";
  import { cubicOut } from "svelte/easing";
  import { prefersReducedMotion } from "svelte/motion";
  import { fly } from "svelte/transition";
  import Icon from "./Icon.svelte";
  import LookPicker from "./LookPicker.svelte";

  /** Panel lateral. No bloquea la escena: se puede arrastrar mientras está abierto. */
  let { title, sub = "", close, art, look, children }: {
    title: string; sub?: string; close: () => void; art: Snippet; look?: ComponentProps<typeof LookPicker>; children: Snippet;
  } = $props();
  let picking = $state(false);
  const focus = (el: HTMLElement) => {
    const before = document.activeElement as HTMLElement | null;
    el.focus({ preventScroll: true });
    return () => {
      // Si ya hay otro panel abierto, el foco es suyo.
      const now = document.activeElement;
      if (!now || now === document.body || el.contains(now)) before?.focus?.({ preventScroll: true });
    };
  };
</script>

<svelte:window onkeydown={(e) => { if (e.key === "Escape") close(); }} />

<!-- svelte-ignore a11y_no_noninteractive_tabindex -->
<div class={["panel", { picking }]} role="dialog" aria-label={title} tabindex="-1" {@attach focus} transition:fly={{ x: 40, duration: prefersReducedMotion.current ? 0 : 320, easing: cubicOut }}>
  <button class="btn round x" onclick={close} aria-label="Cerrar"><Icon name="x" size={14} /></button>
  <header>
    <div class="art">{@render art()}</div>
    <h1 class="cut">{title}</h1>
    {#if sub}<p class="soft num">{sub}</p>{/if}
    {#if look}<button class="btn change" onclick={() => (picking = !picking)}>{picking ? "Listo" : "Cambiar aspecto"}</button>{/if}
  </header>
  {#if look && picking}<LookPicker {...look} />{:else}{@render children()}{/if}
</div>

<style>
  .panel { position: absolute; z-index: 20; top: 12px; right: 12px; bottom: 12px; width: 340px; padding: 24px 18px 18px; display: flex; flex-direction: column; gap: 16px; overflow-y: auto; border-radius: 26px; background: var(--glass); -webkit-backdrop-filter: blur(40px) saturate(1.8); backdrop-filter: blur(40px) saturate(1.8); box-shadow: var(--float); outline: none; }
  .x { position: absolute; top: 14px; right: 14px; z-index: 1; }
  header { display: grid; justify-items: center; text-align: center; }
  .art { height: 132px; margin: 6px 0 20px; display: flex; align-items: flex-end; justify-content: center; }
  /* Al elegir aspecto, el aparato ya se ve grande en la escena: aquí deja sitio a la cuadrícula. */
  .picking .art { height: 72px; margin: 0 0 12px; }
  .picking .art > :global(*) { scale: .545; transform-origin: 50% 100%; }
  h1 { max-width: calc(100% - 20px); font-size: 22px; line-height: 1.2; font-weight: 700; padding-bottom: 1px; }
  .change { margin-top: 10px; min-height: 30px; padding: 4px 13px; font-size: 14px; }
  .panel :global(.group) { display: block; border-radius: 16px; background: var(--fill); overflow: hidden; flex: none; }
  @media (max-width: 700px) {
    .panel { top: auto; left: 0; right: 0; bottom: 0; width: auto; max-height: 88%; border-radius: 28px 28px 0 0; padding-bottom: max(18px, env(safe-area-inset-bottom)); }
  }
</style>
