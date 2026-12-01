# Movimiento de tierras, vialidad y minería subterránea (Lote 3)

## 11. Caterpillar 950 GC · Cargador frontal articulado (`ficha-cargador-cat-950gc`)

Cargador mediano sobre neumáticos 23,5-25 L3 con cucharón de uso general de 3,10 m³ y cuchilla empernada, en la versión Global, la que Cat ofrece en Latinoamérica. La articulación central tiene la unión a media batalla, a 1,650 m de cada eje, y un giro pleno de 38°: Steerline dibuja los dos bastidores, cada uno con su eje fijo, doblados en la unión. Caterpillar, *950 GC Wheel Loader Technical Specifications (Global)*, AEXQ2511-03 (7-2024), pp. 2, 4, 5 y 7.

| Medida | Valor | Referencia / Derivación |
|---|---:|---|
| Largo con cucharón / Ancho del cucharón / Alto al tubo de escape | 8,238 / 2,927 / 3,596 m | Techo de la cabina ROPS a 3,458 m. La versión Tier 4 Final de Norteamérica y Europa (AEXQ2457) mide 8,292 m de largo y 3,458 m de alto |
| Batalla / FOH / ROH | 3,300 / 2,937 / 2,001 m | FOH = 8,238 − 3,300 − 2,001 m |
| Unión de la articulación | 1,650 m detrás del eje delantero | `articulated-symmetric` con `joint = 1,650 m`; eje trasero a la unión 1,650 m |
| Trocha / Sección / Ancho sobre neumáticos | 2,193 / 0,597 / 2,790 m | Ancho sobre neumáticos con carga, sobre su abultamiento (p. 5; sin carga, 2,778 m); trocha = 2,790 − 0,597; sección nominal de 23,5 pulgadas |
| Radio al exterior / al interior de los neumáticos | **6,164 m** / **3,419 m** | `max_steer = 0,351556 rad`: el centro de cada eje gira en 4,7915 m, a medio camino entre los dos radios, con 38,0° entre bastidores. Los radios difieren en 2,745 m; con los 2,790 m sobre neumáticos, estos pasan a 6,1865 y 3,3965 m, 0,0225 m más allá de cada radio |
| Círculo libre con el cucharón en acarreo / Radio al contrapeso | **13,819 m** (`CLEARANCE`, radio 6,9095 m) / 6,190 m | La esquina del cucharón pasa a 6,9102 m y la cola, a todo el ancho, a 6,567 m. Con los neumáticos exteriores sobre 6,164 m, los bastidores formarían 38,2° y la esquina pasaría a 6,890 m, dentro del círculo libre |

## 12. Caterpillar 745 · Camión articulado 6×6 ADT (`ficha-dumper-cat-745`)

Camión articulado («Articulated Dump Truck») de tres ejes 6×6 y 41 toneladas de carga útil. Gira solo por la articulación entre el bastidor delantero (cabina y eje delantero) y el trasero (tolva y tándem); ningún eje tiene dirección propia. Caterpillar, *745 Articulated Truck Technical Specifications* AEXQ3096-03 (06-2025), «Dimensions» (p. 4) y «Turning Circle» (p. 5).

