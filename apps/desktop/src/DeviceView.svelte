<script lang="ts">
  import { scale } from "svelte/transition";
  import { skin } from "./lib/art";
  import { live, percent, platformName, viaName } from "./lib/format";
  import type { Device, Me, Transfer } from "./lib/types";
  import Battery from "./Battery.svelte";
  import DeviceArt from "./DeviceArt.svelte";
  import Icon from "./Icon.svelte";
  import Ring from "./Ring.svelte";

  let { device, me, over, dim, hint, icon, transfers, chosen, onopen }: {
    device: Device | null; me: Me; over: boolean; dim: boolean; hint: string; icon: string;
    transfers: Transfer[]; chosen: boolean; onopen: () => void;
  } = $props();
  const d = $derived(device ?? me);
  const online = $derived(device?.online ?? true);
  const fresh = $derived(device !== null && !device.trusted);
  const small = $derived(d.form === "phone" || d.form === "tablet");
  // En los aparatos estrechos no caben los dos: si no está en la red local, eso va antes que la batería.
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

<button class={["device", d.form, { over, dim, chosen, fresh }]} data-device={d.id} style="--c:{skin(d.id).color}" onclick={onopen}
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
        {#if !brief}<span class="cut">{status}</span>{/if}
        {#if charge && d.battery != null}
          <Battery level={d.battery} charging={d.charging} />
        {/if}
      </span>
    {/if}
  </span>
</button>

<style>
  .device { display: block; position: relative; width: 100%; transition: opacity .25s; border-radius: 18px; }
  .device:focus-visible { outline-offset: 10px; }
  .body { display: block; position: relative; isolation: isolate; transform-origin: 50% 100%; transition: scale .45s var(--out), translate .45s var(--out); }
  .device:hover .body, .chosen .body { translate: 0 -5px; }
  .device:active .body { scale: .985; }
  .over .body { scale: 1.06; translate: 0 -6px; transition-timing-function: var(--spring); }
  .dim { opacity: .28; }
  .fresh .body { opacity: .8; }

  /* La luz de la pantalla que cae sobre la mesa. */
  .glow { position: absolute; z-index: -1; left: -22%; right: -22%; bottom: -13%; height: 34%; opacity: var(--glow); background: radial-gradient(50% 50% at 50% 50%, var(--c), transparent); transition: opacity .4s; }
  .over .glow { opacity: .9; }

  .cap { position: absolute; top: 100%; left: 50%; translate: -50% 0; width: calc(100% + 40px); margin-top: 18px; display: grid; justify-items: center; line-height: 1.35; }
  .cap strong { max-width: 100%; font-size: 16px; font-weight: 600; letter-spacing: -.01em; }
  .sub { display: flex; align-items: center; justify-content: center; gap: 9px; max-width: 100%; color: var(--soft); font-size: 14px; white-space: nowrap; }
  .pill { padding: 1px 11px; margin-top: 1px; border-radius: 99px; background: var(--accent); color: var(--on-accent); font-size: 14px; font-weight: 600; white-space: nowrap; }
  .fresh .sub { color: var(--tint); font-weight: 560; }

  .veil { position: absolute; inset: 0; display: grid; place-items: center; background: rgb(0 0 0 / .2); -webkit-backdrop-filter: blur(10px) saturate(1.7); backdrop-filter: blur(10px) saturate(1.7); }
  .ring { position: relative; display: grid; place-items: center; width: min(58cqmin, 112px); aspect-ratio: 1; }
  .ring b { position: absolute; font-size: min(17cqmin, 31px); font-weight: 640; letter-spacing: -.03em; }
  .disc { display: grid; place-items: center; width: min(52cqmin, 74px); aspect-ratio: 1; border-radius: 50%; background: rgb(255 255 255 / .96); color: var(--c); }
  .disc.ok { background: #fff; }
  .phone .disc { width: 46cqmin; }
</style>
