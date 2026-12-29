# Evidencia · Tranche 6 (Arena 3D jugable)

Fecha: 29 de diciembre de 2026 (hora local; los logs UTC son del 29-dic-2026).
Opción elegida por Dani: **arena 3D jugable** sobre la escena 3D del tranche 5.

## Entorno y herramientas

- **PC:** AMD Ryzen 7 5700X (8 núcleos) · 31,9 GiB de RAM · NVIDIA GeForce RTX 4060 (driver 610.88) · Windows 11 Pro, kernel 26300 · Vulkan.
- **Rust:** 1.101.0, `stable-x86_64-pc-windows-gnu`; target `wasm32-unknown-unknown`.
- **Bevy:** 0.20.1 con features por defecto. **No cambió `Cargo.toml` ni `Cargo.lock`**: el tranche 6 no añade dependencias.
- **Wasm:** CLI `wasm-bindgen` 0.2.131 con `--target web --out-name arena_bevy --no-typescript`.
- **Navegador de la prueba:** Google Chrome 159.0.8154.113, `headless=new`, **WebGL2 sobre SwiftShader (software)**.
- **Python de la evidencia:** 3.14.7 + Pillow + `websockets`.

## Qué se implementó

### Arena 3D jugable

- La escena 3D dejó de ser una demo: ahora es una arena de oleadas con **enemigos, disparo, colisiones, vida, puntos, pausa, derrota, reintento y récord**, con la misma configuración TOML que el modo 2D.
- **Cámara cenital inclinada fija** (`(0, 30, 28)` mirando a `(0, 0, -0.4)`): muestra toda la arena y mantiene una correspondencia estable entre pantalla, ratón y plano XZ. Se sustituyó la cámara de persecución del tranche 5.
- **Escala coherente con el 2D:** `30 px` de la arena 2D equivalen a `1 unidad` 3D; la arena mide 42,67 × 24 unidades. Los valores de velocidad, radio, daño, intervalo de disparo, oleadas, puntos, bonus y partículas se leen de `assets/datos/partidas.toml` y se escalan solo los valores espaciales. El eje `+Y` del 2D (arriba) se convierte en `-Z` en 3D.
- **Nave del jugador:** raíz `Nave3D` con `Jugador`, 7 primitivas cúbicas (cuerpo, morro, dos alas, dos motores, cabina), 0,6 unidades de radio de colisión. Se mueve con WASD/flechas o stick/cruceta y gira hacia la dirección de avance.
- **Enemigos:** cubos rojos girados 45° (rombos) que persiguen al jugador en XZ. Se generan en el perímetro de la arena con los mismos totales, velocidad, daño y puntos del TOML (oleada 1 por defecto: 20 enemigos).
- **Armas:** clic izquierdo o stick derecho apuntan con un rayo al plano de juego; Espacio, Sur o RT usan apuntado asistido al enemigo más cercano. Los proyectiles son esferas cian con barrido de colisión (para que no atraviesen enemigos), y cada baja crea partículas naranjas y un sonido de impacto. La cadencia, velocidad y radio salen del TOML.
- **HUD y presentación:** se reutilizan `Pantalla::Hud` y `Pantalla::Pista` (vida, oleada, enemigos restantes, puntos y controles). Se eliminó el overlay estático de la demo del tranche 5. La cámara y la UI se alternan entre 2D y 3D con el mismo marcador `IsDefaultUiCamera`.
- **Estados:** `Escena3d` ahora es la partida 3D jugable y se añadió `Derrota3d`. `Pausa` es compartida: `Esc`/`P`/`Start` pausa y reanuda; en pausa `M` o el botón **VOLVER AL MENU** salen. `R`/`Enter`/botón **REINTENTAR** reinician la arena 3D en la oleada 1 con vida llena. Los botones de pausa y derrota funcionan también en 3D.
- **Récord compartido:** las bajas y los bonus de oleada llaman a `Record::anotar`. En 3D el debounce de guardado se respeta mientras se juega y se fuerza la escritura al pausar/derrotar/salir. El menú y la pantalla de derrota comparten el mismo récord máximo que el 2D.
- **Escenario:** suelo con margen, borde azul visible de la arena, cuatro balizas en las esquinas, luz direccional con sombras, luz puntual azul y luz ambiental. La nave, los enemigos, los proyectiles y las partículas usan primitivas y materiales propios.
- **Menú y textos:** botón **ARENA 3D**, subtítulo del tranche 6, pista `3: arena 3D`, títulos de ventana y logs con estado `escena3d`, `pausa3d`, `derrota3d` y `Tranche 6`.

