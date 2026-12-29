# Evidencia · Tranche 8 — Mini juego de plataformas de un nivel

Fecha: 29 de diciembre de 2026 (hora local).
Objetivo: añadir un segundo juego de otro género (plataformas) reutilizando los módulos de Arena Bevy, sin copiar lógica de `arena2d.rs`/`arena3d.rs` y sin cambiar el comportamiento de la arena.

## Resultado

El juego de plataformas funciona de principio a fin:

- Se entra desde el menú con la tecla **`P`**. **No se añadió un tercer botón** para no mover el layout del menú ni romper la E2E de arena; el requisito permitía botón o tecla.
- Nivel de una pantalla (1280×720): suelo con un foso a la izquierda, **6 bloques**, **5 monedas** y una **meta visible** (poste y bandera). La sección `[plataformas]` de `partidas.toml` define gravedad, velocidad, salto, tamaño del jugador, suelo, bloques, monedas, meta e inicio.
- El jugador se mueve con `A/D` o flechas y salta con `Espacio`, `W` o flecha arriba. La gravedad y el aterrizaje se resuelven con física AABB propia en `src/plataformas.rs`.
- **Caer fuera del nivel = reaparecer en el inicio**, sin perder vidas ni reiniciar el nivel. Se eligió así porque el mini juego no tiene sistema de vidas y la prioridad era que siempre se pudiera terminar.
- **Llegar a la meta = pantalla de fin** con tiempo, monedas y mejor marca. Las monedas son coleccionables opcionales; la E2E recoge 5/5 para probar las cinco. El récord es el **menor tiempo**, no depende de las monedas.
- Pausa con `Esc`/`P`, `M` en pausa, botones **REANUDAR**/**VOLVER AL MENU**, y pantalla de fin con `R`/`Enter`, **REINTENTAR** y **VOLVER AL MENU**.
- El récord de plataformas se guarda en `record_plataformas.json` (variable `ARENA_BEVY_RECORD_PLATAFORMAS_FILE`), separado del récord de arena `record.json` (`ARENA_BEVY_RECORD_FILE`).

## Tabla de reuso (lo más importante)

| Módulo / archivo | ¿Se usó? | Qué se reutilizó | Qué se cambió y por qué | Arena 2D/3D |
| --- | --- | --- | --- | --- |
| `src/config.rs` | Sí, **tocado** | Carga/validación TOML, `ConfigJuego`, valores por defecto, fallback con aviso | +178 líneas: `ConfigPlataformas`, `ConfigRect`, `ConfigPunto`; campo `plataformas` con `#[serde(default)]` para que TOML antiguos sigan siendo válidos; valores por defecto del nivel; validación de rangos y tope de 64 bloques/monedas. Se añadió `[plataformas]` al TOML real y la prueba de defaults lo sigue validando. | Sin cambios de lógica ni campos de arena. La E2E de regresión usa `evidencia/tranche6/config_3d_prueba.toml` **sin** `[plataformas]` y pasa. |
| `src/hud.rs` | Sí, **tocado** | `crear_interfaz`, macro de botones, `Pantalla`, `CampoTexto`, `actualizar_textos`, `actualizar_pantallas`, `actualizar_botones`, `controlar_entrada`, `al_activar_boton`, títulos/FPS | +174 líneas: estados visuales `FinPlataformas`; campos de texto de pista/fin/nuevo récord; HUD condicional (`TIEMPO`, `MONEDAS`, `MEJOR`); pantalla de fin; casos de entrada y botones para `Plataformas`/`FinPlataformas`; títulos y log de estado de plataformas; subtítulo/ayuda del menú y versión `Tranche 8`. | El layout y los botones de arena no cambian (la E2E sigue haciendo clic en **ARENA 3D** en las mismas coordenadas). Textos, pausa y derrota de arena conservan su lógica; solo cambia la etiqueta de versión y la línea de ayuda del menú. |
| `src/audio.rs` | Sí, **tocado** | `AssetServer`, `AudioPlayer`, `PlaybackSettings`, patrón de `RecursosAudio`, música y SFX existentes | +41 líneas: handles `salto`, `moneda`, `meta`; constantes de volumen; helpers `reproducir_salto/moneda/meta`; carga de los 3 OGG nuevos y log asociado; el test de recursos ahora exige 6 OGG. | Los OGG originales y las funciones de disparo/impacto no se tocaron; la arena sigue cargando y usando los mismos recursos. |
| `src/record.rs` | Sí, **tocado** | `Record::cargar`, `escribir_guardado`, respaldo `.bak` y manejo de avisos | +88 líneas: `RecordPlataformas` con `base: Record`, ruta y variable de entorno propias, `mejor_tiempo_ms`, `aviso` y `registrar_tiempo` (solo guarda si el tiempo es menor y `permite_guardar`); test nuevo. | `Record` de arena, su ruta y su lógica de guardado no cambiaron. La E2E dejó un récord centinela de arena en 777 y terminó con 777 intacto mientras el de plataformas guardó su tiempo. |
| `src/comun.rs` | Sí, **tocado mínimamente** | `EstadoJuego`, `Pausa`, `FaseUpdate` y cámaras para la máquina de estados y el congelado | +3 líneas: variantes `EstadoJuego::Plataformas` y `FinPlataformas` y comentario de pausa actualizado. **Líneas extraídas a `comun.rs`: 0.** | No se movió ni duplicó lógica de arena; solo se amplió el enum de estados compartido. |
| `src/arena2d.rs` | **No tocado** | No se usó su lógica como código; la arena 2D sigue siendo independiente | 0 líneas | Intacto (567 líneas / 20.153 bytes en T7 y T8). |
| `src/arena3d.rs` | **No tocado** | No se usó su lógica como código; la arena 3D sigue siendo independiente | 0 líneas | Intacto (747 líneas / 26.666 bytes en T7 y T8). |
| `src/inicio.rs` | Sí, **tocado** | Arranque, cámara/fondo, UI, audio, sprites y limpieza | +8 líneas: `EntidadPlataformas` entra en el `Or` de `limpiar_partida`; log de menú actualizado a Tranche 8. | La limpieza de entidades de arena es la misma; solo se añade el nuevo marcador. |
| `src/main.rs` | Sí, **tocado** | Recursos, plugins, `init_state`, `OnEnter`, fases de sistemas y observador de botones | +24 líneas: `mod plataformas`, recursos de plataformas, `OnEnter(Plataformas)` y cadena de simulación de plataformas en `FaseUpdate::Simulacion`; título de ventana Tranche 8. | Los sistemas de arena y sus condiciones no cambiaron. |
| `src/plataformas.rs` | **Nuevo** | — | 527 líneas: componentes, fondo, bloques, monedas, meta, física AABB, entrada, salto, monedas, meta, tiempo, récord y 7 pruebas. No se copió código de arena. | No aplica. |
| `Cargo.toml`, `Cargo.lock` | Sin cambios | Bevy 0.20.1, serde y toml ya existentes | 0 | Sin dependencias nuevas. |

### Cambio permitido en la E2E de regresión

`tools/evidencia_tranche6.py` solo cambió en **dos comprobaciones de versión** (líneas de `"Tranche 6" not in t_menu`): ahora aceptan `Tranche (6|7|8)`. Era necesario porque los títulos visibles pasan a decir «Tranche 8». No se relajó ninguna otra aserción: siguen comprobándose puntos, partículas, pausas, botones, oleada 2, derrota, NUEVO RECORD, reintento y consola limpia.

## Líneas nuevas por archivo

| Archivo | T7 (líneas / bytes) | T8 (líneas / bytes) | Delta |
| --- | ---: | ---: | ---: |
| `src/arena2d.rs` | 567 / 20.153 | 567 / 20.153 | +0 / +0 |
| `src/arena3d.rs` | 747 / 26.666 | 747 / 26.666 | +0 / +0 |
| `src/audio.rs` | 44 / 1.416 | 85 / 2.791 | +41 / +1.375 |
| `src/comun.rs` | 249 / 7.362 | 252 / 7.436 | +3 / +74 |
| `src/config.rs` | 519 / 20.458 | 697 / 26.733 | +178 / +6.275 |
| `src/hud.rs` | 619 / 21.879 | 793 / 28.898 | +174 / +7.019 |
| `src/inicio.rs` | 130 / 4.380 | 138 / 4.520 | +8 / +140 |
| `src/main.rs` | 136 / 4.585 | 160 / 5.525 | +24 / +940 |
| `src/record.rs` | 344 / 12.238 | 432 / 15.414 | +88 / +3.176 |
| `src/plataformas.rs` | 0 / 0 | 527 / 17.580 | +527 / +17.580 |
| **Total** | **3.355 / 119.137** | **4.398 / 155.716** | **+1.043 / +36.579** |

`plataformas.rs` es el cuarto archivo más grande (527 líneas), por debajo de `hud.rs` (793), `arena3d.rs` (747) y `config.rs` (697). No se extrajo nada a `comun.rs`: las únicas líneas allí son las dos variantes de estado y un comentario. Árbol reproducible en [`arbol_src.txt`](arbol_src.txt).

## Pruebas

**25/25 en verde**. Las 17 pruebas previas siguen pasando y se añadieron 8:

- 7 en `plataformas::pruebas`:
  - `gravedad_y_aterrizaje_en_el_suelo`
  - `salto_sube_y_vuelve_a_aterrizar`
  - `aterriza_sobre_un_bloque_y_no_en_el_suelo`
  - `monedas_tocadas_detecta_el_solapamiento`
  - `meta_se_detecta_solo_al_llegar`
  - `caida_fuera_del_nivel_reaparece_en_el_inicio`
  - `formato_de_tiempo`
- 1 en `record::pruebas`:
  - `record_plataformas_guarda_el_menor_tiempo`

Distribución total: config 7, record 5, arena2d 2, arena3d 2, audio 1, comun 1, plataformas 7.

`cargo test --offline`: **25 passed; 0 failed** (compilación de la suite 13,11 s; ejecución 0,01 s). Log en [`pruebas_unitarias.log`](pruebas_unitarias.log).

## Compilación, formato y lint

`Cargo.toml` y `Cargo.lock` no cambiaron. No hay dependencias nuevas; `Pillow` y `numpy` se usan solo en los scripts de evidencia, no en el juego.

| Comprobación | Resultado | Evidencia |
| --- | --- | --- |
| `cargo fmt --check` | salida vacía, **código 0** | [`formato.log`](formato.log) |
| `cargo clippy --offline --all-targets` | **0 avisos**, código 0 | [`clippy.log`](clippy.log) |
| `cargo test --offline` | **25/25**, código 0 | [`pruebas_unitarias.log`](pruebas_unitarias.log) |
| `cargo build --offline` (primer build tras los cambios) | 19,56 s, 0 avisos | [`compilacion_debug_inicial.log`](compilacion_debug_inicial.log) |
| `cargo build --offline` (final, incremental sin cambios) | 0,81 s | [`compilacion_debug.log`](compilacion_debug.log) |
| `cargo build --release --offline` | 18,24 s, 0 avisos | [`compilacion_release.log`](compilacion_release.log) |
| `cargo build --release --target wasm32-unknown-unknown --offline` | 9,41 s, 0 avisos | [`compilacion_wasm.log`](compilacion_wasm.log) |

## E2E de plataformas

Script: [`../../tools/evidencia_tranche8.py`](../../tools/evidencia_tranche8.py). Hace una ejecución por binario y comprueba:

1. Menú Tranche 8 con récord de arena centinela 777 → `P` → nivel.
2. Recorrido completo por suelo y bloques con **5/5 monedas** → meta → **NIVEL COMPLETADO**.
3. Botón **REINTENTAR** → pausa con `Esc` (la franja del HUD no cambia en 1,2 s) → `P` reanuda → segundo recorrido 5/5.
4. `R` reintenta → caminar al foso: caída y reaparición en el inicio → intento rápido con `D` y saltos repetidos → fin con nuevo mejor tiempo.
5. Botón **VOLVER AL MENU** del fin → otra entrada → pausa → botón **REANUDAR** → pausa → botón **VOLVER AL MENU** → otra entrada → pausa → `M` → menú → cierre con `WM_CLOSE`.

El recorrido de 5 monedas es **adaptativo**: el script localiza el rectángulo cian del jugador en la captura y suelta `D` al alcanzar la posición objetivo, en vez de depender de milisegundos fijos. La congelación de la pausa se mide comparando solo la franja superior del HUD (tiempo/monedas/mejor) y el cursor se retira de los botones antes de pausar, para no confundir el realce *hover* de **REANUDAR** con movimiento.

| Pasada | Duración | Finalizaciones (ms, monedas) | Mejor tiempo guardado | Pausa | Caída/reaparición | Botones pausa/fin | Consola | Salida |
| --- | ---: | --- | ---: | --- | --- | --- | --- | --- |
| Debug | 28,3 s | 6.067 / 5.933 / 5.283 ms, todas 5/5 | 5.283 ms | congela: diferencia HUD 0,0 % | 1 evento | REINTENTAR, VOLVER AL MENU, REANUDAR, VOLVER AL MENU y `R`/`P`/`M` OK | **0 ERROR / 0 WARN** | 0, cierre limpio |
| Release empaquetado sin `CARGO_MANIFEST_DIR` | 27,5 s | 5.952 / 5.935 / 5.284 ms, todas 5/5 | 5.284 ms | congela: diferencia HUD 0,0 % | 1 evento | igual, todo OK | **0 ERROR / 0 WARN** | 0, cierre limpio |

- En ambos casos, `record_arena.json` conserva el centinela **777** y `record_plataformas.json` guarda el menor tiempo (`{"version":1,"record":5283}` en debug, `5284` en release).
- Debug SHA-256: `25da9bcca95a51b6df3609257a973211519129254db16efc811034992ee47c2e`.
- Release empaquetado SHA-256: `6876fd92dfbade77268a10ffb34ec1c7cd1a9a2fbf4c6691395bf3d789875225`.
- Resúmenes: [`resumen.json`](resumen.json) (debug) y [`release/resumen.json`](release/resumen.json). Consolas: [`consola_plataformas.log`](consola_plataformas.log), [`release/consola_plataformas.log`](release/consola_plataformas.log).
- Capturas debug: [`01_menu.png`](01_menu.png), [`02_nivel_inicio.png`](02_nivel_inicio.png), [`03_nivel_jugando.png`](03_nivel_jugando.png), [`04_fin_5_de_5.png`](04_fin_5_de_5.png), [`05_pausa_plataformas.png`](05_pausa_plataformas.png), [`07_fin_segundo_intento.png`](07_fin_segundo_intento.png), [`08_fin_record_rapido.png`](08_fin_record_rapido.png), [`09_menu_tras_fin.png`](09_menu_tras_fin.png). GIF: [`plataformas.gif`](plataformas.gif) (26 fotogramas, recorrido de 5/5).

La evidencia de la pasada release está en [`release/`](release/): mismas capturas/GIF (25 fotogramas), resumen, logs y récords.

## E2E de regresión de arena

Se ejecutó el mismo `tools/evidencia_tranche6.py` (solo con el chequeo de versión `6|7|8`) contra el código T8. Las dos pasadas del script y sus resultados completos están en [`arena/`](arena/) (debug) y [`arena/release/`](arena/release/) (release).

| Pasada | Duración | 2D: puntos / partículas | 3D: puntos / partículas | Récords | Pausas/botones/oleada 2/derrota/reintento | Consola y salida |
| --- | ---: | --- | --- | --- | --- | --- |
| Debug | 40,5 s | 120 / 14 | 180 / 28 | 120 → 180; 300 en config de prueba con NUEVO RECORD | Todos OK | **0 ERROR / 0 WARN**, código 0, cierre limpio |
| Release | 39,1 s | 110 / 14 | 180 / 28 | 110 → 180; 300 en config de prueba con NUEVO RECORD | Todos OK | **0 ERROR / 0 WARN**, código 0, cierre limpio |

La pasada 2 usa [`../tranche6/config_3d_prueba.toml`](../tranche6/config_3d_prueba.toml), que **no tiene `[plataformas]`**, lo que también verifica la compatibilidad hacia atrás del TOML. Logs: [`arena/consola_limpia.log`](arena/consola_limpia.log) y [`arena/release/consola_limpia.log`](arena/release/consola_limpia.log). Capturas del flujo de arena en [`arena/01_menu_tranche6.png`](arena/01_menu_tranche6.png) … [`arena/14_3d_reintento.png`](arena/14_3d_reintento.png) y GIF [`arena/arena3d.gif`](arena/arena3d.gif).

## FPS con VSync

Estados medidos con la línea `FPS:` del juego, ventana 1280×720. Las muestras de menú incluyen el arranque y no son comparables entre pasadas.

| Estado | Debug: muestras · mín / media / máx | Release: muestras · mín / media / máx |
| --- | --- | --- |
| Arena 2D (`jugando`) | 5 · 60,0 / **60,0** / 60,0 | 5 · 59,9 / **60,0** / 60,0 |
| Arena 3D (`escena3d`, pasada 1) | 13 · 59,3 / **60,0** / 60,3 | 13 · 59,9 / **60,0** / 60,1 |
| Arena 3D (config de prueba) | 9 · 59,7 / **60,0** / 60,1 | 9 · 59,9 / **60,0** / 60,0 |
| Plataformas (`plataformas`) | 17 · 59,9 / **60,0** / 60,0 | 18 · 59,9 / **60,0** / 60,2 |
| Pausa de plataformas | 2 · 60,0 / 60,0 / 60,0 | 2 · 60,0 / 60,0 / 60,1 |
| Fin de plataformas | 4 · 60,0 / 60,0 / 60,0 | 4 · 59,9 / 60,0 / 60,0 |
| Menú (incluye arranque) | 3 · 27,6 / 49,2 / 60,0 | 2 · 46,8 / 53,5 / 60,1 |

Las medias de juego de la arena se mantienen en **60,0 FPS** en 2D y 3D, en debug y release, dentro de la variación normal de VSync; la escena nueva de plataformas también mide **60,0** de media.

## Tamaño del release

| Artefacto | T7 (referencia) | T8 | Diferencia |
| --- | ---: | ---: | ---: |
| `arena-bevy.exe` release | 196.533.120 B (187,43 MiB) | **196.838.264 B (187,72 MiB)** | **+305.144 B (+0,16 %)** |
| ZIP Windows con assets | 48.026.016 B (45,80 MiB) | **48.115.971 B (45,89 MiB)** | +89.955 B (+0,19 %) |
| `.wasm` empaquetado (`wasm-bindgen`) | 127.792.717 B (121,87 MiB) | **127.989.745 B (122,06 MiB)** | +197.028 B (+0,15 %) |
| Sitio Wasm completo | 127.997.706 B (122,07 MiB) | **128.214.518 B (122,27 MiB)** | +216.812 B (+0,17 %) |

El release creció **305.144 B** respecto a T7 por el módulo nuevo, los cambios en módulos compartidos y los tres OGG nuevos; no se tocó `[profile.release]` ni se añadieron dependencias. No había un límite de tamaño en el encargo, solo reportarlo. Si se quiere reducir, `strip`/LTO sería un cambio aparte.

**Wasm:** compila y se empaqueta con **0 avisos**. El sitio T8 es de 122,27 MiB. No se repitió la prueba de navegador en este tranche; las limitaciones conocidas siguen: configuración embebida, sin lectura del TOML, récords en 0 sin persistir, audio tras gesto del usuario y necesidad de servir por HTTP(S). El manifiesto está en [`empaquetado_wasm.json`](empaquetado_wasm.json).

## Archivos de evidencia

| Archivo o carpeta | Contenido |
| --- | --- |
| [`arbol_src.txt`](arbol_src.txt) | Árbol T7 → T8 con líneas, bytes y delta; confirma 0 líneas extraídas a `comun.rs` |
| [`formato.log`](formato.log), [`clippy.log`](clippy.log), [`pruebas_unitarias.log`](pruebas_unitarias.log) | `fmt`, `clippy` y 25 pruebas |
| [`compilacion_debug_inicial.log`](compilacion_debug_inicial.log), [`compilacion_debug.log`](compilacion_debug.log), [`compilacion_release.log`](compilacion_release.log), [`compilacion_wasm.log`](compilacion_wasm.log) | Builds debug, release y Wasm |
| [`resumen.json`](resumen.json), [`consola_plataformas.log`](consola_plataformas.log), [`consola_limpia.log`](consola_limpia.log), [`record_arena.json`](record_arena.json), [`record_plataformas.json`](record_plataformas.json) | E2E de plataformas debug |
| [`01_menu.png`](01_menu.png) … [`09_menu_tras_fin.png`](09_menu_tras_fin.png), [`plataformas.gif`](plataformas.gif) | Capturas y GIF de plataformas debug |
| [`release/`](release/) | Misma E2E de plataformas contra el paquete release, sin `CARGO_MANIFEST_DIR` |
| [`arena/`](arena/), [`arena/release/`](arena/release/) | Regresión completa de arena debug y release (capturas, GIF, logs, resúmenes, récords) |
| [`empaquetado_windows.json`](empaquetado_windows.json), [`empaquetado_wasm.json`](empaquetado_wasm.json), [`SHA256SUMS_windows.txt`](SHA256SUMS_windows.txt), [`SHA256SUMS_artefactos.txt`](SHA256SUMS_artefactos.txt) | Manifiestos y hashes de los paquetes generados en `dist/` (no versionado) |

## Criterios de cierre

| Criterio | Resultado |
| --- | --- |
| Mini juego de plataformas jugable de principio a fin | **Sí**: E2E debug/release, 3 finalizaciones por pasada, 5/5 monedas, fin y vuelta al menú |
| Accesible desde el menú (botón o tecla) | **Sí**: tecla `P`; no se añadió botón para preservar el layout |
| Reutiliza `config`, `hud`, `audio`, `record` y `comun` | **Sí**, con cambios mínimos documentados en la tabla de reuso |
| Cero copiar-pegar de `arena2d.rs`/`arena3d.rs` | **Sí**: ambos archivos con diff 0; física propia en `plataformas.rs`; 0 líneas extraídas a `comun.rs` |
| La arena 2D/3D no cambia de comportamiento | **Sí**: E2E de regresión debug/release con mismas oleadas, pausas, botones, derrota y reintento; solo cambia la etiqueta de versión y la ayuda del menú |
| Pruebas nuevas de gravedad, aterrizaje, moneda y meta; las 17 previas pasan | **Sí**: 25/25 (7 nuevas de plataformas + 1 de récord separado) |
| `fmt` y `clippy` limpios | **Sí** |
| Sin dependencias nuevas | **Sí**: `Cargo.toml`/`Cargo.lock` sin cambios |
| Captura/GIF del nivel y del fin | **Sí**: capturas `01`–`09` y `plataformas.gif`; capturas equivalentes en `release/` |
| E2E arena y plataformas con 0 ERROR/0 WARN | **Sí** en debug y release |
| FPS con VSync y tamaño release | **Sí**: ~60,0 FPS en todos los juegos; 187,72 MiB (+0,16 % sobre T7) |
| `PLAN.md`, README, INSTRUCCIONES y esta evidencia actualizados | **Sí** |
| No empezar el Tranche 9 | **Sí**: se espera indicación de Dani |

## Límites y notas honestas

- **Un solo nivel y una sola pantalla fija** (sin scroll ni cámara móvil), con los 6 bloques y 5 monedas pedidos. Los bloques son plataformas de un solo sentido: se atraviesan desde abajo y solo se aterriza sobre su cara superior; no hay colisiones laterales.
- **Caer no penaliza el tiempo ni las monedas**: solo reposiciona en el inicio. Es una decisión de diseño para un nivel corto sin vidas.
- **Las monedas no son obligatorias para terminar** y no afectan al récord, que es solo el mejor tiempo. La E2E recoge las 5 en cada finalización para cubrir el caso completo; durante el desarrollo también se comprobó que se puede terminar con menos.
- **Sin botón de plataformas en el menú**: el acceso es solo por `P`. Se sacrificó el botón para no cambiar el layout que usa la regresión de arena; el menú sí muestra la ayuda y el subtítulo del Tranche 8.
- **No se prueba audio por oído**: la E2E carga los seis OGG, comprueba que el juego arranca con 0 ERROR/0 WARN y que los sistemas llaman a los helpers, pero no verifica la salida física de altavoces. No se probó mando físico en este tranche; la entrada del juego procede de mensajes Win32 de teclado/ratón, no de hardware real.
- **La prueba de pausa congela el HUD** (franja de tiempo/monedas/mejor) comparando dos capturas; el escenario estático y el jugador en reposo no cambian. Los botones de pausa se probaron por separado con clics reales. No se midió movimiento de partículas durante la pausa porque el nivel no tiene partículas.
- **El recorrido adaptativo depende del color cian del jugador** para localizarlo en la captura. Si se cambia ese color o la resolución, hay que ajustar `tools/evidencia_tranche8.py`; no afecta al juego.
- **No se ejecutó un E2E con una sección `[plataformas]` modificada**: los valores por defecto y el TOML real se validan con las pruebas, y la E2E de arena usa un TOML antiguo sin la sección (compatibilidad hacia atrás). El nivel no se ha balanceado para otras resoluciones.
- **Wasm no se probó en navegador en T8**: solo se compiló y empaquetó con 0 avisos. No se mejoró la persistencia de récords ni la carga del TOML en Wasm.
- **El release creció 305.144 B (+0,16 %) sobre T7**. No se optimizó el tamaño ni se cambió el perfil release; es un dato a tener en cuenta si Dani quiere fijar un techo de tamaño.

**No se inicia el Tranche 9. Queda pendiente el visto bueno de Dani.**
