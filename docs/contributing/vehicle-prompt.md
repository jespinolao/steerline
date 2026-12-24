# Vehicle prompt

This prompt turns a manufacturer's specification sheet into a vehicle file for Steerline's library, with any AI assistant.

## How to use it

1. Open this file's raw view and copy everything under **Prompt**, down to the end of the file.
2. Paste it into your AI assistant, then give it the manufacturer's sheet: a link, or the PDF itself. The PDF stays with you: never add it to the repository or to an issue.
3. Check every value in the answer against the sheet yourself. An AI can misread a table. Check also that every `document` names the sheet and every `locator` says where on it the value is, and that no source holds a link or the name of a website.
4. Try the file in Open CAD Studio: save it in your vehicles folder (`%LOCALAPPDATA%\steerline-ocs\vehicles` on Windows, `~/.local/share/steerline-ocs/vehicles` on Linux and macOS) and open Steerline's library. A file with a missing or inconsistent value is rejected, and Steerline names the file and the field.
5. Send it with the **New vehicle** issue form or in a pull request, as [CONTRIBUTING.md](../../CONTRIBUTING.md) explains.

## Prompt

You are helping me add a vehicle to the library of Steerline, a swept-path plugin for Open CAD Studio. Steerline draws the area a vehicle sweeps as it turns, so every dimension must be the real one and must come from a published source. I will give you the manufacturer's specification sheet. Write the vehicle file in Steerline's format, following every rule below.

Never guess. A value that the sheet does not give, and that cannot be calculated from values it does give, goes in the list of missing values. Do not fill it from memory or from another vehicle.

### What to give back

1. The vehicle file, `<id>.toml`, in a single TOML block.
2. The vehicle's names in English, French, German, Italian, simplified Chinese, Japanese, Korean, Brazilian Portuguese, Polish and Finnish, one line each for the `vehicle` message of `crates/steerline_plugin/locales/en-US/steerline.ftl`, `fr-FR/steerline.ftl`, `de-DE/steerline.ftl`, `it-IT/steerline.ftl`, `zh-CN/steerline.ftl`, `ja-JP/steerline.ftl`, `ko-KR/steerline.ftl`, `pt-BR/steerline.ftl`, `pl-PL/steerline.ftl` and `fi-FI/steerline.ftl`, which keep their ids in alphabetical order: `    .<id> = <name>`. Each translates the Spanish `name`: the make and model stay as they are, and the variant and the market are translated. English, Chinese, Japanese and Korean names write decimals with a point; French, German, Italian, Portuguese, Polish and Finnish names, with a comma. Chinese, Japanese and Korean names keep the Spanish name's « · » and its ASCII parentheses, never full-width ones. If the sheet's market is not yet in the `market` message of those files, add a line for it too in each: `    .<market in lower case, without accents, words joined by hyphens> = <name>`.
3. **Missing or uncertain**: each value you could not find or calculate, and each value you are unsure of, with the reason.
4. If the sheet gives the time the steering wheel takes to turn from lock to lock, that time and where the sheet gives it. It is not part of the file.

### Sources