| Medida | Valor | Referencia / Derivación |
|---|---:|---|
| Largo / Ancho total / Alto | 11,432 / 3,801 / 3,762 m | Ancho sobre los espejos; tolva 3,422 m, guardabarros 3,370 m. Con la compuerta trasera opcional, 11,559 m de largo (no se modela) |
| Frente a eje delantero / Eje delantero a eje medio / Eje medio a eje trasero / Eje trasero a cola | 3,418 / 4,590 / 1,966 / 1,458 m | La cota de 4,590 m llega al eje medio: eje equivalente en el centro del tándem a 3,418 + 4,590 + 0,983 = 8,991 m (batalla 5,573 m); voladizo trasero 0,983 + 1,458 = 2,441 m |
| Vía / Neumático | 2,687 / 0,813 m | 29,5R25; ancho máximo cargado sobre neumáticos 3,500 m: 3,500 − 2,687 = 0,813 m |
| Unión de la articulación | 1,40 m detrás del eje delantero (4,173 m delante del centro del tándem) | No publicada: con el radio SAE, el radio interior de 4,413 m la sitúa a 1,40 m (neumático nominal de 0,749 m) o a 1,44 m (ancho cargado); se toma la menor, que mete más el tándem en la curva |
| Radio de giro SAE (al centro del neumático delantero exterior) / Radio libre exterior / Radio interior / Pasillo | **8,625** / **9,082** (`CLEARANCE`) / 4,413 / 5,917 m | Articulación de 45° a cada lado. El eje delantero gira entero con su bastidor: su centro recorre 8,625 − 1,3435 = 7,2815 m |
| Modelo de giro | `articulated-symmetric` con `joint = 1,40`, `max_steer = 0,610279 rad` (34,97°) | asin(4,173 / 7,2815); da 45,1° de articulación. En giro estable: flanco exterior del neumático delantero a 9,0315 m (prueba `published_radius`), centro del tándem a 6,129 m, flanco interior de sus neumáticos a 4,379 m (por dentro de 4,413 m); los bastidores, con todo el ancho, barren de 4,229 a 9,798 m |

Antes de la unión declarada, el modelo era de un cuerpo con la unión a media batalla y medidas que no eran las de la ficha (largo 11,555 m, batalla 4,590 m al centro del tándem, voladizo delantero 2,980 m) y leía el radio SAE en el borde del neumático: el eje trasero no se metía en la curva, giraba 0,29 m más cerrado que la máquina en el eje delantero y, en un giro de 90° con el radio mínimo, dejaba fuera 15,3 m² de la huella real, hasta 0,74 m por el lado interior. Con la unión a 1,40 m, la huella del mismo giro cubre toda la de la máquina real.

## 13. Caterpillar 140 · Motoniveladora (`ficha-motoniveladora-cat-140`)

Motoniveladora vial con placa empujadora delantera, bastidor delantero en cuello de cisne, hoja vertedera de 12 pies (3,658 m), escarificador trasero y tándem motriz sobre neumáticos 17,5R25. Gira con las ruedas delanteras (50° a cada lado) y doblando el bastidor hasta 20° a cada lado en la articulación, 5,292 m detrás del eje delantero y 0,844 m delante del centro del tándem, que no tiene dirección; la cabina va delante de la articulación. Caterpillar, *140 Motor Grader Technical Specifications* AEXQ4601-00 (09-2026), «Operating Specifications» (p. 2), «Moldboard» (p. 5) y «Dimensions» (p. 8).

| Medida | Valor | Referencia / Derivación |
|---|---:|---|
| Largo / Ancho de la hoja / Alto | 10,297 / 3,658 / 3,476 m | De la placa empujadora a las uñas del escarificador bajado; hoja de 12 pies, la estándar (la de 14 pies mide 4,267 m); altura máxima con accesorios, sobre el techo de la cabina a 3,454 m |
| Batalla / FOH / ROH | 6,136 / 0,900 / 3,261 m | Batalla al centro del tándem, cuyos ejes distan 1,498 m. La ficha no acota el voladizo delantero: 0,90 m en su vista lateral. ROH = 10,297 − 6,136 − 0,900 m hasta las uñas; el bastidor trasero termina a 2,099 m del centro del tándem |
| Vía delantera / trasera / Neumático | 2,138 / 2,087 / 0,445 m | 2,583 m sobre los neumáticos delanteros (joystick, sin AWD); (2,532 − 1,642) / 2 = 0,445 m en el tándem, la sección del 17,5R25 |
| Radio de giro sobre los neumáticos delanteros exteriores | **7,5 m** | La ficha no dice si al borde o al centro del neumático: se lee al centro, la lectura que abre el giro (prueba `cat_140_puts_the_centre_of_its_outer_front_tyre_on_7_5_m`); el flanco, sobre la recta del eje del bastidor delantero, pasa a **7,6822 m** (prueba `published_radius`) |
| Modelo de giro | `articulated-front-steer` con `joint = 5,292 m` y `max_articulation = 0,349065 rad` (20°); `max_steer = 0,713358 rad` (40,872°) | Las ruedas delanteras giran en su bastidor y el bastidor se dobla en la unión; el centro de giro cae sobre la línea del tándem. A tope, el centro del eje delantero gira en (5,292 · cos 20° + 0,844) / sen(20° + 40,872°) = 6,659 m y el del tándem en 5,051 m: el centro del neumático delantero exterior pasa a 7,500 m, con la rueda interior a 47,69°, por debajo de los 50° de la ficha. Con el bastidor recto, el eje delantero gira hasta 9,377 m |

