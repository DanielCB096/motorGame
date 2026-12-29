# Arena Bevy — motor de videojuegos en Rust + Bevy

Motor de videojuegos en **Rust con Bevy** (2D y 3D, empezando por 2D).
Juego de prueba: **arena de disparos 2D**, **arena 3D jugable** por oleadas y **mini juegos de plataformas 2D y 3D** de un nivel, todos accesibles desde el menú. El jugador de las plataformas 3D es un caballero glTF CC0 animado desde el Tranche 10. Se trabaja por tranches jugables; cada tranche se cierra con evidencia y no se pasa al siguiente sin indicación de Dani.

Plan completo en [`PLAN.md`](PLAN.md).

> **¿Vas a continuar en otro equipo?** Sigue la guía paso a paso de [`INSTRUCCIONES.md`](INSTRUCCIONES.md): requisitos, instalación de Rust y Build Tools, clonar, `cargo run`, reproducir la evidencia, build release, Wasm y problemas comunes.

## Estado

| Tranche | Estado |
| --- | --- |
| **1 · Base** (ventana, loop, input teclado/mando, sprite que se mueve sin salir de la ventana) | **Implementado y medido** el 28-dic-2026 — evidencia en [`evidencia/tranche1/RESULTADOS.md`](evidencia/tranche1/RESULTADOS.md) |
| **2 · Núcleo 2D** (cámara cenital, arena, ECS, colisiones, vida/daño, oleadas, HUD) | **Implementado y medido** el 28-dic-2026 — evidencia en [`evidencia/tranche2/RESULTADOS.md`](evidencia/tranche2/RESULTADOS.md) |
| **3 · Juego cerrado** (menú, pausa, derrota con reinicio, audio, partículas y récord guardado) | **Implementado y medido** el 28-dic-2026 — evidencia en [`evidencia/tranche3/RESULTADOS.md`](evidencia/tranche3/RESULTADOS.md) |
| **4 · Herramientas y datos** (oleadas/enemigos desde TOML sin recompilar, sprites con nombres claros) | **Implementado y medido** el 28-dic-2026 — evidencia en [`evidencia/tranche4/RESULTADOS.md`](evidencia/tranche4/RESULTADOS.md) |
| **5 · 3D y empaque** (escena 3D mínima, release Windows, Wasm y comparación de tamaño/rendimiento) | **Implementado y medido** el 29-dic-2026 — evidencia en [`evidencia/tranche5/RESULTADOS.md`](evidencia/tranche5/RESULTADOS.md) |
| **6 · Arena 3D jugable** (oleadas, enemigos, disparo, colisiones, HUD, pausa, derrota, reintento y récord en 3D) | **Implementado y medido** el 29-dic-2026 — evidencia en [`evidencia/tranche6/RESULTADOS.md`](evidencia/tranche6/RESULTADOS.md) |
| **7 · Modularizar `main.rs`** (módulos por responsabilidad, sin cambios de comportamiento) | **Implementado y medido** el 29-dic-2026 — evidencia en [`evidencia/tranche7/RESULTADOS.md`](evidencia/tranche7/RESULTADOS.md) |
| **8 · Mini juego de plataformas** (un nivel, gravedad, salto, 5 monedas, meta, fin, pausa, récord de mejor tiempo separado) | **Implementado y medido** el 29-dic-2026 — evidencia en [`evidencia/tranche8/RESULTADOS.md`](evidencia/tranche8/RESULTADOS.md) |
| **9 · Plataformas 3D** (mismo nivel en 3D, cámara fija inclinada, luces/sombras, física compartida, récord propio y tecla 4) | **Implementado y medido** el 29-dic-2026 — evidencia en [`evidencia/tranche9/RESULTADOS.md`](evidencia/tranche9/RESULTADOS.md). Aprobado; dio paso al Tranche 10 |
| **10 · Jugador glTF CC0** (Knight animado en plataformas 3D, `Idle`/`Running_A`/`Jump_Idle`, carga perezosa e interruptor para volver al cubo) | **Implementado y medido** el 29-dic-2026 — evidencia en [`evidencia/tranche10/RESULTADOS.md`](evidencia/tranche10/RESULTADOS.md). Pendiente de visto bueno de Dani |

## Versiones fijadas

- **Rust:** 1.101.0 (`stable-x86_64-pc-windows-msvc` en la PC de Dani, instalado con rustup). Para el build release y Wasm de las evidencias de los tranches 5, 6, 7, 8, 9 y 10 se usó `stable-x86_64-pc-windows-gnu` en el PC de evidencia; el código es el mismo.
- **Bevy:** 0.20.1 (última estable al 28-dic-2026, publicada el 28-oct-2026; MSRV 1.97.1). Se dejan las **features por defecto** (`2d`, `3d`, `ui`, `audio`) para no reconfigurar el motor a mitad de camino; incluye `bevy_gilrs` para mando y render 3D. No actualizar de versión hasta terminar un tranche.
- **Compilador MSVC:** Visual Studio Build Tools 2026 (MSVC 14.51) + Windows SDK 10.0.26100.0.
- **Dependencias directas:** en el tranche 4 se añadieron `serde = "1.0"` (con `derive`) y `toml = "1.2"` a `Cargo.toml`. Las versiones resueltas (`serde 1.0.230`, `toml 1.2.3+spec-1.1.0`) ya estaban en `Cargo.lock`; **no se añadió ningún crate nuevo** (las mismas 576 crates de registro + el paquete raíz). **Los tranches 5, 6, 7, 8, 9 y 10 no modificaron `Cargo.toml` ni `Cargo.lock`.**
- **Herramientas de Wasm:** target de Rust `wasm32-unknown-unknown` y CLI `wasm-bindgen` **0.2.131**, la misma versión que `Cargo.lock`. No son dependencias del juego ni se guardan en el repositorio.
- Las evidencias de los tranches 2–10 se generaron en otro PC Windows (Ryzen 7 5700X + RTX 4060) sin el workload C++ de Visual Studio, con el objetivo `x86_64-pc-windows-gnu` de Rust 1.101.0. El proyecto sigue siendo el mismo y en la PC de Dani se compila con MSVC como siempre. Detalles en [`evidencia/tranche10/RESULTADOS.md`](evidencia/tranche10/RESULTADOS.md) y en los informes anteriores.

## Continuar en otro equipo (Windows)

