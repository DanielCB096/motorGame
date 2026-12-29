# Continuar el proyecto en otro equipo (Windows)

Guía paso a paso para ponerse a trabajar en `motorGame` desde otro PC con Windows.
Estado actual: **tranches 1 a 10 terminados y medidos**. El Tranche 10 añadió el jugador glTF CC0 (Knight) con animaciones en plataformas 3D, carga perezosa e interruptor para volver a la primitiva; está pendiente del visto bueno de Dani y **no hay Tranche 11 definido**.

Repositorio: <https://github.com/DanielCB096/motorGame>

## 1. Requisitos

- Windows 10/11 de 64 bits
- Git
- **Rust ≥ 1.97.1** (probado con **1.101.0**; Bevy 0.20.1 pide MSRV 1.97.1)
- **Visual Studio Build Tools** con la carga de trabajo **«Desarrollo para escritorio con C++»** (MSVC + Windows SDK). En la PC de referencia: VS Build Tools 2026 (MSVC 14.51) y Windows SDK 10.0.26100.0.
- Varios GB de disco libre (el `target/` con Bevy ocupa bastante; el ejecutable debug GNU del T7 pesó ~1,97 GiB y el release T10 188,40 MiB)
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
- Después, un cambio pequeño en `src/main.rs` tardó **2 min 15 s** en la PC de Dani (casi todo es el enlazado de MSVC del binario debug). En el PC de evidencia (Ryzen 7 5700X, Rust GNU) los builds incrementales del T10 fueron debug **15,9 s**, release **20,1 s** y Wasm **12,3 s** (en T9: debug 13,8 s, release 16,9 s, Wasm 10,5 s; en T8: debug 19,6 s, release 18,2 s, Wasm 9,4 s; en T7: debug 14,1 s, release 15,3 s, Wasm 8,9 s; en T6: debug 13,8 s, release 16,7 s, Wasm 9,4 s); en frío, los builds de referencia del T5 fueron release **5 min 56 s** y Wasm **4 min 41 s**. Son máquinas y toolchains distintos, no comparar 1:1.
- Si la compilación se queda sin memoria con 8 GB de RAM, limita los trabajos paralelos y reintenta:
  ```powershell
  $env:CARGO_BUILD_JOBS = "6"
  cargo build
  ```

**Qué debe pasar al ejecutar `cargo run`:**

- Se abre una ventana de 1280×720 titulada `Arena Bevy · Tranche 10 · MENU · RECORD 0 · NN FPS` con el menú principal: **JUGAR**, **ARENA 3D**, récord actual, controles y ayuda (y un aviso naranja si la configuración o el récord tienen algún problema).
- `Enter`, `Espacio`, el botón **JUGAR** o el mando (`A`/Sur o `Start`) inician la partida 2D. El botón **ARENA 3D** o la tecla `3` (también `3` del teclado numérico) entran a la arena 3D. Fondo azul oscuro, nave dorada, enemigos rojos y borde azul.
- Las oleadas, la vida, la velocidad, el daño, el puntaje, las partículas y los sprites se leen de `assets/datos/partidas.toml` **al arrancar**; el TOML afecta a las dos arenas. Para cambiar el balance basta editar ese TOML y relanzar, sin recompilar. `ARENA_BEVY_CONFIG_FILE` permite probar otro TOML. Si el archivo falla o tiene valores inválidos, se avisa y se usan los valores por defecto (20 enemigos en la oleada 1, 100 de vida, etc.).
- **2D:** `W A S D` o flechas mueven la nave; el ratón apunta y el clic izquierdo mantenido dispara; **Espacio** dispara con apuntado automático al enemigo más cercano. `Esc` o `P` pausan y reanudan; en pausa, `M` vuelve al menú.
- **3D:** la cámara es cenital inclinada y fija; `W A S D` o flechas mueven la nave por el plano XZ, el ratón apunta y el clic izquierdo dispara, y **Espacio** usa apuntado automático. El stick derecho del mando apunta; **Sur** o **RT** disparan. Los enemigos salen en oleadas, persiguen, dañan por contacto y sueltan partículas al morir. `Esc` o `P` pausan/reanudan; en pausa, `M` o **VOLVER AL MENU** salen. `R` o `Enter` reintentan desde **DERROTA**.
- HUD en ambas arenas: `VIDA NNN/100`, `OLEADA N | ENEMIGOS M` y `PUNTOS NNNNNN`. Al morir aparece **DERROTA** con puntos y récord; si se supera el récord sale **NUEVO RECORD**. El título de ventana indica `3D`, `PAUSA 3D` o `DERROTA 3D` cuando corresponde.
- El récord es común para 2D y 3D y se guarda en `%LOCALAPPDATA%\ArenaBevy\record.json` (con `.bak` del anterior). Para una prueba aislada puedes redirigirlo: `$env:ARENA_BEVY_RECORD_FILE = "C:\ruta\record_prueba.json"`.
- En consola se escribe `FPS: NN.N | estado=… | oleada=… | enemigos=… | pico=… | vida=… | puntos=… | record=… | particulas=…` cada segundo y no debe aparecer ningún `ERROR` ni `WARN` en una partida normal. Estados posibles: `menu`, `jugando`, `pausa`, `escena3d`, `pausa3d`, `derrota`, `derrota3d`.

> **Importante con los assets:** el juego busca `assets/` en este orden: `BEVY_ASSET_ROOT`, `CARGO_MANIFEST_DIR/assets`, `assets/` junto al `.exe` y `assets/` del proyecto fijado al compilar (fallback de desarrollo). `cargo run` define `CARGO_MANIFEST_DIR`. Para el paquete release, copia la carpeta `assets/` **junto al `.exe`** (lo hace `tools/empaquetar_windows.py`) o define `$env:BEVY_ASSET_ROOT = (Get-Location).Path`. Sin assets accesibles saldría `ERROR bevy_asset::server: Path not found: ...` y no se verían sprites ni se oirían audios. En Wasm, los assets se sirven por HTTP junto a `index.html` y la configuración es la embebida.

Para solo compilar en debug: `cargo build` → `target\debug\arena-bevy.exe`.
Para el release: `cargo build --release` → `target\release\arena-bevy.exe` y luego `python tools\empaquetar_windows.py`.

## 4. Comprobar que todo va bien (reproducir el tranche 10 y las regresiones)

