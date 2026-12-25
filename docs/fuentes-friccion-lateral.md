# Fricción lateral por norma

Recopilado entre el 2026-11-30 y el 2026-12-24.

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

## Kozorei (Japón)

**Basada en** el MLIT (国土交通省), «道路構造令について（３）～道路構造の各規定～», sección «４ 線形», «４－１－１ 曲線半径», p. 77: el «表 最小曲線半径の算定値», columna «設計上の横すべり摩擦係数 f», por velocidad de proyecto, de 20 a 120 km/h.

- **Su nombre.** Steerline la llama «Kozorei», el del 道路構造令 (Dōro Kōzōrei) en letras latinas, porque el nombre de la tabla se dibuja en la ficha y en el perfil, y las fuentes de dibujo pueden no tener los glifos japoneses.

- **Su origen.** La lámina del Ministerio reproduce la tabla del comentario de pago de la Japan Road Association, «道路構造令の解説と運用» (marzo de 2021), y lo dice: «出典：道路構造令の解説と運用（令和3年3月（公社）日本道路協会）». El 道路構造令 no trae la fricción: solo los radios mínimos que salen de ella (art. 15).
- **La relación.** La misma de Steerline, R ≥ V² / (127 · (i + f)), con i el peralte (片勾配). La lámina justifica los valores por la adherencia y por la comodidad de los ocupantes (p. 76).
- **Llana a baja velocidad:** 0,15 de 20 a 40 km/h.

| km/h | 20 | 30 | 40 | 50 | 60 | 80 | 100 | 120 |
|---|---|---|---|---|---|---|---|---|
| f | 0,15 | 0,15 | 0,15 | 0,14 | 0,13 | 0,12 | 0,11 | 0,10 |

## Gujo Gyuchik (Corea)

**Basada en** MOLIT (국토교통부), «도로의 구조·시설 기준에 관한 규칙 해설» (diciembre de 2021), p. 225: la tabla 5-1 «설계속도에 따른 횡방향미끄럼마찰계수», por velocidad de proyecto, de 20 a 120 km/h.

- **Su nombre.** Steerline la llama «Gujo Gyuchik», el del 구조규칙 en letras latinas, por la misma razón que la japonesa: las fuentes de dibujo pueden no tener los glifos coreanos.

- **Su origen.** Es del comentario del reglamento, no del reglamento, que solo da los radios mínimos que salen de ella (도로의 구조·시설 기준에 관한 규칙, art. 19).
- **La relación.** La misma de Steerline, R = V² / (127 · (i + f)) (해설, pp. 226–227). El comentario eligió f entre 0,10 y 0,16 por comodidad, siguiendo los estudios de AASHTO, frente a la adherencia medida, de 0,4 a 0,8 sobre asfalto (pp. 223–225).
- **Llana en tres tramos:** 0,16 de 20 a 50 km/h, 0,11 de 90 a 100 km/h y 0,10 de 110 a 120 km/h.

| km/h | 20 | 30 | 40 | 50 | 60 | 70 | 80 | 90 | 100 | 110 | 120 |
|---|---|---|---|---|---|---|---|---|---|---|---|
| f | 0,16 | 0,16 | 0,16 | 0,16 | 0,14 | 0,13 | 0,12 | 0,11 | 0,11 | 0,10 | 0,10 |

## CJJ 37-2012 (China)

**Basada en** la CJJ 37-2012, «城市道路工程设计规范», la norma de diseño de las vías urbanas del Ministerio de Vivienda y Desarrollo Urbano-Rural (住房和城乡建设部): en la explicación de la cláusula 6.2.2 (条文说明), p. 70, la tabla 9 «圆曲线半径计算表», el «横向力系数μ» del valor límite del radio mínimo con peralte (设超高最小半径极限值), por velocidad de proyecto, de 20 a 100 km/h.

- **Su nombre.** «CJJ 37-2012», el código de la norma, que ya va en letras latinas.
- **Su origen.** La tabla 9 calcula con μ los radios mínimos de la norma, R = V² / (127 · (μ + i)), con i el peralte, de 0,02 a 0,06 en esa fila. Sus otras dos filas, el radio sin peralte y el valor general con peralte, usan μ = 0,067 a toda velocidad, un valor de comodidad.
- **Llana en dos tramos:** 0,16 de 20 a 50 km/h y 0,14 de 80 a 100 km/h.
- **Bajo 20 km/h** Steerline aplica la primera fila, 0,16. A velocidad de maniobra da así lo mismo que la tabla de Corea: 17,5 km/h en una curva de 15 m sin peralte (véase abajo).

| km/h | 20 | 30 | 40 | 50 | 60 | 80 | 100 |
|---|---|---|---|---|---|---|---|
| f | 0,16 | 0,16 | 0,16 | 0,16 | 0,15 | 0,14 | 0,14 |

## NOM-004-SEDATU-2023 (México)

**Basada en** la NOM-004-SEDATU-2023, «Estructura y diseño para vías urbanas. Especificaciones y aplicación» (DOF del 12-04-2024), apartado 7.5.2: la tabla 29 «Velocidad de proyecto y coeficiente de fricción lateral», de 30 a 80 km/h.

- Son los valores de AASHTO con tres decimales, salvo a 60 km/h: 0,165 frente a 0,17.
- **Bajo 30 km/h** Steerline aplica la primera fila, 0,280, mientras que AASHTO sube a 0,35 a 20 km/h y a 0,40 a 15 km/h. En una curva de 15 m sin peralte, la tabla da 23,1 km/h y la de AASHTO, 24,6 km/h: esa diferencia la crea la regla de Steerline bajo la tabla, no la NOM.

| km/h | 30 | 40 | 50 | 60 | 70 | 80 |
|---|---|---|---|---|---|---|
| f | 0,280 | 0,230 | 0,190 | 0,165 | 0,150 | 0,140 |

## SCT 2018, intersecciones (México)

**Basada en** el *Manual de Proyecto Geométrico de Carreteras* de la SCT, Dirección General de Servicios Técnicos, edición 2018 (julio de 2018): la Tabla VII.11 «Radios mínimos para curvas en intersecciones», p. 299, fila «Coeficiente de fricción lateral (µ)», por velocidad de proyecto en el ramal o rampa, de 25 a 70 km/h. La repiten la Tabla VII.32 (p. 345) y la Tabla IX.21 (p. 524).

- **Su nota** manda las velocidades de 70 km/h o más a los valores de camino abierto.
- **La tabla de camino abierto no está,** porque es la de AASHTO: la Tabla III.3 «Coeficientes de fricción para proyecto, considerando pavimento mojado» (p. 107) da 0,28; 0,23; 0,19; 0,17; 0,15; 0,14; 0,13; 0,12 y 0,11, de 30 a 110 km/h, los valores de la tabla de AASHTO de arriba.
- **La de intersecciones sí está,** porque se aparta de AASHTO: 0,27 frente a 0,28 a 30 km/h y 0,20 frente a 0,19 a 50 km/h, por ejemplo.
- **Bajo 25 km/h** Steerline aplica la primera fila, 0,32, mientras que AASHTO sube a 0,35 a 20 km/h y a 0,40 a 15 km/h. En una curva de 15 m sin peralte, la tabla da 24,7 km/h y la de AASHTO, 24,6 km/h; en curvas más cerradas, la SCT da algo menos que AASHTO, por la regla de Steerline bajo la tabla.

| km/h | 25 | 30 | 40 | 50 | 60 | 70 |
|---|---|---|---|---|---|---|
| f | 0,32 | 0,27 | 0,23 | 0,20 | 0,17 | 0,15 |

## DG-2018 (Perú)

**Basada en** el MTC (Perú), *Manual de Carreteras: Diseño Geométrico* DG-2018, aprobado por la R.D. N° 03-2018-MTC/14 («Revisada y Corregida a Enero de 2018»): la Tabla 302.02 «Radios mínimos y peraltes máximos para diseño de carreteras», p. 129, columna «ƒ máx.», por velocidad de diseño, de 30 a 130 km/h. Recopilada el 2026-12-07. Las páginas citadas son las impresas en el manual.

- **Su nombre.** «DG-2018», el código del manual, como en el nombre de sus vehículos de diseño.
- **La relación.** La misma de Steerline: el apartado 302.04.02 «Radios mínimos» (p. 128) calcula la tabla con Rmín = V² / (127 · (Pmáx + fmáx)), con Pmáx el peralte máximo en tanto por uno.
- **Una sola f por velocidad.** La tabla repite la misma f con cada peralte máximo: 4 % en área urbana, 6 % en área rural con peligro de hielo, 8 % en área rural plana u ondulada y 12 % en área rural accidentada o escarpada. El 12 % pasa del peralte que admite Steerline, de −10 a 10 %, como el de AASHTO.
- **Los radios de la tabla.** La Tabla 302.02 imprime también, por velocidad y peralte máximo, el radio calculado con esa fórmula, con un decimal, y el redondeado, en múltiplos de 5 m (abajo). Con la f de Steerline, la fórmula da al decimal 42 de los 44 radios calculados. Los otros dos no salen con la f de su fila, aunque las otras tres filas de su velocidad sí: a 80 km/h con 6 %, la tabla imprime 252,9 y la fórmula da 251,97; a 90 km/h con 6 %, imprime 335,9 y la fórmula da 335,68. A 100 km/h con 4 % imprime «492.10», con un segundo decimal que la fórmula no da (492,13); al decimal de la columna, 492,1, sí sale.
- **El redondeo.** El manual no dice cómo redondea, y no siempre va al múltiplo de 5 m más cercano: 82,0 da 85. Cada radio redondeado es uno de los dos múltiplos de 5 m entre los que cae el de la fórmula (prueba `dg_2018_friction_gives_the_radii_of_its_table_302_02`, en `crates/steerline_engine/tests/side_friction.rs`).
- **Frente a AASHTO:** de 30 a 70 km/h es más baja (0,17 frente a 0,28 a 30 km/h y 0,14 frente a 0,15 a 70 km/h); desde 80 km/h es igual.
- **Llana en dos tramos:** 0,17 de 30 a 40 km/h y 0,14 de 70 a 80 km/h.
- **Bajo 30 km/h** Steerline aplica la primera fila, 0,17, como el propio manual: la Tabla 302.03 «Fricción transversal máxima en curvas» (p. 132), la de las carreteras de tercera clase, rotula esa fila «30 (ó menos)». En una curva de 15 m sin peralte, la tabla da 18,0 km/h (véase abajo).
- **Las intersecciones.** La Tabla 502.04 «Radios mínimos en intersecciones canalizadas según peraltes mínimos y máximos aceptables» (p. 226) admite más, de 0,31 a 25 km/h a 0,16 a 65 km/h: en una de ellas, la casilla **Fricción lateral** acepta ese valor.

| km/h | 30 | 40 | 50 | 60 | 70 | 80 | 90 | 100 | 110 | 120 | 130 |
|---|---|---|---|---|---|---|---|---|---|---|---|
| f | 0,17 | 0,17 | 0,16 | 0,15 | 0,14 | 0,14 | 0,13 | 0,12 | 0,11 | 0,09 | 0,08 |

Radios mínimos de la Tabla 302.02 (p. 129), calculado / redondeado, en m, por peralte máximo:

| km/h | 4 % | 6 % | 8 % | 12 % |
|---|---|---|---|---|
| 30 | 33,7 / 35 | 30,8 / 30 | 28,3 / 30 | 24,4 / 25 |
| 40 | 60,0 / 60 | 54,8 / 55 | 50,4 / 50 | 43,4 / 45 |
| 50 | 98,4 / 100 | 89,5 / 90 | 82,0 / 85 | 70,3 / 70 |
| 60 | 149,2 / 150 | 135,0 / 135 | 123,2 / 125 | 105,0 / 105 |
| 70 | 214,3 / 215 | 192,9 / 195 | 175,4 / 175 | 148,4 / 150 |
| 80 | 280,0 / 280 | 252,9 / 255 | 229,1 / 230 | 193,8 / 195 |
| 90 | 375,2 / 375 | 335,9 / 335 | 303,7 / 305 | 255,1 / 255 |
| 100 | 492,10 / 495 | 437,4 / 440 | 393,7 / 395 | 328,1 / 330 |
| 110 | 635,2 / 635 | 560,4 / 560 | 501,5 / 500 | 414,2 / 415 |
| 120 | 872,2 / 875 | 755,9 / 755 | 667,0 / 670 | 539,9 / 540 |
| 130 | 1 108,9 / 1 110 | 950,5 / 950 | 831,7 / 835 | 665,4 / 665 |

## DNER 1999 (Brasil)

**Basada en** el DNER (Brasil), *Manual de projeto geométrico de rodovias rurais* (IPR 706), 1999, aprobado por la Resolución nº 15/99 de su Conselho Administrativo: el Quadro 5.4.3.1 «Valores máximos admissíveis de coeficientes de atrito transversal», p. 71, por velocidad directriz, de 30 a 120 km/h. Recopilada el 2026-12-07.

