"""Sobremesas: todo en uno, compactos, consolas y torres inspiradas en las cajas modernas."""
from studio import *


def display(w=54, h=31.8, up=9.5, d=1.6, r=.6, shell="#1b1c1f", bezel=.7, chin=0., face=None, foot="plate", x=0., y=0., metal=True, screen_r=.12):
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
    if foot == "plate":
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
    return {"#4c83c9": "#a9c6e8", "#dcdde0": "#e6e7e9"}.get(shell, shell)


def imac(name):
    hole = display(54.7, 45.2 - 11.2 + 1.5, 11, 1.15, 1.05, "#4c83c9", 1.25, 4.2, mat("marco", (.88, .89, .9), .25), "imac", screen_r=.1)
    # Teclado y ratón a juego.
    deck_keyboard(-3, -17.5, 28, 11.2, "#4c83c9", "#eceef1")
    m = slab(5.7, 11.3, 1.7, 2.6, .8, gloss("#f2f3f5", .15), (18.5, -17.3, .95), (-math.pi/2, 0, 0), seg=10)
    studio(60, 47)
    return shoot(name, 56, 47.5, 9, .1, 1300, hole, below=.16, scale=6.2)


def deck_keyboard(x, y, w, dp, shell, keys, metal=True):
    base = empty((x, y, .45), (-math.pi/2, 0, 0))
    slab(w, dp, .6, 1.1, .18, alu(shell) if metal else matte(shell), parent=base, seg=6)
    cap = matte(keys, .45)
    import laptops
    laptops.keyboard(base, -.3, w - 1., dp/2 - .55, (dp - 1.1)/5.6, cap, .24, .22)


def mini(name, w=12.7, h=5., shell="#d9dadd", ports=2, dy=0., bw=62.3):
    """Pantalla de aluminio con el ordenador pequeño al lado."""
    hole = display(bw, 36.2, 10.8, 1.9, 1.1, "#d9dadd", 1.15, screen_r=.3, x=-8)
    box(w, h, shell, ports, -8 + bw/2 + w/2 - 3.4, -11 + dy)
    studio(66, 47)
    return shoot(name, bw + w + 1.5, 47.4, 8, .09, 1500, hole, below=.12, scale=5.6, x=-8 + w/2 - .8)


def box(w, h, shell, ports, x, y):
    b = slab(w, w, h, w*.17, .35, alu(shell), (x, y, h/2 + .35), (-math.pi/2, 0, math.radians(-14)), seg=8)
    cyl(w*.42, .4, matte("#0a0a0b"), (x, y, .2), (0, 0, 0))
    front = empty((x, y, h/2 + .35), (0, 0, math.radians(-14)))
    for i in range(ports):
        slab(1., .36, .1, .17, .04, matte("#0b0b0c"), (-w*.27 + i*1.9, -w/2 - .0, -h*.12), parent=front, seg=3)
    cyl(.14, .1, glow("#ffffff", 3), (w*.36, -w/2, -h*.12), parent=front)


# ——— Torres ———

def fan(at, r, parent, light, blades="#1a1b1f", power=5.):
    """Ventilador que mira a -Y: aro de luz, aspas y buje."""
    o = empty(at); o.parent = parent
    bpy.ops.mesh.primitive_torus_add(major_radius=r*.93, minor_radius=r*.06, major_segments=64, minor_segments=10, rotation=(math.pi/2, 0, 0))
    ring = bpy.context.object; ring.parent = o; ring.data.materials.append(light)
    m = matte(blades, .4) if isinstance(blades, str) else blades
    cyl(r*.3, r*.24, m, (0, 0, 0), parent=o, bevel=.1)
    for i in range(9):
        a = math.tau * i / 9
        slab(r*.6, r*.36, .1, r*.12, .02, m, (math.cos(a)*r*.58, .1, math.sin(a)*r*.58), (math.radians(24), -a, 0), parent=o, seg=2)
    return o


