"""Portátiles. Cada uno se describe con sus rasgos: proporciones, marcos, teclado, touchpad y acentos."""
from studio import *

# Anchos de tecla por fila, en unidades; suman 15.
ROWS = [
    [15/14] * 14,
    [1] * 13 + [2],
    [1.5] + [1] * 12 + [1.5],
    [1.8] + [1] * 11 + [2.2],
    [2.3] + [1] * 10 + [2.7],
    [1.05, 1.05, 1.05, 1.25, 5.1, 1.25, 1.05, 1.05, 1.05, 1.1],
]


LEGENDS = [
    "esc F1 F2 F3 F4 F5 F6 F7 F8 F9 F10 F11 F12 ⏻".split(),
    "` 1 2 3 4 5 6 7 8 9 0 - = ⌫".split(),
    "tab Q W E R T Y U I O P [ ] \\".split(),
    "caps A S D F G H J K L ; ' enter".split(),
    "shift Z X C V B N M , . / shift".split(),
    ["ctrl", "fn", "win", "alt", "", "alt", "ctrl", "‹", "", "›"],
]
MAC_LEGENDS = LEGENDS[:5] + [["fn", "⌃", "⌥", "⌘", "", "⌘", "⌥", "‹", "", "›"]]
PAD_LEGENDS = [["", "", "", ""], ["num", "/", "*", "-"], ["7", "8", "9", "+"], ["4", "5", "6", ""], ["1", "2", "3", "↵"], ["0", "0", ".", ""]]


def rows_of(numpad):
    return [row + ([-.35, 1, 1, 1, 1] if numpad else []) for row in ROWS]


def legends(w, unit_z, numpad, mac, dense=46):
    """Las letras del teclado en una imagen, tecla a tecla."""
    from PIL import ImageDraw
    u = w / (15 + (4.35 if numpad else 0))
    im = Image.new("L", (round(w*dense), round(unit_z*5.6*dense)), 0)
    dr, big, small = ImageDraw.Draw(im), font(round(u*dense*.44)), font(round(u*dense*.24))
    z = 0
    for j, row in enumerate(rows_of(numpad)):
        kh, a, names = unit_z * (.6 if j == 0 else 1), 0, (MAC_LEGENDS if mac else LEGENDS)[j] + (PAD_LEGENDS[j] if numpad else [])
        keys = []
        for k in row:
            if k > 0: keys.append((a, k*u))
            a += abs(k)*u
        for (x, kw), t in zip(keys, names):
            cx, cy = (x + kw/2)*dense, (z + kh/2)*dense
            if j == 5 and t in ("‹", "›"): cy += kh*dense*.24
            wide = len(t) > 1
            if wide and kw > u*1.3: cx = (x + (u*.62 if x < w/3 else kw - u*.62))*dense
            dr.text((cx, cy), t, 255, small if wide or j == 0 else big, anchor="mm")
        if j == 5:
            x, kw = keys[8]
            for t, f in (("ˆ", .27), ("ˇ", .77)): dr.text(((x + kw/2)*dense, (z + kh*f)*dense), t, 255, big, anchor="mm")
        z += kh
    return im


def keyboard(base, top, w, z, unit_z, cap, gap=.2, r=.2, tint=None, numpad=False, well=None, x=0., ink=None, power=0., mac=False):
    """`z` es el borde trasero. Las filas miden `unit_z`; la de funciones, algo más de la mitad."""
    u = w / (15 + (4.35 if numpad else 0))
    depth, back = unit_z * 5.6, z
    if well:
        # El hueco del bloque numérico es carcasa, no teclado.
        for a, b in ([(0, 15), (15.35, 19.35)] if numpad else [(0, 15)]):
            slab((b - a)*u + .12, depth + .12, .06, .28, .02, well, (x - w/2 + (a + b)/2*u, top + .012, z - depth/2), parent=base)
    for j, row in enumerate(rows_of(numpad)):
        kh = unit_z * (.6 if j == 0 else 1)
        a, i = -w/2 + x, 0
        for k in row:
            if k < 0:
                a -= k * u
                continue
            m = (tint and tint(j, i, len(row))) or cap
            half = (kh - gap - .05) / 2
            # Flechas a media altura, como en casi todos.
            spots = [(kh - gap, 0)] if j < 5 or i not in (7, 8, 9) else ([(half, -kh/4), (half, kh/4)] if i == 8 else [(half, -kh/4)])
            for hh, dz in spots:
                slab(k*u - gap, hh, .1, min(r, hh/2.2), .045, m, (a + k*u/2, top - .035, z - kh/2 + dz), parent=base, seg=2)
            a, i = a + k*u, i + 1
        z -= kh
    if ink:
        decal(legends(w, unit_z, numpad, mac), w, depth, ink, (x, top - .092, back - depth/2), parent=base, power=power)
    return z


