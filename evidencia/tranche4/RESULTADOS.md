# Evidencia · Tranche 4 (Herramientas y datos)

Fecha: 28 de diciembre de 2026 (hora local; los logs UTC son del 29-dic-2026).
Se midió en el mismo PC Windows que los tranches 2 y 3, con Rust 1.101.0 y el objetivo GNU.

## Entorno y dependencias

- **PC:** AMD Ryzen 7 5700X (8 núcleos) · 31,9 GiB de RAM · NVIDIA GeForce RTX 4060 (driver 610.88) · Windows 11 Pro, kernel 26300 · Vulkan
- **Rust:** 1.101.0, `stable-x86_64-pc-windows-gnu`; **Bevy 0.20.1** con features por defecto.
- **Dependencias directas nuevas en `Cargo.toml`:** `serde = "1.0"` (con `derive`) y `toml = "1.2"`. Las versiones resueltas (`serde 1.0.230`, `toml 1.2.3+spec-1.1.0`) ya estaban en `Cargo.lock` como dependencias transitivas/de build; el diff de `Cargo.lock` son solo las dos líneas de dependencias del paquete raíz. **No se descargó ni añadió ningún crate nuevo.**
- Bevy sigue fijado en 0.20.1; la física sigue siendo propia (sin Rapier).

## Tiempos de compilación (`cargo build --offline`, perfil dev)

| Concepto | Tiempo | Notas |
| --- | --- | --- |
| **Compilación en frío** (target vacío, 576 crates + juego) | **207,3 s** (3 min 27,3 s; Cargo informa `Finished … in 3m 26s`) | 0 warnings, 0 errores; log: [`compilacion_fria.log`](compilacion_fria.log) |
| **Compilación en caliente** (solo `arena-bevy`, tras tocar `src/main.rs`) | **13,9 s** (Cargo informa 13,53 s) | 0 warnings, 0 errores; log: [`compilacion_caliente.log`](compilacion_caliente.log) |
| **Pruebas** (`cargo test --offline`, incremental) | 13,4 s (Cargo: 13,40 s) | **15 pruebas, 0 fallos**; log: [`pruebas_unitarias.log`](pruebas_unitarias.log) |

## Qué se implementó

### 1. Configuración de partida en TOML (`assets/datos/partidas.toml`)

- `version = 1` obligatoria (una versión distinta se rechaza y se cae a los valores por defecto).
- `[jugador]`: `vida`, `velocidad`, `radio`, `intervalo_disparo`, `velocidad_proyectil`, `distancia_boca`, `enfriamiento_golpe`.
- `[proyectil]`: `radio`.
- `[enemigos]`: `radio`, `dano`, `puntos_por_baja`, `bonus_por_oleada`, `max_activos`, `intervalo_aparicion`, `pausa_entre_oleadas`, `variacion_velocidad`, `particulas_por_baja`, `duracion_particula`.
- `[oleadas]`: listas paralelas `enemigos` y `velocidad` (una entrada por oleada; por defecto 7: 20/35/…/110 enemigos y 80/86/…/116 px/s). Las oleadas más allá de la lista se extrapolan con la diferencia entre las dos últimas entradas (por defecto: oleada 8 = 125 enemigos y 122 px/s). Con una sola entrada se repiten sus valores.
- `[sprites]`: rutas relativas a `assets/` para `jugador`, `enemigo`, `proyectil` y `particula`.
- **Validación:** tipos y campos desconocidos los comprueba TOML (`deny_unknown_fields`); después se validan rangos (vida 1–100000, velocidades, radios, listas con la misma longitud y al menos una oleada, 1–2000 enemigos por oleada, rutas relativas sin `..` y con el PNG existente bajo `assets/`). Cualquier error de lectura, sintaxis o validación hace que el juego use `ConfigPartida::default()` y muestre el primer motivo en el menú (`AvisoMenu`) además de un `WARN` en consola. Los valores de `Default` coinciden exactamente con el TOML por defecto (lo comprueba una prueba unitaria).
- **Rutas:** por defecto `assets/datos/partidas.toml` bajo la raíz de assets (`BEVY_ASSET_ROOT`, `CARGO_MANIFEST_DIR/assets` o `assets/` junto al ejecutable). `ARENA_BEVY_CONFIG_FILE` permite usar otro TOML para pruebas o perfiles sin tocar el archivo principal.
- **Lectura:** al arrancar (`ConfigJuego::default`), antes de `Startup`. Cambiar el TOML y relanzar el ejecutable aplica los cambios **sin recompilar**. No hay recarga en caliente mientras el juego está abierto.
- **Efecto en el juego:** todos los sistemas usan la configuración cargada (movimiento, disparo, vida, daño, invulnerabilidad, oleadas, velocidad de enemigos, tope de activos, tiempos de aparición, puntos, bonus, partículas y sprites). Con el TOML por defecto el balance es idéntico al tranche 3.

