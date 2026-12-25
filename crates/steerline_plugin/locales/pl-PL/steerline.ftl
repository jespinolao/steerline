# Steerline po polsku, przetłumaczony z katalogu hiszpańskiego (es-ES), który
# jest oryginałem. Język, którego Steerline nie ma, pokazuje teksty angielskie,
# jak w Open CAD Studio.
#
# Kluczy (po lewej stronie „=”) się nie tłumaczy, podobnie jak nazw poleceń
# (STLN …), warstw (STEERLINE-…) i rekordów. Każde { $value } zachowuje swoją
# nazwę. Liczby przychodzą już zapisane, z przecinkiem dziesiętnym.
#
# Terminologia: najpierw wytyczne WR-D-31-1, WR-D-31-3, WR-D-22-2 i WR-D-24-2
# (korytarz ruchu, trajektoria, pojazd miarodajny, promień i kąt skrętu,
# rozstaw osi, zwis przedni i tylny, pochylenie poprzeczne, tarcie w kierunku
# poprzecznym, szablon, człon, wjazd i wyjazd), potem rozporządzenie
# o warunkach technicznych pojazdów, Dz.U. 2024 poz. 502, i Prawo o ruchu
# drogowym (ciągnik siodłowy, naczepa, przyczepa, sprzęg, rozstaw kół, grupa
# osi, oś kierowana, układ kierowniczy, autobus przegubowy), a na końcu polskie
# karty techniczne producentów (kąt skrętu kół, od oporu do oporu, kąt
# w przegubie, sterowanie burtowe, podłączanie i odłączanie przyczepy).
# „Korytarz ruchu” to powierzchnia, którą zajmuje przejeżdżający pojazd,
# „trajektoria” to linia, po której jedzie. „Skręt” to manewr albo skręt kół,
# a nie „układ kierowniczy”. W OCS „ścieżka” należy do pliku, szyku lub
# przeciągania, a „narożnik” to wierzchołek prostokąta, nie skręt.

## Wtyczka

plugin =
    .description = Korytarze ruchu pojazdów: powierzchnia, którą autobusy i samochody ciężarowe zajmują na planie podczas jazdy.

## Teksty wspólne

common =
    .ok = OK
    .close = Zamknij
    .cancel = Anuluj
    .point-not-valid = Punkt jest nieprawidłowy.
    .pick-an-entity = Wybierz obiekt należący do trajektorii.
    .pick-the-path = Wybierz trajektorię:

## Wstążka: grupy i przyciski. Podział wiersza dzieli etykietę na dwie części.

ribbon =
    .vehicle = Pojazd
    .library = Biblioteka
    .create-vehicle =
        Utwórz
        pojazd
    .path = Trajektoria
    .drive = Jedź
    .follow =
        Jedź
        po linii
    .continue = Kontynuuj
    .continue-as-new = Kontynuuj jako nową
    .copy-and-continue = Kopiuj i kontynuuj
    .corner = Skrzyżowanie
    .free = Swobodny
    .straight = Na wprost
    .arc = Łuk
    .reverse = Cofanie
    .edit = Edytuj
    .remove-segment = Usuń odcinek
    .change-vehicle =
        Zmień
        pojazd
    .uncouple = Odłącz
    .couple = Podłącz
    .sheet = Dane pojazdu
    .simulate = Symuluj
    .profile = Profil
    .clearance = Przejezdność
    .view-3d = Widok 3D
    .delete = Usuń
    .settings = Ustawienia
    .commands = Polecenia

## Wiersz poleceń

commands =
    .extra-word = Zbędne słowo „{ $word }”.
    .unknown = Nieznane polecenie: { $command }.
    .action = Akcja <DRIVE>:
    .vehicle-id = Identyfikator pojazdu <brak>:

## Okno „Polecenia Steerline” (STLN COMMANDS): co robi każde polecenie,
## w jednym wierszu. Samo polecenie dodaje wtyczka, bez tłumaczenia.

help =
    .ask = Pyta o akcję; Enter rozpoczyna jazdę.
    .drive = Prowadzi bieżący pojazd po planie.
    .follow = Prowadzi bieżący pojazd po narysowanej już linii.
    .continue = Kontynuuje trajektorię od miejsca, w którym się kończy.
    .continue-new = Tworzy nową trajektorię od końca innej, która się nie zmienia.
    .copy = Kopiuje trajektorię i kontynuuje kopię.
    .edit = Zmienia położenie punktów trajektorii.
    .remove-segment = Usuwa ostatni odcinek narysowanej trajektorii.
    .change-vehicle = Wyznacza trajektorię od nowa dla podanego pojazdu lub pojazdu z biblioteki.
    .uncouple = Zostawia przyczepę we wskazanym punkcie i jedzie dalej bez niej.
    .couple = Podłącza z powrotem przyczepę odłączoną na trajektorii.
    .free = Tryb domyślny: pojazd podąża za kursorem.
    .straight = Podczas jazdy prowadzi pojazd na wprost, w bieżącym kierunku.
    .arc = Łuk o stałym promieniu; punkt wyznacza jego kąt.
    .reverse = Podczas jazdy przełącza między cofaniem a jazdą do przodu.
    .steering = Ustawienie zaawansowane: promień skrętu w trybach Swobodny i Łuk.
    .sheet = Wstawia tabelę z danymi pojazdu obok trajektorii.
    .simulate = Symuluje jazdę po trajektorii z podaną prędkością i rysuje na niej wynik.
    .profile = Rysuje wykres prędkości przejazdu wzdłuż trajektorii.
    .clearance = Zaznacza miejsca, w których pojazd dotyka krawężników lub przeszkód.
    .view-3d = Pokazuje lub ukrywa pojazdy 3D na trajektorii.
    .template = Rysuje standardowy skręt pojazdu z opisanymi promieniami.
    .corner = Rysuje skręt o dowolnym kącie z wjazdem, wyjazdem i opisami.
    .style = Ustawia kolor, rodzaj i szerokość linii oraz wypełnienie trajektorii.
    .delete = Usuwa narysowaną trajektorię.
    .library = Pokazuje listę pojazdów lub ustawia bieżący pojazd.
    .custom = Tworzy pojazd własny na podstawie podanego lub bieżącego pojazdu.
    .settings = Ustawia jednostki rysunkowe, normę tarcia poprzecznego i styl trajektorii.
    .commands = Wyświetla listę tych poleceń.

commands-dialog =
    .title = Polecenia Steerline
    .prompt = Zamknij okno „Polecenia Steerline”:

## Bieżący pojazd i trwający przejazd

steerline =
    .no-drive = Nie trwa żaden przejazd.
    .other-drawing = Przejazd należał do innego rysunku.
    .not-found-with-rejected = { $error } Odrzucone pojazdy własne: { $reasons }
    .no-such-vehicle = Nie ma pojazdu o identyfikatorze „{ $id }”.
    .rejected = Odrzucono pojazd własny: { $reason }
    .current-vehicle-missing = Nie znaleziono bieżącego pojazdu „{ $id }”.

## STLN FINISH

mailbox =
    .nothing = Steerline nie ma nic do dokończenia.
    .superseded = Nic nie narysowano: wcześniej uruchomiono inne polecenie.
    .other-drawing = Nic nie narysowano: trajektoria należała do innego rysunku.

## Co jest pamiętane między sesjami

remember =
    .not-saved = Nie udało się zapamiętać bieżącego pojazdu w pliku { $path }.

## Jednostki rysunkowe: nazwy z OCS (jego katalog pl-PL)

units =
    .from-drawing = Według rysunku
    .millimeters = Milimetry
    .centimeters = Centymetry
    .meters = Metry
    .kilometers = Kilometry
    .inches = Cale
    .feet = Stopy
    .miles = Mile
    .yards = Jardy

## Dlaczego nie można odczytać zapisanego rekordu (ustawień lub stylu)

record =
    .unknown-format = ma nieznany format
    .cut-or-invalid = tekst jest ucięty lub nieprawidłowy
    .newer = zapisano w nowszej wersji Steerline (format { $version }; ta wersja odczytuje formaty do { $known })
    .missing-data = brakuje wartości lub wartość nie ma oczekiwanego formatu
    .no-version = nie podano wersji

## Skąd pochodzi wysokość członu

height =
    .published = producent
    .design = norma
    .reference = referencyjna
    .declared = deklarowana
    .no-source = bez źródła

## STLN SETTINGS i STLN STYLE: okno z trzema częściami

settings =
    .title = Ustawienia Steerline
    .units = Jednostki
    .drawing-units = Jednostki rysunkowe:
    .standard = Norma
    .side-friction-table = Tabela tarcia poprzecznego:
    .style = Styl
    .prompt = Uzupełnij dane w oknie „Ustawienia Steerline”:

## Norma tarcia poprzecznego: jej nazwa na liście w ustawieniach, nazwa
## skrócona w oknach, w danych pojazdu i w profilu oraz błąd tabeli zapisanej
## w nowszej wersji. Nazw norm się nie tłumaczy.

standard =
    .mop = MOP (Chile)
    .aashto = AASHTO (USA)
    .es-3-1-ic = Norma 3.1-IC (Hiszpania)
    .fr-setra-2006 = Sétra 2006, confort (Francja)
    .it-dm-2001-extraurbane = DM 2001 extraurbane (Włochy)
    .it-dm-2001-urbane = DM 2001 urbane (Włochy)
    .jp-kozorei = Kozorei (Japonia)
    .kr-gujo = Gujo Gyuchik (Korea)
    .cn-cjj-37 = CJJ 37-2012 (Chiny)
    .mx-nom-004 = NOM-004-SEDATU-2023 (Meksyk)
    .mx-sct-2018 = SCT 2018, intersecciones (Meksyk)
    .pe-dg-2018 = DG-2018 (Peru)
    .br-dner-1999 = DNER 1999 (Brazylia)
    .au-mrwa-2026 = MRWA 2026 (Australia Zachodnia)
    .au-austroads-2026 = Austroads 2026 (Australia)
    .se-vgu-2024 = VGU 2024 (Szwecja)
    .fi-lo-30 = LO 30/2013 (Finlandia)
    .pl-wr-d-24 = WR-D-24-2 (Polska)
    .no-v120 = N-V120 (Norwegia)
    .tw-motc-2026 = MOTC 2026 (Tajwan)
    .dk-vejregler-2023 = Vejregler 2023 (Dania)
    .ca-bc-moti-2019 = BC MoTI 2019 (Kanada)
    .ke-rdm-2025 = RDM 1.3 (Kenia)
    .py-mopc-2019 = MOPC 2019 (Paragwaj)
    .id-pdgj-2021 = PDGJ 2021 (Indonezja)
    .il-hanchayot-2020 = Hanchayot 2020 (Izrael)
    .za-red-book-2000 = Red Book 2000 (Republika Południowej Afryki)
    .gh-rdg-2023 = RDG 2023 (Ghana)
    .hn-soptravi-1996 = SOPTRAVI 1996 (Honduras)
    .am-hhshn-2022 = HHShN 32-01 (Armenia)
    .mz-ane-2019 = ANE 2019 (Mozambik)
    .us-ca-hdm-2023 = HDM 2023 (Kalifornia)
    .tz-rgdm-2011 = RGDM 2011 (Tanzania)
    .zm-rda-2019 = RDA 2019 (Zambia)
    .mw-lvrm-2020 = LVRM 2020 (Malawi)
    .et-era-2013 = ERA 2013 (Etiopia)
    .ss-mrb-2013 = MRB 2013 drogi gruntowe (Sudan Południowy)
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
    .ss-mrb-2013-short = MRB 2013 drogi gruntowe
    .newer = Tabelę tarcia poprzecznego tego rysunku zapisano w nowszej wersji Steerline.

## STLN LIBRARY: okno biblioteki pojazdów

library =
    .title = Biblioteka pojazdów — wybór bieżącego pojazdu
    .change-title = Biblioteka pojazdów — zmiana pojazdu
    .select = Wybierz pojazd
    .prompt = Wybierz pojazd w oknie dialogowym:
    .no-vehicles = Brak dostępnych pojazdów.
    .category = Kategoria / Norma
    .vehicle = Pojazd
    .view = Widok
    .view-side = Z boku
    .view-plan = Z góry
    .view-3d = 3D
    .dimensions = Wymiary
    .turning-and-configuration = Skręt i konfiguracja
    .overall-length = Długość całkowita
    .width = Szerokość
    .max-width = Szerokość maksymalna
    .wheelbase = Rozstaw osi
    .wheelbase-unit-1 = Rozstaw osi · człon 1
    .front-overhang = Zwis przedni
    .front-overhang-unit-1 = Zwis przedni · człon 1
    .rear-overhang = Zwis tylny
    .rear-overhang-unit-1 = Zwis tylny · człon 1
    .overall-height = Wysokość całkowita
    .height-of-unit = Wysokość · człon { $unit }
    .no-data = Brak danych
    .min-front-axle-radius = Min. promień skrętu osi przedniej
    .outer-tyre-radius = Promień do krawędzi zewnętrznej opony przedniej
    .max-steer = Maks. kąt skrętu kół
    .steering = Układ kierowniczy
    .rear-only = Tylko oś tylna
    .skid-steer = Sterowanie burtowe
    .articulated = Przegub środkowy
    .front-steer-articulated = Koła przednie i przegub
    .outer-front-wheel-radius = Promień do środka zewnętrznego koła przedniego
    .rear-lock = Maks. kąt skrętu kół tylnych
    .max-articulation = Maks. kąt w przegubie
    .variant = Wariant
    .market = Rynek

