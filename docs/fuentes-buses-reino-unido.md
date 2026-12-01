# Buses urbanos del Reino Unido: Alexander Dennis y Mercedes-Benz

Recopilado el 2026-12-01. Los primeros buses urbanos británicos de la biblioteca, con las medidas de las fichas británicas de sus fabricantes, leídas en sus PDF:

- Alexander Dennis (ADL), fichas técnicas por mercado, de tres páginas, con su edición al pie:
  - «Enviro400ev — The crowd-shifter — United Kingdom (London)», edición 09/2026 (v1), del **Enviro400EV de Londres**, de dos pisos y 10,5 m;
  - «Enviro400ev — The crowd-shifter — United Kingdom», edición 06/2026 (v3), del **Enviro400EV** de dos pisos y 11,1 m;
  - «Enviro400 — United Kingdom», edición 11/2026 (v1), del **Enviro400** diésel de dos pisos, de 10,5, 10,9 y 11,5 m: la biblioteca trae el de 11,5 m;
  - «Enviro200 — United Kingdom», edición 11/2026 (v1), del **Enviro200** diésel de un piso, de 8,9 a 11,8 m: la biblioteca trae los de 10,8 y 8,9 m;
  - el eje delantero y su tope, de la ficha «Enviro400 — Double deck bus», edición 03/25, y de la ficha en línea del Enviro200; el círculo del Enviro500, de la ficha «Enviro500 — Double deck bus — Switzerland», edición 07/23.
- Daimler Buses, «THE CITARO. Technical data and equipment at a glance.», la ficha en inglés del Citaro para el Reino Unido (04/2026), del **Mercedes-Benz Citaro K**.

| Id | Vehículo | Largo | Ancho | Alto | Voladizos | Batalla | Giro publicado |
|---|---|---|---|---|---|---|---|
| `ficha-bus-alexander-dennis-enviro400ev-londres` | Enviro400EV de Londres, 2 pisos | 10,500 | 2,550 | 4,300 | 2,700 / 2,400 | 5,400 | «Turning radius» 10,1 |
| `ficha-bus-alexander-dennis-enviro400ev` | Enviro400EV, 2 pisos | 11,100 | 2,550 | 4,300 | 2,700 / 2,500 | 5,900 | «Turning radius» 10,8 |
| `ficha-bus-alexander-dennis-enviro400-115` | Enviro400 de 11,5 m, 2 pisos | 11,500 | 2,550 | 4,300 | 2,650 / 2,450 | 6,400 | «Turning radius» 11,4 |
| `ficha-bus-alexander-dennis-enviro200-108` | Enviro200 de 10,8 m | 10,900 | 2,470 | 2,860 | 2,500 / 2,600 | 5,800 | «Turning radius» 10,8 |
| `ficha-bus-alexander-dennis-enviro200-89` | Enviro200 de 8,9 m | 9,000 | 2,470 | 2,860 | 2,500 / 2,600 | 3,900 | «Turning radius» 8,1 |
| `ficha-bus-mercedes-benz-citaro-k` | Mercedes-Benz Citaro K | 10,633 | 2,550 | 3,300 | 2,805 / 3,430 | 4,398 | «Track circle minimal» 13,138; «Turning circle» 17,284 |

Medidas en metros, sin espejos. Los largos de los Enviro200 y el voladizo trasero del Enviro400EV de 11,1 m no son los impresos (ver abajo).

## El anillo legal británico

Un bus homologado en Gran Bretaña cumple el mismo anillo de la UE:

- Road Vehicles (Construction and Use) Regulations 1986 (SI 1986/1078), texto revisado, reg. 13(1) y (2): todo bus usado por primera vez desde el 1-04-1982 debe poder girar a ambos lados sin que ninguna parte salga de la corona entre dos círculos concéntricos de 12,5 y 5,3 m de radio;
- Reglamento (UE) n.º 1230/2012 de la Comisión, en la versión para Gran Bretaña modificada por la SI 2022/1273, anexo I, parte B (vehículos M2 y M3), puntos 7.1, 7.3.1 y 7.3.2: la homologación británica comprueba el anillo de 12,50 y 5,30 m con el punto delantero más exterior guiado sobre el círculo exterior.

En la biblioteca el anillo **limita el lado seguro** de un bus de fabricante homologado en Gran Bretaña, como el de la UE limita el de los buses homologados en ella ([`fuentes-buses-ue.md`](fuentes-buses-ue.md)): si la lectura del lado seguro de un radio ambiguo deja la esquina delantera exterior más allá de 12,50 m, el giro se limita al anillo, con la esquina sobre 12,50 m, el giro más abierto que la ley permite. Ninguna ficha dice que su bus esté homologado en Gran Bretaña: se infiere de su mercado, el de la ficha («United Kingdom» en las de Alexander Dennis; la edición para el Reino Unido en la del Citaro K).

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
- **Esquinas:** vivas (chaflán 0).

## Cómo se comprueban

- `crates/steerline_engine/tests/published_radius.rs`: los cinco de Alexander Dennis ponen la esquina delantera exterior sobre su radio, leído en la carrocería (`BODY_ONLY`); el Citaro K pone el centro de la huella de la rueda delantera exterior en su círculo de la huella, con la vía más angosta razonable (`AT_TYRE_CENTRE`; con la del archivo pasa 5,4 cm por fuera), y su esquina por fuera del círculo de la carrocería (`CLEARANCE`).
- `crates/steerline_engine/tests/eu_ring.rs`: el anillo, en los seis, que citan la reg. 13 y el Reglamento 1230/2012 británico en una fuente de su giro.

## Lo que falta

- **Que Alexander Dennis confirme dónde mide su radio** (la biblioteca lo lee en la carrocería), y **la vía y las ruedas traseras** de todos: habría que pedírselos a los fabricantes.
- **El Enviro200EV** de ADL queda fuera: su ficha no publica el tope del eje, y su radio no encaja con ninguna lectura. Leído en la carrocería pediría a la rueda interior de unos 57 a 62°, más que el tope de 53° del Enviro200 diésel; leído en la huella, el de 11,7 m pondría su esquina a 12,93 m, fuera del anillo.
- **Wrightbus** (StreetDeck, GB Kite, StreetLite) y los dos pisos de tres ejes (Enviro400XLB, Volvo B8L) no publican su giro.
