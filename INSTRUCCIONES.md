# Continuar el proyecto en otro equipo (Windows)

Guía paso a paso para ponerse a trabajar en `motorGame` desde otro PC con Windows.
Estado actual: **tranches 1 y 2 terminados y medidos**; el siguiente es el **tranche 3** (no empezar sin indicación de Dani).

Repositorio: <https://github.com/DanielCB096/motorGame>

## 1. Requisitos

- Windows 10/11 de 64 bits
- Git
- **Rust ≥ 1.97.1** (probado con **1.101.0**; Bevy 0.20.1 pide MSRV 1.97.1)
- **Visual Studio Build Tools** con la carga de trabajo **«Desarrollo para escritorio con C++»** (MSVC + Windows SDK). En la PC de referencia: VS Build Tools 2026 (MSVC 14.51) y Windows SDK 10.0.26100.0.
- ~2 GB de disco libre (el `target/` de debug con Bevy ocupa bastante más, ~3–4 GB)
- Opcional: Python 3 + Pillow (solo para reproducir la evidencia con `tools/evidencia_tranche1.py`)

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
- Después, un cambio pequeño en `src/main.rs` tardó **2 min 15 s** (casi todo es el enlazado de MSVC del binario debug de 169 MB).
- Si la compilación se queda sin memoria con 8 GB de RAM, limita los trabajos paralelos y reintenta:
  ```powershell
  $env:CARGO_BUILD_JOBS = "6"
  cargo build
  ```

**Qué debe pasar al ejecutar `cargo run`:**

- Se abre una ventana de 1280×720 titulada `Arena Bevy · Tranche 2 · O1 E0 · NN FPS` (el título cambia con oleada, enemigos activos y FPS).
- Fondo azul oscuro, arena rectangular con borde azul, una nave dorada de 64×64 en el centro y enemigos rojos (rombos) que nacen en el perímetro y persiguen al jugador.
- `W A S D` o flechas mueven la nave (diagonal normalizada, 320 px/s) dentro de los límites de la arena. El ratón apunta y el clic izquierdo mantenido dispara; **Espacio** dispara con apuntado automático al enemigo más cercano.
- HUD: `VIDA NNN/100`, `OLEADA N | ENEMIGOS M` (vivos + por aparecer) y `PUNTOS NNNNNN`. Cada baja da 10 puntos y cada oleada superada 50 × oleada. La oleada 1 tiene 20 enemigos y cada una suma 15 (oleada 7 = 110). Cada contacto quita 10 de vida con 0,85 s de invulnerabilidad. Al llegar la vida a 0 aparece `DERROTA` y la partida se congela; el menú, reinicio y pausa completos son del tranche 3.
- En consola se escribe `FPS: NN.N | estado=… | oleada=… | enemigos=… | pico=… | vida=… | puntos=…` cada segundo y no debe aparecer ningún `ERROR` ni `WARN`.

