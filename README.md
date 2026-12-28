# Arena Bevy — motor de videojuegos en Rust + Bevy

Motor de videojuegos en **Rust con Bevy** (2D y 3D, empezando por 2D).
Juego de prueba: **arena de disparos vista cenital**. Se trabaja por tranches jugables;
cada tranche se cierra con evidencia y no se pasa al siguiente sin indicación de Dani.

Plan completo en [`PLAN.md`](PLAN.md).

## Estado

| Tranche | Estado |
| --- | --- |
| **1 · Base** (ventana, loop, input teclado/mando, sprite que se mueve sin salir de la ventana) | En curso — código escrito, compilando |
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
   La primera vez descarga los crates (~80 s) y compila Bevy en frío (ver tiempos en `evidencia/`). Después de la primera compilación, los cambios en `src/main.rs` recompilan en pocos segundos.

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

(pendiente de completar cuando termine la compilación y la prueba en la PC de Dani)

## Notas de la PC de Dani (referencia de rendimiento)

- CPU: Intel Core i5-13420H (8 núcleos / 12 hilos)
- RAM: 8 GB
- GPU: Intel UHD Graphics (driver 32.0.101.7088)
- Windows 11, Visual Studio Build Tools 2026