## Biblioteka: kategorie na liście

category =
    .all = Wszystkie kategorie
    .redevu = Chile — REDEVU
    .red-urban = Chile — autobusy miejskie RED
    .aashto = AASHTO
    .dg2018 = DG-2018
    .es-3-1-ic = Hiszpania — 3.1-IC
    .jp-kozorei = Japonia — Kozorei
    .kr-gujo = Korea — Gujo Gyuchik
    .cn-jtg-d20 = Chiny — JTG D20
    .mx-sct = Meksyk — SCT
    .br-dnit = Brazylia — DNIT
    .au-austroads = Australia — Austroads
    .nz-rts18 = Nowa Zelandia — RTS 18
    .se-vgu = Szwecja — VGU
    .fi-vayla = Finlandia — Väylävirasto
    .pl-wrd31 = Polska — WR-D-31-1
    .no-n100 = Norwegia — N100
    .tw-motc = Tajwan — MOTC
    .dk-vejregler = Dania — Vejregler
    .ca-bc-moti = Kanada (Kolumbia Brytyjska) — BC MoTI
    .hk-tpdm = Hongkong — TPDM
    .ke-rdm = Kenia — RDM 1.3
    .nl-crow = Niderlandy — CROW
    .ss-mrb = Sudan Południowy — MRB
    .lr-mpw = Liberia — MPW
    .sl-slra = Sierra Leone — SLRA
    .ug-urdm = Uganda — URDM
    .et-era = Etiopia — ERA
    .lt-r3601 = Litwa — R 36-01
    .la-rdm = Laos — RDM
    .mw-lvrm = Malawi — LVRM
    .ng-fmw = Nigeria — FMW
    .zm-rda = Zambia — RDA
    .tz-rgdm = Tanzania — RGDM
    .ca-on-mto = Kanada (Ontario) — MTO
    .ca-ab-hgdg = Kanada (Alberta) — HGDG
    .us-ca-hdm = USA (Kalifornia) — HDM
    .ua-hbn = Ukraina — HBN V.2.3-555
    .mz-ane = Mozambik — ANE
    .am-hhshn = Armenia — HHShN 32-01
    .hr-hc = Chorwacja — HC
    .hn-soptravi = Honduras — SOPTRAVI
    .gh-rdg = Ghana — RDG
    .is-vhr = Islandia — Veghönnunarreglur
    .sk-ssc = Słowacja — SSC
    .cz-metodika = Czechy — Metodika 2015
    .za-redbook = Republika Południowej Afryki — Red Book 2000
    .il-hanchayot = Izrael — Hanchayot
    .lv-lvc = Łotwa — LVC
    .ie-dngeo = Irlandia — DN-GEO-03060
    .id-pdgj = Indonezja — PDGJ
    .car = Seryjne — samochody osobowe
    .suv = Seryjne — SUV-y
    .pickup = Seryjne — pick-upy
    .van = Seryjne — furgony
    .truck = Seryjne — samochody ciężarowe
    .tractor = Seryjne — ciągniki siodłowe
    .bus = Seryjne — autobusy
    .motorcycle = Seryjne — motocykle
    .cycles = Seryjne — rowery
    .commercial = Seryjne
    .emergency = Specjalne — ratownictwo
    .fire = Specjalne — straż pożarna
    .port = Specjalne — maszyny portowe
    .heavy-haulage = Specjalne — transport nienormatywny
    .mining = Specjalne — górnictwo
    .mobile-crane = Specjalne — żurawie samojezdne
    .construction = Specjalne — maszyny budowlane
    .custom = Własne

## Nazwy pojazdów: jeden atrybut `vehicle` na każdy identyfikator pojazdu
## (hiszpański odczytuje nazwę z pliku pojazdu). Pojazd bez swoich przyczep
## ma to oznaczenie.

names =
    .uncoupled = { $name } (bez przyczepy)

## Pojazdy z biblioteki, według identyfikatora. Nazwy norm i producentów
## pozostają; wariant w nawiasie się tłumaczy, a podany w nim rynek musi być
## taki sam jak w `market`, który biblioteka pokazuje osobno. Ułamki dziesiętne
## mają przecinek. Pojazdy miarodajne WR-D-31-1 mają nazwy z jego tab. 5.4.1.

