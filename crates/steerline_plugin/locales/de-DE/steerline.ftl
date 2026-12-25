# Steerline auf Deutsch, übersetzt aus dem spanischen Katalog (es-ES), dem
# Original. Eine Sprache, die Steerline nicht hat, zeigt Englisch, wie
# Open CAD Studio.
#
# Die Schlüssel (links vom „=“) werden nicht übersetzt, ebenso wenig die
# Befehlsnamen (STLN …), Layernamen (STEERLINE-…) und Datensatznamen. Jedes
# { $wert } behält seinen Namen. Zahlen kommen bereits geschrieben an, mit
# Dezimalkomma.
#
# Fachbegriffe: die des FGSV-Glossars BBSV 2020 (Schleppkurve, Hüllkurve,
# Bemessungsfahrzeug, Wendekreis als Durchmesser, Radstand, Überhang,
# Spurweite, Lenkeinschlag, Querneigung, Seitenreibungsbeiwert).

## Das Plugin

plugin =
    .description = Schleppkurven von Fahrzeugen: die Fläche, die Busse und Lkw auf dem Plan überstreichen.

## Allgemeine Texte

common =
    .ok = OK
    .close = Schließen
    .cancel = Abbrechen
    .point-not-valid = Der Punkt ist ungültig.
    .pick-an-entity = Wählen Sie ein Objekt einer Schleppkurve.
    .pick-the-path = Wählen Sie die Schleppkurve:

## Die Multifunktionsleiste: Gruppen und Schaltflächen. Ein Zeilenumbruch
## teilt eine Beschriftung in zwei Zeilen.

ribbon =
    .vehicle = Fahrzeug
    .library = Bibliothek
    .create-vehicle =
        Fahrzeug
        erstellen
    .path = Schleppkurve
    .drive = Fahren
    .follow =
        Linie
        folgen
    .continue = Fortsetzen
    .continue-as-new = Als neue fortsetzen
    .copy-and-continue = Kopieren und fortsetzen
    .corner = Ecke
    .free = Frei
    .straight = Geradeaus
    .arc = Bogen
    .reverse = Rückwärts
    .edit = Bearbeiten
    .remove-segment = Abschnitt entfernen
    .change-vehicle =
        Fahrzeug
        wechseln
    .uncouple = Abkuppeln
    .couple = Ankuppeln
    .sheet = Datenblatt
    .simulate = Simulieren
    .profile = Profil
    .clearance = Kollisionen
    .view-3d = 3D-Ansicht
    .delete = Löschen
    .settings = Einstellungen
    .commands = Befehle

## Die Befehlszeile

commands =
    .extra-word = Unerwartetes „{ $word }“.
    .unknown = Unbekannter Befehl: { $command }.
    .action = Aktion <DRIVE>:
    .vehicle-id = Fahrzeug-ID <keine>:

## Das Dialogfeld „Steerline-Befehle“ (STLN COMMANDS): was jeder Befehl tut,
## in einer Zeile. Das Plugin setzt den Befehl unübersetzt davor.

help =
    .ask = Fragt nach der Aktion; Eingabe fährt.
    .drive = Fährt das aktuelle Fahrzeug über den Plan.
    .follow = Fährt das aktuelle Fahrzeug entlang einer bereits gezeichneten Linie.
    .continue = Setzt eine Schleppkurve an ihrem Ende fort.
    .continue-new = Neue Schleppkurve ab dem Ende einer anderen, die unverändert bleibt.
    .copy = Dupliziert eine Schleppkurve und setzt die Kopie fort.
    .edit = Ändert die Klicks einer Schleppkurve.
    .remove-segment = Entfernt den letzten Abschnitt einer gezeichneten Schleppkurve.
    .change-vehicle = Erstellt eine Schleppkurve mit diesem oder einem Bibliotheksfahrzeug neu.
    .uncouple = Stellt den Anhänger an einem Punkt ab; nur das Zugfahrzeug fährt weiter.
    .couple = Kuppelt den Anhänger einer abgekuppelten Schleppkurve wieder an.
    .free = Standardmodus: Das Fahrzeug folgt dem Cursor.
    .straight = Beim Fahren behält jeder Punkt die aktuelle Richtung bei.
    .arc = Bogen mit festem Radius; der Punkt legt seinen Winkel fest.
    .reverse = Wechselt beim Fahren zwischen Rückwärts- und Vorwärtsfahrt.
    .steering = Erweiterte Einstellung: Kurvenradius der Modi Frei und Bogen.
    .sheet = Fahrzeugdatenblatt neben der Schleppkurve.
    .simulate = Simuliert eine Schleppkurve mit einer Geschwindigkeit und zeichnet sie darüber.
    .profile = Gefahrene Geschwindigkeit entlang einer Schleppkurve.
    .clearance = Markiert, wo die Schleppkurve Bordsteine oder Hindernisse berührt.
    .view-3d = Blendet die 3D-Fahrzeuge auf der Schleppkurve ein oder aus.
    .template = Schleppkurvenschablone des Fahrzeugs mit beschrifteten Radien.
    .corner = Abbiegen mit beliebigem Winkel, mit Ein- und Ausfahrt und Beschriftung.
    .style = Farbe, Linientyp, Linienstärke und Füllung der Schleppkurven.
    .delete = Entfernt eine gezeichnete Schleppkurve.
    .library = Listet die Fahrzeuge auf oder legt das aktuelle fest.
    .custom = Definiert ein eigenes Fahrzeug auf Basis dieses oder des aktuellen Fahrzeugs.
    .settings = Zeichnungseinheiten, Norm der Seitenreibung und Stil der Schleppkurven.
    .commands = Listet diese Befehle auf.

commands-dialog =
    .title = Steerline-Befehle
    .prompt = Schließen Sie das Dialogfeld „Steerline-Befehle“:

## Das aktuelle Fahrzeug und die laufende Fahrt

steerline =
    .no-drive = Es läuft keine Fahrt.
    .other-drawing = Die Fahrt gehörte zu einer anderen Zeichnung.
    .not-found-with-rejected = { $error } Abgelehnte eigene Fahrzeuge: { $reasons }
    .no-such-vehicle = Es gibt kein Fahrzeug mit der ID „{ $id }“.
    .rejected = Eigenes Fahrzeug abgelehnt: { $reason }
    .current-vehicle-missing = Das aktuelle Fahrzeug „{ $id }“ wurde nicht gefunden.

## STLN FINISH

mailbox =
    .nothing = Steerline hat nichts abzuschließen.
    .superseded = Nichts gezeichnet: Ein anderer Befehl hat zuerst begonnen.
    .other-drawing = Nichts gezeichnet: Die Schleppkurve gehörte zu einer anderen Zeichnung.

## Was zwischen Sitzungen gespeichert bleibt

remember =
    .not-saved = Das aktuelle Fahrzeug konnte nicht in { $path } gespeichert werden.

## Zeichnungseinheiten: die Namen von OCS (sein Katalog de-DE)

units =
    .from-drawing = Aus der Zeichnung
    .millimeters = Millimeter
    .centimeters = Zentimeter
    .meters = Meter
    .kilometers = Kilometer
    .inches = Zoll
    .feet = Fuß
    .miles = Meilen
    .yards = Yards

## Warum ein gespeicherter Datensatz nicht gelesen wird (Einstellungen oder
## Stil)

record =
    .unknown-format = das Format ist unbekannt
    .cut-or-invalid = der Text ist abgeschnitten oder ungültig
    .newer = von einem neueren Steerline gespeichert (Format { $version }; diese Version liest bis { $known })
    .missing-data = ein Wert fehlt oder hat nicht das erwartete Format
    .no-version = die Version ist nicht angegeben

## Woher die Höhe eines Teilfahrzeugs stammt

height =
    .published = Hersteller
    .design = Norm
    .reference = Referenz
    .declared = angegeben
    .no-source = ohne Quelle

## STLN SETTINGS und STLN STYLE: das Dialogfeld mit seinen drei
## Abschnitten

settings =
    .title = Steerline-Einstellungen
    .units = Einheiten
    .drawing-units = Zeichnungseinheiten:
    .standard = Norm
    .side-friction-table = Tabelle der Seitenreibungsbeiwerte:
    .style = Stil
    .prompt = Füllen Sie das Dialogfeld „Steerline-Einstellungen“ aus:

## Die Norm der Seitenreibung: ihr Name in der Liste der Einstellungen, ihr
## Kurzname im Hinweis der Dialogfelder, im Datenblatt und im Profil sowie der
## Fehler einer Tabelle, die von einer neueren Version gespeichert wurde.
## Normnamen werden nicht übersetzt.

standard =
    .mop = MOP (Chile)
    .aashto = AASHTO (USA)
    .es-3-1-ic = Norma 3.1-IC (Spanien)
    .fr-setra-2006 = Sétra 2006, confort (Frankreich)
    .it-dm-2001-extraurbane = DM 2001 extraurbane (Italien)
    .it-dm-2001-urbane = DM 2001 urbane (Italien)
    .jp-kozorei = Kozorei (Japan)
    .kr-gujo = Gujo Gyuchik (Korea)
    .cn-cjj-37 = CJJ 37-2012 (China)
    .mx-nom-004 = NOM-004-SEDATU-2023 (Mexiko)
    .mx-sct-2018 = SCT 2018, intersecciones (Mexiko)
    .pe-dg-2018 = DG-2018 (Peru)
    .br-dner-1999 = DNER 1999 (Brasilien)
    .au-mrwa-2026 = MRWA 2026 (Westaustralien)
    .au-austroads-2026 = Austroads 2026 (Australien)
    .se-vgu-2024 = VGU 2024 (Schweden)
    .fi-lo-30 = LO 30/2013 (Finnland)
    .pl-wr-d-24 = WR-D-24-2 (Polen)
    .no-v120 = N-V120 (Norwegen)
    .tw-motc-2026 = MOTC 2026 (Taiwan)
    .dk-vejregler-2023 = Vejregler 2023 (Dänemark)
    .ca-bc-moti-2019 = BC MoTI 2019 (Kanada)
    .ke-rdm-2025 = RDM 1.3 (Kenia)
    .py-mopc-2019 = MOPC 2019 (Paraguay)
    .id-pdgj-2021 = PDGJ 2021 (Indonesien)
    .il-hanchayot-2020 = Hanchayot 2020 (Israel)
    .za-red-book-2000 = Red Book 2000 (Südafrika)
    .gh-rdg-2023 = RDG 2023 (Ghana)
    .hn-soptravi-1996 = SOPTRAVI 1996 (Honduras)
    .am-hhshn-2022 = HHShN 32-01 (Armenien)
    .mz-ane-2019 = ANE 2019 (Mosambik)
    .us-ca-hdm-2023 = HDM 2023 (Kalifornien)
    .tz-rgdm-2011 = RGDM 2011 (Tansania)
    .zm-rda-2019 = RDA 2019 (Sambia)
    .mw-lvrm-2020 = LVRM 2020 (Malawi)
    .et-era-2013 = ERA 2013 (Äthiopien)
    .ss-mrb-2013 = MRB 2013 unbefestigt (Südsudan)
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
    .ss-mrb-2013-short = MRB 2013 unbefestigt
    .newer = Die Tabelle der Seitenreibungsbeiwerte in der Zeichnung wurde von einem neueren Steerline gespeichert.

## STLN LIBRARY: das Dialogfeld der Fahrzeugbibliothek

library =
    .title = Fahrzeugbibliothek — Aktuelles Fahrzeug wählen
    .change-title = Fahrzeugbibliothek — Fahrzeug wechseln
    .select = Fahrzeug wählen
    .prompt = Wählen Sie im Dialogfeld ein Fahrzeug:
    .no-vehicles = Keine Fahrzeuge verfügbar.
    .category = Kategorie / Norm
    .vehicle = Fahrzeug
    .view = Ansicht
    .view-side = Seitenansicht
    .view-plan = Draufsicht
    .view-3d = 3D
    .dimensions = Abmessungen
    .turning-and-configuration = Lenkung und Konfiguration
    .overall-length = Gesamtlänge
    .width = Breite
    .max-width = Maximale Breite
    .wheelbase = Radstand
    .wheelbase-unit-1 = Radstand · Teilfahrzeug 1
    .front-overhang = Überhang vorn
    .front-overhang-unit-1 = Überhang vorn · Teilfahrzeug 1
    .rear-overhang = Überhang hinten
    .rear-overhang-unit-1 = Überhang hinten · Teilfahrzeug 1
    .overall-height = Gesamthöhe
    .height-of-unit = Höhe · Teilfahrzeug { $unit }
    .no-data = Keine Angabe
    .min-front-axle-radius = Min. Radius an der Vorderachse
    .outer-tyre-radius = Radius bis zur Außenkante des äußeren Vorderreifens
    .max-steer = Max. Lenkeinschlag
    .steering = Lenkung
    .rear-only = Nur Hinterachse
    .skid-steer = Rutschlenkung
    .articulated = Knicklenkung
    .front-steer-articulated = Vorderräder und Knickgelenk
    .outer-front-wheel-radius = Radius bis zur Mitte des äußeren Vorderrads
    .rear-lock = Max. Lenkeinschlag hinten
    .max-articulation = Max. Knickwinkel
    .variant = Variante
    .market = Markt

