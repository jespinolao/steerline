<p align="center">
  <a href="../../README.md">English</a> ·
  <a href="README.es.md">Español</a> ·
  <a href="README.fr.md">Français</a> ·
  <a href="README.de.md">Deutsch</a> ·
  <a href="README.it.md">Italiano</a> ·
  <a href="README.zh-CN.md">简体中文</a> ·
  <a href="README.ja.md">日本語</a> ·
  <a href="README.ko.md">한국어</a> ·
  <a href="README.pt-BR.md">Português (Brasil)</a> ·
  <a href="README.pl.md">Polski</a> ·
  <a href="README.fi.md">Suomi</a>
</p>

<h1 align="center">Steerline</h1>

<p align="center">
  Análisis de trayectorias de giro de vehículos para Open CAD Studio.
</p>

<p align="center">
  <picture>
    <source media="(prefers-reduced-motion: reduce)" srcset="img/barrido-2d.png">
    <img src="img/barrido-2d.gif" alt="Un bus urbano de 12 m gira a la izquierda en un cruce en T sobre un plano de calles. Steerline dibuja su huella, las trazas de sus ruedas y su silueta al inicio y en cada clic." width="100%">
  </picture>
</p>

## Descripción general

Steerline es un complemento nativo de [Open CAD Studio](https://www.opencadstudio.com) (OCS) que muestra cómo se mueve un vehículo por un dibujo. Conduzca un bus, un camión o una máquina sobre el plano con unos pocos clics, y Steerline dibuja el área que barre su carrocería, las trazas de sus ruedas y su silueta, calculadas con las medidas reales del vehículo. Está hecho para quienes diseñan y necesitan comprobar si buses, camiones y maquinaria caben en calles, cruces, rampas y patios.

## Características destacadas

- **Más de 250 vehículos**: vehículos de diseño de normas publicadas (AASHTO, REDEVU, DG-2018, la Norma 3.1-IC española, el 道路構造令 japonés (Kozorei), el 도로구조규칙 coreano (Gujo Gyuchik), la JTG D20 china, el manual de proyecto geométrico de la SCT mexicana, el manual de travesías urbanas del DNIT brasileño, la guía de vehículos de diseño de Austroads, de Australia, las curvas de giro de la RTS 18 neozelandesa, la VGU sueca, la guía de intersecciones de Väylävirasto, de Finlandia, la WR-D-31-1 polaca, la N100 noruega, la 公路路線設計規範 de Taiwán (MOTC), las Vejregler danesas, el suplemento de Columbia Británica a la guía canadiense de la TAC (BC MoTI), el TPDM de Hong Kong y el RDM 1.3 de Kenia) y vehículos comerciales, buses, camiones y maquinaria con los datos del fabricante, además de sus **vehículos propios**.
- **Cada medida tiene su fuente**: cada valor dice de qué documento viene.
- **Remolques y vehículos articulados**: tractos con semirremolque, dobles semirremolques y buses articulados, con las posturas que pasan el límite de articulación en rojo.
- **Dirección trasera y articulación central**: dirección trasera en contrafase, dirección solo trasera (grúas horquilla, portacontenedores), cargadores y camiones articulados al centro, motoniveladoras que giran sus ruedas delanteras y doblan el bastidor, y giro por deslizamiento.
- **Modos de conducción**: libre, arco de radio fijo y recto, hacia adelante o en marcha atrás, además de plantillas de giro y giros en esquina.
- **Simulación y perfil de velocidad**: simule una trayectoria con una velocidad, un tiempo de tope a tope del volante, peralte y fricción lateral, y dibuje la velocidad de operación a lo largo de ella. La fricción lateral sale de una tabla que se elige en cada dibujo, basada en el Manual de Carreteras del MOP (Chile), en A Policy on Geometric Design of Highways and Streets de AASHTO, 2018 (EE. UU.), en la Norma 3.1-IC (España), en el DM 5 novembre 2001 (Italia), en los comentarios del 道路構造令 (Kozorei, Japón) y del 도로구조규칙 (Gujo Gyuchik, Corea), en la CJJ 37-2012 (China), en la NOM-004-SEDATU-2023 y en el Manual de Proyecto Geométrico de Carreteras de la SCT, 2018 (México), en el Manual de Carreteras: Diseño Geométrico DG-2018 del MTC (Perú), en el Manual de projeto geométrico de rodovias rurais del DNER, 1999 (Brasil), en el Main Roads Supplement to the Austroads Guide to Road Design – Part 3: Geometric Design, 2026 (Australia Occidental), en la Guide to Road Design Part 3: Geometric Design de Austroads, 2026 (Australia), en la VGU de Trafikverket, 2024 (Suecia), en Tien suuntauksen suunnittelu de Liikennevirasto, 2013 (Finlandia), en la directriz de calles WR-D-24-2, 2026 (Polonia), en Premisser for geometrisk utforming av veger (N-V120) de Statens vegvesen, 2022 (Noruega), en la 公路路線設計規範 del MOTC, 2026 (Taiwán), en las Vejregler de Vejdirektoratet, 2023 (Dinamarca), en el BC Supplement to TAC Geometric Design Guide, 2019 (Columbia Británica, Canadá), en el Road Design Manual RDM 1.3, 2025 (Kenia) o, derivada de sus radios mínimos, en el Sétra 2006 (Francia).
- **Planta, vista lateral y 3D**: una ficha del vehículo con su planta, su vista lateral y sus cotas, y modelos 3D a lo largo de la trayectoria.
- **Unidades por dibujo**: según el dibujo o elegidas para él entre las unidades que ofrece OCS (milímetros, centímetros, metros, kilómetros, pulgadas, pies, millas y yardas).

<p align="center">
  <picture>
    <source media="(prefers-reduced-motion: reduce)" srcset="img/barrido-3d.png">
    <img src="img/barrido-3d.gif" alt="El mismo giro en 3D: el modelo del bus recorre la calle y deja su huella sobre la calzada, y sobre la vereda en el lado interior de la esquina." width="100%">
  </picture>
</p>

## Cómo funciona

1. Elija un vehículo con **Biblioteca**, en la pestaña **Steerline** de la cinta.
2. Haga clic en su recorrido sobre el plano: el punto inicial, la dirección y luego cada punto siguiente. En el modo libre, el vehículo puede detenerse en cada clic y girar el volante, y va con el volante fijo hasta el siguiente; el camino arrastrado con el cursor se sigue tal como se dibujó. Ctrl+Z deshace el último clic, y el botón **Marcha atrás** cambia entre marcha adelante y atrás.
3. Steerline dibuja la huella, las trazas de las ruedas y las siluetas del vehículo como entidades comunes de OCS, en capas propias.
4. Edite los puntos, reproduzca la trayectoria a una velocidad o mírela en 3D. La trayectoria se guarda en el dibujo.

La guía de uso completa está en [docs/guia.md](../guia.md) (español) y en [docs/guide.md](../guide.md) (inglés).

## Instalación

Steerline necesita **OCS 2026.52** (API de complementos 81) en Windows, Linux o macOS, en x86_64 o ARM. Cada cambio se prueba en Windows, Linux y macOS. Cada versión compila una biblioteca para cada sistema y arquitectura, y prueba cada una antes de publicarla. En OCS mismo se ha usado en Windows x86_64 y en Linux; macOS aún no se ha probado.

1. En OCS, abra el administrador de complementos: **Complementos** en la página de inicio, o el comando `PLUGINS`.
2. En **Añadir desde GitHub**, pegue `https://github.com/jespinolao/steerline` y elija **Añadir repositorio**.
3. Elija **Instalar** en Steerline.
4. Reinicie OCS. Steerline aparece como una pestaña propia de la cinta.

## Idiomas

Steerline habla el idioma elegido en OCS: español, inglés, francés, alemán, italiano, chino simplificado, japonés, coreano, portugués de Brasil, polaco o finlandés. Cualquier portugués, también el de Portugal, muestra el de Brasil; cualquier otro idioma, también el chino tradicional, muestra inglés. En chino, japonés y coreano, los textos que Steerline dibuja (la ficha del vehículo, el perfil de velocidad y los rótulos de las plantillas) van en inglés, porque las fuentes del dibujo pueden no tener sus caracteres; los nombres que da a sus propios vehículos se dibujan como los escribió. Un cambio de idioma llega a Steerline sin reiniciar OCS: desde OCS 2026.49 (PR #3852 de OCS), OCS reinicia sus complementos con el idioma nuevo. La guía de uso está en español, [docs/guia.md](../guia.md), y en inglés, [docs/guide.md](../guide.md).

## Cómo aportar

Se reciben fuentes, correcciones, vehículos nuevos y modelos 3D, cada medida con su fuente publicada. La guía para aportar está en inglés: [CONTRIBUTING.md](../../CONTRIBUTING.md).

## Apoyar el proyecto

Si Steerline le sirve en su trabajo, puede apoyar su desarrollo en [GitHub Sponsors](https://github.com/sponsors/jespinolao).

## Licencia

GPL-3.0-only, como `ocs_plugin_api`. Ver [`LICENSE`](../../LICENSE).

Los nombres de vehículos y fabricantes, y los colores de los modelos 3D, pertenecen a sus respectivos titulares; Steerline no tiene vínculo con ellos.
