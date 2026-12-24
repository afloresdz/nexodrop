"""Móviles y tabletas. De frente todos se parecen: detrás, algo girada, asoma la trasera con sus cámaras."""
from studio import *


class Rear:
    """La trasera. `u` va hacia la derecha tal como se ve por detrás, `z` hacia arriba y -Y sale hacia fuera."""
    def __init__(self, root, w, h, d, m, rim):
        self.o = empty((0, d/2 + .02, 0), (0, 0, math.pi)); self.o.parent = root
        self.w, self.h, self.top, self.m, self.rim = w, h, h/2, m, rim

    def hump(self, u, z, w, h, r, up=.16, m=None, edge=.09, foot=0.):
        """Relieve de canto suave; `foot` lo funde con la trasera, como el metal mecanizado."""
        if foot:
            arc = [math.pi/2 * i/7 for i in range(8)]
            rings = [ring_at(w, h, r, -up + edge*(1 - math.cos(b)), edge*(1 - math.sin(b))) for b in arc]
            rings += [ring_at(w, h, r, -foot + foot*math.sin(b), -foot*(1 - math.cos(b))) for b in arc]
            o = loft(rings, m or self.m, self.o)
        else:
            o = pillow(w, h, r, -up, .05, m or self.m, (edge, edge), (.01, .01), self.o, 6)
        o.location = (u, 0, z)
        return self

    def lens(self, u, z, r, up=0., h=.16, ring="#c9ccd1", rw=.1, tone=(.008, .016, .06), rough=.2, eye=.44):
        """Objetivo con aro, pozo escalonado, lente abombada y cristal por encima."""
        i, y = r - rw, -up
        at = (u, y, z)
        e = min(.045, rw*.45)
        lathe([(r, .02), (r, -h + e), (r - e*.3, -h + e*.3), (r - e, -h), (i + e, -h), (i + e*.3, -h + e*.3), (i, -h + e), (i, .02)], ring if not isinstance(ring, str) else alu(ring, rough), at, parent=self.o, closed=True)
        dark = matte("#131416", .32)
        lathe([(i, -h + .035), (i*.86, -h + .035), (i*.84, -h*.72), (i*.7, -h*.72), (i*.67, -h*.42), (i*(eye + .04), -h*.42), (i*eye, -.012), (i, -.012)], dark, at, parent=self.o, closed=True)
        q = i * (eye + .02)
        lathe([(q, -.01)] + [(q*math.cos(t), -.012 - h*.42*math.sin(t)) for t in (.3, .6, .9, 1.2, 1.45)] + [(.001, -.012 - h*.42)], mat("lente", tone, .06, 0., Coat_Weight=1., Coat_Roughness=.02), at, parent=self.o, n=32)
        lathe([(i, -h + .03), (i*.6, -h + .012), (.001, -h + .008)], tint(.1), at, parent=self.o)
        return self

    def flash(self, u, z, r=.24, up=0.):
        cyl(r, .04, alu("#d9dbdf", .3), (u, -up - .012, z), parent=self.o, bevel=.01)
        cyl(r*.86, .04, mat("flash", rgb("#fff0cf"), .25, 0., Coat_Weight=1.), (u, -up - .02, z), parent=self.o)
        cyl(r*.3, .04, matte("#f7c65a", .4), (u, -up - .024, z), parent=self.o)
        return self

    def dot(self, u, z, r=.1, up=0.):
        cyl(r, .04, mat("ojo", (.004, .004, .006), .12, 0., Coat_Weight=1.), (u, -up - .015, z), parent=self.o)
        return self


KEYS = {
    # (lado visto de frente, altura en proporción, largo)
    "ios": ((-1, .29, .55), (-1, .17, 1.05), (-1, .075, 1.05), (1, .13, 1.7)),
    "android": ((1, .2, 1.75), (1, .065, .95)),
    "tab": ((1, .42, 1.6), (1, .33, 1.6)),
    "se": ((-1, .33, .5), (-1, .23, .75), (-1, .14, .75), (1, .23, .95)),
}


