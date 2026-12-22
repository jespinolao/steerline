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
  <picture>
    <source media="(prefers-reduced-motion: reduce)" srcset="img/barrido-2d.png">
    <img src="img/barrido-2d.gif" alt="Ein 12 m langer Stadtbus biegt an einer T-Kreuzung auf einem Straßenplan links ab. Steerline zeichnet seine Schleppkurve, die Spuren seiner Räder und seinen Umriss am Start und bei jedem Klick." width="100%">
  </picture>
</p>

## Überblick

Steerline ist ein natives Plugin für [Open CAD Studio](https://www.opencadstudio.com) (OCS), das zeigt, wie sich ein Fahrzeug durch eine Zeichnung bewegt. Fahren Sie einen Bus, einen Lkw oder eine Maschine mit wenigen Klicks über den Plan, und Steerline zeichnet die Fläche, die seine Karosserie überstreicht, die Spuren seiner Räder und seinen Umriss, berechnet aus den realen Abmessungen des Fahrzeugs. Es richtet sich an Planerinnen und Planer, die prüfen müssen, ob Busse, Lkw und Maschinen durch Straßen, Kreuzungen, Rampen und Höfe passen.

## Höhepunkte

- **Mehr als 250 Fahrzeuge**: Bemessungsfahrzeuge aus veröffentlichten Normen (AASHTO, REDEVU, DG-2018, die spanische Norma 3.1-IC, das japanische 道路構造令 (Kozorei), die koreanische 도로구조규칙 (Gujo Gyuchik), die chinesische JTG D20, das mexikanische Straßenentwurfshandbuch der SCT, das brasilianische Handbuch des DNIT für Ortsdurchfahrten, der australische Leitfaden für Bemessungsfahrzeuge von Austroads, die neuseeländischen Schleppkurven der RTS 18, die schwedische VGU, der finnische Knotenpunktleitfaden von Väylävirasto, die polnische WR-D-31-1, die norwegische N100, die taiwanische 公路路線設計規範 (MOTC), die dänischen Vejregler, die Ergänzung der Provinz British Columbia zum kanadischen TAC-Leitfaden (BC MoTI), das TPDM aus Hongkong und das kenianische RDM 1.3) sowie Serienfahrzeuge, Busse, Lkw und Maschinen mit den Herstellerdaten, dazu Ihre **eigenen Fahrzeuge**.
- **Jedes Maß hat seine Quelle**: Jeder Wert nennt das Dokument, aus dem er stammt.
- **Anhänger und Gelenkfahrzeuge**: Sattelzüge, Doppelsattelzüge und Gelenkbusse; Stellungen jenseits des größten Knickwinkels werden rot gezeichnet.
- **Hinterachs- und Knicklenkung**: gegenläufige Hinterachslenkung, reine Hinterradlenkung (Gabelstapler, Reach Stacker), knickgelenkte Radlader und Dumper, Motorgrader, die ihre Vorderräder lenken und ihren Rahmen knicken, sowie Rutschlenkung.
- **Fahrmodi**: frei, Bogen mit festem Radius und geradeaus, vorwärts oder rückwärts, dazu Schleppkurvenschablonen und Abbiegevorgänge an Ecken.
- **Simulation und Geschwindigkeitsprofil**: Simulieren Sie eine Schleppkurve mit einer Geschwindigkeit, einer Lenkzeit von Anschlag zu Anschlag, Querneigung und Seitenreibung, und zeichnen Sie die gefahrene Geschwindigkeit entlang der Strecke. Der Seitenreibungsbeiwert stammt aus einer Tabelle, die je Zeichnung gewählt wird, nach dem Manual de Carreteras des MOP (Chile), A Policy on Geometric Design of Highways and Streets der AASHTO, 2018 (USA), der Norma 3.1-IC (Spanien), dem DM 5 novembre 2001 (Italien), den Kommentaren zum 道路構造令 (Kozorei, Japan) und zur 도로구조규칙 (Gujo Gyuchik, Korea), der CJJ 37-2012 (China), der NOM-004-SEDATU-2023 und dem Manual de Proyecto Geométrico de Carreteras der SCT, 2018 (Mexiko), dem Manual de Carreteras: Diseño Geométrico DG-2018 des MTC (Peru), dem Manual de projeto geométrico de rodovias rurais des DNER, 1999 (Brasilien), dem Main Roads Supplement to the Austroads Guide to Road Design – Part 3: Geometric Design, 2026 (Westaustralien), dem Guide to Road Design Part 3: Geometric Design von Austroads, 2026 (Australien), der VGU von Trafikverket, 2024 (Schweden), Tien suuntauksen suunnittelu von Liikennevirasto, 2013 (Finnland), der Stadtstraßenrichtlinie WR-D-24-2, 2026 (Polen), Premisser for geometrisk utforming av veger (N-V120) von Statens vegvesen, 2022 (Norwegen), der 公路路線設計規範 des MOTC, 2026 (Taiwan), den Vejregler von Vejdirektoratet, 2023 (Dänemark), dem BC Supplement to TAC Geometric Design Guide, 2019 (British Columbia, Kanada), dem Road Design Manual RDM 1.3, 2025 (Kenia) oder, aus seinen Mindestradien abgeleitet, dem Sétra-Bericht 2006 (Frankreich).
- **Draufsicht, Seitenansicht und 3D**: ein Fahrzeugdatenblatt mit Draufsicht, Seitenansicht und Maßen sowie 3D-Modelle entlang der Schleppkurve.
- **Einheiten je Zeichnung**: aus der Zeichnung übernommen oder für sie aus den Einheiten von OCS gewählt (Millimeter, Zentimeter, Meter, Kilometer, Zoll, Fuß, Meilen und Yards).

<p align="center">
  <picture>
    <source media="(prefers-reduced-motion: reduce)" srcset="img/barrido-3d.png">
    <img src="img/barrido-3d.gif" alt="Dieselbe Kurve in 3D: Das Busmodell fährt durch die Straße und hinterlässt seine Schleppkurve auf der Fahrbahn und auf dem Gehweg an der Innenseite der Ecke." width="100%">
  </picture>
</p>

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

Steerline spricht die in OCS gewählte Sprache: Spanisch, Englisch, Französisch, Deutsch, Italienisch, vereinfachtes Chinesisch, Japanisch, Koreanisch, brasilianisches Portugiesisch, Polnisch oder Finnisch. Jedes Portugiesisch, auch das europäische, zeigt brasilianisches Portugiesisch; jede andere Sprache, auch traditionelles Chinesisch, zeigt Englisch. Auf Chinesisch, Japanisch und Koreanisch sind die Texte, die Steerline zeichnet (das Fahrzeugdatenblatt, das Geschwindigkeitsprofil und die Beschriftungen der Schablonen), auf Englisch, weil Zeichnungsschriften ihre Schriftzeichen nicht immer enthalten; die Namen, die Sie Ihren eigenen Fahrzeugen geben, werden so gezeichnet, wie Sie sie geschrieben haben. Ein Sprachwechsel erreicht Steerline ohne Neustart von OCS: Seit OCS 2026.49 (OCS-PR #3852) startet OCS seine Plugins mit der neuen Sprache neu. Die Bedienungsanleitung gibt es auf Englisch, [docs/guide.md](../guide.md), und auf Spanisch, [docs/guia.md](../guia.md).

## Mitwirken

Quellen, Korrekturen, neue Fahrzeuge und 3D-Modelle sind willkommen, jedes Maß mit seiner veröffentlichten Quelle. Die Anleitung zum Mitwirken ist auf Englisch: [CONTRIBUTING.md](../../CONTRIBUTING.md).

## Unterstützen

Wenn Steerline Ihnen bei der Arbeit hilft, können Sie seine Entwicklung über [GitHub Sponsors](https://github.com/sponsors/jespinolao) unterstützen.

## Lizenz

GPL-3.0-only, wie `ocs_plugin_api`. Siehe [`LICENSE`](../../LICENSE).

Fahrzeug- und Herstellernamen sowie die Farben der 3D-Modelle gehören ihren jeweiligen Inhabern; Steerline ist mit ihnen weder verbunden noch wird es von ihnen unterstützt.
