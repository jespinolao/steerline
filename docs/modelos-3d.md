# Modelos 3D

Los modelos 3D de Steerline (`STLN 3D`) son ilustrativos. Cada modelo se
construye con las medidas del archivo del vehículo y con su ficha de forma (un
vehículo sin ficha toma una carrocería genérica). Cada unidad queda dentro de
su envolvente de cálculo (largo, ancho y altura) y llega a ella en los
extremos (el largo en los parachoques, el ancho en los hombros y la altura en
el techo). La planta 2D no cambia con ellos. Este documento explica cómo se
ven, cómo se describen los automóviles con una ficha de forma y con qué
herramientas se revisan.

## Cómo se ven

Al poner las mallas, Steerline cambia el estilo visual de la vista a
**Sombreado Gouraud + aristas** (`VSCURRENT GOURAUDSHADEDWITHEDGES`). Al
retirarlas, el estilo no cambia.

- **Sombreado.** OCS calcula la normal de cada vértice como el promedio,
  ponderado por área, de las caras que comparten ese vértice en la malla. Una
  superficie suave comparte sus vértices entre caras; un pliegue (el hombro,
  el borde de un vidrio, el canto de un neumático) usa vértices separados a
  cada lado. Las caras que se quiebran más de 50 grados se separan solas.
- **Aristas.** Solo se ven las líneas de la forma: contornos, pliegues, bordes
  de vidrios, faros y pilotos, cierres de puertas y parachoques, y los
  círculos de las ruedas. Las aristas interiores de una superficie van ocultas
  (en el POLYFACE, un índice de vértice negativo oculta la arista que sale de
  él). OCS no dibuja una arista visible entre dos caras casi coplanares (menos
  de 1 grado, `VSEDGESMOOTH`), así que las costuras van en un surco de unos
  milímetros y, donde pasan entre caras anchas, casi coplanares aun así, usan
  vértices separados a cada lado. Igual se dibuja una línea de la carrocería en
  el tramo corto, de hasta 16 cm, en que se perdería. La cintura y el borde del
  techo no se dibujan sobre un vidrio, ni un pliegue de apenas 50 grados que
  termina en el aire: serían rayas sueltas. Una malla sin ninguna arista visible
  se dibujaría con todos sus triángulos; por eso cada malla tiene alguna.
- **Alámbrico.** En un estilo alámbrico se ven las mismas líneas de la forma y
  ninguna arista interior.
- **Colores.** Un vehículo con ficha de forma va en tonos claros y poco
  saturados (el color de catálogo del modelo, aclarado); en un automóvil, las
  molduras van en gris oscuro y los vidrios en gris azulado claro. Un vehículo
  sin ficha conserva los colores de su carrocería genérica.

## Fichas de forma de los automóviles

Cada vehículo con ficha propia sigue su ficha de forma con el código de su
tipo: un automóvil, SUV o pickup de una sola unidad, con su perfil, su
planta y su sección; un furgón o un bus (también cada unidad de un
articulado), con su caja (`[shell]`); un camión, tracto o semirremolque,
con sus cascos y piezas (`[heavy]`); y las máquinas, las motos, la
bicicleta y los vehículos especiales, con el generador de su familia en
`model_3d/`. Un vehículo sin ficha usa la carrocería genérica de su
silueta.

Las fichas están en `crates/steerline_engine/models3d/`, una por modelo, en
TOML. Al compilar, `build.rs` incluye en el binario todos los `*.toml` de esa
carpeta: un modelo nuevo solo necesita su archivo. Una ficha nombra los ids de
la biblioteca que la usan (`vehicles`) y puede heredar de otra (`base`) todo
lo que no da, salvo `vehicles` y `base`. Un campo desconocido es un error que
nombra el archivo y el campo.

Las coordenadas van normalizadas: `x` en fracciones del largo desde el frente,
`z` en fracciones de la altura total, `t` en fracciones del semiancho del
contorno en planta en esa estación y `u` en fracciones del semiancho del
vehículo.

### Campos

