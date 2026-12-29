"""Empaqueta Arena Bevy para Windows a partir del build release.

Requisitos:
    cargo build --release

Genera (fuera de Git, en dist/):
    dist/arena-bevy-windows/arena-bevy.exe
    dist/arena-bevy-windows/assets/...
    dist/arena-bevy-windows/LEEME.txt
    dist/arena-bevy-windows/SHA256SUMS.txt
    dist/arena-bevy-windows.zip

El .exe debe encontrar la carpeta assets/ junto a él; el juego ya la busca
así (no necesita CARGO_MANIFEST_DIR ni variables de entorno).

Uso (desde la raíz):
    python tools/empaquetar_windows.py
"""
from __future__ import annotations

import hashlib
import json
import os
import shutil
import sys
import time
import zipfile

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
ORIGEN_EXE = os.path.join(ROOT, "target", "release", "arena-bevy.exe")
ORIGEN_ASSETS = os.path.join(ROOT, "assets")
DIST = os.path.join(ROOT, "dist")
NOMBRE = "arena-bevy-windows"
DESTINO = os.path.join(DIST, NOMBRE)
ZIP = os.path.join(DIST, NOMBRE + ".zip")

LEEME = """ARENA BEVY - Tranches 1 a 10 (Windows x64, build release)

Ejecuta arena-bevy.exe. Deja la carpeta assets junto al ejecutable.

Contenido:
  - Arena 2D y arena 3D jugables, ambas por oleadas. En las dos: WASD/flechas
    para mover, raton o stick derecho para apuntar, clic izquierdo / Espacio /
    Sur o RT para disparar, y Esc/P/Start para pausar.
  - Menu principal con botones JUGAR (2D) y ARENA 3D (o Enter/Espacio y tecla 3).
    En la arena 3D la camara es cenital inclinada y fija; se juega en el plano XZ
    con la misma mecanica de oleadas, vidas, puntos, pausa y derrota.
  - Mini juego de plataformas de un nivel con la tecla P del menu: A/D o flechas
    para moverse, Espacio/W/Arriba para saltar. Hay 6 bloques, 5 monedas y una
    meta visible. Caer fuera del nivel reaparece en el inicio. Esc/P pausa,
    M vuelve al menu desde la pausa y R/Enter reintenta en la pantalla de fin.
  - Mini juego de plataformas 3D con la tecla 4 del menu: WASD/flechas mueven
    por el plano XZ y Espacio salta. Usa camara fija inclinada, luces, sombras
    y cajas 3D; tambien tiene 6 bloques, 5 monedas y meta visible. El foso
    reaparece en el inicio. El jugador usa el caballero glTF CC0 Knight
    (assets/modelos/knight.glb, con su LICENCIA.md) y las animaciones Idle,
    Running_A y Jump_Idle. Si se pone usar_modelo_gltf = false en la seccion
    [plataformas_3d] del TOML, vuelve el cubo primitivo.
  - El record de arena es comun para 2D y 3D; el de plataformas es el mejor tiempo.
    Plataformas 2D y 3D tienen records separados. Se guardan en
    %LOCALAPPDATA%\\ArenaBevy\\record.json, record_plataformas.json y
    record_plataformas_3d.json (o junto al ejecutable si no hay LOCALAPPDATA).
    En navegador no se persisten.
  - Las oleadas, vidas, dano, velocidad, puntos, sprites y los niveles de
    plataformas se leen de assets/datos/partidas.toml; el TOML afecta tambien a
    la arena 3D. El modelo glTF se carga solo al entrar a plataformas 3D.
  - Audio: musica, disparo e impacto para la arena; salto, moneda y meta se
    comparten entre las plataformas 2D y 3D.

Mandos: mando Xbox/estandar con stick izquierdo/derecho y botones A/Sur/Start/RT
(implementado y compilado; no se ha probado con un mando fisico).

Esta carpeta se genera con: cargo build --release
y: python tools/empaquetar_windows.py
"""


def sha256_archivo(ruta):
    h = hashlib.sha256()
    with open(ruta, "rb") as f:
        for bloque in iter(lambda: f.read(1024 * 1024), b""):
            h.update(bloque)
    return h.hexdigest()


def tamano_legible(n):
    return f"{n / (1024 * 1024):.2f} MiB" if n >= 1024 * 1024 else f"{n / 1024:.1f} KiB"


def copiar_assets():
    for dirpath, dirnames, filenames in os.walk(ORIGEN_ASSETS):
        # Los directorios temporales de audio tienen ACL restringidas y no forman
        # parte del juego; se podan antes de intentar entrar en ellos.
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
    if not os.path.isfile(ORIGEN_EXE):
        print("No existe", ORIGEN_EXE, "-> ejecuta antes: cargo build --release")
        return 1
    if not os.path.isdir(ORIGEN_ASSETS):
        print("No existe la carpeta", ORIGEN_ASSETS)
        return 1
    inicio = time.time()
    os.makedirs(DIST, exist_ok=True)
    if os.path.isdir(DESTINO):
        shutil.rmtree(DESTINO)
    if os.path.exists(ZIP):
        os.remove(ZIP)
    os.makedirs(DESTINO)
    shutil.copy2(ORIGEN_EXE, os.path.join(DESTINO, "arena-bevy.exe"))
    copiar_assets()
    with open(os.path.join(DESTINO, "LEEME.txt"), "w", encoding="utf-8", newline="\r\n") as f:
        f.write(LEEME)

    archivos = []
    for dirpath, _, filenames in os.walk(DESTINO):
        for nombre in sorted(filenames):
            ruta = os.path.join(dirpath, nombre)
            archivos.append(ruta)
    archivos.sort()
    lineas = []
    entradas = []
    for ruta in archivos:
        relativo = os.path.relpath(ruta, DESTINO).replace(os.sep, "/")
        digest = sha256_archivo(ruta)
        lineas.append(f"{digest}  {relativo}")
        entradas.append({"ruta": relativo, "bytes": os.path.getsize(ruta), "sha256": digest})
    with open(os.path.join(DESTINO, "SHA256SUMS.txt"), "w", encoding="utf-8", newline="\n") as f:
        f.write("\n".join(lineas) + "\n")
    # El manifiesto de checksums también entra en el ZIP.
    archivos.append(os.path.join(DESTINO, "SHA256SUMS.txt"))
    with zipfile.ZipFile(ZIP, "w", compression=zipfile.ZIP_DEFLATED, compresslevel=9) as zf:
        for ruta in archivos:
            relativo = os.path.relpath(ruta, DIST).replace(os.sep, "/")
            zf.write(ruta, relativo)

    resumen = {
        "carpeta": DESTINO,
        "zip": ZIP,
        "exe_bytes": os.path.getsize(os.path.join(DESTINO, "arena-bevy.exe")),
        "zip_bytes": os.path.getsize(ZIP),
        "archivos": entradas,
        "duracion_s": round(time.time() - inicio, 2),
    }
    with open(os.path.join(DIST, "empaquetado_windows.json"), "w", encoding="utf-8") as f:
        json.dump(resumen, f, ensure_ascii=False, indent=2)
    print(f"Paquete: {DESTINO}")
    print(f"ZIP:     {ZIP} ({tamano_legible(resumen['zip_bytes'])})")
    print(f"EXE:     {tamano_legible(resumen['exe_bytes'])}")
    print(f"Archivos: {len(entradas)} + SHA256SUMS.txt; {resumen['duracion_s']} s")
    return 0


if __name__ == "__main__":
    sys.exit(main())
