# Buses urbanos de Japón

Recopilado el 2026-12-01. Siete buses urbanos de piso bajo, con las medidas de los documentos de sus fabricantes, leídos en sus PDF:

- Isuzu Motors, el 主要諸元表 (la tabla de datos principales) y el 主要図面 (los planos acotados), una página cada uno y sin fecha ni código impresos, de los buses de línea diésel **Isuzu Erga** 2WG-LV290N5 (batalla de 5,3 m) y 2WG-LV290Q5 (6,0 m), del **Erga Mio** 2WG-LR290J6 y del eléctrico **Erga EV** ZAC-LV828L1; y los 旋回軌跡図 (diagramas de giro, dibujados según JASO Z 006) de los LV290N5, LV290Q5 y LR290J6. El 主要図面（mm） del Erga EV trae, bajo las vistas del bus y sus plantas de asientos, el recuadro «アプローチ/デパーチャアングル＆タイヤ切角», con su radio mínimo, su ancho de calzada en un giro de 90° y las tiradas de sus ruedas.
- Mitsubishi Fuso Truck and Bus, el catálogo del **Aero Star** de la gama 2PG- (8TC5SF6A4S23B, diciembre de 2023): su 主要諸元表 (pp. 20 y 21), su 環境仕様表 (p. 22) y sus planos (p. 23), de los de piso bajo 2PG-MP38FKFW (batalla K, 4,995 m) y 2PG-MP38FMFW (batalla M, 5,55 m). Las páginas son las de su numeración impresa: el PDF del catálogo trae dos por página, las 20 y 21 en su página 11 y las 22 y 23 en la 12.
- Toyota, la hoja «トヨタ SORA 主要諸元表» del **SORA** ZBC-YV828LA, de pila de combustible (dos páginas con el 主要装備一覧表, sin fecha impresa). Lo fabrica Hino («製造事業者：日野自動車株式会社»).

Son documentos del mercado japonés: su mercado es «Japón».

| Id | Vehículo | Largo | Ancho | Alto | Voladizos | Batalla | Vías | Neumáticos | Radio mínimo | Ángulo |
|---|---|---|---|---|---|---|---|---|---|---|
| `ficha-bus-isuzu-erga-lv290n5` | Isuzu Erga 2WG-LV290N5 | 10,430 | 2,485 | 3,105 | 2,300 / 2,830 | 5,300 | 2,065 / 1,820 | 275/70 R 22,5 | 8,3 | 44,704° |
| `ficha-bus-isuzu-erga-lv290q5` | Isuzu Erga 2WG-LV290Q5 | 11,130 | 2,485 | 3,105 | 2,300 / 2,830 | 6,000 | 2,065 / 1,820 | 275/70 R 22,5 | 9,3 | 44,653° |
| `ficha-bus-isuzu-erga-mio-lr290j6` | Isuzu Erga Mio 2WG-LR290J6 | 8,990 | 2,300 | 3,105 | 1,810 / 2,780 | 4,400 | 1,945 / 1,695 | 245/70 R 19,5 | 7,6 | 40,105° |
| `ficha-bus-isuzu-erga-ev-lv828l1` | Isuzu Erga EV ZAC-LV828L1 | 10,590 | 2,500 | 3,330 | 2,370 / 3,230 | 4,990 | 2,070 / 1,860 | 275/70 R 22,5 | 7,9 | 44,434° |
| `ficha-bus-toyota-sora-yv828la` | Toyota SORA ZBC-YV828LA | 10,590 | 2,500 | 3,440 | 2,370 / 3,230 | 4,990 | 2,070 / 1,860 | 275/70 R 22,5 | 7,9 | 44,434° |
| `ficha-bus-fuso-aero-star-mp38fkfw` | Mitsubishi Fuso Aero Star 2PG-MP38FKFW | 10,705 | 2,490 | 3,120 | 2,460 / 3,250 | 4,995 | 2,065 / 1,815 | 275/70 R 22,5 | 8,3 | 41,751° |
| `ficha-bus-fuso-aero-star-mp38fmfw` | Mitsubishi Fuso Aero Star 2PG-MP38FMFW | 11,260 | 2,490 | 3,115 | 2,460 / 3,250 | 5,550 | 2,065 / 1,815 | 275/70 R 22,5 | 9,2 | 41,356° |

Medidas en metros, sin espejos; los voladizos llegan a los extremos de los parachoques. Los Isuzu los suman en la cadena de cotas de sus planos (en el Erga, 0,025 + 2,275 y 2,740 + 0,090 m), y Mitsubishi Fuso los da sin los parachoques y el largo de cada parachoques aparte (2,420 + 0,040 y 3,190 + 0,060 m). Las vías traseras son las de los centros de los pares de ruedas dobles; el ángulo es el de dirección equivalente a baja velocidad del archivo.

## El radio de la homologación japonesa

Los siete documentos dan el radio mínimo de giro (最小回転半径) que el fabricante declaró en la homologación de tipo japonesa: Isuzu y Toyota lo dicen al pie de sus tablas (el valor de la solicitud de homologación de tipo, «型式指定申請書の数値» o «…の届出値»; el SORA y el Erga EV lo dan también en la columna de los valores declarados del chasis), y Mitsubishi Fuso, al pie de la suya («国土交通省届出値», valor declarado al Ministerio). Ese ensayo, el de NALTEC (método TRIAS 06-001-01, apartados 2.1, 3.1 y 4.3), mide un vehículo de tres o más ruedas a paso lento y con la dirección a tope, en el centro de la huella del neumático que queda más afuera, aquí el delantero exterior, y redondea el radio hacia arriba a la décima de metro.

