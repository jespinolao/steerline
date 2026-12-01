"""Imágenes de revisión de los modelos 3D de Steerline (herramienta de
desarrollo; no va en el complemento).

Dibuja el JSON que escribe el ejemplo `dump_models_3d` como lo muestra OCS en
el estilo visual «Sombreado Gouraud + aristas»: normales por vértice
promediadas entre las caras que comparten el vértice (ponderadas por área),
interpoladas en cada píxel, con las dos luces fijas a la cámara de OCS y un
ambiente; encima, en negro, solo las aristas visibles del POLYFACE (las que
comparten dos caras casi coplanares, a menos de 1 grado, no se dibujan,
como en OCS). Con `--wire`, solo las aristas (estilo alámbrico).

Requiere Python 3 con numpy y Pillow.

Uso:

    cargo build -p steerline_engine --example dump_models_3d
    target/debug/examples/dump_models_3d [--specs CARPETA] modelo.json ID
    python tools/render_modelos_3d.py modelo.json modelo.png --id ID [opciones]

Opciones:

    --views side,34front,34rear   vistas: side, front, rear, 34front, 34rear,
                                  top y, del costado derecho, sider, 34frontr
                                  y 34rearr (la primera arriba, a todo el
                                  ancho; las demás debajo)
    --wire                        solo las aristas visibles
    --w 1600                      ancho de la imagen en píxeles
    --title "texto"               título (por omisión, el nombre del vehículo,
                                  sus vértices y sus mallas)
    --zoom x0,x1,z0,z1            acercamiento a un recuadro en fracciones del
                                  largo (x desde el frente) y de la altura (z
                                  desde el suelo), como en las fichas de
                                  forma: la primera vista de --views,
                                  sombreada arriba y alámbrica abajo

Ejemplo: las líneas del parachoques delantero, de lado:

    python tools/render_modelos_3d.py modelo.json zoom.png --id ID --zoom 0,0.3,0,0.6
"""
import argparse
import json
import math

import numpy as np
from PIL import Image, ImageDraw, ImageFont

FONDO = (236, 238, 240)
SUPERMUESTREO = 2

# Vistas: (azimut, elevación) en grados. De lado se ve el costado izquierdo
# con el frente a la izquierda.
VISTAS = {
    "side": (90.0, 0.0),
    "front": (0.0, 3.0),
    "rear": (180.0, 3.0),
    "34front": (38.0, 12.0),
    "34rear": (142.0, 12.0),
    "top": (90.0, 89.0),
    # El costado derecho (puertas de un bus, puerta corrediza de un furgón).
    "sider": (-90.0, 0.0),
    "34frontr": (-38.0, 12.0),
    "34rearr": (-142.0, 12.0),
}


def camara(azimut, elevacion):
    s, c = math.sin(math.radians(azimut)), math.cos(math.radians(azimut))
    arriba, horizontal = math.sin(math.radians(elevacion)), math.cos(math.radians(elevacion))
    derecha = np.array([-s, c, 0.0])
    abajo = np.array([arriba * c, arriba * s, -horizontal])
    ojo = np.array([horizontal * c, horizontal * s, arriba])
    return derecha, abajo, ojo


def normales_por_vertice(v, t):
    a, b, c = v[t[:, 0]], v[t[:, 1]], v[t[:, 2]]
    n = np.cross(b - a, c - a)
    vn = np.zeros_like(v)
    for k in range(3):
        np.add.at(vn, t[:, k], n)
    largo = np.linalg.norm(vn, axis=1)
    largo[largo < 1e-15] = 1.0
    return vn / largo[:, None]


def sombra(normal, ojo, rgb, derecha, abajo):
    """Luces de OCS: una principal (0,55) arriba a la derecha y una de
    relleno (0,4) a la izquierda, fijas a la cámara, sobre un ambiente de 0,3."""
    arriba = -abajo
    principal = 0.5 * derecha + 0.8 * arriba + 0.6 * ojo
    principal /= np.linalg.norm(principal)
    relleno = -0.7 * derecha + 0.3 * arriba + 0.4 * ojo
    relleno /= np.linalg.norm(relleno)
    difusa = np.clip(normal @ principal, 0, None) * 0.55 + np.clip(normal @ relleno, 0, None) * 0.4
    base = np.array(rgb, dtype=float) / 255.0
    return np.clip(base[None, :] * (0.3 + difusa[:, None]), 0, 1)


def normal_de_cara(p):
    q = np.roll(p, -1, axis=0)
    n = np.array([
        np.sum((p[:, 1] - q[:, 1]) * (p[:, 2] + q[:, 2])),
        np.sum((p[:, 2] - q[:, 2]) * (p[:, 0] + q[:, 0])),
        np.sum((p[:, 0] - q[:, 0]) * (p[:, 1] + q[:, 1])),
    ])
    largo = np.linalg.norm(n)
    return n / largo if largo > 1e-15 else n


