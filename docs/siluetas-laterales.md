# Vistas laterales de Steerline

La vista lateral de un vehículo sale, por regla general, de su [modelo 3D](modelos-3d.md): la misma malla que muestra la vista 3D de la biblioteca y que `STLN 3D` pone en el dibujo, vista desde el costado izquierdo, con el frente a la izquierda y sin perspectiva. La vista de la biblioteca, la de `STLN SHEET` y el modelo 3D coinciden, y un cambio en el modelo 3D cambia también la vista lateral.

## Qué vista tiene cada vehículo

- **Con ficha de forma**, la vista es la de su modelo 3D, que sigue la ficha. Así son todos los vehículos de la biblioteca salvo uno.
- **El Mercedes‑Benz Unimog U 5023 con el VARUS de Schlingmann**, el único vehículo de la biblioteca sin ficha de forma, conserva su dibujo propio, también sin alturas, hasta que la tenga; con ella, su vista pasará a ser la de su modelo.
- **Los demás vehículos sin ficha de forma**, como uno propio, tienen por modelo 3D la carrocería genérica de su tipo, y su vista es la de ese modelo.
- **Sin altura en alguna unidad**, el vehículo no tiene modelo 3D propio.
  - La copia de un vehículo de la biblioteca, o de uno sin sus remolques, con su id y sus mismas unidades, como la que guarda una trayectoria de los formatos 1 a 9, toma para su vista las alturas de ese vehículo, sin guardarlas. Su vista sale del modelo 3D armado con las medidas de la copia, si ese modelo queda dentro de su largo, su ancho y su alto; con las medidas de la biblioteca, es la vista del vehículo de la biblioteca.
  - Cualquier otro vehículo, o la copia cuyo modelo no cabe, se dibuja según su tipo (automóvil, bus, camión, tracto con semirremolque o bus articulado), con sus voladizos y sus ejes, de su frente a su cola: una rueda que no cabe en su unidad se dibuja más chica, y ningún guardabarros pasa de ella.

## Cómo se genera

- Las unidades van donde las pone el vehículo recto: cada una a su largo, con sus voladizos y el enganche de la anterior.
- Se dibujan las aristas que muestra el modelo 3D (pliegues, bordes de color y líneas de la carrocería; no las que separan dos caras casi coplanares, que OCS tampoco dibuja) y el contorno aparente: donde una superficie se dobla sobre sí misma vista de lado o una cara queda de canto, como el borde del techo.
- Se quitan las líneas ocultas: lo que tapa una cara que está por delante. Una arista no la tapan las caras que la contienen, aunque no sean planas.
- Un tramo repetido (el de dos mallas que se tocan o el de los dos costados) se dibuja una vez. Los tramos se unen en polilíneas largas: donde se juntan varios, siguen de largo los que van más derechos. Los que siguen una circunferencia, como un paso de rueda o un foco redondo, pasan a ser arcos si sus vértices van a pasos parejos y cada arco se aparta a lo más 2 mm de su cuerda; ninguno baja del suelo. Una polilínea suelta de menos de 1 cm no se dibuja.
- Las ruedas son círculos sobre cada eje dibujado, apoyados en el suelo, al radio de la rueda del modelo: el neumático y, de los anillos de su llanta, el mayor y, salvo en los automóviles, el menor (el cubo). Rayos, ranuras y tuercas siguen el modelo.
- La vista trae aparte el contorno aparente (lo que tiene vehículo a un solo lado, también los arcos de los pasos de rueda), que la vista de la biblioteca repasa más grueso. La ficha dibuja solo los trazos: unos cientos de entidades en el vehículo más detallado.
- La vista llega al alto publicado del vehículo, como su modelo 3D.

Armar el modelo toma hasta unas décimas de segundo, así que la vista se genera una vez por vehículo (con sus medidas) y se guarda mientras OCS está abierto. Al cargar el complemento, las vistas de la biblioteca se preparan en segundo plano (en un segundo y medio, más o menos), y la biblioteca las muestra sin esperar.

## Grupos de ejes

