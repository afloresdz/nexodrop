"""Cascos de diadema y auriculares con su estuche. Cada modelo tiene su propia construcción."""
from studio import *


def turn(made, yaw, z=.05):
    """Gira de golpe todo lo creado desde `made`."""
    root = empty((0, 0, 0), (0, 0, math.radians(yaw)))
    for o in set(bpy.data.objects) - made - {root}:
        if o.parent is None:
            o.parent = root
    root.location.z = z
    return root


# ——— Diadema ———

class Cup:
    """Una copa. En su sistema, -Y sale hacia fuera, Z sube y X·`f` va hacia la cara de quien los lleva."""
    def __init__(self, s, x, z, tilt, toe=0.):
        self.s, self.f = s, -s
        self.o = empty((s*x, 0, z), (0, math.radians(s*tilt), math.radians(s*toe)))
        self.e = empty((0, 0, 0), (0, 0, s*math.pi/2)); self.e.parent = self.o
        bpy.context.view_layer.update()

    def at(self, x, out, z):
        """De la copa al mundo."""
        return self.e.matrix_world @ Vector((x, -out, z))


def pad(c, w, h, r, m, y=1.35, thick=2., depth=2.3, cloth="#0c0c0d"):
    """Almohadilla con su hueco y la tela del altavoz al fondo."""
    cushion(w, h, r, y, thick, depth, m, c.e)
    slab(w - thick*1.5, h - thick*1.5, .1, max(r - thick*.75, .3), 0, mesh_fabric(cloth, 9), (0, y + depth*.08, 0), parent=c.e)


def band_path(z, half, top, ends):
    """Arco en U: sale de cada copa, se abre un poco y cierra arriba. `ends` son los dos arranques."""
    a, b = ends
    zc = z + (top - z) * .22
    side = [(half * math.cos(math.radians(t)), zc + (top - zc) * math.sin(math.radians(t))) for t in (4, 26, 48, 69)]
    left = [(-x, 0, y) for x, y in side] + [(0, 0, top)]
    right = [(x, 0, y) for x, y in side[::-1]]
    return [tuple(a), *left, *right, tuple(b)]


def part(path, a, b, n=80):
    """Tramo de un camino ya suavizado, de `a` a `b` (0–1)."""
    p = smooth_path(path, n)
    return p[int(a*n):int(b*n) + 1:4] + [p[int(b*n)]]


def shift(points, d):
    """Desplaza el arco hacia dentro."""
    c = Vector((0, 0, min(p[2] for p in points)))
    return [Vector(p) - (Vector(p) - c).normalized() * d for p in points]


def hump(t, low, high, k=1.):
    """De `low` en los extremos a `high` arriba."""
    u = min(1., (1 - abs(2*t - 1)) * k)
    u = u*u*(3 - 2*u)
    return low + (high - low)*u


def fork(c, w, h, m, size=(.95, .42), y=-1., top=1.5, spread=.42):
    """Horquilla que abraza la copa y la sujeta por los lados."""
    x = w/2 + spread
    pts = [(-x, y, -.3), (-x, y, h*.16), (-x*.82, y, h*.42), (-x*.42, y, h/2 + top*.62), (0, y, h/2 + top*.8), (x*.42, y, h/2 + top*.62), (x*.82, y, h*.42), (x, y, h*.16), (x, y, -.3)]
    sweep(pts, size, m, k=3., parent=c.e)
    for s in (-1, 1):
        cyl(size[0]*.62, .5, m, (s*(x - .12), y, -.3), (0, math.pi/2, 0), c.e, .1)


def finish(name, made, w=18.4, h=20.4, yaw=-34, x=0.):
    turn(made, yaw)
    studio(20, h * .94)
    return shoot(name, w, h, 8, .14, 800, below=.1, scale=8.8, x=x)