vehicle =
    .aashto-a-bus = Autobus przegubowy A-BUS 18,29 m (AASHTO)
    .aashto-bus-12 = Autobus międzymiastowy BUS-12 12,36 m (AASHTO)
    .aashto-bus-14 = Autobus międzymiastowy BUS-14 13,86 m (AASHTO)
    .aashto-city-bus = Autobus miejski CITY-BUS 12,19 m (AASHTO)
    .aashto-mh = Samochód kempingowy MH 9,15 m (AASHTO)
    .aashto-mh-b = Samochód kempingowy z przyczepą podłodziową MH/B 16,16 m (AASHTO)
    .aashto-p = Samochód osobowy P 5,79 m (AASHTO)
    .aashto-p-b = Samochód osobowy z przyczepą podłodziową P/B 12,80 m (AASHTO)
    .aashto-p-t = Samochód osobowy z przyczepą kempingową P/T 14,84 m (AASHTO)
    .aashto-s-bus-11 = Autobus szkolny S-BUS-11 10,91 m (AASHTO)
    .aashto-s-bus-12 = Autobus szkolny S-BUS-12 12,19 m (AASHTO)
    .aashto-su-12 = Samochód ciężarowy trzyosiowy SU-12 12,04 m (AASHTO)
    .aashto-su-9 = Samochód ciężarowy dwuosiowy SU-9 9,14 m (AASHTO)
    .aashto-wb-12 = Ciągnik siodłowy z naczepą WB-12 13,87 m (AASHTO)
    .aashto-wb-19 = Ciągnik siodłowy z naczepą WB-19 21,03 m (AASHTO)
    .aashto-wb-20 = Ciągnik siodłowy z naczepą WB-20 22,40 m (AASHTO)
    .aashto-wb-20d = Ciągnik siodłowy z dwiema naczepami WB-20D 22,04 m (AASHTO)
    .aashto-wb-28d = Ciągnik siodłowy z dwiema naczepami Rocky Mountain WB-28D 29,67 m (AASHTO)
    .aashto-wb-33d = Ciągnik siodłowy z dwiema naczepami Turnpike WB-33D 34,75 m (AASHTO)
    .am-hhshn-automovil = Samochód osobowy 4,90 m (HHShN 32-01)
    .am-hhshn-bus = Autobus trzyosiowy 15,00 m (HHShN 32-01)
    .am-hhshn-camion = Samochód ciężarowy 12,00 m (HHShN 32-01)
    .am-hhshn-camion-remolque = Samochód ciężarowy z przyczepą 19,80 m (HHShN 32-01)
    .am-hhshn-semirremolque = Ciągnik siodłowy z naczepą 16,50 m (HHShN 32-01)
    .au-austroads-automovil = Samochód osobowy 5,20 m (Austroads)
    .au-austroads-automovil-remolque = Samochód osobowy z przyczepą 17,60 m (Austroads)
    .au-austroads-bitren-25 = Ciągnik siodłowy z dwiema naczepami 25,00 m (Austroads)
    .au-austroads-bitren-26 = Ciągnik siodłowy z dwiema naczepami 26,00 m (Austroads)
    .au-austroads-bus-articulado = Autobus przegubowy 19,00 m (Austroads)
    .au-austroads-bus-rigido-largo = Długi autobus jednoczłonowy 14,50 m (Austroads)
    .au-austroads-camion-bus-rigido = Jednoczłonowy samochód ciężarowy lub autobus 12,50 m (Austroads)
    .au-austroads-semirremolque = Ciągnik siodłowy z naczepą 19,00 m (Austroads)
    .au-austroads-semirremolque-largo = Ciągnik siodłowy z długą naczepą 25,00 m (Austroads)
    .au-austroads-tren-tipo-1 = Pociąg drogowy typu I 36,20 m (Austroads)
    .au-austroads-tritren = Ciągnik siodłowy z trzema naczepami 35,40 m (Austroads)
    .au-austroads-vehiculo-servicio = Pojazd obsługi 8,80 m (Austroads)
    .br-dnit-bt7 = Zestaw siedmioosiowy z dwiema naczepami BT7 19,80 m (DNIT)
    .br-dnit-bt9 = Zestaw dziewięcioosiowy z dwiema naczepami BT9 25,00 m (DNIT)
    .br-dnit-btl = Długi zestaw dziewięcioosiowy z dwiema naczepami BTL 30,00 m (DNIT)
    .br-dnit-ca = Ciągnik siodłowy z naczepą CA 18,60 m (DNIT)
    .br-dnit-cg = Ciągnik siodłowy z naczepą do przewozu samochodów CG 22,40 m (DNIT)
    .br-dnit-co = Zwykły samochód ciężarowy lub autobus CO 9,10 m (DNIT)
    .br-dnit-o = Długi autobus miejski O 12,20 m (DNIT)
    .br-dnit-or = Autobus międzymiastowy OR 14,00 m (DNIT)
    .br-dnit-vp = Pojazd lekki VP 5,80 m (DNIT)
    .ca-ab-hgdg-automovil = Samochód osobowy P 5,80 m (HGDG)
    .ca-ab-hgdg-automovil-casa-rodante = Samochód osobowy z przyczepą kempingową Pt 14,90 m (HGDG)
    .ca-ab-hgdg-bitren-wb23 = Ciągnik siodłowy z dwiema naczepami WB-23 25,00 m (HGDG)
    .ca-ab-hgdg-bus-articulado = Autobus przegubowy A-BUS 18,40 m (HGDG)
    .ca-ab-hgdg-bus-interurbano = Autobus międzymiastowy I-BUS 12,20 m (HGDG)
    .ca-ab-hgdg-bus-urbano = Autobus miejski BUS 12,10 m (HGDG)
    .ca-ab-hgdg-camion = Samochód ciężarowy dwuosiowy SU9 9,10 m (HGDG)
    .ca-ab-hgdg-doble-wb28 = Ciągnik siodłowy z dwiema naczepami Rocky Mountain WB-28 31,00 m (HGDG)
    .ca-ab-hgdg-doble-wb36 = Ciągnik siodłowy z dwiema naczepami Turnpike WB-36 38,00 m (HGDG)
    .ca-ab-hgdg-semirremolque-wb12 = Ciągnik siodłowy z naczepą WB-12 15,20 m (HGDG)
    .ca-ab-hgdg-semirremolque-wb15 = Ciągnik siodłowy z naczepą WB-15 16,70 m (HGDG)
    .ca-ab-hgdg-semirremolque-wb17 = Ciągnik siodłowy z naczepą WB-17 19,50 m (HGDG)
    .ca-ab-hgdg-semirremolque-wb21 = Ciągnik siodłowy z naczepą WB-21 25,00 m (HGDG)
    .ca-ab-hgdg-tracto-maderero = Ciągnik siodłowy do przewozu drewna z wózkiem jeep i przyczepą dłużycową LOG 30,50 m (HGDG)
    .ca-ab-hgdg-triple-wb33 = Ciągnik siodłowy z trzema naczepami WB-33 35,00 m (HGDG)
    .ca-bc-camion-maderero = Samochód do przewozu drewna z przyczepą LG3 21,78 m (BC MoTI)
    .ca-bc-doble-rmd31 = Ciągnik siodłowy z dwiema naczepami Rocky Mountain RMD31 31,00 m (BC MoTI)
    .ca-bc-doble-rmd32 = Ciągnik siodłowy z dwiema naczepami Rocky Mountain RMD32 32,00 m (BC MoTI)
    .ca-bc-doble-tpd41 = Ciągnik siodłowy z dwiema naczepami Turnpike TPD41 40,97 m (BC MoTI)
    .ca-bc-semirremolque-wb15 = Ciągnik siodłowy z naczepą WB-15 19,55 m (BC MoTI)
    .ca-bc-semirremolque-wb24 = Ciągnik siodłowy z naczepą WB-24 34,70 m (BC MoTI)
    .ca-bc-tracto-maderero = Ciągnik siodłowy do przewozu drewna z wózkiem jeep i przyczepą dłużycową LG5 22,67 m (BC MoTI)
    .ca-on-mto-bus = Autobus międzymiastowy B-12 12,20 m (MTO)
    .ca-on-mto-doble-lcv = Ciągnik siodłowy z dwiema naczepami Turnpike LCV 40,00 m (MTO)
    .ca-on-mto-semirremolque-wb15 = Ciągnik siodłowy z naczepą WB-15 16,80 m (MTO)
    .ca-on-mto-semirremolque-wb175 = Ciągnik siodłowy z naczepą WB-17,5 19,50 m (MTO)
    .ca-on-mto-semirremolque-wb205 = Ciągnik siodłowy z naczepą WB-20,5 22,30 m (MTO)
    .cn-jtg-d20-bus-articulado = Autobus przegubowy 18,00 m (JTG D20)
    .cn-jtg-d20-camion = Samochód ciężarowy 12,00 m (JTG D20)
    .cn-jtg-d20-turismo = Samochód osobowy 6,00 m (JTG D20)
    .cz-metodika-automovil = Samochód osobowy O1 4,74 m (Metodika 2015)
    .cz-metodika-bus-3-ejes = Autobus trzyosiowy BUS15 14,95 m (Metodika 2015)
    .cz-metodika-camion = Samochód ciężarowy N2 10,10 m (Metodika 2015)
    .cz-metodika-semirremolque = Ciągnik siodłowy z naczepą NS 16,50 m (Metodika 2015)
    .dg2018-b2 = Autobus dwuosiowy B2 13,20 m (DG-2018)
    .dg2018-b3-1 = Autobus trzyosiowy B3-1 14,00 m (DG-2018)
    .dg2018-b4-1 = Autobus czteroosiowy B4-1 15,00 m (DG-2018)
    .dg2018-ba-1 = Autobus przegubowy BA-1 18,30 m (DG-2018)
    .dg2018-c2r1 = Samochód ciężarowy z przyczepą C2R1 23,00 m (DG-2018)
    .dg2018-t2s1 = Ciągnik siodłowy z naczepą T2S1 20,50 m (DG-2018)
    .dg2018-t3s2s1s2 = Ciągnik siodłowy z naczepą i przyczepą T3S2S1S2 23,00 m (DG-2018)
    .dg2018-t3s2s2 = Ciągnik siodłowy z dwiema naczepami T3S2S2 23,00 m (DG-2018)
    .dg2018-t3s3 = Ciągnik siodłowy z naczepą T3S3 20,50 m (DG-2018)
    .dk-vr-automovil = Samochód osobowy 4,80 m (Vejregler)
    .dk-vr-bus-12 = Autobus 12,00 m (Vejregler)
    .dk-vr-bus-13 = Autobus trzyosiowy 13,70 m (Vejregler)
    .dk-vr-bus-15 = Autobus trzyosiowy 15,00 m (Vejregler)
    .dk-vr-bus-biarticulado = Autobus dwuprzegubowy 25,00 m (Vejregler)
    .dk-vr-camion = Samochód ciężarowy 12,00 m (Vejregler)
    .dk-vr-camion-recolector = Śmieciarka 9,62 m (Vejregler)
    .dk-vr-camion-remolque = Samochód ciężarowy z przyczepą 18,75 m (Vejregler)
    .dk-vr-casa-rodante = Samochód kempingowy 7,50 m (Vejregler)
    .dk-vr-semirremolque = Ciągnik siodłowy z naczepą 16,50 m (Vejregler)
    .dk-vr-tractor-barredor = Ciągnik z zamiatarką i przyczepą 6,86 m (Vejregler)
    .dk-vr-transporte-especial = Ciągnik siodłowy z naczepą specjalną 22,00 m (Vejregler)
    .dk-vr-tren-modular = Zestaw modułowy z dwiema naczepami 25,18 m (Vejregler)
    .es31ic-autobus-articulado = Autobus przegubowy 18,75 m (3.1-IC)
    .es31ic-autobus-rigido = Autobus jednoczłonowy trzyosiowy 15,00 m (3.1-IC)
    .es31ic-camion-ligero = Lekki samochód ciężarowy 10,55 m (3.1-IC)
    .es31ic-furgon = Furgon 6,35 m (3.1-IC)
    .es31ic-tren-de-carretera = Samochód ciężarowy z przyczepą 18,75 m (3.1-IC)
    .es31ic-turismo = Samochód osobowy 4,80 m (3.1-IC)
    .es31ic-vehiculo-articulado = Ciągnik siodłowy z naczepą 16,50 m (3.1-IC)
    .et-era-bus = Autobus DV3 12,10 m (ERA)
    .et-era-camion = Samochód ciężarowy DV2 11,00 m (ERA)
    .et-era-semirremolque = Ciągnik siodłowy z naczepą DV4 15,00 m (ERA)
    .et-era-utilitario = Samochód terenowy 4×4 DV1 5,80 m (ERA)
    .fi-vayla-automovil = Samochód osobowy 5,00 m (Väylävirasto)
    .fi-vayla-bus = Autobus 13,50 m (Väylävirasto)
    .fi-vayla-camion = Samochód ciężarowy 8,00 m (Väylävirasto)
    .fi-vayla-camion-remolque = Samochód ciężarowy z przyczepą 30,60 m (Väylävirasto)
    .fi-vayla-semirremolque-remolque = Ciągnik siodłowy z naczepą i przyczepą 34,50 m (Väylävirasto)
    .fi-vayla-tren-modular = Zestaw modułowy: samochód ciężarowy z przyczepą 25,25 m (Väylävirasto)
    .ficha-ambulancia-sprinter-419 = Mercedes-Benz Sprinter 419 CDI · ambulans L3H2 (wersja międzynarodowa)
    .ficha-automovil-toyota-auris = Toyota Auris T2 · koła 15-calowe (Wielka Brytania)
    .ficha-automovil-toyota-aygo-x = Toyota Aygo X 1,0 · koła 17-calowe (Wielka Brytania)
    .ficha-automovil-toyota-corolla-hatch-2023 = Toyota Corolla Hatchback 2023 · koła 16-calowe (Wielka Brytania)
    .ficha-automovil-toyota-corolla-touring-2023 = Toyota Corolla Touring Sports 2023 · koła 16-calowe (Wielka Brytania)
    .ficha-automovil-toyota-gt86-2017 = Toyota GT86 2017 · koła 17-calowe (Europa)
    .ficha-automovil-toyota-prius-2021 = Toyota Prius 2021 · koła 15-calowe (Wielka Brytania)
    .ficha-automovil-toyota-yaris-2022 = Toyota Yaris Hybrid 2022 · koła 16-calowe (Wielka Brytania)
    .ficha-barredora-schmidt-swingo-200 = Schmidt Swingo 200+ · 2 szczotki (wersja międzynarodowa)
    .ficha-bicicleta = Rower
    .ficha-bomberos-rosenbauer-l32a-xs = Rosenbauer L32A-XS · drabina 32 m na MB Econic 2635 L 6×2/4 ENA (wersja międzynarodowa)
    .ficha-bomberos-unimog-u5023-varus = Mercedes-Benz Unimog U 5023 · Schlingmann VARUS TLF-W (zwisy szacunkowe)
    .ficha-bus-alexander-dennis-enviro200-108 = Alexander Dennis Enviro200 · 10,8 m (Wielka Brytania)
    .ficha-bus-alexander-dennis-enviro200-89 = Alexander Dennis Enviro200 · 8,9 m (Wielka Brytania)
    .ficha-bus-alexander-dennis-enviro400-115 = Alexander Dennis Enviro400 · piętrowy 11,5 m (Wielka Brytania)
    .ficha-bus-alexander-dennis-enviro400ev = Alexander Dennis Enviro400EV · piętrowy 11,1 m (Wielka Brytania)
    .ficha-bus-alexander-dennis-enviro400ev-londres = Alexander Dennis Enviro400EV · piętrowy 10,5 m, Londyn (Wielka Brytania)
    .ficha-bus-bluebus-12 = Bluebus 12 m (Francja)
    .ficha-bus-eletra-basico-piso-alto = Eletra e-Bus Básico Piso Alto (Brazylia)
    .ficha-bus-eletra-basico-piso-baixo = Eletra e-Bus Básico Piso Baixo (Brazylia)
    .ficha-bus-eletra-escolar = Eletra e-Bus Escolar (Brazylia)
    .ficha-bus-fuso-aero-star-mp38fkfw = Mitsubishi Fuso Aero Star · 2PG-MP38FKFW, rozstaw osi 4,995 m (Japonia)
    .ficha-bus-fuso-aero-star-mp38fmfw = Mitsubishi Fuso Aero Star · 2PG-MP38FMFW, rozstaw osi 5,55 m (Japonia)
    .ficha-bus-fuso-rosa-lwb-standard = Fuso Rosa LWB Standard · rozstaw osi 4,55 m (Australia)
    .ficha-bus-fuso-rosa-swb-22 = Fuso Rosa SWB Deluxe · 22 miejsca (Australia)
    .ficha-bus-heuliez-gx-337-elec = Heuliez GX 337 ELEC (Francja)
    .ficha-bus-heuliez-gx-437-elec = Heuliez GX 437 ELEC (Francja)
    .ficha-bus-irizar-ie-bus-12 = Irizar ie bus 12 m (wersja międzynarodowa)
    .ficha-bus-irizar-ie-tram-12 = Irizar ie tram 12 m (wersja międzynarodowa)
    .ficha-bus-irizar-ie-tram-18 = Irizar ie tram 18 m (wersja międzynarodowa)
    .ficha-bus-isuzu-erga-ev-lv828l1 = Isuzu Erga EV · ZAC-LV828L1 (Japonia)
    .ficha-bus-isuzu-erga-lv290n5 = Isuzu Erga · 2WG-LV290N5, rozstaw osi 5,3 m (Japonia)
    .ficha-bus-isuzu-erga-lv290q5 = Isuzu Erga · 2WG-LV290Q5, rozstaw osi 6,0 m (Japonia)
    .ficha-bus-isuzu-erga-mio-lr290j6 = Isuzu Erga Mio · 2WG-LR290J6 (Japonia)
    .ficha-bus-iveco-urbanway-12-gnc = IVECO Urbanway 12 m CNG (Francja)
    .ficha-bus-iveco-urbanway-18-gnc = IVECO Urbanway 18 m CNG (Francja)
    .ficha-bus-marcopolo-paradiso-1800dd = Marcopolo Paradiso G8 1800 DD · autobus piętrowy 15 m 8×2 (wersja międzynarodowa)
    .ficha-bus-menarini-citymood-10 = Menarini Citymood 10 (Włochy)
    .ficha-bus-menarini-citymood-12 = Menarini Citymood 12 (Włochy)
    .ficha-bus-menarini-citymood-12e = Menarini Citymood 12e (Włochy)
    .ficha-bus-menarini-citymood-18 = Menarini Citymood 18 (wersja międzynarodowa)
    .ficha-bus-mercedes-benz-citaro-k = Mercedes-Benz Citaro K (Wielka Brytania)
    .ficha-bus-mercedes-benz-ecitaro = Mercedes-Benz eCitaro (wersja międzynarodowa)
    .ficha-bus-mercedes-benz-ecitaro-g = Mercedes-Benz eCitaro G (wersja międzynarodowa)
    .ficha-bus-toyota-sora-yv828la = Toyota SORA · ZBC-YV828LA (Japonia)
    .ficha-bus-volvo-7900-electric-articulated-18 = Volvo 7900 Electric Articulated · 18,0 m (wersja międzynarodowa)
    .ficha-bus-volvo-access-euro-6 = Volvo Access Euro 6 (Meksyk)
    .ficha-bus-volvo-procity-euro-6 = Volvo Procity Euro 6 (Meksyk)
    .ficha-bus-wrightbus-new-routemaster = Wrightbus New Routemaster · piętrowy 11,2 m, Londyn (Wielka Brytania)
    .ficha-bus-wrightbus-streetdeck-106 = Wrightbus StreetDeck Ultroliner · piętrowy 10,6 m, Londyn (Wielka Brytania)
    .ficha-camabaja-tracto-fontaine-55t = Kenworth T880 6×4 + trzyosiowa naczepa niskopodwoziowa Fontaine Magnitude 55H (USA)
    .ficha-camion-hino-300-616-tolva-2525 = Hino 300 616 krótka wywrotka · rozstaw osi 2,525 m (Australia)
    .ficha-camion-hino-300-717-tolva = Hino 300 717 szeroka wywrotka · rozstaw osi 3,43 m (Australia)
    .ficha-camion-mixer-arocs-3236 = Mercedes-Benz Arocs 3236 B 8×4/4 · betoniarka Liebherr HTM 905 (wersja międzynarodowa)
    .ficha-camion-recolector-econic-faun = Mercedes-Benz Econic 2630 L 6×2/4 ENA · śmieciarka FAUN Variopress 22 m³ (Niemcy)
    .ficha-cargador-cat-950gc = Caterpillar 950 GC · przegubowa ładowarka kołowa (wersja międzynarodowa)
    .ficha-dumper-cat-745 = Caterpillar 745 · wozidło przegubowe 6×6 (wersja międzynarodowa)
    .ficha-excavadora-cat-320 = Caterpillar 320 · gąsienicowa koparka hydrauliczna (wersja międzynarodowa)
    .ficha-furgon-iveco-daily-42s-3520-2026 = IVECO Daily 42S Van 2026 · rozstaw osi 3,52 m (Australia)
    .ficha-furgon-iveco-daily-42s-4100-2026 = IVECO Daily 42S Van 2026 · rozstaw osi 4,10 m (Australia)
    .ficha-grua-tadano-gr-500exl = Tadano GR-500EXL · wysięgnik wsunięty (wersja międzynarodowa)
    .ficha-horquilla-linde-h25d = Linde H25 D · seria 1202 (wersja międzynarodowa)
    .ficha-manipulador-manitou-mt-625-h = Manitou MT 625 H · ładowarka teleskopowa (wersja międzynarodowa)
    .ficha-minero-cat-777-05 = Cat 777 (05) · skrzynia Dual Slope (Australia)
    .ficha-minero-cat-798-ac = Cat 798 AC · wersja standardowa z deflektorami (Indonezja)
    .ficha-minero-epiroc-st14 = Epiroc Scooptram ST14 · podziemna ładowarka górnicza LHD (wersja międzynarodowa)
    .ficha-minicargador-bobcat-s650 = Bobcat S650 · ładowarka o sterowaniu burtowym (wersja międzynarodowa)
    .ficha-moto-honda-crf250l = Honda CRF250L · JBK-MD38 (Japonia)
    .ficha-moto-honda-pcx160 = Honda PCX160 · 8BK-KF47 (Japonia)
    .ficha-moto-yamaha-mt03 = Yamaha New MT-03 (Chile)
    .ficha-motoniveladora-cat-140 = Caterpillar 140 · równiarka samobieżna (wersja międzynarodowa)
    .ficha-pickup-ford-f150-xl-2024 = Ford F-150 XL Regular Cab 2024 · skrzynia ładunkowa 6,5 stopy (Stany Zjednoczone)
    .ficha-pickup-toyota-hilux-hl3 = Toyota Hilux HL3 4×4 podwójna kabina · koła 15-calowe (Wielka Brytania)
    .ficha-portuario-kalmar-drg450 = Kalmar DRG450-60S5 · reach stacker z kontenerem ISO 40' (wersja międzynarodowa)
    .ficha-retroexcavadora-case-580n-s2 = CASE 580N Series 2 · 4×4 (Ameryka Łacińska)
    .ficha-retroexcavadora-deere-310sl = John Deere 310SL · MFWD (wersja międzynarodowa)
    .ficha-rodillo-dynapac-cc1400-vi = Dynapac CC1400 VI · walec tandemowy (wersja międzynarodowa)
    .ficha-sedan-toyota-camry-2002 = Toyota Camry 2,4 VVT-i · model 2002 (Wielka Brytania)
    .ficha-suv-toyota-chr-2024 = Toyota C-HR 1,8 Hybrid 2024 · koła 17-calowe (Wielka Brytania)
    .ficha-suv-toyota-highlander-2021 = Toyota Highlander Hybrid 2021 · koła 20-calowe (Wielka Brytania)
    .ficha-suv-toyota-land-cruiser-48v-2026 = Toyota Land Cruiser 48V Invincible 2026 (Wielka Brytania)
    .ficha-suv-toyota-rav4-hybrid = Toyota RAV4 Hybrid · koła 17-calowe (Wielka Brytania)
    .ficha-tracto-hino-ss-2848 = Hino 700 SS 2848 6×4 · rozstaw osi 3,988 m (Australia)
    .ficha-triciclo-honda-gyro-canopy = Honda Gyro Canopy · 2BH-TA03 (Japonia)
    .gh-rdg-automovil = Samochód osobowy S-5 4,70 m (RDG)
    .gh-rdg-bus-12 = Autobus L-12 12,10 m (RDG)
    .gh-rdg-camion-12 = Samochód ciężarowy L-12 12,10 m (RDG)
    .gh-rdg-camion-9 = Samochód ciężarowy L-9 9,10 m (RDG)
    .gh-rdg-furgon = Furgon M-6 6,00 m (RDG)
    .gh-rdg-semirremolque-17 = Ciągnik siodłowy z naczepą T-17 16,50 m (RDG)
    .gh-rdg-semirremolque-21 = Ciągnik siodłowy z naczepą T-21 21,00 m (RDG)
    .hk-tpdm-automovil = Samochód osobowy 4,57 m (TPDM)
    .hk-tpdm-automovil-grande = Duży samochód osobowy 5,49 m (TPDM)
    .hk-tpdm-bomberos = Pojazd pożarniczy z podnośnikiem 11,80 m (TPDM)
    .hk-tpdm-bus-12 = Autobus piętrowy 12,00 m (TPDM)
    .hk-tpdm-bus-fleetline = Autobus piętrowy 10,01 m (TPDM)
    .hk-tpdm-bus-ligero = Minibus 6,99 m (TPDM)
    .hk-tpdm-bus-metro = Autobus piętrowy 11,45 m (TPDM)
    .hk-tpdm-bus-turismo-austin = Autobus turystyczny 9,15 m (TPDM)
    .hk-tpdm-bus-turismo-bedford = Autobus turystyczny 9,09 m (TPDM)
    .hk-tpdm-camion-reparto = Dostawczy samochód ciężarowy 7,63 m (TPDM)
    .hk-tpdm-contenedor = Ciągnik siodłowy z naczepą kontenerową 16,00 m (TPDM)
    .hn-soptravi-automovil = Samochód osobowy Ap 5,80 m (SOPTRAVI)
    .hn-soptravi-bus = Autobus B 9,10 m (SOPTRAVI)
    .hn-soptravi-semirremolque-t2-s2 = Ciągnik siodłowy z naczepą T2-S2 16,00 m (SOPTRAVI)
    .hn-soptravi-semirremolque-t3-s2 = Ciągnik siodłowy z naczepą T3-S2 17,90 m (SOPTRAVI)
    .hr-hc-camion-remolque = Samochód ciężarowy z przyczepą 18,75 m (HC)
    .hr-hc-camion-remolque-ejes-centrales = Samochód ciężarowy z przyczepą z osią centralną 18,75 m (HC)
    .hr-hc-semirremolque = Ciągnik siodłowy z naczepą 16,50 m (HC)
    .id-pdgj-automovil = Samochód osobowy 4,19 m (PDGJ)
    .id-pdgj-bomberos-2-ejes = Pojazd pożarniczy 7,73 m (PDGJ)
    .id-pdgj-bomberos-3-ejes = Pojazd pożarniczy 9,93 m (PDGJ)
    .id-pdgj-bus-12 = Autobus 12,10 m (PDGJ)
    .id-pdgj-bus-7 = Autobus 7,26 m (PDGJ)
    .id-pdgj-bus-8 = Autobus 7,68 m (PDGJ)
    .id-pdgj-bus-urbano-12 = Autobus miejski 11,95 m (PDGJ)
    .id-pdgj-bus-urbano-7 = Autobus miejski 7,30 m (PDGJ)
    .id-pdgj-camion-12 = Samochód ciężarowy dwuosiowy 11,95 m (PDGJ)
    .id-pdgj-camion-3-ejes = Samochód ciężarowy trzyosiowy 11,95 m (PDGJ)
    .id-pdgj-camion-8 = Samochód ciężarowy dwuosiowy 7,60 m (PDGJ)
    .id-pdgj-camion-9 = Samochód ciężarowy dwuosiowy 8,85 m (PDGJ)
    .id-pdgj-minibus-5 = Minibus 5,38 m (PDGJ)
    .id-pdgj-minibus-6 = Minibus 6,17 m (PDGJ)
    .id-pdgj-semirremolque-4-ejes = Zestaw czteroosiowy z naczepą 16,20 m (PDGJ)
    .id-pdgj-semirremolque-6-ejes = Zestaw sześcioosiowy z naczepą 16,40 m (PDGJ)
    .ie-dngeo-automovil = Samochód osobowy 4,22 m (DN-GEO-03060)
    .ie-dngeo-bus = Autobus 12,00 m (DN-GEO-03060)
    .ie-dngeo-bus-articulado = Autobus przegubowy 17,87 m (DN-GEO-03060)
    .ie-dngeo-camion = Samochód ciężarowy 11,00 m (DN-GEO-03060)
    .ie-dngeo-camion-remolque = Samochód ciężarowy z przyczepą 18,75 m (DN-GEO-03060)
    .ie-dngeo-semirremolque = Ciągnik siodłowy z naczepą 16,48 m (DN-GEO-03060)
    .il-hanchayot-automovil = Samochód osobowy P 5,00 m (Hanchayot)
    .il-hanchayot-bus = Autobus miejski BUS 12,00 m (Hanchayot)
    .il-hanchayot-bus-articulado = Autobus przegubowy A-BUS 17,95 m (Hanchayot)
    .il-hanchayot-bus-articulado-largo = Autobus przegubowy BRT 18,75 m (Hanchayot)
    .il-hanchayot-camion = Samochód ciężarowy SU 9,00 m (Hanchayot)
    .il-hanchayot-camion-remolque = Samochód ciężarowy z przyczepą WB-15 18,75 m (Hanchayot)
    .il-hanchayot-semirremolque-wb12 = Ciągnik siodłowy z naczepą WB-12 14,10 m (Hanchayot)
    .il-hanchayot-semirremolque-wb15 = Ciągnik siodłowy z naczepą WB-15 17,60 m (Hanchayot)
    .il-hanchayot-vehiculo-servicio = Pojazd obsługi SV 9,50 m (Hanchayot)
    .is-vhr-automovil = Samochód osobowy 4,80 m (Veghönnunarreglur)
    .is-vhr-bus-3-ejes = Autobus trzyosiowy 15,00 m (Veghönnunarreglur)
    .is-vhr-bus-articulado = Autobus przegubowy 18,00 m (Veghönnunarreglur)
    .is-vhr-camion = Samochód ciężarowy 12,00 m (Veghönnunarreglur)
    .is-vhr-camion-pequeno = Mały samochód ciężarowy 8,00 m (Veghönnunarreglur)
    .is-vhr-camion-remolque-22 = Samochód ciężarowy z przyczepą 22,00 m (Veghönnunarreglur)
    .is-vhr-camion-remolque-25 = Samochód ciężarowy z przyczepą 25,25 m (Veghönnunarreglur)
    .is-vhr-semirremolque-16 = Ciągnik siodłowy z naczepą 16,50 m (Veghönnunarreglur)
    .is-vhr-semirremolque-18 = Ciągnik siodłowy z naczepą 18,75 m (Veghönnunarreglur)
    .jp-kozorei-camion = Samochód ciężarowy 12,00 m (Kozorei)
    .jp-kozorei-semirremolque = Ciągnik siodłowy z naczepą 16,50 m (Kozorei)
    .jp-kozorei-turismo = Samochód osobowy 4,70 m (Kozorei)
    .jp-kozorei-vehiculo-pequeno = Mały pojazd 6,00 m (Kozorei)
    .ke-rdm-bus = Autobus DV2 12,30 m (RDM 1.3)
    .ke-rdm-bus-articulado = Autobus przegubowy DV3 18,30 m (RDM 1.3)
    .ke-rdm-camion = Samochód ciężarowy DV4 11,00 m (RDM 1.3)
    .ke-rdm-camion-remolque = Samochód ciężarowy z przyczepą DV7 22,00 m (RDM 1.3)
    .ke-rdm-interlink = Ciągnik siodłowy z dwiema naczepami interlink DV8 22,00 m (RDM 1.3)
    .ke-rdm-semirremolque-15 = Ciągnik siodłowy z naczepą DV5 15,00 m (RDM 1.3)
    .ke-rdm-semirremolque-18 = Ciągnik siodłowy z naczepą DV6 18,50 m (RDM 1.3)
    .ke-rdm-semirremolque-22 = Ciągnik siodłowy z naczepą DV9 22,00 m (RDM 1.3)
    .ke-rdm-utilitario = Samochód terenowy 4×4 DV1 5,80 m (RDM 1.3)
    .kr-gujo-camion = Samochód ciężarowy trzyosiowy 13,00 m (Gujo Gyuchik)
    .kr-gujo-semirremolque = Zestaw czteroosiowy z naczepą 16,70 m (Gujo Gyuchik)
    .kr-gujo-turismo = Samochód osobowy 4,70 m (Gujo Gyuchik)
    .kr-gujo-vehiculo-pequeno = Mały pojazd 6,00 m (Gujo Gyuchik)
    .la-rdm-bus-3-ejes = Autobus trzyosiowy B12 12,20 m (RDM Laos)
    .la-rdm-camion = Samochód ciężarowy lub autobus SU 9,10 m (RDM Laos)
    .la-rdm-semirremolque-wb12 = Ciągnik siodłowy z naczepą WB12 15,20 m (RDM Laos)
    .la-rdm-semirremolque-wb15 = Ciągnik siodłowy z naczepą WB15 16,70 m (RDM Laos)
    .lr-mpw-bus = Autobus 12,20 m (MPW)
    .lr-mpw-camion = Samochód ciężarowy 11,00 m (MPW)
    .lt-r3601-automovil = Samochód osobowy 4,70 m (R 36-01)
    .lt-r3601-bus-2-pisos = Autobus piętrowy 12,00 m (R 36-01)
    .lt-r3601-bus-articulado = Autobus przegubowy 17,40 m (R 36-01)
    .lt-r3601-bus-turismo = Autobus turystyczny 12,00 m (R 36-01)
    .lt-r3601-bus-urbano = Autobus miejski 11,48 m (R 36-01)
    .lt-r3601-camion-3-ejes = Samochód ciężarowy trzyosiowy 9,50 m (R 36-01)
    .lt-r3601-camion-remolque = Samochód ciężarowy z przyczepą 18,00 m (R 36-01)
    .lt-r3601-furgon = Furgon 6,00 m (R 36-01)
    .lt-r3601-recolector-2-ejes = Śmieciarka dwuosiowa 7,64 m (R 36-01)
    .lt-r3601-recolector-3-ejes = Śmieciarka trzyosiowa 9,45 m (R 36-01)
    .lt-r3601-semirremolque = Ciągnik siodłowy z naczepą 15,39 m (R 36-01)
    .lv-lvc-automovil = Samochód osobowy 4,88 m (LVC)
    .lv-lvc-bus-12 = Autobus dwuosiowy 12,00 m (LVC)
    .lv-lvc-bus-13 = Autobus trzyosiowy 13,70 m (LVC)
    .lv-lvc-bus-15 = Autobus trzyosiowy 14,95 m (LVC)
    .lv-lvc-bus-articulado = Autobus przegubowy 18,00 m (LVC)
    .lv-lvc-camion-2-ejes = Samochód ciężarowy dwuosiowy 9,22 m (LVC)
    .lv-lvc-camion-3-ejes = Samochód ciężarowy trzyosiowy 9,70 m (LVC)
    .lv-lvc-camion-recolector = Śmieciarka 9,90 m (LVC)
    .lv-lvc-camion-remolque = Samochód ciężarowy z przyczepą 18,75 m (LVC)
    .lv-lvc-furgon = Furgon 6,84 m (LVC)
    .lv-lvc-semirremolque = Ciągnik siodłowy z naczepą 16,50 m (LVC)
    .mercedes-benz-o500u = Mercedes-Benz O 500 U
    .mw-lvrm-automovil = Samochód osobowy DV1 5,00 m (LVRM)
    .mw-lvrm-bus = Autobus DV4 12,30 m (LVRM)
    .mw-lvrm-camion = Samochód ciężarowy DV3 9,10 m (LVRM)
    .mx-sct-c = Samochód ciężarowy trzyosiowy C 12,50 m (SCT)
    .mx-sct-de-1890 = Ciągnik siodłowy z naczepą DE-1890 20,88 m (SCT)
    .mx-sct-de-1980 = Ciągnik siodłowy z naczepą DE-1980 22,41 m (SCT)
    .mx-sct-de-2545 = Ciągnik siodłowy z naczepą i przyczepą DE-2545 27,40 m (SCT)
    .mx-sct-de-2970 = Ciągnik siodłowy z naczepą i przyczepą DE-2970 31,66 m (SCT)
    .mz-ane-bus = Autobus DV3 12,10 m (ANE)
    .mz-ane-camion = Samochód ciężarowy DV2 11,00 m (ANE)
    .mz-ane-semirremolque = Ciągnik siodłowy z naczepą DV4 15,00 m (ANE)
    .mz-ane-utilitario = Samochód terenowy 4×4 DV1 5,80 m (ANE)
    .ng-fmw-automovil = Samochód osobowy 4,80 m (FMW)
    .ng-fmw-bus = Autobus 12,30 m (FMW)
    .ng-fmw-camion = Samochód ciężarowy 9,10 m (FMW)
    .ng-fmw-semirremolque = Ciągnik siodłowy z naczepą WB-15 17,00 m (FMW)
    .nl-crow-ambulancia = Ambulans 6,27 m (CROW)
    .nl-crow-automovil = Samochód osobowy 4,88 m (CROW)
    .nl-crow-automovil-bote = Samochód osobowy z przyczepą podłodziową 12,88 m (CROW)
    .nl-crow-automovil-caballos = Samochód osobowy z przyczepą do przewozu koni 8,38 m (CROW)
    .nl-crow-automovil-remolque = Samochód osobowy z przyczepą furgonową 10,88 m (CROW)
    .nl-crow-bomberos = Pojazd pożarniczy 12,00 m (CROW)
    .nl-crow-bus-2-ejes = Autobus dwuosiowy 12,02 m (CROW)
    .nl-crow-bus-3-ejes = Autobus trzyosiowy 15,00 m (CROW)
    .nl-crow-bus-articulado = Autobus przegubowy 18,75 m (CROW)
    .nl-crow-camion = Samochód ciężarowy 12,00 m (CROW)
    .nl-crow-camion-remolque = Samochód ciężarowy z przyczepą 19,25 m (CROW)
    .nl-crow-camion-rescate = Pojazd pomocy drogowej 12,00 m (CROW)
    .nl-crow-casa-rodante = Samochód kempingowy 10,00 m (CROW)
    .nl-crow-cosechadora = Kombajn zbożowy 12,00 m (CROW)
    .nl-crow-scooter-movilidad = Skuter inwalidzki 1,32 m (CROW)
    .nl-crow-semirremolque = Ciągnik siodłowy z naczepą 16,50 m (CROW)
    .nl-crow-tractor-agricola = Ciągnik rolniczy z przyczepą 18,00 m (CROW)
    .no-n100-automovil = Samochód osobowy 4,80 m (N100)
    .no-n100-bus-3-ejes = Autobus trzyosiowy 15,00 m (N100)
    .no-n100-camion = Samochód ciężarowy 12,00 m (N100)
    .no-n100-camion-pequeno = Mały samochód ciężarowy 8,00 m (N100)
    .no-n100-camion-remolque = Samochód ciężarowy z przyczepą 22,00 m (N100)
    .no-n100-tren-modular = Zestaw modułowy z dwiema naczepami 25,25 m (N100)
    .nz-rts18-bus-turismo = Autobus turystyczny 12,60 m (RTS 18)
    .nz-rts18-camion-grande = Duży samochód ciężarowy bez przyczepy 11,50 m (RTS 18)
    .nz-rts18-camion-mediano = Średni samochód ciężarowy bez przyczepy 8,00 m (RTS 18)
    .nz-rts18-semirremolque = Ciągnik siodłowy z naczepą 17,90 m (RTS 18)
    .pl-wrd31-automovil = Pojazd osobowy 5,10 m (WR-D-31-1)
    .pl-wrd31-bus-2-ejes = Autobus dwuosiowy 13,50 m (WR-D-31-1)
    .pl-wrd31-bus-3-ejes = Autobus trzyosiowy 15,00 m (WR-D-31-1)
    .pl-wrd31-bus-articulado = Autobus przegubowy 18,75 m (WR-D-31-1)
    .pl-wrd31-camion = Pojazd ciężarowy bez przyczepy 12,00 m (WR-D-31-1)
    .pl-wrd31-camion-municipal = Pojazd komunalny (np. śmieciarka) 9,90 m (WR-D-31-1)
    .pl-wrd31-camion-remolque = Pojazd ciężarowy z przyczepą 18,75 m (WR-D-31-1)
    .pl-wrd31-semirremolque = Pojazd ciężarowy z naczepą 16,50 m (WR-D-31-1)
    .pl-wrd31-tractor-agricola = Ciągnik rolniczy z dwiema przyczepami 22,00 m (WR-D-31-1)
    .redevu-auto-468 = Samochód osobowy 4,68 m (REDEVU)
    .redevu-auto-579 = Samochód osobowy 5,79 m (REDEVU)
    .redevu-bus-articulado-clase-c = Autobus przegubowy klasy C 18,29 m (REDEVU)
    .redevu-bus-clase-a = Autobus klasy A 10,91 m (REDEVU)
    .redevu-bus-clase-b = Autobus klasy B 13,72 m, podwójna oś tylna (REDEVU)
    .redevu-bus-interurbano = Autobus międzymiastowy 12,20 m (REDEVU)
    .redevu-camion-2-ejes = Samochód ciężarowy dwuosiowy 9,15 m (REDEVU)
    .redevu-tracto-semirremolque = Ciągnik siodłowy z naczepą 16,70 m (REDEVU)
    .se-vgu-automovil = Samochód osobowy 4,90 m (VGU)
    .se-vgu-automovil-casa-rodante = Samochód osobowy z przyczepą kempingową 13,30 m (VGU)
    .se-vgu-bomberos-escala = Pojazd pożarniczy z drabiną 14,30 m (VGU)
    .se-vgu-bus-3-ejes = Autobus trzyosiowy 15,00 m (VGU)
    .se-vgu-bus-3-ejes-direccional = Autobus trzyosiowy z kierowaną osią tylną 15,00 m (VGU)
    .se-vgu-bus-articulado = Autobus przegubowy 18,00 m (VGU)
    .se-vgu-bus-largo = Długi autobus 13,00 m (VGU)
    .se-vgu-bus-urbano = Autobus miejski 12,00 m (VGU)
    .se-vgu-cama-baja = Ciągnik siodłowy z naczepą niskopodwoziową 19,00 m (VGU)
    .se-vgu-camion-cisterna = Cysterna lub śmieciarka 9,40 m (VGU)
    .se-vgu-camion-forestal = Samochód do przewozu drewna z przyczepą 24,00 m (VGU)
    .se-vgu-camion-pesado = Ciężki samochód ciężarowy 12,00 m (VGU)
    .se-vgu-minibus = Minibus 7,00 m (VGU)
    .se-vgu-quitanieves = Samochód ciężarowy z pługiem śnieżnym 10,95 m (VGU)
    .se-vgu-semirremolque = Ciągnik siodłowy z naczepą 16,00 m (VGU)
    .se-vgu-tractor-agricola = Ciągnik rolniczy z przyczepą 13,30 m (VGU)
    .se-vgu-tren-modular-25 = Zestaw modułowy: samochód ciężarowy z przyczepą 25,25 m (VGU)
    .se-vgu-tren-modular-34 = Zestaw modułowy z dwiema naczepami 34,50 m (VGU)
    .sk-ssc-automovil = Samochód osobowy M1 4,57 m (SSC)
    .sk-ssc-bus = Autobus M3 11,79 m (SSC)
    .sk-ssc-bus-articulado = Autobus przegubowy M3 18,75 m (SSC)
    .sk-ssc-camion-2-ejes = Samochód ciężarowy N2 8,68 m (SSC)
    .sk-ssc-camion-3-ejes = Samochód ciężarowy N3 9,80 m (SSC)
    .sk-ssc-camion-remolque = Samochód ciężarowy z przyczepą N3 18,75 m (SSC)
    .sk-ssc-furgon = Furgon N1 5,51 m (SSC)
    .sk-ssc-semirremolque = Ciągnik siodłowy z naczepą 16,50 m (SSC)
    .sl-slra-bus = Autobus 12,10 m (SLRA)
    .sl-slra-camion = Samochód ciężarowy 11,00 m (SLRA)
    .sl-slra-semirremolque = Ciągnik siodłowy z naczepą 15,20 m (SLRA)
    .ss-mrb-bus = Autobus DV3 12,10 m (MRB)
    .ss-mrb-camion = Samochód ciężarowy DV2 11,00 m (MRB)
    .ss-mrb-semirremolque = Ciągnik siodłowy z naczepą DV4 15,20 m (MRB)
    .ss-mrb-utilitario = Samochód terenowy 4×4 DV1 5,80 m (MRB)
    .tw-motc-automovil = Samochód osobowy 5,50 m (MOTC)
    .tw-motc-bus = Autobus 12,20 m (MOTC)
    .tw-motc-camion = Samochód ciężarowy 9,00 m (MOTC)
    .tw-motc-doble-semirremolque-wb18 = Ciągnik siodłowy z dwiema naczepami WB18 20,00 m (MOTC)
    .tw-motc-semirremolque-wb12 = Ciągnik siodłowy z naczepą WB12 15,00 m (MOTC)
    .tw-motc-semirremolque-wb15 = Ciągnik siodłowy z naczepą WB15 16,50 m (MOTC)
    .tz-rgdm-automovil = Samochód osobowy 4,80 m (RGDM)
    .tz-rgdm-bus = Autobus 12,30 m (RGDM)
    .tz-rgdm-camion = Samochód ciężarowy 9,10 m (RGDM)
    .tz-rgdm-camion-remolque = Samochód ciężarowy z przyczepą 19,20 m (RGDM)
    .tz-rgdm-semirremolque = Ciągnik siodłowy z naczepą WB-15 17,40 m (RGDM)
    .ua-hbn-automovil = Samochód osobowy 5,79 m (HBN V.2.3-555)
    .ua-hbn-bus-2-ejes = Autobus dwuosiowy 13,00 m (HBN V.2.3-555)
    .ua-hbn-bus-3-ejes = Autobus trzyosiowy 14,50 m (HBN V.2.3-555)
    .ua-hbn-camion = Samochód ciężarowy 9,15 m (HBN V.2.3-555)
    .ua-hbn-camion-remolque-22 = Samochód ciężarowy z przyczepą 22,00 m (HBN V.2.3-555)
    .ua-hbn-camion-remolque-25 = Samochód ciężarowy z przyczepą 25,25 m (HBN V.2.3-555)
    .ug-urdm-automovil = Samochód osobowy 4,80 m (URDM)
    .ug-urdm-bus = Autobus DV-3 12,10 m (URDM)
    .ug-urdm-camion = Samochód ciężarowy DV-2 9,10 m (URDM)
    .ug-urdm-semirremolque-17 = Ciągnik siodłowy z naczepą DV-4 16,70 m (URDM)
    .ug-urdm-semirremolque-21 = Ciągnik siodłowy z naczepą DV-5 21,00 m (URDM)
    .ug-urdm-utilitario = Samochód terenowy 4×4 DV-1 5,80 m (URDM)
    .us-ca-hdm-bus-12 = Autobus 12,19 m (HDM)
    .us-ca-hdm-bus-14 = Autobus lub samochód kempingowy 13,72 m (HDM)
    .us-ca-hdm-bus-articulado = Autobus przegubowy 18,29 m (HDM)
    .us-ca-hdm-semirremolque-legal = Ciągnik siodłowy z naczepą CA Legal 19,81 m (HDM)
    .us-ca-hdm-semirremolque-staa = Ciągnik siodłowy z naczepą STAA 21,95 m (HDM)
    .yutong-e12 = Yutong E12 (ZK6128BEVG)
    .yutong-e9 = Yutong E9 (ZK6890BEVG)
    .za-redbook-automovil = Samochód osobowy 4,80 m (Red Book 2000)
    .za-redbook-bus = Autobus 12,30 m (Red Book 2000)
    .za-redbook-camion = Samochód ciężarowy 9,10 m (Red Book 2000)
    .za-redbook-camion-remolque = Samochód ciężarowy z przyczepą 19,20 m (Red Book 2000)
    .za-redbook-semirremolque = Ciągnik siodłowy z naczepą WB-15 17,00 m (Red Book 2000)
    .zm-rda-automovil = Samochód osobowy DV1 5,00 m (RDA)
    .zm-rda-bus = Autobus DV4 12,30 m (RDA)
    .zm-rda-camion-11 = Samochód ciężarowy DV3 11,00 m (RDA)
    .zm-rda-camion-9 = Samochód ciężarowy SU 9,10 m (RDA)
    .zm-rda-utilitario = Samochód terenowy 4×4 DV2 5,80 m (RDA)

