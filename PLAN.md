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

## Tranche 5 · 3D y empaque
- Escena 3D mínima sobre el mismo núcleo: cámara, un modelo, luz, movimiento.
- Build Windows release y prueba Wasm en navegador.
- Comparar tamaño y rendimiento contra la versión 2D.

## Riesgos a vigilar
- Tiempos de compilación de Bevy en la PC de Dani (medir en tranche 1).
- Versión de Bevy: fijar una y no actualizar a mitad de tranche.
- No meter física completa (rapier) hasta que el juego lo pida.