```powershell
python -m pip install pillow numpy   # solo la primera vez (E2E y recorrido adaptativo)
cargo build
cargo test                           # 31 pruebas unitarias
$env:ARENA_BEVY_EVIDENCIA_SALIDA = (Join-Path (Get-Location).Path 'evidencia\tranche10\arena')
Remove-Item Env:ARENA_BEVY_EVIDENCIA_EXE -ErrorAction SilentlyContinue
Remove-Item Env:ARENA_BEVY_EVIDENCIA_SIN_MANIFEST -ErrorAction SilentlyContinue
python tools\evidencia_tranche6.py   # regresión arena T6–T10 (~40 s, 0 ERROR/0 WARN)
$env:ARENA_BEVY_EVIDENCIA_SALIDA = (Join-Path (Get-Location).Path 'evidencia\tranche10\plataformas2d')
python tools\evidencia_tranche8.py   # regresión plataformas 2D (~28 s, 0 ERROR/0 WARN)
Remove-Item Env:ARENA_BEVY_EVIDENCIA_SALIDA -ErrorAction SilentlyContinue
python tools\evidencia_tranche10.py  # E2E del caballero glTF (~25 s, 0 ERROR/0 WARN)
$env:ARENA_BEVY_EVIDENCIA_CONFIG = (Resolve-Path 'evidencia\tranche10\config_primitiva.toml').Path
$env:ARENA_BEVY_EVIDENCIA_SALIDA = (Join-Path (Get-Location).Path 'evidencia\tranche10\plataformas3d_primitiva')
python tools\evidencia_tranche9.py   # E2E con el modelo apagado (~24 s, 0 ERROR/0 WARN)
Remove-Item Env:ARENA_BEVY_EVIDENCIA_CONFIG -ErrorAction SilentlyContinue
Remove-Item Env:ARENA_BEVY_EVIDENCIA_SALIDA -ErrorAction SilentlyContinue
```

`tools/evidencia_tranche6.py` reutiliza las utilidades Win32 de `evidencia_tranche2.py`/`evidencia_tranche3.py` (mensajes dirigidos a la ventana y capturas `PrintWindow`, sin depender del foco). Hace dos ejecuciones del mismo binario:

1. **Por defecto:** menú T6 → `Enter` → 2D con 3 s de disparo asistido (debe haber bajas, puntos y partículas) → pausa 2D congelada → `M` al menú → `3` → arena 3D → 3 s de clic izquierdo apuntando con el ratón → `Espacio` + `D` 2,4 s (GIF `arena3d.gif`) → pausa 3D congelada → `P` reanuda → pausa de nuevo → clic en **VOLVER AL MENU** de la pausa → clic en **ARENA 3D** del menú → pausa → `M` → menú final. Debe acumular puntos y partículas en 2D y 3D y guardar el récord.
2. **Con `evidencia/tranche6/config_3d_prueba.toml`:** 8 enemigos en la oleada 1 de la arena 3D, bonus 100 y 25 puntos/baja; con disparo asistido pasa a la oleada 2 (12 enemigos), deja de disparar y debe llegar a **DERROTA 3D** con 300 puntos, récord 300 y **NUEVO RECORD**; `R` reintenta en la oleada 1, luego pausa y `M` al menú.

Debe terminar con `"error": null`, `errores_log` y `avisos_log` vacíos en las dos ejecuciones, códigos de salida 0, cierres con `WM_CLOSE` y dejar en `evidencia/tranche6/`:

  - `resumen.json`, `consola_1_default.log`, `consola_2_config3d.log`, `consola_limpia.log`;
  - `01_menu_tranche6.png`, `02_2d_inicio.png`, `03_2d_combate.png`, `04_2d_pausa.png`, `05_menu_tras_2d.png`, `06_3d_inicio.png`, `07_3d_raton.png`, `08_3d_combate.png`, `09_3d_pausa.png`, `10_menu_tras_3d.png`, `11_3d_por_boton.png`, `12_3d_oleada2.png`, `13_3d_derrota.png`, `14_3d_reintento.png`, `arena3d.gif`;
  - `record_run1.json(.bak)` y `record_run2.json(.bak)`, `config_3d_prueba.toml`, y las subcarpetas `release/` y `wasm/`.

`tools/evidencia_tranche8.py` hace una ejecución del mismo binario para el mini juego de plataformas: menú → `P` → nivel → salto/gravedad y **5/5 monedas** → meta → **NIVEL COMPLETADO** → botón **REINTENTAR** → pausa congelada → `P` reanuda → segundo recorrido 5/5 → fin → `R` reintenta → caída y reaparición → intento rápido → botón **VOLVER AL MENU** → pausa con **REANUDAR** → pausa con **VOLVER AL MENU** → pausa con `M` → menú. El recorrido lee la posición real del jugador en la captura (franja cian) para ajustar cuándo soltar `D`; no depende de tiempos fijos. El cursor se retira de los botones antes de pausar y la congelación se mide solo en la franja superior del HUD (tiempo/monedas/mejor), para no confundir el realce *hover* con movimiento. Debe dejar en `evidencia/tranche8/`: `resumen.json`, `consola_plataformas.log`, `consola_limpia.log`, `01_menu.png` … `09_menu_tras_fin.png`, `plataformas.gif`, `record_arena.json` (centinela 777) y `record_plataformas.json` (mejor tiempo). Resultado T8: debug 28,3 s y release 27,5 s, **0 ERROR/0 WARN**, código 0, `pausa_plataformas_congela=true`, `diferencia_hud_pausa_pct=0.0`, `caida_reaparece_e2e=true`, tres finalizaciones 5/5 y récord final 5.283 ms (debug) / 5.284 ms (release). El récord de arena permanece en 777.

`tools/evidencia_tranche9.py` es la E2E histórica del nivel 3D: menú → `4` → nivel con cámara inclinada y 6 bloques/5 monedas → recorrido adaptativo **5/5** usando la proyección en pantalla del jugador → meta → **NIVEL 3D COMPLETADO** → botón **VOLVER AL MENU** → pausa congelada → **REANUDAR** → pausa → **VOLVER AL MENU** → `4` → caída real al foso y reaparición → intento rápido → fin → `R` → pausa → `M` → menú. Deja en `evidencia/tranche9/`: `resumen.json`, `consola_plataformas3d.log`, `consola_limpia.log`, `01_menu.png` … `08_fin_rapido.png`, `plataformas3d.gif`, `record_arena.json`, `record_plataformas.json` y `record_plataformas_3d.json`. Resultado T9: debug 23,4 s y release 22,5 s, **0 ERROR/0 WARN**, código 0; dos finalizaciones 5/5 por pasada, récord 5.322 ms (debug) / 5.318 ms (release), `pausa_plataformas3d_congela=true`, `diferencia_hud_pausa_pct=0.0`, `caida_3d_reaparece_e2e=true`, botones y `R` OK. Los récords centinela de arena (777) y plataformas 2D (4321) permanecen intactos. En T10 se conserva y se usa con `config_primitiva.toml` para probar el interruptor apagado; acepta `Tranche (9|10)` y respeta el TOML inyectado con `ARENA_BEVY_EVIDENCIA_CONFIG`.