## Bibliothek: die Kategorien der Liste. „Serienfahrzeuge“: die Fahrzeuge
## des Handels, mit den Daten des Herstellers.

category =
    .all = Alle Kategorien
    .redevu = Chile — REDEVU
    .red-urban = Chile — RED-Stadtbusse
    .aashto = AASHTO
    .dg2018 = DG-2018
    .es-3-1-ic = Spanien — 3.1-IC
    .jp-kozorei = Japan — Kozorei
    .kr-gujo = Korea — Gujo Gyuchik
    .cn-jtg-d20 = China — JTG D20
    .mx-sct = Mexiko — SCT
    .br-dnit = Brasilien — DNIT
    .au-austroads = Australien — Austroads
    .nz-rts18 = Neuseeland — RTS 18
    .se-vgu = Schweden — VGU
    .fi-vayla = Finnland — Väylävirasto
    .pl-wrd31 = Polen — WR-D-31-1
    .no-n100 = Norwegen — N100
    .tw-motc = Taiwan — MOTC
    .dk-vejregler = Dänemark — Vejregler
    .ca-bc-moti = Kanada (British Columbia) — BC MoTI
    .hk-tpdm = Hongkong — TPDM
    .ke-rdm = Kenia — RDM 1.3
    .nl-crow = Niederlande — CROW
    .ss-mrb = Südsudan — MRB
    .lr-mpw = Liberia — MPW
    .sl-slra = Sierra Leone — SLRA
    .ug-urdm = Uganda — URDM
    .et-era = Äthiopien — ERA
    .lt-r3601 = Litauen — R 36-01
    .la-rdm = Laos — RDM
    .mw-lvrm = Malawi — LVRM
    .ng-fmw = Nigeria — FMW
    .zm-rda = Sambia — RDA
    .tz-rgdm = Tansania — RGDM
    .ca-on-mto = Kanada (Ontario) — MTO
    .ca-ab-hgdg = Kanada (Alberta) — HGDG
    .us-ca-hdm = USA (Kalifornien) — HDM
    .ua-hbn = Ukraine — HBN V.2.3-555
    .mz-ane = Mosambik — ANE
    .am-hhshn = Armenien — HHShN 32-01
    .hr-hc = Kroatien — HC
    .hn-soptravi = Honduras — SOPTRAVI
    .gh-rdg = Ghana — RDG
    .is-vhr = Island — Veghönnunarreglur
    .sk-ssc = Slowakei — SSC
    .cz-metodika = Tschechien — Metodika 2015
    .za-redbook = Südafrika — Red Book 2000
    .il-hanchayot = Israel — Hanchayot
    .lv-lvc = Lettland — LVC
    .ie-dngeo = Irland — DN-GEO-03060
    .id-pdgj = Indonesien — PDGJ
    .car = Serienfahrzeuge — Pkw / Limousine
    .suv = Serienfahrzeuge — SUV
    .pickup = Serienfahrzeuge — Pick-up
    .van = Serienfahrzeuge — Kastenwagen
    .truck = Serienfahrzeuge — Lkw
    .tractor = Serienfahrzeuge — Sattelzugmaschine
    .bus = Serienfahrzeuge — Bus
    .motorcycle = Serienfahrzeuge — Motorrad
    .cycles = Serienfahrzeuge — Fahrräder
    .commercial = Serienfahrzeuge
    .emergency = Sonderfahrzeuge — Rettungsdienst
    .fire = Sonderfahrzeuge — Feuerwehr
    .port = Sonderfahrzeuge — Hafen
    .heavy-haulage = Sonderfahrzeuge — Schwertransport
    .mining = Sonderfahrzeuge — Bergbau
    .mobile-crane = Sonderfahrzeuge — Mobilkran
    .construction = Sonderfahrzeuge — Baumaschinen
    .custom = Eigene

## Die Fahrzeugnamen: ein Attribut von `vehicle` pro Fahrzeug-ID (Spanisch
## liest den Namen jeder Fahrzeugdatei). Ein Fahrzeug ohne seine Anhänger
## trägt diese Markierung.

names =
    .uncoupled = { $name } (ohne Anhänger)

## Die enthaltenen Fahrzeuge, nach ID. Norm- und Herstellernamen bleiben;
## die Variante in Klammern wird übersetzt, und der Markt darin muss der von
## `market` sein, den die Bibliothek gesondert zeigt. Dezimalzahlen mit
## Komma.

