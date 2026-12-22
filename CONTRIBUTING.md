# Contributing to Steerline

Steerline's library grows with every vehicle someone documents. Sources, corrections, new vehicles and 3D models are welcome. Each contribution is checked against its sources before it is merged.

## What you can contribute

- **A source or a correction** for a vehicle that is already in the library: a better sheet, a value that differs from the published one, or the time its steering wheel takes to turn from lock to lock.
- **A new vehicle**, with the manufacturer's published data.
- **A 3D model** for a vehicle of the library.

## Ground rules

- **Every value has an official source.** The only valid sources are official documents: the manufacturer's own specification sheets, manuals, price lists and press technical specifications; published standards and design manuals; and government documents. Blogs, forums, reviews, magazines and course notes are not sources. Name each value's document (maker or publisher, title, and edition, date or code) and where it gives the value (page, table, figure or row), with no link. A measurement on an image the maker itself published (its brochure, press kit, sheet or site) counts as a derived value: say which image, which known dimension you used as scale, and how you rounded to the safe side. A third party's photo does not count.
- **The manufacturer's original sheet comes first.** A third party's copy counts only when it is the manufacturer's sheet itself. Cite it as the manufacturer's sheet, without saying where you found it.
- **Nothing is guessed.** A calculated value shows its calculation. A value that cannot be found is reported as missing, never filled in.
- **The safe side.** The swept path must never be narrower than the real one. Between two possible values, take the one that makes the vehicle larger or its turn wider.
- **No files or links.** Never add a manufacturer's PDF, photos or other third-party files to the repository or to an issue, and never link to them.
- **No personal data.** Write about the vehicles and their sources only.
- **Licence.** Contributions are published under the GPL-3.0-only licence, like the rest of Steerline.

## Without programming: the issue forms

Open a new issue and choose a form:

- **Source or correction:** the vehicle, the value, and where the sheet gives it.
- **New vehicle:** the vehicle file and the source of each value. There are two ways to make the file:
  - With the [vehicle prompt](docs/contributing/vehicle-prompt.md) and any AI assistant.
  - In Open CAD Studio, with Steerline's **Create vehicle** button.
    - It starts from the vehicle chosen in the library, so choose the most similar one first.
    - It saves the file in your vehicles folder (below), with an id that starts with `propio-`. Rename that id to `ficha-<kind>-<make>-<model>`, as the vehicle prompt explains.
    - It asks for the steering angle in degrees, which sheets do not publish. Calculate the angle from the published turning circle, as the vehicle prompt explains.
    - The file keeps the sources of the vehicle it was copied from, and names that vehicle as the source of what you changed. In the form, give the published source of every value, changed or not.
- **3D model:** the vehicle whose model the maintainers should build, or a shape sheet you wrote.

Try a vehicle file before you send it. Save it in your vehicles folder:

- Windows: `%LOCALAPPDATA%\steerline-ocs\vehicles`
- Linux and macOS: `~/.local/share/steerline-ocs/vehicles`

Then open Steerline's library in Open CAD Studio. If a value is missing or inconsistent, Steerline rejects the file and names the file and the field. A file with the id of a vehicle already in the library is ignored there; to try a corrected copy, give it another id.

## With a pull request

You need [Rust](https://rustup.rs); rustup installs the pinned toolchain by itself. Before you open the pull request, run these from the repository root:

```text
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

To check one vehicle file with the library's own checks, name it with a path from the repository root, or with a full path:

```text
STEERLINE_VEHICLE_FILE=path/to/vehicle.toml cargo test -p steerline_engine --test contributing -- --ignored
```

In PowerShell:

```powershell
$env:STEERLINE_VEHICLE_FILE = 'path\to\vehicle.toml'; cargo test -p steerline_engine --test contributing -- --ignored
```

A vehicle of the library is more than its file. It also has its 2D and 3D drawings and a line in each test that lists every vehicle; [`AGENTS.md`](AGENTS.md) lists them. If you prefer, add only the file to `crates/steerline_engine/vehicles/` and say so in the pull request: the maintainers will do the rest.

If you change the code, keep its rules for the interface:

- Every text the user sees lives in the eleven catalogs of `crates/steerline_plugin/locales/`: `es-ES/steerline.ftl`, the original, and `en-US`, `fr-FR`, `de-DE`, `it-IT`, `zh-CN`, `ja-JP`, `ko-KR`, `pt-BR`, `pl-PL` and `fi-FI`, with the same message ids.
- The interface shows short prompts, errors, labels, option names and the commands list, and no explanatory messages.
- Spanish, French, German, Italian, Portuguese, Polish and Finnish text write decimals with a comma; English, Chinese, Japanese and Korean, with a point.
- Under a Chinese, Japanese or Korean interface, what Steerline draws is in English, because drawing fonts may lack their glyphs.

AI agents working in the repository read [`AGENTS.md`](AGENTS.md).

## With an AI assistant

Two prompts turn published data into Steerline's formats with any AI assistant:

- [Vehicle prompt](docs/contributing/vehicle-prompt.md): from a manufacturer's sheet to a vehicle file.
- [3D shape-sheet prompt](docs/contributing/3d-shape-prompt.md): from a vehicle file's dimensions to a 3D shape sheet.

You remain responsible for what you send: check every value against the sheet yourself.

## How contributions are reviewed

Every value is compared with its source before it is merged. When a value cannot be confirmed, the review asks you for its document and page.
