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
| **2 · Núcleo 2D** (cámara cenital, arena, ECS de jugador/enemigos/proyectiles, colisiones, vida/daño, oleadas, HUD) | **Implementado y medido** el 28-dic-2026 — evidencia en [`evidencia/tranche2/RESULTADOS.md`](evidencia/tranche2/RESULTADOS.md) |
| **3 · Juego de prueba cerrado** (menú, pausa, derrota con reinicio, audio, partículas y récord guardado) | **Implementado y medido** el 28-dic-2026 — evidencia en [`evidencia/tranche3/RESULTADOS.md`](evidencia/tranche3/RESULTADOS.md). Pendiente de visto bueno de Dani para pasar al tranche 4 |
| 4 · Herramientas y datos | Pendiente (oleadas/enemigos desde archivo RON/TOML sin recompilar, sprites con nombres claros) |
| 5 · 3D y empaque | Pendiente (escena 3D mínima, build release Windows, prueba Wasm) |

## Versiones fijadas

- **Rust:** 1.101.0 (`stable-x86_64-pc-windows-msvc`), instalado con rustup 1.29.4.
- **Bevy:** 0.20.1 (última estable al 28-dic-2026, publicada el 28-oct-2026; MSRV 1.97.1). Se dejan las **features por defecto** (`2d`, `3d`, `ui`, `audio`) para no reconfigurar el motor a mitad de camino; incluye `bevy_gilrs` para mando. No actualizar de versión hasta terminar un tranche.
- **Compilador MSVC:** Visual Studio Build Tools 2026 (MSVC 14.51) + Windows SDK 10.0.26100.0.
- `Cargo.toml` y `Cargo.lock` **no cambiaron** en los tranches 2 y 3: siguen las mismas 576 dependencias fijadas.
- Las evidencias de los tranches 2 y 3 se generaron en otro PC Windows (Ryzen 7 5700X + RTX 4060) que no tenía el workload C++ de Visual Studio; allí se compiló con el objetivo `x86_64-pc-windows-gnu` de Rust 1.101.0. El proyecto sigue siendo el mismo y en la PC de Dani se compila con MSVC como siempre. Detalles en [`evidencia/tranche3/RESULTADOS.md`](evidencia/tranche3/RESULTADOS.md).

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

   Tiempos de compilación de los tranches 2 y 3 en el otro PC Windows (GNU): ver [`evidencia/tranche2/RESULTADOS.md`](evidencia/tranche2/RESULTADOS.md) y [`evidencia/tranche3/RESULTADOS.md`](evidencia/tranche3/RESULTADOS.md). No son comparables 1:1 con los de MSVC de la PC de Dani.

## Controles y reglas (tranche 3)

**Menú**
- `Enter` o `Espacio` (o clic en **JUGAR**; mando: `A`/Sur o `Start`) empieza una partida. El menú muestra el récord actual y los controles.

