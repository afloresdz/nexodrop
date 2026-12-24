"""Cascos de diadema y auriculares con su estuche."""
from studio import *


def turn(made, yaw, z=.12):
    """Gira de golpe todo lo creado desde `made`."""
    root = empty((0, 0, 0), (0, 0, math.radians(yaw)))
    for o in set(bpy.data.objects) - made - {root}:
        if o.parent is None:
            o.parent = root
    root.location.z = z
    return root


def tube(points, r, m, flat=1., res=12, taper=(), parent=None):
    import studio
    o = studio.tube(points, r, m, flat, res, taper)
    o.parent = parent
    return o


def arch(rx, rz, cz, a0=0, a1=180, step=12):
    return [(math.cos(math.radians(a)) * rx, 0, cz + math.sin(math.radians(a)) * rz) for a in range(a0, a1 + 1, step)]


def cup(s, x, cz, tilt=5):
    """Copa: en su plano, X es el fondo del casco y -Y·s mira hacia fuera."""
    return empty((s * x, 0, cz), (0, math.radians(s * tilt), math.pi/2))


def finish(name, made, w=17.6, h=20.2, yaw=-33, below=.1):
    turn(made, yaw)
    studio(20, h * .94)
    return shoot(name, w, h, 8, .16, 760, below=below, scale=8.8)


def airpods_max(name, color="#d6d8db", cloth="#33353c"):
    made = set(bpy.data.objects)
    shell, knit, steel = alu(color, .28), mesh_fabric(cloth), alu("#d5d7da", .2)
    cz = 4.45
    for s in (-1, 1):
        c = cup(s, 7.35, cz)
        slab(7.0, 8.7, 2.5, 3.3, 1.05, shell, (0, -s * .95, 0), parent=c, seg=14)
        slab(7.1, 8.8, 2.2, 3.4, 1.0, knit, (0, s * 1.35, 0), parent=c, seg=14)
        slab(3.9, 5.4, .5, 1.9, .2, matte("#0c0c0e"), (0, s * 2.3, 0), parent=c, seg=4)
        slab(6.55, 8.25, .12, 3.1, .05, alu("#6d7076"), (0, s * .27, 0), parent=c)
        tube([(s*7.75, 0, cz + 3.6), (s*7.85, 0, cz + 5.4), (s*7.75, 0, cz + 7.2), (s*7.45, 0, cz + 8.6)], .3, steel)
        tube([(s*7.77, 0, cz + 3.9), (s*7.82, 0, cz + 4.6)], .52, alu("#6d7076"))
    # La corona, en el borde de la copa derecha.
    cyl(.42, .5, shell, (7.9, -1.6, cz + 4.25), (0, 0, 0), bevel=.06)
    tube(arch(7.5, 6.9, cz + 7.6), .5, steel, 2.5, taper=(.42, .8, .98))
    tube(arch(6.95, 6.35, cz + 7.5, 8, 172), .52, knit, 3.4, taper=(.3, .72, .95))
    return finish(name, made)


