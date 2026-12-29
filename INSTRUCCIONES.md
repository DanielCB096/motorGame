# Continuar el proyecto en otro equipo (Windows)

Guía paso a paso para ponerse a trabajar en `motorGame` desde otro PC con Windows.
Estado actual: **tranches 1, 2, 3, 4 y 5 terminados y medidos**; el tranche 5 era el último del plan y está pendiente del visto bueno de Dani (no empezar otra fase sin indicación).

Repositorio: <https://github.com/DanielCB096/motorGame>

## 1. Requisitos

- Windows 10/11 de 64 bits
- Git
- **Rust ≥ 1.97.1** (probado con **1.101.0**; Bevy 0.20.1 pide MSRV 1.97.1)
- **Visual Studio Build Tools** con la carga de trabajo **«Desarrollo para escritorio con C++»** (MSVC + Windows SDK). En la PC de referencia: VS Build Tools 2026 (MSVC 14.51) y Windows SDK 10.0.26100.0.
- Varios GB de disco libre (el `target/` con Bevy ocupa bastante; el ejecutable debug GNU de T5 pesó ~1,96 GiB y el release 187 MiB)
- Python 3 + Pillow para reproducir la evidencia E2E de escritorio
- Para la **prueba Wasm** (opcional): target `wasm32-unknown-unknown`, CLI `wasm-bindgen` **0.2.131** y Python `websockets`; para el build release no se necesita nada extra

### Comprobar qué hay ya instalado

```powershell
git --version
rustc --version
cargo --version
```

### Instalar Git (si falta)

```powershell
winget install --id Git.Git -e
```

### Instalar Rust (si falta)

Opción A (winget):

```powershell
winget install --id Rustlang.Rustup -e
```

Opción B (instalador oficial):

```powershell
$tmp = "$env:TEMP\rustup-init.exe"
Invoke-WebRequest -Uri "https://win.rustup.rs/x86_64" -OutFile $tmp
& $tmp -y --default-toolchain stable-x86_64-pc-windows-msvc --profile default
```

Cierra y vuelve a abrir la terminal y comprueba:

```powershell
rustc --version   # debe ser >= 1.97.1 (en la PC de referencia: 1.101.0)
cargo --version
```

Si `rustc` no se reconoce, añade `%USERPROFILE%\.cargo\bin` al PATH o reinicia la terminal.

### Instalar Visual Studio Build Tools (si falta)

```powershell
winget install --id Microsoft.VisualStudio.2022.BuildTools -e --override "--wait --passive --add Microsoft.VisualStudio.Workload.VCTools --includeRecommended"
```

Es una descarga grande (~2 GB). Si winget no encuentra ese ID o falla, descarga **Build Tools para Visual Studio** desde <https://visualstudio.microsoft.com/downloads/> y marca **«Desarrollo para escritorio con C++»**, o abre **Visual Studio Installer** → *Modificar* → marca esa misma carga.

Comprobar que existe el enlazador:

```powershell
Get-ChildItem "C:\Program Files (x86)\Microsoft Visual Studio","C:\Program Files\Microsoft Visual Studio" -Recurse -Filter link.exe -ErrorAction SilentlyContinue |
    Select-Object -First 3 -ExpandProperty FullName
```

Debe aparecer algo como `...\BuildTools\VC\Tools\MSVC\14.51.36231\bin\Hostx64\x64\link.exe`.

### Herramientas opcionales para Wasm

```powershell
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli --version 0.2.131 --locked   # o descargar el binario 0.2.131
python -m pip install pillow websockets
```

`tools/empaquetar_wasm.py` busca `wasm-bindgen` en `WASM_BINDGEN_CLI`, en `PATH` y en `.t/tools/wasm-bindgen/` (dependencias locales de la máquina de evidencia). La versión del CLI debe coincidir con la de `wasm-bindgen` en `Cargo.lock`.

## 2. Clonar el repositorio

```powershell
cd C:\proyectos        # o la carpeta que prefieras
git clone https://github.com/DanielCB096/motorGame.git
cd motorGame
```

