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
  <img src="img/calle-3d.png" alt="Un cruce dibujado en 3D en Open CAD Studio: un bus articulado dobla a la izquierda desde una avenida con bandejón arbolado, y su huella queda en rojo sobre la calzada." width="100%">
</p>

## Descripción general

Steerline es un complemento nativo de [Open CAD Studio](https://www.opencadstudio.com) (OCS) que muestra cómo se mueve un vehículo por un dibujo. Conduzca un bus, un camión o una máquina sobre el plano con unos pocos clics, y Steerline dibuja el área que barre su carrocería, las trazas de sus ruedas y su silueta, calculadas con las medidas reales del vehículo. Está hecho para quienes diseñan y necesitan comprobar si buses, camiones y maquinaria caben en calles, cruces, rampas y patios.

## Características destacadas

- **Más de 400 vehículos**: vehículos de diseño de las normas de más de 40 países y regiones, y automóviles, buses, camiones, motocicletas y maquinaria con los datos del fabricante, además de sus **vehículos propios**.
- **Cada medida tiene su fuente**: cada valor dice de qué documento viene.
- **Remolques y vehículos articulados**: tractos con semirremolque, dobles semirremolques y buses articulados, con las posturas que pasan el límite de articulación en rojo.
- **Dirección trasera y articulación central**: dirección trasera en contrafase, dirección solo trasera (grúas horquilla, portacontenedores), cargadores y camiones articulados al centro, motoniveladoras que giran sus ruedas delanteras y doblan el bastidor, y giro por deslizamiento.
- **Modos de conducción**: libre, arco de radio fijo y recto, hacia adelante o en marcha atrás, además de plantillas de giro y giros en esquina.
- **Simulación y perfil de velocidad**: simule una trayectoria con una velocidad, un tiempo de tope a tope del volante, peralte y fricción lateral, y dibuje la velocidad de operación a lo largo de ella. La fricción lateral sale de la tabla de la norma que se elige en cada dibujo.
- **Planta, vista lateral y 3D**: una ficha del vehículo con su planta, su vista lateral y sus cotas, y modelos 3D a lo largo de la trayectoria.
- **Unidades por dibujo**: según el dibujo o elegidas para él entre las unidades que ofrece OCS (milímetros, centímetros, metros, kilómetros, pulgadas, pies, millas y yardas).

<p align="center">
  <img src="img/curva-3d.png" alt="Una curva amplia de carretera con barrera metálica y muro de gaviones, dibujada en 3D: un camión con troncos y su remolque toman la curva, y su huella, en rojo, cabe en su pista." width="100%">
</p>

## Países y normas

| País o región | Norma | Vehículos de diseño | Tabla de fricción lateral |
|---|---|---:|---|
| EE. UU. | AASHTO | 19 | AASHTO |
| EE. UU. (California) | HDM | 5 | HDM 2023 |
| Canadá (Columbia Británica) | BC MoTI | 7 | BC MoTI 2019 |
| Canadá (Alberta) | HGDG | 15 | BC MoTI 2019 |
| Canadá (Ontario) | MTO | 5 | — |
| México | SCT | 5 | NOM-004-SEDATU-2023, SCT 2018 |
| Honduras | SOPTRAVI | 4 | SOPTRAVI 1996 |
| Chile | REDEVU | 8 | MOP |
| Perú | DG-2018 | 9 | DG-2018 |
| Paraguay | AASHTO | 15 | MOPC 2019 |
| Brasil | DNIT | 9 | DNER 1999 |
| España | Norma 3.1-IC | 7 | Norma 3.1-IC |
| Francia | — | — | Sétra 2006 |
| Italia | — | — | DM 2001 |
| Irlanda | DN-GEO-03060 | 6 | — |
| Países Bajos | CROW ¹ | 17 | — |
| Dinamarca | Vejregler | 13 | Vejregler 2023 |
| Suecia | VGU | 18 | VGU 2024 |
| Noruega | N100 | 6 | N-V120 |
| Islandia | Veghönnunarreglur | 9 | — |
| Finlandia | Väylävirasto | 6 | LO 30/2013 |
| Letonia | LVC | 11 | — |
| Lituania | R 36-01 | 11 | — |
| Polonia | WR-D-31-1 | 9 | WR-D-24-2 |
| Chequia | Metodika 2015 | 4 | — |
| Eslovaquia | SSC | 8 | — |
| Croacia | HC | 3 | — |
| Ucrania | ГБН В.2.3-37641918-555 (HBN V.2.3-555) | 6 | — |
| Israel | הנחיות לתכנון רחובות בערים (Hanchayot) | 9 | Hanchayot 2020 |
| Armenia | ՀՀՇՆ 32-01 (HHShN 32-01) | 5 | HHShN 32-01 |
| China | JTG D20 | 3 | CJJ 37-2012 |
| Hong Kong | TPDM | 11 | — |
| Taiwán | 公路路線設計規範 (MOTC) | 6 | MOTC 2026 |
| Japón | 道路構造令 (Kozorei) | 4 | Kozorei |
| Corea | 도로구조규칙 (Gujo Gyuchik) | 4 | Gujo Gyuchik |
| Laos | RDM | 4 | AASHTO |
| Indonesia | PDGJ | 16 | PDGJ 2021 |
| Australia | Austroads | 12 | Austroads 2026, MRWA 2026 (Australia Occidental) |
| Nueva Zelanda | RTS 18 | 4 | — |
| Sierra Leona | SLRA | 3 | — |
| Liberia | MPW | 2 | — |
| Ghana | RDG | 7 | RDG 2023 |
| Nigeria | FMW | 4 | AASHTO |
| Sudán del Sur | MRB | 4 | MRB 2013 (caminos sin pavimentar) |
| Etiopía | ERA | 4 | ERA 2013 |
| Uganda | URDM | 6 | — |
| Kenia | RDM 1.3 | 9 | RDM 1.3 |
| Tanzania | RGDM | 5 | RGDM 2011 |
| Malaui | LVRM | 3 | LVRM 2020 |
| Zambia | RDA | 5 | RDA 2019 |
| Mozambique | ANE | 4 | ANE 2019 |
| Sudáfrica | Red Book 2000 | 5 | Red Book 2000 |

¹ Medidas del pedido de un usuario. Por ahora, cinco de los 17 vehículos están cotejados con las cifras de CROW.

Otros 87 vehículos llevan los datos de su fabricante: automóviles, furgones, buses, camiones, motocicletas, vehículos de emergencia y maquinaria.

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

Steerline viene en **once idiomas** y usa el elegido en OCS: español, inglés, francés, alemán, italiano, chino simplificado, japonés, coreano, portugués de Brasil, polaco o finlandés. Con cualquier portugués muestra el de Brasil, y con cualquier otro idioma, inglés.

En chino, japonés y coreano, los textos que Steerline dibuja van en inglés, porque las fuentes del dibujo pueden no tener sus caracteres. La guía de uso está en español, [docs/guia.md](../guia.md), y en inglés, [docs/guide.md](../guide.md).

## Cómo aportar

Se reciben fuentes, correcciones, vehículos nuevos y modelos 3D, cada medida con su fuente publicada. La guía para aportar está en inglés: [CONTRIBUTING.md](../../CONTRIBUTING.md).

## Apoyar el proyecto

Si Steerline le sirve en su trabajo, puede apoyar su desarrollo en [GitHub Sponsors](https://github.com/sponsors/jespinolao).

## Licencia

GPL-3.0-only, como `ocs_plugin_api`. Ver [`LICENSE`](../../LICENSE).

Los nombres de vehículos y fabricantes, y los colores de los modelos 3D, pertenecen a sus respectivos titulares; Steerline no tiene vínculo con ellos.
