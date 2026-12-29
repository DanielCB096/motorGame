# Arena Bevy — motor de videojuegos en Rust + Bevy

Motor de videojuegos en **Rust con Bevy** (2D y 3D, empezando por 2D).
Juego de prueba: **arena de disparos vista cenital**, con una escena 3D mínima accesible desde el menú. Se trabaja por tranches jugables; cada tranche se cierra con evidencia y no se pasa al siguiente sin indicación de Dani.

Plan completo en [`PLAN.md`](PLAN.md).

> **¿Vas a continuar en otro equipo?** Sigue la guía paso a paso de [`INSTRUCCIONES.md`](INSTRUCCIONES.md): requisitos, instalación de Rust y Build Tools, clonar, `cargo run`, reproducir la evidencia, build release, Wasm y problemas comunes.

## Estado

| Tranche | Estado |
| --- | --- |
| **1 · Base** (ventana, loop, input teclado/mando, sprite que se mueve sin salir de la ventana) | **Implementado y medido** el 28-dic-2026 — evidencia en [`evidencia/tranche1/RESULTADOS.md`](evidencia/tranche1/RESULTADOS.md) |
| **2 · Núcleo 2D** (cámara cenital, arena, ECS, colisiones, vida/daño, oleadas, HUD) | **Implementado y medido** el 28-dic-2026 — evidencia en [`evidencia/tranche2/RESULTADOS.md`](evidencia/tranche2/RESULTADOS.md) |
| **3 · Juego cerrado** (menú, pausa, derrota con reinicio, audio, partículas y récord guardado) | **Implementado y medido** el 28-dic-2026 — evidencia en [`evidencia/tranche3/RESULTADOS.md`](evidencia/tranche3/RESULTADOS.md) |
| **4 · Herramientas y datos** (oleadas/enemigos desde TOML sin recompilar, sprites con nombres claros) | **Implementado y medido** el 28-dic-2026 — evidencia en [`evidencia/tranche4/RESULTADOS.md`](evidencia/tranche4/RESULTADOS.md) |
| **5 · 3D y empaque** (escena 3D mínima, release Windows, Wasm y comparación de tamaño/rendimiento) | **Implementado y medido** el 29-dic-2026 — evidencia en [`evidencia/tranche5/RESULTADOS.md`](evidencia/tranche5/RESULTADOS.md). Pendiente de visto bueno de Dani |

## Versiones fijadas