def airpods_max(name, color="#d9dbde", cloth="#d3d4d6", frame="#e9e9ea"):
    """Copas de aluminio, dos varillas de acero y una malla tensada entre ellas."""
    if name == "airpods-max": expose(-.3)
    made = set(bpy.data.objects)
    shell, knit, steel, soft = alu(color, .3), mesh_fabric(cloth, 11), alu("#dcdee1", .12), matte(frame, .5)
    cz, ends = 4.75, []
    for s in (-1, 1):
        c = Cup(s, 6.0, cz, 17)
        pillow(6.9, 8.7, 3.1, -2.75, .15, shell, (1.35, 1.7), (.3, .3), c.e, 12)
        slab(6.5, 8.3, .3, 2.9, .05, matte("#1a1a1c"), (0, .2, 0), parent=c.e)
        pad(c, 6.9, 8.7, 3.1, knit, 1.45, 2.0, 2.3, "#2a2a2c")
        # Corona y botón, en el canto de arriba.
        if s > 0:
            cyl(.44, .62, alu(color, .2), (c.f*1.9, -1.35, 4.05), (0, 0, 0), c.e, .07)
            for i in range(24):
                a = math.tau*i/24
                slab(.035, .4, .03, .01, 0, matte("#77797e"), (c.f*1.9 + math.cos(a)*.445, -1.35 + math.sin(a)*.445, 4.16), (0, 0, a + math.pi/2), c.e)
        slab(1.5, .5, .12, .24, .04, alu(color, .2), (-c.f*1.5, -1.35, 4.32), (-math.pi/2, 0, 0), c.e)
        cyl(.5, .3, alu("#c9cbcf", .2), (0, -1.2, 4.35), (0, 0, 0), c.e, .08)
        cyl(.27, 2.4, steel, (0, -1.2, 5.4), (0, 0, 0), c.e)
        ends.append(c.at(0, 1.2, 6.2))
    path = band_path(cz + 6.2, 8.15, 19.3, ends)
    for k in (-1, 1):
        rail = [(p[0], k * hump(i / 60, .1, 1.75, 5.), p[2]) for i, p in enumerate(smooth_path(path, 60))][::3]
        sweep(rail, (.56, .56), soft, k=2, seg=18, n=90)
    for s in (0, 1):
        p = part(path, .0 if s == 0 else .94, .06 if s == 0 else 1.)
        sweep(p, (.78, .78), soft, k=2, seg=20, n=20)
    # La malla nace en las varillas y cuelga un poco entre ellas.
    under = [Vector(p) - Vector((0, 0, .75*math.sin(math.pi*i/19)**.8)) for i, p in enumerate(smooth_path(part(path, .1, .9), 19))]
    sweep(under, lambda t: (3.42, .14), mesh_fabric(cloth, 11), k=6)
    return finish(name, made)


def sony(name, shell, pads, inner, accent="#c08457"):
    """Copas ovaladas y lisas, brazo fino que entra en la diadema y ni un tornillo a la vista."""
    made = set(bpy.data.objects)
    skin, soft = matte(shell, .5), matte(pads, .55)
    cz, ends = 4.7, []
    for s in (-1, 1):
        c = Cup(s, 6.1, cz, 13, 4)
        pillow(6.7, 8.3, 3.3, -2.45, .1, skin, (2.3, 1.15), (.35, .35), c.e, 12)
        slab(6.45, 8.05, .22, 3.2, .04, matte("#0b0b0c"), (0, .12, 0), parent=c.e)
        pad(c, 6.9, 8.5, 3.4, soft, 1.35, 2.15, 2.2)
        # Micrófonos con su aro de cobre y el botón, en el canto.
        slab(.9, .26, .1, .13, .03, alu(accent, .25), (c.f*3.32, -1.15, .8), (0, math.pi/2, math.pi/2), c.e)
        neck = [(0, -1.05, 3.7), (0, -1.05, 4.5), (0, -1., 5.4), (0, -.9, 6.4)]
        sweep(neck, lambda t: (1.75 - 1.0*min(1, t*1.5), 1.35 - .62*min(1, t*1.5)), skin, k=2.2, parent=c.e, seg=28)
        ends.append(c.at(0, .9, 6.2))
    path = band_path(cz + 6.2, 8.0, 19.1, ends)
    sweep(path, (.78, .74), skin, k=2, seg=20)
    sweep(part(path, .13, .87), lambda t: (hump(t, 1.5, 2.9, 3.4), hump(t, .85, 1.15, 4)), skin, k=2.6)
    sweep(shift(part(path, .17, .83), .42), lambda t: (hump(t, 1.4, 2.75, 3.4), hump(t, .7, 1.15, 4)), matte(inner, .75), k=2.4)
    return finish(name, made)