**Partida**
- **Mover:** `W A S D` o flechas; stick izquierdo o cruceta del mando. Velocidad 320 px/s (diagonal normalizada).
- **Apuntar con ratón:** la nave mira al cursor. Mantener el **clic izquierdo** dispara hacia el cursor.
- **Disparo asistido:** mantener **Espacio** apunta y dispara automáticamente al enemigo más cercano. En mando: **Sur** o **gatillo derecho (RT)** para disparo asistido; **stick derecho** apunta y dispara en esa dirección.
- **Pausa:** `Esc` o `P` (mando: `Start`). Congela la partida y muestra **REANUDAR** y **VOLVER AL MENU**; también se reanuda con `Esc`/`P` y se vuelve al menú con `M`. El botón `VOLVER AL MENU` hace lo mismo.
- **Vida y daño:** 100 de vida; cada contacto enemigo hace 10 de daño y deja 0,85 s de invulnerabilidad (la nave parpadea).
- **Derrota:** al llegar a 0 aparece **DERROTA** con oleada, puntos y récord; si se superó el récord se muestra **NUEVO RECORD**. Se reintenta con `R` o `Enter`, con el botón **REINTENTAR** (mando: `A`/Sur o `Start`) o se vuelve al menú con **VOLVER AL MENU**.
- **Audio:** música de fondo sintetizada en bucle (`musica.ogg`, 8 s) y efectos de disparo (`disparo.ogg`, 0,12 s) e impacto (`impacto.ogg`, 0,20 s). El impacto se oye también, más grave, cuando golpean al jugador. Todo el audio es original, generado por `tools/generar_audio.py` (Python + ffmpeg/libvorbis).
- **Partículas:** cada enemigo derrotado suelta 7 partículas naranjas que salen en abanico, frenan y se desvanecen en 0,5 s.
- **Oleadas:** la oleada `n` tiene `20 + 15 × (n − 1)` enemigos (20, 35, 50, 65, 80, 95, 110, …), con un máximo de 240 activos. Velocidad base `74 + 6·n` px/s. 10 puntos por baja + 50 × oleada al superarla.
- **HUD:** vida, oleada con enemigos restantes y puntos. El título de la ventana resume el estado (`MENU`, `O1 E0`, `PAUSA`, `DERROTA`) y la consola registra cada segundo FPS, estado, oleada, enemigos activos, pico, vida, puntos, récord y partículas.

**Récord**
- Se guarda en `%LOCALAPPDATA%\ArenaBevy\record.json` (si no existe `LOCALAPPDATA`, usa `APPDATA`; si tampoco, `arena_bevy_record.json` en el directorio actual).
- La variable de entorno `ARENA_BEVY_RECORD_FILE` permite redirigir el archivo (lo usan pruebas y evidencia para no tocar el récord real).
- Formato JSON versionado: `{"version":1,"record":N}`. La escritura es atómica: `.tmp` con `sync_all`, se conserva el anterior como `.bak` y se renombra; la carga valida y recurre al `.bak` si el principal está corrupto. Un archivo de versión más nueva se rechaza sin sobrescribirse y se avisa en el menú. Los detalles y pruebas están en [`evidencia/tranche3/RESULTADOS.md`](evidencia/tranche3/RESULTADOS.md).

## Estructura

```
motorGame/
├── Cargo.toml        # dependencia bevy = "0.20.1" (sin cambios en tranches 2 y 3)
├── Cargo.lock
├── assets/
│   ├── sprite.png    # navecilla dorada 64×64 (pixel art generado con PIL)
│   └── audio/        # musica.ogg, disparo.ogg, impacto.ogg (síntesis original)
├── src/
│   └── main.rs       # juego completo del tranche 3: estados, UI, ECS, audio, partículas, récord y pruebas
├── tools/
│   ├── generar_audio.py        # síntesis + ffmpeg de los OGG (reproducible)
│   ├── evidencia_tranche1.py   # evidencia histórica del tranche 1 (commit 8c93745)
│   ├── evidencia_tranche2.py   # evidencia histórica del tranche 2 (commit 95a923a) y utilidades Win32
│   └── evidencia_tranche3.py   # evidencia automática del tranche 3
├── evidencia/
│   ├── tranche1/               # RESULTADOS.md, capturas, GIF, logs
│   ├── tranche2/               # RESULTADOS.md, capturas 01..07, GIFs, logs
│   └── tranche3/               # RESULTADOS.md, capturas 01..07, GIF de combate, logs, récord de prueba
├── PLAN.md           # plan por tranches y riesgos
├── README.md
└── INSTRUCCIONES.md
```

## Evidencia del tranche 3 (resumen)

Todo en [`evidencia/tranche3/RESULTADOS.md`](evidencia/tranche3/RESULTADOS.md):

