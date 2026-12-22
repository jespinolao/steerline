<p align="center">
  <a href="README.md">English</a> ·
  <a href="docs/readme/README.es.md">Español</a> ·
  <a href="docs/readme/README.fr.md">Français</a> ·
  <a href="docs/readme/README.de.md">Deutsch</a> ·
  <a href="docs/readme/README.it.md">Italiano</a> ·
  <a href="docs/readme/README.zh-CN.md">简体中文</a> ·
  <a href="docs/readme/README.ja.md">日本語</a> ·
  <a href="docs/readme/README.ko.md">한국어</a> ·
  <a href="docs/readme/README.pt-BR.md">Português (Brasil)</a> ·
  <a href="docs/readme/README.pl.md">Polski</a> ·
  <a href="docs/readme/README.fi.md">Suomi</a>
</p>

<h1 align="center">Steerline</h1>

<p align="center">
  Vehicle swept-path analysis for Open CAD Studio.
</p>

<p align="center">
  <picture>
    <source media="(prefers-reduced-motion: reduce)" srcset="docs/readme/img/barrido-2d.png">
    <img src="docs/readme/img/barrido-2d.gif" alt="A 12 m city bus turns left at a T-junction on a street plan. Steerline draws its swept path, its wheel tracks and its outline at the start and at each click." width="100%">
  </picture>
</p>

## Overview

