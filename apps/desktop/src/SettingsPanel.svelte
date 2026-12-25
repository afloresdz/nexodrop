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
  <button class="group dir" onclick={() => run(bridge.pickDownloads())}>
    <Icon name="download-simple" size={20} />
    <span>Guardar lo recibido en<strong class="cut" title={me.downloads}>{me.downloads}</strong></span>
    <Icon name="caret-right" size={13} />
  </button>
  {#if me.family}
    <Sure label="Desvincular este equipo" yes="Sí, desvincularlo de todos" act={() => { void run(bridge.forget(me.id)); close(); }} />
  {/if}
  <section aria-label="Acerca de NexoDrop">
    <Logo />
    <span class="soft num">Versión {version}</span>
  </section>
</Panel>

<style>
  label { display: grid; gap: 7px; font-size: 14px; color: var(--soft); flex: none; }
  section { --logo: 22px; flex: none; display: flex; align-items: center; justify-content: space-between; margin-top: auto; padding: 0 8px; }
  .field { font-size: 16px; color: var(--ink); }
  .dir { display: grid !important; grid-template-columns: auto minmax(0, 1fr) auto; gap: 12px; align-items: center; padding: 11px 14px; text-align: left; }
  .dir:hover { background: var(--fill2) !important; }
  .dir span { display: grid; font-size: 14px; color: var(--soft); }
  strong { font-size: 14px; font-weight: 600; color: var(--ink); }
</style>
