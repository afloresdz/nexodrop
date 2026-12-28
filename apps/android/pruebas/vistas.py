#!/usr/bin/env python3
"""Usa la app en un móvil virtual ya encendido, como una persona: empareja, cambia de vista y manda y recibe archivos.

vistas.py <nexo-cli> <apk> <carpeta>    en la carpeta deja las capturas y lo que cuentan los ordenadores de pruebas
"""
import hashlib, os, re, subprocess, sys, time
import xml.etree.ElementTree as ET
from pathlib import Path

APP = "app.nexo.android"
PCS = ["MacBook de Alba", "Torre", "Portátil del trabajo", "iMac del estudio"]
MB = 1 << 20
bad = []


def ok(what, good, extra=""):
    print("bien " if good else "MAL  ", what, extra, flush=True)
    if not good: bad.append(what)
    return good


def until(f, seconds=30, step=.4):
    end = time.time() + seconds
    while True:
        if r := f(): return r
        if time.time() > end: return r
        time.sleep(step)


class Pc:
    """Un ordenador de pruebas: el motor de verdad, con órdenes por escrito."""
    def __init__(self, cli, home, i, name):
        self.name, self.address, self.got = name, f"127.0.0.1:{47901 + i}", home / f"pc{i}" / "recibido"
        self.got.mkdir(parents=True)
        self.log = home / f"pc{i}.log"
        self.p = subprocess.Popen([cli, "--datos", self.got.parent / "datos", "--descargas", self.got, "--nombre", name, "--puerto", str(47901 + i), "--sin-portapapeles"],
                                  stdin=subprocess.PIPE, stdout=self.log.open("w"), stderr=subprocess.STDOUT, text=True)

    def do(self, line): self.p.stdin.write(line + "\n"); self.p.stdin.flush()

    def see(self):
        at = self.log.stat().st_size
        self.do("ver"); time.sleep(.3)
        return self.log.read_bytes()[at:].decode(errors="replace")

    def number(self, name): return next((l.split(".")[0] for l in self.see().splitlines() if re.match(rf"\d+\. {re.escape(name)} ", l)), None)


def adb(*a, timeout=60): return subprocess.run(["adb", *a], capture_output=True, timeout=timeout).stdout
def sh(line): return adb("shell", line).decode(errors="replace").strip()


class Node:
    def __init__(self, e):
        self.text, self.desc, self.lit = e.get("text", ""), e.get("content-desc", ""), e.get("selected") == "true" or e.get("checked") == "true"
        self.box = tuple(map(int, re.findall(r"-?\d+", e.get("bounds", "[0,0][0,0]"))))
        self.mid = (self.box[0] + self.box[2]) // 2, (self.box[1] + self.box[3]) // 2


def screen():
    raw = adb("exec-out", "uiautomator dump /dev/tty 2>/dev/null").decode(errors="replace")
    m = re.search(r"<\?xml.*</hierarchy>", raw, re.S)
    all = [Node(e) for e in ET.fromstring(m[0]).iter("node")] if m else []
    # Lo elegido es el botón; su nombre va en otra pieza, dentro de él.
    for n in all: n.on = any(o.lit and o.box[0] <= n.mid[0] < o.box[2] and o.box[1] <= n.mid[1] < o.box[3] for o in all)
    return all


def find(name, seconds=20):
    """Lo que en pantalla se llama así, o empieza así."""
    def look():
        all = [n for n in screen() if n.box[2] > n.box[0] and n.box[3] > n.box[1]]
        return next((n for n in all if name in (n.text, n.desc)), None) or next((n for n in all if n.text.startswith(name) or n.desc.startswith(name)), None)
    return until(look, seconds)


def tap(name, seconds=20):
    n = find(name, seconds)
    if n is None: raise SystemExit(f"MAL   no está «{name}». En pantalla: {[n.text or n.desc for n in screen() if n.text or n.desc]}")
    sh(f"input tap {n.mid[0]} {n.mid[1]}")
    return n


def shot(name): (home / f"{name}.png").write_bytes(adb("exec-out", "screencap", "-p"))
def moved(pc): return [l for l in pc.see().splitlines() if "KB/s" in l]
def digest(f): return hashlib.sha256(f.read_bytes()).hexdigest()


def pair(pcs):
    # Los ordenadores, entre ellos; el móvil, solo con el primero.
    for pc in pcs: pc.do("visible")
    for pc in pcs[1:]:
        pcs[0].do(f"emparejar {pc.address}"); time.sleep(1.5)
        for p in (pcs[0], pc): p.do("si")
        ok(f"{pcs[0].name} y {pc.name}, emparejados", until(lambda: f"{pc.name} " in pcs[0].see() and "propio=true en línea=true" in pc.see(), 20))
    tap("Añadir equipo"); tap("¿No aparece?"); time.sleep(1)
    sh("input swipe 500 1700 500 900 300"); time.sleep(1)
    tap("192.168.1.20"); time.sleep(1); sh("input text 10.0.2.2:47901"); time.sleep(1)
    tap("Conectar"); find("Es el mismo"); shot("1-codigo"); pcs[0].do("si"); tap("Es el mismo")
    ok("con uno emparejado, el móvil los tiene a todos", until(lambda: all(p.number(PHONE) and "propio=true en línea=true" in p.see() for p in pcs), 60))


