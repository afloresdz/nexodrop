"""Fondos de pantalla de los equipos: láminas curvas con luz real. Uso: python wallpapers.py <salida> [muestras] [n…]"""
import math, random, sys
import bpy
from mathutils import Vector

OUT, SAMPLES, ONLY = sys.argv[1], int(sys.argv[2]) if len(sys.argv) > 2 else 48, [int(x) for x in sys.argv[3:]]
#        fondo → láminas, del fondo hacia delante
LOOKS = [
    ("azul",     ["#0b1a6b", "#1531c9", "#2f62ff", "#5c93ff", "#a9ccff", "#ff9a6b"], "fan"),
    ("naranja",  ["#7a1408", "#d42a10", "#ff5a1f", "#ff8a3c", "#ffc27a", "#ffe7c4"], "wave"),
    ("verde",    ["#04352c", "#067a5b", "#12b886", "#5fdcae", "#c5f5d8", "#ffd84d"], "rings"),
    ("magenta",  ["#4a0530", "#a80d5c", "#ee2f7b", "#ff74a4", "#ffb8cb", "#ffe3d6"], "fan"),
    ("grafito",  ["#101216", "#23262d", "#454b57", "#7d8592", "#c3c9d2", "#ff4b2e"], "wave"),
    ("amarillo", ["#7a4300", "#d98200", "#ffb400", "#ffd23f", "#ffeb9c", "#2f62ff"], "rings"),
]


def lin(h):
    v = [int(h[i:i+2], 16) / 255 for i in (1, 3, 5)]
    return [(c / 12.92 if c <= .04045 else ((c + .055) / 1.055) ** 2.4) for c in v]


def sheet(fn, nu, nv, a, b, thick=.03):
    verts = [fn(i / nu, j / nv) for j in range(nv + 1) for i in range(nu + 1)]
    w = nu + 1
    faces = [(j*w+i, j*w+i+1, (j+1)*w+i+1, (j+1)*w+i) for j in range(nv) for i in range(nu)]
    me = bpy.data.meshes.new("s")
    me.from_pydata(verts, [], faces)
    for p in me.polygons:
        p.use_smooth = True
    uv = me.uv_layers.new()
    for l in me.loops:
        k = l.vertex_index
        uv.data[l.index].uv = ((k % w) / nu, (k // w) / nv)
    o = bpy.data.objects.new("s", me)
    bpy.context.collection.objects.link(o)
    m = bpy.data.materials.new("s")
    m.use_nodes = True
    n, l = m.node_tree.nodes, m.node_tree.links
    p = n["Principled BSDF"]
    r, u, sep = n.new("ShaderNodeValToRGB"), n.new("ShaderNodeUVMap"), n.new("ShaderNodeSeparateXYZ")
    l.new(u.outputs[0], sep.inputs[0]); l.new(sep.outputs["Y"], r.inputs[0]); l.new(r.outputs[0], p.inputs["Base Color"])
    r.color_ramp.elements[0].color, r.color_ramp.elements[1].color = (*a, 1), (*b, 1)
    p.inputs["Roughness"].default_value = .42
    p.inputs["Sheen Weight"].default_value = .25
    me.materials.append(m)
    s = o.modifiers.new("g", "SOLIDIFY"); s.thickness = thick
    b_ = o.modifiers.new("b", "BEVEL"); b_.width, b_.segments = thick * .45, 3
    return o


def build(i):
    name, cols, kind = LOOKS[i]
    rnd = random.Random(40 + i * 7)
    c = [lin(h) for h in cols]
    n = 13 if kind == "fan" else 9
    for k in range(n):
        t = k / (n - 1)
        j = min(int(t * 4.999), 4)
        a, b = c[j], c[min(j + 1, 4)]
        if kind == "fan":
            a, b = c[min(j, 2)] if k % 3 else c[1], c[min(j + 1, 4)] if k != 4 else c[5]
        if k == n - 3 and kind != "fan":
            a, b = c[5], [min(1, v * 1.15) for v in c[5]]
        z = k * .34
        if kind == "wave":
            ph, am = rnd.uniform(0, 1.2) + k * .33, 1.0 + .25 * math.sin(k)
            def fn(u, v, z=z, k=k, ph=ph, am=am):
                x = -9 + 18 * u
                edge = 5.6 - k * 1.28 + am * math.sin(x * .42 + ph) + .35 * math.sin(x * .9 + ph * 2)
                y = edge - 9 * (1 - v)
                return (x, y, z + 1.0 * v ** 5 + .25 * math.sin(x * .4 + k))
        elif kind == "fan":
            def fn(u, v, z=z, k=k):
                # Pétalo: de la base (v=0) a la punta, con la sección abombada.
                turn = math.radians(172 - k * 13.2)
                side = (u - .5) * 2
                wide = 3.1 * math.sin(math.pi * min(1, .1 + v * .9)) ** .55 * (1 - .15 * v)
                L, S = .5 + 13.2 * v, side * wide + 1.5 * math.sin(v * 2.2)
                x, y = L * math.cos(turn) - S * math.sin(turn), L * math.sin(turn) + S * math.cos(turn)
                return (x + 2.4, y - 5.9, z * .62 + .75 * (1 - side * side) + .55 * v * side)
        else:
            rr = 10.8 - k * 1.13
            def fn(u, v, z=z, k=k, rr=rr):
                ang = u * math.tau
                r_ = rr * (v ** .8) * (1 + .055 * math.sin(3 * ang + k * .55))
                return (3.6 + k * .1 + math.cos(ang) * r_, -3.2 + k * .16 + math.sin(ang) * r_, z + .9 * v ** 8)
        sheet(fn, 220, 60, a, b)
    bpy.ops.mesh.primitive_plane_add(size=80, location=(0, 0, -.4))
    m = bpy.data.materials.new("f"); m.use_nodes = True
    m.node_tree.nodes["Principled BSDF"].inputs["Base Color"].default_value = (*c[0], 1)
    bpy.context.object.data.materials.append(m)


def light(at, size, power, color=(1, 1, 1)):
    d = bpy.data.lights.new("l", "AREA")
    d.size, d.energy, d.color = size, power, color
    o = bpy.data.objects.new("l", d)
    bpy.context.collection.objects.link(o)
    o.location = at
    o.rotation_euler = (-Vector(at)).to_track_quat("-Z", "Y").to_euler()


for i in ONLY or range(len(LOOKS)):
    bpy.ops.wm.read_factory_settings(use_empty=True)
    s = bpy.context.scene
    s.render.engine = "CYCLES"
    s.cycles.samples, s.cycles.use_denoising, s.cycles.denoiser = SAMPLES, True, "OPENIMAGEDENOISE"
    s.render.resolution_x, s.render.resolution_y = 1200, 760
    s.view_settings.view_transform = "Standard"
    w = bpy.data.worlds.new("w"); s.world = w; w.use_nodes = True
    w.node_tree.nodes["Background"].inputs["Color"].default_value = (.8, .87, 1, 1)
    w.node_tree.nodes["Background"].inputs["Strength"].default_value = .55
    build(i)
    light((-9, 9, 12), 3.6, 3000, (1, .96, .9))
    light((12, -6, 9), 7, 420, (.85, .9, 1))
    c = bpy.data.cameras.new("c"); c.type, c.ortho_scale = "ORTHO", 13.4
    o = bpy.data.objects.new("c", c); bpy.context.collection.objects.link(o)
    o.location = (0, 0, 30); s.camera = o
    s.render.filepath = f"{OUT}/fondo-{i}.png"
    bpy.ops.render.render(write_still=True)
