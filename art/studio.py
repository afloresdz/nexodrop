"""Piezas comunes: luces, materiales, cámara y formas básicas. Unidades: centímetros."""
import math, os
import numpy as np
from PIL import Image, ImageFilter
import bpy
import bmesh
from bpy_extras.object_utils import world_to_camera_view
from mathutils import Vector

OUT, SAMPLES, RES = ".", 64, float(os.environ.get("RES", 1))
STUDIO_TURN = float(os.environ.get("GIRO", 0))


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
    e[0].color, e[1].color = (.32, .32, .33, 1), (.98, .98, 1, 1)
    e[0].position, e[1].position = .42, .8
    l.new(co.outputs["Generated"], sep.inputs[0]); l.new(sep.outputs["Z"], mp.inputs["Value"])
    l.new(mp.outputs[0], ramp.inputs[0]); l.new(ramp.outputs[0], n["Background"].inputs["Color"])
    n["Background"].inputs["Strength"].default_value = .42
    # Los reflejos salen de un estudio de verdad; la luz general sigue siendo el degradado.
    tex, turn, real = n.new("ShaderNodeTexEnvironment"), n.new("ShaderNodeMapping"), n.new("ShaderNodeBackground")
    tex.image = bpy.data.images.load(os.path.join(bpy.utils.resource_path("LOCAL"), "datafiles/studiolights/world/studio.exr"))
    turn.inputs["Rotation"].default_value = (0, 0, math.radians(STUDIO_TURN))
    l.new(co.outputs["Generated"], turn.inputs[0]); l.new(turn.outputs[0], tex.inputs[0]); l.new(tex.outputs[0], real.inputs["Color"])
    real.inputs["Strength"].default_value = .55
    path, mix = n.new("ShaderNodeLightPath"), n.new("ShaderNodeMixShader")
    l.new(path.outputs["Is Glossy Ray"], mix.inputs[0])
    l.new(n["Background"].outputs[0], mix.inputs[1]); l.new(real.outputs[0], mix.inputs[2])
    l.new(mix.outputs[0], n["World Output"].inputs["Surface"])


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
    """Hueco para la cámara, pero encendido para los reflejos: el metal recoge la luz de la pantalla."""
    m = bpy.data.materials.new("pantalla")
    m.use_nodes = True
    n, l = m.node_tree.nodes, m.node_tree.links
    n.clear()
    path, mix, light = n.new("ShaderNodeLightPath"), n.new("ShaderNodeMixShader"), n.new("ShaderNodeEmission")
    light.inputs["Color"].default_value, light.inputs["Strength"].default_value = (.8, .86, 1, 1), .62
    l.new(path.outputs["Is Camera Ray"], mix.inputs[0])
    l.new(light.outputs[0], mix.inputs[1]); l.new(n.new("ShaderNodeHoldout").outputs[0], mix.inputs[2])
    l.new(mix.outputs[0], n.new("ShaderNodeOutputMaterial").inputs["Surface"])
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


def expose(stops):
    """Los aparatos blancos necesitan menos luz para que se les vea el volumen."""
    bpy.context.scene.view_settings.exposure = stops


def light(at, target, size, power, color=(1, 1, 1), shadow=False):
    d = bpy.data.lights.new("l", "AREA")
    d.use_shadow = shadow
    d.shape, d.size, d.size_y, d.energy, d.color = "RECTANGLE", size[0], size[1], power, color
    o = bpy.data.objects.new("l", d)
    bpy.context.collection.objects.link(o)
    o.location = at
    o.rotation_euler = (Vector(target) - Vector(at)).to_track_quat("-Z", "Y").to_euler()


