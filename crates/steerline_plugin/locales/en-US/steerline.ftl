# Steerline in English, translated from the Spanish catalog (es-ES), which is
# the original. English is also the fallback: any language Steerline does not
# have shows English, as Open CAD Studio does.
#
# Keys (left of «=») are never translated, nor are command names
# (STLN …), layer names (STEERLINE-…) or record names. Keep every
# { $value } with the same name. Numbers arrive already written, with the
# language's decimal separator.

## The plugin

plugin =
    .description = Vehicle swept paths: the area buses and trucks sweep over the plan.

## Common texts

common =
    .ok = OK
    .close = Close
    .cancel = Cancel
    .point-not-valid = The point is not valid.
    .pick-an-entity = Select an entity of a path.
    .pick-the-path = Select the path:

## The ribbon: groups and buttons. A line break splits a label in two.

ribbon =
    .vehicle = Vehicle
    .library = Library
    .create-vehicle =
        Create
        vehicle
    .path = Path
    .drive = Drive
    .follow =
        Follow
        line
    .continue = Continue
    .continue-as-new = Continue as new
    .copy-and-continue = Copy and continue
    .corner = Corner
    .free = Free
    .straight = Straight
    .arc = Arc
    .reverse = Reverse
    .edit = Edit
    .remove-segment = Remove segment
    .change-vehicle =
        Change
        vehicle
    .uncouple = Uncouple
    .couple = Couple
    .sheet = Sheet
    .simulate = Simulate
    .profile = Profile
    .clearance = Clearance
    .view-3d = 3D view
    .delete = Delete
    .settings = Settings
    .commands = Commands

## The command line

commands =
    .extra-word = Unexpected "{ $word }".
    .unknown = Unknown command: { $command }.
    .action = Action <DRIVE>:
    .vehicle-id = Vehicle id <none>:

## The "Steerline commands" dialog (STLN COMMANDS): what each command does,
## in one line. The plugin adds the command, untranslated.

help =
    .ask = Asks for the action; Enter drives.
    .drive = Drives the current vehicle over the plan.
    .follow = Drives the current vehicle along a line already drawn.
    .continue = Continues a path from where it ended.
    .continue-new = New path from the end of another, which stays as it is.
    .copy = Duplicates a path and continues the copy.
    .edit = Changes the clicks of a path.
    .remove-segment = Removes the last segment of a drawn path.
    .change-vehicle = Redoes a path with that vehicle or with one from the library.
    .uncouple = Leaves the trailer at a point and goes on with the tractor only.
    .couple = Recouples the trailer of an uncoupled path.
    .free = Default mode: the vehicle follows the cursor.
    .straight = While driving, each point keeps the current heading.
    .arc = Fixed-radius arc; the point sets its angle.
    .reverse = While driving, switches between reverse and forward.
    .steering = Advanced setting: turning radius of Free and Arc.
    .sheet = Vehicle sheet next to the path.
    .simulate = Simulates a path at a speed and draws it on top.
    .profile = Operating speed along a path.
    .clearance = Marks where a path touches curbs or obstacles.
    .view-3d = Shows or hides the 3D vehicles on the path.
    .template = Standard turn of the vehicle, with its radii labeled.
    .corner = Turn of any angle with entry, exit and labels.
    .style = Color, linetype, lineweight and fill of the paths.
    .delete = Removes a drawn path.
    .library = Lists the vehicles or sets the current one.
    .custom = Defines a custom vehicle from that vehicle or the current one.
    .settings = Drawing units, side friction standard and path style.
    .commands = Lists these commands.

commands-dialog =
    .title = Steerline commands
    .prompt = Close the "Steerline commands" dialog:

## The current vehicle and the drive in progress

steerline =
    .no-drive = There is no drive in progress.
    .other-drawing = The drive was in another drawing.
    .not-found-with-rejected = { $error } Custom vehicles rejected: { $reasons }
    .no-such-vehicle = There is no vehicle with id "{ $id }".
    .rejected = Custom vehicle rejected: { $reason }
    .current-vehicle-missing = The current vehicle "{ $id }" is not found.

## STLN FINISH

mailbox =
    .nothing = Steerline has nothing to finish.
    .superseded = Nothing was drawn: another command started first.
    .other-drawing = Nothing was drawn: the path was in another drawing.

## What is remembered between sessions

remember =
    .not-saved = The current vehicle could not be remembered in { $path }.

## Drawing units: the names OCS uses (its en-US catalog)

units =
    .from-drawing = From the drawing
    .millimeters = Millimeters
    .centimeters = Centimeters
    .meters = Meters
    .kilometers = Kilometers
    .inches = Inches
    .feet = Feet
    .miles = Miles
    .yards = Yards

## Why a saved record cannot be read (settings or style)

record =
    .unknown-format = it has an unknown format
    .cut-or-invalid = its text is cut off or not valid
    .newer = it was saved by a newer Steerline (format { $version }; this version reads up to { $known })
    .missing-data = a value is missing or not in the expected format
    .no-version = it does not state its version

## Where the height of a unit comes from

height =
    .published = manufacturer
    .design = standard
    .reference = reference
    .declared = declared
    .no-source = no source

## STLN SETTINGS and STLN STYLE: the dialog, with its three
## sections

settings =
    .title = Steerline settings
    .units = Units
    .drawing-units = Drawing units:
    .standard = Standard
    .side-friction-table = Side friction table:
    .style = Style
    .prompt = Complete the "Steerline settings" dialog:

## The side friction standard: its name in the Settings list, its short name
## in the dialogs' note, the sheet and the profile, and the error for a table
## saved by a newer version. Standard names are not translated.

standard =
    .mop = MOP (Chile)
    .aashto = AASHTO (USA)
    .es-3-1-ic = Norma 3.1-IC (Spain)
    .fr-setra-2006 = Sétra 2006, confort (France)
    .it-dm-2001-extraurbane = DM 2001 extraurbane (Italy)
    .it-dm-2001-urbane = DM 2001 urbane (Italy)
    .jp-kozorei = Kozorei (Japan)
    .kr-gujo = Gujo Gyuchik (Korea)
    .cn-cjj-37 = CJJ 37-2012 (China)
    .mx-nom-004 = NOM-004-SEDATU-2023 (Mexico)
    .mx-sct-2018 = SCT 2018, intersecciones (Mexico)
    .pe-dg-2018 = DG-2018 (Peru)
    .br-dner-1999 = DNER 1999 (Brazil)
    .au-mrwa-2026 = MRWA 2026 (Western Australia)
    .au-austroads-2026 = Austroads 2026 (Australia)
    .se-vgu-2024 = VGU 2024 (Sweden)
    .fi-lo-30 = LO 30/2013 (Finland)
    .pl-wr-d-24 = WR-D-24-2 (Poland)
    .no-v120 = N-V120 (Norway)
    .tw-motc-2026 = MOTC 2026 (Taiwan)
    .dk-vejregler-2023 = Vejregler 2023 (Denmark)
    .ca-bc-moti-2019 = BC MoTI 2019 (Canada)
    .ke-rdm-2025 = RDM 1.3 (Kenya)
    .py-mopc-2019 = MOPC 2019 (Paraguay)
    .id-pdgj-2021 = PDGJ 2021 (Indonesia)
    .il-hanchayot-2020 = Hanchayot 2020 (Israel)
    .za-red-book-2000 = Red Book 2000 (South Africa)
    .gh-rdg-2023 = RDG 2023 (Ghana)
    .hn-soptravi-1996 = SOPTRAVI 1996 (Honduras)
    .am-hhshn-2022 = HHShN 32-01 (Armenia)
    .mz-ane-2019 = ANE 2019 (Mozambique)
    .us-ca-hdm-2023 = HDM 2023 (California)
    .tz-rgdm-2011 = RGDM 2011 (Tanzania)
    .zm-rda-2019 = RDA 2019 (Zambia)
    .mw-lvrm-2020 = LVRM 2020 (Malawi)
    .et-era-2013 = ERA 2013 (Ethiopia)
    .ss-mrb-2013 = MRB 2013 unpaved (South Sudan)
    .mop-short = MOP
    .aashto-short = AASHTO
    .es-3-1-ic-short = 3.1-IC
    .fr-setra-2006-short = Sétra 2006
    .it-dm-2001-extraurbane-short = DM 2001 extraurbane
    .it-dm-2001-urbane-short = DM 2001 urbane
    .jp-kozorei-short = Kozorei
    .kr-gujo-short = Gujo Gyuchik
    .cn-cjj-37-short = CJJ 37-2012
    .mx-nom-004-short = NOM-004-SEDATU-2023
    .mx-sct-2018-short = SCT 2018
    .pe-dg-2018-short = DG-2018
    .br-dner-1999-short = DNER 1999
    .au-mrwa-2026-short = MRWA 2026
    .au-austroads-2026-short = Austroads 2026
    .se-vgu-2024-short = VGU 2024
    .fi-lo-30-short = LO 30/2013
    .pl-wr-d-24-short = WR-D-24-2
    .no-v120-short = N-V120
    .tw-motc-2026-short = MOTC 2026
    .dk-vejregler-2023-short = Vejregler 2023
    .ca-bc-moti-2019-short = BC MoTI 2019
    .ke-rdm-2025-short = RDM 1.3
    .py-mopc-2019-short = MOPC 2019
    .id-pdgj-2021-short = PDGJ 2021
    .il-hanchayot-2020-short = Hanchayot 2020
    .za-red-book-2000-short = Red Book 2000
    .gh-rdg-2023-short = RDG 2023
    .hn-soptravi-1996-short = SOPTRAVI 1996
    .am-hhshn-2022-short = HHShN 32-01
    .mz-ane-2019-short = ANE 2019
    .us-ca-hdm-2023-short = HDM 2023
    .tz-rgdm-2011-short = RGDM 2011
    .zm-rda-2019-short = RDA 2019
    .mw-lvrm-2020-short = LVRM 2020
    .et-era-2013-short = ERA 2013
    .ss-mrb-2013-short = MRB 2013 unpaved
    .newer = The drawing's side friction table was saved by a newer Steerline.

## STLN LIBRARY: the vehicle library dialog

library =
    .title = Vehicle library — Select the current vehicle
    .change-title = Vehicle library — Change vehicle
    .select = Select vehicle
    .prompt = Select a vehicle in the dialog:
    .no-vehicles = There are no vehicles available.
    .category = Category / Standard
    .vehicle = Vehicle
    .view = View
    .view-side = Side
    .view-plan = Plan
    .view-3d = 3D
    .dimensions = Dimensions
    .turning-and-configuration = Turning and configuration
    .overall-length = Overall length
    .width = Width
    .max-width = Maximum width
    .wheelbase = Wheelbase
    .wheelbase-unit-1 = Wheelbase · unit 1
    .front-overhang = Front overhang
    .front-overhang-unit-1 = Front overhang · unit 1
    .rear-overhang = Rear overhang
    .rear-overhang-unit-1 = Rear overhang · unit 1
    .overall-height = Overall height
    .height-of-unit = Height · unit { $unit }
    .no-data = No data
    .min-front-axle-radius = Min. front axle radius
    .outer-tyre-radius = Radius to the outer front tire edge
    .max-steer = Maximum steering
    .steering = Steering
    .rear-only = Rear axle only
    .skid-steer = Skid steering
    .articulated = Center articulation
    .front-steer-articulated = Front wheels and articulation
    .outer-front-wheel-radius = Radius to the center of the outer front wheel
    .rear-lock = Rear lock angle
    .max-articulation = Maximum articulation
    .variant = Variant
    .market = Market

