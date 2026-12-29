# Motor en Rust con Bevy — plan

Decidido con Dani el 28 dic 2026: motor en **Rust con Bevy** (Blood queda solo como posible prototipo desechable en Wasm), 2D y 3D empezando por 2D, juego de prueba nuevo: **arena de disparos vista cenital**.

**Método:** Mugiwara marca el camino, DeepSeek ejecuta en la PC Windows de Dani, mide y trae evidencia; al decidir, 2-3 opciones con datos y Dani elige. Cada tranche jugable antes de seguir.

## Tranche 1 · Base — implementado y medido (28-dic-2026)
- Instalar/confirmar Rust (rustup) y crear proyecto con Bevy.
- Ventana, loop, input teclado + mando, un sprite que se mueve con WASD/flechas.
- Evidencia: captura/video corto, tiempo de compilación en frío y en caliente, FPS.
- Criterio de cierre: corre en Windows sin errores de consola.

## Tranche 2 · Núcleo 2D — implementado y medido (28-dic-2026; evidencia en `evidencia/tranche2/RESULTADOS.md`)
- Cámara cenital, arena con límites, entidades ECS: jugador, enemigos que persiguen, proyectiles.
- Colisiones círculo-círculo, vida/daño, oleadas crecientes.
- HUD mínimo: vida, oleada, puntaje.
- Evidencia: captura con 100+ enemigos en pantalla y FPS medido.

## Tranche 3 · Juego de prueba cerrado — implementado y medido (28-dic-2026; evidencia en `evidencia/tranche3/RESULTADOS.md`)
- Arena completa: menú, partida, game over, reinicio, pausa.
- Audio básico (disparo, impacto, música o loop), partículas al morir enemigos.
- Guardado de puntaje máximo en archivo.
- Criterio: partida completa de principio a fin sin tocar código.

## Tranche 4 · Herramientas y datos — implementado y medido (28-dic-2026; evidencia en `evidencia/tranche4/RESULTADOS.md`)
- Configuración de oleadas/enemigos desde archivo (RON/TOML), sin recompilar.
- Carga de sprites desde carpeta assets con nombres claros.

## Tranche 5 · 3D y empaque — implementado y medido (29-dic-2026; evidencia en `evidencia/tranche5/RESULTADOS.md`)
- Escena 3D mínima sobre el mismo núcleo: cámara, modelo de nave con primitivas, luces con sombras, suelo, balizas y movimiento con seguimiento de cámara. Acceso desde el menú (botón ESCENA 3D / tecla 3) y vuelta con Esc/M. Es una demo, sin combate 3D.
- Build release de Windows empaquetado con assets (187,05 MiB de exe; 45,73 MiB de ZIP) y probado sin `CARGO_MANIFEST_DIR`. Baseline T4 release (solo 2D): 186,80 MiB; la escena 3D añade 0,25 MiB.
- Wasm con `wasm-bindgen 0.2.131` probado en Chrome headless: menú, 2D, pausa, escena 3D, movimiento y vuelta al menú, con 0 errores de consola. Límites: configuración por defecto embebida, récord en 0 sin persistencia, sin GPU real en la prueba y sitio de 121,68 MiB.
- Rendimiento nativo con VSync: 60,0 FPS de media en 2D y 59,4 (debug) / 60,0 (release) en 3D; 16 pruebas unitarias, `fmt`/`clippy` limpios.
- **Estado:** aprobado por Dani; dio paso al Tranche 6. Era el último tranche del plan original.

## Tranche 6 · Arena 3D jugable — implementado y medido (29-dic-2026; evidencia en `evidencia/tranche6/RESULTADOS.md`)
- Fase nueva elegida por Dani como opción 1 tras cerrar el plan original: convertir la escena 3D en una arena jugable.
- Cámara 3D cenital inclinada fija; reutiliza vida, oleadas, puntaje, récord, configuración TOML, HUD, pausa y estados. Enemigos, disparo con ratón o apuntado asistido, colisiones en el plano XZ, partículas, pausa, derrota y reintento.
- E2E debug 40,4 s y release empaquetado sin `CARGO_MANIFEST_DIR` 39,4 s: 0 `ERROR`/0 `WARN`, código 0; 2D con 120 puntos/14 partículas y 3D con hasta 180 puntos/21 partículas (debug) y 170/28 (release); config de prueba: oleada 1→2, derrota 3D con 300 puntos, récord 300/NUEVO RECORD y reintento.
- FPS con VSync: 2D 60,0 de media; 3D 59,9 de media en debug/release. Release T6 187,35 MiB (ZIP 45,78 MiB), +0,30 MiB sobre T5; sitio Wasm 121,95 MiB.
- 17 pruebas unitarias, `fmt`/`clippy` limpios. Wasm en Chrome headless (SwiftShader): flujo completo hasta pausa 3D y menú con 0 errores de consola, 13 enemigos y 20 puntos visibles en logs; FPS 4–6 solo por software.
- **Bugfix:** se corrigió el disparo 2D que el `Single` de cámara de T5 omitía al existir dos cámaras; verificado con puntos y partículas en el E2E 2D.
- **Estado:** aprobado por Dani; dio paso al Tranche 7.