## Rynki z plików pojazdów, według hiszpańskiej nazwy zapisanej małymi
## literami, bez znaków diakrytycznych i z łącznikami („Reino Unido” to
## reino-unido)

market =
    .alemania = Niemcy
    .australia = Australia
    .austria = Austria
    .brasil = Brazylia
    .chile = Chile
    .ee-uu = USA
    .estados-unidos = Stany Zjednoczone
    .europa = Europa
    .francia = Francja
    .indonesia = Indonezja
    .internacional = wersja międzynarodowa
    .internacional-catalogo-en-espanol = wersja międzynarodowa (katalog w języku hiszpańskim)
    .italia = Włochy
    .japon = Japonia
    .latinoamerica = Ameryka Łacińska
    .mexico = Meksyk
    .norteamerica = Ameryka Północna
    .reino-unido = Wielka Brytania

## Widoki pojazdu w bibliotece

preview =
    .title-side = Widok z boku z wymiarami
    .title-plan = Widok z góry z wymiarami
    .title-3d = Widok trójwymiarowy
    .side-length = Długość całkowita: { $value } m
    .plan-length = Długość całkowita { $value } m
    .plan-width = Szerokość { $value } m
    .hitch-to-axle = Od sprzęgu do osi: { $value } m

## Skręt kół tylnych w bibliotece: przeciwny do przednich i grupa osi

