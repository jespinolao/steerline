# Buses urbanos de Italia: Menarini Citymood

Recopilado el 2026-12-01; el tope del eje y las fichas de Karsan, el 2026-12-02. Los primeros buses urbanos italianos de la biblioteca, el Menarini Citymood en tres de sus versiones:

- Industria Italiana Autobus, hoy Menarini, fichas técnicas italianas «Specifiche tecniche Citymood 10», «Citymood 12» y «Citymood 12e», de dos páginas cada una, sin fecha impresa, con las cotas en la p. 2. Las fichas en línea de cada modelo dan, además, sus altos.
- Karsan, que fabricó el Citymood en su planta de Bursa con licencia de Industria Italiana Autobus, como dicen sus notas de prensa («Karsan is the Sole Winner in the Tender for an 18-meter-long Bus in Romania», 17-07-2018, y «Karsan Delivered 17 Menarinibus Citymood buses to Romania!», 11-12-2018): el folleto del Menarinibus Citymood 12, en inglés y sin fecha impresa. Por decisión del mantenedor (2-12-2026), las fichas de Karsan cuentan como del fabricante. Son fichas de exportación, de conducción a la izquierda («LHD»), que no nombran país: su variante es internacional.

| Id | Vehículo | Largo | Ancho | Alto | Voladizos | Batalla | Giro publicado |
|---|---|---|---|---|---|---|---|
| `ficha-bus-menarini-citymood-10` | Menarini Citymood 10, diésel | 10,620 | 2,550 | 3,230 | 2,800 / 3,400 | 4,420 | «Diametro minimo di volta tra muri» 17,156 |
| `ficha-bus-menarini-citymood-12` | Menarini Citymood 12, diésel | 12,100 | 2,550 | 3,230 | 2,800 / 3,400 | 5,900 | «Diametro minimo di volta tra muri» 20,976; en Karsan, «Turning Radius (Kerb to kerb)» 8,594 y «(Wall to wall)» 10,488 |
| `ficha-bus-menarini-citymood-12e` | Menarini Citymood 12e, eléctrico | 12,100 | 2,550 | 3,250 | 2,800 / 3,400 | 5,900 | «Diametro minimo di volta tra muri» 21,508 |

Medidas en metros, sin espejos. Las cotas de cada ficha suman su largo. Los tres son buses de categoría M3, clase I, con el eje delantero de ruedas independientes ZF RL 82 EC, neumáticos 275/70 R 22,5 y ruedas dobles atrás. Las cotas que da Karsan del Citymood 12 son las de Menarini, y su radio entre paredes es la mitad del diámetro de Menarini.

## El giro

Menarini da una sola cifra de giro y dice dónde la mide: el diámetro mínimo entre paredes, el círculo que barre la carrocería. Karsan da además el radio entre bordillos del Citymood 12, 8,594 m, sin decir en qué punto del neumático: se lee en el centro de la huella de la rueda delantera exterior, la lectura que gira más abierto, con la vía más angosta razonable de la biblioteca, la del O 500 U a la misma distancia del costado (2,129 m).

El círculo entre paredes lo traza el punto más exterior del frente, que es redondeado. El radio ρ de sus esquinas delanteras se mide en las plantas de asientos de las fichas, por la diagonal a 45° de la esquina, con ρ = s / (√2 − 1): en el dibujo vectorial del folleto de Karsan del Citymood 12, 0,451 m; en las imágenes de las fichas de Menarini, de 0,465 a 0,485 m en el Citymood 10 y de 0,430 a 0,439 m en el 12e. Se toman, redondeados hacia arriba, 0,49 m en el Citymood 10, 0,46 m en el 12 y 0,44 m en el 12e. Leídas en ese frente, las cifras entre paredes dan 50,061° en el Citymood 10, 50,289° en el 12 y 47,843° en el 12e (con la esquina viva, 52,785°, 52,165° y 49,460°), y el radio entre bordillos de Karsan, 48,695° en el 12.

