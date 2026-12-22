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
  <picture>
    <source media="(prefers-reduced-motion: reduce)" srcset="img/barrido-2d.png">
    <img src="img/barrido-2d.gif" alt="Autobus miejski o długości 12 m skręca w lewo na skrzyżowaniu trójwlotowym na planie ulic. Steerline rysuje jego korytarz ruchu, ślady kół oraz obrys na początku i przy każdym kliknięciu." width="100%">
  </picture>
</p>

## Opis

Steerline to natywna wtyczka programu [Open CAD Studio](https://www.opencadstudio.com) (OCS), która pokazuje, jak pojazd porusza się po rysunku. Wystarczy kilka kliknięć, aby przejechać po planie autobusem, samochodem ciężarowym lub maszyną, a Steerline rysuje powierzchnię, którą nadwozie zajmuje podczas jazdy, ślady kół i obrys pojazdu, obliczone na podstawie jego rzeczywistych wymiarów. Wtyczka jest przeznaczona dla projektantów, którzy muszą sprawdzić, czy autobusy, samochody ciężarowe i maszyny zmieszczą się na ulicach, skrzyżowaniach, rampach i placach manewrowych.

## Najważniejsze funkcje

- **Ponad 250 pojazdów**: pojazdy miarodajne z opublikowanych norm i wytycznych (AASHTO, REDEVU, DG-2018, hiszpańska Norma 3.1-IC, japońskie 道路構造令 (Kozorei), koreańskie 도로구조규칙 (Gujo Gyuchik), chińska JTG D20, podręcznik projektowania geometrycznego dróg meksykańskiej SCT, podręcznik brazylijskiego DNIT dotyczący przejść dróg przez miejscowości, przewodnik po pojazdach miarodajnych australijskiej organizacji Austroads, nowozelandzkie szablony skrętu RTS 18, szwedzkie VGU, wytyczne projektowania skrzyżowań fińskiej Väylävirasto, polskie WR-D-31-1, norweska N100, tajwańska 公路路線設計規範 (MOTC), duńskie Vejregler, suplement Kolumbii Brytyjskiej do kanadyjskiego przewodnika TAC (BC MoTI), hongkoński TPDM i kenijski RDM 1.3) oraz pojazdy seryjne, autobusy, samochody ciężarowe i maszyny z danymi producentów, a także **pojazdy własne** użytkownika.
- **Każdy wymiar ma swoje źródło**: przy każdej wartości podano dokument, z którego pochodzi.
- **Przyczepy, naczepy i pojazdy przegubowe**: ciągniki siodłowe z jedną lub dwiema naczepami i autobusy przegubowe; położenia, w których kąt w przegubie przekracza wartość maksymalną, są rysowane na czerwono.
- **Skręt osi tylnej i przegub ramy**: koła tylne skręcające przeciwnie do przednich, skręt samą osią tylną (wózki widłowe, reach stackery), ładowarki i wozidła z przegubem środkowym, równiarki z kierowanymi kołami przednimi i przegubem ramy oraz sterowanie burtowe.
- **Tryby jazdy**: swobodny, łuk o stałym promieniu i na wprost, w jeździe do przodu i podczas cofania, a także szablony skrętu i skręty na skrzyżowaniach.
- **Symulacja i profil prędkości**: symulacja jazdy po trajektorii z podaną prędkością, czasem obrotu kierownicy od oporu do oporu, pochyleniem poprzecznym i tarciem poprzecznym oraz wykres prędkości przejazdu wzdłuż trajektorii. Tarcie poprzeczne pochodzi z tabeli wybieranej dla każdego rysunku; tabele opracowano według: Manual de Carreteras MOP (Chile), A Policy on Geometric Design of Highways and Streets AASHTO, 2018 (USA), Norma 3.1-IC (Hiszpania), DM 5 novembre 2001 (Włochy), komentarzy do 道路構造令 (Kozorei, Japonia) i 도로구조규칙 (Gujo Gyuchik, Korea), CJJ 37-2012 (Chiny), NOM-004-SEDATU-2023 i Manual de Proyecto Geométrico de Carreteras SCT, 2018 (Meksyk), Manual de Carreteras: Diseño Geométrico DG-2018 MTC (Peru), Manual de projeto geométrico de rodovias rurais DNER, 1999 (Brazylia), Main Roads Supplement to the Austroads Guide to Road Design – Part 3: Geometric Design, 2026 (Australia Zachodnia), Guide to Road Design Part 3: Geometric Design Austroads, 2026 (Australia), VGU Trafikverket, 2024 (Szwecja), Tien suuntauksen suunnittelu Liikennevirasto, 2013 (Finlandia), wytycznych projektowania ulic WR-D-24-2, 2026 (Polska), Premisser for geometrisk utforming av veger (N-V120) Statens vegvesen, 2022 (Norwegia), 公路路線設計規範 MOTC, 2026 (Tajwan), Vejregler Vejdirektoratet, 2023 (Dania), BC Supplement to TAC Geometric Design Guide, 2019 (Kolumbia Brytyjska, Kanada), Road Design Manual RDM 1.3, 2025 (Kenia) oraz Sétra 2006 (Francja), dla której tarcie wyprowadzono z promieni minimalnych.
- **Widok z góry, widok z boku i 3D**: tabela z danymi pojazdu, jego widokami z góry i z boku oraz wymiarami, a także modele 3D ustawione wzdłuż trajektorii.
- **Jednostki dla każdego rysunku**: przejęte z rysunku lub wybrane dla niego spośród jednostek dostępnych w OCS (milimetry, centymetry, metry, kilometry, cale, stopy, mile i jardy).

<p align="center">
  <picture>
    <source media="(prefers-reduced-motion: reduce)" srcset="img/barrido-3d.png">
    <img src="img/barrido-3d.gif" alt="Ten sam skręt w 3D: model autobusu przejeżdża ulicą i zostawia na jezdni swój korytarz ruchu, który po wewnętrznej stronie skrętu wchodzi za krawężnik, na chodnik." width="100%">
  </picture>
</p>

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

Steerline działa w języku wybranym w OCS: hiszpańskim, angielskim, francuskim, niemieckim, włoskim, chińskim uproszczonym, japońskim, koreańskim, portugalskim brazylijskim, polskim lub fińskim. Przy dowolnej odmianie portugalskiego, także europejskiej, wyświetla portugalski brazylijski; przy każdym innym języku, także chińskim tradycyjnym, wyświetla angielski. W języku chińskim, japońskim i koreańskim teksty rysowane przez Steerline (dane pojazdu, profil prędkości i opisy szablonów) są po angielsku, ponieważ czcionki rysunkowe mogą nie mieć ich znaków; nazwy nadane pojazdom własnym są rysowane tak, jak je zapisano. Zmiana języka działa także w Steerline bez ponownego uruchamiania OCS: od wersji OCS 2026.49 (PR #3852 w OCS) OCS uruchamia swoje wtyczki ponownie w nowym języku. Podręcznik użytkownika jest po angielsku, [docs/guide.md](../guide.md), i po hiszpańsku, [docs/guia.md](../guia.md).

## Współpraca

Źródła, poprawki, nowe pojazdy i modele 3D są mile widziane, a każdy wymiar musi mieć opublikowane źródło. Zasady współpracy opisano po angielsku w pliku [CONTRIBUTING.md](../../CONTRIBUTING.md).

## Wsparcie

Jeśli Steerline pomaga Ci w pracy, możesz wesprzeć jego rozwój przez [GitHub Sponsors](https://github.com/sponsors/jespinolao).

## Licencja

GPL-3.0-only, tak jak `ocs_plugin_api`. Zobacz [`LICENSE`](../../LICENSE).

Nazwy pojazdów i producentów oraz kolory modeli 3D należą do odpowiednich właścicieli; Steerline nie jest z nimi powiązany ani przez nich zatwierdzony.