- **Rust:** 1.101.0 (`stable-x86_64-pc-windows-msvc` en la PC de Dani, instalado con rustup). Para el build release y Wasm de la evidencia del tranche 5 se usó `stable-x86_64-pc-windows-gnu` en el PC de evidencia; el código es el mismo.
- **Bevy:** 0.20.1 (última estable al 28-dic-2026, publicada el 28-oct-2026; MSRV 1.97.1). Se dejan las **features por defecto** (`2d`, `3d`, `ui`, `audio`) para no reconfigurar el motor a mitad de camino; incluye `bevy_gilrs` para mando y ya incorpora render 3D. No actualizar de versión hasta terminar un tranche.
- **Compilador MSVC:** Visual Studio Build Tools 2026 (MSVC 14.51) + Windows SDK 10.0.26100.0.
- **Dependencias directas:** en el tranche 4 se añadieron `serde = "1.0"` (con `derive`) y `toml = "1.2"` a `Cargo.toml`. Las versiones resueltas (`serde 1.0.230`, `toml 1.2.3+spec-1.1.0`) ya estaban en `Cargo.lock`; **no se añadió ningún crate nuevo** (las mismas 576 crates de registro + el paquete raíz). **El tranche 5 no modificó `Cargo.toml` ni `Cargo.lock`.**
- **Herramientas de Wasm:** target de Rust `wasm32-unknown-unknown` (se instala con `rustup target add`) y CLI `wasm-bindgen` **0.2.131**, la misma versión que `Cargo.lock`. No son dependencias del juego ni se guardan en el repositorio.
- Las evidencias de los tranches 2–5 se generaron en otro PC Windows (Ryzen 7 5700X + RTX 4060) sin el workload C++ de Visual Studio, con el objetivo `x86_64-pc-windows-gnu` de Rust 1.101.0. El proyecto sigue siendo el mismo y en la PC de Dani se compila con MSVC como siempre. Detalles en [`evidencia/tranche5/RESULTADOS.md`](evidencia/tranche5/RESULTADOS.md) y en los informes anteriores.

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
   La primera vez descarga los crates (~80 s) y compila Bevy en frío: **10 min 35 s** medidos en la PC de Dani (i5-13420H, 8 GB RAM, 12 hilos). Después, un cambio en `src/main.rs` tardó **2 min 15 s** (casi todo es el enlazado de MSVC del binario debug de 169 MB). En el tranche 5 se midió además un release de Windows de **5 min 56 s** en frío y **15 s** incremental, y un build Wasm de **4 min 41 s** en frío (Ryzen 7 5700X, Rust GNU; ver [`evidencia/tranche5/RESULTADOS.md`](evidencia/tranche5/RESULTADOS.md)).
   - **Resolución de assets:** el juego busca `assets/` en este orden: `BEVY_ASSET_ROOT`, `CARGO_MANIFEST_DIR/assets`, `assets/` junto al `.exe` y `assets/` del proyecto fijado al compilar (fallback de desarrollo). `cargo run` define `CARGO_MANIFEST_DIR`. Para el paquete release, deja la carpeta `assets/` **junto al `.exe`**; no hace falta ninguna variable de entorno.
   - Tiempos de los tranches 2–4 en el PC de evidencia (GNU): ver [`tranche2/RESULTADOS.md`](evidencia/tranche2/RESULTADOS.md), [`tranche3/RESULTADOS.md`](evidencia/tranche3/RESULTADOS.md) y [`tranche4/RESULTADOS.md`](evidencia/tranche4/RESULTADOS.md). No son comparables 1:1 con los de MSVC de la PC de Dani.

## Configuración y assets (tranche 4, vigente en el tranche 5)

**`assets/datos/partidas.toml`** contiene toda la configuración de partida 2D. Se lee **al arrancar**; para aplicar cambios basta editar el TOML y volver a lanzar el juego, **sin recompilar**. En Wasm no se lee este archivo: se usan los valores por defecto embebidos (idénticos al TOML por defecto).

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

**Menú**: `Enter` o `Espacio` (o clic en **JUGAR**; mando: `A`/Sur o `Start`) empiezan una partida 2D. El botón **ESCENA 3D** o la tecla `3` (también `3` del teclado numérico) entran a la escena 3D. El menú muestra el récord actual, los controles y, si hiciera falta, un aviso naranja de configuración/récord.

**Partida 2D**
- **Mover:** `W A S D` o flechas; stick izquierdo o cruceta del mando.
- **Apuntar con ratón:** la nave mira al cursor; mantener el **clic izquierdo** dispara hacia el cursor.
- **Disparo asistido:** mantener **Espacio** apunta y dispara automáticamente al enemigo más cercano. En mando: **Sur** o **gatillo derecho (RT)**; el **stick derecho** apunta y dispara en esa dirección.
- **Pausa:** `Esc` o `P` (mando: `Start`). Se congela la partida y aparecen **REANUDAR** y **VOLVER AL MENU** (también `M` para volver al menú). La música sigue sonando en pausa.
- **Derrota:** al llegar la vida a 0 aparece **DERROTA** con oleada, puntos y récord, y **NUEVO RÉCORD** si se superó. Se reintenta con `R` o `Enter` (**REINTENTAR**; mando: `A`/Sur o `Start`) o se vuelve al menú.
- **Partículas:** cada enemigo derrotado suelta las configuradas en `[enemigos]` (`particulas_por_baja`, por defecto 7), en abanico, frenando y desvaneciéndose durante `duracion_particula` (0,5 s por defecto).
- **Oleadas y puntaje:** los definen `[oleadas]` y `[enemigos]`; por defecto la oleada 1 tiene 20 enemigos y la 7 tiene 110, con 10 puntos por baja y bonus de 50 × oleada. Tope por defecto: 240 enemigos activos.

