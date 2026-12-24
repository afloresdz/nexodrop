"""Renderiza el catálogo de equipos con Cycles. La pantalla queda transparente para que la app
dibuje su contenido detrás. Uso: python render.py <salida> [muestras] [nombre…]

RES=0.4 en el entorno hace borradores pequeños."""
import importlib, json, sys, time
import studio

studio.OUT, studio.SAMPLES = sys.argv[1], int(sys.argv[2]) if len(sys.argv) > 2 else 64
CATALOGUE = {}
for part in ("laptops", "desktops", "towers", "phones", "headphones"):
    m = importlib.import_module(part)
    CATALOGUE.update({n: m.build for n in m.NAMES})
for n in sys.argv[3:] or CATALOGUE:
    t = time.time()
    print("INFO", json.dumps({n: CATALOGUE[n](n)}), flush=True)
    print(f"{n}: {time.time() - t:.0f} s", flush=True)
