"""Evidencia automática del tranche 5 de Arena Bevy (solo Windows).

Flujo sobre el MISMO ejecutable:
  menú T5 -> Jugar 2D con Enter -> combate y FPS -> pausa y congelación ->
  volver al menú con M -> escena 3D con la tecla 3 -> mover la nave con D+W
  (captura y GIF) -> volver al menú con Esc -> entrar de nuevo a la escena 3D
  pulsando el botón UI ESCENA 3D -> volver al menú -> cerrar con WM_CLOSE.

Comprueba títulos, 16 pruebas unitarias no (eso lo hace cargo test), FPS 2D y
3D, que la escena 3D cambia al mover la nave, la ausencia de WARN/ERROR en la
consola y que el cierre es limpio.

Por defecto usa target/debug/arena-bevy.exe con CARGO_MANIFEST_DIR (como
`cargo run`). Para probar el paquete release sin el manifiesto de Cargo:
  $env:ARENA_BEVY_EVIDENCIA_EXE = "...\\dist\\arena-bevy-windows\\arena-bevy.exe"
  $env:ARENA_BEVY_EVIDENCIA_SALIDA = "...\\evidencia\\tranche5\\release"
  $env:ARENA_BEVY_EVIDENCIA_SIN_MANIFEST = "1"
  python tools/evidencia_tranche5.py

Uso normal (desde la raíz, después de `cargo build`):
    python tools/evidencia_tranche5.py
Salida: evidencia/tranche5/
"""
from __future__ import annotations

import hashlib
import json
import os
import re
import subprocess
import sys
import time

from PIL import Image, ImageChops

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.join(ROOT, "tools"))
import evidencia_tranche2 as ev  # noqa: E402
import evidencia_tranche3 as ev3  # noqa: E402

DEFAULT_EXE = os.path.join(ROOT, "target", "debug", "arena-bevy.exe")
DEFAULT_SALIDA = os.path.join(ROOT, "evidencia", "tranche5")
EXE = os.path.abspath(os.environ.get("ARENA_BEVY_EVIDENCIA_EXE", DEFAULT_EXE))
SALIDA = os.path.abspath(os.environ.get("ARENA_BEVY_EVIDENCIA_SALIDA", DEFAULT_SALIDA))
USA_MANIFEST = os.environ.get("ARENA_BEVY_EVIDENCIA_SIN_MANIFEST", "0") != "1"
RECORD = os.path.join(SALIDA, "record_t5.json")
LOG = os.path.join(SALIDA, "consola_tranche5.log")


def capturar(hwnd, nombre, espera=0.35):
    time.sleep(espera)
    img = ev.captura_ventana(hwnd)
    img.save(os.path.join(SALIDA, nombre), optimize=True)
    return img


def lanzar():
    log = open(LOG, "wb")
    entorno = dict(os.environ, ARENA_BEVY_RECORD_FILE=RECORD)
    if USA_MANIFEST:
        entorno["CARGO_MANIFEST_DIR"] = ROOT
        cwd = ROOT
    else:
        # Paquete release: el ejecutable debe encontrar assets/ por su cuenta.
        entorno.pop("CARGO_MANIFEST_DIR", None)
        cwd = os.path.dirname(EXE)
    inicio = None
    if os.name == "nt":
        # Muestra la ventana de prueba sin robar el foco a quien esté jugando o
        # trabajando en primer plano (la evidencia usa mensajes dirigidos).
        inicio = subprocess.STARTUPINFO()
        inicio.dwFlags |= subprocess.STARTF_USESHOWWINDOW
        inicio.wShowWindow = 4  # SW_SHOWNOACTIVATE
    proc = subprocess.Popen(
        [EXE], cwd=cwd, env=entorno, stdout=log, stderr=subprocess.STDOUT,
        startupinfo=inicio,
    )
    return proc, log


