# Evidencia · Tranche 2 (Núcleo 2D)

Fecha: 28 de diciembre de 2026 (hora local; los logs UTC son del 29-dic-2026).
Este tranche se implementó y midió en un PC Windows distinto al de la referencia del tranche 1.

## Entorno de esta medición

- **PC:** AMD Ryzen 7 5700X (8 núcleos) · 31,9 GiB de RAM · NVIDIA GeForce RTX 4060 (driver 610.88) · pantalla 1920×1080
- **SO:** Windows 11 Pro, kernel 26300
- **Ventana del juego:** 1280×720 lógicos (área cliente 1280×720 en las capturas)
- **Rust:** 1.101.0 (`rustc 1.101.0 (4fe83d837 2026-12-22)`, `cargo 1.101.0`), objetivo `stable-x86_64-pc-windows-gnu`
- **Bevy:** 0.20.1, features por defecto (2d, 3d, ui, audio; `bevy_gilrs` incluido); `Cargo.lock` con las mismas **576 crates** de registro, sin cambios en `Cargo.toml` ni `Cargo.lock`
- **Backend de render:** Vulkan (`AdapterInfo … NVIDIA GeForce RTX 4060 … backend: Vulkan`)
- **Compilador:** Rust 1.101.0 con el objetivo GNU. Este PC no tenía el workload «Desarrollo para escritorio con C++» de Visual Studio, así que no se usó MSVC. El proyecto sigue fijado para compilarse con MSVC en la PC de Dani; los tiempos de abajo no son comparables 1:1 con los del tranche 1.

> Nota de entorno: en este PC el cliente HTTP de Cargo fallaba al negociar TLS con `schannel` (`SEC_E_NO_CREDENTIALS`). Se descargaron las 576 crates del `Cargo.lock` con Python/OpenSSL y se compiló con un toolchain local fuera del control de versiones, sin tocar `Cargo.toml`, `Cargo.lock` ni el código de la evidencia.

## Tiempos de compilación (`cargo build --offline`, perfil dev)

| Concepto | Tiempo | Notas |
| --- | --- | --- |
| **Compilación en frío** (target vacío, 576 crates + juego) | **438,7 s** (7 min 18,7 s; Cargo informa `Finished … in 7m 18s`) | 0 warnings, 0 errores; log: [`compilacion_fria.log`](compilacion_fria.log) |
| **Compilación en caliente** (solo `arena-bevy`, tras cambiar `src/main.rs`) | **16,8 s** (Cargo informa 16,23 s) | 0 warnings, 0 errores; log: [`compilacion_caliente.log`](compilacion_caliente.log) |
| **Compilación de pruebas** (`cargo test --offline`, incremental) | 20,1 s (Cargo: 19,46 s) | 4 pruebas, 0 fallos; log: [`pruebas_unitarias.log`](pruebas_unitarias.log) |

La compilación en caliente es mucho más rápida que los 136,3 s del tranche 1 en la PC de Dani; además de ser otro equipo, aquí se enlaza con el objetivo GNU. No se optimizó el enlazado (sigue pendiente probar `rust-lld`/`split-debuginfo`).

## Qué se implementó

Todo en `src/main.rs` (un solo archivo, ~1000 líneas):

- **Cámara y arena:** cámara 2D cenital fija; arena lógica de 1280×720 con suelo, borde y límites de movimiento del jugador (radio 18 px). El jugador no puede salir; los enemigos nacen dentro del margen del perímetro y persiguen al jugador; los proyectiles se eliminan al salir.
- **ECS:** componentes `Jugador`, `Enemigo`, `Proyectil`; recursos para vida, puntaje, oleada, aparición, cadencia de disparo, estado de partida, RNG determinista (`xorshift64*`) y último puntero conocido.
- **Disparo:** clic izquierdo mantenido dispara hacia el cursor (giro de la nave incluido); **Espacio** (o botón Sur/RT del mando) dispara con apuntado asistido al enemigo más cercano; el stick derecho del mando apunta/dispara. Cadencia 0,10 s; proyectil a 1100 px/s.
- **Vida y daño:** 100 de vida; contacto enemigo = 10 de daño con 0,85 s de invulnerabilidad y parpadeo. Al morir se congela la partida y se muestra el overlay `DERROTA` con oleada y puntaje (el menú, reinicio y pausa son del tranche 3).
- **Colisiones (física propia, sin Rapier):**
  - jugador–enemigo: círculo–círculo (radios 18 y 13 px);
  - proyectil–enemigo: barrido del segmento recorrido en el fotograma contra el círculo del enemigo, para que una bala rápida no lo atraviese.