def handset(at, yaw, w, h, d, r, frame, back, front="island", bezel=.2, screen_r=None, cameras=None, metal=True, chin=0., finish="frost", soft=.16, keys=None, shine=.3, lines=None):
    """Un móvil en pie. Devuelve el contorno de su pantalla. `soft` es lo que redondea el canto."""
    root = empty((at[0], at[1], h/2 + .001), (0, 0, math.radians(yaw)))
    rim = alu(frame, shine) if metal else matte(frame, .5)
    slab(w, h, d, r, soft, rim, parent=root, seg=8)
    for s, z, l in KEYS[keys or ("ios" if front in ("island", "notch") else "android")]:
        slab(.11, l, d*.36, .05, .035, rim, (s*(w/2 + .012), 0, z*h), parent=root)
    # Las rayas de antena, en el canto.
    ln = matte(lines) if lines else mat("antena", tuple(c*.62 for c in rgb(frame)), .6)
    for s in (-1, 1):
        for z in (h/2 - r - .35, -h/2 + r + .35):
            slab(.04, .13, d - soft*1.6, .01, 0, ln, (s*(w/2 - .012), 0, z), parent=root)
    if back:
        m = {"frost": frost, "gloss": lambda c: gloss(c, .1), "matte": lambda c: matte(c, .5), "leather": leather, "metal": lambda c: alu(c, .42), "satin": lambda c: mat("satin", rgb(c), .55, .55)}[finish](back) if isinstance(back, str) else back
        inset = max(soft * .75, .06)
        pillow(w - inset*2, h - inset*2, r - inset, -.045, .05, m, (.07, .045), (.01, .01), empty_at(root, (0, d/2, 0)), 6)
        if cameras:
            b = Rear(root, w, h, d + .05, m, rim)
            b.tone, b.metal = back, frame
            cameras(b)
    slab(w - .16, h - .16, .06, r - .08, .025, black(), (0, -d/2 - .005, 0), parent=root)
    top = bezel + (1.75 if front == "home" else .55 if front == "bars" else 0)
    low = bezel + chin + (1.75 if front == "home" else .55 if front == "bars" else 0)
    sw, sh, y = w - bezel*2, h - top - low, -d/2 - .037
    zc = (low - top) / 2
    sr = max(r - bezel, .05) if screen_r is None else screen_r
    hole = screen(sw, sh, sr, (0, y, zc), root, min(.09, bezel*.45))
    zt = zc + sh/2
    if front == "island":
        slab(1.85, .52, .004, .258, 0, black(), (0, y - .003, zt - .48), parent=root)
        cyl(.13, .004, lens_glass(), (.6, y - .006, zt - .48), parent=root)
    elif front == "notch":
        slab(2.7, .66, .004, .3, 0, black(), (0, y - .003, zt - .14), parent=root)
        cyl(.12, .004, lens_glass(), (-.75, y - .006, zt - .26), parent=root)
    elif front == "home":
        cyl(.56, .02, alu("#6d6f74"), (0, y, -h/2 + low/2), parent=root); cyl(.5, .03, black(), (0, y, -h/2 + low/2), parent=root)
        slab(1.1, .12, .01, .05, 0, matte("#26272a"), (0, y, h/2 - top/2), parent=root)
    elif front == "hole":
        cyl(.18, .004, black(), (0, y - .003, zt - .42), parent=root); cyl(.09, .004, lens_glass(), (0, y - .006, zt - .42), parent=root)
    elif front == "bars":
        cyl(.13, .01, lens_glass(), (w*.3, y, h/2 - top/2), parent=root)
        slab(1.3, .08, .01, .04, 0, matte("#26272a"), (0, y, h/2 - .14), parent=root)
    return hole


def empty_at(root, at):
    """Origen girado media vuelta: lo que se modela mirando a -Y queda en la trasera."""
    e = empty(at, (0, 0, math.pi)); e.parent = root
    return e