## Library: the categories of the list

category =
    .all = All categories
    .redevu = Chile — REDEVU
    .red-urban = Chile — RED urban buses
    .aashto = AASHTO
    .dg2018 = DG-2018
    .es-3-1-ic = Spain — 3.1-IC
    .jp-kozorei = Japan — Kozorei
    .kr-gujo = Korea — Gujo Gyuchik
    .cn-jtg-d20 = China — JTG D20
    .mx-sct = Mexico — SCT
    .br-dnit = Brazil — DNIT
    .au-austroads = Australia — Austroads
    .nz-rts18 = New Zealand — RTS 18
    .se-vgu = Sweden — VGU
    .fi-vayla = Finland — Väylävirasto
    .pl-wrd31 = Poland — WR-D-31-1
    .no-n100 = Norway — N100
    .tw-motc = Taiwan — MOTC
    .dk-vejregler = Denmark — Vejregler
    .ca-bc-moti = Canada (British Columbia) — BC MoTI
    .hk-tpdm = Hong Kong — TPDM
    .ke-rdm = Kenya — RDM 1.3
    .nl-crow = Netherlands — CROW
    .ss-mrb = South Sudan — MRB
    .lr-mpw = Liberia — MPW
    .sl-slra = Sierra Leone — SLRA
    .ug-urdm = Uganda — URDM
    .et-era = Ethiopia — ERA
    .lt-r3601 = Lithuania — R 36-01
    .la-rdm = Laos — RDM
    .mw-lvrm = Malawi — LVRM
    .ng-fmw = Nigeria — FMW
    .zm-rda = Zambia — RDA
    .tz-rgdm = Tanzania — RGDM
    .ca-on-mto = Canada (Ontario) — MTO
    .ca-ab-hgdg = Canada (Alberta) — HGDG
    .us-ca-hdm = USA (California) — HDM
    .ua-hbn = Ukraine — HBN V.2.3-555
    .mz-ane = Mozambique — ANE
    .am-hhshn = Armenia — HHShN 32-01
    .hr-hc = Croatia — HC
    .hn-soptravi = Honduras — SOPTRAVI
    .gh-rdg = Ghana — RDG
    .is-vhr = Iceland — Veghönnunarreglur
    .sk-ssc = Slovakia — SSC
    .cz-metodika = Czechia — Metodika 2015
    .za-redbook = South Africa — Red Book 2000
    .il-hanchayot = Israel — Hanchayot
    .lv-lvc = Latvia — LVC
    .ie-dngeo = Ireland — DN-GEO-03060
    .id-pdgj = Indonesia — PDGJ
    .car = Commercial — Car / Sedan
    .suv = Commercial — SUV
    .pickup = Commercial — Pickup
    .van = Commercial — Van
    .truck = Commercial — Truck
    .tractor = Commercial — Tractor unit
    .bus = Commercial — Bus
    .motorcycle = Commercial — Motorcycle
    .cycles = Commercial — Cycles
    .commercial = Commercial
    .emergency = Special — Emergency
    .fire = Special — Fire service
    .port = Special — Port
    .heavy-haulage = Special — Heavy haulage
    .mining = Special — Mining
    .mobile-crane = Special — Mobile crane
    .construction = Special — Construction machinery
    .custom = Custom

## The names of the vehicles: one attribute of `vehicle` per vehicle id
## (Spanish reads the name of each vehicle file). A vehicle without its
## trailers carries this mark.

names =
    .uncoupled = { $name } (no trailer)

## The included vehicles, by id. Standard and manufacturer names stay; the
## variant in parentheses is translated, and the market in it must match the
## one of `market`, which the library shows on its own.