def grille(w, h, color, at, parent, pitch=.17):
    """Altavoz: agujeritos al tresbolillo."""
    from PIL import ImageDraw
    k = 60
    im = Image.new("L", (round(w*k), round(h*k)), 0)
    d, r = ImageDraw.Draw(im), pitch*k*.3
    for j in range(int(h/pitch/.87) + 1):
        for i in range(int(w/pitch) + 1):
            x, y = (i + (j % 2)/2 + .3)*pitch*k, (j + .4)*pitch*.87*k
            if x < im.width - r and y < im.height - r: d.ellipse((x - r, y - r, x + r, y + r), 255)
    decal(im, w, h, color, at, parent=parent)


def laptop(name, w=31.3, dp=21.8, t=.75, r=1., shell="#dfe0e3", lid=None, deck=None, bezel=(.55, .75, 1.), glass=None,
           keys="#212226", kw=27.4, unit=1.86, gap=.2, kr=.2, well="#060607", tint=None, numpad=False, kx=0.,
           pad=(13., 7.6), pad_mat=None, pad_x=0., notch=None, notch_w=6.4, speakers=None, edge=None, bar=None, stick=False, lip=True,
           feet=True, tilt=13.5, screen_r=.35, matte_shell=False, light=None, base_scale=1., extra=None,
           ink="#d9dbdf", power=0., mac=False, hinge="bar", pitch=16, dim=0.):
    if dim: expose(dim)
    paint = (lambda c: matte(c, .5)) if matte_shell else alu
    body = paint(shell) if isinstance(shell, str) else shell
    # El canto va pulido; la cara del teclado, mate.
    own, chamfer = deck is not None, min(.24, t*.36)
    if own: deck = paint(deck) if isinstance(deck, str) else deck
    else: deck = body if matte_shell or not isinstance(shell, str) else anodized(shell)
    glass_m = black() if glass is None else glass
    sw = w - bezel[0]*2
    # Base tumbada: la placa se gira para mirar hacia arriba.
    base = empty((0, 0, t/2 + .14), (-math.pi/2, 0, 0))
    slab(w, dp, t, r, chamfer, body, parent=base, seg=8)
    top = -t/2
    if deck is not body:
        rim = .5 if own else chamfer*2 - .06
        slab(w - rim, dp - rim, .06, max(r - rim/2, .1), .02, deck, (0, top + .01, 0), parent=base)
        top -= .02
    if edge:
        slab(w + .05, dp + .05, .12, r, .03, alu(edge, .22), (0, top + .16, 0), parent=base, seg=3)
    kz = dp/2 - 1.75
    # Las teclas negras de verdad se ven grises: la luz resbala por encima.
    cap = mat("tecla", rgb(keys), .45, 0., Specular_IOR_Level=.32)
    under = light or (matte(well, .6) if well else None)
    low = keyboard(base, top, kw, kz, unit, cap, gap, kr, tint, numpad, under, kx, ink, power, mac)
    pw, ph = pad
    pz = (low - .35 + -dp/2) / 2 - .02
    ph = min(ph, low + dp/2 - .9)
    if pw:
        slab(pw, ph, .05, .4, .02, pad_mat or deck, (pad_x, top + .018, pz), parent=base)
        slab(pw + .1, ph + .1, .03, .44, .01, matte("#000000") if own else matte("#33343a"), (pad_x, top + .012, pz), parent=base)
    if stick:
        red = matte("#d8101c", .45)
        u = kw / 15
        cyl(.36, .3, red, (-kw/2 + u*6.35 + kx, top - .13, kz - unit*3.1), (math.pi/2, 0, 0), base, .1)
        for i in (-1, 0, 1):
            slab(pw/3 - .08, .95, .1, .12, .04, matte("#1b1c1f", .4), (i*pw/3, top - .01, pz + ph/2 - .45), parent=base, seg=3)
            if i:
                slab(pw/3 - .5, .13, .03, .05, 0, red, (i*pw/3, top - .07, pz + ph/2 - .84), parent=base)
    if speakers:
        side = (w - kw) / 2 - 1.05
        for s in (-1, 1):
            grille(side, unit*5.5, speakers, (s*(kw/2 + (w - kw)/4), top - .004, kz - unit*2.8), base)
    if lip:
        # Rebaje para abrir la tapa con un dedo.
        dim = "#%02x%02x%02x" % tuple(int(int(shell[i:i+2], 16) * .62) for i in (1, 3, 5)) if isinstance(shell, str) else "#808287"
        slab(4.9, .3, .34, .15, .1, alu(dim, .38), (0, top + .13, -dp/2 + .05), parent=base)
    if bar:
        slab(w - 3.2, .12, .14, .05, .02, bar, (0, top + t*.62, -dp/2 - .03), parent=base)
    if feet:
        for x in (-w*.4, w*.4):
            cyl(.7, .2, matte("#0a0a0b"), (x, -dp*.38, .1), (0, 0, 0))
    if extra:
        extra(base, top, dict(w=w, dp=dp, t=t, kz=kz, low=low, body=body))
    top_lid = empty((0, dp/2 - .35, t + .12), (math.radians(-tilt), 0, 0))
    lid_m = body if lid is None else (paint(lid) if isinstance(lid, str) else lid)
    lh, ld = bezel[1] + bezel[2] + sw / (base_scale if base_scale != 1. else 1.6), .42
    slab(w, lh, ld, r, .1, lid_m, (0, 0, lh/2 + .1), parent=top_lid, seg=6)
    slab(w - .16, lh - .16, .05, max(r - .08, .1), .02, glass_m, (0, -ld/2 - .005, lh/2 + .1), parent=top_lid)
    sh, y = lh - bezel[1] - bezel[2], -ld/2 - .032
    zc = .1 + bezel[2] + sh/2
    hole = screen(sw, sh, screen_r, (0, y, zc), top_lid, min(.14, bezel[0] * .5))
    if notch == "in":
        slab(2.9, 1.0, .004, .22, 0, black(), (0, y - .003, zc + sh/2 - .3), parent=top_lid)
        cyl(.1, .004, lens_glass(), (0, y - .006, zc + sh/2 - .42), parent=top_lid)
    else:
        cyl(.09, .004, lens_glass(), (0, y, .1 + lh - bezel[1]/2), parent=top_lid)
    if notch == "out":
        for ww, hh, d, m, y in ((notch_w, .62, ld, lid_m, 0), (notch_w - .16, .56, .05, glass_m, -ld/2 - .004)):
            shape = [(-ww/2, -.3), (ww/2, -.3), (ww/2 - .1, hh*.3), (ww/2 - .75, hh), (-ww/2 + .75, hh), (-ww/2 + .1, hh*.3)]
            plate(shape, d, m, (0, y, lh + .08), parent=top_lid, bevel=.02)
        cyl(.1, .004, lens_glass(), (0, -ld/2 - .034, lh + .2), parent=top_lid)
    if hinge == "bar":
        cyl(.42, w - 4.4, matte("#0b0b0c"), (0, dp/2 - .25, t - .0), (0, math.pi/2, 0))
    elif hinge == "pair":
        for x in (-w*.34, w*.34):
            cyl(.5, 4.4, body, (x, dp/2 - .3, t + .06), (0, math.pi/2, 0), bevel=.06)
        cyl(.3, w - 5, matte("#0b0b0c"), (0, dp/2 - .2, t - .1), (0, math.pi/2, 0))
    elif hinge == "wide":
        cyl(.52, w*.72, body, (0, dp/2 - .3, t + .02), (0, math.pi/2, 0), bevel=.06)
    studio(34, lh, back=top_lid)
    tall = lh * math.cos(math.radians(tilt - pitch)) + dp * math.sin(math.radians(pitch)) + .6
    return shoot(name, w * 1.05, tall, pitch, .11, 1400, hole, below=.12, lens=130, aim=(0, 0, lh * .5 - dp * .075), scale=10.4)


