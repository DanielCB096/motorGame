"""Evidencia automática del Tranche 8: mini juego de plataformas (solo Windows).

Una ejecución del binario recorre, con mensajes Win32 dirigidos a la ventana:

  menú (Tranche 8, récord de arena centinela 777)
  -> P -> nivel -> salto/gravedad -> 5 monedas -> meta -> NIVEL COMPLETADO
  -> botón REINTENTAR -> pausa (congela) -> P reanuda
  -> segundo recorrido 5/5 -> fin -> R reintenta
  -> caída fuera del nivel y reaparición en el inicio
  -> intento rápido con D + saltos repetidos -> fin con nuevo mejor tiempo
  -> botón VOLVER AL MENU -> P -> pausa -> M -> menú -> cierre limpio.

Comprueba títulos, logs de monedas/meta/caída, congelación de la pausa,
récord de mejor tiempo en SU archivo y que el récord de arena no cambió.

Uso normal (desde la raíz, después de `cargo build`):
    python tools/evidencia_tranche8.py
Salida: evidencia/tranche8/

Para probar el paquete release sin CARGO_MANIFEST_DIR:
    $env:ARENA_BEVY_EVIDENCIA_EXE = "...\\dist\\arena-bevy-windows\\arena-bevy.exe"
    $env:ARENA_BEVY_EVIDENCIA_SALIDA = "...\\evidencia\\tranche8\\release"
    $env:ARENA_BEVY_EVIDENCIA_SIN_MANIFEST = "1"
    python tools/evidencia_tranche8.py
"""
from __future__ import annotations

import hashlib
import json
import os
import re
import subprocess
import sys
import time

import numpy as np
from PIL import Image, ImageChops

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.join(ROOT, "tools"))
import evidencia_tranche2 as ev  # noqa: E402
import evidencia_tranche3 as ev3  # noqa: E402
import evidencia_tranche6 as ev6  # noqa: E402

DEFAULT_EXE = os.path.join(ROOT, "target", "debug", "arena-bevy.exe")
DEFAULT_SALIDA = os.path.join(ROOT, "evidencia", "tranche8")
EXE = os.path.abspath(os.environ.get("ARENA_BEVY_EVIDENCIA_EXE", DEFAULT_EXE))
SALIDA = os.path.abspath(os.environ.get("ARENA_BEVY_EVIDENCIA_SALIDA", DEFAULT_SALIDA))
USA_MANIFEST = os.environ.get("ARENA_BEVY_EVIDENCIA_SIN_MANIFEST", "0") != "1"
RECORD_ARENA_CENTINELA = 777
RE_MONEDA = re.compile(r"Moneda de plataformas recogida")
RE_FIN = re.compile(
    r"Plataformas completadas: tiempo [\d.]+ s \((\d+) ms\), monedas (\d+)/(\d+), "
    r"nuevo record: (true|false)"
)
RE_CAIDA = re.compile(r"Plataformas: caida; reaparicion en el inicio")


def capturar(hwnd, nombre, espera=0.25):
    time.sleep(espera)
    img = ev.captura_ventana(hwnd)
    img.save(os.path.join(SALIDA, nombre), optimize=True)
    return img


def tecla(hwnd, nombre, espera=0.09):
    ev.pulsar(hwnd, nombre, True)
    time.sleep(espera)
    ev.pulsar(hwnd, nombre, False)


def clic(hwnd, x, y):
    ev.mover_raton(hwnd, x, y)
    time.sleep(0.2)
    ev.boton_izquierdo(hwnd, x, y, True)
    time.sleep(0.1)
    ev.boton_izquierdo(hwnd, x, y, False)


def leer_json(ruta):
    with open(ruta, encoding="utf-8") as f:
        return json.load(f)


def diferencia_region(ruta_a, ruta_b, caja):
    """Porcentaje de píxeles que cambian en una región (ignora el resto de la UI)."""
    a = Image.open(ruta_a).convert("RGB").crop(caja)
    b = Image.open(ruta_b).convert("RGB").crop(caja)
    if a.size != b.size:
        return 100.0
    histograma = ImageChops.difference(a, b).convert("L").histogram()
    return round(100.0 * sum(histograma[16:]) / (a.width * a.height), 4)


