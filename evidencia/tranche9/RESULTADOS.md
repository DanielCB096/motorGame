# Evidencia · Tranche 9 — Plataformas 3D con cámara fija inclinada

Fecha: 29 de diciembre de 2026 (hora local).
Objetivo: añadir un mini juego de plataformas 3D de un nivel usando la lógica de plataformas y el esquema visual 3D ya existentes, sin copiar código de `arena3d.rs` ni de `plataformas.rs`, y manteniendo intactos los otros tres modos.

## Resultado

El juego de plataformas 3D funciona de principio a fin:

- Se entra desde el menú con la tecla **`4`**. No se añadió un botón para conservar el layout del menú y la E2E de arena.
- Nivel de una pantalla completa con la **cámara fija inclinada** de la arena 3D: suelo con foso a la izquierda, **6 plataformas-caja** a distintas alturas y profundidades, **5 monedas** y una **meta visible** (poste y bandera). El jugador es un cubo cian con visor, con física 3D real (x, y, z).
- Controles: `WASD` o flechas mueven en el plano XZ; `Espacio` salta. En 3D no se usa `W`/arriba para saltar porque mueven hacia delante. `Esc`/`P` pausa, `M` vuelve al menú desde la pausa; en el fin, `R`/`Enter` o **REINTENTAR** repiten y **VOLVER AL MENU** sale.
- **Caer al foso = reaparecer en el inicio**, sin vidas ni penalización de tiempo. Las monedas son coleccionables opcionales; la E2E recoge 5/5 en el recorrido adaptativo y en el intento rápido.
- **Llegar a la meta = NIVEL 3D COMPLETADO** con tiempo, monedas y mejor marca. El récord es el **menor tiempo** y vive en `record_plataformas_3d.json` (variable `ARENA_BEVY_RECORD_PLATAFORMAS_3D_FILE`), separado de `record.json` (arena) y `record_plataformas.json` (plataformas 2D).
- Configuración: sección opcional `[plataformas_3d]` con `#[serde(default)]`; los TOML anteriores siguen siendo válidos.
- Audio: se reutilizan sin cambios los SFX `salto`, `moneda` y `meta` del Tranche 8.

## Tabla de reuso