1. **Instalar Rust** con rustup:
   ```powershell
   # Opción A: winget
   winget install Rustlang.Rustup
   # Opción B: instalador oficial
   # descargar https://win.rustup.rs/x86_64 y ejecutar:
   #   rustup-init.exe -y --default-toolchain stable-x86_64-pc-windows-msvc --profile default
   rustc --version   # debe ser >= 1.97.1 (probado con 1.101.0)
   cargo --version
   ```
2. **Visual Studio Build Tools** con la carga «Desktop development with C++» (MSVC + Windows SDK). Comprobar que existe `link.exe` en `...\BuildTools\VC\Tools\MSVC\<versión>\bin\Hostx64\x64\`.
3. **Clonar y ejecutar:**
   ```powershell
   git clone https://github.com/DanielCB096/motorGame.git
   cd motorGame
   cargo run
   ```
   La primera vez descarga los crates (~80 s) y compila Bevy en frío: **10 min 35 s** medidos en la PC de Dani (i5-13420H, 8 GB RAM, 12 hilos). Después, un cambio en `src/main.rs` tardó **2 min 15 s** en la PC de Dani (casi todo es el enlazado de MSVC del binario debug de 169 MB). En el PC de evidencia (Ryzen 7 5700X, Rust GNU) el release de Windows tardó **5 min 56 s** en frío y **16,7 s** incremental; Wasm **4 min 41 s** en frío y **9,4 s** incremental; debug incremental **13,8 s** (T5/T6). En el Tranche 7 fueron debug **14,1 s**, release **15,3 s** y Wasm **8,9 s**; en el Tranche 8, debug **19,6 s** tras los cambios, release **18,2 s** y Wasm **9,4 s**; en el Tranche 9, debug **13,8 s**, release **16,9 s** y Wasm **10,5 s**; en el Tranche 10, debug **15,9 s**, release **20,1 s** y Wasm **12,3 s** incrementales. Ver [`evidencia/tranche10/RESULTADOS.md`](evidencia/tranche10/RESULTADOS.md).
   - **Resolución de assets:** el juego busca `assets/` en este orden: `BEVY_ASSET_ROOT`, `CARGO_MANIFEST_DIR/assets`, `assets/` junto al `.exe` y `assets/` del proyecto fijado al compilar (fallback de desarrollo). `cargo run` define `CARGO_MANIFEST_DIR`. Para el paquete release, deja la carpeta `assets/` **junto al `.exe`**; no hace falta ninguna variable de entorno.
   - Tiempos de los tranches 2–4 en el PC de evidencia (GNU): ver [`tranche2/RESULTADOS.md`](evidencia/tranche2/RESULTADOS.md), [`tranche3/RESULTADOS.md`](evidencia/tranche3/RESULTADOS.md) y [`tranche4/RESULTADOS.md`](evidencia/tranche4/RESULTADOS.md). No son comparables 1:1 con los de MSVC de la PC de Dani.

## Configuración y assets (tranche 4, vigente en los tranches 5 a 10)

**`assets/datos/partidas.toml`** contiene la configuración de las partidas 2D y 3D. Se lee **al arrancar**; para aplicar cambios basta editar el TOML y volver a lanzar el juego, **sin recompilar**. En Wasm no se lee este archivo: se usan los valores por defecto embebidos (idénticos al TOML por defecto).

- `[jugador]`: `vida`, `velocidad`, `radio`, `intervalo_disparo`, `velocidad_proyectil`, `distancia_boca`, `enfriamiento_golpe`.
- `[proyectil]`: `radio`.
- `[enemigos]`: `radio`, `dano`, `puntos_por_baja`, `bonus_por_oleada`, `max_activos`, `intervalo_aparicion`, `pausa_entre_oleadas`, `variacion_velocidad`, `particulas_por_baja`, `duracion_particula`.
- `[oleadas]`: `enemigos = [...]` y `velocidad = [...]`, una entrada por oleada (por defecto 7: 20, 35, 50, 65, 80, 95, 110 enemigos y 80, 86, 92, 98, 104, 110, 116 px/s). Más allá de la lista se extrapola con la diferencia entre las dos últimas entradas.
- `[sprites]`: rutas relativas a `assets/` para `jugador`, `enemigo`, `proyectil` y `particula`. En 3D los sprites siguen usándose para el HUD/2D; la arena 3D usa primitivas con materiales propios.
- `[plataformas]` (opcional, T8): `gravedad`, `velocidad`, `velocidad_salto`, `ancho_jugador`, `alto_jugador`, `ancho_nivel`, `alto_nivel`, `suelo`, `bloques = [...]`, `monedas = [...]`, `meta` e `inicio`. Los rectángulos usan `{ x, y, ancho, alto }` y los puntos `{ x, y }`. Si un TOML antiguo no trae la sección se usan los valores por defecto; los TOML de T4/T6 siguen siendo válidos. Por defecto: 6 bloques, 5 monedas, 1 meta y coordenadas centradas en 1280×720.
- `[plataformas_3d]` (opcional, T9–T10): los mismos parámetros de juego para el nivel 3D, con `fondo_jugador`, `fondo_nivel`, `alto_nivel` y cajas `{ x, y, z, ancho, alto, fondo }`; monedas, meta e inicio llevan `z`. En T10 se añade `usar_modelo_gltf = true` (default `true`) para elegir entre el caballero glTF y el cubo primitivo. `#[serde(default)]` mantiene válidos los TOML anteriores. El nivel 3D usa 6 cajas, 5 monedas y meta visible; la cámara fija inclinada de `mundo3d.rs` encuadra todo el nivel.
- **Modelo del jugador (T10):** `assets/modelos/knight.glb` es el Knight de **KayKit Character Pack: Adventurers 1.0** (autor Kay Lousberg; **CC0 1.0**, sin atribución obligatoria). Se descargó del repositorio oficial en el commit `672074b73ba276876a19e8816ecdc5241817ab47`; el GLB pesa 3,49 MiB, lleva la textura PNG embebida y trae 76 animaciones. La procedencia, el hash y la declaración de licencia están en [`assets/modelos/LICENCIA.md`](assets/modelos/LICENCIA.md). Se carga **solo al entrar por primera vez en plataformas 3D**; arena y plataformas 2D no lo tocan. Con `usar_modelo_gltf = false` se reconstruye el cubo cian con visor del T9.

Detalles importantes:

- `version = 1` es obligatoria. Un TOML que no se puede leer, con sintaxis/campos incorrectos o con valores fuera de rango hace que el juego use los **valores por defecto** (idénticos al TOML que se entrega), muestre el motivo en el menú y registre un `WARN`; nunca se queda colgado ni aplica medias configuraciones.
- La variable `ARENA_BEVY_CONFIG_FILE` permite lanzar con otro TOML de prueba sin tocar el principal. `BEVY_ASSET_ROOT`, `CARGO_MANIFEST_DIR` y la carpeta junto al `.exe` determinan dónde se buscan `assets/` y la configuración.
- **Sprites:** `assets/sprites/jugador.png` (64×64), `enemigo.png` (28×28, dron rombo rojo con núcleo dorado), `proyectil.png` (8×20, láser cian) y `particula.png` (6×6, chispa naranja). `tools/generar_sprites.py` los regenera con Pillow a partir de código y de la nave original embebida; no hay imágenes de terceros. El antiguo `assets/sprite.png` se retiró del árbol actual (sigue en los commits históricos).
- Las hitboxes son circulares y se configuran aparte con los campos `radio`; en 3D se proyectan sobre el plano XZ con escala 30 px = 1 unidad. Si cambias un sprite por otro de mayor tamaño, ajusta el radio correspondiente.
- `python tools/generar_audio.py` regenera la música y los SFX OGG (requiere `ffmpeg` con libvorbis); `--solo-plataformas` genera solo `salto.ogg`, `moneda.ogg` y `meta.ogg`.

## Controles y reglas

**Menú**: `Enter` o `Espacio` (o clic en **JUGAR**; mando: `A`/Sur o `Start`) empiezan una partida 2D. El botón **ARENA 3D** o la tecla `3` (también `3` del teclado numérico) entran a la arena 3D. La tecla `P` entra a plataformas 2D y la tecla `4` a plataformas 3D. El menú muestra el récord actual de arena, los controles y, si hiciera falta, un aviso naranja de configuración/récord.

**Partida 2D**
- **Mover:** `W A S D` o flechas; stick izquierdo o cruceta del mando.
- **Apuntar con ratón:** la nave mira al cursor; mantener el **clic izquierdo** dispara hacia el cursor.
- **Disparo asistido:** mantener **Espacio** apunta y dispara automáticamente al enemigo más cercano. En mando: **Sur** o **gatillo derecho (RT)**; el **stick derecho** apunta y dispara en esa dirección.
- **Pausa:** `Esc` o `P` (mando: `Start`). Se congela la partida y aparecen **REANUDAR** y **VOLVER AL MENU** (también `M` para volver al menú). La música sigue sonando en pausa.
- **Derrota:** al llegar la vida a 0 aparece **DERROTA** con oleada, puntos y récord, y **NUEVO RÉCORD** si se superó. Se reintenta con `R` o `Enter` (**REINTENTAR**; mando: `A`/Sur o `Start`) o se vuelve al menú.
- **Partículas:** cada enemigo derrotado suelta las configuradas en `[enemigos]` (`particulas_por_baja`, por defecto 7), en abanico, frenando y desvaneciéndose durante `duracion_particula` (0,5 s por defecto).
- **Oleadas y puntaje:** los definen `[oleadas]` y `[enemigos]`; por defecto la oleada 1 tiene 20 enemigos y la 7 tiene 110, con 10 puntos por baja y bonus de 50 × oleada. Tope por defecto: 240 enemigos activos.

**Arena 3D**
- **Mover la nave:** `W A S D` o flechas; stick izquierdo o cruceta. La cámara es cenital inclinada y fija; la nave avanza en el plano XZ, gira hacia la dirección de avance y respeta los límites visibles de la arena.
- **Apuntar y disparar:** ratón (clic izquierdo) o stick derecho; **Espacio**, **Sur** o **RT** usan apuntado asistido al enemigo más cercano. La cadencia, velocidad, daño, vidas, puntos y oleadas salen del mismo TOML que el 2D.
- **Pausa:** `Esc` o `P` (mando: `Start`); se congelan nave, enemigos, proyectiles y oleadas. En pausa, `M` o **VOLVER AL MENU** salen. **REANUDAR** o `P`/`Esc` continúan.
- **Derrota:** al llegar la vida a 0 aparece **DERROTA** (título de ventana `DERROTA 3D`) con puntos y récord; `R`/`Enter` o **REINTENTAR** reinician la arena 3D en la oleada 1; **VOLVER AL MENU** sale.
- **Oleadas y récord:** las mismas listas del TOML; la arena 3D y la 2D comparten el récord máximo. Las bajas y los bonus de oleada se registran en el mismo `Record`.

**Plataformas (T8)**
- **Acceso:** tecla `P` en el menú (no se añadió un tercer botón para no mover el layout ni romper la E2E de arena).
- **Mover y saltar:** `A/D` o flechas para izquierda/derecha; `Espacio`, `W` o flecha arriba para saltar. Hay gravedad, salto y aterrizaje sobre suelo o bloques (los bloques son plataformas de un solo sentido: se atraviesan desde abajo).
- **Nivel:** suelo con un foso a la izquierda, 6 bloques, 5 monedas doradas y una meta visible (poste y bandera verde). Caer fuera del nivel **reaparece en el inicio** sin perder vidas ni reiniciar el tiempo. La meta se puede alcanzar con o sin todas las monedas.
- **Pausa:** `Esc` o `P`; aparecen **REANUDAR** y **VOLVER AL MENU**, y `M` vuelve al menú desde la pausa. En pausa se congelan tiempo, jugador y monedas.
- **Fin:** al tocar la meta aparece **NIVEL COMPLETADO** con tiempo, monedas (`5/5` como máximo) y mejor marca. `R` o `Enter` (o **REINTENTAR**) juegan otra vez; **VOLVER AL MENU** sale. El récord de plataformas es el **menor tiempo** y es independiente del récord de puntos de la arena.