**Escena 3D**
- **Mover la nave:** `W A S D` o flechas; stick izquierdo o cruceta del mando. La nave avanza en el plano XZ (hasta los límites de la escena) y gira hacia la dirección de avance; la cámara la sigue.
- **Volver al menú:** `Esc` o `M`.
- Es una escena de demostración (modelo, luces, sombras, suelo, balizas, cámara y movimiento), **sin combate ni récord**. La partida 2D no cambia al entrar y salir.

**Récord (escritorio):** JSON versionado en `%LOCALAPPDATA%\ArenaBevy\record.json` (o `APPDATA` / `arena_bevy_record.json`), con escritura atómica, `.bak` y carga defensiva. `ARENA_BEVY_RECORD_FILE` permite redirigirlo en pruebas. No cambió en los tranches 4 y 5. **En Wasm no se lee ni se guarda: se muestra 0.**

## Escena 3D, release y Wasm (tranche 5)

- **Escena 3D:** nueva estado y pantalla `Escena3d`. La nave está hecha con 7 primitivas cúbicas (cuerpo, morro, alas, motores y cabina) bajo una raíz `Nave3D`; el escenario tiene suelo, cuatro balizas, luz direccional con sombras, luz puntual azul y luz ambiental. La cámara 3D y la 2D se alternan al entrar/salir, incluida la cámara de UI.
- **Release Windows:**
  ```powershell
  cargo build --release
  python tools/empaquetar_windows.py
  # resultado: dist\arena-bevy-windows\arena-bevy.exe + assets + LEEME.txt + SHA256SUMS.txt
  #            y dist\arena-bevy-windows.zip
  ```
  El ejecutable release pesa **187,05 MiB** en esta pasada y el ZIP **45,73 MiB**. El paquete se probó sin `CARGO_MANIFEST_DIR` y sin `BEVY_ASSET_ROOT`, solo con su carpeta `assets/`. `dist/` está ignorado por Git; se regenera con los scripts.
- **Wasm:**
  ```powershell
  rustup target add wasm32-unknown-unknown
  # CLI wasm-bindgen de la misma versión que Cargo.lock (0.2.131)
  cargo build --release --target wasm32-unknown-unknown
  python tools/empaquetar_wasm.py
  python -m http.server 8000 --directory dist/arena-bevy-wasm
  # abrir http://localhost:8000/ en Chrome/Edge
  ```
  `tools/empaquetar_wasm.py` ejecuta `wasm-bindgen --target web --out-name arena_bevy` y copia `wasm/index.html` y los assets. **Hay que servir por HTTP(S)**, no abrir `index.html` con `file://`. Limitaciones: usa la configuración por defecto embebida, no lee el TOML, el récord queda en 0 y no se persiste, el audio necesita un gesto del usuario y el sitio pesa **121,68 MiB** (`.wasm` de 121,49 MiB). Se probó solo en Chrome headless con WebGL2 por SwiftShader (software); esos FPS no representan a una GPU real.

## Estructura

```
motorGame/
├── Cargo.toml / Cargo.lock   # bevy = "0.20.1"; serde y toml directos desde T4; sin cambios en T5
├── assets/
│   ├── datos/partidas.toml    # configuración 2D de oleadas, jugador, enemigos y sprites
│   ├── sprites/               # jugador.png, enemigo.png, proyectil.png, particula.png
│   └── audio/                 # musica.ogg, disparo.ogg, impacto.ogg
├── src/
│   └── main.rs       # T5: juego 2D + escena 3D, estados, UI, ECS, audio, récord y 16 pruebas
├── wasm/
│   └── index.html    # plantilla de la página que carga wasm-bindgen
├── tools/
│   ├── generar_sprites.py       # regenera los PNG de assets/sprites
│   ├── generar_audio.py         # síntesis + ffmpeg de los OGG
│   ├── empaquetar_windows.py    # exe release + assets -> dist/arena-bevy-windows(.zip)
│   ├── empaquetar_wasm.py       # wasm-bindgen + plantilla + assets -> dist/arena-bevy-wasm/
│   ├── evidencia_tranche1.py    # histórica (commit 8c93745)
│   ├── evidencia_tranche2.py    # histórica (commit 95a923a) y utilidades Win32 reutilizables
│   ├── evidencia_tranche3.py    # histórica (commit 6d44412)
│   ├── evidencia_tranche4.py    # histórica (commit ee5ea80)
│   ├── evidencia_tranche5.py    # E2E actual: menú/2D/pausa/3D/botón y comparación de FPS
│   └── evidencia_wasm.py        # prueba Chrome/Edge headless por DevTools Protocol
├── evidencia/
│   ├── tranche1/ … tranche4/    # RESULTADOS.md, capturas, GIFs, logs y JSON por tranche
│   └── tranche5/                # RESULTADOS.md, capturas, GIF, release/, wasm/, logs y manifestos
├── dist/                        # GENERADO y no versionado: arena-bevy-windows/ + ZIP + arena-bevy-wasm/
├── PLAN.md
├── README.md
└── INSTRUCCIONES.md
```