rear-steering =
    .steering = Układ kierowniczy
    .front-only = Tylko koła przednie
    .counter-phase = Koła tylne przeciwnie do przednich
    .bogie-angle = Skręt grupy osi · człon { $unit } (°; + w lewo)
    .choose-mode = Wybierz prawidłowy tryb skrętu.
    .bogie-degrees = Podaj kąt skrętu grupy osi w stopniach.
    .bad-setting = Nieprawidłowe ustawienie skrętu „{ $token }”.
    .no-such-unit = Pojazd nie ma członu { $unit }.
    .no-bogie = Człon { $unit } nie ma kierowanej grupy osi.
    .bogie-error = Grupa osi członu { $unit }: { $error }.

## STLN STEERING i to, co wspólne w oknach z liczbami. Każde $what jest
## podmiotem zdania: „Promień skrętu”, „Prędkość maksymalna”.

steering =
    .title = Kierownica
    .prompt = Uzupełnij dane w oknie „Kierownica”:
    .radius = Promień skrętu (m):
    .not-saved = Nie zapisano: { $error }
    .the-radius = Promień skrętu
    .the-speed = Prędkość
    .the-lock-to-lock = Czas od oporu do oporu
    .not-a-number = { $what } musi być liczbą.
    .not-positive = { $what } musi być liczbą większą od zera.
    .below-minimum = Promień skrętu ({ $radius } m) jest mniejszy od minimalnego ({ $minimum } m).
    .superelevation-not-a-number = Pochylenie poprzeczne musi być liczbą (pole może być puste).
    .superelevation-range = Pochylenie poprzeczne ({ $value }%) musi mieścić się w zakresie od { $low } do { $high }%.
    .friction-not-a-number = Tarcie poprzeczne musi być liczbą (pole może być puste).
    .friction-range = Tarcie poprzeczne ({ $value }) musi mieścić się w zakresie od { $low } do { $high }.
    .no-curve = Suma pochylenia poprzecznego ({ $superelevation }%) i tarcia ({ $friction }) nie jest większa od zera.

