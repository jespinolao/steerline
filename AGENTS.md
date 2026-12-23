# AGENTS.md

Instructions for AI coding agents that work in this repository. People should start with [CONTRIBUTING.md](CONTRIBUTING.md).

## The project

Steerline is a native swept-path plugin for Open CAD Studio (OCS). It draws the area a vehicle sweeps as it turns, computed from the vehicle's real dimensions.

- **`crates/steerline_engine`** holds:
  - the geometry;
  - the vehicle library (`vehicles/*.toml`);
  - the 2D views;
  - the 3D models, built from the shape sheets in `models3d/*.toml`.
- **`crates/steerline_plugin`** holds:
  - the OCS commands, dialogs and ribbon;
  - the interface text, in eleven catalogs: `locales/es-ES/steerline.ftl`, the original, and its translations `locales/en-US/steerline.ftl`, `locales/fr-FR/steerline.ftl`, `locales/de-DE/steerline.ftl`, `locales/it-IT/steerline.ftl`, `locales/zh-CN/steerline.ftl` (simplified Chinese), `locales/ja-JP/steerline.ftl`, `locales/ko-KR/steerline.ftl`, `locales/pt-BR/steerline.ftl` (Brazilian Portuguese), `locales/pl-PL/steerline.ftl` and `locales/fi-FI/steerline.ftl`.
- **Versions:**
  - the plugin is built for OCS 2026.52, plugin API 81;
  - `plugin.toml` holds the plugin id, `cl.steerline`, its `api_version` and its `wire_schema`, the transport schema of that OCS;
  - Rust is pinned in `rust-toolchain.toml`.
- **The user guide** is in Spanish, `docs/guia.md`, the original, and in English, `docs/guide.md`:
  - any change to one also goes to the other;
  - the English guide names buttons, dialogs, fields, options and prompts with the exact text of `locales/en-US/steerline.ftl`.

## Before you finish

Run these from the repository root. All three must pass:

```text
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

## Vehicle data

`docs/contributing/vehicle-prompt.md` is the specification of a vehicle file. In short:

- **Sources.** Every value is backed by a `[[sources]]` entry, with:
  - `document`: the maker or publisher, the title, and the edition, date or code;
  - a `locator` with the page, table, figure or row;
  - `variant`;
  - `fields`.

  The vehicle stamp draws the vehicle's name and its first source's `document` as text in the drawing, and drawing fonts may lack CJK glyphs, which print as boxes. So the `name` and the first source's `document` are in Latin script, with no letters beyond basic Latin and the accented letters of the interface's Latin-script languages (Spanish, French, German, Italian, Portuguese, Polish and Finnish): a title in another script is romanized there without macrons («Doro Kozorei», «Shuyo shogen-hyo»), and its native title goes in that source's `locator` or in a later source. For the same reason, under a Chinese, Japanese or Korean interface Steerline draws in English (see «Interface text»). `drawn_texts_use_latin_script`, in `crates/steerline_plugin/src/stamp.rs`, checks every drawn text of the library in every language: the stamp's lines, the category and standard names, and the profile's friction line.
- **No links.** A source never carries a link, and never names where a copy of the document was found.
- **Derived values.** A value that is calculated or assumed gives its rule and its calculation in `derived`, in Spanish, with a decimal comma.
- **Which sources.** Only official documents count: manufacturers' published sheets, manuals, price lists and press technical specifications; published standards and design manuals; government documents. Blogs, reviews, magazines, trade press, forums, Wikipedia, course notes, photos and a dealer's own text do not. The manufacturer's original sheet comes first. A third party's copy counts only when it is the manufacturer's sheet itself, and it is then cited as the manufacturer's sheet.
- **TfL's table.** The table of London buses in TfL's *Accessible Bus Stop Design Guidance* (2017, Appendix A) is a cross-check only. By a declared exception, it gives the turning circle of the Wrightbus StreetDeck and New Routemaster, whose makers publish none, read at the body (`BODY_ONLY`); their dimensions come from their own documents.
- **Photos.** The one exception to photos: a measurement on an image the maker itself published (in its brochure, press kit, sheet or site) is a derived value, whose `derived` names the image, the known dimension used as scale and the rounding to the safe side. A third party's photo does not count.
- **Nothing invented.** Never invent a value.
- **The safe side.** Never make a footprint or a height smaller than the real one. Between two possible values, take the larger, or the smaller steering angle.
- **The DNIT's figures.** By the maintainer's decision (2026-12-09), and as an exception to the safe side, the O, the OR and the three B-trains (BT7, BT9, BTL) of the DNIT's *Manual de projeto geométrico de travessias urbanas* (IPR 740, 2010) keep a footprint smaller than their figures'. Like the other DNIT vehicles, they turn at the angle of their published radius of the outer front wheel, with their wheels at the body side, and in the 180° turn no angle up to the RED's brings their inner path to the figure's: the model passes up to 1,51 m outside it, and the O's outer path 0,26 m inside its figure's. No other vehicle gets this exception. `INNER_UNREACHED` and `OUTER_UNREACHED`, in `tests/dnit.rs`, keep each gap in sight.
- **Where a standard's own figures disagree.** A design vehicle takes its standard's dimensions and the smaller of the angles its figures give. So the VGU's tanker sweeps 4,95 m, 0,55 m less than the 5,5 m printed: that width is the sweep of its 42,5° turn, rounded up, whose corner passes inside the printed radius. And in the 180° turn of the WR-D-31-1, two trucks and two buses keep their inner path 0,09 to 0,48 m outside the printed corridor, though they sweep its full width, to 5 cm. And the N100's modular train (MVT) turns on the 13,5 m of its table, though the corner of the standard's own turning curve passes at 13,0 m: in the 180° turn it sweeps 0,40 m less than that curve. And the inner path of two vehicles passes outside the printed one, whose figure's radii do not come from one steering angle: 0,30 m on Kenya's bus (DV2) and 0,33 m on Hong Kong's container vehicle. `NARROWER`, in `tests/vgu.rs`, `CORRIDORS`, in `tests/wrd31.rs`, `MODULAR_TRAIN_NARROWER`, in `tests/n100.rs`, `BUS_INNER_UNREACHED`, in `tests/rdm13.rs`, and `CONTAINER_INNER_UNREACHED`, in `tests/tpdm.rs`, keep each gap in sight.
- **Axles a standard draws without dimensioning.** By the maintainer's decision (2026-12-22), they are read to scale on the standard's own drawing, with the printed dimension used as scale in `derived`. Where the drawing is only a diagram, whose axles do not give the turning circles it prints, they come from those circles, as on the Daimler Fleetline of Hong Kong's TPDM.
- **Rounded fronts.** A wall-to-wall diameter, a radius of the outer front corner and the ring's 12,50 m are traced by the real bus's outermost front point, which a rounded front puts inside the plan's square corner: the square corner on such a figure turns tighter than the bus. When the maker's own figures (a second circle, a ring width, an inner radius) or its own plan drawing give the radius ρ of the front corners, take it as a derived value, rounded up to the centimetre, and put the corners' arc on the figure: δ = atan(L / (√((R − ρ)² − (L + a − ρ)²) − w / 2 + ρ)). Then list the vehicle in `FRONT_CORNERS` in `tests/common/front_corners.rs`, with ρ and how a source locator quotes the figure it comes from. Without such figures, keep the square corner (ρ = 0), and say in `derived`, in degrees, how much smaller the real angle may be. ρ only places that point: the swept outline keeps its square corners.
- **Heights.** A manufacturer's vehicle takes its height from its own sheet: `basis = "published"`, with the sheet's page or table in `locator`.
- **Design vehicles without a height.** By the maintainer's rule (2026-12-21), a design vehicle whose standard gives no height takes, never above the legal maximum:
  - the height of the tallest common vehicle of its class sold or used in that country, from its maker's or bodybuilder's official sheet, rounded up to the centimetre;
  - without a readable sheet, the height that an official design document of that country or region prints for a design vehicle of the same class, rounded up to the centimetre;
  - only without either, the legal maximum.

  If the standard's own drawing, read to scale, shows the vehicle higher, that reading governs, rounded up to the centimetre: `basis = "design"`, with the drawing and the printed dimension used as scale in `derived`. A height taken from another vehicle or document is `basis = "reference"`, with its rule in `derived`. A user who needs the legal maximum creates a custom vehicle («Crear vehículo»).

  Two vehicles take a height above the one their standard prints, which is that of a low sedan, because their class includes sport utility vehicles and vans: AASHTO's P (1,30 m printed) takes the Chevrolet Suburban's, and Kenya's DV1 (1,3 m printed), the Toyota Land Cruiser 78's. They are `basis = "reference"`.
- **The legal ring (EU, GB, Korea, China and Australia).** A maker's bus homologated in the EU turns within an outer radius of 12,50 m and an inner radius of 5,30 m (Directive 96/53/EC, Annex I, point 1.5; Implementing Regulation (EU) 2021/535, Annex XIII; UN Regulation No 107, Annex 11, §3.4). So does one type-approved in Great Britain, which keeps the same ring (Road Vehicles (Construction and Use) Regulations 1986, SI 1986/1078, reg. 13; the GB version of Regulation (EU) No 1230/2012, Annex I, Part B, point 7), and so does a bus (승합자동차) type-approved in Korea, through a full turn, with its swing-out on entry limited to 0,6 m (자동차 및 자동차부품의 성능과 기준에 관한 규칙, art. 9 ②; 자동차 및 자동차부품의 성능과 기준 시행세칙, annex 2, n.º 24). China sets the same ring for every motor vehicle, a 车辆通道圆 of 25 000 mm outer and 10 600 mm inner diameter (GB 1589-2016, 4.4.1, measured by its annex B; the GB 1589-2026 replaces it from 2027-07-01): it applies to a bus whose own sheet is Chinese, not to one read from an export sheet. The ring caps the safe side of the turn:
  - if the safe-side reading of an ambiguous published diameter puts the outermost front point (see «Rounded fronts») beyond 12,50 m, cap the turn so that point passes on 12,50 m, the smaller angle (reading the diameter at the body gives a larger one), and say so in `derived`;
  - if only the plan's square corner goes beyond 12,50 m, and the arc of a rounded front whose ρ the maker's own figures or plan drawing give stays on or inside it, the ring does not cap the turn: the bus goes in `RING_INSIDE` (see «Adding a vehicle to the library», step 3);
  - the ring never moves a dimension: a value measured on the maker's drawing, such as an articulation, stays at its measurement rounded to the safe side.

  Such a bus goes in `EU_TYPE_APPROVED` in `tests/eu_ring.rs`, which checks the ring; type-approved in Great Britain, in `GB_TYPE_APPROVED`, in Korea, in `KR_TYPE_APPROVED`, and in China, in `CN_TYPE_APPROVED`. A source of its `max_steer` cites the documents of its ring: the EU's three, the two of Great Britain or of Korea, or China's GB 1589. The test checks the two circles, not the swing-out. If its model comes inside 5,30 m only because of a measured value (guided on 12,50 m by a square corner where ρ is not known, the model turns tighter than the real bus's rounded front), it also goes in `MEASURED_INSIDE`, which checks only the outer circle; say so in `derived`. The design vehicles of the standards are exempt.

  Australia sets a circle for every vehicle: 25 m in diameter in either direction, measured at «the extreme outer edge of the tyre track at ground level» (Vehicle Standard (Australian Design Rule 43/04 – Vehicle Configuration and Dimensions) 2006, cl. 5.1). It caps the safe side of a road vehicle whose own sheet is Australian: if a reading puts the outer edge of the outer front tyre beyond 12,50 m, cap the turn so that edge passes on 12,50 m, and say so in `derived`. Such a capped vehicle would go in a list of its own in `tests/published_radius.rs`, measured at the tyre's outer edge, not at the front as `RING_CAP` is, created with the first one. `tests/adr_43.rs` checks the circle on every road vehicle with an Australian sheet, listed in `AU_SHEETS`. An off-road machine, such as a mining truck, is outside ADR 43/04: it goes in `OFF_ROAD`, with its reason. An articulated bus also turns within a ring of 12 m outer and 5,3 m inner radius (cl. 5.2): one type-approved in Australia would go in a list `AU_TYPE_APPROVED` in `tests/eu_ring.rs`, with those radii, also created with the first one. The library needs neither list today.

To run the library's checks on one file, given by a path from the repository root or a full path:

```text
STEERLINE_VEHICLE_FILE=<file> cargo test -p steerline_engine --test contributing -- --ignored
```

## Adding a vehicle to the library

Paths below are inside `crates/steerline_engine/`, except those that start with `crates/` or `docs/`, which are from the repository root.

1. **The file.** Add `vehicles/<id>.toml`, then register it in `src/library.rs`, in one of these arrays:
   - `BUILTIN_FILES`, for the design vehicles of standards, and three city buses (Yutong E9 and E12, Mercedes-Benz O500U);
   - `COMMERCIAL_FILES`, for commercial vehicles;
   - `SPECIAL_FILES`, for machinery and other special vehicles.

   The arrays have a fixed length: raise it by one.
2. **The translated names.** Add them to the `vehicle` message of the ten translations: `crates/steerline_plugin/locales/en-US/steerline.ftl`, `fr-FR/steerline.ftl`, `de-DE/steerline.ftl`, `it-IT/steerline.ftl`, `zh-CN/steerline.ftl`, `ja-JP/steerline.ftl`, `ko-KR/steerline.ftl`, `pt-BR/steerline.ftl`, `pl-PL/steerline.ftl` and `fi-FI/steerline.ftl`. They translate the file's `name`, which is the Spanish one: the make and model stay as they are, English, Chinese, Japanese and Korean write decimals with a point, and French, German, Italian, Portuguese, Polish and Finnish with a comma. Chinese, Japanese and Korean names keep the Spanish name's « · » and its ASCII parentheses, never full-width ones. A market that the `market` message of those files does not have yet needs its name there too.
3. **The published turning radius.** Add it to `PUBLISHED` in `tests/published_radius.rs`, quoted as the vehicle's `locator` quotes it. Then add it to the list that matches how the sheet measures its radius:
   - `WALL`, when the wall-to-wall diameter, or a radius of the outer front corner, governs: the outermost front point (see «Rounded fronts») passes on it, and the angle calculated from it is the smaller one;
   - `CLEARANCE`, when the sheet also gives a wall-to-wall (clearance) diameter that does not govern: the outermost front point must pass on it or outside it;
   - `AT_TYRE_CENTRE`, when the radius is measured at the centre of the outer front tyre's contact (ISO 7457, SAE J695, the Japanese type test), or the sheet does not say where on the tyre, as most kerb-to-kerb and turning-radius figures. Only a sheet that says it measures at the tyre's outer edge, and the design vehicles of the standards, stay out of it, with two exceptions: Japan's design vehicles (道路構造令), whose ordinance does not say where it measures, are read where the 保安基準, art. 6, measures every vehicle's turning radius; and Korea's (도로구조규칙), whose 해설 says it measures at the centre of the outer front wheel.
   - `AT_STEER_AXLE_CENTRE`, when the document says the radius is measured at the centre of the steering axle, as Spain's *Guía de nudos viarios* does for its design vehicles, China's JTG D20 for its own (Rc, 车轴中心转弯半径), and Finland's guide of intersections (Väyläviraston ohjeita 6/2026, «etuakselin keskelle») for its own: the angle is asin(L / R), and the test `the_centre_of_the_steering_axle_turns_on_the_published_radius` puts that centre on R.
   - `BODY_ONLY`, when the sheet's only figure is traced by the body, as Menarini's «diametro minimo di volta tra muri», or is read there by the maintainers' decision, as Alexander Dennis's «Turning radius», whose published axle stops and «swept turning circle» point to the body, and TfL's turning circle of the StreetDeck and the New Routemaster, or is the radius of a design vehicle whose standard says that the body traces it, as Norway's N100, or shows it, by its drawings or by the swept widths it prints, as New Zealand's RTS 18 and Sweden's VGU: the angle is the wall-to-wall one, and the outermost front point (see «Rounded fronts») passes on R, or outside it when an axle stop gives a smaller angle (`AXLE_STOP`). With a square corner (ρ = 0), the plan's corner passes outside the real bus's rounded front, so the wall-to-wall angle comes out slightly larger than the real one: say so in `derived`. A design vehicle's square corners are its own.
   - `DESIGN_ANGLE`, besides the list of its radius, for a design vehicle whose standard gives the angle of the front wheels its turns are computed with, as Sweden's VGU: 42,5° for its rigid vehicles and 33°, normal driving, for its articulated ones. `max_steer` never exceeds that angle: a rigid vehicle takes the smaller of it and the one its printed radius asks for, and an articulated one takes the standard's angle. A source of `max_steer` quotes it. Where it governs a vehicle read at the body (`BODY_ONLY`), its printed radius is passed on or outside, never inside; the printed radius of the others is that of another turn (`OWN_TEST`).
   - `NO_RADIUS`, besides `DESIGN_ANGLE`, for a design vehicle whose standard prints that angle and no turning radius, as Denmark's Vejregler: `max_steer` is the printed angle, the smaller one where it is printed in two units, and rounded down. It stays out of `PUBLISHED`.
   - `OWN_TEST`, when the printed radius is not that of the outermost front point, nor of a wheel, at full lock, as the VGU's combinations, whose radius is that of a turn with their inner side on 10,0 m, or its ladder truck, whose ladder reaches ahead of the corner that traces it: a test of its own checks the figure, and the vehicle goes in no other list of readings.
   - `AXLE_STOP`, for every bus whose own sheet names the ZF RL 82 EC front axle, with how the source of its front axle quotes that sheet naming it: by the maintainer's decision (2026-12-02), its turn never goes beyond the stop Daimler publishes for that axle on its Citaro sheet, 53° at the inner wheel and 46° at the outer, taken as their equivalent angle, cot δ = (cot δo + cot δi) / 2, as the library converts a published pair of wheel angles: 49,317°, rounded down to six decimals. `max_steer` is the smaller of the bus's reading and that cap. A source of `max_steer` cites the stop from the Citaro sheet, and its `derived` gives the calculation; on another maker's bus, it also says the cap is a value derived from another maker's sheet for the same axle. Where the cap governs, the published figures are passed on or outside, never inside. A bus whose own sheet does not name the axle gets no cap.
   - `RING_CAP`, for a bus homologated in the EU, or type-approved in Great Britain, Korea or China, whose turn the legal ring caps (see «Vehicle data»): its outermost front point passes on R = 12,50 m, and the published diameter, read at the body, passes inside it.
   - `RING_INSIDE`, for such a bus whose safe-side reading would put the plan's square corner beyond the legal ring, while the arc of its rounded front (`FRONT_CORNERS`) stays on or inside 12,50 m: its turn is not capped, its published radius is read at the tyre (`AT_TYRE_CENTRE`), and the test checks that the arc passes within R = 12,50 m and the square corner beyond it.

   If the radius test fails, check the source and the list first. Change `max_steer` only to correct its own calculation, never to make the test pass.
4. **The drawings.**
   - Write the vehicle's 3D shape sheet in `models3d/`; its side view is drawn from that 3D model.
   - `src/plan_view/models.rs` lists the vehicles that have a plan drawing of their own, and `front_group` and `rear_group` in `src/side_view.rs` place the drawn wheels of a double or triple axle. In the side view, only the Unimog keeps a drawing of its own, in `src/side_view/unimog.rs`, until it has a shape sheet.
5. **The counts.** Update the number of library vehicles in `tests/library.rs`, `src/model_3d.rs` and `src/side_view.rs`.
6. **The documents.**
   - Describe the vehicle and its sources in the matching `docs/fuentes-*.md`, or in the matching file under `docs/fichas-*/` when its family already has its sources there.
   - Add its height to `docs/alturas-vehiculos.md`.
   - Update the number of design vehicles, or the number of manufacturers' vehicles, in the countries and standards section of `README.md` and its ten translations in `docs/readme/`.
   - Add its lock-to-lock time to `docs/fuentes-tope-a-tope.md`. A maker's lock-to-lock time, or the one a standard gives for its own vehicles, also goes in `BY_ID` in `src/lock_to_lock.rs`; the other design vehicles go there with `STANDARD`.

For example, registering a copy of a car under a new id, and changing nothing else, made `cargo test --workspace` fail in these tests:
- in `src/model_3d.rs`: `catalogue_has_3d_geometry_at_every_documented_height` and `only_sedans_have_a_trunk_step`;
- in `src/side_view.rs`: `every_library_vehicle_has_drawable_geometry_in_metres`, `the_manufacturer_models_have_their_own_side_view`, `the_single_unit_manufacturer_views_preserve_dimensions_axles_and_vector_detail` and `the_library_side_views_come_from_their_3d_models`;
- `builtin_ids_are_unique_and_none_is_dropped`, in `tests/library.rs`;
- `every_builtin_has_its_published_radius_checked`, in `tests/published_radius.rs`;
- `every_included_vehicle_has_its_name_in_every_language`, in `crates/steerline_plugin/src/names.rs`.

Each failure names what is missing. Fill it in from the vehicle's sources; never copy a value from a test's output.

## 3D shape sheets

- **The specification.** `docs/contributing/3d-shape-prompt.md` says how to write a sheet. [`docs/modelos-3d.md`](docs/modelos-3d.md), in Spanish, details the car fields.
- **The sheets.** They live in `crates/steerline_engine/models3d/`, one per vehicle. `build.rs` includes every file in that folder.
- **The model.** It stays within the vehicle's length, width and height.
- **No reference.** A sheet records no reference for its shape: its dimensions come from the vehicle file. Only its `paint_note` names where its colour comes from.
- **The review.** Check a sheet with `dump_models_3d` and `tools/render_modelos_3d.py`.

## Maintainer tools

Development tools, not part of the plugin. The Python renderers need Python 3 with Pillow (`render_barrido_3d.py` also numpy); each script's header has its usage.

- `crates/steerline_engine/examples/dump_views_2d.rs`, with `tools/render_vistas_2d.py`: writes the aligned plan view and the side view of library vehicles to JSON, and draws review images of them.
- `crates/steerline_engine/examples/demo_barrido.rs`, with `tools/render_barrido_2d.py`, `tools/render_barrido_3d.py` and `tools/plano_dxf.py`: the pipeline of the animated demos `docs/readme/img/barrido-2d.gif` and `barrido-3d.gif`, which the announcement in the OCS forum shows. The example drives a vehicle through a list of clicks and writes what the engine computes to JSON; the two renderers animate it over a DXF street plan in 2D and 3D. `plano_dxf.py` is not run on its own: it is the module the renderers import to read the plan (standard library only). The renderers take the plan as an input; no plan is in the repository.
- `tools/avisos_terceros.py`: writes a release's third-party licence notices, `target/THIRD-PARTY-NOTICES.md` and `target/THIRD-PARTY-NOTICES-rust-std.html`, from the crates the compiled plugin links. Standard library only (Python 3.10 or later). `docs/guia.md` lists what a release package holds.

## Interface text

- **The eleven catalogs.** Every string the user sees lives in the eleven `.ftl` files (`es-ES`, `en-US`, `fr-FR`, `de-DE`, `it-IT`, `zh-CN`, `ja-JP`, `ko-KR`, `pt-BR`, `pl-PL` and `fi-FI`), with the same message ids, attributes and values. The vehicle and market names are only in the ten translations: Spanish reads them from the vehicle files. Tests check the parity, and flag any user text left in the code.
- **Short text only.** The interface shows short prompts, errors, labels, option names and the commands list (the «Comandos» dialog). It shows no explanatory messages, notes or summaries.
- **Decimals.** Spanish, French, German, Italian, Portuguese, Polish and Finnish text write decimals with a comma; English, Chinese, Japanese and Korean, with a point.
- **What is drawn.** Chinese, Japanese and Korean are not written in Latin script, and drawing fonts may lack their glyphs. Under those interfaces, every text Steerline draws (the stamp, the speed profile, the templates' labels and the vehicle's name) is in English: it is built inside `i18n::drawing`. Their catalogs still translate those messages. The dialogs, prompts, ribbon and commands list are in the language itself. A new language written in Latin script draws in its own when OCS's drawing fonts have its letters: check them in `standard.lff` and `unicode.lff`, in OCS's `assets/fonts`, and add its alphabet to `INTERFACE_ALPHABETS`, in `crates/steerline_plugin/src/stamp.rs`.
- **Terminology.** French follows the Cerema and Sétra guides (épure de giration, empattement, porte-à-faux, rayon de braquage, dévers, frottement transversal). German follows the FGSV glossary BBSV 2020 (Schleppkurve, Hüllkurve, Spurkreis, Hüllkreis, Radstand, Überhang, Spurweite, Lenkeinschlag, Querneigung, Seitenreibungsbeiwert); Wendekreis is the outer diameter at full lock, never a radius or the circle of a turn (Kurvenkreis). Italian follows the Italian decrees (DM 5/11/2001 and DM 19/4/2006, Codice della strada art. 61, DPR 495/1992 art. 217: traiettoria, fascia d'ingombro, raggio esterno and interno, aderenza trasversale, pendenza trasversale, autosnodato, autoarticolato, autotreno, trattore stradale) and the makers' sheets (passo, sbalzo, volta); in the decrees «carreggiata» is the roadway, so a vehicle's track is always «carreggiata dell'asse». Chinese follows JTG D20-2017, CJJ 37-2012, GB 1589-2016 and GB 7258-2017 (前悬, 后悬, 轴距, 轮距, 最小转弯半径, 超高, 铰接点): the turning path is «车辆转向行驶轨迹», as in CJJ 37, because «行驶轨迹» alone is a trailer's straight-line stability in GB 7258; the side friction factor is «横向力系数» with its symbol f, because the same words also name a pavement's measured skid resistance. Japanese follows 道路構造令 and its 解説, 道路運送車両の保安基準 and 審査事務規程 (軸距, 輪距, 前端オーバハング, 後端オーバハング, 最小回転半径, かじ取角度, 片勾配, 横すべり摩擦係数): never «ホイールベース» or «トレッド». Korean has two official vocabularies for a vehicle's dimensions and uses one throughout, that of 자동차 및 자동차부품의 성능과 기준에 관한 규칙 (최소회전반경, 축간거리, 윤거, 조향각도, and 오버행, the current spelling of its 오우버행), never the road rules' 최소회전 반지름 or 앞내민길이; the road's terms come from 도로의 구조·시설 기준에 관한 규칙 and its 해설 (회전궤적, 편경사, 횡방향미끄럼마찰계수). «내륜차» has no official source, so it is not used. Brazilian Portuguese follows CONTRAN Resolution 882/2021 and the DNIT and DNER manuals, whose term wins wherever another source differs (desenho de arraste e varredura, veículo de projeto, distância entre eixos, balanço dianteiro and traseiro, raio de giro, superelevação, atrito transversal, caminhão-trator, semirreboque, reboque, engate); where they have none, it follows the state road departments (trajetória de giro, gabarito de giro), a federal bus specification (esterçamento máximo) and the makers' sheets (bitola). The swept path is «arraste e varredura», as in CONTRAN 882, never «varredura» alone, which is OCS's SWEEP command, nor «arraste» alone, which is the rear wheels' offtracking. A file is «arquivo», never Portugal's «ficheiro», and a kerb is «meio-fio», never «guia», which is also a tab of OCS's ribbon. Polish follows the road guidelines WR-D-31-1, WR-D-31-3, WR-D-22-2 and WR-D-24-2, whose term wins wherever another source differs (korytarz ruchu, trajektoria, pojazd miarodajny, promień skrętu, rozstaw osi, zwis przedni, pochylenie poprzeczne, tarcie poprzeczne); then the vehicle regulation, Dz.U. 2024 poz. 502, and the road traffic act, Prawo o ruchu drogowym (zwis tylny, rozstaw kół, układ kierowniczy, oś kierowana, grupa osi, sprzęg, ciągnik siodłowy, naczepa, przyczepa); then the makers' Polish sheets (kąt skrętu kół, od oporu do oporu, kąt w przegubie, sterowanie burtowe). «Kąt skrętu» alone is the angle of the turn, never the wheels', and the steering system is «układ kierowniczy», never «skręt». The line driven is «trajektoria», the word of the guidelines' definition of «korytarz ruchu», never «ścieżka», and a corner turn is «skręt na skrzyżowaniu», never «narożnik»: in OCS those two are the path of a file or an array and the corner of a rectangle. Finnish follows the road guides Väyläviraston ohjeita 6/2026 (ajoura, ajolinja, ajouramalli, mitoitusajoneuvo, kääntösäde, kääntymiskulma) and 22/2020 (ulkosäde, sisäsäde), and Liikenneviraston ohjeita 30/2013 (sivukaltevuus, sivukitkakerroin); then the Road Traffic Act 729/2018 (teli, ohjaava akseli, vetoauto, runko-ohjaus), Traficom's explanatory memorandum of 25 May 2020 on vehicle combinations (B-linkki, A-tupla, AB-tupla, B-tripla) and the Finnish text of Regulation (EU) No 1230/2012 (akseliväli, etuylitys, takaylitys, raideleveys, kytkentäkohta) and of UN Regulation No 79 (ohjauskulma, ohjausaika, ääriasento). None of them names the angle between two units: it is «nivelkulma», as in the University of Oulu's report of 20 August 2018 on timber combinations (HCT-puutavarayhdistelmien stabiliteettivertailu ja mitoitustarkastelu). The swept path is «ajoura», never «pyyhkäisy», which is OCS's SWEEP command and, in Regulation 1230/2012, a vehicle's rear swing-out; «ajolinja» is only the line driven. Reverse is «peruutusajo», because «Peruuta» is Cancel, and a standard is «standardi», because «ohje» is Help.
- **Untranslated.** Command names (`STLN …`), layer names (`STEERLINE-…`) and source citations are not translated.

## Repository rules

- **No third-party files or links.** Never add PDFs, photos or other files from manufacturers or other third parties, and never link to them: name the document, its table and page.
- **Tests.** They use synthetic drawings only.
- **Scope.** Write about Steerline, Open CAD Studio and the sources you cite, and include no personal data.
- **Language.** Follow the language of the file you edit. Code comments and `docs/*.md` are mostly in Spanish; the contributor instructions (this file, `CONTRIBUTING.md`, `docs/contributing/`) are in English. Commit messages are in English.
