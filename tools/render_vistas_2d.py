"""Imágenes de revisión de las vistas 2D de Steerline (herramienta de
desarrollo; no va en el complemento).

Dibuja el JSON que escribe el ejemplo `dump_views_2d`: la planta alineada,
con el frente a la izquierda y el costado izquierdo abajo, como en la ficha
del vehículo, y la vista lateral del costado izquierdo, con el frente a la
izquierda. En la planta, la carrocería va en trazo grueso, los detalles en
trazo fino y las ruedas en azul; el contorno de cálculo de cada unidad, en
rojo discontinuo, y en rojo los puntos que salen de él. En la vista
lateral, el suelo, el alto publicado (azul discontinuo) y los trazos, con
los arcos de cada bulge.

Requiere Python 3 con Pillow.

Uso:

    cargo build -p steerline_engine --example dump_views_2d
    target/debug/examples/dump_views_2d vistas.json ID
    python tools/render_vistas_2d.py vistas.json vistas.png --id ID [opciones]

Opciones:

    --view ambas      planta, perfil o ambas (la planta arriba)
    --w 1600          ancho de la imagen en píxeles
    --zoom x0,x1      solo el tramo entre esas fracciones del largo (x desde
                      el frente), a mayor escala
    --title "texto"   título (por omisión, el nombre del vehículo y la vista)
"""
import argparse
import json
import math

from PIL import Image, ImageDraw, ImageFont

FONDO = (255, 255, 255)
SUPERMUESTREO = 3
MARGEN = 40
TITULO = 44

TINTA = {
    "body": ((20, 22, 26), 2.0),
    "detail": ((70, 74, 80), 1.1),
    "tyre": ((40, 78, 128), 1.3),
}
CONTORNO = (214, 92, 92)
FUERA = (220, 30, 30)
SUELO = (150, 154, 160)
ALTO = (70, 120, 200)


def fuente(tamano):
    for nombre in ("arial.ttf", "DejaVuSans.ttf"):
        try:
            return ImageFont.truetype(nombre, tamano)
        except OSError:
            pass
    return ImageFont.load_default()


def arco(p0, p1, bulge, pasos_por_vuelta=144):
    """Puntos del tramo de `p0` a `p1` con su bulge (tan del ángulo / 4,
    + antihorario), sin `p0`."""
    if abs(bulge) < 1e-9:
        return [p1]
    (x0, y0), (x1, y1) = p0, p1
    cuerda = math.hypot(x1 - x0, y1 - y0)
    if cuerda < 1e-12:
        return [p1]
    theta = 4.0 * math.atan(bulge)
    ux, uy = (x1 - x0) / cuerda, (y1 - y0) / cuerda
    nx, ny = -uy, ux
    d = (cuerda / 2.0) / math.tan(theta / 2.0)
    cx, cy = (x0 + x1) / 2.0 + nx * d, (y0 + y1) / 2.0 + ny * d
    r = math.hypot(x0 - cx, y0 - cy)
    a0 = math.atan2(y0 - cy, x0 - cx)
    n = max(2, int(math.ceil(abs(theta) / math.tau * pasos_por_vuelta)))
    puntos = [
        (cx + r * math.cos(a0 + theta * k / n), cy + r * math.sin(a0 + theta * k / n))
        for k in range(1, n)
    ]
    puntos.append(p1)
    return puntos


def polilinea(vertices, cerrada):
    """Puntos de una polilínea `(x, y, bulge)` con sus arcos."""
    if not vertices:
        return []
    puntos = [(vertices[0][0], vertices[0][1])]
    tramos = len(vertices) if cerrada else len(vertices) - 1
    for i in range(tramos):
        x, y, b = vertices[i]
        nx, ny, _ = vertices[(i + 1) % len(vertices)]
        puntos.extend(arco((x, y), (nx, ny), b))
    return puntos


def discontinua(draw, a, b, color, ancho, raya, hueco):
    largo = math.hypot(b[0] - a[0], b[1] - a[1])
    if largo < 1e-9:
        return
    ux, uy = (b[0] - a[0]) / largo, (b[1] - a[1]) / largo
    t = 0.0
    while t < largo:
        t1 = min(t + raya, largo)
        draw.line(
            [(a[0] + ux * t, a[1] + uy * t), (a[0] + ux * t1, a[1] + uy * t1)],
            fill=color,
            width=ancho,
        )
        t = t1 + hueco