vehicle =
    .aashto-a-bus = Gelenkbus A-BUS 18,29 m (AASHTO)
    .aashto-bus-12 = Überlandbus BUS-12 12,36 m (AASHTO)
    .aashto-bus-14 = Überlandbus BUS-14 13,86 m (AASHTO)
    .aashto-city-bus = Stadtbus CITY-BUS 12,19 m (AASHTO)
    .aashto-mh = Wohnmobil MH 9,15 m (AASHTO)
    .aashto-mh-b = Wohnmobil mit Bootsanhänger MH/B 16,16 m (AASHTO)
    .aashto-p = Pkw P 5,79 m (AASHTO)
    .aashto-p-b = Pkw mit Bootsanhänger P/B 12,80 m (AASHTO)
    .aashto-p-t = Pkw mit Wohnanhänger P/T 14,84 m (AASHTO)
    .aashto-s-bus-11 = Schulbus S-BUS-11 10,91 m (AASHTO)
    .aashto-s-bus-12 = Schulbus S-BUS-12 12,19 m (AASHTO)
    .aashto-su-12 = Dreiachs-Lkw SU-12 12,04 m (AASHTO)
    .aashto-su-9 = Zweiachs-Lkw SU-9 9,14 m (AASHTO)
    .aashto-wb-12 = Sattelzug WB-12 13,87 m (AASHTO)
    .aashto-wb-19 = Sattelzug WB-19 21,03 m (AASHTO)
    .aashto-wb-20 = Sattelzug WB-20 22,40 m (AASHTO)
    .aashto-wb-20d = Doppelsattelzug WB-20D 22,04 m (AASHTO)
    .aashto-wb-28d = Doppelsattelzug Rocky Mountain WB-28D 29,67 m (AASHTO)
    .aashto-wb-33d = Doppelsattelzug Turnpike WB-33D 34,75 m (AASHTO)
    .am-hhshn-automovil = Pkw 4,90 m (HHShN 32-01)
    .am-hhshn-bus = Dreiachsiger Bus 15,00 m (HHShN 32-01)
    .am-hhshn-camion = Lkw 12,00 m (HHShN 32-01)
    .am-hhshn-camion-remolque = Lkw mit Anhänger 19,80 m (HHShN 32-01)
    .am-hhshn-semirremolque = Sattelzug 16,50 m (HHShN 32-01)
    .au-austroads-automovil = Pkw 5,20 m (Austroads)
    .au-austroads-automovil-remolque = Pkw mit Anhänger 17,60 m (Austroads)
    .au-austroads-bitren-25 = Doppelsattelzug 25,00 m (Austroads)
    .au-austroads-bitren-26 = Doppelsattelzug 26,00 m (Austroads)
    .au-austroads-bus-articulado = Gelenkbus 19,00 m (Austroads)
    .au-austroads-bus-rigido-largo = Langer Solobus 14,50 m (Austroads)
    .au-austroads-camion-bus-rigido = Solo-Lkw oder Solobus 12,50 m (Austroads)
    .au-austroads-semirremolque = Sattelzug 19,00 m (Austroads)
    .au-austroads-semirremolque-largo = Sattelzug mit langem Auflieger 25,00 m (Austroads)
    .au-austroads-tren-tipo-1 = Road Train Typ I 36,20 m (Austroads)
    .au-austroads-tritren = Dreifachsattelzug 35,40 m (Austroads)
    .au-austroads-vehiculo-servicio = Servicefahrzeug 8,80 m (Austroads)
    .br-dnit-bt7 = Siebenachsiger Doppelsattelzug BT7 19,80 m (DNIT)
    .br-dnit-bt9 = Neunachsiger Doppelsattelzug BT9 25,00 m (DNIT)
    .br-dnit-btl = Langer neunachsiger Doppelsattelzug BTL 30,00 m (DNIT)
    .br-dnit-ca = Sattelzug CA 18,60 m (DNIT)
    .br-dnit-cg = Autotransporter-Sattelzug CG 22,40 m (DNIT)
    .br-dnit-co = Konventioneller Lkw oder Bus CO 9,10 m (DNIT)
    .br-dnit-o = Langer Stadtbus O 12,20 m (DNIT)
    .br-dnit-or = Überlandbus OR 14,00 m (DNIT)
    .br-dnit-vp = Leichtes Fahrzeug VP 5,80 m (DNIT)
    .ca-ab-hgdg-automovil = Pkw P 5,80 m (HGDG)
    .ca-ab-hgdg-automovil-casa-rodante = Pkw mit Wohnanhänger Pt 14,90 m (HGDG)
    .ca-ab-hgdg-bitren-wb23 = Doppelsattelzug WB-23 25,00 m (HGDG)
    .ca-ab-hgdg-bus-articulado = Gelenkbus A-BUS 18,40 m (HGDG)
    .ca-ab-hgdg-bus-interurbano = Überlandbus I-BUS 12,20 m (HGDG)
    .ca-ab-hgdg-bus-urbano = Stadtbus BUS 12,10 m (HGDG)
    .ca-ab-hgdg-camion = Zweiachs-Lkw SU9 9,10 m (HGDG)
    .ca-ab-hgdg-doble-wb28 = Doppelsattelzug Rocky Mountain WB-28 31,00 m (HGDG)
    .ca-ab-hgdg-doble-wb36 = Doppelsattelzug Turnpike WB-36 38,00 m (HGDG)
    .ca-ab-hgdg-semirremolque-wb12 = Sattelzug WB-12 15,20 m (HGDG)
    .ca-ab-hgdg-semirremolque-wb15 = Sattelzug WB-15 16,70 m (HGDG)
    .ca-ab-hgdg-semirremolque-wb17 = Sattelzug WB-17 19,50 m (HGDG)
    .ca-ab-hgdg-semirremolque-wb21 = Sattelzug WB-21 25,00 m (HGDG)
    .ca-ab-hgdg-tracto-maderero = Langholzzug mit Jeep-Dolly und Nachläufer LOG 30,50 m (HGDG)
    .ca-ab-hgdg-triple-wb33 = Dreifachsattelzug WB-33 35,00 m (HGDG)
    .ca-bc-camion-maderero = Holztransporter mit Anhänger LG3 21,78 m (BC MoTI)
    .ca-bc-doble-rmd31 = Doppelsattelzug Rocky Mountain RMD31 31,00 m (BC MoTI)
    .ca-bc-doble-rmd32 = Doppelsattelzug Rocky Mountain RMD32 32,00 m (BC MoTI)
    .ca-bc-doble-tpd41 = Doppelsattelzug Turnpike TPD41 40,97 m (BC MoTI)
    .ca-bc-semirremolque-wb15 = Sattelzug WB-15 19,55 m (BC MoTI)
    .ca-bc-semirremolque-wb24 = Sattelzug WB-24 34,70 m (BC MoTI)
    .ca-bc-tracto-maderero = Langholzzug mit Jeep-Dolly und Nachläufer LG5 22,67 m (BC MoTI)
    .ca-on-mto-bus = Überlandbus B-12 12,20 m (MTO)
    .ca-on-mto-doble-lcv = Doppelsattelzug Turnpike LCV 40,00 m (MTO)
    .ca-on-mto-semirremolque-wb15 = Sattelzug WB-15 16,80 m (MTO)
    .ca-on-mto-semirremolque-wb175 = Sattelzug WB-17,5 19,50 m (MTO)
    .ca-on-mto-semirremolque-wb205 = Sattelzug WB-20,5 22,30 m (MTO)
    .cn-jtg-d20-bus-articulado = Gelenkbus 18,00 m (JTG D20)
    .cn-jtg-d20-camion = Lkw 12,00 m (JTG D20)
    .cn-jtg-d20-turismo = Pkw 6,00 m (JTG D20)
    .cz-metodika-automovil = Pkw O1 4,74 m (Metodika 2015)
    .cz-metodika-bus-3-ejes = Dreiachsiger Bus BUS15 14,95 m (Metodika 2015)
    .cz-metodika-camion = Lkw N2 10,10 m (Metodika 2015)
    .cz-metodika-semirremolque = Sattelzug NS 16,50 m (Metodika 2015)
    .dg2018-b2 = Omnibus mit zwei Achsen B2 13,20 m (DG-2018)
    .dg2018-b3-1 = Omnibus mit drei Achsen B3-1 14,00 m (DG-2018)
    .dg2018-b4-1 = Omnibus mit vier Achsen B4-1 15,00 m (DG-2018)
    .dg2018-ba-1 = Gelenkbus BA-1 18,30 m (DG-2018)
    .dg2018-c2r1 = Einfacher Lastzug C2R1 23,00 m (DG-2018)
    .dg2018-t2s1 = Einfacher Sattelzug T2S1 20,50 m (DG-2018)
    .dg2018-t3s2s1s2 = Sattelzug mit Anhänger T3S2S1S2 23,00 m (DG-2018)
    .dg2018-t3s2s2 = Doppelsattelzug T3S2S2 23,00 m (DG-2018)
    .dg2018-t3s3 = Einfacher Sattelzug T3S3 20,50 m (DG-2018)
    .dk-vr-automovil = Pkw 4,80 m (Vejregler)
    .dk-vr-bus-12 = Bus 12,00 m (Vejregler)
    .dk-vr-bus-13 = Dreiachsiger Bus 13,70 m (Vejregler)
    .dk-vr-bus-15 = Dreiachsiger Bus 15,00 m (Vejregler)
    .dk-vr-bus-biarticulado = Doppelgelenkbus 25,00 m (Vejregler)
    .dk-vr-camion = Lkw 12,00 m (Vejregler)
    .dk-vr-camion-recolector = Müllfahrzeug 9,62 m (Vejregler)
    .dk-vr-camion-remolque = Lkw mit Anhänger 18,75 m (Vejregler)
    .dk-vr-casa-rodante = Wohnmobil 7,50 m (Vejregler)
    .dk-vr-semirremolque = Sattelzug 16,50 m (Vejregler)
    .dk-vr-tractor-barredor = Kehrtraktor mit Anhänger 6,86 m (Vejregler)
    .dk-vr-transporte-especial = Sattelzug für Spezialtransporte 22,00 m (Vejregler)
    .dk-vr-tren-modular = Modularer Lastzug B-Double 25,18 m (Vejregler)
    .es31ic-autobus-articulado = Gelenkbus 18,75 m (3.1-IC)
    .es31ic-autobus-rigido = Dreiachsiger Solobus 15,00 m (3.1-IC)
    .es31ic-camion-ligero = Leichter Lkw 10,55 m (3.1-IC)
    .es31ic-furgon = Kastenwagen 6,35 m (3.1-IC)
    .es31ic-tren-de-carretera = Lastzug 18,75 m (3.1-IC)
    .es31ic-turismo = Pkw 4,80 m (3.1-IC)
    .es31ic-vehiculo-articulado = Sattelzug 16,50 m (3.1-IC)
    .et-era-bus = Bus DV3 12,10 m (ERA)
    .et-era-camion = Lkw DV2 11,00 m (ERA)
    .et-era-semirremolque = Sattelzug DV4 15,00 m (ERA)
    .et-era-utilitario = Geländewagen 4×4 DV1 5,80 m (ERA)
    .fi-vayla-automovil = Pkw 5,00 m (Väylävirasto)
    .fi-vayla-bus = Bus 13,50 m (Väylävirasto)
    .fi-vayla-camion = Lkw 8,00 m (Väylävirasto)
    .fi-vayla-camion-remolque = Lkw mit Anhänger 30,60 m (Väylävirasto)
    .fi-vayla-semirremolque-remolque = Sattelzug mit Anhänger 34,50 m (Väylävirasto)
    .fi-vayla-tren-modular = Lang-Lkw mit Anhänger 25,25 m (Väylävirasto)
    .ficha-ambulancia-sprinter-419 = Mercedes-Benz Sprinter 419 CDI · Rettungswagen L3H2 (International)
    .ficha-automovil-toyota-auris = Toyota Auris T2 · 15-Zoll-Räder (Vereinigtes Königreich)
    .ficha-automovil-toyota-aygo-x = Toyota Aygo X 1,0 · 17-Zoll-Räder (Vereinigtes Königreich)
    .ficha-automovil-toyota-corolla-hatch-2023 = Toyota Corolla Hatchback 2023 · 16-Zoll-Räder (Vereinigtes Königreich)
    .ficha-automovil-toyota-corolla-touring-2023 = Toyota Corolla Touring Sports 2023 · 16-Zoll-Räder (Vereinigtes Königreich)
    .ficha-automovil-toyota-gt86-2017 = Toyota GT86 2017 · 17-Zoll-Räder (Europa)
    .ficha-automovil-toyota-prius-2021 = Toyota Prius 2021 · 15-Zoll-Räder (Vereinigtes Königreich)
    .ficha-automovil-toyota-yaris-2022 = Toyota Yaris Hybrid 2022 · 16-Zoll-Räder (Vereinigtes Königreich)
    .ficha-barredora-schmidt-swingo-200 = Schmidt Swingo 200+ · 2 Besen (International)
    .ficha-bicicleta = Fahrrad
    .ficha-bomberos-rosenbauer-l32a-xs = Rosenbauer L32A-XS · Drehleiter 32 m auf MB Econic 2635 L 6×2/4 ENA (International)
    .ficha-bomberos-unimog-u5023-varus = Mercedes-Benz Unimog U 5023 · Schlingmann VARUS TLF-W (Überhänge geschätzt)
    .ficha-bus-alexander-dennis-enviro200-108 = Alexander Dennis Enviro200 · 10,8 m (Vereinigtes Königreich)
    .ficha-bus-alexander-dennis-enviro200-89 = Alexander Dennis Enviro200 · 8,9 m (Vereinigtes Königreich)
    .ficha-bus-alexander-dennis-enviro400-115 = Alexander Dennis Enviro400 · Doppeldecker 11,5 m (Vereinigtes Königreich)
    .ficha-bus-alexander-dennis-enviro400ev = Alexander Dennis Enviro400EV · Doppeldecker 11,1 m (Vereinigtes Königreich)
    .ficha-bus-alexander-dennis-enviro400ev-londres = Alexander Dennis Enviro400EV · Doppeldecker 10,5 m, London (Vereinigtes Königreich)
    .ficha-bus-bluebus-12 = Bluebus 12 m (Frankreich)
    .ficha-bus-eletra-basico-piso-alto = Eletra e-Bus Básico Piso Alto (Brasilien)
    .ficha-bus-eletra-basico-piso-baixo = Eletra e-Bus Básico Piso Baixo (Brasilien)
    .ficha-bus-eletra-escolar = Eletra e-Bus Escolar (Brasilien)
    .ficha-bus-fuso-aero-star-mp38fkfw = Mitsubishi Fuso Aero Star · 2PG-MP38FKFW, Radstand 4,995 m (Japan)
    .ficha-bus-fuso-aero-star-mp38fmfw = Mitsubishi Fuso Aero Star · 2PG-MP38FMFW, Radstand 5,55 m (Japan)
    .ficha-bus-fuso-rosa-lwb-standard = Fuso Rosa LWB Standard · Radstand 4,55 m (Australien)
    .ficha-bus-fuso-rosa-swb-22 = Fuso Rosa SWB Deluxe · 22 Sitzplätze (Australien)
    .ficha-bus-heuliez-gx-337-elec = Heuliez GX 337 ELEC (Frankreich)
    .ficha-bus-heuliez-gx-437-elec = Heuliez GX 437 ELEC (Frankreich)
    .ficha-bus-irizar-ie-bus-12 = Irizar ie bus 12 m (International)
    .ficha-bus-irizar-ie-tram-12 = Irizar ie tram 12 m (International)
    .ficha-bus-irizar-ie-tram-18 = Irizar ie tram 18 m (International)
    .ficha-bus-isuzu-erga-ev-lv828l1 = Isuzu Erga EV · ZAC-LV828L1 (Japan)
    .ficha-bus-isuzu-erga-lv290n5 = Isuzu Erga · 2WG-LV290N5, Radstand 5,3 m (Japan)
    .ficha-bus-isuzu-erga-lv290q5 = Isuzu Erga · 2WG-LV290Q5, Radstand 6,0 m (Japan)
    .ficha-bus-isuzu-erga-mio-lr290j6 = Isuzu Erga Mio · 2WG-LR290J6 (Japan)
    .ficha-bus-iveco-urbanway-12-gnc = IVECO Urbanway 12 m CNG (Frankreich)
    .ficha-bus-iveco-urbanway-18-gnc = IVECO Urbanway 18 m CNG (Frankreich)
    .ficha-bus-marcopolo-paradiso-1800dd = Marcopolo Paradiso G8 1800 DD · Doppeldeckerbus 15 m 8×2 (International)
    .ficha-bus-menarini-citymood-10 = Menarini Citymood 10 (Italien)
    .ficha-bus-menarini-citymood-12 = Menarini Citymood 12 (Italien)
    .ficha-bus-menarini-citymood-12e = Menarini Citymood 12e (Italien)
    .ficha-bus-menarini-citymood-18 = Menarini Citymood 18 (International)
    .ficha-bus-mercedes-benz-citaro-k = Mercedes-Benz Citaro K (Vereinigtes Königreich)
    .ficha-bus-mercedes-benz-ecitaro = Mercedes-Benz eCitaro (International)
    .ficha-bus-mercedes-benz-ecitaro-g = Mercedes-Benz eCitaro G (International)
    .ficha-bus-toyota-sora-yv828la = Toyota SORA · ZBC-YV828LA (Japan)
    .ficha-bus-volvo-7900-electric-articulated-18 = Volvo 7900 Electric Articulated · 18,0 m (International)
    .ficha-bus-volvo-access-euro-6 = Volvo Access Euro 6 (Mexiko)
    .ficha-bus-volvo-procity-euro-6 = Volvo Procity Euro 6 (Mexiko)
    .ficha-bus-wrightbus-new-routemaster = Wrightbus New Routemaster · Doppeldecker 11,2 m, London (Vereinigtes Königreich)
    .ficha-bus-wrightbus-streetdeck-106 = Wrightbus StreetDeck Ultroliner · Doppeldecker 10,6 m, London (Vereinigtes Königreich)
    .ficha-camabaja-tracto-fontaine-55t = Kenworth T880 6×4 + Tieflader Fontaine Magnitude 55H mit 3 Achsen (USA)
    .ficha-camion-hino-300-616-tolva-2525 = Hino 300 616 kurzer Kipper · Radstand 2,525 m (Australien)
    .ficha-camion-hino-300-717-tolva = Hino 300 717 breiter Kipper · Radstand 3,43 m (Australien)
    .ficha-camion-mixer-arocs-3236 = Mercedes-Benz Arocs 3236 B 8×4/4 · Fahrmischer Liebherr HTM 905 (International)
    .ficha-camion-recolector-econic-faun = Mercedes-Benz Econic 2630 L 6×2/4 ENA · Müllfahrzeug FAUN Variopress 22 m³ (Deutschland)
    .ficha-cargador-cat-950gc = Caterpillar 950 GC · Knickgelenkter Radlader (International)
    .ficha-dumper-cat-745 = Caterpillar 745 · Knickgelenkter Dumper 6×6 (International)
    .ficha-excavadora-cat-320 = Caterpillar 320 · Hydraulischer Kettenbagger (International)
    .ficha-furgon-iveco-daily-42s-3520-2026 = IVECO Daily 42S Van 2026 · Radstand 3,52 m (Australien)
    .ficha-furgon-iveco-daily-42s-4100-2026 = IVECO Daily 42S Van 2026 · Radstand 4,10 m (Australien)
    .ficha-grua-tadano-gr-500exl = Tadano GR-500EXL · Ausleger eingefahren (International)
    .ficha-horquilla-linde-h25d = Linde H25 D · Baureihe 1202 (International)
    .ficha-manipulador-manitou-mt-625-h = Manitou MT 625 H · Teleskoplader (International)
    .ficha-minero-cat-777-05 = Cat 777 (05) · Mulde Dual Slope (Australien)
    .ficha-minero-cat-798-ac = Cat 798 AC · Standard mit Abweisern (Indonesien)
    .ficha-minero-epiroc-st14 = Epiroc Scooptram ST14 · Untertage-Fahrlader LHD (International)
    .ficha-minicargador-bobcat-s650 = Bobcat S650 · Kompaktlader (International)
    .ficha-moto-honda-crf250l = Honda CRF250L · JBK-MD38 (Japan)
    .ficha-moto-honda-pcx160 = Honda PCX160 · 8BK-KF47 (Japan)
    .ficha-moto-yamaha-mt03 = Yamaha New MT-03 (Chile)
    .ficha-motoniveladora-cat-140 = Caterpillar 140 · Motorgrader (International)
    .ficha-pickup-ford-f150-xl-2024 = Ford F-150 XL Regular Cab 2024 · 6,5-Fuß-Ladefläche (Vereinigte Staaten)
    .ficha-pickup-toyota-hilux-hl3 = Toyota Hilux HL3 4×4 Doppelkabine · 15-Zoll-Räder (Vereinigtes Königreich)
    .ficha-portuario-kalmar-drg450 = Kalmar DRG450-60S5 · Reach Stacker mit Container ISO 40' (International)
    .ficha-retroexcavadora-case-580n-s2 = CASE 580N Series 2 · 4×4 (Lateinamerika)
    .ficha-retroexcavadora-deere-310sl = John Deere 310SL · MFWD (International)
    .ficha-rodillo-dynapac-cc1400-vi = Dynapac CC1400 VI · Tandemwalze (International)
    .ficha-sedan-toyota-camry-2002 = Toyota Camry 2,4 VVT-i · Modell 2002 (Vereinigtes Königreich)
    .ficha-suv-toyota-chr-2024 = Toyota C-HR 1,8 Hybrid 2024 · 17-Zoll-Räder (Vereinigtes Königreich)
    .ficha-suv-toyota-highlander-2021 = Toyota Highlander Hybrid 2021 · 20-Zoll-Räder (Vereinigtes Königreich)
    .ficha-suv-toyota-land-cruiser-48v-2026 = Toyota Land Cruiser 48V Invincible 2026 (Vereinigtes Königreich)
    .ficha-suv-toyota-rav4-hybrid = Toyota RAV4 Hybrid · 17-Zoll-Räder (Vereinigtes Königreich)
    .ficha-tracto-hino-ss-2848 = Hino 700 SS 2848 6×4 · Radstand 3,988 m (Australien)
    .ficha-triciclo-honda-gyro-canopy = Honda Gyro Canopy · 2BH-TA03 (Japan)
    .gh-rdg-automovil = Pkw S-5 4,70 m (RDG)
    .gh-rdg-bus-12 = Bus L-12 12,10 m (RDG)
    .gh-rdg-camion-12 = Lkw L-12 12,10 m (RDG)
    .gh-rdg-camion-9 = Lkw L-9 9,10 m (RDG)
    .gh-rdg-furgon = Kastenwagen M-6 6,00 m (RDG)
    .gh-rdg-semirremolque-17 = Sattelzug T-17 16,50 m (RDG)
    .gh-rdg-semirremolque-21 = Sattelzug T-21 21,00 m (RDG)
    .hk-tpdm-automovil = Pkw 4,57 m (TPDM)
    .hk-tpdm-automovil-grande = Großer Pkw 5,49 m (TPDM)
    .hk-tpdm-bomberos = Feuerwehr-Hubrettungsbühne 11,80 m (TPDM)
    .hk-tpdm-bus-12 = Doppeldeckerbus 12,00 m (TPDM)
    .hk-tpdm-bus-fleetline = Doppeldeckerbus 10,01 m (TPDM)
    .hk-tpdm-bus-ligero = Kleinbus 6,99 m (TPDM)
    .hk-tpdm-bus-metro = Doppeldeckerbus 11,45 m (TPDM)
    .hk-tpdm-bus-turismo-austin = Reisebus 9,15 m (TPDM)
    .hk-tpdm-bus-turismo-bedford = Reisebus 9,09 m (TPDM)
    .hk-tpdm-camion-reparto = Verteiler-Lkw 7,63 m (TPDM)
    .hk-tpdm-contenedor = Container-Sattelzug 16,00 m (TPDM)
    .hn-soptravi-automovil = Pkw Ap 5,80 m (SOPTRAVI)
    .hn-soptravi-bus = Bus B 9,10 m (SOPTRAVI)
    .hn-soptravi-semirremolque-t2-s2 = Sattelzug T2-S2 16,00 m (SOPTRAVI)
    .hn-soptravi-semirremolque-t3-s2 = Sattelzug T3-S2 17,90 m (SOPTRAVI)
    .hr-hc-camion-remolque = Lkw mit Anhänger 18,75 m (HC)
    .hr-hc-camion-remolque-ejes-centrales = Lkw mit Zentralachsanhänger 18,75 m (HC)
    .hr-hc-semirremolque = Sattelzug 16,50 m (HC)
    .id-pdgj-automovil = Pkw 4,19 m (PDGJ)
    .id-pdgj-bomberos-2-ejes = Feuerwehrfahrzeug 7,73 m (PDGJ)
    .id-pdgj-bomberos-3-ejes = Feuerwehrfahrzeug 9,93 m (PDGJ)
    .id-pdgj-bus-12 = Bus 12,10 m (PDGJ)
    .id-pdgj-bus-7 = Bus 7,26 m (PDGJ)
    .id-pdgj-bus-8 = Bus 7,68 m (PDGJ)
    .id-pdgj-bus-urbano-12 = Stadtbus 11,95 m (PDGJ)
    .id-pdgj-bus-urbano-7 = Stadtbus 7,30 m (PDGJ)
    .id-pdgj-camion-12 = Zweiachs-Lkw 11,95 m (PDGJ)
    .id-pdgj-camion-3-ejes = Dreiachs-Lkw 11,95 m (PDGJ)
    .id-pdgj-camion-8 = Zweiachs-Lkw 7,60 m (PDGJ)
    .id-pdgj-camion-9 = Zweiachs-Lkw 8,85 m (PDGJ)
    .id-pdgj-minibus-5 = Kleinbus 5,38 m (PDGJ)
    .id-pdgj-minibus-6 = Kleinbus 6,17 m (PDGJ)
    .id-pdgj-semirremolque-4-ejes = Vierachsiger Sattelzug 16,20 m (PDGJ)
    .id-pdgj-semirremolque-6-ejes = Sechsachsiger Sattelzug 16,40 m (PDGJ)
    .ie-dngeo-automovil = Pkw 4,22 m (DN-GEO-03060)
    .ie-dngeo-bus = Bus 12,00 m (DN-GEO-03060)
    .ie-dngeo-bus-articulado = Gelenkbus 17,87 m (DN-GEO-03060)
    .ie-dngeo-camion = Lkw 11,00 m (DN-GEO-03060)
    .ie-dngeo-camion-remolque = Lkw mit Anhänger 18,75 m (DN-GEO-03060)
    .ie-dngeo-semirremolque = Sattelzug 16,48 m (DN-GEO-03060)
    .il-hanchayot-automovil = Pkw P 5,00 m (Hanchayot)
    .il-hanchayot-bus = Stadtbus BUS 12,00 m (Hanchayot)
    .il-hanchayot-bus-articulado = Gelenkbus A-BUS 17,95 m (Hanchayot)
    .il-hanchayot-bus-articulado-largo = Gelenkbus BRT 18,75 m (Hanchayot)
    .il-hanchayot-camion = Lkw SU 9,00 m (Hanchayot)
    .il-hanchayot-camion-remolque = Lkw mit Anhänger WB-15 18,75 m (Hanchayot)
    .il-hanchayot-semirremolque-wb12 = Sattelzug WB-12 14,10 m (Hanchayot)
    .il-hanchayot-semirremolque-wb15 = Sattelzug WB-15 17,60 m (Hanchayot)
    .il-hanchayot-vehiculo-servicio = Servicefahrzeug SV 9,50 m (Hanchayot)
    .is-vhr-automovil = Pkw 4,80 m (Veghönnunarreglur)
    .is-vhr-bus-3-ejes = Dreiachsiger Bus 15,00 m (Veghönnunarreglur)
    .is-vhr-bus-articulado = Gelenkbus 18,00 m (Veghönnunarreglur)
    .is-vhr-camion = Lkw 12,00 m (Veghönnunarreglur)
    .is-vhr-camion-pequeno = Kleiner Lkw 8,00 m (Veghönnunarreglur)
    .is-vhr-camion-remolque-22 = Lkw mit Anhänger 22,00 m (Veghönnunarreglur)
    .is-vhr-camion-remolque-25 = Lkw mit Anhänger 25,25 m (Veghönnunarreglur)
    .is-vhr-semirremolque-16 = Sattelzug 16,50 m (Veghönnunarreglur)
    .is-vhr-semirremolque-18 = Sattelzug 18,75 m (Veghönnunarreglur)
    .jp-kozorei-camion = Lkw 12,00 m (Kozorei)
    .jp-kozorei-semirremolque = Sattelzug 16,50 m (Kozorei)
    .jp-kozorei-turismo = Pkw 4,70 m (Kozorei)
    .jp-kozorei-vehiculo-pequeno = Kleinfahrzeug 6,00 m (Kozorei)
    .ke-rdm-bus = Bus DV2 12,30 m (RDM 1.3)
    .ke-rdm-bus-articulado = Gelenkbus DV3 18,30 m (RDM 1.3)
    .ke-rdm-camion = Lkw DV4 11,00 m (RDM 1.3)
    .ke-rdm-camion-remolque = Lkw mit Anhänger DV7 22,00 m (RDM 1.3)
    .ke-rdm-interlink = Doppelsattelzug Interlink DV8 22,00 m (RDM 1.3)
    .ke-rdm-semirremolque-15 = Sattelzug DV5 15,00 m (RDM 1.3)
    .ke-rdm-semirremolque-18 = Sattelzug DV6 18,50 m (RDM 1.3)
    .ke-rdm-semirremolque-22 = Sattelzug DV9 22,00 m (RDM 1.3)
    .ke-rdm-utilitario = Geländewagen 4×4 DV1 5,80 m (RDM 1.3)
    .kr-gujo-camion = Dreiachs-Lkw 13,00 m (Gujo Gyuchik)
    .kr-gujo-semirremolque = Vierachsiger Sattelzug 16,70 m (Gujo Gyuchik)
    .kr-gujo-turismo = Pkw 4,70 m (Gujo Gyuchik)
    .kr-gujo-vehiculo-pequeno = Kleinfahrzeug 6,00 m (Gujo Gyuchik)
    .la-rdm-bus-3-ejes = Dreiachsiger Bus B12 12,20 m (RDM Laos)
    .la-rdm-camion = Lkw oder Bus SU 9,10 m (RDM Laos)
    .la-rdm-semirremolque-wb12 = Sattelzug WB12 15,20 m (RDM Laos)
    .la-rdm-semirremolque-wb15 = Sattelzug WB15 16,70 m (RDM Laos)
    .lr-mpw-bus = Bus 12,20 m (MPW)
    .lr-mpw-camion = Lkw 11,00 m (MPW)
    .lt-r3601-automovil = Pkw 4,70 m (R 36-01)
    .lt-r3601-bus-2-pisos = Doppeldeckerbus 12,00 m (R 36-01)
    .lt-r3601-bus-articulado = Gelenkbus 17,40 m (R 36-01)
    .lt-r3601-bus-turismo = Reisebus 12,00 m (R 36-01)
    .lt-r3601-bus-urbano = Stadtbus 11,48 m (R 36-01)
    .lt-r3601-camion-3-ejes = Dreiachs-Lkw 9,50 m (R 36-01)
    .lt-r3601-camion-remolque = Lkw mit Anhänger 18,00 m (R 36-01)
    .lt-r3601-furgon = Kastenwagen 6,00 m (R 36-01)
    .lt-r3601-recolector-2-ejes = Zweiachs-Müllfahrzeug 7,64 m (R 36-01)
    .lt-r3601-recolector-3-ejes = Dreiachs-Müllfahrzeug 9,45 m (R 36-01)
    .lt-r3601-semirremolque = Sattelzug 15,39 m (R 36-01)
    .lv-lvc-automovil = Pkw 4,88 m (LVC)
    .lv-lvc-bus-12 = Zweiachsiger Bus 12,00 m (LVC)
    .lv-lvc-bus-13 = Dreiachsiger Bus 13,70 m (LVC)
    .lv-lvc-bus-15 = Dreiachsiger Bus 14,95 m (LVC)
    .lv-lvc-bus-articulado = Gelenkbus 18,00 m (LVC)
    .lv-lvc-camion-2-ejes = Zweiachs-Lkw 9,22 m (LVC)
    .lv-lvc-camion-3-ejes = Dreiachs-Lkw 9,70 m (LVC)
    .lv-lvc-camion-recolector = Müllfahrzeug 9,90 m (LVC)
    .lv-lvc-camion-remolque = Lkw mit Anhänger 18,75 m (LVC)
    .lv-lvc-furgon = Kastenwagen 6,84 m (LVC)
    .lv-lvc-semirremolque = Sattelzug 16,50 m (LVC)
    .mercedes-benz-o500u = Mercedes-Benz O 500 U
    .mw-lvrm-automovil = Pkw DV1 5,00 m (LVRM)
    .mw-lvrm-bus = Bus DV4 12,30 m (LVRM)
    .mw-lvrm-camion = Lkw DV3 9,10 m (LVRM)
    .mx-sct-c = Dreiachs-Lkw C 12,50 m (SCT)
    .mx-sct-de-1890 = Sattelzug DE-1890 20,88 m (SCT)
    .mx-sct-de-1980 = Sattelzug DE-1980 22,41 m (SCT)
    .mx-sct-de-2545 = Sattelzug mit Anhänger DE-2545 27,40 m (SCT)
    .mx-sct-de-2970 = Sattelzug mit Anhänger DE-2970 31,66 m (SCT)
    .mz-ane-bus = Bus DV3 12,10 m (ANE)
    .mz-ane-camion = Lkw DV2 11,00 m (ANE)
    .mz-ane-semirremolque = Sattelzug DV4 15,00 m (ANE)
    .mz-ane-utilitario = Geländewagen 4×4 DV1 5,80 m (ANE)
    .ng-fmw-automovil = Pkw 4,80 m (FMW)
    .ng-fmw-bus = Bus 12,30 m (FMW)
    .ng-fmw-camion = Lkw 9,10 m (FMW)
    .ng-fmw-semirremolque = Sattelzug WB-15 17,00 m (FMW)
    .nl-crow-ambulancia = Rettungswagen 6,27 m (CROW)
    .nl-crow-automovil = Pkw 4,88 m (CROW)
    .nl-crow-automovil-bote = Pkw mit Bootsanhänger 12,88 m (CROW)
    .nl-crow-automovil-caballos = Pkw mit Pferdeanhänger 8,38 m (CROW)
    .nl-crow-automovil-remolque = Pkw mit Kofferanhänger 10,88 m (CROW)
    .nl-crow-bomberos = Feuerwehrfahrzeug 12,00 m (CROW)
    .nl-crow-bus-2-ejes = Zweiachsiger Bus 12,02 m (CROW)
    .nl-crow-bus-3-ejes = Dreiachsiger Bus 15,00 m (CROW)
    .nl-crow-bus-articulado = Gelenkbus 18,75 m (CROW)
    .nl-crow-camion = Lkw 12,00 m (CROW)
    .nl-crow-camion-remolque = Lkw mit Anhänger 19,25 m (CROW)
    .nl-crow-camion-rescate = Abschleppwagen 12,00 m (CROW)
    .nl-crow-casa-rodante = Wohnmobil 10,00 m (CROW)
    .nl-crow-cosechadora = Mähdrescher 12,00 m (CROW)
    .nl-crow-scooter-movilidad = Seniorenmobil 1,32 m (CROW)
    .nl-crow-semirremolque = Sattelzug 16,50 m (CROW)
    .nl-crow-tractor-agricola = Traktor mit Anhänger 18,00 m (CROW)
    .no-n100-automovil = Pkw 4,80 m (N100)
    .no-n100-bus-3-ejes = Dreiachsiger Bus 15,00 m (N100)
    .no-n100-camion = Lkw 12,00 m (N100)
    .no-n100-camion-pequeno = Kleiner Lkw 8,00 m (N100)
    .no-n100-camion-remolque = Lkw mit Anhänger 22,00 m (N100)
    .no-n100-tren-modular = Modularer Lastzug B-Double 25,25 m (N100)
    .nz-rts18-bus-turismo = Reisebus 12,60 m (RTS 18)
    .nz-rts18-camion-grande = Großer Solo-Lkw 11,50 m (RTS 18)
    .nz-rts18-camion-mediano = Mittelgroßer Solo-Lkw 8,00 m (RTS 18)
    .nz-rts18-semirremolque = Sattelzug 17,90 m (RTS 18)
    .pl-wrd31-automovil = Pkw 5,10 m (WR-D-31-1)
    .pl-wrd31-bus-2-ejes = Zweiachsiger Bus 13,50 m (WR-D-31-1)
    .pl-wrd31-bus-3-ejes = Dreiachsiger Bus 15,00 m (WR-D-31-1)
    .pl-wrd31-bus-articulado = Gelenkbus 18,75 m (WR-D-31-1)
    .pl-wrd31-camion = Lkw 12,00 m (WR-D-31-1)
    .pl-wrd31-camion-municipal = Müllfahrzeug 9,90 m (WR-D-31-1)
    .pl-wrd31-camion-remolque = Lkw mit Anhänger 18,75 m (WR-D-31-1)
    .pl-wrd31-semirremolque = Sattelzug 16,50 m (WR-D-31-1)
    .pl-wrd31-tractor-agricola = Traktor mit zwei Anhängern 22,00 m (WR-D-31-1)
    .redevu-auto-468 = Pkw 4,68 m (REDEVU)
    .redevu-auto-579 = Pkw 5,79 m (REDEVU)
    .redevu-bus-articulado-clase-c = Gelenkbus Klasse C 18,29 m (REDEVU)
    .redevu-bus-clase-a = Bus Klasse A 10,91 m (REDEVU)
    .redevu-bus-clase-b = Bus Klasse B 13,72 m, Tandem-Hinterachse (REDEVU)
    .redevu-bus-interurbano = Überlandbus 12,20 m (REDEVU)
    .redevu-camion-2-ejes = Zweiachs-Lkw 9,15 m (REDEVU)
    .redevu-tracto-semirremolque = Sattelzug 16,70 m (REDEVU)
    .se-vgu-automovil = Pkw 4,90 m (VGU)
    .se-vgu-automovil-casa-rodante = Pkw mit Wohnanhänger 13,30 m (VGU)
    .se-vgu-bomberos-escala = Feuerwehr-Drehleiter 14,30 m (VGU)
    .se-vgu-bus-3-ejes = Dreiachsiger Bus 15,00 m (VGU)
    .se-vgu-bus-3-ejes-direccional = Dreiachsiger Bus mit gelenkter Hinterachse 15,00 m (VGU)
    .se-vgu-bus-articulado = Gelenkbus 18,00 m (VGU)
    .se-vgu-bus-largo = Langer Bus 13,00 m (VGU)
    .se-vgu-bus-urbano = Stadtbus 12,00 m (VGU)
    .se-vgu-cama-baja = Sattelzug mit Tieflader 19,00 m (VGU)
    .se-vgu-camion-cisterna = Tankwagen oder Müllfahrzeug 9,40 m (VGU)
    .se-vgu-camion-forestal = Holztransporter mit Anhänger 24,00 m (VGU)
    .se-vgu-camion-pesado = Schwerer Lkw 12,00 m (VGU)
    .se-vgu-minibus = Kleinbus 7,00 m (VGU)
    .se-vgu-quitanieves = Lkw mit Schneepflug 10,95 m (VGU)
    .se-vgu-semirremolque = Sattelzug 16,00 m (VGU)
    .se-vgu-tractor-agricola = Traktor mit Anhänger 13,30 m (VGU)
    .se-vgu-tren-modular-25 = Lang-Lkw mit Anhänger 25,25 m (VGU)
    .se-vgu-tren-modular-34 = Modularer Lastzug AB-Double 34,50 m (VGU)
    .sk-ssc-automovil = Pkw M1 4,57 m (SSC)
    .sk-ssc-bus = Bus M3 11,79 m (SSC)
    .sk-ssc-bus-articulado = Gelenkbus M3 18,75 m (SSC)
    .sk-ssc-camion-2-ejes = Lkw N2 8,68 m (SSC)
    .sk-ssc-camion-3-ejes = Lkw N3 9,80 m (SSC)
    .sk-ssc-camion-remolque = Lkw mit Anhänger N3 18,75 m (SSC)
    .sk-ssc-furgon = Kastenwagen N1 5,51 m (SSC)
    .sk-ssc-semirremolque = Sattelzug 16,50 m (SSC)
    .sl-slra-bus = Bus 12,10 m (SLRA)
    .sl-slra-camion = Lkw 11,00 m (SLRA)
    .sl-slra-semirremolque = Sattelzug 15,20 m (SLRA)
    .ss-mrb-bus = Bus DV3 12,10 m (MRB)
    .ss-mrb-camion = Lkw DV2 11,00 m (MRB)
    .ss-mrb-semirremolque = Sattelzug DV4 15,20 m (MRB)
    .ss-mrb-utilitario = Geländewagen 4×4 DV1 5,80 m (MRB)
    .tw-motc-automovil = Pkw 5,50 m (MOTC)
    .tw-motc-bus = Bus 12,20 m (MOTC)
    .tw-motc-camion = Lkw 9,00 m (MOTC)
    .tw-motc-doble-semirremolque-wb18 = Doppelsattelzug WB18 20,00 m (MOTC)
    .tw-motc-semirremolque-wb12 = Sattelzug WB12 15,00 m (MOTC)
    .tw-motc-semirremolque-wb15 = Sattelzug WB15 16,50 m (MOTC)
    .tz-rgdm-automovil = Pkw 4,80 m (RGDM)
    .tz-rgdm-bus = Bus 12,30 m (RGDM)
    .tz-rgdm-camion = Lkw 9,10 m (RGDM)
    .tz-rgdm-camion-remolque = Lkw mit Anhänger 19,20 m (RGDM)
    .tz-rgdm-semirremolque = Sattelzug WB-15 17,40 m (RGDM)
    .ua-hbn-automovil = Pkw 5,79 m (HBN V.2.3-555)
    .ua-hbn-bus-2-ejes = Zweiachsiger Bus 13,00 m (HBN V.2.3-555)
    .ua-hbn-bus-3-ejes = Dreiachsiger Bus 14,50 m (HBN V.2.3-555)
    .ua-hbn-camion = Lkw 9,15 m (HBN V.2.3-555)
    .ua-hbn-camion-remolque-22 = Lkw mit Anhänger 22,00 m (HBN V.2.3-555)
    .ua-hbn-camion-remolque-25 = Lkw mit Anhänger 25,25 m (HBN V.2.3-555)
    .ug-urdm-automovil = Pkw 4,80 m (URDM)
    .ug-urdm-bus = Bus DV-3 12,10 m (URDM)
    .ug-urdm-camion = Lkw DV-2 9,10 m (URDM)
    .ug-urdm-semirremolque-17 = Sattelzug DV-4 16,70 m (URDM)
    .ug-urdm-semirremolque-21 = Sattelzug DV-5 21,00 m (URDM)
    .ug-urdm-utilitario = Geländewagen 4×4 DV-1 5,80 m (URDM)
    .us-ca-hdm-bus-12 = Bus 12,19 m (HDM)
    .us-ca-hdm-bus-14 = Bus oder Wohnmobil 13,72 m (HDM)
    .us-ca-hdm-bus-articulado = Gelenkbus 18,29 m (HDM)
    .us-ca-hdm-semirremolque-legal = Sattelzug CA Legal 19,81 m (HDM)
    .us-ca-hdm-semirremolque-staa = Sattelzug STAA 21,95 m (HDM)
    .yutong-e12 = Yutong E12 (ZK6128BEVG)
    .yutong-e9 = Yutong E9 (ZK6890BEVG)
    .za-redbook-automovil = Pkw 4,80 m (Red Book 2000)
    .za-redbook-bus = Bus 12,30 m (Red Book 2000)
    .za-redbook-camion = Lkw 9,10 m (Red Book 2000)
    .za-redbook-camion-remolque = Lkw mit Anhänger 19,20 m (Red Book 2000)
    .za-redbook-semirremolque = Sattelzug WB-15 17,00 m (Red Book 2000)
    .zm-rda-automovil = Pkw DV1 5,00 m (RDA)
    .zm-rda-bus = Bus DV4 12,30 m (RDA)
    .zm-rda-camion-11 = Lkw DV3 11,00 m (RDA)
    .zm-rda-camion-9 = Lkw SU 9,10 m (RDA)
    .zm-rda-utilitario = Geländewagen 4×4 DV2 5,80 m (RDA)