vehicle =
    .aashto-a-bus = Articulated bus A-BUS 18.29 m (AASHTO)
    .aashto-bus-12 = Intercity bus BUS-12 12.36 m (AASHTO)
    .aashto-bus-14 = Intercity bus BUS-14 13.86 m (AASHTO)
    .aashto-city-bus = City bus CITY-BUS 12.19 m (AASHTO)
    .aashto-mh = Motor home MH 9.15 m (AASHTO)
    .aashto-mh-b = Motor home and boat trailer MH/B 16.16 m (AASHTO)
    .aashto-p = Passenger car P 5.79 m (AASHTO)
    .aashto-p-b = Car and boat trailer P/B 12.80 m (AASHTO)
    .aashto-p-t = Car and camper trailer P/T 14.84 m (AASHTO)
    .aashto-s-bus-11 = School bus S-BUS-11 10.91 m (AASHTO)
    .aashto-s-bus-12 = School bus S-BUS-12 12.19 m (AASHTO)
    .aashto-su-12 = 3-axle truck SU-12 12.04 m (AASHTO)
    .aashto-su-9 = 2-axle truck SU-9 9.14 m (AASHTO)
    .aashto-wb-12 = Tractor-semitrailer WB-12 13.87 m (AASHTO)
    .aashto-wb-19 = Tractor-semitrailer WB-19 21.03 m (AASHTO)
    .aashto-wb-20 = Tractor-semitrailer WB-20 22.40 m (AASHTO)
    .aashto-wb-20d = Double semitrailer WB-20D 22.04 m (AASHTO)
    .aashto-wb-28d = Rocky Mountain double WB-28D 29.67 m (AASHTO)
    .aashto-wb-33d = Turnpike double WB-33D 34.75 m (AASHTO)
    .am-hhshn-automovil = Passenger car 4.90 m (HHShN 32-01)
    .am-hhshn-bus = 3-axle bus 15.00 m (HHShN 32-01)
    .am-hhshn-camion = Truck 12.00 m (HHShN 32-01)
    .am-hhshn-camion-remolque = Truck with trailer 19.80 m (HHShN 32-01)
    .am-hhshn-semirremolque = Tractor-semitrailer 16.50 m (HHShN 32-01)
    .au-austroads-automovil = Passenger vehicle 5.20 m (Austroads)
    .au-austroads-automovil-remolque = Passenger vehicle towing trailer 17.60 m (Austroads)
    .au-austroads-bitren-25 = B-double 25.00 m (Austroads)
    .au-austroads-bitren-26 = B-double 26.00 m (Austroads)
    .au-austroads-bus-articulado = Articulated bus 19.00 m (Austroads)
    .au-austroads-bus-rigido-largo = Long rigid bus 14.50 m (Austroads)
    .au-austroads-camion-bus-rigido = Single unit truck/bus 12.50 m (Austroads)
    .au-austroads-semirremolque = Prime mover and semi-trailer 19.00 m (Austroads)
    .au-austroads-semirremolque-largo = Prime mover and long semi-trailer 25.00 m (Austroads)
    .au-austroads-tren-tipo-1 = A-double (Type I road train) 36.20 m (Austroads)
    .au-austroads-tritren = B-triple 35.40 m (Austroads)
    .au-austroads-vehiculo-servicio = Service vehicle 8.80 m (Austroads)
    .br-dnit-bt7 = 7-axle B-train BT7 19.80 m (DNIT)
    .br-dnit-bt9 = 9-axle B-train BT9 25.00 m (DNIT)
    .br-dnit-btl = Long 9-axle B-train BTL 30.00 m (DNIT)
    .br-dnit-ca = Tractor-semitrailer CA 18.60 m (DNIT)
    .br-dnit-cg = Car-carrier tractor-semitrailer CG 22.40 m (DNIT)
    .br-dnit-co = Conventional truck or bus CO 9.10 m (DNIT)
    .br-dnit-o = Long urban bus O 12.20 m (DNIT)
    .br-dnit-or = Intercity bus OR 14.00 m (DNIT)
    .br-dnit-vp = Light vehicle VP 5.80 m (DNIT)
    .ca-ab-hgdg-automovil = Passenger car P 5.80 m (HGDG)
    .ca-ab-hgdg-automovil-casa-rodante = Car and camper trailer Pt 14.90 m (HGDG)
    .ca-ab-hgdg-bitren-wb23 = B-train WB-23 25.00 m (HGDG)
    .ca-ab-hgdg-bus-articulado = Articulated bus A-BUS 18.40 m (HGDG)
    .ca-ab-hgdg-bus-interurbano = Intercity bus I-BUS 12.20 m (HGDG)
    .ca-ab-hgdg-bus-urbano = City bus BUS 12.10 m (HGDG)
    .ca-ab-hgdg-camion = 2-axle truck SU9 9.10 m (HGDG)
    .ca-ab-hgdg-doble-wb28 = Rocky Mountain double WB-28 31.00 m (HGDG)
    .ca-ab-hgdg-doble-wb36 = Turnpike double WB-36 38.00 m (HGDG)
    .ca-ab-hgdg-semirremolque-wb12 = Tractor-semitrailer WB-12 15.20 m (HGDG)
    .ca-ab-hgdg-semirremolque-wb15 = Tractor-semitrailer WB-15 16.70 m (HGDG)
    .ca-ab-hgdg-semirremolque-wb17 = Tractor-semitrailer WB-17 19.50 m (HGDG)
    .ca-ab-hgdg-semirremolque-wb21 = Tractor-semitrailer WB-21 25.00 m (HGDG)
    .ca-ab-hgdg-tracto-maderero = Logging tractor with jeep dolly and pole trailer LOG 30.50 m (HGDG)
    .ca-ab-hgdg-triple-wb33 = Triple semitrailer WB-33 35.00 m (HGDG)
    .ca-bc-camion-maderero = Logging truck with trailer LG3 21.78 m (BC MoTI)
    .ca-bc-doble-rmd31 = Rocky Mountain double RMD31 31.00 m (BC MoTI)
    .ca-bc-doble-rmd32 = Rocky Mountain double RMD32 32.00 m (BC MoTI)
    .ca-bc-doble-tpd41 = Turnpike double TPD41 40.97 m (BC MoTI)
    .ca-bc-semirremolque-wb15 = Tractor-semitrailer WB-15 19.55 m (BC MoTI)
    .ca-bc-semirremolque-wb24 = Tractor-semitrailer WB-24 34.70 m (BC MoTI)
    .ca-bc-tracto-maderero = Logging tractor with jeep dolly and pole trailer LG5 22.67 m (BC MoTI)
    .ca-on-mto-bus = Intercity bus B-12 12.20 m (MTO)
    .ca-on-mto-doble-lcv = Turnpike double LCV 40.00 m (MTO)
    .ca-on-mto-semirremolque-wb15 = Tractor-semitrailer WB-15 16.80 m (MTO)
    .ca-on-mto-semirremolque-wb175 = Tractor-semitrailer WB-17.5 19.50 m (MTO)
    .ca-on-mto-semirremolque-wb205 = Tractor-semitrailer WB-20.5 22.30 m (MTO)
    .cn-jtg-d20-bus-articulado = Articulated bus 18.00 m (JTG D20)
    .cn-jtg-d20-camion = Truck 12.00 m (JTG D20)
    .cn-jtg-d20-turismo = Passenger car 6.00 m (JTG D20)
    .cz-metodika-automovil = Passenger car O1 4.74 m (Metodika 2015)
    .cz-metodika-bus-3-ejes = 3-axle bus BUS15 14.95 m (Metodika 2015)
    .cz-metodika-camion = Truck N2 10.10 m (Metodika 2015)
    .cz-metodika-semirremolque = Tractor-semitrailer NS 16.50 m (Metodika 2015)
    .dg2018-b2 = Two-axle bus B2 13.20 m (DG-2018)
    .dg2018-b3-1 = Three-axle bus B3-1 14.00 m (DG-2018)
    .dg2018-b4-1 = Four-axle bus B4-1 15.00 m (DG-2018)
    .dg2018-ba-1 = Articulated bus BA-1 18.30 m (DG-2018)
    .dg2018-c2r1 = Single trailer C2R1 23.00 m (DG-2018)
    .dg2018-t2s1 = Single semitrailer T2S1 20.50 m (DG-2018)
    .dg2018-t3s2s1s2 = Semitrailer-trailer T3S2S1S2 23.00 m (DG-2018)
    .dg2018-t3s2s2 = Double semitrailer T3S2S2 23.00 m (DG-2018)
    .dg2018-t3s3 = Single semitrailer T3S3 20.50 m (DG-2018)
    .dk-vr-automovil = Passenger car 4.80 m (Vejregler)
    .dk-vr-bus-12 = Bus 12.00 m (Vejregler)
    .dk-vr-bus-13 = 3-axle bus 13.70 m (Vejregler)
    .dk-vr-bus-15 = 3-axle bus 15.00 m (Vejregler)
    .dk-vr-bus-biarticulado = Bi-articulated bus 25.00 m (Vejregler)
    .dk-vr-camion = Truck 12.00 m (Vejregler)
    .dk-vr-camion-recolector = Refuse collector 9.62 m (Vejregler)
    .dk-vr-camion-remolque = Truck with trailer 18.75 m (Vejregler)
    .dk-vr-casa-rodante = Motor home 7.50 m (Vejregler)
    .dk-vr-semirremolque = Tractor-semitrailer 16.50 m (Vejregler)
    .dk-vr-tractor-barredor = Sweeper tractor with trailer 6.86 m (Vejregler)
    .dk-vr-transporte-especial = Tractor with special semitrailer 22.00 m (Vejregler)
    .dk-vr-tren-modular = Modular B-double 25.18 m (Vejregler)
    .es31ic-autobus-articulado = Articulated bus 18.75 m (3.1-IC)
    .es31ic-autobus-rigido = 3-axle rigid bus 15.00 m (3.1-IC)
    .es31ic-camion-ligero = Light truck 10.55 m (3.1-IC)
    .es31ic-furgon = Van 6.35 m (3.1-IC)
    .es31ic-tren-de-carretera = Road train 18.75 m (3.1-IC)
    .es31ic-turismo = Passenger car 4.80 m (3.1-IC)
    .es31ic-vehiculo-articulado = Articulated vehicle 16.50 m (3.1-IC)
    .et-era-bus = Bus DV3 12.10 m (ERA)
    .et-era-camion = Truck DV2 11.00 m (ERA)
    .et-era-semirremolque = Tractor-semitrailer DV4 15.00 m (ERA)
    .et-era-utilitario = 4×4 utility vehicle DV1 5.80 m (ERA)
    .fi-vayla-automovil = Passenger car 5.00 m (Väylävirasto)
    .fi-vayla-bus = Bus 13.50 m (Väylävirasto)
    .fi-vayla-camion = Truck 8.00 m (Väylävirasto)
    .fi-vayla-camion-remolque = Truck with trailer 30.60 m (Väylävirasto)
    .fi-vayla-semirremolque-remolque = Tractor-semitrailer-trailer 34.50 m (Väylävirasto)
    .fi-vayla-tren-modular = Modular truck with trailer 25.25 m (Väylävirasto)
    .ficha-ambulancia-sprinter-419 = Mercedes-Benz Sprinter 419 CDI · Ambulance L3H2 (International)
    .ficha-automovil-toyota-auris = Toyota Auris T2 · 15-inch wheels (United Kingdom)
    .ficha-automovil-toyota-aygo-x = Toyota Aygo X 1.0 · 17-inch wheels (United Kingdom)
    .ficha-automovil-toyota-corolla-hatch-2023 = Toyota Corolla Hatchback 2023 · 16-inch wheels (United Kingdom)
    .ficha-automovil-toyota-corolla-touring-2023 = Toyota Corolla Touring Sports 2023 · 16-inch wheels (United Kingdom)
    .ficha-automovil-toyota-gt86-2017 = Toyota GT86 2017 · 17-inch wheels (Europe)
    .ficha-automovil-toyota-prius-2021 = Toyota Prius 2021 · 15-inch wheels (United Kingdom)
    .ficha-automovil-toyota-yaris-2022 = Toyota Yaris Hybrid 2022 · 16-inch wheels (United Kingdom)
    .ficha-barredora-schmidt-swingo-200 = Schmidt Swingo 200+ · 2 brushes (International)
    .ficha-bicicleta = Bicycle
    .ficha-bomberos-rosenbauer-l32a-xs = Rosenbauer L32A-XS · 32 m ladder on MB Econic 2635 L 6×2/4 ENA (International)
    .ficha-bomberos-unimog-u5023-varus = Mercedes-Benz Unimog U 5023 · Schlingmann VARUS TLF-W (estimated overhangs)
    .ficha-bus-alexander-dennis-enviro200-108 = Alexander Dennis Enviro200 · 10.8 m (United Kingdom)
    .ficha-bus-alexander-dennis-enviro200-89 = Alexander Dennis Enviro200 · 8.9 m (United Kingdom)
    .ficha-bus-alexander-dennis-enviro400-115 = Alexander Dennis Enviro400 · double-decker 11.5 m (United Kingdom)
    .ficha-bus-alexander-dennis-enviro400ev = Alexander Dennis Enviro400EV · double-decker 11.1 m (United Kingdom)
    .ficha-bus-alexander-dennis-enviro400ev-londres = Alexander Dennis Enviro400EV · double-decker 10.5 m, London (United Kingdom)
    .ficha-bus-bluebus-12 = Bluebus 12 m (France)
    .ficha-bus-eletra-basico-piso-alto = Eletra e-Bus Básico Piso Alto (Brazil)
    .ficha-bus-eletra-basico-piso-baixo = Eletra e-Bus Básico Piso Baixo (Brazil)
    .ficha-bus-eletra-escolar = Eletra e-Bus Escolar (Brazil)
    .ficha-bus-fuso-aero-star-mp38fkfw = Mitsubishi Fuso Aero Star · 2PG-MP38FKFW, wheelbase 4.995 m (Japan)
    .ficha-bus-fuso-aero-star-mp38fmfw = Mitsubishi Fuso Aero Star · 2PG-MP38FMFW, wheelbase 5.55 m (Japan)
    .ficha-bus-fuso-rosa-lwb-standard = Fuso Rosa LWB Standard · wheelbase 4.55 m (Australia)
    .ficha-bus-fuso-rosa-swb-22 = Fuso Rosa SWB Deluxe · 22 seats (Australia)
    .ficha-bus-heuliez-gx-337-elec = Heuliez GX 337 ELEC (France)
    .ficha-bus-heuliez-gx-437-elec = Heuliez GX 437 ELEC (France)
    .ficha-bus-irizar-ie-bus-12 = Irizar ie bus 12 m (International)
    .ficha-bus-irizar-ie-tram-12 = Irizar ie tram 12 m (International)
    .ficha-bus-irizar-ie-tram-18 = Irizar ie tram 18 m (International)
    .ficha-bus-isuzu-erga-ev-lv828l1 = Isuzu Erga EV · ZAC-LV828L1 (Japan)
    .ficha-bus-isuzu-erga-lv290n5 = Isuzu Erga · 2WG-LV290N5, wheelbase 5.3 m (Japan)
    .ficha-bus-isuzu-erga-lv290q5 = Isuzu Erga · 2WG-LV290Q5, wheelbase 6.0 m (Japan)
    .ficha-bus-isuzu-erga-mio-lr290j6 = Isuzu Erga Mio · 2WG-LR290J6 (Japan)
    .ficha-bus-iveco-urbanway-12-gnc = IVECO Urbanway 12 m CNG (France)
    .ficha-bus-iveco-urbanway-18-gnc = IVECO Urbanway 18 m CNG (France)
    .ficha-bus-marcopolo-paradiso-1800dd = Marcopolo Paradiso G8 1800 DD · Double-decker bus 15 m 8×2 (International)
    .ficha-bus-menarini-citymood-10 = Menarini Citymood 10 (Italy)
    .ficha-bus-menarini-citymood-12 = Menarini Citymood 12 (Italy)
    .ficha-bus-menarini-citymood-12e = Menarini Citymood 12e (Italy)
    .ficha-bus-menarini-citymood-18 = Menarini Citymood 18 (International)
    .ficha-bus-mercedes-benz-citaro-k = Mercedes-Benz Citaro K (United Kingdom)
    .ficha-bus-mercedes-benz-ecitaro = Mercedes-Benz eCitaro (International)
    .ficha-bus-mercedes-benz-ecitaro-g = Mercedes-Benz eCitaro G (International)
    .ficha-bus-toyota-sora-yv828la = Toyota SORA · ZBC-YV828LA (Japan)
    .ficha-bus-volvo-7900-electric-articulated-18 = Volvo 7900 Electric Articulated · 18.0 m (International)
    .ficha-bus-volvo-access-euro-6 = Volvo Access Euro 6 (Mexico)
    .ficha-bus-volvo-procity-euro-6 = Volvo Procity Euro 6 (Mexico)
    .ficha-bus-wrightbus-new-routemaster = Wrightbus New Routemaster · double-decker 11.2 m, London (United Kingdom)
    .ficha-bus-wrightbus-streetdeck-106 = Wrightbus StreetDeck Ultroliner · double-decker 10.6 m, London (United Kingdom)
    .ficha-camabaja-tracto-fontaine-55t = Kenworth T880 6×4 + Fontaine Magnitude 55H 3-axle lowboy (USA)
    .ficha-camion-hino-300-616-tolva-2525 = Hino 300 616 short tipper · wheelbase 2.525 m (Australia)
    .ficha-camion-hino-300-717-tolva = Hino 300 717 wide tipper · wheelbase 3.43 m (Australia)
    .ficha-camion-mixer-arocs-3236 = Mercedes-Benz Arocs 3236 B 8×4/4 · Liebherr HTM 905 concrete mixer (International)
    .ficha-camion-recolector-econic-faun = Mercedes-Benz Econic 2630 L 6×2/4 ENA · FAUN Variopress 22 m³ refuse collector (Germany)
    .ficha-cargador-cat-950gc = Caterpillar 950 GC · Articulated wheel loader (International)
    .ficha-dumper-cat-745 = Caterpillar 745 · Articulated truck 6×6 (International)
    .ficha-excavadora-cat-320 = Caterpillar 320 · Hydraulic crawler excavator (International)
    .ficha-furgon-iveco-daily-42s-3520-2026 = IVECO Daily 42S Van 2026 · wheelbase 3.52 m (Australia)
    .ficha-furgon-iveco-daily-42s-4100-2026 = IVECO Daily 42S Van 2026 · wheelbase 4.10 m (Australia)
    .ficha-grua-tadano-gr-500exl = Tadano GR-500EXL · boom retracted (International)
    .ficha-horquilla-linde-h25d = Linde H25 D · Series 1202 (International)
    .ficha-manipulador-manitou-mt-625-h = Manitou MT 625 H · telehandler (International)
    .ficha-minero-cat-777-05 = Cat 777 (05) · Dual Slope body (Australia)
    .ficha-minero-cat-798-ac = Cat 798 AC · standard with deflectors (Indonesia)
    .ficha-minero-epiroc-st14 = Epiroc Scooptram ST14 · Underground mining loader LHD (International)
    .ficha-minicargador-bobcat-s650 = Bobcat S650 · skid-steer loader (International)
    .ficha-moto-honda-crf250l = Honda CRF250L · JBK-MD38 (Japan)
    .ficha-moto-honda-pcx160 = Honda PCX160 · 8BK-KF47 (Japan)
    .ficha-moto-yamaha-mt03 = Yamaha New MT-03 (Chile)
    .ficha-motoniveladora-cat-140 = Caterpillar 140 · Motor grader (International)
    .ficha-pickup-ford-f150-xl-2024 = Ford F-150 XL Regular Cab 2024 · 6.5 ft bed (United States)
    .ficha-pickup-toyota-hilux-hl3 = Toyota Hilux HL3 4×4 double cab · 15-inch wheels (United Kingdom)
    .ficha-portuario-kalmar-drg450 = Kalmar DRG450-60S5 · Reach stacker with ISO 40' container (International)
    .ficha-retroexcavadora-case-580n-s2 = CASE 580N Series 2 · 4×4 (Latin America)
    .ficha-retroexcavadora-deere-310sl = John Deere 310SL · MFWD (International)
    .ficha-rodillo-dynapac-cc1400-vi = Dynapac CC1400 VI · tandem roller (International)
    .ficha-sedan-toyota-camry-2002 = Toyota Camry 2.4 VVT-i · 2002 model (United Kingdom)
    .ficha-suv-toyota-chr-2024 = Toyota C-HR 1.8 Hybrid 2024 · 17-inch wheels (United Kingdom)
    .ficha-suv-toyota-highlander-2021 = Toyota Highlander Hybrid 2021 · 20-inch wheels (United Kingdom)
    .ficha-suv-toyota-land-cruiser-48v-2026 = Toyota Land Cruiser 48V Invincible 2026 (United Kingdom)
    .ficha-suv-toyota-rav4-hybrid = Toyota RAV4 Hybrid · 17-inch wheels (United Kingdom)
    .ficha-tracto-hino-ss-2848 = Hino 700 SS 2848 6×4 · wheelbase 3.988 m (Australia)
    .ficha-triciclo-honda-gyro-canopy = Honda Gyro Canopy · 2BH-TA03 (Japan)
    .gh-rdg-automovil = Passenger car S-5 4.70 m (RDG)
    .gh-rdg-bus-12 = Bus L-12 12.10 m (RDG)
    .gh-rdg-camion-12 = Truck L-12 12.10 m (RDG)
    .gh-rdg-camion-9 = Truck L-9 9.10 m (RDG)
    .gh-rdg-furgon = Van M-6 6.00 m (RDG)
    .gh-rdg-semirremolque-17 = Tractor-semitrailer T-17 16.50 m (RDG)
    .gh-rdg-semirremolque-21 = Tractor-semitrailer T-21 21.00 m (RDG)
    .hk-tpdm-automovil = Passenger car 4.57 m (TPDM)
    .hk-tpdm-automovil-grande = Large passenger car 5.49 m (TPDM)
    .hk-tpdm-bomberos = Fire truck with platform 11.80 m (TPDM)
    .hk-tpdm-bus-12 = Double-decker bus 12.00 m (TPDM)
    .hk-tpdm-bus-fleetline = Double-decker bus 10.01 m (TPDM)
    .hk-tpdm-bus-ligero = Light bus 6.99 m (TPDM)
    .hk-tpdm-bus-metro = Double-decker bus 11.45 m (TPDM)
    .hk-tpdm-bus-turismo-austin = Tour coach 9.15 m (TPDM)
    .hk-tpdm-bus-turismo-bedford = Tour coach 9.09 m (TPDM)
    .hk-tpdm-camion-reparto = Delivery truck 7.63 m (TPDM)
    .hk-tpdm-contenedor = Container tractor-semitrailer 16.00 m (TPDM)
    .hn-soptravi-automovil = Passenger car Ap 5.80 m (SOPTRAVI)
    .hn-soptravi-bus = Bus B 9.10 m (SOPTRAVI)
    .hn-soptravi-semirremolque-t2-s2 = Tractor-semitrailer T2-S2 16.00 m (SOPTRAVI)
    .hn-soptravi-semirremolque-t3-s2 = Tractor-semitrailer T3-S2 17.90 m (SOPTRAVI)
    .hr-hc-camion-remolque = Truck with trailer 18.75 m (HC)
    .hr-hc-camion-remolque-ejes-centrales = Truck with center-axle trailer 18.75 m (HC)
    .hr-hc-semirremolque = Tractor-semitrailer 16.50 m (HC)
    .id-pdgj-automovil = Passenger car 4.19 m (PDGJ)
    .id-pdgj-bomberos-2-ejes = Fire truck 7.73 m (PDGJ)
    .id-pdgj-bomberos-3-ejes = Fire truck 9.93 m (PDGJ)
    .id-pdgj-bus-12 = Bus 12.10 m (PDGJ)
    .id-pdgj-bus-7 = Bus 7.26 m (PDGJ)
    .id-pdgj-bus-8 = Bus 7.68 m (PDGJ)
    .id-pdgj-bus-urbano-12 = City bus 11.95 m (PDGJ)
    .id-pdgj-bus-urbano-7 = City bus 7.30 m (PDGJ)
    .id-pdgj-camion-12 = 2-axle truck 11.95 m (PDGJ)
    .id-pdgj-camion-3-ejes = 3-axle truck 11.95 m (PDGJ)
    .id-pdgj-camion-8 = 2-axle truck 7.60 m (PDGJ)
    .id-pdgj-camion-9 = 2-axle truck 8.85 m (PDGJ)
    .id-pdgj-minibus-5 = Minibus 5.38 m (PDGJ)
    .id-pdgj-minibus-6 = Minibus 6.17 m (PDGJ)
    .id-pdgj-semirremolque-4-ejes = 4-axle tractor-semitrailer 16.20 m (PDGJ)
    .id-pdgj-semirremolque-6-ejes = 6-axle tractor-semitrailer 16.40 m (PDGJ)
    .ie-dngeo-automovil = Passenger car 4.22 m (DN-GEO-03060)
    .ie-dngeo-bus = Bus 12.00 m (DN-GEO-03060)
    .ie-dngeo-bus-articulado = Articulated bus 17.87 m (DN-GEO-03060)
    .ie-dngeo-camion = Truck 11.00 m (DN-GEO-03060)
    .ie-dngeo-camion-remolque = Truck with trailer 18.75 m (DN-GEO-03060)
    .ie-dngeo-semirremolque = Tractor-semitrailer 16.48 m (DN-GEO-03060)
    .il-hanchayot-automovil = Passenger car P 5.00 m (Hanchayot)
    .il-hanchayot-bus = City bus BUS 12.00 m (Hanchayot)
    .il-hanchayot-bus-articulado = Articulated bus A-BUS 17.95 m (Hanchayot)
    .il-hanchayot-bus-articulado-largo = Articulated bus BRT 18.75 m (Hanchayot)
    .il-hanchayot-camion = Truck SU 9.00 m (Hanchayot)
    .il-hanchayot-camion-remolque = Truck with trailer WB-15 18.75 m (Hanchayot)
    .il-hanchayot-semirremolque-wb12 = Tractor-semitrailer WB-12 14.10 m (Hanchayot)
    .il-hanchayot-semirremolque-wb15 = Tractor-semitrailer WB-15 17.60 m (Hanchayot)
    .il-hanchayot-vehiculo-servicio = Service vehicle SV 9.50 m (Hanchayot)
    .is-vhr-automovil = Passenger car 4.80 m (Veghönnunarreglur)
    .is-vhr-bus-3-ejes = 3-axle bus 15.00 m (Veghönnunarreglur)
    .is-vhr-bus-articulado = Articulated bus 18.00 m (Veghönnunarreglur)
    .is-vhr-camion = Truck 12.00 m (Veghönnunarreglur)
    .is-vhr-camion-pequeno = Small truck 8.00 m (Veghönnunarreglur)
    .is-vhr-camion-remolque-22 = Truck with trailer 22.00 m (Veghönnunarreglur)
    .is-vhr-camion-remolque-25 = Truck with trailer 25.25 m (Veghönnunarreglur)
    .is-vhr-semirremolque-16 = Tractor-semitrailer 16.50 m (Veghönnunarreglur)
    .is-vhr-semirremolque-18 = Tractor-semitrailer 18.75 m (Veghönnunarreglur)
    .jp-kozorei-camion = Truck 12.00 m (Kozorei)
    .jp-kozorei-semirremolque = Tractor-semitrailer 16.50 m (Kozorei)
    .jp-kozorei-turismo = Passenger car 4.70 m (Kozorei)
    .jp-kozorei-vehiculo-pequeno = Small vehicle 6.00 m (Kozorei)
    .ke-rdm-bus = Bus DV2 12.30 m (RDM 1.3)
    .ke-rdm-bus-articulado = Articulated bus DV3 18.30 m (RDM 1.3)
    .ke-rdm-camion = Truck DV4 11.00 m (RDM 1.3)
    .ke-rdm-camion-remolque = Truck with trailer DV7 22.00 m (RDM 1.3)
    .ke-rdm-interlink = Interlink double semitrailer DV8 22.00 m (RDM 1.3)
    .ke-rdm-semirremolque-15 = Tractor-semitrailer DV5 15.00 m (RDM 1.3)
    .ke-rdm-semirremolque-18 = Tractor-semitrailer DV6 18.50 m (RDM 1.3)
    .ke-rdm-semirremolque-22 = Tractor-semitrailer DV9 22.00 m (RDM 1.3)
    .ke-rdm-utilitario = 4×4 utility vehicle DV1 5.80 m (RDM 1.3)
    .kr-gujo-camion = 3-axle truck 13.00 m (Gujo Gyuchik)
    .kr-gujo-semirremolque = 4-axle tractor-semitrailer 16.70 m (Gujo Gyuchik)
    .kr-gujo-turismo = Passenger car 4.70 m (Gujo Gyuchik)
    .kr-gujo-vehiculo-pequeno = Small vehicle 6.00 m (Gujo Gyuchik)
    .la-rdm-bus-3-ejes = 3-axle bus B12 12.20 m (RDM Laos)
    .la-rdm-camion = Truck or bus SU 9.10 m (RDM Laos)
    .la-rdm-semirremolque-wb12 = Tractor-semitrailer WB12 15.20 m (RDM Laos)
    .la-rdm-semirremolque-wb15 = Tractor-semitrailer WB15 16.70 m (RDM Laos)
    .lr-mpw-bus = Bus 12.20 m (MPW)
    .lr-mpw-camion = Truck 11.00 m (MPW)
    .lt-r3601-automovil = Passenger car 4.70 m (R 36-01)
    .lt-r3601-bus-2-pisos = Double-decker bus 12.00 m (R 36-01)
    .lt-r3601-bus-articulado = Articulated bus 17.40 m (R 36-01)
    .lt-r3601-bus-turismo = Tour coach 12.00 m (R 36-01)
    .lt-r3601-bus-urbano = City bus 11.48 m (R 36-01)
    .lt-r3601-camion-3-ejes = 3-axle truck 9.50 m (R 36-01)
    .lt-r3601-camion-remolque = Truck with trailer 18.00 m (R 36-01)
    .lt-r3601-furgon = Van 6.00 m (R 36-01)
    .lt-r3601-recolector-2-ejes = 2-axle refuse collector 7.64 m (R 36-01)
    .lt-r3601-recolector-3-ejes = 3-axle refuse collector 9.45 m (R 36-01)
    .lt-r3601-semirremolque = Tractor-semitrailer 15.39 m (R 36-01)
    .lv-lvc-automovil = Passenger car 4.88 m (LVC)
    .lv-lvc-bus-12 = 2-axle bus 12.00 m (LVC)
    .lv-lvc-bus-13 = 3-axle bus 13.70 m (LVC)
    .lv-lvc-bus-15 = 3-axle bus 14.95 m (LVC)
    .lv-lvc-bus-articulado = Articulated bus 18.00 m (LVC)
    .lv-lvc-camion-2-ejes = 2-axle truck 9.22 m (LVC)
    .lv-lvc-camion-3-ejes = 3-axle truck 9.70 m (LVC)
    .lv-lvc-camion-recolector = Refuse collector 9.90 m (LVC)
    .lv-lvc-camion-remolque = Truck with trailer 18.75 m (LVC)
    .lv-lvc-furgon = Van 6.84 m (LVC)
    .lv-lvc-semirremolque = Tractor-semitrailer 16.50 m (LVC)
    .mercedes-benz-o500u = Mercedes-Benz O 500 U
    .mw-lvrm-automovil = Passenger car DV1 5.00 m (LVRM)
    .mw-lvrm-bus = Bus DV4 12.30 m (LVRM)
    .mw-lvrm-camion = Truck DV3 9.10 m (LVRM)
    .mx-sct-c = 3-axle truck C 12.50 m (SCT)
    .mx-sct-de-1890 = Tractor-semitrailer DE-1890 20.88 m (SCT)
    .mx-sct-de-1980 = Tractor-semitrailer DE-1980 22.41 m (SCT)
    .mx-sct-de-2545 = Tractor-semitrailer-trailer DE-2545 27.40 m (SCT)
    .mx-sct-de-2970 = Tractor-semitrailer-trailer DE-2970 31.66 m (SCT)
    .mz-ane-bus = Bus DV3 12.10 m (ANE)
    .mz-ane-camion = Truck DV2 11.00 m (ANE)
    .mz-ane-semirremolque = Tractor-semitrailer DV4 15.00 m (ANE)
    .mz-ane-utilitario = 4×4 utility vehicle DV1 5.80 m (ANE)
    .ng-fmw-automovil = Passenger car 4.80 m (FMW)
    .ng-fmw-bus = Bus 12.30 m (FMW)
    .ng-fmw-camion = Truck 9.10 m (FMW)
    .ng-fmw-semirremolque = Tractor-semitrailer WB-15 17.00 m (FMW)
    .nl-crow-ambulancia = Ambulance 6.27 m (CROW)
    .nl-crow-automovil = Passenger car 4.88 m (CROW)
    .nl-crow-automovil-bote = Passenger car and boat trailer 12.88 m (CROW)
    .nl-crow-automovil-caballos = Passenger car and horse trailer 8.38 m (CROW)
    .nl-crow-automovil-remolque = Passenger car and box trailer 10.88 m (CROW)
    .nl-crow-bomberos = Fire truck 12.00 m (CROW)
    .nl-crow-bus-2-ejes = 2-axle bus 12.02 m (CROW)
    .nl-crow-bus-3-ejes = 3-axle bus 15.00 m (CROW)
    .nl-crow-bus-articulado = Articulated bus 18.75 m (CROW)
    .nl-crow-camion = Truck 12.00 m (CROW)
    .nl-crow-camion-remolque = Truck with trailer 19.25 m (CROW)
    .nl-crow-camion-rescate = Tow truck 12.00 m (CROW)
    .nl-crow-casa-rodante = Motor home 10.00 m (CROW)
    .nl-crow-cosechadora = Combine harvester 12.00 m (CROW)
    .nl-crow-scooter-movilidad = Mobility scooter 1.32 m (CROW)
    .nl-crow-semirremolque = Tractor-semitrailer 16.50 m (CROW)
    .nl-crow-tractor-agricola = Farm tractor with trailer 18.00 m (CROW)
    .no-n100-automovil = Passenger car 4.80 m (N100)
    .no-n100-bus-3-ejes = 3-axle bus 15.00 m (N100)
    .no-n100-camion = Truck 12.00 m (N100)
    .no-n100-camion-pequeno = Small truck 8.00 m (N100)
    .no-n100-camion-remolque = Truck with trailer 22.00 m (N100)
    .no-n100-tren-modular = Modular B-double 25.25 m (N100)
    .nz-rts18-bus-turismo = Tour coach 12.60 m (RTS 18)
    .nz-rts18-camion-grande = Large rigid truck 11.50 m (RTS 18)
    .nz-rts18-camion-mediano = Medium rigid truck 8.00 m (RTS 18)
    .nz-rts18-semirremolque = Tractor-semitrailer 17.90 m (RTS 18)
    .pl-wrd31-automovil = Passenger car 5.10 m (WR-D-31-1)
    .pl-wrd31-bus-2-ejes = 2-axle bus 13.50 m (WR-D-31-1)
    .pl-wrd31-bus-3-ejes = 3-axle bus 15.00 m (WR-D-31-1)
    .pl-wrd31-bus-articulado = Articulated bus 18.75 m (WR-D-31-1)
    .pl-wrd31-camion = Truck 12.00 m (WR-D-31-1)
    .pl-wrd31-camion-municipal = Refuse collector 9.90 m (WR-D-31-1)
    .pl-wrd31-camion-remolque = Truck with trailer 18.75 m (WR-D-31-1)
    .pl-wrd31-semirremolque = Tractor-semitrailer 16.50 m (WR-D-31-1)
    .pl-wrd31-tractor-agricola = Farm tractor with two trailers 22.00 m (WR-D-31-1)
    .redevu-auto-468 = Car 4.68 m (REDEVU)
    .redevu-auto-579 = Car 5.79 m (REDEVU)
    .redevu-bus-articulado-clase-c = Articulated bus class C 18.29 m (REDEVU)
    .redevu-bus-clase-a = Bus class A 10.91 m (REDEVU)
    .redevu-bus-clase-b = Bus class B 13.72 m, tandem rear axle (REDEVU)
    .redevu-bus-interurbano = Intercity bus 12.20 m (REDEVU)
    .redevu-camion-2-ejes = 2-axle truck 9.15 m (REDEVU)
    .redevu-tracto-semirremolque = Tractor-semitrailer 16.70 m (REDEVU)
    .se-vgu-automovil = Passenger car 4.90 m (VGU)
    .se-vgu-automovil-casa-rodante = Passenger car and camper trailer 13.30 m (VGU)
    .se-vgu-bomberos-escala = Fire truck with ladder 14.30 m (VGU)
    .se-vgu-bus-3-ejes = 3-axle bus 15.00 m (VGU)
    .se-vgu-bus-3-ejes-direccional = 3-axle bus with steered rear axle 15.00 m (VGU)
    .se-vgu-bus-articulado = Articulated bus 18.00 m (VGU)
    .se-vgu-bus-largo = Long bus 13.00 m (VGU)
    .se-vgu-bus-urbano = City bus 12.00 m (VGU)
    .se-vgu-cama-baja = Tractor with lowboy trailer 19.00 m (VGU)
    .se-vgu-camion-cisterna = Tank truck or refuse collector 9.40 m (VGU)
    .se-vgu-camion-forestal = Logging truck with trailer 24.00 m (VGU)
    .se-vgu-camion-pesado = Heavy truck 12.00 m (VGU)
    .se-vgu-minibus = Minibus 7.00 m (VGU)
    .se-vgu-quitanieves = Snowplow truck 10.95 m (VGU)
    .se-vgu-semirremolque = Tractor-semitrailer 16.00 m (VGU)
    .se-vgu-tractor-agricola = Farm tractor with trailer 13.30 m (VGU)
    .se-vgu-tren-modular-25 = Modular truck with trailer 25.25 m (VGU)
    .se-vgu-tren-modular-34 = Modular AB-double 34.50 m (VGU)
    .sk-ssc-automovil = Passenger car M1 4.57 m (SSC)
    .sk-ssc-bus = Bus M3 11.79 m (SSC)
    .sk-ssc-bus-articulado = Articulated bus M3 18.75 m (SSC)
    .sk-ssc-camion-2-ejes = Truck N2 8.68 m (SSC)
    .sk-ssc-camion-3-ejes = Truck N3 9.80 m (SSC)
    .sk-ssc-camion-remolque = Truck with trailer N3 18.75 m (SSC)
    .sk-ssc-furgon = Van N1 5.51 m (SSC)
    .sk-ssc-semirremolque = Tractor-semitrailer 16.50 m (SSC)
    .sl-slra-bus = Bus 12.10 m (SLRA)
    .sl-slra-camion = Truck 11.00 m (SLRA)
    .sl-slra-semirremolque = Tractor-semitrailer 15.20 m (SLRA)
    .ss-mrb-bus = Bus DV3 12.10 m (MRB)
    .ss-mrb-camion = Truck DV2 11.00 m (MRB)
    .ss-mrb-semirremolque = Tractor-semitrailer DV4 15.20 m (MRB)
    .ss-mrb-utilitario = 4×4 utility vehicle DV1 5.80 m (MRB)
    .tw-motc-automovil = Passenger car 5.50 m (MOTC)
    .tw-motc-bus = Bus 12.20 m (MOTC)
    .tw-motc-camion = Truck 9.00 m (MOTC)
    .tw-motc-doble-semirremolque-wb18 = Double semitrailer WB18 20.00 m (MOTC)
    .tw-motc-semirremolque-wb12 = Tractor-semitrailer WB12 15.00 m (MOTC)
    .tw-motc-semirremolque-wb15 = Tractor-semitrailer WB15 16.50 m (MOTC)
    .tz-rgdm-automovil = Passenger car 4.80 m (RGDM)
    .tz-rgdm-bus = Bus 12.30 m (RGDM)
    .tz-rgdm-camion = Truck 9.10 m (RGDM)
    .tz-rgdm-camion-remolque = Truck with trailer 19.20 m (RGDM)
    .tz-rgdm-semirremolque = Tractor-semitrailer WB-15 17.40 m (RGDM)
    .ua-hbn-automovil = Passenger car 5.79 m (HBN V.2.3-555)
    .ua-hbn-bus-2-ejes = 2-axle bus 13.00 m (HBN V.2.3-555)
    .ua-hbn-bus-3-ejes = 3-axle bus 14.50 m (HBN V.2.3-555)
    .ua-hbn-camion = Truck 9.15 m (HBN V.2.3-555)
    .ua-hbn-camion-remolque-22 = Truck with trailer 22.00 m (HBN V.2.3-555)
    .ua-hbn-camion-remolque-25 = Truck with trailer 25.25 m (HBN V.2.3-555)
    .ug-urdm-automovil = Passenger car 4.80 m (URDM)
    .ug-urdm-bus = Bus DV-3 12.10 m (URDM)
    .ug-urdm-camion = Truck DV-2 9.10 m (URDM)
    .ug-urdm-semirremolque-17 = Tractor-semitrailer DV-4 16.70 m (URDM)
    .ug-urdm-semirremolque-21 = Tractor-semitrailer DV-5 21.00 m (URDM)
    .ug-urdm-utilitario = 4×4 utility vehicle DV-1 5.80 m (URDM)
    .us-ca-hdm-bus-12 = Bus 12.19 m (HDM)
    .us-ca-hdm-bus-14 = Bus or motor home 13.72 m (HDM)
    .us-ca-hdm-bus-articulado = Articulated bus 18.29 m (HDM)
    .us-ca-hdm-semirremolque-legal = Tractor-semitrailer CA Legal 19.81 m (HDM)
    .us-ca-hdm-semirremolque-staa = Tractor-semitrailer STAA 21.95 m (HDM)
    .yutong-e12 = Yutong E12 (ZK6128BEVG)
    .yutong-e9 = Yutong E9 (ZK6890BEVG)
    .za-redbook-automovil = Passenger car 4.80 m (Red Book 2000)
    .za-redbook-bus = Bus 12.30 m (Red Book 2000)
    .za-redbook-camion = Truck 9.10 m (Red Book 2000)
    .za-redbook-camion-remolque = Truck with trailer 19.20 m (Red Book 2000)
    .za-redbook-semirremolque = Tractor-semitrailer WB-15 17.00 m (Red Book 2000)
    .zm-rda-automovil = Passenger car DV1 5.00 m (RDA)
    .zm-rda-bus = Bus DV4 12.30 m (RDA)
    .zm-rda-camion-11 = Truck DV3 11.00 m (RDA)
    .zm-rda-camion-9 = Truck SU 9.10 m (RDA)
    .zm-rda-utilitario = 4×4 utility vehicle DV2 5.80 m (RDA)

