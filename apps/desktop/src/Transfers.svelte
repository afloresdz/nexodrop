<script lang="ts">
  import { bridge } from "./lib/bridge";
  import { bytes, left, look, percent } from "./lib/format";
  import type { Transfer } from "./lib/types";

  let { transfers, run }: { transfers: Transfer[]; run: (p: Promise<unknown>) => Promise<boolean> } = $props();
  const live = (t: Transfer) => t.state === "active" || t.state === "waiting";
  function line(t: Transfer): string {
    const who = `${t.outgoing ? "Para" : "De"} ${t.deviceName}`;
    const what = t.files > 1 ? `${t.files} archivos, ${bytes(t.size)}` : bytes(t.size);
    switch (t.state) {
      case "waiting": return `${who}, esperando respuesta`;
      case "active": return `${who}, ${bytes(t.done)} de ${bytes(t.size)}, ${left(t)}`;
      case "done": return `${who}, ${what}`;
      case "declined": return `${who}, rechazado`;
      case "cancelled": return `${who}, cancelado`;
      case "failed": return `${who}. No se completó: ${t.error ?? "error"}`;
    }
  }
</script>

<section>
  <header>
    <h2>Envíos</h2>
    {#if transfers.some((t) => !live(t))}<button class="link" onclick={() => run(bridge.clearTransfers())}>Limpiar</button>{/if}
  </header>
  {#if !transfers.length}
    <p class="none">Suelta archivos o carpetas sobre un equipo del estante para enviarlos.</p>
  {:else}
    <ul>
      {#each transfers as t (t.id)}
        <li style={look(t.device)}>
          <div class="what">
            <strong class="cut">{t.title}{t.files > 1 && !t.title.includes(".") ? "" : t.files > 1 ? ` y ${t.files - 1} más` : ""}</strong>
            <span class={["soft num", { bad: t.state === "failed" }]}>{line(t)}</span>
          </div>
          {#if live(t)}
            <button class="link" onclick={() => run(bridge.cancel(t.id))} aria-label="Cancelar {t.title}">Cancelar</button>
          {:else if t.state === "done" && !t.outgoing && t.paths.length}
            <button class="link" onclick={() => run(bridge.reveal(t.id))} aria-label="Mostrar {t.title} en la carpeta">Mostrar</button>
          {/if}
          {#if live(t)}<div class="bar" role="progressbar" aria-valuenow={percent(t)} aria-valuemin="0" aria-valuemax="100" aria-label={t.title}><i style="width:{percent(t)}%"></i></div>{/if}
        </li>
      {/each}
    </ul>
  {/if}
</section>

<style>
  section { display: flex; flex-direction: column; min-height: 0; padding: 18px 0 0; }
  header { display: flex; justify-content: space-between; align-items: center; padding: 0 22px; min-height: 36px; }
  ul { list-style: none; margin: 4px 0 0; padding: 0 22px 14px; overflow-y: auto; }
  li { display: grid; grid-template-columns: minmax(0, 1fr) auto; gap: 8px 14px; align-items: center; padding: 10px 0; }
  .what { display: grid; }
  .what strong { font-weight: 600; }
  .what .soft { font-size: 13.5px; }
  .what .bad { color: var(--bad); }
  .bar { grid-column: 1 / -1; height: 8px; border-radius: 8px; background: var(--rule); overflow: hidden; }
  .bar i { display: block; height: 100%; border-radius: 8px; background: linear-gradient(90deg, var(--c), var(--c2)); transition: width .18s linear; }
  .none { padding: 10px 22px; color: var(--soft); max-width: 40ch; }
  @media (max-width: 700px) { ul { overflow: visible; } }
</style>