## Die Märkte der Fahrzeugdateien, nach ihrem spanischen Namen in
## Kleinbuchstaben, ohne Akzente und mit Bindestrichen („Reino Unido“ wird
## zu reino-unido)

market =
    .alemania = Deutschland
    .australia = Australien
    .austria = Österreich
    .brasil = Brasilien
    .chile = Chile
    .ee-uu = USA
    .estados-unidos = Vereinigte Staaten
    .europa = Europa
    .francia = Frankreich
    .indonesia = Indonesien
    .internacional = International
    .internacional-catalogo-en-espanol = International (spanischer Katalog)
    .italia = Italien
    .japon = Japan
    .latinoamerica = Lateinamerika
    .mexico = Mexiko
    .norteamerica = Nordamerika
    .reino-unido = Vereinigtes Königreich

## Die Fahrzeugansichten in der Bibliothek

preview =
    .title-side = Bemaßte Seitenansicht
    .title-plan = Bemaßte Draufsicht
    .title-3d = Dreidimensionale Ansicht
    .side-length = Gesamtlänge: { $value } m
    .plan-length = Gesamtlänge { $value } m
    .plan-width = Breite { $value } m
    .hitch-to-axle = Kupplung bis Achse: { $value } m

## Die Hinterachslenkung in der Bibliothek: gegenläufig und Achsaggregat

