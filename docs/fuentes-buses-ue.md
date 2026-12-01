# Buses urbanos homologados en la UE: Irizar y Mercedes-Benz

Recopilado el 2026-12-01. Cuatro buses urbanos eléctricos homologados en la UE, con las medidas de las fichas de sus fabricantes, leídas en sus PDF:

- Irizar e-mobility, fichas técnicas del **Irizar ie bus 12 m** y del **Irizar ie tram 18 m**, en castellano (tres páginas cada una, sin fecha impresa); del ie tram, también el catálogo «Irizar e-mobility» de 2020, p. 38. Son la misma ficha que Irizar publica en otros idiomas («Este dato puede variar según la legislación de cada país»): su mercado es «Internacional».
- Daimler Buses, «THE eCITARO. Technical data and equipment at a glance.», la ficha internacional en inglés del **Mercedes-Benz eCitaro** (12 m, de 2 y 3 puertas) y del **eCitaro G** (18 m, de 3 y 4 puertas), pp. 2 a 6.

| Id | Vehículo | Largo | Ancho | Alto | Voladizos | Batallas | Giro publicado |
|---|---|---|---|---|---|---|---|
| `ficha-bus-irizar-ie-bus-12` | Irizar ie bus 12 m | 12,160 | 2,550 | 3,300 | 2,805 / 3,400 | 5,955 | «Diámetro de giro» 21,374 |
| `ficha-bus-irizar-ie-tram-18` | Irizar ie tram 18 m | 18,730 | 2,550 | 3,400 | 2,805 / 3,405 | 5,980 + 6,540 | «Diámetro de giro» 23,780 |
| `ficha-bus-mercedes-benz-ecitaro` | Mercedes-Benz eCitaro | 12,135 | 2,550 | 3,400 | 2,805 / 3,430 | 5,900 | «Track circle minimal» 17,058; «Turning circle» 21,214 |
| `ficha-bus-mercedes-benz-ecitaro-g` | Mercedes-Benz eCitaro G | 18,125 | 2,550 | 3,400 | 2,805 / 3,430 | 5,900 + 5,990 | «Track circle minimal» 19,160; «Turning circle» 22,970 |

Medidas en metros, sin espejos. El voladizo trasero del ie tram es 3,405 m: la ficha imprime 3.400 mm, pero sus cotas suman 18,725 m frente a los 18,730 m del largo, y el catálogo de 2020 imprime 3.405 mm; se toma el largo, el mayor.

## El anillo legal de la UE

Todo autobús homologado en la UE debe poder girar 360°, a ambos lados, entre dos círculos concéntricos de 12,50 m y 5,30 m de radio, con su punto delantero más exterior guiado sobre el exterior:

- Directiva 96/53/CE del Consejo, de 25 de julio de 1996 (DO L 235 de 17.9.1996), anexo I, punto 1.5, p. L 235/65;
- Reglamento de Ejecución (UE) 2021/535 de la Comisión, de 31 de marzo de 2021 (DO L 117 de 6.4.2021), anexo XIII, parte 2, sección C (vehículos M2 y M3), puntos 7.1, 7.3.1 y 7.3.2, pp. L 117/140 y L 117/141. Da las disposiciones de aplicación del Reglamento (UE) 2019/2144, de seguridad general (el «GSR2» que declaran las fichas de Irizar);
- Reglamento n.º 107 de la CEPE [2018/237] (DO L 52 de 23.2.2018), anexo 11, puntos 3.4.1 y 3.4.1.1, p. L 52/113.

En la biblioteca el anillo **limita el lado seguro** de un bus de fabricante homologado en la UE: ninguna lectura de su ficha puede hacerlo girar más abierto que lo que la ley permite. Lo mismo vale para un bus homologado en Gran Bretaña, que exige el mismo anillo (Road Vehicles (Construction and Use) Regulations 1986, reg. 13, y la versión británica del Reglamento (UE) n.º 1230/2012; ver [`fuentes-buses-reino-unido.md`](fuentes-buses-reino-unido.md)). Los vehículos de diseño de las normas son envolventes de proyecto, no vehículos homologados, y quedan fuera.

- Si la lectura del lado seguro de un diámetro ambiguo deja la esquina delantera exterior más allá de 12,50 m, el giro se limita al anillo: la esquina pasa por 12,50 m, el giro más abierto que la ley permite. (La otra lectura posible, el diámetro en la carrocería, gira mucho más cerrado.)
- El anillo no mueve una medida: un valor medido en el dibujo del fabricante, como una articulación, queda en su medida, redondeada hacia el lado seguro. El modelo es un rectángulo de esquinas vivas, y el bus real guía sobre 12,50 m su frente redondeado, un giro más abierto: un modelo hecho con una medida así puede entrar en 5,30 m con su esquina guiada sobre 12,50 m sin que el bus real entre.

