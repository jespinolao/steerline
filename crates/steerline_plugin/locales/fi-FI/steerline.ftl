# Steerline suomeksi, käännetty espanjankielisestä tiedostosta (es-ES), joka on
# alkuperäinen. Jos Steerlinea ei ole jollakin kielellä, tekstit näkyvät
# englanniksi, kuten Open CAD Studiossa.
#
# Avaimia (merkin ”=” vasemmalla puolella) ei käännetä, ei myöskään komentojen
# (STLN …), tasojen (STEERLINE-…) eikä tietueiden nimiä. Jokainen { $arvo }
# säilyttää nimensä. Luvut tulevat valmiiksi kirjoitettuina, desimaalipilkulla.
# Arvoa ei taivuteta: sijamuoto on sen edellä olevassa sanassa.
#
# Termit: Väyläviraston ohjeita 6/2026 (ajoura, ajouramalli, ajolinja,
# mitoitusajoneuvo, kääntösäde etuakselin keskelle, kääntymiskulma) ja 22/2020
# (ulkosäde, sisäsäde);
# Liikenneviraston ohjeita 30/2013 (sivukaltevuus, sivukitkakerroin);
# asetus (EU) N:o 1230/2012 (akseliväli, etuylitys, takaylitys, raideleveys,
# kytkentäkohta); E-sääntö nro 79 (ohjauskulma, ohjausaika, ääriasento);
# tieliikennelaki 729/2018 (vetoauto, teli, ohjaava akseli, runko-ohjaus,
# ääriviiva); Traficomin perustelumuistio 25.5.2020 (puoliperävaunuyhdistelmä,
# B-linkki, A-tupla, AB-tupla, B-tripla); Oulun yliopiston raportti 20.8.2018
# HCT-puutavarayhdistelmistä (nivelkulma).
# Ajoneuvon peittämä alue on aina ”ajoura”, ei ”pyyhkäisy”, joka on OCS:n
# komento SWEEP; ”ajolinja” on vain ajettu viiva.

## Liitännäinen

plugin =
    .description = Ajoneuvojen ajourat: linja- ja kuorma-autojen tarvitsema tila suunnitelmakartalla.

## Yhteiset tekstit

common =
    .ok = OK
    .close = Sulje
    .cancel = Peruuta
    .point-not-valid = Piste ei kelpaa.
    .pick-an-entity = Valitse ajouran objekti.
    .pick-the-path = Valitse ajoura:

## Valintanauha: ryhmät ja painikkeet. Rivinvaihto jakaa tekstin kahdelle
## riville.

ribbon =
    .vehicle = Ajoneuvo
    .library = Kirjasto
    .create-vehicle =
        Luo
        ajoneuvo
    .path = Ajoura
    .drive = Aja
    .follow =
        Seuraa
        viivaa
    .continue = Jatka
    .continue-as-new = Jatka uutena
    .copy-and-continue = Kopioi ja jatka
    .corner = Kulmakäännös
    .free = Vapaa
    .straight = Suora
    .arc = Kaari
    .reverse = Peruutusajo
    .edit = Muokkaa
    .remove-segment = Poista osuus
    .change-vehicle =
        Vaihda
        ajoneuvo
    .uncouple = Irrota
    .couple = Kytke
    .sheet = Ajoneuvotiedot
    .simulate = Simuloi
    .profile = Profiili
    .clearance = Liikkumisvara
    .view-3d = 3D-näkymä
    .delete = Poista
    .settings = Asetukset
    .commands = Komennot

## Komentorivi

commands =
    .extra-word = Ylimääräinen sana ”{ $word }”.
    .unknown = Tuntematon komento: { $command }.
    .action = Toiminto <DRIVE>:
    .vehicle-id = Ajoneuvon tunnus <ei mitään>:

## Valintaikkuna ”Steerlinen komennot” (STLN COMMANDS): mitä kukin komento
## tekee, yhdellä rivillä. Liitännäinen lisää eteen komennon, jota ei käännetä.

help =
    .ask = Kysyy toiminnon; Enter aloittaa ajon.
    .drive = Ajaa nykyistä ajoneuvoa suunnitelmakartalla.
    .follow = Ajaa nykyistä ajoneuvoa jo piirrettyä viivaa pitkin.
    .continue = Jatkaa ajouraa siitä, mihin se päättyi.
    .continue-new = Aloittaa uuden ajouran toisen lopusta; alkuperäinen ei muutu.
    .copy = Kopioi ajouran ja jatkaa kopiota.
    .edit = Muokkaa ajouran napsautettuja pisteitä.
    .remove-segment = Poistaa piirretyn ajouran viimeisen osuuden.
    .change-vehicle = Tekee ajouran uudelleen annetulla tai kirjastosta valitulla ajoneuvolla.
    .uncouple = Jättää perävaunun valittuun pisteeseen ja jatkaa pelkällä vetoautolla.
    .couple = Kytkee ajouran irrotetun perävaunun takaisin.
    .free = Oletustila: ajoneuvo seuraa kohdistinta.
    .straight = Ajon aikana jokainen piste jatkaa ajouraa nykyiseen suuntaan.
    .arc = Vakiosäteinen kaari; piste määrää sen kulman.
    .reverse = Vaihtaa ajon aikana peruutusajon ja eteenpäinajon välillä.
    .steering = Lisäasetus: Vapaa- ja Kaari-tilojen kääntösäde.
    .sheet = Piirtää ajoneuvon tiedot ajouran viereen.
    .simulate = Simuloi ajouran annetulla nopeudella ja piirtää tuloksen sen päälle.
    .profile = Piirtää kuvaajan ajonopeudesta ajouran eri kohdissa.
    .clearance = Merkitsee kohdat, joissa ajoura koskettaa reunatukia tai esteitä.
    .view-3d = Näyttää tai piilottaa ajouran 3D-ajoneuvot.
    .template = Piirtää ajoneuvon ajouramallin ja merkitsee sen säteet.
    .corner = Piirtää kulmakäännöksen millä tahansa kulmalla: tulo, poistuminen ja merkinnät.
    .style = Asettaa ajourien värin, viivatyypin, viivanpaksuuden ja täytön.
    .delete = Poistaa piirretyn ajouran.
    .library = Luettelee ajoneuvot tai asettaa nykyisen ajoneuvon.
    .custom = Määrittää oman ajoneuvon annetun tai nykyisen ajoneuvon pohjalta.
    .settings = Asettaa piirustusyksiköt, sivukitkan standardin ja ajourien tyylin.
    .commands = Luettelee nämä komennot.

commands-dialog =
    .title = Steerlinen komennot
    .prompt = Sulje valintaikkuna ”Steerlinen komennot”:

## Nykyinen ajoneuvo ja käynnissä oleva ajo

steerline =
    .no-drive = Ajo ei ole käynnissä.
    .other-drawing = Ajo oli toisessa piirustuksessa.
    .not-found-with-rejected = { $error } Hylätyt omat ajoneuvot: { $reasons }
    .no-such-vehicle = Tunnuksella ”{ $id }” ei löydy ajoneuvoa.
    .rejected = Oma ajoneuvo hylätty: { $reason }
    .current-vehicle-missing = Nykyistä ajoneuvoa ”{ $id }” ei löydy.

## STLN FINISH

mailbox =
    .nothing = Steerlinella ei ole mitään kesken.
    .superseded = Mitään ei piirretty: toinen komento käynnistyi ensin.
    .other-drawing = Mitään ei piirretty: ajoura oli toisessa piirustuksessa.

## Mitä istuntojen välillä muistetaan

remember =
    .not-saved = Nykyistä ajoneuvoa ei voitu tallentaa tiedostoon { $path }.

## Piirustusyksiköt

units =
    .from-drawing = Piirustuksen mukaan
    .millimeters = Millimetrit
    .centimeters = Senttimetrit
    .meters = Metrit
    .kilometers = Kilometrit
    .inches = Tuumat
    .feet = Jalat
    .miles = Mailit
    .yards = Jaardit

## Miksi tallennettua tietuetta ei voi lukea (asetukset tai tyyli)

record =
    .unknown-format = tallennusmuoto on tuntematon
    .cut-or-invalid = teksti on katkennut tai virheellinen
    .newer = tallennettu uudemmalla Steerlinella (muoto { $version }; tämä versio lukee muotoon { $known } asti)
    .missing-data = tieto puuttuu tai ei ole odotetussa muodossa
    .no-version = versiota ei ole ilmoitettu

## Mistä yksikön korkeus on peräisin

height =
    .published = valmistaja
    .design = standardi
    .reference = vertailuarvo
    .declared = ilmoitettu
    .no-source = ei lähdettä

## STLN SETTINGS ja STLN STYLE: valintaikkuna ja sen kolme osaa

settings =
    .title = Steerlinen asetukset
    .units = Yksiköt
    .drawing-units = Piirustusyksiköt:
    .standard = Standardi
    .side-friction-table = Sivukitkataulukko:
    .style = Tyyli
    .prompt = Täytä valintaikkuna ”Steerlinen asetukset”:

## Sivukitkan standardi: nimi asetusten luettelossa, lyhyt nimi
## valintaikkunoissa, ajoneuvon tiedoissa ja nopeusprofiilissa sekä virhe, kun
## taulukko on tallennettu uudemmalla versiolla. Standardien nimiä ei käännetä.

standard =
    .mop = MOP (Chile)
    .aashto = AASHTO (USA)
    .es-3-1-ic = Norma 3.1-IC (Espanja)
    .fr-setra-2006 = Sétra 2006, confort (Ranska)
    .it-dm-2001-extraurbane = DM 2001 extraurbane (Italia)
    .it-dm-2001-urbane = DM 2001 urbane (Italia)
    .jp-kozorei = Kozorei (Japani)
    .kr-gujo = Gujo Gyuchik (Korea)
    .cn-cjj-37 = CJJ 37-2012 (Kiina)
    .mx-nom-004 = NOM-004-SEDATU-2023 (Meksiko)
    .mx-sct-2018 = SCT 2018, intersecciones (Meksiko)
    .pe-dg-2018 = DG-2018 (Peru)
    .br-dner-1999 = DNER 1999 (Brasilia)
    .au-mrwa-2026 = MRWA 2026 (Länsi-Australia)
    .au-austroads-2026 = Austroads 2026 (Australia)
    .se-vgu-2024 = VGU 2024 (Ruotsi)
    .fi-lo-30 = LO 30/2013 (Suomi)
    .pl-wr-d-24 = WR-D-24-2 (Puola)
    .no-v120 = N-V120 (Norja)
    .tw-motc-2026 = MOTC 2026 (Taiwan)
    .dk-vejregler-2023 = Vejregler 2023 (Tanska)
    .ca-bc-moti-2019 = BC MoTI 2019 (Kanada)
    .ke-rdm-2025 = RDM 1.3 (Kenia)
    .py-mopc-2019 = MOPC 2019 (Paraguay)
    .id-pdgj-2021 = PDGJ 2021 (Indonesia)
    .il-hanchayot-2020 = Hanchayot 2020 (Israel)
    .za-red-book-2000 = Red Book 2000 (Etelä-Afrikka)
    .gh-rdg-2023 = RDG 2023 (Ghana)
    .hn-soptravi-1996 = SOPTRAVI 1996 (Honduras)
    .am-hhshn-2022 = HHShN 32-01 (Armenia)
    .mz-ane-2019 = ANE 2019 (Mosambik)
    .us-ca-hdm-2023 = HDM 2023 (Kalifornia)
    .tz-rgdm-2011 = RGDM 2011 (Tansania)
    .zm-rda-2019 = RDA 2019 (Sambia)
    .mw-lvrm-2020 = LVRM 2020 (Malawi)
    .et-era-2013 = ERA 2013 (Etiopia)
    .ss-mrb-2013 = MRB 2013 päällystämättömät tiet (Etelä-Sudan)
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
    .ss-mrb-2013-short = MRB 2013 päällystämättömät tiet
    .newer = Piirustuksen sivukitkataulukko on tallennettu uudemmalla Steerlinella.

## STLN LIBRARY: ajoneuvokirjaston valintaikkuna

library =
    .title = Ajoneuvokirjasto – Valitse nykyinen ajoneuvo
    .change-title = Ajoneuvokirjasto – Vaihda ajoneuvo
    .select = Valitse ajoneuvo
    .prompt = Valitse ajoneuvo valintaikkunasta:
    .no-vehicles = Ajoneuvoja ei ole käytettävissä.
    .category = Luokka / standardi
    .vehicle = Ajoneuvo
    .view = Näkymä
    .view-side = Sivulta
    .view-plan = Ylhäältä
    .view-3d = 3D
    .dimensions = Mitat
    .turning-and-configuration = Kääntyvyys ja rakenne
    .overall-length = Kokonaispituus
    .width = Leveys
    .max-width = Suurin leveys
    .wheelbase = Akseliväli
    .wheelbase-unit-1 = Akseliväli · yksikkö 1
    .front-overhang = Etuylitys
    .front-overhang-unit-1 = Etuylitys · yksikkö 1
    .rear-overhang = Takaylitys
    .rear-overhang-unit-1 = Takaylitys · yksikkö 1
    .overall-height = Kokonaiskorkeus
    .height-of-unit = Korkeus · yksikkö { $unit }
    .no-data = Ei tietoa
    .min-front-axle-radius = Pienin säde etuakselin keskelle
    .outer-tyre-radius = Säde ulomman eturenkaan ulkoreunaan
    .max-steer = Suurin ohjauskulma
    .steering = Ohjaus
    .rear-only = Vain taka-akseli
    .skid-steer = Liukuohjaus
    .articulated = Runko-ohjaus
    .front-steer-articulated = Etupyörät ja runko-ohjaus
    .outer-front-wheel-radius = Säde ulomman etupyörän keskelle
    .rear-lock = Takapyörien ääriasento
    .max-articulation = Suurin nivelkulma
    .variant = Variantti
    .market = Markkina-alue

