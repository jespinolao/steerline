# Buses urbanos de Italia: Menarini Citymood

Recopilado el 2026-12-01; el tope del eje y las fichas de Karsan, el 2026-12-02. Los primeros buses urbanos italianos de la biblioteca, el Menarini Citymood en sus cuatro largos:

- Industria Italiana Autobus, hoy Menarini, fichas técnicas italianas «Specifiche tecniche Citymood 10», «Citymood 12» y «Citymood 12e», de dos páginas cada una, sin fecha impresa, con las cotas en la p. 2. Las fichas en línea de cada modelo dan, además, sus altos.
- Karsan, que fabricó el Citymood en su planta de Bursa con licencia de Industria Italiana Autobus, como dicen sus notas de prensa («Karsan is the Sole Winner in the Tender for an 18-meter-long Bus in Romania», 17-07-2018, y «Karsan Delivered 17 Menarinibus Citymood buses to Romania!», 11-12-2018): el folleto del Menarinibus Citymood 12, en inglés y sin fecha impresa, y la ficha del Menarinibus Citymood 18, en inglés, con el código «KARSAN | CITYMOOD 18 | 28.02.2020-1». Por decisión del mantenedor (2-12-2026), las fichas de Karsan cuentan como del fabricante. Son fichas de exportación, de conducción a la izquierda («LHD»), que no nombran país: su variante es internacional.

| Id | Vehículo | Largo | Ancho | Alto | Voladizos | Batallas | Giro publicado |
|---|---|---|---|---|---|---|---|
| `ficha-bus-menarini-citymood-10` | Menarini Citymood 10, diésel | 10,620 | 2,550 | 3,230 | 2,800 / 3,400 | 4,420 | «Diametro minimo di volta tra muri» 17,156 |
| `ficha-bus-menarini-citymood-12` | Menarini Citymood 12, diésel | 12,100 | 2,550 | 3,230 | 2,800 / 3,400 | 5,900 | «Diametro minimo di volta tra muri» 20,976; en Karsan, «Turning Radius (Kerb to kerb)» 8,594 y «(Wall to wall)» 10,488 |
| `ficha-bus-menarini-citymood-12e` | Menarini Citymood 12e, eléctrico | 12,100 | 2,550 | 3,250 | 2,800 / 3,400 | 5,900 | «Diametro minimo di volta tra muri» 21,508 |
| `ficha-bus-menarini-citymood-18` | Menarini Citymood 18, diésel, articulado | 18,050 | 2,550 | 3,212 | 2,800 / 3,400 | 5,900 / 5,950 | «Turning Radius» 11,493 |

Medidas en metros, sin espejos. Las cotas de cada ficha suman su largo. Los cuatro son buses de categoría M3, clase I, con el eje delantero de ruedas independientes ZF RL 82 EC, neumáticos 275/70 R 22,5 y ruedas dobles atrás. Las cotas que da Karsan del Citymood 12 son las de Menarini, y su radio entre paredes es la mitad del diámetro de Menarini.

## El giro de los Citymood de un cuerpo

Menarini da una sola cifra de giro y dice dónde la mide: el diámetro mínimo entre paredes, el círculo que barre la carrocería. Karsan da además el radio entre bordillos del Citymood 12, 8,594 m, sin decir en qué punto del neumático: se lee en el centro de la huella de la rueda delantera exterior, la lectura que gira más abierto, con la vía más angosta razonable de la biblioteca, la del O 500 U a la misma distancia del costado (2,129 m).

