<script lang="ts">
  import ClipImage from "./ClipImage.svelte";
  import { bridge } from "./lib/bridge";
  import { ago, look } from "./lib/format";
  import type { Clip } from "./lib/types";

  let { clips, on, nameOf, me, run }: {
    clips: Clip[]; on: boolean; nameOf: (id: string) => string; me: string; run: (p: Promise<unknown>) => Promise<boolean>;
  } = $props();
  let copied = $state<number | null>(null);
  let now = $state(Date.now());
  $effect(() => { const t = setInterval(() => (now = Date.now()), 20e3); return () => clearInterval(t); });

  async function copy(c: Clip) {
    if (!(await run(bridge.copyAgain(c.id)))) return;
    copied = c.id;
    setTimeout(() => { if (copied === c.id) copied = null; }, 1400);
  }
  const isLink = (t: string) => /^https?:\/\/\S+$/.test(t);
  const pretty = (t: string) => (isLink(t) ? t.replace(/^https?:\/\/(www\.)?/, "") : t);
</script>

<section>
  <header>
    <h2>Portapapeles</h2>
    {#if clips.length}<button class="link" onclick={() => run(bridge.clearClips())}>Vaciar</button>{/if}
  </header>
  {#if !on}
    <div class="none"><p>El portapapeles compartido está apagado.</p><button class="btn" onclick={() => run(bridge.setClipboard(true))}>Encender</button></div>
  {:else if !clips.length}
    <div class="none"><p>Copia algo en cualquiera de tus equipos y pégalo aquí.</p></div>
  {:else}
    <ul>
      {#each clips as c (c.id)}
        <li>
          <button class="clip" style={look(c.origin)} onclick={() => copy(c)}>
            <i class="dot"></i>
            {#if c.image}
              <ClipImage id={c.id} />
            {:else}
              <span class="text">{pretty(c.text)}</span>
            {/if}
            <span class="from soft">{copied === c.id ? "Copiado" : `${c.origin === me ? "Aquí" : nameOf(c.origin)}, ${ago(c.at, now)}`}</span>
          </button>
        </li>
      {/each}
    </ul>
  {/if}
</section>

<style>
  section { display: flex; flex-direction: column; min-height: 0; padding: 18px 0 0; border-right: 1px solid var(--rule); }
  header { display: flex; justify-content: space-between; align-items: center; padding: 0 22px; min-height: 36px; }
  ul { list-style: none; margin: 4px 0 0; padding: 0 10px 14px; overflow-y: auto; }
  .clip { width: 100%; display: grid; grid-template-columns: 12px minmax(0, 1fr); gap: 1px 12px; padding: 10px 12px; border-radius: 12px; text-align: left; }
  .clip:hover { background: var(--hover); }
  .dot { width: 12px; height: 12px; margin-top: 5px; border-radius: 4px; background: linear-gradient(200deg, var(--c), var(--c2)); }
  .text { display: -webkit-box; -webkit-box-orient: vertical; -webkit-line-clamp: 2; line-clamp: 2; overflow: hidden; overflow-wrap: anywhere; font-weight: 500; }
  .from { grid-column: 2; font-size: 13.5px; }
  .none { padding: 10px 22px; display: grid; gap: 12px; justify-items: start; color: var(--soft); max-width: 40ch; }
  .none .btn { color: var(--ink); }
  @media (max-width: 700px) { section { border-right: 0; } ul { overflow: visible; } }
</style>