`tools/evidencia_tranche10.py` es la E2E actual del jugador glTF: menú Tranche 10 → `4` → espera en el log las **76 animaciones** y el modelo listo → confirma que la capa roja del caballero se ve en la captura inicial (solo para la espera; el recorrido usa `D` + `Space` cada 0,20 s) → **5/5 monedas** y meta → **NIVEL 3D COMPLETADO** → botón **VOLVER AL MENU** → segunda entrada: captura `Running_A` y `Jump_Idle`, pausa congelada, **REANUDAR**, pausa → **VOLVER AL MENU** → tercera entrada: caída real con `A` y reaparición, intento rápido, fin, `R`, pausa y `M` → menú. Deja en `evidencia/tranche10/`: `resumen.json`, `consola_plataformas3d.log`, `consola_limpia.log`, `01_menu.png` … `10_fin_rapido.png`, `plataformas3d.gif`, `record_arena.json`, `record_plataformas.json` y `record_plataformas_3d.json`. Resultado T10: debug 25,7 s y release 24,3 s, **0 ERROR/0 WARN**, código 0; dos finalizaciones 5/5 por pasada, récord 5.491 ms (debug) / 5.320 ms (release), `modelo_gltf_cargado=[{"animaciones": 76}]`, `modelo_gltf_listo_log=true`, `pausa_plataformas3d_congela=true`, `diferencia_hud_pausa_pct=0.0`, `caida_3d_reaparece_e2e=true`, botones y `R` OK. Los centinelas de arena (777) y plataformas 2D (4321) quedan intactos. El script conserva helpers adaptativos heredados de T9 que el flujo final no usa.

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
$env:ARENA_BEVY_EVIDENCIA_SALIDA = (Join-Path (Get-Location).Path 'evidencia\tranche10\arena\release')
$env:ARENA_BEVY_EVIDENCIA_SIN_MANIFEST = '1'
python tools\evidencia_tranche6.py
$env:ARENA_BEVY_EVIDENCIA_SALIDA = (Join-Path (Get-Location).Path 'evidencia\tranche10\plataformas2d\release')
python tools\evidencia_tranche8.py
$env:ARENA_BEVY_EVIDENCIA_SALIDA = (Join-Path (Get-Location).Path 'evidencia\tranche10\release')
python tools\evidencia_tranche10.py
$env:ARENA_BEVY_EVIDENCIA_CONFIG = (Resolve-Path 'evidencia\tranche10\config_primitiva.toml').Path
$env:ARENA_BEVY_EVIDENCIA_SALIDA = (Join-Path (Get-Location).Path 'evidencia\tranche10\plataformas3d_primitiva\release')
python tools\evidencia_tranche9.py
Remove-Item Env:ARENA_BEVY_EVIDENCIA_CONFIG -ErrorAction SilentlyContinue
```

Deben volver a dar `"error": null`, consola limpia y salida 0. Las pasadas release T10: arena 39,8 s, plataformas 2D 27,7 s, jugador glTF 24,3 s y primitiva 22,4 s; 60,0 FPS de media en 2D, plataformas 2D, jugador glTF con modelo y primitiva, 60,0 en la pasada principal de arena 3D y 59,6 en la segunda (mín. 56,9). El paquete T10 pesa **188,40 MiB** (ZIP **47,12 MiB**). `dist/` está ignorado por Git: el paquete se regenera, no se versiona.

### Prueba Wasm

```powershell
python tools\empaquetar_wasm.py      # usa el target/wasm que ya debe estar compilado
python -m pip install websockets
python tools\evidencia_wasm.py       # Chrome/Edge headless por DevTools Protocol (~27 s)
```

`python tools\evidencia_wasm.py` levanta su propio servidor HTTP local en `127.0.0.1`, abre Chrome headless con WebGL2 por SwiftShader y recorre menú → 2D → pausa → arena 3D (1,5 s de espera, 0,6 s de `W+D+Espacio`) → pausa 3D → menú. Debe dejar `evidencia/tranche6/wasm/resumen.json` con `"error": null`, `errores_consola: []`, `pausa3d_en_logs: true`, `menu_tras_pausa3d_en_logs: true`, y las capturas `01_menu_wasm.png` … `07_menu_final_wasm.png` y `wasm_escena3d.gif`. Los avisos `GPU stall due to ReadPixels` son de rendimiento del driver y no son errores. En Chrome headless sin sandbox se necesita permiso para iniciar el navegador; si falla al crear sus canales IPC, ejecuta la prueba desde una terminal normal, no desde un entorno aislado. El script se ajustó para una ráfaga corta porque a 4–6 FPS en SwiftShader una ráfaga larga deja morir al jugador antes de pausar.

También puedes probarlo a mano:

```powershell
python -m http.server 8000 --directory dist/arena-bevy-wasm
# abrir http://localhost:8000/ en Chrome o Edge
```

**Límites Wasm:** usa la configuración por defecto embebida (no lee el TOML), el récord queda en 0 y no se guarda, el audio necesita un clic/gesto del usuario y el sitio debe servirse por HTTP(S), no abrirse con `file://`. El sitio T10 pesa 126,16 MiB (`arena_bevy_bg.wasm` 122,45 MiB) e incluye `assets/modelos/knight.glb` y su licencia; el glTF se pide por HTTP al entrar por primera vez en plataformas 3D. Los FPS de la prueba headless (4–6) son con SwiftShader por software y **no** representan el rendimiento con GPU. No se repitió la prueba de navegador en T8, T9 ni T10 (la última es la de T6); no se probó en Edge/Firefox/Safari/móviles.

### Evidencia del Tranche 10 (jugador glTF CC0)

El Tranche 10 sustituye el cubo primitivo de las plataformas 3D por el **Knight** de KayKit Character Pack: Adventurers 1.0 (**CC0 1.0**, autor Kay Lousberg, commit `672074b73ba276876a19e8816ecdc5241817ab47`), con su licencia y trazabilidad en `assets/modelos/LICENCIA.md`.

