# Evidencia · Tranche 5 (3D y empaque)

Fecha: 29 de diciembre de 2026 (hora local; los logs UTC son del 29-dic-2026).
Se midió en el mismo PC Windows que los tranches 2–4, con Rust 1.101.0 y el objetivo GNU.

## Entorno y herramientas

- **PC:** AMD Ryzen 7 5700X (8 núcleos) · 31,9 GiB de RAM · NVIDIA GeForce RTX 4060 (driver 610.88) · Windows 11 Pro, kernel 26300 · Vulkan.
- **Rust:** 1.101.0, `stable-x86_64-pc-windows-gnu`. Se añadió el target `wasm32-unknown-unknown` con rustup (fuera del repositorio).
- **Bevy:** 0.20.1 con features por defecto. **No cambió `Cargo.toml` ni `Cargo.lock` en el tranche 5**: no hay crates nuevos.
- **Wasm:** CLI `wasm-bindgen` **0.2.131** (misma versión que `Cargo.lock`), ejecutada con `--target web --out-name arena_bevy --no-typescript`.
- **Navegador de la prueba:** Google Chrome **159.0.8154.113**, modo `headless=new`, **WebGL2 sobre SwiftShader (software)**. No se usó la RTX 4060 para el render del navegador.
- **Python de la evidencia:** 3.14.7 + Pillow + `websockets` (este último solo para hablar con Chrome por DevTools Protocol).

## Qué se implementó

### 1. Escena 3D mínima

- Nuevo estado `EstadoJuego::Escena3d` y pantalla `Pantalla::Escena3d`. Se entra desde el menú con el botón **ESCENA 3D**, con la tecla `3` (o `3` del teclado numérico), y se vuelve con `Esc` o `M`.
- **Cámara 3D** propia (`Camera3d`, inicialmente inactiva) con `AmbientLight` azulado de brillo 180, posición inicial `(0, 6, 11)` mirando al origen. La cámara 2D sigue siendo la de la partida 2D.
- Al cambiar de estado se activa una sola cámara y se mueve el marcador `IsDefaultUiCamera` a la cámara activa; así el HUD/menú 2D y el overlay 3D se dibujan con la cámara correcta. En la primera versión olvidé desactivar la otra cámara y la pantalla quedaba azul; se corrigió y se comprobó que ya no hay avisos de orden de cámaras.
- **Nave:** raíz `Nave3D` con 7 piezas cúbicas (`Mesh3d` + `MeshMaterial3d<StandardMaterial>`): cuerpo, morro, dos alas, dos motores y cabina. La raíz tiene `Visibility::default()` para que Bevy no avise de componentes de visibilidad faltantes en la jerarquía.
- **Escenario:** suelo de 36 × 0,3 × 30, cuatro balizas azules, luz direccional de 12 000 lúmenes con sombras y luz puntual azul (intensidad 1 200 000, alcance 28, sin sombras).
- **Movimiento:** WASD/flechas (o stick/cruceta del mando) en el plano XZ a 7,5 unidades/s, con topes ±10,5 en X y ±8,0 en Z. La nave gira sobre Y hacia la dirección de avance (el morro es −Z); la cámara 3D la sigue con interpolación y `look_at`.
- La escena 3D es una **demostración independiente**: no es una arena de combate 3D ni comparte enemigos, disparos, colisiones, vida o puntaje con la partida 2D. Al salir se desespawnea todo (`EntidadEscena3d`).

### 2. Build release de Windows y empaquetado

- `cargo build --release` genera `target/release/arena-bevy.exe`. Se añadió `tools/empaquetar_windows.py`, que copia el ejecutable y los assets a `dist/arena-bevy-windows/`, escribe `LEEME.txt`, `SHA256SUMS.txt` y crea `dist/arena-bevy-windows.zip`.
- **Prioridad de assets del juego:** `BEVY_ASSET_ROOT` → `CARGO_MANIFEST_DIR/assets` → `assets/` junto al `.exe` → `assets/` del proyecto fijado al compilar. El paquete final se probó **sin `CARGO_MANIFEST_DIR`**, con el `.exe` y su carpeta `assets/` en `dist/arena-bevy-windows/`; encontró todos los recursos y superó el E2E completo.
- `dist/` está ignorado por Git: los binarios y el ZIP se regeneran con los scripts del repositorio.

### 3. WebAssembly