El repo es público (clonar no pide credenciales). Para hacer `git push` necesitarás tu cuenta de GitHub configurada en ese equipo (Git Credential Manager o SSH).

## 3. Compilar y ejecutar

```powershell
cargo run
```

- La **primera vez** descarga ~576 crates (~80 s de `cargo fetch`) y compila Bevy en frío: **10 min 35 s** medidos en la PC de referencia (i5-13420H, 8 GB RAM, Intel UHD, 12 hilos).
- Después, un cambio pequeño en `src/main.rs` tardó **2 min 15 s** en la PC de Dani (casi todo es el enlazado de MSVC del binario debug). En el PC de evidencia del tranche 5 (Ryzen 7 5700X, Rust GNU) el build incremental de debug tardó **15 s** y el release de Windows **5 min 56 s** en frío; el build Wasm completo tardó **4 min 41 s**. Son máquinas y toolchains distintos, no comparar 1:1.
- Si la compilación se queda sin memoria con 8 GB de RAM, limita los trabajos paralelos y reintenta:
  ```powershell
  $env:CARGO_BUILD_JOBS = "6"
  cargo build
  ```

**Qué debe pasar al ejecutar `cargo run`:**

- Se abre una ventana de 1280×720 titulada `Arena Bevy · Tranche 5 · MENU · RECORD 0 · NN FPS` con el menú principal: **JUGAR**, **ESCENA 3D**, récord actual, controles y ayuda (y un aviso naranja si la configuración o el récord tienen algún problema).
- `Enter`, `Espacio`, el botón **JUGAR** o el mando (`A`/Sur o `Start`) inician la partida 2D. El botón **ESCENA 3D** o la tecla `3` (también `3` del teclado numérico) entran a la escena 3D. Fondo azul oscuro, arena rectangular con borde azul, nave dorada en el centro y enemigos rojos (rombos) en el perímetro.
- Las oleadas, la vida, la velocidad, el daño, el puntaje, las partículas y las rutas de los sprites se leen de `assets/datos/partidas.toml` **al arrancar**. Para cambiar el balance 2D basta editar ese TOML y relanzar, sin recompilar. `ARENA_BEVY_CONFIG_FILE` permite probar otro TOML. Si el archivo falla o tiene valores inválidos, se avisa y se usan los valores por defecto (20 enemigos en la oleada 1, 100 de vida, etc.).
- `W A S D` o flechas mueven la nave (320 px/s). El ratón apunta y el clic izquierdo mantenido dispara; **Espacio** dispara con apuntado automático al enemigo más cercano.
- `Esc` o `P` pausan y reanudan (mando: `Start`). En pausa, `M` o el botón **VOLVER AL MENU** vuelven al menú. Debe oírse música en bucle (volumen bajo), disparos e impactos; los enemigos derrotados sueltan partículas naranjas.
- HUD: `VIDA NNN/100`, `OLEADA N | ENEMIGOS M` y `PUNTOS NNNNNN`. Al morir aparece **DERROTA** con oleada, puntos y récord; si se supera el récord sale **NUEVO RECORD**. `R` o `Enter` (o **REINTENTAR**) reinician la partida; **VOLVER AL MENU** regresa al menú.
- **Escena 3D:** `WASD`/flechas o stick mueven la nave por el plano XZ con topes; la nave gira hacia donde avanza y la cámara la sigue. `Esc` o `M` vuelven al menú. Es una escena de demostración: no hay enemigos, disparos, colisiones ni récord 3D.
- El récord se guarda en `%LOCALAPPDATA%\ArenaBevy\record.json` (con `.bak` del anterior). Para una prueba aislada puedes redirigirlo: `$env:ARENA_BEVY_RECORD_FILE = "C:\ruta\record_prueba.json"`.
- En consola se escribe `FPS: NN.N | estado=… | oleada=… | enemigos=… | pico=… | vida=… | puntos=… | record=… | particulas=…` cada segundo y no debe aparecer ningún `ERROR` ni `WARN` en una partida normal. En la escena 3D el estado es `escena3d`.