def studio(size, height, back=None):
    """Luz principal arriba a la izquierda, contraluces a los lados y suelo que solo recoge sombra.
    `back` es lo que se levanta detrás, como la tapa de un portátil: su sombra asomaría a los lados como una mancha
    suelta, así que no la da, y el suelo recibe una luz propia, cenital, que deja la sombra pegada a la base."""
    k = size * size
    light((-size*.55, -size*.75, size*2.1), (0, 0, height*.3), (size*1.7, size*1.7), 34*k, shadow=True)
    light((size*1.7, -size*.2, size*.9), (0, 0, height*.5), (size*.35, size*1.6), 11*k, (.98, .99, 1))
    light((-size*1.7, size*.5, size*.8), (0, 0, height*.5), (size*.3, size*1.5), 11*k)
    light((0, size*1.3, size*1.7), (0, 0, height*.3), (size*2, size*.5), 12*k)
    bpy.ops.mesh.primitive_plane_add(size=size*30)
    floor = bpy.context.object
    floor.is_shadow_catcher = True
    if back:
        for o in back.children_recursive:
            o.visible_shadow = o.visible_diffuse = False
        lamps = [o for o in bpy.data.objects if o.type == "LIGHT"]
        others = bpy.data.collections.new("sin suelo")
        others.objects.link(floor)
        others.collection_objects[0].light_linking.link_state = "EXCLUDE"
        for o in lamps:
            o.light_linking.receiver_collection = others
        only = bpy.data.collections.new("suelo")
        only.objects.link(floor)
        # La segunda no da sombra: aclara la primera, que si no sería negra.
        for power, casts in ((30*k, True), (16*k, False)):
            light((0, size*.3, size*1.3), (0, 0, 0), (size*1.6, size*1.3), power, shadow=casts)
            bpy.context.collection.objects[-1].light_linking.receiver_collection = only


def shoot(name, width, height, pitch, margin, res, screen=None, below=.12, lens=95, aim=None, scale=10., x=0.):
    """Encuadra `width`×`height` con margen y dice dónde cae la pantalla, en % de la imagen.
    `screen` es el contorno del hueco en el mundo; `scale`, los píxeles por centímetro en la app."""
    s = bpy.context.scene
    fw, fh = width * (1 + margin*2), height * (1 + margin + below)
    s.render.resolution_x = round(res * RES)
    s.render.resolution_y = round(res * RES * fh / fw)
    c = bpy.data.cameras.new("c")
    c.lens, c.sensor_width, c.sensor_fit = lens, 36, "HORIZONTAL"
    dist = fw * lens / 36
    o = bpy.data.objects.new("c", c)
    bpy.context.collection.objects.link(o)
    p = math.radians(pitch)
    look = Vector(aim or (x, 0, height * (1 + margin - below) / 2))
    o.location = look + Vector((0, -math.cos(p) * dist, math.sin(p) * dist))
    o.rotation_euler = (look - o.location).to_track_quat("-Z", "Y").to_euler()
    c.clip_end = 2000
    s.camera = o
    bpy.context.view_layer.update()
    info = {"px": round(fw * scale, 1)}
    if screen:
        q = [world_to_camera_view(s, o, v) for v in screen]
        xs, ys = [100 * v.x for v in q], [100 * (1 - v.y) for v in q]
        x0, y0, w, h = min(xs), min(ys), max(xs) - min(xs), max(ys) - min(ys)
        info["screen"] = [round(v, 3) for v in (x0, y0, w, h)]
        info["clip"] = [round(v, 1) for a, b in zip(xs, ys) for v in (100 * (a - x0) / w, 100 * (b - y0) / h)]
    s.render.filepath = f"{OUT}/{name}.png"
    bpy.ops.render.render(write_still=True)
    feather(s.render.filepath)
    return info


def specks(alpha):
    """Lo que no está unido a ninguna pieza de más de unos píxeles."""
    mask = np.asarray(alpha) > 60
    whole = Image.fromarray(mask).convert("L")
    grown = whole.filter(ImageFilter.MinFilter(5))
    count = 0
    while True:
        # Desde lo macizo se crece sin salirse de lo que hay, hasta que ya no cambia nada.
        grown = Image.fromarray(np.asarray(grown.filter(ImageFilter.MaxFilter(3))) & np.asarray(whole))
        now = np.count_nonzero(np.asarray(grown))
        if now == count: return mask & (np.asarray(grown) == 0)
        count = now