def dibujar(vehiculo, w, h, azimut, elevacion, alambre=False, margen=12, recuadro=None):
    """Imagen de `w` × `h`. `recuadro` ((x0, x1), (z0, z1)) en metros encuadra
    solo esa parte (se dibuja todo el modelo)."""
    derecha, abajo, ojo = camara(azimut, elevacion)
    W, H = w * SUPERMUESTREO, h * SUPERMUESTREO
    mallas = []
    todos = []
    for m in vehiculo["meshes"]:
        v = np.array(m["v"], dtype=float)
        t = np.array(m["t"], dtype=int).reshape(-1, 3)
        if len(t) == 0:
            continue
        mallas.append((m, v, t))
        todos.append(v)
    todos = np.concatenate(todos)
    if recuadro is not None:
        (x0, x1), (z0, z1) = recuadro
        dentro = (todos[:, 0] >= x0) & (todos[:, 0] <= x1) & (todos[:, 2] >= z0) & (todos[:, 2] <= z1)
        if dentro.any():
            todos = todos[dentro]
    px, py = todos @ derecha, todos @ abajo
    escala = min(
        (W - 2 * margen * SUPERMUESTREO) / max(px.max() - px.min(), 1e-9),
        (H - 2 * margen * SUPERMUESTREO) / max(py.max() - py.min(), 1e-9),
    )
    centro = ((px.max() + px.min()) / 2, (py.max() + py.min()) / 2)
    color = np.zeros((H, W, 3))
    color[:] = np.array(FONDO) / 255.0
    hondura = np.full((H, W), -np.inf)

    def pantalla(v):
        return (
            W / 2 + (v @ derecha - centro[0]) * escala,
            H / 2 + (v @ abajo - centro[1]) * escala,
            v @ ojo,
        )

    for m, v, t in mallas:
        vn = normales_por_vertice(v, t)
        X, Y, Z = pantalla(v)
        a, b, c = v[t[:, 0]], v[t[:, 1]], v[t[:, 2]]
        de_frente = (np.cross(b - a, c - a) @ ojo) > 1e-12
        for tri in t[de_frente]:
            x0, x1, x2 = X[tri]
            y0, y1, y2 = Y[tri]
            area = (x1 - x0) * (y2 - y0) - (y1 - y0) * (x2 - x0)
            if abs(area) < 1e-9:
                continue
            bx0 = max(int(math.floor(min(x0, x1, x2))), 0)
            by0 = max(int(math.floor(min(y0, y1, y2))), 0)
            bx1 = min(int(math.ceil(max(x0, x1, x2))) + 1, W)
            by1 = min(int(math.ceil(max(y0, y1, y2))) + 1, H)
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
            if alambre:
                color[by0:by1, bx0:bx1][gana] = 0.985
                continue
            n = w0[gana, None] * vn[tri[0]] + w1[gana, None] * vn[tri[1]] + w2[gana, None] * vn[tri[2]]
            n /= np.maximum(np.linalg.norm(n, axis=1), 1e-12)[:, None]
            color[by0:by1, bx0:bx1][gana] = sombra(n, ojo, m["rgb"], derecha, abajo)
    # Aristas visibles en negro sobre el relleno, muestreadas a medio píxel
    # con prueba de profundidad contra la superficie.
    tramos = []
    cos1 = math.cos(math.radians(1.0))
    for m, v, t in mallas:
        X, Y, Z = pantalla(v)
        normales = [normal_de_cara(v[cara]) for cara in m["f"]]
        vecinas = {}
        for i, cara in enumerate(m["f"]):
            for k in range(len(cara)):
                a, b = cara[k], cara[(k + 1) % len(cara)]
                vecinas.setdefault((min(a, b), max(a, b)), []).append(i)
        for cara, bits in zip(m["f"], m["e"]):
            n = len(cara)
            for k in range(n):
                if not bits >> k & 1:
                    continue
                i, j = cara[k], cara[(k + 1) % n]
                duenas = vecinas[(min(i, j), max(i, j))]
                if len(duenas) == 2:
                    na, nb = normales[duenas[0]], normales[duenas[1]]
                    if np.linalg.norm(na) > 0 and np.linalg.norm(nb) > 0 and abs(na @ nb) >= cos1:
                        continue
                tramos.append((X[i], Y[i], Z[i], X[j], Y[j], Z[j]))
    if tramos:
        s = np.array(tramos)
        largo = np.hypot(s[:, 3] - s[:, 0], s[:, 4] - s[:, 1])
        pasos = np.maximum(np.ceil(largo * 1.5).astype(int), 1)
        cual = np.repeat(np.arange(len(s)), pasos + 1)
        inicio = np.repeat(np.cumsum(pasos + 1) - (pasos + 1), pasos + 1)
        tt = (np.arange(cual.size) - inicio) / np.repeat(pasos, pasos + 1)
        px = s[cual, 0] + (s[cual, 3] - s[cual, 0]) * tt
        py = s[cual, 1] + (s[cual, 4] - s[cual, 1]) * tt
        pz = s[cual, 2] + (s[cual, 5] - s[cual, 2]) * tt
        xi = np.clip(px.astype(int), 0, W - 1)
        yi = np.clip(py.astype(int), 0, H - 1)
        visto = pz >= hondura[yi, xi] - 0.012
        tinta = np.array([0.15, 0.17, 0.2]) if alambre else np.array([0.08, 0.08, 0.09])
        for dx in (0, 1):
            for dy in (0, 1):
                color[np.clip(yi[visto] + dy, 0, H - 1), np.clip(xi[visto] + dx, 0, W - 1)] = tinta
    imagen = Image.fromarray((np.clip(color, 0, 1) * 255).astype(np.uint8))
    return imagen.resize((w, h), Image.LANCZOS)


