# Buses urbanos de México

Recopilado el 2026-12-02. Tres buses urbanos que circulan en México, con las medidas de las fichas de sus fabricantes, leídas en sus PDF:

- Volvo Buses México, fichas técnicas del **Volvo Access Euro 6** (archivo «Access Euro 6 2024») y del **Volvo Procity Euro 6** (archivo «Procity Euro 6_2024»), de dos páginas cada una y sin fecha impresa. Son fichas del mercado mexicano: su mercado es «México».
- Irizar e-mobility, ficha técnica del **Irizar ie tram 12 m**, en castellano (tres páginas, sin fecha impresa), como las del ie bus 12 m y el ie tram 18 m de la biblioteca ([`fuentes-buses-ue.md`](fuentes-buses-ue.md)). No se halló una ficha mexicana: la de Irizar e-mobility vale para todos los países («Este dato puede variar según la legislación de cada país»), así que su mercado es «Internacional». Es el bus del IE-TRAM de Mérida, en Yucatán, según la nota de prensa de Irizar e-mobility del 14-12-2023.

| Id | Vehículo | Largo | Ancho | Alto | Voladizos | Batalla | Neumáticos | Giro publicado | Ángulo |
|---|---|---|---|---|---|---|---|---|---|
| `ficha-bus-volvo-access-euro-6` | Volvo Access Euro 6 | 12,500 | 2,500 | 3,250 | 2,950 / 3,490 | 6,060 | 295/80 R 22,5 | radios «exterior, llanta delantera» 9,000 y «exterior, defensa» 11,000 | 47,185° |
| `ficha-bus-volvo-procity-euro-6` | Volvo Procity Euro 6 | 11,380 | 2,500 | 3,100 | 2,690 / 3,490 | 5,200 | 295/80 R 22,5 | radios 8,000 y 10,000 | 45,895° |
| `ficha-bus-irizar-ie-tram-12` | Irizar ie tram 12 m | 12,160 | 2,550 | 3,400 | 2,805 / 3,400 | 5,955 | — | «Diámetro de giro» 21,374 | 37,326° |

Medidas en metros, sin espejos; el ángulo es el de dirección equivalente a baja velocidad del archivo. Las fichas de Volvo separan los miles con coma («12,500» mm), salvo en el ancho del Procity («2.500»), y la de Irizar, con punto. Ninguna publica las vías, y la de Irizar tampoco los neumáticos. El ie tram 12 m tiene la planta y el diámetro de giro del ie bus 12 m de la biblioteca; solo cambia el alto, 3,400 m frente a 3,300 m.

## Los dos radios de Volvo

Las fichas de Volvo Buses México dan dos radios: el «Radio de giro (exterior, llanta delantera)», que no dice en qué punto del neumático se mide, y el «Radio de giro (exterior, defensa)», el que barre la carrocería, como un radio entre paredes. No dan el ángulo de giro: llaman «Rígido» al eje delantero, sin nombrar su modelo.

- **Manda la llanta.** Su radio se lee en el centro de la huella de la rueda delantera exterior, la lectura que la biblioteca da por defecto y la que gira más abierto. Como el ángulo sale menor con una vía más angosta, se calcula con la más angosta razonable, la del O 500 U de la biblioteca a la misma distancia del costado: 2,50 − (2,515 − 2,094) = 2,079 m. Da 47,185° en el Access y 45,895° en el Procity. El de la defensa, leído en la esquina viva de la planta, daría 50,137° y 46,737°, un giro más cerrado.
- **Con la vía del archivo.** El archivo guarda la vía a ras del costado, 2,205 m, para que la traza de las ruedas no quede más angosta que la real. Con ella, a giro máximo, el centro de la huella de la rueda delantera exterior pasa a 9,047 y 8,048 m, 4,7 y 4,8 cm por fuera del radio publicado, y la esquina delantera exterior, a 11,327 y 10,090 m, 32,7 y 9,0 cm por fuera del radio de la defensa.
- **El frente.** Las fichas no tienen planta ni otra cifra que dé el radio de las esquinas delanteras: se conserva la esquina viva (ρ = 0). Un frente redondeado pasa por dentro de ella, y con él la defensa daría un ángulo menor. En el Access, 49,384° con esquinas de 0,20 m de radio y 48,652° con 0,40 m: la llanta sigue mandando mientras ese radio no pase de 0,81 m. En el Procity, 45,981° con 0,20 m y 45,249° con 0,40 m: la defensa mandaría desde 0,23 m, y el ángulo real podría ser hasta 0,646° menor que el del archivo. Su `derived` lo dice.