def feather(path, edge=.11):
    """La sombra se apaga antes de llegar al borde: así no se ve dónde acaba la imagen."""
    im = Image.open(path).convert("RGBA")
    a = np.asarray(im).astype(np.float32)
    h, w = a.shape[:2]
    # Motas sueltas en la sombra: fuera.
    alpha = im.getchannel("A")
    calm = np.asarray(alpha.filter(ImageFilter.MedianFilter(7))).astype(np.float32)
    loose = specks(alpha)
    # Los plásticos transparentes salen con grano: se alisa el color según su opacidad, sin tocar lo macizo.
    even = alpha.filter(ImageFilter.MedianFilter(5))
    clean = (np.asarray(even) > 24) & (np.asarray(even.filter(ImageFilter.MaxFilter(5))) < 225)
    kernel = np.exp(-np.arange(-4, 5)**2 / (2 * 1.6**2))
    kernel /= kernel.sum()
    along = lambda v, axis: np.apply_along_axis(np.convolve, axis, v, kernel, "same")
    soft = lambda v: along(along(v, 0), 1)
    part = a[..., 3] / 255
    thick = np.maximum(soft(part), .01)
    for i in range(3):
        a[..., i] = np.where(clean, soft(a[..., i] * part) / thick, a[..., i])
    a[..., 3] = np.where(clean, np.asarray(even.filter(ImageFilter.GaussianBlur(.6))).astype(np.float32), a[..., 3])
    a[..., 3] = np.where((a[..., 3] < 60) | loose, np.minimum(a[..., 3], calm), a[..., 3])
    ramp = lambda n, m: np.clip(np.minimum(np.arange(n) + .5, n - np.arange(n) - .5) / m, 0, 1)
    k = ramp(w, w * edge)[None, :] * np.maximum(ramp(h, w * edge)[:, None], (np.arange(h) < h / 2)[:, None])
    k = k * k * (3 - 2 * k)
    solid = a[..., 3:] > 250
    a[..., 3:] = np.where(solid, a[..., 3:], a[..., 3:] * k[..., None])
    Image.fromarray(a.round().astype(np.uint8)).save(path)


def screen(w, h, r, at, parent, grow=.12):
    """Hueco de la pantalla y, un poco mayor, el contorno que la app usará para recortar lo que dibuja detrás."""
    o = slab(w, h, .002, max(r, .02), 0, holdout(), at, parent=parent)
    bpy.context.view_layer.update()
    return [o.matrix_world @ Vector((x, 0, z)) for x, z in outline(w + grow*2, h + grow*2, r + grow, 4)]


def rgb(h):
    """Color de la web («#2f62ff») a lineal, que es como trabaja Blender."""
    return tuple(((int(h[i:i+2], 16)/255 + .055) / 1.055) ** 2.4 if int(h[i:i+2], 16) > 10 else int(h[i:i+2], 16)/255/12.92 for i in (1, 3, 5))


def alu(color, rough=.3):
    return mat("alu", rgb(color), rough, 1.)


def anodized(color):
    """Aluminio mate de portátil. Con el metal pulido, la carcasa solo refleja la pantalla y se queda negra a los lados."""
    return mat("anodizado", tuple(.63 * v for v in rgb(color)), .55, .55, Specular_IOR_Level=.35)


def matte(color, rough=.55, **kw):
    return mat("matte", rgb(color), rough, 0., Specular_IOR_Level=.3, **kw)


def gloss(color, rough=.18):
    return mat("gloss", rgb(color), rough, 0., Coat_Weight=.8, Coat_Roughness=.05)


def frost(color, rough=.42):
    """Cristal mate: color dentro y un velo de brillo muy suave."""
    return mat("esmerilado", rgb(color), rough, 0., Specular_IOR_Level=.4, Coat_Weight=.18, Coat_Roughness=.28)


def glow(color, power=3.):
    return mat("glow", (0, 0, 0), .5, 0., Emission_Color=(*rgb(color), 1), Emission_Strength=power)


def rainbow(width, power=2.4, axis="X", start=None):
    """Luz de colores a lo largo de X, como los teclados de juego."""
    m = mat("rgb", (0, 0, 0), .5)
    n, l = m.node_tree.nodes, m.node_tree.links
    co, sep, mp, hsv = n.new("ShaderNodeNewGeometry"), n.new("ShaderNodeSeparateXYZ"), n.new("ShaderNodeMapRange"), n.new("ShaderNodeCombineColor")
    hsv.mode = "HSV"
    start = -width/2 if start is None else start
    mp.inputs["From Min"].default_value, mp.inputs["From Max"].default_value = start, start + width
    mp.inputs["To Min"].default_value, mp.inputs["To Max"].default_value = .98, .5
    hsv.inputs[1].default_value, hsv.inputs[2].default_value = .88, 1
    l.new(co.outputs["Position"], sep.inputs[0]); l.new(sep.outputs[axis], mp.inputs["Value"])
    l.new(mp.outputs[0], hsv.inputs[0]); l.new(hsv.outputs[0], n["Principled BSDF"].inputs["Emission Color"])
    n["Principled BSDF"].inputs["Emission Strength"].default_value = power
    return m


