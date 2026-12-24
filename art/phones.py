"""Móviles y tabletas. De frente todos se parecen, así que detrás asoma la trasera, con sus cámaras."""
from studio import *


class Back:
    """Dibuja sobre la trasera. `u` va hacia la derecha tal como se ve por detrás; `z`, hacia arriba."""
    def __init__(self, root, w, h, d, m):
        self.root, self.w, self.h, self.y, self.m = root, w, h, d/2, m

    def plate(self, u, z, w, h, r, m=None, up=.16, bevel=.06):
        slab(w, h, up*2, r, bevel, m or self.m, (-u, self.y, z), parent=self.root, seg=5)
        return self

    def lens(self, u, z, r, up=.2, ring="#c9ccd1", glass=None):
        y = self.y + up
        cyl(r, .22, alu(ring, .22), (-u, y, z), parent=self.root, bevel=.04)
        cyl(r*.86, .03, black(), (-u, y + .115, z), parent=self.root)
        cyl(r*.5, .03, mat("lente", (.004, .008, .03), .05, 0., Coat_Weight=1.), (-u, y + .135, z), parent=self.root)
        cyl(r*.2, .03, mat("iris", (.05, .08, .2), .1, 0., Coat_Weight=1.), (-u - r*.1, y + .15, z + r*.1), parent=self.root)
        return self

    def flash(self, u, z, r=.24, up=.18):
        cyl(r, .06, mat("flash", rgb("#fff3d6"), .3), (-u, self.y + up, z), parent=self.root)
        return self

    def dot(self, u, z, r=.1, up=.18):
        cyl(r, .06, matte("#0a0a0b"), (-u, self.y + up, z), parent=self.root)
        return self


def handset(at, yaw, w, h, d, r, frame, back, front="island", bezel=.2, screen_r=None, cameras=None, metal=True, chin=0., glass_back=True):
    """Un móvil en pie. Devuelve el contorno de su pantalla."""
    root = empty((at[0], at[1], h/2 + .001), (0, 0, math.radians(yaw)))
    rim = alu(frame, .28) if metal else matte(frame, .5)
    slab(w, h, d, r, .16, rim, parent=root, seg=8)
    if back:
        m = back if not isinstance(back, str) else (gloss(back, .3) if glass_back else matte(back, .5))
        slab(w - .14, h - .14, .06, r - .07, .025, m, (0, d/2 + .005, 0), parent=root)
        if cameras:
            cameras(Back(root, w, h, d, m))
    slab(w - .10, h - .10, .06, r - .05, .025, black(), (0, -d/2 - .005, 0), parent=root)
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
        cyl(.12, .004, lens_glass(), (.75, y - .006, zt - .26), parent=root)
    elif front == "home":
        cyl(.55, .02, alu("#8b8d92"), (0, y, -h/2 + low/2), parent=root); cyl(.49, .03, black(), (0, y, -h/2 + low/2), parent=root)
        slab(1.1, .12, .01, .05, 0, matte("#26272a"), (0, y, h/2 - top/2), parent=root)
    elif front == "hole":
        cyl(.18, .004, black(), (0, y - .003, zt - .42), parent=root); cyl(.09, .004, lens_glass(), (0, y - .006, zt - .42), parent=root)
    elif front == "bars":
        cyl(.13, .01, lens_glass(), (w*.3, y, h/2 - top/2), parent=root)
    for z, l in ((h*.17, 1.6), (h*.04, .95)):
        slab(.09, l, .22, .04, .03, rim, (w/2 + .02, 0, z), parent=root)
    return hole


def pair(name, w=7.2, h=15.2, d=.82, r=1.1, frame="#c9ccd1", back="#8d949e", cameras=None, show=.62, back_yaw=0., **kw):
    """Delante, el frontal; detrás y a la izquierda, la trasera."""
    off = w * show
    handset((-off/2, 4.2), 180 + back_yaw, w, h, d, r, frame, back, cameras=cameras, **kw)
    hole = handset((off/2, 0), 0, w, h, d, r, frame, None, **kw)
    studio(15, h)
    return shoot(name, w + off, h + .3, 5, .24, 760, hole, below=.1, scale=12.6)


# ——— Cámaras de cada familia; `b` es la trasera ———

def cam_pro(b):
    b.plate(-1.62, b.h/2 - 2.12, 3.75, 3.75, 1.05)
    for u, z in ((-2.45, 1.32), (-2.45, 2.98), (-.95, 2.15)): b.lens(u, b.h/2 - z, .78, .3)
    b.flash(-.85, b.h/2 - .95, .24, .19).dot(-.85, b.h/2 - 3.35, .24, .19)