- **Assets:** `assets/modelos/knight.glb` (3.659.532 B) + `LICENCIA.md` (2.004 B) = **3.661.536 B (3,49 MiB)**, por debajo de 5 MiB. GLB 2.0 autocontenido: textura PNG embebida, sin URIs externas, 15 mallas, 1 skin y **76 animaciones** con nombre (el README del pack dice 75; el archivo real contiene 76). En [`evidencia/tranche10/animaciones_glb.txt`](evidencia/tranche10/animaciones_glb.txt) está la lista con canales y duración.
- **Animaciones conectadas:** `Idle`, `Running_A` y `Jump_Idle`, con transiciones de 120 ms; `Idle` en el suelo quieto, `Running_A` en el suelo moviéndose y `Jump_Idle` en el aire. Las de daño/muerte (`Hit_A`, `Hit_B`, `Death_A`, `Death_B`), las poses y las de combate existen en el GLB pero **no están conectadas**. Se pausan con el juego y al salir del modo 3D.
- **Integración visual, no de física:** `src/modelo_jugador.rs` (258 líneas) carga el glTF de forma **perezosa** al entrar por primera vez en `Plataformas3d`, construye el `AnimationGraph` y marca el `AnimationPlayer` de la escena con `WorldInstanceReady`. `plataformas3d.rs` (538 líneas, +46) añade un pivote visual separado de la caja AABB: escala 0,62, pies al fondo de la caja y giro solo del pivote hacia la dirección de avance. **`plataformas_comun.rs` y la física no cambian**.
- **Interruptor:** `[plataformas_3d].usar_modelo_gltf = true` por defecto (`#[serde(default)]`, compatible con TOML antiguos). Con `false` se reconstruye el cubo y visor del T9; `evidencia/tranche10/config_primitiva.toml` es la configuración usada para probarlo.
- **Reuso:** `modelo_jugador.rs` nuevo; `config.rs` +6; `main.rs` +22; `hud.rs`, `inicio.rs` y `wasm/index.html` solo cambian el rótulo de versión. `arena2d.rs`, `arena3d.rs`, `audio.rs`, `comun.rs`, `mundo3d.rs`, `plataformas.rs`, `plataformas_comun.rs` y `record.rs` sin cambios. `Cargo.toml`/`Cargo.lock` intactos.
- **Pruebas:** **31/31** (30 previas + `asset_modelo_jugador_es_gltf_valido_y_tiene_animaciones`, estructural: cabecera GLB, 76 animaciones, licencia CC0/KayKit y < 5 MiB); `fmt --check` y `clippy --all-targets` limpios; 5.765 líneas / 202.803 bytes en 14 archivos (+332 / +11.938 sobre T9).
- **E2E del modelo:** debug 25,7 s y release 24,3 s, **0 ERROR / 0 WARN**, código 0; dos finalizaciones 5/5 por pasada, récord 5.491 ms (debug) / 5.320 ms (release); pausa congelada, botones, caída real con reaparición, `R`, `M`; centinelas 777/4321 intactos. El log confirma `76` animaciones y el modelo listo. La capa roja se usa solo para confirmar visibilidad al inicio; el recorrido de 5/5 usa `D` + `Space` cada 0,20 s. Capturas `01`–`10` y GIF de 14 fotogramas en [`evidencia/tranche10/`](evidencia/tranche10/).
- **Interruptor apagado:** E2E del T9 con `config_primitiva.toml`: debug 23,6 s y release 22,4 s, **0 ERROR / 0 WARN**, dos finalizaciones 5/5 por pasada, récord 5.321 / 5.334 ms; mismo flujo y récords. Evidencia en `evidencia/tranche10/plataformas3d_primitiva/` y `.../release/`.
- **Regresiones:** arena debug 40,2 s / release 39,8 s; plataformas 2D debug 28,3 s / release 27,7 s; **0 ERROR / 0 WARN** y código 0. Los scripts T6/T8 solo ampliaron la versión aceptada; el de T9 admite `Tranche (9|10)` y el TOML inyectado para la primitiva.
- **FPS VSync:** plataformas 3D con modelo **60,0** de media en debug (15 muestras, mín. 59,4, máx. 60,7) y release (15, mín. 59,9, máx. 60,0), frente a T9 (59,9 / 60,0); con primitiva 59,9 / 60,0. Arena 3D release: pasada principal 60,0 (mín. 59,8) y segunda 59,6 (mín. 56,9), reportada tal cual; el modelo no se carga en arena. No se optimizó a ciegas.
- **Release T10:** **197.550.499 B (188,40 MiB)**, +324.364 B (+0,16 %) sobre T9; ZIP **49.410.953 B (47,12 MiB)**, +1.217.755 B (+2,53 %) por el modelo CC0. Wasm compilado/empaquetado con 0 avisos; `.wasm` 122,45 MiB y sitio 126,16 MiB; no se probó en navegador.
- Detalle completo, tabla de reuso, decisiones, límites, capturas, GIF (`plataformas3d.gif`), logs, manifiestos y hashes en [`evidencia/tranche10/RESULTADOS.md`](evidencia/tranche10/RESULTADOS.md).

### Evidencia del Tranche 9 (plataformas 3D, histórica)

El Tranche 9 añade `src/plataformas3d.rs` (492 líneas): nivel de una pantalla con la cámara fija inclinada de la arena 3D, 6 plataformas-caja a distintas alturas/profundidades, 5 monedas, meta visible, jugador 3D (cubo + visor), luces y sombras del rig compartido. Se entra con `4`; `WASD`/flechas mueven en XZ y `Espacio` salta. El foso reaparece en el inicio y el récord de mejor tiempo se guarda en `record_plataformas_3d.json`, separado de arena y plataformas 2D.

- **Extracción a compartido:** `mundo3d.rs` (45 líneas) reúne cámara inclinada, luces/sombras, cubo y escala para arena 3D y plataformas 3D; `plataformas_comun.rs` (219 líneas) reúne cuerpo AABB (x, y, z), gravedad, salto, aterrizaje, monedas, meta, tiempo y formato para plataformas 2D y 3D. `arena3d.rs` baja a 724 líneas (-23) y `plataformas.rs` a 408 (-119). **0 líneas extraídas a `comun.rs`**; `arena2d.rs` y `audio.rs` no cambian.
- **Reuso:** `config.rs` +224 (sección opcional `[plataformas_3d]` con `#[serde(default)]`), `hud.rs` +79, `record.rs` +86, `main.rs` +27, `inicio.rs` +3; `audio.rs` reutiliza tal cual `salto/moneda/meta`. `Cargo.toml`/`Cargo.lock` intactos.
- **Pruebas:** 30/30 en verde (25 previas + 4 de física 3D + 1 de récord 3D); `fmt --check` y `clippy --all-targets` limpios; 5.433 líneas / 190.865 bytes en 13 archivos.
- **E2E de plataformas 3D:** debug 23,4 s y release 22,5 s, 0 ERROR/0 WARN, dos finalizaciones 5/5 por pasada, récord 5.322/5.318 ms; pausa congelada, botones, caída real con reaparición, `R`, `M` y botón VOLVER AL MENU; centinelas de arena y plataformas 2D intactos.
- **Regresiones:** arena debug 40,3 s y release 39,1 s; plataformas 2D debug 28,1 s y release 27,5 s; 0 ERROR/0 WARN y código 0 en todas. Los scripts T6/T8 solo cambiaron sus comprobaciones de versión del menú.
- **FPS:** arena 2D/3D ~60,0 de media (3D release principal 59,9, mín. 59,1; segunda pasada 60,0); plataformas 2D ~60,0; plataformas 3D debug 59,9 (13 muestras, mín. 59,6) y release 60,0 (16 muestras, mín. 59,8). No se optimizó a ciegas; se reportan los números.
- **Release T9:** 197.226.135 B (188,09 MiB), +387.871 B (+0,20 %) sobre T8; ZIP 45,96 MiB. Wasm compiló y se empaquetó con 0 avisos; `.wasm` 122,23 MiB y sitio 122,45 MiB; no se repitió la prueba de navegador.
- Detalle completo, tabla de reuso, decisiones, capturas, GIF (`plataformas3d.gif`), logs y manifiestos en [`evidencia/tranche9/RESULTADOS.md`](evidencia/tranche9/RESULTADOS.md).

### Evidencia del Tranche 8 (mini juego de plataformas)

El Tranche 8 añade `src/plataformas.rs` (527 líneas) con un nivel de una pantalla: suelo con un foso, 6 bloques, 5 monedas, meta visible, física AABB propia con gravedad/salto/aterrizaje y reaparecer al caer. Se entra con `P` en el menú; la pausa (`Esc/P`, `M` y botones) y el fin (`R/Enter`, **REINTENTAR**, **VOLVER AL MENU**) reutilizan el HUD y la máquina de estados. El récord es el mejor tiempo y se guarda en un archivo separado del de arena.

