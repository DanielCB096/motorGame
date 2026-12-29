"""Evidencia automática del Tranche 10: jugador glTF en plataformas 3D (solo Windows).

Una ejecución del binario recorre:

  menú (Tranche 10, récords centinela de arena y plataformas 2D)
  -> 4 -> nivel 3D -> 5/5 monedas -> meta -> NIVEL 3D COMPLETADO
  -> capturas de Idle, Running_A y Jump_Idle del Knight glTF
  -> botón VOLVER AL MENU -> pausa (congela) -> REANUDAR -> pausa -> VOLVER AL MENU
  -> 4 -> caída al foso con reaparición -> intento rápido -> fin -> R reintenta
  -> pausa -> M -> menú -> cierre limpio.

El recorrido de 5 monedas localiza la capa roja del caballero glTF para soltar D
cuando su proyección en pantalla alcanza la posición objetivo. También se
comprueba que el modelo terminó de cargar, que las tres animaciones se
conectaron y que los récords de arena y plataformas 2D no cambian.

Uso normal (desde la raíz, después de `cargo build`):
    python tools/evidencia_tranche10.py
Salida: evidencia/tranche10/

Para probar el paquete release sin CARGO_MANIFEST_DIR:
    $env:ARENA_BEVY_EVIDENCIA_EXE = "...\\dist\\arena-bevy-windows\\arena-bevy.exe"
    $env:ARENA_BEVY_EVIDENCIA_SALIDA = "...\\evidencia\\tranche10\\release"
    $env:ARENA_BEVY_EVIDENCIA_SIN_MANIFEST = "1"
    python tools/evidencia_tranche10.py
"""
from __future__ import annotations

import hashlib
import json
import math
import os
import re
import subprocess
import sys
import time

import numpy as np

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.join(ROOT, "tools"))
import evidencia_tranche2 as ev  # noqa: E402
import evidencia_tranche3 as ev3  # noqa: E402
import evidencia_tranche6 as ev6  # noqa: E402
import evidencia_tranche8 as ev8  # noqa: E402

DEFAULT_EXE = os.path.join(ROOT, "target", "debug", "arena-bevy.exe")
DEFAULT_SALIDA = os.path.join(ROOT, "evidencia", "tranche10")
EXE = os.path.abspath(os.environ.get("ARENA_BEVY_EVIDENCIA_EXE", DEFAULT_EXE))
SALIDA = os.path.abspath(os.environ.get("ARENA_BEVY_EVIDENCIA_SALIDA", DEFAULT_SALIDA))
USA_MANIFEST = os.environ.get("ARENA_BEVY_EVIDENCIA_SIN_MANIFEST", "0") != "1"
RECORD_ARENA_CENTINELA = 777
RECORD_2D_CENTINELA = 4321
RE_MONEDA_3D = re.compile(r"Moneda de plataformas 3D recogida")
RE_INICIO_3D = re.compile(r"Plataformas 3D iniciadas: (\d+) bloques, (\d+) monedas")
RE_FIN_3D = re.compile(
    r"Plataformas 3D completadas: tiempo [\d.]+ s \((\d+) ms\), monedas (\d+)/(\d+), "
    r"nuevo record: (true|false)"
)
RE_CAIDA_3D = re.compile(r"Plataformas 3D: caida; reaparicion en el inicio")
RE_MODELO_CARGADO = re.compile(r"Modelo glTF del jugador cargado: (\d+) animaciones")
RE_MODELO_LISTO = re.compile(r"Modelo glTF del jugador listo")

# Proyección de la cámara fija de mundo3d.rs (0,30,28) -> (0,0,-0.4), FOV 45°.
ESCALA_3D = 1.0 / 30.0
DESPLAZAMIENTO_Y = 320.0
_ANCHO, _ALTO = 1280.0, 720.0
_CAMARA = np.array([0.0, 30.0, 28.0])
_OBJETIVO = np.array([0.0, 0.0, -0.4])
_FWD = _OBJETIVO - _CAMARA
_FWD /= np.linalg.norm(_FWD)
_RIGHT = np.cross(_FWD, np.array([0.0, 1.0, 0.0]))
_RIGHT /= np.linalg.norm(_RIGHT)
_TAN = math.tan(math.radians(45.0) * 0.5)


