# Buses urbanos del Reino Unido: Alexander Dennis, Mercedes-Benz y Wrightbus

Recopilado el 2026-12-01. Los primeros buses urbanos británicos de la biblioteca, con las medidas de las fichas británicas de sus fabricantes, leídas en sus PDF, y dos buses de Londres cuyo giro sale, por excepción, de la tabla de Transport for London (TfL):

- Alexander Dennis (ADL), fichas técnicas por mercado, de tres páginas, con su edición al pie:
  - «Enviro400ev — The crowd-shifter — United Kingdom (London)», edición 09/2026 (v1), del **Enviro400EV de Londres**, de dos pisos y 10,5 m;
  - «Enviro400ev — The crowd-shifter — United Kingdom», edición 06/2026 (v3), del **Enviro400EV** de dos pisos y 11,1 m;
  - «Enviro400 — United Kingdom», edición 11/2026 (v1), del **Enviro400** diésel de dos pisos, de 10,5, 10,9 y 11,5 m: la biblioteca trae el de 11,5 m;
  - «Enviro200 — United Kingdom», edición 11/2026 (v1), del **Enviro200** diésel de un piso, de 8,9 a 11,8 m: la biblioteca trae los de 10,8 y 8,9 m;
  - el eje delantero y su tope, de la ficha «Enviro400 — Double deck bus», edición 03/25, y de la ficha en línea del Enviro200; el círculo del Enviro500, de la ficha «Enviro500 — Double deck bus — Switzerland», edición 07/23.
- Daimler Buses, «THE CITARO. Technical data and equipment at a glance.», la ficha en inglés del Citaro para el Reino Unido (04/2026), del **Mercedes-Benz Citaro K**.
- Wrightbus, fichas técnicas de una página con su código al pie, del **StreetDeck** de dos pisos, de 10,6 m:
  - «STREETDECK EU6 | ULTROLINER 2.0», QCD Nov 2026, del StreetDeck diésel de 10,6, 11 y 11,5 m: la biblioteca trae el de 10,6 m;
  - «STREETDECK BEV | ELECTROLINER 2.0», QCD Nov 2026, del StreetDeck eléctrico, de la misma carrocería, solo por su neumático.
- Transport for London, documentos del **New Routemaster** (Wrightbus, 2012 a 2017), de dos pisos y 11,2 m, del que no hay ficha del fabricante:
  - «NBfL – Build Specification», anexo 22 («Schedule 22 — Final Vehicle Designs») del contrato del New Bus for London con Wrightbus, revisión D (15-03-2013): sus cotas, sus neumáticos y su pintura;
  - «New Routemaster Aesthetic Mid-Life Refurbishment — Technical Requirements Specification», que repite el ancho, sin espejos.
- Transport for London, «Accessible Bus Stop Design Guidance», edición revisada de 2017, apéndice A, tabla «Vehicle dimensions for a variety of buses in service in London» (pp. 49 y 50): el círculo de giro de esos dos buses (ver abajo).

| Id | Vehículo | Largo | Ancho | Alto | Voladizos | Batalla | Giro publicado |
|---|---|---|---|---|---|---|---|
| `ficha-bus-alexander-dennis-enviro400ev-londres` | Enviro400EV de Londres, 2 pisos | 10,500 | 2,550 | 4,300 | 2,700 / 2,400 | 5,400 | «Turning radius» 10,1 |
| `ficha-bus-alexander-dennis-enviro400ev` | Enviro400EV, 2 pisos | 11,100 | 2,550 | 4,300 | 2,700 / 2,500 | 5,900 | «Turning radius» 10,8 |
| `ficha-bus-alexander-dennis-enviro400-115` | Enviro400 de 11,5 m, 2 pisos | 11,500 | 2,550 | 4,300 | 2,650 / 2,450 | 6,400 | «Turning radius» 11,4 |
| `ficha-bus-alexander-dennis-enviro200-108` | Enviro200 de 10,8 m | 10,900 | 2,470 | 2,860 | 2,500 / 2,600 | 5,800 | «Turning radius» 10,8 |
| `ficha-bus-alexander-dennis-enviro200-89` | Enviro200 de 8,9 m | 9,000 | 2,470 | 2,860 | 2,500 / 2,600 | 3,900 | «Turning radius» 8,1 |
| `ficha-bus-mercedes-benz-citaro-k` | Mercedes-Benz Citaro K | 10,633 | 2,550 | 3,300 | 2,805 / 3,430 | 4,398 | «Track circle minimal» 13,138; «Turning circle» 17,284 |
| `ficha-bus-wrightbus-streetdeck-106` | Wrightbus StreetDeck Ultroliner de 10,6 m, de Londres, 2 pisos | 10,567 | 2,520 | 4,395 | 2,607 / 2,560 | 5,400 | Ninguno; en la tabla de TfL, «Turning circle» 20,294 |
| `ficha-bus-wrightbus-new-routemaster` | Wrightbus New Routemaster, de Londres, 2 pisos | 11,232 | 2,520 | 4,420 | 2,611 / 2,621 | 6,000 | Ninguno; en la tabla de TfL, «Turning circle» 21,800 |

