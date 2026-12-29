import type { Bridge, FileDrag, Shared, Snapshot } from "./types";
import { demoBridge } from "./demo";

const inTauri = "__TAURI_INTERNALS__" in window;

async function tauriBridge(): Promise<Bridge> {
  const [{ invoke }, { listen }, { getCurrentWebview }] = await Promise.all([
    import("@tauri-apps/api/core"),
    import("@tauri-apps/api/event"),
    import("@tauri-apps/api/webview"),
  ]);
  const call = (cmd: string) => (args?: Record<string, unknown>) => invoke<void>(cmd, args);
  return {
    demo: false,
    onState(cb) {
      void listen<Snapshot>("state", (e) => cb(e.payload)).then(() => invoke<Snapshot>("snapshot").then(cb));
    },
    onFileDrag(cb: (e: FileDrag) => void) {
      void getCurrentWebview().onDragDropEvent(({ payload: p }) => {
        if (p.type === "leave") return cb({ type: "leave" });
        // Tauri dice que son píxeles físicos, pero en el Mac llegan ya en puntos, que es como mide la página.
        const scale = navigator.userAgent.includes("Mac") ? 1 : devicePixelRatio;
        const x = p.position.x / scale, y = p.position.y / scale;
        cb(p.type === "drop" ? { type: "drop", x, y, files: p.paths } : { type: "over", x, y });
      });
    },
    send: (device, files) => call("send")({ device, files }),
    pickAndSend: (device, folder) => call("pick_and_send")({ device, folder }),
    pickDownloads: () => call("pick_downloads")(),
    cancel: (transfer) => call("cancel")({ transfer }),
    reveal: (transfer) => call("reveal")({ transfer }),
    clearTransfers: () => call("clear_transfers")(),
    answer: (prompt, accept, mine) => call("answer")({ prompt, accept, mine }),
    pair: (device) => call("pair")({ device }),
    pairAddress: (address) => call("pair_address")({ address }),
    forget: (device) => call("forget")({ device }),
    setName: (name) => call("set_name")({ name }),
    setVisibility: (visibility) => call("set_visibility")({ visibility }),
    setClipboard: (on) => call("set_clipboard")({ on }),
    setFollowAudio: (on) => call("set_follow_audio")({ on }),
    setPrefs: (device, prefs) => call("set_prefs")({ device, prefs }),
    setLook: (device, look) => call("set_look")({ device, look }),
    setHeadsetLook: (address, look) => call("set_headset_look")({ address, look }),
    shareHeadset: (address, shared) => call("share_headset")({ address, shared }),
    moveHeadset: (address, to) => call("move_headset")({ address, to }),
    copyAgain: (clip) => call("copy_again")({ clip }),
    clearClips: () => call("clear_clips")(),
    openUrl: (device, url) => call("open_url")({ device, url }),
    setAutoUpdate: (on) => call("set_auto_update")({ on }),
    lookForUpdate: () => call("look_for_update")(),
    updateNow: () => call("update_now")(),
    addresses: () => invoke<string[]>("addresses"),
    onShared(cb) {
      void listen<Shared>("shared", (e) => cb(e.payload)).then(() => invoke<Shared | null>("shared").then((s) => s && cb(s)));
    },
    shareTo: (device, open) => invoke<number | null>("share_to", { device, open }),
    closeShare: (main) => call("close_share")({ main }),
    shareMenu: () => invoke<boolean | null>("share_menu"),
    setShareMenu: (on) => call("set_share_menu")({ on }),
    async clipImage(clip) {
      const png = await invoke<ArrayBuffer>("clip_image", { clip });
      return png.byteLength ? URL.createObjectURL(new Blob([png], { type: "image/png" })) : null;
    },
  };
}

export const bridge: Bridge = inTauri ? await tauriBridge() : demoBridge();
