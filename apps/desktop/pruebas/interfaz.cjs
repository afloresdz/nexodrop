// Usa la interfaz como una persona, con ratón y con teclado, sobre la demostración con equipos simulados.
//   npm run demo && node pruebas/interfaz.cjs [chromium|webkit] [carpeta para las fotos]
// En el Mac la app se dibuja con WebKit: por eso conviene pasarla también con él.
const http = require("http"), fs = require("fs"), path = require("path");
const engine = process.argv[2] ?? "chromium", photos = process.argv[3];
const page = fs.readFileSync(path.join(__dirname, "../dist-demo/index.html"));

let bad = 0, url;
const ok = (what, yes, extra = "") => { if (!yes) bad++; console.log(yes ? "bien " : "MAL  ", what, extra); };
const mid = async (l) => { const r = await l.boundingBox(); return [r.x + r.width / 2, r.y + r.height / 2]; };
/** Espera a que acabe lo que se esté moviendo: en una máquina lenta tarda más. */
const settle = (p) => p.evaluate(() => Promise.all(document.getAnimations().filter((a) => a.effect.getTiming().iterations !== Infinity).map((a) => a.finished.catch(() => {}))));
/** Da tiempo a que ocurra lo que tiene que ocurrir, sin suponer cuánto tarda. Si no ocurre, es que no. */
async function soon(yes, ms = 12000) {
  for (const end = Date.now() + ms; Date.now() < end; await new Promise((r) => setTimeout(r, 60))) if (await yes()) return true;
  return false;
}
const left = (p) => p.locator(".stage").evaluate((e) => e.scrollLeft);
/** Espera a que la fila llegue a donde iba: la máquina puede ir a tirones. */
async function rest(p) {
  for (let was = NaN, same = 0; same < 4; await p.waitForTimeout(80)) { const now = await left(p); same = now === was ? same + 1 : 0; was = now; }
}

async function open(b, scene, width, height, view = "row", os = "") {
  const p = await b.newPage({ viewport: { width, height } });
  p.on("pageerror", (e) => ok(`sin errores (${scene} ${width} ${view})`, false, e.message));
  await p.addInitScript((v) => { if (!localStorage.getItem("vista")) localStorage.setItem("vista", v); }, view);
  await p.goto(`${url}/#${scene}`);
  await p.waitForSelector(".slot");
  if (os) await p.evaluate((os) => (document.documentElement.dataset.os = os), os);
  await p.waitForTimeout(1000);
  if (photos) await p.screenshot({ path: path.join(photos, `${[engine, scene || "pocos", width, view, os].filter(Boolean).join("-")}.png`) });
  return p;
}
const drag = (p, type, x, y) => p.evaluate(([type, x, y]) => {
  const what = new DataTransfer();
  what.items.add(new File(["hola"], "hola.txt"));
  (document.elementFromPoint(x, y) ?? document.body).dispatchEvent(new DragEvent(type, { bubbles: true, cancelable: true, clientX: x, clientY: y, dataTransfer: what }));
}, [type, x, y]);

async function moving(b, w, h) {
  const p = await open(b, "muchos", w, h);
  // Al irse, la flecha queda «inert» mientras se apaga.
  const next = p.locator('[aria-label="Más equipos"]:not([inert])'), back = p.locator('[aria-label="Equipos anteriores"]:not([inert])');
  ok(`${w}: al principio solo se puede ir a la derecha`, (await next.isVisible()) && !(await back.isVisible()));
  let steps = 0;
  while ((await next.isVisible()) && steps < 20) { await next.click(); await rest(p); await settle(p); steps++; }
  const last = await p.locator(".slot").last().boundingBox();
  ok(`${w}: con la flecha se llega al último`, last.x + last.width <= w + 1 && (await back.isVisible()), `en ${steps} pasos`);

  const before = await left(p);
  await p.mouse.move(w / 2, 230); await p.mouse.down(); await p.mouse.move(w / 2 + 150, 230, { steps: 10 }); await p.mouse.up(); await p.waitForTimeout(300);
  ok(`${w}: arrastrar mueve la fila y no abre nada`, before - (await left(p)) > 40 && !(await p.locator(".panel").count()), `${Math.round(before - (await left(p)))} px`);
  if (w > 700) {
    const from = await left(p);
    await p.mouse.wheel(0, -300); await p.waitForTimeout(300);
    ok(`${w}: la rueda mueve la fila`, (await left(p)) < from - 200);
  }
  await p.locator(".slot button").first().focus();
  for (let i = 0; i < 5; i++) await p.keyboard.press("ArrowRight");
  await p.waitForTimeout(800);
  const [name, seen] = await p.evaluate(() => { const r = document.activeElement.getBoundingClientRect(); return [document.activeElement.innerText.split("\n")[0], r.left >= 0 && r.right <= innerWidth]; });
  ok(`${w}: las flechas del teclado pasan de uno a otro, a la vista`, seen && name === "iPad del salón", name);
  await p.close();
}