def cam_17pro(b):
    b.plate(0, b.h/2 - 2.2, b.w - .3, 3.95, 1.25, alu("#d9773a", .4))
    for u, z in ((-2.35, 1.32), (-2.35, 3.0), (-.85, 2.16)): b.lens(u, b.h/2 - z, .8, .3, "#e6925c")
    b.flash(2.4, b.h/2 - 1.3, .26, .19).dot(2.4, b.h/2 - 3., .24, .19).dot(2.4, b.h/2 - 2.15, .09, .19)
    # La ventana de cristal de la mitad inferior.
    b.plate(0, -1.75, b.w - 1.1, b.h - 5.8, .9, matte("#e2925c", .5), .07, .02)

def cam_16(b):
    b.plate(-2.25, b.h/2 - 2.35, 1.9, 3.75, .95)
    for z in (1.4, 3.25): b.lens(-2.25, b.h/2 - z, .76, .3)
    b.flash(-.75, b.h/2 - 2.35, .24, .05)

def cam_diag(b):
    b.plate(-1.85, b.h/2 - 1.95, 3.3, 3.3, .95)
    b.lens(-2.6, b.h/2 - 1.2, .74, .3).lens(-1.1, b.h/2 - 2.7, .74, .3).flash(-1.1, b.h/2 - 1.2, .22, .19)

def cam_air(b):
    b.plate(0, b.h/2 - 1.45, b.w - .5, 1.9, .95)
    b.lens(-2.4, b.h/2 - 1.45, .74, .28).flash(2.3, b.h/2 - 1.45, .22, .19)

def cam_se(b):
    b.lens(-2.45, b.h/2 - 1.1, .55, .1).flash(-1.45, b.h/2 - 1.1, .2, .05)

def cam_s(b):
    for i in range(3): b.lens(-2.35, b.h/2 - 1.45 - i*1.75, .66, .12, "#3a3c42")
    b.flash(-1.2, b.h/2 - 1.6, .2, .05)

def cam_ultra(b):
    for i in range(3): b.lens(-2.6, b.h/2 - 1.45 - i*1.85, .74, .12, "#55585e")
    for z in (1.5, 3.0): b.lens(-1.05, b.h/2 - z, .46, .08, "#55585e")
    b.flash(-1.05, b.h/2 - 4.1, .2, .05)

def cam_pixel(b):
    b.plate(0, b.h/2 - 2.55, b.w - .75, 1.95, .97, alu("#b9bdb4", .3), .2)
    b.plate(-.55, b.h/2 - 2.55, b.w - 2.35, 1.5, .75, black(), .215, .02)
    for u in (-2.0, -.55, .75): b.lens(u, b.h/2 - 2.55, .5, .2, "#1a1b1e")
    b.flash(2.35, b.h/2 - 2.55, .3, .22)

def cam_visor(b):
    b.plate(0, b.h/2 - 2.5, b.w + .02, 1.95, .1, alu("#6d7075", .3), .18)
    b.plate(-.5, b.h/2 - 2.5, 3.9, 1.35, .67, black(), .195, .02)
    for u in (-1.7, -.5, .7): b.lens(u, b.h/2 - 2.5, .46, .18, "#1a1b1e")
    b.flash(2.3, b.h/2 - 2.5, .24, .2)

def cam_square(b):
    b.plate(-1.75, b.h/2 - 2.0, 3.6, 3.6, 1.0, black(), .16)
    for u in (-2.6, -.9):
        for z in (1.15, 2.85): b.lens(u, b.h/2 - z, .62, .2, "#4b4e55") if (u, z) != (-.9, 1.15) else b.flash(u, b.h/2 - z, .3, .2)

def cam_leica(b):
    z = b.h/2 - 3.35
    cyl(2.95, .4, alu("#c9a24b", .25), (0, b.y + .1, z), parent=b.root, bevel=.08)
    cyl(2.8, .06, black(), (0, b.y + .32, z), parent=b.root)
    for u, v in ((-1.05, 1.05), (1.05, 1.05), (-1.05, -1.05), (1.05, -1.05)): b.lens(u, z + v, .78, .32, "#26272b")

def cam_round(b):
    z = b.h/2 - 2.75
    cyl(2.15, .36, alu("#8f949b", .25), (1.15, b.y + .08, z), parent=b.root, bevel=.08)
    cyl(1.98, .06, black(), (1.15, b.y + .27, z), parent=b.root)
    for u, v in ((-1.95, .75), (-.35, .75), (-1.95, -.8), (-.35, -.8)): b.lens(u, z + v, .55, .28, "#3a3c42")

