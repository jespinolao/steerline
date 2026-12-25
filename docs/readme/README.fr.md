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
  Épures de giration des véhicules pour Open CAD Studio.
</p>

<p align="center">
  <img src="img/calle-3d.png" alt="Un carrefour dessiné en 3D dans Open CAD Studio : un bus articulé tourne à gauche depuis une avenue à terre-plein planté, et son épure de giration apparaît en rouge sur la chaussée." width="100%">
</p>

## Présentation

Steerline est une extension native d'[Open CAD Studio](https://www.opencadstudio.com) (OCS) qui montre comment un véhicule se déplace dans un dessin. Conduisez un bus, un camion ou un engin sur le plan en quelques clics : Steerline dessine la surface que balaie sa carrosserie, les traces de ses roues et sa silhouette, calculées à partir des dimensions réelles du véhicule. Il s'adresse aux projeteurs qui doivent vérifier si des bus, des poids lourds et des engins passent dans les rues, les carrefours, les rampes et les cours.

## Points forts

- **Plus de 400 véhicules** : véhicules de référence des normes de plus de 40 pays et régions, et voitures, bus, camions, motos et engins avec les données du constructeur, plus vos propres **véhicules personnalisés**.
- **Chaque dimension a sa source** : chaque valeur indique le document dont elle provient.
- **Remorques et véhicules articulés** : tracteurs routiers avec semi-remorque, doubles semi-remorques et bus articulés, avec en rouge les positions qui dépassent la limite d'articulation.
- **Direction arrière et articulation centrale** : roues arrière directrices en contre-phase, direction par l'essieu arrière seul (chariots élévateurs, reach stackers), chargeuses et tombereaux articulés au centre, niveleuses qui braquent leurs roues avant et plient leur châssis, et direction par ripage.
- **Modes de conduite** : libre, arc de rayon fixe et tout droit, en marche avant ou arrière, plus des gabarits de giration et des girations en carrefour.
- **Simulation et profil de vitesse** : simulez une trajectoire à une vitesse, avec un temps de butée à butée du volant, un dévers et un frottement transversal, et dessinez la vitesse pratiquée le long de celle-ci. Le frottement transversal provient de la table de la norme choisie pour le dessin.
- **Plan, vue de côté et 3D** : une fiche du véhicule avec son plan, sa vue de côté et ses cotes, et des modèles 3D le long de la trajectoire.
- **Unités par dessin** : celles du dessin, ou choisies pour lui parmi les unités qu'offre OCS (millimètres, centimètres, mètres, kilomètres, pouces, pieds, milles et yards).

<p align="center">
  <img src="img/curva-3d.png" alt="Un large virage de route avec une glissière métallique et un mur de gabions, dessiné en 3D : un camion grumier et sa remorque prennent le virage, et leur épure de giration, en rouge, reste dans leur voie." width="100%">
</p>

## Pays et normes

| Pays ou région | Norme | Véhicules de référence | Table de frottement transversal |
|---|---|---:|---|
| États-Unis | AASHTO | 19 | AASHTO |
| États-Unis (Californie) | HDM | 5 | HDM 2023 |
| Canada (Colombie-Britannique) | BC MoTI | 7 | BC MoTI 2019 |
| Canada (Alberta) | HGDG | 15 | BC MoTI 2019 |
| Canada (Ontario) | MTO | 5 | — |
| Mexique | SCT | 5 | NOM-004-SEDATU-2023, SCT 2018 |
| Honduras | SOPTRAVI | 4 | SOPTRAVI 1996 |
| Chili | REDEVU | 8 | MOP |
| Pérou | DG-2018 | 9 | DG-2018 |
| Paraguay | AASHTO | 15 | MOPC 2019 |
| Brésil | DNIT | 9 | DNER 1999 |
| Espagne | Norma 3.1-IC | 7 | Norma 3.1-IC |
| France | — | — | Sétra 2006 |
| Italie | — | — | DM 2001 |
| Irlande | DN-GEO-03060 | 6 | — |
| Pays-Bas | CROW ¹ | 17 | — |
| Danemark | Vejregler | 13 | Vejregler 2023 |
| Suède | VGU | 18 | VGU 2024 |
| Norvège | N100 | 6 | N-V120 |
| Islande | Veghönnunarreglur | 9 | — |
| Finlande | Väylävirasto | 6 | LO 30/2013 |
| Lettonie | LVC | 11 | — |
| Lituanie | R 36-01 | 11 | — |
| Pologne | WR-D-31-1 | 9 | WR-D-24-2 |
| Tchéquie | Metodika 2015 | 4 | — |
| Slovaquie | SSC | 8 | — |
| Croatie | HC | 3 | — |
| Ukraine | ГБН В.2.3-37641918-555 (HBN V.2.3-555) | 6 | — |
| Israël | הנחיות לתכנון רחובות בערים (Hanchayot) | 9 | Hanchayot 2020 |
| Arménie | ՀՀՇՆ 32-01 (HHShN 32-01) | 5 | HHShN 32-01 |
| Chine | JTG D20 | 3 | CJJ 37-2012 |
| Hong Kong | TPDM | 11 | — |
| Taïwan | 公路路線設計規範 (MOTC) | 6 | MOTC 2026 |
| Japon | 道路構造令 (Kozorei) | 4 | Kozorei |
| Corée | 도로구조규칙 (Gujo Gyuchik) | 4 | Gujo Gyuchik |
| Laos | RDM | 4 | AASHTO |
| Indonésie | PDGJ | 16 | PDGJ 2021 |
| Australie | Austroads | 12 | Austroads 2026, MRWA 2026 (Australie-Occidentale) |
| Nouvelle-Zélande | RTS 18 | 4 | — |
| Sierra Leone | SLRA | 3 | — |
| Liberia | MPW | 2 | — |
| Ghana | RDG | 7 | RDG 2023 |
| Nigeria | FMW | 4 | AASHTO |
| Soudan du Sud | MRB | 4 | MRB 2013 (routes non revêtues) |
| Éthiopie | ERA | 4 | ERA 2013 |
| Ouganda | URDM | 6 | — |
| Kenya | RDM 1.3 | 9 | RDM 1.3 |
| Tanzanie | RGDM | 5 | RGDM 2011 |
| Malawi | LVRM | 3 | LVRM 2020 |
| Zambie | RDA | 5 | RDA 2019 |
| Mozambique | ANE | 4 | ANE 2019 |
| Afrique du Sud | Red Book 2000 | 5 | Red Book 2000 |

