"""Animación 3D de un recorrido de Steerline sobre un plano (herramienta de
desarrollo; no va en el complemento).

Dibuja el modelo 3D del vehículo recorriendo una calle armada con el plano,
en vista 3/4 desde arriba, con el estilo de `render_modelos_3d.py` (el
«Sombreado Gouraud + aristas» de OCS: normales por vértice, las luces fijas
a la cámara y, en negro, solo las aristas visibles de cada malla). Todo lo
del vehículo viene del JSON del ejemplo `demo_barrido` con `--3d`: las
mallas en la postura de cada cuadro y la huella que el motor calculó hasta
ese punto, que se dibuja transparente sobre el suelo.

La calle: la calzada es la zona del plano a la que llegan las líneas de las
capas `--calzada` (los ejes de las calles) sin cruzar ninguna otra línea del
plano, y queda a nivel del suelo; todo lo demás (soleras, veredas y lo que
queda fuera de la calzada) sube `--alto-vereda` metros, con su borde en
negro. Las demás líneas del plano se dibujan sobre esa superficie.

Requiere Python 3 con numpy y Pillow.

Uso:

    cargo run --release -p steerline_engine --example demo_barrido -- --3d recorrido.json ID INICIO DIRECCION PUNTO ...
    python tools/render_barrido_3d.py plano.dxf recorrido.json barrido-3d.gif --calzada CAPA --png final.png

Opciones:

    --calzada CAPA[,CAPA]     capas de los ejes de la calzada (obligatoria)
    --png final.png           además, el último cuadro como PNG
    --ancho 960 --alto 720    tamaño en píxeles
    --azimut 150              desde dónde se mira, en grados (como en
    --elevacion 30            render_modelos_3d.py: 0 mira desde +x)
    --margen 0.04             margen alrededor de la huella y del vehículo,
                              en fracción de la imagen
    --ventana x0,y0,x1,y1     la parte del plano que se encuadra (si no, la
                              huella con su margen); la animación lleva
                              solo los cuadros con el vehículo entero a la
                              vista
    --solo N                  solo el cuadro N (0 el primero, -1 el último),
                              como imagen en SALIDA: para elegir la vista
    --alto-vereda 0.15        metros que sube lo que no es calzada
    --celda 0.05              metros por celda del suelo
    --relleno 0.35            opacidad de la huella
    --cuadro 70               milisegundos por cuadro
    --pausa 3000              milisegundos del último cuadro
"""
import argparse
import json
import math
import os
import sys

import numpy as np
from PIL import Image, ImageDraw, ImageFilter

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import plano_dxf  # noqa: E402
from render_modelos_3d import camara, normal_de_cara, normales_por_vertice, sombra  # noqa: E402

SUPERMUESTREO = 2
# Colores suaves de la calle.
CALZADA = (168, 172, 178)
VEREDA = (226, 222, 212)
SOLERA = (206, 202, 194)
LINEA_PLANO = np.array([0.42, 0.42, 0.42])
TINTA = np.array([0.08, 0.08, 0.09])
# La huella, del color de su capa (`STEERLINE-CARROCERIA`, color 1).
HUELLA = np.array(plano_dxf.color_aci(1), dtype=float) / 255.0


