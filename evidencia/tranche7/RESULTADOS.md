# Evidencia · Tranche 7 (Modularizar `main.rs`)

Fecha: 29 de diciembre de 2026 (hora local).
Alcance: **solo reorganización de código**. No se añadieron features, dependencias ni cambios de firmware/lógica. Los textos visibles de la interfaz y los títulos de ventana **siguen diciendo «Tranche 6» a propósito** para no cambiar comportamiento; este informe y la documentación sí se refieren al Tranche 7.

## Resultado de la modularización

`src/main.rs` pasó de **3.172 líneas / 116.495 bytes** a **136 líneas / 4.585 bytes**. Ahora solo declara módulos, importa lo necesario y registra recursos, plugins, estados, sistemas y observadores. Los módulos quedan entre 44 y 747 líneas; ninguno supera 1.500.

### Árbol de `src/` antes y después

Antes (commit `daa614a`, Tranche 6):

```
src/main.rs    3172 líneas    116 495 bytes
```

Después (Tranche 7):

```
src/arena2d.rs    567 líneas     20 153 bytes
src/arena3d.rs    747 líneas     26 666 bytes
src/audio.rs       44 líneas      1 416 bytes
src/comun.rs      249 líneas      7 362 bytes
src/config.rs     519 líneas     20 458 bytes
src/hud.rs        619 líneas     21 879 bytes
src/inicio.rs     130 líneas      4 380 bytes
src/main.rs       136 líneas      4 585 bytes
src/record.rs     344 líneas     12 238 bytes
TOTAL           3 355 líneas    119 137 bytes en 9 archivos
```

Mismo árbol en [`arbol_src.txt`](arbol_src.txt). El total de líneas sube 183 (5,8 %) por los imports, la documentación de módulos, los envoltorios de pruebas y la visibilidad `pub(crate)`, no por lógica nueva.

### Responsabilidad de cada módulo

| Módulo | Contenido | Pruebas |
| --- | --- | --- |
| `main.rs` | Declaración de módulos, `App`, recursos, plugins, `init_state`, registro/orden de sistemas y observador de botones. | 0 |
| `inicio.rs` | **Módulo añadido** para el sistema de arranque (`iniciar`), la limpieza de entidades (`limpiar_partida`) y `plugin_assets` (config del `AssetPlugin` nativo/Wasm). | 0 |
| `config.rs` | Structs de TOML, valores por defecto, `ConfigJuego`, carga/validación, `directorio_assets` y `ruta_configuracion`. | 7 |
| `comun.rs` | `EstadoJuego`, `FaseUpdate`, `Pausa`, componentes compartidos (`Jugador`, `Enemigo`, `Proyectil`, `Particula`), recursos compartidos (vida, puntaje, oleada, aparición, cadencia, azar, puntero), geometría de arena, marcadores de cámara y activación de cámaras. | 1 |
| `arena2d.rs` | Jugador, enemigos, proyectiles, oleadas, colisiones, partículas y `SpritesJuego`/`EntidadJuego` del modo 2D. | 2 |
| `arena3d.rs` | Escena y arena 3D, cámara, movimiento, apuntado/disparo, oleadas, colisiones, partículas y recursos de malla/material 3D. | 2 |
| `hud.rs` | Interfaz (HUD, menú, pausa, derrota), macro de botón, textos, botones, entrada global/observador, títulos de ventana y FPS. | 0 |
| `audio.rs` | Carga de música/SFX, `RecursosAudio`, volúmenes y test de recursos de audio. | 1 |
| `record.rs` | `Record`, carga/escritura atómica, respaldo, errores, guardado diferido `guardar_record_si_toca` y `VERSION_GUARDADO`. | 4 |

**Total de pruebas: 17** (7 config, 4 record, 2 arena2d, 2 arena3d, 1 comun, 1 audio). Cada prueba se movió al módulo dueño del código que ejercita; en `main.rs` no queda ninguna. 