def pair(name, w=7.2, h=15.2, d=.82, r=1.1, frame="#c9ccd1", back="#8d949e", cameras=None, show=.76, turn=15., extra=None, dim=0., **kw):
    """Delante, el frontal; detrás y a la izquierda, la trasera."""
    if dim: expose(dim)
    off = w * show
    handset((-off/2 - .1, 4.6), 180 + turn, w, h, d, r, frame, back, cameras=cameras, **kw)
    hole = handset((off/2, 0), 0, w, h, d, r, frame, None, **kw)
    wide = w + off
    if extra: wide += extra(off/2 + w/2)
    studio(15, h)
    return shoot(name, wide, h + .3, 5, .2, 760, hole, below=.1, scale=12.6, x=(wide - w - off)/2)


# ——— Cámaras de cada familia; `b` es la trasera ———

def cam_pro(b):
    x, z = -b.w/2 + 2.02, b.top - 2.02
    b.hump(x, z, 3.62, 3.62, 1.12, .2, gloss_of(b), .07)
    for u, v in ((-.83, .83), (-.83, -.83), (.83, 0)): b.lens(x + u, z + v, .78, .2, .2, b.rim, .11)
    b.flash(x + 1.08, z + 1.2, .25, .2).dot(x + 1.08, z - 1.2, .25, .2).dot(x + .1, z + .04, .06, .2)

def cam_17pro(b):
    z = b.top - 2.26
    b.hump(0, z, b.w - .56, 3.9, 1.42, .3, alu(b.tone, .4), .16, .12)
    x = -b.w/2 + 2.12
    for u, v in ((-.86, .86), (-.86, -.86), (.88, 0)): b.lens(x + u, z + v, .82, .3, .17, alu(b.tone, .24), .1)
    b.flash(b.w/2 - 1.15, z + 1.05, .27, .3).dot(b.w/2 - 1.15, z - 1.05, .26, .3).dot(b.w/2 - 1.15, z, .06, .3)
    # La ventana de cristal de la mitad inferior.
    low, high = -b.top + .62, z - 2.62
    b.hump(0, (low + high)/2, b.w - 1.15, high - low, .95, .035, frost("#ef9a62", .4), .03)

def cam_16(b):
    x, z = -b.w/2 + 1.5, b.top - 2.32
    b.hump(x, z, 1.92, 3.72, .95, .16, gloss_of(b), .07)
    for v in (.9, -.9): b.lens(x, z + v, .78, .16, .19, b.rim, .1)
    b.flash(x + 1.75, z, .25).dot(x, z, .05, .16)

def cam_diag(b):
    x, z = -b.w/2 + 1.9, b.top - 1.9
    b.hump(x, z, 3.3, 3.3, .95, .13, frost("#1d2a38", .38), .06)
    b.lens(x - .72, z + .72, .76, .13, .18, b.rim, .09).lens(x + .72, z - .72, .76, .13, .18, b.rim, .09)
    b.flash(x + .78, z + .8, .23, .13).dot(x - .3, z - .5, .05, .13)

def cam_air(b):
    z = b.top - 1.5
    b.hump(0, z, b.w - .5, 2.15, 1.05, .3, gloss_of(b), .15, .1)
    b.lens(-b.w/2 + 1.5, z, .82, .3, .17, b.rim, .1).flash(b.w/2 - 1.3, z, .25, .3).dot(.0, z, .05, .3)

def cam_se(b):
    b.lens(-b.w/2 + 1.12, b.top - 1.1, .56, 0, .13, "#b9bcc1", .06, eye=.5).flash(-b.w/2 + 2.15, b.top - 1.1, .22).dot(-b.w/2 + 1.72, b.top - 1.1, .05)

def cam_s(b):
    for i in range(3): b.lens(-b.w/2 + 1.28, b.top - 1.42 - i*1.72, .74, 0, .2, b.rim, .12)
    b.flash(-b.w/2 + 2.5, b.top - 1.62, .2)

def cam_ultra(b):
    for i in range(3): b.lens(-b.w/2 + 1.3, b.top - 1.42 - i*1.88, .8, 0, .2, "#33353a", .13)
    b.lens(-b.w/2 + 3.02, b.top - 3.62, .56, 0, .15, "#33353a", .09)
    b.dot(-b.w/2 + 3.02, b.top - 2.36, .3).flash(-b.w/2 + 3.02, b.top - 1.42, .22)