def pc_inside(root, w, h, d, accent, white=False, shroud=True):
    """Lo que se ve por el cristal lateral: placa, memoria, refrigeración, gráfica y fuente. Aquí X va del
    frontal al fondo, -Y mira al cristal y Z sube."""
    e = empty((-w/2 + 1.4, 0, 0), (0, 0, math.pi/2)); e.parent = root
    part = lambda a, b: matte(a if white else b, .38)
    board, metal, dark = part("#eef0f3", "#2a2c32"), part("#ffffff", "#4a4d55"), part("#d3d6db", "#17181b")
    bw, bz = d*.56, h*.12
    slab(bw, h*.62, .5, .3, .08, board, (d*.12, -.3, bz), parent=e)
    # Disipadores de la placa y de los discos.
    for x, z, a, b in ((d*.32, bz + h*.18, 3.2, h*.2), (d*.2, bz + h*.265, bw*.42, 2.6), (d*.1, bz - h*.235, bw*.62, 2.4)):
        slab(a, b, 2.2, .3, .2, metal, (x, -1.4, z), parent=e, seg=3)
    # Refrigeración líquida: bomba con aro y dos tubos hacia arriba.
    px, pz = d*.16, bz + h*.12
    cyl(3.5, 4.4, dark, (px, -2.6, pz), parent=e, bevel=.4)
    pts = [(px + math.cos(a)*2.9, -4.9, pz + math.sin(a)*2.9) for a in [math.tau*i/40 for i in range(41)]]
    tube(pts, .26, accent).parent = e
    for k in (0, 1):
        tube([(px - 2 - k*1.5, -3.6, pz + 1), (px - 6 - k*1.6, -5.4, pz + 3.5), (px - 7 - k*1.8, -5, pz + 9), (px - 6 - k*1.8, -3.4, h/2 - 3)], .62, dark).parent = e
    slab(d*.62, 2.6, w*.42, .3, .1, dark, (0, -w*.4, h/2 - 2.6), parent=e)
    # Memoria.
    for k in range(4):
        x = d*.02 - k*1.25
        slab(.85, h*.27, 4.2, .15, .1, metal, (x, -2.2, bz + h*.13), parent=e, seg=3)
        slab(.85, h*.27, .7, .15, .1, accent, (x, -4.6, bz + h*.13), parent=e, seg=3)
    # Gráfica tumbada, con sus ventiladores hacia abajo y la tira de luz en el canto.
    gz = -h*.115
    slab(d*.66, 5.2, 12.5, .6, .4, part("#f7f8fa", "#33363d"), (d*.06, -6.8, gz), parent=e, seg=5)
    slab(d*.44, .45, .15, .2, 0, accent, (d*.02, -13.1, gz + 1.3), parent=e, seg=3)
    slab(d*.2, 1.6, .15, .3, 0, dark, (d*.24, -13.1, gz - .7), parent=e, seg=3)
    # Fuente, bajo su tapa.
    if shroud:
        slab(d*.7, h*.15, w - 5, .4, .15, part("#e4e6ea", "#24262b"), (d*.12, -w/2 + 2.4, -h/2 + h*.08 + .6), parent=e, seg=3)


def tower(style, x, y, yaw=30):
    """Caja de PC en pie; el lateral de cristal es +X y el frontal, -Y."""
    p = TOWERS[style]
    w, h, d = p["size"]
    root = empty((x, y, h/2 + 1.2), (0, 0, math.radians(yaw)))
    paint = (lambda c: matte(c, .42))
    shell = paint(p["shell"])
    accent = rainbow(h, 4.5, "Z", 2) if p["light"] == "rgb" else glow(p["light"], p.get("power", 4.5))
    t = .7
    def side(sx): return slab(d, h, t, .5, .15, shell, (sx*(w/2 - t/2), 0, 0), (0, 0, math.pi/2), root)
    slab(w, d, t, .7, .2, shell, (0, 0, h/2 - t/2), (-math.pi/2, 0, 0), root)
    slab(w, d, t, .7, .2, shell, (0, 0, -h/2 + t/2), (-math.pi/2, 0, 0), root)
    slab(w, h, t, .5, .15, shell, (0, d/2 - t/2, 0), parent=root)
    side(-1)
    dark = matte(p.get("inside", "#1b1c21"), .6)
    slab(d - 2, h - 2, .2, .1, 0, dark, (-w/2 + t + .2, 0, 0), (0, 0, math.pi/2), root)
    slab(w - 2, h - 2, .2, .1, 0, dark, (0, d/2 - t - .2, 0), parent=root)
    if p.get("glass", True):
        white = p.get("white", False)
        pc_inside(root, w, h, d, accent, white, p["front"] is not front_glass)
        lamp = bpy.data.lights.new("i", "AREA")
        lamp.shape, lamp.size, lamp.size_y, lamp.energy = "RECTANGLE", w*.6, d*.7, 3000 if white else 15000
        lamp.use_shadow = False
        o = bpy.data.objects.new("i", lamp); bpy.context.collection.objects.link(o)
        o.location, o.parent = (w*.3, 0, h/2 - 1.5), root
        o.rotation_euler = (0, math.radians(38), 0)
        slab(d - .1, h - t*2 + .2, .3, .3, .08, tint(), (w/2 - .15, 0, 0), (0, 0, math.pi/2), root)
        # Reflejo diagonal en el cristal.
        slab(d*.3, h*1.02, .02, .1, 0, clear("#ffffff", .03, .4), (w/2 + .03, d*.16, 0), (math.radians(16), 0, math.pi/2), root)
    else:
        side(1)
    p["front"](root, w, h, d, t, shell, accent, p)
    for a in (-1, 1):
        for b in (-1, 1):
            slab(2.4, 4, 1.2, .5, .2, matte("#08080a"), (a*(w/2 - 2.4), b*(d/2 - 4), -h/2 - .55), (-math.pi/2, 0, 0), root, 3)
    return w, h, d


