"""Prueba automática del sitio WebAssembly del tranche 6 en Chrome/Edge headless.

Requisitos:
  - Sitio ya empaquetado en dist/arena-bevy-wasm (python tools/empaquetar_wasm.py)
  - Python con Pillow y websockets (pip install pillow websockets)
  - Chrome o Edge instalado (o ARENA_BEVY_CHROME con la ruta del navegador)

Levanta un servidor HTTP local, abre el sitio en Chrome/Edge headless por
DevTools Protocol y recorre: menú -> partida 2D -> pausa -> menú -> arena 3D
-> mover la nave con W+D -> disparar con Espacio -> pausa 3D -> menú. Guarda
capturas del canvas, un GIF de la arena 3D, el título de la página, los logs/FPS
que emite Bevy en la consola del navegador y cualquier ERROR/WARN de consola.

Uso (desde la raíz):
    python tools/evidencia_wasm.py
Salida: evidencia/tranche6/wasm/
"""
from __future__ import annotations

import base64
import functools
import hashlib
import io
import json
import os
import re
import shutil
import socket
import subprocess
import sys
import threading
import time
import urllib.request
from http.server import SimpleHTTPRequestHandler, ThreadingHTTPServer

from PIL import Image
from websockets.sync.client import connect

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.join(ROOT, "tools"))
import evidencia_tranche3 as ev3  # noqa: E402

SITIO = os.path.join(ROOT, "dist", "arena-bevy-wasm")
SALIDA = os.path.join(ROOT, "evidencia", "tranche6", "wasm")
PERFIL = os.path.join(ROOT, ".t", "chrome_wasm_profile")


class Manejador(SimpleHTTPRequestHandler):
    extensions_map = {
        **SimpleHTTPRequestHandler.extensions_map,
        ".wasm": "application/wasm",
        ".js": "text/javascript",
        ".mjs": "text/javascript",
        ".ogg": "audio/ogg",
    }

    def log_message(self, format, *args):  # noqa: A002
        pass


class CDP:
    def __init__(self, ws):
        self.ws = ws
        self.siguiente_id = 0
        self.eventos = []

    def llamar(self, metodo, params=None, timeout=30.0):
        self.siguiente_id += 1
        ident = self.siguiente_id
        self.ws.send(json.dumps({"id": ident, "method": metodo, "params": params or {}}))
        fin = time.time() + timeout
        while True:
            restante = fin - time.time()
            if restante <= 0:
                raise TimeoutError(f"Sin respuesta a {metodo}")
            mensaje = json.loads(self.ws.recv(timeout=restante))
            if mensaje.get("id") == ident:
                if "error" in mensaje:
                    raise RuntimeError(f"{metodo}: {mensaje['error']}")
                return mensaje.get("result", {})
            self.eventos.append(mensaje)

    def bombear(self, segundos):
        fin = time.time() + segundos
        while True:
            restante = fin - time.time()
            if restante <= 0:
                break
            try:
                self.eventos.append(json.loads(self.ws.recv(timeout=restante)))
            except TimeoutError:
                break

    def evaluar(self, expresion, timeout=30.0):
        resultado = self.llamar(
            "Runtime.evaluate",
            {"expression": expresion, "returnByValue": True, "awaitPromise": True},
            timeout=timeout,
        )
        if "exceptionDetails" in resultado:
            raise RuntimeError(f"Excepción JS: {resultado['exceptionDetails']}")
        return resultado.get("result", {}).get("value")


def puerto_libre():
    with socket.socket() as s:
        s.bind(("127.0.0.1", 0))
        return s.getsockname()[1]


def buscar_navegador():
    candidato = os.environ.get("ARENA_BEVY_CHROME")
    if candidato and os.path.isfile(candidato):
        return candidato
    for ruta in (
        r"C:\Program Files\Google\Chrome\Application\chrome.exe",
        r"C:\Program Files (x86)\Google\Chrome\Application\chrome.exe",
        r"C:\Program Files (x86)\Microsoft\Edge\Application\msedge.exe",
        r"C:\Program Files\Microsoft\Edge\Application\msedge.exe",
    ):
        if os.path.isfile(ruta):
            return ruta
    return shutil.which("chrome") or shutil.which("msedge")