| Módulo / archivo | ¿Se usó? | Qué se reutilizó | Qué se cambió y por qué | Otros modos |
| --- | --- | --- | --- | --- |
| `src/config.rs` | Sí, **tocado** (+224 líneas) | Carga/validación TOML, `ConfigJuego`, valores por defecto y fallback con aviso | Se añadieron `ConfigPlataformas3d`, `ConfigCaja3d` y `ConfigPunto3d`, el campo `plataformas_3d` con `#[serde(default)]`, defaults del nivel 3D y validación de rangos/finitos/topes. Se añadió `[plataformas_3d]` al TOML real. | Los campos y la validación de arena no cambian. La E2E de arena sigue usando un TOML de T6 sin `[plataformas_3d]`. |
| `src/hud.rs` | Sí, **tocado** (+79 líneas) | Interfaz, macro de botones, pantallas, campos de texto, entrada global, observador de botones, pausa, fin y títulos/FPS | Se añadieron los estados `Plataformas3d` y `FinPlataformas3d`, el HUD condicional de tiempo/monedas/mejor, los casos de entrada y botones, una pista propia (`WASD`/flechas + Espacio), la tecla `4` y los títulos `PLATAFORMAS 3D`/`NIVEL 3D COMPLETADO`. Se reutiliza la misma pantalla de fin y la misma pausa de 2D/3D. | El layout, los botones y los textos de arena conservan su lógica; solo cambian la etiqueta de versión (`Tranche 9`) y la ayuda del menú. La E2E de arena sigue haciendo clic en las mismas coordenadas. |
| `src/audio.rs` | **No tocado** | Se usan tal cual `RecursosAudio` y los helpers `reproducir_salto`, `reproducir_moneda` y `reproducir_meta` | 0 líneas. No se crearon SFX nuevos. | Arena y plataformas 2D usan el mismo módulo sin cambios. |
| `src/record.rs` | Sí, **tocado** (+86 líneas) | Persistencia atómica de `Record`, validación/backup y semántica de mejor tiempo | Se extrajo `MejorTiempo` (base, `nuevo_en_partida`, nombre) para no duplicar la lógica; `RecordPlataformas` (2D) y `RecordPlataformas3d` son recursos separados con archivo y variable de entorno propios. Se añadió el test de récord 3D. El archivo y los avisos de 2D conservan su nombre. | `Record` de arena no cambia. La E2E deja centinelas 777 (arena) y 4321 (2D) y el 3D escribe su propio archivo. |
| `src/comun.rs` | Sí, **tocado mínimamente** (+2 líneas) | `EstadoJuego`, `Pausa`, `FaseUpdate` y activación de cámaras | Solo se añadieron `Plataformas3d` y `FinPlataformas3d`; se actualizó el comentario de pausa. **Líneas extraídas a `comun.rs`: 0.** | No se movió lógica de arena; solo se amplió el enum de estados. |
| `src/mundo3d.rs` | **Nuevo compartido** (45 líneas) | Extraído de `arena3d.rs`: `ESCALA_3D`, mitades de la vista, posición/objetivo de cámara, `transform_camara_3d`, `crear_cubo` y el rig de `DirectionalLight` + `PointLight` (sombras) | Se generalizó `agregar_iluminacion` con un marcador genérico para que cada modo limpie sus luces. | Lo usan **arena 3D y plataformas 3D**. `arena3d.rs` pasa de 747 a 724 líneas (-23) y su E2E de regresión sigue verde. |
| `src/plataformas_comun.rs` | **Nuevo compartido** (219 líneas) | Extraído de `plataformas.rs`: cuerpo AABB, gravedad, salto, aterrizaje de un solo sentido, límites, caída/reaparición, detección de monedas/meta, progreso, tiempo y formato | Se generalizó el cuerpo de `Vec2` a `Vec3` (x, y vertical, z) con `ancho`/`alto`/`fondo`; el plano 2D usa `z=0` y `fondo=1`. Se añadieron `limitar_z`, `fijar_velocidad_horizontal` y `aplicar_salto` como operaciones compartidas. | Lo usan **plataformas 2D y 3D**. `plataformas.rs` pasa de 527 a 408 líneas (-119); sus 7 pruebas siguen pasando y la E2E 2D no cambia de comportamiento. |
| `src/plataformas.rs` | Sí, **tocado** (-119 líneas) | Antes tenía la física 2D; ahora consume `plataformas_comun.rs` | Se eliminaron de aquí las estructuras y funciones movidas; se adaptó el cuerpo 2D a `Vec3` con `z=0`/`fondo=1` y se mantuvieron intactos el nivel, los sprites, los logs y las pruebas. | La E2E 2D (debug y release) y sus 7 pruebas pasan; no se tocaron los datos del nivel 2D. |
| `src/arena3d.rs` | Sí, **tocado** (-23 líneas) | Antes definía cámara/luces/cubo; ahora consume `mundo3d.rs` | Se quitaron las constantes y el spawn de luces duplicados y se llamó a los helpers compartidos. | Sin cambios de comportamiento; la E2E de arena debug/release pasa. |
| `src/plataformas3d.rs` | **Nuevo** (492 líneas) | Usa `mundo3d.rs`, `plataformas_comun.rs`, `audio.rs`, `hud.rs`, `record.rs` y `config.rs` | Implementa el nivel 3D, materiales y cajas, cámara/luces heredadas, entrada XZ, salto, monedas, meta, tiempo, fin y récord, más 4 pruebas. La física no está duplicada aquí. | Nuevo modo; no modifica arena ni plataformas 2D. |
| `src/arena2d.rs` | **No tocado** | No se usó su lógica | 0 líneas | Intacto; E2E de arena verde. |
| `src/main.rs`, `src/inicio.rs` | Sí, **tocados** (+27 / +3 líneas) | Registro de módulos/recursos/sistemas, `OnEnter`, limpieza y cámara 3D | Se registraron `RecordPlataformas3d`, el módulo 3D, `OnEnter(Plataformas3d)` con `activar_camara_3d`, la cadena de simulación 3D y `EntidadPlataformas3d` en la limpieza; título y log a Tranche 9. | Los sistemas y la limpieza de arena no cambian. |
| `Cargo.toml`, `Cargo.lock` | Sin cambios | Bevy 0.20.1, serde y toml ya existentes | 0 | Sin dependencias nuevas. |