def leer_texto(ruta):
    with open(ruta, encoding="utf-8", errors="replace") as f:
        return f.read()


def lanzar(log_path, record_arena, record_plataformas):
    log = open(log_path, "wb")
    entorno = dict(
        os.environ,
        ARENA_BEVY_RECORD_FILE=record_arena,
        ARENA_BEVY_RECORD_PLATAFORMAS_FILE=record_plataformas,
    )
    entorno.pop("ARENA_BEVY_CONFIG_FILE", None)
    if USA_MANIFEST:
        entorno["CARGO_MANIFEST_DIR"] = ROOT
        cwd = ROOT
    else:
        entorno.pop("CARGO_MANIFEST_DIR", None)
        cwd = os.path.dirname(EXE)
    inicio = None
    if os.name == "nt":
        inicio = subprocess.STARTUPINFO()
        inicio.dwFlags |= subprocess.STARTF_USESHOWWINDOW
        inicio.wShowWindow = 4  # SW_SHOWNOACTIVATE
    proc = subprocess.Popen(
        [EXE], cwd=cwd, env=entorno, stdout=log, stderr=subprocess.STDOUT, startupinfo=inicio
    )
    return proc, log


def avanzar(hwnd, segundos, gif=None, estado_gif=None, intervalo_gif=0.18):
    """Mantiene las teclas pulsadas y, si se pide, graba fotogramas del GIF."""
    fin = time.time() + segundos
    while time.time() < fin:
        ev.refrescar_pulsadas(hwnd)
        if (
            gif is not None
            and estado_gif is not None
            and time.time() - estado_gif["ultimo"] >= intervalo_gif
        ):
            gif.append(ev.captura_ventana(hwnd).resize((640, 360)))
            estado_gif["ultimo"] = time.time()
        time.sleep(0.02)


def leer_jugador(hwnd):
    """Localiza el rectángulo cian del jugador en la captura y devuelve x/y lógicos."""
    img = ev.captura_ventana(hwnd)
    pixeles = np.asarray(img.convert("RGB"))
    mascara = (
        (pixeles[:, :, 0] < 110) & (pixeles[:, :, 1] > 200) & (pixeles[:, :, 2] > 225)
    )
    ys, xs = np.nonzero(mascara)
    if len(xs) < 300:
        raise RuntimeError(f"No se localizó al jugador en la captura ({len(xs)} px)")
    ancho, alto = img.size
    cx = (float(xs.min()) + float(xs.max())) / 2.0
    cy = (float(ys.min()) + float(ys.max())) / 2.0
    return cx - ancho / 2.0, alto / 2.0 - cy, img


def quizas_gif(img, gif, estado_gif):
    if (
        gif is not None
        and estado_gif is not None
        and time.time() - estado_gif["ultimo"] >= 0.18
    ):
        gif.append(img.resize((640, 360)))
        estado_gif["ultimo"] = time.time()


def avanzar_hasta_x(hwnd, objetivo, gif=None, estado_gif=None, timeout=3.0):
    """Mantiene las teclas y suelta al alcanzar una x real (no un tiempo fijo)."""
    fin = time.time() + timeout
    ultimo = (0.0, 0.0)
    while time.time() < fin:
        ev.refrescar_pulsadas(hwnd)
        x, y, img = leer_jugador(hwnd)
        ultimo = (x, y)
        quizas_gif(img, gif, estado_gif)
        if x >= objetivo:
            return x, y
        time.sleep(0.01)
    raise RuntimeError(
        f"No se alcanzó x={objetivo:.0f} en {timeout:.1f}s; último ({ultimo[0]:.0f}, {ultimo[1]:.0f})"
    )


def esperar_aterrizaje(hwnd, y_objetivo, gif=None, estado_gif=None, timeout=3.0):
    """Espera dos capturas seguidas en reposo sobre la altura de una plataforma."""
    fin = time.time() + timeout
    estable = 0
    ultimo = (0.0, 0.0)
    while time.time() < fin:
        ev.refrescar_pulsadas(hwnd)
        x, y, img = leer_jugador(hwnd)
        ultimo = (x, y)
        quizas_gif(img, gif, estado_gif)
        if abs(y - y_objetivo) <= 1.6:
            estable += 1
            if estable >= 2:
                return x, y
        else:
            estable = 0
        time.sleep(0.015)
    raise RuntimeError(
        f"No se aterrizó en y={y_objetivo:.0f} en {timeout:.1f}s; "
        f"último ({ultimo[0]:.0f}, {ultimo[1]:.0f})"
    )