def texto_consola(evento):
    """Extrae texto legible de los argumentos de un evento console.* de CDP."""
    partes = []
    for arg in evento.get("args", []):
        if "value" in arg:
            valor = arg["value"]
            partes.append(valor if isinstance(valor, str) else json.dumps(valor, ensure_ascii=False))
        elif "description" in arg:
            partes.append(arg["description"])
    return re.sub(r"\x1b\[[0-9;]*[A-Za-z]", "", " ".join(partes)).strip()


def analizar_eventos(eventos):
    errores = []
    avisos = []
    logs = []
    fps = []
    for evento in eventos:
        metodo = evento.get("method")
        params = evento.get("params", {})
        if metodo == "Runtime.exceptionThrown":
            detalle = params.get("exceptionDetails", {})
            excepcion = detalle.get("exception", {})
            errores.append(
                excepcion.get("description") or detalle.get("text") or "Excepción JS sin detalle"
            )
        elif metodo == "Log.entryAdded":
            entrada = params.get("entry", {})
            texto = f"{entrada.get('text', '')} ({entrada.get('url', '')})".strip()
            if entrada.get("level") == "error":
                errores.append(texto)
            elif entrada.get("level") == "warning":
                avisos.append(texto)
        elif metodo == "Runtime.consoleAPICalled":
            tipo = params.get("type")
            texto = texto_consola(params)
            if not texto:
                continue
            logs.append({"tipo": tipo, "texto": texto[:1000]})
            if tipo == "error":
                errores.append(texto)
            elif tipo in ("warning", "warn"):
                avisos.append(texto)
            m = ev3.RE_FPS.search(texto)
            if m:
                fps.append({
                    "fps": float(m.group(1)), "estado": m.group(2), "oleada": int(m.group(3)),
                    "enemigos": int(m.group(4)), "pico": int(m.group(5)),
                    "vida": int(m.group(6)), "puntos": int(m.group(7)),
                    "record": int(m.group(8)), "particulas": int(m.group(9)),
                })
    return errores, avisos, logs, fps


def stats_fps(registros, estado):
    valores = [r["fps"] for r in registros if r["estado"] == estado]
    if not valores:
        return None
    return {
        "muestras": len(valores), "min": round(min(valores), 1),
        "max": round(max(valores), 1), "media": round(sum(valores) / len(valores), 1),
    }