def mesh_fabric(color, scale=7.):
    """Punto o tela: relieve fino y brillo de fibra."""
    m = mat("tela", rgb(color), .95, 0., Sheen_Weight=.5, Sheen_Roughness=.4)
    n, l = m.node_tree.nodes, m.node_tree.links
    t, b = n.new("ShaderNodeTexNoise"), n.new("ShaderNodeBump")
    t.inputs["Scale"].default_value, b.inputs["Strength"].default_value, b.inputs["Distance"].default_value = scale * 3, .5, .05
    l.new(t.outputs[0], b.inputs["Height"]); l.new(b.outputs[0], n["Principled BSDF"].inputs["Normal"])
    return m


def leather(color):
    """Cuero o vinilo: grano fino en relieve."""
    m = matte(color, .48)
    n, l = m.node_tree.nodes, m.node_tree.links
    t, b = n.new("ShaderNodeTexVoronoi"), n.new("ShaderNodeBump")
    t.inputs["Scale"].default_value, b.inputs["Strength"].default_value, b.inputs["Distance"].default_value = 9, .35, .03
    co = n.new("ShaderNodeTexCoord"); l.new(co.outputs["Object"], t.inputs["Vector"])
    l.new(t.outputs[0], b.inputs["Height"]); l.new(b.outputs[0], n["Principled BSDF"].inputs["Normal"])
    return m


def clear(color="#ffffff", alpha=.22, rough=.05):
    """Plástico transparente: deja ver lo de dentro sin pagar la refracción."""
    return mat("clear", rgb(color), rough, 0., Alpha=alpha, Coat_Weight=1.)


def tint(alpha=.14):
    """Cristal ahumado: apenas tapa y solo devuelve reflejos."""
    return mat("cristal", (.004, .005, .007), .04, 0., Alpha=alpha)


def black():
    return mat("glass", (.0022, .0022, .0028), .12, 0., Specular_IOR_Level=.16)


def lens_glass():
    return mat("lens", (.002, .003, .01), .03, 0., Coat_Weight=1.)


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


# ——— Formas libres ———

def solid(verts, faces, m, parent=None, smooth=True):
    me = bpy.data.meshes.new("s")
    me.from_pydata(verts, [], faces)
    me.materials.append(m)
    bm = bmesh.new(); bm.from_mesh(me)
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    bm.to_mesh(me); bm.free()
    for p in me.polygons:
        p.use_smooth = smooth and len(p.vertices) < 5
    o = bpy.data.objects.new("s", me)
    bpy.context.collection.objects.link(o)
    o.parent = parent
    return o


def loft(rings, m, parent=None, closed=False):
    """Une contornos con el mismo número de puntos; `closed` cierra el último con el primero."""
    n, k = len(rings[0]), len(rings)
    faces = [(j*n + i, j*n + (i+1) % n, ((j+1) % k)*n + (i+1) % n, ((j+1) % k)*n + i) for j in range(k if closed else k - 1) for i in range(n)]
    if not closed:
        faces += [tuple(range(n)), tuple(range((k-1)*n, k*n))]
    return solid([v for r in rings for v in r], faces, m, parent)


def ring_at(w, h, r, y, inset, n=16):
    r = max(min(r, w/2 - .001, h/2 - .001) - inset, .02)
    return [(x, y, z) for x, z in outline(w - inset*2, h - inset*2, r, n, 2.2)]


def pillow(w, h, r, y0, y1, m, front=(.3, .3), back=(.3, .3), parent=None, steps=9, n=16):
    """Volumen de cantos muy redondos entre `y0` (delante) e `y1`. Cada canto es (cuánto entra, cuánto dura)."""
    arc = [math.pi/2 * i / steps for i in range(steps + 1)]
    rings = [ring_at(w, h, r, y0 + front[1] * (1 - math.cos(b)), front[0] * (1 - math.sin(b)), n) for b in arc]
    rings += [ring_at(w, h, r, y1 - back[1] * (1 - math.cos(b)), back[0] * (1 - math.sin(b)), n) for b in arc[::-1]]
    return loft(rings, m, parent)