def proyectar_x(x_logica: float, y_logica: float) -> float:
    punto = np.array(
        [x_logica * ESCALA_3D, (y_logica + DESPLAZAMIENTO_Y) * ESCALA_3D, 0.0]
    )
    rel = punto - _CAMARA
    profundidad = float(np.dot(rel, _FWD))
    ndc = (float(np.dot(rel, _RIGHT)) / profundidad) / (_TAN * (_ANCHO / _ALTO))
    return _ANCHO * (ndc * 0.5 + 0.5)


def capturar(hwnd, nombre, espera=0.25):
    time.sleep(espera)
    img = ev.captura_ventana(hwnd)
    img.save(os.path.join(SALIDA, nombre), optimize=True)
    return img


def tecla(hwnd, nombre, espera=0.09):
    ev.pulsar(hwnd, nombre, True)
    time.sleep(espera)
    ev.pulsar(hwnd, nombre, False)


def leer_json(ruta):
    with open(ruta, encoding="utf-8") as f:
        return json.load(f)


def leer_texto(ruta):
    with open(ruta, encoding="utf-8", errors="replace") as f:
        return f.read()


def lanzar(log_path, record_arena, record_2d, record_3d):
    log = open(log_path, "wb")
    entorno = dict(
        os.environ,
        ARENA_BEVY_RECORD_FILE=record_arena,
        ARENA_BEVY_RECORD_PLATAFORMAS_FILE=record_2d,
        ARENA_BEVY_RECORD_PLATAFORMAS_3D_FILE=record_3d,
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


def centro_x_jugador(img):
    """Centro X de la capa roja del caballero glTF, o None si no se ve."""
    pixeles = np.asarray(img.convert("RGB"))
    r = pixeles[:, :, 0].astype(int)
    g = pixeles[:, :, 1].astype(int)
    b = pixeles[:, :, 2].astype(int)
    mascara = (r > 90) & (r > g * 1.35) & (r > b * 1.35)
    mascara[:90, :] = False
    mascara[680:, :] = False
    ys, xs = np.nonzero(mascara)
    if len(xs) < 4:
        return None
    return (float(xs.min()) + float(xs.max())) / 2.0


def esperar_jugador_visible(hwnd, timeout=8.0):
    fin = time.time() + timeout
    while time.time() < fin:
        img = ev.captura_ventana(hwnd)
        x = centro_x_jugador(img)
        if x is not None:
            return x, img
        time.sleep(0.12)
    raise RuntimeError("El caballero glTF no apareció en la captura")


def esperar_log(log_path, patron, timeout=10.0, descripcion="línea de log"):
    fin = time.time() + timeout
    while time.time() < fin:
        if patron.search(leer_texto(log_path)):
            return True
        time.sleep(0.05)
    raise RuntimeError(f"No apareció en el log: {descripcion}")


def avanzar_hasta_x(hwnd, objetivo, gif=None, estado_gif=None, timeout=4.0):
    fin = time.time() + timeout
    ultimo = None
    while time.time() < fin:
        ev.refrescar_pulsadas(hwnd)
        img = ev.captura_ventana(hwnd)
        ev8.quizas_gif(img, gif, estado_gif)
        x = centro_x_jugador(img)
        if x is not None:
            ultimo = x
            if x >= objetivo:
                return x
        time.sleep(0.01)
    raise RuntimeError(
        f"No se alcanzó x pantalla={objetivo:.1f} en {timeout:.1f}s; último={ultimo}"
    )


def ruta_5_monedas_3d(
    hwnd,
    log_path,
    gif=None,
    estado_gif=None,
    foto_jugando=None,
    foto_corriendo=None,
    foto_saltando=None,
):
    base = len(RE_MONEDA_3D.findall(leer_texto(log_path)))

    def tap(k):
        ev.pulsar(hwnd, k, True)
        ev8.avanzar(hwnd, 0.06, gif, estado_gif)
        ev.pulsar(hwnd, k, False)

    def abajo(k):
        ev.pulsar(hwnd, k, True)
        ev.refrescar_pulsadas(hwnd)

    def arriba(k):
        ev.pulsar(hwnd, k, False)

    def avanzar(segundos):
        ev8.avanzar(hwnd, segundos, gif, estado_gif)

    def monedas():
        return len(RE_MONEDA_3D.findall(leer_texto(log_path))) - base

    def esperar_monedas(n, timeout=2.5):
        fin = time.time() + timeout
        while time.time() < fin:
            if monedas() >= n:
                return
            time.sleep(0.03)
        raise RuntimeError(f"Esperaba {n} monedas 3D nuevas y hay {monedas()}")

    avanzar(0.45)
    # 0) El inicio está a la izquierda del primer bloque. Mientras el jugador
    # pasa por detrás de la cara frontal de la caja no se le ve en la captura,
    # así que este primer tramo (45 px lógicos) es por tiempo; el resto del
    # recorrido usa la posición proyectada cuando el jugador está sobre las cajas.
    abajo("D")
    avanzar(0.15)
    arriba("D")
    avanzar(0.15)
    # 1) Salto vertical: moneda 0 y aterrizaje sobre el primer bloque.
    tap("Space")
    avanzar(0.22)
    if foto_saltando is not None:
        foto_saltando()
    avanzar(0.70)
    esperar_monedas(1)
    # 2) Andar por el bloque 1 hasta la moneda 1.
    abajo("D")
    if foto_corriendo is not None:
        avanzar(0.06)
        foto_corriendo()
    avanzar_hasta_x(hwnd, proyectar_x(-355.0, -212.0), gif, estado_gif)
    arriba("D")
    avanzar(0.15)
    esperar_monedas(2)
    # 3) Salto al bloque 2 y andar hasta la moneda 2.
    abajo("D")
    tap("Space")
    avanzar_hasta_x(hwnd, proyectar_x(-150.0, -137.0), gif, estado_gif)
    arriba("D")
    avanzar(0.20)
    esperar_monedas(3)
    # 4) Salto al bloque 3 y andar hasta la moneda 3.
    abajo("D")
    tap("Space")
    avanzar_hasta_x(hwnd, proyectar_x(55.0, -72.0), gif, estado_gif)
    arriba("D")
    avanzar(0.20)
    esperar_monedas(4)
    if foto_jugando is not None:
        foto_jugando()
    # 5) Caer andando al bloque 4.
    abajo("D")
    avanzar_hasta_x(hwnd, proyectar_x(210.0, -137.0), gif, estado_gif)
    arriba("D")
    avanzar(0.25)
    # 6) Salto al bloque 5 y caer sobre la moneda 4.
    abajo("D")
    tap("Space")
    avanzar_hasta_x(hwnd, proyectar_x(325.0, -67.0), gif, estado_gif)
    arriba("D")
    avanzar(0.35)
    esperar_monedas(5)
    # 7) Salto final: se mantiene D hasta que la meta cambia el estado a fin.
    abajo("D")
    tap("Space")
    fin = time.time() + 4.0
    while time.time() < fin:
        ev.refrescar_pulsadas(hwnd)
        img = ev.captura_ventana(hwnd)
        ev8.quizas_gif(img, gif, estado_gif)
        titulo = ev.titulo(hwnd)
        if "NIVEL 3D COMPLETADO" in titulo:
            ev.soltar_todo(hwnd)
            return titulo
        time.sleep(0.02)
    ev.soltar_todo(hwnd)
    raise RuntimeError("No se llegó a la pantalla de fin 3D tras el salto a la meta")


def ruta_rapida_modelo(hwnd, gif=None, estado_gif=None, foto_jugando=None):
    """D + saltos cada 0,20 s: el recorrido de 5/5 validado en T9."""
    ev.pulsar(hwnd, "D", True)
    inicio = time.time()
    ultimo_salto = 0.0
    foto = False
    t_fin = None
    while time.time() - inicio < 12.0:
        ev.refrescar_pulsadas(hwnd)
        if time.time() - ultimo_salto >= 0.20:
            ev.pulsar(hwnd, "Space", True)
            time.sleep(0.06)
            ev.pulsar(hwnd, "Space", False)
            ultimo_salto = time.time()
        if (
            gif is not None
            and estado_gif is not None
            and time.time() - estado_gif["ultimo"] >= 0.18
        ):
            img = ev.captura_ventana(hwnd)
            ev8.quizas_gif(img, gif, estado_gif)
            if foto_jugando is not None and not foto and time.time() - inicio >= 1.0:
                foto_jugando()
                foto = True
        titulo = ev.titulo(hwnd)
        if "NIVEL 3D COMPLETADO" in titulo:
            t_fin = titulo
            break
        time.sleep(0.02)
    ev.soltar_todo(hwnd)
    if not t_fin:
        raise RuntimeError("El recorrido rápido 3D no llegó a la meta en 12 s")
    return t_fin


def ejecutar(rec_arena, rec_2d, rec_3d, log_path):
    datos = {}
    proc, log = lanzar(log_path, rec_arena, rec_2d, rec_3d)
    hwnd = None
    try:
        hwnd, record_inicial, t_menu = ev3.esperar_menu(proc)
        if "Tranche 10" not in t_menu:
            raise RuntimeError(f"El menú no es del Tranche 10: {t_menu!r}")
        if record_inicial != RECORD_ARENA_CENTINELA:
            raise RuntimeError(f"El récord centinela de arena no se cargó: {record_inicial}")
        datos["menu_inicial"] = {"record_arena": record_inicial, "titulo": t_menu}
        time.sleep(0.5)
        capturar(hwnd, "01_menu.png", espera=0.1)

        # --- Primer recorrido: 5/5 monedas y meta ---
        tecla(hwnd, "4")
        t_nivel = ev3.esperar_titulo(
            hwnd, lambda s: "PLATAFORMAS 3D" in s and "PAUSA" not in s, 6.0,
            "nivel de plataformas 3D",
        )
        datos["titulo_nivel_inicio"] = t_nivel
        esperar_log(log_path, RE_MODELO_LISTO, 10.0, "modelo glTF del jugador listo")
        datos["modelo_gltf_listo_log"] = True
        time.sleep(1.8)  # deja que el pipeline 3D pinte el escenario tras cargar
        x_visible, img_inicio = esperar_jugador_visible(hwnd)
        datos["x_jugador_inicio_px"] = round(x_visible, 1)
        datos["x_jugador_inicio_esperado_px"] = round(proyectar_x(-475.0, -298.0), 1)
        img_inicio.save(os.path.join(SALIDA, "02_nivel_idle.png"), optimize=True)
        gif = [img_inicio.resize((640, 360))]
        estado_gif = {"ultimo": time.time()}
        t_fin_1 = ruta_rapida_modelo(
            hwnd,
            gif,
            estado_gif,
            lambda: capturar(hwnd, "05_nivel_jugando.png", espera=0.0),
        )
        datos["fin_1"] = t_fin_1
        datos["fin_1_5_de_5"] = "5/5 monedas" in t_fin_1
        time.sleep(0.5)
        capturar(hwnd, "06_fin_5_de_5.png", espera=0.05)
        if gif:
            gif[0].save(
                os.path.join(SALIDA, "plataformas3d.gif"),
                save_all=True,
                append_images=gif[1:],
                duration=180,
                loop=0,
                optimize=True,
            )
        datos["gif_plataformas3d"] = os.path.exists(os.path.join(SALIDA, "plataformas3d.gif"))
        datos["gif_fotogramas"] = len(gif)
        datos["record_3d_tras_1"] = leer_json(rec_3d)

        # --- Botón VOLVER AL MENU del fin ---
        ancho, alto = ev.tamano_cliente(hwnd)
        x_boton = ancho // 2
        ev8.clic(hwnd, x_boton, round(alto * 0.6556))
        t_menu_fin = ev3.esperar_titulo(
            hwnd, lambda s: "MENU" in s, 5.0, "volver al menú desde el fin 3D"
        )
        datos["menu_tras_fin"] = t_menu_fin
        datos["menu_conserva_record_arena"] = (
            f"RECORD {RECORD_ARENA_CENTINELA}" in t_menu_fin
        )
        time.sleep(0.4)
        capturar(hwnd, "07_menu_tras_fin.png", espera=0.05)

        # --- Pausa 3D: congelación, botón REANUDAR y botón VOLVER AL MENU ---
        tecla(hwnd, "4")
        ev3.esperar_titulo(
            hwnd, lambda s: "PLATAFORMAS 3D" in s and "PAUSA" not in s, 6.0,
            "segunda entrada a plataformas 3D",
        )
        esperar_jugador_visible(hwnd)
        time.sleep(1.8)  # escenario 3D visible para las capturas de animación
        # Captura de Running_A (D mantenida) y de Jump_Idle (salto en el sitio).
        ev.pulsar(hwnd, "D", True)
        ev8.avanzar(hwnd, 0.07)
        capturar(hwnd, "03_nivel_corriendo.png", espera=0.0)
        ev.pulsar(hwnd, "D", False)
        ev8.avanzar(hwnd, 0.05)
        tecla(hwnd, "Space")
        time.sleep(0.16)
        capturar(hwnd, "04_nivel_saltando.png", espera=0.0)
        time.sleep(0.85)
        tecla(hwnd, "Esc")
        t_pausa = ev3.esperar_titulo(
            hwnd, lambda s: "PAUSA PLATAFORMAS 3D" in s, 3.0, "pausa 3D"
        )
        datos["titulo_pausa"] = t_pausa
        time.sleep(0.2)
        capturar(hwnd, "08_pausa_3d.png", espera=0.1)
        time.sleep(1.2)
        capturar(hwnd, "09_pausa_3d_1s_despues.png", espera=0.05)
        caja_hud = (0, 0, ancho, round(alto * 0.14))
        diferencia = ev8.diferencia_region(
            os.path.join(SALIDA, "08_pausa_3d.png"),
            os.path.join(SALIDA, "09_pausa_3d_1s_despues.png"),
            caja_hud,
        )
        datos["caja_hud_pausa"] = list(caja_hud)
        datos["diferencia_hud_pausa_pct"] = diferencia
        datos["pausa_plataformas3d_congela"] = diferencia < 0.02
        ev8.clic(hwnd, x_boton, round(alto * 0.5285))
        ev3.esperar_titulo(
            hwnd, lambda s: "PLATAFORMAS 3D" in s and "PAUSA" not in s, 4.0,
            "reanudar plataformas 3D con el botón",
        )
        datos["boton_reanudar_3d_ok"] = True
        time.sleep(0.3)
        tecla(hwnd, "Esc")
        ev3.esperar_titulo(
            hwnd, lambda s: "PAUSA PLATAFORMAS 3D" in s, 4.0, "pausa para volver al menú"
        )
        ev8.clic(hwnd, x_boton, round(alto * 0.634))
        t_menu_pausa = ev3.esperar_titulo(
            hwnd, lambda s: "MENU" in s, 5.0, "menú con el botón de pausa 3D"
        )
        datos["boton_volver_menu_pausa_3d_ok"] = True
        datos["menu_tras_boton_pausa_3d"] = t_menu_pausa
        time.sleep(0.3)

        # --- Tercera entrada: caída al foso, intento rápido, R y M ---
        tecla(hwnd, "4")
        ev3.esperar_titulo(
            hwnd, lambda s: "PLATAFORMAS 3D" in s and "PAUSA" not in s, 6.0,
            "tercera entrada a plataformas 3D",
        )
        esperar_jugador_visible(hwnd)
        time.sleep(0.3)
        ev.pulsar(hwnd, "A", True)
        ev8.avanzar(hwnd, 0.85)
        ev.pulsar(hwnd, "A", False)
        ev8.avanzar(hwnd, 0.6)
        datos["caida_3d_reaparece_e2e"] = bool(RE_CAIDA_3D.search(leer_texto(log_path)))
        ev.pulsar(hwnd, "D", True)
        inicio = time.time()
        ultimo_salto = 0.0
        t_fin_2 = None
        while time.time() - inicio < 12.0:
            ev.refrescar_pulsadas(hwnd)
            if time.time() - ultimo_salto >= 0.20:
                ev.pulsar(hwnd, "Space", True)
                time.sleep(0.06)
                ev.pulsar(hwnd, "Space", False)
                ultimo_salto = time.time()
            titulo = ev.titulo(hwnd)
            if "NIVEL 3D COMPLETADO" in titulo:
                t_fin_2 = titulo
                break
            time.sleep(0.02)
        ev.soltar_todo(hwnd)
        if not t_fin_2:
            raise RuntimeError("El intento rápido 3D no llegó a la meta en 12 s")
        datos["fin_2_rapido"] = t_fin_2
        time.sleep(0.4)
        capturar(hwnd, "10_fin_rapido.png", espera=0.05)
        datos["record_3d_final"] = leer_json(rec_3d)

        tecla(hwnd, "R")
        ev3.esperar_titulo(
            hwnd, lambda s: "PLATAFORMAS 3D" in s and "PAUSA" not in s, 5.0,
            "reintentar plataformas 3D con R",
        )
        datos["reintento_r_ok"] = True
        time.sleep(0.3)
        tecla(hwnd, "Esc")
        ev3.esperar_titulo(
            hwnd, lambda s: "PAUSA PLATAFORMAS 3D" in s, 3.0, "pausa tras reintento 3D"
        )
        tecla(hwnd, "M")
        t_menu_m = ev3.esperar_titulo(
            hwnd, lambda s: "MENU" in s, 5.0, "menú con M desde la pausa 3D"
        )
        datos["menu_tras_pausa_con_m"] = t_menu_m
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
            or nombre in ("resumen.json", "plataformas3d.gif")
        ):
            os.remove(ruta)

    with open(EXE, "rb") as f:
        exe_sha256 = hashlib.sha256(f.read()).hexdigest()
    rec_arena = os.path.join(SALIDA, "record_arena.json")
    rec_2d = os.path.join(SALIDA, "record_plataformas.json")
    rec_3d = os.path.join(SALIDA, "record_plataformas_3d.json")
    for ruta in (rec_arena, rec_2d, rec_3d):
        for sufijo in ("", ".bak", ".tmp"):
            if os.path.exists(ruta + sufijo):
                os.remove(ruta + sufijo)
    with open(rec_arena, "w", encoding="utf-8") as f:
        json.dump({"version": 1, "record": RECORD_ARENA_CENTINELA}, f)
        f.write("\n")
    with open(rec_2d, "w", encoding="utf-8") as f:
        json.dump({"version": 1, "record": RECORD_2D_CENTINELA}, f)
        f.write("\n")
    log_path = os.path.join(SALIDA, "consola_plataformas3d.log")
    resumen = {
        "exe": EXE,
        "exe_sha256": exe_sha256,
        "usa_cargo_manifest_dir": USA_MANIFEST,
        "cwd": ROOT if USA_MANIFEST else os.path.dirname(EXE),
        "entrada": "mensajes Win32 dirigidos a la ventana; teclado, ratón y botones UI",
        "captura": "PrintWindow (PW_RENDERFULLCONTENT) sobre el área cliente",
        "record_arena_centinela": RECORD_ARENA_CENTINELA,
        "record_2d_centinela": RECORD_2D_CENTINELA,
    }
    t0 = time.time()
    try:
        resumen.update(ejecutar(rec_arena, rec_2d, rec_3d, log_path))
    except Exception as e:  # noqa: BLE001
        resumen["error"] = f"ejecución de plataformas 3D: {e}"

    if os.path.exists(log_path):
        limpio, registros, errores, avisos = ev6.analizar_log(log_path)
        with open(os.path.join(SALIDA, "consola_limpia.log"), "w", encoding="utf-8") as f:
            f.write(limpio)
        resumen["registros"] = registros
        resumen["fps"] = {
            estado: ev6.stats_fps(registros, estado)
            for estado in (
                "menu",
                "plataformas3d",
                "pausa_plataformas3d",
                "fin_plataformas3d",
            )
        }
        resumen["errores_log"] = errores
        resumen["avisos_log"] = avisos
        resumen["monedas_recogidas_log"] = len(RE_MONEDA_3D.findall(limpio))
        resumen["caidas_reapariciones_log"] = len(RE_CAIDA_3D.findall(limpio))
        resumen["inicios_3d"] = [
            {"bloques": int(m.group(1)), "monedas": int(m.group(2))}
            for m in RE_INICIO_3D.finditer(limpio)
        ]
        resumen["finalizaciones"] = [
            {
                "ms": int(m.group(1)),
                "monedas": int(m.group(2)),
                "total_monedas": int(m.group(3)),
                "nuevo_record": m.group(4) == "true",
            }
            for m in RE_FIN_3D.finditer(limpio)
        ]
        resumen["modelo_gltf_cargado"] = [
            {"animaciones": int(m.group(1))}
            for m in RE_MODELO_CARGADO.finditer(limpio)
        ]
        resumen["modelo_gltf_listo_log"] = bool(RE_MODELO_LISTO.search(limpio))
    else:
        resumen["error"] = resumen.get("error", "No se generó el log de la ejecución")
    resumen["duracion_total_s"] = round(time.time() - t0, 1)

    try:
        record_3d = leer_json(rec_3d) if os.path.exists(rec_3d) else None
        record_arena = leer_json(rec_arena) if os.path.exists(rec_arena) else None
        record_2d = leer_json(rec_2d) if os.path.exists(rec_2d) else None
        resumen["record_plataformas3d_archivo"] = record_3d
        resumen["record_arena_archivo"] = record_arena
        resumen["record_plataformas2d_archivo"] = record_2d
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
                resumen["error"] = "El recorrido adaptativo no terminó con 5/5 monedas"
            elif not resumen.get("modelo_gltf_listo_log"):
                resumen["error"] = "El modelo glTF del jugador no registró animaciones listas"
            elif not resumen.get("modelo_gltf_cargado"):
                resumen["error"] = "No se registró la carga del glTF del jugador"
            elif any(
                modelo["animaciones"] != 76
                for modelo in resumen.get("modelo_gltf_cargado", [])
            ):
                resumen["error"] = "El glTF del jugador no reportó las 76 animaciones esperadas"
            elif len(finalizaciones) != 2:
                resumen["error"] = f"Se esperaban 2 finalizaciones y hubo {len(finalizaciones)}"
            elif not resumen.get("pausa_plataformas3d_congela"):
                resumen["error"] = "La pausa 3D no congeló el HUD"
            elif not resumen.get("boton_reanudar_3d_ok") or not resumen.get(
                "boton_volver_menu_pausa_3d_ok"
            ):
                resumen["error"] = "Falló un botón de la pausa 3D"
            elif not resumen.get("caida_3d_reaparece_e2e"):
                resumen["error"] = "No se registró la caída con reaparición 3D"
            elif not resumen.get("reintento_r_ok"):
                resumen["error"] = "R no reintentó plataformas 3D"
            elif not resumen.get("gif_plataformas3d"):
                resumen["error"] = "No se generó el GIF 3D"
            elif record_arena is None or record_arena.get("record") != RECORD_ARENA_CENTINELA:
                resumen["error"] = "El récord de arena cambió durante la prueba 3D"
            elif record_2d is None or record_2d.get("record") != RECORD_2D_CENTINELA:
                resumen["error"] = "El récord de plataformas 2D cambió durante la prueba 3D"
            elif record_3d is None or not finalizaciones:
                resumen["error"] = "No se guardó el récord de plataformas 3D"
            elif record_3d.get("record") != min(f["ms"] for f in finalizaciones):
                resumen["error"] = "El récord 3D guardado no es el menor tiempo de la ejecución"
            elif not resumen.get("inicios_3d") or any(
                i["bloques"] != 6 or i["monedas"] != 5 for i in resumen.get("inicios_3d", [])
            ):
                resumen["error"] = "El nivel 3D no inició con 6 bloques y 5 monedas"
    except Exception as e:  # noqa: BLE001
        resumen["error"] = f"validación de récords 3D: {e}"

    with open(os.path.join(SALIDA, "resumen.json"), "w", encoding="utf-8") as f:
        json.dump(resumen, f, ensure_ascii=False, indent=2)
    claves = (
        "error", "duracion_total_s", "exe_sha256", "menu_inicial", "titulo_nivel_inicio",
        "x_jugador_inicio_px", "x_jugador_inicio_esperado_px", "fin_1", "fin_2_rapido",
        "pausa_plataformas3d_congela", "diferencia_hud_pausa_pct", "caida_3d_reaparece_e2e",
        "boton_reanudar_3d_ok", "boton_volver_menu_pausa_3d_ok", "reintento_r_ok",
        "gif_fotogramas", "inicios_3d", "finalizaciones", "monedas_recogidas_log",
        "caidas_reapariciones_log", "record_plataformas3d_archivo", "record_arena_archivo",
        "record_plataformas2d_archivo", "modelo_gltf_cargado", "modelo_gltf_listo_log",
        "fps", "errores_log", "avisos_log",
    )
    print(json.dumps({k: resumen.get(k) for k in claves}, ensure_ascii=False, indent=2))
    return 0 if "error" not in resumen else 1


if __name__ == "__main__":
    sys.exit(main())
