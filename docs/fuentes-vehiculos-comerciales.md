# Fuentes de vehículos comerciales

Steerline incorpora 21 configuraciones comerciales en ocho tipos. Cada TOML incluye las dimensiones, las fuentes del fabricante, el neumático nominal y el cálculo del ángulo de dirección equivalente. Los vehículos corresponden a los mercados indicados.

## Seleccionar en Steerline

Ejecute `STLN BIBLIOTECA` para listar los perfiles y `STLN BIBLIOTECA <id>` para seleccionar uno. La lista agrupa las fichas comerciales por tipo y muestra el mercado de cada versión. Las fichas están en [la biblioteca del motor](../crates/steerline_engine/vehicles).

## Vehículos

| Tipo | Vehículo | Mercado | Largo (m) | Batalla (m) | Neumático | Giro publicado | Fuentes |
| --- | --- | --- | ---: | ---: | --- | --- | --- |
| Automóvil | Toyota Aygo X 1,0 · aro 17 | Reino Unido | 3,7 | 2,43 | 175/65R17 | 4,7 m · radio de rueda | Toyota (GB) PLC, nota de prensa «The All-new Toyota Aygo X – a New Generation of Accessible Style and Fun» (05-11-2021) |
| Automóvil | Toyota Auris T2 · aro 15 | Reino Unido | 4,22 | 2,6 | 195/65R15 | 5,2 m · radio de rueda | Toyota (GB) PLC, nota de prensa «Auris: The New Toyota» (19-01-2007) |
| Automóvil | Toyota Corolla Hatchback 2023 · aro 16 | Reino Unido | 4,37 | 2,64 | 205/55R16 | 5,2 m · radio de rueda | Toyota (GB) PLC, Toyota Corolla Technical Specifications, edición 230120M (enero de 2023), pp. 3 y 4 |
| Automóvil | Toyota Corolla Touring Sports 2023 · aro 16 | Reino Unido | 4,65 | 2,7 | 205/55R16 | 5,2 m · radio de rueda | Toyota (GB) PLC, Toyota Corolla Technical Specifications, edición 230120M (enero de 2023), pp. 3 y 4; voladizo trasero, edición 250305 (marzo de 2025), p. 3 |
| Automóvil | Toyota Prius 2021 · aro 15 | Reino Unido | 4,54 | 2,7 | 195/65R15 | 5,1 m · radio de rueda | Toyota (GB) PLC, Prius Technical Specifications, ref. 210222M (febrero de 2021) |
| Automóvil | Toyota Yaris híbrido 2022 · aro 16 | Reino Unido | 3,94 | 2,56 | 195/55R16 | 5,2 m · radio de rueda | Toyota (GB) PLC, Toyota Yaris Technical Specifications, edición 220727M (julio de 2022) |
| Automóvil | Toyota GT86 2017 · aro 17 | Europa | 4,24 | 2,57 | 215/45R17 | 5,4 m · radio de rueda | Toyota (GB) PLC, nota de prensa «The 2017 Toyota GT86 (European media launch)» (20-01-2017) |
| Sedán | Toyota Camry 2,4 VVT-i · modelo 2002 | Reino Unido | 4,815 | 2,72 | 215/60R16 | 5,6 m · radio de rueda | Toyota (GB) PLC, nota de prensa «The All-New Toyota Camry» (02-11-2001) |
| SUV | Toyota RAV4 híbrido · aro 17 | Reino Unido | 4,6 | 2,69 | 225/65R17 | 5,5 m · radio de rueda | Toyota (GB) PLC, RAV4 Technical Specifications, edición 221026M (octubre de 2022) |
| SUV | Toyota C-HR 1,8 híbrido 2024 · aro 17 | Reino Unido | 4,362 | 2,64 | 215/60R17 | 5,5 m · radio de rueda | Toyota (GB) PLC, Toyota C-HR Technical Specifications, edición 231109 (noviembre de 2023) |
| SUV | Toyota Highlander híbrido 2021 · aro 20 | Reino Unido | 4,966 | 2,85 | 235/55R20 | 5,7 m · radio de rueda | Toyota (GB) PLC, Toyota Highlander Technical Specifications, ref. 210322M (marzo de 2021) |
| SUV | Toyota Land Cruiser 48V Invincible 2026 | Reino Unido | 4,925 | 2,85 | 265/60R20 | 6 m · radio de rueda; 6,4 m de carrocería | Toyota (GB) PLC, The Toyota Land Cruiser, dossier de prensa (febrero de 2026), p. 22 · Neumáticos: Toyota Schweiz, Land Cruiser 48V, Preise und Fakten (gültig ab 01.06.2026), p. 5 |
| Pickup | Ford F-150 XL Regular Cab 2024 · caja 6,5 pies | Estados Unidos | 5,31876 | 3,11912 | 245/70R17 | 41,2 pies (12,56 m) · diámetro entre bordillos | Ford Motor Company, 2024 Ford F-150 Technical Specifications, pp. 3, 4 y 7 |
| Pickup | Toyota Hilux HL3 4×4 doble cabina · aro 15 | Reino Unido | 5,255 | 3,085 | 255/70R15 | 6,2 m · radio de rueda | Toyota (GB) PLC, nota de prensa «Bigger and Better: The Toyota Hilux Moves ‘One Size Up’» (29-09-2005) |
| Furgón | IVECO Daily 42S Van 2026 · batalla 3,52 m | Australia | 6,118 | 3,52 | 235/65R16 | 12,794 m · diámetro entre bordillos | IVECO Trucks Australia, Daily Van 42S, 50C & 70C, ficha técnica (05/2026) |
| Furgón | IVECO Daily 42S Van 2026 · batalla 4,10 m | Australia | 7,283 | 4,1 | 235/65R16 | 14,616 m · diámetro entre bordillos | IVECO Trucks Australia, Daily Van 42S, 50C & 70C, ficha técnica (05/2026) |
| Camión | Hino 300 616 tolva corta · batalla 2,525 m | Australia | 4,76 | 2,525 | 185/85R16 | 9,6 m · diámetro entre bordillos; 10,8 m entre paredes | Hino Motor Sales Australia, 300 Series Tipper Range (HSMY20BTGTIPPERRANGE-0225), p. 2 |
| Camión | Hino 300 717 tolva ancha · batalla 3,43 m | Australia | 5,87 | 3,43 | 215/85R16 | 11,4 m · diámetro entre bordillos; 12,8 m entre paredes | Hino Motor Sales Australia, 300 Series Tipper Range (HSMY20BTGTIPPERRANGE-0225), p. 3 |
| Tractocamión | Hino 700 SS 2848 6×4 · batalla 3,988 m | Australia | 6,885 | 3,988 | 295/80R22.5 y 11R22.5 | 15,0 m · diámetro entre bordillos; 16,8 m entre paredes | Hino Australia, 700 Series SS 2848, ficha técnica HS700SS2848-0526, pp. 3 y 4 |
| Bus | Fuso Rosa SWB Deluxe · 22 plazas | Australia | 6,99 | 3,995 | 205/85R16LT | 12,6 m · diámetro entre bordillos | Fuso Australia, ficha técnica del Rosa SWB Deluxe |
| Bus | Fuso Rosa LWB Standard · batalla 4,55 m | Australia | 7,73 | 4,55 | 205/85R16LT | 14,2 m · diámetro entre bordillos | Fuso Australia, ficha técnica del Rosa LWB Standard |