def cushion(w, h, r, y, thick, depth, m, parent=None, steps=20, n=18):
    """Almohadilla con hueco: un tubo grueso que recorre el contorno."""
    rings = []
    for i in range(steps):
        a = math.tau * i / steps
        c, s = math.cos(a), math.sin(a)
        rings.append(ring_at(w, h, r, y + depth/2 * math.copysign(abs(s) ** .8, s), thick/2 * (1 - math.copysign(abs(c) ** .8, c)), n))
    return loft(rings, m, parent, True)


def smooth_path(points, n=60):
    """Curva suave (Catmull-Rom) que pasa por los puntos."""
    p = [Vector(v) for v in points]
    p = [p[0]*2 - p[1]] + p + [p[-1]*2 - p[-2]]
    out = []
    for k in range(n + 1):
        t = k / n * (len(p) - 3)
        i = min(int(t), len(p) - 4); t -= i
        a, b, c, d = p[i:i+4]
        out.append(.5 * (2*b + (c - a)*t + (2*a - 5*b + 4*c - d)*t*t + (3*b - a - 3*c + d)*t**3))
    return out


def sweep(points, size, m, side=(0, 1, 0), k=3., parent=None, n=60, seg=36, round_ends=True):
    """Banda de sección redondeada a lo largo de un camino. `size(t)` da (ancho según `side`, grueso)."""
    path = smooth_path(points, n)
    size = size if callable(size) else (lambda t, s=size: s)
    rings = []
    def ring(i, scale=1., push=0.):
        t = (path[min(i+1, n)] - path[max(i-1, 0)]).normalized()
        u = (Vector(side) - t * Vector(side).dot(t)).normalized()
        v = t.cross(u)
        w, d = size(i / n)
        c = path[i] + t * push
        pts = []
        for j in range(seg):
            a = math.tau * j / seg
            ca, sa = math.cos(a), math.sin(a)
            pts.append(tuple(c + u * (w/2*scale * math.copysign(abs(ca) ** (2/k), ca)) + v * (d/2*scale * math.copysign(abs(sa) ** (2/k), sa))))
        return pts
    if round_ends:
        d = size(0)[1] / 2
        rings += [ring(0, math.sin(a) * .5 + .5, -d * math.cos(a)) for a in (.12, .5, .9, 1.25)]
    rings += [ring(i) for i in range(n + 1)]
    if round_ends:
        d = size(1)[1] / 2
        rings += [ring(n, math.sin(a) * .5 + .5, d * math.cos(a)) for a in (1.25, .9, .5, .12)]
    return loft(rings, m, parent)


def circle(r, cx=0., cz=0., n=64):
    return [(cx + math.cos(math.tau*i/n)*r, cz + math.sin(math.tau*i/n)*r) for i in range(n)]


def plate(shape, d, m, at=(0, 0, 0), rot=(0, 0, 0), parent=None, holes=(), bevel=.04):
    """Chapa plana en XZ con agujeros de verdad."""
    c = bpy.data.curves.new("c", "CURVE")
    c.dimensions, c.fill_mode, c.extrude, c.bevel_depth, c.bevel_resolution = "2D", "BOTH", max(d/2 - bevel, 0), bevel, 2
    for pts in (shape, *holes):
        s = c.splines.new("POLY")
        s.points.add(len(pts) - 1)
        for p, (x, z) in zip(s.points, pts):
            p.co = (x, z, 0, 1)
        s.use_cyclic_u = True
    c.materials.append(m)
    o = bpy.data.objects.new("c", c)
    bpy.context.collection.objects.link(o)
    e = empty(at, rot); e.parent = parent
    o.rotation_euler, o.parent = (math.pi/2, 0, 0), e
    return e