**Plataformas 3D (T9–T10)**
- **Acceso:** tecla `4` en el menú (sin botón nuevo; el layout del menú no cambia).
- **Mover y saltar:** `WASD` o flechas mueven en el plano XZ; `Espacio` salta (en 3D no se usa `W`/arriba para saltar porque mueven hacia delante). La cámara es la misma fija e inclinada de la arena 3D y el nivel entra completo en pantalla.
- **Nivel:** suelo con foso a la izquierda, 6 plataformas-caja a distintas alturas y profundidades, 5 monedas y meta visible. Caer al foso reaparece en el inicio. La física, las monedas y la meta comparten con el nivel 2D el módulo `plataformas_comun.rs`; las luces, sombras y el cubo salen de `mundo3d.rs`, compartido con la arena 3D.
- **Jugador (T10):** caballero glTF CC0 con textura embebida y animaciones `Idle` (quieto), `Running_A` (en movimiento) y `Jump_Idle` (en el aire), con transiciones de 120 ms. Un pivote visual gira hacia la dirección de avance; la caja de colisión, el salto, las monedas y la meta son los mismos. Las animaciones se pausan con el juego y el modelo se carga solo al entrar por primera vez en el nivel. Con `usar_modelo_gltf = false` vuelve el cubo/visor primitivo.
- **Pausa y fin:** `Esc`/`P` pausa (con **REANUDAR** y **VOLVER AL MENU**, y `M` para volver al menú); al tocar la meta aparece **NIVEL COMPLETADO** con tiempo, monedas y mejor marca. `R`/`Enter` o **REINTENTAR** repiten; **VOLVER AL MENU** sale. El récord 3D es independiente del de arena y del de plataformas 2D.

**Récords (escritorio):** el de arena es un JSON versionado en `%LOCALAPPDATA%\ArenaBevy\record.json` (o `APPDATA` / `arena_bevy_record.json`), con escritura atómica, `.bak` y carga defensiva; `ARENA_BEVY_RECORD_FILE` permite redirigirlo. Los de plataformas son el mejor tiempo en milisegundos: `record_plataformas.json` (variable `ARENA_BEVY_RECORD_PLATAFORMAS_FILE`) y `record_plataformas_3d.json` (variable `ARENA_BEVY_RECORD_PLATAFORMAS_3D_FILE`). Son tres archivos separados. **En Wasm no se lee ni se guarda: se muestra 0.**

## Arena 3D, release, Wasm y modelo del jugador (tranches 5, 6, 8, 9 y 10)

- **Arena 3D jugable:** `Escena3d` y `Derrota3d` en la máquina de estados; nave de 7 primitivas, enemigos (cubos rojos girados 45°), proyectiles esféricos, partículas, suelo, borde visible, cuatro balizas, luz direccional con sombras, luz puntual azul y luz ambiental. Reutiliza `SaludJugador`, `Puntaje`, `Oleada`, `Aparicion`, `CadenciaDisparo`, `Record`, `Pausa` y los helpers de colisión de segmento/círculo del 2D. **Bugfix T5:** el disparo 2D ahora filtra la cámara 2D (`With<Camara2dJuego>`) para que `Single` no se omita con dos cámaras; verificado con 120 puntos y 14 partículas en 2D.
- **Release Windows:**
  ```powershell
  cargo build --release
  python tools/empaquetar_windows.py
  # resultado: dist\arena-bevy-windows\arena-bevy.exe + assets + LEEME.txt + SHA256SUMS.txt
  #            y dist\arena-bevy-windows.zip
  ```
  El ejecutable release T10 pesa **188,40 MiB (197.550.499 B)** y el ZIP **47,12 MiB (49.410.953 B)** (T9: 188,09 / 45,96 MiB; T8: 187,72 / 45,89 MiB; T7: 187,43 / 45,80 MiB; T6: 187,35 / 45,78 MiB; baseline T4 solo 2D: 186,80 MiB). El ZIP incorpora el modelo CC0 (3,49 MiB) y su licencia; el `.exe` crece 0,31 MiB (+0,16 %). El paquete se probó sin `CARGO_MANIFEST_DIR` y sin `BEVY_ASSET_ROOT`, solo con su carpeta `assets/`. `dist/` está ignorado por Git.
- **Wasm:**
  ```powershell
  rustup target add wasm32-unknown-unknown
  # CLI wasm-bindgen de la misma versión que Cargo.lock (0.2.131)
  cargo build --release --target wasm32-unknown-unknown
  python tools/empaquetar_wasm.py
  python -m http.server 8000 --directory dist/arena-bevy-wasm
  # abrir http://localhost:8000/ en Chrome/Edge
  ```
  `tools/empaquetar_wasm.py` ejecuta `wasm-bindgen --target web --out-name arena_bevy` y copia `wasm/index.html` y los assets, incluidos `assets/modelos/knight.glb` y su licencia. **Hay que servir por HTTP(S)**, no abrir `index.html` con `file://`. Limitaciones: usa la configuración por defecto embebida, no lee el TOML, los récords quedan en 0 y no se persisten, el audio necesita un gesto del usuario. El sitio T10 pesa **126,16 MiB** (`.wasm` de 122,45 MiB; +3,71 MiB por el modelo y su copia); compila y empaqueta con 0 avisos, pero en T10 tampoco se repitió la prueba de navegador (la última es la de T6 en Chrome headless con WebGL2 por SwiftShader, software; esos FPS 4–6 no representan a una GPU real).

## Estructura