async function files(b, view, w, h) {
  const p = await open(b, "muchos", w, h, view), to = p.locator('[data-device="h7"]'), box = await p.locator(".stage").boundingBox();
  const end = Math.min(box.y + box.height, h);
  // Se deja en el borde, y la escena se mueve hasta que aparece el equipo.
  await drag(p, "dragover", ...(view === "row" ? [w - 12, 240] : [w / 2, end - 10]));
  const seen = await soon(async () => { const [x, y] = await mid(to); return view === "row" ? x < w - 90 : y < end - 70; });
  // Quien arrastra tarda en reaccionar: aunque la escena siga, los últimos equipos no se pueden ir de la vista.
  await p.waitForTimeout(700);
  // Fuera del borde la escena se para, y ya se puede apuntar.
  await drag(p, "dragover", w / 2, view === "row" ? 240 : (Math.max(box.y, 0) + end) / 2); await p.waitForTimeout(300);
  await drag(p, "dragover", ...(await mid(to)));
  const hint = await soon(async () => (await to.innerText()).includes("Enviar aquí"));
  await drag(p, "drop", ...(await mid(to)));
  const sent = await soon(async () => (await p.locator("section[aria-label=Reciente]").innerText()).includes("hola.txt"));
  ok(`${view} ${w}: archivo soltado en un equipo que no se veía`, seen && hint && sent, seen && hint && sent ? "" : JSON.stringify({ seen, hint, sent }));
  await p.close();
}

/** La app de verdad, con un motor de mentira que avisa de lo que se arrastra como lo hace cada sistema: el Mac en puntos y Windows en píxeles. */
async function native(b, os, userAgent, scale) {
  const p = await b.newPage({ viewport: { width: 1080, height: 720 }, deviceScaleFactor: scale, userAgent });
  p.on("pageerror", (e) => ok(`${os}: sin errores`, false, e.message));
  await p.addInitScript((os) => {
    const prefs = { clipboard: true, autoAccept: true, headsets: true }, each = { customLook: false, battery: null, charging: false };
    const device = (id, name, platform, form, look) => ({ id, name, platform, form, look, ...each, trusted: true, family: true, online: true, via: null, prefs });
    const state = {
      me: { id: "yo", name: "Este", platform: os, form: "laptop", look: "", ...each, visibility: "trusted", clipboard: true, followAudio: true, downloads: "", port: 1, hasAudio: true, headsets: [], family: true, lanHidden: false, update: { auto: true, stage: "latest", version: null } },
      devices: [device("pc", "Torre", "windows", "desktop", "torre-pecera"), device("movil", "Pixel 10", "android", "phone", "pixel")], headsets: [], transfers: [], clips: [], prompts: [],
    };
    const calls = {}, heard = {};
    let n = 0;
    window.sent = [];
    window.tell = (event, payload) => heard[event]?.forEach((id) => calls[id]({ event, id, payload }));
    window.__TAURI_INTERNALS__ = {
      metadata: { currentWindow: { label: "main" }, currentWebview: { label: "main", windowLabel: "main" } },
      transformCallback: (f) => ((calls[++n] = f), n), unregisterCallback() {}, convertFileSrc: (f) => f,
      async invoke(name, a) {
        if (name === "plugin:event|listen") { (heard[a.event] ??= []).push(a.handler); return a.handler; }
        if (name === "snapshot") return structuredClone(state);
        if (name === "send") window.sent.push(a.device);
      },
    };
  }, os);
  await p.goto(url); await p.waitForSelector(".slot"); await p.waitForTimeout(900);
  for (const id of ["movil", "pc"]) {
    const unit = os === "macos" ? 1 : scale, [x, y] = await mid(p.locator(`[data-device="${id}"] .body`)), position = { x: Math.round(x * unit), y: Math.round(y * unit) };
    await p.evaluate((position) => { tell("tauri://drag-enter", { paths: ["/hola.txt"], position }); tell("tauri://drag-over", { position }); }, position);
    const hint = await soon(async () => (await p.locator(`[data-device="${id}"]`).innerText()).includes("Enviar aquí"), 3000);
    await p.evaluate((position) => tell("tauri://drag-drop", { paths: ["/hola.txt"], position }), position);
    ok(`${os} ×${scale}: el archivo cae donde está el ratón (${id})`, hint && (await soon(async () => (await p.evaluate(() => window.sent.at(-1))) === id, 3000)));
  }
  await p.close();
}

