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
| **2 · Núcleo 2D** (cámara cenital, arena, ECS, colisiones, vida/daño, oleadas, HUD) | **Implementado y medido** el 28-dic-2026 — evidencia en [`evidencia/tranche2/RESULTADOS.md`](evidencia/tranche2/RESULTADOS.md) |
| **3 · Juego cerrado** (menú, pausa, derrota con reinicio, audio, partículas y récord guardado) | **Implementado y medido** el 28-dic-2026 — evidencia en [`evidencia/tranche3/RESULTADOS.md`](evidencia/tranche3/RESULTADOS.md) |
| **4 · Herramientas y datos** (oleadas/enemigos desde TOML sin recompilar, sprites con nombres claros) | **Implementado y medido** el 28-dic-2026 — evidencia en [`evidencia/tranche4/RESULTADOS.md`](evidencia/tranche4/RESULTADOS.md). Pendiente de visto bueno de Dani para pasar al tranche 5 |
| 5 · 3D y empaque | Pendiente (escena 3D mínima sobre el mismo núcleo, build release Windows, prueba Wasm y comparación de tamaño/rendimiento) |

## Versiones fijadas

- **Rust:** 1.101.0 (`stable-x86_64-pc-windows-msvc`), instalado con rustup 1.29.4.
- **Bevy:** 0.20.1 (última estable al 28-dic-2026, publicada el 28-oct-2026; MSRV 1.97.1). Se dejan las **features por defecto** (`2d`, `3d`, `ui`, `audio`) para no reconfigurar el motor a mitad de camino; incluye `bevy_gilrs` para mando. No actualizar de versión hasta terminar un tranche.
- **Compilador MSVC:** Visual Studio Build Tools 2026 (MSVC 14.51) + Windows SDK 10.0.26100.0.
- **Dependencias directas:** en el tranche 4 se añadieron `serde = "1.0"` (con `derive`) y `toml = "1.2"` a `Cargo.toml`. Las versiones resueltas (`serde 1.0.230`, `toml 1.2.3+spec-1.1.0`) ya estaban en `Cargo.lock`; **no se añadió ningún crate nuevo** (las mismas 576 crates de registro + el paquete raíz). Bevy sigue fijado en 0.20.1.
- Las evidencias de los tranches 2, 3 y 4 se generaron en otro PC Windows (Ryzen 7 5700X + RTX 4060) sin el workload C++ de Visual Studio, con el objetivo `x86_64-pc-windows-gnu` de Rust 1.101.0. El proyecto sigue siendo el mismo y en la PC de Dani se compila con MSVC como siempre. Detalles en [`evidencia/tranche4/RESULTADOS.md`](evidencia/tranche4/RESULTADOS.md).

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
   La primera vez descarga los crates (~80 s) y compila Bevy en frío: **10 min 35 s** medidos en la PC de Dani (i5-13420H, 8 GB RAM, 12 hilos). Después, un cambio en `src/main.rs` tardó **2 min 15 s** (casi todo es el enlazado de MSVC del binario debug de 169 MB). En el tranche 4, `Cargo.lock` ya trae `serde`/`toml`; no hay crates externos nuevos.
   - `cargo run` define `CARGO_MANIFEST_DIR`, y Bevy resuelve `assets/` con esa variable.
   - Si ejecutas `target\debug\arena-bevy.exe` directamente, Bevy busca `assets/` junto al `.exe`: copia la carpeta `assets\` al lado del ejecutable o define `BEVY_ASSET_ROOT=C:\ruta\al\proyecto`. El script de evidencia define `CARGO_MANIFEST_DIR` al lanzarlo.
   - Tiempos de los tranches 2–4 en el otro PC Windows (GNU): ver [`evidencia/tranche2/RESULTADOS.md`](evidencia/tranche2/RESULTADOS.md), [`evidencia/tranche3/RESULTADOS.md`](evidencia/tranche3/RESULTADOS.md) y [`evidencia/tranche4/RESULTADOS.md`](evidencia/tranche4/RESULTADOS.md). No son comparables 1:1 con los de MSVC de la PC de Dani.

## Configuración y assets (tranche 4)

**`assets/datos/partidas.toml`** contiene toda la configuración de partida. Se lee **al arrancar**; para aplicar cambios basta editar el TOML y volver a lanzar el juego, **sin recompilar**:

- `[jugador]`: `vida`, `velocidad`, `radio`, `intervalo_disparo`, `velocidad_proyectil`, `distancia_boca`, `enfriamiento_golpe`.
- `[proyectil]`: `radio`.
- `[enemigos]`: `radio`, `dano`, `puntos_por_baja`, `bonus_por_oleada`, `max_activos`, `intervalo_aparicion`, `pausa_entre_oleadas`, `variacion_velocidad`, `particulas_por_baja`, `duracion_particula`.
- `[oleadas]`: `enemigos = [...]` y `velocidad = [...]`, una entrada por oleada (por defecto 7: 20, 35, 50, 65, 80, 95, 110 enemigos y 80, 86, 92, 98, 104, 110, 116 px/s). Más allá de la lista se extrapola con la diferencia entre las dos últimas entradas.
- `[sprites]`: rutas relativas a `assets/` para `jugador`, `enemigo`, `proyectil` y `particula`.

Detalles importantes:

- `version = 1` es obligatoria. Un TOML que no se puede leer, con sintaxis/campos incorrectos o con valores fuera de rango hace que el juego use los **valores por defecto** (idénticos al TOML que se entrega), muestre el motivo en el menú y registre un `WARN`; nunca se queda colgado ni aplica medias configuraciones.
- La variable `ARENA_BEVY_CONFIG_FILE` permite lanzar con otro TOML de prueba sin tocar el principal. `BEVY_ASSET_ROOT`, `CARGO_MANIFEST_DIR` y la carpeta junto al `.exe` determinan dónde se buscan `assets/` y la configuración.
- **Sprites:** `assets/sprites/jugador.png` (64×64), `enemigo.png` (28×28, dron rombo rojo con núcleo dorado), `proyectil.png` (8×20, láser cian) y `particula.png` (6×6, chispa naranja). `tools/generar_sprites.py` los regenera con Pillow a partir de código y de la nave original embebida; no hay imágenes de terceros. El antiguo `assets/sprite.png` se retiró del árbol actual (sigue en los commits históricos).
- Las hitboxes son circulares y se configuran aparte con los campos `radio`; si cambias un sprite por otro de mayor tamaño, ajusta el radio correspondiente.
- `python tools/generar_audio.py` sigue regenerando la música y los SFX OGG originales (requiere `ffmpeg` con libvorbis).

## Controles y reglas

**Menú**: `Enter` o `Espacio` (o clic en **JUGAR**; mando: `A`/Sur o `Start`) empiezan una partida. El menú muestra el récord actual, los controles y, si hiciera falta, un aviso naranja de configuración/récord.

**Partida**
- **Mover:** `W A S D` o flechas; stick izquierdo o cruceta del mando.
- **Apuntar con ratón:** la nave mira al cursor; mantener el **clic izquierdo** dispara hacia el cursor.
- **Disparo asistido:** mantener **Espacio** apunta y dispara automáticamente al enemigo más cercano. En mando: **Sur** o **gatillo derecho (RT)**; el **stick derecho** apunta y dispara en esa dirección.
- **Pausa:** `Esc` o `P` (mando: `Start`). Se congela la partida y aparecen **REANUDAR** y **VOLVER AL MENU** (también `M` para volver al menú). La música sigue sonando en pausa.
- **Derrota:** al llegar la vida a 0 aparece **DERROTA** con oleada, puntos y récord, y **NUEVO RÉCORD** si se superó. Se reintenta con `R` o `Enter` (**REINTENTAR**; mando: `A`/Sur o `Start`) o se vuelve al menú.
- **Partículas:** cada enemigo derrotado suelta las configuradas en `[enemigos]` (`particulas_por_baja`, por defecto 7), en abanico, frenando y desvaneciéndose durante `duracion_particula` (0,5 s por defecto).
- **Oleadas y puntaje:** los definen `[oleadas]` y `[enemigos]`; por defecto la oleada 1 tiene 20 enemigos y la 7 tiene 110, con 10 puntos por baja y bonus de 50 × oleada. Tope por defecto: 240 enemigos activos.

**Récord:** JSON versionado en `%LOCALAPPDATA%\ArenaBevy\record.json` (o `APPDATA` / `arena_bevy_record.json`), con escritura atómica, `.bak` y carga defensiva. `ARENA_BEVY_RECORD_FILE` permite redirigirlo en pruebas. No cambió en el tranche 4.

## Estructura

```
motorGame/
├── Cargo.toml        # bevy = "0.20.1"; serde y toml directos desde el tranche 4
├── Cargo.lock
├── assets/
│   ├── datos/partidas.toml    # configuración de oleadas, jugador, enemigos y sprites
│   ├── sprites/               # jugador.png, enemigo.png, proyectil.png, particula.png
│   └── audio/                 # musica.ogg, disparo.ogg, impacto.ogg
├── src/
│   └── main.rs       # juego completo del tranche 4: config TOML, estados, UI, ECS, audio, partículas, récord y 15 pruebas
├── tools/
│   ├── generar_sprites.py      # regenera los PNG de assets/sprites
│   ├── generar_audio.py        # síntesis + ffmpeg de los OGG
│   ├── evidencia_tranche1.py   # histórica (commit 8c93745)
│   ├── evidencia_tranche2.py   # histórica (commit 95a923a) y utilidades Win32 reutilizables
│   ├── evidencia_tranche3.py   # histórica (commit 6d44412)
│   └── evidencia_tranche4.py   # evidencia automática vigente
├── evidencia/
│   ├── tranche1/ … tranche4/   # RESULTADOS.md, capturas, GIFs, logs y JSON por tranche
├── PLAN.md
├── README.md
└── INSTRUCCIONES.md
```

## Evidencia del tranche 4 (resumen)

Todo en [`evidencia/tranche4/RESULTADOS.md`](evidencia/tranche4/RESULTADOS.md):

- **Mismo ejecutable, tres configuraciones, sin recompilar** (`python tools/evidencia_tranche4.py`, 21,1 s; SHA-256 del `.exe`: `5b0f8bd6…47bcee`):
  1. **Por defecto** (`assets/datos/partidas.toml`): oleada 1 con **20 enemigos**, vida 100; captura [`02_partida_por_defecto_20_enemigos.png`](evidencia/tranche4/02_partida_por_defecto_20_enemigos.png).
  2. **Config de prueba** ([`config_prueba.toml`](evidencia/tranche4/config_prueba.toml)): **8 enemigos**, vida 60, 25 puntos/baja y bonus 100. Capturas [`03_config_prueba_8_enemigos.png`](evidencia/tranche4/03_config_prueba_8_enemigos.png) y [`05_config_prueba_ola2_12_enemigos.png`](evidencia/tranche4/05_config_prueba_ola2_12_enemigos.png): al superar la oleada 1 hace **300 puntos** y la oleada 2 tiene **12 enemigos**. GIF [`combate.gif`](evidencia/tranche4/combate.gif) con los sprites nuevos y hasta **24 partículas** simultáneas.
  3. **Config inválida** (`max_activos = 0`): el menú muestra el aviso ([`06_menu_config_invalida.png`](evidencia/tranche4/06_menu_config_invalida.png)), el log registra un `WARN` y el juego cae a los valores por defecto: **20 enemigos** y vida 100 ([`07_fallback_por_defecto_20_enemigos.png`](evidencia/tranche4/07_fallback_por_defecto_20_enemigos.png)).
- **Consolas:** 0 `ERROR` en las tres ejecuciones; el único `WARN` es el esperado de la configuración inválida. Las tres salidas fueron 0 y con cierre limpio.
- **FPS de juego:** 8 muestras entre las tres ejecuciones: mín. 48,8 (durante las capturas frecuentes del GIF), máx. 60,1, **media 58,6** (VSync, build debug).
- **15 pruebas unitarias** en verde, incluidas las de configuración, extrapolación de oleadas, rechazo de valores inválidos, fallback con aviso, sprites y récord; `fmt --check` y `clippy --all-targets` limpios.
- **Compilación:** frío y caliente en [`evidencia/tranche4/RESULTADOS.md`](evidencia/tranche4/RESULTADOS.md) (caliente: 13,9 s).

```powershell
python -m pip install pillow    # solo la primera vez
cargo build
python tools/evidencia_tranche4.py
cargo test
```

Para probar otro balance a mano: edita `assets/datos/partidas.toml` y ejecuta `cargo run`; o lanza con `$env:ARENA_BEVY_CONFIG_FILE = "ruta\a\otro.toml"`. Una configuración inválida debe mostrar el aviso naranja en el menú y seguir jugando con los valores por defecto.

## Evidencias históricas

- **Tranche 3 (commit `6d44412`):** [`evidencia/tranche3/RESULTADOS.md`](evidencia/tranche3/RESULTADOS.md). Menú/pausa/derrota/reinicio, audio, partículas y récord persistente; 60,0 FPS de media en partida, 9 pruebas. `assets/datos/partidas.toml`, `assets/sprites` y los scripts de T4 no existían allí.
- **Tranche 2 (commit `95a923a`):** [`evidencia/tranche2/RESULTADOS.md`](evidencia/tranche2/RESULTADOS.md). 110 enemigos activos en la oleada 7 con captura, 61 muestras de FPS (media 58,9), apuntado manual y derrota. La lógica de oleadas, colisiones y HUD sigue vigente y ahora se parametriza desde TOML.
- **Tranche 1 (commit `8c93745`):** [`evidencia/tranche1/RESULTADOS.md`](evidencia/tranche1/RESULTADOS.md). Ventana, loop, WASD/flechas y mando; compilación en frío 636,7 s y en caliente 136,3 s (MSVC, PC de Dani); 0 errores/warnings.

> No ejecutes los scripts históricos contra el código actual: asumen títulos/estados y assets de su tranche. Para reproducirlos, crea un worktree de su commit (`git worktree add ..\motorGame-tranche3 6d44412`, etc.) y ejecuta allí su script.

## Ideas para después del tranche 4

- **Siguiente (Tranche 5):** escena 3D mínima sobre el mismo núcleo (cámara, un modelo, luz y movimiento), build release para Windows, prueba en navegador con Wasm y comparación de tamaño y rendimiento con la versión 2D.
- El enlazado en caliente tardaba ~2 min en la PC de Dani por el binario debug de 169 MB; se puede probar `rust-lld`, `split-debuginfo` o perfiles de optimización para dependencias, midiendo antes/después.
- Hacer que el `.exe` encuentre `assets/` también al lanzarlo a pelo sin copiar la carpeta, y empaquetar assets embebidos para release.

## Notas de la PC de Dani (referencia de rendimiento del tranche 1)

- CPU: Intel Core i5-13420H (8 núcleos / 12 hilos)
- RAM: 8 GB
- GPU: Intel UHD Graphics (driver 32.0.101.7088)
- Windows 11, Visual Studio Build Tools 2026
