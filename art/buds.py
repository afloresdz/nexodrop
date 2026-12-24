"""Auriculares y sus estuches. La cabeza, el cuello y el palo se funden en una pieza, como el plástico moldeado."""
from studio import *

WHITE = "#e9e9eb"


def ball(at, size, m, rot=(0, 0, 0), parent=None):
    bpy.ops.mesh.primitive_uv_sphere_add(segments=48, ring_count=32, radius=1, location=at, rotation=rot)
    o = bpy.context.object
    o.scale, o.parent = size, parent
    o.data.materials.append(m)
    for p in o.data.polygons: p.use_smooth = True
    return o


def capsule(a, b, r, m, r2=None):
    """Palo de puntas redondas entre dos puntos."""
    a, b = Vector(a), Vector(b)
    r2 = r if r2 is None else r2
    l = (b - a).length
    arc = [math.pi/2 * i/6 for i in range(7)]
    prof = [(r*math.sin(t), -r*math.cos(t)) for t in arc] + [(r2*math.cos(t), l + r2*math.sin(t)) for t in arc]
    o = lathe(prof, m, a)
    o.rotation_mode, o.rotation_quaternion = "QUATERNION", (b - a).to_track_quat("Y", "Z")
    return o


def aim(o, v):
    o.rotation_mode, o.rotation_quaternion = "QUATERNION", Vector(v).to_track_quat("Y", "Z")
    return o


def tip(at, way, m, root, r=.6, l=.72, hole="#1b1b1c"):
    """Almohadilla de silicona: falda ancha, punta roma y boca con rejilla."""
    prof = [(.3, -.12), (r*.92, -.06), (r, .06), (r*.985, .2), (r*.93, .36), (r*.82, l*.72), (r*.68, l*.9), (r*.55, l), (r*.44, l + .01), (r*.4, l - .1), (.001, l - .12)]
    aim(lathe(prof, m, at, parent=root), way)
    aim(cyl(r*.39, .02, matte(hole), Vector(at) + Vector(way).normalized()*(l - .1), parent=root), way)


def seal(at, out, w, h, m, root, roll=0., d=.07):
    """Rejilla ovalada pegada a la superficie; `out` es hacia dónde mira."""
    o = slab(w, h, d, min(w, h)/2, .02, m, at, parent=root, seg=3)
    q = Vector(out).to_track_quat("-Y", "Z")
    o.rotation_mode, o.rotation_quaternion = "QUATERNION", q @ Vector((0, 1, 0)).rotation_difference(Vector((0, 1, 0)))
    if roll: o.rotation_quaternion = q @ __import__("mathutils").Quaternion((0, 1, 0), math.radians(roll))
    return o


# ——— Auriculares. `s` = 1 el de la derecha; miran a -Y, con la boca hacia el centro. ———

def airpod(s, root, m, pro=True):
    X = lambda x, y, z: (s*x, y, z)
    head = ball(X(.02, 0, 2.42), (.98, .82, .78), m, (0, math.radians(s*28), 0))
    neck = ball(X(.36, .06, 1.98), (.46, .44, .62), m)
    stem = capsule(X(.5, .08, .36), X(.44, .08, 1.95), .285, m, .31)
    snout = capsule(X(-.45, -.18, 2.2), X(-.72, -.3, 2.08), .44 if pro else .36, m, .4 if pro else .3)
    organic([head, neck, stem, snout], m, .045, 12, root)
    dark = matte("#1a1a1c", .5)
    if pro:
        tip(X(-.78, -.34, 2.04), (-s*.88, -.42, -.3), mat("silicona", rgb("#efeff0"), .5, Subsurface_Weight=.15), root, .62, .74)
        seal(X(.17, -.79, 2.62), (s*.12, -1, .2), .25, .56, dark, root, s*38)
    else:
        seal(X(-.62, -.62, 2.34), (-s*.75, -.75, 0), .34, .62, dark, root, 0)
        seal(X(.34, -.7, 2.72), (s*.3, -1, .35), .2, .46, dark, root, s*30)
    cyl(.293, .13, alu("#d7d9dc", .12), X(.5, .08, .16), (0, 0, 0), root, .03)
    seal(X(.475, -.215, .82), (0, -1, 0), .1, .5, mat("hueco", rgb("#e0e0e2"), .3), root, 0, .02)


