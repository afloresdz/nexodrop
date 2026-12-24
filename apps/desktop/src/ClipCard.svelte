<script lang="ts">
  import { bridge } from "./lib/bridge";
  import type { Clip, Device, Me } from "./lib/types";
  import ClipImage from "./ClipImage.svelte";
  import Icon from "./Icon.svelte";
  import Mini from "./Mini.svelte";

  let { clip: c, from, here, when, run }: {
    clip: Clip; from?: Device | Me; here: boolean; when: string; run: (p: Promise<unknown>) => Promise<boolean>;
  } = $props();

  const text = $derived(c.text.trim());
  const link = $derived(/^https?:\/\/\S+$/.test(text) && URL.canParse(text) ? new URL(text) : null);
  const colour = $derived(/^#([0-9a-f]{6}|[0-9a-f]{3})$/i.test(text) ? text : null);
  const code = $derived(!link && (/[{};]\s*$|=>|<\/|\$\(|^\s*(sudo|git|npm|cargo|curl|ffmpeg|ssh|docker|cd|const|let|fn|def|import|SELECT)\s/m.test(text)));
  const path = $derived(link ? decodeURI(link.pathname + link.search).replace(/\/$/, "") : "");

  let copied = $state(false);
  async function copy() {
    if (!(await run(bridge.copyAgain(c.id)))) return;
    copied = true;
    setTimeout(() => (copied = false), 1500);
  }
</script>

<button class={["card", { image: c.image, colour }]} style={colour ? `background:${colour}` : ""} onclick={copy} aria-label="Copiar: {c.image ? 'imagen' : text}">
  {#if c.image}
    <ClipImage id={c.id} />
  {:else if colour}
    <span class="hex num">{colour.toUpperCase()}</span>
  {:else if link}
    <span class="in"><span class="tile"><Icon name="link-simple" size={17} /></span><strong class="cut">{link.hostname.replace(/^www\./, "")}</strong><span class="path">{path}</span></span>
  {:else}
    <span class="in"><span class={["text", { code, short: !code && text.length < 60 }]}>{text}</span></span>
  {/if}
  <span class="foot">
    <span class="line rest">{#if from}<Mini d={from} size={18} />{/if}<span class="cut">{here ? "Este equipo" : from?.name ?? "Otro equipo"}</span><time>{when}</time></span>
    <span class={["line act", { copied }]}><Icon name={copied ? "check" : "copy"} size={15} />{copied ? "Copiado" : "Copiar"}</span>
  </span>
</button>

<style>
  .card { position: relative; display: flex; flex-direction: column; width: 100%; height: 100%; border-radius: 20px; overflow: hidden; text-align: left; background: var(--card); box-shadow: var(--lift); transition: translate .35s var(--out), scale .2s var(--out); }
  .card:hover { translate: 0 -3px; }
  .card:active { scale: .98; }
  .in { flex: 1; min-height: 0; display: flex; flex-direction: column; padding: 15px 16px 0; overflow: hidden; }
  .tile { display: grid; place-items: center; width: 32px; height: 32px; margin-bottom: 10px; border-radius: 10px; background: var(--c); color: #fff; }
  strong { flex: none; font-size: 16px; font-weight: 640; letter-spacing: -.012em; }
  .path { color: var(--soft); font-size: 14px; line-height: 1.35; overflow-wrap: anywhere; display: -webkit-box; -webkit-box-orient: vertical; -webkit-line-clamp: 2; line-clamp: 2; overflow: hidden; }
  .text { display: -webkit-box; -webkit-box-orient: vertical; -webkit-line-clamp: 5; line-clamp: 5; overflow: hidden; overflow-wrap: anywhere; font-size: 14.5px; line-height: 1.4; white-space: pre-line; }
  .text.short { font-size: 17px; line-height: 1.32; letter-spacing: -.012em; font-weight: 520; -webkit-line-clamp: 4; line-clamp: 4; }
  .text.code { font: 500 12.5px/1.55 ui-monospace, "SF Mono", "Cascadia Code", "JetBrains Mono", monospace; }
  .hex { margin: auto; font-size: 21px; font-weight: 650; color: #fff; text-shadow: 0 1px 8px rgb(0 0 0 / .4); }

  .foot { flex: none; position: relative; height: 42px; font-size: 14px; color: var(--soft); }
  .line { position: absolute; inset: 0; display: flex; align-items: center; gap: 8px; padding: 0 16px 2px; transition: opacity .2s, translate .3s var(--out); }
  time { margin-left: auto; white-space: nowrap; }
  .act { gap: 6px; font-weight: 600; color: var(--tint); opacity: 0; translate: 0 6px; }
  .act.copied { color: var(--good); }
  .card:hover .act, .card:focus-visible .act, .act.copied { opacity: 1; translate: 0 0; }
  .card:hover .rest, .card:focus-visible .rest, .rest:has(+ .copied) { opacity: 0; translate: 0 -6px; }

  .image .foot, .colour .foot { margin-top: auto; color: #fff; background: linear-gradient(transparent, rgb(0 0 0 / .62)); height: 56px; text-shadow: 0 1px 3px rgb(0 0 0 / .4); }
  .colour .foot { background: linear-gradient(transparent, rgb(0 0 0 / .3)); }
  .image .line, .colour .line { inset: auto 0 0; height: 42px; }
  .image .act, .colour .act { color: #fff; }
  @media (max-width: 700px) { .foot { font-size: 13px; } .line { gap: 6px; padding-inline: 12px; } }
</style>
