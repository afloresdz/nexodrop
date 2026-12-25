<script lang="ts">
  import { bridge } from "./lib/bridge";
  import { drawing, fit } from "./lib/art";
  import { bytes, names } from "./lib/format";
  import type { Device, Me, Prompt } from "./lib/types";
  import DeviceArt from "./DeviceArt.svelte";
  import FileIcon from "./FileIcon.svelte";
  import Icon from "./Icon.svelte";
  import Mini from "./Mini.svelte";
  import Switch from "./Switch.svelte";

  let { prompts, me, devices, run, say }: {
    prompts: Prompt[]; me: Me; devices: Device[]; run: (p: Promise<unknown>) => Promise<boolean>; say: (t: string) => void;
  } = $props();
  const p = $derived(prompts[0]);
  let el = $state<HTMLDialogElement>();
  $effect(() => {
    if (!p || !el || el.open) return;
    el.showModal();
    // Que Intro no conteste sin querer: el foco empieza en el diálogo, no en un botón.
    el.focus();
  });
  // Pregunta en la que se ha dicho que el equipo es de otra persona.
  let guest = $state(0);
  const joinable = $derived(p?.kind.type === "pair" && p.kind.joinable);
  const mine = $derived(joinable && guest !== p?.id);
  const family = $derived(devices.filter((d) => d.family).map((d) => d.name));
  let claimed = $state("");
  const answer = (ok: boolean) => {
    if (ok && mine) claimed = p!.device;
    return run(bridge.answer(p!.id, ok, mine));
  };
  // Hacen falta los dos: si allí han dicho que no, conviene saberlo.
  $effect(() => {
    if (!claimed || prompts.some((q) => q.device === claimed)) return;
    const d = devices.find((d) => d.id === claimed);
    if (d?.trusted && !d.family) say(`${d.name} queda emparejado solo con este equipo, porque allí no lo han marcado como suyo.`);
    claimed = "";
  });
  const them = $derived(p && { id: p.device, form: p.form, platform: p.platform, look: p.look });
  const code = $derived(p?.kind.type === "pair" ? p.kind.code : "");
  const high = (d: { look: string; form: Me["form"]; platform: Me["platform"] }) => fit(drawing(d), 176, 128);
</script>