- **Reuso y cambios mínimos:** `config.rs` añade la sección opcional `[plataformas]` (los TOML de T4/T6 siguen cargando), `hud.rs` los estados/HUD/fin, `audio.rs` los SFX `salto/moneda/meta`, `record.rs` `RecordPlataformas` y `comun.rs` solo dos variantes de `EstadoJuego`. **No se extrajo código a `comun.rs` ni se tocaron `arena2d.rs`/`arena3d.rs`.** Sin dependencias nuevas.
- **Pruebas:** 25/25 en verde (17 previas + 7 de plataformas + 1 de récord separado); `fmt --check` y `clippy --all-targets` limpios; 4.398 líneas en 10 archivos.
- **E2E de plataformas:** debug 28,3 s y release 27,5 s, 0 `ERROR`/0 `WARN`, tres finalizaciones con 5/5 monedas, récord final 5.283 ms (debug) / 5.284 ms (release), pausa congelada, caída con reaparición, botones y récord de arena intacto.
- **Regresión de arena:** debug 40,5 s y release 39,1 s, 0 `ERROR`/0 `WARN`, ~60 FPS de media. El script `evidencia_tranche6.py` solo cambió dos comprobaciones de versión para aceptar `Tranche (6|7|8)`.
- **Release T8:** 196.838.264 B (187,72 MiB), +305.144 B (+0,16 %) sobre T7; ZIP 45,89 MiB. Wasm compiló y se empaquetó con 0 avisos, sin repetir la prueba de navegador; sitio 122,27 MiB.
- Detalle completo, tabla de reuso, decisiones, capturas, GIF, logs y manifiestos en [`evidencia/tranche8/RESULTADOS.md`](evidencia/tranche8/RESULTADOS.md).

### Evidencia del Tranche 7 (modularización)

El Tranche 7 no añadió una prueba nueva: reorganizó `src/main.rs` en 9 módulos (`main`, `inicio`, `config`, `comun`, `arena2d`, `arena3d`, `hud`, `audio`, `record`) sin cambiar comportamiento. `main.rs` bajó de 3.172 a 136 líneas; el módulo mayor, `arena3d.rs`, tiene 747. Las 17 pruebas siguen pasando y se repartieron junto a su código. Para reproducir su evidencia, reutiliza la E2E del T6 **sin modificar el script**, redirigiendo la salida:

```powershell
$env:ARENA_BEVY_EVIDENCIA_SALIDA = (Join-Path (Get-Location).Path 'evidencia\tranche7')
Remove-Item Env:ARENA_BEVY_EVIDENCIA_EXE -ErrorAction SilentlyContinue
Remove-Item Env:ARENA_BEVY_EVIDENCIA_SIN_MANIFEST -ErrorAction SilentlyContinue
python tools\evidencia_tranche6.py          # debe dar 17/17 aparte y esta E2E con 0 ERROR/0 WARN
```

Resultados de la pasada T7: debug 40,6 s y release 39,3 s, 0 `ERROR`/0 `WARN`, código 0; 2D **60,0 FPS** de media y 3D **59,9** en debug y release. Release T7: **196.533.120 B (187,43 MiB)**, **+78.577 B (+0,04 %)** sobre T6; ZIP 45,80 MiB. El perfil release no se tocó y Wasm compiló/empaquetó con 0 avisos (no se repitió la prueba de navegador). Detalle completo, árbol de líneas y logs en [`evidencia/tranche7/RESULTADOS.md`](evidencia/tranche7/RESULTADOS.md).

### Reproducir tranches anteriores (histórico)

- **Tranche 5 (commit `5b61626`):** demo 3D, release y Wasm originales. `tools/evidencia_tranche5.py` asume el menú/botón ESCENA 3D y el flujo de demo; **no aplica al código T6/T7/T8/T9**. Su evidencia está en `evidencia/tranche5/` y su prueba Wasm se conserva allí.
- **Tranche 4 (commit `ee5ea80`):** `python tools/evidencia_tranche4.py` en un worktree de ese commit (mismo exe con 3 configuraciones sin recompilar, 15 pruebas).
- **Tranche 3 (commit `6d44412`), 2 (`95a923a`) y 1 (`8c93745`):** sus scripts y assets están en sus commits; no ejecutarlos contra el árbol actual. Crear un worktree de cada commit (`git worktree add ..\motorGame-tranche5 5b61626`, etc.), compilar allí y ejecutar su script.

Para regenerar los recursos originales (opcional): `python tools/generar_sprites.py` (Pillow) y `python tools/generar_audio.py` (requiere `ffmpeg` con libvorbis); `python tools\generar_audio.py --solo-plataformas` genera solo `salto.ogg`, `moneda.ogg` y `meta.ogg`.

Medir el tiempo de compilación en caliente:

```powershell
# cambia un comentario o una línea de src/main.rs y luego:
Measure-Command { cargo build }
```

## 5. Estructura del proyecto