> **Importante con los assets:** `cargo run` define `CARGO_MANIFEST_DIR` y Bevy encuentra `assets/sprite.png`. Si lanzas `target\debug\arena-bevy.exe` directamente, Bevy busca `assets\` **junto al ejecutable**: copia la carpeta `assets\` al lado del `.exe` o define `$env:BEVY_ASSET_ROOT = (Get-Location).Path`. Sin eso sale `ERROR bevy_asset::server: Path not found: ...\target\debug\assets\sprite.png` y no se ve la nave.

Para solo compilar: `cargo build` → `target\debug\arena-bevy.exe`.

## 4. Comprobar que todo va bien (reproducir la evidencia del tranche 2)

```powershell
python -m pip install pillow    # solo la primera vez
cargo build
python tools/evidencia_tranche2.py            # partida automatizada de oleadas 1 a 7 + capturas + GIFs (~65 s)
python tools/evidencia_tranche2.py --derrota  # prueba aparte de la pantalla de derrota (~16 s)
cargo test                                   # 4 pruebas unitarias
```

`tools/evidencia_tranche2.py` lanza el ejecutable, lee oleada/enemigos/FPS del título de la ventana (sin OCR), le envía entrada de teclado y ratón con mensajes Win32 (`WM_KEYDOWN/WM_KEYUP`, `WM_MOUSEMOVE/WM_LBUTTONDOWN/UP`) y captura la ventana real con `PrintWindow` aunque otra aplicación tenga el foco. Recorre las oleadas 1 a 7 con una ruta de esquiva y disparo asistido, comprueba el apuntado manual con ratón al principio y, en la oleada 7, suelta Espacio para dejar aparecer a todos los enemigos. Debe terminar con **110 enemigos activos** en la captura, 0 `ERROR`/0 `WARN`, código de salida 0 y cierre con `WM_CLOSE`. Deja en `evidencia/tranche2/`:

- `resumen.json`, `consola_limpia.log` y `consola_ejecucion.log` de la partida completa;
- `01_inicio.png` … `06_apuntado_manual_raton.png`, `combate.gif` y `oleada7.gif`;
- con `--derrota`: `07_derrota.png`, `resumen_derrota.json` y `consola_derrota.log`;
- `--rapido` omite GIF y capturas intermedias (2/4/6) para una pasada más corta.

Revisa que en `consola_limpia.log` / `consola_derrota.log` no haya líneas `ERROR` ni `WARN`, y que `resumen.json` tenga `"error": null` y `"enemigos_en_captura": 110`. En la PC de Dani, con la ventana en primer plano, también funciona la entrada real de teclado/ratón; el script usa mensajes dirigidos a la ventana para no depender del foco.

> **Tranche 1 (evidencia histórica):** `tools/evidencia_tranche1.py` corresponde al juego anterior, en el commit `8c93745`. No lo ejecutes contra el código actual: sobrescribiría `evidencia/tranche1/` con capturas del tranche 2. Para reproducirlo, crea un worktree de ese commit (`git worktree add ..\motorGame-tranche1 8c93745`), compila allí y ejecuta su script.

Medir el tiempo de compilación en caliente:

```powershell
# cambia un comentario o una línea de src/main.rs y luego:
Measure-Command { cargo build }
```

## 5. Estructura del proyecto

```
motorGame/
├── Cargo.toml / Cargo.lock   # bevy = "0.20.1" (features por defecto: 2d, 3d, ui, audio; gamepad vía bevy_gilrs)
├── assets/sprite.png         # nave dorada 64×64 (pixel art)
├── src/main.rs               # tranche 2: arena, cámara cenital, ECS (jugador/enemigos/proyectiles), oleadas, colisiones, HUD, derrota y FPS
├── tools/evidencia_tranche1.py
├── tools/evidencia_tranche2.py
├── evidencia/tranche1/       # RESULTADOS.md, capturas, GIF, logs (histórico, commit 8c93745)
├── evidencia/tranche2/       # RESULTADOS.md, capturas 01..07, GIFs, logs, resúmenes JSON y pruebas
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
| `Path not found: ...\target\debug\assets\sprite.png` | Lanzar con `cargo run`, copiar `assets\` junto al `.exe` o definir `BEVY_ASSET_ROOT`. |
| Sin ventana / error de GPU | Mirar en consola la línea `AdapterInfo` (en la PC de referencia usa Vulkan sobre Intel UHD Graphics). Actualizar driver de GPU. |
| La compilación va justa de RAM (8 GB) | `$env:CARGO_BUILD_JOBS = "6"` (o `"4"`) y reintentar. |
| Compilación en caliente lenta (~2 min) | Conocido: `link.exe` con el binario debug de 169 MB. Hay propuestas para optimizarlo (`rust-lld`, `split-debuginfo`) pendientes de decidir. |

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
- **Siguiente: Tranche 3 · Juego de prueba cerrado** (esperar indicación de Dani): menú, partida, game over con reinicio, pausa, audio básico (disparo, impacto, música/loop), partículas al morir enemigos y guardado del puntaje máximo en archivo. Criterio: partida completa de principio a fin sin tocar código.
- Revisa `git log --oneline -5` para ver los últimos commits.