Medidas en metros, sin espejos. Los largos de los Enviro200 y el voladizo trasero del Enviro400EV de 11,1 m no son los impresos (ver abajo).

## El anillo legal británico

Un bus homologado en Gran Bretaña cumple el mismo anillo de la UE:

- Road Vehicles (Construction and Use) Regulations 1986 (SI 1986/1078), texto revisado, reg. 13(1) y (2): todo bus usado por primera vez desde el 1-04-1982 debe poder girar a ambos lados sin que ninguna parte salga de la corona entre dos círculos concéntricos de 12,5 y 5,3 m de radio;
- Reglamento (UE) n.º 1230/2012 de la Comisión, en la versión para Gran Bretaña modificada por la SI 2022/1273, anexo I, parte B (vehículos M2 y M3), puntos 7.1, 7.3.1 y 7.3.2: la homologación británica comprueba el anillo de 12,50 y 5,30 m con el punto delantero más exterior guiado sobre el círculo exterior.

En la biblioteca el anillo **limita el lado seguro** de un bus de fabricante homologado en Gran Bretaña, como el de la UE limita el de los buses homologados en ella ([`fuentes-buses-ue.md`](fuentes-buses-ue.md)): si la lectura del lado seguro de un radio ambiguo deja la esquina delantera exterior más allá de 12,50 m, el giro se limita al anillo, con la esquina sobre 12,50 m, el giro más abierto que la ley permite. Ninguna ficha dice que su bus esté homologado en Gran Bretaña: se infiere de su mercado, el de la ficha («United Kingdom» en las de Alexander Dennis; la edición para el Reino Unido en la del Citaro K).

## La tabla de TfL, por excepción

Las fichas de Wrightbus no dan ninguna cifra de giro, y del New Routemaster no hay ficha del fabricante. La única cifra de giro oficial de los dos está en la tabla de buses de Londres de la guía de paradas de TfL (*Accessible Bus Stop Design Guidance*, edición revisada de 2017, apéndice A, pp. 49 y 50). Esa tabla es un documento de gobierno, pero no la ficha de un fabricante: en el resto de la biblioteca solo sirve de comprobación. Por excepción declarada, y solo para estos dos buses, es la fuente de su círculo de giro, con estas reglas:

- **Las cotas, del documento propio de cada bus.** Las del StreetDeck salen de la ficha de Wrightbus y las del New Routemaster, de la especificación de construcción de TfL; de la tabla, solo el círculo. La tabla da 2,550 m de ancho a los dos, como a todos sus buses de dos pisos, frente a los 2,520 m de la ficha y de la especificación: los archivos toman los 2,520 m de los documentos propios de cada bus, que dan además el ángulo menor.
- **La unidad.** La tabla no imprime unidades. Sus largos se leen en milímetros (el 11 232 del New Routemaster es su largo en milímetros en la especificación de construcción), y su círculo, como un diámetro en milímetros: 20,294 m en el StreetDeck y 21,8 m en el New Routemaster, de radio 10,147 y 10,9 m.
- **La lectura, en la carrocería.** La tabla no dice dónde mide el círculo. Leído en el centro de la huella de la rueda delantera exterior, la lectura por defecto de un radio que no lo dice, el New Routemaster pondría su esquina delantera a 12,68 m del centro de giro (a 12,53 m leído en el borde exterior del neumático): fuera del radio exterior de 12,50 m del anillo que la ley británica le exige. Leído como el círculo que barre la carrocería, con la esquina delantera exterior sobre él, cabe. Así se leen los dos: el New Routemaster gira 47,892°, y el StreetDeck, 46,816°. En el StreetDeck esa lectura concuerda con su eje delantero: con la vía más angosta razonable, la rueda interior gira 53,3°, casi el tope de 53°/46° que Daimler publica para el mismo eje ZF RL 82 EC en el Citaro. Leído en la huella, el StreetDeck giraría 35,605°, con la esquina a 11,90 m: la lectura en la carrocería gira más cerrado, y la biblioteca la toma por la excepción y por la fila del New Routemaster.
- **Las filas.** Las cotas de las dos filas suman su largo (2,532 + 5,4 + 2,56 = 10,492 m y 2,611 + 6 + 2,621 = 11,232 m), y las del StreetDeck con su frente Stealth repiten la ficha de Wrightbus. En la tabla no suma la fila del Optare Solo anterior a 2011 (0,655 + 6,225 + 2,562 = 9,442 m frente a los 9,542 m impresos), y la del Volvo B5L con carrocería E400 MMC difiere en 1 mm.
- **Los dos frentes del StreetDeck.** La tabla da un solo círculo para el frente corto (2,532 m) y para el Stealth (2,607 m), el de la ficha de Wrightbus. El ángulo se calcula con el frente corto, que da el menor; con el frente de la ficha, la esquina delantera exterior del modelo pasa a 10,206 m, 5,9 cm por fuera del radio de la tabla.
- **El anillo.** Los dos buses circulan en Gran Bretaña y cumplen el anillo: sus esquinas pasan a 10,206 y 10,900 m, dentro de los 12,50 m, y con la esquina guiada sobre 12,50 m su lado interior pasa a 7,079 y 6,541 m, fuera de los 5,30 m. Como en los Menarini Citymood, la fórmula de pared supone la esquina en ángulo recto de la planta, que pasa por fuera del frente redondeado del bus: el ángulo sale algo mayor que el real.

## Lo que la biblioteca deriva o supone

- **El radio de Alexander Dennis, leído en la carrocería.** Sus fichas dan un «Turning radius» por largo y no dicen dónde lo miden. Por decisión del mantenedor (1-12-2026), se lee en la carrocería, en los modelos diésel y en los eléctricos: a giro máximo, la esquina delantera exterior de la planta pasa por él. Lo indican dos cosas:
  - leído así, el radio pide a la rueda delantera interior lo que ADL publica como tope de sus ejes diésel: 54,3° en el Enviro400 de 11,5 m, frente a su tope de 55° (eje Dana NDS80LF), y 51,3° y 55,3° en los Enviro200, frente a su tope de 53° (eje Dana NDS56XLF), dentro del redondeo de sus cotas; los eléctricos piden 55,6° y 54,6°. Leído en el centro de la huella, la rueda interior giraría de 38 a 41°;
  - ADL llama «swept turning circle», el círculo que barre la carrocería, al de su Enviro500 de Suiza.

  Así leídos, giran 48,615° el Enviro400EV de Londres, 48,293° el Enviro400EV de 11,1 m, 48,525° el Enviro400 de 11,5 m y 45,623° y 46,277° los Enviro200 de 10,8 y 8,9 m, con la esquina dentro del anillo. La fórmula de pared supone la esquina en ángulo recto de la planta de cálculo: el frente real es redondeado, así que el ángulo sale algo mayor que el real. Leído en el centro de la huella, la lectura que gira más abierto, el radio daría de 32,700 a 37,405°, y el Enviro400EV de 11,1 m y el Enviro400 de 11,5 m sacarían la esquina del anillo (12,635 y 13,226 m).
- **Las vías.** Ninguna ficha publica la vía. Los archivos la toman a ras del costado, la más ancha, para que la traza de la rueda no quede más angosta que la real. Los ángulos de rueda de arriba y el del Citaro K se calculan con la vía más angosta razonable de la biblioteca, la del O 500 U de Mercedes-Benz a la misma distancia del costado (0,2105 m por lado): 2,129 m en los buses de 2,55 m y 2,049 m en los Enviro200, de 2,47 m. En los buses de ADL, leídos en la carrocería, la vía no cambia el ángulo.
- **Las ruedas dobles.** Ninguna ficha dice si el eje motriz lleva ruedas dobles: se suponen dobles, con el par del O 500 U (0,640 m, con su borde exterior en el costado).
- **Los largos.** Las fichas de ADL redondean sus cotas a 0,1 m:
  - en los Enviro200, voladizos y batalla suman 0,1 m más que el largo (10,9 m en el de 10,8 m y 9,0 m en el de 8,9 m): se toma la suma, el largo mayor, sin recortar ninguna cota;
  - en el Enviro400EV de 11,1 m suman 0,1 m menos (11,0 m): se conserva el largo, y los 0,1 m van al voladizo trasero, de 2,5 m; el delantero, el que fija el giro con la esquina sobre el radio, queda el impreso.
