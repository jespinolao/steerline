"""Lectura mínima de un plano DXF para las animaciones de demostración de
Steerline (herramienta de desarrollo; no va en el complemento).

Lee del DXF de texto (ASCII) las líneas del espacio modelo: LINE, ARC,
CIRCLE, LWPOLYLINE y POLYLINE 2D, con los arcos y los bulges pasados a
polilíneas, y la tabla de capas (color ACI y tipo de línea de cada una) con
los patrones de los tipos de línea. Las demás entidades (textos, bloques,
sombreados...) se cuentan y se omiten. Usa solo la biblioteca estándar.

Lo usan `render_barrido_2d.py` y `render_barrido_3d.py`.
"""
import colorsys
import math
from dataclasses import dataclass, field

# Desvío máximo (m) de la cuerda al pasar un arco a polilínea.
DESVIO_ARCO = 0.01


def color_aci(indice):
    """RGB del índice ACI `indice` (1 a 255), como la tabla de OCS: del 10 al
    249, cada grupo de diez es un tono cada 15° con su color pleno y su
    pastel (a medio camino del blanco), a 1; 0,8; 0,6; 0,5 y 0,3 de la
    intensidad, redondeados hacia abajo. El 7 es blanco (el fondo oscuro)."""
    fijos = {
        1: (255, 0, 0), 2: (255, 255, 0), 3: (0, 255, 0), 4: (0, 255, 255),
        5: (0, 0, 255), 6: (255, 0, 255), 7: (255, 255, 255), 8: (128, 128, 128),
        9: (192, 192, 192), 250: (51, 51, 51), 251: (91, 91, 91), 252: (132, 132, 132),
        253: (173, 173, 173), 254: (214, 214, 214), 255: (255, 255, 255),
    }
    if indice in fijos:
        return fijos[indice]
    if not 10 <= indice <= 249:
        return (255, 255, 255)
    tono = (indice // 10 - 1) * 15.0
    pleno = [c * 255.0 for c in colorsys.hsv_to_rgb(tono / 360.0, 1.0, 1.0)]
    if indice % 2:
        pleno = [c + (255.0 - c) / 2.0 for c in pleno]
    intensidad = (1.0, 0.8, 0.6, 0.5, 0.3)[(indice % 10) // 2]
    return tuple(int(c * intensidad) for c in pleno)


@dataclass
class Linea:
    """Una línea del plano, en las unidades del dibujo."""

    capa: str
    puntos: list
    cerrada: bool = False
    # Color ACI propio (None: el de la capa) y tipo de línea propio.
    color: int = None
    tipo: str = None
    escala_tipo: float = 1.0


@dataclass
class Plano:
    lineas: list = field(default_factory=list)
    # Capa: (color ACI, tipo de línea).
    capas: dict = field(default_factory=dict)
    # Tipo de línea: largos del patrón (> 0 trazo, < 0 hueco, 0 punto).
    patrones: dict = field(default_factory=dict)
    escala_tipos: float = 1.0
    omitidas: dict = field(default_factory=dict)

    def color(self, linea):
        """RGB de `linea`: el suyo o el de su capa."""
        indice = linea.color
        if indice is None or indice in (0, 256):
            indice = self.capas.get(linea.capa, (7, None))[0]
        return color_aci(abs(indice) or 7)

    def patron(self, linea):
        """El patrón de `linea` en unidades del dibujo, o None si es continua."""
        tipo = linea.tipo
        if tipo is None or tipo.upper() == "BYLAYER":
            tipo = self.capas.get(linea.capa, (7, None))[1]
        if not tipo:
            return None
        patron = self.patrones.get(tipo.upper())
        if not patron or sum(abs(p) for p in patron) <= 0:
            return None
        escala = self.escala_tipos * linea.escala_tipo
        return [p * escala for p in patron]

    def extension(self):
        xs = [p[0] for l in self.lineas for p in l.puntos]
        ys = [p[1] for l in self.lineas for p in l.puntos]
        return min(xs), min(ys), max(xs), max(ys)


def _pares(ruta):
    with open(ruta, encoding="utf-8", errors="replace") as f:
        filas = f.read().splitlines()
    for i in range(0, len(filas) - 1, 2):
        yield int(filas[i].strip()), filas[i + 1].strip()


def _arco(cx, cy, r, a0, a1):
    """Puntos del arco antihorario de `a0` a `a1` (radianes)."""
    while a1 <= a0:
        a1 += 2 * math.pi
    barrido = a1 - a0
    paso = 2 * math.acos(max(-1.0, 1 - DESVIO_ARCO / r)) if r > DESVIO_ARCO else math.pi / 8
    n = max(2, int(math.ceil(barrido / max(paso, 1e-3))) + 1)
    return [(cx + r * math.cos(a0 + barrido * k / (n - 1)), cy + r * math.sin(a0 + barrido * k / (n - 1))) for k in range(n)]


def _con_bulges(vertices, cerrada):
    """Polilínea de (x, y, bulge) con sus arcos pasados a puntos."""
    salida = []
    tramos = len(vertices) if cerrada else len(vertices) - 1
    for k in range(tramos):
        x0, y0, b = vertices[k]
        x1, y1, _ = vertices[(k + 1) % len(vertices)]
        if not salida:
            salida.append((x0, y0))
        cuerda = math.hypot(x1 - x0, y1 - y0)
        if abs(b) < 1e-9 or cuerda < 1e-12:
            salida.append((x1, y1))
            continue
        angulo = 4 * math.atan(b)
        r = cuerda / (2 * math.sin(abs(angulo) / 2))
        # Centro a la izquierda de la cuerda si el arco gira a la izquierda.
        mx, my = (x0 + x1) / 2, (y0 + y1) / 2
        d = math.sqrt(max(r * r - (cuerda / 2) ** 2, 0.0))
        nx, ny = -(y1 - y0) / cuerda, (x1 - x0) / cuerda
        lado = 1.0 if (b > 0) == (abs(angulo) < math.pi) else -1.0
        cx, cy = mx + lado * d * nx, my + lado * d * ny
        a0 = math.atan2(y0 - cy, x0 - cx)
        a1 = math.atan2(y1 - cy, x1 - cx)
        puntos = _arco(cx, cy, r, a0, a1) if b > 0 else _arco(cx, cy, r, a1, a0)[::-1]
        salida.extend(puntos[1:])
    if not vertices:
        return []
    if len(vertices) == 1:
        return [(vertices[0][0], vertices[0][1])]
    return salida


def leer(ruta):
    """El plano del DXF de texto `ruta`."""
    plano = Plano()
    seccion = None
    actual = None  # (tipo, lista de pares)
    entidades = []
    capas = []
    tipos = []
    cabecera = []

    def cerrar():
        nonlocal actual
        if actual is None:
            return
        tipo, datos = actual
        if seccion == "ENTITIES":
            entidades.append((tipo, datos))
        elif seccion == "TABLES" and tipo == "LAYER":
            capas.append(datos)
        elif seccion == "TABLES" and tipo == "LTYPE":
            tipos.append(datos)
        actual = None

    pendiente_seccion = False
    for codigo, valor in _pares(ruta):
        if codigo == 0:
            cerrar()
            if valor == "SECTION":
                pendiente_seccion = True
                continue
            if valor == "ENDSEC":
                seccion = None
                continue
            if valor in ("TABLE", "ENDTAB"):
                continue
            if valor == "EOF":
                break
            actual = (valor, [])
            continue
        if pendiente_seccion and codigo == 2:
            seccion = valor
            pendiente_seccion = False
            continue
        if seccion == "HEADER":
            cabecera.append((codigo, valor))
        if actual is not None:
            actual[1].append((codigo, valor))
    cerrar()

    for k, (codigo, valor) in enumerate(cabecera):
        if codigo == 9 and valor == "$LTSCALE" and k + 1 < len(cabecera):
            plano.escala_tipos = float(cabecera[k + 1][1])

    for datos in capas:
        nombre = next((v for c, v in datos if c == 2), None)
        color = next((int(v) for c, v in datos if c == 62), 7)
        tipo = next((v for c, v in datos if c == 6), None)
        if nombre is not None:
            plano.capas[nombre] = (color, tipo)
    for datos in tipos:
        nombre = next((v for c, v in datos if c == 2), None)
        if nombre:
            plano.patrones[nombre.upper()] = [float(v) for c, v in datos if c == 49]

    # Las POLYLINE llevan sus VERTEX como entidades siguientes, hasta SEQEND.
    k = 0
    while k < len(entidades):
        tipo, datos = entidades[k]
        k += 1
        comun = {c: v for c, v in datos if c in (8, 6, 62, 48, 67)}
        if comun.get(67, "0").strip() == "1":
            # Espacio papel.
            if tipo == "POLYLINE":
                while k < len(entidades) and entidades[k][0] != "SEQEND":
                    k += 1
                k += 1
            continue
        capa = comun.get(8, "0")
        color = int(comun[62]) if 62 in comun else None
        tipo_linea = comun.get(6)
        escala = float(comun.get(48, 1.0))
        # Una extrusión hacia −Z refleja las x del sistema de la entidad.
        espejo = -1.0 if any(c == 230 and float(v) < 0 for c, v in datos) else 1.0

        def valores(codigo):
            return [float(v) for c, v in datos if c == codigo]

        puntos, cerrada = None, False
        if tipo == "LINE":
            puntos = [(valores(10)[0], valores(20)[0]), (valores(11)[0], valores(21)[0])]
        elif tipo in ("ARC", "CIRCLE"):
            cx, cy, r = espejo * valores(10)[0], valores(20)[0], valores(40)[0]
            if tipo == "CIRCLE":
                puntos, cerrada = _arco(cx, cy, r, 0.0, 2 * math.pi)[:-1], True
            elif espejo > 0:
                puntos = _arco(cx, cy, r, math.radians(valores(50)[0]), math.radians(valores(51)[0]))
            else:
                # El arco antihorario del sistema reflejado va en el dibujo de
                # 180° − final a 180° − inicio.
                a0, a1 = math.radians(180.0 - valores(51)[0]), math.radians(180.0 - valores(50)[0])
                puntos = _arco(cx, cy, r, a0, a1)
        elif tipo == "LWPOLYLINE":
            cerrada = any(c == 70 and int(v) & 1 for c, v in datos)
            vertices = []
            for c, v in datos:
                if c == 10:
                    vertices.append([espejo * float(v), 0.0, 0.0])
                elif c == 20 and vertices:
                    vertices[-1][1] = float(v)
                elif c == 42 and vertices:
                    vertices[-1][2] = espejo * float(v)
            puntos = _con_bulges([tuple(v) for v in vertices], cerrada)
        elif tipo == "POLYLINE":
            banderas = next((int(v) for c, v in datos if c == 70), 0)
            cerrada = bool(banderas & 1)
            vertices = []
            while k < len(entidades) and entidades[k][0] == "VERTEX":
                vdatos = entidades[k][1]
                x = next((float(v) for c, v in vdatos if c == 10), 0.0)
                y = next((float(v) for c, v in vdatos if c == 20), 0.0)
                b = next((float(v) for c, v in vdatos if c == 42), 0.0)
                vertices.append((espejo * x, y, espejo * b))
                k += 1
            if k < len(entidades) and entidades[k][0] == "SEQEND":
                k += 1
            if banderas & (16 | 64):
                # Mallas 3D y caras: no son líneas del plano.
                plano.omitidas[tipo] = plano.omitidas.get(tipo, 0) + 1
                continue
            puntos = _con_bulges(vertices, cerrada)
        else:
            plano.omitidas[tipo] = plano.omitidas.get(tipo, 0) + 1
            continue
        if puntos and len(puntos) >= 2:
            plano.lineas.append(Linea(capa, puntos, cerrada, color, tipo_linea, escala))
    return plano


def trazos(puntos, cerrada, patron):
    """Los trazos de la polilínea `puntos` con el patrón `patron` (None:
    continua): listas de puntos. Un punto del patrón da un trazo muy corto."""
    if cerrada:
        puntos = list(puntos) + [puntos[0]]
    if not patron:
        return [list(puntos)]
    ciclo = sum(abs(p) for p in patron)
    salida = []
    actual = []
    k, resto = 0, abs(patron[0]) if patron[0] != 0 else ciclo * 0.02
    dibuja = patron[0] >= 0
    for (x0, y0), (x1, y1) in zip(puntos, puntos[1:]):
        largo = math.hypot(x1 - x0, y1 - y0)
        hecho = 0.0
        if dibuja and not actual:
            actual = [(x0, y0)]
        while largo - hecho > resto:
            hecho += resto
            t = hecho / largo
            p = (x0 + (x1 - x0) * t, y0 + (y1 - y0) * t)
            if dibuja:
                actual.append(p)
                salida.append(actual)
                actual = []
            k = (k + 1) % len(patron)
            elemento = patron[k]
            dibuja = elemento >= 0
            resto = abs(elemento) if elemento != 0 else ciclo * 0.02
            if dibuja:
                actual = [p]
        resto -= largo - hecho
        if dibuja:
            actual.append((x1, y1))
    if dibuja and len(actual) >= 2:
        salida.append(actual)
    return salida