| Campo | Qué es |
|---|---|
| `vehicles` | Ids de la biblioteca que toman la ficha. |
| `base` | Ficha de la que hereda lo que no da. |
| `flipped` | `true` refleja la ficha, con lo que hereda: lo que va solo a la izquierda pasa a la derecha, y al revés, y los cortes (`splits`) pasan al otro lado del eje. Para un bus cuya base lleva la puerta de pasajeros del otro lado: va a la izquierda donde se circula por la izquierda, y a la derecha donde se circula por la derecha. Los dos Fuso Rosa, del mercado australiano, la llevan a la izquierda. |
| `style`, `doors` | Forma de la carrocería (`hatchback`, `liftback`, `crossover`, `sedan`, `familiar`, `coupe`, `suv`, `pickup`) y puertas laterales, contando ambos lados. |
| `[colors]` | `paint`, `trim`, `glass`, `chrome`, `headlamp`, `taillamp` en RGB, y `paint_note` («color de catálogo del modelo: …»). |
| `[profile]` | Curvas `[x, z]` de la vista lateral: `upper` (línea superior en el eje, de 0 a 1 en x; su máximo es 1), `lower` (bajo), `shoulder` (hombro, la altura del ancho máximo), `belt` (cintura: pie de los vidrios laterales) y `rail` (borde del techo, del pie del pilar A al del último pilar). Se interpolan con una cúbica monótona: pasan por sus puntos sin pasarse. |
| `[plan]` | Semianchos `[x, t]` de la cintura (`belt`) y del borde del techo (`rail`): la caída del invernadero. |
| `[section]` | `rocker` (semiancho del zócalo bajo el auto), `tuck` (alto del redondeo bajo), `lower_inset`, `shoulder_crease` (el hombro es una arista viva), `crown` (redondez del techo: 2 es una elipse; más, más plano), `arch` (radio del paso de rueda respecto del neumático) y `arch_lip` (ancho del labio del paso, m). |
| `[wheels]` | `rim` (`rayos` o `acero`) y `spokes`. |
| `[[regions]]` | Piezas sobre la superficie, en orden: una posterior pinta sobre las anteriores (ver abajo). |
| `[mirror]`, `[spoiler]` | Espejo exterior y alerón sobre la luneta (opcionales). |
| `[[pods]]` | Parrilla de techo: su tramo `x`, su semiancho (`width`, en `u`), el alto de su borde (`top`, en `z`) y su color (por omisión, `trim`). Va sobre patas que bajan al borde del techo. Con ella, el máximo de `upper` puede ser menor que 1: el del techo. |

### Piezas (`[[regions]]`)

Una pieza es lo que queda dentro de todos sus límites: un tramo `x`, contornos
en la vista frontal (`front`, `[u, z]`), trasera (`rear`) o lateral (`side`,
`[x, z]`), una franja de la sección (`band`: `lower`, `rocker`, `doors`,
`side`, `top`) y una distancia mínima al borde del techo (`rail_clear`, m:
pilares de ancho constante). Con `color` la pieza pinta uno de los colores de
la ficha; sin color es una costura: solo se ve su línea. Opciones: `sharp`
(contornos de lados rectos en vez de curvas suaves por sus puntos), `round`
(radio de las esquinas donde se cruzan sus límites), `frame` (marco negro
alrededor, el burlete de un vidrio), `stripes` (barras de parrilla: la pieza
se parte en tantas franjas iguales) y `arch_clear` (no entra en el labio de
los pasos de rueda: su borde sigue el labio). En un furgón o un bus,
`between_axles` da las x de `side` y de `mullions` en fracciones del tramo
libre entre el paso de la primera rueda y el de la siguiente: las bodegas de
un autocar, que así caben entre las ruedas de cada ficha que las hereda.

Los vidrios se hunden bajo la superficie y su marco baja con ellos: el borde
se lee como un escalón, que el motor cierra donde la pieza vecina es más ancha
que el vidrio. El borde de una pieza puede caer justo sobre una estación. Las
barras de una parrilla van en un surco más hondo que una costura donde la
superficie mira al frente o atrás; en un costado son solo una línea.

### Reglas para escribir una ficha

- **Una pieza que no toca ninguna esquina de una celda no se ve.** La
  superficie se arma por estaciones (cortes a lo largo) y por los puntos fijos
  de la sección; una cuña angosta que queda dentro de una sola franja entre
  dos líneas de la sección se pierde. Ponga las puntas sobre una línea de la
  sección: por ejemplo, la punta del vidrio trasero se forma donde su borde
  superior llega a la cintura (`profile.belt` es el pie de los vidrios).
- **Los contornos son curvas suaves por sus puntos**, que se abomban entre
  puntos lejanos. Para un polígono, use `sharp = true`.
