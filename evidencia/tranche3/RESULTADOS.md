# Evidencia · Tranche 3 (Juego de prueba cerrado)

Fecha: 28 de diciembre de 2026 (hora local; los logs UTC son del 29-dic-2026).
Se midió en el mismo PC Windows que el tranche 2, con Rust 1.101.0 y el objetivo GNU (ver notas).

## Entorno de esta medición

- **PC:** AMD Ryzen 7 5700X (8 núcleos) · 31,9 GiB de RAM · NVIDIA GeForce RTX 4060 (driver 610.88) · pantalla 1920×1080
- **SO:** Windows 11 Pro, kernel 26300
- **Ventana:** 1280×720 lógicos (área cliente 1280×720 en las capturas)
- **Rust:** 1.101.0, objetivo `stable-x86_64-pc-windows-gnu` (este PC no tiene el workload C++ de Visual Studio). **Bevy 0.20.1** con features por defecto; `Cargo.toml` y `Cargo.lock` **sin cambios** (576 crates fijadas).
- **Backend:** Vulkan (`NVIDIA GeForce RTX 4060`).
- El juego se midió en build **debug** con VSync. En la PC de Dani debe compilarse con MSVC como siempre; los tiempos no son comparables 1:1.

## Tiempos de compilación (`cargo build --offline`, perfil dev)

| Concepto | Tiempo | Notas |
| --- | --- | --- |
| **Compilación en frío** (target vacío, 576 crates + juego) | **219,1 s** (3 min 38,1 s; Cargo informa `Finished … in 3m 38s`) | 0 warnings, 0 errores; log: [`compilacion_fria.log`](compilacion_fria.log) |
| **Compilación en caliente** (solo `arena-bevy`, tras tocar `src/main.rs`) | **14,0 s** (Cargo informa 13,61 s) | 0 warnings, 0 errores; log: [`compilacion_caliente.log`](compilacion_caliente.log) |
| **Pruebas** (`cargo test --offline`, incremental) | 0,8 s (Cargo: 0,80 s) | 9 pruebas, 0 fallos; log: [`pruebas_unitarias.log`](pruebas_unitarias.log) |

## Qué se añadió en el tranche 3

Todo en `src/main.rs` (estados, UI, audio, partículas, guardado y pruebas):

- **Máquina de estados** (`EstadoJuego`: `Menu`, `Jugando`, `Derrota`) con `States`/`OnEnter` y una **pausa como subestado** de `Jugando` (`Pausa.activa`) para no reiniciar ni destruir entidades al pausar. Las entidades de partida llevan `EntidadJuego` y se limpian al reiniciar o volver al menú.
- **Menú principal** (widgets de Bevy 0.20): título, récord, botón **JUGAR**, controles y avisos de guardado. **Pausa**: botones **REANUDAR** / **VOLVER AL MENÚ**, con oleada, puntos y récord. **Derrota**: botones **REINTENTAR** / **VOLVER AL MENÚ**, resultado, **NUEVO RÉCORD** cuando corresponde.
- **Atajos:** `Enter`/`Espacio` para jugar; `Esc`/`P` para pausar/reanudar; `M` en pausa para volver al menú; `R`/`Enter` en derrota para reintentar. Con mando: `Start` pausa/reanuda y confirma en menús; `A`/Sur confirma. Los botones usan el observador `Activate` de `bevy_ui_widgets` y estados `Hovered`/`Pressed` para el estilo.
- **Audio original** (sintetizado por `tools/generar_audio.py`, sin samples de terceros; OGG Vorbis con `ffmpeg`):
  - `assets/audio/musica.ogg`: bucle de 8,00 s a 120 BPM (Am–F–C–G) con bajo, arpegio, colchón y percusión suave; volumen 0,18.
  - `assets/audio/disparo.ogg` (0,12 s, volumen 0,16) y `assets/audio/impacto.ogg` (0,20 s, volumen 0,20). El impacto de baja suena al derrotar enemigos y una variante más grave (velocidad 0,65) al golpear al jugador.
  - La música arranca al inicio y sigue en menú/partida/pausa/derrota; los SFX se lanzan con `PlaybackSettings::DESPAWN`.
