"""Evidencia automática del tranche 6 de Arena Bevy (solo Windows).

Dos ejecuciones del MISMO binario:

  1. Configuración por defecto:
     menú T6 -> 2D con disparo asistido (mata enemigos, puntos y partículas) ->
     pausa 2D -> menú -> arena 3D -> apuntado con ratón y clic izquierdo ->
     combate 3D con Espacio + D (GIF) -> pausa 3D -> reanudar con P -> pausa ->
     volver al menú con el botón UI -> entrar de nuevo con el botón ARENA 3D ->
     pausa -> M -> menú -> cierre.
  2. ARENA_BEVY_CONFIG_FILE=config_3d_prueba.toml:
     menú -> arena 3D -> oleada 1 (8) superada -> oleada 2 (12) -> dejar de
     disparar -> DERROTA 3D con NUEVO RECORD -> R reintenta -> pausa -> M ->
     menú -> cierre.

Comprueba títulos, puntuaciones y partículas en los logs, oleada 2, derrota,
reintento, récord, botones UI, 0 ERROR/0 WARN y cierres limpios.

Uso normal (desde la raíz, después de `cargo build`):
    python tools/evidencia_tranche6.py
Salida: evidencia/tranche6/

Para probar el paquete release sin CARGO_MANIFEST_DIR:
    $env:ARENA_BEVY_EVIDENCIA_EXE = "...\\dist\\arena-bevy-windows\\arena-bevy.exe"
    $env:ARENA_BEVY_EVIDENCIA_SALIDA = "...\\evidencia\\tranche6\\release"
    $env:ARENA_BEVY_EVIDENCIA_SIN_MANIFEST = "1"
    python tools/evidencia_tranche6.py
"""
from __future__ import annotations

import hashlib
import json
import os
import re
import subprocess
import sys
import time

from PIL import ImageChops

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.join(ROOT, "tools"))
import evidencia_tranche2 as ev  # noqa: E402
import evidencia_tranche3 as ev3  # noqa: E402

DEFAULT_EXE = os.path.join(ROOT, "target", "debug", "arena-bevy.exe")
DEFAULT_SALIDA = os.path.join(ROOT, "evidencia", "tranche6")
EXE = os.path.abspath(os.environ.get("ARENA_BEVY_EVIDENCIA_EXE", DEFAULT_EXE))
SALIDA = os.path.abspath(os.environ.get("ARENA_BEVY_EVIDENCIA_SALIDA", DEFAULT_SALIDA))
USA_MANIFEST = os.environ.get("ARENA_BEVY_EVIDENCIA_SIN_MANIFEST", "0") != "1"
CONFIG_PRUEBA = os.path.join(ROOT, "evidencia", "tranche6", "config_3d_prueba.toml")


def capturar(hwnd, nombre, espera=0.45):
    time.sleep(espera)
    img = ev.captura_ventana(hwnd)
    img.save(os.path.join(SALIDA, nombre), optimize=True)
    return img


def tecla(hwnd, nombre, espera=0.09):
    ev.pulsar(hwnd, nombre, True)
    time.sleep(espera)
    ev.pulsar(hwnd, nombre, False)


def mantener(hwnd, segundos, fotogramas_gif=None, intervalo_gif=0.24):
    """Mantiene las teclas actuales y, si se pide, graba un GIF reducido."""
    fin = time.time() + segundos
    ultimo = 0.0
    while time.time() < fin:
        ev.refrescar_pulsadas(hwnd)
        if fotogramas_gif is not None and time.time() - ultimo >= intervalo_gif:
            fotogramas_gif.append(ev.captura_ventana(hwnd).resize((640, 360)))
            ultimo = time.time()
        time.sleep(0.025)