**Líneas que viven ahora en módulos compartidos nuevos: 264** (45 en `mundo3d.rs` + 219 en `plataformas_comun.rs`). Se sacaron 119 líneas de `plataformas.rs` y 23 de `arena3d.rs`; el resto de los módulos compartidos son firmas nuevas y generalización a 3D. **Líneas extraídas a `comun.rs`: 0.**

### Cambios permitidos en las E2E de regresión

- `tools/evidencia_tranche6.py`: sus dos comprobaciones de versión pasan de `Tranche (6|7|8)` a `Tranche (6|7|8|9)`.
- `tools/evidencia_tranche8.py`: su comprobación de versión del menú pasa de `Tranche 8` a `Tranche (8|9)`. Las aserciones funcionales no cambian.
- `tools/evidencia_tranche2.py` (utilidad Win32): se añadió la tecla `4` al mapa `KEYS`. Es soporte de entrada para la nueva tecla, no una relajación de aserciones.

## Líneas nuevas por archivo

| Archivo | T8 (líneas / bytes) | T9 (líneas / bytes) | Delta |
| --- | ---: | ---: | ---: |
| `src/arena2d.rs` | 567 / 20.153 | 567 / 20.153 | +0 / +0 |
| `src/arena3d.rs` | 747 / 26.666 | 724 / 25.881 | -23 / -785 |
| `src/audio.rs` | 85 / 2.791 | 85 / 2.791 | +0 / +0 |
| `src/comun.rs` | 252 / 7.436 | 254 / 7.494 | +2 / +58 |
| `src/config.rs` | 697 / 26.733 | 921 / 34.632 | +224 / +7.899 |
| `src/hud.rs` | 793 / 28.898 | 872 / 32.279 | +79 / +3.381 |
| `src/inicio.rs` | 138 / 4.520 | 141 / 4.541 | +3 / +21 |
| `src/main.rs` | 160 / 5.525 | 187 / 6.467 | +27 / +942 |
| `src/mundo3d.rs` | 0 / 0 | 45 / 1.630 | +45 / +1.630 |
| `src/plataformas.rs` | 527 / 17.580 | 408 / 13.977 | -119 / -3.603 |
| `src/plataformas3d.rs` | 0 / 0 | 492 / 16.288 | +492 / +16.288 |
| `src/plataformas_comun.rs` | 0 / 0 | 219 / 6.741 | +219 / +6.741 |
| `src/record.rs` | 432 / 15.414 | 518 / 17.991 | +86 / +2.577 |
| **Total** | **4.398 / 155.716** | **5.433 / 190.865** | **+1.035 / +35.149** |

El total pasa de 10 a 13 archivos. `arena2d.rs` y `audio.rs` conservan exactamente sus líneas de T8. El árbol reproducible está en [`arbol_src.txt`](arbol_src.txt).

## Pruebas

**30/30 en verde**. Las 25 pruebas previas siguen pasando (las 7 de `plataformas` usan ahora el cuerpo común, conservando sus nombres) y se añadieron 5:

- 4 en `plataformas3d::pruebas`:
  - `aterriza_sobre_una_caja_3d_y_no_en_el_suelo` (comprueba también que fuera de la huella Z cae al suelo)
  - `caida_fuera_del_nivel_3d_reaparece_en_el_inicio`
  - `moneda_3d_se_detecta_con_solapamiento`
  - `meta_3d_se_detecta_solo_al_llegar`
- 1 en `record::pruebas`:
  - `record_plataformas_3d_guarda_el_menor_tiempo`

Distribución total: config 7, record 6, arena2d 2, arena3d 2, audio 1, comun 1, plataformas 7, plataformas3d 4 = **30**.

`cargo test --offline`: **30 passed; 0 failed** (compilación 12,50 s; ejecución 0,01 s). Log en [`pruebas_unitarias.log`](pruebas_unitarias.log).

## Compilación, formato y lint

`Cargo.toml` y `Cargo.lock` no cambiaron. No hay dependencias nuevas; `Pillow` y `numpy` se usan solo en los scripts de evidencia.

