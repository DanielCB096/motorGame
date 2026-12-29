"""Genera los OGG de Arena Bevy (música, disparo, impacto, salto, moneda y meta).

No usa samples externos: todo es síntesis aditiva con la librería estándar.
Requiere `ffmpeg` con el codificador `libvorbis` en el PATH para pasar de WAV a OGG.

Uso:
    python tools/generar_audio.py
    python tools/generar_audio.py --solo-plataformas   # solo salto/moneda/meta
Salida: assets/audio/musica.ogg, disparo.ogg, impacto.ogg, salto.ogg, moneda.ogg, meta.ogg
"""
from __future__ import annotations

import math
import os
import random
import subprocess
import sys
import wave
from array import array

RAIZ = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
SALIDA = os.path.join(RAIZ, "assets", "audio")
SR = 44100


def guardar_ogg(nombre: str, muestras: list[float]) -> None:
    pico = max(1e-9, max(abs(x) for x in muestras))
    escala = min(1.0, 0.88 / pico)
    datos = array("h", (int(max(-1.0, min(1.0, x * escala)) * 32767) for x in muestras))
    os.makedirs(SALIDA, exist_ok=True)
    # El WAV intermedio vive junto a los OGG para funcionar también en entornos
    # donde el %TEMP% del sistema no es escribible; se borra al terminar.
    os.makedirs(SALIDA, exist_ok=True)
    wav = os.path.join(SALIDA, ".tmp_" + nombre + ".wav")
    try:
        with wave.open(wav, "wb") as w:
            w.setnchannels(1)
            w.setsampwidth(2)
            w.setframerate(SR)
            w.writeframes(datos.tobytes())
        ogg = os.path.join(SALIDA, nombre + ".ogg")
        subprocess.run(
            ["ffmpeg", "-y", "-hide_banner", "-loglevel", "error", "-i", wav,
             "-c:a", "libvorbis", "-q:a", "4", ogg],
            check=True,
        )
    finally:
        try:
            os.remove(wav)
        except OSError:
            pass
    print(f"  {nombre}.ogg: {len(muestras) / SR:.2f} s, {os.path.getsize(ogg)} bytes")


def añadir_tono(buf, inicio_s, duracion_s, frecuencia, amplitud, forma="seno",
                ataque=0.006, liberacion=0.03, decaimiento=None):
    n0 = int(inicio_s * SR)
    n = int(duracion_s * SR)
    fase = 0.0
    for i in range(n):
        j = n0 + i
        if j >= len(buf):
            break
        t = i / SR
        if forma == "triangulo":
            # integral de una onda cuadrada: triángulo de periodo 1/f
            x = (fase / math.tau) % 1.0
            onda = 4.0 * abs(x - 0.5) - 1.0
        else:
            onda = math.sin(fase)
        env = 1.0
        if ataque > 0:
            env *= min(1.0, t / ataque)
        if decaimiento is not None:
            env *= math.exp(-decaimiento * t)
        resto = duracion_s - t
        if liberacion > 0:
            env *= min(1.0, max(0.0, resto) / liberacion)
        fase += math.tau * frecuencia / SR
        buf[j] += onda * amplitud * env


def ruido_corto(buf, inicio_s, duracion_s, amplitud, decaimiento, aleatorio):
    n0 = int(inicio_s * SR)
    n = int(duracion_s * SR)
    previo = 0.0
    for i in range(n):
        j = n0 + i
        if j >= len(buf):
            break
        t = i / SR
        blanco = aleatorio.uniform(-1.0, 1.0)
        # paso alto sencillo para un golpe brillante, sin ser un siseo fuerte
        filtrado = blanco - previo
        previo = blanco
        buf[j] += filtrado * amplitud * math.exp(-decaimiento * t)


def generar_musica() -> list[float]:
    """Bucle de 8 s (120 BPM, 4 compases de 2 s): Am - F - C - G."""
    duracion = 8.0
    buf = [0.0] * int(duracion * SR)
    progresion = [
        (110.00, [220.00, 261.63, 329.63, 261.63]),  # Am: A2 | A3 C4 E4
        (87.31, [174.61, 220.00, 261.63, 220.00]),   # F:  F2 | F3 A3 C4
        (130.81, [261.63, 329.63, 392.00, 329.63]),  # C:  C3 | C4 E4 G4
        (98.00, [196.00, 246.94, 293.66, 246.94]),   # G:  G2 | G3 B3 D4
    ]
    aleatorio = random.Random(20261228)
    for compas, (bajo, arpegio) in enumerate(progresion):
        inicio = compas * 2.0
        # colchón de acorde suave (solo los tres primeros parciales) + bajo
        for k, f in enumerate(arpegio[:3]):
            añadir_tono(buf, inicio, 2.0, f, 0.055, "seno", ataque=0.12, liberacion=0.18)
            añadir_tono(buf, inicio, 2.0, f * 2.0, 0.012, "seno", ataque=0.15, liberacion=0.2)
        for pulso in range(4):
            t = inicio + pulso * 0.5
            añadir_tono(buf, t, 0.44, bajo, 0.20 if pulso % 2 == 0 else 0.14, "triangulo",
                        ataque=0.01, liberacion=0.04, decaimiento=3.2)
        # arpegio en corcheas
        for i in range(8):
            f = arpegio[i % len(arpegio)]
            añadir_tono(buf, inicio + i * 0.25, 0.23, f, 0.115, "triangulo",
                        ataque=0.004, liberacion=0.03, decaimiento=6.5)
        # bombo suave en los tiempos 1 y 3, caja/ruido muy tenue al contratiempo
        for pulso in (0, 2):
            t = inicio + pulso * 0.5
            n = int(0.16 * SR)
            n0 = int(t * SR)
            fase = 0.0
            for i in range(n):
                tt = i / SR
                freq = 70.0 * math.exp(-tt * 14.0) + 42.0
                fase += math.tau * freq / SR
                buf[n0 + i] += math.sin(fase) * 0.26 * math.exp(-tt * 20.0)
        for pulso in (1, 3):
            ruido_corto(buf, inicio + pulso * 0.5, 0.09, 0.045, 38.0, aleatorio)
    return buf