### 2. Sprites con nombres claros (`assets/sprites/`)

| Archivo | Tamaño | Uso |
| --- | --- | --- |
| `jugador.png` | 64×64, 863 bytes | Nave dorada original del tranche 1 (se conserva el arte y se renombra) |
| `enemigo.png` | 28×28, 322 bytes | Dron rombo rojo con núcleo dorado; ya no se dibuja un cuadrado tintado |
| `proyectil.png` | 8×20, 162 bytes | Láser cian con núcleo blanco |
| `particula.png` | 6×6, 115 bytes | Chispa naranja con centro amarillo; el color/alfa se aplica en el motor |

- `tools/generar_sprites.py` reproduce los cuatro PNG (Pillow, sin antialiasing; la nave original va embebida en base64 en el script). No hay imágenes de terceros.
- El juego carga los sprites con `AssetServer::load` desde las rutas del TOML (`SpritesJuego`), y `assets/sprite.png` (el nombre genérico antiguo) se eliminó del árbol actual. Los commits históricos de los tranches 1–3 conservan su copia.
- Las hitboxes siguen siendo circulares y se configuran aparte (`radio` en `[jugador]`, `[enemigos]`, `[proyectil]`); si se sustituye un sprite por otro de distinto tamaño hay que ajustar esos radios a mano.

## Evidencia E2E: mismo ejecutable, tres configuraciones

`python tools/evidencia_tranche4.py` (21,1 s, tres lanzamientos del **mismo** `target/debug/arena-bevy.exe`; **no se recompiló** entre ninguno). El hash SHA-256 del ejecutable usado en las tres ejecuciones es:

`5b0f8bd65c774eb7d492f04792becde8f2900d8bf331f38e611fbd999d47bcee`

El script redirige el récord de cada ejecución con `ARENA_BEVY_RECORD_FILE` a archivos de esta carpeta; no toca el récord real del usuario. Usa las utilidades Win32 de los scripts anteriores (mensajes dirigidos a la ventana + `PrintWindow`), por lo que no depende de que el juego tenga el foco. Entra al juego con `Enter` y dispara con `Space`; no se tocó código entre ejecuciones.

| Ejecución | Configuración | Lo que se observó |
| --- | --- | --- |
| 1. Por defecto | Sin `ARENA_BEVY_CONFIG_FILE` → `assets/datos/partidas.toml` | Log: `Configuracion cargada: …partidas.toml \| version 1 \| 7 oleadas \| oleada 1: 20 enemigos \| max activos 240`. Título `O1 E20` y captura [`02_partida_por_defecto_20_enemigos.png`](02_partida_por_defecto_20_enemigos.png) con HUD `VIDA 100/100`, `OLEADA 1 \| ENEMIGOS 20`. 0 `WARN`, 0 `ERROR` |
| 2. Config de prueba | `ARENA_BEVY_CONFIG_FILE=evidencia/tranche4/config_prueba.toml` | Log: `…config_prueba.toml \| version 1 \| 3 oleadas \| oleada 1: 8 enemigos \| max activos 50`. Captura [`03_config_prueba_8_enemigos.png`](03_config_prueba_8_enemigos.png): **`VIDA 060/060`, `OLEADA 1 \| ENEMIGOS 8`, `PUNTOS 000000`**. Con disparo asistido se ve `PUNTOS 000025` por baja (antes eran 10) y partículas naranjas; [04_config_prueba_combate.png](04_config_prueba_combate.png). Al morir los 8: log `Oleada 1 superada: +100 puntos (total 300)` (8×25 + bonus 100) y `Oleada 2: 12 enemigos`; captura [`05_config_prueba_ola2_12_enemigos.png`](05_config_prueba_ola2_12_enemigos.png) con **`OLEADA 2 \| ENEMIGOS 12`, `PUNTOS 000300`**. 0 `WARN`, 0 `ERROR` |
| 3. Config inválida | `ARENA_BEVY_CONFIG_FILE=evidencia/tranche4/config_invalida.toml` (copia del TOML por defecto con `max_activos = 0`) | Log: `WARN … Configuracion invalida (enemigos.max_activos debe estar entre 1 y 2000); se usan los valores por defecto.` El menú muestra el aviso en naranja ([`06_menu_config_invalida.png`](06_menu_config_invalida.png)); el log confirma la carga de los valores por defecto (`7 oleadas \| oleada 1: 20 enemigos \| max activos 240`), y al entrar se ve `O1 E20` con `VIDA 100/100` ([`07_fallback_por_defecto_20_enemigos.png`](07_fallback_por_defecto_20_enemigos.png)). 1 `WARN` esperado, 0 `ERROR` |

