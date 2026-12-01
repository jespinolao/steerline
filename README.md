<p align="center">
  <a href="README.md">English</a> ·
  <a href="docs/readme/README.es.md">Español</a>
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

- **About 70 vehicles** — design vehicles from published standards (AASHTO, REDEVU, DG-2018) and commercial vehicles, buses, trucks and machinery with the manufacturer's data, plus your own **custom vehicles**.
- **Every dimension has a source** — each value names the document it comes from.
- **Trailers and articulated vehicles** — tractor-semitrailers, doubles and articulated buses, with the poses beyond the articulation limit drawn in red.
- **Rear-axle and frame steering** — counter-phase rear steering, rear-wheel steering (forklifts, reach stackers), centre-articulated loaders and dumpers, motor graders that steer their front wheels and bend their frame, and skid steering.
- **Drive modes** — free, fixed-radius arc and straight, forwards or in reverse, plus standard turn templates and corner turns.
- **Simulation and speed profile** — simulate a path at a speed, a lock-to-lock steering time, superelevation and side friction, and draw the operating speed along it. The side friction comes from a table chosen per drawing, based on the MOP Manual de Carreteras (Chile), AASHTO's A Policy on Geometric Design of Highways and Streets, 2018 (USA) or Norma 3.1-IC (Spain).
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

The full user guide, in Spanish, is in [docs/guia.md](docs/guia.md).

## Install

Steerline needs **OCS 2026.48** (plugin API 33) on Windows x86_64, the only platform it is tested on.

1. In OCS, open the plugin manager: **Plugins** on the start page, or the `PLUGINS` command.
2. Under **Add from GitHub**, paste `https://github.com/jespinolao/steerline` and choose **Add repository**.
3. Choose **Install** on Steerline.
4. Restart OCS. Steerline appears as its own ribbon tab.

## Languages

Steerline speaks the language chosen in OCS: Spanish or English. Any other language shows English, as OCS does. With OCS 2026.48, a language change reaches Steerline when OCS restarts. From the OCS release after 2026.48 (OCS PR #3852), a Steerline built for that release follows the change without restarting OCS: OCS restarts its plugins with the new language. The user guide, [docs/guia.md](docs/guia.md), is in Spanish.

## Build from source

For developers only. Building needs [Rust](https://rustup.rs); rustup installs the pinned toolchain by itself. From the repository root:

- Windows: `powershell -ExecutionPolicy Bypass -File tools\instalar.ps1`
- Linux and macOS: `sh tools/instalar.sh`

The installer builds the plugin and copies it to the OCS plugins folder; restart OCS afterwards. The folders and options are in [the guide](docs/guia.md#compilar-desde-el-código-fuente).

## Contributing

Sources, corrections, new vehicles and 3D models are welcome, every dimension with its published source. See [CONTRIBUTING.md](CONTRIBUTING.md).

## Support

If Steerline is useful in your work, you can support its development on [GitHub Sponsors](https://github.com/sponsors/jespinolao).

## License

GPL-3.0-only, like `ocs_plugin_api`. See [`LICENSE`](LICENSE).

Vehicle and manufacturer names, and the colours of the 3D models, belong to their respective owners; Steerline is not affiliated with or endorsed by them.

The eraser icon is adapted from Open CAD Studio's (GPL-3.0), modified in 2026.