def bose(name):
    """Brazo metálico que baja por fuera hasta el centro de la copa."""
    made = set(bpy.data.objects)
    skin, metal = matte("#1f1f21", .46), alu("#8f9298", .3)
    cz, ends = 4.6, []
    for s in (-1, 1):
        c = Cup(s, 6.0, cz, 12, 3)
        pillow(6.4, 8.0, 3.1, -1.9, .1, skin, (.9, .9), (.3, .3), c.e, 10)
        slab(5.6, 7.2, .1, 2.75, .04, gloss("#2a2b2e", .2), (0, -1.92, 0), parent=c.e, seg=4)
        slab(6.3, 7.9, .2, 3.1, .04, matte("#0a0a0b"), (0, .15, 0), parent=c.e)
        pad(c, 6.7, 8.3, 3.25, matte("#161617", .6), 1.3, 2.2, 2.2)
        arm = [(0, -2.12, -.9), (0, -2.35, .8), (0, -2.35, 2.9), (0, -1.9, 4.6), (0, -1.4, 6.2)]
        sweep(arm, lambda t: (2.15 - .5*t, .46), metal, side=(1, 0, 0), k=4, parent=c.e)
        cyl(.55, .4, alu("#c3c6cb", .2), (0, -2.42, .1), parent=c.e, bevel=.04)
        ends.append(c.at(0, 1.4, 6.1))
    path = band_path(cz + 6.1, 8.05, 19.2, ends)
    sweep(part(path, 0, .14), (1.7, .46), metal, k=4, n=20); sweep(part(path, .86, 1), (1.7, .46), metal, k=4, n=20)
    sweep(part(path, .1, .9), lambda t: (hump(t, 2.3, 3.3, 4), hump(t, .8, .95, 4)), skin, k=3)
    sweep(shift(part(path, .15, .85), .55), lambda t: (hump(t, 1.9, 3.2, 3.4), hump(t, .8, 1.5, 3.5)), matte("#141415", .8), k=2.3)
    return finish(name, made)


def beats(name):
    """La diadema sigue de una pieza por encima de la copa, sin bisagras a la vista."""
    made = set(bpy.data.objects)
    red, soft = matte("#b20f1c", .42), matte("#19191a", .6)
    cz, ends = 4.6, []
    for s in (-1, 1):
        c = Cup(s, 6.0, cz, 15, 2)
        pillow(6.1, 7.9, 3., -2.05, .1, red, (1.5, 1.1), (.3, .3), c.e, 12)
        slab(6., 7.8, .24, 2.95, .04, matte("#0a0a0b"), (0, .15, 0), parent=c.e)
        pad(c, 6.5, 8.2, 3.2, soft, 1.3, 2.2, 2.2)
        # La carcasa que baja desde la diadema y se ensancha sobre la copa.
        arm = [(0, -2.0, -2.6), (0, -2.3, -1.1), (0, -2.38, 1.), (0, -2.05, 3.2), (0, -1.55, 4.9), (0, -1.25, 6.3)]
        sweep(arm, lambda t: (4.3*(1 - t)**.7*.62 + 2.3, .62), red, side=(1, 0, 0), k=2.6, parent=c.e, seg=44)
        cyl(1.02, .5, alu("#e4e5e7", .2), (0, -2.54, .5), parent=c.e, bevel=.04)
        cyl(.92, .5, gloss("#c21524", .2), (0, -2.56, .5), parent=c.e, bevel=.03)
        ends.append(c.at(0, 1.25, 6.2))
    path = band_path(cz + 6.2, 8.1, 19.2, ends)
    sweep(path, lambda t: (hump(t, 2.3, 2.75, 3), .72), red, k=3.2, n=90)
    sweep(shift(part(path, .2, .8), .5), lambda t: (hump(t, 1.8, 2.7, 3.4), hump(t, .5, .95, 4)), soft, k=2.6)
    return finish(name, made)