/** Con el archivo encima, el icono cabe en su círculo y el círculo en la pantalla del equipo. */
async function icons(b, view, w) {
  const p = await open(b, "muchos", w, 720, view);
  for (const id of ["b2pc", "c7and", "h1"]) {
    const to = p.locator(`[data-device="${id}"]`);
    await to.evaluate((e) => e.scrollIntoView({ block: "center", inline: "center", behavior: "instant" }));
    let r = null;
    // Cerca de un borde la escena se desliza y el equipo se va de debajo: se vuelve a apuntar.
    await soon(async () => {
      await drag(p, "dragover", ...(await mid(to))); await p.waitForTimeout(260);
      return (r = await to.evaluate((e) => { const [i, d, v] = [".disc i", ".disc", ".veil"].map((q) => e.querySelector(q)?.getBoundingClientRect()); return i && { round: Math.abs(d.width - d.height) < 1, icon: i.width / d.width, disc: d.width / Math.min(v.width, v.height) }; }));
    });
    ok(`${view} ${w} ${id}: la flecha cabe en su círculo`, r?.round && r.icon < .62 && r.icon > .3 && r.disc < .95, JSON.stringify(r));
  }
  await p.close();
}

async function headsets(b, view) {
  const p = await open(b, "", 1080, 720, view), body = p.locator(".headset .body").first(), mac = p.locator('[data-device="a1mac"]');
  const place = () => p.evaluate(() => [...document.querySelectorAll(".slot")].findIndex((e) => e.querySelector(".headset")));
  const was = await place(), [x, y] = await mid(body);
  await p.mouse.move(x, y); await p.mouse.down(); await p.mouse.move(x - 20, y, { steps: 3 }); await p.mouse.move(...(await mid(mac.locator(".body"))), { steps: 12 });
  const hint = await soon(async () => (await mac.innerText()).includes("Escuchar aquí"));
  await p.mouse.up();
  const moved = await soon(async () => was !== (await place()));
  ok(`${view}: los cascos pasan de un equipo a otro`, hint && moved, hint && moved ? "" : JSON.stringify({ hint, moved }));
  await p.close();
}
/** Los que no se comparten dejan de verse, y en los ajustes se vuelve atrás. */
async function unshared(b) {
  const p = await open(b, "", 1080, 720), them = p.locator(".headset .body");
  await them.first().click();
  await p.getByRole("switch", { name: /Compartir estos cascos/ }).click();
  const gone = await soon(async () => !(await them.count()) && !(await p.locator(".panel").count()));
  ok("los cascos que no se comparten dejan de verse", gone && (await soon(async () => (await p.locator("body").innerText()).includes("WH-1000XM5 ya no se comparten"))));
  await p.getByRole("button", { name: "Ajustes de este equipo" }).click();
  const back = p.getByRole("switch", { name: /WH-1000XM5/ });
  await back.click();
  ok("en los ajustes se vuelven a compartir", (await soon(async () => (await them.count()) === 1)) && (await back.getAttribute("aria-checked")) === "true");
  await p.close();
}
/** La ventana que sale al compartir desde otra app. */
async function sharing(b) {
  const small = { width: 600, height: 356 };
  const at = async (scene) => { const p = await b.newPage({ viewport: small }); p.on("pageerror", (e) => ok(`sin errores (${scene})`, false, e.message)); await p.goto(`${url}/#${scene}`); await p.waitForTimeout(700); if (photos) await p.screenshot({ path: path.join(photos, `${engine}-${scene}.png`) }); return p; };
  const says = (p, text) => soon(async () => (await p.locator("main").innerText()).includes(text));
  let p = await at("compartir");
  ok("compartir: dice qué y a quién", (await says(p, "12 archivos")) && (await p.locator("[data-device]").count()) === 3 && (await says(p, "Elige a quién")));
  await p.locator('[data-device="c7and"]').click();
  ok("compartir: el envío se ve y sigue solo", await says(p, "Puedes cerrar esto"));
  ok("compartir: avisa al terminar", await says(p, "Enviado"));
  await p.close();
  p = await at("compartir-enlace");
  await p.getByRole("radio", { name: "Copiar allí" }).click(); await p.locator('[data-device="b2pc"]').click();
  ok("compartir: un enlace se puede copiar en lugar de abrirlo", await says(p, "Copiado allí"));
  await p.close();
  p = await at("compartir-muchos");
  await p.locator("ul").hover(); await p.mouse.wheel(0, 3000); await p.waitForTimeout(400);
  const last = await p.locator("[data-device]").last().boundingBox(), first = p.locator("[data-device]").nth(9);
  ok("compartir: se llega hasta el último", last.x + last.width <= small.width, `${Math.round(last.x + last.width)} px`);
  await first.click(); ok("compartir: a uno desconectado no se envía, y lo dice", await says(p, "no está conectado"));
  await p.close();
  p = await at("compartir-vacio");
  ok("compartir: sin equipos, lleva a añadirlos", await p.getByRole("button", { name: "Abrir NexoDrop" }).isVisible());
  await p.close();
}
async function follow(b) {
  const p = await open(b, "muchos", 1080, 720), body = p.locator(".headset .body").first(), [x, y] = await mid(body);
  await p.mouse.move(x, y); await p.mouse.down(); await p.mouse.move(1040, y - 20, { steps: 12 }); await soon(async () => (await left(p)) > 200);
  // El ratón vuelve a moverse cuando ya ha llegado otro estado del motor: no pueden saltar.
  await p.mouse.move(700, y - 20, { steps: 8 }); await p.waitForTimeout(300);
  const [cx, cy] = await mid(body);
  ok("los cascos siguen al ratón aunque la escena se mueva", (await left(p)) > 100 && Math.hypot(cx - 700, cy - y + 20) < 60, `a ${Math.round(Math.hypot(cx - 700, cy - y + 20))} px`);
  await p.mouse.up(); await p.close();
}

