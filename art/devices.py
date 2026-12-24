"""Renderiza los equipos de la interfaz con Cycles. La pantalla queda transparente para
que la app dibuje su contenido detrás. Uso: python devices.py <salida> [muestras] [nombre…]"""
import json, math, sys
import numpy as np
from PIL import Image
import bpy
import bmesh
from bpy_extras.object_utils import world_to_camera_view
from mathutils import Vector

OUT, SAMPLES, ONLY = sys.argv[1], int(sys.argv[2]) if len(sys.argv) > 2 else 64, sys.argv[3:]


def reset(w, h):
    bpy.ops.wm.read_factory_settings(use_empty=True)
    s = bpy.context.scene
    s.render.engine = "CYCLES"
    s.cycles.samples, s.cycles.use_denoising = SAMPLES, True
    s.cycles.denoiser = "OPENIMAGEDENOISE"
    s.cycles.max_bounces = 8
    s.render.film_transparent = True
    s.render.resolution_x, s.render.resolution_y = w, h
    s.render.image_settings.file_format = "PNG"
    s.render.image_settings.color_mode = "RGBA"
    s.view_settings.view_transform = "Khronos PBR Neutral"
    world = bpy.data.worlds.new("w")
    s.world = world
    world.use_nodes = True
    n, l = world.node_tree.nodes, world.node_tree.links
    # Estudio: techo claro, suelo medio; da el degradado vertical del metal.
    co, sep, ramp = n.new("ShaderNodeTexCoord"), n.new("ShaderNodeSeparateXYZ"), n.new("ShaderNodeValToRGB")
    mp = n.new("ShaderNodeMapRange")
    mp.inputs["From Min"].default_value = -1
    e = ramp.color_ramp.elements
    e[0].color, e[1].color = (.32, .32, .33, 1), (.95, .96, 1, 1)
    e[0].position, e[1].position = .42, .8
    l.new(co.outputs["Generated"], sep.inputs[0]); l.new(sep.outputs["Z"], mp.inputs["Value"])
    l.new(mp.outputs[0], ramp.inputs[0]); l.new(ramp.outputs[0], n["Background"].inputs["Color"])
    n["Background"].inputs["Strength"].default_value = .42


def mat(name, color, rough=.4, metal=0., **kw):
    m = bpy.data.materials.new(name)
    m.use_nodes = True
    b = m.node_tree.nodes["Principled BSDF"]
    b.inputs["Base Color"].default_value = (*color, 1)
    b.inputs["Roughness"].default_value = rough
    b.inputs["Metallic"].default_value = metal
    for k, v in kw.items():
        b.inputs[k.replace("_", " ")].default_value = v
    return m


def holdout():
    m = bpy.data.materials.new("pantalla")
    m.use_nodes = True
    t = m.node_tree
    t.nodes.clear()
    t.links.new(t.nodes.new("ShaderNodeHoldout").outputs[0], t.nodes.new("ShaderNodeOutputMaterial").inputs["Surface"])
    return m


def outline(w, h, r, n=14, k=2.35):
    """Rectángulo de esquinas continuas (superelipse), como los aparatos de verdad."""
    pts = []
    for cx, cy, a0 in ((w/2-r, h/2-r, 0), (-w/2+r, h/2-r, 90), (-w/2+r, -h/2+r, 180), (w/2-r, -h/2+r, 270)):
        for i in range(n + 1):
            a = math.radians(a0 + 90 * i / n)
            c, s = math.cos(a), math.sin(a)
            pts.append((cx + r * math.copysign(abs(c) ** (2/k), c), cy + r * math.copysign(abs(s) ** (2/k), s)))
    return pts