## The markets of the vehicle files, by their Spanish name in lower case,
## without accents and with dashes ("Reino Unido" is reino-unido)

market =
    .alemania = Germany
    .australia = Australia
    .austria = Austria
    .brasil = Brazil
    .chile = Chile
    .ee-uu = USA
    .estados-unidos = United States
    .europa = Europe
    .francia = France
    .indonesia = Indonesia
    .internacional = International
    .internacional-catalogo-en-espanol = International (Spanish catalog)
    .italia = Italy
    .japon = Japan
    .latinoamerica = Latin America
    .mexico = Mexico
    .norteamerica = North America
    .reino-unido = United Kingdom

## The vehicle views in the library

preview =
    .title-side = Dimensioned side view
    .title-plan = Dimensioned plan view
    .title-3d = Three-dimensional view
    .side-length = Overall length: { $value } m
    .plan-length = Overall length { $value } m
    .plan-width = Width { $value } m
    .hitch-to-axle = Hitch to axle: { $value } m

## Rear steering in the library: counter-phase and bogie

rear-steering =
    .steering = Steering
    .front-only = Front only
    .counter-phase = Front and rear in counter-phase
    .bogie-angle = Bogie steering · unit { $unit } (°; + left)
    .choose-mode = Choose a valid steering mode.
    .bogie-degrees = Enter the bogie angle in degrees.
    .bad-setting = Invalid steering setting "{ $token }".
    .no-such-unit = The vehicle has no unit { $unit }.
    .no-bogie = Unit { $unit } has no steerable bogie.
    .bogie-error = Bogie of unit { $unit }: { $error }.

