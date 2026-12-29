<script lang="ts">
  import { bodyRatio, drawing, fit } from "./lib/art";
  import { bridge } from "./lib/bridge";
  import { bytes } from "./lib/format";
  import type { Device, Shared, Snapshot } from "./lib/types";
  import DeviceView from "./DeviceView.svelte";
  import FileIcon from "./FileIcon.svelte";
  import Icon from "./Icon.svelte";

  /** Lo que sale al elegir NexoDrop en el menú Compartir de cualquier app: qué se comparte y a quién. */
  let s = $state.raw<Snapshot | null>(null);
  let what = $state.raw<Shared | null>(null);
  let opening = $state(true);
  let to = $state<string | null>(null);
  let transfer = $state<number | null>(null);
  let done = $state(false);
  let wrong = $state("");
  let timer: ReturnType<typeof setTimeout>;

  bridge.onState((next) => {
    if (!s && !bridge.demo) document.documentElement.dataset.os = next.me.platform;
    s = next;
  });
  bridge.onShared((next) => {
    clearTimeout(timer);
    what = next;
    opening = true;
    done = false;
    again();
  });
  /** Se puede volver a elegir. */
  function again(why = "") {
    to = transfer = null;
    wrong = why && why.charAt(0).toUpperCase() + why.slice(1);
  }
  const close = () => void bridge.closeShare(false);

  const link = $derived(/^https?:\/\/\S+$/i.test(what?.text ?? ""));
  const title = $derived(!what ? "" : what.text ?? (what.files > 1 ? `${what.files} archivos` : what.title));
  const devices = $derived((s?.devices ?? []).filter((d) => d.trusted).sort((a, b) => Number(b.online) - Number(a.online)));
  const sending = $derived(s?.transfers.find((t) => t.id === transfer));

  async function pick(d: Device) {
    if (to || !what) return;
    if (!d.online) return again(`${d.name} no está conectado.`);
    wrong = "";
    to = d.id;
    try {
      transfer = await bridge.shareTo(d.id, link && opening);
      if (transfer === null) finish();
    } catch (e) {
      again(typeof e === "string" ? e : "No se ha podido enviar");
    }
  }
  function finish() {
    done = true;
    timer = setTimeout(close, 1400);
  }
  $effect(() => {
    if (!sending || done) return;
    if (sending.state === "done") finish();
    else if (sending.state === "declined") again(`${sending.deviceName} no lo ha aceptado`);
    else if (sending.state === "failed") again(sending.error ?? "No se ha podido enviar");
    else if (sending.state === "cancelled") again();
  });
  const hint = $derived(what?.text == null ? "Enviado" : link && opening ? "Abierto allí" : "Copiado allí");
  const high = (d: Device) => fit(drawing(d), 138, 104);
</script>

<svelte:window onkeydown={(e) => { if (e.key === "Escape") close(); }} />

{#if s && what}
  <main>
    <header data-tauri-drag-region>
      {#if what.text === null}<span class="file"><FileIcon title={what.title} files={what.files} /></span>
      {:else}<span class="tile"><Icon name={link ? "link-simple" : "clipboard-text"} size={25} /></span>{/if}
      <div>
        <h1 class={{ cut: what.text === null, words: what.text !== null }}>{title}</h1>
        {#if what.text === null}<p class="soft num">{what.size !== null ? bytes(what.size) : what.files > 1 ? "Con carpetas" : "Carpeta"}</p>{/if}
      </div>
      {#if link}
        <div class="seg" role="radiogroup" aria-label="Qué hacer con el enlace">
          <button role="radio" aria-checked={opening} class={{ on: opening }} onclick={() => (opening = true)}>Abrir allí</button>
          <button role="radio" aria-checked={!opening} class={{ on: !opening }} onclick={() => (opening = false)}>Copiar allí</button>
        </div>
      {/if}
    </header>

    {#if devices.length}
      <ul onwheel={(e) => { if (!e.deltaX) e.currentTarget.scrollLeft += e.deltaY; }}>
        {#each devices as d (d.id)}
          <li style="--art-w:auto;--art-h:{high(d)}px;width:{high(d) * bodyRatio(drawing(d))}px">
            <DeviceView device={d} me={s.me} view="row" over={done && to === d.id} {hint} icon="check" dim={!d.online || (to !== null && to !== d.id)}
              transfers={sending && to === d.id ? [sending] : []} chosen={to === d.id} onopen={() => pick(d)} />
          </li>
        {/each}
      </ul>
    {:else}
      <div class="none"><p>Aún no has añadido ningún equipo.</p><button class="btn main" onclick={() => bridge.closeShare(true)}>Abrir NexoDrop</button></div>
    {/if}

    <p class={["note", { bad: wrong }]} role="status">
      {#if wrong}<Icon name="warning-circle" size={16} />{wrong}
      {:else if sending && !done}Puedes cerrar esto: el envío sigue solo.
      {:else if devices.length && !devices.some((d) => d.online)}Buscando tus equipos…
      {:else if devices.length && !to}Elige a quién enviarlo.{/if}
    </p>
  </main>
{/if}

<style>
  main { height: 100%; display: grid; grid-template-rows: auto minmax(0, 1fr) 44px; overflow: hidden;
    background: radial-gradient(70% 60% at 50% 48%, var(--lit), transparent), linear-gradient(var(--bg) 40%, var(--floor) 62%, var(--bg) 88%); }
  header { display: grid; grid-template-columns: auto minmax(0, 1fr) auto; align-items: center; gap: 14px; padding: 18px 22px 0; min-height: 74px; }
  :global([data-os="macos"]) header { padding-top: 42px; }
  header > * { pointer-events: none; }
  .seg { pointer-events: auto; }
  .file { height: 56px; }
  .tile { display: grid; place-items: center; width: 52px; height: 52px; border-radius: 15px; background: var(--accent); color: var(--on-accent); }
  h1 { font-size: 17px; line-height: 1.3; font-weight: 640; letter-spacing: -.01em; }
  .words { display: -webkit-box; -webkit-box-orient: vertical; -webkit-line-clamp: 2; line-clamp: 2; overflow: hidden; overflow-wrap: anywhere; }

  /* Los aparatos se apoyan en la mesa, con el nombre debajo. */
  ul { --gap: 42px; display: flex; align-items: flex-end; justify-content: safe center; gap: var(--gap); margin: 0; padding: 0 44px 74px; overflow: auto hidden; list-style: none; scrollbar-width: none; }
  ul::-webkit-scrollbar { display: none; }
  li { flex: none; min-width: 78px; display: grid; justify-items: center; }
  li :global(.device .body) { width: fit-content; margin: 0 auto; }

  .none { display: grid; place-content: center; justify-items: center; gap: 14px; }
  .note { display: flex; align-items: center; justify-content: center; gap: 7px; padding: 0 22px 12px; color: var(--soft); }
  .bad { color: var(--bad); font-weight: 520; }
</style>