En la vista lateral de los vehículos de norma con eje doble o triple, cada rueda visible va alrededor del eje equivalente que usa el cálculo, como en la planta. Cuando la separación física no se publica, se representa con 1,22 m según la referencia de dibujo del WB‑62 ([fuentes de los vehículos normativos](fuentes-vehiculos-norma.md)). En los de la Norma 3.1-IC va a las distancias de su tabla; en los de Corea, a 1,05 m, medidos a escala en la figura de su comentario, y en los de México, a las que acotan las figuras de su manual: 1,28 m en el tándem de los tractos y 1,22 m en los demás; donde no la acotan (en el camión C, en el primer semirremolque de los dobles y en el antetren), se suponen los mismos 1,22 m. En el B4-1 y el T3S2S2 del DG-2018 va a las distancias medidas a escala en sus figuras: 1,70 m en el par delantero del B4-1 y 1,66 m en el trasero (Figura 202.19, p. 50), y 1,50 m en los tándem del T3S2S2 (Figura 202.43, p. 78); el T3S2S1S2, que el manual no dibuja, lleva los del T3S2S2. En los de Brasil va a las que acotan las figuras del IPR 740: 1,22 m en el tándem del OR, 1,25 m en el del semirremolque del CG y en el del primer semirremolque del BT7, y 1,24 m en el eje triple del primer semirremolque del BT9 y del BTL; en los demás grupos (los tándems de los tractos y del segundo semirremolque del BT7, y los ejes triples del CA y de los segundos semirremolques del BT9 y del BTL) se suponen 1,25 m en los tándems y 1,24 m en los ejes triples. En los de Australia va a las que acotan las figuras de la AP-G34-23 de Austroads: 1,00 m en el tándem del remolque del automóvil, 1,40 m en el del bus articulado y en el del tracto del tritrén, 1,25 m en los ejes triples del tritrén y 1,30 m en los demás grupos. En los de Nueva Zelanda va a las que acotan las figuras de la RTS 18: 1,40 m en los tándems del camión rígido grande y del tracto, 1,30 m entre los cuatro ejes del semirremolque y 1,35 m entre el eje motriz y el de arrastre del bus de turismo. En el semirremolque y en el bus, el eje equivalente no va en el centro de su grupo: 1,55 m detrás del primer eje del semirremolque, a los 9,4 m del pivote que fija la RTS 18, y 0,95 m detrás del eje motriz del bus, donde lo ponen sus láminas ([fuentes de los vehículos normativos](fuentes-vehiculos-norma.md)). En los de Suecia va a las que acotan las figuras de la VGU, y a 1,30 m donde no las acotan: 1,30 m en los tándems motrices (1,40 m en el quitanieves y en el tren de 34,50 m), con el eje equivalente donde lo pone la norma, más cerca del primero, salvo en el quitanieves; 0,70 m en la casa rodante, 1,50 m en el remolque del tractor agrícola, 1,33 m entre los cuatro ejes de la cama baja y, en el semirremolque del medio del tren de 34,50 m, 1,30 m entre sus dos ejes fijos y 1,74 m de ahí al tercero. En los de Finlandia, a 1,37 m, medidos a escala en la figura del camión modular, salvo el remolque de este, a 1,80 m, y el último eje del semirremolque del conjunto de 34,50 m, a 1,76 m del tercero; en ese semirremolque y en su remolque, el eje equivalente va donde lo acota la guía, en el punto medio de los dos primeros ejes, con los demás detrás. En los de Polonia, a las que dibujan sus láminas: 1,26 m en los camiones, 1,30 m en el bus de tres ejes y 1,27 m en el eje triple del semirremolque. En los de Noruega, a las del DWG de sus curvas de giro: 1,27 m en el camión, en los tres bogies del camión con remolque y en el bus, y 1,25 m en el tren modular; en el bus, el eje equivalente va en el primero de los dos, sobre el que gira la curva de la norma. En los de Taiwán, a 1,20 m: sus láminas acotan 0,60 m del centro del tándem del semirremolque a su último eje, y dibujan igual el del tracto del WB15. En el remolque casa rodante del P/T de AASHTO va a 0,76 m, medidos a escala en su figura (Figura 2-30, p. 2-83).

Las formas son las de las fichas de forma de los modelos 3D, con sus referencias. En los vehículos de norma son ilustrativas: representan la carrocería de la clase, el largo y la posición de los ejes que indica la norma. El alto es el publicado; la huella y el barrido en planta se calculan con los datos del vehículo, no con el dibujo.

## Uso desde la biblioteca

```rust
use steerline_engine::side_view::{side_view, Stroke};

let view = side_view(vehicle);
// view.length, view.height y los puntos de view.strokes están en metros.
// Stroke::Path entrega vértices (x, y, bulge) y un indicador de cierre.
// Stroke::Circle entrega un centro (x, y) y un radio.
// view.outline repite, aparte, los tramos del contorno del vehículo.
```

La coordenada X crece del frente hacia la cola y la Y hacia arriba desde el suelo. Para una vista en píxeles con origen superior, invertir Y y conservar la escala común en ambos ejes. El bulge es la tangente de un cuarto del ángulo del arco con el signo CAD. `STLN SHEET` convierte las mismas primitivas a polilíneas y círculos de OpenCADStudio para mantener la ficha y la vista previa sincronizadas.
