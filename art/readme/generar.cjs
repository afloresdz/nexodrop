// Imágenes del README. Antes: `npm run demo` en apps/desktop. Luego: node art/readme/generar.cjs <carpeta> [escena…]
// Deja PNG y, de la portada, los fotogramas. empaquetar.py los pasa a WebP en docs/img.
const { chromium } = require("playwright");
const fs = require("fs"), path = require("path"), url = require("url");
const raiz = path.join(__dirname, "../..");
const arte = path.join(raiz, "apps/desktop/src/art");
const demo = url.pathToFileURL(path.join(raiz, "apps/desktop/dist-demo/index.html")).href;
const ART = JSON.parse(fs.readFileSync(path.join(arte, "art.json"), "utf8"));

// El catálogo, en el orden en que lo enseña la app.
const lista = [...fs.readFileSync(path.join(raiz, "apps/desktop/src/lib/art.ts"), "utf8").matchAll(/\["([a-z0-9-]+)", "[^"]+"\]/g)].map((m) => m[1]);
const es = (re) => lista.filter((n) => re.test(n));
const corta = (l, n) => Array.from({ length: Math.ceil(l.length / n) }, (_, i) => l.slice(i * n, (i + 1) * n));

const ESCENAS = {
  portada: { w: 1200, h: 560, fps: 30, escala: 4 / 3 },
  app: { w: 1080, h: 690 }, vistas: { w: 590, h: 640 }, compartir: { w: 600, h: 384 },
  enviar: { w: 560, h: 420 }, copiar: { w: 560, h: 420 }, cascos: { w: 560, h: 420 }, emparejar: { w: 560, h: 420 },
  catalogo: { w: 1200, h: 1130, escala: 1.5 },
};

(async () => {
  const [salida, ...pedidas] = process.argv.slice(2);
  fs.mkdirSync(salida, { recursive: true });
  const b = await chromium.launch();
  const hacer = async (n, tema) => {
    const { w, h, fps, escala = 2 } = ESCENAS[n];
    const p = await b.newPage({ viewport: { width: w, height: h }, deviceScaleFactor: escala, colorScheme: tema === "claro" ? "light" : "dark" });
    // La demo avanza sola: aquí se para siempre en el mismo punto.
    await p.addInitScript(() => {
      let n = 7;
      Math.random = () => (n = (n * 16807) % 2147483647) / 2147483647;
      const real = window.setInterval;
      window.setInterval = (f, ms, ...r) => (ms === 150 ? setTimeout(() => { for (let i = 0; i < 80; i++) f(); }, 60) : real(f, ms, ...r));
    });
    await p.goto(demo + ({ vistas: "#readme-muchos", compartir: "#compartir-readme" }[n] ?? "#readme"));
    await p.waitForTimeout(900);
    const foto = (f) => p.screenshot({ path: path.join(salida, f), omitBackground: true });
    const borde = tema === "claro" ? "rgb(0 0 0 / .13)" : "rgb(255 255 255 / .2)";
    const marco = `body{margin:0;background:none}div{position:absolute;overflow:hidden;box-shadow:0 0 0 1px ${borde},0 24px 48px -18px rgb(0 0 0 / .42)}img{display:block;width:100%}i{position:absolute;top:18px;width:12px;height:12px;border-radius:50%}`;
    const botones = `<i style="left:20px;background:#ff5f57"></i><i style="left:40px;background:#febc2e"></i><i style="left:60px;background:#28c840"></i>`;
    // La app de Android, con los mismos equipos: android*.webp son pantallas suyas.
    const movil = (f) => fs.readFileSync(path.join(__dirname, `${f}-${tema}.webp`)).toString("base64");
    const telefono = `.movil{padding-top:8px;background:${tema === "claro" ? "#fff" : "#2d2c33"};border-radius:32px;outline:7px solid #0b0b0d;box-shadow:0 0 0 8px ${tema === "claro" ? "#55565e" : "#5a5b64"},0 30px 54px -14px rgb(0 0 0 / .6)}`;
    if (n === "app" || n === "vistas" || n === "compartir") {
      // La ventana, como se ve en un Mac.
      await p.addStyleTag({ content: ".demo{display:none!important}" });
      await p.evaluate(() => (document.documentElement.dataset.os = "macos"));
      await p.waitForTimeout(300);
    }
    if (n === "vistas") {
      await p.getByRole("radio", { name: "En cuadrícula" }).click();
      await p.mouse.move(300, 1);
      await p.waitForTimeout(1200);
      const pc = (await p.screenshot()).toString("base64");
      const q = await b.newPage({ viewport: { width: 1240, height: 690 }, deviceScaleFactor: 1.6 });
      await q.setContent(`<style>${marco}${telefono}.pc{left:14px;top:10px;width:590px;border-radius:14px}.movil{top:36px;width:262px}</style>
        <div class="pc"><img src="data:image/png;base64,${pc}">${botones}</div>${["fichas", "lista"].map((v, i) => `<div class="movil" style="left:${645 + i * 304}px"><img src="data:image/webp;base64,${movil(`android-${v}`)}"></div>`).join("")}`);
      await q.waitForTimeout(300);
      await q.screenshot({ path: path.join(salida, `vistas-${tema}.png`), omitBackground: true });
      await q.close();
    } else if (n === "compartir") {
      const pc = (await p.screenshot()).toString("base64");
      const q = await b.newPage({ viewport: { width: 660, height: 440 }, deviceScaleFactor: 2 });
      await q.setContent(`<style>${marco}.pc{left:30px;top:12px;width:600px;border-radius:14px}</style><div class="pc"><img src="data:image/png;base64,${pc}">${botones}</div>`);
      await q.waitForTimeout(300);
      await q.screenshot({ path: path.join(salida, `compartir-${tema}.png`), omitBackground: true });
      await q.close();
    } else if (n === "app") {
      const pc = (await p.screenshot()).toString("base64");
      const q = await b.newPage({ viewport: { width: 1200, height: 740 }, deviceScaleFactor: 1.6 });
      await q.setContent(`<style>${marco}
        ${telefono}.pc{left:14px;top:10px;width:1016px;border-radius:14px}.movil{right:16px;bottom:34px;width:262px}</style>
        <div class="pc"><img src="data:image/png;base64,${pc}">${botones}</div><div class="movil"><img src="data:image/webp;base64,${movil("android")}"></div>`);
      await q.waitForTimeout(300);
      await q.screenshot({ path: path.join(salida, `app-${tema}.png`), omitBackground: true });
      await q.close();
    } else {
      if (n === "emparejar") {
        await p.click(".btn.main"); await p.waitForTimeout(3200);
        await p.click(".found button"); await p.waitForTimeout(1500);
      }
      const marca = fs.readFileSync(path.join(raiz, "apps/desktop/src/art/logo.svg"), "utf8");
      const cascos = es(/^(airpods|sony|bose|beats|sennheiser|marshall|jbl|nothing-|headset|headphones|galaxy-buds|pixel-buds|earbuds)/);
      const moviles = lista.slice(lista.indexOf("iphone-17-pro"), lista.indexOf("ipad-pro")), tabletas = ["ipad-pro", "galaxy-tab", "surface-pro", "tablet"];
      const mesa = lista.slice(lista.indexOf("torre-pecera"), lista.indexOf("iphone-17-pro")), portatiles = lista.slice(0, lista.indexOf("torre-pecera"));
      const FILAS = [
        { alto: 150, hueco: 22, filas: corta(portatiles, 7) },
        { alto: 150, hueco: 20, filas: corta(mesa, 8) },
        { alto: 118, hueco: 18, filas: corta([...moviles, ...tabletas], 12) },
        { alto: 84, hueco: 20, filas: corta(cascos, 11) },
      ];
      const DIR = url.pathToFileURL(arte).href + "/";
      await p.addScriptTag({ content: `{const ART=${JSON.stringify(ART)},DIR=${JSON.stringify(DIR)},MARCA=${JSON.stringify(marca)},FILAS=${JSON.stringify(FILAS)},ICONO=document.querySelector("ul li .icon svg");${fs.readFileSync(path.join(__dirname, "escenas.js"), "utf8")}\nwindow.escena=escenas[${JSON.stringify(n)}]()||null;}` });
      await p.evaluate(() => Promise.all([...document.images].map((i) => i.decode().catch(() => {}))));
      await p.waitForTimeout(300);
      if (!fps) await foto(`${n}-${tema}.png`);
      else {
        const dur = await p.evaluate(() => window.escena.dur), dir = path.join(salida, `${n}-${tema}`);
        fs.rmSync(dir, { recursive: true, force: true }); fs.mkdirSync(dir);
        const solo = process.env.T && process.env.T.split(",").map(Number);
        for (const [i, t] of (solo || Array.from({ length: dur * fps }, (_, i) => i / fps)).entries()) {
          await p.evaluate((t) => window.escena.pinta(t), t);
          await p.screenshot({ path: path.join(dir, String(i).padStart(4, "0") + ".png"), omitBackground: true });
        }
      }
    }
    await p.close();
    console.log(n, tema);
  };
  await Promise.all((pedidas.length ? pedidas : Object.keys(ESCENAS)).flatMap((n) => ["claro", "oscuro"].map((t) => hacer(n, t))));
  await b.close();
})();