- **Partículas:** 7 por enemigo derrotado, color naranja, salen en abanico con velocidad azarosa (70–210 px/s), frenan, se encogen y se desvanecen en 0,5 s; se limpian al reiniciar/volver al menú.
- **Récord guardado** (`Record`):
  - JSON versionado: `{"version":1,"record":N}`. Ruta por defecto `%LOCALAPPDATA%\ArenaBevy\record.json` (alternativas `%APPDATA%` o `arena_bevy_record.json`); `ARENA_BEVY_RECORD_FILE` permite redirigirlo en pruebas/evidencia.
  - **Escritura atómica:** `.tmp` con `write_all` + `sync_all`; el archivo anterior pasa a `.bak`; se renombra el temporal al destino y se restaura el respaldo si el renombrado falla. La carga valida el principal y recurre al `.bak` si está corrupto; si ambos fallan empieza en 0 y lo avisa en el menú. Un `version` mayor que el soportado **se rechaza sin sobrescribir** y se avisa.
  - **Debounce** de 0,3 s para no escribir en cada baja; se fuerza el guardado al pausar, morir o salir de la partida. El récord nuevo se muestra en el HUD del menú, en pausa y en derrota.
  - La partida guarda solo datos planos (versión y entero); no serializa entidades ni recursos de Bevy.

## Flujo E2E automatizado (`python tools/evidencia_tranche3.py`)

La pasada final duró **37,4 s** y usó dos ejecuciones del juego. El script reutiliza las utilidades Win32 de `evidencia_tranche2.py`: lee el estado del **título real** de la ventana, inyecta teclado con mensajes `WM_KEYDOWN/WM_KEYUP` dirigidos a la ventana (reafirmando teclas mantenidas para recuperarse si otra app quita el foco) y captura el área cliente con `PrintWindow` aunque otra ventana esté delante. El récord se redirigió con `ARENA_BEVY_RECORD_FILE` a [`record_guardado.json`](record_guardado.json), dentro de esta carpeta de evidencia, para no tocar el récord real del usuario.

| Paso | Comprobación | Resultado |
| --- | --- | --- |
| 1. Menú inicial | Título `MENU · RECORD 0 · NN FPS`; captura de menú con récord 0 | OK, 23 FPS en el primer segundo |
| 2. Iniciar partida | `Enter` (equivalente al botón JUGAR); aparece oleada 1 y enemigos | OK |
| 3. Combate | `D` + `Space` (disparo asistido) durante ~3 s; GIF de 9 fotogramas | Puntos y partículas; audio cargado |
| 4. Pausa | `Esc`; título `PAUSA`; tras 1,15 s oleada y enemigos siguen iguales (`O1 E9`) | **Congelada**; captura [`03_pausa.png`](03_pausa.png) |
| 5. Reanudar | `P`; el título vuelve a `O1 E…` sin `PAUSA` | OK |
| 6. Derrota | Se suelta todo y el jugador recibe impactos hasta 0 de vida; título `DERROTA · 150 pts · RECORD 150 · NUEVO RECORD` | OK a los 28,7 s; captura [`04_derrota_nuevo_record.png`](04_derrota_nuevo_record.png) |
| 7. Récord en disco | `record_guardado.json` contiene `record=150` y el `.bak` anterior `record=140` | Coincide con el título |
| 8. Reinicio | `R`; nueva partida con `O1 E…`, HUD a `VIDA 100/100` y `PUNTOS 000000`; el log registra una segunda `Partida iniciada` | OK; captura [`05_reinicio_partida.png`](05_reinicio_partida.png) |
| 9. Menú | `Esc` y `M`; título `MENU · RECORD 150 · 60 FPS` | OK; captura [`06_menu_con_record.png`](06_menu_con_record.png) |
| 10. Cierre y relanzamiento | Cierre con `WM_CLOSE`, salida 0; segundo proceso: `MENU · RECORD 150 · 29 FPS` | **Persistió**; captura [`07_menu_tras_relanzar.png`](07_menu_tras_relanzar.png) |