def over_ear(name, shell="#26272b", pad="#16171a", band="#26272b", inner="#141518", w=6.9, h=8.5, r=3.3, deep=2.6, accent=None, arm=None, arm_style="stem",
             ring=None, ring_glow=False, plate=None, plate_r=.6, band_r=.62, band_flat=2.6, cloth=False, metal=False, cushion=1.0, boom=False, square=False, stripe=None, dome=1.0, inner_pad=None):
    made = set(bpy.data.objects)
    skin = alu(shell, .32) if metal else matte(shell, .46)
    arm_m = alu(arm, .25) if arm else skin
    cz = h/2 + .1
    for s in (-1, 1):
        c = cup(s, 7.3, cz)
        slab(w, h, deep, r, min(dome, deep*.42), skin, (0, -s * (.15 + deep/2), 0), parent=c, seg=14)
        slab(w + .1, h + .1, 2.1*cushion, r, .92*cushion, matte(pad, .7), (0, s * .95, 0), parent=c, seg=14)
        slab(w*.56, h*.62, .4, r*.55, .15, matte(inner_pad or "#0a0a0b", .8), (0, s * (.95 + cushion), 0), parent=c, seg=4)
        slab(w - .5, h - .5, .3, r - .2, .06, matte("#0a0a0b"), (0, -s * .12, 0), parent=c)
        out = -s * (.15 + deep)
        if plate:
            slab(w * plate_r, h * plate_r, .16, r * plate_r, .06, plate if not isinstance(plate, str) else alu(plate, .3), (0, out, 0), parent=c, seg=5)
        if ring:
            pts = [(x, out - s*.02, z) for x, z in outline(w*.74, h*.74, r*.74, 16)]
            tube(pts + pts[:1], .13, glow(ring, 5) if ring_glow else alu(ring, .2), parent=c)
        if accent:
            # Micrófono con aro de color, en el borde delantero.
            for k in (-1, 1):
                slab(.3, .95, .5, .14, .05, alu(accent, .2), (k * (w/2 - .16), -s * (.15 + deep*.5), h*.2), parent=c, seg=3)
        if arm_style == "stem":
            tube([(s*7.5, 0, cz + h*.42), (s*7.75, 0, cz + h*.42 + 1.4), (s*7.75, 0, cz + 7.4), (s*7.45, 0, cz + 8.9)], .34, arm_m, 1.4)
        elif arm_style == "wire":
            for k in (-1, 1):
                tube([(s*8.3, k*w*.36, cz - .2), (s*8.6, k*w*.34, cz + h*.4), (s*8.2, k*.5, cz + h*.72), (s*7.7, k*.25, cz + 8.6)], .17, arm_m)
            for z in (cz + h*.9,):
                slab(1.2, 1.5, .9, .2, .1, arm_m, (s*7.95, 0, z), (0, 0, math.pi/2), seg=3)
        else:
            # Banda ancha que baja hasta la copa sin cortes.
            tube([(s*7.85, 0, cz + h*.4), (s*8.0, 0, cz + h*.56), (s*7.95, 0, cz + 6.6), (s*7.5, 0, cz + 9)], .5, arm_m, 2.3)
    outer = mesh_fabric(band) if cloth else (alu(band, .3) if metal else matte(band, .5))
    tube(arch(7.5, 6.7, cz + 7.7), band_r, outer, band_flat, taper=(.6, .85, .98))
    tube(arch(7.02, 6.25, cz + 7.55, 14, 166), band_r*.9, matte(inner, .8) if not cloth else mesh_fabric(inner), band_flat*1.02, taper=(.35, .75, .95))
    if stripe:
        tube(arch(7.78 + band_r*.2, 7. + band_r*.2, cz + 7.7, 24, 156), .16, alu(stripe, .2), 2.)
    if boom:
        m = matte("#141518", .5)
        tube([(-8.1, -2.2, cz - 1.4), (-8.3, -5., cz - 3.4), (-7.2, -7.6, cz - 4.), (-5.2, -8.9, cz - 3.9)], .2, m)
        o = slab(1.9, .85, .8, .4, .2, m, (-4.5, -9.2, cz - 3.85), (0, 0, math.radians(28)), seg=5)
    return finish(name, made, w=19.4 if boom else 18., h=20.4)


def see_through(name):
    """Cuadrados y transparentes, con la mecánica a la vista."""
    made = set(bpy.data.objects)
    m = matte("#e9eaec", .4); cz = 4.6
    for s in (-1, 1):
        c = cup(s, 7.3, cz)
        slab(7.4, 8.8, 1.3, 1.5, .4, m, (0, -s*.75, 0), parent=c, seg=8)
        slab(7.2, 8.6, 2., 1.7, .85, matte("#d9dadd", .8), (0, s*.95, 0), parent=c, seg=12)
        slab(4.4, 5.6, .4, 1.4, .1, matte("#17181a"), (0, s*2., 0), parent=c)
        slab(6.9, 8.3, .1, 1.4, .02, matte("#aeb1b7", .4), (0, -s*1.42, 0), parent=c)
        slab(5.0, 6.8, .8, 2.3, .25, matte("#dfe1e4", .35), (0, -s*1.9, 0), parent=c, seg=8)
        slab(3.7, 5.5, .12, 1.7, .03, alu("#c3c6cc", .3), (0, -s*2.33, 0), parent=c)
        for z in (-3.5, 3.5):
            cyl(.3, .2, alu("#8b8e95"), (2.7, -s*1.5, z), parent=c)
        cyl(.24, .3, matte("#e5202b"), (-2.7, -s*1.5, 3.5), parent=c)
        slab(7.4, 8.8, 1.7, 1.5, .4, clear("#dfe3e8", .3), (0, -s*2.2, 0), parent=c, seg=8)
        tube([(s*7.75, 0, cz + 4.2), (s*7.9, 0, cz + 5.6), (s*7.75, 0, cz + 7.2), (s*7.45, 0, cz + 8.6)], .36, alu("#c9ccd1", .2))
    tube(arch(7.5, 6.8, cz + 7.6), .6, m, 2.8, taper=(.5, .85, .98))
    tube(arch(7., 6.3, cz + 7.5, 12, 168), .55, matte("#d3d5d9", .8), 2.9, taper=(.35, .75, .95))
    return finish(name, made)


