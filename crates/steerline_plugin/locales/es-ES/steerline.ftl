# Steerline en castellano: el texto original, del que sale cada traducción.
#
# Las claves (a la izquierda del «=») no se traducen; tampoco los nombres de
# comando (STLN …), de capa (STEERLINE-…) ni de registro. Cada { $valor }
# se conserva, con el mismo nombre, en todos los idiomas. Los números llegan
# ya escritos, con el separador decimal del idioma.

## El complemento

plugin =
    .description = Trayectorias de giro de vehículos: huella barrida por buses y camiones sobre el plano.

## Textos comunes

common =
    .ok = Aceptar
    .close = Cerrar
    .cancel = Cancelar
    .point-not-valid = El punto no es válido.
    .pick-an-entity = Elija una entidad de una trayectoria.
    .pick-the-path = Elija la trayectoria:

## La cinta: grupos y botones. Un salto de línea parte el rótulo en dos.

ribbon =
    .vehicle = Vehículo
    .library = Biblioteca
    .create-vehicle =
        Crear
        vehículo
    .path = Trayectoria
    .drive = Conducir
    .follow =
        Seguir
        línea
    .continue = Continuar
    .continue-as-new = Continuar como nueva
    .copy-and-continue = Copiar y continuar
    .corner = Esquina
    .free = Libre
    .straight = Recto
    .arc = Arco
    .reverse = Marcha atrás
    .edit = Editar
    .remove-segment = Quitar tramo
    .change-vehicle =
        Cambiar
        vehículo
    .uncouple = Desenganchar
    .couple = Enganchar
    .sheet = Ficha
    .simulate = Simular
    .profile = Perfil
    .clearance = Choques
    .view-3d = Vista 3D
    .delete = Borrar
    .settings = Configuración
    .commands = Comandos

## La línea de comandos

commands =
    .extra-word = Sobra «{ $word }».
    .unknown = Comando desconocido: { $command }.
    .action = Acción <DRIVE>:
    .vehicle-id = Id del vehículo <ninguno>:

## El cuadro «Comandos de Steerline» (STLN COMMANDS): lo que hace cada
## comando, en una línea. El comando lo pone el complemento, sin traducir.

help =
    .ask = Pide la acción; con Enter, conduce.
    .drive = Conduce el vehículo actual por el plano.
    .follow = Recorre con el vehículo actual una línea ya dibujada.
    .continue = Continúa una trayectoria desde donde terminó.
    .continue-new = Trayectoria nueva desde el final de otra, que no cambia.
    .copy = Duplica una trayectoria y continúa la copia.
    .edit = Modifica los clics de una trayectoria.
    .remove-segment = Quita el último tramo de una trayectoria dibujada.
    .change-vehicle = Rehace una trayectoria con ese vehículo o con uno de la biblioteca.
    .uncouple = Deja el remolque en un punto y sigue solo con el tractor.
    .couple = Vuelve a enganchar el remolque de una trayectoria desenganchada.
    .free = Modo por defecto: el vehículo sigue al cursor.
    .straight = Al conducir, cada punto sigue la dirección actual.
    .arc = Arco de radio fijo; el punto fija su ángulo.
    .reverse = Al conducir, cambia entre marcha atrás y adelante.
    .steering = Ajuste avanzado: radio de giro del Libre y del Arco.
    .sheet = Ficha del vehículo junto a la trayectoria.
    .simulate = Simula una trayectoria con velocidad y la dibuja encima.
    .profile = Velocidad de operación a lo largo de una trayectoria.
    .clearance = Marca dónde la trayectoria toca soleras u obstáculos.
    .view-3d = Muestra u oculta los vehículos 3D sobre la trayectoria.
    .template = Giro estándar del vehículo, con sus radios rotulados.
    .corner = Giro de cualquier ángulo con entrada, salida y rótulos.
    .style = Color, tipo de línea, grosor y relleno de las trayectorias.
    .delete = Quita una trayectoria dibujada.
    .library = Lista los vehículos o fija el actual.
    .custom = Define un vehículo propio a partir de ese vehículo o el actual.
    .settings = Unidades del dibujo, norma de la fricción lateral y estilo de las trayectorias.
    .commands = Lista estos comandos.

commands-dialog =
    .title = Comandos de Steerline
    .prompt = Cierre el cuadro «Comandos de Steerline»:

## El vehículo actual y la conducción en curso

steerline =
    .no-drive = No hay una conducción en curso.
    .other-drawing = La conducción era de otro dibujo.
    .not-found-with-rejected = { $error } Vehículos propios rechazados: { $reasons }
    .no-such-vehicle = No hay un vehículo con id «{ $id }».
    .rejected = Vehículo propio rechazado: { $reason }
    .current-vehicle-missing = No se encuentra el vehículo actual «{ $id }».

## STLN FINISH

mailbox =
    .nothing = No hay nada de Steerline por terminar.
    .superseded = No se dibujó nada: otro comando empezó antes.
    .other-drawing = No se dibujó nada: la trayectoria era de otro dibujo.

## Lo que se recuerda entre sesiones

remember =
    .not-saved = No se pudo recordar el vehículo actual en { $path }.

## Unidades del dibujo: los nombres de OCS (su catálogo es-ES)

units =
    .from-drawing = Según el dibujo
    .millimeters = Milímetros
    .centimeters = Centímetros
    .meters = Metros
    .kilometers = Kilómetros
    .inches = Pulgadas
    .feet = Pies
    .miles = Millas
    .yards = Yardas

## Por qué no se lee un registro guardado (configuración o estilo)

record =
    .unknown-format = tiene un formato desconocido
    .cut-or-invalid = su texto está cortado o no es válido
    .newer = se guardó con una versión más nueva de Steerline (formato { $version }; esta versión entiende hasta el { $known })
    .missing-data = le falta un dato o un dato no tiene el formato esperado
    .no-version = no indica su versión

## De dónde sale la altura de una unidad

height =
    .published = fabricante
    .design = norma
    .reference = referencia
    .declared = declarada
    .no-source = sin fuente

## STLN SETTINGS y STLN STYLE: el cuadro, con sus tres
## secciones