def front_mesh(root, w, h, d, t, shell, accent, p):
    """Malla con tres ventiladores iluminados detrás."""
    r = min(w*.33, h*.148)
    for i in (-1, 0, 1):
        fan((0, -d/2 + 1.6, i*r*2.12 + .6), r, root, accent)
    m = clear("#0a0a0c", .42, .7)
    slab(w - .5, h - 1.4, .25, .5, .05, m, (0, -d/2 + .1, 0), parent=root)
    frame(root, w, h, d, shell, .9)


def frame(root, w, h, d, m, k):
    for s in (-1, 1):
        slab(k, h, 1.2, .3, .15, m, (s*(w/2 - k/2), -d/2 + .3, 0), parent=root, seg=4)
        slab(w, k, 1.2, .3, .15, m, (0, -d/2 + .3, s*(h/2 - k/2)), parent=root, seg=4)


def front_glass(root, w, h, d, t, shell, accent, p):
    """Pecera: frontal de cristal y ventiladores laterales vistos a través."""
    r = min(d*.15, h*.15)
    # Las aspas también se iluminan, más tenues que los aros.
    lit = rainbow(h, .9, "Z", 2) if p["light"] == "rgb" else glow("#bfe6fb", .75)
    for i in (-1, 0, 1):
        f = fan((-w/2 + 2.2, -d/2 + 1.4 + d*.16, i*r*2.12 + .8), r, root, accent, lit)
        f.rotation_euler = (0, 0, math.radians(62))
    for i in (0, 1):
        f = fan((-w*.12 + i*r*2.1, -d*.05, -h/2 + 2.6), r*.92, root, accent, lit)
        f.rotation_euler = (math.radians(-90), 0, 0)
    slab(w - .1, h - t*2 + .2, .3, .3, .08, tint(.1), (0, -d/2 + .15, 0), parent=root)


def front_wood(root, w, h, d, t, shell, accent, p):
    """Listones de madera y un botón de latón."""
    m = wood()
    slab(w - 1.2, h - 1.2, .4, .3, 0, matte("#0b0b0c"), (0, -d/2 + .3, 0), parent=root)
    n = 9
    step = (w - 1.4) / n
    for i in range(n):
        slab(step*.62, h - 1.6, 1., .2, .12, m, (-w/2 + .7 + step*(i + .5), -d/2 - .1, 0), parent=root, seg=4)
    frame(root, w, h, d, shell, .8)


def wood():
    m = mat("nogal", rgb("#a9713f"), .5)
    n, l = m.node_tree.nodes, m.node_tree.links
    co, mp, t, r = n.new("ShaderNodeTexCoord"), n.new("ShaderNodeMapping"), n.new("ShaderNodeTexNoise"), n.new("ShaderNodeValToRGB")
    mp.inputs["Scale"].default_value = (2.2, 2.2, .12)
    t.inputs["Scale"].default_value, t.inputs["Detail"].default_value = 1.6, 6
    r.color_ramp.elements[0].color, r.color_ramp.elements[1].color = (*rgb("#7d4a24"), 1), (*rgb("#cf9862"), 1)
    r.color_ramp.elements[0].position, r.color_ramp.elements[1].position = .35, .68
    l.new(co.outputs["Object"], mp.inputs[0]); l.new(mp.outputs[0], t.inputs[0]); l.new(t.outputs[0], r.inputs[0])
    l.new(r.outputs[0], n["Principled BSDF"].inputs["Base Color"])
    return m