## STLN SIMULATE

simulate =
    .title = Symulacja
    .submit = Symuluj
    .prompt = Uzupełnij dane w oknie „Symulacja”:
    .not-simulated = Nie wykonano symulacji: { $error }
    .speed = Prędkość (km/h):
    .lock-to-lock = Czas obrotu kierownicy od oporu do oporu (s):
    .lock-to-lock-basis = Źródło:
    .lock-to-lock-standard = Norma: { $seconds } s
    .lock-to-lock-vehicle = Pojazd: { $seconds } s
    .lock-to-lock-other = Inne
    .superelevation = Pochylenie poprzeczne (%):
    .side-friction = Tarcie poprzeczne:
    .table-friction = { $friction } ({ $standard }, { $speed } km/h)
    .table-friction-from = { $friction } ({ $standard }, od { $speed } km/h)
    .miss-tolerance = Dopuszczalna odchyłka od punktu (m):
    .miss-tolerance-not-a-number = Dopuszczalna odchyłka od punktu musi być liczbą.
    .miss-tolerance-range = Dopuszczalna odchyłka od punktu ({ $value } m) musi mieścić się w zakresie od { $low } do { $high } m.

## STLN PROFILE: okno i rysowany wykres

profile =
    .title = Profil prędkości
    .prompt = Uzupełnij dane w oknie „Profil prędkości”:
    .graph-point = Punkt wstawienia wykresu:
    .pick-an-entity = Wybierz obiekt należący do trajektorii Steerline.
    .reverse = Nie ma profilu prędkości dla trajektorii z cofaniem.
    .not-drawn = Nie narysowano: { $error }
    .max-speed = Prędkość maksymalna (km/h):
    .start-speed = Prędkość początkowa (km/h):
    .acceleration = Przyspieszenie (m/s²):
    .deceleration = Opóźnienie (m/s²):
    .marks-every = Znaczniki co (m):
    .the-max-speed = Prędkość maksymalna
    .the-start-speed = Prędkość początkowa
    .the-acceleration = Przyspieszenie
    .the-deceleration = Opóźnienie
    .the-marks-spacing = Odstęp znaczników
    .negative-start = Prędkość początkowa nie może być ujemna.
    .start-above-max = Prędkość początkowa ({ $start } km/h) nie może być większa od maksymalnej ({ $max } km/h).
    .marks-minimum = Odstęp znaczników musi wynosić co najmniej 1 m.
    .settings-out-of-range = ustawienia wykraczają poza zakresy dopuszczalne w oknie dialogowym
    .marks-too-close = odstęp znaczników jest mniejszy niż 1 m
    .point-not-a-number = współrzędne punktu wykresu nie są liczbami
    .axis-distance = Droga (m)
    .axis-speed = Prędkość (km/h)
    .graph-title = Profil prędkości – { $vehicle }
    .table-max = Vmax: { $value } km/h
    .table-min = Vmin: { $value } km/h
    .table-acceleration = Przyspieszenie: { $value } m/s²
    .table-deceleration = Opóźnienie: { $value } m/s²
    .table-superelevation = Pochylenie poprzeczne: { $value }%
    .table-friction = Tarcie: { $value }
    .table-friction-from-table = Tarcie: według tabeli { $standard }

## STLN CLEARANCE

clearance =
    .title = Przejezdność i odstęp bezpieczeństwa
    .prompt = Uzupełnij dane w oknie „Przejezdność i odstęp bezpieczeństwa”:
    .curbs = Krawężniki (koła)
    .obstacles = Ściany i przeszkody (nadwozie)
    .pick = Wskaż na rysunku
    .curb-gap = Odstęp bezpieczeństwa od krawężników (m):
    .obstacle-gap = Odstęp bezpieczeństwa od przeszkód (m):
    .outline = Rysuj odstęp bezpieczeństwa
    .pick-curb = Wybierz krawężnik:
    .pick-obstacle = Wybierz przeszkodę:
    .nothing-chosen = Wybierz krawężniki lub przeszkody.
    .no-lines = Na wybranych warstwach nie ma linii.
    .gap-range = Odstęp bezpieczeństwa musi mieścić się w zakresie od 0 do 10 m.
    .unread = Liczba obiektów na wybranych warstwach, których nie można porównać: { $count }.
    .picked-unread = Tego obiektu nie można porównać.
    .layer-missing = Na warstwie { $layer } nie ma widocznych linii.
    .xref-not-loaded = Nie załadowano odnośnika zewnętrznego: { $name }.

## Rysowanie, ponowne wyznaczanie i wybór trajektorii. $path to identyfikator
## trajektorii.

edit =
    .no-paths = Rysunek nie zawiera trajektorii Steerline.
    .no-such-path = W rysunku nie ma trajektorii { $path }.
    .not-steerline = To nie jest trajektoria Steerline.
    .pasted-copy = Ten obiekt jest wklejoną kopią trajektorii { $path }.
    .template-not-simulated = Szablonów nie można symulować.
    .reverse-not-simulated = Jazdy z cofaniem nie można symulować.
    .missing-height = Brak wysokości członu: nie można narysować pojazdu w 3D.
    .no-trailer = Pojazd nie ma przyczepy.
    .not-uncoupled = Na tej trajektorii nie odłączono przyczepy.
    .invalid-vehicle = Pojazd „{ $vehicle }” jest nieprawidłowy ({ $reason }).
    .invalid-vehicle-of-path = Pojazd „{ $vehicle }” trajektorii { $path } jest nieprawidłowy ({ $reason }).
    .segment-too-long-in-path = Trajektoria { $path }: odcinek do punktu { $point } ma { $travel } m długości; maksimum to 2 km.
    .segment-would-be-too-long = Odcinek do punktu { $point } miałby { $travel } m długości; maksimum to 2 km.
    .not-all-added = Liczba obiektów przyjętych przez OCS: { $added } z { $count }; nic nie narysowano.
    .added-entities-left = Liczba dodanych obiektów, których OCS nie usunął: { $left }.
    .appid-not-registered = Nie udało się zarejestrować aplikacji STEERLINE.
    .path-not-saved = Nie udało się zapisać trajektorii { $path } ({ $error }); nic nie narysowano.
    .old-entities-left = Liczba wcześniejszych obiektów trajektorii { $path }, których OCS nie usunął: { $refused } z { $count }.
    .entities-left = Liczba obiektów trajektorii { $path }, których OCS nie usunął: { $refused } z { $count }.
    .record-not-removed = Nie usunięto rekordu trajektorii { $path } ({ $error }).
    .settings-not-saved = Nie udało się zapisać ustawień ({ $error }).
    .style-not-applied = Nie zastosowano stylu: { $problem }.
    .style-not-saved = Nie udało się zapisać stylu ({ $error }).
    .not-redrawn = Nie narysowano ponownie trajektorii „{ $path }”: { $reason }
    .path-changed = Trajektoria { $path } zmieniła się w rysunku.
    .path-unreadable = Nie można odczytać trajektorii { $path } ({ $error }).
    .path-unreadable-because = Nie można odczytać trajektorii „{ $path }”: { $reason }
    .pick-path-to-edit = Wybierz trajektorię do edycji:
    .pick-point-to-move = Wybierz punkt do przesunięcia:
    .new-start-position = Nowe położenie punktu początkowego:
    .new-point-position = Nowe położenie punktu { $point }:
    .point-behind = Ten punkt znajduje się za pojazdem.
    .point-too-close = Ten punkt znajduje się zbyt blisko pojazdu.
    .point-no-longer-reached = Do tego punktu nie można już dojechać.
    .point-inside-circle = Ten punkt znajduje się wewnątrz okręgu skrętu.
    .point-ahead-of-rear-axle = Ten punkt znajduje się przed osią tylną.
    .point-inside-rear-circle = Ten punkt znajduje się wewnątrz okręgu skrętu osi tylnej.
    .point-unreachable = Do tego punktu nie można dojechać.
    .no-segment-left = Przy takim położeniu punktu nie pozostaje żaden odcinek.
    .no-segment-with-vehicle = Dla pojazdu { $vehicle } trajektoria { $path } nie ma żadnego odcinka.
    .pick-path-to-redo-with = Wybierz trajektorię do ponownego wyznaczenia dla pojazdu { $vehicle } ({ $id }):
    .pick-path-to-uncouple = Wybierz trajektorię do odłączenia przyczepy:
    .pick-uncoupling-point = Wskaż punkt odłączenia przyczepy:
    .pick-path-to-couple = Wybierz trajektorię do podłączenia przyczepy:
    .pick-path-to-delete = Wybierz trajektorię do usunięcia:
    .single-segment = Trajektoria { $path } ma tylko jeden odcinek.
    .sheet-point = Punkt wstawienia danych pojazdu:

## STLN DRIVE: jazda. W nawiasach kwadratowych bieżący tryb i promień.