def sennheiser(name):
    """Diadema de tela, brazo corto y copas planas de borde marcado."""
    made = set(bpy.data.objects)
    skin, dark = matte("#232324", .5), alu("#3a3b3e", .35)
    cz, ends = 4.6, []
    for s in (-1, 1):
        c = Cup(s, 6.05, cz, 11, 3)
        pillow(6.7, 8.1, 3.2, -2.3, .1, skin, (.45, .45), (.3, .3), c.e, 8)
        plate(outline(6.05, 7.45, 2.95, 16, 2.1), .1, alu("#a97f5b", .25), (0, -2.31, 0), parent=c.e, holes=[outline(5.93, 7.33, 2.9, 16, 2.1)], bevel=.02)
        slab(6.5, 7.9, .24, 3.1, .04, matte("#0a0a0b"), (0, .15, 0), parent=c.e)
        pad(c, 6.8, 8.2, 3.3, matte("#1a1a1b", .55), 1.35, 2.1, 2.3)
        sweep([(0, -1.2, 3.4), (0, -1.2, 4.6), (0, -1.1, 6.4)], (1.15, .62), dark, side=(1, 0, 0), k=3.4, parent=c.e)
        ends.append(c.at(0, 1.1, 6.2))
    path = band_path(cz + 6.2, 7.95, 19., ends)
    sweep(part(path, 0, .16), (1.15, .62), dark, k=3.4, n=20); sweep(part(path, .84, 1), (1.15, .62), dark, k=3.4, n=20)
    sweep(part(path, .1, .9), lambda t: (hump(t, 2.1, 3.3, 3.4), hump(t, .95, 1.15, 4)), mesh_fabric("#5b5c5f", 13), k=2.8)
    sweep(shift(part(path, .16, .84), .5), lambda t: (hump(t, 1.8, 3.1, 3.4), hump(t, .8, 1.3, 4)), matte("#262627", .8), k=2.4)
    return finish(name, made)


def marshall(name):
    """Pequeños, cuadrados, de vinilo con grano, con varillas y mando de latón."""
    made = set(bpy.data.objects)
    vinyl, brass, wire = leather("#1c1c1d"), alu("#c99c4e", .22), alu("#2b2b2d", .3)
    cz, ends = 4.4, []
    for s in (-1, 1):
        c = Cup(s, 6.35, cz, 12, 3)
        pillow(6.1, 6.3, 1.45, -1.55, .1, vinyl, (.4, .4), (.25, .25), c.e, 8, 10)
        plate(outline(5.3, 5.5, 1.15, 10), .1, matte("#0d0d0e"), (0, -1.56, 0), parent=c.e, holes=[outline(5.16, 5.36, 1.1, 10)], bevel=.02)
        pad(c, 6.3, 6.5, 1.9, matte("#1a1a1b", .5), 1.0, 2.3, 1.9)
        if s > 0:
            cyl(.62, .42, brass, (c.f*1.9, -1.72, -1.95), parent=c.e, bevel=.08)
            cyl(.42, .1, alu("#e2bd78", .15), (c.f*1.9, -1.98, -1.95), parent=c.e, bevel=.03)
        # Dos varillas que bajan del bloque de la diadema a los lados de la copa.
        for k in (-1, 1):
            sweep([(k*.42, -.75, 6.6), (k*.5, -.8, 5.2), (k*1.4, -.85, 4.1), (k*3.0, -.85, 3.0), (k*3.32, -.85, 1.6), (k*3.32, -.85, .1)], (.3, .3), wire, k=2, parent=c.e, seg=14)
            cyl(.34, .5, brass, (k*3.24, -.85, 0), (0, math.pi/2, 0), c.e, .06)
        slab(1.7, 1.15, .95, .2, .1, brass, (0, -.75, 6.1), parent=c.e, seg=4)
        ends.append(c.at(0, .75, 6.6))
    path = band_path(cz + 6.6, 8.0, 18.7, ends)
    sweep(path, lambda t: (hump(t, 2.2, 3.1, 4), hump(t, .7, 1.05, 4)), leather("#1c1c1d"), k=3)
    sweep(shift(part(path, .13, .87), .5), lambda t: (hump(t, 1.9, 2.9, 3.4), hump(t, .6, 1.2, 4)), matte("#151516", .8), k=2.4)
    for k in (-1, 1):
        sweep([(p[0], k*1.32, p[2]) for p in shift(part(path, .2, .8), -.47)], (.07, .07), alu("#c99c4e", .4), k=2, seg=8)
    return finish(name, made, h=20.)