## El tope del eje ZF RL 82 EC

Por decisión del mantenedor (2-12-2026), el giro de los Citymood se limita al tope de su eje delantero. Sus fichas nombran el eje ZF RL 82 EC, y Menarini y Karsan no publican su tope; Daimler publica el de ese mismo eje en su ficha del Citaro: 53° en la rueda interior y 46° en la exterior. Es un valor derivado de la ficha de otro fabricante para el mismo eje, y así lo dice cada archivo.

- **La conversión.** Con la vía de cada archivo (2,275 m) y el giro de Ackermann del modelo, la rueda interior a 53° pone el eje trasero a L / tan 53° + vía / 2 del centro de giro: el ángulo equivalente es 44,689° en el Citymood 10 y 46,579° en el 12 y el 12e. La rueda exterior a 46° daría 54,689° y 52,300°: rige el menor.
- **Manda el tope** en los tres: da menos que cualquier lectura de sus cifras. Con él, la rueda interior gira 53° y la exterior, 38,3° en el Citymood 10 y 41,3° en el 12 y el 12e, y los tres pasan por fuera de sus cifras: el punto más exterior del frente a 9,028, 10,893 y 10,901 m, fuera de los radios entre paredes, y en el Citymood 12 el centro de la huella de la rueda delantera exterior a 8,943 m, fuera del radio entre bordillos.

## El anillo legal

Los Citymood son buses homologados en la UE, con el anillo de 12,50 y 5,30 m de la Directiva 96/53/CE, el Reglamento de Ejecución (UE) 2021/535 y el Reglamento n.º 107 de la CEPE ([`fuentes-buses-ue.md`](fuentes-buses-ue.md)). Italia repite el anillo en su reglamento del código de la circulación: DPR 16 dicembre 1992, n. 495, art. 217, «Inscrivibilità in curva dei veicoli - Fascia d'ingombro», con una «corona circolare» de 12,50 m de radio exterior y 5,30 m de radio interior. Ninguna ficha dice que el bus esté homologado en la UE: se infiere de su categoría, M3, clase I, y, en las de Menarini, de su capacidad según el Reglamento n.º 107. Con el tope del eje, el punto más exterior del frente de los tres pasa muy dentro de los 12,50 m, y con él guiado sobre ese radio ningún punto entra en los 5,30 m.

## Lo que la biblioteca deriva o supone

- **Altos.** La ficha en PDF y la cota «Altezza massima (A/C inclusa)» de la ficha en línea dan 3,213 m al Citymood 10 y al 12; la tabla de especificaciones de la ficha en línea, 3,230 m: se toma la mayor. Al 12e, su ficha le da 3,250 m, el mayor de sus valores.
- **Vías y ruedas dobles.** Ninguna ficha publica las vías. La delantera se toma a ras del costado, la más ancha, con un neumático de 0,275 m; el par de ruedas dobles, como el del O 500 U de la biblioteca (0,640 m, con su borde exterior en el costado).
- **Esquinas:** vivas en la planta (chaflán 0). El frente redondeado solo ubica el punto más exterior del frente en las cifras que traza la carrocería.

## Cómo se comprueban

- `crates/steerline_engine/tests/published_radius.rs`: el Citymood 10 y el 12e, el punto más exterior del frente por fuera del radio entre paredes publicado (`BODY_ONLY`); el 12, el centro de la huella de la rueda delantera exterior por fuera del radio entre bordillos de Karsan (`AT_TYRE_CENTRE`) y el frente por fuera del radio entre paredes de Menarini (`CLEARANCE`); los tres, la rueda delantera interior en el tope de 53° (`AXLE_STOP`).
- `crates/steerline_engine/tests/eu_ring.rs`: el anillo legal, en los tres.

## Lo que falta

- **La vía** de los tres, y **el tope de su eje** en las fichas de Menarini o de Karsan: el que limita su giro es el que Daimler publica para el mismo eje.