def perforated(color, pitch=.6, hole=.36, rough=.5, metal=0., axes="XZ"):
    """Chapa perforada al tresbolillo: agujeros que dejan ver lo de detrás."""
    m = mat("rejilla", rgb(color), rough, metal)
    n, l = m.node_tree.nodes, m.node_tree.links
    co, sep = n.new("ShaderNodeTexCoord"), n.new("ShaderNodeSeparateXYZ")
    l.new(co.outputs["Object"], sep.inputs[0])
    def op(kind, a, b=None):
        o = n.new("ShaderNodeMath"); o.operation = kind
        for i, v in enumerate((a, b)):
            if v is None: continue
            if isinstance(v, (int, float)): o.inputs[i].default_value = v
            else: l.new(v, o.inputs[i])
        return o.outputs[0]
    u, v = sep.outputs[axes[0]], sep.outputs[axes[1]]
    def dots(du, dv):
        a = op("SUBTRACT", op("FLOORED_MODULO", op("ADD", u, du), pitch), pitch/2)
        b = op("SUBTRACT", op("FLOORED_MODULO", op("ADD", v, dv), pitch*1.732), pitch*.866)
        return op("SQRT", op("ADD", op("MULTIPLY", a, a), op("MULTIPLY", b, b)))
    near = op("MINIMUM", dots(0, 0), dots(pitch/2, pitch*.866))
    l.new(op("GREATER_THAN", near, hole/2), n["Principled BSDF"].inputs["Alpha"])
    return m


def organic(objects, m, voxel=.05, relax=14, parent=None):
    """Funde varias piezas en una sola forma continua, como si fuera moldeada."""
    bpy.context.view_layer.update()
    dg = bpy.context.evaluated_depsgraph_get()
    bm = bmesh.new()
    for o in objects:
        me = bpy.data.meshes.new_from_object(o.evaluated_get(dg))
        me.transform(o.matrix_world); bm.from_mesh(me)
    me = bpy.data.meshes.new("o"); bm.to_mesh(me); bm.free()
    for o in objects:
        bpy.data.objects.remove(o)
    me.materials.clear(); me.materials.append(m)
    o = bpy.data.objects.new("o", me)
    bpy.context.collection.objects.link(o)
    r = o.modifiers.new("r", "REMESH"); r.mode, r.voxel_size, r.use_smooth_shade = "VOXEL", voxel, True
    s = o.modifiers.new("s", "SMOOTH"); s.factor, s.iterations = .5, relax
    o.parent = parent
    return o


def font(size):
    from PIL import ImageFont
    return ImageFont.truetype(os.path.join(bpy.utils.resource_path("LOCAL"), "datafiles/fonts/Inter.woff2"), size)


def decal(im, w, h, color, at, rot=(0, 0, 0), parent=None, power=0., rough=.5):
    """Serigrafía: pinta la imagen en gris `im` (blanco = tinta) sobre una lámina en XZ que mira a -Y."""
    a = np.asarray(im.convert("L"), np.float32)[::-1] / 255
    px = np.ones((*a.shape, 4), np.float32); px[..., 0] = px[..., 1] = px[..., 2] = a
    b = bpy.data.images.new("d", a.shape[1], a.shape[0], float_buffer=False)
    b.colorspace_settings.name = "Non-Color"
    b.pixels.foreach_set(px.ravel()); b.update(); b.pack()
    m = glow(color, power) if power else mat("tinta", rgb(color), rough)
    n, l = m.node_tree.nodes, m.node_tree.links
    t = n.new("ShaderNodeTexImage"); t.image = b
    l.new(t.outputs["Color"], n["Principled BSDF"].inputs["Alpha"])
    o = solid([(-w/2, 0, -h/2), (w/2, 0, -h/2), (w/2, 0, h/2), (-w/2, 0, h/2)], [(0, 1, 2, 3)], m, parent, False)
    uv = o.data.uv_layers.new()
    for i, c in enumerate(((0, 0), (1, 0), (1, 1), (0, 1))):
        for loop in o.data.loops:
            if loop.vertex_index == i: uv.data[loop.index].uv = c
    o.location, o.rotation_euler = at, rot
    o.visible_shadow = False
    return o


def lettering(text, size=120):
    from PIL import ImageDraw
    f = font(size)
    x0, y0, x1, y1 = f.getbbox(text)
    im = Image.new("L", (x1 - x0 + 8, y1 - y0 + 8), 0)
    ImageDraw.Draw(im).text((4 - x0, 4 - y0), text, 255, f)
    return im


def lathe(profile, m, at=(0, 0, 0), rot=(0, 0, 0), parent=None, n=48, closed=False):
    """Sólido de revolución alrededor de Y; `profile` son pares (radio, y). `closed` hace un aro."""
    o = loft([[(math.cos(math.tau*i/n)*max(r, .001), y, math.sin(math.tau*i/n)*max(r, .001)) for i in range(n)] for r, y in profile], m, parent, closed)
    o.location, o.rotation_euler = at, rot
    return o
