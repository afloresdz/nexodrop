"""Torres de PC. En la caja, X es el ancho (el cristal mira a +X), -Y el frontal y Z sube."""
from studio import *
from desktops import display

GAP = 3.4  # Aire entre el monitor y la caja: tienen que leerse como dos piezas.


def blades(r0, r1, m, parent, count=9, chord=.86, sweep=.62, pitch=1.5):
    """Aspas curvadas, con torsión, como las de un ventilador de 120."""
    nu, nv = 9, 5
    for b in range(count):
        verts = []
        for i in range(nu):
            u = i / (nu - 1)
            rad = r0 + (r1 - r0) * u
            for j in range(nv):
                v = j / (nv - 1) - .5
                a = math.tau * b / count + sweep * u * u + math.tau / count * chord * v
                verts.append((math.cos(a) * rad, v * pitch * (1 - .35*u) + .12 * math.cos(v * math.pi), math.sin(a) * rad))
        faces = [(i*nv + j, i*nv + j + 1, (i+1)*nv + j + 1, (i+1)*nv + j) for i in range(nu - 1) for j in range(nv - 1)]
        o = solid(verts, faces, m, parent)
        t = o.modifiers.new("t", "SOLIDIFY"); t.thickness = .12


def fan(at, s, parent, light=None, frame="#1a1b1f", blade="#26282d", rot=(0, 0, 0), glow_blades=None, depth=2.5):
    """Ventilador de lado `s`: marco cuadrado, aro de luz y aspas."""
    o = empty(at, rot); o.parent = parent
    r = s/2 * .93
    dark = matte(frame, .5)
    plate(outline(s, s, s*.07, 5), depth, dark, parent=o, holes=[circle(r)], bevel=.08)
    if light:
        plate(circle(r + .02), .5, light, (0, -depth/2 + .3, 0), parent=o, holes=[circle(r - s*.035)], bevel=.1)
    blades(s*.17, r*.93, glow_blades or matte(blade, .42), o)
    cyl(s*.18, 1.7, matte(blade, .4), (0, -.1, 0), parent=o, bevel=.2)
    cyl(s*.13, .05, alu("#8d9199", .3), (0, -.98, 0), parent=o)
    for x in (-1, 1):
        for z in (-1, 1):
            cyl(s*.022, .06, matte("#050506"), (x*s*.44, -depth/2 - .02, z*s*.44), parent=o)
    return o


def lit_blade(color, power):
    """Aspa blanca translúcida que recoge la luz del aro."""
    m = mat("aspa", rgb("#dfe4ee"), .35, 0., Alpha=.62)
    b = m.node_tree.nodes["Principled BSDF"]
    if color == "rgb":
        g = SPECTRUM(power)
        l = m.node_tree.links
        src = g.node_tree
        # Mismo degradado que los aros, copiado en este material.
        n = m.node_tree.nodes
        co, sep, mp, hsv = n.new("ShaderNodeNewGeometry"), n.new("ShaderNodeSeparateXYZ"), n.new("ShaderNodeMapRange"), n.new("ShaderNodeCombineColor")
        hsv.mode = "HSV"
        for k in ("From Min", "From Max", "To Min", "To Max"):
            mp.inputs[k].default_value = next(x for x in src.nodes if x.type == "MAP_RANGE").inputs[k].default_value
        hsv.inputs[1].default_value, hsv.inputs[2].default_value = .72, 1
        l.new(co.outputs["Position"], sep.inputs[0]); l.new(sep.outputs["Z"], mp.inputs["Value"])
        l.new(mp.outputs[0], hsv.inputs[0]); l.new(hsv.outputs[0], b.inputs["Emission Color"])
    else:
        b.inputs["Emission Color"].default_value = (*rgb(color), 1)
    b.inputs["Emission Strength"].default_value = power
    return m


def SPECTRUM(power, height=46):
    return rainbow(height, power, "Z", 2)


def heatsink(w, h, d, m, at, parent, fins=5):
    slab(w, h, d, .25, .12, m, at, parent=parent, seg=3)
    for i in range(fins):
        x = at[0] - w/2 + w * (i + .5) / fins
        slab(.14, h*.8, .06, .05, 0, matte("#08080a"), (x, at[1] - d/2 - .01, at[2]), parent=parent)