def cam_pixel(b):
    z, w = b.top - 2.6, b.w - .72
    b.hump(0, z, w, 2.12, 1.05, .32, alu(b.metal, .16), .1)
    b.hump(-.52, z, w - 1.5, 1.62, .8, .335, black(), .02)
    for u in (-2.0, -.55, .85): b.lens(u, z, .58, .3, .06, "#202126", .05, eye=.5)
    b.flash(w/2 - .62, z, .27, .32)

def cam_visor(b):
    z = b.top - 2.55
    b.hump(0, z, b.w - .02, 2.0, .12, .24, alu(b.metal, .34), .1)
    b.hump(-.72, z, 4.0, 1.36, .67, .25, black(), .02)
    for u in (-1.95, -.72, .5): b.lens(u, z, .52, .22, .05, "#202126", .05, eye=.5)
    b.flash(2.25, z, .25, .24)

def cam_square(b):
    x, z = -b.w/2 + 2.08, b.top - 2.08
    b.hump(x, z, 3.76, 3.76, 1.05, .22, alu("#6c6e73", .2), .08)
    b.hump(x, z, 3.56, 3.56, .96, .235, black(), .02)
    for u, v in ((-.86, .86), (-.86, -.86), (.86, -.86)): b.lens(x + u, z + v, .7, .22, .07, "#3a3c42", .06, eye=.48)
    b.flash(x + .86, z + .95, .3, .235)
    for w, h in ((3.2, .02), (.02, 3.2)): slab(w, h, .01, .005, 0, matte("#3a3c42"), (x, -.24, z), parent=b.o)

def knurl(b, u, z, r, up, m, n=90):
    """Moleteado, como el aro de un objetivo de cámara."""
    pts = [((r + (.035 if i % 2 else -.02))*math.cos(math.tau*i/n/2), (r + (.035 if i % 2 else -.02))*math.sin(math.tau*i/n/2)) for i in range(n*2)]
    loft([[(x*k, y, v*k) for x, v in pts] for y, k in ((.02, 1), (-up, 1), (-up - .02, .985))], m, b.o).location = (u, 0, z)

def cam_leica(b):
    z = b.top - 3.4
    knurl(b, 0, z, 3.02, .22, alu("#b8b0a2", .28))
    lathe([(2.98, 0), (2.98, -.34), (2.93, -.39), (2.76, -.39), (2.74, 0)], alu("#c9b08a", .26), (0, 0, z), parent=b.o, n=96, closed=True)
    lathe([(2.76, -.05), (2.76, -.36), (.001, -.37)], black(), (0, 0, z), parent=b.o, n=96)
    b.lens(0, z + .18, 1.12, .32, .1, "#3a3c42", .1, (.05, .02, .06), eye=.5)
    for u, v in ((-1.62, 1.05), (1.62, 1.05), (0, -1.75)): b.lens(u, z + v, .66, .33, .07, "#2d2e33", .06, eye=.5)
    b.flash(1.75, z - .75, .24, .36).dot(-1.75, z - .75, .2, .36)

def cam_round(b):
    x, z = -b.w/2 + 2.72, b.top - 2.72
    lathe([(2.3, .02), (2.3, -.26), (2.24, -.32), (2.08, -.32), (2.06, .02)], b.rim, (x, 0, z), parent=b.o, n=96, closed=True)
    lathe([(2.08, 0), (2.08, -.29), (.001, -.3)], black(), (x, 0, z), parent=b.o, n=96)
    for u, v in ((-.82, .82), (.82, .82), (-.82, -.82)): b.lens(x + u, z + v, .66, .28, .08, "#3a3c42", .06, eye=.48)
    b.lens(x + .82, z - .82, .5, .28, .06, "#3a3c42", .05, eye=.5).flash(x + 2.85, z + 1.5, .26)

