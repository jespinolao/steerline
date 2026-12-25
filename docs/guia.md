# Steerline: guía de uso

La guía completa del complemento. El resumen y las imágenes están en la [página principal](readme/README.es.md) ([in English](../README.md)).

Complemento nativo de Open CAD Studio (OCS) para analizar la **trayectoria de giro de vehículos** (huella barrida) de buses y camiones. Usted conduce el vehículo con clics sobre el plano, ve su huella en vivo y, al terminar, queda dibujada como entidades comunes de OCS (polilíneas en capas propias). La trayectoria se guarda en el DWG y se puede continuar, editar, cambiar de vehículo o borrar más adelante.

- Id del complemento: `cl.steerline`. Pestaña de cinta: «Steerline».
- Unidades internas: metros y radianes. El dibujo se escala según su unidad o la que se elija con la tuerca al final de la cinta (ver [Unidades del dibujo](#unidades-del-dibujo)).
- Steerline habla el idioma de OCS: castellano, inglés, francés, alemán, italiano, chino simplificado, japonés, coreano, portugués de Brasil, polaco o finlandés. Cualquier portugués, también el de Portugal, muestra el de Brasil; cualquier otro idioma, también el chino tradicional, muestra inglés. En chino, japonés y coreano, lo que Steerline dibuja va en inglés, porque las fuentes del dibujo pueden no tener sus caracteres: la ficha, el perfil de velocidad, los rótulos de las plantillas y el nombre del vehículo en el dibujo, salvo los nombres que usted da a sus propios vehículos, que se dibujan como los escribió. Un cambio de idioma llega a Steerline sin reiniciar OCS: desde OCS 2026.49 (PR #3852 de OCS), OCS reinicia sus complementos con el idioma nuevo en cuanto no queda abierto ningún comando ni cuadro de un complemento. Empieza entonces una sesión nueva de Steerline: lo que se recuerda durante la sesión, como el radio del **Volante** o los últimos valores de **Simular** y de **Perfil**, vuelve a su valor inicial.
- Los cuadros escriben los números con el separador decimal del idioma de OCS: coma en castellano, francés, alemán, italiano, portugués, polaco y finlandés, y punto en inglés, chino, japonés y coreano. En castellano, francés, alemán, italiano, portugués, polaco y finlandés se leen con coma o con punto, por costumbre del CAD: «1.500» es 1,5. En los demás idiomas se leen solo con punto. Un número con más de un separador, como «1.500,5», no se acepta.
- Ningún dato de vehículo está inventado: cada medida de la biblioteca lleva su fuente. Las medidas se toman de fichas publicadas; las que se derivan de ellas o se suponen porque ninguna ficha las publica (por ejemplo, el ancho de neumático) van marcadas como derivadas o supuestas, con su regla, en el archivo de cada vehículo (campo `derived` de su fuente).

## Versión de OCS soportada

**OCS 2026.52** (API de complementos 81). El complemento corre en un proceso aparte y OCS lo acepta solo si el esquema de transporte coincide con el suyo, así que **hay que recompilarlo para otra versión de OCS**: cambian juntos los pines de `ocs_plugin_api` y `opencaddocument` en `crates/steerline_plugin/Cargo.toml`, la revisión de la biblioteca de archivos de dibujo que fija `opencaddocument` (y anota `Cargo.lock`), y `api_version` y `wire_schema` en `plugin.toml`. El compilador está fijado en Rust 1.99.1 (`rust-toolchain.toml`).

## Instalación

Steerline necesita **OCS 2026.52** (API de complementos 81) en Windows, Linux o macOS, en x86_64 o ARM. Cada cambio se prueba en Windows, Linux y macOS. Cada versión compila una biblioteca para cada sistema y arquitectura, y prueba cada una antes de publicarla. En OCS mismo se ha usado en Windows x86_64 y en Linux; macOS aún no se ha probado.

1. En OCS, abra el administrador de complementos: **Complementos** en la página de inicio, o el comando `PLUGINS`.
2. En **Añadir desde GitHub**, pegue `https://github.com/jespinolao/steerline` y elija **Añadir repositorio**.
3. Elija **Instalar** en Steerline.
4. Reinicie OCS. Steerline aparece como una pestaña propia de la cinta.

### Compilar desde el código fuente

Solo para desarrollo. Compilar requiere [Rust](https://rustup.rs) (rustup toma la versión fijada solo). Desde la raíz del repositorio:

- Windows: `powershell -ExecutionPolicy Bypass -File tools\instalar.ps1`
- Linux y macOS: `sh tools/instalar.sh`

El instalador para Linux y macOS se probó en Ubuntu 22.04 y en macOS 15, sin OCS: compila e instala la biblioteca con su nombre y quita una instalación anterior.

El instalador compila con `cargo build --locked --release -p steerline_plugin --lib` y copia la biblioteca y `plugin.toml` a la carpeta `cl.steerline` dentro de la carpeta de complementos de OCS:

| Sistema | Carpeta de complementos |
|---|---|
| Cualquiera, si está definida | `OCS_PLUGINS_DIR` |
| Windows | `%APPDATA%\OpenCADStudio\plugins` |
| macOS | `~/Library/Application Support/OpenCADStudio/plugins` |
| Linux | `$XDG_CONFIG_HOME/OpenCADStudio/plugins` o `~/.config/OpenCADStudio/plugins` |

La biblioteca lleva el nombre que tiene en las versiones publicadas, el que busca el administrador de complementos de OCS: `cl.steerline-windows-<arquitectura>.dll`, `cl.steerline-linux-<arquitectura>.so` o `cl.steerline-macos-<arquitectura>.dylib`, con `aarch64` o `x86_64` como arquitectura. Antes de copiarla, el instalador quita las demás bibliotecas de la carpeta `cl.steerline`, porque OCS carga la primera que encuentra: así una compilación propia reemplaza una versión instalada desde el administrador de complementos, y al revés.

**Reinicie OCS** después de instalar. Para probar sin tocar su instalación, defina `OCS_PLUGINS_DIR` con una carpeta de prueba antes de correr el instalador. Las primeras versiones se instalaban en una carpeta con otro nombre: el instalador quita al terminar cualquier otra carpeta de complementos que tenga una de esas versiones (la reconoce por su `plugin.toml`) y su biblioteca, porque con las dos OCS cargaría Steerline dos veces. Nunca quita una carpeta con `Cargo.toml` o `.git`, que es código fuente. Si OCS está abierto y no puede quitarla, lo avisa: ciérrelo y bórrela.

Al actualizar desde la 1.0.3 o una anterior, los botones de Steerline que haya añadido a la barra de herramientas de acceso rápido de OCS quedan grises, porque sus comandos cambiaron de nombre: quítelos y vuelva a añadirlos desde la cinta.

## Cómo se usa

1. Botón **Conducir** (`STLN DRIVE`): indique el punto inicial (centro del eje delantero) y la dirección inicial del vehículo. Escrito: `STLN` y, en la pregunta «Acción <DRIVE>:», un clic en el punto inicial, o Enter y después el punto, con un clic o escrito (ver «Comandos»).
2. Haga clic en cada punto siguiente. El complemento usa el punto que le entrega OCS. Cada punto se resuelve según el modo, que la solicitud muestra (por ejemplo «Siguiente punto [modo libre, radio mínimo … m] (Enter termina):»):
   - **Libre** (el modo de partida): haga clic en cada punto, o arrastre el cursor por el camino y haga clic al final; el clic fija el tramo y el centro del eje delantero pasa exactamente por él. Ningún arco es más cerrado que el radio de giro (el mínimo del vehículo, medido en el centro del eje delantero, o el radio fijado en **Volante**). No hay transiciones ni velocidad. Un clic que no se alcanza (dentro del círculo de giro, detrás del vehículo o demasiado cerca) se rechaza con la razón, por ejemplo «Punto dentro del círculo de giro.»; la vista previa lo marca en el color 1 (rojo). La vista previa muestra siempre lo que dará el clic.

     **Por clics.** Un clic sin arrastre, o con el cursor llevado en recto desde el clic anterior (ningún punto de su camino se aparta de la recta hasta el clic más de max(0,25 m; L/20) o del 2 % de su largo, con L la distancia entre ejes), une los puntos. En cada clic el vehículo puede **detenerse y girar el volante** en su lugar, hasta el tope, y desde ahí avanza con el volante fijo hasta el clic siguiente. Con el volante fijo, la carrocería gira rígida alrededor de un centro sobre la línea del eje trasero, y el centro del eje delantero recorre un arco de radio L / sen δ que pasa exactamente por el punto: δ es el único ángulo de las ruedas con que se llega a él desde donde quedó el vehículo, tan δ = 2L · sen α / (d + 2L · cos α), con d la distancia del eje delantero al punto y α su ángulo respecto del rumbo de la carrocería. Así, el recorrido del eje delantero puede quebrar en el clic, donde giran las ruedas; la carrocería no salta. El tramo de un clic depende solo de dónde y cómo quedó el vehículo en el clic anterior, no del clic siguiente: un clic y Enter dan ese mismo tramo. Se acepta todo clic al que se llega sin pasar del tope, o del ángulo del radio fijado en **Volante**, asen(L / R). Uno que pide más se rechaza («Punto dentro del círculo de giro.»), y uno al que el arco llegaría tras media vuelta o más, también («Punto detrás del vehículo.»). No hay límite para cambiar de lado entre dos clics: el vehículo se detiene y gira el volante.

     Ejemplo, un cono en medio de la pista con el bus interurbano de 12,36 m de AASHTO (radio mínimo 11,53 m): desde el punto inicial, con dirección +X, haga clic a la derecha del cono, 12 m adelante y 1,5 m a la derecha, y de vuelta en la pista, 8 m más allá. El bus gira las ruedas a −4,0° al partir y llega al cono; ahí se detiene, las gira a +11,1° y vuelve a la pista. Con el arco tangente de antes, el clic de vuelta quedaba dentro de su círculo de giro. Con el cono a 8 m, las gira a −7,0° y a +11,8°. Con el volante fijo entre clics, cada tramo es un solo arco: con el cono a 20 m, de vuelta en la pista a 40 m y un clic lejos a 100 m, el bus pasa por los tres puntos y se aparta hasta 1,14 m a la izquierda de la pista antes de llegar a los 100 m. Para seguir de cerca una pista, haga los clics más seguidos o, si su eje está dibujado, use **Seguir línea** (ver «Seguir una línea»).

     **Las ruedas en el clic.** Los neumáticos que giran lo hacen en su lugar, y lo que barren al girar cuenta en la huella, del lado seguro: cada uno es un rectángulo de su diámetro (el de la planta) por su ancho, que gira alrededor de su centro con su ángulo de Ackermann. Donde un neumático sobresale de la carrocería, la huella se ensancha en el clic. Las máquinas de dirección solo trasera (la grúa horquilla, el portacontenedores, la cosechadora) giran detenidas sus ruedas traseras: su eje delantero, de ruedas fijas, va siempre tangente a la carrocería, así que su recorrido no quiebra y su clic es el arco tangente. Sus ruedas traseras van al ángulo de la curva que recorre el eje delantero, así que, en todo modo, giran en su lugar donde la curva cambia (al pasar de un arco a un recto, por ejemplo), y lo que barren sus neumáticos ahí también cuenta. Las de articulación del bastidor (cargadores, rodillos, dúmperes articulados, la motoniveladora) no giran detenidas: al girar en su lugar el bastidor se dobla y mueve la carrocería, lo que Steerline no calcula. Sus clics siguen como antes: el arco tangente y, cuando llega el clic siguiente, el tramo resuelto de nuevo para llegar al punto con la tangente del punto (la dirección del punto anterior al siguiente), en S si hace falta, con las ruedas que pasan de un lado al otro a no más del ritmo de giro por defecto del motor (5 km/h con 6 s de tope a tope).

     **Por arrastre.** Mientras el cursor se mueve, Steerline guarda su **rastro**: un punto nuevo cada vez que el cursor se aleja al menos max(0,25 m; L/20) del punto anterior. El vehículo **sigue** ese camino: en cada paso, el centro del eje delantero toma la dirección del rastro ℓ más adelante del punto del rastro más cercano a él, con ℓ = L / 8 (no menos de 1 m), corrige su distancia al rastro sin pasarse ni oscilar y avanza un arco corto. La dirección del rastro se mide en un tramo de ±ℓ, que suaviza el temblor del cursor. Donde el cursor no gira más cerrado que el vehículo, la línea dibujada va por el camino del cursor, sin cortar sus curvas; donde gira más cerrado, el vehículo se queda atrás y vuelve a su camino después. Por ejemplo, una S de ±1,5 m en 20 m alrededor de un cono: el bus de 12 m, el Yutong E12 y el automóvil de 5,79 m de REDEVU pasan a 1,46 m del eje de la pista, curvando a la derecha, a la izquierda y a la derecha, y llegan al clic alineados con ella; antes, la persecución de entonces pasaba a 1,05, 1,23 y 1,44 m. Un rizo del cursor dentro del círculo de giro se salta. Si el cursor vuelve atrás (queda a más de 90° de la dirección con que llega el rastro en sus últimos L metros, también en una vuelta en U muy cerrada del cursor, o tras salir disparado hacia adelante), el rastro vuelve hasta el último punto desde el que el cursor queda adelante, a no más de 45°, y sigue desde ahí. Un cursor detrás del vehículo no entra al rastro. El primer movimiento del cursor tras el clic de dirección, que cae en ese mismo punto, no entra. Así, el cursor quieto o temblando no agrega tramos. El rastro de un clic no pasa de 2 km de largo y, con el clic, de 2 km de recorrido: un clic que lo pasaría se rechaza.

     El clic agrega su punto al final del rastro y fija todo el tramo: el vehículo sigue el rastro hasta que lo que queda de él mide menos de ℓ, y desde ahí va por el arco tangente a su dirección hasta el clic, donde termina exactamente. Si el clic queda a menos de un paso del último punto del rastro, lo reemplaza. Si el clic queda detrás de la dirección con que llega el rastro, el rastro vuelve hasta el último punto desde el que el clic queda adelante, como con el cursor. Si no queda adelante de ningún punto del rastro (a un lado y detrás del final, por ejemplo), el arrastre no se descarta: el vehículo sigue el rastro entero y el clic sale del último paso desde el que se alcanza, como se explica a continuación. Si desde el final del rastro el clic no se alcanza (queda dentro del círculo de giro, típico tras una esquina más cerrada que el vehículo), el vehículo sigue por la prolongación del rastro más allá del clic, en su última dirección, mientras el clic quede adelante, hasta que lo alcanza; si así tampoco, el clic sale del último paso anterior desde el que sí se alcanza. Si no se alcanza de ninguna de esas formas, se rechaza y el rastro se conserva. El rastro nunca da marcha atrás por sí solo: para retroceder, use el botón **Marcha atrás** (ver **Marcha atrás**, más abajo); en marcha atrás el eje trasero persigue el rastro como antes, apuntando al punto del rastro a la distancia de anticipación L delante de él. El rastro se rehace solo desde el último clic: cambiar de modo o de radio de giro lo descarta.

     Ejemplo, una bahía con el Mercedes-Benz O 500 U (radio mínimo 9,83 m): desde el punto inicial, con dirección +X, lleve el cursor al fondo de la bahía, 8 m adelante y 2,5 m a la derecha, y de vuelta a la pista hasta 16 m adelante, y haga clic ahí. El bus entra a la bahía girando a lo más con su radio mínimo, llega al fondo y endereza hasta el clic, donde termina exactamente.

     Cada clic se guarda como un solo paso con su punto; uno arrastrado, también con su **rastro** (sus puntos, a no menos de un paso uno del otro y con no más de 2 km de largo), no con los arcos que dio. Cada vez que la trayectoria se resuelve de nuevo (al dibujarla, al continuarla, al simularla, en su perfil de velocidad, tras `EDIT` de un punto anterior, con `VEHICLE` o, en una trayectoria desenganchada por una versión anterior, con `COUPLE`, o si cambia la postura con que parte), cada clic se resuelve desde donde de verdad parte el vehículo, con su distancia entre ejes y su radio de giro; un clic por clics gira el volante detenido desde el ángulo con que llega el vehículo. Así, mover un clic con `EDIT` rehace su tramo y los que siguen; con articulación del bastidor, también el anterior, que llega con la tangente de su punto. Un cambio antes de un clic arrastrado no se arrastra: el vehículo vuelve a seguir el rastro desde donde parte y se asienta en él. Hay una silueta del vehículo por clic del usuario; `EDIT` muestra y mueve solo los clics (el rastro queda donde estaba), `REMOVE` quita el último clic con su rastro y `VEHICLE` conserva los clics y sus rastros. Si con el vehículo nuevo o tras `EDIT` un clic arrastrado ya no se alcanza desde el final del rastro (por ejemplo, una vuelta en U del cursor más cerrada que el radio de giro del vehículo nuevo), sale del último paso desde el que se alcanza, como al conducir. Un clic que ya no se alcanza de ninguna forma se salta y queda marcado en rojo (ver `STLN EDIT`, en «Comandos»). El volante pasa al clic siguiente tal como quedó, en cualquier modo (Libre, Arco o Recto). Los clics Libre por clics de las trayectorias dibujadas antes de que el Libre girara detenido se resuelven con la regla de ahora: también giran detenidos. Las dibujadas con versiones aún anteriores de Steerline se siguen resolviendo igual al continuarlas o editarlas: los clics Libre de un arco por clic, con su arco tangente; los arrastrados, con la persecución de entonces (el centro del eje delantero apuntaba al punto del rastro a L delante de él, y cortaba por dentro las curvas); los que guardaban cada arco de la persecución como un paso con su punto final, paso a paso (tras `VEHICLE` o `EDIT`, el punto de uno de esos pasos puede quedar dentro del círculo de giro: se salta y, si era el último de un clic del usuario, el clic se acorta y su punto queda marcado en rojo); y los del Libre de curva suave, con ella.
   - **Arco**: un arco de **radio fijo**, cuyo **ángulo** lo fija el punto: el vehículo gira con ese radio (el radio fijado en **Volante** o, sin él, el mínimo del vehículo) y el arco termina sobre su círculo, en la recta que va del centro del círculo al punto; el ángulo va de 1° a 359°, hacia el lado en que está el punto. La vista previa muestra el arco mientras se mueve el cursor; la solicitud muestra el radio y, después de cada clic, el ángulo del arco dibujado («radio 12,46 m; último arco: 90°»). OCS actualiza la solicitud de un complemento solo al hacer clic, no al mover el cursor. Si el punto queda a menos de 1° de la dirección actual, el tramo es **recto**. Sirve para reproducir las figuras de las normas (AASHTO, REDEVU).
   - **Recto**: el punto se proyecta sobre la dirección actual y el tramo es siempre **recto**, hasta esa proyección. Un punto cuya proyección queda detrás del vehículo se rechaza.

   Los botones **Libre**, **Recto** y **Arco** de la cinta (`STLN FREE`, `STLN STRAIGHT` y `STLN ARC`) cambian el modo mientras se conduce. OCS no deja escribir opciones a un comando de complemento mientras pide un punto (lo escrito se toma como un punto no válido), así que el cambio se hace con esos botones: OCS deja la conducción para atender el botón y Steerline la retoma donde iba, con los mismos puntos, en el modo nuevo. Cada `STLN DRIVE` y cada `STLN CONTINUE` empiezan en modo libre. Si canceló una conducción con Escape, los botones también la retoman, salvo que entretanto haya usado otro comando que escribe en el dibujo o cambia el vehículo: `STLN DRIVE`, `STLN FOLLOW`, `STLN CONTINUE`, `STLN BRANCH`, `STLN COPY`, `EDIT`, `REMOVE`, `VEHICLE`, `UNCOUPLE`, `COUPLE`, `DELETE`, `SHEET`, `SIMULATE`, `PROFILE`, `CLEARANCE`, `TEMPLATE`, `CORNER`, `3D`, `LIBRARY <id>` (también al elegir un vehículo en el cuadro de la biblioteca), `CUSTOM`, o `SETTINGS` o `STYLE` aceptados con algún cambio (`REVERSE`, `STEERING`, `COMMANDS`, y `SETTINGS` o `STYLE` cancelados o aceptados sin cambios, no la descartan), o que la pestaña tenga otro dibujo (OCS abre un archivo en la pestaña vacía y sin guardar que esté activa) o que el dibujo haya cambiado de nombre o de unidades; en esos casos la conducción se descarta sin dibujar nada.

   **Marcha atrás**: el botón **Marcha atrás** (`STLN REVERSE`), bajo **Arco** en la cinta, cambia el sentido de marcha mientras se conduce, con el mismo mecanismo que los botones de modo: OCS deja la conducción y Steerline la retoma donde iba, ahora en marcha atrás (o, al pulsarlo de nuevo, hacia adelante), en el mismo modo. Mientras rige, la solicitud lo dice: «Siguiente punto del eje trasero, en marcha atrás [modo libre, radio mínimo del eje trasero … m] (Enter termina):». Cada `STLN DRIVE` y cada `STLN CONTINUE` empiezan hacia adelante. Así se mezclan clics hacia adelante y hacia atrás en una misma trayectoria, para estacionar o maniobrar.

   En marcha atrás el punto que va a cada clic es el **centro del eje trasero** de la primera unidad, no el del delantero: un vehículo que retrocede es estable si se lo conduce por su eje trasero. El clic se resuelve como en el modo vigente, visto desde el eje trasero y en su sentido de marcha: Libre (por arrastre: el eje trasero persigue el rastro del cursor, apuntando al punto del rastro a la distancia de anticipación L delante de él), Arco de radio fijo o Recto. El eje trasero nunca gira más cerrado que su radio mínimo, R<sub>t</sub> = L / tan δ<sub>máx</sub>, con L la distancia entre ejes y δ<sub>máx</sub> el ángulo máximo de las ruedas; con un radio fijado en **Volante** (que es el del eje delantero, R), el del eje trasero es √(R² − L²). El eje delantero va rígido delante del trasero, a la distancia L, y la carrocería mira al revés de la marcha, tangente al recorrido del eje trasero. Un punto delante del eje trasero, a más de 90° de su marcha o dentro de su círculo de giro se rechaza con la razón («Punto delante del eje trasero.» o «Punto dentro del círculo de giro del eje trasero.»). Al cambiar de sentido, el vehículo se detiene: las ruedas pueden girar en el lugar, y el tramo siguiente parte de donde quedó. En marcha atrás, con dirección solo delantera, cada clic va con el volante fijo de su curva, así que también gira en su lugar al partir de cada clic; los demás vehículos (en contrafase, por deslizamiento, de dirección solo trasera o con articulación) giran mientras retroceden, sin detenerse. Donde las ruedas giran en su lugar (al cambiar de sentido, en cada clic Libre y, con dirección solo delantera, en cada clic en marcha atrás), lo que barren sus neumáticos al girar cuenta en la huella, del lado seguro.

   Las unidades arrastradas (semirremolques, el cuerpo trasero de un articulado) siguen con la misma tractriz que hacia adelante, pero empujadas, y eso es inestable: una desviación pequeña crece sola y el remolque se cruza. Steerline no lo corrige: la articulación crece como en la realidad, y las siluetas en rojo marcan dónde. Para retroceder con un remolque, hágalo en tramos cortos y enderece hacia adelante.

   El recorrido dibujado es el del punto guía: una polilínea por cada tramo en un mismo sentido, cortada en cada cúspide (donde cambia el sentido); hacia adelante, la del centro del eje delantero, y en marcha atrás, la del centro del eje trasero, que pasa por los clics. El recorrido del eje delantero en marcha atrás se ve en las trazas de sus ruedas. Las flechas van sobre esas polilíneas y apuntan en el sentido de marcha; la vista previa traza lo mismo. Hay una silueta en cada cúspide, y la huella cubre los dos sentidos. `EDIT`, `REMOVE`, `VEHICLE` y `CONTINUE` funcionan con los clics de marcha atrás; `CONTINUE` sigue siempre hacia adelante, desde donde quedó el vehículo. Las trayectorias dibujadas antes de la marcha atrás van, todas, hacia adelante. `STLN SIMULATE` todavía no simula la marcha atrás (ver «Simular»).

   **Volante** (ajuste avanzado): el comando `STLN STEERING` abre un cuadro con un solo dato, el **radio de giro** (m): el radio con que giran los clics Arco y el más cerrado de los clics Libre, que no giran el volante detenido más allá de su ángulo, asen(L / R); no menor que el mínimo del vehículo; igual al mínimo, el mínimo del vehículo (un radio menor no se acepta). El valor rige para los clics siguientes y cada clic guarda el suyo. Sin una conducción en curso, rige para la próxima conducción de la sesión. La velocidad, el tiempo de tope a tope, el peralte y la fricción lateral ya no rigen el modo Libre.

   La velocidad no rige el modo Libre. Rige la simulación de `STLN SIMULATE` (ver «Simular») y los clics Libre con velocidad de dibujos anteriores, que conservan su velocidad. En ellos, el radio de giro más cerrado de cada clic es el mayor de tres: el mínimo del vehículo, el radio fijado y el radio mínimo por velocidad,

   R<sub>v</sub> = v² / (127 · (e + f)),

   con v en km/h, e el peralte y f la fricción lateral, ambos como fracción. Por defecto, e = 0 % y f «según la tabla»: el campo **Fricción lateral** vacío toma la fricción lateral máxima de la tabla de la norma del dibujo (ver «Norma de la fricción lateral») a la velocidad dada, con interpolación lineal entre sus valores. A su lado, una nota dice el valor, la norma y la velocidad de la tabla, por ejemplo «0,17 (MOP, 60 km/h)». Bajo la primera velocidad de la tabla se usa su primer valor, y la nota dice «desde» esa velocidad («0,31 (MOP, desde 25 km/h)»); sobre la última, su último valor. El peralte va de −10 a 10 % (un valor negativo es contraperalte) y la fricción fijada, de 0,05 a 0,5. El cuadro rechaza una suma e + f de cero o menos. Con los valores por defecto, a 5 km/h manda el mínimo del vehículo, como antes. El Arco y el Libre no usan la velocidad: su radio es el fijado o, si no hay, el mínimo del vehículo. Las tablas y sus fuentes están en [docs/fuentes-friccion-lateral.md](fuentes-friccion-lateral.md).

   Mientras el volante gira, el centro del eje delantero puede describir por un trecho corto una curva más cerrada que el radio mínimo, como en la realidad.
3. La vista previa sigue al cursor (en recto, a su proyección). Un clic que no se puede conducir (punto repetido o demasiado cerca, o detrás del vehículo en modo libre; el modo recto no lo rechaza, porque proyecta el punto) se ignora y la solicitud dice por qué. Un clic cuyo tramo pasaría de 2 km de recorrido también se rechaza: es un clic perdido, no un tramo.
4. **Ctrl+Z** deshace el último clic de la conducción en curso: todo queda como antes de él, también el clic anterior si el último lo había resuelto de nuevo, y un clic arrastrado se va con su rastro. Sin clics nuevos, deshace el clic de dirección y después el punto inicial; al continuar una trayectoria (`CONTINUE`, `BRANCH` o `COPY`), vuelve a pedirla. Sin nada que deshacer, Ctrl+Z hace lo de siempre en OCS. Fuera de una conducción, Ctrl+Z es el deshacer de OCS.
5. **Enter** termina y dibuja; **Escape** cancela sin dibujar nada. Cada trayectoria dibujada se deshace con un solo `UNDO`; lo mismo vale para `BRANCH`, `COPY`, `EDIT`, `REMOVE`, `VEHICLE`, `UNCOUPLE`, `COUPLE`, `SHEET`, `TEMPLATE`, `CORNER`, `SIMULATE`, `PROFILE`, `CLEARANCE`, `STYLE`, `3D` y `DELETE`.

### Siluetas y avisos

El vehículo se dibuja con **una silueta por clic** del usuario (no por punto del rastro del Libre), más las posturas con aviso, que van en **rojo**: las que pasan el límite de articulación y aquellas en que el vehículo se pliega. `STLN STYLE` puede agregar una silueta cada tantos metros (ver «Estilo»), y la trayectoria de una línea seguida lleva las suyas (ver «Seguir una línea»). **Choques** agrega una donde el vehículo pasa más cerca de una solera y otra donde pasa más cerca de un obstáculo (ver «Choques y holgura»). La vista previa dibuja la silueta en el punto inicial, en cada clic ya dado y al final del tramo hacia el cursor, con el eje delantero, la huella y, en magenta (color 6), los tramos que pasan el límite de articulación o en que el vehículo se pliega. El arco limitado al radio mínimo y la línea hacia un punto que no se alcanza van en rojo (color 1).

### Simular

El botón **Simular** (`STLN SIMULATE`) recorre de nuevo una trayectoria dibujada con velocidad, volante, peralte y fricción, y dibuja la simulación encima. Primero pide la trayectoria que se simula («Elija la trayectoria:»); si al pulsarlo hay una seleccionada, toma esa sin pedirla. Las plantillas no se simulan: elegir una da el error «Las plantillas no se simulan.» y vuelve a pedir la entidad. Una trayectoria con clics en marcha atrás tampoco: «No se simula con marcha atrás.», y se vuelve a pedir la entidad. Después abre el cuadro **Simular** de esa trayectoria, con cuatro datos y un margen avanzado: **velocidad** (km/h), **tiempo de tope a tope** del volante (s), **peralte** (%) y **fricción lateral** (vacía: la de la tabla). Mientras la fricción está vacía, a su lado se ve la de la tabla a la velocidad escrita, por ejemplo «0,28 (MOP, 30 km/h)», y cambia al escribir otra velocidad. Trae los últimos valores aceptados en la sesión o, la primera vez, 5 km/h, la norma de 6 s, 0 % y la fricción de la tabla. Los límites son los de siempre: velocidad y tiempo mayores que 0, peralte de −10 a 10 %, fricción de 0,05 a 0,5 y e + f mayor que 0. Un valor fuera de ellos vuelve a abrir el cuadro con lo escrito y la razón («No se simuló: …»). Al aceptarlo, se simula la trayectoria. Escape, al pedir la trayectoria o en el cuadro, cancela sin dibujar nada.

El cuadro **Simular** trae además una opción, que se guarda con la simulación (los dibujos guardados antes abren con los valores por defecto):

- **Margen de alcance (m)**: opción avanzada (0,05 por defecto, de 0,01 a 1). Es la distancia a la que puede quedar el final simulado de un clic del final dibujado para que cuente como alcanzado. Fuera del rango, el cuadro se abre de nuevo con la razón. Un margen mayor deja pasar desvíos mayores sin cortar la simulación en ese clic.

**Tiempo de tope a tope.** A la derecha de su casilla va la lista **Fuente**:

- **Norma: 6 s**, la opción por defecto. Es el tiempo que fija Austroads, *Design Vehicles and Turning Path Templates Guide*, AP-G34-23 (2023), §3.5, para todos los vehículos, con los giros trazados a 5 km/h (§3.1). La guía danesa de las curvas de giro (Vejregler, 2020) recomienda el mismo.
- **Vehículo**, con el tiempo publicado del vehículo que se simula, por ejemplo «Vehículo: 4,8 s» en la Cat 745. Es el que publica su fabricante. En los camiones y los buses de diseño de la VGU sueca, es el que da la propia norma: 7,4 s en los rígidos y 7 s en los articulados; en los vehículos tipo daneses, también, los 6 s de su guía. En el doble de Ontario, los 6 s de la guía de las combinaciones largas de su ministerio. En los de Islandia, los 6 s de la suya. En los de Irlanda, es el que imprime la lámina de cada uno: 3 s en el tracto con semirremolque y en el camión con remolque, 4 s en el automóvil y en el bus, y 6 s en el camión y en el bus articulado. En los de California, los 6 s que imprime la lámina de cada uno. Si no hay ninguno de los dos, es el de su clase en las láminas de giro de Auckland Transport (2024), solo si el vehículo cabe en esa clase como la definen las láminas, por su tipo y por su largo: 4 s en autos solos hasta 5,06 m y furgones solos hasta 6,36 m; 6 s en camiones rígidos de 8,3 a 12,6 m, camiones con remolque de 22,24 a 23,15 m, tractos con semirremolque de 17,9 a 19,38 m (un tracto solo no lo tiene), dobles semirremolques hasta 22,35 m, buses rígidos de 11,3 a 14,5 m, buses articulados hasta 19 m y carros de bomberos de 9,05 a 10,7 m. Cada tipo usa solo los largos de sus propias láminas. Los demás vehículos de diseño de las normas, y los automóviles y el tractor agrícola de la VGU, toman la norma, los 6 s de Austroads: las otras no dan un tiempo para ellos. Un vehículo propio hereda el del fabricante, el de la DN-GEO-03060, el de la VGU, el de las Vejregler, el de la guía islandesa, el del HDM, el de la guía de Ontario o el de la norma del vehículo de la biblioteca del que sale, aunque sea copia de otra copia; el de una clase se juzga por su propio tipo y largo. Los demás (los camiones mineros, las máquinas sin el dato de su fabricante, las motos, la bicicleta, el triciclo y los que no caben en su clase, como la F-150, el tracto Hino solo, el Yutong E9 o el bus Marcopolo de 15 m) no tienen un tiempo publicado, y su lista no trae esta opción. Cada valor, con su fuente, está en [Tiempo de tope a tope](fuentes-tope-a-tope.md).
- **Otro**, el que se escriba.

Elegir **Norma** o **Vehículo** escribe su tiempo en la casilla, y escribir en la casilla elige **Otro**. La lista abre en la opción aceptada la última vez en la sesión: con **Vehículo**, el tiempo del vehículo nuevo o, si no tiene uno publicado, **Norma**; con **Otro**, el tiempo aceptado.

Simular no se detiene a girar el volante: lo gira mientras avanza, a la velocidad dada y con el tiempo de tope a tope. Donde el Libre gira el volante detenido en un clic, Simular muestra si a esa velocidad alcanza a girarlo: si no, el volante va limitado desde el clic y el clic siguiente puede no alcanzarse. Para una maniobra a paso de caminata, baje la velocidad.

La simulación sigue el volante que pide el recorrido dibujado del centro del eje delantero, con dos límites: el volante no gira más rápido que lo que da el tiempo de tope a tope a esa velocidad, ni más cerrado que el radio mínimo por velocidad R<sub>v</sub> = v² / (127 · (e + f)) (o el tope del vehículo). Sin límites que actúen, lo simulado es lo dibujado. No hay un conductor que corrija: tras un límite, el vehículo sigue con el volante dibujado y se aparta. Un clic cuyo final simulado queda a más del **margen de alcance** (5 cm por defecto) del dibujado no se alcanza: la simulación se corta ahí, dibuja una línea hasta el clic y vuelve a partir desde la trayectoria dibujada en ese clic, con el vehículo como lo deja el dibujo en ese punto (sus unidades y su volante, sin pasar del límite por velocidad). Todos los clics, Libre, Arco o Recto, se recorren con los mismos límites: el volante instantáneo de las láminas de las normas es una convención de dibujo, y la simulación comprueba lo que puede hacer un conductor real. Los clics Libre con velocidad de dibujos anteriores se recorren con los ajustes del cuadro, no con su velocidad guardada.

Lo dibujado va en la capa `STEERLINE-SIMULACION` (color 4), encima de la trayectoria, que no cambia: por cada tramo simulado, el recorrido del eje delantero, la huella, las trazas de las ruedas y una silueta por clic (en una línea seguida, también las suyas). Van en rojo (color 1) las posturas que pasan el límite de articulación o en que el vehículo se pliega, los tramos del recorrido en que el volante no alcanza a girar lo que pide el dibujo y las líneas hasta los clics que no se alcanzan. El apartamiento es la distancia mayor del eje delantero simulado a la polilínea dibujada, muestreada cada 5 cm.

La simulación se guarda con la trayectoria (sus ajustes), así que se rehace igual al reabrir el dibujo y la ficha muestra sus valores. Simular de nuevo la reemplaza, y cada simulación se deshace con un solo `UNDO`. `EDIT`, `VEHICLE`, `UNCOUPLE`, `COUPLE`, `REMOVE` y `CONTINUE` la borran; `DELETE` la quita junto con la trayectoria; `SHEET` y `CLEARANCE` la conservan.

### Perfil de velocidad

El botón **Perfil** (`STLN PROFILE`) calcula la velocidad de operación a lo largo de una trayectoria dibujada y la muestra en el plano. Es una comprobación de diseño que complementa **Simular**: dice a qué velocidad se puede recorrer lo dibujado, no cambia la trayectoria.

El perfil es la velocidad de operación hacia adelante: una trayectoria con clics en marcha atrás no lo tiene. Elegirla da el error «No hay perfil de velocidad con marcha atrás.» y se vuelve a pedir la entidad. Si una trayectoria con perfil gana tramos en marcha atrás (por ejemplo, al continuarla con **Marcha atrás**), al redibujarla se le quita el perfil.

Primero abre el cuadro **Perfil de velocidad** con siete datos: **velocidad máxima** (km/h), **velocidad inicial** (km/h, de 0 a la máxima), **aceleración** y **desaceleración** (m/s², mayores que 0), **peralte** (%, de −10 a 10), **fricción lateral** (vacía: la de la tabla; fijada, de 0,05 a 0,5) y **marcas cada** (m, 1 o más). Con la fricción vacía, a su lado se ve la de la tabla a la velocidad máxima, como en **Simular**; en las curvas, donde la velocidad baja, la tabla da una fricción mayor. Trae los últimos valores aceptados en la sesión o, la primera vez, 50 km/h de máxima e inicial, 0,47 m/s² de aceleración, 1,40 m/s² de desaceleración, 0 % de peralte, la fricción de la tabla y marcas cada 10 m. Un valor fuera de rango vuelve a abrir el cuadro con lo escrito y la razón («No se dibujó: …»). Después pide una entidad de la trayectoria y, al final, el punto donde va el gráfico (el origen de sus ejes). Escape cancela sin dibujar nada.

Cada 0,5 m del recorrido del centro del eje delantero, la velocidad no pasa de tres límites:

- la velocidad máxima;
- la de la curva, v = √(127 · R · (e + f)) km/h, con R el radio del recorrido del centro del eje delantero (m), e el peralte y f la fricción lateral, ambos como fracción: es el radio mínimo por velocidad R = v² / (127 · (e + f)), despejado. Un recto no limita. Donde un clic Libre gira el volante en su lugar, la velocidad no pasa de la mayor a la que **Simular** alcanza ese clic: con el tiempo de tope a tope de la simulación de la trayectoria (sin ella, la norma, 6 s) y su margen de alcance. Un giro pequeño se hace andando, sin bajar la velocidad, y uno casi al tope, casi detenido. Con la fricción de la tabla (la de la norma del dibujo, como en «Simular»), f depende de la velocidad, y la velocidad es la que cumple v = √(127 · R · (e + f(v))). En un tramo en que el volante gira (los clics Libre con velocidad de dibujos anteriores, por ejemplo), el radio es el del giro de la carrocería, L / |sen δ|: la fricción lateral equilibra la aceleración centrípeta del vehículo, que gira con su carrocería. En un arco estable es el radio del centro del eje delantero, así que la transición se junta con el arco sin salto. El radio de cada muestra es el menor entre la muestra anterior y la siguiente, así que la velocidad nunca pasa del límite de la curva entre dos muestras;
- la aceleración y la desaceleración: partiendo de la velocidad inicial, el vehículo acelera con la aceleración dada y frena antes de cada curva con la desaceleración dada, para entrar a ella ya a su velocidad.

Lo dibujado va en la capa `STEERLINE-VELOCIDAD` (color 2):

- una marca perpendicular al recorrido cada «marcas cada» metros, desde el inicio, con la velocidad en ese punto («35 km/h»), leída al derecho;
- el gráfico de la velocidad (km/h) según el recorrido (m), de 40 × 16 m del dibujo, con sus ejes, marcas y números, la línea de la velocidad y el título «Perfil de velocidad – {vehículo}»;
- bajo el gráfico, una tabla: velocidad máxima y mínima del perfil, aceleración, desaceleración, peralte y fricción.

Las velocidades se rotulan en km/h enteros, hacia abajo: lo rotulado nunca pasa de lo calculado.

Pedirlo sobre una plantilla de giro (`STLN TEMPLATE`) también sirve: la plantilla sigue siéndolo. El perfil se guarda con la trayectoria (sus ajustes, la separación de las marcas y el punto del gráfico, en metros), así que se rehace con el recorrido nuevo al reabrir el dibujo y con `EDIT`, `REMOVE`, `CONTINUE`, `VEHICLE`, `UNCOUPLE`, `COUPLE`, `SHEET`, `SIMULATE`, `CLEARANCE` y `STYLE`; `DELETE` lo quita junto con la trayectoria. Pedirlo de nuevo lo reemplaza: una trayectoria tiene un solo perfil. Si al rehacerla el perfil ya no se puede calcular, la trayectoria se dibuja igual sin él. Cada perfil se deshace con un solo `UNDO`. Los dibujos guardados antes no tienen perfil y se abren igual.

### Choques y holgura

El botón **Choques** (`STLN CLEARANCE`), junto a **Perfil**, comprueba si el vehículo de una trayectoria cabe en el espacio que hay. Marca las soleras (bordillos) que pisan las ruedas y los obstáculos que toca la carrocería, marca dónde el vehículo pasa a menos de la separación que usted pide y escribe la distancia menor. No cambia la trayectoria.

Primero pide la trayectoria («Elija la trayectoria:»); si al pulsarlo hay una seleccionada, toma esa sin pedirla. Después abre el cuadro **Choques y holgura**:

- **Soleras o bordillos (ruedas)**: las capas con lo que las ruedas no pueden pisar. Se comparan con cada neumático, en su eje y con el giro que lleva en cada momento.
- **Muros y obstáculos (carrocería)**: las capas con lo que el vehículo no puede tocar, como muros, postes, conos o automóviles estacionados. Se comparan con la carrocería y con los neumáticos que asoman de ella.
- **Elegir en el dibujo**, bajo cada lista: cierra el cuadro, pide un objeto («Elija una solera:» o «Elija un obstáculo:») y vuelve al cuadro con la capa de ese objeto elegida. También sirve para lo que está dentro de un bloque o de una referencia externa. Enter vuelve al cuadro sin elegir nada. Un objeto de una capa sin líneas, como una que solo tiene textos, da el error «La capa TEXTOS no tiene líneas a la vista.» y se vuelve a pedir.
- **Separación a soleras (m)** y **Separación a obstáculos (m)**: la distancia que se pide a unas y a otros, de 0 a 10 m. La primera vez son 0 m y 0,30 m. Con 0 m, solo se marca lo que se toca.
- **Dibujar la holgura**: dibuja además una línea de trazos alrededor de la huella y de las ruedas que asoman de ella, a la distancia de **Separación a obstáculos (m)**. Con 0 m no se dibuja, porque quedaría encima de la huella.

Se elige por capas, no por objetos: cuenta todo lo que hay en la capa, también una solera rebajada que el vehículo cruza a propósito. Las listas traen las capas que tienen alguna línea a la vista, con las elegidas arriba. Si tampoco se admite que la carrocería pase por encima de la solera, elija su capa en las dos listas.

**Qué significa cada marca.**

| Marca | Significado |
|---|---|
| Banda roja, de 0,15 m de ancho | La parte de la línea que el vehículo toca. Si una rueda se sube a una solera, todo lo que hay entre donde sube y donde baja, y si pasa sobre una isla que queda entera bajo el vehículo, todo su borde. |
| Banda naranja, de 0,08 m de ancho | La parte que queda a menos de la separación. |
| Círculo rojo o naranja | Lo mismo, alrededor de un poste o de una pieza más pequeña que la banda. |
| Trazo con un número, por ejemplo «0,33 m» | La distancia menor, entre los dos puntos más cercanos: una para las soleras y otra para los obstáculos. Verde si cumple la separación, naranja si es menor y roja si el vehículo toca. |

De fábrica, el contorno de la carrocería también es rojo. Para distinguir mejor las marcas, dele otro color en **Estilo** (`STLN STYLE`).

La distancia menor se dibuja también cuando el vehículo pasa. El número va fuera de la huella, unido a su trazo por una línea fina. Con signo menos, el vehículo toca, y el número dice cuánto habría que correr esa línea para que pase: «-0,08 m» son 8 cm. Se mide desde el punto de la línea que más se mete hasta el costado del vehículo por donde ella sale: en una solera, el de afuera de la rueda que se sube; en un muro, el de la carrocería. Donde el recorrido parte o termina, como al llegar a un andén, se mide lo que la línea queda pasada de la cola o del frente del vehículo, si es menos. Lo que queda entero dentro de la huella, como un poste, un automóvil estacionado o una isla, se mide hacia donde menos haya que correrlo para que el vehículo no lo toque, y así también una línea de hasta 8 m, entera o en trozos, que la cruza de lado a lado. De una más larga se mide el ancho que cruza, y habría que correrla más que eso. Después de correr algo, repita el comando: si el vehículo pasa también por el otro lado, puede no bastar. El número se redondea al centímetro hacia el lado seguro: 0,339 m se escribe «0,33 m». Donde pasa más cerca se dibuja también la silueta del vehículo.

**Qué cuenta.** Cuenta lo que se ve en el espacio modelo, también dentro de los bloques y de las referencias externas. No cuentan las capas apagadas o congeladas, lo que esconde el recorte de un bloque o de una referencia, lo que dibujó Steerline, los textos, las cotas ni los puntos. Una línea cerrada y un relleno cuentan por su borde: un vehículo que parte dentro y no lo cruza no los toca. Un círculo de hasta 0,30 m de radio cuenta entero, como un poste, también si es un relleno o una polilínea.

**Qué no se puede comparar.** Se avisa, y nunca se da por libre:

- «3 objetos de las capas elegidas no se pueden comparar.»: suelen ser imágenes, mallas, sólidos 3D u objetos de otros programas.
- «La capa MURO no tiene líneas a la vista.»: está apagada o congelada, la esconde un recorte, quedó sin líneas o ya no existe.
- «Referencia externa sin cargar: calle.»: podría traer algo de las capas elegidas, y no está en el dibujo.

Si en una lista faltó algo por comparar, su distancia menor se dibuja solo si no cumple la separación: una que cumple podría no ser la menor. Si no hay ninguna línea que comparar, el comando responde «No hay líneas en las capas elegidas.» y no cambia nada. Si eso pasa al redibujar una trayectoria ya revisada, el aviso es el mismo, y la trayectoria queda sin marcas. Vuelven la próxima vez que se redibuje con alguna línea que comparar.

**Lo que tiene que cuidar usted.**

- **Los espejos.** El ancho de los vehículos de fabricante no los incluye, y el de los vehículos de norma puede no incluirlos. La separación a los obstáculos tiene que cubrirlos.
- **Las alturas.** No se consideran: una jardinera baja y un muro cuentan igual, y un alero cuenta como si llegara al suelo.
- **La separación.** Los 0,30 m del comienzo son un punto de partida, no lo que pide una norma. Escriba la que le exija quien revisa el plano.
- **La partida.** El vehículo parte en recto, con sus remolques alineados. Si en la obra llega girando, ocupa más: empiece con un recto largo (ver «Recomendación: rectos largos al inicio y al final»).

**Cuándo se rehace.** Las capas y las separaciones se guardan con la trayectoria, y las marcas se calculan de nuevo cada vez que se redibuja: con `EDIT`, `REMOVE`, `CONTINUE`, `VEHICLE`, `UNCOUPLE`, `COUPLE`, `SHEET`, `SIMULATE`, `PROFILE`, `STYLE` y `3D`. Si mueve, borra o agrega un obstáculo, las marcas no cambian solas: **repita el comando**. `COPY` y `BRANCH` no las llevan a la trayectoria nueva, y `DELETE` las quita junto con la trayectoria. Para quitar solo las marcas, repita el comando y acepte el cuadro con las dos listas vacías. Cada revisión se deshace con un solo `UNDO`.

Si la trayectoria está simulada, se comparan las dos huellas, la dibujada y la simulada, y vale la peor. En una trayectoria desenganchada, los remolques estacionados son también un obstáculo para el tractor si vuelve hacia ellos, siempre que haya alguna capa elegida en la lista de obstáculos.

El cuadro abre con lo que ya se eligió para esa trayectoria. Si no se ha revisado, abre con lo último que se eligió en el dibujo. En un dibujo donde aún no se ha usado, abre con las dos separaciones de la última vez, que se guardan en `separaciones.json`, junto a la carpeta de vehículos propios.

### Vehículos 3D

En **Biblioteca**, elija la vista **3D**. En un dibujo, use **Vista 3D** (`STLN 3D`) y elija una entidad de la trayectoria. Al poner las mallas, Steerline cambia el estilo visual de la vista a **Sombreado Gouraud + aristas** de Open CAD Studio (OCS); puede cambiarlo desde el selector de estilo visual de la vista. Cambie a una vista isométrica para verlas. Repita el comando para retirar las mallas (el estilo visual no cambia al retirarlas). En un estilo alámbrico solo se ven las líneas de la forma: contornos, pliegues, vidrios, faros, cierres de puertas y ruedas. Cómo se describen los automóviles con una ficha de forma y cómo se revisan está en [Modelos 3D](modelos-3d.md).

Las mallas van en las posturas de las siluetas en planta, calculadas igual: al inicio, en cada clic del usuario (no en los puntos del rastro de un arrastre), en cada cúspide de la marcha atrás, en las siluetas intermedias de una línea seguida (ver «Seguir una línea») y en las posturas con aviso. Las siluetas de «Siluetas cada (m):» de **Estilo** y las que agrega **Choques** no llevan malla. Una trayectoria lleva como máximo 200 mallas (de 5 a 33 posturas, según el vehículo): si tiene más posturas, se dibujan las que caben, repartidas a lo largo del recorrido y siempre con la primera y la última. Si la trayectoria tiene una simulación, van en las posturas de **Simular**, también en los tramos que vuelven a partir tras un clic no alcanzado. Una trayectoria que continúa otra (`BRANCH`) parte con las unidades como la otra las dejó, y sus mallas también. Cada unidad articulada toma su rumbo del motor.

`CONTINUE`, `EDIT`, `REMOVE`, `SHEET`, `SIMULATE`, `PROFILE`, `CLEARANCE`, `STYLE`, `UNCOUPLE` y `COUPLE` conservan las mallas y las redibujan; `BRANCH` y `COPY` las llevan a la trayectoria nueva. En una trayectoria desenganchada, las mallas son las del vehículo completo hasta el punto, las del conjunto estacionado, una vez, en el punto, y después solo las de la unidad delantera. Un vehículo «(sin remolque)» de la biblioteca toma la malla de la unidad delantera del completo, con su altura. Si el vehículo que pone `VEHICLE` no tiene altura, las mallas se retiran. Los modelos son ilustrativos: quedan dentro del largo, el ancho y la altura de cálculo de cada unidad, espejos incluidos, y solo las ruedas salen del ancho donde la planta ya las pone. Cada automóvil del catálogo lleva su carrocería: hatchback, liftback, crossover coupé, coupé de dos puertas, familiar, SUV o sedán, y cada pickup su cabina simple o doble; los automóviles de diseño son sedanes, SUV o camionetas (el P/T y el P/B de AASHTO y los dos de Alberta), y los propios, sedanes. Los buses urbanos de la Red llevan sus colores (techo y frente rojos, faldón blanco y vidrios negros), sin logotipos ni textos; los demás buses van en tonos suaves: los de fabricante, con los colores de su ficha o de sus fotos, y los de norma, con los de una red de su país; donde no los hay, con los de una flota cualquiera. Las mallas van en su propia capa, `STEERLINE-VEHICULO-3D`, con el color de cada pieza: el **Estilo** no les da color, tipo de línea ni grosor, y las posturas con aviso no se pintan de rojo en 3D (el rojo queda en la planta). Una malla con más vértices de los que caben en una entidad de OCS se parte en varias.

**Alturas.** Cada unidad lleva su altura total, del suelo al punto más alto, con las mismas reglas que las demás medidas: el documento, dónde está el valor y, si se deriva o se toma de otro vehículo, la regla. Una altura nunca es menor que la real: entre dos valores posibles se toma el mayor. Así, en un tracto con semirremolque, la altura total del conjunto que da la norma se aplica también al tracto; el modelo 3D dibuja la cabina hasta esa altura. La ficha muestra la altura de cada unidad y su procedencia (fabricante, norma, referencia o declarada), y el detalle está en [Alturas de vehículos](alturas-vehiculos.md). En **Crear vehículo**, una altura escrita queda como declarada; si cambia el largo o el ancho de una unidad y no su altura, la altura del vehículo base queda como referencia, derivada de él. En un archivo de vehículo propio basta `height = { metres = 3.5 }`: la ficha la muestra «sin fuente».

### Biblioteca y vehículo propio

La biblioteca incorpora también perfiles de minería, grúa móvil y carro bomba forestal. Consulte las [fichas de fabricante y configuración de giro](fuentes-vehiculos-especiales.md) y los [estudios de maniobra para transporte de palas eólicas](transporte-palas-eolicas.md).

**Dirección trasera.** En **Biblioteca → Especial — Grúa móvil → Tadano GR-500EXL**, elija **Solo delantera** o **Delantera y trasera en contrafase** antes de conducir. En contrafase el eje trasero vira hacia el lado opuesto al delantero. Con las ruedas a tope, el radio al centro del neumático delantero exterior pasa de **10,3 m a 6,0 m**. La simulación conserva los 3,80 m físicos entre ejes en ambos modos. [Ficha y convención del radio](fuentes-vehiculos-especiales.md) Desde la línea de comandos, `STLN LIBRARY <id>@CONTRAFASE` elige la contrafase y `STLN LIBRARY <id>@BOGIE<unidad>=<grados>` fija la consigna del bogie direccional de una unidad remolcada que lo declare (por ejemplo `@BOGIE2=12,5`, positivo a la izquierda).

Los remolques con bogie direccional declarado en su ficha muestran un mando por unidad en la biblioteca. Introduzca un ángulo en grados, positivo hacia la izquierda del remolque o negativo hacia la derecha. Cero centra el bogie. La consigna se conserva durante la maniobra y queda guardada con la trayectoria. Los vehículos con ejes traseros fijos conservan sus mandos habituales. [Cómo declarar un bogie en una ficha](transporte-palas-eolicas.md#dirección-del-bogie-en-steerline)

La maquinaria declara en su ficha cómo gira (`[units.rear_steering]`): `kind = "rear-only"` si solo gira el eje trasero (grúa horquilla, portacontenedores, cosechadora), `kind = "skid-steer"` si sus ruedas u orugas fijas giran por deslizamiento y `kind = "articulated-symmetric"` si se articula al centro. En la articulación central, `joint` es la distancia en metros del eje delantero a la unión: con ella se dibujan los dos bastidores, cada uno con su eje y su parte de la carrocería, y la huella no queda más angosta que la máquina real. Sin `joint`, la máquina se dibuja como un cuerpo rígido con la unión a media batalla, que al entrar y al salir de las curvas puede quedar más angosto que ella. Una motoniveladora, que gira sus ruedas delanteras y dobla el bastidor, declara `kind = "articulated-front-steer"`, con la unión `joint` y el tope de la articulación `max_articulation` (en radianes); `max_steer` es entonces el tope de las ruedas delanteras en su bastidor. Primero giran las ruedas y, con ellas a tope, se dobla el bastidor: a cada radio, la máquina articula lo menos posible y el tándem queda lo más adentro de la curva. Se dibujan sus dos bastidores, hacia adelante y en marcha atrás; las posturas en que el bastidor pasa de su tope, en un recorrido más cerrado que el giro mínimo, van en rojo.

**Lanza telescópica.** Los troncos de un maderero se apoyan en dos soportes giratorios, uno en la unidad que tira y otro en el remolque. Van como una unidad sin ruedas, que declara en su ficha `kind = "reach"` y `hitch`, los metros que el enganche de la lanza va detrás del soporte de la unidad que tira; el remolque es la unidad siguiente, y gira en el otro soporte. La lanza se alarga y se acorta en las curvas: la distancia entre los dos soportes (`towed_from_hitch` de los troncos) no cambia. La lanza guía el eje delantero del remolque (`steer_axle`) o, si no lleva uno, los ejes que van bajo su soporte: apuntan siempre a ese enganche, también en marcha atrás. Con el vehículo recto, la lanza mide 0,5 m o más; el eje delantero del remolque va en el soporte o delante de él, a 0,5 m o más del trasero, y el remolque no lleva dirección trasera propia. En **Crear vehículo**, la copia de un maderero cambia `hitch` en la casilla **Enganche de la lanza, detrás del soporte de la carga (m)**.

**Ejes que giran con la articulación.** El último eje del bus danés de 25 m gira al revés que la articulación que lo une al cuerpo de adelante. Su ficha lo declara en su unidad con `kind = "by-articulation"` y `ratio`, cuántas veces esa articulación: 0,92 en ese bus. `ratio` es mayor que 0 y no pasa de 2, y las ruedas no pasan de 60°.

**Planta en T.** Una unidad cuya planta no es un rectángulo la declara en su ficha con rectángulos centrados en su eje, cada uno con `from` y `to` (metros detrás del frente de la unidad) y su `width` (`[[units.body]]`): deben cubrir todo el largo sin huecos (pueden traslaparse), el más ancho mide el ancho de la unidad (`width`), a la altura de cada eje no son más angostos que sus ruedas rectas y sus esquinas son vivas (`corner_chamfer = 0`). Las ruedas que giran deben quedar cubiertas también giradas: el Kalmar DRG450 lleva sobre su eje trasero un rectángulo que cubre sus ruedas a cualquier ángulo. La huella, el contorno de la unidad en planta y el modelo 3D siguen esa forma (en el Kalmar, también la vista lateral), y la huella nunca queda más angosta que ella. Una copia hecha con **Crear vehículo** se calcula con el rectángulo de su largo por su ancho, más ancho que la T.

El botón **Biblioteca** (`STLN LIBRARY`) abre el cuadro de la biblioteca, con filtro por categoría o norma, selector **Lateral / Planta / 3D** y ficha de consulta. El botón **Crear vehículo** (`STLN CUSTOM`) abre el cuadro para definir un vehículo propio a partir de otro. Un archivo de la carpeta del usuario que es una versión anterior de un vehículo incluido (mismo id) se ignora y se usa el incluido. Cada vehículo articulado, incluido o propio, trae además su versión sin remolques al final de la lista: «{nombre} (sin remolque)», con id `{id}-sin-remolque`; se elige y se conduce como cualquier otro, y no se agrega si ya existe otro vehículo con ese id.

En la ficha **Giro y configuración** de la biblioteca, el **Radio al borde del neumático delantero exterior** se mide en el borde exterior del neumático delantero exterior de la unidad 1, con la dirección a fondo y en el modo de dirección elegido. Donde la fuente mide su radio en el centro de la huella del neumático o no dice dónde, este queda cerca de medio ancho de neumático por fuera del radio publicado (el Yutong E12, 10,12 m con 10,0 m publicados). La lista **Vehículo** muestra solo el nombre: desde la 1.0.3 la biblioteca no tiene el botón **Columnas…**, y el archivo `columnas-biblioteca.txt`, donde ese botón guardaba su elección, ya no se lee.

### Unidades del dibujo

Steerline calcula en metros y, si no se le dice otra cosa, toma la unidad del dibujo de su variable `INSUNITS`. Si el dibujo no declara unidad (`INSUNITS` = 0) o declara una que no se conoce, Steerline calcula como si el dibujo estuviera en metros.

Muchas plantillas métricas declaran milímetros o centímetros aunque las calles se dibujen en metros, y entonces el vehículo sale 1000 o 100 veces más grande que la calle. Para eso está la **tuerca** al final de la cinta: el botón **Configuración** del grupo del mismo nombre (`STLN SETTINGS`) abre el cuadro **Configuración de Steerline**, cuya sección **Unidades** tiene la lista **Unidades del dibujo**:

- **Según el dibujo**, la opción por defecto: como se explica arriba.
- **Milímetros**, **Centímetros**, **Metros**, **Kilómetros**, **Pulgadas**, **Pies**, **Millas** o **Yardas**, las unidades que ofrece OCS y en su orden: las trayectorias nuevas se dibujan en esa unidad, declare lo que declare el dibujo.

Las trayectorias ya dibujadas conservan la escala con que se dibujaron. Las otras secciones del cuadro son **Norma**, la tabla de la fricción lateral (ver «Norma de la fricción lateral»), y **Estilo**, que fija cómo se dibujan las trayectorias (ver «Estilo»).

La elección se guarda **en el dibujo**: cada dibujo tiene la suya y viaja con el archivo. Va en un registro propio (`UNITS`, en el diccionario `STEERLINE/SETTINGS` del dibujo), aparte de las trayectorias, y `INSUNITS` no cambia. La unidad se guarda como su código de `INSUNITS` (6 es metros, 2 es pies); los dibujos guardados antes con metros, centímetros o milímetros se leen igual. Guardarla es un solo paso de deshacer y deja el dibujo modificado; si en el mismo cuadro cambia también el estilo, los dos van en ese mismo paso. Aceptar el cuadro sin cambiar nada no escribe nada. Un dibujo sin ese registro, como todos los anteriores, se comporta exactamente como antes. Si el registro no se puede leer, Steerline sigue a `INSUNITS`.

Cada trayectoria guarda la escala con que se dibujó, así que `CONTINUE`, `BRANCH`, `COPY`, `EDIT` y `VEHICLE` la redibujan y la continúan con esa escala aunque después cambie `INSUNITS` o la unidad elegida en Configuración. Aceptar el cuadro con algún cambio descarta la conducción guardada, como los demás comandos que escriben en el dibujo: la siguiente empieza con la unidad nueva. Cancelado, o aceptado sin cambios, no la descarta: **Libre**, **Recto**, **Arco** y **Marcha atrás** la retoman donde iba.

### Norma de la fricción lateral

La sección **Norma** del cuadro **Configuración de Steerline** tiene la lista **Tabla de fricción lateral**, con la norma de la que **Simular** y **Perfil de velocidad** toman la fricción cuando su casilla queda vacía:

- **MOP (Chile)**: basada en el *Manual de Carreteras*, Volumen 3, del MOP; de 25 a 100 km/h.
- **AASHTO (EE. UU.)**: basada en AASHTO, *A Policy on Geometric Design of Highways and Streets*, 7.ª edición (2018); de 15 a 130 km/h.
- **Norma 3.1-IC (España)**: basada en la Norma 3.1-IC Trazado (Orden FOM/273/2016); de 40 a 140 km/h.
- **Sétra 2006, confort (Francia)**: derivada de los radios mínimos del umbral *confort* del Sétra, *Comprendre les principaux paramètres de conception géométrique des routes* (2006), porque Francia no publica una tabla de fricción lateral; de 50 a 130 km/h.
- **DM 2001 extraurbane (Italia)**: basada en el DM 5 novembre 2001 de Italia, *Norme funzionali e geometriche per la costruzione delle strade*, fila de las vías extraurbanas (tipos A, B, C y F); de 40 a 140 km/h.
- **DM 2001 urbane (Italia)**: basada en la misma tabla del DM 5 novembre 2001, fila de las vías urbanas (tipos D, E y F); de 25 a 80 km/h.
- **Kozorei (Japón)**: basada en la tabla del comentario del 道路構造令 que reproduce el MLIT, «道路構造令について（３）～道路構造の各規定～», sección «４ 線形», p. 77, «表 最小曲線半径の算定値»; de 20 a 120 km/h.
- **Gujo Gyuchik (Corea)**: basada en la tabla 5-1 del comentario de MOLIT al 도로의 구조·시설 기준에 관한 규칙 (해설, diciembre de 2021), p. 225; de 20 a 120 km/h.
- **CJJ 37-2012 (China)**: basada en la tabla 9 de la explicación de la cláusula 6.2.2 de la CJJ 37-2012, la norma china de las vías urbanas, fila del valor límite del radio mínimo con peralte; de 20 a 100 km/h.
- **NOM-004-SEDATU-2023 (México)**: basada en la tabla 29 de la NOM-004-SEDATU-2023, «Estructura y diseño para vías urbanas»; de 30 a 80 km/h.
- **SCT 2018, intersecciones (México)**: basada en la Tabla VII.11 del *Manual de Proyecto Geométrico de Carreteras* de la SCT (edición 2018), la de las curvas en intersecciones, por velocidad en el ramal o la rampa; de 25 a 70 km/h. Para el camino abierto, el manual da los valores de AASHTO: use **AASHTO (EE. UU.)**.
- **DG-2018 (Perú)**: basada en la Tabla 302.02 del *Manual de Carreteras: Diseño Geométrico* DG-2018 del MTC, la de los radios mínimos y peraltes máximos, que da la misma fricción con cada peralte máximo; de 30 a 130 km/h. En las intersecciones canalizadas, la Tabla 502.04 del manual admite más, de 0,31 a 25 km/h a 0,16 a 65 km/h: escriba ese valor en la casilla **Fricción lateral**.
- **DNER 1999 (Brasil)**: basada en el Quadro 5.4.3.1 del *Manual de projeto geométrico de rodovias rurais* del DNER (IPR 706, 1999), el de los coeficientes de fricción transversal máximos admisibles, una sola fricción con cualquier peralte máximo; de 30 a 120 km/h. Para las intersecciones, la Tabela 41 del *Manual de projeto de interseções* del DNIT (IPR 718, 2005) da, de 30 a 70 km/h, los valores de AASHTO: use **AASHTO (EE. UU.)**.
- **MRWA 2026 (Australia Occidental)**: basada en la Table 7.5 del *Main Roads Supplement to the Austroads Guide to Road Design – Part 3: Geometric Design* de Main Roads Western Australia (junio de 2026), su columna del máximo deseable, una sola tabla para coches y camiones, porque Main Roads diseña toda vía para camiones; de 30 a 110 km/h.
- **Austroads 2026 (Australia)**: basada en la Table 7.5 de la *Guide to Road Design Part 3: Geometric Design* de Austroads (edición 4.0, junio de 2026), su columna del máximo deseable de los coches; de 40 a 130 km/h. En Australia Occidental, el suplemento de Main Roads la reemplaza: use **MRWA 2026 (Australia Occidental)**.
- **VGU 2024 (Suecia)**: basada en la fórmula de la fricción lateral de diseño de la VGU de Trafikverket (*Vägars och gators utformning: Krav, Grundvärden*, publicación 2024:148, apartado 3.1.3), la de la conducción suave; de 10 a 130 km/h.
- **LO 30/2013 (Finlandia)**: basada en la Taulukko 2.5 de *Tien suuntauksen suunnittelu* (Liikenneviraston ohjeita 30/2013), su columna «Hyvä/tyydyttävä» (nivel bueno y satisfactorio), la de menor fricción; de 30 a 120 km/h.
- **WR-D-24-2 (Polonia)**: basada en la fórmula (6.2.1) de la directriz de calles WR-D-24-2, *Wytyczne projektowania ulic. Część 2* (2026), con la fricción de la clase GP, la menor, de 60 a 80 km/h; de 30 a 80 km/h. Es solo para calles: en las carreteras fuera de las ciudades, la WR-D-22-2 hace depender la fricción también del peralte.
- **N-V120 (Noruega)**: basada en la Tabell 2.16.2—1 de la guía N-V120 de Statens vegvesen, *Premisser for geometrisk utforming av veger* (2022), su fila del factor de seguridad 1,10, la de menor fricción; de 40 a 110 km/h.
- **MOTC 2026 (Taiwán)**: basada en la tabla 3.2 de la norma de carreteras del MOTC, el Ministerio de Transportes y Comunicaciones de Taiwán (公路路線設計規範, julio de 2026), su columna de la vía principal, la de menor fricción; de 20 a 120 km/h.
- **Vejregler 2023 (Dinamarca)**: basada en la Figur 7.1 del manual de Vejdirektoratet, *Grundlag for udformning af trafikarealer* (2023), su columna de la fricción lateral; de 30 a 130 km/h.
- **BC MoTI 2019 (Canadá)**: basada en el suplemento de Columbia Británica a la guía de la TAC, *BC Supplement to TAC Geometric Design Guide* (abril de 2019), con la fricción con que calcula sus radios y sus peraltes (Table 330.B); de 40 a 130 km/h.
- **RDM 1.3 (Kenia)**: basada en la Table 3.14 del *Road Design Manual*, volumen 1, parte 3 (2025), fila de las carreteras pavimentadas; de 25 a 120 km/h. En las no pavimentadas, el manual da menos: escriba ese valor en la casilla **Fricción lateral**.
- **MOPC 2019 (Paraguay)**: basada en la Tabla 3.1_18 del *Manual de Carreteras del Paraguay* (MOPC, revisión 2019), la de los radios mínimos; de 30 a 120 km/h. En las intersecciones canalizadas, la Tabla 3.1_51 del manual admite más, de 0,31 a 25 km/h a 0,16 a 65 km/h: escriba ese valor en la casilla **Fricción lateral**.
- **PDGJ 2021 (Indonesia)**: basada en la Tabel 5-18 de la *Pedoman Desain Geometrik Jalan* de Bina Marga (Pedoman No. 13/P/BM/2021), la de los radios mínimos; de 20 a 120 km/h. En los ramales de giro de una intersección, la guía de intersecciones de 2024, de la misma dirección, admite más, de 0,34 a 20 km/h a 0,16 a 80 km/h: escriba ese valor en la casilla **Fricción lateral**.
- **Hanchayot 2020 (Israel)**: basada en dos directrices de Israel: hasta 50 km/h, la tabla 4.4 de las de calles urbanas (*Hanchayot le-tichnun rechovot be-arim*, 2020), y desde 60 km/h, la tabla 5.1 de las de carreteras interurbanas (Netivei Israel, 2018); de 30 a 120 km/h.
- **Red Book 2000 (Sudáfrica)**: basada en la Table 7.12 de las *Guidelines for Human Settlement Planning and Design*, el «Red Book» (volumen 2, capítulo 7, 2000), la de los radios mínimos de las vías urbanas; de 30 a 120 km/h. La guía que reemplazó esa edición en 2019 no trae fricción lateral.
- **RDG 2023 (Ghana)**: basada en la Table 7.2 de la *Ghana Road Design Guide 2023* del Ministry of Roads and Highways, la de la fricción que recomienda para el diseño; de 20 a 120 km/h. Es la misma que la japonesa, valor por valor. En los ramales de los enlaces, la guía admite curvas más cerradas, sin decir con qué fricción: en ellos, la casilla **Fricción lateral** acepta otro valor.
- **SOPTRAVI 1996 (Honduras)**: basada en la Tabla 3-I-6 del *Manual de Carreteras* de la SOPTRAVI, tomo 3, *Instrucciones de Diseño* (diciembre de 1996), la de los radios mínimos absolutos, que da la misma fricción con cualquier peralte; de 30 a 100 km/h. En las curvas de una intersección, el manual dice que se acepta una fricción mayor, y no da cifras.
- **HHShN 32-01 (Armenia)**: basada en la tabla 7 de las normas de construcción de carreteras de Armenia (*Avtomobilayin chanaparhner*, HHShN 32-01-2022); de 40 a 150 km/h. Rige fuera de los poblados: en las calles, las reglas armenias (HHKN 30-101-2025, tabla 9) dan 0,01 menos de 40 a 60 km/h, y ese valor se escribe en la casilla **Fricción lateral**.
- **ANE 2019 (Mozambique)**: basada en el *Manual de Dimensionamento Geométrico* de la Administração Nacional de Estradas (2019), la menor de sus dos tablas de las carreteras pavimentadas, la Tabela 4-3 y la Tabela 5-1; de 30 a 120 km/h. En las no pavimentadas, el manual da menos: escriba ese valor en la casilla **Fricción lateral**.
- **HDM 2023 (California)**: basada en la Figure 202.2 del *Highway Design Manual* de Caltrans (capítulo 200, septiembre de 2023), con sus velocidades, en millas por hora, llevadas a km/h; de 32 a 129 km/h. Es la tabla de AASHTO en millas por hora: desde 32 km/h, **AASHTO (EE. UU.)**, la misma en km/h, no se aparta de ella más de 0,007.
- **RGDM 2011 (Tanzania)**: basada en la Table 6-4 del *Road Geometric Design Manual* del Ministry of Works (edición de 2011); de 30 a 120 km/h. El manual calcula con ella los radios mínimos de las carreteras con capa bituminosa y no da valores para el ripio.
- **RDA 2019 (Zambia)**: basada en la Table A1-2 del *Low Volume Roads Manual* de la Road Development Agency (volumen 2, noviembre de 2019), fila de los caminos pavimentados; de 30 a 120 km/h. En una calle, el manual da menos a 30 y a 40 km/h, 0,19 y 0,18, y en los caminos no pavimentados, menos a toda velocidad: escriba ese valor en la casilla **Fricción lateral**.
- **LVRM 2020 (Malaui)**: basada en la Table A1-2 del *Low Volume Roads Manual*, volumen 2 (2020), el manual de los caminos y las calles de poco tránsito, fila de los caminos pavimentados; de 30 a 120 km/h. En los no pavimentados, el manual da menos, y en las calles urbanas, también a 30 y 40 km/h, 0,19 y 0,18: escriba ese valor en la casilla **Fricción lateral**.
- **ERA 2013 (Etiopía)**: basada en el *Geometric Design Manual – 2013* de la Ethiopian Roads Authority, la menor de sus dos tablas de las carreteras pavimentadas, la Table 8-1 y la Table B-1; de 20 a 120 km/h. En las no pavimentadas, el manual da menos: escriba ese valor en la casilla **Fricción lateral**.
- **MRB 2013 sin pavimentar (Sudán del Sur)**: basada en la Table 6.13 del *South Sudan Low Volume Roads Design Manual* (volumen 1, 2013), del Ministry of Roads and Bridges, la fila de los caminos sin pavimentar; de 20 a 80 km/h. En los pavimentados, el manual solo da intervalos, y sus radios mínimos son los del manual de Etiopía: use **ERA 2013 (Etiopía)**.

Las tablas de Japón, de Corea y de China son de comodidad, para las curvas de una vía, y la de Ghana repite la japonesa: a velocidad de maniobra son las más bajas. En una curva de 15 m de radio sin peralte dan 16,9 km/h, las de Japón y de Ghana, y 17,5 km/h, las de Corea y de China, y las demás, de 18,0 km/h (la DG-2018, la LO 30/2013, la BC MoTI 2019 y la RGDM 2011) a 24,7 km/h (la SCT).

Las tablas y sus fuentes están en [fuentes-friccion-lateral.md](fuentes-friccion-lateral.md). Para otra norma, se escribe en la casilla **Fricción lateral** el valor que esa norma pida.

**Dónde se guarda.**

- La norma se guarda **en el dibujo**, en el registro `STANDARD` del diccionario `STEERLINE/SETTINGS`, junto al de las unidades. Guardarla es un solo paso de deshacer y no redibuja nada.
- La norma elegida, una vez guardada, queda además como la predeterminada, en `norma.txt`, junto a `vehiculo-actual.txt`. Un dibujo sin norma guardada, o con un registro dañado, usa la predeterminada; al instalar, o si `norma.txt` no dice una tabla que esta versión conozca, es MOP. Con una tabla que guardó una versión más nueva de Steerline, **Simular** y **Perfil** dan un error y no empiezan.
- La primera simulación o el primer perfil que se aceptan en un dibujo sin norma la guardan en el dibujo, en el mismo paso de deshacer: desde ahí, ese dibujo la conserva aunque la predeterminada cambie.
- Cada simulación y cada perfil guardan la norma con que se calcularon, así que cambiar la norma del dibujo no cambia lo ya dibujado: para usar la nueva, hay que simular o dibujar el perfil de nuevo. Las simulaciones y los perfiles guardados antes de que hubiera normas usan la tabla del MOP, como siempre.

### Recomendación: rectos largos al inicio y al final

Empiece y termine cada trayectoria con **rectos de varias distancias entre ejes**. El vehículo parte con sus ejes y articulaciones alineados; si el primer giro viene enseguida, la huella inicial no representa un vehículo que ya venía en régimen. Lo mismo al salir: un recto final largo deja que el vehículo se enderece y muestra el barrido completo de la cola.

## Comandos

Todos empiezan por la palabra `STLN`, seguida de la acción, en inglés en todos los idiomas, y no distinguen mayúsculas. En la línea de comandos de OCS, Espacio termina lo escrito, como Enter, así que se escriben en dos partes: `STLN` y Espacio (o Enter) pregunta «Acción <DRIVE>:», y la acción (por ejemplo `TEMPLATE`) con Espacio o Enter la corre. Enter solo conduce, como `STLN DRIVE`, y un clic en el dibujo empieza a conducir en ese punto. `LIBRARY`, `VEHICLE` y `CUSTOM` preguntan después el id del vehículo, que termina con Enter, porque ahí Espacio escribe un espacio; Enter sin él abre su cuadro. Con `>` delante, Espacio no termina la línea y el comando se escribe entero: `>STLN LIBRARY <id>`. OCS también sugiere los comandos de Steerline mientras se escribe: Enter o Espacio corre el marcado. El botón **Comandos**, junto a la tuerca en el grupo «Configuración» de la cinta (`STLN COMMANDS`), abre el cuadro **Comandos de Steerline**, que los lista en dos columnas: el comando y, a su lado, lo que hace, en una línea. Es solo para consultarlo: no tiene casillas, se cierra con **Cerrar** o Escape y no escribe nada en el dibujo. Pulsado en medio de una conducción, al cerrarse la retoma donde iba, como el cuadro **Volante**. En el grupo **Trayectoria** de la cinta, **Libre** y **Recto** van en una columna, y **Arco** y **Marcha atrás** en la siguiente. **Volante**, **Plantilla** y **Estilo** ya no tienen botón en la cinta: siguen como comandos (`STLN STEERING`, ajuste avanzado; `STLN TEMPLATE`, giro estándar; `STLN STYLE`, que abre el cuadro de la tuerca). **Editar**, **Quitar tramo**, **Desenganchar**, **Enganchar** y **Borrar** van en el menú **Editar** de la cinta, en ese orden: la cara del botón muestra el ícono y el nombre del último elegido (al empezar, **Editar**) y lo corre al pulsarla.

| Comando | Qué hace |
|---|---|
| `STLN` | Pregunta la acción: la palabra la corre, Enter conduce y un clic empieza a conducir en ese punto. |
| `STLN DRIVE` | Botón **Conducir**: conduce el vehículo actual por el plano (ver «Cómo se usa»). |
| `STLN FOLLOW` | Botón **Seguir línea**: el vehículo actual recorre una línea ya dibujada (ver «Seguir una línea»). |
| `STLN CONTINUE` | Pide una entidad de una trayectoria dibujada y la continúa desde donde terminó. |
| `STLN BRANCH` | Menú del botón **Continuar**: pide una entidad de una trayectoria y empieza una trayectoria **nueva** en su postura final, con el mismo vehículo y las unidades como las dejó (ver «Continuar como nueva y copiar»). La original no cambia. |
| `STLN COPY` | Menú del botón **Continuar**: pide una entidad de una trayectoria, la duplica con un id nuevo y los mismos pasos, y continúa la copia. La original no cambia. |
| `STLN FREE` / `STLN STRAIGHT` / `STLN ARC` | Botones **Libre**, **Recto** y **Arco**: retoman la conducción en curso en ese modo (ver arriba). |
| `STLN REVERSE` | Botón **Marcha atrás**: retoma la conducción en curso con el sentido de marcha cambiado, en el mismo modo; en marcha atrás, el centro del eje trasero va a cada punto (ver «Marcha atrás», arriba). |
| `STLN STEERING` | Ajuste avanzado: abre el cuadro con el radio de giro del Libre y del Arco para los clics siguientes. Ya no tiene botón en la cinta. |
| `STLN EDIT` | Menú **Editar**, **Editar**: pide una entidad de la trayectoria, luego el punto del recorrido que quiere mover (el más cercano al clic) y su nueva posición, con vista previa. Redibuja la trayectoria completa desde los datos guardados, aunque haya borrado algunas de sus entidades. Un clic que con el cambio ya no se alcanza no se pierde: el vehículo lo salta y va al siguiente, y una recta roja va desde donde lo saltó hasta el clic. Se marca igual un clic **Recto** al que el vehículo solo se acerca, porque con el cambio pide un giro más cerrado que el mínimo. Se puede mover como los demás y, si otro cambio lo vuelve a alcanzar, el recorrido pasa de nuevo por él. |
| `STLN REMOVE` | Menú **Editar**, **Quitar tramo**: pide una entidad de la trayectoria y le quita el último tramo (redibuja con los que quedan) o, si su último clic no se alcanza, ese clic. Una trayectoria de un solo tramo no se acorta: se quita con `STLN DELETE`. |
| `STLN VEHICLE [id]` | Botón **Cambiar vehículo**: abre la biblioteca (el cuadro de **Biblioteca**, con el título «Biblioteca de vehículos — Cambiar vehículo») y rehace con el vehículo elegido la trayectoria que estaba seleccionada al pulsar el botón o, si no había una sola seleccionada, la que se elija después. La trayectoria conserva su id, su inicio y sus clics con sus modos (marcha atrás incluida), que se resuelven de nuevo con el vehículo nuevo, y se reemplaza en un solo `UNDO`. Un clic que el vehículo nuevo ya no alcanza queda marcado en rojo, como con `EDIT`; si no queda ningún tramo, lo dice y pide otra trayectoria. Cancelar el cuadro no cambia nada, y el vehículo actual, con que se conduce, tampoco cambia. Con `id`, usa ese vehículo sin abrir la biblioteca y pide la trayectoria. |
| `STLN UNCOUPLE` | Menú **Editar**, **Desenganchar**: pide la trayectoria («Elija la trayectoria a desenganchar:») y después el punto («Elija el punto donde desenganchar:»): el comienzo o un clic, marcados como en **Editar**. Se toma el más cercano. Hasta el punto va el conjunto; los remolques quedan estacionados ahí, una vez (silueta y modelo `3D`) y dentro de la huella, y después sigue el tractor solo, por los mismos clics. Las trazas de las ruedas de los remolques terminan en el punto. En el comienzo, los remolques quedan donde parten. `SIMULATE` hace lo mismo. Se deshace con un solo `UNDO`; desenganchar de nuevo mueve el punto. `EDIT`, `REMOVE` y `VEHICLE` conservan el punto mientras su clic exista, y `VEHICLE`, además, mientras el vehículo nuevo tenga remolque; si ese clic no se alcanza, el conjunto va entero hasta el final. `CONTINUE` y `COPY` siguen con el tractor solo y conservan el punto; `BRANCH` parte con el tractor solo. Con un vehículo rígido da el error «El vehículo no tiene remolque.» y vuelve a pedir la trayectoria. Para conducir así desde el comienzo, elija ese vehículo: cada articulado trae su versión sin remolque en la biblioteca (`STLN LIBRARY {id}-sin-remolque` o la lista de `STLN LIBRARY`) y también sirve en `STLN VEHICLE {id}-sin-remolque`. |
| `STLN COUPLE` | Menú **Editar**, **Enganchar** («Elija la trayectoria a enganchar:»): dibuja la trayectoria entera de nuevo, en un solo `UNDO`. La de un vehículo «(sin remolque)» (un desenganche de una versión anterior, o dibujada con ese vehículo de la biblioteca) se rehace con `{id}`, de la biblioteca o de la carpeta del usuario; si no está, da el error «No hay un vehículo con id «{id}».». Una que no está desenganchada da el error «La trayectoria no está desenganchada.» y vuelve a pedir la trayectoria. Desenganchar y enganchar borran la simulación, como `VEHICLE`. |
| `STLN SIMULATE` | Botón **Simular**: pide una entidad de la trayectoria (o toma la seleccionada), abre su cuadro **Simular** (velocidad, tiempo de tope a tope, peralte y fricción) y dibuja encima la simulación, en `STEERLINE-SIMULACION` (ver «Simular»). Volver a simularla la reemplaza. |
| `STLN PROFILE` | Botón **Perfil**: abre el cuadro **Perfil de velocidad** (velocidad máxima e inicial, aceleración, desaceleración, peralte, fricción y separación de las marcas), pide una entidad de la trayectoria y el punto del gráfico, y dibuja su perfil de velocidad en `STEERLINE-VELOCIDAD` (ver «Perfil de velocidad»). Pedirlo de nuevo lo reemplaza. |
| `STLN CLEARANCE` | Botón **Choques**: pide una entidad de la trayectoria (o toma la seleccionada), abre el cuadro **Choques y holgura** (las capas de soleras y las de obstáculos, y la separación a unas y a otros) y marca en `STEERLINE-CHOQUES` lo que el vehículo toca, lo que queda a menos de la separación y la distancia menor (ver «Choques y holgura»). Repetirlo reemplaza las marcas. |
| `STLN SHEET` | Botón **Ficha**: pide una entidad de la trayectoria y un punto (la esquina inferior izquierda de la ficha) y dibuja junto a la trayectoria la ficha de su vehículo (ver «Flechas y ficha»). Pedirla de nuevo la mueve: una trayectoria tiene una sola ficha. |
| `STLN STYLE` | Sin botón propio: abre el cuadro **Configuración de Steerline**, el de la tuerca, cuya sección **Estilo** tiene el color, el tipo de línea y el grosor de cada componente, el relleno de la huella y las siluetas por distancia; al aceptarlo, un estilo nuevo se guarda en el dibujo y redibuja todas sus trayectorias (ver «Estilo»). |
| `STLN TEMPLATE` | Giro estándar (sin botón en la cinta): abre el cuadro «Plantilla de giro» (ángulo, lado y radio), pide el punto inicial del centro del eje delantero y la dirección, y dibuja un giro estándar del vehículo actual (ver «Plantillas de giro»). |
| `STLN CORNER` | Botón **Esquina**: abre el cuadro «Giro en esquina» (ángulo, lado, radio, distancias de entrada y de salida, rótulos), pide el punto inicial del centro del eje delantero y la dirección, y dibuja un giro de cualquier ángulo (ver «Giro en esquina»). |
| `STLN DELETE` | Menú **Editar**, **Borrar**: quita una trayectoria: todas las entidades que llevan su id y su registro guardado, la ficha incluida. |
| `STLN 3D` | Botón **Vista 3D**. Alterna las mallas sobre una trayectoria dibujada o simulada. |
| `STLN LIBRARY [id]` | Sin `id`, abre la biblioteca con filtro por categoría o norma, vistas acotadas y ficha de consulta. Con `id`, fija el vehículo actual. La selección se recuerda al reabrir OCS (en `vehiculo-actual.txt`, junto a la carpeta de vehículos propios). Si falta el vehículo guardado, Steerline usa el Yutong E12. |
| `STLN CUSTOM [id base]` | Abre un diálogo para definir un vehículo propio a partir del vehículo `id base` (sin él, el vehículo actual). Pide el nombre del vehículo nuevo y sus medidas por unidad (el id se arma solo, con el prefijo `propio-` y el nombre). Al guardarlo queda como vehículo actual. |
| `STLN SETTINGS` | Botón **Configuración** (la tuerca, en el grupo «Configuración» al final de la cinta): abre el cuadro **Configuración de Steerline**, con las unidades del dibujo de las trayectorias nuevas, la norma de la fricción lateral y el estilo de las trayectorias, y guarda en el dibujo lo que cambie (ver «Unidades del dibujo», «Norma de la fricción lateral» y «Estilo»). |
| `STLN COMMANDS` | Botón **Comandos**, junto a la tuerca: abre el cuadro **Comandos de Steerline**, con cada comando y lo que hace, solo para consultarlo. No escribe nada en el dibujo; pulsado en medio de una conducción, al cerrarse la retoma, como **Volante**. |

Hay además un comando interno, `STLN FINISH <n>`, que el complemento envía solo al pulsar Enter para escribir el dibujo; no hace falta escribirlo. Otro comando interno, `STLN RESUME`, lo envía el cuadro **Volante** al cerrarse para retomar la conducción en curso; tampoco hace falta escribirlo. Otro comando interno, `STLN PICK <acción>:<id>`, lo envía el cuadro de la biblioteca que se abre cuando el vehículo actual ya no está, para fijar el vehículo elegido y seguir con el comando que lo pedía; tampoco hace falta escribirlo. Al elegir la trayectoria, **Simular** envía `STLN SIMULATE <id>`, y **Choques**, `STLN CLEARANCE <id>`, que abren el cuadro de esa trayectoria; tampoco hace falta escribirlos.

### Seguir una línea

Con el botón **Seguir línea** (`STLN FOLLOW`), el vehículo actual recorre una línea que ya está en el dibujo: una línea, un arco, una polilínea, una spline o una alineación civil, el eje de un camino con sus curvas y sus clotoides. Se elige con un clic, y el vehículo parte alineado con ella desde el extremo más cercano a ese clic, medido a lo largo de la línea, hasta el otro, con el centro del eje delantero sobre la línea. Una línea cerrada se recorre una vez, desde el clic y en el sentido en que se dibujó, o desde un poco más atrás si el clic queda tan cerca de una esquina que el vehículo no alcanza a tomarla; como el vehículo parte alineado, la huella de sus primeros metros queda más angosta que la de uno que ya venía girando. Un círculo o una elipse no se siguen: una rotonda se dibuja como polilínea cerrada. Todo se dibuja en un solo `UNDO`.

- **Cuánto se aparta.** Donde la línea no gira más cerrada que el vehículo, el centro del eje delantero va sobre ella: se aparta menos de 1 cm al pasar de un recto a una curva de 15 m de radio, y menos todavía en las más abiertas. Los vértices suaves entre dos rectos, como los de una curva dibujada con rectos cortos, se redondean y pasa a unos 5 cm de ellos, o a lo que pida su radio mínimo. Un giro más cerrado que el vehículo, como una esquina viva, lo toma por dentro con su radio mínimo, como un conductor, y vuelve a la línea. Si así no cabe, como en un retorno más angosto que su círculo de giro, se abre lo que le falta y vuelve a ella; dos giros opuestos muy seguidos, como un desfase de la línea, los toma juntos, en una S. Los errores de dibujo no se recorren: un nudo de menos de 2 m de línea, un gancho de menos de 1 m al final o el traslape de dos líneas mal unidas. Si la línea se acaba antes de que el vehículo pueda volver a ella, la trayectoria termina donde quedó, cerca del final. Si gira tanto que el vehículo se aleja demasiado de ella, el comando responde «El vehículo no puede seguir esa línea.». No cuenta el radio fijado en **Volante**.
- **Lo que queda.** Es una trayectoria como las demás: se continúa, también en marcha atrás, se simula, lleva perfil de velocidad y cambia de vehículo con `VEHICLE`, que recorre la misma línea con el otro, si la puede seguir. Tiene un solo clic, en el final de la línea: `EDIT` y `UNCOUPLE` ofrecen ese punto y el inicial. En una línea cerrada están en el mismo lugar: delante de él, por donde sale el vehículo, se elige el inicial, y detrás, por donde llega, el final. Con `EDIT`, llevar uno de los dos hacia adentro acorta la línea, y hacia afuera, la prolonga. Lleva siluetas a no más de 25 m una de otra y, con `3D`, un modelo en cada una mientras quepan (ver «Vehículos 3D»); en una línea de más de 1 km van más separadas, en 40 partes. Al simularla, el vehículo se compara con la línea cada 25 m a lo más: si a esa velocidad el volante no alcanza a girar lo que ella pide y queda a más del margen de alcance, vuelve a partir de ella ahí, con una silueta más.
- **Límites.** La línea puede medir hasta 12 km con un vehículo de una unidad, 6 km con uno de dos (un tractor con su semirremolque) y menos con más remolques, porque el cálculo de la huella crece con ellos. La trayectoria guarda los puntos de la línea y no un vínculo con ella: si después la línea cambia, la trayectoria no, y hay que seguirla de nuevo. De lo que dibuja Steerline, se puede seguir solo el recorrido de otra trayectoria. Mientras no se continúe, el de una línea seguida vale por la línea misma, así que otro vehículo la recorre con otro clic en ella, también si OCS lo copió o lo movió.

### Continuar como nueva y copiar

El botón **Continuar** tiene un menú con tres formas de continuar una trayectoria, todas con un solo `UNDO` y sin tocar la original salvo la primera:

- **Continuar** (`STLN CONTINUE`): agrega los puntos nuevos a la misma trayectoria.
- **Continuar como nueva** (`STLN BRANCH`): una trayectoria nueva, con id propio, que parte en la postura final de la elegida (el centro del eje delantero y su rumbo) con el mismo vehículo. Sus siluetas parten con las unidades **como las dejó** la original, no alineadas: un camión articulado que termina girado sigue girado, así que la huella es continua. Esas posturas se guardan con la trayectoria nueva (campo `initial_units`, opcional: sin él, o en las trayectorias que parten alineadas, el vehículo parte alineado). Si luego le cambia el vehículo con `VEHICLE`, las posturas se descartan y la trayectoria parte alineada, porque eran las de otro vehículo. `UNCOUPLE` no las cambia. Desde una trayectoria desenganchada, `BRANCH` parte con la unidad delantera sola (el vehículo «(sin remolque)»), como la deja el final. `COUPLE`, en una trayectoria desenganchada por una versión anterior, las descarta, como `VEHICLE`. Si termina con Enter sin ningún punto, no se dibuja nada.
- **Copiar y continuar** (`STLN COPY`): duplica la trayectoria con un id nuevo y los mismos pasos, y le agrega los puntos que dé. Termine con Enter: se dibuja la copia, también si no dio ningún punto. La copia no lleva la ficha, la simulación, el perfil de velocidad ni las marcas de los choques de la original (quedarían encima de los de la original); la trayectoria nueva de **Continuar como nueva** tampoco.

## Flechas y ficha

**Flechas.** El recorrido lleva flechas que apuntan en el sentido de avance: una cada 10 m de recorrido y, como mínimo, una por tramo de más de 3 m. Cada flecha es un chevrón cerrado de 1,2 × 0,6 m y se dibuja en la capa del recorrido; no hace falta pedirlas.

**Ficha.** `STLN SHEET` dibuja junto a la trayectoria la [vista lateral](siluetas-laterales.md) y la [planta](vistas-en-planta.md) del vehículo alineadas y a la misma escala. La vista lateral es la de su modelo 3D, a su largo y a su alto, con las ruedas en sus ejes. Un vehículo de la biblioteca guardado sin alturas, como en una trayectoria antigua, toma para ella las de la biblioteca, si su modelo cabe en sus medidas. Cualquier otro vehículo sin alturas se dibuja según su tipo, dentro de su largo, y el Unimog U 5023 con el VARUS conserva su dibujo propio. Las formas de la carrocería son ilustrativas. Bajo la vista aparecen las cotas: voladizo delantero, entre ejes, voladizo trasero, el enganche a cada eje de las unidades arrastradas y el largo total. Debajo van los datos del vehículo en una tabla de texto (nombre, medidas y ángulos en grados con 1 decimal); un dato largo, como la fuente, sigue en las líneas de abajo. Si la trayectoria tiene una simulación (`STLN SIMULATE`), la tabla agrega su velocidad (km/h) y su tiempo de tope a tope y, si no son los de siempre, el peralte y la fricción: la fijada o, si es la de la tabla de otra norma que la del MOP, esa norma («Fricción: según la tabla AASHTO»). Sin simulación, una trayectoria con clics Libre con velocidad de dibujos anteriores muestra los del último de esos clics, como antes; una trayectoria solo geométrica no muestra datos de velocidad. Las medidas van en metros con coma decimal. La altura se muestra con tres decimales y su procedencia. Los textos van en letras latinas, porque las fuentes de dibujo pueden no tener los glifos japoneses, coreanos o chinos: los vehículos de diseño de Japón, de Corea y de China terminan su nombre en «(Kozorei)», «(Gujo Gyuchik)» y «(JTG D20)», y su fuente da el título del reglamento o de la norma en letras latinas. Las cotas son líneas, marcas y texto, no entidades de cota.

La ficha se guarda con la trayectoria (el punto, en metros), así que `EDIT`, `REMOVE`, `CONTINUE`, `VEHICLE` y `SIMULATE` la redibujan en el mismo lugar con los datos nuevos, y `DELETE` la quita junto con la trayectoria. Cada cambio se deshace con un solo `UNDO`.

## Giro en esquina

`STLN CORNER` (botón **Esquina**, en el grupo Trayectoria) coloca una maniobra de esquina del vehículo actual en cualquier rincón del dibujo: entra recto, gira el ángulo elegido con el radio elegido y sale recto, con rótulos. Es como la plantilla, pero con cualquier ángulo y con largos de entrada y de salida a su gusto. Primero se abre el cuadro **Giro en esquina**:

- **Ángulo de giro (°)**: un número entero de 3 a 180 (por defecto 90). Con menos de 3° el arco queda tan abierto que el motor lo tomaría por un recto (su piso real es 2°).
- **Lado**: izquierda o derecha (por defecto derecha).
- **Radio (m)**: el del centro del eje delantero. Por defecto, el mínimo del vehículo; nunca puede ser menor (uno menor se rechaza con su razón y el cuadro vuelve a abrirse con lo escrito), así que el vehículo no gira más cerrado de lo que puede.
- **Distancia de entrada (m)** y **Distancia de salida (m)**: el largo de los dos rectos, de 0,1 m en adelante; por defecto, un largo del vehículo y dos largos, como la plantilla. Un radio o unos largos con los que un tramo pasaría de 2 km se rechazan con su razón.
- **Rótulos**: sí o no (por defecto sí).

Después se piden dos puntos, como en `STLN DRIVE`: el inicial del centro del eje delantero y la dirección de aproximación. Los giros de más de 90° se parten en dos arcos iguales, como en las plantillas, así que `EDIT`, `VEHICLE` y `SHEET` funcionan sobre lo dibujado como sobre cualquier trayectoria de clics en modo Arco.

Los rótulos van en la capa `STEERLINE-PLANTILLA`, fuera de la huella, con dos decimales y coma: el **ángulo** («Giro de 60°»), el **radio del eje delantero**, la **rueda trasera interior** («R rueda tras. int.», el punto de sus trazas más cercano al centro, de la entrada del giro en adelante), los **largos de entrada y de salida** (cada uno al lado de su recto, pasado el borde exterior de la huella) y los tres radios de las plantillas: **R rueda ext.** (rueda delantera exterior), **R carrocería ext.** y **R interior**, con la cruz del centro y una línea por radio. Los tres primeros van apilados en el centro del giro, donde no hay huella, si caben con una altura legible (al menos 0,4 de la normal) y sin pisar otro rótulo; si no, el bloque pasa afuera de la huella, a la espalda del giro. Los rótulos de entrada y de salida se corren a lo largo de su recto si pisarían otro texto (las líneas de los radios sí pueden cruzarlos); el rótulo **R interior** se acerca al centro si, con ángulos chicos, la cola del vehículo en la salida le quedaría encima.

La esquina se guarda con la trayectoria como una plantilla con su marca de esquina, los dos largos y si lleva rótulos (los registros anteriores se abren como antes). `VEHICLE` la rehace con el vehículo nuevo y conserva sus largos en metros (el radio, si quedó en el mínimo, sigue al vehículo; uno fijado por debajo del mínimo nuevo sube a ese mínimo). Como una plantilla, **editarla** (`EDIT`, `REMOVE` o `CONTINUE`) la vuelve una trayectoria común: Steerline quita los rótulos. Las esquinas no se simulan con `STLN SIMULATE`. Cada esquina se deshace con un solo `UNDO`.

## Estilo

La sección **Estilo** del cuadro **Configuración de Steerline** (la tuerca al final de la cinta; también `STLN STYLE`) fija cómo se dibujan las trayectorias del dibujo. Por cada componente, **recorrido** (eje delantero y sus flechas), **carrocería** (la huella), **ruedas delanteras** (las del eje direccional de la primera unidad), **ruedas traseras** (las de los demás ejes, los de los remolques incluidos), **siluetas**, **simulación** (lo que dibuja `SIMULATE`) y **holgura** (la línea de trazos que dibuja **Choques** si se le pide), se elige:

- **color**: un índice ACI de 1 a 255, o `PorCapa`;
- **tipo de línea**: `PorCapa`, `Continua` o uno de los tipos de línea que ya tiene el dibujo (Steerline no los carga; cárguelos antes en OCS);
- **grosor**: `PorCapa` o uno de los grosores de línea de OCS, de 0,00 a 2,11 mm.

Las posturas con aviso (articulación sobre el máximo o vehículo plegado), los clics que ya no se alcanzan y lo que la simulación no alcanza van siempre en rojo (color 1), con el tipo de línea y el grosor de su componente. Las marcas de los choques y la distancia menor no siguen el estilo: llevan siempre su color y su ancho (ver «Choques y holgura»).

**Relleno de la huella**: ninguno, sólido o achurado (ANSI31, líneas a 45°, o ANSI37, cruzado a 45° y 135°), del color de la carrocería, con una **transparencia** de 0 a 90 % y, el achurado, con la **separación** de sus líneas en metros (por defecto 0,25 m; de 0,01 a 100 m), que se respeta en cualquier unidad del dibujo. El relleno va en la capa `STEERLINE-CARROCERIA`, un sombreado por anillo exterior de la huella con sus huecos como islas, debajo de los contornos. Otros patrones y los degradados no están disponibles.

**Siluetas cada (m)**: además de la silueta de cada clic y de las posturas con aviso, una cada X metros de recorrido, con X el valor de ese campo (de 1 a 1000 m). Con 0, el valor por defecto, hay solo una por clic, como siempre, y las de una línea seguida y las de **Choques**. Rige también para la simulación, en cada uno de sus tramos.

Las ruedas delanteras y traseras siguen en la misma capa, `STEERLINE-RUEDAS`: se distinguen por el estilo de cada entidad, así que los dibujos anteriores se abren igual.

**Aceptar** guarda el estilo, si cambió, en el dibujo (en el XRECORD `ESTILO` del diccionario `STEERLINE`) y redibuja todas sus trayectorias con él, en un solo paso de deshacer, junto con las unidades si también cambiaron: un solo `UNDO` vuelve al estilo y al dibujo de antes. Una trayectoria cuyas entidades borró a mano no se vuelve a dibujar. Desde entonces, todo lo que se dibuja en ese dibujo (`DRIVE`, `CONTINUE`, `EDIT`, `VEHICLE`, `SIMULATE`…) usa ese estilo. Un dibujo sin estilo guardado se dibuja todo por capa, sin relleno y con una silueta por clic, más las de una línea seguida y las de **Choques**. Si el estilo nombra un tipo de línea que el dibujo ya no tiene, ese componente va por capa. Un valor fuera de rango (un color 300, una transparencia de 95 %) vuelve a abrir el cuadro con lo escrito y la razón («No se aplicó: …»).

La sección tiene además dos botones. **Guardar como predeterminado** guarda lo que muestra la sección en `estilo-predeterminado.json`, junto a la carpeta de vehículos propios (`%LOCALAPPDATA%\steerline-ocs\` en Windows; `~/.local/share/steerline-ocs/` en Linux y macOS), sin tocar el dibujo. **Usar el predeterminado** carga ese archivo en la sección; se guarda en el dibujo al pulsar **Aceptar**. Un tipo de línea del predeterminado que el dibujo no tiene pasa a `PorCapa`.

## Plantillas de giro

`STLN TEMPLATE` dibuja el giro estándar del vehículo actual: un recto de entrada de un largo del vehículo, un giro en arco y un recto de salida de dos largos. El largo es el del vehículo de punta a punta, con sus unidades alineadas como se dibujan. En el cuadro elija el **ángulo** (30, 45, 60, 90, 120, 150 o 180°; por defecto 90°), el **lado** (izquierda o derecha; por defecto derecha) y el **radio** del centro del eje delantero en metros; el radio por defecto es el mínimo del vehículo, no puede ser menor y, si lo deja en el mínimo, la plantilla sigue al vehículo cuando lo cambia con `STLN VEHICLE`. Un radio con el que un tramo pasaría de 2 km se rechaza con su razón, y el cuadro vuelve a abrirse con lo que escribió. Después se piden el punto inicial y la dirección, como al conducir.

Sirve para comparar de un vistazo lo que un vehículo necesita en una esquina o un cruce, sin conducirlo clic a clic. Junto al recorrido, el barrido y las siluetas del vehículo, la plantilla dibuja una cruz en el centro del giro y tres rótulos, cada uno con una línea desde el centro: **R rueda ext.**, **R carrocería ext.** y **R interior**, en metros con 2 decimales y coma. **R rueda ext.** es el radio de giro de la rueda delantera exterior (el borde exterior del neumático, en lo más cerrado del arco), como lo dan las láminas de las normas; **R carrocería ext.**, el punto de la carrocería más alejado del centro en el giro, y **R interior**, el punto de la carrocería o de las ruedas más cercano al centro, recto de salida incluido. Si una unidad pasa por encima del centro, como un semirremolque largo en una media vuelta, la huella lo cubre y no hay **R interior**. Cada texto va a lo largo de su línea y se lee al derecho: los dos exteriores, pasado el borde de la huella; el interior, del lado del centro, antes de su punto.

La plantilla se guarda con la trayectoria (formato 5 o posterior): `VEHICLE` la rehace con el vehículo nuevo y `SHEET` y `DELETE` funcionan como siempre. Si el radio que fijó queda por debajo del mínimo del vehículo nuevo, `VEHICLE` lo sube a ese mínimo. **Editarla** (`EDIT`, `REMOVE` o `CONTINUE`) la vuelve una trayectoria común: Steerline quita los rótulos y deja los clics como estaban. Cada plantilla se deshace con un solo `UNDO`.

## Capas

| Capa | Color ACI | Contenido |
|---|---|---|
| `STEERLINE-RECORRIDO` | 7 | El recorrido del centro del eje delantero (en marcha atrás, del eje trasero: una polilínea por sentido de marcha): polilínea abierta con sus arcos como bulge, y sus flechas de sentido. En rojo (1), las rectas hasta los clics que ya no se alcanzan. |
| `STEERLINE-CARROCERIA` | 1 | La huella barrida de la carrocería: anillos cerrados. |
| `STEERLINE-RUEDAS` | 3 | Una polilínea abierta por traza de rueda. |
| `STEERLINE-VEHICULO` | 8 | La [planta del vehículo](vistas-en-planta.md) en cada clic; en una línea seguida, también a lo largo de ella, y con **Choques**, donde pasa más cerca. En rojo (1), las posturas que pasan el límite de articulación o en que el vehículo se pliega. |
| `STEERLINE-VEHICULO-3D` | Color RGB por pieza | Mallas en unidades del dibujo para las posturas del vehículo. |
| `STEERLINE-FICHA` | 7 | La ficha del vehículo (`STLN SHEET`): silueta, cotas y tabla de datos. |
| `STEERLINE-PLANTILLA` | 7 | Los rótulos de una plantilla de giro (`STLN TEMPLATE`) o de una esquina (`STLN CORNER`): la cruz del centro, una línea por radio y su texto; en la esquina, además, el ángulo, el radio del eje delantero, la rueda trasera interior y los largos de entrada y de salida. |
| `STEERLINE-VELOCIDAD` | 2 | El perfil de velocidad de una trayectoria (`STLN PROFILE`): las marcas con su velocidad, el gráfico y su tabla. |
| `STEERLINE-SIMULACION` | 4 | La simulación de una trayectoria (`STLN SIMULATE`): por tramo simulado, el recorrido del eje delantero, la huella, las trazas de las ruedas y una silueta por clic (más las de una línea seguida y las de **Choques**). En rojo (1), las posturas con aviso, los tramos con el volante limitado y las líneas hasta los clics que no se alcanzan. |
| `STEERLINE-CHOQUES` | 1 | Las marcas de los choques (`STLN CLEARANCE`): en rojo (1), lo que el vehículo toca; en naranja (30), lo que queda a menos de la separación, y la distancia menor con su número, en verde (112) si cumple. La capa se crea con las primeras marcas. |
| `STEERLINE-HOLGURA` | 112 | La línea de trazos alrededor de la huella y de las ruedas que asoman de ella, a la separación que se pide a los obstáculos, si se marca **Dibujar la holgura** en el cuadro **Choques y holgura**. La capa se crea con la primera. |

Los colores de la tabla son los de las capas; `STLN STYLE` puede dar a cada componente su propio color, tipo de línea y grosor, y rellenar la huella (ver «Estilo»).

Todas las entidades llevan la XDATA `STEERLINE` con el id de su trayectoria. Los datos de cada trayectoria (clics y vehículo, con sus fuentes) se guardan en el dibujo como JSON en un XRECORD del diccionario `STEERLINE` / `TRAJECTORIES`; las pruebas comprueban que la XDATA y el XRECORD sobreviven a guardar y reabrir en DWG y en DXF. Una entidad copiada y pegada lleva el id de la trayectoria de la que salió, pero no sirve para `CONTINUE`, `EDIT`, `VEHICLE`, `SHEET` ni `DELETE`: Steerline da el error de que es una copia y no toca la trayectoria original. La copia de un recorrido sí se puede seguir con `FOLLOW`.

### Precisión: lo que está probado

Las pruebas comprueban, con el paso de cálculo de 5 cm:

- en un recto, la huella tiene el ancho de la carrocería (5 mm de tolerancia);
- en un giro estable, el radio de la esquina exterior y el de la rueda interior coinciden con la geometría a menos de 2 cm;
- en los recorridos de prueba (rectos, círculos al radio mínimo, curvas en S, horquillas y vueltas que se superponen), cada contorno del vehículo, muestreado cada 2 mm, queda dentro de la huella dibujada o a menos de 5 mm de ella;
- la distancia a los obstáculos se mide contra la misma huella que se dibuja, y la distancia a las soleras, contra los neumáticos: comparada con un cálculo en pasos de 4 mm o menos, no pasa de la real en más de medio milímetro, salvo si un remolque retrocede hasta cruzarse, y por dentro de las curvas sale menor, del lado seguro: a lo más 2,3 cm, y 3,8 en marcha atrás;
- en esas distancias, medio milímetro es el margen del cálculo: una línea a esa distancia del vehículo o menos cuenta como tocada, y una a la que le falta menos que eso para la separación también cumple; así, 0,2996 m se escribe «0,30 m»;
- a giro máximo, los perfiles REDEVU, AASHTO, DG-2018, SCT, DNIT, Austroads, BC MoTI, TPDM y RDM 1.3 reproducen el radio publicado (en los de Austroads, el menor de sus plantillas) con el borde exterior de la rueda delantera exterior, con hasta 1 mm por fuera; en el Austin y el portacontenedor de Hong Kong manda el radio de la esquina delantera, y en los cuatro de largo especial de Columbia Británica, el del centro del eje delantero en el giro de 90°; los de la Norma 3.1-IC española ponen en su radio el centro del eje director, donde lo mide la *Guía de nudos viarios*, y los de la JTG D20 china, también, donde lo miden sus figuras (Rc), con la esquina delantera exterior por fuera del radio de su carrocería (Rmax); los del 道路構造令 japonés y del 도로구조규칙 coreano, el centro de la huella de la rueda delantera exterior, donde lo miden el 保安基準 japonés, art. 6, y el comentario coreano (el 道路構造令 no dice dónde lo mide); los de fabricante (radio de rueda o diámetro entre bordillos), incluidos los buses de la Red, ponen en él el centro de la huella de esa rueda, la lectura que gira más abierto, salvo que su ficha diga que lo mide al borde del neumático; el Yutong E9, cuya vía no se publica, pasa unos 4 cm por fuera, el Mercedes-Benz eCitaro, 3,7 cm, el Citaro K, 5,4 cm, los Volvo Access y Procity de México, 4,7 y 4,8 cm, con su esquina delantera exterior por fuera del radio de su defensa, el Irizar ie tram 12 m, 5,0 cm, los Eletra Básico Piso Baixo, Básico Piso Alto y Escolar de Brasil, con el círculo entre bordillos de la hoja de su chasis, 2,9 mm, 7,9 y 7,7 cm, con su esquina delantera exterior por fuera de su círculo entre paredes, y los Heuliez GX, cuyas fichas dan dos vías delanteras, 1,1 y 1,3 mm; el Bluebus 12 m, cuyo radio entre paredes gobierna, pone en él la esquina delantera exterior, y el Mercedes-Benz eCitaro G y el Volvo 7900 Electric Articulated ponen en su radio de la carrocería el punto más exterior de su frente redondeado, con el radio de esquina que dan las cifras de sus fichas; los Alexander Dennis, cuyo radio se lee en la carrocería, y el Menarini Citymood 12e, cuya ficha solo da el diámetro entre paredes, ponen en él el punto más exterior de su frente redondeado, medido en la planta de sus fichas (el del 12e, en la del Citymood 12 de Karsan, de frente igual), y el StreetDeck y el New Routemaster de Wrightbus, su esquina delantera exterior en el círculo de la tabla de TfL, leído en la carrocería (el StreetDeck, con su frente más largo, 5,9 cm por fuera); el Menarini Citymood 12 pone el centro de la huella de la rueda delantera exterior en el radio entre bordillos de Karsan, 5,3 cm por fuera con la vía del archivo; el Citymood 10 gira el ángulo equivalente del tope que Daimler publica para su eje ZF RL 82 EC, 49,317°, y pasa por fuera de su diámetro entre paredes, y ningún bus con ese eje lo pasa; en los buses homologados en la UE o en Gran Bretaña, el punto más exterior del frente queda dentro del radio de 12,50 m del anillo legal, y con él guiado sobre ese radio ningún punto entra en el de 5,30 m; el ie bus 12 m y el ie tram 18 m de Irizar y el Menarini Citymood 18 giran con ese punto sobre los 12,50 m: el ie tram 18 m, con las esquinas redondeadas medidas en el plano de butacas de su ficha, el ie bus, cuyos planos no están a escala, con la esquina viva, y el Citymood 18, con las esquinas redondeadas medidas en la planta del Citymood 12 de Karsan, de frente igual; el ie tram 12 m no lo necesita: el arco de sus esquinas redondeadas, medidas en el plano de butacas de su ficha, queda dentro de los 12,50 m, de los que su esquina viva saldría;
- a giro máximo, el borde exterior del neumático delantero exterior de los siete vehículos de carretera con ficha australiana pasa a 12,50 m o menos del centro de giro: dentro del círculo de 25 m de diámetro de la ADR 43/04 australiana (cl. 5.1);
- en el giro mínimo de 180° de cada vehículo de AASHTO y del DG-2018 (el del remolque simple C2R1, como lo trazan las tablas del manual: con el borde exterior de la rueda delantera exterior sobre su radio desde el inicio del giro), y en el giro en U del tracto con semirremolque de REDEVU, el radio interior del modelo no queda por fuera del publicado, salvo en el WB-28D de AASHTO: el publicado es el del giro sostenido, al que el modelo llega, y en el de 180°, que termina antes, pasa 0,12 m por fuera;
- cada vehículo de la SCT mexicana gira con el ángulo del CTR de su figura y traza el giro de 180° de la figura: su esquina delantera exterior no pasa por dentro del máximo que ella da ni más de 10 cm por fuera, y su trayectoria interior no queda por fuera del mínimo;
- cada vehículo del DNIT brasileño gira con el ángulo de su radio de la rueda delantera exterior, menor que el del RED: el centro de su eje delantero no pasa por dentro de su RED ni más de 0,33 m por fuera; en el giro de 180°, su trayectoria interior no queda por fuera del mínimo de la figura, salvo en el O, el OR y los tres bitrenes, que ningún ángulo dentro de ese radio lleva a él (pasan 0,69, 0,52, 0,57, 1,41 y 1,51 m por fuera), y su esquina delantera exterior no pasa más de 3 cm por dentro del máximo que dan las figuras del VP y del CO, y pasa 0,26 m por dentro del del O;
- cada vehículo de la RTS 18 neozelandesa gira con el ángulo del menor radio de sus láminas, y la esquina delantera exterior de su carrocería, la que traza la envolvente de las láminas, pasa por ese radio, con hasta 1 mm por fuera;
- ningún vehículo de la VGU sueca gira más que el ángulo de la norma, 42,5° los rígidos y 33° los articulados; la esquina delantera exterior de la carrocería de los rígidos pasa por su radio impreso, con hasta 1 mm por fuera, o por fuera de él donde mandan los 42,5°, y la anchura de paso no supera la impresa ni queda más de 0,5 m por debajo, salvo en el camión cisterna (0,55 m); en los articulados, con el costado interior del conjunto en los 10,0 m de la norma, la esquina más lejana pasa a lo más a 0,32 m del radio impreso, y el bus articulado, a giro máximo, pasa a 12,07 m con 6,90 m de anchura, frente a los 12,0 y 7 m impresos;
- cada vehículo de la guía finlandesa pone el centro de su eje delantero en su radio, con hasta 1 mm por fuera, y en el giro de 180° de las plantillas de la guía, que traen cuatro de los seis, barre el ancho que dibuja la plantilla, de 0,10 m menos a 0,15 m más;
- cada vehículo de la WR-D-31-1 polaca pone el borde exterior de la rueda delantera exterior en su radio exterior mínimo, con hasta 1 mm por fuera, y en el giro de 180° de sus láminas, la esquina delantera exterior no pasa por dentro del corredor de la directriz y el ancho que barre no es menor que el de ese corredor, con 5 cm de tolerancia (el del tractor agrícola no se comprueba: la directriz no le da radio interior);
- cada vehículo de la N100 noruega pone la esquina delantera exterior de su carrocería en su radio, con hasta 1 mm por fuera, y en el giro de 180° de las curvas de la norma barre el ancho de la suya, a menos de 2 cm, salvo el tren modular, cuya curva lleva un radio menor que el de la tabla, que manda: barre 0,40 m menos;
- cada vehículo de la norma de Taiwán pone la cara exterior de la rueda delantera exterior en su radio mínimo, con hasta 1 mm por fuera, y en el giro de 180° de sus láminas, la esquina delantera exterior pasa a menos de 2 cm del radio impreso, y el borde interior, a 4 cm o menos del suyo;
- cada vehículo tipo danés gira a tope con el ángulo que le da el manual, redondeado hacia abajo, o, en el bus de 25 m, con los 42° del círculo que dibuja su lámina, que ella rotula como 42 gon, y en los diez cuyas láminas oficiales se midieron, la esquina delantera exterior pasa por el círculo de la lámina o hasta 0,22 m por fuera; la cola del bus de 25 m, que parte con las ruedas ya a tope, sale de la recta de entrada lo que en su lámina, a 3 cm o menos, y el tracto con semirremolque, con la rueda delantera exterior por la traza de la suya, barre a la salida de un giro de 100 gon lo que ella dibuja, a 5 cm o menos;
- en los cuatro vehículos de largo especial de Columbia Británica, la rueda interior del último eje pasa a unos 3 m del centro (de 3,1 a 4,0 m) en los giros de 90° y de 180° del suplemento, cada uno con su radio; y en sus dos madereros, cada eje del remolque rueda hacia donde apunta sin resbalar, hacia adelante y en marcha atrás, y las unidades siguen los rumbos de un cálculo aparte, a menos de 0,002°;
- en cinco vehículos de Hong Kong, la huella pasa a 10 cm o menos de los otros dos círculos impresos; en los otros seis, que imprimen espacios libres, queda entre los dos, salvo la esquina delantera del Metro, que pasa 0,17 m por fuera del exterior, sobre el que la dibuja su diagrama; la rueda trasera interior del portacontenedor pasa 0,33 m por fuera de la trayectoria del suyo, y el costado interior del automóvil de 4,57 m y el del carro de bomberos, 0,05 y 0,34 m por fuera de la holgura que rotulan los suyos;
- en el bus de Kenia, la esquina delantera pasa a 5 cm o menos del radio impreso, y el costado interior, 0,30 m por fuera del suyo en un giro sostenido y 0,35 m en el de 180°: los tres radios de su figura no salen de un mismo ángulo, y rige el menor;
- cada vehículo de los países agregados desde el 24 de diciembre de 2026 pone en el radio de su norma el punto que ella mide, o el que se lee donde no lo dice, o, en los buses y los camiones con remolque de Ucrania, el que piden los anchos de su tabla: el costado interior (en el automóvil y el camión de ese país), la rueda delantera exterior, el centro del eje delantero o la esquina delantera de la carrocería, con hasta 1 mm por fuera (9 mm en el WB-20,5 de Ontario, que gira con el ángulo que da su guía), y se compara con los demás radios, los anchos y las plantillas que ella imprime: el resultado, con sus mayores diferencias, está en «Cómo se comprueban», en la parte de su país de [fuentes-vehiculos-norma.md](fuentes-vehiculos-norma.md);
- en un giro estable con el centro de su frente sobre el eje del carril, el vehículo pequeño, el camión y el semirremolque coreanos barren el ancho de las fórmulas del sobreancho de su comentario, a menos de 2 mm, y esas fórmulas dan la tabla de sobreancho del reglamento coreano;
- en el giro mínimo de cada vehículo de la JTG D20 china, el borde exterior de la rueda delantera exterior pasa por el radio de la rueda exterior de su figura (Rw), con hasta 1 mm por fuera, y la traza más interior de las ruedas del lado interior pasa por el de la rueda interior (Rn) o por dentro;
- la transición de dirección se integra con el volante limitado en velocidad, y la cinemática lo sigue a menos de 0,1°;
- con dirección solo trasera (el portacontenedores y la grúa horquilla), la carrocería va siempre tangente al recorrido del eje delantero, cuyas ruedas van fijas, también en marcha atrás, en las cúspides y al simular: en un Arco a tope tras un recto o en una S, las ruedas traseras van al tope en los arcos y derechas en los rectos; nunca pasan del tope ni zigzaguean, tampoco a 6 000 km del origen, y las posturas son las mismas con pasos de 5 cm, 1 cm y 2 mm;
- cada clic Libre (por clics o por arrastre) termina a menos de 1 mm del punto;
- en el Libre por clics, cada clic llega a su punto con el volante fijo desde el clic anterior: la carrocería gira rígida alrededor de su centro de giro, el volante no cambia entre clics y salta en el clic, donde el recorrido del eje delantero quiebra y la carrocería no; un clic que pide más que el tope se rechaza, y una S cerrada, casi al tope a cada lado, se acepta aunque pase el ritmo de giro por defecto; con un semirremolque, el enganche y el remolque siguen continuos en el clic; lo que barre cada neumático al girar en su lugar queda en la huella exacta y en la vista previa, también en cada clic en marcha atrás con dirección solo delantera, al cambiar de sentido y, con dirección solo trasera, donde la curva cambia; una grúa en contrafase o un minicargador por deslizamiento no dan avisos de plegado por el quiebre; Simular, que no se detiene, limita el volante desde el clic y no alcanza el clic siguiente; en el perfil de velocidad, un giro de 0,18° en el clic no baja la velocidad, uno casi al tope la deja cerca de 0, y a la velocidad del perfil Simular alcanza el clic, y a una vez y media no; las máquinas de articulación del bastidor siguen llegando en S, sin girar detenidas;
- en el Libre por arrastre, cada clic termina a menos de 1 mm de su punto, ningún tramo gira más cerrado que el radio de giro, ni siquiera con un rastro en zigzag más cerrado que él, y la vista previa es igual al clic y a lo que da el registro guardado al resolverlo de nuevo; el vehículo sigue el rastro sin cortarlo ni zigzaguear: una S de ±1,5 m en 20 m pasa a no menos de 1,45 m con el automóvil, el Yutong E12 y el bus de 12 m, con la curvatura cambiando de signo no más de dos veces; un cursor recto que tiembla 3 cm da un recto a menos de 5 cm y 1° de la pista; en un cambio de carril de prueba de 3,25 m, su rumbo queda a menos de 1° del del carril desde 3 L después de la S, con el O 500 U hacia adelante y con el Yutong E12 en marcha atrás, también tras mover 0,5 m o 1 m el clic anterior con `EDIT`, sin quitar ningún paso;
- al seguir una línea, el centro del eje delantero de cada vehículo de la biblioteca va a menos de 20 cm de una S de curvas de su propio radio mínimo y a menos de 10 cm de una de tres veces ese radio, y termina en su final; el O 500 U entra a menos de 1 cm de una curva de 15 m de radio; ningún arco es más cerrado que el radio mínimo; una esquina de 90° se toma por dentro, un retorno angosto se abre solo lo que le falta, y un escalón, un traslape o un nudo de centímetros no desvían al vehículo; una línea que él no puede seguir se rechaza;
- las trayectorias de formato 12 se resuelven, se editan y se simulan igual que antes, y las de formato 13 de la Caterpillar 140 se siguen resolviendo con la contrafase que tenía entonces, con sus clics Libre girando detenidos;
- a tope, la Caterpillar 140 pasa el centro de su neumático delantero exterior a 7,5 m, con las ruedas y el bastidor en sus topes, y sus dos bastidores barren de 3,206 a 8,646 m: cubren a la máquina real en el giro más cerrado que admite su ficha (de 3,379 a 7,500 m);
- con una planta en T, la huella contiene la T en cada postura y no sale de lo que ella barre más que la franja que rellena entre dos posturas, de poco más de 1 cm, como en toda unidad rectangular; en un giro de 90° a tope, a cada lado, también las esquinas de sus neumáticos, los directrices girados a tope; a giro máximo, la esquina del contenedor del Kalmar DRG450 pasa en R3 = 9,400 m y la cola de su contrapeso a 8,547 m, por fuera de R1 = 8,250 m;
- la huella de cada vehículo sin planta en T es la misma que antes de las plantas en T, y una trayectoria del Kalmar de formato 13, con su rectángulo de entonces, se calcula igual que entonces;
- la huella nunca queda más angosta que la real;
- en los recorridos libres, los contornos del vehículo también quedan dentro de la huella dibujada;
- la vista previa libre de un clic de 200 m tarda menos de 50 ms (compilación release).

Las trayectorias se guardan en el formato 23: el modo de cada paso (un clic del Libre por clics, que gira el volante detenido y va con él fijo hasta su punto, un clic del Libre por arrastre con el rastro del cursor que llevó a él, un clic que sigue una línea del dibujo, con la línea como su rastro (desde el formato 23), un clic arrastrado con la persecución de una versión anterior, un paso de la persecución de un arrastre guardado por una versión más antigua, Libre geométrico, Recto, Arco de radio fijo, la marcha atrás en recto, en arco de radio fijo o por arrastre, el arco tangente antiguo o el Libre anterior, de curva suave) con su peralte y su fricción lateral, qué pasos cierran un clic del usuario, si se simuló, los ajustes de su simulación (velocidad, tiempo de tope a tope, peralte, fricción y la norma de su tabla, desde el formato 16) y su margen de alcance, su perfil de velocidad si lo tiene, con la norma de su tabla, su revisión de **Choques** si la tiene, con las capas, las separaciones y si se dibuja la holgura (desde el formato 23), las posturas con que parten sus unidades si continúa otra trayectoria (`BRANCH`), en una esquina, sus largos de entrada y de salida y si lleva rótulos y, si los lleva, los modelos 3D (`STLN 3D`), con la altura de cada unidad del vehículo, y la dirección trasera que declara cada unidad, con el modo o el ángulo elegido (desde el formato 12, también la dirección solo trasera, la de deslizamiento, la articulación central con su unión y los ejes de una rueda central; desde el formato 14, la dirección delantera con articulación del bastidor, con su unión y el tope de su articulación, y desde el formato 22, la lanza telescópica, con su enganche, y los ejes que giran con la articulación, con su proporción), y la planta en T de cada unidad que la declare (desde el formato 15) y el punto donde se desengancha el remolque (desde el formato 20). Desde el formato 17, la norma de la tabla de la simulación y del perfil puede ser también la tabla derivada del Sétra 2006, que el formato 16 no conoce, desde el formato 18, una de las dos tablas del DM 5 novembre 2001 de Italia o las de Japón y de Corea, que el formato 17 no conoce, desde el formato 19, la de China o una de las dos de México, que el formato 18 no conoce, desde el formato 21, la del Perú o la de Brasil, que el formato 20 no conoce, desde el formato 22, una de las dos de Australia o la de Suecia, de Finlandia, de Polonia, de Noruega, de Taiwán, de Dinamarca, de Columbia Británica, de Kenia o del Paraguay, que el formato 21 no conoce, y desde el formato 23, la de un país agregado después, que el formato 22 no conoce. Los formatos 1 a 10 se abren sin dirección trasera, con su geometría original, y los formatos 1 a 9, sin modelos 3D; si el vehículo es de la biblioteca, `STLN 3D` toma de ella sus alturas (para un vehículo «(sin remolque)», la de la unidad delantera del completo). Los formatos 1 a 8 se abren como antes: sin perfil, con el margen de alcance de siempre (5 cm), con el vehículo alineado al partir y, las plantillas, como plantillas; en los formatos 1 a 7 cada paso es un clic del usuario, y los de los formatos 1 a 6 no tienen simulación. Los clics Libre con velocidad de dibujos anteriores (que `CONTINUE`, `EDIT` o `VEHICLE` pueden llevar a un dibujo de formato 9 o posterior) la conservan: se siguen resolviendo con la curva suave, y los Libre geométricos, con su arco hasta el punto; los clics Libre nuevos se guardan con el rastro del arrastre o, por clics, como un clic que gira detenido (desde el formato 13; los de formato 12, de un solo arco tangente o con la persecución de entonces, se siguen resolviendo así). Los clics Libre de los formatos 1 a 5, anteriores a la curva suave, se resuelven con ella al reabrir el dibujo, así que su forma puede cambiar. Los dibujos con el arco tangente antiguo y las plantillas guardados antes se rehacen como en el diseño original; un clic de arco tangente más cerrado que el mínimo completa el arco con el radio mínimo. Una versión anterior de Steerline rechaza un formato más nuevo que el suyo con el aviso de «versión más nueva»: la de formato 9 no deja caer los modelos 3D ni las alturas, ni la de formato 10 la dirección trasera, ni la de formato 11 los modos de giro de la maquinaria ni las ruedas centrales, ni la de formato 12 los clics Libre nuevos, ni la de formato 13 la dirección delantera con articulación, ni la de formato 14 la planta en T, con la que barrería el rectángulo entero, ni la de formato 15 la norma de la fricción, con la que simularía con la tabla del MOP, ni la de formato 16 toma por dañada una trayectoria con la tabla del Sétra 2006, que no conoce, ni la de formato 17, una con una tabla de Italia, de Japón o de Corea, ni la de formato 18, una con una tabla de China o de México, ni la de formato 19 dibuja enganchada una trayectoria desenganchada en un punto, ni la de formato 20 toma por dañada una con la tabla del Perú o la de Brasil, ni la de formato 21, una con una de las dos de Australia o con la de Suecia, de Finlandia, de Polonia, de Noruega, de Taiwán, de Dinamarca, de Columbia Británica, de Kenia o del Paraguay, o la de un vehículo con lanza telescópica o con ejes que giran con la articulación, ni la de formato 22, una con un clic que sigue una línea o con la tabla de un país agregado después, ni deja caer su revisión de **Choques**. La tabla que se elige para el dibujo en **Configuración** no va en las trayectorias. En una versión que no la conoce, anterior a la que la agregó, **Simular** y **Perfil** dan el error «La tabla de fricción lateral del dibujo se guardó con una versión más nueva de Steerline.» hasta que se elija otra tabla en la lista **Tabla de fricción lateral** de su **Configuración**, que reemplaza la del dibujo. Esa lista abre con la tabla predeterminada, y aceptar el cuadro sin cambiarla no reemplaza nada: para usar la predeterminada, se elige otra, se acepta, y se vuelve a abrir **Configuración** para elegir la predeterminada. Las versiones anteriores a la 1.0.3 no dan este error: simulan y dibujan perfiles con su tabla predeterminada. `EDIT`, `REMOVE`, `VEHICLE` y `CONTINUE` funcionan con clics libres; `VEHICLE` sube el radio fijado que quede por debajo del mínimo del vehículo nuevo.

Los datos que se suponen se eligen para que la huella quede más ancha, no más estrecha: por ejemplo, las ruedas traseras dobles del Yutong E12 se toman con su borde exterior en el costado de la carrocería. La exactitud frente al vehículo real depende de sus medidas: las de los buses de fabricante vienen de fichas de otros mercados, y las de los vehículos de norma son valores típicos de diseño (ver abajo). En la vista lateral de los vehículos de norma con eje doble o triple (`dg2018-t3s3`, `dg2018-b3-1`, `redevu-bus-clase-b`, `redevu-tracto-semirremolque`, `aashto-su-12`, `aashto-bus-14`, `aashto-wb-12`, `aashto-wb-19` y `aashto-wb-20`), las ruedas se dibujan a ±0,61 m del eje equivalente en un eje doble, y a 0 y ±1,22 m en el triple; en los de la Norma 3.1-IC (`es31ic-autobus-rigido`, `es31ic-vehiculo-articulado` y `es31ic-tren-de-carretera`), a las distancias de su Tabla A3.1: ±0,70 m en el tándem del autobús rígido y del camión del tren, ±0,65 m en el remolque y 0 y ±1,30 m en el trídem del semirremolque; en los de Corea (`kr-gujo-camion` y `kr-gujo-semirremolque`), a ±0,525 m, los 1,05 m que dibuja a escala la figura 1-3 de su comentario; en los de México (`mx-sct-…`), a ±0,64 m en el tándem de los tractos y a ±0,61 m en los demás, los 1,28 y 1,22 m que acotan sus figuras, con los 1,22 m supuestos donde no los dan (en el camión C, en el primer semirremolque de los dos más largos y en el antetren); en el B4-1 y el T3S2S2 del DG-2018 (`dg2018-b4-1` y `dg2018-t3s2s2`), a las distancias medidas a escala en sus figuras: ±0,85 m en el par delantero del B4-1 y ±0,83 m en el trasero, y ±0,75 m en los tándem del T3S2S2, que lleva también el T3S2S1S2 (`dg2018-t3s2s1s2`), sin figura propia; en los del DNIT brasileño (`br-dnit-…`), a ±0,61 m en el tándem del OR, a ±0,625 m en los del BT7, del tracto del BT9 y del BTL y del semirremolque del CG, y a 0 y ±1,24 m en los ejes triples del CA y de los semirremolques del BT9 y del BTL; en los de Austroads (`au-austroads-…`), a las distancias que acotan sus figuras: ±0,50 m en el tándem del remolque del automóvil, ±0,70 m en el del bus articulado y en el del tracto del tritrén, ±0,65 m en los demás tándems, el del dolly incluido, y 0 y ±1,30 m en los ejes triples, salvo los del tritrén, a 0 y ±1,25 m; en los de la RTS 18 neozelandesa (`nz-rts18-camion-grande`, `nz-rts18-semirremolque` y `nz-rts18-bus-turismo`), donde los acotan sus figuras: a ±0,70 m del centro del tándem del camión rígido grande y del tracto; los cuatro ejes del semirremolque, a 1,30 m, desde 1,55 m delante de su eje equivalente, que la RTS 18 pone 9,4 m detrás del pivote, y el motriz y el de arrastre del bus de turismo, 0,95 m delante y 0,40 m detrás del suyo; en los de la VGU sueca (`se-vgu-…`), donde los acotan sus figuras: el primer eje de cada tándem motriz, de 0,40 a 0,60 m delante de su eje equivalente, que la VGU no pone en el centro, y el segundo, 1,30 m detrás del primero (1,40 m en el tren de 34,50 m), salvo el del quitanieves, a ±0,70 m; el eje direccional del bus de tres ejes que lo lleva, 1,30 m detrás del motriz; los tándems de los remolques, a ±0,65 m, el de la casa rodante, a ±0,35 m, y el del remolque del tractor agrícola, a ±0,75 m; los cuatro ejes de la cama baja, de 2,00 m delante a 2,00 m detrás del suyo, y los del tren de 34,50 m, a 1,47 y 0,17 m delante y 1,57 m detrás en su semirremolque del medio, y a 0 y ±1,30 m en el último; en los de Finlandia (`fi-vayla-…`), a ±0,685 m, los 1,37 m leídos a escala en su figura, salvo el remolque del camión modular, a ±0,90 m, el del camión de 30,60 m, a 0 y ±1,37 m, y el semirremolque y el remolque del conjunto de 34,50 m, con los demás ejes detrás de los dos primeros: a 2,055 m del equivalente el tercero, y a 3,815 m el cuarto del semirremolque; en los de la WR-D-31-1 polaca (`pl-wrd31-…`), donde los dibujan sus láminas: a ±0,63 m en los tres camiones, a ±0,65 m en el bus de tres ejes y a 0 y ±1,27 m en el semirremolque; en los de la N100 noruega (`no-n100-…`), donde los pone el DWG de sus curvas: a ±0,635 m en el camión de tres ejes y en los tres bogies del camión con remolque, a ±0,625 m en el tracto del tren modular y a 0 y ±1,25 m en sus dos semirremolques, y en el bus de tres ejes, el primero en su eje equivalente, sobre el que gira, y el segundo, 1,27 m detrás; en los de Taiwán (`tw-motc-…`), a ±0,60 m, como acotan sus láminas; en los de Dinamarca (`dk-vr-…`), donde los acotan o los dibujan las suyas: a ±0,675 m en el camión recolector, a ±0,615 m en el camión y en el tracto del transporte especial, a ±0,63 m en el camión con remolque, a ±0,69 m en el tracto del tren modular, a ±0,91 m en su primer semirremolque y a 0 y ±1,31 m en el segundo, a 0 y ±1,07 m en el del tracto con semirremolque, a 0 y ±1,20 m en el del transporte especial, y en los buses de 13,7 y 15 m, el motriz en su eje equivalente y el tercero, 1,49 y 1,60 m detrás; en los de Columbia Británica (`ca-bc-…`), a ±0,70 m en el semirremolque del WB-24 y a ±0,61 m en los demás tándems; en los de Hong Kong (`hk-tpdm-…`), a ±0,68 m en el carro de bomberos, como los acota su diagrama, y a ±0,61 m en el semirremolque del portacontenedor; en los de Kenia (`ke-rdm-…`), a ±0,60 m en el semirremolque del DV5, como los acota su figura, y a ±0,61 m en los demás tándems; en los de los Países Bajos (`nl-crow-…`), a ±0,60 m en el camión, como sale del voladizo trasero que da CROW, y en el de rescate; y, supuestos, a ±0,65 m en los demás tándems, a 0 y ±1,31 m en el semirremolque, a 0 y ±1,50 m en el remolque agrícola y a ±0,36 m en los remolques de automóvil; en los de los países agregados desde el 24 de diciembre de 2026, a la distancia que imprime su norma o que dice el archivo de cada vehículo; en los dobles WB-28D y WB-33D de AASHTO, a ±0,64 m en el tracto, como los acotan sus figuras, a ±0,70 m en el primer semirremolque del WB-28D, como lo dibuja la suya, y a ±0,61 m en los demás; en el remolque casa rodante del P/T de AASHTO (`aashto-p-t`), a ±0,38 m, los 0,76 m medidos a escala en su figura; los de fabricante con dos o tres ejes juntos, a las distancias de su ficha; los demás de la biblioteca, y los propios, se dibujan con eje simple. Es solo el dibujo: la huella se calcula con el eje equivalente. Más detalle en [docs/siluetas-laterales.md](siluetas-laterales.md).

## Biblioteca de vehículos

Incluye tres buses rígidos con medidas de fichas públicas de los fabricantes:

| Id | Vehículo | Clase |
|---|---|---|
| `yutong-e12` | Yutong E12 (ZK6128BEVG), el predeterminado | B2 |
| `yutong-e9` | Yutong E9 (ZK6890BEVG) | A1 |
| `mercedes-benz-o500u` | Mercedes-Benz O 500 U | B1 |

Y ocho vehículos de diseño de la norma urbana REDEVU (MINVU, 2009, láminas 2.02.402), con sus fuentes y lo que se derivó o supuso en [`docs/fuentes-vehiculos-norma.md`](fuentes-vehiculos-norma.md). La propia norma advierte que sus radios son valores típicos, «que no son siempre los más restrictivos para el diseño»:

| Id | Vehículo | Clase |
|---|---|---|
| `redevu-auto-468` | Automóvil de 4,68 m | automóvil |
| `redevu-auto-579` | Automóvil de 5,79 m | automóvil |
| `redevu-camion-2-ejes` | Camión de 2 ejes, 9,15 m | camión de 2 ejes |
| `redevu-bus-interurbano` | Bus interurbano, 12,20 m | bus interurbano |
| `redevu-bus-clase-a` | Bus clase A, 10,91 m | A |
| `redevu-bus-clase-b` | Bus clase B, 13,72 m, eje trasero doble | B |
| `redevu-bus-articulado-clase-c` | Bus articulado clase C, 18,29 m | C |
| `redevu-tracto-semirremolque` | Tracto con semirremolque (WB-15), 16,70 m | semirremolque |

Y diez vehículos de diseño de AASHTO (2018), en su versión métrica: un bus, un camión rígido, tres tractos con semirremolque, un doble semirremolque y cuatro vehículos recreativos (una casa rodante, sola o con un remolque de bote, y un automóvil, dibujado como camioneta, con un remolque casa rodante o con un remolque de bote). AASHTO no tabula cuánto sobresale el bastidor del tracto detrás de su eje motriz, así que en los tres tractos con semirremolque se supone 1,35 m, la cota que rotula la figura del WB-62 (el mismo supuesto se usa en el tracto de REDEVU y en muchos de los de otras normas). Ese valor y el resto de lo derivado o supuesto están en el mismo documento; las fuentes del doble semirremolque y lo que se derivó o supuso en él, en su [ficha](fichas-flota-integral/logistica-portuaria-pesada.md):

| Id | Vehículo | Clase |
|---|---|---|
| `aashto-bus-12` | Bus interurbano BUS-12 [BUS-40], 12,36 m | bus interurbano |
| `aashto-su-12` | Camión de 3 ejes SU-12 [SU-40], 12,04 m | camión de 3 ejes |
| `aashto-wb-12` | Tracto con semirremolque WB-12 [WB-40], 13,87 m | semirremolque |
| `aashto-wb-19` | Tracto con semirremolque WB-19 [WB-62], 21,03 m | semirremolque |
| `aashto-wb-20` | Tracto con semirremolque WB-20 [WB-67], 22,40 m | semirremolque |
| `aashto-wb-20d` | Doble semirremolque WB-20D [WB-67D], 22,04 m | doble semirremolque |
| `aashto-mh` | Casa rodante MH, 9,15 m | casa rodante |
| `aashto-p-t` | Automóvil con remolque casa rodante P/T, 14,84 m | automóvil con remolque |
| `aashto-p-b` | Automóvil con remolque de bote P/B, 12,80 m | automóvil con remolque |
| `aashto-mh-b` | Casa rodante con remolque de bote MH/B, 16,16 m | casa rodante con remolque |

Y otros nueve vehículos de diseño de AASHTO, los que reproduce de su edición de 2011 el *Manual de Carreteras del Paraguay* (MOPC, revisión 2019, unidad 3, «Diseño Geométrico Vial»): el automóvil, el camión de 2 ejes, cinco buses y los dos dobles largos. Con los diez de arriba están todos los de su tabla menos el triple WB-30T, del que no trae la figura de su giro. El P mide 1,92 m de alto, los de una Chevrolet Suburban: la tabla imprime 1,30 m, el alto de un sedán bajo, y la clase incluye utilitarios deportivos, vans y camionetas. El WB-28D llega al radio interior de su figura en un giro sostenido; en uno de 180° pasa 0,12 m por fuera. Sus fuentes y lo que se derivó o supuso están en el mismo documento:

| Id | Vehículo | Clase |
|---|---|---|
| `aashto-p` | Automóvil P, 5,79 m | automóvil |
| `aashto-su-9` | Camión de 2 ejes SU-9 [SU-30], 9,14 m | camión de 2 ejes |
| `aashto-bus-14` | Bus interurbano BUS-14 [BUS-45], 13,86 m | bus interurbano |
| `aashto-city-bus` | Bus urbano CITY-BUS, 12,19 m | bus urbano |
| `aashto-s-bus-11` | Bus escolar S-BUS-11 [S-BUS-36], 10,91 m | bus escolar |
| `aashto-s-bus-12` | Bus escolar S-BUS-12 [S-BUS-40], 12,19 m | bus escolar |
| `aashto-a-bus` | Bus articulado A-BUS, 18,29 m | bus articulado |
| `aashto-wb-28d` | Doble Rocky Mountain WB-28D [WB-92D], 29,67 m | doble semirremolque |
| `aashto-wb-33d` | Doble Turnpike WB-33D [WB-109D], 34,75 m | doble semirremolque |

Y nueve vehículos de diseño del *Manual de Carreteras: Diseño Geométrico* DG-2018 del Perú (MTC), con los radios y ángulos de sus tablas de giro de 180°. Lo que se derivó o supuso está en el mismo documento:

| Id | Vehículo | Clase |
|---|---|---|
| `dg2018-b2` | Ómnibus de dos ejes B2, 13,20 m | B2 |
| `dg2018-b3-1` | Ómnibus de tres ejes B3-1, 14,00 m | B3-1 |
| `dg2018-b4-1` | Ómnibus de cuatro ejes B4-1, 15,00 m | B4-1 |
| `dg2018-ba-1` | Ómnibus articulado BA-1, 18,30 m | BA-1 |
| `dg2018-t2s1` | Semirremolque simple T2S1, 20,50 m | T2S1 |
| `dg2018-c2r1` | Remolque simple C2R1, 23,00 m | C2R1 |
| `dg2018-t3s2s2` | Semirremolque doble T3S2S2, 23,00 m | T3S2S2 |
| `dg2018-t3s2s1s2` | Semirremolque remolque T3S2S1S2, 23,00 m | T3S2S1S2 |
| `dg2018-t3s3` | Semirremolque simple T3S3, 20,50 m | T3S3 |

Y los siete vehículos patrón de España: sus cotas, de la Tabla A3.1 de la Norma 3.1-IC «Trazado» (Orden FOM/273/2016); su radio mínimo de giro, en el centro del eje director, de la Tabla 2.3-D de la *Guía de nudos viarios* (Orden Circular 32/12), y, de las dos, la altura mayor. Sus fuentes y lo que se derivó o supuso están en el mismo documento:

| Id | Vehículo | Clase |
|---|---|---|
| `es31ic-turismo` | Turismo, 4,80 m | turismo |
| `es31ic-furgon` | Furgón, 6,35 m | furgón |
| `es31ic-autobus-rigido` | Autobús rígido de 3 ejes, 15,00 m | autobús rígido |
| `es31ic-autobus-articulado` | Autobús articulado, 18,75 m | autobús articulado |
| `es31ic-camion-ligero` | Camión ligero, 10,55 m | camión ligero |
| `es31ic-vehiculo-articulado` | Vehículo articulado (tractora y semirremolque), 16,50 m | vehículo articulado |
| `es31ic-tren-de-carretera` | Tren de carretera (camión y remolque), 18,75 m | tren de carretera |

Y los cuatro vehículos de diseño (設計車両) de Japón, de la tabla del art. 4 del 道路構造令. La tabla no dice dónde mide su radio mínimo: se lee en el centro de la huella de la rueda delantera exterior, donde el 保安基準, art. 6, mide el tope de 12 m de todo vehículo. Tampoco da vías ni el pivote del semirremolque: las ruedas van en el costado, y el pivote, sobre el eje trasero del tracto. Sus fuentes y lo que se derivó o supuso están en el mismo documento:

| Id | Vehículo | Clase |
|---|---|---|
| `jp-kozorei-turismo` | Turismo, 4,70 m | 小型自動車 |
| `jp-kozorei-vehiculo-pequeno` | Vehículo pequeño, 6,00 m | 小型自動車等 |
| `jp-kozorei-camion` | Camión, 12,00 m | 普通自動車 |
| `jp-kozorei-semirremolque` | Tracto con semirremolque, 16,50 m | セミトレーラ連結車 |

Y los cuatro vehículos de diseño (설계기준자동차) de Corea, de la tabla del art. 5 del 도로의 구조·시설 기준에 관한 규칙, con lo que les agrega su comentario (해설, MOLIT, diciembre de 2021): el radio mínimo, en el centro de la rueda delantera exterior; el camión, de dos ejes traseros; el semirremolque, de cuatro ejes, con el pivote sobre el eje trasero del tracto, y las vías de su figura 1-3, en su lectura probable. Sus fuentes y lo que se derivó o supuso están en el mismo documento:

| Id | Vehículo | Clase |
|---|---|---|
| `kr-gujo-turismo` | Turismo, 4,70 m | 승용자동차 |
| `kr-gujo-vehiculo-pequeno` | Vehículo pequeño, 6,00 m | 소형자동차 |
| `kr-gujo-camion` | Camión de 3 ejes, 13,00 m | 대형자동차 |
| `kr-gujo-semirremolque` | Tracto con semirremolque de 4 ejes, 16,70 m | 세미트레일러 |

Y tres vehículos de diseño (设计车辆) de China: los que la norma de trazado de carreteras, la JTG D20-2017 (tabla 2.1.3), comparte con la de las vías urbanas, la CJJ 37-2012 (tabla 3.3.1). Su radio mínimo es el de las figuras de giro mínimo de la JTG D20, en el centro del eje director, como en España; el radio de la rueda exterior de esas figuras fija además la vía delantera, que ninguna de las dos normas da. Sus fuentes y lo que se derivó o supuso están en el mismo documento:

| Id | Vehículo | Clase |
|---|---|---|
| `cn-jtg-d20-turismo` | Turismo, 6,00 m | 小客车 |
| `cn-jtg-d20-camion` | Camión, 12,00 m | 载重汽车 |
| `cn-jtg-d20-bus-articulado` | Bus articulado, 18,00 m | 铰接客车 |

Y cinco vehículos de proyecto de México, del *Manual de Proyecto Geométrico de Carreteras* de la SCT (2018): el camión C de su Tabla III.2 y los tractos de sus figuras III.11 a III.14, con tándem trasero en cada unidad. Los dos más largos arrastran un semirremolque y un remolque, que se modela como el WB-20D: un antetren convertidor, aquí de dos ejes, y una segunda caja. Las figuras del manual dan el radio de giro mínimo, en la rueda delantera exterior, y el CTR, al centro del eje delantero, como las de AASHTO, y se leen como ellas: cada vehículo gira con el ángulo del CTR, y su vía delantera se ajusta para que el borde exterior de esa rueda pase por el radio. El manual no da las demás vías ni las alturas: las ruedas traseras van en el costado, salvo las de la última caja de los tractos, que se abren, como en los de AASHTO, lo justo para que la trayectoria interior no quede por fuera de la de la figura; la altura es la máxima de la NOM-012-SCT-2, a la que remite, 4,25 m. Sus fuentes y lo que se derivó o supuso están en el mismo documento:

| Id | Vehículo | Clase |
|---|---|---|
| `mx-sct-c` | Camión de 3 ejes C, 12,50 m | camión de 3 ejes |
| `mx-sct-de-1890` | Tracto con semirremolque DE-1890, 20,88 m | semirremolque |
| `mx-sct-de-1980` | Tracto con semirremolque DE-1980, 22,41 m | semirremolque |
| `mx-sct-de-2545` | Tracto con semirremolque y remolque DE-2545, 27,40 m | semirremolque y remolque |
| `mx-sct-de-2970` | Tracto con semirremolque y remolque DE-2970, 31,66 m | semirremolque y remolque |

Y nueve vehículos de proyecto de Brasil, del *Manual de projeto geométrico de travessias urbanas* del DNIT (IPR 740, 2010): los de su Tabela 25 y sus figuras 46 a 60. El VP, el CO y el O adaptan vehículos de AASHTO, y los manuales anteriores del DNIT (IPR 718, 2005, e IPR 706, 1999) dan los mismos; el OR es el bus de larga distancia, y los demás, combinaciones homologadas en Brasil, con dos semirremolques en los tres bitrenes. El manual da dos radios del giro mínimo: el de la rueda delantera exterior, que sus gabaritos trazan por la cara exterior del neumático, y el RED, al centro del eje delantero. Cada vehículo gira con el menor de los dos ángulos que dan, que en los nueve es el de la rueda: el borde exterior de la rueda delantera exterior pasa por su radio, y el eje delantero no gira más cerrado que el RED. Las ruedas van en el costado, salvo las delanteras del VP, que van donde las dibuja su figura, y las del semirremolque del CA y del CG, que se abren 213 y 114 mm por lado, lo justo para que la trayectoria interior no quede por fuera de la de su figura; en el O, el OR y los bitrenes, cuyas figuras no cierran con sus propias cotas, ningún ángulo que respete el radio de la rueda la alcanza, y, por decisión del mantenedor (9-12-2026), el modelo gira con el de ese radio y pasa hasta 1,51 m por fuera de ella. La altura es la máxima legal que da el manual, 4,40 m, y 4,95 m en el cegonheiro; la del VP, la del automóvil de 5,79 m de REDEVU. Sus fuentes y lo que se derivó o supuso están en el mismo documento:

| Id | Vehículo | Clase |
|---|---|---|
| `br-dnit-vp` | Vehículo liviano VP, 5,80 m | Veículo leve (VP) |
| `br-dnit-co` | Camión o bus convencional CO, 9,10 m | Cam./Ônibus conv. (CO) |
| `br-dnit-o` | Bus urbano largo O, 12,20 m | Ônibus urbano longo (O) |
| `br-dnit-or` | Bus interurbano OR, 14,00 m | Ônibus rodoviário (OR) |
| `br-dnit-ca` | Tracto con semirremolque CA, 18,60 m | Carreta (CA) |
| `br-dnit-bt7` | Bitrén de 7 ejes BT7, 19,80 m | Bitrem de 7 eixos (BT7) |
| `br-dnit-cg` | Tracto con semirremolque portaautos CG, 22,40 m | Cegonheiro (CG) |
| `br-dnit-bt9` | Bitrén de 9 ejes BT9, 25,00 m | Bitrem de 9 eixos (BT9) |
| `br-dnit-btl` | Bitrén largo de 9 ejes BTL, 30,00 m | Bitrem longo/ Rodotr. (BTL) |

Y doce vehículos de diseño de Australia, de la *Design Vehicles and Turning Path Templates Guide* de Austroads (AP-G34-23, 2023): los de sus figuras 2.1 a 2.12, todos menos el A-triple, de seis unidades. La guía no da el giro a tope de sus vehículos, solo los radios de sus plantillas, medidos a la rueda delantera exterior: cada vehículo gira con la menor de las suyas, con el borde exterior de esa rueda sobre su radio (decisión del mantenedor, 21-12-2026), así que su giro real puede ser más cerrado. El automóvil con remolque gira con su plantilla de 12,5 m, no con los 6,3 m del automóvil solo, y el tren de carretera tipo I y el tritrén, con las de 15 m. Las vías y los neumáticos se leen en las figuras. La altura, que la guía no da, es la del vehículo común más alto de su clase, de la ficha de su fabricante, y sin ella, la que imprime un documento oficial de diseño de la región para un vehículo de su clase (decisión del mantenedor, 21-12-2026): 4,3 m en los semirremolques y sus tractos, la de los semirremolques de Freighter; 3,18 m en el remolque del automóvil, la de la casa rodante Snowy River SRT-22; 2,20 m en el automóvil, la del auto B99 de Christchurch, de sus mismas medidas, y en el vehículo de servicio, el camión o bus rígido, el bus rígido largo y el bus articulado, las de los vehículos de su clase de Auckland Transport. El dolly del tren de carretera tipo I toma 1,25 m, la de su quinta rueda, como los demás antetrenes. Quien necesite el máximo legal, 4,3 m, crea un vehículo propio en **Crear vehículo**. El remolque del automóvil se dibuja como una casa rodante, con una lanza en A dentro del rectángulo de la guía, que sigue siendo su huella. Cada articulación se detiene en los 70° de la guía. Sus fuentes y lo que se derivó o supuso están en el mismo documento:

| Id | Vehículo | Clase |
|---|---|---|
| `au-austroads-automovil` | Automóvil, 5,20 m | Passenger vehicle (5.2 m) |
| `au-austroads-automovil-remolque` | Automóvil con remolque, 17,60 m | Passenger vehicle towing trailer (17.6 m) |
| `au-austroads-vehiculo-servicio` | Vehículo de servicio, 8,80 m | Service vehicle (8.8 m) |
| `au-austroads-camion-bus-rigido` | Camión o bus rígido, 12,50 m | Single unit truck/bus (12.5 m) |
| `au-austroads-bus-rigido-largo` | Bus rígido largo, 14,50 m | Long rigid bus (14.5 m) |
| `au-austroads-bus-articulado` | Bus articulado, 19,00 m | Articulated bus (19 m) |
| `au-austroads-semirremolque` | Tracto con semirremolque, 19,00 m | Prime mover and semi-trailer (19 m) |
| `au-austroads-semirremolque-largo` | Tracto con semirremolque largo, 25,00 m | Prime mover and long semi-trailer (25 m) |
| `au-austroads-bitren-25` | Bitrén, 25,00 m | B-double (25 m) |
| `au-austroads-bitren-26` | Bitrén, 26,00 m | B-double (26 m) |
| `au-austroads-tren-tipo-1` | Tren de carretera tipo I, 36,20 m | A-double (Type I road train) (36.2 m) |
| `au-austroads-tritren` | Tritrén, 35,40 m | B-triple (35.4 m) |

Y los cuatro vehículos de diseño de Nueva Zelanda, de la RTS 18 de Land Transport New Zealand, *New Zealand on-road tracking curves for heavy motor vehicles* (agosto de 2007): los de sus figuras de las pp. 6 a 10 y de sus 17 láminas a 1:250. Sus láminas trazan los giros con la envolvente de la carrocería, y su radio lo recorre la esquina delantera exterior: por decisión del mantenedor (21-12-2026), cada uno gira con el ángulo que pone esa esquina en el menor radio de sus láminas, 10 m en el camión rígido mediano y 12,5 m en los otros tres, el giro que la ley exige a todo vehículo. Es el giro de esa lámina, no un tope de la dirección, que la RTS 18 no da. Donde sus láminas no siguen la cota impresa, se toma la que barre más hacia adentro: los 7,10 m impresos del camión rígido grande, y en el bus de turismo, unos 7,2 m, como lo trazan sus láminas, y no sus 6,70 m impresos. El semirremolque mide 17,90 m, como su figura y sus láminas (el texto dice 18 m), y es anterior a los 19 m que admite la regla neozelandesa de 2016; lleva los 9,4 m del pivote al eje trasero equivalente con que se trazaron sus curvas, que según la RTS 18 solo valen marchando hacia adelante. Las vías y los neumáticos, que la RTS 18 no acota, se miden en el dibujo de sus láminas. La altura del camión grande y del bus, que la RTS 18 no da y de los que no se pudo leer la ficha de un fabricante, es la que imprime Auckland Transport para vehículos de su clase (decisión del mantenedor, 21-12-2026): 4,25 m y 3,89 m; la del camión mediano se mide en su propio dibujo, más alto: 3,76 m; la del semirremolque, la máxima legal de Nueva Zelanda, 4,3 m, porque los 4,371 m que imprime Auckland Transport para su semirremolque de las mismas cotas de largo la pasan. Sus fuentes y lo que se derivó o supuso están en el mismo documento:

| Id | Vehículo | Clase |
|---|---|---|
| `nz-rts18-camion-mediano` | Camión rígido mediano, 8,00 m | Medium rigid truck |
| `nz-rts18-camion-grande` | Camión rígido grande, 11,50 m | Large rigid truck |
| `nz-rts18-semirremolque` | Tracto con semirremolque, 17,90 m | Semi-trailer |
| `nz-rts18-bus-turismo` | Bus de turismo, 12,60 m | Tour coach |

Y dieciocho vehículos tipo de Suecia, de la VGU de Trafikverket, *Vägars och gators utformning: Krav, Grundvärden* (publicación 2024:148, versión 2.0, de diciembre de 2026): 17 de sus 19 vehículos tipo, con uno de ellos, el Lbn, como dos: un camión y un bus urbano. La VGU da el radio de giro y la anchura de paso de cada uno, y el ángulo de las ruedas con que los calcula. Los rígidos giran con el menor de dos ángulos: los 42,5° de la norma y el que pone la esquina delantera exterior de la carrocería en el radio impreso, que es lo que dan sus anchuras de paso. Los articulados giran con 33°, el de la conducción normal de la norma, así que su giro real puede ser más cerrado: la VGU deja 40° para analizar toda la capacidad de giro. Es el de un giro corto, como el de un cruce: salvo el tren modular de 25,25 m y el bus articulado, no lo sostienen en uno más largo, en que sus últimas unidades se cerrarían hacia el centro. Las alturas son las que imprime, salvo las del minibús, el remolque del tractor agrícola y la cama baja, medidas en sus figuras. El quitanieves lleva la hoja plegada, de 3,70 m, y se calcula con ese ancho en todo el largo, como en la norma; la cama baja va vacía. No están la moto, de la que la norma no da ejes ni giro, ni la cosechadora que arrastra su cabezal, que dirige con las ruedas traseras: Steerline admite la dirección solo trasera en un vehículo sin remolque. Sus fuentes y lo que se derivó o supuso están en el mismo documento:

| Id | Vehículo | Clase |
|---|---|---|
| `se-vgu-automovil` | Automóvil, 4,90 m | Personbil P |
| `se-vgu-automovil-casa-rodante` | Automóvil con remolque casa rodante, 13,30 m | Personbil med husvagn Ph |
| `se-vgu-minibus` | Minibús, 7,00 m | Minibuss Lbm |
| `se-vgu-camion-cisterna` | Camión cisterna o recolector, 9,40 m | Oljebil, sopbil Los |
| `se-vgu-camion-pesado` | Camión pesado, 12,00 m | Tunga lastbilar och normalbussar Lbn |
| `se-vgu-bus-urbano` | Bus urbano, 12,00 m | Tunga lastbilar och normalbussar Lbn |
| `se-vgu-bus-largo` | Bus largo, 13,00 m | Förlängd normalbuss Bf |
| `se-vgu-bus-3-ejes` | Bus de tres ejes, 15,00 m | Boggibuss Bb |
| `se-vgu-bus-3-ejes-direccional` | Bus de tres ejes con eje trasero direccional, 15,00 m | Boggibuss Bbsa |
| `se-vgu-bus-articulado` | Bus articulado, 18,00 m | Ledbuss Bl |
| `se-vgu-semirremolque` | Tracto con semirremolque, 16,00 m | Lastbil med påhängsvagn eller släpvagn Lps |
| `se-vgu-camion-forestal` | Camión forestal con remolque, 24,00 m | Skogsbil Ls |
| `se-vgu-tractor-agricola` | Tractor agrícola con remolque, 13,30 m | Traktor med släp Ts |
| `se-vgu-tren-modular-25` | Camión modular con remolque, 25,25 m | Lastbil med släpvagn av modultyp Lmod |
| `se-vgu-tren-modular-34` | Tren modular AB doble, 34,50 m | Lastbil med släpvagn av modultyp Lmodf, förlängd |
| `se-vgu-cama-baja` | Tracto con cama baja, 19,00 m | Specialfordon Lspec |
| `se-vgu-bomberos-escala` | Bomberos con escala, 14,30 m | Utryckningsfordon Lu |
| `se-vgu-quitanieves` | Camión quitanieves, 10,95 m | Driftfordon Ldrift |

Y seis vehículos de diseño de Finlandia, todos los de la guía de intersecciones de Väylävirasto, *Tasoliittymien suunnittelu* (Väyläviraston ohjeita 6/2026, vigente desde el 1 de febrero de 2026). La guía mide su radio de giro en el centro del eje delantero, y ahí lo pone cada vehículo; de los dos radios que da, se toma el menor, el de los modos de conducción B a D. Es el de un giro corto, como el de un cruce: los tres conjuntos no lo sostienen en uno más largo, en que sus últimas unidades se cerrarían hacia el centro. Los pesados miden 4,4 m de alto, como imprime la guía, también el bus; el automóvil, 1,50 m, como lo dibuja, y no los 1,35 m que imprime. Sus fuentes y lo que se derivó o supuso están en el mismo documento:

| Id | Vehículo | Clase |
|---|---|---|
| `fi-vayla-automovil` | Automóvil, 5,00 m | Henkilöauto (Ha) |
| `fi-vayla-camion` | Camión, 8,00 m | Kuorma-auto (Ka) |
| `fi-vayla-bus` | Bus, 13,50 m | Linja-auto (La) |
| `fi-vayla-tren-modular` | Camión modular con remolque, 25,25 m | Moduulirekka (Kam) |
| `fi-vayla-camion-remolque` | Camión con remolque, 30,60 m | Perävaunullinen kuorma-auto (Kap) |
| `fi-vayla-semirremolque-remolque` | Tracto con semirremolque y remolque, 34,50 m | Perävaunullinen kuorma-auto (Kapp+p) |

Y nueve vehículos de diseño de Polonia, los de la Tab. 5.4.1 de la directriz de intersecciones WR-D-31-1, *Wytyczne projektowania skrzyżowań drogowych. Część 1: Wymagania podstawowe* (Ministerstwo Infrastruktury, 2022). La tabla da el largo, el ancho y los radios de cada uno; los ejes, los enganches y los neumáticos se leen en sus láminas. Cada vehículo gira con el borde exterior de la rueda delantera exterior en su radio exterior mínimo. La altura, que la directriz no da, es la del vehículo común más alto de su clase que se vende en Polonia, de la ficha de su fabricante: 1,94 m en el automóvil, 3,50 m en el recolector, 4,00 m en los camiones, el semirremolque y los buses de dos y de tres ejes, que es también el máximo legal, 2,98 m en el tractor agrícola, 3,25 m en sus remolques y 3,40 m en el bus articulado. El tractor agrícola lleva cinco unidades, con el eje delantero direccional de cada remolque, y sus remolques no sostienen el círculo de su radio en un giro largo. Sus fuentes y lo que se derivó o supuso están en el mismo documento:

| Id | Vehículo | Clase |
|---|---|---|
| `pl-wrd31-automovil` | Automóvil, 5,10 m | Pojazd osobowy |
| `pl-wrd31-camion-municipal` | Camión recolector, 9,90 m | Pojazd komunalny (np. śmieciarka) |
| `pl-wrd31-semirremolque` | Tracto con semirremolque, 16,50 m | Pojazd ciężarowy z naczepą |
| `pl-wrd31-camion` | Camión, 12,00 m | Pojazd ciężarowy bez przyczepy |
| `pl-wrd31-camion-remolque` | Camión con remolque, 18,75 m | Pojazd ciężarowy z przyczepą |
| `pl-wrd31-tractor-agricola` | Tractor agrícola con dos remolques, 22,00 m | Ciągnik rolniczy z dwiema przyczepami |
| `pl-wrd31-bus-2-ejes` | Bus de dos ejes, 13,50 m | Autobus dwuosiowy |
| `pl-wrd31-bus-3-ejes` | Bus de tres ejes, 15,00 m | Autobus trzyosiowy |
| `pl-wrd31-bus-articulado` | Bus articulado, 18,75 m | Autobus przegubowy |

Y seis vehículos de diseño de Noruega, todos los de la norma de calles y carreteras de Statens vegvesen, *Veg- og gateutforming* (vegnormal N100:2026, vigente desde el 10 de noviembre de 2026). La norma da el largo, el ancho y el radio de giro de cada uno, el que recorre la esquina delantera exterior de la carrocería, y ahí la pone cada vehículo; los ejes y los enganches son los de sus figuras, y los neumáticos, los del DWG de sus curvas de giro. El bus gira sobre el primero de sus dos ejes traseros, como en su curva. En el tren modular, la tabla y la curva no coinciden: manda la tabla, que es obligatoria, y el tren barre 0,40 m menos que su curva en el giro de 180°. Ese radio es el de un giro corto, como el de un cruce: el tren no lo sostiene en uno más largo, en que su última unidad se cerraría hacia el centro. La norma no da las alturas: el automóvil, que en ella es también furgón, toma 1,99 m, y el bus, 4,00 m, los del furgón corto y el autocar de un piso más altos cuyas fichas se pudieron leer; el camión, el camión con remolque y el tren modular, 4,50 m, los de la norma noruega de entregas de mercancías, y el camión pequeño, 4,40 m, los del camión de 8 m de la guía finlandesa. Sus fuentes y lo que se derivó o supuso están en el mismo documento:

| Id | Vehículo | Clase |
|---|---|---|
| `no-n100-automovil` | Automóvil, 4,80 m | Personbil, varebil og kombibil (P) |
| `no-n100-camion-pequeno` | Camión pequeño, 8,00 m | Liten lastebil (LL) |
| `no-n100-camion` | Camión, 12,00 m | Lastebil (inkl. brannbil med stige) (L) |
| `no-n100-bus-3-ejes` | Bus de tres ejes, 15,00 m | Boggiebuss (B) |
| `no-n100-camion-remolque` | Camión con remolque, 22,00 m | Vogntog (VT) |
| `no-n100-tren-modular` | Tren modular B doble, 25,25 m | Modulvogntog (MVT) |

Y seis vehículos de diseño de Taiwán, todos los de la norma de carreteras de su Ministerio de Transportes y Comunicaciones (MOTC), 公路路線設計規範 (*Gonglu Luxian Sheji Guifan*, vigente desde el 28 de julio de 2026). Su tabla 1.5.1 da el largo, el ancho, el alto y las distancias entre ejes de cada uno, y sus láminas, tres radios de su giro. Cada vehículo gira con la cara exterior de la rueda delantera exterior en su radio mínimo; en el WB12 rige el radio de la esquina delantera, que pide un ángulo apenas menor. El automóvil mide 2,0 m de alto, y los demás, 4,1 m, como da la tabla. La norma no da el ancho de los neumáticos: se toma uno de 0,30 m, con su cara exterior donde la dibujan las láminas. El doble semirremolque WB18 lleva cuatro unidades, con el antetren del segundo. Sus fuentes y lo que se derivó o supuso están en el mismo documento:

| Id | Vehículo | Clase |
|---|---|---|
| `tw-motc-automovil` | Automóvil, 5,50 m | 小客車 |
| `tw-motc-camion` | Camión, 9,00 m | 貨車 |
| `tw-motc-bus` | Bus, 12,20 m | 大客車 |
| `tw-motc-semirremolque-wb12` | Tracto con semirremolque WB12, 15,00 m | 中型半聯結車 |
| `tw-motc-semirremolque-wb15` | Tracto con semirremolque WB15, 16,50 m | 大型半聯結車 |
| `tw-motc-doble-semirremolque-wb18` | Doble semirremolque WB18, 20,00 m | 全聯結車 |

Y trece vehículos tipo de Dinamarca, todos los de las reglas de vialidad danesas (Vejregler) de Vejdirektoratet, *Grundlag for udformning af trafikarealer* (septiembre de 2023, corregido en diciembre de 2025). El manual no da un radio de giro, sino el ángulo máximo de las ruedas delanteras, y cada vehículo gira con él; las láminas oficiales de sus curvas lo confirman. El bus de 25 m y la casa rodante no están en su tabla de ángulos: el bus toma los 42° del círculo que dibuja su lámina, y no los 42 gon (37,8°) que ella rotula, y la casa rodante, el menor de la tabla. Los buses de 13,7 y 15 m giran sobre su eje motriz, porque el tercero es autodireccional, y el último eje del de 25 m gira con la articulación, como en su lámina. El transporte especial toma las cotas de la lámina de sus curvas. Los camiones miden 4,00 m de alto, los buses, 3,65 m, y la casa rodante, 3,30 m, como da el manual; el automóvil, que en él es también furgón, toma 1,90 m, y el tractor barredor, 2,29 m, los de vehículos que se venden allá. Sus fuentes y lo que se derivó o supuso están en el mismo documento:

| Id | Vehículo | Clase |
|---|---|---|
| `dk-vr-tractor-barredor` | Tractor barredor con remolque, 6,86 m | Traktor med anhænger og kost |
| `dk-vr-automovil` | Automóvil, 4,80 m | Person- og varebil |
| `dk-vr-bus-12` | Bus, 12,00 m | Bus med længden 12 m |
| `dk-vr-bus-13` | Bus de tres ejes, 13,70 m | Bus med længden 13,7 m |
| `dk-vr-bus-15` | Bus de tres ejes, 15,00 m | Bus med længden 15 m |
| `dk-vr-bus-biarticulado` | Bus biarticulado, 25,00 m | Flerleddet bus med længde på 25 m |
| `dk-vr-casa-rodante` | Casa rodante, 7,50 m | Autocamper |
| `dk-vr-camion-recolector` | Camión recolector, 9,62 m | Renovationskøretøjer/lastbil 10 m |
| `dk-vr-camion` | Camión, 12,00 m | Lastbil med længden 12 m |
| `dk-vr-camion-remolque` | Camión con remolque, 18,75 m | Påhængsvogntog |
| `dk-vr-semirremolque` | Tracto con semirremolque, 16,50 m | Sættevogntog |
| `dk-vr-tren-modular` | Tren modular B doble, 25,18 m | Modulvogntog |
| `dk-vr-transporte-especial` | Tracto con semirremolque especial, 22,00 m | Specialkøretøj |

Y siete vehículos de diseño de Columbia Británica, Canadá, los que dibuja con sus medidas el *BC Supplement to TAC Geometric Design Guide* de su Ministry of Transportation and Infrastructure (abril de 2019): dos tractos con semirremolque, tres dobles largos y dos madereros. El suplemento da el radio de la rueda delantera exterior y, en el WB-24 y los tres dobles, también el del centro del eje delantero, que rige. Estos cuatro tienen dos, uno para girar 90° y otro, mayor, para girar 180°, y a tope giran con el primero: para un giro de 180°, fije en **Volante** el segundo, que es de 16,8 m en el WB-24, 14,9 m en los RMD y 17,1 m en el TPD41. Los madereros llevan una lanza telescópica: los troncos se apoyan en dos soportes, y bajo ellos va el remolque, cuyo eje delantero en el LG3, y los dos en el LG5, apuntan siempre al enganche de la lanza. El suplemento remite las medidas de otros dos vehículos, el I-BUS y el WB-20, a la guía nacional de la TAC, que es de pago: no están. Tampoco da las alturas: los semirremolques furgón miden 4,12 m, los 13 pies y 6 pulgadas corrientes allá; los troncos y el semirremolque del WB-24, 4,15 m, el máximo legal de la provincia, como en su manual de permisos, y los tractos que tiran de semirremolques, 4,10 m. Sus fuentes y lo que se derivó o supuso están en el mismo documento:

| Id | Vehículo | Clase |
|---|---|---|
| `ca-bc-semirremolque-wb15` | Tracto con semirremolque WB-15, 19,55 m | WB-15 Tractor Semi-Trailer (W15) |
| `ca-bc-semirremolque-wb24` | Tracto con semirremolque WB-24, 34,70 m | WB-24 (W24) |
| `ca-bc-doble-rmd31` | Doble Rocky Mountain RMD31, 31,00 m | Rocky Mountain Double (RMD31) |
| `ca-bc-doble-rmd32` | Doble Rocky Mountain RMD32, 32,00 m | Rocky Mountain Double (RMD32) |
| `ca-bc-doble-tpd41` | Doble Turnpike TPD41, 40,97 m | Turnpike Double (TPD41) |
| `ca-bc-camion-maderero` | Camión maderero con remolque LG3, 21,78 m | Tri-Axle Trailer Logging Truck (LG3) |
| `ca-bc-tracto-maderero` | Tracto maderero con dolly jeep y remolque de poste LG5, 22,67 m | Tractor Tandem Jeep / Pole Trailer (LG5) |

Y once vehículos de diseño de Hong Kong, los que dibuja con su giro el *Transport Planning and Design Manual* (TPDM) de su Transport Department (volumen 2, capítulo 2, agosto de 2026): dos automóviles, un bus ligero, dos buses de turismo, tres de dos pisos, un camión de reparto, un carro de bomberos con plataforma y un portacontenedor. El manual da tres círculos de cada giro: el de la rueda delantera exterior, uno exterior y uno interior. Cada vehículo gira con esa rueda en el suyo; en el Austin y el portacontenedor rige el de la esquina delantera, que pide un ángulo algo menor. Donde el manual no acota los ejes, se leen en las proporciones de sus dibujos; los del bus ligero los da otra de sus tablas, y los del Daimler Fleetline, que dibuja como un esquema, salen de los tres círculos. El carro de bomberos lleva el brazo delante de la cabina, y mide 4,37 m de alto, el gálibo que el manual pide para él; los demás miden lo que da su tabla. Sus fuentes y lo que se derivó o supuso están en el mismo documento:

| Id | Vehículo | Clase |
|---|---|---|
| `hk-tpdm-automovil` | Automóvil, 4,57 m | Private car |
| `hk-tpdm-automovil-grande` | Automóvil grande, 5,49 m | Private car (large size) |
| `hk-tpdm-bus-ligero` | Bus ligero, 6,99 m | Public light bus |
| `hk-tpdm-bus-turismo-bedford` | Bus de turismo, 9,09 m | Tourist bus 35 seater Bedford |
| `hk-tpdm-bus-turismo-austin` | Bus de turismo, 9,15 m | Tourist bus Austin 950 FJ |
| `hk-tpdm-bus-fleetline` | Bus de dos pisos, 10,01 m | Bus Daimler Fleetline |
| `hk-tpdm-bus-metro` | Bus de dos pisos, 11,45 m | Metro bus |
| `hk-tpdm-bus-12` | Bus de dos pisos, 12,00 m | 12m bus |
| `hk-tpdm-camion-reparto` | Camión de reparto, 7,63 m | Goods vehicle |
| `hk-tpdm-bomberos` | Carro de bomberos con plataforma, 11,80 m | Larger fire appliance |
| `hk-tpdm-contenedor` | Tracto con semirremolque portacontenedor, 16,00 m | Articulated container vehicle |

Y nueve vehículos de diseño de Kenia, todos los del *Road Design Manual* (RDM 1.3) de su Ministry of Roads and Transport (2025), que dice adoptar la armonización de los países de la Comunidad de África Oriental: un 4×4, un bus, un bus articulado, un camión, tres tractos con semirremolque, un camión con remolque y un doble semirremolque (interlink). La tabla da sus medidas y el radio de la rueda delantera exterior. La fila del bus articulado no suma su largo, y se completa con el A-BUS de AASHTO, cuyas medidas repite; el DV9, rotulado como camión con remolque, es un tracto con semirremolque, como en el proyecto de norma de África Oriental. El pivote del tracto con semirremolque DV5 se lee en el manual de Mozambique, que dibuja el mismo vehículo. El bus pasa 0,30 m por fuera del radio interior de su figura en un giro sostenido, y 0,35 m en el de 180°, y el DV5 barre menos que la suya, que gira más cerrado que la tabla: 0,28 m en el giro de 180° y 0,40 m en el de 150°. El 4×4 mide 2,33 m de alto, los del Toyota Land Cruiser 78 con su parrilla de techo, y no los 1,3 m que imprime la tabla. Sus fuentes y lo que se derivó o supuso están en el mismo documento:

| Id | Vehículo | Clase |
|---|---|---|
| `ke-rdm-utilitario` | Utilitario 4×4 DV1, 5,80 m | 4x4 utility |
| `ke-rdm-bus` | Bus DV2, 12,30 m | Single unit bus |
| `ke-rdm-bus-articulado` | Bus articulado DV3, 18,30 m | Articulated bus |
| `ke-rdm-camion` | Camión DV4, 11,00 m | Single unit truck |
| `ke-rdm-semirremolque-15` | Tracto con semirremolque DV5, 15,00 m | Truck + semi-trailer |
| `ke-rdm-semirremolque-18` | Tracto con semirremolque DV6, 18,50 m | Typical 5-axle truck |
| `ke-rdm-camion-remolque` | Camión con remolque DV7, 22,00 m | Rigid truck and drawbar trailer |
| `ke-rdm-interlink` | Doble semirremolque interlink DV8, 22,00 m | Interlink (with a short truck tractor) |
| `ke-rdm-semirremolque-22` | Tracto con semirremolque DV9, 22,00 m | Rigid truck and drawbar trailer |

Y diecisiete vehículos de referencia de los Países Bajos, los que se atribuyen a CROW, que publica la ASVV, las recomendaciones para las calles neerlandesas: un scooter de movilidad, un automóvil, solo y con tres remolques, una ambulancia, una casa rodante, un camión, un camión de rescate, un carro de bomberos, dos buses, un bus articulado, un tracto con semirremolque, un camión con remolque, una cosechadora y un tractor agrícola con remolque. **Sus medidas vienen del pedido de un usuario, y doce de los diecisiete siguen sin cotejar con la norma:** el sello lo dice en el plano. Los otros cinco se cotejaron con la ASVV 2021: el automóvil, el camión, el tracto con semirremolque, el bus de dos ejes y el articulado. El pedido da el ángulo de las ruedas, y ningún radio; los 5,80 m entre ejes del bus de dos ejes, el largo y el ancho de la ambulancia, el círculo de giro del scooter de movilidad y el alto del scooter, del automóvil, del camión y del carro de bomberos son los que imprime CROW. Sus fuentes, cómo se leyó el pedido y lo que falta cotejar están en el mismo documento.

| Id | Vehículo | Clase |
|---|---|---|
| `nl-crow-scooter-movilidad` | Scooter de movilidad, 1,32 m | Scootmobiel |
| `nl-crow-automovil` | Automóvil, 4,88 m | Personenauto |
| `nl-crow-ambulancia` | Ambulancia, 6,27 m | Ambulance |
| `nl-crow-casa-rodante` | Casa rodante, 10,00 m | Camper |
| `nl-crow-camion` | Camión, 12,00 m | Vrachtauto |
| `nl-crow-cosechadora` | Cosechadora, 12,00 m | Landbouwvoertuig 2 |
| `nl-crow-camion-rescate` | Camión de rescate, 12,00 m | Bergingsvoertuig |
| `nl-crow-bomberos` | Carro de bomberos, 12,00 m | Brandweerauto |
| `nl-crow-bus-2-ejes` | Bus de dos ejes, 12,02 m | Autobus 1 |
| `nl-crow-bus-3-ejes` | Bus de tres ejes, 15,00 m | Autobus 2 |
| `nl-crow-automovil-caballos` | Automóvil con remolque para caballos, 8,38 m | Personenauto + Paardentrailer |
| `nl-crow-automovil-remolque` | Automóvil con remolque de caja, 10,88 m | Personenauto + Aanhanger |
| `nl-crow-automovil-bote` | Automóvil con remolque de bote, 12,88 m | Personenauto + Boottrailer |
| `nl-crow-semirremolque` | Tracto con semirremolque, 16,50 m | Trekker Oplegger |
| `nl-crow-tractor-agricola` | Tractor agrícola con remolque, 18,00 m | Landbouwvoertuig 1 |
| `nl-crow-bus-articulado` | Bus articulado, 18,75 m | Gelede Bus |
| `nl-crow-camion-remolque` | Camión con remolque, 19,25 m | Vrachtauto + Aanhanger |

Y dieciséis vehículos de diseño de Indonesia, los de la *Pedoman Desain Geometrik Jalan* (PDGJ) de Bina Marga, su dirección de carreteras (Pedoman No. 13/P/BM/2021): un automóvil, dos minibuses, cinco buses, cuatro camiones, dos carros de bomberos y dos tractos con semirremolque. La tabla da sus medidas y el radio del centro del eje delantero, y ahí lo pone cada vehículo; con él salen también los radios interiores del giro de 180° y los ángulos de las ruedas que imprimen las plantillas. El alto de los camiones y del minibús de 6,17 m es el de uno carrozado, porque la tabla imprime el del chasis con cabina. Los dos carros de bomberos, que la tabla deja sin alto, toman el de los camiones, y los dos conjuntos, el máximo legal, 4,20 m. Queda fuera uno de los diecisiete, el camión con remolque de 16,80 m, cuyas cotas no concuerdan. Sus fuentes y lo que se derivó o supuso están en el mismo documento:

| Id | Vehículo | Clase |
|---|---|---|
| `id-pdgj-automovil` | Automóvil, 4,19 m | Toyota Avanza |
| `id-pdgj-minibus-5` | Minibús, 5,38 m | Toyota Hiace |
| `id-pdgj-minibus-6` | Minibús, 6,17 m | Isuzu ELF NLR 55 BLX |
| `id-pdgj-bomberos-2-ejes` | Carro de bomberos, 7,73 m | Truk Pemadam Kebakaran 2 |
| `id-pdgj-bus-urbano-7` | Bus urbano, 7,30 m | Bus Angkutan Masal Sedang |
| `id-pdgj-bus-7` | Bus, 7,26 m | Bus Mitsubishi Kecil |
| `id-pdgj-bus-8` | Bus, 7,68 m | Bus Sedang Mitsubishi FE84GBC(4x2) |
| `id-pdgj-camion-9` | Camión de 2 ejes, 8,85 m | Truk Hino 500 Cargo FG 260 JM (T1.2) |
| `id-pdgj-camion-8` | Camión de 2 ejes, 7,60 m | Truk Isuzu Giga FVR 34 S 245 PS (T1.2) |
| `id-pdgj-bomberos-3-ejes` | Carro de bomberos, 9,93 m | Truk Pemadam Kebakaran 1 |
| `id-pdgj-bus-urbano-12` | Bus urbano, 11,95 m | Bus angkutan massal ukuran besar |
| `id-pdgj-camion-3-ejes` | Camión de 3 ejes, 11,95 m | Truk Hino 500 Cargo FL 245 JW (T1.22) |
| `id-pdgj-camion-12` | Camión de 2 ejes, 11,95 m | Truk Isuzu Giga FVR 34 U (T1.2) |
| `id-pdgj-bus-12` | Bus, 12,10 m | Bus Besar |
| `id-pdgj-semirremolque-4-ejes` | Tracto con semirremolque de 4 ejes, 16,20 m | Truk Gandengan Hino 4 sumbu (T1.2+2.2) |
| `id-pdgj-semirremolque-6-ejes` | Tracto con semirremolque de 6 ejes, 16,40 m | Truk Tempelan Hino 6 sumbu (T1.22+222) |

Y seis vehículos de diseño de Irlanda, los de la norma de intersecciones de Transport Infrastructure Ireland, *Geometric Design of Junctions* (DN-GEO-03060, mayo de 2023, Appendix A): un automóvil, un bus, un bus articulado, un camión, un tracto con semirremolque y un camión con remolque. Una lámina da las medidas, la vía, el tiempo de tope a tope y el radio de giro de cada uno. El radio es entre bordillos, donde el vehículo pone la cara exterior de la rueda delantera exterior, o, en el bus y en el camión, entre muros, donde pone la esquina delantera de la carrocería. El del tracto con semirremolque es el de un giro corto, como el de un cruce: no lo sostiene en uno más largo, en que el semirremolque se cerraría hacia el centro. La vía impresa deja las ruedas por dentro del costado en cuatro de ellos, hasta 0,10 m en el bus. El automóvil y los dos buses no toman el alto impreso, menor que el de vehículos reales de su clase: el automóvil mide 1,94 m, los del Toyota Land Cruiser, y cada bus, 3,40 m, los de un bus eléctrico real. Queda fuera el autocar de 15 m, porque la norma no dice qué ejes giran. Sus fuentes y lo que se derivó o supuso están en el mismo documento:

| Id | Vehículo | Clase |
|---|---|---|
| `ie-dngeo-automovil` | Automóvil, 4,22 m | DB32 Private Car |
| `ie-dngeo-bus` | Bus, 12,00 m | 'Standard' Rigid Bus |
| `ie-dngeo-bus-articulado` | Bus articulado, 17,87 m | Bendi-Bus |
| `ie-dngeo-camion` | Camión, 11,00 m | 11m (Large) Rigid Truck (12.5m min. radius) |
| `ie-dngeo-semirremolque` | Tracto con semirremolque, 16,48 m | FTA Design Articulated Vehicle (1998) |
| `ie-dngeo-camion-remolque` | Camión con remolque, 18,75 m | FTA Design Drawbar Vehicle (1998) |

Y once vehículos de diseño de Letonia, los de las recomendaciones para intersecciones a nivel de Latvijas Valsts ceļi (LVC), la empresa estatal que administra sus carreteras (*Ieteikumi ceļu projektēšanai. Vienlīmeņa ceļu mezgli*, 2025): un automóvil, un furgón, dos camiones, un camión recolector, tres buses, un bus articulado, un tracto con semirremolque y un camión con remolque. La tabla da sus medidas y el radio exterior de giro, el de la esquina delantera de la carrocería, y ahí la pone cada vehículo. Con ese mismo ángulo salen las otras dos cifras de sus láminas, el radio de la rueda delantera exterior y lo que sale la cola, a menos de 1,5 cm. La distancia entre ejes del tracto es la de su lámina, 3,95 m, porque con los 2,95 m de la tabla no suma su largo. Las recomendaciones no traen una tabla de fricción lateral. Sus fuentes y lo que se derivó o supuso están en el mismo documento:

| Id | Vehículo | Clase |
|---|---|---|
| `lv-lvc-automovil` | Automóvil, 4,88 m | Vieglais pasažieru transportlīdzeklis (L=4.88m) |
| `lv-lvc-furgon` | Furgón, 6,84 m | Kravas transportlīdzeklis < 3,5 t (L=6.84m) |
| `lv-lvc-camion-2-ejes` | Camión de 2 ejes, 9,22 m | Kravas transportlīdzeklis > 3,5 t (2-asu, L=9.22m) |
| `lv-lvc-camion-3-ejes` | Camión de 3 ejes, 9,70 m | Kravas transportlīdzeklis > 3,5 t (3-asu, L=9.70m) |
| `lv-lvc-camion-recolector` | Camión recolector, 9,90 m | Atkritumu izvešanas transportlīdzeklis (3-asu, L=9.90m) |
| `lv-lvc-bus-12` | Bus de dos ejes, 12,00 m | Autobuss (2-asu, L=12.00m) |
| `lv-lvc-bus-13` | Bus de tres ejes, 13,70 m | Autobuss (3-asu, L=13.70m) |
| `lv-lvc-bus-15` | Bus de tres ejes, 14,95 m | Autobuss (3-asu, L=15.00m) |
| `lv-lvc-bus-articulado` | Bus articulado, 18,00 m | Autobuss (Posmainais, L=18.00m) |
| `lv-lvc-semirremolque` | Tracto con semirremolque, 16,50 m | Vilcējs ar puspiekabi (L=16.50m) |
| `lv-lvc-camion-remolque` | Camión con remolque, 18,75 m | Kravas transportlīdzeklis ar piekabi (L=18.75m) |

Y nueve vehículos de diseño de Israel, los de las directrices de calles urbanas de sus Ministerios de Construcción y Vivienda y de Transporte (*Hanchayot le-tichnun rechovot be-arim*, 2.ª edición, octubre de 2020): un automóvil, un vehículo de servicio, un camión, un bus urbano, dos buses articulados, dos tractos con semirremolque y un camión con remolque. La tabla da sus medidas y el radio exterior de giro, que recorre la esquina delantera de la carrocería, y ahí la pone cada vehículo. El camión con remolque barre 0,36 m menos que lo que imprime su gráfico, que rotula ese radio y dibuja un giro más cerrado. Los de los tres buses y del vehículo de servicio, en cambio, dibujan un giro más abierto que el que rotulan: el de 180° del bus ocupa aquí, de lado a lado, 1,30 m menos que el dibujado. La norma no da los altos, solo el máximo legal de los camiones y los buses, 4,00 m: salen de sus propios dibujos, de otras directrices del Ministerio de Transporte y de las fichas de un carrocero israelí. Los dos tractos con semirremolque miden 4,30 m, los de uno con un contenedor alto. Sus fuentes y lo que se derivó o supuso están en el mismo documento:

| Id | Vehículo | Clase |
|---|---|---|
| `il-hanchayot-automovil` | Automóvil P, 5,00 m | פרטי ומסחרי קל (P) |
| `il-hanchayot-vehiculo-servicio` | Vehículo de servicio SV, 9,50 m | רכב שירות (SV) |
| `il-hanchayot-camion` | Camión SU, 9,00 m | משאית עירונית (SU) |
| `il-hanchayot-bus` | Bus urbano BUS, 12,00 m | אוטובוס (BUS) |
| `il-hanchayot-bus-articulado` | Bus articulado A-BUS, 17,95 m | אוטובוס מפרקי רגיל (A-BUS) |
| `il-hanchayot-bus-articulado-largo` | Bus articulado BRT, 18,75 m | אוטובוס מפרקי ארוך (כולל תאו״מ – BRT) |
| `il-hanchayot-semirremolque-wb12` | Tracto con semirremolque WB-12, 14,10 m | רכב משא מורכב (WB-12) |
| `il-hanchayot-semirremolque-wb15` | Tracto con semirremolque WB-15, 17,60 m | רכב משא מורכב ארוך (WB-15) |
| `il-hanchayot-camion-remolque` | Camión con remolque WB-15, 18,75 m | רכב משא מחובר (WB-15) |

Y cinco vehículos de diseño de Sudáfrica, los de las *Guidelines for Human Settlement Planning and Design*, el «Red Book» (volumen 2, capítulo 7, 2000): un automóvil, un camión, un bus, un camión con remolque y un tracto con semirremolque. Una guía de 2019 reemplazó esa edición, pero no da medidas de vehículos: por eso los nombres llevan el año. La tabla da sus medidas y su radio mínimo, que se pone en la rueda delantera exterior, la lectura que gira más abierto. El enganche del camión con remolque es un supuesto. Ese conjunto barre menos que en las trazas de una guía de 1986, que toma el camión y la lanza como una sola pieza: de 0,63 a 2,10 m menos en un giro largo y, en uno de 90°, como el de un cruce, con un bordillo de 10 m de radio, 2,32 m menos en su punto más cerrado y 2,81 m al entrar en él. En ese mismo giro, el tracto con semirremolque barre 0,43 m menos que en ellas, y el camión, 0,06 m, porque termina antes de que se cierren del todo. El «Red Book» solo da los altos que usa para la distancia de visibilidad, 1,3 y 2,6 m: el automóvil mide 2,00 m, los de un plano de la Johannesburg Roads Agency; el bus, 3,90 m, los de un autocar que se vende allá, y el camión y los conjuntos, 4,30 m, el máximo legal. Sus fuentes y lo que se derivó o supuso están en el mismo documento:

| Id | Vehículo | Clase |
|---|---|---|
| `za-redbook-automovil` | Automóvil, 4,80 m | Passenger car (P) |
| `za-redbook-camion` | Camión, 9,10 m | Single unit (SU) |
| `za-redbook-bus` | Bus, 12,30 m | Single unit bus (BUS) |
| `za-redbook-camion-remolque` | Camión con remolque, 19,20 m | Single unit + trailer (SU+T) |
| `za-redbook-semirremolque` | Tracto con semirremolque WB-15, 17,00 m | Semi-trailer (WB-15) |

Y cuatro vehículos de diseño de Chequia, los de la *Metodika pro rozšíření jízdních pruhů ve směrových obloucích a aplikaci vlečných křivek vozidel* (Brno, 2015), que publica su ministerio de transportes: un automóvil, un camión, un tracto con semirremolque y un bus de tres ejes. Las medidas de su tabla son las del TP 171, las condiciones técnicas checas de las curvas de giro, que no se pudo leer y cuya revisión está anunciada. La tabla da también el radio exterior de giro de cada uno, el de su contorno, que recorre la esquina delantera de la carrocería, y ahí la pone cada vehículo. El documento trae además tablas de anchos barridos para el camión, el tracto con semirremolque y el bus, y con el ángulo que sale de ese radio, el modelo da el radio menor de cada una, a menos de 1 cm, y sus anchos a 90°, a 7 cm o menos en los radios en que ese giro llega a sostenerse. El bus gira sobre el centro de sus dos ejes traseros, como pide su tabla, y no sobre el primero, como lo hace un autocar que dirige el tercer eje: así barre más por dentro, pero su cola sale hasta 0,26 m menos que si girara ahí. Las columnas de esa tabla de 40 m de radio en adelante no se usan, porque no son las de ningún vehículo. El automóvil y el bus no toman el alto impreso, menor que el de vehículos reales de su clase: el automóvil mide 1,66 m, los del Škoda Kodiaq, y el bus, 3,77 m, los del Setra S 519 HD. El documento no trae una tabla de fricción lateral. Sus fuentes y lo que se derivó o supuso están en el mismo documento:

| Id | Vehículo | Clase |
|---|---|---|
| `cz-metodika-automovil` | Automóvil O1, 4,74 m | Osobní automobil |
| `cz-metodika-camion` | Camión N2, 10,10 m | Velký nákladní automobil |
| `cz-metodika-semirremolque` | Tracto con semirremolque NS, 16,50 m | Návěsová souprava |
| `cz-metodika-bus-3-ejes` | Bus de tres ejes BUS15, 14,95 m | Dálkový a linkový autobus |

Y ocho vehículos de diseño de Eslovaquia: el tracto con semirremolque de 16,50 m del TP 73 6102 (*Projektovanie ciest*, 2024), el de sus intersecciones, y los siete del estudio de curvas de barrido que publicó su administración de carreteras, la Slovenská správa ciest (RÚ 3/2012): un automóvil, un furgón, dos camiones, dos buses, uno de ellos articulado, y un camión con remolque. Las plantillas del estudio dan el radio que traza la esquina delantera exterior de la carrocería, impreso en cinco vehículos y leído a escala en el camión de tres ejes y en el camión con remolque, y ahí pone esa esquina cada uno; el del tracto con semirremolque, en el centro del eje delantero, se lee en la figura de su norma. El automóvil, el furgón, el camión de dos ejes y los buses toman un alto mayor que el impreso, que es el de un sedán bajo, un furgón de techo bajo, una cabina sin su caja y un bus sin climatizador. Las normas eslovacas hacen depender la fricción lateral también del peralte, así que no hay una tabla. Sus fuentes y lo que se derivó o supuso están en el mismo documento:

| Id | Vehículo | Clase |
|---|---|---|
| `sk-ssc-automovil` | Automóvil M1, 4,57 m | kategória M1 |
| `sk-ssc-furgon` | Furgón N1, 5,51 m | kategória N1 |
| `sk-ssc-camion-2-ejes` | Camión N2, 8,68 m | kategória N2 |
| `sk-ssc-camion-3-ejes` | Camión N3, 9,80 m | kategória N3 |
| `sk-ssc-bus` | Bus M3, 11,79 m | kategória M3 |
| `sk-ssc-bus-articulado` | Bus articulado M3, 18,75 m | kategória M3 – kĺbový autobus |
| `sk-ssc-camion-remolque` | Camión con remolque N3, 18,75 m | kategória N3 prívesová súprava |
| `sk-ssc-semirremolque` | Tracto con semirremolque, 16,50 m | Vozidlá s max. dĺžkou 16,5 m - súpravy ťahača s návesom, autobusy s 2, 3 a viac nápravami |

Y nueve vehículos de diseño de Islandia, todos los de las *Veghönnunarreglur*, las reglas de diseño de carreteras de Vegagerðin, su administración de caminos y costas (parte 01, edición del 1 de agosto de 2010): un automóvil, un camión pequeño, un camión, un bus de tres ejes, un bus articulado, dos tractos con semirremolque y dos camiones con remolque. Las reglas dibujan las medidas y el giro de cada uno, con el radio de la rueda delantera exterior o, en el automóvil, el de la esquina de la carrocería, y ahí lo pone cada vehículo. Su guía de configuración da además el ángulo de las ruedas a tope, siempre mayor que el de ese radio, y rige el menor: con él, seis de ellos pasan hasta 0,30 m por fuera del radio interior impreso. El bus articulado lleva las cotas de la norma, y barre 0,42 m más que su lámina, que dibuja otro bus. El camión y los conjuntos miden 4,50 m de alto, el máximo que da la norma, aunque el legal es de 4,20 m. El camión pequeño toma ese máximo legal, porque la guía finlandesa de intersecciones da 4,4 m a uno de su tamaño; el alto del automóvil y el del bus de tres ejes salen de vehículos que se venden o circulan allá, y el del bus articulado, del manual danés. Sus fuentes y lo que se derivó o supuso están en el mismo documento:

| Id | Vehículo | Clase |
|---|---|---|
| `is-vhr-automovil` | Automóvil, 4,80 m | Fólksbifreið, FB |
| `is-vhr-camion-pequeno` | Camión pequeño, 8,00 m | Lítil vöru- og flutningabifreið, LVB |
| `is-vhr-camion` | Camión, 12,00 m | Vöru- og flutningabifreið, VB |
| `is-vhr-bus-3-ejes` | Bus de tres ejes, 15,00 m | Hópbifreið, HB |
| `is-vhr-bus-articulado` | Bus articulado, 18,00 m | Liðvagn, LV |
| `is-vhr-semirremolque-16` | Tracto con semirremolque, 16,50 m | Ökutæki með festivagni, ÖF |
| `is-vhr-semirremolque-18` | Tracto con semirremolque, 18,75 m | Ökutæki með festivagni, undantekning, ÖFU |
| `is-vhr-camion-remolque-22` | Camión con remolque, 22,00 m | Ökutæki með tengivagni, ÖT |
| `is-vhr-camion-remolque-25` | Camión con remolque, 25,25 m | Ökutæki með tengivagni, undantekning, ÖTU |

Y siete vehículos de diseño de Ghana, los de la *Ghana Road Design Guide 2023* (RDG) de su Ministry of Roads and Highways: un automóvil, un furgón, dos camiones, un bus y dos tractos con semirremolque. La tabla da sus medidas y sus altos, y las figuras, cuatro radios de un mismo giro: cada vehículo pone el centro de su eje delantero en el radio que la figura le da, el que mejor reproduce los otros tres. En el giro de 180°, dos barren bastante menos por dentro que sus figuras: el tracto con semirremolque de 16,50 m, 0,97 m, y de 0,3 a 0,5 m en los giros más cortos, porque la figura no sigue las medidas de la tabla, y el camión de 12,10 m, 0,62 m, porque la suya imprime los radios de un camión de AASHTO con más distancia entre ejes. El radio del tracto con semirremolque de 21,00 m es el de un giro corto, como el de un cruce: no lo sostiene en uno más largo, en que el semirremolque se cerraría hacia el centro. Sus fuentes y lo que se derivó o supuso están en el mismo documento:

| Id | Vehículo | Clase |
|---|---|---|
| `gh-rdg-automovil` | Automóvil S-5, 4,70 m | Small Vehicle (Saloon/Sedan) |
| `gh-rdg-furgon` | Furgón M-6, 6,00 m | Medium Vehicle (SUV, van, pick-up) |
| `gh-rdg-camion-9` | Camión L-9, 9,10 m | Large Vehicle Type 1 (Medium bus, light/medium truck) |
| `gh-rdg-camion-12` | Camión L-12, 12,10 m | Large Vehicle Type 2 (Heavy truck/ large Bus) |
| `gh-rdg-bus-12` | Bus L-12, 12,10 m | Large Vehicle Type 2 (Heavy truck/ large Bus) |
| `gh-rdg-semirremolque-17` | Tracto con semirremolque T-17, 16,50 m | Trailer Type 1 (Light semi-trailer truck) |
| `gh-rdg-semirremolque-21` | Tracto con semirremolque T-21, 21,00 m | Trailer Type 2 (Heavy semi-trailer truck) |

Y cuatro vehículos de diseño de Honduras, los del *Manual de Carreteras* de su Secretaría de Obras Públicas, Transporte y Vivienda (SOPTRAVI), tomo 3, *Instrucciones de Diseño* (diciembre de 1996): un automóvil, un bus y dos tractos con semirremolque, de cuatro y de cinco ejes. Una lámina da las cotas de cada uno y tres radios de su giro, sin decir dónde los mide: el de giro se lee en la rueda delantera exterior; el máximo, en la esquina delantera, y el mínimo, en el costado interior. Cada vehículo toma el menor de los ángulos que piden los dos primeros: el de la esquina en el automóvil y en el T3-S2, y el de la rueda en el bus y en el T2-S2. Con él, el costado interior del automóvil pasa 0,22 m por fuera del de su lámina, y el del bus, 0,17 m, porque esos tres radios no salen de un mismo ángulo. El T2-S2 barre más que la suya, que dibuja un tracto más corto que el que rotula. El manual no da las alturas: el automóvil mide 1,94 m, los del Toyota Prado de la serie 250 que se vende allá; el bus, 3,74 m, los de un autocar Irizar i6S, y los dos conjuntos, 4,12 m, los de los furgones corrientes de Norteamérica. Sus fuentes y lo que se derivó o supuso están en el mismo documento:

| Id | Vehículo | Clase |
|---|---|---|
| `hn-soptravi-automovil` | Automóvil Ap, 5,80 m | vehículo tipo Ap |
| `hn-soptravi-bus` | Bus B, 9,10 m | vehículo tipo B (Bus) |
| `hn-soptravi-semirremolque-t2-s2` | Tracto con semirremolque T2-S2, 16,00 m | vehículo tipo T2-S2 |
| `hn-soptravi-semirremolque-t3-s2` | Tracto con semirremolque T3-S2, 17,90 m | vehículo tipo T3-S2 |

Y tres vehículos de diseño de Croacia, los de la guía de rotondas de Hrvatske ceste (HC), la empresa que administra sus carreteras estatales (*Smjernice za projektiranje kružnih raskrižja na državnim cestama*, 2014, Dodatak D): un tracto con semirremolque, un camión con remolque de ejes centrales y un camión con un remolque cuyo eje delantero dirige la lanza. Los tres giran con la esquina delantera de la carrocería en el círculo de 12,50 m de radio que da la guía. El semirremolque gira sobre su último eje, porque solo así, con las demás cotas de su figura, barre los anchos que la guía tabula para él; la guía no lo dice, y es una deducción de esos anchos. Sobre el eje central, el que acota su figura, barrería 2,19 m menos en ese círculo, y su cola saldría 0,18 m más al empezar el giro. La guía no da el ancho ni el alto: se toman 2,60 m, los que piden esos anchos, y 4,00 m, los de los remolques que se venden en el país. La fricción lateral del reglamento croata de trazado depende también del peralte, y no se agrega. Sus fuentes y lo que se derivó o supuso están en el mismo documento:

| Id | Vehículo | Clase |
|---|---|---|
| `hr-hc-semirremolque` | Tracto con semirremolque, 16,50 m | Mjerodavno vozilo s poluprikolicom |
| `hr-hc-camion-remolque-ejes-centrales` | Camión con remolque de ejes centrales, 18,75 m | Vučno vozilo s poluprikolicom |
| `hr-hc-camion-remolque` | Camión con remolque, 18,75 m | vučno vozilo s prikolicom |

Y cinco vehículos de diseño de Armenia, los de sus normas de construcción de carreteras, del Comité de Desarrollo Urbano (*Avtomobilayin chanaparhner*, HHShN 32-01-2022, texto consolidado de 2025): un automóvil, un bus de tres ejes, un camión, un tracto con semirremolque y un camión con remolque. Sus tablas y sus dibujos dan las cotas y el radio mínimo de giro, el de la traza de la rueda delantera, y ahí pone cada vehículo la cara exterior de su rueda delantera exterior. El bus gira sobre el segundo de sus ejes, porque su figura dibuja el tercero direccional. El camión barre 0,32 m menos que su figura, y por dentro pasa hasta 0,34 m más lejos del centro: la planta de esa figura no sigue las cotas de la norma, que mandan. El camión con remolque barre 0,42 m más que la suya: la norma no acota su enganche, que va bajo la caja del camión, como en su vista lateral. La norma no da los altos: son los de vehículos reales, de las fichas de sus fabricantes, sin pasar los 4,00 m del máximo legal. Sus fuentes y lo que se derivó o supuso están en el mismo documento:

| Id | Vehículo | Clase |
|---|---|---|
| `am-hhshn-automovil` | Automóvil, 4,90 m | Մարդատար ավտոմեքենա |
| `am-hhshn-bus` | Bus de tres ejes, 15,00 m | Ավտոբուս |
| `am-hhshn-camion` | Camión, 12,00 m | Բեռնատար ավտոմեքենա |
| `am-hhshn-semirremolque` | Tracto con semirremolque, 16,50 m | Ավտոգնացք, բաղկացած թամբային քարշակից և կիսակցորդից |
| `am-hhshn-camion-remolque` | Camión con remolque, 19,80 m | Ավտոգնացք, բաղկացած բեռնատարից և կցորդից |

Y cuatro vehículos de diseño de Mozambique, los del *Manual de Dimensionamento Geométrico* de su Administração Nacional de Estradas (ANE, 2019): un 4×4, un camión, un bus y un tracto con semirremolque. La tabla da sus medidas y el radio de la rueda delantera exterior, y ahí la pone cada vehículo. Las filas del bus y del tracto con semirremolque no suman su largo: se completan con las cotas de sus figuras, y en la del segundo se lee también dónde va el pivote. El costado interior del bus pasa 0,30 m por fuera del radio que imprime su figura en un giro sostenido, y 0,35 m en el de 180°, como el del bus de Kenia, y el tracto con semirremolque barre menos que la suya, que gira más cerrado que la tabla: 0,28 m en el giro de 180° y 0,40 m en el de 150°. El 4×4 mide 2,33 m de alto, los del Toyota Land Cruiser 78 con su parrilla de techo, y no los 1,3 m que imprime la tabla. Quedan fuera los otros dos, el DV5 y el DV6, porque la tabla no dice cómo se reparte su batalla. Sus fuentes y lo que se derivó o supuso están en el mismo documento:

| Id | Vehículo | Clase |
|---|---|---|
| `mz-ane-utilitario` | Utilitario 4×4 DV1, 5,80 m | Utilitário 4x4 |
| `mz-ane-camion` | Camión DV2, 11,00 m | Camião simples |
| `mz-ane-bus` | Bus DV3, 12,10 m | autocarro simples |
| `mz-ane-semirremolque` | Tracto con semirremolque DV4, 15,00 m | camião + semi-reboque |

Y seis vehículos de diseño de Ucrania, los de su norma de intersecciones a nivel (ГБН В.2.3-37641918-555:2016, HBN V.2.3-555, reedición de 2022): un automóvil, un camión, dos buses y dos camiones con remolque. La norma da sus cotas, dos radios de giro y el ancho que barren con cada uno en cuatro giros. Define el radio en el borde interior del barrido, y ahí lo ponen el automóvil y el camión. Los otros cuatro lo ponen en el centro del eje delantero, porque con esa definición barrerían, en el giro mayor, de 1,0 a 2,5 m menos que lo que imprime su propia tabla. Con esas dos lecturas los anchos salen a 0,41 m o menos de los impresos, salvo uno que parece una errata. En 12 de los otros 47 el modelo barre menos que la tabla: hasta 0,34 m el camión, en el giro mayor, y hasta 0,32 m los buses, en uno de los intermedios. La norma no da los altos: 1,99 m el automóvil, 3,87 m el bus de dos ejes y 4,00 m los demás, el máximo legal. Tampoco trae una tabla de fricción lateral. Sus fuentes y lo que se derivó o supuso están en el mismo documento:

| Id | Vehículo | Clase |
|---|---|---|
| `ua-hbn-automovil` | Automóvil, 5,79 m | Легковий автомобіль |
| `ua-hbn-camion` | Camión, 9,15 m | Вантажний автомобіль |
| `ua-hbn-bus-2-ejes` | Bus de dos ejes, 13,00 m | Автобус міжміський, міський (односкладний) |
| `ua-hbn-bus-3-ejes` | Bus de tres ejes, 14,50 m | Автобус далекого прямування |
| `ua-hbn-camion-remolque-22` | Camión con remolque, 22,00 m | Автопоїзд середній (з напівпричепом) |
| `ua-hbn-camion-remolque-25` | Camión con remolque, 25,25 m | Автопоїзд важкий (з причепом) |

Y cinco vehículos de diseño de California, Estados Unidos, los del *Highway Design Manual* (HDM) de Caltrans, el departamento de transporte del estado (7.ª edición, capítulo 400, septiembre de 2023): dos tractos con semirremolque, un bus de 40 pies, otro de 45, que vale también para las casas rodantes, y un bus articulado de 60. El tracto con semirremolque STAA es el que el manual pide en la red nacional de camiones y en las demás rutas del estado. El CA Legal, más corto, es para donde no es factible usar el primero, y para las rotondas de las rutas donde no se admiten los STAA. El manual mide el radio de giro en la rueda delantera exterior donde empieza la curva, con el vehículo todavía recto, y ahí la pone cada uno; a tope, la rueda pasa de 0,12 a 0,34 m más adentro, como en las plantillas del manual, que el modelo repite a 3,5 cm o menos. Los dos tractos con semirremolque tienen otra plantilla, más abierta, para donde no tengan que detenerse antes de girar: para trazarla, fije en **Volante** un radio de 19,13 m en el STAA y de 16,99 m en el CA Legal. El manual da también el mayor ángulo entre las dos unidades, 70° en los tractos con semirremolque y 50° en el bus articulado. No da los altos: son los de vehículos que se venden o circulan en California. Sus fuentes y lo que se derivó o supuso están en el mismo documento:

| Id | Vehículo | Clase |
|---|---|---|
| `us-ca-hdm-semirremolque-staa` | Tracto con semirremolque STAA, 21,95 m | STAA Design Vehicle |
| `us-ca-hdm-semirremolque-legal` | Tracto con semirremolque CA Legal, 19,81 m | California Legal Design Vehicle |
| `us-ca-hdm-bus-12` | Bus, 12,19 m | 40-Foot Bus Design Vehicle |
| `us-ca-hdm-bus-14` | Bus o casa rodante, 13,72 m | 45-Foot Bus & Motorhome Design Vehicle |
| `us-ca-hdm-bus-articulado` | Bus articulado, 18,29 m | 60-Foot Articulated Bus Design Vehicle |

Y quince vehículos de diseño de Alberta, Canadá, los de la *Highway Geometric Design Guide* (HGDG) de Alberta Infrastructure (capítulo D, agosto de 1999): un automóvil, solo y con una casa rodante, un camión, tres buses, uno de ellos articulado, cuatro tractos con semirremolque, un tren doble B, dos dobles largos, un triple y un tracto maderero con dolly jeep y remolque de poste. La guía da el radio mínimo de la rueda delantera exterior, y ahí la pone cada vehículo a giro máximo. Para los pesados da también un radio medio, con el que proyecta las intersecciones, y para los conjuntos, uno máximo: la tabla de sus fuentes dice qué radio fijar en **Volante** para usarlos. Con esa rueda sobre la línea de sus plantillas, los modelos barren lo que ellas dibujan o algo más, salvo dos: el camión, cuya plantilla menor está dibujada más cerrada de lo que rotula, y el maderero, cuya plantilla junta varias configuraciones y arrastra hasta 3,58 m más: para él, use también la plantilla de la guía. El automóvil no toma los 1,30 m de alto impresos, sino los 1,99 m de una camioneta Toyota Tundra, porque la clase incluye esas camionetas. Quedan fuera el automóvil con remolque de bote y el doble recreativo, de los que la guía solo da el radio. Para la fricción lateral, elija **BC MoTI 2019 (Canadá)**: la guía trae los mismos valores. Sus fuentes y lo que se derivó o supuso están en el mismo documento:

| Id | Vehículo | Clase |
|---|---|---|
| `ca-ab-hgdg-automovil` | Automóvil P, 5,80 m | Passenger Car |
| `ca-ab-hgdg-automovil-casa-rodante` | Automóvil con remolque casa rodante Pt, 14,90 m | Travel Trailer |
| `ca-ab-hgdg-camion` | Camión de 2 ejes SU9, 9,10 m | Single Unit Truck |
| `ca-ab-hgdg-bus-urbano` | Bus urbano BUS, 12,10 m | City Bus |
| `ca-ab-hgdg-bus-articulado` | Bus articulado A-BUS, 18,40 m | Articulated Bus |
| `ca-ab-hgdg-bus-interurbano` | Bus interurbano I-BUS, 12,20 m | Intercity Bus |
| `ca-ab-hgdg-semirremolque-wb12` | Tracto con semirremolque WB-12, 15,20 m | Semi-Trailer Combination |
| `ca-ab-hgdg-semirremolque-wb15` | Tracto con semirremolque WB-15, 16,70 m | Semi-Trailer Combination |
| `ca-ab-hgdg-semirremolque-wb17` | Tracto con semirremolque WB-17, 19,50 m | Semi-Trailer Combination |
| `ca-ab-hgdg-semirremolque-wb21` | Tracto con semirremolque WB-21, 25,00 m | Semi-Trailer Comb. |
| `ca-ab-hgdg-bitren-wb23` | Bitrén WB-23, 25,00 m | Double Trailer Comb. |
| `ca-ab-hgdg-doble-wb28` | Doble Rocky Mountain WB-28, 31,00 m | Rocky Mountain Double |
| `ca-ab-hgdg-triple-wb33` | Triple semirremolque WB-33, 35,00 m | Triple Trailer Comb. |
| `ca-ab-hgdg-doble-wb36` | Doble Turnpike WB-36, 38,00 m | Turnpike Double |
| `ca-ab-hgdg-tracto-maderero` | Tracto maderero con dolly jeep y remolque de poste LOG, 30,50 m | Log Haul Truck |

Y cinco vehículos de diseño de Ontario, Canadá, los de su Ministry of Transportation (MTO): un bus interurbano, tres tractos con semirremolque y un doble de 40 m. Las medidas vienen del *MTO Design Supplement for TAC Geometric Design Guide* (noviembre de 2026) y de su guía de las combinaciones largas (*Long Combination Vehicles, Best Practices for Design*, septiembre de 2021). El manual de 1994 que el suplemento reemplazó completa lo que ellos no dan: las medidas del bus, el ancho de los tres tractos con semirremolque y el radio de dos. El bus, el WB-15 y el WB-17,5 ponen en su radio la rueda delantera exterior; el doble, el centro del eje delantero, y el WB-20,5 gira con el ángulo que da la guía, 29,2°. Los tres tractos con semirremolque barren por dentro de 0,26 a 0,56 m menos que las plantillas de giro de 1994, leídas a escala, porque rigen las cotas, los radios y el ángulo impresos. Los documentos no dan los altos: los furgones miden 4,12 m, los corrientes allá, los tractos, 4,10, y el bus, 3,72, los de un autocar de un piso. Los dos en vigor tampoco dan una tabla de fricción lateral: en la provincia, elija **BC MoTI 2019 (Canadá)**, que da los radios mínimos del suplemento, a 7 m o menos. Sus fuentes y lo que se derivó o supuso están en el mismo documento:

| Id | Vehículo | Clase |
|---|---|---|
| `ca-on-mto-bus` | Bus interurbano B-12, 12,20 m | Single Unit Inter-City Bus |
| `ca-on-mto-semirremolque-wb15` | Tracto con semirremolque WB-15, 16,80 m | WB-15 Tractor-Semitrailer |
| `ca-on-mto-semirremolque-wb175` | Tracto con semirremolque WB-17,5, 19,50 m | WB-17.5 Tractor-Semitrailer |
| `ca-on-mto-semirremolque-wb205` | Tracto con semirremolque WB-20,5, 22,30 m | WB-20.5 Tractor-Semitrailer |
| `ca-on-mto-doble-lcv` | Doble Turnpike LCV, 40,00 m | LCV A-TRAIN |

Y cinco vehículos de diseño de Tanzania, los del *Road Geometric Design Manual* (RGDM) de su Ministry of Works (edición de 2011): un automóvil, un camión, un bus, un camión con remolque y un tracto con semirremolque. Una tabla da la distancia entre ejes, los voladizos y el ancho, y otra, el radio mínimo de giro, que se pone en la rueda delantera exterior, donde miden el suyo las plantillas del manual. El camión con remolque no tiene radio propio: toma el de los vehículos articulados, entre los que el manual lo dibuja, y su enganche es un supuesto. Barre menos que su plantilla, que toma el camión y la lanza como una sola pieza rígida: de 0,63 a 1,52 m menos en un giro largo y, en uno de 90°, como el de un cruce, con un bordillo de 15 m de radio, 1,61 m menos en su punto más cerrado y 2,10 m al entrar en él. El radio del tracto con semirremolque es el de un giro corto, como el de un cruce: no lo sostiene en uno más largo, en que el semirremolque se cerraría hacia el centro. El manual solo da los altos que usa para la distancia de visibilidad, 1,3 y 2,6 m: el automóvil mide 2,12 m, los del Toyota Land Cruiser 78; el bus, 4,00 m, los de un autocar que se ofrece allá, y los demás, 4,30 m. Sus fuentes y lo que se derivó o supuso están en el mismo documento:

| Id | Vehículo | Clase |
|---|---|---|
| `tz-rgdm-automovil` | Automóvil, 4,80 m | Passenger car (P) |
| `tz-rgdm-camion` | Camión, 9,10 m | Single unit (SU) |
| `tz-rgdm-bus` | Bus, 12,30 m | Single unit bus (BUS) |
| `tz-rgdm-camion-remolque` | Camión con remolque, 19,20 m | Single unit + trailer (SU + T) |
| `tz-rgdm-semirremolque` | Tracto con semirremolque WB-15, 17,40 m | Semi-trailer (WB-15) |

Y cinco vehículos de diseño de Zambia, los del *Low Volume Roads Manual* de su Road Development Agency (RDA, volumen 2, noviembre de 2019), el manual de los caminos y las calles de poco tránsito: un automóvil, un 4×4, dos camiones y un bus. Las tablas dan sus medidas y el radio de la rueda delantera exterior, y ahí la pone cada vehículo, salvo el camión SU, el de las calles: su plantilla da también el radio del centro del eje delantero, con el que salen, a 3 cm, los otros tres del mismo giro. El costado interior del bus pasa 0,27 m por fuera del radio que imprime la tabla, y en el giro de 180°, 0,35 m. Las cotas del automóvil y del bus no suman su largo impreso, y se toma el mayor de los dos. El automóvil mide 1,95 m de alto, los del Toyota Land Cruiser 300, y el 4×4, 2,33 m, los del Land Cruiser 78 con su parrilla de techo, y no los 1,2 y 1,3 m que imprime la tabla. El 4×4 y el camión SU son casi el P y el SU-9 de AASHTO. Sus fuentes y lo que se derivó o supuso están en el mismo documento:

| Id | Vehículo | Clase |
|---|---|---|
| `zm-rda-automovil` | Automóvil DV1, 5,00 m | Passenger car |
| `zm-rda-utilitario` | Utilitario 4×4 DV2, 5,80 m | 4x4 Utility |
| `zm-rda-camion-11` | Camión DV3, 11,00 m | Single unit truck |
| `zm-rda-camion-9` | Camión SU, 9,10 m | Single unit truck (SU) |
| `zm-rda-bus` | Bus DV4, 12,30 m | Single unit bus |

Y cuatro vehículos de diseño de Nigeria, los del *Highway Manual* de su Federal Ministry of Works (parte 1, volumen I, *Geometric Design*, 2013): un automóvil, un camión, un bus y un tracto con semirremolque. Dos tablas dan sus medidas y su radio mínimo, cuyo arco recorre la rueda delantera exterior, y ahí la pone cada vehículo. El del tracto con semirremolque es el de un giro corto, como el de un cruce: no lo sostiene en uno más largo, en que el semirremolque se cerraría hacia el centro. El manual no trae plantillas de giro: el automóvil, el camión y el tracto con semirremolque se comparan con los anchos de calzada y con los radios de las esquinas que les da. Al bus no le da ninguno. Tampoco da el alto de los vehículos. El automóvil mide 1,99 m, los de un furgón; el bus, 3,95 m, los de un autocar que se vende allá, más que los 3,353 m del reglamento de tránsito; el camión, 4,10 m, y el tracto con semirremolque, 4,30 m, los de uno con un contenedor alto. Queda fuera el camión con remolque, porque el manual no le da radio ni dice dónde va su enganche. La fricción lateral del manual es la de AASHTO: use **AASHTO (EE. UU.)**. Sus fuentes y lo que se derivó o supuso están en el mismo documento:

| Id | Vehículo | Clase |
|---|---|---|
| `ng-fmw-automovil` | Automóvil, 4,80 m | Passenger car (P) |
| `ng-fmw-camion` | Camión, 9,10 m | Single Unit (SU) |
| `ng-fmw-bus` | Bus, 12,30 m | Single Unit Bus (BUS) |
| `ng-fmw-semirremolque` | Tracto con semirremolque WB-15, 17,00 m | Semi-Trailer (WB – 15) |

Y tres vehículos de diseño de Malaui, los del *Low Volume Roads Manual* (LVRM, volumen 2, 2020) de su Ministry of Transport and Public Works y su Roads Authority, el manual de los caminos y las calles de poco tránsito: un automóvil, un camión y un bus. Las tablas dan sus medidas y el radio de la rueda delantera exterior, y ahí la pone cada vehículo; en el automóvil y en el bus, donde dos tablas dan radios distintos, se toma el mayor. El costado interior del bus pasa 0,27 m por fuera del radio que el manual da a su rueda interior, y 0,35 m en un giro de 180°. La fila del automóvil suma 0,20 m menos que su largo: esa diferencia va en el voladizo delantero. El automóvil mide 2,12 m de alto, los del Toyota Land Cruiser 78 que se vende allá, y no los 1,2 m que imprime la tabla. Las plantillas de giro del manual son las de otros dos vehículos, el P y el SU de AASHTO: para ellos están `aashto-p` y `aashto-su-9`. Sus fuentes y lo que se derivó o supuso están en el mismo documento:

| Id | Vehículo | Clase |
|---|---|---|
| `mw-lvrm-automovil` | Automóvil DV1, 5,00 m | Passenger car |
| `mw-lvrm-camion` | Camión DV3, 9,10 m | Single unit truck |
| `mw-lvrm-bus` | Bus DV4, 12,30 m | Single unit bus |

Y cuatro vehículos de diseño de Laos, los del *Road Design Manual* (RDM) de su Ministry of Public Works and Transport (agosto de 2018): un camión o bus, un bus de tres ejes y dos tractos con semirremolque. La tabla da sus medidas, sus altos y el radio mínimo de giro, el de la rueda delantera exterior, y ahí la pone cada vehículo. En el giro de 180°, el camión y los dos conjuntos pasan a menos de 5 cm de los otros dos radios que imprimen sus láminas, el de la esquina delantera y el del costado interior, salvo el WB12, que barre por dentro 0,22 m más. El bus no tiene lámina de giro, y los 12,0 m que le da la tabla pueden ser una errata: el bus de AASHTO de sus mismas cotas gira en 13,73 m. Si lo son, el bus real necesita una curva más abierta que la del modelo. Los otros dos vehículos del manual, el P y el WB19, son de AASHTO y la biblioteca ya los tiene: el Automóvil P 5,79 m (AASHTO) y el Tracto con semirremolque WB-19 21,03 m (AASHTO). La fricción lateral del manual es también la de **AASHTO (EE. UU.)**. Sus fuentes y lo que se derivó o supuso están en el mismo documento:

| Id | Vehículo | Clase |
|---|---|---|
| `la-rdm-camion` | Camión o bus SU, 9,10 m | Single unit truck Or bus |
| `la-rdm-bus-3-ejes` | Bus de tres ejes B12, 12,20 m | Large bus (B12) |
| `la-rdm-semirremolque-wb12` | Tracto con semirremolque WB12, 15,20 m | Trailer truck combination (WB12) |
| `la-rdm-semirremolque-wb15` | Tracto con semirremolque WB15, 16,70 m | Trailer truck combination (WB15) |

Y once vehículos de diseño de Lituania, los de las recomendaciones de intersecciones de su administración de carreteras (*Automobilių kelių sankryžos*, R 36-01, 2001, con cambios hasta 2015): un automóvil, un furgón, un camión, dos camiones recolectores, un camión con remolque, un tracto con semirremolque, un bus de turismo, un bus de dos pisos, un bus urbano y un bus articulado. Sus tablas dan las medidas y el radio exterior de giro, del que se toma el mayor donde difieren, y cada vehículo pone en él la esquina delantera de la carrocería, donde lo dibujan las plantillas. Siete tienen plantilla, y barren más que lo dibujado. Los otros cuatro se leen igual, sin plantilla que lo muestre, y dos de ellos giran muy cerrado: el bus de dos pisos, a 57,6°, y el tracto con semirremolque, a 51,3°. El radio de este último es el de un giro corto, como el de un cruce: no lo sostiene en uno más largo, en que el semirremolque se cerraría hacia el centro. El automóvil, el furgón, los dos recolectores, el bus de turismo y los dos buses de línea toman un alto mayor que el impreso, que es el de un automóvil o un autocar bajos, el de una cabina sin su caja o el de un bus sin equipos sobre el techo. Las recomendaciones no traen una tabla de fricción lateral. Sus fuentes y lo que se derivó o supuso están en el mismo documento:

| Id | Vehículo | Clase |
|---|---|---|
| `lt-r3601-automovil` | Automóvil, 4,70 m | Lengvasis automobilis |
| `lt-r3601-furgon` | Furgón, 6,00 m | Krovininiai automobiliai: tiekimo |
| `lt-r3601-camion-3-ejes` | Camión de 3 ejes, 9,50 m | Krovininiai automobiliai: sunkieji (25 t, triašiai) |
| `lt-r3601-recolector-2-ejes` | Camión recolector de 2 ejes, 7,64 m | Šiukšliavežiai: dviašiai |
| `lt-r3601-recolector-3-ejes` | Camión recolector de 3 ejes, 9,45 m | Šiukšliavežiai: triašiai |
| `lt-r3601-camion-remolque` | Camión con remolque, 18,00 m | Transporto priemonių junginys |
| `lt-r3601-semirremolque` | Tracto con semirremolque, 15,39 m | Vilkikas su puspriekabe |
| `lt-r3601-bus-turismo` | Bus de turismo, 12,00 m | Autobusai: turistinis |
| `lt-r3601-bus-2-pisos` | Bus de dos pisos, 12,00 m | Autobusai: dviaukštis |
| `lt-r3601-bus-urbano` | Bus urbano, 11,48 m | Autobusai: standartinis linijos |
| `lt-r3601-bus-articulado` | Bus articulado, 17,40 m | Autobusai: standartinis, dvigubas, su šarnyrine jungtimi |

Y cuatro vehículos de diseño de Etiopía, todos los del *Geometric Design Manual – 2013* de su Ethiopian Roads Authority (ERA): un 4×4, un camión, un bus y un tracto con semirremolque. La tabla da sus medidas y el radio de la rueda delantera exterior, y ahí la pone cada vehículo. La fila del tracto con semirremolque no suma su largo: se toman las cotas de su figura, en la que se lee también dónde va el pivote. El costado interior del bus pasa 0,30 m por fuera del radio que imprime su figura en un giro sostenido, y 0,35 m en el de 180°, como el del bus de Kenia. A giro máximo, el tracto con semirremolque barre menos que lo que dibuja la suya, que gira más cerrado que la tabla: 0,28 m menos en el giro de 180° y hasta 0,40 en el de 150°. El 4×4 mide 2,33 m de alto, los del Toyota Land Cruiser 78 con su parrilla de techo, y no los 1,3 m que imprime la tabla. El 4×4 y el bus son casi el P y el CITY-BUS de AASHTO. Sus fuentes y lo que se derivó o supuso están en el mismo documento:

| Id | Vehículo | Clase |
|---|---|---|
| `et-era-utilitario` | Utilitario 4×4 DV1, 5,80 m | 4x4 Utility |
| `et-era-camion` | Camión DV2, 11,00 m | Single unit truck |
| `et-era-bus` | Bus DV3, 12,10 m | Single unit bus |
| `et-era-semirremolque` | Tracto con semirremolque DV4, 15,00 m | Truck + semi-trailer |

Y seis vehículos de diseño de Uganda, los del manual de vías urbanas de su Ministry of Works and Transport (*Road Design Manual*, volumen VI: *Urban Roads*, URDM, julio de 2023): un 4×4, un camión, un bus, dos tractos con semirremolque y el automóvil de sus planos de estacionamientos. La tabla da las medidas y el radio de giro de los cinco primeros, sin decir dónde mide el radio: cada vehículo pone ahí la rueda delantera exterior, como en los manuales de Kenia, de Etiopía y de Brasil, que dan los mismos radios a vehículos iguales. Tampoco dice cuántos ejes llevan atrás los dos tractos con semirremolque: se toma uno en cada unidad, con el que barren más que con pares de ejes. En el giro de 180°, el costado interior de cuatro de ellos pasa por fuera del radio que imprime la norma, 0,17 m en el 4×4 y en el camión, 0,39 en el bus y 0,22 en el automóvil: sus radios no salen de un mismo ángulo. El bus gira con los 12,8 m de su fila, y no con los 13,1 que otra tabla del manual copia de una guía sudafricana. El tracto con semirremolque de 21,00 m no sostiene el círculo de su radio, que es el de un giro corto: en uno más largo, el semirremolque se cerraría hacia el centro. El 4×4 mide 2,33 m de alto, los del Toyota Land Cruiser 78 con su parrilla de techo, y no los 1,3 m que imprime la tabla. La tabla de fricción lateral del manual no se agrega, porque contradice sus propios radios mínimos. Sus fuentes y lo que se derivó o supuso están en el mismo documento:

| Id | Vehículo | Clase |
|---|---|---|
| `ug-urdm-utilitario` | Utilitario 4×4 DV-1, 5,80 m | 4X4 Passenger car |
| `ug-urdm-camion` | Camión DV-2, 9,10 m | Single unit truck |
| `ug-urdm-bus` | Bus DV-3, 12,10 m | Single unit bus |
| `ug-urdm-semirremolque-17` | Tracto con semirremolque DV-4, 16,70 m | Semitrailer combination large |
| `ug-urdm-semirremolque-21` | Tracto con semirremolque DV-5, 21,00 m | Interstate Semitrailer |
| `ug-urdm-automovil` | Automóvil, 4,80 m | DESIGN VEHICLE |

Y tres vehículos de diseño de Sierra Leona, los del *Manual for Low Volume Roads* de su Sierra Leone Roads Authority (SLRA, parte A, 2019), el manual de los caminos de poco tránsito: un bus, un camión y un tracto con semirremolque. La tabla da sus medidas y el radio mínimo de giro, sin decir dónde lo mide: cada vehículo pone ahí la rueda delantera exterior, como en los manuales de Etiopía, de donde viene la tabla. Los tres son los de ese país, salvo que el tracto con semirremolque mide 15,20 m, como imprime su tabla, con la cola 0,20 m más larga. Esa fila no suma su largo y da una sola batalla: el reparto y el pivote salen de esos manuales. Dos de sus buses no se pueden cruzar en una curva del radio mínimo de su camino, 30 m, ni con el sobreancho que pide el manual. El cuarto vehículo de la tabla, el automóvil, es el P de AASHTO, que la biblioteca ya tiene: el Automóvil P 5,79 m (AASHTO). El manual no da una fricción lateral; con la tabla **RGDM 2011 (Tanzania)** salen sus radios mínimos. Sus fuentes y lo que se derivó o supuso están en el mismo documento:

| Id | Vehículo | Clase |
|---|---|---|
| `sl-slra-bus` | Bus, 12,10 m | Single unit bus |
| `sl-slra-camion` | Camión, 11,00 m | Single unit truck |
| `sl-slra-semirremolque` | Tracto con semirremolque, 15,20 m | Truck and semi - trailer |

Y dos vehículos de diseño de Liberia, un bus y un camión, de los cuatro del *Manual for Low Volume Roads* de su Ministry of Public Works (MPW, parte A, 2019), el manual de los caminos con menos de 300 vehículos al día. Su tabla da las medidas y el radio mínimo de giro, sin decir dónde mide el radio. Cada vehículo pone ahí la rueda delantera exterior, como los de AASHTO: tres de los cuatro son de esa norma, con las cifras redondeadas al decímetro. Dos de ellos, el P y el WB-12, no se repiten: use `aashto-p` y `aashto-wb-12`. El tercero es el bus, que tiene la planta del bus escolar S-BUS-12 y la forma, los colores y el alto de los Tata de la red nacional de Liberia: 3,57 m, y no los 3,2 que imprime la tabla. El manual no imprime una fricción lateral, pero los radios mínimos de sus caminos pavimentados son los que da la tabla **AASHTO (EE. UU.)**. Sus fuentes y lo que se derivó o supuso están en el mismo documento:

| Id | Vehículo | Clase |
|---|---|---|
| `lr-mpw-bus` | Bus, 12,20 m | Single unit bus |
| `lr-mpw-camion` | Camión, 11,00 m | Single unit truck (11 m long) |

Y cuatro vehículos de diseño de Sudán del Sur, los del *South Sudan Low Volume Roads Design Manual* (volumen 1, 2013) de su Ministry of Roads and Bridges (MRB), el manual de los caminos con menos de 300 vehículos al día: un 4×4, un camión, un bus y un tracto con semirremolque. Son los de Etiopía, de cuyo manual viene su tabla, con los mismos ángulos y 0,20 m más de cola en el semirremolque. La tabla no dice dónde se mide el radio de giro: se lee en la rueda delantera exterior, como en los de Etiopía. La fila del tracto con semirremolque suma 1,0 m más que su largo: se toma el largo impreso, 15,20 m, y su cola queda 1,0 m más corta detrás del último eje. El bus mide los 12,10 m de su fila, y no los 12,8 que le da el texto de los apartaderos, que son su radio de giro. El 4×4 mide 2,33 m de alto, los del Toyota Land Cruiser 78 con su parrilla de techo, y no los 1,3 m que imprime la tabla. El manual no dibuja los giros de estos vehículos: además de su tabla, se los compara con el sobreancho de sus curvas y con la curva más cerrada de cada clase de camino. Sus fuentes y lo que se derivó o supuso están en el mismo documento:

| Id | Vehículo | Clase |
|---|---|---|
| `ss-mrb-utilitario` | Utilitario 4×4 DV1, 5,80 m | 4x4 Utility |
| `ss-mrb-camion` | Camión DV2, 11,00 m | Single unit truck |
| `ss-mrb-bus` | Bus DV3, 12,10 m | Single Unit bus |
| `ss-mrb-semirremolque` | Tracto con semirremolque DV4, 15,20 m | Truck and Semi-trailer |

La biblioteca incluye también [21 perfiles comerciales con fichas técnicas](fuentes-vehiculos-comerciales.md), agrupados por tipo: automóviles, sedán, SUV, pickups, furgones, camiones, tractocamiones y buses. Cada ficha identifica el mercado de la variante, la medida del neumático y el giro publicado.

Entre los buses están diez buses urbanos homologados en la UE, con las fichas de sus fabricantes: las internacionales de Irizar, Daimler Buses y Volvo Buses, y las francesas de IVECO France y Bluebus. El anillo legal de la UE (12,50 m de radio exterior y 5,30 m de radio interior) limita el lado seguro de sus lecturas: los dos de Irizar, cuyo único diámetro de giro no dice qué traza, giran con el punto más exterior del frente sobre los 12,50 m. El Volvo no lo necesita: gira con el punto más exterior de su frente redondeado sobre el radio de su esquina, que publica su hoja y que resulta ser también de 12,50 m. Sus fuentes, lo que se midió en los dibujos de los fabricantes y lo que se supuso están en [`docs/fuentes-buses-ue.md`](fuentes-buses-ue.md):

| Id | Vehículo | Clase |
|---|---|---|
| `ficha-bus-irizar-ie-bus-12` | Irizar ie bus 12 m | Bus |
| `ficha-bus-irizar-ie-tram-18` | Irizar ie tram 18 m, articulado | Bus articulado |
| `ficha-bus-mercedes-benz-ecitaro` | Mercedes-Benz eCitaro (12 m) | Bus |
| `ficha-bus-mercedes-benz-ecitaro-g` | Mercedes-Benz eCitaro G (18 m), articulado | Bus articulado |
| `ficha-bus-iveco-urbanway-12-gnc` | IVECO Urbanway 12 m GNC | Bus |
| `ficha-bus-iveco-urbanway-18-gnc` | IVECO Urbanway 18 m GNC, articulado | Bus articulado |
| `ficha-bus-heuliez-gx-337-elec` | Heuliez GX 337 ELEC (12 m) | Bus |
| `ficha-bus-heuliez-gx-437-elec` | Heuliez GX 437 ELEC (18 m), articulado | Bus articulado |
| `ficha-bus-bluebus-12` | Bluebus 12 m | Bus |
| `ficha-bus-volvo-7900-electric-articulated-18` | Volvo 7900 Electric Articulated de 18,0 m, articulado | Bus articulado |

Les siguen los primeros buses urbanos del Reino Unido, con las fichas británicas de sus fabricantes: tres Alexander Dennis de dos pisos, dos Enviro200 de un piso y el Mercedes-Benz Citaro K. Un bus homologado en Gran Bretaña cumple el mismo anillo de 12,50 y 5,30 m (Construction and Use Regulations 1986, reg. 13, y la versión británica del Reglamento (UE) n.º 1230/2012), que limita igual el lado seguro. El radio de Alexander Dennis no dice dónde se mide: por decisión del mantenedor, se lee en la carrocería, en los modelos diésel y en los eléctricos, como indican los topes de eje que ADL publica y el «swept turning circle» de su Enviro500, y lo traza su frente redondeado, medido en la planta de sus fichas. Y dos buses de Londres de Wrightbus, el StreetDeck y el New Routemaster, cuyo fabricante no publica el giro: por excepción, su círculo sale de la tabla de buses de Londres de TfL, leído en la carrocería: leído en la rueda, el New Routemaster saldría del anillo. El giro del StreetDeck, además, no pasa del tope de su eje delantero, el ZF RL 82 EC, que Daimler publica en su ficha del Citaro, tomado como su ángulo equivalente (49,317°), por decisión del mantenedor (2-12-2026), como el de todo bus cuya ficha nombra ese eje; la tabla de TfL da menos. Sus fuentes y lo que se supuso están en [`docs/fuentes-buses-reino-unido.md`](fuentes-buses-reino-unido.md):

| Id | Vehículo | Clase |
|---|---|---|
| `ficha-bus-alexander-dennis-enviro400ev-londres` | Alexander Dennis Enviro400EV de Londres, de dos pisos (10,5 m) | Bus |
| `ficha-bus-alexander-dennis-enviro400ev` | Alexander Dennis Enviro400EV, de dos pisos (11,1 m) | Bus |
| `ficha-bus-alexander-dennis-enviro400-115` | Alexander Dennis Enviro400, de dos pisos (11,5 m) | Bus |
| `ficha-bus-alexander-dennis-enviro200-108` | Alexander Dennis Enviro200 (10,8 m) | Bus |
| `ficha-bus-alexander-dennis-enviro200-89` | Alexander Dennis Enviro200 (8,9 m) | Bus |
| `ficha-bus-mercedes-benz-citaro-k` | Mercedes-Benz Citaro K (10,6 m) | Bus |
| `ficha-bus-wrightbus-streetdeck-106` | Wrightbus StreetDeck Ultroliner de Londres, de dos pisos (10,6 m) | Bus |
| `ficha-bus-wrightbus-new-routemaster` | Wrightbus New Routemaster de Londres, de dos pisos (11,2 m), con tres puertas y dos escaleras | Bus |

Y los primeros de Italia, los Menarini Citymood, homologados en la UE: tres con sus fichas italianas y el articulado de 18 m con la de Karsan, que fabricó el Citymood con licencia y cuyas fichas cuentan como del fabricante por decisión del mantenedor (2-12-2026). Menarini solo da el diámetro de giro entre paredes, el que barre la carrocería, y Karsan da además el radio entre bordillos del Citymood 12. También por decisión del mantenedor (2-12-2026), su giro no pasa del tope de su eje delantero, el ZF RL 82 EC, que Daimler publica en su ficha del Citaro, tomado como su ángulo equivalente (49,317°): limita el del Citymood 10; el del 12 lo da el radio entre bordillos de Karsan, el del 12e su diámetro entre paredes y el del 18, cuyo radio no dice dónde se mide, el anillo legal. Sus fuentes están en [`docs/fuentes-buses-italia.md`](fuentes-buses-italia.md):

| Id | Vehículo | Clase |
|---|---|---|
| `ficha-bus-menarini-citymood-10` | Menarini Citymood 10 (10,6 m) | Bus |
| `ficha-bus-menarini-citymood-12` | Menarini Citymood 12 (12,1 m) | Bus |
| `ficha-bus-menarini-citymood-12e` | Menarini Citymood 12e, eléctrico (12,1 m) | Bus |
| `ficha-bus-menarini-citymood-18` | Menarini Citymood 18 (18,05 m), articulado | Bus articulado |

Están también siete buses urbanos japoneses, con los documentos de Isuzu, Mitsubishi Fuso y Toyota. Su radio mínimo de giro es el declarado en la homologación de tipo japonesa, medido en el centro de la huella del neumático delantero exterior y redondeado hacia arriba a la décima de metro: la lectura que la biblioteca da por defecto, y la que gira más abierto. Llevan las puertas a la izquierda, porque en Japón se circula por la izquierda. Sus fuentes y lo que se derivó están en [`docs/fuentes-buses-japon.md`](fuentes-buses-japon.md):

| Id | Vehículo | Clase |
|---|---|---|
| `ficha-bus-isuzu-erga-lv290n5` | Isuzu Erga 2WG-LV290N5, batalla 5,3 m | Bus |
| `ficha-bus-isuzu-erga-lv290q5` | Isuzu Erga 2WG-LV290Q5, batalla 6,0 m | Bus |
| `ficha-bus-isuzu-erga-mio-lr290j6` | Isuzu Erga Mio 2WG-LR290J6 (9 m) | Bus |
| `ficha-bus-isuzu-erga-ev-lv828l1` | Isuzu Erga EV ZAC-LV828L1, eléctrico | Bus |
| `ficha-bus-toyota-sora-yv828la` | Toyota SORA ZBC-YV828LA, de pila de combustible | Bus |
| `ficha-bus-fuso-aero-star-mp38fkfw` | Mitsubishi Fuso Aero Star 2PG-MP38FKFW, batalla 4,995 m | Bus |
| `ficha-bus-fuso-aero-star-mp38fmfw` | Mitsubishi Fuso Aero Star 2PG-MP38FMFW, batalla 5,55 m | Bus |

Y los primeros de México: el Volvo Access Euro 6 y el Volvo Procity Euro 6, con las fichas de Volvo Buses México, y el Irizar ie tram 12 m del IE-TRAM de Mérida, con la ficha internacional de Irizar e-mobility. Volvo da el radio de la llanta delantera, sin decir en qué punto de ella se mide, y el de la defensa: el de la llanta, leído en el centro de la huella, da el ángulo menor y manda. El diámetro del ie tram se lee también en el centro de la huella: el bus está homologado en la UE, pero el anillo legal no limita su giro, porque el arco de su frente redondeado, medido en el plano de butacas de su ficha, queda dentro de los 12,50 m. Llevan las puertas a la derecha, porque en México se circula por la derecha. Sus fuentes y lo que se supuso están en [`docs/fuentes-buses-mexico.md`](fuentes-buses-mexico.md):

| Id | Vehículo | Clase |
|---|---|---|
| `ficha-bus-volvo-access-euro-6` | Volvo Access Euro 6 (12,5 m) | Bus |
| `ficha-bus-volvo-procity-euro-6` | Volvo Procity Euro 6 (11,4 m) | Bus |
| `ficha-bus-irizar-ie-tram-12` | Irizar ie tram 12 m, eléctrico | Bus |

Y los primeros de Brasil, tres buses eléctricos de Eletra con carrocería Caio e-Millennium, con las fichas en línea de Eletra: el e-Bus Básico Piso Baixo, de entrada baja, el Básico Piso Alto y el Escolar. Eletra no publica su giro: lo dan las hojas «Dados Básicos» de Mercedes-Benz do Brasil de los chasis sobre los que se construyen, el O500 U, el O500 M y el OF 1721L, cuyos ejes, batalla y neumáticos conservan. Cada hoja da dos círculos, entre bordillos («Entre guias») y entre paredes: el de entre bordillos, que no dice en qué punto del neumático se mide, leído en el centro de la huella de la rueda delantera exterior, da el ángulo menor y manda. Llevan las puertas a la derecha, porque en Brasil se circula por la derecha, y el Básico Piso Alto, además, dos a la izquierda, a la altura del piso. Sus fuentes y lo que se supuso están en [`docs/fuentes-buses-brasil.md`](fuentes-buses-brasil.md):

| Id | Vehículo | Clase |
|---|---|---|
| `ficha-bus-eletra-basico-piso-baixo` | Eletra e-Bus Básico Piso Baixo, eléctrico, de entrada baja (12,15 m) | Bus |
| `ficha-bus-eletra-basico-piso-alto` | Eletra e-Bus Básico Piso Alto, eléctrico, con puertas a los dos lados (12,0 m) | Bus |
| `ficha-bus-eletra-escolar` | Eletra e-Bus Escolar, eléctrico (11,4 m) | Bus |

Las fuentes de los vehículos de maquinaria, motocicletas y equipos municipales están en las [fichas de dimensiones, neumáticos y giro](fichas-maquinaria/README.md), y las de los vehículos de emergencia y servicios urbanos, ciclos, logística pesada y portuaria, movimiento de tierras y minería, en sus [fichas técnicas](fichas-flota-integral/README.md).

Los vehículos que falten se pueden agregar como vehículo propio (`STLN CUSTOM`, o un archivo TOML en la carpeta del usuario, que admite varias unidades).

Las fuentes de cada medida, su calidad (por ejemplo «variante de otro mercado») y los límites legales están en [`docs/fuentes-buses-red.md`](fuentes-buses-red.md). Lo que no se encontró dice «no encontrado». Lo que la biblioteca deriva de las medidas publicadas o supone (la vía cuando la ficha no la da, el ancho de neumático, el ángulo de dirección calculado del radio publicado) va marcado como derivado o supuesto, con su regla, en el archivo de cada vehículo.

### Vehículos propios

`STLN CUSTOM` guarda cada vehículo como `<id>.toml` en la carpeta de vehículos del usuario (`library::user_dir()`):

- Windows: `%LOCALAPPDATA%\steerline-ocs\vehicles`
- Linux y macOS: `~/.local/share/steerline-ocs/vehicles`

Esos archivos aparecen junto a los de la biblioteca en `STLN LIBRARY`. Un archivo con un dato faltante o incoherente (por ejemplo, voladizos que no suman el largo) se rechaza con el nombre del archivo y del campo; los demás siguen funcionando.

## Desarrollo

```
cargo test --workspace
cargo test --release --workspace -- --ignored
cargo clippy --workspace --all-targets --locked
```

El espacio de trabajo tiene dos crates: `steerline_engine` (solo `std`, `serde`, `toml` e `i_overlay`, que une los contornos en la huella: vehículos, biblioteca, recorrido, cinemática y huella, sin saber nada de OCS) y `steerline_plugin` (cinta, comandos, conducción interactiva, dibujo y guardado en el DWG).

Para cada versión se generan los avisos de licencias de terceros con `python tools/avisos_terceros.py --source-tag <etiqueta>` (`python3` en Linux y macOS). Escribe `target/THIRD-PARTY-NOTICES.md`, a partir de las dependencias que enlaza el complemento compilado en Windows, Linux y macOS, en cualquier arquitectura (sin las macros procedimentales, que solo intervienen al compilar), y copia a su lado `THIRD-PARTY-NOTICES-rust-std.html`, el aviso de la biblioteca estándar de Rust. El script falla si a algún crate le falta el texto de licencia, si falta ese aviso o si falta algún crate que enlace la biblioteca de una de las seis plataformas de OCS. Esos archivos no se guardan en el repositorio: el paquete de la versión lleva las bibliotecas compiladas, `plugin.toml`, `LICENSE`, `THIRD-PARTY-NOTICES.md` y `THIRD-PARTY-NOTICES-rust-std.html`. La cabecera de los avisos nombra el repositorio y la etiqueta de la versión donde está el código fuente correspondiente; `--source-tag` la rellena.

Una versión se publica al subir su etiqueta, `v` y la versión de `plugin.toml` (por ejemplo `v1.0.0`): `.github/workflows/release.yml` prueba y compila una biblioteca para cada sistema (Windows, Linux y macOS) y arquitectura (x86_64 y aarch64), cada una en su sistema, genera los avisos y publica ese paquete con las notas de `docs/releases/<etiqueta>.md`, sin las que no empieza. Cada biblioteca lleva el nombre que busca el administrador de complementos de OCS, `cl.steerline-<sistema>-<arquitectura>.<extensión>`: por ejemplo, `cl.steerline-windows-x86_64.dll`, `cl.steerline-linux-aarch64.so` o `cl.steerline-macos-aarch64.dylib`. La de macOS Intel se compila en un Mac con Apple silicon y corre sus pruebas con Rosetta.

## Licencia

GPL-3.0-only, como `ocs_plugin_api`. Ver [`LICENSE`](../LICENSE).