def rog(base, top, d):
    # Raya diagonal y teclas de macro sobre el teclado.
    for i in range(5):
        slab(1.25, .62, .1, .12, .04, matte("#0c0c0e"), (-d["w"]/2 + 3.4 + i*1.5, top - .03, d["kz"] + .85), parent=base, seg=2)


def shelf(color):
    """La repisa de ventilación que sobresale por detrás de la bisagra en los portátiles de juego."""
    def add(base, top, d):
        slab(d["w"] - 1.2, 2.6, d["t"] * .9, .5, .2, alu(color, .35) if isinstance(color, str) else color, (0, .06, d["dp"]/2 + 1.1), parent=base, seg=5)
    return add


def enter_key(color):
    m = matte(color, .45)
    return lambda j, i, n: m if (j, i) in ((0, 0), (3, 12)) else None


def wasd(color):
    m = matte(color, .45)
    return lambda j, i, n: m if (j, i) in ((2, 2), (3, 1), (3, 2), (3, 3)) else None


# Los MacBook comparten casi todo; cambian grosor, rejillas y color.
MAC = dict(mac=True, bezel=(.62, .7, .95), kw=27.2, pad=(13.4, 8.6), notch="in", r=1.05, screen_r=.5)
PRO = dict(MAC, w=31.3, dp=22.1, t=.95)
AIR = dict(MAC, w=30.4, dp=21.5, t=.68)