def cam_nothing(b):
    """Tapa transparente: bobina, placas, tornillos y tiras de luz."""
    o, grey, pale, dark = b.o, matte("#cfd0d3", .5), matte("#dddee0", .45), matte("#6d6f74", .5)
    w, h, t = b.w, b.h, b.top
    def panel(u, z, pw, ph, r=.25, m=pale, up=.02): slab(pw, ph, .03, r, .01, m, (u, -up, z), parent=o)
    panel(0, -.35, w - .9, 7.1, 1.6, grey, .005)
    panel(1.05, t - 1.5, w - 3.3, 2.0, .3); panel(-1.6, -t + 1.75, 2.7, 2.2, .35); panel(1.6, -t + 1.75, 2.7, 2.2, .35)
    panel(1.9, -t + 2.4, 1.4, .5, .12, dark, .035); panel(-2.0, -t + 1.3, 1.2, .35, .1, dark, .035); panel(1.6, t - 1.9, 1.3, .7, .15, grey, .035)
    # Bobina de carga: surcos concéntricos.
    for i in range(15): lathe([(2.38 - i*.105, -.03), (2.38 - i*.105, -.05), (2.33 - i*.105, -.05), (2.33 - i*.105, -.03)], alu("#c9cbce", .4), (0, 0, -.35), parent=o, n=72, closed=True)
    lathe([(.72, -.03), (.72, -.055), (.001, -.055)], pale, (0, 0, -.35), parent=o)
    for u, z in ((-w/2 + .75, 3.6), (w/2 - .75, 3.6), (-w/2 + .75, -4.3), (w/2 - .75, -4.3), (w/2 - .8, t - .8), (0, -t + .8), (-.1, t - .9)):
        cyl(.13, .05, alu("#9a9ca1", .3), (u, -.03, z), parent=o); cyl(.05, .05, matte("#3a3b3e"), (u, -.036, z), parent=o)
    cyl(.17, .05, matte("#e5202b", .4), (-w/2 + 1.15, -.035, -t + 2.65), parent=o)
    # Las tiras de luz.
    g = glow("#ffffff", 1.6)
    strip = lambda pts: tube_on(o, pts, g)
    arc = lambda a0, a1, r=2.95, cz=-.35, k=1.0: [(r*math.cos(math.radians(a)), cz + r*k*math.sin(math.radians(a))) for a in range(a0, a1 + 1, 6)]
    strip(arc(24, 150)); strip(arc(162, 204)); strip(arc(216, 300)); strip(arc(312, 372))
    strip([(1.7, t - 3.0), (2.6, t - 1.9)]); strip([(0, -t + 1.4), (0, -t + 3.2)])
    x, z = -w/2 + 1.35, t - 2.15
    strip([(x + 1.0*math.cos(math.radians(a)), z + (.85 if math.sin(math.radians(a)) >= 0 else -.85) + 1.0*math.sin(math.radians(a))) for a in range(-20, 226, 7)])
    b.hump(0, 0, w - .3, h - .3, 1.05, .1, clear("#ffffff", .1, .04), .04)
    b.hump(x, z, 1.75, 3.45, .87, .2, black(), .05)
    for v in (.85, -.85): b.lens(x, z + v, .76, .18, .14, "#d9dbdf", .08)
    b.flash(x + 1.5, z + .9, .2, .1)

def tube_on(o, pts, m):
    """Tira de luz plana de puntas redondas."""
    p = [Vector((u, 0, z)) for u, z in pts]
    p = smooth_path(p, 48) if len(p) > 2 else p
    sweep([(q[0], -.05, q[2]) for q in p], (.05, .15), m, k=2.2, parent=o, seg=12, n=len(p) if len(p) > 2 else 12)

def cam_moto(b):
    x, z = -b.w/2 + 2.05, b.top - 2.05
    b.hump(x, z, 3.3, 3.3, .9, .2, None, .12, .28)
    for u, v in ((-.78, .78), (-.78, -.78), (.78, .78)): b.lens(x + u, z + v, .66, .2, .1, "#c99a72", .07, eye=.48)
    b.flash(x + .78, z - .78, .3, .2)