def analizar_log(ruta):
    texto = open(ruta, encoding="utf-8", errors="replace").read()
    limpio = re.sub(r"\x1b\[[0-9;]*[A-Za-z]", "", texto)
    lineas = limpio.splitlines()
    registros = []
    for linea in lineas:
        m = ev3.RE_FPS.search(linea)
        if m:
            registros.append({
                "fps": float(m.group(1)), "estado": m.group(2), "oleada": int(m.group(3)),
                "enemigos": int(m.group(4)), "pico": int(m.group(5)), "vida": int(m.group(6)),
                "puntos": int(m.group(7)), "record": int(m.group(8)), "particulas": int(m.group(9)),
            })
    errores = [l.strip() for l in lineas if re.search(r"\bERROR\b", l)]
    avisos = [l.strip() for l in lineas if re.search(r"\bWARN\b", l)]
    return limpio, registros, errores, avisos


def stats_fps(registros, estado):
    valores = [r["fps"] for r in registros if r["estado"] == estado]
    if not valores:
        return None
    return {
        "muestras": len(valores), "min": round(min(valores), 1), "max": round(max(valores), 1),
        "media": round(sum(valores) / len(valores), 1),
    }


def diferencia_visual(ruta_a, ruta_b):
    """Porcentaje de píxeles que cambian de forma apreciable entre dos capturas."""
    a = Image.open(ruta_a).convert("RGB")
    b = Image.open(ruta_b).convert("RGB")
    if a.size != b.size:
        return 100.0
    diferencia = ImageChops.difference(a, b).convert("L")
    histograma = diferencia.histogram()
    cambiados = sum(histograma[16:])
    return round(100.0 * cambiados / (a.width * a.height), 2)