drive =
    .no-paths = Rysunek nie zawiera trajektorii.
    .pick-path-to-continue = Wybierz trajektorię do kontynuowania:
    .pick-path-to-branch = Wybierz trajektorię, której koniec będzie początkiem nowej:
    .pick-path-to-copy = Wybierz trajektorię do skopiowania:
    .start-point = Punkt początkowy (Enter kończy):
    .start-direction = Kierunek początkowy (Enter kończy):
    .next-free = Następny punkt [tryb swobodny, { $radius }] (Enter kończy):
    .next-arc = Następny punkt [tryb łuku, { $arc }] (Enter kończy):
    .next-straight = Następny punkt [tryb na wprost] (Enter kończy):
    .next-reverse-free = Następny punkt osi tylnej przy cofaniu [tryb swobodny, { $radius }] (Enter kończy):
    .next-reverse-arc = Następny punkt osi tylnej przy cofaniu [tryb łuku, { $arc }] (Enter kończy):
    .next-reverse-straight = Następny punkt osi tylnej przy cofaniu [tryb na wprost] (Enter kończy):
    .radius = promień { $value } m
    .min-radius = promień minimalny { $value } m
    .rear-radius = promień osi tylnej { $value } m
    .min-rear-radius = minimalny promień osi tylnej { $value } m
    .arc-of = łuk { $degrees }°, promień { $value } m
    .rear-arc-of = łuk { $degrees }°, promień osi tylnej { $value } m
    .radius-last-arc = promień { $value } m; ostatni łuk: { $degrees }°
    .rear-radius-last-arc = promień osi tylnej { $value } m; ostatni łuk: { $degrees }°
    .point-behind = Punkt za pojazdem.
    .point-too-close = Punkt zbyt blisko pojazdu.
    .point-inside-circle = Punkt wewnątrz okręgu skrętu.
    .cannot-drive-there = Do tego punktu nie można dojechać.
    .point-ahead-of-rear-axle = Punkt przed osią tylną.
    .point-too-close-to-rear-axle = Punkt zbyt blisko osi tylnej.
    .point-inside-rear-circle = Punkt wewnątrz okręgu skrętu osi tylnej.
    .cannot-reverse-there = Do tego punktu nie można dojechać tyłem.
    .too-close-to-start = Punkt zbyt blisko punktu początkowego.

## STLN FOLLOW: jazda po narysowanej już linii.

follow =
    .pick-line = Wybierz linię, po której ma jechać pojazd:
    .not-a-line = Wybierz linię, łuk, polilinię, splajn lub trasę.
    .cannot-follow = Pojazd nie może jechać po tej linii.
    .too-long = Linia ma { $length } km długości; maksimum to { $max } km.

## Przebyta trajektoria i jej symulacja

geometry =
    .segment-too-long = Odcinek miałby { $travel } m długości; maksimum to 2 km.
    .no-curve = Suma pochylenia poprzecznego i tarcia musi być większa od 0.
    .invalid-settings = Prędkość i czas od oporu do oporu muszą być większe od 0.
    .clicks-do-not-match = Nie udało się wykonać symulacji: punkty kliknięć nie odpowiadają narysowanej trajektorii.
    .not-simulated = Nie udało się wykonać symulacji trajektorii.

## STLN SHEET: rysowana tabela, „Etykieta: wartość”. Źródło jest takie jak
## w danych pojazdu, bez tłumaczenia.

stamp =
    .name = Nazwa: { $value }
    .source = Źródło: { $value }
    .width = Szerokość: { $value } m
    .height = Wysokość: { $value }
    .height-of-unit = Wysokość członu { $unit }: { $value }
    .track = Rozstaw kół: { $value } m
    .steering-angle = Kąt skrętu kół: { $value }°
    .rear-only = Układ kierowniczy: tylko oś tylna
    .skid-steer = Układ kierowniczy: sterowanie burtowe
    .articulated = Układ kierowniczy: przegub środkowy
    .front-steer-articulated = Układ kierowniczy: koła przednie i przegub
    .articulation = Maks. kąt w przegubie: { $value }°
    .counter-phase = Układ kierowniczy: koła tylne przeciwnie do przednich
    .front-only = Układ kierowniczy: tylko koła przednie
    .bogie = Grupa osi członu { $unit }: { $value }°
    .min-radius = Promień minimalny: { $value } m
    .speed = Prędkość: { $value } km/h
    .lock-to-lock = Czas od oporu do oporu: { $value } s
    .superelevation = Pochylenie poprzeczne: { $value }%
    .friction = Tarcie: { $value }
    .friction-table = Tarcie: według tabeli { $standard }

## Szablony i skręty na skrzyżowaniu: rysowane opisy i powód, dla którego
## zapisany szablon jest nieprawidłowy

template =
    .outer-wheel = R koła zewn.
    .outer-body = R obrysu zewn.
    .inner = R wewn.
    .radius-label = { $name } { $value } m
    .turn-of = Skręt o { $angle }°
    .front-axle = R osi przedniej { $value } m
    .inner-rear-wheel = R tylnego koła wewn. { $value } m
    .entry = Wjazd { $value } m
    .exit = Wyjazd { $value } m
    .bad-angle = kąt szablonu ({ $angle }°) nie mieści się w zakresie od { $low } do 180°
    .bad-radius = promień szablonu nie jest liczbą dodatnią
    .bad-length = długość wjazdu lub wyjazdu szablonu nie jest liczbą nieujemną

## STLN TEMPLATE i STLN CORNER: okna

template-dialog =
    .template-title = Szablon skrętu
    .corner-title = Skręt na skrzyżowaniu
    .template-prompt = Uzupełnij dane w oknie „Szablon skrętu”:
    .corner-prompt = Uzupełnij dane w oknie „Skręt na skrzyżowaniu”:
    .start-point = Punkt początkowy:
    .start-direction = Kierunek początkowy:
    .not-drawn = Nie narysowano: { $error }
    .angle = Kąt (°):
    .turn-angle = Kąt skrętu (°):
    .side = Strona:
    .left = Lewa
    .right = Prawa
    .radius = Promień (m):
    .entry = Długość wjazdu (m):
    .exit = Długość wyjazdu (m):
    .labels = Opisy:
    .yes = Tak
    .no = Nie
    .the-entry = Długość wjazdu
    .the-exit = Długość wyjazdu
    .angle-not-listed = Kąt ({ $angle }°) musi być jednym z następujących: { $angles }.
    .angle-listed = Kąt musi być jednym z następujących: { $angles }.
    .angle-not-whole = Kąt ({ $angle }°) musi być całkowitą liczbą stopni.
    .angle-range = Kąt ({ $angle }°) musi mieścić się w zakresie od { $low }° do 180°.
    .angle-not-a-number = Kąt musi być liczbą z zakresu od { $low }° do 180°.
    .bad-side = Wybierz stronę: lewą lub prawą.
    .radius-not-a-number = Promień musi być liczbą.
    .bad-labels = Dla opisów wybierz „Tak” lub „Nie”.
    .leg-too-short = { $what } ({ $value } m) musi wynosić co najmniej { $min } m.
    .too-long = Przy promieniu { $radius } m jeden z odcinków ma { $travel } m długości; maksimum to 2 km.
    .corner-too-long = Przy tym promieniu ({ $radius } m) i tych długościach jeden z odcinków ma { $travel } m długości; maksimum to 2 km.

## Styl trajektorii: jej elementy i powód, dla którego któryś jest
## nieprawidłowy (zwroty po „Nie zastosowano stylu:”)

style =
    .path = Trajektoria (oś przednia)
    .body = Nadwozie (korytarz ruchu)
    .front-wheels = Koła przednie
    .rear-wheels = Koła tylne
    .silhouettes = Obrysy
    .simulation = Symulacja
    .clearance = Odstęp bezpieczeństwa
    .bad-color = kolor elementu „{ $name }” musi być indeksem od 1 do 255 lub „Według warstwy”
    .bad-weight = szerokość linii elementu „{ $name }” nie jest jedną z szerokości linii OCS
    .unnamed-linetype = rodzaj linii elementu „{ $name }” nie ma nazwy
    .unknown-hatch = kreskowanie „{ $pattern }” nie jest obsługiwane przez Steerline (dostępne: { $known })
    .transparency-range = przezroczystość wypełnienia musi mieścić się w zakresie od 0 do { $max }%
    .spacing-range = odstęp kreskowania musi mieścić się w zakresie od { $low } do { $high } m
    .every-range = odstęp obrysów musi wynosić od { $low } do { $high } m albo 0, aby ich nie dodawać
    .default-not-saved = Nie udało się zapisać stylu domyślnego w pliku { $path }.
    .no-default = Brak zapisanego stylu domyślnego ({ $path }).
    .default-unreadable = Nie można odczytać stylu domyślnego z pliku { $path }: { $why }.

## Część okna ustawień dotycząca stylu. „Według warstwy” i szerokości linii
## są zapisane jak w OCS.

style-dialog =
    .not-applied = Nie zastosowano: { $error }
    .component = { $name }:
    .color = Kolor:
    .linetype = Rodzaj linii:
    .lineweight = Szerokość linii:
    .by-layer = Według warstwy
    .continuous = Ciągła
    .body-fill = Wypełnienie korytarza ruchu:
    .fill = Wypełnienie:
    .no-fill = Brak
    .solid = Jednolite
    .hatch = Kreskowanie { $pattern }
    .transparency = Przezroczystość (%):
    .hatch-spacing = Odstęp kreskowania (m):
    .silhouettes-every = Obrysy co (m):
    .save-default = Zapisz jako domyślny
    .load-default = Użyj domyślnego
    .pick-linetype = Wybierz z listy rodzaj linii elementu „{ $name }”.
    .pick-lineweight = Wybierz z listy szerokość linii elementu „{ $name }”.
    .pick-fill = Wybierz wypełnienie z listy.
    .the-transparency = Przezroczystość
    .the-hatch-spacing = Odstęp kreskowania
    .the-silhouettes-spacing = Odstęp obrysów
    .no-user-folder = Nie znaleziono folderu użytkownika.

## Trajektorie zapisane w rysunku i powód, dla którego którejś nie można
## otworzyć (zwroty po „… jest uszkodzona:”)

store =
    .unknown-format = Trajektoria zapisana w rysunku ma nieznany format.
    .newer = Trajektorię zapisano w nowszej wersji Steerline (format { $version }; ta wersja odczytuje formaty do { $known }).
    .no-version = Trajektoria zapisana w rysunku nie ma podanej wersji.
    .damaged = Trajektoria zapisana w rysunku jest uszkodzona: { $why }.
    .path-damaged = Trajektoria { $path } zapisana w rysunku jest uszkodzona: { $problem }.
    .other-path = Rekord rysunku „{ $record }” zawiera trajektorię „{ $path }”; nie jest używany.
    .bad-scale = skala rysunku (metry na jednostkę) nie jest liczbą dodatnią
    .bad-start = współrzędne lub kierunek punktu początkowego nie są liczbami
    .steering-count = liczba trybów jazdy: { $modes }, liczba punktów: { $points }
    .node-count = liczba znaczników kliknięć: { $marks }, liczba punktów: { $points }
    .initial-units = liczba początkowych położeń członów: { $poses }, liczba członów pojazdu: { $units }, albo któreś położenie nie jest liczbą
    .trail-count = liczba śladów przeciągania: { $trails }, liczba punktów: { $points }
    .trail-not-dragged = punkt { $point } ma ślad przeciągania, a nie jest kliknięciem z przeciąganiem
    .bad-trail = ślad przeciągania punktu { $point } ma ponad 2 km długości lub zawiera punkt, który nie jest liczbą
    .open-last-click = ostatni punkt nie kończy kliknięcia
    .bad-point = współrzędne punktu { $point } nie są liczbami
    .bad-free-steering = jazda swobodna do punktu { $point } ma promień, prędkość, czas lub tarcie, które nie są dodatnie, albo tarcie lub pochylenie poprzeczne poza zakresami okna „Kierownica”
    .bad-arc-radius = łuk punktu { $point } ma promień, który nie jest liczbą dodatnią
    .bad-simulation = ustawienia symulacji mają prędkość, czas lub tarcie, które nie są dodatnie, tarcie lub pochylenie poprzeczne poza zakresami okna „Symulacja” albo pochylenie poprzeczne i tarcie, których suma nie jest większa od zera
    .bad-miss-tolerance = dopuszczalna odchyłka symulacji nie mieści się w zakresie od { $low } do { $high } m
    .rear-steering-format = skręt kół tylnych wymaga formatu 11 lub nowszego
    .format-12 = skręt samą osią tylną, sterowanie burtowe lub przegub środkowy oraz koło środkowe (rozstaw kół 0) wymagają formatu 12 lub nowszego
    .format-13 = kliknięcia w trybie Swobodny bez przeciągania i przeciąganie za kursorem wymagają formatu 13 lub nowszego
    .format-14 = skręt kół przednich z przegubem ramy wymaga formatu 14 lub nowszego
    .format-15 = rzut członu złożony z prostokątów wymaga formatu 15 lub nowszego
    .format-20 = punkt odłączenia wymaga formatu 20 lub nowszego
    .format-22 = ładunek dyszla teleskopowego i skręt kół tylnych zależny od kąta w przegubie wymagają formatu 22 lub nowszego
    .format-23 = kliknięcie prowadzące pojazd po linii wymaga formatu 23 lub nowszego
    .bad-uncoupling = odłączenie przypada w punkcie { $point }, a ostatnie kliknięcie to { $last }
    .uncoupled-rigid = odłączono przyczepę od pojazdu bez przyczepy
    .bad-profile = profil prędkości jest nieprawidłowy: { $why }

## STLN CUSTOM: okno „Utwórz pojazd”