- The only valid sources are official documents: the manufacturer's own specification sheets, manuals, price lists and press technical specifications; published standards and design manuals; and government documents. Blogs, reviews, magazines, trade press, forums, Wikipedia, course notes, photos and a dealer's own text are not sources.
- The one exception to photos: a measurement on an image the maker itself published (in its brochure, press kit, sheet or site) is a derived value. Its `derived` names the image, the known dimension used as scale and the rounding to the safe side. A third party's photo does not count.
- Use the manufacturer's original sheet first: its global sheet, or the one for its home market.
- A copy of the manufacturer's sheet that a dealer or another website hosts is cited as the manufacturer's sheet. Name the manufacturer's document, never the website that hosts the copy, and say nothing about the copy or how you got it.
- No links. A source names its document and where in it the value is: page, table, figure, row or column. It never holds a URL, a web address or the name of a website.
- The market in `variant`, and in the parentheses of `name`, is the market of the sheet you used. Turning data rarely changes between markets.
- Every value is backed by a `[[sources]]` entry. One entry backs several fields when they come from the same place in the same way:
  - `document`: the maker or publisher and the document's title, with its edition, date or code when it has one. The first source's `document`, like the vehicle's `name`, is in Latin script, with no letters beyond basic Latin and the accented letters of the interface's languages: the stamp draws both in the drawing, and drawing fonts may lack CJK glyphs. Romanize a title in another script there without macrons (`Doro Kozorei`, not `Dōro Kōzōrei`), and give its native title in that source's `locator` or in a later source.
  - `locator`: where the value is in the document: page, then table, figure, row or column, as the example below does (`p. 2, 616 AT/MT 2525 STD TIPPER`). When a value is calculated from a published figure, quote that figure. No link.
  - `variant`: `{ OtherMarket = "Internacional" }` for a global sheet; `{ OtherMarket = "<country or region>" }`, in Spanish, for a sheet of one market (`"Australia"`, `"Reino Unido"`, `"Japón"`, `"Estados Unidos"`); `"Chile"` for a sheet of the Chilean market; `"Standard"` for a design vehicle of a standard.
  - `fields`: the fields the entry backs. Use the per-axle names (`steer_axle.track`, `rear_axle.tyre_width`) when the two axles come from different figures.
  - `derived`: only when a value is calculated or assumed. It gives the rule and the calculation in Spanish. Every number in it, also inside a formula, has a decimal comma (`1,255 m`, never `1.255 m`).
- Between them, the sources must back these nine fields: `length`, `width`, `front_overhang`, `rear_overhang`, `wheelbase`, `track`, `tyre_width`, `max_steer` and `corner_chamfer`.
  - `wheelbase` is claimed by that name, although the file stores it as the positions of the two axles.
  - `track` and `tyre_width` are claimed either by those names, for both axles, or axle by axle (`steer_axle.track` and `rear_axle.track`).

### The safe side

The swept area must never be smaller than the real one. Between two possible values, take the one that makes the vehicle larger or its turn wider: the larger length, width, overhang or height, and the smaller steering angle. Say so in `derived` whenever you choose this way; for the height, in the `derived` inside its braces.

### Fields

| Field | What it holds |
|---|---|
| `id` | `ficha-<kind>-<make>-<model>`, plus the variant when needed, in lower-case ASCII letters, digits and hyphens. Example: `ficha-camion-hino-300-616-tolva-2525`. The kind word puts the vehicle in its library category (see below). |
| `name` | In Spanish: make, model and variant, then the market of the sheet in parentheses: `(Internacional)` for a global sheet, `(Australia)` for an Australian one. Decimals with a comma. |
| `class` | The kind of vehicle, in Spanish: one of the library's classes (see below). |
| `max_steer` | The low-speed equivalent steering angle, in radians, with at least six decimals, calculated from the published turning radius (see below). |
| `silueta` | The side view Steerline draws, which follows from `class` (see below). |
| `[[units]]` | One per unit: the vehicle or the tractor first, then each trailer. |
| `length`, `width` | The unit's overall length and width, without mirrors. |
| `height` | `{ metres = …, basis = "published", document = "…", locator = "…" }`: the total height, from the ground to the highest point, from the manufacturer's sheet, with the page and the dimension or row that gives it in `locator`, and no link. (`basis = "design"` is only for a design vehicle of a standard.) When the sheet gives only part of the height, such as the cab's, use it if nothing on the vehicle stands higher, and say so in a `derived` inside the braces. If a body or equipment may stand higher, look for the overall height in the maker's other documents; if none gives it, leave the height out and list it under **Missing or uncertain**. |
| `front_overhang`, `rear_overhang` | From the front axle to the front end, and from the rear axle (the centre of a group of rear axles, see below) to the rear end. When the sheet does not give one of them, calculate it from the length, the wheelbase and the other overhang, in `derived`. |
| `corner_chamfer` | The chamfer of the plan's corners; `0.0` for a rectangle, as almost every sheet is drawn. |
| `[units.steer_axle]`, `[units.rear_axle]` | `position`: the distance behind the unit's front end, which is the front overhang for the front axle and the front overhang plus the wheelbase for the rear axle. The sources of `front_overhang` and `wheelbase` back the two positions, which need no `derived` of their own. `track`: from the centre of one tyre to the centre of the other. `tyre_width`: one tyre's section width, from its size (`185/85R16` gives 0.185 m). |