def cam_xperia(b):
    x, z = -b.w/2 + 1.25, b.top - 3.05
    b.hump(x, z, 1.62, 4.9, .8, .17, alu("#2b2d2c", .3), .06)
    for v in (1.6, .1, -1.6): b.lens(x, z + v, .66, .17, .08, "#3b3e3d", .07, eye=.5)
    b.dot(x, z + .85, .09, .17).flash(x + 1.35, z + 1.6, .17)

def cam_flip(b):
    # Abierto: arriba, la pantalla exterior; abajo, el cristal de color; en medio, la bisagra.
    b.hump(0, b.top/2 + .06, b.w - .42, b.top - .5, .72, .03, black(), .02)
    for u in (-b.w/2 + 1.25, -b.w/2 + 2.95): b.lens(u, b.top - 1.3, .72, .03, .16, "#aab4c8", .08)
    b.flash(-b.w/2 + 4.15, b.top - 1.3, .18, .03)
    slab(b.w - .1, .62, .1, .05, .03, alu("#24428c", .25), (0, -.01, 0), parent=b.o)
    for z in (-.34, .34): slab(b.w - .06, .03, .1, .01, 0, matte("#0c0d10"), (0, -.018, z), parent=b.o)

def cam_plain(b):
    x, z = -b.w/2 + 1.45, b.top - 2.35
    b.hump(x, z, 1.95, 3.75, .95, .16, gloss("#17181b", .12), .06)
    for v in (.88, -.88): b.lens(x, z + v, .72, .16, .13, "#4b4e55", .08)
    b.flash(x + 1.7, z + .88, .24)

def cam_fold(b):
    x, z = -b.w/2 + 1.32, b.top - 3.05
    b.hump(x, z, 1.72, 5.0, .86, .16, b.rim, .06)
    for v in (1.62, 0, -1.62): b.lens(x, z + v, .7, .16, .14, "#2c2e33", .08)
    b.flash(x + 1.4, z + 1.62, .19)


def gloss_of(b):
    """El mismo color de la trasera, pulido: así distingue Apple el relieve de las cámaras."""
    return mat("pulido", tuple(c*.86 for c in rgb(b.tone)), .3, 0., Specular_IOR_Level=.22)


def stylus(x):
    """El lápiz del Ultra, apoyado al lado."""
    m = matte("#4c4e53", .42)
    root = empty((x + 1.25, .4, 6.1), (0, math.radians(7), 0))
    pillow(.62, 11.6, .24, -.22, .22, m, (.14, .14), (.14, .14), root)
    slab(.09, 1.5, .05, .04, .01, alu("#8b8d92", .3), (0, -.225, -1.9), parent=root)
    bpy.ops.mesh.primitive_cone_add(radius1=.24, radius2=.05, depth=.7, vertices=32, location=(0, 0, -6.05), rotation=(math.pi, 0, 0))
    o = bpy.context.object; o.data.materials.append(matte("#2a2b2e", .5)); o.parent = root
    return 1.9