rear-steering =
    .steering = Lenkung
    .front-only = Nur vorn
    .counter-phase = Vorn und hinten gegenläufig
    .bogie-angle = Lenkung des Achsaggregats · Teilfahrzeug { $unit } (°; + links)
    .choose-mode = Wählen Sie einen gültigen Lenkmodus.
    .bogie-degrees = Geben Sie den Winkel des Achsaggregats in Grad ein.
    .bad-setting = Ungültige Lenkeinstellung „{ $token }“.
    .no-such-unit = Das Fahrzeug hat kein Teilfahrzeug { $unit }.
    .no-bogie = Teilfahrzeug { $unit } hat kein gelenktes Achsaggregat.
    .bogie-error = Achsaggregat von Teilfahrzeug { $unit }: { $error }.

## STLN STEERING und was die Zahlen-Dialogfelder gemeinsam haben. Jedes $what
## ist das Subjekt des Satzes: „Der Kurvenradius“, „Die Höchstgeschwindigkeit“.

steering =
    .title = Lenkung
    .prompt = Füllen Sie das Dialogfeld „Lenkung“ aus:
    .radius = Kurvenradius (m):
    .not-saved = Nicht gespeichert: { $error }
    .the-radius = Der Kurvenradius
    .the-speed = Die Geschwindigkeit
    .the-lock-to-lock = Die Lenkzeit von Anschlag zu Anschlag
    .not-a-number = { $what } muss eine Zahl sein.
    .not-positive = { $what } muss größer als null sein.
    .below-minimum = Der Kurvenradius ({ $radius } m) ist kleiner als das Minimum ({ $minimum } m).
    .superelevation-not-a-number = Die Querneigung muss eine Zahl sein (oder leer).
    .superelevation-range = Die Querneigung ({ $value } %) muss zwischen { $low } und { $high } % liegen.
    .friction-not-a-number = Der Seitenreibungsbeiwert muss eine Zahl sein (oder leer).
    .friction-range = Der Seitenreibungsbeiwert ({ $value }) muss zwischen { $low } und { $high } liegen.
    .no-curve = Querneigung ({ $superelevation } %) und Seitenreibungsbeiwert ({ $friction }) ergeben zusammen null oder weniger.