### Ajustes respecto a la propuesta inicial (y por qué)

- **Se añadió `inicio.rs`** (no estaba en la lista de módulos propuesta). `iniciar` —cámaras, fondo 2D, UI, audio, sprites, logs de arranque— y `limpiar_partida` no son lógica de juego; sacarlos deja `main.rs` en 136 líneas y evita mezclar composición con registro de sistemas.
- **Constantes de valores por defecto** (vida, velocidades, daño, oleadas, partículas) viven en `config.rs`; las constantes de geometría/estado compartido en `comun.rs`; las de la cámara/alturas 3D en `arena3d.rs`; los volúmenes en `audio.rs`; las de persistencia en `record.rs`; y `INTERVALO_FPS` en `hud.rs`.
- **`EstadoJuego`, `FaseUpdate`, `Pausa` y los marcadores de cámara** quedaron en `comun.rs` para que todos los módulos los compartan sin depender de `main.rs`. `activar_camara_2d/3d` también se movieron allí. Esto conserva la máquina de estados y la UI sin cambios.
- **Pruebas:** se repartieron en módulos `#[cfg(test)] mod pruebas` junto a su código; los helpers de guardado se movieron con las pruebas de récord. Se mantienen los mismos 17 nombres de prueba y el mismo número.
- **Visibilidad:** los ítems que se usan entre módulos pasaron a `pub(crate)` (y los campos/métodos necesarios). No cambian firmas, valores ni orden de sistemas.
- **Textos y títulos:** se conservaron idénticos a T6, incluido «Tranche 6», para poder reutilizar la E2E de T6 sin modificarla y no alterar comportamiento.

## Compilación, formato y lint

`Cargo.toml` y `Cargo.lock` **no cambiaron**; no hay dependencias nuevas ni ajustes de perfil de release.

| Comprobación | Resultado | Evidencia |
| --- | --- | --- |
| `cargo test --offline` | **17 passed; 0 failed** (12,35 s) | [`pruebas_unitarias.log`](pruebas_unitarias.log) |
| `cargo fmt --check` | salida vacía, **código 0** | [`formato.log`](formato.log) |
| `cargo clippy --offline --all-targets` | **0 avisos** | [`clippy.log`](clippy.log) |
| `cargo build --offline` (debug) | 14,10 s; **0 avisos** | [`compilacion_debug.log`](compilacion_debug.log) |
| `cargo build --release --offline` | 15,25 s; **0 avisos** | [`compilacion_release.log`](compilacion_release.log) |
| `cargo build --release --target wasm32-unknown-unknown --offline` | 8,92 s; **0 avisos** | [`compilacion_wasm.log`](compilacion_wasm.log) |

## Regresión E2E

Se reutilizó **sin modificar** `tools/evidencia_tranche6.py`, cambiando solo `ARENA_BEVY_EVIDENCIA_SALIDA` a `evidencia/tranche7`. Hace las dos pasadas del T6:

1. Configuración por defecto: menú → 2D con disparo asistido (bajas, puntos, partículas) → pausa 2D congelada → menú → arena 3D → ratón y clic izquierdo → combate 3D con `Espacio`+`D` → pausa 3D congelada → reanudar con `P` → pausa → botón **VOLVER AL MENU** → botón **ARENA 3D** → pausa → `M` → menú.
2. Con [`../tranche6/config_3d_prueba.toml`](../tranche6/config_3d_prueba.toml): oleada 1 (8 enemigos) → oleada 2 (12) → sin disparar, **DERROTA 3D con 300 puntos, récord 300 y NUEVO RECORD** → `R` reintenta → pausa → `M` → menú.

### Resultados

