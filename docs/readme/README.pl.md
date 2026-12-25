<p align="center">
  <a href="../../README.md">English</a> ·
  <a href="README.es.md">Español</a> ·
  <a href="README.fr.md">Français</a> ·
  <a href="README.de.md">Deutsch</a> ·
  <a href="README.it.md">Italiano</a> ·
  <a href="README.zh-CN.md">简体中文</a> ·
  <a href="README.ja.md">日本語</a> ·
  <a href="README.ko.md">한국어</a> ·
  <a href="README.pt-BR.md">Português (Brasil)</a> ·
  <a href="README.pl.md">Polski</a> ·
  <a href="README.fi.md">Suomi</a>
</p>

<h1 align="center">Steerline</h1>

<p align="center">
  Analiza korytarzy ruchu pojazdów w Open CAD Studio.
</p>

<p align="center">
  <img src="img/calle-3d.png" alt="Skrzyżowanie narysowane w 3D w Open CAD Studio: autobus przegubowy skręca w lewo z alei z zadrzewionym pasem dzielącym, a jego korytarz ruchu jest zaznaczony na jezdni na czerwono." width="100%">
</p>

## Opis

Steerline to natywna wtyczka programu [Open CAD Studio](https://www.opencadstudio.com) (OCS), która pokazuje, jak pojazd porusza się po rysunku. Wystarczy kilka kliknięć, aby przejechać po planie autobusem, samochodem ciężarowym lub maszyną, a Steerline rysuje powierzchnię, którą nadwozie zajmuje podczas jazdy, ślady kół i obrys pojazdu, obliczone na podstawie jego rzeczywistych wymiarów. Wtyczka jest przeznaczona dla projektantów, którzy muszą sprawdzić, czy autobusy, samochody ciężarowe i maszyny zmieszczą się na ulicach, skrzyżowaniach, rampach i placach manewrowych.

## Najważniejsze funkcje

- **Ponad 400 pojazdów**: pojazdy miarodajne z norm i wytycznych ponad 40 krajów i regionów oraz samochody osobowe, autobusy, samochody ciężarowe, motocykle i maszyny z danymi producentów, a także **pojazdy własne** użytkownika.
- **Każdy wymiar ma swoje źródło**: przy każdej wartości podano dokument, z którego pochodzi.
- **Przyczepy, naczepy i pojazdy przegubowe**: ciągniki siodłowe z jedną lub dwiema naczepami i autobusy przegubowe; położenia, w których kąt w przegubie przekracza wartość maksymalną, są rysowane na czerwono.
- **Skręt osi tylnej i przegub ramy**: koła tylne skręcające przeciwnie do przednich, skręt samą osią tylną (wózki widłowe, reach stackery), ładowarki i wozidła z przegubem środkowym, równiarki z kierowanymi kołami przednimi i przegubem ramy oraz sterowanie burtowe.
- **Tryby jazdy**: swobodny, łuk o stałym promieniu i na wprost, w jeździe do przodu i podczas cofania, a także szablony skrętu i skręty na skrzyżowaniach.
- **Symulacja i profil prędkości**: symulacja jazdy po trajektorii z podaną prędkością, czasem obrotu kierownicy od oporu do oporu, pochyleniem poprzecznym i tarciem poprzecznym oraz wykres prędkości przejazdu wzdłuż trajektorii. Tarcie poprzeczne pochodzi z tabeli normy wybranej dla rysunku.
- **Widok z góry, widok z boku i 3D**: tabela z danymi pojazdu, jego widokami z góry i z boku oraz wymiarami, a także modele 3D ustawione wzdłuż trajektorii.
- **Jednostki dla każdego rysunku**: przejęte z rysunku lub wybrane dla niego spośród jednostek dostępnych w OCS (milimetry, centymetry, metry, kilometry, cale, stopy, mile i jardy).

<p align="center">
  <img src="img/curva-3d.png" alt="Szeroki łuk drogi z barierą metalową i murem gabionowym, narysowany w 3D: samochód ciężarowy z kłodami i przyczepą pokonuje łuk, a jego korytarz ruchu, zaznaczony na czerwono, mieści się na jego pasie." width="100%">
</p>

## Kraje i normy

| Kraj lub region | Norma | Pojazdy miarodajne | Tabela tarcia poprzecznego |
|---|---|---:|---|
| USA | AASHTO | 19 | AASHTO |
| USA (Kalifornia) | HDM | 5 | HDM 2023 |
| Kanada (Kolumbia Brytyjska) | BC MoTI | 7 | BC MoTI 2019 |
| Kanada (Alberta) | HGDG | 15 | BC MoTI 2019 |
| Kanada (Ontario) | MTO | 5 | — |
| Meksyk | SCT | 5 | NOM-004-SEDATU-2023, SCT 2018 |
| Honduras | SOPTRAVI | 4 | SOPTRAVI 1996 |
| Chile | REDEVU | 8 | MOP |
| Peru | DG-2018 | 9 | DG-2018 |
| Paragwaj | AASHTO | 15 | MOPC 2019 |
| Brazylia | DNIT | 9 | DNER 1999 |
| Hiszpania | Norma 3.1-IC | 7 | Norma 3.1-IC |
| Francja | — | — | Sétra 2006 |
| Włochy | — | — | DM 2001 |
| Irlandia | DN-GEO-03060 | 6 | — |
| Niderlandy | CROW ¹ | 17 | — |
| Dania | Vejregler | 13 | Vejregler 2023 |
| Szwecja | VGU | 18 | VGU 2024 |
| Norwegia | N100 | 6 | N-V120 |
| Islandia | Veghönnunarreglur | 9 | — |
| Finlandia | Väylävirasto | 6 | LO 30/2013 |
| Łotwa | LVC | 11 | — |
| Litwa | R 36-01 | 11 | — |
| Polska | WR-D-31-1 | 9 | WR-D-24-2 |
| Czechy | Metodika 2015 | 4 | — |
| Słowacja | SSC | 8 | — |
| Chorwacja | HC | 3 | — |
| Ukraina | ГБН В.2.3-37641918-555 (HBN V.2.3-555) | 6 | — |
| Izrael | הנחיות לתכנון רחובות בערים (Hanchayot) | 9 | Hanchayot 2020 |
| Armenia | ՀՀՇՆ 32-01 (HHShN 32-01) | 5 | HHShN 32-01 |
| Chiny | JTG D20 | 3 | CJJ 37-2012 |
| Hongkong | TPDM | 11 | — |
| Tajwan | 公路路線設計規範 (MOTC) | 6 | MOTC 2026 |
| Japonia | 道路構造令 (Kozorei) | 4 | Kozorei |
| Korea | 도로구조규칙 (Gujo Gyuchik) | 4 | Gujo Gyuchik |
| Laos | RDM | 4 | AASHTO |
| Indonezja | PDGJ | 16 | PDGJ 2021 |
| Australia | Austroads | 12 | Austroads 2026, MRWA 2026 (Australia Zachodnia) |
| Nowa Zelandia | RTS 18 | 4 | — |
| Sierra Leone | SLRA | 3 | — |
| Liberia | MPW | 2 | — |
| Ghana | RDG | 7 | RDG 2023 |
| Nigeria | FMW | 4 | AASHTO |
| Sudan Południowy | MRB | 4 | MRB 2013 (drogi gruntowe) |
| Etiopia | ERA | 4 | ERA 2013 |
| Uganda | URDM | 6 | — |
| Kenia | RDM 1.3 | 9 | RDM 1.3 |
| Tanzania | RGDM | 5 | RGDM 2011 |
| Malawi | LVRM | 3 | LVRM 2020 |
| Zambia | RDA | 5 | RDA 2019 |
| Mozambik | ANE | 4 | ANE 2019 |
| Republika Południowej Afryki | Red Book 2000 | 5 | Red Book 2000 |

¹ Wymiary ze zgłoszenia użytkownika. Na razie z danymi CROW sprawdzono pięć z 17 pojazdów.

Kolejnych 87 pojazdów ma dane producentów: samochody osobowe, furgony, autobusy, samochody ciężarowe, motocykle, pojazdy ratownicze i maszyny.

## Jak to działa

1. Wybierz pojazd przyciskiem **Biblioteka** na karcie **Steerline** wstążki.
2. Wyznacz kliknięciami jego trajektorię na planie: punkt początkowy, kierunek, a potem każdy następny punkt. W trybie swobodnym pojazd może zatrzymać się przy każdym kliknięciu i skręcić koła, a potem jedzie do następnego kliknięcia z nieruchomą kierownicą; trajektorię przeciągniętą kursorem pokonuje tak, jak została narysowana. Ctrl+Z usuwa ostatnie kliknięcie, a przycisk **Cofanie** przełącza między jazdą do przodu a cofaniem.
3. Steerline rysuje korytarz ruchu, ślady kół i obrysy pojazdu jako zwykłe obiekty OCS na osobnych warstwach.
4. Zmień położenie punktów, zasymuluj jazdę po trajektorii z podaną prędkością lub obejrzyj ją w 3D. Trajektoria jest zapisywana w rysunku.

Pełny podręcznik użytkownika znajduje się w plikach [docs/guide.md](../guide.md) (po angielsku) i [docs/guia.md](../guia.md) (po hiszpańsku).

## Instalacja

Steerline wymaga **OCS 2026.52** (API wtyczek 81) w systemie Windows, Linux lub macOS, na procesorach x86_64 lub ARM. Każda zmiana jest testowana w systemach Windows, Linux i macOS. Każde wydanie zawiera bibliotekę dla każdego systemu i każdej architektury, a każda z nich jest testowana przed publikacją. W samym OCS wtyczka była używana w systemie Windows x86_64 i w systemie Linux; w systemie macOS jeszcze jej nie wypróbowano.

1. W OCS otwórz menedżer wtyczek: **Wtyczki** na stronie startowej albo polecenie `PLUGINS`.
2. W sekcji **Dodaj z GitHub** wklej `https://github.com/jespinolao/steerline` i wybierz **Dodaj repozytorium**.
3. Przy Steerline wybierz **Zainstaluj**.
4. Uruchom ponownie OCS. Steerline pojawi się jako osobna karta wstążki.

## Języki

Steerline ma **jedenaście wersji językowych** i używa języka wybranego w OCS: hiszpańskiego, angielskiego, francuskiego, niemieckiego, włoskiego, chińskiego uproszczonego, japońskiego, koreańskiego, portugalskiego brazylijskiego, polskiego lub fińskiego. Przy każdej odmianie portugalskiego wyświetla brazylijską, a przy każdym innym języku angielski.

W języku chińskim, japońskim i koreańskim teksty rysowane przez Steerline są po angielsku, ponieważ czcionki rysunkowe mogą nie mieć ich znaków. Podręcznik użytkownika jest po angielsku, [docs/guide.md](../guide.md), i po hiszpańsku, [docs/guia.md](../guia.md).

## Współpraca

Źródła, poprawki, nowe pojazdy i modele 3D są mile widziane, a każdy wymiar musi mieć opublikowane źródło. Zasady współpracy opisano po angielsku w pliku [CONTRIBUTING.md](../../CONTRIBUTING.md).

## Wsparcie

Jeśli Steerline pomaga Ci w pracy, możesz wesprzeć jego rozwój przez [GitHub Sponsors](https://github.com/sponsors/jespinolao).

## Licencja

GPL-3.0-only, tak jak `ocs_plugin_api`. Zobacz [`LICENSE`](../../LICENSE).

Nazwy pojazdów i producentów oraz kolory modeli 3D należą do odpowiednich właścicieli; Steerline nie jest z nimi powiązany ani przez nich zatwierdzony.
