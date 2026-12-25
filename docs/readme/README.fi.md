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
  Ajoneuvojen ajouratarkastelut Open CAD Studiossa.
</p>

<p align="center">
  <img src="img/calle-3d.png" alt="Open CAD Studiossa 3D:nä piirretty risteys: nivelbussi kääntyy vasemmalle kadulta, jonka keskikaistalla kasvaa puita, ja sen ajoura näkyy ajoradalla punaisena." width="100%">
</p>

## Yleiskatsaus

Steerline on [Open CAD Studion](https://www.opencadstudio.com) (OCS) natiivi liitännäinen, joka näyttää, miten ajoneuvo liikkuu piirustuksessa. Aja linja-autoa, kuorma-autoa tai työkonetta suunnitelmakartalla muutamalla napsautuksella, niin Steerline piirtää sen ajouran eli korin tarvitseman alueen, pyörien jäljet ja ääriviivat ajoneuvon todellisten mittojen mukaan. Se on tehty suunnittelijoille, joiden on tarkistettava, mahtuvatko linja-autot, kuorma-autot ja työkoneet kaduille, liittymiin, rampeille ja pihoille.

## Tärkeimmät ominaisuudet

- **Yli 400 ajoneuvoa**: yli 40 maan ja alueen standardien ja ohjeiden mitoitusajoneuvot sekä henkilöautot, linja-autot, kuorma-autot, moottoripyörät ja työkoneet valmistajien tietojen mukaan, ja lisäksi **omat ajoneuvosi**.
- **Jokaisella mitalla on lähde**: kunkin arvon kohdalla mainitaan asiakirja, josta se on peräisin.
- **Perävaunut ja nivelajoneuvot**: puoliperävaunuyhdistelmät, kahden perävaunun yhdistelmät ja nivellinja-autot; asennot, joissa suurin nivelkulma ylittyy, piirretään punaisella.
- **Takapyörä- ja runko-ohjaus**: nelipyöräohjaus, jossa takapyörät kääntyvät vastakkaiseen suuntaan kuin etupyörät, pelkkä takapyöräohjaus (haarukkatrukit, konttikurottajat), runko-ohjatut kuormaajat ja dumpperit, tiehöylät, joissa on sekä etupyörä- että runko-ohjaus, sekä liukuohjaus.
- **Ajotilat**: Vapaa, vakiosäteinen Kaari ja Suora, eteenpäin tai peruuttaen, sekä ajouramallit ja kulmakäännökset.
- **Simulointi ja nopeusprofiili**: simuloi ajoura haluamallasi nopeudella, ohjausajalla ääriasennosta toiseen, sivukaltevuudella ja sivukitkalla ja piirrä ajonopeus ajouran eri kohdissa. Sivukitka luetaan piirustukselle valitun standardin taulukosta.
- **Kuvat ylhäältä ja sivulta sekä 3D**: ajoneuvon tiedot kuvineen ja mittoineen sekä 3D-mallit ajouran varrella.
- **Piirustuskohtaiset yksiköt**: ne luetaan piirustuksesta tai valitaan sille OCS:n tarjoamista yksiköistä (millimetrit, senttimetrit, metrit, kilometrit, tuumat, jalat, mailit ja jaardit).

<p align="center">
  <img src="img/curva-3d.png" alt="Leveän tien kaarre, jossa on metallikaide ja kivikorimuuri, 3D:nä piirrettynä: tukkiauto perävaunuineen ajaa kaarteen läpi, ja sen punainen ajoura pysyy omalla kaistalla." width="100%">
</p>

## Maat ja standardit

| Maa tai alue | Standardi | Mitoitusajoneuvot | Sivukitkataulukko |
|---|---|---:|---|
| USA | AASHTO | 19 | AASHTO |
| USA (Kalifornia) | HDM | 5 | HDM 2023 |
| Kanada (Brittiläinen Kolumbia) | BC MoTI | 7 | BC MoTI 2019 |
| Kanada (Alberta) | HGDG | 15 | BC MoTI 2019 |
| Kanada (Ontario) | MTO | 5 | — |
| Meksiko | SCT | 5 | NOM-004-SEDATU-2023, SCT 2018 |
| Honduras | SOPTRAVI | 4 | SOPTRAVI 1996 |
| Chile | REDEVU | 8 | MOP |
| Peru | DG-2018 | 9 | DG-2018 |
| Paraguay | AASHTO | 15 | MOPC 2019 |
| Brasilia | DNIT | 9 | DNER 1999 |
| Espanja | Norma 3.1-IC | 7 | Norma 3.1-IC |
| Ranska | — | — | Sétra 2006 |
| Italia | — | — | DM 2001 |
| Irlanti | DN-GEO-03060 | 6 | — |
| Alankomaat | CROW ¹ | 17 | — |
| Tanska | Vejregler | 13 | Vejregler 2023 |
| Ruotsi | VGU | 18 | VGU 2024 |
| Norja | N100 | 6 | N-V120 |
| Islanti | Veghönnunarreglur | 9 | — |
| Suomi | Väylävirasto | 6 | LO 30/2013 |
| Latvia | LVC | 11 | — |
| Liettua | R 36-01 | 11 | — |
| Puola | WR-D-31-1 | 9 | WR-D-24-2 |
| Tšekki | Metodika 2015 | 4 | — |
| Slovakia | SSC | 8 | — |
| Kroatia | HC | 3 | — |
| Ukraina | ГБН В.2.3-37641918-555 (HBN V.2.3-555) | 6 | — |
| Israel | הנחיות לתכנון רחובות בערים (Hanchayot) | 9 | Hanchayot 2020 |
| Armenia | ՀՀՇՆ 32-01 (HHShN 32-01) | 5 | HHShN 32-01 |
| Kiina | JTG D20 | 3 | CJJ 37-2012 |
| Hongkong | TPDM | 11 | — |
| Taiwan | 公路路線設計規範 (MOTC) | 6 | MOTC 2026 |
| Japani | 道路構造令 (Kozorei) | 4 | Kozorei |
| Korea | 도로구조규칙 (Gujo Gyuchik) | 4 | Gujo Gyuchik |
| Laos | RDM | 4 | AASHTO |
| Indonesia | PDGJ | 16 | PDGJ 2021 |
| Australia | Austroads | 12 | Austroads 2026, MRWA 2026 (Länsi-Australia) |
| Uusi-Seelanti | RTS 18 | 4 | — |
| Sierra Leone | SLRA | 3 | — |
| Liberia | MPW | 2 | — |
| Ghana | RDG | 7 | RDG 2023 |
| Nigeria | FMW | 4 | AASHTO |
| Etelä-Sudan | MRB | 4 | MRB 2013 (päällystämättömät tiet) |
| Etiopia | ERA | 4 | ERA 2013 |
| Uganda | URDM | 6 | — |
| Kenia | RDM 1.3 | 9 | RDM 1.3 |
| Tansania | RGDM | 5 | RGDM 2011 |
| Malawi | LVRM | 3 | LVRM 2020 |
| Sambia | RDA | 5 | RDA 2019 |
| Mosambik | ANE | 4 | ANE 2019 |
| Etelä-Afrikka | Red Book 2000 | 5 | Red Book 2000 |

¹ Mitat ovat peräisin käyttäjän lähettämästä pyynnöstä. Toistaiseksi 17 ajoneuvosta viiden mitat on tarkistettu CROWin tiedoista.

Lisäksi 87 ajoneuvoa perustuu valmistajan tietoihin: mukana on henkilöautoja, pakettiautoja, linja-autoja, kuorma-autoja, moottoripyöriä, hälytysajoneuvoja ja työkoneita.

## Näin se toimii

1. Valitse ajoneuvo valintanauhan **Steerline**-välilehden painikkeella **Kirjasto**.
2. Napsauta ajoneuvon ajolinja suunnitelmakartalle: ensin aloituspiste, sitten suunta ja sen jälkeen jokainen seuraava piste. Vapaa-tilassa ajoneuvo voi pysähtyä jokaisen napsautuksen kohdalla ja kääntää pyöriään, minkä jälkeen se ajaa seuraavaan pisteeseen ohjauspyörää kääntämättä; kohdistimella vedetty ajolinja ajetaan sellaisena kuin se on piirretty. Ctrl+Z kumoaa viimeisen napsautuksen, ja painike **Peruutusajo** vaihtaa eteenpäinajon ja peruutusajon välillä.
3. Steerline piirtää ajouran, pyörien jäljet ja ajoneuvon ääriviivat tavallisina OCS:n objekteina omille tasoilleen.
4. Muokkaa pisteitä, simuloi ajoura haluamallasi nopeudella tai katso sitä 3D-näkymässä. Ajoura tallentuu piirustukseen.

Koko käyttöopas on tiedostoissa [docs/guide.md](../guide.md) (englanniksi) ja [docs/guia.md](../guia.md) (espanjaksi).

## Asennus

Steerline vaatii **OCS 2026.52** -version (liitännäisten API 81) Windowsissa, Linuxissa tai macOS:ssä, x86_64- tai ARM-suorittimella. Jokainen muutos testataan Windowsissa, Linuxissa ja macOS:ssä. Jokaista julkaisua varten käännetään kirjastotiedosto kullekin järjestelmälle ja suoritinarkkitehtuurille, ja jokainen niistä testataan ennen julkaisemista. Itse OCS:ssä Steerlinea on käytetty Windowsissa (x86_64) ja Linuxissa; macOS:ssä sitä ei ole vielä kokeiltu.

1. Avaa OCS:ssä liitännäisten hallinta: aloitussivun **Liitännäiset** tai komento `PLUGINS`.
2. Liitä kohtaan **Lisää kohteesta GitHub** osoite `https://github.com/jespinolao/steerline` ja valitse **Lisää arkisto**.
3. Valitse Steerlinen kohdalla **Asenna**.
4. Käynnistä OCS uudelleen. Steerline näkyy valintanauhassa omana välilehtenään.

## Kielet

Steerline on saatavilla **yhdellätoista kielellä**, ja se käyttää OCS:ssä valittua kieltä: espanjaa, englantia, ranskaa, saksaa, italiaa, yksinkertaistettua kiinaa, japania, koreaa, brasilianportugalia, puolaa tai suomea. Kaikilla portugalin muodoilla tekstit ovat brasilianportugaliksi ja kaikilla muilla kielillä englanniksi.

Kun kieli on kiina, japani tai korea, Steerlinen piirtämät tekstit ovat englanniksi, koska piirustuksen fonteista voi puuttua näiden kielten merkkejä. Käyttöopas on englanniksi, [docs/guide.md](../guide.md), ja espanjaksi, [docs/guia.md](../guia.md).

## Osallistuminen

Lähteet, korjaukset, uudet ajoneuvot ja 3D-mallit ovat tervetulleita, ja jokaiselle mitalle tarvitaan julkaistu lähde. Osallistumisohje on englanniksi: [CONTRIBUTING.md](../../CONTRIBUTING.md).

## Tue kehitystä

Jos Steerlinesta on hyötyä työssäsi, voit tukea sen kehitystä [GitHub Sponsorsissa](https://github.com/sponsors/jespinolao).

## Lisenssi

GPL-3.0-only, kuten `ocs_plugin_api`. Katso [`LICENSE`](../../LICENSE).

Ajoneuvojen ja valmistajien nimet sekä 3D-mallien värit kuuluvat omistajilleen; Steerlinella ei ole sidoksia näihin yrityksiin, eivätkä ne ole hyväksyneet tai suositelleet sitä.