La prueba `crates/steerline_engine/tests/eu_ring.rs` lo comprueba en los cuatro: a giro máximo, la esquina delantera exterior queda dentro de 12,50 m (con 1 mm de holgura, la del redondeo del ángulo), y con esa esquina guiada sobre 12,50 m ningún punto de ninguna unidad entra en 5,30 m, salvo en el ie tram, cuyo modelo entra por su articulación medida (ver abajo) y en el que solo se comprueba el radio exterior.

## Lo que la biblioteca deriva o supone

- **Irizar: el giro, limitado por el anillo.** Su ficha da un solo «Diámetro de giro», sin decir qué traza. Leído en el centro de la huella de la rueda delantera exterior, la lectura que gira más abierto, la esquina delantera exterior pasaría a 12,577 m (12 m) y a 13,634 m (18 m) del centro de giro, fuera del anillo. El giro se limita a él: 37,927° en el ie bus y 38,134° en el ie tram, con la esquina sobre 12,50 m. Leído en la carrocería daría 50,859° y 41,592°. En el ie bus, el diámetro publicado queda entre el centro de la huella del modelo (10,598 m) y el borde de su rueda (10,723 m); en el ie tram, el diámetro solo cabe leído en la carrocería, por dentro de los 12,50 m del modelo.
- **eCitaro: el círculo de la huella.** Daimler da el círculo de la huella («Track circle minimal», el Spurkreis) y el de la carrocería («Turning circle», el Wendekreis). El de la huella se lee en el centro de la huella de la rueda delantera exterior y gobierna: da el ángulo menor, 49,190° y 42,304° (de la carrocería saldrían 50,954° y 43,502°), y con él la esquina pasa a 10,786 m y 11,660 m, por fuera de los círculos de la carrocería y dentro del anillo.
- **Vías y neumáticos.** Ninguna de las fichas publica vías, y la de Irizar tampoco neumáticos. La vía delantera se toma a ras del costado (neumático de 0,30 m en Irizar; de 0,32 m en el eCitaro, de su opción más ancha, 315/60 R 22,5), para que la traza de la rueda no quede más angosta que la real. Como el ángulo del eCitaro sale menor con una vía más angosta, se calcula con la más angosta razonable: la del O 500 U de Mercedes-Benz de la biblioteca a la misma distancia del costado, 2,129 m, como se hizo con el Yutong E9. Ninguna ficha dice si los ejes traseros llevan ruedas dobles: se suponen dobles, la huella más ancha, con el par del O 500 U (0,640 m, con su borde exterior en el costado).
- **La articulación de los de 18 m.** Ninguna ficha publica dónde está. Se mide a escala en el dibujo del propio fabricante:
  - eCitaro G: en la vista lateral de la p. 2 (igual en la de la p. 3), con las dos batallas como escala (90,58 px por metro), el centro del fuelle queda 1,82 m detrás del eje medio; se toma 1,80 m, redondeada hacia el eje medio, que cierra más la unidad trasera hacia el centro del giro (lado seguro). Las carrocerías terminan y empiezan a 1,05 y 2,60 m del eje medio (medidas: 1,02 y 2,63 m), alargadas. Con la esquina guiada sobre 12,50 m, el lado interior de la unidad trasera pasa a 5,43 m, fuera de los 5,30 m.
  - ie tram: en el primer plano de butacas de la p. 3, un dibujo vectorial a escala (15,268 pt por metro, del largo de 18,730 m), el disco de la plataforma de la articulación está centrado 1,882 m detrás del eje medio, y las carrocerías terminan y empiezan a 0,84 y 2,47 m (se toman 0,85 y 2,45 m). Se toma la articulación de 1,88 m, redondeada hacia el eje medio (lado seguro). Con ella y la esquina guiada sobre 12,50 m, el lado interior de la unidad trasera del modelo pasa a 5,04 m, dentro de los 5,30 m. No entra el bus real: guía sobre 12,50 m su frente redondeado, un punto más adentro que la esquina viva del modelo, un giro más abierto. En el eCitaro G, cuya ficha publica el ancho de su corona según la BOKraft (6,791 m, radio interior de 5,709 m), el modelo pasa así 0,28 m más adentro que el bus. El anillo no mueve la medida.
- **Ángulo de articulación:** ninguna ficha da un tope, así que no se fija. **Esquinas:** vivas (chaflán 0).

## Cómo se comprueban

- `crates/steerline_engine/tests/published_radius.rs`: los eCitaro ponen el centro de la huella de la rueda delantera exterior en su círculo de la huella, con la vía más angosta razonable (con la del archivo pasa 3,7 y 4,0 cm por fuera), y su esquina por fuera del círculo de la carrocería; los Irizar (`RING_CAP`) ponen la esquina sobre 12,50 m, por fuera de su diámetro publicado leído en la carrocería.
- `crates/steerline_engine/tests/eu_ring.rs`: el anillo, en los cuatro (en el ie tram, solo el radio exterior), y que las articulaciones medidas quedan en su medida.

## Lo que falta

- **La vía y los neumáticos** de los cuatro, y **qué traza el diámetro de Irizar**: habría que pedírselos a los fabricantes.
- **La posición de la articulación y su ángulo máximo** en los de 18 m: son medidas en el dibujo del fabricante, no cotas publicadas.