# ——— Auriculares ———

def ball(at, size, m, parent=None, rot=(0, 0, 0)):
    bpy.ops.mesh.primitive_uv_sphere_add(segments=48, ring_count=32, radius=1, location=at, rotation=rot)
    o = bpy.context.object
    o.scale, o.parent = size, parent
    o.data.materials.append(m)
    for p in o.data.polygons: p.use_smooth = True
    return o


def cut(o, z, keep_top, inside):
    """Corta el sólido por la altura `z` y tapa el corte con `inside`."""
    bpy.context.view_layer.update()
    me = bpy.data.meshes.new_from_object(o.evaluated_get(bpy.context.evaluated_depsgraph_get()))
    o.modifiers.clear()
    bm = bmesh.new(); bm.from_mesh(me)
    geom = bm.verts[:] + bm.edges[:] + bm.faces[:]
    bmesh.ops.bisect_plane(bm, geom=geom, plane_co=(0, 0, z), plane_no=(0, 0, 1), clear_inner=keep_top, clear_outer=not keep_top)
    rim = [e for e in bm.edges if e.is_boundary]
    for f in bmesh.ops.holes_fill(bm, edges=rim, sides=0)["faces"]:
        f.material_index, f.smooth = 1, False
    for e in rim:
        e.smooth = False
    me.materials.append(inside)
    bm.to_mesh(me); bm.free()
    o.data = me
    return o


def case(w, h, d, r, m, lid=.36, open_by=72, inside="#f2f2f3", y=0., see=None, bevel=.5, light="#6dff8a"):
    """Estuche cortado en dos, con la tapa abierta hacia atrás."""
    low, lining = h * (1 - lid), matte(inside, .4)
    root = empty((0, y, 0))
    well = matte("#c4c6cb" if inside.startswith("#e") or inside.startswith("#f") else "#050506", .5)
    r, bevel = min(r, h*.48), min(bevel, d*.42)
    cut(slab(w, h, d, r, bevel, m, (0, 0, h/2 + .02), parent=root, seg=14), low - h/2, False, lining)
    for s in (-1, 1):
        cyl(min(.72, d*.3), .03, well, (s*w*.22, 0, low + .02), (0, 0, 0), root)
    hinge = empty((0, d/2 - .12, low + .06), (math.radians(-open_by), 0, 0)); hinge.parent = root
    cut(slab(w, h, d, r, bevel, see or m, (0, -d/2 + .12, h/2 - low), parent=hinge, seg=14), low - h/2, True, lining)
    slab(w*.8, d*.62, .03, d*.3, 0, well, (0, -d/2 + .12, -.01), (-math.pi/2, 0, 0), hinge)
    if light:
        cyl(.07, .03, glow(light, 4), (0, -d/2 - .01, low*.55), parent=root)
    return root, low


def stem_bud(s, at, m, l=2.6, tip=None, metal="#d5d7da", blade=False, thick=.31, grille="#0c0c0e", yaw=0, clear_stem=None):
    """Auricular con palo, de pie. `s` es el lado."""
    o = empty(at, (0, math.radians(s*5), math.radians(yaw)))
    ball((0, 0, l + .55), (.72, .78, .74), m, o)
    ball((s*-.42, -.12, l + .62), (.5, .56, .52), m, o)
    if tip:
        ball((s*-.88, -.22, l + .62), (.42, .56, .56), matte(tip, .5), o)
        cyl(.24, .05, matte("#1a1b1d"), (s*-1.24, -.3, l + .62), (0, math.pi/2, math.radians(s*14)), o)
    else:
        ball((s*-.66, -.5, l + .66), (.2, .24, .25), matte(grille), o)
    if blade:
        slab(.62, l + .5, .34, .12, .06, alu(blade, .22) if isinstance(blade, str) else m, (s*.22, -.1, l/2 + .3), parent=o, seg=4)
        slab(.1, l - .4, .02, .04, 0, glow("#dff1ff", 1.6), (s*.22, -.28, l/2 + .1), parent=o)
    elif clear_stem:
        slab(.72, l + .2, .62, .3, .1, clear("#dfe3e8", .42), (s*.2, 0, l/2 + .1), parent=o, seg=6)
        slab(.36, l - .3, .3, .1, .03, matte("#2a2b2e"), (s*.2, 0, l/2 + .1), parent=o)
        cyl(.12, .05, matte("#e5202b" if s > 0 else "#ffffff"), (s*.2, -.33, l*.72), parent=o)
    else:
        cyl(thick, l, m, (s*.2, 0, l/2 + .1), (0, 0, 0), o, .08)
        cyl(thick + .005, .16, alu(metal, .15), (s*.2, 0, .2), (0, 0, 0), o)
        slab(.1, .42, .04, .05, 0, matte(grille), (s*.2, -thick + .0, l - .1), parent=o)
    return o


