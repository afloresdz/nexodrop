// Se ejecuta dentro de la demo de la app: usa sus colores, sus tarjetas y sus dibujos, así que las imágenes no se quedan viejas.
// ART (art.json), DIR (carpeta de los dibujos) y MARCA (logo) los pone generar.cjs.
const h = (html) => { const t = document.createElement("template"); t.innerHTML = html.trim(); return t.content.firstElementChild; };
const COLOR = ["#2f62ff", "#ff5a1f", "#0fa678", "#ee2f7b", "#6b7382", "#eda200"];
const ratio = (n) => { const a = ART[n]; return (a.body[2] / a.body[3]) * a.ratio; };

/** Un aparato con su fondo de pantalla. El hueco `.sc` queda libre para dibujar encima. */
function shot(name, wall, height, { glow = true } = {}) {
  const a = ART[name], [x, y, w, hh] = a.body;
  const clip = a.clip?.map((v, i) => (i % 2 ? "" : i ? "," : "") + v + "%").join(" ");
  const screen = a.screen ? `<span class="sc" style="left:${a.screen[0]}%;top:${a.screen[1]}%;width:${a.screen[2]}%;height:${a.screen[3]}%;clip-path:polygon(${clip});background-image:url(${DIR}fondo-${wall}.webp)"></span>` : "";
  return h(`<span class="ap" data-n="${name}" style="height:${height}px;width:${height * ratio(name)}px;--c:${a.screen ? COLOR[wall] : "transparent"}">
    ${glow && a.screen ? '<span class="gl"></span>' : ""}
    <span class="sh" style="left:${(-x / w) * 100}%;top:${(-y / hh) * 100}%;width:${1e4 / w}%;height:${1e4 / hh}%">${screen}<img src="${DIR}${name}.webp"></span></span>`);
}

const CSS = `
  body > *:not(.lienzo) { visibility: hidden !important; }
  html, body { background: none !important; }
  .lienzo { position: fixed; inset: 0; overflow: hidden; border-radius: 28px; color: var(--ink);
    background: radial-gradient(62% 58% at 50% 34%, var(--lit), transparent), linear-gradient(var(--bg) 26%, var(--floor) 62%, var(--bg) 92%); }
  .ap { position: relative; display: block; flex: none; isolation: isolate; }
  .ap .sh { position: absolute; } .ap img { position: absolute; inset: 0; width: 100%; height: 100%; }
  .sc { position: absolute; overflow: hidden; container-type: size; background: #0a0a0c center / cover; color: #fff; }
  .gl { position: absolute; z-index: -1; left: -22%; right: -22%; bottom: -13%; height: 34%; opacity: var(--glow); background: radial-gradient(50% 50% at 50% 50%, var(--c), transparent); }
  .tit { font-family: "Inter Display", Inter, system-ui; font-weight: 700; letter-spacing: -.032em; }
  .suelto { position: absolute; }
`;
function lienzo(extra = "") {
  document.querySelectorAll("dialog[open]").forEach((d) => d.close());
  document.head.append(h(`<style>${CSS}${extra}</style>`));
  const el = h('<div class="lienzo"></div>');
  document.body.append(el);
  return el;
}
/** Copia de una pieza de la app, con los estilos de verdad. */
const copia = (sel, i = 0) => document.querySelectorAll(sel)[i].cloneNode(true);

const suave = (x) => { x = Math.min(1, Math.max(0, x)); return x < .5 ? 4 * x ** 3 : 1 - (-2 * x + 2) ** 3 / 2; };
const sale = (x) => { x = Math.min(1, Math.max(0, x)); return 1 - (1 - x) ** 3; };
const tramo = (t, a, b) => (t - a) / (b - a);