## STLN SIMULATE

simulate =
    .title = Simulieren
    .submit = Simulieren
    .prompt = Füllen Sie das Dialogfeld „Simulieren“ aus:
    .not-simulated = Nicht simuliert: { $error }
    .speed = Geschwindigkeit (km/h):
    .lock-to-lock = Lenkzeit von Anschlag zu Anschlag (s):
    .lock-to-lock-basis = Quelle:
    .lock-to-lock-standard = Norm: { $seconds } s
    .lock-to-lock-vehicle = Fahrzeug: { $seconds } s
    .lock-to-lock-other = Andere
    .superelevation = Querneigung (%):
    .side-friction = Seitenreibungsbeiwert:
    .table-friction = { $friction } ({ $standard }, { $speed } km/h)
    .table-friction-from = { $friction } ({ $standard }, ab { $speed } km/h)
    .miss-tolerance = Zieltoleranz (m):
    .miss-tolerance-not-a-number = Die Zieltoleranz muss eine Zahl sein.
    .miss-tolerance-range = Die Zieltoleranz ({ $value } m) muss zwischen { $low } und { $high } m liegen.

## STLN PROFILE: das Dialogfeld und das Diagramm, das es zeichnet

profile =
    .title = Geschwindigkeitsprofil
    .prompt = Füllen Sie das Dialogfeld „Geschwindigkeitsprofil“ aus:
    .graph-point = Punkt des Diagramms:
    .pick-an-entity = Wählen Sie ein Objekt einer Steerline-Schleppkurve.
    .reverse = Bei Rückwärtsfahrt gibt es kein Geschwindigkeitsprofil.
    .not-drawn = Nicht gezeichnet: { $error }
    .max-speed = Höchstgeschwindigkeit (km/h):
    .start-speed = Anfangsgeschwindigkeit (km/h):
    .acceleration = Beschleunigung (m/s²):
    .deceleration = Verzögerung (m/s²):
    .marks-every = Markierungen alle (m):
    .the-max-speed = Die Höchstgeschwindigkeit
    .the-start-speed = Die Anfangsgeschwindigkeit
    .the-acceleration = Die Beschleunigung
    .the-deceleration = Die Verzögerung
    .the-marks-spacing = Der Abstand der Markierungen
    .negative-start = Die Anfangsgeschwindigkeit darf nicht negativ sein.
    .start-above-max = Die Anfangsgeschwindigkeit ({ $start } km/h) darf die Höchstgeschwindigkeit ({ $max } km/h) nicht überschreiten.
    .marks-minimum = Die Markierungen müssen mindestens 1 m auseinanderliegen.
    .settings-out-of-range = seine Einstellungen liegen außerhalb der Bereiche des Dialogfelds
    .marks-too-close = seine Markierungen liegen nicht mindestens 1 m auseinander
    .point-not-a-number = der Punkt seines Diagramms ist keine Zahl
    .axis-distance = Weg (m)
    .axis-speed = Geschwindigkeit (km/h)
    .graph-title = Geschwindigkeitsprofil – { $vehicle }
    .table-max = Vmax: { $value } km/h
    .table-min = Vmin: { $value } km/h
    .table-acceleration = Beschleunigung: { $value } m/s²
    .table-deceleration = Verzögerung: { $value } m/s²
    .table-superelevation = Querneigung: { $value } %
    .table-friction = Seitenreibungsbeiwert: { $value }
    .table-friction-from-table = Seitenreibungsbeiwert: aus der Tabelle { $standard }

## STLN CLEARANCE

clearance =
    .title = Kollisionen und Sicherheitsabstand
    .prompt = Füllen Sie das Dialogfeld „Kollisionen und Sicherheitsabstand“ aus:
    .curbs = Bordsteine (Räder)
    .obstacles = Mauern und Hindernisse (Karosserie)
    .pick = In der Zeichnung wählen
    .curb-gap = Sicherheitsabstand zu Bordsteinen (m):
    .obstacle-gap = Sicherheitsabstand zu Hindernissen (m):
    .outline = Sicherheitsabstand zeichnen
    .pick-curb = Wählen Sie einen Bordstein:
    .pick-obstacle = Wählen Sie ein Hindernis:
    .nothing-chosen = Wählen Sie Bordsteine oder Hindernisse.
    .no-lines = Auf den gewählten Layern gibt es keine Linien.
    .gap-range = Der Sicherheitsabstand muss zwischen 0 und 10 m liegen.
    .unread =
        { $count ->
            [one] { $count } Objekt auf den gewählten Layern kann nicht verglichen werden.
           *[other] { $count } Objekte auf den gewählten Layern können nicht verglichen werden.
        }
    .picked-unread = Dieses Objekt kann nicht verglichen werden.
    .layer-missing = Der Layer { $layer } hat keine sichtbaren Linien.
    .xref-not-loaded = Externe Referenz nicht geladen: { $name }.

## Schleppkurven zeichnen, neu erstellen und wählen. $path ist die ID der
## Schleppkurve.

edit =
    .no-paths = Die Zeichnung enthält keine Steerline-Schleppkurven.
    .no-such-path = Die Zeichnung enthält keine Schleppkurve { $path }.
    .not-steerline = Das ist keine Steerline-Schleppkurve.
    .pasted-copy = Dieses Objekt ist eine eingefügte Kopie der Schleppkurve { $path }.
    .template-not-simulated = Schablonen werden nicht simuliert.
    .reverse-not-simulated = Rückwärtsfahrt wird nicht simuliert.
    .missing-height = Einem Teilfahrzeug fehlt die Höhe: Es wird nicht in 3D gezeichnet.
    .no-trailer = Das Fahrzeug hat keinen Anhänger.
    .not-uncoupled = Die Schleppkurve ist nicht abgekuppelt.
    .invalid-vehicle = Das Fahrzeug „{ $vehicle }“ ist ungültig ({ $reason }).
    .invalid-vehicle-of-path = Das Fahrzeug „{ $vehicle }“ der Schleppkurve { $path } ist ungültig ({ $reason }).
    .segment-too-long-in-path = Schleppkurve { $path }: Der Abschnitt bis Punkt { $point } ist { $travel } m lang; das Maximum ist 2 km.
    .segment-would-be-too-long = Der Abschnitt bis Punkt { $point } wäre { $travel } m lang; das Maximum ist 2 km.
    .not-all-added = OCS hat { $added } von { $count } Objekten angenommen; nichts wurde gezeichnet.
    .added-entities-left = OCS hat { $left } der hinzugefügten Objekte nicht entfernt.
    .appid-not-registered = Die Anwendung STEERLINE konnte nicht registriert werden.
    .path-not-saved = Die Schleppkurve { $path } konnte nicht gespeichert werden ({ $error }); nichts wurde gezeichnet.
    .old-entities-left = OCS hat { $refused } von { $count } früheren Objekten der Schleppkurve { $path } nicht entfernt.
    .entities-left = OCS hat { $refused } von { $count } Objekten der Schleppkurve { $path } nicht entfernt.
    .record-not-removed = Der Datensatz der Schleppkurve { $path } wurde nicht entfernt ({ $error }).
    .settings-not-saved = Die Einstellungen konnten nicht gespeichert werden ({ $error }).
    .style-not-applied = Der Stil wurde nicht angewendet: { $problem }.
    .style-not-saved = Der Stil konnte nicht gespeichert werden ({ $error }).
    .not-redrawn = Die Schleppkurve „{ $path }“ wurde nicht neu gezeichnet: { $reason }
    .path-changed = Die Schleppkurve { $path } hat sich in der Zeichnung geändert.
    .path-unreadable = Die Schleppkurve { $path } kann nicht gelesen werden ({ $error }).
    .path-unreadable-because = Die Schleppkurve „{ $path }“ kann nicht gelesen werden: { $reason }
    .pick-path-to-edit = Wählen Sie die zu bearbeitende Schleppkurve:
    .pick-point-to-move = Wählen Sie den zu verschiebenden Punkt:
    .new-start-position = Neue Position des Startpunkts:
    .new-point-position = Neue Position von Punkt { $point }:
    .point-behind = Dieser Punkt liegt hinter dem Fahrzeug.
    .point-too-close = Dieser Punkt liegt zu nah am Fahrzeug.
    .point-no-longer-reached = Dieser Punkt wird nicht mehr erreicht.
    .point-inside-circle = Dieser Punkt liegt innerhalb des Kurvenkreises.
    .point-ahead-of-rear-axle = Dieser Punkt liegt vor der Hinterachse.
    .point-inside-rear-circle = Dieser Punkt liegt innerhalb des Kurvenkreises der Hinterachse.
    .point-unreachable = Dieser Punkt ist nicht erreichbar.
    .no-segment-left = Mit dem Punkt dort bleibt kein Abschnitt übrig.
    .no-segment-with-vehicle = Mit { $vehicle } hat die Schleppkurve { $path } keinen Abschnitt.
    .pick-path-to-redo-with = Wählen Sie die Schleppkurve, die mit { $vehicle } ({ $id }) neu erstellt werden soll:
    .pick-path-to-uncouple = Wählen Sie die abzukuppelnde Schleppkurve:
    .pick-uncoupling-point = Wählen Sie den Abkuppelpunkt:
    .pick-path-to-couple = Wählen Sie die anzukuppelnde Schleppkurve:
    .pick-path-to-delete = Wählen Sie die zu löschende Schleppkurve:
    .single-segment = Die Schleppkurve { $path } hat nur einen Abschnitt.
    .sheet-point = Punkt des Datenblatts:

## STLN DRIVE: fahren. In eckigen Klammern der aktuelle Modus und Radius.

drive =
    .no-paths = Die Zeichnung enthält keine Schleppkurven.
    .pick-path-to-continue = Wählen Sie die fortzusetzende Schleppkurve:
    .pick-path-to-branch = Wählen Sie die Schleppkurve, an deren Ende die neue beginnt:
    .pick-path-to-copy = Wählen Sie die zu kopierende Schleppkurve:
    .start-point = Startpunkt (Eingabe zum Beenden):
    .start-direction = Startrichtung (Eingabe zum Beenden):
    .next-free = Nächster Punkt [Modus frei, { $radius }] (Eingabe zum Beenden):
    .next-arc = Nächster Punkt [Modus Bogen, { $arc }] (Eingabe zum Beenden):
    .next-straight = Nächster Punkt [Modus geradeaus] (Eingabe zum Beenden):
    .next-reverse-free = Nächster Punkt der Hinterachse, rückwärts [Modus frei, { $radius }] (Eingabe zum Beenden):
    .next-reverse-arc = Nächster Punkt der Hinterachse, rückwärts [Modus Bogen, { $arc }] (Eingabe zum Beenden):
    .next-reverse-straight = Nächster Punkt der Hinterachse, rückwärts [Modus geradeaus] (Eingabe zum Beenden):
    .radius = Radius { $value } m
    .min-radius = Mindestradius { $value } m
    .rear-radius = Radius der Hinterachse { $value } m
    .min-rear-radius = Mindestradius der Hinterachse { $value } m
    .arc-of = Bogen von { $degrees }°, Radius { $value } m
    .rear-arc-of = Bogen von { $degrees }°, Radius der Hinterachse { $value } m
    .radius-last-arc = Radius { $value } m; letzter Bogen: { $degrees }°
    .rear-radius-last-arc = Radius der Hinterachse { $value } m; letzter Bogen: { $degrees }°
    .point-behind = Punkt hinter dem Fahrzeug.
    .point-too-close = Punkt zu nah am Fahrzeug.
    .point-inside-circle = Punkt innerhalb des Kurvenkreises.
    .cannot-drive-there = Dieser Punkt kann nicht angefahren werden.
    .point-ahead-of-rear-axle = Punkt vor der Hinterachse.
    .point-too-close-to-rear-axle = Punkt zu nah an der Hinterachse.
    .point-inside-rear-circle = Punkt innerhalb des Kurvenkreises der Hinterachse.
    .cannot-reverse-there = Dieser Punkt kann nicht rückwärts angefahren werden.
    .too-close-to-start = Punkt zu nah am Startpunkt.

