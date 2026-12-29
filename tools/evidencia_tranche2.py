"""Evidencia automática del tranche 2 de Arena Bevy (solo Windows).

Lanza el ejecutable, juega las oleadas 1-7 con entrada de teclado dirigida a la
ventana (WASD para esquivar y Espacio para disparo asistido), comprueba antes el
apuntado manual con ratón y, al llegar a la oleada 7, suelta el disparo para
medir y fotografiar 100+ enemigos activos a la vez. Lee la oleada y los enemigos
activos del título de la ventana (sin OCR), captura la ventana con PrintWindow
(aunque otra app tenga el foco) y cierra con WM_CLOSE.

Entrada: mensajes Win32 (WM_KEYDOWN/WM_KEYUP, WM_MOUSEMOVE/WM_LBUTTONDOWN/UP)
enviados a la ventana del juego con PostMessage. No requiere robar el foco ni
mover el cursor real del escritorio.

Uso (desde la raíz del proyecto, después de `cargo build`):
    python tools/evidencia_tranche2.py             # partida completa + GIFs
    python tools/evidencia_tranche2.py --rapido    # sin GIF ni capturas de oleadas 2/4/6
    python tools/evidencia_tranche2.py --derrota   # prueba aparte de la pantalla de derrota
Salida: evidencia/tranche2/
"""
from __future__ import annotations

import ctypes
import json
import os
import re
import subprocess
import sys
import time
from ctypes import wintypes

from PIL import Image

RAIZ = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
EXE = os.path.join(RAIZ, "target", "debug", "arena-bevy.exe")
SALIDA = os.path.join(RAIZ, "evidencia", "tranche2")
os.makedirs(SALIDA, exist_ok=True)

user32 = ctypes.windll.user32
gdi32 = ctypes.windll.gdi32
try:
    ctypes.windll.shcore.SetProcessDpiAwareness(2)
except Exception:
    user32.SetProcessDPIAware()
class RECT(ctypes.Structure):
    _fields_ = [("left", wintypes.LONG), ("top", wintypes.LONG), ("right", wintypes.LONG), ("bottom", wintypes.LONG)]


class POINT(ctypes.Structure):
    _fields_ = [("x", wintypes.LONG), ("y", wintypes.LONG)]


class BITMAPINFOHEADER(ctypes.Structure):
    _fields_ = [
        ("biSize", wintypes.DWORD), ("biWidth", wintypes.LONG), ("biHeight", wintypes.LONG),
        ("biPlanes", wintypes.WORD), ("biBitCount", wintypes.WORD), ("biCompression", wintypes.DWORD),
        ("biSizeImage", wintypes.DWORD), ("biXPelsPerMeter", wintypes.LONG), ("biYPelsPerMeter", wintypes.LONG),
        ("biClrUsed", wintypes.DWORD), ("biClrImportant", wintypes.DWORD),
    ]


EnumWindowsProc = ctypes.WINFUNCTYPE(wintypes.BOOL, wintypes.HWND, wintypes.LPARAM)

KEYS = {
    "W": (0x57, False), "A": (0x41, False), "S": (0x53, False), "D": (0x44, False),
    "Space": (0x20, False), "Enter": (0x0D, False), "Esc": (0x1B, False),
    "M": (0x4D, False), "P": (0x50, False), "R": (0x52, False),
    "3": (0x33, False), "4": (0x34, False),
    "Left": (0x25, True), "Up": (0x26, True), "Right": (0x27, True), "Down": (0x28, True),
}
TITULO_RE = re.compile(r"O(\d+) E(\d+).*?(\d+) FPS")

# Rectángulo cerrado de esquiva (tiempos en segundos a 320 px/s):
# (0,0) -> (480,0) -> (480,-270) -> (-480,-270) -> (-480,270) -> (480,270) -> (480,0) -> (0,0)
RUTA = [("D", 1.5), ("S", 0.85), ("A", 3.0), ("W", 1.7), ("D", 3.0), ("S", 0.85), ("A", 1.5)]

pulsadas: set[str] = set()


