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
  Schleppkurven von Fahrzeugen für Open CAD Studio.
</p>

<p align="center">
  <img src="img/calle-3d.png" alt="Eine in Open CAD Studio in 3D gezeichnete Kreuzung: Ein Gelenkbus biegt von einer Allee mit begrüntem Mittelstreifen links ab, und seine Schleppkurve liegt rot auf der Fahrbahn." width="100%">
</p>

## Überblick

Steerline ist ein natives Plugin für [Open CAD Studio](https://www.opencadstudio.com) (OCS), das zeigt, wie sich ein Fahrzeug durch eine Zeichnung bewegt. Fahren Sie einen Bus, einen Lkw oder eine Maschine mit wenigen Klicks über den Plan, und Steerline zeichnet die Fläche, die seine Karosserie überstreicht, die Spuren seiner Räder und seinen Umriss, berechnet aus den realen Abmessungen des Fahrzeugs. Es richtet sich an Planerinnen und Planer, die prüfen müssen, ob Busse, Lkw und Maschinen durch Straßen, Kreuzungen, Rampen und Höfe passen.

## Höhepunkte

- **Mehr als 400 Fahrzeuge**: Bemessungsfahrzeuge aus den Normen von mehr als 40 Ländern und Regionen sowie Pkw, Busse, Lkw, Motorräder und Maschinen mit den Herstellerdaten, dazu Ihre **eigenen Fahrzeuge**.
- **Jedes Maß hat seine Quelle**: Jeder Wert nennt das Dokument, aus dem er stammt.
- **Anhänger und Gelenkfahrzeuge**: Sattelzüge, Doppelsattelzüge und Gelenkbusse; Stellungen jenseits des größten Knickwinkels werden rot gezeichnet.
- **Hinterachs- und Knicklenkung**: gegenläufige Hinterachslenkung, reine Hinterradlenkung (Gabelstapler, Reach Stacker), knickgelenkte Radlader und Dumper, Motorgrader, die ihre Vorderräder lenken und ihren Rahmen knicken, sowie Rutschlenkung.
- **Fahrmodi**: frei, Bogen mit festem Radius und geradeaus, vorwärts oder rückwärts, dazu Schleppkurvenschablonen und Abbiegevorgänge an Ecken.
- **Simulation und Geschwindigkeitsprofil**: Simulieren Sie eine Schleppkurve mit einer Geschwindigkeit, einer Lenkzeit von Anschlag zu Anschlag, Querneigung und Seitenreibung, und zeichnen Sie die gefahrene Geschwindigkeit entlang der Strecke. Der Seitenreibungsbeiwert stammt aus der Tabelle der Norm, die für die Zeichnung gewählt wird.
- **Draufsicht, Seitenansicht und 3D**: ein Fahrzeugdatenblatt mit Draufsicht, Seitenansicht und Maßen sowie 3D-Modelle entlang der Schleppkurve.
- **Einheiten je Zeichnung**: aus der Zeichnung übernommen oder für sie aus den Einheiten von OCS gewählt (Millimeter, Zentimeter, Meter, Kilometer, Zoll, Fuß, Meilen und Yards).

<p align="center">
  <img src="img/curva-3d.png" alt="Eine weite Straßenkurve mit Schutzplanke und Gabionenmauer, in 3D gezeichnet: Ein Holztransporter mit Anhänger durchfährt die Kurve, und seine Schleppkurve, in Rot, bleibt in seinem Fahrstreifen." width="100%">
</p>

## Länder und Normen

| Land oder Region | Norm | Bemessungsfahrzeuge | Tabelle der Seitenreibungsbeiwerte |
|---|---|---:|---|
| USA | AASHTO | 19 | AASHTO |
| USA (Kalifornien) | HDM | 5 | HDM 2023 |
| Kanada (British Columbia) | BC MoTI | 7 | BC MoTI 2019 |
| Kanada (Alberta) | HGDG | 15 | BC MoTI 2019 |
| Kanada (Ontario) | MTO | 5 | — |
| Mexiko | SCT | 5 | NOM-004-SEDATU-2023, SCT 2018 |
| Honduras | SOPTRAVI | 4 | SOPTRAVI 1996 |
| Chile | REDEVU | 8 | MOP |
| Peru | DG-2018 | 9 | DG-2018 |
| Paraguay | AASHTO | 15 | MOPC 2019 |
| Brasilien | DNIT | 9 | DNER 1999 |
| Spanien | Norma 3.1-IC | 7 | Norma 3.1-IC |
| Frankreich | — | — | Sétra 2006 |
| Italien | — | — | DM 2001 |
| Irland | DN-GEO-03060 | 6 | — |
| Niederlande | CROW ¹ | 17 | — |
| Dänemark | Vejregler | 13 | Vejregler 2023 |
| Schweden | VGU | 18 | VGU 2024 |
| Norwegen | N100 | 6 | N-V120 |
| Island | Veghönnunarreglur | 9 | — |
| Finnland | Väylävirasto | 6 | LO 30/2013 |
| Lettland | LVC | 11 | — |
| Litauen | R 36-01 | 11 | — |
| Polen | WR-D-31-1 | 9 | WR-D-24-2 |
| Tschechien | Metodika 2015 | 4 | — |
| Slowakei | SSC | 8 | — |
| Kroatien | HC | 3 | — |
| Ukraine | ГБН В.2.3-37641918-555 (HBN V.2.3-555) | 6 | — |
| Israel | הנחיות לתכנון רחובות בערים (Hanchayot) | 9 | Hanchayot 2020 |
| Armenien | ՀՀՇՆ 32-01 (HHShN 32-01) | 5 | HHShN 32-01 |
| China | JTG D20 | 3 | CJJ 37-2012 |
| Hongkong | TPDM | 11 | — |
| Taiwan | 公路路線設計規範 (MOTC) | 6 | MOTC 2026 |
| Japan | 道路構造令 (Kozorei) | 4 | Kozorei |
| Korea | 도로구조규칙 (Gujo Gyuchik) | 4 | Gujo Gyuchik |
| Laos | RDM | 4 | AASHTO |
| Indonesien | PDGJ | 16 | PDGJ 2021 |
| Australien | Austroads | 12 | Austroads 2026, MRWA 2026 (Westaustralien) |
| Neuseeland | RTS 18 | 4 | — |
| Sierra Leone | SLRA | 3 | — |
| Liberia | MPW | 2 | — |
| Ghana | RDG | 7 | RDG 2023 |
| Nigeria | FMW | 4 | AASHTO |
| Südsudan | MRB | 4 | MRB 2013 (unbefestigte Straßen) |
| Äthiopien | ERA | 4 | ERA 2013 |
| Uganda | URDM | 6 | — |
| Kenia | RDM 1.3 | 9 | RDM 1.3 |
| Tansania | RGDM | 5 | RGDM 2011 |
| Malawi | LVRM | 3 | LVRM 2020 |
| Sambia | RDA | 5 | RDA 2019 |
| Mosambik | ANE | 4 | ANE 2019 |
| Südafrika | Red Book 2000 | 5 | Red Book 2000 |

¹ Maße aus der Anfrage eines Nutzers. Bisher sind fünf der 17 Fahrzeuge mit den Angaben von CROW abgeglichen.

Weitere 87 Fahrzeuge tragen die Daten ihres Herstellers: Pkw, Kastenwagen, Busse, Lkw, Motorräder, Rettungs- und Feuerwehrfahrzeuge sowie Maschinen.

## So funktioniert es

1. Wählen Sie ein Fahrzeug mit **Bibliothek** auf der Registerkarte **Steerline** der Multifunktionsleiste.
2. Legen Sie seinen Weg auf dem Plan mit Klicks fest: den Startpunkt, die Richtung und dann jeden weiteren Punkt. Im freien Modus kann das Fahrzeug bei jedem Klick anhalten und die Räder einschlagen und fährt dann mit festgehaltenem Lenkrad bis zum nächsten Klick; ein mit dem Cursor gezogener Weg wird so gefahren, wie er gezeichnet ist. Strg+Z nimmt den letzten Klick zurück, und die Schaltfläche **Rückwärts** wechselt zwischen Vorwärts- und Rückwärtsfahrt.
3. Steerline zeichnet die Schleppkurve, die Radspuren und die Fahrzeugumrisse als gewöhnliche OCS-Objekte auf eigenen Ebenen.
4. Bearbeiten Sie die Punkte, simulieren Sie die Schleppkurve mit einer Geschwindigkeit oder betrachten Sie sie in 3D. Die Schleppkurve wird in der Zeichnung gespeichert.

Die vollständige Bedienungsanleitung steht in [docs/guide.md](../guide.md) (auf Englisch) und in [docs/guia.md](../guia.md) (auf Spanisch).

## Installation

Steerline benötigt **OCS 2026.52** (Plugin-API 81) unter Windows, Linux oder macOS, auf x86_64 oder ARM. Jede Änderung wird unter Windows, Linux und macOS getestet. Jede Version erstellt eine Bibliothek für jedes System und jede Architektur und testet jede vor der Veröffentlichung. In OCS selbst wurde es unter Windows x86_64 und unter Linux verwendet; macOS wurde noch nicht erprobt.

1. Öffnen Sie in OCS die Plug-in-Verwaltung: **Plug-ins** auf der Startseite oder der Befehl `PLUGINS`.
2. Fügen Sie unter **Add von GitHub** `https://github.com/jespinolao/steerline` ein und wählen Sie **Repository hinzufügen**.
3. Wählen Sie bei Steerline **Installieren**.
4. Starten Sie OCS neu. Steerline erscheint als eigene Registerkarte der Multifunktionsleiste.

## Sprachen

Steerline gibt es in **elf Sprachen**, und es verwendet die in OCS gewählte: Spanisch, Englisch, Französisch, Deutsch, Italienisch, vereinfachtes Chinesisch, Japanisch, Koreanisch, brasilianisches Portugiesisch, Polnisch oder Finnisch. Bei jedem Portugiesisch zeigt es brasilianisches Portugiesisch, bei jeder anderen Sprache Englisch.

Auf Chinesisch, Japanisch und Koreanisch sind die Texte, die Steerline zeichnet, auf Englisch, weil Zeichnungsschriften ihre Schriftzeichen nicht immer enthalten. Die Bedienungsanleitung gibt es auf Englisch, [docs/guide.md](../guide.md), und auf Spanisch, [docs/guia.md](../guia.md).

## Mitwirken

Quellen, Korrekturen, neue Fahrzeuge und 3D-Modelle sind willkommen, jedes Maß mit seiner veröffentlichten Quelle. Die Anleitung zum Mitwirken ist auf Englisch: [CONTRIBUTING.md](../../CONTRIBUTING.md).

## Unterstützen

Wenn Steerline Ihnen bei der Arbeit hilft, können Sie seine Entwicklung über [GitHub Sponsors](https://github.com/sponsors/jespinolao) unterstützen.

## Lizenz

GPL-3.0-only, wie `ocs_plugin_api`. Siehe [`LICENSE`](../../LICENSE).

Fahrzeug- und Herstellernamen sowie die Farben der 3D-Modelle gehören ihren jeweiligen Inhabern; Steerline ist mit ihnen weder verbunden noch wird es von ihnen unterstützt.
