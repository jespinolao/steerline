# Minicargador y rodillo compactador

## Bobcat S650 · minicargador sobre neumáticos

Configuración de la ficha B-1963 de mayo de 2020, con motor Kubota V3307 iT4, neumáticos estándar y cucharón del plano. El equipo dirige variando la velocidad y el sentido de las ruedas de cada costado. El dato de giro que sirve para comprobar la maniobra corresponde al barrido del cucharón. Bobcat, *S650 Skid-Steer Loader* (B-1963, mayo de 2020), p. 2, plano A–Q y secciones de transmisión y equipamiento.

| Medida | Valor | Referencia en el plano |
|---|---:|---|
| Largo con cucharón / sin implemento | 3,474 / 2,754 m | G / F |
| Ancho del cucharón / sobre neumáticos | 1,880 / 1,832 m | N / Q |
| Altura de cabina | 2,065 m | B |
| Distancia entre ejes | 1,150 m | E |
| Trocha entre centros de rueda | 1,507 m | P |
| Radio con cucharón estándar | **2,106 m** | O, del centro de la máquina a la esquina exterior del cucharón en planta |
| Centro de la máquina al filo del cucharón | 1,885 m | Calculado, √(O² − (N/2)²) = 1,8846 m |
| Centro del eje delantero al filo del cucharón | 1,310 m | Calculado, 1,8846 − E/2, redondeado hacia arriba |
| Voladizo trasero | 1,014 m | Calculado, G − 1,310 − E |
| Neumáticos estándar | 12 × 16,5 pulgadas, 12 lonas | Los cuatro, servicio pesado |

El cucharón aumenta el largo en **0,720 m** (G − F). En la vista en planta, el arco O parte del centro de la máquina, entre las cuatro ruedas, y llega a la esquina delantera del cucharón. Con ese centro en la mitad de la batalla se obtienen los voladizos de la tabla. A escala, la vista lateral del mismo plano da los centros de rueda a 1,309 y 2,454 m del filo.

O corresponde al giro sobre el propio centro, con las ruedas de cada costado en sentidos opuestos. El modelo de cálculo no hace ese giro: su giro más cerrado es en torno a un punto situado 0,150 m al costado del centro (consigna equivalente de 75,35°). En ese giro, la esquina del cucharón describe **2,178 m**, 0,072 m por fuera de O, y el borde exterior del neumático delantero, 1,211 m. El modelo nunca gira más cerrado que la ficha. En las demás trayectorias, el contorno queda donde lo pondría la máquina real con el centro de giro en la mitad de la batalla.

El motor fija el centro de giro en la mitad de la batalla, el mismo punto desde el que se mide O. En la máquina real, ese centro se desplaza con el reparto de la carga entre los ejes. Si queda 0,1 m más atrás, el lado interior del barrido pasa unos 0,03 m más adentro que en el modelo, en un giro de unos 2 m de radio. El contorno con cucharón (3,474 × 1,880 m) cubre la máquina sin implemento, más corta (2,754 m) y más angosta (1,832 m).

## Dynapac CC1400 VI · rodillo tándem articulado

Versión con dos tambores de acero y estructura de protección antivuelco (ROPS), en la configuración base, sin esparcidor de gravilla ni cortador de bordes. Las dos mitades giran en torno a la unión central de dirección; ningún tambor tiene dirección propia. Dynapac, *CC1300 VI – CC1400 VI*, manual de instrucciones 4812164501, edición D (23-02-2024), pp. 17, 19 y 72 · Dynapac, *Small Asphalt Rollers CC1100 VI – CC1400 VI*, folleto (EN, 2024), pp. 4 y 6.

| Medida | Valor | Referencia del fabricante |
|---|---:|---|
| Largo | 2,850 m | L |
| Ancho de máquina, con ROPS / sin ROPS | 1,505 / 1,510 m | B, fila CC1400 VI |
| Alto con ROPS / con techo | 2,740 / 2,855 m | H1 / H |
| Distancia entre centros de tambores | 1,970 m | A |
| Ancho / diámetro de tambor | 1,380 / 0,882 m | W / D |
| Horquillas a cada lado del tambor | 62,5 mm | Calculado: (B − W) / 2 = (1,505 − 1,380) / 2 |
| Desplazamiento lateral del bastidor delantero (off-set) | hasta 50 mm | Folleto de Dynapac (EN, 2024), pp. 4 y 6 |
| Ángulo de articulación | ±30° | Calculado con R1, R2 y A: 2 · atan(0,985 / 3,680) = 29,97° a cada lado (el manual imprime ±43°) |
| Radio de giro exterior | **4,370 m** | R1 |
| Radio de giro interior | **2,990 m** | R2 |

La diferencia entre radios es **1,380 m**, justo el ancho de un tambor: los dos tambores ruedan sobre un mismo radio medio, r = (R1 + R2) / 2 = 3,680 m. En una articulación eso solo ocurre con la unión a media batalla, A / 2 = **0,985 m** de cada tambor; la vista lateral del manual la dibuja en ese tramo, entre los dos bastidores. Con esa unión, los bastidores forman 2 · atan(0,985 / 3,680) = 29,97°, unos ±30°, y el ángulo por eje del modelo es δ = asen(0,985 / 3,680) = 15,525° (0,270966 rad). El manual imprime ±43°, que no da sus propios radios: con 43°, R1 sería de 3,19 m. Se toma el ángulo que dan los radios, el menor, que es el lado seguro.

El modelo dibuja las dos mitades articuladas en esa unión, cada una fija a su tambor. En su giro más cerrado, el centro de cada tambor queda a 3,680 m, y los bordes del tambor real pasarían a 4,370 m (R1) y 2,990 m (R2).

El off-set es un ajuste mecánico de serie: el bastidor delantero se corre hasta 50 mm a la derecha del trasero, para compactar junto a bordillos y muros. Con él, el tambor que no sigue la trayectoria rueda hasta 0,050 m más afuera o más adentro. El modelo no tiene ese desplazamiento. Para que la huella nunca resulte más angosta que la máquina, cada tambor se dibuja de **1,480 m** (0,050 m más por lado) y los bastidores de **1,610 m**: el mayor ancho publicado, 1,510 m, más 0,050 m por lado. En el giro más cerrado, los bordes de los tambores pasan a **4,420 m** y **2,940 m**, y los bastidores barren de 2,875 m a 4,592 m. El modelo 3D muestra la máquina real, de 1,505 m de ancho, centrada en ese contorno.

El largo de cálculo es A + D = 2,852 m, 2 mm más que L, para que los tambores queden dentro.