- **Mismo binario:** las tres ejecuciones usan el mismo hash de ejecutable; solo cambian las variables de entorno y el contenido del TOML. `resumen.json` guarda `exe_sha256`, las líneas `Configuracion cargada: …` y las líneas de oleadas.
- **Config de prueba:** [`config_prueba.toml`](config_prueba.toml) (vida 60, velocidad 360, 8/12/18 enemigos a 55/85/115 px/s, pausa 0,6 s, 25 puntos/baja, bonus 100, 12 partículas por baja).
- **Config inválida:** [`config_invalida.toml`](config_invalida.toml), generada por el script a partir del TOML por defecto cambiando `max_activos = 240` por `0`.
- **Cierres:** las tres ejecuciones terminaron con código **0**, cierre limpio con `WM_CLOSE` y sin cierre forzado. `errores_log` está vacío; el único `WARN` de todo el paquete es el aviso esperado de la config inválida.
- **GIF:** [`combate.gif`](combate.gif) (23 fotogramas, 640×360, 140 ms) muestra el combate con la config de prueba, los sprites nuevos y las partículas.
- **Partículas:** la consola registra hasta **24 partículas simultáneas** con `particulas_por_baja = 12` (el doble que las 7 por defecto), coherente con la configuración.

### FPS de la pasada final

- **8 muestras en estado `jugando`** entre las tres ejecuciones: **mín. 48,8, máx. 60,1, media 58,6** (VSync, build debug).
  - Por defecto: 1 muestra, 60,0 FPS.
  - Config de prueba: 6 muestras, 60,0 / 60,0 / 60,0 / 48,8 / 60,1 / 60,0 (media 58,1); la muestra de 48,8 coincide con el tramo de capturas frecuentes de `PrintWindow` para el GIF.
  - Fallback inválido: 1 muestra, 60,1 FPS.
- Los menús recién abiertos registraron 21,9–27,6 FPS durante el primer segundo (inicialización de pipelines), como en los tranches anteriores. El objetivo de esta pasada es validar configuración y carga de sprites; no es una prueba de rendimiento prolongada.

## Pruebas unitarias (15)

`cargo test --offline` → **15 passed; 0 failed** ([`pruebas_unitarias.log`](pruebas_unitarias.log)). A las 9 del tranche 3 se añadieron:

- `config_archivo_real_coincide_con_los_valores_por_defecto`: lee `assets/datos/partidas.toml`, lo compara con `ConfigPartida::default()` y valida que esté limpio.
- `config_extrapola_oleadas_mas_alla_de_la_lista`: listas `[8, 12, 18]` → oleadas 4 y 5 = 24 y 30 enemigos; velocidades `[50, 70, 100]` → 130, 160; con una sola entrada se repite.
- `config_rechaza_valores_invalidos`: lista de oleadas vacía, longitudes distintas, velocidad 0, sprite fuera de `assets/` (`../`) y versión 99.
- `config_inexistente_usa_defaults_con_aviso`: archivo inexistente → valores por defecto + aviso.
- `config_invalida_cae_a_defaults_con_aviso`: `max_activos = 0` → valores por defecto + aviso; TOML roto → valores por defecto + aviso.
- `sprites_por_defecto_existen`: los cuatro PNG configurados existen y no están vacíos.

`cargo fmt --check` y `cargo clippy --all-targets` terminan sin advertencias.

## Archivos de evidencia

