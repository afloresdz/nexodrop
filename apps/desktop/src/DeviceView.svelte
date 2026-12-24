<script lang="ts">
  import { bytes, look, percent, platformName } from "./lib/format";
  import type { Device, Me, Transfer } from "./lib/types";

  let { device, me, over, dim, hint, transfer, onopen }: {
    device: Device | null; me: Me; over: boolean; dim: boolean; hint: string;
    transfer?: Transfer; onopen: () => void;
  } = $props();
  const d = $derived(device ?? me);
  const online = $derived(device?.online ?? true);
  const state = $derived(!device ? "Este equipo" : !device.trusted ? "Sin emparejar" : online ? platformName[d.platform] : "Desconectado");
  const label = $derived(`${d.name}, ${state}${d.battery != null ? `, batería al ${d.battery} %` : ""}`);
</script>

<button class={["device", d.form, { over, dim, off: !online, new: device && !device.trusted, busy: transfer }]}
  data-device={d.id} style={look(d.id)} aria-label={label} onclick={onopen}>
  <span class="name">
    <strong class="cut">{d.name}</strong>
    <span class="soft">{over ? hint : state}</span>
  </span>
  <span class="body">
    <span class="screen">
      {#if d.form === "phone"}<i class={["cam", { pill: d.platform === "ios" }]}></i>{/if}
      {#if online}
        <span class="paper"></span>
        {#if transfer}<span class="fill" style="scale: 1 {transfer.outgoing || device ? percent(transfer) / 100 : 0}"></span>{/if}
        {#if d.battery != null}
          <span class="bat num"><i style="--b:{d.battery}%" class={{ low: d.battery < 20 }}></i>{d.battery}</span>
        {/if}
        <span class="msg">
          {#if transfer?.state === "waiting"}<small>Esperando</small>
          {:else if transfer}<b class="num">{percent(transfer)}<small> %</small></b><small class="rate num">{bytes(transfer.rate)}/s</small>{/if}
        </span>
      {/if}
    </span>
    {#if d.form === "laptop"}<span class="base"></span>{/if}
    {#if d.form === "desktop"}<span class="neck"></span><span class="foot"></span>{/if}
  </span>
</button>

<style>
  .device { display: grid; justify-items: center; gap: 14px; transition: opacity .2s; color: var(--ink); border-radius: 14px; }
  .name { display: grid; max-width: 100%; text-align: center; line-height: 1.3; }
  .name { transition: translate .32s var(--spring); }
  .over .name { translate: 0 -14px; }
  .over .name .soft { color: var(--ink); font-weight: 650; }
  .name strong { font-size: 16px; font-weight: 650; font-stretch: 108%; }
  .name .soft { font-size: 14px; }
  .dim { opacity: .38; }
  .body { position: relative; display: grid; justify-items: center; transform-origin: 50% 100%; transition: scale .32s var(--spring); filter: drop-shadow(14px 4px 9px var(--shade)); }
  .device:hover .body { scale: 1.015; }
  .over .body { scale: 1.075; }

  .screen { position: relative; overflow: hidden; display: grid; place-items: center; background: #0d0a0b; border: 5px solid var(--bezel); color: #fff; isolation: isolate; }
  .paper { position: absolute; inset: 0; background: radial-gradient(circle at 78% 112%, var(--c2) 0 46%, transparent 46.4%), linear-gradient(200deg, color-mix(in srgb, var(--c) 72%, #fff), var(--c) 62%); }
  .new .paper { filter: saturate(.25); }
  .busy .paper { filter: brightness(.66); }
  .fill { position: absolute; inset: 0; background: rgb(255 255 255 / .22); transform-origin: 50% 100%; transition: scale .18s linear; border-top: 2px solid #fff; }
  .over .screen::after { content: ""; position: absolute; inset: 0; background: rgb(0 0 0 / .32); z-index: 1; }
  .msg { position: relative; z-index: 2; display: grid; justify-items: center; font-weight: 650; line-height: 1.1; text-align: center; padding: 0 4px; text-shadow: 0 1px 8px rgb(0 0 0 / .45); }
  .msg b { font-size: 44px; font-weight: 700; font-stretch: 118%; letter-spacing: -.03em; }
  .msg b small { font-size: .45em; }
  .rate { margin-top: 4px; font-size: 13px; }
  .bat { position: absolute; z-index: 2; top: 7px; right: 9px; display: flex; align-items: center; gap: 4px; font-size: 11.5px; font-weight: 650; text-shadow: 0 1px 4px rgb(0 0 0 / .4); }
  .bat i { width: 18px; height: 9px; border-radius: 3px; border: 1.3px solid #fff; background: linear-gradient(90deg, #fff var(--b), transparent var(--b)); background-clip: content-box; padding: 1px; }
  .bat i.low { background-image: linear-gradient(90deg, #ff5a5a var(--b), transparent var(--b)); }

  .laptop .name, .desktop .name { max-width: 250px; }
  .laptop .screen { width: clamp(196px, 24vw, 262px); aspect-ratio: 1.55; border-radius: 13px 13px 0 0; border-bottom-width: 9px; }
  .base { width: calc(100% + 38px); height: 11px; margin-top: -1px; border-radius: 2px 2px 12px 12px; background: linear-gradient(90deg, transparent 43%, rgb(0 0 0 / .2) 43% 57%, transparent 57%) top / 100% 4px no-repeat, linear-gradient(var(--metal), var(--metal2)); }
  .desktop .screen { width: clamp(214px, 27vw, 296px); aspect-ratio: 1.72; border-radius: 9px; border-width: 6px; }
  .neck { width: 44px; height: 36px; background: linear-gradient(90deg, var(--metal2), var(--metal) 40%, var(--metal2)); }
  .foot { width: 116px; height: 7px; border-radius: 6px 6px 0 0; background: linear-gradient(var(--metal), var(--metal2)); }

  .phone .name { width: 104px; }
  .phone .screen { width: 80px; height: 166px; border-radius: 17px; border-width: 4px; }
  .phone .msg b { font-size: 27px; }
  .phone .rate { font-size: 11px; }
  .phone .bat { top: auto; bottom: 8px; right: 50%; translate: 50% 0; }
  .cam { position: absolute; z-index: 3; top: 6px; width: 7px; height: 7px; border-radius: 9px; background: #000; }
  .cam.pill { width: 24px; }
  .tablet .screen { width: 146px; height: 200px; border-radius: 14px; border-width: 7px; }
  .tablet .name { max-width: 150px; }
  .tablet .msg b { font-size: 36px; }

  @media (max-height: 640px), (max-width: 700px) {
    .laptop .screen { width: 186px; } .desktop .screen { width: 200px; }
    .phone .screen { width: 66px; height: 136px; } .tablet .screen { width: 112px; height: 152px; }
  }
</style>