| Comprobación | Resultado | Evidencia |
| --- | --- | --- |
| `cargo fmt --check` | salida vacía, **código 0** | [`formato.log`](formato.log) |
| `cargo clippy --offline --all-targets` | **0 avisos**, código 0 | [`clippy.log`](clippy.log) |
| `cargo test --offline` | **30/30**, código 0 | [`pruebas_unitarias.log`](pruebas_unitarias.log) |
| `cargo build --offline` (debug final) | 13,82 s, 0 avisos | [`compilacion_debug.log`](compilacion_debug.log) |
| `cargo build --release --offline` | 16,85 s, 0 avisos | [`compilacion_release.log`](compilacion_release.log) |
| `cargo build --release --target wasm32-unknown-unknown --offline` | 10,48 s, 0 avisos | [`compilacion_wasm.log`](compilacion_wasm.log) |
| `python tools/empaquetar_windows.py` | 4,81 s | [`empaquetado_windows.json`](empaquetado_windows.json) |
| `python tools/empaquetar_wasm.py` | 0 avisos | [`empaquetado_wasm.json`](empaquetado_wasm.json) y [`empaquetado_wasm.log`](empaquetado_wasm.log) |

## E2E de plataformas 3D

Script: [`../../tools/evidencia_tranche9.py`](../../tools/evidencia_tranche9.py). Por cada binario:

1. Menú Tranche 9 con récords centinela de arena (777) y plataformas 2D (4321) → `4` → nivel 3D.
2. Espera a que el jugador sea visible en la captura (la primera vez el pipeline 3D de debug tarda ~1,2 s en mostrarse). Recorrido adaptativo: el primer tramo de 45 px lógicos hasta la vertical de la primera moneda es por tiempo (el jugador queda oculto tras la cara frontal de la caja); el resto suelta `D` cuando la proyección en pantalla del jugador alcanza la posición objetivo, recogiendo **5/5 monedas**, hasta la meta → **NIVEL 3D COMPLETADO**.
3. Botón **VOLVER AL MENU** del fin → menú → `4` → pausa con `Esc` (se compara la franja superior del HUD a 0 s y 1,2 s; el cursor se retira de los botones) → botón **REANUDAR** → pausa → botón **VOLVER AL MENU**.
4. `4` → `A` mantenida para caer al foso: se registra la reaparición → intento rápido con `D` + `Espacio` repetidos → fin → `R` reintenta → pausa → `M` → menú → cierre con `WM_CLOSE`.

| Pasada | Duración | Finalizaciones (ms, monedas) | Mejor tiempo guardado | Pausa | Caída/reaparición | Consola | Salida |
| --- | ---: | --- | ---: | --- | --- | --- | --- |
| Debug | 23,4 s | 7.657 / 5.322 ms, ambas 5/5 | 5.322 ms | congela: diferencia HUD 0,0 % | 2 eventos | **0 ERROR / 0 WARN** | 0, cierre limpio |
| Release empaquetado sin `CARGO_MANIFEST_DIR` | 22,5 s | 7.320 / 5.318 ms, ambas 5/5 | 5.318 ms | congela: diferencia HUD 0,0 % | 2 eventos | **0 ERROR / 0 WARN** | 0, cierre limpio |

- Botones **REANUDAR**, **VOLVER AL MENU** (pausa y fin), `R` y `M`: todos OK en ambas pasadas.
- `inicios_3d`: 4 entradas por pasada, todas con 6 bloques y 5 monedas. Monedas recogidas en log: 10 (5 del recorrido adaptativo + 5 del intento rápido). El inicio se detectó a x pantalla 299,0 frente a 300,2 proyectado (pequeña diferencia de proyección aceptada; los objetivos tienen margen).
- **Récords:** [`record_plataformas_3d.json`](record_plataformas_3d.json) termina en 5322 (debug) / 5318 (release); `record_arena.json` sigue en 777 y `record_plataformas.json` en 4321. El récord 3D se escribe en su propio archivo y no pisa los otros dos.
- SHA-256 debug: `85c030c8fb3a2ed0e17d603f67ea77e9ce44ba9f3d2506fa96d3a449bf9f4a68`.
- SHA-256 release empaquetado: `6d313fbd00ccdff82ffdcdf2aa3199e13b9cc75723b9474b73aea65661634c6c`.
- Resúmenes: [`resumen.json`](resumen.json) y [`release/resumen.json`](release/resumen.json). Logs: [`consola_plataformas3d.log`](consola_plataformas3d.log) y [`release/consola_plataformas3d.log`](release/consola_plataformas3d.log).
- Capturas debug: [`01_menu.png`](01_menu.png), [`02_nivel_inicio.png`](02_nivel_inicio.png), [`03_nivel_jugando.png`](03_nivel_jugando.png), [`04_fin_5_de_5.png`](04_fin_5_de_5.png), [`05_menu_tras_fin.png`](05_menu_tras_fin.png), [`06_pausa_3d.png`](06_pausa_3d.png), [`07_pausa_3d_1s_despues.png`](07_pausa_3d_1s_despues.png), [`08_fin_rapido.png`](08_fin_rapido.png). GIF: [`plataformas3d.gif`](plataformas3d.gif) (29 fotogramas).
- La pasada release equivalente está en [`release/`](release/).

