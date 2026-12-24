"""Sobremesas: todo en uno, compactos y consolas. Las torres están en towers.py."""
from studio import *


def display(w=54, h=31.8, up=9.5, d=1.6, r=.6, shell="#1b1c1f", bezel=.7, chin=0., face=None, foot="plate", x=0., y=0., metal=True, screen_r=.12, stand=None):
    """Monitor con su peana. Devuelve el contorno del hueco."""
    paint = alu if metal else matte
    m = paint(shell)
    root = empty((x, y, up + h/2))
    slab(w, h, d, r, min(.3, d*.3), m, parent=root, seg=8)
    slab(w - .24, h - .24, .08, max(r - .12, .05), .03, face or black(), (0, -d/2 - .01, 0), parent=root)
    if chin:
        slab(w - .24, chin, .1, .05, .02, paint(chin_colour(shell)), (0, -d/2 - .025, -h/2 + chin/2 + .12), parent=root)
    hole = screen(w - bezel*2, h - bezel*2 - chin, screen_r, (0, -d/2 - .055, chin/2), root, bezel * .4)
    cyl(.11, .004, lens_glass(), (0, -d/2 - .06, h/2 - bezel/2), parent=root)
    if stand:
        m = alu(stand, .34)
    if foot == "slim":
        slab(4.6, up + 11, 1.4, .5, .4, m, (x, y + 4.2, (up + 11)/2 + .3), (math.radians(-4), 0, 0), seg=8)
        slab(23, 17, .8, 1.2, .25, m, (x, y + 1.2, .42), (-math.pi/2, 0, 0), seg=8)
    elif foot == "plate":
        slab(15, up + 11, 1., .4, .32, m, (x, y + 4.8, (up + 11)/2 + .3), (math.radians(-6), 0, 0), seg=8)
        slab(19, 16.5, .7, 1., .22, m, (x, y + .2, .36), (-math.pi/2, 0, 0), seg=8)
    elif foot == "imac":
        slab(13., up + 9, .5, .3, .2, m, (x, y + 3.6, (up + 9)/2 + .3), (math.radians(-9), 0, 0), seg=8)
        slab(13., 14.5, .55, .8, .2, m, (x, y - .6, .3), (-math.pi/2, 0, 0), seg=8)
    elif foot == "pole":
        cyl(1.5, up + 10, m, (x, y + 4.2, (up + 10)/2), (0, 0, 0))
        cyl(10.5, .8, m, (x, y + 2.5, .4), (0, 0, 0), bevel=.25)
    elif foot == "vee":
        slab(5., up + 11, 2.2, 1., .5, m, (x, y + 4.6, (up + 11)/2 + .3), (math.radians(-5), 0, 0), seg=6)
        for s in (-1, 1):
            slab(19, 2.4, 1., .9, .35, m, (x + s*8.4, y - 1.2, .55), (-math.pi/2, 0, math.radians(s*-32)), seg=5)
    return hole


def chin_colour(shell):
    return {"#4c83c9": "#bcd3e8"}.get(shell, shell)


def imac(name):
    hole = display(54.7, 45.2 - 11.2 + 1.5, 11, 1.15, 1.05, "#4c83c9", 1.25, 4.2, mat("marco", (.88, .89, .9), .25), "imac", screen_r=.1, stand="#a9c3dc")
    # Teclado y ratón a juego.
    deck_keyboard(-3, -17.5, 28, 11.2, "#b4cbe2", "#f1f2f4")
    m = slab(5.7, 11.3, 1.7, 2.6, .8, gloss("#f2f3f5", .15), (18.5, -17.3, .95), (-math.pi/2, 0, 0), seg=10)
    studio(60, 47)
    return shoot(name, 56, 47.5, 9, .1, 1300, hole, below=.16, scale=6.2)


def deck_keyboard(x, y, w, dp, shell, keys, metal=True):
    base = empty((x, y, .45), (-math.pi/2, 0, 0))
    slab(w, dp, .6, 1.1, .18, alu(shell) if metal else matte(shell), parent=base, seg=6)
    cap = matte(keys, .45)
    import laptops
    laptops.keyboard(base, -.3, w - 1., dp/2 - .55, (dp - 1.1)/5.6, cap, .24, .22)


AIR = 2.4  # hueco que se deja entre el monitor y lo que tenga al lado


def mini(name, w=12.7, h=5., shell="#d9dadd", ports=2, bw=62.3):
    """Pantalla de aluminio con el ordenador pequeño al lado."""
    hole = display(bw, 36.2, 10.8, 1.9, 1.1, "#d9dadd", 1.15, screen_r=.3, x=-8)
    box(w, h, shell, ports, -8 + bw/2 + AIR + w/2, -4)
    studio(66, 47)
    return shoot(name, bw + w + AIR, 47.4, 8, .08, 1500, hole, below=.12, scale=5.6, x=-8 + (w + AIR)/2)