```
motorGame/
├── Cargo.toml / Cargo.lock   # bevy = "0.20.1"; serde y toml directos desde T4; sin cambios en T5/T6/T7/T8/T9/T10
├── assets/
│   ├── datos/partidas.toml    # configuración 2D/3D y niveles de plataformas ([plataformas] y [plataformas_3d])
│   ├── modelos/               # knight.glb (Knight CC0, textura embebida) y LICENCIA.md con procedencia
│   ├── sprites/               # jugador.png, enemigo.png, proyectil.png, particula.png
│   └── audio/                 # musica.ogg, disparo.ogg, impacto.ogg, salto.ogg, moneda.ogg, meta.ogg
├── src/                      # T10: 5.765 líneas en 14 archivos; main.rs = 209 líneas
│   ├── main.rs       # módulos, recursos, plugins, estados y registro de sistemas
│   ├── inicio.rs     # arranque: estado inicial, cámara/fondo, UI/audio/sprites y limpieza
│   ├── config.rs     # TOML ([plataformas] y [plataformas_3d], toggle usar_modelo_gltf), validación y defaults + 7 pruebas
│   ├── comun.rs      # estados, componentes/recursos compartidos, geometría y cámaras + 1 prueba
│   ├── mundo3d.rs    # cámara fija inclinada, luces/sombras y cubo 3D compartidos con la arena 3D
│   ├── plataformas_comun.rs # cuerpo AABB 3D, gravedad, salto, aterrizaje, monedas, meta y tiempo (2D/3D)
│   ├── plataformas.rs # nivel de plataformas 2D sobre la lógica compartida + 7 pruebas
│   ├── plataformas3d.rs # nivel 3D, cajas, monedas, meta, fin y récord propio; pivote visual y orientación + 4 pruebas
│   ├── modelo_jugador.rs # T10: carga perezosa del glTF, AnimationGraph, Idle/Running_A/Jump_Idle, pausa y test del asset
│   ├── arena2d.rs    # jugador, enemigos, disparo, oleadas, colisiones y partículas 2D + 2 pruebas
│   ├── arena3d.rs    # escena/arena 3D y combate; usa mundo3d.rs + 2 pruebas
│   ├── hud.rs        # HUD, menú, pausa, derrota, fin de plataformas, botones, entrada global y FPS
│   ├── audio.rs      # música/SFX, volúmenes y RecursosAudio + 1 prueba
│   └── record.rs     # récord de arena y récords separados de mejor tiempo 2D/3D + 6 pruebas
├── wasm/
│   └── index.html    # plantilla de la página que carga wasm-bindgen
├── tools/
│   ├── generar_sprites.py       # regenera los PNG de assets/sprites
│   ├── generar_audio.py         # síntesis + ffmpeg de los OGG
│   ├── empaquetar_windows.py    # exe release + assets -> dist/arena-bevy-windows(.zip)
│   ├── empaquetar_wasm.py       # wasm-bindgen + plantilla + assets -> dist/arena-bevy-wasm/
│   ├── evidencia_tranche1.py    # histórica (commit 8c93745)
│   ├── evidencia_tranche2.py    # histórica (commit 95a923a) y utilidades Win32 reutilizables
│   ├── evidencia_tranche3.py    # histórica (commit 6d44412)
│   ├── evidencia_tranche4.py    # histórica (commit ee5ea80)
│   ├── evidencia_tranche5.py    # histórica (commit 5b61626): demo 3D, release y Wasm
│   ├── evidencia_tranche6.py    # E2E de regresión (T6–T10): 2D + arena 3D, botones, derrota y reintento
│   ├── evidencia_tranche8.py    # E2E de regresión de plataformas 2D con recorrido adaptativo y pausa/récords
│   ├── evidencia_tranche9.py    # E2E de plataformas 3D (T9; en T10 se usa con config_primitiva.toml)
│   ├── evidencia_tranche10.py   # E2E actual del jugador glTF (modelo, animaciones, pausa, caída y récord)
│   └── evidencia_wasm.py        # prueba Chrome/Edge headless del sitio Wasm (T6/T7; no repetida en T8/T9/T10)
├── evidencia/
│   ├── tranche1/ … tranche4/    # RESULTADOS.md, capturas, GIFs, logs y JSON por tranche
│   ├── tranche5/                # RESULTADOS.md histórico: escena 3D mínima, release y Wasm
│   ├── tranche6/                # RESULTADOS.md histórico: arena 3D jugable (commit daa614a)
│   ├── tranche7/                # RESULTADOS.md histórico: modularización, E2E, logs, release/ y árbol
│   ├── tranche8/                # RESULTADOS.md histórico: plataformas 2D, capturas, GIF, logs y manifiestos
│   ├── tranche9/                # RESULTADOS.md histórico: plataformas 3D, release/, regresiones 2D/arena/, capturas, GIF y logs
│   └── tranche10/               # RESULTADOS.md actual: jugador glTF, release/, config_primitiva, regresiones, capturas, GIF y manifiestos
├── dist/                        # GENERADO y no versionado: arena-bevy-windows/, ZIP y arena-bevy-wasm/
├── PLAN.md
├── README.md
└── INSTRUCCIONES.md
```

## Evidencia del tranche 10 (resumen)

Todo en [`evidencia/tranche10/RESULTADOS.md`](evidencia/tranche10/RESULTADOS.md):

- **Jugador glTF CC0:** `assets/modelos/knight.glb` (Knight de KayKit Character Pack: Adventurers 1.0, CC0 1.0, commit `672074b7`; 3.659.532 B + `LICENCIA.md` de 2.004 B, total 3,49 MiB). GLB autocontenido con textura PNG embebida y **76 animaciones**; el README del pack dice 75, pero el archivo real contiene 76.
- **Integración visual, no de física:** `src/modelo_jugador.rs` (258 líneas) carga el glTF de forma **perezosa** al entrar por primera vez en `Plataformas3d`, construye el `AnimationGraph` y conecta `Idle`, `Running_A` y `Jump_Idle` con transiciones de 120 ms. `plataformas3d.rs` usa un pivote visual separado de la caja AABB; `orientar_jugador_plataformas3d` gira solo el pivote. `plataformas_comun.rs` y la física no cambian.
- **Interruptor:** `plataformas_3d.usar_modelo_gltf` (default `true`, `#[serde(default)]`). Con `false` vuelven el cubo y el visor del T9; la E2E debug/release con `config_primitiva.toml` pasa completa.
- **Reuso honesto:** `modelo_jugador.rs` nuevo; `plataformas3d.rs` +46 líneas; `config.rs` +6; `main.rs` +22; `hud.rs`, `inicio.rs` y `wasm/index.html` solo cambian el rótulo de versión. `arena2d.rs`, `arena3d.rs`, `audio.rs`, `comun.rs`, `mundo3d.rs`, `plataformas.rs`, `plataformas_comun.rs` y `record.rs` sin cambios. `Cargo.toml`/`Cargo.lock` intactos.
- **31/31 pruebas** en verde (30 previas + 1 del GLB: cabecera, animaciones, licencia y < 5 MiB); `fmt --check` y `clippy --all-targets` limpios. Total 5.765 líneas / 202.803 bytes en 14 archivos (+332 / +11.938 sobre T9).
- **E2E del modelo:** debug 25,7 s y release 24,3 s, **0 ERROR / 0 WARN**, código 0; dos finalizaciones 5/5, récord 5.491 ms (debug) / 5.320 ms (release); pausa congelada, botones, caída real, `R`, `M`; centinelas de arena (777) y 2D (4321) intactos. Logs confirman `76` animaciones y el modelo listo. Capturas `01`–`10` y GIF de 14 fotogramas.
- **Primitiva (toggle apagado):** debug 23,6 s y release 22,4 s, **0 ERROR / 0 WARN**, dos finalizaciones 5/5 por pasada; récord 5.321 / 5.334 ms. Confirma que el interruptor reconstruye el cubo sin romper el modo.
- **Regresiones:** arena debug 40,2 s / release 39,8 s; plataformas 2D debug 28,3 s / release 27,7 s; **0 ERROR / 0 WARN** y código 0. Los scripts T6/T8 solo ampliaron la versión aceptada; `evidencia_tranche9.py` admite `Tranche (9|10)` y un TOML inyectado para la prueba de la primitiva.
- **FPS VSync:** plataformas 3D con modelo **60,0 de media** en debug (15 muestras, mín. 59,4) y release (15, mín. 59,9), frente a la referencia T9 de 59,9 / 60,0; la primitiva dio 59,9 / 60,0. Arena 3D release: pasada principal 60,0 (mín. 59,8) y segunda 59,6 (mín. 56,9); se reporta la variación. No se optimizó a ciegas.
- **Tamaño release:** **197.550.499 B (188,40 MiB)**, +324.364 B (+0,16 %) sobre T9; ZIP **49.410.953 B (47,12 MiB)**, +1.217.755 B (+2,53 %) por el modelo CC0. Wasm compilado/empaquetado con 0 avisos: `.wasm` 122,45 MiB y sitio 126,16 MiB; **no se probó en navegador** en T10.
- Capturas, GIF (`plataformas3d.gif`), logs, `arbol_src.txt`, `animaciones_glb.txt`, manifiestos y checksums en [`evidencia/tranche10/`](evidencia/tranche10/). Límites: solo Knight, solo 3 animaciones conectadas (las de daño/muerte no), la E2E usa la capa roja solo para la espera inicial, y el test del GLB es estructural (la carga real la prueba la E2E).

