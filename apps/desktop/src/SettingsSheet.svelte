<script lang="ts">
  import { bridge } from "./lib/bridge";
  import type { Me } from "./lib/types";
  import Sheet from "./Sheet.svelte";
  import Switch from "./Switch.svelte";

  let { me, run, close }: { me: Me; run: (p: Promise<unknown>) => Promise<boolean>; close: () => void } = $props();
  const rename = (e: Event) => run(bridge.setName((e.currentTarget as HTMLInputElement).value));
</script>

<Sheet title="Ajustes" {close}>
  <label>Nombre de este equipo<input class="field" id="name" value={me.name} maxlength="48" onchange={rename} /></label>
  <div>
    <Switch label="Portapapeles compartido" note="Lo que marcan como secreto los gestores de contraseñas no se envía" on={me.clipboard} set={(v) => run(bridge.setClipboard(v))} />
    {#if me.hasAudio}
      <Switch label="Los cascos siguen al sonido" note="Vienen solos cuando algo suena aquí y el otro equipo está en silencio" on={me.followAudio} set={(v) => run(bridge.setFollowAudio(v))} />
    {/if}
  </div>
  <div class="dir">
    <span>Guardar lo recibido en<strong class="cut" title={me.downloads}>{me.downloads}</strong></span>
    <button class="btn" onclick={() => run(bridge.pickDownloads())}>Cambiar</button>
  </div>
</Sheet>

<style>
  label { display: grid; gap: 6px; }
  .dir { display: grid; grid-template-columns: minmax(0, 1fr) auto; gap: 14px; align-items: center; }
  .dir span { display: grid; }
  strong { font-weight: 580; }
</style>