def box(w, h, shell, ports, x, y):
    b = slab(w, w, h, w*.17, .35, alu(shell), (x, y, h/2 + .35), (-math.pi/2, 0, math.radians(-14)), seg=8)
    cyl(w*.42, .4, matte("#0a0a0b"), (x, y, .2), (0, 0, 0))
    front = empty((x, y, h/2 + .35), (0, 0, math.radians(-14)))
    for i in range(ports):
        slab(1., .36, .1, .17, .04, matte("#0b0b0c"), (-w*.27 + i*1.9, -w/2 - .0, -h*.12), parent=front, seg=3)
    cyl(.14, .1, glow("#ffffff", 3), (w*.36, -w/2, -h*.12), parent=front)


def aio(name):
    hole = display(54, 33.5, 10, 1.6, .5, "#c9ccd2", .6, 1.4, foot="plate", screen_r=.08)
    deck_keyboard(0, -17.5, 40, 12, "#2a2c31", "#3a3c42", False)
    studio(60, 44)
    return shoot(name, 55, 44.5, 9, .1, 1300, hole, below=.16, scale=6.2)


def monitor(name):
    hole = display(57, 33.4, 11, 1.9, .5, "#2a2c31", .7, foot="plate", metal=False)
    studio(62, 45)
    return shoot(name, 57, 44.6, 7, .1, 1300, hole, below=.12, scale=6.2)


def button(x, y, z, r, m, parent, letter=None, ink="#e8e9ec", tall=.3):
    cyl(r, tall, m, (x, y - tall/2 + .08, z), parent=parent, bevel=r*.2)
    if letter:
        im = lettering(letter)
        k = r * .95 / im.height
        decal(im, im.width*k, im.height*k, ink, (x, y - tall + .07, z), parent=parent)


def stick(x, y, z, parent, ring=None, r=1.05, ground="#0a0a0b"):
    """Palanca: pozo, aro (con luz si la lleva), caña y seta cóncava."""
    cyl(r*1.42, .1, ring or matte("#050506"), (x, y - .02, z), parent=parent)
    cyl(r*1.2, .12, matte(ground, .4), (x, y - .04, z), parent=parent)
    cyl(r*.5, .7, matte("#0b0b0c"), (x, y - .4, z), parent=parent)
    ball = [ring_at(r*2*a, r*2*a, r*a, v, 0, 12) for a, v in ((.86, 0), (1., -.12), (1.02, -.26), (.96, -.36), (.86, -.38), (.8, -.32), (.4, -.27), (.05, -.26))]
    o = loft(ball, matte("#17181a", .75), parent); o.location = (x, y - .62, z)


def dpad(x, y, z, l, m, parent):
    k = l * .17
    cross = [(-k, l/2), (k, l/2), (k, k), (l/2, k), (l/2, -k), (k, -k), (k, -l/2), (-k, -l/2), (-k, -k), (-l/2, -k), (-l/2, k), (-k, k)]
    plate([(a, b) for a, b in cross], .34, m, (x, y - .12, z), parent=parent, bevel=.1)


def slots(x, y, z, n, w, h, step, parent, tilt=0.):
    for i in range(n):
        slab(w, h, .04, min(w, h)/2, 0, matte("#030303"), (x + (i - (n-1)/2)*step, y - .01, z), (0, math.radians(tilt), 0), parent)


def handheld_deck(name):
    """Consola oscura con dos paneles táctiles y empuñaduras llenas."""
    w, h, d = 29.8, 11.7, 2.6
    root = empty((0, 0, h/2 * math.cos(math.radians(9)) + .2), (math.radians(-9), 0, 0))
    body = matte("#2a2a2d", .55)
    pillow(w, h, 3.3, -d/2, d/2 + 1., body, (.55, .55), (1.6, 1.7), root)
    y = -d/2
    slab(18.2, 11.1, .1, .5, .03, black(), (0, y - .02, .05), parent=root)
    hole = screen(16.1, 10.05, .1, (0, y - .08, .15), root, .25)
    dark = matte("#0e0e10", .5)
    for s in (-1, 1):
        stick(s*(w/2 - 4.15), y, 2.55, root, r=1.)
        slab(3.3, 3.3, .1, .45, .03, matte("#1a1a1c", .42), (s*(w/2 - 4.0), y - .03, -1.75), parent=root)
        plate(outline(3.44, 3.44, .5), .06, matte("#0b0b0c"), (s*(w/2 - 4.0), y - .02, -1.75), parent=root, holes=[outline(3.3, 3.3, .45)], bevel=.01)
        slab(.95, .42, .12, .2, .04, dark, (s*(w/2 - 4.15), y - .03, 4.75), parent=root)
        slab(1.15, .46, .12, .22, .04, dark, (s*(w/2 - 3.2), y - .03, -4.35), parent=root)
        slots(s*(w/2 - 1.5), y, -4.1, 4, .16, 1., .36, root, s*14)
        slab(5.6, 1.1, 1.6, .5, .3, dark, (s*(w/2 - 4.2), .5, h/2 - .25), (0, math.radians(s*3), 0), root)
    dpad(-w/2 + 1.75, y, 3.0, 2.35, dark, root)
    for a, c, t in ((1, 0, "B"), (-1, 0, "X"), (0, 1, "Y"), (0, -1, "A")):
        button(w/2 - 1.72 + a*.78, y, 3.0 + c*.78, .44, dark, root, t, "#b9bcc2")
    studio(26, h)
    return shoot(name, w, h, 7, .13, 1200, hole, below=.16, scale=8.2)