Lengths are in metres. TOML numbers use a point.

Dual rear tyres count as one wide tyre on each side. When the sheet gives no spacing for the pair, follow the example: `tyre_width` is the overall width minus the rear track, so the wheels reach the body's width.

A unit has one rear axle in the file. With two or three rear axles (a tandem or a tridem), `rear_axle` is the equivalent axle at the centre of the group: the wheelbase runs to that centre, and `rear_overhang` starts there. Check which axle the sheet's wheelbase and rear overhang refer to, and convert them in `derived`. For example, the rear overhang from the centre is the rear overhang from the last axle plus half the distance between the first and the last rear axles.

The kind word of the `id` and the `class` must be ones the library has:

| Kind word in the `id` | Library category |
|---|---|
| `automovil`, `sedan` | Cars |
| `suv`, `pickup`, `furgon`, `camion`, `tracto`, `bus` | SUVs, pickups, vans, trucks, tractors, buses |
| `moto`, `triciclo`, `bicicleta` | Motorcycles and cycles |
| `ambulancia`, `bomberos`, `portuario`, `camabaja`, `minero`, `grua` | Emergency, fire, port, heavy haulage, mining, mobile cranes |
| `cargador`, `dumper`, `excavadora`, `motoniveladora`, `retroexcavadora`, `minicargador`, `manipulador`, `horquilla`, `rodillo`, `barredora` | Construction machinery |

| `silueta` | `class` |
|---|---|
| `auto` | `Automóvil`, `Sedán`, `SUV`, `Pickup`, `Motocicleta`, `Triciclo de reparto` |
| `bus` | `Bus` |
| `bus-articulado` | `Bus articulado` |
| `camion` | `Camión`, `Furgón`, `Ambulancia`, `Carro escala telescópica`, `Carro bomba forestal`, `Camión minero`, `Camión articulado`, `Cargador frontal`, `Cargador subterráneo LHD`, `Motoniveladora`, `Excavadora sobre orugas`, `Retroexcavadora`, `Minicargador`, `Manipulador telescópico`, `Grúa móvil`, `Grúa horquilla`, `Portacontenedores reach stacker`, `Rodillo compactador`, `Barredora compacta` |
| `semirremolque` | `Tractocamión`, `Tracto con cama baja` |

A vehicle that fits none of these needs the maintainers: say so under **Missing or uncertain**.

Trailers, articulated frames, twin steering axles, steering rear axles and tracked machines need more fields. For those, ask me for the most similar file in the folder `crates/steerline_engine/vehicles/` of the Steerline repository, and keep its structure.

### The steering angle

Documents publish the turning circle in one of five ways. Find which one the document uses and calculate `max_steer` with its formula, where L is the wheelbase (to the centre of a rear group) and R the published radius (half of a published diameter). Most sheets do not say where on the tyre they measure it: then use the first row, and list the radius under **Missing or uncertain**. In `derived`, write the formula, the values and the result, giving the result in degrees too; the field itself is in radians.

| Published as | Where R is measured | Formula |
|---|---|---|
| Kerb-to-kerb (curb-to-curb), turning circle or turning radius, SAE or ISO 7457, unless the sheet says otherwise | The centre of the outer front tyre's contact | δ = atan(L / (√(R² − L²) − t / 2)), with t = front track |
| A radius the sheet says is measured at the tyre's outer edge | The outer edge of the outer front tyre | δ = atan(L / (√(R² − L²) − d)), with d = (front track + front tyre width) / 2 |
| Wall-to-wall, or a radius of the outer front corner | The outermost front point of the body: the arc of its front corners, of radius ρ, when the maker's own figures or plan drawing give it; else the square corner (ρ = 0) | δ = atan(L / (√((R − ρ)² − (L + a − ρ)²) − w / 2 + ρ)), with a = front overhang and w = width |
| A radius the document says is measured at the centre of the steering axle, as the minimum radius of a standard's design vehicle «referred to the centre of the steering axle» | The centre of the front (steering) axle | δ = asin(L / R) |
| A radius the document says is that of the outer front wheel where the curve begins, with the vehicle still straight | The outer edge of the outer front tyre, in line with the front axle | δ = asin(L / (R − d)), with d = (front track + front tyre width) / 2 |

