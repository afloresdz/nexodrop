<script lang="ts">
  import { bridge } from "./lib/bridge";
  import { devices, drawing, fit } from "./lib/art";
  import type { Me } from "./lib/types";
  import { version } from "../package.json";
  import Icon from "./Icon.svelte";
  import Logo from "./Logo.svelte";
  import Mini from "./Mini.svelte";
  import Panel from "./Panel.svelte";
  import Sure from "./Sure.svelte";
  import Switch from "./Switch.svelte";

  let { me, run, close }: { me: Me; run: (p: Promise<unknown>) => Promise<boolean>; close: () => void } = $props();
  const look = $derived({
    id: me.id, shelves: devices, value: drawing(me), custom: me.customLook, note: "Así lo verán también tus otros equipos.",
    pick: (look: string | null) => void run(bridge.setLook(me.id, look)),
  });
  // «Buscar» siempre contesta algo, también si no hay internet.
  let asked = $state(false);
  const news = $derived.by(() => {
    const u = me.update;
    if (!u) return null;
    if (u.stage === "manual") return { note: `Hay una más nueva, la ${u.version}`, go: "Descargar", act: () => run(bridge.updateNow()) };
    if (u.stage === "ready") return { note: `La ${u.version} está lista${u.auto ? " y se instalará al cerrar la ventana" : ""}`, go: "Actualizar", act: () => run(bridge.updateNow()) };
    const note = u.stage === "busy" ? "Buscando otra más nueva" : u.stage === "latest" ? "Es la última" : asked ? "No se ha podido comprobar" : "";
    return { note, go: "", act: () => { asked = true; void run(bridge.lookForUpdate()); } };
  });
  // Sin respuesta, esta copia no puede estar en ese menú.
  let menu = $state<boolean | null>(null);
  const ask = () => bridge.shareMenu().then((on) => (menu = on));
  void ask();
  const windows = $derived(me.platform === "windows");
  const reach = $derived(windows && !menu ? "Windows pedirá permiso de administrador una sola vez" : `Para enviar desde ${windows ? "el Explorador" : "el Finder"}, el navegador y casi cualquier app`);
  const rename = (e: Event) => run(bridge.setName((e.currentTarget as HTMLInputElement).value));
</script>

<Panel title="Este equipo" {close} {look}>
  {#snippet art()}<Mini d={me} size={fit(drawing(me), 236, 132)} />{/snippet}
  <label>Nombre con el que lo ven los demás<input class="field" id="name" value={me.name} maxlength="48" spellcheck="false" onchange={rename} /></label>
  <div class="group">
    <Switch label="Portapapeles compartido" note="Las contraseñas que tu gestor marca como secretas no salen de aquí" on={me.clipboard} set={(v) => run(bridge.setClipboard(v))} />
    {#if me.hasAudio}
      <Switch label="Los cascos siguen al sonido" note="Vienen solos cuando algo suena aquí y el otro equipo está en silencio" on={me.followAudio} set={(v) => run(bridge.setFollowAudio(v))} />
    {/if}
  </div>
  {#if menu !== null}
    <div class="group"><Switch label="En el menú Compartir {windows ? "de Windows" : "del Mac"}" note={reach} on={menu} set={(v) => run(bridge.setShareMenu(v)).then(ask)} /></div>
  {/if}
  {#if me.headsets.length}
    <div>
      <h2>Cascos que compartes</h2>
      <div class="group">
        {#each me.headsets as h (h.address)}
          <Switch label={h.name} note={h.shared ? "" : "No se ven en tus equipos"} on={h.shared} set={(v) => run(bridge.shareHeadset(h.address, v))} />
        {/each}
      </div>
    </div>
  {/if}
  <button class="group dir" onclick={() => run(bridge.pickDownloads())}>
    <Icon name="download-simple" size={20} />
    <span>Guardar lo recibido en<strong class="cut" title={me.downloads}>{me.downloads}</strong></span>
    <Icon name="caret-right" size={13} />
  </button>
  {#if me.update && news}
    <div class="group">
      <Switch label="Actualizarse sola" note="Mira en GitHub si hay una versión nueva y la instala cuando no la estés usando" on={me.update.auto} set={(v) => run(bridge.setAutoUpdate(v))} />
      <div class="row now">
        <span class="num"><strong>Versión {version}</strong><span class="soft" role="status">{news.note}</span></span>
        <button class={["btn", { main: news.go }]} disabled={me.update.stage === "busy"} onclick={news.act}>{news.go || "Buscar"}</button>
      </div>
    </div>
  {/if}
  {#if me.family}
    <Sure label="Desvincular este equipo" yes="Sí, desvincularlo de todos" act={() => { void run(bridge.forget(me.id)); close(); }} />
  {/if}
  <section aria-label="Acerca de NexoDrop">
    <Logo />
    {#if !news}<span class="soft num">Versión {version}</span>{/if}
  </section>
</Panel>

<style>
  h2 { margin: 0 0 7px 6px; font-size: 14px; font-weight: 580; letter-spacing: 0; color: var(--soft); }
  label { display: grid; gap: 7px; font-size: 14px; color: var(--soft); flex: none; }
  section { --logo: 22px; flex: none; display: flex; align-items: center; justify-content: space-between; margin-top: auto; padding: 0 8px; min-height: 22px; }
  .field { font-size: 16px; color: var(--ink); }
  .dir { display: grid !important; grid-template-columns: auto minmax(0, 1fr) auto; gap: 12px; align-items: center; padding: 11px 14px; text-align: left; }
  .dir:hover { background: var(--fill2) !important; }
  .dir span { display: grid; font-size: 14px; color: var(--soft); }
  .now { display: flex; align-items: center; justify-content: space-between; gap: 16px; padding: 11px 14px; box-shadow: 0 -.5px 0 var(--line); }
  .now > span { display: grid; gap: 1px; }
  .now .soft { font-size: 14px; line-height: 1.35; }
  strong { font-size: 14px; font-weight: 600; color: var(--ink); }
</style>