def inside(root, w, h, d, accent, white, shroud, lit):
    """Placa, memoria, refrigeración, gráfica y fuente, vistas por el cristal."""
    e = empty((-w/2 + 2.6, 0, 0), (0, 0, math.pi/2)); e.parent = root   # X: del frontal al fondo; -Y: hacia el cristal
    tone = lambda a, b: a if white else b
    pcb, metal, dark = matte(tone("#b9bdc4", "#202226"), .55), alu(tone("#e9eaec", "#8b8e94"), .34), matte(tone("#c3c7ce", "#1c1e22"), .45)
    black_ = matte(tone("#eceef1", "#101114"), .4)
    bx, bz = d/2 - 1.6 - 12.2, h/2 - 4.6 - 15.2                          # Placa ATX: 24,4 × 30,5
    if h < 40: bz = h/2 - 3.5 - 15.2
    slab(24.4, 30.5, .3, .2, .03, pcb, (bx, -.2, bz), parent=e)
    P = lambda x, z, y=0.: (bx - 12.2 + x, y, bz + 15.25 - z)             # Desde la esquina superior delantera de la placa
    heatsink(3.2, 11.5, 3.4, metal, P(21.6, 6.6, -2.1), e, 0)
    slab(2.2, .28, .06, .1, 0, accent, P(21.6, 3., -3.84), parent=e)
    heatsink(10.5, 2.6, 2.6, metal, P(13.4, 1.9, -1.7), e, 9)
    for z, l in ((16.4, 11.), (21.4, 11.), (25.6, 9.)):
        heatsink(l, 2.5, .9, metal, P(13., z, -.8), e, 0)
    slab(6.2, 6.2, 1.1, .5, .2, metal, P(4.2, 22.4, -.9), parent=e)
    # Memoria: cuatro módulos con el canto iluminado.
    for k in range(4):
        x = 5.9 - k*.95
        slab(.62, 13.2, 3.6, .1, .06, black_, P(x, 7.6, -2.1), parent=e)
        slab(.62, 13.2, .7, .12, .1, accent, P(x, 7.6, -4.2), parent=e, seg=3)
    # Bomba de la refrigeración, con su pantalla redonda, y los tubos hasta el radiador de arriba.
    c = P(13.4, 7.6)
    cyl(3.7, 5., black_, (c[0], -2.8, c[2]), parent=e, bevel=.35)
    plate(circle(3.35), .16, accent, (c[0], -5.34, c[2]), parent=e, holes=[circle(3.05)], bevel=.03)
    cyl(2.9, .06, matte("#050608", .1), (c[0], -5.34, c[2]), parent=e)
    plate(circle(1.75), .05, accent, (c[0], -5.4, c[2]), parent=e, holes=[circle(1.58)], bevel=.01)
    rubber = matte(tone("#d5d8dd", "#0c0d0f"), .65)
    for k in (0, 1):
        sweep([(c[0] - 3.2, -3.4, c[2] - .8 + k*1.7), (c[0] - 6.4, -4.8 - k*.8, c[2] - .2 + k*2.), (c[0] - 9.6 - k*.6, -7.4 - k, c[2] + 4.2 + k*1.4),
               (c[0] - 9.8 - k*1.6, -7.4 - k, h/2 - 5.4), (c[0] - 9.8 - k*1.6, -7.4 - k, h/2 - 4)], (1.15, 1.15), rubber, k=2, parent=e, seg=16)
    rl = min(d - 4, 38.)
    slab(rl, 2.7, 12, .3, .1, black_, (0, -w/2 + 2.6, h/2 - 2.3), parent=e)
    for i in range(3 if rl > 34 else 2):
        n = 3 if rl > 34 else 2
        fan(((i - (n-1)/2)*12.1, -w/2 + 2.6, h/2 - 5.), 12, e, accent, tone("#eceef1", "#17181b"), rot=(-math.pi/2, 0, 0), glow_blades=lit)
    # Ventilador trasero.
    fan((d/2 - 2.4, -7.6, h/2 - 11.4), 12, e, accent, tone("#eceef1", "#17181b"), rot=(0, 0, -math.pi/2), glow_blades=lit)
    # Gráfica: 31 cm, con la placa trasera hacia arriba y el canto con su tira de luz.
    gl = min(31., d - 8)
    gx, gz = d/2 - 1.9 - gl/2, bz + 15.25 - 17.6
    g = empty((gx, -7.4, gz)); g.parent = e
    body, trim = matte(tone("#f0f1f4", "#1d1f24"), .36), alu(tone("#cfd2d8", "#777b84"), .3)
    slab(gl, 5.6, 13., .7, .35, body, parent=g, seg=5)
    slab(gl - .6, .3, 12.6, .2, .08, trim, (0, 0, 2.9), parent=g)
    plate(outline(gl*.92, 3.6, .7), .12, trim, (-.4, -6.5, -.5), parent=g, holes=[outline(gl*.92 - .7, 2.9, .5)], bevel=.03)
    for i in range(11):
        slab(.9, 2.2, .08, .2, 0, matte("#060607"), (-gl*.4 + i*1.3, -6.5, -.5), (0, math.radians(18), 0), g)
    slab(gl*.34, .55, .12, .25, .03, accent, (gl*.22, -6.56, -.5), parent=g)
    for i in range(3):
        sweep([(gx - 1.2 + i*.8, -14.2, gz + .6), (gx - 1.4 + i*.8, -15.6, gz - 1.6), (gx - 3. + i*.7, -12.5, gz - 7.), (gx - 6 + i*.6, -4., gz - 10)], (.55, .55), rubber, k=2, parent=e, seg=10, n=30)
    # Mazo de la placa.
    for i in range(6):
        z = P(0, 12.5 + i*.75)[2]
        sweep([(bx - 12.4, -1.2, z), (bx - 13.4, -2.2, z - .1), (bx - 15., -1.4, z - .3), (bx - 15.8, .6, z - .3)], (.55, .55), rubber, k=2, parent=e, seg=10, n=24)
    if shroud:
        box = matte(tone("#e6e8eb", "#202227"), .5)
        slab(d - 10, 9.6, w - 4.4, .3, .15, box, (3.6, -w/2 + 2.4, -h/2 + 5.6), parent=e, seg=3)
        slab(9, 4.6, .1, .3, 0, matte(tone("#c9ccd2", "#121316"), .4), (d*.2, -w + 4.5, -h/2 + 5.4), parent=e)