def jbl(name):
    """Plástico mate de color, copas redondeadas y horquilla por fuera."""
    made = set(bpy.data.objects)
    blue, deep = matte("#1d4bc4", .45), matte("#122f86", .6)
    cz, ends = 4.5, []
    for s in (-1, 1):
        c = Cup(s, 6.1, cz, 12, 3)
        pillow(6.2, 7.5, 3., -1.8, .1, blue, (1.1, .8), (.3, .3), c.e, 10)
        slab(6.1, 7.4, .24, 2.95, .04, matte("#0b1c50"), (0, .15, 0), parent=c.e)
        pad(c, 6.5, 7.8, 3.15, deep, 1.3, 2.1, 2.1)
        arm = [(0, -1.75, -1.7), (0, -2.02, -.4), (0, -2.05, 1.4), (0, -1.8, 3.4), (0, -1.4, 4.9), (0, -1.2, 6.3)]
        sweep(arm, lambda t: (2.7 - .95*min(1, t*1.5), .5), matte("#2457d8", .4), side=(1, 0, 0), k=2.8, parent=c.e)
        cyl(.2, .5, alu("#b9c0d0", .25), (0, -1.45, 4.95), (0, math.pi/2, 0), c.e)
        ends.append(c.at(0, 1.2, 6.2))
    path = band_path(cz + 6.2, 7.95, 18.9, ends)
    sweep(path, lambda t: (hump(t, 1.75, 2.5, 4), hump(t, .5, .8, 4)), blue, k=3)
    sweep(shift(part(path, .2, .8), .5), lambda t: (hump(t, 1.4, 2.3, 3.4), hump(t, .5, 1., 4)), deep, k=2.4)
    return finish(name, made)


def gaming(name):
    """Arco de aluminio, cinta que se adapta a la cabeza, copas grandes con luz y micrófono."""
    made = set(bpy.data.objects)
    skin, metal = matte("#1b1b1c", .48), alu("#3b3c40", .32)
    cz, ends = 5.0, []
    for s in (-1, 1):
        c = Cup(s, 6.5, cz, 9, 4)
        w, h = 7.4, 9.2
        pillow(w, h, 3.5, -2.2, .1, skin, (.8, .8), (.35, .35), c.e, 10)
        plate(outline(5.5, 7.3, 2.7, 18, 2.1), .14, glow("#22e0ff", 5), (0, -2.27, 0), parent=c.e, holes=[outline(5.16, 6.96, 2.55, 18, 2.1)], bevel=.03)
        slab(5.1, 6.9, .1, 2.5, .02, perforated("#26262a", .42, .26), (0, -2.23, 0), parent=c.e)
        slab(7.2, 9., .26, 3.4, .04, matte("#0a0a0b"), (0, .15, 0), parent=c.e)
        pad(c, 7.5, 9.3, 3.6, mesh_fabric("#1d1d1f", 8), 1.45, 2.3, 2.5)
        fork(c, w, h, metal, (1., .5), -.95, 1.3)
        ends.append(c.at(0, .95, h/2 + 1.1))
        if s < 0:
            m = matte("#121213", .5)
            cyl(.75, .5, m, (c.f*2.4, -1.5, -2.4), parent=c.e, bevel=.1)
            a = c.at(c.f*2.4, 1.6, -2.4)
            sweep([a, a + Vector((.1, -2.4, -.7)), a + Vector((1.2, -5.0, -1.2)), a + Vector((3.2, -6.4, -1.2)), a + Vector((4.8, -6.9, -1.))], (.36, .36), m, k=2, seg=14, side=(0, 0, 1))
            tip = empty(a + Vector((5.3, -7.0, -.95)), (0, 0, math.radians(-14)))
            pillow(2.3, 1.15, .55, -.5, .5, mesh_fabric("#161617", 10), (.3, .3), (.3, .3), tip)
    path = band_path(cz + 5.8, 8.9, 20.6, ends)
    sweep(path, lambda t: (hump(t, 1.2, 2.1, 4), .42), metal, k=4)
    inner = [Vector(p) - Vector((0, 0, .35 + 1.5*math.sin(math.pi*i/19))) for i, p in enumerate(smooth_path(part(path, .16, .84), 19))]
    sweep(inner, lambda t: (hump(t, 1.4, 3.4, 3), .34), mesh_fabric("#232325", 9), k=4)
    return finish(name, made, w=20.6, h=21.6)