def cam_nothing(b):
    b.lens(-2.3, b.h/2 - 1.6, .82, .16, "#dadce0").lens(-.55, b.h/2 - 1.6, .82, .16, "#dadce0")
    b.plate(-1.42, b.h/2 - 1.6, 1.75, .5, .2, matte("#2c2d31"), .06)
    g = glow("#ffffff", 3.2)
    # La trasera transparente: tiras de luz y piezas a la vista.
    for a0, a1, r in ((20, 160, 2.15), (200, 250, 2.15), (290, 340, 2.15)):
        pts = [(math.cos(math.radians(a))*r, b.y + .06, math.sin(math.radians(a))*r - .8) for a in range(a0, a1 + 1, 8)]
        o = tube(pts, .085, g); o.parent = b.root
    b.plate(1.9, b.h/2 - 1.6, 1.7, 1.7, .5, matte("#5a5c62"), .04)
    b.plate(0, -5.6, 4.4, 1.5, .4, matte("#54565c"), .04)
    b.plate(0, -.8, 2.5, 2.5, 1.2, matte("#6b6d73"), .035)
    cyl(.16, .06, matte("#e5202b"), (-2.7, b.y + .05, -3.4), parent=b.root)

def cam_moto(b):
    b.plate(-1.75, b.h/2 - 1.95, 3.5, 3.5, .95, None, .14, .1)
    for u in (-2.55, -.95):
        for z in (1.15, 2.75): b.lens(u, b.h/2 - z, .55, .18, "#c59d77") if (u, z) != (-.95, 2.75) else b.flash(u, b.h/2 - z, .25, .16)

def cam_xperia(b):
    b.plate(-2.35, b.h/2 - 2.9, 1.5, 4.6, .6, black(), .13)
    for z in (1.45, 2.85, 4.25): b.lens(-2.35, b.h/2 - z, .52, .15, "#33353a")

def cam_flip(b):
    b.plate(0, b.h/4 - .05, b.w - .35, b.h/2 - .4, .75, black(), .05, .02)
    for z in (1.2, 2.75): b.lens(-2.55, .35 + z - .2, .62, .1, "#9aa0a8")
    b.flash(-1.5, 1.0, .18, .07)
    b.plate(0, 0, b.w + .02, .14, .02, matte("#3a3c42"), .06, 0)

def cam_plain(b):
    b.plate(-2.2, b.h/2 - 2.4, 2.0, 3.7, .9, black(), .12)
    for z in (1.4, 3.2): b.lens(-2.2, b.h/2 - z, .66, .16, "#4b4e55")


PHONES = {
    "iphone-17-pro": dict(w=7.19, h=15.0, d=.87, r=1.35, frame="#d9773a", back="#d9773a", glass_back=False, cameras=cam_17pro, bezel=.17),
    "iphone-pro":    dict(w=7.15, h=14.96, d=.83, r=1.28, frame="#a9a297", back="#b5aea2", cameras=cam_pro, bezel=.17),
    "iphone":        dict(w=7.16, h=14.76, d=.78, r=1.28, frame="#9db7e0", back="#a9c1ea", cameras=cam_16, bezel=.21),
    "iphone-air":    dict(w=7.47, h=15.62, d=.56, r=1.38, frame="#dfe3e8", back="#e9eef3", cameras=cam_air, bezel=.18),
    "iphone-notch":  dict(w=7.15, h=14.67, d=.77, r=1.25, frame="#2c3a4c", back="#22303f", cameras=cam_diag, front="notch", bezel=.26),
    "iphone-se":     dict(w=6.73, h=13.84, d=.73, r=1.0, frame="#b1121f", back="#b1121f", cameras=cam_se, front="home", bezel=.22, screen_r=.04),
    "galaxy-s":      dict(w=7.05, h=14.69, d=.72, r=.95, frame="#a9bccd", back="#b6cadb", cameras=cam_s, front="hole", bezel=.17),
    "galaxy-ultra":  dict(w=7.76, h=16.28, d=.82, r=.62, frame="#7d7f85", back="#5d6067", cameras=cam_ultra, front="hole", bezel=.16),
    "galaxy-flip":   dict(w=7.52, h=16.69, d=.65, r=.85, frame="#2b4fa8", back="#2f58bd", cameras=cam_flip, front="hole", bezel=.18),
    "pixel":         dict(w=7.2, h=15.28, d=.85, r=1.25, frame="#c4c8bd", back="#dfe3d6", cameras=cam_pixel, front="hole", bezel=.2, show=.7),
    "pixel-visor":   dict(w=7.08, h=15.05, d=.89, r=1.0, frame="#6d7075", back="#4a4c50", cameras=cam_visor, front="hole", bezel=.24, show=.7),
    "xiaomi":        dict(w=7.15, h=15.29, d=.82, r=1.05, frame="#2a2c30", back="#26332d", cameras=cam_square, front="hole", bezel=.16),
    "xiaomi-ultra":  dict(w=7.53, h=16.14, d=.92, r=1.0, frame="#b9bcc2", back="#1b1c1f", glass_back=False, cameras=cam_leica, front="hole", bezel=.17, show=.74),
    "oneplus":       dict(w=7.43, h=16.43, d=.92, r=1.05, frame="#3f5a4c", back="#2e4a3d", cameras=cam_round, front="hole", bezel=.17, show=.7),
    "nothing":       dict(w=7.63, h=16.2, d=.86, r=1.2, frame="#d7d9dd", back="#e6e7ea", cameras=cam_nothing, front="hole", bezel=.24, show=.72),
    "motorola":      dict(w=7.24, h=16.0, d=.81, r=1.1, frame="#8c5a6b", back="#9c4460", glass_back=False, cameras=cam_moto, front="hole", bezel=.17),
    "xperia":        dict(w=7.0, h=16.4, d=.82, r=.55, frame="#3b4a42", back="#33433b", glass_back=False, cameras=cam_xperia, front="bars", bezel=.2, screen_r=.06),
    "phone-ios":     dict(w=7.16, h=14.96, d=.8, r=1.28, frame="#c9ccd1", back="#e3e5e8", cameras=cam_16, bezel=.19),
    "phone-android": dict(w=7.2, h=15.6, d=.82, r=1.02, frame="#5a5e66", back="#3b3f47", cameras=cam_plain, front="hole", bezel=.19),
}