def trazo(draw, puntos, color, ancho):
    if len(puntos) < 2:
        return
    draw.line(puntos, fill=color, width=max(1, round(ancho)), joint="curve")
    r = ancho / 2.0
    for x, y in (puntos[0], puntos[-1]):
        draw.ellipse([x - r, y - r, x + r, y + r], fill=color)


def dentro(poligono, p, tol=1e-6):
    """Si `p` cae en el polígono o en su borde. El contorno escalonado de una
    planta de rectángulos no es convexo."""
    x, y = p
    adentro = False
    for i, (ax, ay) in enumerate(poligono):
        bx, by = poligono[(i + 1) % len(poligono)]
        dx, dy = bx - ax, by - ay
        t = ((x - ax) * dx + (y - ay) * dy) / max(dx * dx + dy * dy, 1e-12)
        t = min(max(t, 0.0), 1.0)
        if math.hypot(x - ax - t * dx, y - ay - t * dy) <= tol:
            return True
        if (ay > y) != (by > y) and x < ax + (y - ay) * dx / dy:
            adentro = not adentro
    return adentro


def encuadre(vehiculo, zoom):
    largo = vehiculo["side"]["length"]
    x0, x1 = (0.0, largo) if zoom is None else (zoom[0] * largo, zoom[1] * largo)
    return x0, x1


def dibujar_planta(draw, vehiculo, caja, x0, x1):
    """La planta en el recuadro `caja` (px), con el tramo x0..x1 del largo."""
    plan = vehiculo["plan"]
    semiancho = max(
        abs(y) for f in plan["footprints"] for _, y in f
    )
    semiancho = max(
        [semiancho] + [abs(y) for p in plan["paths"] for _, y in p["points"]]
    )
    izq, arriba, der, abajo = caja
    s = min((der - izq) / (x1 - x0), (abajo - arriba) / (2.0 * semiancho))
    medio = (arriba + abajo) / 2.0

    def px(p):
        return (izq + (-p[0] - x0) * s, medio + p[1] * s)

    eje_a, eje_b = px((-x0, 0.0)), px((-x1, 0.0))
    discontinua(draw, eje_a, eje_b, SUELO, SUPERMUESTREO, 12 * SUPERMUESTREO, 8 * SUPERMUESTREO)
    for f in plan["footprints"]:
        pts = [px(p) for p in f]
        for i in range(len(pts)):
            discontinua(
                draw,
                pts[i],
                pts[(i + 1) % len(pts)],
                CONTORNO,
                SUPERMUESTREO,
                9 * SUPERMUESTREO,
                6 * SUPERMUESTREO,
            )
    fuera = []
    for papel in ("tyre", "detail", "body"):
        color, ancho = TINTA[papel]
        for p in plan["paths"]:
            if p["role"] != papel:
                continue
            pts = [px(q) for q in p["points"]]
            if p["closed"]:
                pts.append(pts[0])
            trazo(draw, pts, color, ancho * SUPERMUESTREO)
            fuera.extend(
                q
                for q in p["points"]
                if not any(dentro(f, q) for f in plan["footprints"])
            )
    for q in fuera:
        x, y = px(q)
        r = 4 * SUPERMUESTREO
        draw.ellipse([x - r, y - r, x + r, y + r], outline=FUERA, width=SUPERMUESTREO)
    return len(fuera)