| Archivo | Contenido |
| --- | --- |
| `01_menu_por_defecto.png` | Menú principal con la configuración por defecto |
| `02_partida_por_defecto_20_enemigos.png` | Oleada 1 por defecto: 20 enemigos, vida 100, sprites nuevos |
| `03_config_prueba_8_enemigos.png` | Con `config_prueba.toml`: HUD `VIDA 060/060`, `OLEADA 1 \| ENEMIGOS 8` |
| `04_config_prueba_combate.png` | Combate con la config de prueba: 25 puntos por baja, proyectiles y partículas |
| `05_config_prueba_ola2_12_enemigos.png` | Oleada 2 de la config de prueba: 12 enemigos y 300 puntos |
| `06_menu_config_invalida.png` | Menú con el aviso naranja de configuración inválida |
| `07_fallback_por_defecto_20_enemigos.png` | Misma config inválida: cae a los valores por defecto (20 enemigos, vida 100) |
| `combate.gif` | 23 fotogramas (640×360) del combate con la config de prueba |
| `config_prueba.toml` | Configuración alternativa usada en la ejecución 2 |
| `config_invalida.toml` | Configuración con `max_activos = 0` usada en la ejecución 3 |
| `consola_1_default.log`, `consola_2_config_prueba.log`, `consola_3_config_invalida.log` | Logs crudos de cada una de las tres ejecuciones |
| `consola_limpia.log` | Los tres logs sin códigos ANSI, separados por ejecución |
| `resumen.json` | Hash del ejecutable, configuraciones, título-log, oleadas, FPS, partículas, capturas, errores/avisos |
| `record_prueba.json`, `record_prueba.json.bak` | Récord de la partida con config de prueba (300 y su respaldo anterior); las otras ejecuciones no llegaron a puntuar |
| `compilacion_fria.log`, `compilacion_caliente.log`, `pruebas_unitarias.log` | Logs de compilación y pruebas |

## Criterios del tranche 4

| Requisito del plan | Estado |
| --- | --- |
| Configuración de oleadas/enemigos desde archivo RON/TOML, sin recompilar | Sí: TOML `assets/datos/partidas.toml`; mismo ejecutable con configuración por defecto (20 enemigos) y de prueba (8 → 12 enemigos, vida 60, puntos 300) sin recompilar |
| Configuración tolerante a errores | Sí: TOML inválido o valores fuera de rango → aviso en menú y en log, y valores por defecto; una config inválida acaba jugando con 20 enemigos y vida 100 |
| Carga de sprites desde `assets/` con nombres claros | Sí: `assets/sprites/jugador.png`, `enemigo.png`, `proyectil.png`, `particula.png`, cargados desde `[sprites]`; capturas con los cuatro sprites nuevos |
| Evidencia de cierre (capturas/GIF, tiempos, FPS, consola limpia, pruebas) | Sí: este informe y sus archivos; 3 ejecuciones con salida 0, 0 `ERROR`, un `WARN` esperado solo en la config inválida, 15 pruebas unitarias y `fmt`/`clippy` limpios |

## Límites y notas honestas

- **Recarga:** el TOML se lee al arrancar; para aplicar cambios hay que relanzar el ejecutable (no hace falta recompilar). No hay recarga en caliente ni editor de configuración.
- **Sprites:** las rutas se validan y el archivo debe existir al arrancar; si falta un PNG, se cae a la configuración por defecto con aviso. Los sprites de proyectil/partícula asumen sus tamaños nativos (8×20 y 6×6); si se reemplazan por imágenes más grandes, el tamaño visual cambia y las hitboxes se ajustan a mano con los campos `radio`.
- **Formato:** se eligió TOML y no se añadió soporte RON. Tampoco se añadió física Rapier.
- **Récord y sonido:** se mantiene lo del tranche 3 (JSON atómico con `.bak`, audio OGG original). La evidencia de este tranche no repite el flujo de pausa/derrota/récord ni la escucha de audio; eso está en [`evidencia/tranche3/RESULTADOS.md`](../tranche3/RESULTADOS.md). El script de T4 sí redirige el récord para no tocar el real.
- **FPS:** muestra pequeña (8 muestras de juego) y una muestra de 48,8 FPS durante las capturas frecuentes del GIF; no es una medida de rendimiento larga. La referencia de 110 enemigos y la evidencia de rendimiento siguen en el tranche 2.
- **Mando:** no se probó con mando físico.
- **Evidencia histórica:** el tranche 3 corresponde al commit `6d44412`, el tranche 2 al `95a923a` y el tranche 1 al `8c93745`. Con el código actual (`Tranche 4`) los scripts antiguos no son aplicables sin usar su commit; el script vigente es `tools/evidencia_tranche4.py`. `assets/sprite.png` existía en esos commits; aquí se sustituyó por `assets/sprites/*.png`.
- **Fuera de alcance (T5):** escena 3D mínima, build release Windows, prueba Wasm y comparación de tamaño/rendimiento.