# .suggested-name: proponowana nazwa, czyli nazwa pojazdu bazowego i za nią oznaczenie.
# .own-vehicle-of i .copy-*: tekst zapisywany w pliku pojazdu własnego, jego źródło.
# .copy-*: identyfikator w prostych cudzysłowach, "id": Steerline odczytuje go stamtąd, aby znaleźć pojazd źródłowy.
custom =
    .title = Utwórz pojazd
    .save = Zapisz
    .prompt = Uzupełnij dane w oknie „Utwórz pojazd”:
    .name = Nazwa pojazdu:
    .suggested-name = { $base } (własny)
    .suggested-name-numbered = { $base } (własny { $n })
    .measures-metres = Wymiary (w metrach)
    .measures-metres-degrees = Wymiary (w metrach i stopniach)
    .unit-metres = Człon { $unit } (w metrach)
    .unit-metres-degrees = Człon { $unit } (w metrach i stopniach)
    .angles = Kąty (w stopniach)
    .length = Długość całkowita (m):
    .width = Szerokość nadwozia (m):
    .height = Wysokość całkowita (m, 0 = brak danych):
    .front-overhang = Zwis przedni (od zderzaka do osi) (m):
    .front-of-hitch = Przód członu przed sprzęgiem (m; wartość ujemna: za sprzęgiem):
    .wheelbase = Rozstaw osi (m):
    .front-to-rear-axle = Od przodu do osi tylnej (m):
    .rear-overhang = Zwis tylny (od osi do zderzaka) (m):
    .corner-chamfer = Zaokrąglenie / ścięcie naroży (m):
    .front-axle-position = Od przodu do osi przedniej (m):
    .front-track = Rozstaw kół przednich (m):
    .front-tyre = Szerokość opony przedniej (m):
    .rear-track = Rozstaw kół tylnych (m):
    .rear-tyre = Szerokość opony tylnej (m):
    .counter-phase-front-lock = Maks. skręt kół przednich, przeciwnie do tylnych (°):
    .counter-phase-rear-lock = Maks. skręt kół tylnych, przeciwnie do przednich (°):
    .bogie-lock = Maks. kąt skrętu grupy osi (°):
    .articulation-joint = Przegub za osią przednią (m):
    .frame-articulation = Maks. kąt w przegubie ramy (°):
    .articulation-ratio = Skręt kół tylnych względem kąta w przegubie (stosunek):
    .reach-hitch = Sprzęg dyszla, za ławą kłonicową (m):
    .hitch = Sprzęg za osią tylną (m):
    .towed = Od sprzęgu do osi (m):
    .between-bunks = Między dwiema ławami kłonicowymi (m):
    .max-steer = Maksymalny kąt skrętu kół (°)
    .two-wheel-front-lock = Maks. kąt skrętu kół przednich bez skrętu tylnych (°)
    .max-rear-steer = Maksymalny kąt skrętu kół tylnych (°)
    .skid-steer-angle = Równoważny kąt kinematyczny przy sterowaniu burtowym (°)
    .articulated-steer-angle = Kąt kinematyczny osi przedniej przy przegubie środkowym (°)
    .front-wheel-steer = Maksymalny kąt skrętu kół przednich względem ramy (°)
    .max-articulation = Maksymalny kąt w przegubie (°)
    .field-label = { $label }:
    .unit-label = Człon { $unit }: { $label }
    .unit-prefix = Człon { $unit }:
    .reserved-id = Nie można użyć identyfikatora „{ $id }”: Windows zastrzega tę nazwę dla urządzenia.
    .invalid-id = Nie można użyć identyfikatora „{ $id }”: dozwolone są tylko litery bez znaków diakrytycznych, cyfry oraz „-” i „_”, bez spacji.
    .taken-id = Pojazd o identyfikatorze „{ $id }” już istnieje (w bibliotece lub własny).
    .name-missing = Podaj nazwę pojazdu.
    .not-text = „{ $key }” musi być tekstem.
    .measure-not-a-number = Wymiar „{ $measure }” nie jest liczbą.
    .measures-do-not-fit = Wymiary się nie zgadzają: { $reason }
    .no-folder = Nie znaleziono folderu pojazdów własnych.
    .not-saved = Nie zapisano pojazdu: { $error }.
    .own-vehicle-of = Pojazd własny na podstawie pojazdu { $base }
    .copy-unchanged = kopia pojazdu "{ $id }" bez zmiany wymiarów
    .copy-changed = kopia pojazdu "{ $id }" z wymiarami zmienionymi przez użytkownika
    .copy-unchanged-of = kopia pojazdu "{ $id }" (z "{ $origin }") bez zmiany wymiarów
    .copy-changed-of = kopia pojazdu "{ $id }" (z "{ $origin }") z wymiarami zmienionymi przez użytkownika
    .height-rule = Z pojazdu bazowego „{ $base }”: to jego wysokość, niezmieniona w oknie „Utwórz pojazd”, mimo zmiany długości lub szerokości członu.

## Co silnik mówi o nieprawidłowym pojeździe, o skręcie jego kół tylnych
## i o plikach pojazdów. Każde $field przychodzi już nazwane: z kluczem, „zwis
## tylny (rear_overhang)”, jeśli pochodzi z pliku; samą etykietą w oknie
## „Utwórz pojazd”. Liczby przychodzą już zapisane.

engine =
    .unit-in-file = człon { $unit }:
    .not-a-number = nieliczbowa
    .infinity = nieskończoność
    .minus-infinity = minus nieskończoność
    .missing = brak wartości
    .is = wartość: { $value }
    .no-units = pojazd nie ma członów
    .max-steer = { $field }: wartość { $value } jest poza zakresem (0°, 80°)
    .max-articulation = { $field }: wymagana skończona liczba nieujemna (wartość: { $value })
    .rear-steering = { $field }: { $error }
    .not-finite = { $field }: wymagana liczba skończona (wartość: { $value })
    .not-positive = { $field }: wymagana liczba dodatnia (wartość: { $value })
    .negative = { $field }: wymagana skończona liczba nieujemna (wartość: { $value })
    .height = { $field }: wymagana liczba dodatnia (wartość: { $value })
    .height-source = wysokość wymaga źródła i miejsca w źródle ({ $document } i { $locator })
    .height-rule = wysokość referencyjna wymaga reguły ({ $rule })
    .missing-steer-axle = brakuje wymaganego pola: { $field }
    .steer-axle-at-front = musi zachodzić równość: { $position_field } ({ $position }) = { $front_field } ({ $front })
    .wheelbase = { $field }: wymagana liczba dodatnia (wartość: { $value })
    .joint = { $field }: { $joint_field } musi leżeć między obiema osiami, dalej niż 0 m i bliżej niż { $wheelbase } m za osią przednią (wartość: { $value })
    .steer-axle-on-towed = pole dozwolone tylko w członie 1 lub w przyczepie ładunku: { $field }
    .guided-axle = { $field }: wymagane położenie przy ławie kłonicowej ładunku lub przed nią, co najmniej { $least } m przed osią tylną
    .towed-front = musi zachodzić równość: { $front_field } ({ $front }) = { $axle_field } − { $towed_field } ({ $from_hitch })
    .towed-from-hitch = { $field }: w członie ciągniętym wymagana jest liczba dodatnia ({ $given })
    .hitch = { $field }: wymagana jest liczba skończona, gdy ten człon ciągnie człon { $next } ({ $given })
    .length = { $sum } = { $total }, a { $length_field } = { $length }: wartości muszą być równe
    .body = { $field }: { $error }
    .body-part = prostokąt { $part } musi mieścić się w długości członu, zaczynać się przed swoim końcem i mieć dodatnią szerokość (od { $from } do { $to } m, szerokość { $width } m)
    .body-gap = żaden prostokąt nie obejmuje członu w odległości { $at } m od jego przodu
    .body-width = szerokość najszerszego prostokąta ({ $widest } m) musi być równa wartości pola „{ $width_field }” ({ $width } m)
    .body-chamfer = ma ostre naroża: { $chamfer } musi wynosić 0
    .body-wheels = { $axle }: szerokość w tym miejscu ({ $width } m) jest mniejsza niż szerokość z kołami ({ $wheels } m)
    .rear-only-needs-rigid = skręt samą osią tylną wymaga pojazdu jednoczłonowego z jednym nadwoziem
    .skid-steer-needs-rigid = sterowanie burtowe wymaga pojazdu jednoczłonowego z jednym nadwoziem
    .articulation-needs-one-body = przegub środkowy wymaga pojazdu przedstawionego jako jedno nadwozie
    .counter-phase-needs-rigid = przeciwny skręt kół przednich i tylnych wymaga pojazdu jednoczłonowego z jednym nadwoziem
    .front-lock-range = { $field }: wymagana wartość większa od 0° i mniejsza od 80°
    .rear-lock-range = { $field }: wymagana wartość większa od 0° i mniejsza od 90°
    .lock-ratio = stosunek maksymalnych kątów skrętu kół jest poza zakresem
    .articulation-range = { $field }: wymagana wartość większa od 0° i mniejsza od { $limit }
    .manual-needs-towed-unit = ręczny skręt grupy osi wymaga członu ciągniętego
    .max-angle-range = { $field }: wymagana wartość większa od 0° i mniejsza od 90°
    .angle-over-limit = kąt { $angle } przekracza granicę ±{ $limit }
    .articulation-steer-needs-towed-unit = skręt kół tylnych zależny od kąta w przegubie wymaga członu ciągniętego
    .articulation-steer-range = { $field }: wymagana jest wartość większa od 0 i nie większa niż 2
    .reach-needs-trailer = ładunek dyszla teleskopowego musi leżeć między członem ciągnącym a jego przyczepą
    .reach-range = { $field }: wymagana jest wartość większa od 0, przy której do prowadzonej osi zostaje co najmniej { $reach } m dyszla
    .reach-bunk = w ładunku pole „{ $hitch }” musi mieć wartość 0, a gdy jego przyczepa nie ma pola „{ $axle }”, w przyczepie także pole „{ $towed }”
    .reach-trailer-steering = niedozwolone w przyczepie ładunku
    .no-counter-phase = W tym członie koła tylne nie skręcają przeciwnie do przednich.
    .no-manual = W tym członie nie można ręcznie ustawić skrętu osi tylnej.
    .at-line = wiersz { $line }: { $what }
    .prefixed = { $subject }: { $detail }
    .missing-field = brakuje pola „{ $field }”
    .duplicate-key = pole „{ $field }” się powtarza
    .not-a-number-value = wartość nie jest oczekiwanego typu: musi być liczbą
    .wrong-type = wartość nie jest oczekiwanego typu
    .unknown-value = nierozpoznana wartość „{ $value }”
    .malformed = plik nie jest prawidłowym plikiem TOML
    .folder-unreadable = nie udało się odczytać folderu ({ $why })
    .file-unreadable = nie udało się odczytać pliku ({ $why })
    .io-not-found = nie istnieje
    .io-permission-denied = brak uprawnień
    .io-already-exists = plik o tej nazwie już istnieje
    .io-not-a-directory = część ścieżki jest plikiem, a nie folderem
    .io-is-a-directory = to jest folder, a nie plik
    .io-storage-full = dysk jest pełny
    .io-read-only = dysk jest tylko do odczytu
    .io-not-utf8 = to nie jest tekst UTF-8
    .io-code = błąd systemu { $code }
    .io-other = błąd systemu
    .reserved-id = identyfikator „{ $id }”: Windows zastrzega tę nazwę dla urządzenia
    .invalid-id = identyfikator „{ $id }”: dozwolone są tylko litery bez znaków diakrytycznych, cyfry oraz „-” i „_”
    .file-exists = plik { $path } już istnieje
    .folder-not-created = nie udało się utworzyć folderu { $path }: { $why }
    .file-not-written = nie udało się zapisać pliku { $path }: { $why }

## Pola pojazdu, tak jak nazywa je komunikat

field =
    .height-metres = wysokość całkowita
    .height-document = źródło wysokości
    .height-locator = miejsce wysokości w źródle
    .height-derived = reguła wysokości
    .length-sum = zwis przedni + rozstaw osi + zwis tylny
    .wheelbase = rozstaw osi
    .steer-axle-position = położenie osi przedniej
    .rear-axle-position = położenie osi tylnej
    .steer-axle-tyre = opona osi przedniej
    .rear-axle-tyre = opona osi tylnej
    .steer-axle-track = rozstaw kół osi przedniej
    .rear-axle-track = rozstaw kół osi tylnej
    .tyre-width = szerokość opony
    .track = rozstaw kół
    .position = położenie
    .hitch = sprzęg za osią tylną
    .towed = odległość od sprzęgu do osi
    .front-overhang = zwis przedni
    .rear-overhang = zwis tylny
    .corner-chamfer = ścięcie naroży
    .max-articulation = maksymalny kąt w przegubie
    .max-steer = maksymalny kąt skrętu kół
    .rear-steering = skręt kół tylnych
    .front-lock = maksymalny skręt kół przednich, przeciwnie do tylnych
    .rear-lock = maksymalny skręt kół tylnych, przeciwnie do przednich
    .max-angle = maksymalny kąt skrętu grupy osi
    .joint = przegub
    .articulation-ratio = stosunek skrętu kół do kąta w przegubie
    .reach-hitch = sprzęg dyszla
    .steer-axle = oś przednia
    .rear-axle = oś tylna
    .length = długość całkowita
    .width = szerokość nadwozia
    .body = rzut nadwozia
