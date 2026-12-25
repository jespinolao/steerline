# 3D shape-sheet prompt

This prompt helps any AI assistant write a shape sheet: the text file from which Steerline builds a vehicle's 3D model.

## When to use it

Steerline builds each 3D model from a shape sheet in `crates/steerline_engine/models3d/`, with the dimensions of the vehicle file. A sheet describes the body in fractions of the vehicle's length, width and height, and gives the body's colours. The code of the vehicle's kind turns the sheet into the model.

Use this prompt for a vehicle whose kind already has sheets in that folder: cars and SUVs, pickups, vans, buses (urban, intercity, double-decker, articulated and minibuses), trucks and tractors, farm tractors with their trailers, and the machines and motorcycles there. A kind with no sheet yet needs new code: open a **3D model** issue that names the vehicle, and the maintainers will build its model.

The vehicle must be in Steerline's library, or join it in the same pull request (see the [vehicle prompt](vehicle-prompt.md) and `AGENTS.md`), because the review tools build the models of the library's vehicles.

## How to use it

1. In `crates/steerline_engine/models3d/`, find the sheet of the most similar vehicle: same kind, similar body.
2. Copy everything under **Prompt** into your AI assistant. Then give it:
   - the text of that similar sheet;
   - your vehicle's file from the library, `crates/steerline_engine/vehicles/<id>.toml`, with its dimensions.
3. Save the answer as `<id>.toml` in a folder of your own outside `models3d/`, such as `my-sheets` at the repository root. Then build and look at the model from the repository root. The second tool needs Python 3 with numpy and Pillow; on Linux and macOS, write `python3` instead of `python`.

   ```text
   cargo build -p steerline_engine --example dump_models_3d
   target/debug/examples/dump_models_3d --specs my-sheets model.json <id>
   python tools/render_modelos_3d.py model.json model.png --id <id> --views side,34front,34rear
   ```

   - `--specs` reads the sheets in your folder instead of the built-in ones with the same name, without recompiling.
   - For each model, the tool writes one line, in Spanish, to the error output: the vertices, faces and visible edges, whether the model stays within the vehicle's length, width and height (`envolvente`) and reaches them, and its warnings (`avisos`). With warnings it exits with code 2.
   - `--zoom x0,x1,z0,z1` (in fractions of the length and of the height) enlarges one part: shaded above, wireframe below. Every line must be a smooth curve, and the surface around it must stay continuous.
   - `--wire` draws the whole model in wireframe.
4. Correct the sheet and render again until the model looks like your vehicle, then copy it into `models3d/`.
5. Send it in a pull request, with the render attached.

[`docs/modelos-3d.md`](../modelos-3d.md) explains the car fields in detail (in Spanish).

## Prompt

You are helping me write a shape sheet for Steerline, a swept-path plugin for Open CAD Studio. Steerline draws a 3D model of each vehicle from the dimensions of its vehicle file and a shape sheet: a TOML file that describes the body in normalized coordinates and gives its colours. I will give you the sheet of the most similar vehicle and my vehicle's file. Write my vehicle's sheet, following every rule below.

### Rules

- **Start from the sheet I give you.**
  - When my vehicle shares its body or part of its shape with that vehicle, write `base = "<that sheet's file name, without .toml>"` and give only what differs.
  - Inheritance merges tables field by field, and replaces any other value as a whole. Giving `[[regions]]` therefore replaces all of the base's regions: repeat the ones you keep.
  - An inherited part keeps its fraction of the length, not its place beside a wheel. Check the fenders, the doors and the engine cover against my axles, on both sides, and move the ones that fall off them. On a truck, Steerline itself keeps the side guards between the wheels and the steps behind the front one.
  - `vehicles` and `base` are never inherited.
  - `flipped = true` mirrors the sheet, with what it inherits: whatever has `sides = "left"` goes to the right, and the other way round, and the `splits` go to the other side of the axis. Use it for a bus whose base has the passenger door on the other side: on the left where people drive on the left, on the right where they drive on the right. The two Fuso Rosas, of the Australian market, have theirs on the left.
  - When the shapes differ throughout, copy the sheet and change what differs.
