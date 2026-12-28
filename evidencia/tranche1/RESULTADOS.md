# Evidencia · Tranche 1 (Base)

Fecha: 28 de diciembre de 2026 · PC de Dani (Windows 11 Home Single Language, build 26300)

## Entorno

- CPU: Intel Core i5-13420H (8 núcleos / 12 hilos) · RAM: 7.7 GB
- GPU: Intel UHD Graphics, driver 32.0.101.7088 · backend de render: **Vulkan**
- Windows: 11 Home Single Language, kernel 26300
- Rust: 1.101.0 (stable-x86_64-pc-windows-msvc), instalado con rustup 1.29.4
- Bevy: 0.20.1 (features por defecto: `2d`, `3d`, `ui`, `audio`; incluye `bevy_gilrs` para mando)
- Compilador MSVC: Visual Studio Build Tools 2026 (MSVC 14.51) + Windows SDK 10.0.26100.0

## Tiempos de compilación (`cargo build`, perfil dev)

| Concepto | Tiempo | Notas |
| --- | --- | --- |
| `cargo fetch` (descarga de 576 crates) | **79,4 s** | Previo a la compilación en frío |
| **Compilación en frío** | **636,7 s** (10 min 35 s) | 0 warnings, 0 errores; binario debug de 169.171.968 bytes |
| **Compilación en caliente** | **136,3 s** (2 min 15 s) | Tras un cambio mínimo en `src/main.rs`; 0 warnings, 0 errores; casi todo es el enlazado (link.exe) del binario debug de 169 MB |

Logs completos: [`compilacion_fria.log`](compilacion_fria.log) y [`compilacion_caliente.log`](compilacion_caliente.log).

> Nota: el tiempo en caliente es alto para ser un cambio pequeño. Casi todo se va en `link.exe` (MSVC) enlazando el binario debug con toda la información de depuración de Bevy. En el tranche 2 conviene decidir si se optimiza (ver opciones al final).

## Ejecución

- Lanzado con `tools/evidencia_tranche1.py` (lanza el `.exe`, mete foco con un clic, pulsa teclas reales con `keybd_event`, captura la zona cliente y cierra con `WM_CLOSE`).
- Ventana: 1280×720 lógicos; en esta pantalla (escala 125 %) la zona cliente física capturada es 1600×900.
- Tiempo hasta tener ventana con FPS en el título: **5,37 s** (arranque en debug; incluye inicialización de GPU/shaders).
- Cierre limpio con `WM_CLOSE`: código de salida **0** (`No windows are open, exiting`).

### Entrada y límites (posiciones del sprite medidas sobre las capturas de 1600×900)

| Captura | Acción | Centro del sprite (px físicos) | Comprobación |
| --- | --- | --- | --- |
| `01_inicio.png` | estado inicial | (800, 450) | centrado en la ventana |
| `02_teclado_d_derecha.png` | mantener `D` ~0,9 s | (1560, 450) | se movió a la derecha y se detiene en el **tope derecho** (borde del sprite a 10 px del borde de la ventana; los 10 px son margen transparente del PNG) |
| `03_teclado_dw_diagonal.png` | mantener `D + W` ~0,9 s | (1560, 40) | diagonal arriba-derecha; tope derecho y **tope superior** |
| `04_teclado_ds_derecha_bajando.png` | mantener `D + S` 2,6 s | (1560, 764) | sigue pegado al tope derecho y baja en diagonal (no llega al fondo en ese tiempo) |
| `05_teclado_wa_tope_superior.png` | mantener `W + A` 2,8 s | (784, 43) | sube en diagonal hasta el **tope superior** y avanza a la izquierda |
| `06_flecha_izquierda.png` | mantener `←` 1,0 s | (331, 40) | la **flecha izquierda** mueve el sprite a la izquierda |
| `07_flecha_abajo.png` | mantener `↓` 0,8 s | (319, 339) | la **flecha abajo** mueve el sprite hacia abajo |

- GIF de movimiento: [`movimiento.gif`](movimiento.gif) (20 fotogramas, 640×360, durante `D` y `D + W`).
- Capturas a tamaño real: `01_inicio.png` … `07_flecha_abajo.png` en esta carpeta.
- **Mando:** código de lectura del stick izquierdo + cruceta incluido (`Query<&Gamepad>`, `left_stick()`, `dpad()`, zona muerta 0.2) y compila sin warnings, pero **no se probó con un mando físico** (no había ninguno conectado).

### FPS

- El título de la ventana muestra los FPS una vez por segundo (p. ej. `Arena Bevy · Tranche 1 · 64 FPS`) y cada segundo se escribe una línea `FPS: ...` en consola.
- Muestras de la ejecución de evidencia (16 s de juego, con el script de captura corriendo a la vez): **mín. 36,7** (primer segundo, arranque), **máx. 80,6**, **media 64,4**; la mayoría entre 55 y 65 FPS. Título al cerrar: 64 y 65 FPS.
- Render con VSync por defecto (`PresentMode::AutoVsync`) en build **debug**. El script de captura (capturas de pantalla + GIF cada 90 ms) hace bajar algunos segundos a ~55 FPS.

### Consola

- Ejecución final de evidencia: **0 ERROR, 0 WARN**. Solo líneas INFO (SystemInfo, AdapterInfo Vulkan, ventana creada, FPS, cierre). Log completo: [`consola_ejecucion.log`](consola_ejecucion.log).
- Incidencia encontrada y resuelta en la primera prueba (documentada por transparencia): al lanzar `target\debug\arena-bevy.exe` directamente, Bevy buscó los assets en `target\debug\assets\sprite.png` y salió `ERROR bevy_asset::server: Path not found: C:\proyectos\InboxAll\arena-bevy\target\debug\assets\sprite.png` (el sprite no aparecía). En Bevy 0.20 los assets se resuelven contra `CARGO_MANIFEST_DIR` (lo define `cargo run`), `BEVY_ASSET_ROOT` o la carpeta del ejecutable. Solución en la evidencia: el script define `CARGO_MANIFEST_DIR` al lanzar el `.exe`; con `cargo run` funciona directamente. Para ejecutar el `.exe` a pelo: copiar `assets\` junto al ejecutable o definir `BEVY_ASSET_ROOT`.

## Criterio de cierre

| Criterio | Estado |
| --- | --- |
| Corre en Windows | Sí (Windows 11, Vulkan sobre Intel UHD) |
| WASD y flechas mueven el sprite | Sí (ver tabla de posiciones) |
| El sprite no se sale de la ventana | Sí (topes derecho y superior verificados en captura; límites calculados con el tamaño de la ventana, también al redimensionar) |
| Consola sin errores | Sí (0 ERROR / 0 WARN en la ejecución final) |
| Evidencia: capturas/vídeo, tiempos frío/caliente, FPS | Sí (esta carpeta) |
| Mando | Implementado y compilado; sin prueba con mando físico |