## Kirjasto: luettelon luokat

category =
    .all = Kaikki luokat
    .redevu = Chile – REDEVU
    .red-urban = Chile – RED-kaupunkilinja-autot
    .aashto = AASHTO
    .dg2018 = DG-2018
    .es-3-1-ic = Espanja – 3.1-IC
    .jp-kozorei = Japani – Kozorei
    .kr-gujo = Korea – Gujo Gyuchik
    .cn-jtg-d20 = Kiina – JTG D20
    .mx-sct = Meksiko – SCT
    .br-dnit = Brasilia – DNIT
    .au-austroads = Australia – Austroads
    .nz-rts18 = Uusi-Seelanti – RTS 18
    .se-vgu = Ruotsi – VGU
    .fi-vayla = Suomi – Väylävirasto
    .pl-wrd31 = Puola – WR-D-31-1
    .no-n100 = Norja – N100
    .tw-motc = Taiwan – MOTC
    .dk-vejregler = Tanska – Vejregler
    .ca-bc-moti = Kanada (Brittiläinen Kolumbia) – BC MoTI
    .hk-tpdm = Hongkong – TPDM
    .ke-rdm = Kenia – RDM 1.3
    .nl-crow = Alankomaat – CROW
    .ss-mrb = Etelä-Sudan – MRB
    .lr-mpw = Liberia – MPW
    .sl-slra = Sierra Leone – SLRA
    .ug-urdm = Uganda – URDM
    .et-era = Etiopia – ERA
    .lt-r3601 = Liettua – R 36-01
    .la-rdm = Laos – RDM
    .mw-lvrm = Malawi – LVRM
    .ng-fmw = Nigeria – FMW
    .zm-rda = Sambia – RDA
    .tz-rgdm = Tansania – RGDM
    .ca-on-mto = Kanada (Ontario) – MTO
    .ca-ab-hgdg = Kanada (Alberta) – HGDG
    .us-ca-hdm = USA (Kalifornia) – HDM
    .ua-hbn = Ukraina – HBN V.2.3-555
    .mz-ane = Mosambik – ANE
    .am-hhshn = Armenia – HHShN 32-01
    .hr-hc = Kroatia – HC
    .hn-soptravi = Honduras – SOPTRAVI
    .gh-rdg = Ghana – RDG
    .is-vhr = Islanti – Veghönnunarreglur
    .sk-ssc = Slovakia – SSC
    .cz-metodika = Tshekki – Metodika 2015
    .za-redbook = Etelä-Afrikka – Red Book 2000
    .il-hanchayot = Israel – Hanchayot
    .lv-lvc = Latvia – LVC
    .ie-dngeo = Irlanti – DN-GEO-03060
    .id-pdgj = Indonesia – PDGJ
    .car = Tuotantomallit – Henkilöautot
    .suv = Tuotantomallit – SUV
    .pickup = Tuotantomallit – Avopakettiautot
    .van = Tuotantomallit – Pakettiautot
    .truck = Tuotantomallit – Kuorma-autot
    .tractor = Tuotantomallit – Vetoautot
    .bus = Tuotantomallit – Linja-autot
    .motorcycle = Tuotantomallit – Moottoripyörät
    .cycles = Tuotantomallit – Polkupyörät
    .commercial = Tuotantomallit
    .emergency = Erikoisajoneuvot – Ensihoito
    .fire = Erikoisajoneuvot – Paloautot
    .port = Erikoisajoneuvot – Satamakoneet
    .heavy-haulage = Erikoisajoneuvot – Erikoiskuljetukset
    .mining = Erikoisajoneuvot – Kaivoskoneet
    .mobile-crane = Erikoisajoneuvot – Ajoneuvonosturit
    .construction = Erikoisajoneuvot – Rakennuskoneet
    .custom = Omat ajoneuvot

## Ajoneuvojen nimet: viestissä `vehicle` on yksi attribuutti kutakin ajoneuvon
## tunnusta kohti (espanjaksi nimi luetaan ajoneuvon tiedostosta). Ilman
## perävaunujaan ajava ajoneuvo saa tämän merkinnän.

names =
    .uncoupled = { $name } (ilman perävaunua)

## Kirjaston ajoneuvot tunnuksen mukaan. Standardien ja valmistajien nimet
## säilyvät; suluissa oleva variantti käännetään, ja siinä olevan
## markkina-alueen on oltava sama kuin viestissä `market`, jonka kirjasto
## näyttää erikseen. Suomen mitoitusajoneuvoilla on Väyläviraston ohjeen nimet.

