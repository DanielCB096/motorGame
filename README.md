# Arena Bevy — motor de videojuegos en Rust + Bevy

Motor de videojuegos en **Rust con Bevy** (2D y 3D, empezando por 2D).
Juego de prueba: **arena de disparos vista cenital**. Se trabaja por tranches jugables;
cada tranche se cierra con evidencia y no se pasa al siguiente sin indicación de Dani.

Plan completo en [`PLAN.md`](PLAN.md).

> **¿Vas a continuar en otro equipo?** Sigue la guía paso a paso de [`INSTRUCCIONES.md`](INSTRUCCIONES.md): requisitos, instalación de Rust y Build Tools, clonar, `cargo run`, reproducir la evidencia y problemas comunes.

## Estado

| Tranche | Estado |
| --- | --- |
| **1 · Base** (ventana, loop, input teclado/mando, sprite que se mueve sin salir de la ventana) | **Implementado y medido** el 28-dic-2026 — evidencia en [`evidencia/tranche1/RESULTADOS.md`](evidencia/tranche1/RESULTADOS.md) |
| **2 · Núcleo 2D** (cámara cenital, arena con límites, jugador, enemigos que persiguen, proyectiles, colisiones círculo-círculo, vida/daño, oleadas crecientes y HUD) | **Implementado y medido** el 28-dic-2026 — evidencia en [`evidencia/tranche2/RESULTADOS.md`](evidencia/tranche2/RESULTADOS.md). Pendiente de visto bueno de Dani para pasar al tranche 3 |
| 3 · Juego de prueba cerrado | Pendiente (menú, pausa, game over con reinicio, audio, partículas, guardado de récord) |
| 4 · Herramientas y datos | Pendiente (oleadas/enemigos desde archivo, sprites con nombres claros) |
| 5 · 3D y empaque | Pendiente (escena 3D mínima, build release Windows, prueba Wasm) |

## Versiones fijadas

- **Rust:** 1.101.0 (`stable-x86_64-pc-windows-msvc`), instalado con rustup 1.29.4.
- **Bevy:** 0.20.1 (última estable al 28-dic-2026, publicada el 28-oct-2026; MSRV 1.97.1). Se dejan las **features por defecto** (`2d`, `3d`, `ui`, `audio`) para no reconfigurar el motor a mitad de camino; incluye `bevy_gilrs` para mando. No actualizar de versión hasta terminar un tranche.
- **Compilador MSVC:** Visual Studio Build Tools 2026 (MSVC 14.51) + Windows SDK 10.0.26100.0.
- `Cargo.toml` y `Cargo.lock` **no cambiaron** en el tranche 2: siguen las mismas 576 dependencias fijadas.
- La evidencia del tranche 2 se generó en otro PC Windows (Ryzen 7 5700X + RTX 4060) que no tenía el workload C++ de Visual Studio; allí se compiló con el objetivo `x86_64-pc-windows-gnu` de Rust 1.101.0. El proyecto sigue siendo el mismo y en la PC de Dani se compila con MSVC como siempre. Detalles en [`evidencia/tranche2/RESULTADOS.md`](evidencia/tranche2/RESULTADOS.md).

## Continuar en otro equipo (Windows)

1. **Instalar Rust** con rustup:
   ```powershell
   # Opción A: winget
   winget install Rustlang.Rustup
   # Opción B: instalador oficial
   # descargar https://win.rustup.rs/x86_64 y ejecutar:
   #   rustup-init.exe -y --default-toolchain stable-x86_64-pc-windows-msvc --profile default
   rustc --version   # debe ser >= 1.97.1 (probado con 1.101.0)
   cargo --version
   ```
