# Motocicletas y triciclo de reparto

## Motocicletas de dos ruedas

Las tres versiones llevan una rueda por eje. La ficha de Yamaha corresponde al mercado chileno. Las dos fichas de Honda identifican la versión japonesa mediante su código de tipo.

| Medida | Yamaha New MT-03 | Honda PCX160 | Honda CRF250L |
|---|---:|---:|---:|
| Tipo | Moto de calle | Scooter urbano | Moto de doble propósito |
| Mercado y versión | Chile, New MT-03 con tablero nuevo y USB-A | Japón, 8BK-KF47, enero de 2025 | Japón, JBK-MD38, abril de 2012 |
| Largo × ancho × alto (m) | 2,090 × 0,755 × 1,075 | 1,935 × 0,740 × 1,125 | 2,195 × 0,815 × 1,195 |
| Distancia entre ejes (m) | 1,380 | 1,315 | 1,445 |
| Despeje al suelo (m) | 0,160 | 0,135 | 0,255 |
| Masa publicada (kg) | 167 | 134 | 143 |
| Radio mínimo publicado (m) | **2,9** | **1,9** | **2,3** |
| Neumático delantero | 110/70R17 M/C (54H) | 110/70-14 M/C 50P | 3.00-21 51P |
| Neumático trasero | 140/70R17 M/C (66H) | 130/70-13 M/C 63P | 120/80-18 M/C 62P |
| Tope mecánico de manubrio publicado | Sin dato | Sin dato | 45° por lado |
| Suma de voladizos (m), calculada como largo menos distancia entre ejes | 0,710 | 0,620 | 0,750 |

- **Yamaha New MT-03.** La ficha chilena indica el radio y las medidas de los dos neumáticos radiales sin cámara. En el apartado de chasis, los 25° corresponden a la inclinación del eje de dirección, no al giro del manubrio, que Yamaha no publica. Yamaha tampoco dice dónde mide el radio de 2,9 m, el mismo de su manual europeo del propietario. El cálculo lo toma en el centro de la huella delantera, como el ensayo japonés descrito abajo, porque es la lectura que da el giro más amplio. El ángulo equivalente es **28,4°** y el borde exterior del neumático pasa a 2,949 m. La ficha chilena publica 0,745 m de ancho y 1,070 m de alto, y Yamaha Europa, 0,755 y 1,075 m para la misma moto 2025: el cálculo toma los mayores. Ambos anchos son del manubrio, sin espejos. El voladizo delantero es el radio del neumático delantero, de 0,293 m, porque en la foto de estudio lateral que publica Yamaha Motor Europe de la MT-03 2025 el neumático es el punto más adelantado; el trasero, hasta el soporte del portapatente, es el resto del largo, 0,417 m. Yamaha Motos Chile, ficha técnica Nueva MT-03 (enero de 2026), «Especificaciones», apartados Chasis y Dimensiones · Yamaha Motor Europe, ficha técnica MT-03 2025, p. 4, Dimensions · Yamaha Motor Europe, foto de estudio de la MT-03 2025 en Icon Blue, vista lateral · Yamaha Motor Europe, manual del propietario MT-03 (MTN320-A), Specifications.
- **Honda PCX160.** La hoja de enero de 2025 distingue el modelo de 156 cm³ con el código 8BK-KF47. Sus medidas, neumáticos y radio mínimo son los de la solicitud de certificación de tipo japonesa, de modo que el radio de 1,9 m sigue el ensayo descrito abajo: se mide en el centro de la huella delantera, la lectura que además da el giro más amplio. El ángulo equivalente es **43,8°** y el borde exterior del neumático pasa a 1,940 m; Honda no publica el giro del manubrio. El plano acotado de Honda, con las vistas lateral, superior, frontal y trasera de esta misma versión, pone el frente en el neumático delantero y la cola en la punta del guardabarros trasero: el voladizo delantero es el radio del neumático 110/70-14, 0,255 m, y el trasero, 0,365 m. El ancho de 0,740 m llega a los extremos del manubrio y el alto de 1,125 m, al borde del parabrisas; los espejos, que suben a unos 1,24 m y abren unos 0,88 m, no se cuentan. Honda, especificaciones PCX / PCX160 (8BK-KF47, enero de 2025), p. 1 · Honda, plano acotado del PCX160, p. 1.
- **Honda CRF250L.** Honda publica tanto el giro de manubrio de 45° por lado como el radio mínimo, además de un lanzamiento de 27°35′ y un avance de 113 mm. Las tres magnitudes describen aspectos distintos de la dirección. El plano acotado de la lámina técnica pone el frente en el neumático delantero y la cola en la punta del portapatente, a 0,411 m del eje trasero; el voladizo delantero es el radio del neumático 3.00-21, 0,339 m. El alto total de 1,195 m llega al borde de la careta del faro: los espejos, que en la foto lateral del comunicado de lanzamiento de Honda suben a cerca de 1,4 m, no se cuentan en él. Honda, comunicado de lanzamiento de la CRF250L (13 de abril de 2012), equipamiento y especificaciones · Honda, lámina técnica (Fact Book) de la CRF250L, abril de 2012: plano acotado, giro de manubrio y especificaciones, pp. 9, 19 y 21.