- En `wasm32` no hay sistema de archivos síncrono: `ConfigJuego::cargar` usa los valores por defecto embebidos (idénticos al TOML por defecto) y `Record::cargar` no lee ni escribe; en el navegador el récord se muestra en **0** y no se persiste. `tools/empaquetar_wasm.py` y `wasm/index.html` generan un sitio estático con `wasm-bindgen --target web`.
- El código de disco (`validar`, `ErrorGuardado`, `extraer_entero_json`, `leer_guardado`) y los imports asociados quedan bajo `#[cfg(not(target_arch = "wasm32"))]`. El primer build Wasm dio 4 avisos de código muerto; tras aislarlos, el build final quedó con **0 avisos**.
- Se añadió `plugin_assets()`: en Wasm usa `AssetMetaCheck::Never`, porque no existen archivos `.meta` en el sitio y Bevy generaba 404 al sondearlos. En Windows se mantiene la comprobación por defecto. El `index.html` incluye un favicon vacío para evitar el 404 de `favicon.ico`.
- La página se sirve por HTTP local (los módulos ES y `fetch` no funcionan abriendo el archivo con `file://`). El audio del navegador necesita un gesto del usuario; la prueba usa `--autoplay-policy=no-user-gesture-required` en Chrome headless.

## Tiempos de compilación

| Concepto | Tiempo | Notas |
| --- | --- | --- |
| **Release Windows en frío** (primer build completo de T5, 576 crates + juego) | **356,8 s** (5 min 57 s; Cargo: `Finished … in 5m 56s`) | 0 warnings, 0 errores; [`compilacion_release_frio.log`](compilacion_release_frio.log) |
| **Release Windows incremental final** (solo `arena-bevy`, tras los ajustes finales) | **15,2 s** (Cargo: 14,83 s) | 0 warnings, 0 errores; [`compilacion_release.log`](compilacion_release.log) |
| **Wasm en frío** (target Wasm limpio, build final) | **281,9 s** (4 min 42 s; Cargo: `Finished … in 4m 41s`) | **0 warnings**, 0 errores; [`compilacion_wasm.log`](compilacion_wasm.log) |
| **Wasm incremental** durante el desarrollo | 7,9–10,6 s | Solo `arena-bevy`; logs intermedios no se conservan como evidencia final |
| **Debug incremental final** (solo `arena-bevy`) | 15,2 s (Cargo: 15,22 s) | 0 warnings; [`compilacion_debug_final.log`](compilacion_debug_final.log) |
| **Pruebas unitarias** (`cargo test --offline`) | 12,5 s (Cargo: 12,48 s) | **16 pruebas, 0 fallos**; [`pruebas_unitarias.log`](pruebas_unitarias.log) |
| **Baseline T4 release** (commit `ee5ea80`, en frío tras `cargo clean --release -p arena-bevy`) | **371,5 s** (Cargo: `Finished … in 6m 11s`) | 0 warnings; se usó solo para comparar tamaño; [`compilacion_release_t4_base.log`](compilacion_release_t4_base.log) |

`cargo fmt --check` y `cargo clippy --all-targets` terminan limpios; el log de clippy es [`clippy.log`](clippy.log).

## Evidencia E2E de escritorio

`python tools/evidencia_tranche5.py` lanza el ejecutable, le envía mensajes Win32 dirigidos a la ventana (sin depender del foco) y captura con `PrintWindow` (`PW_RENDERFULLCONTENT`). El flujo es:

1. menú T5 con los botones **JUGAR** y **ESCENA 3D**;
2. `Enter` → partida 2D → combate con `D` + `Espacio` → `Esc` (pausa) → se comprueba que oleada y enemigos quedan congelados durante 1,15 s → `M` vuelve al menú;
3. `3` → escena 3D → se mantiene `W` + `D` durante 2 s → `Esc` vuelve al menú;
4. clic real con mensajes de ratón en el botón **ESCENA 3D** → entra de nuevo a la escena 3D → `Esc` → menú → cierre con `WM_CLOSE`.

### Pasada con el binario debug (`target/debug/arena-bevy.exe`)