> **Importante con los assets:** el juego busca `assets/` en este orden: `BEVY_ASSET_ROOT`, `CARGO_MANIFEST_DIR/assets`, `assets/` junto al `.exe` y `assets/` del proyecto fijado al compilar (fallback de desarrollo). `cargo run` define `CARGO_MANIFEST_DIR` y Bevy encuentra `assets/sprites/`, `assets/audio/` y `assets/datos/partidas.toml`. Para el paquete release, copia la carpeta `assets/` **junto al `.exe`** (lo hace `tools/empaquetar_windows.py`) o define `$env:BEVY_ASSET_ROOT = (Get-Location).Path`. Sin assets accesibles saldría `ERROR bevy_asset::server: Path not found: ...` y no se verían sprites ni se oirían audios. En Wasm, los assets se sirven por HTTP junto a `index.html` y la configuración es la embebida.

Para solo compilar en debug: `cargo build` → `target\debug\arena-bevy.exe`.
Para el release: `cargo build --release` → `target\release\arena-bevy.exe` y luego `python tools\empaquetar_windows.py`.

## 4. Comprobar que todo va bien (reproducir la evidencia del tranche 5)

```powershell
python -m pip install pillow    # solo la primera vez (para la evidencia E2E)
cargo build
python tools/evidencia_tranche5.py   # E2E menú -> 2D -> pausa -> 3D -> botón -> menú (~19 s)
cargo test                           # 16 pruebas unitarias
```

`tools/evidencia_tranche5.py` reutiliza las utilidades Win32 de `evidencia_tranche2.py`/`evidencia_tranche3.py` (entrada por mensajes dirigidos a la ventana y capturas `PrintWindow`, sin depender de que el juego tenga el foco). Muestra la ventana de prueba sin robar foco. El flujo es:

1. menú T5 y captura con los botones **JUGAR** y **ESCENA 3D**;
2. `Enter` → partida 2D → combate con `D` + `Espacio` → `Esc` (pausa) → comprueba que oleada/enemigos quedan congelados 1,15 s → `M` vuelve al menú;
3. `3` → escena 3D → mantiene `W` + `D` 2 s (captura y GIF) → `Esc` vuelve al menú;
4. clic con mensajes de ratón en el botón **ESCENA 3D** → vuelve a entrar a la escena 3D → `Esc` → menú → cierre con `WM_CLOSE`.

Debe terminar con `"error": null`, `errores_log` y `avisos_log` vacíos, `codigo_salida` 0, `cierre_forzado` falso, `pausa_congela` verdadero, `gif_escena3d` verdadero y `diferencia_pixeles_al_mover_3d_pct` > 5. Deja en `evidencia/tranche5/`:

- `resumen.json`, `consola_tranche5.log`, `consola_limpia.log`;
- `01_menu_tranche5.png` … `09_escena3d_por_boton.png` y `escena3d.gif` (8 fotogramas);
- los logs de compilación/pruebas ya guardados en la carpeta (`compilacion_*.log`, `pruebas_unitarias.log`, `clippy.log`) y las subcarpetas `release/` y `wasm/`.

### Paquete release de Windows

```powershell
cargo build --release
python tools\empaquetar_windows.py
# resultado: dist\arena-bevy-windows\arena-bevy.exe + assets + LEEME.txt + SHA256SUMS.txt
#            y dist\arena-bevy-windows.zip
```

El paquete debe poder ejecutarse **sin `CARGO_MANIFEST_DIR`** y **sin `BEVY_ASSET_ROOT`**, con su carpeta `assets/` al lado. Para repetir la evidencia escrita contra el paquete (en una terminal nueva, para no dejar las variables puestas):

```powershell
$env:ARENA_BEVY_EVIDENCIA_EXE = (Resolve-Path 'dist\arena-bevy-windows\arena-bevy.exe').Path
$env:ARENA_BEVY_EVIDENCIA_SALIDA = (Join-Path (Get-Location).Path 'evidencia\tranche5\release')
$env:ARENA_BEVY_EVIDENCIA_SIN_MANIFEST = '1'
python tools\evidencia_tranche5.py
```

