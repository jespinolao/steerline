# Fuentes de medidas: buses de RED (Santiago)

Recopilado el 2026-11-13 desde fichas y documentos públicos. Los valores de esta página se toman de las fichas; ninguno está estimado, y lo que no se encontró dice «no encontrado». Cada medida lleva su fuente; «variante» indica que la ficha es de otro mercado y no está confirmada para la unidad chilena. Lo que la biblioteca de Steerline deriva de estas medidas o supone donde faltan (la vía, el ancho de neumático, el ángulo de dirección) va marcado como derivado o supuesto, con su regla, en el archivo de cada vehículo (`crates/steerline_engine/vehicles/`).

## Límites legales en Chile

Resolución N°1 de 1995, MTT, «Establece dimensiones máximas a vehículos que indica», texto vigente hasta la Res. 216 de 2014:

- ancho máximo 2,60 m (sin espejos);
- alto máximo 4,20 m;
- largo máximo: bus 13,20 m; bus articulado 18,00 m (las bases de licitación pueden fijar otro estándar).

Clases de bus por largo: Decreto Supremo N°122/1991 MTT, según el estándar de buses de DTPM (2017).

## Medidas por modelo (mm)

| Modelo | Clase | Largo | Ancho | Entre ejes | Voladizo del. / tras. | Vía del. / tras. | Giro publicado | Fuente | Calidad |
|---|---|---|---|---|---|---|---|---|---|
| Yutong E12 (ZK6128BEVG) | B2 | 12170 | 2550 | 6000 | 2740 / 3430 | 2153 / 1874 | diámetro 20 m en el catálogo de 2020 (19 m en la ficha en línea y en la EPD; referencia no indicada); ángulo de ruedas 53° / 43° | Yutong, catálogo «Modelo E12 de Yutong» (mayo, edición 2020), p. 18; ficha en línea del E12; EPD S-P-11376 (2023), p. 4 | ficha del fabricante; batería distinta a la chilena |
| Yutong E9 (ZK6890BEVG) | A1 | 8940 | 2420 | 4850 | 2000 / 2090 | no encontrado | diámetro ≤16 m, radio <8 m (referencia no indicada) | Yutong, ficha del E9, parámetros | ficha del fabricante; largo confirmado en certificado 3CV N°568 |
| Zhongtong LCK6122EVG | B1 | 11990 | 2540 | 6100 | 2640 / 3250 | no encontrado | no encontrado | Zhongtong, ficha del bus urbano eléctrico | ficha de exportación; código de Santiago no confirmado |
| Foton U12 SC (BJ6123EVCA) | B1 | 11850 | 2540 | 5800 | 2560 / 3490 | 2098 / 1840 | no encontrado | catálogo MIIT, BJ6123EVCA | variante China; hay otra variante MIIT con 5900 entre ejes |
| Foton U10 SC (BJ6105EVCA) | A2 | 10500 | 2500 | 5000 | 2380 / 3120 | 2100 / 1860 | no encontrado | catálogo MIIT, BJ6105EVCA | variante China |
| King Long 12 m eléctrico (XMQ6127AGBEV7) | B1 | 11980 | 2550 | 6000 | 2670 / 3310 | 2101 / 1860 | no encontrado | catálogo MIIT, XMQ6127AGBEV7 | modelo cercano; código de Santiago no publicado |
| BYD 12 m (K9) | B2 | 12200 | 2550 | 5900 | no encontrado | no encontrado | 44 ft (EE. UU., referencia no indicada) | BYD Europe, ficha del bus de 12 m | variante Europa |
| Volvo B8RLE 4x2 | B | 10100–12800 | — | 4500–7000 (según carrocería) | 2498–2598 / 3190 | 2068 / 1836 (con neumáticos 295/80R22.5) | ángulo de ruedas 53° (con 275/70R22.5) | Volvo Buses, hoja de datos B8R LE 4x2 Euro 6 (2020) | chasis; falta largo carrozado de Santiago |
| Mercedes-Benz O 500 U | B1 | 11787 | 2515 (vista frontal; 2464 en la vista trasera) | 5950 | 2487 / 3350 | 2094 / 1824 (atrás, entre los centros de las ruedas dobles) | diámetro 24,8 m de la esquina delantera y 21,0 m del neumático (sin decir en qué punto de él); ruedas dibujadas a 42° / 34° | Mercedes-Benz Camiones y Buses Argentina, ficha técnica O500U 1826/59 (febrero de 2022), p. 2, plano acotado del chasis | ficha del fabricante, O500U 1826/59 |
| Scania K280UB | B2 | 12500 (carrozado Caio) | — | no confiable | 2340–2700 / 3080–3290 | no encontrado | ángulo 53° | Scania, hoja K280 4x2 (Brasil, 2024) | incompleto |
| BYD B18 (B18C01) | C2 | 18150 | 2550 | 5300 / 6550 | no encontrado | no encontrado | no encontrado | BYD Europe, ficha del B18 | variante Europa; falta articulación |
| Scania K320UA | C | 18600 (carrozado Caio) | — | 3000 al eje medio + 6762 al trasero | 2340–2700 / 3080–3290 | no encontrado | ángulo 45° | Scania, hoja K320 6x2/2 (Brasil, 2024) | falta articulación |
| Mercedes-Benz O 500 UA | C | 18044 (chasis) | — | 5250 / 6700 | no encontrado | no encontrado | no encontrado | Mercedes-Benz, hoja O 500 UA 2938 Euro VI (México) | falta articulación |
| Volvo B8RLEA | C | no encontrado | | | | | | | sin hoja de datos |
| Zhongtong LCK6850EVG | A1 | no encontrado | | | | | | | sin datos |