- **Oleadas:** `n` tiene `20 + 15·(n−1)` enemigos (20, 35, 50, 65, 80, 95, 110, …), repartidos por el perímetro, con velocidad base `74 + 6·n` px/s (× 0,9–1,1) y tope de 240 enemigos activos. Pausa de 1,25 s entre oleadas; aparición en ráfaga. Puntos: 10 por baja + 50 × oleada al superarla.
- **HUD:** vida, oleada con enemigos restantes y puntos; ayuda de controles abajo. El título de la ventana lleva oleada, enemigos activos y FPS; la consola registra FPS, estado, oleada, enemigos activos, pico, vida y puntos cada segundo.
- **Pruebas unitarias (4):** escala de oleadas (oleada 7 = 110 ≥ 100), puntos del perímetro dentro de la arena, impacto por segmento (incluye atravesar el objetivo) y determinismo/rango del RNG.

## Ejecución y método de la evidencia

La pasada completa se hizo con:

```powershell
cargo build
python tools/evidencia_tranche2.py
python tools/evidencia_tranche2.py --derrota
cargo test
```

`tools/evidencia_tranche2.py` (solo Windows):

- Lanza `target/debug/arena-bevy.exe` y lee oleada/enemigos/FPS del **título real de la ventana** con `GetWindowTextW` (sin OCR).
- Inyecta entrada con **mensajes Win32 dirigidos a la ventana**: `WM_KEYDOWN`/`WM_KEYUP` y `WM_MOUSEMOVE`/`WM_LBUTTONDOWN`/`WM_LBUTTONUP` vía `PostMessage`. Así la evidencia no depende de que el juego tenga el foco. En este PC había otra aplicación en pantalla completa (Fortnite) que se quedaba con el primer plano y bloqueaba `SetForegroundWindow`; por eso se eligió esta vía. En un uso normal, con el juego enfocado, la misma lógica recibe el teclado/ratón real de Windows.
- Captura el **área cliente de la ventana real** con `PrintWindow(..., PW_RENDERFULLCONTENT=2)`; sirve aunque la ventana esté tapada. Antes de guardar `01_inicio.png` y `06_apuntado_manual_raton.png` reintenta hasta que la captura contiene la escena de la arena y no solo el HUD (con la ventana tapada, las primeras peticiones pueden devolver un fotograma compuesto viejo).
- Reafirma cada 0,15 s las teclas que mantiene pulsadas: Bevy vacía `ButtonInput<KeyCode>` cuando la ventana pierde el foco y, como el foco puede cambiar mientras corre en segundo plano, reenviar `WM_KEYDOWN` recupera la partida en el siguiente fotograma.
- Recorre las oleadas 1→7 con una ruta rectangular de esquiva (D 1,5 s; S 0,85 s; A 3,0 s; W 1,7 s; D 3,0 s; S 0,85 s; A 1,5 s; vuelta a empezar) y disparo asistido con Espacio. En la oleada 7 suelta Espacio y espera a que terminen de aparecer todos los enemigos antes de capturar.
- Cierra con `WM_CLOSE` (sin forzar terminación).

### Prueba de apuntado manual con ratón

Antes de activar el disparo asistido, el script mueve el puntero al lado derecho de la nave, mantiene el botón izquierdo 1,3 s con pequeños movimientos y captura `06_apuntado_manual_raton.png`. La imagen muestra la nave girada a la derecha y una ráfaga de proyectiles cian hacia la derecha. Para que el apuntado no dependa de una lectura puntual de `Window.cursor_position` (que queda en `None` cuando el cursor sale de la ventana), el juego guarda la última posición en un recurso `Puntero` a partir de los mensajes `CursorMoved`; el clic izquierdo sigue llegando aunque la ventana esté tapada. En la pasada final la prueba de ratón terminó con `O1 E20` y 51 FPS en el título.

