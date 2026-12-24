"""Pasa los renders a WebP y mide dónde cae cada cosa. Uso: python export.py <renders> <app/src/art>

De cada modelo deja en art.json: `ratio` de la imagen, `body` (el aparato sin su sombra) y `screen`, en % de
la imagen; `clip`, el contorno de la pantalla en % de su caja; y `w`, el ancho natural del aparato en la app."""
import json, sys
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
import numpy as np
from PIL import Image

src, out = Path(sys.argv[1]), Path(sys.argv[2])
out.mkdir(parents=True, exist_ok=True)
info = {}
for log in sorted(src.glob("*.log"), key=lambda p: p.stat().st_mtime):
    for line in log.read_text(errors="ignore").splitlines():
        if line.startswith("INFO "):
            info.update(json.loads(line[5:]))
DENSITY = 2.2  # píxeles de imagen por píxel de la app


def pack(name):
    i = info[name]
    im = Image.open(src / f"{name}.png").convert("RGBA")
    a = np.asarray(im)
    # Cuenta también el plástico transparente, que es claro; la sombra es oscura y se queda fuera.
    solid = (a[..., 3] > 215) | ((a[..., 3] > 60) & (a[..., :3].min(2) > 120))
    ys, xs = np.where(solid.sum(1) > 2)[0], np.where(solid.sum(0) > 2)[0]
    w, h = im.size
    body = [round(100 * v, 2) for v in (xs[0] / w, ys[0] / h, (xs[-1] - xs[0] + 1) / w, (ys[-1] - ys[0] + 1) / h)]
    data = {"w": round(i["px"] * body[2] / 100), "ratio": round(w / h, 4), "body": body}
    if i.get("screen"):
        data |= {"screen": [round(v, 2) for v in i["screen"]], "clip": [round(v, 1) for v in i["clip"]]}
    width = min(w, round(i["px"] * DENSITY))
    im = im.resize((width, round(width * h / w)), Image.LANCZOS)
    im.save(out / f"{name}.webp", quality=84, alpha_quality=88, method=6)
    return name, data


with ThreadPoolExecutor(4) as pool:
    done = dict(pool.map(pack, sorted(n for n in info if (src / f"{n}.png").exists())))
lines = [f" {json.dumps(n)}: {json.dumps(d, separators=(',', ':'))}" for n, d in done.items()]
(out / "art.json").write_text("{\n" + ",\n".join(lines) + "\n}\n")
for p in sorted(src.glob("fondo-*.png")):
    Image.open(p).convert("RGB").resize((900, 570), Image.LANCZOS).save(out / f"{p.stem}.webp", quality=80, method=6)
sizes = [p.stat().st_size // 1024 for p in out.glob("*.webp")]
print(len(done), "modelos,", sum(sizes), "KB en total, el mayor", max(sizes), "KB")
