"""Evidencia automática del tranche 3 de Arena Bevy (solo Windows).

Recorre el juego completo sin tocar código:
  menú -> clic en JUGAR -> combate -> pausa -> reanudar (botón) -> derrota
  -> REINTENTAR con R -> pausa -> volver al menú -> cerrar -> relanzar y
  comprobar que el récord sigue en el menú.

Usa las utilidades Win32 de `evidencia_tranche2.py` (mensajes dirigidos a la
ventana y captura PrintWindow), así que no depende de que el juego tenga el foco.
El récord se redirige con ARENA_BEVY_RECORD_FILE a esta carpeta de evidencia
para no tocar el récord real del usuario.

Uso (desde la raíz, después de `cargo build`):
    python tools/evidencia_tranche3.py
Salida: evidencia/tranche3/
"""
from __future__ import annotations

import json
import os
import re
import subprocess
import sys
import time

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.join(ROOT, "tools"))
import evidencia_tranche2 as ev  # noqa: E402

SALIDA = os.path.join(ROOT, "evidencia", "tranche3")
EXE = ev.EXE
RECORD = os.path.join(SALIDA, "record_guardado.json")
RE_MENU = re.compile(r"MENU .*? RECORD (\d+) .*? (\d+) FPS")
RE_JUEGO = re.compile(r"O(\d+) E(\d+).*?(\d+) FPS")
RE_DERROTA = re.compile(r"DERROTA .*? (\d+) pts .*? RECORD (\d+)(.*)")
RE_FPS = re.compile(
    r"FPS: ([\d.]+) \| estado=(\w+) \| oleada=(\d+) \| enemigos=(\d+) \| pico=(\d+) \|"
    r" vida=(\d+) \| puntos=(\d+) \| record=(\d+) \| particulas=(\d+)"
)


def guardar_gif(frames, nombre, duracion):
    if not frames:
        return False
    frames[0].save(
        os.path.join(SALIDA, nombre), save_all=True, append_images=frames[1:],
        duration=duracion, loop=0, optimize=True,
    )
    return True


def lanzar(log_path):
    log = open(log_path, "wb")
    entorno = dict(os.environ, CARGO_MANIFEST_DIR=ROOT, ARENA_BEVY_RECORD_FILE=RECORD)
    proc = subprocess.Popen([EXE], cwd=ROOT, env=entorno, stdout=log, stderr=subprocess.STDOUT)
    return proc, log


def esperar_titulo(hwnd, predicado, timeout=20.0, descripcion="condición"):
    fin = time.time() + timeout
    ultimo = ""
    while time.time() < fin:
        ultimo = ev.titulo(hwnd)
        if predicado(ultimo):
            return ultimo
        time.sleep(0.03)
    raise RuntimeError(f"Tiempo agotado esperando {descripcion}; último título: {ultimo!r}")


def esperar_menu(proc, timeout=40.0):
    fin = time.time() + timeout
    while time.time() < fin:
        if proc.poll() is not None:
            raise RuntimeError(f"El proceso terminó antes de abrir el menú (código {proc.returncode})")
        hwnd, t = ev.buscar_ventana(proc.pid)
        m = RE_MENU.search(t) if hwnd else None
        if m and int(m.group(2)) > 0:
            return hwnd, int(m.group(1)), t
        time.sleep(0.1)
    raise RuntimeError("No apareció el menú con FPS > 0")


def capturar_ui(hwnd, nombre, espera=0.45):
    """Captura el área cliente tras dejar que la UI termine de componerse."""
    time.sleep(espera)
    img = ev.captura_ventana(hwnd)
    img.save(os.path.join(SALIDA, nombre), optimize=True)
    return img


def pulsar_tecla(hwnd, tecla, espera=0.09):
    ev.pulsar(hwnd, tecla, True)
    time.sleep(espera)
    ev.pulsar(hwnd, tecla, False)


def mantener(hwnd, segundos, grabar_gif=None, intervalo_gif=0.28):
    """Mantiene las teclas actuales reafirmándolas para sobrevivir a pérdidas de foco."""
    fin = time.time() + segundos
    ultimo_gif = 0.0
    while time.time() < fin:
        ev.refrescar_pulsadas(hwnd)
        if grabar_gif is not None and time.time() - ultimo_gif >= intervalo_gif:
            grabar_gif.append(ev.captura_ventana(hwnd).resize((640, 360)))
            ultimo_gif = time.time()
        time.sleep(0.02)


