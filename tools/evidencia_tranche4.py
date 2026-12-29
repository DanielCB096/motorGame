"""Evidencia automática del tranche 4 de Arena Bevy (solo Windows).

Demuestra, con el MISMO ejecutable y sin recompilar:
  1. Partida con la configuración por defecto (assets/datos/partidas.toml):
     oleada 1 = 20 enemigos.
  2. Partida con config_prueba.toml (ARENA_BEVY_CONFIG_FILE): oleada 1 = 8
     enemigos, vida 60, 25 puntos por baja y bonus 100; al superarla pasa a la
     oleada 2 con 12 enemigos. Captura sprites nuevos y partículas en combate.
  3. Partida con una configuración inválida (max_activos = 0): el juego avisa en
     el menú, registra un WARN y cae a los valores por defecto (oleada 1 = 20).

Reutiliza las utilidades Win32 de evidencia_tranche2.py / evidencia_tranche3.py
(mensajes dirigidos a la ventana y captura PrintWindow). El récord se redirige
con ARENA_BEVY_RECORD_FILE para no tocar el récord real.

Uso (desde la raíz, después de `cargo build`):
    python tools/evidencia_tranche4.py
Salida: evidencia/tranche4/
"""
from __future__ import annotations

import hashlib
import json
import os
import re
import subprocess
import sys
import time

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.join(ROOT, "tools"))
import evidencia_tranche2 as ev  # noqa: E402
import evidencia_tranche3 as ev3  # noqa: E402

SALIDA = os.path.join(ROOT, "evidencia", "tranche4")
EXE = ev.EXE
CONFIG_DEFECTO = os.path.join(ROOT, "assets", "datos", "partidas.toml")
CONFIG_PRUEBA = os.path.join(SALIDA, "config_prueba.toml")


def capturar(hwnd, nombre, espera=0.35):
    time.sleep(espera)
    img = ev.captura_ventana(hwnd)
    img.save(os.path.join(SALIDA, nombre), optimize=True)
    return img


def lanzar(log_path, config_path, record_path):
    log = open(log_path, "wb")
    entorno = dict(os.environ, CARGO_MANIFEST_DIR=ROOT, ARENA_BEVY_RECORD_FILE=record_path)
    if config_path:
        entorno["ARENA_BEVY_CONFIG_FILE"] = config_path
    else:
        entorno.pop("ARENA_BEVY_CONFIG_FILE", None)
    proc = subprocess.Popen(
        [EXE], cwd=ROOT, env=entorno, stdout=log, stderr=subprocess.STDOUT
    )
    return proc, log


def esperar_menu(proc, timeout=40.0):
    fin = time.time() + timeout
    while time.time() < fin:
        if proc.poll() is not None:
            raise RuntimeError(f"El proceso terminó antes del menú (código {proc.returncode})")
        hwnd, t = ev.buscar_ventana(proc.pid)
        m = ev3.RE_MENU.search(t) if hwnd else None
        if m and int(m.group(2)) > 0:
            return hwnd, t
        time.sleep(0.1)
    raise RuntimeError("No apareció el menú con FPS > 0")


def es_oleada(titulo, oleada, total=None, minimo=None):
    if any(x in titulo for x in ("MENU", "PAUSA", "DERROTA")):
        return False
    m = ev3.RE_JUEGO.search(titulo)
    if not m or int(m.group(1)) != oleada:
        return False
    e = int(m.group(2))
    return e == total if total is not None else e >= (minimo or 0)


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


def stats_fps(registros):
    valores = [r["fps"] for r in registros if r["estado"] == "jugando"]
    if not valores:
        return None
    return {
        "muestras": len(valores), "min": round(min(valores), 1), "max": round(max(valores), 1),
        "media": round(sum(valores) / len(valores), 1),
    }