### Corrección importante: disparo 2D con dos cámaras

Al añadir la arena 3D se detectó un fallo latente del tranche 5: `apuntar_y_disparar` usaba `Single<(&Camera, &GlobalTransform)>` sin filtrar la cámara. Con las dos cámaras (2D y 3D) `Single` dejaba de ser único y Bevy omitía el sistema de disparo 2D; en la evidencia del T5 se veían 0 partículas y 0 puntos en la prueba de combate 2D. Se corrigió con `With<Camara2dJuego>` y se verificó en la evidencia T6: la partida 2D acumula **120 puntos** y **14 partículas** con disparo asistido, y el E2E 2D completo vuelve a funcionar.

## Tiempos de compilación

No se repitió un build en frío porque `Cargo.toml`/`Cargo.lock` y las dependencias no cambiaron; los builds en frío de referencia siguen siendo los del tranche 5 (release Windows 356,8 s; Wasm 281,9 s).

| Concepto | Tiempo | Notas |
| --- | --- | --- |
| **Debug incremental final** (`cargo build --offline`) | **13,8 s** (Cargo: 13,75 s) | 0 warnings; [`compilacion_debug_final.log`](compilacion_debug_final.log) |
| **Release Windows incremental** (`cargo build --release --offline`) | **16,7 s** (Cargo: 16,36 s) | 0 warnings, 0 errores; [`compilacion_release.log`](compilacion_release.log) |
| **Wasm incremental** (`cargo build --release --target wasm32-unknown-unknown --offline`) | **9,4 s** (Cargo: 9,06 s) | 0 warnings, 0 errores; [`compilacion_wasm.log`](compilacion_wasm.log) |
| **Pruebas** (`cargo test --offline`) | 17 pruebas, 0 fallos | [`pruebas_unitarias.log`](pruebas_unitarias.log) |
| **Lint** (`cargo clippy --all-targets`) | sin advertencias | [`clippy.log`](clippy.log); `cargo fmt --check` también limpio |

## Evidencia E2E de escritorio

`python tools/evidencia_tranche6.py` lanza el ejecutable con mensajes Win32 dirigidos a la ventana y capturas `PrintWindow` (sin depender del foco). Hace dos ejecuciones del mismo binario:

### Ejecución 1 · configuración por defecto

1. Menú T6 con **JUGAR** y **ARENA 3D**.
2. `Enter` → 2D; 3 s de `Espacio` (apuntado asistido) → enemigos eliminados, puntos y partículas. `Esc` pausa y congela; `M` vuelve al menú. Récord en archivo: **120**.
3. `3` → arena 3D. Mantiene 3 s el clic izquierdo apuntando con el ratón (mata al menos un enemigo). Después mantiene `Espacio` + `D` 2,4 s y elimina más enemigos; se graba [`arena3d.gif`](arena3d.gif) (8 fotogramas).
4. `Esc` pausa 3D: se comprueba que oleada y enemigos no cambian durante 1,15 s; `P` reanuda; `Esc` pausa otra vez; clic en el botón **VOLVER AL MENU**; de vuelta en el menú, clic en **ARENA 3D** y entra de nuevo a la arena; `Esc` y `M` vuelven al menú final. Récord en archivo: **180**.
5. Cierre limpio con `WM_CLOSE`, código de salida 0.

