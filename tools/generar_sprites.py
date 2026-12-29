"""Genera los sprites originales de Arena Bevy en assets/sprites/.

La nave del jugador es el sprite original del tranche 1 (se conserva tal cual y
se renombra a jugador.png). El resto son sprites pixel art nuevos, dibujados
sin antialiasing con Pillow. No se usan imágenes de terceros.

Uso:
    python tools/generar_sprites.py
Salida: assets/sprites/jugador.png, enemigo.png, proyectil.png, particula.png
"""
from __future__ import annotations

import base64
import io
import os
import sys

from PIL import Image, ImageDraw

RAIZ = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
SALIDA = os.path.join(RAIZ, "assets", "sprites")

# Nave dorada original de 64×64 del tranche 1 (PNG RGBA, 898 bytes).
JUGADOR_BASE64 = (
    "iVBORw0KGgoAAAANSUhEUgAAAEAAAABACAYAAACqaXHeAAADSUlEQVR4nO1bLYwUMRR+fVSSkNzsGcy5E4hLziIQGEICGg2CEBQGDEhQeHJBgEZzCVmDQJy95AQCtwbDrsMSLt3L3M12X9vXTvu6O7uf2dmZTt/f19fXbhdgiy2qorl58L+mfFwF42s6QUNlTF/cmH+qVxvGgMaKei0WYA2hLmNrOAGlBYaMlHYCwoZDSQqzozv9dnB5Pbp/ttB29vtMDYoBTSS1pYYCQiV0o099H1Qd0HSiOf35bvHh5Iv3vdJDAaEwYqhMsaD0UEDRpBcRfV8/g54Gp8K5QNeK/ujW6yjjS+UDDcKgDLdrAeMIuy4oBS0hpI1+1/jd52+X2v358OainZDxBkqK/pTxD548vLx3/OnrghNcyD0MNBQGZXzX8BbtvWOGE9Y2B+x2jH/WXN0/ml1dm+eSTsAaSa9rPPVdEpi7Q1fR4qI+BdOOSpK+/gdTCEkDS3a+VPoSY576vhG7wkcVjS7GgEZoEyOnHAQhmGmtLXZCMO3WbhpsHFFx5QEuXAukXCzAHJ1wleGwwI7+r++nveX6oKQin7IWOHn5b/65f/fQu0Dqsz5QqS+GvE/t/nSN8K0Gu8a3uP3+WlCnFEcoSACHeq7tL85S14x7m/ocB6Q4ASGD8THbWKatq73vmas9R79shVDT0/gc71H92KyK2T7DXMbbBvm2vkLg0N8n26VvsgOajJEvhVQnoO+h6WAdjA85wecIjJ7fjZDxJF67vUdQHONJdOWIOY2XYoZXTqQTMOowU9f4FBaUhKVbe/gqBOQ0sqsyLlJmgtQCKFVvpG6Sc+i9veWGq8ICSg9CX8ouzenfROEETmEfdmhH1Iat03gyZxKHPdhLEAGyIDLrAOZP4bH9k4gIkoYMCC1wzHOO4pzxb8vqO/NobsN2GPRJSiVAOd8kP66eCEKI/cVXytHK9zBly6nNtLElNIf+vr65emXPATNHx+a+rSg3F/iMp2T22RvUsS+UOKbi2/jkoI9DdGznsYrFsiAUfa5crkMUFEaOreuShyURCqOv8mt/UnTVgRJCUqMocWRegSAWDk0/vn5x8fQOwMcf88vR57/D/b/AqkJJCyRZUCn6BhvPAA0V0Y16LaC0wBC9JekP2yEAcA4Ef7Ap4X9e2AAAAABJRU5ErkJggg=="
)


def guardar(img: Image.Image, nombre: str) -> None:
    os.makedirs(SALIDA, exist_ok=True)
    ruta = os.path.join(SALIDA, nombre)
    img.save(ruta, optimize=True)
    print(f"  {nombre}: {img.size[0]}x{img.size[1]}, {os.path.getsize(ruta)} bytes")


def generar_jugador() -> None:
    datos = base64.b64decode(JUGADOR_BASE64)
    img = Image.open(io.BytesIO(datos)).convert("RGBA")
    guardar(img, "jugador.png")


def generar_enemigo() -> None:
    img = Image.new("RGBA", (28, 28), (0, 0, 0, 0))
    d = ImageDraw.Draw(img)
    # Rombo oscuro exterior, cuerpo rojo, luz arriba-izquierda y sombra abajo-derecha.
    d.polygon([(14, 1), (26, 14), (14, 27), (2, 14)], fill=(43, 11, 22, 255))
    d.polygon([(14, 4), (23, 14), (14, 24), (5, 14)], fill=(232, 72, 79, 255))
    d.polygon([(14, 4), (14, 14), (5, 14)], fill=(255, 100, 100, 255))
    d.polygon([(23, 14), (14, 24), (14, 14)], fill=(195, 51, 66, 255))
    # Núcleo dorado con reborde oscuro (aspecto de dron).
    d.polygon([(14, 9), (19, 14), (14, 19), (9, 14)], fill=(74, 20, 32, 255))
    d.polygon([(14, 11), (17, 14), (14, 17), (11, 14)], fill=(255, 207, 92, 255))
    d.point((14, 14), fill=(255, 248, 214, 255))
    guardar(img, "enemigo.png")


def generar_proyectil() -> None:
    img = Image.new("RGBA", (8, 20), (0, 0, 0, 0))
    d = ImageDraw.Draw(img)
    d.polygon([(4, 0), (7, 4), (7, 16), (4, 19), (1, 16), (1, 4)], fill=(8, 34, 56, 255))
    d.polygon([(4, 2), (6, 5), (6, 15), (4, 18), (2, 15), (2, 5)], fill=(56, 201, 255, 255))
    d.polygon([(4, 4), (5, 7), (5, 15), (4, 17), (3, 15), (3, 7)], fill=(215, 251, 255, 255))
    d.line([(4, 17), (4, 18)], fill=(45, 134, 196, 255))
    guardar(img, "proyectil.png")


def generar_particula() -> None:
    img = Image.new("RGBA", (6, 6), (0, 0, 0, 0))
    pix = img.load()
    forma = [
        "..##..",
        ".####.",
        "######",
        "######",
        ".####.",
        "..##..",
    ]
    borde = (255, 132, 44, 255)
    brillo = (255, 210, 108, 255)
    for y, fila in enumerate(forma):
        for x, c in enumerate(fila):
            if c == "#":
                pix[x, y] = borde
    for x, y in [(2, 2), (3, 2), (2, 3), (3, 3)]:
        pix[x, y] = brillo
    guardar(img, "particula.png")


def main() -> int:
    print("Generando sprites pixel art en assets/sprites/ ...")
    generar_jugador()
    generar_enemigo()
    generar_proyectil()
    generar_particula()
    return 0


if __name__ == "__main__":
    sys.exit(main())