def slab(w, h, d, r, bevel, m, at=(0, 0, 0), rot=(0, 0, 0), parent=None, seg=5):
    """Placa en el plano XZ que mira a -Y; `at` es el centro."""
    me = bpy.data.meshes.new("p")
    bm = bmesh.new()
    f = bm.faces.new([bm.verts.new((x, -d/2, z)) for x, z in outline(w, h, r)])
    ext = bmesh.ops.extrude_face_region(bm, geom=[f])
    bmesh.ops.translate(bm, verts=[v for v in ext["geom"] if isinstance(v, bmesh.types.BMVert)], vec=(0, d, 0))
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    bm.to_mesh(me); bm.free()
    o = bpy.data.objects.new("p", me)
    bpy.context.collection.objects.link(o)
    me.materials.append(m)
    if bevel:
        b = o.modifiers.new("b", "BEVEL")
        b.width, b.segments, b.limit_method, b.angle_limit = bevel, seg, "ANGLE", math.radians(50)
    for p in me.polygons:
        p.use_smooth = True
    wn = o.modifiers.new("n", "WEIGHTED_NORMAL")
    wn.keep_sharp = False
    o.location, o.rotation_euler, o.parent = at, rot, parent
    return o


def empty(at=(0, 0, 0), rot=(0, 0, 0)):
    o = bpy.data.objects.new("e", None)
    bpy.context.collection.objects.link(o)
    o.location, o.rotation_euler = at, rot
    return o


def cyl(r, d, m, at, rot=(math.pi/2, 0, 0), parent=None, bevel=0.):
    bpy.ops.mesh.primitive_cylinder_add(radius=r, depth=d, vertices=64, location=at, rotation=rot)
    o = bpy.context.object
    o.data.materials.append(m)
    if bevel:
        b = o.modifiers.new("b", "BEVEL"); b.width, b.segments = bevel, 4
    for p in o.data.polygons:
        p.use_smooth = True
    o.modifiers.new("n", "WEIGHTED_NORMAL")
    o.parent = parent
    return o


def light(at, target, size, power, color=(1, 1, 1), shadow=False):
    d = bpy.data.lights.new("l", "AREA")
    d.use_shadow = shadow
    d.shape, d.size, d.size_y, d.energy, d.color = "RECTANGLE", size[0], size[1], power, color
    o = bpy.data.objects.new("l", d)
    bpy.context.collection.objects.link(o)
    o.location = at
    o.rotation_euler = (Vector(target) - Vector(at)).to_track_quat("-Z", "Y").to_euler()


def studio(size, height):
    """Luz principal arriba a la izquierda, contraluces a los lados y suelo que solo recoge sombra."""
    k = size * size
    light((-size*.55, -size*.75, size*2.1), (0, 0, height*.3), (size*1.7, size*1.7), 34*k, shadow=True)
    light((size*1.7, -size*.2, size*.9), (0, 0, height*.5), (size*.35, size*1.6), 11*k, (.93, .96, 1))
    light((-size*1.7, size*.5, size*.8), (0, 0, height*.5), (size*.3, size*1.5), 11*k)
    light((0, size*1.3, size*1.7), (0, 0, height*.3), (size*2, size*.5), 12*k)
    bpy.ops.mesh.primitive_plane_add(size=size*30)
    bpy.context.object.is_shadow_catcher = True