def case(name, x, y, yaw):
    p = TOWERS[name]
    w, h, d = p["size"]
    root = empty((x, y, h/2 + 1.6), (0, 0, math.radians(yaw)))
    white = p.get("white", False)
    skin = lambda c: alu(c, .42) if p.get("metal") else mat("chapa", rgb(c), .5, .25, Specular_IOR_Level=.45)
    shell = skin(p["shell"])
    accent = SPECTRUM(p.get("power", 5.)) if p["light"] == "rgb" else glow(p["light"], p.get("power", 4.5))
    lit = lit_blade(p["light"], p.get("blade", .55)) if p.get("lit_fans", True) else None
    t = .5
    inner = matte("#cdd0d4" if white else "#26272a", .6)
    # Chasis: techo, suelo, trasera y bandeja de la placa.
    slab(w, d, 1.1, .5, .22, shell, (0, 0, h/2 - .55), (-math.pi/2, 0, 0), root)
    slab(w, d, 1.1, .5, .22, shell, (0, 0, -h/2 + .55), (-math.pi/2, 0, 0), root)
    slab(w - .6, h - 1.4, t, .2, .05, shell, (0, d/2 - t/2, 0), parent=root)
    slab(d - .2, h - 1.6, t, .2, .05, shell, (-w/2 + t/2, 0, 0), (0, 0, math.pi/2), root)
    slab(d - 1.2, h - 2.2, .1, .1, 0, inner, (-w/2 + 2.3, 0, 0), (0, 0, math.pi/2), root)
    slab(w - 1.2, h - 2.2, .1, .1, 0, inner, (0, d/2 - t - .1, 0), parent=root)
    slab(w - 1.2, d - 1.2, .1, .1, 0, inner, (0, 0, -h/2 + 1.15), (-math.pi/2, 0, 0), root)
    # Rejilla del techo.
    slab(w - 6, d - 9, .04, 1., 0, perforated("#c3c6cc" if white else "#101114", .7, .44, axes="XZ"), (0, 1.5, h/2 + .02), (-math.pi/2, 0, 0), root)
    if p.get("glass", True):
        inside(root, w, h, d, accent, white, p.get("shroud", True), lit)
        lamp = bpy.data.lights.new("i", "AREA")
        lamp.shape, lamp.size, lamp.size_y, lamp.energy = "RECTANGLE", w*.5, d*.7, p.get("lamp", 3500 if white else 120000)
        lamp.use_shadow = False
        o = bpy.data.objects.new("i", lamp); bpy.context.collection.objects.link(o)
        o.location, o.parent, o.rotation_euler = (w*.34, -d*.08, h/2 - 2), root, (0, math.radians(34), 0)
        o.visible_glossy = False
        # Cristal con su marco serigrafiado y los pomos.
        gh = h - 1.5
        slab(d - .3, gh, .4, .3, .08, tint(p.get("tint", .1)), (w/2 - .2, 0, 0), (0, 0, math.pi/2), root)
        edge = matte("#eceef0" if white else "#0b0b0d", .3)
        k = p.get("frame", 1.1)
        if p["front"] is not front_glass:
            plate(outline(d - .3, gh, .3, 4), .06, edge, (w/2 + .03, 0, 0), (0, 0, math.pi/2), root, [outline(d - .3 - k*2, gh - k*2, .5, 4)], .01)
        else:
            slab(1.1, gh, .06, .1, 0, edge, (w/2 + .03, d/2 - .7, 0), (0, 0, math.pi/2), root)
    else:
        slab(d - .2, h - 1.6, .7, .3, .15, shell, (w/2 - .35, 0, 0), (0, 0, math.pi/2), root)
        for z in (-1, 1):
            cyl(.45, .7, matte("#0b0b0d"), (w/2 - 1.6, d/2 + .3, z*(h/2 - 4)), parent=root, bevel=.08)
    p["front"](root, w, h, d, shell, accent, p, lit)
    # Botón y puertos, en el borde delantero del techo.
    if p.get("io", True):
        port = matte("#050506", .5)
        cyl(.62, .12, alu(p.get("button", "#b9bdc4"), .25), (w/2 - 3, -d/2 + 2.6, h/2 + .03), (0, 0, 0), root, .03)
        for i, l in enumerate((1.3, 1.3, .9)):
            slab(l, .52 if l > 1 else .34, .1, .14, 0, port, (w/2 - 5.4 - i*2., -d/2 + 2.6, h/2), (-math.pi/2, 0, 0), root)
    for a in (-1, 1):
        if p.get("feet") == "bar":
            slab(d - 6, 1.3, 2., .4, .2, shell, (a*(w/2 - 2.4), 0, -h/2 - .75), (0, 0, math.pi/2), root, 4)
        else:
            for b in (-1, 1):
                slab(3., 5., 1.5, .8, .2, matte("#b9bcc2" if white else "#08080a"), (a*(w/2 - 2.8), b*(d/2 - 4.4), -h/2 - .8), (-math.pi/2, 0, 0), root, 3)


