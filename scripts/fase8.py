#!/usr/bin/env python3
"""Comprobaciones de la Fase 8: la pestaña Servidores (exclusiva de la TTY).

Cubre: visibilidad condicional (se ve en TTY y no en escritorio), las
cuatro secciones con ←/→ (puertos · seguridad · servicios · sesiones),
el filtro y la búsqueda de puertos, el menú local y el refresco.

Uso: python3 scripts/fase8.py [--release]
Los raws son opcionales (NEBULA_RAW=1) y van a /tmp/nebula-fase8/ (reciclable).
"""
import fcntl, os, pty, re, select, signal, struct, sys, termios, time

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.join(ROOT, "scripts"))
import ansi  # noqa: E402

profile = "release" if "--release" in sys.argv else "debug"
BIN = os.path.join(ROOT, "target", profile, "nebula-tty")
OUT = "/tmp/nebula-fase8"
RAW = os.environ.get("NEBULA_RAW") == "1"
os.makedirs(OUT, exist_ok=True)
COLS, ROWS = 120, 40

buf = bytearray()
pid = None
fd = None
fails = 0


def pump(secs):
    end = time.time() + secs
    while time.time() < end:
        r, _, _ = select.select([fd], [], [], 0.05)
        if r:
            try:
                d = os.read(fd, 65536)
            except OSError:
                return False
            if not d:
                return False
            buf.extend(d)
    return True


def alive():
    try:
        p, _ = os.waitpid(pid, os.WNOHANG)
        return p == 0
    except ChildProcessError:
        return False


def boot(tty):
    """Arranca Nébula con NEBULA_TTY forzado (True = TTY, False = escritorio)."""
    global buf, pid, fd
    buf = bytearray()
    pid, fd = pty.fork()
    if pid == 0:
        os.environ["TERM"] = "xterm-256color"
        os.environ["NEBULA_TTY"] = "1" if tty else "0"
        os.execvp(BIN, [BIN])
    fcntl.ioctl(fd, termios.TIOCSWINSZ, struct.pack("HHHH", ROWS, COLS, 0, 0))
    pump(1.6)


def snap(name):
    if RAW:
        open(f"{OUT}/{name}.raw", "wb").write(bytes(buf))
    sc = ansi.Screen(COLS, ROWS)
    sc.feed(bytes(buf).decode("utf-8", "replace"))
    return sc.text()


def send(k, wait=0.35):
    try:
        os.write(fd, k)
    except OSError:
        return False
    pump(wait)
    return True


def check(label, cond):
    global fails
    print(("[ok] " if cond else "[FAIL] ") + label)
    if not cond:
        fails += 1
    return cond


def kill_app():
    global fd
    try:
        os.kill(pid, signal.SIGKILL)
    except ProcessLookupError:
        pass
    try:
        os.close(fd)
    except OSError:
        pass
    fd = None
    try:
        os.waitpid(pid, 0)
    except ChildProcessError:
        pass


# ── Modo TTY: la pestaña existe y vive ────────────────────────────────────
boot(True)
send(b"\x1b", 0.5)  # saltar el splash
t = snap("01_lateral")
check("la lateral lista Servidores en TTY", "Servidores" in t)

send(b"1", 1.0)  # Inicio
send(b"\x1b[Z", 0.4)  # BackTab → Servidores (es la última)
pump(3.5)  # el snapshot tarda: ss + apt list + systemctl…
t = snap("02_puertos")
check("BackTab entra en Servidores", "puertos" in t and "sección" in t)
check("lista los puertos escuchando", re.search(r"\d+ puertos", t) is not None)
check("explica la leyenda de exposición",
      all(s in t for s in ["expuesto", "escucha local"]))
check("muestra el estado de cada puerto",
      any(s in t for s in ["LISTEN", "UNCONN", "ESTAB"]))

# ── Filtro y búsqueda ──
send(b"f", 0.4)
t = snap("03_filtro_todas")
check("f cambia a «todas»", "todas" in t)
send(b"f", 0.4)
t = snap("04_filtro_expuestas")
check("f sigue a «expuestas»", "expuestas" in t)
send(b"f", 0.4)
t = snap("05_filtro_riesgo")
check("f sigue a «riesgo»", "riesgo" in t)
send(b"f", 0.4)
t = snap("06_buscar")
check("f llega a «buscar» con su cursor", "buscar" in t and "▏" in t)
send(b"ssh", 0.6)
t = snap("07_buscar_ssh")
check("la búsqueda filtra en vivo", "ssh" in t)
send(b"\x1b", 0.4)

# ── Las cuatro secciones con ←/→ ──
send(b"\x1b[C", 0.4)
t = snap("08_seguridad")
check("→ va a seguridad", "Seguridad" in t)
check("lista cortafuegos y fail2ban",
      all(s in t for s in ["cortafuegos", "fail2ban"]))
check("mira las cuentas uid 0 y el ssh", "uid 0" in t and "ssh" in t)

send(b"\x1b[C", 0.4)
t = snap("09_servicios")
check("→ va a servicios", "Servicios" in t)
check("lee el estado del sistema",
      any(s in t for s in ["sistema", "systemctl"]))

send(b"\x1b[C", 0.4)
t = snap("10_sesiones")
check("→ va a sesiones", "Sesiones" in t)
check("muestra quién está dentro",
      any(s in t for s in ["who", "loginctl", "sin sesiones"]))

send(b"\x1b[D", 0.4)
t = snap("11_vuelve_servicios")
check("← vuelve a servicios", "Servicios" in t and "Sesiones" not in t)

# ── Menú local y refresco ──
send(b"m", 0.4)
t = snap("12_menu")
check("m abre el menú con «refrescar»", "refrescar" in t)
send(b"\x1b", 0.3)

send(b"r", 3.0)
t = snap("13_refresco")
check("r refresca y sigue viva", alive() and "puertos" in t)

send(b"q", 1.2)
if alive():
    print("[warn] no salió con q; mato el proceso")
    os.kill(pid, signal.SIGKILL)
    fails += 1
else:
    print("[ok] salida limpia con q")
kill_app()

# ── Modo escritorio: la pestaña no aparece ───────────────────────────────
boot(False)
send(b"\x1b", 0.5)
t = snap("20_sin_servidores")
check("en escritorio no aparece Servidores", "Servidores" not in t)

send(b"1", 1.0)
send(b"\x1b[Z", 0.4)  # BackTab: salta la pestaña oculta y cae en Ajustes
t = snap("21_backtab")
check("BackTab la salta y cae en Ajustes", "☾ Ajustes" in t)

send(b"q", 0.7)
kill_app()

print()
print("TODO CORRECTO" if fails == 0 else f"{fails} FALLO(S)")
sys.exit(1 if fails else 0)