def letra(tamano):
    try:
        return ImageFont.truetype("arial.ttf", tamano)
    except OSError:
        return ImageFont.load_default()


def main():
    ap = argparse.ArgumentParser(description="Imágenes de revisión de los modelos 3D de Steerline.")
    ap.add_argument("json")
    ap.add_argument("salida")
    ap.add_argument("--id", required=True)
    ap.add_argument("--views", default="side,34front,34rear")
    ap.add_argument("--wire", action="store_true")
    ap.add_argument("--w", type=int, default=1600)
    ap.add_argument("--title", default="")
    ap.add_argument("--zoom", default="")
    a = ap.parse_args()
    datos = json.load(open(a.json, encoding="utf-8"))
    vehiculo = next((x for x in datos if x["id"] == a.id), None)
    if vehiculo is None:
        raise SystemExit(f"«{a.id}» no está en {a.json}")
    vistas = a.views.split(",")
    for nombre in vistas:
        if nombre not in VISTAS:
            raise SystemExit(f"vista desconocida: {nombre} (hay {', '.join(VISTAS)})")
    W = a.w
    cabeza = 46
    titulo = a.title or f"{vehiculo['name']}  |  {vehiculo['vertices']} vértices, {vehiculo['meshes_per_pose']} mallas"
    if a.zoom:
        # El modelo alineado va con el frente en la x mayor; x0 y x1 se miden
        # desde el frente en fracciones del largo, z en fracciones de la altura.
        x0, x1, z0, z1 = [float(s) for s in a.zoom.split(",")]
        todos = np.concatenate([np.array(m["v"], dtype=float) for m in vehiculo["meshes"] if m["v"]])
        frente, cola = todos[:, 0].max(), todos[:, 0].min()
        largo, alto = frente - cola, vehiculo["heights"][0]["metres"]
        recuadro = ((frente - x1 * largo, frente - x0 * largo), (z0 * alto, z1 * alto))
        az, el = VISTAS[vistas[0]]
        alto_imagen = int(W * 0.5)
        salida = Image.new("RGB", (W, cabeza + 2 * alto_imagen), (255, 255, 255))
        ImageDraw.Draw(salida).text((14, 12), titulo, fill=(20, 20, 20), font=letra(20))
        salida.paste(dibujar(vehiculo, W, alto_imagen, az, el, margen=6, recuadro=recuadro), (0, cabeza))
        salida.paste(
            dibujar(vehiculo, W, alto_imagen, az, el, alambre=True, margen=6, recuadro=recuadro),
            (0, cabeza + alto_imagen),
        )
        salida.save(a.salida)
        return
    alto_lateral = int(W * 0.36)
    alto_abajo = int(W * 0.34) if len(vistas) > 1 else 0
    salida = Image.new("RGB", (W, cabeza + alto_lateral + alto_abajo), (255, 255, 255))
    ImageDraw.Draw(salida).text((14, 12), titulo, fill=(20, 20, 20), font=letra(20))
    salida.paste(dibujar(vehiculo, W, alto_lateral, *VISTAS[vistas[0]], alambre=a.wire), (0, cabeza))
    resto = vistas[1:]
    for k, nombre in enumerate(resto):
        ancho = W // len(resto)
        salida.paste(
            dibujar(vehiculo, ancho, alto_abajo, *VISTAS[nombre], alambre=a.wire),
            (k * ancho, cabeza + alto_lateral),
        )
    salida.save(a.salida)


if __name__ == "__main__":
    main()