def shoot(name, width, height, pitch, margin, res, screen=None, below=.12, lens=95, aim=None):
    """Encuadra `width`×`height` con margen y guarda dónde cae la pantalla, en % de la imagen."""
    s = bpy.context.scene
    fw, fh = width * (1 + margin*2), height * (1 + margin + below)
    s.render.resolution_x = res
    s.render.resolution_y = round(res * fh / fw)
    c = bpy.data.cameras.new("c")
    c.lens, c.sensor_width, c.sensor_fit = lens, 36, "HORIZONTAL"
    dist = fw * lens / 36
    o = bpy.data.objects.new("c", c)
    bpy.context.collection.objects.link(o)
    p = math.radians(pitch)
    look = Vector(aim or (0, 0, height * (1 + margin - below) / 2))
    o.location = look + Vector((0, -math.cos(p) * dist, math.sin(p) * dist))
    o.rotation_euler = (look - o.location).to_track_quat("-Z", "Y").to_euler()
    c.clip_end = 1000
    s.camera = o
    bpy.context.view_layer.update()
    info = {"ratio": round(s.render.resolution_x / s.render.resolution_y, 4)}
    if screen:
        q = [world_to_camera_view(s, o, v) for v in screen]
        xs, ys = [v.x for v in q], [1 - v.y for v in q]
        info["screen"] = [round(100 * v, 3) for v in (min(xs), min(ys), max(xs) - min(xs), max(ys) - min(ys))]
    ground = world_to_camera_view(s, o, Vector((0, 0, 0)))
    info["ground"] = round(100 * (1 - ground.y), 2)
    s.render.filepath = f"{OUT}/{name}.png"
    bpy.ops.render.render(write_still=True)
    feather(s.render.filepath)
    return info


def feather(path, part=.11):
    """La sombra se apaga antes de llegar al borde: así no se ve dónde acaba la imagen."""
    im = Image.open(path).convert("RGBA")
    a = np.asarray(im).astype(np.float32)
    h, w = a.shape[:2]
    ramp = lambda n, m: np.clip(np.minimum(np.arange(n) + .5, n - np.arange(n) - .5) / m, 0, 1)
    k = ramp(w, w * part)[None, :] * np.maximum(ramp(h, w * part)[:, None], (np.arange(h) < h / 2)[:, None])
    k = k * k * (3 - 2 * k)
    solid = a[..., 3:] > 250
    a[..., 3:] = np.where(solid, a[..., 3:], a[..., 3:] * k[..., None])
    Image.fromarray(a.round().astype(np.uint8)).save(path)


def face(o, w, h, y):
    bpy.context.view_layer.update()
    return [o.matrix_world @ Vector((x, y, z)) for x in (-w/2, w/2) for z in (-h/2, h/2)]


def mats():
    return dict(
        alu=mat("alu", (.80, .81, .825), .3, 1.),
        dark=mat("dark", (.16, .165, .175), .33, 1.),
        glass=mat("glass", (.0022, .0022, .0028), .12, 0., Specular_IOR_Level=.16),
        key=mat("key", (.004, .004, .005), .6, 0., Specular_IOR_Level=.2),
        lens=mat("lens", (.002, .003, .01), .03, 0., Coat_Weight=1.),
    )


def phone(name, w, h, r, frame, island):
    reset(10, 10); m = mats(); d = .78
    root = empty((0, 0, h/2 + .001))
    body = slab(w, h, d, r, .16, m[frame], parent=root, seg=8)
    slab(w - .10, h - .10, .06, r - .05, .025, m["glass"], (0, -d/2 - .005, 0), parent=root)
    sw, sh, y = w - .42, h - .42, -d/2 - .037
    slab(sw, sh, .002, r - .21, 0, holdout(), (0, y, 0), parent=root)
    if island:
        slab(1.85, .52, .004, .258, 0, m["glass"], (0, y - .003, sh/2 - .5), parent=root)
        cyl(.13, .004, m["lens"], (.6, y - .006, sh/2 - .5), parent=root)
    else:
        cyl(.17, .004, m["glass"], (0, y - .003, sh/2 - .42), parent=root)
        cyl(.09, .004, m["lens"], (0, y - .006, sh/2 - .42), parent=root)
    for z, l in ((2.6, 1.6), (.6, .95)):
        slab(.09, l, .22, .04, .03, m[frame], (w/2 + .02, 0, z), parent=root)
    studio(13, h)
    return shoot(name, w, h, 5, .42, 560, face(body, sw, sh, y), below=.1)