El círculo entre paredes lo traza el punto más exterior del frente, que es redondeado. El radio ρ de sus esquinas delanteras se mide en las plantas de asientos de las fichas, por la diagonal a 45° de la esquina, con ρ = s / (√2 − 1): en el dibujo vectorial del folleto de Karsan del Citymood 12, 0,451 m con la esquina viva al ancho de 2,55 m; en las imágenes de las fichas de Menarini, de 0,465 a 0,485 m en el Citymood 10 y de 0,430 a 0,439 m en el 12e; en la imagen de la ficha de Karsan del Citymood 18, 0,427 m. El 12e y el 18 tienen el frente del 12, con el mismo voladizo y el mismo ancho, y toman el ρ de su dibujo vectorial, mayor que el de sus imágenes y dentro de su margen de medida: el lado que da el ángulo menor. Se toman, redondeados hacia arriba, 0,49 m en el Citymood 10 y 0,46 m en el 12, el 12e y el 18. Leídas en ese frente, las cifras entre paredes dan 50,061° en el Citymood 10, 50,289° en el 12 y 47,772° en el 12e (con la esquina viva, 52,785°, 52,165° y 49,460°), y el radio entre bordillos de Karsan, 48,695° en el 12.

## El tope del eje ZF RL 82 EC

Por decisión del mantenedor (2-12-2026), el giro de los Citymood no pasa del tope de su eje delantero. Sus fichas nombran el eje ZF RL 82 EC, y Menarini y Karsan no publican su tope; Daimler publica el de ese mismo eje en su ficha del Citaro: 53° en la rueda interior y 46° en la exterior. Es un valor derivado de la ficha de otro fabricante para el mismo eje, y así lo dice cada archivo.

- **La conversión.** Como la biblioteca convierte los ángulos publicados de las dos ruedas, el tope vale por su ángulo equivalente, cot δ = (cot δo + cot δi) / 2 = (cot 46° + cot 53°) / 2 = 0,859621: δ = 49,317°. Es el mismo para todo bus con ese eje, con las mismas bielas de dirección, y no depende de su batalla ni de su vía.
- **El ángulo de cada uno** es el menor entre su lectura y ese tope. En el Citymood 10 manda el tope: su diámetro entre paredes, leído en su frente redondeado, daría 50,061°, y gira 49,317°, con el punto más exterior del frente a 8,633 m, por fuera de ese radio. En el 12 manda el radio entre bordillos de Karsan, 48,695°, con el centro de la huella de la rueda delantera exterior 5,3 cm por fuera de él con la vía del archivo; en el 12e, su diámetro entre paredes leído en su frente redondeado, 47,772°.
- En el Citymood 18 el tope tampoco limita: su giro lo limita antes el anillo legal (ver abajo).

## El Citymood 18

La única ficha del Citymood 18 es la de Karsan; Menarini no publica una. La ficha no dice dónde está la articulación ni dónde terminan las carrocerías: se miden en la planta de asientos de su p. 2 («40 Fixed Seats»), una imagen de 1213 × 174 px, con el largo de 18,050 m como escala (66,93 px por metro). La planta no dibuja los ejes: se ubican por los pares de barras de los podios de asientos sobre los pasos de rueda, el método que, en el dibujo vectorial del folleto del Citymood 12, cae a 1 mm del eje trasero que dan las cotas. Con esa escala, el voladizo trasero mide 3,380 m (3,400 m en la ficha), del eje medio al trasero, 5,971 m (5,950 m), y del frente al eje medio, 8,700 m (2,800 + 5,900 m); el ancho, 2,529 m (2,550 m).

- **La articulación.** El centro del espacio del fuelle queda 1,80 m detrás del eje medio, y el del piso rayado de la plataforma, 1,84 m. Se toma 1,80 m, el más cercano al eje medio: una articulación más cerca de él cierra más la unidad trasera hacia el centro del giro (lado seguro). El pivote no se dibuja: tomarlo en el centro del fuelle es una lectura del dibujo, como en el eCitaro G de la biblioteca.
- **Las carrocerías.** La delantera termina 0,97 m detrás del eje medio y la trasera empieza a 2,64 m: se toman 1,00 y 2,60 m, que alargan las dos (lado seguro).
- **El giro.** La ficha da un «Turning Radius» de 11,493 m sin decir dónde se mide. La edición de 2020 del folleto del Citymood 12 de Karsan («KARSAN CITYMOOD 12 28.02.2020-1») da con el mismo rótulo 10,488 m, el radio entre paredes de su folleto sin fecha: el del 18 sería así el de la carrocería. Pero ningún documento lo dice del 18, y la regla de la biblioteca lo lee en el centro de la huella, la lectura que gira más abierto: así leído, la esquina delantera pasaría a 13,31 m, fuera del anillo legal de 12,50 m. El giro se limita, pues, al anillo, como en los Irizar: el punto más exterior de su frente redondeado, el del Citymood 12 (ρ = 0,46 m), pasa por 12,50 m, y el Citymood 18 gira 36,534° (con la esquina viva sobre 12,50 m, 37,459°). Leído en la carrocería, con ese frente, el radio daría 42,134°, más. El tope del eje ZF RL 82 EC, 49,317°, no limita.