class Camara:
    """Proyección paralela de `render_modelos_3d.camara`, encuadrada en los
    puntos `puntos` (n × 3) con `margen` (fracción de la imagen)."""

    def __init__(self, azimut, elevacion, ancho, alto, puntos, margen=0.0):
        self.derecha, self.abajo, self.ojo = camara(azimut, elevacion)
        self.W, self.H = ancho * SUPERMUESTREO, alto * SUPERMUESTREO
        px, py = puntos @ self.derecha, puntos @ self.abajo
        util = 1.0 - 2.0 * margen
        self.escala = min(self.W * util / (px.max() - px.min()), self.H * util / (py.max() - py.min()))
        self.centro = ((px.max() + px.min()) / 2, (py.max() + py.min()) / 2)

    def proyectar(self, p):
        return (
            self.W / 2 + (p @ self.derecha - self.centro[0]) * self.escala,
            self.H / 2 + (p @ self.abajo - self.centro[1]) * self.escala,
            p @ self.ojo,
        )

    def rayos(self):
        """Por píxel, sus coordenadas a lo largo de `derecha` y de `abajo`."""
        X, Y = np.meshgrid(np.arange(self.W) + 0.5, np.arange(self.H) + 0.5)
        return (X - self.W / 2) / self.escala + self.centro[0], (Y - self.H / 2) / self.escala + self.centro[1]

    def en_plano(self, a, b, z):
        """El punto de cada rayo (a, b) a la altura `z`, y su profundidad."""
        d = (z + b * -self.abajo[2]) / self.ojo[2]
        x = a * self.derecha[0] + b * self.abajo[0] + d * self.ojo[0]
        y = a * self.derecha[1] + b * self.abajo[1] + d * self.ojo[1]
        return x, y, d


class Suelo:
    """El suelo en celdas de `celda` m: la calzada (las zonas a las que llegan
    las líneas de `ejes` sin cruzar otra línea del plano) y lo elevado."""

    def __init__(self, plano, ejes, extension, celda):
        self.x0, self.y0, x1, self.y1 = extension
        self.celda = celda
        self.nx = int(math.ceil((x1 - self.x0) / celda))
        self.ny = int(math.ceil((self.y1 - self.y0) / celda))
        barrera = Image.new("L", (self.nx, self.ny), 0)
        dibujo = ImageDraw.Draw(barrera)
        semillas = []
        for l in plano.lineas:
            puntos = list(l.puntos) + ([l.puntos[0]] if l.cerrada else [])
            celdas = [self.a_celda(x, y) for x, y in puntos]
            if l.capa in ejes:
                for (x0, y0), (x1_, y1_) in zip(puntos, puntos[1:]):
                    n = max(1, int(math.hypot(x1_ - x0, y1_ - y0) / (4 * celda)))
                    semillas += [self.a_celda(x0 + (x1_ - x0) * k / n, y0 + (y1_ - y0) * k / n) for k in range(n + 1)]
            else:
                dibujo.line(celdas, fill=255, width=2)
        # Un eje que termina en una línea, o la pasa por poco, no siembra al
        # otro lado: no se siembra a menos de tres celdas de una línea.
        cerca = barrera.filter(ImageFilter.MaxFilter(7))
        for c, f in semillas:
            if 0 <= c < self.nx and 0 <= f < self.ny and cerca.getpixel((c, f)) == 0:
                if barrera.getpixel((c, f)) == 0:
                    ImageDraw.floodfill(barrera, (c, f), 128)
        self.calzada = np.array(barrera) == 128
        # La normal horizontal del borde de lo elevado, hacia la calzada.
        elevado = (~self.calzada).astype(float)
        for _ in range(2):
            elevado = (
                elevado
                + np.roll(elevado, 1, 0) + np.roll(elevado, -1, 0)
                + np.roll(elevado, 1, 1) + np.roll(elevado, -1, 1)
            ) / 5
        gy, gx = np.gradient(elevado)
        # Las filas crecen hacia el sur.
        largo = np.maximum(np.hypot(gx, gy), 1e-9)
        self.normal = (-gx / largo, gy / largo)

    def a_celda(self, x, y):
        return int((x - self.x0) / self.celda), int((self.y1 - y) / self.celda)

    def indices(self, x, y):
        c = np.floor((x - self.x0) / self.celda).astype(int)
        f = np.floor((self.y1 - y) / self.celda).astype(int)
        dentro = (c >= 0) & (c < self.nx) & (f >= 0) & (f < self.ny)
        return np.clip(f, 0, self.ny - 1), np.clip(c, 0, self.nx - 1), dentro

    def elevado(self, x, y):
        f, c, dentro = self.indices(x, y)
        return ~dentro | ~self.calzada[f, c]

    def mascara(self, anillos):
        """Las celdas dentro de `anillos` (exteriores seguidos de sus huecos)."""
        imagen = Image.new("L", (self.nx, self.ny), 0)
        dibujo = ImageDraw.Draw(imagen)
        for anillo in anillos:
            if len(anillo) < 3:
                continue
            area = sum(x0 * y1 - x1 * y0 for (x0, y0), (x1, y1) in zip(anillo, anillo[1:] + anillo[:1]))
            dibujo.polygon([self.a_celda(x, y) for x, y in anillo], fill=255 if area > 0 else 0)
        return np.array(imagen) > 0