def titulo(hwnd):
    n = user32.GetWindowTextLengthW(hwnd)
    buf = ctypes.create_unicode_buffer(n + 1)
    user32.GetWindowTextW(hwnd, buf, n + 1)
    return buf.value


def buscar_ventana(pid):
    encontrada = []

    def cb(hwnd, _):
        wpid = wintypes.DWORD()
        user32.GetWindowThreadProcessId(hwnd, ctypes.byref(wpid))
        if wpid.value == pid and user32.IsWindowVisible(hwnd):
            t = titulo(hwnd)
            if "Arena Bevy" in t:
                encontrada.append((hwnd, t))
        return True

    user32.EnumWindows(EnumWindowsProc(cb), 0)
    return encontrada[0] if encontrada else (None, "")


def tamano_cliente(hwnd):
    rc = RECT()
    user32.GetClientRect(hwnd, ctypes.byref(rc))
    return rc.right, rc.bottom


def captura_ventana(hwnd):
    """Captura el área cliente real de la ventana con PrintWindow (PW_RENDERFULLCONTENT)."""
    rc_w = RECT()
    user32.GetWindowRect(hwnd, ctypes.byref(rc_w))
    w, h = rc_w.right - rc_w.left, rc_w.bottom - rc_w.top
    if w <= 0 or h <= 0:
        raise RuntimeError("La ventana del juego no tiene tamaño")
    rc_c = RECT()
    user32.GetClientRect(hwnd, ctypes.byref(rc_c))
    origen = POINT(0, 0)
    user32.ClientToScreen(hwnd, ctypes.byref(origen))
    hdc_ventana = user32.GetDC(hwnd)
    hdc_mem = gdi32.CreateCompatibleDC(hdc_ventana)
    hbmp = gdi32.CreateCompatibleBitmap(hdc_ventana, w, h)
    anterior = gdi32.SelectObject(hdc_mem, hbmp)
    try:
        ok = user32.PrintWindow(hwnd, hdc_mem, 2)
        if not ok:
            raise RuntimeError("PrintWindow falló")
        bi = BITMAPINFOHEADER()
        bi.biSize = ctypes.sizeof(bi)
        bi.biWidth = w
        bi.biHeight = -h
        bi.biPlanes = 1
        bi.biBitCount = 32
        buf = ctypes.create_string_buffer(w * h * 4)
        gdi32.GetDIBits(hdc_mem, hbmp, 0, h, buf, ctypes.byref(bi), 0)
        img = Image.frombuffer("RGBA", (w, h), buf, "raw", "BGRA", 0, 1).convert("RGB")
    finally:
        gdi32.SelectObject(hdc_mem, anterior)
        gdi32.DeleteObject(hbmp)
        gdi32.DeleteDC(hdc_mem)
        user32.ReleaseDC(hwnd, hdc_ventana)
    ox, oy = origen.x - rc_w.left, origen.y - rc_w.top
    return img.crop((ox, oy, ox + rc_c.right, oy + rc_c.bottom))


def capturar(hwnd, nombre, escala=None):
    img = captura_ventana(hwnd)
    if escala:
        img = img.resize(escala)
    img.save(os.path.join(SALIDA, nombre), optimize=True)
    return img


def escena_visible(img):
    """True si la captura ya muestra la arena y no solo el HUD sobre el fondo liso."""
    w, h = img.size
    aciertos = total = 0
    for y in range(80, h - 80, 16):
        for x in range(80, w - 80, 16):
            r, g, b = img.getpixel((x, y))
            total += 1
            # Color del suelo de la arena (19, 26, 44) con margen.
            if 12 <= r <= 32 and 16 <= g <= 42 and 30 <= b <= 70:
                aciertos += 1
    return total > 0 and aciertos >= total * 0.2


