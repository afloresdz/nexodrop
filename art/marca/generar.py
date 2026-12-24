"""De los SVG de la marca a los recursos de Android y a los iconos de escritorio. Uso, desde la raíz: python art/marca/generar.py"""
import pathlib, re, xml.etree.ElementTree as E

HERE, RES = pathlib.Path(__file__).parent, pathlib.Path("apps/android/app/src/main/res")
NS = "{http://www.w3.org/2000/svg}"
# Caja de cada trazo con degradado. El SVG lo reparte por la caja; Android lo quiere en coordenadas.
BOX = {"mint": (0, 0, 62, 100), "violet": (0, 0, 62, 100), "fold": (14, 1, 86, 99), "shadow": (14, 1, 38, 85), "shade": (62, 15, 86, 99)}


def argb(c):
    c = c[1:]
    if len(c) == 4: c = "".join(x * 2 for x in c)
    return "#" + (c[6:] + c[:6] if len(c) == 8 else "FF" + c).upper()


def symbol(pad, extra=""):
    """La N en color, dentro de grupos de Android."""
    root = E.parse(HERE / "simbolo.svg").getroot()
    stops = {g.get("id"): [(s.get("offset"), argb(s.get("stop-color"))) for s in g] for g in root.iter(NS + "linearGradient")}

    def path(p):
        fill, head = p.get("fill"), f'{pad}<path android:pathData="{p.get("d")}"'
        if not fill.startswith("url"): return f'{head} android:fillColor="{argb(fill)}" />'
        name = fill[5:-1]; x, y, r, b = BOX[name]; w, h = r - x, b - y
        t = 2 * w * h / (w * w + h * h)  # Perpendicular a la diagonal de la caja, como en el SVG.
        items = "".join(f'\n{pad}        <item android:offset="{float(o):.3f}" android:color="{c}" />' for o, c in stops[name])
        return (f'{head}>\n{pad}    <aapt:attr name="android:fillColor">\n{pad}      <gradient android:type="linear" android:startX="{x}" android:startY="{y}" '
                f'android:endX="{x + h * t:.2f}" android:endY="{y + w * t:.2f}">{items}\n{pad}      </gradient>\n{pad}    </aapt:attr>\n{pad}</path>')
    out = []
    for n in root:
        if n.tag == NS + "path": out.append(path(n))
        if n.tag == NS + "g": out += [f'{pad}<group android:rotation="180" android:pivotX="50" android:pivotY="50">', *(path(p) for p in n), f"{pad}</group>"]
    return "\n".join(out)


def mono(pad, color="#FFFFFFFF"):
    d = E.parse(HERE / "mono-claro.svg").getroot().find(NS + "path").get("d")
    p = f'{pad}<path android:fillColor="{color}" android:pathData="{d}" />'
    return f'{p}\n{pad}<group android:rotation="180" android:pivotX="50" android:pivotY="50">\n{p}\n{pad}</group>'


def vector(name, w, h, vw, vh, scale, dx, dy, body, after=""):
    (RES / name).write_text(f'''<!-- Generado por art/marca/generar.py -->
<vector xmlns:android="http://schemas.android.com/apk/res/android" xmlns:aapt="http://schemas.android.com/aapt"
    android:width="{w}dp" android:height="{h}dp" android:viewportWidth="{vw}" android:viewportHeight="{vh}">
    <group android:scaleX="{scale}" android:scaleY="{scale}" android:translateX="{dx}" android:translateY="{dy}">
{body}
    </group>{after}
</vector>
''')


P = " " * 8
# Se ven 72 de los 108 puntos: la N ocupa dos tercios de lo visible, la misma proporción que en el icono.
vector("drawable/icono_frente.xml", 108, 108, 108, 108, .48, 30, 30, symbol(P))
vector("drawable/icono_mono.xml", 108, 108, 108, 108, .48, 30, 30, mono(P))
vector("drawable/ic_nexo.xml", 24, 24, 24, 24, .18, 3, 3, mono(P))
words = [g for g in E.parse(HERE / "logo-claro.svg").getroot().iter(NS + "g") if g.get("fill-rule")][0]
text = " ".join(words.find(NS + "path").get("d").split())
vector("drawable/logo.xml", 127.2, 24, 530, 100, 1, 0, 0, symbol(P),
       f'\n    <group android:translateX="128" android:translateY="17">\n        <path android:fillType="evenOdd" android:fillColor="@color/marca_texto" android:pathData="{text}" />\n    </group>')

# Escritorio. El Mac espera margen alrededor de la placa; Windows, la placa a sangre. Las esquinas, las de la marca (17 de 72).
icon = (HERE / "icono.svg").read_text()
inner = icon[icon.index("<g "):icon.rindex("</svg>")]
for name, size, side in (("mac", 186.4, 150), ("windows", 150, 150)):
    m = (size - side) / 2
    (HERE / f"icono-{name}.svg").write_text(f'<svg xmlns="http://www.w3.org/2000/svg" width="1024" height="1024" viewBox="0 0 {size} {size}">'
        f'<g transform="translate({m:.1f} {m:.1f})"><rect width="{side}" height="{side}" rx="35" fill="#03052B"/>{inner}</g></svg>\n')

# La N en una sola tinta: la barra de menús del Mac la tiñe y en Windows la tiñe la app.
mark = (HERE / "mono-claro.svg").read_text()
shape = mark[mark.index("<path"):mark.rindex("</svg>")]
for name, size, side in (("tray", 132, 100), ("tray-windows", 112, 100)):
    m = (size - side) / 2
    (HERE / f"{name}.svg").write_text(f'<svg xmlns="http://www.w3.org/2000/svg" width="1024" height="1024" viewBox="0 0 {size} {size}">'
        f'<g transform="translate({m:.0f} {m:.0f})">{shape}</g></svg>\n')

# El logo dentro de la interfaz de escritorio toma el color del texto.
logo = (HERE / "logo-claro.svg").read_text().replace('"#16171C"', '"currentColor"')
pathlib.Path("apps/desktop/src/art/logo.svg").write_text(logo.replace(' width="530" height="100"', "") + "\n")
