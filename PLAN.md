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
- **Estado:** tranche 5 pendiente del visto bueno de Dani. Es el último tranche del plan original; no hay tranche 6 definido.

## Riesgos a vigilar
- Tiempos de compilación de Bevy en la PC de Dani (medir en tranche 1).
- Versión de Bevy: fijar una y no actualizar a mitad de tranche.
- No meter física completa (rapier) hasta que el juego lo pida.