¹ Dimensions tirées de la demande d'un utilisateur. Pour l'instant, cinq des 17 véhicules sont vérifiés avec les chiffres du CROW.

87 autres véhicules portent les données de leur constructeur : voitures, fourgons, bus, camions, motos, véhicules de secours et engins.

## Fonctionnement

1. Choisissez un véhicule avec **Bibliothèque**, dans l'onglet **Steerline** du ruban.
2. Indiquez son parcours sur le plan par des clics : le point de départ, la direction, puis chaque point suivant. En mode libre, le véhicule peut s'arrêter à chaque clic et braquer ses roues, puis il roule volant fixe jusqu'au clic suivant ; un chemin glissé avec le curseur est suivi tel qu'il est tracé. Ctrl+Z annule le dernier clic, et le bouton **Marche arrière** alterne entre marche avant et marche arrière.
3. Steerline dessine l'épure de giration, les traces des roues et les silhouettes du véhicule comme des entités ordinaires d'OCS, sur des calques propres.
4. Modifiez les points, simulez la trajectoire à une vitesse ou affichez-la en 3D. La trajectoire est enregistrée dans le dessin.

Le guide d'utilisation complet se trouve dans [docs/guide.md](../guide.md) (en anglais) et dans [docs/guia.md](../guia.md) (en espagnol).

## Installation

Steerline nécessite **OCS 2026.52** (API d'extensions 81) sous Windows, Linux ou macOS, en x86_64 ou ARM. Chaque modification est testée sous Windows, Linux et macOS. Chaque version compile une bibliothèque pour chaque système et architecture, et teste chacune avant de la publier. Dans OCS même, il a été utilisé sous Windows x86_64 et sous Linux ; macOS n'a pas encore été essayé.

1. Dans OCS, ouvrez le gestionnaire d'extensions : **Extensions** sur la page d'accueil, ou la commande `PLUGINS`.
2. Sous **Ajouter à partir de GitHub**, collez `https://github.com/jespinolao/steerline` et choisissez **Ajouter un dépôt**.
3. Choisissez **Installer** sur Steerline.
4. Redémarrez OCS. Steerline apparaît dans son propre onglet du ruban.

## Langues

Steerline existe en **onze langues** et utilise celle choisie dans OCS : espagnol, anglais, français, allemand, italien, chinois simplifié, japonais, coréen, portugais du Brésil, polonais ou finnois. Avec tout portugais, il affiche celui du Brésil ; avec toute autre langue, l'anglais.

En chinois, en japonais et en coréen, les textes que Steerline dessine sont en anglais, car les polices du dessin peuvent ne pas en avoir les caractères. Le guide d'utilisation existe en anglais, [docs/guide.md](../guide.md), et en espagnol, [docs/guia.md](../guia.md).

## Contribuer

Les sources, corrections, nouveaux véhicules et modèles 3D sont les bienvenus, chaque dimension avec sa source publiée. Le guide de contribution est en anglais : [CONTRIBUTING.md](../../CONTRIBUTING.md).

## Soutenir le projet

Si Steerline vous est utile dans votre travail, vous pouvez soutenir son développement sur [GitHub Sponsors](https://github.com/sponsors/jespinolao).

## Licence

GPL-3.0-only, comme `ocs_plugin_api`. Voir [`LICENSE`](../../LICENSE).

Les noms des véhicules et des constructeurs, ainsi que les couleurs des modèles 3D, appartiennent à leurs propriétaires respectifs ; Steerline n'est ni affilié à eux ni approuvé par eux.