PHONES = {
    "iphone-17-pro": dict(w=7.19, h=15.0, d=.87, r=1.35, frame="#d8712f", back="#d8712f", finish="metal", cameras=cam_17pro, bezel=.17, soft=.22, shine=.4, lines="#e9a274"),
    "iphone-pro":    dict(w=7.15, h=14.96, d=.83, r=1.28, frame="#a39c91", back="#aaa397", cameras=cam_pro, bezel=.17, shine=.34),
    "iphone":        dict(w=7.16, h=14.76, d=.78, r=1.28, frame="#8fabdc", back="#9db9ea", cameras=cam_16, bezel=.21),
    "iphone-air":    dict(w=7.47, h=15.62, d=.56, r=1.38, frame="#cfd9e2", back="#d5e2ec", cameras=cam_air, bezel=.18, shine=.12, soft=.12, dim=-.25),
    "iphone-notch":  dict(w=7.15, h=14.67, d=.77, r=1.25, frame="#2c3a4c", back="#1c2836", finish="gloss", cameras=cam_diag, front="notch", bezel=.26),
    "iphone-se":     dict(w=6.73, h=13.84, d=.73, r=1.0, frame="#b1121f", back="#a30f1b", finish="gloss", cameras=cam_se, front="home", bezel=.22, screen_r=.04, soft=.3, keys="se"),
    "galaxy-s":      dict(w=7.05, h=14.69, d=.72, r=.95, frame="#9fb4c6", back="#a9c0d3", cameras=cam_s, front="hole", bezel=.17),
    "galaxy-ultra":  dict(w=7.76, h=16.28, d=.82, r=.62, frame="#85878d", back="#5a5d64", cameras=cam_ultra, front="hole", bezel=.16, soft=.12, extra=stylus),
    "galaxy-flip":   dict(w=7.52, h=16.69, d=.65, r=.85, frame="#2b4fa8", back="#2c54b8", cameras=cam_flip, front="hole", bezel=.18),
    "pixel":         dict(w=7.2, h=15.28, d=.85, r=1.3, frame="#c4c8bd", back="#ccd3c0", cameras=cam_pixel, front="hole", bezel=.2, shine=.2),
    "pixel-visor":   dict(w=7.08, h=15.05, d=.89, r=1.0, frame="#7b8d9c", back="#9fc0dc", finish="gloss", cameras=cam_visor, front="hole", bezel=.24),
    "xiaomi":        dict(w=7.15, h=15.29, d=.82, r=1.05, frame="#77797e", back="#2f4a3e", cameras=cam_square, front="hole", bezel=.16, shine=.16),
    "xiaomi-ultra":  dict(w=7.53, h=16.14, d=.92, r=1.0, frame="#c5c2bb", back="#1f2022", finish="leather", cameras=cam_leica, front="hole", bezel=.17, show=.86),
    "oneplus":       dict(w=7.43, h=16.43, d=.92, r=1.05, frame="#5f8172", back="#2f5c49", cameras=cam_round, front="hole", bezel=.17, shine=.22, show=.8),
    "nothing":       dict(w=7.63, h=16.2, d=.86, r=1.2, frame="#d3d5d9", back="#d6d7da", finish="matte", cameras=cam_nothing, front="hole", bezel=.24, dim=-.3),
    "motorola":      dict(w=7.24, h=16.0, d=.81, r=1.1, frame="#8c5a6b", back="#8f3d58", finish="leather", cameras=cam_moto, front="hole", bezel=.17),
    "xperia":        dict(w=7.0, h=16.4, d=.82, r=.55, frame="#46564d", back="#3a4a41", finish="matte", cameras=cam_xperia, front="bars", bezel=.2, screen_r=.06, soft=.1),
    "phone-ios":     dict(w=7.16, h=14.96, d=.8, r=1.28, frame="#c2c5ca", back="#cfd2d6", cameras=cam_16, bezel=.19, dim=-.2),
    "phone-android": dict(w=7.2, h=15.6, d=.82, r=1.02, frame="#6a6e76", back="#474b54", cameras=cam_plain, front="hole", bezel=.19),
}


def fold(name):
    """Plegable abierto como un libro y, detrás, el mismo cerrado."""
    w, h, d, r = 14.32, 15.84, .5, .8
    handset((-w/2 - 1.1, 5.4), 180 + 14, 7.2, h, 1.05, r, "#5d6270", "#39404f", front="none", keys="android", cameras=cam_fold)
    hole = handset((3.1, 0), 0, w, h, d, r, "#5d6270", None, front="none", keys="android", bezel=.3, screen_r=.5)
    slab(.2, h - .8, .004, .02, 0, clear("#000000", .035, .3), (3.1, -d/2 - .05, h/2), parent=None)
    for z in (.03, h - .03): slab(.5, .1, d*.8, .03, .02, matte("#2a2d35"), (3.1, 0, z))
    cyl(.16, .01, black(), (3.1 + w/4, -d/2 - .05, h - .75))
    studio(20, h)
    return shoot(name, w + 7.2, h + .3, 5, .14, 980, hole, below=.1, scale=11., x=.0)