Resultados del flujo debug (40,4 s): **0 `ERROR`, 0 `WARN`**, `pausa_2d_congela=true`, `pausa_3d_congela=true`, `reanudar_3d_con_p=true`, `boton_pausa_3d_ok=true`, `boton_arena3d_ok=true`, `cierre_forzado=false`. El detalle completo está en [`resumen.json`](resumen.json); títulos observados:

- `titulo_2d_combate`: `Arena Bevy · Tranche 6 · O1 E8 · 60 FPS`.
- `titulo_3d_raton`: `Arena Bevy · Tranche 6 · 3D O1 E19 · 60 FPS` (una baja antes del combate automático).
- `titulo_3d_combate`: `Arena Bevy · Tranche 6 · 3D O1 E2 · 60 FPS`.
- `menu_tras_3d`: récord 180.

### Ejecución 2 · `config_3d_prueba.toml`

Mismo ejecutable con `ARENA_BEVY_CONFIG_FILE=evidencia/tranche6/config_3d_prueba.toml` (8 enemigos en la oleada 1, 12 en la 2; vida 100, daño 20, 25 puntos por baja y bonus 100). Se entra a la arena 3D con `3`, se mantiene `Espacio` hasta ver `3D O2 E...` y se deja de disparar:

- Log: `Arena 3D iniciada: oleada 1 con 8 enemigos` → `Oleada 1 superada: +100 puntos (total 300)` → `Oleada 2: 12 enemigos` → impactos `20/100` … `0/100` → `Derrota 3D: oleada 2, puntaje 300, record 300`.
- Título: `Arena Bevy · Tranche 6 · DERROTA 3D · 300 pts · RECORD 300 · NUEVO RECORD`; archivo de récord: `{"version":1,"record":300}`.
- `R` reintenta → `Arena Bevy · Tranche 6 · 3D O1 E0 · 60 FPS` (oleada 1 de nuevo); `Esc` pausa 3D, `M` vuelve al menú.
- Código de salida 0, cierre limpio, 0 `ERROR`/0 `WARN`.

### Paquete release sin `CARGO_MANIFEST_DIR`

La misma secuencia se ejecutó contra `dist/arena-bevy-windows/arena-bevy.exe`, lanzado con `cwd` en su carpeta, **sin `CARGO_MANIFEST_DIR`** y con los assets junto al ejecutable. SHA-256 del exe: `3fa9ce1d03d2401a75d0e4870e4add5ec12f7ee79ed1d520a6cf5c4114dc00f7`. SHA-256 del exe debug: `b5787c489fa52cf2e417568544759f30ad21a42d5ce6c80cff55f74f5ea175ce`.

Duración 39,4 s; **0 `ERROR`/0 `WARN`**; 2D: 120 puntos, 14 partículas; 3D: 170 puntos, 28 partículas; ejecución 2: 300 puntos, derrota 3D con `NUEVO RECORD`, reintento correcto y ambos cierres con código 0. Detalle en [`release/resumen.json`](release/resumen.json) y capturas en [`release/`](release/).

### FPS de escritorio

VSync activo (~60 FPS), 1280×720, muestras de la línea `FPS: …` que escribe el juego cada segundo. Son pasadas cortas; los valores de menú incluyen la inicialización de pipelines.

| Estado | Debug · muestras · mín / media / máx | Release empaquetado · muestras · mín / media / máx |
| --- | --- | --- |
| Menú | 4 · 18,9 / 49,8 / 60,3 | 4 · 47,6 / 56,9 / 60,1 |
| Partida 2D (`jugando`) | 5 · 59,8 / **60,0** / 60,2 | 5 · 60,0 / **60,0** / 60,0 |
| Pausa 2D | 1 · 60,0 / 60,0 / 60,0 | 1 · 60,0 / 60,0 / 60,0 |
| Arena 3D (`escena3d`) | 13 · 57,4 / **59,9** / 61,2 | 13 · 59,2 / **59,9** / 60,1 |
| Pausa 3D (`pausa3d`) | 1 · 60,0 / 60,0 / 60,0 | 1 · 60,0 / 60,0 / 60,0 |
| Arena 3D, config de prueba | 9 · 59,6 / 60,0 / 60,1 | 9 · 59,9 / 60,0 / 60,0 |