settings =
    .title = Configuración de Steerline
    .units = Unidades
    .drawing-units = Unidades del dibujo:
    .standard = Norma
    .side-friction-table = Tabla de fricción lateral:
    .style = Estilo
    .prompt = Complete el cuadro «Configuración de Steerline»:

## La norma de la fricción lateral: su nombre en la lista de Configuración, su
## nombre corto en la nota de los cuadros, en la ficha y en el perfil, y el
## error de una tabla que guardó una versión más nueva. Los nombres de las
## normas no se traducen.

standard =
    .mop = MOP (Chile)
    .aashto = AASHTO (EE. UU.)
    .es-3-1-ic = Norma 3.1-IC (España)
    .fr-setra-2006 = Sétra 2006, confort (Francia)
    .it-dm-2001-extraurbane = DM 2001 extraurbane (Italia)
    .it-dm-2001-urbane = DM 2001 urbane (Italia)
    .jp-kozorei = Kozorei (Japón)
    .kr-gujo = Gujo Gyuchik (Corea)
    .cn-cjj-37 = CJJ 37-2012 (China)
    .mx-nom-004 = NOM-004-SEDATU-2023 (México)
    .mx-sct-2018 = SCT 2018, intersecciones (México)
    .pe-dg-2018 = DG-2018 (Perú)
    .br-dner-1999 = DNER 1999 (Brasil)
    .au-mrwa-2026 = MRWA 2026 (Australia Occidental)
    .au-austroads-2026 = Austroads 2026 (Australia)
    .se-vgu-2024 = VGU 2024 (Suecia)
    .fi-lo-30 = LO 30/2013 (Finlandia)
    .pl-wr-d-24 = WR-D-24-2 (Polonia)
    .no-v120 = N-V120 (Noruega)
    .tw-motc-2026 = MOTC 2026 (Taiwán)
    .dk-vejregler-2023 = Vejregler 2023 (Dinamarca)
    .ca-bc-moti-2019 = BC MoTI 2019 (Canadá)
    .ke-rdm-2025 = RDM 1.3 (Kenia)
    .py-mopc-2019 = MOPC 2019 (Paraguay)
    .id-pdgj-2021 = PDGJ 2021 (Indonesia)
    .il-hanchayot-2020 = Hanchayot 2020 (Israel)
    .za-red-book-2000 = Red Book 2000 (Sudáfrica)
    .gh-rdg-2023 = RDG 2023 (Ghana)
    .hn-soptravi-1996 = SOPTRAVI 1996 (Honduras)
    .am-hhshn-2022 = HHShN 32-01 (Armenia)
    .mz-ane-2019 = ANE 2019 (Mozambique)
    .us-ca-hdm-2023 = HDM 2023 (California)
    .tz-rgdm-2011 = RGDM 2011 (Tanzania)
    .zm-rda-2019 = RDA 2019 (Zambia)
    .mw-lvrm-2020 = LVRM 2020 (Malaui)
    .et-era-2013 = ERA 2013 (Etiopía)
    .ss-mrb-2013 = MRB 2013 sin pavimentar (Sudán del Sur)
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
    .ss-mrb-2013-short = MRB 2013 sin pavimentar
    .newer = La tabla de fricción lateral del dibujo se guardó con una versión más nueva de Steerline.

## STLN LIBRARY: el cuadro de la biblioteca de vehículos

library =
    .title = Biblioteca de vehículos — Seleccionar vehículo actual
    .change-title = Biblioteca de vehículos — Cambiar vehículo
    .select = Seleccionar vehículo
    .prompt = Seleccione un vehículo en el cuadro:
    .no-vehicles = No hay vehículos disponibles.
    .category = Categoría / Norma
    .vehicle = Vehículo
    .view = Vista
    .view-side = Lateral
    .view-plan = Planta
    .view-3d = 3D
    .dimensions = Dimensiones
    .turning-and-configuration = Giro y configuración
    .overall-length = Largo total
    .width = Ancho
    .max-width = Ancho máximo
    .wheelbase = Distancia entre ejes
    .wheelbase-unit-1 = Entre ejes · unidad 1
    .front-overhang = Voladizo delantero
    .front-overhang-unit-1 = Voladizo del. · unidad 1
    .rear-overhang = Voladizo trasero
    .rear-overhang-unit-1 = Voladizo tras. · unidad 1
    .overall-height = Altura total
    .height-of-unit = Altura · unidad { $unit }
    .no-data = Sin dato
    .min-front-axle-radius = Radio mín. al eje delantero
    .outer-tyre-radius = Radio al borde del neumático delantero exterior
    .max-steer = Dirección máxima
    .steering = Dirección
    .rear-only = Solo eje trasero
    .skid-steer = Deslizamiento diferencial
    .articulated = Articulación central
    .front-steer-articulated = Ruedas delanteras y articulación
    .outer-front-wheel-radius = Radio al centro de la rueda delantera exterior
    .rear-lock = Giro trasero a tope
    .max-articulation = Articulación máxima
    .variant = Variante
    .market = Mercado

## Biblioteca: las categorías de la lista