## Regresiones de los otros modos

| Regresión | Debug | Release sin `CARGO_MANIFEST_DIR` | Resultado |
| --- | ---: | ---: | --- |
| Arena 2D + arena 3D (`tools/evidencia_tranche6.py`) | 40,3 s | 39,1 s | **0 ERROR / 0 WARN**, código 0; 2D y 3D, pausa, botones, oleada 2, derrota 300 con NUEVO RECORD y reintento |
| Plataformas 2D (`tools/evidencia_tranche8.py`) | 28,1 s | 27,5 s | **0 ERROR / 0 WARN**, código 0; tres finalizaciones 5/5, récord 5.285 ms (debug) / 5.284 ms (release), pausa, botones, caída, `R` y `M` |

Evidencia: [`arena/`](arena/), [`arena/release/`](arena/release/), [`plataformas2d/`](plataformas2d/) y [`plataformas2d/release/`](plataformas2d/release/). La arena pasó con 110/14 puntos/partículas en 2D y 180/28 en 3D, y 300 puntos con NUEVO RECORD en la configuración de prueba; las plataformas 2D mantuvieron sus 3 finalizaciones 5/5. Los TOML de prueba de arena no tienen `[plataformas_3d]` y siguen cargando.

## FPS con VSync

Muestras de la línea `FPS:` del juego, ventana 1280×720. Las muestras de menú incluyen el arranque y no son comparables.

| Modo / estado | Debug: muestras · mín / media / máx | Release: muestras · mín / media / máx |
| --- | --- | --- |
| Arena 2D (`jugando`) | 5 · 59,9 / **60,0** / 60,1 | 5 · 59,9 / **60,0** / 60,0 |
| Arena 3D (`escena3d`, pasada principal) | 13 · 59,6 / **60,0** / 60,5 | 13 · 59,1 / **59,9** / 60,2 |
| Arena 3D (segunda pasada/config de prueba) | 9 · 59,7 / **60,0** / 60,2 | 9 · 59,8 / **60,0** / 60,1 |
| Plataformas 2D (`plataformas`) | 19 · 59,7 / **60,0** / 60,4 | 17 · 59,8 / **60,0** / 60,3 |
| Plataformas 3D (`plataformas3d`) | 13 · 59,6 / **59,9** / 60,1 | 16 · 59,8 / **60,0** / 60,2 |
| Pausa de plataformas 3D | 3 · 59,6 / 59,8 / 60,0 | 2 · 60,0 / 60,0 / 60,1 |
| Fin de plataformas 3D | 2 · 60,0 / 60,0 / 60,0 | 1 · 60,0 / 60,0 / 60,0 |

**Lectura honesta:** las medias de juego están en 60,0 salvo dos casos de 59,9 (arena 3D release en la pasada principal y plataformas 3D debug), con mínimos puntuales de 59,1 y 59,6 respectivamente. Son variaciones pequeñas alrededor de VSync y no se cambió nada de iluminación/sombras «a ciegas»; se reportan los números antes de cualquier optimización futura. La escena 3D de plataformas usa ~20 mallas con sombras, bastante menos que una oleada llena de arena.

## Tamaño del release

