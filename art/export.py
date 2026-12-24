"""Pasa los renders a WebP y mide dónde cae cada cosa. Uso: python export.py <renders> <registro> <app/src/art>"""
import json, sys
from pathlib import Path
import numpy as np
from PIL import Image

src, log, out = Path(sys.argv[1]), Path(sys.argv[2]), Path(sys.argv[3])
out.mkdir(parents=True, exist_ok=True)
info = {}
for line in log.read_text().splitlines():
    if line.startswith("INFO "):
        info.update(json.loads(line[5:]))
WIDTH = {"phone-ios": 460, "phone-android": 460, "tablet": 640, "laptop": 1000, "desktop": 1040, "headphones": 600}
for name, i in info.items():
    im = Image.open(src / f"{name}.png").convert("RGBA")
    solid = np.asarray(im)[..., 3] > 215
    ys, xs = np.where(solid.sum(1) > 2)[0], np.where(solid.sum(0) > 2)[0]
    w, h = im.size
    i["body"] = [round(100 * v, 2) for v in (xs[0] / w, ys[0] / h, (xs[-1] - xs[0] + 1) / w, (ys[-1] - ys[0] + 1) / h)]
    i["ratio"] = round(w / h, 4)
    i.pop("ground", None)
    im = im.resize((WIDTH[name], round(WIDTH[name] / i["ratio"])), Image.LANCZOS)
    im.save(out / f"{name}.webp", quality=86, alpha_quality=90, method=6)
(out / "art.json").write_text(json.dumps(info, indent=1) + "\n")
for p in sorted(src.glob("fondo-*.png")):
    Image.open(p).convert("RGB").resize((900, 570), Image.LANCZOS).save(out / f"{p.stem}.webp", quality=80, method=6)
print({p.name: p.stat().st_size // 1024 for p in sorted(out.iterdir())})