def ruta_5_monedas(hwnd, log_path, gif=None, estado_gif=None, foto_jugando=None):
    """Recorrido con realimentación visual: salto vertical, bloques 1..5 y meta."""
    base_monedas = len(RE_MONEDA.findall(leer_texto(log_path)))

    def tap(k):
        ev.pulsar(hwnd, k, True)
        avanzar(hwnd, 0.06, gif, estado_gif)
        ev.pulsar(hwnd, k, False)

    def abajo(k):
        ev.pulsar(hwnd, k, True)
        ev.refrescar_pulsadas(hwnd)

    def arriba(k):
        ev.pulsar(hwnd, k, False)
        avanzar(hwnd, 0.05, gif, estado_gif)

    def monedas():
        return len(RE_MONEDA.findall(leer_texto(log_path))) - base_monedas

    def esperar_monedas(n, timeout=2.0):
        fin = time.time() + timeout
        while time.time() < fin:
            if monedas() >= n:
                return
            time.sleep(0.03)
        raise RuntimeError(f"Esperaba {n} monedas nuevas y hay {monedas()}")

    # Alturas de reposo (centro del jugador): suelo -298, bloques 1/4 -212/-137,
    # bloque 2 -137, bloque 3 -72, bloque 5 -67.
    esperar_aterrizaje(hwnd, -298.0, gif, estado_gif)
    # 1) Salto vertical: moneda 0 y aterrizaje sobre el primer bloque.
    tap("Space")
    esperar_aterrizaje(hwnd, -212.0, gif, estado_gif)
    esperar_monedas(1)
    # 2) Andar por el bloque 1 hasta la moneda 1.
    abajo("D")
    avanzar_hasta_x(hwnd, -355.0, gif, estado_gif)
    arriba("D")
    esperar_aterrizaje(hwnd, -212.0, gif, estado_gif)
    esperar_monedas(2)
    # 3) Salto al bloque 2 y andar hasta la moneda 2.
    abajo("D")
    tap("Space")
    avanzar_hasta_x(hwnd, -150.0, gif, estado_gif)
    arriba("D")
    esperar_aterrizaje(hwnd, -137.0, gif, estado_gif)
    esperar_monedas(3)
    # 4) Salto al bloque 3 y andar hasta la moneda 3.
    abajo("D")
    tap("Space")
    avanzar_hasta_x(hwnd, 55.0, gif, estado_gif)
    arriba("D")
    esperar_aterrizaje(hwnd, -72.0, gif, estado_gif)
    esperar_monedas(4)
    if foto_jugando is not None:
        foto_jugando()
    # 5) Caer andando al bloque 4.
    abajo("D")
    avanzar_hasta_x(hwnd, 210.0, gif, estado_gif)
    arriba("D")
    esperar_aterrizaje(hwnd, -137.0, gif, estado_gif)
    # 6) Salto al bloque 5 y caer sobre la moneda 4.
    abajo("D")
    tap("Space")
    avanzar_hasta_x(hwnd, 325.0, gif, estado_gif)
    arriba("D")
    esperar_aterrizaje(hwnd, -67.0, gif, estado_gif)
    esperar_monedas(5)
    # 7) Salto final: se mantiene D hasta que la meta cambia el estado a fin.
    abajo("D")
    tap("Space")
    fin = time.time() + 4.0
    while time.time() < fin:
        ev.refrescar_pulsadas(hwnd)
        if (
            gif is not None
            and estado_gif is not None
            and time.time() - estado_gif["ultimo"] >= 0.18
        ):
            img = ev.captura_ventana(hwnd)
            gif.append(img.resize((640, 360)))
            estado_gif["ultimo"] = time.time()
        titulo = ev.titulo(hwnd)
        if "NIVEL COMPLETADO" in titulo:
            ev.soltar_todo(hwnd)
            return titulo
        time.sleep(0.02)
    ev.soltar_todo(hwnd)
    raise RuntimeError("No se llegó a la pantalla de fin tras el salto a la meta")