category =
    .all = Todas las categorías
    .redevu = Chile — REDEVU
    .red-urban = Chile — RED Urbano
    .aashto = AASHTO
    .dg2018 = DG-2018
    .es-3-1-ic = España — 3.1-IC
    .jp-kozorei = Japón — Kozorei
    .kr-gujo = Corea — Gujo Gyuchik
    .cn-jtg-d20 = China — JTG D20
    .mx-sct = México — SCT
    .br-dnit = Brasil — DNIT
    .au-austroads = Australia — Austroads
    .nz-rts18 = Nueva Zelanda — RTS 18
    .se-vgu = Suecia — VGU
    .fi-vayla = Finlandia — Väylävirasto
    .pl-wrd31 = Polonia — WR-D-31-1
    .no-n100 = Noruega — N100
    .tw-motc = Taiwán — MOTC
    .dk-vejregler = Dinamarca — Vejregler
    .ca-bc-moti = Canadá (Columbia Británica) — BC MoTI
    .hk-tpdm = Hong Kong — TPDM
    .ke-rdm = Kenia — RDM 1.3
    .nl-crow = Países Bajos — CROW
    .ss-mrb = Sudán del Sur — MRB
    .lr-mpw = Liberia — MPW
    .sl-slra = Sierra Leona — SLRA
    .ug-urdm = Uganda — URDM
    .et-era = Etiopía — ERA
    .lt-r3601 = Lituania — R 36-01
    .la-rdm = Laos — RDM
    .mw-lvrm = Malaui — LVRM
    .ng-fmw = Nigeria — FMW
    .zm-rda = Zambia — RDA
    .tz-rgdm = Tanzania — RGDM
    .ca-on-mto = Canadá (Ontario) — MTO
    .ca-ab-hgdg = Canadá (Alberta) — HGDG
    .us-ca-hdm = EE. UU. (California) — HDM
    .ua-hbn = Ucrania — HBN V.2.3-555
    .mz-ane = Mozambique — ANE
    .am-hhshn = Armenia — HHShN 32-01
    .hr-hc = Croacia — HC
    .hn-soptravi = Honduras — SOPTRAVI
    .gh-rdg = Ghana — RDG
    .is-vhr = Islandia — Veghönnunarreglur
    .sk-ssc = Eslovaquia — SSC
    .cz-metodika = Chequia — Metodika 2015
    .za-redbook = Sudáfrica — Red Book 2000
    .il-hanchayot = Israel — Hanchayot
    .lv-lvc = Letonia — LVC
    .ie-dngeo = Irlanda — DN-GEO-03060
    .id-pdgj = Indonesia — PDGJ
    .car = Comercial — Automóvil / Sedán
    .suv = Comercial — SUV
    .pickup = Comercial — Pickup / Camioneta
    .van = Comercial — Furgón
    .truck = Comercial — Camión
    .tractor = Comercial — Tractocamión
    .bus = Comercial — Bus
    .motorcycle = Comercial — Motocicleta
    .cycles = Comercial — Ciclos
    .commercial = Comercial
    .emergency = Especial — Emergencias
    .fire = Especial — Bomberos
    .port = Especial — Portuario
    .heavy-haulage = Especial — Transporte pesado
    .mining = Especial — Minería
    .mobile-crane = Especial — Grúa móvil
    .construction = Especial — Maquinaria de obra
    .custom = Personalizados

## Los nombres de los vehículos: en castellano, el de su ficha (en inglés,
## el mensaje `vehicle`). Un vehículo sin remolques lleva esta marca.

names =
    .uncoupled = { $name } (sin remolque)

## Las vistas del vehículo en la biblioteca

preview =
    .title-side = Vista lateral acotada
    .title-plan = Vista en planta acotada
    .title-3d = Vista tridimensional
    .side-length = Largo total: { $value } m
    .plan-length = Largo total { $value } m
    .plan-width = Ancho { $value } m
    .hitch-to-axle = Enganche a eje: { $value } m

## La dirección trasera de la biblioteca: contrafase y bogie

rear-steering =
    .steering = Dirección
    .front-only = Solo delantera
    .counter-phase = Delantera y trasera en contrafase
    .bogie-angle = Dirección del bogie · unidad { $unit } (°; + izquierda)
    .choose-mode = Elija un modo de dirección válido.
    .bogie-degrees = Introduzca el ángulo del bogie en grados.
    .bad-setting = Ajuste de dirección no válido «{ $token }».
    .no-such-unit = El vehículo no tiene unidad { $unit }.
    .no-bogie = La unidad { $unit } no tiene un bogie direccional.
    .bogie-error = Bogie de la unidad { $unit }: { $error }.

## STLN STEERING y lo que comparten los cuadros de números. Cada $what
## es el sujeto de la oración: «El radio de giro», «La velocidad máxima».

steering =
    .title = Volante
    .prompt = Complete el cuadro «Volante»:
    .radius = Radio de giro (m):
    .not-saved = No se guardó: { $error }
    .the-radius = El radio de giro
    .the-speed = La velocidad
    .the-lock-to-lock = El tiempo de tope a tope
    .not-a-number = { $what } debe ser un número.
    .not-positive = { $what } debe ser mayor que cero.
    .below-minimum = El radio de giro ({ $radius } m) es menor que el mínimo ({ $minimum } m).
    .superelevation-not-a-number = El peralte debe ser un número (o vacío).
    .superelevation-range = El peralte ({ $value } %) debe estar entre { $low } y { $high } %.
    .friction-not-a-number = La fricción lateral debe ser un número (o vacía).
    .friction-range = La fricción lateral ({ $value }) debe estar entre { $low } y { $high }.
    .no-curve = El peralte ({ $superelevation } %) y la fricción ({ $friction }) suman cero o menos.

## STLN SIMULATE

simulate =
    .title = Simular
    .submit = Simular
    .prompt = Complete el cuadro «Simular»:
    .not-simulated = No se simuló: { $error }
    .speed = Velocidad (km/h):
    .lock-to-lock = Tiempo de tope a tope del volante (s):
    .lock-to-lock-basis = Fuente:
    .lock-to-lock-standard = Norma: { $seconds } s
    .lock-to-lock-vehicle = Vehículo: { $seconds } s
    .lock-to-lock-other = Otro
    .superelevation = Peralte (%):
    .side-friction = Fricción lateral:
    .table-friction = { $friction } ({ $standard }, { $speed } km/h)
    .table-friction-from = { $friction } ({ $standard }, desde { $speed } km/h)
    .miss-tolerance = Margen de alcance (m):
    .miss-tolerance-not-a-number = El margen de alcance debe ser un número.
    .miss-tolerance-range = El margen de alcance ({ $value } m) debe estar entre { $low } y { $high } m.

## STLN PROFILE: el cuadro y el gráfico que se dibuja