## Evidencia del tranche 9 (histórica)

Todo en [`evidencia/tranche9/RESULTADOS.md`](evidencia/tranche9/RESULTADOS.md):

- **Plataformas 3D jugables de principio a fin:** `src/plataformas3d.rs` (492 líneas) con cámara fija inclinada, luces/sombras, 6 plataformas-caja, 5 monedas, meta visible y jugador 3D (cubo + visor). `WASD`/flechas mueven en XZ, `Espacio` salta; se entra con `4`. Caer al foso reaparece en el inicio; la meta muestra **NIVEL COMPLETADO** con tiempo, monedas y mejor marca, con récord propio.
- **Extracción a compartido (no copiar-pegar):** `mundo3d.rs` (45 líneas) reúne cámara, luces/sombras, cubo y escala para arena 3D y plataformas 3D; `plataformas_comun.rs` (219 líneas) reúne física AABB (x, y, z), gravedad, salto, aterrizaje, monedas, meta, tiempo y formato para plataformas 2D y 3D. `arena3d.rs` pasa a 724 líneas (-23) y `plataformas.rs` a 408 (-119). **0 líneas a `comun.rs`** (solo +2 por los estados); `audio.rs` y `arena2d.rs` sin cambios.
- **Reuso y cambios mínimos:** `config.rs` +224 (sección opcional `[plataformas_3d]`), `hud.rs` +79 (estados/HUD/fin), `record.rs` +86 (`RecordPlataformas3d` en archivo propio), `main.rs` +27, `inicio.rs` +3. `Cargo.toml`/`Cargo.lock` intactos.
- **30/30 pruebas** en verde (25 previas + 4 de física 3D + 1 de récord 3D); `fmt --check` y `clippy --all-targets` limpios. Total 5.433 líneas / 190.865 bytes en 13 archivos (+1.035 / +35.149 sobre T8).
- **E2E 3D:** debug 23,4 s y release 22,5 s, **0 ERROR / 0 WARN**, código 0; dos finalizaciones 5/5 por pasada, récord final 5.322 ms (debug) / 5.318 ms (release); pausa congelada, botones de pausa, caída real con reaparición, `R`, `M` y botón VOLVER AL MENU del fin. Centinelas de arena (777) y plataformas 2D (4321) intactos.
- **Regresiones:** arena debug 40,3 s y release 39,1 s; plataformas 2D debug 28,1 s y release 27,5 s; 0 ERROR/0 WARN y código 0. Los scripts T6/T8 solo adaptaron la comprobación de versión del menú a Tranche 9.
- **FPS VSync:** arena 2D/3D ~60,0 de media; plataformas 2D ~60,0; plataformas 3D **59,9** de media en debug (13 muestras, mín. 59,6) y **60,0** en release (16 muestras, mín. 59,8); pausa/fin ~60,0. La arena 3D release principal dio 59,9 de media (mín. 59,1) y 60,0 en la segunda pasada. No se optimizó nada a ciegas; se reportan los números.
- **Tamaño release:** **197.226.135 B (188,09 MiB)**, **+387.871 B (+0,20 %)** sobre T8; ZIP 45,96 MiB. Wasm compila/empaqueta con 0 avisos; `.wasm` 122,23 MiB y sitio 122,45 MiB. No se repitió la prueba de navegador Wasm.
- Capturas, GIF (`plataformas3d.gif`), logs, `arbol_src.txt`, manifiestos y checksums en [`evidencia/tranche9/`](evidencia/tranche9/).

## Evidencia del tranche 8 (histórica)

Todo en [`evidencia/tranche8/RESULTADOS.md`](evidencia/tranche8/RESULTADOS.md):

- **Mini juego jugable de principio a fin:** `src/plataformas.rs` (527 líneas, física AABB propia) añade suelo, 6 bloques, 5 monedas, meta visible, gravedad/salto/aterrizaje, caída con reaparición y pantalla de fin con tiempo, monedas y mejor marca. Se entra con `P`; **no se añadió tercer botón** al menú para preservar su layout y la E2E de arena.
- **Reuso honesto:** `config.rs` (+178 líneas, sección opcional `[plataformas]` compatible con TOML antiguos), `hud.rs` (+174), `audio.rs` (+41, tres SFX nuevos), `record.rs` (+88, `RecordPlataformas` en archivo y variable de entorno propios) y `comun.rs` (+3, solo dos variantes de estado). **`arena2d.rs` y `arena3d.rs` sin cambios y 0 líneas extraídas a `comun.rs`.** `Cargo.toml`/`Cargo.lock` intactos.
- **25/25 pruebas** en verde (17 previas + 7 de plataformas + 1 de su récord); `fmt --check` y `clippy --all-targets` limpios. Total 4.398 líneas / 155.716 bytes en 10 archivos (T7: 3.355 / 119.137).
- **E2E plataformas:** debug 28,3 s y release 27,5 s; tres finalizaciones por recorrido, **5/5 monedas** en todas, mejor tiempo 5,283 s (debug) / 5,284 s (release), pausa congelada (HUD sin cambios), caída con reaparición, botones de pausa y fin, `P`/`M`/`R`, y **récord de arena centinela 777 intacto**. **0 ERROR / 0 WARN**, código 0.
- **Regresión arena:** debug 40,5 s y release 39,1 s; 2D/3D, pausa, botones, oleada 2, derrota 300 con NUEVO RECORD y reintento; **0 ERROR / 0 WARN**, código 0, ~60 FPS de media. El script T6 solo cambió dos comprobaciones de versión a `Tranche (6|7|8)`.
- **FPS VSync:** 2D y 3D **60,0** de media en debug y release; plataformas **60,0** (17/18 muestras); pausa y fin ~60,0.
- **Tamaño release:** **196.838.264 B (187,72 MiB)**, **+305.144 B (+0,16 %)** sobre T7; ZIP 48.115.971 B (45,89 MiB). Wasm 122,06 MiB / sitio 122,27 MiB, compilado y empaquetado con 0 avisos; no se repitió la prueba de navegador. Wasm no persiste récords y usa la config por defecto embebida.
- Capturas, GIF, logs, `arbol_src.txt`, manifiestos y checksums en [`evidencia/tranche8/`](evidencia/tranche8/).