Debe volver a dar `"error": null`, consola limpia y salida 0. El paquete de la pasada del 29-dic-2026 pesa 187,05 MiB (ZIP 45,73 MiB) y el E2E del release dio 60,0 FPS de media en 2D y 60,0 en 3D. `dist/` está ignorado por Git: el paquete se regenera, no se versiona.

### Prueba Wasm

```powershell
python tools\empaquetar_wasm.py      # usa el target/wasm que ya debe estar compilado
python -m pip install websockets
python tools\evidencia_wasm.py       # Chrome/Edge headless por DevTools Protocol (~33 s)
```

`python tools\evidencia_wasm.py` levanta su propio servidor HTTP local en `127.0.0.1`, abre Chrome headless con WebGL2 por SwiftShader y recorre menú → 2D → pausa → 3D → movimiento `W+D` → menú. Debe dejar `evidencia/tranche5/wasm/resumen.json` con `"error": null`, `errores_consola: []` y las capturas `01_menu_wasm.png`, `02_partida_2d_wasm.png`, `03_pausa_wasm.png`, `04_escena3d_wasm.png` y `wasm_escena3d.gif`. Los avisos `GPU stall due to ReadPixels` son de rendimiento del driver y no son errores. En Chrome headless sin sandbox se necesita permiso para iniciar el navegador; si falla al crear sus canales IPC, ejecuta la prueba desde una terminal normal, no desde un entorno aislado.

También puedes probarlo a mano:

```powershell
python -m http.server 8000 --directory dist/arena-bevy-wasm
# abrir http://localhost:8000/ en Chrome o Edge
```

**Límites Wasm:** usa la configuración por defecto embebida (no lee el TOML), el récord queda en 0 y no se guarda, el audio necesita un clic/gesto del usuario y el sitio debe servirse por HTTP(S), no abrirse con `file://`. Los FPS de la prueba headless (4–6) son con SwiftShader por software y **no** representan el rendimiento con GPU; no se probó en Edge/Firefox/Safari/móviles.

### Reproducir el tranche 4 (histórico)

El tranche 4 corresponde al commit `ee5ea80`. Para repetir su evidencia (`python tools/evidencia_tranche4.py`: mismo exe con 3 configuraciones sin recompilar, 15 pruebas) crea un worktree de ese commit (`git worktree add ..\motorGame-tranche4 ee5ea80`), compila allí y ejecuta su script. El tranche 3 es el commit `6d44412`, el 2 `95a923a` y el 1 `8c93745`; **no ejecutes esos scripts históricos contra el código actual**: asumen títulos/estados/assets de su tranche.

Para regenerar los recursos originales (opcional): `python tools/generar_sprites.py` (Pillow) y `python tools/generar_audio.py` (requiere `ffmpeg` con libvorbis).

Medir el tiempo de compilación en caliente:

```powershell
# cambia un comentario o una línea de src/main.rs y luego:
Measure-Command { cargo build }
```

## 5. Estructura del proyecto