profile =
    .title = Perfil de velocidad
    .prompt = Complete el cuadro «Perfil de velocidad»:
    .graph-point = Punto del gráfico:
    .pick-an-entity = Elija una entidad de una trayectoria de Steerline.
    .reverse = No hay perfil de velocidad con marcha atrás.
    .not-drawn = No se dibujó: { $error }
    .max-speed = Velocidad máxima (km/h):
    .start-speed = Velocidad inicial (km/h):
    .acceleration = Aceleración (m/s²):
    .deceleration = Desaceleración (m/s²):
    .marks-every = Marcas cada (m):
    .the-max-speed = La velocidad máxima
    .the-start-speed = La velocidad inicial
    .the-acceleration = La aceleración
    .the-deceleration = La desaceleración
    .the-marks-spacing = La separación de las marcas
    .negative-start = La velocidad inicial no puede ser negativa.
    .start-above-max = La velocidad inicial ({ $start } km/h) no puede pasar de la máxima ({ $max } km/h).
    .marks-minimum = Las marcas deben ir cada 1 m o más.
    .settings-out-of-range = sus ajustes están fuera de los rangos del cuadro
    .marks-too-close = sus marcas no van cada 1 m o más
    .point-not-a-number = el punto de su gráfico no es un número
    .axis-distance = Recorrido (m)
    .axis-speed = Velocidad (km/h)
    .graph-title = Perfil de velocidad – { $vehicle }
    .table-max = Vmáx: { $value } km/h
    .table-min = Vmín: { $value } km/h
    .table-acceleration = Aceleración: { $value } m/s²
    .table-deceleration = Desaceleración: { $value } m/s²
    .table-superelevation = Peralte: { $value } %
    .table-friction = Fricción: { $value }
    .table-friction-from-table = Fricción: según la tabla { $standard }

## STLN CLEARANCE

clearance =
    .title = Choques y holgura
    .prompt = Complete el cuadro «Choques y holgura»:
    .curbs = Soleras o bordillos (ruedas)
    .obstacles = Muros y obstáculos (carrocería)
    .pick = Elegir en el dibujo
    .curb-gap = Separación a soleras (m):
    .obstacle-gap = Separación a obstáculos (m):
    .outline = Dibujar la holgura
    .pick-curb = Elija una solera:
    .pick-obstacle = Elija un obstáculo:
    .nothing-chosen = Elija soleras u obstáculos.
    .no-lines = No hay líneas en las capas elegidas.
    .gap-range = La separación debe ir de 0 a 10 m.
    .unread =
        { $count ->
            [one] { $count } objeto de las capas elegidas no se puede comparar.
           *[other] { $count } objetos de las capas elegidas no se pueden comparar.
        }
    .picked-unread = Ese objeto no se puede comparar.
    .layer-missing = La capa { $layer } no tiene líneas a la vista.
    .xref-not-loaded = Referencia externa sin cargar: { $name }.

## Dibujar, rehacer y elegir trayectorias. $path es el id de la trayectoria.

edit =
    .no-paths = El dibujo no tiene trayectorias de Steerline.
    .no-such-path = No hay una trayectoria { $path } en el dibujo.
    .not-steerline = No es una trayectoria de Steerline.
    .pasted-copy = Esa entidad es una copia pegada de la trayectoria { $path }.
    .template-not-simulated = Las plantillas no se simulan.
    .reverse-not-simulated = No se simula con marcha atrás.
    .missing-height = Falta la altura de una unidad: no se dibuja en 3D.
    .no-trailer = El vehículo no tiene remolque.
    .not-uncoupled = La trayectoria no está desenganchada.
    .invalid-vehicle = El vehículo «{ $vehicle }» no es válido ({ $reason }).
    .invalid-vehicle-of-path = El vehículo «{ $vehicle }» de la trayectoria { $path } no es válido ({ $reason }).
    .segment-too-long-in-path = Trayectoria { $path }: el tramo hasta el punto { $point } mide { $travel } m: el máximo es 2 km.
    .segment-would-be-too-long = El tramo hasta el punto { $point } mediría { $travel } m: el máximo es 2 km.
    .not-all-added = OCS aceptó { $added } de { $count } entidades; no se dibujó nada.
    .added-entities-left = OCS no quitó { $left } de las entidades que agregó.
    .appid-not-registered = No se pudo registrar la aplicación STEERLINE.
    .path-not-saved = No se pudo guardar la trayectoria { $path } ({ $error }); no se dibujó nada.
    .old-entities-left = OCS no quitó { $refused } de { $count } entidades anteriores de la trayectoria { $path }.
    .entities-left = OCS no quitó { $refused } de { $count } entidades de la trayectoria { $path }.
    .record-not-removed = No se quitó el registro de la trayectoria { $path } ({ $error }).
    .settings-not-saved = No se pudo guardar la configuración ({ $error }).
    .style-not-applied = No se aplicó el estilo: { $problem }.
    .style-not-saved = No se pudo guardar el estilo ({ $error }).
    .not-redrawn = No se redibujó la trayectoria «{ $path }»: { $reason }
    .path-changed = La trayectoria { $path } cambió en el dibujo.
    .path-unreadable = No se puede leer la trayectoria { $path } ({ $error }).
    .path-unreadable-because = No se puede leer la trayectoria «{ $path }»: { $reason }
    .pick-path-to-edit = Elija la trayectoria a editar:
    .pick-point-to-move = Elija el punto a mover:
    .new-start-position = Nueva posición del punto inicial:
    .new-point-position = Nueva posición del punto { $point }:
    .point-behind = Ese punto queda detrás del vehículo.
    .point-too-close = Ese punto queda demasiado cerca del vehículo.
    .point-no-longer-reached = Ese punto ya no se alcanza.
    .point-inside-circle = Ese punto queda dentro del círculo de giro.
    .point-ahead-of-rear-axle = Ese punto queda delante del eje trasero.
    .point-inside-rear-circle = Ese punto queda dentro del círculo de giro del eje trasero.
    .point-unreachable = Ese punto no se puede alcanzar.
    .no-segment-left = Con el punto ahí no queda ningún tramo.
    .no-segment-with-vehicle = Con { $vehicle } la trayectoria { $path } no tiene ningún tramo.
    .pick-path-to-redo-with = Elija la trayectoria a rehacer con { $vehicle } ({ $id }):
    .pick-path-to-uncouple = Elija la trayectoria a desenganchar:
    .pick-uncoupling-point = Elija el punto donde desenganchar:
    .pick-path-to-couple = Elija la trayectoria a enganchar:
    .pick-path-to-delete = Elija la trayectoria a borrar:
    .single-segment = La trayectoria { $path } tiene un solo tramo.
    .sheet-point = Punto de la ficha:

## STLN DRIVE: conducir. Entre corchetes, el modo y el radio vigentes.

drive =
    .no-paths = El dibujo no tiene trayectorias.
    .pick-path-to-continue = Elija la trayectoria a continuar:
    .pick-path-to-branch = Elija la trayectoria desde cuyo final seguir:
    .pick-path-to-copy = Elija la trayectoria a copiar:
    .start-point = Punto inicial (Enter termina):
    .start-direction = Dirección inicial (Enter termina):
    .next-free = Siguiente punto [modo libre, { $radius }] (Enter termina):
    .next-arc = Siguiente punto [modo arco, { $arc }] (Enter termina):
    .next-straight = Siguiente punto [modo recto] (Enter termina):
    .next-reverse-free = Siguiente punto del eje trasero, en marcha atrás [modo libre, { $radius }] (Enter termina):
    .next-reverse-arc = Siguiente punto del eje trasero, en marcha atrás [modo arco, { $arc }] (Enter termina):
    .next-reverse-straight = Siguiente punto del eje trasero, en marcha atrás [modo recto] (Enter termina):
    .radius = radio { $value } m
    .min-radius = radio mínimo { $value } m
    .rear-radius = radio del eje trasero { $value } m
    .min-rear-radius = radio mínimo del eje trasero { $value } m
    .arc-of = arco de { $degrees }°, radio { $value } m
    .rear-arc-of = arco de { $degrees }°, radio del eje trasero { $value } m
    .radius-last-arc = radio { $value } m; último arco: { $degrees }°
    .rear-radius-last-arc = radio del eje trasero { $value } m; último arco: { $degrees }°
    .point-behind = Punto detrás del vehículo.
    .point-too-close = Punto demasiado cerca del vehículo.
    .point-inside-circle = Punto dentro del círculo de giro.
    .cannot-drive-there = No se puede conducir hasta ese punto.
    .point-ahead-of-rear-axle = Punto delante del eje trasero.
    .point-too-close-to-rear-axle = Punto demasiado cerca del eje trasero.
    .point-inside-rear-circle = Punto dentro del círculo de giro del eje trasero.
    .cannot-reverse-there = No se puede retroceder hasta ese punto.
    .too-close-to-start = Punto demasiado cerca del inicial.

## STLN FOLLOW: seguir una línea ya dibujada.

follow =
    .pick-line = Elija la línea que seguirá el vehículo:
    .not-a-line = Elija una línea, un arco, una polilínea, una spline o una alineación.
    .cannot-follow = El vehículo no puede seguir esa línea.
    .too-long = La línea mide { $length } km: el máximo es { $max } km.

## El recorrido y su simulación

geometry =
    .segment-too-long = El tramo mediría { $travel } m: el máximo es 2 km.
    .no-curve = La suma de peralte y fricción debe ser mayor que 0.
    .invalid-settings = La velocidad y el tiempo de tope a tope deben ser mayores que 0.
    .clicks-do-not-match = No se pudo simular la trayectoria: sus clics no coinciden con el recorrido dibujado.
    .not-simulated = No se pudo simular la trayectoria.

## STLN SHEET: la tabla que se dibuja, «Rótulo: valor». La fuente es la
## de los datos del vehículo, sin traducir.

stamp =
    .name = Nombre: { $value }
    .source = Fuente: { $value }
    .width = Ancho: { $value } m
    .height = Altura: { $value }
    .height-of-unit = Altura unidad { $unit }: { $value }
    .track = Trocha: { $value } m
    .steering-angle = Ángulo de dirección: { $value }°
    .rear-only = Dirección: solo trasera
    .skid-steer = Dirección: deslizamiento diferencial
    .articulated = Dirección: articulación central
    .front-steer-articulated = Dirección: delantera y articulación
    .articulation = Articulación máxima: { $value }°
    .counter-phase = Dirección: contrafase
    .front-only = Dirección: solo delantera
    .bogie = Bogie unidad { $unit }: { $value }°
    .min-radius = Radio mínimo: { $value } m
    .speed = Velocidad: { $value } km/h
    .lock-to-lock = Tiempo de tope a tope: { $value } s
    .superelevation = Peralte: { $value } %
    .friction = Fricción: { $value }
    .friction-table = Fricción: según la tabla { $standard }

## Plantillas y esquinas: los rótulos que se dibujan y por qué una guardada
## no sirve

template =
    .outer-wheel = R rueda ext.
    .outer-body = R carrocería ext.
    .inner = R interior
    .radius-label = { $name } { $value } m
    .turn-of = Giro de { $angle }°
    .front-axle = R eje delantero { $value } m
    .inner-rear-wheel = R rueda tras. int. { $value } m
    .entry = Entrada { $value } m
    .exit = Salida { $value } m
    .bad-angle = el ángulo de su plantilla ({ $angle }°) no está entre { $low } y 180°
    .bad-radius = el radio de su plantilla no es un número positivo
    .bad-length = un largo de entrada o de salida de su plantilla no es un número de 0 m o más

## STLN TEMPLATE y STLN CORNER: los cuadros