### Referencia para el cálculo de giro

El ensayo japonés para dos ruedas mide el diámetro de la trayectoria del **centro de la huella del neumático delantero** al girar a tope a izquierda y derecha. Se empuja la moto en neutro sobre pavimento horizontal, con la rueda trasera vertical. En cada sentido se divide el diámetro por dos y se redondea el radio hacia arriba a la décima de metro. NALTEC, procedimiento de ensayo TRIAS 06-001-01, apartados 2, 3.2 y 4.3.

Si se adopta esa referencia para las dos Honda, un modelo plano de una sola huella reproduce el radio publicado con `δ = asin(distancia_entre_ejes / radio_delantero)`. El ángulo equivalente calculado es **43,8° para la PCX160** y **38,9° para la CRF250L**. Son aproximaciones a partir de radios publicados a una décima de metro. Las fichas de Honda omiten el procedimiento de medición específico de cada unidad. En la CRF250L el tope mecánico documentado es **45° por lado**. Con ese tope, el lanzamiento y el avance publicados, la huella delantera de la CRF250L describe unos 2,26 m, que el ensayo redondea a 2,3 m: tomar 2,3 m en el centro de la huella hace girar el cálculo más abierto que la moto. Por dentro, el contorno rectangular de 0,815 m de ancho baja a 1,38 m del centro de giro, más adentro que la rueda trasera real (unos 1,59 m).

## Honda Gyro Canopy de reparto

El **2BH-TA03** es un triciclo japonés de 49 cm³ con techo, parabrisas y plataforma de carga. La rueda delantera dirige; las dos traseras van en un eje con diferencial, sin dirección, dentro de una carrocería trasera con el motor. La parte delantera, con el conductor, el techo y la plataforma, se inclina en las curvas sobre esa carrocería trasera, que sigue vertical. La ficha corresponde a la versión de julio de 2022 y el catálogo de abril de 2025 repite sus valores. Honda, especificaciones del Gyro Canopy 2BH-TA03 (julio de 2022), p. 1 · Honda, catálogo Gyro Canopy y Gyro X (abril de 2025), pp. 5, 6 y 8 · Honda, Gyro Canopy, características del bastidor y de la plataforma de carga.

| Medida | Valor |
|---|---:|
| Largo × ancho × alto | 1,895 × 0,660 × 1,690 m |
| Distancia entre ejes | 1,410 m |
| Trocha trasera, centro a centro | 0,495 m |
| Despeje al suelo | 0,085 m |
| Altura de asiento | 0,700 m |
| Masa publicada | 139 kg |
| Neumáticos | 1 delantero 100/100-12 62J y 2 traseros 130/70-8 42L |
| Radio mínimo publicado | **2,0 m** |
| Giro de manubrio publicado | Sin dato |
| Voladizos delantero y trasero | 0,253 y 0,232 m |

- **Medidas.** Son las de la solicitud de certificación de tipo japonesa, salvo el despeje y la altura de asiento, que son datos de Honda. En la foto lateral de la nota de prensa de Honda del 22 de agosto de 2017, de este mismo tipo, el frente es la banda del neumático delantero (el pico del guardabarros queda unos 5 cm detrás) y la cola, el borde de la plataforma de carga de serie, con la barra de luces debajo. De ahí los voladizos derivados: el delantero es el radio nominal del neumático 100/100-12 redondeado hacia arriba, 0,253 m, y el trasero, el resto del largo, 0,232 m. El ancho de 0,660 m es el de la carrocería trasera sobre las dos ruedas: los espejos, que abren más de 0,7 m, no se cuentan, como en las motocicletas. Las cajas de reparto que se montan sobre la plataforma no son de serie: cambian el largo y el alto y no se dibujan.
- **Radio de giro.** El ensayo japonés del radio mínimo mide un vehículo de tres o más ruedas con el conductor a bordo, a paso lento y con la dirección a tope, en el centro de la huella del neumático que queda más afuera, y redondea el radio hacia arriba a la décima de metro. En el Gyro Canopy ese neumático es el delantero, de modo que los 2,0 m se toman en el centro de su huella, la lectura que además da el giro más amplio. Con una sola rueda delantera, el ángulo equivalente es asin(1,410 / 2,0) = **44,8°**; el borde exterior del neumático pasa a 2,036 m y el centro del eje trasero, a 1,418 m. Por fuera, la esquina delantera del contorno de 0,660 m llega a 2,413 m, más afuera que el carenado, los espejos y el neumático delantero girado (2,07 a 2,19 m); por dentro, el contorno baja a 1,088 m, más adentro que el borde interior de la rueda trasera (1,106 m). NALTEC, procedimiento de ensayo TRIAS 06-001-01, apartados 2.1, 3.1 y 4.3.
- **Inclinación.** El cálculo, como el ensayo, supone la marcha a paso lento con la carrocería vertical. En una curva a velocidad, la parte delantera se inclina hacia el centro de giro y el techo se corre hacia dentro: a 10 km/h en el radio mínimo, la inclinación es de unos 21° y el techo se corre unos 0,5 m.