{#if p && them}
  {#key p.id}
    <!-- svelte-ignore a11y_no_noninteractive_tabindex -->
    <dialog bind:this={el} tabindex="-1" aria-labelledby="ask" oncancel={(e) => { e.preventDefault(); void answer(false); }}>
      {#if p.kind.type === "pair"}
        <!-- En el dibujo del otro equipo no va el código: hay que mirarlo en el de verdad. -->
        <div class="duo" aria-hidden="true">
          <span style="--art-w:auto;--art-h:{high(me)}px"><DeviceArt d={me}>{#snippet screen()}<b class={["num", { tall: me.form === "phone" || me.form === "tablet" }]}><u>{code.slice(0, 3)}</u> <u>{code.slice(3)}</u></b>{/snippet}</DeviceArt></span>
          <span style="--art-w:auto;--art-h:{high(them)}px"><DeviceArt d={them}>{#snippet screen()}<b class="ask">?</b>{/snippet}</DeviceArt></span>
        </div>
        <h1 id="ask">¿Muestra {p.deviceName} el mismo código?</h1>
        <p class="code num" aria-label={code.split("").join(" ")}>{#each code as n, i (i)}<span class={{ gap: i === 3 }}>{n}</span>{/each}</p>
        <p class="soft">{p.kind.answered ? `Falta que lo confirmen en ${p.deviceName}.` : "Míralo en su pantalla. Si es distinto, no lo aceptes: alguien puede estar interceptando la conexión."}</p>
        {#if joinable && !p.kind.answered}
          <div class="group">
            <Switch label="Es uno de mis equipos" on={mine} set={(on) => (guest = on ? 0 : p.id)}
              note={!mine ? "Solo podrá enviarte archivos, y tendrás que aceptarlos" : family.length ? `Se empareja también con ${names(family)}` : "Se empareja con todos los tuyos, también con los que añadas después"} />
          </div>
        {/if}
        <div class="acts">
          <button class="btn big" onclick={() => answer(false)}>{p.kind.answered ? "Cancelar" : "Es distinto"}</button>
          <button class="btn big main" disabled={p.kind.answered} onclick={() => answer(true)}>{#if p.kind.answered}Esperando{:else}Es el mismo{/if}</button>
        </div>
      {:else}
        <div class="gift" aria-hidden="true"><span class="from"><Mini d={them} size={high(p)} /></span><span class="file"><FileIcon title={p.kind.title} files={p.kind.files} /></span></div>
        <h1 id="ask">{p.deviceName} quiere enviarte {p.kind.files > 1 ? `${p.kind.files} archivos` : "un archivo"}</h1>
        <p><strong>{p.kind.title}</strong><span class="soft num">, {bytes(p.kind.size)}</span></p>
        {#if !p.trusted}<p class="warn"><Icon name="warning-circle" size={17} />No está emparejado contigo. Acepta solo si lo esperabas.</p>{/if}
        <div class="acts">
          <button class="btn big" onclick={() => answer(false)}>Rechazar</button>
          <button class="btn big main" onclick={() => answer(true)}>Aceptar</button>
        </div>
      {/if}
    </dialog>
  {/key}
{/if}

<style>
  dialog { width: min(440px, calc(100% - 24px)); padding: 34px 26px 24px; border: 0; border-radius: 30px; background: var(--card); color: var(--ink); box-shadow: var(--float); outline: none; animation: rise .42s var(--out); }
  /* WebKit estira un diálogo en rejilla si no se fija la altura. */
  dialog[open] { display: grid; justify-items: center; gap: 10px; height: fit-content; align-content: start; text-align: center; }
  dialog::backdrop { background: var(--veil); -webkit-backdrop-filter: blur(10px); backdrop-filter: blur(10px); animation: fade .3s; }
  @keyframes rise { from { translate: 0 24px; scale: .96; opacity: 0; } }
  @keyframes fade { from { opacity: 0; } }
  .duo { display: flex; align-items: flex-end; justify-content: center; gap: 34px; min-height: 128px; margin-bottom: 22px; }
  .duo b { position: absolute; inset: 0; display: flex; flex-wrap: wrap; align-content: center; justify-content: center; gap: 0 .28em; background: rgb(10 10 14 / .36); font-size: 17cqw; font-weight: 680; letter-spacing: 0; }
  .duo b.tall { font-size: 30cqw; line-height: 1.12; }
  .duo b.ask { font-size: 46cqmin; }
  .duo u { text-decoration: none; }
  h1 { font-size: 22px; line-height: 1.2; font-weight: 700; text-wrap: balance; }
  .code { display: flex; gap: 6px; margin: 8px 0 4px; }
  .code span { display: grid; place-items: center; width: 44px; height: 56px; border-radius: 13px; background: var(--fill); font-size: 30px; font-weight: 640; }
  .code .gap { margin-left: 12px; }
  .group { justify-self: stretch; margin-top: 8px; border-radius: 18px; background: var(--fill); }
  .gift { position: relative; display: flex; justify-content: center; margin-bottom: 26px; }
  .file { position: absolute; bottom: -14px; right: -20px; height: 62px; }
  .warn { display: grid; grid-template-columns: auto auto; justify-content: center; gap: 8px; align-items: center; text-align: left; text-wrap: balance; color: var(--bad); font-weight: 520; font-size: 14px; }
  strong { font-weight: 620; }
  .acts { justify-self: stretch; display: grid; grid-template-columns: 1fr 1fr; gap: 10px; margin-top: 14px; }
  @media (max-width: 420px) { dialog { padding: 28px 18px 18px; } .code span { width: 38px; height: 50px; font-size: 26px; } }
</style>