def fondo(cam, suelo, alto_vereda):
    """El suelo visto por la cámara: color, profundidad, la celda que ve cada
    píxel y el tipo de superficie (0 calzada, 1 encima de lo elevado, 2 la
    cara de una solera)."""
    a, b = cam.rayos()
    x, y, d = cam.en_plano(a, b, alto_vereda)
    tipo = np.where(suelo.elevado(x, y), 1, -1)
    # Bajando por el rayo desde lo alto: la cara de una solera o la calzada.
    pasos = 6
    for j in range(1, pasos + 1):
        z = alto_vereda * (1 - j / pasos)
        xj, yj, dj = cam.en_plano(a, b, z)
        pega = (tipo < 0) & suelo.elevado(xj, yj) & (j < pasos)
        tipo[pega], x[pega], y[pega], d[pega] = 2, xj[pega], yj[pega], dj[pega]
        llega = (tipo < 0) & (j == pasos)
        tipo[llega], x[llega], y[llega], d[llega] = 0, xj[llega], yj[llega], dj[llega]
    tipo[tipo < 0] = 0
    f, c, _ = suelo.indices(x, y)
    arriba = np.array([[0.0, 0.0, 1.0]])
    color = np.zeros(tipo.shape + (3,))
    for t, rgb in ((0, CALZADA), (1, VEREDA)):
        color[tipo == t] = sombra(arriba, cam.ojo, rgb, cam.derecha, cam.abajo)[0]
    cara = tipo == 2
    if cara.any():
        nx, ny = suelo.normal[0][f[cara], c[cara]], suelo.normal[1][f[cara], c[cara]]
        normales = np.stack([nx, ny, np.zeros_like(nx)], axis=1)
        color[cara] = sombra(normales, cam.ojo, SOLERA, cam.derecha, cam.abajo)
    # Bordes en negro donde cambia la superficie.
    borde = np.zeros(tipo.shape, bool)
    borde[:, 1:] |= tipo[:, 1:] != tipo[:, :-1]
    borde[1:, :] |= tipo[1:, :] != tipo[:-1, :]
    color[borde] = TINTA
    return color, d, (f, c), tipo


def lineas_del_plano(cam, plano, suelo, ejes, alto_vereda):
    """Las líneas del plano (menos los ejes) sobre la superficie: tramos de
    pantalla (x0, y0, z0, x1, y1, z1)."""
    tramos = []
    for l in plano.lineas:
        if l.capa in ejes:
            continue
        puntos = list(l.puntos) + ([l.puntos[0]] if l.cerrada else [])
        for trazo in plano_dxf.trazos(puntos, False, plano.patron(l)):
            p = np.array(trazo, dtype=float)
            if len(p) < 2:
                continue
            z = np.where(suelo.elevado(p[:, 0], p[:, 1]), alto_vereda, 0.0)
            X, Y, Z = cam.proyectar(np.column_stack([p, z]))
            tramos += [(X[k], Y[k], Z[k], X[k + 1], Y[k + 1], Z[k + 1]) for k in range(len(p) - 1)]
    return np.array(tramos) if tramos else np.zeros((0, 6))