vehicle =
    .aashto-a-bus = Nivellinja-auto A-BUS 18,29 m (AASHTO)
    .aashto-bus-12 = Kaukoliikenteen linja-auto BUS-12 12,36 m (AASHTO)
    .aashto-bus-14 = Kaukoliikenteen linja-auto BUS-14 13,86 m (AASHTO)
    .aashto-city-bus = Kaupunkilinja-auto CITY-BUS 12,19 m (AASHTO)
    .aashto-mh = Matkailuauto MH 9,15 m (AASHTO)
    .aashto-mh-b = Matkailuauto ja veneenkuljetusperävaunu MH/B 16,16 m (AASHTO)
    .aashto-p = Henkilöauto P 5,79 m (AASHTO)
    .aashto-p-b = Henkilöauto ja veneenkuljetusperävaunu P/B 12,80 m (AASHTO)
    .aashto-p-t = Henkilöauto ja matkailuperävaunu P/T 14,84 m (AASHTO)
    .aashto-s-bus-11 = Koululinja-auto S-BUS-11 10,91 m (AASHTO)
    .aashto-s-bus-12 = Koululinja-auto S-BUS-12 12,19 m (AASHTO)
    .aashto-su-12 = Kolmiakselinen kuorma-auto SU-12 12,04 m (AASHTO)
    .aashto-su-9 = Kaksiakselinen kuorma-auto SU-9 9,14 m (AASHTO)
    .aashto-wb-12 = Puoliperävaunuyhdistelmä WB-12 13,87 m (AASHTO)
    .aashto-wb-19 = Puoliperävaunuyhdistelmä WB-19 21,03 m (AASHTO)
    .aashto-wb-20 = Puoliperävaunuyhdistelmä WB-20 22,40 m (AASHTO)
    .aashto-wb-20d = A-tupla WB-20D 22,04 m (AASHTO)
    .aashto-wb-28d = A-tupla Rocky Mountain WB-28D 29,67 m (AASHTO)
    .aashto-wb-33d = A-tupla Turnpike WB-33D 34,75 m (AASHTO)
    .am-hhshn-automovil = Henkilöauto 4,90 m (HHShN 32-01)
    .am-hhshn-bus = Kolmiakselinen linja-auto 15,00 m (HHShN 32-01)
    .am-hhshn-camion = Kuorma-auto 12,00 m (HHShN 32-01)
    .am-hhshn-camion-remolque = Kuorma-auto ja perävaunu 19,80 m (HHShN 32-01)
    .am-hhshn-semirremolque = Puoliperävaunuyhdistelmä 16,50 m (HHShN 32-01)
    .au-austroads-automovil = Henkilöauto 5,20 m (Austroads)
    .au-austroads-automovil-remolque = Henkilöauto ja perävaunu 17,60 m (Austroads)
    .au-austroads-bitren-25 = B-linkki 25,00 m (Austroads)
    .au-austroads-bitren-26 = B-linkki 26,00 m (Austroads)
    .au-austroads-bus-articulado = Nivellinja-auto 19,00 m (Austroads)
    .au-austroads-bus-rigido-largo = Pitkä jäykkärunkoinen linja-auto 14,50 m (Austroads)
    .au-austroads-camion-bus-rigido = Jäykkärunkoinen kuorma- tai linja-auto 12,50 m (Austroads)
    .au-austroads-semirremolque = Puoliperävaunuyhdistelmä 19,00 m (Austroads)
    .au-austroads-semirremolque-largo = Pitkä puoliperävaunuyhdistelmä 25,00 m (Austroads)
    .au-austroads-tren-tipo-1 = A-tupla (tyypin I maantiejuna) 36,20 m (Austroads)
    .au-austroads-tritren = B-tripla 35,40 m (Austroads)
    .au-austroads-vehiculo-servicio = Huoltoajoneuvo 8,80 m (Austroads)
    .br-dnit-bt7 = Seitsemänakselinen B-linkki BT7 19,80 m (DNIT)
    .br-dnit-bt9 = Yhdeksänakselinen B-linkki BT9 25,00 m (DNIT)
    .br-dnit-btl = Pitkä yhdeksänakselinen B-linkki BTL 30,00 m (DNIT)
    .br-dnit-ca = Puoliperävaunuyhdistelmä CA 18,60 m (DNIT)
    .br-dnit-cg = Puoliperävaunuyhdistelmä autonkuljetukseen CG 22,40 m (DNIT)
    .br-dnit-co = Tavanomainen kuorma- tai linja-auto CO 9,10 m (DNIT)
    .br-dnit-o = Pitkä kaupunkilinja-auto O 12,20 m (DNIT)
    .br-dnit-or = Kaukoliikenteen linja-auto OR 14,00 m (DNIT)
    .br-dnit-vp = Kevyt ajoneuvo VP 5,80 m (DNIT)
    .ca-ab-hgdg-automovil = Henkilöauto P 5,80 m (HGDG)
    .ca-ab-hgdg-automovil-casa-rodante = Henkilöauto ja matkailuperävaunu Pt 14,90 m (HGDG)
    .ca-ab-hgdg-bitren-wb23 = B-linkki WB-23 25,00 m (HGDG)
    .ca-ab-hgdg-bus-articulado = Nivellinja-auto A-BUS 18,40 m (HGDG)
    .ca-ab-hgdg-bus-interurbano = Kaukoliikenteen linja-auto I-BUS 12,20 m (HGDG)
    .ca-ab-hgdg-bus-urbano = Kaupunkilinja-auto BUS 12,10 m (HGDG)
    .ca-ab-hgdg-camion = Kaksiakselinen kuorma-auto SU9 9,10 m (HGDG)
    .ca-ab-hgdg-doble-wb28 = A-tupla Rocky Mountain WB-28 31,00 m (HGDG)
    .ca-ab-hgdg-doble-wb36 = A-tupla Turnpike WB-36 38,00 m (HGDG)
    .ca-ab-hgdg-semirremolque-wb12 = Puoliperävaunuyhdistelmä WB-12 15,20 m (HGDG)
    .ca-ab-hgdg-semirremolque-wb15 = Puoliperävaunuyhdistelmä WB-15 16,70 m (HGDG)
    .ca-ab-hgdg-semirremolque-wb17 = Puoliperävaunuyhdistelmä WB-17 19,50 m (HGDG)
    .ca-ab-hgdg-semirremolque-wb21 = Puoliperävaunuyhdistelmä WB-21 25,00 m (HGDG)
    .ca-ab-hgdg-tracto-maderero = Puutavaravetoauto, jeep-dolly ja tukkiperävaunu LOG 30,50 m (HGDG)
    .ca-ab-hgdg-triple-wb33 = A-tripla WB-33 35,00 m (HGDG)
    .ca-bc-camion-maderero = Puutavara-auto ja perävaunu LG3 21,78 m (BC MoTI)
    .ca-bc-doble-rmd31 = A-tupla Rocky Mountain RMD31 31,00 m (BC MoTI)
    .ca-bc-doble-rmd32 = A-tupla Rocky Mountain RMD32 32,00 m (BC MoTI)
    .ca-bc-doble-tpd41 = A-tupla Turnpike TPD41 40,97 m (BC MoTI)
    .ca-bc-semirremolque-wb15 = Puoliperävaunuyhdistelmä WB-15 19,55 m (BC MoTI)
    .ca-bc-semirremolque-wb24 = Puoliperävaunuyhdistelmä WB-24 34,70 m (BC MoTI)
    .ca-bc-tracto-maderero = Puutavaravetoauto, jeep-dolly ja tukkiperävaunu LG5 22,67 m (BC MoTI)
    .ca-on-mto-bus = Kaukoliikenteen linja-auto B-12 12,20 m (MTO)
    .ca-on-mto-doble-lcv = A-tupla Turnpike LCV 40,00 m (MTO)
    .ca-on-mto-semirremolque-wb15 = Puoliperävaunuyhdistelmä WB-15 16,80 m (MTO)
    .ca-on-mto-semirremolque-wb175 = Puoliperävaunuyhdistelmä WB-17,5 19,50 m (MTO)
    .ca-on-mto-semirremolque-wb205 = Puoliperävaunuyhdistelmä WB-20,5 22,30 m (MTO)
    .cn-jtg-d20-bus-articulado = Nivellinja-auto 18,00 m (JTG D20)
    .cn-jtg-d20-camion = Kuorma-auto 12,00 m (JTG D20)
    .cn-jtg-d20-turismo = Henkilöauto 6,00 m (JTG D20)
    .cz-metodika-automovil = Henkilöauto O1 4,74 m (Metodika 2015)
    .cz-metodika-bus-3-ejes = Kolmiakselinen linja-auto BUS15 14,95 m (Metodika 2015)
    .cz-metodika-camion = Kuorma-auto N2 10,10 m (Metodika 2015)
    .cz-metodika-semirremolque = Puoliperävaunuyhdistelmä NS 16,50 m (Metodika 2015)
    .dg2018-b2 = Kaksiakselinen linja-auto B2 13,20 m (DG-2018)
    .dg2018-b3-1 = Kolmiakselinen linja-auto B3-1 14,00 m (DG-2018)
    .dg2018-b4-1 = Neliakselinen linja-auto B4-1 15,00 m (DG-2018)
    .dg2018-ba-1 = Nivellinja-auto BA-1 18,30 m (DG-2018)
    .dg2018-c2r1 = Kuorma-auto ja perävaunu C2R1 23,00 m (DG-2018)
    .dg2018-t2s1 = Puoliperävaunuyhdistelmä T2S1 20,50 m (DG-2018)
    .dg2018-t3s2s1s2 = Vetoauto, puoliperävaunu ja perävaunu T3S2S1S2 23,00 m (DG-2018)
    .dg2018-t3s2s2 = B-linkki T3S2S2 23,00 m (DG-2018)
    .dg2018-t3s3 = Puoliperävaunuyhdistelmä T3S3 20,50 m (DG-2018)
    .dk-vr-automovil = Henkilöauto 4,80 m (Vejregler)
    .dk-vr-bus-12 = Linja-auto 12,00 m (Vejregler)
    .dk-vr-bus-13 = Kolmiakselinen linja-auto 13,70 m (Vejregler)
    .dk-vr-bus-15 = Kolmiakselinen linja-auto 15,00 m (Vejregler)
    .dk-vr-bus-biarticulado = Kaksinivelinen linja-auto 25,00 m (Vejregler)
    .dk-vr-camion = Kuorma-auto 12,00 m (Vejregler)
    .dk-vr-camion-recolector = Jäteauto 9,62 m (Vejregler)
    .dk-vr-camion-remolque = Kuorma-auto ja perävaunu 18,75 m (Vejregler)
    .dk-vr-casa-rodante = Matkailuauto 7,50 m (Vejregler)
    .dk-vr-semirremolque = Puoliperävaunuyhdistelmä 16,50 m (Vejregler)
    .dk-vr-tractor-barredor = Harjatraktori ja perävaunu 6,86 m (Vejregler)
    .dk-vr-transporte-especial = Erikoiskuljetuksen puoliperävaunuyhdistelmä 22,00 m (Vejregler)
    .dk-vr-tren-modular = B-linkki 25,18 m (Vejregler)
    .es31ic-autobus-articulado = Nivellinja-auto 18,75 m (3.1-IC)
    .es31ic-autobus-rigido = Kolmiakselinen jäykkärunkoinen linja-auto 15,00 m (3.1-IC)
    .es31ic-camion-ligero = Kevyt kuorma-auto 10,55 m (3.1-IC)
    .es31ic-furgon = Pakettiauto 6,35 m (3.1-IC)
    .es31ic-tren-de-carretera = Keskiakseliperävaunuyhdistelmä 18,75 m (3.1-IC)
    .es31ic-turismo = Henkilöauto 4,80 m (3.1-IC)
    .es31ic-vehiculo-articulado = Puoliperävaunuyhdistelmä 16,50 m (3.1-IC)
    .et-era-bus = Linja-auto DV3 12,10 m (ERA)
    .et-era-camion = Kuorma-auto DV2 11,00 m (ERA)
    .et-era-semirremolque = Puoliperävaunuyhdistelmä DV4 15,00 m (ERA)
    .et-era-utilitario = Maastoauto 4×4 DV1 5,80 m (ERA)
    .fi-vayla-automovil = Henkilöauto Ha 5,00 m (Väylävirasto)
    .fi-vayla-bus = Linja-auto La 13,50 m (Väylävirasto)
    .fi-vayla-camion = Kuorma-auto Ka 8,00 m (Väylävirasto)
    .fi-vayla-camion-remolque = Perävaunullinen kuorma-auto Kap 30,60 m (Väylävirasto)
    .fi-vayla-semirremolque-remolque = Perävaunullinen kuorma-auto Kapp+p 34,50 m (Väylävirasto)
    .fi-vayla-tren-modular = Moduulirekka Kam 25,25 m (Väylävirasto)
    .ficha-ambulancia-sprinter-419 = Mercedes-Benz Sprinter 419 CDI · ambulanssi L3H2 (Kansainvälinen)
    .ficha-automovil-toyota-auris = Toyota Auris T2 · 15 tuuman vanteet (Iso-Britannia)
    .ficha-automovil-toyota-aygo-x = Toyota Aygo X 1,0 · 17 tuuman vanteet (Iso-Britannia)
    .ficha-automovil-toyota-corolla-hatch-2023 = Toyota Corolla Hatchback 2023 · 16 tuuman vanteet (Iso-Britannia)
    .ficha-automovil-toyota-corolla-touring-2023 = Toyota Corolla Touring Sports 2023 · 16 tuuman vanteet (Iso-Britannia)
    .ficha-automovil-toyota-gt86-2017 = Toyota GT86 2017 · 17 tuuman vanteet (Eurooppa)
    .ficha-automovil-toyota-prius-2021 = Toyota Prius 2021 · 15 tuuman vanteet (Iso-Britannia)
    .ficha-automovil-toyota-yaris-2022 = Toyota Yaris Hybrid 2022 · 16 tuuman vanteet (Iso-Britannia)
    .ficha-barredora-schmidt-swingo-200 = Schmidt Swingo 200+ · 2 harjaa (Kansainvälinen)
    .ficha-bicicleta = Polkupyörä
    .ficha-bomberos-rosenbauer-l32a-xs = Rosenbauer L32A-XS · 32 m:n tikkaat, alusta MB Econic 2635 L 6×2/4 ENA (Kansainvälinen)
    .ficha-bomberos-unimog-u5023-varus = Mercedes-Benz Unimog U 5023 · Schlingmann VARUS TLF-W (arvioidut ylitykset)
    .ficha-bus-alexander-dennis-enviro200-108 = Alexander Dennis Enviro200 · 10,8 m (Iso-Britannia)
    .ficha-bus-alexander-dennis-enviro200-89 = Alexander Dennis Enviro200 · 8,9 m (Iso-Britannia)
    .ficha-bus-alexander-dennis-enviro400-115 = Alexander Dennis Enviro400 · kaksikerroksinen 11,5 m (Iso-Britannia)
    .ficha-bus-alexander-dennis-enviro400ev = Alexander Dennis Enviro400EV · kaksikerroksinen 11,1 m (Iso-Britannia)
    .ficha-bus-alexander-dennis-enviro400ev-londres = Alexander Dennis Enviro400EV · kaksikerroksinen 10,5 m, Lontoo (Iso-Britannia)
    .ficha-bus-bluebus-12 = Bluebus 12 m (Ranska)
    .ficha-bus-eletra-basico-piso-alto = Eletra e-Bus Básico Piso Alto (Brasilia)
    .ficha-bus-eletra-basico-piso-baixo = Eletra e-Bus Básico Piso Baixo (Brasilia)
    .ficha-bus-eletra-escolar = Eletra e-Bus Escolar (Brasilia)
    .ficha-bus-fuso-aero-star-mp38fkfw = Mitsubishi Fuso Aero Star · 2PG-MP38FKFW, akseliväli 4,995 m (Japani)
    .ficha-bus-fuso-aero-star-mp38fmfw = Mitsubishi Fuso Aero Star · 2PG-MP38FMFW, akseliväli 5,55 m (Japani)
    .ficha-bus-fuso-rosa-lwb-standard = Fuso Rosa LWB Standard · akseliväli 4,55 m (Australia)
    .ficha-bus-fuso-rosa-swb-22 = Fuso Rosa SWB Deluxe · 22 paikkaa (Australia)
    .ficha-bus-heuliez-gx-337-elec = Heuliez GX 337 ELEC (Ranska)
    .ficha-bus-heuliez-gx-437-elec = Heuliez GX 437 ELEC (Ranska)
    .ficha-bus-irizar-ie-bus-12 = Irizar ie bus 12 m (Kansainvälinen)
    .ficha-bus-irizar-ie-tram-12 = Irizar ie tram 12 m (Kansainvälinen)
    .ficha-bus-irizar-ie-tram-18 = Irizar ie tram 18 m (Kansainvälinen)
    .ficha-bus-isuzu-erga-ev-lv828l1 = Isuzu Erga EV · ZAC-LV828L1 (Japani)
    .ficha-bus-isuzu-erga-lv290n5 = Isuzu Erga · 2WG-LV290N5, akseliväli 5,3 m (Japani)
    .ficha-bus-isuzu-erga-lv290q5 = Isuzu Erga · 2WG-LV290Q5, akseliväli 6,0 m (Japani)
    .ficha-bus-isuzu-erga-mio-lr290j6 = Isuzu Erga Mio · 2WG-LR290J6 (Japani)
    .ficha-bus-iveco-urbanway-12-gnc = IVECO Urbanway 12 m CNG (Ranska)
    .ficha-bus-iveco-urbanway-18-gnc = IVECO Urbanway 18 m CNG (Ranska)
    .ficha-bus-marcopolo-paradiso-1800dd = Marcopolo Paradiso G8 1800 DD · kaksikerroksinen linja-auto 15 m 8×2 (Kansainvälinen)
    .ficha-bus-menarini-citymood-10 = Menarini Citymood 10 (Italia)
    .ficha-bus-menarini-citymood-12 = Menarini Citymood 12 (Italia)
    .ficha-bus-menarini-citymood-12e = Menarini Citymood 12e (Italia)
    .ficha-bus-menarini-citymood-18 = Menarini Citymood 18 (Kansainvälinen)
    .ficha-bus-mercedes-benz-citaro-k = Mercedes-Benz Citaro K (Iso-Britannia)
    .ficha-bus-mercedes-benz-ecitaro = Mercedes-Benz eCitaro (Kansainvälinen)
    .ficha-bus-mercedes-benz-ecitaro-g = Mercedes-Benz eCitaro G (Kansainvälinen)
    .ficha-bus-toyota-sora-yv828la = Toyota SORA · ZBC-YV828LA (Japani)
    .ficha-bus-volvo-7900-electric-articulated-18 = Volvo 7900 Electric Articulated · 18,0 m (Kansainvälinen)
    .ficha-bus-volvo-access-euro-6 = Volvo Access Euro 6 (Meksiko)
    .ficha-bus-volvo-procity-euro-6 = Volvo Procity Euro 6 (Meksiko)
    .ficha-bus-wrightbus-new-routemaster = Wrightbus New Routemaster · kaksikerroksinen 11,2 m, Lontoo (Iso-Britannia)
    .ficha-bus-wrightbus-streetdeck-106 = Wrightbus StreetDeck Ultroliner · kaksikerroksinen 10,6 m, Lontoo (Iso-Britannia)
    .ficha-camabaja-tracto-fontaine-55t = Kenworth T880 6×4 + kolmiakselinen matalalattiaperävaunu Fontaine Magnitude 55H (USA)
    .ficha-camion-hino-300-616-tolva-2525 = Hino 300 616, lyhyt kippilava · akseliväli 2,525 m (Australia)
    .ficha-camion-hino-300-717-tolva = Hino 300 717, leveä kippilava · akseliväli 3,43 m (Australia)
    .ficha-camion-mixer-arocs-3236 = Mercedes-Benz Arocs 3236 B 8×4/4 · betonisekoitin Liebherr HTM 905 (Kansainvälinen)
    .ficha-camion-recolector-econic-faun = Mercedes-Benz Econic 2630 L 6×2/4 ENA · jäteauto FAUN Variopress 22 m³ (Saksa)
    .ficha-cargador-cat-950gc = Caterpillar 950 GC · runko-ohjattu pyöräkuormaaja (Kansainvälinen)
    .ficha-dumper-cat-745 = Caterpillar 745 · runko-ohjattu dumpperi 6×6 (Kansainvälinen)
    .ficha-excavadora-cat-320 = Caterpillar 320 · hydraulinen telakaivukone (Kansainvälinen)
    .ficha-furgon-iveco-daily-42s-3520-2026 = IVECO Daily 42S Van 2026 · akseliväli 3,52 m (Australia)
    .ficha-furgon-iveco-daily-42s-4100-2026 = IVECO Daily 42S Van 2026 · akseliväli 4,10 m (Australia)
    .ficha-grua-tadano-gr-500exl = Tadano GR-500EXL · puomi sisään vedettynä (Kansainvälinen)
    .ficha-horquilla-linde-h25d = Linde H25 D · sarja 1202 (Kansainvälinen)
    .ficha-manipulador-manitou-mt-625-h = Manitou MT 625 H · kurottaja (Kansainvälinen)
    .ficha-minero-cat-777-05 = Cat 777 (05) · Dual Slope -lava (Australia)
    .ficha-minero-cat-798-ac = Cat 798 AC · vakiomalli, kivisuojat (Indonesia)
    .ficha-minero-epiroc-st14 = Epiroc Scooptram ST14 · maanalainen lastauskone LHD (Kansainvälinen)
    .ficha-minicargador-bobcat-s650 = Bobcat S650 · liukuohjattu kuormaaja (Kansainvälinen)
    .ficha-moto-honda-crf250l = Honda CRF250L · JBK-MD38 (Japani)
    .ficha-moto-honda-pcx160 = Honda PCX160 · 8BK-KF47 (Japani)
    .ficha-moto-yamaha-mt03 = Yamaha New MT-03 (Chile)
    .ficha-motoniveladora-cat-140 = Caterpillar 140 · tiehöylä (Kansainvälinen)
    .ficha-pickup-ford-f150-xl-2024 = Ford F-150 XL Regular Cab 2024 · 6,5 jalan lava (Yhdysvallat)
    .ficha-pickup-toyota-hilux-hl3 = Toyota Hilux HL3 4×4, kaksoisohjaamo · 15 tuuman vanteet (Iso-Britannia)
    .ficha-portuario-kalmar-drg450 = Kalmar DRG450-60S5 · konttikurottaja ja 40 jalan ISO-kontti (Kansainvälinen)
    .ficha-retroexcavadora-case-580n-s2 = CASE 580N Series 2 · 4×4 (Latinalainen Amerikka)
    .ficha-retroexcavadora-deere-310sl = John Deere 310SL · MFWD (Kansainvälinen)
    .ficha-rodillo-dynapac-cc1400-vi = Dynapac CC1400 VI · tandemjyrä (Kansainvälinen)
    .ficha-sedan-toyota-camry-2002 = Toyota Camry 2,4 VVT-i · vuosimalli 2002 (Iso-Britannia)
    .ficha-suv-toyota-chr-2024 = Toyota C-HR 1,8 Hybrid 2024 · 17 tuuman vanteet (Iso-Britannia)
    .ficha-suv-toyota-highlander-2021 = Toyota Highlander Hybrid 2021 · 20 tuuman vanteet (Iso-Britannia)
    .ficha-suv-toyota-land-cruiser-48v-2026 = Toyota Land Cruiser 48V Invincible 2026 (Iso-Britannia)
    .ficha-suv-toyota-rav4-hybrid = Toyota RAV4 Hybrid · 17 tuuman vanteet (Iso-Britannia)
    .ficha-tracto-hino-ss-2848 = Hino 700 SS 2848 6×4 · akseliväli 3,988 m (Australia)
    .ficha-triciclo-honda-gyro-canopy = Honda Gyro Canopy · 2BH-TA03 (Japani)
    .gh-rdg-automovil = Henkilöauto S-5 4,70 m (RDG)
    .gh-rdg-bus-12 = Linja-auto L-12 12,10 m (RDG)
    .gh-rdg-camion-12 = Kuorma-auto L-12 12,10 m (RDG)
    .gh-rdg-camion-9 = Kuorma-auto L-9 9,10 m (RDG)
    .gh-rdg-furgon = Pakettiauto M-6 6,00 m (RDG)
    .gh-rdg-semirremolque-17 = Puoliperävaunuyhdistelmä T-17 16,50 m (RDG)
    .gh-rdg-semirremolque-21 = Puoliperävaunuyhdistelmä T-21 21,00 m (RDG)
    .hk-tpdm-automovil = Henkilöauto 4,57 m (TPDM)
    .hk-tpdm-automovil-grande = Suuri henkilöauto 5,49 m (TPDM)
    .hk-tpdm-bomberos = Palokunnan nostolava-auto 11,80 m (TPDM)
    .hk-tpdm-bus-12 = Kaksikerroksinen linja-auto 12,00 m (TPDM)
    .hk-tpdm-bus-fleetline = Kaksikerroksinen linja-auto 10,01 m (TPDM)
    .hk-tpdm-bus-ligero = Pienoislinja-auto 6,99 m (TPDM)
    .hk-tpdm-bus-metro = Kaksikerroksinen linja-auto 11,45 m (TPDM)
    .hk-tpdm-bus-turismo-austin = Turistilinja-auto 9,15 m (TPDM)
    .hk-tpdm-bus-turismo-bedford = Turistilinja-auto 9,09 m (TPDM)
    .hk-tpdm-camion-reparto = Jakeluauto 7,63 m (TPDM)
    .hk-tpdm-contenedor = Konttipuoliperävaunuyhdistelmä 16,00 m (TPDM)
    .hn-soptravi-automovil = Henkilöauto Ap 5,80 m (SOPTRAVI)
    .hn-soptravi-bus = Linja-auto B 9,10 m (SOPTRAVI)
    .hn-soptravi-semirremolque-t2-s2 = Puoliperävaunuyhdistelmä T2-S2 16,00 m (SOPTRAVI)
    .hn-soptravi-semirremolque-t3-s2 = Puoliperävaunuyhdistelmä T3-S2 17,90 m (SOPTRAVI)
    .hr-hc-camion-remolque = Kuorma-auto ja perävaunu 18,75 m (HC)
    .hr-hc-camion-remolque-ejes-centrales = Keskiakseliperävaunuyhdistelmä 18,75 m (HC)
    .hr-hc-semirremolque = Puoliperävaunuyhdistelmä 16,50 m (HC)
    .id-pdgj-automovil = Henkilöauto 4,19 m (PDGJ)
    .id-pdgj-bomberos-2-ejes = Paloauto 7,73 m (PDGJ)
    .id-pdgj-bomberos-3-ejes = Paloauto 9,93 m (PDGJ)
    .id-pdgj-bus-12 = Linja-auto 12,10 m (PDGJ)
    .id-pdgj-bus-7 = Linja-auto 7,26 m (PDGJ)
    .id-pdgj-bus-8 = Linja-auto 7,68 m (PDGJ)
    .id-pdgj-bus-urbano-12 = Kaupunkilinja-auto 11,95 m (PDGJ)
    .id-pdgj-bus-urbano-7 = Kaupunkilinja-auto 7,30 m (PDGJ)
    .id-pdgj-camion-12 = Kaksiakselinen kuorma-auto 11,95 m (PDGJ)
    .id-pdgj-camion-3-ejes = Kolmiakselinen kuorma-auto 11,95 m (PDGJ)
    .id-pdgj-camion-8 = Kaksiakselinen kuorma-auto 7,60 m (PDGJ)
    .id-pdgj-camion-9 = Kaksiakselinen kuorma-auto 8,85 m (PDGJ)
    .id-pdgj-minibus-5 = Pienoislinja-auto 5,38 m (PDGJ)
    .id-pdgj-minibus-6 = Pienoislinja-auto 6,17 m (PDGJ)
    .id-pdgj-semirremolque-4-ejes = Neliakselinen puoliperävaunuyhdistelmä 16,20 m (PDGJ)
    .id-pdgj-semirremolque-6-ejes = Kuusiakselinen puoliperävaunuyhdistelmä 16,40 m (PDGJ)
    .ie-dngeo-automovil = Henkilöauto 4,22 m (DN-GEO-03060)
    .ie-dngeo-bus = Linja-auto 12,00 m (DN-GEO-03060)
    .ie-dngeo-bus-articulado = Nivellinja-auto 17,87 m (DN-GEO-03060)
    .ie-dngeo-camion = Kuorma-auto 11,00 m (DN-GEO-03060)
    .ie-dngeo-camion-remolque = Kuorma-auto ja perävaunu 18,75 m (DN-GEO-03060)
    .ie-dngeo-semirremolque = Puoliperävaunuyhdistelmä 16,48 m (DN-GEO-03060)
    .il-hanchayot-automovil = Henkilöauto P 5,00 m (Hanchayot)
    .il-hanchayot-bus = Kaupunkilinja-auto BUS 12,00 m (Hanchayot)
    .il-hanchayot-bus-articulado = Nivellinja-auto A-BUS 17,95 m (Hanchayot)
    .il-hanchayot-bus-articulado-largo = Nivellinja-auto BRT 18,75 m (Hanchayot)
    .il-hanchayot-camion = Kuorma-auto SU 9,00 m (Hanchayot)
    .il-hanchayot-camion-remolque = Kuorma-auto ja perävaunu WB-15 18,75 m (Hanchayot)
    .il-hanchayot-semirremolque-wb12 = Puoliperävaunuyhdistelmä WB-12 14,10 m (Hanchayot)
    .il-hanchayot-semirremolque-wb15 = Puoliperävaunuyhdistelmä WB-15 17,60 m (Hanchayot)
    .il-hanchayot-vehiculo-servicio = Huoltoajoneuvo SV 9,50 m (Hanchayot)
    .is-vhr-automovil = Henkilöauto 4,80 m (Veghönnunarreglur)
    .is-vhr-bus-3-ejes = Kolmiakselinen linja-auto 15,00 m (Veghönnunarreglur)
    .is-vhr-bus-articulado = Nivellinja-auto 18,00 m (Veghönnunarreglur)
    .is-vhr-camion = Kuorma-auto 12,00 m (Veghönnunarreglur)
    .is-vhr-camion-pequeno = Pieni kuorma-auto 8,00 m (Veghönnunarreglur)
    .is-vhr-camion-remolque-22 = Kuorma-auto ja perävaunu 22,00 m (Veghönnunarreglur)
    .is-vhr-camion-remolque-25 = Kuorma-auto ja perävaunu 25,25 m (Veghönnunarreglur)
    .is-vhr-semirremolque-16 = Puoliperävaunuyhdistelmä 16,50 m (Veghönnunarreglur)
    .is-vhr-semirremolque-18 = Puoliperävaunuyhdistelmä 18,75 m (Veghönnunarreglur)
    .jp-kozorei-camion = Kuorma-auto 12,00 m (Kozorei)
    .jp-kozorei-semirremolque = Puoliperävaunuyhdistelmä 16,50 m (Kozorei)
    .jp-kozorei-turismo = Henkilöauto 4,70 m (Kozorei)
    .jp-kozorei-vehiculo-pequeno = Pieni ajoneuvo 6,00 m (Kozorei)
    .ke-rdm-bus = Linja-auto DV2 12,30 m (RDM 1.3)
    .ke-rdm-bus-articulado = Nivellinja-auto DV3 18,30 m (RDM 1.3)
    .ke-rdm-camion = Kuorma-auto DV4 11,00 m (RDM 1.3)
    .ke-rdm-camion-remolque = Kuorma-auto ja perävaunu DV7 22,00 m (RDM 1.3)
    .ke-rdm-interlink = B-linkki DV8 22,00 m (RDM 1.3)
    .ke-rdm-semirremolque-15 = Puoliperävaunuyhdistelmä DV5 15,00 m (RDM 1.3)
    .ke-rdm-semirremolque-18 = Puoliperävaunuyhdistelmä DV6 18,50 m (RDM 1.3)
    .ke-rdm-semirremolque-22 = Puoliperävaunuyhdistelmä DV9 22,00 m (RDM 1.3)
    .ke-rdm-utilitario = Maastoauto 4×4 DV1 5,80 m (RDM 1.3)
    .kr-gujo-camion = Kolmiakselinen kuorma-auto 13,00 m (Gujo Gyuchik)
    .kr-gujo-semirremolque = Neliakselinen puoliperävaunuyhdistelmä 16,70 m (Gujo Gyuchik)
    .kr-gujo-turismo = Henkilöauto 4,70 m (Gujo Gyuchik)
    .kr-gujo-vehiculo-pequeno = Pieni ajoneuvo 6,00 m (Gujo Gyuchik)
    .la-rdm-bus-3-ejes = Kolmiakselinen linja-auto B12 12,20 m (RDM Laos)
    .la-rdm-camion = Kuorma- tai linja-auto SU 9,10 m (RDM Laos)
    .la-rdm-semirremolque-wb12 = Puoliperävaunuyhdistelmä WB12 15,20 m (RDM Laos)
    .la-rdm-semirremolque-wb15 = Puoliperävaunuyhdistelmä WB15 16,70 m (RDM Laos)
    .lr-mpw-bus = Linja-auto 12,20 m (MPW)
    .lr-mpw-camion = Kuorma-auto 11,00 m (MPW)
    .lt-r3601-automovil = Henkilöauto 4,70 m (R 36-01)
    .lt-r3601-bus-2-pisos = Kaksikerroksinen linja-auto 12,00 m (R 36-01)
    .lt-r3601-bus-articulado = Nivellinja-auto 17,40 m (R 36-01)
    .lt-r3601-bus-turismo = Turistilinja-auto 12,00 m (R 36-01)
    .lt-r3601-bus-urbano = Kaupunkilinja-auto 11,48 m (R 36-01)
    .lt-r3601-camion-3-ejes = Kolmiakselinen kuorma-auto 9,50 m (R 36-01)
    .lt-r3601-camion-remolque = Kuorma-auto ja perävaunu 18,00 m (R 36-01)
    .lt-r3601-furgon = Pakettiauto 6,00 m (R 36-01)
    .lt-r3601-recolector-2-ejes = Kaksiakselinen jäteauto 7,64 m (R 36-01)
    .lt-r3601-recolector-3-ejes = Kolmiakselinen jäteauto 9,45 m (R 36-01)
    .lt-r3601-semirremolque = Puoliperävaunuyhdistelmä 15,39 m (R 36-01)
    .lv-lvc-automovil = Henkilöauto 4,88 m (LVC)
    .lv-lvc-bus-12 = Kaksiakselinen linja-auto 12,00 m (LVC)
    .lv-lvc-bus-13 = Kolmiakselinen linja-auto 13,70 m (LVC)
    .lv-lvc-bus-15 = Kolmiakselinen linja-auto 14,95 m (LVC)
    .lv-lvc-bus-articulado = Nivellinja-auto 18,00 m (LVC)
    .lv-lvc-camion-2-ejes = Kaksiakselinen kuorma-auto 9,22 m (LVC)
    .lv-lvc-camion-3-ejes = Kolmiakselinen kuorma-auto 9,70 m (LVC)
    .lv-lvc-camion-recolector = Jäteauto 9,90 m (LVC)
    .lv-lvc-camion-remolque = Kuorma-auto ja perävaunu 18,75 m (LVC)
    .lv-lvc-furgon = Pakettiauto 6,84 m (LVC)
    .lv-lvc-semirremolque = Puoliperävaunuyhdistelmä 16,50 m (LVC)
    .mercedes-benz-o500u = Mercedes-Benz O 500 U
    .mw-lvrm-automovil = Henkilöauto DV1 5,00 m (LVRM)
    .mw-lvrm-bus = Linja-auto DV4 12,30 m (LVRM)
    .mw-lvrm-camion = Kuorma-auto DV3 9,10 m (LVRM)
    .mx-sct-c = Kolmiakselinen kuorma-auto C 12,50 m (SCT)
    .mx-sct-de-1890 = Puoliperävaunuyhdistelmä DE-1890 20,88 m (SCT)
    .mx-sct-de-1980 = Puoliperävaunuyhdistelmä DE-1980 22,41 m (SCT)
    .mx-sct-de-2545 = Vetoauto, puoliperävaunu ja perävaunu DE-2545 27,40 m (SCT)
    .mx-sct-de-2970 = Vetoauto, puoliperävaunu ja perävaunu DE-2970 31,66 m (SCT)
    .mz-ane-bus = Linja-auto DV3 12,10 m (ANE)
    .mz-ane-camion = Kuorma-auto DV2 11,00 m (ANE)
    .mz-ane-semirremolque = Puoliperävaunuyhdistelmä DV4 15,00 m (ANE)
    .mz-ane-utilitario = Maastoauto 4×4 DV1 5,80 m (ANE)
    .ng-fmw-automovil = Henkilöauto 4,80 m (FMW)
    .ng-fmw-bus = Linja-auto 12,30 m (FMW)
    .ng-fmw-camion = Kuorma-auto 9,10 m (FMW)
    .ng-fmw-semirremolque = Puoliperävaunuyhdistelmä WB-15 17,00 m (FMW)
    .nl-crow-ambulancia = Ambulanssi 6,27 m (CROW)
    .nl-crow-automovil = Henkilöauto 4,88 m (CROW)
    .nl-crow-automovil-bote = Henkilöauto ja veneenkuljetusperävaunu 12,88 m (CROW)
    .nl-crow-automovil-caballos = Henkilöauto ja hevosperävaunu 8,38 m (CROW)
    .nl-crow-automovil-remolque = Henkilöauto ja umpiperävaunu 10,88 m (CROW)
    .nl-crow-bomberos = Paloauto 12,00 m (CROW)
    .nl-crow-bus-2-ejes = Kaksiakselinen linja-auto 12,02 m (CROW)
    .nl-crow-bus-3-ejes = Kolmiakselinen linja-auto 15,00 m (CROW)
    .nl-crow-bus-articulado = Nivellinja-auto 18,75 m (CROW)
    .nl-crow-camion = Kuorma-auto 12,00 m (CROW)
    .nl-crow-camion-remolque = Kuorma-auto ja perävaunu 19,25 m (CROW)
    .nl-crow-camion-rescate = Hinausauto 12,00 m (CROW)
    .nl-crow-casa-rodante = Matkailuauto 10,00 m (CROW)
    .nl-crow-cosechadora = Leikkuupuimuri 12,00 m (CROW)
    .nl-crow-scooter-movilidad = Sähkömopo 1,32 m (CROW)
    .nl-crow-semirremolque = Puoliperävaunuyhdistelmä 16,50 m (CROW)
    .nl-crow-tractor-agricola = Traktori ja perävaunu 18,00 m (CROW)
    .no-n100-automovil = Henkilöauto 4,80 m (N100)
    .no-n100-bus-3-ejes = Kolmiakselinen linja-auto 15,00 m (N100)
    .no-n100-camion = Kuorma-auto 12,00 m (N100)
    .no-n100-camion-pequeno = Pieni kuorma-auto 8,00 m (N100)
    .no-n100-camion-remolque = Kuorma-auto ja perävaunu 22,00 m (N100)
    .no-n100-tren-modular = B-linkki 25,25 m (N100)
    .nz-rts18-bus-turismo = Turistilinja-auto 12,60 m (RTS 18)
    .nz-rts18-camion-grande = Suuri jäykkärunkoinen kuorma-auto 11,50 m (RTS 18)
    .nz-rts18-camion-mediano = Keskikokoinen jäykkärunkoinen kuorma-auto 8,00 m (RTS 18)
    .nz-rts18-semirremolque = Puoliperävaunuyhdistelmä 17,90 m (RTS 18)
    .pl-wrd31-automovil = Henkilöauto 5,10 m (WR-D-31-1)
    .pl-wrd31-bus-2-ejes = Kaksiakselinen linja-auto 13,50 m (WR-D-31-1)
    .pl-wrd31-bus-3-ejes = Kolmiakselinen linja-auto 15,00 m (WR-D-31-1)
    .pl-wrd31-bus-articulado = Nivellinja-auto 18,75 m (WR-D-31-1)
    .pl-wrd31-camion = Kuorma-auto 12,00 m (WR-D-31-1)
    .pl-wrd31-camion-municipal = Jäteauto 9,90 m (WR-D-31-1)
    .pl-wrd31-camion-remolque = Kuorma-auto ja perävaunu 18,75 m (WR-D-31-1)
    .pl-wrd31-semirremolque = Puoliperävaunuyhdistelmä 16,50 m (WR-D-31-1)
    .pl-wrd31-tractor-agricola = Traktori ja kaksi perävaunua 22,00 m (WR-D-31-1)
    .redevu-auto-468 = Henkilöauto 4,68 m (REDEVU)
    .redevu-auto-579 = Henkilöauto 5,79 m (REDEVU)
    .redevu-bus-articulado-clase-c = C-luokan nivellinja-auto 18,29 m (REDEVU)
    .redevu-bus-clase-a = A-luokan linja-auto 10,91 m (REDEVU)
    .redevu-bus-clase-b = B-luokan linja-auto 13,72 m, takateli (REDEVU)
    .redevu-bus-interurbano = Kaukoliikenteen linja-auto 12,20 m (REDEVU)
    .redevu-camion-2-ejes = Kaksiakselinen kuorma-auto 9,15 m (REDEVU)
    .redevu-tracto-semirremolque = Puoliperävaunuyhdistelmä 16,70 m (REDEVU)
    .se-vgu-automovil = Henkilöauto 4,90 m (VGU)
    .se-vgu-automovil-casa-rodante = Henkilöauto ja matkailuperävaunu 13,30 m (VGU)
    .se-vgu-bomberos-escala = Palokunnan tikasauto 14,30 m (VGU)
    .se-vgu-bus-3-ejes = Kolmiakselinen linja-auto 15,00 m (VGU)
    .se-vgu-bus-3-ejes-direccional = Kolmiakselinen linja-auto, ohjaava taka-akseli 15,00 m (VGU)
    .se-vgu-bus-articulado = Nivellinja-auto 18,00 m (VGU)
    .se-vgu-bus-largo = Pitkä linja-auto 13,00 m (VGU)
    .se-vgu-bus-urbano = Kaupunkilinja-auto 12,00 m (VGU)
    .se-vgu-cama-baja = Vetoauto ja matalalattiaperävaunu 19,00 m (VGU)
    .se-vgu-camion-cisterna = Säiliö- tai jäteauto 9,40 m (VGU)
    .se-vgu-camion-forestal = Puutavara-auto ja perävaunu 24,00 m (VGU)
    .se-vgu-camion-pesado = Raskas kuorma-auto 12,00 m (VGU)
    .se-vgu-minibus = Pienoislinja-auto 7,00 m (VGU)
    .se-vgu-quitanieves = Aura-auto 10,95 m (VGU)
    .se-vgu-semirremolque = Puoliperävaunuyhdistelmä 16,00 m (VGU)
    .se-vgu-tractor-agricola = Traktori ja perävaunu 13,30 m (VGU)
    .se-vgu-tren-modular-25 = Moduuliyhdistelmä 25,25 m (VGU)
    .se-vgu-tren-modular-34 = AB-tupla 34,50 m (VGU)
    .sk-ssc-automovil = Henkilöauto M1 4,57 m (SSC)
    .sk-ssc-bus = Linja-auto M3 11,79 m (SSC)
    .sk-ssc-bus-articulado = Nivellinja-auto M3 18,75 m (SSC)
    .sk-ssc-camion-2-ejes = Kuorma-auto N2 8,68 m (SSC)
    .sk-ssc-camion-3-ejes = Kuorma-auto N3 9,80 m (SSC)
    .sk-ssc-camion-remolque = Kuorma-auto ja perävaunu N3 18,75 m (SSC)
    .sk-ssc-furgon = Pakettiauto N1 5,51 m (SSC)
    .sk-ssc-semirremolque = Puoliperävaunuyhdistelmä 16,50 m (SSC)
    .sl-slra-bus = Linja-auto 12,10 m (SLRA)
    .sl-slra-camion = Kuorma-auto 11,00 m (SLRA)
    .sl-slra-semirremolque = Puoliperävaunuyhdistelmä 15,20 m (SLRA)
    .ss-mrb-bus = Linja-auto DV3 12,10 m (MRB)
    .ss-mrb-camion = Kuorma-auto DV2 11,00 m (MRB)
    .ss-mrb-semirremolque = Puoliperävaunuyhdistelmä DV4 15,20 m (MRB)
    .ss-mrb-utilitario = Maastoauto 4×4 DV1 5,80 m (MRB)
    .tw-motc-automovil = Henkilöauto 5,50 m (MOTC)
    .tw-motc-bus = Linja-auto 12,20 m (MOTC)
    .tw-motc-camion = Kuorma-auto 9,00 m (MOTC)
    .tw-motc-doble-semirremolque-wb18 = A-tupla WB18 20,00 m (MOTC)
    .tw-motc-semirremolque-wb12 = Puoliperävaunuyhdistelmä WB12 15,00 m (MOTC)
    .tw-motc-semirremolque-wb15 = Puoliperävaunuyhdistelmä WB15 16,50 m (MOTC)
    .tz-rgdm-automovil = Henkilöauto 4,80 m (RGDM)
    .tz-rgdm-bus = Linja-auto 12,30 m (RGDM)
    .tz-rgdm-camion = Kuorma-auto 9,10 m (RGDM)
    .tz-rgdm-camion-remolque = Kuorma-auto ja perävaunu 19,20 m (RGDM)
    .tz-rgdm-semirremolque = Puoliperävaunuyhdistelmä WB-15 17,40 m (RGDM)
    .ua-hbn-automovil = Henkilöauto 5,79 m (HBN V.2.3-555)
    .ua-hbn-bus-2-ejes = Kaksiakselinen linja-auto 13,00 m (HBN V.2.3-555)
    .ua-hbn-bus-3-ejes = Kolmiakselinen linja-auto 14,50 m (HBN V.2.3-555)
    .ua-hbn-camion = Kuorma-auto 9,15 m (HBN V.2.3-555)
    .ua-hbn-camion-remolque-22 = Kuorma-auto ja perävaunu 22,00 m (HBN V.2.3-555)
    .ua-hbn-camion-remolque-25 = Kuorma-auto ja perävaunu 25,25 m (HBN V.2.3-555)
    .ug-urdm-automovil = Henkilöauto 4,80 m (URDM)
    .ug-urdm-bus = Linja-auto DV-3 12,10 m (URDM)
    .ug-urdm-camion = Kuorma-auto DV-2 9,10 m (URDM)
    .ug-urdm-semirremolque-17 = Puoliperävaunuyhdistelmä DV-4 16,70 m (URDM)
    .ug-urdm-semirremolque-21 = Puoliperävaunuyhdistelmä DV-5 21,00 m (URDM)
    .ug-urdm-utilitario = Maastoauto 4×4 DV-1 5,80 m (URDM)
    .us-ca-hdm-bus-12 = Linja-auto 12,19 m (HDM)
    .us-ca-hdm-bus-14 = Linja-auto tai matkailuauto 13,72 m (HDM)
    .us-ca-hdm-bus-articulado = Nivellinja-auto 18,29 m (HDM)
    .us-ca-hdm-semirremolque-legal = Puoliperävaunuyhdistelmä CA Legal 19,81 m (HDM)
    .us-ca-hdm-semirremolque-staa = Puoliperävaunuyhdistelmä STAA 21,95 m (HDM)
    .yutong-e12 = Yutong E12 (ZK6128BEVG)
    .yutong-e9 = Yutong E9 (ZK6890BEVG)
    .za-redbook-automovil = Henkilöauto 4,80 m (Red Book 2000)
    .za-redbook-bus = Linja-auto 12,30 m (Red Book 2000)
    .za-redbook-camion = Kuorma-auto 9,10 m (Red Book 2000)
    .za-redbook-camion-remolque = Kuorma-auto ja perävaunu 19,20 m (Red Book 2000)
    .za-redbook-semirremolque = Puoliperävaunuyhdistelmä WB-15 17,00 m (Red Book 2000)
    .zm-rda-automovil = Henkilöauto DV1 5,00 m (RDA)
    .zm-rda-bus = Linja-auto DV4 12,30 m (RDA)
    .zm-rda-camion-11 = Kuorma-auto DV3 11,00 m (RDA)
    .zm-rda-camion-9 = Kuorma-auto SU 9,10 m (RDA)
    .zm-rda-utilitario = Maastoauto 4×4 DV2 5,80 m (RDA)