```
motorGame/
├── Cargo.toml / Cargo.lock   # bevy = "0.20.1" + serde y toml directos desde T4; sin cambios en T5
├── assets/datos/partidas.toml # configuración de jugador, enemigos, oleadas y sprites (2D)
├── assets/sprites/           # jugador.png, enemigo.png, proyectil.png, particula.png
├── assets/audio/             # musica.ogg, disparo.ogg, impacto.ogg
├── src/main.rs               # T5: juego 2D + escena 3D, estados, UI, ECS, audio, récord y 16 pruebas
├── wasm/index.html           # plantilla de la página que carga wasm-bindgen
├── tools/generar_sprites.py  # regenera los PNG de assets/sprites (Pillow)
├── tools/generar_audio.py    # síntesis reproducible de los OGG (Python + ffmpeg)
├── tools/empaquetar_windows.py # release + assets -> dist/arena-bevy-windows(.zip)
├── tools/empaquetar_wasm.py  # wasm-bindgen + plantilla + assets -> dist/arena-bevy-wasm/
├── tools/evidencia_tranche1.py
├── tools/evidencia_tranche2.py
├── tools/evidencia_tranche3.py
├── tools/evidencia_tranche4.py
├── tools/evidencia_tranche5.py
├── tools/evidencia_wasm.py
├── evidencia/tranche1/       # RESULTADOS.md, capturas, GIF, logs (histórico, commit 8c93745)
├── evidencia/tranche2/       # RESULTADOS.md, capturas, GIFs, logs (histórico, commit 95a923a)
├── evidencia/tranche3/       # RESULTADOS.md, capturas, GIF, logs (histórico, commit 6d44412)
├── evidencia/tranche4/       # RESULTADOS.md, capturas 01..07, GIF, configs, logs, resumen y pruebas
├── evidencia/tranche5/       # RESULTADOS.md, capturas, release/, wasm/, logs, resumen y manifestos
├── dist/                     # GENERADO y no versionado: arena-bevy-windows/, ZIP y arena-bevy-wasm/
├── PLAN.md                   # plan de los 5 tranches y riesgos
├── README.md                 # resumen, versiones y estado
└── INSTRUCCIONES.md          # este archivo
```

## 6. Reglas de trabajo acordadas

- Se trabaja **por tranches jugables**. No empezar el siguiente sin que Dani lo indique.
- Antes de una decisión: **2–3 opciones con datos** y Dani elige.
- **Bevy fijado en 0.20.1**: no actualizar a mitad de tranche.
- Cada tranche se cierra con **evidencia**: capturas/GIF, tiempos de compilación, FPS y consola sin errores.
- No meter física completa (rapier) hasta que el juego lo pida.
- Todo se sube a `main` en <https://github.com/DanielCB096/motorGame> (`git add`, `git commit`, `git push`).

## 7. Problemas comunes

| Síntoma | Causa / solución |
| --- | --- |
| `error: linker 'link.exe' not found` | Faltan las Build Tools de C++ o el Windows SDK. Instalar la carga «Desarrollo para escritorio con C++». |
| `rustc` o `cargo` no se reconoce | Cerrar y abrir la terminal; comprobar que `%USERPROFILE%\.cargo\bin` está en el PATH. |
| `Path not found: ...assets\...` | Copiar `assets\` junto al `.exe`, definir `BEVY_ASSET_ROOT`, o usar `cargo run` (que define `CARGO_MANIFEST_DIR`). El orden de búsqueda es `BEVY_ASSET_ROOT` → `CARGO_MANIFEST_DIR/assets` → `assets` junto al exe → `assets` del proyecto fijado al compilar. |
| Sin ventana / error de GPU | Mirar en consola la línea `AdapterInfo` (en la PC de referencia usa Vulkan sobre Intel UHD Graphics). Actualizar driver de GPU. |
| La compilación va justa de RAM (8 GB) | `$env:CARGO_BUILD_JOBS = "6"` (o `"4"`) y reintentar. |
| Compilación en caliente lenta en la PC de Dani (~2 min) | Conocido: `link.exe` con el binario debug de 169 MB en MSVC. Hay propuestas para optimizarlo (`rust-lld`, `split-debuginfo`) pendientes de decidir; en el PC de evidencia GNU el debug pesa ~1,96 GiB y el release 187 MiB. |
| El paquete release no encuentra `assets` | Mantener la carpeta `assets/` junto a `arena-bevy.exe` (lo hace `empaquetar_windows.py`) o definir `BEVY_ASSET_ROOT`. No necesita `CARGO_MANIFEST_DIR`. |
| Wasm no carga al abrir `index.html` directamente | Servir por HTTP: `python -m http.server 8000 --directory dist/arena-bevy-wasm` y abrir `http://localhost:8000/`. `file://` bloquea módulos ES y `fetch`. |
| `wasm-bindgen` falla por versión | Instalar/descargar exactamente la versión de `Cargo.lock` (0.2.131) o indicar el binario con `$env:WASM_BINDGEN_CLI`. |
| No suena el audio en el navegador | Es normal antes de interactuar: hacer clic sobre la página/juego para dar el gesto de usuario. |
| Chrome headless no arranca en un entorno aislado | Necesita crear canales IPC; ejecutar la prueba desde una terminal normal o con permisos suficientes. Si una pasada da `ERR_NO_BUFFER_SPACE` al cargar un `.ogg`, repetir; en la evidencia final no se reprodujo. |

