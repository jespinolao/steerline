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
  <img src="docs/readme/img/calle-3d.png" alt="A street junction drawn in 3D in Open CAD Studio: an articulated bus turns left from an avenue with a planted median, and its swept path lies in red on the road." width="100%">
</p>

## Overview

Steerline is a native plugin for [Open CAD Studio](https://www.opencadstudio.com) (OCS) that shows how a vehicle moves through a drawing. Drive a bus, a truck or a machine over the plan with a few clicks, and Steerline draws the area its body sweeps, the tracks of its wheels and its outline, computed from the vehicle's real dimensions. It is made for designers who need to check whether buses, trucks and machinery fit streets, intersections, ramps and yards.

## Highlights

- **More than 400 vehicles** — design vehicles from the standards of more than 40 countries and regions, and cars, buses, trucks, motorcycles and machinery with the manufacturer's data, plus your own **custom vehicles**.
- **Every dimension has a source** — each value names the document it comes from.
- **Trailers and articulated vehicles** — tractor-semitrailers, doubles and articulated buses, with the poses beyond the articulation limit drawn in red.
- **Rear-axle and frame steering** — counter-phase rear steering, rear-wheel steering (forklifts, reach stackers), centre-articulated loaders and dumpers, motor graders that steer their front wheels and bend their frame, and skid steering.
- **Drive modes** — free, fixed-radius arc and straight, forwards or in reverse, plus standard turn templates and corner turns.
- **Simulation and speed profile** — simulate a path at a speed, a lock-to-lock steering time, superelevation and side friction, and draw the operating speed along it. The side friction comes from the table of the standard chosen for the drawing.
- **Plan, side view and 3D** — a vehicle sheet with its plan, side view and dimensions, and 3D models placed along the path.
- **Units per drawing** — taken from the drawing or chosen for it among the units OCS offers (millimetres, centimetres, metres, kilometres, inches, feet, miles and yards).

<p align="center">
  <img src="docs/readme/img/curva-3d.png" alt="A wide road bend with a metal barrier and a gabion wall, drawn in 3D: a logging truck and its trailer take the bend, and their swept path, in red, stays in their lane." width="100%">
</p>

## Countries and standards

| Country or region | Standard | Design vehicles | Side friction table |
|---|---|---:|---|
| USA | AASHTO | 19 | AASHTO |
| USA (California) | HDM | 5 | HDM 2023 |
| Canada (British Columbia) | BC MoTI | 7 | BC MoTI 2019 |
| Canada (Alberta) | HGDG | 15 | BC MoTI 2019 |
| Canada (Ontario) | MTO | 5 | — |
| Mexico | SCT | 5 | NOM-004-SEDATU-2023, SCT 2018 |
| Honduras | SOPTRAVI | 4 | SOPTRAVI 1996 |
| Chile | REDEVU | 8 | MOP |
| Peru | DG-2018 | 9 | DG-2018 |
| Paraguay | AASHTO | 15 | MOPC 2019 |
| Brazil | DNIT | 9 | DNER 1999 |
| Spain | Norma 3.1-IC | 7 | Norma 3.1-IC |
| France | — | — | Sétra 2006 |
| Italy | — | — | DM 2001 |
| Ireland | DN-GEO-03060 | 6 | — |
| Netherlands | CROW ¹ | 17 | — |
| Denmark | Vejregler | 13 | Vejregler 2023 |
| Sweden | VGU | 18 | VGU 2024 |
| Norway | N100 | 6 | N-V120 |
| Iceland | Veghönnunarreglur | 9 | — |
| Finland | Väylävirasto | 6 | LO 30/2013 |
| Latvia | LVC | 11 | — |
| Lithuania | R 36-01 | 11 | — |
| Poland | WR-D-31-1 | 9 | WR-D-24-2 |
| Czechia | Metodika 2015 | 4 | — |
| Slovakia | SSC | 8 | — |
| Croatia | HC | 3 | — |
| Ukraine | ГБН В.2.3-37641918-555 (HBN V.2.3-555) | 6 | — |
| Israel | הנחיות לתכנון רחובות בערים (Hanchayot) | 9 | Hanchayot 2020 |
| Armenia | ՀՀՇՆ 32-01 (HHShN 32-01) | 5 | HHShN 32-01 |
| China | JTG D20 | 3 | CJJ 37-2012 |
| Hong Kong | TPDM | 11 | — |
| Taiwan | 公路路線設計規範 (MOTC) | 6 | MOTC 2026 |
| Japan | 道路構造令 (Kozorei) | 4 | Kozorei |
| Korea | 도로구조규칙 (Gujo Gyuchik) | 4 | Gujo Gyuchik |
| Laos | RDM | 4 | AASHTO |
| Indonesia | PDGJ | 16 | PDGJ 2021 |
| Australia | Austroads | 12 | Austroads 2026, MRWA 2026 (Western Australia) |
| New Zealand | RTS 18 | 4 | — |
| Sierra Leone | SLRA | 3 | — |
| Liberia | MPW | 2 | — |
| Ghana | RDG | 7 | RDG 2023 |
| Nigeria | FMW | 4 | AASHTO |
| South Sudan | MRB | 4 | MRB 2013 (unpaved roads) |
| Ethiopia | ERA | 4 | ERA 2013 |
| Uganda | URDM | 6 | — |
| Kenya | RDM 1.3 | 9 | RDM 1.3 |
| Tanzania | RGDM | 5 | RGDM 2011 |
| Malawi | LVRM | 3 | LVRM 2020 |
| Zambia | RDA | 5 | RDA 2019 |
| Mozambique | ANE | 4 | ANE 2019 |
| South Africa | Red Book 2000 | 5 | Red Book 2000 |

¹ Dimensions from a user's request. So far, five of the 17 vehicles are checked against CROW's figures.

Another 87 vehicles carry their manufacturer's data: cars, vans, buses, trucks, motorcycles, emergency vehicles and machinery.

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

Steerline comes in **eleven languages** and uses the one chosen in OCS: Spanish, English, French, German, Italian, simplified Chinese, Japanese, Korean, Brazilian Portuguese, Polish or Finnish. With any Portuguese it shows Brazilian Portuguese, and with any other language, English.

In Chinese, Japanese and Korean, the texts Steerline draws are in English, because drawing fonts may lack their characters. The user guide is in English, [docs/guide.md](docs/guide.md), and in Spanish, [docs/guia.md](docs/guia.md).

## Contributing

Sources, corrections, new vehicles and 3D models are welcome, every dimension with its published source. See [CONTRIBUTING.md](CONTRIBUTING.md).

## Support

If Steerline is useful in your work, you can support its development on [GitHub Sponsors](https://github.com/sponsors/jespinolao).

## License

GPL-3.0-only, like `ocs_plugin_api`. See [`LICENSE`](LICENSE).

Vehicle and manufacturer names, and the colours of the 3D models, belong to their respective owners; Steerline is not affiliated with or endorsed by them.