## Ajoneuvotiedostojen markkina-alueet espanjankielisen nimen mukaan, pienin
## kirjaimin, ilman aksentteja ja väliviivoin (”Reino Unido” on reino-unido)

market =
    .alemania = Saksa
    .australia = Australia
    .austria = Itävalta
    .brasil = Brasilia
    .chile = Chile
    .ee-uu = USA
    .estados-unidos = Yhdysvallat
    .europa = Eurooppa
    .francia = Ranska
    .indonesia = Indonesia
    .internacional = Kansainvälinen
    .internacional-catalogo-en-espanol = Kansainvälinen (espanjankielinen luettelo)
    .italia = Italia
    .japon = Japani
    .latinoamerica = Latinalainen Amerikka
    .mexico = Meksiko
    .norteamerica = Pohjois-Amerikka
    .reino-unido = Iso-Britannia

## Ajoneuvon näkymät kirjastossa

preview =
    .title-side = Mitoitettu kuva sivulta
    .title-plan = Mitoitettu kuva ylhäältä
    .title-3d = Kolmiulotteinen kuva
    .side-length = Kokonaispituus: { $value } m
    .plan-length = Kokonaispituus { $value } m
    .plan-width = Leveys { $value } m
    .hitch-to-axle = Kytkentäkohdasta akseliin: { $value } m