async function looks(b) {
  const p = await open(b, "muchos", 1080, 720);
  for (const [name, view] of [["En cuadrícula", "grid"], ["En lista", "list"], ["En fila", "row"], ["En lista", "list"]]) {
    await p.getByRole("radio", { name }).click();
    ok(`cambia a ${view}`, await soon(async () => (await p.locator(`.stage.${view}`).count()) === 1));
  }
  // Sin esperar a que acabe cada viaje.
  for (const name of ["En fila", "En cuadrícula", "En fila", "En lista"]) { await p.getByRole("radio", { name }).click({ force: true }); await p.waitForTimeout(90); }
  ok("cambiar deprisa acaba en la última", (await soon(async () => (await p.locator(".stage.list").count()) === 1)));
  await p.reload(); await p.waitForTimeout(900);
  ok("la vista se recuerda", (await p.locator(".stage.list").count()) === 1);
  await p.getByRole("button", { name: "Enviar archivos a Pixel 10" }).click(); await p.waitForTimeout(700);
  ok("enviar desde la lista, sin abrir el panel", (await p.locator('[data-device="c7and"]').innerText()).includes("Enviando") && !(await p.locator(".panel").count()));
  await p.locator('[data-device="h1"]').click(); await p.waitForTimeout(900);
  ok("pulsar una línea abre ese equipo", (await p.locator(".panel h1").innerText()) === "iPad del salón");
  await p.keyboard.press("Escape"); await p.getByRole("radio", { name: "En fila" }).click(); await p.waitForTimeout(1000);
  await p.locator('[data-device="b2pc"]').click(); await p.waitForTimeout(1000);
  ok("con el panel abierto, el elegido sigue a la vista", (await p.locator(".panel").count()) === 1 && (await soon(async () => { const r = await p.locator('[data-device="b2pc"]').boundingBox(); return r.x >= 0 && r.x + r.width <= 1080 - 352; })));
  await p.close();
}