Es la lectura que la biblioteca da por defecto a un radio que no dice dónde se mide, y la que gira más abierto: los siete se leen en el centro de la huella, sin margen, porque el radio real no pasa del publicado. Con ese ángulo, el centro de la huella de la rueda delantera exterior pasa sobre el radio publicado y su borde exterior, medio neumático por fuera.

La hoja del SORA y el 主要図面（mm） del Erga EV, en su recuadro «アプローチ/デパーチャアングル＆タイヤ切角», publican además las tiradas de las ruedas, «タイヤ切角（内側/外側）»: 53° y 39°. Con el ángulo que sale de 7,9 m, 44,434°, la rueda exterior gira atan(4,990 / 6,124533) = 39,17°, los 39° publicados en grados enteros. Leídos como 39,0° exactos, darían un radio de 4,990 / sen 39° = 7,929 m, que el ensayo redondearía hacia arriba a 8,0 m: el radio de 7,9 m da el ángulo menor que cabe en las dos cifras. La rueda interior real gira más que la del giro de Ackermann del modelo (53° frente a 50,91°), lo que no cambia la huella: su borde interior lo trazan el costado y las ruedas traseras interiores.

Ningún documento publica un radio de la carrocería: no hay círculo entre paredes que comprobar ni radio de esquina que corregir por un frente redondeado. Los diagramas de giro de Isuzu y las hojas del SORA y del Erga EV dan, en cambio, el ancho de calzada que pide un giro de 90° (所要道路幅, 直角カーブ所要道路幅): 6,0 m en el Erga de 5,3 m, 6,4 m en el de 6,0 m, 5,2 m en el Erga Mio y 6,0 m en el SORA y el Erga EV, con la advertencia de sumarle cerca de 1 m por los espejos. No son radios, y no entran en el cálculo.

## Lo que la biblioteca deriva o supone

- **El largo y el ancho del SORA y del Erga EV.** Sus hojas dan dos columnas: los valores declarados en la homologación del chasis, con un largo máximo de 10,590 m y un ancho máximo de 2,500 m, y el bus terminado de referencia, de 10,545 × 2,485 m. Se toman los máximos declarados, los mayores. La cadena de cotas de sus planos es la del bus de referencia (0,040 + 2,285 + 4,990 + 3,210 + 0,020 = 10,545 m): los 0,045 m que no tiene van al voladizo delantero, 2,370 m, donde abren más la trayectoria exterior del giro (a giro máximo, la esquina delantera exterior pasa 0,034 m más lejos del centro; en la cola, la esquina trasera exterior pasaría solo 0,021 m más lejos). El voladizo trasero queda en la cota del plano, 3,230 m. El diagrama de giro de Isuzu del ZAC-LV828L1 (旋回軌跡図, a 1:200 y sin fecha impresa) dibuja el bus con el largo de 10,545 m y las cotas 2,325, 4,990 y 3,230 m, las del bus de referencia.
- **Las alturas.** En los Isuzu diésel, la de su tabla, marcada ☆ como valor de diseño de Isuzu. En el SORA y el Erga EV, la del bus de referencia, la única que dan: la columna de los valores declarados no da el alto. En el Aero Star, la mayor de las dos que da el catálogo, la del climatizador de techo de Mitsubishi Heavy Industries (3,120 y 3,115 m frente a 3,095 y 3,090 m con el otro).
- **Las ruedas dobles.** Los planos de Isuzu y de Toyota dibujan dos neumáticos a cada lado del eje trasero, y el catálogo del Aero Star da su tracción «2-4D (前2-後4駆動)»: dos ruedas delante y cuatro detrás. Sin la separación del par, su ancho es el ancho total menos la vía trasera (de 0,605 a 0,675 m), con el borde exterior en el costado.
- **Esquinas:** vivas (chaflán 0).
- **Tiempo de tope a tope:** ninguno lo publica, y todos son más cortos que el bus más corto de las láminas de Auckland Transport (11,3 m): no tienen un tiempo publicado (ver [fuentes-tope-a-tope.md](fuentes-tope-a-tope.md)).

## Los dibujos

En Japón se circula por la izquierda: los siete llevan sus dos puertas a la izquierda, la delantera, de dos hojas, delante del eje delantero (plegable en los Isuzu y el SORA, «前折», y deslizante en el Aero Star, «グライドスライド»), y la central, corrediza («引戸»), entre los ejes. Sus modelos 3D ponen las puertas, las ventanas y lo que llevan sobre el techo donde lo dibujan los planos de sus fabricantes, y sus vistas en planta, lo que llevan sobre el techo: el climatizador de los diésel, con la escotilla delantera de los Isuzu, y, en el SORA y el Erga EV, la cubierta delantera del techo (con los tanques de hidrógeno del SORA) y sus dos equipos de atrás. Los colores son los de las fotos de los fabricantes.

## Cómo se comprueban

`crates/steerline_engine/tests/published_radius.rs` los tiene en `AT_TYRE_CENTRE`: a giro máximo, el centro de la huella de la rueda delantera exterior pasa por el radio publicado, y su borde exterior, medio neumático por fuera, con hasta 1 mm de holgura hacia afuera.

## Buses que no entran

- **El Isuzu Erga Duo** (LX525Z1), el articulado de 18 m: Isuzu no publica dónde está su articulación, que el modelo de dos unidades necesita.
- **Los Hino Blue Ribbon, Rainbow y Blue Ribbon Z EV**, gemelos de los Isuzu: un archivo con el nombre de Hino necesita la ficha de Hino, que no se leyó.
- **Los Aero Star de un escalón** (MP35FK, MP35FM y MP35FP), con las medidas completas en el mismo catálogo: quedan para después.
- **Los BYD K8 y J6**: no se leyó ninguna ficha oficial con su radio de giro.
