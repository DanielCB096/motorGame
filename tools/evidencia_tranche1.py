"""Evidencia automática del tranche 1 de Arena Bevy (solo Windows).

Lanza el ejecutable, espera la ventana, mete foco con un clic, mantiene teclas reales
(WASD y flechas) con keybd_event, captura la zona cliente de la ventana en varios
momentos y graba fotogramas para un GIF. Cierra la ventana al terminar.

Uso (desde la raíz del proyecto, después de `cargo build`):
    python tools/evidencia_tranche1.py
Salida: evidencia/tranche1/
"""
import ctypes
import json
import os
import subprocess
import sys
import time
from ctypes import wintypes

from PIL import Image, ImageGrab

RAIZ = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
EXE = os.path.join(RAIZ, "target", "debug", "arena-bevy.exe")
SALIDA = os.path.join(RAIZ, "evidencia", "tranche1")
os.makedirs(SALIDA, exist_ok=True)

user32 = ctypes.windll.user32
try:
    ctypes.windll.shcore.SetProcessDpiAwareness(2)
except Exception:
    user32.SetProcessDPIAware()


class RECT(ctypes.Structure):
    _fields_ = [("left", wintypes.LONG), ("top", wintypes.LONG), ("right", wintypes.LONG), ("bottom", wintypes.LONG)]


class POINT(ctypes.Structure):
    _fields_ = [("x", wintypes.LONG), ("y", wintypes.LONG)]


EnumWindowsProc = ctypes.WINFUNCTYPE(wintypes.BOOL, wintypes.HWND, wintypes.LPARAM)

KEYS = {
    "W": (0x57, False), "A": (0x41, False), "S": (0x53, False), "D": (0x44, False),
    "Left": (0x25, True), "Up": (0x26, True), "Right": (0x27, True), "Down": (0x28, True),
}
EXTENDED = 0x0001
KEYUP = 0x0002

pulsadas = set()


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


def zona_cliente(hwnd):
    rc = RECT()
    user32.GetClientRect(hwnd, ctypes.byref(rc))
    pt = POINT(0, 0)
    user32.ClientToScreen(hwnd, ctypes.byref(pt))
    return (pt.x, pt.y, pt.x + rc.right, pt.y + rc.bottom)


def kdown(k):
    vk, ext = KEYS[k]
    scan = user32.MapVirtualKeyW(vk, 0)
    user32.keybd_event(vk, scan, EXTENDED if ext else 0, 0)
    pulsadas.add(k)


def kup(k):
    vk, ext = KEYS[k]
    scan = user32.MapVirtualKeyW(vk, 0)
    user32.keybd_event(vk, scan, KEYUP | (EXTENDED if ext else 0), 0)
    pulsadas.discard(k)


def soltar_todo():
    for k in list(pulsadas):
        kup(k)


def capturar(hwnd, nombre):
    img = ImageGrab.grab(bbox=zona_cliente(hwnd), all_screens=True)
    ruta = os.path.join(SALIDA, nombre)
    img.save(ruta)
    return img