Un solo mando reparte el giro como se conduce una motoniveladora: con el bastidor recto giran solo las ruedas; cuando llegan a su tope, el resto lo da la articulación, y al soltar el giro se endereza primero el bastidor. Así, a cada radio la máquina articula lo menos posible, que es lo que deja el tándem más adentro de la curva: la huella nunca queda más angosta que la de la máquina conducida con el bastidor recto. Repartirlo en proporción, con las ruedas y la articulación a la par, doblaría el bastidor también en las curvas suaves: con el eje delantero en 9,4 m, el tándem pasaría 1,3 m más afuera que el de la máquina con el bastidor recto. Las ruedas y la articulación llegan juntas a sus topes en el giro mínimo. Hacia adelante, el bastidor delantero va con su eje sobre el recorrido y el trasero sigue a la unión como un remolque; en marcha atrás, el tándem va sobre la línea del clic y el bastidor delantero, con las ruedas a tope, se dobla hasta el giro estable de esa curva, sin saltar en las cúspides (pruebas en `frame_steer.rs`). Un recorrido más cerrado que el giro mínimo, como el de una transición rápida del volante al simular, dobla el bastidor más allá de su tope: esas posturas van en rojo, como las de un remolque que pasa su articulación máxima. Se dibujan los dos bastidores, en la planta, en el modelo 3D y en la huella: la cabina, que pasa 0,43 m detrás de la unión, va entera con el delantero, y el capó, el tándem y el escarificador, con el trasero.

En el giro mínimo, los dos bastidores, a todo el ancho de la hoja, barren de 3,206 a 8,646 m del centro de giro. La máquina real, en el giro más cerrado que admite la ficha (los 7,5 m al flanco del neumático delantero exterior, con la rueda interior a 51,4°), va de 3,379 m, el neumático trasero interior (la punta interior de la hoja pasa a 3,422 m), a 7,500 m: el modelo la cubre por dentro y por fuera (prueba `cat_140_sweeps_the_real_grader_band_and_less_than_its_counter_phase_body`). Con los 50° de la ficha la máquina abre más: 3,533 y 7,582 m. Lo que queda por fuera es la esquina delantera del rectángulo de cálculo, a todo el ancho de la hoja (`corner_chamfer = 0`): la placa empujadora real, de 1 m de ancho, pasa a 7,462 m.

Hasta el formato 14 de las trayectorias, Steerline no tenía este modo: la máquina era un cuerpo rígido en contrafase (`front_lock = 0,858964 rad`, `rear_lock = 0,226892 rad`, y `max_steer = 0,773500 rad` sin contrafase), cuyo contorno iba de 2,585 a 8,671 m, 0,79 m más adentro y 1,17 m más afuera que la máquina real. Las trayectorias guardadas antes llevan ese vehículo y se rehacen con él como antes (pruebas `old_cat_140_trajectories_recompute_with_their_counter_phase`, `editing_an_old_cat_140_trajectory_recomputes_as_before` y `simulating_an_old_cat_140_trajectory_gives_the_same_simulation`).