## 8. Estado actual y siguiente paso

- **Tranche 1 · Base: terminado y medido** (28-dic-2026). Resultados en [`evidencia/tranche1/RESULTADOS.md`](evidencia/tranche1/RESULTADOS.md) y resumen en [`README.md`](README.md).
  - Compilación en frío 636,7 s + fetch 79,4 s; en caliente 136,3 s; 0 warnings/errores.
  - FPS medios 64,4 (16 muestras; mayoría 55–65), título y consola; VSync, build debug.
  - WASD y flechas verificados con teclado real; topes derecho y superior comprobados.
  - Mando implementado y compilado, **sin probar con mando físico**.
- **Tranche 2 · Núcleo 2D: terminado y medido** (28-dic-2026). Resultados en [`evidencia/tranche2/RESULTADOS.md`](evidencia/tranche2/RESULTADOS.md).
  - Cámara cenital fija, arena con límites, ECS con jugador/enemigos/proyectiles, colisiones círculo-círculo (proyectil con barrido), vida/daño, oleadas crecientes y HUD mínimo.
  - Evidencia final: oleada 7 con **110 enemigos activos simultáneos** en captura y logs, 61 muestras de FPS con **media 58,9** (mín. 17,8 de arranque, máx. 61,8), 0 ERROR/0 WARN, salida 0; prueba de derrota y apuntado manual con ratón incluidas.
  - 4 pruebas unitarias en verde, `cargo fmt --check` y `cargo clippy --all-targets` sin advertencias.
  - Tiempos de compilación de esa pasada (frío y caliente) y entorno en [`evidencia/tranche2/RESULTADOS.md`](evidencia/tranche2/RESULTADOS.md); se midió en otro PC Windows con Rust 1.101 `x86_64-pc-windows-gnu` (sin workload C++ de Visual Studio), sin cambiar dependencias.
  - Mando: movimiento, stick derecho y botones implementados y compilados; **sin probar con mando físico**.
- **Tranche 3 · Juego de prueba cerrado: terminado y medido** (28-dic-2026). Resultados en [`evidencia/tranche3/RESULTADOS.md`](evidencia/tranche3/RESULTADOS.md).
  - Menú con **JUGAR**, pausa con **REANUDAR** / **VOLVER AL MENÚ**, derrota con **NUEVO RÉCORD** y **REINTENTAR** / **VOLVER AL MENÚ**; atajos de teclado y mando equivalentes.
  - Audio original: música en bucle + SFX de disparo e impacto; partículas naranjas al morir enemigos; récord máximo en JSON versionado con escritura atómica, `.bak` y carga defensiva.
  - Evidencia E2E: menú → partida → pausa congelada → reanudar → derrota con **150 puntos / NUEVO RECORD** → reinicio → menú → relanzar con el récord **150** persistido; 24 muestras de FPS de juego con **media 60,0** (59,8–60,2), 0 `ERROR`/0 `WARN`, dos ejecuciones con salida 0, 9 pruebas unitarias en verde.
  - Tiempos de compilación, capturas y límites en [`evidencia/tranche3/RESULTADOS.md`](evidencia/tranche3/RESULTADOS.md). Sigue siendo otro PC Windows con Rust 1.101 GNU y sin cambios en `Cargo.toml`/`Cargo.lock`.
  - Mando: navegación de menús/pausa/derrota con `Start`/`Sur` y stick derecho para apuntar/disparar implementados y compilados; **sin probar con mando físico**.