def bezel(root, w, h, d, m, k, deep=1.6, top=None):
    plate(outline(w, h - .02, .5, 5), deep, m, (0, -d/2 + deep/2 - .1, 0), parent=root, holes=[outline(w - k*2, h - (top or k)*2, .5, 5)], bevel=.12)


def front_glass(root, w, h, d, shell, accent, p, lit):
    """Pecera: dos cristales en esquina, sin pilar, y ventiladores junto a la placa y en el suelo."""
    frame = "#eceef1" if p.get("white") else "#17181b"
    for i in range(3):
        fan((-w/2 + 4., -d/2 + 7.6, (i - 1)*12.4 - .6), 12, root, accent, frame, rot=(0, 0, math.pi/2), glow_blades=lit)
    for i in range(3):
        fan((1.8, -d/2 + 7.6 + i*12.4, -h/2 + 2.7), 12, root, accent, frame, rot=(-math.pi/2, 0, 0), glow_blades=lit)
    slab(w - .3, h - 1.5, .4, .3, .08, tint(p.get("tint", .1)), (0, -d/2 + .2, 0), parent=root)
    slab(1.1, h - 1.5, .06, .1, 0, matte(frame, .3), (-w/2 + .7, -d/2 - .02, 0), parent=root)


def front_mesh(root, w, h, d, shell, accent, p, lit):
    """Malla de acero con tres ventiladores de 140 iluminados detrás."""
    s = min(w - 5, (h - 4) / 3)
    for i in range(3):
        fan((0, -d/2 + 2.6, (i - 1)*(s + .3)), s, root, accent, "#101114", glow_blades=lit)
    slab(w - 1.6, h - 1.6, .14, .4, 0, perforated("#1b1c20", .62, .47), (0, -d/2 + .3, 0), parent=root)
    bezel(root, w, h, d, shell, 1.)


