# Evidencia · Tranche 10 — Jugador glTF CC0 (Knight) en plataformas 3D

Fecha: 29 de diciembre de 2026 (hora local).
Objetivo: sustituir el jugador primitivo de las plataformas 3D por un modelo glTF animado, reutilizando la física, el nivel, el HUD y la cámara existentes, sin cambiar el comportamiento de la arena ni de las plataformas 2D.

## Resultado

- **Jugador glTF real:** las plataformas 3D muestran el caballero **Knight** de KayKit (CC0) en lugar del cubo con visor. El modelo se descarga del repositorio oficial, se guarda en `assets/modelos/knight.glb` y es autocontenido: la textura PNG está embebida y no hay URIs externas.
- **Física intacta:** el jugador sigue siendo la misma caja AABB de `CuerpoFisico` (ancho, alto, fondo, gravedad, salto, límites, monedas, meta y caída). El glTF vive en un pivote visual hijo; el pivote gira hacia la dirección de avance sin tocar la caja de colisión. `plataformas_comun.rs` no cambió.
- **Animaciones conectadas:** `Idle` en reposo, `Running_A` al moverse en el suelo y `Jump_Idle` en el aire, con transiciones de **120 ms**. El grafo `AnimationGraph` se construye cuando el `Gltf` y sus dependencias están cargados. Las animaciones se pausan con la pausa del juego y al salir del modo 3D.
- **Carga perezosa:** el glTF se pide al `AssetServer` solo al entrar por primera vez en `Plataformas3d`; no se carga al arrancar, ni en el menú, ni en la arena o plataformas 2D.
- **Interruptor de seguridad:** `plataformas_3d.usar_modelo_gltf = true` por defecto. Con `false` se reconstruye el cubo cian con visor del Tranche 9. El campo usa `#[serde(default)]`, así que los TOML sin esa clave siguen cargando.
- **Modelo y licencia:** `knight.glb` pesa **3.659.532 B (3,49 MiB)** y `LICENCIA.md` **2.004 B**; total **3.661.536 B (3,49 MiB)**, por debajo de 5 MiB. El GLB expone **76 animaciones** con nombre; el README del pack dice 75, pero el archivo descargado contiene 76 y es lo que verifican el test y el log de carga.

### Fuente y licencia

- **Pack:** KayKit Character Pack: Adventurers 1.0.
- **Personaje:** Knight (`addons/kaykit_character_pack_adventures/Characters/gltf/Knight.glb`).
- **Autor:** Kay Lousberg (KayKit).
- **Repositorio oficial:** <https://github.com/KayKit-Game-Assets/KayKit-Character-Pack-Adventures-1.0>.
- **Commit descargado:** `672074b73ba276876a19e8816ecdc5241817ab47`.
- **Licencia:** **CC0 1.0 Universal** (dominio público, sin atribución obligatoria); detalles y declaración original en [`../../assets/modelos/LICENCIA.md`](../../assets/modelos/LICENCIA.md).
- **SHA-256 de `knight.glb`:** `60428e3abc09ba83e595d256e3af8c5c976b46cdae599f0802fc82b4a3445168`.
- Solo se incorporaron ese GLB y la licencia; no se copiaron otros personajes, armas, accesorios, FBX ni texturas sueltas.

### Las 76 animaciones del GLB

Conectadas por el juego: **`Idle`**, **`Running_A`** y **`Jump_Idle`**.

El archivo contiene además animaciones de combate, movimiento, daño, muerte y poses que **no están conectadas**. En particular, de daño/muerte están disponibles `Hit_A`, `Hit_B`, `Death_A`, `Death_A_Pose`, `Death_B`, `Death_B_Pose`; las de acostarse (`Lie_Down`, `Lie_Idle`, `Lie_Pose`, `Lie_StandUp`) tampoco se usan.

Lista completa (índice, canales y duración en [`animaciones_glb.txt`](animaciones_glb.txt)):