def front_plain(root, w, h, d, t, shell, accent, p):
    """Sobria: panel liso, ranura de aire y un punto de luz."""
    slab(w, h, 1.4, .8, .35, shell, (0, -d/2 + .3, 0), parent=root, seg=6)
    slab(.35, h - 6, .3, .15, 0, matte("#050506"), (-w/2 + 9.5, -d/2 - .32, 0), parent=root)
    cyl(.55, .1, glow("#ffffff", 2.5), (w/2 - 2.6, -d/2 - .42, h/2 - 2.4), parent=root)
    for i in range(2):
        slab(1.3, .55, .1, .2, 0, matte("#050506"), (w/2 - 2.6, -d/2 - .41, h/2 - 4.6 - i*1.2), parent=root)


def front_cube(root, w, h, d, t, shell, accent, p):
    """Mini-ITX: malla fina con un solo ventilador grande."""
    fan((0, -d/2 + 1.6, 0), w*.4, root, accent)
    slab(w - .5, h - 1., .25, .5, .05, clear("#0a0a0c", .42, .7), (0, -d/2 + .1, 0), parent=root)
    frame(root, w, h, d, shell, .8)


def front_alien(root, w, h, d, t, shell, accent, p):
    """Frontal redondeado con un anillo de luz ovalado."""
    slab(w, h, 2.6, w*.42, .9, matte("#d9dbe0", .35), (0, -d/2 - .3, 0), parent=root, seg=10)
    slab(w*.7, h*.78, .3, w*.33, .1, matte("#08090b"), (0, -d/2 - 1.6, 0), parent=root)
    pts = [(x, -d/2 - 1.8, z) for x, z in outline(w*.7, h*.78, w*.34, 16)]
    tube(pts + pts[:1], .32, accent).parent = root


TOWERS = {
    "torre-pecera":  dict(size=(28, 45, 44), shell="#17181b", light="rgb", front=front_glass),
    "torre-pecera-blanca": dict(size=(28, 45, 44), shell="#f0f1f3", light="#7fd4ff", front=front_glass, white=True, inside="#dfe1e6", power=3.),
    "torre-malla":   dict(size=(22, 47, 45), shell="#1d1e22", light="rgb", front=front_mesh),
    "torre-madera":  dict(size=(22, 45, 43), shell="#26272b", light="#ffb566", front=front_wood, power=2.4),
    "torre-madera-blanca": dict(size=(22, 45, 43), shell="#eeeeec", light="#ffc98a", front=front_wood, white=True, inside="#d9dadd", power=2.4),
    "torre-sobria":  dict(size=(20, 43, 42), shell="#2b2d32", light="#ffffff", front=front_plain, glass=False),
    "torre-cubo":    dict(size=(19, 31, 34), shell="#e9e9ea", light="#ff8f5a", front=front_cube, white=True, inside="#d9dadd", power=3.),
    "torre-alien":   dict(size=(21, 46, 46), shell="#23262d", light="#28e0ff", front=front_alien),
}
SCREENS = {"torre-pecera-blanca": "#eceded", "torre-madera-blanca": "#eceded", "torre-cubo": "#eceded"}


def pc(name):
    w, h, d = TOWERS[name]["size"]
    bw = 57.
    white = name in SCREENS
    foot = "vee" if TOWERS[name]["light"] in ("rgb", "#28e0ff") else "plate"
    hole = display(bw, 33.4, 11, 2., .5, SCREENS.get(name, "#1c1d20"), .75, foot=foot, metal=False)
    # La torre, algo detrás y girada para enseñar el frontal y el cristal.
    seen = w * math.cos(math.radians(32)) + d * math.sin(math.radians(32))
    tx = bw/2 + seen/2 - 2.8
    tower(name, tx, 13, -32)
    studio(72, 46)
    left, right = -bw/2, tx + seen/2
    return shoot(name, right - left, 48, 8, .08, 1600, hole, below=.12, scale=5., x=(left + right)/2)