def capturar_escena(hwnd, nombre, espera=5.0):
    """Reintenta PrintWindow hasta que DWM entregue un fotograma con la escena.

    Con la ventana tapada por otra app, las primeras peticiones de PrintWindow
    pueden devolver el último fotograma compuesto (solo HUD). Se comprueba el
    contenido y se reintenta unos instantes para no archivar una captura vacía.
    """
    limite = time.time() + espera
    while True:
        img = captura_ventana(hwnd)
        lista = escena_visible(img)
        if lista or time.time() >= limite:
            if not lista:
                raise RuntimeError(f"PrintWindow no entregó la escena para {nombre} en {espera:.1f}s")
            img.save(os.path.join(SALIDA, nombre), optimize=True)
            return img
        time.sleep(0.12)


def guardar_gif(frames, nombre, duracion):
    if not frames:
        return False
    frames[0].save(
        os.path.join(SALIDA, nombre), save_all=True, append_images=frames[1:],
        duration=duracion, loop=0, optimize=True,
    )
    return True


def _post_tecla(hwnd, k, abajo):
    vk, extendida = KEYS[k]
    scan = user32.MapVirtualKeyW(vk, 0)
    lparam = 1 | (scan << 16) | ((1 << 24) if extendida else 0)
    if not abajo:
        lparam |= (1 << 30) | (1 << 31)
    user32.PostMessageW(hwnd, 0x0100 if abajo else 0x0101, vk, lparam)


def pulsar(hwnd, k, abajo):
    if abajo:
        if k in pulsadas:
            return
        pulsadas.add(k)
    else:
        if k not in pulsadas:
            return
        pulsadas.discard(k)
    _post_tecla(hwnd, k, abajo)


def refrescar_pulsadas(hwnd):
    """Reafirma las teclas mantenidas.

    Bevy vacía ButtonInput<KeyCode> si la ventana pierde el foco (para no dejar
    teclas pegadas). Como la prueba corre en segundo plano mientras otras apps
    pueden cambiar el foco, se reenvía WM_KEYDOWN a las teclas que la ruta sigue
    manteniendo; así la partida se recupera en el siguiente fotograma.
    """
    for k in list(pulsadas):
        _post_tecla(hwnd, k, True)


def soltar_todo(hwnd):
    for k in list(pulsadas):
        pulsar(hwnd, k, False)


def mover_raton(hwnd, x, y, boton=False):
    user32.PostMessageW(
        hwnd, 0x0200, 0x0001 if boton else 0, ((y & 0xFFFF) << 16) | (x & 0xFFFF)
    )


def boton_izquierdo(hwnd, x, y, abajo):
    lparam = ((y & 0xFFFF) << 16) | (x & 0xFFFF)
    user32.PostMessageW(hwnd, 0x0201 if abajo else 0x0202, 0x0001 if abajo else 0, lparam)


class Patrulla:
    """Mantiene pulsada una tecla de la ruta y rota a la siguiente a tiempo."""

    def __init__(self, hwnd):
        self.hwnd = hwnd
        self.activa = False
        self.indice = 0
        self.inicio = 0.0

    def empezar(self, ahora):
        if self.activa:
            return
        self.indice = 0
        self.inicio = ahora
        pulsar(self.hwnd, RUTA[0][0], True)
        self.activa = True

    def actualizar(self, ahora):
        if not self.activa:
            return
        while ahora - self.inicio >= RUTA[self.indice][1]:
            pulsar(self.hwnd, RUTA[self.indice][0], False)
            self.inicio += RUTA[self.indice][1]
            self.indice = (self.indice + 1) % len(RUTA)
            pulsar(self.hwnd, RUTA[self.indice][0], True)

    def parar(self):
        if self.activa:
            pulsar(self.hwnd, RUTA[self.indice][0], False)
        self.activa = False


