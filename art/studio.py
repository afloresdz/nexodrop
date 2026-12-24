"""Piezas comunes: luces, materiales, cámara y formas básicas. Unidades: centímetros."""
import math, os
import numpy as np
from PIL import Image
import bpy
import bmesh
from bpy_extras.object_utils import world_to_camera_view
from mathutils import Vector

OUT, SAMPLES, RES = ".", 64, float(os.environ.get("RES", 1))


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


def matte(color, rough=.55, **kw):
    return mat("matte", rgb(color), rough, 0., Specular_IOR_Level=.3, **kw)


def gloss(color, rough=.18):
    return mat("gloss", rgb(color), rough, 0., Coat_Weight=.8, Coat_Roughness=.05)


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