## STLN STEERING and what the number dialogs share. Each $what is the
## subject of the sentence: "The turning radius", "The maximum speed".

steering =
    .title = Steering
    .prompt = Complete the "Steering" dialog:
    .radius = Turning radius (m):
    .not-saved = Not saved: { $error }
    .the-radius = The turning radius
    .the-speed = The speed
    .the-lock-to-lock = The lock-to-lock time
    .not-a-number = { $what } must be a number.
    .not-positive = { $what } must be greater than zero.
    .below-minimum = The turning radius ({ $radius } m) is below the minimum ({ $minimum } m).
    .superelevation-not-a-number = The superelevation must be a number (or empty).
    .superelevation-range = The superelevation ({ $value } %) must be between { $low } and { $high } %.
    .friction-not-a-number = The side friction must be a number (or empty).
    .friction-range = The side friction ({ $value }) must be between { $low } and { $high }.
    .no-curve = The superelevation ({ $superelevation } %) and the friction ({ $friction }) add up to zero or less.

## STLN SIMULATE

simulate =
    .title = Simulate
    .submit = Simulate
    .prompt = Complete the "Simulate" dialog:
    .not-simulated = Not simulated: { $error }
    .speed = Speed (km/h):
    .lock-to-lock = Steering lock-to-lock time (s):
    .lock-to-lock-basis = Source:
    .lock-to-lock-standard = Standard: { $seconds } s
    .lock-to-lock-vehicle = Vehicle: { $seconds } s
    .lock-to-lock-other = Other
    .superelevation = Superelevation (%):
    .side-friction = Side friction:
    .table-friction = { $friction } ({ $standard }, { $speed } km/h)
    .table-friction-from = { $friction } ({ $standard }, from { $speed } km/h)
    .miss-tolerance = Reach tolerance (m):
    .miss-tolerance-not-a-number = The reach tolerance must be a number.
    .miss-tolerance-range = The reach tolerance ({ $value } m) must be between { $low } and { $high } m.