## Evidencia del tranche 7 (histórica)

Todo en [`evidencia/tranche7/RESULTADOS.md`](evidencia/tranche7/RESULTADOS.md):

- **Refactor sin cambios de comportamiento:** `src/main.rs` pasó de **3.172 líneas / 116.495 bytes** a **136 líneas / 4.585 bytes**. Quedó repartido en 9 archivos (`main`, `inicio`, `config`, `comun`, `arena2d`, `arena3d`, `hud`, `audio`, `record`), con **3.355 líneas** totales; el mayor es `arena3d.rs` con 747 líneas. `inicio.rs` es el único módulo añadido a la propuesta (arranque, limpieza y `plugin_assets`).
- **17/17 pruebas** en verde, repartidas junto a su código (config 7, record 4, arena2d 2, arena3d 2, audio 1, comun 1); `cargo fmt --check` y `cargo clippy --all-targets` limpios. `Cargo.toml`/`Cargo.lock` sin cambios.
- **Regresión E2E:** se reutilizó `tools/evidencia_tranche6.py` sin modificar, con salida a `evidencia/tranche7/`. Debug 40,6 s y release empaquetado sin `CARGO_MANIFEST_DIR` 39,3 s: **0 ERROR/0 WARN**, código 0, mismas oleadas, pausa, derrota, NUEVO RÉCORD y reintento.
- **FPS con VSync:** 2D **60,0** de media (5 muestras; mín. 59,9) y 3D **59,9** (13 muestras; mín. 58,7) en debug y release, igual que la referencia T6.
- **Tamaño release:** **187,43 MiB** (196.533.120 B) frente a 187,35 MiB / 196.454.543 B del T6 → **+78.577 B (+0,04 %)**; ZIP 45,80 MiB (48.026.016 B). No se tocó el perfil de release; el ligero crecimiento es de metadatos/inlining al repartir módulos. Wasm compila y se empaqueta con 0 avisos (sin repetir la prueba de navegador en T7).
- Capturas/GIF de la E2E, logs, `arbol_src.txt` y manifiestos en [`evidencia/tranche7/`](evidencia/tranche7/).

## Evidencia del tranche 6 (histórica)

Evidencia histórica en [`evidencia/tranche6/RESULTADOS.md`](evidencia/tranche6/RESULTADOS.md) (commit `daa614a`):

- **E2E debug** (40,4 s, 0 `ERROR`/0 `WARN`, salida 0): 2D con **120 puntos y 14 partículas**; pausa 2D congelada; arena 3D con 20 enemigos, apuntado con ratón y clic izquierdo, combate con Espacio+D, **180 puntos y 21 partículas**; pausa 3D congelada, reanudar con `P`, botón **VOLVER AL MENU**, botón **ARENA 3D**, registro de 180. Capturas [`01_menu_tranche6.png`](evidencia/tranche6/01_menu_tranche6.png) … [`14_3d_reintento.png`](evidencia/tranche6/14_3d_reintento.png) y GIF [`arena3d.gif`](evidencia/tranche6/arena3d.gif) (8 fotogramas).
- **Config de prueba** [`config_3d_prueba.toml`](evidencia/tranche6/config_3d_prueba.toml): oleada 1 (8 enemigos) → oleada 2 (12) → sin disparar, **DERROTA 3D con 300 puntos y NUEVO RECORD** → `R` reintenta en oleada 1 → pausa → menú.
- **Paquete release** sin `CARGO_MANIFEST_DIR`: mismo flujo, 39,4 s, 0 `ERROR`/0 `WARN`, 2D 60,0 FPS y 3D 59,9 FPS de media (VSync), 2D 120 puntos / 3D 170 puntos, cero errores. Evidencia en [`evidencia/tranche6/release/`](evidencia/tranche6/release/).
- **FPS de escritorio** (debug/release, 5–13 muestras por estado): 2D **60,0** de media en ambos; 3D **59,9** de media en ambos (mín. 57,4 en debug, 59,2 en release); pausa 60,0. Son pasadas cortas con VSync.
- **Wasm** (Chrome 159 headless, SwiftShader software): menú → 2D → pausa → arena 3D con 13 enemigos y 20 puntos → pausa 3D → menú; **0 errores de consola**, 4 avisos WebGL, 26,8 s; `pausa3d` y `menu` tras la pausa verificados en los logs del juego. Capturas y detalle en [`evidencia/tranche6/wasm/`](evidencia/tranche6/wasm/). FPS 4–6 con software.
- **Tamaño:** release T6 187,35 MiB (exe) / 45,78 MiB (ZIP) → +0,30 MiB (+0,16 %) sobre T5 y +0,55 MiB (+0,30 %) sobre T4 solo 2D. Sitio Wasm 121,95 MiB.
- **Pruebas:** **17/17** en verde (nueva prueba de escala/límites 3D); `fmt --check` y `clippy --all-targets` limpios. Build final incremental: debug 13,8 s, release 16,7 s, Wasm 9,4 s.
- **Bugfix incluido:** el disparo 2D con dos cámaras (desde T5) quedó corregido y verificado en la evidencia T6; antes el E2E del T5 registraba 0 partículas/puntos en 2D.

```powershell
python -m pip install pillow           # solo la primera vez
cargo build
python tools/evidencia_tranche6.py     # E2E debug T6 (~40 s, dos ejecuciones)
cargo test                             # 17 pruebas
# Opcional: release, paquete y Wasm
cargo build --release
python tools/empaquetar_windows.py
rustup target add wasm32-unknown-unknown
cargo build --release --target wasm32-unknown-unknown
python tools/empaquetar_wasm.py
python -m pip install websockets
python tools/evidencia_wasm.py         # Chrome/Edge headless, red local
```