def fold(name):
    """Plegable abierto como un libro, con el pliegue insinuado."""
    w, h, d, r = 14.32, 15.84, .5, .8
    hole = handset((3.1, 0), 0, w, h, d, r, "#3f4249", None, front="none", bezel=.3, screen_r=.5)
    crease = clear("#000000", .07, .3)
    slab(.34, h - .8, .004, .02, 0, crease, (3.1, -d/2 - .05, h/2), parent=None)
    cyl(.16, .01, black(), (3.1 + w/4, -d/2 - .05, h - .75))
    handset((-w/2 - .2, 5.), 180, 7.2, h, 1.0, r, "#3f4249", "#2c2f36", front="none", cameras=lambda b: cam_s(b))
    studio(20, h)
    return shoot(name, w + 6.2, h + .3, 5, .16, 980, hole, below=.1, scale=11., x=.55)


def pen(at, l, r, color, tilt=0.):
    m = gloss(color, .3)
    root = empty(at, (0, math.radians(tilt), 0))
    cyl(r, l, m, (0, 0, 0), (0, 0, 0), root, bevel=.06)
    bpy.ops.mesh.primitive_cone_add(radius1=r*.95, radius2=.06, depth=1.1, vertices=48, location=(0, 0, -l/2 - .54), rotation=(math.pi, 0, 0))
    o = bpy.context.object; o.data.materials.append(m); o.parent = root
    for p in o.data.polygons: p.use_smooth = True


def tablet(name, w, h, r, d, shell, bezel, pencil=None, metal=True, cam="top"):
    root = empty((0, 0, h/2 + .001))
    slab(w, h, d, r, .13, alu(shell) if metal else matte(shell), parent=root, seg=8)
    slab(w - .12, h - .12, .06, r - .06, .025, black(), (0, -d/2 - .005, 0), parent=root)
    y = -d/2 - .037
    hole = screen(w - bezel*2, h - bezel*2, max(r - bezel, .15), (0, y, 0), root, .2)
    cyl(.12, .004, lens_glass(), (0, y, h/2 - bezel/2) if cam == "top" else (w/2 - bezel/2, y, 0), parent=root)
    if pencil:
        pen((w/2 + .52, 0, h*.52), 14.5, .42, pencil)
    studio(24, h)
    return shoot(name, w + (1.2 if pencil else 0), h, 6, .2, 900, hole, below=.1, scale=9.6, x=.5 if pencil else 0)


def surface_pro(name):
    import laptops
    fabric = mesh_fabric("#2b4a63", 4)
    d = dict(w=28.7, dp=21.2, t=.5, r=.7, shell="#c9ccd1", bezel=(.85, .85, .9), base_scale=1.5, keys="#3a5b76", well=None, kw=26.2, unit=1.8,
             pad=(10.4, 5.6), pad_mat=matte("#35556f", .45), screen_r=.2, lip=False, feet=False, tilt=20, deck=fabric)
    return laptops.laptop(name, **d)


TABLETS = {
    "ipad-pro":   lambda n: tablet(n, 17.75, 24.97, 1.25, .51, "#c7c9cd", .78, "#dcdde1", cam="side"),
    "galaxy-tab": lambda n: tablet(n, 18.1, 28.5, .8, .56, "#4a4d54", .72, "#1f2125", cam="side"),
    "tablet":     lambda n: tablet(n, 17.4, 25.4, 1.1, .7, "#8f949c", .95),
    "surface-pro": surface_pro,
}
NAMES = [*PHONES, "galaxy-fold", *TABLETS]


def build(name):
    reset(10, 10)
    if name in PHONES:
        return pair(name, **PHONES[name])
    return fold(name) if name == "galaxy-fold" else TABLETS[name](name)
