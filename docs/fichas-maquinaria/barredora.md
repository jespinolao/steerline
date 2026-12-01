# Barredora compacta Schmidt Swingo 200+

La Swingo 200+ permite estudiar el paso junto a una solera y el espacio libre entre dos muros. Schmidt publica ambos diámetros, tanto con dirección delantera como con dirección en los dos ejes. El voladizo del conjunto de cepillos influye en el espacio necesario junto al muro. Aebi Schmidt, ficha técnica Swingo 200+, 126_TFS_swingo-200 (10 de julio de 2026), pp. 1 y 2.

| Dimensión | Equipo de 2 cepillos | Equipo de 3 cepillos |
|---|---:|---:|
| Largo con el equipo indicado | 4,580 m | 5,090 m |
| Largo al quitar el tercer cepillo | No aplica | 4,090 m |
| Ancho del vehículo sin cepillos | 1,300 m | 1,300 m |
| Alto sin baliza | 1,990 m | 1,990 m |
| Distancia entre ejes | 1,820 m | 1,820 m |
| Trocha delantera / trasera | 1,073 / 1,073 m | 1,073 / 1,073 m |
| Neumáticos delanteros y traseros | 225/70 R15 | 225/70 R15 |
| Diámetro de los cepillos | 0,850 m | 0,800 m |
| Ángulo de dirección publicado, eje delantero / trasero | 48° / 24° | 48° / 24° |
| Ancho de barrido | 1,400–2,900 m | 1,800–2,200 m con dos cepillos, 2,600 m con el tercero |

### Círculos de giro

El diámetro **Ø** procede del fabricante. El radio **R** se calculó como Ø/2, conservando el mismo punto de referencia. Aebi Schmidt, ficha técnica Swingo 200+, p. 2, tabla «Steering».

| Dirección y referencia | Ø con 2 cepillos | R con 2 cepillos | Ø con 3 cepillos | R con 3 cepillos |
|---|---:|---:|---:|---:|
| Delantera, entre soleras | 6,350 m | 3,175 m | 6,350 m | 3,175 m |
| Delantera, entre muros | 8,400 m | 4,200 m | 8,300 m | 4,150 m |
| Ambos ejes, entre soleras | 4,750 m | 2,375 m | 4,750 m | 2,375 m |
| Ambos ejes, entre muros | 7,100 m | 3,550 m | 6,800 m | 3,400 m |

### Cálculo en Steerline

La biblioteca trae la versión de 2 cepillos: sus diámetros entre muros son los mayores en ambos modos de dirección, y los diámetros entre soleras son los mismos en las dos versiones. La ficha no acota los voladizos. En la vista lateral del folleto de producto de Aebi Schmidt, 126_PFS_swingo-200 (10 de julio de 2026), p. 5, foto central, con la batalla como escala, el frente de los cepillos queda 1,632 m delante del eje delantero y la punta de la tapa de la tolva, el punto más trasero, 1,136 m detrás del eje trasero: 4,588 m en total. Con los 4,580 m de la ficha repartidos en esa proporción, los voladizos derivados son 1,627 m adelante y 1,133 m atrás.

La ficha no dice en qué punto del neumático se miden los diámetros entre soleras: se leen al centro del neumático delantero exterior, la lectura que abre el giro. Con dirección en ambos ejes, los topes de 48° y 24° de la ficha llevan las ruedas de los dos ejes a un mismo centro de giro, 1,820·tan 48°/(tan 48° + tan 24°) = 1,2992 m detrás del eje delantero. El modelo usa esa relación entre los topes: tan(rear_lock)/tan(front_lock) = tan 24°/tan 48° = 0,4009.

| Modelo de giro | Valor | Resultado |
|---|---:|---|
| Dos ruedas directrices | `max_steer = 0,722398 rad` (41,390°) | Centro de giro en la línea del eje trasero, a 2,065 m del eje longitudinal. Centro del neumático delantero exterior a **3,175 m**, su flanco a 3,268 m. Esquina delantera a 4,388 m, por fuera de los 4,200 m entre muros (prueba `published_radius`) |
| Cuatro ruedas directrices (`counter-phase`) | `front_lock = 0,730025 rad` (41,827°), `rear_lock = 0,344473 rad` (19,737°) | Centro de giro 1,299 m detrás del eje delantero y a 1,452 m del eje longitudinal. Centro del neumático delantero exterior a **2,375 m**, su flanco a 2,486 m. Esquina delantera a 3,603 m, por fuera de los 3,550 m entre muros. Costado interior a 0,802 m (prueba `schmidt_swingo_200_turns_on_its_published_circles_about_the_published_centre`) |

Con el centro de giro donde lo ponen los topes publicados, la planta recorre la misma huella que la máquina para una misma trayectoria del eje delantero. Leídos en las ruedas interiores, los 48° y 24° darían giros más abiertos que los diámetros publicados: el centro del neumático exterior pasaría a 3,266 m con dirección delantera y a 2,592 m con ambos ejes. Gobiernan los diámetros publicados. Fuera del tope, la ficha no dice cómo sigue el eje trasero al delantero; el modelo mantiene la misma relación en todo el giro.

La planta es un rectángulo de 1,300 m, el ancho sin cepillos. Los cepillos de 0,850 m recogidos barren 1,400 m como mínimo, así que pueden asomar hasta unos 0,05 m por lado delante de la cabina. En el giro a tope la esquina delantera pasa 0,19 m (dos ruedas) y 0,05 m (cuatro ruedas) por fuera de los diámetros entre muros, que incluyen los cepillos. Con los cepillos extendidos para barrer, el ancho llega a 2,900 m y la planta no lo cubre.

Antes, los topes leían los diámetros entre soleras al flanco del neumático. El centro de los neumáticos pasaba a 3,083 y 2,264 m, por dentro de los radios publicados. Con ambos ejes, los topes de 42,99° y 22,72° no guardaban la relación de la ficha: el centro de giro quedaba 0,043 m más adelante, y para la misma trayectoria el costado interior pasaba 0,042 m por fuera del de la máquina. El voladizo delantero se había ajustado a 1,685 m para alcanzar el radio entre muros, con una cola de 1,075 m, 0,058 m más corta que la de la máquina.
