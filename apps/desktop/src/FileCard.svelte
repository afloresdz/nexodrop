<script lang="ts">
  import { bridge } from "./lib/bridge";
  import { bytes, left, live, percent } from "./lib/format";
  import type { Device, Me, Transfer } from "./lib/types";
  import FileIcon from "./FileIcon.svelte";
  import Icon from "./Icon.svelte";
  import Mini from "./Mini.svelte";

  let { t, from, when, run }: { t: Transfer; from?: Device | Me; when: string; run: (p: Promise<unknown>) => Promise<boolean> } = $props();
  const going = $derived(live(t));
  const openable = $derived(t.state === "done" && !t.outgoing && t.paths.length > 0);
  const more = $derived(t.files > 1 && t.title.includes(".") ? ` y ${t.files - 1} más` : "");
  const detail = $derived.by(() => {
    switch (t.state) {
      case "waiting": return "Esperando respuesta";
      case "active": return `${bytes(t.done)} de ${bytes(t.size)}`;
      case "done": return t.files > 1 ? `${t.files} archivos, ${bytes(t.size)}` : bytes(t.size);
      case "declined": return "Rechazado";
      case "cancelled": return "Cancelado";
      case "failed": return t.error ? t.error.charAt(0).toUpperCase() + t.error.slice(1) : "No se completó";
    }
  });
</script>

{#snippet inside()}
  <span class="top">
    <span class={["icon", { off: t.state !== "done" && !going }]}><FileIcon title={t.title} files={t.files} /></span>
    {#if t.state === "active"}<span class="big num">{percent(t)}<small> %</small></span>{/if}
  </span>
  <strong class="cut">{t.title}{more}</strong>
  <span class={["detail num", t.state === "failed" ? "bad" : "cut"]} title={t.error ?? undefined}>{detail}</span>
  {#if going}
    <span class="bar" role="progressbar" aria-valuenow={percent(t)} aria-valuemin="0" aria-valuemax="100" aria-label={t.title}><i class={{ wait: t.state === "waiting" }} style="width:{t.state === 'waiting' ? 30 : percent(t)}%"></i></span>
  {/if}
  <span class="foot num">
    <span class="line rest">{#if from}<Mini d={from} size={18} />{/if}<span class="cut">{t.outgoing ? "A" : "De"} {t.deviceName}</span><time>{t.state === "active" ? left(t) : when}</time></span>
    {#if openable}<span class="line act"><Icon name="folder-open" size={15} />Mostrar en la carpeta</span>{/if}
  </span>
{/snippet}

{#if openable}
  <button class="card open" onclick={() => run(bridge.reveal(t.id))} aria-label="Mostrar {t.title} en la carpeta">{@render inside()}</button>
{:else}
  <div class="card">
    {@render inside()}
    {#if going}<button class="stop" onclick={() => run(bridge.cancel(t.id))} aria-label="Cancelar {t.title}"><Icon name="x" size={12} /></button>{/if}
  </div>
{/if}

<style>
  .card { position: relative; display: flex; flex-direction: column; width: 100%; height: 100%; padding: 14px 16px 0; border-radius: 20px; overflow: hidden; text-align: left; background: var(--card); box-shadow: var(--lift); transition: translate .35s var(--out), scale .2s var(--out); }
  .open:hover { translate: 0 -3px; }
  .open:active { scale: .98; }
  .top { flex: 1; min-height: 0; display: flex; align-items: flex-start; gap: 12px; }
  .icon { height: 52px; }
  .icon.off { opacity: .45; }
  .big { font-size: 34px; line-height: 50px; font-weight: 640; letter-spacing: -.04em; }
  .big small { font-size: 17px; font-weight: 600; letter-spacing: 0; color: var(--soft); }
  strong { flex: none; font-size: 16px; font-weight: 600; letter-spacing: -.01em; }
  .detail { flex: none; color: var(--soft); font-size: 14px; }
  .detail.bad { color: var(--bad); line-height: 1.3; display: -webkit-box; -webkit-box-orient: vertical; -webkit-line-clamp: 2; line-clamp: 2; overflow: hidden; }
  .bar { flex: none; height: 6px; margin-top: 9px; border-radius: 9px; background: var(--track); overflow: hidden; }
  .bar i { display: block; height: 100%; border-radius: 9px; background: var(--go); transition: width .2s linear; }
  .bar .wait { animation: seek 1.3s ease-in-out infinite alternate; }
  @keyframes seek { to { translate: 233% 0; } }
  .foot { flex: none; position: relative; height: 40px; margin: 0 -16px; font-size: 14px; color: var(--soft); }
  .line { position: absolute; inset: 0; display: flex; align-items: center; gap: 8px; padding: 0 16px 2px; transition: opacity .2s, translate .3s var(--out); }
  time { margin-left: auto; white-space: nowrap; }
  .act { gap: 6px; font-weight: 600; color: var(--tint); opacity: 0; translate: 0 6px; }
  .open:hover .act, .open:focus-visible .act { opacity: 1; translate: 0 0; }
  .open:hover .rest, .open:focus-visible .rest { opacity: 0; translate: 0 -6px; }
  .stop { position: absolute; top: 12px; right: 12px; display: grid; place-items: center; width: 26px; height: 26px; border-radius: 50%; background: var(--fill); color: var(--soft); }
  .stop:hover { background: var(--fill2); color: var(--ink); }
  @media (pointer: coarse) { .stop { width: 38px; height: 38px; top: 8px; right: 8px; } }
  @media (max-width: 700px) { .foot { font-size: 13px; } .line { gap: 6px; padding-inline: 12px; } }
</style>