## Vacíos

- Fuera de la ficha del O 500 U, que da el círculo de la esquina delantera, ninguna fuente dice a qué se refiere su radio de giro (entre muros, entre bordillos, esquina delantera o rueda exterior). Steerline lo lee en el centro de la huella de la rueda delantera exterior, la lectura que gira más abierto.
- Ningún articulado publica la posición de la articulación (del eje medio a la articulación y de la articulación al eje trasero).
- No hay fichas chilenas de los importadores (Foton, BYD, Mercedes-Benz, Scania).

## Documentos de las fichas

- Yutong E12: catálogo «Modelo E12 de Yutong» de Yutong Bus Co., Ltd. (mayo, edición 2020), p. 18; ficha en línea del E12 (ZK6128BEVG) y, para el alto, la del xE12, del mismo código de modelo; declaración ambiental de producto EPD S-P-11376 (2023), p. 4.
- Yutong E9: ficha y parámetros del modelo E9 de Yutong; largo chileno en el certificado de homologación 3CV N°568 (Yutong ZK6890BEVG).
- Mercedes-Benz O 500 U: ficha técnica O500U 1826/59 de Mercedes-Benz Camiones y Buses Argentina S.A.U. (fecha de impresión: febrero de 2022), de dos páginas: los ejes en la p. 1; la tabla «Chasis» (llantas, neumáticos y caja de dirección) y el plano acotado del chasis (vistas lateral, frontal y trasera, y planta con los círculos de giro) en la p. 2.
- Mercedes-Benz O 500 U, hoja brasileña: «Dados Básicos» del O500 U 1928/59 de Mercedes-Benz do Brasil (diciembre de 2025), de dos páginas. Da el mismo eje delantero, MB VO 4 / 39 CL 7,5, y la misma distancia entre ejes, 5,950 m, que la ficha argentina, con neumáticos 295/80 R 22,5 y dos círculos de giro, «Entre paredes Ø 24,0 m» y «Entre guias Ø 21,0 m». No cambia el O 500 U de la biblioteca, que sigue con la ficha argentina: da el giro del Eletra e-Bus Básico Piso Baixo, que se construye sobre este chasis ([fuentes-buses-brasil.md](fuentes-buses-brasil.md)).
- Mercedes-Benz O 500 UA 2938 Euro VI (México): hoja técnica de Mercedes-Benz Autobuses México.
- Zhongtong LCK6122EVG: ficha de exportación del bus urbano eléctrico de Zhongtong.
- Foton BJ6123EVCA y BJ6105EVCA; King Long XMQ6127AGBEV7: catálogo de vehículos del MIIT (China), fichas de cada código.
- BYD 12 m y BYD B18 (Europa): fichas de BYD Europe.
- Volvo B8R LE 4x2: Volvo Buses, hoja de datos *B8R Low Entry 4x2 Euro 6* (2020).
- Scania K280 4x2 y K320 6x2/2 (Brasil): hojas de chasis de Scania Brasil (2024).