The first row is where ISO 7457, SAE J695 and the Japanese type test measure the radius, and the reading that turns widest; the second turns half a tyre tighter, so use it only when the sheet says so. Two standards' design vehicles also take the first row: Japan's, whose ordinance (道路構造令) does not say where it measures, at the point where the 保安基準, art. 6, measures every vehicle's turning radius; and Korea's, whose commentary (해설) on its rule (도로구조규칙) says it measures at the centre of the outer front wheel. The third assumes the plan's square corner, which passes outside a real rounded front: from a wall-to-wall figure alone, the angle comes out slightly larger than the real one, so say so in `derived`. The fourth is for a document that says so, such as Spain's *Guía de nudos viarios*, whose design vehicles turn their steering axle's centre on the radius of its Table 2.3-D. The fifth is also for a document that says so, such as California's *Highway Design Manual*: past the start of the curve the wheel closes in on the centre, so its vehicles go in `OWN_TEST` in `tests/published_radius.rs`, with a test of their own. When a standard also gives the angle of the front wheels its design vehicles' turns are computed with, as Sweden's VGU does, `max_steer` never exceeds that angle: list the vehicle in `DESIGN_ANGLE` in `tests/published_radius.rs`. If the sheet gives both a kerb-to-kerb and a wall-to-wall figure, calculate the angle with each and keep the smaller one; show both calculations in `derived`.

For a bus, the third row needs ρ, the radius of its rounded front corners. A rounded front passes inside the plan's square corner, so with ρ = 0 the angle comes out larger than the real one. Take ρ from the maker's own figures when the sheet gives a second figure that fixes the real turn, such as a second circle, a ring width with the front guided on 12,50 m or an inner radius: solve for the ρ that puts the corners' arc on the body figure, √((L + a − ρ)² + (r + w / 2 − ρ)²) + ρ = R, with r the radius of the rear axle in that turn. Or measure it on a plan drawing the maker published to scale, with a published length or width as the scale: take how far the outline stands back from the square corner along its 45° diagonal, s, and ρ = s / (√2 − 1); if its two front corners differ, take the one that stands farther back. Round ρ up to the centimetre, which gives the smaller angle, show the calculation in `derived`, and list the bus in `FRONT_CORNERS` in `tests/common/front_corners.rs`, with ρ and how a source locator quotes the figure or drawing it comes from. Without either, use ρ = 0, and say in `derived` how much smaller the real angle may be: for example, with ρ = 0,20 and 0,40 m. A corner that is really sharp, such as the tips of a forklift's or a telehandler's forks, keeps ρ = 0 and needs no such statement. ρ only places the outermost front point: the swept outline keeps its square corners.

A bus whose own sheet names the ZF RL 82 EC front axle never turns beyond that axle's stop, by the maintainer's decision of 2026-12-02. Daimler publishes the stop on its Citaro sheet: 53° at the inner wheel and 46° at the outer. Take it as the equivalent angle of the two wheels, cot δ = (cot δo + cot δi) / 2 = (cot 46° + cot 53°) / 2, so δ = 49,317°, rounded down to six decimals; it depends on neither the wheelbase nor the track. `max_steer` is the smaller of that cap and the angle from the turning figures. Quote the bus's own sheet naming the axle in the source of the front axle, cite the Citaro sheet's page in a source of `max_steer`, and show the calculation in `derived`; for another maker's bus, say there that the cap is a value derived from another maker's sheet for the same axle. List the bus in `AXLE_STOP` in `tests/published_radius.rs`.