template-dialog =
    .template-title = Plantilla de giro
    .corner-title = Giro en esquina
    .template-prompt = Complete el cuadro «Plantilla de giro»:
    .corner-prompt = Complete el cuadro «Giro en esquina»:
    .start-point = Punto inicial:
    .start-direction = Dirección inicial:
    .not-drawn = No se dibujó: { $error }
    .angle = Ángulo (°):
    .turn-angle = Ángulo de giro (°):
    .side = Lado:
    .left = Izquierda
    .right = Derecha
    .radius = Radio (m):
    .entry = Distancia de entrada (m):
    .exit = Distancia de salida (m):
    .labels = Rótulos:
    .yes = Sí
    .no = No
    .the-entry = La distancia de entrada
    .the-exit = La distancia de salida
    .angle-not-listed = El ángulo ({ $angle }°) debe ser uno de estos: { $angles }.
    .angle-listed = El ángulo debe ser uno de estos: { $angles }.
    .angle-not-whole = El ángulo ({ $angle }°) debe ser un número entero de grados.
    .angle-range = El ángulo ({ $angle }°) debe estar entre { $low }° y 180°.
    .angle-not-a-number = El ángulo debe ser un número entre { $low }° y 180°.
    .bad-side = El lado debe ser izquierda o derecha.
    .radius-not-a-number = El radio debe ser un número.
    .bad-labels = Los rótulos deben ser sí o no.
    .leg-too-short = { $what } ({ $value } m) debe ser de al menos { $min } m.
    .too-long = Con un radio de { $radius } m un tramo recorre { $travel } m: el máximo es 2 km.
    .corner-too-long = Con ese radio ({ $radius } m) y esos largos un tramo recorre { $travel } m: el máximo es 2 km.

## El estilo de las trayectorias: sus componentes y por qué uno no sirve
## (frases que siguen a «No se aplicó el estilo:»)

style =
    .path = Recorrido (eje delantero)
    .body = Carrocería (huella)
    .front-wheels = Ruedas delanteras
    .rear-wheels = Ruedas traseras
    .silhouettes = Siluetas
    .simulation = Simulación
    .clearance = Holgura
    .bad-color = el color de «{ $name }» debe ser un índice de 1 a 255 o PorCapa
    .bad-weight = el grosor de «{ $name }» no es uno de los grosores de línea de OCS
    .unnamed-linetype = el tipo de línea de «{ $name }» no tiene nombre
    .unknown-hatch = el achurado «{ $pattern }» no es uno de los que conoce Steerline ({ $known })
    .transparency-range = la transparencia del relleno debe ir de 0 a { $max } %
    .spacing-range = la separación del achurado debe ir de { $low } a { $high } m
    .every-range = las siluetas por distancia van cada { $low } a { $high } m, o 0 para no agregarlas
    .default-not-saved = No se pudo guardar el estilo predeterminado en { $path }.
    .no-default = No hay un estilo predeterminado guardado ({ $path }).
    .default-unreadable = El estilo predeterminado de { $path } no se puede leer: { $why }.

## La sección del estilo del cuadro de configuración. «PorCapa» y los
## grosores se escriben como en OCS.

style-dialog =
    .not-applied = No se aplicó: { $error }
    .component = { $name }:
    .color = Color:
    .linetype = Tipo de línea:
    .lineweight = Grosor:
    .by-layer = PorCapa
    .continuous = Continua
    .body-fill = Relleno de la huella:
    .fill = Relleno:
    .no-fill = Ninguno
    .solid = Sólido
    .hatch = Achurado { $pattern }
    .transparency = Transparencia (%):
    .hatch-spacing = Separación del achurado (m):
    .silhouettes-every = Siluetas cada (m):
    .save-default = Guardar como predeterminado
    .load-default = Usar el predeterminado
    .pick-linetype = Elija un tipo de línea de la lista para «{ $name }».
    .pick-lineweight = Elija un grosor de la lista para «{ $name }».
    .pick-fill = Elija un relleno de la lista.
    .the-transparency = La transparencia
    .the-hatch-spacing = La separación del achurado
    .the-silhouettes-spacing = La separación de las siluetas
    .no-user-folder = No se encontró la carpeta del usuario.

## Las trayectorias guardadas en el dibujo y por qué una no se puede abrir
## (frases que siguen a «… está dañada:»)

store =
    .unknown-format = La trayectoria guardada en el dibujo tiene un formato desconocido.
    .newer = La trayectoria se guardó con una versión más nueva de Steerline (formato { $version }; esta versión entiende hasta el { $known }).
    .no-version = La trayectoria guardada en el dibujo no indica su versión.
    .damaged = La trayectoria guardada en el dibujo está dañada: { $why }.
    .path-damaged = La trayectoria { $path } guardada en el dibujo está dañada: { $problem }.
    .other-path = El registro «{ $record }» del dibujo guarda la trayectoria «{ $path }»; no se usa.
    .bad-scale = la escala del dibujo (metros por unidad) no es un número positivo
    .bad-start = el punto inicial o su dirección no es un número
    .steering-count = tiene { $modes } modos de conducción para { $points } puntos
    .node-count = tiene { $marks } marcas de clic para { $points } puntos
    .initial-units = tiene { $poses } posturas iniciales de unidades para { $units } unidades del vehículo, o alguna no es un número
    .trail-count = tiene { $trails } rastros de arrastre para { $points } puntos
    .trail-not-dragged = el punto { $point } tiene un rastro de arrastre y no es un clic arrastrado
    .bad-trail = el rastro de arrastre del punto { $point } mide más de 2 km o tiene un punto que no es un número
    .open-last-click = el último punto no cierra un clic
    .bad-point = el punto { $point } no es un número
    .bad-free-steering = la conducción libre del punto { $point } tiene un radio, velocidad, tiempo o fricción que no son positivos, o una fricción o un peralte fuera de los rangos del cuadro Volante
    .bad-arc-radius = el arco del punto { $point } tiene un radio que no es un número positivo
    .bad-simulation = los ajustes de su simulación tienen una velocidad, un tiempo o una fricción que no son positivos, una fricción o un peralte fuera de los rangos del cuadro Simular, o un peralte y una fricción que suman cero o menos
    .bad-miss-tolerance = el margen de alcance de su simulación no está entre { $low } y { $high } m
    .rear-steering-format = la dirección trasera requiere el formato 11 o posterior
    .format-12 = la dirección solo trasera, por deslizamiento o de articulación central, y la rueda central (vía 0), requieren el formato 12 o posterior
    .format-13 = los clics Libre sin arrastre y los arrastres que siguen al cursor requieren el formato 13 o posterior
    .format-14 = la dirección delantera con articulación del bastidor requiere el formato 14 o posterior
    .format-15 = la planta de rectángulos de una unidad requiere el formato 15 o posterior
    .format-20 = el punto de desenganche requiere el formato 20 o posterior
    .format-22 = la carga de una lanza telescópica y el giro del eje trasero por la articulación requieren el formato 22 o posterior
    .format-23 = el clic que sigue una línea requiere el formato 23 o posterior
    .bad-uncoupling = desengancha en el punto { $point } y su último clic es el { $last }
    .uncoupled-rigid = desengancha un vehículo sin remolque
    .bad-profile = su perfil de velocidad no es válido: { $why }