Los buses urbanos homologados en la UE, de Irizar, Mercedes-Benz, IVECO, Heuliez, Bluebus y Volvo, tienen su documento: [fuentes-buses-ue.md](fuentes-buses-ue.md). También los del Reino Unido, de Alexander Dennis, de Mercedes-Benz y de Wrightbus, [fuentes-buses-reino-unido.md](fuentes-buses-reino-unido.md), y los de Italia, de Menarini, [fuentes-buses-italia.md](fuentes-buses-italia.md).

## Interpretación de las fichas

- Los ángulos son equivalentes cinemáticos derivados a partir del giro publicado. Ninguna de estas fichas dice en qué punto del neumático mide su radio de rueda o su diámetro entre bordillos (el radio es la mitad), así que ese radio se pone en el centro de la huella del neumático delantero exterior, a vía / 2 del eje del vehículo: ahí lo miden ISO 7457, SAE J695 y el ensayo japonés, y es la lectura que gira más abierto. Así el modelo puede girar más abierto que la ficha, nunca más cerrado. Las cifras europeas de Toyota repiten las de su catálogo japonés, medidas en ese punto (GT86 5,4 m, Land Cruiser 250 6,0 m, Prius 5,1 m), y el diámetro entre bordillos australiano del Hino 300 de cabina ancha, 11,4 m, es el doble de su radio japonés de 5,7 m. SAE distingue ambas mediciones del giro entre muros (SAE J695, *Turning Ability and Off-Tracking – Motor Vehicles*, revisión de enero de 2024).
- El ancho nominal de sección se toma de la medida de neumático publicada. Los cuatro perfiles de Hino y Fuso llevan ruedas traseras gemelas. En cada lado su par se representa por una huella efectiva cuya anchura se aproxima con el ancho exterior de la carrocería y la vía trasera. Esta aproximación y la medida individual figuran en sus fichas.
- El Hino 700 SS 2848 publica también el diámetro de giro entre paredes (16,8 m). Con el diámetro entre bordillos leído en el centro de la huella rige ese radio, porque da el ángulo menor: el centro de la rueda delantera exterior pasa a 7,500 m, su borde a 7,625 m y la esquina de la planta rectangular a 8,498 m, por fuera de su radio entre paredes de 8,400 m. Su voladizo trasero se mide desde el centro del tándem (largo − voladizo delantero − batalla = 1,497 m); la cota ROH de 835 mm de la ficha parte del último eje y da la separación de 1,324 m entre los ejes traseros, que solo se dibuja. Ancho: el de la cabina, 2,490 m; sobre las ruedas traseras mide 2,470 m. Altura: 3,015 m con el techo estándar (3,720 m con el techo alto).
- Los dos Hino 300 publican también su diámetro entre paredes, 10,8 y 12,8 m, y el Land Cruiser su radio de carrocería, 6,4 m. Rige el giro de la rueda leído en el centro de la huella: la esquina delantera de la planta rectangular pasa por fuera de esos radios, a 5,565, 6,599 y 6,625 m.
- La altura de la F-150 es la de su cabina («Cab height» en la ficha).
- En los dos IVECO se conserva el voladizo trasero impreso (1,541 y 2,126 m). La suma de voladizo delantero, batalla y voladizo trasero excede en 31 mm el largo total que imprime la ficha, y el modelo toma la suma, el lado ancho. El eje trasero lleva rueda simple («Single rear wheel» en la ficha), con el mismo ancho de 235 mm que el delantero. Los Hino derivan el voladizo trasero porque la ficha no lo publica por separado.
- El contorno de cálculo de la huella es una aproximación rectangular sin espejos. Consulte las [vistas en planta](vistas-en-planta.md) para la representación gráfica de la carrocería. Las fuentes publican radios de rueda, no grados físicos del neumático interior y exterior. Para una maniobra de obra que dependa de holguras pequeñas, se deben contrastar las cotas y el giro con la versión y carrocería que se usará efectivamente.