## STLN PROFILE: the dialog and the graph it draws

profile =
    .title = Speed profile
    .prompt = Complete the "Speed profile" dialog:
    .graph-point = Graph point:
    .pick-an-entity = Select an entity of a Steerline path.
    .reverse = There is no speed profile with reverse driving.
    .not-drawn = Not drawn: { $error }
    .max-speed = Maximum speed (km/h):
    .start-speed = Starting speed (km/h):
    .acceleration = Acceleration (m/s²):
    .deceleration = Deceleration (m/s²):
    .marks-every = Marks every (m):
    .the-max-speed = The maximum speed
    .the-start-speed = The starting speed
    .the-acceleration = The acceleration
    .the-deceleration = The deceleration
    .the-marks-spacing = The mark spacing
    .negative-start = The starting speed cannot be negative.
    .start-above-max = The starting speed ({ $start } km/h) cannot exceed the maximum ({ $max } km/h).
    .marks-minimum = The marks must be 1 m apart or more.
    .settings-out-of-range = its settings are outside the ranges of the dialog
    .marks-too-close = its marks are not 1 m apart or more
    .point-not-a-number = the point of its graph is not a number
    .axis-distance = Distance (m)
    .axis-speed = Speed (km/h)
    .graph-title = Speed profile – { $vehicle }
    .table-max = Vmax: { $value } km/h
    .table-min = Vmin: { $value } km/h
    .table-acceleration = Acceleration: { $value } m/s²
    .table-deceleration = Deceleration: { $value } m/s²
    .table-superelevation = Superelevation: { $value } %
    .table-friction = Friction: { $value }
    .table-friction-from-table = Friction: from the { $standard } table

## STLN CLEARANCE

clearance =
    .title = Collisions and clearance
    .prompt = Complete the "Collisions and clearance" dialog:
    .curbs = Curbs (wheels)
    .obstacles = Walls and obstacles (body)
    .pick = Select in the drawing
    .curb-gap = Clearance to curbs (m):
    .obstacle-gap = Clearance to obstacles (m):
    .outline = Draw the clearance
    .pick-curb = Select a curb:
    .pick-obstacle = Select an obstacle:
    .nothing-chosen = Select curbs or obstacles.
    .no-lines = There are no lines on the selected layers.
    .gap-range = The clearance must be from 0 to 10 m.
    .unread =
        { $count ->
            [one] { $count } object on the selected layers cannot be compared.
           *[other] { $count } objects on the selected layers cannot be compared.
        }
    .picked-unread = That object cannot be compared.
    .layer-missing = Layer { $layer } has no visible lines.
    .xref-not-loaded = External reference not loaded: { $name }.

## Drawing, redoing and selecting paths. $path is the id of the path.