def aio(name):
    hole = display(54, 33.5, 10, 1.6, .5, "#c9ccd2", .6, 1.4, foot="plate", screen_r=.08)
    deck_keyboard(0, -17.5, 40, 12, "#2a2c31", "#3a3c42", False)
    studio(60, 44)
    return shoot(name, 55, 44.5, 9, .1, 1300, hole, below=.16, scale=6.2)


def monitor(name):
    hole = display(57, 33.4, 11, 1.9, .5, "#2a2c31", .7, foot="plate", metal=False)
    studio(62, 45)
    return shoot(name, 57, 44.6, 7, .1, 1300, hole, below=.12, scale=6.2)


def handheld(name, w, h, d, shell, r, pads, ring=None, sw=15.4, sticks=((-1, .23), (1, .23)), buttons="#d9dadf", dark="#0c0d0f"):
    """Consola de mano, apoyada hacia atrás."""
    root = empty((0, 0, h/2 * math.cos(math.radians(9)) + .2), (math.radians(-9), 0, 0))
    m = matte(shell, .5)
    slab(w, h, d, r, d*.36, m, parent=root, seg=10)
    y = -d/2
    slab(sw + 1.5, sw/1.6 + 1.3, .1, .4, .03, black(), (0, y - .01, .1), parent=root)
    hole = screen(sw, sw/1.6, .1, (0, y - .07, .1), root, .25)
    dark = matte(dark, .45)
    for s, v in sticks:
        x, z = s * (w/2 - (4.7 if pads else 3.4)), h * v
        cyl(1.25, .12, ring or matte("#08080a"), (x, y - .02, z), parent=root)
        cyl(1.02, .5, dark, (x, y - .2, z), parent=root, bevel=.1)
        cyl(.8, .5, matte("#202227", .6), (x, y - .5, z), parent=root, bevel=.15)
    bx, bz = w/2 - (1.75 if pads else 3.4), h * (.27 if pads else .22)
    b = matte(buttons, .35)
    for a, c in ((1, 0), (-1, 0), (0, 1), (0, -1)):
        cyl(.42, .25, b, (bx + a*.92, y - .1, bz + c*.92), parent=root, bevel=.08)
    dx, dz = -w/2 + (1.75 if pads else 3.4), h * (.27 if pads else -.14)
    slab(2.5, .85, .3, .2, .08, b, (dx, y - .1, dz), parent=root); slab(.85, 2.5, .3, .2, .08, b, (dx, y - .1, dz), parent=root)
    if pads:
        for s in (-1, 1):
            slab(3.25, 3.25, .06, .35, .02, matte("#24262c", .35), (s*(w/2 - 4.1), y - .01, -h*.13), parent=root)
    studio(26, h)
    return shoot(name, w, h, 7, .13, 1100, hole, below=.16, scale=8.2)


SPECIALS = {
    "imac": imac,
    "mac-mini": mini,
    "mac-studio": lambda n: mini(n, 19.7, 9.5, ports=3, dy=1.),
    "mini-pc": lambda n: mini_pc(n),
    "todo-en-uno": aio,
    "desktop": monitor,
    "steam-deck": lambda n: handheld(n, 29.8, 11.7, 3.4, "#2c2f36", 3.6, True, buttons="#6a6e78", dark="#0e0f12"),
    "rog-ally": lambda n: handheld(n, 28., 11.1, 3., "#eeeef0", 3.1, False, rainbow(28, 4), sticks=((-1, .22), (1, -.14)), buttons="#1c1d21"),
}


def mini_pc(name):
    bw = 57.
    hole = display(bw, 33.4, 11, 1.9, .5, "#1c1d20", .7, foot="plate", metal=False, x=-5)
    box(12.5, 4.6, "#3a3d44", 3, -5 + bw/2 + 3.4, -10)
    studio(62, 45)
    return shoot(name, bw + 11, 44.8, 8, .09, 1450, hole, below=.12, scale=5.7, x=-5 + 5)


NAMES = [*SPECIALS, *TOWERS]


def build(name):
    reset(10, 10)
    return SPECIALS[name](name) if name in SPECIALS else pc(name)