```
motorGame/
├── Cargo.toml / Cargo.lock   # bevy = "0.20.1" + serde y toml directos desde T4; sin cambios en T5/T6/T7/T8/T9/T10
├── assets/datos/partidas.toml # configuración 2D/3D y niveles de plataformas ([plataformas] y [plataformas_3d])
├── assets/modelos/           # knight.glb (Knight CC0, textura embebida) y LICENCIA.md (procedencia, hash y CC0)
├── assets/sprites/           # jugador.png, enemigo.png, proyectil.png, particula.png
├── assets/audio/             # musica.ogg, disparo.ogg, impacto.ogg, salto.ogg, moneda.ogg, meta.ogg
├── src/                      # T10: 5.765 líneas en 14 módulos; main.rs = 209 líneas
│   ├── main.rs               # módulos, recursos, plugins, estados y registro de sistemas
│   ├── inicio.rs             # arranque, cámara/fondo, UI/audio/sprites, limpieza y plugin_assets
│   ├── config.rs             # TOML ([plataformas] y [plataformas_3d], usar_modelo_gltf), validación y defaults + 7 pruebas
│   ├── comun.rs              # estados, componentes/recursos compartidos, geometría y cámaras + 1 prueba
│   ├── mundo3d.rs            # cámara fija inclinada, luces/sombras y cubo 3D compartidos con la arena 3D
│   ├── plataformas_comun.rs  # cuerpo AABB 3D, gravedad, salto, aterrizaje, monedas, meta y tiempo (2D/3D)
│   ├── plataformas.rs        # nivel de plataformas 2D sobre la lógica compartida + 7 pruebas
│   ├── plataformas3d.rs      # nivel 3D, cajas, monedas, meta, fin, récord, pivote visual y orientación + 4 pruebas
│   ├── modelo_jugador.rs     # T10: carga perezosa del glTF, AnimationGraph, Idle/Running_A/Jump_Idle y pausa
│   ├── arena2d.rs            # jugador, enemigos, disparo, oleadas, colisiones y partículas 2D + 2 pruebas
│   ├── arena3d.rs            # escena/arena 3D y combate; usa mundo3d.rs + 2 pruebas
│   ├── hud.rs                # HUD, menú, pausa, derrota, fin de plataformas, botones, entrada global y FPS
│   ├── audio.rs              # música/SFX, volúmenes y RecursosAudio + 1 prueba
│   └── record.rs             # récord de arena y récords separados de mejor tiempo 2D/3D + 6 pruebas
├── wasm/index.html           # plantilla de la página que carga wasm-bindgen
├── tools/generar_sprites.py  # regenera los PNG de assets/sprites (Pillow)
├── tools/generar_audio.py    # síntesis reproducible de los OGG (Python + ffmpeg)
├── tools/empaquetar_windows.py # release + assets -> dist/arena-bevy-windows(.zip)
├── tools/empaquetar_wasm.py  # wasm-bindgen + plantilla + assets -> dist/arena-bevy-wasm/
├── tools/evidencia_tranche1.py
├── tools/evidencia_tranche2.py
├── tools/evidencia_tranche3.py
├── tools/evidencia_tranche4.py
├── tools/evidencia_tranche5.py   # histórica: demo 3D T5
├── tools/evidencia_tranche6.py   # E2E de regresión (T6–T10)
├── tools/evidencia_tranche8.py   # E2E de regresión de plataformas 2D (recorrido adaptativo, pausa, récords)
├── tools/evidencia_tranche9.py   # E2E de plataformas 3D (T9; en T10 se usa con config_primitiva.toml)
├── tools/evidencia_tranche10.py  # E2E actual del jugador glTF (modelo, animaciones, pausa, caída, récord)
├── tools/evidencia_wasm.py       # prueba Chrome/Edge headless (T6/T7; no repetida en T8/T9/T10)
├── evidencia/tranche1/       # RESULTADOS.md, capturas, GIF, logs (histórico, commit 8c93745)
├── evidencia/tranche2/       # RESULTADOS.md, capturas, GIFs, logs (histórico, commit 95a923a)
├── evidencia/tranche3/       # RESULTADOS.md, capturas, GIF, logs (histórico, commit 6d44412)
├── evidencia/tranche4/       # RESULTADOS.md, capturas 01..07, GIF, configs, logs, resumen y pruebas
├── evidencia/tranche5/       # RESULTADOS.md histórico, capturas, release/, wasm/, logs (commit 5b61626)
├── evidencia/tranche6/       # RESULTADOS.md histórico, capturas 01..14, arena3d.gif, release/, wasm/, logs y config
├── evidencia/tranche7/       # RESULTADOS.md histórico, E2E, release/, logs, formato, manifiestos y arbol_src.txt
├── evidencia/tranche8/       # RESULTADOS.md histórico: plataformas 2D, regresiones, capturas, GIF, logs y manifiestos
├── evidencia/tranche9/       # RESULTADOS.md histórico: plataformas 3D, release/, plataformas2d/, arena/, capturas, GIF y logs
├── evidencia/tranche10/      # RESULTADOS.md actual: jugador glTF, release/, config_primitiva, regresiones, capturas, GIF y manifiestos
├── dist/                     # GENERADO y no versionado: arena-bevy-windows/, ZIP y arena-bevy-wasm/
├── PLAN.md                   # plan de tranches y riesgos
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
| Compilación en caliente lenta en la PC de Dani (~2 min) | Conocido: `link.exe` con el binario debug de 169 MB en MSVC. Hay propuestas para optimizarlo (`rust-lld`, `split-debuginfo`) pendientes de decidir; en el PC de evidencia GNU el debug pesa ~1,97 GiB y el release 188,40 MiB. |
| El paquete release no encuentra `assets` | Mantener la carpeta `assets/` junto a `arena-bevy.exe` (lo hace `empaquetar_windows.py`) o definir `BEVY_ASSET_ROOT`. No necesita `CARGO_MANIFEST_DIR`. |
| En la arena 3D no se ven enemigos al entrar | Es normal durante el primer instante: se despliegan con `intervalo_aparicion`; a 4–6 FPS (Wasm software) tardan varios segundos. |
| En plataformas 3D se ve el cubo cian en vez del caballero | Comprobar que `[plataformas_3d]` tiene `usar_modelo_gltf = true` (o no tiene la clave, porque el default es `true`) y que existe `assets/modelos/knight.glb` junto al juego. El paquete lo copia; con `false` el cubo es el comportamiento esperado. |
| El caballero no aparece al instante al entrar por primera vez | La carga del glTF es perezosa y asíncrona: empieza en `OnEnter(Plataformas3d)`. Esperar a `Modelo glTF del jugador listo` en el log; si nunca aparece, revisar que `assets/modelos/knight.glb` y `LICENCIA.md` estén completos. |
| La E2E del caballero no detecta la capa roja | Necesita la ventana de 1280×720 y el modelo ya visible; el script espera el log y deja ~1,8 s para el primer pintado. Comprobar el modelo/asset y repetir si fue un fallo transitorio de captura; no es un fallo de la lógica del juego. |
| En 3D el ratón apunta mal | La cámara es fija y el cursor se proyecta sobre el plano XZ; usar una ventana 16:9 de 1280×720 como la de la evidencia. Con ventanas redimensionadas el rayo sigue funcionando, pero el encuadre cambia. |
| El juego no dispara en 2D | Bug corregido en T6 (`Single<(&Camera, &GlobalTransform)>` sin filtrar la cámara 2D). Si reaparece, comprobar que el sistema `apuntar_y_disparar` filtra `With<Camara2dJuego>`. |
| Wasm no carga al abrir `index.html` directamente | Servir por HTTP: `python -m http.server 8000 --directory dist/arena-bevy-wasm` y abrir `http://localhost:8000/`. `file://` bloquea módulos ES y `fetch`. |
| `wasm-bindgen` falla por versión | Instalar/descargar exactamente la versión de `Cargo.lock` (0.2.131) o indicar el binario con `$env:WASM_BINDGEN_CLI`. |
| No suena el audio en el navegador | Es normal antes de interactuar: hacer clic sobre la página/juego para dar el gesto de usuario. |
| Chrome headless no arranca en un entorno aislado | Necesita crear canales IPC; ejecutar la prueba desde una terminal normal o con permisos suficientes. Si una pasada da `ERR_NO_BUFFER_SPACE` al cargar un `.ogg`, repetir; en la evidencia final no se reprodujo. |
| La prueba Wasm se queda en DERROTA antes de pausar | Con SwiftShader a 4–6 FPS la simulación avanza más despacio que las capturas. La prueba actual usa una ráfaga corta y pausa inmediatamente; no aumentar los tiempos de combate en software. |

## 8. Estado actual y siguiente paso

- **Tranche 1 · Base: terminado y medido** (28-dic-2026). Resultados en [`evidencia/tranche1/RESULTADOS.md`](evidencia/tranche1/RESULTADOS.md).
  - Compilación en frío 636,7 s + fetch 79,4 s; en caliente 136,3 s; 0 warnings/errores.
  - FPS medios 64,4 (16 muestras; mayoría 55–65), título y consola; VSync, build debug.
  - WASD y flechas verificados con teclado real; topes derecho y superior comprobados.
  - Mando implementado y compilado, **sin probar con mando físico**.
- **Tranche 2 · Núcleo 2D: terminado y medido** (28-dic-2026). Resultados en [`evidencia/tranche2/RESULTADOS.md`](evidencia/tranche2/RESULTADOS.md).
  - Cámara cenital fija, arena con límites, ECS con jugador/enemigos/proyectiles, colisiones círculo-círculo (proyectil con barrido), vida/daño, oleadas crecientes y HUD mínimo.
  - Evidencia final: oleada 7 con **110 enemigos activos simultáneos**, 61 muestras de FPS con **media 58,9**, 0 ERROR/0 WARN, salida 0; derrota y apuntado manual incluidos.
  - 4 pruebas unitarias en verde, `cargo fmt --check` y `cargo clippy --all-targets` sin advertencias.
  - Medido en otro PC Windows con Rust 1.101 GNU, sin cambiar dependencias. Mando sin probar físicamente.