LAPTOPS = {
    "macbook-pro": dict(PRO, shell="#d9dadd", speakers="#74767b", kw=25.6),
    "macbook-pro-negro": dict(PRO, shell="#5a5b60", speakers="#1c1d20", kw=25.6),
    "macbook-air": dict(AIR, shell="#e3e3e4"),
    "macbook-air-noche": dict(AIR, shell="#4a5568"),
    "thinkpad": dict(hinge="pair", notch_w=9.6, w=31.5, dp=22.2, t=.95, r=.55, shell="#1e1f22", matte_shell=True, bezel=(.6, 1., 1.3), kw=28.2, kr=.32, well=None,
                     keys="#1f2023", pad=(11.5, 6.8), pad_mat=matte, stick=True, notch="out", lip=False, screen_r=.12),
    "dell-xps": dict(w=29.5, dp=19.9, t=.85, r=.8, shell="#cfd1d3", bezel=(.4, .62, .5), kw=28.7, unit=1.95, gap=.07, kr=.06, keys="#c4c6c9", ink="#5a5c60", well="#8d9094",
                     pad=(0, 0), screen_r=.12, lip=False),
    "dell": dict(hinge="wide", w=32.2, dp=22.4, t=1.15, r=.9, shell="#a9adb4", bezel=(.7, .95, 1.6), keys="#2d2f34", pad=(11.5, 7.), screen_r=.08),
    "alienware": dict(power=2.6, ink="#4fe6ff", hinge="wide", w=35.6, dp=24.8, t=1.55, r=1.6, shell="#2a2d35", bezel=(.75, 1., 1.7), kw=29., unit=1.95, keys="#1d1e22", light="cyan",
                      bar="cyan", pad=(11.3, 6.6), lip=False, screen_r=.08, extra="shelf"),
    "asus-zenbook": dict(ink="#aebbd2", w=31., dp=21.8, t=.8, r=.9, shell="#39465f", bezel=(.42, .65, .75), keys="#222b3d", well=None, edge="#d8a07c", pad=(13., 7.8), screen_r=.15, kw=28.4),
    "asus-vivobook": dict(ink="#e4e6e9", hinge="wide", w=35.4, dp=23., t=1.2, r=.9, shell="#cfd3d8", bezel=(.7, .95, 1.3), keys="#4b5059", well=None, kw=32.2, numpad=True, tint="#ff7a1a",
                          pad=(12.5, 7.6), pad_x=-2.6, screen_r=.1),
    "asus-rog": dict(ink="#f2f4ff", power=1.8, hinge="pair", w=35., dp=24.2, t=1.5, r=.6, shell="#34363c", lid="#44464d", bezel=(.5, .8, 1.3), kw=29., unit=1.92, keys="#1b1c20", light="rgb", bar="rgb",
                     pad=(13., 7.), lip=False, screen_r=.08, extra="rog"),
    "surface-laptop": dict(dim=-.3, ink="#5d5f64", w=30.8, dp=22.3, t=.95, r=.8, shell="#d5d6d9", deck="alcantara", bezel=(.75, .85, .95), base_scale=1.5, keys="#c3c5ca", well=None, kw=27.6,
                           pad=(11.5, 7.6), pad_mat="#c9cbd0", screen_r=.3),
    "hp": dict(ink="#54565b", hinge="wide", w=32.2, dp=21.8, t=1.1, r=.8, shell="#d6d8db", bezel=(.62, .9, 1.5), keys="#c2c5ca", well=None, pad=(12., 7.2), screen_r=.1),
    "hp-spectre": dict(ink="#c9ab78", hinge="pair", w=29.8, dp=21.9, t=1.05, r=.5, shell="#23293a", bezel=(.5, .7, .8), base_scale=1.5, keys="#1d2333", well=None, edge="#d9a441", kw=26.6, pad=(12.8, 7.8), screen_r=.12),
    "lenovo-yoga": dict(ink="#cfd2d8", w=31.2, dp=21.8, t=.95, r=1.5, shell="#8d939d", bezel=(.42, .6, .8), keys="#3b3f47", well=None, speakers="#5a5f68", kw=26.6, notch="out", pad=(13., 7.8), kr=.35, screen_r=.3, lip=False),
    "lenovo-legion": dict(ink="#f4f7ff", power=2.2, hinge="pair", w=35.8, dp=24.6, t=1.7, r=.8, shell="#4a4d54", bezel=(.55, .8, 1.4), kw=31.6, numpad=True, unit=1.9, keys="#22242a", light="#e9f1ff", pad=(11., 6.6), pad_x=-2.4,
                          notch="out", lip=False, screen_r=.08, extra="shelf"),
    "razer-blade": dict(ink="#57ff66", power=2.6, w=32., dp=22., t=1.15, r=.7, shell="#17181a", bezel=(.5, .7, 1.1), kw=25.8, keys="#1b1c1e", light="#3dff4e", speakers="#050506", pad=(14., 8.2), screen_r=.08),
    "galaxy-book": dict(dim=-.15, ink="#5b5e64", w=35.5, dp=22.6, t=.85, r=.8, shell="#b9bec7", bezel=(.45, .7, .85), kw=32.6, numpad=True, keys="#e4e6ea", well=None, pad=(13.2, 7.8), pad_x=-2.4, screen_r=.1),
    "lg-gram": dict(dim=-.4, ink="#6a6a68", hinge="wide", w=35.6, dp=24.2, t=1.2, r=.7, shell="#e4e4e1", matte_shell=True, bezel=(.5, .8, 1.), kw=32., numpad=True, keys="#cfcfcb", well=None, pad=(12.8, 8.), pad_x=-2.4, screen_r=.1),
    "gaming": dict(ink="#ff4a4a", power=2.6, hinge="pair", w=35.4, dp=24.6, t=1.75, r=.5, shell="#1c1d20", bezel=(.7, .95, 1.7), kw=31.6, numpad=True, unit=1.9, keys="#1a1b1e", light="#ff2a2a", tint="wasd", pad=(11., 6.6), pad_x=-2.4,
                   bar="#ff2a2a", lip=False, screen_r=.08, extra="shelf"),
    "laptop": dict(hinge="wide", w=31.8, dp=21.8, t=1., r=.85, shell="#9a9ea6", bezel=(.6, .85, 1.2), keys="#2b2d32", well=None, pad=(12., 7.2), screen_r=.12),
}

