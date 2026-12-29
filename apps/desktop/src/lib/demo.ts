import { picture } from "./art";
import type { Bridge, Device, Snapshot, Transfer } from "./types";

/** A qué velocidad «va» el envío de la demostración cuando lleva pasada la parte `x`: como un wifi bueno, con algún bache. */
const pace = (x: number) => 1.12e8 * (1 + .1 * Math.sin(x * 21) + .06 * Math.sin(x * 53 + 1) - .52 * Math.exp(-(((x - .17) / .022) ** 2)) - .34 * Math.exp(-(((x - .62) / .03) ** 2)) - .8 * Math.exp(-x * 70));
const paces = (x: number) => Array.from({ length: Math.min(60, Math.floor(x * 60) + 1) }, (_, i) => pace((i + .5) / 60));

/** Motor simulado: la interfaz completa sin red, para el navegador y para diseñar. */
export function demoBridge(): Bridge {
  const prefs = { clipboard: true, autoAccept: true, headsets: true };
  const now = Date.now();
  let seq = 100;
  const s: Snapshot = {
    me: {
      id: "a1mac", name: "MacBook Pro", platform: "macos", form: "laptop", look: "macbook-pro", customLook: false, battery: 82, charging: false,
      visibility: "trusted", clipboard: true, followAudio: true, downloads: "~/Descargas", port: 47821, hasAudio: true, headsets: [{ address: "AC:80:0A:11:22:33", name: "WH-1000XM5", shared: true }, { address: "14:3F:A6:44:55:66", name: "AirPods Pro de Lucía", shared: false }], family: true, lanHidden: false,
      update: { auto: true, stage: "latest", version: null },
    },
    devices: [
      { id: "b2pc", name: "Torre", platform: "windows", form: "desktop", look: "torre-pecera", customLook: false, battery: null, charging: false, trusted: true, family: true, online: true, via: null, prefs },
      { id: "c7and", name: "Pixel 10", platform: "android", form: "phone", look: "pixel", customLook: false, battery: 64, charging: true, trusted: true, family: true, online: true, via: null, prefs },
      { id: "d5ios", name: "iPhone", platform: "ios", form: "phone", look: "iphone-17-pro", customLook: false, battery: 41, charging: false, trusted: true, family: true, online: true, via: null, prefs: { ...prefs, headsets: false } },
    ],
    headsets: [{ address: "AC:80:0A:11:22:33", name: "WH-1000XM5", look: "sony-xm", customLook: false, battery: 70, on: "b2pc", known: ["a1mac", "b2pc", "c7and"], moving: false }],
    transfers: [
      { id: 2, at: now - 11e3, device: "b2pc", deviceName: "Torre", outgoing: true, title: "Montaje final.mov", files: 1, size: 3.8e9, done: 1.2e9, rate: pace(1.2 / 3.8), speeds: paces(1.2 / 3.8), state: "active", error: null, paths: [] },
      { id: 1, at: now - 26 * 60e3, device: "c7and", deviceName: "Pixel 10", outgoing: false, title: "Fotos de Cádiz", files: 48, size: 2.14e8, done: 2.14e8, rate: 9.4e7, speeds: [], state: "done", error: null, paths: ["x"] },
    ],
    clips: [
      { id: 13, origin: "b2pc", at: now - 40e3, image: null, text: "https://doc.rust-lang.org/book/ch16-00-concurrency.html" },
      { id: 14, origin: "d5ios", at: now - 6 * 60e3, image: [2400, 1520], text: "" },
      { id: 12, origin: "c7and", at: now - 9 * 60e3, image: null, text: "Calle Sagasta 14, 3.º B. El portero está hasta las ocho." },
      { id: 11, origin: "a1mac", at: now - 42 * 60e3, image: null, text: "ffmpeg -i entrada.mov -c:v libx265 -crf 22 salida.mp4" },
    ],
    prompts: [],
  };
  // Escenas sueltas para diseñar y revisar: #vacio, #muchos, #pide, #perdida, #sin-conexion, #fuera, #vpn, #nueva, #a-mano. Y #readme, #readme-muchos y #compartir-readme, solo con lo que ya funciona.
  const real = location.hash.includes("readme");
  if (real) Object.assign(s.devices[2]!, { name: "Galaxy S25", platform: "android", look: "galaxy-s", prefs });
  if (/muchos$/.test(location.hash)) {
    const more: [string, string, Device["platform"], Device["form"], string, number | null, boolean][] = [
      real ? ["h1", "Tablet del salón", "android", "tablet", "tablet", 88, true] : ["h1", "iPad del salón", "ios", "tablet", "ipad-pro", 88, true], ["h2", "Portátil del trabajo", "windows", "laptop", "thinkpad", 37, true],
      ["h3", "iMac del estudio", "macos", "desktop", "imac", null, true], ["h4", "Galaxy de Marta", "android", "phone", "galaxy-ultra", 71, true],
      ["h5", "Mac mini", "macos", "desktop", "mac-mini", null, true], ["h6", "Consola", "windows", "desktop", "steam-deck", 52, false],
      ["h7", "Servidor de casa", real ? "windows" : "linux", "desktop", "torre-malla", null, true], ["h8", "Tablet de los niños", "android", "tablet", "galaxy-tab", 12, false],
    ];
    for (const [id, name, platform, form, look, battery, online] of more) s.devices.push({ id, name, platform, form, look, customLook: false, battery, charging: false, trusted: true, family: true, online, via: null, prefs });
  }
  if (/vacio$/.test(location.hash)) Object.assign(s, { devices: [], headsets: [], clips: [], transfers: [] });
  if (location.hash === "#sin-conexion") s.devices.forEach((d, i) => (d.online = i === 0));
  if (location.hash === "#fuera") { s.devices[0]!.via = "tailscale"; s.devices[1]!.via = "vpn"; }
  if (location.hash === "#vpn") { s.me.lanHidden = true; s.devices.forEach((d) => (d.online = false)); s.transfers.shift(); }
  if (location.hash === "#nueva") s.me.update = { auto: true, stage: "ready", version: "0.2.0" };
  if (location.hash === "#a-mano") s.me.update = { auto: true, stage: "manual", version: "0.2.0" };
  if (location.hash === "#perdida") Object.assign(s.transfers[0]!, { state: "failed", error: "conexión perdida. Acerca los equipos y vuelve a intentarlo" });
  if (location.hash === "#pide") s.prompts.push({
    id: 90, device: "g8win", deviceName: "Portátil de Lucía", platform: "windows", form: "laptop", look: "", trusted: false,
    kind: { type: "files", title: "Presupuesto reforma.pdf", files: 3, size: 1.86e7 },
  });
  // Lo que «detecta» cada aparato, para poder volver a ello.
  const detected = new Map<string, string>();
  const dress = (o: { look: string; customLook: boolean }, key: string, look: string | null) => {
    if (!detected.has(key)) detected.set(key, o.look);
    Object.assign(o, { look: look ?? detected.get(key), customLook: look !== null });
    push();
  };
  let emit = (_: Snapshot) => {};
  const all = s.headsets;
  const push = () => { s.me.family = s.devices.some((d) => d.family); emit(structuredClone(s)); };
  const wait = (ms: number) => new Promise((r) => setTimeout(r, ms));
  const find = (id: string) => s.devices.find((d) => d.id === id);

  setInterval(() => {
    const active = s.transfers.filter((t) => t.state === "active");
    if (!active.length) return;
    for (const t of active) {
      t.rate = pace(t.done / t.size) * (.97 + Math.random() * .06);
      t.done = Math.min(t.size, t.done + t.rate * 0.15);
      t.speeds = paces(t.done / t.size);
      if (t.done >= t.size) Object.assign(t, { state: "done", rate: 1.06e8, speeds: [] });
    }
    push();
  }, 150);

  const start = (device: string, title: string, files: number, size: number) => {
    const t: Transfer = {
      id: ++seq, at: Date.now(), device, deviceName: find(device)?.name ?? "", outgoing: true, title, files, size,
      done: 0, rate: 0, speeds: [], state: "waiting", error: null, paths: [],
    };
    s.transfers.unshift(t);
    push();
    setTimeout(() => { if (t.state === "waiting") { t.state = "active"; push(); } }, 450);
  };

  const pairWith = async (d: Device) => {
    if (!s.devices.includes(d)) s.devices.push(d);
    const id = ++seq;
    s.prompts.push({
      id, device: d.id, deviceName: d.name, platform: d.platform, form: d.form, look: d.look, trusted: false,
      kind: { type: "pair", code: String(Math.floor(Math.random() * 1e6)).padStart(6, "0"), answered: false, joinable: !d.family },
    });
    push();
  };

  let dropped: File[] = [], menu = true;
  return {
    demo: true,
    onState(cb) { emit = cb; push(); },
    onFileDrag(cb) {
      const files = (e: DragEvent) => e.dataTransfer?.types.includes("Files");
      addEventListener("dragover", (e) => { if (files(e)) { e.preventDefault(); cb({ type: "over", x: e.clientX, y: e.clientY }); } });
      addEventListener("dragleave", (e) => { if (!e.relatedTarget) cb({ type: "leave" }); });
      addEventListener("drop", (e) => {
        if (!files(e)) return;
        e.preventDefault();
        dropped = [...(e.dataTransfer?.files ?? [])];
        cb({ type: "drop", x: e.clientX, y: e.clientY, files: dropped.map((f) => f.name) });
      });
    },
    async send(device, files) {
      const size = dropped.reduce((n, f) => n + f.size, 0);
      start(device, files[0] ?? "archivo", files.length, Math.max(size, 1.6e8));
    },
    async pickAndSend(device, folder) { start(device, folder ? "Proyecto" : "Presentación.key", folder ? 212 : 1, folder ? 7.4e8 : 3.1e8); },
    async pickDownloads() {},
    async cancel(id) { const t = s.transfers.find((t) => t.id === id); if (t) Object.assign(t, { state: "cancelled", rate: 0, speeds: [] }); push(); },
    async reveal() {},
    async clearTransfers() { s.transfers = s.transfers.filter((t) => t.state === "active" || t.state === "waiting"); push(); },
    async answer(id, accept, mine) {
      const p = s.prompts.find((p) => p.id === id);
      if (!p) return;
      if (accept && p.kind.type === "pair") { p.kind.answered = true; push(); await wait(1200); }
      s.prompts = s.prompts.filter((q) => q.id !== id);
      const d = find(p.device);
      if (d && accept) {
        const guest = { clipboard: false, autoAccept: false, headsets: false };
        Object.assign(d, { trusted: true, family: d.family || mine, prefs: mine ? prefs : d.trusted ? d.prefs : guest });
      }
      if (d && !d.trusted && s.me.visibility !== "everyone") s.devices = s.devices.filter((x) => x !== d);
      push();
    },
    async pair(id) { const d = find(id); if (d) await pairWith(d); },
    async pairAddress() {
      await wait(500);
      await pairWith({ id: "e9lin", name: "Portátil de casa", platform: "linux", form: "laptop", look: "thinkpad", customLook: false, battery: 58, charging: false, trusted: false, family: false, online: true, via: null, prefs });
    },
    async forget(id) { s.devices = s.devices.filter((d) => (id === s.me.id ? !d.family : d.id !== id)); s.headsets.forEach((h) => { if (h.on === id) h.on = null; }); push(); },
    async setName(name) { s.me.name = name.trim() || s.me.name; push(); },
    async setVisibility(v) {
      s.me.visibility = v;
      s.devices = s.devices.filter((d) => d.trusted);
      push();
      if (v !== "everyone") return;
      await wait(900);
      if (s.me.visibility === "everyone" && !find("f3tab")) {
        s.devices.push({ id: "f3tab", name: "Galaxy Tab", platform: "android", form: "tablet", look: "galaxy-tab", customLook: false, battery: null, charging: false, trusted: false, family: false, online: true, via: null, prefs });
        push();
      }
    },
    async setClipboard(on) { s.me.clipboard = on; push(); },
    async setFollowAudio(on) { s.me.followAudio = on; push(); },
    async setPrefs(id, p) { const d = find(id); if (d) d.prefs = p; push(); },
    async setLook(id, look) { const d = id === s.me.id ? s.me : find(id); if (d) dress(d, id, look); },
    async setHeadsetLook(address, look) { const h = s.headsets.find((h) => h.address === address); if (h) dress(h, address, look); },
    async shareHeadset(address, shared) {
      s.me.headsets.find((h) => h.address === address)!.shared = shared;
      s.headsets = all.filter((h) => s.me.headsets.find((m) => m.address === h.address)?.shared);
      push();
    },
    async moveHeadset(address, to) {
      const h = s.headsets.find((h) => h.address === address);
      if (!h) return;
      h.moving = true; push();
      await wait(1100);
      Object.assign(h, { on: to, moving: false }); push();
    },
    async copyAgain(id) {
      const c = s.clips.find((c) => c.id === id);
      if (!c) return;
      s.clips = [{ ...c, at: Date.now() }, ...s.clips.filter((x) => x !== c)];
      await navigator.clipboard?.writeText(c.text).catch(() => {});
      push();
    },
    async clearClips() { s.clips = []; push(); },
    async clipImage() { return picture("fondo-5"); },
    async openUrl() { await wait(200); },
    async addresses() { return ["192.168.1.24:47821"]; },
    async setAutoUpdate(on) { s.me.update!.auto = on; push(); },
    async lookForUpdate() {
      const u = s.me.update!;
      u.stage = "busy"; push();
      await wait(900);
      u.stage = "latest"; push();
    },
    async updateNow() { await wait(200); },
    // Escenas de la ventana de compartir: #compartir, #compartir-uno, #compartir-enlace, #compartir-texto y #compartir-vacio.
    onShared(cb) {
      const scene = location.hash.replace(/^#compartir-?/, "");
      const text = scene === "enlace" ? "https://doc.rust-lang.org/book/ch16-00-concurrency.html" : scene === "texto" ? "Calle Sagasta 14, 3.º B. El portero está hasta las ocho." : null;
      const files = text ? 0 : scene === "uno" ? 1 : 12;
      cb({ id: 1, title: files === 1 ? "Presupuesto reforma.pdf" : "Cádiz 01.jpg", files, size: text ? null : files === 1 ? 1.86e7 : 2.14e8, text });
    },
    async shareTo(device) {
      const text = /enlace|texto/.test(location.hash);
      if (!text) { start(device, "Cádiz 01.jpg", 12, 2.14e8); return seq; }
      await wait(250);
      return null;
    },
    async closeShare() { await wait(200); },
    async shareMenu() { return menu; },
    async setShareMenu(on) { await wait(300); menu = on; },
  };
}