def round_bud(s, at, m, tip="#1a1b1e", size=(1.0, .8, 1.05), face=None, ring=None, wing=None):
    """Auricular sin palo, apoyado con la cara exterior al frente."""
    o = empty(at, (math.radians(-12), 0, math.radians(s*24)))
    z = size[2]
    ball((0, 0, z), size, m, o)
    ball((s*-.35, .55, z + .1), (.55, .55, .5), matte(tip, .6), o)
    if face:
        cyl(size[0]*.62, .1, face, (0, -size[1] + .05, z), parent=o, bevel=.03)
    if ring:
        bpy.ops.mesh.primitive_torus_add(major_radius=size[0]*.3, minor_radius=.06, location=(s*size[0]*.42, -size[1]*.86, z + size[2]*.32), rotation=(math.pi/2 - .3, 0, math.radians(s*22)))
        t = bpy.context.object; t.data.materials.append(alu(ring, .2)); t.parent = o
        cyl(size[0]*.27, .04, matte("#0a0a0b"), (s*size[0]*.42, -size[1]*.86, z + size[2]*.32), (math.pi/2 - .3, 0, math.radians(s*22)), o)
    if wing:
        tube([(s*.6, .1, z + .7), (s*.95, .1, z + 1.35), (s*.35, .1, z + 1.75)], .17, matte(wing, .6), parent=o)
    return o


def buds(name, spec):
    made = set(bpy.data.objects)
    d = dict(spec)
    kind = d.pop("kind"); color = d.pop("color"); cs = d.pop("case"); bud = d.pop("bud", {})
    paint = {"gloss": lambda c: gloss(c, .12), "matte": lambda c: matte(c, .45), "metal": lambda c: alu(c, .3)}[d.pop("skin", "gloss")]
    m = paint(color)
    cs = dict(cs)
    shell = cs.pop("color", None)
    if cs.get("see"):
        cs["see"] = clear("#dfe3e8", .32)
    case(m=(paint(shell) if shell else m), y=2.2, **cs)
    bud = dict(bud)
    if bud.get("face"):
        bud["face"] = alu(bud["face"], .25)
    gap = d.pop("gap", 1.35)
    for s in (-1, 1):
        if kind == "stem":
            stem_bud(s, (s*gap, -1.9, 0), m, **bud)
        else:
            round_bud(s, (s*gap, -1.9, 0), m, **bud)
    turn(made, -14, 0)
    studio(9, 6)
    return shoot(name, 7.2, 7.2, 12, .22, 620, below=.17, scale=16.5)


