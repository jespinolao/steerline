# Fricción lateral por norma

Recopilado el 2026-11-30.

**Dónde se usa.** Steerline usa el radio mínimo por velocidad R<sub>v</sub> = v² / (127 · (e + f)), con v en km/h, e el peralte y f la fricción lateral, ambos como fracción, en:

- **Simular**;
- el **Perfil de velocidad**;
- los clics Libre guardados antes del Libre geométrico, que conservan su velocidad.

Cuando la casilla **Fricción lateral** queda vacía, f sale de la tabla de la norma elegida en **Configuración**, sección **Norma**.

**Cómo se lee una tabla.**

- Entre dos velocidades de la tabla, f se interpola en línea recta.
- Bajo la primera velocidad se usa la f de la primera fila, y la nota del cuadro dice «desde» esa velocidad.
- Sobre la última velocidad se usa la f de la última fila, y la nota nombra esa velocidad.

**Qué norma rige.**

- Cada dibujo guarda su norma. Un dibujo sin norma guardada toma la última que el usuario eligió en Configuración (al instalar, MOP), y la primera simulación o el primer perfil que se aceptan en él la guardan en el dibujo.
- Cada simulación y cada perfil guardan la norma con que se calcularon, así que cambiar la norma del dibujo no cambia lo ya dibujado. Para usar la nueva norma, hay que simular o dibujar el perfil de nuevo.
- Las simulaciones y los perfiles guardados antes de que hubiera normas usan la tabla del MOP, la única que había.

**Otras normas.** Para una norma que no está aquí, la casilla **Fricción lateral** acepta el valor fijo que esa norma pida, de 0,05 a 0,5.

## MOP (Chile)

**Basada en** el *Manual de Carreteras*, Volumen 3, edición 2020, del MOP: Tabla 3.504.203(3).A, fila «tmax» (fricción transversal máxima), de 25 a 100 km/h.

- Sus valores de 25 a 65 km/h coinciden con la Tabla 3.404.304.A, y los de 70 a 100 km/h vienen de la Tabla 3.203.302.B; la fila reproduce ambas.
- La tabla se da en %; aquí va como fracción.

| km/h | 25 | 30 | 35 | 40 | 45 | 50 | 55 | 60 | 65 | 70 | 80 | 90 | 100 |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| f | 0,310 | 0,280 | 0,250 | 0,230 | 0,210 | 0,190 | 0,180 | 0,170 | 0,160 | 0,149 | 0,122 | 0,114 | 0,105 |

## AASHTO (EE. UU.)

**Basada en** AASHTO, *A Policy on Geometric Design of Highways and Streets*, 7.ª edición (2018): Tabla 3-7 «Minimum Radius Using Limiting Values of e and f», pp. 3-34 y 3-35, columna métrica «Maximum f», de 15 a 130 km/h.

- Son los factores que el libro recomienda para carreteras rurales, autopistas urbanas y calles urbanas de alta velocidad (§3.3.4.1, p. 3-36).
- La tabla da la misma f con cada peralte máximo: 4, 6, 8, 10 y 12 %.
- Las calles urbanas de baja velocidad tienen otros valores (§3.3.6), que Steerline no usa.

| km/h | 15 | 20 | 30 | 40 | 50 | 60 | 70 | 80 | 90 | 100 | 110 | 120 | 130 |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| f | 0,40 | 0,35 | 0,28 | 0,23 | 0,19 | 0,17 | 0,15 | 0,14 | 0,13 | 0,12 | 0,11 | 0,09 | 0,08 |

## Norma 3.1-IC (España)

**Basada en** la Norma 3.1-IC Trazado, de la Instrucción de Carreteras (Orden FOM/273/2016), *Boletín Oficial del Estado* núm. 55, de 4 de marzo de 2016, pág. 17693, apartado 4.3.2: Tabla 4.3 «Coeficiente de rozamiento transversal máximo movilizado», por velocidad específica, de 40 a 140 km/h.

- La norma pide que, recorrida a la velocidad específica una curva con su peralte máximo, la fricción movilizada no pase de estos valores.
- No distingue entre automóviles y camiones.

| km/h | 40 | 50 | 60 | 70 | 80 | 90 | 100 | 110 | 120 | 130 | 140 |
|---|---|---|---|---|---|---|---|---|---|---|---|
| f | 0,180 | 0,166 | 0,151 | 0,137 | 0,122 | 0,113 | 0,104 | 0,096 | 0,087 | 0,078 | 0,069 |

## Lo que falta

- **Austroads** (Australia y Nueva Zelanda), el **DG-2018** (Perú), el manual del **DNER** (Brasil) y el de la **SCT** (México): no están, porque no se leyeron sus tablas de fricción lateral en los documentos oficiales.
- **Reino Unido, Alemania y Francia:** sus normas no publican una tabla de fricción lateral por velocidad.
