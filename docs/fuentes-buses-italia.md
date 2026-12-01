# Buses urbanos de Italia: Menarini Citymood

Recopilado el 2026-12-01. Los primeros buses urbanos italianos de la biblioteca, con las medidas de las fichas técnicas italianas de Industria Italiana Autobus, hoy Menarini, leídas en sus PDF: «Specifiche tecniche Citymood 10», «Citymood 12» y «Citymood 12e», de dos páginas cada una, sin fecha impresa, con las cotas en la p. 2. Las fichas en línea de cada modelo dan, además, sus altos.

| Id | Vehículo | Largo | Ancho | Alto | Voladizos | Batalla | Giro publicado |
|---|---|---|---|---|---|---|---|
| `ficha-bus-menarini-citymood-10` | Menarini Citymood 10, diésel | 10,620 | 2,550 | 3,230 | 2,800 / 3,400 | 4,420 | «Diametro minimo di volta tra muri» 17,156 |
| `ficha-bus-menarini-citymood-12` | Menarini Citymood 12, diésel | 12,100 | 2,550 | 3,230 | 2,800 / 3,400 | 5,900 | «Diametro minimo di volta tra muri» 20,976 |
| `ficha-bus-menarini-citymood-12e` | Menarini Citymood 12e, eléctrico | 12,100 | 2,550 | 3,250 | 2,800 / 3,400 | 5,900 | «Diametro minimo di volta tra muri» 21,508 |

Medidas en metros, sin espejos. Las cotas de cada ficha suman su largo. Los tres son buses de categoría M3, clase I, con el eje delantero de ruedas independientes ZF RL 82 EC, neumáticos 275/70 R 22,5 y ruedas dobles atrás.

## El giro entre paredes

Menarini da una sola cifra de giro y dice dónde la mide: el diámetro mínimo entre paredes, el círculo que barre la carrocería. A giro máximo, la esquina delantera exterior de la planta pasa por su radio, y el ángulo es atan(L / (√(R² − (L + a)²) − w / 2)), con L la batalla, a el voladizo delantero y w el ancho: 52,785° en el Citymood 10, 52,165° en el 12 y 49,460° en el 12e.

La fórmula supone la esquina en ángulo recto de la planta de cálculo. El frente del bus real es redondeado, y su punto más exterior pasa algo más adentro que esa esquina: con la misma cifra, el modelo gira algo más cerrado que el bus, y el ángulo sale algo mayor que el real. Lo muestran los Mercedes-Benz de la biblioteca, cuyas fichas dan también el círculo de la huella: en el eCitaro, el círculo de la carrocería pide 50,954° y el de la huella, 49,190°; en el Citaro K, de casi la misma batalla y el mismo voladizo delantero que el Citymood 10, 51,486° y 49,060°. El tope de las ruedas delanteras del eje ZF RL 82 EC en el Citaro, 53°/46°, equivale a 49,3°: el Citymood 12e queda en él, y el 12 y el 10 lo pasan en unos tres y tres grados y medio. Las fichas de Menarini no dan otra cifra con que acotarlo, y los archivos siguen la que dan.

## El anillo legal

Los Citymood son buses homologados en la UE, con el anillo de 12,50 y 5,30 m de la Directiva 96/53/CE, el Reglamento de Ejecución (UE) 2021/535 y el Reglamento n.º 107 de la CEPE ([`fuentes-buses-ue.md`](fuentes-buses-ue.md)). Italia repite el anillo en su reglamento del código de la circulación: DPR 16 dicembre 1992, n. 495, art. 217, «Inscrivibilità in curva dei veicoli - Fascia d'ingombro», con una «corona circolare» de 12,50 m de radio exterior y 5,30 m de radio interior. Con su giro entre paredes, la esquina de los tres pasa muy dentro de los 12,50 m, y con ella guiada sobre ese radio ningún punto entra en los 5,30 m.

## Lo que la biblioteca deriva o supone

- **Altos.** La ficha en PDF y la cota «Altezza massima (A/C inclusa)» de la ficha en línea dan 3,213 m al Citymood 10 y al 12; la tabla de especificaciones de la ficha en línea, 3,230 m: se toma la mayor. Al 12e, su ficha le da 3,250 m, el mayor de sus valores.
- **Vías y ruedas dobles.** Ninguna ficha publica las vías. La delantera se toma a ras del costado, la más ancha, con un neumático de 0,275 m; el par de ruedas dobles, como el del O 500 U de la biblioteca (0,640 m, con su borde exterior en el costado). Con el giro entre paredes, la vía no cambia el ángulo.
- **Esquinas:** vivas (chaflán 0).

## Cómo se comprueban

- `crates/steerline_engine/tests/published_radius.rs`: la esquina delantera exterior pasa por el radio entre paredes publicado (`BODY_ONLY`), con hasta 1 mm por fuera.
- `crates/steerline_engine/tests/eu_ring.rs`: el anillo legal, en los tres.

## Lo que falta

- **La vía** de los tres, y **la forma del frente** con que Menarini mide su giro entre paredes: con ella, la fórmula de pared podría descontar el redondeo de la esquina.
- **El Citymood 18**, articulado, que circula en Palermo, no tiene ficha publicada.