| Artefacto | T8 (referencia) | T9 | Diferencia |
| --- | ---: | ---: | ---: |
| `arena-bevy.exe` release | 196.838.264 B (187,72 MiB) | **197.226.135 B (188,09 MiB)** | **+387.871 B (+0,20 %)** |
| ZIP Windows con assets | 48.115.971 B (45,89 MiB) | **48.193.198 B (45,96 MiB)** | +77.227 B (+0,16 %) |
| `.wasm` empaquetado (`wasm-bindgen`) | 127.989.745 B (122,06 MiB) | **128.170.713 B (122,23 MiB)** | +180.968 B (+0,14 %) |
| Sitio Wasm completo | 128.214.518 B (122,27 MiB) | **128.397.027 B (122,45 MiB)** | +182.509 B (+0,14 %) |

El release creció 387.871 B respecto a T8 por el módulo 3D, los cambios de HUD/config/récord y la generalización compartida. No se tocó `[profile.release]` ni se añadieron dependencias. El perfil release es el mismo de los tranches anteriores.

**Wasm:** compila y se empaqueta con **0 avisos**; el sitio T9 pesa 122,45 MiB. **No se repitió la prueba de navegador** en T9. Siguen las limitaciones conocidas: configuración por defecto embebida, sin lectura del TOML, récords en 0 sin persistir, audio tras gesto del usuario y servicio por HTTP(S). El manifiesto está en [`empaquetado_wasm.json`](empaquetado_wasm.json).

## Archivos de evidencia

| Archivo o carpeta | Contenido |
| --- | --- |
| [`arbol_src.txt`](arbol_src.txt) | Árbol T8 → T9 con líneas, bytes, delta y módulos compartidos |
| [`formato.log`](formato.log), [`clippy.log`](clippy.log), [`pruebas_unitarias.log`](pruebas_unitarias.log) | `fmt`, `clippy` y 30 pruebas |
| [`compilacion_debug.log`](compilacion_debug.log), [`compilacion_release.log`](compilacion_release.log), [`compilacion_wasm.log`](compilacion_wasm.log), [`empaquetado_wasm.log`](empaquetado_wasm.log) | Builds y empaquetado |
| [`resumen.json`](resumen.json), [`consola_plataformas3d.log`](consola_plataformas3d.log), [`consola_limpia.log`](consola_limpia.log), [`record_arena.json`](record_arena.json), [`record_plataformas.json`](record_plataformas.json), [`record_plataformas_3d.json`](record_plataformas_3d.json) | E2E 3D debug |
| [`01_menu.png`](01_menu.png) … [`08_fin_rapido.png`](08_fin_rapido.png), [`plataformas3d.gif`](plataformas3d.gif) | Capturas y GIF 3D debug |
| [`release/`](release/) | E2E 3D contra el paquete release |
| [`arena/`](arena/), [`arena/release/`](arena/release/) | Regresión de arena debug/release |
| [`plataformas2d/`](plataformas2d/), [`plataformas2d/release/`](plataformas2d/release/) | Regresión de plataformas 2D debug/release |
| [`empaquetado_windows.json`](empaquetado_windows.json), [`empaquetado_wasm.json`](empaquetado_wasm.json), [`SHA256SUMS_windows.txt`](SHA256SUMS_windows.txt), [`SHA256SUMS_artefactos.txt`](SHA256SUMS_artefactos.txt) | Manifiestos y hashes generados en `dist/` (no versionado) |

## Criterios de cierre