def dibujar_perfil(draw, vehiculo, caja, x0, x1):
    """La vista lateral en el recuadro `caja` (px), tramo x0..x1."""
    side = vehiculo["side"]
    publicado = max(h for h in vehiculo["heights"] if h is not None)
    alto = max(side["height"], publicado)
    izq, arriba, der, abajo = caja
    s = min((der - izq) / (x1 - x0), (abajo - arriba) / alto)

    def px(p):
        return (izq + (p[0] - x0) * s, abajo - p[1] * s)

    draw.line([px((x0, 0.0)), px((x1, 0.0))], fill=SUELO, width=SUPERMUESTREO)
    discontinua(
        draw,
        px((x0, publicado)),
        px((x1, publicado)),
        ALTO,
        SUPERMUESTREO,
        10 * SUPERMUESTREO,
        7 * SUPERMUESTREO,
    )
    for x in side["axles"]:
        a, b = px((x, -0.08)), px((x, 0.0))
        draw.line([a, b], fill=ALTO, width=SUPERMUESTREO)
    color = TINTA["body"][0]
    # El contorno se repasa más grueso sobre los trazos, como en la vista de
    # la biblioteca. Un volcado antiguo da, en su lugar, cuántos de los
    # primeros trazos lo son.
    contorno = side.get("outline", 1)
    if isinstance(contorno, list):
        repaso, contorno = contorno, 0
    else:
        repaso = []
    for k, st in enumerate(side["strokes"]):
        if st["kind"] == "circle":
            cx, cy = st["center"]
            r = st["radius"]
            pts = [
                px((cx + r * math.cos(a * math.tau / 144), cy + r * math.sin(a * math.tau / 144)))
                for a in range(145)
            ]
            # Como en la vista de la biblioteca: el neumático, apoyado en el
            # suelo, con la tinta de la carrocería; la llanta y el cubo, finos.
            if abs(r - cy) < 1e-6:
                trazo(draw, pts, color, 1.3 * SUPERMUESTREO)
            else:
                trazo(draw, pts, TINTA["detail"][0], 0.95 * SUPERMUESTREO)
            continue
        pts = [px(p) for p in polilinea(st["vertices"], st["closed"])]
        ancho = 1.9 if k < contorno else (1.2 if st["closed"] else 1.05)
        trazo(draw, pts, color, ancho * SUPERMUESTREO)
    for st in repaso:
        if st["kind"] == "path":
            pts = [px(p) for p in polilinea(st["vertices"], st["closed"])]
            trazo(draw, pts, color, 1.9 * SUPERMUESTREO)


def main():
    ap = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    ap.add_argument("json")
    ap.add_argument("png")
    ap.add_argument("--id", required=True)
    ap.add_argument("--view", default="ambas", choices=["planta", "perfil", "ambas"])
    ap.add_argument("--w", type=int, default=1600)
    ap.add_argument("--zoom", default=None)
    ap.add_argument("--title", default=None)
    a = ap.parse_args()

    with open(a.json, encoding="utf-8") as f:
        vehiculos = json.load(f)
    vehiculo = next(v for v in vehiculos if v["id"] == a.id)
    zoom = None if a.zoom is None else [float(t) for t in a.zoom.split(",")]
    x0, x1 = encuadre(vehiculo, zoom)

    ancho_util = a.w - 2 * MARGEN
    escala = ancho_util / (x1 - x0)
    semiancho = max(abs(y) for f in vehiculo["plan"]["footprints"] for _, y in f)
    publicado = max(h for h in vehiculo["heights"] if h is not None)
    alto_planta = int(2 * semiancho * escala) + 2 if a.view != "perfil" else 0
    alto_perfil = (
        int(max(vehiculo["side"]["height"], publicado) * escala) + 2
        if a.view != "planta"
        else 0
    )
    separacion = MARGEN if a.view == "ambas" else 0
    alto = TITULO + MARGEN + alto_planta + separacion + alto_perfil + MARGEN

    S = SUPERMUESTREO
    img = Image.new("RGB", (a.w * S, alto * S), FONDO)
    draw = ImageDraw.Draw(img)
    fuera = None
    y = (TITULO + MARGEN) * S
    if a.view != "perfil":
        caja = (MARGEN * S, y, (a.w - MARGEN) * S, y + alto_planta * S)
        fuera = dibujar_planta(draw, vehiculo, caja, x0, x1)
        y += (alto_planta + separacion) * S
    if a.view != "planta":
        caja = (MARGEN * S, y, (a.w - MARGEN) * S, y + alto_perfil * S)
        dibujar_perfil(draw, vehiculo, caja, x0, x1)
    img = img.resize((a.w, alto), Image.LANCZOS)

    titulo = a.title
    if titulo is None:
        partes = [vehiculo["name"]]
        if a.view != "perfil":
            n = {r: sum(1 for p in vehiculo["plan"]["paths"] if p["role"] == r) for r in TINTA}
            partes.append(
                f"planta: {n['body']} carrocería, {n['detail']} detalles, {n['tyre']} ruedas"
                + (f", {fuera} puntos fuera del contorno" if fuera else "")
            )
        if a.view != "planta":
            partes.append(
                f"perfil: {len(vehiculo['side']['strokes'])} trazos, alto "
                f"{vehiculo['side']['height']:.3f} m (publicado {publicado:.3f} m)"
            )
        titulo = "  |  ".join(partes)
    ImageDraw.Draw(img).text((14, 12), titulo, fill=(30, 30, 30), font=fuente(18))
    img.save(a.png)
    print(a.png)


if __name__ == "__main__":
    main()