- **Duración:** 18,8 s. **SHA-256 del exe:** `d2fe7253c65edec66c8790bcefdf0204d04895953cf4336dd1326045d910861d`.
- **Salida:** código **0**, cierre limpio (`cierre_forzado=false`), **0 `ERROR` y 0 `WARN`** en la consola ([`consola_limpia.log`](consola_limpia.log), [`resumen.json`](resumen.json)).
- **3D por tecla y por botón:** ambos títulos son `Arena Bevy · Tranche 5 · ESCENA 3D · 60 FPS`.
- **Movimiento 3D:** el porcentaje de píxeles que cambian entre la captura inicial y la captura tras `W+D` es **19,76 %**; el GIF [`escena3d.gif`](escena3d.gif) tiene 8 fotogramas.
- Capturas: [`01_menu_tranche5.png`](01_menu_tranche5.png), [`02_partida_2d.png`](02_partida_2d.png), [`03_combate_2d.png`](03_combate_2d.png), [`04_pausa.png`](04_pausa.png), [`05_menu_tras_2d.png`](05_menu_tras_2d.png), [`06_escena3d_inicio.png`](06_escena3d_inicio.png), [`07_escena3d_movida.png`](07_escena3d_movida.png), [`08_menu_tras_3d.png`](08_menu_tras_3d.png), [`09_escena3d_por_boton.png`](09_escena3d_por_boton.png).

### Pasada con el paquete release (sin `CARGO_MANIFEST_DIR`)

- **Ejecutable probado:** `dist/arena-bevy-windows/arena-bevy.exe`, lanzado con `cwd` en su propia carpeta y sin `CARGO_MANIFEST_DIR`; los assets se encontraron junto al `.exe`.
- **Duración:** 18,1 s. **SHA-256 del exe:** `3e9a53cea663ddaec3473b0b557cbe25534ad1e72461960a1f4fafd2ed89faa8`. **Tamaño:** 196 140 766 bytes (**187,05 MiB**).
- **Salida:** código **0**, cierre limpio, **0 `ERROR` y 0 `WARN`** ([`release/consola_limpia.log`](release/consola_limpia.log), [`release/resumen.json`](release/resumen.json)).
- **Movimiento 3D:** 19,66 % de píxeles cambiados; [`release/escena3d.gif`](release/escena3d.gif) con 8 fotogramas. Capturas en [`release/`](release/): `01_…` a `09_…`.

### FPS de las pasadas de escritorio

VSync activo (límite ~60 FPS), ventana de 1280×720, build debug/release GNU. Las muestras son las líneas `FPS: … | estado=…` que escribe el juego una vez por segundo; son pasadas cortas, no una prueba de estrés.

| Estado | Debug: muestras · mín / media / máx | Release empaquetado: muestras · mín / media / máx |
| --- | --- | --- |
| Menú (incluye el arranque) | 4 · 22,7 / 50,8 / 60,3 | 4 · 46,4 / 56,6 / 60,1 |
| Partida 2D (`jugando`) | 4 · 59,8 / **60,0** / 60,1 | 4 · 59,9 / **60,0** / 60,0 |
| Pausa | 2 · 60,0 / 60,0 / 60,0 | 2 · 60,0 / 60,0 / 60,0 |
| Escena 3D (`escena3d`) | 6 · 57,7 / **59,4** / 60,2 | 6 · 59,9 / **60,0** / 60,1 |

Con VSync, la escena 3D no muestra una caída medible frente a la partida 2D en esta pasada corta. La media del menú está afectada por las primeras muestras de inicialización (22,7 FPS en debug), como en tranches anteriores.

## Comparación de tamaño con la versión 2D

Se compiló el commit del tranche 4 (`ee5ea80`, solo 2D) con el mismo perfil release, el mismo compilador GNU y las mismas dependencias. El baseline se reconstruyó en un worktree con `CARGO_TARGET_DIR` compartido y `cargo clean --release -p arena-bevy` para forzar una compilación real; datos en [`baseline_t4_release.json`](baseline_t4_release.json).

| Artifact | Tamaño | SHA-256 |
| --- | --- | --- |
| T4 release (solo 2D, commit `ee5ea80`) | 195 875 255 bytes (**186,80 MiB**) | `ff043c4eb62f8aa0625f510a1cb9dffe8428c9e6954cf2c89c68ee4049375357` |
| **T5 release (2D + escena 3D)** | 196 140 766 bytes (**187,05 MiB**) | `3e9a53cea663ddaec3473b0b557cbe25534ad1e72461960a1f4fafd2ed89faa8` |
| **Diferencia T5 − T4** | **+265 511 bytes (+0,25 MiB, +0,14 %)** | — |
| T5 debug (GNU, sin optimizar) | 2 064 013 461 bytes (**1 968,40 MiB**) | `d2fe7253c65edec66c8790bcefdf0204d04895953cf4336dd1326045d910861d` |
| Paquete ZIP de Windows (exe + assets + LEEME + checksums) | 47 952 209 bytes (**45,73 MiB**) | — |
| Sitio Wasm completo (HTML + JS + wasm + 8 assets) | 127 594 047 bytes (**121,68 MiB**) | — |