## Resultado de la pasada final (partida completa)

Resumen en [`resumen.json`](resumen.json); log limpio en [`consola_limpia.log`](consola_limpia.log) (crudo con ANSI en [`consola_ejecucion.log`](consola_ejecucion.log)).

- **Inicio / ventana lista con FPS > 0:** 3,09 s desde el lanzamiento.
- **Duración de la partida automatizada:** 64,8 s; cierre con `WM_CLOSE`, código de salida **0**, sin cierre forzado.
- **Oleadas completadas:** 1, 2, 3, 4, 5, 6 y llegada a la 7 (el log registra las siete oleadas).
- **Hito:** `HITO: 100 enemigos activos simultaneos en la oleada 7`; la oleada 7 termina de desplegarse con **110 enemigos activos** y en ese momento se toma la captura (para entonces los 6 anteriores están superados). `resumen.json`: `max_enemigos_titulo = 110`, `enemigos_en_captura = 110`, `pico_enemigos_log = 110`, `pico_registrado_log = 110`.
- **Puntaje al llegar a la oleada 7:** 4500 puntos; vida en la captura de la oleada 7: 20/100.
- **Captura clave:** [`05_oleada7_100_o_mas_enemigos.png`](05_oleada7_100_o_mas_enemigos.png) (HUD `OLEADA 7 | ENEMIGOS 110`, 110 enemigos visibles).

### Línea de tiempo del log final

Tiempos relativos a la primera línea del log (`consola_limpia.log`):

| Hecho | Tiempo |
| --- | --- |
| Oleada 1 desplegada (20 enemigos) | +3,56 s |
| Oleada 1 superada → Oleada 2 (35) | +9,85 s |
| Oleada 2 superada → Oleada 3 (50) | +17,65 s |
| Oleada 3 superada → Oleada 4 (65) | +27,17 s |
| Oleada 4 superada → Oleada 5 (80) | +38,02 s |
| Oleada 5 superada → Oleada 6 (95) | +48,45 s |
| Oleada 6 superada → Oleada 7 (110) | +60,00 s |
| Hito de 100 enemigos activos en oleada 7 | +63,25 s |
| Oleada 7 desplegada: 110 activos | +63,46 s |
| Captura de los 110 (`resumen.json`, tiempo del script) | 64,03 s |

### FPS (VSync por defecto, build debug)

- **61 muestras** en la pasada final (una por segundo, con la captura/automatización en marcha): **mín. 17,8** (primer segundo, arranque), **máx. 61,8**, **media 58,9**.
- La mayoría de las muestras está en 53–61 FPS; el registro completo está en `resumen.json` (`fps_registros`) y en `consola_limpia.log`.
- En la captura final el título marca `O7 E110`; el log de ese segundo registra `enemigos=110 | pico=110`.

### Consola y criterios de cierre

- **0 líneas `ERROR` y 0 `WARN`** en la ejecución final (también 0 en la prueba de derrota). El log contiene INFO de sistema, adapter Vulkan, creación de ventana, oleadas, impactos, FPS y cierre (`No windows are open, exiting`).
- **Criterio del plan:** captura con 100+ enemigos en pantalla y FPS medido → **cumplido** (110 activos en captura y log; 61 muestras de FPS).
- **Pruebas:** 4/4 en verde; `cargo fmt --check` limpio; `cargo clippy --offline --all-targets` sin advertencias.

### Prueba adicional de derrota

`python tools/evidencia_tranche2.py --derrota` lanza el juego sin disparar, espera a que el jugador muera y captura el overlay:

- [`07_derrota.png`](07_derrota.png): pantalla `DERROTA`, `Oleada 1 | 0 puntos`, HUD a 000 de vida.
- Murió a los **14,8 s** de iniciado el proceso (15,7 s de duración total del script); 12 muestras de FPS (mín. 21,0, máx. 61,0, media 56,8), código de salida **0**, cierre limpio con `WM_CLOSE`, 0 `ERROR`/0 `WARN`.
- Archivos: [`resumen_derrota.json`](resumen_derrota.json) y [`consola_derrota.log`](consola_derrota.log).

## Archivos de evidencia