Para probar otro balance 2D/3D a mano: edita `assets/datos/partidas.toml` y ejecuta `cargo run`; o lanza con `$env:ARENA_BEVY_CONFIG_FILE = "ruta\a\otro.toml"`. Una configuración inválida debe mostrar el aviso naranja en el menú y seguir jugando con los valores por defecto.

## Evidencia del tranche 5 (histórica)

[`evidencia/tranche5/RESULTADOS.md`](evidencia/tranche5/RESULTADOS.md): escena 3D mínima con cámara de persecución, release Windows de 187,05 MiB y prueba Wasm. Su script `tools/evidencia_tranche5.py` y sus capturas corresponden al commit `5b61626`; **no son aplicables al comportamiento actual** (el botón pasó a ARENA 3D y la arena 3D es jugable). La evidencia Wasm T5 se conserva en `evidencia/tranche5/wasm/`.

## Evidencia del tranche 4 (histórica)

[`evidencia/tranche4/RESULTADOS.md`](evidencia/tranche4/RESULTADOS.md): mismo ejecutable con tres configuraciones sin recompilar (por defecto 20 enemigos; `config_prueba.toml` con 8→12 enemigos, vida 60, 300 puntos; config inválida con `WARN` y fallback), 15 pruebas y 58,6 FPS de media. `tools/evidencia_tranche4.py` es histórico y asume títulos/estados del commit `ee5ea80`.

## Evidencias históricas

- **Tranche 6 (commit `daa614a`):** [`evidencia/tranche6/RESULTADOS.md`](evidencia/tranche6/RESULTADOS.md). Arena 3D jugable con oleadas, disparo, pausa, derrota, reintento y récord; bugfix del disparo 2D tras añadir la segunda cámara. Su E2E (`tools/evidencia_tranche6.py`) se reutiliza como regresión en T7/T8/T9/T10.
- **Tranche 7 (commit `f002fbf`):** [`evidencia/tranche7/RESULTADOS.md`](evidencia/tranche7/RESULTADOS.md). `main.rs` pasó de 3.172 a 136 líneas en 9 módulos, sin cambios de comportamiento; 17 pruebas y release de 187,43 MiB.
- **Tranche 8 (commit `e924bd5`):** [`evidencia/tranche8/RESULTADOS.md`](evidencia/tranche8/RESULTADOS.md). Plataformas 2D con gravedad, salto, 5 monedas, meta, pausa, récord de mejor tiempo separado y tecla `P`; 25 pruebas y release de 187,72 MiB.
- **Tranche 5 (commit `5b61626`):** [`evidencia/tranche5/RESULTADOS.md`](evidencia/tranche5/RESULTADOS.md). Escena 3D mínima, release Windows, Wasm y comparación de tamaño.
- **Tranche 4 (commit `ee5ea80`):** [`evidencia/tranche4/RESULTADOS.md`](evidencia/tranche4/RESULTADOS.md). TOML validado con fallback, sprites nuevos, E2E con tres configuraciones sobre el mismo exe, 15 pruebas.
- **Tranche 3 (commit `6d44412`):** [`evidencia/tranche3/RESULTADOS.md`](evidencia/tranche3/RESULTADOS.md). Menú/pausa/derrota/reinicio, audio, partículas y récord persistente; 60,0 FPS de media en partida, 9 pruebas.
- **Tranche 2 (commit `95a923a`):** [`evidencia/tranche2/RESULTADOS.md`](evidencia/tranche2/RESULTADOS.md). 110 enemigos activos en la oleada 7 con captura, 61 muestras de FPS (media 58,9), apuntado manual y derrota.
- **Tranche 1 (commit `8c93745`):** [`evidencia/tranche1/RESULTADOS.md`](evidencia/tranche1/RESULTADOS.md). Ventana, loop, WASD/flechas y mando; compilación en frío 636,7 s y en caliente 136,3 s (MSVC, PC de Dani); 0 errores/warnings.

> No ejecutes los scripts históricos contra el código actual: asumen títulos/estados y assets de su tranche. Para reproducirlos, crea un worktree de su commit (`git worktree add ..\motorGame-tranche5 5b61626`, etc.) y ejecuta allí su script.

## Ideas para después del tranche 10

- Antes de abrir otra fase, esperar el visto bueno de Dani. El Tranche 10 añadió el jugador glTF; no hay Tranche 11 definido.
- Si se quiere reducir el peso del release (el `.exe` creció 324.364 B y el ZIP 1.217.755 B respecto a T9 por el modelo), evaluar en un tranche aparte `strip`/LTO en `[profile.release]` o compresión del glTF; no se tocó el perfil en T10.
- Conectar más animaciones del Knight (aterrizaje, daño `Hit_A`/`Hit_B`, muerte `Death_A`/`Death_B`), mezcla direccional o más personajes CC0 del pack, manteniendo la carga perezosa y el interruptor.
- Ampliar plataformas si Dani lo pide: más niveles, scroll de cámara, plataformas móviles, enemigos/obstáculos, selector 2D/3D, récord con monedas o perfiles de dificultad. Mantener la lógica en `plataformas_comun.rs` y las luces/cámara en `mundo3d.rs` para no duplicar.
- Pulir la arena 3D: más tipos de enemigos, obstáculos, potenciadores, jefes, cámara con zoom o seguimiento opcional y efectos visuales propios de 3D.
- Persistir el récord de Wasm en `localStorage`/IndexedDB y cargar la configuración TOML por HTTP.
- Reducir el peso del sitio Wasm (`wasm-opt`, Brotli/gzip) y probarlo con GPU acelerada, Edge, Firefox y móvil.
- Empaquetar los assets dentro del `.exe` (o en un solo archivo) para no depender de la carpeta `assets/`; el `.exe` ya los encuentra si está junto a ella.
- Añadir CI que compile debug/release/Wasm y ejecute las pruebas; optimizar el enlazado debug (en el PC de evidencia el binario debug GNU pesa ~1,97 GiB y el release 187 MiB).

## Notas de la PC de Dani (referencia de rendimiento del tranche 1)

- CPU: Intel Core i5-13420H (8 núcleos / 12 hilos)
- RAM: 8 GB
- GPU: Intel UHD Graphics (driver 32.0.101.7088)
- Windows 11, Visual Studio Build Tools 2026