## Takapyöräohjaus kirjastossa: teli ja nelipyöräohjaus, jossa takapyörät
## kääntyvät vastakkaiseen suuntaan kuin etupyörät

rear-steering =
    .steering = Ohjaus
    .front-only = Vain etupyörät
    .counter-phase = Nelipyöräohjaus (eri suuntiin)
    .bogie-angle = Telin ohjaus · yksikkö { $unit } (°; + vasemmalle)
    .choose-mode = Valitse kelvollinen ohjaustapa.
    .bogie-degrees = Anna telin kulma asteina.
    .bad-setting = Virheellinen ohjausasetus ”{ $token }”.
    .no-such-unit = Ajoneuvossa ei ole yksikköä { $unit }.
    .no-bogie = Yksikössä { $unit } ei ole ohjaavaa teliä.
    .bogie-error = Yksikön { $unit } teli: { $error }.

## STLN STEERING ja lukuja kysyvien valintaikkunoiden yhteiset tekstit. Kukin
## $what aloittaa lauseen genetiivissä: ”Kääntösäteen”, ”Suurimman nopeuden”.

steering =
    .title = Ohjaus
    .prompt = Täytä valintaikkuna ”Ohjaus”:
    .radius = Kääntösäde (m):
    .not-saved = Ei tallennettu: { $error }
    .the-radius = Kääntösäteen
    .the-speed = Nopeuden
    .the-lock-to-lock = Ohjausajan ääriasennosta toiseen
    .not-a-number = { $what } on oltava luku.
    .not-positive = { $what } on oltava suurempi kuin nolla.
    .below-minimum = Kääntösäde ({ $radius } m) alittaa vähimmäisarvon ({ $minimum } m).
    .superelevation-not-a-number = Sivukaltevuuden on oltava luku (tai tyhjä).
    .superelevation-range = Sivukaltevuuden ({ $value } %) on oltava vähintään { $low } ja enintään { $high } %.
    .friction-not-a-number = Sivukitkakertoimen on oltava luku (tai tyhjä).
    .friction-range = Sivukitkakertoimen ({ $value }) on oltava välillä { $low }–{ $high }.
    .no-curve = Sivukaltevuuden ({ $superelevation } %) ja sivukitkan ({ $friction }) summa on enintään nolla.