def main():
    if not os.path.exists(EXE):
        print("No existe", EXE, "-> ejecuta antes: cargo build")
        return 1
    log_path = os.path.join(SALIDA, "consola_ejecucion.log")
    log = open(log_path, "wb")
    t0 = time.time()
    # Bevy resuelve assets/ contra CARGO_MANIFEST_DIR si existe (lo que hace `cargo run`);
    # al lanzar el .exe a pelo busca assets/ junto al ejecutable, así que lo definimos aquí.
    entorno = dict(os.environ, CARGO_MANIFEST_DIR=RAIZ)
    proc = subprocess.Popen([EXE], cwd=RAIZ, env=entorno, stdout=log, stderr=subprocess.STDOUT)
    resumen = {"pid": proc.pid}
    try:
        hwnd = None
        for _ in range(200):
            if proc.poll() is not None:
                raise RuntimeError(f"El proceso terminó antes de abrir ventana (código {proc.returncode})")
            hwnd, t = buscar_ventana(proc.pid)
            if hwnd and "FPS" in t:
                break
            time.sleep(0.1)
        if not hwnd:
            raise RuntimeError("No se encontró la ventana 'Arena Bevy'")
        resumen["t_ventana_s"] = round(time.time() - t0, 2)
        time.sleep(0.6)

        # Foco: mostrar, traer al frente y un clic dentro del cliente.
        user32.ShowWindow(hwnd, 5)
        user32.SetForegroundWindow(hwnd)
        bbox = zona_cliente(hwnd)
        cx, cy = (bbox[0] + bbox[2]) // 2, (bbox[1] + bbox[3]) // 2
        user32.SetCursorPos(cx, cy)
        user32.mouse_event(0x0002, 0, 0, 0, 0)
        user32.mouse_event(0x0004, 0, 0, 0, 0)
        time.sleep(0.4)
        resumen["zona_cliente"] = list(bbox)

        capturar(hwnd, "01_inicio.png")
        gif = []

        def grabar_gif(n, cada=0.09):
            for _ in range(n):
                img = ImageGrab.grab(bbox=bbox, all_screens=True).resize((640, 360))
                gif.append(img)
                time.sleep(cada)

        # 1) D (derecha) mientras se graba el GIF
        kdown("D")
        grabar_gif(10)
        capturar(hwnd, "02_teclado_d_derecha.png")

        # 2) D + W (diagonal arriba-derecha)
        kdown("W")
        grabar_gif(10)
        capturar(hwnd, "03_teclado_dw_diagonal.png")
        kup("W")
        kup("D")

        # 3) D + S mantenidos hasta topar con la esquina inferior derecha
        kdown("D")
        kdown("S")
        time.sleep(2.6)
        capturar(hwnd, "04_teclado_ds_derecha_bajando.png")
        kup("S")
        kup("D")

        # 4) W + A hasta la esquina superior izquierda (prueba de límites y de WASD)
        kdown("W")
        kdown("A")
        time.sleep(2.8)
        capturar(hwnd, "05_teclado_wa_tope_superior.png")
        kup("W")
        kup("A")

        # 5) Flecha izquierda (input con flechas)
        kdown("Left")
        time.sleep(1.0)
        kup("Left")
        capturar(hwnd, "06_flecha_izquierda.png")

        # 6) Flecha abajo (input con flechas)
        kdown("Down")
        time.sleep(0.8)
        kup("Down")
        capturar(hwnd, "07_flecha_abajo.png")

        resumen["titulo_final"] = titulo(hwnd)
        time.sleep(1.2)
        resumen["titulo_final_2"] = titulo(hwnd)

        if gif:
            gif[0].save(
                os.path.join(SALIDA, "movimiento.gif"),
                save_all=True,
                append_images=gif[1:],
                duration=90,
                loop=0,
                optimize=True,
            )
            resumen["gif_fotogramas"] = len(gif)

        # Cerrar con WM_CLOSE
        user32.PostMessageW(hwnd, 0x0010, 0, 0)
        try:
            proc.wait(timeout=6)
        except subprocess.TimeoutExpired:
            proc.terminate()
            proc.wait(timeout=5)
        resumen["codigo_salida"] = proc.returncode
        resumen["duracion_total_s"] = round(time.time() - t0, 1)
    except Exception as e:
        resumen["error"] = str(e)
        soltar_todo()
        try:
            proc.terminate()
        except Exception:
            pass
    finally:
        soltar_todo()
        log.close()
    with open(os.path.join(SALIDA, "resumen.json"), "w", encoding="utf-8") as f:
        json.dump(resumen, f, ensure_ascii=False, indent=2)
    print(json.dumps(resumen, ensure_ascii=False, indent=2))
    return 0 if "error" not in resumen else 1


if __name__ == "__main__":
    sys.exit(main())