def analizar_log(contenido):
    limpio = re.sub(r"\x1b\[[0-9;]*[A-Za-z]", "", contenido)
    fps = []
    registros = []
    hitos = []
    oleadas_vistas = set()
    for linea in limpio.splitlines():
        m = re.search(
            r"FPS: ([\d.]+) \| estado=(\w+) \| oleada=(\d+) \| enemigos=(\d+) \| pico=(\d+) \| vida=(\d+) \| puntos=(\d+)",
            linea,
        )
        if m:
            fps.append(float(m.group(1)))
            registros.append({
                "fps": float(m.group(1)), "estado": m.group(2), "oleada": int(m.group(3)),
                "enemigos": int(m.group(4)), "pico": int(m.group(5)),
                "vida": int(m.group(6)), "puntos": int(m.group(7)),
            })
        if "HITO:" in linea:
            hitos.append(linea.split("HITO:", 1)[1].strip())
        m = re.search(r"empieza la oleada (\d+)|Oleada (\d+): (\d+) enemigos", linea)
        if m:
            oleadas_vistas.add(int(m.group(1) or m.group(2)))
    errores = [l.strip() for l in limpio.splitlines() if re.search(r"\bERROR\b", l)]
    avisos = [l.strip() for l in limpio.splitlines() if re.search(r"\bWARN\b", l)]
    return limpio, fps, registros, hitos, sorted(oleadas_vistas), errores, avisos


def leer_log(log_path):
    try:
        with open(log_path, "r", encoding="utf-8", errors="replace") as f:
            return f.read()
    except OSError:
        return ""


def lanzar():
    log_path = os.path.join(SALIDA, "consola_ejecucion.log")
    log = open(log_path, "wb")
    proc = subprocess.Popen(
        [EXE], cwd=RAIZ, env=dict(os.environ, CARGO_MANIFEST_DIR=RAIZ), stdout=log, stderr=subprocess.STDOUT
    )
    return proc, log, log_path


def esperar_ventana(proc, timeout=40.0):
    limite = time.time() + timeout
    while time.time() < limite:
        if proc.poll() is not None:
            raise RuntimeError(f"El proceso terminó antes de abrir ventana (código {proc.returncode})")
        hwnd, t = buscar_ventana(proc.pid)
        m = TITULO_RE.search(t) if hwnd else None
        # Esperar a que haya al menos un segundo de render real (FPS > 0) para
        # que los pipelines de la arena y el sprite ya estén listos.
        if hwnd and m and int(m.group(3)) > 0:
            return hwnd
        time.sleep(0.1)
    raise RuntimeError("No se abrió la ventana 'Arena Bevy' con FPS > 0")


def ejecutar_derrota():
    """Prueba aparte: sin disparar, el jugador muere y aparece la pantalla de derrota."""
    t0 = time.time()
    proc, log, log_path = lanzar()
    resumen = {"pid": proc.pid, "modo": "derrota"}
    try:
        hwnd = esperar_ventana(proc)
        time.sleep(0.25)
        limite = time.time() + 55.0
        final = ""
        while time.time() < limite:
            if proc.poll() is not None:
                raise RuntimeError(f"El proceso terminó antes de la derrota (código {proc.returncode})")
            final = titulo(hwnd)
            if "DERROTA" in final:
                break
            time.sleep(0.05)
        else:
            raise RuntimeError(f"No se llegó a la pantalla de derrota; último título: {final!r}")
        resumen["t_derrota_s"] = round(time.time() - t0, 1)
        time.sleep(0.25)
        capturar(hwnd, "07_derrota.png")
        resumen["titulo_final"] = titulo(hwnd)
        user32.PostMessageW(hwnd, 0x0010, 0, 0)
        try:
            proc.wait(timeout=8)
            resumen["cierre_forzado"] = False
        except subprocess.TimeoutExpired:
            proc.terminate()
            proc.wait(timeout=8)
            resumen["cierre_forzado"] = True
    except Exception as e:
        resumen["error"] = str(e)
        try:
            if proc.poll() is None:
                proc.terminate()
                proc.wait(timeout=8)
        except Exception:
            pass
    finally:
        log.close()
    resumen["codigo_salida"] = proc.returncode
    resumen["duracion_total_s"] = round(time.time() - t0, 1)
    limpio, fps, registros, hitos, oleadas_vistas, errores, avisos = analizar_log(leer_log(log_path))
    resumen["fps"] = (
        {"muestras": len(fps), "min": round(min(fps), 1), "max": round(max(fps), 1),
         "media": round(sum(fps) / len(fps), 1)} if fps else None
    )
    resumen["fps_registros"] = registros
    resumen["errores_log"] = errores
    resumen["avisos_log"] = avisos
    resumen["derrota_en_log"] = "Derrota:" in limpio
    if "error" not in resumen:
        if resumen.get("cierre_forzado"):
            resumen["error"] = "La ventana no se cerró limpiamente con WM_CLOSE"
        elif errores or avisos:
            resumen["error"] = f"La consola contiene {len(errores)} ERROR y {len(avisos)} WARN"
        elif not resumen["derrota_en_log"]:
            resumen["error"] = "No aparece la línea de derrota en la consola"
    with open(os.path.join(SALIDA, "consola_derrota.log"), "w", encoding="utf-8") as f:
        f.write(limpio)
    with open(os.path.join(SALIDA, "resumen_derrota.json"), "w", encoding="utf-8") as f:
        json.dump(resumen, f, ensure_ascii=False, indent=2)
    print(json.dumps({k: resumen.get(k) for k in (
        "error", "t_derrota_s", "duracion_total_s", "titulo_final", "fps", "derrota_en_log",
        "codigo_salida", "cierre_forzado")}, ensure_ascii=False, indent=2))
    return 0 if "error" not in resumen else 1