## STLN SIMULATE

simulate =
    .title = Simuloi
    .submit = Simuloi
    .prompt = Täytä valintaikkuna ”Simuloi”:
    .not-simulated = Ei simuloitu: { $error }
    .speed = Nopeus (km/h):
    .lock-to-lock = Ohjausaika ääriasennosta toiseen (s):
    .lock-to-lock-basis = Lähde:
    .lock-to-lock-standard = Standardi: { $seconds } s
    .lock-to-lock-vehicle = Ajoneuvo: { $seconds } s
    .lock-to-lock-other = Muu
    .superelevation = Sivukaltevuus (%):
    .side-friction = Sivukitkakerroin:
    .table-friction = { $friction } ({ $standard }, { $speed } km/h)
    .table-friction-from = { $friction } ({ $standard }, alkaen { $speed } km/h)
    .miss-tolerance = Sallittu poikkeama pisteestä (m):
    .miss-tolerance-not-a-number = Sallitun poikkeaman on oltava luku.
    .miss-tolerance-range = Sallitun poikkeaman ({ $value } m) on oltava välillä { $low }–{ $high } m.

## STLN PROFILE: valintaikkuna ja sen piirtämä kuvaaja

profile =
    .title = Nopeusprofiili
    .prompt = Täytä valintaikkuna ”Nopeusprofiili”:
    .graph-point = Kuvaajan sijainti:
    .pick-an-entity = Valitse Steerlinen ajouran objekti.
    .reverse = Peruutusajolle ei ole nopeusprofiilia.
    .not-drawn = Ei piirretty: { $error }
    .max-speed = Suurin nopeus (km/h):
    .start-speed = Alkunopeus (km/h):
    .acceleration = Kiihtyvyys (m/s²):
    .deceleration = Hidastuvuus (m/s²):
    .marks-every = Merkkien väli (m):
    .the-max-speed = Suurimman nopeuden
    .the-start-speed = Alkunopeuden
    .the-acceleration = Kiihtyvyyden
    .the-deceleration = Hidastuvuuden
    .the-marks-spacing = Merkkien välin
    .negative-start = Alkunopeus ei voi olla negatiivinen.
    .start-above-max = Alkunopeus ({ $start } km/h) ei voi ylittää suurinta nopeutta ({ $max } km/h).
    .marks-minimum = Merkkien välin on oltava vähintään 1 m.
    .settings-out-of-range = sen asetukset ovat valintaikkunan rajojen ulkopuolella
    .marks-too-close = sen merkkien väli on alle 1 m
    .point-not-a-number = sen kuvaajan sijainti ei ole luku
    .axis-distance = Matka (m)
    .axis-speed = Nopeus (km/h)
    .graph-title = Nopeusprofiili – { $vehicle }
    .table-max = Vmax: { $value } km/h
    .table-min = Vmin: { $value } km/h
    .table-acceleration = Kiihtyvyys: { $value } m/s²
    .table-deceleration = Hidastuvuus: { $value } m/s²
    .table-superelevation = Sivukaltevuus: { $value } %
    .table-friction = Sivukitka: { $value }
    .table-friction-from-table = Sivukitka: taulukon { $standard } mukaan

## STLN CLEARANCE

clearance =
    .title = Törmäykset ja liikkumisvara
    .prompt = Täytä valintaikkuna ”Törmäykset ja liikkumisvara”:
    .curbs = Reunatuet (pyörät)
    .obstacles = Seinät ja esteet (kori)
    .pick = Valitse piirustuksesta
    .curb-gap = Liikkumisvara reunatukiin (m):
    .obstacle-gap = Liikkumisvara esteisiin (m):
    .outline = Piirrä liikkumisvara
    .pick-curb = Valitse reunatuki:
    .pick-obstacle = Valitse este:
    .nothing-chosen = Valitse reunatukia tai esteitä.
    .no-lines = Valituilla tasoilla ei ole viivoja.
    .gap-range = Liikkumisvaran on oltava 0–10 m.
    .unread = { $count } objektia valituilla tasoilla ei voi verrata.
    .picked-unread = Tätä objektia ei voi verrata.
    .layer-missing = Tasolla { $layer } ei ole näkyviä viivoja.
    .xref-not-loaded = Ulkoista viittausta ei ole ladattu: { $name }.

## Ajourien piirtäminen, uudelleen tekeminen ja valinta. $path on ajouran
## tunnus.

edit =
    .no-paths = Piirustuksessa ei ole Steerlinen ajouria.
    .no-such-path = Piirustuksessa ei ole ajouraa { $path }.
    .not-steerline = Tämä ei ole Steerlinen ajoura.
    .pasted-copy = Objekti on liitetty kopio ajourasta { $path }.
    .template-not-simulated = Ajouramalleja ei simuloida.
    .reverse-not-simulated = Peruutusajoa ei simuloida.
    .missing-height = Yksikön korkeus puuttuu: ajoneuvoa ei piirretä 3D-näkymään.
    .no-trailer = Ajoneuvossa ei ole perävaunua.
    .not-uncoupled = Ajouran perävaunua ei ole irrotettu.
    .invalid-vehicle = Ajoneuvo ”{ $vehicle }” ei kelpaa ({ $reason }).
    .invalid-vehicle-of-path = Ajouran { $path } ajoneuvo ”{ $vehicle }” ei kelpaa ({ $reason }).
    .segment-too-long-in-path = Ajouran { $path } osuus pisteeseen { $point } on { $travel } m pitkä: enimmäispituus on 2 km.
    .segment-would-be-too-long = Osuus pisteeseen { $point } olisi { $travel } m pitkä: enimmäispituus on 2 km.
    .not-all-added = OCS hyväksyi vain { $added }/{ $count } objektista; mitään ei piirretty.
    .added-entities-left = OCS ei poistanut kaikkia lisäämiään objekteja (jäljellä { $left }).
    .appid-not-registered = STEERLINE-sovellusta ei voitu rekisteröidä.
    .path-not-saved = Ajouraa { $path } ei voitu tallentaa ({ $error }); mitään ei piirretty.
    .old-entities-left = OCS ei poistanut kaikkia ajouran { $path } aiempia objekteja (jäljellä { $refused }/{ $count }).
    .entities-left = OCS ei poistanut kaikkia ajouran { $path } objekteja (jäljellä { $refused }/{ $count }).
    .record-not-removed = Ajouran { $path } tietuetta ei poistettu ({ $error }).
    .settings-not-saved = Asetuksia ei voitu tallentaa ({ $error }).
    .style-not-applied = Tyyliä ei otettu käyttöön: { $problem }.
    .style-not-saved = Tyyliä ei voitu tallentaa ({ $error }).
    .not-redrawn = Ajouraa ”{ $path }” ei piirretty uudelleen: { $reason }
    .path-changed = Ajoura { $path } muuttui piirustuksessa.
    .path-unreadable = Ajouraa { $path } ei voi lukea ({ $error }).
    .path-unreadable-because = Ajouraa ”{ $path }” ei voi lukea: { $reason }
    .pick-path-to-edit = Valitse muokattava ajoura:
    .pick-point-to-move = Valitse siirrettävä piste:
    .new-start-position = Aloituspisteen uusi sijainti:
    .new-point-position = Pisteen { $point } uusi sijainti:
    .point-behind = Piste on ajoneuvon takana.
    .point-too-close = Piste on liian lähellä ajoneuvoa.
    .point-no-longer-reached = Pistettä ei enää saavuteta.
    .point-inside-circle = Piste on kääntöympyrän sisällä.
    .point-ahead-of-rear-axle = Piste on taka-akselin etupuolella.
    .point-inside-rear-circle = Piste on taka-akselin kääntöympyrän sisällä.
    .point-unreachable = Pistettä ei voi saavuttaa.
    .no-segment-left = Kun piste on siinä, yhtään osuutta ei jää jäljelle.
    .no-segment-with-vehicle = Ajoneuvolla { $vehicle } ajouraan { $path } ei jää yhtään osuutta.
    .pick-path-to-redo-with = Valitse ajoura, joka tehdään uudelleen ajoneuvolla { $vehicle } ({ $id }):
    .pick-path-to-uncouple = Valitse ajoura, josta perävaunu irrotetaan:
    .pick-uncoupling-point = Valitse irrotuspiste:
    .pick-path-to-couple = Valitse ajoura, johon perävaunu kytketään:
    .pick-path-to-delete = Valitse poistettava ajoura:
    .single-segment = Ajourassa { $path } on vain yksi osuus.
    .sheet-point = Ajoneuvotietojen sijainti:

## STLN DRIVE: ajaminen. Hakasulkeissa nykyinen tila ja säde.