Antes, la ficha mezclaba medidas que no son de ninguna ficha del 140: largo de 10,322 m y alto de 3,363 m del 140 GC, radio de 7,8 m del 140 GC y del 140 anterior (AEXQ3193), batalla de 6,126 m, vía de 2,130 m y voladizos de 1,680 y 2,516 m. Leía el radio en el borde del neumático y llevaba el tándem a 20°: la rueda trasera interior pasaba 0,82 a 0,98 m por fuera de la de la máquina real, y el contorno, hasta 0,02 m por fuera de su punto más interior. La huella era más angosta que la real por dentro.

## 14. Epiroc Scooptram ST14 · Cargador minero subterráneo LHD (`ficha-minero-epiroc-st14`)

Equipo subterráneo «Load-Haul-Dump» de 14 toneladas métricas y bajo perfil (**2,550 m** sobre la cabina, 1,960 m sobre el capó trasero) para diseño de estocadas, cruzados y galerías mineras, con dos bastidores unidos por una articulación central que se pliega 44° a cada lado. Atlas Copco (hoy Epiroc), *Scooptram ST14 Technical specification* 9851 2350 01 o (08/2010).

| Medida | Valor | Referencia / Derivación |
|---|---:|---|
| Largo en acarreo / Ancho del balde W / Alto | 10,825 / 2,800 / **2,550 m** | Balde estándar de 6,4 m³; 2,640 m sobre neumáticos lisos 26,5 × 25 L5S (sección 0,673 m, trocha 1,967 m) |
| Batalla / FOH (T1) / ROH | 3,855 / 3,585 / 3,385 m | Articulación a 1,835 m del eje delantero y 2,020 m del trasero (`joint = 1,835`); cabina lateral izquierda sobre el bastidor trasero |
| Radios publicados a 44° | **7,106 m** (`CLEARANCE`) / 3,414 m | R7 106 a la esquina del balde, R3 414 por dentro del bastidor trasero |
| Modelo de giro | `max_steer = 0,433582 rad` | `articulated-symmetric` con unión: ejes a 4,808 m y 4,733 m, como la máquina real; neumático exterior 6,128 m, balde a escuadra 7,169 m, bastidor trasero por dentro 3,333 m |

La ficha vigente de la sucesora Scooptram ST14 S (Epiroc 9869 0234 01b) repite la articulación de 2 020 + 1 835 mm y 44°. A 42,5° esta geometría dejaría el neumático interior a 3,601 m, más afuera que el R3 414 publicado: una huella más angosta que la real por dentro. Con 44°, la huella dibujada contiene a la máquina real por fuera (7,169 ≥ 7,106 m) y por dentro (3,333 ≤ 3,414 m).

## 15. Caterpillar 320 · Excavadora hidráulica sobre orugas (`ficha-excavadora-cat-320`)

Excavadora hidráulica de 22 toneladas sobre orugas de acero con zapatas de triple garra de 600 mm, pluma HD Reach de 5,7 m, brazo HD R2.9B1 y balde HD de 1,19 m³, en la postura de transporte de la ficha: pluma bajada hacia adelante, brazo plegado bajo ella y balde recogido delante del carro. Gira con la diferencia de velocidad de sus orugas, sin ruedas orientables. Caterpillar, *320 Hydraulic Excavator Technical Specifications* AEXQ3755-01 (11-2025), «Dimensions» (p. 5); la ficha para Australia y Nueva Zelanda (AEXQ3756-01) trae las mismas cotas.