Con VSync, la arena 3D se mantiene en torno a 60 FPS como el 2D en estas pasadas cortas. No es una medida de margen de rendimiento ni una prueba de estrés con 110 enemigos 3D.

## Comparación de tamaño

Tamaños de ejecutable release x86_64 GNU, mismo toolchain y mismas dependencias. T4 y T5 se tomaron de sus evidencias (T5 release y T4 baseline); T6 es el binario de esta pasada.

| Versión | Bytes | MiB | Diferencia frente a T6 |
| --- | --- | --- | --- |
| T4 release, solo 2D (`ee5ea80`) | 195 875 255 | 186,80 | −579 288 B (−0,30 %) |
| T5 release, 2D + demo 3D (`5b61626`) | 196 140 766 | 187,05 | −313 777 B (−0,16 %) |
| **T6 release, 2D + arena 3D jugable** | **196 454 543** | **187,35** | — |
| T6 release + assets + LEEME + checksums (ZIP) | 48 000 878 | 45,78 | — |
| T6 debug GNU | 2 068 679 507 | 1 972,85 | — |

La arena 3D jugable añade **0,30 MiB (+0,16 %)** al release del T5 y **0,55 MiB (+0,30 %)** al baseline solo 2D del T4: el motor ya incluía el render 3D y las luces. El ZIP crece 48 669 bytes (+0,05 MiB) respecto al del T5. El binario debug GNU mide ~10,5 veces más que el release; es una comparación de perfiles, no de versiones.

### Tamaño y rendimiento del sitio Wasm

| Archivo | Bytes | MiB |
| --- | --- | --- |
| `arena_bevy_bg.wasm` | 127 671 882 | 121,76 |
| `arena_bevy.js` | 118 691 | 0,11 |
| `index.html` | 1 928 | 0,00 |
| Assets (8 archivos) | 84 370 | 0,08 |
| **Sitio completo** | **127 876 871** | **121,95** |

El `.wasm` sin procesar (target) mide 120 685 964 bytes (115,10 MiB); tras `wasm-bindgen` queda en 121,76 MiB. El sitio crece 0,27 MiB (+0,22 %) sobre el del tranche 5. No se aplicó `wasm-opt`, gzip/Brotli propio ni compresión UPX.

## Evidencia Wasm en navegador

`python tools/empaquetar_wasm.py` ejecutó `wasm-bindgen 0.2.131`. `python tools/evidencia_wasm.py` levantó un servidor HTTP local, abrió Chrome headless y recorrió:

menú → `Enter` (2D) → `Esc` (pausa 2D) → `M` (menú) → `3` (arena 3D) → `W+D+Espacio` (0,6 s) → `Esc` (pausa 3D) → `M` (menú).

