# Vehículos de diseño de norma

Las fuentes, las medidas y las comprobaciones de los vehículos de diseño de cada norma. Primero van los de la norma urbana chilena, REDEVU; los demás, en la sección de su norma o de su país.

Recopilado el 2026-11-16. Fuente: MINVU, *Manual de Vialidad Urbana: Recomendaciones para el Diseño de Elementos de Infraestructura Vial Urbana* (REDEVU), edición 2009, aprobado por el D.S. N°827 de 2008 (V. y U.). Láminas 2.02.402 A a H, pp. 29 a 36: A en la p. 29, B en la p. 30, C en la p. 31, D en la p. 32, E en la p. 33, F en la p. 34, G en la p. 35 y H en la p. 36.

Cada lámina dibuja un vehículo de diseño con sus medidas y el giro en U a radio mínimo, con tres radios rotulados:
- la rueda delantera exterior;
- el parachoque delantero exterior;
- la línea interior.

Las láminas nombran cada vehículo con un código («CITY-BUSM ASSHTOM 2001», «PM ASSHTOM 2001», «A-BUSM ASSHTOM 2001», «WB-15M ASSHTOM 1994», «90-CAR NEW ZEALAND»…). Aquí se leen como los vehículos de diseño de AASHTO 2001 (el tracto con semirremolque, de AASHTO 1994), métricos, y el automóvil de 4,68 m como el de Nueva Zelanda. Esa lectura es nuestra: las láminas no lo explican.

Ningún documento oficial neozelandés de los que se hallaron da las cotas del «90-CAR NEW ZEALAND». Los autos de diseño neozelandeses que se leyeron no miden 4,68 m: el B85 y el B99 del *Christchurch District Plan* (capítulo 7, Transport, láminas «Appendix 4: B85 Car» y «Appendix 5: B99 Car», de septiembre de 2013) miden 4,910 y 5,200 m, y los autos de los percentiles 50, 85 y 95 de Auckland Transport (*Transport Design Manual – Vehicle Tracking Envelopes*, versión 2, láminas VT0200, VT0100 y VT0201), 4,580, 4,888 y 5,060 m. La RTS 18 de Land Transport New Zealand (*New Zealand on-road tracking curves for heavy motor vehicles*, agosto de 2007) reemplazó un documento parecido de octubre de 1995 (p. 4), sin nombrar a su editor. Que ese documento fuera *New Zealand on road tracking curves*, de la Land Transport Safety Authority, con el auto del percentil 90, y que la RTS 18 quitara la curva de ese auto, no lo dice la RTS 18: se vio en el resumen de un buscador (extracto de búsqueda, la marca de lo que solo se vio así).

**Advertencia de la propia norma (p. 28):** los radios de giro de estas láminas «no corresponden exactamente» a la tipología de la Tabla 2.02.402 A. Son valores típicos «que no son siempre los más restrictivos para el diseño». Un vehículo real de la misma clase puede necesitar más espacio que el de la lámina.

| Id | Lámina | Vehículo | Ancho | Largo | Voladizo del. | Entre ejes | Rueda del. ext. | Parachoque ext. | Interior |
|---|---|---|---|---|---|---|---|---|---|
| `redevu-auto-468` | 2.02.402A | Automóvil | 1,75 | 4,68 | 1,00 | 2,61 | 7,55 | 7,94 | 5,32 |
| `redevu-auto-579` | 2.02.402B | Automóvil (P) | 2,13 | 5,79 | 0,91 | 3,35 | 7,31 | 7,78 | 4,37 |
| `redevu-bus-interurbano` | 2.02.402C | Bus interurbano (CITY-BUS) | 2,59 | 12,20 | 2,13 | 7,62 | 13,48 | 14,59 | 8,43 |
| `redevu-camion-2-ejes` | 2.02.402D | Camión de 2 ejes (SU) | 2,44 | 9,15 | 1,22 | 6,10 | 12,62 | 13,28 | 8,63 |
| `redevu-bus-clase-a` | 2.02.402E | Bus Transantiago clase A (S-BUS-11) | 2,44 | 10,91 | 0,76 | 6,49 | 11,64 | 12,06 | 7,29 |
| `redevu-bus-articulado-clase-c` | 2.02.402F | Bus Transantiago clase C, articulado (A-BUS) | 2,59 | 18,29 | 2,62 | 6,71 + 1,89 / 4,02 | 11,88 | 13,52 | 6,46 |
| `redevu-tracto-semirremolque` | 2.02.402G | Camión semirremolque (WB-15) | 2,60 | 16,70 (suma) | 0,90 | 5,50 + 0,00 / 9,10 | 13,62 | 14,0 | 5,87 |
| `redevu-bus-clase-b` | 2.02.402H | Bus Transantiago clase B, eje trasero doble (BUS-14, opción B) | 2,59 | 13,72 | 1,83 | 8,69 al centro del eje doble | 13,42 | 14,6 | 7,75 |

Medidas en metros. En el articulado, 6,71 m va del eje delantero al eje medio, 1,89 m del eje medio a la articulación y 4,02 m de la articulación al eje trasero. En el tracto con semirremolque, 5,50 m va del eje delantero al centro del eje doble del tracto, 0,00 m de ese centro al pivote y 9,10 m del pivote al centro del eje doble del semirremolque; la lámina acota además el semirremolque (11,60 m, con su frente 1,30 m por delante del pivote) y la cabina (3,00 m), pero no el largo total.

## Cómo se leyeron

- **Cotas:** salen de la capa de texto del PDF y se asignaron sobre la imagen de cada lámina. Las vistas laterales no están a escala, así que lo que la lámina no rotula (los voladizos traseros) se obtiene por resta y va marcado como derivado.
- **Radios:**
  - el rótulo «max» termina siempre en la trayectoria roja exterior, la del parachoque delantero;
  - el «min» mayor termina en la trayectoria verde exterior, la de las ruedas delanteras;
  - el «min» menor termina en la línea más interior.

  Cada flecha, prolongada, pasa por el centro del giro, y sus radios medidos coinciden con los rótulos dentro de unos 0,15 m.
- **Lámina C:** sus rótulos quedan entre 0,12 y 0,20 m por debajo de su propio dibujo:
  - rueda delantera exterior: rótulo 13,48, dibujada a 13,60;
  - parachoque: rótulo 14,59, dibujado a 14,75;
  - línea interior: rótulo 8,43, dibujada a entre 8,55 y 8,63.
- **Lámina H:** en el rótulo nombra el vehículo de la lámina C («opción A»), pero la vista lateral y los radios son los del BUS-14 de 13,72 m («opción B»).
- **Lámina G:** todas sus cotas están en la capa de texto, pero sueltas («5.500.90», «1.30 9.10», «3.00 11.60»); cada una se asignó sobre la imagen de la página, renderizada. La cota «0.00» va del pivote a la línea de cota de 5,50 m, que termina entre los dos ejes del tracto; la vista lateral no está a escala y dibuja el pivote algo por delante. Los rótulos «14,0 max», «13,62 min» y «5,87 min» siguen la misma regla que las otras láminas. Medidos sobre el dibujo, con la escala de la cota «24,9» (la distancia entre las dos rectas de la trayectoria del eje), dan 13,96, 13,54 y entre 5,8 y 5,9 m. Esa cota da además el radio del eje delantero: 12,45 m.

## Lo que la biblioteca deriva o supone

Cada valor va marcado como derivado o supuesto, con su regla, en el archivo de cada vehículo (`crates/steerline_engine/vehicles/`):

- **Ángulo de dirección:** ninguna lámina lo da. Se deriva del radio de la rueda delantera exterior, para que a giro máximo el borde exterior de esa rueda pase justo por él.

  A giro máximo y en régimen, el modelo reproduce los otros dos radios de cada lámina:
  - la mayoría queda dentro de 3 cm;
  - el bus clase B queda 0,07 m más afuera en el parachoque y 0,11 m más adentro en la línea interior, es decir, más ancho;
  - **el bus interurbano queda 0,20 m más afuera en el parachoque, pero su línea interior queda a 8,53 m del centro: 0,10 m por fuera del rótulo 8,43 m, más angosta por dentro.** La lámina C dibuja esa línea a 8,55–8,63 m, y todos sus rótulos quedan entre 0,12 y 0,20 m bajo su propio dibujo, así que el modelo queda dentro de lo dibujado pero no de lo rotulado. El archivo del vehículo lo dice.

  La prueba `crates/steerline_engine/tests/redevu.rs` exige que la huella no sea más angosta que la de la lámina por más de 3 cm. La única excepción es esa línea interior del bus interurbano: la prueba deja a la vista sus 0,10 m, y falla si cambian (`INTERURBANO_INNER_OUTSIDE`).
- **Vías y neumáticos:** ninguna lámina los da. El borde exterior de cada rueda se pone en el costado de la carrocería, con un neumático de 0,30 m. Así las trazas de las ruedas quedan iguales o por fuera de las reales.
- **Ejes dobles:** el bus clase B y el tracto con semirremolque se tratan con un eje equivalente en el centro de cada eje doble, que es donde la lámina acota las distancias.
- **Tracto con semirremolque (lámina G):**
  - El pivote va sobre el centro del eje doble del tracto (la cota 0,00 de la lámina).
  - El voladizo trasero del semirremolque es 11,60 − 1,30 − 9,10 = 1,20 m, desde el centro de su eje doble; el largo total, 0,90 + 5,50 + 9,10 + 1,20 = 16,70 m.
  - **Voladizo trasero del tracto: 1,35 m, supuesto.** La lámina no da cuánto sobresale el bastidor del tracto detrás de su eje doble. Se usa el mismo valor que en los tractos de AASHTO (ver más abajo).
  - El ángulo de dirección se deriva del radio de la rueda delantera exterior, 13,62 m, con la rueda en el costado: 26,235°. El eje delantero gira entonces con radio 12,44 m, el 12,45 m de la cota «24,9». Los dos radios juntos pondrían la rueda 9 mm dentro del costado, así que queda en el costado.
  - Las ruedas del semirremolque se abren 46 mm por lado: con el borde en el costado, en el giro en U el modelo pasaba 45 mm por fuera de la línea interior de la lámina (5,915 m frente a 5,87).
- **Fuelle del articulado:** la carrocería delantera mide 10,61 m y termina 0,61 m antes de la articulación; la trasera mide 6,46 m y empieza 0,61 m después. El fuelle de 1,22 m que las une no tiene medida propia.

  En un recorrido normal, la carrocería trasera pasa sobre ese espacio y lo cubre. Pero al comienzo de un recorrido más corto que el fuelle, ninguna carrocería pasa por ahí. Por eso la huella agrega, en cada articulación, la envolvente de la cola de una carrocería y el frente de la otra.

  Dos pruebas lo comprueban:
  - `the_bellows_is_covered_even_before_the_bus_moves_over_it`, que falla sin esa envolvente;
  - `the_bellows_of_the_articulated_bus_is_inside_the_footprint`, en una curva en S a radio mínimo.

  En una unidad arrastrada, el voladizo delantero se mide desde el enganche: es −0,61 m porque la carrocería trasera empieza detrás de la articulación.
- **Esquinas:** vivas (chaflán 0), como las dibujan las láminas.
- **Ángulo máximo de articulación:** la lámina no lo da, así que no se fija y no se marca ningún tramo por pasarlo.

La lámina G dibuja un giro en U: una recta de entrada, media vuelta y una recta de salida. El tracto con semirremolque no llega a un giro estable en ella, así que no se comprueba en régimen como los vehículos rígidos, sino con ese giro, como los tractos de AASHTO, con el centro del eje delantero en su círculo (prueba `the_semitrailer_u_turn_is_at_least_as_wide_as_the_sheet`, en `crates/steerline_engine/tests/redevu.rs`):

| Id | Parachoque exterior (lámina) | Línea interior (lámina) | Radio del eje delantero (lámina) | Articulación |
|---|---|---|---|---|
| `redevu-tracto-semirremolque` | 14,008 (14,0) | 5,869 (5,87) | 12,442 (24,9 / 2 = 12,45) | 48,3° (la lámina no la da) |

La prueba exige que el parachoque no quede por dentro del de la lámina por más de 3 cm, y que la línea interior no quede por fuera, ni más de 3 mm por dentro.

## Los dos giros de 180° de las pruebas

Las pruebas de muchas normas repiten, como la de la lámina G, el giro de 180° que la norma dibuja o acota. Lo hacen de una de estas dos maneras, y cada sección dice cuál usa:

- **Con el centro del eje delantero en su círculo** (`minimum_turn`, en `crates/steerline_engine/tests/common/mod.rs`). Ese centro va por una recta, da media vuelta por el círculo de su giro a tope y sale por otra recta. La rueda delantera exterior comienza el giro por fuera de su radio y se cierra hasta él.
- **Con la rueda delantera exterior en su radio desde el inicio** (`table_turn`, en el mismo archivo). La que va por la recta, la media vuelta y la otra recta es la cara exterior de esa rueda, y la dirección toma en cada punto el ángulo que hace falta.

En un giro sostenido las dos dan lo mismo; en uno de 180°, no. Un mismo bus, el DV3 de Etiopía y el DV-3 de Uganda, pasa por dentro a 7,79 m del centro con la primera y a 7,75 m con la segunda, 4 cm menos. Los giros de otros ángulos se hacen de las mismas dos maneras. Las secciones que usan otra maniobra la describen.

## Tractos con semirremolque de AASHTO

Recopilado el 2026-11-16. Fuente: AASHTO, *A Policy on Geometric Design of Highways and Streets*, 7.ª edición (2018):
- la Tabla 2-4b «Design Vehicle Dimensions (Metric Units)», p. 2-57, con las dimensiones en metros;
- la Tabla 2-5b «Minimum Turning Radii of Design Vehicles (Metric Units)», p. 2-60, con los radios mínimos;
- una figura «Minimum Turning Path for … Design Vehicle» por vehículo: Figura 2-22 (WB-40 [WB-12]), p. 2-75; Figura 2-23 (WB-62 [WB-19]), p. 2-76; Figura 2-24 (WB-67 [WB-20]), p. 2-77.

AASHTO da los mismos radios en pies en la Tabla 2-5a «Minimum Turning Radii of Design Vehicles (U.S. Customary Units)», p. 2-59. La tabla métrica viene de convertir los pies, pero dos radios interiores no coinciden con su redondeo:
- 7,4 ft son 2,256 m, y la tabla dice 2,25;
- 1,9 ft son 0,579 m, y la tabla dice 0,59.

Donde difieren, la biblioteca toma el menor, que es el del lado ancho.

AASHTO es la norma de Estados Unidos, no una universal. En la región es una referencia frecuente. Las láminas de REDEVU rotulan sus vehículos con códigos que aquí se leen como de AASHTO 2001 (ver arriba). El manual mexicano (SCT 2018, Figura III.11) vuelve a dibujar el WB-62 con sus mismos ángulos.

| Id | Vehículo | Ancho | Largo | Voladizo del. | WB1 | WB2 | Voladizo tras. | Radio mínimo de diseño | Línea central | Interior | Dirección | Articulación |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| `aashto-wb-12` | WB-12 [WB-40] | 2,44 | 13,87 | 0,91 | 3,81 | 7,77 | 1,37 | 12,16 | 10,97 | 5,88 | 20,3° | 46° |
| `aashto-wb-19` | WB-19 [WB-62] | 2,59 | 21,03 | 1,22 | 5,94 | 12,50 | 1,37 | 13,66 | 12,50 | 2,25 | 28,4° | 65° |
| `aashto-wb-20` | WB-20 [WB-67] | 2,59 | 22,40 | 1,22 | 5,94 | 13,87 | 1,37 | 13,66 | 12,50 | 0,59 (1,9 ft = 0,579) | 28,4° | 68,5° |

Medidas en metros:
- WB1 es la distancia entre ejes del tracto.
- WB2 va del pivote al centro del eje (o tándem) trasero del semirremolque.
- El radio mínimo de diseño se mide en la rueda delantera exterior, y la línea central en el centro del eje delantero.
- El radio interior es el mínimo del giro de 180°. Dirección y articulación son los ángulos que da la figura de cada vehículo.

### Lo que la biblioteca deriva o supone

- **Voladizo trasero del tracto: 1,35 m, supuesto.** AASHTO no tabula cuánto sobresale el bastidor del tracto detrás de su eje motriz, y la huella depende de ese dato: en un giro cerrado, la cola del tracto sale por el costado interior del semirremolque. La figura del WB-62 (Figura 2-23, p. 2-76) rotula una cota de 1,35 m [4,4 ft] junto al tándem del tracto; el manual mexicano (SCT, *Manual de Proyecto Geométrico de Carreteras* 2018, Figura III.11) la repite. Se lee como el fin del bastidor desde el centro del tándem, aunque la figura no lo dice y la cota coincide también con el tren de apoyo del semirremolque.

  La norma española de trazado (Orden FOM/273/2016, Tabla A3.1) permite deducir 1,00 m para su tractora. Se eligió 1,35 m porque da una huella más ancha. Se usa el mismo valor en los tres tractos.
- **Pivote sobre el eje trasero del tracto (desplazamiento 0).** La tabla da del pivote al centro del tándem trasero lo mismo que WB2, y la figura del WB-62 cierra así: 5,94 + 12,50 + 0,61 = 19,05 m, la cota del eje delantero al último eje.
- **Ejes dobles:** cada tándem se trata con un eje equivalente en su centro.
- **Voladizo delantero del WB-12: 0,92 m.** La tabla da 0,91 m y un largo total de 13,87 m, pero sus cotas suman 13,86 m por el redondeo desde pies (45,5 ft = 13,868 m). Se redondea hacia arriba el voladizo delantero (3 ft = 0,914 m) para que el largo cierre por el lado ancho.
- **Voladizo trasero del semirremolque: 1,37 m desde el centro del tándem.** La nota de la tabla dice que se mide desde el último eje, pero solo así cierra el largo total (1,22 + 5,94 + 12,50 + 1,37 = 21,03 m en el WB-19). La figura del WB-62 lo confirma: 0,76 m detrás del último eje, con ejes separados 1,22 m.
- **Frente del semirremolque, por delante del pivote:**
  - WB-19: 0,76 m, con el semirremolque de 14,63 m (48 ft) de la nota de la tabla.
  - WB-20: 0,91 m, con el de 16,15 m (53 ft).
  - WB-12: la tabla no da el largo del semirremolque. Se supone 0,91 m, el mayor de los otros dos: un frente más largo solo ensancha la huella.
- **Vías y neumáticos:** AASHTO no los da. Como en REDEVU, el borde exterior de cada rueda va en el costado de la carrocería, con un neumático de 0,30 m. Pero donde los radios publicados piden ruedas más afuera, se ponen ahí. Eso ocurre en dos casos: la rueda delantera y las ruedas del semirremolque.

  La rueda delantera exterior va donde la ponen los dos radios publicados. El radio mínimo de diseño R se mide en ella, y la línea central CTR en el centro del eje, así que juntos dan su distancia al centro del eje: √(R² − WB1²) − √(CTR² − WB1²). En los tractos queda por fuera del costado de la carrocería (en el P/T y el P/B queda por dentro: ver [Vehículos recreativos de AASHTO](#vehículos-recreativos-de-aashto)):
  - WB-12: 1,261 m, 4 cm por fuera del costado (ancho 2,44 m).
  - WB-19 y WB-20: 1,302 m, 7 mm por fuera.

  Con ella el modelo cumple R y CTR a la vez. Si la rueda se pusiera en el costado, el ángulo derivado de R dejaría la línea central del WB-12 4 cm más afuera, y su radio interior, unos 6 cm por fuera del publicado (medido).

  Las ruedas del semirremolque se abren lo justo para que, en el giro mínimo, el modelo pase por el radio interior publicado o por dentro de él. Con el borde en el costado quedaba por fuera:
  - WB-12: 6 mm (5,886 m frente a 5,88). Se abre 7 mm por lado.
  - WB-19: 15 mm (2,265 m frente a 2,25). Se abre 16 mm por lado.
  - WB-20: 26 mm (0,605 m frente a 0,579). Se abre 27 mm por lado.

  El tracto conserva sus ruedas traseras en el costado.
- **Ángulo de dirección:** se deriva del radio mínimo de diseño, con la misma regla que en REDEVU. Da 20,32° y 28,37°; las figuras dan 20,3° y 28,4°.
- **Ancho:** el de la tabla, en las dos unidades. La figura del WB-62 dibuja un tracto de 2,44 m, pero el radio publicado corresponde al ancho de 2,59 m.
- **Ángulo máximo de articulación:** AASHTO da el ángulo que se alcanza en el giro mínimo, no un tope, así que no se fija.

### Cómo se comprueban

La prueba `crates/steerline_engine/tests/aashto.rs` reproduce el giro mínimo de cada figura: una recta de entrada, 180° con el centro del eje delantero sobre la línea central y una recta de salida. El radio interior se alcanza en la salida: cuando el tracto se endereza, el semirremolque todavía se acerca al centro un trecho. El modelo da estos valores:

| Id | Interior (publicado) | Articulación (publicada) | Exterior |
|---|---|---|---|
| `aashto-wb-12` | 5,879 (5,88) | 45,6° (46°) | — |
| `aashto-wb-19` | 2,249 (2,25) | 64,9° (65°) | 14,23 (figura: «46.3 ft max. [14.11 m]») |
| `aashto-wb-20` | 0,578 (0,579) | 70,8° (68,5°) | — |

La prueba exige:
- que el radio interior no quede por fuera del publicado, ni más de 3 mm por dentro, para que se note cualquier cambio;
- que la línea central no quede más de 3 cm por dentro de la publicada;
- que la articulación no quede más de 1° por debajo de la publicada;
- en el WB-19, que el exterior no quede por dentro del de su figura.

El WB-20 llega a 2,3° más de articulación que su figura: su semirremolque se cierra un poco más que el publicado.

La prueba no comprueba el voladizo trasero del tracto ni el frente del semirremolque, porque en el giro mínimo no fijan ni el radio interior ni el exterior. Su elección se justifica arriba.

## Buses y camión rígido de AASHTO

Recopilado el 2026-11-17, de las mismas fuentes que los tractos con semirremolque: las Tablas 2-4b (p. 2-57) y 2-5b (p. 2-60) de AASHTO 2018, y los radios en pies de su Tabla 2-5a (p. 2-59). El ángulo de dirección es el que imprime la figura de cada vehículo: Figura 2-13 (BUS-40 [BUS-12]), p. 2-67, y Figura 2-12 (SU-40 [SU-12]), p. 2-66.

| Id | Vehículo | Ancho | Largo | Voladizo del. | WB1 | Voladizo tras. | Radio mínimo de diseño | Línea central | Interior | Dirección |
|---|---|---|---|---|---|---|---|---|---|---|
| `aashto-bus-12` | BUS-12 [BUS-40], bus interurbano | 2,59 | 12,36 | 1,93 | 7,70 | 2,73 (nota a) | 12,70 [41,7 ft] | 11,53 [37,8 ft] | 7,41 [24,3 ft] | 41,9° |
| `aashto-su-12` | SU-12 [SU-40], camión de 3 ejes | 2,44 | 12,04 | 1,22 | 7,62 | 3,20 | 15,60 [51,2 ft] | 14,46 [47,4 ft] | 11,09 [36,4 ft] | 31,8° |

Medidas en metros. Aquí los radios métricos y los de pies coinciden con su redondeo (por ejemplo, 14,46 m son 47,44 ft), así que se usan los métricos.

### Lo que la biblioteca deriva o supone

- **Ejes traseros:** WB1 es la distancia efectiva entre ejes. El SU-12 tiene un tándem trasero y WB1 llega a su centro: el tándem se trata con un eje equivalente ahí. Su voladizo trasero, 3,20 m, cierra el largo desde ese centro (1,22 + 7,62 + 3,20 = 12,04 m).
- **Voladizo trasero del BUS-12:** 2,73 m desde el eje trasero, el de la tabla, que cierra su largo: 1,93 + 7,70 + 2,73 = 12,36 m. La tabla lo marca con la nota a («from the back axle of the tandem axle assembly»); se deja como nota.
- **Rueda delantera:** como en los tractos, el radio mínimo de diseño (en la rueda delantera exterior) y la línea central (en el centro del eje) juntos fijan la distancia del centro del eje al borde exterior de esa rueda: √(R² − WB1²) − √(CTR² − WB1²). Aquí queda bastante por fuera del costado de la carrocería:
  - BUS-12: 1,517 m, 22 cm por fuera (ancho 2,59 m); vía delantera 2,735 m.
  - SU-12: 1,323 m, 10 cm por fuera (ancho 2,44 m); vía delantera 2,346 m.

  Con ese valor el modelo cumple R y CTR a la vez, y el ángulo derivado de R da el de la figura: 41,90° y 31,80° (figuras: 41,9° y 31,8°). Con la rueda en el costado, el BUS-12 daría 41,17°, y su línea central quedaría 17 cm más afuera.
- **Ruedas traseras:** en el costado, salvo en el SU-12: ahí el modelo pasaba 1 mm por fuera del radio interior publicado (11,091 m frente a 11,09) y se abren 2 mm por lado.
- **Esquinas:** vivas (chaflán 0), la forma más ancha.

### Cómo se comprueban

La prueba `the_minimum_turn_of_the_rigid_vehicles_is_at_least_as_wide_as_the_published_path`, en `crates/steerline_engine/tests/aashto.rs`, reproduce el mismo giro mínimo de 180° que la de los tractos:

| Id | Línea central (publicada) | Interior (publicado) |
|---|---|---|
| `aashto-bus-12` | 11,530 (11,53) | 7,408 (7,41) |
| `aashto-su-12` | 14,460 (14,46) | 11,089 (11,09) |

La prueba exige que la línea central no quede más de 3 cm por dentro de la publicada, y que el radio interior no quede por fuera del publicado; donde las ruedas traseras se abrieron, tampoco más de 3 mm por dentro.

## Vehículos recreativos de AASHTO

Recopilado el 2026-12-03, de las mismas fuentes que los tractos con semirremolque: las Tablas 2-4b (p. 2-57) y 2-5b (p. 2-60) de AASHTO 2018, con sus cotas y sus radios en pies en las Tablas 2-4a (p. 2-56) y 2-5a (p. 2-59). Los ángulos de dirección y de articulación son los que imprime la figura de cada vehículo: Figura 2-29 (MH), p. 2-82; Figura 2-30 (P/T), p. 2-83; Figura 2-31 (P/B), p. 2-84, y Figura 2-32 (MH/B), p. 2-85.

| Id | Vehículo | Ancho | Largo | Voladizo del. | WB1 | S | T | Voladizo tras. | Radio mínimo de diseño | Línea central | Interior | Dirección | Articulación |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| `aashto-mh` | MH, casa rodante | 2,44 | 9,14 | 1,22 | 6,10 | — | — | 1,83 | 12,11 [39,7 ft] | 10,97 [36,0 ft] | 7,92 [26,0 ft] | 33,8° | — |
| `aashto-p-t` | P/T, automóvil con remolque casa rodante | 2,44 | 14,84 | 0,91 | 3,35 | 1,52 | 5,39 | 3,66 | 10,03 [32,9 ft] | 9,14 [30,0 ft] | 5,58 [18,3 ft] | 21,5° | 47,2° |
| `aashto-p-b` | P/B, automóvil con remolque de bote | 2,44 | 12,80 | 0,91 | 3,35 | 1,52 | 4,57 | 2,44 | 7,26 [23,8 ft] | 6,40 [21,0 ft] | 2,44 [8,0 ft] | 31,6° | 61,1° |
| `aashto-mh-b` | MH/B, casa rodante con remolque de bote | 2,44 | 16,15 | 1,22 | 6,10 | 1,83 | 4,57 | 2,44 | 15,19 [49,8 ft] | 14,02 [46,0 ft] | 10,67 [35,0 ft] | 25,8° | 30,0° |

Medidas en metros:
- WB1 es la distancia entre los ejes de la unidad delantera. S va de su eje trasero al enganche, y T, del enganche al eje del remolque (en el P/T, al centro de su tándem). El voladizo trasero es el de la última unidad.
- El radio mínimo de diseño se mide en la rueda delantera exterior, y la línea central en el centro del eje delantero. El radio interior es el mínimo del giro de 180°.
- Dirección y articulación son los ángulos que da la figura de cada vehículo; la articulación es la que alcanza el remolque en ese giro.

Entre el radio métrico y su valor en pies, la biblioteca toma el del lado ancho, también donde coinciden con su redondeo:
- en la línea central, de la que sale el ángulo de dirección, el mayor, que da el ángulo menor: el de pies en los cuatro (36,0 ft son 10,973 m; 30,0 ft, 9,144 m; 21,0 ft, 6,401 m, y 46,0 ft, 14,021 m);
- en el radio mínimo de diseño, que solo sitúa la rueda delantera exterior, también el mayor: el métrico en los cuatro (39,7 ft son 12,10 m; 32,9 ft, 10,028 m; 23,8 ft, 7,25 m, y 49,8 ft, 15,18 m);
- en el interior, el menor: el de pies en el P/T (18,3 ft son 5,578 m), el P/B (8,0 ft son 2,438 m) y el MH/B (35,0 ft son 10,668 m), y el métrico en el MH (26,0 ft son 7,925 m);
- en el exterior que rotula cada figura, el mayor: el de pies en el MH (41,4 ft son 12,62 m, y la figura dice 12,60 m) y el métrico en los otros tres.

### Lo que la biblioteca deriva o supone

- **Unidades.** El MH es una sola unidad; el P/T, el P/B y el MH/B, una unidad delantera y su remolque:
  - el automóvil del P/T y del P/B es el vehículo de diseño P de la misma tabla, con sus cotas: voladizo delantero 0,91 m, WB1 3,35 m y voladizo trasero 1,52 m, que es también su S, así que el enganche queda en su cola. AASHTO incluye las camionetas en la clase de los automóviles (sección 2.8.1 «General Characteristics», p. 2-55), y por decisión del mantenedor (2026-12-03) el que arrastra un remolque se dibuja como camioneta, en planta y en 3D, con la forma de la Ford F-150 de la biblioteca a las medidas del P;
  - la casa rodante del MH/B es la del MH, y su S es su voladizo trasero, 1,83 m;
  - el remolque casa rodante del P/T es la caja de 27,0 ft [8,23 m] que acota la Figura 2-30, sobre un tándem que se trata con un eje equivalente en su centro. Con el voladizo trasero de la tabla, 3,66 m desde ese centro, y T = 5,39 m, su frente queda 5,39 + 3,66 − 8,23 = 0,82 m detrás del enganche. La figura acota también 4,0 ft [1,22 m] desde el enganche, que no fija ese frente: si lo fijara, la caja sería más corta. Se toma la caja de 8,23 m, la huella mayor, y su cola se alarga 4 mm (ver «Largos»);
  - el remolque de bote del P/B es el bote de 20,0 ft [6,10 m] de la Figura 2-31, con su proa 3,0 ft [0,91 m] detrás del enganche: su eje queda a T − 0,91 = 3,66 m de la proa, y de ahí a la popa hay 6,10 − 3,66 = 2,44 m, el voladizo trasero de la tabla. La tabla da al MH/B el mismo T y el mismo voladizo trasero: es el mismo bote, que solo en el P/B se alarga 2 mm (ver «Largos»).

  La lanza de cada remolque, entre el enganche y el frente de la caja o la proa del bote, no es parte de la huella: la planta la dibuja como el enganche de cualquier remolque, y el modelo 3D, como una lanza en A que va del enganche al bastidor del remolque, a la altura del receptor de la camioneta (en el MH/B, a la misma altura, en la cola de la casa rodante).
- **Largos.** Las cotas de la tabla, convertidas de pies, no siempre suman su largo total:
  - MH: 1,22 + 6,10 + 1,83 = 9,15 m, y la tabla dice 9,14 m (30,0 ft son 9,144 m). Se conservan las cotas: 9,15 m, el mayor. Lo mismo en el MH/B: 16,16 m, y la tabla dice 16,15 m (53,0 ft son 16,154 m).
  - P/T y P/B: suman 14,83 y 12,79 m, y la tabla dice 14,84 y 12,80 m (48,7 ft son 14,844 m y 42,0 ft, 12,802 m). El largo se cierra en el valor en pies, el mayor. Se redondea hacia arriba el voladizo delantero, a 0,92 m (3 ft son 0,914 m), y el automóvil mide 0,92 + 3,35 + 1,52 = 5,79 m, el de la fila P. La cola del remolque se alarga sin mover su frente: 4 mm la caja del P/T, que mide 8,234 m, con un voladizo trasero de 3,664 m, y 2 mm el bote del P/B, que mide 6,102 m, con 2,442 m. Los largos quedan en 14,844 y 12,802 m. El bote del MH/B no se alarga: allí las cotas ya suman más que el largo en pies.
- **Ancho:** por decisión del mantenedor (2026-12-03), cada unidad toma el de su fila: el automóvil del P/T y del P/B, el del vehículo P, 2,13 m (7,0 ft); las casas rodantes y los remolques, 2,44 m. Las figuras lo confirman: la esquina delantera exterior que trazan las Figuras 2-30 y 2-31, a 34,3 ft [10,46 m] y 25,4 ft [7,75 m], cuadra con un automóvil de 2,13 m; uno de 2,44 m pasaría 16 y 17 cm por fuera.
- **Altos:** ver [alturas-vehiculos.md](alturas-vehiculos.md). El del automóvil, que se dibuja como camioneta, es el de la cabina de la Ford F-150 que publica Ford, 1,915 m, mayor que los 1,30 m de la fila P. El del bote, que la tabla no da, se mide a escala en las vistas laterales de las Figuras 2-31 y 2-32: 2,09 m.
- **Vías y neumáticos:** como en los tractos, un neumático de 0,30 m con su borde exterior en el costado de la carrocería, salvo donde los radios publicados piden otra cosa. A diferencia de los tractos, eso puede dejar una rueda por dentro del costado:
  - La rueda delantera exterior va donde la ponen el radio mínimo de diseño R y la línea central CTR: a √(R² − WB1²) − √(CTR² − WB1²) del centro del eje. En el MH, 1,340 m, 12 cm por fuera del costado (vía delantera 2,381 m); en el MH/B, 1,287 m, 7 cm por fuera (2,275 m). En el P/T, 0,946 m (1,592 m), y en el P/B, 0,987 m (1,674 m): en los dos automóviles queda por dentro del costado, a 12 y 8 cm, porque solo ahí cumple los dos radios publicados. Por decisión del mantenedor (2026-12-03), fiel a AASHTO, queda ahí: en el costado, con el mismo ángulo, su borde pasaría 11 y 7 cm por fuera de R. En REDEVU, en cambio, los dos radios ponían la rueda apenas 9 mm por dentro, y quedó en el costado. Es el mismo automóvil, pero los radios de cada conjunto le dan otra vía delantera. Las vías delanteras se redondean hacia arriba al milímetro.
  - Las ruedas de la última unidad se abren lo justo para que, en el giro mínimo, el modelo pase por el radio interior publicado o por dentro de él. Con el borde en el costado quedaba por fuera: el MH, 7 mm; el P/T, 16 mm; el P/B, 16 mm, y el MH/B, 13 mm. Se abren 8, 16, 17 y 13 mm por lado.

  Las ruedas traseras del automóvil y las de la casa rodante del MH/B quedan en el costado.
- **El tándem del remolque casa rodante:** el cálculo usa su eje equivalente. La vista lateral dibuja sus dos ejes a 0,76 m, medidos a escala en la Figura 2-30 (ver [Vistas laterales](siluetas-laterales.md#grupos-de-ejes)).
- **Ángulo de dirección:** se deriva de la línea central CTR, que AASHTO mide en el centro del eje delantero: δ = asin(WB1 / CTR), con el CTR en pies, el mayor, que da el ángulo menor. Da 33,77°, 21,49°, 31,56° y 25,79°; las figuras dan 33,8°, 21,5°, 31,6° y 25,8°. El radio mínimo de diseño R no fija el ángulo: solo sitúa la rueda delantera exterior, que pasa por él.
- **Ángulo máximo de articulación:** AASHTO da el que se alcanza en el giro mínimo, no un tope, así que no se fija.
- **Esquinas:** vivas (chaflán 0), la forma más ancha.

### Cómo se comprueban

La prueba `the_minimum_turn_of_the_recreational_vehicles_is_at_least_as_wide_as_the_published_path`, en `crates/steerline_engine/tests/aashto.rs`, reproduce el mismo giro mínimo de 180° que la de los tractos. El exterior es el radio de la esquina delantera exterior de la unidad delantera, que cada figura rotula («… ft max.»):

| Id | Línea central (publicada) | Interior (publicado) | Articulación (publicada) | Exterior (figura) |
|---|---|---|---|---|
| `aashto-mh` | 10,973 (10,973) | 7,919 (7,92) | — | 12,668 (41,4 ft [12,60 m]; la prueba usa 12,62 m) |
| `aashto-p-t` | 9,144 (9,144) | 5,578 (5,578) | 47,2° (47,2°) | 10,482 (34,3 ft [10,46 m]) |
| `aashto-p-b` | 6,401 (6,401) | 2,437 (2,438) | 61,0° (61,1°) | 7,793 (25,4 ft [7,75 m]) |
| `aashto-mh-b` | 14,021 (14,021) | 10,668 (10,668) | 29,1° (30,0°) | 15,660 (51,2 ft [15,61 m]) |

La prueba exige:
- que la línea central no quede más de 3 cm por dentro de la publicada;
- que el radio interior no quede por fuera del publicado, ni más de 3 mm por dentro;
- que la articulación no quede más de 1° por debajo de la publicada;
- que el exterior no quede más de 3 cm por dentro del de la figura.

El MH/B llega a 0,9° menos de articulación que su figura, dentro de esa tolerancia: su remolque se cierra algo menos que el publicado. Los exteriores del modelo quedan por fuera de los que usa la prueba, de 2,2 cm en el P/T a 5,0 cm en el MH/B.

## Vehículos de AASHTO del Manual de Carreteras del Paraguay

Recopilado el 2026-12-22. Fuente: MOPC (Ministerio de Obras Públicas y Comunicaciones del Paraguay), *Manual de Carreteras del Paraguay*, revisión 2019, unidad 3, volumen 3.1 «Diseño Geométrico Vial», aprobado por la Resolución MOPC 1692/19. El manual adopta los vehículos de diseño de AASHTO y reproduce los de su edición de 2011, con las cotas y los radios en metros y en pies:
- Tabla 3.1_3 «Dimensiones típicas de vehículos», p. 52: el alto, el ancho, el largo, los voladizos y las distancias entre ejes;
- Figuras 3.1_111 a 3.1_127, pp. 404 a 420: la vista lateral de cada uno, acotada, y su giro mínimo de 180°, con el radio mínimo de giro (de la rueda delantera exterior), el de la línea central (CTR), el exterior («max.»), el interior («min.») y el ángulo máximo.

Steerline ya traía, de la edición de 2018, los tractos con semirremolque, el BUS-12, el SU-12 y los recreativos (arriba), y el WB-20D, cuyas fuentes están en su [ficha](fichas-flota-integral/logistica-portuaria-pesada.md). De este manual se agregan los nueve que faltaban, con «(AASHTO)» en su nombre, porque son los de AASHTO:

| Id | Vehículo | Figura | Ancho | Largo | Voladizo del. | Entre ejes | Enganches | Voladizo tras. | R | CTR | max. / min. | Dirección |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| `aashto-p` | P, automóvil | 3.1_111 (p. 404) | 2,13 | 5,79 | 0,91 | 3,35 | — | 1,53 | 7,26 [23,8 ft] | 6,40 [21,0 ft] | 7,75 / 4,39 | 31,6° |
| `aashto-su-9` | SU-9 [SU-30], camión de 2 ejes | 3.1_112 (p. 405) | 2,44 | 9,14 | 1,22 | 6,10 | — | 1,82 | 12,73 [41,8 ft] | 11,58 [38,0 ft] | 13,21 / 8,64 | 31,8° |
| `aashto-bus-14` | BUS-14 [BUS-45], bus interurbano | 3.1_115 (p. 408) | 2,59 | 13,86 | 1,89 | 8,69 | — | 3,28 | 13,40 [44,0 ft] | 12,25 [40,2 ft] | 14,33 / 7,54 | 45,2° |
| `aashto-city-bus` | CITY-BUS, bus urbano | 3.1_116 (p. 409) | 2,59 | 12,19 | 2,13 | 7,62 | — | 2,44 | 12,80 [41,6 ft] | 11,52 [37,8 ft] | 13,71 / 7,45 | 41,4° |
| `aashto-s-bus-11` | S-BUS-11 [S-BUS-36], bus escolar convencional | 3.1_117 (p. 410) | 2,44 | 10,91 | 0,76 | 6,49 | — | 3,66 | 11,75 [38,6 ft] | 10,64 [34,9 ft] | 12,06 / 7,25 | 37,6° |
| `aashto-s-bus-12` | S-BUS-12 [S-BUS-40], bus escolar grande | 3.1_118 (p. 411) | 2,44 | 12,19 | 2,13 | 6,10 | — | 3,96 | 11,92 [39,1 ft] | 10,79 [35,4 ft] | 12,86 / 7,71 | 34,4° |
| `aashto-a-bus` | A-BUS, bus articulado | 3.1_119 (p. 412) | 2,59 | 18,29 | 2,62 | 6,71 + 4,02 | +1,89 | 3,05 | 12,0 [39,4 ft] | 10,82 [35,5 ft] | 13,24 / 6,49 | 38,3° |
| `aashto-wb-28d` | WB-28D [WB-92D], doble Rocky Mountain | 3.1_126 (p. 419) | 2,59 | 29,67 | 0,71 | 5,33 + 12,34 + 2,13 + 7,01 | −0,15, +1,37 y 0 | 0,93 | 24,98 [82,0 ft] | 23,77 [78,0 ft] | 25,12 / 16,94 | 13,0° |
| `aashto-wb-33d` | WB-33D [WB-109D], doble Turnpike | 3.1_127 (p. 420) | 2,59 | 34,75 | 0,71 | 3,72 + 12,34 + 3,05 + 12,34 | −0,15, +1,37 y 0 | 1,37 | 18,25 [59,9 ft] | 17,04 [55,9 ft] | 18,40 / 4,19 | 12,6° |

Medidas en metros. En los conjuntos, «Entre ejes» sigue con la distancia de cada enganche al eje de la unidad que arrastra.

### Lo que la biblioteca deriva o supone

- **Rueda delantera:** como en los demás de AASHTO, el radio mínimo R y la línea central CTR juntos fijan la distancia del centro del eje al borde exterior de esa rueda, y la vía delantera sale de ahí.
- **El radio del CITY-BUS.** La figura imprime 12,80 m y 41,6 ft, que son 12,68 m. Se toman los pies: con 12,80 m la rueda quedaría entera por fuera de la carrocería. El ángulo es el mismo con los dos, porque lo da el CTR.
- **Ruedas traseras:** en el costado, y abiertas de 1 a 23 mm por lado, lo justo para que la traza interior del giro de 180° pase por el radio interior impreso, el menor entre metros y pies. En el WB-28D no hace falta: su radio interior es el del giro sostenido (abajo).
- **Ejes dobles:** cada tándem se trata con un eje equivalente en su centro. La figura del BUS-14 acota 8,08 m al segundo eje y 1,22 m entre los dos traseros: 8,08 + 0,61 = 8,69 m, el WB1 de la tabla.
- **Los dobles.** El pivote del tracto va 0,15 m delante del centro de su tándem: las figuras acotan 12,34 m del pivote al eje del semirremolque, y 12,19 m entre los dos ejes. El tracto, que las figuras dibujan de 2,44 m de ancho, se toma con los 2,59 m del conjunto. El tándem del primer semirremolque del WB-28D, que su figura dibuja sin acotar, va a 1,40 m. El antetren del WB-28D, de un eje, lleva 0,55 m de bastidor detrás, como el del WB-20D, y el del WB-33D, de dos, llega hasta el borde de sus neumáticos.
- **Largos.** Las cotas, convertidas de pies, no suman el largo impreso en tres vehículos, por 1 o 2 cm (el P, el SU-9 y el WB-28D): el voladizo trasero cierra el largo impreso. En el S-BUS-11, la figura imprime 0,79 m de voladizo delantero y 2,5 pies, que son 0,76 m: se toman los pies, que cierran el largo, como en la lámina de REDEVU.
- **Portabicicletas.** Las figuras del BUS-14 y del CITY-BUS dibujan aparte uno de 1,07 m delante del bus: no se cuenta.
- **Altos:** los de la tabla, y del SU-9, que da un rango de 3,35 a 4,11 m, el mayor. El P es la excepción: la tabla imprime 1,30 m, el alto de un sedán bajo, y la clase P incluye utilitarios deportivos, vans y camionetas. Toma 1,923 m, los de la Chevrolet Suburban, como el automóvil 5,79 m de REDEVU y el VP del DNIT, que tienen su misma planta (ver [alturas-vehiculos.md](alturas-vehiculos.md)).
- **Articulación:** los ángulos que imprimen las figuras no son topes, así que no se fijan.

### Cómo se comprueban

La prueba `the_minimum_turn_of_the_vehicles_from_paraguay_is_at_least_as_wide_as_the_published_path`, en `crates/steerline_engine/tests/aashto.rs`, reproduce el giro mínimo de 180° de cada figura, con el centro del eje delantero en su círculo, como en los tractos:

| Id | Línea central (publicada) | Interior (publicado) | Exterior (publicado) |
|---|---|---|---|
| `aashto-p` | 6,400 (6,401) | 4,389 (4,389) | 7,79 (7,75) |
| `aashto-su-9` | 11,580 (11,582) | 8,639 (8,64) | 13,27 (13,21) |
| `aashto-bus-14` | 12,250 (12,253) | 7,527 (7,529) | 14,50 (14,33) |
| `aashto-city-bus` | 11,520 (11,521) | 7,449 (7,45) | 13,91 (13,72) |
| `aashto-s-bus-11` | 10,640 (10,64) | 7,249 (7,25) | 12,08 (12,07) |
| `aashto-s-bus-12` | 10,790 (10,79) | 7,709 (7,71) | 13,04 (12,86) |
| `aashto-a-bus` | 10,820 (10,82) | 6,489 (6,49) | 13,51 (13,24) |
| `aashto-wb-28d` | 23,770 (23,774) | 16,941 (16,94), en el giro sostenido | 25,19 (25,12) |
| `aashto-wb-33d` | 17,040 (17,04) | 4,189 (4,19) | 18,46 (18,41) |

El publicado es el del lado ancho entre metros y pies. La prueba exige lo mismo que en los recreativos, y, además, las articulaciones que imprimen las figuras: 38,0° en el A-BUS (38,1°), y en el WB-33D, 44,8° el tracto y 69,3° los remolques (45° y 70°). **El radio interior del WB-28D es el del giro sostenido:** ahí llega el modelo. En el giro de 180°, que termina antes de que su último semirremolque se asiente, pasa a 17,06 m, 0,12 m por fuera. La prueba deja la diferencia a la vista (`WB_28D_OUTSIDE_IN_180`).

## Vehículos de diseño del Perú (DG-2018)

Recopilado el 2026-11-17; el B4-1, el BA-1, el C2R1, el T3S2S2 y el T3S2S1S2, el 2026-12-07. Fuente: MTC (Perú), *Manual de Carreteras: Diseño Geométrico* DG-2018, aprobado por la R.D. N° 03-2018-MTC/14 («Revisada y Corregida a Enero de 2018»), Sección 202 «Vehículos de diseño». Las páginas citadas son las impresas en el manual.

Se usan:
- la Tabla 202.01, «Datos básicos de los vehículos de tipo M…» (p. 27): alto, ancho, vuelo lateral, ancho sobre los ejes, largo, vuelos, separaciones entre ejes y radio mínimo de la rueda exterior; el texto de la p. 25 da también la altura de 4,10 m del vehículo pesado;
- las tablas de giro de cada vehículo, en la fila de 180°: Tabla 202.03 (B2, p. 35), Tabla 202.04 (B3-1, p. 42), Tabla 202.05 (B4-1, p. 49), Tabla 202.06 (BA-1, p. 56), Tabla 202.07 (T2S1, p. 63), Tabla 202.08 (C2R1, p. 70), Tabla 202.09 (T3S2S2, p. 77), Tabla 202.10 (T3S2S1S2, p. 84) y Tabla 202.11 (T3S3, p. 91), con el radio máximo exterior del vehículo (E), el radio mínimo interior del vehículo (I) o de la rueda (J), el ángulo máximo de dirección y, en los articulados, el ángulo máximo de cada articulación;
- las figuras del giro de 180°: Figura 202.12 (B2, p. 41), Figura 202.18 (B3-1, p. 48), Figura 202.24 (B4-1, p. 55), Figura 202.30 (BA-1, p. 62), Figura 202.36 (T2S1, p. 69), Figura 202.42 (C2R1, p. 76) y Figura 202.48 (T3S2S2, p. 83);
- la elevación y la planta de las figuras de 30° y de 60°, con el largo total acotado, donde se midió lo que la tabla no da: Figura 202.19 (B4-1, p. 50), Figura 202.26 (BA-1, p. 58), Figura 202.37 (C2R1, p. 71) y Figura 202.43 (T3S2S2, p. 78);
- el §202.04 (p. 28): el giro de 180° queda definido por la rueda delantera exterior (trayectoria exterior) y la rueda trasera interior (trayectoria interior).

| Id | Vehículo | Ancho | Largo | Vuelo del. | Separación de ejes | Vuelo tras. | Rueda exterior | E | Interior | Dirección | Articulación |
|---|---|---|---|---|---|---|---|---|---|---|---|
| `dg2018-b2` | Ómnibus de dos ejes (B2) | 2,60 | 13,20 | 2,30 | 8,25 | 2,65 | 12,80 | 14,37 | J 7,30 | 39,3° | — |
| `dg2018-b3-1` | Ómnibus de tres ejes (B3-1) | 2,60 | 14,00 | 2,40 | 7,55 | 4,05 | 13,70 | 15,15 | J 8,87 | 33,2° | — |
| `dg2018-b4-1` | Ómnibus de cuatro ejes (B4-1) | 2,60 | 15,00 | 3,20 | 7,75 | 4,05 | 13,70 | 15,72 | J 8,74 | 34,1° | — |
| `dg2018-ba-1` | Ómnibus articulado (BA-1) | 2,60 | 18,30 | 2,60 | 6,70 / 1,90 / 4,00 | 3,10 | 12,80 | 14,33 | I 7,72 | 31,4° | 33,6° |
| `dg2018-t2s1` | Semirremolque simple (T2S1) | 2,60 | 20,50 | 1,20 | 6,00 / 12,50 | 0,80 | 13,70 | 14,27 | I 2,22 | 25,9° | 65,4° |
| `dg2018-c2r1` | Remolque simple (C2R1) | 2,60 | 23,00 | 1,20 | 10,30 / 0,80 / 2,15 / 7,75 | 0,80 | 12,80 | 13,74 | I 1,79 | 50,1° | 22,2° / 52,3° |
| `dg2018-t3s2s2` | Semirremolque doble (T3S2S2) | 2,60 | 23,00 | 1,20 | 5,40 / 6,80 / 1,40 / 6,80 | 1,40 | 13,70 | 14,22 | I 5,53 | 23,2° | 35,8° / 47,0° |
| `dg2018-t3s2s1s2` | Semirremolque remolque (T3S2S1S2) | 2,60 | 23,00 | 1,20 | 5,45 / 5,70 / 1,40 / 2,15 / 5,70 | 1,40 | 13,70 | 14,22 | I 6,68 | 23,4° | 29,9° / 20,3° / 32,9° |
| `dg2018-t3s3` | Semirremolque simple (T3S3) | 2,60 | 20,50 | 1,20 | 5,40 / 11,90 | 2,00 | 13,70 (truncado) | 14,22 | I 3,24 | 23,2° | 62,1° |

Medidas en metros. En todos, el vuelo lateral es 0,00 m y el ancho sobre los ejes es 2,60 m, igual al ancho: el borde exterior de las ruedas va en el costado de la carrocería. Las separaciones de ejes se leen de adelante hacia atrás:
- en el BA-1, entre los ejes de la carrocería delantera, de su eje trasero a la articulación y de ella al eje de la carrocería trasera;
- en el C2R1, entre los ejes del camión, de su eje trasero al enganche, la lanza hasta el eje delantero del remolque y de ese eje, bajo la tornamesa, al eje trasero del remolque;
- en el T3S2S2, entre los ejes del tracto, de su eje trasero al del primer semirremolque, de ese eje a la quinta rueda que el primer semirremolque lleva detrás y de ella al eje del segundo;
- en el T3S2S1S2, entre los ejes del tracto, de su eje trasero al del semirremolque, de ese eje al enganche de su cola, la lanza hasta el eje del antetren convertidor y de la quinta rueda del antetren, sobre su eje, al eje del remolque.

Con los vuelos, cada fila cierra su largo total. La tabla de giro de cada articulado da un ángulo por articulación, de adelante hacia atrás: el del C2R1, el del camión con la lanza y el de la lanza con la caja del remolque, y el del T3S2S1S2, el del tracto, el del semirremolque y el del remolque.

El manual no trae figuras del T3S3: la nota bajo la Figura 202.54 (p. 90) dice que para él «pueden utilizarse» las del T2S1. Tampoco trae las del T3S2S1S2: su tabla de giro, la Tabla 202.10 (p. 84), lleva en el título el código del T3S2S2, como las Figuras 202.49 a 202.54 (pp. 85 a 90), «Giro mínimo para semirremolques remolques», que dibujan las cotas del T3S2S2.

El manual da el BA-1 por similar al A-BUS de AASHTO (nota bajo la Tabla 202.06, p. 56), que está en la biblioteca como el bus articulado de REDEVU, con casi sus medidas (2,60 × 18,30 m, frente a 2,59 × 18,29 m). Su giro no es el mismo: 12,80 m en la rueda exterior, 14,33 m en el exterior (E) y 7,72 m en el interior, frente a 11,88, 13,52 y 6,46 m en la lámina 2.02.402F de REDEVU. Por eso el BA-1 tiene su propio archivo.

### Lo que la biblioteca deriva o supone

- **Radio del T3S3: 13,70 m.** La Tabla 202.01 imprime ese radio truncado en «1». Se toma 13,70 m, que es:
  - el que rotulan las figuras del T2S1, que el manual da por válidas para el T3S3;
  - el de los demás semirremolques de la tabla;
  - el único que reproduce la tabla de giro del T3S3: con 13,70 m salen 23,21° de dirección y E = 14,216 m (tabla: 23,2° y 14,22 m); con 12,80 m saldrían 24,95° y 13,35 m.
- **Ángulo de dirección:** se deriva del radio de la rueda exterior, con la rueda en el costado, como en REDEVU. El manual imprime otro ángulo: el de la rueda delantera exterior, asen(L / R). Así lo reproduce el modelo:
  - T2S1: 25,97° (tabla: 25,9°); T3S2S2: 23,21° (23,2°); T3S2S1S2: 23,44° (23,4°); T3S3: 23,21° (23,2°). El vehículo ligero de la Tabla 202.02 también cierra así (27,76° frente a 27,7°).
  - B2: 40,13° (tabla: 39,3°); B3-1: 33,44° (33,2°); B4-1: 34,45° (34,1°); BA-1: 31,56° (31,4°); C2R1: 53,58° (50,1°). En sus tablas ese ángulo todavía sube de la fila de 150° a la de 180° (38,7° y 39,3°; 32,9° y 33,2°; 33,8° y 34,1°; 31,2° y 31,4°; 48,3° y 50,1°): es el mayor que alcanzan en ese giro, no el tope de la dirección. Los semirremolques, en cambio, repiten el suyo en las dos filas. Manda el radio publicado, que es el lado seguro: con 39,3° como tope, la rueda del B2 pasaría por fuera de los 12,80 m y la trayectoria interior quedaría más angosta. Así, el tope de la dirección del C2R1 es de 58,551°, el ángulo que dan sus 12,80 m de radio y sus 10,30 m entre ejes.
- **Ejes múltiples:** cada grupo (el par trasero del B3-1, los dos pares del B4-1, los tándem del T3S2S2, del T3S2S1S2 y del T3S3 y el trídem del T3S3) se trata con un eje equivalente en su centro, y cada separación de la tabla como la distancia a ese eje. El manual da el B3-1 por similar al BUS-14 [BUS-45] de AASHTO, de eje trasero doble. La Figura 202.19 (p. 50) dibuja el B4-1 con dos ejes delanteros y dos traseros, y lleva las cotas del vuelo delantero, de la separación y del vuelo trasero al centro de cada par: su eje direccional equivalente va en el centro del par delantero, a 3,20 m del frente. La Figura 202.43 (p. 78) acota las separaciones del T3S2S2 al centro de cada tándem. Con esas distancias el modelo reproduce el radio exterior E de las tablas.
- **Carrocerías del BA-1: medidas a escala** en la planta de la Figura 202.26 (p. 58), con su largo total acotado (18,30 m) como escala, porque la tabla no da dónde terminan junto a la articulación: la delantera termina 0,74 m antes de la articulación, 10,46 m detrás del frente, y la trasera empieza 0,73 m detrás de ella (0,739 m medidos), redondeadas al centímetro hacia las carrocerías más largas. El fuelle entre ellas lo cubre la huella de la articulación.
- **Remolque del C2R1: dos unidades,** como gira: su antetren, la lanza con el eje delantero, que el camión arrastra desde el enganche, y la caja, apoyada en la tornamesa sobre ese eje. La tabla no da dónde terminan el antetren ni dónde empieza la caja; se midieron a escala en la Figura 202.37 (p. 71), con su largo total acotado (23,00 m) como escala, y se redondearon al centímetro hacia las unidades más largas: el bastidor del antetren, hasta 0,78 m detrás de su eje (0,754 m en la elevación y 0,770 m en la planta), y el frente de la caja, 0,59 m delante de ese eje (0,589 m en la elevación; la planta lo dibuja más atrás). El camión termina en su enganche, 0,80 m detrás de su eje trasero, como lo dibuja la figura.
- **El T3S2S2, un tren doble B:** el primer semirremolque lleva la quinta rueda del segundo 1,40 m detrás de su eje, como dice la tabla. Lo que la tabla no da se midió a escala en la planta de la Figura 202.43 (p. 78), con su largo total acotado (23,00 m) como escala, y se redondeó al centímetro hacia las unidades más largas: la cola del tracto, 2,02 m detrás de su eje trasero (2,010 m medidos); el frente del primer semirremolque, 1,26 m delante del pivote (1,254 m), y su cola, 2,28 m detrás de su eje (2,278 m), más atrás que la quinta rueda; el frente del segundo, 0,68 m delante de su pivote (0,674 m), sobre la cola del primero. La planta y el modelo 3D dibujan la caja del primer semirremolque hasta 8,00 m de su frente y, detrás, el bastidor con la quinta rueda.
- **El T3S2S1S2, sin figura propia:** lo que la tabla no da es supuesto, y de cada medida se toma la mayor de las que hay: la cola del tracto, 2,02 m detrás de su eje trasero, la del tracto del T3S2S2; el frente del semirremolque y del remolque, 1,30 m delante del pivote, como en el T2S1 y el T3S3 (más que los 1,26 m del primer semirremolque del T3S2S2); su cola, 1,40 m detrás de su eje, donde la tabla pone el enganche del semirremolque y el vuelo trasero del remolque; el antetren, el del C2R1, con su bastidor hasta 0,78 m detrás del eje (más que los 0,55 m que se suponen en el del WB-20D de AASHTO) y la quinta rueda sobre su eje, como en el del WB-20D.
- **Pivote de los semirremolques: ajustado para reproducir el radio interior publicado; la norma no da la posición del pivote.** La tabla da las separaciones entre ejes (6,00 / 12,50 m y 5,40 / 11,90 m en el T2S1 y el T3S3), no dónde va el pivote. Con el eje del semirremolque a la distancia de la tabla del eje trasero del tracto, un pivote a una distancia a por delante de ese eje alarga a 12,50 + a (11,90 + a en el T3S3) la distancia del pivote al eje del semirremolque, y el semirremolque se cierra más hacia el centro: a giro estable, su eje gira con radio √(Rr² + a² − (12,50 + a)²) = √(Rr² − 12,50² − 25 × a), en el T2S1, con Rr el radio del eje trasero del tracto. En el T3S2S2 y el T3S2S1S2 se ajusta el pivote del primer semirremolque, sobre el tracto, que alarga del mismo modo a 6,80 + a y a 5,70 + a la distancia del pivote al eje del primer semirremolque; el resto de su cadena (la quinta rueda del primer semirremolque del T3S2S2, el enganche del semirremolque y la lanza del antetren del T3S2S1S2) lo da la tabla. Con el pivote sobre el eje (a = 0) y las ruedas en el costado, como dice la tabla, el modelo pasaba por fuera del radio interior publicado. Se toma el menor a, al milímetro, con el que pasa por él o por dentro:

  | Id | Interior con a = 0 (publicado) | a | Interior con a (publicado) | Articulación (publicada) |
  |---|---|---|---|---|
  | `dg2018-t2s1` | 2,299 (2,22) | 0,069 m | 2,219 (2,22) | 64,7° (65,4°) |
  | `dg2018-t3s2s2` | 5,561 (5,53) | 0,044 m | 5,530 (5,53) | 35,7° / 46,7° (35,8° / 47,0°) |
  | `dg2018-t3s2s1s2` | 6,700 (6,68) | 0,034 m | 6,680 (6,68) | 29,8° / 20,2° / 32,7° (29,9° / 20,3° / 32,9°) |
  | `dg2018-t3s3` | 3,297 (3,24) | 0,051 m | 3,240 (3,24) | 61,6° (62,1°) |

  En el archivo del vehículo, `hitch_from_rear_axle` vale −a (negativo: por delante del eje). En el C2R1 no hay enganche que ajustar: toda su cadena está publicada (ver «Cómo se comprueban»).
- **Voladizo trasero del tracto:** en el T2S1 y el T3S3, 1,35 m, supuesto, como en los tractos de AASHTO; en el T3S2S2, 2,02 m, medido en su figura, y en el T3S2S1S2, el mismo.
- **Frente del semirremolque: 1,30 m por delante del pivote, supuesto,** en el T2S1, el T3S3 y el T3S2S1S2 (en el T3S2S2 se midió en su figura). La tabla no da el largo del semirremolque. Es el frente del semirremolque de la lámina G de REDEVU, la referencia más ancha de la región (los semirremolques de AASHTO dan 0,76 y 0,91 m): un frente más largo solo ensancha la huella. Ningún radio publicado depende de él.
- **Neumáticos:** 0,30 m, supuesto. En los semirremolques, en el C2R1 y en el BA-1 todas las ruedas quedan en el costado, como dice la tabla. En los ómnibus rígidos, donde el radio interior de la tabla lo pide, las ruedas traseras se abren lo justo para que el modelo pase por él o por dentro, aunque la tabla las ponga en el costado (no hay otra medida sin dato que ajustar):

  | Id | Interior con el borde en el costado (publicado) | Apertura por lado |
  |---|---|---|
  | `dg2018-b2` | J 7,359 (7,30) | 60 mm |
  | `dg2018-b3-1` | J 8,887 (8,87) | 18 mm |
  | `dg2018-b4-1` | J 8,765 (8,74) | 25 mm |

  La del B2 es mayor que las de AASHTO (de 2 a 27 mm). El BA-1 pasa por dentro de su radio interior con las ruedas en el costado (7,674 m frente a I = 7,72 m), del lado seguro. El §202.04 dice que la trayectoria exterior la sigue la rueda delantera exterior y la determina el radio de giro mínimo; el modelo de la biblioteca recorre una recta, media vuelta con el centro del eje delantero en su círculo mínimo y otra recta. Donde los dos difieren, se ensancha el modelo hasta el publicado, salvo en el C2R1, que no tiene medida sin dato que ajustar y se comprueba con el giro de las tablas (ver abajo).
- **Altura:** 4,10 m en cada unidad, la del conjunto (Tabla 202.01, p. 27, y el texto de la p. 25), salvo en los antetrenes del C2R1 y del T3S2S1S2, que el manual no acota: 1,25 m, como el del WB-20D de AASHTO ([alturas-vehiculos.md](alturas-vehiculos.md)).
- **Esquinas:** vivas (chaflán 0). **Articulación:** el manual da la que se alcanza en el giro, no un tope, así que no se fija.

### Cómo se comprueban

La prueba `crates/steerline_engine/tests/dg2018.rs` reproduce el giro de 180° de cada tabla, igual que la de los tractos de AASHTO: una recta, media vuelta con el centro del eje delantero en su círculo mínimo desde el inicio del giro y otra recta. El C2R1 se conduce con el giro de las propias tablas (§202.04, p. 28): el borde exterior de la rueda delantera exterior recorre el círculo de 12,80 m desde el inicio del giro. Toda su cadena está publicada (enganche, lanza y caja), así que no queda medida que ajustar, y con el giro de la biblioteca pasaría 0,48 m por fuera del radio interior publicado (2,270 m frente a I = 1,79 m; `C2R1_INNER_UNREACHED`), con articulaciones de 21,2° y 49,9° frente a 22,2° y 52,3°. El modelo da:

| Id | E (publicado) | Interior (publicado) | Dirección (impresa) | Articulación (publicada) |
|---|---|---|---|---|
| `dg2018-b2` | 14,375 (14,37) | J 7,299 (7,30) | 40,13° (39,3°) | — |
| `dg2018-b3-1` | 15,147 (15,15) | J 8,869 (8,87) | 33,44° (33,2°) | — |
| `dg2018-b4-1` | 15,718 (15,72) | J 8,740 (8,74) | 34,45° (34,1°) | — |
| `dg2018-ba-1` | 14,326 (14,33) | I 7,674 (7,72) | 31,56° (31,4°) | 34,2° (33,6°) |
| `dg2018-t2s1` | 14,266 (14,27) | I 2,219 (2,22) | 25,97° (25,9°) | 64,7° (65,4°) |
| `dg2018-c2r1` | 13,740 (13,74) | I 1,789 (1,79) | 53,58° (50,1°) | 22,2° / 52,3° (22,2° / 52,3°) |
| `dg2018-t3s2s2` | 14,216 (14,22) | I 5,530 (5,53) | 23,21° (23,2°) | 35,7° / 46,7° (35,8° / 47,0°) |
| `dg2018-t3s2s1s2` | 14,220 (14,22) | I 6,680 (6,68) | 23,44° (23,4°) | 29,8° / 20,2° / 32,7° (29,9° / 20,3° / 32,9°) |
| `dg2018-t3s3` | 14,216 (14,22) | I 3,240 (3,24) | 23,21° (23,2°) | 61,6° (62,1°) |

En el giro de las tablas, la rueda delantera exterior del C2R1 llega a los 50,1° impresos.

La prueba exige:
- que E no quede por dentro del publicado más que su redondeo al centímetro (5 mm): a giro estable, E = √(R² + 2 × L × V + V²), con R el radio de la rueda exterior, L la distancia entre ejes y V el vuelo delantero (con el borde de la rueda en el costado, el ancho se cancela), así que no queda nada que ajustar;
- que el interior no quede por fuera del publicado, ni más de 3 mm por dentro donde se ajustó una medida para alcanzarlo (la vía trasera del B2, del B3-1 y del B4-1, el pivote de los semirremolques);
- que el ángulo de la rueda exterior quede a menos de 0,1° del impreso, salvo en el B2, el B3-1, el B4-1, el BA-1 y el C2R1, donde queda de 0,16 a 3,48° por encima (`STEER_FROM_THE_RADIUS`);
- que cada articulación no quede más de 1° por debajo de la publicada.

### El anillo andino

La Decisión 491 de la Comunidad Andina (Gaceta Oficial del Acuerdo de Cartagena N° 640, 12-02-2001), el reglamento andino de pesos y dimensiones de los vehículos del transporte internacional por carretera, que rige en Bolivia, Colombia, Ecuador y el Perú, pone a los ómnibus el anillo de la UE: «Todos los tipos de ómnibus o autobús deberán inscribirse en una corona circular de un radio exterior de 12,50 m y de un radio interior de 5,30 m» (Apéndice 1, 3.1.7, p. 5). Pero lo ata a la habilitación de cada bus para el transporte internacional de pasajeros, no a la homologación de su tipo, y no alcanza a los buses urbanos: el reglamento rige ese transporte en vehículos de más de 8 500 kg de tara (Anexo, art. 2 b, p. 2), y su art. 3 aplica el Apéndice 1 a los ómnibus habilitados para él. Ninguna ficha de la biblioteca declara esa habilitación, así que el anillo andino no limita el giro de ningún bus ni tiene lista en `crates/steerline_engine/tests/eu_ring.rs`, como la tienen los buses homologados en la UE, en Gran Bretaña, en Corea y en China. Los vehículos de diseño del DG-2018, que son envolventes de proyecto y no buses habilitados, quedan fuera.

## Vehículos patrón de España (Norma 3.1-IC)

Recopilado el 2026-12-01. Fuentes, leídas en sus PDF oficiales:
- Ministerio de Fomento, Norma 3.1-IC «Trazado», de la Instrucción de Carreteras (Orden FOM/273/2016, de 19 de febrero; *BOE* núm. 55, de 4 de marzo de 2016), anexo 3: la Tabla A3.1 «Dimensiones (m) de los vehículos patrón» (p. 17884) y las Figuras A3.1 a A3.6, sus vistas laterales acotadas (pp. 17885 a 17887);
- Ministerio de Fomento, Dirección General de Carreteras, *Guía de nudos viarios* (Orden Circular 32/12, de 14 de diciembre; diciembre de 2012), §2.3: la Tabla 2.3-A «Dimensiones (m) de los vehículos» (p. 27), la Tabla 2.3-D «Radio mínimo de giro (m) de los vehículos» (p. 30) y las plantillas de giro de las Figs. 2.3-B a 2.3-H (pp. 31 a 37).

La Norma es la vigente y sus cotas suman la longitud de cada vehículo; la Guía da el radio mínimo de giro, que la Norma no tabula. Ese radio es el de la trayectoria a velocidad de maniobra, «referida al centro del eje director del vehículo» (Tabla 2.3-D, nota 2).

| Id | Vehículo | Ancho | Largo | Vol. del. | Entre ejes | Vol. tras. | Pivote | Radio mínimo | Altura |
|---|---|---|---|---|---|---|---|---|---|
| `es31ic-turismo` | Turismo | 1,80 | 4,80 | 1,00 | 2,80 | 1,00 | — | 6,80 | 1,62 (medida en la Fig. 2.3-B) |
| `es31ic-furgon` | Furgón | 2,05 | 6,35 | 0,95 | 4,00 | 1,40 | — | 7,50 | 2,76 |
| `es31ic-autobus-rigido` | Autobús rígido, de 3 ejes | 2,55 | 15,00 | 2,65 | 7,45 + 1,40 | 3,50 | — | 10,50 | 4,20 (Guía; Norma 3,27) |
| `es31ic-autobus-articulado` | Autobús articulado | 2,55 | 18,75 | 2,75 | 6,15 + 7,20 | 2,65 | 2,00 / 5,20 | 11,35 | 4,20 (Guía; Norma 3,21) |
| `es31ic-camion-ligero` | Camión ligero | 2,45 / 2,55 | 10,55 | 1,40 | 6,25 | 2,90 | — | 9,10 | 4,50 (Guía; Norma 4,04) |
| `es31ic-vehiculo-articulado` | Vehículo (camión) articulado: tractora y semirremolque | 2,44 y 2,55 | 6,30 y 13,60 (16,50) | 1,40 | 3,90 + 5,65 + 1,30 + 1,30 | 2,95 | 3,20 / 0,70 | 10,30 | 2,79 y 4,50 (Guía; Norma 4,04) |
| `es31ic-tren-de-carretera` | Tren de carretera: camión y remolque | 2,45 y 2,55 | 10,50 y 7,25 (18,75) | 1,40 | 5,00 + 1,40 + 6,70 + 1,30 | 2,95 | 1,40 / 5,30 | 10,35 | 4,50 y 4,50 (Guía; Norma 4,04) |

Medidas en metros. Las distancias entre ejes van en orden, del primer eje al último; la posición del pivote da su distancia al eje de delante y al de detrás (nota 49 de la tabla). El ancho y la altura con barra son los de la cabina y la caja.

### Lo que la biblioteca deriva o supone

- **Ángulo de dirección: asen(L / R).** Ningún documento lo da. Como la Tabla 2.3-D mide el radio en el centro del eje director, a giro máximo ese centro gira con radio R = L / sen δ, con L la distancia del eje delantero al eje trasero o al centro del grupo trasero: 24,316° en el turismo, 32,231° en el furgón, 50,913° en el autobús rígido, 32,810° en el articulado, 43,378° en el camión ligero, 22,250° en la tractora y 33,417° en el camión del tren. Es la cuarta lectura de un radio publicado (ver [la instrucción de los archivos de vehículo](contributing/vehicle-prompt.md)).
- **Ejes múltiples:** cada grupo (el tándem del autobús rígido, el del camión del tren y el del remolque, y el trídem del semirremolque) se trata con un eje equivalente en su centro. Las plantillas de la Guía usan esas mismas distancias: 8,15 m al centro del tándem del autobús (Fig. 2.3-D), 7,65 m del pivote al centro del trídem (Fig. 2.3-G), 5,70 m al centro del tándem del camión del tren y 2,10 m de ese centro al enganche (Fig. 2.3-H). La vista lateral dibuja cada eje del grupo.
- **Semirremolque:** su frente queda 1,70 m delante del pivote, como acotan la Figura A3.5 de la Norma y la Fig. 2.3-G de la Guía. Lleva los tres ejes en el suelo, como la Fig. 2.3-G; la nota 46 de la tabla dice que puede circular con el más adelantado izado, configuración que no se modela.
- **Autobús articulado:** la Tabla A3.1 no dice dónde terminan sus carrocerías; la Fig. 2.3-E de la Guía da 10,30 m a la delantera, 7,25 m a la trasera y 0,60 m del pivote a la trasera, así que cada carrocería queda a 0,60 m del pivote. La huella cubre el fuelle con la envolvente de las caras de las dos carrocerías.
- **Tren de carretera:** el remolque es el de la tabla, de dos ejes centrados en la caja (nota 47), con lanza rígida, y la Figura A3.6 de la Norma acota su caja y la del camión: el enganche 1,30 m delante del final del camión y 1,00 m entre las cajas. La plantilla de la Guía (Fig. 2.3-H) dibuja otro remolque, con los ejes en los extremos, y sus cotas no suman su longitud (1,30 + 6,70 + 2,95 = 10,95 m frente a 7,25 m): se siguen la Tabla A3.1 y la Figura A3.6. El modelo 3D dibuja esa lanza rígida en A, del enganche, bajo la cola del camión, a los largueros del remolque: recta bajo los largueros del camión, de 0,66 a 0,80 m de alto, y acodada desde el final de su bastidor hasta su travesaño, que toca por debajo los largueros del remolque, a 1,20 m. La Norma no da esas alturas: las elige el dibujo. La lanza no lleva gato, que al girar cruzaría los largueros del camión, y su acoplador cuelga de un bulón, bajo un travesaño entre ellos. El camión no lleva defensa trasera, que la lanza cruzaría al girar, y su rueda de repuesto va entre sus ejes, porque bajo su cola está el enganche.
- **Camión ligero:** la planta toma el ancho mayor, el de la caja (2,55 m), en todo el largo.
- **Alturas:** donde los dos documentos difieren, la mayor (la Guía: 4,20 m en los autobuses y 4,50 m en las cajas). Ninguno da la del turismo: se mide a escala en la vista lateral de la Fig. 2.3-B, con su longitud acotada de 4,80 m como escala (98 px), y da de 1,57 a 1,62 m; se toma 1,62 m.
- **Vías y neumáticos:** ninguna tabla los da. Con la regla de los vehículos de REDEVU, el borde exterior de cada rueda va en el costado de su carrocería, con un neumático de 0,30 m (vía = ancho − 0,30).
- **Esquinas:** vivas (chaflán 0). **Articulación:** ningún documento da un tope, así que no se fija.

### Cómo se comprueban

- `crates/steerline_engine/tests/published_radius.rs` pone, a giro máximo, el centro del eje director de cada uno en su radio de la Tabla 2.3-D, con hasta 1 mm por fuera (la lista `AT_STEER_AXLE_CENTRE`), y el borde exterior de la rueda delantera exterior en hypot(√(R² − L²) + (vía + neumático) / 2, L).
- `crates/steerline_engine/tests/norma_31ic.rs` comprueba la longitud, el ancho y la altura de cada unidad, los ejes que dibuja la vista lateral, a las distancias de la Tabla A3.1, y la posición de cada pivote.

## Vehículos de diseño de Japón (道路構造令)

Recopilado el 2026-12-01. Fuentes, leídas en sus textos oficiales:
- 道路構造令 (昭和45年政令第320号), texto vigente, con la última modificación del 令和2年11月20日政令第329号: art. 4, apartado 1, qué vehículo rige en cada vía, y apartado 2, la tabla «諸元（単位　メートル）» de los cuatro vehículos de diseño (設計車両) y sus tres notas;
- MLIT, «道路構造令について（３）～道路構造の各規定～», p. 30: la misma tabla, con la nota «※重要物流道路では高さ4.1m»;
- MLIT, 道路運送車両の保安基準 (昭和26年運輸省令第67号), art. 6, y NALTEC, 審査事務規程, 7-7 «最小回転半径» (最終改正: 第13次), 7-7-1 (3) ①: dónde mide la ley japonesa el radio mínimo de un vehículo.

El turismo y el semirremolque rigen en las vías de los tipos 1 y 2, en las de primera clase de los tipos 3 y 4 y en las vías de logística prioritaria (重要物流道路); el turismo y el camión, en las demás vías normales; el vehículo pequeño, en las vías para vehículos pequeños (小型道路). Las notas de la tabla miden los voladizos y el 軸距 desde el centro de los ejes; la tabla no define el 前軸距 ni el 後軸距 del semirremolque, ni dice dónde va el pivote, ni da vías, ángulos o el punto en que se mide el radio mínimo. Lo que falta está, probablemente, en el comentario de pago de la Japan Road Association, «道路構造令の解説と運用» (marzo de 2021, §1-6, p. 173), que no se leyó.

| Id | Vehículo | Ancho | Largo | Vol. del. | Entre ejes | Vol. tras. | Radio mínimo | Altura |
|---|---|---|---|---|---|---|---|---|
| `jp-kozorei-turismo` | Turismo (小型自動車) | 1,7 | 4,7 | 0,8 | 2,7 | 1,2 | 6 | 2 |
| `jp-kozorei-vehiculo-pequeno` | Vehículo pequeño (小型自動車等) | 2 | 6 | 1 | 3,7 | 1,3 | 7 | 2,8 |
| `jp-kozorei-camion` | Camión (普通自動車) | 2,5 | 12 | 1,5 | 6,5 | 4 | 12 | 3,8 |
| `jp-kozorei-semirremolque` | Tracto con semirremolque (セミトレーラ連結車) | 2,5 | 16,5 | 1,3 | 前軸距 4 + 後軸距 9 | 2,2 | 12 | 3,8; 4,1 en los 重要物流道路 |

Medidas en metros, como las da la tabla.

**Nombres en letras latinas.** La ficha del vehículo dibuja en el plano su nombre y el documento de su primera fuente, y las fuentes de dibujo pueden no tener los glifos japoneses. Por eso sus nombres terminan en «(Kozorei)», del 道路構造令 (Dōro Kōzōrei), la categoría de la biblioteca es «Japón — Kozorei», y la primera fuente nombra el reglamento en letras latinas («Doro Kozorei, reglamento de la estructura de las carreteras, Orden de Gabinete n.º 320 de 1970»), con el título japonés al comienzo de su `locator`. Las demás fuentes lo citan con su título japonés.

### Lo que la biblioteca deriva o supone

- **Radio mínimo, en el centro de la huella del neumático delantero exterior.** El 道路構造令 no dice dónde lo mide. Se lee donde la ley japonesa mide el tope de 12 m de todo vehículo, «最外側のわだち» (保安基準, art. 6), en el centro de la huella del neumático exterior (la norma de inspección de NALTEC), y donde la biblioteca lee un radio que no dice dónde se mide: la lectura que gira más abierto. Con δ = atan(L / (√(R² − L²) − t / 2)) salen 30,098° en el turismo, 36,002° en el vehículo pequeño, 35,877° en el camión y 21,387° en el tracto. No se suma margen por el truncado de la inspección japonesa, que anota el radio a la décima y corta la segunda: es un valor de diseño, no una medida.
- **Vías y neumáticos:** la tabla no los da. Con la regla de los vehículos de REDEVU, el borde exterior de cada rueda va en el costado de su carrocería, con un neumático de 0,30 m (vía = ancho − 0,30).
- **Ejes:** la tabla da un solo 軸距 por vehículo, así que cada unidad lleva un solo eje trasero.
- **Semirremolque:**
  - **Pivote sobre el eje trasero del tracto, supuesto.** La tabla no dice dónde va. Es la única posición en que coinciden las dos lecturas posibles de sus cotas, con el 前軸距 del eje delantero al pivote o al eje trasero del tracto: las dos dan un tracto de 4 m entre ejes y 9 m del pivote al eje del semirremolque, y la cadena suma el largo, 1,3 + 4 + 9 + 2,2 = 16,5 m. Es la disposición que el comentario coreano declara para su semirremolque de diseño (abajo) y la de la cota 0,00 de la lámina 2.02.402G de REDEVU (p. 35), del pivote al centro del eje doble del tracto; la fuente del pivote cita los dos documentos.
  - **Voladizo trasero del tracto: 1,35 m, y frente del semirremolque: 1,30 m por delante del pivote, supuestos,** como en los semirremolques simples del DG-2018.
  - **Altura: 4,1 m en las dos unidades.** La tabla da 3,8 m y 4,1 m en los 重要物流道路, los del contenedor de 40 pies de techo alto: se toma la mayor, y en el tracto también, porque la tabla da una sola altura para el conjunto.
  - **Articulación:** la tabla no da un tope, así que no se fija.
- **Esquinas:** vivas (chaflán 0).
- **Dibujos:** el turismo, de 2,0 m de alto, toma la forma del Toyota Land Cruiser de la biblioteca, en planta y en 3D; el vehículo pequeño, la del furgón de techo alto IVECO Daily; el camión, la del camión de 2 ejes de REDEVU, y el semirremolque, la del vehículo articulado de la Norma 3.1-IC. Cambian los colores.

### Cómo se comprueban

- `crates/steerline_engine/tests/published_radius.rs` pone, a giro máximo, el centro de la huella del neumático delantero exterior de cada uno en su radio, con hasta 1 mm por fuera (la lista `AT_TYRE_CENTRE`).
- `crates/steerline_engine/tests/kozorei.rs` comprueba la longitud, el ancho y la altura de cada unidad, que cada uno cite su fila de la tabla, los ejes que dibuja la vista lateral y el pivote del semirremolque.

## Vehículos de diseño de Corea (도로구조규칙)

Recopilado el 2026-12-01. Fuentes, leídas en sus textos oficiales:
- 도로의 구조·시설 기준에 관한 규칙 (국토교통부령 제1588호, vigente desde el 3-06-2026): art. 5, apartado 1, qué vehículo rige según la función de la vía, y apartado 2, la tabla «제원(미터)» de los cuatro vehículos de diseño (설계기준자동차) y sus tres notas (비고);
- MOLIT, «도로의 구조·시설 기준에 관한 규칙 해설» (diciembre de 2021), el comentario del reglamento:
  - p. 46: la tabla del art. 5, igual;
  - pp. 47–48: el camión (대형자동차) es un camión con dos ejes traseros, y el semirremolque (세미트레일러), un vehículo de cuatro ejes; la figura 1-3 «설계기준자동차의 제원» los acota en planta;
  - p. 51, §1-4-3: el radio mínimo es el de la línea central de la rueda delantera exterior, «바깥쪽 앞바퀴 중심선의 최소 회전반지름», medido a 15 km/h o menos;
  - pp. 259–267: el sobreancho, deducido del vehículo de diseño en régimen, con los parámetros del semirremolque (a = 4,2, a2 = 9,0 y as = 0, del pivote al eje trasero del tracto) y la tabla 5-11 de sus valores calculados.

El semirremolque rige en las arterias principales; el semirremolque o el camión, en las secundarias y colectoras; el camión o el turismo, en las locales. El vehículo pequeño (소형자동차) rige, como el camión o el turismo, sea cual sea la función de la vía, donde exista un desvío de igual o mayor función.

| Id | Vehículo | Ancho | Largo | Vol. del. | Entre ejes | Vol. tras. | Vías (figura 1-3) | Radio mínimo | Altura |
|---|---|---|---|---|---|---|---|---|---|
| `kr-gujo-turismo` | Turismo (승용자동차) | 1,7 | 4,7 | 0,8 | 2,7 | 1,2 | 1,3 | 6,0 | 2,0 |
| `kr-gujo-vehiculo-pequeno` | Vehículo pequeño (소형자동차) | 2,0 | 6,0 | 1,0 | 3,7 | 1,3 | 1,6 | 7,0 | 2,8 |
| `kr-gujo-camion` | Camión de 3 ejes (대형자동차) | 2,5 | 13,0 | 2,5 | 6,5, al centro del tándem | 4,0 | 1,9 | 12,0 | 4,0 |
| `kr-gujo-semirremolque` | Tracto con semirremolque de 4 ejes (세미트레일러) | 2,5 | 16,7 | 1,3 | 앞축간거리 4,2 + 뒤축간거리 9,0, al centro del tándem | 2,2 | 1,9 | 12,0 | 4,0 |

Medidas en metros. La figura 1-3 dibuja el tracto con un eje delantero de ruedas simples y un eje motriz de ruedas gemelas, y el camión y el semirremolque con un tándem de ruedas gemelas.

**Nombres en letras latinas,** por la misma razón que los de Japón: sus nombres terminan en «(Gujo Gyuchik)», del 구조규칙, la categoría es «Corea — Gujo Gyuchik», y la primera fuente nombra el reglamento y su comentario en letras latinas («Doro-ui Gujo·Siseol Gijun-e Gwanhan Gyuchik» y su «Haeseol»), con los títulos coreanos al comienzo de su `locator`.

### Lo que la biblioteca deriva o supone

- **Radio mínimo, en el centro de la rueda delantera exterior,** donde lo mide el comentario (p. 51): con δ = atan(L / (√(R² − L²) − t / 2)) salen 29,833° en el turismo, 35,736° en el vehículo pequeño, 35,427° en el camión y 22,202° en el tracto. Es también donde mide la ley coreana el tope de 12 m de todo vehículo (자동차 및 자동차부품의 성능과 기준에 관한 규칙, art. 9 ①).
- **Vías: las de la figura 1-3, en su lectura probable.** La figura acota, a lo ancho, 0,2 + 1,3 + 0,2 m en el turismo, 0,2 + 1,6 + 0,2 m en el vehículo pequeño y 0,3 + 1,9 + 0,3 m en el camión y el semirremolque, con 0,3 m de cada costado al centro de las ruedas delanteras del camión y del tracto. Sus líneas de cota pasan por los centros de las ruedas (en las gemelas, entre las dos de cada par), así que se leen como vías entre centros de rueda; la figura no dice qué miden.
- **Neumáticos: ancho − vía, supuesto.** La figura no da su ancho. El borde exterior de cada rueda se pone en el costado de la carrocería, como en la mayoría de los vehículos de diseño: 0,40 m en el turismo y el vehículo pequeño y 0,60 m en el camión y el semirremolque, donde cada par de gemelas cuenta como una sola huella.
- **Tándems:** el del camión y el del semirremolque se tratan con un eje equivalente en su centro, al que la figura lleva el 축간거리 y desde donde mide el 뒷내민길이. La vista lateral dibuja sus dos ejes a 1,05 m, medidos a escala en la figura 1-3, en el camión, que la figura dibuja a escala (13,0 m en 331,4 px; sus ejes traseros, a 26,8 px). La figura dibuja el tándem del semirremolque igual, pero el semirremolque no está a escala: sus 9,0 y 2,2 m miden 8,0 y 3,2 m.
- **Semirremolque:**
  - **Pivote sobre el eje trasero del tracto,** el «as = 0» del comentario (pp. 262–263).
  - **Voladizo trasero del tracto: 1,35 m, y frente del semirremolque: 1,30 m por delante del pivote, supuestos,** como en los semirremolques simples del DG-2018: ni la tabla ni la figura los dan.
  - **Altura: 4,0 m en las dos unidades,** la del conjunto.
  - **Articulación:** ningún documento da un tope, así que no se fija.
- **Esquinas:** vivas (chaflán 0).
- **Dibujos:** como los de Japón. El camión, con su eje delantero a 2,5 m del frente, lleva la cabina hasta 0,82 m detrás de él, como la del camión de REDEVU (2,04 m de cabina y 1,22 m de voladizo); la cabina de 2,04 m de los demás camiones dejaría el eje fuera de ella. Es una cabina larga de eje delantero retrasado: el espejo, el faldón y la puerta quedan junto al frente, donde los pone REDEVU, la rueda delantera queda detrás de la puerta, bajo un panel con una ventana pequeña de litera, y las piezas del chasis van respecto de sus ejes.

### Cómo se comprueban

- `crates/steerline_engine/tests/published_radius.rs` pone, a giro máximo, el centro de la huella del neumático delantero exterior de cada uno en su radio, con hasta 1 mm por fuera (la lista `AT_TYRE_CENTRE`).
- `crates/steerline_engine/tests/gujo.rs` comprueba la longitud, el ancho y la altura de cada unidad, que cada uno cite su fila de la tabla, los ejes que dibuja la vista lateral y el pivote del semirremolque. Comprueba además el sobreancho del art. 22 del reglamento: las fórmulas cerradas del comentario (ecuaciones 5-23 a 5-25), con los parámetros de los vehículos de la biblioteca, dan al centímetro los valores calculados («계산값») que su tabla 5-11 imprime en los dos extremos de cada tramo de radios (pp. 266–267; por ejemplo, «65 이상 110 미만», «0.36〜0.61» en el camión), y en un giro estable con el centro del frente sobre el eje del carril, como las deduce el comentario, el ancho que barre Steerline es el de esas fórmulas, a menos de 2 mm.

### El anillo de los buses coreanos

La ley coreana limita el radio mínimo de todo vehículo a 12 m, en la línea central de la huella de la rueda delantera exterior, y para los buses (승합자동차) añade el anillo de la UE: al girar entre círculos concéntricos de 5,3 y 12,5 m, la carrocería no toca ninguno (자동차 및 자동차부품의 성능과 기준에 관한 규칙, 국토교통부령 제1602호, vigente desde el 10-07-2026, art. 9). El ensayo da la vuelta entera y limita a 0,6 m lo que el bus sale, al entrar, de la tangente del círculo exterior (자동차 및 자동차부품의 성능과 기준 시행세칙, 국토교통부고시 제2026-359호, anexo 2, n.º 24, 3.2.1 a 3.2.5, con sus figuras 1 y 2; el anexo llama 법선, normal, a esa tangente).

Un bus homologado en Corea va en la lista `KR_TYPE_APPROVED` de `crates/steerline_engine/tests/eu_ring.rs`, que comprueba los dos círculos, como en los de la UE, y que cite esos dos documentos en una fuente de su dirección; el anillo limita el lado seguro de su giro igual que el de la UE (ver `AGENTS.md`). La salida de 0,6 m no se comprueba, como tampoco la de la UE. Hoy la lista está vacía: ningún bus coreano está en la biblioteca. Los vehículos de diseño, que son envolventes de proyecto y no buses homologados, quedan fuera.

### Lo que no se agregó

El comentario agrega tres vehículos sin rango de ley, todos de 2,5 m de ancho y con el radio legal de 12 m (p. 49, figura 1-4; pp. 264–267): el bus de los carriles bus (일반버스, 12,0 m), el bus articulado del BRT (굴절버스, 18,0 m) y el camión con remolque (풀트레일러, 19,0 m). No se agregan, porque no todas sus medidas están publicadas:
- **ninguno tiene altura;**
- en el **굴절버스**, el modelo del sobreancho pone la articulación 3,65 m detrás del eje delantero y 2,95 m delante del eje medio, que la figura 1-6 dibuja en la sección trasera: la sección delantera tendría un solo eje, mientras los articulados de la biblioteca llevan dos en ella, con la articulación detrás del medio; hay que aclararlo antes de modelarlo;
- en el **풀트레일러**, la distancia «as» de 2,8 m se define del enganche al eje trasero del remolque, pero sus cotas solo suman los 19,0 m si llega a su eje delantero.

## Vehículos de diseño de China (JTG D20)

Recopilado el 2026-12-02. Fuentes, leídas en sus textos oficiales:
- Ministerio de Transporte de China, 公路路线设计规范 (JTG D20-2017; anuncio n.º 38, de 28-09-2017, vigente desde el 1-01-2018), la norma de trazado de carreteras, en su edición china:
  - tabla 2.1.3 «设计车辆外廓尺寸» (pp. 3–4): los cinco vehículos de diseño, con su largo, ancho y alto totales, sus voladizos y su 轴距;
  - explicaciones de las cláusulas (条文说明), 10.4.1, figuras 10-5 a 10-9 (pp. 167 a 171): el giro mínimo de cada uno, a velocidad de maniobra (5–15 km/h), con cuatro radios y dos ángulos;
  - 条文说明, 10.4.2 (p. 172): los giros de los cruces a nivel se diseñan con la trayectoria del 载重汽车, y la del 铰接列车 solo sirve para comprobar, donde haga falta, el sobreancho y el espacio libre de giro;
- Ministerio de Vivienda y Desarrollo Urbano-Rural de China, 城市道路工程设计规范 (CJJ 37-2012, vigente desde el 1-05-2012), la norma de las vías urbanas: 3.3.1, tabla 3.3.1 «机动车设计车辆及其外廓尺寸» (p. 5) y sus notas 1 a 6, que definen cada cota, y el comentario 3.3.1. Sus tres vehículos tienen las cotas de tres de la JTG D20: su 小客车, su 大型车 (el 载重汽车) y su 铰接车 (el 铰接客车). El comentario llama al 大型车 «大型普通客车» o «重型普通货车»: el mismo vehículo de 12 m representa al bus grande y al camión pesado.

Las carreteras troncales (干线公路) y las colectoras principales (主要集散公路) deben admitir todos los vehículos de diseño; las colectoras secundarias (次要集散公路), el 小客车, el 载重汽车 y el 大型客车, y las locales (支线公路), el 小客车 y el 大型客车 (JTG D20, 2.1.3).

La edición inglesa oficial de la JTG D20, *Specifications for Highway Geometric Design*, sirve para localizar, no para citar. Los recuadros de sus figuras 10-8 y 10-9 repiten los ángulos de la 10-7 (31,7° y 31,6°), donde los rótulos chinos de los mismos dibujos dicen 38,3° y 37,8° en el bus articulado y 22,0° en el tracto con semirremolque; el de su figura 10-6 da 31,6° al giro de 180° del camión, donde el rótulo chino dice 31,5°. Se cita la edición china.

Los rótulos de las figuras nombran cada radio: Rc, el «车轴中心转弯半径», del centro del eje, cuya flecha acaba en la línea del eje delantero; Rw, el «车外轮转弯半径», de la rueda exterior; Rn, el «车内轮转弯半径», de la rueda interior, y Rmax, el «车身最外侧转弯半径», del punto más exterior de la carrocería. Cada figura da además el ángulo máximo de dirección, «车最大转向角», y el que usa en el giro de 180° que dibuja.

| Id | Vehículo | Ancho | Largo | Vol. del. | Entre ejes | Vol. tras. | Ángulo | Rc | Rw | Rn | Rmax | Altura |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| `cn-jtg-d20-turismo` | Turismo (小客车), figura 10-5 | 1,8 | 6 | 0,8 | 3,8 | 1,4 | 31,4° | 7,29 | 8,07 | 5,33 | 8,44 | 2 |
| `cn-jtg-d20-camion` | Camión (载重汽车; el 大型车 de la CJJ 37), figura 10-6 | 2,5 | 12 | 1,5 | 6,5 | 4 | 31,6° | 12,40 | 13,59 | 9,32 | 14,18 | 4 |
| `cn-jtg-d20-bus-articulado` | Bus articulado (铰接客车; el 铰接车 de la CJJ 37), figura 10-8 | 2,5; 2,55 en la figura | 18 | 1,7 | 5,8 + 6,7 | 3,8 | 38,3° | 9,36 | 10,52 | 4,80 | 11,27 | 4 |

Medidas en metros, como las da la tabla 2.1.3; la CJJ 37 da las mismas, con las alturas escritas 2,0 y 4,0. En el bus articulado, el 轴距 va del eje delantero al medio y del medio al trasero (nota 5 de la tabla 3.3.1), y la figura 10-8 parte el segundo en la articulación: 1,7 + 5,8 + 1,9 + 4,8 + 3,8 = 18 m.

**Nombres en letras latinas,** por la misma razón que los de Japón y Corea: sus nombres terminan en «(JTG D20)», el código de la norma, la categoría es «China — JTG D20», y la primera fuente nombra la norma en pinyin («JTG D20-2017, Gonglu Luxian Sheji Guifan, norma de diseño del trazado de carreteras»), con el título chino al comienzo de su `locator`. La CJJ 37 se cita igual («CJJ 37-2012, Chengshi Daolu Gongcheng Sheji Guifan, norma de diseño de las vías urbanas»).

### Lo que la biblioteca deriva o supone

- **Ángulo de dirección: asen(L / Rc).** Rc se mide en el centro del eje director, como el radio de la Guía de nudos viarios española: a giro máximo, ese centro gira con radio Rc = L / sen δ, con L la distancia del eje delantero al trasero, o al medio en el bus articulado. Salen 31,41694° en el turismo, 31,61396° en el camión y 38,29117° en el bus articulado, redondeados hacia abajo: los «车最大转向角» de las figuras, sin redondear. Con el rótulo de 31,4°, el centro del eje del turismo quedaría 3,5 mm por fuera de Rc. El ángulo del giro de 180° («180°转弯用到的最大转向角»: 31,4°, 31,5° y 37,8°) no es el tope.
- **Vía delantera, ajustada a Rw,** como la del SU-12 de AASHTO. Ninguna de las dos normas da vías ni neumáticos. Con la regla de la mayoría de los vehículos de diseño (neumático de 0,30 m y el borde exterior de cada rueda en el costado), el borde de la rueda delantera exterior pasaría 0,11 m por dentro de Rw en el camión (13,48 frente a 13,59 m) y 0,13 m en el bus articulado (10,39 frente a 10,52 m): una huella menor que la de la norma. Por eso la vía delantera se ajusta para que ese borde pase por Rw, redondeada hacia arriba al milímetro: 1,497 m en el turismo, 2,450 m en el camión y 2,561 m en el bus articulado. En el camión y el bus, los bordes exteriores de las ruedas delanteras quedan 0,125 y 0,156 m por fuera del costado, como en el SU-12 (0,103 m); en el turismo, 1,5 mm por dentro.
- **Vía trasera, con la regla de siempre:** el borde exterior de cada rueda en el costado, vía = ancho − 0,30. El borde interior de la rueda trasera interior pasa entonces por dentro de Rn: a 5,321 m en el turismo y a 9,310 m en el camión, frente a 5,33 y 9,32 m, y a 4,602 m en el bus articulado, frente a 4,80 m, porque la figura dibuja un giro de 180°, que no llega al giro estacionario que calcula la biblioteca. La huella cubre así el interior que dibuja la norma.
- **Rmax, una holgura.** El de las figuras es menor que el de la esquina viva de la planta: 8,44, 14,18 y 11,27 m, frente a 8,478, 14,264 y 11,427 m de la esquina delantera exterior. Las figuras parecen redondear el frente; la biblioteca conserva las esquinas vivas (chaflán 0), del lado seguro.
- **Camión: dos ejes.** Las dos tablas le dan un solo 轴距, que la nota 5 de la CJJ 37 mide en el vehículo de dos ejes. La figura 10-6 dibuja un camión de tres ejes, con el centro de su tándem 6,5 m detrás del eje delantero: el giro es el mismo, porque la biblioteca gira un tándem en torno a su centro, como un eje equivalente.
- **Bus articulado:**
  - **Ancho: 2,55 m,** el de la figura 10-8, mayor que los 2,5 m de las tablas, en las dos unidades.
  - **Carrocerías.** La tabla no dice dónde terminan. El esquema del giro de la figura 10-8, dibujado a escala, termina la carrocería delantera en la articulación y empieza la trasera unos 0,58 m detrás de ella, medidos con la cota de 4,80 m como escala, que se redondean hacia abajo a 0,55 m, la carrocería más larga: 9,40 + 0,55 + 8,05 = 18,00 m. La huella cubre el fuelle con la envolvente de las caras de las dos carrocerías.
  - **Altura: 4 m en las dos unidades,** la del vehículo.
  - **Articulación:** ninguna de las dos normas da un tope, así que no se fija.
- **Alturas:** las de la tabla 2.1.3, del vehículo de diseño (`basis = "design"`).
- **Dibujos:** el turismo, de 2,0 m de alto, toma la forma del Toyota Land Cruiser de la biblioteca, en planta y en 3D, como el turismo japonés; el camión, la del camión de 2 ejes de REDEVU, y el bus articulado, la del bus articulado clase C de REDEVU. Cambian los colores.

### Cómo se comprueban

- `crates/steerline_engine/tests/published_radius.rs` pone, a giro máximo, el centro del eje director de cada uno en su Rc, con hasta 1 mm por fuera (la lista `AT_STEER_AXLE_CENTRE`), y su esquina delantera exterior en Rmax o por fuera (la lista `CLEARANCE`).
- `crates/steerline_engine/tests/jtg_d20.rs` comprueba la longitud, el ancho y la altura de cada unidad, que cada uno cite su fila de la tabla, los ejes que dibuja la vista lateral y la articulación del bus. Comprueba además el giro de cada figura: a giro máximo y en régimen, el borde exterior de la rueda delantera exterior pasa por Rw, con hasta 1 mm por fuera, la traza más interior de las ruedas del lado interior del giro pasa por Rn o por dentro, y el ángulo es el «车最大转向角» de la figura, redondeado a la décima.

### El anillo de los buses chinos

La ley china de dimensiones, la GB 1589-2016 (《汽车、挂车及汽车列车外廓尺寸、轴荷及质量限值》, obligatoria), pone el anillo de la UE a todo vehículo de motor y a todo conjunto («汽车和汽车列车»): deben pasar dentro de un «车辆通道圆» de 25 000 mm de diámetro exterior y 10 600 mm de diámetro interior (4.4.1), radios de 12,50 y 5,30 m, en el ensayo de su anexo B. Se leyó en su 报批稿, el texto final que se sometió a aprobación, no en el texto publicado; el 编制说明 del MIIT para el borrador de su revisión (征求意见稿, marzo de 2026) cita el anexo B de la GB 1589-2016 y confirma el círculo de 25 000 y 10 600 mm. Esa revisión, la GB 1589-2026, se publicó el 27-08-2026 y la reemplaza desde el 1-07-2027, según su ficha en el registro de normas nacionales de la SAMR.

Un bus homologado en China, con su propia ficha china y no con una ficha de exportación, va en la lista `CN_TYPE_APPROVED` de `crates/steerline_engine/tests/eu_ring.rs`, que comprueba los dos círculos, como en los de la UE, y que cite la GB 1589 en una fuente de su dirección; el anillo limita el lado seguro de su giro igual que el de la UE (ver `AGENTS.md`). Lo que sale la cola al entrar en el giro (外摆值, 4.4.2) no se comprueba, como tampoco en la UE ni en Corea. Hoy la lista está vacía: ningún bus con ficha china está en la biblioteca. Los vehículos de diseño, que son envolventes de proyecto y no buses homologados, quedan fuera.

### Lo que no se agregó

La tabla 2.1.3 trae otros dos vehículos, cuyas figuras no cuadran con el modelo de la biblioteca sin un supuesto que no es del lado seguro:
- el **大型客车** (bus grande, 13,7 × 2,55 × 4 m): la figura 10-7 (p. 169) le dibuja un tándem trasero, con su centro 7,25 m detrás del eje delantero, pero su Rc de 12,37 m a 31,7° sale con L = 6,5 m, la distancia al primer eje del tándem. Con el tándem girando en su centro, el ángulo de la figura llevaría toda la huella hacia fuera y dejaría sin cubrir el interior que dibuja la norma; conservar Rc exigiría un ángulo mayor que el dibujado;
- el **铰接列车** (tracto con semirremolque, 18,1 × 2,55 × 4 m): en la figura 10-9 (p. 171), su Rc de 10,01 m a 22,0° pone el eje de referencia del tracto 3,75 m detrás del eje delantero, y la tabla pone el pivote a 3,3 m, dibujado entre los dos ejes motrices; la norma tampoco da el frente del semirremolque.

En los cruces a nivel, el comentario 10.4.2 diseña los giros con la trayectoria del camión, que sí está en la biblioteca, y comprueba con el 铰接列车, donde haga falta, el sobreancho y el espacio libre de giro.

## Vehículos de proyecto de México (SCT)

Recopilado el 2026-12-02. Fuente: SCT, Dirección General de Servicios Técnicos, *Manual de Proyecto Geométrico de Carreteras*, edición 2018 (julio de 2018):
- p. 95, «Vehículos de proyecto»: sus características físicas y operacionales son las de los vehículos que autoriza la NOM-012-SCT-2, y la Tabla III.2 «Vehículos de proyecto, según el tipo de camino» da el de cada tipo de carretera, con su longitud total, la distancia entre sus ejes extremos, su ancho y su entrevía: el TSR en los caminos ET y A, el CR en los B, el TS en los C y el C en los D;
- las figuras III.9 y III.11 a III.14, pp. 96 y 98 a 101, «Dimensiones y trayectoria de giro del vehículo de proyecto …»: cada una acota un vehículo en planta y dibuja su giro de 180° con su «Radio de giro mínimo», hasta la trayectoria de la rueda delantera externa, el CTR («Radio de giro al centro del eje frontal»), el ángulo de viraje que pide considerar y los radios máximo y mínimo de lo que barre;
- el glosario: p. 559, la distancia entre ejes (DE), «entre los ejes extremos de un vehículo de proyecto, expresada en centímetros», que nombra a cada vehículo, y la entrevía, «entre las caras externas de las llantas traseras»; p. 561, el radio de giro, de la circunferencia «definida por la trayectoria de la rueda delantera externa del vehículo»; el «Radio de Giro Mínimo» de la misma página es otro, el de la orilla interna de la calzada.

Se agregan los cinco que el manual define por completo: sus figuras acotan en planta sus distancias del frente a la cola, salvo la separación de algunos tándems, y el ancho de cada unidad, y dan su radio de giro; lo que falta (la altura, las vías, esas separaciones y el dolly) sale de reglas declaradas, abajo. Son el C de la Tabla III.2, que rige en los caminos D (Figura III.9); el DE-2970, el TSR de la Tabla III.2, que rige en los ET y A (Figura III.14), y el DE-1890, el DE-1980 y el DE-2545 (figuras III.11 a III.13), que la tabla no asigna a un tipo de camino.

| Id | Vehículo | Ancho | Largo | Vol. del. | Entre ejes | Vol. tras. | Radio mínimo | CTR | Máx. / mín. | Viraje | Articulación |
|---|---|---|---|---|---|---|---|---|---|---|---|
| `mx-sct-c` | Camión de 3 ejes C (Fig. III.9) | 2,60 | 12,50 | 1,27 | 7,62 | 3,61 | 15,72 | 14,50 | 16,19 / 11,13 | 31,7° | — |
| `mx-sct-de-1890` | Tracto con semirremolque DE-1890 (Fig. III.11) | 2,44 / 2,59 | 20,88 | 1,22 | 5,95 + 12,34 | 1,37 | 13,72 | 12,50 | 14,16 / 2,43 | 28,4° | 65° |
| `mx-sct-de-1980` | Tracto con semirremolque DE-1980 (Fig. III.12) | 2,44 / 2,59 | 22,41 | 1,22 | 5,95 + 13,26 | 1,98 | 13,72 | 12,50 | 14,16 / 1,33 | 28,4° | 68,5° |
| `mx-sct-de-2545` | Tracto con semirremolque y remolque DE-2545 (Fig. III.13) | 2,44 / 2,59 | 27,40 | 1,19 | 5,02 + 7,78 + 2,89 + 7,78 | 1,37 | 13,72 | 12,50 | 14,09 / 3,81 | 28,4° | 45° y 70° |
| `mx-sct-de-2970` | Tracto con semirremolque y remolque DE-2970 (Fig. III.14) | 2,60 | 31,66 | 1,19 | 5,02 + 9,91 + 2,89 + 9,91 | 1,37 | 15,72 | 14,50 | 16,06 / 3,67 | 28,4° | 45° y 70° |

Medidas en metros. «Entre ejes» va del eje delantero al centro del tándem trasero; en los tractos, al centro de su tándem, sobre el que va el pivote, y en cada caja, del pivote al centro de su tándem. En los DE-2545 y DE-2970, 2,89 m va del gancho, en la cola del semirremolque, 1,37 m detrás del centro de su tándem, al centro del tándem del dolly, bajo el pivote del remolque. El voladizo trasero es el de la última caja, desde el centro de su tándem. Máx. y mín. son los radios de lo que barre el vehículo en la figura; viraje y articulación, los ángulos que la figura pide considerar.

### Lo que la biblioteca deriva o supone

- **Radio de giro y CTR, como en los vehículos de diseño de AASHTO.** El manual no dice en qué punto de la rueda mide su radio de giro: lo define por la trayectoria de la rueda delantera externa. Pero cada figura imprime también el CTR, el radio de giro al centro del eje frontal, como la Tabla 2-5b de AASHTO. Se leen como en AASHTO: el centro del eje delantero gira sobre el CTR, y el borde exterior de la rueda delantera externa, sobre el radio de giro mínimo. El ángulo es el del CTR, asen(L / CTR), redondeado hacia abajo: 31,703° en el C, 28,424° en el DE-1890 y el DE-1980, 23,678° en el DE-2545 y 20,255° en el DE-2970. Es el ángulo de viraje que imprimen las figuras III.9, III.11 y III.12 (31,7° y 28,4°); las III.13 y III.14, cuyo tracto tiene 5,02 m entre ejes, repiten el 28,4° del tracto de 5,95 m, que con su CTR no cierra: se toma el de su CTR.
- **La vía delantera, ajustada al radio de giro mínimo.** En las cinco figuras, el radio de giro mínimo es el CTR más 1,22 m (15,72 = 14,50 + 1,22 y 13,72 = 12,50 + 1,22), la mitad de los 2,44 m de ancho que dibujan el camión y los tractos, sumada sin contar la distancia entre ejes: con el ángulo del CTR y la rueda en el costado de 2,44 m, el borde exterior de la rueda delantera externa pasaría entre 0,07 y 0,17 m dentro del radio publicado. Como en los vehículos de diseño de AASHTO (en el SU-12, 0,103 m por fuera del costado), la vía delantera se ajusta para que ese borde pase por el radio, a √(R² − L²) − L / tan δ del centro del eje: 2,527 m en el C, 2,439 m en el DE-1890 y el DE-1980, 2,342 m en el DE-2545 y 2,287 m en el DE-2970. Ese borde queda 0,11 m por fuera del costado del C, 0,15 m por fuera del de los tractos del DE-1890 y del DE-1980, 0,10 m por fuera del del DE-2545 y 0,006 m por dentro del del DE-2970, que lleva los 2,60 m de la tabla (0,07 m por fuera de los 2,44 m de su figura). El cálculo de cada vehículo está en su `derived`.
- **Ancho y largo: los mayores.** Donde la Tabla III.2 y la figura difieren, se toma el mayor: en el C, 12,50 m de largo y 2,60 m de ancho (la figura, 12,09 y 2,44 m), con el voladizo trasero que cierra el largo; en el DE-2970, 2,60 m de ancho en todas sus unidades (la figura, 2,44 m el tracto y 2,59 m las cajas) y los 31,66 m que suman sus cotas (la tabla, 31 m).
- **Tándems: un eje equivalente en su centro.** Las figuras acotan 1,28 m entre los ejes del tándem de los tractos y 1,22 m en el de los semirremolques del DE-1890 y del DE-1980 y en el de la caja del remolque de los dobles; no dan la del tándem del C, del primer semirremolque de los dobles ni del dolly, que se supone de los mismos 1,22 m. Así los dibujan la vista lateral, la planta y el modelo 3D. Los códigos DE cierran con esa separación: la distancia del eje delantero al último eje es la del código, en centímetros (en el DE-1980 y el DE-2970, 19,82 y 29,71 m, que el código redondea).
- **Tracto: voladizo trasero de 1,35 m y pivote sobre el centro del tándem.** Las figuras III.11 a III.14 rotulan una cota de 1,35 m junto al tándem del tracto, que se lee, como en los tractos de AASHTO, como el fin del bastidor desde el centro del tándem. El pivote va sobre ese centro, donde cae su línea en las figuras y donde cierran sus cotas.
- **Semirremolque y remolque (DE-2545 y DE-2970), como el WB-20D de AASHTO.** El remolque es un dolly y una caja que se apoya en él. El gancho va en la cola del semirremolque, 1,37 m detrás del centro de su tándem; el ojo de la lanza del dolly, en el gancho, y su eje equivalente, con la quinta rueda, 2,89 m detrás, bajo el pivote de la caja, donde la figura dibuja el centro del tándem del dolly. La figura no acota la separación de los ejes del dolly ni su bastidor: se dibujan con los 1,22 m del remolque y con los 0,55 m de bastidor detrás del último eje que supone el WB-20D, en un dolly de 4,05 m que queda bajo la caja.
- **Vías y llantas: el borde exterior de cada rueda trasera en el costado, salvo en la última caja de los tractos.** La Tabla III.2 da una entrevía, de cara externa a cara externa de las llantas traseras, igual al ancho (260 cm), y el manual dice que en sus camiones de diseño el ancho de la carrocería es igual a esa entrevía (p. 110). Las figuras no dan vías: en los cinco, con llantas de 0,30 m, vía = ancho − 0,30 en todos los ejes salvo el delantero, cuya vía se ajusta al radio de giro mínimo (arriba), y el de la última caja de los cuatro tractos. Con el borde en el costado, su trayectoria interior en el giro de 180° pasaría de 7,9 a 25,4 mm por fuera del mínimo de la figura. Como en el WB-20 de AASHTO, la vía de esa caja se abre lo justo para que pase por él o por dentro: 15 mm por lado en el semirremolque del DE-1890 (vía 2,320 m), 26 mm en el del DE-1980 (2,342 m), 20 mm en la caja del remolque del DE-2545 (2,330 m) y 8 mm en la del DE-2970 (2,316 m), cuya entrevía queda 16 mm más ancha que la de la tabla. El DE-2970 la abre aunque barra más ancho que su figura, porque rige la trayectoria interior, como en AASHTO. El C pasa 7 cm por dentro de su mínimo sin abrirla.
- **Altura: 4,25 m, la máxima de la NOM-012-SCT-2-2017 (6.2.1.2),** la norma a la que remite el manual (p. 95), que no acota el alto: en cada caja y también en el tracto. El dolly, que el manual tampoco acota, toma los 1,25 m del antetren del WB-20D (ver [alturas-vehiculos.md](alturas-vehiculos.md)).
- **Articulación:** las figuras piden considerar 65° (DE-1890), 68,5° (DE-1980) y 45° y 70° (DE-2545 y DE-2970) entre las unidades, pero no dicen que sean topes, así que no se fijan. En el giro de 180°, el DE-1890 y el DE-1980 llegan a menos de 1° de los suyos (64,2° y 68,2°). Los dobles quedan por debajo de los 45° entre el tracto y el semirremolque: el DE-2545 llega a 40,6° y no los alcanzaría ni en un giro sostenido (asen(7,78 / 11,45) = 42,8°); el DE-2970 llega a 43,9°, y en un giro sostenido pasaría de ellos (asen(9,91 / 13,60) = 46,8°), pero el giro de 180° termina antes. Entre el semirremolque y la caja del remolque, el DE-2545 llega a 68,0° y el DE-2970, a 69,1°, a menos de 1° de los 70°. Su trayectoria interior pasa igual por el mínimo de su figura.
- **Esquinas:** vivas (chaflán 0), como las dibujan las figuras.
- **Dibujos:** el C toma la forma del SU-12 de AASHTO; el DE-1890, la del WB-19, y el DE-1980, la del WB-20; el DE-2545 y el DE-2970, el tracto del T3S3 del DG-2018 y dos furgones como los del WB-20D, con el dolly de dos ejes que dibuja el generador del antetren del WB-20D, de lado, en planta y en 3D. Cambian los colores.

### Cómo se comprueban

- `crates/steerline_engine/tests/published_radius.rs` pone, a giro máximo, el borde exterior del neumático delantero exterior de cada uno en su radio, con hasta 1 mm por fuera, como en los de AASHTO.
- `crates/steerline_engine/tests/sct.rs` comprueba la longitud, el ancho y la altura de cada unidad, los ejes que dibuja la vista lateral, a las distancias de las figuras, y dónde va cada enganche. Comprueba además que cada uno gira con el ángulo del CTR de su figura, redondeado hacia abajo, y que traza el giro de 180° de la figura: el centro del eje delantero pasa sobre el CTR (a lo más 1 mm por fuera, por el redondeo), la esquina delantera exterior del modelo no pasa por dentro del máximo de la figura ni más de 10 cm por fuera, y su trayectoria interior no pasa por fuera del mínimo; en los cuatro tractos, que abren para ello la vía de su última caja, pasa a lo más 3 mm por dentro, como en los de AASHTO. Comprueba también que en ese giro cada combinación llega a las articulaciones que dan la tabla de abajo y su archivo, a la décima de grado.

| Id | Ángulo | Vía delantera | Vía de la última caja | Figura: máx. / mín. | Modelo: máx. / mín. | Articulación: figura / modelo |
|---|---|---|---|---|---|---|
| `mx-sct-c` | 31,703° | 2,527 | — | 16,19 / 11,13 | 16,28 / 11,06 | — |
| `mx-sct-de-1890` | 28,424° | 2,439 | 2,320 | 14,16 / 2,43 | 14,16 / 2,429 | 65 / 64,2 |
| `mx-sct-de-1980` | 28,424° | 2,439 | 2,342 | 14,16 / 1,33 | 14,16 / 1,329 | 68,5 / 68,2 |
| `mx-sct-de-2545` | 23,678° | 2,342 | 2,330 | 14,09 / 3,81 | 14,11 / 3,810 | 45 y 70 / 40,6 y 68,0 |
| `mx-sct-de-2970` | 20,255° | 2,287 | 2,316 | 16,06 / 3,67 | 16,15 / 3,670 | 45 y 70 / 43,9 y 69,1 |

Vías y radios exterior / interior del giro de 180°, en metros, y articulaciones, en grados: entre el tracto y el semirremolque y, en los dobles, entre el semirremolque y la caja del remolque. La vía de la última caja es la abierta (arriba); el C no la abre. El modelo traza el giro de su figura: en el C y el DE-2970, con la esquina más afuera por los 2,60 m de la tabla (la figura dibuja 2,44 m). La trayectoria interior de los cuatro tractos pasa por el mínimo de la figura o a menos de 1 mm por dentro, y la del C, 7 cm por dentro.

### Lo que no se agregó

- **El TS (DE-1540) y el CR (DE-2643) de la Tabla III.2,** de los caminos C y B: la tabla da solo su longitud total, la distancia entre sus ejes extremos, su ancho y su entrevía, y ninguna figura los acota ni da su giro.
- **El C3R4-48 de la Figura III.10** (p. 97), que dibuja sus trayectorias a deflexiones de 30° a 180° con el ángulo máximo de dirección de 30,0°: no acota la distancia entre los ejes del camión, y aunque imprime 17,10 m del centro de giro al camión, por la línea de su eje delantero, y 18,53 m a la trayectoria exterior, no rotula un radio de giro ni un CTR.
- **Las designaciones de la Tabla I.1** (p. 12, «de acuerdo con la NOM 012 SCT-2-2014»), **de las tablas de ampliación III.4 a III.7** (pp. 112 a 115) **y de la Tabla III.13** (p. 185): DE-2836, DE-2434, DE-1760, DE-1594, DE-846 y DE-790. No coinciden con las de la Tabla III.2 ni entre ellas (el DE-2434 es un C3-R3 de 28,5 m en la Tabla I.1 y un «C3-S3 de 20.80 m» en la III.13), y ninguna tiene su giro.

## Vehículos de proyecto de Brasil (DNIT)

Recopilado el 2026-12-07. Fuente: DNIT, Instituto de Pesquisas Rodoviárias, *Manual de projeto geométrico de travessias urbanas* (IPR. Publ., 740), Rio de Janeiro, 2010, aprobado por la Diretoria Colegiada del DNIT el 30 de agosto de 2010. Las páginas son las que imprime el pie de cada una; en el capítulo 5, el índice del manual da una más.
- 5.1.5 «Veículos-tipo», pp. 177 y 178: sus «nove tipos básicos». Para el automóvil, los rígidos menores y los buses urbanos no articulados, el VP, el CO y el O, «são recomendados aqueles usados pela AASHTO, com designações mais apropriadas ao nosso idioma». El OR es el bus de larga distancia y de turismo, con el largo máximo de un vehículo no articulado, y las combinaciones (CA, BT7, CG, BT9 y BTL) son las que homologó la Portaria nº 86 del DENATRAN, de 20 de diciembre de 2006 (5.1.1, p. 171);
- la Tabela 25 «Principais dimensões básicas dos veículos de projeto (m)», p. 179: el ancho, el largo, el «Raio mín. da roda externa dianteira» (R), el «Raio de giro do eixo dianteiro (RED)» y el «Raio mín. da roda interna traseira» de cada uno, redondeados a 0,1 m;
- 5.1.6 «Gabaritos dos veículos de projeto», p. 180: el RED es el radio del centro del eje delantero («Admite-se que o centro do eixo dianteiro do veículo percorre uma curva circular de raio mínimo (RED)»), y los gabaritos dibujan «a trajetória da face externa do pneu dianteiro externo»; 5.1.3, p. 174: el radio mínimo de giro es «o raio da trajetória descrita pela roda externa dianteira»;
- las Figuras 46 a 60, pp. 186 a 200: la planta acotada de cada vehículo y su giro de 180°, con los radios a dos decimales; desde el OR, una segunda figura con las trayectorias a 30°, 60°, 90°, 120° y 150°;
- pp. 175 y 176: los altos máximos legales, 4,40 m «incluída a carga» y 4,95 m en los cegonheiros (Res. CONTRAN 305/2009). El manual no da el alto de ningún vehículo de proyecto.

Se agregan los nueve. El VP, el CO y el O están también, con las mismas cotas y los mismos radios y sin el RED, en los manuales anteriores del DNIT: el *Manual de projeto de interseções* (IPR 718, 2.ª edición, 2005; Tabela 6, p. 80, y Figuras 11 a 13, pp. 81 y 82) y el *Manual de projeto geométrico de rodovias rurais* (DNER, IPR 706, 1999; Quadro 5.2.4.1, p. 47, y Figuras 5.2.4.1 a 5.2.4.3, pp. 48 y 49). Se citan por el IPR 740, y su archivo dice que los anteriores dan lo mismo. Ninguno de los nueve es idéntico a un vehículo de AASHTO de la biblioteca: el VP tiene 3,40 m entre ejes, y el P, 3,35 m; el CO, 2,60 m de ancho, y el SU, 2,44 m; el O no tiene las cotas ni los radios del CITY-BUS ni los del BUS-12.

| Id | Vehículo (fila de la Tabela 25) | Figuras | Ancho | Largo | Vol. del. | Entre ejes | Enganches | Vol. tras. | R | RED | Mín. / máx. |
|---|---|---|---|---|---|---|---|---|---|---|---|
| `br-dnit-vp` | Veículo leve (VP) | 46 (p. 186) | 2,10 | 5,80 | 0,90 | 3,40 | — | 1,50 | 7,30 | 6,4 | 4,70 / 7,90 |
| `br-dnit-co` | Cam./Ônibus conv. (CO) | 47 (p. 187) | 2,60 | 9,10 | 1,20 | 6,10 | — | 1,80 | 12,80 | 11,5 | 8,70 / 13,40 |
| `br-dnit-o` | Ônibus urbano longo (O) | 48 (p. 188) | 2,60 | 12,20 | 2,10 | 7,60 | — | 2,50 | 12,80 | 11,5 | 7,10 / 14,40 |
| `br-dnit-or` | Ônibus rodoviário (OR) | 49 y 50 (pp. 189 y 190) | 2,60 | 14,00 | 1,87 | 8,79 | — | 3,34 | 13,80 | 12,50 | 7,68 / — |
| `br-dnit-ca` | Carreta (CA) | 51 y 52 (pp. 191 y 192) | 2,49 / 2,60 | 18,60 | 0,91 | 3,81 + 9,68 | 0 | 4,20 | 13,74 | 12,5 | 6,15 / — |
| `br-dnit-bt7` | Bitrem de 7 eixos (BT7) | 53 y 54 (pp. 193 y 194) | 2,49 / 2,60 | 19,80 | 1,495 | 4,1525 + 6,99 + 4,60 | −0,3625 y +0,625 | 2,30 | 13,74 | 12,50 | 6,75 / — |
| `br-dnit-cg` | Cegonheiro (CG) | 55 y 56 (pp. 195 y 196) | 2,49 / 2,60 | 22,40 | 1,495 | 3,55 + 14,04 | −0,31 | 3,625 | 13,74 | 12,5 | 1,56 / — |
| `br-dnit-bt9` | Bitrem de 9 eixos (BT9) | 57 y 58 (pp. 197 y 198) | 2,49 / 2,60 | 25,00 | 1,495 | 4,3775 + 8,54 + 7,64 | −0,2275 y +1,24 | 1,935 | 14,81 | 13,6 | 4,46 / — |
| `br-dnit-btl` | Bitrem longo/ Rodotr. (BTL) | 59 y 60 (pp. 199 y 200) | 2,49 / 2,60 | 30,00 | 1,495 | 4,3775 + 10,891 + 9,362 | −0,2275 y +1,24 | 2,862 | 16,61 | 15,36 | 3,93 / — |

Medidas en metros, de las figuras. «Entre ejes» va del eje delantero al eje trasero, o al centro del grupo de ejes traseros, y, en cada semirremolque, de su pivote al centro de su grupo de ejes; en el OR, 8,18 m hasta el primer eje del tándem y la mitad de sus 1,22 m. «Enganches» da dónde va cada pivote, desde el eje trasero de la unidad que tira o el centro de su grupo de ejes: por delante (−) o por detrás (+); el segundo de los bitrenes va sobre el último eje del primer semirremolque. El voladizo trasero es el de la última unidad, desde el centro de su grupo de ejes. R es el radio mínimo de la rueda delantera exterior, y el RED, el del centro del eje delantero: con un decimal, el de la tabla, donde la figura no lo da (VP, CO y O), lo tapa (BT9) o lo deja ilegible (CA y CG); los del OR y del BTL, borrosos, se leen «12,50m» y «15,36m» (la tabla, 12,5 y 15,4). Mín. es el radio interior del giro de 180° de la figura, y máx., el de la trayectoria del voladizo delantero, que solo imprimen las figuras del VP, el CO y el O. La tabla redondea a 0,1 m lo que las figuras dan con dos decimales (13,74 → 13,7; 6,75 → 6,8): se toman las figuras.

### Lo que la biblioteca deriva o supone

- **Dos radios, dos ángulos: se toma el menor.** El manual da dos radios del giro mínimo: R, el de la rueda delantera exterior, que sus gabaritos trazan por la cara exterior del neumático, y el RED, el del centro del eje delantero (p. 180). Por decisión del mantenedor (2026-12-09), R se lee en el borde exterior del neumático delantero exterior, nunca en el centro de su huella. Cada radio da un ángulo: el RED, δ = asen(L / RED); R, con el borde exterior de la rueda a d del centro del eje, δ = atan(L / (√(R² − L²) − d)). Se toma el menor, redondeado hacia abajo, del lado seguro: ese borde pasa por R, y el centro del eje delantero no gira más cerrado que el RED. En los nueve gobierna R, y el centro del eje delantero pasa entre 0,026 y 0,325 m por fuera del RED (tabla de abajo). Los dos radios juntos pondrían el punto que traza R a √(R² − L²) − √(RED² − L²) del centro del eje: de 1,272 a 1,307 m en las combinaciones, la mitad de 2,60 m, por fuera del costado de los tractos de 2,49 m; 1,504, 1,669 y 1,751 m en el CO, el O y el OR, por fuera de su costado de 2,60 m; 1,038 m en el VP, el costado de su carrocería de 2,10 m, por fuera de las ruedas que dibuja su figura. La rueda del modelo va más adentro (abajo), y con ella R da el ángulo menor. Por la misma decisión, el ángulo sale de R y no del RED: con el del RED, la rueda delantera exterior de los nueve pasaría por dentro de R, y la esquina delantera exterior del VP y del CO no llegaría al máximo de su figura ni en un giro sin fin (7,770 y 13,243 m frente a 7,90 y 13,40). El archivo de cada vehículo da su cálculo.
- **Vías y neumáticos: la rueda en el costado.** Ninguna figura da las vías ni los neumáticos. Con un neumático de 0,30 m, el borde exterior de cada rueda va en el costado de la carrocería de su unidad: vía = 2,60 − 0,30 = 2,300 m, y 2,190 m en los tractos de 2,49 m. Así las trazas de las ruedas quedan iguales o por fuera de las reales. Las ruedas delanteras del VP van donde las dibuja su figura, con 1,80 m sobre sus caras exteriores (vía 1,500 m): con el borde más afuera, R daría un ángulo mayor. Las del semirremolque del CA y del CG se abren (abajo).
- **La trayectoria interior.** Como en los tractos de AASHTO, la trayectoria interior del modelo en el giro de 180° pasa por el mínimo de la figura o por dentro:
  - el VP y el CO pasan por dentro, con la rueda en el costado;
  - el CA y el CG pasaban 0,212 y 0,114 m por fuera: la vía de su semirremolque se abre 213 y 114 mm por lado (2,726 y 2,528 m), lo justo para pasar por él. Es el método de los tractos de AASHTO, no su escala: ninguna otra rueda trasera de la biblioteca se abre más de 60 mm por lado (el B2 del DG-2018), y en la planta las ruedas del semirremolque quedan 0,213 y 0,114 m por fuera de su caja de 2,60 m. El mantenedor aceptó estas aperturas (2026-12-09);
  - el O, el OR y los tres bitrenes no lo alcanzan con ningún ángulo que respete la rueda publicada, ni con el del RED, que la pondría por dentro de R, y abrir sus ruedas lo justo las llevaría entre 0,52 y 1,51 m por fuera del costado. Sus figuras no cierran con sus propias cotas: aun girando sin fin con el ángulo del RED, el interior del O, del BT7 y del BT9 no baja de 7,331, 7,037 y 4,707 m, y sus figuras dan 7,10, 6,75 y 4,46 m. El del OR y el del BTL sí bajarían girando sin fin, pero en el giro de 180°, con el ángulo del RED, quedan en 7,782 y 5,352 m, y sus figuras dan 7,68 y 3,93 m. Por decisión del mantenedor (2026-12-09), los cinco giran con el ángulo de R, que no gira más cerrado que la rueda publicada, y el modelo pasa por fuera del mínimo: 0,694 m en el O, 0,523 m en el OR, 0,570 m en el BT7, 1,410 m en el BT9 y 1,509 m en el BTL. Es una excepción a la regla del lado seguro, que declara `AGENTS.md` («The DNIT's figures»), y la prueba deja cada diferencia a la vista. En los bitrenes, un giro más largo cierra más: sin fin, el BTL llegaría a 2,403 m.
- **El máximo del O.** La Figura 48 imprime un máximo de 14,40 m que su propia planta no alcanza con la rueda en R: en un giro sin fin, su esquina delantera exterior no pasa de √(R² + 2 · L · a + a²) = 14,148 m, con a = 2,10 m, el voladizo delantero. El modelo pasa a 14,139 m. Pasar por los 14,40 m pediría 39,127°, que abriría el interior a 8,043 m. La misma decisión del mantenedor deja esa diferencia, 0,261 m, a la vista en la prueba.
- **Tándems y ejes triples: un eje equivalente en su centro.** Las figuras acotan los ejes del tándem del OR a 1,22 m y los del semirremolque del CG a 1,25 m. El segundo enganche de los bitrenes va sobre el último eje del primer semirremolque: 0,625 m detrás del centro de su tándem en el BT7 (ejes a 1,25 m) y 1,24 m detrás del centro de su eje triple en el BT9 y el BTL (ejes a 1,24 m). Los demás grupos se suponen iguales: 1,25 m en los tándems de los tractos y del segundo semirremolque del BT7, y 1,24 m en los ejes triples del CA y de los segundos semirremolques del BT9 y del BTL. Así los dibujan la vista lateral, la planta y el modelo 3D. En el OR no se usa la cota de 0,30 m junto al primer eje del tándem, que no dice a qué se refiere.
- **Pivotes, frentes y colas.** Las figuras ponen los pivotes; donde no rotulan de dónde parte una cota, se midió a escala sobre la figura. El pivote del CA va sobre el eje motriz, y el del CG, 0,31 m por delante de él; los de los bitrenes, 0,3625 m (BT7) y 0,2275 m (BT9 y BTL) por delante del centro del tándem del tracto. Las figuras del CA y del CG acotan la cola de su tracto (0,71 m detrás del pivote y 0,78 m detrás del eje motriz) y el frente de su semirremolque (0,80 y 1,105 m por delante del pivote; en el CG, ese frente queda detrás de la cabina de 2,30 m y de los 1,33 m que la figura acota de ahí al semirremolque). Lo demás se supone:
  - la cola de los tractos de los bitrenes, 1,35 m detrás del centro de su tándem, la cota de la figura del WB-62 de AASHTO, como en muchos de los tractos de la biblioteca;
  - el frente de los semirremolques de los bitrenes, 1,30 m por delante de su pivote, el del semirremolque de la lámina G de REDEVU, la referencia más ancha de la región: un frente más largo solo ensancha la huella;
  - la cola del primer semirremolque de los bitrenes, 0,50 m detrás de su último eje, para que la unidad contenga su rueda; queda bajo el frente del segundo.
- **Anchos:** 2,49 m en los tractos y 2,60 m en las demás unidades, como los acotan las figuras; 2,10 m en el VP.
- **Altura.** El manual no da el alto de sus vehículos de proyecto (ver [alturas-vehiculos.md](alturas-vehiculos.md)):
  - 4,40 m, el máximo legal con la carga (p. 175), en el CO, el O, el OR, el CA y los tres bitrenes, en cada unidad y también en el tracto. El CO adapta el SU de AASHTO, que llega a 4,1 m, pero su clase incluye camiones que llegan al alto legal;
  - 4,95 m en las dos unidades del CG, el máximo de los cegonheiros (p. 176);
  - 1,923 m en el VP, el del automóvil de 5,79 m de REDEVU, de la misma planta: el de la Chevrolet Suburban 2026, mayor que los 1,30 m del P de AASHTO.
- **Articulación:** las figuras no dan ángulos entre las unidades, así que no se fijan. Los que alcanza el modelo en el giro de 180° van en la tabla de abajo.
- **Esquinas:** vivas (chaflán 0).
- **Dibujos:** el VP toma la forma del automóvil de 5,79 m de REDEVU; el CO, la del camión de 2 ejes de REDEVU, con un furgón; el O, la del bus interurbano de REDEVU; el OR, la del autobús rígido de 3 ejes de la Norma 3.1-IC, con las ventanas y las bodegas del BUS-12 de AASHTO y la puerta delantera más corta, que termina antes del paso de su rueda delantera, a 1,87 m del frente; el CA y el CG, la del vehículo articulado de la Norma 3.1-IC. El CG lleva vehículos en dos pisos abiertos, pero la biblioteca no tiene un modelo de portaautos: su semirremolque es una caja cerrada hasta los 4,95 m, la envolvente con la carga. Los bitrenes llevan el tracto del WB-20D de AASHTO; la caja de su primer semirremolque termina 1,90, 2,45 y 3,05 m (BT7, BT9 y BTL) antes de la quinta rueda que lleva atrás, sobre una plataforma baja, y el segundo es una caja como las del WB-20D. La planta dibuja el primer semirremolque con su caja hasta la cola, el contorno del cálculo. Cambian los colores.

### Cómo se comprueban

- `crates/steerline_engine/tests/published_radius.rs` pone, a giro máximo, el borde exterior del neumático delantero exterior de cada uno en R, con hasta 1 mm por fuera.
- `crates/steerline_engine/tests/dnit.rs` comprueba el nombre, que termina en «(DNIT)», la clase, que es su fila de la Tabela 25, el largo, el ancho y la altura de cada unidad, los ejes que dibuja la vista lateral y dónde va cada enganche. Comprueba además que cada uno gire menos que el ángulo del RED, con el centro del eje delantero por fuera del RED y a lo más 0,33 m, y que trace el giro de 180° de su figura, con el centro del eje delantero en su círculo: su trayectoria interior pasa por el mínimo o por dentro (en el CA y el CG, que abren su vía, a lo más 3 mm por dentro), salvo en el O, el OR y los bitrenes, que pasan por fuera lo que da la tabla de abajo, 0,69, 0,52, 0,57, 1,41 y 1,51 m, y la prueba lo exige al centímetro (`INNER_UNREACHED`); y su esquina delantera exterior no pasa más de 3 cm por dentro del máximo del VP y del CO, y pasa 0,26 m por dentro del del O, también al centímetro (`OUTER_UNREACHED`).

| Id | L | Ángulo del RED | Ángulo de R, el del modelo | Centro del eje delantero (RED) | Mín.: figura / modelo | Esquina del. ext.: figura / modelo | Articulación |
|---|---|---|---|---|---|---|---|
| `br-dnit-vp` | 3,40 | 32,090° | 31,447° | 6,517 (6,4) | 4,70 / 4,519 | 7,90 / 7,885 | — |
| `br-dnit-co` | 6,10 | 32,035° | 31,503° | 11,674 (11,5) | 8,70 / 8,670 | 13,40 / 13,413 | — |
| `br-dnit-o` | 7,60 | 41,366° | 40,181° | 11,779 (11,5) | 7,10 / 7,794 | 14,40 / 14,139 | — |
| `br-dnit-or` | 8,79 | 44,684° | 43,267° | 12,825 (12,50) | 7,68 / 8,203 | — / 15,051 | — |
| `br-dnit-ca` | 3,81 | 17,746° | 17,675° | 12,549 (12,5) | 6,15 / 6,149 | — / 14,020 | 49,1° |
| `br-dnit-bt7` | 4,1525 | 19,402° | 19,308° | 12,559 (12,50) | 6,75 / 7,320 | — / 14,263 | 33,6° y 30,0° |
| `br-dnit-cg` | 3,55 | 16,499° | 16,443° | 12,541 (12,5) | 1,56 / 1,560 | — / 14,200 | 68,7° |
| `br-dnit-bt9` | 4,3775 | 18,776° | 18,740° | 13,626 (13,6) | 4,46 / 5,870 | — / 15,319 | 38,9° y 46,9° |
| `br-dnit-btl` | 4,3775 | 16,558° | 16,500° | 15,413 (15,36) | 3,93 / 5,439 | — / 17,065 | 43,9° y 50,5° |

L y radios del giro de 180°, en metros. L va del eje delantero al eje trasero, o al centro del tándem del tracto o del bus. Los ángulos del modelo van redondeados hacia abajo; con el RED de la tabla, 15,4 m, el del BTL sería 16,514°. La articulación va entre el tracto y el primer semirremolque y, en los bitrenes, entre los dos semirremolques. Las cifras del modelo son las del archivo de cada vehículo, y la prueba las imprime.

### Lo que no se agregó

- **El SR y el RE de los manuales anteriores:** el semirremolque SR del IPR 706 (1999; Quadro 5.2.4.1, p. 47, y Figura 5.2.4.4, p. 50) y del IPR 718 (2005; Tabela 6, p. 80, y Figura 14, p. 83), que el IPR 740 reemplaza por sus combinaciones (p. 270), y el RE, con remolque, del IPR 718 (Tabela 6, p. 80, y Figura 15, p. 84). Quedan pendientes: ninguno da el RED, el pivote del SR no está acotado y sus cotas suman 16,70 m, no los 16,8 de su largo, y la figura del RE dibuja un tractor de dos ejes, no el «caminhão trator trucado» que describe el texto (p. 79).

## Vehículos de diseño de Australia (Austroads)

Recopilado el 2026-12-21. Fuente: Austroads, *Design Vehicles and Turning Path Templates Guide*, AP-G34-23, edición 4.0, mayo de 2023 (ISBN 978-1-922700-89-6). Las páginas son las que imprime la guía.
- 2.1 «Austroads Design Vehicle Library», p. 3: sus trece vehículos de diseño, representativos de los vehículos comunes de cada tipo, basados en las Australian Vehicle Standard Rules (1999) y la AS 2890.1-2004;
- 2.2 «Vehicle Dimensions» y las Figures 2.1 a 2.13, pp. 3 a 6: la planta acotada de cada uno, en milímetros. Son vectoriales, salvo la 2.2, un mapa de bits de unos 24 mm por píxel;
- Appendix A «List of Turning Templates Available», pp. 19 a 21: los radios y las velocidades de las plantillas de cada vehículo;
- 1 «Introduction», p. 1, y 4 «Applying Turning Path Templates», p. 15: el radio de cada plantilla se mide a la rueda delantera exterior («measured to the outside front steer wheel»), sin decir en qué punto del neumático;
- 3.1 «Turning Radius», p. 11, y su nota 1: el radio mínimo absoluto del camión o bus rígido y del tracto con semirremolque de 19 m, 12,5 m, es el círculo de giro entre bordillos que les exige la ADR 43/04; para girar en él el vehículo casi se detiene, pero el conductor no necesita detenerse ni llegar al tope de la dirección antes del giro;
- 3.5 «Software Parameters», p. 14: 6 s de tope a tope y 70° de articulación máxima, para los programas de trayectorias.

La guía no da alturas, vías, neumáticos, topes de dirección ni un radio mínimo propio de cada vehículo: solo los radios de sus plantillas. Se agregan doce de sus trece vehículos. El A-triple, de seis unidades, entra después, en una rama propia (decisión del mantenedor, 2026-12-21): cuando se tomó, ningún vehículo de la biblioteca pasaba de cinco, las del tractor agrícola con dos remolques de la WR-D-31-1 polaca. El triple WB-33 de Alberta, agregado después, lleva seis.

| Id | Vehículo (nombre de la guía) | Figura | Ancho | Largo | Vol. del. | Entre ejes | Enganches | Vol. tras. | Plantilla menor | Ángulo |
|---|---|---|---|---|---|---|---|---|---|---|
| `au-austroads-automovil` | Passenger vehicle (5.2 m) | 2.1 (p. 3) | 1,94 | 5,20 | 0,95 | 3,05 | — | 1,20 | 6,3 | 33,589° |
| `au-austroads-automovil-remolque` | Passenger vehicle towing trailer (17.6 m) | 2.2 (p. 3) | 1,94 / 2,50 | 17,60 | 0,95 | 3,05 + 8,50 | +1,40 | 3,70 | 12,5 | 15,231° |
| `au-austroads-vehiculo-servicio` | Service vehicle (8.8 m) | 2.3 (p. 4) | 2,50 | 8,80 | 1,50 | 5,00 | — | 2,30 | 9 | 38,735° |
| `au-austroads-camion-bus-rigido` | Single unit truck/bus (12.5 m) | 2.4 (p. 4) | 2,50 | 12,50 | 2,20 | 6,85 | — | 3,45 | 12,5 | 36,652° |
| `au-austroads-bus-rigido-largo` | Long rigid bus (14.5 m) | 2.5 (p. 4) | 2,50 | 14,50 | 2,60 | 8,40 | — | 3,50 | 12,5 | 46,373° |
| `au-austroads-bus-articulado` | Articulated bus (19 m) | 2.6 (p. 4) | 2,50 | 19,00 | 2,60 | 6,20 + 5,00 | +2,70 | 2,50 | 12,5 | 32,845° |
| `au-austroads-semirremolque` | Prime mover and semi-trailer (19 m) | 2.7 (p. 4) | 2,50 | 19,00 | 1,60 | 5,30 + 9,50 | −0,20 | 2,80 | 12,5 | 27,757° |
| `au-austroads-semirremolque-largo` | Prime mover and long semi-trailer (25 m) | 2.8 (p. 4) | 2,50 / 3,00 | 25,00 | 1,60 | 5,40 + 13,90 | −0,40 | 4,50 | 12,5 | 28,313° |
| `au-austroads-bitren-25` | B-double (25 m) | 2.9 (p. 5) | 2,50 | 25,00 | 1,00 | 4,00 + 8,10 + 9,40 | −0,40 y 0 | 2,90 | 12,5 | 20,687° |
| `au-austroads-bitren-26` | B-double (26 m) | 2.10 (p. 5) | 2,50 | 26,00 | 1,40 | 4,50 + 8,05 + 9,15 | 0 y 0 | 2,90 | 12,5 | 23,374° |
| `au-austroads-tren-tipo-1` | A-double (Type I road train) (36.2 m) | 2.11 (p. 6) | 2,50 | 36,20 | 1,60 | 5,50 + 9,50 + 5,00 + 9,50 | −0,30, +2,60 y 0 | 2,80 | 15 | 23,407° |
| `au-austroads-tritren` | B-triple (35.4 m) | 2.12 (p. 6) | 2,50 | 35,40 | 1,50 | 5,00 + 8,20 + 8,20 + 9,30 | 0, +0,10 y +0,10 | 3,00 | 15 | 21,198° |

Medidas en metros, de las figuras. «Entre ejes» va del eje delantero al eje trasero, o al centro del grupo de ejes traseros, y, en cada unidad arrastrada, de su pivote o su enganche al centro de su grupo de ejes; en el dolly del tren de carretera, 5,00 m de lanza. «Enganches» da dónde va cada uno, desde el centro del grupo de ejes de la unidad que tira: por delante (−) o por detrás (+). El voladizo trasero es el de la última unidad, desde el centro de su grupo de ejes. La plantilla menor es el radio menor de las del Appendix A, en metros, y el ángulo, el del modelo, redondeado hacia abajo. Todas las figuras cierran su largo con sus cotas. La AGRD Part 3 (Austroads, *Guide to Road Design Part 3: Geometric Design*, AGRD03-26, edición 4.0, junio de 2026), Table C19.1, p. 383, da las mismas distancias entre ejes y voladizos delanteros, salvo en el B-double de 26 m (abajo).

### Lo que la biblioteca deriva o supone

- **El radio, en el borde exterior del neumático.** La guía mide el radio de sus plantillas en la rueda delantera exterior, sin decir en qué punto del neumático. Por decisión del mantenedor (2026-12-21) se lee en el borde exterior, como en muchos de los vehículos de diseño de las otras normas (cada sección dice dónde se lee el suyo), y como mide la ADR 43/04 su círculo de giro, que la guía iguala al radio mínimo absoluto de 12,5 m que fija al camión o bus rígido y al tracto con semirremolque de 19 m (p. 11). Las ruedas delanteras de los pesados llegan al costado, así que ese borde queda a 1,25 m del centro del eje; las del automóvil, a 0,92 m, la mitad de su cota de 1,84 m. Leído en el centro de la huella, cada ángulo sería de 0,1° a 0,6° menor.
- **El ángulo, del radio menor de sus plantillas.** δ = atan(L / (√(R² − L²) − d)), redondeado hacia abajo, con R el radio menor de las plantillas del vehículo, L la distancia entre ejes (al centro del grupo trasero) y d la distancia de ese borde al centro del eje (decisión del mantenedor, 2026-12-21). El radio de una plantilla no es el giro a tope: la guía dice que en el radio mínimo absoluto, que solo fija, en 12,5 m, para el camión o bus rígido y el tracto con semirremolque de 19 m, el vehículo casi se detiene, pero el conductor no necesita detenerse y llegar al tope de la dirección en el sitio antes de girar (p. 11), y que ese radio admite giros con distintos ángulos de dirección (nota 1). El ángulo que sale de él es el menor que da la guía, del lado seguro, y el real de cada vehículo puede ser mayor; el archivo de cada uno lo dice.
- **El automóvil con remolque gira con su plantilla de 12,5 m** (15,231°), la menor del conjunto; el mismo automóvil, solo, gira en 6,3 m (33,589°). Es el ángulo menor, como en el P/T de AASHTO, que gira con el radio de su propia fila (decisión del mantenedor, 2026-12-21).
- **El tren de carretera tipo I y el tritrén giran con sus plantillas de 15 m,** las únicas que tienen bajo 20 m (decisión del mantenedor, 2026-12-21). Así sus tractos giran en unos 30 m de diámetro, medidos en el borde exterior del neumático, más que los 25 m que la ADR 43/04 exige a todo vehículo. Como vehículos de diseño, quedan fuera de esa prueba (`tests/adr_43.rs`), que es para los vehículos de carretera con ficha australiana. Con 12,5 m, el radio que la guía fija al camión rígido y al tracto con semirremolque de 19 m, saldrían 28,87° y 26,10°.
- **El B-double de 26 m: 8,05 m del primer pivote al eje triple del primer semirremolque,** como su figura (decisión del mantenedor, 2026-12-21). La Table C19.1 de la AGRD Part 3 da 8,5 m: con ella y las demás cotas de la figura, el conjunto mediría 26,45 m, más que su largo impreso y que el máximo legal de un B-double, 26 m. Con los de la figura barre menos: en el giro de 180°, con el centro del eje delantero en su círculo, el costado interior pasa a 1,02 m del centro, y con los 8,5 m pasaría a 0,58, 0,43 m más adentro. La prueba deja esa diferencia a la vista (`FIRST_TRAILER_SHORTER`).
- **Vías y neumáticos: leídos en las figuras** (decisión del mantenedor, 2026-12-21). Ninguna figura los acota, pero todas los dibujan, con la cara exterior de cada neumático en el costado de su unidad. Se leen con el ancho impreso como escala: el neumático, redondeado hacia arriba al centímetro, con su cara exterior en el ancho impreso, y la vía, el ancho menos el neumático. Hay dos familias: neumáticos de 0,254 m y, donde los hay, pares de gemelas de 0,559 m en los rígidos y el bus articulado (0,26 y 0,56 m), y de 0,279 y 0,615 m en las combinaciones (0,28 y 0,62 m). En el segundo eje del tándem del camión o bus rígido, la figura dibuja el neumático interior 0,016 m más adentro de un lado y más afuera del otro: el par mide 0,575 y 0,543 m, y se toma el más ancho, 0,575 m (0,58 m). El automóvil acota 1,84 m entre las caras exteriores de sus neumáticos de 0,171 m (0,18 m): sus ruedas delanteras quedan ahí, con el borde a 0,92 m del centro del eje, que da el ángulo menor, y las traseras van en el costado de su carrocería de 1,94 m, 0,05 m por fuera de las de la figura, como en el VP del DNIT. El remolque del automóvil se lee en el mapa de bits: neumáticos de 11 píxeles, 0,259 m (0,26 m). Ninguna lectura mueve un ángulo: solo sitúan las ruedas y sus trazas.
- **Tándems y ejes triples: un eje equivalente en su centro,** donde las figuras acotan las distancias. Las figuras acotan todos los grupos: el tándem del remolque del automóvil, a 1,00 m; el del bus articulado y el del tracto del tritrén, a 1,40 m; los ejes triples del tritrén, a 1,25 m, y los demás, a 1,30 m. Así los dibujan la vista lateral, la planta y el modelo 3D. La guía no dice si el eje trasero del tándem del bus rígido largo es dirigido: se toma fijo.
- **Fines y frentes que las figuras dibujan sin acotar.** Se midieron en ellas, que son vectoriales, con el largo impreso como escala, y se redondean hacia arriba al centímetro; cada unidad es un rectángulo de todo su ancho, del lado seguro:
  - los tractos terminan con la cola de sus neumáticos traseros, 1,209 m detrás del centro de su tándem (1,259 m en el del tritrén); la figura los dibuja con una cabina de todo el ancho hasta 4,20 m de su frente (3,00 m en los bitrenes y 3,21 m en el tritrén) y, detrás, un bastidor de 0,94 m de ancho;
  - el primer semirremolque de los bitrenes y los dos primeros del tritrén tienen una caja de todo el ancho, de 7,70 m en el bitrén de 25 m, medida, y de 8,05 y 7,40 m, acotadas, en el de 26 m y el tritrén; detrás sigue un bastidor de 0,94 m de ancho que termina con la cola de sus neumáticos, 1,859 m detrás del centro de su eje triple (1,809 m en el tritrén), bajo el frente del semirremolque siguiente;
  - el dolly del tren de carretera es su tándem y una lanza en A, del ojo, en el enganche, a su primer eje; sus neumáticos terminan 1,209 m detrás del centro del tándem, donde va su quinta rueda;
  - en el tritrén, el frente del segundo semirremolque, 1,43 m por delante de su pivote, se midió; el del tercero sale de su largo, 13,73 − 9,30 − 3,00 = 1,43 m;
  - en el bus articulado, el fuelle de 1,00 m está centrado en la articulación: la carrocería delantera termina 0,50 m antes de ella y la trasera empieza 0,50 m después. La figura dibuja los costados de la delantera hasta 1,14 m detrás de la articulación, por encima del fuelle y de la trasera: se toman como un solape del dibujo. El fuelle lo cubre la huella con la envolvente de las caras de las dos carrocerías, como en los demás buses articulados;
  - la caja del remolque del automóvil llega al enganche, sin lanza aparte, 0,20 m detrás de la cola del automóvil. Ese rectángulo es su planta de cálculo; dentro de él, la planta y el modelo 3D dibujan una casa rodante, cuya caja empieza 1,22 m detrás del enganche, y una lanza en A hasta ella, solo de forma: la figura no dibuja ninguna.
- **Anchos:** 2,50 m, como los acotan las figuras; 1,94 m en el automóvil y 3,00 m en el semirremolque largo.
- **Altura.** La guía no da el alto de sus vehículos (ver [alturas-vehiculos.md](alturas-vehiculos.md)). Por la regla del mantenedor (2026-12-21), cada uno toma el del vehículo común más alto de su clase en Australia, de la ficha de su fabricante, y sin una ficha legible, el que imprime un documento oficial de diseño de la región para un vehículo de diseño de su clase, redondeado hacia arriba al centímetro y sin pasar el máximo legal de la ADR 43/04, 4,3 m. Son altos de referencia:
  - los semirremolques, 4,3 m, el de los semirremolques de carga general de Freighter (de cortinas, frigorífico y furgón), también en sus tractos, como en la mayoría de los tractos de la biblioteca;
  - el remolque del automóvil, 3,18 m, el de la casa rodante Snowy River SRT-22;
  - el automóvil, solo y con remolque, 2,20 m, el del auto B99 del plan de distrito de Christchurch, con las mismas cinco medidas que el auto de diseño de Austroads de la AGRD Part 3 (Table C9.1, p. 372);
  - el vehículo de servicio, el camión o bus rígido, el bus rígido largo y el bus articulado, sin una ficha de fabricante legible: 3,48, 4,25, 3,89 y 3,31 m, los que imprime Auckland Transport para su camión de 8,3 m, su camión de 12,6 m, su autocar interurbano de 14,5 m y su bus articulado de 19,0 m (*Transport Design Manual – Vehicle Tracking Envelopes*, versión 2), redondeados hacia arriba;
  - el dolly del tren de carretera tipo I, 1,25 m, el de su quinta rueda, como los demás antetrenes de la biblioteca: el alto de las cajas no es el de un dolly.
- **Articulación: 70°,** el parámetro de los programas de la guía (p. 14), en cada articulación. Se fija, y la huella marca los tramos que lo pasan.
- **Esquinas:** vivas (chaflán 0). El frente curvo del automóvil, 0,15 m más corto en las esquinas que en el eje, y su cola, 0,05 m, quedan dentro del rectángulo.
- **Dos vehículos fuera de la ley australiana, como los da la guía:** el bus articulado mide 19 m, un metro más que el máximo legal de 18 m (ADR 43/04, cl. 6.1.1.2), y el semirremolque largo, 3,00 m de ancho, más que los 2,50 m que la ADR 43/04 permite a un remolque (cl. 6.2.6.1); la guía lo usa solo como vehículo de verificación (Table 2.3, p. 10) y no explica ninguno de los dos.
- **Dibujos:** el automóvil toma la forma del automóvil de 5,79 m de REDEVU, una Chevrolet Suburban, como el VP del DNIT, también con su remolque, que se dibuja como una casa rodante de tándem, de frente redondeado, con sus ventanas y su puerta a la izquierda, y con una lanza en A de 1,22 m del enganche a su caja, dentro del rectángulo de la guía; el vehículo de servicio, la del camión de 2 ejes de REDEVU, con la cabina hasta 0,82 m detrás de su eje delantero, como en aquel, la baranda lateral 0,27 m antes de su rueda trasera, las ruedas traseras simples, como las dibuja su figura, y, más bajo que el de REDEVU, con la cabina, el bastidor, el piso del furgón y las piezas a sus alturas en metros y el furgón hasta su propio alto; el camión o bus rígido, la del camión de 3 ejes de Corea, con su eje delantero retrasado y la cabina hasta 0,82 m detrás de él; el bus rígido largo, la del autobús rígido de 3 ejes de la Norma 3.1-IC; el bus articulado, la del de REDEVU; los dos tractos con semirremolque, la del vehículo articulado de la Norma 3.1-IC; los bitrenes y el tritrén, la del bitrén BT7 del DNIT, con la caja del primer semirremolque, o de los dos primeros, del largo que dibujan sus figuras (en el de 26 m, 8,02 m de sus 8,05); el tren de carretera tipo I, la del T3S2S1S2 del DG-2018, con su dolly de tándem. Cambian los colores.

### Cómo se comprueban

- `crates/steerline_engine/tests/published_radius.rs` pone, a giro máximo, el borde exterior del neumático delantero exterior de cada uno en el radio menor de sus plantillas, con hasta 1 mm por fuera.
- `crates/steerline_engine/tests/austroads.rs` comprueba el nombre, que termina en «(Austroads)», la clase, que es su nombre en la guía, el largo, el ancho y la altura de cada unidad, los ejes que dibuja la vista lateral, dónde va cada enganche, los 70° de cada articulación, que sus fuentes sean las de la norma, fuera de la prueba de la ADR 43/04, y lo que el B-double de 26 m barre de menos por seguir su figura.

### Lo que no se agregó

- **El A-triple (Type II road train) (53.4 m),** Figure 2.13, p. 6: tracto, tres semirremolques y dos dollies, seis unidades. Entra en una rama propia, que compruebe antes que el motor, la planta, la vista lateral, el modelo 3D y los cuadros aceptan seis unidades (decisión del mantenedor, 2026-12-21). Las pruebas de la biblioteca ya recorren uno de seis, el triple WB-33 de Alberta (abajo).

## Vehículos de diseño de Nueva Zelanda (RTS 18)

Recopilado el 2026-12-21. Fuente: Land Transport New Zealand, *New Zealand on-road tracking curves for heavy motor vehicles*, serie *Road and traffic guidelines*, RTS 18, agosto de 2007 (ISSN 1170-5337, ISBN 978-0-478-30910-2, en la portada). Tiene dos partes (p. 4): una guía de 20 páginas y 17 láminas a 1:250, *2007 on-road tracking curves*:
- pp. 6 a 10, «The design vehicles»: una figura acotada en milímetros de cada uno de sus cuatro vehículos de diseño, todos de 2500 mm de ancho, con una vista lateral y una foto que sirven para identificarlos (p. 6). Las láminas repiten las mismas cotas en su recuadro «DESIGN VEHICLE DIMENSIONS (mm)»;
- p. 9: las curvas del semirremolque se trazaron con 9,4 m del pivote al eje trasero equivalente, 0,9 m más que el máximo legal de entonces (8,5 m, nota 2), con el voladizo trasero «teórico» reducido en lo mismo, y esos 9,4 m solo valen marchando hacia adelante;
- p. 13: las curvas son de baja velocidad (bajo 20 km/h la velocidad no suele contar, nota 4), y la parte más adelantada de la carrocería guía el giro, con las ruedas directrices girando lo necesario;
- p. 14: las curvas siguen las partes más exteriores de la carrocería y no traen holgura: pide sumar al menos 0,5 m a cada lado;
- p. 15, Table 1: los radios de las láminas, de 10 a 25 m en el camión rígido mediano y de 12,5 a 25 m en los otros tres. Todo vehículo debe poder girar con 12,5 m de radio, como exige la ley, y solo el camión mediano tiene una lámina más cerrada;
- las láminas 1 a 17: los giros de 30°, 60°, 90°, 120°, 150° y 180° de un vehículo a uno de esos radios, con una flecha del centro del giro a la envolvente exterior, rotulada con el radio, y un recuadro que dice que la envolvente es el extremo de la carrocería, no la trayectoria de ninguna rueda. No dan velocidad, ángulo ni tope de dirección, tiempo de tope a tope, alturas, vías ni neumáticos.

Se agregan los cuatro, con «(RTS 18)» en su nombre. La guía reemplaza un documento parecido de octubre de 1995 (p. 4), y sus vehículos responden a la *Land Transport Rule: Vehicle Dimensions and Mass 2002*, Rule 41001 (p. 5): su semirremolque, de 18 m según el texto (pp. 8 y 12) y de 17,90 m según la figura y sus láminas, es anterior a los 19 m que la regla de 2016, vigente desde el 1 de febrero de 2017 (cl. 1.2(1), p. 1), admite para un tracto con semirremolque (*Land Transport Rule: Vehicle Dimensions and Mass 2016*, Rule 41001/2016, Schedule 2, p. 85). Para las combinaciones sin curva propia, la guía remite a las de sus vehículos (pp. 11 y 12): el bus urbano de dos ejes, de unos 11,3 m, usa la del camión rígido grande; el camión con remolque y los trenes A y B, la del semirremolque, y los rígidos de más de 11,5 m, la del bus de turismo.

| Id | Vehículo (figura) | Láminas | Ancho | Largo | Vol. del. | Entre ejes | Vol. tras. | Radios de sus láminas |
|---|---|---|---|---|---|---|---|---|
| `nz-rts18-camion-mediano` | Medium rigid truck (p. 6) | 1 a 5 | 2,50 | 8,00 | 1,25 | 5,00 | 1,75 | 10; 12,5; 15; 20 y 25 |
| `nz-rts18-camion-grande` | Large rigid truck (p. 7) | 6 a 9 | 2,50 | 11,50 | 1,30 | 6,40 + 1,40; 7,10 al centro del tándem | 2,40 | 12,5; 15; 20 y 25 |
| `nz-rts18-semirremolque` | Semi-trailer (p. 8) | 10 a 13 | 2,50 | 17,90 | 1,40 | tracto 3,70 + 1,40, pivote 0,30 detrás del primer eje motriz; semirremolque de 14,11, «8500*» del pivote al grupo, de cuatro ejes a 1,30 | 0,75 | 12,5; 15; 20 y 25 |
| `nz-rts18-bus-turismo` | Tour coach (p. 10) | 14 a 17 | 2,50 | 12,60 | 2,35 | 6,25 + 1,35; 6,70 a un eje equivalente | 2,65 | 12,5; 15; 20 y 25 |

Medidas en metros, de las figuras y de las láminas. «Entre ejes» da las cotas del eje delantero a cada eje trasero y la del eje equivalente que imprime la figura; el voladizo trasero va desde el último eje. La cola del tracto del semirremolque va 0,80 m detrás de su último eje motriz.

### Lo que la biblioteca deriva o supone

- **El radio, en la carrocería.** El radio de cada lámina lo recorre la esquina delantera exterior de la carrocería: la envolvente es la de la carrocería, y su arco exterior, en régimen, mide el radio rotulado, de −1,1 % a +1,1 % según la escala que se tome, el largo del vehículo o la barra de la lámina (lectura del dibujo, en las 17); si lo recorriera el centro del frente o la rueda delantera exterior, mediría de un 5 % a un 12 % más. Por decisión del mantenedor (2026-12-21), cada vehículo gira con el menor radio de sus propias láminas, 10 m el camión mediano y 12,5 m los otros tres, con la esquina delantera exterior de su planta sobre él (`BODY_ONLY`): δ = atan(L / (√(R² − (L + a)²) − w / 2)). Las láminas dibujan las plantas con esquinas vivas, así que ρ = 0 es la del propio vehículo de diseño, sin el frente redondeado de un bus real. Es el giro de esa lámina, no un tope: la RTS 18 no da ninguno, un vehículo real puede girar más cerrado (el tracto del semirremolque, a 12,5 m, gira solo 24,1°), y el ángulo menor es el del lado seguro.
- **Entre ejes: la que barre más hacia adentro.** Las láminas no siguen todas las cotas impresas (lectura del dibujo: un modelo cinemático, con la esquina delantera exterior sobre la envolvente exterior dibujada, ajustado a la envolvente interior de cada lámina, y la envolvente interior en régimen en las de 20 y 25 m). Por decisión del mantenedor (2026-12-21), en cada vehículo se toma, de la cota impresa y del ajuste a sus láminas, la que barre más hacia adentro:
  - el camión mediano, los 5,00 m impresos, que sus láminas confirman (de 4,95 a 5,05 m en régimen);
  - el camión grande, los 7,10 m impresos al centro del tándem, la regla de la biblioteca: sus láminas se trazaron como si su eje equivalente estuviera a unos 6,65 m (6,65 y 6,64 m en régimen, en las de 20 y 25 m), que con 12,5 m de radio barrería 0,389 m menos hacia adentro. A cambio, su cola barre menos hacia afuera que en sus láminas: a giro máximo desde recto, su esquina trasera exterior sale 0,505 m por fuera del costado, y con 6,65 m saldría 0,633 m, unos 0,13 m más;
  - el semirremolque, los 9,4 m del pivote al eje equivalente que fija el texto (p. 9) y que sus láminas confirman (9,40 y 9,36 m en régimen, en las de 20 y 25 m), y no el centro de su grupo de cuatro ejes, a 9,80 m del pivote, donde la biblioteca pone el eje de un grupo sin otra cota: con 9,80 m barrería más hacia adentro que sus láminas (en régimen, 0,25 m más con 20 m de radio y 0,18 m más con 25 m), pero la RTS 18 fija su eje en 9,4 m y sus curvas lo siguen. La guía advierte que esos 9,4 m, y el voladizo trasero que les corresponde, solo valen marchando hacia adelante (p. 9): Steerline no los corrige, y en la marcha atrás usa los mismos;
  - el bus de turismo, unos 7,2 m, el ajuste a sus láminas (de 7,20 a 7,30 m ajustando toda la envolvente interior, y 7,19 y 7,18 m en régimen, en las de 20 y 25 m), y no los 6,70 m impresos, 0,45 m detrás del eje motriz, ni los 6,925 m del centro de sus dos ejes traseros: con 12,5 m de radio barrerían 0,557 y 0,315 m menos hacia adentro. A cambio, su cola barre menos hacia afuera: a giro máximo desde recto, su esquina trasera exterior sale 0,557 m por fuera del costado; con los 6,70 m impresos saldría 0,702 m, unos 0,14 m más, y con 6,925 m, 0,636 m. Los 6,70 m coinciden con el eje trasero que la regla neozelandesa de 2016 da a dos ejes de los que uno tiene el doble de neumáticos, a dos tercios del camino del de menos neumáticos al de más (definición «Rear axis» (b)(ii), p. 75): el de arrastre, de ruedas simples, y el motriz, de gemelas, como los dibujan las láminas (lectura nuestra; la RTS 18 no lo dice).
- **Vías y neumáticos: medidos en el dibujo.** Ninguna figura da vías ni neumáticos. Por decisión del mantenedor (2026-12-21), se toman como valores derivados, medidos en la planta de partida de cada lámina, con el vehículo recto: del centro de la línea del costado a la cara interior de cada rueda, con el ancho impreso de 2500 mm entre las dos líneas de los costados como escala (±0,02 m). En cada eje se toma la mayor lectura de sus láminas, redondeada hacia arriba al centímetro, con la cara exterior de la rueda en el costado, como la dibujan las láminas (vía = 2,50 − neumático). Un par de ruedas gemelas cuenta como un solo neumático ancho por lado, como en la biblioteca; el eje trasero equivalente del bus lleva el par de su eje motriz, el más ancho, y su eje de arrastre, de neumáticos simples (de 0,259 a 0,294 m), se dibuja con él. No mueven ningún ángulo, que sale de la carrocería:

  | Id | Eje | Lecturas | Neumático | Vía |
  |---|---|---|---|---|
  | `nz-rts18-camion-mediano` | delantero | 0,266 a 0,285 | 0,29 | 2,210 |
  | | trasero, gemelas | 0,511 a 0,536 | 0,54 | 1,960 |
  | `nz-rts18-camion-grande` | delantero | 0,267 a 0,291 | 0,30 | 2,200 |
  | | tándem, gemelas | 0,514 a 0,536 | 0,54 | 1,960 |
  | `nz-rts18-semirremolque` | delantero del tracto | 0,274 a 0,300 | 0,30 | 2,200 |
  | | tándem motriz, gemelas | 0,516 a 0,537 | 0,54 | 1,960 |
  | | cuatro ejes del semirremolque, gemelas | 0,497 a 0,549 | 0,55 | 1,950 |
  | `nz-rts18-bus-turismo` | delantero | 0,261 a 0,286 | 0,29 | 2,210 |
  | | motriz, gemelas | 0,503 a 0,546 | 0,55 | 1,950 |

  En metros; las lecturas, en las láminas de cada vehículo.
- **Tándems y grupos.** Cada grupo de ejes se trata con un eje equivalente (arriba): en el centro del tándem del camión grande y del tracto, cuyos ejes van a 1,40 m; 1,55 m detrás del primer eje del grupo del semirremolque, de cuatro ejes a 1,30 m, y 0,95 m detrás del eje motriz del bus, cuyo eje de arrastre va 1,35 m detrás de este. La vista lateral, la planta y el modelo 3D dibujan cada eje donde lo acota la figura.
- **El semirremolque.** El tracto mide 1,40 + 3,70 + 1,40 + 0,80 = 7,30 m, la suma de sus cotas (la planta de las láminas lo dibuja de unos 7,2 m, bajo el semirremolque). El pivote va 0,30 m detrás del primer eje motriz, la cota que termina donde empieza la «8500*»: a 5,40 m del frente, 0,40 m delante del centro del tándem. El frente del semirremolque va 1,61 m delante del pivote, y su primer eje, 7,85 m detrás. La figura imprime «8500*» del pivote al punto medio de los dos primeros ejes del grupo, el máximo legal de entonces, y remite al texto, que da los 9,4 m.
- **Alturas.** Ninguna figura acota el alto (ver [alturas-vehiculos.md](alturas-vehiculos.md)). Por la regla del mantenedor (2026-12-21), sin una ficha de fabricante o carrocero neozelandesa legible, el camión grande y el bus toman, como alto de referencia, el que imprime Auckland Transport para sus vehículos de la misma clase (*Transport Design Manual – Vehicle Tracking Envelopes*, versión 2), redondeado hacia arriba al centímetro: 4,25 m (su camión de 11,5 m de dos ejes delanteros, VT0410) y 3,89 m (3,886 m de su autocar interurbano de 14,5 m, VT0303). El camión mediano toma el de su propio dibujo, medido a escala con su largo impreso: 3,76 m en la lámina 1 (3,75 m en la figura de la p. 6), más que los 3,471 m del camión de 8,3 m de Auckland Transport (lámina VT0102). Los demás altos dibujados quedan por debajo de los tomados. El semirremolque, en sus dos unidades, toma el máximo legal, 4,3 m (*Land Transport Rule: Vehicle Dimensions and Mass 2016*, Schedule 2, p. 86): los 4,371 m que imprime Auckland Transport para su semirremolque de comprobación de las mismas cotas de largo, aunque de 2,55 m de ancho (lámina VT0204, p. 13 del PDF), lo pasan.
- **Tiempo de tope a tope.** La RTS 18 no da ninguno: toman los 6 s de Austroads, como los demás vehículos de diseño cuya norma no lo da (ver [fuentes-tope-a-tope.md](fuentes-tope-a-tope.md)).
- **Articulación:** la figura del semirremolque no da un tope, así que no se fija.
- **Esquinas:** vivas (chaflán 0), como las dibujan las láminas.
- **Dibujos:** el camión mediano toma la forma del camión de 2 ejes de REDEVU, con los cascos del vehículo de servicio de Austroads en las mismas fracciones de su alto (la cabina, hasta 2,97 m, y el piso del furgón, a 1,19 m, quedan un 8 % más altos que en aquel), y la baranda lateral 0,27 m antes de su rueda trasera, como en REDEVU; el grande, la del SU-12 de AASHTO, con la baranda 0,18 m antes de su tándem y la caja del paso de rueda centrada sobre su eje delantero, como en el SU-12; el semirremolque, el tracto y el semirremolque del vehículo articulado de la Norma 3.1-IC, con los estanques y la caja de baterías del tracto 0,11 m antes de su tándem, como en el tracto del BT7 del DNIT; el bus de turismo, la del autobús rígido de 3 ejes de la Norma 3.1-IC. Cambian los colores.

### Cómo se comprueban

- `crates/steerline_engine/tests/published_radius.rs` pone, a giro máximo, la esquina delantera exterior de cada uno en el radio de su lámina, con hasta 1 mm por fuera (`BODY_ONLY`).
- `crates/steerline_engine/tests/rts18.rs` comprueba el nombre, que termina en «(RTS 18)», la clase, que es su nombre en la guía, el largo, el ancho y la altura de cada unidad, los ejes que dibuja la vista lateral, el pivote y los 9,4 m del semirremolque, y que cada uno gire con el ángulo del menor radio de sus láminas, redondeado hacia abajo. Y deja a la vista cuánto menos que con la batalla menor sale la cola del camión grande y la del bus de turismo, 0,13 y 0,14 m (`TAIL_SWINGS_LESS`).
- `crates/steerline_engine/tests/lock_to_lock.rs` comprueba que toman los 6 s de Austroads.

| Id | L | R | Ángulo | Eje trasero | Costado interior | Eje delantero |
|---|---|---|---|---|---|---|
| `nz-rts18-camion-mediano` | 5,00 | 10,0 | 37,330° | 6,556 | 5,306 | 8,245 |
| `nz-rts18-camion-grande` | 7,10 | 12,5 | 41,564° | 8,007 | 6,757 | 10,701 |
| `nz-rts18-semirremolque` | 4,40 | 12,5 | 24,129° | 9,823 | 8,573 | 10,763 |
| `nz-rts18-bus-turismo` | 7,20 | 12,5 | 46,572° | 6,815 | 5,565 | 9,914 |

L va del eje delantero al eje trasero equivalente (en el semirremolque, el del tracto). Radios del giro a tope, en régimen, en metros: del eje trasero equivalente, del costado interior de la unidad delantera (en el semirremolque, el del tracto; el semirremolque pasa más adentro) y del centro del eje delantero. Los ángulos van redondeados hacia abajo.

### Lo que no se agregó

- **Las combinaciones que la guía solo nombra** (pp. 11 y 12): el tren B de 20 m, el camión con remolque de 19 a 20 m, el tren A y el bus urbano de dos ejes de unos 11,3 m. No tienen figura ni láminas: la guía los remite a las curvas de sus vehículos.
- **El coche de turismo de 13,5 m con eje trasero direccional,** que una exención admitió (p. 10, nota 3): sin figura ni lámina.
- **Los vehículos de la guía de octubre de 1995,** que la RTS 18 reemplaza (p. 4): no se leyó.

## Vehículos tipo de Suecia (VGU)

Recopilado el 2026-12-21. Fuente: Trafikverket, *Vägars och gators utformning (VGU): Krav, Grundvärden*, publicación 2024:148, versión 2.0, de 16 de diciembre de 2026 (ISBN 978-91-8045-364-6). Las páginas son las del PDF:
- 3.2 «Motorfordon», p. 13, Tabell 3.3: sus 19 vehículos tipo («typfordon»), los valores básicos con que la VGU dimensiona secciones de vía, intersecciones y áreas de servicio;
- 3.2.1 «Geometri», p. 16, Tabell 3.4 y su texto: los ángulos de giro de las ruedas y el tiempo de tope a tope que se ponen en los programas de trayectorias, y cómo se calcularon los giros: los de los vehículos rígidos, con 42,5°; los de los articulados, en conducción normal, con 33°, que dan un radio interior mínimo («Rmin») de 10,0 m, sin que el remolque retroceda;
- 3.2.1.1 a 3.2.1.18 y sus Figurer 3.6 a 3.23, pp. 17 a 30: el largo, el ancho, el alto, los ejes, el radio de giro («vändradie») y la anchura de paso («körvidd») de cada uno, con su vista lateral acotada.

Se agregan 17 de los 19, con «(VGU)» en su nombre. El Lbn, «Tunga lastbilar och normalbussar», entra como dos: un camión de 4,5 m de alto y un bus urbano de 3,2 m, los dos altos que da su tabla. Son 18 vehículos:

| Id | Vehículo (nombre de la VGU) | Figura | Ancho | Largo | Vol. del. | Entre ejes | Enganches | Vol. tras. | Ángulo |
|---|---|---|---|---|---|---|---|---|---|
| `se-vgu-automovil` | Personbil P | 3.6 (p. 17) | 1,90 | 4,90 | 1,00 | 2,80 | — | 1,10 | 41,513° |
| `se-vgu-automovil-casa-rodante` | Personbil med husvagn Ph | 3.7 (p. 18) | 1,90 / 2,50 | 13,30 | 0,80 | 2,90 + 4,85 | +1,20 | 3,55 | 33,000° |
| `se-vgu-minibus` | Minibuss Lbm | 3.8 (p. 19) | 2,20 | 7,00 | 1,40 | 3,80 | — | 1,80 | 41,437° |
| `se-vgu-camion-cisterna` | Oljebil, sopbil Los | 3.9 (p. 19) | 2,55 | 9,40 | 1,40 | 5,10 | — | 2,90 | 38,883° |
| `se-vgu-camion-pesado` | Tunga lastbilar och normalbussar Lbn | 3.10 (p. 20) | 2,55 | 12,00 | 2,60 | 6,00 | — | 3,40 | 40,224° |
| `se-vgu-bus-urbano` | Tunga lastbilar och normalbussar Lbn | 3.10 (p. 20) | 2,55 | 12,00 | 2,60 | 6,00 | — | 3,40 | 40,224° |
| `se-vgu-bus-largo` | Förlängd normalbuss Bf | 3.11 (p. 20) | 2,55 | 13,00 | 2,80 | 6,50 | — | 3,70 | 42,500° |
| `se-vgu-bus-3-ejes` | Boggibuss Bb | 3.12 (p. 21) | 2,55 | 15,00 | 2,60 | 7,30 | — | 5,10 | 40,247° |
| `se-vgu-bus-3-ejes-direccional` | Boggibuss Bbsa | 3.13 (p. 21) | 2,55 | 15,00 | 2,60 | 6,90 | — | 5,50 | 42,239° |
| `se-vgu-bus-articulado` | Ledbuss Bl | 3.14 (p. 22) | 2,55 | 18,00 | 2,80 | 5,10 + 5,00 | +2,20 | 2,90 | 33,000° |
| `se-vgu-semirremolque` | Lastbil med påhängsvagn eller släpvagn Lps | 3.15 (p. 22) | 2,60 | 16,00 | 1,40 | 3,40 + 9,75 | −0,16 | 1,61 | 33,000° |
| `se-vgu-camion-forestal` | Skogsbil Ls | 3.16 (p. 23) | 2,55 | 24,00 | 1,40 | 5,30 + 3,00 + 9,30 | +2,90 y 0 | 2,10 | 33,000° |
| `se-vgu-tractor-agricola` | Traktor med släp Ts | 3.17 (p. 24) | 2,85 | 13,30 | 1,70 | 3,00 + 5,45 | +0,60 | 2,55 | 33,000° |
| `se-vgu-tren-modular-25` | Lastbil med släpvagn av modultyp Lmod | 3.19 (p. 26) | 2,60 | 25,25 | 1,40 | 5,60 + 3,36 + 7,80 | +2,89 y 0 | 4,20 | 33,000° |
| `se-vgu-tren-modular-34` | Lastbil med släpvagn av modultyp Lmodf, förlängd | 3.20 (p. 27) | 2,60 | 34,50 | 1,40 | 5,70 + 3,50 + 7,37 + 7,70 | +3,20, 0 y +1,23 | 4,40 | 33,000° |
| `se-vgu-cama-baja` | Specialfordon Lspec | 3.21 (p. 28) | 2,60 | 19,00 | 1,40 | 3,40 + 11,86 | −0,16 | 2,50 | 33,000° |
| `se-vgu-bomberos-escala` | Utryckningsfordon Lu | 3.22 (p. 29) | 1,85 la escala / 2,55 | 14,30 | 3,60 | 6,90 | — | 3,80 | 39,452° |
| `se-vgu-quitanieves` | Driftfordon Ldrift | 3.23 (p. 30) | 3,70 | 10,95 | 2,85 | 5,90 | — | 2,20 | 42,500° |

Medidas en metros, de las figuras y sus tablas. «Entre ejes» va del eje delantero al eje trasero, o donde la VGU pone el centro de su tándem («boggiens teoretiska tyngdpunkt»), y, en cada unidad arrastrada, de su pivote o su enganche a su eje equivalente. «Enganches» da dónde va cada uno, desde el eje equivalente de la unidad que tira: por delante (−) o por detrás (+). El voladizo trasero es el de la última unidad, desde su eje equivalente. El ángulo es el del modelo.

### Lo que la biblioteca deriva o supone

- **El radio, en la carrocería.** La VGU no dice qué punto recorre su radio de giro. Lo dicen sus propias cotas: con la esquina delantera exterior de la carrocería sobre él, la anchura de paso de un vehículo rígido queda a lo más medio metro bajo la impresa, que la VGU redondea al medio metro de arriba (salvo en el cisterna, 0,55 m, véase abajo), y sale exacta en las dos que da al decímetro (3,39 m en el automóvil y 5,89 m en el carro de bomberos, frente a 3,4 y 5,9 m); con la rueda delantera exterior sobre él quedaría de 0,75 a 2,80 m por debajo, con giros de 33° a 36°, lejos de los 42,5° de la norma. La p. 16 compara el diámetro de giro con dar la vuelta entre dos aceras («mellan två trottoarer»), lo que haría pensar en la rueda; pero con los 42,5° la rueda del Lbn pasaría a 9,86 m y su esquina a 11,63 m, y el radio impreso es 12,0 m. Así que su única cifra es de la carrocería (`BODY_ONLY`).
- **Los rígidos: el menor de dos ángulos,** los 42,5° con que la VGU calcula sus giros y el que pone esa esquina, viva, sobre el radio impreso: δ = atan(L / (√(R² − (L + a)²) − w / 2)), con L la distancia entre ejes, a el voladizo delantero, w el ancho y R el radio. Manda el segundo en todos menos en dos, el bus largo (Bf) y el quitanieves (Ldrift), cuya esquina, con 42,5°, pasa a 12,51 y 12,05 m, por fuera de los 12,5 y 12,0 m impresos.
- **Los articulados: 33°,** el ángulo de la conducción normal. La VGU deja 40° para analizar toda la capacidad de giro, y da 41,25° como media del tope real (Tabell 3.4). Se toma el menor, del lado seguro. Su radio impreso no es el de ese ángulo: es la anchura de paso más los 10,0 m del radio interior mínimo. En un giro en régimen con el costado interior del conjunto en 10,0 m, la esquina más lejana del modelo pasa a 0,04 a 0,32 m del radio impreso (tabla de abajo). El bus articulado (Bl) es distinto: imprime 12,0 m con 7 m de paso, y es lo que da el modelo a 33°, 12,07 y 6,90 m. Los 33° son los de un giro corto, como el de una intersección: solo ese bus y el tren modular de 25,25 m los sostienen en un círculo; en uno más largo, las últimas unidades de los otros seis se cerrarían hacia el centro, y la VGU supone que el remolque no retrocede («släpet inte tillåts backa vid svängningsrörelsen»).
- **Una anchura de paso que el modelo no alcanza,** por algo más que el redondeo: la del cisterna (Los), 5,5 m. Es la de los 42,5° (5,15 m) redondeada al medio metro de arriba, pero con ese ángulo su esquina pasaría a 9,44 m, por dentro de los 10,0 m del radio, que manda: 4,95 m, 0,55 m menos.
- **Ejes equivalentes, donde los pone la VGU.** Los tándems traseros de sus camiones, tractos y buses llevan su centro («boggiens teoretiska tyngdpunkt») a 5,10 m del eje delantero en el cisterna, 7,30 m en el Bb, 3,40 m en los dos tractos, 5,30 m en el forestal, 5,60 y 5,70 m en los modulares y 5,90 m en el quitanieves: solo en este último es el punto medio de los dos ejes; en los demás queda 0,05 a 0,25 m delante de él. La VGU explica el del Bb: cuando solo es motriz el primer eje del tándem, queda a un tercio de la distancia entre los dos (p. 21). En el Bbsa, cuyo último eje es de dirección forzada, va sobre el motriz, a 6,90 m. Los remolques llevan el suyo en el centro de sus ejes, donde lo acotan las figuras. La vista lateral, la planta y el modelo 3D dibujan cada eje donde lo acota la figura.
- **El «link» del tren de 34,50 m (Lmodf), con sus tres ejes fijos.** Es el semirremolque del medio, con la quinta rueda del último detrás de su caja. Sus dos primeros ejes son fijos y el tercero, direccional, pero la VGU no dice cómo dirige: se cuenta como fijo, y su eje equivalente va en el centro de los tres, a 7,37 m del pivote, del lado seguro. Entre los dos fijos, la anchura de paso saldría 0,64 m menor que la impresa, más de lo que explica un redondeo; así, 0,22 m.
- **Cotas que no cierran su largo.** Las del tracto con semirremolque (Lps) suman 16,04 m y las del tren de 34,50 m, 34,40 m, por el redondeo al decímetro. Manda el largo total de la tabla, 16,0 y 34,5 m, y la cola, que no cambia el corredor de las ruedas, cierra la suma.
- **Lo que las figuras dibujan sin acotar,** leído en ellas con sus cotas como escala: el frente de la caja del remolque forestal, 1,83 m delante del centro de su bogie; el enganche del camión modular (Lmod), 0,26 m dentro de su cola, y el frente de su semirremolque, 1,96 m delante del pivote; el frente del «link», 1,66 m delante del suyo; el de la cama baja, 1,07 m delante del suyo; la cola del tractor agrícola, a 5,83 m del frente, y la caja de su remolque, que empieza a 6,78 m. Los antetrenes y el bogie forestal llegan hasta el borde de los neumáticos de su segundo eje, 1,15 m detrás de su centro, con ejes a 1,30 m y neumáticos de 1,00 m. El fuelle del bus articulado, que la figura dibuja con dos escalas distintas (de 1,02 a 1,60 m), se toma de 1,00 m, la mitad a cada lado de la unión, para que las carrocerías salgan más largas.
- **Una planta por partes.** El carro de bomberos lleva delante la escala, de 1,85 m de ancho, que sale 1,80 m de la carrocería, de 2,55 m. El radio lo recorre la esquina de la carrocería; la de la escala pasa a 14,03 m, 1,03 m por fuera: es el ancho libre de 1,1 m que la VGU pide además para el equipamiento alto.
- **El quitanieves, de 3,70 m en todo el largo.** Es el ancho de su hoja plegada, y así lo cuenta la VGU en la anchura de paso que imprime, 7,5 m: el modelo barre 7,46 m, y con los 2,60 m del camión que va detrás de la hoja barrería 6,91 m. Cada costado del camión se calcula así 0,55 m más afuera que el real, y al entrar a tope en un giro la cola se sale hasta 0,29 m de la línea de la hoja, lo que el camión real no hace, del lado seguro. Los dibujos llevan la hoja, su soporte (1,08 m de ancho, leídos en la planta de la figura) y el camión con sus anchos.
- **El automóvil de la casa rodante (Ph)** toma el ancho y el alto del automóvil tipo P, con el que la VGU lo compara: la tabla del Ph solo da los del conjunto, que son los de la casa rodante. La lanza va delante de su caja, que empieza 1,10 m detrás del enganche.
- **Vías y neumáticos.** La VGU no los da, ni dibuja las ruedas en planta. Se pone el borde exterior de cada rueda en el costado, con un neumático de 0,30 m, como en los vehículos de REDEVU. En el tractor agrícola se toman los de un tractor y un remolque de ese tamaño, de sus fabricantes: 540/65R28 y 650/65R38 (John Deere, Serie 6M) y 500/60R22,5 (Pronar T669), de 0,54, 0,65 y 0,50 m.
- **Alturas.** Las que imprime la VGU, de 1,7 a 4,5 m (ver [alturas-vehiculos.md](alturas-vehiculos.md)), también en los buses: la figura los dibuja más altos, pero es la misma para el de 12 y el de 13 m, sin escala. Solo tres se miden en su figura, a la escala de su largo: el minibús, 2,86 m, porque los 2,0 m de su tabla no alcanzan para un minibús de 7 m, y el remolque del tractor agrícola, 2,95 m, y la cama baja vacía, 2,86 m, porque la tabla da un solo alto, el del conjunto. Los antetrenes y el bogie forestal toman los 1,25 m de los demás de la biblioteca.
- **Tiempo de tope a tope.** Los camiones y los buses ofrecen el de la VGU: 7,4 s los rígidos y 7 s los articulados (ver [fuentes-tope-a-tope.md](fuentes-tope-a-tope.md)).
- **Articulación:** la VGU no da un tope, así que no se fija.
- **Esquinas:** vivas (chaflán 0). Las figuras son vistas laterales, y la planta del quitanieves las dibuja vivas.
- **Dibujos:** el automóvil, solo y con la casa rodante, toma la forma del Toyota Highlander de la biblioteca, y la casa rodante es de tándem, con la puerta a la derecha; el minibús, la del Fuso Rosa; el bus urbano y el largo, la del Yutong E12; el articulado, la del de REDEVU, y los dos de tres ejes, la del autobús rígido de 3 ejes de la Norma 3.1-IC. Los camiones y los tractos llevan la forma común de los camiones de diseño de la biblioteca. Tienen dibujo propio el cisterna, con su estanque; el forestal, con las trozas entre sus estacas; la cama baja, vacía, como en su figura; el tractor agrícola, con su elevador frontal y su remolque de volteo; el carro de bomberos, con la escala plegada, y el quitanieves, con la hoja plegada.

### Cómo se comprueban

- `crates/steerline_engine/tests/published_radius.rs` pone la esquina delantera exterior de la carrocería de cada vehículo rígido, a giro máximo, en su radio impreso, con hasta 1 mm por fuera, o por fuera de él donde mandan los 42,5°, y comprueba que ninguno gire más que el ángulo de la VGU: 42,5° los rígidos y 33° los articulados (`DESIGN_ANGLE`).
- `crates/steerline_engine/tests/vgu.rs` comprueba el nombre, que termina en «(VGU)», la clase, que es su nombre en la norma, el largo, el ancho y la altura de cada unidad, los ejes que dibuja la vista lateral, dónde va cada enganche, y el radio y la anchura de paso de esta tabla:

| Id | Giro del modelo | Radio impreso | Radio del modelo | Anchura de paso impresa | Anchura del modelo |
|---|---|---|---|---|---|
| `se-vgu-automovil` | a tope | 5,6 | 5,60 | 3,4 | 3,39 |
| `se-vgu-automovil-casa-rodante` | interior en 10,0 m | 13,5 | 13,65 | 3,5 | 3,65 |
| `se-vgu-minibus` | a tope | 7,5 | 7,50 | 4,5 | 4,30 |
| `se-vgu-camion-cisterna` | a tope | 10,0 | 10,00 | 5,5 | 4,95 |
| `se-vgu-camion-pesado` | a tope | 12,0 | 12,00 | 6,5 | 6,18 |
| `se-vgu-bus-urbano` | a tope | 12,0 | 12,00 | 6,5 | 6,18 |
| `se-vgu-bus-largo` | a tope | 12,5 | 12,51 | 7,0 | 6,69 |
| `se-vgu-bus-3-ejes` | a tope | 14,0 | 14,00 | 7,0 | 6,65 |
| `se-vgu-bus-3-ejes-direccional` | a tope | 13,0 | 13,00 | 7,0 | 6,68 |
| `se-vgu-bus-articulado` | a tope | 12,0 | 12,07 | 7,0 | 6,90 |
| `se-vgu-semirremolque` | interior en 10,0 m | 17,0 | 16,96 | 7,0 | 6,96 |
| `se-vgu-camion-forestal` | interior en 10,0 m | 17,0 | 17,26 | 7,0 | 7,26 |
| `se-vgu-tractor-agricola` | interior en 10,0 m | 15,0 | 14,83 | 5,0 | 4,83 |
| `se-vgu-tren-modular-25` | interior en 10,0 m | 17,0 | 16,68 | 7,0 | 6,68 |
| `se-vgu-tren-modular-34` | interior en 10,0 m | 18,5 | 18,28 | 8,5 | 8,28 |
| `se-vgu-cama-baja` | interior en 10,0 m | 18,5 | 18,32 | 8,5 | 8,32 |
| `se-vgu-bomberos-escala` | a tope | 13,0 | 13,00 | 5,9 | 5,89 |
| `se-vgu-quitanieves` | a tope | 12,0 | 12,05 | 7,5 | 7,46 |

En metros, en un giro en régimen; en el carro de bomberos, los de su carrocería, sin la escala.

### Lo que no se agregó

- **La cosechadora con su cabezal en un remolque (S),** 3.2.1.13, p. 25: gira con las ruedas traseras, y Steerline admite la dirección solo trasera en un vehículo de una sola unidad rígida.
- **La moto y el ciclomotor (Mc, Mop),** 3.2.1.19, p. 31: la VGU solo les da el largo y el ancho, sin ejes ni giro.
- **El quitanieves con la hoja desplegada,** de 4,5 m: la VGU solo da el giro con la hoja plegada (p. 30).
- **Los buses de la Figur 3.5 (p. 14) que no están entre los 19:** la figura los da como ejemplos.

## Vehículos de diseño de Finlandia (Väylävirasto)

Recopilado el 2026-12-21. Fuente: Väylävirasto, *Tasoliittymien suunnittelu*, Väyläviraston ohjeita 6/2026, de 28 de enero de 2026, vigente desde el 1 de febrero de 2026. Reemplaza a la guía de intersecciones anterior (TIEH 2100001-01) y a parte de la de combinaciones largas (Väyläviraston ohjeita 22/2020). Las páginas son las que imprime la guía, que coinciden con las del PDF:
- 3.1.1 «Mitoitusajoneuvot», pp. 14 a 16: la Taulukko 1, qué vehículos reales cubre cada uno, y la Kuva 2, su vista lateral acotada, con su largo, su ancho y su alto;
- 3.1.2 «Ajotavat ja ajouramallit», p. 17: el radio de giro de cada uno se mide en el centro de su eje delantero («kääntösäteet etuakselin keskelle»), y la Taulukko 2 da dos: el del modo de conducción A, con holgura, y el de los modos B a D, cercano al mínimo con que el vehículo gira sin detenerse;
- Liite 18, pp. 198 a 209 del PDF: las plantillas de giro del automóvil, el camión, el bus y el camión modular, a 1:500 y a 1:200.

Se agregan los seis, con «(Väylävirasto)» en su nombre:

| Id | Vehículo (nombre de la guía) | Ancho | Largo | Vol. del. | Entre ejes | Enganches | Vol. tras. | Radio A | Radio B–D | Ángulo |
|---|---|---|---|---|---|---|---|---|---|---|
| `fi-vayla-automovil` | Henkilöauto (Ha) | 1,80 | 5,00 | 0,80 | 2,90 | — | 1,30 | 8 | 6 | 28,903° |
| `fi-vayla-camion` | Kuorma-auto (Ka) | 2,60 | 8,00 | 1,50 | 4,70 | — | 1,80 | 10 | 8 | 35,980° |
| `fi-vayla-bus` | Linja-auto (La) | 2,55 | 13,50 | 2,70 | 7,00 | — | 3,80 | 12 | 10 | 44,427° |
| `fi-vayla-tren-modular` | Moduulirekka (Kam) | 2,60 | 25,25 | 1,40 | 6,25 + 3,45 + 8,15 | +3,25 y 0 | 2,75 | 12 | 10 | 38,682° |
| `fi-vayla-camion-remolque` | Perävaunullinen kuorma-auto (Kap) | 2,60 | 30,60 | 1,46 | 7,09 + 3,60 + 9,50 | +4,05 y 0 | 4,90 | 13 | 11 | 40,132° |
| `fi-vayla-semirremolque-remolque` | Perävaunullinen kuorma-auto (Kapp+p) | 2,60 | 34,50 | 1,40 | 4,10 + 8,38 + 3,70 + 7,47 | −0,53, +5,45 y 0 | 4,53 | 13 | 11 | 21,884° |

Medidas en metros, de la Kuva 2. «Entre ejes» va del eje delantero al centro del grupo de ejes traseros, y, en cada unidad arrastrada, de su pivote o su enganche a su eje equivalente. «Enganches» da dónde va cada uno, desde el eje equivalente de la unidad que tira: por delante (−) o por detrás (+). El voladizo trasero es el de la última unidad, desde su eje equivalente.

### Lo que la biblioteca deriva o supone

- **El radio, en el centro del eje delantero, y el de los modos B a D.** Es donde lo mide la guía, así que δ = asen(L / R), con L la distancia entre ejes y R el radio (`AT_STEER_AXLE_CENTRE`). Se toma el menor que da: el del modo A deja holgura para girar con soltura. No es el tope de las ruedas, que la guía no da.
- **Los tres conjuntos no sostienen ese círculo.** Su radio es el de un giro corto, como el de una intersección: en uno más largo, las últimas unidades se cerrarían hacia el centro.
- **Ejes equivalentes, donde los acota la guía.** En el centro de cada tándem y de cada bogie; en el segundo de los tres ejes traseros del remolque del Kap, y en el punto medio de los dos primeros ejes del semirremolque de cuatro del Kapp+p y de los tres traseros de su remolque, con los demás detrás.
- **Lo que la figura dibuja sin acotar,** leído en ella con sus cotas como escala: dónde terminan la caja del camión, el bastidor del tracto y el semirremolque, y dónde empieza la caja de cada remolque. El bogie delantero de cada remolque llega hasta el borde de los neumáticos de su segundo eje, 1,19 m detrás de su centro, con ejes a 1,37 m, los de la figura del Kam, y neumáticos de 1,00 m.
- **Vías y neumáticos.** La guía no los da y su figura solo dibuja la vista lateral: se pone el borde exterior de cada rueda en el costado, con un neumático de 0,30 m, como en los vehículos de REDEVU.
- **Alturas.** Los 4,4 m que imprime la guía en todos sus vehículos pesados, también en el bus. El automóvil toma 1,50 m, los de su propio dibujo a la escala de su largo, y no los 1,35 m que imprime (ver [alturas-vehiculos.md](alturas-vehiculos.md)). Los bogies delanteros toman los 1,25 m de los demás de la biblioteca.
- **Articulación:** la guía no da un tope, así que no se fija.
- **Tiempo de tope a tope:** la guía no da ninguno; toman los 6 s de Austroads.
- **Esquinas:** vivas (chaflán 0).
- **Dibujos:** el automóvil toma la forma del sedán de 4,68 m de REDEVU; el bus, la del autocar BUS-12 de AASHTO; el camión y los tres conjuntos, la forma común de los camiones de diseño de la biblioteca, con el bogie delantero de cada remolque como los demás antetrenes de dos ejes.

### Cómo se comprueban

- `crates/steerline_engine/tests/published_radius.rs` pone, a giro máximo, el centro del eje delantero de cada uno en el radio de los modos B a D.
- `crates/steerline_engine/tests/vayla.rs` comprueba el nombre, que termina en «(Väylävirasto)», la clase, que es su nombre en la guía, el largo, el ancho y la altura de cada unidad, los ejes que dibuja la vista lateral, dónde va cada enganche, y la anchura de paso en el giro de 200 gon (180°), con el centro del eje delantero en su círculo, frente a la de las plantillas de la guía a 1:200 (Kuvat 6, 8, 10 y 12 del Liite 18), leída con la barra de 10 m que dibuja cada una:

| Id | Plantilla | Radio | Anchura leída | Anchura del modelo |
|---|---|---|---|---|
| `fi-vayla-automovil` | Kuva 12 | 6 | 2,7 | 2,82 |
| `fi-vayla-camion` | Kuva 10 | 8 | 4,8 | 4,74 |
| `fi-vayla-bus` | Kuva 8 | 10 | 6,9 | 6,80 |
| `fi-vayla-tren-modular` | Kuva 6 | 10 | 9,7 | 9,66 |

En metros. La prueba admite 0,10 m menos: la mitad del decímetro a que se lee, y los 0,05 m que mide a esa escala el trazo de la plantilla. Admite 0,15 m más, por el automóvil, cuya planta lleva las esquinas vivas. Además, puesto el modelo sobre cada plantilla (lectura del dibujo), el borde interior del bus coincide con el dibujado, a menos de 5 cm en todo el giro, y el del camión modular queda hasta 0,2 m más adentro, del lado seguro. La guía no trae plantillas de los dos conjuntos más largos, el Kap y el Kapp+p («ei HCT»): su giro no se pudo comparar.

## Vehículos de diseño de Polonia (WR-D-31-1)

Recopilado el 2026-12-21. Fuente: Ministerstwo Infrastruktury, *Wytyczne projektowania skrzyżowań drogowych. Część 1: Wymagania podstawowe*, WR-D-31-1, versión 01, recomendada por el ministro el 30 de noviembre de 2022 y vigente desde ese día. Es de uso voluntario, como las demás directrices WR-D (p. 2), pero los tipos de vehículo de su tabla son los que admiten las normas técnicas polacas («dopuszczone w przepisach techniczno-budowlanych»). Las páginas son las del PDF:
- 5.4 «Pojazdy miarodajne», p. 25, Tab. 5.4.1: el largo, el ancho y los radios de cada uno de sus nueve vehículos: el exterior mínimo de giro («minimalny zewnętrzny promień skrętu»), el exterior y el interior de su corredor («korytarz wyjściowy ruchu») y el de proyecto;
- el anexo «Szablony do wyznaczania korytarzy ruchu pojazdów», láminas Z.1 a Z.9, pp. 63 a 71: la planta de cada uno, con sus ruedas dibujadas y su largo y su ancho acotados, y su giro de 180°. La leyenda dice qué recorre cada radio: las ruedas («śladu kół») el mínimo de giro y la carrocería («obrys pojazdu») el del corredor.

Se agregan los nueve, con «(WR-D-31-1)» en su nombre:

| Id | Vehículo (símbolo) | Lámina | Ancho | Largo | Vol. del. | Entre ejes | Enganches | Vol. tras. | Radio mínimo | Corredor | Ángulo |
|---|---|---|---|---|---|---|---|---|---|---|---|
| `pl-wrd31-automovil` | Pojazd osobowy (PO) | Z.1 (p. 63) | 1,90 | 5,10 | 0,90 | 3,00 | — | 1,20 | 7,35 | 7,75 / 4,85 | 27,512° |
| `pl-wrd31-camion-municipal` | Pojazd komunalny (np. śmieciarka) (PK) | Z.2 (p. 64) | 2,55 | 9,90 | 1,52 | 4,78 | — | 3,60 | 9,15 | 10,00 / 5,75 | 36,216° |
| `pl-wrd31-semirremolque` | Pojazd ciężarowy z naczepą (PN) | Z.3 (p. 65) | 2,55 | 16,50 | 1,43 | 3,81 + 7,75 | −0,74 | 4,25 | 12,00 | 12,50 / 6,00 | 20,660° |
| `pl-wrd31-camion` | Pojazd ciężarowy bez przyczepy (PP0) | Z.4 (p. 66) | 2,55 | 12,00 | 1,51 | 6,80 | — | 3,69 | 11,00 | 11,80 / 6,00 | 42,691° |
| `pl-wrd31-camion-remolque` | Pojazd ciężarowy z przyczepą (PP1) | Z.5 (p. 67) | 2,55 | 18,75 | 1,29 | 5,55 + 2,29 + 5,51 | +2,91 y 0 | 1,20 | 12,25 | 12,75 / 6,75 | 29,916° |
| `pl-wrd31-tractor-agricola` | Ciągnik rolniczy z dwiema przyczepami (CR2) | Z.6 (p. 68) | 2,55 | 22,00 | 1,02 | 2,48 + 2,90 + 5,01 + 2,90 + 5,00 | +0,90, 0, +0,59 y 0 | 1,20 | 7,25 | 7,50 / — | 24,125° |
| `pl-wrd31-bus-2-ejes` | Autobus dwuosiowy (A2) | Z.7 (p. 69) | 2,55 | 13,50 | 2,70 | 7,00 | — | 3,80 | 10,50 | 12,00 / 5,00 | 46,897° |
| `pl-wrd31-bus-3-ejes` | Autobus trzyosiowy (A3) | Z.8 (p. 70) | 2,55 | 15,00 | 2,60 | 7,95 | — | 4,45 | 10,50 | 12,00 / 4,50 | 54,916° |
| `pl-wrd31-bus-articulado` | Autobus przegubowy (AP) | Z.9 (p. 71) | 2,55 | 18,75 | 2,35 | 6,20 + 5,00 | +2,70 | 2,50 | 12,00 | 13,35 / 7,00 | 34,565° |

Medidas en metros. El largo, el ancho y los radios son los de la tabla (el corredor, exterior e interior), y lo demás se lee en las láminas. «Entre ejes» va del eje delantero al eje trasero, o al centro del grupo de ejes traseros, y, en cada unidad arrastrada, de su pivote o su enganche a su eje equivalente. «Enganches» da dónde va cada uno, desde el eje equivalente de la unidad que tira: por delante (−) o por detrás (+). El voladizo trasero es el de la última unidad.

### Lo que la biblioteca deriva o supone

- **Los ejes y los enganches, leídos en las láminas.** La tabla solo da el largo y el ancho. Las láminas son imágenes, de 2 a 3 cm por píxel, y dibujan las ruedas, el pivote, las lanzas y las cajas: se leen con el largo impreso como escala, a ±0,02 m.
- **El radio mínimo, en el borde exterior del neumático.** Lo recorren las ruedas, según la leyenda, y las láminas las dibujan con su cara exterior en el costado: δ = atan(L / (√(R² − L²) − w / 2)). La tabla da también el radio exterior del corredor, que recorre la carrocería y daría un ángulo mayor en los nueve: se toma el menor de los dos. La esquina delantera exterior pasa así, en un giro en régimen, de 0,01 a 0,58 m por fuera del corredor.
- **El corredor.** En el giro de 180° de las láminas, el modelo barre el ancho del corredor de la tabla o más, con 5 cm de tolerancia, porque la tabla da sus dos radios redondeados a 0,05 m. En el automóvil, el recolector, el semirremolque y el bus articulado, el borde interior queda más adentro que el de la tabla, hasta 0,47 m; en los dos camiones de carga y los buses de dos y de tres ejes, de 0,09 a 0,48 m más afuera, con todo el corredor corrido hacia fuera, por el ángulo menor.
- **El ancho del automóvil: 1,90 m,** el que acota su lámina y mide su dibujo, y no los 1,85 m de la tabla (lado seguro).
- **Tándems y ejes triples: un eje equivalente en su centro.** También en el bus de tres ejes: la lámina dibuja iguales los dos ejes de su tándem, con ruedas gemelas, y no dice que el último sea direccional; con el giro sobre el primero, el borde interior pasaría a 5,26 m, más lejos de los 4,50 m de la tabla que los 4,79 m del modelo.
- **Vías y neumáticos,** también leídos en las láminas: el mayor de cada grupo, redondeado hacia arriba al centímetro, con su cara exterior en el costado, y cada par de gemelas como un solo neumático ancho.
- **Colas y bogies.** El bastidor del tracto, que su lámina dibuja solo hasta el eje trasero, llega hasta el borde de sus neumáticos, 0,57 m detrás. El eje delantero direccional de cada remolque, con su lanza, es una unidad, que termina en el borde de sus neumáticos, 0,51 m detrás.
- **El tractor agrícola con dos remolques** no sostiene el círculo de su radio: los remolques se cerrarían hacia el centro, y por eso la tabla no le da radio interior.
- **Alturas.** Las directrices no las dan (ver [alturas-vehiculos.md](alturas-vehiculos.md)). Por la regla del mantenedor (2026-12-21), cada uno toma la del vehículo común más alto de su clase que se vende en Polonia, de la ficha de su fabricante: 1,94 m el automóvil (Toyota Land Cruiser), 3,50 m el recolector (FAUN Variopress), 2,98 m el tractor (John Deere 6M), 3,25 m sus remolques (Pronar T680P) y 3,40 m el bus articulado (Solaris Urbino 18). Los buses de dos y de tres ejes llegan a 4,00 m, el máximo legal, como el Scania Irizar i8, un autocar de un piso que se ofrece con dos y con tres ejes; y los camiones y el semirremolque también, porque sus carroceros los ofrecen hasta ese alto (Schwarzmüller, Schmitz Cargobull y Krone). Los ejes delanteros de los remolques toman 1,25 m.
- **Articulación:** las directrices no dan un tope, así que no se fija.
- **Tiempo de tope a tope:** no dan ninguno; toman los 6 s de Austroads.
- **Esquinas:** vivas (chaflán 0), como las dibujan las láminas.
- **Dibujos:** el automóvil toma la forma del Toyota Land Cruiser de la biblioteca; el bus de dos ejes, la del autocar BUS-12 de AASHTO; el de tres, la del autobús rígido de 3 ejes de la Norma 3.1-IC; el articulado, la del de REDEVU; los camiones y el tracto, la forma común de los camiones de diseño de la biblioteca. Tienen dibujo propio el recolector, con su compactador, y el tractor agrícola, con dos plataformas de pacas.

### Cómo se comprueban

- `crates/steerline_engine/tests/published_radius.rs` pone, a giro máximo, el borde exterior del neumático delantero exterior de cada uno en su radio exterior mínimo, con hasta 1 mm por fuera.
- `crates/steerline_engine/tests/wrd31.rs` comprueba el nombre, que termina en «(WR-D-31-1)», la clase, que es su nombre en la tabla, el largo, el ancho y la altura de cada unidad, los ejes que dibuja la vista lateral, dónde va cada enganche, y que en el giro de 180°, con el centro del eje delantero en su círculo, la esquina delantera exterior no pase por dentro del corredor de la tabla ni el ancho barrido sea menor que el suyo, salvo en el tractor agrícola, cuya fila no da radio interior.

### Lo que no se agregó

- **El vehículo de las vías de interés para la defensa,** de 25,03 m por 3,672 m (p. 26): solo tiene su largo, su ancho y sus radios, sin lámina de la que leer sus ejes.

## Vehículos de diseño de Noruega (N100)

Recopilado el 2026-12-22. Fuente: Statens vegvesen, *Veg- og gateutforming*, vegnormal N100:2026, vigente desde el 10 de noviembre de 2026. Vale para todas las vías y calles públicas de Noruega (p. 7), y su requisito 5.1.2—1, obligatorio («SKAL»), pide proyectarlas para los vehículos de motor con las medidas de su tabla. Las páginas son las impresas, iguales a las del PDF:
- Tabell 5.1.2—1 «Dimensjonerende mål for motorkjøretøy, ekskl. speil», p. 155: el largo, el ancho sin espejos y el radio de giro de sus seis vehículos. El radio es el de la esquina delantera exterior de la carrocería: «Angitt svingradius gjelder for kjøretøyenes ytre karosserihjørne foran»;
- Figur 5.1.2—1 a 5.1.2—6, pp. 155 a 157: la vista lateral de cada uno, acotada a lo largo;
- Tillegg A «Sporingskurver», pp. 164 a 169, Figur A—1 a A—6: sus curvas de giro, hasta el de 180°, que Statens vegvesen publica también en DWG («De er også tilgjengelig på DWG-format»): uno con las seis curvas y otro, «Sporingskurve personbil 1,9 meter bredde», con la del automóvil a su ancho de la tabla. Están en metros y a escala real: de ellos se leen las ruedas y el ancho que barre cada vehículo.

Se agregan los seis, con «(N100)» en su nombre:

| Id | Vehículo (símbolo) | Figuras | Ancho | Largo | Vol. del. | Entre ejes | Enganches | Vol. tras. | Radio | Ángulo |
|---|---|---|---|---|---|---|---|---|---|---|
| `no-n100-automovil` | Personbil, varebil og kombibil (P) | 5.1.2—1 y A—1 | 1,90 | 4,80 | 0,90 | 2,80 | — | 1,10 | 6,00 | 36,577° |
| `no-n100-camion-pequeno` | Liten lastebil (LL) | 5.1.2—2 y A—2 | 2,55 | 8,00 | 1,50 | 4,30 | — | 2,20 | 10,00 | 32,038° |
| `no-n100-camion` | Lastebil (inkl. brannbil med stige) (L) | 5.1.2—3 y A—3 | 2,55 | 12,00 | 1,50 | 6,80 | — | 3,70 | 12,00 | 42,613° |
| `no-n100-bus-3-ejes` | Boggiebuss (B) | 5.1.2—4 y A—4 | 2,55 | 15,00 | 2,70 | 7,465 | — | 4,835 | 12,50 | 51,210° |
| `no-n100-camion-remolque` | Vogntog (VT) | 5.1.2—5 y A—5 | 2,60 | 22,00 | 1,50 | 5,50 + 4,10 + 7,20 | +2,20 y 0 | 1,50 | 12,50 | 31,271° |
| `no-n100-tren-modular` | Modulvogntog (MVT) | 5.1.2—6 y A—6 | 2,60 | 25,25 | 1,35 | 3,90 + 8,20 + 8,10 | −0,40 y +0,10 | 4,00 | 13,50 | 19,299° |

Medidas en metros. El largo, el ancho y el radio son los de la tabla, y lo demás sale de las cotas de las figuras. «Entre ejes» va del eje delantero al eje trasero, o al centro del grupo de ejes traseros (en el bus, al primero de los dos), y, en cada unidad arrastrada, de su pivote o su enganche a su eje equivalente. «Enganches» da dónde va cada uno, desde el eje equivalente de la unidad que tira: por delante (−) o por detrás (+). El voladizo trasero es el de la última unidad. El tren modular es el de tipo 3 de las reglas noruegas («Som MVT er modulvogntog type 3 lagt til grunn»): un tracto con dos semirremolques, el segundo sobre la quinta rueda del primero.

### Lo que la biblioteca deriva o supone

- **El radio, en la esquina delantera exterior,** como dice la norma: δ = atan(L / (√(R² − (L + a)²) − w / 2)) (`BODY_ONLY`), con L la distancia entre ejes, a el voladizo delantero y w el ancho.
- **El bus gira sobre el primero de sus dos ejes traseros.** La figura acota 8,1 m hasta el centro del bogie, cuyos ejes van a 1,27 m uno de otro en el DWG. Con el giro sobre ese centro barrería 8,09 m en el giro de 180°, frente a los 7,41 m de la curva de la norma; sobre el primer eje, a 7,465 m del delantero, barre 7,42 m, con un ángulo menor. Los dos ejes se dibujan donde los pone el DWG.
- **En el tren modular manda el radio de la tabla.** La tabla da 13,5 m, y la curva de la norma se rotula con ese radio, pero en ella la esquina pasa a 13,0 m del centro. El tren que dibuja tiene, al centímetro, las cotas de otra hoja de Statens vegvesen, «Sporingskurve for LINK-modulvogntog», que da 13,0 m. La tabla obliga y pide el ángulo menor, así que se toma: en el giro de 180°, el modelo barre 10,55 m, 0,40 m menos que los 10,95 m de la curva. La prueba deja esa diferencia a la vista.
- **El tren modular no sostiene ese círculo.** Su radio es el de un giro corto, como el de una intersección: en uno más largo, la última unidad se cerraría hacia el centro. Los otros cinco sí sostienen el suyo.
- **Ejes equivalentes, donde los acota la figura:** en el centro de cada bogie y de cada grupo de tres, salvo en el bus. El DWG pone los ejes de cada bogie a 1,27 m uno de otro, y los del tren modular, a 1,25 m.
- **Lo que las figuras dibujan sin acotar.** En el tren modular, dónde empieza y termina cada unidad: los bastidores, leídos en la figura, y los frentes de las cajas, en el DWG, con el largo total como escala. El bogie delantero del remolque del camión, con su lanza, es una unidad, que termina en el borde de los neumáticos de su segundo eje, 1,15 m detrás de su centro.
- **Vías y neumáticos,** leídos en el DWG: 0,172 m los neumáticos del automóvil, 0,254 m los sencillos de los demás y 0,711 m cada par de gemelas, con la cara exterior en el costado. Se redondean hacia arriba al centímetro, y cada par de gemelas se trata como un solo neumático ancho.
- **Donde el DWG dibuja otra medida, se toma la de la tabla o la figura:** el de las seis curvas dibuja el automóvil de 1,80 m de ancho (por eso se usa el otro, de 1,90 m), el camión pequeño de 7,95 × 2,53 m y el camión del conjunto con remolque de 9,2 m de largo.
- **Alturas.** La norma no las da (ver [alturas-vehiculos.md](alturas-vehiculos.md)). Por la regla del mantenedor (2026-12-21), el automóvil, que en la norma es también furgón, toma 1,99 m (Volkswagen Transporter) y el bus, 4,00 m, los del autocar de un piso más alto (Scania Irizar i8); los de dos pisos son otra clase, que la figura no dibuja, y llegan a 4,25 m. De los camiones y los dos conjuntos no se halló una ficha legible con su alto total: el camión, el camión con remolque y el tren modular toman 4,50 m, los de la norma noruega de entregas de mercancías, la BVL, y el camión pequeño, los 4,4 m del camión de 8 m de la guía finlandesa de intersecciones. Noruega no fija un alto máximo general. El bogie delantero del remolque toma los 1,25 m de los demás de la biblioteca.
- **Articulación:** la norma no da un tope, así que no se fija.
- **Tiempo de tope a tope:** no da ninguno; toman los 6 s de Austroads.
- **Esquinas:** vivas (chaflán 0), como las dibuja el DWG.
- **Dibujos:** el automóvil toma la forma del Toyota Land Cruiser de la biblioteca, y el bus, la del autobús rígido de 3 ejes de la Norma 3.1-IC; los camiones y los dos conjuntos, la forma común de los camiones de diseño de la biblioteca.

### Cómo se comprueban

- `crates/steerline_engine/tests/published_radius.rs` pone, a giro máximo, la esquina delantera exterior de cada uno en su radio, con hasta 1 mm por fuera.
- `crates/steerline_engine/tests/n100.rs` comprueba el nombre, que termina en «(N100)», la clase, que es su nombre en la tabla, el largo, el ancho y la altura de cada unidad, los ejes que dibuja la vista lateral, dónde va cada enganche, y el ancho barrido en el giro de 180°, con el centro del eje delantero en su círculo, frente al de la curva de la norma medido en su DWG:

| Id | Curva | Ancho de la curva | Ancho del modelo |
|---|---|---|---|
| `no-n100-automovil` | A—1 | 3,16 | 3,16 |
| `no-n100-camion-pequeno` | A—2 | 4,38 | 4,39 |
| `no-n100-camion` | A—3 | 5,77 | 5,76 |
| `no-n100-bus-3-ejes` | A—4 | 7,41 | 7,42 |
| `no-n100-camion-remolque` | A—5 | 8,48 | 8,48 |
| `no-n100-tren-modular` | A—6 | 10,95 | 10,55 |

En metros. La prueba admite 2 cm de diferencia, y en el tren modular exige los 0,40 m de menos. El automóvil se compara con la curva de su DWG de 1,90 m; en el de las seis, de 1,80 m, barre 3,06 m.

Tres curvas van más cerca del centro que el giro del modelo, porque su esquina pasa por dentro del radio de la tabla, que manda. El borde interior del modelo queda así por fuera del de la curva (`INNER_PATH_OUTSIDE`): 0,15 m en el automóvil, cuya esquina termina el giro en un círculo de 5,85 m, y 0,13 m en el camión pequeño, en uno de 9,86 m, los dos con el mismo ancho que su curva; y 0,90 m en el tren modular, en uno de 13,0 m. Los tres círculos se leyeron en el DWG, a 2 cm.

## Vehículos de diseño de Taiwán (公路路線設計規範)

Recopilado el 2026-12-22. Fuente: 交通部 (Ministerio de Transportes y Comunicaciones de Taiwán, MOTC), 公路路線設計規範 (*Gonglu Luxian Sheji Guifan*, norma de diseño geométrico de carreteras), orden 交綜（一）字第11586004125號 del 28 de julio de 2026, vigente desde ese día, publicada en la Gaceta del Yuan Ejecutivo (vol. 32, n.º 137). Rige el trazado de las carreteras nuevas (1.1, p. 1-1). Las páginas son las de la norma:
- tabla 1.5.1 «設計車種各部尺寸», p. 1-5: el largo, el ancho, el alto, los voladizos y las distancias entre ejes de sus seis vehículos;
- figuras 1.5.1 a 1.5.6, pp. 1-6 a 1-11, a escala 1:300: la planta de cada uno, con sus ruedas, y sus giros, hasta el de 180°, con tres radios rotulados: el de la rueda delantera exterior («左前輪最小轉向半徑», R), el de la esquina delantera exterior («前懸轉向軌跡», MAX.) y el de la rueda trasera interior («右後輪轉向軌跡», MIN.);
- apéndice 4 (附錄四), punto 5, p. 附錄四之1: los giros se trazan a 15 km/h, con la rueda delantera exterior sobre el radio mínimo («其外前輪軌跡作為轉向之最小半徑»).

La norma dice que se basa, entre otras, en la AASHTO de 2001, y sus vehículos llevan símbolos como los de aquella (P, SU, BUS, WB12…), pero otras medidas: por eso se agregan los seis, con «(MOTC)» en su nombre, y no se remite a los de AASHTO de la biblioteca:

| Id | Vehículo (símbolo) | Figura | Ancho | Largo | Alto | Vol. del. | Entre ejes | Enganches | Vol. tras. | R | MAX. / MIN. | Ángulo |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| `tw-motc-automovil` | 小客車 (P) | 1.5.1 (p. 1-6) | 2,10 | 5,50 | 2,0 | 0,90 | 3,30 | — | 1,30 | 7,50 | 8,05 / 4,94 | 29,491° |
| `tw-motc-camion` | 貨車 (SU) | 1.5.2 (p. 1-7) | 2,50 | 9,00 | 4,1 | 1,20 | 6,00 | — | 1,80 | 13,00 | 13,59 / 9,04 | 30,264° |
| `tw-motc-bus` | 大客車 (BUS) | 1.5.3 (p. 1-8) | 2,50 | 12,20 | 4,1 | 2,10 | 7,60 | — | 2,50 | 13,00 | 14,32 / 8,09 | 39,265° |
| `tw-motc-semirremolque-wb12` | 中型半聯結車 (WB12) | 1.5.4 (p. 1-9) | 2,50 | 15,00 | 4,1 | 1,20 | 3,90 + 7,50 | 0 | 2,40 | 13,00 | 13,41 / 7,17 | 19,275° |
| `tw-motc-semirremolque-wb15` | 大型半聯結車 (WB15) | 1.5.5 (p. 1-10) | 2,50 | 16,50 | 4,1 | 0,90 | 5,40 + 9,00 | 0 | 1,20 | 14,00 | 14,37 / 6,69 | 24,837° |
| `tw-motc-doble-semirremolque-wb18` | 全聯結車 (WB18) | 1.5.6 (p. 1-11) | 2,50 | 20,00 | 4,1 | 0,60 | 3,00 + 6,40 + 1,70 + 6,70 | −0,30, +1,20 y −0,30 | 1,00 | 14,00 | 14,14 / 7,21 | 13,574° |

Medidas en metros. El largo, el ancho, el alto y los voladizos son los de la tabla (en los dos semirremolques, el trasero suma Ly y Lb, desde el centro del tándem). «Entre ejes» va del eje delantero al eje trasero, o al centro del tándem, y, en cada unidad arrastrada, de su pivote o su enganche a su eje equivalente. «Enganches» da dónde va cada uno, desde el eje equivalente de la unidad que tira: por delante (−) o por detrás (+). El voladizo trasero es el de la última unidad.

**Nombres en letras latinas,** por la misma razón que los de China, Japón y Corea: sus nombres terminan en «(MOTC)», la sigla inglesa del ministerio, la categoría es «Taiwán — MOTC», y la primera fuente nombra la norma en pinyin, con el título chino al comienzo de su `locator`.

### Lo que la biblioteca deriva o supone

- **El radio mínimo, en la cara exterior de la rueda delantera exterior:** δ = atan(L / (√(R² − L²) − d)), con d la mitad del ancho entre las caras exteriores de las ruedas. La norma dice qué rueda lo recorre, pero no en qué punto: se lee ahí porque así salen también los otros dos radios de cada lámina.
- **En el WB12 rige el radio de la esquina.** Leído al centímetro que se imprime, el de 13,41 m pide un ángulo 0,0018° menor que el de 13,00 m de la rueda: se toma, y la rueda pasa a 13,001 m.
- **Ejes, pivotes y enganches, donde los pone la lámina.** El pivote va sobre el eje trasero del tracto en el WB12, en el centro de su tándem en el WB15 y 0,30 m delante del eje que lo lleva en el WB18, también en su antetren. Los ejes de cada tándem van a 1,20 m uno de otro, y se tratan con uno equivalente en su centro.
- **Lo que la norma no acota,** leído en las láminas con el largo impreso como escala, a ±0,04 m: dónde terminan los tractos y dónde empiezan y terminan los semirremolques. La lámina del WB15 no dibuja la cola de su tracto: toma los 1,35 m de los tractos de tres ejes de AASHTO. El bastidor del antetren del WB18 termina 0,55 m detrás de su eje, como el del WB-20D de AASHTO.
- **El primer semirremolque del WB18 lleva una planta escalonada:** su caja, hasta 8,02 m, y la barra angosta que llega al enganche del antetren, 0,40 m detrás, de 0,30 m de ancho, como la dibuja la lámina.
- **Vías y neumáticos.** Las láminas dibujan las ruedas con la cara exterior en el costado, y no dan el ancho de los neumáticos: se toma uno de 0,30 m, como en la mayoría de los vehículos de diseño de la biblioteca. En el automóvil, la lámina las pone 0,15 m más adentro, a 1,80 m entre sus caras exteriores.
- **Alturas.** Las de la tabla: 2,0 m el automóvil y 4,1 m los demás (ver [alturas-vehiculos.md](alturas-vehiculos.md)). El antetren del WB18 toma los 1,25 m de los demás de la biblioteca.
- **Articulación:** la norma no da un tope, así que no se fija.
- **Tiempo de tope a tope:** no da ninguno; toman los 6 s de Austroads.
- **Esquinas:** vivas (chaflán 0). Las láminas dibujan en arco el frente de los semirremolques del WB12 y del WB15, y redondean apenas las esquinas del automóvil: el rectángulo los encierra.
- **Dibujos:** el automóvil y el camión toman la forma de los de 5,79 m y de dos ejes de REDEVU, y el bus, la del autocar BUS-12 de AASHTO. Los tres tractos los dibuja la norma con capó. Los del WB12 y del WB15 lo llevan, con la cabina corta del WB-12 de AASHTO a la misma distancia del eje delantero; el del WB18, no: su primer semirremolque empieza a 2,48 m del frente, donde un capó no deja sitio para la cabina, y toma la cabina avanzada del WB-20D.

### Cómo se comprueban

- `crates/steerline_engine/tests/published_radius.rs` pone, a giro máximo, la cara exterior de la rueda delantera exterior de cada uno en su radio mínimo, con hasta 1 mm por fuera, y comprueba que la esquina delantera exterior no pase por dentro de su radio impreso.
- `crates/steerline_engine/tests/motc.rs` comprueba el nombre, que termina en «(MOTC)», la clase, que es su nombre en la tabla, el largo, el ancho y la altura de cada unidad, los ejes que dibuja la vista lateral, dónde va cada enganche, y los otros dos radios de cada lámina en el giro de 180°, con el centro del eje delantero en su círculo:

| Id | MAX. de la lámina | MAX. del modelo | MIN. de la lámina | MIN. del modelo |
|---|---|---|---|---|
| `tw-motc-automovil` | 8,05 | 8,06 | 4,94 | 4,94 |
| `tw-motc-camion` | 13,59 | 13,59 | 9,04 | 9,04 |
| `tw-motc-bus` | 14,32 | 14,32 | 8,09 | 8,13 |
| `tw-motc-semirremolque-wb12` | 13,41 | 13,41 | 7,17 | 7,18 |
| `tw-motc-semirremolque-wb15` | 14,37 | 14,37 | 6,69 | 6,71 |
| `tw-motc-doble-semirremolque-wb18` | 14,14 | 14,14 | 7,21 | 7,22 |

En metros. La prueba admite 2 cm de diferencia, y por dentro, en el bus, exige los 4 cm de más.

## Vehículos tipo de Dinamarca (Vejregler)

Recopilado el 2026-12-22. Fuente: Vejdirektoratet, Vejregler, *Grundlag for udformning af trafikarealer* (septiembre de 2023, con las correcciones del 9 de agosto de 2024 y del 18 de diciembre de 2025), el manual vigente de bases de diseño de las calles y las carreteras danesas. Reemplazó a la de noviembre de 2021. Las páginas son las impresas, iguales a las del PDF:
- apartado 6.1.2 «Typekøretøjer», pp. 37 a 44: sus trece vehículos tipo, con su vista lateral y su planta acotadas; «breddemålene er excl. spejle», los anchos no cuentan los espejos;
- apartado 6.1.3 «Køretøjsbredder», p. 44, y apartado 6.1.4 «Køretøjshøjde», p. 45: los anchos y los altos usuales;
- apartado 6.2 y Figur 6.7 «Max. hjuldrejning, køremåde B», pp. 48 y 49: el ángulo máximo de las ruedas delanteras con que Vejdirektoratet traza sus curvas de giro a 5 km/h.

Además, las láminas oficiales de esas curvas, vigentes: *Kørekurver 1:200* (láminas del 12-7-2013) y *Kørekurver for 25 m bus, Køremåde B, 1:200* (1-12-2019). Se agregan los trece vehículos, con «(Vejregler)» en su nombre:

| Id | Vehículo | Símbolo y página | Ancho | Largo | Alto | Vol. del. | Entre ejes | Enganches | Vol. tras. | Figur 6.7 | Ángulo |
|---|---|---|---|---|---|---|---|---|---|---|---|
| `dk-vr-tractor-barredor` | Traktor med anhænger og kost | T, p. 38 | 1,43 y 1,27 | 6,86 | 2,29 / 1,26 | 1,74 | 1,72 + 2,45 | +0,60 | 0,35 | 53,5 gon, 48° | 48,00° |
| `dk-vr-automovil` | Person- og varebil | PV, p. 38 | 1,85 | 4,80 | 1,90 | 0,95 | 2,75 | — | 1,10 | 40 gon, 36° | 36,00° |
| `dk-vr-bus-12` | Bus med længden 12 m | BUS 12, p. 38 | 2,55 | 12,00 | 3,65 | 2,72 | 6,00 | — | 3,28 | 50 gon, 45° | 45,00° |
| `dk-vr-bus-13` | Bus med længden 13,7 m | BUS 13,7, p. 39 | 2,55 | 13,70 | 3,65 | 2,61 | 6,45 | — | 4,64 | 46 gon, 41° | 41,00° |
| `dk-vr-bus-15` | Bus med længden 15 m | BUS 15, p. 39 | 2,55 | 15,00 | 3,65 | 2,71 | 7,29 | — | 5,00 | 59 gon, 53° | 53,00° |
| `dk-vr-bus-biarticulado` | Flerleddet bus med længde på 25 m | BUS 25, p. 40 | 2,55 | 25,00 | 3,65 | 2,80 | 6,58 + 5,22 + 4,92 | +1,79 y +1,79 | 1,90 | — (su lámina) | 42,00° |
| `dk-vr-casa-rodante` | Autocamper | AUT, p. 41 | 2,35 | 7,50 | 3,30 | 1,25 | 4,58 | — | 1,67 | — | 35,00° |
| `dk-vr-camion-recolector` | Renovationskøretøjer/lastbil 10 m | REN, p. 41 | 2,55 | 9,62 | 4,00 | 1,85 | 4,58 | — | 3,19 | 39 gon, 35° | 35,00° |
| `dk-vr-camion` | Lastbil med længden 12 m | LV 12, p. 42 | 2,55 | 12,00 | 4,00 | 1,45 | 6,80 | — | 3,75 | 44 gon, 39° | 39,00° |
| `dk-vr-camion-remolque` | Påhængsvogntog | PVT, p. 42 | 2,55 | 18,75 | 4,00 / 1,25 | 1,40 | 5,50 + 2,90 + 5,80 | +2,00 y 0 | 1,15 | 43 gon, 38° | 38,00° |
| `dk-vr-semirremolque` | Sættevogntog | SVT, p. 43 | 2,55 | 16,50 | 4,00 | 1,40 | 3,60 + 8,90 | −0,60 | 3,20 | 43 gon, 38° | 38,00° |
| `dk-vr-tren-modular` | Modulvogntog | MVT, p. 43 | 2,55 | 25,18 | 4,00 | 1,42 | 3,22 + 7,49 + 7,73 | +0,03 y +0,96 | 4,33 | 43 gon, 38° | 38,00° |
| `dk-vr-transporte-especial` | Specialkøretøj | SK, p. 44, y su lámina | 2,55 | 22,00 | 4,00 | 1,20 | 4,80 + 14,00 | −0,60 | 2,60 | — (nota 1: 50 gon) | 45,00° |

Medidas en metros. «Entre ejes» va del eje delantero al eje trasero, o al centro de su grupo, y, en cada unidad arrastrada, de su pivote o su enganche a su eje equivalente. «Enganches» da dónde va cada uno, desde el eje equivalente de la unidad que tira: por delante (−) o por detrás (+). El voladizo trasero es el de la última unidad.

### Lo que la biblioteca deriva o supone

- **El ángulo, no un radio.** El manual no da un radio de giro: da el ángulo máximo de las ruedas, en gon y en grados enteros. Se toman los grados, el menor de los dos (`DESIGN_ANGLE`). Es el del eje delantero en el modelo de bicicleta: con él, el manual pone la esquina de su camión de 12 m en el círculo de 12,50 m de la Unión Europea.
- **El bus de 25 m.** La edición vigente dejó fuera de la Figur 6.7 la fila de este bus, que la de 2019 daba con 47 gon y 42°. Su lámina de curvas imprime «max hjuldrejning 42 gon», pero su curva es la de 42 grados: la esquina delantera exterior pasa a 12,61 m, y con 42 gon (37,8°) pasaría a 13,54 m. Se toman los 42°, una excepción a la regla de la biblioteca, que toma el ángulo menor.
- **El último eje del bus de 25 m gira con la articulación.** La lámina lo dibuja girado, y sus curvas lo confirman: la cola sale 1,38 m por fuera de la recta de entrada, y con ese eje fijo saldría 0,14 m. La lámina no imprime cuánto gira. Con 0,92 veces la articulación que lo une al segundo cuerpo, al revés que ella, el modelo reproduce esa salida (`kind = "by-articulation"` en el archivo del vehículo). El manual avisa que los fabricantes lo dirigen de formas distintas.
- **La casa rodante** no está en la Figur 6.7: toma el menor ángulo que esta da, los 35° del camión recolector. Sus ejes, que la planta dibuja sin acotar, se leen en ella.
- **El transporte especial** tiene su ángulo en la nota 1 de la figura: sus curvas se trazan con las ruedas a 11,1 o 16,7 gon y a 50 gon, el tope, 45°. La planta del manual lleva sus cotas al último eje de cada grupo, y la lámina de sus curvas, al centro del grupo. Con las de la lámina, el modelo pasa por su curva, y con las otras no: rige la lámina. Con ellas barre más ancho, pero en un giro de 90° a tope la cola sale 0,07 m, y con las del plano saldría 0,39.
- **El frente del semirremolque corriente** (SVT) sale de la planta de su lámina, con la que esta traza sus curvas: 1,50 m delante del pivote. La vista lateral lo dibuja a 1,20 m, y se toma el mayor: el semirremolque mide 13,60 m.
- **Los buses de 13,7 y 15 m** giran sobre el segundo eje: el tercero es autodireccional («medløbsaksel», p. 49). Los tres se dibujan donde los acota la planta.
- **Lo que las láminas dibujan sin acotar,** leído en ellas con el largo total como escala: el enganche y la cola del tractor barredor, dónde terminan los tres cuerpos del bus de 25 m, las colas de los tractos y los frentes de los semirremolques, y la separación de los ejes de cada grupo.
- **Ejes equivalentes:** en el centro de cada grupo, donde los acota la planta o, en el transporte especial, la lámina.
- **Unidades.** El tractor barredor lleva su pala delante como parte de su rectángulo, de 1,43 m, el ancho que da el texto del manual (p. 44) y que la planta redondea a 1,4 m; y la planta de su remolque son dos rectángulos, la lanza y la caja. El remolque del camión se modela con dos unidades, su eje delantero direccional con la lanza y la caja sobre él.
- **Vías y neumáticos:** el borde exterior de cada rueda, en el costado de su unidad, con un neumático de 0,30 m.
- **Alturas:** los camiones, 4,00 m; los buses, 3,65 m, el mayor de los rangos del manual; la casa rodante, 3,30 m. Del tractor, el automóvil y el remolque el manual no da el alto (ver [alturas-vehiculos.md](alturas-vehiculos.md)).
- **Articulación:** el manual no da un tope, así que no se fija. El semirremolque, el tren modular, el transporte especial y el tractor con remolque no sostienen el círculo de su ángulo: es el de un giro corto.
- **Tiempo de tope a tope:** el manual no da ninguno; la guía de sus curvas de giro (Vejregler, *Anvendelse af arealbehovskurver for typekøretøjer*, diciembre de 2020, p. 15) recomienda 6,0 s, los mismos de Austroads, y los toman los trece.
- **Esquinas:** vivas (chaflán 0), como las dibuja la planta.

### Cómo se comprueban

- `crates/steerline_engine/tests/published_radius.rs` comprueba que el ángulo de cada uno es el del manual, redondeado hacia abajo (`DESIGN_ANGLE`), y los tiene en la lista de los que no traen radio (`NO_RADIUS`).
- `crates/steerline_engine/tests/vejregler.rs` comprueba el nombre, la clase, el largo, los anchos y las alturas, los ejes que dibuja la vista lateral y dónde va cada enganche. Y compara el giro con las láminas oficiales, medidas en su dibujo vectorial, a su escala, ajustando un círculo a 12 m de cada arco:

| Id | Lámina: exterior / interior | Modelo con los gon | Modelo con los grados (el de la biblioteca) |
|---|---|---|---|
| `dk-vr-automovil` | 5,96 | 5,99 | 5,99 |
| `dk-vr-camion-recolector` | 10,13 / 5,27 | 10,10 / 5,24 | 10,12 / 5,27 |
| `dk-vr-camion` | 12,50 / 6,83 | 12,58 / 6,94 | 12,71 / 7,12 |
| `dk-vr-bus-12` | 11,36 / 4,72 | 11,36 / 4,73 | 11,36 / 4,73 |
| `dk-vr-bus-13` | 12,45 / 6,02 | 12,49 / 6,04 | 12,56 / 6,14 |
| `dk-vr-bus-15` | 12,05 / 4,20 | 12,06 / 4,20 | 12,08 / 4,22 |
| `dk-vr-camion-remolque` | 10,64 | 10,67 | 10,80 |
| `dk-vr-semirremolque` | 7,59 | 7,63 | 7,72 |
| `dk-vr-transporte-especial` | 8,52 | 8,54 | 8,54 |
| `dk-vr-bus-biarticulado` | 12,61 | 12,66 | 12,71 |

En metros, en la esquina delantera exterior y en el costado interior, en un giro sostenido. Los gon del bus de 25 m son los 47 de la edición de 2019. La prueba exige que esa esquina pase por el círculo de la lámina o hasta 22 cm por fuera. **El costado interior del camión de 12 m pasa 0,29 m por fuera del suyo, y el del bus de 13,7 m, 0,12 m,** porque las láminas siguen los gon y rigen los grados, el ángulo menor. En el camión eso explica solo una parte: con los 44 gon pasaría todavía 0,11 m por fuera, porque la esquina de su lámina pide 44,4. La prueba deja esas diferencias a la vista (`INNER_CIRCLE_OUTSIDE`), y en los demás no admite más de 2 cm. Deja también lo que la esquina del bus de 25 m pasaría por fuera de su lámina con los 42 gon que ella imprime, 0,93 m (`OUTSIDE_WITH_THE_PRINTED_GON`), y lo que la cola del transporte especial sale de menos en un giro de 90° que con los ejes del plano del manual, 0,32 m (`TAIL_SWINGS_LESS`).

Otra prueba del mismo archivo hace el giro de 200 gon del bus de 25 m con las ruedas delanteras a tope desde el inicio, giradas con el bus detenido, y comprueba la salida de su cola, a menos de 3 cm de la de su lámina: con cualquiera de los dos giros descritos arriba saldría unos 0,8 m, y no 1,38. Y otra lleva la rueda delantera exterior del tracto con semirremolque por la traza de la suya, en su giro de 100 gon: a la salida, la huella queda a 5 cm o menos de la dibujada.

Las láminas dicen que al área barrida se le suman, normalmente, 0,3 m a cada lado del vehículo: el modelo no los suma.

## Vehículos de diseño de Columbia Británica, Canadá (BC MoTI)

Recopilado el 2026-12-22. Fuente: BC Ministry of Transportation and Infrastructure, *BC Supplement to TAC Geometric Design Guide*, tercera edición. La versión en línea vigente es la de abril de 2021, y sus capítulos 300 y 700 son los de abril de 2019. Las páginas son las del suplemento:
- Figures 720.A, 720.B y 720.D a 720.G, pp. 720-4 a 720-7: el esquema acotado de cada vehículo;
- Table 720.A, p. 720-2: el radio mínimo de la rueda delantera exterior («minimum radius of outside front wheel») a 0-15 km/h;
- Table 720.C, p. 720-3: el de los vehículos de largo especial, en el centro del eje delantero y en la rueda delantera exterior, para girar 90° y 180°.

Canadá no tiene una norma nacional pública: la guía de la TAC es de pago, y cada provincia publica la suya. Se agregan los siete vehículos que el suplemento de Columbia Británica dibuja con sus medidas, con «(BC MoTI)» en su nombre:

| Id | Vehículo | Figura y página | Ancho | Largo | Alto | Vol. del. | Entre ejes | Enganches | Vol. tras. | Radio | Ángulo |
|---|---|---|---|---|---|---|---|---|---|---|---|
| `ca-bc-camion-maderero` | Tri-Axle Trailer Logging Truck (LG3) | 720.A, p. 720-4 | 2,60 | 21,78 | 3,48 / 4,15 / 1,85 | 1,10 | 6,80 + 10,35 + 1,37 | −0,32 y 0 | 2,42 | 13,6 | 32,983° |
| `ca-bc-tracto-maderero` | Tractor Tandem Jeep / Pole Trailer (LG5) | 720.A, p. 720-4 | 2,60 | 22,67 | 3,48 / 1,85 / 4,15 / 1,85 | 1,10 | 5,90 + 6,59 + 10,80 + 0 | −0,32, −3,25 y 0 | 1,85 | 13,6 | 28,309° |
| `ca-bc-semirremolque-wb15` | WB-15 (BC) (W15) | 720.B, p. 720-5 | 2,60 | 19,55 | 4,10 / 4,12 | 0,90 | 5,50 + 11,00 | 0 | 2,15 | 13,7 | 26,058° |
| `ca-bc-semirremolque-wb24` | WB-24 (W24) | 720.D, p. 720-6 | 2,60 | 34,70 | 4,10 / 4,15 | 1,00 | 6,60 + 17,60 | 0 | 9,50 | 13,0 (180°: 16,8) | 30,510° |
| `ca-bc-doble-rmd31` | Rocky Mountain Double, 31 m (RMD31) | 720.E, p. 720-7 | 2,60 | 31,00 | 4,10 / 4,12 / 1,25 | 1,00 | 5,00 + 12,50 + 2,10 + 7,50 | 0, +1,80 y 0 | 1,10 | 11,9 (180°: 14,9) | 24,845° |
| `ca-bc-doble-rmd32` | Rocky Mountain Double, 32 m (RMD32) | 720.F, p. 720-7 | 2,60 | 32,00 | 4,10 / 4,12 / 1,25 | 1,00 | 5,00 + 12,50 + 2,10 + 8,50 | 0, +1,80 y 0 | 1,10 | 11,9 (180°: 14,9) | 24,845° |
| `ca-bc-doble-tpd41` | Turnpike Double, 41 m (TPD41) | 720.G, p. 720-7 | 2,60 | 40,97 | 4,10 / 4,12 / 1,25 | 1,32 | 6,20 + 12,50 + 3,07 + 12,50 | 0, +2,69 y 0 | 2,69 | 13,4 (180°: 17,1) | 27,561° |

Medidas en metros. «Entre ejes» va del eje delantero al eje trasero, o al centro de su grupo, y, en cada unidad arrastrada, de su pivote o su enganche a su eje equivalente. «Enganches» da dónde va cada uno, desde el eje equivalente de la unidad que tira: por delante (−) o por detrás (+). El voladizo trasero es el de la última unidad. En los madereros, los troncos son una unidad, y su remolque, la siguiente: 10,35 y 10,80 m es la distancia entre los dos soportes. El radio es el de la rueda delantera exterior, y en los cuatro de largo especial, el del centro del eje delantero.

### Lo que la biblioteca deriva o supone

- **El radio, en la rueda delantera exterior,** en su borde exterior, puesto en el costado de la carrocería. De los vehículos de largo especial, la tabla da el mismo giro dos veces, en la rueda y en el centro del eje: el del eje pide un ángulo algo menor, y manda (`AT_STEER_AXLE_CENTRE`).
- **De los dos giros de los largos especiales, manda el de 90°,** el menor: es el tope de sus ruedas. El suplemento da otro mayor para el giro de 180°, en que el conjunto necesita abrirse más para que su último eje interior no se acerque a menos de unos 3 m del centro (p. 720-3). Para girar 180° use ese radio. El del giro de 90° da un ángulo de 5,2 a 7,4° mayor (`LARGER_THAN_FOR_180`).
- **Los madereros llevan una lanza telescópica** («Trailer telescopes to allow vehicle articulation»). Los troncos se apoyan en dos soportes giratorios, uno en el camión o el jeep y otro en el remolque, y la lanza se alarga y se acorta para que la distancia entre ellos no cambie. En el modelo, los troncos son una unidad sin ruedas, que pivota sobre el soporte de la que tira (`kind = "reach"` en el archivo del vehículo), y el remolque, la unidad siguiente. La lanza guía el eje delantero del remolque del LG3, cuyo tándem va fijo a su bastidor, y los dos ejes del remolque de poste del LG5: apuntan siempre a su enganche. El suplemento usa el LG3 para el barrido de la cola de los troncos, y el LG5, para el arrastre de las ruedas («use LG3 for sweep and LG5 for offtracking»).
- **El soporte del camión del LG3** va 0,32 m delante de su eje trasero. La figura no lo acota: la punta y la cola de los troncos, leídas en ella con sus cotas como escala, lo ponen a unos 0,3 m, y se toman los 0,32 m que la misma figura imprime para el pivote del LG5.
- **Ejes:** las figuras dan uno por grupo, en su centro. Los tándems se dibujan a 1,22 m, y el último eje del WB-24, 0,7 m detrás del centro (p. 720-3).
- **Vías y neumáticos:** el borde exterior de cada rueda, en el costado, con un neumático de 0,30 m.
- **Alturas.** El suplemento no las da (ver [alturas-vehiculos.md](alturas-vehiculos.md)).
- **Articulación:** no da un tope, así que no se fija. Los de largo especial no sostienen el círculo de su radio: es el de un giro corto.
- **Tiempo de tope a tope:** no da ninguno; toman los 6 s de Austroads.

### Cómo se comprueban

- `crates/steerline_engine/tests/published_radius.rs` pone en su radio, a giro máximo, el borde exterior de la rueda delantera exterior o, en los cuatro de largo especial, el centro del eje delantero, con hasta 1 mm por fuera.
- `crates/steerline_engine/tests/bc_supplement.rs` comprueba el nombre, la clase, el largo, los anchos, las alturas, los ejes de la vista lateral y los enganches; y que, con los radios de la Table 720.C, la rueda interior del último eje pase a unos 3 m del centro, como pide el suplemento:

| Id | Giro de 90° | Giro de 180° |
|---|---|---|
| `ca-bc-semirremolque-wb24` | 3,09 | 3,34 |
| `ca-bc-doble-rmd31` | 3,60 | 3,98 |
| `ca-bc-doble-rmd32` | 3,24 | 3,26 |
| `ca-bc-doble-tpd41` | 3,22 | 3,21 |

En metros, cada giro con el centro del eje delantero en su radio de la tabla.
- La misma prueba comprueba que, en el giro sostenido, el soporte trasero del LG3 describe el círculo que da su geometría. Y `crates/steerline_engine/tests/reach.rs`, que los ejes de los dos remolques ruedan hacia donde apuntan sin resbalar, hacia adelante y en marcha atrás, y que las unidades siguen los rumbos de un cálculo aparte, a menos de 0,002°. El remolque del LG3 se aparta de los troncos hasta 20° en un giro de 90° a tope, y 29° en uno de 180°, los dos con el centro del eje delantero en su círculo.

### Lo que no se agregó

- **El I-BUS y el WB-20:** el suplemento da su radio, pero remite sus medidas a la guía de la TAC, que es de pago.
- **La configuración Expando de 9 ejes** (Figure 720.C): es un ejemplo del transporte que el WB-24 representa.

## Vehículos de diseño de Hong Kong (TPDM)

Recopilado el 2026-12-22. Fuente: Transport Department de Hong Kong, *Transport Planning and Design Manual* (TPDM), volumen 2, capítulo 2, edición de agosto de 2026:
- Diagrams 2.2.3.1 a 2.2.3.5, 2.2.3.7, 2.2.3.8 y 2.2.3.11: la planta de cada vehículo y tres círculos de su giro: el de la rueda delantera exterior («kerb to kerb»), uno exterior y uno interior;
- Table 2.2.2.1 «Design Dimensions»: el largo, el ancho y el alto de las clases de vehículos;
- Table 2.2.2.4 «Vehicle Dimensions - Light Buses»: las medidas de los buses ligeros en servicio, con sus ejes;
- Table 2.2.1.1: los máximos legales.

Se agregan los once vehículos que tienen su planta y su giro, con «(TPDM)» en su nombre:

| Id | Vehículo | Diagrama | Ancho | Largo | Alto | Vol. del. | Entre ejes | Enganches | Vol. tras. | Círculos: exterior / rueda / interior | Ángulo |
|---|---|---|---|---|---|---|---|---|---|---|---|
| `hk-tpdm-automovil` | Automóvil | 2.2.3.1 | 1,75 | 4,57 | 1,50 | 0,76 | 2,74 | — | 1,07 | 7,35 (libre) / 6,40 / 3,60 (libre) | 29,169° |
| `hk-tpdm-automovil-grande` | Automóvil grande | 2.2.3.2 | 1,88 | 5,49 | 1,50 | 0,925 | 3,495 | — | 1,07 | 7,35 / 6,86 / 4,12 | 35,154° |
| `hk-tpdm-bus-ligero` | Public light bus | 2.2.3.11 | 2,08 | 6,99 | 3,00 | 1,15 | 3,935 | — | 1,905 | 7,90 / 7,30 / 4,00 | 37,606° |
| `hk-tpdm-bus-turismo-bedford` | Bus de turismo Bedford, 35 asientos | 2.2.3.8 | 2,39 | 9,09 | 3,50 | 1,16 | 5,435 | — | 2,495 | 10,67 / 10,00 / 6,00 | 37,051° |
| `hk-tpdm-bus-turismo-austin` | Bus de turismo Austin 950 FJ | 2.2.3.8 | 2,44 | 9,15 | 3,50 | 1,345 | 5,21 | — | 2,595 | 10,82 / 10,06 / 6,17 | 35,190° |
| `hk-tpdm-bus-fleetline` | Bus Daimler Fleetline | 2.2.3.7 | 2,44 | 10,01 | 4,60 | 1,98 | 5,81 | — | 2,22 | 10,78 / 9,45 / 5,01 | 42,989° |
| `hk-tpdm-bus-metro` | Metro bus | 2.2.3.7 | 2,50 | 11,45 | 4,60 | 2,50 | 6,45 | — | 2,50 | 12,34 / 10,86 / 5,70 (libre) | 40,744° |
| `hk-tpdm-bus-12` | Bus de 12 m | 2.2.3.7 | 2,50 | 12,00 | 4,60 | 2,50 | 7,00 | — | 2,50 | 13,75 (libre) / 11,80 / 6,50 (libre) | 40,316° |
| `hk-tpdm-camion-reparto` | Camión (goods vehicle) | 2.2.3.3 | 2,44 | 7,63 | 4,00 | 0,92 | 4,27 | — | 2,44 | 10,10 (libre) / 9,15 / 5,30 (libre) | 31,853° |
| `hk-tpdm-bomberos` | Larger fire appliance | 2.2.3.4 | 2,44 | 11,80 | 4,37 | 3,24 | 5,578 | — | 2,982 | 13,00 (libre) / 11,00 / 6,10 (libre) | 34,025° |
| `hk-tpdm-contenedor` | Semirremolque portacontenedor | 2.2.3.5 | 2,44 | 16,00 | 4,60 | 0,92 | 3,575 + 9,40 | −0,345 | 2,45 | 12,80 (libre) / 11,65 / 3,00 (libre) | 19,453° |

Medidas en metros. «Entre ejes» va del eje delantero al eje trasero, o al centro de su grupo, y, en cada unidad arrastrada, de su pivote o su enganche a su eje equivalente. «Enganches» da dónde va cada uno, desde el eje equivalente de la unidad que tira: por delante (−) o por detrás (+). El voladizo trasero es el de la última unidad. «Libre» marca los círculos que son un espacio libre, con una holgura hasta la carrocería: en el automóvil, el camión de reparto, el carro de bomberos y el portacontenedor, los dos que el manual da así («minimum wall to wall clearance» el exterior), y en el Metro y el bus de 12 m, los que su dibujo, a escala, separa de ella.

### Lo que la biblioteca deriva o supone

- **El radio, en la rueda delantera exterior,** en su borde exterior, puesto en el costado de la carrocería. En el Austin manda el círculo exterior, leído en la esquina delantera, que pide un ángulo 0,009° menor. Y en el portacontenedor, la esquina, a los 600 mm del círculo exterior que rotula el diagrama: gira a 12,20 m, y pide 0,46° menos que la rueda (`WALL`).
- **Los ejes, por decisión del mantenedor (2026-12-22), se leen en las proporciones de los dibujos** donde el manual no los acota: solo acota los del automóvil, el camión de reparto y el carro de bomberos, y da en su Table 2.2.2.4 los del bus ligero, los de los Toyota de sus mismas medidas. En el automóvil grande y los dos buses de turismo, los ejes leídos en la planta reproducen, a pocos centímetros, los otros dos círculos impresos.
- **El Metro y el bus de 12 m** se dibujan a escala con sus tres círculos. La rueda delantera va en el suyo, o a 0,12 m en el Metro, y el costado interior pasa a unos 0,6 m del círculo interior, que es un espacio libre. La esquina del Metro pasa 0,17 m por fuera de su círculo exterior, sobre el que la dibuja el diagrama.
- **En el Daimler Fleetline el dibujo no sirve:** es un esquema con los dos voladizos iguales, y con esos ejes el bus no describe los círculos que el mismo diagrama imprime. Sus ejes se sacan de los tres círculos: el interior da el centro del eje trasero; el de la rueda, la batalla, y el exterior, el voladizo delantero.
- **El carro de bomberos** lleva encima un brazo que asoma 1,62 m por delante de la carrocería, con la cesta en la cola. Su huella son cuatro rectángulos, los del diagrama. Sus dos ejes traseros se tratan con uno equivalente en su centro.
- **El portacontenedor:** el pivote, el eje y el frente del semirremolque se leen en la planta. El diagrama dibuja un eje; el 2.2.3.6 dibuja dos, y así se dibuja.
- **Vías y neumáticos:** el borde exterior de cada rueda, en el costado, con un neumático de 0,30 m.
- **Alturas:** las de la Table 2.2.2.1. El camión de reparto toma los 4,0 m del «Medium Goods Vehicle»; los buses de dos pisos, 4,6 m, y los de uno, 3,5 m. El carro de bomberos toma 4,37 m, el gálibo que el manual pide para él (ver [alturas-vehiculos.md](alturas-vehiculos.md)).
- **Articulación y tiempo de tope a tope:** el manual no los da: no se fija la primera, y el segundo son los 6 s de Austroads.
- **Esquinas:** vivas (chaflán 0), como las dibuja la planta.

### Cómo se comprueban

- `crates/steerline_engine/tests/published_radius.rs` pone, a giro máximo, la rueda delantera exterior de cada uno en su círculo, o, en el Austin y el portacontenedor, la esquina delantera en el suyo, de 10,82 y 12,20 m, con hasta 1 mm por fuera.
- `crates/steerline_engine/tests/tpdm.rs` comprueba el nombre, la clase, el largo, los anchos, las alturas, los ejes de la vista lateral y el pivote, y los otros dos círculos, en un giro sostenido:

| Id | Exterior impreso | Modelo | Interior impreso | Modelo |
|---|---|---|---|---|
| `hk-tpdm-automovil-grande` | 7,35 | 7,37 | 4,12 | 4,02 |
| `hk-tpdm-bus-ligero` | 7,90 | 7,98 | 4,00 | 4,07 |
| `hk-tpdm-bus-turismo-bedford` | 10,67 | 10,67 | 6,00 | 6,00 |
| `hk-tpdm-bus-turismo-austin` | 10,82 | 10,82 | 6,17 | 6,17 |
| `hk-tpdm-bus-fleetline` | 10,78 | 10,78 | 5,01 | 5,01 |

En metros. El costado interior del bus ligero pasa 0,07 m por fuera del círculo impreso: con los ejes de la Table 2.2.2.4, sus tres círculos no salen de un mismo ángulo (`LIGHT_BUS_INNER_OUTSIDE`). En los que llevan espacios libres comprueba la holgura de la carrocería, también en un giro sostenido, salvo en el portacontenedor, que hace el de 180°:

| Id | Exterior impreso | Holgura | Interior impreso | Holgura |
|---|---|---|---|---|
| `hk-tpdm-automovil` | 7,35 | 0,59 | 3,60 | 0,43 |
| `hk-tpdm-bus-metro` | 12,34 | −0,17 | 5,70 | 0,54 |
| `hk-tpdm-bus-12` | 13,75 | 0,32 | 6,50 | 0,50 |
| `hk-tpdm-camion-reparto` | 10,10 | 0,49 | 5,30 | 0,35 |
| `hk-tpdm-bomberos` | 13,00 | 0,63 | 6,10 | 0,94 |
| `hk-tpdm-contenedor` | 12,80 | 0,60 | 3,00 | 1,12 |

Dos diagramas rotulan la holgura que dejan hasta el círculo interior, y el modelo pasa más afuera, porque manda el radio de la rueda (`BEYOND_THE_LABELLED_CLEARANCE`). El del automóvil da 380 mm: el costado interior pasa a 4,03 m, 0,05 m por fuera de los 3,98 que saldrían. Y el del carro de bomberos, 600 mm: pasa a 7,04 m, **0,34 m por fuera de los 6,70**, aunque ese diagrama se contradice, porque lo dibuja a unos 7,02 m, donde pasa el modelo.

Y en el portacontenedor, la trayectoria de la rueda trasera interior del semirremolque que traza el diagrama, Ø 7,6 m: en el giro de 180°, con el centro del eje delantero en su círculo, la del modelo pasa a 4,13 m de su centro, **0,33 m por fuera de los 3,80 m**. La esquina delantera, que manda, y esa rueda no salen de un mismo ángulo. La prueba deja esa diferencia a la vista (`CONTAINER_INNER_UNREACHED`).

### Lo que no se agregó

- **El «Extra heavy pump»** del Diagram 2.2.3.4: el manual da su batalla (5,18 m) y su radio (10,5 m), pero no su planta.
- **Una tabla de fricción lateral:** el manual da radios y peraltes, sin la fricción de cada velocidad.

## Vehículos de diseño de Kenia (RDM 1.3)

Recopilado el 2026-12-22. Fuente: Ministry of Roads and Transport de Kenia, *Road Design Manual* (RDM), volumen 1, parte 3 «Geometric Design of Highways, Rural and Urban Roads» (RDM 1.3), edición de 2025:
- Table 3.3 «Design Vehicle Characteristics», p. 27: el alto, el ancho, el largo, los voladizos, las distancias entre ejes y el radio mínimo de giro de sus nueve vehículos;
- Figures 3.5 a 3.7, pp. 27 y 28: la planta acotada y el giro del camión DV4, el bus DV2 y el tracto con semirremolque DV5. El radio es el de la trayectoria «Outer front wheel».

El pivote del DV5, que el manual no acota, se lee en otro: el *Manual de Dimensionamento Geométrico* de Mozambique (ANE, 2019, Figura 4-3, p. 43), que dibuja el mismo vehículo.

Se agregan los nueve, con «(RDM 1.3)» en su nombre:

| Id | Vehículo | Código | Ancho | Largo | Alto | Vol. del. | Entre ejes | Enganches | Vol. tras. | Radio | Ángulo |
|---|---|---|---|---|---|---|---|---|---|---|---|
| `ke-rdm-utilitario` | 4x4 utility | DV1 | 2,10 | 5,80 | 2,33 | 0,90 | 3,40 | — | 1,50 | 7,3 | 32,149° |
| `ke-rdm-bus` | Single unit bus | DV2 | 2,60 | 12,30 | 4,10 | 2,10 | 7,60 | — | 2,60 | 12,8 | 40,181° |
| `ke-rdm-bus-articulado` | Articulated bus | DV3 | 2,60 | 18,30 | 3,40 | 2,62 | 6,70 + 4,01 | +1,89 | 3,08 | 12,1 | 37,361° |
| `ke-rdm-camion` | Single unit truck | DV4 | 2,60 | 11,00 | 4,30 | 1,50 | 6,50 | — | 3,00 | 12,8 | 33,753° |
| `ke-rdm-semirremolque-15` | Truck + semi-trailer | DV5 | 2,60 | 15,00 | 4,30 | 1,20 | 4,80 + 8,43 | −0,63 | 1,20 | 13,7 | 22,599° |
| `ke-rdm-semirremolque-18` | Typical 5-axle truck | DV6 | 2,60 | 18,50 | 4,60 | 1,20 | 5,50 + 10,00 | 0 | 1,80 | 13,7 | 26,058° |
| `ke-rdm-camion-remolque` | Rigid truck and drawbar trailer | DV7 | 2,60 | 22,00 | 4,60 / 1,25 | 1,20 | 6,10 + 3,92 + 6,88 | +2,10 y 0 | 1,80 | 12,0 | 34,028° |
| `ke-rdm-interlink` | Interlink (with a short truck tractor) | DV8 | 2,60 | 22,00 | 4,60 | 1,20 | 4,10 + 6,52 + 8,28 | 0 y 0 | 1,90 | 12,0 | 22,338° |
| `ke-rdm-semirremolque-22` | Rigid truck and drawbar trailer | DV9 | 2,60 | 22,00 | 4,60 | 1,20 | 6,10 + 12,80 | 0 | 1,90 | 13,7 | 29,083° |

Medidas en metros. «Entre ejes» va del eje delantero al eje trasero, o al centro de su grupo, y, en cada unidad arrastrada, de su pivote o su enganche a su eje equivalente. «Enganches» da dónde va cada uno, desde el eje equivalente de la unidad que tira: por delante (−) o por detrás (+). El voladizo trasero es el de la última unidad.

### Lo que la biblioteca deriva o supone

- **El radio, en la rueda delantera exterior,** en su borde exterior, puesto en el costado de la carrocería.
- **La fila del bus articulado (DV3) no cierra:** repite los voladizos del bus simple y queda 1,00 m corta de su largo impreso. Su largo y sus batallas son los del A-BUS de AASHTO, así que se toman también sus voladizos y su articulación.
- **El camión con remolque (DV7):** la tabla da en un solo número, 12,9 m, la distancia del eje trasero del camión al del remolque. Se reparte entre el enganche, la lanza y la caja como en el camión con remolque de 22,00 m de la N100 noruega.
- **El interlink (DV8):** la tabla imprime 18,9 m como suma de sus tres batallas, 0,34 m más de lo que suman. Se toma la suma impresa, con la diferencia en la última, que es la que más abre el barrido.
- **El DV9** repite el rótulo del DV7, pero sus batallas y su radio son los de un tracto con semirremolque largo, el «Semi-trailer with long trailer» de los vehículos comunes de la Comunidad de África Oriental (proyecto de norma DEAS 1206:2024, Table 3, p. 12), cuya armonización el manual dice adoptar (p. 26). Se modela como semirremolque.
- **Los 0,10 m que les faltan al DV8 y al DV9** para su largo impreso van en la cola.
- **El pivote del DV5** va 0,63 m delante del eje trasero del tracto, y el frente del semirremolque, 0,87 m delante del pivote, como en el DV4 de Mozambique y en el de Etiopía (abajo): una corrección en uno va a los cinco, con los de Sierra Leona y Sudán del Sur. Es el mismo vehículo: los dos manuales, y el de Etiopía (ERA, *Geometric Design Manual*, 2013, Figure 5-3, p. 5-7), traen la misma figura, con las mismas cotas a lo largo. La de Kenia está redibujada sin escala: con los 15,0 m de largo como escala, el eje trasero del tracto queda a 5,63 m del frente, y no a 6,00; el giro sale 1,19 veces más alto que ancho, y el arco que traza el frente del semirremolque al girar es un semicírculo del ancho de la carrocería, que no deja leer su centro, el pivote. La Figure 5.11 (p. 110), la de una curva cerrada, dibuja el mismo vehículo, también con el pivote delante del eje, pero tampoco guarda las cotas: pone ese eje a 6,3 m. La figura de Mozambique es la más nítida, y sus ejes guardan las cotas a 8 cm o menos: ahí se lee. Con el pivote sobre el eje del tracto, el conjunto barrería menos: se toma lo que más barre (lado seguro).
- **Lo demás que el manual no acota:** el frente de los otros semirremolques, 0,91 m delante de su pivote, y la cola de los tractos, 1,35 m detrás de su eje equivalente, como en los de AASHTO. Los otros pivotes van sobre el eje equivalente. Los tándems se dibujan a 1,22 m, y el par del DV5, a los 1,2 m de la Figure 3.7.
- **Vías y neumáticos:** el borde exterior de cada rueda, en el costado, con un neumático de 0,30 m.
- **Alturas:** las de la tabla, de 3,4 a 4,6 m. El 4×4 es la excepción: la tabla imprime 1,3 m, el alto del automóvil P de AASHTO, y toma 2,33 m, los del Toyota Land Cruiser 78 con su parrilla de techo, que trae de serie (ver [alturas-vehiculos.md](alturas-vehiculos.md)). El eje delantero del remolque del DV7 toma los 1,25 m de los demás de la biblioteca.
- **Articulación y tiempo de tope a tope:** el manual no los da: no se fija la primera, y el segundo son los 6 s de Austroads.
- **Esquinas:** vivas (chaflán 0).
- **Dibujos:** el 4×4 toma la forma de la serie 70 de Toyota, como el de Mozambique, con los neumáticos del Land Cruiser 78 (225/95R16). El bus lleva la del autocar BUS-12 de AASHTO, y el articulado, la del de REDEVU, los dos con las puertas a la izquierda, porque en Kenia se circula por ese lado. Los camiones y los conjuntos llevan la forma común de los camiones de diseño de la biblioteca.

### Cómo se comprueban

- `crates/steerline_engine/tests/published_radius.rs` pone, a giro máximo, el borde exterior de la rueda delantera exterior de cada uno en su radio, con hasta 1 mm por fuera.
- `crates/steerline_engine/tests/rdm13.rs` comprueba el nombre, la clase, que es su fila de la tabla, el largo total y el de cada unidad, los anchos, las alturas, los ejes de la vista lateral y los enganches, y que el DV5 tiene la planta y el ángulo del DV4 de Mozambique y del de Etiopía. Y los otros dos radios que la Figure 3.6 imprime para el bus, en un giro sostenido: la esquina delantera pasa a 14,15 m, frente a los 14,1 m impresos, y el costado interior, a 7,70 m, **0,30 m por fuera de los 7,4 m**. En el giro de 180°, con la rueda delantera exterior en el radio desde el inicio, el costado interior pasa a 7,75 m, 0,35 m por fuera. Los tres radios de la figura no salen de un mismo ángulo, y rige el menor, el del radio de giro. La prueba deja esas diferencias a la vista (`BUS_INNER_UNREACHED` y `BUS_INNER_UNREACHED_IN_180`).
- La misma prueba hace el giro de 180° del DV5, con la rueda delantera exterior en el radio desde el inicio:

| Giro de 180° del DV5 | Esquina, figura | Esquina, modelo | Interior, modelo | Barrido, modelo |
|---|---|---|---|---|
| En los 12,5 m de su figura | 13,0 | 13,01 | 5,23 | 7,78 |
| A giro máximo, en 13,7 m | 13,0 | 14,17 | 6,92 | 7,24 |

En metros; el barrido sale de las cifras sin redondear. «Esquina» es el radio de la esquina delantera de la carrocería, e «Interior», lo más cerca del centro que pasa la rueda trasera interior. La Figure 3.7 imprime los 12,5 m de la rueda delantera exterior (R₂) y los 0,5 m que sale la carrocería (B), que suman los 13,0 m de la esquina. De la rueda interior no imprime el radio, y su dibujo, sin escala, no sirve para leerlo.

- **En la línea de su figura,** la esquina pasa a 1 cm de la impresa.
- **A giro máximo gira más abierto que su figura,** porque rige el radio de la tabla: la esquina pasa 1,17 m por fuera de la impresa, y el conjunto barre 0,54 m menos que en la línea de la figura (`SEMITRAILER_OUTSIDE_ITS_FIGURE` y `SEMITRAILER_NARROWER`). La traza interior de la misma figura, leída en el manual de Mozambique, se compara en `crates/steerline_engine/tests/ane.rs`: a giro máximo, el conjunto barre 0,28 m menos que ella en el giro de 180°, y 0,40 m menos en el de 150°.
- **Con el pivote sobre el eje del tracto** barrería 7,26 m en la línea de la figura y 6,77 m a giro máximo, 0,53 y 0,47 m menos (`NARROWER_OVER_THE_AXLE`).

El camión (DV4) es el DV2 de Mozambique. La Figure 3.5 dibuja su giro, también con unos 12,5 m en la rueda delantera exterior, pero no imprime ningún radio y sale 1,17 veces más ancha que alta. Corregida, y leída a unos 0,1 m, su rueda trasera interior pasa a 8,3 m del centro. La del modelo, a giro máximo, pasa a 8,44, unos 0,14 m por fuera, y barre tanto como la figura. Es una lectura sobre el dibujo, y no una prueba del repositorio: la figura de Mozambique, más nítida, sí se compara en una (abajo, `INNER_OUTSIDE_THE_FIGURES`).

## Vehículos de referencia de los Países Bajos (CROW), provisionales

Agregados el 2026-12-23, por decisión del mantenedor, **sin haber leído la norma completa**. Sus medidas vienen del pedido n.º 28 del repositorio (2026-12-11). Quien lo hizo las copió de la biblioteca de vehículos de otro programa, que las atribuye a CROW: «CROW 2012 (NL)» y, la del scooter, «CROW 2021 (NL)». CROW es la fundación neerlandesa que publica la ASVV (*Aanbevelingen voor verkeersvoorzieningen binnen de bebouwde kom*) y la publicación 279 (*Karakteristieken van voertuigen en mensen*), de donde deberían salir. El 2026-12-24, el autor del pedido cotejó los siete que trae la ASVV 2021 impresa, y dio la página y la figura de cada uno. Por eso:
- **cinco están cotejados:** el automóvil (figura 5.2/11, p. 159), el camión (figura 5.2/13, p. 164), el tracto con semirremolque (figura 5.2/14, p. 165), el bus articulado y el de dos ejes (figura 5.2/17, p. 170). El de dos ejes se corrigió: la ASVV le da 5,80 m entre ejes, y el pedido le daba 7,28. En los otros cuatro no señaló diferencias: del articulado dio las distancias entre ejes, y de los demás, solo la página y la figura. Los dos primeros ya estaban cotejados: el informe R-2014-38 de SWOV (*Maatgevende normen in de Nederlandse richtlijnen voor wegontwerp*, 2014, tablas 3.5, 3.7, 3.9 y 3.12), el instituto neerlandés de investigación de la seguridad vial, reproduce sus cifras en la ASVV 2012 (figuras 5.2/12 y 5.2/14), y son las del pedido, salvo el ancho del camión: 2,55 m, y los 2,60 m del pedido, solo en los refrigerados;
- **tres toman parte de sus medidas de la publicación 279:** la ambulancia, el largo, el ancho y la batalla (tabla 10.1); el scooter, el alto y el círculo de giro (tabla 12.2), y el carro de bomberos, el alto (tabla 10.2). El resto de los tres sigue sin cotejar;
- en los doce que no están cotejados, el documento de la primera fuente, que el sello dibuja en el plano, termina en «medidas sin cotejar con la norma», y la prueba `every_file_says_it_is_unchecked`, en `crates/steerline_engine/tests/crow.rs`, lo mantiene ahí;
- se publican con ese aviso, también por decisión del mantenedor, hasta que se pueda cotejar cada medida. Según el autor del pedido, la casa rodante, el camión de rescate, la ambulancia, el scooter, los remolques de automóvil y los vehículos agrícolas no están en la ASVV 2021, sino en la publicación 279, donde está también el carro de bomberos (tabla 10.2).

Se agregan los diecisiete del pedido, con «(CROW)» en su nombre:

| Id | Vehículo | Ancho | Largo | Alto | Vol. del. | Entre ejes | Enganches | Vol. tras. | Rueda exterior | Ángulo |
|---|---|---|---|---|---|---|---|---|---|---|
| `nl-crow-scooter-movilidad` | Scootmobiel | 0,72 | 1,32 | 1,30 | 0,15 | 0,92 | — | 0,25 | 1,50 | 48,1° |
| `nl-crow-automovil` | Personenauto | 1,83 | 4,88 | 1,73 | 0,90 | 2,77 | — | 1,21 | 5,79 | 33,3° |
| `nl-crow-ambulancia` | Ambulance | 2,24 | 6,27 | 2,96 | 1,10 | 3,47 | — | 1,70 | 5,79 | 42,9° |
| `nl-crow-casa-rodante` | Camper | 2,50 | 10,00 | 3,30 | 1,60 | 4,40 | — | 4,00 | 7,99 | 37,8° |
| `nl-crow-camion` | Vrachtauto | 2,60 | 12,00 | 4,00 | 1,60 | 6,45 | — | 3,95 | 12,31 | 34,8° |
| `nl-crow-cosechadora` | Landbouwvoertuig 2 | 3,00 | 12,00 | 3,99 | 3,20 | 5,19 | — | 3,61 | — | 31,3° |
| `nl-crow-camion-rescate` | Bergingsvoertuig | 2,55 | 12,00 | 4,00 | 1,60 | 6,45 | — | 3,95 | 12,34 | 34,7° |
| `nl-crow-bomberos` | Brandweerauto | 2,55 | 12,00 | 4,00 | 2,10 | 6,50 | — | 3,40 | 12,00 | 36,2° |
| `nl-crow-bus-2-ejes` | Autobus 1 | 2,55 | 12,02 | 3,60 | 2,72 | 5,80 | — | 3,50 | 10,99 | 35,3° |
| `nl-crow-bus-3-ejes` | Autobus 2 | 2,55 | 15,00 | 3,40 | 2,72 | 7,51 | — | 4,77 | 10,99 | 47,5° |
| `nl-crow-automovil-caballos` | Personenauto + Paardentrailer | 1,83 / 2,20 | 8,38 | 1,73 / 2,96 | 0,90 | 2,77 + 2,40 | +1,21 | 1,10 | 8,08 | 22,4° |
| `nl-crow-automovil-remolque` | Personenauto + Aanhanger | 1,83 / 2,20 | 10,88 | 1,73 / 2,80 | 0,90 | 2,77 + 4,40 | +1,21 | 1,60 | 8,96 | 19,9° |
| `nl-crow-automovil-bote` | Personenauto + Boottrailer | 1,83 / 2,55 | 12,88 | 1,73 / 2,09 | 0,90 | 2,77 + 5,90 | +1,21 | 2,10 | 9,99 | 17,6° |
| `nl-crow-semirremolque` | Trekker Oplegger | 2,60 | 16,50 | 4,00 | 1,55 | 4,40 + 7,03 | −1,05 | 4,57 | 12,58 | 22,6° |
| `nl-crow-tractor-agricola` | Landbouwvoertuig 1 | 3,00 | 18,00 | 3,61 / 4,00 | 1,25 | 3,75 + 6,75 | +1,00 | 5,25 | 12,41 | 19,1° |
| `nl-crow-bus-articulado` | Gelede Bus | 2,55 | 18,75 | 3,60 | 2,72 | 5,80 + 6,00 | +1,80 | 2,43 | 10,99 | 35,3° |
| `nl-crow-camion-remolque` | Vrachtauto + Aanhanger | 2,60 | 19,25 | 4,00 / 1,25 | 1,60 | 5,58 + 2,70 + 4,19 | +3,02 y 0 | 2,16 | 12,49 | 29,4° |

Medidas en metros. «Entre ejes» va del eje delantero al eje trasero, o al centro de su grupo, y, en cada unidad arrastrada, de su pivote o su enganche a su eje equivalente. «Enganches» da dónde va cada uno, desde el eje equivalente de la unidad que tira: por delante (−) o por detrás (+). El voladizo trasero es el de la última unidad. «Rueda exterior» es el radio, calculado, en que gira el borde exterior de la rueda delantera exterior; la cosechadora gira con las traseras.

### Cómo se leyó el pedido

El pedido da números sin decir entre qué puntos los mide. Se leyeron así:
- **El ángulo («Steering lock»),** en el centro del eje directriz, y **la trocha («Track»),** entre los bordes exteriores de los neumáticos. Con las dos lecturas salen círculos que el pedido no menciona: la esquina delantera exterior de los tres camiones rígidos, del camión con remolque, del tracto y del tractor agrícola gira a 13,30 m, con menos de 3 cm de diferencia, y ese es el «draaicirkel» que CROW imprime para su camión y su carro de bomberos (publicación 279, tablas 9.1 y 10.2). En el camión son 12,50 m de radio exterior y 0,80 m que sale la carrocería (tabla 9.1, nota 4, según el autor del pedido): con la esquina a 13,30 m, los camiones giran más abiertos (lado seguro); la rueda delantera exterior de los tres buses gira a 11,00 m, y la del automóvil, a 5,79 m, la mitad de los 11,58 m de «draaicirkel» de la ASVV 2012. La trocha se comprueba también con la de CROW («spoorbreedte»), que va entre centros: 1,56 m en el automóvil y 2,15 m en el camión, 0,18 y 0,26 m menos que la del pedido, el ancho de un neumático. La prueba `the_front_of_each_vehicle_turns_on_a_known_circle` lo comprueba.
- **Las distancias a un grupo de ejes,** al centro del grupo. Así mide CROW la batalla de un tracto (publicación 279, tabla 9.2, nota 5). Lo confirma también el camión: CROW le da 1,60 m de voladizo delantero, 6,45 m de batalla y 3,35 m de voladizo trasero (SWOV, tablas 3.7 y 3.12), que solo suman sus 12,00 m si los 6,45 m van al centro de los dos ejes traseros y los 3,35 m salen del último, 0,60 m más atrás.
- **El remolque del camión:** el pedido dice a la vez que sus dos ejes giran y que su dirección es «rear-fixed». El trasero se toma fijo, como en casi todos los remolques de la biblioteca: barre más (lado seguro).
- **Las cifras de los conjuntos,** de la única forma en que cierran con su largo total. Los siete cierran al centímetro; el cálculo de cada uno está en su ficha.

### Lo que la biblioteca supone

- **El final del tracto del semirremolque,** que el pedido no da: 1,30 m detrás del centro de sus dos ejes. En recto queda bajo el semirremolque.
- **La distancia entre los ejes de un grupo,** solo para dibujarlos: 1,30 m en los demás tándems, 1,31 m en el semirremolque, 1,50 m en el remolque agrícola y 0,72 m en los remolques de automóvil. La del camión no se supone, sale de su voladizo trasero (arriba): 1,20 m, y la misma en el de rescate, de su mismo largo y su misma batalla.
- **Los neumáticos:** de 0,30 m de ancho, como en la mayoría de los vehículos de diseño, salvo en el automóvil (0,18 m) y en los tres camiones rígidos (0,26 m), que salen de la trocha de CROW, en el scooter (0,10 m), en los remolques de automóvil (0,20 m), en el tractor (0,55 y 0,65 m) y su remolque (0,50 m) y en la cosechadora (0,60 m).
- **Los remolques de los automóviles:** sus ruedas asoman de la caja o del bote, así que la planta los escalona, y el ancho de la unidad es el de las ruedas.
- **Alturas:** el pedido no las da. Siguen la regla de los vehículos de diseño sin alto (ver [alturas-vehiculos.md](alturas-vehiculos.md)), salvo cuatro, que toman el que CROW imprime: 1,73 m el automóvil, el percentil 95 de los neerlandeses; 1,30 m el scooter, el extremo superior de su rango, y 4,00 m el camión y el carro de bomberos. A los buses y a los vehículos agrícolas CROW les da el máximo legal, 4,00 m, y no el alto de un vehículo: por eso siguen la regla. Los tres buses toman el de los buses de línea más altos de los comunes en el registro neerlandés de matrículas (RDW).
- **Tiempo de tope a tope:** los 6 s del pedido, que son también los de la mayoría de los vehículos de diseño.
- **Esquinas:** vivas (chaflán 0).

### Lo que hay que cotejar con la norma

- **El camión con remolque:** la ASVV 2021 le da 18,75 m como largo máximo (figura 5.2/15, p. 166), y la publicación 327, 19,25 m solo en casos excepcionales. Falta saber cuál de las medidas del pedido es 0,50 m menor. Mientras tanto se mantienen, por ser las mayores (lado seguro).
- **El bus de tres ejes:** la tabla de la ASVV 2021 (figura 5.2/17, p. 170) deja en blanco su batalla y su voladizo trasero.
- **Los ángulos:** la ASVV no da el de las ruedas ni el de la articulación, así que son los del pedido, salvo el del scooter, que sale de su círculo de giro. El del bus de dos ejes es el que el pedido da al articulado, que tiene la misma parte delantera. Falta cotejar los círculos de giro de los buses, del tracto y del camión con remolque.
- **El tracto con semirremolque:** falta saber qué cifras imprime la figura 5.2/14; la publicación 279 (2010, tabla 21) da 2,55 m de ancho, 4,42 m de batalla y 1,10 m del pivote al eje, donde el pedido da 2,60, 4,40 y 1,05.
- **El bus de dos ejes:** sus 12,02 m son una suma; falta saber si la figura 5.2/17 imprime un largo. Los 13,50 m del pedido son el máximo legal (Directiva 96/53/CE, anexo I).
- **La ambulancia:** su voladizo delantero, su trocha y su ángulo. CROW dice que el ancho que le imprime es una estimación.
- **El scooter:** CROW da rangos, de 1,18 a 1,50 m de largo y de 0,58 a 1,10 m de ancho, y no sus voladizos ni su batalla (publicación 279, tabla 12.2). Las medidas del pedido caben en ellos.
- **El ancho de los camiones:** CROW les da 2,55 m, y 2,60 m solo a los refrigerados; el camión, el tracto y el camión con remolque toman 2,60 m, el mayor.
- **La batalla del camión:** la publicación 327 dice medirla hasta el último eje (figura 5, nota 4), pero así las cifras de CROW suman 11,40 m y no 12,00. Se lee hasta el centro de los dos ejes traseros, que barre más (lado seguro).
- **La casa rodante** parece usar el mayor valor de cada rango de CROW, y no su vehículo de referencia.
- **Los remolques de automóvil** no aparecen en ninguna página de CROW que se haya podido leer.
- **El bus biarticulado** de la ASVV 2021, con 5,80, 7,15 y 6,45 m entre sus ejes (figura 5.2/17), no está en el pedido. Para agregarlo faltan sus voladizos y sus articulaciones.
- **La fricción lateral:** la ASVV 2021 no trae una tabla por velocidad. Su figura 10.1/3 relaciona el radio, la velocidad de proyecto y el peralte, y el texto remite al *Handboek wegontwerp* de 2013. Los Países Bajos siguen sin una tabla propia.

## Vehículos de diseño de Indonesia (PDGJ)

Recopilado el 2026-12-24. Fuente: Direktorat Jenderal Bina Marga, la dirección de carreteras del ministerio de obras públicas de Indonesia, *Pedoman Desain Geometrik Jalan* (PDGJ), Pedoman No. 13/P/BM/2021, en vigor por la Surat Edaran No. 20/SE/Db/2021:
- Tabel 5-9 «Dimensi dan Radius putar kendaraan desain sesuai Kelas Penggunaan Jalan», p. 61: el largo, el ancho, el alto, los voladizos, las distancias entre ejes y los radios de giro de sus diecisiete vehículos;
- Gambar 5-3 a 5-6, pp. 62 a 65: las plantillas de giro de cuatro de ellos, con el ángulo de las ruedas al terminar cada giro («Sudut Kemudi»);
- p. 59: qué mide cada radio. El RPK es el del centro del eje delantero («radius putar senter as depan kendaraan»).

La guía de intersecciones de la misma dirección, *Perencanaan Teknis Geometrik Simpang* (Pedoman No. 08/P/BM/2024), repite cuatro (Tabel 3, p. 17). La tabla sale de Lawalata y Rahman, *Kendaraan Desain dan Radius Putar untuk Desain Geometrik Jalan di Indonesia* (Jurnal Jalan-Jembatan, vol. 37, n.º 1, 2020), del mismo ministerio, que da las cotas con tres decimales (Tabel 9, p. 56) y con el que se resolvieron las filas que no cierran.

Se agregan dieciséis, con «(PDGJ)» en su nombre:

| Id | Vehículo | Ancho | Largo | Alto | Vol. del. | Entre ejes | Enganches | Vol. tras. | Radio | Ángulo |
|---|---|---|---|---|---|---|---|---|---|---|
| `id-pdgj-automovil` | Toyota Avanza | 1,66 | 4,19 | 1,69 | 0,75 | 2,65 | — | 0,79 | 4,72 | 34,155° |
| `id-pdgj-minibus-5` | Toyota Hiace | 1,88 | 5,38 | 2,29 | 1,07 | 3,11 | — | 1,20 | 5,61 | 33,667° |
| `id-pdgj-minibus-6` | Isuzu ELF NLR 55 BLX | 1,84 | 6,17 | 2,59 | 1,11 | 3,36 | — | 1,70 | 6,72 | 30,000° |
| `id-pdgj-bomberos-2-ejes` | Truk Pemadam Kebakaran 2 | 2,40 | 7,73 | 3,79 | 1,25 | 4,28 | — | 2,20 | 6,66 | 39,989° |
| `id-pdgj-bus-urbano-7` | Bus Angkutan Masal Sedang | 2,15 | 7,30 | 3,15 | 1,24 | 3,74 | — | 2,32 | 5,81 | 40,070° |
| `id-pdgj-bus-7` | Bus Mitsubishi Kecil | 2,10 | 7,26 | 3,30 | 1,48 | 3,78 | — | 2,00 | 5,88 | 40,005° |
| `id-pdgj-bus-8` | Bus Sedang Mitsubishi FE84GBC(4x2) | 2,10 | 7,68 | 3,05 | 1,48 | 3,85 | — | 2,35 | 5,99 | 39,996° |
| `id-pdgj-camion-9` | Truk Hino 500 Cargo FG 260 JM (T1.2) | 2,49 | 8,85 | 3,79 | 1,28 | 5,08 | — | 2,49 | 7,90 | 40,019° |
| `id-pdgj-camion-8` | Truk Isuzu Giga FVR 34 S 245 PS (T1.2) | 2,49 | 7,60 | 3,79 | 1,25 | 4,30 | — | 2,05 | 6,69 | 39,997° |
| `id-pdgj-bomberos-3-ejes` | Truk Pemadam Kebakaran 1 | 2,49 | 9,93 | 3,98 | 1,40 | 5,325 | — | 3,205 | 8,17 | 40,676° |
| `id-pdgj-bus-urbano-12` | Bus angkutan massal ukuran besar | 2,50 | 11,95 | 3,50 | 2,46 | 6,00 | — | 3,49 | 9,33 | 40,022° |
| `id-pdgj-camion-3-ejes` | Truk Hino 500 Cargo FL 245 JW (T1.22) | 2,49 | 11,95 | 3,98 | 1,28 | 6,505 | — | 4,165 | 10,06 | 40,287° |
| `id-pdgj-camion-12` | Truk Isuzu Giga FVR 34 U (T1.2) | 2,49 | 11,95 | 3,79 | 1,25 | 6,60 | — | 4,10 | 10,27 | 39,990° |
| `id-pdgj-bus-12` | Bus Besar | 2,50 | 12,10 | 3,40 | 2,90 | 5,80 | — | 3,40 | 9,03 | 39,964° |
| `id-pdgj-semirremolque-4-ejes` | Truk Gandengan Hino 4 sumbu (T1.2+2.2) | 2,51 | 16,20 | 4,20 | 1,70 | 4,30 + 6,05 | −0,20 | 4,35 | 9,81 | 25,997° |
| `id-pdgj-semirremolque-6-ejes` | Truk Tempelan Hino 6 sumbu (T1.22+222) | 2,50 | 16,40 | 4,20 | 1,20 | 4,00 + 8,73 | −0,13 | 2,60 | 10,24 | 22,993° |

Medidas en metros. «Entre ejes» va del eje delantero al eje trasero, o al centro de su grupo, y, en el semirremolque, de su pivote a su eje equivalente. «Enganches» da dónde va el pivote desde el eje equivalente del tracto: por delante (−). El voladizo trasero es el de la última unidad.

### Lo que la biblioteca deriva o supone

- **El radio, en el centro del eje delantero:** el RPK. Con él salen también los radios interiores del giro de 180° y los ángulos de las ruedas de sus plantillas. El radio de la rueda delantera exterior (RPM) no se usa, aunque daría un ángulo algo menor en quince de los dieciséis: es el de una traza que todavía no llega al giro sostenido, y con él trece barrerían por dentro menos que la guía, hasta 0,29 m en el giro de 180° (`OUTSIDE_ON_THE_WHEEL_RADIUS`). Es una excepción a la regla de tomar el ángulo menor.
- **Los ángulos de las plantillas no son el tope de la dirección,** sino los que alcanzan las ruedas al terminar los giros de 45°, 90° y 180°.
- **El bus de 7,26 m:** la tabla imprime 7,05 m de largo, menos de lo que suman sus cotas. Se toma la suma, la mayor.
- **El carro de bomberos de 3 ejes:** a su fila le faltan 1,45 m para su largo impreso, los mismos en el artículo. Es la separación de un segundo eje trasero, que la fila no imprime: con el par, el radio interior de su giro de 180° sale a 5,02 m, frente a los 5,08 m impresos; con un solo eje, a 5,53.
- **El semirremolque de 4 ejes:** la tabla cruzó su ancho y sus voladizos con los de la fila anterior. Con los voladizos del artículo, 1,70 y 3,70 m, suma justo los 16,20 m. Del ancho se dejan los 2,51 m de la tabla, por ser el mayor: el artículo le da 2,5. La tabla lo llama camión con remolque («Truk Gandengan»), pero sus ejes son los de un semirremolque, sus autores lo clasifican así (T1.2-22) y solo así llega por dentro a sus radios. La norma no da el pivote: va 0,20 m delante del eje trasero del tracto, donde el modelo da el radio interior impreso del giro de 180°, 5,37 m. Por eso, ese radio no comprueba nada.
- **El semirremolque de 6 ejes:** la tabla y la figura difieren, 16,40 y 16,20 m de largo y 8,73 y 8,60 m del pivote al centro de los ejes. Mandan las cotas de la tabla, las mayores; de la figura salen el pivote y el frente del semirremolque. Las cotas de la fila suman 16,50 m. Los 0,10 m que sobran salen de la cola, que queda a 1,30 m del último eje y no a los 1,40 impresos. La huella del giro no cambia con eso: la cola solo asoma al entrar en él, y con esos 0,10 m asomaría 1 cm más.
- **Vías y neumáticos:** el borde exterior de cada rueda, en el costado, con un neumático de 0,30 m.
- **Alturas:** las de la tabla en el automóvil, el minibús de 5,38 m y los buses. En los camiones y en el minibús de 6,17 m la tabla imprime el alto del chasis con cabina, sin carrocería: toman el de un vehículo carrozado. Los dos semirremolques toman el máximo legal, 4,20 m, al que llegan con un contenedor. Los dos carros de bomberos, sin alto en la tabla, toman el de los camiones con caja, por una excepción declarada (ver [alturas-vehiculos.md](alturas-vehiculos.md)).
- **Articulación y tiempo de tope a tope:** la norma no los da: no se fija la primera, y el segundo son los 6 s de Austroads, como en los demás vehículos de diseño cuya norma no lo da.
- **Esquinas:** vivas (chaflán 0).

### Cómo se comprueban

- `crates/steerline_engine/tests/published_radius.rs` pone, a giro máximo, el centro del eje delantero de cada uno en su RPK, con hasta 1 mm por fuera.
- `crates/steerline_engine/tests/pdgj.rs` comprueba el nombre, la clase, que es su fila de la tabla, el largo, los anchos, las alturas, los ejes de la vista lateral y los pivotes. Y compara los giros, con el centro del eje delantero en el RPK desde el inicio, con lo que imprime la guía:
  - en el de 180°, la esquina delantera pasa por el radio máximo (Rmaks) o por fuera: hasta 0,17 m, y 0,26 y 0,35 m en los dos buses de 12 m;
  - en los de 25°, 45°, 90°, 135° y 180°, la rueda trasera interior llega al mínimo de cada giro (Rmin) o pasa por dentro, salvo 4 cm en el minibús de 5,38 m, a 180° (`MINIBUS_UNREACHED`), 2 cm en el bus urbano de 11,95 m, a 90°, y 1 cm en otros cuatro vehículos;
  - los vehículos rígidos pasan por dentro hasta 0,24 m, a 135°. Los semirremolques barren más que la guía en los giros intermedios: a 90°, 0,43 m más el de 4 ejes y 0,66 m más el de 6, y a 135°, 0,24 y 0,27 m más. El de 6 ejes barre además 0,20 m más a 180°, 0,13 de ellos porque lleva las cotas de la tabla y no las de su figura;
  - las ruedas de los cuatro con plantilla llegan a los doce ángulos impresos, a 0,1° o menos.

### Lo que no se agregó

- **El n.º 15,** «Truk Gandengan Hino 5 sumbu (T1.22+2.2)», de 16,80 m: sus ejes no corresponden a su código, sus cotas no suman su largo, tampoco en el artículo, y dos vehículos distintos describen sus radios.

## Vehículos de diseño de Irlanda (DN-GEO-03060)

Recopilado el 2026-12-24. Fuente: Transport Infrastructure Ireland (TII), que administra las carreteras nacionales y los tranvías de Irlanda, *Geometric Design of Junctions (priority junctions, direct accesses, roundabouts, grade separated and compact grade separated junctions)*, DN-GEO-03060, mayo de 2023:
- Appendix A «Design Vehicles», pp. 170 y 171: una lámina por vehículo, con su vista lateral acotada, su largo, su ancho, su alto, su vía, su tiempo de tope a tope y su radio de giro, entre bordillos («Curb to Curb») o entre muros («Wall to Wall»);
- apartado 4.2.5, p. 30, y Figure 4.2, p. 31: qué recorren los neumáticos («Tracking») y qué la carrocería («Swept Path»);
- Table 6.1, p. 75, con la Figure 6.6, p. 74, y Table 5.6, p. 53: los anillos de las rotondas de un carril y el ancho de un carril en curva.

La norma pide comprobar con esos vehículos las trayectorias de las intersecciones (apartados 4.2.5 y 4.3, p. 30). Se agregan seis de los siete, con «(DN-GEO-03060)» en su nombre:

| Id | Vehículo | Ancho | Largo | Alto | Vol. del. | Entre ejes | Enganches | Vol. tras. | Radio | Ángulo |
|---|---|---|---|---|---|---|---|---|---|---|
| `ie-dngeo-automovil` | DB32 Private Car | 1,715 | 4,223 | 1,94 | 0,762 | 2,692 | — | 0,769 | 5,78 | 32,046° |
| `ie-dngeo-bus` | 'Standard' Rigid Bus | 2,55 | 12,00 | 3,40 | 2,80 | 6,00 | — | 3,20 | 10,77 | 50,558° |
| `ie-dngeo-bus-articulado` | Bendi-Bus | 2,50 | 17,87 | 3,40 | 2,65 | 6,20 + 5,10 | +1,00 | 2,92 | 11,50 | 36,315° |
| `ie-dngeo-camion` | 11m (Large) Rigid Truck (12.5m min. radius) | 2,50 | 11,00 | 4,25 | 1,25 | 6,55 | — | 3,20 | 12,50 | 37,559° |
| `ie-dngeo-semirremolque` | FTA Design Articulated Vehicle (1998) | 2,55 | 16,48 | 3,87 | 1,36 | 3,80 + 7,80 | −0,68 | 4,20 | 6,55 | 42,825° |
| `ie-dngeo-camion-remolque` | FTA Design Drawbar Vehicle (1998) | 2,55 | 18,751 | 3,745 | 1,365 | 5,588 + 6,15 | +1,788 | 3,86 | 10,00 | 38,369° |

Medidas en metros. «Entre ejes» va del eje delantero al eje trasero, o al centro de su grupo, y, en cada unidad arrastrada, de su pivote, su enganche o su articulación a su eje equivalente. «Enganches» da dónde va cada uno, desde el eje equivalente de la unidad que tira: por delante (−) o por detrás (+). El voladizo trasero es el de la última unidad. El radio es entre muros en el bus, donde la lámina imprime 10,771 m, y en el camión, y entre bordillos en los demás.

### Lo que la biblioteca deriva o supone

- **Dónde se mide el radio.** Entre bordillos, en la cara exterior del neumático delantero exterior. Entre muros, en la esquina delantera de la carrocería. Son las dos trazas que distingue la norma.
- **El bus gira muy cerrado:** 50,6°, más que cualquier bus real de unos 12 m de la biblioteca; el que más gira, el Mercedes-Benz eCitaro, llega a 49,2°. El radio impreso, 10,771 m entre muros, se lee sin duda en la lámina y se usa tal cual. Un bus real lo alcanza: la ficha del eCitaro, de casi las mismas medidas, da 10,607 m a su carrocería. El ángulo sale mayor porque la esquina de un vehículo de diseño es viva y la del eCitaro, redondeada: con un frente como el suyo, de 0,40 m de radio, serían 49,0°.
- **El tracto con semirremolque no sostiene el círculo de su radio.** Es el de un giro corto, como el de una intersección: en uno más largo, el semirremolque se cerraría hacia el centro. Los otros cinco sí sostienen el suyo.
- **La vía.** La lámina no dice entre qué puntos la mide. Se lee entre las caras exteriores de los neumáticos, porque en el camión, en el bus articulado y en el autocar es igual al ancho de la carrocería. Por eso las ruedas van por dentro del costado en cuatro vehículos: 0,043 m en el automóvil, 0,10 m en el bus y 0,04 m en los dos conjuntos. En el automóvil y en los dos conjuntos, la lámina da la mayor de sus ejes («Max Track Width») sin decir de cuál, y se toma en todos: si la delantera fuera 0,10 m más angosta, el ángulo sería de 0,20 a 0,35° menor. El neumático, que la norma no da, se supone de 0,30 m.
- **Los voladizos traseros** del automóvil, del bus y del camión no están acotados: son lo que falta para el largo.
- **Los grupos de ejes:** un eje equivalente en su centro.
- **El bus articulado.** La lámina acota cada cuerpo hasta la articulación y dibuja el fuelle centrado en ella, de 0,60 a 0,64 m a cada lado. La carrocería trasera empieza 0,60 m detrás de la articulación. La delantera termina 0,50 m antes, y no 0,60: la lámina dibuja la rueda del segundo eje sobre el fuelle, y así la carrocería la cubre.
- **El camión con remolque.** El remolque es de ejes centrales y no lleva eje delantero, así que es una sola unidad. Su caja empieza 2,19 m detrás del enganche.
- **Alturas:** la impresa en el camión, en el tracto con semirremolque y en el camión con remolque. La norma da una sola por conjunto, que se aplica a sus dos unidades, aunque dibuja el remolque más bajo, a unos 3,39 m. El automóvil y los dos buses toman la de un vehículo real, más alta que la impresa: 1,94 m el automóvil, y no 1,392; 3,40 m el bus, y no 3,069, y 3,40 m el articulado, y no 2,751. Las razones están en [alturas-vehiculos.md](alturas-vehiculos.md).
- **Articulación:** las láminas rotulan «Max Horiz» y «Max Vert» junto al enganche, sin cifras. No se fija.
- **Tiempo de tope a tope:** el que imprime cada lámina, 3, 4 o 6 s (ver [fuentes-tope-a-tope.md](fuentes-tope-a-tope.md)).
- **Esquinas:** vivas (chaflán 0). Las láminas solo dibujan la vista lateral.
- **Dibujos:** el automóvil es un utilitario deportivo corto, con la forma del Toyota Land Cruiser; el bus, el BYD ADL Enviro200EV que circula en Athlone, y el articulado, uno urbano de piso bajo. Los dos buses llevan los colores de Transport for Ireland, la red de transporte público del país, y las puertas a la izquierda, porque en Irlanda se circula por ese lado. Los camiones y el tracto llevan la forma común de los camiones de diseño de la biblioteca.

### Cómo se comprueban

- `crates/steerline_engine/tests/published_radius.rs` pone, a giro máximo, la cara exterior de la rueda delantera exterior de cada uno en su radio, o, en el bus y en el camión, la esquina delantera de la carrocería, con hasta 1 mm por fuera.
- `crates/steerline_engine/tests/lock_to_lock.rs` comprueba los seis tiempos de tope a tope.
- `crates/steerline_engine/tests/dn_geo_03060.rs` comprueba el nombre, la clase, que es el título de su lámina, el largo total y el de cada carrocería, los anchos, las alturas, los ejes de la vista lateral, los enganches y la vía, y que solo el tracto con semirremolque no sostiene su círculo. Y compara cada vehículo, en un giro en régimen, con las dos tablas:
  - **Rotondas de un carril (Table 6.1).** Con la esquina delantera en el radio exterior de cada anillo, el costado interior de los seis queda por fuera del radio interior en los ocho anillos. En el menor, el bus articulado no puede girar tan cerrado: a tope, su esquina pasa a 13,12 m, **0,12 m por fuera de los 13,0 m**. La norma admite que el vehículo entre hasta 0,3 m en el metro de holgura (p. 73). La diferencia queda a la vista en `ARTICULATED_BUS_OVER_THE_SMALLEST_RING`.
  - **Ancho de un carril en curva (Table 5.6).** Los seis caben en los nueve radios.

El tracto con semirremolque barre bastante menos que las dos tablas:

| Radio exterior del anillo | 13,0 | 13,4 | 13,9 | 14,4 | 15,0 | 15,6 | 16,3 | 17,0 |
|---|---|---|---|---|---|---|---|---|
| Radio interior impreso | 3,0 | 4,0 | 5,0 | 6,0 | 7,0 | 8,0 | 9,0 | 10,0 |
| Radio interior del semirremolque | 6,02 | 6,64 | 7,38 | 8,09 | 8,91 | 9,70 | 10,59 | 11,47 |

| Radio interior de la curva | 10 | 15 | 20 | 25 | 30 | 40 | 50 | 75 | 100 |
|---|---|---|---|---|---|---|---|---|---|
| Ancho del carril impreso | 8,4 | 7,1 | 6,2 | 5,7 | 5,3 | 4,7 | 4,4 | 4,0 | 3,8 |
| Ancho que barre el semirremolque | 5,83 | 4,99 | 4,47 | 4,14 | 3,90 | 3,58 | 3,39 | 3,12 | 2,98 |

- **La Table 6.1 no es de este vehículo.** Viene de la norma irlandesa anterior de rotondas (*Geometric Design of Roundabouts*, DN-GEO-03033, enero de 2009, retirada). Su vehículo de diseño es un articulado de 15,5 m con un solo eje al final del semirremolque, y ella misma dice que uno de 16,5 m pide menos (7.15, p. 7/3). La prueba arma ese vehículo con el tracto de la lámina, y el modelo barre los ocho anillos a 5 cm o menos. Para eso ajusta una sola medida, la del pivote al eje, que ninguna de las dos normas da: con 9,80 m salen los ocho, y con 0,10 m más o menos, el menor se aparta 0,27 o 0,19 m.
- **La Table 5.6 da anchos de carril,** no de barrido, y no dice cuánta holgura llevan. La Table F.2 (p. 201) los repite, como suficientes para la trayectoria de un vehículo pesado, y la norma dimensiona las intersecciones con prioridad, las de esa tabla, para un articulado de 16,5 m que gira más ancho que los permitidos (4.3, p. 30).

La prueba deja las dos diferencias a la vista, valor por valor (`SEMITRAILER_CLEAR_OF_THE_RING` y `SEMITRAILER_ROOM_IN_THE_LANE`).

### Lo que no se agregó

- **El autocar de 15 m,** «15m 6WS Luxury Coach» (p. 171). La lámina da sus cotas y su radio entre muros, 12,490 m, pero no qué ejes giran: su nombre dice seis ruedas directrices, tres ejes de los cuatro, y el dibujo marca iguales los cuatro. Según qué eje se tome fijo, el ángulo de la dirección va de 52° a 70°.
- **Una tabla de fricción lateral.** La norma de trazado (*Rural Road Link Design*, DN-GEO-03031, mayo de 2023) da radios mínimos por velocidad y peralte (Table 1.3, p. 10, y Table 9.3, p. 83), y la fuerza lateral que toma el pavimento, de 0,04 a 0,12, según el peralte (Figure 3.1, p. 23). No da una fricción por velocidad.

## Vehículos de diseño de Letonia (LVC)

Recopilado el 2026-12-24. Fuente: VSIA «Latvijas Valsts ceļi» (LVC), la empresa estatal que administra las carreteras de Letonia, *Ieteikumi ceļu projektēšanai. Vienlīmeņa ceļu mezgli* (recomendaciones para el proyecto de carreteras: intersecciones a nivel), agosto de 2025, anexo B «Aprēķina transportlīdzekļa trajektorija»:
- B.1. tabula «Aprēķina transportlīdzekļu izmēri», p. 108: el largo, la distancia entre ejes, los voladizos, el ancho sin espejos, el alto y el radio exterior de giro de sus once vehículos;
- B.2. a B.11. attēls, pp. 110 a 117: una lámina por vehículo, salvo la primera, que lleva dos. Cada una trae la vista lateral acotada, la planta a escala y las trayectorias de las ruedas y de la carrocería en diez giros, de 18° a 180°. Rotula tres cifras: el radio de la carrocería, que es el de la tabla, el de la rueda delantera exterior y lo que sale la cola.

Se agregan los once, con «(LVC)» en su nombre: la guía no lleva código, y se nombra por las siglas de su editor.

| Id | Vehículo | Ancho | Largo | Alto | Vol. del. | Entre ejes | Enganches | Vol. tras. | Radio | Ángulo |
|---|---|---|---|---|---|---|---|---|---|---|
| `lv-lvc-automovil` | Vieglais pasažieru transportlīdzeklis (L=4.88m) | 1,89 | 4,88 | 2,00 | 0,92 | 2,86 | — | 1,10 | 5,85 | 39,096° |
| `lv-lvc-furgon` | Kravas transportlīdzeklis < 3,5 t (L=6.84m) | 2,07 | 6,84 | 2,75 | 1,01 | 4,33 | — | 1,50 | 7,65 | 44,263° |
| `lv-lvc-camion-2-ejes` | Kravas transportlīdzeklis > 3,5 t (2-asu, L=9.22m) | 2,30 | 9,22 | 4,00 | 1,36 | 5,17 | — | 2,69 | 9,46 | 42,235° |
| `lv-lvc-camion-3-ejes` | Kravas transportlīdzeklis > 3,5 t (3-asu, L=9.70m) | 2,55 | 9,70 | 4,00 | 1,50 | 5,28 | — | 2,92 | 10,30 | 39,179° |
| `lv-lvc-camion-recolector` | Atkritumu izvešanas transportlīdzeklis (3-asu, L=9.90m) | 2,55 | 9,90 | 3,55 | 1,53 | 4,77 | — | 3,60 | 10,25 | 35,008° |
| `lv-lvc-bus-12` | Autobuss (2-asu, L=12.00m) | 2,55 | 12,00 | 3,80 | 2,80 | 5,90 | — | 3,30 | 10,50 | 52,035° |
| `lv-lvc-bus-13` | Autobuss (3-asu, L=13.70m) | 2,55 | 13,70 | 3,80 | 2,87 | 6,35 | — | 4,48 | 11,25 | 50,842° |
| `lv-lvc-bus-15` | Autobuss (3-asu, L=15.00m) | 2,55 | 14,95 | 3,80 | 2,89 | 7,14 | — | 4,92 | 11,95 | 53,823° |
| `lv-lvc-bus-articulado` | Autobuss (Posmainais, L=18.00m) | 2,55 | 18,00 | 3,80 | 2,70 | 5,90 + 4,21 | +1,79 | 3,40 | 11,40 | 43,541° |
| `lv-lvc-semirremolque` | Vilcējs ar puspiekabi (L=16.50m) | 2,55 | 16,50 | 4,00 | 1,43 | 3,95 + 7,60 | −0,73 | 4,25 | 7,90 | 41,213° |
| `lv-lvc-camion-remolque` | Kravas transportlīdzeklis ar piekabi (L=18.75m) | 2,55 | 18,75 | 4,00 / 1,25 | 1,50 | 5,28 + 2,91 + 4,84 | +2,92 y 0 | 1,30 | 10,30 | 39,179° |

Medidas en metros. «Entre ejes» va del eje delantero al eje trasero, o al centro de su grupo, salvo en los buses de tres ejes, donde va al motriz; y, en cada unidad arrastrada, de su pivote o su enganche a su eje equivalente. «Enganches» da dónde va cada uno, desde el eje equivalente de la unidad que tira: por delante (−) o por detrás (+). El voladizo trasero es el de la última unidad.

### Lo que la biblioteca deriva o supone

- **El radio, en la esquina delantera exterior de la carrocería.** Las láminas llevan el radio de la tabla hasta la línea «Virsbūves pārkares trajektorija», la del voladizo de la carrocería, y rotulan otro más corto hasta la de las ruedas, «Riteņu trajektorija». δ = atan(L / (√(R² − (L + a)²) − w / 2)) (`BODY_ONLY`), con L la distancia entre ejes, a el voladizo delantero y w el ancho.
- **El radio de la rueda no pide otro ángulo.** Con la esquina en el radio de la tabla, la rueda delantera exterior gira, dentro del círculo, de 0,02 a 0,05 m por dentro del radio que le rotula la lámina. Pero la lámina lo acota en la perpendicular a la salida de 180°, cuando el eje delantero ya salió del círculo y la rueda se abre: ahí, la del modelo pasa por la cifra impresa.
- **La maniobra de las láminas.** La guía no la describe, y se dedujo de ellas. La dirección va del centro a su tope, a ritmo constante, en 8,33 m de recorrido del eje delantero, y ese eje sale del círculo por la recta tangente. Ese recorrido lo fijan las salidas de cola: las de los buses de tres ejes y la del semirremolque, las más sensibles, piden de 8,28 a 8,36 m. Es lo que se avanza en 3 s a 10 km/h, la mitad de un tope a tope de 6 s; la guía solo recomienda 15 km/h para simular un giro (p. 40), y no dice con qué velocidad ni con qué tiempo trazó los de sus láminas.
- **Los buses de tres ejes giran sobre el motriz,** el primero de los dos traseros, hasta donde la tabla mide la distancia entre ejes. La lámina acota también el centro de los dos, 0,70 m detrás. Con el giro ahí, la rueda pasaría unos 0,20 m por dentro de su radio, y la cola saldría de 0,21 a 0,24 m menos que lo impreso. El último eje se dibuja 1,40 m detrás del motriz. La guía no dice si es direccional.
- **Los buses giran muy cerrado:** 52,0° el de 12 m, 50,8 y 53,8° los de tres ejes, y 43,5° el articulado, más que los buses reales de la biblioteca, que llegan a 49,3° los rígidos y a 42,3° los articulados. Son los ángulos que piden los radios de la tabla, y sus láminas los confirman.
- **La distancia entre ejes del tracto:** la tabla imprime 2,95 m, y la lámina, 3,95 m. Se toman estos: solo con ellos suma el tracto los 6,20 m de su fila, y solo con ellos salen las cifras de la lámina.
- **Ejes equivalentes:** en el centro de los dos ejes traseros de los camiones, y en el del medio de los tres del semirremolque, donde los toma la tabla.
- **El bus articulado:** la lámina acota la unión, a 10,39 m del frente, y dibuja el fuelle sin acotarlo, de unos 0,65 m por lado. Se toman 0,60 m, para que las dos carrocerías salgan más largas (lado seguro).
- **El remolque del camión** lleva dos unidades, como gira: su eje delantero con la lanza y la caja sobre él. La lanza va del enganche, en la cola del camión, al centro de ese eje, y su unidad termina en el borde de los neumáticos, 0,50 m detrás, leídos en la vista lateral.
- **Vías y neumáticos:** el borde exterior de cada rueda, en el costado, como lo dibujan las plantas, con un neumático de 0,30 m.
- **Alturas:** las de la tabla, de 2,00 a 4,00 m (ver [alturas-vehiculos.md](alturas-vehiculos.md)). La tabla marca la de los buses, 3,80 m, con una llamada cuya nota la guía no imprime. El eje delantero del remolque, que la guía no acota, toma los 1,25 m de los demás de la biblioteca.
- **Articulación y tiempo de tope a tope:** la guía no los da: no se fija la primera, y el segundo son los 6 s de Austroads, como en los demás vehículos de diseño cuya norma no lo da.
- **Esquinas:** vivas (chaflán 0), como las dibujan las plantas.
- **Dibujos:** el automóvil toma la forma del Toyota Land Cruiser de la biblioteca, y el furgón, la del IVECO Daily. Los buses son de línea, de entrada baja, y el articulado, de piso bajo. Los cuatro llevan las puertas que dibuja su lámina, el techo a 3,40 m y los equipos encima, hasta los 3,80 m. Los camiones y los dos conjuntos llevan la forma común de los camiones de diseño de la biblioteca.

### Cómo se comprueban

- `crates/steerline_engine/tests/published_radius.rs` pone, a giro máximo, la esquina delantera exterior de cada uno en el radio de la tabla, con hasta 1 mm por fuera.
- `crates/steerline_engine/tests/lvc.rs` comprueba el nombre, la clase, que es su fila de la tabla, el largo, los anchos, las alturas, los ejes de la vista lateral y los enganches. Y repite el giro de 180° de cada lámina, con la maniobra que se dedujo de ellas y con ese mismo ángulo:

| Id | Rueda, lámina | Rueda, modelo | Cola, lámina | Cola, modelo | Interior, lámina | Interior, modelo |
|---|---|---|---|---|---|---|
| `lv-lvc-automovil` | 5,32 | 5,328 | 0,02 | 0,024 | 2,60 | 2,575 |
| `lv-lvc-furgon` | 7,00 | 7,013 | 0,04 | 0,045 | 3,40 | 3,408 |
| `lv-lvc-camion-2-ejes` | 8,60 | 8,606 | 0,21 | 0,206 | 4,55 | 4,545 |
| `lv-lvc-camion-3-ejes` | 9,40 | 9,410 | 0,24 | 0,236 | 5,24 | 5,204 |
| `lv-lvc-camion-recolector` | 9,41 | 9,411 | 0,42 | 0,421 | 5,56 | 5,535 |
| `lv-lvc-bus-12` | 8,37 | 8,379 | 0,42 | 0,421 | 3,37 | 3,329 |
| `lv-lvc-bus-13` | 9,09 | 9,093 | 0,97 | 0,970 | 3,89 | 3,896 |
| `lv-lvc-bus-15` | 9,70 | 9,700 | 1,24 | 1,239 | 3,96 | 3,946 |
| `lv-lvc-bus-articulado` | 9,56 | 9,563 | 0,42 | 0,411 | 3,67 | 3,670 |
| `lv-lvc-semirremolque` | 7,03 | 7,043 | 0,99 | 0,987 | 2,90 | 2,892 |
| `lv-lvc-camion-remolque` | 9,40 | 9,410 | 0,24 | 0,241 | 3,13 | 3,149 |

En metros. «Rueda» es el radio de la rueda delantera exterior; «Cola», lo que sale la cola del costado de partida, e «Interior», lo más cerca del centro del círculo que pasa una rueda interior. Las dos primeras cifras de la lámina están impresas; la del interior se leyó sobre su imagen, a un píxel, que mide 0,05 m (0,03 m en la del recolector). La prueba admite 15 mm en la rueda, 1 cm en la cola y 5 cm en el interior.

La misma prueba deja otras tres cosas a la vista:
- la lanza del remolque, que la biblioteca toma de todo el ancho y la lámina dibuja como una línea, sale 0,28 m, 4 cm más que los 0,24 m impresos (`DRAWBAR_WIDER`), del lado seguro;
- con los 2,95 m de la tabla, la rueda del tracto pasaría a 7,23 m, y no a 7,03, y la cola del semirremolque saldría 0,67 m, y no 0,99;
- el tracto con semirremolque no sostiene el círculo de su radio, que es el de un giro corto, como el de una intersección. Los demás sí sostienen el suyo.

Las trazas del modelo se superpusieron además a las diez láminas, en sus diez salidas: la mediana de la diferencia no pasa de un píxel en ninguna. Es una lectura sobre las imágenes, y no una prueba del repositorio.

### Lo que no se agregó

- **Las cuatro primeras filas de la tabla:** el coche de niños, la silla de ruedas, la bicicleta y el ciclomotor o la motocicleta. Solo traen el largo, el ancho y el alto.
- **Una tabla de fricción lateral.** La guía no la trae. Remite a la norma LVS 190-1 «Ceļa trase», que es de pago y no se leyó.

## Vehículos de diseño de Israel (Hanchayot)

Recopilado el 2026-12-24. Fuente: Ministerios de Construcción y Vivienda y de Transporte de Israel, *Hanchayot le-tichnun rechovot be-arim: tnuat rechev menoi* (הנחיות לתכנון רחובות בערים – תנועת רכב מנועי), directrices de calles urbanas para el tráfico motorizado, 2.ª edición, octubre de 2020:
- tabla 2.1 «סוגי כלי הרכב לתכן ומידות אופיינייות», p. 36: el largo, el ancho, la distancia entre ejes, los voladizos y los radios de giro exterior e interior de sus nueve vehículos;
- gráficos 2.2 a 2.10, pp. 37 a 45: el alzado acotado de cada uno y su giro de 180°, con el radio («R»), el ancho barrido y la distancia de la traza de la rueda delantera exterior a la envolvente.

«Hanchayot» significa «directrices». El pie de casi todas las páginas de los gráficos dice todavía «mayo de 2011», la fecha de la 1.ª edición.

Se agregan los nueve, con «(Hanchayot)» en su nombre:

| Id | Vehículo | Ancho | Largo | Alto | Vol. del. | Entre ejes | Enganches | Vol. tras. | Radio | Ángulo |
|---|---|---|---|---|---|---|---|---|---|---|
| `il-hanchayot-automovil` | פרטי ומסחרי קל (P) | 2,00 | 5,00 | 2,00 | 1,00 | 2,80 | — | 1,20 | 6,85 | 30,788° |
| `il-hanchayot-vehiculo-servicio` | רכב שירות (SV) | 2,55 | 9,50 | 4,00 | 1,80 | 5,40 | — | 2,30 | 9,50 | 47,648° |
| `il-hanchayot-camion` | משאית עירונית (SU) | 2,55 | 9,00 | 4,00 | 1,20 | 6,00 | — | 1,80 | 12,50 | 33,858° |
| `il-hanchayot-bus` | אוטובוס (BUS) | 2,55 | 12,00 | 3,35 | 2,70 | 6,00 | — | 3,30 | 12,50 | 37,925° |
| `il-hanchayot-bus-articulado` | אוטובוס מפרקי רגיל (A-BUS) | 2,55 | 17,95 | 3,33 | 2,70 | 5,10 + 5,05 | +1,70 | 3,40 | 12,50 | 30,985° |
| `il-hanchayot-bus-articulado-largo` | אוטובוס מפרקי ארוך (כולל תאו״מ – BRT) | 2,55 | 18,75 | 3,33 | 2,75 | 5,85 + 5,05 | +1,70 | 3,40 | 12,50 | 36,883° |
| `il-hanchayot-semirremolque-wb12` | רכב משא מורכב (WB-12) | 2,55 | 14,10 | 4,30 | 0,90 | 3,80 + 8,40 | 0 | 1,00 | 12,50 | 20,237° |
| `il-hanchayot-semirremolque-wb15` | רכב משא מורכב ארוך (WB-15) | 2,55 | 17,60 | 4,30 | 1,30 | 4,70 + 9,95 | 0 | 1,65 | 12,50 | 25,873° |
| `il-hanchayot-camion-remolque` | רכב משא מחובר (WB-15) | 2,55 | 18,75 | 4,00 / 1,25 | 1,30 | 5,55 + 2,30 + 5,50 | +2,90 y 0 | 1,20 | 12,50 | 31,153° |

Medidas en metros. «Entre ejes» va del eje delantero al eje trasero, o al centro de su grupo, y, en cada unidad arrastrada, de su pivote, su articulación o su enganche a su eje equivalente. «Enganches» da dónde va cada uno, por detrás (+) del eje equivalente de la unidad que tira. El voladizo trasero es el de la última unidad.

### Lo que la biblioteca deriva o supone

- **El radio, en la esquina delantera de la carrocería.** En los nueve gráficos, la flecha de «R» llega a la envolvente exterior, que trazan las esquinas delanteras, por fuera de la traza de la rueda.
- **Rige el radio impreso,** el de la tabla y el que rotula cada gráfico, aunque los gráficos no se trazaron justo con él. La línea que sigue en ellos el centro del eje delantero, leída a escala, lleva la esquina de cinco vehículos por dentro de ese radio, 1,62 m la del camión con remolque: en ellos el impreso da el ángulo menor.
- **Cuatro vehículos toman el ángulo mayor de los dos,** una excepción a la regla de la biblioteca, que toma el menor: la línea lleva la esquina de los tres buses 0,26 a 0,62 m por fuera de los 12,50 m, y la del vehículo de servicio, 0,15 m por fuera de los 9,50, y daría un ángulo 1,0 a 2,9° menor. Rige también en ellos el radio impreso: los 12,50 m son el máximo del reglamento de tránsito (nota 1 de la tabla), y solo con sus 9,50 m da el vehículo de servicio el radio interior y el ancho impresos.
- **El tracto con semirremolque WB-12:** la planta de su gráfico dibuja otro semirremolque, con el pivote 0,40 m delante del eje del tracto y el eje a 8,49 m de él. Rigen las cotas impresas, 0,00 y 8,40 m, las mismas en la tabla y en el alzado.
- **El tracto con semirremolque WB-15:** su alzado acota 12,00 m del centro del tándem del tracto a la cola, y así mediría 18,00 m, no los 17,60 que imprimen la tabla y el gráfico. Se toman los 11,60 m que suman las otras dos cotas, 9,95 y 1,65, que son también los de la planta. Los 12,00 m son el máximo legal de la nota 2.
- **El remolque del camión** se modela con dos unidades, como gira: su eje delantero, con la lanza, y la caja sobre él.
- **Lo que la norma no acota,** leído a escala en sus dibujos: la cola de los tractos, 0,68 m detrás del eje en el WB-12 y 1,21 m detrás del centro del tándem en el WB-15, y los ejes de los tándems, a 1,27 m uno de otro en el tracto con semirremolque WB-15 y a 1,28 m en el camión con remolque.
- **Vías y neumáticos:** el borde exterior de cada rueda, en el costado, con un neumático de 0,30 m. Así las dibuja la norma, salvo las del automóvil, que van algo metidas.
- **Alturas:** la norma solo da el máximo legal de los camiones y los buses, 4,00 m. El automóvil toma 2,00 m, los de las directrices de estacionamientos del Ministerio de Transporte; los buses, 3,35 y 3,33 m, los de los buses eléctricos de un carrocero israelí, con sus equipos de techo, el camión, el vehículo de servicio y el camión con remolque, 4,00 m, y los dos tractos con semirremolque, 4,30 m, los de uno con un contenedor alto (ver [alturas-vehiculos.md](alturas-vehiculos.md)).
- **Articulación y tiempo de tope a tope:** la norma no los da: no se fija la primera, y el segundo son los 6 s de Austroads, como en los demás vehículos de diseño cuya norma no lo da.
- **Esquinas:** vivas (chaflán 0), como las dibuja.

### Cómo se comprueban

- `crates/steerline_engine/tests/published_radius.rs` pone, a giro máximo, la esquina delantera de cada uno en su radio, con hasta 1 mm por fuera.
- `crates/steerline_engine/tests/hanchayot.rs` comprueba el nombre, la clase, que es su fila de la tabla, el largo, los anchos, las alturas, los ejes de la vista lateral, los enganches y las ruedas, y hace dos veces el giro de 180° de cada gráfico, siempre con el centro del eje delantero en un círculo:
  - **Sobre la línea que dibuja el gráfico,** el modelo barre el ancho impreso, en el mismo lugar donde lo acota, a 7 cm o menos. El vehículo de servicio, 13 cm menos: sus 5,70 m miden unos 5,6 en su propio dibujo (`SERVICE_VEHICLE_NARROWER`).
  - **A giro máximo,** con la esquina en el radio impreso, barre el ancho impreso, a 6 cm, o más: hasta 0,68 m más en el tracto con semirremolque WB-15.
  - **El camión con remolque barre 6,19 m, 0,36 m menos que los 6,55 impresos.** Su gráfico rotula 12,50 m y dibuja un giro más cerrado, con la esquina a 10,88 m, y el ancho impreso es el de ese giro. La prueba deja la diferencia a la vista (`TRAILER_NARROWER`).
  - **La vuelta de los cuatro que toman el ángulo mayor ocupa menos que la dibujada,** de lado a lado: 1,30 m menos la del bus, 0,84 la del BRT, 0,56 la del A-BUS y 0,32 la del vehículo de servicio (`DRAWN_WIDER`).

| Vehículo | Radio impreso | Esquina en la línea del gráfico | Ancho impreso | Modelo en esa línea | Modelo a giro máximo | Radio interior impreso | Modelo a giro máximo |
|---|---|---|---|---|---|---|---|
| P | 6,85 | 6,79 | 3,20 | 3,15 | 3,14 | 3,65 | 3,71 |
| SV | 9,50 | 9,65 | 5,70 | 5,57 | 5,68 | 3,80 | 3,81 |
| SU | 12,50 | 12,19 | 4,80 | 4,75 | 4,80 | 7,70 | 7,69 |
| BUS | 12,50 | 13,12 | 5,60 | 5,63 | 6,01 | 5,30 | 6,48 |
| A-BUS | 12,50 | 12,76 | 6,35 | 6,32 | 6,66 | 5,30 | 5,84 |
| BRT | 12,50 | 12,90 | 6,85 | 6,89 | 7,38 | 5,30 | 5,10 |
| WB-12 | 12,50 | 12,11 | 7,10 | 7,03 | 7,19 | 5,30 | 5,31 |
| WB-15, semirremolque | 12,50 | 12,43 | 8,85 | 8,85 | 9,53 | 5,30 | 2,97 |
| WB-15, remolque | 12,50 | 10,88 | 6,55 | 6,49 | 6,19 | 5,30 | 6,31 |

Los 5,30 m no son el radio interior de esos seis vehículos, sino el mínimo legal con uno exterior de 12,50 m (nota 5 de la tabla). El gráfico 2.9 los rotula en la envolvente interior del tracto con semirremolque WB-15, pero la dibuja más adentro: leída a escala, pasa a 2,83 m del centro del giro, y la del modelo sobre la misma línea, a 2,85 (`LONG_SEMI_TRAILER_INNER`). A giro máximo, el bus articulado BRT pasa por dentro de ese mínimo, y también el tracto con semirremolque WB-15, que no puede sostener el círculo de su radio: es el de un giro corto.

### Lo que no se agregó

- **El bus interurbano** con que las directrices de carreteras interurbanas (Netivei Israel, tomo 1, abril de 2018, p. 5-20) calculan el ensanche de las curvas: 12,2 m de largo, 2,55 de ancho, 6,10 entre ejes y 2,75 de voladizo delantero. No dan su radio de giro.
- **El tomo 2 de esas directrices,** el de las intersecciones, no se leyó: no se sabe si trae otros vehículos u otros radios.

## Vehículos de diseño de Sudáfrica (Red Book 2000)

Recopilado el 2026-12-24. Fuente: Department of Housing y CSIR de Sudáfrica, *Guidelines for Human Settlement Planning and Design*, el «Red Book», volumen 2, capítulo 7, *Roads: Geometric design and layout planning* (2000, reimpresión de 2005):
- Table 7.2 «Dimensions of design vehicles (m)», p. 4: la batalla, los voladizos y el ancho de sus cinco vehículos, los percentiles 95 del parque sudafricano;
- Table 7.3 «Minimum turning radii», p. 5: el radio mínimo de giro de cada uno.

**No es la edición vigente.** En 2019 la reemplazó *The Neighbourhood Planning and Design Guide*, del Department of Human Settlements. Esa guía recomienda también un automóvil y un bus como vehículos de diseño (p. I.32), pero no da sus medidas. Por eso los nombres llevan el año. La norma de Ciudad del Cabo (*Standards and Guidelines for Roads & Stormwater*, versión 3.0, febrero de 2022, Table 3-17, p. 36) todavía elige entre vehículos con esos nombres: SU, BUS y WB15. El manual nacional de estudios de tránsito (TMH 16, volumen 2, COTO, 2012, Table 3, p. 6) toma, en cambio, los de AASHTO (2004) para todos menos el automóvil.

Se agregan los cinco, con «(Red Book 2000)» en su nombre:

| Id | Vehículo | Ancho | Largo | Alto | Vol. del. | Entre ejes | Enganches | Vol. tras. | Radio | Ángulo |
|---|---|---|---|---|---|---|---|---|---|---|
| `za-redbook-automovil` | Passenger car (P) | 1,80 | 4,80 | 2,00 | 0,70 | 3,10 | — | 1,00 | 6,2 | 34,746° |
| `za-redbook-camion` | Single unit (SU) | 2,50 | 9,10 | 4,30 | 1,20 | 6,10 | — | 1,80 | 12,8 | 31,376° |
| `za-redbook-bus` | Single unit bus (BUS) | 2,60 | 12,30 | 3,90 | 2,10 | 7,60 | — | 2,60 | 13,1 | 39,045° |
| `za-redbook-camion-remolque` | Single unit + trailer (SU+T) | 2,50 | 19,20 | 4,30 / 1,25 | 1,20 | 6,70 + 2,22 + 6,10 | +1,18 y 0 | 1,80 | 14,0 | 31,247° |
| `za-redbook-semirremolque` | Semi-trailer (WB-15) | 2,50 | 17,00 | 4,30 | 0,90 | 6,10 + 9,40 | 0 | 0,60 | 13,7 | 28,973° |

Medidas en metros. «Entre ejes» va del eje delantero al eje trasero y, en cada unidad arrastrada, de su pivote o su enganche a su eje. «Enganches» da dónde va cada uno, desde el eje trasero de la unidad que tira: sobre él (0) o por detrás (+). El voladizo trasero es el de la última unidad. El radio es el de la Table 7.3.

### Lo que la biblioteca deriva o supone

- **El radio, en la rueda delantera exterior,** en su borde exterior, puesto en el costado de la carrocería. La guía solo dice que es el del costado exterior del vehículo («for the outer side of the vehicle», p. 4). Otros tres documentos lo aclaran:
  - la UTG 1 (*Geometric design of urban arterial roads*, borrador, 1986, Table 3.2, p. 12), una guía anterior con el mismo camión y casi los mismos conjuntos, da a su carrocería 13,38, 14,50 y 14,08 m, más que los 12,8, 14,0 y 13,7 m del Red Book;
  - el reglamento de tránsito mide el radio de giro en esa rueda, y su máximo, 13,1 m, es el radio que la guía da al bus (TRH 11, 2010, pp. xiii y 2-6);
  - el manual de caminos de Malaui (*Low Volume Roads Manual*, volumen 2, 2020, p. B 3-6), que toma el mismo automóvil, el mismo camión y el mismo bus, pone en ella los 6,2, los 12,8 y los 13,1 m.

  Leídos en la esquina delantera, los ángulos de los cuatro vehículos grandes serían de 1,1° a 6,3° mayores, y el del automóvil, 3,0°: se toma el menor (lado seguro).
- **El automóvil.** Dos documentos sudafricanos ponen esa misma cifra, 6,20 m, en la carrocería: la UTG 1 (Table 3.2, p. 12) y un plano de la Johannesburg Roads Agency (JRA-SD-RD-110, 2014, en su *Roads & Stormwater Manual*, volumen 2, parte 1, 2015), que da además 5,85 m a la rueda delantera exterior. El ángulo sería de 37,783° con la primera y de 37,356° con la segunda, en vez de 34,746°: se toma el menor (lado seguro). El plano cita al «Red Book», pero su automóvil lleva la batalla de la UTG 1, 2,85 m, y no 3,10: con ella, sus 5,85 m dan 34,1°.
- **Los largos** no están en la tabla: son la suma de sus cotas.
- **El camión con remolque.** La tabla da 3,4 m de las ruedas traseras del camión a las delanteras del remolque, y no dice dónde va el enganche. Se reparten como en el camión con remolque de la N100 noruega: 1,18 m del eje al enganche y 2,22 m de lanza. La caja del remolque empieza 0,81 m delante de su eje delantero, con la misma proporción.
- **El semirremolque.** La tabla da una sola batalla a cada unidad, que se toma hasta un eje simple, como los dibuja la UTG 1 (p. 14). El pivote va sobre el eje trasero del tracto, también como en ella. El frente del semirremolque, 0,91 m delante del pivote, y la cola del tracto, 1,35 m detrás de su eje, son los del WB-12 de AASHTO.
- **Los 14,0 y los 13,7 m** de los dos conjuntos pasan del máximo legal, 13,1 m. Se toman los de la guía, con los que giran menos (lado seguro).
- **El ancho** es el de la tabla, 2,50 m en los camiones. El reglamento admite 2,60 m a los de 12 t o más (TRH 11, 2010, p. 2-2).
- **Vías y neumáticos:** el borde exterior de cada rueda, en el costado, con un neumático de 0,30 m.
- **Alturas:** la guía solo da las que usa para la distancia de visibilidad, 1,3 y 2,6 m, y no las del vehículo. El automóvil toma los 2,00 m del plano de Johannesburgo; el bus, los 3,90 m de un autocar que se vende allá, y el camión y los conjuntos, 4,30 m, que son también el máximo legal (ver [alturas-vehiculos.md](alturas-vehiculos.md)).
- **Articulación y tiempo de tope a tope:** la guía no los da: no se fija la primera, y el segundo son los 6 s de Austroads.
- **Esquinas:** vivas (chaflán 0).

### Cómo se comprueban

- `crates/steerline_engine/tests/published_radius.rs` pone, a giro máximo, el borde exterior de la rueda delantera exterior de cada uno en su radio, con hasta 1 mm por fuera.
- `crates/steerline_engine/tests/red_book.rs` comprueba el nombre, la clase, que es su fila de la tabla, el largo, los anchos, las alturas, los ejes de la vista lateral y los enganches. Compara también el modelo con los documentos que aclaran los radios:
  - en el automóvil, la esquina delantera pasa 0,38 m por fuera de los 6,20 m del plano de Johannesburgo, y el costado interior, **0,47 m por fuera de sus 3,10 m**: gira más abierto que el del plano, que mide los 6,20 m en el parachoques (`CAR_CORNER_OUTSIDE` y `CAR_INNER_UNREACHED`);
  - en el camión y en los dos conjuntos, la esquina delantera pasa de 3 a 11 cm por fuera del radio que la UTG 1 da a la carrocería;
  - en las trazas de las ruedas de la UTG 1 (Figures 3.1 y 3.2, pp. 13 y 14), pone la rueda delantera exterior de los cinco en el radio que dan a cada bordillo, de 10 a 45 m de radio, en un giro en régimen y en uno de 90°, como el de un cruce, y mide cuánto pasa el costado interior por fuera o por dentro del círculo de la rueda trasera interior, donde más se acerca al centro (tabla de abajo).

El modelo barre menos que esas trazas, que el Red Book no trae, en tres vehículos:
- **El camión con remolque, en los dos giros:** su costado interior pasa por fuera de 0,63 a 2,10 m en régimen y **hasta 2,32 m en el de 90°**, con el bordillo de 10 m. La UTG 1 toma el camión y la lanza como una sola pieza de 10,10 m, y en el modelo la lanza gira en su enganche, como en un remolque real; en el giro de 90°, además, el remolque no alcanza a cerrarse. En ese círculo, la mayor diferencia está antes, donde la figura pone la rueda en él, a 25,5° del comienzo: 2,81 m.
- **El tracto con semirremolque y el camión, solo en el giro de 90° con el bordillo de 10 m:** pasan **0,43 y 0,06 m por fuera**. Ese giro termina antes de que lleguen al círculo del giro en régimen, que es el de las trazas. Ellas mismas apenas lo tocan en un giro tan corto: por las cotas de las figuras, la del semirremolque lo tomaría a los 69,5° y lo dejaría a los 60,2°.

En los demás casos barren lo mismo o más. El camión sigue su traza, con hasta 8 cm por dentro. El semirremolque pasa por dentro porque su batalla es 0,25 m mayor que la de la figura, y porque la fórmula de ella es aproximada: suma las batallas en el costado exterior de cada unidad, y no en su centro. Con la batalla de la figura pasaría, en régimen, de 0,05 a 0,26 m por dentro. El automóvil y el bus barren más porque el Red Book les da más batalla.

La tabla da, en metros, cuánto pasa el costado interior por fuera (+) o por dentro (−) de ese círculo, por el radio del bordillo: en régimen / en el giro de 90°.

| Vehículo | Entre ejes, Table 7.2 | Entre ejes, figura | 10 m | 15 m | 20 m | 30 m | 45 m |
|---|---|---|---|---|---|---|---|
| Passenger car (P) | 3,1 | 2,85 | −0,11 / −0,11 | −0,11 / −0,11 | −0,06 / −0,06 | −0,09 / −0,09 | −0,05 / −0,05 |
| Single unit (SU) | 6,1 | 6,10 | 0,00 / **+0,06** | −0,07 / −0,06 | −0,07 / −0,07 | −0,05 / −0,05 | −0,08 / −0,08 |
| Single unit bus (BUS) | 7,6 | 6,00 | −0,82 / −0,61 | −0,68 / −0,62 | −0,56 / −0,55 | −0,41 / −0,40 | −0,24 / −0,24 |
| Single unit + trailer (SU+T) | 6,7 + 3,4 + 6,1 | 10,10 + 6,10 | **+2,10 / +2,32** | **+1,52 / +1,61** | **+1,20 / +1,22** | **+0,86 / +0,86** | **+0,63 / +0,63** |
| Semi-trailer (WB-15) | 6,1 + 9,4 | 6,10 + 9,15 | −0,43 / **+0,43** | −0,40 / −0,05 | −0,23 / −0,09 | −0,17 / −0,15 | −0,10 / −0,10 |

La entrada y la salida de la curva no se comparan: la guía las dibuja sin dar su forma. La prueba deja a la vista cada diferencia en que el modelo barre menos (`TRAILER_INNER_UNREACHED`, `TRAILER_INNER_UNREACHED_IN_A_CORNER`, `TRAILER_FARTHEST_OUTSIDE`, `SEMITRAILER_INNER_UNREACHED_IN_A_CORNER` y `TRUCK_INNER_UNREACHED_IN_A_CORNER`).

## Vehículos de diseño de Chequia (Metodika 2015)

Recopilado el 2026-12-24. Fuente: Vysoké učení technické v Brně, Fakulta stavební, y HBH projekt spol. s r.o., *Metodika pro rozšíření jízdních pruhů ve směrových obloucích a aplikaci vlečných křivek vozidel* (metodología para el ensanche de los carriles en curva y el uso de las curvas de giro de los vehículos), Brno, 2015, ISBN 978-80-214-5308-1. El Ministerstvo dopravy, el ministerio de transportes de Chequia, la publica entre sus metodologías certificadas y aprobadas («Certifikované a schválené metodiky»):
- Tabulka 1 «Návrhová vozidla», p. 7: el largo, la distancia entre ejes, los voladizos, el ancho (sin espejos en los tres pesados; del automóvil no lo dice), el alto y el radio exterior de giro de sus cuatro vehículos;
- Tabulky 4, 5 y 6, pp. 11 y 12: el ancho que barren el camión, el tracto con semirremolque y el bus, según el radio del eje del carril y el ángulo de la curva;
- Obr. 9 «Vlečná křivka vozidla», p. 15: la planta del tracto con semirremolque, con sus ruedas.

**Las medidas de la tabla son las del TP 171** («Návrhová vozidla s parametry dle TP 171», nota de la Tabulka 1): *Vlečné křivky pro ověřování průjezdnosti směrových prvků pozemních komunikací*, las condiciones técnicas checas de las curvas de giro. No se pudo leer, y su revisión está anunciada: cuando salga, habrá que cotejar los cuatro vehículos con ella. Por eso llevan en su nombre «(Metodika 2015)», el documento leído, y no «(TP 171)».

Se agregan los cuatro:

| Id | Vehículo | Ancho | Largo | Alto | Vol. del. | Entre ejes | Enganches | Vol. tras. | Radio | Ángulo |
|---|---|---|---|---|---|---|---|---|---|---|
| `cz-metodika-automovil` | Osobní automobil | 1,76 | 4,74 | 1,66 | 0,94 | 2,70 | — | 1,10 | 5,85 | 36,122° |
| `cz-metodika-camion` | Velký nákladní automobil | 2,50 | 10,10 | 3,80 | 1,48 | 5,30 | — | 3,32 | 10,05 | 40,669° |
| `cz-metodika-semirremolque` | Návěsová souprava | 2,50 | 16,50 | 4,00 | 1,43 | 3,80 + 7,75 | −0,73 | 4,25 | 7,90 | 39,130° |
| `cz-metodika-bus-3-ejes` | Dálkový a linkový autobus | 2,50 | 14,95 | 3,77 | 3,10 | 7,625 | — | 4,225 | 11,95 | 62,199° |

Medidas en metros. «Entre ejes» va del eje delantero al eje trasero, o al centro de su grupo, y, en el semirremolque, de su pivote a su eje equivalente. «Enganches» da dónde va el pivote desde el eje trasero del tracto: por delante (−). El voladizo trasero es el de la última unidad. En el bus, la distancia entre ejes y el voladizo trasero se miden al centro de sus dos ejes traseros; la Tabulka 1 imprime 6,95 y 4,90 m, al primero.

### Lo que la biblioteca deriva o supone

- **El radio, en la esquina delantera exterior de la carrocería.** La columna es «Obrysový poloměr zatáčení vnější», el radio exterior del contorno: δ = atan(L / (√(R² − (L + a)²) − w / 2)) (`BODY_ONLY`), con L la distancia entre ejes, a el voladizo delantero y w el ancho. Lo confirman las tablas de anchos: con la esquina ahí, el centro del eje delantero gira a 8,13, 6,02 y 8,62 m, y ellas empiezan en 8,14, 6,02 y 8,62 m.
- **El bus gira sobre el centro de sus dos ejes traseros,** a 7,625 m del delantero. La Tabulka 1 acota 6,95 m, que se leen hasta el primero de los dos. Pero el radio menor de la Tabulka 6 pide 7,62 m, y sus anchos a 90°, de 15 a 30 m de radio, de 7,58 a 7,62 m. Se toman 7,625 m, los que dan dos ejes a 1,35 m uno de otro, la separación de los autocares de tres ejes S 516 HD y S 517 HD de Setra (ficha checa de la ComfortClass 500, 12/2026, p. 4); el S 519 HD, del largo del bus, los lleva a 1,60 m, más de lo que pide la tabla. Sobre el primer eje, a 53,115°, el bus barrería de 0,23 a 0,77 m menos que la tabla (`NARROWER_ON_ITS_FIRST_REAR_AXLE`).
- **La cola del bus, en cambio, sale menos que si girara sobre el primer eje,** como gira un autocar real de ese largo, el S 519 HD, que dirige el tercero (la misma ficha, p. 6), y como gira el bus de 14,95 m de la guía letona (ver su sección). Con el giro ahí y los 4,90 m de voladizo de la Tabulka 1, la cola saldría de la recta de entrada hasta 0,26 m más a tope, y 0,24 m más con el eje delantero a 10 m (`TAIL_SWINGS_LESS`). Por dentro es al revés: el modelo barre más, lo que piden los anchos de la norma.
- **Cuántos ejes llevan:** el documento no lo dice. El camión se dibuja con dos traseros, a 1,35 m, alrededor del punto donde lo hace girar la Tabulka 4; no cambia lo que barre. El bus, con tres en total, los que la ley checa pide a uno de más de 13,50 m (vyhláška č. 209/2018 Sb., § 7, odst. 1). El semirremolque, con los tres que dibuja la Obr. 9, a 1,27 m uno de otro.
- **El pivote del semirremolque** no se acota. Sale de los largos: el semirremolque empieza a 16,50 − 13,61 = 2,89 m del frente, y el pivote va 1,61 m detrás, a 4,50 m, 0,73 m delante del eje trasero del tracto. La Obr. 9, leída con su largo como escala, lo dibuja en el mismo lugar (±0,03 m).
- **Vías y neumáticos:** el borde exterior de cada rueda, en el costado, como lo dibujan las figuras del automóvil y del semirremolque, con un neumático de 0,30 m.
- **Alturas:** las de la tabla en el camión, 3,80 m, y en el tracto con semirremolque, 4,00 m. El automóvil y el bus toman la de un vehículo real, más alta que la impresa: 1,66 m el automóvil, los del Škoda Kodiaq, y no 1,51; y 3,77 m el bus, los del Setra S 519 HD, un autocar de su mismo largo, y no 3,70 (`HIGHER_THAN_PRINTED`). Las razones están en [alturas-vehiculos.md](alturas-vehiculos.md).
- **Articulación y tiempo de tope a tope:** el documento no los da: no se fija la primera, y el segundo son los 6 s de Austroads, como en los demás vehículos de diseño cuya norma no lo da.
- **Esquinas:** vivas (chaflán 0), como las dibujan las figuras.
- **Dibujos:** el automóvil toma la forma del Toyota Highlander de la biblioteca, un utilitario deportivo, porque su alto es el de uno. El bus, la del autobús rígido de 3 ejes de la Norma 3.1-IC, un autocar de piso alto, con una segunda puerta y en los colores de la red integrada de Praga (PID), en tonos suaves y sin logos. El camión y el tracto con semirremolque llevan la forma común de los camiones de diseño de la biblioteca, y el tracto, la cabina de 2,39 m que dibuja la Obr. 9.

### Cómo se comprueban

- `crates/steerline_engine/tests/published_radius.rs` pone, a giro máximo, la esquina delantera exterior de cada uno en el radio de la Tabulka 1, con hasta 1 mm por fuera.
- `crates/steerline_engine/tests/metodika.rs` comprueba el nombre, la clase, que es su fila de la tabla, el largo, los anchos, las alturas, los ejes de la vista lateral y el pivote, y que ningún alto baja del impreso. Y compara los tres pesados con sus tablas de anchos barridos; el documento no trae una para el automóvil.

**El radio menor de cada tabla,** el de su primera columna, es el del centro del eje delantero a giro máximo, a menos de 1 cm. El documento lo mide en el eje del carril (p. 10) y no dice qué punto del vehículo lo recorre: por esa coincidencia se lee que es ese centro.

**El ancho en un giro sostenido,** con ese centro en el radio de cada columna, frente a la fila de 90°:

| Radio | Camión, tabla | Camión, modelo | Semirremolque, tabla | Semirremolque, modelo | Bus, tabla | Bus, modelo |
|---|---|---|---|---|---|---|
| 10 | 4,65 | 4,63 | — | — | 7,95 | 7,99 |
| 15 | 4,00 | 3,94 | — | — | 6,10 | 6,10 |
| 20 | 3,65 | 3,59 | 4,70 | 4,72 | 5,25 | 5,23 |
| 25 | 3,40 | 3,38 | 4,30 | 4,26 | 4,70 | 4,70 |
| 30 | 3,25 | 3,24 | 4,00 | 3,96 | 4,35 | 4,34 |
| 40 | 3,10 | 3,06 | 3,60 | 3,59 | — | — |
| 50 | 3,00 | 2,95 | 3,40 | 3,37 | — | — |
| 75 | 2,85 | 2,80 | 3,10 | 3,08 | — | — |
| 100 | 2,75 | 2,73 | 2,95 | 2,93 | — | — |
| 150 | 2,70 | 2,65 | 2,80 | 2,79 | — | — |
| 200 | 2,65 | 2,61 | 2,75 | 2,72 | — | — |
| 250 | 2,60 | 2,59 | 2,70 | 2,67 | — | — |

En metros. Los anchos impresos son múltiplos de 5 cm. El documento no dice cómo los redondea, pero el modelo queda por debajo de casi todos: se lee que redondea hacia arriba, y que un modelo exacto queda hasta 5 cm por debajo. Dos diferencias no salen del redondeo. El camión se queda todavía 1,4 cm más corto a 15 m, 1,0 a 20 m y 0,1 a 50 m. Y el bus a 10 m y el semirremolque a 20 m barren 4,5 y 2,4 cm más que la tabla, porque su giro de 90° termina poco antes de sostenerse (`STEADY_GAPS`). El semirremolque no se compara así a 6,02, 10 y 15 m: a 90° está lejos del giro sostenido, y el círculo de su radio menor no lo puede sostener.

**Las tablas enteras,** de 5° a 90°. El documento no dice con qué maniobra se calcularon. La que sigue es una deducción, hecha a partir de los mismos anchos, y con dos velocidades los da todos: el conductor gira el volante a ritmo constante, de tope a tope en 6 s, hasta el ángulo del radio, lo mantiene, y sigue recto con el eje delantero cuando las ruedas ya apuntan hacia la salida. A 10 km/h, la dirección va del centro al tope en 8,33 m de recorrido del eje delantero; así salen los 130 anchos del camión, entre 6,4 cm menos y 0,2 más, y los 130 del semirremolque, entre 7,3 y 0,4 cm menos. A 1 km/h, con el bus casi detenido, salen sus 60, entre 4,9 cm menos y 1,7 más (`TABLE_GAPS`). La de 10 km/h es la misma maniobra, con los mismos 8,33 m hasta el tope, que se dedujo aparte de las láminas de la guía letona. Como la maniobra sale de los anchos, la prueba no la demuestra: lo que comprueba es que, con las medidas y el ángulo de cada vehículo, una sola explica todos los anchos que se comparan.

**Las columnas de la Tabulka 6 que no se usan,** las siete de 40 m en adelante. No son las de ningún vehículo: las seis de 50 a 250 m repiten los mismos anchos, 3,50 m a 90°, y un vehículo barre menos cuanto mayor es el radio. El modelo barre 0,30 m más que la tabla a 40 m, y 0,77 m menos a 250 m; la prueba deja cada diferencia a la vista (`LEFT_OUT`).

### Lo que no se agregó

- **Los demás vehículos del TP 171.** La Metodika nombra la furgoneta (O2, p. 21) y el bus articulado (pp. 8 y 15), sin sus medidas.
- **Una tabla de fricción lateral.** El documento no la trae. La ČSN 73 6101, la norma checa de trazado de carreteras, es de pago y no se leyó.

## Vehículos de diseño de Eslovaquia (SSC)

Recopilado el 2026-12-24. Fuentes: dos documentos que publica la Slovenská správa ciest (SSC), la administración de carreteras de Eslovaquia:
- *Projektovanie ciest*, TP 73 6102, del Ministerstvo dopravy SR, vigente desde el 1 de abril de 2024: Tabuľka 18 «Návrhové vozidlo pre základné skupiny vozidiel», p. 46, con la vista lateral acotada de cuatro vehículos, y Obrázok 48, p. 46, con la banda que barre el conjunto de 16,50 m en una esquina de 90°;
- *Prejazdové krivky motorových vozidiel pre účely návrhu smerových prvkov komunikácií*, un estudio que encargó la SSC (Rozborová úloha RVT 2012, la n.º 3 de ese año, RÚ 3/2012; octubre de 2012): Prílohy 2 a 9, pp. 20 a 83, con las medidas de un vehículo por clase legal y sus plantillas de siete giros, de 20 a 140°. Cada uno se eligió en el registro policial del país, con un largo que cubre cerca del 85 % de los de su clase (p. 10).

La norma vigente solo dibuja el giro de un vehículo, el conjunto de 16,50 m. Es el de diseño de sus intersecciones (p. 47), de sus enlaces (TP 73 6101, p. 52) y de sus turboglorietas (TP 100, p. 20). Los otros siete salen del estudio, que no es una norma. Se agregan los ocho, con «(SSC)» en su nombre:

| Id | Vehículo | Ancho | Largo | Alto | Vol. del. | Entre ejes | Enganches | Vol. tras. | Radio | Ángulo |
|---|---|---|---|---|---|---|---|---|---|---|
| `sk-ssc-automovil` | kategória M1 | 1,77 | 4,57 | 1,94 | 0,91 | 2,58 | — | 1,08 | 5,0 | 43,746° |
| `sk-ssc-furgon` | kategória N1 | 2,00 | 5,505 | 2,79 | 1,026 | 3,30 | — | 1,179 | 6,23 | 43,453° |
| `sk-ssc-camion-2-ejes` | kategória N2 | 2,286 | 8,682 | 4,00 | 1,362 | 4,815 | — | 2,505 | 8,15 | 49,081° |
| `sk-ssc-camion-3-ejes` | kategória N3 | 2,55 | 9,80 | 4,00 | 1,30 | 5,50 | — | 3,00 | 9,2 | 48,176° |
| `sk-ssc-bus` | kategória M3 | 2,53 | 11,79 | 3,40 | 2,35 | 6,18 | — | 3,26 | 11,1 | 46,631° |
| `sk-ssc-bus-articulado` | kategória M3 – kĺbový autobus | 2,55 | 18,75 | 3,40 | 2,47 | 6,18 + 4,11 | +2,46 | 3,53 | 11,25 | 46,240° |
| `sk-ssc-camion-remolque` | kategória N3 prívesová súprava | 2,55 / 2,40 | 18,75 | 4,00 / 1,25 / 3,50 | 1,30 | 5,50 + 2,45 + 5,70 | +3,00 y 0 | 0,80 | 10,3 | 40,405° |
| `sk-ssc-semirremolque` | Vozidlá s max. dĺžkou 16,5 m - súpravy ťahača s návesom, autobusy s 2, 3 a viac nápravami | 2,55 | 16,50 | 4,01 | 1,43 | 3,80 + 7,75 | −0,73 | 4,25 | 8,3 | 27,247° |

Medidas en metros. «Entre ejes» va del eje delantero al eje trasero, o al centro de su grupo, y, en cada unidad arrastrada, de su pivote, su articulación o su enganche a su eje equivalente. «Enganches» da dónde va cada uno, desde el eje equivalente de la unidad que tira: por delante (−) o por detrás (+). El voladizo trasero es el de la última unidad.

### Lo que la biblioteca deriva o supone

- **El radio del estudio, en la esquina delantera exterior de la carrocería.** Cinco plantillas rotulan un radio y dibujan su círculo, y esa esquina lo recorre. El catálogo del fabricante del bus da el mismo radio, 11,1 m, y dice que es el de la carrocería («obrysový»).
- **Dos radios leídos a escala.** Las plantillas del camión de 3 ejes y del camión con remolque no rotulan ninguno: las puntas de esa esquina trazan un círculo de 9,2 y de 10,3 m de radio. El del camión con remolque se lee de 10,1 a 10,4 m, según el tramo: con 10,4 m, el modelo barrería 0,13 m menos que su plantilla, y con 10,3 m, solo 0,06 m menos. El estudio dice que sus curvas están también en DXF (p. 13), pero solo se leyó el PDF, cuyas plantillas son imágenes.
- **El radio del semirremolque, en el centro del eje delantero.** El TP no imprime ninguno. Su Obrázok 48 a) dibuja la trayectoria de ese punto en la esquina de menor radio, y su arco más cerrado mide 8,3 m, leídos a escala. Es el radio de una esquina: en un giro más largo, el semirremolque se cerraría hacia el centro. Un tracto real puede girar más cerrado, pero el TP no lo dice: la *Metodika* checa pone a 7,90 m la esquina delantera de un conjunto con las mismas cotas (`cz-metodika-semirremolque`), y este la lleva a 10,11 m.
- **El tercer eje y la articulación del bus articulado.** El estudio no los acota. Sus medidas son las del SOR NB 18, y del catálogo de su fabricante salen la segunda batalla, 6,57 m, y la articulación, leída en su planta.
- **El enganche del remolque,** en la cola del camión, como lo dibujan las plantillas. De él al eje delantero del remolque se toman 2,45 m, los que cierran el largo máximo legal, 18,75 m; en las plantillas se leen de 2,27 a 2,38 m. Ese eje y su lanza son una unidad aparte, como gira el remolque, con un voladizo trasero supuesto de 0,50 m.
- **El ancho del conjunto del TP:** 2,55 m, el máximo legal, que solo pasan los isotérmicos, con 2,60 m. El TP no lo acota, y su figura lo dibuja de unos 2,50 m.
- **La cola del tracto,** 0,84 m detrás de su eje trasero, y los tres ejes del semirremolque, a 1,33 m uno de otro, leídos en el dibujo de la tabla.
- **Vías y neumáticos.** El borde exterior de cada rueda va en el costado. El estudio da las vías, y el ancho del neumático es lo que falta. No da las de los dos ejes traseros del bus articulado, y el TP no da ninguna: en ellos, el neumático es de 0,30 m.
- **Alturas:** las impresas, en el camión de 3 ejes y en el camión con remolque. Las del automóvil, el furgón, el camión de 2 ejes y los dos buses son las de un sedán bajo, un furgón de techo bajo, una cabina sin su caja y un bus sin climatizador, y toman la de un vehículo corriente más alto: los buses, 3,40 m, los del Mercedes-Benz eCitaro y los del Solaris Urbino 18 hydrogen. El TP no da ninguna: su conjunto toma 4,01 m, los de un semirremolque frigorífico de Schmitz Cargobull, bajo los 4,08 m que la ley eslovaca permite a un tracto con semirremolque (ver [alturas-vehiculos.md](alturas-vehiculos.md)).
- **Articulación y tiempo de tope a tope:** ninguno de los dos documentos los da: no se fija la primera, y el segundo son los 6 s de Austroads, como en los demás vehículos de diseño cuya norma no lo da.
- **Esquinas:** vivas (chaflán 0), como las dibujan las plantillas.

### Cómo se comprueban

- `crates/steerline_engine/tests/published_radius.rs` pone, a giro máximo, la esquina delantera exterior de los siete del estudio en su radio, y el centro del eje delantero del tracto en el suyo, con hasta 1 mm por fuera.
- `crates/steerline_engine/tests/ssc.rs` comprueba el nombre, la clase, el largo, los anchos, las alturas, los ejes de la vista lateral y los enganches. Compara también la banda que barre cada vehículo del estudio, en su punto más ancho, con la de su plantilla más cerrada, un giro de 140°, leída a escala. El modelo lo hace como las carrocerías que dibuja el estudio: llega recto, lleva las ruedas al tope detenido, gira en su círculo y sale recto:

| Id | Plantilla | Banda dibujada | Banda del modelo | Carrocería dibujada | Carrocería de la tabla |
|---|---|---|---|---|---|
| `sk-ssc-automovil` | p. 21 | 3,31 | 3,19 | 1,79 | 1,770 |
| `sk-ssc-furgon` | p. 29 | 3,92 | 3,75 | 2,31 | 2,000 |
| `sk-ssc-camion-2-ejes` | p. 37 | 5,06 | 5,12 | 2,38 | 2,286 |
| `sk-ssc-camion-3-ejes` | p. 61 | 5,77 | 5,55 | 2,69 | 2,550 |
| `sk-ssc-bus` | p. 45 | 6,47 | 6,53 | 2,96 | 2,530 |
| `sk-ssc-bus-articulado` | p. 53 | 7,77 | 7,79 | 2,64 | 2,550 |
| `sk-ssc-camion-remolque` | p. 77 | 7,65 | 7,59 | 2,67 | 2,550 |

En metros. Las plantillas son imágenes, de 0,07 a 0,12 m por píxel, y dibujan las carrocerías más anchas que sus tablas. Cuatro modelos barren menos que su plantilla, y la prueba deja cada diferencia a la vista (`NARROWER`): 0,12 m el automóvil, 0,17 el furgón, 0,22 el camión de 3 ejes y 0,06 el camión con remolque. Con la carrocería del ancho dibujado, ninguno barre menos que su plantilla por más de dos píxeles.

La misma prueba lleva el tracto con semirremolque por la trayectoria del Obrázok 48 a): barre la banda de la figura, con 9 cm de diferencia o menos, y llega a 6,40 m de ancho, frente a 6,44 m leídos (`NARROWER_THAN_THE_FIGURE`). Y pone la esquina delantera de cada uno en el círculo de 12,50 m que el estudio toma de base, el legal (p. 8): todos quedan por fuera de su círculo interior, de 5,3 m, salvo el tracto con semirremolque, que entra 0,09 m con el ancho máximo legal, y entraría 0,03 m con el de la figura.

### Lo que no se agregó

- **Los otros tres vehículos de la Tabuľka 18 del TP 73 6102.** El recolector de 9,0 m y el bus de 12,0 m, porque la tabla no da su ancho ni nada sobre su giro: en su lugar están, con medidas parecidas, el camión de 2 ejes y el bus del estudio. El conjunto de 22,0 m, porque es el WB-20D de AASHTO, que ya está en la biblioteca, con las mismas cotas a 1 cm.
- **El tracto con semirremolque del estudio** (Príloha 8, p. 68): no da su pivote ni rotula un radio, y la norma vigente ya da el de su clase.
- **Las cinco plantillas del TP 007** (2004, anexo 1, pp. 36 a 40): sin ancho ni alto, y con dibujos que no miden lo que dicen sus cotas.

## Vehículos de diseño de Islandia (Veghönnunarreglur)

Recopilado el 2026-12-24. Fuente: Vegagerðin, la administración de caminos y costas de Islandia, *Veghönnunarreglur* (reglas de diseño de carreteras), parte 01 «Grunnatriði», edición del 1 de agosto de 2010, la que publica hoy:
- apartado 1.5.1 «Almennt», p. 1-8: sus nueve vehículos, siete con las medidas del reglamento de tamaño y peso de los vehículos (n.º 155/2007) y dos que ella agrega, el automóvil y el camión pequeño, y el anillo de giro de 12,50 y 5,30 m;
- apartado 1.5.2 «Hæð og breidd ökutækja», p. 1-8: el ancho y el alto máximos;
- apartados 1.5.3 a 1.5.11, pp. 1-9 a 1-17, uno por vehículo: la vista lateral acotada, el ancho y una lámina de giro a escala, de hasta 200 gon (180°), con dos radios impresos, el exterior y el interior.

Y la guía de configuración de esos nueve vehículos, *Leiðbeiningar við uppsetningu á hönnunarökutækjum…* (archivo de mayo de 2009, sin fecha impresa), de la misma administración, una página por vehículo. Repite las cotas y da lo que las reglas no dan: la trocha, el diámetro de los neumáticos, el ángulo de las ruedas a tope, la articulación máxima y el tiempo de tope a tope.

Se agregan los nueve, con «(Veghönnunarreglur)» en su nombre:

| Id | Vehículo | Ancho | Largo | Alto | Vol. del. | Entre ejes | Enganches | Vol. tras. | Radio | Ángulo |
|---|---|---|---|---|---|---|---|---|---|---|
| `is-vhr-automovil` | Fólksbifreið, FB | 1,80 | 4,80 | 2,01 | 0,90 | 2,80 | — | 1,10 | 5,97 | 36,491° |
| `is-vhr-camion-pequeno` | Lítil vöru- og flutningabifreið, LVB | 2,60 | 8,00 | 4,20 | 1,40 | 4,50 | — | 2,10 | 9,98 | 30,522° |
| `is-vhr-camion` | Vöru- og flutningabifreið, VB | 2,60 | 12,00 | 4,50 | 1,50 | 6,60 | — | 3,90 | 12,48 | 35,313° |
| `is-vhr-bus-3-ejes` | Hópbifreið, HB | 2,55 | 15,00 | 3,80 | 2,50 | 7,70 | — | 4,80 | 12,50 | 41,850° |
| `is-vhr-bus-articulado` | Liðvagn, LV | 2,55 | 18,00 | 3,65 | 2,80 | 5,10 + 5,00 | +2,20 | 2,90 | 12,50 | 26,650° |
| `is-vhr-semirremolque-16` | Ökutæki með festivagni, ÖF | 2,60 | 16,50 | 4,50 | 1,60 | 3,20 + 8,80 | −0,45 | 3,35 | 12,45 | 16,567° |
| `is-vhr-semirremolque-18` | Ökutæki með festivagni, undantekning, ÖFU | 2,60 | 18,75 | 4,50 | 1,60 | 5,45 + 9,20 | −0,45 | 2,95 | 12,48 | 28,706° |
| `is-vhr-camion-remolque-22` | Ökutæki með tengivagni, ÖT | 2,60 | 22,00 | 4,50 / 1,25 | 1,60 | 6,20 + 3,60 + 6,20 | +2,20 y 0 | 2,20 | 12,50 | 32,913° |
| `is-vhr-camion-remolque-25` | Ökutæki með tengivagni, undantekning, ÖTU | 2,60 | 25,25 | 4,50 / 1,25 | 1,60 | 6,30 + 2,95 + 8,35 | +3,75 y 0 | 2,30 | 12,49 | 33,524° |

Medidas en metros. «Entre ejes» va del eje delantero al eje trasero, o al centro de su grupo, y, en cada unidad arrastrada, de su pivote o su enganche a su eje equivalente. «Enganches» da dónde va cada uno, desde el eje equivalente de la unidad que tira: por delante (−) o por detrás (+). El voladizo trasero es el de la última unidad.

### Lo que la biblioteca deriva o supone

- **El radio, donde lo dibuja la lámina.** Su flecha termina en la traza de la rueda delantera exterior, la de la cara exterior del neumático. La curva que va más afuera es la de la esquina de la carrocería. En el automóvil la lámina dibuja una sola curva exterior, la de la carrocería, y la flecha termina en ella (`BODY_ONLY`).
- **Dos ángulos, y rige el menor.** El tope de la guía es siempre mayor que el ángulo del radio impreso: de 0,25° más en el bus articulado a 11,3° más en el tracto de 18,75 m (`DESIGN_ANGLE`). Se toma el del radio, también en los articulados.
- **Seis láminas se trazaron con el tope de la guía:** las de los dos camiones, la del autocar, las de los dos camiones con remolque y la del bus articulado. Con él, el modelo repite las dos curvas de las cinco primeras a 7 cm o menos; la del bus articulado dibuja otro bus (abajo). Acotan el radio exterior al comienzo del giro, antes de que las ruedas lleguen al tope, y por eso el borde interior de esas cinco pasa más adentro que el del modelo. Las otras tres láminas se trazaron con un ángulo menor que el de la guía.
- **Donde la planta de una lámina no sigue las cotas, rigen las cotas,** que la guía repite:
  - la del bus articulado dibuja el tercer eje a 14,00 m del frente, y no a 15,10: es otro bus, y con él y el tope de la guía el modelo repite la lámina a 3 cm o menos;
  - la del tracto de 16,50 m dibuja tres ejes en el semirremolque, a 8,70 m del pivote, y no dos, a 8,80;
  - las del autocar y del bus articulado los dibujan de 2,60 m de ancho, y no de 2,55.
- **El camión con remolque de 22,00 m:** su vista lateral rotula «10,00 m.» la caja del remolque, y así le faltan 0,60 m a su largo. Las demás cotas, la guía y la lámina dan 10,60 m.
- **Ejes en grupo:** el equivalente, en su centro, donde lo acota la norma, también en el autocar de tres ejes. Se dibujan a 1,35 m uno de otro, el mínimo que la norma imprime («≥1,35 m.») y el valor de la guía.
- **La cola de los tractos,** que la norma no acota: 1,56 m detrás del centro de su tándem, leídos en la vista lateral con esos 1,35 m como escala. La planta la dibuja más corta, y se toma el mayor.
- **El remolque de un camión** se modela con dos unidades, como gira: su eje delantero con la lanza, que termina en el borde de su neumático, y la caja sobre él.
- **Trocha y neumáticos:** la trocha de la guía se lee entre las caras exteriores de los neumáticos, que quedan 2,5 cm por dentro de cada costado, como los dibujan las láminas, salvo la del automóvil, que los pone al ras. El ancho del neumático no está acotado: se suponen 0,30 m, sin mover su cara exterior. Los de la primera unidad se dibujan con el diámetro de la guía, de 0,66 a 1,118 m.
- **Alturas.** La norma da una sola, la mayor de un vehículo, 4,50 m, y la acota en un camión con caja: la toman el camión de 12,00 m y los conjuntos, aunque el máximo legal es de 4,20 m. Las vistas laterales no guardan una sola escala, y no sirven para leer el alto. Las demás salen de otros documentos, y la del camión pequeño queda en ese máximo legal (ver [alturas-vehiculos.md](alturas-vehiculos.md)).
- **Articulación máxima:** los 70° de la guía. En los camiones con remolque da uno solo, y se aplica a sus dos uniones.
- **Tiempo de tope a tope:** los 6 s de la guía (ver [fuentes-tope-a-tope.md](fuentes-tope-a-tope.md)).
- **Esquinas:** vivas (chaflán 0), como las dibujan las láminas.

### Cómo se comprueban

- `crates/steerline_engine/tests/published_radius.rs` pone, a giro máximo, el borde exterior de la rueda delantera exterior de cada uno en su radio, o la esquina delantera en el automóvil, con hasta 1 mm por fuera. Y comprueba que ninguno pasa del ángulo de la guía.
- `crates/steerline_engine/tests/veghonnunarreglur.rs` comprueba el nombre, la clase, que es el título de su apartado, el largo, los anchos, las alturas, los ejes de la vista lateral, los enganches, la articulación máxima y el diámetro de las ruedas. Y compara el giro de 180°, con el centro del eje delantero en su círculo, con el de cada lámina:

| Id | Interior impreso | Interior del modelo | Diferencia | Barrido de la lámina | Barrido del modelo |
|---|---|---|---|---|---|
| `is-vhr-automovil` | 2,96 | 2,90 | −0,06 | 3,06 | 3,06 |
| `is-vhr-camion-pequeno` | 6,23 | 6,34 | +0,11 | 4,39 | 4,36 |
| `is-vhr-camion` | 7,89 | 8,05 | +0,16 | 5,33 | 5,30 |
| `is-vhr-bus-3-ejes` | 7,14 | 7,44 | +0,30 | 6,84 | 6,74 |
| `is-vhr-bus-articulado` | 8,16 | 7,82 | −0,34 | 5,66 | 6,08 |
| `is-vhr-semirremolque-16` | 5,55 | 5,51 | −0,04 | 7,39 | 7,47 |
| `is-vhr-semirremolque-18` | 4,05 | 4,20 | +0,15 | 9,14 | 9,08 |
| `is-vhr-camion-remolque-22` | 5,57 | 5,76 | +0,19 | 7,69 | 7,62 |
| `is-vhr-camion-remolque-25` | 4,41 | 4,65 | +0,24 | 8,85 | 8,74 |

En metros. El radio interior está impreso. El barrido, del borde interior a la curva de la esquina delantera exterior, se midió en el dibujo vectorial de la lámina, con 5 cm de precisión.

- **Seis pasan por fuera del radio interior impreso,** hasta 0,30 m, porque giran con el ángulo de su radio impreso, menor que el de su lámina. Barren hasta 0,11 m menos que ella. La prueba deja a la vista cada diferencia (`INNER_PATH_OUTSIDE`) y los 0,10 y 0,11 m que barren de menos el bus de tres ejes y el camión con remolque de 25,25 m (`NARROWER`); en los demás admite hasta 0,07 m menos.
- **El bus articulado barre 0,42 m más** que su lámina, que dibuja otro bus (`ARTICULATED_BUS_INSIDE`). Su cola, en cambio, sale 0,17 m al entrar al giro, y no los 0,37 m de la lámina, porque su voladizo es de 2,90 m y no de 4,00 (`TAIL_SWINGS_LESS`).
- **La cola de los demás** sale lo que en su lámina, a 4 cm o menos.
- **La esquina delantera exterior** de cada modelo pasa por la curva de su lámina o por fuera de ella, salvo la del automóvil. Esa pasa a 5,97 m, el radio impreso, y la de su lámina sigue abriéndose después de la flecha, hasta unos 6,02 m, 5 cm más afuera (`CAR_CORNER_INSIDE`). El automóvil barre el mismo ancho, porque su borde interior pasa 6 cm más adentro.
- **El anillo de la norma.** Dice que todos, menos las dos excepciones, el tracto de 18,75 m y el camión con remolque de 25,25 m, giran entre 12,50 y 5,30 m de radio (p. 1-8). Se cumple con el radio exterior medido en la rueda, como en las láminas: la esquina de la carrocería de los grandes pasa a 13 o 14 m.

## Vehículos de diseño de Ghana (RDG)

Recopilado el 2026-12-24. Fuente: Ministry of Roads and Highways de Ghana, *Ghana Road Design Guide 2023* (RDG 2023), preparada con la JICA, la agencia japonesa de cooperación:
- Table 5.26 «Specifications of design vehicles», p. 5-198: el largo, el ancho, el alto, los voladizos, las distancias entre ejes y el radio mínimo de giro de sus seis vehículos;
- Figures 5.42 a 5.48, pp. 5-199 a 5-205: la planta acotada de cada uno y sus giros de 30° a 180°, con cuatro radios rotulados: el de la rueda delantera exterior («Minimum turning radius»), el del centro del eje delantero («CTR»), el mayor de la carrocería y el interior;
- apartado 7.2.5.1, pp. 7-26 y 7-27, y Table 8.14, p. 8-65: el ancho que ocupan el tráiler y el vehículo grande en una curva de 100 m de radio, y el de los canales de giro de las intersecciones.

Se agregan los seis, con «(RDG)» en su nombre. Son siete en la biblioteca, porque la fila «Large Vehicle Type 2» vale para un camión y para un bus, y la guía dibuja los dos:

| Id | Vehículo | Ancho | Largo | Alto | Vol. del. | Entre ejes | Enganches | Vol. tras. | Radio | Ángulo |
|---|---|---|---|---|---|---|---|---|---|---|
| `gh-rdg-automovil` | Small Vehicle (Saloon/Sedan) | 1,70 | 4,70 | 2,00 | 0,80 | 2,70 | — | 1,20 | 5,8 | 27,744° |
| `gh-rdg-furgon` | Medium Vehicle (SUV, van, pick-up) | 2,00 | 6,00 | 2,80 | 1,00 | 3,70 | — | 1,30 | 6,4 | 35,319° |
| `gh-rdg-camion-9` | Large Vehicle Type 1 (Medium bus, light/medium truck) | 2,40 | 9,10 | 4,10 | 1,20 | 6,10 | — | 1,80 | 11,6 | 31,726° |
| `gh-rdg-camion-12` | Large Vehicle Type 2 (Heavy truck/ large Bus) | 2,50 | 12,10 | 4,00 | 1,50 | 6,50 | — | 4,10 | 14,5 | 26,633° |
| `gh-rdg-bus-12` | Large Vehicle Type 2 (Heavy truck/ large Bus) | 2,50 | 12,10 | 4,00 | 2,10 | 7,60 | — | 2,40 | 11,5 | 41,366° |
| `gh-rdg-semirremolque-17` | Trailer Type 1 (Light semi-trailer truck) | 2,50 | 16,50 | 4,10 | 1,30 | 4,00 + 9,00 | 0 | 2,20 | 12,50 | 18,663° |
| `gh-rdg-semirremolque-21` | Trailer Type 2 (Heavy semi-trailer truck) | 2,60 | 21,00 | 4,10 | 1,20 | 5,90 + 12,50 | 0 | 1,40 | 12,50 | 28,164° |

Medidas en metros. «Entre ejes» va del eje delantero al eje trasero, o al centro de su par, y, en el semirremolque, de su pivote al centro de sus dos ejes. «Enganches» da dónde va el pivote, desde el eje trasero del tracto o el centro de su par. El voladizo trasero es el de la última unidad. El radio es el del centro del eje delantero, el CTR.

### Lo que la biblioteca deriva o supone

- **El radio, en el centro del eje delantero.** De los cuatro radios de cada figura se lee el CTR: en el conjunto de las siete es la lectura con que mejor salen los otros tres. La rueda exterior, leída en régimen, pediría hasta 0,5° menos, y en el bus, 1,3° menos. Con el CTR, el radio impreso de esa rueda queda entre el de la entrada del giro y el del régimen, a 5 cm o menos.
- **Los ángulos que rotulan las figuras** («Max. steering angle») no se usan: son los de vehículos de AASHTO, que en cinco de las siete figuras tienen otra distancia entre ejes. En el M-6 y en el bus, 31,6° y 34,4° son menores que los de sus radios: con ellos, la rueda exterior pasaría a 7,9 y a 14,5 m, y no a los 7,3 y 12,8 que dan la tabla y la figura.
- **Radios de otros vehículos.** Los del M-6, los del camión L-12 y los del T-17 son, al decímetro, los de vehículos de AASHTO con otra distancia entre ejes: el P, el SU-12 y el WB-19, este con el radio interior del WB-12. Se toman igual, porque son los que la guía da a cada uno.
- **El automóvil S-5:** la tabla da 6,0 m de radio de giro, y la figura, 6,6. Se toman los radios de la figura, el giro más abierto. El ancho es el de las dos, 1,7 m; la tabla de las plazas de estacionamiento (Table 11.12, p. 11-71) cuenta 1,95 m para el mismo vehículo.
- **El camión L-9:** su figura rotula los voladizos al revés que la tabla. Rige la tabla, con 1,2 m delante y 1,8 m detrás, que es como los dibuja la misma figura.
- **El camión L-12:** sus cotas suman 12,00 m, y el largo impreso es de 12,1 m. Los 0,10 m que faltan van en la cola.
- **El bus L-12:** su fila trae los voladizos y la batalla del camión. Los suyos son los de su figura.
- **Lo que la guía no acota,** leído a escala en sus plantas: la cola del tracto del T-17, 0,73 m detrás de su eje; el frente de los semirremolques, 0,93 m delante del pivote en el T-17 y 1,28 m en el T-21; y la distancia entre los dos ejes de cada par, 1,13 m en el camión, 1,30 m en el T-17 y 1,32 m en el T-21. La cola del tracto del T-21, 1,35 m, la acota la planta de un informe de la JICA (*Data Collection Survey on Intersection Improvement in Kumasi City of the Republic of Ghana*, febrero de 2024, p. 21), que acota también sus dos pares de ejes, a 1,28 y 1,22 m.
- **Vías y neumáticos:** el borde exterior de cada rueda, en el costado. Las ruedas gemelas van donde la planta acota su centro, con 0,60 m de ancho el par, y las demás llevan un neumático de 0,30 m, también las del automóvil y del furgón, que la planta dibuja más adentro.
- **Alturas:** las de la tabla (ver [alturas-vehiculos.md](alturas-vehiculos.md)).
- **Articulación y tiempo de tope a tope:** la guía no los da: no se fija la primera, y el segundo son los 6 s de Austroads, como en los demás vehículos de diseño cuya norma no da un tiempo.
- **Esquinas:** vivas (chaflán 0), como las dibuja.
- **Dibujos:** el automóvil, de 2,0 m de alto, lleva la forma del Toyota Land Cruiser, y el furgón, la del IVECO Daily de techo alto. El T-17 lleva un contenedor. El bus es un autocar de piso alto, con la puerta a la derecha y el blanco de los de Metro Mass Transit, la red nacional.

La guía nombra entre sus fuentes el reglamento japonés de trazado, su comentario y la política de AASHTO de 2018 (p. iii), y la biblioteca ya tenía vehículos con casi las mismas cotas. El S-5, el M-6, el camión L-12 y el T-17 repiten el largo, el ancho, los voladizos y los ejes de los cuatro de Japón, salvo los 0,10 m de la cola del camión, y giran más abierto. El L-9 y el T-21 llevan, en decímetros, los del SU-9 y del WB-19 de AASHTO, y el bus, los voladizos y la batalla del CITY-BUS.

### Cómo se comprueban

- `crates/steerline_engine/tests/published_radius.rs` pone, a giro máximo, el centro del eje delantero de cada uno en su CTR, con hasta 1 mm por fuera.
- `crates/steerline_engine/tests/rdg.rs` comprueba el nombre, la clase, que es su fila de la tabla, el largo, también el de cada unidad de los dos conjuntos, los anchos, las alturas, los ejes de la vista lateral, los enganches y las ruedas, y compara cada vehículo con los otros radios y anchos que imprime la guía.

**El giro de 180° de cada figura,** con el centro del eje delantero en el CTR:

| Vehículo | Rueda exterior, impreso | Modelo, de la entrada al régimen | Esquina, impreso | Modelo | Interior, impreso | Modelo |
|---|---|---|---|---|---|---|
| S-5 | 6,6 | 6,65 a 6,56 | 6,9 | 6,93 | 4,4 | 4,29 |
| M-6 | 7,3 | 7,40 a 7,24 | 7,8 | 7,80 | 4,4 | 4,24 |
| L-9 | 12,8 | 12,80 a 12,64 | 13,2 | 13,26 | 8,6 | 8,68 |
| L-12, camión | 15,6 | 15,75 a 15,63 | 16,1 | 16,31 | 11,1 | 11,72 |
| L-12, bus | 12,8 | 12,75 a 12,47 | 13,7 | 13,85 | 7,5 | 7,49 |
| T-17 | 13,7 | 13,75 a 13,69 | 14,1 | 14,12 | 5,9 | 6,87 |
| T-21 | 13,7 | 13,80 a 13,66 | 14,1 | 14,22 | 2,9 | 2,29 |

- **El costado interior del T-17 pasa 0,97 m por fuera del impreso:** el modelo barre menos que la figura. La tabla, la planta de la figura y el cálculo del sobreancho ponen los 9,0 m del semirremolque en el centro de sus dos ejes. La curva de la figura sale, en cambio, de uno que girara sobre el último, a 9,65 m del pivote. Rige la tabla. Leída a escala en el dibujo, la diferencia es de 0,31 a 0,54 m en los giros de 30° a 150°, y de 0,70 m en el de 180°, donde la figura rotula 5,9 m y dibuja 6,17.
- **El del camión L-12, 0,62 m por fuera:** los radios de su figura son los del SU-12 de AASHTO, de 7,62 m de batalla, y este tiene 6,5.
- **El del L-9, 0,08 m por fuera,** poco más que el redondeo de la guía, que imprime sus radios al decímetro.
- **El del T-21, 0,61 m por dentro:** su figura rotula 2,9 m y dibuja 2,2.

La prueba deja las cuatro a la vista (`SEMI_TRAILER_INNER_UNREACHED` y `SEMI_TRAILER_OUTSIDE_ITS_DRAWING`, `TRUCK_INNER_UNREACHED`, `INNER_OUTSIDE` y `LONG_SEMI_TRAILER_INNER_INSIDE`), y también cuánto pasan el M-6 y el bus del ángulo que rotulan sus figuras, 3,72° y 6,97° (`MORE_THAN_THE_PRINTED_ANGLE`). El T-21 no puede sostener el círculo de su radio: es el de un giro corto, y en uno más largo el semirremolque se cerraría hacia el centro.

**Los seis giros que dibujan las figuras,** de 30° a 180°, leídos a escala. La rueda trasera interior del modelo llega tan cerca del centro como la dibujada, a 0,21 m o menos en el L-9, a 0,18 en el bus y a 0,10 en el T-21. La del L-9 pasa por fuera en los seis giros, de 0,21 a 0,03 m, y también la del T-21, de 0,06 a 0,10 m; la del bus, por fuera hasta los 90°, 0,09 m a lo más, y por dentro desde los 120° (`DRAWING`). Las figuras del S-5, del M-6 y del camión L-12 no sirven para compararlos, porque dibujan otro vehículo: el P de AASHTO las dos primeras, y el bus, con un eje más, la tercera.

**El sobreancho.** En la curva de 100 m de radio del apartado 7.2.5.1, el T-17 ocupa los 3,045 m impresos para el tráiler, y el camión L-12, los 2,817 m del vehículo grande, al milímetro.

**Los canales de giro (Table 8.14).** Con la esquina delantera en el radio exterior del canal, el T-17 y el camión L-12 barren los anchos de sus dos columnas, redondeados al medio metro superior:

| Radio exterior desde | 13 | 14 | 15 | 16 | 17 | 19 | 21 | 25 | 30 | 40 | 60 |
|---|---|---|---|---|---|---|---|---|---|---|---|
| «Trailer», impreso | 8,5 | 8,0 | 7,5 | 7,0 | 6,5 | 6,0 | 5,5 | 5,0 | 4,5 | 4,0 | 3,5 |
| T-17 | 8,61 | 7,76 | 7,17 | 6,73 | 6,37 | 5,83 | 5,44 | 4,89 | 4,44 | 3,92 | 3,43 |
| «Other vehicles», impreso | 5,5 | 5,5 | 5,0 | 5,0 | 5,0 | 4,5 | 4,5 | 4,0 | 4,0 | 3,5 | 3,5 |
| Camión L-12 | 5,25 | | 4,81 | | | 4,27 | | 3,81 | | 3,31 | |

El primer canal del tráiler es la excepción: el T-17 pide 0,11 m más. En los dos primeros de cada uno solo se comparan las cotas, porque a giro máximo sus esquinas pasan a 14,12 y a 16,31 m. El T-21 y el bus no caben en los canales de su clase: con la esquina a 17 m, el T-21 barre 11,68 m, frente a 6,5, y a 15 m, el bus, 6,06 m, frente a 5,0.

### Lo que no se agregó

- **El vehículo de 10 m** con que la guía calcula los recortes de las esquinas en las vías de los barrios residenciales (Table 8.20, p. 8-86): 2,5 m de ancho, 1,5 m de voladizo delantero, 5,0 m entre ejes y 9,0 m de radio mínimo de giro. No está entre sus vehículos de diseño, y no le da nombre ni alto.
- **Los cuatro vehículos del *Manual for Low Volume Roads*** del mismo ministerio (Part A, 2019, Table A.5.2, p. 40), el de los caminos de poco tránsito. Se basan en los de AASHTO, y la tabla no alcanza para construirlos todos: las cotas del automóvil suman 4,85 m, y no los 4,7 de su largo, y el semirremolque trae una sola distancia entre ejes, de 12,2 m, y un radio de giro de 5,8 m, menor que el del automóvil. Su camión y su bus tienen el largo, los voladizos, la batalla y el radio de giro del L-9 y del bus de la guía.

## Vehículos de diseño de Honduras (SOPTRAVI)

Recopilado el 2026-12-24. Fuente: Secretaría de Obras Públicas, Transporte y Vivienda de Honduras (SOPTRAVI), *Manual de Carreteras*, tomo 3, *Instrucciones de Diseño*, diciembre de 1996, capítulo I:
- Gráficos 3-I-13 a 3-I-16, pp. 34 a 37: una lámina por vehículo, con su planta acotada, sus giros de 30° a 180° y tres radios rotulados: «Radio de giro», «Máx.» y «Mín.»;
- Gráfico 3-I-12, p. 33: las vistas laterales, sin cotas, de los camiones y los conjuntos autorizados a circular en el país.

El manual sigue en uso: el Tribunal Superior de Cuentas de Honduras lo pone, sin distinguir tomos, en la base legal de un informe de febrero de 2026 (02-IT-2026-DEP-GSP, p. 2), sobre una obra de la Secretaría de Infraestructura y Transporte, hoy a cargo de las carreteras. El manual centroamericano de diseño geométrico de la SIECA es más nuevo (3.ª edición, 2011) y toma los vehículos de AASHTO (p. 38), que la biblioteca trae de su edición de 2018 (`aashto-…`).

Se agregan los cuatro, con «(SOPTRAVI)» en su nombre: el manual no lleva código, y se nombra por la sigla de la secretaría que lo publicó.

| Id | Vehículo | Ancho | Largo | Alto | Vol. del. | Entre ejes | Enganches | Vol. tras. | Radio | Ángulo |
|---|---|---|---|---|---|---|---|---|---|---|
| `hn-soptravi-automovil` | vehículo tipo Ap | 2,10 | 5,80 | 1,94 | 0,90 | 3,40 | — | 1,50 | 7,3 | 31,922° |
| `hn-soptravi-bus` | vehículo tipo B (Bus) | 2,60 | 9,10 | 3,74 | 1,20 | 6,10 | — | 1,80 | 12,8 | 31,503° |
| `hn-soptravi-semirremolque-t2-s2` | vehículo tipo T2-S2 | 2,60 | 16,00 | 4,12 | 1,20 | 4,80 + 7,78 | −0,18 | 2,40 | 12,2 | 25,830° |
| `hn-soptravi-semirremolque-t3-s2` | vehículo tipo T3-S2 | 2,60 | 17,90 | 4,12 | 0,90 | 5,50 + 9,28 | −0,18 | 2,40 | 13,7 | 26,026° |

Medidas en metros. «Entre ejes» va del eje delantero al eje trasero, o al centro de su par, y, en el semirremolque, del pivote al centro del suyo. «Enganches» da dónde va el pivote: por delante (−) del centro de los ejes traseros del tracto. El voladizo trasero es el de la última unidad. El radio es el «Radio de giro», el de la rueda.

### Lo que la biblioteca deriva o supone

- **Dónde se miden los radios.** El manual no lo dice. El «Radio de giro» se lee en la cara exterior de la rueda delantera exterior, en el costado de la carrocería, donde la dibujan las láminas. Con esa lectura, la esquina delantera exterior pasa por el «Máx.», a 4 cm o menos, en tres de los cuatro. En esos tres, con el radio en el centro del neumático pasaría de 0,09 a 0,14 m por fuera, y en el del eje delantero, de 0,85 a 1,16 m.
- **Entre la rueda y la esquina rige el ángulo menor:** el de la esquina en el automóvil Ap y en el T3-S2, y el de la rueda en el bus B y en el T2-S2. En la rueda, δ = atan(L / (√(R² − L²) − w / 2)); en la esquina, δ = atan(L / (√(R² − (L + a)²) − w / 2)), con L la distancia entre ejes, a el voladizo delantero y w el ancho.
- **El tracto del T2-S2.** Su lámina rotula 4,8 m entre ejes y dibuja unos 4,1, a la escala del largo impreso. Sus tres radios son casi los de un tracto de 4,0 m. Rigen las cotas rotuladas, que suman los 13,0 y los 16,0 m de la misma lámina, y el conjunto barre más que ella (lado seguro).
- **El pivote,** que el manual no acota, va 0,18 m delante del centro de los ejes traseros del tracto. Ahí el T3-S2 pasa por el radio interior de su lámina, y casi ahí dibuja el Gráfico 3-I-12 la quinta rueda, a unos 0,15 m. El T2-S2 lleva el mismo: el radio interior de la suya no sirve para ubicarlo, porque es el de otro tracto.
- **La cola del tracto y el frente del semirremolque,** que tampoco acota: 1,35 m detrás de ese centro y 0,91 m delante del pivote, como en el WB-12 de AASHTO.
- **Ejes:** los dos de cada par, a los 1,2 m que acotan las láminas, con un eje equivalente en su centro.
- **Vías y neumáticos:** el borde exterior de cada rueda, en el costado, donde lo dibujan las láminas, con un neumático de 0,30 m. La única vía impresa, los 1,8 m del automóvil, se lee entre los centros de los neumáticos, y así ese borde cae también en el costado.
- **El largo** es el de las láminas. Para la distancia de visibilidad en un cruce, el manual toma otros, en metros enteros: 6 m el Ap y 17 m el T3-S2 (p. 100), menos que los 17,9 de su lámina.
- **Alturas:** el manual no las da. El automóvil toma 1,94 m, los de un utilitario deportivo, el Toyota Prado de la serie 250; el bus, 3,74 m, los de un autocar, el Irizar i6S, y los dos conjuntos, 4,12 m, los de los furgones corrientes de Norteamérica (ver [alturas-vehiculos.md](alturas-vehiculos.md)).
- **Articulación y tiempo de tope a tope:** el manual no los da: no se fija la primera, y el segundo son los 6 s de Austroads, que toman los vehículos cuya norma no da uno.
- **Esquinas:** vivas (chaflán 0), como las dibujan las plantas acotadas.
- **Dibujos:** el automóvil lleva la forma de la Chevrolet Suburban del P de AASHTO, de casi las mismas cotas, con ruedas del tamaño de las del Prado (265/65R18). El bus es un autocar de piso alto, con la puerta a la derecha y detrás de la rueda delantera, porque delante, con 1,20 m de voladizo, no cabe. Los dos tractos son de capó, como los dibuja el Gráfico 3-I-12: el T2-S2, con cabina diurna y un furgón, y el T3-S2, con camarote y un contenedor de 40 pies sobre su chasis.

### Cómo se comprueban

- `crates/steerline_engine/tests/published_radius.rs` pone, a giro máximo, la cara exterior de la rueda delantera exterior del bus y del T2-S2 en su «Radio de giro», y la esquina delantera exterior del automóvil y del T3-S2 en su «Máx.», con hasta 1 mm por fuera. El otro radio de cada uno queda por fuera del impreso: la rueda del automóvil, 4 cm (`CAR_WHEEL_OUTSIDE`, en la prueba que sigue), y la del T3-S2, 1,5; la esquina del bus, 1 cm, y la del T2-S2, 12.
- `crates/steerline_engine/tests/soptravi.rs` comprueba el nombre, la clase, que es el rótulo de su lámina, el largo total y el de cada unidad, los anchos, las alturas, los ejes de la vista lateral, el pivote y las ruedas, y hace el giro de 180° de cada lámina, con el centro del eje delantero en su círculo desde el inicio:

| Vehículo | «Radio de giro» | Modelo | «Máx.» | Modelo | «Mín.» | Modelo |
|---|---|---|---|---|---|---|
| Ap | 7,3 | 7,34 | 7,8 | 7,80 | 4,2 | 4,42 |
| B | 12,8 | 12,80 | 13,4 | 13,41 | 8,5 | 8,67 |
| T2-S2 | 12,2 | 12,20 | 12,6 | 12,72 | 5,8 | 5,37 |
| T3-S2 | 13,7 | 13,71 | 14,1 | 14,10 | 5,9 | 5,90 |

- **El automóvil y el bus barren menos por dentro que su lámina,** 0,22 y 0,17 m: sus tres radios no salen de un mismo ángulo, y rige el menor, como en el bus de Kenia. La prueba deja las dos diferencias a la vista (`INNER_UNREACHED`). Las cotas del Ap son las del P de AASHTO, y la batalla y los voladizos del B, los de su camión SU. La edición de AASHTO de 2004 les da 4,40 y 8,60 m de radio interior, a 2 y 7 cm de los del modelo (los reproduce el manual centroamericano de diseño geométrico de la SIECA, 2011, cuadro de radios mínimos de la p. 39).
- **El T2-S2 barre más que la suya:** 0,43 m por dentro, y 0,12 m por fuera en la esquina (`T2_S2_INSIDE` y `T2_S2_CORNER`). Con un tracto de 4,0 m entre ejes, esas diferencias bajan a 7 y 4 cm, como muestra la misma prueba.
- **El radio interior del T3-S2 no comprueba nada,** porque su pivote se puso donde lo da. Con el pivote sobre el centro del par, sería de 6,05 m.
- **En un giro sostenido,** los dos conjuntos se acercan más al centro que en el de 180° de su lámina: hasta 4,85 m el T2-S2 y 5,09 m el T3-S2.

Las láminas dibujan también los giros de 30° a 150°, sin rotular sus radios y sin una escala común entre sus líneas: no se comparan.

### Lo que no se agregó

- **El camión C-2** de las tablas de bordes de las intersecciones (pp. 88 a 91). El manual no da sus cotas ni una lámina de su giro; solo 9 m de largo (p. 100). Para un camión así está el `aashto-su-9`.
- **Los demás camiones y conjuntos del Gráfico 3-I-12,** que los dibuja sin cotas.

## Vehículos de diseño de Croacia (HC)

Recopilado el 2026-12-24. Fuente: Hrvatske ceste (HC), la empresa que administra las carreteras estatales de Croacia, *Smjernice za projektiranje kružnih raskrižja na državnim cestama* (guía para el proyecto de rotondas en las carreteras estatales), elaborada por la Facultad de Ingeniería Civil de la Universidad de Rijeka, julio de 2014:
- Dodatak D «Provjera provoznosti mjerodavnog vozila kroz kružno raskrižje», pp. 1 a 3: el círculo completo en que giran sus vehículos, de 12,50 m de radio exterior y 5,30 m de radio interior, y las Slike D.2 y D.3, con el alzado y la planta acotados de tres conjuntos;
- Tabela 5.3.3 «Širine provoznosti za mjerodavno vozilo duljine 16.50 m», p. 36: el ancho que barre el tracto con semirremolque, según el radio que recorre su parachoques delantero.

La guía es obligatoria en las rotondas de un carril de esas carreteras (p. 5). El tracto con semirremolque es su vehículo largo de proyecto (p. 36). De los otros dos conjuntos dice que son los más comunes en las carreteras de la Unión Europea (Dodatak D, p. 3).

Se agregan los tres, con «(HC)» en su nombre: la guía no lleva código, y se nombra por las siglas de su editor.

| Id | Vehículo | Ancho | Largo | Alto | Vol. del. | Entre ejes | Enganches | Vol. tras. | Radio | Ángulo |
|---|---|---|---|---|---|---|---|---|---|---|
| `hr-hc-semirremolque` | Mjerodavno vozilo s poluprikolicom | 2,60 | 16,50 | 4,00 | 1,36 | 3,685 + 9,28 | −0,545 | 2,72 | 12,50 | 19,978° |
| `hr-hc-camion-remolque-ejes-centrales` | Vučno vozilo s poluprikolicom | 2,60 | 18,75 | 4,00 | 1,36 | 5,585 + 6,11 | +1,785 | 3,91 | 12,50 | 31,558° |
| `hr-hc-camion-remolque` | vučno vozilo s prikolicom | 2,60 | 18,75 | 4,00 / 1,25 | 1,36 | 5,585 + 3,12 + 4,35 | +3,085 y 0 | 1,25 | 12,50 | 31,558° |

Medidas en metros. «Entre ejes» va del eje delantero al centro de los dos traseros y, en cada unidad arrastrada, de su pivote o su enganche a su eje equivalente, que en el semirremolque es el último de los tres. «Enganches» da dónde va cada uno, desde el eje equivalente de la unidad que tira: por delante (−) o por detrás (+). El voladizo trasero es el de la última unidad.

### Lo que la biblioteca deriva o supone

- **El radio, en la esquina delantera exterior de la carrocería.** La guía lo mide en el parachoques delantero («R1 - polumjer opisan prednjim branikom vozila», Slika 5.3.3), y dibuja esa esquina sobre él: δ = atan(L / (√(R² − (L + a)²) − w / 2)) (`BODY_ONLY`), con L la distancia entre ejes, a el voladizo delantero y w el ancho. Es el giro de diseño de la guía, el mismo para los tres, y no el tope de la dirección, que no da. Un radio menor pide justificarlo (p. 35).
- **El semirremolque gira sobre su último eje.** La Slika D.2 acota 7,97 m del pivote al eje central del trídem, y la Slika 5.3.3 lo dibuja girando sobre él. Pero los anchos de la Tabela 5.3.3 no salen de ahí: con la esquina delantera en 12,50 m barrería 7,51 m, y la tabla pide 9,7. Con las demás cotas de la figura, y redondeados al decímetro más cercano, como los de la otra tabla de la guía, los siete piden un eje a entre 9,25 y 9,30 m del pivote, y el último del trídem va a 9,28. Con otro redondeo cambiaría el ancho del vehículo, pero no el eje. Se toma ese, porque la tabla fija el ancho que la rotonda debe dejarle. La guía no lo dice: el eje se deduce de esos mismos anchos, y que el modelo los barra no lo prueba. Es el lado seguro por dentro del giro, pero no por fuera: al empezar a girar, la cola sale 0,07 m del costado, y saldría 0,25 si girara sobre el central.
- **Los anchos, 2,60 m.** La guía los rotula «šv», sin cifra, y los dibuja de 2,50 m. Con 2,50 y las demás cotas de la figura no salen los anchos de su tabla, que piden de 2,57 a 2,61: también es una deducción. Los 2,60 son además los del vehículo de proyecto del reglamento de trazado de las carreteras (*Pravilnik*, NN 110/2001, 5.1.3) y el máximo legal de una caja frigorífica (NN 85/2016, čl. 8).
- **El camión con remolque de ejes centrales.** La guía llama «poluprikolica» (semirremolque) a su remolque, aunque no se apoya en un pivote del camión: va enganchado bajo su cola. Es una sola unidad, con el eje equivalente en el centro de sus dos ejes, donde lo acota la figura.
- **Los medios centímetros.** La guía redondea hacia arriba las cotas «a» y «c», que llegan al centro de dos ejes a 1,37 m uno de otro: en la Slika D.2 imprime 5,05 m donde las suyas suman 5,045, y en la D.3, 1,79 donde suman 1,785. Por eso los 6,95 m de los camiones son 6,945, con 1,36 m de voladizo delantero, el que tiene la misma cabina en la Slika D.2, y el enganche de la lanza va 3,085 m detrás de ese centro, que la guía imprime 3,09. Así las demás distancias salen en centímetros enteros, y la caja del remolque de lanza vuela 1,25 m por delante y por detrás de sus ejes.
- **El camión con remolque de lanza** lleva tres unidades, como gira: el camión, el eje delantero del remolque con la lanza, y la caja sobre él. La guía advierte que la lanza mide de 2,50 a 3,20 m, y que entre los ejes del remolque hay de 4,20 a 5,70. Se toman los que acota, 3,12 y 4,35 m. Con la lanza más corta y los ejes más separados, los que dibuja punteados, barrería 0,66 m más en el círculo de 12,50 m.
- **Lo que las figuras no acotan,** leído en ellas con el largo total como escala (±0,03 m): la cola del bastidor del tracto, a 6,75 m de su frente; la separación de los tres ejes del semirremolque, 1,31 m, los mismos 1310 mm del S.CS UNIVERSAL que Schmitz Cargobull vende en el país; y el frente de la caja del remolque de lanza, 1,25 m delante de su primer eje. El alzado dibuja esa caja 0,17 m más larga que la planta, y se toma la mayor.
- **Vías y neumáticos:** el borde exterior de cada rueda, en el costado, como lo dibujan las plantas, con un neumático de 0,30 m.
- **Alturas:** la guía no las da. Se toman 4,00 m, los de los remolques que se venden en el país, que son también el máximo legal, y en el eje delantero del remolque de lanza, 1,25 m, los de los demás antetrenes (ver [alturas-vehiculos.md](alturas-vehiculos.md)).
- **Articulación y tiempo de tope a tope:** la guía no los da: no se fija la primera, y el segundo son los 6 s de Austroads, como en los demás vehículos de diseño cuya norma no lo da.
- **Esquinas:** vivas (chaflán 0), como las dibujan las plantas.
- **Dibujos:** los tres llevan la forma común de los camiones de diseño de la biblioteca. La cabina del tracto termina a 2,26 m del frente, como en su figura, y la de los camiones, a 2,23 m, para que su caja mida los 7,82 m que acota la suya.

### Cómo se comprueban

- `crates/steerline_engine/tests/published_radius.rs` pone, a giro máximo, la esquina delantera exterior de los tres en el círculo de 12,50 m, con hasta 1 mm por fuera.
- `crates/steerline_engine/tests/hrvatske_ceste.rs` comprueba el nombre, la clase, que es su rótulo en las figuras, el largo total y el de cada unidad, los anchos, las alturas, los ejes de la vista lateral, los enganches y las ruedas. Y calcula lo que barre cada uno en un giro sostenido, con esa esquina en los radios de la Tabela 5.3.3:

| Radio del parachoques | 12,0 | 12,5 | 15,0 | 17,5 | 20,0 | 22,5 | 25,0 |
|---|---|---|---|---|---|---|---|
| Tracto con semirremolque, tabla | 10,8 | 9,7 | 7,4 | 6,4 | 5,8 | 5,4 | 5,0 |
| Tracto con semirremolque, modelo | 10,83 | 9,69 | 7,43 | 6,43 | 5,80 | 5,37 | 5,05 |
| El mismo, si girara sobre el eje central | 7,94 | 7,51 | 6,24 | 5,54 | 5,09 | 4,77 | 4,52 |
| Camión con remolque de ejes centrales | 7,15 | 6,83 | 5,82 | 5,24 | 4,85 | 4,57 | 4,35 |
| Camión con remolque de lanza | 6,03 | 5,83 | 5,13 | 4,70 | 4,40 | 4,18 | 4,01 |

En metros. La guía sombrea la columna de 12,0 m sin decir por qué. Aquí es solo un cálculo: el modelo no gira más cerrado que 12,50 m.

- **El tracto con semirremolque** barre los siete anchos de la tabla y deja libres sus siete radios interiores, al decímetro. No es una comprobación aparte: su eje y su ancho salen de esos números. Girando sobre el eje central barrería de 0,48 a 2,86 m menos (`NARROWER_AS_DRAWN`), y su cola saldría 0,18 m más (`TAIL_SWINGS_LESS`).
- **La isla de 5,30 m.** El anexo dice que sus vehículos giran alrededor de ella. Los dos camiones con remolque la dejan libre: su costado interior pasa a 5,67 y a 6,67 m del centro. El del tracto con semirremolque pasa a 2,81 m, 2,49 m por dentro, porque su propia tabla solo deja libres 2,8 (`INSIDE_THE_ISLAND`). Sobre el eje central pasaría a 4,99, también por dentro.
- **Una sola vuelta.** La tabla se lee como la de un giro sostenido, el de la fórmula que la guía da para los vehículos de dos ejes (Slika D.1). Entrando desde una recta, con el centro del eje delantero en su círculo, el costado interior del semirremolque pasa a 5,76 m del centro en un giro de 90°, a 4,21 en uno de 180° y a 3,15 en una vuelta completa. A los 2,81 solo llega si sigue girando (`FROM_A_STRAIGHT_ROAD`).
- **Los dos camiones con remolque** barren menos que el tracto con semirremolque en todos los radios, como dice la guía (Dodatak D, p. 3), que no tabula los suyos. El de lanza, con los ejes que la figura dibuja punteados, barrería 0,66 m más en el círculo de 12,50 m (`DOTTED_SWEEPS_MORE`), todavía menos que él.
- **El camión solo,** con el centro de sus ejes traseros a 6,945 m del parachoques, barre de 0,05 a 0,11 m más que la fila de 7,00 m de la Tabela 5.3.2 (p. 36), que es de vehículos de 2,50 m de ancho (`WIDER`).
- **El reglamento de trazado** (NN 110/2001, 5.4.1) ensancha cada carril 42 / R para un camión con remolque o un tracto con semirremolque, en las curvas de 45 m de radio o más, medido en el eje de la calzada: 0,93 m en la de 45. Con la esquina delantera en ese radio, el camión con remolque de ejes centrales barre 0,94 m más que su ancho; el de lanza, 0,76; y el tracto con semirremolque, 1,28, que son 0,35 más que el reglamento. Girando sobre el eje central serían 1,02 (`BEYOND_THE_WIDENING`).

### Lo que no se agregó

- **Los vehículos de dos ejes** (Slika D.1 y Tabela 5.3.2): la guía solo da la distancia del parachoques al eje trasero, de 3,00 a 9,70 m, sin la posición del eje delantero ni el largo.
- **El bus de 15,00 m, el bus articulado de 18,75 y el portavehículos de 21,00** (Dodatak D, p. 1): la guía solo da su largo.
- **Una tabla de fricción lateral.** La del reglamento de trazado depende también del peralte (ver [fuentes-friccion-lateral.md](fuentes-friccion-lateral.md)).

## Vehículos de diseño de Armenia (HHShN 32-01)

Recopilado el 2026-12-24. Fuente: Comité de Desarrollo Urbano de Armenia, *Avtomobilayin chanaparhner* (ՀՀՇՆ 32-01-2022 «Ավտոմոբիլային ճանապարհներ»), las normas de construcción de carreteras del país, aprobadas por la orden N 28-Ն del 12 de diciembre de 2022, en su texto consolidado, vigente desde el 20 de febrero de 2025. Rigen fuera de los poblados (puntos 1 y 2). El documento no tiene páginas fijas, así que se citan sus puntos, sus tablas y sus figuras:
- punto 411, tabla 65, con el dibujo acotado de cada uno de sus cinco vehículos, y tabla 66: el largo, el ancho, las distancias entre ejes y las del primer eje al frente y del último a la cola;
- punto 413, tabla 68: el radio mínimo de giro, el exterior y el interior de cada uno; y figuras 1 a 5 («Գծ.»): su vista lateral acotada, su planta y las trazas de sus giros, de 30° a 180°;
- punto 41, tabla 12, y punto 124, tabla 27: el ancho de los carriles de las horquillas y de los ramales, dimensionados para el camión con remolque, el «A 20».

«HHShN» son las letras latinas de ՀՀՇՆ, la sigla de las normas de construcción de la República de Armenia. Se agregan los cinco, con «(HHShN 32-01)» en su nombre:

| Id | Vehículo | Ancho | Largo | Alto | Vol. del. | Entre ejes | Enganches | Vol. tras. | Radio | Ángulo |
|---|---|---|---|---|---|---|---|---|---|---|
| `am-hhshn-automovil` | Մարդատար ավտոմեքենա | 1,90 | 4,90 | 1,95 | 0,90 | 2,90 | — | 1,10 | 6,55 | 30,501° |
| `am-hhshn-bus` | Ավտոբուս | 2,50 | 15,00 | 4,00 | 2,60 | 6,90 | — | 5,50 | 10,32 | 47,045° |
| `am-hhshn-camion` | Բեռնատար ավտոմեքենա | 2,50 | 12,00 | 4,00 | 1,50 | 6,40 | — | 4,10 | 11,07 | 39,433° |
| `am-hhshn-semirremolque` | Ավտոգնացք, բաղկացած թամբային քարշակից և կիսակցորդից | 2,50 | 16,50 | 4,00 | 1,43 | 3,80 + 7,75 | −0,73 | 4,25 | 9,69 | 26,374° |
| `am-hhshn-camion-remolque` | Ավտոգնացք, բաղկացած բեռնատարից և կցորդից | 2,50 | 19,80 | 4,00 / 1,25 | 1,50 | 6,40 + 4,50 + 4,30 | +2,40 y 0 | 0,70 | 12,06 | 35,502° |

Medidas en metros. «Entre ejes» va del eje delantero al eje trasero, o al centro de los dos traseros, salvo en el bus, donde va al segundo de sus ejes; y, en cada unidad arrastrada, de su pivote o su enganche a su eje equivalente. «Enganches» da dónde va cada uno, desde el eje equivalente de la unidad que tira: por delante (−) o por detrás (+). El voladizo trasero es el de la última unidad.

### Lo que la biblioteca deriva o supone

- **El radio, en la cara exterior de la rueda delantera exterior.** La nota 6 de la tabla 68 define el radio mínimo como el de la traza de la rueda delantera, sin decir en qué punto del neumático, y no define los otros dos. Con la cara exterior del neumático sobre él, a giro máximo, el centro del eje delantero gira en el círculo que ajusta las trazas de cada figura, a 0,08 m o menos. Las figuras trazan el centro de ese neumático, pero con él sobre el radio impreso el círculo saldría de 0,05 a 0,19 m mayor que el de ellas. La esquina delantera de la carrocería sobre el radio exterior daría un ángulo mayor en los cinco.
- **Qué miden los tres radios.** No son distancias al centro a giro máximo, sino la mitad del ancho de cada traza en el giro de 180° de la figura, en la línea donde empieza: así se leen en las figuras, a escala, a 0,2 m o menos de lo impreso. Con el radio de la rueda leído así, el ángulo sería 0,16° menor en el automóvil, 0,23° en el tracto con semirremolque y 0,02° en el camión con remolque, y 0,11 y 0,55° mayor en el camión y en el bus (`LESS_ON_THE_TRACE`): se deja la lectura con que la biblioteca toma el radio de la rueda de un vehículo de diseño, en la cara exterior. Tres radios interiores se apartan:
  - el del camión, 6,15 m, es la distancia al centro, que en la figura mide unos 6,3;
  - el del tracto con semirremolque, 6,20 m, parece una errata de 2,20: la traza de su figura pasa a 2,2 m del centro. Sería anterior a esta norma: la misma cifra está ya en un proyecto de norma de calles de Mongolia de diciembre de 2020 («Хот суурины гудамж, зам төсөллөлт», tabla Х1.3, p. 91), que trae los mismos cinco vehículos con los mismos radios;
  - el del camión con remolque, 8,50 m, mide 7,95 en su figura, y 7,71 en el modelo, por su enganche (abajo).
- **El bus gira sobre el segundo de sus tres ejes.** La norma no lo dice, pero la figura 2 dibuja el tercero direccional: en el bus a mitad del giro, sus ruedas van vueltas unos 10° en sentido contrario a las delanteras, y las del segundo, paralelas al costado. Sus trazas se ajustan con 7,0 m entre ejes, cerca de los 6,90 del segundo eje. Con el giro en el centro de los dos traseros, a 7,55 m, barrería 7,4 m, medio metro más que la figura.
- **Las colas del camión y del semirremolque,** 3,40 y 2,92 m tras su último eje, son las de los dibujos acotados, que cierran los largos impresos. Con los 3,70 y 2,98 m de la tabla 66 sumarían 12,30 y 16,56 m, y las colas saldrían más: la del camión, 0,08 m en el giro de 180° de su figura y 0,13 con el volante a tope antes de partir, y la del semirremolque, 0,02 m en los dos (`TAILS_SHORTER`).
- **El largo del bus,** 15,00 m, pasa de los 12 que el punto 18 de la misma norma y la decisión del Gobierno N 1106-N, de 20 de julio de 2006 (anexo N 2, punto 2), ponen a un vehículo solo: se agrega como lo da la tabla 66.
- **El enganche del remolque va bajo la caja del camión.** La norma no lo acota, y lo dibuja en dos lugares. Las vistas laterales de la tabla 65 y de la figura 5 terminan la barra del remolque bajo la caja, a 1,70 m del último eje del camión, leídos con los 6,20 m acotados entre ese eje y el delantero del remolque como escala. La planta de la figura 5 lo pone en la cola del camión, a 3,40 m de ese eje. Entre dos valores posibles, la biblioteca toma el que da la huella mayor, aquí el de las vistas laterales: el enganche queda a 2,40 m del eje equivalente, y la lanza mide 4,50 m. El conjunto barre así 7,06 m, frente a los 6,64 de la figura; con el enganche en la cola barrería 5,95. El costo es el radio interior, de 7,71 m, y no de los 8,50 impresos, que la propia figura tampoco alcanza: mide 7,95.
- **El remolque** se modela con dos unidades, como gira: su eje delantero, con la lanza, y la caja sobre él. Con las cotas impresas, la caja empieza a solo 0,20 m de la cola del camión, y en las curvas cerradas las dos cajas se superponen en el dibujo.
- **Ejes equivalentes:** en el centro de los dos ejes traseros de los camiones y en el del medio de los tres del semirremolque.
- **Lo demás que la norma no acota,** leído a escala en sus dibujos: la cola del tracto, 0,86 m detrás de su eje trasero, y las vías y los neumáticos, con la cara exterior de cada rueda en el costado y cada par de gemelas como un solo neumático ancho.
- **Alturas:** la norma no las da. Son las de vehículos reales, de las fichas de sus fabricantes: 1,95 m el automóvil y 4,00 m los demás, que es también el máximo legal. No se halló un documento que diga qué autocares de tres ejes circulan en Armenia: el bus toma el alto del Scania Irizar i8, que se ofrece hasta los 15,0 m de largo (ver [alturas-vehiculos.md](alturas-vehiculos.md)).
- **Articulación y tiempo de tope a tope:** la norma no los da: no se fija la primera, y el segundo son los 6 s de Austroads, como en los demás vehículos de diseño cuya norma no da un tiempo.
- **Esquinas:** vivas (chaflán 0), como las dibujan las plantas.
- **Dibujos:** el automóvil toma la forma del Toyota Land Cruiser de la biblioteca; el bus, la de un autocar de piso alto con dos puertas a la derecha, en el blanco y el verde de los buses municipales de Ereván; los camiones y el tracto, la forma común de los camiones de diseño de la biblioteca.

### Cómo se comprueban

- `crates/steerline_engine/tests/published_radius.rs` pone, a giro máximo, la cara exterior de la rueda delantera exterior de cada uno en su radio mínimo, con hasta 1 mm por fuera.
- `crates/steerline_engine/tests/hhshn.rs` comprueba el nombre, la clase, que es su fila de la tabla 66, el largo total y el de cada carrocería, los anchos, las alturas, los ejes de la vista lateral, los enganches y las ruedas, y hace los seis giros de cada figura, de 30° a 180°, con el centro del eje delantero en su círculo. En el de 180°:

| Vehículo | Rueda, tabla 68 | Modelo | Exterior, tabla 68 | Modelo | Interior, tabla 68 | Modelo | Ancho barrido, figura | Modelo |
|---|---|---|---|---|---|---|---|---|
| Л, automóvil | 6,55 | 6,52 | 6,85 | 6,83 | 4,42 | 4,35 | 3,02 | 3,01 |
| А, bus | 10,32 | 10,41 | 11,52 | 11,73 | 6,40 | 6,67 | 6,89 | 6,79 |
| Г, camión | 11,07 | 11,09 | 11,82 | 11,71 | 6,15 | 6,60 | 5,71 | 5,39 |
| А16, tracto con semirremolque | 9,69 | 9,62 | 10,19 | 10,07 | 6,20 | 2,28 | 8,09 | 8,05 |
| А20, camión con remolque | 12,06 | 12,05 | 12,63 | 12,64 | 8,50 | 7,71 | 6,64 | 7,06 |

En metros. En el modelo, los radios son la mitad del ancho de cada traza en la línea donde empieza el giro, salvo el interior del camión y el del tracto con semirremolque, que son la distancia al centro. La norma no imprime el ancho barrido: se leyó en cada figura, a su escala, a unos 0,05 m. Salvo la 1, las figuras salen estiradas a lo alto, de un 3 a un 7 %: a lo ancho se leen con su regla, y a lo alto, con el largo de la planta de su vehículo, o el de su camión en la 5. En los seis giros, lo más cerca del centro que pasa el borde interior, en la figura, a la misma escala, y en el modelo:

| Vehículo | 30° | 60° | 90° | 120° | 150° | 180° |
|---|---|---|---|---|---|---|
| Л | 4,35 / 4,36 | 4,15 / 4,15 | 4,05 / 4,05 | 4,01 / 4,01 | 4,00 / 3,99 | 4,01 / 3,98 |
| А | 6,96 / 7,10 | 6,27 / 6,41 | 5,83 / 5,96 | 5,50 / 5,68 | 5,33 / 5,49 | 5,21 / 5,37 |
| Г | 7,75 / 7,86 | 7,11 / 7,29 | 6,69 / 6,96 | 6,44 / 6,77 | 6,32 / 6,66 | 6,29 / 6,60 |
| А16 | 5,80 / 5,85 | 4,73 / 4,76 | 3,88 / 3,92 | 3,23 / 3,25 | 2,68 / 2,72 | 2,22 / 2,28 |
| А20 | 8,37 / 8,34 | 7,50 / 7,38 | 6,95 / 6,73 | 6,58 / 6,31 | 6,33 / 6,03 | 6,19 / 5,85 |

La prueba deja a la vista cada diferencia mayor que 0,09 m en los radios impresos, que 0,04 m en el ancho y que 0,06 m en el borde interior:

- **El camión barre 0,32 m menos que su figura** (`TRUCK_NARROWER`). La planta de la figura 3 no sigue las cotas de la norma, que mandan: dibuja el centro de los dos ejes traseros a 6,83 m del delantero, y no a 6,40. Con esa planta, el modelo barrería 5,72 m, como la figura, y en los seis giros su borde interior quedaría a 0,11 m o menos del dibujado. Por la misma razón, el borde interior del camión pasa hasta 0,34 m más lejos del centro que el dibujado (`INNER_OUTSIDE`), 0,27 en el giro de 90°, y 0,45 m por fuera del radio interior que imprime la tabla (`TRUCK_INNER_OUTSIDE`). Por fuera traza 0,11 m por dentro del radio exterior impreso (`TRUCK_OUTER_INSIDE`), y el tracto con semirremolque, 0,12 m (`SEMITRAILER_OUTER_INSIDE`).
- **El camión con remolque barre 0,42 m más que su figura** (`TRAIN_WIDER`), por su enganche bajo la caja del camión. En los seis giros, su borde interior pasa de 0,03 a 0,34 m más cerca del centro que el dibujado (`TRAIN_INNER_NEARER`), 0,22 en el de 90°, y a mitad del giro de 180° va hasta unos 0,5 m por dentro de la línea. Pasa 0,79 m por dentro del radio interior impreso (`TRAIN_INNER_INSIDE`).
- **Con el enganche en la cola del camión,** donde lo dibuja la planta de la figura 5, y las cotas impresas, el conjunto barrería 5,95 m, 0,69 menos que la figura, y pasaría hasta 0,77 m más lejos del centro, aunque su radio interior sería de 8,44 m. Esa planta no sigue las cotas: dibuja un conjunto de unos 23 m, y no de 19,80, que barrería 6,93 m, con el borde interior a 0,17 m o menos del dibujado. La prueba `the_coupling_of_the_plan_sweeps_less` muestra las dos cosas.
- **El bus pasa 0,21 m por fuera de su radio exterior impreso y 0,27 m por fuera del interior** (`BUS_OUTER_OUTSIDE` y `BUS_INNER_OUTSIDE`). La figura los mide en una línea que pasa unos 0,4 m delante del centro del giro que trazan sus curvas, y en ella la diferencia interior baja a 0,12 m. En los seis giros, medidos desde ese centro, el bus pasa hasta 0,18 m más lejos que el borde interior dibujado (`INNER_OUTSIDE`), 0,13 en el de 90°. La figura sale de 7,0 m entre ejes, y no de 6,90, y de un círculo del eje delantero de 9,36 m, y no de 9,43: con ellos, el modelo da ese borde a 0,06 m o menos y barre 6,91 m. Con los suyos barre 0,10 m menos que la figura (`BUS_NARROWER`).
- **El tracto con semirremolque pasa 3,92 m por dentro de los 6,20 impresos** (`SEMITRAILER_INNER_INSIDE`), como en su figura. No puede sostener el círculo de su radio, que es el de un giro corto; los demás sí sostienen el suyo.
- **En los carriles que la norma dimensiona para el «A 20»,** los siete ramales de la tabla 27 y los de dentro y de fuera de las ocho horquillas de la tabla 12, el camión con remolque cabe en giro sostenido y deja libres de 0,21 a 1,74 m. El más justo es el carril de dentro de la horquilla de 15 m, donde barre 6,29 m de 6,50. En el ramal de 15 m de radio interior barre 5,10 m de 6,00.

## Vehículos de diseño de Mozambique (ANE)

Recopilado el 2026-12-24. Fuente: Administração Nacional de Estradas (ANE), la administración de carreteras de Mozambique, *Manual de Dimensionamento Geométrico*, 2019:
- Tabela 4-1 «Características do veículo de projecto», p. 40: el alto, el ancho, el largo, los voladizos, la batalla y el radio mínimo de giro de sus seis vehículos, del DV1 al DV6;
- Figuras 4-1 a 4-3, pp. 41 a 43: la planta acotada y el giro del camión (DV2), del bus (DV3) y del tracto con semirremolque (DV4), con seis salidas, de 30° a 180°;
- apartado 5.6, p. 60, que repite los radios de la tabla, y apartado 5.9, p. 65, que da el radio exterior mínimo del DV3 y del DV4 en las curvas cerradas;
- Tabela 10-1, p. 179, con la Figura 10-6, p. 178, y Figura 10-7, p. 180: los anillos de las rotondas y el ancho de su calzada.

El manual no lleva código, y se nombra por las siglas de su editor. Se agregan cuatro de los seis vehículos, con «(ANE)» en su nombre:

| Id | Vehículo | Ancho | Largo | Alto | Vol. del. | Entre ejes | Enganches | Vol. tras. | Radio | Ángulo |
|---|---|---|---|---|---|---|---|---|---|---|
| `mz-ane-utilitario` | Utilitário 4x4 | 2,10 | 5,80 | 2,33 | 0,90 | 3,40 | — | 1,50 | 7,3 | 32,149° |
| `mz-ane-camion` | Camião simples | 2,60 | 11,00 | 4,30 | 1,50 | 6,50 | — | 3,00 | 12,8 | 33,753° |
| `mz-ane-bus` | autocarro simples | 2,60 | 12,10 | 4,30 | 2,10 | 7,60 | — | 2,40 | 12,8 | 40,181° |
| `mz-ane-semirremolque` | camião + semi-reboque | 2,60 | 15,00 | 4,30 | 1,20 | 4,80 + 8,43 | −0,63 | 1,20 | 13,7 | 22,599° |

Medidas en metros. «Entre ejes» va del eje delantero al eje trasero y, en el semirremolque, de su pivote al centro de sus dos ejes. «Enganches» da dónde va el pivote desde el eje trasero del tracto: por delante (−). El voladizo trasero es el de la última unidad.

Las cotas y el radio del 4×4 (DV1) y del camión (DV2) son los mismos que en Kenia (RDM 1.3), cuyo manual dibuja también el giro del camión, del bus y del tracto con semirremolque. Este último (DV4) es el DV5 de Kenia y el DV4 de Etiopía, que toman de aquí el pivote: una corrección en uno va a los cinco, con los de Sierra Leona y Sudán del Sur.

### Lo que la biblioteca deriva o supone

- **El radio, en la rueda delantera exterior,** en su borde exterior, puesto en el costado de la carrocería: las Figuras 4-1 y 4-3 lo trazan hasta la trayectoria de esa rueda.
- **Rige el radio de la tabla,** 12,8 m en el camión y 13,7 m en el tracto con semirremolque, que el apartado 5.6 repite. Sus figuras trazan el giro con 12,5 m en esa rueda, los mismos que el apartado 5.9 da al tracto en las curvas cerradas, y pedirían un ángulo mayor.
- **El bus lleva las ruedas a ras del costado,** como el de Kenia, cuya figura imprime los mismos tres radios. La Figura 4-2 las dibuja a caballo del costado, sin acotarlas. Con la cara exterior 0,13 m por fuera, los tres radios salen, a 5 cm, de un mismo ángulo, 40,592°. No se sigue ese dibujo, porque pide un ángulo mayor y las ruedas de un bus no asoman de su carrocería. A ras del costado, los tres no salen de un mismo ángulo, y rige el menor, el del radio de giro, 40,181°.
- **La fila del bus no cierra:** suma 12,3 m, y su largo impreso es 12,1. La figura acota 2,4 m de voladizo trasero, y no 2,6, y con ellos cierra. Con 2,6 m, la cola saldría 2 cm más al entrar en el giro de la figura, y 5 cm más con el volante a tope antes de partir.
- **La fila del tracto con semirremolque tampoco cierra:** suma 16,2 m, y su largo impreso es 15,2. Se toman las cotas de la figura, que suman sus 15,0 m. Son 0,20 m menos que en la tabla (`SHORTER_THAN_ITS_TABLE`), como en Etiopía; con ellos en la cola, esta saldría menos de 1 cm más al girar, y el resto del barrido sería el mismo.
- **El ancho:** la tabla da 2,6 m, y las figuras del camión y del tracto con semirremolque, 2,5. Se toma el mayor.
- **El pivote del semirremolque,** que el manual no acota, va 0,63 m delante del eje trasero del tracto. Es el centro del arco con que la Figura 4-3 dibuja el giro del frente del semirremolque, leído a escala: 0,62 m, redondeados hacia el lado que más barre. Ese frente va donde el arco corta los costados, 0,87 m delante del pivote. La traza interior de la figura, con sus 2,5 m de ancho, pide uno de 0,5 a 0,7 m delante del eje, según la salida. Con el que se toma y el ancho de la tabla, el modelo barre por dentro más que ella en las seis.
- **La cola del tracto,** que la figura no acota, va 1,35 m detrás de su eje trasero, como en los de AASHTO.
- **Vías y neumáticos:** el borde exterior de cada rueda, en el costado, con un neumático de 0,30 m.
- **Alturas:** la de la tabla, 4,3 m, en el camión, en el bus y en el tracto con semirremolque, con un solo alto por conjunto. El 4×4 toma 2,33 m, los del Toyota Land Cruiser 78 con su parrilla de techo, y no los 1,3 m que imprime la tabla (ver [alturas-vehiculos.md](alturas-vehiculos.md)).
- **Articulación y tiempo de tope a tope:** el manual no los da: no se fija la primera, y el segundo son los 6 s de Austroads, como en los demás vehículos de diseño cuya norma no lo da.
- **Esquinas:** vivas (chaflán 0), como las dibujan las figuras.
- **Dibujos:** el 4×4 toma la forma de la serie 70 de Toyota. El bus es uno urbano a gas natural, como los que el Gobierno entrega a los municipios, con sus colores, verde y blanco, y las puertas a la izquierda, porque en Mozambique se circula por ese lado. Su techo va a 3,68 m, y el carenado de los cilindros de gas completa los 4,3 m de la norma. El camión y el tracto llevan la forma común de los camiones de diseño de la biblioteca.

### Cómo se comprueban

- `crates/steerline_engine/tests/published_radius.rs` pone, a giro máximo, el borde exterior de la rueda delantera exterior de cada uno en su radio, con hasta 1 mm por fuera.
- `crates/steerline_engine/tests/ane.rs` comprueba el nombre, la clase, que es su fila de la tabla, el largo total y el de cada unidad, los anchos, las alturas, los ejes de la vista lateral, el pivote y las ruedas. Y hace el giro de 180° de las tres figuras, con la rueda delantera exterior en el radio desde el inicio:

| Giro de 180° | Esquina, figura | Esquina, modelo | Interior, figura | Interior, modelo | Barrido, figura | Barrido, modelo |
|---|---|---|---|---|---|---|
| Camión, en los 12,5 m de su figura | 13,3 | 13,34 | 8,22 | 8,09 | 5,08 | 5,24 |
| Camión, a giro máximo, en 12,8 m | 13,3 | 13,62 | 8,22 | 8,44 | 5,08 | 5,18 |
| Bus, a giro máximo, en 12,8 m | 14,1 | 14,14 | 7,4 | 7,75 | 6,7 | 6,38 |
| Tracto con semirremolque, en los 12,5 m de su figura | 13,0 | 13,01 | 5,48 | 5,23 | 7,52 | 7,78 |
| Tracto con semirremolque, a giro máximo, en 13,7 m | 13,0 | 14,17 | 5,48 | 6,92 | 7,52 | 7,24 |

En metros; el barrido sale de las cifras sin redondear. «Esquina» es el radio de la esquina delantera de la carrocería, e «Interior», lo más cerca del centro que pasa la rueda trasera interior. Los del bus están impresos. Los interiores de los otros dos se leyeron en el dibujo, a 5 cm, con los 12,5 m como escala.

- **En la línea de su figura,** el camión y el tracto con semirremolque barren por dentro 0,13 y 0,25 m más que lo dibujado, por el ancho de la tabla y, en el segundo, también por el pivote. Con el pivote sobre el eje del tracto, el semirremolque pasaría 0,27 m por fuera de su traza.
- **A giro máximo, el tracto con semirremolque barre menos que su figura,** que gira más cerrado que la tabla. La mayor diferencia no es la de la salida de 180°, sino la de 150° (`SEMITRAILER_NARROWER`):

  | Salida | 60° | 90° | 120° | 150° | 180° |
  |---|---|---|---|---|---|
  | Interior de la figura, leído a 5 cm | 7,36 | 6,62 | 5,95 | 5,55 | 5,48 |
  | Interior del modelo | 8,52 | 7,85 | 7,40 | 7,11 | 6,92 |
  | Barrido que le falta | 0,02 | 0,07 | 0,29 | **0,40** | 0,28 |

- **A giro máximo, el camión barre 0,10 m más que su figura** en la salida de 180°, pero su rueda trasera interior pasa 0,22 m por fuera de la dibujada, y la del tracto con semirremolque, 1,44 m (`INNER_OUTSIDE_THE_FIGURES`): los dos giran más abierto que sus figuras.
- **El costado interior del bus pasa 0,30 m por fuera de los 7,4 m impresos** en un giro sostenido, y 0,35 m en el de la figura, que termina antes de llegar a él (`BUS_INNER_UNREACHED` y `BUS_INNER_UNREACHED_IN_180`). Lo que su cola sale de menos por el voladizo de la figura está en `BUS_TAIL_SHORTER`.
- **Rotondas (Tabela 10-1).** El costado interior de los cuatro queda por fuera del radio interior en los ocho anillos: el del tracto con semirremolque, de 3,59 m en el menor a 0,64 en el mayor (`SEMITRAILER_CLEAR_OF_THE_RING`). En los menores, el camión, el bus y el tracto con semirremolque no pueden girar tan cerrado: a tope, su esquina pasa por fuera del radio exterior hasta 0,62, 1,15 y 1,17 m (`OVER_THE_RING`). La tabla es la de otro vehículo, un articulado de 15,5 m con un solo eje al final de su semirremolque (p. 179). La misma página dice que los demás, también los rígidos de 11 y de 12 m, piden menos espacio, pero con los radios de la Tabela 4-1 no es así en esos anillos. La tabla deja 1 m de holgura: en la rotonda menor, de 28 m, el bus y el tracto con semirremolque pasarían 0,15 y 0,17 m por fuera del borde. En su anillo, el bus y el tracto caben desde la de 30,8 m, y el camión, desde la de 29,8 m.
- **Ancho de la calzada en rotonda (Figura 10-7),** un gráfico de la administración de carreteras noruega, leído a 5 cm de 30 a 60 m de diámetro. El camión y el bus ocupan entre 0,19 m menos y 1 cm más que la calzada de su clase, y el tracto con semirremolque, de 0,18 a 0,88 m menos.

Las trazas del modelo se superpusieron además a las Figuras 4-1 y 4-3, en sus seis salidas. Con la rueda en los 12,5 m, la interior pasa por dentro de la dibujada: en la mediana de cada salida, de 0,08 a 0,21 m en el tracto con semirremolque, y de 0,06 a 0,20 m en el camión, salvo en la de 30°, donde coinciden a 2 cm. Es una lectura sobre las imágenes, y no una prueba del repositorio.

### Lo que no se agregó

- **El DV5 y el DV6,** «Camião Típico de 5 eixos» y «Camião Típico de 6 eixos com Reboque». La tabla da su batalla en un solo número, 18,9 y 20,4 m, sin decir cómo se reparte entre el vehículo que tira y lo que arrastra, y no tienen figura: no se sabe cómo giran. Sus cotas tampoco cierran: suman 21,9 y 23,4 m, y sus largos impresos son 20,9 y 22 m. En las carreteras de gran volumen, el manual pide como vehículo de proyecto un camión con remolque («camião com atrelado»), salvo en terreno muy sinuoso (p. 39). La biblioteca no trae el de Mozambique: hay que tomar el de otra norma o crear uno propio.

## Vehículos de diseño de Ucrania (HBN V.2.3-555)

Recopilado el 2026-12-24. Fuente: Ministerio de Infraestructura de Ucrania, ГБН В.2.3-37641918-555:2016 «Автомобільні дороги. Транспортні розв’язки в одному рівні. Проектування» (HBN V.2.3-37641918-555:2016), su norma de intersecciones a nivel de las carreteras, en la reedición de 2022 con el cambio n.º 1:
- puntos 3.1.1 a 3.1.6, pp. 4 y 5: qué es el ancho barrido («динамічний габарит», Дг) y dónde se mide el radio de giro (Rп);
- tabla 4.2 «Параметри повороту та динамічний габарит РТЗ», p. 10: dos radios por vehículo y, con cada uno, el ancho que barre en giros de 50, 70, 130 y 200;
- anexo А: la figura А.1 «Геометричні параметри РТЗ», p. 38, con la vista lateral acotada y el ancho de sus seis vehículos, y la figura А.2, p. 39, con el esquema del ancho barrido y su fórmula, Дг = Rз − Rв.

Se leyó también la edición original, de 2016, que trae las mismas cotas (p. 31) y los mismos anchos (p. 7).

Se agregan los seis, con «(HBN V.2.3-555)» en su nombre:

| Id | Vehículo | Ancho | Largo | Alto | Vol. del. | Entre ejes | Enganches | Vol. tras. | Radio | Ángulo |
|---|---|---|---|---|---|---|---|---|---|---|
| `ua-hbn-automovil` | Легковий автомобіль | 1,80 | 5,79 | 1,99 | 0,91 | 3,35 | — | 1,53 | 6,0 | 25,897° |
| `ua-hbn-camion` | Вантажний автомобіль | 2,60 | 9,15 | 4,00 | 1,22 | 6,10 | — | 1,83 | 8,0 | 33,261° |
| `ua-hbn-bus-2-ejes` | Автобус міжміський, міський (односкладний) | 2,60 | 13,00 | 3,87 | 2,70 | 7,00 | — | 3,30 | 10,0 | 44,427° |
| `ua-hbn-bus-3-ejes` | Автобус далекого прямування | 2,60 | 14,50 | 4,00 | 2,80 | 7,95 | — | 3,75 | 11,0 | 46,280° |
| `ua-hbn-camion-remolque-22` | Автопоїзд середній (з напівпричепом) | 2,60 | 22,00 | 4,00 / 1,25 | 1,40 | 5,30 + 3,20 + 6,90 | +2,90 y 0 | 2,30 | 10,0 | 32,005° |
| `ua-hbn-camion-remolque-25` | Автопоїзд важкий (з причепом) | 2,60 | 25,25 | 4,00 / 1,25 | 1,40 | 6,25 + 3,45 + 8,15 | +3,25 y 0 | 2,75 | 10,0 | 38,682° |

Medidas en metros. «Entre ejes» va del eje delantero al eje trasero, o al centro de su par, y, en cada unidad arrastrada, de su enganche a su eje equivalente. «Enganches» da dónde va cada uno, por detrás (+) del eje equivalente de la unidad que tira. El voladizo trasero es el de la última unidad. El radio es el menor de los dos que da la tabla, el que se toma como mínimo.

### Lo que la biblioteca deriva o supone

- **El radio, leído de dos maneras.** La norma define el Rп como el radio menor de la curva interior del barrido: a esa distancia del centro del giro pasa el costado interior del vehículo. Pero ninguna lectura única da los anchos de su propia tabla:
  - **En los dos buses y los dos camiones con remolque la definición no se sostiene.** Con el costado interior a 10 u 11 m barrerían en el giro mayor de 5,87 a 7,05 m, de 1,0 a 2,5 m menos que lo impreso. Con el Rп en el centro del eje delantero, los anchos salen a 0,38 m o menos. Ahí se leen: δ = asen(L / R), con L la distancia entre ejes (`AT_STEER_AXLE_CENTRE`). Es un ángulo mayor que el de la definición: en el giro de 200 gon su costado interior pasa a 5,99, 6,51, 4,09 y 2,23 m del centro, y no a los 10 u 11 m impresos.
  - **En el automóvil y el camión se toma la definición.** Es la lectura que más se acerca a sus anchos, a 0,41 m o menos, y la del ángulo menor. Con el Rп en el centro del eje delantero barrerían más que lo impreso en los cuatro giros, de 0,16 a 0,31 m el automóvil y de 0,47 a 0,64 m el camión. El ángulo es δ = atan(L / (R + w / 2)), con w el ancho (`OWN_TEST`).
  - **El centro del eje trasero, una tercera lectura, no se toma.** Por ahí traza la trayectoria el esquema de la figura А.2, sin rotular en ella el Rп. El automóvil y el camión barrerían en el giro mayor 3,00 y 5,08 m, casi lo impreso, pero con un ángulo mayor, 29,2° y 37,3°, y se apartarían más de la tabla en los otros tres giros, hasta 0,36 m. Los otros cuatro barrerían hasta 0,98 m menos.
- **De dónde vendría la diferencia.** La norma no lo dice, y es una deducción nuestra. Los cuatro giros de la tabla y sus pares de radios están en la guía finlandesa de intersecciones (arriba), que mide el radio en el centro del eje delantero, y el camión con remolque de 25,25 m es su camión modular, cota por cota. El automóvil y el camión, en cambio, son más largos que los finlandeses: 3,35 y 6,10 m entre ejes, y no 2,90 y 4,70. Con la lectura finlandesa barren de más.
- **Los giros, en gon.** La tabla los rotula en grados («град») desde 2022, y en 2016 dejaba la unidad en blanco. Se leen en gon, como los de la guía finlandesa, en los que 200 son 180°. En grados, los buses y los camiones con remolque barrerían hasta 0,57 m más que lo impreso, y sus ocho filas quedan más lejos de la tabla.
- **Una cifra que parece una errata:** con el radio de 12,0 m, el bus de dos ejes lleva 3,9 m en el giro de 50, menos que los 4,8 m del radio menor. El modelo barre 4,90 m. No se compara.
- **El camión con remolque de 22,00 m.** El cambio de 2022 lo rotula «з напівпричепом», con semirremolque. Pero su lámina, la misma de 2016, dibuja y acota un camión de tres ejes con un remolque de lanza de cuatro. Y 22 m es el largo máximo que las reglas de tránsito ucranianas dan a un camión con remolque; a un tracto con semirremolque le dan 18,75 m. Se modela lo que dibuja la lámina. El otro, de 25,25 m, pasa de ese máximo.
- **Los dos remolques** llevan dos unidades, como giran: el bogie delantero con su lanza y la caja sobre él.
- **El bus de tres ejes** gira sobre el centro de sus dos ejes traseros. La norma no dice si el último es direccional. Con el giro en el motriz, el primero de los dos, barrería hasta 0,56 m menos que lo impreso.
- **El largo del automóvil:** sus cotas suman 5,78 m, y el largo impreso es de 5,79. Manda el largo, y el centímetro va en la cola.
- **Lo que las láminas de los dos camiones con remolque no acotan** se lee en ellas entre las cotas vecinas, porque no guardan una sola escala. La caja de cada camión termina 0,04 y 0,17 m detrás del enganche, y la de cada remolque empieza 2,16 m delante del centro de su bogie. Los ejes de cada par van a 1,50, 1,36 y 1,28 m uno del otro en el de 22,00 m, y a 1,60, 1,34 y 1,42 m en el de 25,25; el centro de cada par sí está acotado.
- **Vías y neumáticos:** la norma no los da. El borde exterior de cada rueda va en el costado, con un neumático de 0,30 m.
- **Alturas:** la norma no las da. El automóvil toma 1,99 m, los de un monovolumen de nueve plazas; el bus de dos ejes, 3,87 m, los de un autocar casi igual en largo y en distancia entre ejes, y los demás, 4,00 m, que son también el máximo legal (ver [alturas-vehiculos.md](alturas-vehiculos.md)).
- **Articulación y tiempo de tope a tope:** la norma no los da: no se fija la primera, y el segundo son los 6 s de Austroads, como en los demás vehículos de diseño cuya norma no da uno.
- **Esquinas:** vivas (chaflán 0), como las dibuja la figura А.2.
- **Dibujos:** el automóvil toma la forma del Toyota Land Cruiser de la biblioteca. Los dos buses son autocares de piso alto, con bodegas y dos puertas a la derecha: la fila del de dos ejes cubre el interurbano, y la del de tres, el de larga distancia. Los camiones llevan la forma común de los camiones de diseño de la biblioteca.

### Cómo se comprueban

- `crates/steerline_engine/tests/published_radius.rs` pone, a giro máximo, el centro del eje delantero de los dos buses y de los dos camiones con remolque en su radio, con hasta 1 mm por fuera.
- `crates/steerline_engine/tests/hbn555.rs` pone el costado interior del automóvil y del camión en el suyo, con la misma tolerancia. Comprueba además el nombre, la clase, que es su fila de la tabla, el largo total y el de cada unidad, los anchos, las alturas, los ejes de la vista lateral, los enganches y las ruedas. Y hace los cuatro giros de la tabla con los dos radios de cada vehículo, siempre con el centro del eje delantero en un círculo. El ancho se mide como en la fórmula de la norma, el radio exterior menos el interior, sobre un mismo rayo desde el centro del giro y donde es mayor:

| Id | Rп | 50 gon | 70 gon | 130 gon | 200 gon |
|---|---|---|---|---|---|
| `ua-hbn-automovil` | 6,0 | 2,62 / 2,4 | 2,74 / 2,7 | 2,86 / 2,8 | 2,88 / 3,0 |
| `ua-hbn-automovil` | 8,0 | 2,53 / 2,5 | 2,61 / 2,6 | 2,68 / 2,6 | 2,69 / 2,8 |
| `ua-hbn-camion` | 8,0 | 4,10 / 3,8 | 4,38 / 4,2 | 4,75 / 4,7 | 4,86 / 5,2 |
| `ua-hbn-camion` | 10,0 | 4,01 / 3,6 | 4,24 / 4,0 | 4,51 / 4,5 | 4,56 / 4,7 |
| `ua-hbn-bus-2-ejes` | 10,0 | 5,05 / 4,8 | 5,58 / 5,9 | 6,45 / 6,5 | 6,82 / 6,9 |
| `ua-hbn-bus-2-ejes` | 12,0 | 4,90 / 3,9 | 5,35 / 5,4 | 5,99 / 5,9 | 6,19 / 6,3 |
| `ua-hbn-bus-3-ejes` | 11,0 | 5,31 / 5,3 | 5,91 / 6,2 | 6,93 / 6,8 | 7,39 / 7,3 |
| `ua-hbn-bus-3-ejes` | 13,0 | 5,16 / 5,0 | 5,68 / 5,8 | 6,45 / 6,2 | 6,72 / 6,5 |
| `ua-hbn-camion-remolque-22` | 10,0 | 5,08 / 5,0 | 5,72 / 5,6 | 6,99 / 6,9 | 7,76 / 7,6 |
| `ua-hbn-camion-remolque-22` | 12,0 | 4,94 / 4,8 | 5,48 / 5,1 | 6,42 / 6,3 | 6,83 / 6,7 |
| `ua-hbn-camion-remolque-25` | 10,0 | 5,55 / 5,6 | 6,38 / 6,1 | 8,23 / 8,2 | 9,66 / 9,5 |
| `ua-hbn-camion-remolque-25` | 12,0 | 5,41 / 5,2 | 6,14 / 5,9 | 7,56 / 7,4 | 8,41 / 8,1 |

Modelo e impreso, en metros. Sin la cifra que parece una errata quedan 47. En 12 el modelo barre menos que lo impreso, hasta 0,34 m, y en los otros 35, más, hasta 0,41 m, del lado seguro. En 39 la diferencia, al centímetro, es de 0,25 m o menos. La prueba deja a la vista la mayor de cada vehículo (`NARROWER` y `WIDER`):
- **El camión barre 0,34 m menos en el giro mayor** con el radio de 8,0 m: 4,86 m frente a 5,2. Ningún ángulo da sus cuatro anchos: uno mayor barrería más en los cuatro, y en los otros tres ya barre de 0,05 a 0,30 m más.
- **Los buses barren 0,32 y 0,29 m menos en el giro de 70 gon** con el radio menor. En los otros tres giros quedan entre 0,08 m menos y 0,25 m más.
- **El automóvil** barre 0,12 m menos en el giro mayor, y **el camión con remolque de 25,25 m,** 0,05 m menos en el de 50 gon. El de 22,00 m siempre barre más.

La misma prueba comprueba lo que dan las lecturas que no se tomaron, y que el camión con remolque de 25,25 m no puede sostener el círculo de su radio, que es el de un giro corto, como el de una intersección. Los demás sí sostienen el suyo.

### Lo que no se agregó

- **El bus urbano articulado y el trolebús articulado,** que nombra la nota de la tabla 4.2: la norma no da sus medidas ni su radio.
- **Una tabla de fricción lateral.** No la traen ni esta norma ni las de trazado de carreteras y de calles (ver [fuentes-friccion-lateral.md](fuentes-friccion-lateral.md)).

## Vehículos de diseño de California, EE. UU. (HDM)

Recopilado el 2026-12-24. Fuente: California Department of Transportation (Caltrans), el departamento de transporte del estado, *Highway Design Manual* (HDM), 7.ª edición, capítulo 400 «Intersections at Grade» (septiembre de 2023), Topic 404 «Design Vehicles»:
- Index 404.4, pp. 400-16 a 400-18: en qué rutas se usa cada vehículo, y sus medidas principales;
- Figures 404.5A a 404.5G, pp. 400-19 a 400-25: el diagrama acotado de cada uno, en vista lateral y en planta, con su radio de giro, su tiempo de tope a tope y los ángulos máximos de su dirección y de su articulación, y sus curvas de giro de 30° a 180°, a escala;
- Index 404.5, pp. 400-18 y 400-26: qué mide cada dato.

Se agregan los cinco vehículos, con «(HDM)» en su nombre:

| Id | Vehículo | Ancho | Largo | Alto | Vol. del. | Entre ejes | Enganches | Vol. tras. | Radio | Ángulo |
|---|---|---|---|---|---|---|---|---|---|---|
| `us-ca-hdm-semirremolque-staa` | STAA Design Vehicle | 2,591 | 21,946 | 4,10 / 4,12 | 1,219 | 7,01 + 12,497 | 0 | 1,22 | 17,12 | 26,299° |
| `us-ca-hdm-semirremolque-legal` | California Legal Design Vehicle | 2,591 | 19,812 | 4,10 / 4,12 | 0,914 | 6,096 + 11,582 | 0 | 1,22 | 15,06 | 26,293° |
| `us-ca-hdm-bus-12` | 40-Foot Bus Design Vehicle | 2,591 | 12,192 | 3,56 | 2,134 | 7,62 | — | 2,438 | 12,92 | 40,943° |
| `us-ca-hdm-bus-14` | 45-Foot Bus & Motorhome Design Vehicle | 2,591 | 13,716 | 4,07 | 1,893 | 8,687 | — | 3,136 | 13,75 | 44,242° |
| `us-ca-hdm-bus-articulado` | 60-Foot Articulated Bus Design Vehicle | 2,591 | 18,288 | 3,42 | 2,621 | 6,706 + 4,023 | +1,89 | 3,048 | 12,13 | 38,235° |

Medidas en metros. «Entre ejes» va del eje delantero al eje trasero, o al centro de su par, y, en cada unidad arrastrada, de su pivote o su articulación a su eje equivalente. «Enganches» da dónde va cada uno: 0, sobre el eje equivalente del tracto; con signo (+), detrás de él. El voladizo trasero es el de la última unidad. El radio es el que imprime el manual, en pies: 56,16, 49,4, 42,4, 45,1 y 39,8.

El tracto con semirremolque STAA lleva el nombre de la ley federal de 1982 que admite esos camiones, la *Surface Transportation Assistance Act*. El manual lo pide en la red nacional de camiones, en sus accesos y en las demás rutas del estado (p. 400-16). El CA Legal se usa donde no es factible usar el STAA, y con el acuerdo del encargado de camiones del distrito (p. 400-17). En las rotondas, es el vehículo de las rutas donde no se admiten los STAA (p. 400-50).

### Lo que la biblioteca deriva o supone

- **El radio, donde empieza la curva.** Las láminas lo rotulan «Radius to outside wheel at beginning of curve», y el Index 404.5 (p. 400-18) dice que se mide en la trayectoria de la rueda delantera exterior al comienzo de la curva. Ahí el vehículo sigue recto y su eje delantero apunta al centro del giro. El centro de ese eje recorre entonces un círculo menor en media vía, 4,25 pies, y de él sale el ángulo: δ = asin(L / (R − 4,25 pies)).
- **El ángulo impreso** («Steering Lock Angle»), 26,3, 26,3, 41,0, 44,3 y 38,3°, es el del mismo giro. Pasa hasta 0,07° del que sale del radio, por el redondeo de los dos. Se toma el menor, el del radio, también en los articulados. El manual lo define como el promedio de los de las dos ruedas (p. 400-26), pero con sus radios solo cuadra como el ángulo único del modelo: leído como promedio, pediría radios de 0,1 a 0,2 pies mayores que los impresos, más que su redondeo.
- **Dentro de la curva, la rueda se cierra.** A tope pasa de 0,12 a 0,34 m por dentro del radio impreso, como la dibujan las plantillas. Si el radio se leyera en ese giro ya sostenido, los ángulos serían de 0,2 a 1,4° menores, y el modelo giraría más abierto que las plantillas.
- **Los dos giros más abiertos.** Las Figures 404.5B y 404.5D repiten los dos tractos con semirremolque en curvas de 67 y 60 pies, para donde el vehículo no tenga que detenerse antes de entrar (p. 400-15). No son otros vehículos. Para trazarlas, fije en **Volante** un radio de 19,13 m en el STAA y de 16,99 m en el CA Legal: son los de las láminas, llevados al centro del eje delantero.
- **Los pares de ejes** se tratan con un eje equivalente en su centro, donde los acota la lámina. El texto da la distancia del pivote al último eje del semirremolque, 43 y 40 pies, y la lámina, la distancia al centro del par, 41 y 38: los ejes van a 4 pies uno de otro (1,22 m). Los de los tractos y los de los dos buses rígidos, que no acota, se leen a escala en las plantas: 4,2 pies (1,28 m). Los dos buses rígidos llevan dos ejes traseros porque así los dibuja el manual.
- **La cola de los tractos** llega 1,35 m detrás del centro de su par, como en el WB-19 y el WB-20 de AASHTO. La lámina no la acota, y su planta dibuja el borde de los últimos neumáticos a 4 pies (1,22 m). No cambia lo que barre el conjunto.
- **El bus articulado:** el cuerpo delantero mide 34,8 pies y el trasero, 21,2, y cada uno queda a 2 pies de la articulación. El fuelle lo cubre la huella.
- **Vías y neumáticos:** el manual mide la vía entre las caras exteriores de los neumáticos y le da el ancho de la carrocería, 8,5 pies, así que esas caras quedan en el costado. No da el neumático, que se supone de 0,30 m.
- **Alturas:** el manual no las da. Son las de vehículos que se venden o circulan en California. Las del bus de 12,19 m y del articulado no son las de una ficha de fabricante, sino las de un informe del National Renewable Energy Laboratory y del ensayo federal de buses; la del bus o casa rodante es la de una casa rodante de su largo, 4,07 m (ver [alturas-vehiculos.md](alturas-vehiculos.md)).
- **Articulación:** el tope que imprime cada lámina («Articulating Angle»), 70° en los dos tractos con semirremolque y 50° en el bus.
- **Tiempo de tope a tope:** el que imprime cada lámina, 6 s (ver [fuentes-tope-a-tope.md](fuentes-tope-a-tope.md)).
- **Esquinas:** vivas (chaflán 0), como las dibuja.
- **Dibujos:** los tractos son de capó, con la litera hasta donde la acota la lámina. El bus de 12,19 m es el que ella dibuja, un autocar suburbano de piso alto y tres ejes, no un bus urbano, aunque el manual da sus medidas por típicas de los dos. El de 13,72 m es un autocar con los equipos de techo de una casa rodante, y el articulado, un bus urbano de piso bajo con tres puertas. Los buses llevan las puertas a la derecha. El de 12,19 m y el articulado toman los colores de los buses expresos y locales de la red de Los Ángeles.

### Cómo se comprueban

- `crates/steerline_engine/tests/published_radius.rs` comprueba que ningún vehículo gira más que el ángulo impreso.
- `crates/steerline_engine/tests/lock_to_lock.rs` comprueba los 6 s de tope a tope.
- `crates/steerline_engine/tests/hdm.rs` comprueba el nombre, la clase, que es la de su lámina, el largo total y el de cada cuerpo, los anchos, las alturas, los ejes de la vista lateral, los enganches y las ruedas. Además:
  - **El radio.** Donde empieza la curva, la cara exterior de la rueda delantera exterior pasa por el radio impreso, con hasta 1 mm por fuera.
  - **Las siete plantillas.** El modelo, con el centro del eje delantero en su círculo, repite sus curvas y sus anchos barridos, leídos a escala, a 3,5 cm o menos. Las láminas son imágenes, y un píxel vale de 7 a 8 cm. El STAA repite además los anchos de sus seis giros, de 30° a 180°.
  - **Los ramales.** Con la rueda delantera exterior en el borde del carril, los neumáticos de los dos tractos con semirremolque caben en los anchos que la Table 504.3 (p. 500-17) da a los carriles de los ramales para los camiones. En el radio menor de cada fila, al STAA le sobran de 0,23 a 0,35 m, y 0,09 m en la última, la del carril de 12 pies, desde los 350 pies de radio. La primera fila, bajo 150 pies, no tiene un radio menor y no se comprueba.
  - **La articulación.** Los tres articulados sostienen el círculo de su giro a tope sin llegar al tope impreso. El CA Legal se queda a 0,2° del suyo.
  - **Los dos buses que el manual toma de AASHTO,** el de 40 pies y el articulado, tienen las medidas del CITY-BUS y del A-BUS de la biblioteca, con un radio de giro mayor.

Lo que da cada plantilla y, detrás de la barra, lo que hace el modelo, en metros. El ancho es el mayor de la carrocería, medido por el radio:

| Lámina | Radio impreso, pies | Rueda, giro de 180° | Costado interior, 180° | Esquina delantera, 180° | Ancho, 90° | Ancho, 180° |
|---|---|---|---|---|---|---|
| 404.5A, STAA | 56,16 | 16,99 / 16,99 | 7,02 / 7,03 | 17,53 / 17,53 | 8,34 / 8,34 | 10,50 / 10,50 |
| 404.5B, STAA | 67 | 20,33 / 20,34 | 11,77 / 11,78 | 20,79 / 20,79 | 7,72 / 7,71 | 9,02 / 9,01 |
| 404.5C, CA Legal | 49,4 | 14,94 / 14,93 | 5,24 / 5,25 | 15,34 / 15,33 | 7,88 / 7,87 | 10,10 / 10,08 |
| 404.5D, CA Legal | 60 | 18,22 / 18,21 | 9,98 / 10,00 | 18,55 / 18,53 | 7,28 / 7,26 | 8,56 / 8,53 |
| 404.5E, bus de 40 pies | 42,4 | 12,65 / 12,65 | 7,58 / 7,59 | 14,02 / 14,02 | 5,84 / 5,83 | 6,43 / 6,41 |
| 404.5F, bus de 45 pies | 45,1 | 13,43 / 13,43 | 7,80 / 7,81 | 14,71 / 14,70 | 6,16 / 6,13 | 6,91 / 6,88 |
| 404.5G, bus articulado | 39,8 | 11,89 / 11,89 | 6,51 / 6,53 | 13,54 / 13,52 | 6,27 / 6,25 | 7,01 / 6,98 |

### Lo que no se agregó

- **El vehículo de cargas especiales** con que el manual comprueba las rotondas, «CALTRANS OS OW HEAVY HAUL» (Figure 405.10B, p. 400-49). La figura acota largos y la luz inferior: faltan el ancho, la vía y el radio o el ángulo de giro.
- **Los dobles y el semirremolque de 53 pies.** El manual no los usa como vehículos de diseño, porque giran más cerrado que los dos tractos con semirremolque (pp. 400-16 y 400-17).

## Vehículos de diseño de Alberta, Canadá (HGDG)

Recopilado el 2026-12-24. Fuente: Alberta Infrastructure, el ministerio que llevaba entonces las carreteras de la provincia (hoy, Transportation and Economic Corridors), *Highway Geometric Design Guide* (HGDG), capítulo D, *At-Grade Intersections*, agosto de 1999, con hojas de abril de 1995, de junio de 1996 y de agosto de 1999:
- Table D.5 «Design Vehicles and Minimum Turning Radii», p. D-38: el radio de giro mínimo de sus diecisiete vehículos, el medio de los pesados y el máximo de los conjuntos;
- Figures D-5a, p. D-40, y D-5b, p. D-41: las medidas y el alto de los principales;
- Figures D-5f a D-5l, pp. D-48 a D-54: la planta acotada de cada vehículo y sus plantillas de giro, a escala, una por radio, con los giros de 30°, 60°, 90°, 120°, 150° y 180°;
- p. D-39: qué recorre el radio, la rueda delantera exterior («turning radii described by the outer front wheel»); lo dice del WB-15 y del WB-12.

La guía proyecta las intersecciones con las plantillas del radio medio (apartado D.5.2, p. D-56). Se agregan quince de los diecisiete, con «(HGDG)» en su nombre:

| Id | Vehículo | Ancho | Largo | Alto | Vol. del. | Entre ejes | Enganches | Vol. tras. | Radio | Ángulo |
|---|---|---|---|---|---|---|---|---|---|---|
| `ca-ab-hgdg-automovil` | Passenger Car | 2,10 | 5,80 | 1,99 | 0,90 | 3,40 | — | 1,50 | 7,3 | 32,149° |
| `ca-ab-hgdg-automovil-casa-rodante` | Travel Trailer | 2,10 / 2,40 | 14,90 | 1,99 / 3,51 | 0,90 | 3,40 + 5,60 | +1,50 | 3,50 | 7,3 | 32,149° |
| `ca-ab-hgdg-camion` | Single Unit Truck | 2,60 | 9,10 | 4,15 | 1,20 | 6,10 | — | 1,80 | 12,8 | 31,503° |
| `ca-ab-hgdg-bus-urbano` | City Bus | 2,60 | 12,10 | 3,38 | 2,10 | 7,30 | — | 2,70 | 12,2 | 40,740° |
| `ca-ab-hgdg-bus-articulado` | Articulated Bus | 2,60 | 18,40 | 3,38 | 2,50 | 5,10 + 5,80 | +2,10 | 2,90 | 12,2 | 27,534° |
| `ca-ab-hgdg-bus-interurbano` | Intercity Bus | 2,60 | 12,20 | 4,15 | 1,80 | 7,30 | — | 3,10 | 15,2 | 31,245° |
| `ca-ab-hgdg-semirremolque-wb12` | Semi-Trailer Combination | 2,60 | 15,20 | 4,15 | 1,20 | 4,00 + 7,60 | 0 | 2,40 | 12,2 | 21,364° |
| `ca-ab-hgdg-semirremolque-wb15` | Semi-Trailer Combination | 2,60 | 16,70 | 4,15 | 0,90 | 5,50 + 9,10 | 0 | 1,20 | 13,7 | 26,058° |
| `ca-ab-hgdg-semirremolque-wb17` | Semi-Trailer Combination | 2,60 | 19,50 | 4,15 | 1,00 | 5,50 + 11,50 | 0 | 1,50 | 14,6 | 24,224° |
| `ca-ab-hgdg-semirremolque-wb21` | Semi-Trailer Comb. | 2,60 | 25,00 | 4,15 | 1,90 | 6,20 + 12,50 | 0 | 4,40 | 15,0 | 26,642° |
| `ca-ab-hgdg-bitren-wb23` | Double Trailer Comb. | 2,60 | 25,00 | 4,15 | 0,70 | 5,30 + 8,00 + 8,00 | 0 y +1,50 | 1,50 | 12,2 | 28,680° |
| `ca-ab-hgdg-doble-wb28` | Rocky Mountain Double | 2,60 | 31,00 | 4,15 / 1,25 | 0,70 | 5,00 + 12,50 + 2,10 + 7,50 | 0, +1,80 y 0 | 1,40 | 16,0 | 19,786° |
| `ca-ab-hgdg-triple-wb33` | Triple Trailer Comb. | 2,60 | 35,00 | 4,15 / 1,25 | 0,70 | 6,10 + 6,50 + 2,10 + 6,50 + 2,10 + 6,50 | 0, +1,50, 0, +1,50 y 0 | 1,50 | 15,5 | 25,224° |
| `ca-ab-hgdg-doble-wb36` | Turnpike Double | 2,60 | 38,00 | 4,15 / 1,25 | 0,70 | 5,10 + 12,50 + 3,70 + 12,50 | 0, +1,80 y 0 | 1,70 | 18,5 | 17,192° |
| `ca-ab-hgdg-tracto-maderero` | Log Haul Truck | 2,60 / 3,20 | 30,50 | 3,82 / 1,76 / 4,80 / 1,61 | 1,00 | 6,15 + 6,90 + 10,48 + 0,00 | 0, −3,73 y 0 | 1,70 | 15,0 | 26,414° |

Medidas en metros. «Entre ejes» va del eje delantero al eje trasero, o al centro de su grupo, y, en cada unidad arrastrada, de su pivote, su enganche o su articulación a su eje equivalente. «Enganches» da dónde va cada uno, desde el eje equivalente de la unidad que tira: por delante (−) o por detrás (+). El voladizo trasero es el de la última unidad. En el camión maderero, los troncos son una unidad, y el remolque de poste, la siguiente: los 10,48 m son la distancia entre los dos soportes. El radio es el mínimo de la Table D.5.

A tope, cada vehículo gira con su radio mínimo. Para usar el medio o el máximo, fije en **Volante** el del centro del eje delantero que le corresponde:

| Vehículo | Radio medio | **Volante** | Radio máximo | **Volante** |
|---|---|---|---|---|
| SU9 | 18,3 | 17,08 | — | — |
| BUS | 16,8 | 15,64 | — | — |
| A-BUS | 16,8 | 15,57 | — | — |
| I-BUS | 19,8 | 18,60 | — | — |
| WB-12 | 18,3 | 17,03 | 22,9 | 21,62 |
| WB-15, WB-17 y WB-23 | 18,3 | 17,06 | 22,9 | 21,64 |
| WB-21 | 18,5 | 17,28 | 24,0 | 22,75 |
| WB-28 | 20,0 | 18,74 | 25,0 | 23,73 |
| WB-33 | 20,0 | 18,77 | 25,0 | 23,74 |
| WB-36 | 21,0 | 19,74 | 25,0 | 23,73 |
| LOG | 25,0 | 23,74 | 50,0 | 48,71 |

### Lo que la biblioteca deriva o supone

- **El radio, en la rueda delantera exterior,** en su borde exterior, puesto en el costado de la carrocería. La nota de la Table D.5 llama a estos radios los del eje de dirección («the radii for the steering axle»), para que no se confundan con los del borde de la calzada. El texto dice, del WB-15 y del WB-12, que los recorre la rueda, y las plantillas de todos ponen sobre ellos el costado del vehículo: la esquina delantera describe el círculo que sale de ahí, a 9 cm o menos. Con el centro del eje sobre el radio, pasaría de 0,8 a 1,3 m más afuera.
- **El WB-28 mide 31 m, y el metro va en su última batalla.** Su planta, de abril de 1995, suma 30,0 m. La Figure D-5b, corregida en agosto de 1999, da 31 m, y no dice dónde va el metro. Tampoco lo dicen las plantillas: son de 1995, y el conjunto que dibujan no es el de la planta, sino otro, de 30,0 m y sin antetrén, con batallas de 5,0, 12,5 y 8,0 m y el segundo pivote 1,7 m detrás del eje central del primer semirremolque. El metro se pone donde el modelo no barre menos que ellas (lado seguro): con una última batalla de 7,50 m, y no de 6,50, llega a su borde interior (abajo). La de la primera caja ya es la máxima de la figura, 12,5 m. La segunda caja mide así 9,50 m, más que los 8,5 impresos. El RMD31 de Columbia Británica, también de 31 m, tiene las mismas batallas.
- **El WB-21 junta los máximos de cada medida.** Las cotas de su planta suman los 25,0 m impresos, y con ellas el semirremolque mide 18,55 m, más que los 16,2 que la Figure D-5b da como máximo a uno solo. Se toman las cotas de la planta. En el WB-23, las dos cajas suman 20,46 m de punta a punta, también más que los 20,0 que la figura da como máximo a las de un tren doble B: el frente de la primera se lee a escala en la planta.
- **El bus articulado tiene la planta al revés.** Redondea las esquinas del extremo de 2,9 m, como si fuera el frente, pero dibuja el eje de ruedas simples, el directriz, en el de 2,5. Las plantillas confirman que el frente es este: la esquina delantera gira en ellas a 13,41 m, y con 2,9 m giraría a 13,67. El fuelle, que la planta dibuja de trazos, se toma de 0,50 m a cada lado de la articulación.
- **El camión maderero lleva cuatro unidades,** como el LG5 de Columbia Británica: el tracto, un semirremolque corto («jeep»), los troncos, que se apoyan en dos soportes giratorios, y el remolque de poste, cuyos ejes apuntan al enganche de una lanza telescópica (`kind = "reach"` en el archivo del vehículo). La guía no acota el soporte del jeep: leído a escala, va 3,73 m delante del centro de sus ejes. La punta de los troncos va 3,1 m delante de ese soporte en la vista lateral, que la acota, y 4,69 en la planta, leída a escala: se toma la mayor. La carga mide 3,20 m de ancho, y las demás unidades, 2,60.
- **Lo que las plantas dibujan sin acotar,** leído a escala: las colas de los tractos y los frentes de los semirremolques, del WB-12 al WB-23, y la lanza de la casa rodante. Donde dos figuras dan dos lecturas, se toma la mayor.
- **Antetrenes** del WB-28, del WB-33 y del WB-36: de un eje, con el pivote de la caja siguiente sobre él. Su cola, de 0,60 m, llega al borde de los neumáticos.
- **Ejes:** los grupos se tratan con uno equivalente, donde los acotan las plantas: en el centro, salvo en el primer semirremolque del WB-23, que va en el segundo de sus tres. Los pares que la guía no acota se dibujan a 1,20 m, como los que acota en el WB-12, el WB-15 y el WB-17, salvo los de la casa rodante y los del maderero, leídos en sus plantas. La segunda caja del WB-28 y las dos últimas del WB-33 llevan dos ejes en la planta, que se toma, y uno solo en la vista lateral de la Figure D-5b.
- **Vías y neumáticos:** la guía no los da. El borde exterior de cada rueda, en el costado, con un neumático de 0,30 m. Las plantas dibujan las ruedas algo por dentro.
- **Alturas:** las de la guía, 4,15 m, en el camión, el bus interurbano, los semirremolques, los dobles y el triple. El automóvil no toma los 1,30 m impresos, los de un sedán bajo, y los dos buses urbanos y la casa rodante no llevan alto en la guía: toman el de un vehículo real (ver [alturas-vehiculos.md](alturas-vehiculos.md)).
- **Articulación y tiempo de tope a tope:** la guía no los da: no se fija la primera, y el segundo son los 6 s de Austroads, como en los demás vehículos de diseño cuya norma no lo da.
- **Esquinas:** vivas (chaflán 0). Las plantas dibujan redondeadas las delanteras, y las plantillas trazan una viva.
- **Dibujos:** el automóvil es una camioneta de media tonelada y doble cabina; los buses urbanos, el New Flyer Xcelsior, con los colores de Calgary Transit y las puertas a la derecha; el interurbano, un autocar de tres ejes; y el camión y los tractos, de capó, como los de allá.

### Cómo se comprueban

- `crates/steerline_engine/tests/published_radius.rs` pone, a giro máximo, el borde exterior de la rueda delantera exterior de cada uno en su radio mínimo, con hasta 1 mm por fuera.
- `crates/steerline_engine/tests/reach.rs` comprueba que el remolque de poste rueda hacia donde apunta, sin resbalar, hacia adelante y en marcha atrás.
- `crates/steerline_engine/tests/hgdg.rs` comprueba el nombre, la clase, que es su fila de la Table D.5, el largo del conjunto, el largo y el voladizo delantero de cada unidad, los anchos, las alturas, los ejes de la vista lateral, los enganches y las ruedas. Y recorre las plantillas como las dibuja la guía, con la rueda delantera exterior sobre su línea: recta, círculo y recta. Se leyeron en su dibujo vectorial, cuyos puntos van de 0,08 en 0,08 m.

En 33 plantillas y sus seis giros, el costado interior del modelo pasa por donde lo dibuja la guía, a 5 mm, o más cerca del centro: barre lo mismo o más (lado seguro). La tabla da la plantilla del radio mínimo de cada vehículo, y en el SU9, la del medio. Cada par es lo dibujado y lo que da el modelo:

| Vehículo | Radio | Esquina delantera | Interior a 90° | Interior a 180° | Lo más que barre de más |
|---|---|---|---|---|---|
| P | 7,3 | 7,84 / 7,76 | 4,55 / 4,42 | 4,46 / 4,36 | 0,13 (7,3 m, 90°) |
| Pt | 7,3 | 7,78 / 7,76 | 2,68 / 2,55 | 1,61 / 1,38 | 0,23 (7,3 m, 180°) |
| SU9 | 18,3 | 18,72 / 18,73 | 14,70 / 14,67 | 14,65 / 14,65 | 0,06 (18,3 m, 30°) |
| BUS | 12,2 | 13,55 / 13,55 | 7,91 / 7,56 | 7,36 / 7,23 | 0,35 (12,2 m, 90°) |
| A-BUS | 12,2 | 13,41 / 13,44 | 7,63 / 7,31 | 6,96 / 6,88 | 0,32 (12,2 m, 90°) |
| I-BUS | 15,2 | 16,15 / 16,14 | 10,95 / 10,89 | 10,78 / 10,74 | 0,07 (15,2 m, 30°) |
| WB-12 | 12,2 | 12,71 / 12,64 | 6,78 / 6,70 | 6,03 / 5,86 | 0,18 (12,2 m, 150°) |
| WB-15 | 13,7 | 14,09 / 14,09 | 7,40 / 7,31 | 6,13 / 6,00 | 0,14 (18,3 m, 180°) |
| WB-17 | 14,6 | 15,03 / 15,01 | 7,26 / 7,17 | 5,26 / 5,07 | 0,19 (14,6 m, 180°) |
| WB-21 | 15,0 | 15,90 / 15,88 | 7,03 / 6,93 | 4,45 / 4,29 | 0,19 (15,0 m, 150°) |
| WB-23 | 12,2 | 12,55 / 12,52 | 4,51 / 4,29 | 1,35 / 1,10 | 0,30 (12,2 m, 150°) |
| WB-28 | 16,0 | 16,27 / 16,23 | 7,18 / 7,09 | 3,75 / 3,72 | 0,10 (16,0 m, 120°) |
| WB-33 | 15,5 | 15,78 / 15,79 | 8,02 / 7,89 | 6,10 / 5,90 | 0,20 (20,0 m, 90°) |
| WB-36 | 18,5 | 18,76 / 18,71 | 8,25 / 8,06 | 3,93 / 3,65 | 0,28 (18,5 m, 180°) |

En metros, del centro del giro. La última columna mira todos los radios y giros del vehículo: dice en cuál barre más por dentro que la plantilla, y cuánto.

Las otras cuatro plantillas quedan a la vista en la prueba, valor por valor (`INNER_UNREACHED`):

- **La del radio mínimo del SU9** rotula 12,80 m y está dibujada con unos 12,5. Rige el radio impreso, que es también el de la Table D.5. Con él, el costado interior del modelo pasa de 0,23 a 0,30 m por fuera del dibujado.
- **Las tres del camión maderero no son las de un solo vehículo.** La guía dice que juntan la peor salida de cola y el peor arrastre de las configuraciones corrientes en la provincia («based on a combination of the worst outswing and offtracking»). La cola es la del vehículo que dibuja, y el modelo la sigue a 5 cm o menos: en el giro de 90° del radio mínimo sale 3,47 m por fuera del costado que llevaba en la recta, como en la plantilla. El borde interior es el de otra configuración, que arrastra más, y por delante la plantilla llega de 0,42 a 0,64 m más lejos que el modelo (`LOG_FRONT_INSIDE`). Para el arrastre de los camiones madereros, use también la plantilla de la guía.

| Lo que falta por dentro al maderero | 30° | 60° | 90° | 120° | 150° | 180° |
|---|---|---|---|---|---|---|
| Radio de 15 m | 0,26 | 0,89 | 1,57 | 2,25 | 2,95 | 3,58 |
| Radio de 25 m | 0,22 | 0,81 | 1,26 | 1,61 | 1,86 | 1,96 |
| Radio de 50 m | 0,15 | 0,50 | 0,60 | 0,62 | 0,62 | 0,62 |

- **El metro del WB-28.** Con la planta de 30,0 m, el modelo se queda hasta 0,63 m por fuera del borde interior de sus plantillas; con el metro en la batalla del tracto, hasta 0,15 m. Con él en la última batalla, llega en los tres radios y en los seis giros, como llega también el conjunto sin antetrén que las plantillas dibujan. Su lugar se eligió con esas plantillas: que el modelo llegue a ellas no lo prueba.
- **El WB-21, el WB-23, el WB-28 y el WB-36 no sostienen el círculo de su radio mínimo:** es el de un giro corto, como el de una intersección.

### Lo que no se agregó

- **El automóvil con remolque de bote (Pb) y el doble recreativo (Rd).** La Table D.5 solo da su radio, 7,3 m. Ninguna figura trae su planta, aunque el texto anuncia la plantilla del primero (p. D-39).
- **Una tabla de fricción lateral.** La del capítulo B trae los mismos valores que la BC MoTI 2019, que ya está (ver [fuentes-friccion-lateral.md](fuentes-friccion-lateral.md)).

## Vehículos de diseño de Ontario, Canadá (MTO)

Recopilado el 2026-12-24. Fuente: Ministry of Transportation de Ontario (MTO). Son dos documentos en vigor y uno retirado, que completa lo que ellos no dan:
- *MTO Design Supplement for TAC Geometric Design Guide (GDG) for Canadian Roads - 2017*, noviembre de 2026, el suplemento de la provincia a la guía nacional: Exhibits 2A a 2C, pp. 2-8 y 2-9, las cotas de largo de tres tractos con semirremolque; apartado 12.11.3.4.3, p. 12-170, que pide el bus B-12; Appendix A «Glossary», pp. A-10 a A-17, desde dónde se mide cada cota; Exhibit 9O, p. 9-26, el ancho de los ramales de giro, y Appendix B, pp. B-4 y B-5, los radios mínimos de las carreteras;
- *Long Combination Vehicles, Best Practices for Design*, septiembre de 2021, la guía de las combinaciones largas, a la que remite el suplemento: Figures A-1 y A-2, p. A-1, y Appendix E, p. 2, las medidas y la plantilla de giro del doble, y apartados 3.2.5, p. 10, el giro del WB-20.5, y 3.3.1, p. 12, el radio con que el doble cabe en un carril;
- *Geometric Design Standards for Ontario Highways*, revisión 94-06, de 1994, el manual que el suplemento reemplazó: Tables E5-1 y E5-2, p. E5-4, Figure E5-1, p. E5-3, y Figures E5-4 a E5-6, pp. E5-8 a E5-10, las plantillas de giro.

Se agregan cinco vehículos, con «(MTO)» en su nombre, la sigla del ministerio:

| Id | Vehículo | Ancho | Largo | Alto | Vol. del. | Entre ejes | Enganches | Vol. tras. | Radio | Ángulo |
|---|---|---|---|---|---|---|---|---|---|---|
| `ca-on-mto-bus` | Single Unit Inter-City Bus | 2,60 | 12,20 | 3,72 | 1,80 | 7,30 | — | 3,10 | 15,0 | 31,734° |
| `ca-on-mto-semirremolque-wb15` | WB-15 Tractor-Semitrailer | 2,60 | 16,80 | 4,10 / 4,12 | 1,00 | 5,50 + 9,10 | 0 | 1,20 | 14,0 | 25,416° |
| `ca-on-mto-semirremolque-wb175` | WB-17.5 Tractor-Semitrailer | 2,60 | 19,50 | 4,10 / 4,12 | 1,00 | 5,50 + 11,50 | 0 | 1,50 | 14,0 | 25,416° |
| `ca-on-mto-semirremolque-wb205` | WB-20.5 Tractor-Semitrailer | 2,60 | 22,30 | 4,10 / 4,12 | 1,00 | 6,20 + 12,50 | 0 | 2,60 | 12,7 | 29,200° |
| `ca-on-mto-doble-lcv` | LCV A-TRAIN | 2,60 | 40,00 | 4,10 / 4,12 / 1,25 | 0,91 | 6,20 + 12,50 + 2,50 + 12,50 | −0,20, +2,80 y 0 | 2,79 | 9,65 | 39,977° |

Medidas en metros. «Entre ejes» va del eje delantero al eje trasero, o al centro de su grupo, y, en cada unidad arrastrada, de su pivote o su enganche a su eje equivalente. «Enganches» da dónde va cada uno, desde el eje equivalente de la unidad que tira: por delante (−) o por detrás (+). El voladizo trasero es el de la última unidad. El radio es el de la rueda delantera exterior en el bus, el WB-15 y el WB-17.5, y el del centro del eje delantero en los otros dos.

### Lo que la biblioteca deriva o supone

- **De dónde sale cada medida.** De los tres tractos con semirremolque, el suplemento da los largos, y el manual retirado, el ancho, 2,6 m. Del bus, el suplemento dice que es el vehículo de diseño de los paraderos de transbordo de los enlaces («bus interfaces») y que gira con 15 m de radio al partir detenido, y sus medidas solo están en el manual. Del doble, todo es de su guía.
- **El radio, en la cara exterior de la rueda delantera exterior,** donde lo definen el glosario del suplemento (p. A-15) y el manual (E.5.4, p. E5-5). El WB-15 y el WB-17.5 toman los 14 m del manual. El suplemento da ese radio solo como ejemplo (9.13.2, p. 9-10), y para el de cada vehículo remite a la guía nacional de la TAC (2.4.3.1, p. 2-7), que es de pago y no se leyó.
- **El WB-20.5 gira con el ángulo que da la guía de 2021, 29,2°.** Ella da el mismo giro dos veces, con ese ángulo y con 12,7 m en el centro del eje delantero, que piden 29,222°. Rige el menor, y ese centro pasa a 12,709 m, 9 mm por fuera. El manual retirado da a este vehículo 14 m en la rueda delantera exterior, que pedirían un ángulo menor, 28,85° (`ON_THE_RETIRED_RADIUS`): rige la guía, que está en vigor.
- **El doble** pone el centro de su eje delantero en los 9,65 m de su guía («centreline turning radius»). Así gira 39,977°, algo menos que los 40,0° de tope que ella imprime.
- **La articulación del doble, 70°.** La guía imprime 70° en la lámina de su plantilla y 90° en otras dos: se toma el menor. A giro máximo, el modelo los pasa en un giro de unos 155°.
- **El WB-20.5 y el doble no sostienen el círculo de su radio.** Es el de un giro corto, como el de una intersección: en uno más largo, el último semirremolque se cerraría hacia el centro. Los otros tres sí sostienen el suyo.
- **El ancho del tracto del doble, 2,60 m,** y no 2,50: la guía da los dos, y con el mayor salen los radios de su plantilla.
- **El frente del semirremolque y la cola del tracto,** que ningún documento acota en los tres tractos con semirremolque, se leen en la planta del manual, a la escala de su largo: 1,11 m delante del pivote y 1,53 m detrás del centro de los ejes motrices. En el WB-20.5, el frente va a 1,10 m, lo que falta para los 16,20 m de un semirremolque de 53 pies.
- **El antetren del doble** mide 1,19 m detrás del centro de sus ejes, y no los 1,138 de la guía, que llegan al borde de unas ruedas más chicas que las de la biblioteca. Va bajo el segundo semirremolque.
- **Ejes:** un eje equivalente en el centro de cada grupo, desde donde mide el glosario del suplemento. Se dibujan a 1,20 m los pares de los tractos con semirremolque, como los acota la plantilla del WB-15 en el manual (Figure E5-4), a 1,80 m los tres del semirremolque del WB-20.5, a 1,60 m los del bus, leídos en la planta del manual, y los del doble, a las cotas de su guía. En el WB-17.5, el último queda 0,10 m detrás de los 17,5 m que imprime el suplemento: con ellos, las ruedas del par se tocarían.
- **Vías y neumáticos:** el borde exterior de cada rueda, en el costado, como lo dibujan las plantas, con un neumático de 0,30 m.
- **Alturas:** ningún documento las da. Los furgones miden 4,12 m, los tractos, 4,10, y el antetren, 1,25, como en Columbia Británica. El bus, 3,72 m, los del Prevost H3-45, un autocar de un piso; los de dos pisos de GO Transit, la red regional, llegan a 3,910 m y son otra clase (ver [alturas-vehiculos.md](alturas-vehiculos.md)).
- **Tiempo de tope a tope:** la guía del doble da 6 s (ver [fuentes-tope-a-tope.md](fuentes-tope-a-tope.md)). Los otros dos documentos no lo dan, y los demás vehículos toman los 6 s de Austroads.
- **Esquinas:** vivas (chaflán 0), como las dibujan las plantas.
- **Dibujos:** los tractos son de capó, con litera, como los que corren allá, y todos los semirremolques, furgones. El bus es un autocar de piso alto con los colores de GO Transit, blanco y verde, y la puerta a la derecha.

### Cómo se comprueban

- `crates/steerline_engine/tests/published_radius.rs` pone, a giro máximo, la cara exterior de la rueda delantera exterior del bus, del WB-15 y del WB-17.5 en su radio, y el centro del eje delantero del doble en el suyo, con hasta 1 mm por fuera, y comprueba el ángulo del WB-20.5.
- `crates/steerline_engine/tests/lock_to_lock.rs` comprueba el tiempo de tope a tope del doble.
- `crates/steerline_engine/tests/mto.rs` comprueba el nombre, la clase, el largo total y el de cada unidad, los anchos, las alturas, los ejes de la vista lateral, los enganches y las ruedas; que solo el WB-20.5 y el doble no sostienen su círculo, y que los radios mínimos del suplemento salen de la tabla de fricción BC MoTI 2019, a 7 m o menos. Y compara los giros con lo que imprimen o dibujan los documentos:
  - **La plantilla del doble** (guía de 2021, Figure A-2). La rueda delantera exterior gira a 10,68 m y la esquina, a 11,23, los dos radios impresos, a 5 mm o menos. En el giro de 90°, el borde interior del último semirremolque pasa 1,50 m más allá del centro de giro, donde ella imprime 1,51.
  - **El carril de un enlace en lazo** (guía de 2021, 3.3.1, p. 12). Ella dice que el doble se mantiene en un carril de 4,75 m con más de 80 m de radio. Con las ruedas interiores sobre el borde, a 80 m, las del modelo toman 4,72 m; a 78, ya no caben.
  - **Los ramales de giro** (suplemento, Exhibit 9O, un carril, «Condition C», la del WB-15 y el WB-17.5). Da el ancho de pavimento que piden las ruedas (p. 9-25). Con las interiores sobre el borde de la calzada, las de los dos caben en los doce anchos, de 15 a 150 m de radio, aun en un círculo completo. El más justo es el del WB-17.5 con 15 m: toman 6,95 de los 7,00 m. La esquina delantera, que ese ancho no cuenta, pasa 0,27 m más afuera.
  - **Las tres plantillas del manual retirado,** en sus giros de 90°, 135° y 180°. El manual no imprime su borde interior: se leyó a escala, a ±0,1 m.

| Vehículo | 90°, plantilla | 90°, modelo | 135°, plantilla | 135°, modelo | 180°, plantilla | 180°, modelo |
|---|---|---|---|---|---|---|
| WB-15 | 7,3 | 7,73 | 6,5 | 6,92 | 6,1 | 6,46 |
| WB-17.5 | 6,2 | 6,53 | 4,7 | 5,15 | 3,6 | 4,16 |
| WB-20.5 | 5,3 | 5,66 | 3,6 | 3,88 | 2,2 | 2,46 |

En metros: lo más cerca del centro de giro que pasa el borde interior.

**Los tres barren por dentro de 0,26 a 0,56 m menos que esas plantillas.** Poco de eso viene de la manera de conducir. Las plantillas llevan la rueda exterior por los 14 m desde la entrada, y el modelo, el centro del eje por su círculo: con la rueda sobre los 14 m, el WB-15 y el WB-17.5 pasarían de 0,03 a 0,08 m más adentro, y el WB-20.5, que a giro máximo gira más cerrado que su plantilla, de 0,06 a 0,17 m más afuera. El resto no se explica: el manual dice que sus plantillas se hicieron primero a mano, con pruebas de campo (p. E5-5). Rigen las cotas, los radios y el ángulo impresos, y la prueba deja a la vista cada diferencia (`OUTSIDE_THE_TEMPLATES`) y lo que viene de la manera de conducir (`NEARER_BY_THE_WHEEL`). El manual no trae la plantilla del bus.

### Lo que no se agregó

- **Los demás vehículos que nombra el suplemento,** como el MSU, el HSU y el I-BUS: no da sus medidas, y remite a la guía de la TAC.
- **Los otros cinco del manual de 1994,** el P, el PT, el SU, el B-18 y el WB-21, retirados. El mismo manual dice (p. E5-1) que sus clases y tipos se basan en los de AASHTO, salvo el WB-17.5, que es del ministerio.
- **La combinación larga en tren B** (B-Train): la guía no da sus ejes, y dice que al girar rinde más o menos lo mismo que la que se agregó (p. 9).
- **Una tabla de fricción lateral.** El suplemento no la imprime. La que da sus radios mínimos, a 7 m o menos, es **BC MoTI 2019**, que Steerline ya trae (ver [fuentes-friccion-lateral.md](fuentes-friccion-lateral.md)).

## Vehículos de diseño de Tanzania (RGDM)

Recopilado el 2026-12-24. Fuente: Ministry of Works de Tanzania, *Road Geometric Design Manual* (RGDM), edición de 2011 (prefacio de mayo de 2012):
- Table 4-1 «Dimensions of Design Vehicle», p. 4.2: la distancia entre ejes, los voladizos y el ancho de sus cinco vehículos, los percentiles 95 del parque;
- Table 4-2 «Minimum turning radii», p. 4.5: el radio mínimo de giro de cuatro clases, a paso de maniobra;
- Figure 4-1 «Turning path for rigid chassis vehicles», p. 4.3, y Figure 4-2 «Turning path for articulated vehicles», p. 4.4: cómo se trazan las plantillas de giro, con el radio de la rueda delantera exterior para cuatro bordillos;
- Figures 7-25 a 7-27, pp. 7.32 y 7.33: la calzada y la isla central de las rotondas de un carril.

El manual toma los vehículos y los radios de un código de la SATCC, la comisión de transportes de África austral (*Code of Practice for the Geometric Design of Trunk Roads*), que no se leyó.

Se agregan los cinco, con «(RGDM)» en su nombre:

| Id | Vehículo | Ancho | Largo | Alto | Vol. del. | Entre ejes | Enganches | Vol. tras. | Radio | Ángulo |
|---|---|---|---|---|---|---|---|---|---|---|
| `tz-rgdm-automovil` | Passenger car (P) | 1,80 | 4,80 | 2,12 | 0,70 | 3,10 | — | 1,00 | 6,8 | 31,034° |
| `tz-rgdm-camion` | Single unit (SU) | 2,50 | 9,10 | 4,30 | 1,20 | 6,10 | — | 1,80 | 10,0 | 42,427° |
| `tz-rgdm-bus` | Single unit bus (BUS) | 2,60 | 12,30 | 4,00 | 2,10 | 7,60 | — | 2,60 | 11,5 | 46,033° |
| `tz-rgdm-camion-remolque` | Single unit + trailer (SU + T) | 2,50 | 19,20 | 4,30 / 1,25 | 1,20 | 6,70 + 2,22 + 6,10 | +1,18 y 0 | 1,80 | 11,0 | 41,874° |
| `tz-rgdm-semirremolque` | Semi-trailer (WB-15) | 2,50 | 17,40 | 4,30 | 0,90 | 6,50 + 9,40 | 0 | 0,60 | 11,0 | 40,449° |

Medidas en metros. «Entre ejes» va del eje delantero al eje trasero y, en cada unidad arrastrada, de su pivote o su enganche a su eje. «Enganches» da dónde va cada uno, desde el eje trasero de la unidad que tira: sobre él (0) o por detrás (+). El voladizo trasero es el de la última unidad.

### Lo que la biblioteca deriva o supone

- **El radio, en la rueda delantera exterior,** en su borde exterior, puesto en el costado de la carrocería. El manual solo dice que es el del costado exterior del vehículo («for the outer side of the vehicle», p. 4.5). Se lee ahí por tres razones:
  - sus propias plantillas miden el radio exterior en la traza de esa rueda (pp. 4.2 a 4.4), y la vía que les dan, entre bordes exteriores, es el ancho del vehículo;
  - el manual de Nigeria (*Highway Manual*, parte 1, volumen I, 2013, pp. 2-11 y 2-12) imprime los mismos cuatro radios con la misma frase, y dice que ese arco lo recorre la rueda delantera exterior; el de Malaui (*Low Volume Roads Manual*, volumen 2, 2020, p. B 3-6), que cita el mismo código de la SATCC, pone los suyos, otros (abajo), en la trayectoria de la rueda exterior;
  - el Land Cruiser 78 de Toyota Tanzania, de casi las mismas cotas que el automóvil, da 6,8 m en el neumático y 7,1 m en la carrocería (folleto de abril de 2025, p. 18 del PDF), y la esquina del modelo pasa a 7,15 m.

  Leídos en la esquina delantera, los ángulos serían mayores, de 2,2° en el automóvil a 11,3° en el bus: se toma el menor (lado seguro).
- **Otros documentos dan otros radios a los mismos vehículos.** El Red Book de Sudáfrica (2000, Table 7.3, p. 5), con las mismas cotas salvo los 6,5 m del tracto, imprime 6,2 m al automóvil, 12,8 al camión, 13,1 al bus, 14,0 al camión con remolque y 13,7 al semirremolque; el manual de Malaui repite los tres primeros y los atribuye al código de la SATCC. Rigen los que imprime el manual tanzano: los cuatro vehículos grandes giran así más cerrado que los de Sudáfrica, y el automóvil, más abierto.
- **El camión con remolque no tiene radio propio** en la Table 4-2. Toma los 11,0 m del «Articulated vehicle (ARCTIC)», porque el manual lo dibuja entre los vehículos articulados, en la Figure 4-2. Su ángulo sale casi igual al del camión solo, 42,427°, y algo menor. No es el lado seguro frente al Red Book: con sus 14,0 m, el ángulo sería de 31,247°. El manual de Nigeria, que trae el mismo conjunto, solo da esos 11,0 m al semirremolque.
- **Los largos** no están en la tabla: son la suma de sus cotas.
- **El enganche del camión con remolque es un supuesto.** La tabla da 3,4 m de las ruedas traseras del camión a las delanteras del remolque, y no dice dónde va el enganche. Se reparten como en el camión con remolque de la N100 noruega: 1,18 m del eje al enganche y 2,22 m de lanza. Queda a 0,35 de esa distancia, algo más adelante que en el conjunto de los mismos cuatro ejes que dibuja el reglamento de dimensiones de la Comunidad de África Oriental (2018, p. 9), a unos 0,39: con el enganche más adelante, el remolque entra más (lado seguro). La caja del remolque empieza 0,81 m delante de su eje delantero, con la misma proporción, y la cola del camión va a 1,80 m de su eje, como en el camión solo. El remolque se modela con dos unidades, como gira: su eje delantero, con la lanza, y la caja sobre él.
- **El semirremolque.** La tabla da una sola distancia entre ejes a cada unidad, que se toma hasta un eje simple, como los dibuja la Figure 4-2. El pivote va sobre el eje trasero del tracto, también como en ella. El frente del semirremolque, 0,91 m delante del pivote, y la cola del tracto, 1,35 m detrás de su eje, son los del WB-12 de AASHTO.
- **Los 6,5 m entre ejes del tracto** pueden ser una errata: la Figure 4-2 y los manuales de Nigeria y de Sudáfrica, con el mismo conjunto, dan 6,1 m. Se toman los de la tabla, con los que barre más (lado seguro).
- **El tracto con semirremolque no sostiene el círculo de su radio.** Es el de un giro corto, como el de una intersección: en uno más largo, el semirremolque se cerraría hacia el centro. Los otros cuatro sí sostienen el suyo.
- **Vías y neumáticos:** el borde exterior de cada rueda, en el costado, con un neumático de 0,30 m.
- **Alturas:** el manual solo da las que usa para la distancia de adelantamiento, 1,3 m el automóvil y 2,6 m los demás, los percentiles 5 del parque (p. 4.2), y no las de los vehículos. El automóvil toma 2,12 m, los del Toyota Land Cruiser 78 sin su parrilla de techo; el bus, 4,00 m, los de un autocar que se ofrece allá, y los otros tres, 4,30 m, que son también el máximo legal de la Comunidad de África Oriental. El eje delantero del remolque toma los 1,25 m de los demás antetrenes (ver [alturas-vehiculos.md](alturas-vehiculos.md)).
- **Articulación y tiempo de tope a tope:** el manual no los da: no se fija la primera, y el segundo son los 6 s de Austroads.
- **Esquinas:** vivas (chaflán 0), como las dibujan sus figuras.
- **Dibujos:** el automóvil es un 4×4 con la forma de la serie 70 de Toyota, porque el manual dice que en el parque del país abundan los 4×4 (p. 4.1). El bus es un autocar de piso alto, en el azul de los buses rápidos de Dar es Salaam (DART), con las dos puertas del Irizar i8 a la izquierda, porque en Tanzania se circula por ese lado. Los camiones y el tracto llevan la forma común de los camiones de diseño de la biblioteca.

### Cómo se comprueban

- `crates/steerline_engine/tests/published_radius.rs` pone, a giro máximo, el borde exterior de la rueda delantera exterior de cada uno en su radio, con hasta 1 mm por fuera.
- `crates/steerline_engine/tests/rgdm.rs` comprueba el nombre, la clase, que es su fila de la tabla, el largo total y las cotas de cada carrocería, los anchos, las alturas, los ejes de la vista lateral, los enganches y las ruedas, y que solo el tracto con semirremolque no sostiene su círculo. Y compara los vehículos con las figuras del manual, en un giro en régimen si no se dice otra cosa:
  - **Plantillas de giro (Figures 4-1 y 4-2).** Con la rueda delantera exterior en el radio que dan a cada bordillo, el costado interior de cuatro de los cinco va por dentro de la rueda trasera interior de la figura: barren lo mismo o más. **El camión con remolque barre de 0,63 a 1,52 m menos.** Su figura toma el camión y la lanza como una sola pieza rígida de 10,60 m, y en el modelo la lanza gira en el enganche, como en un remolque real. En un giro de 90°, como el de un cruce, los otros cuatro siguen barriendo lo mismo o más, y a él le faltan hasta 1,61 m donde más se acerca al centro, con el bordillo de 15 m, porque el remolque no alcanza a cerrarse del todo. La mayor diferencia está antes, donde la figura pone la rueda en su círculo, a 19,8° del comienzo: 2,10 m. La prueba deja las tres diferencias a la vista (`TRAILER_INNER_UNREACHED`, `TRAILER_INNER_UNREACHED_IN_A_CORNER` y `TRAILER_FARTHEST_OUTSIDE`).
  - **Las plantillas se trazaron con otras distancias entre ejes** en todos menos el camión, y rige la Table 4-1, que es la que define los vehículos. Con las de cada figura, el modelo sigue sus trazas, con hasta 0,12 m por dentro, y hasta 0,26 en el semirremolque. La entrada y la salida de la curva no se comparan: el manual une los dos tramos de la rueda interior con una parábola de la que solo da los extremos (4.2.2, p. 4.2), y el modelo, con el camino que recorre.
  - **Rotondas de un carril (Figures 7-26 y 7-27),** que el manual diseña para un vehículo articulado (p. 7.31). Con la esquina delantera en el borde de la calzada, los cinco caben. En las normales, el costado interior del tracto con semirremolque pasa de 0,22 a 1,16 m por fuera de la isla central. En las chicas, de hasta 10 m de isla, los dos conjuntos se comprueban con la isla interior, porque el manual deja que los vehículos largos pisen con sus ruedas traseras la franja montable que la rodea (p. 7.33): el del semirremolque pasa de 0,35 a 1,21 m por fuera de ella. Los otros tres no pisan la franja: el del bus pasa de 0,50 a 0,75 m por fuera de la isla entera.
  - **Ancho mínimo de la calzada anular (Figure 7-25),** de 30 a 60 m de diámetro. El camión y el bus barren el de su curva o menos, con 1 cm de más en el bus a 50 y a 60 m, menos que el error de lectura. **El tracto con semirremolque necesita de 0,33 a 1,06 m más** que el de la curva «Articulated truck». En su primer diámetro, 25 m, el gráfico da 7,5 m de calzada al bus y 10,5 m al articulado, pero los de la tabla no caben: a giro máximo, la esquina del bus pasa a 12,98 m del centro, y el semirremolque no sostiene un círculo tan chico. El gráfico es de la administración noruega de carreteras, y el manual no da las medidas de sus vehículos. La prueba lo deja a la vista (`FREE_WIDTH` y `BUS_PAST_THE_SMALLEST`).

La tabla da, en régimen, cuánto pasa el costado interior de cada vehículo por fuera (+) o por dentro (−) de la rueda trasera interior de su plantilla, por el radio del bordillo:

| Vehículo | Entre ejes, Table 4-1 | Entre ejes, figura | 15 m | 20 m | 30 m | 45 m |
|---|---|---|---|---|---|---|
| Passenger car (P) | 3,1 | 2,85 | −0,11 | −0,06 | −0,09 | −0,05 |
| Single unit (SU) | 6,1 | 6,10 | −0,07 | −0,07 | −0,05 | −0,08 |
| Single unit bus (BUS) | 7,6 | 6,00 | −0,68 | −0,56 | −0,41 | −0,24 |
| Single unit + trailer (SU + T) | 6,7 + 3,4 + 6,1 | 10,60 + 6,10 | **+1,52** | **+1,20** | **+0,86** | **+0,63** |
| Semi-trailer (WB-15) | 6,5 + 9,4 | 6,10 + 9,15 | −0,54 | −0,34 | −0,25 | −0,15 |

### Lo que no se agregó

- **El bus articulado de la Figure 4-2,** con 5,49 y 7,32 m entre ejes y 2,6 m de ancho: no está en la Table 4-1, y el manual no da sus voladizos.
- **El manual de caminos de bajo tránsito del ministerio,** el *Low Volume Roads Manual* (2016), no trae una tabla de vehículos de diseño en lo que se leyó de él, de la p. 9-6 en adelante: solo dice que el vehículo típico de esos caminos mide unos 13 m (p. 9-15).

## Vehículos de diseño de Zambia (RDA)

Recopilado el 2026-12-24. Fuente: Ministry of Housing and Infrastructure Development y Road Development Agency (RDA), la agencia de carreteras de Zambia, *Low Volume Roads Manual*, volumen 2, *Geometric Design and Road Safety*, noviembre de 2019, el manual de los caminos y las calles de poco tránsito:
- Table 3-1 «Design vehicle characteristics», p. A 3-3, de los caminos rurales: el alto, el ancho, el largo, los voladizos, la batalla y el radio mínimo de giro de cuatro vehículos, del DV1 al DV4;
- Table 3-1 «Dimensions of Design Vehicles (m)» y Table 3-2 «Minimum Turning Circle Radii at Crawl Speed (m)», p. B 3-6, de las calles: la batalla, los voladizos y el ancho de tres, y los radios de su rueda exterior y de la interior;
- Figure 3-4 «Turning template for single unit truck (SU)», p. B 3-7: el giro de 180° del camión de las calles, con cuatro radios;
- glosario, p. vii: dónde se mide el radio mínimo de giro, en «the outside of the outer front tyre».

El manual no lleva código, y se nombra por las siglas de la agencia. No trae vehículos articulados: remite a otros manuales en los caminos primarios y secundarios (p. A 3-3) y, en las calles, si los vehículos mayores pasan del 10 % del tránsito (p. B 3-6). El automóvil y el bus salen en las dos partes con las mismas cotas, así que de sus siete vehículos se agregan cinco, con «(RDA)» en su nombre:

| Id | Vehículo | Ancho | Largo | Alto | Vol. del. | Entre ejes | Enganches | Vol. tras. | Radio | Ángulo |
|---|---|---|---|---|---|---|---|---|---|---|
| `zm-rda-automovil` | Passenger car | 1,80 | 5,00 | 1,95 | 0,90 | 3,10 | — | 1,00 | 6,8 | 31,034° |
| `zm-rda-utilitario` | 4x4 Utility | 2,10 | 5,80 | 2,33 | 0,90 | 3,40 | — | 1,50 | 7,3 | 32,149° |
| `zm-rda-camion-11` | Single unit truck | 2,60 | 11,00 | 4,30 | 1,50 | 6,50 | — | 3,00 | 12,8 | 33,753° |
| `zm-rda-camion-9` | Single unit truck (SU) | 2,50 | 9,10 | 4,30 | 1,20 | 6,10 | — | 1,80 | 11,58 | 31,787° |
| `zm-rda-bus` | Single unit bus | 2,60 | 12,30 | 4,30 | 2,10 | 7,60 | — | 2,60 | 13,1 | 39,045° |

Medidas en metros. «Entre ejes» va del eje delantero al trasero. El radio es el de la cara exterior de la rueda delantera exterior, y en el camión SU, el del centro de su eje delantero.

Las cotas del 4×4 (DV2), del camión rural (DV3) y del bus son las mismas que en Kenia (RDM 1.3), y los dos primeros giran también igual. Las del camión SU y las del bus son también las de Sudáfrica (Red Book 2000): el bus gira igual que el de allá, y el camión, 0,41° más, porque esa guía no trae plantillas de giro y sus 12,8 m se leen en la rueda durante todo el giro (véase abajo). El 4×4 y el camión SU son, además, casi el P y el SU-9 de AASHTO, que la biblioteca también trae: sus cotas difieren hasta 5 y 6 cm.

### Lo que la biblioteca deriva o supone

- **El radio, en la rueda delantera exterior,** en su borde exterior, puesto en el costado de la carrocería: ahí lo mide el glosario, y la Table 3-2 rotula «Outer Wheel Path».
- **El camión SU, en el centro de su eje delantero.** Su plantilla da cuatro radios de un mismo giro, y el del centro del eje, 11,58 m («CTR»), reproduce los otros tres a 3 cm o menos. Es una excepción a la regla de la biblioteca, que toma el ángulo menor: con la rueda en los 12,8 m de la Table 3-2 durante todo el giro serían 31,376°, y no 31,787°, y su costado interior pasaría 0,13 m por fuera del que imprime la plantilla.
- **El radio del automóvil:** el manual le da dos, 6,8 m en los caminos rurales y 6,2 m en las calles. Rige el mayor, el del ángulo menor.
- **El largo del automóvil.** Su fila rural suma 4,80 m, y el largo impreso es 5,0. Se toma el impreso, y los 0,20 m que faltan van en el voladizo delantero, donde abren el barrido más que en la cola. El manual no dice dónde van.
- **El radio del bus:** también tiene dos, 13,1 m en las calles y 12,8 m en los caminos rurales, y rige el mayor. La Table 3-2 le da además 7,8 m a la rueda interior. En un giro en régimen, con las ruedas a ras del costado, los 13,1 y los 7,8 m no salen de un mismo ángulo. Saldrían de uno mayor, 40,096°, si los 13,1 m fueran los de la rueda al empezar el giro, como en la plantilla del camión SU. El manual no da al bus el radio del centro del eje, y se toma el ángulo menor, 39,045°.
- **El largo del bus.** Su fila rural suma 12,30 m, y el largo impreso es 12,1. La de las calles repite las tres cotas: se toma la suma, la mayor.
- **Vías y neumáticos:** el borde exterior de cada rueda, en el costado, como las dibuja la plantilla del camión SU, con un neumático de 0,30 m.
- **Alturas:** los 4,3 m de la tabla en el camión rural y en el bus, y los mismos en el camión SU, al que el manual no da alto. El automóvil y el 4×4 toman 1,95 y 2,33 m, los de dos Toyota Land Cruiser que se venden allá, y no los 1,2 y 1,3 m impresos (ver [alturas-vehiculos.md](alturas-vehiculos.md)). Los 1,3 y 2,6 m de la p. B 3-7 son para la distancia de visibilidad.
- **Tiempo de tope a tope:** el manual no lo da: son los 6 s de Austroads, como en los demás vehículos de diseño cuya norma no lo da.
- **Esquinas:** vivas (chaflán 0), como las dibuja la plantilla.
- **Dibujos:** el automóvil lleva la forma del Toyota Land Cruiser de la biblioteca; el 4×4, la de la serie 70 de la misma marca, con su parrilla de techo; los camiones, la común de los camiones de diseño de la biblioteca, y el bus, la de un autocar de piso alto, blanco, con la cinta naranja que la agencia de tránsito (RTSA) pide a los vehículos de servicio público de la provincia de Lusaka, salvo a los autocares de lujo, y con la puerta a la izquierda, porque en Zambia se circula por ese lado.

### Cómo se comprueban

- `crates/steerline_engine/tests/published_radius.rs` pone, a giro máximo, el borde exterior de la rueda delantera exterior de cada uno en su radio, y en el camión SU, el centro de su eje delantero en el suyo, con hasta 1 mm por fuera.
- `crates/steerline_engine/tests/rda.rs` comprueba el nombre, la clase, que es su fila de la tabla, el largo, el ancho, la batalla, los voladizos, las alturas, los ejes de la vista lateral y las ruedas. Y compara el giro de tres de ellos con los demás radios del manual, el de 180° con el centro del eje delantero en su círculo:

| Vehículo y giro | Rueda exterior, impresa | Modelo | Esquina, impresa | Modelo | Interior, impreso | Modelo |
|---|---|---|---|---|---|---|
| Camión SU, giro de 180° | 12,80 | de 12,83 a 12,66 | 13,26 | 13,28 | 8,64 | 8,61 |
| Bus, en régimen | 13,1 y 12,8 | 13,10 | 14,1 | 14,42 | 7,8 | 8,07 |
| Bus, giro de 180° | 13,1 y 12,8 | de 13,36 a 13,11 | 14,1 | 14,41 | 7,8 | 8,15 |
| Automóvil, en régimen | 6,8 y 6,2 | 6,80 | 6,7 | 7,25 | 4,4 | 4,25 |

En metros. La esquina impresa del bus y del automóvil es la suma de la Table 3-2 y de su nota, que pide dejar 1,0 y 0,5 m más por el voladizo delantero.

- **El costado interior del bus pasa 0,27 m por fuera de los 7,8 m impresos** en un giro sostenido, y 0,35 m en el de 180°, que termina antes de llegar a él (`BUS_INNER_UNREACHED` y `BUS_INNER_UNREACHED_IN_180`). Por fuera, su esquina pasa 0,32 m más allá de los 14,1 (`BUS_CORNER_OUTSIDE`). El ancho que barre, 6,35 m en régimen y 6,26 en el de 180°, es 0,05 m mayor y 0,04 m menor que los 6,30 que salen de la tabla (`BUS_NARROWER_IN_180`).
- **La rueda delantera del camión SU** entra al giro a 12,83 m y en régimen pasa a 12,66, 0,14 m por dentro de los 12,8 impresos (`SU_WHEEL_INSIDE`). La plantilla la dibuja también así: leída con el CTR como escala, va de 12,78 m al comienzo a 12,63 a mitad del giro, y a 12,49 al final. El dibujo no es exacto: leído así, la esquina llega a 13,37 m, y el interior, a 8,51, y no a los 13,26 y 8,64 que rotula. Por eso el modelo se compara con las cifras.
- **El automóvil** gira más abierto que el de las calles, porque toma el radio de los caminos rurales, y aun así su costado interior pasa 0,15 m por dentro de los 4,4 m impresos (`CAR_INNER_INSIDE`).
- **Sobreancho de las curvas de un carril (Table 6-9, p. A 6-11).** Los 1,5, 1,0, 0,75 y 0,5 m que el manual pide a 20, 30, 40 y 60 m de radio son, a 2,5 cm o menos, lo que el eje trasero del bus entra respecto del delantero. El manual no dice con qué vehículo los calculó.
- **Los cinco caben en el ramal de giro, en la rotonda y en la curva más cerrada del manual.** En el ramal, de 25 m de radio interior y unos 6,0 m de ancho (p. B 8-14), el bus barre 4,25 m; en la rotonda de un carril, de 40 m de diámetro y con una isla de 25 m (p. B 8-11), 5,11 de sus 7,5 m. Y todos giran con el centro del eje delantero a menos de 13 m, el menor radio que el manual admite en el eje de un camino para que pasen (p. A 6-14): el que más pide es el bus, 12,06 m. El camión SU no cabe, en cambio, en el círculo que el manual pide para un recolector de basura (abajo).

Del 4×4 y del camión rural, el manual solo da el radio de la rueda.

### Lo que no se agregó

- **El recolector de basura de la p. C 5-4.** En los puntos de recolección, el manual pide lugar para un círculo de giro de al menos 18,5 m entre bordillos, o de 21,1 m entre límites, sin dar las medidas del vehículo. El camión SU, que en las calles residenciales representa a los recolectores (p. B 3-6), no cabe en él: en régimen necesita 25,3 m entre bordillos y 26,6 m entre límites.

## Vehículos de diseño de Nigeria (FMW)

Recopilado el 2026-12-24. Fuente: Federal Ministry of Works de Nigeria, *Highway Manual*, parte 1 (*Design*), volumen I, *Geometric Design*, 2013:
- Table 3 «Dimensions of Design Vehicles», p. 2-11: la batalla, los voladizos y el ancho de sus cinco vehículos;
- Table 4 «Minimum Turning Radii», p. 2-11: el radio mínimo de giro de cuatro de ellos;
- apartado 2.2.2, pp. 2-10 a 2-12: el largo del WB-15, los dos altos que imprime el manual y qué rueda recorre el arco del radio;
- Table 30, p. 4-15 (la página no trae su título), Table 16, p. 3-27, apartado 5.9.6, p. 5-33, y apartado 4.1.5, pp. 4-13 y 4-14: los anchos de calzada y los radios de las esquinas con que se comparan.

El manual no lleva código, y se nombra por las siglas de su editor. Se agregan los cuatro vehículos que tienen radio, con «(FMW)» en su nombre:

| Id | Vehículo | Ancho | Largo | Alto | Vol. del. | Entre ejes | Enganches | Vol. tras. | Radio | Ángulo |
|---|---|---|---|---|---|---|---|---|---|---|
| `ng-fmw-automovil` | Passenger car (P) | 1,80 | 4,80 | 1,99 | 0,70 | 3,10 | — | 1,00 | 6,8 | 31,034° |
| `ng-fmw-camion` | Single Unit (SU) | 2,50 | 9,10 | 4,10 | 1,20 | 6,10 | — | 1,80 | 10,0 | 42,427° |
| `ng-fmw-bus` | Single Unit Bus (BUS) | 2,60 | 12,30 | 3,95 | 2,10 | 7,60 | — | 2,60 | 11,5 | 46,033° |
| `ng-fmw-semirremolque` | Semi-Trailer (WB – 15) | 2,50 | 17,00 | 4,30 | 0,90 | 6,10 + 9,40 | 0 | 0,60 | 11,0 | 37,661° |

Medidas en metros. «Entre ejes» va del eje delantero al eje trasero y, en el semirremolque, de su pivote a su eje. «Enganches» da dónde va el pivote: sobre el eje trasero del tracto (0). El voladizo trasero es el de la última unidad.

El camión tiene el largo, la batalla y los voladizos del SU-9 de AASHTO, en decímetros, y 0,06 m más de ancho. El bus tiene las cotas del de Kenia (RDM 1.3). Los dos giran más cerrado que ellos: con 10,0 m de radio, y no 12,73, y con 11,5 m, y no 12,8. El automóvil, el camión y el bus tienen las cotas y los radios que da a los suyos el manual de Tanzania (RGDM, 2011, Tables 4-1 y 4-2).

### Lo que la biblioteca deriva o supone

- **El radio, en la rueda delantera exterior,** en su borde exterior, puesto en el costado de la carrocería. El manual dice que los radios son los del costado exterior del vehículo («for the outer side of the vehicle», p. 2-11) y que el arco del radio mínimo lo recorre esa rueda («the outer front wheel follows the circular arc», p. 2-12). Ahí se cumplen las dos frases. Las plantillas del manual de Tanzania (*Road Geometric Design Manual*, 2011, p. 4.2 y Figure 4-1, p. 4.3), que imprime los mismos cuatro radios con la misma frase (Table 4-2, p. 4.5), también llevan esa rueda por el arco. En la esquina delantera, los ángulos serían de 2,2 a 11,3° mayores, y se toma el menor (lado seguro). El del bus sería de 57,3°, y el bus rígido real que más gira en la biblioteca llega a 49,3°.
- **Los largos** no están en la tabla: son la suma de sus cotas. El texto da el del WB-15, 17 m (p. 2-10), y la suma lo confirma. Los 12,30 m del bus pasan los 12 que el reglamento de tránsito de 2012 admite a un bus (National Road Traffic Regulations, Regulation 92, p. B 1564): se agrega como lo da la tabla.
- **El tracto con semirremolque.** La tabla da una sola batalla a cada unidad, y el manual trata un grupo de ejes como uno solo en su centro (p. 2-12). Las dos se toman hasta ese eje, y se dibuja uno simple en cada unidad: con 0,60 m de cola, las ruedas de un par centrado ahí asomarían. El pivote, que el manual no acota, va sobre el eje trasero del tracto: ahí empieza la segunda batalla, porque solo así la suma da los 17 m, y ahí lo dibuja el manual de Tanzania en la plantilla de su WB-15 (Figure 4-2, p. 4.4). Algo más adelante, el conjunto barrería algo más. El frente del semirremolque, 0,91 m delante del pivote, y la cola del tracto, 1,35 m detrás de su eje, son los del WB-12 de AASHTO.
- **El tracto con semirremolque no sostiene el círculo de su radio.** Es el de un giro corto, como el de una intersección: en uno más largo, el semirremolque se cierra hacia el centro. En un giro de 180° a tope, con el centro del eje delantero en su círculo, su costado pasa a 1,27 m de su centro, y la articulación llega a 63°. Los otros tres sí sostienen el suyo.
- **Vías y neumáticos:** el borde exterior de cada rueda, en el costado, con un neumático de 0,30 m.
- **Alturas:** el manual no da la de ninguno, solo un percentil 15 de los automóviles, 1,3 m, para la distancia de visibilidad, y el máximo legal, 3,353 m. El automóvil toma 1,99 m, los de un furgón; el camión, 4,10 m, los de uno de las mismas cotas de largo de la guía de Ghana; el tracto con semirremolque, 4,30 m, los de uno con un contenedor alto, y el bus, 3,95 m, los de un autocar que se vende allá, sobre ese máximo legal (ver [alturas-vehiculos.md](alturas-vehiculos.md)).
- **Articulación y tiempo de tope a tope:** el manual no los da: no se fija la primera, y el segundo son los 6 s de Austroads, como en los demás vehículos de diseño cuya norma no lo da.
- **Esquinas:** vivas (chaflán 0). El manual no dibuja sus vehículos: remite a su Figure 4 (p. 2-10), que trata de otra cosa.
- **Dibujos:** el automóvil es un utilitario deportivo, con la forma del Toyota Land Cruiser. El bus es un autocar interurbano de piso alto, con el blanco y el verde de la bandera, y no los colores de una empresa, y con la puerta a la derecha, porque en Nigeria se circula por ese lado. El camión y el tracto, de cabina avanzada, llevan la forma común de los camiones de diseño de la biblioteca.

### Cómo se comprueban

- `crates/steerline_engine/tests/published_radius.rs` pone, a giro máximo, el borde exterior de la rueda delantera exterior de cada uno en su radio, con hasta 1 mm por fuera.
- `crates/steerline_engine/tests/fmw.rs` comprueba el nombre, la clase, que es su fila de la Table 3, el largo total y el de cada carrocería, los anchos, las alturas, los ejes de la vista lateral, el pivote y las ruedas, y que solo el tracto con semirremolque no sostiene su círculo.

El manual no trae plantillas de giro. Lo que imprime son anchos de calzada, con holguras que no da aparte, y radios de esquina, y ninguno es para el bus. La misma prueba compara con ellos los otros tres y deja a la vista lo que les sobra (`ROOM_ON_THE_ROADWAYS`, `WIDENING_TO_SPARE`, `ROOM_ON_THE_LOOP` y `RIGHT_TURNS`). Caben en todos, salvo en una errata de la Table 30 y en los sobreanchos más chicos de la Table 16.

**Vías de giro de un carril (Table 30, «Case 1»),** con el costado interior en el borde interior:

| Radio del borde interior | 15 | 22,5 | 30 | 45 | 60 | 90 | 120 | 150 |
|---|---|---|---|---|---|---|---|---|
| Ancho para el SU, impreso | 3,5 | 5,2 | 4,9 | 4,9 | 4,9 | 4,6 | 4,6 | 4,6 |
| Ancho que barre el camión | 3,96 | 3,54 | 3,31 | 3,06 | 2,92 | 2,79 | 2,72 | 2,67 |
| Ancho para el WB-15, impreso | 7,9 | 6,7 | 6,4 | 5,8 | 5,2 | 5,2 | 4,9 | 4,9 |
| Ancho que barre el tracto con semirremolque | 6,21 | 5,19 | 4,60 | 3,95 | 3,60 | 3,25 | 3,06 | 2,95 |

- **Los 3,5 m del SU a 15 m son una errata:** es menos que en la curva siguiente, que es más abierta. El camión barre 0,46 m más. Las demás vías le dejan de 1,59 a 1,98 m, y al tracto con semirremolque, de 1,51 a 1,95 m.
- **La columna del automóvil está en pies,** 13 y 12, aunque la tabla la rotula en metros. Pasada a metros, le deja de 1,70 a 1,94 m.

**Sobreancho en curva (Table 16),** calculado para el WB-15. En una calzada de 7,2 m y a 50 km/h, dos de estos vehículos, uno por carril, ocupan de más en la curva de 0,03 a 0,34 m menos que el sobreancho impreso, con radios de 70 a 500 m. Desde los 600 m, donde la tabla imprime 0,2 m o menos, que el manual permite no contar, ocupan hasta 0,09 m más, salvo a 700 m (`WIDENING_SHORT`).

**Ramal de 50 m de radio (5.9.6).** Con el centro de su eje delantero en ese radio, el tracto con semirremolque barre 3,88 m de los 5,07 que el manual pide para su carril.

**Giros a la derecha (4.1.5).** El manual da el radio de la esquina con que giran los tres: 10 m el automóvil, el mínimo en todos los casos; 17 m el camión, el de las intersecciones menores, y unos 30 m el tracto con semirremolque, entre carriles de 3,65 m. Este último es el del borde interior de la calzada. El manual no dice en qué borde van los otros dos, y se ponen también ahí. En un giro de 90° a tope entre carriles de ese ancho, con el centro del eje delantero en su círculo, los modelos pasan con 0,76, 0,18 y 0,20 m a cada lado. El manual no dice el ángulo del giro ni, en los dos primeros, el ancho de los carriles: son supuestos de esta comparación. Con ellos, el camión cabe desde un borde de 12,7 m, y el tracto con semirremolque, desde uno de 24,0 m.

### Lo que no se agregó

- **El camión con remolque,** «Single Unit + Trailer (SU+T)». La Table 4 no le da radio, y el manual no dice dónde va su enganche. Tampoco imprime la nota del asterisco de su batalla, que sale partida en dos líneas: «6.7+3, 4*+6.1».
- **El WB-12,** que nombran las Tables 29 y 30 y el apartado 4.1.5. El manual no da sus cotas ni su radio. La biblioteca tiene el de AASHTO (`aashto-wb-12`).
- **Una tabla de fricción lateral.** La del manual es la de AASHTO, valor por valor (ver [fuentes-friccion-lateral.md](fuentes-friccion-lateral.md)).

## Vehículos de diseño de Malaui (LVRM)

Recopilado el 2026-12-24. Fuente: Ministry of Transport and Public Works y Roads Authority de Malaui, *Low Volume Roads Manual*, volumen 2, *Geometric Design and Road Safety*, julio de 2020. Es el manual de los caminos y las calles de poco tránsito: los distritales, los comunitarios y los privados, y las calles de menor jerarquía (prólogo, p. i). En la red principal no rige, y remite al código de carreteras troncales de la SATCC, la comisión de transportes de África austral (*Code of Practice for the Geometric Design of Trunk Roads*, 1998; p. A 3-5), que no se leyó. Cada parte numera sus páginas por separado: la A es la de los caminos rurales; la B, la de las calles urbanas, y la C, la de la seguridad vial.
- Table 3-1 «LVR Design vehicle characteristics», p. A 3-3: el alto, el ancho, el largo, los voladizos, la distancia entre ejes y el radio mínimo de giro de sus tres vehículos, el DV1, el DV3 y el DV4;
- Table 3-1 «Dimensions of design vehicles (m)», p. B 3-6: las mismas cotas, sin el alto ni el largo, y con 2,5 m de ancho en el camión;
- Table 3-2 «Minimum turning circle radii at crawl speed (m)», pp. A 3-3 y B 3-6: el radio de la rueda exterior y el de la interior, y una nota con lo que hay que dejar por el voladizo delantero;
- glosario, p. vi: dónde se mide el radio mínimo de giro.

El manual no lleva código, y se nombra por las siglas de su título. Se agregan los tres, con «(LVRM)» en su nombre:

| Id | Vehículo | Ancho | Largo | Alto | Vol. del. | Entre ejes | Enganches | Vol. tras. | Radio | Ángulo |
|---|---|---|---|---|---|---|---|---|---|---|
| `mw-lvrm-automovil` | Passenger car | 1,80 | 5,00 | 2,12 | 0,90 | 3,10 | — | 1,00 | 6,8 | 31,034° |
| `mw-lvrm-camion` | Single unit truck | 2,60 | 9,10 | 4,30 | 1,20 | 6,10 | — | 1,80 | 12,8 | 31,503° |
| `mw-lvrm-bus` | Single unit bus | 2,60 | 12,30 | 4,30 | 2,10 | 7,60 | — | 2,60 | 13,1 | 39,045° |

Medidas en metros. «Entre ejes» va del eje delantero al eje trasero, y el radio es el de la cara exterior de la rueda delantera exterior.

El automóvil y el bus tienen la planta y el ángulo de los de Zambia (`zm-rda-automovil` y `zm-rda-bus`): los dos manuales comparten la mayor parte de su texto. El bus tiene también el mismo alto. El automóvil de Zambia mide 1,95 m, porque allá los 4×4 tienen una fila propia. El camión tiene la planta y el ángulo del CO del DNIT brasileño (`br-dnit-co`).

### Lo que la biblioteca deriva o supone

- **El radio, en la cara exterior de la rueda delantera exterior,** puesta en el costado de la carrocería. El glosario define el radio mínimo de giro como el de «the outside of the outer front tyre». Con los 12,8 m del camión en ese punto, su costado interior pasa a 1 cm del radio que el manual da a la rueda interior.
- **Las dos tablas dan radios distintos** a dos vehículos: 6,8 y 6,2 m al automóvil, y 12,8 y 13,1 m al bus. Rige el mayor, que da el ángulo menor (lado seguro). Con el otro, los ángulos serían de 34,746° y 40,181°.
- **La fila del automóvil no cierra:** suma 4,8 m, y su largo impreso es de 5,0. Los 0,20 m que faltan van en el voladizo delantero, donde abren más el barrido que en la cola. La distancia entre ejes queda en los 3,1 m que dan las dos tablas.
- **El ancho del camión:** la parte A da 2,6 m, y la B, 2,5. Se toma el mayor (lado seguro), aunque pasa de los 2,5 m que la agencia sudafricana C-BRTA da como máximo legal de los vehículos de carga en Malaui (*Malawi Country Profile*, 2016, Table 15, p. 54).
- **Vías y neumáticos:** el borde exterior de cada rueda, en el costado, con un neumático de 0,30 m.
- **Alturas:** la de la tabla, 4,3 m, en el camión y en el bus. El automóvil toma 2,12 m, los del Toyota Land Cruiser 78 que vende allá Toyota Malawi, y no los 1,2 m que imprime la tabla (ver [alturas-vehiculos.md](alturas-vehiculos.md)).
- **Tiempo de tope a tope:** el manual no lo da. Son los 6 s de Austroads, como en los demás vehículos de diseño cuya norma no lo da.
- **Esquinas:** vivas (chaflán 0), como las dibujan las plantillas del manual.
- **Dibujos:** el automóvil lleva la forma de la serie 70 de Toyota, con cuatro puertas y el techo alto. El camión, la del Hino Serie 500 con furgón de la biblioteca, una serie que vende allá el mismo importador. El bus es un autocar de piso alto, en blanco de flota, con la puerta a la izquierda, porque en Malaui se circula por ese lado.

### Cómo se comprueban

- `crates/steerline_engine/tests/published_radius.rs` pone, a giro máximo, el borde exterior de la rueda delantera exterior de cada uno en su radio, con hasta 1 mm por fuera.
- `crates/steerline_engine/tests/lvrm.rs` comprueba el nombre, la clase, que es su fila de la tabla, el largo, los voladizos, la distancia entre ejes, los anchos, las alturas, los ejes de la vista lateral y las ruedas. Y compara cada vehículo, a giro máximo, con su fila de la Table 3-2, en un giro sostenido y en uno de 180°, con el centro del eje delantero en su círculo:

| A giro máximo | Rueda exterior, impreso | Modelo | Rueda interior, impreso | Costado interior, giro sostenido | Costado interior, 180° | Esquina, impreso | Modelo |
|---|---|---|---|---|---|---|---|
| Automóvil | 6,2 | 6,80 | 4,4 | 4,25 | 4,26 | 6,7 | 7,25 |
| Camión | 12,8 | 12,80 | 8,64 | 8,65 | 8,67 | 13,3 | 13,41 |
| Bus | 13,1 | 13,10 | 7,8 | 8,07 | 8,15 | 14,1 | 14,42 |

En metros. La esquina es la delantera exterior de la carrocería. Su radio impreso es la suma del de la rueda exterior y de lo que la nota de la tabla pide dejar por el voladizo delantero: 0,5 m en el automóvil y en el camión, y 1,0 m en el bus.

- **El costado interior del bus pasa 0,27 m por fuera de los 7,8 m impresos** en un giro sostenido, y 0,35 m en uno de 180°, que termina antes de llegar a él (`BUS_INNER_UNREACHED` y `BUS_INNER_UNREACHED_IN_180`). En uno de 90°, para el que el manual no da radio, no baja de 8,56 m (`BUS_INNER_IN_90`). Con las ruedas a ras del costado, los dos radios de su fila no salen de un mismo ángulo, y rige el menor. Entre las cifras impresas quedan 14,1 − 7,8 = 6,3 m: el bus barre 6,35 m en el giro sostenido, y 6,26, 4 cm menos, en el de 180° (`BUS_SWEPT`). Con los 12,8 m de la otra tabla, el costado pasaría a 7,70 m, y la esquina, a 14,15.
- **La esquina pasa por fuera del espacio que da la nota** en los tres (`BEYOND_THE_CLEAR_SPACE`): 0,55 m en el automóvil, que gira 0,60 m más afuera que la rueda de esa tabla, y 0,11 y 0,32 m en el camión y en el bus, cuyos voladizos piden más que los 0,5 y los 1,0 m.
- **El sobreancho de las curvas.** En un camino de un carril, la Table 6-9 (p. A 6-11) da 1,5, 1,0, 0,75 y 0,5 m en curvas de 20, 30, 40 y 60 m de radio. Es lo que el eje trasero del bus se corre hacia dentro con el centro del delantero en ese radio, a unos 2 cm o menos. El manual no dice cómo lo calculó.
- **Las curvas cerradas.** El manual pide al menos 13 m de radio en el eje del camino para que pasen sus vehículos de diseño (6.4.5, p. A 6-13). Los tres pasan: a giro máximo, el centro de su eje delantero gira a 6,01, 11,67 y 12,06 m.
- **La vía de giro para un bus** (8.4.3, p. B 8-14), de 25 m de radio interior y unos 6,0 m de ancho: el bus barre en ella 4,25 m.

**Una cifra del manual no es la de su camión.** Para dar la vuelta en un sitio de recolección de basura pide un círculo de al menos 18,5 m de diámetro entre bordillos (p. C 5-4). El camión de diseño, con el que representa a los de la basura (p. B 3-6), necesita 25,6 m con los 12,8 m de radio de sus tablas.

### Lo que no se agregó

- **Los dos vehículos de las plantillas de giro** (Figures 3-1 y 3-2, p. A 3-4). El manual los presenta como su automóvil y su camión, pero no son los de sus tablas: son el P y el SU de AASHTO, de 2,13 y 2,44 m de ancho. La biblioteca ya los tiene, como `aashto-p` y `aashto-su-9`, y dan los radios de las plantillas a 2 cm o menos.
- **Vehículos mayores.** El manual no da ninguno. Si pasan del 10 % del tránsito, remite a otros manuales (pp. A 3-3 y B 3-6).

## Vehículos de diseño de Laos (RDM)

Recopilado el 2026-12-24. Fuente: Ministry of Public Works and Transport de Laos, Department of Roads, *Road Design Manual* (RDM), edición final, agosto de 2018:
- Table 3.2.3 «Design Vehicle Dimentions», p. 3-7: el largo, el ancho, el alto, los voladizos, la distancia entre ejes y el radio mínimo de giro de sus seis vehículos;
- lámina «Design Vehicles», p. 3-8: la planta acotada de los seis;
- láminas «Minimum Vehicle Turning Radius and Turning Path», pp. 3-9 a 3-11: el giro de 180° de cada uno, salvo el del bus, con tres radios: el de la rueda delantera exterior («Turning Radius»), el de la esquina delantera («max») y el de la rueda trasera interior («min»).

**La edición.** El manual salió en 1981, se revisó en 1994 y en 1996, y se actualizó en 2018 (introducción, p. 3). La de 2018 se aprobó en agosto de ese año (Asian Development Bank, *Validation Report* PVR-1173, octubre de 2025, párrafo 18, p. 6). En septiembre de 2025, la República de Corea entregó al ministerio una revisión, con su traducción al lao (nota de su Embajada en Laos, 18-09-2025). No se halló su texto, y no se sabe si ya rige: puede traer otros vehículos.

El manual da sus vehículos para usarlos mientras no haya más datos de los que circulan en el país (p. 3-7). Se agregan cuatro, con «(RDM Laos)» en su nombre, para no confundirlos con los de Kenia, cuyo manual lleva las mismas siglas:

| Id | Vehículo | Ancho | Largo | Alto | Vol. del. | Entre ejes | Enganches | Vol. tras. | Radio | Ángulo |
|---|---|---|---|---|---|---|---|---|---|---|
| `la-rdm-camion` | Single unit truck Or bus | 2,60 | 9,10 | 4,10 | 1,20 | 6,10 | — | 1,80 | 12,8 | 31,503° |
| `la-rdm-bus-3-ejes` | Large bus (B12) | 2,60 | 12,20 | 3,70 | 1,80 | 7,85 | — | 2,55 | 12,0 | 45,271° |
| `la-rdm-semirremolque-wb12` | Trailer truck combination (WB12) | 2,60 | 15,20 | 4,10 | 1,20 | 4,00 + 7,60 | 0 | 2,40 | 12,2 | 21,364° |
| `la-rdm-semirremolque-wb15` | Trailer truck combination (WB15) | 2,60 | 16,70 | 4,10 | 0,90 | 5,50 + 9,10 | 0 | 1,20 | 13,7 | 26,058° |

Medidas en metros. «Entre ejes» va del eje delantero al eje trasero, o al centro de su par, y, en el semirremolque, de su pivote al centro de su par. «Enganches» da dónde va el pivote: 0, sobre el eje trasero del tracto o sobre el centro de su par. El voladizo trasero es el de la última unidad, desde el centro de su par.

### Lo que la biblioteca deriva o supone

- **El radio, en la rueda delantera exterior,** en su cara exterior, puesta en el costado de la carrocería, donde la dibujan las plantas. Las láminas lo llevan a la trayectoria «Path of Left Front Wheel».
- **El bus no tiene lámina de giro, y su radio puede ser una errata.** La tabla da 12,0 m, en la misma columna que los demás, y se lee igual. Pero las cotas de su fila son las del BUS-12 de AASHTO de 2004, que gira en 13,73 m. Los 12,0 m coinciden con el radio de otro bus de esa edición, el escolar largo, el S-BUS-12: 12,01 m, con el mismo largo, pero con 6,10 m entre ejes. Las láminas de los dos las reproduce la SIECA (*Manual Centroamericano de Normas para el Diseño Geométrico de Carreteras con enfoque de Gestión de Riesgo y Seguridad Vial*, 3.ª edición, 2011, Figuras A1.5 y A1.9, pp. 399 y 403). Los capítulos del manual no dan con qué comprobarlo. Rige lo impreso, que da 45,3°; con 13,73 m serían 38,2°. **Si es una errata, el bus necesita una curva más abierta que la del modelo:** en el giro de 180°, su esquina pasaría a 14,83 m del centro, y no a 13,24.
- **Los ejes traseros del bus.** La tabla los pone a 7,3 y 8,4 m del delantero, y la planta los dibuja a uno y otro lado de los 7,3 m. Se sigue la tabla, por dos razones:
  - Sus cotas son las del BUS-12 (SIECA, Figura A1.1, p. 394), y la lámina de ese bus pone el segundo eje a 7,32 m del delantero y el tercero, 1,13 m detrás.
  - Con ella, el bus barre 0,45 m más por dentro en un giro sostenido (lado seguro), aunque su ángulo es el mayor de los dos: con los ejes de la planta serían 41,6°. En una sola cosa ocupa menos: al entrar en el giro, su cola sale 0,09 m del costado, y no los 0,17 m de la otra lectura.
- **Los 0,10 m que le faltan al bus.** Las cotas de la tabla suman 12,1 m, y su largo impreso es de 12,2. Van en la cola.
- **Los pivotes y los frentes de los semirremolques,** que el manual no da, van donde los acotan otras láminas:
  - en el WB12, la del WB-12 de AASHTO que reproduce la SIECA (Figura A1.13, p. 407): el pivote, sobre el eje trasero del tracto, y el frente, 0,91 m delante;
  - en el WB15, la lámina 2.02.402G de REDEVU, la de un vehículo de sus mismas cotas: el pivote, sobre el centro del par del tracto, y el frente, 1,30 m delante.
- **Las colas de los tractos:** la línea fina que las plantas dibujan detrás de su eje o de su par trasero, leída a escala: 0,95 m el WB12 y 1,48 m el WB15.
- **Ejes equivalentes:** en el centro de cada par.
- **Vías y neumáticos:** el borde exterior de cada rueda, en el costado, como lo dibujan las plantas, con un neumático de 0,30 m.
- **El ancho,** 2,6 m en los cuatro, pasa del máximo legal de los camiones de Laos, 2,50 m (Decisión n.º 9393/MPWT, de 13-04-2023, artículo 14). Rige el de la norma, el lado seguro.
- **Alturas:** las de la tabla: 3,7 m el bus y 4,1 m los demás, en el camión el extremo superior de su rango (ver [alturas-vehiculos.md](alturas-vehiculos.md)).
- **Articulación y tiempo de tope a tope:** el manual no los da: no se fija la primera, y el segundo son los 6 s de Austroads, como en los demás vehículos de diseño cuya norma no lo da.
- **Esquinas:** vivas (chaflán 0). Las plantas las dibujan redondeadas, sin acotarlas.
- **Dibujos:** el camión toma la forma del CO del DNIT de Brasil, de cabina avanzada con furgón, porque sus plantas tienen las mismas cotas. Los dos tractos son de cabina avanzada, como los que circulan en Laos. El del WB15 lleva una plataforma sobre el bastidor: con 5,50 m entre ejes, la cabina queda lejos del semirremolque. El bus es un autocar de tres ejes con los colores de los buses de la empresa estatal de Vientián, verde y blanco, y la puerta a la derecha, porque en Laos se circula por ese lado.

### Cómo se comprueban

- `crates/steerline_engine/tests/published_radius.rs` pone, a giro máximo, la cara exterior de la rueda delantera exterior de cada uno en su radio, con hasta 1 mm por fuera.
- `crates/steerline_engine/tests/rdm_laos.rs` comprueba el nombre, la clase, que es su fila de la tabla, el largo total y el de cada carrocería, los anchos, las alturas, los ejes de la vista lateral, los pivotes y las ruedas, y que los cuatro sostienen el círculo de su radio. Y hace el giro de 180° de las láminas, a giro máximo:

| Vehículo | Esquina, lámina | Esquina, modelo | Interior, lámina | Interior, modelo | Interior del modelo en un giro sostenido |
|---|---|---|---|---|---|
| SU | 13,4 | 13,41 | 8,7 | 8,67 | 8,65 |
| WB12 | 12,6 | 12,64 | 6,1 | 5,88 | 5,54 |
| WB15 | 14,1 | 14,09 | 6,0 | 6,03 | 5,31 |

Radios desde el centro del giro, en metros. El manual no dice cómo trazó los suyos: en el modelo, el centro del eje delantero pasa de la recta al círculo sin transición. Las láminas dibujan el arco y el vehículo a escalas distintas, así que solo se comparan sus cifras.

- **Las láminas imprimen sus radios al decímetro,** y el modelo queda a menos de 5 cm de ellos, salvo en uno. El costado interior del WB15 pasa 3 cm por fuera de los 6,0 m, y su esquina, 1 cm por dentro de los 14,1: menos que ese redondeo.
- **El WB12 barre por dentro 0,22 m más que su lámina,** del lado seguro. Los 6,1 m pedirían el pivote 0,27 m detrás del eje trasero del tracto, o un ángulo 0,3° menor: rige el radio de giro, el de la tabla. La prueba deja la diferencia a la vista (`WB12_FARTHER_IN`).
- **En un giro más largo,** los dos conjuntos se cierran más hacia el centro que en el de 180°, como muestra la última columna.
- **El bus,** sin lámina en el manual, se compara con la del BUS-12 de AASHTO. Con el centro de su eje delantero en el radio de esa lámina, 12,44 m, pasa a 8,43 m por dentro y a 14,59 m por fuera, frente a los 8,41 y 14,58 impresos. Con los ejes donde los dibuja la planta del manual pasaría a 8,82 m por dentro (`PLAN_OUTSIDE`). Lo que su cola sale de menos está en `TAIL_SWINGS_LESS`, y lo que su esquina saldría de más con los 13,73 m, en `CORNER_FARTHER_OUT`.

La misma prueba comprueba las dos filas que no se agregaron y la fricción lateral del manual (abajo).

### Lo que no se agregó

- **El automóvil, el P, y el semirremolque largo, el WB19.** Son vehículos de AASHTO que la biblioteca ya tiene, a 5 cm o menos en cada cota de la planta y en el radio de giro. Sirven en su lugar:
  - el `aashto-p` (Automóvil P 5,79 m), que gira en 7,26 m, y no en 7,3: en el giro de 180°, su esquina pasa a 7,79 m, y no a los 7,9 de la lámina (p. 3-9). Mide 1,92 m de alto, y no los 1,3 m que imprime el manual, los de un sedán bajo;
  - el `aashto-wb-19` (Tracto con semirremolque WB-19 21,03 m), que gira en 13,66 m, y no en 13,7. El manual dice que es el mayor vehículo de diseño del país (Table 3.4.9, nota, p. 3-95).
- **Los vehículos de sus tablas de intersecciones.** Las tablas de los bordes de giro (3.4.5 y 3.4.6, pp. 3-83 y 3-84) son de AASHTO de 2011 y nombran, además del P y del WB19, el SU-9, el SU-12 y el WB-12. Son los de AASHTO, `aashto-su-9`, `aashto-su-12` y `aashto-wb-12`, y no los de esta sección: el SU-9 mide 2,44 m de ancho, y el WB-12, 13,87 m de largo.
- **Una tabla de fricción lateral.** La del manual (Table 3.3.9, p. 3-34) es la de AASHTO, valor por valor: en un dibujo de Laos se elige esa norma (ver [fuentes-friccion-lateral.md](fuentes-friccion-lateral.md)).
- **Nada de los apéndices F y G,** las normas de la ASEAN y de la red asiática, que el manual aplica a las carreteras internacionales (pp. 1-4 y 3-68). Los apéndices no se leyeron, pero sí esas normas: el anexo B del *Ministerial Understanding on the Development of the ASEAN Highway Network Project* (1999) y el anexo II del *Intergovernmental Agreement on the Asian Highway Network* (2004). Ninguna da vehículos de diseño. La primera recomienda otra fricción lateral (ver [fuentes-friccion-lateral.md](fuentes-friccion-lateral.md)).

## Vehículos de diseño de Lituania (R 36-01)

Recopilado el 2026-12-24. Fuente: Lietuvos automobilių kelių direkcija, la administración de carreteras de Lituania, hoy Via Lietuva, *Automobilių kelių sankryžos* (intersecciones de carreteras), recomendaciones R 36-01, primera edición, Vilna, 2001:
- anexo F, F.1 lentelė «Svarbesnių transporto priemonių konstrukciniai dydžiai», p. 77: el largo, la distancia entre ejes, los voladizos, el ancho, el alto y el radio exterior de giro de cada vehículo;
- anexo D «Automobilių eismo posūkiuose koridorių šablonai», pp. 67 a 74: las plantillas de siete de ellos, con su vista lateral acotada, su planta y el corredor que ocupan en siete giros, de 36 a 144°;
- anexo E, E.1 lentelė, pp. 75 y 76: el ancho de calzada que piden seis de ellos a la salida de una esquina de 70 a 110°, y el radio exterior de giro de cada uno.

**Rige, según la lista de normas de Via Lietuva,** consultada el 24-12-2026. La trae con sus cambios de 2012 y de 2015, y sin la marca de derogada, «Neteko galios», que sí llevan otras cuatro recomendaciones de la misma lista, entre ellas la R 38-01, de trazado. Su vehículo de diseño para las carreteras es el conjunto de vehículos, «transporto priemonių junginys» (punto 65, p. 21), que en la tabla es el camión con remolque, y sus giros se revisan con las plantillas del anexo D (punto 69, p. 21).

Se agregan los once vehículos de la tabla que traen sus ejes, con «(R 36-01)» en su nombre:

| Id | Vehículo | Ancho | Largo | Alto | Vol. del. | Entre ejes | Enganches | Vol. tras. | Radio | Ángulo |
|---|---|---|---|---|---|---|---|---|---|---|
| `lt-r3601-automovil` | Lengvasis automobilis | 1,75 | 4,70 | 1,94 | 0,90 | 2,70 | — | 1,10 | 5,80 | 36,323° |
| `lt-r3601-furgon` | Krovininiai automobiliai: tiekimo | 2,10 | 6,00 | 2,78 | 0,70 | 3,50 | — | 1,80 | 6,10 | 46,052° |
| `lt-r3601-camion-3-ejes` | Krovininiai automobiliai: sunkieji (25 t, triašiai) | 2,50 | 9,50 | 4,00 | 1,50 | 5,30 | — | 2,70 | 9,60 | 43,802° |
| `lt-r3601-recolector-2-ejes` | Šiukšliavežiai: dviašiai | 2,50 | 7,64 | 4,00 | 1,36 | 3,90 | — | 2,38 | 7,80 | 40,854° |
| `lt-r3601-recolector-3-ejes` | Šiukšliavežiai: triašiai | 2,50 | 9,45 | 4,00 | 1,55 | 4,89 | — | 3,01 | 9,80 | 38,548° |
| `lt-r3601-camion-remolque` | Transporto priemonių junginys | 2,50 | 18,00 | 4,00 / 1,25 | 1,50 | 5,30 + 3,75 + 4,70 | +1,45 y 0 | 1,30 | 12,50 | 29,842° |
| `lt-r3601-semirremolque` | Vilkikas su puspriekabe | 2,50 | 15,39 | 4,00 | 1,28 | 3,80 + 7,06 | −0,52 | 3,77 | 6,65 | 51,327° |
| `lt-r3601-bus-turismo` | Autobusai: turistinis | 2,50 | 12,00 | 4,00 | 2,55 | 6,30 | — | 3,15 | 11,50 | 45,954° |
| `lt-r3601-bus-2-pisos` | Autobusai: dviaukštis | 2,50 | 12,00 | 4,00 | 2,45 | 6,30 | — | 3,25 | 10,20 | 57,640° |
| `lt-r3601-bus-urbano` | Autobusai: standartinis linijos | 2,50 | 11,48 | 3,40 | 2,56 | 5,88 | — | 3,04 | 11,20 | 43,889° |
| `lt-r3601-bus-articulado` | Autobusai: standartinis, dvigubas, su šarnyrine jungtimi | 2,50 | 17,40 | 3,40 | 2,56 | 5,63 + 4,52 | +1,65 | 3,04 | 12,00 | 36,819° |

Medidas en metros. «Entre ejes» va del eje delantero al eje trasero, o al centro de su grupo, y, en cada unidad arrastrada, de su pivote, su articulación o su enganche a su eje equivalente. «Enganches» da dónde va cada uno, desde el eje equivalente de la unidad que tira: por delante (−) o por detrás (+). El voladizo trasero es el de la última unidad.

### Lo que la biblioteca deriva o supone

- **El radio, en la esquina delantera exterior de la carrocería.** La norma no dice qué punto lo recorre, y dice que el corredor lo describen las ruedas (p. 67). Pero sus plantillas dibujan el de la carrocería: el borde exterior nace en la esquina delantera, y en seis de las siete se ve salir la cola al partir. Entre los 30 y los 110° de giro, ese borde es un arco de 0,92 a 1,00 veces el radio impreso, con el largo del vehículo como escala, y de 0,98 a 1,06 con el ancho de la franja recta con que parte el corredor. Con la rueda delantera en ese radio sería mayor en las siete, de 1,05 a 1,13 veces. δ = atan(L / (√(R² − (L + a)²) − w / 2)) (`BODY_ONLY`), con L la distancia entre ejes, a el voladizo delantero y w el ancho.
- **Cuatro vehículos no tienen plantilla,** y se leen igual: el camión de 3 ejes, el tracto con semirremolque, el bus de turismo y el bus de dos pisos. Los radios de la tabla piden al de dos pisos 57,6°, y al tracto, 51,3°, más que los buses y los tractos de fabricante de la biblioteca, que llegan a 49,3 y a 37,6°. Leídos en la rueda, serían 42,9 y 42,1°.
- **Qué radio rige.** Las dos tablas difieren en cuatro vehículos: 5,80 y 5,75 m el automóvil, 11,0 y 11,20 el bus urbano, «< 12,00» y 11,00 el articulado, y «< 10,50», en la fila del camión, y 12,50 el camión con remolque. Se toma el mayor, que da el ángulo menor (lado seguro). El arco de la plantilla del articulado, en cambio, mide unos 11,0 m: con ese radio giraría a 42,7°, y no a 36,8, y en el giro de 144° su banda pasaría de 7,03 a 7,75 m, contra los 6,63 dibujados.
- **Rige la tabla, no las cotas de las plantillas,** que en cinco vehículos son otras: el automóvil, el furgón y el camión con remolque reparten las suyas de otro modo, el bus urbano mide 11,00 m, y no 11,48, y el articulado, 17,26, y no 17,40. La del camión con remolque le da además al camión un solo eje trasero.
- **El tracto no suma su largo:** 1,28 + 3,80 + 0,94 son 6,02 m, y la tabla imprime 6,12. Los 0,10 m que faltan van en su cola, bajo el semirremolque, donde no cambian el giro: en otra parte darían un ángulo mayor. El pivote queda donde lo pone el largo del conjunto, a 4,56 m del frente.
- **El tracto con semirremolque no sostiene el círculo de su radio.** Es el de un giro corto, como el de una intersección: en uno más largo, el semirremolque se cerraría hacia el centro. Los otros diez sí sostienen el suyo.
- **La articulación del bus articulado,** que la norma no acota, se leyó a escala en su plantilla (p. 73): de 1,65 a 1,83 m detrás del segundo eje. Se toma la menor, con la que la unidad trasera se mete más hacia dentro (lado seguro). El fuelle mide de 1,53 a 1,60 m, y las carrocerías terminan a 0,75 m de la articulación.
- **El enganche del remolque,** tampoco acotado, va bajo la cola del camión (p. 74). En la planta, los costados de la lanza, prolongados bajo él, se juntan a 1,45 o a 1,49 m del centro de sus ejes traseros, y en la vista lateral se lee a 2,13 o a 2,27, según se midan las líneas de cota o las ruedas. Se toman 1,45 m, con los que el remolque se mete más hacia dentro (lado seguro), y 3,75 m de lanza hasta el eje delantero del remolque. Ese eje y su lanza son una unidad aparte, como gira el remolque, que termina 0,50 m detrás del eje.
- **Los grupos de ejes,** con un eje equivalente en su centro, hasta donde la lámina del recolector de 3 ejes (p. 71) acota la batalla. Los dos de los camiones se dibujan a 1,33 m, leídos en esa lámina, y los tres del semirremolque, a 1,31 m, un supuesto que no cambia el barrido.
- **Vías y neumáticos:** la norma no los da. El borde exterior de cada rueda va en el costado, con un neumático de 0,30 m.
- **Alturas:** la de la tabla en el camión de 3 ejes, los dos conjuntos y el bus de dos pisos, 4,00 m. Los otros siete toman una mayor que la impresa, la de un vehículo real o, en los dos recolectores, la de su propio dibujo, hasta el máximo legal, 4,00 m (ver [alturas-vehiculos.md](alturas-vehiculos.md)).
- **Articulación y tiempo de tope a tope:** la norma no los da: no se fija la primera, y el segundo son los 6 s de Austroads, como en los demás vehículos de diseño cuya norma no lo da.
- **Esquinas:** vivas (chaflán 0), como las dibujan las plantillas.
- **Dibujos:** el automóvil toma la forma del Toyota Land Cruiser de la biblioteca; el furgón, la del IVECO Daily, con sus guardabarros sobre las ruedas de este; y el bus de dos pisos, la del Marcopolo Paradiso 1800 DD. Los camiones, los dos conjuntos y el bus de turismo llevan la forma común de los vehículos de diseño de la biblioteca, y los dos autocares, la segunda puerta de los europeos, delante del eje motriz. Los recolectores llevan la cabina a los 3,30 m de la tabla y la caja más alta, como en sus láminas, con los colores de los de una empresa de aseo de Vilna. Los dos buses de línea, de piso bajo, llevan el rojo de los de Vilna y las puertas dobles de sus láminas, una delante de cada eje, a la derecha, porque se circula por ese lado: el techo va a 3,00 m, y los equipos, encima, hasta los 3,40 m.

### Cómo se comprueban

- `crates/steerline_engine/tests/published_radius.rs` pone, a giro máximo, la esquina delantera exterior de cada uno en su radio, con hasta 1 mm por fuera.
- `crates/steerline_engine/tests/r3601.rs` comprueba el nombre, la clase, que es su fila de la tabla, el largo total y el de cada unidad, los anchos, las alturas, los ejes de la vista lateral, los enganches y las ruedas, y que solo el tracto con semirremolque no sostiene su círculo. Y compara los siete que tienen plantilla con el corredor de su segunda manera de girar («2 važiavimo būdas»), la más cerrada: muy despacio y girando el volante cada vez más rápido (p. 67). El corredor se leyó a escala, con el largo del vehículo:

| Id | 36° | 54° | 72° | 90° | 108° | 126° | 144° | Carrocería | Cola |
|---|---|---|---|---|---|---|---|---|---|
| `lt-r3601-automovil` | 2,55 / 3,00 | 2,64 / 3,00 | 2,81 / 3,00 | 2,92 / 3,00 | 2,96 / 3,00 | 2,96 / 3,00 | 2,96 / 3,00 | 1,70 / 1,75 | 0,00 / 0,13 |
| `lt-r3601-furgon` | 3,26 / 3,78 | 3,40 / 3,78 | 3,50 / 3,78 | 3,55 / 3,78 | 3,59 / 3,78 | 3,60 / 3,78 | 3,62 / 3,78 | 2,01 / 2,10 | 0,18 / 0,35 |
| `lt-r3601-recolector-2-ejes` | 4,06 / 4,54 | 4,21 / 4,54 | 4,24 / 4,54 | 4,24 / 4,54 | 4,24 / 4,54 | 4,24 / 4,54 | 4,24 / 4,54 | 2,27 / 2,50 | 0,23 / 0,47 |
| `lt-r3601-recolector-3-ejes` | 3,92 / 4,91 | 4,16 / 4,91 | 4,39 / 4,91 | 4,53 / 4,91 | 4,62 / 4,91 | 4,68 / 4,91 | 4,67 / 4,91 | 2,35 / 2,50 | 0,27 / 0,59 |
| `lt-r3601-bus-urbano` | 4,52 / 6,34 | 4,85 / 6,34 | 5,15 / 6,34 | 5,38 / 6,34 | 5,56 / 6,34 | 5,70 / 6,34 | 5,71 / 6,34 | 2,37 / 2,50 | 0,22 / 0,60 |
| `lt-r3601-bus-articulado` | 5,04 / 6,44 | 5,52 / 6,65 | 5,89 / 6,79 | 6,24 / 6,89 | 6,42 / 6,96 | 6,52 / 7,00 | 6,63 / 7,03 | 2,46 / 2,50 | 0,33 / 0,39 |
| `lt-r3601-camion-remolque` | 5,28 / 5,56 | 5,61 / 5,88 | 5,92 / 6,11 | 6,06 / 6,27 | 6,17 / 6,38 | 6,26 / 6,46 | 6,29 / 6,51 | 2,51 / 2,50 | 0,31 / 0,34 |

En metros, la lámina y el modelo. Bajo cada giro va el punto más ancho de la banda: del arco del borde exterior a donde el interior más se acerca a su centro. «Carrocería» es el ancho de la franja recta con que parte el corredor, y el de la tabla, y «Cola», lo que sale la cola de esa franja. El modelo parte con las ruedas ya a tope, y por eso barre más que la lámina al principio del giro.

- **Los siete barren más que su plantilla** en los siete giros, de 0,04 a 1,82 m. El camión con remolque, con el enganche donde lo dibuja la vista lateral, barrería hasta 0,15 m menos que ella (`COUPLING_OF_THE_SIDE_VIEW`). Las láminas dibujan sus carrocerías hasta 0,23 m más angostas que la tabla: con el ancho dibujado, ninguno barre menos que su plantilla por más de 1 cm.
- **La escala.** Las láminas no guardan la misma a lo largo y a lo ancho. Se usa el largo del vehículo porque, desde el giro de 72°, el punto más ancho de la banda cae más cerca de esa dirección que de la otra; con cada una a su escala, las bandas cambian hasta 0,05 m desde los 90°. Con el ancho en las dos, las bandas serían hasta un 10 % mayores, y el automóvil, el furgón y los dos recolectores barrerían menos que ellas, hasta unos 0,15 m.
- **La tabla E.1 no se usa como prueba.** No dice entre qué puntos mide el ancho de salida ni con cuánta holgura; solo da aparte, en algunas esquinas, el del vehículo que va muy despacio. En las más cerradas pide bastante más que lo que ocupan sus propias plantillas, puestas sobre ellas: la del furgón y la del recolector de 2 ejes, las dos que se compararon. Calculada fuera del repositorio, para 90° y con una maniobra supuesta, los modelos necesitan menos que la tabla en 275 de sus 740 casos, hasta 4,9 m en las esquinas más cerradas, y en los demás, hasta 1,2 m más. El camión con remolque necesita menos en 91 de sus 120.

### Lo que no se agregó

- **Las filas de la tabla sin ejes,** que no dicen cómo giran: el coche de niño, la silla de ruedas, la bicicleta, el triciclo, el ciclomotor, la motocicleta, el camión liviano de 4,50 m («transporto»), el carro de bomberos de 9,45 m y el camión de mudanzas de 9,50 m. Tampoco la de las dimensiones máximas («Didžiausi matmenys»), que son límites legales.
- **Una tabla de fricción lateral.** La R 36-01 no la trae (ver [fuentes-friccion-lateral.md](fuentes-friccion-lateral.md)).
- **Lo que no se leyó:** el reglamento técnico de carreteras, KTR 1.01:2008, y el cambio de 2012 de la R 36-01. Del de 2015 se leyó su anexo, una figura de los accesos, que no toca los vehículos.

## Vehículos de diseño de Etiopía (ERA)

Recopilado el 2026-12-24. Fuente: Ethiopian Roads Authority (ERA), la administración de carreteras de Etiopía, *Geometric Design Manual – 2013*, que reemplazó al de 2002 (p. i):
- Table 5-2 «Design Vehicle Characteristics», p. 5-5: el alto, el ancho, el largo, los voladizos, la batalla y el radio mínimo de giro de sus cuatro vehículos, del DV1 al DV4;
- Figures 5-2 y 5-3, pp. 5-6 y 5-7: la planta acotada y el giro del bus (DV3) y del tracto con semirremolque (DV4), con seis salidas, de 30° a 180°. El pie de la segunda la da también para un camión con remolque, sin acotarlo;
- apartado 8.4, p. 8-14, que repite los radios de la tabla, y apartado 8.9, pp. 8-18 y 8-19, sobre las curvas de retorno («Switchback Curves»): los radios mínimos por fuera y por dentro del DV2 al DV4, y la calzada para un solo DV4;
- Table 11-7, p. 11-19: el ancho de los ramales de giro.

El manual no lleva código, y se nombra por las siglas de su editor. Los dos manuales de la misma administración para las carreteras de bajo volumen repiten las cuatro filas (2011, Part D, Table D.4.1, p. D-48, y 2016, Part B, Table B.6.7, p. B-81). Se agregan los cuatro, con «(ERA)» en su nombre:

| Id | Vehículo | Ancho | Largo | Alto | Vol. del. | Entre ejes | Enganches | Vol. tras. | Radio | Ángulo |
|---|---|---|---|---|---|---|---|---|---|---|
| `et-era-utilitario` | 4x4 Utility | 2,10 | 5,80 | 2,33 | 0,90 | 3,40 | — | 1,50 | 7,3 | 32,149° |
| `et-era-camion` | Single unit truck | 2,60 | 11,00 | 4,10 | 1,50 | 6,50 | — | 3,00 | 12,8 | 33,753° |
| `et-era-bus` | Single unit bus | 2,60 | 12,10 | 4,10 | 2,10 | 7,60 | — | 2,40 | 12,8 | 40,181° |
| `et-era-semirremolque` | Truck + semi-trailer | 2,60 | 15,00 | 4,10 | 1,20 | 4,80 + 8,43 | −0,63 | 1,20 | 13,7 | 22,599° |

Medidas en metros. «Entre ejes» va del eje delantero al eje trasero y, en el semirremolque, de su pivote al centro de sus dos ejes. «Enganches» da dónde va el pivote desde el eje trasero del tracto: por delante (−). El voladizo trasero es el de la última unidad.

El 4×4 (DV1) tiene las medidas, el radio y el alto del de Kenia (RDM 1.3), y el camión (DV2), los de su DV4, salvo el alto: 4,1 m, y no 4,3. El DV1 y el bus (DV3) son casi el P y el CITY-BUS de AASHTO: sus cotas difieren en 9 cm a lo más, y su radio, en 12. Se agregan igual, porque quien proyecta en Etiopía los busca entre los de su país.

### Lo que la biblioteca deriva o supone

- **El radio, en la rueda delantera exterior,** en su borde exterior, puesto en el costado de la carrocería: la Figure 5-3 lo traza hasta la trayectoria «OUTER FRONT WHEEL».
- **Rige el radio de la tabla,** 12,8 m en el camión y 13,7 m en el tracto con semirremolque, que el apartado 8.4 repite. El apartado 8.9 los gira con 12,5 m por fuera, y la Figure 5-3, también el tracto: pedirían un ángulo mayor. Para el camión, el apartado remite a una figura que esta edición no trae.
- **El bus lleva las ruedas a ras del costado,** como el de Kenia, cuya figura imprime los mismos tres radios. La Figure 5-2 las dibuja a caballo del costado, sin acotarlas. Con la cara exterior 0,13 m por fuera, los tres radios salen de un mismo ángulo, 40,592°, a 5 cm. No se sigue ese dibujo, porque pide un ángulo mayor y las ruedas de un bus no asoman de su carrocería. A ras del costado, los tres no salen de un mismo ángulo, y rige el menor, el del radio de giro, 40,181°.
- **La fila del tracto con semirremolque no cierra:** suma 16,2 m, y su largo impreso es 15,2. Cuenta dos veces los 1,2 m que separan los dos ejes del semirremolque: sus 8,4 m llegan al último eje, y su voladizo trasero, 1,8 m, sale del penúltimo. Se toman las cotas de la figura, que suman los 15,0 m que ella imprime. Con los 15,2 m de la tabla, la cola iría 0,20 m más atrás y al girar saldría menos de 1 cm más, y el barrido por dentro sería el mismo.
- **El ancho:** la tabla da 2,6 m al tracto con semirremolque, y su figura rotula 2,5. Se toma el mayor.
- **El pivote del semirremolque,** que el manual no acota, va 0,63 m delante del eje trasero del tracto, en el centro del arco con que la figura dibuja el giro del frente del semirremolque. En la de este manual, ese centro se lee 0,59 m delante del eje, a ±0,05 m. La misma figura, más nítida en el manual de Mozambique (*Manual de Dimensionamento Geométrico* de la Administração Nacional de Estradas, 2019, Figura 4-3, p. 43), da 0,62 m, y se toman estos, redondeados hacia el lado que más barre, como en el DV4 de Mozambique y en el DV5 de Kenia: una corrección en uno va a los cinco, con los de Sierra Leona y Sudán del Sur. El frente del semirremolque va donde el arco corta los costados, 0,87 m delante del pivote. La traza interior de la figura pide, con los 2,5 m de ancho que rotula, uno de 0,4 a 0,7 m delante del eje, según la salida.
- **La cola del tracto,** que la figura no acota, va 1,35 m detrás de su eje trasero, como en los de AASHTO.
- **Vías y neumáticos:** el borde exterior de cada rueda, en el costado, con un neumático de 0,30 m.
- **Alturas:** la de la tabla, 4,1 m, en el camión, en el bus y en el tracto con semirremolque, con un solo alto por conjunto. El 4×4 toma 2,33 m, los del Toyota Land Cruiser 78 con su parrilla de techo, y no los 1,3 m que imprime la tabla (ver [alturas-vehiculos.md](alturas-vehiculos.md)).
- **Articulación y tiempo de tope a tope:** el manual no los da: no se fija la primera, y el segundo son los 6 s de Austroads, como en los demás vehículos de diseño cuya norma no lo da.
- **Esquinas:** vivas (chaflán 0), como las dibujan las figuras.
- **Dibujos:** el 4×4 toma la forma de la serie 70 de Toyota. El bus es uno urbano eléctrico, como los de Adís Abeba, con sus colores, verde menta y blanco, y las puertas a la derecha, porque en Etiopía se circula por ese lado. Su techo va a 3,50 m, y el carenado de las baterías completa los 4,1 m de la norma. El camión y el tracto llevan la forma común de los camiones de diseño de la biblioteca.

### Cómo se comprueban

- `crates/steerline_engine/tests/published_radius.rs` pone, a giro máximo, el borde exterior de la rueda delantera exterior de cada uno en su radio, con hasta 1 mm por fuera.
- `crates/steerline_engine/tests/era.rs` comprueba el nombre, la clase, que es su fila de la tabla, el largo total y el de cada carrocería, los anchos, las alturas, que son las de la tabla salvo la del 4×4, los ejes de la vista lateral, el pivote y las ruedas, que los cuatro sostienen el círculo de su radio, y que el tracto con semirremolque mide 0,20 m menos que lo que imprime la tabla (`SHORTER_THAN_ITS_TABLE`). Y los compara con otras cifras del manual:
  - **El tracto con semirremolque, con su figura.** Hace su giro hasta cinco de las seis salidas, con la rueda delantera exterior en el radio desde el inicio. En los 12,5 m de la figura, la esquina pasa a 3 cm o menos de los 13,0 m impresos, y el conjunto barre más que lo dibujado en todas: con el pivote sobre el eje del tracto barrería menos.
  - **A giro máximo, con los 13,7 m de la tabla, barre menos que la figura,** que gira más cerrado: 0,28 m menos en la salida de 180° y hasta 0,40 en la de 150° (`SEMITRAILER_NARROWER`).

| Salida | Interior, figura | Interior, modelo en 12,5 m | Barrido, figura | Barrido, modelo a giro máximo | Diferencia |
|---|---|---|---|---|---|
| 60° | 7,38 | 7,21 | 5,62 | 5,62 | 0 |
| 90° | 6,63 | 6,44 | 6,37 | 6,31 | −0,06 |
| 120° | 6,01 | 5,89 | 6,99 | 6,76 | −0,23 |
| 150° | 5,55 | 5,50 | 7,45 | 7,05 | −0,40 |
| 180° | 5,48 | 5,23 | 7,52 | 7,24 | −0,28 |

En metros. «Interior» es lo más cerca del centro que pasa la rueda trasera interior. La figura no lo imprime: se leyó en el dibujo, a 5 cm, con los 12,5 m de la rueda y los 15,0 m del vehículo como escalas. «Barrido» va de ahí al círculo de la esquina delantera. En la salida de 30° la esquina no llega a ese círculo, y no se compara.

- **El costado interior del bus pasa 0,30 m por fuera de los 7,4 m impresos** en un giro sostenido, y 0,35 m en el de 180° de su figura, que lleva la rueda delantera exterior por su radio desde el inicio y termina antes de llegar a él (`BUS_INNER_UNREACHED` y `BUS_INNER_UNREACHED_IN_180`). La esquina delantera pasa a 14,15 m, frente a los 14,1 impresos.
- **Curvas de retorno (apartado 8.9).** Con la rueda en sus 12,5 m, el costado interior del camión pasa a 8,08 m, que redondean a los 8 impresos, y el del tracto con semirremolque, a 5,23 m, por dentro de sus 6. A giro máximo, con el radio de la tabla, pasan 0,43 y 0,92 m por fuera (`SWITCHBACK_INNER_UNREACHED`). El tracto barre entonces 7,24 m, más que los 7,0 que hay entre los 6 y los 13,0 m impresos.
- **La calzada de una curva de retorno para un solo DV4,** de 6 a 14 m de radio (p. 8-19), sale de superponer la figura del vehículo, que gira más cerrado que la tabla: a giro máximo, la esquina delantera pasa 0,17 m por fuera de su borde (`OVER_THE_SWITCHBACK`). El manual de las carreteras de bajo volumen de 2016 pide más, 13 m en el eje y 8 de ancho (p. B-104), y ahí cabe, con 1,64 m libres por dentro.
- **Ramales de giro (Table 11-7).** Cada vehículo cabe en la calzada de su condición de tránsito (A, el 4×4; B, el camión y el bus; C, el tracto con semirremolque), en los ocho radios de la tabla, con un carril y sin espacio para pasar a un vehículo detenido (caso 1). El que menos espacio deja es el bus, 0,40 m con 15 m de radio interior.

## Vehículos de diseño de Uganda (URDM)

Recopilado el 2026-12-24. Fuente: Ministry of Works and Transport de Uganda, *Road Design Manual*, volumen VI: *Urban Roads* (URDM), julio de 2023, el manual de las vías urbanas, en dos partes:
- parte 1, *Design Manual and Appendices*: Table 2.25 «Dimensions of Design Vehicles», p. 2-80, con el alto, el ancho, el largo, los voladizos, la batalla, el radio mínimo de giro y el radio interior mínimo de sus cinco vehículos, los que manda usar en el trazado (p. 2-81), y Tables 2.16 a 2.20, pp. 2-56 a 2-58, con las medidas de las rotondas y, en el texto, el vehículo que cada clase debe admitir;
- parte 2, *Standard Drawings*: plano PA-05, con las medidas y tres radios de giro del automóvil de los estacionamientos, y planos VT-01 y VT-02, con las vueltas al final de una calle.

Se agregan los seis, con «(URDM)» en su nombre:

| Id | Vehículo | Ancho | Largo | Alto | Vol. del. | Entre ejes | Enganches | Vol. tras. | Radio | Ángulo |
|---|---|---|---|---|---|---|---|---|---|---|
| `ug-urdm-utilitario` | 4X4 Passenger car | 2,10 | 5,80 | 2,33 | 0,90 | 3,40 | — | 1,50 | 7,3 | 32,149° |
| `ug-urdm-camion` | Single unit truck | 2,60 | 9,10 | 4,10 | 1,20 | 6,10 | — | 1,80 | 12,8 | 31,503° |
| `ug-urdm-bus` | Single unit bus | 2,60 | 12,10 | 4,10 | 2,10 | 7,60 | — | 2,40 | 12,8 | 40,181° |
| `ug-urdm-semirremolque-17` | Semitrailer combination large | 2,60 | 16,70 | 4,10 | 0,90 | 6,10 + 9,10 | 0 | 0,60 | 13,7 | 29,083° |
| `ug-urdm-semirremolque-21` | Interstate Semitrailer | 2,60 | 21,00 | 4,10 | 1,20 | 6,10 + 12,80 | 0 | 0,90 | 13,7 | 29,083° |
| `ug-urdm-automovil` | DESIGN VEHICLE | 1,80 | 4,80 | 2,00 | 0,75 | 2,85 | — | 1,20 | 5,85 | 34,104° |

Medidas en metros. «Entre ejes» va del eje delantero al eje trasero y, en el semirremolque, de su pivote a su eje. «Enganches» da dónde va el pivote: sobre el eje trasero del tracto. El voladizo trasero es el de la última unidad.

Algunas filas repiten vehículos que la biblioteca ya trae de otras normas. El DV-1 tiene las cotas y el radio del DV1 de Kenia, y el DV-2, la planta y el radio del CO de Brasil. El DV-3 es el bus DV3 de Etiopía, cota por cota, y el de Kenia con 0,20 m menos de cola. El DV-4 es el WB-15 de AASHTO, el de la lámina chilena de REDEVU (`redevu-tracto-semirremolque`), que lo acota con pares de ejes, y el DV-5, el DV9 de Kenia con 1,00 m menos. Se agregan igual, porque quien proyecta en Uganda los busca entre los de su país.

### Lo que la biblioteca deriva o supone

- **El radio de giro, en la rueda delantera exterior,** en su borde exterior, puesto en el costado de la carrocería. El manual no dice en qué punto del vehículo mide los radios de la Table 2.25. Se lee ahí porque ahí lo miden otras normas en vehículos con las mismas cotas. Kenia, país vecino, y Brasil dan los mismos 7,3 m a uno igual al DV-1, y Brasil, los mismos 12,8 m a uno igual al DV-2. Etiopía dibuja un bus igual al DV-3, con los mismos 12,8 m en esa rueda y 7,4 por dentro, y la lámina chilena del WB-15, igual al DV-4, rotula 13,62 m en ella y 5,87 en la línea interior. Se probaron además tres lecturas, en la rueda, en la esquina delantera y en el centro del eje delantero: la de la rueda es la que más se acerca al radio interior de la tabla en los cuatro primeros. En el DV-5, la del eje queda 4 cm más cerca, pero barrería menos que lo impreso.
- **El bus gira con los 12,8 m de su fila,** y no con los 13,1 que la Table 1.19 (p. 1-86) da a un «Single Unit Bus». Es una excepción a la regla de la biblioteca, que entre dos radios toma el que da el ángulo menor: con 13,1 m en la rueda serían 39,045°, y no 40,181. La Table 1.19 copia los radios de una guía sudafricana (CSIR, *Guidelines for Human Settlement Planning and Design*, 2000, el «Red Book»), cuyo bus tiene 0,20 m más de cola, y el manual manda trazar con la 2.25 (pp. 2-81 y 2-196). Con ese radio, el costado interior pasaría todavía más lejos del que imprime la fila del DV-3. La Table 1.19 tampoco dice dónde mide: los 6,2 m que da al automóvil son los que el plano PA-05 pone en el parachoques, y leídos así, en la esquina delantera, los 13,1 pedirían un ángulo mayor, 45,362°.
- **El automóvil gira con los 5,85 m de la rueda,** que dan un ángulo menor que los 6,20 m del parachoques.
- **Un solo eje detrás en cada unidad de los dos conjuntos.** La tabla da una batalla a cada una («6.1 & 9.1» y «6.1 & 12.8»), sin decir cuántos ejes lleva, y se toma entera hasta un eje simple, con el que barre más que con pares de ejes. La guía de Alberta, en Canadá, dibuja un vehículo con las cotas del DV-4 y pares de ejes separados 1,20 m, en que la batalla llega al último de cada par (*Highway Geometric Design Guide*, figura D-5a, p. D-40). Los centros quedan entonces a 5,50 y a 9,10 m, como en la lámina chilena, y el manual de Kenia dibuja también así el semirremolque de su DV5 (Figure 3.7, p. 28). Leído así, el DV-4 barrería menos que lo impreso.
- **Lo que el manual no acota en los conjuntos:** el pivote, sobre el eje trasero del tracto, como en los de AASHTO; el frente del semirremolque, 0,91 m delante del pivote, y la cola del tracto, 1,35 m detrás de su eje, como en el WB-12 y el WB-20.
- **Vías y neumáticos:** el borde exterior de cada rueda, en el costado, con un neumático de 0,30 m.
- **Alturas:** la de la tabla, 4,1 m, en el camión, el bus y los dos conjuntos, con un solo alto por conjunto, y la del plano, 2,00 m, en el automóvil. El 4×4 toma 2,33 m, los del Toyota Land Cruiser 78 con su parrilla de techo, y no los 1,3 m que imprime la tabla. Un tracto con un contenedor alto puede pasar de los 4,1 impresos, hasta los 4,3 que admite la ley regional (ver [alturas-vehiculos.md](alturas-vehiculos.md)).
- **Articulación y tiempo de tope a tope:** el manual no los da: no se fija la primera, y el segundo son los 6 s de Austroads, como en los demás vehículos de diseño cuya norma no lo da.
- **Esquinas:** vivas (chaflán 0).
- **Dibujos:** el 4×4 toma la forma del de Mozambique, que tiene sus mismas medidas: la de la serie 70 de Toyota, con el neumático de la hoja del Land Cruiser 78 (225/95 R16). El camión toma la del CO de Brasil, que tiene su misma planta. El bus es uno urbano eléctrico, del tipo del Kayoola EVS que se fabrica en Uganda, con los colores del servicio E-Bus Xpress, blanco, gris oscuro y verde lima, y dos puertas a la izquierda, porque allá se circula por ese lado. Su techo va a 3,73 m, y el climatizador completa los 4,1 de la norma. El automóvil es un utilitario deportivo, con la forma del Toyota Land Cruiser: el plano lo dibuja como un sedán, pero le da 2,00 m de alto. Los dos conjuntos llevan la forma común de los tractos de la biblioteca, con una plataforma tras la cabina, por su batalla de 6,10 m.

### Cómo se comprueban

- `crates/steerline_engine/tests/published_radius.rs` pone, a giro máximo, el borde exterior de la rueda delantera exterior de cada uno en su radio, con hasta 1 mm por fuera, y comprueba que la esquina delantera del automóvil no quede por dentro de los 6,20 m del parachoques: pasa a 6,25.
- `crates/steerline_engine/tests/urdm.rs` comprueba el nombre, la clase, que es su fila de la tabla o el rótulo del plano, el largo total y el de cada unidad, los anchos, las alturas, los ejes de la vista lateral, los pivotes y las ruedas. Comprueba también que ninguno es más bajo que lo que imprime la norma, que solo el 4×4 es más alto (`HIGHER_THAN_PRINTED`), que el 4×4, el camión y el bus tienen la planta y el ángulo de los de Kenia, Brasil y Etiopía (`TWINS`), y que con pares de ejes el DV-4 es el de la lámina chilena. Y compara cada vehículo con lo demás que imprime el manual.

**El radio interior,** lo más cerca del centro que pasa el costado interior:

| Vehículo | Impreso | Modelo, giro de 180° | Diferencia | Modelo, giro sostenido |
|---|---|---|---|---|
| 4×4 DV-1 | 4,2 | 4,37 | +0,17 | 4,36 |
| Camión DV-2 | 8,5 | 8,67 | +0,17 | 8,65 |
| Bus DV-3 | 7,4 | 7,79 | +0,39 | 7,70 |
| Tracto con semirremolque DV-4 | 5,8 | 5,71 | −0,09 | 4,82 |
| Tracto con semirremolque DV-5 | 2,9 | 1,89 | −1,01 | — |
| Automóvil del plano PA-05 | 3,10 | 3,32 | +0,22 | 3,31 |

- **En cuatro vehículos pasa por fuera del impreso:** por dentro barren menos que lo que dice la norma (`PRINTED_INNER_UNREACHED`). Sus dos radios no salen de un mismo ángulo con las ruedas dentro del ancho, y rige el de giro, que da el menor. En el 4×4, el camión y el bus, para dar los dos, las ruedas tendrían que asomar 0,08, 0,08 y 0,15 m de cada costado. En el automóvil, el radio interior corresponde a una batalla mayor: con los 3,10 m que le da el «Red Book», la fuente que cita el plano, saldría a 3,16 m.
- **El giro de 180° de esta tabla** lleva el centro del eje delantero por su círculo mínimo desde el comienzo. Con la rueda exterior en su radio desde el comienzo, como en la figura del manual de Etiopía, el costado interior del bus pasa a 7,75 m, 0,35 por fuera: lo mismo que da la prueba del bus de ese país (`IN_THE_TURN_OF_ETHIOPIAS_FIGURE`).
- **En los dos conjuntos pasa por dentro:** barren más que lo que dice la norma (lado seguro).
- **El DV-5 no sostiene el círculo de su radio.** Es el de un giro corto: en uno más largo, el semirremolque se cerraría hacia el centro. El DV-4 sí lo sostiene, y se cierra hasta 4,82 m.
- **Con los 13,1 m de la Table 1.19,** el costado interior del bus pasaría en un giro sostenido a 8,07 m, 0,67 m por fuera de los 7,4 de su fila, y no a 0,30 (`OTHER_BUS_RADIUS`).

**Las rotondas.** El manual no imprime anchos barridos, pero dice qué vehículo debe admitir cada clase. Con la esquina delantera en el círculo inscrito, en un giro sostenido, cada uno ocupa lo que sigue. El ancho disponible es el de la calzada más ancha de la tabla con el delantal más ancho de su isla:

| Rotonda | Círculo inscrito | Ancho disponible | Vehículos | Ocupan |
|---|---|---|---|---|
| Compacta (Table 2.17), la mayor | 30 | 7,0 | camión DV-2 y bus DV-3 | 4,50 y 6,16 |
| De un carril (Table 2.18), la mayor | 45 | 7,4 | DV-4 y DV-5 | 5,90 y 8,45 |
| De dos carriles (Table 2.19), la menor | 55 | 9,1 | DV-4 y DV-5 | 5,20 y 7,08 |
| De zona industrial (Table 2.20), la mayor | 45 | 8,5 | DV-4 y DV-5 | 5,90 y 8,45 |

- **El DV-5 no cabe en las de un carril:** le falta 1,05 m en la mayor. El manual pide que esas y las de dos carriles admitan «a semi-trailer vehicle», sin decir cuál de los dos. En las industriales, que son para los pesados más comunes de la zona, cabe solo desde un círculo inscrito de 44,8 m.
- **El DV-4 cabe en las de un carril desde unos 34 m,** y la clase empieza en 30.
- **Las compactas más chicas piden girar más cerrado que la Table 2.25.** A giro máximo, la esquina delantera del camión necesita un círculo inscrito de 26,8 m, y la del bus, uno de 28,3; la clase empieza en 25. En las minirrotondas (Table 2.16), de 13 a 25 m, el camión no puede dar la vuelta entera, aunque su isla suele ser montable.

**Las vueltas al final de una calle.** En la de los buses (VT-01), de 13 m de radio hasta el borde del asfalto, la rueda delantera exterior del bus pasa a 0,20 m del borde, y su esquina delantera lo sobrepasa en 1,14 m. En la de las zonas comerciales e industriales (VT-02), de 16 m, los cuatro pesados giran con toda la carrocería por dentro.

### Lo que no se agregó

- **Otros vehículos que el manual nombra sin dar sus medidas:** el «12.6m urban bus» de los cruces donde giran más de 12 buses por hora (p. 1-36), el «8.8M SERVICE VEHICLE» del plano VT-01, el «Single unit + trailer» de la Table 1.19, con 14 m de radio, y el camión recolector de la p. 1-79, con 12,5 m de radio, cuya figura imprime sus cifras cortadas.
- **Su tabla de fricción lateral,** la Table 2.32 (p. 2-90): contradice los radios mínimos que ella misma imprime, y con ella Steerline admitiría más velocidad que esos radios. Las cifras están en [fuentes-friccion-lateral.md](fuentes-friccion-lateral.md), en «Lo que falta».
- **El volumen de trazado del mismo manual,** *Volume I: Geometric Design* (enero de 2010), al que este remite, no se halló. Podría decir dónde se miden los radios y cuántos ejes llevan los conjuntos.

## Vehículos de diseño de Sierra Leona (SLRA)

Recopilado el 2026-12-24. Fuente: Sierra Leone Roads Authority (SLRA), la administración de carreteras de Sierra Leona, *Manual for Low Volume Roads*, parte A, *Policy, Geometric Design and Road Safety*, 2019. Es el manual de los caminos de poco tránsito, los de menos de 300 vehículos al día (p. 6), y no rige en las carreteras de mayor volumen:
- Table A.5.2 «Design Vehicle characteristics», p. 43: el alto, el ancho, el largo, los voladizos, la batalla y el radio mínimo de giro de sus cuatro vehículos, cada uno el de un tipo de camino, del F3 al S2;
- apartado 6.5.3, p. 57; Table A.6.10, p. 65, y apartado 6.7.4, p. 67: los apartaderos, el sobreancho de las curvas y las curvas de retorno;
- anexo A.2, pp. 94, 100 y 106: la calzada y el radio mínimo de los caminos F2, F1 y S2 sin pavimentar.

Al pie, la tabla dice de dónde viene: «Modified from ERA Manual for Low Volume Roads. 2016», el manual de los mismos caminos de la Ethiopian Roads Authority. Su Table B.6.7 (parte B, p. B-81) trae las cuatro filas con las mismas cifras.

El manual no lleva código, y se nombra por las siglas de su editor. Se agregan tres de los cuatro, con «(SLRA)» en su nombre:

| Id | Vehículo | Ancho | Largo | Alto | Vol. del. | Entre ejes | Enganches | Vol. tras. | Radio | Ángulo |
|---|---|---|---|---|---|---|---|---|---|---|
| `sl-slra-bus` | Single unit bus | 2,60 | 12,10 | 4,10 | 2,10 | 7,60 | — | 2,40 | 12,8 | 40,181° |
| `sl-slra-camion` | Single unit truck | 2,60 | 11,00 | 4,10 | 1,50 | 6,50 | — | 3,00 | 12,8 | 33,753° |
| `sl-slra-semirremolque` | Truck and semi - trailer | 2,60 | 15,20 | 4,10 | 1,20 | 4,80 + 8,43 | −0,63 | 1,40 | 13,7 | 22,599° |

Medidas en metros. «Entre ejes» va del eje delantero al eje trasero y, en el semirremolque, de su pivote al centro de sus dos ejes. «Enganches» da dónde va el pivote desde el eje trasero del tracto: por delante (−). El voladizo trasero es el de la última unidad.

El bus y el camión tienen las medidas, el radio y el alto de los de Etiopía (`et-era-bus` y `et-era-camion`), y el tracto con semirremolque, los de `et-era-semirremolque`, con 0,20 m más de cola. El bus es, además, casi el CITY-BUS de AASHTO, que mide 9 cm más de largo, pero solo 3,20 m de alto. Se agregan igual, porque quien proyecta en Sierra Leona los busca entre los de su país.

### Lo que la biblioteca deriva o supone

- **El radio, en la rueda delantera exterior,** en su borde exterior, puesto en el costado de la carrocería. El manual no dice en qué punto lo mide. Se lee ahí porque ahí lo traza la norma de la que viene la tabla: el manual etíope de 2016 remite, para los giros, al *Geometric Design Manual* de la misma administración (p. B-80), y la Figure 5-3 de este (2013, p. 5-7) lo lleva hasta la trayectoria «OUTER FRONT WHEEL». Leído en la esquina delantera, los ángulos serían de 0,9 a 7,0° mayores, y en el centro del eje delantero, de 2,1 a 3,8° menores.
- **La batalla del tracto con semirremolque.** La tabla da una sola, 13,2 m, sin repartirla. El manual del que viene la reparte, «4.8+8.4 = 13.2», y la Figure 5-3 reparte los 8,4 m: 7,2 hasta el primer eje del semirremolque y 1,2 entre los dos.
- **La fila del tracto con semirremolque no cierra:** suma 16,2 m, y su largo impreso es 15,2. Cuenta dos veces los 1,2 m que separan los dos ejes del semirremolque, como la etíope: su batalla llega al último, y su voladizo trasero, 1,8 m, sale del penúltimo. Se toma el largo impreso, con el que la cola termina 0,80 m detrás del último eje y 2,00 m detrás del penúltimo. Con los 16,2 m, al girar saldría 3 cm más, y el resto del barrido sería el mismo. El de Etiopía mide 15,00 m, los de la figura de su manual; el de Sierra Leona no trae figura, y manda su tabla.
- **El pivote del semirremolque,** que ninguno de los manuales acota, va donde el de Etiopía: 0,63 m delante del eje trasero del tracto, en el centro del arco con que la Figure 5-3 dibuja el giro del frente del semirremolque, leído a escala. Lo llevan también el DV4 de Mozambique, el DV5 de Kenia y el DV4 de Sudán del Sur: una corrección en uno va a los cinco. Son también los de Etiopía el frente del semirremolque, 0,87 m delante del pivote, y la cola del tracto, 1,35 m detrás de su eje trasero.
- **Vías y neumáticos:** el borde exterior de cada rueda, en el costado, con un neumático de 0,30 m.
- **Alturas:** la de la tabla, 4,1 m, en los tres, con un solo alto para el tracto y su semirremolque (ver [alturas-vehiculos.md](alturas-vehiculos.md)).
- **Articulación y tiempo de tope a tope:** el manual no los da: no se fija la primera, y el segundo son los 6 s de Austroads, como en los demás vehículos de diseño cuya norma no lo da.
- **Esquinas:** vivas (chaflán 0). El manual no dibuja sus vehículos.
- **Dibujos:** el bus es uno urbano, con la forma del de Uganda, que tiene sus mismas medidas. Lleva los colores de los Waka Fine de Freetown, verde, blanco y azul, en franjas, y las puertas a la derecha, porque en Sierra Leona se circula por ese lado. Su techo va a 3,73 m, y el climatizador completa los 4,1 m de la norma. El camión y el tracto llevan la forma común de los camiones de diseño de la biblioteca.

### Cómo se comprueban

- `crates/steerline_engine/tests/published_radius.rs` pone, a giro máximo, el borde exterior de la rueda delantera exterior de cada uno en su radio, con hasta 1 mm por fuera.
- `crates/steerline_engine/tests/slra.rs` comprueba el nombre, la clase, que es su fila de la tabla, el largo total y el de cada carrocería, los voladizos y la batalla impresos, los anchos, las alturas, los ejes de la vista lateral, el pivote y las ruedas. Comprueba también que el tracto con semirremolque mide 1,00 m menos que la suma de su fila (`SHORTER_THAN_ITS_ROW`), y que los tres son los de Etiopía, salvo la cola del semirremolque (`LONGER_THAN_ITS_TWIN`). Lo que separa a aquellos de las figuras de su manual está arriba, en su sección, y vale también para estos.

El manual no imprime trayectorias ni anchos barridos. Lo que da son caminos, y la misma prueba pone en ellos los tres vehículos, en giros sostenidos. En la curva del radio mínimo de su camino sin pavimentar, en terreno montañoso, con el sobreancho de la Table A.6.10 para dos carriles:

| Vehículo | Camino | Calzada | Radio en el eje | Sobreancho | Lo que entra el último eje | Lo que queda entre dos que se cruzan |
|---|---|---|---|---|---|---|
| Bus | F2 | 6,0 | 30 | 1,5 | 0,98 | −0,78 |
| Camión | F1 | 7,0 | 30 | 1,5 | 0,71 | 1,19 |
| Tracto con semirremolque | S2 | 8,0 | 55 | 1,2 | 0,86 | 2,05 |

En metros. «Lo que entra el último eje» es cuánto más cerca del centro pasa que el delantero. De los dos que se cruzan, uno lleva la esquina delantera en el borde de fuera, y el otro, el costado en el de dentro, que ya cuenta el sobreancho.

- **El sobreancho alcanza para lo que el manual lo pide** (pp. 64 y 65). Las ruedas traseras de los tres quedan dentro del camino, y el que va por dentro, con el costado en el borde, no entra con el frente en el carril contrario: al bus le sobran 0,27 m (`SHORT_OF_THE_CENTRE_LINE`).
- **Aun así, dos buses no se pueden cruzar en la curva de 30 m de un camino F2:** les faltan 0,78 m (`BETWEEN_TWO`), porque el que va por fuera ocupa parte del carril de dentro. De esos caminos, el manual dice que, al cruzarse, los vehículos más grandes pueden tener que bajar la velocidad, y que, si son muchos, se use el ancho de los F1 (p. 57): con sus 7,0 m, entre los dos buses quedan 0,21 m.
- **Las curvas de retorno,** de 13 m de radio en el eje, como mínimo, y 8 m de ancho, por lo menos (apartado 6.7.4), los admiten de a uno. Con la esquina delantera en el borde de fuera, en un giro sostenido, al bus le sobran por dentro 2,36 m, al camión, 3,40, y al tracto con semirremolque, 1,64 (`ROOM_IN_THE_HAIRPIN`).
- **Los apartaderos,** de 6,3 m útiles, dejan 1,1 m entre dos vehículos (apartado 6.5.3): son para dos de 2,6 m de ancho, el de los tres.

La misma prueba comprueba el automóvil que no se agregó, contra el P de AASHTO, y los radios mínimos del manual, contra la fricción lateral de Tanzania (abajo).

### Lo que no se agregó

- **El automóvil,** «Passenger car», el de los caminos F3. Es el P de AASHTO, que la biblioteca ya tiene: ninguna cota de su planta difiere en más de 5 cm, ni su radio de giro. Sirve en su lugar el `aashto-p` (Automóvil P 5,79 m), que a giro máximo barre el mismo anillo que la fila de la tabla, a 3 cm. Mide 1,92 m de alto, y no los 1,3 m que imprime el manual, los de un sedán bajo. El manual etíope da esa misma fila a un utilitario 4×4: el de su país es el `et-era-utilitario`, de 2,33 m de alto.
- **Los vehículos de las carreteras de mayor volumen.** El manual remite a otras normas de la misma administración (Table A.1.1, p. 5) y cita una, *Road Design Manual, Part 1: Geometric Design*, un borrador de 2012 (p. 88). No se halló.
- **Una tabla de fricción lateral.** El manual no la da. Sus radios mínimos salen de la RGDM 2011 de Tanzania (ver [fuentes-friccion-lateral.md](fuentes-friccion-lateral.md), en «Lo que falta»).

## Vehículos de diseño de Liberia (MPW)

Recopilado el 2026-12-24. Fuente: Ministry of Public Works (MPW), el ministerio de obras públicas de Liberia, *Manual for Low Volume Roads*, parte A, *Policy, Geometric Design and Road Safety*, 2019. Es el manual de los caminos con menos de 300 vehículos al día (p. ii):
- Table A.5.2 «Design vehicle characteristics», p. 42: el alto, el ancho, el largo, los voladizos, la distancia entre ejes y el radio mínimo de giro de cuatro vehículos, uno por cada categoría de camino, de la Type 1 a la Type 4;
- Table A.6.10, p. 64, apartado 6.7.4, p. 66, y apartado 6.5.3, p. 56: los sobreanchos en curva, las curvas cerradas y los apartaderos con que se comparan.

El manual no lleva código, y se nombra por las siglas de su ministerio. Tres de sus cuatro vehículos son de AASHTO, con las cifras redondeadas al decímetro, y dos de ellos no se agregan, porque la biblioteca ya los trae (abajo). Se agregan el bus y el camión, con «(MPW)» en su nombre:

| Id | Vehículo | Ancho | Largo | Alto | Vol. del. | Entre ejes | Enganches | Vol. tras. | Radio | Ángulo |
|---|---|---|---|---|---|---|---|---|---|---|
| `lr-mpw-bus` | Single unit bus | 2,40 | 12,20 | 3,57 | 2,10 | 6,10 | — | 4,00 | 11,9 | 34,076° |
| `lr-mpw-camion` | Single unit truck (11 m long) | 2,50 | 11,00 | 3,80 | 1,50 | 6,50 | — | 3,00 | 12,8 | 33,618° |

Medidas en metros. «Entre ejes» va del eje delantero al trasero, y el radio es el de la cara exterior de la rueda delantera exterior.

El bus tiene la planta del bus escolar grande de AASHTO, el S-BUS-12, que la biblioteca trae como `aashto-s-bus-12`, con 3,20 m de alto. En Liberia, la fila es la de cualquier bus rígido, y los que circulan allá son más altos: por eso se agrega, con el alto y la forma de ellos. El camión tiene los voladizos, la distancia entre ejes y el radio de los de Etiopía (`et-era-camion`), Kenia, Zambia y Mozambique. Es 0,10 m más angosto que ellos, y de 0,30 a 0,50 m más bajo.

### Lo que la biblioteca deriva o supone

- **El radio, en la rueda delantera exterior,** en su borde exterior, puesto en el costado de la carrocería. El manual no dice dónde lo mide. Se lee ahí por dos razones: tres de las cuatro filas son vehículos de AASHTO, con el radio mínimo de diseño que AASHTO mide en esa rueda, y ahí lo miden también los manuales de Etiopía y de Malaui, que dan una tabla parecida. Leído en la esquina delantera, los ángulos serían 5,3 y 3,0° mayores, los del bus y del camión, y en el centro del eje delantero, 3,2 y 3,1° menores.
- **Vías y neumáticos:** el borde exterior de cada rueda, en el costado, con un neumático de 0,30 m.
- **Alturas:** la de la tabla, 3,8 m, en el camión. El bus toma 3,57 m, los de los Tata que la autoridad nacional de transporte compró en 2025, y no los 3,2 m que imprime la tabla (ver [alturas-vehiculos.md](alturas-vehiculos.md)).
- **El ancho del bus** es el de la tabla, 2,4 m. Esos Tata miden 2,57 m de ancho y 11,13 de largo. Para comprobar el paso de uno de ellos, conviene crear un vehículo propio con las medidas de su ficha.
- **Tiempo de tope a tope:** el manual no lo da. Son los 6 s de Austroads, como en los demás vehículos de diseño cuya norma no lo da.
- **Esquinas:** vivas (chaflán 0). El manual no dibuja sus vehículos.
- **Dibujos:** el bus lleva la forma de esos Tata, de motor delantero y piso alto. Es blanco, con las ventanas y las puertas oscuras y las franjas rojas de la red, sin su logotipo. Las dos puertas de pasajeros van a la derecha, porque en Liberia se circula por ese lado. El camión, de cabina avanzada y con furgón, lleva la forma común de los camiones de diseño de la biblioteca.

### Cómo se comprueban

- `crates/steerline_engine/tests/published_radius.rs` pone, a giro máximo, el borde exterior de la rueda delantera exterior de cada uno en su radio, con hasta 1 mm por fuera.
- `crates/steerline_engine/tests/mpw.rs` comprueba el nombre, la clase, que es su fila de la tabla, el largo, los voladizos, la distancia entre ejes, los anchos, las alturas, los ejes de la vista lateral y las ruedas. Comprueba también que las tres filas de AASHTO son las de `aashto-p`, `aashto-s-bus-12` y `aashto-wb-12`, a 5 cm o menos en cada cota y en el radio.

El manual no trae plantillas de giro ni otro radio de sus vehículos. La misma prueba los compara con lo demás que imprime, y el bus, con el vehículo que redondea:

- **El bus y la lámina del S-BUS-12** (*Manual de Carreteras del Paraguay*, 2019, Figura 3.1_118, p. 411). Con las cifras redondeadas, su ángulo es 0,35° menor. En el giro de 180°, su costado interior pasa a 7,85 m del centro, 0,14 m por fuera de los 7,71 que imprime la lámina, y su esquina delantera, a 13,10 m, 0,24 por fuera de los 12,86 (`OUTSIDE_THE_PLATE`). Barre 5,25 m, más que los 5,15 que quedan entre esas dos cifras.
- **El sobreancho de un camino de un carril (Table A.6.10).** Sirve para que las ruedas traseras no salgan del camino (p. 63). En una curva de 30 m de radio, el eje trasero del camión se corre hacia dentro 0,71 m, y el del bus, 0,63; en una de 61 m, 0,35 y 0,31. Es menos que el 1,0 y los 0,6 m que da la tabla. Bajo 30 m, la tabla da 1,5 m, que alcanzan al bus desde 13,2 m de radio, y al camión, desde 14,9. Para las curvas más cerradas remite al apartado 6.7.4.
- **Las curvas cerradas.** Ese apartado pide al menos 13 m de radio en el eje del camino y 8 m de ancho. Los dos vehículos pasan sin salirse de él: a giro máximo, el centro del eje delantero del bus gira a 10,89 m, y el del camión, a 11,74.
- **Los apartaderos,** donde se cruzan dos vehículos en un camino de un carril. El manual les pide 6,3 m de ancho, con al menos 1,1 m entre los dos (6.5.3). Dos camiones dejan 1,3 m, y dos buses, 1,5.

### Lo que no se agregó

- **El automóvil (Type 1) y el tracto con semirremolque (Type 4).** Son el P y el WB-12 de AASHTO, redondeados: para ellos están `aashto-p` y `aashto-wb-12`. La tabla da al segundo una sola distancia entre ejes, 11,6 m, sin decir dónde va el pivote: es la suma de los 3,81 y los 7,77 m del WB-12. El `aashto-p` mide 1,92 m de alto, y no los 1,3 impresos, los de un sedán bajo.
- **Una tabla de fricción lateral.** El manual no imprime el coeficiente, pero los radios mínimos de sus caminos pavimentados son los que da la tabla de AASHTO (ver [fuentes-friccion-lateral.md](fuentes-friccion-lateral.md), en «Lo que falta»).
- **Los vehículos de las normas de trazado del mismo ministerio** (*Geometric and Pavement Design Standards*, 2017), las de los caminos de más tránsito, de donde el manual toma su tabla: no se hallaron.

## Vehículos de diseño de Sudán del Sur (MRB)

Recopilado el 2026-12-24. Fuente: Ministry of Roads and Bridges (MRB) de Sudán del Sur, *South Sudan Low Volume Roads Design Manual*, volumen 1, *Road Design*, junio de 2013. Es el manual de los caminos de poco tránsito, los que llevan menos de 300 vehículos al día (prólogo, p. i). Para los de más tránsito remite a los demás manuales del ministerio (p. 1), entre ellos el *Geometric Design Manual*, del que nombra dos ediciones: la de 2006 (p. 55) y una de 2010 (p. 102). No se halló ninguna. De este manual salen:
- Table 6.2 «Design vehicle characteristics», p. 55: el alto, el ancho, el largo, los voladizos, la batalla y el radio mínimo de giro de sus cuatro vehículos, del DV1 al DV4;
- Table 6.3, p. 56: el vehículo de diseño de cada clase de camino, de la DC1 a la DC4;
- Table 6.14, p. 74, y Tables 6.17 a 6.24, pp. 85 a 88: el sobreancho de las curvas, y el ancho y la curva más cerrada de cada clase de camino;
- apartado 6.3.6, p. 65: los apartaderos.

El manual no lleva código, y se nombra por las siglas de su editor. Su apartado de los vehículos y su Table 6.2 son, cifra por cifra, los del manual de Etiopía para los mismos caminos (Ethiopian Roads Authority, *Design Manual for Low Volume Roads*, Part D, 2011, Table D.4.1, p. D-48), en el que se basa (*Preparation of a Design Manual for Low Volume Roads in South Sudan*, First Review Report, agosto de 2012, acta de la segunda reunión del grupo técnico, p. 2). Se agregan los cuatro, con «(MRB)» en su nombre:

| Id | Vehículo | Ancho | Largo | Alto | Vol. del. | Entre ejes | Enganches | Vol. tras. | Radio | Ángulo |
|---|---|---|---|---|---|---|---|---|---|---|
| `ss-mrb-utilitario` | 4x4 Utility | 2,10 | 5,80 | 2,33 | 0,90 | 3,40 | — | 1,50 | 7,3 | 32,149° |
| `ss-mrb-camion` | Single unit truck | 2,60 | 11,00 | 4,10 | 1,50 | 6,50 | — | 3,00 | 12,8 | 33,753° |
| `ss-mrb-bus` | Single Unit bus | 2,60 | 12,10 | 4,10 | 2,10 | 7,60 | — | 2,40 | 12,8 | 40,181° |
| `ss-mrb-semirremolque` | Truck and Semi-trailer | 2,60 | 15,20 | 4,10 | 1,20 | 4,80 + 8,43 | −0,63 | 1,40 | 13,7 | 22,599° |

Medidas en metros. «Entre ejes» va del eje delantero al eje trasero y, en el semirremolque, de su pivote al centro de sus dos ejes. «Enganches» da dónde va el pivote desde el eje trasero del tracto: por delante (−). El voladizo trasero es el de la última unidad; el del semirremolque sale del centro de sus dos ejes.

Son los cuatro vehículos de Etiopía (ERA), con sus mismas cotas, ángulos y altos, salvo la cola del semirremolque, que es 0,20 m más larga. Se agregan igual, porque quien proyecta en Sudán del Sur los busca entre los de su país.

### Lo que la biblioteca deriva o supone

- **El radio, en la rueda delantera exterior,** en su borde exterior, puesto en el costado de la carrocería. El manual no dice dónde lo mide ni dibuja sus vehículos: remite a los diagramas del manual de 2006 (p. 55). Se lee ahí porque ahí lo traza el manual geométrico de Etiopía, que da la misma tabla (*Geometric Design Manual*, 2013, Figure 5-3, p. 5-7). Leído en la esquina delantera, los ángulos serían de 0,9 a 7,0° mayores, y en el centro del eje delantero, de 2,1 a 4,4° menores.
- **La fila del tracto con semirremolque no cierra:** suma 16,2 m, y su largo impreso es 15,2. Esa figura acota el mismo vehículo y muestra por qué. El semirremolque lleva dos ejes separados 1,2 m: los 8,4 m de la fila llegan al último, y los 1,8 m de su voladizo salen del penúltimo, así que la fila cuenta dos veces esa separación. Se toman las batallas de la fila y su largo impreso, y detrás del último eje quedan 0,80 m. La figura suma 15,0 m, los que lleva el de Etiopía; aquí rige el largo que imprime este manual, el mayor (lado seguro). Con 1,8 m detrás del último eje, el conjunto mediría 16,2 m: por dentro barrería lo mismo, y al entrar en un giro la cola saldría 3 cm más.
- **El pivote del semirremolque,** que el manual no acota, va 0,63 m delante del eje trasero del tracto, y el frente del semirremolque, 0,87 m delante del pivote, como en los de Etiopía, Mozambique, Kenia y Sierra Leona, que son el mismo vehículo: una corrección en uno va a los cinco. Salen del arco con que la figura dibuja el giro de ese frente (ver la sección de Etiopía). Quien leyera la fila sin la figura pondría el pivote sobre el eje del tracto y el centro del par 8,4 m más atrás: en los giros de 90° y 180° barrería lo mismo, a 1 cm.
- **El largo del bus.** El texto de los apartaderos le da 12,8 m (apartado 6.3.6, p. 65). Son los de su radio de giro: la fila suma los 12,1 m que imprime, y rige ella. En el largo de un apartadero, 25 m, caben dos buses de 12,1 m, uno tras otro, y no dos de 12,8.
- **La cola del tracto,** que el manual no acota, va 1,35 m detrás de su eje trasero, como en los de AASHTO.
- **Vías y neumáticos:** el borde exterior de cada rueda, en el costado, con un neumático de 0,30 m.
- **Alturas:** la de la tabla, 4,1 m, en el camión, en el bus y en el tracto con semirremolque, con un solo alto por conjunto. El 4×4 toma 2,33 m, los del Toyota Land Cruiser 78 con su parrilla de techo, y no los 1,3 m que imprime la tabla (ver [alturas-vehiculos.md](alturas-vehiculos.md)).
- **Articulación y tiempo de tope a tope:** el manual no los da: no se fija la primera, y el segundo son los 6 s de Austroads, como en los demás vehículos de diseño cuya norma no lo da.
- **Esquinas:** vivas (chaflán 0).
- **Dibujos:** el 4×4 toma la forma de la serie 70 de Toyota. El bus es un autocar interurbano de piso alto, en blanco de flota, con la puerta a la derecha, porque en Sudán del Sur se circula por ese lado (Figure 6.6, p. 78). El camión y el tracto llevan la forma común de los camiones de diseño de la biblioteca.

### Cómo se comprueban

- `crates/steerline_engine/tests/published_radius.rs` pone, a giro máximo, el borde exterior de la rueda delantera exterior de cada uno en su radio, con hasta 1 mm por fuera.
- `crates/steerline_engine/tests/mrb.rs` comprueba el nombre, la clase, que es su fila de la tabla, el largo total y el de cada carrocería, los anchos, las alturas, que son las de la tabla salvo la del 4×4, los ejes de la vista lateral, el pivote y las ruedas, y que los cuatro sostienen el círculo de su radio. Comprueba también que son los de Etiopía, con 0,20 m más de cola en el semirremolque (`LONGER_TAIL`); que al largo del tracto con semirremolque le falta 1,0 m para la suma de su fila (`SHORTER_THAN_ITS_PARTS`), con lo que su cola sale menos (`TAIL_SWINGS_LESS`), y que el bus mide 0,70 m menos que lo que dice el texto (`BUS_SHORTER_THAN_THE_TEXT`). El giro de 180° de esas comparaciones lleva la rueda delantera exterior por su radio desde el inicio: en él, a giro máximo, los cuatro barren 3,40, 5,18, 6,38 y 7,24 m, del 4×4 al tracto con semirremolque (`SWEPT_IN_180`). El manual no imprime anchos barridos. La prueba compara además los vehículos con las cifras del manual que siguen.
- **El sobreancho de los caminos de un carril (Table 6.14)** es lo que el eje trasero del bus se corre hacia dentro en un giro sostenido, con el centro del delantero en el radio de la curva, a unos 2 cm. El manual no dice cómo lo calculó. El tracto con semirremolque pide más (`SEMITRAILER_NEEDS_MORE`): los caminos que lo tienen por vehículo de diseño, los de la clase DC4, son de dos carriles.

| Radio de la curva | Sobreancho impreso | El bus se corre | El semirremolque se corre |
|---|---|---|---|
| 20 | 1,5 | 1,50 | 2,50 |
| 30 | 1,0 | 0,98 | 1,60 |
| 40 | 0,75 | 0,73 | 1,19 |
| 60 | 0,5 | 0,48 | 0,79 |

En metros, por radio de la curva.

- **La curva más cerrada de cada clase,** la de sus curvas de retorno en los escarpes (Tables 6.17 a 6.23), recibe a su vehículo de diseño, solo, en un giro sostenido y con el centro del eje delantero en el eje del camino:

| Clase | Vehículo | Radio en el eje | Ancho del camino y sobreancho | Libre por dentro | Libre por fuera |
|---|---|---|---|---|---|
| DC4 | tracto con semirremolque DV4 | 15 | 7,0 + 1,5 | 0,16 | 1,87 |
| DC3 | bus DV3 | 15 | 6,5 + 1,5 | 1,38 | 1,03 |
| DC2 | bus DV3 | 13 | 5,3 + 1,5 | 0,40 | 0,34 |
| DC1 | 4×4 DV1 | 13 | 4,5 | 0,75 | 0,99 |

En metros. El ancho es el menor de los dos que la clase tiene ahí, con pavimento o sin él, con sus hombros. El sobreancho es el mayor de la Table 6.14 y va por dentro; el manual no lo pide en la clase DC1.

- **La clase más baja no alcanza para el camión ni para el bus,** como dice el manual (p. 55): en su curva de 13 m, el costado interior de los dos pasa 0,79 y 1,50 m más allá del borde (`OVER_THE_LOWEST_CLASS`).
- **El acceso básico (Table 6.24)** pide un radio de 12 m como mínimo absoluto, y hasta 20 según los vehículos. A giro máximo, el centro del eje delantero del tracto con semirremolque gira a 12,49 m, y no toma una curva de 12; los otros tres, sí.
- **Dos vehículos de 2,6 m de ancho, con 1,1 entre ellos,** ocupan los 6,3 m que el manual pide en un apartadero.
- **Lo que no se comparó:** los diagramas del giro de estos vehículos, que están en el manual geométrico de 2006. El de Etiopía dibuja el del bus y el del tracto con semirremolque: lo que el modelo se aparta de ellos está en su sección.

## Fricción lateral

Las tablas de fricción lateral de las normas, con sus fuentes, están en [fuentes-friccion-lateral.md](fuentes-friccion-lateral.md).

## Lo que falta

- **Los vehículos tipo del *Manual de Carreteras*, Volumen 3 (MOP),** a los que remite REDEVU: no están en la biblioteca. De su edición de 2020 se toma la fricción lateral (ver [fuentes-friccion-lateral.md](fuentes-friccion-lateral.md)).
- **El vehículo ligero del DG-2018** (Tabla 202.02), que el manual da por similar al vehículo P de AASHTO.
- **El comentario japonés de la Japan Road Association** («道路構造令の解説と運用», marzo de 2021, de pago): traería, probablemente, el pivote, las vías y el punto de medida del radio de los vehículos de diseño japoneses, que hoy son supuestos o lecturas de la biblioteca.
- **Los otros tres vehículos del comentario coreano** (el bus de los carriles bus, el bus articulado del BRT y el camión con remolque): sin altura publicada (ver arriba).
- **Los otros dos vehículos de la JTG D20** (el 大型客车 y el 铰接列车): sus figuras no cuadran con el modelo de la biblioteca (ver arriba).
- **La JTG B01-2014,** la norma técnica de carreteras china, de la que la JTG D20 toma sus vehículos de diseño (comentario 10.4.1): no se leyó.
- **Los demás vehículos de proyecto del manual de la SCT** (el TS, el CR y el C3R4-48): sin todas sus cotas o sin su giro (ver arriba).
- **El SR y el RE de los manuales anteriores del DNIT** (IPR 706, 1999, e IPR 718, 2005): sin el RED, y el SR sin su pivote (ver arriba).
- **El A-triple de Austroads** (AP-G34-23, Figure 2.13): sus seis unidades, en una rama propia (ver arriba).
- **La cosechadora con remolque de la VGU** (S): su dirección trasera, con un remolque (ver arriba).
- **La norma taiwanesa de vías urbanas** («市區道路及附屬工程設計規範», del Ministerio del Interior), a la que remite la de carreteras: no se leyó.
- **La guía canadiense de la TAC,** de pago: traería las medidas del I-BUS y del WB-20, a las que remite el suplemento de Columbia Británica, y las de los vehículos que el de Ontario nombra sin acotarlos (el MSU, el HSU y el I-BUS, entre otros).
- **El TP 171,** las condiciones técnicas checas de las curvas de giro, de donde la Metodika de 2015 toma sus vehículos: no se leyó, y su revisión está anunciada (ver arriba).
- **Las normas eslovacas STN 73 6101 y STN 73 6102,** de pago, que los TP complementan: no se leyeron.
- **La norma croata HRN U.C4.050,** de las intersecciones a nivel, de pago: no se leyó.
- **El reglamento técnico de carreteras de Lituania, KTR 1.01:2008,** y el cambio de 2012 de su R 36-01: no se pudieron leer (ver arriba).
- **Las normas de trazado de Liberia** (*Geometric and Pavement Design Standards*, Ministry of Public Works, 2017), de donde su manual toma los vehículos: no se hallaron (ver arriba).
- **El manual geométrico de Sudán del Sur** (*Geometric Design Manual*), a cuya edición de 2006 remite el de los caminos de poco tránsito para los giros de sus vehículos: no se halló, ni tampoco la de 2010, que también cita (ver arriba).
- **El triple WB-30T de AASHTO:** el manual paraguayo da sus medidas en la tabla, sin la figura de su giro.