2. **Visual Studio Build Tools** con la carga «Desktop development with C++» (MSVC + Windows SDK). Comprobar que existe `link.exe` en `...\BuildTools\VC\Tools\MSVC\<versión>\bin\Hostx64\x64\`.
3. **Clonar y ejecutar:**
   ```powershell
   git clone https://github.com/DanielCB096/motorGame.git
   cd motorGame
   cargo run
   ```
   La primera vez descarga los crates (~80 s) y compila Bevy en frío: **10 min 35 s** medidos en la PC de Dani (i5-13420H, 8 GB RAM, 12 hilos). Después, un cambio en `src/main.rs` tardó **2 min 15 s** (casi todo es el enlazado de MSVC del binario debug de 169 MB).
   - `cargo run` define `CARGO_MANIFEST_DIR`, y Bevy resuelve `assets/` con esa variable.
   - Si ejecutas `target\debug\arena-bevy.exe` directamente, Bevy busca `assets/` junto al `.exe`: copia la carpeta `assets\` al lado del ejecutable o define `BEVY_ASSET_ROOT=C:\ruta\al\proyecto`. El script de evidencia define `CARGO_MANIFEST_DIR` al lanzarlo.

   Tiempos de compilación del tranche 2 en el otro PC Windows (GNU, Ryzen 7 5700X): ver la tabla de [`evidencia/tranche2/RESULTADOS.md`](evidencia/tranche2/RESULTADOS.md). No son comparables 1:1 con los de MSVC de la PC de Dani.

## Controles y reglas (tranche 2)

- **Mover:** `W A S D` o flechas; stick izquierdo o cruceta del mando. Velocidad 320 px/s (diagonal normalizada).
- **Apuntar con ratón:** la nave mira al cursor. Mantener el **clic izquierdo** dispara hacia el cursor.
- **Disparo asistido:** mantener **Espacio** apunta y dispara automáticamente al enemigo más cercano (es lo que usa la evidencia). En mando: botón **Sur (A/Cruz)** o **gatillo derecho (RT)** para disparo asistido; **stick derecho** apunta y dispara en esa dirección; **stick izquierdo/cruceta** mueve.
- **Vida y daño:** 100 de vida. Cada contacto enemigo hace 10 de daño y deja 0,85 s de invulnerabilidad (la nave parpadea). Al llegar a 0 aparece el overlay **DERROTA** con oleada y puntaje; todavía no hay reinicio (tranche 3).
- **Disparo:** 10 disparos/s como máximo, proyectil rápido con colisión por barrido (evita que atraviese enemigos entre fotogramas). 10 puntos por baja y bonus de 50 × número de oleada al superarla.
- **Oleadas crecientes:** la oleada `n` tiene `20 + 15 × (n − 1)` enemigos (20, 35, 50, 65, 80, 95, 110, …), con un máximo de 240 activos a la vez. Los enemigos nacen repartidos por el perímetro, persiguen al jugador y ganan velocidad con la oleada. La **oleada 7 tiene 110 enemigos**.
- **Arena:** cámara cenital fija de 1280×720 lógicos; el jugador está limitado por su radio de colisión (18 px) al área jugable. Los enemigos nacen dentro del margen del perímetro y los proyectiles se eliminan al salir.
- **HUD:** vida, oleada con enemigos restantes (vivos + por aparecer) y puntaje. El título de la ventana muestra `Oleada`/`Enemigos activos`/FPS (`Arena Bevy · Tranche 2 · O7 E110 · 60 FPS`); en consola se escribe `FPS: …` cada segundo con oleada, enemigos activos, pico, vida y puntos.

La base del tranche 1 (ventana, loop, límites y FPS) sigue funcionando dentro de este juego.

## Estructura

```
motorGame/
├── Cargo.toml        # dependencia bevy = "0.20.1" (sin cambios en tranche 2)
├── Cargo.lock
├── assets/
│   └── sprite.png    # navecilla dorada 64×64 (pixel art generado con PIL)
├── src/
│   └── main.rs       # tranche 2 completo: arena, cámara, ECS, oleadas, colisiones, HUD y pruebas unitarias
├── tools/
│   ├── evidencia_tranche1.py   # evidencia histórica del tranche 1
│   └── evidencia_tranche2.py   # evidencia automática del tranche 2 (--rapido, --derrota)
├── evidencia/
│   ├── tranche1/               # RESULTADOS.md, capturas, GIF, logs
│   └── tranche2/               # RESULTADOS.md, capturas 01..07, GIFs, logs, resúmenes JSON
├── PLAN.md           # plan por tranches y riesgos
├── README.md
└── INSTRUCCIONES.md
```

## Evidencia del tranche 2 (resumen)

Todo en [`evidencia/tranche2/RESULTADOS.md`](evidencia/tranche2/RESULTADOS.md) y sus archivos adjuntos:

- **Partida automatizada completa** (`python tools/evidencia_tranche2.py`): oleadas 1 → 7 con entrada inyectada a la ventana (teclado/mouse por mensajes Win32) y capturas de la ventana con `PrintWindow`. Cada frame sale de la ventana real del juego, aunque otra aplicación tenga el foco.
- **Hito medido:** en la oleada 7 se suelta el disparo y se espera a que terminen de aparecer: **110 enemigos activos simultáneos**, con captura [`05_oleada7_100_o_mas_enemigos.png`](evidencia/tranche2/05_oleada7_100_o_mas_enemigos.png), HUD `OLEADA 7 | ENEMIGOS 110` y línea de consola `HITO: 100 enemigos activos simultaneos en la oleada 7`.
- **FPS:** 61 muestras en la pasada final: mín. 17,8 (arranque), máx. 61,8, **media 58,9**, con VSync y build debug. El juego registra además `pico=110` en la oleada 7.
- **Apuntado manual:** [`06_apuntado_manual_raton.png`](evidencia/tranche2/06_apuntado_manual_raton.png) muestra la nave girada a la derecha y disparando balas tras mantener el clic izquierdo; [`combate.gif`](evidencia/tranche2/combate.gif) y [`oleada7.gif`](evidencia/tranche2/oleada7.gif) muestran el movimiento y la oleada 7.
- **Derrota:** `python tools/evidencia_tranche2.py --derrota` deja [`07_derrota.png`](evidencia/tranche2/07_derrota.png) y [`consola_derrota.log`](evidencia/tranche2/consola_derrota.log) (cierre limpio, sin errores).
- **Consola:** 0 `ERROR` y 0 `WARN` en la pasada final; cierre con `WM_CLOSE` y código de salida 0.
- **Pruebas:** 4 pruebas unitarias en verde (`cargo test`), `cargo fmt --check` y `cargo clippy --all-targets` sin advertencias.
- **Compilación:** tiempos frío/caliente de esta máquina en [`evidencia/tranche2/RESULTADOS.md`](evidencia/tranche2/RESULTADOS.md), logs [`compilacion_fria.log`](evidencia/tranche2/compilacion_fria.log) y [`compilacion_caliente.log`](evidencia/tranche2/compilacion_caliente.log).

**Reproducir la evidencia del tranche 2:**

```powershell
python -m pip install pillow    # solo la primera vez
cargo build
python tools/evidencia_tranche2.py            # partida completa + capturas + GIFs
python tools/evidencia_tranche2.py --derrota  # prueba aparte de la pantalla de derrota
cargo test
```

> La evidencia del **tranche 1** es histórica: corresponde al commit `8c93745` (antes de sustituir `main.rs` por el juego del tranche 2). Para reproducirla hay que usar ese commit; con el código actual el script válido es `tools/evidencia_tranche2.py`.

## Evidencia del tranche 1 (histórica)

Todo en [`evidencia/tranche1/`](evidencia/tranche1/RESULTADOS.md):

- **Capturas:** `01_inicio.png` … `07_flecha_abajo.png` y `movimiento.gif`.
- **Compilación en frío:** 636,7 s (10 min 35 s), 0 warnings, 0 errores. `cargo fetch`: 79,4 s.
- **Compilación en caliente:** 136,3 s (2 min 15 s), con MSVC en la PC de Dani.
- **FPS:** 16 muestras, media 64,4 (mín. 36,7 en arranque, máx. 80,6), build debug con VSync.
- **Entrada:** WASD y flechas verificados con teclado real (`keybd_event`), topes medidos; mando implementado sin probar con mando físico.

## Ideas para después del tranche 2

- El enlazado en caliente tardaba ~2 min en la PC de Dani por el binario debug de 169 MB; se puede probar `rust-lld`, `split-debuginfo` o perfiles de optimización para dependencias, midiendo antes/después.
- Hacer que el `.exe` encuentre `assets/` también al lanzarlo a pelo (copiar assets o configurar `AssetPlugin`/`BEVY_ASSET_ROOT`), y más adelante empaquetar assets embebidos para release.
- Tranche 3: menú, pausa, game over con reinicio, audio, partículas al morir enemigos y récord guardado en archivo.

## Notas de la PC de Dani (referencia de rendimiento del tranche 1)

- CPU: Intel Core i5-13420H (8 núcleos / 12 hilos)
- RAM: 8 GB
- GPU: Intel UHD Graphics (driver 32.0.101.7088)
- Windows 11, Visual Studio Build Tools 2026