## Tranche 7 · Modularizar `main.rs` — implementado y medido (29-dic-2026; evidencia en `evidencia/tranche7/RESULTADOS.md`)
- Solo reorganización, sin features ni cambios de comportamiento, controles, números, config o récord; `Cargo.toml`/`Cargo.lock` sin cambios.
- `src/main.rs` pasó de 3.172 líneas / 116.495 bytes a **136 líneas / 4.585 bytes**. Quedan 9 archivos: `main`, `inicio` (añadido para el arranque y la limpieza), `config`, `comun`, `arena2d`, `arena3d`, `hud`, `audio` y `record`; el mayor es `arena3d.rs` con 747 líneas. Total 3.355 líneas / 119.137 bytes.
- Las 17 pruebas se repartieron junto a su código (config 7, record 4, arena2d 2, arena3d 2, audio 1, comun 1); `cargo test`, `fmt --check` y `clippy --all-targets` limpios.
- Regresión con el mismo `tools/evidencia_tranche6.py` sin modificar: debug 40,6 s y release 39,3 s, 0 `ERROR`/0 `WARN`, código 0, pausa/derrota/reintento completos; 60,0 FPS de media en 2D y 59,9 en 3D (VSync) en debug y release.
- Release T7 196.533.120 B (187,43 MiB), **+78.577 B (+0,04 %)** frente a T6 (187,35 MiB); ZIP 45,80 MiB. No se tocó el perfil release. Wasm compila y se empaqueta con 0 avisos; no se repitió su prueba de navegador.
- Evidencia: capturas, GIF, logs, `arbol_src.txt`, manifiestos y `RESULTADOS.md` en `evidencia/tranche7/`.
- **Estado:** aprobado por Dani; dio paso al Tranche 8.

## Tranche 8 · Mini segundo juego: plataformas de un nivel — implementado y medido (29-dic-2026; evidencia en `evidencia/tranche8/RESULTADOS.md`)
- **Juego nuevo en `src/plataformas.rs`** (527 líneas): nivel de una pantalla con suelo, 6 bloques, 5 monedas, meta visible y jugador con gravedad, salto y aterrizaje. Caer fuera del nivel reaparece en el inicio. La meta muestra la pantalla de fin con tiempo, monedas y récord; el mejor tiempo (menor, en ms) se guarda aparte del récord de arena. Pausa y vuelta al menú comparten la máquina de estados y el HUD de la arena.
- **Acceso:** tecla `P` en el menú (sin tercer botón, para conservar el layout y la E2E de arena). Controles: `A/D` o flechas para moverse; `Espacio/W/Arriba` para saltar; `Esc/P` pausa; `M` en pausa vuelve al menú; `R/Enter` o botones en el fin.
- **Reuso, sin copiar arena:** `config.rs` gana la sección opcional `[plataformas]` (compatible con TOML antiguos), `hud.rs` los estados/HUD/fin, `audio.rs` los SFX `salto/moneda/meta`, `record.rs` `RecordPlataformas` con archivo y variable de entorno propios, y `comun.rs` solo dos variantes de `EstadoJuego`. **No se extrajo código a `comun.rs` ni se tocaron `arena2d.rs`/`arena3d.rs`**; la física AABB es propia de `plataformas.rs`. Sin dependencias nuevas (`Cargo.toml`/`Cargo.lock` intactos).
- **Pruebas:** **25/25** en verde (17 previas + 7 de física/monedas/meta/caída/tiempo + 1 de récord de plataformas); `fmt --check` y `clippy --all-targets` limpios. 4.398 líneas / 155.716 bytes en 10 archivos; `plataformas.rs` es el cuarto mayor con 527 líneas.
- **E2E plataformas:** debug 28,3 s y release 27,5 s; tres finalizaciones con **5/5 monedas**, mejor tiempo 5,283 s (debug) y 5,284 s (release), pausa congelada (HUD sin cambios), caída con reaparición, botones de fin y pausa, `R`, `P`, `M`, y récord de arena centinela 777 intacto. **0 ERROR / 0 WARN**, código 0.
- **Regresión arena:** debug 40,5 s y release 39,1 s, **0 ERROR / 0 WARN**, código 0; 2D/3D, botones, pausas, oleada 2, derrota 300 con NUEVO RECORD y reintento. El script `evidencia_tranche6.py` solo cambió dos comprobaciones de versión para aceptar `Tranche (6|7|8)`; no se relajó ninguna otra aserción.
- **FPS VSync:** 2D y 3D 60,0 FPS de media en debug y release; plataformas **60,0** de media en debug (17 muestras) y release (18 muestras); pausa y fin ~60,0.
- **Tamaño release:** **196.838.264 B (187,72 MiB)** frente a 196.533.120 B (187,43 MiB) de T7 → **+305.144 B (+0,16 %)**; ZIP 45,89 MiB (48.115.971 B), +89.955 B (+0,19 %). Wasm compila/empaqueta con 0 avisos; `.wasm` 122,06 MiB y sitio 122,27 MiB (+0,17 %). No se repitió la prueba de navegador Wasm.
- **Fecha:** 29-dic-2026. Evidencia, capturas, GIF, logs, manifiestos y árbol en `evidencia/tranche8/`.
- **Estado:** aprobado por Dani; dio paso al Tranche 9.