```text
1H_Melee_Attack_Chop, 1H_Melee_Attack_Slice_Diagonal, 1H_Melee_Attack_Slice_Horizontal,
1H_Melee_Attack_Stab, 1H_Ranged_Aiming, 1H_Ranged_Reload, 1H_Ranged_Shoot,
1H_Ranged_Shooting, 2H_Melee_Attack_Chop, 2H_Melee_Attack_Slice, 2H_Melee_Attack_Spin,
2H_Melee_Attack_Spinning, 2H_Melee_Attack_Stab, 2H_Melee_Idle, 2H_Ranged_Aiming,
2H_Ranged_Reload, 2H_Ranged_Shoot, 2H_Ranged_Shooting, Block, Block_Attack, Block_Hit,
Blocking, Cheer, Death_A, Death_A_Pose, Death_B, Death_B_Pose, Dodge_Backward, Dodge_Forward,
Dodge_Left, Dodge_Right, Dualwield_Melee_Attack_Chop, Dualwield_Melee_Attack_Slice,
Dualwield_Melee_Attack_Stab, Hit_A, Hit_B, Idle, Interact, Jump_Full_Long, Jump_Full_Short,
Jump_Idle, Jump_Land, Jump_Start, Lie_Down, Lie_Idle, Lie_Pose, Lie_StandUp, PickUp,
Running_A, Running_B, Running_Strafe_Left, Running_Strafe_Right, Sit_Chair_Down,
Sit_Chair_Idle, Sit_Chair_Pose, Sit_Chair_StandUp, Sit_Floor_Down, Sit_Floor_Idle,
Sit_Floor_Pose, Sit_Floor_StandUp, Spellcast_Long, Spellcast_Raise, Spellcast_Shoot,
Spellcasting, T-Pose, Throw, Unarmed_Idle, Unarmed_Melee_Attack_Kick,
Unarmed_Melee_Attack_Punch_A, Unarmed_Melee_Attack_Punch_B, Unarmed_Pose, Use_Item,
Walking_A, Walking_B, Walking_Backwards, Walking_C
```

## Tabla de reuso

| Módulo / archivo | ¿Se usó? | Qué se reutilizó | Qué se cambió y por qué | Otros modos |
| --- | --- | --- | --- | --- |
| `src/modelo_jugador.rs` | **Nuevo** (258 líneas) | `AssetServer`, `Gltf`, `AnimationGraph`, `WorldInstanceReady` y los estados/pausa compartidos | Carga perezosa del GLB, construcción del grafo y conexión de `Idle`/`Running_A`/`Jump_Idle`, marcado del `AnimationPlayer` de la escena, transiciones de 120 ms, animación por estado de movimiento y pausa de `ActiveAnimation`. Incluye el test del asset GLB/licencia. | No lo usa arena; solo se activa en `Plataformas3d`. |
| `src/plataformas3d.rs` | Sí, **tocado** (+46 líneas) | Todo el nivel, la física, las monedas, la meta, el tiempo, el HUD y el récord del T9 | El ente físico del jugador ya solo lleva `Transform` de posición. Se añadió el pivote visual `PivoteJugador3d`: con el modelo activo instancia `WorldAssetRoot` con la escena glTF (escala visual 0,62 y pies al fondo de la caja); con el modelo apagado mantiene el cubo y visor del T9. `orientar_jugador_plataformas3d` rota solo el pivote. | La caja, los controles, el nivel y las 4 pruebas de T9 no cambian. |
| `src/config.rs` | Sí, **tocado** (+6 líneas) | `ConfigPlataformas3d`, carga/validación TOML y valores por defecto | Se añadió `usar_modelo_gltf: bool` con `#[serde(default = "por_defecto_usar_modelo_gltf")]`, default `true` y valor en `Default`. | Los TOML antiguos sin el campo siguen siendo válidos. |
| `src/main.rs` | Sí, **tocado** (+22 líneas) | Registro de módulos, recursos, estados y cadenas de sistemas | Se registra `RecursosModeloJugador`; `preparar_carga_modelo_jugador` entra en `OnEnter(Plataformas3d)` antes de `iniciar_plataformas3d`; `orientar_jugador_plataformas3d` y `animar_jugador_modelo` entran en la cadena 3D; `construir_grafo_modelo_jugador` → `configurar_animaciones_modelo` → `pausar_animaciones_modelo` se ejecutan en `Update`. Títulos a Tranche 10. | La arena y los estados 2D no reciben sistemas nuevos. `Startup` sigue siendo solo `iniciar`. |
| `src/hud.rs` | Sí, **tocado solo en textos** (0 líneas, +14 bytes) | HUD, pantallas, botones, pausa y títulos | Se cambió la etiqueta visible `Tranche 9` por `Tranche 10` en 14 sitios. No se tocó lógica, layout ni coordenadas. | Arena y plataformas 2D reciben el mismo rótulo de versión, sin cambio funcional. |
| `src/inicio.rs` | Sí, **tocado solo en texto** (0 líneas, +1 byte) | Arranque y log de menú listo | Rótulo del log de `Tranche 9` a `Tranche 10`. | Sin cambio funcional. |
| `wasm/index.html` | Sí, **tocado solo en textos** | Título de la pestaña y pie de página | `Tranche 9` → `Tranche 10`. | Sin cambio funcional. |
| `assets/datos/partidas.toml` | Sí, **tocado** (+2 líneas) | Configuración existente de `[plataformas_3d]` | Comentario y `usar_modelo_gltf = true` en la sección 3D. | Ningún valor de juego cambia. |
| `assets/modelos/knight.glb` + `LICENCIA.md` | **Nuevos** | — | Modelo Knight (GLB 2.0, 15 mallas, 1 skin, 1 textura PNG embebida, 76 animaciones) y trazabilidad CC0. | No lo carga ningún otro modo; la carga es perezosa. |
| `src/plataformas_comun.rs` | **No tocado** | Física AABB 3D, salto, aterrizaje, monedas, meta y tiempo | 0 líneas. | La física y los objetivos son los del T9. |
| `src/mundo3d.rs` | **No tocado** | `ESCALA_3D`, cámara fija inclinada, luces/sombras y cubo | 0 líneas. El modelo se apoya en la escala compartida. | Arena 3D no cambia. |
| `src/arena2d.rs`, `src/arena3d.rs`, `src/audio.rs`, `src/comun.rs`, `src/plataformas.rs`, `src/record.rs` | **No tocados** | Se usan tal cual | 0 líneas. | Regresiones de arena y plataformas 2D en verde. |
| `Cargo.toml`, `Cargo.lock` | Sin cambios | Bevy 0.20.1, serde y toml existentes | 0 | Sin crates nuevos. |