- **Récord en archivo:** [`record_guardado.json`](record_guardado.json) = `{"version":1,"record":150}`; [`record_guardado.json.bak`](record_guardado.json.bak) = `{"version":1,"record":140}` (la escritura anterior). `resumen.json` tiene `"error": null`.
- **Partidas iniciadas en la primera ejecución:** 2 (la inicial y la del reinicio con `R`).
- **Guardados de récord en el log:** 7 (debounce de 0,3 s y guardado forzado al pausar/morir).
- **Salidas:** ejecución 1 → 0; ejecución 2 → 0; `cierre_forzado_1 = false`, `cierre_forzado_2 = false`.
- **Consola:** **0 `ERROR` y 0 `WARN`** en las dos ejecuciones; logs en [`consola_ejecucion_1.log`](consola_ejecucion_1.log), [`consola_ejecucion_2.log`](consola_ejecucion_2.log) y [`consola_limpia.log`](consola_limpia.log).

### FPS de la pasada final

- **24 muestras en estado `jugando`** (VSync, build debug): **mín. 59,8, máx. 60,2, media 60,0**.
- El menú recién abierto marca 22,8–29 FPS durante el primer segundo (arranque de pipelines), y luego se estabiliza en 60; los estados `pausa` y `derrota` también registraron 60 FPS.
- El script guarda todas las muestras en `resumen.json` (`fps_registros`).

### Partículas y audio en la evidencia

- Partículas: la consola registra hasta **14 partículas simultáneas** durante el combate; en [`03_pausa.png`](03_pausa.png) se ven puntos naranjas congelados junto a los enemigos. El GIF [`combate.gif`](combate.gif) muestra el combate con destellos de impacto.
- Audio: el log registra `Audio: musica en bucle (volumen 0.18) y SFX de disparo e impacto preparados`, los tres OGG existen (`ffprobe`: 8,00 / 0,12 / 0,20 s) y no aparece ningún `ERROR`/`WARN` de assets o de audio de Bevy. No se hizo una escucha subjetiva humana de la mezcla; la comprobación es de carga, reproducción iniciada y ausencia de errores.

## Pruebas unitarias (9)

`cargo test --offline` → **9 passed; 0 failed** ([`pruebas_unitarias.log`](pruebas_unitarias.log)):

- `oleada_7_tiene_al_menos_100_enemigos`
- `perimetro_queda_dentro_de_la_arena`
- `segmento_detecta_impacto_en_el_recorrido`
- `azar_es_determinista_y_queda_en_rango`
- `recursos_de_audio_existen`
- `record_roundtrip_y_respaldo_del_anterior` (escritura, lectura y `.bak` con el valor previo)
- `record_recupera_respaldo_si_el_principal_esta_corrupto` (principal truncado → carga el `.bak` con aviso)
- `record_rechaza_version_mas_nueva_sin_sobrescribir` (versión 99 → no carga, no permite guardar ni anota puntos)
- `record_empieza_en_cero_si_no_hay_archivo`

`cargo fmt --check` y `cargo clippy --all-targets` terminan sin advertencias.

## Regresión del núcleo 2D

Antes de cerrar la evidencia se ejecutó además una prueba interna con el código del tranche 3: desde el menú, con la misma ruta de esquiva del tranche 2, se llegó a la **oleada 7 con 110 enemigos activos**; el log registró `HITO: 100 enemigos activos simultaneos en la oleada 7`. Tras soltar el disparo, el jugador cayó con **4500 puntos**: el título mostró `DERROTA · 4500 pts · RECORD 4500 · NUEVO RECORD`, el archivo quedó en `{"version":1,"record":4500}`, `R` reinició la partida y el proceso cerró con código 0 y sin errores. Esta prueba interna no forma parte del paquete de capturas del tranche 3 (el flujo oficial es el de arriba), pero confirma que menú/estados/audio/partículas/récord no rompieron el núcleo del tranche 2.

## Archivos de evidencia