def blade(s, root, m):
    """Palo facetado, como una hoja, con una línea de luz en la arista."""
    X = lambda x, y, z: (s*x, y, z)
    head = ball(X(-.02, .02, 2.36), (.86, .78, .74), m, (0, math.radians(s*22), 0))
    snout = capsule(X(-.45, -.16, 2.18), X(-.7, -.28, 2.08), .42, m, .38)
    organic([head, snout], m, .045, 8, root)
    tri = lambda z, w, d: [X(.42 - w, .16, z), X(.42 + w*.1, -d, z), X(.42 + w, .16, z), X(.42, .34, z)]
    loft([tri(.08, .24, .16), tri(.14, .3, .2), tri(1.6, .36, .3), tri(2.1, .36, .36), tri(2.42, .2, .2)], m, root)
    slab(.05, 1.7, .02, .02, 0, glow("#dcecff", 2.4), X(.45, -.255, 1.25), (math.radians(-4), 0, 0), root)
    tip(X(-.76, -.32, 2.05), (-s*.88, -.42, -.28), matte("#d9dadd", .5), root, .6, .7)


def clear_stem(s, root, m):
    """Cabeza blanca y palo transparente con el circuito dentro."""
    X = lambda x, y, z: (s*x, y, z)
    organic([ball(X(-.04, 0, 2.4), (.88, .78, .74), m, (0, math.radians(s*24), 0)), capsule(X(-.45, -.16, 2.22), X(-.72, -.28, 2.1), .42, m, .38)], m, .045, 8, root)
    slab(.74, 2.5, .62, .2, .09, clear("#eef1f5", .3), X(.42, .04, 1.32), parent=root, seg=5)
    slab(.4, 2.1, .3, .08, .03, matte("#2b2b2d", .5), X(.42, .06, 1.26), parent=root)
    slab(.28, .5, .32, .06, .02, alu("#b7b9be", .3), X(.42, .06, .72), parent=root)
    slab(.3, .3, .33, .15, .02, matte("#77797e"), X(.42, .06, 1.5), parent=root)
    cyl(.13, .05, matte("#e2202c" if s > 0 else "#f4f4f5", .35), X(.42, -.27, 2.1), parent=root, bevel=.02)
    tip(X(-.78, -.32, 2.07), (-s*.88, -.42, -.28), matte("#ececed", .5), root, .6, .7)


def pebble_bud(s, root, m, face, tip_m, size=(1.02, .78, .96), disc=.66, flat=.62, wing=None, extra=None):
    """Sin palo: canto rodado con la cara táctil hacia fuera."""
    X = lambda x, y, z: (s*x, y, z)
    z = size[2] + .02
    parts = [ball(X(0, 0, z), size, m), ball(X(-.3, .3, z - .04), (.72, .62, .68), m)]
    if wing:
        parts.append(sweep([X(.2, .2, z + .6), X(.5, .15, z + 1.2), X(.32, .1, z + 1.75), X(-.08, .06, z + 1.95)], (.36, .3), m, k=2, seg=16, n=24))
    organic(parts, m, .045, 8, root)
    if face:
        lathe([(disc, .1), (disc, 0), (disc*.985, -.04), (disc*.95, -.065), *((disc*k, -.075 - .05*(1 - k*k)) for k in (.85, .7, .55, .4, .25, .1, .02))], face, X(.04, -size[1]*flat - .16, z + .02), (math.radians(4), 0, math.radians(s*6)), root)
    tip(X(-.62, .62, z), (-s*.75, .62, -.1), tip_m, root, .56, .62)
    if extra: extra(X, z)


def shell_bud(s, root, m, plate_m, tip_m, wing):
    """Placa alargada en vertical y aleta de sujeción que rodea el cuerpo."""
    X = lambda x, y, z: (s*x, y, z)
    organic([ball(X(-.1, .12, 1.12), (.95, .72, .92), m), capsule(X(.2, -.1, .75), X(.12, -.1, 1.55), .5, m)], m, .045, 8, root)
    o = pillow(.98, 1.86, .49, -.68, -.3, plate_m, (.1, .1), (.05, .05), root); o.location, o.rotation_euler = X(.14, 0, 1.16), (0, math.radians(s*10), 0)
    cushion(1.72, 1.72, .86, .06, .3, .42, wing, root).location = X(-.1, .08, 1.14)
    sweep([X(-.55, .06, 1.8), X(-.4, .04, 2.14), X(.05, .04, 2.3), X(.42, .05, 2.12)], (.3, .24), wing, k=2, seg=16, n=24, parent=root)
    tip(X(-.72, .5, 1.05), (-s*.8, .55, -.15), tip_m, root, .56, .62)


# ——— Estuches ———

def hollow(o, spots, m):
    """Vacía los huecos `spots` = [(centro, radios)] y los pinta por dentro."""
    for at, size in spots:
        t = ball(at, size, m)
        b = o.modifiers.new("b", "BOOLEAN"); b.operation, b.object, b.solver = "DIFFERENCE", t, "EXACT"
        t.hide_render = True; t.hide_viewport = False
        t.parent = o.parent
    bpy.context.view_layer.update()
    me = bpy.data.meshes.new_from_object(o.evaluated_get(bpy.context.evaluated_depsgraph_get()))
    for t in [b.object for b in o.modifiers if b.type == "BOOLEAN"]:
        bpy.data.objects.remove(t)
    o.modifiers.clear()
    k = len(me.materials); me.materials.append(m)
    for p in me.polygons:
        if p.area > .3: continue  # las caras grandes son la tapa, no el hueco
        for at, size in spots:
            q = [(p.center[i] - at[i]) / size[i] for i in range(3)]
            if abs(math.hypot(*q) - 1) < .06 and sum(q[i]*p.normal[i]/size[i] for i in range(3)) < 0:
                p.material_index, p.use_smooth = k, True
    o.data = me
    return o