## Evidencia del tranche 5 (resumen)

Todo en [`evidencia/tranche5/RESULTADOS.md`](evidencia/tranche5/RESULTADOS.md):

- **Escena 3D** accesible con el botón **ESCENA 3D** o la tecla `3`; capturas [`01_menu_tranche5.png`](evidencia/tranche5/01_menu_tranche5.png), [`06_escena3d_inicio.png`](evidencia/tranche5/06_escena3d_inicio.png), [`07_escena3d_movida.png`](evidencia/tranche5/07_escena3d_movida.png), [`09_escena3d_por_boton.png`](evidencia/tranche5/09_escena3d_por_boton.png) y GIF [`escena3d.gif`](evidencia/tranche5/escena3d.gif) (8 fotogramas).
- **E2E debug:** 18,8 s, 0 `ERROR`/0 `WARN`, salida 0, cierre limpio, 60,0 FPS de media en 2D y 59,4 en 3D; 19,76 % de píxeles cambian al mover la nave. 4 muestras de 2D, 6 de 3D.
- **E2E del paquete release sin `CARGO_MANIFEST_DIR`:** 18,1 s, 0 `ERROR`/0 `WARN`, salida 0; 60,0 FPS de media en 2D y 60,0 en 3D; 19,66 % de píxeles cambiados. Evidencia en [`evidencia/tranche5/release/`](evidencia/tranche5/release/).
- **Tamaño:** release Windows **187,05 MiB** (exe) y **45,73 MiB** (ZIP); baseline T4 release (solo 2D) 186,80 MiB → la escena 3D añade **+0,25 MiB (+0,14 %)**. El debug GNU de T5 pesa 1 968,40 MiB.
- **Wasm:** Chrome 159 headless con SwiftShader completó menú → 2D → pausa → escena 3D → movimiento → menú con **0 errores de consola**; capturas y GIF en [`evidencia/tranche5/wasm/`](evidencia/tranche5/wasm/). FPS de 4–6 con software; no comparable con el rendimiento nativo. El sitio completo pesa 121,68 MiB.
- **Pruebas:** **16/16** en verde; `cargo fmt --check` y `cargo clippy --all-targets` limpios. Se añadió `rotacion_nave_3d_apunta_en_la_direccion_de_movimiento`.
- **Compilación:** release Windows en frío 356,8 s y 15,2 s incremental; Wasm en frío 281,9 s, 0 avisos. Logs en `evidencia/tranche5/compilacion_*.log`.

```powershell
python -m pip install pillow           # solo la primera vez
cargo build
python tools/evidencia_tranche5.py     # E2E debug (~19 s)
cargo test                             # 16 pruebas
# Opcional: release, paquete y Wasm
cargo build --release
python tools/empaquetar_windows.py
rustup target add wasm32-unknown-unknown
cargo build --release --target wasm32-unknown-unknown
python tools/empaquetar_wasm.py
python -m pip install websockets
python tools/evidencia_wasm.py         # Chrome/Edge headless, necesita red local
```

