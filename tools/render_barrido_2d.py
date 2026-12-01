"""Animación 2D de un recorrido de Steerline sobre un plano (herramienta de
desarrollo; no va en el complemento).

Dibuja las líneas de un plano DXF con el color y el tipo de línea de su capa,
sobre el fondo oscuro del lienzo de OCS, y encima lo que calculó el motor
para el recorrido (el JSON del ejemplo `demo_barrido`), con los colores de
las capas de Steerline: la huella (`STEERLINE-CARROCERIA`, color 1) con un
relleno transparente, como el que da el Estilo; las trazas de las ruedas
(`STEERLINE-RUEDAS`, color 3); el recorrido del centro del eje delantero
(`STEERLINE-RECORRIDO`, color 7) y la planta del vehículo
(`STEERLINE-VEHICULO`, color 8). Cada cuadro muestra la huella que el motor
calculó hasta ese punto, el vehículo en su postura y las siluetas que deja
el complemento al inicio y en los clics ya pasados. El último cuadro es lo
que queda dibujado al terminar, con la huella exacta del recorrido entero.

Nada se dibuja a mano: cada contorno, traza y huella viene del JSON.

Requiere Python 3 con Pillow.

Uso:

    cargo run --release -p steerline_engine --example demo_barrido -- recorrido.json ID INICIO DIRECCION PUNTO ...
    python tools/render_barrido_2d.py plano.dxf recorrido.json barrido.gif --png final.png

Opciones:

    --png final.png           además, el último cuadro como PNG
    --ancho 960 --alto 720    tamaño en píxeles
    --margen 6                metros alrededor de la huella
    --ventana x0,y0,x1,y1     la parte del plano que se ve (si no, la huella
                              con su margen), en las unidades del plano
    --cuadro 70               milisegundos por cuadro
    --pausa 3000              milisegundos del último cuadro
    --relleno 0.25            opacidad del relleno de la huella (0: sin relleno)
"""
import argparse
import json
import os
import sys

from PIL import Image, ImageDraw

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import plano_dxf  # noqa: E402

# El lienzo del espacio modelo de OCS.
FONDO = (33, 40, 48)
# Las capas de Steerline y su color ACI (los de `draw::LAYERS`).
RECORRIDO = plano_dxf.color_aci(7)
CARROCERIA = plano_dxf.color_aci(1)
RUEDAS = plano_dxf.color_aci(3)
VEHICULO = plano_dxf.color_aci(8)
SUPERMUESTREO = 3
# Grosor de las líneas, en píxeles de la imagen final.
GROSOR_PLANO = 1.0
GROSOR_STEERLINE = 1.6


class Vista:
    """Del plano (metros, y hacia arriba) a la imagen supermuestreada."""

    def __init__(self, ventana, ancho, alto):
        x0, y0, x1, y1 = ventana
        self.escala = min(ancho / (x1 - x0), alto / (y1 - y0)) * SUPERMUESTREO
        cx, cy = (x0 + x1) / 2, (y0 + y1) / 2
        self.origen = (
            ancho * SUPERMUESTREO / 2 - cx * self.escala,
            alto * SUPERMUESTREO / 2 + cy * self.escala,
        )

    def __call__(self, puntos):
        ox, oy = self.origen
        return [(ox + x * self.escala, oy - y * self.escala) for x, y in puntos]


def ancho_linea(px):
    return max(1, round(px * SUPERMUESTREO))


def linea(dibujo, puntos, color, grosor, cerrada=False):
    if len(puntos) < 2:
        return
    if cerrada:
        puntos = list(puntos) + [puntos[0]]
    dibujo.line(puntos, fill=color, width=ancho_linea(grosor), joint="curve")


def area(anillo):
    return 0.5 * sum(x0 * y1 - x1 * y0 for (x0, y0), (x1, y1) in zip(anillo, anillo[1:] + anillo[:1]))


def rellenar(imagen, vista, anillos, color, opacidad):
    """La huella `anillos` (exteriores antihorarios, seguidos de sus huecos)
    sobre `imagen`, con `opacidad`."""
    if opacidad <= 0 or not anillos:
        return
    mascara = Image.new("L", imagen.size, 0)
    dibujo = ImageDraw.Draw(mascara)
    for anillo in anillos:
        if len(anillo) < 3:
            continue
        puntos = [tuple(p) for p in anillo]
        dibujo.polygon(vista(puntos), fill=255 if area(puntos) > 0 else 0)
    capa = Image.new("RGB", imagen.size, color)
    imagen.paste(capa, (0, 0), mascara.point(lambda v: int(v * opacidad)))


def tramo_hasta(puntos, s):
    """Los puntos `[x, y, s]` del recorrido hasta `s`, con el punto exacto."""
    salida = []
    for k, (x, y, si) in enumerate(puntos):
        if si <= s:
            salida.append((x, y))
            continue
        if k > 0:
            xa, ya, sa = puntos[k - 1]
            t = (s - sa) / (si - sa) if si > sa else 0.0
            salida.append((xa + (x - xa) * t, ya + (y - ya) * t))
        break
    return salida


def ventana_de(datos, margen, ancho, alto):
    xs = [p[0] for anillo in datos["body"] for p in anillo] + [p[0] for p in datos["path"]]
    ys = [p[1] for anillo in datos["body"] for p in anillo] + [p[1] for p in datos["path"]]
    x0, y0, x1, y1 = min(xs) - margen, min(ys) - margen, max(xs) + margen, max(ys) + margen
    # Se agranda el lado corto hasta la proporción de la imagen.
    if (x1 - x0) / (y1 - y0) < ancho / alto:
        falta = (y1 - y0) * ancho / alto - (x1 - x0)
        x0, x1 = x0 - falta / 2, x1 + falta / 2
    else:
        falta = (x1 - x0) * alto / ancho - (y1 - y0)
        y0, y1 = y0 - falta / 2, y1 + falta / 2
    return x0, y0, x1, y1