| Archivo | Contenido |
| --- | --- |
| `01_menu_inicial.png` | Menú principal con récord 0 y botón JUGAR |
| `02_partida_oleada1.png` | Inicio de partida con oleada 1, HUD y ayuda de controles |
| `03_pausa.png` | Overlay de pausa con REANUDAR / VOLVER AL MENÚ y la partida congelada detrás |
| `04_derrota_nuevo_record.png` | Pantalla DERROTA con 150 puntos, récord 150 y aviso NUEVO RECORD |
| `05_reinicio_partida.png` | Partida nueva tras `R`: vida 100/100, puntos 0, oleada 1 |
| `06_menu_con_record.png` | Menú tras volver desde la pausa, con RECORD 150 |
| `07_menu_tras_relanzar.png` | Nuevo proceso: el menú sigue mostrando RECORD 150 |
| `combate.gif` | 9 fotogramas (640×360, 280 ms) del combate con partículas |
| `record_guardado.json`, `record_guardado.json.bak` | Récord final (150) y respaldo anterior (140) |
| `resumen.json` | Validaciones, títulos, récords, FPS, partículas y errores/avisos |
| `consola_ejecucion_1.log`, `consola_ejecucion_2.log`, `consola_limpia.log` | Logs crudos y limpios de las dos ejecuciones |
| `compilacion_fria.log`, `compilacion_caliente.log`, `pruebas_unitarias.log` | Logs de compilación y pruebas |

## Criterios del tranche 3

| Requisito del plan | Estado |
| --- | --- |
| Menú | Sí: menú principal con JUGAR, récord, controles y avisos; widget de botón + teclado/mando |
| Partida | Sí: flujo completo desde el menú, HUD, oleadas y combate ya probados en T2 |
| Game over y reinicio | Sí: pantalla DERROTA con resultado, NUEVO RÉCORD, REINTENTAR con `R`/`Enter`, reinicio limpio con vida/puntos/oleada a cero |
| Pausa | Sí: congela update de juego y partículas; REANUDAR con `Esc`/`P`/botón y VOLVER AL MENÚ con `M`/botón |
| Audio básico (disparo, impacto, música o loop) | Sí: música en bucle + SFX de disparo e impacto, originales y cargados sin errores |
| Partículas al morir enemigos | Sí: 7 por baja, con vida, frenado y desvanecimiento; hasta 14 simultáneas registradas |
| Guardado del puntaje máximo en archivo | Sí: JSON versionado, atómico con `.bak`, validado y persistente tras relanzar; récord 150 en la evidencia |
| Partida completa de principio a fin sin tocar código | Sí: E2E automatizado menú → partida → pausa → derrota → reinicio → menú → relanzar |
| Evidencia de cierre (capturas/GIF, tiempos, FPS, consola limpia) | Sí: ver tablas y archivos; 0 ERROR/0 WARN y salidas 0 |

## Límites y notas honestas

- **Mando:** navegación de menús/pausa/derrota (`Start`/`Sur`) y stick derecho están implementados y compilan, pero **no se probaron con un mando físico**.
- **Clic de botones:** los botones son widgets de `bevy_ui_widgets` con observador `Activate`. La evidencia automática usa teclado porque este entorno tenía otra aplicación con el primer plano y el picking de UI depende del cursor de la ventana activa; en una sesión con foco normal se puede pulsar con ratón (se comprobó el clic en JUGAR en una prueba con cursor real). La ruta de teclado equivalente está cubierta al 100 % por el E2E.
- **Audio:** no hubo escucha subjetiva; se verificó la existencia/validez de los OGG, que Bevy los carga y arranca la reproducción sin errores, y que los SFX se disparan en el código. En un PC sin dispositivo de salida de audio, Bevy/rodio podría registrar un aviso; en este PC no ocurrió.
- **Récord:** la evidencia usó `ARENA_BEVY_RECORD_FILE` apuntando a `evidencia/tranche3/record_guardado.json`; la ruta real del usuario (`%LOCALAPPDATA%\ArenaBevy\record.json`) no se tocó. Las pruebas unitarias cubren escritura, respaldo, corrupción y versión nueva; la recuperación desde `.bak` se probó con archivos reales en `target/pruebas_guardado/`.
- **Entrada simulada:** el E2E inyecta mensajes Win32 dirigidos a la ventana y captura con `PrintWindow`; funciona con la ventana tapada, pero no demuestra la pulsación física de teclas/ratón en este entorno. El apuntado manual con ratón y el disparo ya quedaron demostrados en el tranche 2.
- **Rendimiento:** 60,0 FPS de media en partida (RTX 4060, VSync, debug, 1280×720); el primer segundo del menú ronda 23 FPS por la inicialización de pipelines. No es comparable con la Intel UHD de la PC de Dani.
- **Fuera de alcance (T4/T5):** oleadas/enemigos desde RON/TOML, carga de sprites con nombres claros, escena 3D, build release Windows y prueba Wasm.