- **Flujo completo automatizado** (`python tools/evidencia_tranche3.py`, 37,4 s): menú → jugar → combate → pausa (comprueba que oleada/enemigos quedan congelados) → reanudar → derrota con **NUEVO RECORD** → `R` para reiniciar → pausa → menú → cerrar → **relanzar** y comprobar que el menú sigue mostrando el récord guardado.
- **Récord:** 150 puntos en la pasada archivada; `record_guardado.json` (`{"version":1,"record":150}`) y su `.bak` (`140`) demuestran la escritura atómica con respaldo. El récord se redirige a `evidencia/tranche3/` con `ARENA_BEVY_RECORD_FILE`, sin tocar el récord real del usuario.
- **FPS de juego:** 24 muestras en estado `jugando`: mín. 59,8, máx. 60,2, **media 60,0** (VSync, build debug). El arranque del menú baja a ~23 FPS durante el primer segundo, como en los tranches anteriores.
- **Pruebas de sistemas:** pausa congelada, 2 partidas iniciadas (la original y el reinicio tras derrota), 7 guardados de récord (debounce de 0,3 s), audio cargado sin errores, hasta 14 partículas simultáneas y 0 `ERROR`/0 `WARN` en las dos ejecuciones; salidas 0 y cierres limpios.
- **9 pruebas unitarias** en verde (`cargo test`), incluidas las del guardado: round-trip, respaldo anterior, recuperación de `.bak` con principal corrupto y rechazo de versión más nueva. `cargo fmt --check` y `cargo clippy --all-targets` limpios.
- **Capturas:** `01_menu_inicial.png`, `02_partida_oleada1.png`, `03_pausa.png`, `04_derrota_nuevo_record.png`, `05_reinicio_partida.png`, `06_menu_con_record.png`, `07_menu_tras_relanzar.png` y `combate.gif`.
- **Compilación:** tiempos frío/caliente en [`evidencia/tranche3/RESULTADOS.md`](evidencia/tranche3/RESULTADOS.md).

```powershell
python -m pip install pillow    # solo la primera vez
cargo build
python tools/evidencia_tranche3.py
cargo test
```

> La evidencia del **tranche 2** corresponde al commit `95a923a` y la del **tranche 1** al commit `8c93745` (antes de que el tranche 3 añadiera menú y estados). Para reproducirlas hay que usar esos commits; con el código actual el script válido es `tools/evidencia_tranche3.py` (reutiliza utilidades Win32 de `evidencia_tranche2.py`).

## Evidencia del tranche 2 (histórica, commit 95a923a)

Todo en [`evidencia/tranche2/RESULTADOS.md`](evidencia/tranche2/RESULTADOS.md): 110 enemigos activos en la oleada 7 con captura, 61 muestras de FPS (media 58,9), apuntado manual, derrota y cierre limpio. La lógica de oleadas, colisiones, partículas y HUD sigue vigente en el tranche 3; se añadió una prueba interna que llevó el juego actual hasta la oleada 7 con 110 enemigos, 4500 puntos y récord guardado antes de la derrota y el reinicio.

## Evidencia del tranche 1 (histórica, commit 8c93745)

Todo en [`evidencia/tranche1/`](evidencia/tranche1/RESULTADOS.md): ventana, loop, WASD/flechas y mando; compilación en frío 636,7 s y en caliente 136,3 s (MSVC, PC de Dani); 0 errors/warnings.

## Ideas para después del tranche 3

- **Siguiente (Tranche 4):** mover oleadas/enemigos a archivos RON/TOML para ajustar sin recompilar y cargar sprites desde `assets/` con nombres claros.
- El enlazado en caliente tardaba ~2 min en la PC de Dani por el binario debug de 169 MB; se puede probar `rust-lld`, `split-debuginfo` o perfiles de optimización para dependencias, midiendo antes/después.
- Hacer que el `.exe` encuentre `assets/` también al lanzarlo a pelo (copiar assets o configurar `AssetPlugin`/`BEVY_ASSET_ROOT`), y más adelante empaquetar assets embebidos para release.
- Tranche 5: escena 3D mínima, build release de Windows y prueba Wasm.

## Notas de la PC de Dani (referencia de rendimiento del tranche 1)

- CPU: Intel Core i5-13420H (8 núcleos / 12 hilos)
- RAM: 8 GB
- GPU: Intel UHD Graphics (driver 32.0.101.7088)
- Windows 11, Visual Studio Build Tools 2026