drive =
    .no-paths = Piirustuksessa ei ole ajouria.
    .pick-path-to-continue = Valitse jatkettava ajoura:
    .pick-path-to-branch = Valitse ajoura, jonka lopusta jatketaan:
    .pick-path-to-copy = Valitse kopioitava ajoura:
    .start-point = Aloituspiste (Enter lopettaa):
    .start-direction = Aloitussuunta (Enter lopettaa):
    .next-free = Seuraava piste [Vapaa, { $radius }] (Enter lopettaa):
    .next-arc = Seuraava piste [Kaari, { $arc }] (Enter lopettaa):
    .next-straight = Seuraava piste [Suora] (Enter lopettaa):
    .next-reverse-free = Seuraava taka-akselin piste, peruutusajo [Vapaa, { $radius }] (Enter lopettaa):
    .next-reverse-arc = Seuraava taka-akselin piste, peruutusajo [Kaari, { $arc }] (Enter lopettaa):
    .next-reverse-straight = Seuraava taka-akselin piste, peruutusajo [Suora] (Enter lopettaa):
    .radius = säde { $value } m
    .min-radius = pienin säde { $value } m
    .rear-radius = taka-akselin säde { $value } m
    .min-rear-radius = taka-akselin pienin säde { $value } m
    .arc-of = { $degrees }°, säde { $value } m
    .rear-arc-of = { $degrees }°, taka-akselin säde { $value } m
    .radius-last-arc = säde { $value } m; viimeisin kaari: { $degrees }°
    .rear-radius-last-arc = taka-akselin säde { $value } m; viimeisin kaari: { $degrees }°
    .point-behind = Piste ajoneuvon takana.
    .point-too-close = Piste liian lähellä ajoneuvoa.
    .point-inside-circle = Piste kääntöympyrän sisällä.
    .cannot-drive-there = Tähän pisteeseen ei voi ajaa.
    .point-ahead-of-rear-axle = Piste taka-akselin etupuolella.
    .point-too-close-to-rear-axle = Piste liian lähellä taka-akselia.
    .point-inside-rear-circle = Piste taka-akselin kääntöympyrän sisällä.
    .cannot-reverse-there = Tähän pisteeseen ei voi peruuttaa.
    .too-close-to-start = Piste liian lähellä aloituspistettä.

## STLN FOLLOW: piirretyn viivan seuraaminen.

follow =
    .pick-line = Valitse viiva, jota ajoneuvo seuraa:
    .not-a-line = Valitse viiva, kaari, moniviiva, spline tai linjaus.
    .cannot-follow = Ajoneuvo ei voi seurata tätä viivaa.
    .too-long = Viiva on { $length } km pitkä: enimmäispituus on { $max } km.

## Ajettu ajolinja ja sen simulointi

geometry =
    .segment-too-long = Osuus olisi { $travel } m pitkä: enimmäispituus on 2 km.
    .no-curve = Sivukaltevuuden ja sivukitkan summan on oltava suurempi kuin 0.
    .invalid-settings = Nopeuden ja ohjausajan ääriasennosta toiseen on oltava suurempia kuin 0.
    .clicks-do-not-match = Ajouraa ei voitu simuloida: sen pisteet eivät vastaa piirrettyä ajolinjaa.
    .not-simulated = Ajouraa ei voitu simuloida.

## STLN SHEET: piirrettävä taulukko muodossa ”Otsikko: arvo”. Lähde tulee
## ajoneuvon tiedoista, kääntämättä.

stamp =
    .name = Nimi: { $value }
    .source = Lähde: { $value }
    .width = Leveys: { $value } m
    .height = Korkeus: { $value }
    .height-of-unit = Yksikön { $unit } korkeus: { $value }
    .track = Raideleveys: { $value } m
    .steering-angle = Ohjauskulma: { $value }°
    .rear-only = Ohjaus: vain takapyörät
    .skid-steer = Ohjaus: liukuohjaus
    .articulated = Ohjaus: runko-ohjaus
    .front-steer-articulated = Ohjaus: etupyörät ja runko-ohjaus
    .articulation = Suurin nivelkulma: { $value }°
    .counter-phase = Ohjaus: nelipyöräohjaus (eri suuntiin)
    .front-only = Ohjaus: vain etupyörät
    .bogie = Yksikön { $unit } teli: { $value }°
    .min-radius = Pienin säde: { $value } m
    .speed = Nopeus: { $value } km/h
    .lock-to-lock = Ohjausaika ääriasennosta toiseen: { $value } s
    .superelevation = Sivukaltevuus: { $value } %
    .friction = Sivukitka: { $value }
    .friction-table = Sivukitka: taulukon { $standard } mukaan

## Ajouramallit ja kulmakäännökset: piirrettävät merkinnät ja miksi tallennettu
## malli ei kelpaa

template =
    .outer-wheel = Ulkosäde (pyörä)
    .outer-body = Ulkosäde (kori)
    .inner = Sisäsäde
    .radius-label = { $name } { $value } m
    .turn-of = Kääntymiskulma { $angle }°
    .front-axle = Kääntösäde (etuakseli) { $value } m
    .inner-rear-wheel = Sisäsäde (takapyörä) { $value } m
    .entry = Tulo { $value } m
    .exit = Poistuminen { $value } m
    .bad-angle = sen ajouramallin kulma ({ $angle }°) ei ole välillä { $low }–180°
    .bad-radius = sen ajouramallin säde ei ole positiivinen luku
    .bad-length = sen ajouramallin tulo- tai poistumismatka ei ole luku tai on alle 0 m

## STLN TEMPLATE ja STLN CORNER: valintaikkunat

template-dialog =
    .template-title = Ajouramalli
    .corner-title = Kulmakäännös
    .template-prompt = Täytä valintaikkuna ”Ajouramalli”:
    .corner-prompt = Täytä valintaikkuna ”Kulmakäännös”:
    .start-point = Aloituspiste:
    .start-direction = Aloitussuunta:
    .not-drawn = Ei piirretty: { $error }
    .angle = Kulma (°):
    .turn-angle = Kääntymiskulma (°):
    .side = Suunta:
    .left = Vasemmalle
    .right = Oikealle
    .radius = Säde (m):
    .entry = Tulomatka (m):
    .exit = Poistumismatka (m):
    .labels = Merkinnät:
    .yes = Kyllä
    .no = Ei
    .the-entry = Tulomatkan
    .the-exit = Poistumismatkan
    .angle-not-listed = Kulman ({ $angle }°) on oltava jokin näistä: { $angles }.
    .angle-listed = Kulman on oltava jokin näistä: { $angles }.
    .angle-not-whole = Kulman ({ $angle }°) on oltava kokonaisluku.
    .angle-range = Kulman ({ $angle }°) on oltava välillä { $low }–180°.
    .angle-not-a-number = Kulman on oltava luku väliltä { $low }–180°.
    .bad-side = Suunnan on oltava vasemmalle tai oikealle.
    .radius-not-a-number = Säteen on oltava luku.
    .bad-labels = Merkintöjen on oltava kyllä tai ei.
    .leg-too-short = { $what } ({ $value } m) on oltava vähintään { $min } m.
    .too-long = Säteellä { $radius } m osuuden pituus on { $travel } m: enimmäispituus on 2 km.
    .corner-too-long = Tällä säteellä ({ $radius } m) ja näillä matkoilla osuuden pituus on { $travel } m: enimmäispituus on 2 km.

## Ajourien tyyli: sen osat ja miksi jokin niistä ei kelpaa (jatkoa tekstille
## ”Tyyliä ei otettu käyttöön:”)

style =
    .path = Ajolinja (etuakseli)
    .body = Kori (ajoura)
    .front-wheels = Etupyörät
    .rear-wheels = Takapyörät
    .silhouettes = Ääriviivat
    .simulation = Simulointi
    .clearance = Liikkumisvara
    .bad-color = osan ”{ $name }” värin on oltava indeksi 1–255 tai ”Layerin mukaan”
    .bad-weight = osan ”{ $name }” viivanpaksuus ei ole mikään OCS:n viivanpaksuuksista
    .unnamed-linetype = osan ”{ $name }” viivatyypillä ei ole nimeä
    .unknown-hatch = viivoitus ”{ $pattern }” ei ole mikään Steerlinen tuntemista ({ $known })
    .transparency-range = täytön läpinäkyvyyden on oltava 0–{ $max } %
    .spacing-range = viivoituksen välin on oltava { $low }–{ $high } m
    .every-range = ääriviivojen välin on oltava { $low }–{ $high } m tai 0 (ei ääriviivoja)
    .default-not-saved = Oletustyyliä ei voitu tallentaa tiedostoon { $path }.
    .no-default = Oletustyyliä ei ole tallennettu ({ $path }).
    .default-unreadable = Tiedoston { $path } oletustyyliä ei voi lukea: { $why }.

## Asetusten valintaikkunan tyyliosa. ”Layerin mukaan” ja viivanpaksuudet
## kirjoitetaan kuten OCS:ssä.

style-dialog =
    .not-applied = Ei otettu käyttöön: { $error }
    .component = { $name }:
    .color = Väri:
    .linetype = Viivatyyppi:
    .lineweight = Viivanpaksuus:
    .by-layer = Layerin mukaan
    .continuous = Yhtenäinen
    .body-fill = Ajouran täyttö:
    .fill = Täyttö:
    .no-fill = Ei mitään
    .solid = Tasainen
    .hatch = Viivoitus { $pattern }
    .transparency = Läpinäkyvyys (%):
    .hatch-spacing = Viivoituksen väli (m):
    .silhouettes-every = Ääriviivojen väli (m):
    .save-default = Tallenna oletukseksi
    .load-default = Käytä oletusta
    .pick-linetype = Valitse luettelosta viivatyyppi osalle ”{ $name }”.
    .pick-lineweight = Valitse luettelosta viivanpaksuus osalle ”{ $name }”.
    .pick-fill = Valitse täyttö luettelosta.
    .the-transparency = Läpinäkyvyyden
    .the-hatch-spacing = Viivoituksen välin
    .the-silhouettes-spacing = Ääriviivojen välin
    .no-user-folder = Käyttäjän kansiota ei löydy.

## Piirustukseen tallennetut ajourat ja miksi jotakin niistä ei voi avata
## (jatkoa tekstille ”… on vioittunut:”)

store =
    .unknown-format = Piirustukseen tallennetun ajouran tallennusmuoto on tuntematon.
    .newer = Ajoura on tallennettu uudemmalla Steerlinella (muoto { $version }; tämä versio lukee muotoon { $known } asti).
    .no-version = Piirustukseen tallennetun ajouran versiota ei ole ilmoitettu.
    .damaged = Piirustukseen tallennettu ajoura on vioittunut: { $why }.
    .path-damaged = Piirustukseen tallennettu ajoura { $path } on vioittunut: { $problem }.
    .other-path = Piirustuksen tietueessa ”{ $record }” on ajoura ”{ $path }”; sitä ei käytetä.
    .bad-scale = piirustuksen mittakaava (metriä yksikköä kohti) ei ole positiivinen luku
    .bad-start = aloituspiste tai sen suunta ei ole luku
    .steering-count = ajotiloja on { $modes } ja pisteitä { $points }
    .node-count = napsautusmerkkejä on { $marks } ja pisteitä { $points }
    .initial-units = yksiköiden alkuasentoja on { $poses } ja ajoneuvon yksiköitä { $units }, tai jokin asento ei ole luku
    .trail-count = vetojälkiä on { $trails } ja pisteitä { $points }
    .trail-not-dragged = pisteellä { $point } on vetojälki, mutta se ei ole vedetty napsautus
    .bad-trail = pisteen { $point } vetojäljessä on piste, joka ei ole luku, tai jälki on yli 2 km pitkä
    .open-last-click = viimeinen piste ei päätä napsautusta
    .bad-point = piste { $point } ei ole luku
    .bad-free-steering = pisteen { $point } vapaassa ajossa säde, nopeus, aika tai sivukitka ei ole positiivinen, tai sivukitka tai sivukaltevuus on Ohjaus-valintaikkunan rajojen ulkopuolella
    .bad-arc-radius = pisteen { $point } kaaren säde ei ole positiivinen luku
    .bad-simulation = simuloinnin asetuksissa nopeus, aika tai sivukitka ei ole positiivinen, sivukitka tai sivukaltevuus on Simuloi-valintaikkunan rajojen ulkopuolella, tai sivukaltevuuden ja sivukitkan summa on enintään nolla
    .bad-miss-tolerance = simuloinnin sallittu poikkeama ei ole välillä { $low }–{ $high } m
    .rear-steering-format = takapyöräohjaus edellyttää tallennusmuotoa 11 tai uudempaa
    .format-12 = pelkkä takapyöräohjaus, liukuohjaus, runko-ohjaus ja keskipyörä (raideleveys 0) edellyttävät tallennusmuotoa 12 tai uudempaa
    .format-13 = kohdistinta seuraavat vedot ja Vapaa-tilan napsautukset ilman vetoa edellyttävät tallennusmuotoa 13 tai uudempaa
    .format-14 = etupyöräohjaus yhdessä runko-ohjauksen kanssa edellyttää tallennusmuotoa 14 tai uudempaa
    .format-15 = yksikön suorakulmioista koostuva pohjamuoto edellyttää tallennusmuotoa 15 tai uudempaa
    .format-20 = irrotuspiste edellyttää tallennusmuotoa 20 tai uudempaa
    .format-22 = teleskooppiaisan kuorma ja taka-akselin ohjaus nivelkulman mukaan edellyttävät tallennusmuotoa 22 tai uudempaa
    .format-23 = viivaa seuraava napsautus edellyttää tallennusmuotoa 23 tai uudempaa
    .bad-uncoupling = irrotus on pisteessä { $point }, mutta viimeinen napsautus on { $last }
    .uncoupled-rigid = irrotus on ajoneuvossa, jossa ei ole perävaunua
    .bad-profile = nopeusprofiili ei kelpaa: { $why }

## STLN CUSTOM: valintaikkuna ”Luo ajoneuvo”