**Líneas extraídas a módulos compartidos: 0.** El jugador reutiliza la escala y la física ya compartidas; el único módulo nuevo es específico del jugador.

### Cambios permitidos en las E2E y herramientas

- `tools/evidencia_tranche10.py`: nueva E2E del modelo. Comprueba el menú Tranche 10, que el log registre `76` animaciones y el modelo listo, que la capa roja del caballero sea visible en la captura inicial, dos finalizaciones 5/5, pausa congelada, botones, caída con reaparición, `R`, `M` y los récords centinela.
- `tools/evidencia_tranche6.py`: solo se amplía la comprobación de versión del menú a `Tranche (6|7|8|9|10)`.
- `tools/evidencia_tranche8.py`: solo se amplía la comprobación de versión del menú a `Tranche (8|9|10)`.
- `tools/evidencia_tranche9.py`: se admite `Tranche (9|10)` y, solo si se define `ARENA_BEVY_EVIDENCIA_CONFIG`, se pasa ese TOML al juego. Sin esa variable se sigue borrando `ARENA_BEVY_CONFIG_FILE` como antes. Se usa para probar el interruptor apagado con [`config_primitiva.toml`](config_primitiva.toml).
- `tools/empaquetar_windows.py`: se actualizó el `LEEME.txt` a Tranches 1–10 y se describen el Knight, las animaciones y el interruptor. El empaquetado ya copiaba `assets/` completo.
- `tools/evidencia_tranche2.py` no necesitó cambios en este tranche (la tecla `4` ya estaba añadida desde T9).

## Líneas nuevas por archivo