def halve(o, z, top, lining):
    """Corta por la altura `z` y tapa el corte."""
    bm = bmesh.new(); bm.from_mesh(o.data)
    bmesh.ops.remove_doubles(bm, verts=bm.verts[:], dist=1e-4)
    bmesh.ops.bisect_plane(bm, geom=bm.verts[:] + bm.edges[:] + bm.faces[:], plane_co=(0, 0, z), plane_no=(0, 0, 1), clear_inner=top, clear_outer=not top)
    rim = [e for e in bm.edges if e.is_boundary]
    lids = bmesh.ops.holes_fill(bm, edges=rim, sides=0)["faces"]
    assert len(lids) == 1, "el corte del estuche no ha cerrado"
    for f in lids:
        f.material_index, f.smooth = 1, False
    o.data.materials.append(lining)
    bm.to_mesh(o.data); bm.free()
    return o


def case(m, w=6., h=4.5, d=2.2, r=2.1, soft=(.75, .95), lid=.34, open_by=100, lining="#f1f1f2", well="#c9cacd", light="#4fe06e", lid_m=None, lid_wells=True, hinge="#d5d7da", y=2.):
    """Estuche abierto: base y tapa huecas, bisagra metálica y piloto."""
    low = h * (1 - lid)
    root = empty((0, y, 0))
    line, dark = matte(lining, .35), matte(well, .5)
    def half(top, mm, line=line):
        o = pillow(w, h, r, -d/2, d/2, mm, soft, soft, None, 12, 20)
        return halve(o, low - h/2, top, line)
    base = half(False, m); base.location = (0, 0, h/2 + .02); base.parent = root
    hollow(base, [((s*w*.21, -.02, low - h/2 + .1), (w*.17, d*.31, h*.3)) for s in (-1, 1)], dark)
    # La tapa gira sobre su canto trasero.
    pin = empty((0, d/2 - .22, low + .06), (math.radians(-open_by), 0, 0)); pin.parent = root
    cap = half(True, lid_m or m, line if lid_wells else clear("#eef1f5", .08))
    if lid_wells: hollow(cap, [((s*w*.21, -.02, low - h/2 - .1), (w*.175, d*.33, h*lid*.72)) for s in (-1, 1)], dark)
    cap.location = (0, -d/2 + .22, h/2 - low); cap.parent = pin
    slab(w*.42, .3, .06, .08, .02, alu("#8c8f95", .3) if hinge == "#d5d7da" else matte("#2e2e31", .4), (0, d/2 - .36, low + .1), (math.radians(-40), 0, 0), root)
    if light:
        cyl(.065, .03, glow(light, 4), (0, -d/2 - .005, low*.6), parent=root)
    return root


PAINT = {"gloss": lambda c: gloss(c, .1), "matte": lambda c: matte(c, .46), "metal": lambda c: alu(c, .3)}


def scene(name, bud, box, gap=1.55, lift=.0):
    if name in ("airpods", "airpods-pro", "nothing-ear", "pixel-buds"): expose(-.3)
    made = set(bpy.data.objects)
    case(**box)
    for s in (-1, 1):
        bud(s, empty((s*gap, -1.6, lift), (0, 0, math.radians(s*6))))
    root = empty((0, 0, 0), (0, 0, math.radians(-12)))
    for o in set(bpy.data.objects) - made - {root}:
        if o.parent is None: o.parent = root
    studio(9, 6)
    return shoot(name, 7.4, 7.3, 13, .2, 660, below=.15, scale=16.5)