def views(pcs):
    names = [p.name for p in pcs]
    ok("se empieza de uno en uno", (n := find("De uno en uno")) and n.on); shot("2-uno")
    tap("En cuadrícula"); time.sleep(1.2)
    ok("la cuadrícula queda elegida", find("En cuadrícula").on); shot("3-cuadricula")
    tiles = {n: find(n, 5) for n in names}
    ok("en la cuadrícula están todos", all(tiles.values()), str([n for n in names if not tiles[n]]))
    ok("en dos columnas", len({t.box[0] for t in tiles.values() if t}) == 2 and len({t.box[1] for t in tiles.values() if t}) >= 2)
    tap("Torre")
    ok("al tocar uno, su hoja con lo que se le puede mandar", all(find(k, 8) for k in ("Fotos", "Archivos", "Lo copiado", "Enlace", "Enviar una carpeta", "Cambiar aspecto"))); shot("4-hoja")
    tap("Enlace"); ok("Enlace pide la dirección", find("Torre", 8)); shot("5-enlace")
    sh("input keyevent BACK"); time.sleep(1)
    if not find("En lista", 3): sh("input keyevent BACK")
    tap("En lista"); time.sleep(1.2)
    rows = [find(n, 5) for n in names]
    ok("en la lista están todos, uno debajo de otro", all(rows) and len({r.box[0] for r in rows}) == 1 and len({r.box[1] for r in rows}) == len(rows)); shot("6-lista")
    ok("cada equipo conectado tiene su botón de enviar", all(find(f"Enviar archivos a {n}", 5) for n in names))


def send(pc):
    f = home / "Montaje final.mov"; f.write_bytes(os.urandom(MB) * 160)
    adb("push", str(f), "/sdcard/Download/", timeout=300)
    sh("content call --method scan_volume --uri content://media --arg external_primary")
    tap(f"Enviar archivos a {pc.name}"); time.sleep(3)
    if not find(f.name, 6):
        tap("Show roots"); time.sleep(1); tap("Downloads")
    tap(f.name)
    seen = until(lambda: next((n.desc for n in screen() if n.desc.startswith(pc.name) and re.search(r"Enviando, \d+ %", n.desc)), None), 25, 0)
    shot("7-enviando"); ok("mientras se envía, la fila dice por dónde va", seen, f"{seen} {moved(pc)}")
    there = pc.got / f.name
    ok("el archivo llega entero al ordenador que se ha tocado", until(lambda: there.exists() and there.stat().st_size == f.stat().st_size and digest(there) == digest(f), 150, 1), str(moved(pc)))
    f.unlink()


def receive(pc):
    f = home / "Ruta.mp4"; f.write_bytes(os.urandom(MB) * 160)
    pc.do(f"enviar {pc.number(PHONE)} {f}")
    seen = until(lambda: next((n.desc for n in screen() if n.desc.startswith(pc.name) and "Recibiendo" in n.desc), None), 25, 0)
    shot("8-recibiendo"); ok("mientras se recibe, la fila lo dice", seen, seen or "")
    ok("lo recibido aparece en Reciente y llega entero", until(lambda: digest(f) in sh("find /sdcard/ -name 'Ruta*.mp4' -exec sha256sum {} +"), 150, 2), str(moved(pc))); f.unlink()


def again():
    sh(f"am force-stop {APP}"); sh(f"am start -W -n {APP}/app.nexo.ui.MainActivity")
    ok("al volver a abrirla sigue en lista", (n := find("En lista", 30)) and n.on)
    ok("y los equipos se reconectan", find("Enviar archivos a Torre", 40))
    sh("cmd uimode night yes"); time.sleep(3); shot("9-lista-oscura")
    # Con los ojos en otra cosa: muchos cambios seguidos.
    where = {v: find(v).mid for v in ("De uno en uno", "En cuadrícula", "En lista")}
    for v in ("En cuadrícula", "De uno en uno", "En lista", "En cuadrícula", "De uno en uno", "En cuadrícula") * 3: sh("input tap %d %d" % where[v])
    time.sleep(1.5); ok("tras muchos cambios seguidos, la última que se tocó", find("En cuadrícula").on); shot("10-cuadricula-oscura")
    ok("ningún cierre inesperado", APP not in adb("logcat", "-d", "-b", "crash").decode(errors="replace"))


if __name__ == "__main__":
    cli, apk, home = sys.argv[1], sys.argv[2], Path(sys.argv[3]).resolve()
    home.mkdir(parents=True, exist_ok=True)
    sh("wm size 1080x2340; wm density 420; settings put global hide_error_dialogs 1; locksettings set-disabled true; svc power stayon true; input keyevent WAKEUP; wm dismiss-keyguard")
    print(adb("install", "-r", "-g", apk, timeout=180).decode().strip())
    pcs = [Pc(cli, home, i, n) for i, n in enumerate(PCS)]
    try:
        sh(f"am start -W -n {APP}/app.nexo.ui.MainActivity")
        time.sleep(3)
        PHONE = sh("settings get global device_name") or sh("getprop ro.product.model")
        print("El móvil se llama", PHONE)
        pair(pcs); views(pcs); send(pcs[1]); receive(pcs[2]); again()
    finally:
        shot("ultima")
        for p in pcs: p.p.terminate()
        (home / "app.log").write_bytes(adb("logcat", "-d"))
    print("TODO BIEN" if not bad else f"{len(bad)} MAL: {bad}")
    sys.exit(bool(bad))
