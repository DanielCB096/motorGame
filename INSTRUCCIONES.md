# Continuar el proyecto en otro equipo (Windows)

Guía paso a paso para ponerse a trabajar en `motorGame` desde otro PC con Windows.
Estado actual: **tranches 1, 2, 3 y 4 terminados y medidos**; el siguiente es el **tranche 5** (no empezar sin indicación de Dani).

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

- Se abre una ventana de 1280×720 titulada `Arena Bevy · Tranche 4 · MENU · RECORD 0 · NN FPS` con el menú principal: **JUGAR**, récord actual, controles y ayuda (y un aviso naranja si la configuración o el récord tienen algún problema).
- `Enter`, `Espacio`, el botón **JUGAR** o el mando (`A`/Sur o `Start`) inician la partida. Fondo azul oscuro, arena rectangular con borde azul, nave dorada en el centro y enemigos rojos (rombos) en el perímetro.
- Las oleadas, la vida, la velocidad, el daño, el puntaje, las partículas y las rutas de los sprites se leen de `assets/datos/partidas.toml` **al arrancar**. Para cambiar el balance basta editar ese TOML y relanzar, sin recompilar. `ARENA_BEVY_CONFIG_FILE` permite probar otro TOML. Si el archivo falla o tiene valores inválidos, se avisa y se usan los valores por defecto (20 enemigos en la oleada 1, 100 de vida, etc.).
- `W A S D` o flechas mueven la nave (320 px/s). El ratón apunta y el clic izquierdo mantenido dispara; **Espacio** dispara con apuntado automático al enemigo más cercano.
- `Esc` o `P` pausan y reanudan (mando: `Start`). En pausa, `M` o el botón **VOLVER AL MENU** vuelven al menú. Debe oírse música en bucle (volumen bajo), disparos e impactos; los enemigos derrotados sueltan partículas naranjas.
- HUD: `VIDA NNN/100`, `OLEADA N | ENEMIGOS M` y `PUNTOS NNNNNN`. Al morir aparece **DERROTA** con oleada, puntos y récord; si se supera el récord sale **NUEVO RECORD**. `R` o `Enter` (o **REINTENTAR**) reinician la partida; **VOLVER AL MENU** regresa al menú.
- El récord se guarda en `%LOCALAPPDATA%\ArenaBevy\record.json` (con `.bak` del anterior). Para una prueba aislada puedes redirigirlo: `$env:ARENA_BEVY_RECORD_FILE = "C:\ruta\record_prueba.json"`.
- En consola se escribe `FPS: NN.N | estado=… | oleada=… | enemigos=… | pico=… | vida=… | puntos=… | record=… | particulas=…` cada segundo y no debe aparecer ningún `ERROR` ni `WARN` en una partida normal.