- **Keep the fields of the kind.** Each kind has its own fields: cars have `[profile]`, `[plan]` and `[section]`; buses and vans have `[shell]`; trucks have `[heavy]`; machines have their own table. Never add a field that the sheet you start from does not use: an unknown field is an error.
- **Naming.** `vehicles` lists the library ids that use the sheet: my vehicle's id. The sheet is named `<id>.toml`. `style` keeps the kind of the sheet you start from; for cars it is one of `hatchback`, `liftback`, `sedan`, `familiar`, `coupe`, `crossover`, `suv` or `pickup`, and `doors` counts the side doors on both sides.
- **Coordinates.** They are normalized:
  - `x` is in fractions of the length from the front;
  - `z` is in fractions of the total height;
  - `t` is in fractions of the plan's half-width at that station;
  - `u` is in fractions of the vehicle's half-width.

  Steerline scales them by my vehicle file's length, width and height, and puts the wheels on its axles. Work out from the file where my axles fall, in fractions of the length, and keep each part in its place relative to them.
- **The model's size.** The model stays within the vehicle's length, width and height and reaches them: the length at the bumpers, the width at the shoulders, the height at the roof. Mirrors stay within the width. Only the wheels may stand out of the body's width.
- **Curves.** A curve passes smoothly through its points, and can bulge between distant points, so add points where the shape bends. Along a curve, `x` always grows. In a car's `[profile]`, `upper` and `lower` run from `x` = 0 to `x` = 1, and `upper` reaches 1 at its highest point.
- **A car's roof rack (`[[pods]]`).** Only if my vehicle file's height includes one: its span `x`, its half-width `width`, in `u`, and `top = 1.0`. `upper` then reaches only the roof, below 1.
- **Parts (`[[regions]]`).** They are windows, pillars, lamps, grilles and mouldings, listed in order: a later part paints over earlier ones.
  - A part without `color` is a seam: only its line shows.
  - Use `sharp = true` for outlines with straight sides.
  - A part that touches no corner of the mesh does not show, so put its tips on a line of the section. For example, the rear window's tip goes where its top edge meets `profile.belt`.
  - A part only on the front, such as a grille, uses `x = [0.0, 0.0]`; a part only on the rear uses `x = [1.0, 1.0]`.
  - Lines that reach the lip of a wheel arch meet it at a clear angle.
  - On a bus, `between_axles = true` gives `side` and `mullions` in fractions of the clear length between the first wheel arch and the next. A coach's luggage bays use it, so they fit between the wheels of every sheet that inherits them.
- **Two parts in one plane.** Never leave two parts of different colours in the same plane where both can be seen: they would show through each other, in patches. Set one of them back a few millimetres, or end it where the other begins.
- **Colours.** `paint` is the model's catalogue colour, made lighter and less saturated, and `paint_note` names it in Spanish: «color de catálogo del modelo: …». Trim is dark grey, not black, and glass is light blue-grey. Steerline draws the shape's lines in black over soft shading, so strong colours hide the details.
- **Edges.** Only the lines of the shape show: outlines, creases, window seals, lamps, door and bumper shut lines, wheel arches and rims. The inner edges of a surface stay hidden.
- **Size of the mesh.** A unit has at most 8 000 vertices and 9 000 visible edges; a bus unit, 13 500 and 9 000; a unit of a heavy vehicle (a sheet with `[heavy]`), 16 000 and 18 000.
- **No reference.** The sheet records no reference or source: its dimensions come from my vehicle file.
- **Language.** Comments and notes are in Spanish, with a decimal comma.
- **Nothing invented.** Never add a part that my vehicle does not have. When you are not sure of a part, leave it out and tell me.

### What to give back

1. The sheet, `<id>.toml`, in a single TOML block.
2. The fractions you worked out from my vehicle file, such as where each axle falls, so that I can check them.
3. What you were not sure of.

### Example

This sheet only shows the format. It inherits the whole shape of the Corolla Hatchback and gives only its own colour, so it is not a real model: a real sheet also gives every part of the shape that differs from its base.

```toml
# Ejemplo de formato, no un modelo real: hereda toda la forma del Corolla
# Hatchback y da solo su color.
base = "ficha-automovil-toyota-corolla-hatch-2023"
vehicles = ["propio-ejemplo-hatchback"]
style = "hatchback"

[colors]
paint = [196, 199, 203]
paint_note = "color de catálogo del modelo: plata metalizado, en un tono claro y suave"
```