## El diámetro del ie tram 12 m y el anillo legal

- **La lectura.** Como las de los otros Irizar, su ficha da un solo «Diámetro de giro», 21,374 m, sin decir qué traza. Se lee en el centro de la huella de la rueda delantera exterior, la lectura que gira más abierto, con la vía más angosta razonable, la del O 500 U a la misma distancia del costado (2,55 − 0,421 = 2,129 m): 37,326°. Con la vía del archivo, a ras del costado (2,25 m), el centro de la huella pasa a 10,737 m, 5,0 cm por fuera del radio publicado. Leído en la carrocería, el diámetro daría 50,859°, un giro mucho más cerrado.
- **El anillo.** La ficha declara el reglamento de seguridad general de la UE («Normativa de seguridad» GSR2): el bus es de los homologados en la UE, cuyo giro limita el anillo legal de 12,50 y 5,30 m ([`fuentes-buses-ue.md`](fuentes-buses-ue.md), «El anillo legal de la UE»). Con 37,326°, la esquina viva de la planta pasaría a 12,620 m del centro de giro, fuera de los 12,50 m; pero el bus guía sobre ellos el punto más exterior de su frente, que es redondeado.
- **El frente, medido.** Los dos planos de butacas de la p. 3 de la ficha son dibujos vectoriales del contorno del bus a escala dentro del 1,9 %: con el largo de 12,160 m como escala (19,815 pt por metro), el ancho mide 2,596 m frente a los 2,550 m de la ficha. Desde la esquina viva, por la diagonal a 45° hacia dentro, el contorno queda de 0,3056 a 0,3248 m, y ρ = 0,3248 / (√2 − 1) = 0,784 m, que se toma de 0,79 m. Los ocho valores, de las dos esquinas, con las dos escalas y en los dos planos, van de 0,724 a 0,784 m.
- **El anillo no limita.** Con ese frente, a giro máximo, su punto más exterior pasa a 12,293 m, dentro del anillo. Bastaría un radio de 0,30 m (0,2902 m), y también el de 0,41 m que se midió en el plano del ie tram 18 m (12,450 m). Los planos de los dos buses no dan el mismo frente (de 0,72 a 0,78 m en los de este, 0,40 m en el del 18 m): cada bus toma el radio de sus propios planos. El giro se queda en 37,326°, y con ese punto guiado sobre 12,50 m el lado interior pasa a 6,819 m, fuera de los 5,30 m.
- **El ie bus 12 m, en cambio**, de la misma planta y el mismo diámetro, se limita al anillo con la esquina viva (37,927°), porque sus planos de butacas no están a escala: su largo y su ancho difieren un 7 %.

## Lo que la biblioteca deriva o supone

- **Vías y neumáticos.** Sin vía publicada, la delantera se toma a ras del costado, para que la traza de la rueda no quede más angosta que la real: con los neumáticos 295/80 R 22,5 de Volvo (0,295 m de sección), 2,205 m, y con un neumático de 0,30 m en el ie tram, cuya ficha no da los neumáticos, 2,25 m, como en los otros Irizar. El ángulo, en cambio, se calcula con la vía más angosta razonable (ver arriba).
- **Las ruedas dobles.** La vista trasera de la ficha del Access dibuja ruedas dobles en el eje trasero; las fichas del Procity y del ie tram no dicen si las lleva, y se suponen dobles, la huella más ancha. Ninguna da la separación del par: se toma la del O 500 U de la biblioteca, cuya ficha acota un par de 0,640 m con neumáticos de 0,275 m y 0,090 m entre ellos. En los Volvo, con sus neumáticos de 0,295 m, el par mide 2 × 0,295 + 0,090 = 0,680 m (vía trasera de 1,820 m), y en el ie tram, sin neumático publicado, 0,640 m (1,910 m), con el borde exterior en el costado.
- **Sin tope de eje.** Ninguna ficha da el ángulo de giro ni el modelo del eje delantero: el giro no se limita.
- **Esquinas:** vivas en la huella (chaflán 0). El frente redondeado del ie tram solo ubica su punto más exterior en la comprobación del anillo.
- **Alturas:** las de las fichas, el «Alto total» (cota C) de los Volvo y la «Altura máxima» del ie tram.
- **Tiempo de tope a tope:** ninguna ficha lo publica. Los tres caben en los buses rígidos de las láminas de Auckland Transport (de 11,3 a 14,5 m) y toman sus 6 s ([fuentes-tope-a-tope.md](fuentes-tope-a-tope.md)).