/** Nada se pisa: ni la cabecera, con los botones de ventana del Mac o sin ellos y con un aviso largo o sin él, ni los nombres. */
async function fits(b, w, h) {
  for (const [scene, os] of [["muchos", ""], ["muchos", "macos"], ["vpn", ""], ["vpn", "macos"]]) {
    const p = await open(b, scene, w, h, "row", os);
    for (const panel of [false, true]) {
      if (panel) { await p.locator('[data-device="b2pc"]').click(); await p.waitForTimeout(1300); await settle(p); }
      const r = await p.evaluate(() => {
        const box = (e) => e.getBoundingClientRect(), [who, right] = [".who", ".right"].map((q) => box(document.querySelector(q)));
        const note = document.querySelector(".hush") && box(document.querySelector(".hush"));
        const apart = (a) => a.right <= note.left || a.left >= note.right || a.bottom <= note.top || a.top >= note.bottom;
        const names = [...document.querySelectorAll(".figure .cap")].map(box);
        const end = innerWidth > 700 && document.querySelector(".panel") ? innerWidth - 352 : innerWidth;
        return { line: Math.abs(who.top + who.height / 2 - right.top - right.height / 2) < 3, looks: (document.querySelector(".looks")?.offsetWidth ?? 0) > 100 || end < 480, note: !note || (apart(who) && apart(right) && note.left >= 0 && note.right <= end), gap: right.left - who.right, end: end - right.right, names: Math.min(...names.slice(1).map((n, i) => n.left - names[i].right)) };
      });
      ok(`${scene} ${w}${os && " Mac"}${panel ? " con panel" : ""}: nada se pisa`, r.line && r.looks && r.note && r.gap >= 6 && r.end >= 0 && r.end < 20 && r.names >= 6, JSON.stringify(r));
    }
    await p.close();
  }
}

const server = http.createServer((_, r) => { r.writeHead(200, { "content-type": "text/html" }); r.end(page); }).listen(0, "127.0.0.1", async () => {
  url = `http://127.0.0.1:${server.address().port}`;
  if (photos) fs.mkdirSync(photos, { recursive: true });
  const b = await require("playwright")[engine].launch();
  const all = [
    () => moving(b, 380, 640), () => moving(b, 1080, 720), () => looks(b), () => follow(b), () => unshared(b), () => sharing(b),
    () => native(b, "macos", "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/605.1.15 (KHTML, like Gecko)", 2),
    () => native(b, "windows", "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/140.0.0.0 Safari/537.36 Edg/140.0.0.0", 1.5),
    ...["row", "grid", "list"].flatMap((v) => [() => icons(b, v, 1080), () => icons(b, v, 380), () => files(b, v, 1080, 720), () => files(b, v, 380, 640), () => headsets(b, v)]),
    ...[[380, 640], [701, 560], [860, 600], [1280, 800], [1920, 1080], [2560, 1300]].map(([w, h]) => () => fits(b, w, h)),
  ];
  // Unas cuantas a la vez: con todas, las animaciones van a saltos.
  await Promise.all(Array.from({ length: 4 }, async () => { while (all.length) await all.shift()(); }));
  await b.close(); server.close();
  console.log(bad ? `${bad} MAL` : "TODO BIEN");
  process.exitCode = bad ? 1 : 0;
});