- **Resultado:** `"error": null`, **0 errores de consola**, 4 avisos de rendimiento WebGL (`GPU stall due to ReadPixels`), 26,8 s de prueba, salida 0 del script. [`wasm/resumen.json`](wasm/resumen.json), [`wasm/navegador.log`](wasm/navegador.log).
- **Estados del juego comprobados en logs:** `escena3d` con hasta **13 enemigos** y **20 puntos**; `pausa3d` presente en 3 muestras; después de `pausa3d` aparece de nuevo `menu`; `pausa3d_en_logs=true`, `menu_tras_pausa3d_en_logs=true`.
- **FPS Wasm (SwiftShader software, no GPU):** menú 4,5 (8 muestras; 4,0–6,9), 2D 4,6 (2; 4,3–4,9), pausa 2D 4,2 (3; 4,0–4,4), arena 3D 5,0 (4; 4,6–5,9), pausa 3D 4,5 (3; 4,3–4,6). No son representativos de una GPU real.
- **Capturas:** [`wasm/01_menu_wasm.png`](wasm/01_menu_wasm.png) … [`wasm/07_menu_final_wasm.png`](wasm/07_menu_final_wasm.png), con [`wasm/04_arena3d_wasm.png`](wasm/04_arena3d_wasm.png), [`wasm/05_combate_3d_wasm.png`](wasm/05_combate_3d_wasm.png) y [`wasm/06_pausa3d_wasm.png`](wasm/06_pausa3d_wasm.png). GIF: [`wasm/wasm_escena3d.gif`](wasm/wasm_escena3d.gif) (2 fotogramas, 1280×720 reducidos a 640×360).
- La prueba se ajustó tras detectar que, a 4–6 FPS en SwiftShader, una ráfaga larga dejaba morir al jugador antes de pausar. La versión final usa una ráfaga corta y valida la pausa y la vuelta al menú con los estados que emite el juego, no solo con el estado del DOM. Una pasada intermedia anterior a este ajuste terminó en `derrota3d` y no se usa como evidencia.

## Pruebas unitarias

`cargo test --offline` → **17 passed; 0 failed** ([`pruebas_unitarias.log`](pruebas_unitarias.log)). Se añadió a las 16 del tranche 5:

- `arena_3d_conserva_la_escala_y_los_limites_de_la_arena_2d`: comprueba la equivalencia 30 px = 1 unidad, que el eje Y 2D se convierte en −Z, que el centro se mantiene y que los puntos del perímetro 2D caen dentro de los límites de la arena 3D.

Las pruebas de configuración, oleadas, colisiones, sprites, audio, orientación de la nave 3D y récord siguen pasando. `cargo fmt --check` y `cargo clippy --all-targets` terminan limpios.

## Archivos de evidencia

| Archivo o carpeta | Contenido |
| --- | --- |
| `01_menu_tranche6.png` | Menú T6 con JUGAR y ARENA 3D |
| `02_2d_inicio.png`, `03_2d_combate.png` | Partida 2D con HUD y combate con bajas y partículas (confirma el disparo 2D corregido) |
| `04_2d_pausa.png`, `05_menu_tras_2d.png` | Pausa 2D y menú con récord 120 |
| `06_3d_inicio.png`, `07_3d_raton.png`, `08_3d_combate.png` | Arena 3D: inicio, apuntado con ratón y combate con Espacio+D |
| `09_3d_pausa.png`, `10_menu_tras_3d.png`, `11_3d_por_boton.png` | Pausa 3D, menú con récord 180 y entrada con el botón ARENA 3D |
| `12_3d_oleada2.png`, `13_3d_derrota.png`, `14_3d_reintento.png` | Oleada 2 con la config de prueba, derrota con NUEVO RECORD y reintento |
| `arena3d.gif` | 8 fotogramas (640×360) del combate 3D |
| `consola_1_default.log`, `consola_2_config3d.log`, `consola_limpia.log` | Logs de las dos ejecuciones (crudos y sin ANSI) |
| `resumen.json` | Hashes, títulos, máximos de puntos/partículas, FPS, cierres, errores y avisos |
| `config_3d_prueba.toml` | Configuración de la ejecución 2 |
| `record_run1.json(.bak)`, `record_run2.json(.bak)` | Récords de prueba 180 y 300 con sus respaldos |
| `release/` | Misma evidencia y logs de la pasada contra el paquete release sin `CARGO_MANIFEST_DIR` |
| `wasm/` | Capturas, GIF, resumen y log del navegador de la prueba Wasm T6 |
| `compilacion_debug_final.log`, `compilacion_release.log`, `compilacion_wasm.log`, `clippy.log`, `pruebas_unitarias.log` | Logs de compilación y verificación |
| `empaquetado_windows.json`, `empaquetado_wasm.json`, `SHA256SUMS_windows.txt` | Manifiestos de los paquetes generados en `dist/` |