| Pasada | Duración | Consola | Salida | Puntos 2D / partículas | Puntos 3D / partículas | Registro 3D |
| --- | --- | --- | --- | --- | --- | --- |
| Debug (`target/debug/arena-bevy.exe`) | 40,6 s | **0 ERROR / 0 WARN** | 0, cierre limpio | 110 / 21 | 180 / 28 | 180 antes del reintento |
| Release empaquetado sin `CARGO_MANIFEST_DIR` | 39,3 s | **0 ERROR / 0 WARN** | 0, cierre limpio | 110 / 14 | 180 / 28 | 180; 300 en la config de prueba |

- Debug SHA-256: `08ab286eb67599a331fc6facf2fa5c32a2b710d5838761e6d3c4a6eefecddd3b`.
- Release empaquetado SHA-256: `8df6784ed0bfbe7b45057a30f8de5d87d3968675106124b563889e5a9a96949e`.
- `pausa_2d_congela=true`, `pausa_3d_congela=true`, `reanudar_3d_con_p=true`, `boton_pausa_3d_ok=true`, `boton_arena3d_ok=true`, `nuevo_record_3d=true`, `cierre_forzado=false`, `codigo_salida=0` en ambas pasadas.
- Todos los títulos de ventana, récords y mensajes de estado son los mismos que en T6 (la UI sigue rotulada «Tranche 6»). 
- Resúmenes completos: [`resumen.json`](resumen.json) (debug) y [`release/resumen.json`](release/resumen.json); consolas: [`consola_limpia.log`](consola_limpia.log).

### FPS con VSync

Muestras de la línea `FPS: …` del juego, 1280×720, VSync (~60 FPS), en la misma E2E:

| Estado | Debug: muestras · mín / media / máx | Release: muestras · mín / media / máx |
| --- | --- | --- |
| Partida 2D (`jugando`) | 5 · 59,9 / **60,0** / 60,0 | 5 · 59,9 / **60,0** / 60,1 |
| Pausa 2D | 1 · 59,9 / 59,9 / 59,9 | 1 · 60,0 / 60,0 / 60,0 |
| Arena 3D (`escena3d`) | 13 · 58,7 / **59,9** / 60,2 | 13 · 58,7 / **59,9** / 60,2 |
| Pausa 3D (`pausa3d`) | 1 · 60,0 / 60,0 / 60,0 | 1 · 60,2 / 60,2 / 60,2 |
| Arena 3D, config de prueba | 9 · 59,7 / 60,0 / 60,1 | 9 · 59,9 / 60,0 / 60,2 |
| Menú (incluye arranque) | 4 · 22,8 / 50,8 / 60,3 | 4 · 46,3 / 56,6 / 60,1 |

Las medias de 2D y 3D son 60,0 y 59,9 FPS, igual que la referencia del T6 (60,0 / 59,9). Las muestras de menú incluyen la inicialización de pipelines y no son comparables entre pasadas.

## Tamaño del release

| Artefacto | T6 (referencia) | T7 | Diferencia |
| --- | --- | --- | --- |
| `arena-bevy.exe` release | 196 454 543 B (187,35 MiB) | **196 533 120 B (187,43 MiB)** | **+78 577 B (+0,04 %)** |
| ZIP Windows con assets | 48 000 878 B (45,78 MiB) | 48 026 016 B (45,80 MiB) | +25 138 B (+0,05 %) |
| `.wasm` empaquetado (`wasm-bindgen`) | 127 671 882 B (121,76 MiB) | 127 792 717 B (121,87 MiB) | +120 835 B (+0,09 %) |

El release **no se mantuvo exactamente en el tamaño del T6**: creció 78.577 bytes (+0,04 %). No hay código funcional ni dependencias nuevas; el cambio es consistente con metadatos/símbolos de módulos y con decisiones de codegen/inlining al repartir el crate. No se tocó `[profile.release]` para no salirme del alcance de «solo reorganización». Si se quiere que el ejecutable sea ≤ al del T6, la opción sería añadir `strip`/LTO en un tranche aparte; no se aplicó aquí.

