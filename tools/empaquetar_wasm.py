"""Empaqueta Arena Bevy para WebAssembly (sitio estático en dist/arena-bevy-wasm).

Requisitos:
  1. Target de Rust: rustup target add wasm32-unknown-unknown
  2. Compilar:  cargo build --release --target wasm32-unknown-unknown
  3. CLI wasm-bindgen exactamente de la versión que usa Cargo.lock (0.2.131).
     Se busca en WASM_BINDGEN_CLI, en PATH y en .t/tools/wasm-bindgen/... para
     las dependencias locales de este proyecto.

El script ejecuta wasm-bindgen con --target web y copia wasm/index.html,
los assets del juego y el resultado a dist/arena-bevy-wasm/.

Uso (desde la raíz):
    python tools/empaquetar_wasm.py
"""
from __future__ import annotations

import glob
import hashlib
import json
import os
import re
import shutil
import subprocess
import sys
import time

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
ORIGEN_WASM = os.path.join(
    ROOT, "target", "wasm32-unknown-unknown", "release", "arena-bevy.wasm"
)
ORIGEN_ASSETS = os.path.join(ROOT, "assets")
PLANTILLA = os.path.join(ROOT, "wasm", "index.html")
DIST = os.path.join(ROOT, "dist")
DESTINO = os.path.join(DIST, "arena-bevy-wasm")
NOMBRE_JS = "arena_bevy"


def buscar_wasm_bindgen():
    candidato = os.environ.get("WASM_BINDGEN_CLI")
    if candidato and os.path.isfile(candidato):
        return candidato
    en_path = shutil.which("wasm-bindgen")
    if en_path:
        return en_path
    locales = glob.glob(
        os.path.join(ROOT, ".t", "tools", "wasm-bindgen", "*", "wasm-bindgen.exe")
    )
    if locales:
        return sorted(locales)[-1]
    return None


def version_lock():
    with open(os.path.join(ROOT, "Cargo.lock"), encoding="utf-8") as f:
        texto = f.read()
    m = re.search(r'name = "wasm-bindgen"\nversion = "([^"]+)"', texto)
    return m.group(1) if m else None


def sha256_archivo(ruta):
    h = hashlib.sha256()
    with open(ruta, "rb") as f:
        for bloque in iter(lambda: f.read(1024 * 1024), b""):
            h.update(bloque)
    return h.hexdigest()


def tamano_legible(n):
    return f"{n / (1024 * 1024):.2f} MiB"


def copiar_assets():
    for dirpath, dirnames, filenames in os.walk(ORIGEN_ASSETS):
        dirnames[:] = [d for d in dirnames if not d.startswith(".tmp_")]
        relativo = os.path.relpath(dirpath, ORIGEN_ASSETS)
        destino_dir = os.path.join(DESTINO, "assets", relativo) if relativo != "." else os.path.join(
            DESTINO, "assets"
        )
        os.makedirs(destino_dir, exist_ok=True)
        for nombre in sorted(filenames):
            if nombre.startswith(".tmp_"):
                continue
            shutil.copy2(os.path.join(dirpath, nombre), os.path.join(destino_dir, nombre))


def main():
    if not os.path.isfile(ORIGEN_WASM):
        print(
            "No existe",
            ORIGEN_WASM,
            "-> ejecuta antes: cargo build --release --target wasm32-unknown-unknown",
        )
        return 1
    wasm_bindgen = buscar_wasm_bindgen()
    if not wasm_bindgen:
        print("No se encontró wasm-bindgen; define WASM_BINDGEN_CLI o ponlo en PATH.")
        return 1
    version = subprocess.run(
        [wasm_bindgen, "--version"], capture_output=True, text=True, check=False
    )
    if version.returncode != 0:
        print("wasm-bindgen no funciona:", version.stderr or version.stdout)
        return 1
    version_instalada = version.stdout.strip().split()[-1]
    esperada = version_lock()
    if esperada and version_instalada != esperada:
        print(
            f"wasm-bindgen {version_instalada} no coincide con Cargo.lock ({esperada})."
        )
        return 1
    inicio = time.time()
    os.makedirs(DIST, exist_ok=True)
    if os.path.isdir(DESTINO):
        shutil.rmtree(DESTINO)
    os.makedirs(DESTINO)
    orden = [
        wasm_bindgen,
        "--target", "web",
        "--out-dir", DESTINO,
        "--out-name", NOMBRE_JS,
        "--no-typescript",
        ORIGEN_WASM,
    ]
    resultado = subprocess.run(orden, capture_output=True, text=True, check=False)
    if resultado.returncode != 0:
        print("wasm-bindgen falló:\n", resultado.stdout, resultado.stderr)
        return resultado.returncode or 1
    shutil.copy2(PLANTILLA, os.path.join(DESTINO, "index.html"))
    copiar_assets()
    archivos = []
    for dirpath, _, filenames in os.walk(DESTINO):
        for nombre in sorted(filenames):
            ruta = os.path.join(dirpath, nombre)
            archivos.append({
                "ruta": os.path.relpath(ruta, DESTINO).replace(os.sep, "/"),
                "bytes": os.path.getsize(ruta),
                "sha256": sha256_archivo(ruta),
            })
    archivos.sort(key=lambda a: a["ruta"])
    resumen = {
        "wasm_bindgen": wasm_bindgen,
        "wasm_bindgen_version": version_instalada,
        "wasm_original_bytes": os.path.getsize(ORIGEN_WASM),
        "carpeta": DESTINO,
        "archivos": archivos,
        "duracion_s": round(time.time() - inicio, 2),
    }
    with open(os.path.join(DIST, "empaquetado_wasm.json"), "w", encoding="utf-8") as f:
        json.dump(resumen, f, ensure_ascii=False, indent=2)
    print("Sitio Wasm:", DESTINO)
    for a in archivos:
        print(f"  {a['ruta']}: {tamano_legible(a['bytes'])}")
    print(f"wasm sin procesar: {tamano_legible(resumen['wasm_original_bytes'])}")
    print("Para probarlo: python -m http.server 8000 --directory dist/arena-bevy-wasm")
    return 0


if __name__ == "__main__":
    sys.exit(main())