> **Importante con los assets:** `cargo run` define `CARGO_MANIFEST_DIR` y Bevy encuentra `assets/sprites/`, `assets/audio/` y `assets/datos/partidas.toml`. Si lanzas `target\debug\arena-bevy.exe` directamente, Bevy busca `assets\` **junto al ejecutable**: copia la carpeta `assets\` al lado del `.exe` o define `$env:BEVY_ASSET_ROOT = (Get-Location).Path`. Sin eso sale `ERROR bevy_asset::server: Path not found: ...\assets\sprites\jugador.png` y no se ven los sprites ni se oyen los audios.

Para solo compilar: `cargo build` → `target\debug\arena-bevy.exe`.

## 4. Comprobar que todo va bien (reproducir la evidencia del tranche 4)

```powershell
python -m pip install pillow    # solo la primera vez
cargo build
python tools/evidencia_tranche4.py   # mismo ejecutable con 3 configuraciones + capturas/GIF (~21 s)
cargo test                           # 15 pruebas unitarias
```

`tools/evidencia_tranche4.py` reutiliza las utilidades Win32 de `evidencia_tranche2.py`/`evidencia_tranche3.py` (entrada por mensajes dirigidos a la ventana y capturas con `PrintWindow`, sin depender de que el juego tenga el foco). Lanza **el mismo ejecutable sin recompilar** tres veces:

1. Con `assets/datos/partidas.toml` por defecto: la oleada 1 debe tener **20 enemigos**.
2. Con `ARENA_BEVY_CONFIG_FILE=evidencia/tranche4/config_prueba.toml`: la oleada 1 debe mostrar **8 enemigos y vida 60**, dar **25 puntos por baja**, superarla con **+100 de bonus (total 300)** y pasar a la oleada 2 con **12 enemigos**.
3. Con una configuración inválida generada por el script (`max_activos = 0`): el menú muestra un aviso naranja, el log registra un `WARN` esperado y la partida debe caer a los valores por defecto (**20 enemigos, vida 100**).

Debe terminar con `"error": null`, 0 `ERROR`, **un solo `WARN`** (el de la config inválida), las tres salidas en 0 y cierre con `WM_CLOSE`, y dejar en `evidencia/tranche4/`: `resumen.json` (con `exe_sha256`), `consola_1_default.log`, `consola_2_config_prueba.log`, `consola_3_config_invalida.log`, `consola_limpia.log`, `config_prueba.toml`, `config_invalida.toml`, las capturas `01_…` a `07_…`, `combate.gif` y `record_prueba.json(.bak)`. Revisa que `resumen.json` tenga `exe_sha256` idéntico para las tres ejecuciones y `max_particulas` > 0.

> **Evidencia histórica:** el tranche 3 corresponde al commit `6d44412` (`tools/evidencia_tranche3.py`), el tranche 2 al commit `95a923a` (`tools/evidencia_tranche2.py`, oleadas 1–7 y 110 enemigos) y el tranche 1 al commit `8c93745` (`tools/evidencia_tranche1.py`). No ejecutes esos scripts contra el código actual: asumen títulos/estados y assets de su tranche. Para reproducirlas, crea un worktree de cada commit (`git worktree add ..\motorGame-tranche3 6d44412`, etc.), compila allí y ejecuta su script.

Para regenerar los recursos originales (opcional): `python tools/generar_sprites.py` (Pillow) y `python tools/generar_audio.py` (requiere `ffmpeg` con libvorbis).

Medir el tiempo de compilación en caliente:

```powershell
# cambia un comentario o una línea de src/main.rs y luego:
Measure-Command { cargo build }
```

## 5. Estructura del proyecto

```
motorGame/
├── Cargo.toml / Cargo.lock   # bevy = "0.20.1" + serde y toml directos desde el tranche 4 (sin crates nuevos)
├── assets/datos/partidas.toml # configuración de jugador, enemigos, oleadas y sprites
├── assets/sprites/           # jugador.png, enemigo.png, proyectil.png, particula.png
├── assets/audio/             # musica.ogg, disparo.ogg, impacto.ogg
├── src/main.rs               # tranche 4: config TOML, sprites, estados, pausa, UI, ECS, audio, partículas, récord y 15 pruebas
├── tools/generar_sprites.py  # regenera los PNG de assets/sprites (Pillow)
├── tools/generar_audio.py    # síntesis reproducible de los OGG (Python + ffmpeg)
├── tools/evidencia_tranche1.py
├── tools/evidencia_tranche2.py
├── tools/evidencia_tranche3.py
├── tools/evidencia_tranche4.py
├── evidencia/tranche1/       # RESULTADOS.md, capturas, GIF, logs (histórico, commit 8c93745)
├── evidencia/tranche2/       # RESULTADOS.md, capturas, GIFs, logs (histórico, commit 95a923a)
├── evidencia/tranche3/       # RESULTADOS.md, capturas, GIF, logs (histórico, commit 6d44412)
├── evidencia/tranche4/       # RESULTADOS.md, capturas 01..07, GIF, configs, logs, resumen y pruebas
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
- **Siguiente: Tranche 5 · 3D y empaque** (esperar indicación de Dani): escena 3D mínima sobre el mismo núcleo (cámara, un modelo, luz y movimiento), build release para Windows, prueba en navegador con Wasm y comparación de tamaño y rendimiento con la versión 2D.
- Revisa `git log --oneline -5` para ver los últimos commits.