def handheld_ally(name):
    """Consola blanca de líneas en diagonal, palancas con aro de luz."""
    w, h, d = 28., 11.1, 2.2
    root = empty((0, 0, h/2 * math.cos(math.radians(9)) + .2), (math.radians(-9), 0, 0))
    white = matte("#ececed", .42)
    def shape(k, y):
        # Alas que se estrechan arriba y bajan en punta redondeada.
        pts = []
        for x, z in outline(w - k*2, h - k*2, 2.7 - k*.6, 14):
            t = max(abs(x) - 8.4, 0) / (w/2 - 8.4)
            pts.append((x * (1 - .035 * (z/h + .5) * (abs(x) > 8.4)), y, z - .75 * t * t))
        return pts
    rings = [shape(.5*(1 - math.sin(a)), -d/2 + .5*(1 - math.sin(math.pi/2 - a))) for a in (0, .25, .5, .8, 1.1, 1.35, 1.57)]
    rings += [shape(1.6*(1 - math.cos(a)), d/2 - .6 + 1.5*math.sin(a)) for a in (0, .3, .6, .9, 1.2, 1.45)]
    loft(rings, white, root)
    y = -d/2
    slab(17.6, 10.3, .1, .55, .03, black(), (0, y - .02, .1), parent=root)
    hole = screen(15.5, 8.72, .1, (0, y - .08, .1), root, .25)
    ink = matte("#1b1b1d", .4)
    ring = rainbow(28, 4.5)
    stick(-w/2 + 3.3, y, 2.35, root, ring, 1.); stick(w/2 - 3.3, y, -1.55, root, ring, 1.)
    dpad(-w/2 + 3.3, y, -1.55, 2.3, ink, root)
    for a, c, t in ((1, 0, "B"), (-1, 0, "X"), (0, 1, "Y"), (0, -1, "A")):
        button(w/2 - 3.3 + a*.92, y, 2.35 + c*.92, .5, ink, root, t, "#d5d7db")
    for s in (-1, 1):
        for z in (4.3, 3.5):
            slab(.72, .34, .12, .16, .04, ink, (s*(w/2 - 4.45), y - .03, z), parent=root)
        slots(s*(w/2 - 3.0), y, -4.15, 5, .17, 1., .42, root, s*-32)
        slab(5.4, 1., 1.5, .45, .3, ink, (s*(w/2 - 4.2), .4, h/2 - .45), (0, math.radians(s*5), 0), root)
        # Corte en diagonal, la seña de la casa.
        slab(.05, 3.6, .02, .02, 0, matte("#c9cacd"), (s*(w/2 - 1.25), y + .02, .3), (0, math.radians(s*20), 0), root)
    studio(26, h)
    return shoot(name, w, h, 7, .13, 1200, hole, below=.16, scale=8.2)


SPECIALS = {
    "imac": imac,
    "mac-mini": mini,
    "mac-studio": lambda n: mini(n, 19.7, 9.5, ports=3),
    "mini-pc": lambda n: mini_pc(n),
    "todo-en-uno": aio,
    "desktop": monitor,
    "steam-deck": handheld_deck,
    "rog-ally": handheld_ally,
}


def mini_pc(name):
    bw = 57.
    hole = display(bw, 33.4, 11, 1.9, .5, "#1c1d20", .7, foot="plate", metal=False, x=-5)
    box(12.5, 4.6, "#3a3d44", 3, -5 + bw/2 + AIR + 6.25, -4)
    studio(62, 45)
    return shoot(name, bw + AIR + 12.5, 44.8, 8, .08, 1450, hole, below=.12, scale=5.7, x=-5 + (AIR + 12.5)/2)


NAMES = list(SPECIALS)


def build(name):
    reset(10, 10)
    return SPECIALS[name](name)