def main():
    if not os.path.isfile(os.path.join(SITIO, "index.html")):
        print("No existe el sitio Wasm:", SITIO, "-> ejecuta antes: python tools/empaquetar_wasm.py")
        return 1
    navegador = buscar_navegador()
    if not navegador:
        print("No se encontró Chrome ni Edge; define ARENA_BEVY_CHROME.")
        return 1
    os.makedirs(SALIDA, exist_ok=True)
    for nombre in os.listdir(SALIDA):
        ruta = os.path.join(SALIDA, nombre)
        if os.path.isfile(ruta) and (
            nombre.startswith(("0", "wasm_"))
            or nombre in ("resumen.json", "navegador.log")
        ):
            os.remove(ruta)
    if os.path.isdir(PERFIL):
        shutil.rmtree(PERFIL, ignore_errors=True)
    os.makedirs(PERFIL)
    inicio = time.time()
    manejador = functools.partial(Manejador, directory=SITIO)
    servidor = ThreadingHTTPServer(("127.0.0.1", 0), manejador)
    servidor.daemon_threads = True
    hilo = threading.Thread(target=servidor.serve_forever, daemon=True)
    hilo.start()
    url = f"http://127.0.0.1:{servidor.server_address[1]}/index.html"
    puerto_cdp = puerto_libre()
    entorno = dict(os.environ)
    for clave in ("HTTP_PROXY", "HTTPS_PROXY", "ALL_PROXY", "http_proxy", "https_proxy", "all_proxy"):
        entorno.pop(clave, None)
    entorno["NO_PROXY"] = entorno["no_proxy"] = "127.0.0.1,localhost"
    archivo_log = os.path.join(SALIDA, "navegador.log")
    log = open(archivo_log, "wb")
    args = [
        navegador,
        "--headless=new",
        f"--remote-debugging-port={puerto_cdp}",
        f"--user-data-dir={PERFIL}",
        "--no-first-run",
        "--no-default-browser-check",
        "--disable-search-engine-choice-screen",
        "--disable-background-networking",
        "--window-size=1280,800",
        "--autoplay-policy=no-user-gesture-required",
        "--enable-webgl",
        "--ignore-gpu-blocklist",
        "--enable-unsafe-swiftshader",
        "--use-angle=swiftshader",
        "about:blank",
    ]
    proc = subprocess.Popen(args, env=entorno, stdout=log, stderr=subprocess.STDOUT)
    cdp = None
    resumen = {
        "sitio": SITIO,
        "url": url,
        "navegador": navegador,
        "modo": "headless=new, WebGL2 por SwiftShader (software)",
        "entrada": "DevTools Protocol (Input.dispatchKeyEvent / dispatchMouseEvent)",
        "inicio": time.strftime("%Y-%m-%dT%H:%M:%S%z"),
    }
    capturas = []
    frames_gif = []
    estados = []
    try:
        datos_version = None
        fin = time.time() + 30
        while time.time() < fin:
            try:
                with urllib.request.urlopen(
                    f"http://127.0.0.1:{puerto_cdp}/json/version", timeout=1
                ) as r:
                    datos_version = json.load(r)
                    break
            except Exception:
                time.sleep(0.2)
        if not datos_version:
            raise RuntimeError("El navegador no abrió DevTools Protocol")
        resumen["navegador_version"] = datos_version.get("Browser")
        resumen["user_agent"] = datos_version.get("User-Agent")
        with urllib.request.urlopen(
            f"http://127.0.0.1:{puerto_cdp}/json/list", timeout=5
        ) as r:
            objetivos = json.load(r)
        pagina = next((o for o in objetivos if o.get("type") == "page"), None)
        if not pagina:
            raise RuntimeError("No hay una pestaña de página en el navegador")
        with connect(pagina["webSocketDebuggerUrl"], max_size=20_000_000) as ws:
            cdp = CDP(ws)
            cdp.llamar("Page.enable")
            cdp.llamar("Runtime.enable")
            cdp.llamar("Log.enable")
            cdp.llamar(
                "Emulation.setDeviceMetricsOverride",
                {"width": 1280, "height": 800, "deviceScaleFactor": 1, "mobile": False},
            )
            cdp.llamar("Page.navigate", {"url": url})

            def estado_pagina():
                return cdp.evaluar(
                    "(() => { const c = document.querySelector('canvas');"
                    " const r = c ? c.getBoundingClientRect() : null;"
                    " return { listo: window.__ARENA_BEVY_WASM ?? null,"
                    " titulo: document.title, url: location.href,"
                    " canvas: c && r ? { ancho: c.width, alto: c.height,"
                    " x: r.x, y: r.y, w: r.width, h: r.height } : null }; })()"
                )

            # Esperar a que wasm-bindgen resuelva init() y aparezca el canvas.
            fin = time.time() + 120
            estado = None
            while time.time() < fin:
                estado = estado_pagina()
                if estado and estado.get("listo") and estado.get("canvas"):
                    break
                if estado and isinstance(estado.get("listo"), dict) and estado["listo"].get("error"):
                    raise RuntimeError("Fallo de inicialización Wasm: " + estado["listo"]["error"])
                cdp.bombear(0.5)
            else:
                raise RuntimeError(f"El juego Wasm no quedó listo a tiempo; estado: {estado}")
            resumen["estado_inicial"] = estado
            cdp.bombear(2.5)

            def capturar(nombre, recortar=True):
                datos = cdp.llamar("Page.captureScreenshot", {"format": "png"})
                img = Image.open(io.BytesIO(base64.b64decode(datos["data"]))).convert("RGB")
                if recortar:
                    c = estado_pagina().get("canvas")
                    if c:
                        img = img.crop((
                            round(c["x"]), round(c["y"]),
                            round(c["x"] + c["w"]), round(c["y"] + c["h"]),
                        ))
                img.save(os.path.join(SALIDA, nombre), optimize=True)
                capturas.append(nombre)
                return img

            def tecla(key, code, vk, texto=None, mantener=0.08):
                params = {
                    "type": "keyDown", "key": key, "code": code,
                    "windowsVirtualKeyCode": vk, "nativeVirtualKeyCode": vk,
                }
                if texto is not None:
                    params["text"] = texto
                cdp.llamar("Input.dispatchKeyEvent", params)
                time.sleep(mantener)
                cdp.llamar(
                    "Input.dispatchKeyEvent",
                    {
                        "type": "keyUp", "key": key, "code": code,
                        "windowsVirtualKeyCode": vk, "nativeVirtualKeyCode": vk,
                    },
                )

            # Enfocar el canvas lejos de los botones del menú.
            c = estado_pagina()["canvas"]
            x, y = round(c["x"] + 24), round(c["y"] + 24)
            cdp.llamar("Input.dispatchMouseEvent", {"type": "mouseMoved", "x": x, "y": y})
            cdp.llamar(
                "Input.dispatchMouseEvent",
                {"type": "mousePressed", "x": x, "y": y, "button": "left", "clickCount": 1},
            )
            cdp.llamar(
                "Input.dispatchMouseEvent",
                {"type": "mouseReleased", "x": x, "y": y, "button": "left", "clickCount": 1},
            )
            time.sleep(0.4)
            capturar("01_menu_wasm.png")
            estados.append({"paso": "menu", **estado_pagina()})

            # Enter -> partida 2D.
            tecla("Enter", "Enter", 13, "\r")
            cdp.bombear(2.2)
            capturar("02_partida_2d_wasm.png")
            estados.append({"paso": "2d", **estado_pagina()})

            # Esc -> pausa, luego M -> menú.
            tecla("Escape", "Escape", 27)
            cdp.bombear(0.8)
            capturar("03_pausa_wasm.png")
            estados.append({"paso": "pausa", **estado_pagina()})
            tecla("m", "KeyM", 77, "m")
            cdp.bombear(0.9)
            estados.append({"paso": "menu_tras_2d", **estado_pagina()})

            # 3 -> arena 3D jugable.
            tecla("3", "Digit3", 51, "3")
            cdp.bombear(1.5)
            img_3d_inicio = capturar("04_arena3d_wasm.png")
            estados.append({"paso": "3d", **estado_pagina()})

            # En SwiftShader (4-6 FPS) cada captura y cada segundo real cuentan:
            # se mueve y dispara una ráfaga corta y se pausa inmediatamente.
            teclas = (
                ("w", "KeyW", 87, "w"),
                ("d", "KeyD", 68, "d"),
                (" ", "Space", 32, " "),
            )
            for key, code, vk, texto in teclas:
                cdp.llamar(
                    "Input.dispatchKeyEvent",
                    {
                        "type": "keyDown", "key": key, "code": code,
                        "windowsVirtualKeyCode": vk, "nativeVirtualKeyCode": vk, "text": texto,
                    },
                )
            cdp.bombear(0.6)
            for key, code, vk, _ in teclas:
                cdp.llamar(
                    "Input.dispatchKeyEvent",
                    {
                        "type": "keyUp", "key": key, "code": code,
                        "windowsVirtualKeyCode": vk, "nativeVirtualKeyCode": vk,
                    },
                )
            cdp.bombear(0.15)
            img_3d_combate = capturar("05_combate_3d_wasm.png")
            estados.append({"paso": "3d_combate", **estado_pagina()})
            frames_gif.extend(
                img.resize((640, 360)) for img in (img_3d_inicio, img_3d_combate)
            )

            # Esc -> pausa 3D; M -> menú.
            tecla("Escape", "Escape", 27)
            cdp.bombear(1.5)
            capturar("06_pausa3d_wasm.png")
            estados.append({"paso": "pausa3d", **estado_pagina()})
            tecla("m", "KeyM", 77, "m")
            cdp.bombear(1.5)
            capturar("07_menu_final_wasm.png")
            estados.append({"paso": "menu_final", **estado_pagina()})
            cdp.llamar("Browser.close", timeout=5)
    except Exception as e:
        resumen["error"] = str(e)
    finally:
        try:
            if proc.poll() is None:
                proc.terminate()
                proc.wait(timeout=8)
        except Exception:
            pass
        servidor.shutdown()
        servidor.server_close()
        log.close()

    errores, avisos, logs, fps = analizar_eventos(cdp.eventos if cdp else [])
    resumen["estados"] = estados
    resumen["capturas"] = capturas
    resumen["errores_consola"] = errores
    resumen["avisos_consola"] = avisos
    resumen["fps_por_estado"] = {
        estado: stats_fps(fps, estado)
        for estado in ("menu", "jugando", "pausa", "escena3d", "pausa3d")
    }
    resumen["enemigos_max_3d"] = max(
        (r["enemigos"] for r in fps if r["estado"] == "escena3d"), default=0
    )
    resumen["puntos_max_3d"] = max(
        (r["puntos"] for r in fps if r["estado"] == "escena3d"), default=0
    )
    resumen["fps_muestras"] = fps
    indice_pausa3d = max(
        (i for i, r in enumerate(fps) if r["estado"] == "pausa3d"), default=-1
    )
    resumen["pausa3d_en_logs"] = indice_pausa3d >= 0
    resumen["menu_tras_pausa3d_en_logs"] = any(
        r["estado"] == "menu" for r in fps[indice_pausa3d + 1 :]
    ) if indice_pausa3d >= 0 else False
    resumen["consola_mensajes"] = logs
    resumen["wasm"] = {}
    for ruta in ("arena_bevy.js", "arena_bevy_bg.wasm", "index.html"):
        p = os.path.join(SITIO, ruta)
        if os.path.isfile(p):
            h = hashlib.sha256()
            with open(p, "rb") as f:
                for bloque in iter(lambda: f.read(1024 * 1024), b""):
                    h.update(bloque)
            resumen["wasm"][ruta] = {"bytes": os.path.getsize(p), "sha256": h.hexdigest()}
    if frames_gif:
        frames_gif[0].save(
            os.path.join(SALIDA, "wasm_escena3d.gif"), save_all=True,
            append_images=frames_gif[1:], duration=320, loop=0, optimize=True,
        )
    resumen["gif_escena3d"] = os.path.exists(os.path.join(SALIDA, "wasm_escena3d.gif"))
    resumen["duracion_total_s"] = round(time.time() - inicio, 1)

    # Ver el contenido del menú y de la escena 3D no es trivial desde el DOM
    # (Bevy dibuja todo en WebGL); las capturas quedan para revisión visual.
    # Alertamos si hubo errores de JavaScript/red, si no hubo escena 3D o si el
    # GIF salió vacío.
    if "error" not in resumen:
        pasos = {e.get("paso") for e in estados}
        if errores:
            resumen["error"] = f"La consola del navegador contiene {len(errores)} error(es)"
        elif not {
            "menu", "2d", "pausa", "3d", "3d_combate", "pausa3d", "menu_final"
        } <= pasos:
            resumen["error"] = "No se completaron todos los estados esperados"
        elif not resumen.get("gif_escena3d"):
            resumen["error"] = "No se generó el GIF de la escena 3D"
        elif not resumen.get("pausa3d_en_logs"):
            resumen["error"] = "No se observó el estado de pausa 3D en los logs del juego"
        elif not resumen.get("menu_tras_pausa3d_en_logs"):
            resumen["error"] = "No se observó el menú después de la pausa 3D"
        elif resumen.get("enemigos_max_3d", 0) < 1:
            resumen["error"] = "No se observaron enemigos en la arena 3D"
    with open(os.path.join(SALIDA, "resumen.json"), "w", encoding="utf-8") as f:
        json.dump(resumen, f, ensure_ascii=False, indent=2)
    claves = (
        "error", "navegador_version", "modo", "duracion_total_s", "estados",
        "fps_por_estado", "enemigos_max_3d", "puntos_max_3d", "pausa3d_en_logs",
        "menu_tras_pausa3d_en_logs", "gif_escena3d", "capturas", "errores_consola",
        "avisos_consola", "wasm",
    )
    print(json.dumps({k: resumen.get(k) for k in claves}, ensure_ascii=False, indent=2))
    return 0 if "error" not in resumen else 1


if __name__ == "__main__":
    sys.exit(main())