### The legal ring (EU, GB, Korea, China and Australia)

A bus type-approved in the European Union turns within a swept circle of outer radius 12,50 m and inner radius 5,30 m: Directive 96/53/EC, Annex I, point 1.5; Implementing Regulation (EU) 2021/535, Annex XIII, Part 2, Section C, points 7.1 to 7.3; UN Regulation No 107, Annex 11, paragraph 3.4. At full lock its outermost front point passes within 12,50 m, and with that point guided on 12,50 m no point of the bus comes inside 5,30 m. A bus type-approved in Great Britain turns within the same ring: Road Vehicles (Construction and Use) Regulations 1986 (SI 1986/1078), regulation 13; the GB version of Regulation (EU) No 1230/2012, Annex I, Part B, points 7.1 to 7.3. So does every bus (승합자동차) type-approved in Korea: 자동차 및 자동차부품의 성능과 기준에 관한 규칙, art. 9 ②, and its test method, 자동차 및 자동차부품의 성능과 기준 시행세칙, annex 2, n.º 24, which turns the bus through a full turn between the two circles and limits its swing-out on entry to 0,6 m. China sets the same ring for every motor vehicle and combination: a 车辆通道圆 of 25 000 mm outer and 10 600 mm inner diameter, GB 1589-2016, clause 4.4.1, measured as its annex B says; the GB 1589-2026 replaces it from 1 July 2027. It applies to a bus whose own sheet is Chinese, not to one read from an export sheet. List such a bus in `EU_TYPE_APPROVED`, `GB_TYPE_APPROVED`, `KR_TYPE_APPROVED` or `CN_TYPE_APPROVED` in `tests/eu_ring.rs`, and cite its documents in a source of `max_steer`: the EU's three, the two of Great Britain or of Korea, or China's GB 1589.

For such a bus, the ring caps the safe side of its turn:

- If the safe-side reading of an ambiguous published diameter (the first row of the table above) puts the outermost front point (the third row's) beyond 12,50 m, cap the turn so that point passes on 12,50 m: the widest turn the law allows for that point, and a smaller angle than reading the diameter at the body. With a square corner (ρ = 0) the cap turns a little tighter than the law requires, because the real bus guides its rounded front on 12,50 m. Say so in `derived`.
- If only the plan's square corner goes beyond 12,50 m, and the arc of the bus's rounded front, with a ρ taken from the maker's own figures or plan drawing as above, passes on or inside it, the ring does not cap the turn: keep the safe-side reading, give both radii in `derived`, and list the bus in `RING_INSIDE` in `tests/published_radius.rs`, which checks that the arc passes within 12,50 m and the square corner beyond it.
- The ring never moves a dimension. A value measured on the maker's drawing, such as an articulation, stays at its measurement rounded to the safe side. Where ρ is not known, the model guides a sharp corner on 12,50 m, while the real bus guides its rounded front there, a wider turn; so a model built on such a measurement may come inside 5,30 m with its corner guided on 12,50 m. Then say so in `derived`, and list the bus in `MEASURED_INSIDE` in `tests/eu_ring.rs`, which checks only the outer circle for it.
- The design vehicles of the standards are design envelopes, not homologated vehicles: the ring does not apply to them.

Australia sets a circle for every vehicle: Vehicle Standard (Australian Design Rule 43/04 – Vehicle Configuration and Dimensions) 2006, clause 5.1, a turning circle in either direction of 25 m in diameter at most, measured at «the extreme outer edge of the tyre track at ground level». It caps the safe side of a road vehicle whose own sheet is Australian: if a reading puts the outer edge of the outer front tyre beyond 12,50 m, cap the turn so that edge passes on 12,50 m, and say so in `derived`. Such a capped vehicle would go in a list of its own in `tests/published_radius.rs`, measured at the tyre's outer edge, not at the front as `RING_CAP` is, created with the first one. List every road vehicle with an Australian sheet in `AU_SHEETS` in `tests/adr_43.rs`, which checks the circle. An off-road machine, such as a mining truck, is outside ADR 43/04: list it in `OFF_ROAD` instead, with its reason. Its clause 5.2 puts all parts of an articulated bus, except mirrors and signalling devices, within a ring of 12 m outer and 5,3 m inner radius: a bus type-approved in Australia would go in a list `AU_TYPE_APPROVED` in `tests/eu_ring.rs`, with those radii, also created with the first one. The library needs neither list today.

The Andean Community's Decision 491, in force in Bolivia, Colombia, Ecuador and Peru, sets the same ring for buses (Appendix 1, 3.1.7), but only for a bus authorized for international passenger transport: it ties the ring to each vehicle's authorization, not to its type, and does not reach city buses. No maker's sheet declares that authorization, so the Andean ring caps no turn and has no list in `tests/eu_ring.rs`.

### Example

A vehicle from Steerline's library: the Hino 300 616 tipper, from Hino Australia's sheet.

```toml
# Example from Steerline's library: crates/steerline_engine/vehicles/ficha-camion-hino-300-616-tolva-2525.toml
id = "ficha-camion-hino-300-616-tolva-2525"
name = "Hino 300 616 tolva corta · batalla 2,525 m (Australia)"
class = "Camión"
max_steer = 0.6412926639894445
silueta = "camion"

[[units]]
length = 4.760000
width = 1.880000
height = { metres = 2.1, basis = "published", document = "Hino Motor Sales Australia · 300 Series Tipper Range (HSMY20BTGTIPPERRANGE-0225)", locator = "p. 2, 616 AT/MT 2525 STD TIPPER: «Overall height (OH)» 2,100" }
front_overhang = 0.980000
rear_overhang = 1.255000
corner_chamfer = 0.0

[units.steer_axle]
position = 0.980000
track = 1.400000
tyre_width = 0.185000

[units.rear_axle]
position = 3.505000
track = 1.435000
tyre_width = 0.445000

[[sources]]
document = "Hino Motor Sales Australia · 300 Series Tipper Range (HSMY20BTGTIPPERRANGE-0225)"
locator = "p. 2, 616 AT/MT 2525 STD TIPPER: «Overall length (OL)» 4,760, «Overall width (OW)» 1,880, «Wheelbase (WB)» 2,525, «Front Overhang (FOH)» 980, «Front Track (FT)» 1,400 y «Rear Track (RT)» 1,435"
variant = { OtherMarket = "Australia" }
fields = ["length","width","wheelbase","front_overhang","steer_axle.track","rear_axle.track"]

[[sources]]
document = "Hino Motor Sales Australia · 300 Series Tipper Range (HSMY20BTGTIPPERRANGE-0225)"
locator = "p. 2, 616 AT/MT 2525 STD TIPPER: «Overall length (OL)» 4,760, «Front Overhang (FOH)» 980 y «Wheelbase (WB)» 2,525"
variant = { OtherMarket = "Australia" }
fields = ["rear_overhang"]
derived = "Voladizo trasero = largo − voladizo delantero − batalla = 1255 mm. La ficha no publica esta cota por separado."

[[sources]]
document = "Hino Motor Sales Australia · 300 Series Tipper Range (HSMY20BTGTIPPERRANGE-0225)"
locator = "p. 2, 616 AT/MT 2525 STD TIPPER: «Wheels & Tyres» 185/85R16"
variant = { OtherMarket = "Australia" }
fields = ["steer_axle.tyre_width"]
derived = "Ancho nominal de sección de 185/85R16: 185 mm por neumático."

[[sources]]
document = "Hino Motor Sales Australia · 300 Series Tipper Range (HSMY20BTGTIPPERRANGE-0225)"
locator = "p. 2, 616 AT/MT 2525 STD TIPPER: «Wheels & Tyres» 185/85R16, «Overall width (OW)» 1,880 y «Rear Track (RT)» 1,435"
variant = { OtherMarket = "Australia" }
fields = ["rear_axle.tyre_width"]
derived = "Ruedas gemelas 185/85R16 (185 mm por neumático). Steerline representa el par por una sola huella en cada lado. Sin separación publicada, su ancho efectivo se aproxima por ancho total − trocha trasera = 445 mm. Se usa el ancho exterior de la carrocería como límite de la huella trasera."

[[sources]]
document = "Hino Motor Sales Australia · 300 Series Tipper Range (HSMY20BTGTIPPERRANGE-0225)"
locator = "p. 2, 616 AT/MT 2525 STD TIPPER: «Turning circle», «Kerb to Kerb» 9,600 (diámetro entre bordillos 9,6 m) y «Wall to Wall» 10,800 (diámetro entre paredes 10,8 m)"
variant = { OtherMarket = "Australia" }
fields = ["max_steer"]
derived = "Dato de ficha: diámetro entre bordillos 9,6 m, es decir, radio 4,8 m. La ficha no dice en qué punto del neumático se mide: se toma en el centro de la huella del neumático delantero exterior, a vía / 2 del eje del vehículo, donde lo miden ISO 7457, SAE J695 y el ensayo japonés, y es la lectura que gira más abierto (lado seguro). Dirección equivalente a baja velocidad: δ = atan(L / (sqrt(R² − L²) − d)), R = 4,8 m, L = 2,525 m, d = vía / 2 = 1,4 / 2 = 0,7 m. Resultado: 36,743363 grados. Con él, la esquina delantera exterior de la planta pasa a 5,565 m del centro de giro, por fuera de los 5,4 m del diámetro entre paredes."

[[sources]]
document = "Hino Motor Sales Australia · 300 Series Tipper Range (HSMY20BTGTIPPERRANGE-0225)"
locator = "p. 2, 616 AT/MT 2525 STD TIPPER"
variant = { OtherMarket = "Australia" }
fields = ["corner_chamfer"]
derived = "La planta de cálculo aproxima la carrocería sin espejos por un rectángulo exterior (chaflán 0)."
```

Its English name, for `en-US/steerline.ftl`:

```text
    .ficha-camion-hino-300-616-tolva-2525 = Hino 300 616 short tipper · wheelbase 2.525 m (Australia)
```

Its French name, for `fr-FR/steerline.ftl`:

```text
    .ficha-camion-hino-300-616-tolva-2525 = Hino 300 616 benne courte · empattement 2,525 m (Australie)
```

Its German name, for `de-DE/steerline.ftl`:

```text
    .ficha-camion-hino-300-616-tolva-2525 = Hino 300 616 kurzer Kipper · Radstand 2,525 m (Australien)
```

Its Italian name, for `it-IT/steerline.ftl`:

```text
    .ficha-camion-hino-300-616-tolva-2525 = Hino 300 616 ribaltabile corto · passo 2,525 m (Australia)
```

Its simplified Chinese name, for `zh-CN/steerline.ftl`:

```text
    .ficha-camion-hino-300-616-tolva-2525 = Hino 300 616 短厢自卸车 · 轴距 2.525 m (澳大利亚)
```

Its Japanese name, for `ja-JP/steerline.ftl`:

```text
    .ficha-camion-hino-300-616-tolva-2525 = Hino 300 616 ショートダンプ · 軸距 2.525 m (オーストラリア)
```

Its Korean name, for `ko-KR/steerline.ftl`:

```text
    .ficha-camion-hino-300-616-tolva-2525 = Hino 300 616 숏 덤프 · 축간거리 2.525 m (호주)
```

Its Brazilian Portuguese name, for `pt-BR/steerline.ftl`:

```text
    .ficha-camion-hino-300-616-tolva-2525 = Hino 300 616 basculante curto · distância entre eixos 2,525 m (Austrália)
```

Its Polish name, for `pl-PL/steerline.ftl`:

```text
    .ficha-camion-hino-300-616-tolva-2525 = Hino 300 616 krótka wywrotka · rozstaw osi 2,525 m (Australia)
```

Its Finnish name, for `fi-FI/steerline.ftl`:

```text
    .ficha-camion-hino-300-616-tolva-2525 = Hino 300 616, lyhyt kippilava · akseliväli 2,525 m (Australia)
```