NAMES = list(LAPTOPS)


def build(name):
    reset(10, 10)
    d = dict(LAPTOPS[name])
    # Los materiales solo se pueden crear con la escena ya vacía; en la tabla van por su nombre.
    if d.get("pad_mat") is matte:
        d["pad_mat"] = matte("#131417", .42)
    elif d.get("pad_mat"):
        d["pad_mat"] = alu(d["pad_mat"], .4)
    if d.get("deck") == "carbon":
        d["deck"] = matte("#131418", .42)
    elif d.get("deck") == "alcantara":
        d["deck"] = mesh_fabric("#c4c6cb", 4)
    for k, dim, high in (("light", .42, .55), ("bar", 5, 4)):
        v = {"cyan": "#28e0ff"}.get(d.get(k), d.get(k))
        if v:
            d[k] = rainbow(d["w"], high) if v == "rgb" else glow(v, dim)
    if d.get("tint"):
        d["tint"] = wasd("#d8d8dc") if d["tint"] == "wasd" else enter_key(d["tint"])
    if d.get("extra") == "shelf":
        d["extra"] = shelf(d["shell"])
    elif d.get("extra") == "rog":
        back = shelf("#2a2c31")
        d["extra"] = lambda base, top, i: (rog(base, top, i), back(base, top, i))
    return laptop(name, **d)