| Medida | Valor | Referencia / Derivación |
|---|---:|---|
| Largo / Ancho sobre zapatas / Alto | 9,530 / 2,980 / 3,160 m | Con pluma, brazo y balde montados, en la postura de transporte; lo más adelantado es el pie del brazo y lo más alto, la pluma con sus mangueras. Techo de la cabina 2,960 m; superestructura de 2,780 m de ancho |
| Radio de giro de cola / Eje de giro | 2,830 m / a media distancia entre las ruedas guía y motriz | Vista lateral acotada de la ficha. La cola del contrapeso es la del rectángulo de cálculo |
| Centros de rodillos / FOH / ROH | 3,650 / 4,875 / 1,005 m | Ejes del cálculo en la rueda guía (4,875 m) y la motriz (8,525 m). ROH = 2,830 − 1,825; FOH = 9,530 − 2,830 − 1,825. Oruga de 4,450 m, de 4,475 a 8,925 m |
| Trocha / Zapata | 2,380 / 0,600 m | 2,380 + 0,600 = 2,980 m |
| Modelo de giro | `skid-steer`, `max_steer = 0,992977 rad` (56,8934°) | Pivote sobre la oruga interior detenida: centro de giro a 1,190 m del eje, a media distancia entre las ruedas; δ = atan(1,825 / 1,190), redondeado hacia abajo |
| Giro mínimo del modelo (sin radio publicado) | **3,2424 m** al borde de la oruga exterior en la rueda guía (prueba `published_radius`) | Esquina delantera exterior 7,216 m; trasera exterior 3,898 m, por fuera del contrapeso real (3,568 m) |
| Contrarrotación, no representada | Pie del brazo 6,703 m; rectángulo 6,864 m; contrapeso 2,830 m | Giro sobre el eje de giro, a revisar aparte con esos radios |

La ficha no publica radio de giro en traslado: la máquina puede pivotar, con una oruga detenida, o contrarrotar, con ambas en sentidos opuestos alrededor del eje de giro. El modelo de deslizamiento de Steerline pone el centro de giro en la transversal a media distancia entre las ruedas guía y motriz, a (3,650 / 2) / tan δ del eje longitudinal, y admite δ menor que 80°: la contrarrotación necesitaría 90° y no se puede representar. Se modela el pivote, el giro más abierto de los dos: el centro de la oruga interior queda en el centro de giro y nada gira más cerrado que la máquina. Un giro sobre el propio eje de giro cabe en un círculo de 6,864 m de radio, con el contrapeso dentro de 2,830 m; si la maniobra lo requiere, se dibuja aparte.

Todo el largo se calcula con el ancho de las zapatas: la pluma, el brazo y el balde (1,200 m de ancho, p. 18) son mucho más angostos, y la superestructura mide 2,780 m. La cola del contrapeso real es un arco de 2,830 m en torno al eje de giro; las esquinas traseras del rectángulo, a √(2,830² + 1,490²) = 3,198 m de ese eje, lo contienen. Si el operador gira la superestructura con la máquina detenida, el contrapeso barre un círculo de 2,830 m de radio que sale 1,34 m por cada costado del carro: el barrido en traslado no lo incluye.

El centro de giro real no es fijo: se corre hacia donde carga más la máquina. En la postura de transporte, con los pesos de la ficha (p. 4) y la vista lateral, el centro de gravedad se estima a menos de 0,15 m del eje de giro, pero el terreno y la postura lo mueven. Con la rueda guía en un giro de 3,5 m de radio, si el centro real queda 0,1 m más atrás que el del modelo el lado interior del barrido entra unos 0,06 m más (0,08 m en un giro de 3,0 m y 0,11 m en uno de 2,5 m). Hacia afuera no hay pérdida: el pie del brazo y el contrapeso real quedan por dentro de las esquinas del rectángulo. Conviene dejar ese resguardo por dentro de las curvas cerradas.

Antes la ficha citaba un documento de Cat que no existe (AEHQ8177) y un «radio mínimo de giro delantero» de 3,170 m que ninguna ficha del 320 publica; con él fijaba δ = 1,027429 rad, un giro algo más cerrado que el pivote. Ponía las ruedas guía y motriz 0,255 m más adelante, con un voladizo delantero de 4,620 m: el pie del brazo real quedaba 0,255 m por delante del frente del rectángulo, y la cola de este, 0,255 m detrás del contrapeso. La altura de 3,100 m era la de la protección de cabina opcional, no la de la pluma (3,160 m).
