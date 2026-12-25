<script lang="ts">
  import { bridge } from "./lib/bridge";
  import { bytes, left, live, percent, speed } from "./lib/format";
  import type { Device, Me, Transfer } from "./lib/types";
  import FileIcon from "./FileIcon.svelte";
  import Flow from "./Flow.svelte";
  import Icon from "./Icon.svelte";
  import Mini from "./Mini.svelte";

  let { t, from, when, run }: { t: Transfer; from?: Device | Me; when: string; run: (p: Promise<unknown>) => Promise<boolean> } = $props();
  const going = $derived(live(t));
  /** El tramo del gráfico que se está mirando. */
  let seen = $state<{ v: number; at: number } | null>(null);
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
  <span class="top"><span class={["icon", { off: t.state !== "done" }]}><FileIcon title={t.title} files={t.files} /></span></span>
  <strong class="cut">{t.title}{more}</strong>
  <span class={["detail num", t.state === "failed" ? "bad" : "cut"]} title={t.error ?? undefined}>{detail}{#if t.state === "done" && t.rate}<span class="pace">, a {speed(t.rate)}</span>{/if}</span>
  <span class="foot num">
    <span class="line rest">{#if from}<Mini d={from} size={18} />{/if}<span class="cut">{t.outgoing ? "A" : "De"} {t.deviceName}</span><time>{when}</time></span>
    {#if openable}<span class="line act"><Icon name="folder-open" size={15} />Mostrar en la carpeta</span>{/if}
  </span>
{/snippet}

{#if going}
  <div class="card going">
    <span class="head">
      <span class="icon"><FileIcon title={t.title} files={t.files} /></span>
      <span class="what"><strong class="cut">{t.title}{more}</strong><span class="to">{#if from}<Mini d={from} size={18} />{/if}<span class="cut">{t.outgoing ? "A" : "De"} {t.deviceName}</span></span></span>
      <button class="stop" onclick={() => run(bridge.cancel(t.id))} aria-label="Cancelar {t.title}"><Icon name="x" size={12} /></button>
    </span>
    {#if t.state === "active"}
      <span class="nums num">
        <span class="big">{percent(t)}<small> %</small></span>
        <span class="now">
          {#if seen}<b>{speed(seen.v)}</b><span class="soft">Al {seen.at} %</span>
          {:else}{#if t.rate}<b>{speed(t.rate)}</b>{/if}<span class="soft">{left(t) ? `Quedan ${left(t)}` : detail}</span>{/if}
        </span>
      </span>
      <span class="chart"><Flow {t} bind:seen /></span>
    {:else}
      <span class="nums"><span class="soft">{detail}</span></span>
      <span class="wait" role="progressbar" aria-label={t.title}><i></i></span>
    {/if}
  </div>
{:else if openable}
  <button class="card open" onclick={() => run(bridge.reveal(t.id))} aria-label="Mostrar {t.title} en la carpeta">{@render inside()}</button>
{:else}
  <div class="card">{@render inside()}</div>
{/if}

<style>
  .card { position: relative; display: flex; flex-direction: column; width: 100%; height: 100%; padding: 14px 16px 0; border-radius: 20px; overflow: hidden; text-align: left; background: var(--card); box-shadow: var(--lift); transition: translate .35s var(--out), scale .2s var(--out); }
  .open:hover { translate: 0 -3px; }
  .open:active { scale: .98; }
  .top { flex: 1; min-height: 0; display: flex; align-items: flex-start; gap: 12px; }
  .icon { height: 52px; }
  .icon.off { opacity: .45; }
  /* En marcha: la tarjeta se ensancha y el envío se dibuja abajo. */
  .going { padding: 12px 16px 14px; }
  .head { flex: none; display: flex; align-items: center; gap: 11px; }
  .head .icon { flex: none; height: 38px; }
  .what { flex: 1; display: grid; line-height: 1.3; }
  .to { display: flex; align-items: center; gap: 6px; color: var(--soft); font-size: 14px; }
  .nums { flex: none; display: flex; align-items: center; justify-content: space-between; gap: 12px; margin-top: 3px; }
  .now { display: grid; justify-items: end; line-height: 1.25; }
  .now b { font-size: 17px; font-weight: 640; letter-spacing: -.02em; }
  .now .soft { font-size: 14px; white-space: nowrap; }
  .chart { flex: 1; min-height: 0; }
  .wait { flex: none; height: 5px; margin-top: auto; border-radius: 9px; background: var(--track); overflow: hidden; }
  .wait i { display: block; width: 30%; height: 100%; border-radius: 9px; background: var(--go); animation: seek 1.3s ease-in-out infinite alternate; }
  /* La media, solo si cabe entera en la línea. */
  .detail:has(.pace) { height: 1.4em; white-space: normal; }
  .pace { display: inline-block; white-space: nowrap; }
  .big { font-size: 34px; line-height: 38px; font-weight: 640; letter-spacing: -.04em; }
  .big small { font-size: 17px; font-weight: 600; letter-spacing: 0; color: var(--soft); }
  strong { flex: none; font-size: 16px; font-weight: 600; letter-spacing: -.01em; }
  .detail { flex: none; color: var(--soft); font-size: 14px; }
  .detail.bad { color: var(--bad); line-height: 1.3; display: -webkit-box; -webkit-box-orient: vertical; -webkit-line-clamp: 2; line-clamp: 2; overflow: hidden; }
  @keyframes seek { to { translate: 233% 0; } }
  .foot { flex: none; position: relative; height: 40px; margin: 0 -16px; font-size: 14px; color: var(--soft); }
  .line { position: absolute; inset: 0; display: flex; align-items: center; gap: 8px; padding: 0 16px 2px; transition: opacity .2s, translate .3s var(--out); }
  time { margin-left: auto; white-space: nowrap; }
  .act { gap: 6px; font-weight: 600; color: var(--tint); opacity: 0; translate: 0 6px; }
  .open:hover .act, .open:focus-visible .act { opacity: 1; translate: 0 0; }
  .open:hover .rest, .open:focus-visible .rest { opacity: 0; translate: 0 -6px; }
  .stop { flex: none; align-self: flex-start; margin-right: -4px; display: grid; place-items: center; width: 26px; height: 26px; border-radius: 50%; background: var(--fill); color: var(--soft); }
  .stop:hover { background: var(--fill2); color: var(--ink); }
  @media (pointer: coarse) { .stop { width: 38px; height: 38px; margin: 0 -8px 0 0; } }
  @media (max-width: 700px) { .foot { font-size: 13px; } .line { gap: 6px; padding-inline: 12px; } }
</style>