- **Las líneas que llegan al labio del paso de rueda** (cierres de puertas,
  parachoques con `arch_clear`) deben llegar a él con un ángulo claro, no casi
  tangentes: lo cortan en una esquina limpia.
- **Una pieza solo del frente** (una parrilla) va con `x = [0.0, 0.0]`: queda
  en la cara plana del frente y no dobla la esquina (vista de lado, mellaría
  el contorno). Lo mismo atrás con `x = [1.0, 1.0]`.
- **Dos piezas de distinto color no van en un mismo plano a la vista:** se
  verían las dos, a manchas. Deje una unos milímetros más adentro, o hágala
  terminar donde empieza la otra (el piso de una cabina, donde termina el
  capó).
- **Una pieza heredada conserva su fracción del largo, no su lugar junto a la
  rueda.** Si los ejes del vehículo están en otro sitio que los de su `base`,
  una puerta puede caer sobre un paso de rueda: córrala hasta que lo libre, con
  las ventanas de al lado.
- **Estaciones.** Cada vértice de un contorno `sharp`, cada punta de un
  contorno lateral y cada pieza corta y redondeada (una manilla) suman
  estaciones; cada una cuesta unos 35 a 45 vértices. El modelo de una unidad
  no debe pasar de 8 000 vértices ni de 9 000 aristas visibles. Un borde a plomo
  a menos de 12 mm de una estación de un paso de rueda no tiene la suya y sale
  torcido: córralo unos milímetros.

### Qué se puede describir solo con una ficha

- Hatchback, liftback (la luneta larga es la pieza `luneta`), sedán con
  maletero (la línea superior baja a la tapa; la tapa es una costura),
  familiar (techo largo y vidrio de cuarto) y coupé (`doors = 2`).
- Un crossover pequeño, con el revestimiento negro de los pasos de rueda como
  piezas `trim` con contorno lateral. Una parrilla de techo va en `[[pods]]`;
  las barras de techo no existen todavía.
- Las pickups, los furgones, los buses (también los articulados), los
  camiones, los tractos con sus remolques, las máquinas y las motos usan el
  código de su familia, con campos propios en sus fichas (`[shell]`,
  `[heavy]` o la tabla de la máquina). Un tipo de vehículo sin familia
  necesita código nuevo, igual que las barras de techo y las piezas que
  sobresalen de la superficie.

## Herramientas de revisión

`dump_models_3d` escribe los modelos en JSON y revisa cada uno como las
pruebas; `tools/render_modelos_3d.py` (Python 3 con numpy y Pillow) los
dibuja como OCS en «Sombreado Gouraud + aristas».

```text
cargo build -p steerline_engine --example dump_models_3d
target/debug/examples/dump_models_3d [--specs CARPETA] modelo.json [ID ...]
python tools/render_modelos_3d.py modelo.json modelo.png --id ID [--views side,34front,34rear] [--wire] [--title "…"] [--zoom x0,x1,z0,z1]
```

- `--specs CARPETA` lee al ejecutar todas las fichas `*.toml` de la carpeta y
  las usa en lugar de las incluidas con el mismo nombre (o además de ellas):
  se puede iterar una ficha sin recompilar. Trabaje en una carpeta propia, no
  en `models3d/` (un cambio ahí vuelve a compilar el motor), y copie la ficha
  a `models3d/` al terminar. Un error de lectura nombra el archivo y el campo
  y termina con código 1.
- Por cada modelo, una línea en stderr: vértices, caras, aristas visibles,
  mallas por postura, si queda dentro de la envolvente, si llega al largo, al
  ancho y al alto (con la tolerancia de las pruebas), los puntos de la planta
  que le faltan y los avisos. Con avisos termina con código 2.
- `--zoom` acerca un recuadro en fracciones del largo (desde el frente) y de
  la altura, como en las fichas: arriba sombreado, abajo alámbrico. Revise
  así cada línea de la ficha: deben ser curvas parejas, sin quiebres, y la
  superficie alrededor debe seguir continua.

## Fase 2: detalle de camiones

Los camiones y tractos llevarán, en una fase posterior: parrilla con barras,
faros, parachoques, peldaños, estanques de combustible, filtros de aire,
tubos de escape verticales, espejos, cabina dormitorio y deflectores, quinta
rueda, guardafangos traseros y cubos de rueda.