- **Su nombre.** «DNER 1999», el organismo que publicó el manual y su año.
- **La relación.** La misma de Steerline: la misma página da Rmin = V² / [127 (emax + fmax)], con emax el peralte máximo en m/m.
- **Los radios del cuadro.** La misma página imprime, en el Quadro 5.4.3.2 «Valores dos raios mínimos em função das taxas máximas de superelevação (em metros)», el radio mínimo de esa fórmula por velocidad y peralte máximo, de 4 a 12 %, solo redondeado, en múltiplos de 5 m (abajo). El manual no dice cómo redondea, y no siempre va al múltiplo más cercano: con la f del Quadro 5.4.3.1, 41,99 m da 45 (40 km/h con 12 %) y 492,98 m da 490 (120 km/h con 12 %). Cada radio impreso es uno de los dos múltiplos de 5 m entre los que cae el de la fórmula. Desde 50 km/h, eso fija la f a la centésima; a 30 y 40 km/h, con radios de 20 a 60 m, no (prueba `dner_1999_friction_gives_the_radii_of_its_quadro_5_4_3_2`, en `crates/steerline_engine/tests/side_friction.rs`).
- **Una sola f por velocidad,** con cualquier peralte máximo. El manual elige el peralte máximo de 4 a 12 % según la clase y el entorno de la vía (apartado 5.4.5.4, p. 98), con un mínimo de 2 % (p. 97). El 12 %, que reserva para mejoras, pasa del peralte que admite Steerline, de −10 a 10 %, como el de AASHTO.
- **Frente a AASHTO:** más baja de 30 a 60 km/h (0,20 frente a 0,28 a 30 km/h), igual a 70 y 80 km/h y más alta de 90 a 120 km/h (0,11 frente a 0,09 a 120 km/h).
- **Llana en dos tramos:** 0,15 de 60 a 70 km/h y 0,14 de 80 a 90 km/h.
- **Bajo 30 km/h** Steerline aplica la primera fila, 0,20, por su regla general: el manual no da fila ni regla bajo 30 km/h, y su texto (p. 70) solo dice que a baja velocidad los conductores toleran más incomodidad. En una curva de 15 m sin peralte, la tabla da 19,5 km/h (véase abajo).
- **La repite el DNIT** hasta 110 km/h: el *Manual de projeto geométrico de travessias urbanas* (IPR 740, 2010), Tabela 44, p. 237.
- **La de intersecciones del DNIT no está,** porque sigue a la de AASHTO. La Tabela 41 «Raios mínimos para curvas em interseções» del *Manual de projeto de interseções* (IPR 718), 2.ª ed. (2005), p. 244, da 0,32; 0,28; 0,23; 0,19; 0,17 y 0,15, de 25 a 70 km/h. De 30 a 70 km/h son los valores de la tabla de AASHTO de arriba, que a 25 km/h interpola 0,315. No es la de la SCT, que da 0,27 a 30 km/h y 0,20 a 50 km/h.
- **El 0,50 no es una fila.** El «coeficiente de atrito transversal máximo de 0,50» que el IPR 718 adopta para las velocidades bajas (p. 242) es el extremo de la curva de su Figura 90 (p. 243), a unos 7 km/h. A 15 y 20 km/h, esa curva da 0,40 y 0,35, los valores de AASHTO 2018 (leídos en la figura).
- **Tampoco está la de los ramales de 2010:** la Tabela 46 del IPR 740, «para ramos de interseções» (p. 238), es la de AASHTO de 30 a 80 km/h.

| km/h | 30 | 40 | 50 | 60 | 70 | 80 | 90 | 100 | 110 | 120 |
|---|---|---|---|---|---|---|---|---|---|---|
| f | 0,20 | 0,18 | 0,16 | 0,15 | 0,15 | 0,14 | 0,14 | 0,13 | 0,12 | 0,11 |

Radios mínimos del Quadro 5.4.3.2 (p. 71), en m, por peralte máximo:

| km/h | 4 % | 6 % | 8 % | 10 % | 12 % |
|---|---|---|---|---|---|
| 30 | 30 | 25 | 25 | 25 | 20 |
| 40 | 60 | 55 | 50 | 45 | 45 |
| 50 | 100 | 90 | 80 | 75 | 70 |
| 60 | 150 | 135 | 125 | 115 | 105 |
| 70 | 205 | 185 | 170 | 155 | 145 |
| 80 | 280 | 250 | 230 | 210 | 195 |
| 90 | 355 | 320 | 290 | 265 | 245 |
| 100 | 465 | 415 | 375 | 345 | 315 |
| 110 | 595 | 530 | 475 | 435 | 400 |
| 120 | 755 | 665 | 595 | 540 | 490 |

## MRWA 2026 (Australia Occidental)

**Basada en** Main Roads Western Australia, *Main Roads Supplement to the Austroads Guide to Road Design – Part 3: Geometric Design*, D24#960516, junio de 2026 (revisión 4E, del 4-06-2026): el apartado 7.6, la Table 7.5 «Recommended Side Friction Factors for Cars and Trucks», p. 30, columna «Des max» (máximo deseable), por velocidad de proyecto, de 30 a 110 km/h. Recopilada el 2026-12-21. Las páginas citadas son las impresas.