const escenas = {
  /** Portada: un vídeo pasa del portátil a la torre y una dirección copiada, de la torre al móvil. */
  portada() {
    const el = lienzo(`
      .cab { position: absolute; inset: 52px 0 auto; display: grid; justify-items: center; gap: 24px; }
      .cab .marca { height: 40px; } .cab .marca svg { height: 100%; width: auto; display: block; }
      .cab .tit { font-size: 68px; line-height: 1; }
      .mesa { position: absolute; left: 0; right: 0; bottom: 72px; display: flex; align-items: flex-end; justify-content: center; gap: 44px; }
      .velo { position: absolute; inset: 0; display: grid; place-items: center; background: rgb(0 0 0 / .26); backdrop-filter: blur(10px) saturate(1.7); }
      .aro { position: relative; display: grid; place-items: center; width: min(58cqmin, 128px); aspect-ratio: 1; }
      .aro svg { width: 100%; rotate: -90deg; } .aro circle { fill: none; stroke: rgb(255 255 255 / .25); stroke-width: 7; } .aro .on { stroke: #fff; stroke-linecap: round; }
      .aro b { position: absolute; font-size: 38px; font-weight: 640; letter-spacing: -.03em; font-variant-numeric: tabular-nums; }
      .disco { display: grid; place-items: center; width: min(52cqmin, 84px); aspect-ratio: 1; border-radius: 50%; background: #fff; color: var(--c); }
      .disco svg { width: 42%; }
      .viaja { position: absolute; left: 0; top: 0; display: flex; align-items: center; gap: 12px; padding: 12px 20px 12px 14px; border-radius: 20px; background: var(--card); box-shadow: var(--float); white-space: nowrap; transform-origin: 50% 50%; }
      .viaja .ico { height: 50px; } .viaja strong { display: block; font-size: 18px; font-weight: 620; letter-spacing: -.012em; } .viaja small { font-size: 15px; color: var(--soft); }
      .viaja .hoja { display: grid; place-items: center; width: 42px; height: 42px; border-radius: 13px; background: ${COLOR[1]}; color: #fff; } .hoja svg { width: 22px; }
    `);
    const mesa = h('<div class="mesa"></div>');
    const mac = shot("macbook-pro", 0, 190), torre = shot("torre-pecera", 1, 226), movil = shot("pixel", 2, 188), cascos = shot("sony-xm", 0, 148);
    mesa.append(mac, torre, movil, cascos);
    const check = '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="3" stroke-linecap="round" stroke-linejoin="round"><path pathLength="1" d="M4.5 12.8 9.6 18 19.5 6.6"/></svg>';
    const velo = (d) => { const v = h(`<span class="velo"><span class="aro"><svg viewBox="0 0 100 100"><circle cx="50" cy="50" r="44"/><circle class="on" pathLength="100" cx="50" cy="50" r="44"/></svg><b></b></span><span class="disco" style="position:absolute">${check}</span></span>`); d.querySelector(".sc").append(v); return v; };
    const vt = velo(torre), vm = velo(movil);
    vm.querySelector(".aro").style.display = "none";
    el.append(h(`<div class="cab"><span class="marca">${MARCA}</span><span class="tit">Tus archivos, de un equipo a otro.</span></div>`), mesa);
    const video = h('<div class="viaja"><span class="ico"></span><span><strong>Montaje final.mov</strong><small>3,8 GB</small></span></div>');
    video.querySelector(".ico").append(ICONO.cloneNode(true));
    const nota = h('<div class="viaja"><span class="hoja"><svg viewBox="0 0 256 256" fill="currentColor"><path d="M216 32H88a8 8 0 0 0-8 8v40H40a8 8 0 0 0-8 8v128a8 8 0 0 0 8 8h128a8 8 0 0 0 8-8v-40h40a8 8 0 0 0 8-8V40a8 8 0 0 0-8-8Zm-56 176H48V96h112Zm48-48h-32V88a8 8 0 0 0-8-8H96V48h112Z"/></svg></span><span><strong>Calle Sagasta 14, 3.º B</strong><small>Copiado en Torre</small></span></div>');
    el.append(video, nota);
    const centro = (d, k = .5) => { const s = d.querySelector(".sc").getBoundingClientRect(); return [s.left + s.width / 2, s.top + s.height * k]; };
    const A = centro(mac), B = centro(torre), C = centro(movil);
    const vuelo = (e, t, [a, b, c, d], P, Q, alto) => {
      // a: aparece, b: despega, c: llega, d: ya no está.
      const sube = sale(tramo(t, a, b)), v = suave(tramo(t, b, c)), fin = sale(tramo(t, c - .12, d));
      const x = P[0] + (Q[0] - P[0]) * v, y = P[1] - 34 * sube + (Q[1] - P[1] + 34) * v - alto * 4 * v * (1 - v);
      const k = (.55 + .45 * sube) * (1 - .32 * v) * (1 - .55 * fin);
      e.style.opacity = t < a || t > d ? 0 : Math.min(1, sube * 1.6) * (1 - fin);
      e.style.transform = `translate(${x}px, ${y}px) translate(-50%, -50%) scale(${k})`;
    };
    const DUR = 8;
    const pinta = (t) => {
      vuelo(video, t, [.35, 1.05, 1.95, 2.15], A, B, 58);
      const pct = Math.round(100 * Math.min(1, Math.max(0, tramo(t, 2.1, 3.75)) ** 1.12));
      const on = sale(tramo(t, 1.95, 2.2)) * (1 - sale(tramo(t, 4.75, 5.1)));
      vt.style.opacity = on;
      const hecho = sale(tramo(t, 3.8, 4.15));
      vt.querySelector(".aro").style.opacity = 1 - sale(tramo(t, 3.75, 3.9));
      vt.querySelector(".on").setAttribute("stroke-dasharray", `${Math.max(.01, pct)} 100`);
      vt.querySelector("b").textContent = pct;
      const marca = (v, k) => { const d = v.querySelector(".disco"); d.style.opacity = Math.min(1, k * 2); d.style.transform = `scale(${.4 + .6 * k})`; const p = d.querySelector("path"); p.style.strokeDasharray = 1; p.style.strokeDashoffset = 1 - k; };
      marca(vt, hecho);
      vuelo(nota, t, [4.55, 5.15, 6.0, 6.2], [B[0], B[1]], C, 46);
      const m = sale(tramo(t, 6.0, 6.25)) * (1 - sale(tramo(t, 7.4, 7.75)));
      vm.style.opacity = m; marca(vm, sale(tramo(t, 6.05, 6.4)));
      const base = parseFloat(getComputedStyle(document.documentElement).getPropertyValue("--glow"));
      torre.querySelector(".gl").style.opacity = base + (1 - base) * .7 * on;
      movil.querySelector(".gl").style.opacity = base + (1 - base) * .7 * m;
    };
    pinta(0);
    return { pinta, dur: DUR };
  },

  /** Enviar: la tarjeta de un envío delante de la torre que lo recibe. */
  enviar() {
    const el = lienzo(".card { zoom: 1.24; width: 336px !important; height: 168px !important; box-shadow: var(--float) !important; } .stop { display: none !important; } .aro2 { position: absolute; inset: 0; display: grid; place-items: center; background: rgb(0 0 0 / .2); backdrop-filter: blur(10px) saturate(1.7); }");
    const t = shot("torre-pecera", 1, 292); t.classList.add("suelto"); t.style.cssText += "left:62px;top:30px";
    const ring = document.querySelector("[data-device=b2pc] .ring").cloneNode(true); ring.style.width = "82px";
    const v = h('<span class="aro2"></span>'); v.append(ring); t.querySelector(".sc").append(v);
    const c = copia("ul li .card", 0); const w = h('<div class="suelto" style="left:30px;bottom:24px"></div>'); w.style.setProperty("--c", COLOR[1]); w.append(c);
    el.append(t, w);
  },

  /** Copiar y pegar: tres tarjetas del portapapeles. */
  copiar() {
    const el = lienzo(".card { width: 262px !important; height: 168px !important; box-shadow: var(--float) !important; }");
    const p = [["left:270px;top:66px", 2], ["left:28px;top:34px", 1], ["left:146px;top:218px", 3]];
    for (const [at, i] of p) { const li = document.querySelectorAll("ul li")[i]; const w = h(`<div class="suelto" style="${at}"></div>`); w.style.setProperty("--c", li.style.getPropertyValue("--c")); w.append(li.firstElementChild.cloneNode(true)); el.append(w); }
  },

  /** Cascos: grandes, y debajo a quién se le pueden pasar. */
  cascos() {
    const el = lienzo(`.fila { position: absolute; left: 40px; right: 40px; bottom: 34px; display: grid; grid-template-columns: 1fr 1fr 1fr; gap: 12px; }
      .q { display: grid; justify-items: center; align-content: end; gap: 10px; height: 122px; padding: 12px 8px 12px; border-radius: 20px; background: var(--card); box-shadow: var(--lift); font-size: 16px; font-weight: 600; } .q.on { background: var(--accent); color: #fff; }`);
    const c = shot("sony-xm-plata", 0, 214); c.classList.add("suelto"); c.style.cssText += `left:${280 - 107 * ratio("sony-xm-plata")}px;top:28px`;
    const f = h('<div class="fila"></div>');
    for (const [n, w, t, on] of [["macbook-pro", 0, "MacBook Pro"], ["torre-pecera", 1, "Torre", 1], ["pixel", 2, "Pixel 10"]]) { const q = h(`<div class="q ${on ? "on" : ""}"></div>`); q.append(shot(n, w, 58, { glow: false }), h(`<span>${t}</span>`)); f.append(q); }
    el.append(c, f);
  },

  /** Emparejar: la pregunta de verdad, con su código. */
  emparejar() {
    const d = document.querySelector("dialog[open]").cloneNode(true);
    const el = lienzo("dialog.dentro { display: grid !important; position: absolute; inset: auto; left: 50%; top: 50%; translate: -50% -50%; margin: 0; width: 440px; zoom: .69; animation: none !important; }");
    d.classList.add("dentro"); el.append(d);
  },

  /** Los 83 dibujos, de mayor a menor. */
  catalogo() {
    const el = lienzo(".f { display: flex; justify-content: space-between; align-items: flex-end; } .todo { position: absolute; inset: 50px 48px 54px; display: flex; flex-direction: column; justify-content: space-between; }");
    const todo = h('<div class="todo"></div>'); let n = 0;
    const ancho = innerWidth - 96;
    for (const { alto, hueco, filas } of FILAS) for (const fila of filas) {
      // Cada fila llena el ancho: el alto sale de lo que ocupan sus dibujos.
      const suma = fila.reduce((s, k) => s + ratio(k), 0);
      const a = Math.min(alto, (ancho - hueco * (fila.length - 1)) / suma);
      const f = h('<div class="f"></div>'); for (const k of fila) f.append(shot(k, n++ % 6, a, { glow: false })); todo.append(f);
    }
    el.append(todo);
  },
};