## Criterios del tranche 6

| Requisito | Estado |
| --- | --- |
| Arena 3D jugable con oleadas, enemigos, disparo/apuntado y colisiones | Sí: 20 enemigos en la oleada 1 por defecto, oleada 1→2 con la config de prueba, disparo con ratón y con Espacio/Sur/RT, colisiones de proyectil y contacto en XZ. |
| HUD, pausa, derrota y reintento | Sí: HUD y pista reutilizados; pausa con Esc/P y botones; pausa congelada y reanudada con P; derrota con NUEVO RECORD; R reintenta con vida y oleada reiniciadas. |
| Reutilizar la arquitectura sin romper el 2D | Sí: misma máquina de estados, recursos y TOML; 2D verificado con 120 puntos y 14 partículas además de las 17 pruebas. Se corrigió el disparo 2D que había quedado omitido por el `Single` de cámara. |
| Récord y configuración TOML también en 3D | Sí: récord compartido en archivo (120 → 180 → 300) y config de prueba con 8/12 enemigos, daño 20, 25 puntos/baja y bonus 100 aplicada a la arena 3D. |
| Build release de Windows | Sí: 187,35 MiB, ZIP 45,78 MiB; E2E completo contra el paquete sin `CARGO_MANIFEST_DIR`. |
| Prueba Wasm en navegador | Sí: Chrome headless, 0 errores de consola, arena 3D con enemigos/puntos, pausa 3D y vuelta al menú verificadas en los logs. FPS solo con SwiftShader software. |
| Evidencia de cierre | Sí: capturas, GIF, logs, JSON, pruebas, `fmt`/`clippy` limpios y cierres con código 0. |

## Límites y notas honestas

- La arena 3D es una adaptación directa del 2D: un solo tipo de enemigo, geometría de primitivas, sin obstáculos, potenciadores ni jefes. Las colisiones son círculos/segmentos proyectados en XZ; no son colisiones de malla y el plano visual del proyectil puede no coincidir exactamente con el instante del impacto.
- La cámara 3D es fija; no hay zoom, giro libre ni seguimiento. Se eligió así para ver toda la arena y reutilizar el apuntado.
- Las pasadas nativas son cortas y con VSync (~60 FPS): no miden el margen por encima de 60 ni el rendimiento de la oleada 7 con 110 enemigos en 3D. No se hizo una prueba de estrés específica de la arena 3D.
- El mando (stick izquierdo/derecho, cruceta, Start/Sur/RT) está implementado y compilado, pero sigue **sin probarse con un mando físico**.
- Wasm no lee el TOML (usa los valores por defecto embebidos) y el récord queda en **0** sin persistencia; ambos límites ya existían en el tranche 5. El sitio pesa 121,95 MiB, requiere HTTP(S), el audio necesita un gesto del usuario y la prueba usó SwiftShader por software (4–6 FPS). No se probó Edge, Firefox, Safari, móviles ni una GPU real en navegador.
- Los tiempos de compilación del T6 son incrementales sobre los artefactos del T5; no se repitió un build en frío porque no cambiaron dependencias. Tampoco se aplicó `wasm-opt`, compresión del sitio ni optimización de enlace.
- La evidencia del tranche 5 queda como histórica en [`../tranche5/RESULTADOS.md`](../tranche5/RESULTADOS.md); sus scripts (`evidencia_tranche5.py`) no aplican al comportamiento del T6 (el botón pasó de ESCENA 3D a ARENA 3D y la pausa 3D cambió). `tools/evidencia_wasm.py` se actualizó para el flujo T6 y escribe en `evidencia/tranche6/wasm/`.