def main():
    if "--derrota" in sys.argv:
        return ejecutar_derrota()
    rapido = "--rapido" in sys.argv
    timeout = 240.0
    if not os.path.exists(EXE):
        print("No existe", EXE, "-> ejecuta antes: cargo build")
        return 1

    t0 = time.time()
    proc, log, log_path = lanzar()
    resumen = {
        "pid": proc.pid, "rapido": rapido,
        "entrada": "mensajes Win32 dirigidos a la ventana (WM_KEYDOWN/WM_KEYUP, WM_MOUSEMOVE/WM_LBUTTONDOWN/UP)",
        "captura": "PrintWindow con PW_RENDERFULLCONTENT sobre el área cliente",
    }
    frames_combate: list[Image.Image] = []
    frames_oleada7: list[Image.Image] = []
    muestras = []
    capturas = []
    max_oleada = 0
    max_enemigos = 0
    oleada_actual = 0
    ultimo_cambio_e = 0.0
    ultimo_e = None
    liberado = False
    patrulla = None
    space_pulsado = False
    try:
        hwnd = esperar_ventana(proc)
        resumen["t_ventana_s"] = round(time.time() - t0, 2)
        # Dar tiempo a que los pipelines de sprites estén listos: los primeros
        # ~1 s tras el primer FPS solo pinta el HUD (el pipeline 2D compila en
        # segundo plano). Con 1,5 s la primera captura ya muestra la arena.
        time.sleep(1.5)
        capturar_escena(hwnd, "01_inicio.png")
        capturas.append("01_inicio.png")
        ancho_cliente, alto_cliente = tamano_cliente(hwnd)

        # --- Comprobación de apuntado manual con ratón (oleada 1, sin mover al jugador) ---
        limite = time.time() + 4.0
        while time.time() < limite:
            m = TITULO_RE.search(titulo(hwnd))
            if m and int(m.group(1)) == 1 and int(m.group(2)) >= 20:
                break
            time.sleep(0.03)
        raton_x, raton_y = ancho_cliente // 2 + 260, alto_cliente // 2
        mover_raton(hwnd, raton_x, raton_y)
        time.sleep(0.08)
        boton_izquierdo(hwnd, raton_x, raton_y, True)
        # Mantener el clic y pequeños movimientos (como haría una persona) para
        # que se vean giro, balas y una baja; así la prueba no depende de que la
        # composición de la ventana ocluida actualice en un solo fotograma.
        fin_clic = time.time() + 1.3
        paso = 0
        while time.time() < fin_clic:
            mover_raton(hwnd, raton_x + (paso % 2), raton_y, boton=True)
            paso += 1
            time.sleep(0.025)
        capturar_escena(hwnd, "06_apuntado_manual_raton.png")
        capturas.append("06_apuntado_manual_raton.png")
        resumen["prueba_raton_titulo"] = titulo(hwnd)
        boton_izquierdo(hwnd, raton_x, raton_y, False)
        time.sleep(0.08)

        # --- Disparo asistido con Espacio y ruta de esquiva ---
        pulsar(hwnd, "Space", True)
        space_pulsado = True
        patrulla = Patrulla(hwnd)
        patrulla.empezar(time.time())

        capturas_pedidas = {
            (2, 15): "02_combate_oleada2.png",
            (4, 25): "03_combate_oleada4.png",
            (6, 50): "04_combate_oleada6.png",
        }
        hechas = set()
        ultimo_gif_combate = 0.0
        ultimo_gif_7 = 0.0
        ultimo_refresco = 0.0
        t_ultimo_titulo = time.time()
        while time.time() - t0 < timeout:
            if proc.poll() is not None:
                raise RuntimeError(f"El proceso terminó durante la partida (código {proc.returncode})")
            ahora = time.time()
            t = titulo(hwnd)
            if "DERROTA" in t:
                resumen["derrota"] = True
                raise RuntimeError(f"El jugador fue derrotado antes de completar la evidencia: {t}")
            m = TITULO_RE.search(t)
            if not m:
                time.sleep(0.02)
                continue
            oleada, enemigos, fps_titulo = int(m.group(1)), int(m.group(2)), int(m.group(3))
            max_oleada = max(max_oleada, oleada)
            max_enemigos = max(max_enemigos, enemigos)
            if ahora - t_ultimo_titulo >= 0.2:
                muestras.append({"t": round(ahora - t0, 2), "oleada": oleada,
                                 "enemigos": enemigos, "fps_titulo": fps_titulo})
                t_ultimo_titulo = ahora
            if enemigos != ultimo_e:
                ultimo_e = enemigos
                ultimo_cambio_e = ahora
            if oleada != oleada_actual:
                oleada_actual = oleada
                ultimo_cambio_e = ahora
                if oleada > 1:
                    print(f"  oleada {oleada} (t={ahora - t0:.1f}s, E={enemigos})", flush=True)

            if oleada >= 7:
                if not liberado:
                    pulsar(hwnd, "Space", False)
                    space_pulsado = False
                    liberado = True
                    resumen["t_liberacion_disparo_s"] = round(ahora - t0, 2)
                    print(f"  oleada 7 detectada (t={ahora - t0:.1f}s): se suelta Espacio", flush=True)
                if not rapido and ahora - ultimo_gif_7 >= 0.08:
                    frames_oleada7.append(captura_ventana(hwnd).resize((640, 360)))
                    ultimo_gif_7 = ahora
                # Esperar a que termine de aparecer la oleada y el conteo quede estable.
                if enemigos >= 100 and ahora - ultimo_cambio_e >= 0.35:
                    nombre = "05_oleada7_100_o_mas_enemigos.png"
                    img = capturar(hwnd, nombre)
                    capturas.append(nombre)
                    if not rapido:
                        frames_oleada7.append(img.resize((640, 360)))
                    resumen["t_captura_100_s"] = round(ahora - t0, 2)
                    resumen["enemigos_en_captura"] = enemigos
                    print(f"  captura con {enemigos} enemigos activos (t={ahora - t0:.1f}s)", flush=True)
                    break
            else:
                if not space_pulsado:
                    pulsar(hwnd, "Space", True)
                    space_pulsado = True
                if not rapido:
                    for (o_objetivo, e_minimo), nombre in capturas_pedidas.items():
                        if nombre not in hechas and oleada == o_objetivo and enemigos >= e_minimo:
                            capturar(hwnd, nombre)
                            capturas.append(nombre)
                            hechas.add(nombre)
                    if len(frames_combate) < 60 and ahora - ultimo_gif_combate >= 0.35:
                        frames_combate.append(captura_ventana(hwnd).resize((640, 360)))
                        ultimo_gif_combate = ahora

            patrulla.actualizar(ahora)
            if ahora - ultimo_refresco >= 0.15:
                refrescar_pulsadas(hwnd)
                ultimo_refresco = ahora
            time.sleep(0.02)
        else:
            raise RuntimeError(
                f"Tiempo agotado ({timeout:.0f}s) sin llegar a la captura de 100+ enemigos "
                f"(oleada máx. {max_oleada}, enemigos máx. {max_enemigos})"
            )

        # Un instante más de evidencia visual (mismo estado, sin disparar).
        patrulla.parar()
        soltar_todo(hwnd)
        time.sleep(0.25)
        if not rapido:
            frames_oleada7.append(captura_ventana(hwnd).resize((640, 360)))

        resumen["max_oleada_titulo"] = max_oleada
        resumen["max_enemigos_titulo"] = max_enemigos
        resumen["capturas"] = capturas

        user32.PostMessageW(hwnd, 0x0010, 0, 0)
        try:
            proc.wait(timeout=8)
            resumen["cierre_forzado"] = False
        except subprocess.TimeoutExpired:
            proc.terminate()
            proc.wait(timeout=8)
            resumen["cierre_forzado"] = True
        resumen["codigo_salida"] = proc.returncode
        resumen["duracion_total_s"] = round(time.time() - t0, 1)
        resumen["muestras_titulo"] = muestras
        if not rapido:
            resumen["gif_combate"] = guardar_gif(frames_combate, "combate.gif", 350)
            resumen["gif_oleada7"] = guardar_gif(frames_oleada7, "oleada7.gif", 90)
    except Exception as e:
        resumen["error"] = str(e)
        if "hwnd" in locals() and hwnd:
            soltar_todo(hwnd)
        if patrulla:
            patrulla.parar()
        try:
            if proc.poll() is None:
                proc.terminate()
                proc.wait(timeout=8)
        except Exception:
            pass
        resumen["codigo_salida"] = proc.returncode
    finally:
        if "hwnd" in locals() and hwnd:
            soltar_todo(hwnd)
        log.close()

    limpio, fps, registros, hitos, oleadas_vistas, errores, avisos = analizar_log(leer_log(log_path))
    if fps:
        resumen["fps"] = {
            "muestras": len(fps), "min": round(min(fps), 1), "max": round(max(fps), 1),
            "media": round(sum(fps) / len(fps), 1),
        }
    resumen["fps_registros"] = registros
    resumen["hitos"] = hitos
    resumen["oleadas_vistas_log"] = oleadas_vistas
    resumen["errores_log"] = errores
    resumen["avisos_log"] = avisos
    resumen["pico_enemigos_log"] = max((r["enemigos"] for r in registros), default=0)
    resumen["pico_registrado_log"] = max((r["pico"] for r in registros), default=0)
    if "error" not in resumen:
        if max_enemigos < 100:
            resumen["error"] = f"Solo se observaron {max_enemigos} enemigos activos (se exigen 100+)"
        elif errores or avisos:
            resumen["error"] = f"La consola contiene {len(errores)} ERROR y {len(avisos)} WARN"
        elif resumen.get("cierre_forzado"):
            resumen["error"] = "La ventana no se cerró limpiamente con WM_CLOSE"
        elif "enemigos_en_captura" not in resumen:
            resumen["error"] = "No se tomó la captura de la oleada con 100+ enemigos"
    with open(os.path.join(SALIDA, "resumen.json"), "w", encoding="utf-8") as f:
        json.dump(resumen, f, ensure_ascii=False, indent=2)
    with open(os.path.join(SALIDA, "consola_limpia.log"), "w", encoding="utf-8") as f:
        f.write(limpio)
    print(json.dumps({k: resumen.get(k) for k in (
        "error", "duracion_total_s", "max_oleada_titulo", "max_enemigos_titulo", "enemigos_en_captura",
        "fps", "hitos", "codigo_salida", "cierre_forzado", "gif_combate", "gif_oleada7")},
        ensure_ascii=False, indent=2))
    return 0 if "error" not in resumen else 1


if __name__ == "__main__":
    sys.exit(main())