def pen(at, l, r, color):
    """Lápiz pegado al canto, con la punta hacia abajo."""
    m = matte(color, .38)
    root = empty(at)
    prof = [(.001, -l/2 - 1.15), (.05, -l/2 - 1.13), (.07, -l/2 - 1.02), (r*.55, -l/2 - .45), (r*.94, -l/2), (r, -l/2 + .3), (r, l/2 - .25), (r*.92, l/2 - .07), (r*.6, l/2), (.001, l/2)]
    lathe(prof, m, rot=(math.pi/2, 0, 0), parent=root)


def cam_ipad(b):
    x, z = -b.w/2 + 2.05, b.top - 2.05
    b.hump(x, z, 2.75, 2.75, .8, .12, gloss_of(b), .06)
    b.lens(x - .55, z + .1, .68, .12, .14, "#2b2c30", .08).flash(x + .75, z + .75, .22, .12).dot(x + .75, z - .45, .26, .12)

def cam_tab(b):
    for i in range(2): b.lens(-b.w/2 + 1.75, b.top - 1.75 - i*1.85, .66, 0, .13, "#2b2c30", .08)
    b.flash(-b.w/2 + 1.75, b.top - 5.1, .2)
    # Aquí se guarda el lápiz.
    b.hump(-b.w/2 + 1.75, b.top - 12.6, .95, 13.2, .47, .02, gloss("#1d1e21", .12), .01)

def cam_pad(b):
    b.lens(-b.w/2 + 1.5, b.top - 1.5, .55, 0, .1, "#3a3c42", .06).flash(-b.w/2 + 2.75, b.top - 1.5, .18)


def tablet(name, w, h, r, d, shell, bezel, cameras, pencil=None, cam="side", show=.4, dim=0.):
    """Delante, la pantalla; detrás asoma la trasera, como en los móviles."""
    if dim: expose(dim)
    off = w * show
    handset((-off/2 - .4, 9.5), 180 + 13, w, h, d, r, shell, shell, front="none", finish="satin", cameras=cameras, keys="tab", soft=.12)
    x = off/2
    hole = handset((x, 0), 0, w, h, d, r, shell, None, front="none", bezel=bezel, screen_r=max(r - bezel, .15), keys="tab", soft=.12)
    y = -d/2 - .037
    cyl(.12, .004, lens_glass(), (x, y, h - bezel/2) if cam == "top" else (x + w/2 - bezel/2, y, h/2))
    if pencil:
        pen((x + w/2 + .47, 0, h*.55), 14.2, .43, pencil)
    studio(26, h)
    wide = w + off + (1. if pencil else 0)
    return shoot(name, wide, h, 6, .15, 1000, hole, below=.1, scale=9.6, x=.5 if pencil else 0)


def surface_pro(name):
    import laptops
    fabric = mesh_fabric("#2b4a63", 4)
    d = dict(w=28.7, dp=21.2, t=.5, r=.7, shell="#c9ccd1", bezel=(.85, .85, .9), base_scale=1.5, keys="#3a5b76", well=None, kw=26.2, unit=1.8,
             pad=(10.4, 5.6), pad_mat=matte("#35556f", .45), screen_r=.2, lip=False, feet=False, tilt=15, deck=fabric, ink="#c9d6e2", hinge=None)
    return laptops.laptop(name, **d)


TABLETS = {
    "ipad-pro":   lambda n: tablet(n, 17.75, 24.97, 1.25, .51, "#b3b5b9", .78, cam_ipad, "#c6c7ca", dim=-.15),
    "galaxy-tab": lambda n: tablet(n, 18.1, 28.5, .8, .56, "#5a5d64", .72, cam_tab, "#232427"),
    "tablet":     lambda n: tablet(n, 17.95, 24.86, 1.15, .7, "#6f93c9", 1., cam_pad),
    "surface-pro": surface_pro,
}
NAMES = [*PHONES, "galaxy-fold", *TABLETS]


def build(name):
    reset(10, 10)
    if name in PHONES:
        return pair(name, **PHONES[name])
    return fold(name) if name == "galaxy-fold" else TABLETS[name](name)