- **Tranche 3 · Juego de prueba cerrado: terminado y medido** (28-dic-2026). Resultados en [`evidencia/tranche3/RESULTADOS.md`](evidencia/tranche3/RESULTADOS.md).
  - Menú, pausa con **REANUDAR** / **VOLVER AL MENÚ**, derrota con **NUEVO RÉCORD** y **REINTENTAR**, audio original, partículas y récord JSON atómico con `.bak`.
  - Evidencia E2E: menú → partida → pausa congelada → reanudar → derrota 150 puntos / NUEVO RECORD → reinicio → menú → relanzar con récord 150; 24 muestras de FPS con media 60,0; 9 pruebas.
  - Mando implementado, sin probar físicamente.
- **Tranche 4 · Herramientas y datos: terminado y medido** (28-dic-2026). Resultados en [`evidencia/tranche4/RESULTADOS.md`](evidencia/tranche4/RESULTADOS.md).
  - `assets/datos/partidas.toml` validado con fallback/aviso y sprites con nombres claros.
  - Mismo exe con tres configuraciones sin recompilar: 20 enemigos por defecto; config de prueba 8→12 enemigos, vida 60, 300 puntos; config inválida → aviso, WARN esperado y fallback. 15 pruebas.
  - `serde` y `toml` directos, sin crates nuevos. Límite: configuración se lee al arrancar.
- **Tranche 5 · 3D y empaque: terminado y medido** (29-dic-2026). Resultados en [`evidencia/tranche5/RESULTADOS.md`](evidencia/tranche5/RESULTADOS.md).
  - Escena 3D mínima (nave de 7 primitivas, luces, sombras, cámara de persecución, movimiento) con botón ESCENA 3D / tecla 3.
  - Release Windows empaquetado y probado sin `CARGO_MANIFEST_DIR`; sitio Wasm en Chrome headless. Evidencia:
    - Tamaño release T5 187,05 MiB (ZIP 45,73 MiB); escena 3D demo +0,25 MiB sobre T4 solo 2D.
    - 16 pruebas, `fmt`/`clippy` limpios; Wasm 0 errores de consola (4 avisos WebGL), FPS 4–6 con SwiftShader.
  - **Bug latente detectado y corregido en T6:** el disparo 2D usaba un `Single` de cámara sin filtro; con la llegada de la segunda cámara en T5 el sistema se omitía. En T5 la evidencia mostraba 0 partículas/puntos en 2D; en T6 el E2E muestra 120 puntos y 14 partículas.
- **Tranche 6 · Arena 3D jugable: terminado y medido** (29-dic-2026). Resultados en [`evidencia/tranche6/RESULTADOS.md`](evidencia/tranche6/RESULTADOS.md).
  - Cámara 3D cenital inclinada fija; la arena 3D reutiliza vida, oleadas, puntos, récord, TOML, pausa, HUD y estados. Enemigos, disparo con ratón o apuntado asistido, colisiones en XZ, partículas, pausa, derrota y reintento.
  - E2E debug (40,4 s) y release empaquetado sin `CARGO_MANIFEST_DIR` (39,4 s): **0 ERROR/0 WARN**, código 0. En 2D: 120 puntos y 14 partículas; en 3D: hasta 180 puntos y 21 partículas (debug) / 170 y 28 (release). Config de prueba: oleada 1→2, **DERROTA 3D** con 300 pts, récord 300 y **NUEVO RECORD**, `R` reintenta.
  - FPS de escritorio con VSync: 2D 60,0 de media en debug/release; 3D 59,9 de media en ambos. Release T6: **187,35 MiB** y ZIP 45,78 MiB; Wasm 121,95 MiB.
  - 17 pruebas unitarias en verde (nueva prueba de escala/límites 3D); `cargo fmt --check` y `cargo clippy --all-targets` limpios.
  - Wasm (Chrome 159 headless SwiftShader): menú → 2D → pausa → arena 3D (13 enemigos, 20 puntos) → pausa 3D → menú, 0 errores de consola, 4 avisos WebGL; `pausa3d` y menú posterior verificados en logs. FPS 4–6 por software.
  - Límites: un enemigo 3D, primitivas, hitboxes planas XZ, cámara fija, sin estrés de oleada 7 en 3D; mando sin probar físicamente; Wasm con configuración embebida, récord en 0, sitio grande y sin GPU real.
- **Tranche 7 · Modularizar `main.rs`: terminado y medido** (29-dic-2026). Resultados en [`evidencia/tranche7/RESULTADOS.md`](evidencia/tranche7/RESULTADOS.md).
  - `src/main.rs` bajó de **3.172 líneas / 116.495 bytes** a **136 líneas / 4.585 bytes**; quedó en 9 módulos (`main`, `inicio`, `config`, `comun`, `arena2d`, `arena3d`, `hud`, `audio`, `record`), 3.355 líneas totales y módulo mayor de 747 (`arena3d`). `inicio.rs` se añadió a la propuesta para sacar el arranque/limpieza del `main`.
  - Sin cambios de comportamiento, controles, números, config, textos ni récord; `Cargo.toml`/`Cargo.lock` sin tocar. Las **17 pruebas** se repartieron junto a su código y siguen en verde; `fmt --check` y `clippy` limpios.
  - Regresión con el mismo `tools/evidencia_tranche6.py`: debug 40,6 s y release empaquetado 39,3 s, 0 `ERROR`/0 `WARN`, código 0; 60,0 FPS de media en 2D y 59,9 en 3D en ambas pasadas. Pausa, botones, oleada 2, derrota/NUEVO RECORD y reintento, igual que T6.
  - Release: **196.533.120 B (187,43 MiB)**, `+78.577 B (+0,04 %)` sobre T6; ZIP 45,80 MiB. No se tocó el perfil release. Wasm compiló/empaquetó con 0 avisos; no se repitió la prueba de navegador.
- **Tranche 8 · Mini juego de plataformas: terminado y medido** (29-dic-2026). Resultados en [`evidencia/tranche8/RESULTADOS.md`](evidencia/tranche8/RESULTADOS.md).
  - Nuevo `src/plataformas.rs` (527 líneas) con nivel de una pantalla: suelo, 6 bloques, 5 monedas, meta, gravedad, salto, aterrizaje, caída con reaparición, tiempo y récord de mejor tiempo. Entrada con `P`; sin tercer botón en el menú.
  - Reuso: `config.rs` (+178 líneas, sección opcional `[plataformas]`), `hud.rs` (+174), `audio.rs` (+41, SFX nuevos), `record.rs` (+88, récord separado), `comun.rs` (+3, dos estados). `arena2d.rs`/`arena3d.rs` intactos, **0 líneas extraídas a `comun.rs`**; sin dependencias nuevas.
  - **25/25 pruebas** (17 previas + 7 de plataformas + 1 de récord), `fmt`/`clippy` limpios; 4.398 líneas / 155.716 bytes en 10 archivos.
  - E2E plataformas debug 28,3 s y release 27,5 s: tres finalizaciones 5/5, récord 5.283/5.284 ms, pausa congelada, caída/reaparición, botones y récord de arena centinela 777 intacto; **0 ERROR/0 WARN**, código 0. Regresión arena debug 40,5 s y release 39,1 s, 0 ERROR/0 WARN, ~60 FPS de media.
  - Release T8 **196.838.264 B (187,72 MiB)**, +305.144 B (+0,16 %) sobre T7; ZIP 45,89 MiB. Wasm compilado/empaquetado con 0 avisos (122,27 MiB de sitio); no se repitió la prueba de navegador.