def main():
    os.makedirs(SALIDA, exist_ok=True)
    if not os.path.exists(EXE):
        print("No existe", EXE, "-> ejecuta antes: cargo build")
        return 1
    if not os.path.exists(CONFIG_PRUEBA):
        print("Falta", CONFIG_PRUEBA)
        return 1
    for nombre in list(os.listdir(SALIDA)):
        if nombre.startswith(("consola_", "record_", "0", "combate.gif")):
            try:
                os.remove(os.path.join(SALIDA, nombre))
            except OSError:
                pass

    config_invalida = os.path.join(SALIDA, "config_invalida.toml")
    texto_defecto = open(CONFIG_DEFECTO, encoding="utf-8").read()
    texto_invalido = texto_defecto.replace("max_activos = 240", "max_activos = 0")
    if texto_invalido == texto_defecto:
        raise RuntimeError("No se pudo construir config_invalida.toml")
    with open(config_invalida, "w", encoding="utf-8") as f:
        f.write("# Configuración inválida a propósito para la evidencia del tranche 4:\n"
                "# max_activos = 0 debe hacer que el juego avise y use los valores por defecto.\n")
        f.write(texto_invalido)

    with open(EXE, "rb") as f:
        exe_sha256 = hashlib.sha256(f.read()).hexdigest()
    resumen = {
        "exe": EXE,
        "exe_sha256": exe_sha256,
        "entrada": "mensajes Win32 dirigidos a la ventana; teclado para menú/juego",
        "captura": "PrintWindow (PW_RENDERFULLCONTENT) sobre el área cliente",
        "config_por_defecto": CONFIG_DEFECTO,
        "config_prueba": CONFIG_PRUEBA,
        "config_invalida": config_invalida,
    }
    capturas = []
    inicio = time.time()
    frame_gif = []

    # ------------------------------------------------------------------
    # Ejecución 1: configuración por defecto (sin ARENA_BEVY_CONFIG_FILE)
    # ------------------------------------------------------------------
    log1 = os.path.join(SALIDA, "consola_1_default.log")
    rec1 = os.path.join(SALIDA, "record_default.json")
    for p in (rec1, rec1 + ".bak", rec1 + ".tmp"):
        if os.path.exists(p):
            os.remove(p)
    proc, log = lanzar(log1, None, rec1)
    hwnd = None
    try:
        hwnd, t_menu = esperar_menu(proc)
        time.sleep(0.8)
        capturar(hwnd, "01_menu_por_defecto.png", espera=0.1)
        capturas.append("01_menu_por_defecto.png")
        ev3.pulsar_tecla(hwnd, "Enter")
        ev3.esperar_titulo(hwnd, lambda s: es_oleada(s, 1), 4.0, "inicio de partida por defecto")
        t20 = ev3.esperar_titulo(
            hwnd, lambda s: es_oleada(s, 1, total=20), 6.0, "oleada 1 con 20 enemigos (config por defecto)"
        )
        resumen["default_titulo_ola1"] = t20
        capturar(hwnd, "02_partida_por_defecto_20_enemigos.png", espera=0.1)
        capturas.append("02_partida_por_defecto_20_enemigos.png")
        resumen["cierre_forzado_1"] = ev3.cerrar_limpio(hwnd, proc)
        hwnd = None
        resumen["codigo_salida_1"] = proc.returncode
    except Exception as e:
        resumen["error"] = f"ejecución por defecto: {e}"
        if proc.poll() is None:
            proc.terminate()
            proc.wait(timeout=8)
        resumen["codigo_salida_1"] = proc.returncode
    finally:
        if hwnd:
            ev.soltar_todo(hwnd)
        log.close()

    # ------------------------------------------------------------------
    # Ejecución 2: config_prueba.toml (mismo exe, sin recompilar)
    # ------------------------------------------------------------------
    if "error" not in resumen:
        log2 = os.path.join(SALIDA, "consola_2_config_prueba.log")
        rec2 = os.path.join(SALIDA, "record_prueba.json")
        for p in (rec2, rec2 + ".bak", rec2 + ".tmp"):
            if os.path.exists(p):
                os.remove(p)
        proc, log = lanzar(log2, CONFIG_PRUEBA, rec2)
        hwnd = None
        try:
            hwnd, t_menu = esperar_menu(proc)
            time.sleep(0.5)
            ev3.pulsar_tecla(hwnd, "Enter")
            ev3.esperar_titulo(hwnd, lambda s: es_oleada(s, 1), 4.0, "inicio con config de prueba")
            t8 = ev3.esperar_titulo(
                hwnd, lambda s: es_oleada(s, 1, total=8), 6.0, "oleada 1 con 8 enemigos (config de prueba)"
            )
            resumen["prueba_titulo_ola1"] = t8
            capturar(hwnd, "03_config_prueba_8_enemigos.png", espera=0.15)
            capturas.append("03_config_prueba_8_enemigos.png")

            # Disparo asistido sin moverse hasta superar la oleada 1.
            ev.pulsar(hwnd, "Space", True)
            t_inicio = time.time()
            capturado_combate = False
            ultimo_frame = 0.0
            while time.time() - t_inicio < 18.0:
                ev.refrescar_pulsadas(hwnd)
                t = ev.titulo(hwnd)
                if es_oleada(t, 2):
                    break
                ahora = time.time()
                if not capturado_combate and ahora - t_inicio >= 0.55:
                    capturar(hwnd, "04_config_prueba_combate.png", espera=0.0)
                    capturas.append("04_config_prueba_combate.png")
                    capturado_combate = True
                if ahora - ultimo_frame >= 0.14:
                    frame_gif.append(ev.captura_ventana(hwnd).resize((640, 360)))
                    ultimo_frame = ahora
                time.sleep(0.02)
            else:
                raise RuntimeError("No se superó la oleada 1 de config_prueba en 18 s")
            ev.pulsar(hwnd, "Space", False)
            ev.soltar_todo(hwnd)
            t12 = ev3.esperar_titulo(
                hwnd, lambda s: es_oleada(s, 2, total=12), 6.0, "oleada 2 con 12 enemigos (config de prueba)"
            )
            resumen["prueba_titulo_ola2"] = t12
            capturar(hwnd, "05_config_prueba_ola2_12_enemigos.png", espera=0.15)
            capturas.append("05_config_prueba_ola2_12_enemigos.png")
            resumen["cierre_forzado_2"] = ev3.cerrar_limpio(hwnd, proc)
            hwnd = None
            resumen["codigo_salida_2"] = proc.returncode
        except Exception as e:
            resumen["error"] = f"ejecución con config de prueba: {e}"
            if proc.poll() is None:
                proc.terminate()
                proc.wait(timeout=8)
            resumen["codigo_salida_2"] = proc.returncode
        finally:
            if hwnd:
                ev.soltar_todo(hwnd)
            log.close()
            if frame_gif:
                frame_gif[0].save(
                    os.path.join(SALIDA, "combate.gif"), save_all=True, append_images=frame_gif[1:],
                    duration=140, loop=0, optimize=True,
                )
                resumen["gif_combate"] = True

    # ------------------------------------------------------------------
    # Ejecución 3: configuración inválida -> aviso + valores por defecto
    # ------------------------------------------------------------------
    if "error" not in resumen:
        log3 = os.path.join(SALIDA, "consola_3_config_invalida.log")
        rec3 = os.path.join(SALIDA, "record_invalida.json")
        for p in (rec3, rec3 + ".bak", rec3 + ".tmp"):
            if os.path.exists(p):
                os.remove(p)
        proc, log = lanzar(log3, config_invalida, rec3)
        hwnd = None
        try:
            hwnd, t_menu = esperar_menu(proc)
            time.sleep(0.8)
            capturar(hwnd, "06_menu_config_invalida.png", espera=0.1)
            capturas.append("06_menu_config_invalida.png")
            ev3.pulsar_tecla(hwnd, "Enter")
            ev3.esperar_titulo(hwnd, lambda s: es_oleada(s, 1), 4.0, "inicio con config inválida (fallback)")
            t20 = ev3.esperar_titulo(
                hwnd, lambda s: es_oleada(s, 1, total=20), 6.0,
                "oleada 1 con 20 enemigos tras fallback",
            )
            resumen["invalida_titulo_ola1"] = t20
            capturar(hwnd, "07_fallback_por_defecto_20_enemigos.png", espera=0.1)
            capturas.append("07_fallback_por_defecto_20_enemigos.png")
            resumen["cierre_forzado_3"] = ev3.cerrar_limpio(hwnd, proc)
            hwnd = None
            resumen["codigo_salida_3"] = proc.returncode
        except Exception as e:
            resumen["error"] = f"ejecución con config inválida: {e}"
            if proc.poll() is None:
                proc.terminate()
                proc.wait(timeout=8)
            resumen["codigo_salida_3"] = proc.returncode
        finally:
            if hwnd:
                ev.soltar_todo(hwnd)
            log.close()

    # ------------------------------------------------------------------
    # Análisis de logs y validaciones
    # ------------------------------------------------------------------
    rutas_logs = [
        (1, os.path.join(SALIDA, "consola_1_default.log")),
        (2, os.path.join(SALIDA, "consola_2_config_prueba.log")),
        (3, os.path.join(SALIDA, "consola_3_config_invalida.log")),
    ]
    limpios = []
    registros_todos = []
    analisis = {}
    for num, ruta in rutas_logs:
        if not os.path.exists(ruta) or os.path.getsize(ruta) == 0:
            continue
        limpio, regs, errores, avisos = analizar_log(ruta)
        limpios.append(f"===== EJECUCION {num} =====")
        limpios.append(limpio.strip())
        registros_todos.extend(regs)
        analisis[num] = {
            "limpio": limpio, "registros": regs, "errores": errores, "avisos": avisos,
            "configuracion": re.findall(r"Configuracion cargada: ([^\n]+)", limpio),
            "partida_iniciada": re.findall(r"Partida iniciada: ([^\n]+)", limpio),
            "oleadas": re.findall(r"Oleada \d+ superada:[^\n]+|Oleada \d+: \d+ enemigos", limpio),
        }
    with open(os.path.join(SALIDA, "consola_limpia.log"), "w", encoding="utf-8") as f:
        f.write("\n\n".join(limpios) + "\n")

    resumen["capturas"] = capturas
    resumen["fps_jugando_total"] = stats_fps(registros_todos)
    resumen["fps_registros"] = registros_todos
    resumen["max_particulas"] = max((r["particulas"] for r in registros_todos), default=0)
    resumen["errores_log"] = [e for a in analisis.values() for e in a["errores"]]
    resumen["avisos_log"] = [w for a in analisis.values() for w in a["avisos"]]
    resumen["duracion_total_s"] = round(time.time() - inicio, 1)

    if 1 in analisis:
        a1 = analisis[1]
        resumen["default"] = {
            "configuracion": a1["configuracion"],
            "oleadas": a1["oleadas"],
            "fps_jugando": stats_fps(a1["registros"]),
            "errores": len(a1["errores"]), "avisos": len(a1["avisos"]),
        }
    if 2 in analisis:
        a2 = analisis[2]
        resumen["config_prueba"] = {
            "configuracion": a2["configuracion"],
            "oleadas": a2["oleadas"],
            "fps_jugando": stats_fps(a2["registros"]),
            "errores": len(a2["errores"]), "avisos": len(a2["avisos"]),
        }
    if 3 in analisis:
        a3 = analisis[3]
        resumen["config_invalida"] = {
            "configuracion": a3["configuracion"],
            "avisos": a3["avisos"],
            "oleadas": a3["oleadas"],
            "fps_jugando": stats_fps(a3["registros"]),
            "errores": len(a3["errores"]),
        }

    if "error" not in resumen:
        a1, a2, a3 = analisis.get(1), analisis.get(2), analisis.get(3)
        if not (a1 and a2 and a3):
            resumen["error"] = "Faltan logs de alguna de las tres ejecuciones"
        elif resumen["errores_log"]:
            resumen["error"] = "Hay líneas ERROR en los logs"
        elif a1["avisos"] or a2["avisos"]:
            resumen["error"] = "Las ejecuciones válidas contienen WARN"
        elif len(a3["errores"]) or len(a3["avisos"]) != 1 or "Configuracion invalida" not in a3["avisos"][0]:
            resumen["error"] = "La config inválida no produjo exactamente el WARN esperado"
        elif not any("oleada 1: 20 enemigos" in c for c in a1["configuracion"]):
            resumen["error"] = "La ejecución por defecto no cargó partidas.toml con 20 enemigos"
        elif not any("oleada 1: 8 enemigos" in c for c in a2["configuracion"]):
            resumen["error"] = "La config de prueba no se cargó con 8 enemigos"
        elif not any("Oleada 1 superada: +100 puntos (total 300)" in l for l in a2["oleadas"]):
            resumen["error"] = "La config de prueba no aplicó puntos/bonus esperados (total 300)"
        elif not any("Oleada 2: 12 enemigos" in l for l in a2["oleadas"]):
            resumen["error"] = "La config de prueba no pasó a la oleada 2 con 12 enemigos"
        elif not any("valores por defecto" in v for v in a3["avisos"]):
            resumen["error"] = "El aviso de config inválida no indica el fallback"
        elif not any("oleada 1: 20 enemigos" in c for c in a3["configuracion"]):
            resumen["error"] = "La config inválida no cayó a los valores por defecto (20)"
        elif resumen.get("cierre_forzado_1") or resumen.get("cierre_forzado_2") or resumen.get("cierre_forzado_3"):
            resumen["error"] = "Alguna ventana no se cerró limpiamente con WM_CLOSE"
        elif any(resumen.get(k) != 0 for k in ("codigo_salida_1", "codigo_salida_2", "codigo_salida_3")):
            resumen["error"] = "Alguna ejecución no terminó con código 0"
        elif resumen.get("max_particulas", 0) <= 0:
            resumen["error"] = "No se observaron partículas en los logs"
        elif not resumen.get("gif_combate"):
            resumen["error"] = "No se generó el GIF de combate"

    with open(os.path.join(SALIDA, "resumen.json"), "w", encoding="utf-8") as f:
        json.dump(resumen, f, ensure_ascii=False, indent=2)
    print(json.dumps({k: resumen.get(k) for k in (
        "error", "duracion_total_s", "exe_sha256", "default", "config_prueba", "config_invalida",
        "fps_jugando_total", "max_particulas", "capturas", "gif_combate", "codigo_salida_1",
        "codigo_salida_2", "codigo_salida_3", "errores_log", "avisos_log")}, ensure_ascii=False, indent=2))
    return 0 if "error" not in resumen else 1


if __name__ == "__main__":
    sys.exit(main())