- **Altos y neumáticos.** Los Enviro400 y Enviro400EV de 11,1 m dan «4.2m or 4.3m»: se toma 4,3 m. La ficha del Enviro400EV de 11,1 m da neumáticos 275/70R22,5 y su ficha en línea, 305/70R22,5: se toma el más ancho. Los Enviro200 llevan el neumático opcional, el más ancho, 265/70R19,5. El Citaro K toma su alto con equipo opcional, 3,300 m, el mayor de los tres de su ficha.
- **El Citaro K.** Daimler da el círculo de la huella («Track circle minimal», el Spurkreis) y el de la carrocería («Turning circle»). Como en el eCitaro de la biblioteca, el de la huella se lee en el centro de la huella de la rueda delantera exterior, con la vía más angosta razonable, y gobierna: da 49,060°, y la esquina pasa a 8,820 m, por fuera del círculo de la carrocería (8,642 m); de este saldrían 51,486°. El tope de sus ruedas delanteras, 53°/46°, equivale a 49,3°.
- **Los neumáticos de Wrightbus.** La ficha del StreetDeck Ultroliner imprime un neumático 245/70R22,5, y la del Electroliner, de la misma carrocería y con el mismo eje delantero ZF RL 82 EC, 275/70R22,5: se toma el más ancho. El New Routemaster lleva 315/60R22,5 delante y 275/70R22,5 detrás, según su especificación de construcción. Sus vías y sus ruedas dobles se suponen como en los de Alexander Dennis.
- **Esquinas:** vivas (chaflán 0).

## Cómo se comprueban

- `crates/steerline_engine/tests/published_radius.rs`: los cinco de Alexander Dennis ponen la esquina delantera exterior sobre su radio, leído en la carrocería (`BODY_ONLY`); el Citaro K pone el centro de la huella de la rueda delantera exterior en su círculo de la huella, con la vía más angosta razonable (`AT_TYRE_CENTRE`; con la del archivo pasa 5,4 cm por fuera), y su esquina por fuera del círculo de la carrocería (`CLEARANCE`); el StreetDeck y el New Routemaster, la esquina sobre el círculo de la tabla de TfL, leído en la carrocería (`BODY_ONLY`; la del StreetDeck, donde pasa su frente Stealth, 5,9 cm por fuera).
- `crates/steerline_engine/tests/eu_ring.rs`: el anillo, en los ocho, que citan la reg. 13 y el Reglamento 1230/2012 británico en una fuente de su giro.

## Lo que falta

- **Que Alexander Dennis confirme dónde mide su radio** (la biblioteca lo lee en la carrocería), y **la vía y las ruedas traseras** de todos: habría que pedírselos a los fabricantes.
- **El giro de Wrightbus**, de su ficha: el del StreetDeck y el del New Routemaster salen de la tabla de TfL, por excepción y leídos en la carrocería.
- **El Enviro200EV** de ADL queda fuera: su ficha no publica el tope del eje, y su radio no encaja con ninguna lectura. Leído en la carrocería pediría a la rueda interior de unos 57 a 62°, más que el tope de 53° del Enviro200 diésel; leído en la huella, el de 11,7 m pondría su esquina a 12,93 m, fuera del anillo.
- **El StreetDeck Electroliner** (batalla de 5,580 m), **el GB Kite y el StreetLite** de Wrightbus, y los dos pisos de tres ejes (Enviro400XLB, Volvo B8L), no publican su giro. La tabla de TfL trae el StreetLite DF (fila «Streetlite DF», «Midi bus», de 10,933 m, con un «Turning circle» de 21,290), pero la excepción se limita al StreetDeck y al New Routemaster, de Londres; no trae el StreetDeck Electroliner, el GB Kite ni los de tres ejes.