def BUILD():
    m = PAINT
    return {
        "airpods-pro": lambda n, w=gloss(WHITE, .1): scene(n, lambda s, r: airpod(s, r, w), dict(m=w, w=6.06, h=4.52, d=2.17, r=2.0)),
        "airpods": lambda n, w=gloss(WHITE, .1): scene(n, lambda s, r: airpod(s, r, w, False), dict(m=w, w=5.0, h=4.62, d=2.12, r=1.95)),
        "galaxy-buds": lambda n, w=alu("#c4c7cc", .3): scene(n, lambda s, r: blade(s, r, w), dict(m=w, w=5.1, h=4.9, d=2.44, r=1.3, soft=(.45, .5), lid=.42, lid_m=clear("#eef1f5", .28), lining="#dfe1e4", well="#a6a9af")),
        "pixel-buds": lambda n: scene(n, lambda s, r: pebble_bud(s, r, m["matte"]("#8a9a86"), m["gloss"]("#a3b19f"), matte("#e6e8e2")), dict(m=m["matte"]("#eeeee9"), w=6.32, h=5.0, d=2.5, r=2.45, soft=(1., 1.15), lid=.36)),
        "sony-wf": lambda n: scene(n, sony_bud, dict(m=m["matte"]("#262627"), w=6.45, h=4.0, d=2.65, r=1.95, soft=(.9, 1.15), lining="#1b1b1c", well="#0b0b0c", light="#ff9a3c", hinge="#6b6d72")),
        "bose-buds": lambda n: scene(n, lambda s, r: shell_bud(s, r, m["matte"]("#1f1f20"), alu("#97999e", .24), matte("#2c2c2e", .6), matte("#2a2a2c", .6)), dict(m=m["matte"]("#212122"), w=6.0, h=5.6, d=2.65, r=1.7, soft=(.7, .9), lining="#1a1a1b", well="#0b0b0c", hinge="#6b6d72")),
        "beats-buds": lambda n: scene(n, beats_bud, dict(m=m["matte"]("#b8121f"), w=7.0, h=4.9, d=2.55, r=2.3, soft=(.9, 1.1), lining="#8f0d18", well="#4c060c", light="#ffffff", hinge="#6b6d72")),
        "nothing-ear": lambda n, w=gloss(WHITE, .12): scene(n, lambda s, r: clear_stem(s, r, w), dict(m=w, w=5.55, h=5.55, d=2.2, r=.95, soft=(.25, .28), lid=.5, lid_m=clear("#eef1f5", .26), light=None, open_by=104, lid_wells=False)),
        "jbl-buds": lambda n, w=matte("#1d4bc4", .42): scene(n, lambda s, r: airpod_like(s, r, w, "#163a9c", "#b9c4e6"), dict(m=w, w=6.3, h=4.8, d=2.6, r=2.1, soft=(.8, .95), lining="#17399a", well="#0c2160", hinge="#8d93a5", light="#ffffff")),
        "earbuds": lambda n, w=matte("#303032", .42): scene(n, lambda s, r: airpod_like(s, r, w, "#1a1a1b", "#85878c"), dict(m=w, w=5.8, h=4.6, d=2.4, r=1.95, soft=(.75, .9), lining="#202021", well="#0d0d0e", hinge="#6b6d72", light="#ffffff")),
    }


def airpod_like(s, root, m, tip_color, metal):
    """Con palo plano y corto, el diseño más común."""
    X = lambda x, y, z: (s*x, y, z)
    stem = pillow(.72, 2.3, .34, -.24, .24, m, (.12, .12), (.12, .12)); stem.location = X(.46, .04, 1.18)
    organic([ball(X(-.02, .02, 2.32), (.9, .78, .74), m, (0, math.radians(s*24), 0)), stem, capsule(X(-.45, -.16, 2.14), X(-.7, -.28, 2.04), .42, m, .38)], m, .045, 7, root)
    slab(.3, .9, .02, .15, 0, alu(metal, .3), X(.48, -.225, 1.35), parent=root)
    seal(X(.48, -.23, .32), (0, -1, 0), .1, .3, matte("#0b0b0c"), root, 90, .03)
    tip(X(-.76, -.32, 2.01), (-s*.88, -.42, -.28), matte(tip_color, .55), root, .6, .7)


def sony_bud(s, root):
    skin, copper = matte("#262627", .45), alu("#c08457", .24)
    def more(X, z):
        seal(X(.5, -.6, z + .34), (s*.62, -1, .3), .34, .7, copper, root, s*-32)
        seal(X(.505, -.64, z + .345), (s*.62, -1, .3), .24, .58, perforated("#19191a", .09, .05), root, s*-32, .06)
    pebble_bud(s, root, skin, gloss("#2c2c2e", .16), matte("#1a1a1b", .7), (.98, .8, 1.), .52, .74, extra=more)


def beats_bud(s, root):
    red = matte("#b8121f", .42)
    def more(X, z):
        o = pillow(1.36, .8, .4, -.98, -.5, gloss("#c41a29", .16), (.12, .12), (.05, .05), root); o.location, o.rotation_euler = X(.05, .1, z + .03), (0, math.radians(s*-32), 0)
    pebble_bud(s, root, red, None, matte("#7d0b15", .6), (.98, .7, .86), extra=more)


BUDS = ["airpods", "airpods-pro", "galaxy-buds", "pixel-buds", "sony-wf", "bose-buds", "beats-buds", "nothing-ear", "jbl-buds", "earbuds"]


def buds(name):
    return BUILD()[name](name)