def main():
    os.makedirs(SALIDA, exist_ok=True)
    if not os.path.exists(EXE):
        print("No existe", EXE, "-> ejecuta antes: cargo build")
        return 1
    for nombre in os.listdir(SALIDA):
        ruta = os.path.join(SALIDA, nombre)
        if not os.path.isfile(ruta):
            continue
        if nombre.startswith(("consola_", "record_", "0")) or nombre in (
            "resumen.json", "escena3d.gif",
        ):
            os.remove(ruta)

    with open(EXE, "rb") as f:
        exe_sha256 = hashlib.sha256(f.read()).hexdigest()
    resumen = {
        "exe": EXE,
        "exe_sha256": exe_sha256,
        "usa_cargo_manifest_dir": USA_MANIFEST,
        "cwd": ROOT if USA_MANIFEST else os.path.dirname(EXE),
        "entrada": "mensajes Win32 dirigidos a la ventana (teclado y clic de ratón)",
        "captura": "PrintWindow (PW_RENDERFULLCONTENT) sobre el área cliente",
        "record_evidencia": RECORD,
    }
    capturas = []
    frames_gif = []
    t0 = time.time()
    proc, log = lanzar()
    hwnd = None
    try:
        hwnd, record_inicial, t_menu = ev3.esperar_menu(proc)
        if "Tranche 5" not in t_menu:
            raise RuntimeError(f"El menú no es del Tranche 5: {t_menu!r}")
        resumen["menu_inicial"] = {"record_en_titulo": record_inicial, "titulo": t_menu}
        time.sleep(0.7)
        capturar(hwnd, "01_menu_tranche5.png", espera=0.2)
        capturas.append("01_menu_tranche5.png")

        # 1) Partida 2D con Enter.
        ev3.pulsar_tecla(hwnd, "Enter")
        ev3.esperar_titulo(hwnd, lambda s: "MENU" not in s and "O1 E" in s, 4.0,
                           "entrar a partida con Enter")
        ev3.esperar_titulo(
            hwnd,
            lambda s: (m := ev3.RE_JUEGO.search(s)) is not None and int(m.group(2)) >= 12,
            6.0, "que aparezcan enemigos de la oleada 1",
        )
        capturar(hwnd, "02_partida_2d.png", espera=0.15)
        capturas.append("02_partida_2d.png")

        # 2) Combate 2D para medir FPS y hacer que el récord se mueva.
        ev.pulsar(hwnd, "D", True)
        ev.pulsar(hwnd, "Space", True)
        ev3.mantener(hwnd, 2.8)
        ev.soltar_todo(hwnd)
        capturar(hwnd, "03_combate_2d.png", espera=0.15)
        capturas.append("03_combate_2d.png")

        # 3) Pausa con Esc: el estado debe congelarse y el récord guardarse.
        ev3.pulsar_tecla(hwnd, "Esc")
        t_pausa_1 = ev3.esperar_titulo(hwnd, lambda s: "PAUSA" in s, 3.0, "pausa con Esc")
        time.sleep(1.15)
        t_pausa_2 = ev.titulo(hwnd)
        m1, m2 = ev3.RE_JUEGO.search(t_pausa_1), ev3.RE_JUEGO.search(t_pausa_2)
        resumen["pausa_congela"] = bool(
            m1 and m2 and int(m1.group(1)) == int(m2.group(1)) and int(m1.group(2)) == int(m2.group(2))
        )
        capturar(hwnd, "04_pausa.png", espera=0.15)
        capturas.append("04_pausa.png")
        if os.path.exists(RECORD):
            resumen["record_en_archivo_tras_pausa"] = json.load(open(RECORD, encoding="utf-8"))

        # 4) Volver al menú con M y entrar a la escena 3D con la tecla 3.
        ev.soltar_todo(hwnd)
        ev3.pulsar_tecla(hwnd, "M")
        t_menu_2 = ev3.esperar_titulo(hwnd, lambda s: "MENU" in s, 4.0, "volver al menú con M")
        resumen["menu_tras_2d"] = t_menu_2
        time.sleep(0.6)
        capturar(hwnd, "05_menu_tras_2d.png", espera=0.15)
        capturas.append("05_menu_tras_2d.png")
        ev3.pulsar_tecla(hwnd, "3")
        t_3d = ev3.esperar_titulo(hwnd, lambda s: "ESCENA 3D" in s, 4.0, "entrar a la escena 3D con 3")
        resumen["escena3d_por_tecla"] = t_3d
        time.sleep(1.0)
        capturar(hwnd, "06_escena3d_inicio.png", espera=0.2)
        capturas.append("06_escena3d_inicio.png")

        # 5) Mover la nave en 3D (D+W) y guardar captura + GIF.
        ev.pulsar(hwnd, "D", True)
        ev.pulsar(hwnd, "W", True)
        ev3.mantener(hwnd, 2.0, grabar_gif=frames_gif, intervalo_gif=0.22)
        ev.soltar_todo(hwnd)
        capturar(hwnd, "07_escena3d_movida.png", espera=0.2)
        capturas.append("07_escena3d_movida.png")
        resumen["diferencia_pixeles_al_mover_3d_pct"] = diferencia_visual(
            os.path.join(SALIDA, "06_escena3d_inicio.png"),
            os.path.join(SALIDA, "07_escena3d_movida.png"),
        )

        # 6) Esc vuelve al menú; luego se entra a la escena 3D con el botón UI.
        ev3.pulsar_tecla(hwnd, "Esc")
        t_menu_3 = ev3.esperar_titulo(hwnd, lambda s: "MENU" in s, 4.0, "volver al menú desde 3D con Esc")
        resumen["menu_tras_3d"] = t_menu_3
        time.sleep(0.7)
        capturar(hwnd, "08_menu_tras_3d.png", espera=0.15)
        capturas.append("08_menu_tras_3d.png")
        ancho, alto = ev.tamano_cliente(hwnd)
        x_boton, y_boton = ancho // 2, round(alto * 0.597)
        resumen["clic_boton_3d"] = {"x": x_boton, "y": y_boton, "cliente": [ancho, alto]}
        ev.mover_raton(hwnd, x_boton, y_boton)
        time.sleep(0.18)
        ev.boton_izquierdo(hwnd, x_boton, y_boton, True)
        time.sleep(0.10)
        ev.boton_izquierdo(hwnd, x_boton, y_boton, False)
        t_3d_boton = ev3.esperar_titulo(
            hwnd, lambda s: "ESCENA 3D" in s, 4.0, "entrar a la escena 3D con el botón UI"
        )
        resumen["escena3d_por_boton"] = t_3d_boton
        resumen["clic_boton_3d_ok"] = True
        capturar(hwnd, "09_escena3d_por_boton.png", espera=0.5)
        capturas.append("09_escena3d_por_boton.png")
        ev3.pulsar_tecla(hwnd, "Esc")
        t_menu_4 = ev3.esperar_titulo(hwnd, lambda s: "MENU" in s, 4.0, "volver al menú tras el botón")
        resumen["menu_final"] = t_menu_4

        resumen["cierre_forzado"] = ev3.cerrar_limpio(hwnd, proc)
        hwnd = None
        resumen["codigo_salida"] = proc.returncode
    except Exception as e:
        resumen["error"] = str(e)
        if hwnd:
            ev.soltar_todo(hwnd)
            try:
                if proc.poll() is None:
                    proc.terminate()
                    proc.wait(timeout=8)
            except Exception:
                pass
        resumen["codigo_salida"] = proc.returncode
    finally:
        if hwnd:
            ev.soltar_todo(hwnd)
        log.close()

    limpio, registros, errores, avisos = analizar_log(LOG)
    with open(os.path.join(SALIDA, "consola_limpia.log"), "w", encoding="utf-8") as f:
        f.write(limpio + "\n")
    resumen["fps_por_estado"] = {
        estado: stats_fps(registros, estado) for estado in ("menu", "jugando", "pausa", "escena3d")
    }
    resumen["fps_registros"] = registros
    resumen["max_particulas"] = max((r["particulas"] for r in registros), default=0)
    resumen["hitos"] = [
        linea.split("arena_bevy: ")[-1].strip() for linea in limpio.splitlines()
        if any(clave in linea for clave in ("Escena 3D lista", "Configuracion cargada", "Partida iniciada"))
    ]
    resumen["errores_log"] = errores
    resumen["avisos_log"] = avisos
    resumen["capturas"] = capturas
    if frames_gif:
        frames_gif[0].save(
            os.path.join(SALIDA, "escena3d.gif"), save_all=True, append_images=frames_gif[1:],
            duration=220, loop=0, optimize=True,
        )
    resumen["gif_escena3d"] = os.path.exists(os.path.join(SALIDA, "escena3d.gif"))
    resumen["gif_frames"] = len(frames_gif)
    resumen["duracion_total_s"] = round(time.time() - t0, 1)

    if "error" not in resumen:
        if errores or avisos:
            resumen["error"] = f"La consola contiene {len(errores)} ERROR y {len(avisos)} WARN"
        elif resumen.get("cierre_forzado"):
            resumen["error"] = "La ventana no se cerró limpiamente con WM_CLOSE"
        elif resumen.get("codigo_salida") != 0:
            resumen["error"] = f"Código de salida inesperado: {resumen.get('codigo_salida')}"
        elif not resumen.get("pausa_congela"):
            resumen["error"] = "El estado de pausa no congeló oleada/enemigos"
        elif not resumen.get("fps_por_estado", {}).get("jugando"):
            resumen["error"] = "No hay muestras de FPS en la partida 2D"
        elif not resumen.get("fps_por_estado", {}).get("escena3d"):
            resumen["error"] = "No hay muestras de FPS en la escena 3D"
        elif resumen.get("diferencia_pixeles_al_mover_3d_pct", 0.0) < 5.0:
            resumen["error"] = "La captura 3D apenas cambia tras mover la nave"
        elif not resumen.get("gif_escena3d"):
            resumen["error"] = "No se generó el GIF de la escena 3D"
    with open(os.path.join(SALIDA, "resumen.json"), "w", encoding="utf-8") as f:
        json.dump(resumen, f, ensure_ascii=False, indent=2)
    claves = (
        "error", "duracion_total_s", "menu_inicial", "menu_tras_2d", "escena3d_por_tecla",
        "diferencia_pixeles_al_mover_3d_pct", "menu_tras_3d", "escena3d_por_boton",
        "menu_final", "fps_por_estado", "max_particulas", "gif_escena3d", "gif_frames",
        "pausa_congela", "record_en_archivo_tras_pausa", "codigo_salida", "cierre_forzado",
        "capturas", "errores_log", "avisos_log",
    )
    print(json.dumps({k: resumen.get(k) for k in claves}, ensure_ascii=False, indent=2))
    return 0 if "error" not in resumen else 1


if __name__ == "__main__":
    sys.exit(main())