| Archivo | Contenido |
| --- | --- |
| `01_inicio.png` | Oleada 1 ya desplegada: arena, nave, 20 enemigos, HUD a 100/100 |
| `02_combate_oleada2.png`, `03_combate_oleada4.png`, `04_combate_oleada6.png` | Combate en oleadas 2, 4 y 6 con proyectiles y enemigos persiguiendo |
| `05_oleada7_100_o_mas_enemigos.png` | **110 enemigos activos** en la oleada 7 (captura clave) |
| `06_apuntado_manual_raton.png` | Apuntado con ratón (clic izquierdo mantenido): nave girada y balas hacia la derecha |
| `07_derrota.png` | Overlay de derrota de la prueba `--derrota` |
| `combate.gif` | 60 fotogramas (640×360, 350 ms) de las primeras oleadas |
| `oleada7.gif` | 46 fotogramas (640×360, 90 ms) del despliegue y el pico de la oleada 7 |
| `resumen.json` / `consola_limpia.log` / `consola_ejecucion.log` | Estadísticas, muestras y log de la partida completa |
| `resumen_derrota.json` / `consola_derrota.log` | Estadísticas y log de la prueba de derrota |
| `compilacion_fria.log`, `compilacion_caliente.log`, `pruebas_unitarias.log` | Logs de compilación y de pruebas |

## Criterios del tranche 2

| Requisito del plan | Estado |
| --- | --- |
| Cámara cenital y arena con límites | Sí: cámara 2D fija, arena 1280×720, jugador limitado por radio 18 px |
| Entidades ECS: jugador, enemigos que persiguen, proyectiles | Sí (`Jugador`, `Enemigo`, `Proyectil` + recursos) |
| Colisiones círculo-círculo | Sí: jugador–enemigo y proyectil–enemigo (barrido segmento–círculo) |
| Vida / daño | Sí: 100 de vida, 10 de daño por contacto, 0,85 s de invulnerabilidad, overlay de derrota |
| Oleadas crecientes | Sí: 20, 35, 50, 65, 80, 95, 110, … enemigos; más velocidad por oleada |
| HUD mínimo: vida, oleada, puntaje | Sí, más contador de enemigos restantes y ayuda de controles |
| Captura con 100+ enemigos y FPS medido | Sí: 110 enemigos activos y 58,9 FPS de media en la pasada archivada |
| Consola sin errores y cierre limpio | Sí: 0 `ERROR` / 0 `WARN`, salida 0, `WM_CLOSE` |
| Pruebas | 4/4 unitarias, `fmt --check` y `clippy` limpios |

## Limitaciones y notas honestas

- **Mando:** el movimiento (stick izquierdo/cruceta), apuntado/disparo con stick derecho y el disparo asistido (Sur/RT) están implementados y compilados, pero **no se probaron con un mando físico**.
- **Dificultad del piloto automático:** la ruta de esquiva es una heurística abierta, no una IA de juego. En algunas ejecuciones el piloto automático cae en la oleada 6 antes de llegar a la 7 (la consola no muestra errores; simplemente recibe impactos). Si eso pasa, el script devuelve error y hay que repetir la ejecución; la evidencia archivada es de una pasada que llegó a la oleada 7 con 110 enemigos. Una persona que esquiva y dispara no tiene ese problema.
- **Entrada simulada:** la evidencia usa mensajes de ventana Win32 dirigidos al juego y captura con `PrintWindow`; no demuestra que `keybd_event`/`SendInput` globales funcionen mientras otra app bloquea el foco. El funcionamiento con teclado/ratón real y foco normal es el flujo habitual de Bevy/winit; el script también funciona sin ventana en primer plano.
- **Fuera de alcance (tranche 3+):** menú, pausa, reinicio tras derrota, audio, partículas al morir enemigos, guardado de récords, oleadas desde archivo y escena 3D/Wasm.
- **Rendimiento:** medido en una RTX 4060 con VSync y build debug; no es comparable con la Intel UHD de la PC de Dani. El mínimo de 17,8 FPS corresponde al primer segundo de arranque.
- **Reproducción del tranche 1:** su script y su evidencia pertenecen al commit `8c93745` (el juego actual reemplaza `src/main.rs`). No ejecutar `tools/evidencia_tranche1.py` contra el código actual porque sobrescribiría `evidencia/tranche1/` con capturas del tranche 2.