def ejecutar(rec_arena, rec_plat, log_path):
    datos = {}
    proc, log = lanzar(log_path, rec_arena, rec_plat)
    hwnd = None
    try:
        hwnd, record_inicial, t_menu = ev3.esperar_menu(proc)
        if not re.search(r"Tranche (8|9|10)", t_menu):
            raise RuntimeError(f"El menú no es de un tranche soportado (8/9/10): {t_menu!r}")
        if record_inicial != RECORD_ARENA_CENTINELA:
            raise RuntimeError(f"El récord centinela de arena no se cargó: {record_inicial}")
        datos["menu_inicial"] = {"record_arena": record_inicial, "titulo": t_menu}
        time.sleep(0.6)
        img_menu = capturar(hwnd, "01_menu.png", espera=0.1)

        # --- Primer recorrido: las 5 monedas y la meta ---
        tecla(hwnd, "P")
        t_nivel = ev3.esperar_titulo(
            hwnd, lambda s: "PLATAFORMAS" in s and "PAUSA" not in s, 5.0, "nivel de plataformas"
        )
        datos["titulo_nivel_inicio"] = t_nivel
        time.sleep(0.4)
        img_nivel = capturar(hwnd, "02_nivel_inicio.png", espera=0.05)
        gif = [img_nivel.resize((640, 360))]
        estado_gif = {"ultimo": time.time()}
        t_fin_1 = ruta_5_monedas(
            hwnd,
            log_path,
            gif,
            estado_gif,
            lambda: capturar(hwnd, "03_nivel_jugando.png", espera=0.05),
        )
        datos["fin_1"] = t_fin_1
        datos["fin_1_5_de_5"] = "5/5 monedas" in t_fin_1
        time.sleep(0.5)
        capturar(hwnd, "04_fin_5_de_5.png", espera=0.05)
        if gif:
            gif[0].save(
                os.path.join(SALIDA, "plataformas.gif"),
                save_all=True,
                append_images=gif[1:],
                duration=180,
                loop=0,
                optimize=True,
            )
        datos["gif_plataformas"] = os.path.exists(os.path.join(SALIDA, "plataformas.gif"))
        datos["gif_fotogramas"] = len(gif)
        datos["record_plataformas_tras_1"] = leer_json(rec_plat)
        datos["record_arena_intacto_tras_1"] = (
            leer_json(rec_arena).get("record") == RECORD_ARENA_CENTINELA
        )

        # --- Botón REINTENTAR del fin: reinicia tiempo, monedas y posición ---
        ancho, alto = ev.tamano_cliente(hwnd)
        x_boton = ancho // 2
        y_reintentar = round(alto * 0.5556)
        y_volver_fin = round(alto * 0.6556)
        ev.mover_raton(hwnd, x_boton, y_reintentar)
        time.sleep(0.2)
        ev.boton_izquierdo(hwnd, x_boton, y_reintentar, True)
        time.sleep(0.1)
        ev.boton_izquierdo(hwnd, x_boton, y_reintentar, False)
        t_reintento = ev3.esperar_titulo(
            hwnd, lambda s: "PLATAFORMAS" in s and "PAUSA" not in s, 5.0,
            "reintento con el botón del fin",
        )
        datos["reintento_boton_fin_ok"] = True
        datos["titulo_tras_reintento"] = t_reintento
        time.sleep(0.4)
        # El cursor quedó sobre REINTENTAR, que ahora cae sobre REANUDAR en la
        # pausa. Se retira para no confundir el realce hover con movimiento.
        ev.mover_raton(hwnd, 20, alto - 20)
        time.sleep(0.15)

        # --- Pausa: Esc, congelación de la imagen y P para reanudar ---
        tecla(hwnd, "Esc")
        t_pausa = ev3.esperar_titulo(
            hwnd, lambda s: "PAUSA PLATAFORMAS" in s, 3.0, "pausa de plataformas"
        )
        datos["titulo_pausa"] = t_pausa
        time.sleep(0.2)
        capturar(hwnd, "05_pausa_plataformas.png", espera=0.1)
        time.sleep(1.2)
        capturar(hwnd, "06_pausa_1s_despues.png", espera=0.05)
        # Se compara la franja superior del HUD (tiempo, monedas y mejor marca).
        # Si la partida no estuviera pausada, el tiempo cambiaría ahí; los
        # botones quedan fuera para no medir transiciones de hover.
        caja_hud = (0, 0, ancho, round(alto * 0.14))
        diferencia = diferencia_region(
            os.path.join(SALIDA, "05_pausa_plataformas.png"),
            os.path.join(SALIDA, "06_pausa_1s_despues.png"),
            caja_hud,
        )
        datos["caja_hud_pausa"] = list(caja_hud)
        datos["diferencia_hud_pausa_pct"] = diferencia
        datos["pausa_plataformas_congela"] = diferencia < 0.02
        tecla(hwnd, "P")
        ev3.esperar_titulo(
            hwnd, lambda s: "PLATAFORMAS" in s and "PAUSA" not in s, 3.0,
            "reanudar plataformas con P",
        )
        datos["reanudar_plataformas_con_p"] = True

        # --- Segundo recorrido completo tras reanudar ---
        t_fin_2 = ruta_5_monedas(hwnd, log_path)
        datos["fin_2"] = t_fin_2
        datos["fin_2_5_de_5"] = "5/5 monedas" in t_fin_2
        time.sleep(0.5)
        capturar(hwnd, "07_fin_segundo_intento.png", espera=0.05)
        datos["record_plataformas_tras_2"] = leer_json(rec_plat)

        # --- R reintenta; caída fuera del nivel y reaparición ---
        tecla(hwnd, "R")
        ev3.esperar_titulo(
            hwnd, lambda s: "PLATAFORMAS" in s and "PAUSA" not in s, 5.0,
            "reintentar plataformas con R",
        )
        datos["reintento_r_ok"] = True
        time.sleep(0.3)
        ev.pulsar(hwnd, "A", True)
        avanzar(hwnd, 0.85)
        ev.pulsar(hwnd, "A", False)
        avanzar(hwnd, 0.6)
        datos["caida_reaparece_e2e"] = bool(RE_CAIDA.search(leer_texto(log_path)))

        # --- Intento rápido: D mantenida y saltos repetidos ---
        ev.pulsar(hwnd, "D", True)
        inicio = time.time()
        ultimo_salto = 0.0
        t_fin_3 = None
        while time.time() - inicio < 12.0:
            ev.refrescar_pulsadas(hwnd)
            if time.time() - ultimo_salto >= 0.20:
                ev.pulsar(hwnd, "Space", True)
                time.sleep(0.06)
                ev.pulsar(hwnd, "Space", False)
                ultimo_salto = time.time()
            titulo = ev.titulo(hwnd)
            if "NIVEL COMPLETADO" in titulo:
                t_fin_3 = titulo
                break
            time.sleep(0.02)
        ev.soltar_todo(hwnd)
        if not t_fin_3:
            raise RuntimeError("El intento rápido no llegó a la meta en 12 s")
        datos["fin_3_rapido"] = t_fin_3
        time.sleep(0.5)
        capturar(hwnd, "08_fin_record_rapido.png", espera=0.05)
        datos["record_plataformas_final"] = leer_json(rec_plat)

        # --- Botón VOLVER AL MENU del fin ---
        ev.mover_raton(hwnd, x_boton, y_volver_fin)
        time.sleep(0.2)
        ev.boton_izquierdo(hwnd, x_boton, y_volver_fin, True)
        time.sleep(0.1)
        ev.boton_izquierdo(hwnd, x_boton, y_volver_fin, False)
        t_menu_fin = ev3.esperar_titulo(hwnd, lambda s: "MENU" in s, 5.0,
                                        "volver al menú desde el fin")
        datos["menu_tras_fin"] = t_menu_fin
        datos["menu_conserva_record_arena"] = f"RECORD {RECORD_ARENA_CENTINELA}" in t_menu_fin
        time.sleep(0.5)
        capturar(hwnd, "09_menu_tras_fin.png", espera=0.05)
        datos["record_arena_final"] = leer_json(rec_arena).get("record")

        # --- Botones de la pausa: REANUDAR y VOLVER AL MENU ---
        tecla(hwnd, "P")
        ev3.esperar_titulo(
            hwnd, lambda s: "PLATAFORMAS" in s and "PAUSA" not in s, 5.0,
            "segunda entrada a plataformas",
        )
        time.sleep(0.25)
        tecla(hwnd, "Esc")
        ev3.esperar_titulo(
            hwnd, lambda s: "PAUSA PLATAFORMAS" in s, 3.0, "pausa para botones"
        )
        clic(hwnd, x_boton, round(alto * 0.5285))
        ev3.esperar_titulo(
            hwnd, lambda s: "PLATAFORMAS" in s and "PAUSA" not in s, 3.0,
            "reanudar plataformas con el botón",
        )
        datos["boton_reanudar_plataformas_ok"] = True
        time.sleep(0.3)
        tecla(hwnd, "Esc")
        ev3.esperar_titulo(
            hwnd, lambda s: "PAUSA PLATAFORMAS" in s, 3.0,
            "pausa para el botón de menú",
        )
        clic(hwnd, x_boton, round(alto * 0.634))
        t_menu_boton_pausa = ev3.esperar_titulo(
            hwnd, lambda s: "MENU" in s, 5.0,
            "menú con el botón de la pausa",
        )
        datos["boton_volver_menu_pausa_plataformas_ok"] = True
        datos["menu_tras_boton_pausa"] = t_menu_boton_pausa
        time.sleep(0.3)

        # --- Entrar otra vez, pausar y volver al menú con M ---
        tecla(hwnd, "P")
        ev3.esperar_titulo(
            hwnd, lambda s: "PLATAFORMAS" in s and "PAUSA" not in s, 5.0,
            "tercera entrada a plataformas",
        )
        time.sleep(0.25)
        tecla(hwnd, "Esc")
        ev3.esperar_titulo(
            hwnd, lambda s: "PAUSA PLATAFORMAS" in s, 3.0,
            "pausa para volver con M",
        )
        tecla(hwnd, "M")
        t_menu_pausa = ev3.esperar_titulo(hwnd, lambda s: "MENU" in s, 5.0,
                                          "menú con M desde la pausa")
        datos["menu_tras_pausa_con_m"] = t_menu_pausa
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
    for nombre in os.listdir(SALIDA):
        ruta = os.path.join(SALIDA, nombre)
        if not os.path.isfile(ruta):
            continue
        if (
            nombre.startswith(("consola_", "record_"))
            or re.match(r"^\d\d_", nombre)
            or nombre in ("resumen.json", "plataformas.gif")
        ):
            os.remove(ruta)

    with open(EXE, "rb") as f:
        exe_sha256 = hashlib.sha256(f.read()).hexdigest()
    rec_arena = os.path.join(SALIDA, "record_arena.json")
    rec_plat = os.path.join(SALIDA, "record_plataformas.json")
    for ruta in (rec_arena, rec_plat):
        for sufijo in ("", ".bak", ".tmp"):
            if os.path.exists(ruta + sufijo):
                os.remove(ruta + sufijo)
    with open(rec_arena, "w", encoding="utf-8") as f:
        json.dump({"version": 1, "record": RECORD_ARENA_CENTINELA}, f)
        f.write("\n")
    log_path = os.path.join(SALIDA, "consola_plataformas.log")
    resumen = {
        "exe": EXE,
        "exe_sha256": exe_sha256,
        "usa_cargo_manifest_dir": USA_MANIFEST,
        "cwd": ROOT if USA_MANIFEST else os.path.dirname(EXE),
        "entrada": "mensajes Win32 dirigidos a la ventana; teclado, ratón y botones UI",
        "captura": "PrintWindow (PW_RENDERFULLCONTENT) sobre el área cliente",
        "record_arena_centinela": RECORD_ARENA_CENTINELA,
    }
    t0 = time.time()
    try:
        resumen.update(ejecutar(rec_arena, rec_plat, log_path))
    except Exception as e:  # noqa: BLE001
        resumen["error"] = f"ejecución de plataformas: {e}"

    if os.path.exists(log_path):
        limpio, registros, errores, avisos = ev6.analizar_log(log_path)
        with open(os.path.join(SALIDA, "consola_limpia.log"), "w", encoding="utf-8") as f:
            f.write(limpio)
        resumen["registros"] = registros
        resumen["fps"] = {
            estado: ev6.stats_fps(registros, estado)
            for estado in ("menu", "plataformas", "pausa_plataformas", "fin_plataformas")
        }
        resumen["errores_log"] = errores
        resumen["avisos_log"] = avisos
        resumen["monedas_recogidas_log"] = len(RE_MONEDA.findall(limpio))
        resumen["caidas_reapariciones_log"] = len(RE_CAIDA.findall(limpio))
        resumen["finalizaciones"] = [
            {
                "ms": int(m.group(1)),
                "monedas": int(m.group(2)),
                "total_monedas": int(m.group(3)),
                "nuevo_record": m.group(4) == "true",
            }
            for m in RE_FIN.finditer(limpio)
        ]
    else:
        resumen["error"] = resumen.get("error", "No se generó el log de la ejecución")
    resumen["duracion_total_s"] = round(time.time() - t0, 1)

    try:
        record_plat = leer_json(rec_plat) if os.path.exists(rec_plat) else None
        record_arena = leer_json(rec_arena) if os.path.exists(rec_arena) else None
        resumen["record_plataformas_archivo"] = record_plat
        resumen["record_arena_archivo"] = record_arena
        finalizaciones = resumen.get("finalizaciones", [])
        if "error" not in resumen:
            if resumen.get("errores_log") or resumen.get("avisos_log"):
                resumen["error"] = (
                    f"La consola contiene {len(resumen.get('errores_log', []))} ERROR y "
                    f"{len(resumen.get('avisos_log', []))} WARN"
                )
            elif resumen.get("cierre_forzado"):
                resumen["error"] = "La ventana no se cerró limpiamente con WM_CLOSE"
            elif resumen.get("codigo_salida") != 0:
                resumen["error"] = "Código de salida inesperado"
            elif not resumen.get("fin_1_5_de_5"):
                resumen["error"] = "El primer recorrido no terminó con 5/5 monedas"
            elif not resumen.get("fin_2_5_de_5"):
                resumen["error"] = "El segundo recorrido no terminó con 5/5 monedas"
            elif not resumen.get("boton_reanudar_plataformas_ok"):
                resumen["error"] = "El botón REANUDAR de la pausa no reanudó plataformas"
            elif not resumen.get("boton_volver_menu_pausa_plataformas_ok"):
                resumen["error"] = "El botón VOLVER AL MENU de la pausa no volvió al menú"
            elif len(finalizaciones) != 3:
                resumen["error"] = f"Se esperaban 3 finalizaciones y hubo {len(finalizaciones)}"
            elif not resumen.get("pausa_plataformas_congela"):
                resumen["error"] = "La pausa de plataformas no congeló la imagen"
            elif not resumen.get("caida_reaparece_e2e"):
                resumen["error"] = "No se registró la caída con reaparición en la E2E"
            elif not resumen.get("gif_plataformas"):
                resumen["error"] = "No se generó el GIF de plataformas"
            elif record_arena is None or record_arena.get("record") != RECORD_ARENA_CENTINELA:
                resumen["error"] = "El récord de la arena cambió durante la prueba"
            elif record_plat is None or not finalizaciones:
                resumen["error"] = "No se guardó el récord de plataformas"
            elif record_plat.get("record") != min(f["ms"] for f in finalizaciones):
                resumen["error"] = "El récord guardado no es el menor tiempo de la ejecución"
    except Exception as e:  # noqa: BLE001
        resumen["error"] = f"validación de récords: {e}"

    with open(os.path.join(SALIDA, "resumen.json"), "w", encoding="utf-8") as f:
        json.dump(resumen, f, ensure_ascii=False, indent=2)
    claves = (
        "error", "duracion_total_s", "exe_sha256", "menu_inicial", "titulo_nivel_inicio",
        "fin_1", "fin_2", "fin_3_rapido", "pausa_plataformas_congela",
        "diferencia_hud_pausa_pct", "caida_reaparece_e2e",
        "gif_fotogramas", "finalizaciones", "monedas_recogidas_log", "caidas_reapariciones_log",
        "record_plataformas_archivo", "record_arena_archivo", "fps", "errores_log", "avisos_log",
    )
    print(json.dumps({k: resumen.get(k) for k in claves}, ensure_ascii=False, indent=2))
    return 0 if "error" not in resumen else 1


if __name__ == "__main__":
    sys.exit(main())