## STLN CUSTOM: el cuadro «Crear vehículo»

# .suggested-name: el nombre que se sugiere, el del vehículo de base y, detrás, la marca.
# .own-vehicle-of y .copy-*: lo que queda escrito en el archivo del vehículo propio, su fuente.
custom =
    .title = Crear vehículo
    .save = Guardar
    .prompt = Complete el cuadro «Crear vehículo»:
    .name = Nombre del vehículo:
    .suggested-name = { $base } (propio)
    .suggested-name-numbered = { $base } (propio { $n })
    .measures-metres = Medidas (metros)
    .measures-metres-degrees = Medidas (metros y grados)
    .unit-metres = Unidad { $unit } (metros)
    .unit-metres-degrees = Unidad { $unit } (metros y grados)
    .angles = Ángulos (grados)
    .length = Largo total (m):
    .width = Ancho de carrocería (m):
    .height = Altura total (m, 0 sin dato):
    .front-overhang = Saliente delantera (parachoques a eje) (m):
    .front-of-hitch = Frente por delante del enganche (m; negativo si empieza detrás de él):
    .wheelbase = Distancia entre ejes (m):
    .front-to-rear-axle = Del frente al eje trasero (m):
    .rear-overhang = Saliente trasera (eje a parachoques) (m):
    .corner-chamfer = Redondeo / corte de esquinas (m):
    .front-axle-position = Del frente al eje delantero (m):
    .front-track = Trocha delantera (m):
    .front-tyre = Ancho neumático delantero (m):
    .rear-track = Trocha trasera (m):
    .rear-tyre = Ancho neumático trasero (m):
    .counter-phase-front-lock = Tope delantero en contrafase (°):
    .counter-phase-rear-lock = Tope trasero en contrafase (°):
    .bogie-lock = Tope del bogie direccional (°):
    .articulation-joint = Unión de la articulación, detrás del eje delantero (m):
    .frame-articulation = Tope de la articulación del bastidor (°):
    .articulation-ratio = Giro del eje trasero respecto de la articulación (proporción):
    .reach-hitch = Enganche de la lanza, detrás del soporte de la carga (m):
    .hitch = Enganche tras el eje trasero (m):
    .towed = Del enganche al eje (m):
    .between-bunks = Entre los dos soportes de la carga (m):
    .max-steer = Ángulo máximo de dirección (°)
    .two-wheel-front-lock = Tope delantero en modo de dos ruedas (°)
    .max-rear-steer = Ángulo máximo de dirección trasera (°)
    .skid-steer-angle = Ángulo cinemático equivalente en giro por deslizamiento (°)
    .articulated-steer-angle = Ángulo cinemático del eje delantero en articulación central (°)
    .front-wheel-steer = Ángulo máximo de las ruedas delanteras en su bastidor (°)
    .max-articulation = Ángulo máximo de articulación (°)
    .field-label = { $label }:
    .unit-label = Unidad { $unit }: { $label }
    .unit-prefix = Unidad { $unit }:
    .reserved-id = El id «{ $id }» no sirve: Windows reserva ese nombre para un dispositivo.
    .invalid-id = El id «{ $id }» no sirve: use solo letras sin tilde, dígitos, «-» o «_», sin espacios.
    .taken-id = Ya existe un vehículo con el id «{ $id }» (de la biblioteca o propio).
    .name-missing = Escriba un nombre para el vehículo.
    .not-text = «{ $key }» debe ser un texto.
    .measure-not-a-number = La medida «{ $measure }» no es un número.
    .measures-do-not-fit = Las medidas no cuadran: { $reason }
    .no-folder = No se encontró la carpeta de vehículos propios.
    .not-saved = El vehículo no se guardó: { $error }.
    .own-vehicle-of = Vehículo propio de { $base }
    .copy-unchanged = copia de «{ $id }» sin cambios de medidas
    .copy-changed = copia de «{ $id }» con medidas cambiadas por el usuario
    .copy-unchanged-of = copia de «{ $id }» (de «{ $origin }») sin cambios de medidas
    .copy-changed-of = copia de «{ $id }» (de «{ $origin }») con medidas cambiadas por el usuario
    .height-rule = Derivada del vehículo base «{ $base }»: es su altura, sin cambiar en Crear vehículo, aunque cambió el largo o el ancho de la unidad.

## Lo que dice el motor de un vehículo que no sirve, de su dirección trasera
## y de los archivos de vehículos. Cada $field llega ya nombrado: con su
## clave, «voladizo trasero (rear_overhang)», si es de un archivo; solo con
## su rótulo, en el cuadro «Crear vehículo». Los números llegan escritos.