- **Su nombre.** «MRWA 2026»: MRWA es la sigla de Main Roads Western Australia en sus propios documentos, y 2026, el año del suplemento.
- **Para coches y camiones a la vez.** Main Roads considera bajos los umbrales del informe AP-R211 de Austroads (2002) para decidir cuándo diseñar una curva para camiones, así que diseña toda vía para ellos, con una sola tabla para coches y camiones. Toma la f de los coches salvo donde manda el umbral de vuelco estático de los camiones, 0,35: de ahí un máximo absoluto de 0,35 / 1,15 = 0,30, por las fluctuaciones de la dirección en la curva, y un deseable 0,06 menor, el margen medio de los coches entre 40 y 60 km/h: 0,24 (§7.6, p. 30). Su nota 1 (p. 31) dice que la tabla ya considera la relación entre las velocidades de coches y camiones, así que no hace falta una velocidad de proyecto propia de los camiones. Encaja con Steerline, que usa una sola tabla para coches, buses y articulados.
- **La columna deseable.** Steerline toma el máximo deseable, el que Main Roads pide aplicar primero: usar el absoluto (0,30 de 30 a 70 km/h; 0,26, 0,20, 0,16 y 0,12 de 80 a 110 km/h) es en Australia Occidental una «Departure from Standards», sujeta a la aprobación de su Manager Road & Traffic Engineering (§1.2, p. 9).
- **La relación.** La misma de Steerline. El suplemento no la repite: se lee con la Part 3 de Austroads de 2021 (p. 8). Sus *Horizontal Curve Tables for General Road Design* (Main Roads, versión 5, D24#871795, junio de 2024), hechas con la columna deseable de esta tabla (suplemento, p. 30; tablas, §1, p. 4), calculan con ella el peralte (§3.4, p. 5): sobre 6 %, e = V² / (127 · R) − f, la «Horizontal Curve Equation»; hasta 6 %, lo reparten con e = V² · e<sub>max</sub> / (127 · R · (e<sub>max</sub> + f)), con e<sub>max</sub> = 6 %.
- **Los peraltes de esas tablas.** No dicen cómo redondean el peralte; sus filas lo suben al 0,5 % siguiente. Donde no pasa del bombeo de 3 %, imprimen el bombeo, o −3 % donde admiten el peralte adverso. De 30 a 110 km/h, la fórmula da con la f de Steerline cada peralte impreso sobre el bombeo de sus 108 radios, de 45 a 3 000 m; a 120 y 130 km/h los da con 0,11, no con el 0,12 que Steerline aplica sobre 110 km/h (abajo, «Sobre 110 km/h»). Desde 40 km/h, una centésima más o menos ya no da algunos (prueba `mrwa_2026_friction_gives_the_superelevations_of_its_curve_tables`, en `crates/steerline_engine/tests/side_friction.rs`, con 28 de ellos).
- **No coincide con ninguna de las otras tablas:** cada una da otra f en alguna de sus velocidades (prueba `mrwa_2026_is_its_table_7_5`, en el mismo archivo).
- **Llana en dos tramos:** 0,24 de 30 a 60 km/h y 0,12 de 100 a 110 km/h.
- **Peralte.** El máximo general de Main Roads es 6 %, y 10 % en los ramales de giro y los lazos (§7.7.3, p. 31): cabe en el de Steerline, de −10 a 10 %.
- **Bajo 30 km/h** Steerline aplica la primera fila, 0,24, por su regla general: el suplemento no da fila ni regla bajo 30 km/h, y es el mismo valor que la tabla da de 30 a 60 km/h. En una curva de 15 m sin peralte, la tabla da 21,4 km/h (véase abajo).
- **Sobre 110 km/h** Steerline aplica la última fila, 0,12, y la nota del cuadro nombra los 110 km/h. Las tablas de curvas de Main Roads siguen hasta 130 km/h con 0,11, un valor que la Table 7.5 no trae: con 0,12 no salen sus peraltes de 120 y 130 km/h (a 120 km/h y con R = 700 m imprimen 6,0 %; con 0,12, la fórmula da 5,40 %, que sube a 5,5 %).

| km/h | 30 | 40 | 50 | 60 | 70 | 80 | 90 | 100 | 110 |
|---|---|---|---|---|---|---|---|---|---|
| f | 0,24 | 0,24 | 0,24 | 0,24 | 0,19 | 0,16 | 0,13 | 0,12 | 0,12 |

## Austroads 2026 (Australia)

**Basada en** Austroads, *Guide to Road Design Part 3: Geometric Design*, edición 4.0, AGRD03-26, publicada en junio de 2026 (sin día impreso): el apartado 7.6, la Table 7.5 «Recommended side friction factors for cars and trucks», p. 199, columna «Des max» (máximo deseable) de los coches («Cars»), por velocidad de proyecto, de 40 a 130 km/h. Recopilada el 2026-12-21. Las páginas citadas son las impresas.

- **Su nombre.** «Austroads 2026»: Austroads, el editor de la guía, y 2026, el año de su edición 4.0, como «MRWA 2026». Lleva solo Australia: Austroads reúne a los organismos de transporte de Australia y de Nueva Zelanda, pero la propia Part 3 pide a los proyectistas neozelandeses seguir usando, hasta nuevo aviso, el capítulo 2 del *State Highway Geometric Design Manual (Draft)* de la NZ Transport Agency (2000) (apartado 7.7.2, p. 204).
- **La tabla.** Trae cuatro columnas: el máximo deseable («Des max») y el absoluto («Abs max») de los coches y de los camiones (abajo, entera). Su nota dice que, según investigaciones del ARRB sobre la estabilidad de los articulados de centro de gravedad alto, los menos estables pueden volcar con una fricción lateral de hasta 0,35 (Mai y Sweatman, 1984).
- **La columna de Steerline.** La deseable de los coches. La guía pide usarla en las vías de velocidad intermedia y alta con tránsito uniforme, y procurarla donde se pueda; en las vías lentas de tránsito no uniforme, urbanas o de montaña, admite la absoluta (p. 199). Es la más baja de las dos de los coches: da menos velocidad en curva, del lado seguro, como la columna de MRWA 2026. Para los camiones la guía trae su propia columna, más baja (0,21 a 40 y 50 km/h): diseña el trazado para el coche y pide comprobarlo para los camiones (apartado 3.9, p. 36). Steerline usa una sola tabla para coches, buses y articulados.
- **La relación.** La misma de Steerline: R = V² / (127 · (e + f)), la ecuación 5 del apartado 7.4.1 (p. 189), con V la velocidad del vehículo en km/h.
- **Velocidad de proyecto o de operación.** La Table 7.5 rotula su columna de velocidad «Design speed (km/h)», la velocidad de proyecto. Pero las Figures 7.7 a 7.9 (pp. 205–206), hechas con su columna deseable, rotulan su eje «OPERATING SPEED (km/h)», y los Commentaries 16 y 17 (pp. 377–379) toman V como la velocidad de operación. En Steerline, V es la velocidad del vehículo en la curva, como en la ecuación 5.
- **Los radios de la Table 7.6** (p. 200). Dan, por velocidad de proyecto y peralte máximo, el radio mínimo de la ecuación 5 con la f de la Table 7.5, redondeado al metro: con la deseable, los «Des min», y con la absoluta, los «Abs min», con un peralte máximo de 5 % en las vías urbanas y de 6, 7 y 10 % en las rurales. Con la f de Steerline salen los 28 «Des min» (abajo), y fijan cada f a la centésima: con una centésima más o menos, alguno de su velocidad ya no sale (prueba `austroads_2026_friction_gives_the_des_min_radii_of_its_table_7_6`, en `crates/steerline_engine/tests/side_friction.rs`).
- **Solo pavimento sellado.** Sus valores valen solo en pavimento sellado (Commentary 16, p. 378, que la llama «Table 7.4», número que en esta edición es el de otra tabla).
- **Ninguna columna sube con la velocidad.** La deseable de los camiones da 0,12 a 90 km/h, así que ya no está el salto de 0,11 a 0,12 entre 90 y 100 km/h de la Table 11.1B del *Road Planning and Design Manual* de Queensland (Department of Main Roads, capítulo 11, mayo de 2002, p. 11-2), hoy superado. La de Steerline es llana en tres tramos: 0,30 de 40 a 50 km/h, 0,12 de 100 a 110 km/h y 0,11 de 120 a 130 km/h.
- **Entre dos filas** la guía no da regla. Su Figure G.3 (p. 344), en un apéndice, dibuja esta columna desde 50 km/h con tramos rectos entre sus velocidades, como interpola Steerline (leído en la figura).
- **Peralte.** El máximo de la Table 7.9 (p. 207) es 5 % en las vías urbanas, 6 % en las rurales de alta velocidad, 7 % en las de velocidad intermedia y 10 % en las de baja velocidad: cabe en el de Steerline, de −10 a 10 %.
- **Bajo 40 km/h** Steerline aplica la primera fila, 0,30, por su regla general: la guía no da f deseable ni regla bajo 40 km/h. Las tablas y figuras de su capítulo 7 empiezan en 40 km/h, y la línea deseable de los coches de la Figure G.3, en 50 km/h. En una curva de 15 m sin peralte, la tabla da 23,9 km/h (cálculo propio, véase abajo).
- **Sobre 130 km/h** Steerline aplica la última fila, 0,11, y la nota del cuadro nombra los 130 km/h.
- **Frente a MRWA 2026.** La columna deseable de Main Roads Western Australia es igual de 60 a 110 km/h, y a 40 y 50 km/h da 0,24 donde Austroads da 0,30. En Australia Occidental rige la de Main Roads (arriba): su suplemento reemplaza allí a esta tabla (suplemento de Main Roads, p. 8).
- **No coincide con ninguna de las otras tablas:** a 40 km/h, su 0,30 es la f más alta de todas (prueba `austroads_2026_is_its_table_7_5`, en el mismo archivo).

| km/h | 40 | 50 | 60 | 70 | 80 | 90 | 100 | 110 | 120 | 130 |
|---|---|---|---|---|---|---|---|---|---|---|
| f | 0,30 | 0,30 | 0,24 | 0,19 | 0,16 | 0,13 | 0,12 | 0,12 | 0,11 | 0,11 |

La Table 7.5 entera (p. 199), por velocidad de proyecto; «–» es el guion que imprime la tabla. Steerline usa la columna «Coches, Des max»:

| km/h | Coches, Des max | Coches, Abs max | Camiones, Des max | Camiones, Abs max |
|---|---|---|---|---|
| 40 | 0,30 | 0,35 | 0,21 | – |
| 50 | 0,30 | 0,35 | 0,21 | 0,25 |
| 60 | 0,24 | 0,33 | 0,17 | 0,24 |
| 70 | 0,19 | 0,31 | 0,14 | 0,23 |
| 80 | 0,16 | 0,26 | 0,13 | 0,20 |
| 90 | 0,13 | 0,20 | 0,12 | 0,15 |
| 100 | 0,12 | 0,16 | 0,12 | 0,12 |
| 110 | 0,12 | 0,12 | 0,12 | 0,12 |
| 120 | 0,11 | 0,11 | 0,11 | 0,11 |
| 130 | 0,11 | 0,11 | 0,11 | – |

Radios mínimos «Des min» de la Table 7.6 (p. 200), en m, por peralte máximo; «–», sin valor en la tabla:

| km/h | 5 % | 6 % | 7 % | 10 % |
|---|---|---|---|---|
| 40 | 36 | 35 | 34 | 31 |
| 50 | 56 | 55 | 53 | 49 |
| 60 | 98 | 94 | 91 | 83 |
| 70 | 161 | 154 | 148 | 133 |
| 80 | 240 | 229 | 219 | 194 |
| 90 | 354 | 336 | 319 | – |
| 100 | – | 437 | 414 | – |
| 110 | – | 529 | – | – |
| 120 | – | 667 | – | – |
| 130 | – | 783 | – | – |

## VGU 2024 (Suecia)

**Basada en** Trafikverket, *Vägars och gators utformning (VGU): Krav, Grundvärden*, publicación 2024:148, versión 2.0, de 16 de diciembre de 2026: la fricción lateral de diseño («dimensionerande sidofriktion») de los apartados 3.1.3 «Sidofriktion och sidoacceleration», p. 8, y 3.3.1 «Hastighetsbeteende i kurva», p. 38. Recopilada el 2026-12-21. Las páginas son las del PDF.

- **Su nombre.** «VGU 2024», la sigla de la norma y el año de la publicación.
- **Una fórmula, no una tabla:** f<sub>s</sub> = 0,28 · e<sup>−0,0096 · V</sup>, con V en km/h, que la Figur 3.1 (p. 7) dibuja de 10 a 130 km/h. Steerline la guarda cada 10 km/h, redondeada hacia abajo a la milésima. Entre dos filas, la recta no pasa de la fórmula en más de una diezmilésima (prueba `vgu_2024_is_its_formula_rounded_down`, en `crates/steerline_engine/tests/side_friction.rs`).
- **La de la conducción suave.** Ya considera la comodidad (p. 8). Para estimar la velocidad en radios pequeños, la VGU distingue la conducción suave («mjukt»), con esta fricción, y la dura («hårt»), con un 50 % más (p. 42). Steerline toma la suave, la menor.
- **La relación.** La misma de Steerline, con las unidades de la VGU: R ≥ V² / (g · (f<sub>s</sub> ± E)), con V en m/s, g = 9,82 m/s² y E el peralte (p. 38). Con V en km/h, g · 3,6² es 127,3, no 127: la diferencia es del 0,2 %.
- **Su ejemplo.** En una curva de 50 m con un peralte de 5,5 %, la VGU da algo más de 39 km/h con la conducción suave y algo más de 45 km/h con la dura (p. 42): son los que da Steerline con esta fricción y con un 50 % más (prueba `vgu_2024_friction_gives_the_speeds_of_its_example`).
- **Peralte.** Para estimar la velocidad en radios pequeños, la VGU usa normalmente 0 % (p. 42).
- **Bajo 10 km/h y sobre 130 km/h** Steerline aplica la primera y la última fila, por su regla general. En una curva de 15 m sin peralte da 20,9 km/h (véase abajo).

| km/h | 10 | 20 | 30 | 40 | 50 | 60 | 70 | 80 | 90 | 100 | 110 | 120 | 130 |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| f | 0,254 | 0,231 | 0,209 | 0,190 | 0,173 | 0,157 | 0,142 | 0,129 | 0,118 | 0,107 | 0,097 | 0,088 | 0,080 |

## LO 30/2013 (Finlandia)

**Basada en** Liikennevirasto (hoy, Väylävirasto), *Tien suuntauksen suunnittelu*, Liikenneviraston ohjeita 30/2013: la Taulukko 2.5 «Mitoittavat sivukitkakertoimet», p. 12, columna «Hyvä/tyydyttävä» (nivel bueno y satisfactorio), por velocidad de cálculo, de 30 a 120 km/h. Sigue en la lista de guías de carreteras vigentes de Väylävirasto del 1 de septiembre de 2026. Recopilada el 2026-12-21. Las páginas citadas son las impresas.

- **Su nombre.** «LO 30/2013», la serie y el número de la guía: *Liikenneviraston ohjeita* 30/2013.
- **La columna.** La tabla da otra, «Välttävä» (nivel aceptable), con más fricción, de 0,22 a 30 km/h a 0,08 a 120 km/h, y la Taulukko 5.1 solo la usa en zonas urbanas («taajama»). Steerline toma la menor.
- **Un máximo, por seguridad y comodidad,** que la fricción lateral de cálculo no debe pasar (p. 12). Con el pavimento resbaladizo o helado puede ser menor que el de la tabla, dice la misma página.
- **La relación.** La misma de Steerline: R = v² / (127 · (q + f<sub>s</sub>)), con q el peralte (apartado 5.2.2, p. 33).
- **Los radios de la Taulukko 5.1** (p. 34). Da, por velocidad y peralte de 2 a 6 %, el radio mínimo («Vähimmäisarvo») de esa fórmula, redondeado a los 5, 10, 50 o 100 m. De 40 a 120 km/h, la f de Steerline es la que mejor los da: una centésima más o menos se aleja más. A 30 km/h, donde el redondeo pesa más, cada uno queda a 3,1 m o menos (prueba `lo_30_2013_friction_gives_the_minimum_radii_of_its_table_5_1`, en `crates/steerline_engine/tests/side_friction.rs`).
- **Bajo 30 km/h** Steerline aplica la primera fila, 0,17, por su regla general: la guía no da fila ni regla bajo esa velocidad. En una curva de 15 m sin peralte da 18,0 km/h, como la DG-2018 (véase abajo).
- **Sobre 120 km/h** Steerline aplica la última fila, 0,06, y la nota del cuadro nombra los 120 km/h.

| km/h | 30 | 40 | 50 | 60 | 70 | 80 | 100 | 120 |
|---|---|---|---|---|---|---|---|---|
| f | 0,17 | 0,15 | 0,13 | 0,11 | 0,10 | 0,09 | 0,07 | 0,06 |

## WR-D-24-2 (Polonia)

**Basada en** Ministerstwo Infrastruktury, *Wytyczne projektowania ulic. Część 2: Kształtowanie geometryczne i wyposażenie techniczne*, WR-D-24-2, versión 01, recomendada por el ministro el 27 de julio de 2026 y vigente desde ese día: la fórmula (6.2.1) del apartado 6.2, p. 21, de 30 a 80 km/h. Su coeficiente de fricción es el de *Wytyczne projektowania odcinków dróg zamiejskich. Część 2: Kształtowanie geometryczne*, WR-D-22-2, versión 01, de 23 de enero de 2023: la fórmula (7.1.3), p. 40. Recopilada el 2026-12-21. Las páginas son las de los PDF.

- **Su nombre.** «WR-D-24-2», el de la directriz de calles, de donde salen la fórmula y sus partes. Es de uso voluntario, como las demás directrices WR-D (p. 2).
- **La relación.** La misma de Steerline: R = V² / (127 · (0,925 · n · f + 0,01 · q)), con q el peralte en %. La fricción lateral de Steerline es 0,925 · n · f:
  - f = −0,124 · ln V + 0,8912, el coeficiente de fricción de cálculo («miarodajny współczynnik tarcia»), con V en km/h;
  - 0,925 lo reduce en el sentido transversal;
  - n, la parte que se deja usar de lado: 0,40 a 30 y 40 km/h, 0,35 a 50 km/h y, desde 60 km/h, 0,30 en la clase G y 0,25 en la clase GP.
- **Una sola f por velocidad.** A 60 y 70 km/h, la clase G daría 0,106 y 0,101: Steerline toma la de la clase GP, la menor. Cada fila es la fórmula, redondeada hacia abajo a la milésima (prueba `wr_d_24_2_is_its_formula_rounded_down`, en `crates/steerline_engine/tests/side_friction.rs`).
- **A 80 km/h con más de 5 % de peralte,** el texto baja n a 0,20, pero la Tab. 6.2.2 imprime 360 m con 6 %, el radio que sale con 0,25; con 0,20 serían 405 m. Steerline sigue la tabla.
- **Los radios de la Tab. 6.2.2** (p. 21). Da el radio por velocidad, clase y peralte, de −2,5 a 6 %, y admite redondear hasta un 5 %. Con la f de Steerline salen los de 50 km/h y los de la clase GP a menos de un 2 %, y los de 30 y 40 km/h, redondeados a los 5 m, a menos de 3,4 m (prueba `wr_d_24_2_friction_gives_the_radii_of_its_table_6_2_2`, en el mismo archivo).
- **Solo las calles.** Fuera de las ciudades, la WR-D-22-2 (p. 40) hace que n suba con el peralte (0,20 con el bombeo contrario, y 0,06 · q − 0,02 desde el 2 %), así que su fricción no depende solo de la velocidad y no cabe en una tabla: no está.
- **Bajo 30 km/h** Steerline aplica la primera fila, 0,173, por su regla general: la directriz no da valores bajo esa velocidad. En una curva de 15 m sin peralte da 18,2 km/h (véase abajo).
- **Sobre 80 km/h** Steerline aplica la última fila, 0,080, y la nota del cuadro nombra los 80 km/h.

| km/h | 30 | 40 | 50 | 60 | 70 | 80 |
|---|---|---|---|---|---|---|
| f | 0,173 | 0,160 | 0,131 | 0,088 | 0,084 | 0,080 |

## N-V120 (Noruega)

**Basada en** Statens vegvesen, *Premisser for geometrisk utforming av veger*, guía N-V120:2022, del 21 de diciembre de 2022: la Tabell 2.16.2—1 «Sidefriksjon for ulike fartsgrenser og sikkerhetsfaktorer», fila del factor de seguridad 1,10, de 40 a 110 km/h. Es la guía que explica de dónde salen los radios de la norma N100. Recopilada el 2026-12-22.

- **Su nombre.** «N-V120», el código de la guía.
- **La fila.** La tabla da otra, la del factor de seguridad 1,00, con más fricción, de 0,249 a 40 km/h a 0,079 a 110 km/h. La guía usa el factor 1,0 en las carreteras de 60 y 80 km/h y el 1,1 en las de 90 y 110 km/h (Tabell 6.1.2—1). Steerline toma la menor en todas las velocidades, del lado seguro.
- **Por velocidad límite.** Cada fila es de un límite de velocidad («fartsgrense»), y no cuenta las velocidades que la guía le suma para proyectar (apartado 2.16.1).
- **La relación.** La misma de Steerline: R = V² / (127 · (e<sub>maks</sub> + f<sub>k</sub>)) (fórmulas 3.1.2—1 y 6.1.4—1), con V el límite más la velocidad añadida de cada clase de carretera, 0, 5 o 10 km/h.
- **Los radios mínimos de la N100:2026.** La norma da el de cada clase de carretera nueva, que la guía calcula con esa fórmula y un 8 % de peralte, y redondea hacia arriba a su serie (apartado 6.1.4); el de la mejora de una Hø1, 175 m (Tabell 3.3.4—2, p. 67), lo redondea hacia abajo. Con la f de Steerline salen los de 60 km/h (125 m), 90 km/h (400 m), 100 km/h (550 m) y 110 km/h (800 m). Los de 80 km/h, 250 y 225 m, usan el factor 1,0: con la f de Steerline, menor, saldrían 255 y 226 m (prueba `v120_2022_friction_gives_the_minimum_radii_of_n100`, en `crates/steerline_engine/tests/side_friction.rs`).
- **Bajo 40 km/h** Steerline aplica la primera fila, 0,226, por su regla general: la guía no da fila ni regla bajo esa velocidad. En una curva de 15 m sin peralte da 20,7 km/h (véase abajo).
- **Sobre 110 km/h** Steerline aplica la última fila, 0,072, y la nota del cuadro nombra los 110 km/h.

| km/h | 40 | 50 | 60 | 70 | 80 | 90 | 100 | 110 |
|---|---|---|---|---|---|---|---|---|
| f | 0,226 | 0,204 | 0,178 | 0,165 | 0,143 | 0,119 | 0,098 | 0,072 |

## MOTC 2026 (Taiwán)

**Basada en** 交通部 (Ministerio de Transportes y Comunicaciones de Taiwán, MOTC), 公路路線設計規範 (*Gonglu Luxian Sheji Guifan*, norma de diseño geométrico de carreteras), orden 交綜（一）字第11586004125號, vigente desde el 28 de julio de 2026: la tabla 3.2, p. 3-2, columna de la vía principal (主線), por velocidad de proyecto, de 20 a 120 km/h. Recopilada el 2026-12-22. Las páginas son las de la norma.

- **Su nombre.** «MOTC 2026», la sigla inglesa del ministerio y el año de la norma.
- **La columna.** La de la vía principal, igual a la de las rampas (匝環道) en las velocidades de esta. La tabla da otra, la de los carriles de giro separados de los cruces canalizados (轉向彎道), con más fricción, de 0,350 a 20 km/h a 0,173 a 60 km/h. Steerline toma la menor.
- **La relación.** La misma de Steerline: R = V² / (127 · (e + f<sub>s</sub>)) (apartado 3.5.3, p. 3-7).
- **Los radios de la tabla 3.4** (p. 3-5). Da, por velocidad y peralte máximo del 4 al 10 %, el radio mínimo de esa fórmula, redondeado a los 10 m, o a los 5 m bajo los 100 m. Con la f de Steerline cada uno sale a menos de ese redondeo (prueba `motc_2026_friction_gives_the_minimum_radii_of_its_table_3_4`, en `crates/steerline_engine/tests/side_friction.rs`).
- **Bajo 20 km/h** Steerline aplica la primera fila, 0,180, por su regla general: la norma no da fila ni regla bajo esa velocidad. En una curva de 15 m sin peralte da 18,5 km/h, como la Norma 3.1-IC (véase abajo).
- **Sobre 120 km/h** Steerline aplica la última fila, 0,100, y la nota del cuadro nombra los 120 km/h.

| km/h | 20 | 25 | 30 | 40 | 50 | 60 | 70 | 80 | 90 | 100 | 110 | 120 |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| f | 0,180 | 0,173 | 0,170 | 0,164 | 0,158 | 0,152 | 0,146 | 0,140 | 0,130 | 0,120 | 0,110 | 0,100 |

## Vejregler 2023 (Dinamarca)

**Basada en** Vejdirektoratet (Dirección de Carreteras de Dinamarca), Vejregler, *Grundlag for udformning af trafikarealer* (bases de diseño de las áreas de tráfico), septiembre de 2023, corregido en agosto de 2024 y en diciembre de 2025: la Figur 7.1 «Friktionskoefficienter afhængigt af hastigheden», p. 83, columna «Sidefriktionskoefficient µ<sub>r</sub>», por velocidad de proyecto, de 30 a 130 km/h. Recopilada el 2026-12-22.

- **Su nombre.** «Vejregler 2023», las reglas de vialidad danesas y el año del manual.
- **La columna.** La de la fricción lateral. Las otras dos son la resultante (0,377 a toda velocidad) y la de frenado.
- **La fórmula.** La tabla es, redondeada a la milésima, la fórmula 7.2 del manual (p. 82): µ<sub>r</sub> = 0,28 · e<sup>−0,0096 · V<sub>d</sub></sup>, con V<sub>d</sub> en km/h. El manual la toma del libro de AASHTO de 2011 (prueba `vejregler_2023_is_its_table_7_1_and_its_formula`, en `crates/steerline_engine/tests/side_friction.rs`).
- **Los radios.** Este manual no da radios mínimos de curva: solo sirve la f.
- **Bajo 30 km/h** Steerline aplica la primera fila, 0,210, por su regla general: el manual no da fila bajo esa velocidad. En una curva de 15 m sin peralte da 20,0 km/h (véase abajo).
- **Sobre 130 km/h** Steerline aplica la última fila, 0,080, y la nota del cuadro nombra los 130 km/h.

| km/h | 30 | 40 | 50 | 55 | 60 | 70 | 80 | 90 | 95 | 100 | 110 | 120 | 130 |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| f | 0,210 | 0,191 | 0,173 | 0,165 | 0,157 | 0,143 | 0,130 | 0,118 | 0,112 | 0,107 | 0,097 | 0,088 | 0,080 |

## BC MoTI 2019 (Canadá)

**Basada en** el *BC Supplement to TAC Geometric Design Guide* del Ministry of Transportation and Infrastructure de Columbia Británica, abril de 2019: el apartado 330.01 «Circular Curves», pp. 330-1 y 330-2, por velocidad de proyecto, de 40 a 130 km/h. Es la norma de una provincia; Canadá no tiene una nacional obligatoria, y la guía de la TAC, que el suplemento adopta y completa, es de pago y no se leyó. Recopilada el 2026-12-22.

- **Su nombre.** «BC MoTI 2019», la sigla del ministerio y el año del suplemento.
- **Es una f implícita.** El suplemento no imprime la fricción: dice que la toma de la tabla 3.2.1 de la guía de la TAC. Imprime, por velocidad y peralte máximo, el factor z de su fórmula de peraltes, z = 1 / e<sub>máx</sub> − 1 / (e + f)<sub>máx</sub> (Table 330.B, p. 330-2). De cada z sale una f, a la centésima, y es la misma con el 6 y con el 8 % de peralte (prueba `bc_moti_2019_is_its_table_330_b`, en `crates/steerline_engine/tests/side_friction.rs`).
- **La relación.** La misma de Steerline: e + f = V² / (127 · R) (p. 330-2).
- **Los radios de la Table 330.A** (p. 330-1). Da el radio mínimo rural por velocidad, con el 6 y con el 8 % de peralte, redondeado. Con la f de Steerline cada uno sale a menos de 10 m (prueba `bc_moti_2019_friction_gives_the_minimum_radii_of_its_table_330_a`).
- **Bajo 40 km/h** Steerline aplica la primera fila, 0,17, por su regla general: el suplemento no da fila bajo esa velocidad. En una curva de 15 m sin peralte da 18,0 km/h, como la DG-2018 (véase abajo).
- **Sobre 130 km/h** Steerline aplica la última fila, 0,08, y la nota del cuadro nombra los 130 km/h.

| km/h | 40 | 50 | 60 | 70 | 80 | 90 | 100 | 110 | 120 | 130 |
|---|---|---|---|---|---|---|---|---|---|---|
| f | 0,17 | 0,16 | 0,15 | 0,15 | 0,14 | 0,13 | 0,12 | 0,10 | 0,09 | 0,08 |

## RDM 1.3 (Kenia)

**Basada en** el *Road Design Manual*, volumen 1, *Geometric Design*, parte 3, *Geometric Design of Highways, Rural and Urban Roads* (RDM 1.3), del Ministry of Roads and Transport de Kenia, 2025: la Table 3.14 «Friction Factors», p. 44, fila «Side friction factors», «Paved», por velocidad de proyecto, de 25 a 120 km/h. Recopilada el 2026-12-22.

- **Su nombre.** «RDM 1.3», el código que lleva el tomo: volumen 1, parte 3.
- **La tabla.** La de las carreteras pavimentadas. En las no pavimentadas, la misma tabla da menos, de 0,16 a 25 km/h a 0,09 a 100 km/h y más: en una de ellas, la casilla **Fricción lateral** acepta ese valor.
- **Las dos f del manual.** La fórmula del manual, que es la de Steerline (Equation 5.1, p. 91), remite para f a esta tabla. Su Table 5.1 «Minimum Radii for Horizontal Curves for Paved Roads» (p. 93) lleva además una fila propia, con 0,01 más a 70 km/h (0,15) y a 100 km/h (0,11), 0,16 a 65 km/h, 0,13 a 85 km/h y el 0,21 a 30 km/h, y no a 25. Steerline toma la menor de las dos (lado seguro). Con ella, los radios de la Table 5.1 salen a menos de 5 m, su redondeo, y mayores a 65, 70, 85 y 100 km/h: a 100 km/h, con un 4 % de peralte, 562 m en vez de 525 (prueba `rdm_1_3_friction_never_gives_a_smaller_radius_than_its_table_5_1`, en `crates/steerline_engine/tests/side_friction.rs`).
- **Bajo 25 km/h** Steerline aplica la primera fila, 0,21, por su regla general: el manual no da fila bajo esa velocidad. En una curva de 15 m sin peralte da 20,0 km/h, como las Vejregler (véase abajo).
- **Sobre 120 km/h** Steerline aplica la última fila, 0,09, y la nota del cuadro nombra los 120 km/h.

| km/h | 25 | 40 | 50 | 60 | 70 | 80 | 90 | 100 | 110 | 120 |
|---|---|---|---|---|---|---|---|---|---|---|
| f | 0,21 | 0,19 | 0,17 | 0,16 | 0,14 | 0,13 | 0,12 | 0,10 | 0,10 | 0,09 |

## MOPC 2019 (Paraguay)

**Basada en** el *Manual de Carreteras del Paraguay*, revisión 2019, unidad 3, volumen 3.1 «Diseño Geométrico Vial», del MOPC (Ministerio de Obras Públicas y Comunicaciones), aprobado por la Resolución MOPC 1692/19: la Tabla 3.1_18 «Radios mínimos absolutos en curvas horizontales», p. 89, columna f, por velocidad de proyecto, de 30 a 120 km/h. Recopilada el 2026-12-22.

- **Su nombre.** «MOPC 2019», el ministerio que publica el manual y el año de su revisión.
- **De dónde sale.** De las dos fórmulas de la Tabla 3.1_17 (p. 89): f = 0,265 − V / 602,4 en los caminos secundarios y terciarios, de 30 a 80 km/h, y f = 0,193 − V / 1134 en las carreteras primarias, de 80 a 120 km/h. La relación del radio es la de Steerline.
- **A 80 km/h** la tabla da dos valores: 0,132 en los caminos secundarios y terciarios y 0,122 en las carreteras primarias. Steerline toma el menor (lado seguro).
- **Los radios de la tabla.** Con la f de Steerline y el peralte máximo de cada fila (7 y 8 %), los radios salen a menos de 5 m de los impresos, su redondeo; a 120 km/h, el manual sube de 679 a 700 m (prueba `mopc_2019_is_its_table_3_1_18`, en `crates/steerline_engine/tests/side_friction.rs`).
- **Las intersecciones.** La Tabla 3.1_51 «Radios mínimos absolutos en intersecciones canalizadas» (p. 191) admite más, solo «en casos extremos, obligados por el espacio disponible»: de 0,31 a 25 km/h a 0,16 a 65 km/h. En una de ellas, la casilla **Fricción lateral** acepta ese valor.
- **Bajo 30 km/h** Steerline aplica la primera fila, 0,215, por su regla general: la tabla no da fila bajo esa velocidad. En una curva de 15 m sin peralte da 20,2 km/h (véase abajo).
- **Sobre 120 km/h** Steerline aplica la última fila, 0,087, y la nota del cuadro nombra los 120 km/h.

| km/h | 30 | 40 | 50 | 60 | 70 | 80 | 90 | 100 | 110 | 120 |
|---|---|---|---|---|---|---|---|---|---|---|
| f | 0,215 | 0,198 | 0,182 | 0,165 | 0,149 | 0,122 | 0,114 | 0,105 | 0,096 | 0,087 |

## PDGJ 2021 (Indonesia)

**Basada en** la *Pedoman Desain Geometrik Jalan* (PDGJ), Pedoman No. 13/P/BM/2021, de Bina Marga, la dirección de carreteras de Indonesia: la Tabel 5-18 «Rmin lengkung horizontal berdasarkan emax dan f yang ditentukan», p. 96, columna «Kekesatan samping (f)», por velocidad de proyecto, de 20 a 120 km/h. Recopilada el 2026-12-24.

- **Su nombre.** «PDGJ 2021», la sigla de la guía y su año.
- **Las otras f de la guía.** Bajo 80 km/h la tabla es la menor: la curva de su Gambar 5-17 (p. 96) va más arriba, con unos 0,35 a 20 km/h, y su texto (5.4.2.6, p. 95) dice «sekitar 0,15» a 70 km/h, donde la tabla da 0,14. Entre 90 y 110 km/h la curva pasa algo por debajo, con unos 0,115 a 100 km/h y 0,10 a 110, donde la tabla da 0,12 y 0,11. Rige la tabla, con la que la guía calcula sus radios mínimos.
- **Los radios de la tabla.** Con esa f, la fórmula de Steerline da los radios mínimos de la misma tabla a 2,5 m o menos (prueba `pdgj_2021_is_its_table_5_18`, en `crates/steerline_engine/tests/side_friction.rs`).
- **Las intersecciones.** La guía de intersecciones de la misma dirección (*Perencanaan Teknis Geometrik Simpang*, Pedoman No. 08/P/BM/2024, Tabel 18, p. 44) admite más en los ramales de giro: de 0,34 a 20 km/h a 0,16 a 80 km/h. En uno de ellos, la casilla **Fricción lateral** acepta ese valor.
- **Bajo 20 km/h** Steerline aplica la primera fila, 0,18, por su regla general. En una curva de 15 m sin peralte da 18,5 km/h, como la Norma 3.1-IC.
- **Sobre 120 km/h** Steerline aplica la última fila, 0,09, y la nota del cuadro nombra los 120 km/h.

| km/h | 20 | 30 | 40 | 50 | 60 | 70 | 80 | 90 | 100 | 110 | 120 |
|---|---|---|---|---|---|---|---|---|---|---|---|
| f | 0,18 | 0,17 | 0,17 | 0,16 | 0,15 | 0,14 | 0,14 | 0,13 | 0,12 | 0,11 | 0,09 |

## Hanchayot 2020 (Israel)

**Basada en** dos directrices de Israel, en una sola tabla, por velocidad de proyecto, de 30 a 120 km/h. Recopilada el 2026-12-24.

- **Hasta 50 km/h, las de calles urbanas:** Ministerios de Construcción y Vivienda y de Transporte, *Hanchayot le-tichnun rechovot be-arim: tnuat rechev menoi* (הנחיות לתכנון רחובות בערים – תנועת רכב מנועי), 2.ª edición, octubre de 2020: tabla 4.4 «הרדיוס המזערי בעקומים אופקיים ברחובות עירוניים», p. 102, fila «גורם החיכוך הצידי».
- **Desde 60 km/h, las de carreteras interurbanas:** Netivei Israel, *Hanchayot le-techen geometri shel drachim bein-ironiyot* (הנחיות לתכן גיאומטרי של דרכים בין-עירוניות), tomo 1, capítulo 5, abril de 2018: tabla 5.1 «ערכי תכן לפרמטרים הבסיסיים בעקום אופקי למהירויות התכן השונות», p. 5-3, fila «גורם החיכוך הצידי f».
- **Su nombre.** «Hanchayot» significa «directrices», y 2020 es el año de las de calles urbanas, las de los vehículos de diseño.
- **Donde se tocan,** las dos dan lo mismo. La tabla urbana tiene otra columna, la de 70 km/h, con 0,13, como la interurbana. Sobre 50 km/h, la urbana calcula con 10 km/h más que la velocidad objetivo de la calle (p. 101), y a 80 km/h la interurbana da también 0,13.
- **Una tabla de la misma serie las une así.** El tomo 3 de las interurbanas, el de los enlaces (octubre de 2018), da para los ramales una sola fila, de 30 a 100 km/h: tabla 5.5 «הגבהות רוחביות מרביות ורדיוסים אופקיים מזעריים ברמפות», p. 5-15. Son estos mismos valores, y a 40 km/h, 0,1825, el que Steerline interpola.
- **Los radios de las dos tablas.** Las dos usan la fórmula de Steerline (pp. 101 y 5-3). Con esta f salen, a menos de 5 m, los radios mínimos de la urbana con un 5 y un 12 % de peralte, todos los de la interurbana y los de los ramales (prueba `hanchayot_2020_is_its_two_tables`, en `crates/steerline_engine/tests/side_friction.rs`).
- **Con el bombeo contrario,** −2 %, la urbana solo cuenta con el 70 % de su fricción (nota de la tabla 4.4): 0,136 a 30 km/h y 0,119 a 50. En una curva así, la casilla **Fricción lateral** acepta ese valor.
- **El pavimento.** La interurbana da sus valores para las mezclas asfálticas de los tipos S y SMA (nota de la tabla 5.1).
- **Bajo 30 km/h** Steerline aplica la primera fila, 0,195, por su regla general. En una curva de 15 m sin peralte da 19,3 km/h (véase abajo).
- **Sobre 120 km/h** Steerline aplica la última fila, 0,09, y la nota del cuadro nombra los 120 km/h.

| km/h | 30 | 50 | 60 | 70 | 80 | 90 | 100 | 110 | 120 |
|---|---|---|---|---|---|---|---|---|---|
| f | 0,195 | 0,17 | 0,16 | 0,13 | 0,13 | 0,11 | 0,10 | 0,09 | 0,09 |

## Red Book 2000 (Sudáfrica)

**Basada en** las *Guidelines for Human Settlement Planning and Design*, el «Red Book», volumen 2, capítulo 7, *Roads: Geometric design and layout planning*, del Department of Housing y el CSIR de Sudáfrica (2000, reimpresión de 2005): la Table 7.12 «Minimum radii for horizontal curves (m)», p. 14, columna «Side friction factor (f)», por velocidad de proyecto, de 30 a 120 km/h. Recopilada el 2026-12-24.

- **Su nombre.** «Red Book 2000», como llaman en Sudáfrica a esta guía, y el año de su edición.
- **No es la edición vigente.** En 2019 la reemplazó *The Neighbourhood Planning and Design Guide*, del Department of Human Settlements, que no trae fricción lateral.
- **Para vías urbanas.** La tabla no da filas a 90 ni a 110 km/h. Steerline toma ahí el punto medio entre las dos vecinas: 0,135 y 0,12.
- **Los radios de la tabla.** La guía usa la fórmula de Steerline. Con esa f salen los 44 radios de la misma tabla: 41, redondeados a los 5 m de arriba, como dice la página, y tres, al múltiplo más cercano, hasta 0,8 m por debajo (prueba `red_book_2000_is_its_table_7_12`, en `crates/steerline_engine/tests/side_friction.rs`).
- **La tabla anterior.** La UTG 1, *Geometric design of urban arterial roads* (borrador, 1986, Table 9.1, p. 39), da 0,01 menos a 50 y a 60 km/h, y 0,13 a 90 km/h. Se toma la del Red Book, que es posterior y es la misma guía de los vehículos.
- **Bajo 30 km/h** Steerline aplica la primera fila, 0,19, por su regla general. En una curva de 15 m sin peralte da 19,0 km/h (véase abajo).
- **Sobre 120 km/h** Steerline aplica la última fila, 0,11, y la nota del cuadro nombra los 120 km/h.

| km/h | 30 | 40 | 50 | 60 | 70 | 80 | 100 | 120 |
|---|---|---|---|---|---|---|---|---|
| f | 0,19 | 0,18 | 0,17 | 0,16 | 0,15 | 0,14 | 0,13 | 0,11 |

## RDG 2023 (Ghana)

**Basada en** la *Ghana Road Design Guide 2023* (RDG 2023) del Ministry of Roads and Highways de Ghana: la Table 7.2 «Side friction factor used for design», p. 7-17, fila «Side friction factor (f)», por velocidad de proyecto, de 20 a 120 km/h. Recopilada el 2026-12-24.

- **Su nombre.** «RDG 2023», la sigla de la guía y su año.
- **Bajo 40 km/h** la tabla da un solo valor, 0,15, para «Less than 40». La curva «Ghana» de la Figure 7.12, en la misma página, es llana de 20 a 40 km/h, y la Table 7.1 (p. 7-16) usa ese valor a 20, 30 y 40 km/h: por eso la tabla de Steerline parte en 20 km/h.
- **Es la misma que la japonesa,** «Kozorei», valor por valor. La guía se preparó con la cooperación de la JICA, la agencia japonesa, y nombra entre sus fuentes el reglamento japonés de trazado y su comentario (p. iii).
- **Las otras f de la guía.** La Table 7.1 calcula los radios mínimos absolutos, con un 9 % de peralte, con 0,13, 0,12 y 0,12 a 80, 100 y 120 km/h, de 0,01 a 0,02 más que la Table 7.2; hasta 60 km/h las dos son iguales. Sus radios deseables, con un 5 %, usan de 0,09 a 0,06. El capítulo de seguridad vial (p. 5-72) da por aceptables de 0,33 a 50 km/h a 0,12 a 100, y la página de la Table 7.2 cita como límite los 0,09 de AASHTO a 120 km/h, donde la tabla da 0,10. Rige la 7.2, la que la guía recomienda para el diseño.
- **Los radios de la guía.** Con la f de la Table 7.1, la fórmula de Steerline da sus radios mínimos absolutos a menos de 5 m (prueba `rdg_2023_is_its_table_7_2`, en `crates/steerline_engine/tests/side_friction.rs`). Con la de la 7.2 salen mayores desde 80 km/h: 240, 394 y 597 m, frente a los 230, 370 y 540 impresos.
- **Los ramales de los enlaces.** Bajo 80 km/h, la guía admite en ellos radios menores (Table 9.11, p. 9-101), sin imprimir su fricción. La que sale de ellos con su peralte máximo, un 9 %, es de 0,24 a 25 km/h, de 0,26 a 30 y de 0,17 a 60; a 80 km/h es de 0,13, la de la Table 7.1. En uno de ellos, la casilla **Fricción lateral** acepta otro valor.
- **Bajo 20 km/h** Steerline aplica la primera fila, 0,15, por su regla general. En una curva de 15 m sin peralte da 16,9 km/h, como la japonesa (véase abajo).
- **Sobre 120 km/h** Steerline aplica la última fila, 0,10, y la nota del cuadro nombra los 120 km/h.

| km/h | 20 | 30 | 40 | 50 | 60 | 80 | 100 | 120 |
|---|---|---|---|---|---|---|---|---|
| f | 0,15 | 0,15 | 0,15 | 0,14 | 0,13 | 0,12 | 0,11 | 0,10 |

## SOPTRAVI 1996 (Honduras)

**Basada en** el *Manual de Carreteras* de Honduras, tomo 3, *Instrucciones de Diseño*, de la Secretaría de Obras Públicas, Transporte y Vivienda (SOPTRAVI), diciembre de 1996: la Tabla 3-I-6 «Radios mínimos absolutos», capítulo I, p. 11, fila «Fricción Lateral», por velocidad directriz, de 30 a 100 km/h. Recopilada el 2026-12-24.

- **Su nombre.** «SOPTRAVI 1996», la sigla de la secretaría que publicó el manual y el año de su edición.
- **A 90 km/h** la tabla imprime «13», sin el cero ni el punto. Es 0,13: con ese valor salen los nueve radios de su columna, y con 0,12 o 0,14 se apartarían más de 11 m.
- **Los radios de la tabla.** El manual usa la fórmula de Steerline (p. 8) y la misma f con sus nueve peraltes, de 2 a 10 %. Con ella salen sus 72 radios, a 0,5 m o menos (prueba `soptravi_1996_is_its_table_3_i_6`, en `crates/steerline_engine/tests/side_friction.rs`).
- **Son máximos.** El manual recomienda usar valores menores (p. 8), y en sus radios deseables pide menos de la mitad (p. 12).
- **Las intersecciones.** El manual dice que en ellas los conductores aceptan una fricción mayor que en un tramo de ruta con el mismo radio (p. 111), y no da cifras.
- **Bajo 30 km/h** Steerline aplica la primera fila, 0,18, por su regla general. En una curva de 15 m sin peralte da 18,5 km/h, como la Norma 3.1-IC.
- **Sobre 100 km/h** Steerline aplica la última fila, 0,13, y la nota del cuadro nombra los 100 km/h.

| km/h | 30 | 40 | 50 | 60 | 70 | 80 | 90 | 100 |
|---|---|---|---|---|---|---|---|---|
| f | 0,18 | 0,17 | 0,16 | 0,15 | 0,15 | 0,14 | 0,13 | 0,13 |

## HHShN 32-01 (Armenia)

**Basada en** las normas de construcción de carreteras de Armenia, ՀՀՇՆ 32-01-2022 «Ավտոմոբիլային ճանապարհներ» (*Avtomobilayin chanaparhner*), del Comité de Desarrollo Urbano, texto consolidado vigente desde el 20 de febrero de 2025: la tabla 7 (punto 31), fila «Լայնական ուժի գործակից» (coeficiente de fuerza transversal), por velocidad de proyecto, de 40 a 150 km/h. Recopilada el 2026-12-24. El documento no tiene páginas fijas: se citan sus puntos y sus tablas.

- **Su nombre.** «HHShN 32-01», el código de la norma en letras latinas.
- **La relación.** La misma de Steerline: la fórmula (1) del punto 31, R = V² / (127 · (μ ± i)), con i el peralte.
- **Los radios mínimos de la tabla 6.** Con esta f y un 6 % de peralte, el mayor de la tabla 17, la fórmula da a menos de un 10 % los de los tramos accidentados y de montaña, de 40 a 100 km/h. A 120 y 150 km/h la tabla 6 los imprime más cortos, 600 y 1000 m, donde la fórmula da 756 y 1265: Steerline sigue la tabla 7 (prueba `hhshn_32_01_is_its_table_7`, en `crates/steerline_engine/tests/side_friction.rs`).
- **Las calles.** La norma rige fuera de los poblados (puntos 1 y 2). Para las calles y los caminos de las ciudades y de los poblados rurales, las reglas ՀՀԿՆ 30-101-2025, de uso voluntario, usan la misma fórmula con otra tabla (punto 65, tabla 9): 0,01 menos de 40 a 60 km/h, con 0,17, 0,16 y 0,15; 0,18 a 30 km/h y menos, y lo mismo desde 70 km/h. En una calle, la casilla **Fricción lateral** acepta ese valor.
- **Bajo 40 km/h** Steerline aplica la primera fila, 0,18, por su regla general: es también el valor de las calles a 30 km/h y menos. En una curva de 15 m sin peralte da 18,5 km/h, como la Norma 3.1-IC.
- **Sobre 150 km/h** Steerline aplica la última fila, 0,08, y la nota del cuadro nombra los 150 km/h.

| km/h | 40 | 50 | 60 | 70 | 80 | 90 | 100 | 120 | 150 |
|---|---|---|---|---|---|---|---|---|---|
| f | 0,18 | 0,17 | 0,16 | 0,15 | 0,14 | 0,13 | 0,12 | 0,09 | 0,08 |

## ANE 2019 (Mozambique)

**Basada en** el *Manual de Dimensionamento Geométrico* de la Administração Nacional de Estradas (ANE) de Mozambique, 2019, por velocidad, de 30 a 120 km/h: la Tabela 4-3 «Factores de fricção», p. 45, fila «Factores de atrito lateral», «Revestida», y, donde da menos, la fila «Factor de atrito lateral (f)» de la Tabela 5-1 «Raios mínimos de curvas horizontais para estradas revestidas (m)», p. 53. Recopilada el 2026-12-24.

- **Su nombre.** «ANE», las siglas de la administración de carreteras, porque el manual no lleva código, y su año.
- **La tabla.** La de las carreteras pavimentadas. En las no pavimentadas, la Tabela 4-3 da menos, de 0,165 a 30 km/h a 0,09 a 110 km/h, y lo mismo a 120. La Tabela 5-2 (p. 53), la de sus radios mínimos, baja algo más a 60, 80 y 100 km/h: 0,12, 0,10 y 0,09. En una de ellas, la casilla **Fricción lateral** acepta ese valor.
- **Las dos f del manual.** La fórmula del manual, que es la de Steerline (Equação 5.1, p. 52), remite para f a la sección de la Tabela 4-3. La Tabela 5-1, la de los radios mínimos, lleva además una fila propia: 0,15 y no 0,14 a 70 km/h, 0,11 y no 0,10 a 100 km/h, y 0,09 y no 0,095 a 120 km/h. Steerline toma la menor de las dos (lado seguro). A 85 km/h, que solo está en la Tabela 5-1, con 0,13, la interpolación da 0,125.
- **Los radios de la Tabela 5-1.** Con esta f salen a lo más 8,3 m menores que los impresos: a 60 km/h y con un 4 % de peralte, 142 m, y no 150. Esos 150 m corresponden a una f de 0,15, y las dos tablas dan 0,16. También salen mayores, hasta 62 m: a 120 km/h y con un 4 %, 872 m, y no 810, que corresponden a una f de 0,10 (prueba `ane_2019_against_the_radii_of_its_table_5_1`, en `crates/steerline_engine/tests/side_friction.rs`).
- **Las curvas del apéndice D.** La Figura D2 (p. 268) reúne las de varios investigadores, de 1938 a 1949. Las más bajas dan unos 0,16 a 40 y a 50 km/h y 0,15 a 60: menos que las dos tablas. El manual las da como ilustración (apartado 4.3.2, p. 44), y rigen sus tablas.
- **Bajo 30 km/h** Steerline aplica la primera fila, 0,21, por su regla general. En una curva de 15 m sin peralte da 20,0 km/h, como el RDM 1.3.
- **Sobre 120 km/h** Steerline aplica la última fila, 0,09, y la nota del cuadro nombra los 120 km/h.

| km/h | 30 | 40 | 50 | 60 | 70 | 80 | 90 | 100 | 110 | 120 |
|---|---|---|---|---|---|---|---|---|---|---|
| f | 0,21 | 0,19 | 0,17 | 0,16 | 0,14 | 0,13 | 0,12 | 0,10 | 0,10 | 0,09 |

## HDM 2023 (California, EE. UU.)

**Basada en** California Department of Transportation (Caltrans), *Highway Design Manual* (HDM), 7.ª edición, capítulo 200 (septiembre de 2023): la tabla de la Figure 202.2 «Maximum Comfortable Speed on Horizontal Curves», p. 200-18, «Side Friction Factor “f”», por velocidad, de 20 a 80 millas por hora. Recopilada el 2026-12-24.

- **Su nombre.** «HDM 2023», la sigla del manual y el año del capítulo. Es la tabla de un estado; la de Estados Unidos es la de AASHTO (arriba).
- **Es la de AASHTO en millas por hora.** Desde 32 km/h, la de AASHTO en km/h no se aparta de ella más de 0,007 (prueba `hdm_2023_is_aashto_in_miles_per_hour`, en `crates/steerline_engine/tests/side_friction.rs`). Bajo esa velocidad sí: California se queda en 0,27, y AASHTO sube hasta 0,40 a 15 km/h.
- **Las velocidades.** Van en km/h, redondeadas a la décima: 1 milla son 1,609344 km. La f no se toca.
- **Qué mide.** Un límite de comodidad: la velocidad máxima de la figura es aquella en que la incomodidad de la curva se hace evidente para el conductor (Index 202.2, p. 200-11). Los mismos factores valen para pavimento flexible y rígido (Index 202.1, p. 200-10).
- **La relación.** La misma de Steerline, en pies y millas por hora: e + f = 0,067 · V² / R (p. 200-10).
- **Los radios mínimos del manual** (Tables 202.2A a 202.2E, pp. 200-13 a 200-17), con un 4, 6, 8, 10 y 12 % de peralte máximo, salen con esta f de un 0,1 a un 0,8 % por encima (prueba `hdm_2023_is_its_figure_202_2`). También los de 35 y 45 millas por hora, que la tabla no da y Steerline interpola. A 25, el manual usa 0,23 y la interpolación da 0,235: los cuatro radios de esa velocidad salen de un 1,0 a un 1,6 % por debajo.
- **Bajo 32 km/h** Steerline aplica la primera fila, 0,27, por su regla general. El manual da un radio más lento, el de 15 millas por hora con un 8 % de peralte, 38 pies, que supone una f de 0,31 a 0,32: Steerline pide allí uno mayor. En una curva de 15 m sin peralte da 22,7 km/h.
- **Sobre 129 km/h** Steerline aplica la última fila, 0,08, y la nota del cuadro nombra los 128,7 km/h.

| Millas por hora | 20 | 30 | 40 | 50 | 55 | 60 | 65 | 70 | 75 | 80 |
|---|---|---|---|---|---|---|---|---|---|---|
| km/h | 32,2 | 48,3 | 64,4 | 80,5 | 88,5 | 96,6 | 104,6 | 112,7 | 120,7 | 128,7 |
| f | 0,27 | 0,20 | 0,16 | 0,14 | 0,13 | 0,12 | 0,11 | 0,10 | 0,09 | 0,08 |

## RGDM 2011 (Tanzania)

**Basada en** el *Road Geometric Design Manual* (RGDM) del Ministry of Works de Tanzania, edición de 2011 (prefacio de mayo de 2012): la Table 6-4 «Side friction factors for different design speeds», p. 6.9, columna «Limiting value of f», por velocidad de proyecto, de 30 a 120 km/h. Recopilada el 2026-12-24.

- **Su nombre.** «RGDM 2011», la sigla del manual y el año de su edición.
- **De dónde sale.** El manual la toma del de Uganda («Source: UGDM»). De 30 a 120 km/h es igual, valor por valor, a la PDGJ 2021 de Indonesia, que agrega 20 km/h, y a la DG-2018 del Perú, que agrega 130 km/h.
- **Los radios del manual.** La fórmula es la de Steerline (p. 6.9). Con esta f salen a 0,6 m o menos 18 de los 20 radios mínimos absolutos de su Table 6-5 (p. 6.10), los de las carreteras con capa bituminosa con un 8 y un 6 % de peralte. Los otros dos, con un 6 %, a 100 y a 120 km/h, la tabla los sube a la decena: imprime 440 y 760 m, y salen 437,4 y 755,9 (prueba `rgdm_2011_is_its_table_6_4`, en `crates/steerline_engine/tests/side_friction.rs`).
- **Los ramales de los enlaces** toman los mismos radios mínimos (apartado 8.8.4, p. 8.24).
- **El ripio.** El manual le da un peralte máximo, 6 % (p. 6.10), pero no una fricción. En un camino así, la casilla **Fricción lateral** acepta el valor que fije el proyecto.
- **Bajo 30 km/h** Steerline aplica la primera fila, 0,17, por su regla general. En una curva de 15 m sin peralte da 18,0 km/h, como la DG-2018 (véase abajo).
- **Sobre 120 km/h** Steerline aplica la última fila, 0,09, y la nota del cuadro nombra los 120 km/h.

| km/h | 30 | 40 | 50 | 60 | 70 | 80 | 90 | 100 | 110 | 120 |
|---|---|---|---|---|---|---|---|---|---|---|
| f | 0,17 | 0,17 | 0,16 | 0,15 | 0,14 | 0,14 | 0,13 | 0,12 | 0,11 | 0,09 |

## RDA 2019 (Zambia)

**Basada en** el *Low Volume Roads Manual*, volumen 2, *Geometric Design and Road Safety*, del Ministry of Housing and Infrastructure Development y la Road Development Agency (RDA) de Zambia, noviembre de 2019: la Table A1-2 «Friction factors», p. A 6-18, fila «Side friction», «Paved», por velocidad de proyecto, de 30 a 120 km/h. Recopilada el 2026-12-24.

- **Su nombre.** «RDA 2019», las siglas de la agencia de carreteras, porque el manual no lleva código, y su año.
- **La tabla.** La general del manual, la de los caminos rurales pavimentados, entera, sin mezclarla con otra. En los no pavimentados, la misma tabla da menos, de 0,165 a 30 km/h a 0,09 a 110 y a 120 km/h: en uno de ellos, la casilla **Fricción lateral** acepta ese valor.
- **En una calle,** el manual usa otra fila, la de sus radios mínimos urbanos (Table 7-9, p. B 7-9), de 30 a 80 km/h: 0,19, 0,18, 0,17, 0,16, 0,15 y 0,14. Da menos que la general a 30 km/h (0,19, y no 0,21) y a 40 km/h (0,18, y no 0,19): a esas velocidades, en una calle, escriba el valor menor en la casilla **Fricción lateral**. A 50 y a 60 km/h da lo mismo, y a 70 y a 80, 0,01 más.
- **Los radios mínimos rurales** (Table A2-1, p. A 6-23) llevan también su propia fila. Es la misma, salvo 0,15, y no 0,14, a 70 km/h, y 0,11, y no 0,10, a 100 km/h. Añade 0,13 a 85 km/h, donde la interpolación da 0,125.
- **Los 60 radios que imprimen las dos tablas.** La fórmula del manual (p. B 7-9) es la de Steerline. Con la f de la tabla general salen a lo más 8,3 m menores que los impresos: a 60 km/h y con un 4 % de peralte, 142 m, y no 150, que corresponden a una f de 0,15. También salen mayores: a 100 km/h, de 22 a 42 m más que los de la Table A2-1 (prueba `rda_2019_against_the_radii_of_its_tables`, en `crates/steerline_engine/tests/side_friction.rs`).
- **Bajo 30 km/h** Steerline aplica la primera fila, 0,21, por su regla general. En una curva de 15 m sin peralte da 20,0 km/h, como el RDM 1.3 (véase abajo). Con los 0,19 de las calles serían 19,0 km/h.
- **Sobre 120 km/h** Steerline aplica la última fila, 0,095, y la nota del cuadro nombra los 120 km/h.

| km/h | 30 | 40 | 50 | 60 | 70 | 80 | 90 | 100 | 110 | 120 |
|---|---|---|---|---|---|---|---|---|---|---|
| f | 0,21 | 0,19 | 0,17 | 0,16 | 0,14 | 0,13 | 0,12 | 0,10 | 0,10 | 0,095 |

## LVRM 2020 (Malaui)

**Basada en** el *Low Volume Roads Manual*, volumen 2, *Geometric Design and Road Safety*, del Ministry of Transport and Public Works y la Roads Authority de Malaui (julio de 2020): la Table A1-2 «Friction factors», p. A 6-17, fila «Side friction», «Paved», por velocidad de proyecto, de 30 a 120 km/h. Recopilada el 2026-12-24.

- **Su nombre.** «LVRM 2020», las siglas del título del manual, que no lleva código, y su año.
- **Para qué es.** Para los caminos y las calles de poco tránsito. En la red principal, el manual remite al código de carreteras troncales de la SATCC (1998; p. A 3-5), que no se leyó.
- **La tabla.** La de los caminos pavimentados. En los no pavimentados, la misma tabla da menos, de 0,165 a 30 km/h a 0,09 a 110 y 120 km/h: en uno de ellos, la casilla **Fricción lateral** acepta ese valor. En las calles sin pavimentar, la Table 7-10 (p. B 7-10) imprime a 60, 70 y 80 km/h las f de las pavimentadas, 0,16, 0,15 y 0,14, pero sus radios mínimos corresponden a 0,12, 0,11 y 0,10, las que conviene escribir en esa casilla.
- **Las otras f del manual.** Sus dos tablas de radios mínimos para vías pavimentadas llevan cada una su propia f, y Steerline no las mezcla con la general:
  - la de las calles urbanas (Table 7-9, p. B 7-9, de 30 a 80 km/h) da menos a 30 y 40 km/h, 0,19 y 0,18, y más a 70 y 80, 0,15 y 0,14. En una calle, la casilla **Fricción lateral** acepta esos valores;
  - la de los caminos rurales (Table A2-1, p. A 6-22, de 30 a 100 km/h) da más a 70 km/h, 0,15, y a 100, 0,11. A 85 km/h, que la general no trae, da 0,13, y la interpolación, 0,125.
- **Los radios mínimos del manual.** La fórmula del manual es la de Steerline (Equation A2.1, p. A 6-22, y p. B 7-9). Con la f general, los radios rurales salen a lo más 8,3 m menores que los impresos: 142 m, y no 150, a 60 km/h y con un 4 % de peralte. Esos 150 m corresponden a una f de 0,15, y las tres tablas dan 0,16. Los urbanos salen a lo más 7,7 m menores: 37 m, y no 45, a 30 km/h y con el bombeo contrario, −2 %. Donde esas tablas dan más f, 15 de los 20 radios salen mayores, hasta 42 m, y los otros cinco, hasta 5,7 m menores (prueba `lvrm_2020_against_the_radii_of_its_two_tables`, en `crates/steerline_engine/tests/side_friction.rs`).
- **Bajo 30 km/h** Steerline aplica la primera fila, 0,21, por su regla general. En una curva de 15 m sin peralte (véase abajo) da 20,0 km/h, como el RDM 1.3.
- **Sobre 120 km/h** Steerline aplica la última fila, 0,095, y la nota del cuadro nombra los 120 km/h.

| km/h | 30 | 40 | 50 | 60 | 70 | 80 | 90 | 100 | 110 | 120 |
|---|---|---|---|---|---|---|---|---|---|---|
| f | 0,21 | 0,19 | 0,17 | 0,16 | 0,14 | 0,13 | 0,12 | 0,10 | 0,10 | 0,095 |

## ERA 2013 (Etiopía)

**Basada en** el *Geometric Design Manual – 2013* de la Ethiopian Roads Authority (ERA), la administración de carreteras de Etiopía, por velocidad de proyecto, de 20 a 120 km/h: la Table 8-1 «Minimum Radii for Horizontal Curves for Paved Roads», p. 8-11, fila «Side Friction Factor (f)», y, donde da menos, la Table B-1 «Friction factors for paved roads» de su apéndice B, p. B-2, fila «Side Friction Factor». Recopilada el 2026-12-24.

- **Su nombre.** «ERA», las siglas de la administración de carreteras, porque el manual no lleva código, y su año.
- **La tabla.** La de las carreteras pavimentadas, con la misma f para los cuatro peraltes de la Table 8-1, de 4 a 10 %. El manual no recomienda subirla en las ciudades (p. B-2). En las no pavimentadas, la Table 8-2 (p. 8-11) da menos, de 0,19 a 20 km/h a 0,09 a 100 km/h, y la Table B2 del apéndice B (p. B-2), 0,005 menos todavía a 20 y a 50 km/h: para una de esas carreteras, la casilla **Fricción lateral** acepta ese valor.
- **Las dos f del manual.** La Table 8-1, la de los radios mínimos, lleva su propia fila, y el apéndice B dice que los valores que usa el manual son los de su Table B-1. Esta da 0,215 y no 0,22 a 25 km/h, 0,205 y no 0,21 a 30, 0,185 y no 0,19 a 40, y 0,155 y no 0,16 a 60. A 70, 85, 100 y 120 km/h da de 0,005 a 0,015 más, y no tiene columna de 80. Steerline toma la menor de las dos (lado seguro): hasta 60 km/h, la de la Table B-1, y desde 70, la de la Table 8-1.
- **Los radios de la Table 8-1.** La fórmula del manual es la de Steerline (p. 8-10). Desde 25 km/h, con esta f salen a lo más 4,8 m menores que los impresos: a 80 km/h y con un 6 % de peralte, 265 m, y no 270. También salen mayores, hasta 30 m: a 120 km/h y con un 4 %, 810 m, y no 780, que corresponden a una f de 0,105, la de la Table B-1. A 25, 30, 60, 70, 85 y 100 km/h, los impresos se acercan más a los de la menor de las dos f; a 40, casi lo mismo a los de las dos, y a 120, a los de la mayor. Con la Table B-1 sola, los de 100 km/h saldrían de 25 a 38 m menores (prueba `era_2013_against_the_radii_of_its_table_8_1`, en `crates/steerline_engine/tests/side_friction.rs`). A 20 km/h la fórmula da de 9,5 a 11,7 m, y la tabla, los 15 m que el manual pide como mínimo a todos los caminos (apartado 8.4, p. 8-14). Las tablas de cada clase de camino pavimentado repiten los radios de la 8-1 (por ejemplo, la Table 2-6, p. 2-7), salvo el de 25 km/h con un 4 % de peralte, de 20 m en ellas y de 19 en la 8-1.
- **Las curvas del apéndice B.** La Figure B-2 (p. B-2) reúne las de varios investigadores, de 1936 a 1949. Las más bajas dan unos 0,16 a 40 y a 50 km/h, 0,15 a 60 y 0,09 a 120: menos que las dos tablas. El manual las da como ilustración (p. B-1), y rigen sus tablas.
- **Bajo 20 km/h** Steerline aplica la primera fila, 0,23, por su regla general. En una curva de 15 m sin peralte da 20,8 km/h (véase abajo).
- **Sobre 120 km/h** Steerline aplica la última fila, 0,10, y la nota del cuadro nombra los 120 km/h.

| km/h | 20 | 25 | 30 | 40 | 50 | 60 | 70 | 80 | 85 | 100 | 120 |
|---|---|---|---|---|---|---|---|---|---|---|---|
| f | 0,23 | 0,215 | 0,205 | 0,185 | 0,17 | 0,155 | 0,14 | 0,13 | 0,12 | 0,11 | 0,10 |

## MRB 2013 sin pavimentar (Sudán del Sur)

**Basada en** el *South Sudan Low Volume Roads Design Manual*, volumen 1, *Road Design*, del Ministry of Roads and Bridges (MRB) de Sudán del Sur, junio de 2013, el manual de los caminos con menos de 300 vehículos al día: la Table 6.13 «Recommended minimum horizontal radii of curvature: unpaved roads (m)», p. 73, fila «Side Friction Factor», por velocidad de proyecto, de 20 a 80 km/h. Recopilada el 2026-12-24.

- **Su nombre.** «MRB 2013», las siglas del ministerio, porque el manual no lleva código, y su año. Dice además para qué caminos es, en el idioma de la interfaz, porque es la única tabla de Steerline que es solo de los caminos sin pavimentar.
- **La tabla.** Es la única que el manual da por velocidad. Son los valores de la Table 8-2 del manual geométrico de Etiopía (ERA, 2013, p. 8-11). Ese manual advierte que suponen un ripio de buena calidad, firme, seco y sin piedras sueltas: en uno suelto la fricción es muy baja, y la casilla **Fricción lateral** acepta ese valor.
- **En los caminos pavimentados** el manual solo da un intervalo en cada extremo, de 0,18 a 0,30 a 20 km/h y de 0,14 a 0,18 a 80 km/h (p. 72), y no dice qué valor tomar. Sus radios mínimos (Table 6.12, p. 72), con peraltes de 4 a 10 %, son uno por uno los de la Table 8-1 del manual de Etiopía. En un camino pavimentado conviene por eso la tabla **ERA 2013 (Etiopía)**: desde 25 km/h salen con ella de 4,8 m menores a 1,4 m mayores. Con la de los caminos sin pavimentar saldrían todos mayores, hasta 60 m: es el lado seguro. A 20 km/h, sus 0,19 quedan a 0,01 del menor valor del intervalo, y a 80, sus 0,10, por debajo.
- **Los radios de la Table 6.13.** Da uno por velocidad, con un 4 % de peralte. Con la fórmula de Steerline y esta f salen de 5,6 m menores (a 50 km/h, 109 m, y no 115) a 5,0 m mayores (a 80 km/h, 360, y no 355). El manual no imprime la fórmula (pruebas `mrb_2013_against_the_radii_of_its_table_6_13` y `the_paved_roads_of_south_sudan_take_era_2013`, en `crates/steerline_engine/tests/side_friction.rs`).
- **Bajo 20 km/h** Steerline aplica la primera fila, 0,19, por su regla general. En una curva de 15 m sin peralte da 19,0 km/h (véase abajo).
- **Sobre 80 km/h** Steerline aplica la última fila, 0,10, y la nota del cuadro nombra los 80 km/h.

| km/h | 20 | 25 | 30 | 40 | 50 | 60 | 70 | 80 |
|---|---|---|---|---|---|---|---|---|
| f | 0,19 | 0,17 | 0,165 | 0,15 | 0,14 | 0,12 | 0,11 | 0,10 |

## Japón, Corea, China y Ghana, a velocidad de maniobra

Las tablas de Japón, de Corea y de China son las más bajas de Steerline a velocidad de maniobra, y con ellas la de Ghana, que repite la japonesa. Son valores para las curvas de una vía, no para maniobrar en un cruce. En una curva de 15 m de radio sin peralte, la velocidad límite de **Simular** y del **Perfil de velocidad** es de 16,9 km/h con la tabla japonesa y con la de Ghana, y de 17,5 km/h con la coreana y con la china. Con las demás va de 18,0 km/h, con la DG-2018, la LO 30/2013, la BC MoTI 2019 y la RGDM 2011, a 24,7 km/h, con la SCT (prueba `japan_ghana_korea_and_china_give_the_lowest_speed_at_manoeuvring_radii`, en `crates/steerline_engine/tests/side_friction.rs`).

## Lo que falta

- **Liberia:** no está. El *Manual for Low Volume Roads* de su Ministry of Public Works (parte A, 2019) no imprime la fricción: da los radios mínimos por velocidad, cada uno con su peralte (Table A.6.8, p. 63). Los de los caminos pavimentados, de 30 a 80 km/h, son los que da la tabla de AASHTO, a 3,4 m o menos (prueba `the_smallest_radii_of_the_paved_roads_come_out_of_aashto`, en `crates/steerline_engine/tests/mpw.rs`): en uno de ellos conviene elegir **AASHTO (EE. UU.)**. En los no pavimentados, el manual pide radios mayores, salvo a 80 km/h. Con un 6 % de peralte sale de ellos una f de 0,17 a 30 km/h, 0,15 a 40, 0,14 a 50 y 0,15 a 60, en centésimas y del lado seguro: la casilla **Fricción lateral** acepta esos valores.
- **Sierra Leona:** no está. La parte A del *Manual for Low Volume Roads* de su Sierra Leone Roads Authority (2019) no da una fricción lateral: la nombra, sin cifras (apartado 6.6.1, p. 64), y da solo los radios mínimos por velocidad, de 30 a 80 km/h, en los caminos pavimentados y en los no pavimentados, con el peralte o el bombeo de cada uno (Table A.6.8, p. 64). Los doce salen, a 1,3 m o menos, de la tabla RGDM 2011 de Tanzania (prueba `the_smallest_radii_come_out_of_rgdm_2011`, en `crates/steerline_engine/tests/slra.rs`): es la que conviene elegir en un dibujo de Sierra Leona. El borrador de 2012 del *Road Design Manual* de la misma administración, que el manual cita, no se halló.
- **Uganda:** no está, aunque su norma imprime una. La Table 2.32 del *Road Design Manual*, volumen VI: *Urban Roads*, parte 1 (URDM, julio de 2023, p. 2-90) da por velocidad una fricción lateral y el radio mínimo con un 4 % de peralte, y los dos se contradicen. De 20 a 80 km/h imprime una f de 0,40; 0,32; 0,25; 0,22; 0,19; 0,17 y 0,14. Con ella, la fórmula del manual (p. 2-89), que es la de Steerline, da radios de 7, 20, 43, 76, 123, 184 y 280 m, y la tabla imprime 15, 35, 60, 100, 150, 21 (una cifra cortada) y 320. Al revés, esos radios piden una f de 0,17; 0,16; 0,17; 0,16; 0,15 y 0,12, sin contar el de 70 km/h. Con la f impresa, Steerline admitiría más velocidad que la que permiten los radios: 37 km/h en la curva de 35 m, que la tabla da para 30. Tampoco se deduce una de los radios, que la norma no da como fricción. Los de 30, 40 y 50 km/h son los del volumen de trazado de 2005, según un estudio de la JICA (*The Study on Greater Kampala Road Network and Transport Improvement*, noviembre de 2010, Table 7.2.1, p. 7-8), y el de 2010, al que remite el manual, no se halló.
- **Lituania:** no está. La R 36-01, las recomendaciones de intersecciones de las que salen sus vehículos, no trae fricción lateral: su tabla 7 (p. 53) da el peralte de cada radio y velocidad en los ramales, y la tabla 6 (p. 51), los límites de ese peralte. Las de trazado, la R 38-01, derogadas en 2015, tampoco la nombran. El reglamento técnico de carreteras, KTR 1.01:2008, no se pudo leer.
- **Laos:** no tiene una tabla propia. El *Road Design Manual* de su Ministry of Public Works and Transport (agosto de 2018, Table 3.3.9 «Side Friction Coefficient», p. 3-34) toma la de AASHTO, valor por valor, de 0,35 a 20 km/h a 0,09 a 120 km/h: en un dibujo de Laos se elige **AASHTO (EE. UU.)**. Con ella salen, al metro, los radios mínimos de su Table 3.3.11 (p. 3-35), con un peralte de 10 % (prueba `the_side_friction_of_the_manual_is_aashtos`, en `crates/steerline_engine/tests/rdm_laos.rs`). La del manual salta de 100 a 120 km/h; la de AASHTO da también 0,11 a 110. El manual advierte que, a baja velocidad, los radios que salen de esos valores son relativamente pequeños, y pide aplicarlos con cuidado (p. 3-35). En las ocho carreteras nacionales de la red asiática (p. 1-4), el manual aplica las normas de la ASEAN o las de esa red, y no las suyas (p. 3-68). Las de la ASEAN (*Ministerial Understanding on the Development of the ASEAN Highway Network Project*, 1999, Annex B, Table 5, p. 5) recomiendan otra fricción, de 40 a 120 km/h: 0,16; 0,16; 0,15; 0,15; 0,14; 0,13; 0,13; 0,12 y 0,11, menos que AASHTO hasta 60 km/h y más desde 100. No está entre las tablas: la casilla **Fricción lateral** acepta el valor de cada velocidad. Las de la red asiática no dan fricción (*Intergovernmental Agreement on the Asian Highway Network*, 2004, Annex II).
- **Nigeria:** no lleva una tabla propia, porque la de su manual es la de AASHTO: use **AASHTO (EE. UU.)**. La Table 10 del *Highway Manual* (Federal Ministry of Works, parte 1, volumen I, 2013, pp. 3-12 y 3-13) da 0,19; 0,17; 0,15; 0,14; 0,13; 0,12; 0,11; 0,09 y 0,08, de 50 a 130 km/h, los mismos con cada peralte máximo, de 4 a 10 % (con 4 %, solo hasta 100 km/h). Son los valores de la tabla de AASHTO de arriba, y el manual dice que los adopta de ella (pp. 3-11 y 3-15; prueba `the_side_friction_of_the_manual_is_that_of_aashto`, en `crates/steerline_engine/tests/fmw.rs`). Bajo 50 km/h no da filas, y la de AASHTO sigue, hasta 0,40 a 15 km/h.
- **Ontario (Canadá):** no está. El *MTO Design Supplement for TAC Geometric Design Guide* (noviembre de 2026) no imprime la fricción: remite a la guía de la TAC (3.2.2.6, p. 3-4), que es de pago y no se leyó. Sus radios mínimos con un 6 % de peralte (Appendix B, pp. B-4 y B-5) son los que da la tabla BC MoTI 2019, a 7 m o menos en los nueve, de 50 a 130 km/h (prueba `the_smallest_radii_come_out_of_bc_moti_2019`, en `crates/steerline_engine/tests/mto.rs`): es la que conviene elegir en la provincia. La tabla del manual que el suplemento reemplazó (*Geometric Design Standards for Ontario Highways*, 1994, Table C3-2, p. C3-2) admite más fricción a alta velocidad y pediría radios menores que los de hoy: 787 m a 130 km/h, y no 950. El suplemento la conserva, sin imprimirla, solo para los proyectos de recapado: la velocidad máxima que da a una curva por su radio y su peralte (Exhibit 3S, pp. 3-32 y 3-33) sale de ella, a 2 km/h o menos en casi todas sus casillas. Con BC MoTI 2019, esas velocidades salen casi iguales hasta 80 km/h y, sobre los 90, hasta 10 km/h menores.
- **Alberta (Canadá):** no tiene una tabla propia. La *Highway Geometric Design Guide* de Alberta Infrastructure (capítulo B, *Alignment Elements*, Table B.3.3 «Maximum Safe Side Friction Factors», p. B-27, hoja de abril de 1995) trae, valor por valor, los de la tabla BC MoTI 2019 (arriba), de 0,17 a 40 km/h a 0,08 a 130 km/h: en un dibujo de Alberta se elige esa. Con ella salen, a menos de 7 m, los radios mínimos de su Table B.3.6a (p. B-29), con un peralte de 6 % (prueba `the_side_friction_of_the_guide_is_that_of_bc_moti_2019`, en `crates/steerline_engine/tests/hgdg.rs`). El capítulo tiene una edición posterior, de septiembre de 2020, que no se leyó.
- **Ucrania:** no está. La HBN V.2.3-37641918-555:2016, de donde salen sus vehículos, no trae fricción lateral. Tampoco sus normas de trazado, la ДБН В.2.3-4:2015, de carreteras, y la ДБН В.2.3-5:2018, de calles: dan radios mínimos por velocidad (tabla 5.5, p. 20, de la primera, y tabla 5.7, p. 13, de la segunda), también por peralte en los enlaces (tabla 6.3, pp. 25 y 26, de la segunda), y un ábaco del peralte por radio y velocidad (figura 5.1, p. 17, de la primera), pero no el coeficiente con que se calcularon.
- **Croacia:** no está. El reglamento de trazado de sus carreteras fuera de poblado (*Pravilnik o osnovnim uvjetima kojima javne ceste izvan naselja i njihovi elementi moraju udovoljavati sa stajališta sigurnosti prometa*, NN 110/2001, punto 2.2.2, Tabl. 2.3) da una fricción radial por velocidad, f<sub>Rmax</sub>, de 0,409 a 30 km/h a 0,134 a 130 km/h. Pero solo admite una parte de ella, que depende del peralte: 0,6 f<sub>Rmax</sub> con el máximo, 7 %, y 0,1 f<sub>Rmax</sub> con el mínimo, 2,5 %. A 30 km/h son 0,245 y 0,041, y entre los dos, el Grafikon 2.1 baja el peralte según crece el radio. Como la de las carreteras de Polonia (arriba), no depende solo de la velocidad y no cabe en una tabla. En una curva, la casilla **Fricción lateral** acepta la de su peralte, si no baja de 0,05. La guía de rotondas de Hrvatske ceste, de donde salen sus vehículos, tampoco da una: comprueba la velocidad de paso con V = 7,4 √R (Dodatak C, p. 2).
- **Islandia:** las *Veghönnunarreglur* de Vegagerðin (parte 03, 2010, Tafla 3.5.6-1, p. 3-23) dan una fricción lateral por velocidad, de 0,22 a 30 km/h a 0,08 a 130 km/h, pero la multiplican por un factor que depende del peralte, de 0,48 con 3 % a 1,00 con 6,5 % o más (Tafla 3.5.6-2). La que usan no depende solo de la velocidad: no está. En una curva, la casilla **Fricción lateral** acepta esa fricción ya multiplicada por el factor de su peralte, si no baja de 0,05.
- **Eslovaquia:** no está. Los TP 73 6102, *Projektovanie ciest* (Tabuľka 7, p. 11), y TP 73 6101, *Projektovanie diaľnic* (Tabuľka 14, p. 19), del Ministerstvo dopravy SR, vigentes desde el 1 de abril de 2024, dan una fricción lateral por velocidad, f<sub>b</sub>, de 0,183 a 50 km/h a 0,094 a 130 km/h. Pero su fórmula la multiplica por n, un coeficiente de seguridad y comodidad que sube con el peralte: 0,358 con 2,5 % y 1,00 con 7 %. A 50 km/h y con 2,5 % de peralte, la fricción que piden es 0,066. Igual que la de las carreteras de Polonia (arriba), no depende solo de la velocidad, y no cabe en una tabla. En una curva, la casilla **Fricción lateral** acepta el producto f<sub>b</sub> · n de su peralte, si no baja de 0,05.
- **Letonia:** no está. La guía de intersecciones de LVC (agosto de 2025) no trae fricción lateral, y la norma de trazado a la que remite, la LVS 190-1 «Ceļa trase», es de pago y no se leyó. La guía de autopistas y vías rápidas de la misma empresa (*Ieteikumi automaģistrāļu un ātrgaitas ceļu projektēšanai*, 2008, Tabula 2, p. 16) solo da el radio mínimo de cada velocidad con un 6 % de peralte, sin nombrar la fricción.
- **Irlanda:** no está. La *Rural Road Link Design* de Transport Infrastructure Ireland (DN-GEO-03031, mayo de 2023), como el CD 109 británico, da radios mínimos por velocidad y peralte (Table 1.3, p. 10, y Table 9.3, p. 83), no una fricción por velocidad. La que se deduce de ellos depende del escalón de radio, no de la velocidad: unos 0,06 en el mínimo deseable, con 5 % de peralte, y unos 0,37 cuatro escalones más abajo, con 7 %. Su Figure 3.1 (p. 23) rotula la fuerza lateral que toma el pavimento, de 0,04 a 0,12, también según el peralte.
- **Países Bajos:** no está. La ASVV 2021, la guía de vías urbanas de CROW, no trae una fricción por velocidad: su figura 10.1/3 relaciona el radio, la velocidad de proyecto y el peralte, y el texto remite al *Handboek wegontwerp* de 2013.
- **Nueva Zelanda:** no está. La Part 3 de Austroads pide a los proyectistas neozelandeses seguir usando, hasta nuevo aviso, el capítulo 2 del *State Highway Geometric Design Manual (Draft)* de la NZ Transport Agency (2000) (apartado 7.7.2, p. 204), que no se leyó.
- **Hong Kong:** el *Transport Planning and Design Manual* (volumen 2, capítulo 3, agosto de 2026) no trae fricción lateral. Da radios y peraltes por velocidad (Table 3.3.3.1) y la relación entre los dos (apartado 3.3.3), que, como en el CD 109 británico, no fijan una f por velocidad: no está.
- **La JTG D20-2017** (China), la norma de trazado de carreteras: no trae tabla de fricción lateral. La que se deduce de los radios mínimos de su tabla 7.3.2 sube y baja con la velocidad, porque sus radios pequeños están redondeados, y Steerline pide una f que no suba con la velocidad: no está.
- **Chequia:** la *Metodika* de 2015, de donde salen sus vehículos, no trae fricción lateral. La ČSN 73 6101, la norma de trazado de carreteras, es de pago y no se leyó: no está.
- **Alemania:** sus directrices de trazado (RAL 2012, RAA 2008 y RASt 06, de la FGSV) son de pago y no se leyeron. No se sabe si traen la fricción, explícita o implícita.
- **Reino Unido:** el CD 109 del DMRB no publica fricción lateral. La que se deduce de sus radios y peraltes depende del escalón de radio, no de la velocidad, así que no sirve como tabla por velocidad.
