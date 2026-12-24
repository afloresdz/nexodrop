"""Icono de Nexo: dos eslabones entrelazados sobre una placa. Uso: python icon.py <salida.png> [muestras] [android]

Android recorta el icono con la forma que elija cada marca: ahí la placa llena la imagen y los eslabones van más al centro."""
import math, sys
import bpy
import bmesh
from mathutils import Vector

OUT, SAMPLES = sys.argv[1], int(sys.argv[2]) if len(sys.argv) > 2 else 64
FULL = "android" in sys.argv
bpy.ops.wm.read_factory_settings(use_empty=True)
s = bpy.context.scene
s.render.engine = "CYCLES"
s.cycles.samples, s.cycles.use_denoising, s.cycles.denoiser = SAMPLES, True, "OPENIMAGEDENOISE"
s.render.resolution_x = s.render.resolution_y = 1024
s.render.film_transparent = True
s.view_settings.view_transform = "Standard"
w = bpy.data.worlds.new("w"); s.world = w; w.use_nodes = True
w.node_tree.nodes["Background"].inputs["Color"].default_value = (.86, .9, 1, 1)
w.node_tree.nodes["Background"].inputs["Strength"].default_value = .62


def mat(top, low, rough, coat):
    m = bpy.data.materials.new("m"); m.use_nodes = True
    n, l = m.node_tree.nodes, m.node_tree.links
    p = n["Principled BSDF"]
    co, sep, mr, r = n.new("ShaderNodeNewGeometry"), n.new("ShaderNodeSeparateXYZ"), n.new("ShaderNodeMapRange"), n.new("ShaderNodeValToRGB")
    mr.inputs["From Min"].default_value, mr.inputs["From Max"].default_value = -3.4, 3.4
    l.new(co.outputs["Position"], sep.inputs[0]); l.new(sep.outputs["Y"], mr.inputs["Value"])
    l.new(mr.outputs[0], r.inputs[0]); l.new(r.outputs[0], p.inputs["Base Color"])
    r.color_ramp.elements[0].color, r.color_ramp.elements[1].color = (*low, 1), (*top, 1)
    p.inputs["Roughness"].default_value, p.inputs["Coat Weight"].default_value = rough, coat
    p.inputs["Coat Roughness"].default_value = .08
    return m


def plate(size, d, m):
    pts, k = [], 5.0
    for i in range(400):
        a = math.tau * i / 400
        c, t = math.cos(a), math.sin(a)
        pts.append((size * math.copysign(abs(c) ** (2/k), c), size * math.copysign(abs(t) ** (2/k), t)))
    me = bpy.data.meshes.new("p"); bm = bmesh.new()
    f = bm.faces.new([bm.verts.new((x, y, -d)) for x, y in pts])
    e = bmesh.ops.extrude_face_region(bm, geom=[f])
    bmesh.ops.translate(bm, verts=[v for v in e["geom"] if isinstance(v, bmesh.types.BMVert)], vec=(0, 0, d))
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    bm.to_mesh(me); bm.free()
    o = bpy.data.objects.new("p", me); bpy.context.collection.objects.link(o); me.materials.append(m)
    b = o.modifiers.new("b", "BEVEL"); b.width, b.segments, b.limit_method = .12, 6, "ANGLE"
    for p in me.polygons: p.use_smooth = True
    o.modifiers.new("n", "WEIGHTED_NORMAL")


def link(cx, tilt, m, L=.98, R=1.08, tube=.5):
    c = bpy.data.curves.new("l", "CURVE"); c.dimensions, c.bevel_depth, c.bevel_resolution = "3D", tube, 16
    pts = [(cx + L + R * math.cos(a), R * math.sin(a)) for a in [math.radians(-90 + 180 * i / 24) for i in range(25)]]
    pts += [(cx - L + R * math.cos(a), R * math.sin(a)) for a in [math.radians(90 + 180 * i / 24) for i in range(25)]]
    sp = c.splines.new("POLY"); sp.points.add(len(pts) - 1)
    for p, (x, y) in zip(sp.points, pts):
        p.co = (x, y, .74 + tilt * y, 1)
    sp.use_cyclic_u, sp.use_smooth = True, True
    o = bpy.data.objects.new("l", c); bpy.context.collection.objects.link(o)
    o.rotation_euler = (0, 0, math.radians(38)); c.materials.append(m)


lin = lambda h: [((int(h[i:i+2], 16)/255 + .055) / 1.055) ** 2.4 for i in (1, 3, 5)]
plate(9 if FULL else 4.1, .5, mat(lin("#ffffff"), lin("#d9dce6"), .35, .3))
link(-1.34, .5, mat(lin("#4d86ff"), lin("#1238e0"), .22, 1))
link(1.34, -.5, mat(lin("#ff8a4a"), lin("#f0340f"), .22, 1))


def light(at, size, power, color=(1, 1, 1)):
    d = bpy.data.lights.new("l", "AREA"); d.size, d.energy, d.color = size, power, color
    o = bpy.data.objects.new("l", d); bpy.context.collection.objects.link(o)
    o.location, o.rotation_euler = at, (-Vector(at)).to_track_quat("-Z", "Y").to_euler()


light((-4, 7, 9), 4, 900); light((6, -3, 7), 5, 160, (.9, .94, 1))
c = bpy.data.cameras.new("c"); c.type, c.ortho_scale = "ORTHO", 13 if FULL else 10.2
o = bpy.data.objects.new("c", c); bpy.context.collection.objects.link(o); o.location = (0, 0, 20); s.camera = o
s.render.filepath = OUT
bpy.ops.render.render(write_still=True)
