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
  <picture>
    <source media="(prefers-reduced-motion: reduce)" srcset="img/barrido-2d.png">
    <img src="img/barrido-2d.gif" alt="Un bus urbain de 12 m tourne à gauche dans un carrefour en T sur un plan de rues. Steerline dessine son épure de giration, les traces de ses roues et sa silhouette au départ et à chaque clic." width="100%">
  </picture>
</p>

## Présentation

Steerline est une extension native d'[Open CAD Studio](https://www.opencadstudio.com) (OCS) qui montre comment un véhicule se déplace dans un dessin. Conduisez un bus, un camion ou un engin sur le plan en quelques clics : Steerline dessine la surface que balaie sa carrosserie, les traces de ses roues et sa silhouette, calculées à partir des dimensions réelles du véhicule. Il s'adresse aux projeteurs qui doivent vérifier si des bus, des poids lourds et des engins passent dans les rues, les carrefours, les rampes et les cours.

## Points forts

- **Plus de 250 véhicules** : véhicules de référence des normes publiées (AASHTO, REDEVU, DG-2018, la Norma 3.1-IC espagnole, le 道路構造令 japonais (Kozorei), le 도로구조규칙 coréen (Gujo Gyuchik), la JTG D20 chinoise, le manuel de conception routière de la SCT mexicaine, le manuel des traversées urbaines du DNIT brésilien, le guide des véhicules de référence de l'Austroads australien, les épures de giration de la RTS 18 néo-zélandaise, la VGU suédoise, le guide des carrefours de Väylävirasto, en Finlande, la WR-D-31-1 polonaise, la N100 norvégienne, la 公路路線設計規範 de Taïwan (MOTC), les Vejregler danoises, le supplément de la Colombie-Britannique au guide canadien de l'ATC (BC MoTI), le TPDM de Hong Kong et le RDM 1.3 du Kenya) et véhicules de série, bus, camions et engins avec les données du constructeur, plus vos propres **véhicules personnalisés**.
- **Chaque dimension a sa source** : chaque valeur indique le document dont elle provient.
- **Remorques et véhicules articulés** : tracteurs routiers avec semi-remorque, doubles semi-remorques et bus articulés, avec en rouge les positions qui dépassent la limite d'articulation.
- **Direction arrière et articulation centrale** : roues arrière directrices en contre-phase, direction par l'essieu arrière seul (chariots élévateurs, reach stackers), chargeuses et tombereaux articulés au centre, niveleuses qui braquent leurs roues avant et plient leur châssis, et direction par ripage.
- **Modes de conduite** : libre, arc de rayon fixe et tout droit, en marche avant ou arrière, plus des gabarits de giration et des girations en carrefour.
- **Simulation et profil de vitesse** : simulez une trajectoire à une vitesse, avec un temps de butée à butée du volant, un dévers et un frottement transversal, et dessinez la vitesse pratiquée le long de celle-ci. Le frottement transversal provient d'une table choisie pour chaque dessin, d'après le Manual de Carreteras du MOP (Chili), A Policy on Geometric Design of Highways and Streets de l'AASHTO, 2018 (États-Unis), la Norma 3.1-IC (Espagne), le DM 5 novembre 2001 (Italie), les commentaires du 道路構造令 (Kozorei, Japon) et du 도로구조규칙 (Gujo Gyuchik, Corée), la CJJ 37-2012 (Chine), la NOM-004-SEDATU-2023 et le Manual de Proyecto Geométrico de Carreteras de la SCT, 2018 (Mexique), le Manual de Carreteras: Diseño Geométrico DG-2018 du MTC (Pérou), le Manual de projeto geométrico de rodovias rurais du DNER, 1999 (Brésil), le Main Roads Supplement to the Austroads Guide to Road Design – Part 3: Geometric Design, 2026 (Australie-Occidentale), le Guide to Road Design Part 3: Geometric Design d'Austroads, 2026 (Australie), la VGU de Trafikverket, 2024 (Suède), Tien suuntauksen suunnittelu de Liikennevirasto, 2013 (Finlande), les directives de conception des rues WR-D-24-2, 2026 (Pologne), Premisser for geometrisk utforming av veger (N-V120) de Statens vegvesen, 2022 (Norvège), la 公路路線設計規範 du MOTC, 2026 (Taïwan), les Vejregler de Vejdirektoratet, 2023 (Danemark), le BC Supplement to TAC Geometric Design Guide, 2019 (Colombie-Britannique, Canada), le Road Design Manual RDM 1.3, 2025 (Kenya) ou, déduite de ses rayons minimaux, le rapport Sétra 2006 (France).
- **Plan, vue de côté et 3D** : une fiche du véhicule avec son plan, sa vue de côté et ses cotes, et des modèles 3D le long de la trajectoire.
- **Unités par dessin** : celles du dessin, ou choisies pour lui parmi les unités qu'offre OCS (millimètres, centimètres, mètres, kilomètres, pouces, pieds, milles et yards).

<p align="center">
  <picture>
    <source media="(prefers-reduced-motion: reduce)" srcset="img/barrido-3d.png">
    <img src="img/barrido-3d.gif" alt="La même giration en 3D : le modèle du bus parcourt la rue et laisse son épure sur la chaussée, et sur le trottoir à l'intérieur du virage." width="100%">
  </picture>
</p>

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

Steerline parle la langue choisie dans OCS : espagnol, anglais, français, allemand, italien, chinois simplifié, japonais, coréen, portugais du Brésil, polonais ou finnois. Tout portugais, y compris celui du Portugal, affiche le portugais du Brésil ; toute autre langue, y compris le chinois traditionnel, affiche l'anglais. En chinois, en japonais et en coréen, les textes que Steerline dessine (la fiche du véhicule, le profil de vitesse et les étiquettes des gabarits) sont en anglais, car les polices du dessin peuvent ne pas en avoir les caractères ; les noms que vous donnez à vos propres véhicules sont dessinés tels que vous les avez écrits. Un changement de langue atteint Steerline sans redémarrer OCS : depuis OCS 2026.49 (PR #3852 d'OCS), OCS redémarre ses extensions dans la nouvelle langue. Le guide d'utilisation existe en anglais, [docs/guide.md](../guide.md), et en espagnol, [docs/guia.md](../guia.md).

## Contribuer

Les sources, corrections, nouveaux véhicules et modèles 3D sont les bienvenus, chaque dimension avec sa source publiée. Le guide de contribution est en anglais : [CONTRIBUTING.md](../../CONTRIBUTING.md).

## Soutenir le projet

Si Steerline vous est utile dans votre travail, vous pouvez soutenir son développement sur [GitHub Sponsors](https://github.com/sponsors/jespinolao).

## Licence

GPL-3.0-only, comme `ocs_plugin_api`. Voir [`LICENSE`](../../LICENSE).

Les noms des véhicules et des constructeurs, ainsi que les couleurs des modèles 3D, appartiennent à leurs propriétaires respectifs ; Steerline n'est ni affilié à eux ni approuvé par eux.