# .suggested-name: ehdotettu nimi eli pohja-ajoneuvon nimi ja sen perässä merkintä.
# .own-vehicle-of ja .copy-*: teksti, joka kirjoitetaan oman ajoneuvon tiedostoon sen lähteeksi.
# .copy-*: tunnus on suorissa lainausmerkeissä, "id": Steerline lukee sen niistä löytääkseen alkuperäisen ajoneuvon.
custom =
    .title = Luo ajoneuvo
    .save = Tallenna
    .prompt = Täytä valintaikkuna ”Luo ajoneuvo”:
    .name = Ajoneuvon nimi:
    .suggested-name = { $base } (oma)
    .suggested-name-numbered = { $base } (oma { $n })
    .measures-metres = Mitat (metreinä)
    .measures-metres-degrees = Mitat (metreinä ja asteina)
    .unit-metres = Yksikkö { $unit } (metreinä)
    .unit-metres-degrees = Yksikkö { $unit } (metreinä ja asteina)
    .angles = Kulmat (asteina)
    .length = Kokonaispituus (m):
    .width = Korin leveys (m):
    .height = Kokonaiskorkeus (m, 0 = ei tiedossa):
    .front-overhang = Etuylitys (puskurista akseliin) (m):
    .front-of-hitch = Etuosa kytkentäkohdan edessä (m; negatiivinen, jos alkaa sen takaa):
    .wheelbase = Akseliväli (m):
    .front-to-rear-axle = Etureunasta taka-akseliin (m):
    .rear-overhang = Takaylitys (akselista puskuriin) (m):
    .corner-chamfer = Kulmien pyöristys / viiste (m):
    .front-axle-position = Etureunasta etuakseliin (m):
    .front-track = Etuakselin raideleveys (m):
    .front-tyre = Eturenkaan leveys (m):
    .rear-track = Taka-akselin raideleveys (m):
    .rear-tyre = Takarenkaan leveys (m):
    .counter-phase-front-lock = Etupyörien ääriasento nelipyöräohjauksessa (°):
    .counter-phase-rear-lock = Takapyörien ääriasento nelipyöräohjauksessa (°):
    .bogie-lock = Ohjaavan telin ääriasento (°):
    .articulation-joint = Runkonivel, etuakselin takana (m):
    .frame-articulation = Runkonivelen ääriasento (°):
    .articulation-ratio = Taka-akselin ohjauskulman suhde nivelkulmaan:
    .reach-hitch = Aisan kytkentäkohta, pankon takana (m):
    .hitch = Kytkentäkohta taka-akselin takana (m):
    .towed = Kytkentäkohdasta akseliin (m):
    .between-bunks = Kuorman pankkojen väli (m):
    .max-steer = Suurin ohjauskulma (°)
    .two-wheel-front-lock = Etupyörien ääriasento kaksipyöräohjauksessa (°)
    .max-rear-steer = Takapyörien suurin ohjauskulma (°)
    .skid-steer-angle = Liukuohjausta vastaava kinemaattinen kulma (°)
    .articulated-steer-angle = Etuakselin kinemaattinen kulma runko-ohjauksessa (°)
    .front-wheel-steer = Etupyörien suurin kulma eturunkoon nähden (°)
    .max-articulation = Suurin nivelkulma (°)
    .field-label = { $label }:
    .unit-label = Yksikkö { $unit }: { $label }
    .unit-prefix = Yksikkö { $unit }:
    .reserved-id = Tunnus ”{ $id }” ei kelpaa: Windows on varannut nimen laitteelle.
    .invalid-id = Tunnus ”{ $id }” ei kelpaa: käytä vain kirjaimia a–z, numeroita ja merkkejä ”-” ja ”_” ilman välilyöntejä.
    .taken-id = Tunnus ”{ $id }” on jo käytössä (kirjastossa tai omissa ajoneuvoissa).
    .name-missing = Anna ajoneuvolle nimi.
    .not-text = Kohdan ”{ $key }” on oltava tekstiä.
    .measure-not-a-number = Mitta ”{ $measure }” ei ole luku.
    .measures-do-not-fit = Mitat eivät täsmää: { $reason }
    .no-folder = Omien ajoneuvojen kansiota ei löydy.
    .not-saved = Ajoneuvoa ei tallennettu: { $error }.
    .own-vehicle-of = Oma ajoneuvo, pohjana { $base }
    .copy-unchanged = kopio ajoneuvosta "{ $id }", mitat ennallaan
    .copy-changed = kopio ajoneuvosta "{ $id }", käyttäjä on muuttanut mittoja
    .copy-unchanged-of = kopio ajoneuvosta "{ $id }" (alkuperä "{ $origin }"), mitat ennallaan
    .copy-changed-of = kopio ajoneuvosta "{ $id }" (alkuperä "{ $origin }"), käyttäjä on muuttanut mittoja
    .height-rule = Johdettu pohja-ajoneuvosta ”{ $base }”: sen korkeus, jota ei muutettu Luo ajoneuvo -valintaikkunassa, vaikka yksikön pituus tai leveys muuttui.

## Mitä laskentaydin sanoo ajoneuvosta, joka ei kelpaa, sen takapyöräohjauksesta
## ja ajoneuvotiedostoista. Kukin $field tulee valmiiksi nimettynä: tiedostosta
## avaimineen, ”takaylitys (rear_overhang)”; valintaikkunassa ”Luo ajoneuvo”
## pelkkänä otsikkona. Luvut tulevat valmiiksi kirjoitettuina.

engine =
    .unit-in-file = yksikkö { $unit }:
    .not-a-number = ei luku
    .infinity = ääretön
    .minus-infinity = miinus ääretön
    .missing = puuttuu
    .is = nyt { $value }
    .no-units = ajoneuvossa ei ole yksiköitä
    .max-steer = { $field }: { $value } ei ole välillä (0°, 80°)
    .max-articulation = { $field }: arvon on oltava äärellinen ja vähintään 0 (nyt { $value })
    .rear-steering = { $field }: { $error }
    .not-finite = { $field }: arvon on oltava äärellinen (nyt { $value })
    .not-positive = { $field }: arvon on oltava positiivinen (nyt { $value })
    .negative = { $field }: arvon on oltava äärellinen ja vähintään 0 (nyt { $value })
    .height = { $field }: arvon on oltava positiivinen luku (nyt { $value })
    .height-source = korkeudelle tarvitaan lähde ja sijainti ({ $document } ja { $locator })
    .height-rule = vertailuarvona annetulle korkeudelle tarvitaan sääntö ({ $rule })
    .missing-steer-axle = { $field } on pakollinen
    .steer-axle-at-front = { $position_field } ({ $position }): arvon on oltava sama kuin { $front_field } ({ $front })
    .wheelbase = { $field }: arvon on oltava positiivinen (nyt { $value })
    .joint = { $field }: { $joint_field } ei ole akselien välissä; sen on oltava yli 0 m ja alle { $wheelbase } m etuakselin takana (nyt { $value })
    .steer-axle-on-towed = { $field } on sallittu vain yksikössä 1 tai kuorman perävaunussa
    .guided-axle = { $field }: paikan on oltava kuorman pankon kohdalla tai sen edessä ja vähintään { $least } m taka-akselin edessä
    .towed-front = { $front_field } ({ $front }): arvon on oltava { $axle_field } − { $towed_field } ({ $from_hitch })
    .towed-from-hitch = { $field } on hinattavassa yksikössä pakollinen, ja sen on oltava positiivinen ({ $given })
    .hitch = { $field } on pakollinen, ja sen on oltava äärellinen, kun yksikkö vetää yksikköä { $next } ({ $given })
    .length = { $sum } = { $total } ei täsmää: { $length_field } = { $length }
    .body = { $field }: { $error }
    .body-part = suorakulmion { $part } on oltava pituuden sisällä, alettava ennen loppuaan ja oltava leveydeltään positiivinen (se ulottuu kohdasta { $from } m kohtaan { $to } m ja on { $width } m leveä)
    .body-gap = mikään suorakulmio ei peitä yksikköä { $at } m:n päässä etureunasta
    .body-width = levein suorakulmio on { $widest } m leveä; sen on vastattava mittaa { $width_field } ({ $width } m)
    .body-chamfer = kulmat ovat terävät: { $chamfer } saa olla vain 0
    .body-wheels = kohdassa { $axle } kori on { $width } m leveä, kapeampi kuin pyörät ({ $wheels } m)
    .rear-only-needs-rigid = pelkkä takapyöräohjaus edellyttää jäykkää ajoneuvoa, jossa on yksi kori
    .skid-steer-needs-rigid = liukuohjaus edellyttää jäykkää ajoneuvoa, jossa on yksi kori
    .articulation-needs-one-body = runko-ohjaus edellyttää yhtenä korina piirrettyä ajoneuvoa
    .counter-phase-needs-rigid = nelipyöräohjaus edellyttää jäykkää ajoneuvoa, jossa on yksi kori
    .front-lock-range = { $field }: arvon on oltava yli 0° ja alle 80°
    .rear-lock-range = { $field }: arvon on oltava yli 0° ja alle 90°
    .lock-ratio = ohjauksen ääriasentojen suhde on sallitun alueen ulkopuolella
    .articulation-range = { $field }: arvon on oltava yli 0° ja alle { $limit }
    .manual-needs-towed-unit = telin käsiohjaus edellyttää hinattavaa yksikköä
    .max-angle-range = { $field }: arvon on oltava yli 0° ja alle 90°
    .angle-over-limit = kulma { $angle } ylittää rajan ±{ $limit }
    .articulation-steer-needs-towed-unit = taka-akselin ohjaus nivelkulman mukaan edellyttää hinattavaa yksikköä
    .articulation-steer-range = { $field }: arvon on oltava suurempi kuin 0 ja enintään 2
    .reach-needs-trailer = teleskooppiaisan kuorman on oltava vetävän yksikön ja sen perävaunun välissä
    .reach-range = { $field }: arvon on oltava suurempi kuin 0, ja etäisyyden aisan ohjaamaan akseliin on oltava vähintään { $reach } m
    .reach-bunk = arvon on oltava 0: { $hitch } (kuorma) ja, jos sen perävaunulla ei ole osaa ”{ $axle }”, myös { $towed } (perävaunu)
    .reach-trailer-steering = ei sallittu kuorman perävaunussa
    .no-counter-phase = Tässä yksikössä ei ole nelipyöräohjausta.
    .no-manual = Tämän yksikön taka-akselia ei voi ohjata käsin.
    .at-line = rivi { $line }: { $what }
    .prefixed = { $subject }: { $detail }
    .missing-field = kenttä ”{ $field }” puuttuu
    .duplicate-key = kenttä ”{ $field }” toistuu
    .not-a-number-value = arvo ei ole odotettua tyyppiä: sen on oltava luku
    .wrong-type = arvo ei ole odotettua tyyppiä
    .unknown-value = arvoa ”{ $value }” ei tunneta
    .malformed = tiedosto ei ole kelvollinen TOML-tiedosto
    .folder-unreadable = kansiota ei voitu lukea ({ $why })
    .file-unreadable = tiedostoa ei voitu lukea ({ $why })
    .io-not-found = sitä ei ole olemassa
    .io-permission-denied = käyttöoikeus puuttuu
    .io-already-exists = samanniminen tiedosto on jo olemassa
    .io-not-a-directory = osa polusta on tiedosto, ei kansio
    .io-is-a-directory = se on kansio, ei tiedosto
    .io-storage-full = levy on täynnä
    .io-read-only = levy on kirjoitussuojattu
    .io-not-utf8 = se ei ole UTF-8-tekstiä
    .io-code = järjestelmävirhe { $code }
    .io-other = järjestelmävirhe
    .reserved-id = tunnus ”{ $id }”: Windows on varannut nimen laitteelle
    .invalid-id = tunnus ”{ $id }”: käytä vain kirjaimia a–z, numeroita ja merkkejä ”-” ja ”_”
    .file-exists = tiedosto { $path } on jo olemassa
    .folder-not-created = kansiota { $path } ei voitu luoda: { $why }
    .file-not-written = tiedostoon { $path } ei voitu kirjoittaa: { $why }

## Ajoneuvon kentät, kuten viestit ne nimeävät

field =
    .height-metres = kokonaiskorkeus
    .height-document = korkeuden lähde
    .height-locator = korkeuden sijainti lähteessä
    .height-derived = korkeuden sääntö
    .length-sum = etuylitys + akseliväli + takaylitys
    .wheelbase = akseliväli
    .steer-axle-position = etuakselin sijainti
    .rear-axle-position = taka-akselin sijainti
    .steer-axle-tyre = etuakselin rengas
    .rear-axle-tyre = taka-akselin rengas
    .steer-axle-track = etuakselin raideleveys
    .rear-axle-track = taka-akselin raideleveys
    .tyre-width = renkaan leveys
    .track = raideleveys
    .position = sijainti
    .hitch = kytkentäkohta taka-akselin takana
    .towed = etäisyys kytkentäkohdasta akseliin
    .front-overhang = etuylitys
    .rear-overhang = takaylitys
    .corner-chamfer = kulmien viiste
    .max-articulation = suurin nivelkulma
    .max-steer = suurin ohjauskulma
    .rear-steering = takapyöräohjaus
    .front-lock = etupyörien ääriasento nelipyöräohjauksessa
    .rear-lock = takapyörien ääriasento nelipyöräohjauksessa
    .max-angle = ohjaavan telin ääriasento
    .joint = runkonivel
    .articulation-ratio = ohjauskulman suhde nivelkulmaan
    .reach-hitch = aisan kytkentäkohta
    .steer-axle = etuakseli
    .rear-axle = taka-akseli
    .length = kokonaispituus
    .width = korin leveys
    .body = korin pohjamuoto