| Criterio | Resultado |
| --- | --- |
| Plataformas 3D jugable de principio a fin con cámara fija inclinada | **Sí**: E2E debug/release, 6 cajas, 5 monedas, meta, fin y vuelta al menú; 5/5 monedas en ambas finalizaciones |
| Jugador 3D con desplazamiento en el plano, salto con gravedad, aterrizaje y caída con reaparición | **Sí**: `WASD`/flechas, `Espacio`, física AABB x/y/z compartida; E2E de caída real |
| Tiempo, pausa, fin y récord de mejor tiempo propio sin pisar arena ni plataformas 2D | **Sí**: pausa y botones, récord 5.322/5.318 ms en archivo propio; centinelas 777 y 4321 intactos |
| Config TOML nueva con `#[serde(default)]`, sin invalidar TOML antiguos | **Sí**: `[plataformas_3d]`; la E2E de arena usa un TOML de T6 sin la sección y pasa |
| Audio reutilizando salto/moneda/meta | **Sí**: `audio.rs` sin cambios; los 3 SFX se usan en la E2E sin errores |
| Cero copiar-pegar de `arena3d.rs`/`plataformas.rs`; lógica extraída a compartido | **Sí**: `mundo3d.rs` (45) y `plataformas_comun.rs` (219) usados por ambos lados; 0 líneas a `comun.rs`; física 3D no duplicada en `plataformas3d.rs` |
| Arena 2D, arena 3D y plataformas 2D sin cambio de comportamiento; E2E verdes sin relajar aserciones (salvo versión) | **Sí**: ambas regresiones debug/release, 0 ERROR/0 WARN; solo cambios de versión del menú y la tecla `4` en la utilidad Win32 |
| Pruebas nuevas de aterrizaje en caja, caída, moneda y meta; las 25 previas siguen pasando | **Sí**: 30/30 |
| `fmt`/`clippy` limpios, sin dependencias nuevas | **Sí** |
| Captura/GIF del nivel 3D y del fin | **Sí**: capturas `01`–`08`, GIF `plataformas3d.gif` (29 fotogramas), y equivalentes en `release/` |
| E2E 3D + regresiones arena y plataformas 2D con 0 ERROR/0 WARN | **Sí** en debug y release |
| FPS VSync de los 4 modos y tamaño release | **Sí**: números arriba; release 188,09 MiB (+0,20 % sobre T8) |
| `PLAN.md`, README, INSTRUCCIONES y esta evidencia actualizados | **Sí** |
| No empezar Tranche 10 | **Sí**: se espera indicación de Dani |

## Límites y notas honestas

- **Un nivel y una pantalla fija**: sin scroll, sin cámara móvil y sin plataformas móviles. Las cajas son plataformas de un solo sentido (se atraviesan desde abajo; solo se aterriza en la cara superior) y no tienen colisión lateral. El jugador es un cubo con visor, sin animaciones.
- **Caer no penaliza** tiempo ni monedas: solo reposiciona en el inicio. Es una decisión coherente con el nivel corto sin vidas; la E2E lo comprueba con una caída real.
- **Las monedas no son obligatorias** para terminar y no afectan al récord, que es solo el mejor tiempo. La E2E las recoge todas en ambas finalizaciones.
- **Sin botón en el menú para plataformas 3D**: el acceso es solo por `4`. Se evitó cambiar el layout y las coordenadas que usa la regresión de arena.
- **La E2E 3D localiza al jugador por color** (el cuerpo es un cian plano `unlit`). El primer tramo se mide por tiempo porque la caja oculta al jugador mientras está detrás de su cara frontal; el resto usa la proyección en pantalla. Si se cambia el color, la cámara o la resolución, hay que ajustar `tools/evidencia_tranche9.py`; no afecta al juego.
- **No se prueba audio por oído**: los OGG existen, se cargan y la E2E termina con 0 ERROR/0 WARN, pero no se verifica la salida física de altavoces. No se probó mando físico en este tranche; la entrada de la E2E son mensajes Win32, no hardware real.
- **La pausa se verifica comparando la franja superior del HUD** (tiempo/monedas/mejor) a 0 y 1,2 s; el escenario 3D estático no cambia y se retira el cursor de los botones para no medir el realce *hover*. Los botones de pausa se prueban con clics reales.
- **No se ejecutó un E2E con una sección `[plataformas_3d]` modificada**: los defaults y el TOML real se validan en las pruebas unitarias; la compatibilidad con TOML sin la sección se comprueba en la regresión de arena. Las alturas/distancias no se han balanceado para otras resoluciones.
- **Wasm no se probó en navegador en T9**: solo compilación y empaquetado con 0 avisos. No se mejoró la persistencia de récords ni la carga del TOML en Wasm.
- **El release creció 387.871 B (+0,20 %) sobre T8**. No se optimizó el tamaño ni se tocó el perfil release; queda como dato para decidir si se aborda en otro tranche.
- **La fuente de la PC de evidencia es la misma de los tranches anteriores** (Ryzen 7 5700X + RTX 4060, Rust GNU 1.101.0); no son medidas de la PC de Dani.

**No se inicia el Tranche 10. Queda pendiente el visto bueno de Dani.**