- **Tranche 9 · Plataformas 3D: terminado y medido** (29-dic-2026). Resultados en [`evidencia/tranche9/RESULTADOS.md`](evidencia/tranche9/RESULTADOS.md).
  - Nuevo `src/plataformas3d.rs` (492 líneas) con cámara fija inclinada, luces/sombras, 6 cajas, 5 monedas, meta visible, jugador 3D, caída con reaparición y récord de mejor tiempo propio. Entrada con `4`; `WASD`/flechas en el plano y `Espacio` para saltar.
  - Extracción a compartido: `mundo3d.rs` (45 líneas; cámara, luces/sombras, cubo y escala) y `plataformas_comun.rs` (219 líneas; física AABB x/y/z, salto, monedas, meta, tiempo y formato) usados por arena 3D y plataformas 2D/3D. `arena3d.rs` queda en 724 líneas y `plataformas.rs` en 408; **0 líneas a `comun.rs`**; `audio.rs`/`arena2d.rs` intactos. `config.rs` +224, `hud.rs` +79, `record.rs` +86. Sin dependencias nuevas.
  - **30/30 pruebas** (25 previas + 4 de física 3D + 1 de récord 3D), `fmt`/`clippy` limpios; 5.433 líneas / 190.865 bytes en 13 archivos.
  - E2E 3D debug 23,4 s y release 22,5 s: dos finalizaciones 5/5, récord 5.322/5.318 ms, pausa congelada, botones, caída real con reaparición, `R`/`M`; **0 ERROR/0 WARN**, código 0. Regresiones arena debug 40,3 s / release 39,1 s y plataformas 2D debug 28,1 s / release 27,5 s, todas limpias.
  - FPS VSync: arena 2D/3D ~60,0 de media (3D release principal 59,9, mín. 59,1; segunda pasada 60,0); plataformas 2D ~60,0; plataformas 3D debug 59,9 (13 muestras, mín. 59,6) y release 60,0 (16 muestras, mín. 59,8). No se optimizó a ciegas; se reportan los números.
  - Release T9 **197.226.135 B (188,09 MiB)**, +387.871 B (+0,20 %) sobre T8; ZIP 45,96 MiB. Wasm compilado/empaquetado con 0 avisos (sitio 122,45 MiB); no se repitió la prueba de navegador.
  - **Estado:** aprobado por Dani; dio paso al Tranche 10.
- **Tranche 10 · Jugador glTF CC0 (Knight): terminado y medido** (29-dic-2026). Resultados en [`evidencia/tranche10/RESULTADOS.md`](evidencia/tranche10/RESULTADOS.md).
  - `assets/modelos/knight.glb` (Knight de KayKit Character Pack: Adventurers 1.0, **CC0 1.0**, commit `672074b7`, 3.659.532 B) + `LICENCIA.md` (2.004 B) = **3.661.536 B (3,49 MiB)**. GLB 2.0 autocontenido con textura PNG embebida y **76 animaciones**. Solo se conectaron `Idle`, `Running_A` y `Jump_Idle`; las de daño/muerte están disponibles pero sin conectar.
  - `src/modelo_jugador.rs` (258 líneas) carga el glTF de forma **perezosa** al entrar por primera vez en plataformas 3D, construye el `AnimationGraph`, marca el `AnimationPlayer` con `WorldInstanceReady`, conecta las tres animaciones (transiciones de 120 ms) y las pausa con el juego. `plataformas3d.rs` (538 líneas, +46) usa un pivote visual separado de la caja física; la caja, la física y los objetivos no cambian. `config.rs` +6 (`usar_modelo_gltf = true` por defecto), `main.rs` +22; `hud.rs`, `inicio.rs` y `wasm/index.html` solo cambian el rótulo de versión; `arena2d.rs`, `arena3d.rs`, `audio.rs`, `comun.rs`, `mundo3d.rs`, `plataformas.rs`, `plataformas_comun.rs` y `record.rs` no cambian. Sin dependencias nuevas.
  - **31/31 pruebas** (30 previas + la del GLB: estructura, 76 animaciones, licencia y < 5 MiB); `fmt`/`clippy` limpios; 5.765 líneas / 202.803 bytes en 14 archivos (+332 / +11.938 sobre T9).
  - E2E del modelo debug 25,7 s y release 24,3 s: dos finalizaciones 5/5, récord 5.491/5.320 ms, modelo cargado con 76 animaciones y listo, `pausa_plataformas3d_congela=true`, `diferencia_hud_pausa_pct=0.0`, `caida_3d_reaparece_e2e=true`, botones/`R`/`M`; **0 ERROR/0 WARN**, código 0. Centinelas 777/4321 intactos.
  - Interruptor apagado (`config_primitiva.toml`): E2E del T9 debug 23,6 s y release 22,4 s, dos finalizaciones 5/5, récord 5.321/5.334 ms, **0 ERROR/0 WARN**. Regresiones: arena debug 40,2 s / release 39,8 s; plataformas 2D debug 28,3 s / release 27,7 s; todas limpias.
  - FPS VSync: plataformas 3D con modelo **60,0 de media en debug (15 muestras, mín. 59,4) y release (15, mín. 59,9)**, frente a T9 (59,9/60,0); con primitiva 59,9/60,0. Arena 3D release: principal 60,0 (mín. 59,8) y segunda 59,6 (mín. 56,9), reportada tal cual; el modelo no se carga en arena.
  - Release T10 **197.550.499 B (188,40 MiB)**, +324.364 B (+0,16 %) sobre T9; ZIP **49.410.953 B (47,12 MiB)**, +1.217.755 B (+2,53 %) por el modelo y la licencia. Wasm compilado/empaquetado con 0 avisos (`.wasm` 122,45 MiB, sitio 126,16 MiB); no se probó en navegador. Límites: solo Knight, solo 3 animaciones conectadas, test del GLB estructural sin ventana, E2E con la capa roja solo como espera inicial.
  - **Estado:** pendiente del visto bueno de Dani.
- **Siguiente:** no hay Tranche 11 definido. El Tranche 10 está pendiente del visto bueno de Dani. Esperar indicaciones antes de abrir otra fase. Ideas posibles en [`README.md`](README.md): conectar más animaciones del caballero, ampliar plataformas 2D/3D, pulir arena 3D, récord Wasm en `localStorage`, reducir el sitio Wasm, assets embebidos y CI.
- Revisa `git log --oneline -5` para ver los últimos commits.