## Los dibujos

En México se circula por la derecha: los tres llevan sus puertas a la derecha. El Access, dos puertas plegables de dos hojas, la delantera delante del eje delantero y la central entre los ejes («frontal e intermedia»). El Procity, dos, la delantera delante del eje y la otra detrás del eje trasero, donde la dibuja la vista lateral de su ficha (el texto de la ficha la llama «intermedia»). El ie tram, tres, como en sus planos de butacas: la delantera, de una hoja (0,80 m de ancho en su ficha), delante del eje, la central entre los ejes y la trasera detrás del eje trasero, las dos de dos hojas. Sus modelos 3D ponen las puertas y las ventanas donde las dibujan las fichas de Volvo y las imágenes del ie tram de Irizar e-mobility, y sus vistas en planta, lo que llevan sobre el techo: el Access, las tres salidas de emergencia («3 salidas de emergencia en toldo») y los tres domos que dibuja su ficha, sin el climatizador, que es opcional; el Procity, cuyo dibujo no muestra nada sobre el techo, y el ie tram, de techo liso, no llevan nada a la vista. Los colores son los de los dibujos de las fichas de Volvo (azul, con la banda de ventanas negra) y los de las imágenes del ie tram de Irizar e-mobility (azul marino casi negro, con el faldón y el marco del frente plateados).

## Cómo se comprueban

- `crates/steerline_engine/tests/published_radius.rs`: los tres están en `AT_TYRE_CENTRE`, con el radio por el que pasa a giro máximo el centro de la huella de la rueda delantera exterior con la vía del archivo: 4,7, 4,8 y 5,0 cm por fuera del publicado, sobre el que queda con la vía más angosta razonable. Los Volvo están también en `CLEARANCE`: su esquina delantera exterior pasa por fuera de su radio de la defensa. El ie tram está en `RING_INSIDE`: el arco de su frente redondeado (ρ = 0,79 m, en `FRONT_CORNERS`, en `crates/steerline_engine/tests/common/front_corners.rs`) pasa dentro de los 12,50 m del anillo, y su esquina viva, fuera.
- `crates/steerline_engine/tests/eu_ring.rs`: el anillo entero en el ie tram, con los buses homologados en la UE (`EU_TYPE_APPROVED`).

## Lo que falta

- **Las vías** de los tres, **los neumáticos** del ie tram, **las ruedas dobles** (si las llevan el Procity y el ie tram, y la separación del par en los tres) y **en qué punto del neumático** miden Volvo su radio de la llanta e Irizar su diámetro: habría que pedírselos a los fabricantes.
- **El frente de los Volvo**: sus fichas no dan con qué medir el redondeo de sus esquinas delanteras. En el Procity, un frente de esquinas de 0,23 m de radio o más haría mandar el radio de la defensa.
- **El eje delantero de los Volvo**: sus fichas no lo nombran ni dan su ángulo de giro. Si tuviera un tope menor que el ángulo de su radio publicado, el bus real giraría más abierto que el modelo; habría que confirmarlo con Volvo.

## Buses que no entran

- **El Volvo Access 15 M Euro 6**, de tres ejes, con un eje adicional direccional: las cotas de su ficha repiten las del Access de 12,5 m y no suman sus 15,000 m.
- **Los chasis de Mercedes-Benz Autobuses México** (eO500 U 2134, OH 1621/55 LE, MBO 1421/60 y OF 1421/48): el alto y el largo del bus terminado dependen del carrocero, y aún no se leyó la ficha de una carrocería de referencia.
- **El O 500 M y el O 500 U 1928/59 Euro 6**, chasis de Mercedes-Benz Autobuses México como los anteriores: su vista lateral, además, mide 288 y 264 mm más que la cadena de cotas de su planta, sin que la ficha diga por qué. El O 500 U de la biblioteca es el de la ficha argentina (1826/59).
- **El Alexander Dennis Enviro500 de dos pisos**: su eje de cola es direccional, y de cuánto gire depende su ángulo; Steerline no lo modela.
- **Los Volvo B8R/B8RLE**: son chasis, y su ficha no da un círculo de giro.
- **Los trolebuses Yutong del STE de la Ciudad de México** (ZK5120C y ZK5180C): no se halló una ficha con sus cotas ni con su giro.