| Archivo | T9 (líneas / bytes) | T10 (líneas / bytes) | Delta |
| --- | ---: | ---: | ---: |
| `src/arena2d.rs` | 567 / 20.153 | 567 / 20.153 | +0 / +0 |
| `src/arena3d.rs` | 724 / 25.881 | 724 / 25.881 | +0 / +0 |
| `src/audio.rs` | 85 / 2.791 | 85 / 2.791 | +0 / +0 |
| `src/comun.rs` | 254 / 7.494 | 254 / 7.494 | +0 / +0 |
| `src/config.rs` | 921 / 34.632 | 927 / 34.817 | +6 / +185 |
| `src/hud.rs` | 872 / 32.279 | 872 / 32.293 | +0 / +14 |
| `src/inicio.rs` | 141 / 4.541 | 141 / 4.542 | +0 / +1 |
| `src/main.rs` | 187 / 6.467 | 209 / 7.220 | +22 / +753 |
| `src/modelo_jugador.rs` | 0 / 0 | 258 / 8.955 | +258 / +8.955 |
| `src/mundo3d.rs` | 45 / 1.630 | 45 / 1.630 | +0 / +0 |
| `src/plataformas.rs` | 408 / 13.977 | 408 / 13.977 | +0 / +0 |
| `src/plataformas3d.rs` | 492 / 16.288 | 538 / 18.318 | +46 / +2.030 |
| `src/plataformas_comun.rs` | 219 / 6.741 | 219 / 6.741 | +0 / +0 |
| `src/record.rs` | 518 / 17.991 | 518 / 17.991 | +0 / +0 |
| **Total** | **5.433 / 190.865** | **5.765 / 202.803** | **+332 / +11.938** |

El total pasa de 13 a 14 archivos. Los assets nuevos suman 3.661.536 B (3,49 MiB). El árbol reproducible está en [`arbol_src.txt`](arbol_src.txt).

## Pruebas

**31/31 en verde**. Las 30 pruebas previas siguen pasando y se añadió una:

- `modelo_jugador::pruebas::asset_modelo_jugador_es_gltf_valido_y_tiene_animaciones`: verifica cabecera GLB 2.0, chunk JSON, textura embebida, que estén `Idle`, `Running_A` y `Jump_Idle`, que existan las 76 animaciones, que la licencia contenga CC0/KayKit y que modelo + licencia no superen 5 MiB. No abre ventana ni usa `AssetServer`.

Distribución: config 7, record 6, arena2d 2, arena3d 2, audio 1, comun 1, plataformas 7, plataformas3d 4, modelo_jugador 1 = **31**.

`cargo test --offline`: **31 passed; 0 failed** (compilación 13,13 s; ejecución 0,01 s). Log en [`pruebas_unitarias.log`](pruebas_unitarias.log).

## Compilación, formato y lint

`Cargo.toml` y `Cargo.lock` no cambiaron. No hay dependencias nuevas; `Pillow`, `numpy` y las utilidades Win32 de los scripts son solo herramientas de evidencia.

| Comprobación | Resultado | Evidencia |
| --- | --- | --- |
| `cargo fmt --check` | salida vacía, **código 0** | [`formato.log`](formato.log) |
| `cargo clippy --offline --all-targets` | **0 avisos**, código 0 | [`clippy.log`](clippy.log) |
| `cargo test --offline` | **31/31**, código 0 | [`pruebas_unitarias.log`](pruebas_unitarias.log) |
| `cargo build --offline` (debug final) | 15,91 s, 0 avisos | [`compilacion_debug.log`](compilacion_debug.log) |
| `cargo build --release --offline` | 20,10 s, 0 avisos | [`compilacion_release.log`](compilacion_release.log) |
| `cargo build --release --target wasm32-unknown-unknown --offline` | 12,30 s, 0 avisos | [`compilacion_wasm.log`](compilacion_wasm.log) |
| `python tools/empaquetar_windows.py` | 4,95 s; 15 archivos + `SHA256SUMS.txt` | [`empaquetado_windows.log`](empaquetado_windows.log) |
| `python tools/empaquetar_wasm.py` | 0 avisos; sitio con `knight.glb` y su licencia | [`empaquetado_wasm.log`](empaquetado_wasm.log) |

## E2E del jugador glTF

Script: [`../../tools/evidencia_tranche10.py`](../../tools/evidencia_tranche10.py). Por cada binario:

1. Menú Tranche 10 con récords centinela de arena (777) y plataformas 2D (4321) → `4` → nivel 3D.
2. Espera en el log a `Modelo glTF del jugador cargado: 76 animaciones` y `Modelo glTF del jugador listo`. Deja pintar el escenario y espera a ver la **capa roja** del caballero en la captura inicial (el color solo se usa para confirmar visibilidad y obtener la X inicial; no gobierna el recorrido).
3. Captura el estado `Idle` y recorre el nivel con `D` mantenida y `Space` cada 0,20 s hasta **5/5 monedas** y meta → **NIVEL 3D COMPLETADO**. Es el mismo patrón de recorrido rápido que funcionó en el T9.
4. Botón **VOLVER AL MENU** → segunda entrada: captura `Running_A` (con `D`), salta en el sitio y captura `Jump_Idle`, pausa con `Esc` (congelación medida en el HUD), **REANUDAR**, pausa y **VOLVER AL MENU**.
5. Tercera entrada: `A` mantenida para caer al foso y comprobar la reaparición, intento rápido, fin, `R`, pausa y `M` → menú → cierre con `WM_CLOSE`.

| Pasada | Duración | Finalizaciones (ms, monedas) | Mejor tiempo guardado | Pausa | Caída/reaparición | Consola | Salida |
| --- | ---: | --- | ---: | --- | --- | --- | --- |
| Debug | 25,7 s | 6.140 / 5.491 ms, ambas 5/5 | 5.491 ms | congela: diferencia HUD 0,0 % | 2 eventos | **0 ERROR / 0 WARN** | 0, cierre limpio |
| Release empaquetado sin `CARGO_MANIFEST_DIR` | 24,3 s | 5.702 / 5.320 ms, ambas 5/5 | 5.320 ms | congela: diferencia HUD 0,0 % | 2 eventos | **0 ERROR / 0 WARN** | 0, cierre limpio |

- `modelo_gltf_cargado`: una entrada con **76** animaciones en ambas pasadas; `modelo_gltf_listo_log=true`.
- Botones **REANUDAR**, **VOLVER AL MENU** (pausa y fin), `R` y `M`: todos OK en ambas pasadas.
- `inicios_3d`: 4 entradas con 6 bloques y 5 monedas; 10 monedas recogidas y 2 caídas registradas. La X inicial del caballero fue 301,0 px frente a 300,2 px proyectados (margen de la proyección).
- GIF de **14 fotogramas** y las 10 capturas `01`–`10` en debug y release.
- SHA-256 debug: `f70a23c8402654f66d1018d1f49267420cc071def3a3b1800b889d1f0fae6d38`.
- SHA-256 release empaquetado: `35dcdd3acdb0cfab0944c86f4154987c54f0cb37a858b9c6dc34f268d1271ab8`.
- Resúmenes: [`resumen.json`](resumen.json) y [`release/resumen.json`](release/resumen.json). Logs: [`consola_plataformas3d.log`](consola_plataformas3d.log) y [`release/consola_plataformas3d.log`](release/consola_plataformas3d.log).
- Capturas debug: [`01_menu.png`](01_menu.png), [`02_nivel_idle.png`](02_nivel_idle.png), [`03_nivel_corriendo.png`](03_nivel_corriendo.png), [`04_nivel_saltando.png`](04_nivel_saltando.png), [`05_nivel_jugando.png`](05_nivel_jugando.png), [`06_fin_5_de_5.png`](06_fin_5_de_5.png), [`07_menu_tras_fin.png`](07_menu_tras_fin.png), [`08_pausa_3d.png`](08_pausa_3d.png), [`09_pausa_3d_1s_despues.png`](09_pausa_3d_1s_despues.png), [`10_fin_rapido.png`](10_fin_rapido.png). GIF: [`plataformas3d.gif`](plataformas3d.gif).
- La pasada release equivalente está en [`release/`](release/).

## Interruptor apagado: vuelta a la primitiva

Con [`config_primitiva.toml`](config_primitiva.toml) (`usar_modelo_gltf = false`), inyectado con `ARENA_BEVY_EVIDENCIA_CONFIG`, se ejecutó la E2E del T9 sobre el binario final:

| Pasada | Duración | Finalizaciones (ms, monedas) | Mejor tiempo guardado | Consola | Salida |
| --- | ---: | --- | ---: | --- | --- |
| Debug | 23,6 s | 7.624 / 5.321 ms, ambas 5/5 | 5.321 ms | **0 ERROR / 0 WARN** | 0, cierre limpio |
| Release empaquetado sin `CARGO_MANIFEST_DIR` | 22,4 s | 7.268 / 5.334 ms, ambas 5/5 | 5.334 ms | **0 ERROR / 0 WARN** | 0, cierre limpio |