def front_wood(root, w, h, d, shell, accent, p, lit):
    """Listones de nogal con aire entre ellos; detrás, malla y ventiladores."""
    slab(w - 1.6, h - 1.6, .1, .3, 0, matte("#0a0a0b" if not p.get("white") else "#2c2a28"), (0, -d/2 + .95, 0), parent=root)
    count, k = 13, .95
    step = (w - k*2) / count
    for i in range(count):
        slab(step*.56, h - k*2 - .05, .7, .1, .08, wood(p.get("wood", ("#5d3519", "#a06a3c")), i), (-w/2 + k + step*(i + .5), -d/2 + .35, 0), parent=root, seg=3)
    bezel(root, w, h, d, shell, k, 1.5)


def wood(tones, seed=0):
    m = mat("nogal", rgb(tones[1]), .55, 0., Specular_IOR_Level=.3)
    n, l = m.node_tree.nodes, m.node_tree.links
    co, mp, t, r = n.new("ShaderNodeTexCoord"), n.new("ShaderNodeMapping"), n.new("ShaderNodeTexNoise"), n.new("ShaderNodeValToRGB")
    mp.inputs["Scale"].default_value, mp.inputs["Location"].default_value = (1.7, 1.7, .07), (seed * 3.7, 0, seed * 5.1)
    t.inputs["Scale"].default_value, t.inputs["Detail"].default_value, t.inputs["Distortion"].default_value = 1.9, 7, .5
    r.color_ramp.elements[0].color, r.color_ramp.elements[1].color = (*rgb(tones[0]), 1), (*rgb(tones[1]), 1)
    r.color_ramp.elements[0].position, r.color_ramp.elements[1].position = .36, .66
    l.new(co.outputs["Object"], mp.inputs[0]); l.new(mp.outputs[0], t.inputs[0]); l.new(t.outputs[0], r.inputs[0])
    l.new(r.outputs[0], n["Principled BSDF"].inputs["Base Color"])
    return m


def front_plain(root, w, h, d, shell, accent, p, lit):
    """Sobria: puerta de aluminio cepillado y entradas de aire en los cantos."""
    m = mat("cepillado", rgb("#56575a"), .4, .9)
    n, l = m.node_tree.nodes, m.node_tree.links
    co, mp, t, b = n.new("ShaderNodeTexCoord"), n.new("ShaderNodeMapping"), n.new("ShaderNodeTexNoise"), n.new("ShaderNodeBump")
    mp.inputs["Scale"].default_value, t.inputs["Scale"].default_value = (.15, 1, 14), 3
    b.inputs["Strength"].default_value, b.inputs["Distance"].default_value = .12, .02
    l.new(co.outputs["Object"], mp.inputs[0]); l.new(mp.outputs[0], t.inputs[0]); l.new(t.outputs[0], b.inputs["Height"]); l.new(b.outputs[0], n["Principled BSDF"].inputs["Normal"])
    slab(w - 1.8, h - .6, 2.4, .2, 0, matte("#070708"), (0, -d/2 - .6, 0), parent=root)
    for i in range(26):
        slab(w - .9, .5, 2.2, .1, .08, shell, (0, -d/2 - .7, (i - 12.5)*(h - 3)/26), parent=root, seg=2)
    slab(w, h, .9, .5, .16, m, (0, -d/2 - 2.3, 0), parent=root, seg=4)
    cyl(.1, .06, glow("#ffffff", 3), (w/2 - 2., -d/2 - 2.77, h/2 - 2.), parent=root)


def front_compact(root, w, h, d, shell, accent, p, lit):
    """Compacta: frente de aluminio grueso y una franja de nogal abajo."""
    band = h * .27
    slab(w, h - band - .12, 1.4, .35, .14, shell, (0, -d/2 - .5, band/2 + .06), parent=root, seg=4)
    slab(w, band, 1.4, .35, .14, wood(("#54301a", "#96633a"), 2), (0, -d/2 - .5, -h/2 + band/2), parent=root, seg=4)
    cyl(.62, .3, alu("#d8dadd", .2), (w*.3, -d/2 - 1.25, -h/2 + band/2), parent=root, bevel=.06)
    plate(circle(.72), .06, glow("#fff1dd", 2.4), (w*.3, -d/2 - 1.21, -h/2 + band/2), parent=root, holes=[circle(.64)], bevel=.01)
    slab(.95, .36, .1, .17, 0, matte("#050506"), (w*.08, -d/2 - 1.2, -h/2 + band/2), parent=root)
    slab(1.35, .6, .1, .1, 0, matte("#050506"), (-w*.14, -d/2 - 1.2, -h/2 + band/2), parent=root)
    # Lateral con ranuras verticales; detrás se adivina la gráfica.
    count = 22
    for i in range(count):
        slab(.42, h * .74, .08, .2, 0, matte("#070708", .6), (w/2 + .0, (i - (count-1)/2)*(d - 5)/count, 0), (0, 0, math.pi/2), root)