Steerline is a native plugin for [Open CAD Studio](https://www.opencadstudio.com) (OCS) that shows how a vehicle moves through a drawing. Drive a bus, a truck or a machine over the plan with a few clicks, and Steerline draws the area its body sweeps, the tracks of its wheels and its outline, computed from the vehicle's real dimensions. It is made for designers who need to check whether buses, trucks and machinery fit streets, intersections, ramps and yards.

## Highlights

- **More than 250 vehicles** — design vehicles from published standards (AASHTO, REDEVU, DG-2018, Spain's Norma 3.1-IC, Japan's 道路構造令 (Kozorei), Korea's 도로구조규칙 (Gujo Gyuchik), China's JTG D20, Mexico's SCT road design manual, the urban road design manual of Brazil's DNIT, the design vehicles guide of Australia's Austroads, New Zealand's on-road tracking curves (RTS 18), Sweden's VGU, the intersection guide of Finland's Väylävirasto, Poland's WR-D-31-1, Norway's N100, Taiwan's 公路路線設計規範 (MOTC), Denmark's Vejregler, British Columbia's supplement to Canada's TAC guide (BC MoTI), Hong Kong's TPDM and Kenya's RDM 1.3) and commercial vehicles, buses, trucks and machinery with the manufacturer's data, plus your own **custom vehicles**.
- **Every dimension has a source** — each value names the document it comes from.
- **Trailers and articulated vehicles** — tractor-semitrailers, doubles and articulated buses, with the poses beyond the articulation limit drawn in red.
- **Rear-axle and frame steering** — counter-phase rear steering, rear-wheel steering (forklifts, reach stackers), centre-articulated loaders and dumpers, motor graders that steer their front wheels and bend their frame, and skid steering.
- **Drive modes** — free, fixed-radius arc and straight, forwards or in reverse, plus standard turn templates and corner turns.
- **Simulation and speed profile** — simulate a path at a speed, a lock-to-lock steering time, superelevation and side friction, and draw the operating speed along it. The side friction comes from a table chosen per drawing, based on the MOP Manual de Carreteras (Chile), AASHTO's A Policy on Geometric Design of Highways and Streets, 2018 (USA), Norma 3.1-IC (Spain), the DM 5 novembre 2001 (Italy), the commentaries on Japan's 道路構造令 (Kozorei) and Korea's 도로구조규칙 (Gujo Gyuchik), the CJJ 37-2012 (China), the NOM-004-SEDATU-2023 and the SCT's Manual de Proyecto Geométrico de Carreteras, 2018 (Mexico), the MTC's Manual de Carreteras: Diseño Geométrico DG-2018 (Peru), the DNER's Manual de projeto geométrico de rodovias rurais, 1999 (Brazil), the Main Roads Supplement to the Austroads Guide to Road Design – Part 3: Geometric Design, 2026 (Western Australia), Austroads' Guide to Road Design Part 3: Geometric Design, 2026 (Australia), Trafikverket's VGU, 2024 (Sweden), Liikennevirasto's Tien suuntauksen suunnittelu, 2013 (Finland), the street guidelines WR-D-24-2, 2026 (Poland), Statens vegvesen's Premisser for geometrisk utforming av veger (N-V120), 2022 (Norway), the MOTC's 公路路線設計規範, 2026 (Taiwan), Vejdirektoratet's Vejregler, 2023 (Denmark), the BC Supplement to TAC Geometric Design Guide, 2019 (British Columbia, Canada), the Road Design Manual RDM 1.3, 2025 (Kenya) or, derived from its minimum radii, Sétra 2006 (France).
- **Plan, side view and 3D** — a vehicle sheet with its plan, side view and dimensions, and 3D models placed along the path.
- **Units per drawing** — taken from the drawing or chosen for it among the units OCS offers (millimetres, centimetres, metres, kilometres, inches, feet, miles and yards).

<p align="center">
  <picture>
    <source media="(prefers-reduced-motion: reduce)" srcset="docs/readme/img/barrido-3d.png">
    <img src="docs/readme/img/barrido-3d.gif" alt="The same turn in 3D: the bus model drives through the street and leaves its swept band on the road, over the kerb at the inside of the corner." width="100%">
  </picture>
</p>

## How it works

1. Choose a vehicle with **Library** on the **Steerline** ribbon tab.
2. Click its path on the plan: the starting point, the direction, then each next point. In the free mode, the vehicle may stop at each click and turn its wheels, then drives to the next click with the wheel held, and a path dragged with the cursor is followed as drawn. Ctrl+Z takes back the last click, and the **Reverse** button switches between forward and reverse.
3. Steerline draws the swept path, the wheel tracks and the vehicle outlines as ordinary OCS entities on their own layers.
4. Edit the points, simulate the path at a speed or view it in 3D. The path is saved in the drawing.

The full user guide is in [docs/guide.md](docs/guide.md) (English) and [docs/guia.md](docs/guia.md) (Spanish).

## Install

Steerline needs **OCS 2026.52** (plugin API 81) on Windows, Linux or macOS, on x86_64 or ARM. Every change is tested on Windows, Linux and macOS. Every release builds a library for each system and architecture, and tests each one before publishing it. In OCS itself it has been used on Windows x86_64 and on Linux; macOS has not been tried yet.

1. In OCS, open the plugin manager: **Plugins** on the start page, or the `PLUGINS` command.
2. Under **Add from GitHub**, paste `https://github.com/jespinolao/steerline` and choose **Add repository**.
3. Choose **Install** on Steerline.
4. Restart OCS. Steerline appears as its own ribbon tab.

## Languages

Steerline speaks the language chosen in OCS: Spanish, English, French, German, Italian, simplified Chinese, Japanese, Korean, Brazilian Portuguese, Polish or Finnish. Any Portuguese, European Portuguese included, shows Brazilian Portuguese; any other language, traditional Chinese included, shows English. In Chinese, Japanese and Korean, the texts Steerline draws (the vehicle sheet, the speed profile and the template labels) are in English, because drawing fonts may lack their characters; the names you give your own vehicles are drawn as you wrote them. A language change reaches Steerline without restarting OCS: since OCS 2026.49 (OCS PR #3852), OCS restarts its plugins with the new language. The user guide is in English, [docs/guide.md](docs/guide.md), and in Spanish, [docs/guia.md](docs/guia.md).

## Contributing

Sources, corrections, new vehicles and 3D models are welcome, every dimension with its published source. See [CONTRIBUTING.md](CONTRIBUTING.md).

## Support

If Steerline is useful in your work, you can support its development on [GitHub Sponsors](https://github.com/sponsors/jespinolao).

## License

GPL-3.0-only, like `ocs_plugin_api`. See [`LICENSE`](LICENSE).

Vehicle and manufacturer names, and the colours of the 3D models, belong to their respective owners; Steerline is not affiliated with or endorsed by them.