- **Tranche 4 · Herramientas y datos: terminado y medido** (28-dic-2026). Resultados en [`evidencia/tranche4/RESULTADOS.md`](evidencia/tranche4/RESULTADOS.md).
  - Configuración en `assets/datos/partidas.toml` (versionada, validada, con valores por defecto y aviso en menú/log si falla) y sprites con nombres claros en `assets/sprites/` (`jugador`, `enemigo`, `proyectil`, `particula`).
  - Evidencia con el **mismo ejecutable** y tres configuraciones sin recompilar: por defecto (20 enemigos, vida 100), `config_prueba.toml` (8 enemigos, vida 60, 25 puntos/baja, bonus 100 → 300 puntos y oleada 2 con 12 enemigos) y configuración inválida (`max_activos = 0` → aviso, WARN esperado y fallback a 20 enemigos/vida 100).
  - 3 ejecuciones con salida 0, 0 `ERROR`, 1 `WARN` esperado, 8 muestras de FPS de juego (media 58,6; mín. 48,8 durante las capturas del GIF, máx. 60,1), hasta 24 partículas simultáneas con la config de prueba y **15 pruebas unitarias** en verde.
  - `Cargo.toml` añade `serde` y `toml` como dependencias directas; las versiones ya estaban en `Cargo.lock` (sin crates nuevos). Tiempos de compilación frío/caliente en [`evidencia/tranche4/RESULTADOS.md`](evidencia/tranche4/RESULTADOS.md).
  - Límite conocido: la configuración se lee al arrancar (no hay recarga en caliente); para aplicar cambios se relanza el ejecutable.
- **Tranche 5 · 3D y empaque: terminado y medido** (29-dic-2026). Resultados en [`evidencia/tranche5/RESULTADOS.md`](evidencia/tranche5/RESULTADOS.md).
  - Escena 3D mínima accesible con el botón **ESCENA 3D** o la tecla `3`: nave de 7 primitivas, cámara 3D con seguimiento, luz direccional con sombras, luz puntual, suelo, balizas y movimiento en XZ con giro; `Esc`/`M` vuelven al menú. Es una demo, sin combate 3D.
  - Release Windows empaquetado con assets (`arena-bevy.exe` 187,05 MiB; ZIP 45,73 MiB) y probado **sin `CARGO_MANIFEST_DIR`**. El baseline T4 release (solo 2D) pesa 186,80 MiB: la escena 3D añade +0,25 MiB (+0,14 %).
  - E2E debug: 18,8 s, 0 `ERROR`/0 `WARN`, salida 0, 60,0 FPS de media en 2D y 59,4 en 3D (VSync). E2E release: 18,1 s, consola limpia, 60,0 FPS en ambos. La escena 3D se verificó por tecla y por clic en el botón, con GIF y comparación de píxeles al mover la nave.
  - Wasm con `wasm-bindgen 0.2.131` y Chrome 159 headless (SwiftShader software): menú → 2D → pausa → 3D → movimiento → menú con 0 errores de consola y 4 avisos de rendimiento WebGL. Sitio completo 121,68 MiB; FPS 4–6 solo por software. Límites: configuración embebida, récord en 0 sin persistencia, requiere HTTP y gesto para audio.
  - **16 pruebas unitarias** en verde (se añadió la de orientación de la nave 3D); `cargo fmt --check` y `cargo clippy --all-targets` limpios.
  - Release Windows en frío 356,8 s y 15,2 s incremental; Wasm en frío 281,9 s con 0 avisos; logs en `evidencia/tranche5/compilacion_*.log`.
- **Siguiente:** el plan original de 5 tranches está completo. **No hay tranche 6 definido**; esperar el visto bueno y las indicaciones de Dani. Ideas posibles (sin priorizar) en [`README.md`](README.md): arena 3D jugable, récord Wasm en `localStorage`, reducir el sitio Wasm, assets embebidos y optimización de enlaces debug.
- Revisa `git log --oneline -5` para ver los últimos commits.
