<script lang="ts">
  import { bridge } from "./lib/bridge";
  import { bytes, look } from "./lib/format";
  import type { Me, Prompt } from "./lib/types";

  let { prompts, me, run }: { prompts: Prompt[]; me: Me; run: (p: Promise<unknown>) => Promise<boolean> } = $props();
  const p = $derived(prompts[0]);
  let el = $state<HTMLDialogElement>();
  $effect(() => { if (p && el && !el.open) el.showModal(); });
  const answer = (ok: boolean) => run(bridge.answer(p!.id, ok));
</script>

{#if p}
  {#key p.id}
    <dialog bind:this={el} aria-labelledby="ask" oncancel={(e) => { e.preventDefault(); void answer(false); }}>
      {#if p.kind.type === "pair"}
        <div class="duo" aria-hidden="true">
          <span class="scr" style={look(me.id)}>{p.kind.code.slice(0, 3)}</span><span class="scr" style={look(p.device)}>{p.kind.code.slice(3)}</span>
        </div>
        <h1 id="ask">¿{p.deviceName} muestra {p.kind.code.slice(0, 3)} {p.kind.code.slice(3)}?</h1>
        <p class="soft">{p.kind.answered ? `Falta que lo confirmen en ${p.deviceName}.` : "Si el número es distinto, alguien puede estar interceptando la conexión: no lo aceptes."}</p>
        <div class="acts">
          <button class="btn" onclick={() => answer(false)}>{p.kind.answered ? "Cancelar" : "Es distinto"}</button>
          <button class="btn main" disabled={p.kind.answered} onclick={() => answer(true)}>{p.kind.answered ? "Esperando" : "Es el mismo"}</button>
        </div>
      {:else}
        <h1 id="ask">{p.deviceName} quiere enviarte {p.kind.files > 1 ? `${p.kind.files} archivos` : "un archivo"}</h1>
        <p><strong>{p.kind.title}</strong>, {bytes(p.kind.size)}</p>
        {#if !p.trusted}<p class="soft">No está emparejado contigo. Acepta solo si lo esperabas.</p>{/if}
        <div class="acts">
          <button class="btn" onclick={() => answer(false)}>Rechazar</button>
          <button class="btn main" onclick={() => answer(true)}>Aceptar</button>
        </div>
      {/if}
    </dialog>
  {/key}
{/if}

<style>
  dialog { width: min(420px, calc(100% - 24px)); padding: 24px; border: 0; border-radius: 24px; background: var(--cab); color: var(--ink); box-shadow: 0 30px 80px -10px var(--shade); }
  /* WebKit estira un diálogo en rejilla si no se fija la altura. */
  dialog[open] { display: grid; gap: 12px; height: fit-content; align-content: start; }
  dialog::backdrop { background: rgb(40 12 10 / .46); }
  h1 { font-size: 22px; line-height: 1.2; font-weight: 680; font-stretch: 110%; letter-spacing: -.01em; text-wrap: balance; }
  .duo { display: grid; grid-template-columns: 1fr 1fr; border-radius: 16px; overflow: hidden; margin-bottom: 6px; }
  .scr { display: grid; place-items: center; height: 118px; color: #fff; background: linear-gradient(200deg, color-mix(in srgb, var(--c) 78%, #fff), var(--c) 65%); font-size: 54px; font-weight: 720; font-stretch: 120%; letter-spacing: .02em; font-variant-numeric: tabular-nums; }
  .acts { display: grid; grid-template-columns: 1fr 1fr; gap: 8px; margin-top: 8px; }
  .acts .btn { min-height: 46px; }
</style>
