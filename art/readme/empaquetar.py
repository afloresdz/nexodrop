"""De los PNG de generar.cjs a los WebP de docs/img: python empaquetar.py <carpeta> <destino>"""
import sys
from concurrent.futures import ProcessPoolExecutor
from pathlib import Path

from PIL import Image


def quieta(png: Path, destino: Path):
    Image.open(png).convert("RGBA").save(destino / f"{png.stem}.webp", quality=88, method=6, alpha_quality=90)


def animada(carpeta: Path, destino: Path, fps=30):
    fotos = [Image.open(f).convert("RGBA") for f in sorted(carpeta.glob("*.png"))]
    # Los fotogramas repetidos se juntan en uno que dura más: ahí no se mueve nada.
    tiras: list[list] = []
    for f in fotos:
        if tiras and tiras[-1][0].tobytes() == f.tobytes():
            tiras[-1][1] += round(1000 / fps)
        else:
            tiras.append([f, round(1000 / fps)])
    fotos[0].save(destino / f"{carpeta.name}-quieta.webp", quality=88, method=6, alpha_quality=90)
    # Con menos calidad, o sin un fotograma entero de vez en cuando, lo que se mueve deja rastro en el fondo liso.
    tiras[0][0].save(
        destino / f"{carpeta.name}.webp", save_all=True, append_images=[f for f, _ in tiras[1:]],
        duration=[d for _, d in tiras], loop=0, quality=95, method=4, alpha_quality=90, kmin=20, kmax=36,
    )


if __name__ == "__main__":
    origen, destino = map(Path, sys.argv[1:3])
    destino.mkdir(parents=True, exist_ok=True)
    with ProcessPoolExecutor(3) as ex:
        hechas = [ex.submit(animada if f.is_dir() else quieta, f, destino) for f in origen.iterdir() if f.is_dir() or f.suffix == ".png"]
        for h in hechas:
            h.result()
    for f in sorted(destino.iterdir()):
        print(f"{f.stat().st_size / 1024:7.0f} KB  {f.name}")
