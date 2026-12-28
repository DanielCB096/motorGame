# Arena Bevy — motor de videojuegos en Rust + Bevy

Motor de videojuegos en **Rust con Bevy** (2D y 3D, empezando por 2D).
Juego de prueba: **arena de disparos vista cenital**. Se trabaja por tranches jugables;
cada tranche se cierra con evidencia y no se pasa al siguiente sin indicación de Dani.

Plan completo en [`PLAN.md`](PLAN.md).

> **¿Vas a continuar en otro equipo?** Sigue la guía paso a paso de [`INSTRUCCIONES.md`](INSTRUCCIONES.md): requisitos, instalación de Rust y Build Tools, clonar, `cargo run`, reproducir la evidencia y problemas comunes.

## Estado

| Tranche | Estado |
| --- | --- |
| **1 · Base** (ventana, loop, input teclado/mando, sprite que se mueve sin salir de la ventana) | **Implementado y medido** el 28-dic-2026 — evidencia en [`evidencia/tranche1/RESULTADOS.md`](evidencia/tranche1/RESULTADOS.md). Pendiente de visto bueno de Dani para pasar al tranche 2 |
| 2 · Núcleo 2D | Pendiente |
| 3 · Juego de prueba cerrado | Pendiente |
| 4 · Herramientas y datos | Pendiente |
| 5 · 3D y empaque | Pendiente |

## Versiones fijadas

- **Rust:** 1.101.0 (`stable-x86_64-pc-windows-msvc`), instalado con rustup 1.29.4.
- **Bevy:** 0.20.1 (última estable al 28-dic-2026, publicada el 28-oct-2026; MSRV 1.97.1). Se dejan las **features por defecto** (`2d`, `3d`, `ui`, `audio`) para no reconfigurar el motor a mitad de camino; incluye `bevy_gilrs` para mando. No actualizar de versión hasta terminar un tranche.
- **Compilador MSVC:** Visual Studio Build Tools 2026 (MSVC 14.51) + Windows SDK 10.0.26100.0.
- `Cargo.lock` versionado (576 crates en total).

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
   La primera vez descarga los crates (~80 s) y compila Bevy en frío: **10 min 35 s** medidos en la PC de Dani (i5-13420H, 8 GB RAM, 12 hilos). Después, un cambio en `src/main.rs` tardó **2 min 15 s** (casi todo es el enlazado de MSVC del binario debug de 169 MB).
   - `cargo run` define `CARGO_MANIFEST_DIR`, y Bevy resuelve `assets/` con esa variable.
   - Si ejecutas `target\debug\arena-bevy.exe` directamente, Bevy busca `assets/` junto al `.exe`: copia la carpeta `assets\` al lado del ejecutable o define `BEVY_ASSET_ROOT=C:\ruta\al\proyecto`. El script de evidencia define `CARGO_MANIFEST_DIR` al lanzarlo.

## Controles (tranche 1)

- **Teclado:** `W A S D` o flechas para mover el sprite (diagonal normalizada).
- **Mando** (si hay uno conectado): stick izquierdo o cruceta.
- El sprite mide 64×64 px, se mueve a 320 px/s y queda limitado a los bordes de la ventana (también si se redimensiona).
- **FPS:** se muestran en el título de la ventana y se escriben en consola una vez por segundo (`FPS: ...`).

## Estructura

```
motorGame/
├── Cargo.toml        # dependencia bevy = "0.20.1"
├── Cargo.lock
├── assets/
│   └── sprite.png    # navecilla dorada 64×64 (pixel art generado con PIL)
├── src/
│   └── main.rs       # ventana, cámara 2D, input y movimiento (tranche 1)
├── evidencia/        # capturas, GIF, tiempos de compilación y logs
├── PLAN.md           # plan por tranches y riesgos
└── README.md
```

## Evidencia del tranche 1

Todo en [`evidencia/tranche1/`](evidencia/tranche1/RESULTADOS.md):

- **Capturas:** `01_inicio.png` … `07_flecha_abajo.png` (ventana 1280×720 lógicos; 1600×900 físicos por escala 125 %) y `movimiento.gif` (20 fotogramas durante `D` y `D+W`).
- **Compilación en frío:** 636,7 s (10 min 35 s), 0 warnings, 0 errores. `cargo fetch`: 79,4 s.
- **Compilación en caliente:** 136,3 s (2 min 15 s), 0 warnings, 0 errores (dominada por `link.exe`).
- **FPS:** título de ventana y consola cada segundo; 16 muestras: mín. 36,7 (arranque), máx. 80,6, media 64,4; mayoría 55–65 FPS con VSync, build debug, Vulkan sobre Intel UHD.
- **Consola:** 0 ERROR / 0 WARN en la ejecución final (`consola_ejecucion.log`).
- **Entrada:** WASD y flechas verificados con teclado real (`keybd_event`), posiciones del sprite medidas en cada captura; topes derecho y superior comprobados. Mando implementado pero sin probar con mando físico.
- **Reproducir:** `cargo build` y `python tools/evidencia_tranche1.py` (requiere Pillow).

## Ideas para después del tranche 1 (a decidir con datos)

- El enlazado en caliente tarda ~2 min por el binario debug de 169 MB. Se puede probar `rust-lld` como enlazador, `split-debuginfo` o perfiles de optimización para dependencias; medir antes/después.
- Hacer que el `.exe` encuentre `assets/` también al lanzarlo a pelo (copiar assets o configurar `AssetPlugin`/`BEVY_ASSET_ROOT`), y más adelante empaquetar assets embebidos si conviene para el release.

## Notas de la PC de Dani (referencia de rendimiento)

- CPU: Intel Core i5-13420H (8 núcleos / 12 hilos)
- RAM: 8 GB
- GPU: Intel UHD Graphics (driver 32.0.101.7088)
- Windows 11, Visual Studio Build Tools 2026