engine =
    .unit-in-file = unidad { $unit }:
    .not-a-number = no es un número
    .infinity = infinito
    .minus-infinity = menos infinito
    .missing = falta
    .is = vale { $value }
    .no-units = el vehículo no tiene unidades
    .max-steer = { $field }: { $value } fuera del rango (0°, 80°)
    .max-articulation = { $field }: debe ser finito y no negativo (vale { $value })
    .rear-steering = { $field }: { $error }
    .not-finite = { $field } debe ser finito (vale { $value })
    .not-positive = { $field } debe ser positivo (vale { $value })
    .negative = { $field } debe ser finito y no negativo (vale { $value })
    .height = { $field } debe ser un número positivo (vale { $value })
    .height-source = la altura requiere fuente y ubicación ({ $document } y { $locator })
    .height-rule = una altura de referencia requiere su regla ({ $rule })
    .missing-steer-axle = { $field } es obligatorio
    .steer-axle-at-front = { $position_field } ({ $position }) debe igualar { $front_field } ({ $front })
    .wheelbase = { $field } debe ser positivo (vale { $value })
    .joint = { $field }: la { $joint_field } debe quedar entre los dos ejes, a más de 0 m y a menos de { $wheelbase } m del eje delantero (vale { $value })
    .steer-axle-on-towed = { $field } solo se admite en la unidad 1 o en el remolque de una carga
    .guided-axle = { $field } debe ir en el soporte de la carga o delante de él, y al menos { $least } m delante del eje trasero
    .towed-front = { $front_field } ({ $front }) debe ser { $axle_field } − { $towed_field } ({ $from_hitch })
    .towed-from-hitch = { $field } es obligatorio y positivo en una unidad arrastrada ({ $given })
    .hitch = { $field } es obligatorio y finito si arrastra la unidad { $next } ({ $given })
    .length = { $sum } = { $total } no coincide con { $length_field } = { $length }
    .body = { $field }: { $error }
    .body-part = el rectángulo { $part } debe quedar dentro del largo, con su inicio antes de su fin y un ancho positivo (va de { $from } a { $to } m y mide { $width } m)
    .body-gap = ningún rectángulo cubre la unidad a { $at } m de su frente
    .body-width = el rectángulo más ancho mide { $widest } m y debe medir lo que { $width_field } ({ $width } m)
    .body-chamfer = lleva esquinas vivas: { $chamfer } debe ser 0
    .body-wheels = a la altura del { $axle } mide { $width } m, menos que sus ruedas ({ $wheels } m)
    .rear-only-needs-rigid = la dirección exclusivamente trasera requiere un vehículo rígido con un solo cuerpo
    .skid-steer-needs-rigid = la dirección por deslizamiento requiere un vehículo rígido con un solo cuerpo
    .articulation-needs-one-body = la articulación central requiere un vehículo representado en un cuerpo
    .counter-phase-needs-rigid = la contrafase requiere un vehículo rígido con un solo cuerpo
    .front-lock-range = { $field } debe estar entre 0° y 80° excluidos
    .rear-lock-range = { $field } debe estar entre 0° y 90° excluidos
    .lock-ratio = relación entre los topes de dirección fuera de rango
    .articulation-range = { $field } debe estar entre 0° y { $limit } excluidos
    .manual-needs-towed-unit = el mando manual del bogie requiere una unidad remolcada
    .max-angle-range = { $field } debe estar entre 0° y 90° excluidos
    .angle-over-limit = el ángulo { $angle } supera el límite de ±{ $limit }
    .articulation-steer-needs-towed-unit = el giro del eje trasero por la articulación requiere una unidad remolcada
    .articulation-steer-range = { $field } debe ser mayor que 0 y no pasar de 2
    .reach-needs-trailer = la carga de una lanza telescópica debe ir entre la unidad que tira y su remolque
    .reach-range = { $field } debe ser mayor que 0 y dejar al menos { $reach } m de lanza hasta el eje guiado
    .reach-bunk = { $hitch } de la carga debe ser 0 y, si su remolque no lleva { $axle }, también { $towed } del remolque
    .reach-trailer-steering = no se admite en el remolque de una carga
    .no-counter-phase = Esta unidad carece de dirección trasera en contrafase.
    .no-manual = Esta unidad carece de mando manual del eje trasero.
    .at-line = línea { $line }: { $what }
    .prefixed = { $subject }: { $detail }
    .missing-field = falta el campo «{ $field }»
    .duplicate-key = el campo «{ $field }» está repetido
    .not-a-number-value = un valor no es del tipo esperado: debe ser un número
    .wrong-type = un valor no es del tipo esperado
    .unknown-value = el valor «{ $value }» no se reconoce
    .malformed = el archivo no tiene la forma de un TOML válido
    .folder-unreadable = no se pudo leer la carpeta ({ $why })
    .file-unreadable = no se pudo leer el archivo ({ $why })
    .io-not-found = no existe
    .io-permission-denied = no hay permiso
    .io-already-exists = ya existe un archivo con ese nombre
    .io-not-a-directory = una parte de la ruta es un archivo, no una carpeta
    .io-is-a-directory = es una carpeta, no un archivo
    .io-storage-full = el disco está lleno
    .io-read-only = el disco es de solo lectura
    .io-not-utf8 = no es texto UTF-8
    .io-code = error { $code } del sistema
    .io-other = error del sistema
    .reserved-id = id «{ $id }»: Windows reserva ese nombre para un dispositivo
    .invalid-id = id «{ $id }»: use solo letras sin tilde, dígitos, «-» o «_»
    .file-exists = ya existe el archivo { $path }
    .folder-not-created = no se pudo crear la carpeta { $path }: { $why }
    .file-not-written = no se pudo escribir { $path }: { $why }

## Los campos de un vehículo, como los nombra un aviso

field =
    .height-metres = altura total
    .height-document = fuente de la altura
    .height-locator = ubicación de la altura
    .height-derived = regla de la altura
    .length-sum = voladizo delantero + distancia entre ejes + voladizo trasero
    .wheelbase = distancia entre ejes
    .steer-axle-position = posición del eje delantero
    .rear-axle-position = posición del eje trasero
    .steer-axle-tyre = neumático del eje delantero
    .rear-axle-tyre = neumático del eje trasero
    .steer-axle-track = vía del eje delantero
    .rear-axle-track = vía del eje trasero
    .tyre-width = ancho de neumático
    .track = vía
    .position = posición
    .hitch = enganche tras el eje trasero
    .towed = distancia del enganche al eje
    .front-overhang = voladizo delantero
    .rear-overhang = voladizo trasero
    .corner-chamfer = chaflán de las esquinas
    .max-articulation = ángulo máximo de articulación
    .max-steer = ángulo máximo de dirección
    .rear-steering = dirección trasera
    .front-lock = tope delantero en contrafase
    .rear-lock = tope trasero en contrafase
    .max-angle = tope del bogie direccional
    .joint = unión de la articulación
    .articulation-ratio = proporción de giro respecto de la articulación
    .reach-hitch = enganche de la lanza
    .steer-axle = eje delantero
    .rear-axle = eje trasero
    .length = largo total
    .width = ancho de carrocería
    .body = planta de rectángulos