## Tranche 9 · Plataformas 3D, cámara fija inclinada — implementado y medido (29-dic-2026; evidencia en `evidencia/tranche9/RESULTADOS.md`)
- **Juego nuevo en `src/plataformas3d.rs`** (492 líneas): nivel de una pantalla visible completa con cámara fija inclinada, 6 cajas a distintas alturas/profundidades, 5 monedas y meta visible. Se entra con `4`; `WASD`/flechas mueven en el plano XZ, `Espacio` salta y `Esc/P` pausa. Caer al foso reaparece en el inicio; el récord de mejor tiempo es propio y se guarda aparte.
- **Extracción real a módulos compartidos, sin copiar-pegar:** `mundo3d.rs` (45 líneas) reúne cámara inclinada, luces/sombras, cubo y escala usados por arena 3D y plataformas 3D; `plataformas_comun.rs` (219 líneas) reúne cuerpo AABB 3D (x, y, z), gravedad, salto, aterrizaje, monedas, meta, tiempo y formato, usado por plataformas 2D y 3D. `arena3d.rs` y `plataformas.rs` se adaptan a esos módulos sin cambiar su comportamiento. **0 líneas extraídas a `comun.rs`** (solo +2 líneas por los estados).
- **Reuso adicional:** `config.rs` añade la sección opcional `[plataformas_3d]` (+224 líneas) con `#[serde(default)]`; `hud.rs` (+79) añade estados/HUD/fin; `record.rs` (+86) separa `RecordPlataformas3d`; `audio.rs` y `arena2d.rs` **sin cambios** (los SFX de salto/moneda/meta se reutilizan tal cual). `Cargo.toml`/`Cargo.lock` intactos.
- **Pruebas:** **30/30** en verde (25 previas + 4 de física 3D + 1 de récord 3D); `fmt --check` y `clippy --all-targets` limpios. 5.433 líneas / 190.865 bytes en 13 archivos (+1.035 líneas y +35.149 bytes sobre T8).
- **E2E 3D:** debug 23,4 s y release 22,5 s, **0 ERROR / 0 WARN**, código 0; dos finalizaciones 5/5 por pasada, récord final 5.322 ms (debug) / 5.318 ms (release); pausa congelada (0,0 % en HUD), botones REANUDAR/VOLVER AL MENU, caída real con reaparición, `R`, `M` y botón VOLVER AL MENU del fin. Los récords centinela de arena (777) y plataformas 2D (4321) quedaron intactos.
- **Regresiones:** arena debug 40,3 s y release 39,1 s; plataformas 2D debug 28,1 s y release 27,5 s; **0 ERROR / 0 WARN** y código 0. Los scripts T6/T8 solo cambiaron sus comprobaciones de versión para aceptar Tranche 9; ninguna aserción funcional se relajó.
- **FPS VSync (los 4 modos):** 2D y 3D de arena ~60,0 de media; plataformas 2D ~60,0; plataformas 3D **59,9** de media en debug (13 muestras, mín. 59,6) y **60,0** en release (16 muestras, mín. 59,8); pausa y fin ~60,0. La arena 3D release principal dio 59,9 de media (13 muestras, mín. 59,1) y 60,0 en la segunda pasada. **No se optimizó nada a ciegas**: se reportan los números medidos.
- **Tamaño release:** **197.226.135 B (188,09 MiB)** frente a 196.838.264 B (187,72 MiB) de T8 → **+387.871 B (+0,20 %)**; ZIP 45,96 MiB (48.193.198 B), +77.227 B (+0,16 %). Wasm compila/empaqueta con 0 avisos; `.wasm` 122,23 MiB y sitio 122,45 MiB. No se repitió la prueba de navegador Wasm.
- **Fecha:** 29-dic-2026. Evidencia, capturas, GIF, logs, manifiestos, `arbol_src.txt` y `RESULTADOS.md` en `evidencia/tranche9/`.
- **Estado:** pendiente de visto bueno de Dani. **No se inicia el Tranche 10.**

## Riesgos a vigilar
- Tiempos de compilación de Bevy en la PC de Dani (medir en tranche 1).
- Versión de Bevy: fijar una y no actualizar a mitad de tranche.
- No meter física completa (rapier) hasta que el juego lo pida.