edit =
    .no-paths = The drawing has no Steerline paths.
    .no-such-path = There is no path { $path } in the drawing.
    .not-steerline = That is not a Steerline path.
    .pasted-copy = That entity is a pasted copy of path { $path }.
    .template-not-simulated = Templates are not simulated.
    .reverse-not-simulated = Reverse driving is not simulated.
    .missing-height = A unit has no height: it is not drawn in 3D.
    .no-trailer = The vehicle has no trailer.
    .not-uncoupled = The path is not uncoupled.
    .invalid-vehicle = The vehicle "{ $vehicle }" is not valid ({ $reason }).
    .invalid-vehicle-of-path = The vehicle "{ $vehicle }" of path { $path } is not valid ({ $reason }).
    .segment-too-long-in-path = Path { $path }: the segment to point { $point } is { $travel } m long: the maximum is 2 km.
    .segment-would-be-too-long = The segment to point { $point } would be { $travel } m long: the maximum is 2 km.
    .not-all-added = OCS accepted { $added } of { $count } entities; nothing was drawn.
    .added-entities-left = OCS did not remove { $left } of the entities it added.
    .appid-not-registered = The STEERLINE application could not be registered.
    .path-not-saved = Path { $path } could not be saved ({ $error }); nothing was drawn.
    .old-entities-left = OCS did not remove { $refused } of { $count } earlier entities of path { $path }.
    .entities-left = OCS did not remove { $refused } of { $count } entities of path { $path }.
    .record-not-removed = The record of path { $path } was not removed ({ $error }).
    .settings-not-saved = The settings could not be saved ({ $error }).
    .style-not-applied = The style was not applied: { $problem }.
    .style-not-saved = The style could not be saved ({ $error }).
    .not-redrawn = Path "{ $path }" was not redrawn: { $reason }
    .path-changed = Path { $path } changed in the drawing.
    .path-unreadable = Path { $path } cannot be read ({ $error }).
    .path-unreadable-because = Path "{ $path }" cannot be read: { $reason }
    .pick-path-to-edit = Select the path to edit:
    .pick-point-to-move = Select the point to move:
    .new-start-position = New position of the start point:
    .new-point-position = New position of point { $point }:
    .point-behind = That point is behind the vehicle.
    .point-too-close = That point is too close to the vehicle.
    .point-no-longer-reached = That point is no longer reached.
    .point-inside-circle = That point is inside the turning circle.
    .point-ahead-of-rear-axle = That point is ahead of the rear axle.
    .point-inside-rear-circle = That point is inside the turning circle of the rear axle.
    .point-unreachable = That point cannot be reached.
    .no-segment-left = With the point there, no segment is left.
    .no-segment-with-vehicle = With { $vehicle }, path { $path } has no segment.
    .pick-path-to-redo-with = Select the path to redo with { $vehicle } ({ $id }):
    .pick-path-to-uncouple = Select the path to uncouple:
    .pick-uncoupling-point = Select the uncoupling point:
    .pick-path-to-couple = Select the path to couple:
    .pick-path-to-delete = Select the path to delete:
    .single-segment = Path { $path } has a single segment.
    .sheet-point = Sheet point:

## STLN DRIVE: driving. In brackets, the current mode and radius.

drive =
    .no-paths = The drawing has no paths.
    .pick-path-to-continue = Select the path to continue:
    .pick-path-to-branch = Select the path to continue from its end:
    .pick-path-to-copy = Select the path to copy:
    .start-point = Start point (Enter ends):
    .start-direction = Start direction (Enter ends):
    .next-free = Next point [free mode, { $radius }] (Enter ends):
    .next-arc = Next point [arc mode, { $arc }] (Enter ends):
    .next-straight = Next point [straight mode] (Enter ends):
    .next-reverse-free = Next point of the rear axle, in reverse [free mode, { $radius }] (Enter ends):
    .next-reverse-arc = Next point of the rear axle, in reverse [arc mode, { $arc }] (Enter ends):
    .next-reverse-straight = Next point of the rear axle, in reverse [straight mode] (Enter ends):
    .radius = radius { $value } m
    .min-radius = minimum radius { $value } m
    .rear-radius = rear axle radius { $value } m
    .min-rear-radius = minimum rear axle radius { $value } m
    .arc-of = arc of { $degrees }°, radius { $value } m
    .rear-arc-of = arc of { $degrees }°, rear axle radius { $value } m
    .radius-last-arc = radius { $value } m; last arc: { $degrees }°
    .rear-radius-last-arc = rear axle radius { $value } m; last arc: { $degrees }°
    .point-behind = Point behind the vehicle.
    .point-too-close = Point too close to the vehicle.
    .point-inside-circle = Point inside the turning circle.
    .cannot-drive-there = Cannot drive to that point.
    .point-ahead-of-rear-axle = Point ahead of the rear axle.
    .point-too-close-to-rear-axle = Point too close to the rear axle.
    .point-inside-rear-circle = Point inside the turning circle of the rear axle.
    .cannot-reverse-there = Cannot reverse to that point.
    .too-close-to-start = Point too close to the start point.

## STLN FOLLOW: following a line already drawn.

follow =
    .pick-line = Select the line for the vehicle to follow:
    .not-a-line = Select a line, an arc, a polyline, a spline or an alignment.
    .cannot-follow = The vehicle cannot follow that line.
    .too-long = The line is { $length } km long: the maximum is { $max } km.

## The driven path and its simulation

geometry =
    .segment-too-long = The segment would be { $travel } m long: the maximum is 2 km.
    .no-curve = Superelevation plus friction must be greater than 0.
    .invalid-settings = The speed and the lock-to-lock time must be greater than 0.
    .clicks-do-not-match = The path could not be simulated: its clicks do not match the drawn path.
    .not-simulated = The path could not be simulated.

## STLN SHEET: the table it draws, "Label: value". The source is the one
## in the vehicle data, untranslated.

stamp =
    .name = Name: { $value }
    .source = Source: { $value }
    .width = Width: { $value } m
    .height = Height: { $value }
    .height-of-unit = Height of unit { $unit }: { $value }
    .track = Track: { $value } m
    .steering-angle = Steering angle: { $value }°
    .rear-only = Steering: rear only
    .skid-steer = Steering: skid steering
    .articulated = Steering: center articulation
    .front-steer-articulated = Steering: front and articulation
    .articulation = Maximum articulation: { $value }°
    .counter-phase = Steering: counter-phase
    .front-only = Steering: front only
    .bogie = Bogie of unit { $unit }: { $value }°
    .min-radius = Minimum radius: { $value } m
    .speed = Speed: { $value } km/h
    .lock-to-lock = Lock-to-lock time: { $value } s
    .superelevation = Superelevation: { $value } %
    .friction = Friction: { $value }
    .friction-table = Friction: from the { $standard } table

## Templates and corners: the labels they draw and why a saved one is not
## valid

template =
    .outer-wheel = R outer wheel
    .outer-body = R outer body
    .inner = R inner
    .radius-label = { $name } { $value } m
    .turn-of = Turn of { $angle }°
    .front-axle = R front axle { $value } m
    .inner-rear-wheel = R inner rear wheel { $value } m
    .entry = Entry { $value } m
    .exit = Exit { $value } m
    .bad-angle = the angle of its template ({ $angle }°) is not between { $low } and 180°
    .bad-radius = the radius of its template is not a positive number
    .bad-length = an entry or exit length of its template is not a number of 0 m or more

## STLN TEMPLATE and STLN CORNER: the dialogs

template-dialog =
    .template-title = Turn template
    .corner-title = Corner turn
    .template-prompt = Complete the "Turn template" dialog:
    .corner-prompt = Complete the "Corner turn" dialog:
    .start-point = Start point:
    .start-direction = Start direction:
    .not-drawn = Not drawn: { $error }
    .angle = Angle (°):
    .turn-angle = Turn angle (°):
    .side = Side:
    .left = Left
    .right = Right
    .radius = Radius (m):
    .entry = Entry distance (m):
    .exit = Exit distance (m):
    .labels = Labels:
    .yes = Yes
    .no = No
    .the-entry = The entry distance
    .the-exit = The exit distance
    .angle-not-listed = The angle ({ $angle }°) must be one of these: { $angles }.
    .angle-listed = The angle must be one of these: { $angles }.
    .angle-not-whole = The angle ({ $angle }°) must be a whole number of degrees.
    .angle-range = The angle ({ $angle }°) must be between { $low }° and 180°.
    .angle-not-a-number = The angle must be a number between { $low }° and 180°.
    .bad-side = The side must be left or right.
    .radius-not-a-number = The radius must be a number.
    .bad-labels = The labels must be yes or no.
    .leg-too-short = { $what } ({ $value } m) must be at least { $min } m.
    .too-long = With a radius of { $radius } m a segment travels { $travel } m: the maximum is 2 km.
    .corner-too-long = With that radius ({ $radius } m) and those lengths a segment travels { $travel } m: the maximum is 2 km.

## The style of the paths: its components and why one is not valid
## (phrases that follow "The style was not applied:")

style =
    .path = Path (front axle)
    .body = Body (swept path)
    .front-wheels = Front wheels
    .rear-wheels = Rear wheels
    .silhouettes = Outlines
    .simulation = Simulation
    .clearance = Clearance
    .bad-color = the color of "{ $name }" must be an index from 1 to 255 or ByLayer
    .bad-weight = the lineweight of "{ $name }" is not one of the OCS lineweights
    .unnamed-linetype = the linetype of "{ $name }" has no name
    .unknown-hatch = the hatch "{ $pattern }" is not one Steerline knows ({ $known })
    .transparency-range = the fill transparency must be from 0 to { $max } %
    .spacing-range = the hatch spacing must be from { $low } to { $high } m
    .every-range = outlines by distance go every { $low } to { $high } m, or 0 for none
    .default-not-saved = The default style could not be saved in { $path }.
    .no-default = No default style is saved ({ $path }).
    .default-unreadable = The default style in { $path } cannot be read: { $why }.

## The style section of the settings dialog. "ByLayer" and the lineweights
## are written as in OCS.

style-dialog =
    .not-applied = Not applied: { $error }
    .component = { $name }:
    .color = Color:
    .linetype = Linetype:
    .lineweight = Lineweight:
    .by-layer = ByLayer
    .continuous = Continuous
    .body-fill = Swept path fill:
    .fill = Fill:
    .no-fill = None
    .solid = Solid
    .hatch = Hatch { $pattern }
    .transparency = Transparency (%):
    .hatch-spacing = Hatch spacing (m):
    .silhouettes-every = Outlines every (m):
    .save-default = Save as default
    .load-default = Use the default
    .pick-linetype = Choose a linetype from the list for "{ $name }".
    .pick-lineweight = Choose a lineweight from the list for "{ $name }".
    .pick-fill = Choose a fill from the list.
    .the-transparency = The transparency
    .the-hatch-spacing = The hatch spacing
    .the-silhouettes-spacing = The outline spacing
    .no-user-folder = The user folder was not found.

## The paths saved in the drawing and why one cannot be opened (phrases that
## follow "… is damaged:")

store =
    .unknown-format = The path saved in the drawing has an unknown format.
    .newer = The path was saved by a newer Steerline (format { $version }; this version reads up to { $known }).
    .no-version = The path saved in the drawing does not state its version.
    .damaged = The path saved in the drawing is damaged: { $why }.
    .path-damaged = Path { $path } saved in the drawing is damaged: { $problem }.
    .other-path = The drawing record "{ $record }" holds path "{ $path }"; it is not used.
    .bad-scale = the drawing scale (meters per unit) is not a positive number
    .bad-start = the start point or its direction is not a number
    .steering-count = it has { $modes } driving modes for { $points } points
    .node-count = it has { $marks } click marks for { $points } points
    .initial-units = it has { $poses } initial unit poses for { $units } vehicle units, or one is not a number
    .trail-count = it has { $trails } drag trails for { $points } points
    .trail-not-dragged = point { $point } has a drag trail but is not a dragged click
    .bad-trail = the drag trail of point { $point } is longer than 2 km or has a point that is not a number
    .open-last-click = the last point does not end a click
    .bad-point = point { $point } is not a number
    .bad-free-steering = the free driving of point { $point } has a radius, speed, time or friction that is not positive, or a friction or superelevation outside the ranges of the Steering dialog
    .bad-arc-radius = the arc of point { $point } has a radius that is not a positive number
    .bad-simulation = its simulation settings have a speed, time or friction that is not positive, a friction or superelevation outside the ranges of the Simulate dialog, or a superelevation and friction that add up to zero or less
    .bad-miss-tolerance = the reach tolerance of its simulation is not between { $low } and { $high } m
    .rear-steering-format = rear steering needs format 11 or later
    .format-12 = rear-only, skid or center-articulation steering, and the center wheel (track 0), need format 12 or later
    .format-13 = Free clicks without a drag and drags that follow the cursor need format 13 or later
    .format-14 = front steering with frame articulation needs format 14 or later
    .format-15 = a unit's body plan of rectangles needs format 15 or later
    .format-20 = the uncoupling point needs format 20 or later
    .format-22 = the load of a telescoping reach and a rear axle steered by the articulation need format 22 or later
    .format-23 = a click that follows a line needs format 23 or later
    .bad-uncoupling = it uncouples at point { $point } but its last click is { $last }
    .uncoupled-rigid = it uncouples a vehicle with no trailer
    .bad-profile = its speed profile is not valid: { $why }