def front_alien(root, w, h, d, shell, accent, p, lit):
    """Frontal con un estadio vertical iluminado y, dentro, un panal."""
    slab(w, h, 1.6, 1.2, .5, shell, (0, -d/2 - .4, 0), parent=root, seg=8)
    ow, oh = w * .74, h * .82
    pillow(ow, oh, ow/2, -d/2 - 2.3, -d/2 - 1., matte("#17191e", .35), (.5, .5), (.05, .05), root)
    plate(outline(ow - 1.2, oh - 1.2, ow/2 - .6, 24, 2.), .3, accent, (0, -d/2 - 2.3, 0), parent=root, holes=[outline(ow - 1.9, oh - 1.9, ow/2 - .95, 24, 2.)], bevel=.05)
    iw, ih = ow - 3.4, oh - 3.4
    slab(iw, ih, .1, iw/2, 0, matte("#020203"), (0, -d/2 - 2.32, 0), parent=root)
    hexes = [(i*1.5 + (j % 2)*.75, j*1.3) for i in range(-6, 7) for j in range(-16, 17)]
    keep = [(x, z) for x, z in hexes if math.hypot(x, max(abs(z) - (ih/2 - iw/2), 0)) < iw/2 - .75]
    cell = lambda x, z: [(x + math.sin(math.tau*i/6)*.66, z + math.cos(math.tau*i/6)*.66) for i in range(6)]
    plate(outline(iw, ih, iw/2 - .02, 20, 2.), .5, matte("#2b2f38", .4), (0, -d/2 - 2.5, 0), parent=root, holes=[cell(*c) for c in keep], bevel=.03)


TOWERS = {
    "torre-pecera":        dict(size=(28.5, 46.5, 45.), shell="#1d1d1f", light="rgb", front=front_glass, shroud=False, stand="#8d929b", feet="bar"),
    "torre-pecera-blanca": dict(size=(28.5, 46.5, 45.), shell="#e9ebee", light="#58c4ff", front=front_glass, shroud=False, white=True, power=3.4, blade=.4, stand="#dfe1e5", feet="bar", tint=.05),
    "torre-malla":         dict(size=(23., 47., 46.), shell="#232325", light="rgb", front=front_mesh, stand="#70757f", blade=.8),
    "torre-madera":        dict(size=(21.5, 46.9, 44.7), shell="#222224", light="#ffb066", front=front_wood, lit_fans=False, power=2.6, blade=.12, stand="#b9a48c", button="#c79a55"),
    "torre-madera-blanca": dict(size=(21.5, 46.9, 44.7), shell="#e8e8e6", light="#ffc385", front=front_wood, lit_fans=False, white=True, power=2.4, blade=.1, stand="#dfe1e5", button="#c79a55", wood=("#a5774c", "#d3a878"), tint=.05),
    "torre-sobria":        dict(size=(21.5, 45., 44.), shell="#2b2b2d", light="#ffffff", front=front_plain, glass=False, stand="#a9adb5"),
    "torre-cubo":          dict(size=(15.3, 21.8, 34.3), shell="#5f7466", light="#fff1dd", front=front_compact, glass=False, metal=True, io=False, stand="#c9ccd2"),
    "torre-alien":         dict(size=(19.7, 41.9, 43.), shell="#242427", light="#22d8ff", front=front_alien, stand="#7b808a", io=False),
}


def build(name):
    reset(10, 10)
    p = TOWERS[name]
    w, h, d = p["size"]
    small, bw, yaw = h < 30, 55., -34
    white = p.get("white")
    foot = "vee" if p["light"] in ("rgb", "#22d8ff") else "slim"
    hole = display(bw, 32.2, 12, 1.7, .45, "#dcdee2" if white else "#2a2c31", .6, foot=foot, metal=False, stand=p["stand"])
    a = math.radians(-yaw)
    half = (w * math.cos(a) + d * math.sin(a)) / 2
    tx = bw/2 + GAP + half
    case(name, tx, -3 if small else 4, yaw)
    studio(72, 46)
    left, right = -bw/2, tx + half
    return shoot(name, right - left, 48.5, 8, .07, 1700, hole, below=.12, scale=4.8, x=(left + right)/2)


NAMES = list(TOWERS)