def fondo_plano(plano, vista, ancho, alto):
    imagen = Image.new("RGB", (ancho * SUPERMUESTREO, alto * SUPERMUESTREO), FONDO)
    dibujo = ImageDraw.Draw(imagen)
    for l in plano.lineas:
        color = plano.color(l)
        for trazo in plano_dxf.trazos(l.puntos, l.cerrada, plano.patron(l)):
            if len(trazo) >= 2:
                linea(dibujo, vista(trazo), color, GROSOR_PLANO)
    return imagen


def planta(dibujo, vista, caminos, color):
    for camino in caminos:
        linea(dibujo, vista([tuple(p) for p in camino["points"]]), color, GROSOR_STEERLINE, camino["closed"])


def cuadro(base, vista, datos, s, k, huella, unidades_planta, opacidad, final=False):
    imagen = base.copy()
    rellenar(imagen, vista, huella, CARROCERIA, opacidad)
    dibujo = ImageDraw.Draw(imagen)
    for anillo in huella:
        linea(dibujo, vista([tuple(p) for p in anillo]), CARROCERIA, GROSOR_STEERLINE, cerrada=True)
    for traza in datos["wheels"]:
        linea(dibujo, vista([tuple(p) for p in traza[: k + 1]]), RUEDAS, GROSOR_STEERLINE)
    linea(dibujo, vista(tramo_hasta(datos["path"], s)), RECORRIDO, GROSOR_STEERLINE)
    for silueta in datos["silhouettes"]:
        if final or silueta["s"] <= s + 1e-6:
            planta(dibujo, vista, silueta["plan"], VEHICULO)
    if not final:
        planta(dibujo, vista, unidades_planta, VEHICULO)
    return imagen.resize((base.width // SUPERMUESTREO, base.height // SUPERMUESTREO), Image.LANCZOS)


def paleta(colores, fondos, niveles=10):
    """La paleta de los cuadros: cada color de línea mezclado con cada fondo
    en `niveles` pasos (los bordes suavizados), con los colores exactos."""
    tabla = []
    for fondo in fondos:
        tabla.append(tuple(fondo))
        for color in colores:
            for k in range(1, niveles + 1):
                t = k / niveles
                tabla.append(tuple(round(f + (c - f) * t) for f, c in zip(fondo, color)))
    tabla = list(dict.fromkeys(tabla))[:256]
    imagen = Image.new("P", (1, 1))
    imagen.putpalette([v for c in tabla for v in c] + [0] * (768 - 3 * len(tabla)))
    return imagen


def guardar_gif(cuadros, ruta, duracion, pausa, colores, fondos):
    # Una paleta para todos los cuadros, sin tramado: así cada cuadro cambia
    # solo donde cambia el dibujo y el GIF guarda solo eso.
    tabla = paleta(colores, fondos)
    indexados = [c.quantize(palette=tabla, dither=Image.Dither.NONE) for c in cuadros]
    duraciones = [duracion] * (len(indexados) - 1) + [pausa]
    indexados[0].save(
        ruta,
        save_all=True,
        append_images=indexados[1:],
        duration=duraciones,
        loop=0,
        optimize=True,
        disposal=1,
    )


def main():
    ap = argparse.ArgumentParser(description="Animación 2D de un recorrido de Steerline sobre un plano.")
    ap.add_argument("plano", help="plano DXF de texto")
    ap.add_argument("recorrido", help="JSON del ejemplo demo_barrido")
    ap.add_argument("salida", help="GIF animado")
    ap.add_argument("--png", default="")
    ap.add_argument("--ancho", type=int, default=960)
    ap.add_argument("--alto", type=int, default=720)
    ap.add_argument("--margen", type=float, default=6.0)
    ap.add_argument("--ventana", default="")
    ap.add_argument("--cuadro", type=int, default=70)
    ap.add_argument("--pausa", type=int, default=3000)
    ap.add_argument("--relleno", type=float, default=0.25)
    a = ap.parse_args()
    plano = plano_dxf.leer(a.plano)
    with open(a.recorrido, encoding="utf-8") as f:
        datos = json.load(f)
    if a.ventana:
        ventana = tuple(float(v) for v in a.ventana.split(","))
    else:
        ventana = ventana_de(datos, a.margen, a.ancho, a.alto)
    vista = Vista(ventana, a.ancho, a.alto)
    base = fondo_plano(plano, vista, a.ancho, a.alto)
    cuadros = []
    for c in datos["frames"]:
        cuadros.append(cuadro(base, vista, datos, c["s"], c["k"], c["body"], c["plan"], a.relleno))
    # Lo que queda dibujado: la huella exacta del recorrido entero.
    ultimo = len(datos["wheels"][0]) - 1 if datos["wheels"] else 0
    final = cuadro(base, vista, datos, datos["travel"] + 1.0, ultimo, datos["body"], [], a.relleno, final=True)
    cuadros.append(final)
    colores = {plano.color(l) for l in plano.lineas} | {RECORRIDO, CARROCERIA, RUEDAS, VEHICULO}
    relleno = tuple(round(f + (c - f) * a.relleno) for f, c in zip(FONDO, CARROCERIA))
    guardar_gif(cuadros, a.salida, a.cuadro, a.pausa, sorted(colores), [FONDO, relleno])
    if a.png:
        final.save(a.png)
    tamano = os.path.getsize(a.salida)
    print(f"{a.salida}: {len(cuadros)} cuadros, {tamano / 1e6:.2f} MB")


if __name__ == "__main__":
    main()