La primitiva mantiene los 4 inicios con 6 bloques/5 monedas, pausa congelada, botones, caída con reaparición, `R`, `M` y los récords centinela 777/4321. Evidencia en [`plataformas3d_primitiva/`](plataformas3d_primitiva/) y [`plataformas3d_primitiva/release/`](plataformas3d_primitiva/release/).
En ambos logs de la primitiva aparece `Modelo glTF del jugador desactivado por config; se usara la primitiva`, sin carga del GLB.

## Regresiones de los otros modos

| Regresión | Debug | Release sin `CARGO_MANIFEST_DIR` | Resultado |
| --- | ---: | ---: | --- |
| Arena 2D + arena 3D (`tools/evidencia_tranche6.py`) | 40,2 s | 39,8 s | **0 ERROR / 0 WARN**, código 0; 2D con 110 puntos/14 partículas y 3D con 180/28; pausa, botones, oleada 2, derrota 300 con NUEVO RECORD y reintento |
| Plataformas 2D (`tools/evidencia_tranche8.py`) | 28,3 s | 27,7 s | **0 ERROR / 0 WARN**, código 0; tres finalizaciones 5/5, récord 5.283 ms (debug) / 5.266 ms (release), pausa, botones, caída, `R` y `M` |

Evidencia: [`arena/`](arena/), [`arena/release/`](arena/release/), [`plataformas2d/`](plataformas2d/) y [`plataformas2d/release/`](plataformas2d/release/). Los récords centinela de arena (777) y plataformas 2D (4321) permanecen intactos.

## FPS con VSync

Muestras de la línea `FPS:` del juego, ventana 1280×720. Las muestras de menú incluyen el arranque y no son comparables.

| Modo / estado | Debug: muestras · mín / media / máx | Release: muestras · mín / media / máx |
| --- | --- | --- |
| Arena 2D (`jugando`) | 5 · 60,0 / **60,0** / 60,0 | 5 · 59,9 / **60,0** / 60,1 |
| Arena 3D (`escena3d`, pasada principal) | 13 · 58,7 / **59,9** / 60,5 | 13 · 59,8 / **60,0** / 60,2 |
| Arena 3D (segunda pasada/config de prueba) | 9 · 59,6 / **60,0** / 60,1 | 9 · 56,9 / **59,6** / 60,0 |
| Plataformas 2D (`plataformas`) | 19 · 59,9 / **60,0** / 60,1 | 16 · 59,8 / **60,0** / 60,1 |
| **Plataformas 3D con modelo** (`plataformas3d`) | 15 · 59,4 / **60,0** / 60,7 | 15 · 59,9 / **60,0** / 60,0 |
| Plataformas 3D con primitiva (`usar_modelo_gltf = false`) | 13 · 59,1 / **59,9** / 60,4 | 16 · 59,9 / **60,0** / 60,1 |
| Pausa de plataformas 3D con modelo | 3 · 60,0 / 60,0 / 60,0 | 4 · 60,0 / 60,0 / 60,0 |
| Fin de plataformas 3D con modelo | 3 · 59,0 / 60,0 / 61,0 | 2 · 60,0 / 60,0 / 60,0 |

**Comparación con la referencia T9 (plataformas 3D):** debug 13 muestras, 59,6 / **59,9** / 60,1; release 16 muestras, 59,8 / **60,0** / 60,2. El modelo queda en **60,0 de media** en debug y release, sin caída observable frente a T9; las diferencias de mínimos (59,4 frente a 59,6 en debug; 59,9 frente a 59,8 en release) son variación de pasadas cortas con VSync, no un benchmark. La arena 3D release tuvo una segunda pasada con 59,6 de media (mín. 56,9), sin que el modelo se cargue en ese modo; se reporta tal cual. No se optimizó nada a ciegas.

## Tamaño de artefactos

| Artefacto | T9 (referencia) | T10 | Diferencia |
| --- | ---: | ---: | ---: |
| `arena-bevy.exe` release | 197.226.135 B (188,09 MiB) | **197.550.499 B (188,40 MiB)** | **+324.364 B (+0,16 %)** |
| ZIP Windows con assets | 48.193.198 B (45,96 MiB) | **49.410.953 B (47,12 MiB)** | **+1.217.755 B (+2,53 %)** |
| `.wasm` empaquetado | 128.170.713 B (122,23 MiB) | **128.400.147 B (122,45 MiB)** | +229.434 B (+0,18 %) |
| Sitio Wasm completo | 128.397.027 B (122,45 MiB) | **132.288.102 B (126,16 MiB)** | +3.891.075 B (+3,03 %) |
| `knight.glb` + `LICENCIA.md` | — | **3.661.536 B (3,49 MiB)** | — |