## STLN FOLLOW: einer gezeichneten Linie folgen.

follow =
    .pick-line = Wählen Sie die Linie, der das Fahrzeug folgen soll:
    .not-a-line = Wählen Sie eine Linie, einen Bogen, eine Polylinie, einen Spline oder eine Achse.
    .cannot-follow = Das Fahrzeug kann dieser Linie nicht folgen.
    .too-long = Die Linie ist { $length } km lang; das Maximum ist { $max } km.

## Der gefahrene Weg und seine Simulation

geometry =
    .segment-too-long = Der Abschnitt wäre { $travel } m lang; das Maximum ist 2 km.
    .no-curve = Querneigung und Seitenreibungsbeiwert müssen zusammen größer als 0 sein.
    .invalid-settings = Geschwindigkeit und Lenkzeit von Anschlag zu Anschlag müssen größer als 0 sein.
    .clicks-do-not-match = Die Schleppkurve konnte nicht simuliert werden: Die Klicks passen nicht zum gezeichneten Verlauf.
    .not-simulated = Die Schleppkurve konnte nicht simuliert werden.

## STLN SHEET: die gezeichnete Tabelle, „Beschriftung: Wert“. Die Quelle ist
## die der Fahrzeugdaten, unübersetzt.

stamp =
    .name = Name: { $value }
    .source = Quelle: { $value }
    .width = Breite: { $value } m
    .height = Höhe: { $value }
    .height-of-unit = Höhe Teilfahrzeug { $unit }: { $value }
    .track = Spurweite: { $value } m
    .steering-angle = Lenkeinschlag: { $value }°
    .rear-only = Lenkung: nur hinten
    .skid-steer = Lenkung: Rutschlenkung
    .articulated = Lenkung: Knicklenkung
    .front-steer-articulated = Lenkung: vorn und Knickgelenk
    .articulation = Max. Knickwinkel: { $value }°
    .counter-phase = Lenkung: gegenläufig
    .front-only = Lenkung: nur vorn
    .bogie = Achsaggregat Teilfahrzeug { $unit }: { $value }°
    .min-radius = Mindestradius: { $value } m
    .speed = Geschwindigkeit: { $value } km/h
    .lock-to-lock = Lenkzeit von Anschlag zu Anschlag: { $value } s
    .superelevation = Querneigung: { $value } %
    .friction = Seitenreibungsbeiwert: { $value }
    .friction-table = Seitenreibungsbeiwert: aus der Tabelle { $standard }

## Schablonen und Ecken: die Beschriftungen, die sie zeichnen, und warum eine
## gespeicherte ungültig ist

template =
    .outer-wheel = R Spurkreis
    .outer-body = R Hüllkreis
    .inner = R innen
    .radius-label = { $name } { $value } m
    .turn-of = Kurve { $angle }°
    .front-axle = R Vorderachse { $value } m
    .inner-rear-wheel = R Hinterrad innen { $value } m
    .entry = Einfahrt { $value } m
    .exit = Ausfahrt { $value } m
    .bad-angle = der Winkel ihrer Schablone ({ $angle }°) liegt nicht zwischen { $low } und 180°
    .bad-radius = der Radius ihrer Schablone ist keine positive Zahl
    .bad-length = eine Ein- oder Ausfahrtslänge ihrer Schablone ist keine Zahl von 0 m oder mehr

## STLN TEMPLATE und STLN CORNER: die Dialogfelder

template-dialog =
    .template-title = Schleppkurvenschablone
    .corner-title = Abbiegevorgang
    .template-prompt = Füllen Sie das Dialogfeld „Schleppkurvenschablone“ aus:
    .corner-prompt = Füllen Sie das Dialogfeld „Abbiegevorgang“ aus:
    .start-point = Startpunkt:
    .start-direction = Startrichtung:
    .not-drawn = Nicht gezeichnet: { $error }
    .angle = Winkel (°):
    .turn-angle = Abbiegewinkel (°):
    .side = Seite:
    .left = Links
    .right = Rechts
    .radius = Radius (m):
    .entry = Einfahrtslänge (m):
    .exit = Ausfahrtslänge (m):
    .labels = Beschriftung:
    .yes = Ja
    .no = Nein
    .the-entry = Die Einfahrtslänge
    .the-exit = Die Ausfahrtslänge
    .angle-not-listed = Der Winkel ({ $angle }°) muss einer der folgenden sein: { $angles }.
    .angle-listed = Der Winkel muss einer der folgenden sein: { $angles }.
    .angle-not-whole = Der Winkel ({ $angle }°) muss eine ganze Gradzahl sein.
    .angle-range = Der Winkel ({ $angle }°) muss zwischen { $low }° und 180° liegen.
    .angle-not-a-number = Der Winkel muss eine Zahl zwischen { $low }° und 180° sein.
    .bad-side = Die Seite muss links oder rechts sein.
    .radius-not-a-number = Der Radius muss eine Zahl sein.
    .bad-labels = Die Beschriftung muss Ja oder Nein sein.
    .leg-too-short = { $what } ({ $value } m) muss mindestens { $min } m betragen.
    .too-long = Mit einem Radius von { $radius } m legt ein Abschnitt { $travel } m zurück; das Maximum ist 2 km.
    .corner-too-long = Mit diesem Radius ({ $radius } m) und diesen Längen legt ein Abschnitt { $travel } m zurück; das Maximum ist 2 km.

## Der Stil der Schleppkurven: ihre Bestandteile und warum einer ungültig ist
## (Sätze nach „Der Stil wurde nicht angewendet:“)

style =
    .path = Fahrlinie (Vorderachse)
    .body = Karosserie (Hüllkurven)
    .front-wheels = Vorderräder
    .rear-wheels = Hinterräder
    .silhouettes = Umrisse
    .simulation = Simulation
    .clearance = Sicherheitsabstand
    .bad-color = die Farbe von „{ $name }“ muss ein Index von 1 bis 255 oder ByLayer sein
    .bad-weight = die Linienstärke von „{ $name }“ ist keine der Linienstärken von OCS
    .unnamed-linetype = der Linientyp von „{ $name }“ hat keinen Namen
    .unknown-hatch = die Schraffur „{ $pattern }“ ist keine, die Steerline kennt ({ $known })
    .transparency-range = die Transparenz der Füllung muss zwischen 0 und { $max } % liegen
    .spacing-range = der Schraffurabstand muss zwischen { $low } und { $high } m liegen
    .every-range = die Umrisse nach Abstand kommen alle { $low } bis { $high } m, oder 0 für keine
    .default-not-saved = Der Standardstil konnte nicht in { $path } gespeichert werden.
    .no-default = Es ist kein Standardstil gespeichert ({ $path }).
    .default-unreadable = Der Standardstil in { $path } kann nicht gelesen werden: { $why }.

## Der Stil-Abschnitt der Einstellungen. „ByLayer“ und die Linienstärken
## werden wie in OCS geschrieben.

style-dialog =
    .not-applied = Nicht angewendet: { $error }
    .component = { $name }:
    .color = Farbe:
    .linetype = Linientyp:
    .lineweight = Linienstärke:
    .by-layer = ByLayer
    .continuous = Durchgezogen
    .body-fill = Füllung zwischen den Hüllkurven:
    .fill = Füllung:
    .no-fill = Keine
    .solid = Vollfläche
    .hatch = Schraffur { $pattern }
    .transparency = Transparenz (%):
    .hatch-spacing = Schraffurabstand (m):
    .silhouettes-every = Umrisse alle (m):
    .save-default = Als Standard speichern
    .load-default = Standard verwenden
    .pick-linetype = Wählen Sie für „{ $name }“ einen Linientyp aus der Liste.
    .pick-lineweight = Wählen Sie für „{ $name }“ eine Linienstärke aus der Liste.
    .pick-fill = Wählen Sie eine Füllung aus der Liste.
    .the-transparency = Die Transparenz
    .the-hatch-spacing = Der Schraffurabstand
    .the-silhouettes-spacing = Der Abstand der Umrisse
    .no-user-folder = Der Benutzerordner wurde nicht gefunden.

## Die in der Zeichnung gespeicherten Schleppkurven und warum eine nicht
## geöffnet werden kann (Sätze nach „… ist beschädigt:“)

store =
    .unknown-format = Die in der Zeichnung gespeicherte Schleppkurve hat ein unbekanntes Format.
    .newer = Die Schleppkurve wurde von einem neueren Steerline gespeichert (Format { $version }; diese Version liest bis { $known }).
    .no-version = Die in der Zeichnung gespeicherte Schleppkurve gibt ihre Version nicht an.
    .damaged = Die in der Zeichnung gespeicherte Schleppkurve ist beschädigt: { $why }.
    .path-damaged = Die in der Zeichnung gespeicherte Schleppkurve { $path } ist beschädigt: { $problem }.
    .other-path = Der Datensatz „{ $record }“ der Zeichnung enthält die Schleppkurve „{ $path }“; er wird nicht verwendet.
    .bad-scale = der Zeichnungsmaßstab (Meter pro Einheit) ist keine positive Zahl
    .bad-start = der Startpunkt oder seine Richtung ist keine Zahl
    .steering-count = sie hat { $modes } Fahrmodi für { $points } Punkte
    .node-count = sie hat { $marks } Klickmarken für { $points } Punkte
    .initial-units = sie hat { $poses } Anfangsstellungen von Teilfahrzeugen für { $units } Teilfahrzeuge, oder eine ist keine Zahl
    .trail-count = sie hat { $trails } Ziehspuren für { $points } Punkte
    .trail-not-dragged = Punkt { $point } hat eine Ziehspur, ist aber kein gezogener Klick
    .bad-trail = die Ziehspur von Punkt { $point } ist länger als 2 km oder hat einen Punkt, der keine Zahl ist
    .open-last-click = der letzte Punkt schließt keinen Klick ab
    .bad-point = Punkt { $point } ist keine Zahl
    .bad-free-steering = die freie Fahrt von Punkt { $point } hat einen Radius, eine Geschwindigkeit, eine Zeit oder einen Seitenreibungsbeiwert, die nicht positiv sind, oder einen Seitenreibungsbeiwert oder eine Querneigung außerhalb der Bereiche des Dialogfelds Lenkung
    .bad-arc-radius = der Bogen von Punkt { $point } hat einen Radius, der keine positive Zahl ist
    .bad-simulation = die Simulationseinstellungen haben eine Geschwindigkeit, eine Zeit oder einen Seitenreibungsbeiwert, die nicht positiv sind, einen Seitenreibungsbeiwert oder eine Querneigung außerhalb der Bereiche des Dialogfelds Simulieren, oder Querneigung und Seitenreibungsbeiwert ergeben zusammen null oder weniger
    .bad-miss-tolerance = die Zieltoleranz der Simulation liegt nicht zwischen { $low } und { $high } m
    .rear-steering-format = die Hinterachslenkung erfordert Format 11 oder neuer
    .format-12 = die reine Hinterachslenkung, die Rutsch- oder Knicklenkung und das Mittelrad (Spurweite 0) erfordern Format 12 oder neuer
    .format-13 = Frei-Klicks ohne Ziehen und Ziehbewegungen, die dem Cursor folgen, erfordern Format 13 oder neuer
    .format-14 = die Vorderradlenkung mit Rahmenknickung erfordert Format 14 oder neuer
    .format-15 = der Grundriss aus Rechtecken eines Teilfahrzeugs erfordert Format 15 oder neuer
    .format-20 = der Abkuppelpunkt erfordert Format 20 oder neuer
    .format-22 = die Ladung einer Teleskopdeichsel und die Lenkung der Hinterachse über den Knickwinkel erfordern Format 22 oder neuer
    .format-23 = ein Klick, der einer Linie folgt, erfordert Format 23 oder neuer
    .bad-uncoupling = sie kuppelt bei Punkt { $point } ab, ihr letzter Klick ist aber Klick { $last }
    .uncoupled-rigid = sie kuppelt ein Fahrzeug ohne Anhänger ab
    .bad-profile = ihr Geschwindigkeitsprofil ist ungültig: { $why }

## STLN CUSTOM: das Dialogfeld „Fahrzeug erstellen“