def generar_disparo() -> list[float]:
    duracion = 0.12
    n = int(duracion * SR)
    buf = [0.0] * n
    fase = 0.0
    for i in range(n):
        t = i / SR
        f = 1150.0 * math.exp(-t * 22.0) + 240.0
        fase += math.tau * f / SR
        env = min(1.0, t / 0.002) * math.exp(-t * 24.0)
        buf[i] = (math.sin(fase) * 0.7 + math.sin(2.0 * fase) * 0.16
                  + (1.0 if math.sin(fase) > 0 else -1.0) * 0.06) * env
    return buf


def generar_impacto() -> list[float]:
    duracion = 0.20
    n = int(duracion * SR)
    buf = [0.0] * n
    fase = 0.0
    aleatorio = random.Random(4242)
    previo = 0.0
    for i in range(n):
        t = i / SR
        f = 175.0 * math.exp(-t * 10.0) + 48.0
        fase += math.tau * f / SR
        env = min(1.0, t / 0.001) * math.exp(-t * 17.0)
        blanco = aleatorio.uniform(-1.0, 1.0)
        filtrado = blanco - previo
        previo = blanco
        buf[i] = (math.sin(fase) * 0.62 + filtrado * 0.35 * math.exp(-t * 20.0)) * env
    return buf


def generar_salto() -> list[float]:
    """Salto: barrido de tono ascendente y corto."""
    duracion = 0.18
    n = int(duracion * SR)
    buf = [0.0] * n
    fase = 0.0
    for i in range(n):
        t = i / SR
        f = 280.0 + 430.0 * (t / duracion) ** 0.7
        fase += math.tau * f / SR
        env = min(1.0, t / 0.008) * math.exp(-t * 10.0)
        env *= min(1.0, max(0.0, (duracion - t) / 0.035))
        buf[i] = (math.sin(fase) * 0.58 + math.sin(2.0 * fase) * 0.10) * env
    return buf


def generar_moneda() -> list[float]:
    """Moneda: dos notas brillantes rápidas (B5 -> E6)."""
    buf = [0.0] * int(0.24 * SR)
    añadir_tono(buf, 0.0, 0.075, 987.77, 0.34, "triangulo",
                ataque=0.002, liberacion=0.012, decaimiento=7.0)
    añadir_tono(buf, 0.06, 0.16, 1318.51, 0.34, "triangulo",
                ataque=0.002, liberacion=0.035, decaimiento=9.0)
    añadir_tono(buf, 0.06, 0.16, 2637.02, 0.07, "seno",
                ataque=0.002, liberacion=0.035, decaimiento=11.0)
    return buf


def generar_meta() -> list[float]:
    """Meta: arpegio ascendente C5-E5-G5-C6."""
    buf = [0.0] * int(0.62 * SR)
    for t, f in ((0.0, 523.25), (0.09, 659.25), (0.18, 783.99), (0.27, 1046.50)):
        añadir_tono(buf, t, 0.32, f, 0.32, "triangulo",
                    ataque=0.004, liberacion=0.09, decaimiento=4.0)
        añadir_tono(buf, t, 0.32, f * 2.0, 0.08, "seno",
                    ataque=0.004, liberacion=0.09, decaimiento=6.0)
    return buf


def main() -> int:
    try:
        subprocess.run(["ffmpeg", "-version"], capture_output=True, check=True)
    except Exception as exc:  # noqa: BLE001
        print("Falta ffmpeg con libvorbis en el PATH:", exc)
        return 1
    print("Generando audio sintetizado en assets/audio/ ...")
    if "--solo-plataformas" in sys.argv:
        guardar_ogg("salto", generar_salto())
        guardar_ogg("moneda", generar_moneda())
        guardar_ogg("meta", generar_meta())
        return 0
    guardar_ogg("musica", generar_musica())
    guardar_ogg("disparo", generar_disparo())
    guardar_ogg("impacto", generar_impacto())
    guardar_ogg("salto", generar_salto())
    guardar_ogg("moneda", generar_moneda())
    guardar_ogg("meta", generar_meta())
    return 0


if __name__ == "__main__":
    sys.exit(main())