def tablet(name):
    reset(10, 10); m = mats(); w, h, r, d = 17.9, 24.9, 1.25, .56
    root = empty((0, 0, h/2 + .001))
    body = slab(w, h, d, r, .13, m["alu"], parent=root, seg=8)
    slab(w - .12, h - .12, .06, r - .06, .025, m["glass"], (0, -d/2 - .005, 0), parent=root)
    sw, sh, y = w - 1.5, h - 1.5, -d/2 - .037
    slab(sw, sh, .002, r - .75, 0, holdout(), (0, y, 0), parent=root)
    cyl(.12, .004, m["lens"], (0, y, h/2 - .4), parent=root)
    studio(24, h)
    return shoot(name, w, h, 6, .24, 900, face(body, sw, sh, y), below=.1)


def laptop(name):
    reset(10, 10); m = mats(); w, dp, t, r = 31.3, 21.6, .72, 1.
    # Base tumbada: la placa se gira para mirar hacia arriba.
    base = empty((0, 0, t/2 + .12), (-math.pi/2, 0, 0))
    slab(w, dp, t, r, .22, m["alu"], parent=base, seg=8)
    top = -t/2
    slab(27.4, 11.2, .06, .5, .02, m["key"], (0, top + .012, 3.9), parent=base)
    cols, rows, kw, kh = 14, 6, 1.62, 1.5
    cap = mat("cap", (.0085, .0085, .0095), .5, 0., Specular_IOR_Level=.28)
    for j in range(rows):
        z = 3.9 + 4.66 - j * 1.865
        if j == rows - 1:
            keys = [(-11.95 + i*1.93, kw) for i in range(4)] + [(-.35, 9.2)] + [(6.35 + i*1.93, kw) for i in range(4)]
        else:
            keys = [(-12.55 + i*1.93, kw) for i in range(cols)]
        for x, kx in keys:
            slab(kx, kh, .1, .2, .05, cap, (x, top - .03, z), parent=base, seg=2)
    slab(13., 7.4, .05, .55, .02, mat("tp", (.77, .78, .795), .34, 1.), (0, top + .018, -6.4), parent=base)
    # Hueco para abrir la tapa con el dedo.
    slab(4.6, .5, .5, .24, .1, m["dark"], (0, top + .1, -dp/2 + .02), parent=base)
    for x in (-13, 13):
        cyl(.7, .2, m["key"], (x, -8.5, .08), (0, 0, 0))
    lid = empty((0, dp/2 - .35, t + .1), (math.radians(-14), 0, 0))
    lh, ld = 21.4, .42
    body = slab(w, lh, ld, r, .1, m["alu"], (0, 0, lh/2 + .1), parent=lid, seg=6)
    slab(w - .16, lh - .16, .05, r - .08, .02, m["glass"], (0, -ld/2 - .005, lh/2 + .1), parent=lid)
    sw, sh, y = w - 1.15, lh - 1.75, -ld/2 - .032
    dz = .2
    scr = slab(sw, sh, .002, .55, 0, holdout(), (0, y, lh/2 + .1 + dz), parent=lid)
    cyl(.09, .004, m["lens"], (0, y, lh - .3), parent=lid)
    cyl(.42, w - 5, m["key"], (0, dp/2 - .25, t - .02), (0, math.pi/2, 0))
    studio(34, lh)
    return shoot(name, w * 1.06, 23, 5.2, .12, 1300, face(scr, sw, sh, 0), below=.15, lens=130, aim=(0, 2, 9.4))


def monitor(name):
    reset(10, 10); m = mats(); w, h, d, up = 61.5, 36.2, 1.9, 10.5
    root = empty((0, 0, up + h/2))
    body = slab(w, h, d, 1.1, .3, m["alu"], parent=root, seg=8)
    slab(w - .3, h - .3, .08, .98, .03, m["glass"], (0, -d/2 - .01, 0), parent=root)
    sw, sh, y = w - 2.3, h - 2.3, -d/2 - .055
    slab(sw, sh, .002, .35, 0, holdout(), (0, y, 0), parent=root)
    cyl(.13, .004, m["lens"], (0, y, h/2 - .62), parent=root)
    slab(17, up + 12, 1.1, .4, .35, m["alu"], (0, 5.2, (up + 12)/2 + .3), (math.radians(-6), 0, 0), seg=8)
    slab(20.5, 17.5, .75, 1., .24, m["alu"], (0, .2, .4), (-math.pi/2, 0, 0), seg=8)
    studio(62, h + up)
    return shoot(name, w, h + up, 6, .1, 1400, face(body, sw, sh, y), below=.1)