Para probar otro balance 2D a mano: edita `assets/datos/partidas.toml` y ejecuta `cargo run`; o lanza con `$env:ARENA_BEVY_CONFIG_FILE = "ruta\a\otro.toml"`. Una configuración inválida debe mostrar el aviso naranja en el menú y seguir jugando con los valores por defecto.

## Evidencia del tranche 4 (resumen)

Todo en [`evidencia/tranche4/RESULTADOS.md`](evidencia/tranche4/RESULTADOS.md):

- **Mismo ejecutable, tres configuraciones, sin recompilar** (`python tools/evidencia_tranche4.py`, 21,1 s): por defecto (20 enemigos, vida 100), `config_prueba.toml` (8 enemigos, vida 60, 25 puntos/baja, bonus 100 → 300 puntos y oleada 2 con 12 enemigos) y configuración inválida (`max_activos = 0` → aviso en menú, `WARN` esperado y fallback a 20 enemigos/vida 100).
- **Consolas:** 0 `ERROR` en las tres ejecuciones; 1 `WARN` esperado de la config inválida. Las tres salidas fueron 0 y con cierre limpio.
- **FPS de juego:** 8 muestras, media 58,6 (mín. 48,8 durante las capturas del GIF, máx. 60,1), VSync y build debug.
- **15 pruebas unitarias** en verde (T4); la evidencia histórica del T4 está en su carpeta, no se debe ejecutar su script contra el código de T5.

## Evidencias históricas

- **Tranche 4 (commit `ee5ea80`):** [`evidencia/tranche4/RESULTADOS.md`](evidencia/tranche4/RESULTADOS.md). TOML validado con fallback, sprites nuevos, E2E con tres configuraciones sobre el mismo exe, 15 pruebas.
- **Tranche 3 (commit `6d44412`):** [`evidencia/tranche3/RESULTADOS.md`](evidencia/tranche3/RESULTADOS.md). Menú/pausa/derrota/reinicio, audio, partículas y récord persistente; 60,0 FPS de media en partida, 9 pruebas.
- **Tranche 2 (commit `95a923a`):** [`evidencia/tranche2/RESULTADOS.md`](evidencia/tranche2/RESULTADOS.md). 110 enemigos activos en la oleada 7 con captura, 61 muestras de FPS (media 58,9), apuntado manual y derrota.
- **Tranche 1 (commit `8c93745`):** [`evidencia/tranche1/RESULTADOS.md`](evidencia/tranche1/RESULTADOS.md). Ventana, loop, WASD/flechas y mando; compilación en frío 636,7 s y en caliente 136,3 s (MSVC, PC de Dani); 0 errores/warnings.

> No ejecutes los scripts históricos contra el código actual: asumen títulos/estados y assets de su tranche. Para reproducirlos, crea un worktree de su commit (`git worktree add ..\motorGame-tranche3 6d44412`, etc.) y ejecuta allí su script.

## Ideas para después del tranche 5

- El tranche 5 cierra el plan original; antes de abrir otra fase, esperar indicación de Dani.
- Llevar la escena 3D a una arena jugable (enemigos, disparo y colisiones 3D) reutilizando el ECS, si se decide que el proyecto siga por ahí.
- Persistir el récord de Wasm en `localStorage`/IndexedDB y cargar la configuración TOML por HTTP.
- Reducir el peso del sitio Wasm (`wasm-opt`, Brotli/gzip) y probarlo con GPU acelerada, Edge, Firefox y móvil.
- Empaquetar los assets dentro del `.exe` (o en un solo archivo) para no depender de la carpeta `assets/`; el `.exe` ya los encuentra si está junto a ella.
- Optimizar el enlazado debug (en el PC de evidencia el binario debug GNU pesa ~1,96 GiB y el release 187 MiB); medir antes/después de `rust-lld`, `split-debuginfo` o perfiles de optimización para dependencias.

## Notas de la PC de Dani (referencia de rendimiento del tranche 1)

- CPU: Intel Core i5-13420H (8 núcleos / 12 hilos)
- RAM: 8 GB
- GPU: Intel UHD Graphics (driver 32.0.101.7088)
- Windows 11, Visual Studio Build Tools 2026
