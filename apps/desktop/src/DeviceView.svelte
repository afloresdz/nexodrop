<script lang="ts">
  import { scale } from "svelte/transition";
  import { skin } from "./lib/art";
  import { live, percent, platformName, viaName } from "./lib/format";
  import type { Device, Me, Transfer } from "./lib/types";
  import type { View } from "./Stage.svelte";
  import Battery from "./Battery.svelte";
  import DeviceArt from "./DeviceArt.svelte";
  import Icon from "./Icon.svelte";
  import Ring from "./Ring.svelte";

  let { device, me, view, over, dim, hint, icon, transfers, chosen, onopen }: {
    device: Device | null; me: Me; view: View; over: boolean; dim: boolean; hint: string; icon: string;
    transfers: Transfer[]; chosen: boolean; onopen: () => void;
  } = $props();
  const d = $derived(device ?? me);
  const online = $derived(device?.online ?? true);
  const fresh = $derived(device !== null && !device.trusted);
  // En fila, bajo los aparatos estrechos no caben los dos: si no está en la red local, eso va antes que la batería.
  const small = $derived(view === "row" && (d.form === "phone" || d.form === "tablet"));
  const charge = $derived(online && !fresh && d.battery != null && !(small && device?.via));
  const status = $derived(!device ? "Este equipo" : fresh ? "Emparejar" : online ? (device.via ? viaName[device.via] : platformName[d.platform]) : "Desconectado");
  // En los aparatos estrechos, si hay batería sobra decir el sistema: ya se ve qué es.
  const brief = $derived(charge && small);
  const now = $derived(transfers.find(live));

  // Al terminar un envío, la pantalla lo celebra un momento.
  let last: number | null = null;
  let done = $state(false);
  $effect(() => {
    if (now) { last = now.id; done = false; return; }
    if (last === null) return;
    const ended = transfers.find((t) => t.id === last);
    last = null;
    if (ended?.state !== "done") return;
    done = true;
    setTimeout(() => (done = false), 1900);
  });
</script>

<button class={["device figure", view, d.form, { over, dim, chosen, fresh }]} data-device={d.id} style="--c:{skin(d.id).color}" onclick={onopen}
  aria-label="{d.name}, {status}{charge ? `, batería al ${d.battery} %` : ''}">
  <span class="body">
    {#if online}<span class="glow"></span>{/if}
    <DeviceArt {d} {online}>
      {#snippet screen()}
        {#if over}
          <span class="veil" transition:scale={{ duration: 160, start: 1.1 }}>{#if icon}<span class="disc"><Icon name={icon} size={24} /></span>{/if}</span>
        {:else if now}
          <span class="veil"><span class="ring"><Ring value={now.state === "waiting" ? null : percent(now)} />{#if now.state === "active"}<b class="num">{percent(now)}</b>{/if}</span></span>
        {:else if done}
          <span class="veil"><span class="disc ok" in:scale={{ duration: 420, start: .4 }}><Icon name="check" size={24} /></span></span>
        {/if}
      {/snippet}
    </DeviceArt>
  </span>
  <span class="cap">
    <strong class="cut">{d.name}</strong>
    {#if over}<span class="pill">{hint}</span>
    {:else}
      <span class="sub num">
        {#if view === "list" && now}<span class="cut">{now.outgoing ? "Enviando" : "Recibiendo"}{now.state === "active" ? `, ${percent(now)} %` : ""}</span>
        {:else if !brief}<span class="cut">{status}</span>{/if}
        {#if charge && d.battery != null}
          <Battery level={d.battery} charging={d.charging} />
        {/if}
      </span>
    {/if}
  </span>
</button>

<style>
  .body { isolation: isolate; transform-origin: 50% 100%; }
  .chosen .body { translate: 0 -5px; }
  .device:active .body { scale: .985; }
  .over .body { scale: 1.06; translate: 0 -6px; transition-timing-function: var(--spring); }
  .dim { opacity: .28; }
  .fresh .body { opacity: .8; }

  /* La luz de la pantalla que cae sobre la mesa. */
  .glow { position: absolute; z-index: -1; left: -22%; right: -22%; bottom: -13%; height: 34%; opacity: var(--glow); background: radial-gradient(50% 50% at 50% 50%, var(--c), transparent); transition: opacity .4s; }
  .over .glow { opacity: .9; }

  .pill { padding: 1px 11px; margin-top: 1px; border-radius: 99px; background: var(--accent); color: var(--on-accent); font-size: 14px; font-weight: 600; white-space: nowrap; }
  .fresh .sub { color: var(--tint); font-weight: 560; }
  .list .pill { justify-self: start; }
  /* En la lista, la pantalla es tan pequeña que el porcentaje va al lado, con letras. */
  .list .ring b { display: none; }
  .grid.over { box-shadow: 0 0 0 2.5px var(--accent); }

  .veil { position: absolute; inset: 0; display: grid; place-items: center; background: rgb(0 0 0 / .2); -webkit-backdrop-filter: blur(10px) saturate(1.7); backdrop-filter: blur(10px) saturate(1.7); }
  .ring { position: relative; display: grid; place-items: center; width: min(58cqmin, 112px); aspect-ratio: 1; }
  .ring b { position: absolute; font-size: min(17cqmin, 31px); font-weight: 640; letter-spacing: -.03em; }
  /* El icono crece y mengua con su círculo, que en la lista es diminuto. */
  .disc { --d: min(52cqmin, 74px); display: grid; place-items: center; width: var(--d); height: var(--d); border-radius: 50%; background: rgb(255 255 255 / .96); color: var(--c); }
  .disc.ok { background: #fff; }
  .disc :global(i) { width: calc(var(--d) * .5) !important; height: calc(var(--d) * .5) !important; }
  .phone .disc { --d: 50cqmin; }
  .list .disc { --d: 72cqmin; }
</style>