# .suggested-name: der vorgeschlagene Name, der des Basisfahrzeugs mit der Markierung dahinter.
# .own-vehicle-of und .copy-*: was in die Datei des eigenen Fahrzeugs geschrieben wird, seine Quelle.
# .copy-*: die ID in geraden Anführungszeichen, "id": Steerline liest sie wieder, um das Ursprungsfahrzeug zu finden.
custom =
    .title = Fahrzeug erstellen
    .save = Speichern
    .prompt = Füllen Sie das Dialogfeld „Fahrzeug erstellen“ aus:
    .name = Fahrzeugname:
    .suggested-name = { $base } (eigenes)
    .suggested-name-numbered = { $base } (eigenes { $n })
    .measures-metres = Maße (Meter)
    .measures-metres-degrees = Maße (Meter und Grad)
    .unit-metres = Teilfahrzeug { $unit } (Meter)
    .unit-metres-degrees = Teilfahrzeug { $unit } (Meter und Grad)
    .angles = Winkel (Grad)
    .length = Gesamtlänge (m):
    .width = Karosseriebreite (m):
    .height = Gesamthöhe (m, 0 falls unbekannt):
    .front-overhang = Überhang vorn (Stoßfänger bis Achse) (m):
    .front-of-hitch = Front vor der Kupplung (m; negativ, wenn sie dahinter beginnt):
    .wheelbase = Radstand (m):
    .front-to-rear-axle = Front bis Hinterachse (m):
    .rear-overhang = Überhang hinten (Achse bis Stoßfänger) (m):
    .corner-chamfer = Eckenrundung / Eckabschrägung (m):
    .front-axle-position = Front bis Vorderachse (m):
    .front-track = Spurweite vorn (m):
    .front-tyre = Reifenbreite vorn (m):
    .rear-track = Spurweite hinten (m):
    .rear-tyre = Reifenbreite hinten (m):
    .counter-phase-front-lock = Max. Lenkeinschlag vorn, gegenläufig (°):
    .counter-phase-rear-lock = Max. Lenkeinschlag hinten, gegenläufig (°):
    .bogie-lock = Max. Lenkeinschlag des gelenkten Achsaggregats (°):
    .articulation-joint = Knickgelenk, hinter der Vorderachse (m):
    .frame-articulation = Max. Knickwinkel des Rahmens (°):
    .articulation-ratio = Verhältnis Lenkeinschlag der Hinterachse zu Knickwinkel:
    .reach-hitch = Kupplung der Teleskopdeichsel, hinter dem Drehschemel (m):
    .hitch = Kupplung hinter der Hinterachse (m):
    .towed = Kupplung bis Achse (m):
    .between-bunks = Zwischen den beiden Drehschemeln der Ladung (m):
    .max-steer = Max. Lenkeinschlag (°)
    .two-wheel-front-lock = Max. Lenkeinschlag vorn bei reiner Vorderradlenkung (°)
    .max-rear-steer = Max. Lenkeinschlag hinten (°)
    .skid-steer-angle = Äquivalenter kinematischer Winkel bei Rutschlenkung (°)
    .articulated-steer-angle = Kinematischer Vorderachswinkel bei Knicklenkung (°)
    .front-wheel-steer = Max. Lenkeinschlag der Vorderräder am Rahmen (°)
    .max-articulation = Max. Knickwinkel (°)
    .field-label = { $label }:
    .unit-label = Teilfahrzeug { $unit }: { $label }
    .unit-prefix = Teilfahrzeug { $unit }:
    .reserved-id = Die ID „{ $id }“ ist nicht verwendbar: Windows reserviert diesen Namen für ein Gerät.
    .invalid-id = Die ID „{ $id }“ ist nicht verwendbar: Verwenden Sie nur die Buchstaben a–z und A–Z, Ziffern, „-“ oder „_“, ohne Leerzeichen.
    .taken-id = Es gibt bereits ein Fahrzeug mit der ID „{ $id }“ (in der Bibliothek oder eigenes).
    .name-missing = Geben Sie einen Namen für das Fahrzeug ein.
    .not-text = „{ $key }“ muss ein Text sein.
    .measure-not-a-number = Das Maß „{ $measure }“ ist keine Zahl.
    .measures-do-not-fit = Die Maße passen nicht zusammen: { $reason }
    .no-folder = Der Ordner der eigenen Fahrzeuge wurde nicht gefunden.
    .not-saved = Das Fahrzeug wurde nicht gespeichert: { $error }.
    .own-vehicle-of = Eigenes Fahrzeug auf Basis von { $base }
    .copy-unchanged = Kopie von "{ $id }" ohne Maßänderungen
    .copy-changed = Kopie von "{ $id }" mit vom Benutzer geänderten Maßen
    .copy-unchanged-of = Kopie von "{ $id }" (aus "{ $origin }") ohne Maßänderungen
    .copy-changed-of = Kopie von "{ $id }" (aus "{ $origin }") mit vom Benutzer geänderten Maßen
    .height-rule = Abgeleitet vom Basisfahrzeug „{ $base }“: Es ist dessen Höhe, in „Fahrzeug erstellen“ unverändert, obwohl sich Länge oder Breite des Teilfahrzeugs geändert haben.

## Was die Berechnung zu einem ungültigen Fahrzeug, seiner
## Hinterachslenkung und den Fahrzeugdateien meldet. Jedes $field kommt
## schon benannt an: mit seinem Schlüssel, „Überhang hinten
## (rear_overhang)“, in einer Datei; nur mit seiner Beschriftung im
## Dialogfeld „Fahrzeug erstellen“. Zahlen kommen geschrieben an.

engine =
    .unit-in-file = Teilfahrzeug { $unit }:
    .not-a-number = keine Zahl
    .infinity = unendlich
    .minus-infinity = minus unendlich
    .missing = fehlt
    .is = ist { $value }
    .no-units = das Fahrzeug hat keine Teilfahrzeuge
    .max-steer = { $field }: { $value } außerhalb des Bereichs (0°, 80°)
    .max-articulation = { $field }: muss endlich und nicht negativ sein (ist { $value })
    .rear-steering = { $field }: { $error }
    .not-finite = { $field } muss endlich sein (ist { $value })
    .not-positive = { $field } muss positiv sein (ist { $value })
    .negative = { $field } muss endlich und nicht negativ sein (ist { $value })
    .height = { $field } muss eine positive Zahl sein (ist { $value })
    .height-source = die Höhe erfordert Quelle und Fundstelle ({ $document } und { $locator })
    .height-rule = eine Referenzhöhe erfordert ihre Regel ({ $rule })
    .missing-steer-axle = { $field } ist erforderlich
    .steer-axle-at-front = { $position_field } ({ $position }) muss gleich { $front_field } ({ $front }) sein
    .wheelbase = { $field } muss positiv sein (ist { $value })
    .joint = { $field }: { $joint_field } muss zwischen den beiden Achsen liegen, mehr als 0 m und weniger als { $wheelbase } m hinter der Vorderachse (ist { $value })
    .steer-axle-on-towed = { $field } ist nur bei Teilfahrzeug 1 oder beim Anhänger einer Ladung zulässig
    .guided-axle = { $field } muss am Drehschemel der Ladung oder davor liegen, mindestens { $least } m vor der Hinterachse
    .towed-front = { $front_field } ({ $front }) muss { $axle_field } − { $towed_field } ({ $from_hitch }) sein
    .towed-from-hitch = { $field } ist bei einem gezogenen Teilfahrzeug erforderlich und positiv ({ $given })
    .hitch = { $field } ist erforderlich und endlich, wenn das Teilfahrzeug Teilfahrzeug { $next } zieht ({ $given })
    .length = { $sum } = { $total } stimmt nicht mit { $length_field } = { $length } überein
    .body = { $field }: { $error }
    .body-part = Rechteck { $part } muss innerhalb der Länge liegen, vor seinem Ende beginnen und eine positive Breite haben (es reicht von { $from } bis { $to } m und ist { $width } m breit)
    .body-gap = kein Rechteck deckt das Teilfahrzeug { $at } m hinter seiner Front ab
    .body-width = das breiteste Rechteck ist { $widest } m breit und muss { $width_field } ({ $width } m) entsprechen
    .body-chamfer = hat scharfe Ecken: { $chamfer } muss 0 sein
    .body-wheels = an der { $axle } ist er { $width } m breit, schmaler als seine Räder ({ $wheels } m)
    .rear-only-needs-rigid = die reine Hinterachslenkung erfordert ein starres Fahrzeug mit nur einem Aufbau
    .skid-steer-needs-rigid = die Rutschlenkung erfordert ein starres Fahrzeug mit nur einem Aufbau
    .articulation-needs-one-body = die Knicklenkung erfordert ein als ein Aufbau dargestelltes Fahrzeug
    .counter-phase-needs-rigid = die gegenläufige Lenkung erfordert ein starres Fahrzeug mit nur einem Aufbau
    .front-lock-range = { $field } muss zwischen 0° und 80° liegen, beide ausgeschlossen
    .rear-lock-range = { $field } muss zwischen 0° und 90° liegen, beide ausgeschlossen
    .lock-ratio = das Verhältnis der Lenkeinschläge liegt außerhalb des Bereichs
    .articulation-range = { $field } muss zwischen 0° und { $limit } liegen, beide ausgeschlossen
    .manual-needs-towed-unit = die manuelle Lenkung des Achsaggregats erfordert ein gezogenes Teilfahrzeug
    .max-angle-range = { $field } muss zwischen 0° und 90° liegen, beide ausgeschlossen
    .angle-over-limit = der Winkel { $angle } überschreitet die Grenze von ±{ $limit }
    .articulation-steer-needs-towed-unit = die Lenkung der Hinterachse über den Knickwinkel erfordert ein gezogenes Teilfahrzeug
    .articulation-steer-range = { $field } muss größer als 0 und höchstens 2 sein
    .reach-needs-trailer = die Ladung einer Teleskopdeichsel muss zwischen dem ziehenden Teilfahrzeug und seinem Anhänger liegen
    .reach-range = { $field } muss größer als 0 sein und mindestens { $reach } m Deichsel bis zur geführten Achse lassen
    .reach-bunk = { $hitch } der Ladung muss 0 sein und, wenn ihr Anhänger keine { $axle } hat, auch { $towed } des Anhängers
    .reach-trailer-steering = beim Anhänger einer Ladung nicht zulässig
    .no-counter-phase = Dieses Teilfahrzeug hat keine gegenläufige Hinterachslenkung.
    .no-manual = Dieses Teilfahrzeug hat keine manuelle Hinterachslenkung.
    .at-line = Zeile { $line }: { $what }
    .prefixed = { $subject }: { $detail }
    .missing-field = das Feld „{ $field }“ fehlt
    .duplicate-key = das Feld „{ $field }“ ist doppelt vorhanden
    .not-a-number-value = ein Wert hat nicht den erwarteten Typ: Er muss eine Zahl sein
    .wrong-type = ein Wert hat nicht den erwarteten Typ
    .unknown-value = der Wert „{ $value }“ wird nicht erkannt
    .malformed = die Datei ist kein gültiges TOML
    .folder-unreadable = der Ordner konnte nicht gelesen werden ({ $why })
    .file-unreadable = die Datei konnte nicht gelesen werden ({ $why })
    .io-not-found = nicht vorhanden
    .io-permission-denied = Zugriff verweigert
    .io-already-exists = eine Datei mit diesem Namen existiert bereits
    .io-not-a-directory = ein Teil des Pfads ist eine Datei, kein Ordner
    .io-is-a-directory = das ist ein Ordner, keine Datei
    .io-storage-full = der Datenträger ist voll
    .io-read-only = der Datenträger ist schreibgeschützt
    .io-not-utf8 = kein UTF-8-Text
    .io-code = Systemfehler { $code }
    .io-other = Systemfehler
    .reserved-id = ID „{ $id }“: Windows reserviert diesen Namen für ein Gerät
    .invalid-id = ID „{ $id }“: Verwenden Sie nur die Buchstaben a–z und A–Z, Ziffern, „-“ oder „_“
    .file-exists = die Datei { $path } existiert bereits
    .folder-not-created = der Ordner { $path } konnte nicht erstellt werden: { $why }
    .file-not-written = { $path } konnte nicht geschrieben werden: { $why }

## Die Felder eines Fahrzeugs, wie eine Meldung sie nennt

field =
    .height-metres = Gesamthöhe
    .height-document = Quelle der Höhe
    .height-locator = Fundstelle der Höhe
    .height-derived = Regel der Höhe
    .length-sum = Überhang vorn + Radstand + Überhang hinten
    .wheelbase = Radstand
    .steer-axle-position = Position der Vorderachse
    .rear-axle-position = Position der Hinterachse
    .steer-axle-tyre = Reifen der Vorderachse
    .rear-axle-tyre = Reifen der Hinterachse
    .steer-axle-track = Spurweite der Vorderachse
    .rear-axle-track = Spurweite der Hinterachse
    .tyre-width = Reifenbreite
    .track = Spurweite
    .position = Position
    .hitch = Kupplung hinter der Hinterachse
    .towed = Abstand Kupplung bis Achse
    .front-overhang = Überhang vorn
    .rear-overhang = Überhang hinten
    .corner-chamfer = Eckabschrägung
    .max-articulation = Maximaler Knickwinkel
    .max-steer = Maximaler Lenkeinschlag
    .rear-steering = Hinterachslenkung
    .front-lock = Maximaler Lenkeinschlag vorn, gegenläufig
    .rear-lock = Maximaler Lenkeinschlag hinten, gegenläufig
    .max-angle = Maximaler Lenkeinschlag des gelenkten Achsaggregats
    .joint = Knickgelenk
    .articulation-ratio = Verhältnis Lenkeinschlag zu Knickwinkel
    .reach-hitch = Kupplung der Teleskopdeichsel
    .steer-axle = Vorderachse
    .rear-axle = Hinterachse
    .length = Gesamtlänge
    .width = Karosseriebreite
    .body = Grundriss aus Rechtecken