def lanzar(log_path, config_path, record_path):
    log = open(log_path, "wb")
    entorno = dict(os.environ, ARENA_BEVY_RECORD_FILE=record_path)
    if USA_MANIFEST:
        entorno["CARGO_MANIFEST_DIR"] = ROOT
        cwd = ROOT
    else:
        entorno.pop("CARGO_MANIFEST_DIR", None)
        cwd = os.path.dirname(EXE)
    if config_path:
        entorno["ARENA_BEVY_CONFIG_FILE"] = config_path
    else:
        entorno.pop("ARENA_BEVY_CONFIG_FILE", None)
    inicio = None
    if os.name == "nt":
        inicio = subprocess.STARTUPINFO()
        inicio.dwFlags |= subprocess.STARTF_USESHOWWINDOW
        inicio.wShowWindow = 4  # SW_SHOWNOACTIVATE
    proc = subprocess.Popen(
        [EXE], cwd=cwd, env=entorno, stdout=log, stderr=subprocess.STDOUT, startupinfo=inicio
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
    from PIL import Image
    a = Image.open(ruta_a).convert("RGB")
    b = Image.open(ruta_b).convert("RGB")
    if a.size != b.size:
        return 100.0
    histograma = ImageChops.difference(a, b).convert("L").histogram()
    return round(100.0 * sum(histograma[16:]) / (a.width * a.height), 2)


def maximo(registros, estado, campo):
    valores = [r[campo] for r in registros if r["estado"] == estado]
    return max(valores) if valores else 0


def ejecutar_1_default(rec1, log1):
    """Ejecución 1: configuración por defecto, 2D y 3D, botones y pausa."""
    datos = {}
    for p in (rec1, rec1 + ".bak", rec1 + ".tmp"):
        if os.path.exists(p):
            os.remove(p)
    proc, log = lanzar(log1, None, rec1)
    hwnd = None
    try:
        hwnd, record_inicial, t_menu = ev3.esperar_menu(proc)
        if not re.search(r"Tranche (6|7|8|9|10)", t_menu):
            raise RuntimeError(f"El menú no es de un tranche soportado (6/7/8/9/10): {t_menu!r}")
        datos["menu_inicial"] = {"record_en_titulo": record_inicial, "titulo": t_menu}
        time.sleep(0.7)
        capturar(hwnd, "01_menu_tranche6.png", espera=0.15)

        # --- 2D: Enter, disparo asistido y partículas ---
        tecla(hwnd, "Enter")
        ev3.esperar_titulo(hwnd, lambda s: "MENU" not in s and "O1 E" in s, 4.0,
                           "entrar a partida 2D")
        ev3.esperar_titulo(
            hwnd,
            lambda s: (m := ev3.RE_JUEGO.search(s)) is not None and int(m.group(2)) >= 12,
            6.0, "enemigos de la oleada 1 2D",
        )
        capturar(hwnd, "02_2d_inicio.png", espera=0.15)
        ev.pulsar(hwnd, "Space", True)
        mantener(hwnd, 3.0)
        ev.soltar_todo(hwnd)
        time.sleep(0.35)
        capturar(hwnd, "03_2d_combate.png", espera=0.1)
        datos["titulo_2d_combate"] = ev.titulo(hwnd)

        # --- Pausa 2D: debe congelar y M vuelve al menú ---
        tecla(hwnd, "Esc")
        t_pausa_1 = ev3.esperar_titulo(hwnd, lambda s: "PAUSA" in s and "3D" not in s, 3.0,
                                       "pausa 2D")
        time.sleep(1.15)
        t_pausa_2 = ev.titulo(hwnd)
        m1, m2 = ev3.RE_JUEGO.search(t_pausa_1), ev3.RE_JUEGO.search(t_pausa_2)
        datos["pausa_2d_congela"] = bool(
            m1 and m2 and int(m1.group(1)) == int(m2.group(1))
            and int(m1.group(2)) == int(m2.group(2))
        )
        capturar(hwnd, "04_2d_pausa.png", espera=0.15)
        ev.soltar_todo(hwnd)
        tecla(hwnd, "M")
        t_menu_2 = ev3.esperar_titulo(hwnd, lambda s: "MENU" in s, 4.0, "menú tras 2D")
        datos["menu_tras_2d"] = t_menu_2
        time.sleep(0.6)
        capturar(hwnd, "05_menu_tras_2d.png", espera=0.15)
        if os.path.exists(rec1):
            datos["record_tras_2d"] = json.load(open(rec1, encoding="utf-8"))

        # --- Arena 3D con la tecla 3 y apuntado con ratón ---
        tecla(hwnd, "3")
        t_3d = ev3.esperar_titulo(hwnd, lambda s: " 3D O1 E" in s, 6.0, "arena 3D con 3")
        datos["titulo_3d_inicio"] = t_3d
        time.sleep(0.9)
        capturar(hwnd, "06_3d_inicio.png", espera=0.2)
        ancho, alto = ev.tamano_cliente(hwnd)
        x_raton, y_raton = round(ancho * 300 / 1280), round(alto * 250 / 720)
        ev.mover_raton(hwnd, x_raton, y_raton)
        time.sleep(0.2)
        ev.boton_izquierdo(hwnd, x_raton, y_raton, True)
        fin = time.time() + 3.0
        while time.time() < fin:
            ev.mover_raton(hwnd, x_raton, y_raton, boton=True)
            time.sleep(0.04)
        ev.boton_izquierdo(hwnd, x_raton, y_raton, False)
        time.sleep(0.35)
        capturar(hwnd, "07_3d_raton.png", espera=0.1)
        datos["titulo_3d_raton"] = ev.titulo(hwnd)

        # --- Combate 3D con Espacio + D y GIF ---
        fotogramas = []
        ev.pulsar(hwnd, "Space", True)
        ev.pulsar(hwnd, "D", True)
        mantener(hwnd, 2.4, fotogramas_gif=fotogramas)
        ev.soltar_todo(hwnd)
        time.sleep(0.35)
        capturar(hwnd, "08_3d_combate.png", espera=0.1)
        datos["titulo_3d_combate"] = ev.titulo(hwnd)
        datos["diferencia_pixeles_3d_pct"] = diferencia_visual(
            os.path.join(SALIDA, "06_3d_inicio.png"),
            os.path.join(SALIDA, "08_3d_combate.png"),
        )
        if fotogramas:
            fotogramas[0].save(
                os.path.join(SALIDA, "arena3d.gif"), save_all=True,
                append_images=fotogramas[1:], duration=240, loop=0, optimize=True,
            )
        datos["gif_arena3d"] = os.path.exists(os.path.join(SALIDA, "arena3d.gif"))
        datos["gif_fotogramas"] = len(fotogramas)

        # --- Pausa 3D: congelación, reanudar con P, pausa y botón UI ---
        tecla(hwnd, "Esc")
        t_pausa_3d_1 = ev3.esperar_titulo(hwnd, lambda s: "PAUSA 3D" in s, 3.0, "pausa 3D")
        time.sleep(1.15)
        t_pausa_3d_2 = ev.titulo(hwnd)
        m1, m2 = ev3.RE_JUEGO.search(t_pausa_3d_1), ev3.RE_JUEGO.search(t_pausa_3d_2)
        datos["pausa_3d_congela"] = bool(
            m1 and m2 and int(m1.group(1)) == int(m2.group(1))
            and int(m1.group(2)) == int(m2.group(2))
            and "PAUSA 3D" in t_pausa_3d_2
        )
        capturar(hwnd, "09_3d_pausa.png", espera=0.15)
        tecla(hwnd, "P")
        ev3.esperar_titulo(
            hwnd, lambda s: " 3D O" in s and "PAUSA" not in s, 3.0, "reanudar 3D con P"
        )
        datos["reanudar_3d_con_p"] = True
        time.sleep(0.35)
        tecla(hwnd, "Esc")
        ev3.esperar_titulo(hwnd, lambda s: "PAUSA 3D" in s, 3.0, "segunda pausa 3D")
        x_boton, y_boton = ancho // 2, round(alto * 0.638)
        ev.mover_raton(hwnd, x_boton, y_boton)
        time.sleep(0.2)
        ev.boton_izquierdo(hwnd, x_boton, y_boton, True)
        time.sleep(0.1)
        ev.boton_izquierdo(hwnd, x_boton, y_boton, False)
        t_menu_3 = ev3.esperar_titulo(hwnd, lambda s: "MENU" in s, 4.0,
                                      "volver al menú con el botón de pausa 3D")
        datos["menu_tras_3d"] = t_menu_3
        datos["boton_pausa_3d_ok"] = True
        time.sleep(0.6)
        capturar(hwnd, "10_menu_tras_3d.png", espera=0.15)
        if os.path.exists(rec1):
            datos["record_tras_3d"] = json.load(open(rec1, encoding="utf-8"))

        # --- Entrar otra vez con el botón del menú ARENA 3D ---
        x_boton, y_boton = ancho // 2, round(alto * 0.597)
        datos["clic_boton_arena3d"] = {"x": x_boton, "y": y_boton, "cliente": [ancho, alto]}
        ev.mover_raton(hwnd, x_boton, y_boton)
        time.sleep(0.2)
        ev.boton_izquierdo(hwnd, x_boton, y_boton, True)
        time.sleep(0.1)
        ev.boton_izquierdo(hwnd, x_boton, y_boton, False)
        t_3d_boton = ev3.esperar_titulo(hwnd, lambda s: " 3D O1 E" in s, 4.0,
                                        "entrar a la arena 3D con el botón del menú")
        datos["titulo_3d_por_boton"] = t_3d_boton
        datos["boton_arena3d_ok"] = True
        time.sleep(0.7)
        capturar(hwnd, "11_3d_por_boton.png", espera=0.15)

        # --- Salir: pausa 3D con Esc, menú con M ---
        tecla(hwnd, "Esc")
        ev3.esperar_titulo(hwnd, lambda s: "PAUSA 3D" in s, 3.0, "pausa 3D final")
        tecla(hwnd, "M")
        t_menu_4 = ev3.esperar_titulo(hwnd, lambda s: "MENU" in s, 4.0, "menú final")
        datos["menu_final"] = t_menu_4
        datos["cierre_forzado"] = ev3.cerrar_limpio(hwnd, proc)
        hwnd = None
        datos["codigo_salida"] = proc.returncode
    finally:
        if hwnd:
            ev.soltar_todo(hwnd)
            if proc.poll() is None:
                proc.terminate()
                proc.wait(timeout=8)
        log.close()
    return datos


def ejecutar_2_config_3d(rec2, log2):
    """Ejecución 2: config de prueba, oleada 2, derrota, NUEVO RECORD y reintento."""
    datos = {}
    for p in (rec2, rec2 + ".bak", rec2 + ".tmp"):
        if os.path.exists(p):
            os.remove(p)
    proc, log = lanzar(log2, CONFIG_PRUEBA, rec2)
    hwnd = None
    try:
        hwnd, _, t_menu = ev3.esperar_menu(proc)
        if not re.search(r"Tranche (6|7|8|9|10)", t_menu):
            raise RuntimeError(f"El menú no es de un tranche soportado (6/7/8/9/10): {t_menu!r}")
        tecla(hwnd, "3")
        t_3d = ev3.esperar_titulo(hwnd, lambda s: " 3D O1 E" in s, 6.0, "arena 3D con config")
        datos["titulo_3d_inicio"] = t_3d
        ev.pulsar(hwnd, "Space", True)
        fin = time.time() + 18.0
        t_ola2 = None
        while time.time() < fin:
            ev.refrescar_pulsadas(hwnd)
            titulo = ev.titulo(hwnd)
            if " 3D O2 E" in titulo:
                t_ola2 = titulo
                break
            time.sleep(0.04)
        if not t_ola2:
            raise RuntimeError("No se llegó a la oleada 2 en 3D con la config de prueba")
        datos["titulo_oleada2"] = t_ola2
        ev.soltar_todo(hwnd)
        time.sleep(0.7)
        capturar(hwnd, "12_3d_oleada2.png", espera=0.15)

        # Sin disparar: los enemigos de la oleada 2 deben causar la derrota.
        t_derrota = ev3.esperar_titulo(hwnd, lambda s: "DERROTA 3D" in s, 20.0,
                                       "derrota en la arena 3D")
        datos["titulo_derrota_3d"] = t_derrota
        datos["nuevo_record_3d"] = "NUEVO RECORD" in t_derrota
        time.sleep(0.7)
        capturar(hwnd, "13_3d_derrota.png", espera=0.15)
        time.sleep(0.4)
        if os.path.exists(rec2):
            datos["record_tras_derrota"] = json.load(open(rec2, encoding="utf-8"))

        # Reiniciar con R y comprobar que vuelve a la oleada 1 con vida llena.
        tecla(hwnd, "R")
        t_reintento = ev3.esperar_titulo(hwnd, lambda s: " 3D O1 E" in s, 6.0,
                                         "reintentar 3D con R")
        datos["titulo_reintento_3d"] = t_reintento
        time.sleep(0.8)
        capturar(hwnd, "14_3d_reintento.png", espera=0.15)

        # Pausa y menú con M.
        tecla(hwnd, "Esc")
        ev3.esperar_titulo(hwnd, lambda s: "PAUSA 3D" in s, 3.0, "pausa tras reintento")
        tecla(hwnd, "M")
        datos["menu_final"] = ev3.esperar_titulo(hwnd, lambda s: "MENU" in s, 4.0,
                                                 "menú tras reintento")
        datos["cierre_forzado"] = ev3.cerrar_limpio(hwnd, proc)
        hwnd = None
        datos["codigo_salida"] = proc.returncode
    finally:
        if hwnd:
            ev.soltar_todo(hwnd)
            if proc.poll() is None:
                proc.terminate()
                proc.wait(timeout=8)
        log.close()
    return datos


def main():
    os.makedirs(SALIDA, exist_ok=True)
    if not os.path.exists(EXE):
        print("No existe", EXE, "-> ejecuta antes: cargo build")
        return 1
    if not os.path.exists(CONFIG_PRUEBA):
        print("Falta", CONFIG_PRUEBA)
        return 1
    for nombre in os.listdir(SALIDA):
        ruta = os.path.join(SALIDA, nombre)
        if not os.path.isfile(ruta):
            continue
        if (
            nombre.startswith(("consola_", "record_"))
            or re.match(r"^\d\d_", nombre)
            or nombre in ("resumen.json", "arena3d.gif")
        ):
            os.remove(ruta)

    with open(EXE, "rb") as f:
        exe_sha256 = hashlib.sha256(f.read()).hexdigest()
    resumen = {
        "exe": EXE,
        "exe_sha256": exe_sha256,
        "usa_cargo_manifest_dir": USA_MANIFEST,
        "cwd": ROOT if USA_MANIFEST else os.path.dirname(EXE),
        "entrada": "mensajes Win32 dirigidos a la ventana; teclado, ratón y botones UI",
        "captura": "PrintWindow (PW_RENDERFULLCONTENT) sobre el área cliente",
        "config_3d_prueba": CONFIG_PRUEBA,
    }
    t0 = time.time()
    log1 = os.path.join(SALIDA, "consola_1_default.log")
    log2 = os.path.join(SALIDA, "consola_2_config3d.log")
    rec1 = os.path.join(SALIDA, "record_run1.json")
    rec2 = os.path.join(SALIDA, "record_run2.json")

    try:
        resumen["run1_default"] = ejecutar_1_default(rec1, log1)
    except Exception as e:
        resumen["error"] = f"ejecución 1 (default): {e}"
    if "error" not in resumen:
        try:
            resumen["run2_config3d"] = ejecutar_2_config_3d(rec2, log2)
        except Exception as e:
            resumen["error"] = f"ejecución 2 (config 3D): {e}"

    limpios = []
    registros = []
    errores = []
    avisos = []
    for num, ruta in ((1, log1), (2, log2)):
        if not os.path.exists(ruta):
            continue
        limpio, regs, errs, warns = analizar_log(ruta)
        limpios.append(f"===== EJECUCION {num} =====")
        limpios.append(limpio.strip())
        if num == 1:
            resumen["registros_run1"] = regs
        else:
            resumen["registros_run2"] = regs
        registros.extend((num, r) for r in regs)
        errores.extend(f"[ejecucion {num}] {e}" for e in errs)
        avisos.extend(f"[ejecucion {num}] {w}" for w in warns)
    with open(os.path.join(SALIDA, "consola_limpia.log"), "w", encoding="utf-8") as f:
        f.write("\n\n".join(limpios) + "\n")

    regs1 = resumen.get("registros_run1", [])
    regs2 = resumen.get("registros_run2", [])
    resumen["fps_run1"] = {
        estado: stats_fps(regs1, estado)
        for estado in ("menu", "jugando", "pausa", "escena3d", "pausa3d")
    }
    resumen["fps_run2"] = {
        estado: stats_fps(regs2, estado) for estado in ("escena3d", "pausa3d", "menu")
    }
    resumen["maximos_run1"] = {
        "puntos_jugando": maximo(regs1, "jugando", "puntos"),
        "particulas_jugando": maximo(regs1, "jugando", "particulas"),
        "puntos_escena3d": maximo(regs1, "escena3d", "puntos"),
        "particulas_escena3d": maximo(regs1, "escena3d", "particulas"),
        "vida_min_escena3d": min(
            (r["vida"] for r in regs1 if r["estado"] == "escena3d"), default=0
        ),
    }
    resumen["maximos_run2"] = {
        "puntos_escena3d": maximo(regs2, "escena3d", "puntos"),
        "vida_min_escena3d": min(
            (r["vida"] for r in regs2 if r["estado"] == "escena3d"), default=0
        ),
    }
    resumen["errores_log"] = errores
    resumen["avisos_log"] = avisos
    resumen["duracion_total_s"] = round(time.time() - t0, 1)

    if "error" not in resumen:
        r1, r2 = resumen["run1_default"], resumen["run2_config3d"]
        if errores or avisos:
            resumen["error"] = f"La consola contiene {len(errores)} ERROR y {len(avisos)} WARN"
        elif r1.get("cierre_forzado") or r2.get("cierre_forzado"):
            resumen["error"] = "Alguna ventana no se cerró limpiamente con WM_CLOSE"
        elif r1.get("codigo_salida") != 0 or r2.get("codigo_salida") != 0:
            resumen["error"] = "Código de salida inesperado"
        elif resumen["maximos_run1"]["puntos_jugando"] <= 0:
            resumen["error"] = "El disparo 2D no consiguió puntos (¿sistema omitido?)"
        elif resumen["maximos_run1"]["particulas_jugando"] <= 0:
            resumen["error"] = "No hubo partículas en la partida 2D"
        elif resumen["maximos_run1"]["puntos_escena3d"] <= 0:
            resumen["error"] = "El disparo 3D no consiguió puntos"
        elif resumen["maximos_run1"]["particulas_escena3d"] <= 0:
            resumen["error"] = "No hubo partículas en la arena 3D"
        elif not r1.get("pausa_2d_congela"):
            resumen["error"] = "La pausa 2D no congeló el estado"
        elif not r1.get("pausa_3d_congela"):
            resumen["error"] = "La pausa 3D no congeló el estado"
        elif not r1.get("reanudar_3d_con_p"):
            resumen["error"] = "No se reanudó la arena 3D con P"
        elif not r1.get("boton_pausa_3d_ok") or not r1.get("boton_arena3d_ok"):
            resumen["error"] = "Falló un botón UI del flujo 3D"
        # Con la cámara 3D fija el fondo no cambia; el porcentaje incluye solo
        # nave, enemigos, proyectiles, partículas y HUD. Sirve como señal de que
        # la escena se está moviendo, no como medida de movimiento del jugador.
        elif r1.get("diferencia_pixeles_3d_pct", 0.0) < 0.5:
            resumen["error"] = "La vista 3D apenas cambia durante el combate"
        elif not r1.get("gif_arena3d"):
            resumen["error"] = "No se generó el GIF de la arena 3D"
        elif not r2.get("nuevo_record_3d"):
            resumen["error"] = "La derrota 3D no mostró NUEVO RECORD"
        elif "Oleada 2" not in "\n".join(limpios) or "Oleada 1 superada" not in "\n".join(limpios):
            resumen["error"] = "No se registró el paso a la oleada 2 en 3D"
        elif not str(r2.get("titulo_reintento_3d", "")).startswith("Arena Bevy"):
            resumen["error"] = "No se registró el reintento 3D"
    with open(os.path.join(SALIDA, "resumen.json"), "w", encoding="utf-8") as f:
        json.dump(resumen, f, ensure_ascii=False, indent=2)
    claves = (
        "error", "duracion_total_s", "exe_sha256", "run1_default", "run2_config3d",
        "fps_run1", "fps_run2", "maximos_run1", "maximos_run2", "errores_log", "avisos_log",
    )
    print(json.dumps({k: resumen.get(k) for k in claves}, ensure_ascii=False, indent=2))
    return 0 if "error" not in resumen else 1


if __name__ == "__main__":
    sys.exit(main())