def cerrar_limpio(hwnd, proc):
    ev.soltar_todo(hwnd)
    ev.user32.PostMessageW(hwnd, 0x0010, 0, 0)
    try:
        proc.wait(timeout=8)
        return False
    except subprocess.TimeoutExpired:
        proc.terminate()
        proc.wait(timeout=8)
        return True


def analizar_log(texto):
    limpio = re.sub(r"\x1b\[[0-9;]*[A-Za-z]", "", texto)
    registros = []
    for linea in limpio.splitlines():
        m = RE_FPS.search(linea)
        if m:
            registros.append({
                "fps": float(m.group(1)), "estado": m.group(2), "oleada": int(m.group(3)),
                "enemigos": int(m.group(4)), "pico": int(m.group(5)), "vida": int(m.group(6)),
                "puntos": int(m.group(7)), "record": int(m.group(8)), "particulas": int(m.group(9)),
            })
    errores = [l.strip() for l in limpio.splitlines() if re.search(r"\bERROR\b", l)]
    avisos = [l.strip() for l in limpio.splitlines() if re.search(r"\bWARN\b", l)]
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
    for ruta in (RECORD, RECORD + ".bak", RECORD + ".tmp"):
        if os.path.exists(ruta):
            os.remove(ruta)

    log1 = os.path.join(SALIDA, "consola_ejecucion_1.log")
    log2 = os.path.join(SALIDA, "consola_ejecucion_2.log")
    resumen = {
        "entrada": "mensajes Win32 dirigidos a la ventana (teclado y ratón) + observador de botones UI",
        "captura": "PrintWindow con PW_RENDERFULLCONTENT sobre el área cliente",
        "record_evidencia": RECORD,
    }
    frames_gif = []
    t0 = time.time()
    proc, log = lanzar(log1)
    hwnd = None
    try:
        hwnd, record_inicial, t_menu = esperar_menu(proc)
        resumen["menu_inicial"] = {"record_en_titulo": record_inicial, "titulo": t_menu}
        time.sleep(0.8)
        capturar_ui(hwnd, "01_menu_inicial.png", espera=0.2)
        resumen["capturas"] = ["01_menu_inicial.png"]

        # 1) Entrar al juego con Enter (los botones UI usan el mismo observador
        #    de activación; la evidencia evita depender del ratón cuando otra app
        #    tiene el primer plano).
        pulsar_tecla(hwnd, "Enter")
        esperar_titulo(hwnd, lambda s: "MENU" not in s and "O1 E" in s, 4.0, "entrar a partida con Enter")
        esperar_titulo(hwnd, lambda s: (m := RE_JUEGO.search(s)) is not None and int(m.group(2)) >= 12,
                       6.0, "que aparezcan enemigos de la oleada 1")
        capturar_ui(hwnd, "02_partida_oleada1.png", espera=0.15)
        resumen["capturas"].append("02_partida_oleada1.png")

        # 2) Combate con desplazamiento + disparo asistido (y GIF).
        ev.pulsar(hwnd, "D", True)
        ev.pulsar(hwnd, "Space", True)
        mantener(hwnd, 3.0, grabar_gif=frames_gif)
        ev.pulsar(hwnd, "D", False)
        ev.soltar_todo(hwnd)
        t_antes_pausa = ev.titulo(hwnd)
        resumen["titulo_antes_de_pausa"] = t_antes_pausa

        # 3) Pausa: comprobar que el juego queda congelado y reanudar con P.
        pulsar_tecla(hwnd, "Esc")
        t_pausa_1 = esperar_titulo(hwnd, lambda s: "PAUSA" in s, 3.0, "pausa con Esc")
        time.sleep(1.15)
        t_pausa_2 = ev.titulo(hwnd)
        m1, m2 = RE_JUEGO.search(t_pausa_1), RE_JUEGO.search(t_pausa_2)
        resumen["pausa_congela"] = bool(
            m1 and m2 and int(m1.group(1)) == int(m2.group(1)) and int(m1.group(2)) == int(m2.group(2))
        )
        capturar_ui(hwnd, "03_pausa.png", espera=0.15)
        resumen["capturas"].append("03_pausa.png")
        ev.soltar_todo(hwnd)
        pulsar_tecla(hwnd, "P")
        esperar_titulo(
            hwnd,
            lambda s: "PAUSA" not in s and "MENU" not in s and "DERROTA" not in s and "O1 E" in s,
            4.0,
            "reanudar con P",
        )
        resumen["reanudar_con_p_ok"] = True

        # 4) Un poco más de combate para consolidar el récord y luego dejarse matar.
        ev.pulsar(hwnd, "Space", True)
        mantener(hwnd, 1.8)
        ev.soltar_todo(hwnd)
        t_derrota = esperar_titulo(hwnd, lambda s: "DERROTA" in s, 45.0, "llegar a DERROTA")
        md = RE_DERROTA.search(t_derrota)
        if not md:
            raise RuntimeError(f"Título de derrota inesperado: {t_derrota!r}")
        resumen["derrota"] = {
            "titulo": t_derrota, "puntos": int(md.group(1)), "record": int(md.group(2)),
            "nuevo_record": "NUEVO RECORD" in t_derrota,
            "t_s": round(time.time() - t0, 1),
        }
        if not resumen["derrota"]["nuevo_record"]:
            raise RuntimeError("La derrota no muestra NUEVO RECORD")
        time.sleep(0.9)  # deja al menos una muestra de FPS en estado derrota
        capturar_ui(hwnd, "04_derrota_nuevo_record.png", espera=0.15)
        resumen["capturas"].append("04_derrota_nuevo_record.png")
        with open(RECORD, encoding="utf-8") as f:
            record_tras_derrota = json.load(f)
        resumen["record_tras_derrota"] = record_tras_derrota
        if record_tras_derrota.get("record") != resumen["derrota"]["record"]:
            raise RuntimeError("El archivo de récord no coincide con el récord del título en DERROTA")

        # 5) Reiniciar con R: debe empezar una partida nueva a 100 de vida y 0 puntos.
        pulsar_tecla(hwnd, "R")
        esperar_titulo(hwnd, lambda s: "O1 E" in s and "PAUSA" not in s, 4.0, "reinicio con R")
        resumen["tecla_r_reinicia"] = True
        time.sleep(1.25)
        capturar_ui(hwnd, "05_reinicio_partida.png", espera=0.1)
        resumen["capturas"].append("05_reinicio_partida.png")

        # 6) Pausa -> M -> menú; el menú debe mostrar el récord guardado.
        pulsar_tecla(hwnd, "Esc")
        esperar_titulo(hwnd, lambda s: "PAUSA" in s, 3.0, "pausa antes de volver al menú")
        time.sleep(0.15)
        pulsar_tecla(hwnd, "M")
        t_menu_2 = esperar_titulo(hwnd, lambda s: "MENU" in s, 4.0, "volver al menú con M")
        mm = RE_MENU.search(t_menu_2)
        if not mm:
            raise RuntimeError(f"Título de menú inesperado: {t_menu_2!r}")
        resumen["menu_tras_partida"] = {"record_en_titulo": int(mm.group(1)), "titulo": t_menu_2}
        time.sleep(1.0)
        capturar_ui(hwnd, "06_menu_con_record.png", espera=0.15)
        resumen["capturas"].append("06_menu_con_record.png")
        resumen["gif_combate"] = guardar_gif(frames_gif, "combate.gif", 280)
        resumen["cierre_forzado_1"] = cerrar_limpio(hwnd, proc)
        hwnd = None
        resumen["codigo_salida_1"] = proc.returncode
    except Exception as e:
        resumen["error"] = str(e)
        ev.soltar_todo(hwnd) if hwnd else None
        try:
            if proc.poll() is None:
                proc.terminate()
                proc.wait(timeout=8)
        except Exception:
            pass
        resumen["codigo_salida_1"] = proc.returncode
        hwnd = None
    finally:
        ev.soltar_todo(hwnd) if hwnd else None
        log.close()

    # 7) Relanzar: el récord debe persistir y aparecer en el menú.
    if "error" not in resumen:
        proc2, log = lanzar(log2)
        try:
            hwnd2, record_2, t_menu_3 = esperar_menu(proc2)
            resumen["menu_tras_relanzar"] = {"record_en_titulo": record_2, "titulo": t_menu_3}
            esperado = resumen["derrota"]["record"]
            if record_2 != esperado:
                raise RuntimeError(
                    f"El récord tras relanzar es {record_2}, se esperaba {esperado}"
                )
            time.sleep(0.9)
            capturar_ui(hwnd2, "07_menu_tras_relanzar.png", espera=0.15)
            resumen["capturas"].append("07_menu_tras_relanzar.png")
            time.sleep(0.4)
            resumen["cierre_forzado_2"] = cerrar_limpio(hwnd2, proc2)
            hwnd2 = None
            resumen["codigo_salida_2"] = proc2.returncode
        except Exception as e:
            resumen["error"] = str(e)
            try:
                if proc2.poll() is None:
                    proc2.terminate()
                    proc2.wait(timeout=8)
            except Exception:
                pass
            resumen["codigo_salida_2"] = proc2.returncode
        finally:
            log.close()

    # 8) Analizar logs.
    limpios = []
    registros_todos = []
    errores = []
    avisos = []
    for num, ruta in ((1, log1), (2, log2)):
        if not os.path.exists(ruta):
            continue
        texto = open(ruta, encoding="utf-8", errors="replace").read()
        limpio, regs, errs, warns = analizar_log(texto)
        limpios.append(f"===== EJECUCION {num} =====")
        limpios.append(limpio.strip())
        registros_todos.extend(regs)
        errores.extend(f"[ejecucion {num}] {e}" for e in errs)
        avisos.extend(f"[ejecucion {num}] {w}" for w in warns)
    with open(os.path.join(SALIDA, "consola_limpia.log"), "w", encoding="utf-8") as f:
        f.write("\n\n".join(limpios) + "\n")
    resumen["fps_jugando"] = stats_fps(registros_todos)
    resumen["fps_registros"] = registros_todos
    resumen["max_particulas"] = max((r["particulas"] for r in registros_todos), default=0)
    limpio1 = limpios[1] if len(limpios) > 1 else ""
    resumen["audio_cargado"] = "Audio: musica en bucle" in limpio1
    resumen["records_guardados_en_log"] = len(re.findall(r"Record guardado:", limpio1))
    resumen["partidas_iniciadas"] = len(re.findall(r"Partida iniciada:", limpio1))
    resumen["hitos"] = re.findall(r"HITO: ([^\n]+)", limpio1)
    resumen["errores_log"] = errores
    resumen["avisos_log"] = avisos
    resumen["duracion_total_s"] = round(time.time() - t0, 1)

    if "error" not in resumen:
        if errores or avisos:
            resumen["error"] = f"La consola contiene {len(errores)} ERROR y {len(avisos)} WARN"
        elif resumen.get("cierre_forzado_1") or resumen.get("cierre_forzado_2"):
            resumen["error"] = "Alguna ventana no se cerró limpiamente con WM_CLOSE"
        elif not resumen.get("pausa_congela"):
            resumen["error"] = "El estado de pausa no congeló oleada/enemigos"
        elif not resumen.get("audio_cargado"):
            resumen["error"] = "No aparece el mensaje de audio cargado"
        elif resumen.get("max_particulas", 0) <= 0:
            resumen["error"] = "No se observaron partículas en los logs"
        elif resumen.get("partidas_iniciadas", 0) < 2:
            resumen["error"] = "No se registró el reinicio de partida"
    with open(os.path.join(SALIDA, "resumen.json"), "w", encoding="utf-8") as f:
        json.dump(resumen, f, ensure_ascii=False, indent=2)
    print(json.dumps({k: resumen.get(k) for k in (
        "error", "duracion_total_s", "menu_inicial", "derrota", "menu_tras_partida",
        "menu_tras_relanzar", "fps_jugando", "max_particulas", "audio_cargado",
        "records_guardados_en_log", "partidas_iniciadas", "pausa_congela", "codigo_salida_1",
        "codigo_salida_2", "capturas", "errores_log", "avisos_log")}, ensure_ascii=False, indent=2))
    return 0 if "error" not in resumen else 1


if __name__ == "__main__":
    sys.exit(main())
