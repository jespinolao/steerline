# Tiempo de tope a tope del volante

Recopilado entre el 2026-11-30 y el 2026-12-24. El tiempo de tope a tope es lo que tarda el conductor en llevar la dirección de un tope al otro. En **Simular** limita lo rápido que giran las ruedas: a la velocidad v, la dirección va de un tope al otro en ese tiempo (ver [la guía](guia.md#simular)).

Los valores están en el código (`crates/steerline_engine/src/lock_to_lock.rs`), en una tabla por id de vehículo y otra por clase, cada uno con su fuente. No van en los archivos de los vehículos, así que el formato de los vehículos y de las trayectorias no cambia. El orden es este:

1. la norma, la opción por defecto;
2. el valor del vehículo: el que publica su fabricante; en un vehículo de diseño de la norma irlandesa, en un vehículo de diseño de Islandia, en uno del HDM de California, en el doble de diseño de Ontario, en un camión o un bus de diseño de la VGU sueca y en un vehículo tipo de las Vejregler danesas, el que da su propia norma, o, si no hay ninguno de los dos, el de su clase en una guía oficial, solo si el vehículo cabe en esa clase como la define la guía, por su tipo y por su largo. Un vehículo sin un valor publicado no tiene ninguno: no se le supone.

## 1. La norma: Austroads AP-G34-23, §3.5

Austroads, *Design Vehicles and Turning Path Templates Guide*, AP-G34-23, ed. 4.0 (mayo de 2023), §3.5 «Software Parameters», p. 14. Dice que el tiempo de tope a tope (lo que tarda el conductor en llevar la dirección de un tope al otro en un solo movimiento continuo) se fija en **6 s**, para todos los vehículos. Según §3.1, los giros se trazan a **5 km/h**, la velocidad inicial de **Simular**.

La guía danesa de las curvas de giro recomienda el mismo, 6,0 s, para todos los suyos (abajo). La guía de Ontario de las combinaciones largas da también 6 s a la suya (abajo). El HDM de California imprime también 6 s en los cinco suyos (abajo). La guía islandesa da también 6 s a los nueve de sus reglas (abajo). La norma irlandesa imprime uno por vehículo, de 3 a 6 s (abajo). La VGU sueca da uno para los camiones y buses rígidos y otro para los articulados (abajo), y las demás normas consultadas no fijan ninguno:

- el Manual de Carreteras, Vol. 3 (MOP, 2020), y REDEVU (MINVU, 2009) dimensionan la clotoide por la tasa de aceleración transversal, no por el volante;
- AASHTO (Green Book, 2011) no fija un valor;
- la edición de 2013 de la misma guía (AP-G34-13, igual a la HB 72-2013) tampoco lo daba;
- la FGSV alemana (RBSV 2020) supone que a velocidad de maniobra el volante gira tan rápido que las transiciones se desprecian;
- la NOM-067-SCT-2/SECOFI-1999 mexicana (*DOF*, 1-11-1999), 6.4.3, limita a 5 vueltas del volante la carrera de la dirección de tope a tope de los midibuses nuevos de 16 a 30 pasajeros (cláusula 1): son vueltas, no segundos, así que no entra en el código;
- las demás normas de la biblioteca (ver [fuentes-vehiculos-norma.md](fuentes-vehiculos-norma.md)) dan los radios o los ángulos de sus vehículos de diseño, no un tiempo, salvo las que se nombran abajo.

## 2. El valor de cada vehículo

### Del fabricante

| Vehículo | Tiempo | Fuente |
|---|---|---|
| `ficha-dumper-cat-745`, Caterpillar 745 | 4,8 s | Caterpillar, *745 Articulated Truck Technical Specifications* (AEXQ3096-03, 06-2025), p. 5, Steering: «Lock to Lock 4.8 seconds @ 60 rpm». La ficha no dice de qué son las 60 rpm; solo pueden ser del volante (una vuelta por segundo), porque el motor no gira tan lento. Va de 45° de articulación a un lado a 45° al otro. |

Es la misma ficha de sus medidas. Ninguna otra ficha de la biblioteca publica el tiempo. La de la retroexcavadora John Deere 310SL da vueltas del volante (de 2,6 a 3,6 con doble tracción), no segundos.

### De su norma: la VGU sueca (2024:148)

Trafikverket, *Vägars och gators utformning (VGU): Krav, Grundvärden*, publicación 2024:148, versión 2.0, de 16 de diciembre de 2026, p. 16 del PDF: la Tabell 3.4 «Maximalt hjulutslag samt värden för hjulutslag per rattvarv och ”Lock-to-lock time”» da valores generales del giro de las ruedas de los camiones y los buses, para ponerlos en los programas de trayectorias («För användning vid parametersättning av körspårsprogram»):

| Columna de la tabla | Giro teórico de las ruedas | Giro por vuelta del volante | «Max ”Lock-to-lock time”» |
|---|---|---|---|
| Vehículos rígidos («stela fordon») | 42,5° | 11,5° (y 11,5° por segundo) | 7,4 s |
| Vehículos articulados («ledade fordon») | 40° | 11,5° (y 11,5° por segundo) | 7 s |

Los dos tiempos salen de ahí: 2 × 42,5 / 11,5 = 7,39 s y 2 × 40 / 11,5 = 6,96 s. Los toman los 15 camiones y buses de diseño de la VGU de la biblioteca, por su id:

- 7,4 s: el minibús (Lbm), el camión cisterna (Los), el camión pesado y el bus urbano (Lbn), el bus largo (Bf), los dos buses de tres ejes (Bb y Bbsa), el carro de bomberos con escala (Lu) y el quitanieves (Ldrift);
- 7 s: el bus articulado (Bl), el tracto con semirremolque (Lps), el camión forestal con remolque (Ls), el camión modular con remolque (Lmod), el tren modular de 34,50 m (Lmodf) y el tracto con cama baja (Lspec). Giran con 33°, el ángulo de la conducción normal, no con los 40° de la tabla: el tiempo es el que la norma da para llevar el volante de un tope al otro, y se usa tal cual, sin acortarlo. El camión de cualquiera de los cinco, sin sus remolques, es un vehículo rígido, y toma los 7,4 s.

Los tres vehículos de la VGU que no son camiones ni buses, el automóvil, solo y con la casa rodante, y el tractor agrícola con remolque, toman los 6 s de la norma. Los 7,4 y los 7 s son más lentos que los 6 s de Austroads: con ellos la dirección tarda más y la curva se abre más. **Norma** sigue siendo la opción por defecto, como en los demás vehículos, y **Vehículo** ofrece el de la VGU.

### De su norma: las Vejregler danesas (2020)

Vejdirektoratet, Vejregler, *Anvendelse af arealbehovskurver for typekøretøjer* (uso de las curvas de giro de los vehículos tipo), guía de proyecto (*projekteringsvejledning*), diciembre de 2020, apartado 6.1, p. 15. Recomienda poner en **6,0 s** el parámetro «lock to lock time», que define como el tiempo que tarda un conductor medio, en condiciones normales, en llevar el volante de un tope al otro. Dice que sale de estudios canadienses, que lo considera de validez general y que por eso no conviene cambiarlo.

Lo toman los 13 vehículos tipo daneses de la biblioteca, por su id, y también su camión o su tracto sin remolques. Es el mismo tiempo que fija Austroads: en ellos, **Norma** y **Vehículo** dan lo mismo.

### De su norma: la DN-GEO-03060 irlandesa (2023)

Transport Infrastructure Ireland, *Geometric Design of Junctions* (DN-GEO-03060, mayo de 2023), Appendix A «Design Vehicles», pp. 170 y 171: la lámina de cada vehículo imprime su «Lock to Lock Time».

| Vehículo | Lámina | Tiempo |
|---|---|---|
| `ie-dngeo-automovil` | DB32 Private Car, p. 170 | 4,00 s |
| `ie-dngeo-bus` | 'Standard' Rigid Bus, p. 171 | 4,00 s |
| `ie-dngeo-bus-articulado` | Bendi-Bus, p. 171 | 6,00 s |
| `ie-dngeo-camion` | 11m (Large) Rigid Truck (12.5m min. radius), p. 170 | 6,00 s |
| `ie-dngeo-semirremolque` | FTA Design Articulated Vehicle (1998), p. 170 | 3,00 s |
| `ie-dngeo-camion-remolque` | FTA Design Drawbar Vehicle (1998), p. 170 | 3,00 s |

Lo toman los seis, por su id, y también el tracto y el camión de los dos conjuntos sin su remolque. La norma no dice de dónde salen los tiempos. Pide comprobar las trayectorias a no menos de 5 km/h en los accesos directos y de 15 km/h en las intersecciones con prioridad, y en las demás, a su velocidad de diseño (4.3, p. 30). Con 3 o 4 s la dirección gira más rápido que con los 6 s de Austroads, y la curva sale más cerrada. **Norma** sigue siendo la opción por defecto, como en los demás vehículos, y **Vehículo** ofrece el de su lámina.

### De su norma: la guía islandesa (2009)

Vegagerðin, la administración de caminos y costas de Islandia, *Leiðbeiningar við uppsetningu á hönnunarökutækjum…* (guía de configuración de los vehículos de diseño), archivo de mayo de 2009, sin fecha impresa, pp. 1 a 9, una por vehículo. Da **6 s** a los nueve: «Lock to Lock Time», «6 sec.».

Lo toman los nueve vehículos de Islandia de la biblioteca, por su id, y también su camión o su tracto sin remolques. Es el mismo tiempo que fija Austroads: en ellos, **Norma** y **Vehículo** dan lo mismo.

### De su norma: el HDM de California (2023)

California Department of Transportation (Caltrans), *Highway Design Manual*, 7.ª edición, capítulo 400 (septiembre de 2023). La lámina de cada vehículo imprime **6 s**: «Lock to Lock Time», 6 seconds (Figures 404.5A a 404.5G, pp. 400-19 a 400-25). El manual lo define como el tiempo que tarda un conductor medio, en condiciones normales, en llevar el volante de un tope al otro, y dice que es el valor inicial de un programa de trayectorias (Index 404.5(5), p. 400-26).

Lo toman los cinco vehículos de California de la biblioteca, por su id, y también el tracto de los dos conjuntos sin su semirremolque. Es el mismo tiempo que fija Austroads: en ellos, **Norma** y **Vehículo** dan lo mismo.

### De su norma: la guía de Ontario de las combinaciones largas (2021)

Ministry of Transportation de Ontario, *Long Combination Vehicles, Best Practices for Design*, septiembre de 2021. Da **6 s** a su vehículo de diseño, un tracto con dos semirremolques de 53 pies: Figure A-1, p. A-1, «Lock to lock time», «6.00 sec.». La Figure A-2, en la misma página, y el Appendix E, Figure 1, p. 2, dan lo mismo.

Lo toma `ca-on-mto-doble-lcv`, por su id, y también su tracto sin remolques. Es el mismo tiempo que fija Austroads: en él, **Norma** y **Vehículo** dan lo mismo. Los documentos de los otros cuatro vehículos de Ontario no dan ninguno.

### De su clase: Auckland Transport (2024)

Auckland Transport, *Transport Design Manual – Vehicle Tracking Envelopes*, versión 2 (láminas VT0100 a VT1414, aprobadas el 14-08-2024). Cada lámina trae su tiempo de tope a tope y se traza a 5 km/h, con otra versión a 10 km/h. Es la única fuente oficial consultada que asigna el tiempo por clase a vehículos de toda clase; la VGU sueca solo lo da para sus camiones y buses (arriba), y la norma irlandesa y el HDM de California, para cada uno de sus vehículos de diseño (arriba).

Los largos y los tiempos se leyeron en la versión 2 (índice VT0000, revisión D del 10-07-2025), en las láminas trazadas a 5 km/h (pp. 2 a 39 del PDF; las de 10 km/h, VT1100 a VT1414, repiten los mismos datos): 4,00 s en los autos y el furgón, 6,00 s en los camiones, recolectores, dobles semirremolques, buses y carros de bomberos, y 2,00 s en el scooter de movilidad y en la bicicleta de carga (VT0106, p. 8 del PDF). Coinciden con los del índice de láminas del 08-08-2021, un borrador de revisión que se usó antes, aunque los números de lámina cambiaron. Los números de lámina de esta tabla son los de la versión 2.

Un vehículo toma el valor de su clase solo si cabe en ella como la definen las láminas: por su tipo (la clase, y si va solo o con remolques, como ellas) y por su largo total recto, entre la lámina más corta y la más larga de ese tipo. Cada tipo usa solo los largos de sus propias láminas, nunca los de otro. Un tipo de una sola lámina, el furgón de reparto, el doble semirremolque o el bus articulado, vale hasta el largo de esa lámina, y los autos, hasta el del percentil 95. Si no cabe, su lista trae solo **Norma** y **Otro**.

| Tipo de las láminas | Clases de la biblioteca | Solo o con remolques | Largo total | Láminas | Tiempo |
|---|---|---|---|---|---|
| Autos | Automóvil, Sedán, SUV, Pickup | solo | hasta 5,060 m | VT0200, VT0100 y VT0201: autos de los percentiles 50, 85 y 95, de 4,580, 4,888 y 5,060 m | 4 s |
| Furgón de reparto | Furgón, Ambulancia | solo | hasta 6,363 m | VT0101 | 4 s |
| Camiones rígidos | Camión, camión de 2 ejes, camión de 3 ejes | solo | de 8,300 a 12,600 m | VT0102, VT0410 y VT0104, de 8,3, 11,5 y 12,6 m | 6 s |
| Camiones con remolque | Camión, camión de 2 ejes, camión de 3 ejes | con remolques | de 22,236 a 23,150 m | VT0412, VT0205 y VT0411, de 22,236, 23,046 y 23,15 m | 6 s |
| Camiones con semirremolque | Tractocamión, Tracto con cama baja, semirremolque, T2S1, T3S3 | con remolques: las láminas no traen un tracto solo | de 17,900 a 19,380 m | VT0204, VT0413 y VT0105, de 17,9, 17,93 y 19,38 m | 6 s |
| Doble semirremolque | doble semirremolque | con remolques | hasta 22,350 m | VT0414, la única de un doble semirremolque, de 22,35 m | 6 s |
| Buses rígidos | Bus, Bus articulado, bus interurbano, A, A1, B, B1, B2, B3-1, C | solo | de 11,300 a 14,500 m | de VT0306, bus de 11,3 m, a VT0303, interurbano de 14,5 m | 6 s |
| Bus articulado | Bus, Bus articulado, bus interurbano, A, A1, B, B1, B2, B3-1, C | articulado | hasta 19,000 m | VT0302 | 6 s |
| Carros de bomberos | Carro escala telescópica, Carro bomba forestal | solo | de 9,050 a 10,700 m | VT0407, VT0408 y VT0409, de 9,05, 9,25 y 10,7 m | 6 s |

Con su clase toman el valor estos vehículos de la biblioteca:

- 4 s: los 7 automóviles Toyota, el Camry, los 4 SUV y el IVECO Daily 42S de batalla 3,52 m (6,118 m);
- 6 s: la hormigonera Arocs 3236 (9,80 m), el recolector Econic 2630 (10,68 m), los buses Yutong E12 (12,17 m), Mercedes-Benz O 500 U (11,787 m), Mercedes-Benz eCitaro (12,135 m), Irizar ie bus 12 m y ie tram 12 m (12,16 m), IVECO Urbanway 12 m GNC (12,09 m), Heuliez GX 337 ELEC (12,05 m), Bluebus 12 m (12,068 m), Alexander Dennis Enviro400 de dos pisos (11,5 m), Menarini Citymood 12 y 12e (12,1 m), Volvo Access Euro 6 (12,5 m), Volvo Procity Euro 6 (11,38 m), Eletra e-Bus Básico Piso Baixo (12,15 m), Eletra e-Bus Básico Piso Alto (12,0 m) y Eletra e-Bus Escolar (11,38 m), los buses articulados Mercedes-Benz eCitaro G (18,125 m), Irizar ie tram 18 m (18,73 m), IVECO Urbanway 18 m GNC (18,00 m), Heuliez GX 437 ELEC (17,96 m), Volvo 7900 Electric Articulated de 18,0 m (17,952 m) y Menarini Citymood 18 (18,05 m) y el carro escala Rosenbauer L32A-XS (10,35 m).

La versión 2 trae un doble semirremolque, VT0414 (22,35 m, 6,00 s; p. 39 del PDF): un tracto, un semirremolque y, tras un antetren, un segundo semirremolque, que el borrador de 2021 contaba entre los camiones con remolque. Por decisión del mantenedor (2026-12-21), da sus 6 s a la clase del doble semirremolque, hasta su largo, como el furgón de reparto y el bus articulado. En la biblioteca esa clase solo la usan los tres dobles de AASHTO (WB-20D, WB-28D y WB-33D), que siguen tomando la norma por su id; la toma un doble semirremolque del usuario de esa clase, de hasta 22,35 m.

Estos no caben en su clase y no tienen tiempo publicado:

| Vehículo | Clase | Largo | Por qué |
|---|---|---|---|
| Ford F-150 XL Regular Cab 2024 | Pickup | 5,319 m | más largo que el auto del percentil 95 (5,060 m) |
| Toyota Hilux HL3 | Pickup | 5,255 m | más largo que el auto del percentil 95 |
| IVECO Daily 42S, batalla 4,10 m | Furgón | 7,283 m | más largo que el furgón de reparto (6,363 m) |
| Mercedes-Benz Sprinter 419, ambulancia | Ambulancia | 6,967 m | más larga que el furgón de reparto |
| Hino 300 616, tolva corta | Camión | 4,760 m | más corto que el camión más corto (8,3 m) |
| Hino 300 717, tolva ancha | Camión | 5,870 m | más corto que el camión más corto |
| Hino 700 SS 2848 | Tractocamión | 6,885 m | un tracto solo, sin semirremolque |
| Kenworth T880 con la cama baja Fontaine | Tracto con cama baja | 21,777 m | más largo que el semirremolque más largo (19,38 m) |
| Fuso Rosa SWB Deluxe | Bus | 6,990 m | más corto que el bus más corto (11,3 m) |
| Fuso Rosa LWB Standard | Bus | 7,730 m | más corto que el bus más corto |
| Yutong E9 | A1 | 8,940 m | más corto que el bus más corto |
| Alexander Dennis Enviro400EV de Londres, de dos pisos | Bus | 10,500 m | más corto que el bus más corto |
| Alexander Dennis Enviro400EV, de dos pisos | Bus | 11,100 m | más corto que el bus más corto |
| Alexander Dennis Enviro200 de 10,8 m | Bus | 10,900 m | más corto que el bus más corto |
| Alexander Dennis Enviro200 de 8,9 m | Bus | 9,000 m | más corto que el bus más corto |
| Mercedes-Benz Citaro K | Bus | 10,633 m | más corto que el bus más corto |
| Menarini Citymood 10 | Bus | 10,620 m | más corto que el bus más corto |
| Wrightbus StreetDeck Ultroliner de Londres, de dos pisos | Bus | 10,567 m | más corto que el bus más corto |
| Wrightbus New Routemaster, de dos pisos | Bus | 11,232 m | más corto que el bus más corto |
| Isuzu Erga Mio · 2WG-LR290J6 | Bus | 8,990 m | más corto que el bus más corto |
| Isuzu Erga · 2WG-LV290N5 | Bus | 10,430 m | más corto que el bus más corto |
| Isuzu Erga EV · ZAC-LV828L1 | Bus | 10,590 m | más corto que el bus más corto |
| Toyota SORA · ZBC-YV828LA | Bus | 10,590 m | más corto que el bus más corto |
| Mitsubishi Fuso Aero Star · 2PG-MP38FKFW | Bus | 10,705 m | más corto que el bus más corto |
| Isuzu Erga · 2WG-LV290Q5 | Bus | 11,130 m | más corto que el bus más corto |
| Mitsubishi Fuso Aero Star · 2PG-MP38FMFW | Bus | 11,260 m | más corto que el bus más corto |
| Marcopolo Paradiso 1800 DD | Bus | 15,000 m | más largo que el bus rígido más largo (14,5 m) |
| Mercedes-Benz Unimog U 5023, Schlingmann VARUS | Carro bomba forestal | 6,950 m | más corto que el carro de bomberos más corto (9,05 m) |

Los **demás vehículos de diseño de las normas** toman los 6 s de Austroads: las otras no dan un tiempo de tope a tope para ellos, ni tampoco lo leído de CROW, que no es su publicación completa. Las curvas de la RTS 18 (2007) son de baja velocidad, sin velocidad de trazado, y sus ruedas directrices giran lo necesario para que el frente siga el giro (p. 13). La JTG D20 y la CJJ 37 solo nombran el volante en los comentarios de su trazado en planta. El manual de la SCT (2018, p. 35) solo dice que un vehículo no puede pasar de golpe de una recta a una curva, porque el conductor necesita tiempo para accionar el volante, sin dar ese tiempo. El comentario coreano (해설, diciembre de 2021, p. 230, §2 (1) «운전자가 핸들 조작에 곤란을 느끼지 않을 길이») solo da, para el largo mínimo de una curva, los 2 a 3 s que se tarda en girar el volante en un sentido («한 방향으로 핸들 조작을 할 때 2~3초가 필요한 것으로 알려져 있으나»), que no es ese tiempo. Su clase (por ejemplo, «automóvil» en el auto de 4,68 m de REDEVU) podría darles el valor de Auckland Transport, así que se nombran por su id.

### Sin un valor publicado

Además de los 28 de la tabla anterior, estos vehículos de la biblioteca no tienen un tiempo publicado, ni de su fabricante ni de una clase de las láminas, así que en **Simular** su lista trae solo **Norma** y **Otro**:

- los camiones mineros Cat 777 y Cat 798;
- el cargador frontal Cat 950 GC, el cargador subterráneo Epiroc ST14, la motoniveladora Cat 140, la grúa Tadano GR-500EXL y el portacontenedores Kalmar DRG450;
- las retroexcavadoras CASE 580N y John Deere 310SL, el manipulador Manitou MT 625 H, la grúa horquilla Linde H25 D, la barredora Schmidt Swingo 200+ y el rodillo Dynapac CC1400 VI;
- el minicargador Bobcat S650 y la excavadora Cat 320, que giran por la diferencia de velocidad entre sus lados;
- las motos Honda CRF250L, Honda PCX160 y Yamaha MT-03, la bicicleta y el triciclo Honda Gyro Canopy. La bicicleta de carga de las láminas (VT0106, 2,6 m, 2,00 s) es otro tipo: la bicicleta de la biblioteca no toma su tiempo, y ningún tipo toma el valor de otro.

### Vehículos propios y del usuario

- Un **vehículo propio** («Crear vehículo») hereda el valor del fabricante, de la DN-GEO-03060, de la VGU, de las Vejregler, de la guía islandesa, del HDM, de la guía de Ontario o de la norma del vehículo de la biblioteca del que sale, aunque sea copia de otra copia. La fuente que agrega cada copia lo nombra: «copia de «id» …» y, en la copia de una copia, «copia de «id» (de «id de la biblioteca») …». Así la cadena no se corta aunque una copia quite la fuente de la anterior, como pasa cuando las dos cambian las mismas medidas. Una copia de una copia hecha antes de esta versión puede haber perdido ese rastro.
- El valor de una clase se juzga por el tipo y el largo de la propia copia: un Yaris alargado a 5,2 m ya no cabe en los autos, y un Hino 300 alargado a 9 m cabe en los camiones.
- Un vehículo del usuario que no es copia toma el de su clase si cabe en ella, por su tipo y su largo (la clase, sin distinguir mayúsculas). Si no, no tiene tiempo publicado.
- Un vehículo **(sin remolque)** toma el del fabricante, el de la DN-GEO-03060, el de las Vejregler, el de la guía islandesa, el del HDM, el de la guía de Ontario o el de la norma del completo, y uno de la VGU, los 7,4 s de sus rígidos; el de una clase se juzga por el tracto solo, y un tracto solo no tiene tiempo publicado.

## Lo que queda abierto

- Dobles de otras clases: los 6 s de la lámina VT0414 van a la clase «doble semirremolque», la de los tres dobles de AASHTO (WB-20D, WB-28D y WB-33D). Las de los otros dobles de la biblioteca, el T3S2S2 y el T3S2S1S2 del DG-2018, el DE-2545 y el DE-2970 de la SCT, los tres bitrenes del DNIT, los dos bitrenes y el tren de carretera tipo I de Austroads, el tren modular de 34,50 m de la VGU, el conjunto de 34,50 m de Väylävirasto, el tren modular de la N100 noruega, el doble semirremolque WB18 de Taiwán, el tren modular de las Vejregler danesas, los tres dobles de Columbia Británica, el de Ontario, los tres dobles y el triple de Alberta y el interlink de Kenia, no están en ella: son vehículos de diseño y toman la norma, salvo el de la VGU, el de Ontario y el de las Vejregler, que toman el tiempo de la suya, y un vehículo propio de esas clases que no sea copia de uno de ellos queda sin valor.
- Autos con remolque: las láminas VT0401 a VT0403 (pp. 26 a 28 del PDF) dan 4 s al auto del percentil 85 con remolque, bote o casa rodante, hasta 14,217 m. Steerline no las usa: los autos con remolque de la biblioteca, el P/T y el P/B de AASHTO, el Pt de Alberta, el automóvil con remolque de Austroads y el de la casa rodante de la VGU, son vehículos de diseño y toman la norma, y un auto con remolque del usuario queda sin valor.
- Recolectores: las láminas VT0404, VT0405, VT0406 y VT0202 (de 7,346 a 10,3 m) también dan 6 s. En Steerline son de la clase «Camión», que se juzga con el largo de los camiones, desde 8,3 m.
- Camiones y buses: no se halló una ficha que publique sus vueltas de tope a tope. Con la relación de las cajas de dirección de pesados (22,2 a 26,2:1, Bosch Servocom) salen unas 5 a 6 vueltas: a una vuelta por segundo, los 6 s de la norma.
- Máquinas sin dato: el manual del operador o la ficha de otra región a veces trae los tiempos de dirección. La ficha del cargador Cat 992 (AEXQ2899-02), que no está en la biblioteca, da 3,1 s a ralentí alto y 4,9 s a ralentí bajo.