def nothing_over(name):
    """Bloques transparentes de esquinas redondas con la mecánica a la vista."""
    expose(-.4)
    made = set(bpy.data.objects)
    metal, white = alu("#c6c8cc", .3), matte("#e6e6e7", .45)
    cz, ends = 4.7, []
    for s in (-1, 1):
        c = Cup(s, 6.2, cz, 10, 3)
        pillow(7.1, 8.5, 1.7, -1.1, .1, metal, (.25, .25), (.25, .25), c.e, 8, 12)
        slab(6.7, 8.1, .06, 1.6, .01, matte("#b8babf", .5), (0, -1.12, 0), parent=c.e)
        # Cápsula central y piezas a los lados, bajo la tapa transparente.
        pillow(4.5, 6.5, 2.2, -2.15, -1.1, alu("#dddfe2", .26), (.5, .5), (.05, .05), c.e, 10)
        slab(3.2, 5.2, .06, 1.55, .02, matte("#c9cbd0", .4), (0, -2.17, 0), parent=c.e)
        for x, z, w, h, t in ((-2.75, 2.9, .9, 1.5, "#4a4b4f"), (2.75, -2.9, .9, 1.5, "#4a4b4f"), (-2.7, -3.1, .8, .8, "#8b8d92"), (2.75, .2, .5, 2.2, "#73757a")):
            slab(w, h, .3, .2, .06, matte(t, .45), (x, -1.25, z), parent=c.e)
        cyl(.3, .3, matte("#e2202c", .4), (c.f*2.75, -1.3, 3.3), parent=c.e, bevel=.05)
        for x in (-3., 3.):
            for z in (-3.7, 3.7): cyl(.13, .2, alu("#7b7d82"), (x, -1.2, z), parent=c.e)
        pillow(7.1, 8.5, 1.7, -2.55, -1.08, clear("#eef1f5", .16), (.35, .35), (.02, .02), c.e, 8, 12)
        plate(outline(7.1, 8.5, 1.7, 14), .1, clear("#ffffff", .5), (0, -1.12, 0), parent=c.e, holes=[outline(6.86, 8.26, 1.6, 14)], bevel=.02)
        pad(c, 7., 8.4, 2.1, white, 1.35, 2.2, 2.2, "#2a2a2c")
        cyl(.34, 3., alu("#d3d5d9", .16), (0, -.7, 5.3), (0, 0, 0), c.e)
        slab(1.5, .9, 1.1, .3, .12, white, (0, -.7, 4.45), parent=c.e)
        ends.append(c.at(0, .7, 6.3))
    path = band_path(cz + 6.3, 8.0, 19.3, ends)
    sweep(path, lambda t: (hump(t, 1.2, 2.9, 4.4), hump(t, .8, 1.1, 5)), white, k=3)
    sweep(shift(part(path, .16, .84), .5), lambda t: (hump(t, 1.6, 2.7, 3.4), hump(t, .6, 1.1, 4)), matte("#cfd0d2", .8), k=2.4)
    return finish(name, made)


def plain(name):
    """Los de siempre: horquilla, copa ovalada y almohadilla negra."""
    made = set(bpy.data.objects)
    skin, dark, soft = matte("#626469", .45), alu("#8d9096", .32), matte("#1c1c1d", .6)
    cz, ends = 4.7, []
    for s in (-1, 1):
        c = Cup(s, 6.1, cz, 11, 3)
        pillow(6.3, 7.9, 3.05, -1.95, .1, skin, (1.1, .75), (.3, .3), c.e, 10)
        plate(circle(1.5), .08, alu("#b9bcc1", .25), (0, -1.96, 0), parent=c.e, holes=[circle(1.42)], bevel=.02)
        slab(6.1, 7.7, .24, 2.95, .04, matte("#0a0a0b"), (0, .15, 0), parent=c.e)
        pad(c, 6.6, 8.2, 3.2, soft, 1.3, 2.1, 2.2)
        fork(c, 6.3, 7.9, dark, (.85, .4), -.85, 1.2)
        ends.append(c.at(0, .85, 5.05))
    path = band_path(cz + 5.4, 8.0, 19., ends)
    sweep(path, lambda t: (hump(t, 1.2, 2.7, 4), hump(t, .55, .85, 5)), skin, k=3)
    sweep(shift(part(path, .17, .83), .5), lambda t: (hump(t, 1.5, 2.6, 3.4), hump(t, .6, 1.2, 4)), soft, k=2.4)
    return finish(name, made)


OVER = {
    "airpods-max": airpods_max,
    "airpods-max-noche": lambda n: airpods_max(n, "#454c59", "#20242d", "#22262f"),
    "sony-xm": lambda n: sony(n, "#262628", "#1b1b1c", "#161617"),
    "sony-xm-plata": lambda n: sony(n, "#d6d1c9", "#c6c0b7", "#bdb7ae"),
    "bose-qc": bose,
    "beats": beats,
    "sennheiser": sennheiser,
    "marshall": marshall,
    "jbl": jbl,
    "headset-gaming": gaming,
    "headphones": plain,
    "nothing-headphone": nothing_over,
}

from buds import BUDS, buds

NAMES = [*OVER, *BUDS]


def build(name):
    reset(10, 10)
    return OVER[name](name) if name in OVER else buds(name)