La escena 3D añade solo **0,25 MiB** al ejecutable release: Bevy ya incluía el render 3D por las features por defecto, así que el coste es el código propio de la escena. El binario debug GNU de T5 pesa ~10,5 veces más que el release final; esto es una comparación de perfiles, no de versiones. Un ZIP de 45,73 MiB es el tamaño descargable del paquete Windows; no se aplicó compresión UPX ni LTO.

## Evidencia Wasm en navegador

`python tools/empaquetar_wasm.py` ejecutó `wasm-bindgen 0.2.131` y dejó el sitio en `dist/arena-bevy-wasm/` (ignorado por Git). `python tools/evidencia_wasm.py` levantó un servidor HTTP local en `127.0.0.1`, abrió Chrome headless y recorrió el flujo con eventos de teclado/ratón de DevTools Protocol:

menú → `Enter` (2D) → `Esc` (pausa) → `M` (menú) → `3` (3D) → mantener `W+D` (vuelo) → `Esc` (menú).

- **Resultado final:** `"error": null`, **0 errores de consola**, los 7 estados esperados completados, código de salida 0 del script. Resumen: [`wasm/resumen.json`](wasm/resumen.json); log del navegador: [`wasm/navegador.log`](wasm/navegador.log).
- **Capturas del canvas (1280×720):** [`wasm/01_menu_wasm.png`](wasm/01_menu_wasm.png), [`wasm/02_partida_2d_wasm.png`](wasm/02_partida_2d_wasm.png), [`wasm/03_pausa_wasm.png`](wasm/03_pausa_wasm.png), [`wasm/04_escena3d_wasm.png`](wasm/04_escena3d_wasm.png) y el GIF de vuelo [`wasm/wasm_escena3d.gif`](wasm/wasm_escena3d.gif) (5 fotogramas).
- **Avisos:** 4 avisos de rendimiento del driver WebGL (`GPU stall due to ReadPixels`), no errores. Se repitieron una vez durante las capturas; no impiden jugar.
- **Tamaños:** `arena_bevy_bg.wasm` **121,49 MiB** (127 389 058 bytes, SHA-256 `7b15267f…e6f89d3f`), `arena_bevy.js` **0,11 MiB** (118 691 bytes), `index.html` 1928 bytes; sitio completo **121,68 MiB**. El `.wasm` sin `wasm-bindgen` medía 114,88 MiB.
- **FPS Wasm (SwiftShader software, no GPU):** menú 4,9 de media (4 muestras; 4,0–6,9), partida 2D 4,7 (3; 4,1–5,8), pausa 4,1 (2; 4,0–4,2), escena 3D 4,4 (15; 4,0–5,9). **No son representativos de una GPU real**; sirven para demostrar que el juego carga y responde en el navegador, no para comparar rendimiento con el build nativo.
- **Repetición:** una pasada intermedia falló al cargar `assets/audio/impacto.ogg` con `net::ERR_NO_BUFFER_SPACE` de Chrome; las dos pasadas siguientes con el mismo sitio terminaron con 0 errores. Se documenta como fallo transitorio del entorno headless, no reproducido en el juego.

### Límites honestos de Wasm

- En el navegador se usan los **valores por defecto embebidos**; no se lee `assets/datos/partidas.toml`. Cambiar el TOML no afecta a Wasm.
- **El récord no se lee ni se guarda** en Wasm: el menú muestra 0 durante toda la sesión. No hay `localStorage` ni IndexedDB.
- El sitio debe servirse por **HTTP(S)**; abrir `index.html` con `file://` falla al cargar módulos.
- Se probó **solo Chrome headless con SwiftShader**. No se probaron Edge, Firefox, Safari, móviles ni una GPU acelerada en el navegador.
- El audio necesita interacción del usuario en un navegador normal; la prueba headless relajó esa política.
- Faltan `wasm-opt`/`trunk` y no se aplicó compresión Brotli/gzip al sitio; el `.wasm` es grande (121,49 MiB).

## Pruebas unitarias

`cargo test --offline` → **16 passed; 0 failed** ([`pruebas_unitarias.log`](pruebas_unitarias.log)). Se añadió una prueba a las 15 del tranche 4:

- `rotacion_nave_3d_apunta_en_la_direccion_de_movimiento`: comprueba que el morro (−Z) de la nave queda alineado con las direcciones cardinales y una diagonal tras aplicar `rotacion_hacia_3d`.

Las 15 pruebas de configuración, oleadas, colisiones, sprites, audio y récord siguen pasando. `cargo fmt --check` y `cargo clippy --all-targets` terminan sin advertencias.

## Archivos de evidencia

| Archivo o carpeta | Contenido |
| --- | --- |
| `01_…` a `09_….png`, `escena3d.gif` | Capturas y GIF de la pasada debug: menú, 2D, combate, pausa, menús y escena 3D (inicio, movimiento y entrada por botón) |
| `consola_tranche5.log`, `consola_limpia.log` | Log crudo y limpio (sin ANSI) de la pasada debug |
| `resumen.json` | Hash del exe debug, títulos, FPS por estado, diferencia visual, cierre, errores/avisos y capturas |
| `release/` | Misma evidencia de la pasada contra el paquete release sin `CARGO_MANIFEST_DIR` |
| `wasm/` | Capturas, GIF, `resumen.json`, `navegador.log` y hashes del sitio Wasm |
| `compilacion_release_frio.log`, `compilacion_release.log`, `compilacion_debug_final.log`, `pruebas_unitarias.log`, `clippy.log` | Logs de compilación y verificación |
| `compilacion_wasm.log` | Build Wasm final en frío, 0 avisos |
| `compilacion_release_t4_base.log`, `baseline_t4_release.json` | Baseline T4 release solo 2D usado para comparar tamaños |
| `empaquetado_windows.json`, `empaquetado_wasm.json`, `SHA256SUMS_windows.txt` | Manifiestos de los paquetes generados (los binarios/ZIP/sitio están en `dist/`, ignorado por Git) |

## Criterios del tranche 5

| Requisito del plan | Estado |
| --- | --- |
| Escena 3D mínima sobre el mismo núcleo: cámara, modelo, luz, movimiento | Sí: nave de 7 primitivas, cámara 3D con seguimiento, luz direccional con sombras, luz puntual, suelo y balizas; movimiento en XZ, giro y cámara; capturas y prueba unitaria de orientación. Es una escena de demostración, no una arena 3D jugable. |
| Build release para Windows | Sí: `target/release/arena-bevy.exe` de 187,05 MiB; empaquetado con assets, ZIP de 45,73 MiB y E2E completo sin `CARGO_MANIFEST_DIR`. |
| Prueba Wasm en navegador | Sí: sitio estático generado con `wasm-bindgen`; Chrome headless completó menú → 2D → pausa → 3D → movimiento → menú con 0 errores de consola. Rendimiento medido solo con SwiftShader. |
| Comparar tamaño y rendimiento contra la versión 2D | Sí: T4 release 186,80 MiB vs T5 release 187,05 MiB (+0,25 MiB); 2D y 3D a ~60 FPS con VSync (debug y release). Wasm no se compara en rendimiento por ser software. |
| Evidencia de cierre | Sí: capturas, GIF, logs, JSON, 16 pruebas, `fmt`/`clippy` limpios, 0 `ERROR`/0 `WARN` en escritorio y 0 errores de consola en Wasm. |

## Límites y notas honestas

- La escena 3D no tiene combate, enemigos, colisiones, puntaje ni integración con el récord; es el mínimo que pedía el plan (cámara, modelo, luces y movimiento).
- El mando está implementado y compilado, pero sigue **sin probarse con un mando físico**.
- Las muestras de FPS nativas son cortas y con VSync; no demuestran cuánto margen de rendimiento hay por encima de 60 FPS ni cómo se comportaría con cientos de objetos 3D.
- El paquete Windows es **x86_64 con toolchain GNU**, generado y probado en este PC; no se probó en otro Windows sin las DLL/entorno de compilación (el `.exe` release es autocontenido salvo la carpeta `assets/`). No se generó un instalador.
- Las hashes SHA-256 del release corresponden a los artefactos exactos de esta pasada. Recompilar puede cambiar la hash del PE aunque el tamaño sea el mismo; el script de evidencia registra la hash del ejecutable que realmente lanza.
- No se añadió CI, firma de código, `wasm-opt`, compresión del sitio ni empaquetado de assets dentro del `.exe`.