def tube(points, r, m, flat=1., res=12, taper=()):
    c = bpy.data.curves.new("t", "CURVE")
    c.dimensions, c.bevel_depth, c.bevel_resolution, c.use_fill_caps = "3D", r, res, True
    sp = c.splines.new("NURBS")
    sp.points.add(len(points) - 1)
    for p, v in zip(sp.points, points):
        p.co = (*v, 1)
    if taper:
        for i, k in enumerate(taper):
            sp.points[i].radius = sp.points[-1 - i].radius = k
    sp.use_endpoint_u, sp.order_u, sp.resolution_u = True, 4, 24
    o = bpy.data.objects.new("t", c)
    bpy.context.collection.objects.link(o)
    c.materials.append(m)
    o.scale = (1, flat, 1)
    return o


def headphones(name):
    reset(10, 10); m = mats()
    shell = mat("shell", (.80, .81, .83), .28, 1.)
    knit = mat("knit", (.035, .036, .042), .95, 0., Sheen_Weight=.6, Sheen_Roughness=.4)
    root = empty((0, 0, 0), (0, 0, math.radians(-33)))
    made = set(bpy.data.objects)
    cz = 4.45
    for s in (-1, 1):
        cup = empty((s * 7.35, 0, cz), (0, math.radians(s * 5), math.pi/2))
        slab(7.0, 8.7, 2.5, 3.3, 1.05, shell, (0, -s * .95, 0), parent=cup, seg=14)
        slab(7.1, 8.8, 2.2, 3.4, 1.0, knit, (0, s * 1.35, 0), parent=cup, seg=14)
        slab(3.9, 5.4, .5, 1.9, .2, m["key"], (0, s * 2.3, 0), parent=cup, seg=4)
        slab(6.55, 8.25, .12, 3.1, .05, m["dark"], (0, s * .27, 0), parent=cup)
        # Vástago que entra en la copa.
        tube([(s*7.75, 0, cz + 3.6), (s*7.85, 0, cz + 5.4), (s*7.75, 0, cz + 7.2), (s*7.45, 0, cz + 8.6)], .3, m["alu"])
        tube([(s*7.77, 0, cz + 3.9), (s*7.82, 0, cz + 4.6)], .52, m["dark"])
    arc = [(math.cos(math.radians(a)) * 7.5, 0, cz + 7.6 + math.sin(math.radians(a)) * 6.9) for a in range(0, 181, 12)]
    tube(arc, .5, m["alu"], 2.5, taper=(.42, .8, .98))
    inner = [(math.cos(math.radians(a)) * 6.95, 0, cz + 7.5 + math.sin(math.radians(a)) * 6.35) for a in range(8, 173, 12)]
    tube(inner, .52, knit, 3.4, taper=(.3, .72, .95))
    for o in set(bpy.data.objects) - made:
        if o.parent is None:
            o.parent = root
    root.location.z = .12
    studio(20, 19)
    return shoot(name, 17.6, 20.2, 8, .16, 760, below=.1)


ALL = {
    "phone-ios": lambda n: phone(n, 7.19, 15.0, 1.28, "alu", True),
    "phone-android": lambda n: phone(n, 7.2, 15.28, 1.02, "dark", False),
    "tablet": tablet, "laptop": laptop, "desktop": monitor, "headphones": headphones,
}
for n in ONLY or ALL:
    print("INFO", json.dumps({n: ALL[n](n)}), flush=True)
