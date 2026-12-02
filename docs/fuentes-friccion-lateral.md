# Fricción lateral por norma

Recopilado el 2026-11-30; Francia e Italia, el 2026-12-01.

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

## Sétra 2006, confort (Francia)

**Derivada de** Sétra, *Comprendre les principaux paramètres de conception géométrique des routes*, colección «Les rapports», enero de 2006, p. 16: la tabla de radios mínimos por velocidad y peralte, umbral *confort*. Recopilada el 2026-12-01.

- **Por qué derivada.** Francia no publica una tabla de fricción lateral por velocidad. No la traen la ARP 2022 (Cerema, *Aménagement des routes principales*, 30/08/2022), que se leyó completa, ni la ICTAAL.
- **El umbral.** El Sétra da los radios mínimos de dos umbrales: *confort*, la mitad del de estabilidad, y *sécurité*, dos tercios. Se toma *confort*: da fricciones del orden de las otras tablas, y una fricción menor da una velocidad menor en curva, del lado seguro.
- **La cuenta.** De cada radio R, con su peralte e, sale f = v² / (127 · R) − e. Las cinco filas de peralte dan casi la misma f; por velocidad se toma la menor, redondeada hacia abajo a la milésima.

| Radio *confort* (m), por peralte | 50 km/h | 70 km/h | 90 km/h | 110 km/h | 130 km/h |
|---|---|---|---|---|---|
| −2,5 % | 112 | 286 | 580 | 1 024 | 1 662 |
| 0 % | 98 | 242 | 473 | 808 | 1 267 |
| 2,5 % | 87 | 209 | 399 | 666 | 1 023 |
| 5 % | 78 | 184 | 345 | 567 | 858 |
| 7 % | 73 | 168 | 311 | 507 | 760 |
| **f, la menor** | **0,199** | **0,159** | **0,134** | **0,117** | **0,105** |

## DM 2001 extraurbane y DM 2001 urbane (Italia)

**Basadas en** el Decreto Ministeriale 5 novembre 2001, n. 6792, *Norme funzionali e geometriche per la costruzione delle strade*, del Ministero delle Infrastrutture e dei Trasporti, *Gazzetta Ufficiale* Serie generale n. 3, de 4 de enero de 2002, Supplemento ordinario n. 5, pág. 72, apartado 5.2.4: la tabla, sin número, de la «quota limite del coefficiente di aderenza impegnabile trasversalmente» f<sub>t max</sub>, por velocidad de proyecto.

- La tabla tiene dos filas, y Steerline ofrece cada una como una norma:
  - **DM 2001 extraurbane (Italia)**: la fila «per strade tipo A, B, C, F extra urbane, e relative strade di servizio», de 40 a 140 km/h. La tabla de radios mínimos de la misma página toma de ella también la autopista urbana (tipo A: 0,130 a 80 km/h).
  - **DM 2001 urbane (Italia)**: la fila «per strade tipo D, E, F urbane, e relative strade di servizio», de 25 a 80 km/h.
- El decreto pide interpolar en línea recta entre las velocidades de la tabla, como Steerline hace con todas.
- Según el decreto, los valores dejan, por seguridad, una parte de la adherencia para el esfuerzo longitudinal en la curva.
- En las vías extraurbanas, la tabla de radios mínimos de la misma página usa 0,147 a 70 km/h y 0,118 a 90 km/h, algo menos que la interpolación lineal de la fila (0,150 y 0,120). Steerline interpola la fila, como pide el texto.
- El DM 22 aprile 2004, que modifica el decreto 5 novembre 2001, n. 6792 (*Gazzetta Ufficiale* Serie generale n. 147, de 25 de junio de 2004, pp. 33 y 34), sustituyó el art. 2 del decreto (su art. 1) y añadió unas palabras al art. 3 (su art. 2), los dos sobre el ámbito de aplicación: el decreto rige la construcción de tramos nuevos y es de referencia para adecuar las vías existentes. No tocó las normas anexas, que traen la tabla.

| km/h | 40 | 60 | 80 | 100 | 120 | 140 |
|---|---|---|---|---|---|---|
| f, vías extraurbanas | 0,21 | 0,17 | 0,13 | 0,11 | 0,10 | 0,09 |

| km/h | 25 | 40 | 60 | 80 |
|---|---|---|---|---|
| f, vías urbanas | 0,22 | 0,21 | 0,20 | 0,16 |

## Lo que falta

- **Austroads** (Australia y Nueva Zelanda), el **DG-2018** (Perú), el manual del **DNER** (Brasil) y el de la **SCT** (México): no están, porque no se leyeron sus tablas de fricción lateral en los documentos oficiales.
- **Alemania:** sus directrices de trazado (RAL 2012, RAA 2008 y RASt 06, de la FGSV) son de pago y no se leyeron. No se sabe si traen la fricción, explícita o implícita.
- **Reino Unido:** el CD 109 del DMRB no publica fricción lateral. La que se deduce de sus radios y peraltes depende del escalón de radio, no de la velocidad, así que no sirve como tabla por velocidad.