El ejecutable crece 0,31 MiB por el código de carga/animation graph; el ZIP crece 1,16 MiB porque incorpora el modelo y la licencia. `Cargo.toml`/`Cargo.lock` no cambiaron y no se tocó `[profile.release]`.

**Wasm:** compila y se empaqueta con **0 avisos**; el sitio incluye `assets/modelos/knight.glb` y su licencia. **No se repitió la prueba de navegador** en T10. Siguen las limitaciones conocidas: configuración por defecto embebida, sin lectura del TOML, récords en 0 sin persistir, audio tras gesto del usuario, servicio por HTTP(S) y carga del GLB por HTTP.

## Archivos de evidencia

| Archivo o carpeta | Contenido |
| --- | --- |
| [`arbol_src.txt`](arbol_src.txt) | Árbol T9 → T10 con líneas, bytes, deltas y assets |
| [`animaciones_glb.txt`](animaciones_glb.txt) | Las 76 animaciones con índice, canales y duración |
| [`formato.log`](formato.log), [`clippy.log`](clippy.log), [`pruebas_unitarias.log`](pruebas_unitarias.log) | `fmt`, `clippy` y 31 pruebas |
| [`compilacion_debug.log`](compilacion_debug.log), [`compilacion_release.log`](compilacion_release.log), [`compilacion_wasm.log`](compilacion_wasm.log), [`empaquetado_wasm.log`](empaquetado_wasm.log), [`empaquetado_windows.log`](empaquetado_windows.log) | Builds y empaquetado |
| [`resumen.json`](resumen.json), [`consola_plataformas3d.log`](consola_plataformas3d.log), [`consola_limpia.log`](consola_limpia.log), [`record_arena.json`](record_arena.json), [`record_plataformas.json`](record_plataformas.json), [`record_plataformas_3d.json`](record_plataformas_3d.json) | E2E del modelo debug |
| [`01_menu.png`](01_menu.png) … [`10_fin_rapido.png`](10_fin_rapido.png), [`plataformas3d.gif`](plataformas3d.gif) | Capturas y GIF del modelo debug |
| [`release/`](release/) | E2E del modelo contra el paquete release |
| [`config_primitiva.toml`](config_primitiva.toml), [`plataformas3d_primitiva/`](plataformas3d_primitiva/) | E2E con el modelo apagado (debug y `release/`) |
| [`arena/`](arena/), [`plataformas2d/`](plataformas2d/) | Regresiones debug y `release/` |
| [`empaquetado_windows.json`](empaquetado_windows.json), [`empaquetado_wasm.json`](empaquetado_wasm.json), [`SHA256SUMS_windows.txt`](SHA256SUMS_windows.txt), [`SHA256SUMS_artefactos.txt`](SHA256SUMS_artefactos.txt) | Manifiestos y hashes generados en `dist/` (no versionado) |

## Criterios de cierre