WHITE = "#f4f4f5"
OVER = {
    "sony-xm": dict(shell="#25262a", accent="#c98a5e", band_r=.55, w=6.9, h=8.4, deep=2.3, dome=.95),
    "sony-xm-plata": dict(shell="#cfcbc4", pad="#bdb8b0", band="#cfcbc4", inner="#b5b0a8", accent="#c98a5e", band_r=.55, w=6.9, h=8.4, deep=2.3, dome=.95),
    "bose-qc": dict(shell="#1c1d20", plate="#2f3136", plate_r=.72, arm="#a5a8ae", arm_style="band", band="#1c1d20", w=6.7, h=8.3, deep=2.1),
    "beats": dict(shell="#b3101d", pad="#141416", band="#b3101d", inner="#141416", arm_style="band", ring="#e8e8ea", band_r=.6, band_flat=2.3, w=6.6, h=8.2, deep=2.2, r=3.05),
    "sennheiser": dict(shell="#202125", band="#4b4e55", inner="#2c2e33", cloth=True, ring="#b98a63", w=6.8, h=8.2, deep=2.5, band_r=.66),
    "marshall": dict(shell="#17171a", pad="#1b1b1e", arm="#c79a4b", arm_style="wire", w=6.6, h=6.9, r=1.35, deep=1.9, dome=.45, ring="#c79a4b", band_r=.72, band_flat=2.4),
    "jbl": dict(shell="#1f4fd1", pad="#173b9c", band="#1f4fd1", inner="#173b9c", plate="#3768ec", plate_r=.62, arm_style="band", w=6.7, h=7.8, r=3.3, deep=2.4),
    "headset-gaming": dict(shell="#17181b", band="#17181b", ring="#37e6ff", ring_glow=True, arm_style="band", arm="#2a2c31", boom=True, w=7.6, h=9.2, r=3.6, deep=2.5, band_r=.75, cushion=1.1),
    "headphones": dict(shell="#5a5e66", pad="#2a2c31", band="#5a5e66", inner="#2a2c31", w=6.9, h=8.3, deep=2.4),
}
BUDS = {
    "airpods": dict(kind="stem", color=WHITE, case=dict(w=5.4, h=4.6, d=2.2, r=2.1, bevel=.85), bud=dict(l=2.3)),
    "airpods-pro": dict(kind="stem", color=WHITE, case=dict(w=6.1, h=4.6, d=2.2, r=2.1, bevel=.85), bud=dict(l=1.75, tip="#f7f7f8", thick=.34), gap=1.5),
    "galaxy-buds": dict(kind="stem", color="#c9ccd2", skin="metal", case=dict(w=5., h=4.9, d=2.5, r=1.35, bevel=.55, see=True, lid=.42, inside="#e2e4e8"), bud=dict(l=2.1, tip="#e8e9eb", blade="#b9bdc4")),
    "pixel-buds": dict(kind="round", color="#7c8a7a", skin="matte", case=dict(color="#f0f0ec", w=6.3, h=5., d=2.5, r=2.4, bevel=1.), bud=dict(size=(1., .72, 1.), tip="#dfe3da", face="#93a08f")),
    "sony-wf": dict(kind="round", color="#232428", skin="matte", case=dict(w=6.4, h=4.1, d=2.7, r=2., bevel=1., inside="#141518", light="#ff9a3c"), bud=dict(size=(1.05, .85, 1.05), ring="#c98a5e"), gap=1.45),
    "bose-buds": dict(kind="round", color="#1f2024", skin="matte", case=dict(w=6., h=5.9, d=2.7, r=1.9, bevel=.9, inside="#141518"), bud=dict(size=(1.1, .8, 1.), face="#8f939b", wing="#2a2b2f"), gap=1.5),
    "beats-buds": dict(kind="round", color="#c01523", skin="gloss", case=dict(w=7.0, h=4.9, d=2.6, r=2.3, bevel=1., inside="#1a1a1c", light="#ffffff"), bud=dict(size=(1.05, .74, .92), tip="#1a1a1c", face="#e23645")),
    "nothing-ear": dict(kind="stem", color=WHITE, case=dict(w=5.6, h=5.6, d=2.2, r=.95, bevel=.3, see=True, lid=.5, inside="#ececee", light=None), bud=dict(l=1.9, tip="#f7f7f8", clear_stem=True), gap=1.4),
    "jbl-buds": dict(kind="stem", color="#1f4fd1", skin="matte", case=dict(w=6.2, h=4.8, d=2.6, r=2.2, bevel=1., inside="#0f2f86"), bud=dict(l=1.9, tip="#173b9c", metal="#8fb0ff")),
    "earbuds": dict(kind="stem", color="#2b2d32", skin="matte", case=dict(w=5.8, h=4.6, d=2.4, r=2., bevel=.85, inside="#17181b", light="#ffffff"), bud=dict(l=1.9, tip="#17181b", metal="#7d8088")),
}
NAMES = ["airpods-max", "airpods-max-noche", *OVER, "nothing-headphone", *BUDS]


def build(name):
    reset(10, 10)
    if name == "airpods-max":
        return airpods_max(name)
    if name == "airpods-max-noche":
        return airpods_max(name, "#4b5568", "#1c2230")
    if name == "nothing-headphone":
        return see_through(name)
    return over_ear(name, **OVER[name]) if name in OVER else buds(name, BUDS[name])
