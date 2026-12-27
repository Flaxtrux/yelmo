# Tema 1: Caballero

Todo lo necesario está en esta carpeta. No hay que descargar nada.

| Carpeta | Contenido | Licencia |
|---|---|---|
| `sprites/` | Caballero 32×32, una tira horizontal por estado | CC BY-SA 4.0 (Yelmo) |
| `fondo/` | Castillo con césped, foso y puente, a 1920×1080: mañana, tarde y noche | CC BY-SA 4.0 (Yelmo) |
| `fondo/capas/` | Capas a 384×216. La capa 6 es una tira de 4 fotogramas (estandartes, antorchas y agua) | CC BY-SA 4.0 (Yelmo) |
| `interfaz/` | Notch, panel y botones, 24×24 para 9-slice con borde de 8 px | CC BY-SA 4.0 (Yelmo) |
| `iconos/` | Selección de Pixelarticons. "Anterior" es `forward.svg` en espejo | MIT |
| `fuente/` | Pixelify Sans 400 y 700 | OFL 1.1 |
| `generador/arte.py` | Genera sprites, fondos, interfaz y `theme.json` (requiere Pillow) | MIT |
| `theme.json` | Estados, fotogramas, velocidad, paleta, interfaz, fuentes y fondos | |

## Uso
- Escala siempre por múltiplos enteros y sin suavizado.
- Fondo: apila las capas 1 a 5 y anima la 6 encima. En pantallas que no sean 16:9, recorta por los lados o por el cielo, sin deformar.
- Para cambiar un dibujo, edita `generador/arte.py` y ejecuta `python3 generador/arte.py .` desde esta carpeta. No edites los PNG a mano.
- Conserva los archivos LICENSE y anota todo en `CREDITS.md`.