| Criterio | Resultado |
| --- | --- |
| El jugador de plataformas 3D se renderiza con glTF en vez del cubo primitivo | **Sí**: capturas `02`–`07` y GIF; el log registra la carga de `modelos/knight.glb` |
| Física igual: misma caja, salto, monedas y meta; solo cambia lo visual | **Sí**: `plataformas_comun.rs` sin cambios; pivote visual separado; E2E 5/5 y dos finalizaciones |
| El personaje mira hacia donde se mueve | **Sí**: `orientar_jugador_plataformas3d` gira solo el pivote; capturas corriendo/saltando mirando a la derecha |
| Animaciones `Idle`, `Running_A` y `Jump_Idle` conectadas y pausadas con el juego | **Sí**: grafo y transiciones en `modelo_jugador.rs`; capturas de los tres estados y pausa congelada |
| Modelo CC0 con licencia, trazabilidad y peso; sin texturas externas | **Sí**: GLB autocontenido, 76 animaciones, 3,49 MiB + 2 KiB de licencia, hash y commit en `LICENCIA.md` |
| Carga perezosa y sin coste en arena/2D/menú | **Sí**: `OnEnter(Plataformas3d)`; los logs de arena y 2D no cargan el GLB; regresiones verdes |
| Interruptor `usar_modelo_gltf` y vuelta a la primitiva | **Sí**: E2E debug/release con `config_primitiva.toml`, 0 ERROR/0 WARN |
| Arena y plataformas 2D sin cambio de comportamiento | **Sí**: regresiones debug/release, 0 ERROR/0 WARN; solo cambia la versión del menú y el texto asociado |
| Pruebas, formato y lint | **Sí**: 31/31, `fmt --check` y `clippy --all-targets` limpios |
| Paquete release y Wasm | **Sí**: empaquetados con 0 avisos; release probado sin `CARGO_MANIFEST_DIR`; Wasm no probado en navegador |
| Captura/GIF del caballero, fin 5/5 y documentación | **Sí**: capturas `01`–`10`, GIF, manifests, `PLAN.md`, `README.md`, `INSTRUCCIONES.md` y este informe |
| No empezar el Tranche 11 | **Sí**: se espera indicación de Dani |

## Límites y notas honestas

- **Un solo personaje:** se probó únicamente el Knight. Los demás personajes y accesorios del pack no se importaron ni se probaron.
- **Solo tres animaciones conectadas:** `Idle`, `Running_A` y `Jump_Idle`. Las otras 73 existen en el GLB pero no se usan; no hay animaciones de ataque, daño, muerte, aterrizaje o strafe conectadas, ni mezcla direccional. En el aire se usa `Jump_Idle` tanto al subir como al bajar.
- **La física no sigue la silueta:** la caja AABB es la del T9; el modelo visual se escala 0,62 y se coloca con los pies en el fondo de la caja. El pivote visual gira, pero la caja de colisión no gira ni cambia.
- **La E2E localiza la capa roja solo para la espera inicial y la X de inicio.** El recorrido de 5/5 usa un patrón por tiempo (`D` + `Space` cada 0,20 s), no una IA adaptativa. Si se cambia el nivel, la velocidad o el modelo, hay que revisar el script. El script conserva helpers del recorrido adaptativo heredados de T9 que el flujo final no usa.
- **El test unitario del GLB es estructural:** valida cabecera, JSON, animaciones, licencia y tamaño, pero no instancia el modelo ni ejecuta el `AssetServer` sin ventana. La carga real y las animaciones se verifican en la E2E con ventana y en las capturas.
- **La pausa se verifica por el HUD:** se compara la franja superior a 0 y 1,2 s; el escenario 3D es estático. El cursor se retira de los botones para no medir el realce *hover*. `pausar_animaciones_modelo` forma parte del código, pero la E2E no inspecciona huesos fotograma a fotograma.
- **Dos pasadas release previas de regresión fallaron por automatización de ventana**, no por consola: un clic en el botón del fin 3D no se registró y una captura de plataformas 2D salió vacía. Ambas se repitieron y las pasadas finales quedaron en verde con 0 ERROR/0 WARN. Los resúmenes finales son los de las pasadas válidas.
- **No se probó audio físico ni mando físico:** igual que en tranches anteriores, la E2E usa mensajes Win32 y capturas; los OGG y el mando compilan y se cargan, pero no se comprueba el altavoz ni hardware de mando.
- **Wasm no se probó en navegador en T10:** solo compilación y empaquetado con 0 avisos. El GLB se copia al sitio y la carga perezosa es la misma ruta, pero no hay evidencia WebGL de su carga en navegador.
- **FPS:** las muestras son cortas y con VSync en la PC de evidencia (Ryzen 7 5700X + RTX 4060, Rust GNU 1.101.0), no en la PC de Dani. La segunda pasada de arena 3D release bajó a 59,6 de media (mín. 56,9); el modelo no se carga en arena. No se hizo perfilado GPU ni optimización.
- **Tamaño:** el ZIP crece 1,16 MiB por el modelo CC0; el ejecutable crece 0,31 MiB. No se tocó el perfil release. El test impone < 5 MiB para modelo + licencia, y se cumple con 3,49 MiB.

**No se inicia el Tranche 11. Queda pendiente el visto bueno de Dani.**