## El anillo legal

Los Citymood son buses homologados en la UE, con el anillo de 12,50 y 5,30 m de la Directiva 96/53/CE, el Reglamento de Ejecución (UE) 2021/535 y el Reglamento n.º 107 de la CEPE ([`fuentes-buses-ue.md`](fuentes-buses-ue.md)). Italia repite el anillo en su reglamento del código de la circulación: DPR 16 dicembre 1992, n. 495, art. 217, «Inscrivibilità in curva dei veicoli - Fascia d'ingombro», con una «corona circolare» de 12,50 m de radio exterior y 5,30 m de radio interior. Ninguna ficha dice que el bus esté homologado en la UE: se infiere de su categoría, M3, clase I, y, en las de Menarini, de su capacidad según el Reglamento n.º 107. El punto más exterior del frente de los tres de un cuerpo pasa muy dentro de los 12,50 m, y con él guiado sobre ese radio ningún punto entra en los 5,30 m. El Citymood 18 gira con ese punto sobre los 12,50 m, y con él guiado así el lado interior de su unidad trasera pasa a 5,756 m, fuera de los 5,30 m (con la esquina viva guiada, a 5,457 m).

## Lo que la biblioteca deriva o supone

- **Altos.** La ficha en PDF y la cota «Altezza massima (A/C inclusa)» de la ficha en línea dan 3,213 m al Citymood 10 y al 12; la tabla de especificaciones de la ficha en línea, 3,230 m: se toma la mayor. Al 12e, su ficha le da 3,250 m, el mayor de sus valores. Al 18, la de Karsan, 3,212 m, en sus dos unidades.
- **Vías y ruedas dobles.** Ninguna ficha publica las vías. La delantera se toma a ras del costado, la más ancha, con un neumático de 0,275 m; el par de ruedas dobles, como el del O 500 U de la biblioteca (0,640 m, con su borde exterior en el costado), también en los ejes medio y trasero del 18.
- **Esquinas:** vivas en la planta (chaflán 0). El frente redondeado solo ubica el punto más exterior del frente en las cifras que traza la carrocería.

## Cómo se comprueban

- `crates/steerline_engine/tests/published_radius.rs`: el Citymood 10, su ángulo en el del tope y el punto más exterior del frente por fuera del radio entre paredes publicado; el 12e, ese punto sobre su radio entre paredes, con hasta 1 mm por fuera (`BODY_ONLY`); el 12, el centro de la huella de la rueda delantera exterior en el radio entre bordillos de Karsan, con la vía más angosta razonable (`AT_TYRE_CENTRE`; con la del archivo pasa 5,3 cm por fuera), y el frente por fuera del radio entre paredes de Menarini (`CLEARANCE`); los cuatro, ningún ángulo por encima del tope del eje (`AXLE_STOP`). El 18, el punto más exterior del frente sobre 12,50 m, con hasta 1 mm por fuera, y por fuera del radio de su ficha leído en la carrocería (`RING_CAP`).
- `crates/steerline_engine/tests/eu_ring.rs`: el anillo legal, en los cuatro, y la articulación medida del 18.

## Lo que falta

- **La vía** de los cuatro, y **el tope de su eje** en las fichas de Menarini o de Karsan: el que limita su giro es el que Daimler publica para el mismo eje.
- **Dónde mide Karsan el giro del Citymood 18**, y **la articulación** en un plano acotado.
