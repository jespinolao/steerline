# Vistas en planta de Steerline

La biblioteca permite elegir **Lateral** o **Planta**. La planta de los 134 vehículos incluidos muestra el largo y el ancho en la misma escala. Los modelos propios usan el dibujo de su tipo de carrocería y sus propias cotas (salvo con chaflán, ver abajo). El vehículo sin remolque («{nombre} (sin remolque)») se dibuja con la unidad delantera del vehículo del que sale.

La carrocería, las ruedas y el enganche se dibujan en la posición de cada unidad. Las posturas de la conducción y de **Simular** vienen del motor de giro. En el DWG, sus polilíneas quedan junto a la trayectoria, con la etiqueta de Steerline. **Ficha** dibuja la planta encima de la vista lateral, a la misma escala.

Todas las siluetas que dibuja Steerline son esta planta: la de cada clic, la de cada cúspide de la marcha atrás, las que **Estilo** agrega cada cierta distancia, las de **Simular** y las de la vista previa. El estilo de las siluetas (color, tipo de línea y grosor) se aplica a todas sus líneas, y las posturas que pasan el límite de articulación o en que el vehículo se pliega siguen en rojo. La huella y las trazas de las ruedas salen siempre de la geometría de cálculo, no del dibujo.

## Geometría del dibujo

- El frente, la cola y el ancho máximo de cada unidad coinciden con su ficha. Las ruedas toman la posición, vía y ancho de neumático del eje que genera las trazas de giro.
- Para un tándem o trídem se dibuja la disposición indicada en [Vistas laterales](siluetas-laterales.md). El centro del grupo coincide con el eje equivalente que usa el cálculo. El largo gráfico del neumático se toma de su diámetro nominal cuando la ficha publica su medida.
- Las curvas y detalles de carrocería son trazados gráficos. La huella de cálculo conserva el contorno conservador del motor, con el ancho, largo y los chaflanes declarados por unidad. Para evaluar holguras se usa esa huella. El ancho de carrocería de las fichas comerciales excluye los espejos.
- En veintiún vehículos de norma (`aashto-bus-12`, `aashto-su-12`, `dg2018-b2`, `dg2018-b3-1`, `dg2018-b4-1`, `mx-sct-c`, `cn-jtg-d20-camion`, el bus articulado `cn-jtg-d20-bus-articulado`, los tracto-semirremolques `aashto-wb-12`, `aashto-wb-19`, `aashto-wb-20`, `redevu-tracto-semirremolque`, `mx-sct-de-1890` y `mx-sct-de-1980`, el doble semirremolque `aashto-wb-20d`, los tractos con semirremolque y remolque `mx-sct-de-2545` y `mx-sct-de-2970`, la casa rodante `aashto-mh` y los vehículos con remolque `aashto-p-t`, `aashto-p-b` y `aashto-mh-b`) y, por 5 mm, en el Toyota RAV4 Hybrid, las ruedas dibujadas quedan por fuera del costado de la carrocería. Así son los datos de cálculo: la vía y el ancho de neumático ponen el borde exterior de la rueda donde se cumplen los radios publicados, y la planta no los acomoda dentro de la carrocería.
- Un vehículo propio con **chaflán de las esquinas** mayor que 0 se dibuja con su contorno de cálculo achaflanado, en vez del dibujo genérico de su tipo de carrocería; las ruedas y el enganche se dibujan igual.
- En los vehículos normativos, el dibujo representa la clase de carrocería. En el Mercedes-Benz O 500 U, la carrocería urbana se ilustra sobre las medidas de la ficha del chasis.
- En el P/T y el P/B de AASHTO, el automóvil se dibuja como camioneta, como en su modelo 3D: con la planta de la Ford F-150 de cabina simple, a las medidas del vehículo P, y con el largo (diámetro) de sus neumáticos 245/70R17, 0,775 m; su ancho es el del neumático del vehículo (`tyre_width`), 0,30 m. Ese largo cuenta también en la huella al girar en su lugar, que sale algo más ancha que la del vehículo P solo (0,66 m): del lado seguro.
- En el P/B y el MH/B de AASHTO, el remolque se dibuja con su bote, como en su modelo 3D: el casco de proa aguzada, la bañera, el parabrisas envolvente (de su pie a su borde superior, inclinado hacia la bañera) y el motor fuera de borda sobre la popa.
- En el semirremolque doble T3S2S2 del DG-2018, un tren doble B, el primer semirremolque se dibuja con su caja hasta 8,00 m de su frente y, detrás, el bastidor que lleva la quinta rueda del segundo, como en su modelo 3D: la caja termina 0,82 m antes del frente del segundo semirremolque.
- En el MH y el MH/B de AASHTO, la casa rodante se dibuja con frente de furgón, como en su modelo 3D: la nariz con sus faros, el pie y el borde del parabrisas y, sobre él, el techo, que se abre hasta la caja.
- En los siete buses japoneses, lo que llevan sobre el techo sigue los planos de sus fabricantes: el climatizador de los diésel, con la escotilla delantera de los Isuzu, y, en el Toyota SORA y el Isuzu Erga EV, la cubierta delantera del techo y sus dos equipos de atrás ([fuentes-buses-japon.md](fuentes-buses-japon.md)).
- En los tres buses de México, el Volvo Access lleva sobre el techo las tres salidas de emergencia y los tres domos que dibuja su ficha; el Volvo Procity, cuyo dibujo no muestra nada sobre el techo, y el Irizar ie tram 12 m, de techo liso, no llevan nada a la vista ([fuentes-buses-mexico.md](fuentes-buses-mexico.md)).

## Referencias

- [Fichas comerciales](fuentes-vehiculos-comerciales.md) y [vehículos de norma](fuentes-vehiculos-norma.md).
- Toyota Corolla Hatchback y Touring Sports: Toyota (GB) PLC, *Toyota Corolla Technical Specifications*, edición 230120M (enero de 2023). Toyota Hilux: Toyota (GB) PLC, nota de prensa «Bigger and Better: The Toyota Hilux Moves ‘One Size Up’» (29-09-2005). Ford F-150 2024: Ford Motor Company, *2024 Ford F-150 Technical Specifications*, p. 4.
- Hino 300: Hino Motor Sales Australia, *300 Series Tipper Range* (HSMY20BTGTIPPERRANGE-0225), pp. 2 y 3, con medidas de cabina y caja. IVECO Daily E6 42S: IVECO Trucks Australia, *Daily Van 42S, 50C & 70C*, ficha técnica (05/2026), con diagrama superior de la variante.

`PlanView::aligned` entrega las líneas en metros con el frente en el origen. Para una postura de giro, `PlanView::at` recibe las posturas de los ejes traseros de cada unidad y aplica su rumbo.
