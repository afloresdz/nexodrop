<script lang="ts">
  import { flip } from "svelte/animate";
  import { cubicOut } from "svelte/easing";
  import { prefersReducedMotion } from "svelte/motion";
  import { fly } from "svelte/transition";
  import { bridge } from "./lib/bridge";
  import { skin } from "./lib/art";
  import { ago, live } from "./lib/format";
  import type { Clip, Device, Me, Snapshot, Transfer } from "./lib/types";
  import ClipCard from "./ClipCard.svelte";
  import FileCard from "./FileCard.svelte";

  let { s, run }: { s: Snapshot; run: (p: Promise<unknown>) => Promise<boolean> } = $props();
  type Item = { key: string; at: number; clip?: Clip; file?: Transfer };
  type Show = "all" | "clips" | "files";
  let show = $state<Show>("all");
  const tabs: [Show, string][] = [["all", "Todo"], ["clips", "Copiado"], ["files", "Archivos"]];

  let now = $state(Date.now());
  $effect(() => { const t = setInterval(() => (now = Date.now()), 20e3); return () => clearInterval(t); });

  const items = $derived.by<Item[]>(() => {
    const out: Item[] = [];
    if (show !== "files") for (const clip of s.clips) out.push({ key: `c${clip.id}`, at: clip.at, clip });
    // Lo que está en marcha va siempre delante.
    if (show !== "clips") for (const file of s.transfers) out.push({ key: `f${file.id}`, at: live(file) ? Infinity : file.at, file });
    return out.sort((a, b) => b.at - a.at || b.key.localeCompare(a.key));
  });
  const any = $derived(s.clips.length + s.transfers.length > 0);
  const who = (id: string): Device | Me | undefined => (id === s.me.id ? s.me : s.devices.find((d) => d.id === id));
  const clear = () => {
    if (show !== "files") void run(bridge.clearClips());
    if (show !== "clips") void run(bridge.clearTransfers());
  };
  /** La rueda del ratón recorre la tira. */
  const wheel = (el: HTMLElement) => {
    const f = (e: WheelEvent) => {
      if (Math.abs(e.deltaY) <= Math.abs(e.deltaX) || el.scrollWidth <= el.clientWidth) return;
      e.preventDefault();
      el.scrollLeft += e.deltaY;
    };
    el.addEventListener("wheel", f, { passive: false });
    return () => el.removeEventListener("wheel", f);
  };
  const ms = $derived(prefersReducedMotion.current ? 0 : 380);
</script>

<section aria-label="Reciente">
  <header>
    <h2>Reciente</h2>
    {#if any}
      <div class="tabs" role="radiogroup" aria-label="Qué mostrar">
        {#each tabs as [id, label] (id)}
          <button role="radio" aria-checked={show === id} class={{ on: show === id }} onclick={() => (show = id)}>{label}</button>
        {/each}
      </div>
      <button class="clear" onclick={clear}>Vaciar</button>
    {/if}
  </header>
  {#if items.length}
    <ul {@attach wheel}>
      {#each items as item (item.key)}
        <li animate:flip={{ duration: ms, easing: cubicOut }} in:fly={{ y: 14, duration: ms }}
          class={{ wide: item.file && live(item.file) }} style="--c:{skin(item.clip?.origin ?? item.file!.device).color}">
          {#if item.clip}<ClipCard clip={item.clip} from={who(item.clip.origin)} here={item.clip.origin === s.me.id} when={ago(item.clip.at, now)} {run} />
          {:else}<FileCard t={item.file!} from={who(item.file!.device)} when={ago(item.file!.at, now)} {run} />{/if}
        </li>
      {/each}
    </ul>
  {:else if !s.me.clipboard && show !== "files"}
    <div class="none"><p>El portapapeles compartido está apagado.</p><button class="btn" onclick={() => run(bridge.setClipboard(true))}>Encender</button></div>
  {:else}
    <div class="none"><p>{show === "files" ? "Suelta archivos sobre un equipo para enviarlos." : "Lo que copies en un equipo aparecerá aquí y podrás pegarlo en los demás."}</p></div>
  {/if}
</section>

<style>
  section { position: relative; }
  header { display: flex; align-items: center; gap: 14px; padding: 0 28px; min-height: 36px; }
  h2 { font-size: 22px; font-weight: 700; }
  .tabs { display: flex; padding: 2px; border-radius: 99px; background: var(--fill); }
  .tabs button { min-height: 26px; padding: 0 12px; border-radius: 99px; font-size: 14px; font-weight: 530; color: var(--soft); transition: color .15s; }
  .tabs button:hover { color: var(--ink); }
  .tabs .on { background: var(--thumb); color: var(--ink); box-shadow: 0 1px 3px rgb(0 0 0 / .16); }
  .clear { margin-left: auto; padding: 6px 0; font-size: 14px; font-weight: 530; color: var(--soft); }
  .clear:hover { color: var(--ink); }
  ul { list-style: none; margin: 0; padding: 12px 28px 28px; display: flex; gap: 14px; overflow-x: auto; scrollbar-width: none; scroll-padding: 28px; }
  ul::-webkit-scrollbar { display: none; }
  li { flex: none; width: clamp(214px, 22.6vw, 262px); height: 168px; transition: width .45s var(--out); }
  .wide { width: clamp(300px, 34vw, 384px); }
  .none { display: flex; align-items: flex-start; gap: 16px; height: 170px; padding: 6px 28px 0; color: var(--soft); font-size: 15px; }
  .none p { max-width: 46ch; }
  .none .btn { color: var(--ink); }
  @media (max-width: 700px) {
    header { gap: 12px; padding: 0 18px; }
    .tabs button { padding: 0 9px; }
    ul { padding: 12px 18px 24px; display: grid; grid-template-columns: repeat(auto-fill, minmax(158px, 1fr)); gap: 12px; overflow: visible; }
    li { width: auto; height: 172px; }
    .wide { grid-column: 1 / -1; width: auto; }
    .none { padding: 6px 18px 0; height: 110px; }
  }
  @media (pointer: coarse) { .tabs button { min-height: 36px; } .clear { padding: 12px 0; } }
</style>
