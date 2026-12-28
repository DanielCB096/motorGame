# Continuar el proyecto en otro equipo (Windows)

Guía paso a paso para ponerse a trabajar en `motorGame` desde otro PC con Windows.
Estado actual: **tranche 1 terminado y medido**; el siguiente es el **tranche 2** (no empezar sin indicación de Dani).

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

- Se abre una ventana de 1280×720 titulada `Arena Bevy · Tranche 1 · NN FPS` (los FPS se actualizan cada segundo).
- Fondo azul oscuro y una nave dorada de 64×64 en el centro.
- `W A S D` o flechas mueven la nave (diagonal normalizada, 320 px/s).
- La nave no puede salirse de la ventana: se queda pegada al borde.
- En consola se escribe `FPS: NN.N` cada segundo y no debe aparecer ningún `ERROR` ni `WARN`.

> **Importante con los assets:** `cargo run` define `CARGO_MANIFEST_DIR` y Bevy encuentra `assets/sprite.png`. Si lanzas `target\debug\arena-bevy.exe` directamente, Bevy busca `assets\` **junto al ejecutable**: copia la carpeta `assets\` al lado del `.exe` o define `$env:BEVY_ASSET_ROOT = (Get-Location).Path`. Sin eso sale `ERROR bevy_asset::server: Path not found: ...\target\debug\assets\sprite.png` y no se ve la nave.

Para solo compilar: `cargo build` → `target\debug\arena-bevy.exe`.

## 4. Comprobar que todo va bien (reproducir la evidencia)

```powershell
python -m pip install pillow    # solo la primera vez
cargo build
python tools/evidencia_tranche1.py
```

El script lanza el ejecutable, mete foco en la ventana con un clic, mantiene teclas reales (`keybd_event`), captura la zona cliente en varios momentos, genera un GIF y cierra con `WM_CLOSE`. Deja en `evidencia/tranche1/` las capturas, `movimiento.gif`, `consola_ejecucion.log` y `resumen.json`.

Revisa que en `evidencia/tranche1/consola_ejecucion.log` no haya líneas `ERROR` ni `WARN` (los códigos de color ANSI se pueden quitar con `Select-String`).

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
├── src/main.rs               # TODO el juego del tranche 1: ventana, cámara 2D, input, movimiento, límites, FPS
├── tools/evidencia_tranche1.py
├── evidencia/tranche1/       # RESULTADOS.md, capturas, GIF, logs de compilación y consola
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
- **Siguiente: Tranche 2 · Núcleo 2D** (esperar indicación de Dani): cámara cenital, arena con límites, entidades ECS (jugador, enemigos que persiguen, proyectiles), colisiones círculo-círculo, vida/daño, oleadas crecientes, HUD mínimo (vida, oleada, puntaje) y evidencia con 100+ enemigos y FPS medido.
- Revisa `git log --oneline -5` para ver los últimos commits.