def pintar_tramos(color, hondura, tramos, tinta, holgura, grueso=2):
    """Los tramos de pantalla `tramos` en `tinta`, donde se ven (prueba de
    profundidad contra `hondura` con `holgura` m)."""
    if len(tramos) == 0:
        return
    H, W = hondura.shape
    s = tramos
    largo = np.hypot(s[:, 3] - s[:, 0], s[:, 4] - s[:, 1])
    pasos = np.maximum(np.ceil(largo * 1.5).astype(int), 1)
    cual = np.repeat(np.arange(len(s)), pasos + 1)
    inicio = np.repeat(np.cumsum(pasos + 1) - (pasos + 1), pasos + 1)
    tt = (np.arange(cual.size) - inicio) / np.repeat(pasos, pasos + 1)
    px = s[cual, 0] + (s[cual, 3] - s[cual, 0]) * tt
    py = s[cual, 1] + (s[cual, 4] - s[cual, 1]) * tt
    pz = s[cual, 2] + (s[cual, 5] - s[cual, 2]) * tt
    dentro = (px >= 0) & (px < W) & (py >= 0) & (py < H)
    xi, yi, pz = px[dentro].astype(int), py[dentro].astype(int), pz[dentro]
    visto = pz >= hondura[yi, xi] - holgura
    for dx in range(grueso):
        for dy in range(grueso):
            color[np.clip(yi[visto] + dy, 0, H - 1), np.clip(xi[visto] + dx, 0, W - 1)] = tinta


class Modelo:
    """Las mallas del vehículo (`model` del JSON): sus triángulos y las aristas
    que se dibujan (las visibles que no unen dos caras casi coplanares)."""

    def __init__(self, mallas, vertices):
        self.mallas = []
        cos1 = math.cos(math.radians(1.0))
        for m, v in zip(mallas, vertices):
            v = np.array(v, dtype=float)
            t = np.array(m["t"], dtype=int).reshape(-1, 3)
            normales = [normal_de_cara(v[cara]) for cara in m["f"]]
            vecinas = {}
            for i, cara in enumerate(m["f"]):
                for k in range(len(cara)):
                    a, b = cara[k], cara[(k + 1) % len(cara)]
                    vecinas.setdefault((min(a, b), max(a, b)), []).append(i)
            aristas = []
            for cara, bits in zip(m["f"], m["e"]):
                for k in range(len(cara)):
                    if not bits >> k & 1:
                        continue
                    i, j = cara[k], cara[(k + 1) % len(cara)]
                    duenas = vecinas[(min(i, j), max(i, j))]
                    if len(duenas) == 2:
                        na, nb = normales[duenas[0]], normales[duenas[1]]
                        if np.linalg.norm(na) > 0 and np.linalg.norm(nb) > 0 and abs(na @ nb) >= cos1:
                            continue
                    aristas.append((i, j))
            self.mallas.append((m["rgb"], t, np.array(aristas, dtype=int).reshape(-1, 2)))

    def dibujar(self, cam, color, hondura, vertices):
        tramos = []
        for (rgb, t, aristas), v in zip(self.mallas, vertices):
            v = np.array(v, dtype=float)
            if len(t) == 0:
                continue
            vn = normales_por_vertice(v, t)
            X, Y, Z = cam.proyectar(v)
            a, b, c = v[t[:, 0]], v[t[:, 1]], v[t[:, 2]]
            de_frente = (np.cross(b - a, c - a) @ cam.ojo) > 1e-12
            for tri in t[de_frente]:
                x0, x1, x2 = X[tri]
                y0, y1, y2 = Y[tri]
                area = (x1 - x0) * (y2 - y0) - (y1 - y0) * (x2 - x0)
                if abs(area) < 1e-9:
                    continue
                bx0 = max(int(math.floor(min(x0, x1, x2))), 0)
                by0 = max(int(math.floor(min(y0, y1, y2))), 0)
                bx1 = min(int(math.ceil(max(x0, x1, x2))) + 1, cam.W)
                by1 = min(int(math.ceil(max(y0, y1, y2))) + 1, cam.H)
                if bx1 <= bx0 or by1 <= by0:
                    continue
                gx, gy = np.meshgrid(np.arange(bx0, bx1) + 0.5, np.arange(by0, by1) + 0.5)
                w0 = ((x2 - x1) * (gy - y1) - (y2 - y1) * (gx - x1)) / area
                w1 = ((x0 - x2) * (gy - y2) - (y0 - y2) * (gx - x2)) / area
                w2 = 1.0 - w0 - w1
                dentro = (w0 >= -1e-6) & (w1 >= -1e-6) & (w2 >= -1e-6)
                if not dentro.any():
                    continue
                z = w0 * Z[tri[0]] + w1 * Z[tri[1]] + w2 * Z[tri[2]]
                sub = hondura[by0:by1, bx0:bx1]
                gana = dentro & (z > sub)
                if not gana.any():
                    continue
                sub[gana] = z[gana]
                n = w0[gana, None] * vn[tri[0]] + w1[gana, None] * vn[tri[1]] + w2[gana, None] * vn[tri[2]]
                n /= np.maximum(np.linalg.norm(n, axis=1), 1e-12)[:, None]
                color[by0:by1, bx0:bx1][gana] = sombra(n, cam.ojo, rgb, cam.derecha, cam.abajo)
            for i, j in aristas:
                tramos.append((X[i], Y[i], Z[i], X[j], Y[j], Z[j]))
        pintar_tramos(color, hondura, np.array(tramos).reshape(-1, 6), TINTA, 0.012)