## STLN CUSTOM: the "Create vehicle" dialog

# .suggested-name: the suggested name, the base vehicle's followed by the mark.
# .own-vehicle-of and .copy-*: what is written in the custom vehicle's file, its source.
custom =
    .title = Create vehicle
    .save = Save
    .prompt = Complete the "Create vehicle" dialog:
    .name = Vehicle name:
    .suggested-name = { $base } (custom)
    .suggested-name-numbered = { $base } (custom { $n })
    .measures-metres = Dimensions (meters)
    .measures-metres-degrees = Dimensions (meters and degrees)
    .unit-metres = Unit { $unit } (meters)
    .unit-metres-degrees = Unit { $unit } (meters and degrees)
    .angles = Angles (degrees)
    .length = Overall length (m):
    .width = Body width (m):
    .height = Overall height (m, 0 if unknown):
    .front-overhang = Front overhang (bumper to axle) (m):
    .front-of-hitch = Front ahead of the hitch (m; negative if it starts behind it):
    .wheelbase = Wheelbase (m):
    .front-to-rear-axle = Front to rear axle (m):
    .rear-overhang = Rear overhang (axle to bumper) (m):
    .corner-chamfer = Corner rounding / chamfer (m):
    .front-axle-position = Front axle, from the front (m):
    .front-track = Front track (m):
    .front-tyre = Front tire width (m):
    .rear-track = Rear track (m):
    .rear-tyre = Rear tire width (m):
    .counter-phase-front-lock = Front lock in counter-phase (°):
    .counter-phase-rear-lock = Rear lock in counter-phase (°):
    .bogie-lock = Steerable bogie lock (°):
    .articulation-joint = Articulation joint, behind the front axle (m):
    .frame-articulation = Frame articulation lock (°):
    .articulation-ratio = Rear axle steering relative to the articulation (ratio):
    .reach-hitch = Reach hitch, behind the load bunk (m):
    .hitch = Hitch behind the rear axle (m):
    .towed = Hitch to axle (m):
    .between-bunks = Between the two load bunks (m):
    .max-steer = Maximum steering angle (°)
    .two-wheel-front-lock = Front lock in two-wheel mode (°)
    .max-rear-steer = Maximum rear steering angle (°)
    .skid-steer-angle = Equivalent kinematic angle in skid steering (°)
    .articulated-steer-angle = Kinematic front axle angle in center articulation (°)
    .front-wheel-steer = Maximum front wheel angle on its frame (°)
    .max-articulation = Maximum articulation angle (°)
    .field-label = { $label }:
    .unit-label = Unit { $unit }: { $label }
    .unit-prefix = Unit { $unit }:
    .reserved-id = The id "{ $id }" cannot be used: Windows reserves that name for a device.
    .invalid-id = The id "{ $id }" cannot be used: use only unaccented letters, digits, "-" or "_", without spaces.
    .taken-id = A vehicle with the id "{ $id }" already exists (in the library or custom).
    .name-missing = Enter a name for the vehicle.
    .not-text = "{ $key }" must be text.
    .measure-not-a-number = The dimension "{ $measure }" is not a number.
    .measures-do-not-fit = The dimensions do not add up: { $reason }
    .no-folder = The custom vehicles folder was not found.
    .not-saved = The vehicle was not saved: { $error }.
    .own-vehicle-of = Custom vehicle from { $base }
    .copy-unchanged = copy of "{ $id }" without dimension changes
    .copy-changed = copy of "{ $id }" with dimensions changed by the user
    .copy-unchanged-of = copy of "{ $id }" (from "{ $origin }") without dimension changes
    .copy-changed-of = copy of "{ $id }" (from "{ $origin }") with dimensions changed by the user
    .height-rule = Derived from the base vehicle "{ $base }": it is its height, unchanged in Create vehicle, although the length or width of the unit changed.

## What the engine says about a vehicle that is not valid, about its rear
## steering and about the vehicle files. Each $field arrives already named:
## with its key, "rear overhang (rear_overhang)", for a file; with its label
## only, in the "Create vehicle" dialog. Numbers arrive written.

engine =
    .unit-in-file = unit { $unit }:
    .not-a-number = not a number
    .infinity = infinity
    .minus-infinity = minus infinity
    .missing = missing
    .is = is { $value }
    .no-units = the vehicle has no units
    .max-steer = { $field }: { $value } is outside the range (0°, 80°)
    .max-articulation = { $field }: must be finite and not negative (is { $value })
    .rear-steering = { $field }: { $error }
    .not-finite = { $field } must be finite (is { $value })
    .not-positive = { $field } must be positive (is { $value })
    .negative = { $field } must be finite and not negative (is { $value })
    .height = { $field } must be a positive number (is { $value })
    .height-source = the height needs a source and a location ({ $document } and { $locator })
    .height-rule = a reference height needs its rule ({ $rule })
    .missing-steer-axle = { $field } is required
    .steer-axle-at-front = { $position_field } ({ $position }) must equal { $front_field } ({ $front })
    .wheelbase = { $field } must be positive (is { $value })
    .joint = { $field }: the { $joint_field } must lie between the two axles, more than 0 m and less than { $wheelbase } m behind the front axle (is { $value })
    .steer-axle-on-towed = { $field } is only allowed on unit 1 or on the trailer of a load
    .guided-axle = { $field } must be at the load bunk or ahead of it, and at least { $least } m ahead of the rear axle
    .towed-front = { $front_field } ({ $front }) must be { $axle_field } − { $towed_field } ({ $from_hitch })
    .towed-from-hitch = { $field } is required and positive on a towed unit ({ $given })
    .hitch = { $field } is required and finite when the unit tows unit { $next } ({ $given })
    .length = { $sum } = { $total } does not match { $length_field } = { $length }
    .body = { $field }: { $error }
    .body-part = rectangle { $part } must lie within the length, starting before it ends, with a positive width (it runs from { $from } to { $to } m and is { $width } m wide)
    .body-gap = no rectangle covers the unit { $at } m behind its front
    .body-width = the widest rectangle is { $widest } m wide and must match { $width_field } ({ $width } m)
    .body-chamfer = has sharp corners: { $chamfer } must be 0
    .body-wheels = at the { $axle } it is { $width } m wide, narrower than its wheels ({ $wheels } m)
    .rear-only-needs-rigid = rear-only steering needs a rigid vehicle with a single body
    .skid-steer-needs-rigid = skid steering needs a rigid vehicle with a single body
    .articulation-needs-one-body = center articulation needs a vehicle drawn as one body
    .counter-phase-needs-rigid = counter-phase steering needs a rigid vehicle with a single body
    .front-lock-range = { $field } must be between 0° and 80°, both excluded
    .rear-lock-range = { $field } must be between 0° and 90°, both excluded
    .lock-ratio = the ratio between the steering locks is out of range
    .articulation-range = { $field } must be between 0° and { $limit }, both excluded
    .manual-needs-towed-unit = manual bogie steering needs a towed unit
    .max-angle-range = { $field } must be between 0° and 90°, both excluded
    .angle-over-limit = the angle { $angle } exceeds the limit of ±{ $limit }
    .articulation-steer-needs-towed-unit = steering the rear axle by the articulation needs a towed unit
    .articulation-steer-range = { $field } must be greater than 0 and at most 2
    .reach-needs-trailer = the load of a telescoping reach must sit between the towing unit and its trailer
    .reach-range = { $field } must be greater than 0 and leave at least { $reach } m of reach to the axle it guides
    .reach-bunk = { $hitch } of the load must be 0 and, if its trailer has no { $axle }, so must { $towed } of the trailer
    .reach-trailer-steering = not allowed on the trailer of a load
    .no-counter-phase = This unit has no counter-phase rear steering.
    .no-manual = This unit has no manual rear axle steering.
    .at-line = line { $line }: { $what }
    .prefixed = { $subject }: { $detail }
    .missing-field = the field "{ $field }" is missing
    .duplicate-key = the field "{ $field }" is repeated
    .not-a-number-value = a value is not of the expected type: it must be a number
    .wrong-type = a value is not of the expected type
    .unknown-value = the value "{ $value }" is not recognized
    .malformed = the file is not valid TOML
    .folder-unreadable = the folder could not be read ({ $why })
    .file-unreadable = the file could not be read ({ $why })
    .io-not-found = it does not exist
    .io-permission-denied = permission denied
    .io-already-exists = a file with that name already exists
    .io-not-a-directory = part of the path is a file, not a folder
    .io-is-a-directory = it is a folder, not a file
    .io-storage-full = the disk is full
    .io-read-only = the disk is read-only
    .io-not-utf8 = it is not UTF-8 text
    .io-code = system error { $code }
    .io-other = system error
    .reserved-id = id "{ $id }": Windows reserves that name for a device
    .invalid-id = id "{ $id }": use only unaccented letters, digits, "-" or "_"
    .file-exists = the file { $path } already exists
    .folder-not-created = the folder { $path } could not be created: { $why }
    .file-not-written = { $path } could not be written: { $why }

## The fields of a vehicle, as a message names them

field =
    .height-metres = overall height
    .height-document = height source
    .height-locator = height location
    .height-derived = height rule
    .length-sum = front overhang + wheelbase + rear overhang
    .wheelbase = wheelbase
    .steer-axle-position = front axle position
    .rear-axle-position = rear axle position
    .steer-axle-tyre = front axle tire
    .rear-axle-tyre = rear axle tire
    .steer-axle-track = front axle track
    .rear-axle-track = rear axle track
    .tyre-width = tire width
    .track = track
    .position = position
    .hitch = hitch behind the rear axle
    .towed = hitch to axle distance
    .front-overhang = front overhang
    .rear-overhang = rear overhang
    .corner-chamfer = corner chamfer
    .max-articulation = maximum articulation angle
    .max-steer = maximum steering angle
    .rear-steering = rear steering
    .front-lock = front lock in counter-phase
    .rear-lock = rear lock in counter-phase
    .max-angle = steerable bogie lock
    .joint = articulation joint
    .articulation-ratio = ratio of steering to articulation
    .reach-hitch = reach hitch
    .steer-axle = front axle
    .rear-axle = rear axle
    .length = overall length
    .width = body width
    .body = body plan