## Wasm

El código modular **compila para `wasm32-unknown-unknown` en release con 0 avisos** y se volvió a ejecutar `wasm-bindgen` + `tools/empaquetar_wasm.py` para actualizar `dist/arena-bevy-wasm/` con el Wasm modular. No se repitió la prueba de navegador en este tranche; la comprobación de comportamiento solicitada es la E2E de escritorio. El sitio T7 quedó en 127 997 706 bytes (122,07 MiB); su manifiesto está en [`empaquetado_wasm.json`](empaquetado_wasm.json).

## Archivos de evidencia

| Archivo o carpeta | Contenido |
| --- | --- |
| `arbol_src.txt`, este informe | Árbol antes/después, responsabilidades, métricas y criterios |
| `pruebas_unitarias.log`, `clippy.log`, `formato.log`, `compilacion_*.log` | Pruebas, lint, formato y builds debug/release/Wasm |
| `01_menu_tranche6.png` … `14_3d_reintento.png`, `arena3d.gif` | Capturas y GIF de la E2E debug modular |
| `consola_1_default.log`, `consola_2_config3d.log`, `consola_limpia.log`, `resumen.json` | Logs y resumen de la pasada debug |
| `record_run1.json(.bak)`, `record_run2.json(.bak)` | Récords de prueba 180 y 300 |
| `release/` | Misma E2E contra el paquete release sin `CARGO_MANIFEST_DIR` |
| `empaquetado_windows.json`, `empaquetado_wasm.json`, `SHA256SUMS_windows.txt` | Manifiestos de los paquetes T7 generados en `dist/` |

## Criterios de cierre

| Criterio | Estado |
| --- | --- |
| `main.rs` reducido a arranque/registro | **Sí**: 136 líneas, 4.585 bytes; solo `mod`, imports y `main()` |
| Módulos claros con responsabilidades | **Sí**: 8 módulos + `inicio.rs`; ninguno supera 747 líneas |
| 17 pruebas siguen pasando | **Sí**: 17/17; repartidas junto a su código |
| `fmt` y `clippy` limpios | **Sí** |
| E2E corto menú → 2D → pausa → 3D → derrota/menú, 0 ERROR/0 WARN, código 0 | **Sí**: debug 40,6 s y release 39,3 s, ambos con consola limpia y salida 0 |
| FPS 2D y 3D con VSync sin bajar de 60,0 / 59,9 | **Sí**: medias 60,0 / 59,9 en debug y release |
| Tamaño release no creció respecto a T6 | **No literalmente**: 187,43 MiB frente a 187,35 MiB (**+78.577 B, +0,04 %**); documentado y sin cambios de perfil/dependencias |
| Sin cambios de comportamiento | **Sí**: mismos controles, config, textos, récords, oleadas y flujos; E2E T6 reutilizada sin modificar |
| Sin cambios de Bevy/dependencias | **Sí**: `Cargo.toml` y `Cargo.lock` sin tocar |
| PLAN.md y evidencia actualizados | **Sí**: este informe y `PLAN.md`; sin empezar el Tranche 8 |

## Límites y notas honestas

- La refactorización se verificó con la suite unitaria existente (17 pruebas, ninguna nueva) y con la E2E de regresión del T6; no se añadieron pruebas de arquitectura específicas (por ejemplo, lint de imports o de límites de tamaño).
- El tamaño del release creció 78.577 bytes; no se compensó con `strip`, LTO ni cambio de perfil porque el encargo era solo reorganizar.
- No se repitió la prueba Wasm en navegador; sí se compiló y empaquetó con 0 avisos.
- Los títulos de ventana y textos visibles mantienen «Tranche 6» a propósito para conservar el comportamiento; solo la documentación y los nombres de archivos de evidencia identifican el Tranche 7.
- El repositorio queda pendiente de visto bueno de Dani; **no se inicia el Tranche 8**.