def contorno_huella(cam, suelo, anillos, alto_vereda):
    tramos = []
    for anillo in anillos:
        p = np.array(anillo + anillo[:1], dtype=float)
        z = np.where(suelo.elevado(p[:, 0], p[:, 1]), alto_vereda, 0.0)
        X, Y, Z = cam.proyectar(np.column_stack([p, z]))
        tramos += [(X[k], Y[k], Z[k], X[k + 1], Y[k + 1], Z[k + 1]) for k in range(len(p) - 1)]
    return np.array(tramos).reshape(-1, 6)


def main():
    ap = argparse.ArgumentParser(description="Animación 3D de un recorrido de Steerline sobre un plano.")
    ap.add_argument("plano", help="plano DXF de texto")
    ap.add_argument("recorrido", help="JSON del ejemplo demo_barrido, con --3d")
    ap.add_argument("salida", help="GIF animado")
    ap.add_argument("--calzada", required=True)
    ap.add_argument("--png", default="")
    ap.add_argument("--ancho", type=int, default=960)
    ap.add_argument("--alto", type=int, default=720)
    ap.add_argument("--azimut", type=float, default=150.0)
    ap.add_argument("--elevacion", type=float, default=30.0)
    ap.add_argument("--margen", type=float, default=0.04)
    ap.add_argument("--ventana", default="")
    ap.add_argument("--solo", type=int, default=None)
    ap.add_argument("--alto-vereda", type=float, default=0.15)
    ap.add_argument("--celda", type=float, default=0.05)
    ap.add_argument("--relleno", type=float, default=0.35)
    ap.add_argument("--cuadro", type=int, default=70)
    ap.add_argument("--pausa", type=int, default=3000)
    a = ap.parse_args()
    ejes = set(a.calzada.split(","))
    plano = plano_dxf.leer(a.plano)
    with open(a.recorrido, encoding="utf-8") as f:
        datos = json.load(f)
    if "model" not in datos:
        raise SystemExit(f"{a.recorrido} no trae las mallas: genérelo con demo_barrido --3d")
    if a.ventana:
        # La ventana, del suelo a lo alto del vehículo.
        x0, y0, x1, y1 = (float(v) for v in a.ventana.split(","))
        alto_vehiculo = max(p[2] for malla in datos["frames"][0]["mesh_v"] for p in malla)
        puntos = np.array([[x, y, z] for x in (x0, x1) for y in (y0, y1) for z in (0.0, alto_vehiculo)])
        cam = Camara(a.azimut, a.elevacion, a.ancho, a.alto, puntos)
    else:
        # La huella entera y el vehículo en todo el recorrido, con su margen.
        huella = [[x, y, 0.0] for anillo in datos["body"] for x, y in anillo]
        vehiculo = [p for c in datos["frames"] for m in c["mesh_v"] for p in m[::3]]
        cam = Camara(a.azimut, a.elevacion, a.ancho, a.alto, np.array(huella + vehiculo, dtype=float), a.margen)
    # El suelo que se ve: las esquinas de la imagen sobre el plano.
    aa, bb = cam.rayos()
    esquinas = [cam.en_plano(aa[i, j], bb[i, j], z) for i in (0, -1) for j in (0, -1) for z in (0.0, a.alto_vereda)]
    extension = (
        min(e[0] for e in esquinas) - 1.0,
        min(e[1] for e in esquinas) - 1.0,
        max(e[0] for e in esquinas) + 1.0,
        max(e[1] for e in esquinas) + 1.0,
    )
    suelo = Suelo(plano, ejes, extension, a.celda)
    base, hondura_base, (fila, col), tipo = fondo(cam, suelo, a.alto_vereda)
    lineas = lineas_del_plano(cam, plano, suelo, ejes, a.alto_vereda)
    pintar_tramos(base, hondura_base, lineas, LINEA_PLANO, 0.05, grueso=1)
    modelo = Modelo(datos["model"], datos["frames"][0]["mesh_v"])
    def a_la_vista(c):
        v = np.concatenate([np.array(m, dtype=float) for m in c["mesh_v"] if m])
        X, Y, _ = cam.proyectar(v)
        return X.min() >= 0 and Y.min() >= 0 and X.max() < cam.W and Y.max() < cam.H

    cuadros = []
    if a.solo is not None:
        elegidos = [datos["frames"][a.solo]]
    elif a.ventana:
        # Con una ventana, solo los cuadros con el vehículo entero a la vista.
        elegidos = [c for c in datos["frames"] if a_la_vista(c)]
        if not elegidos:
            raise SystemExit("el vehículo no queda entero a la vista en ningún cuadro")
    else:
        elegidos = datos["frames"]
    for n, c in enumerate(elegidos):
        color = base.copy()
        hondura = hondura_base.copy()
        huella = suelo.mascara(c["body"])[fila, col] & (tipo != 2)
        color[huella] = color[huella] * (1 - a.relleno) + HUELLA * a.relleno
        pintar_tramos(color, hondura, contorno_huella(cam, suelo, c["body"], a.alto_vereda), HUELLA, 0.05)
        modelo.dibujar(cam, color, hondura, c["mesh_v"])
        imagen = Image.fromarray((np.clip(color, 0, 1) * 255).astype(np.uint8))
        cuadros.append(imagen.resize((a.ancho, a.alto), Image.LANCZOS))
        print(f"\rcuadro {n + 1} de {len(elegidos)}", end="", file=sys.stderr)
    print(file=sys.stderr)
    if a.solo is not None:
        cuadros[0].save(a.salida)
        return
    # Una paleta para todos los cuadros, de una muestra de ellos, sin tramado.
    muestra = Image.new("RGB", (a.ancho, a.alto * 3))
    for k, i in enumerate((0, len(cuadros) // 2, -1)):
        muestra.paste(cuadros[i], (0, k * a.alto))
    paleta = muestra.quantize(colors=256, method=Image.Quantize.MEDIANCUT, dither=Image.Dither.NONE)
    indexados = [c.quantize(palette=paleta, dither=Image.Dither.NONE) for c in cuadros]
    duraciones = [a.cuadro] * (len(indexados) - 1) + [a.pausa]
    indexados[0].save(
        a.salida, save_all=True, append_images=indexados[1:], duration=duraciones, loop=0, optimize=True, disposal=1
    )
    if a.png:
        cuadros[-1].save(a.png)
    print(
        f"{a.salida}: {len(cuadros)} cuadros (de {elegidos[0]['s']:.1f} a {elegidos[-1]['s']:.1f} m del "
        f"recorrido), {os.path.getsize(a.salida) / 1e6:.2f} MB"
    )


if __name__ == "__main__":
    main()
