# Steerline en français, traduit du catalogue espagnol (es-ES), qui est
# l'original. Une langue que Steerline n'a pas affiche l'anglais, comme
# Open CAD Studio.
#
# Les clés (à gauche du « = ») ne se traduisent pas, pas plus que les noms
# de commande (STLN …), de calque (STEERLINE-…) ou d'enregistrement. Chaque
# { $valeur } garde le même nom. Les nombres arrivent déjà écrits, avec la
# virgule décimale.
#
# Terminologie : celle des guides du Cerema et du Sétra (épure de giration,
# empattement, porte-à-faux, rayon de braquage, dévers, frottement
# transversal, tracteur routier, semi-remorque).

## L'extension

plugin =
    .description = Épures de giration de véhicules : la surface balayée par les bus et les poids lourds sur le plan.

## Textes communs

common =
    .ok = OK
    .close = Fermer
    .cancel = Annuler
    .point-not-valid = Le point n'est pas valide.
    .pick-an-entity = Sélectionnez une entité d'une trajectoire.
    .pick-the-path = Sélectionnez la trajectoire :

## Le ruban : groupes et boutons. Un saut de ligne coupe une étiquette en deux.

ribbon =
    .vehicle = Véhicule
    .library = Bibliothèque
    .create-vehicle =
        Créer un
        véhicule
    .path = Trajectoire
    .drive = Conduire
    .follow =
        Suivre
        une ligne
    .continue = Continuer
    .continue-as-new = Continuer comme nouvelle
    .copy-and-continue = Copier et continuer
    .corner = Carrefour
    .free = Libre
    .straight = Tout droit
    .arc = Arc
    .reverse = Marche arrière
    .edit = Modifier
    .remove-segment = Retirer un tronçon
    .change-vehicle =
        Changer de
        véhicule
    .uncouple = Dételer
    .couple = Atteler
    .sheet = Fiche
    .simulate = Simuler
    .profile = Profil
    .clearance = Collisions
    .view-3d = Vue 3D
    .delete = Supprimer
    .settings = Paramètres
    .commands = Commandes

## La ligne de commande

commands =
    .extra-word = « { $word } » en trop.
    .unknown = Commande inconnue : { $command }.
    .action = Action <DRIVE> :
    .vehicle-id = Identifiant du véhicule <aucun> :

## La boîte « Commandes de Steerline » (STLN COMMANDS) : ce que fait chaque
## commande, en une ligne. L'extension ajoute la commande, non traduite.

help =
    .ask = Demande l'action ; Entrée conduit.
    .drive = Conduit le véhicule courant sur le plan.
    .follow = Conduit le véhicule courant le long d'une ligne déjà dessinée.
    .continue = Poursuit une trajectoire là où elle s'est arrêtée.
    .continue-new = Nouvelle trajectoire depuis la fin d'une autre, qui ne change pas.
    .copy = Duplique une trajectoire et poursuit la copie.
    .edit = Modifie les clics d'une trajectoire.
    .remove-segment = Retire le dernier tronçon d'une trajectoire dessinée.
    .change-vehicle = Refait une trajectoire avec ce véhicule ou un de la bibliothèque.
    .uncouple = Laisse la remorque en un point et continue avec le seul tracteur.
    .couple = Réattelle la remorque d'une trajectoire dételée.
    .free = Mode par défaut : le véhicule suit le curseur.
    .straight = En conduisant, chaque point garde la direction actuelle.
    .arc = Arc de rayon fixe ; le point fixe son angle.
    .reverse = En conduisant, alterne entre marche arrière et marche avant.
    .steering = Réglage avancé : rayon de braquage des modes Libre et Arc.
    .sheet = Fiche du véhicule à côté de la trajectoire.
    .simulate = Simule une trajectoire à une vitesse et la dessine par-dessus.
    .profile = Vitesse pratiquée le long d'une trajectoire.
    .clearance = Marque les endroits où la trajectoire touche une bordure ou un obstacle.
    .view-3d = Affiche ou masque les véhicules 3D sur la trajectoire.
    .template = Giration type du véhicule, avec ses rayons cotés.
    .corner = Giration de tout angle avec entrée, sortie et étiquettes.
    .style = Couleur, type de ligne, épaisseur et remplissage des trajectoires.
    .delete = Supprime une trajectoire dessinée.
    .library = Liste les véhicules ou choisit le véhicule courant.
    .custom = Définit un véhicule personnalisé à partir de ce véhicule ou du courant.
    .settings = Unités du dessin, norme du frottement transversal et style des trajectoires.
    .commands = Liste ces commandes.

commands-dialog =
    .title = Commandes de Steerline
    .prompt = Fermez la boîte de dialogue « Commandes de Steerline » :

## Le véhicule courant et la conduite en cours

steerline =
    .no-drive = Aucune conduite en cours.
    .other-drawing = La conduite était dans un autre dessin.
    .not-found-with-rejected = { $error } Véhicules personnalisés refusés : { $reasons }
    .no-such-vehicle = Aucun véhicule n'a l'identifiant « { $id } ».
    .rejected = Véhicule personnalisé refusé : { $reason }
    .current-vehicle-missing = Le véhicule courant « { $id } » est introuvable.

## STLN FINISH

mailbox =
    .nothing = Steerline n'a rien à terminer.
    .superseded = Rien n'a été dessiné : une autre commande a commencé avant.
    .other-drawing = Rien n'a été dessiné : la trajectoire était dans un autre dessin.

## Ce qui est mémorisé d'une session à l'autre

remember =
    .not-saved = Le véhicule courant n'a pas pu être mémorisé dans { $path }.

## Unités du dessin : les noms d'OCS (son catalogue fr-FR), sauf
## Kilomètres, qu'OCS écrit « Kilométrages »

units =
    .from-drawing = Selon le dessin
    .millimeters = Millimètres
    .centimeters = Centimètres
    .meters = Mètres
    .kilometers = Kilomètres
    .inches = Pouces
    .feet = Pieds
    .miles = Milles
    .yards = Yards

## Pourquoi un enregistrement sauvegardé ne se lit pas (paramètres ou style)

record =
    .unknown-format = son format est inconnu
    .cut-or-invalid = son texte est tronqué ou n'est pas valide
    .newer = il a été enregistré par un Steerline plus récent (format { $version } ; cette version lit jusqu'au { $known })
    .missing-data = une valeur manque ou n'a pas le format attendu
    .no-version = il n'indique pas sa version

## D'où vient la hauteur d'un élément

height =
    .published = constructeur
    .design = norme
    .reference = référence
    .declared = déclarée
    .no-source = sans source

## STLN SETTINGS et STLN STYLE : la boîte de dialogue, avec ses trois
## sections

settings =
    .title = Paramètres de Steerline
    .units = Unités
    .drawing-units = Unités de dessin :
    .standard = Norme
    .side-friction-table = Table de frottement transversal :
    .style = Style
    .prompt = Remplissez la boîte de dialogue « Paramètres de Steerline » :

## La norme du frottement transversal : son nom dans la liste des Paramètres,
## son nom court dans la note des boîtes de dialogue, la fiche et le profil,
## ainsi que l'erreur d'une table enregistrée par une version plus récente.
## Les noms des normes ne se traduisent pas.

standard =
    .mop = MOP (Chili)
    .aashto = AASHTO (États-Unis)
    .es-3-1-ic = Norma 3.1-IC (Espagne)
    .fr-setra-2006 = Sétra 2006, confort (France)
    .it-dm-2001-extraurbane = DM 2001 extraurbane (Italie)
    .it-dm-2001-urbane = DM 2001 urbane (Italie)
    .jp-kozorei = Kozorei (Japon)
    .kr-gujo = Gujo Gyuchik (Corée)
    .cn-cjj-37 = CJJ 37-2012 (Chine)
    .mx-nom-004 = NOM-004-SEDATU-2023 (Mexique)
    .mx-sct-2018 = SCT 2018, intersecciones (Mexique)
    .pe-dg-2018 = DG-2018 (Pérou)
    .br-dner-1999 = DNER 1999 (Brésil)
    .au-mrwa-2026 = MRWA 2026 (Australie-Occidentale)
    .au-austroads-2026 = Austroads 2026 (Australie)
    .se-vgu-2024 = VGU 2024 (Suède)
    .fi-lo-30 = LO 30/2013 (Finlande)
    .pl-wr-d-24 = WR-D-24-2 (Pologne)
    .no-v120 = N-V120 (Norvège)
    .tw-motc-2026 = MOTC 2026 (Taïwan)
    .dk-vejregler-2023 = Vejregler 2023 (Danemark)
    .ca-bc-moti-2019 = BC MoTI 2019 (Canada)
    .ke-rdm-2025 = RDM 1.3 (Kenya)
    .py-mopc-2019 = MOPC 2019 (Paraguay)
    .id-pdgj-2021 = PDGJ 2021 (Indonésie)
    .il-hanchayot-2020 = Hanchayot 2020 (Israël)
    .za-red-book-2000 = Red Book 2000 (Afrique du Sud)
    .gh-rdg-2023 = RDG 2023 (Ghana)
    .hn-soptravi-1996 = SOPTRAVI 1996 (Honduras)
    .am-hhshn-2022 = HHShN 32-01 (Arménie)
    .mz-ane-2019 = ANE 2019 (Mozambique)
    .us-ca-hdm-2023 = HDM 2023 (Californie)
    .tz-rgdm-2011 = RGDM 2011 (Tanzanie)
    .zm-rda-2019 = RDA 2019 (Zambie)
    .mw-lvrm-2020 = LVRM 2020 (Malawi)
    .et-era-2013 = ERA 2013 (Éthiopie)
    .ss-mrb-2013 = MRB 2013 routes non revêtues (Soudan du Sud)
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
    .ss-mrb-2013-short = MRB 2013 routes non revêtues
    .newer = La table de frottement transversal du dessin a été enregistrée par un Steerline plus récent.

## STLN LIBRARY : la boîte de la bibliothèque de véhicules

library =
    .title = Bibliothèque de véhicules — Sélectionner le véhicule courant
    .change-title = Bibliothèque de véhicules — Changer de véhicule
    .select = Sélectionner le véhicule
    .prompt = Sélectionnez un véhicule dans la boîte de dialogue :
    .no-vehicles = Aucun véhicule disponible.
    .category = Catégorie / Norme
    .vehicle = Véhicule
    .view = Vue
    .view-side = Côté
    .view-plan = Plan
    .view-3d = 3D
    .dimensions = Dimensions
    .turning-and-configuration = Giration et configuration
    .overall-length = Longueur hors tout
    .width = Largeur
    .max-width = Largeur maximale
    .wheelbase = Empattement
    .wheelbase-unit-1 = Empattement · élément 1
    .front-overhang = Porte-à-faux avant
    .front-overhang-unit-1 = Porte-à-faux av. · élément 1
    .rear-overhang = Porte-à-faux arrière
    .rear-overhang-unit-1 = Porte-à-faux arr. · élément 1
    .overall-height = Hauteur hors tout
    .height-of-unit = Hauteur · élément { $unit }
    .no-data = Pas de donnée
    .min-front-axle-radius = Rayon min. à l'essieu avant
    .outer-tyre-radius = Rayon au bord du pneu avant extérieur
    .max-steer = Braquage maximal
    .steering = Direction
    .rear-only = Essieu arrière seul
    .skid-steer = Direction par ripage
    .articulated = Articulation centrale
    .front-steer-articulated = Roues avant et articulation
    .outer-front-wheel-radius = Rayon au centre de la roue avant extérieure
    .rear-lock = Braquage arrière maximal
    .max-articulation = Articulation maximale
    .variant = Variante
    .market = Marché

## Bibliothèque : les catégories de la liste. « Série » : les véhicules du
## commerce, avec les données du constructeur.

category =
    .all = Toutes les catégories
    .redevu = Chili — REDEVU
    .red-urban = Chili — Bus urbains RED
    .aashto = AASHTO
    .dg2018 = DG-2018
    .es-3-1-ic = Espagne — 3.1-IC
    .jp-kozorei = Japon — Kozorei
    .kr-gujo = Corée — Gujo Gyuchik
    .cn-jtg-d20 = Chine — JTG D20
    .mx-sct = Mexique — SCT
    .br-dnit = Brésil — DNIT
    .au-austroads = Australie — Austroads
    .nz-rts18 = Nouvelle-Zélande — RTS 18
    .se-vgu = Suède — VGU
    .fi-vayla = Finlande — Väylävirasto
    .pl-wrd31 = Pologne — WR-D-31-1
    .no-n100 = Norvège — N100
    .tw-motc = Taïwan — MOTC
    .dk-vejregler = Danemark — Vejregler
    .ca-bc-moti = Canada (Colombie-Britannique) — BC MoTI
    .hk-tpdm = Hong Kong — TPDM
    .ke-rdm = Kenya — RDM 1.3
    .nl-crow = Pays-Bas — CROW
    .ss-mrb = Soudan du Sud — MRB
    .lr-mpw = Liberia — MPW
    .sl-slra = Sierra Leone — SLRA
    .ug-urdm = Ouganda — URDM
    .et-era = Éthiopie — ERA
    .lt-r3601 = Lituanie — R 36-01
    .la-rdm = Laos — RDM
    .mw-lvrm = Malawi — LVRM
    .ng-fmw = Nigeria — FMW
    .zm-rda = Zambie — RDA
    .tz-rgdm = Tanzanie — RGDM
    .ca-on-mto = Canada (Ontario) — MTO
    .ca-ab-hgdg = Canada (Alberta) — HGDG
    .us-ca-hdm = États-Unis (Californie) — HDM
    .ua-hbn = Ukraine — HBN V.2.3-555
    .mz-ane = Mozambique — ANE
    .am-hhshn = Arménie — HHShN 32-01
    .hr-hc = Croatie — HC
    .hn-soptravi = Honduras — SOPTRAVI
    .gh-rdg = Ghana — RDG
    .is-vhr = Islande — Veghönnunarreglur
    .sk-ssc = Slovaquie — SSC
    .cz-metodika = Tchéquie — Metodika 2015
    .za-redbook = Afrique du Sud — Red Book 2000
    .il-hanchayot = Israël — Hanchayot
    .lv-lvc = Lettonie — LVC
    .ie-dngeo = Irlande — DN-GEO-03060
    .id-pdgj = Indonésie — PDGJ
    .car = Série — Voiture / Berline
    .suv = Série — SUV
    .pickup = Série — Pick-up
    .van = Série — Fourgon
    .truck = Série — Camion
    .tractor = Série — Tracteur routier
    .bus = Série — Bus
    .motorcycle = Série — Moto
    .cycles = Série — Cycles
    .commercial = Série
    .emergency = Spécial — Secours
    .fire = Spécial — Pompiers
    .port = Spécial — Portuaire
    .heavy-haulage = Spécial — Transport exceptionnel
    .mining = Spécial — Mines
    .mobile-crane = Spécial — Grue mobile
    .construction = Spécial — Engins de chantier
    .custom = Personnalisés

## Les noms des véhicules : un attribut de `vehicle` par id de véhicule
## (l'espagnol lit le nom de chaque fichier de véhicule). Un véhicule sans ses
## remorques porte cette marque.

names =
    .uncoupled = { $name } (sans remorque)

## Les véhicules inclus, par id. Les noms des normes et des constructeurs
## restent ; la variante entre parenthèses se traduit, et le marché qu'elle
## contient doit être celui de `market`, que la bibliothèque affiche à part.
## Les nombres décimaux s'écrivent avec une virgule.

vehicle =
    .aashto-a-bus = Autobus articulé A-BUS 18,29 m (AASHTO)
    .aashto-bus-12 = Autocar interurbain BUS-12 12,36 m (AASHTO)
    .aashto-bus-14 = Autocar interurbain BUS-14 13,86 m (AASHTO)
    .aashto-city-bus = Autobus urbain CITY-BUS 12,19 m (AASHTO)
    .aashto-mh = Camping-car MH 9,15 m (AASHTO)
    .aashto-mh-b = Camping-car avec remorque porte-bateau MH/B 16,16 m (AASHTO)
    .aashto-p = Voiture particulière P 5,79 m (AASHTO)
    .aashto-p-b = Voiture avec remorque porte-bateau P/B 12,80 m (AASHTO)
    .aashto-p-t = Voiture avec caravane P/T 14,84 m (AASHTO)
    .aashto-s-bus-11 = Autobus scolaire S-BUS-11 10,91 m (AASHTO)
    .aashto-s-bus-12 = Autobus scolaire S-BUS-12 12,19 m (AASHTO)
    .aashto-su-12 = Camion à 3 essieux SU-12 12,04 m (AASHTO)
    .aashto-su-9 = Camion à 2 essieux SU-9 9,14 m (AASHTO)
    .aashto-wb-12 = Tracteur routier avec semi-remorque WB-12 13,87 m (AASHTO)
    .aashto-wb-19 = Tracteur routier avec semi-remorque WB-19 21,03 m (AASHTO)
    .aashto-wb-20 = Tracteur routier avec semi-remorque WB-20 22,40 m (AASHTO)
    .aashto-wb-20d = Double semi-remorque WB-20D 22,04 m (AASHTO)
    .aashto-wb-28d = Train double Rocky Mountain WB-28D 29,67 m (AASHTO)
    .aashto-wb-33d = Train double Turnpike WB-33D 34,75 m (AASHTO)
    .am-hhshn-automovil = Voiture particulière 4,90 m (HHShN 32-01)
    .am-hhshn-bus = Autobus à 3 essieux 15,00 m (HHShN 32-01)
    .am-hhshn-camion = Camion 12,00 m (HHShN 32-01)
    .am-hhshn-camion-remolque = Camion avec remorque 19,80 m (HHShN 32-01)
    .am-hhshn-semirremolque = Tracteur routier avec semi-remorque 16,50 m (HHShN 32-01)
    .au-austroads-automovil = Voiture particulière 5,20 m (Austroads)
    .au-austroads-automovil-remolque = Voiture particulière avec remorque 17,60 m (Austroads)
    .au-austroads-bitren-25 = Train double de type B 25,00 m (Austroads)
    .au-austroads-bitren-26 = Train double de type B 26,00 m (Austroads)
    .au-austroads-bus-articulado = Bus articulé 19,00 m (Austroads)
    .au-austroads-bus-rigido-largo = Autobus rigide long 14,50 m (Austroads)
    .au-austroads-camion-bus-rigido = Camion ou autobus rigide 12,50 m (Austroads)
    .au-austroads-semirremolque = Tracteur routier avec semi-remorque 19,00 m (Austroads)
    .au-austroads-semirremolque-largo = Tracteur routier avec semi-remorque longue 25,00 m (Austroads)
    .au-austroads-tren-tipo-1 = Train routier de type I 36,20 m (Austroads)
    .au-austroads-tritren = Train triple de type B 35,40 m (Austroads)
    .au-austroads-vehiculo-servicio = Véhicule de service 8,80 m (Austroads)
    .br-dnit-bt7 = Train double de type B à 7 essieux BT7 19,80 m (DNIT)
    .br-dnit-bt9 = Train double de type B à 9 essieux BT9 25,00 m (DNIT)
    .br-dnit-btl = Train double de type B long à 9 essieux BTL 30,00 m (DNIT)
    .br-dnit-ca = Tracteur routier avec semi-remorque CA 18,60 m (DNIT)
    .br-dnit-cg = Tracteur routier avec semi-remorque porte-voitures CG 22,40 m (DNIT)
    .br-dnit-co = Camion ou autobus conventionnel CO 9,10 m (DNIT)
    .br-dnit-o = Autobus urbain long O 12,20 m (DNIT)
    .br-dnit-or = Autocar interurbain OR 14,00 m (DNIT)
    .br-dnit-vp = Véhicule léger VP 5,80 m (DNIT)
    .ca-ab-hgdg-automovil = Voiture particulière P 5,80 m (HGDG)
    .ca-ab-hgdg-automovil-casa-rodante = Voiture avec caravane Pt 14,90 m (HGDG)
    .ca-ab-hgdg-bitren-wb23 = Train double de type B WB-23 25,00 m (HGDG)
    .ca-ab-hgdg-bus-articulado = Autobus articulé A-BUS 18,40 m (HGDG)
    .ca-ab-hgdg-bus-interurbano = Autocar interurbain I-BUS 12,20 m (HGDG)
    .ca-ab-hgdg-bus-urbano = Autobus urbain BUS 12,10 m (HGDG)
    .ca-ab-hgdg-camion = Camion à 2 essieux SU9 9,10 m (HGDG)
    .ca-ab-hgdg-doble-wb28 = Train double Rocky Mountain WB-28 31,00 m (HGDG)
    .ca-ab-hgdg-doble-wb36 = Train double Turnpike WB-36 38,00 m (HGDG)
    .ca-ab-hgdg-semirremolque-wb12 = Tracteur routier avec semi-remorque WB-12 15,20 m (HGDG)
    .ca-ab-hgdg-semirremolque-wb15 = Tracteur routier avec semi-remorque WB-15 16,70 m (HGDG)
    .ca-ab-hgdg-semirremolque-wb17 = Tracteur routier avec semi-remorque WB-17 19,50 m (HGDG)
    .ca-ab-hgdg-semirremolque-wb21 = Tracteur routier avec semi-remorque WB-21 25,00 m (HGDG)
    .ca-ab-hgdg-tracto-maderero = Tracteur grumier avec dolly jeep et arrière-train forestier LOG 30,50 m (HGDG)
    .ca-ab-hgdg-triple-wb33 = Triple semi-remorque WB-33 35,00 m (HGDG)
    .ca-bc-camion-maderero = Camion grumier avec remorque LG3 21,78 m (BC MoTI)
    .ca-bc-doble-rmd31 = Train double Rocky Mountain RMD31 31,00 m (BC MoTI)
    .ca-bc-doble-rmd32 = Train double Rocky Mountain RMD32 32,00 m (BC MoTI)
    .ca-bc-doble-tpd41 = Train double Turnpike TPD41 40,97 m (BC MoTI)
    .ca-bc-semirremolque-wb15 = Tracteur routier avec semi-remorque WB-15 19,55 m (BC MoTI)
    .ca-bc-semirremolque-wb24 = Tracteur routier avec semi-remorque WB-24 34,70 m (BC MoTI)
    .ca-bc-tracto-maderero = Tracteur grumier avec dolly jeep et arrière-train forestier LG5 22,67 m (BC MoTI)
    .ca-on-mto-bus = Autocar interurbain B-12 12,20 m (MTO)
    .ca-on-mto-doble-lcv = Train double Turnpike LCV 40,00 m (MTO)
    .ca-on-mto-semirremolque-wb15 = Tracteur routier avec semi-remorque WB-15 16,80 m (MTO)
    .ca-on-mto-semirremolque-wb175 = Tracteur routier avec semi-remorque WB-17,5 19,50 m (MTO)
    .ca-on-mto-semirremolque-wb205 = Tracteur routier avec semi-remorque WB-20,5 22,30 m (MTO)
    .cn-jtg-d20-bus-articulado = Bus articulé 18,00 m (JTG D20)
    .cn-jtg-d20-camion = Camion 12,00 m (JTG D20)
    .cn-jtg-d20-turismo = Voiture particulière 6,00 m (JTG D20)
    .cz-metodika-automovil = Voiture particulière O1 4,74 m (Metodika 2015)
    .cz-metodika-bus-3-ejes = Autobus à 3 essieux BUS15 14,95 m (Metodika 2015)
    .cz-metodika-camion = Camion N2 10,10 m (Metodika 2015)
    .cz-metodika-semirremolque = Tracteur routier avec semi-remorque NS 16,50 m (Metodika 2015)
    .dg2018-b2 = Autobus à deux essieux B2 13,20 m (DG-2018)
    .dg2018-b3-1 = Autobus à trois essieux B3-1 14,00 m (DG-2018)
    .dg2018-b4-1 = Autobus à quatre essieux B4-1 15,00 m (DG-2018)
    .dg2018-ba-1 = Autobus articulé BA-1 18,30 m (DG-2018)
    .dg2018-c2r1 = Remorque simple C2R1 23,00 m (DG-2018)
    .dg2018-t2s1 = Semi-remorque simple T2S1 20,50 m (DG-2018)
    .dg2018-t3s2s1s2 = Semi-remorque et remorque T3S2S1S2 23,00 m (DG-2018)
    .dg2018-t3s2s2 = Double semi-remorque T3S2S2 23,00 m (DG-2018)
    .dg2018-t3s3 = Semi-remorque simple T3S3 20,50 m (DG-2018)
    .dk-vr-automovil = Voiture particulière 4,80 m (Vejregler)
    .dk-vr-bus-12 = Autobus 12,00 m (Vejregler)
    .dk-vr-bus-13 = Autobus à 3 essieux 13,70 m (Vejregler)
    .dk-vr-bus-15 = Autobus à 3 essieux 15,00 m (Vejregler)
    .dk-vr-bus-biarticulado = Autobus bi-articulé 25,00 m (Vejregler)
    .dk-vr-camion = Camion 12,00 m (Vejregler)
    .dk-vr-camion-recolector = Benne à ordures 9,62 m (Vejregler)
    .dk-vr-camion-remolque = Camion avec remorque 18,75 m (Vejregler)
    .dk-vr-casa-rodante = Camping-car 7,50 m (Vejregler)
    .dk-vr-semirremolque = Tracteur routier avec semi-remorque 16,50 m (Vejregler)
    .dk-vr-tractor-barredor = Tracteur-balayeuse avec remorque 6,86 m (Vejregler)
    .dk-vr-transporte-especial = Tracteur routier avec semi-remorque spéciale 22,00 m (Vejregler)
    .dk-vr-tren-modular = Train modulaire B double 25,18 m (Vejregler)
    .es31ic-autobus-articulado = Autobus articulé 18,75 m (3.1-IC)
    .es31ic-autobus-rigido = Autobus rigide à 3 essieux 15,00 m (3.1-IC)
    .es31ic-camion-ligero = Camion léger 10,55 m (3.1-IC)
    .es31ic-furgon = Fourgon 6,35 m (3.1-IC)
    .es31ic-tren-de-carretera = Train routier 18,75 m (3.1-IC)
    .es31ic-turismo = Voiture particulière 4,80 m (3.1-IC)
    .es31ic-vehiculo-articulado = Véhicule articulé 16,50 m (3.1-IC)
    .et-era-bus = Autobus DV3 12,10 m (ERA)
    .et-era-camion = Camion DV2 11,00 m (ERA)
    .et-era-semirremolque = Tracteur routier avec semi-remorque DV4 15,00 m (ERA)
    .et-era-utilitario = Véhicule utilitaire 4×4 DV1 5,80 m (ERA)
    .fi-vayla-automovil = Voiture particulière 5,00 m (Väylävirasto)
    .fi-vayla-bus = Autobus 13,50 m (Väylävirasto)
    .fi-vayla-camion = Camion 8,00 m (Väylävirasto)
    .fi-vayla-camion-remolque = Camion avec remorque 30,60 m (Väylävirasto)
    .fi-vayla-semirremolque-remolque = Tracteur routier avec semi-remorque et remorque 34,50 m (Väylävirasto)
    .fi-vayla-tren-modular = Camion modulaire avec remorque 25,25 m (Väylävirasto)
    .ficha-ambulancia-sprinter-419 = Mercedes-Benz Sprinter 419 CDI · Ambulance L3H2 (International)
    .ficha-automovil-toyota-auris = Toyota Auris T2 · jantes 15 pouces (Royaume-Uni)
    .ficha-automovil-toyota-aygo-x = Toyota Aygo X 1,0 · jantes 17 pouces (Royaume-Uni)
    .ficha-automovil-toyota-corolla-hatch-2023 = Toyota Corolla Hatchback 2023 · jantes 16 pouces (Royaume-Uni)
    .ficha-automovil-toyota-corolla-touring-2023 = Toyota Corolla Touring Sports 2023 · jantes 16 pouces (Royaume-Uni)
    .ficha-automovil-toyota-gt86-2017 = Toyota GT86 2017 · jantes 17 pouces (Europe)
    .ficha-automovil-toyota-prius-2021 = Toyota Prius 2021 · jantes 15 pouces (Royaume-Uni)
    .ficha-automovil-toyota-yaris-2022 = Toyota Yaris Hybrid 2022 · jantes 16 pouces (Royaume-Uni)
    .ficha-barredora-schmidt-swingo-200 = Schmidt Swingo 200+ · 2 balais (International)
    .ficha-bicicleta = Vélo
    .ficha-bomberos-rosenbauer-l32a-xs = Rosenbauer L32A-XS · Échelle de 32 m sur MB Econic 2635 L 6×2/4 ENA (International)
    .ficha-bomberos-unimog-u5023-varus = Mercedes-Benz Unimog U 5023 · Schlingmann VARUS TLF-W (porte-à-faux estimés)
    .ficha-bus-alexander-dennis-enviro200-108 = Alexander Dennis Enviro200 · 10,8 m (Royaume-Uni)
    .ficha-bus-alexander-dennis-enviro200-89 = Alexander Dennis Enviro200 · 8,9 m (Royaume-Uni)
    .ficha-bus-alexander-dennis-enviro400-115 = Alexander Dennis Enviro400 · autobus à deux niveaux 11,5 m (Royaume-Uni)
    .ficha-bus-alexander-dennis-enviro400ev = Alexander Dennis Enviro400EV · autobus à deux niveaux 11,1 m (Royaume-Uni)
    .ficha-bus-alexander-dennis-enviro400ev-londres = Alexander Dennis Enviro400EV · autobus à deux niveaux 10,5 m, Londres (Royaume-Uni)
    .ficha-bus-bluebus-12 = Bluebus 12 m (France)
    .ficha-bus-eletra-basico-piso-alto = Eletra e-Bus Básico Piso Alto (Brésil)
    .ficha-bus-eletra-basico-piso-baixo = Eletra e-Bus Básico Piso Baixo (Brésil)
    .ficha-bus-eletra-escolar = Eletra e-Bus Escolar (Brésil)
    .ficha-bus-fuso-aero-star-mp38fkfw = Mitsubishi Fuso Aero Star · 2PG-MP38FKFW, empattement 4,995 m (Japon)
    .ficha-bus-fuso-aero-star-mp38fmfw = Mitsubishi Fuso Aero Star · 2PG-MP38FMFW, empattement 5,55 m (Japon)
    .ficha-bus-fuso-rosa-lwb-standard = Fuso Rosa LWB Standard · empattement 4,55 m (Australie)
    .ficha-bus-fuso-rosa-swb-22 = Fuso Rosa SWB Deluxe · 22 places (Australie)
    .ficha-bus-heuliez-gx-337-elec = Heuliez GX 337 ELEC (France)
    .ficha-bus-heuliez-gx-437-elec = Heuliez GX 437 ELEC (France)
    .ficha-bus-irizar-ie-bus-12 = Irizar ie bus 12 m (International)
    .ficha-bus-irizar-ie-tram-12 = Irizar ie tram 12 m (International)
    .ficha-bus-irizar-ie-tram-18 = Irizar ie tram 18 m (International)
    .ficha-bus-isuzu-erga-ev-lv828l1 = Isuzu Erga EV · ZAC-LV828L1 (Japon)
    .ficha-bus-isuzu-erga-lv290n5 = Isuzu Erga · 2WG-LV290N5, empattement 5,3 m (Japon)
    .ficha-bus-isuzu-erga-lv290q5 = Isuzu Erga · 2WG-LV290Q5, empattement 6,0 m (Japon)
    .ficha-bus-isuzu-erga-mio-lr290j6 = Isuzu Erga Mio · 2WG-LR290J6 (Japon)
    .ficha-bus-iveco-urbanway-12-gnc = IVECO Urbanway 12 m GNC (France)
    .ficha-bus-iveco-urbanway-18-gnc = IVECO Urbanway 18 m GNC (France)
    .ficha-bus-marcopolo-paradiso-1800dd = Marcopolo Paradiso G8 1800 DD · Autocar à deux niveaux 15 m 8×2 (International)
    .ficha-bus-menarini-citymood-10 = Menarini Citymood 10 (Italie)
    .ficha-bus-menarini-citymood-12 = Menarini Citymood 12 (Italie)
    .ficha-bus-menarini-citymood-12e = Menarini Citymood 12e (Italie)
    .ficha-bus-menarini-citymood-18 = Menarini Citymood 18 (International)
    .ficha-bus-mercedes-benz-citaro-k = Mercedes-Benz Citaro K (Royaume-Uni)
    .ficha-bus-mercedes-benz-ecitaro = Mercedes-Benz eCitaro (International)
    .ficha-bus-mercedes-benz-ecitaro-g = Mercedes-Benz eCitaro G (International)
    .ficha-bus-toyota-sora-yv828la = Toyota SORA · ZBC-YV828LA (Japon)
    .ficha-bus-volvo-7900-electric-articulated-18 = Volvo 7900 Electric Articulated · 18,0 m (International)
    .ficha-bus-volvo-access-euro-6 = Volvo Access Euro 6 (Mexique)
    .ficha-bus-volvo-procity-euro-6 = Volvo Procity Euro 6 (Mexique)
    .ficha-bus-wrightbus-new-routemaster = Wrightbus New Routemaster · autobus à deux niveaux 11,2 m, Londres (Royaume-Uni)
    .ficha-bus-wrightbus-streetdeck-106 = Wrightbus StreetDeck Ultroliner · autobus à deux niveaux 10,6 m, Londres (Royaume-Uni)
    .ficha-camabaja-tracto-fontaine-55t = Kenworth T880 6×4 + Porte-engins surbaissé Fontaine Magnitude 55H à 3 essieux (États-Unis)
    .ficha-camion-hino-300-616-tolva-2525 = Hino 300 616 benne courte · empattement 2,525 m (Australie)
    .ficha-camion-hino-300-717-tolva = Hino 300 717 benne large · empattement 3,43 m (Australie)
    .ficha-camion-mixer-arocs-3236 = Mercedes-Benz Arocs 3236 B 8×4/4 · Malaxeur Liebherr HTM 905 (International)
    .ficha-camion-recolector-econic-faun = Mercedes-Benz Econic 2630 L 6×2/4 ENA · Benne à ordures FAUN Variopress 22 m³ (Allemagne)
    .ficha-cargador-cat-950gc = Caterpillar 950 GC · Chargeuse sur pneus articulée (International)
    .ficha-dumper-cat-745 = Caterpillar 745 · Tombereau articulé 6×6 (International)
    .ficha-excavadora-cat-320 = Caterpillar 320 · Pelle hydraulique sur chenilles (International)
    .ficha-furgon-iveco-daily-42s-3520-2026 = IVECO Daily 42S Van 2026 · empattement 3,52 m (Australie)
    .ficha-furgon-iveco-daily-42s-4100-2026 = IVECO Daily 42S Van 2026 · empattement 4,10 m (Australie)
    .ficha-grua-tadano-gr-500exl = Tadano GR-500EXL · flèche rentrée (International)
    .ficha-horquilla-linde-h25d = Linde H25 D · Série 1202 (International)
    .ficha-manipulador-manitou-mt-625-h = Manitou MT 625 H · chariot télescopique (International)
    .ficha-minero-cat-777-05 = Cat 777 (05) · benne Dual Slope (Australie)
    .ficha-minero-cat-798-ac = Cat 798 AC · standard avec déflecteurs (Indonésie)
    .ficha-minero-epiroc-st14 = Epiroc Scooptram ST14 · Chargeuse minière souterraine LHD (International)
    .ficha-minicargador-bobcat-s650 = Bobcat S650 · chargeuse compacte (International)
    .ficha-moto-honda-crf250l = Honda CRF250L · JBK-MD38 (Japon)
    .ficha-moto-honda-pcx160 = Honda PCX160 · 8BK-KF47 (Japon)
    .ficha-moto-yamaha-mt03 = Yamaha New MT-03 (Chili)
    .ficha-motoniveladora-cat-140 = Caterpillar 140 · Niveleuse (International)
    .ficha-pickup-ford-f150-xl-2024 = Ford F-150 XL Regular Cab 2024 · benne de 6,5 pieds (États-Unis)
    .ficha-pickup-toyota-hilux-hl3 = Toyota Hilux HL3 4×4 double cabine · jantes 15 pouces (Royaume-Uni)
    .ficha-portuario-kalmar-drg450 = Kalmar DRG450-60S5 · Reach stacker avec conteneur ISO 40' (International)
    .ficha-retroexcavadora-case-580n-s2 = CASE 580N Series 2 · 4×4 (Amérique latine)
    .ficha-retroexcavadora-deere-310sl = John Deere 310SL · MFWD (International)
    .ficha-rodillo-dynapac-cc1400-vi = Dynapac CC1400 VI · rouleau tandem (International)
    .ficha-sedan-toyota-camry-2002 = Toyota Camry 2,4 VVT-i · modèle 2002 (Royaume-Uni)
    .ficha-suv-toyota-chr-2024 = Toyota C-HR 1,8 Hybrid 2024 · jantes 17 pouces (Royaume-Uni)
    .ficha-suv-toyota-highlander-2021 = Toyota Highlander Hybrid 2021 · jantes 20 pouces (Royaume-Uni)
    .ficha-suv-toyota-land-cruiser-48v-2026 = Toyota Land Cruiser 48V Invincible 2026 (Royaume-Uni)
    .ficha-suv-toyota-rav4-hybrid = Toyota RAV4 Hybrid · jantes 17 pouces (Royaume-Uni)
    .ficha-tracto-hino-ss-2848 = Hino 700 SS 2848 6×4 · empattement 3,988 m (Australie)
    .ficha-triciclo-honda-gyro-canopy = Honda Gyro Canopy · 2BH-TA03 (Japon)
    .gh-rdg-automovil = Voiture particulière S-5 4,70 m (RDG)
    .gh-rdg-bus-12 = Autobus L-12 12,10 m (RDG)
    .gh-rdg-camion-12 = Camion L-12 12,10 m (RDG)
    .gh-rdg-camion-9 = Camion L-9 9,10 m (RDG)
    .gh-rdg-furgon = Fourgon M-6 6,00 m (RDG)
    .gh-rdg-semirremolque-17 = Tracteur routier avec semi-remorque T-17 16,50 m (RDG)
    .gh-rdg-semirremolque-21 = Tracteur routier avec semi-remorque T-21 21,00 m (RDG)
    .hk-tpdm-automovil = Voiture particulière 4,57 m (TPDM)
    .hk-tpdm-automovil-grande = Grande voiture particulière 5,49 m (TPDM)
    .hk-tpdm-bomberos = Camion de pompiers à plateforme 11,80 m (TPDM)
    .hk-tpdm-bus-12 = Autobus à deux niveaux 12,00 m (TPDM)
    .hk-tpdm-bus-fleetline = Autobus à deux niveaux 10,01 m (TPDM)
    .hk-tpdm-bus-ligero = Minibus 6,99 m (TPDM)
    .hk-tpdm-bus-metro = Autobus à deux niveaux 11,45 m (TPDM)
    .hk-tpdm-bus-turismo-austin = Autocar de tourisme 9,15 m (TPDM)
    .hk-tpdm-bus-turismo-bedford = Autocar de tourisme 9,09 m (TPDM)
    .hk-tpdm-camion-reparto = Camion de livraison 7,63 m (TPDM)
    .hk-tpdm-contenedor = Tracteur routier avec semi-remorque porte-conteneurs 16,00 m (TPDM)
    .hn-soptravi-automovil = Voiture particulière Ap 5,80 m (SOPTRAVI)
    .hn-soptravi-bus = Autobus B 9,10 m (SOPTRAVI)
    .hn-soptravi-semirremolque-t2-s2 = Tracteur routier avec semi-remorque T2-S2 16,00 m (SOPTRAVI)
    .hn-soptravi-semirremolque-t3-s2 = Tracteur routier avec semi-remorque T3-S2 17,90 m (SOPTRAVI)
    .hr-hc-camion-remolque = Camion avec remorque 18,75 m (HC)
    .hr-hc-camion-remolque-ejes-centrales = Camion avec remorque à essieu central 18,75 m (HC)
    .hr-hc-semirremolque = Tracteur routier avec semi-remorque 16,50 m (HC)
    .id-pdgj-automovil = Voiture particulière 4,19 m (PDGJ)
    .id-pdgj-bomberos-2-ejes = Camion de pompiers 7,73 m (PDGJ)
    .id-pdgj-bomberos-3-ejes = Camion de pompiers 9,93 m (PDGJ)
    .id-pdgj-bus-12 = Autobus 12,10 m (PDGJ)
    .id-pdgj-bus-7 = Autobus 7,26 m (PDGJ)
    .id-pdgj-bus-8 = Autobus 7,68 m (PDGJ)
    .id-pdgj-bus-urbano-12 = Autobus urbain 11,95 m (PDGJ)
    .id-pdgj-bus-urbano-7 = Autobus urbain 7,30 m (PDGJ)
    .id-pdgj-camion-12 = Camion à 2 essieux 11,95 m (PDGJ)
    .id-pdgj-camion-3-ejes = Camion à 3 essieux 11,95 m (PDGJ)
    .id-pdgj-camion-8 = Camion à 2 essieux 7,60 m (PDGJ)
    .id-pdgj-camion-9 = Camion à 2 essieux 8,85 m (PDGJ)
    .id-pdgj-minibus-5 = Minibus 5,38 m (PDGJ)
    .id-pdgj-minibus-6 = Minibus 6,17 m (PDGJ)
    .id-pdgj-semirremolque-4-ejes = Tracteur routier avec semi-remorque à 4 essieux 16,20 m (PDGJ)
    .id-pdgj-semirremolque-6-ejes = Tracteur routier avec semi-remorque à 6 essieux 16,40 m (PDGJ)
    .ie-dngeo-automovil = Voiture particulière 4,22 m (DN-GEO-03060)
    .ie-dngeo-bus = Autobus 12,00 m (DN-GEO-03060)
    .ie-dngeo-bus-articulado = Bus articulé 17,87 m (DN-GEO-03060)
    .ie-dngeo-camion = Camion 11,00 m (DN-GEO-03060)
    .ie-dngeo-camion-remolque = Camion avec remorque 18,75 m (DN-GEO-03060)
    .ie-dngeo-semirremolque = Tracteur routier avec semi-remorque 16,48 m (DN-GEO-03060)
    .il-hanchayot-automovil = Voiture particulière P 5,00 m (Hanchayot)
    .il-hanchayot-bus = Autobus urbain BUS 12,00 m (Hanchayot)
    .il-hanchayot-bus-articulado = Autobus articulé A-BUS 17,95 m (Hanchayot)
    .il-hanchayot-bus-articulado-largo = Autobus articulé BRT 18,75 m (Hanchayot)
    .il-hanchayot-camion = Camion SU 9,00 m (Hanchayot)
    .il-hanchayot-camion-remolque = Camion avec remorque WB-15 18,75 m (Hanchayot)
    .il-hanchayot-semirremolque-wb12 = Tracteur routier avec semi-remorque WB-12 14,10 m (Hanchayot)
    .il-hanchayot-semirremolque-wb15 = Tracteur routier avec semi-remorque WB-15 17,60 m (Hanchayot)
    .il-hanchayot-vehiculo-servicio = Véhicule de service SV 9,50 m (Hanchayot)
    .is-vhr-automovil = Voiture particulière 4,80 m (Veghönnunarreglur)
    .is-vhr-bus-3-ejes = Autobus à 3 essieux 15,00 m (Veghönnunarreglur)
    .is-vhr-bus-articulado = Bus articulé 18,00 m (Veghönnunarreglur)
    .is-vhr-camion = Camion 12,00 m (Veghönnunarreglur)
    .is-vhr-camion-pequeno = Petit camion 8,00 m (Veghönnunarreglur)
    .is-vhr-camion-remolque-22 = Camion avec remorque 22,00 m (Veghönnunarreglur)
    .is-vhr-camion-remolque-25 = Camion avec remorque 25,25 m (Veghönnunarreglur)
    .is-vhr-semirremolque-16 = Tracteur routier avec semi-remorque 16,50 m (Veghönnunarreglur)
    .is-vhr-semirremolque-18 = Tracteur routier avec semi-remorque 18,75 m (Veghönnunarreglur)
    .jp-kozorei-camion = Camion 12,00 m (Kozorei)
    .jp-kozorei-semirremolque = Tracteur routier avec semi-remorque 16,50 m (Kozorei)
    .jp-kozorei-turismo = Voiture particulière 4,70 m (Kozorei)
    .jp-kozorei-vehiculo-pequeno = Petit véhicule 6,00 m (Kozorei)
    .ke-rdm-bus = Autobus DV2 12,30 m (RDM 1.3)
    .ke-rdm-bus-articulado = Autobus articulé DV3 18,30 m (RDM 1.3)
    .ke-rdm-camion = Camion DV4 11,00 m (RDM 1.3)
    .ke-rdm-camion-remolque = Camion avec remorque DV7 22,00 m (RDM 1.3)
    .ke-rdm-interlink = Double semi-remorque interlink DV8 22,00 m (RDM 1.3)
    .ke-rdm-semirremolque-15 = Tracteur routier avec semi-remorque DV5 15,00 m (RDM 1.3)
    .ke-rdm-semirremolque-18 = Tracteur routier avec semi-remorque DV6 18,50 m (RDM 1.3)
    .ke-rdm-semirremolque-22 = Tracteur routier avec semi-remorque DV9 22,00 m (RDM 1.3)
    .ke-rdm-utilitario = Véhicule utilitaire 4×4 DV1 5,80 m (RDM 1.3)
    .kr-gujo-camion = Camion à 3 essieux 13,00 m (Gujo Gyuchik)
    .kr-gujo-semirremolque = Tracteur routier avec semi-remorque à 4 essieux 16,70 m (Gujo Gyuchik)
    .kr-gujo-turismo = Voiture particulière 4,70 m (Gujo Gyuchik)
    .kr-gujo-vehiculo-pequeno = Petit véhicule 6,00 m (Gujo Gyuchik)
    .la-rdm-bus-3-ejes = Autobus à 3 essieux B12 12,20 m (RDM Laos)
    .la-rdm-camion = Camion ou autobus SU 9,10 m (RDM Laos)
    .la-rdm-semirremolque-wb12 = Tracteur routier avec semi-remorque WB12 15,20 m (RDM Laos)
    .la-rdm-semirremolque-wb15 = Tracteur routier avec semi-remorque WB15 16,70 m (RDM Laos)
    .lr-mpw-bus = Autobus 12,20 m (MPW)
    .lr-mpw-camion = Camion 11,00 m (MPW)
    .lt-r3601-automovil = Voiture particulière 4,70 m (R 36-01)
    .lt-r3601-bus-2-pisos = Autobus à deux niveaux 12,00 m (R 36-01)
    .lt-r3601-bus-articulado = Bus articulé 17,40 m (R 36-01)
    .lt-r3601-bus-turismo = Autocar de tourisme 12,00 m (R 36-01)
    .lt-r3601-bus-urbano = Autobus urbain 11,48 m (R 36-01)
    .lt-r3601-camion-3-ejes = Camion à 3 essieux 9,50 m (R 36-01)
    .lt-r3601-camion-remolque = Camion avec remorque 18,00 m (R 36-01)
    .lt-r3601-furgon = Fourgon 6,00 m (R 36-01)
    .lt-r3601-recolector-2-ejes = Benne à ordures à 2 essieux 7,64 m (R 36-01)
    .lt-r3601-recolector-3-ejes = Benne à ordures à 3 essieux 9,45 m (R 36-01)
    .lt-r3601-semirremolque = Tracteur routier avec semi-remorque 15,39 m (R 36-01)
    .lv-lvc-automovil = Voiture particulière 4,88 m (LVC)
    .lv-lvc-bus-12 = Autobus à 2 essieux 12,00 m (LVC)
    .lv-lvc-bus-13 = Autobus à 3 essieux 13,70 m (LVC)
    .lv-lvc-bus-15 = Autobus à 3 essieux 14,95 m (LVC)
    .lv-lvc-bus-articulado = Bus articulé 18,00 m (LVC)
    .lv-lvc-camion-2-ejes = Camion à 2 essieux 9,22 m (LVC)
    .lv-lvc-camion-3-ejes = Camion à 3 essieux 9,70 m (LVC)
    .lv-lvc-camion-recolector = Benne à ordures 9,90 m (LVC)
    .lv-lvc-camion-remolque = Camion avec remorque 18,75 m (LVC)
    .lv-lvc-furgon = Fourgon 6,84 m (LVC)
    .lv-lvc-semirremolque = Tracteur routier avec semi-remorque 16,50 m (LVC)
    .mercedes-benz-o500u = Mercedes-Benz O 500 U
    .mw-lvrm-automovil = Voiture particulière DV1 5,00 m (LVRM)
    .mw-lvrm-bus = Autobus DV4 12,30 m (LVRM)
    .mw-lvrm-camion = Camion DV3 9,10 m (LVRM)
    .mx-sct-c = Camion à 3 essieux C 12,50 m (SCT)
    .mx-sct-de-1890 = Tracteur routier avec semi-remorque DE-1890 20,88 m (SCT)
    .mx-sct-de-1980 = Tracteur routier avec semi-remorque DE-1980 22,41 m (SCT)
    .mx-sct-de-2545 = Tracteur routier avec semi-remorque et remorque DE-2545 27,40 m (SCT)
    .mx-sct-de-2970 = Tracteur routier avec semi-remorque et remorque DE-2970 31,66 m (SCT)
    .mz-ane-bus = Autobus DV3 12,10 m (ANE)
    .mz-ane-camion = Camion DV2 11,00 m (ANE)
    .mz-ane-semirremolque = Tracteur routier avec semi-remorque DV4 15,00 m (ANE)
    .mz-ane-utilitario = Véhicule utilitaire 4×4 DV1 5,80 m (ANE)
    .ng-fmw-automovil = Voiture particulière 4,80 m (FMW)
    .ng-fmw-bus = Autobus 12,30 m (FMW)
    .ng-fmw-camion = Camion 9,10 m (FMW)
    .ng-fmw-semirremolque = Tracteur routier avec semi-remorque WB-15 17,00 m (FMW)
    .nl-crow-ambulancia = Ambulance 6,27 m (CROW)
    .nl-crow-automovil = Voiture particulière 4,88 m (CROW)
    .nl-crow-automovil-bote = Voiture particulière avec remorque porte-bateau 12,88 m (CROW)
    .nl-crow-automovil-caballos = Voiture particulière avec remorque à chevaux 8,38 m (CROW)
    .nl-crow-automovil-remolque = Voiture particulière avec remorque fourgon 10,88 m (CROW)
    .nl-crow-bomberos = Camion de pompiers 12,00 m (CROW)
    .nl-crow-bus-2-ejes = Autobus à 2 essieux 12,02 m (CROW)
    .nl-crow-bus-3-ejes = Autobus à 3 essieux 15,00 m (CROW)
    .nl-crow-bus-articulado = Bus articulé 18,75 m (CROW)
    .nl-crow-camion = Camion 12,00 m (CROW)
    .nl-crow-camion-remolque = Camion avec remorque 19,25 m (CROW)
    .nl-crow-camion-rescate = Dépanneuse 12,00 m (CROW)
    .nl-crow-casa-rodante = Camping-car 10,00 m (CROW)
    .nl-crow-cosechadora = Moissonneuse-batteuse 12,00 m (CROW)
    .nl-crow-scooter-movilidad = Scooter pour personne à mobilité réduite 1,32 m (CROW)
    .nl-crow-semirremolque = Tracteur routier avec semi-remorque 16,50 m (CROW)
    .nl-crow-tractor-agricola = Tracteur agricole avec remorque 18,00 m (CROW)
    .no-n100-automovil = Voiture particulière 4,80 m (N100)
    .no-n100-bus-3-ejes = Autobus à 3 essieux 15,00 m (N100)
    .no-n100-camion = Camion 12,00 m (N100)
    .no-n100-camion-pequeno = Petit camion 8,00 m (N100)
    .no-n100-camion-remolque = Camion avec remorque 22,00 m (N100)
    .no-n100-tren-modular = Train modulaire B double 25,25 m (N100)
    .nz-rts18-bus-turismo = Autocar de tourisme 12,60 m (RTS 18)
    .nz-rts18-camion-grande = Grand camion porteur 11,50 m (RTS 18)
    .nz-rts18-camion-mediano = Camion porteur moyen 8,00 m (RTS 18)
    .nz-rts18-semirremolque = Tracteur routier avec semi-remorque 17,90 m (RTS 18)
    .pl-wrd31-automovil = Voiture particulière 5,10 m (WR-D-31-1)
    .pl-wrd31-bus-2-ejes = Autobus à 2 essieux 13,50 m (WR-D-31-1)
    .pl-wrd31-bus-3-ejes = Autobus à 3 essieux 15,00 m (WR-D-31-1)
    .pl-wrd31-bus-articulado = Bus articulé 18,75 m (WR-D-31-1)
    .pl-wrd31-camion = Camion 12,00 m (WR-D-31-1)
    .pl-wrd31-camion-municipal = Benne à ordures 9,90 m (WR-D-31-1)
    .pl-wrd31-camion-remolque = Camion avec remorque 18,75 m (WR-D-31-1)
    .pl-wrd31-semirremolque = Tracteur routier avec semi-remorque 16,50 m (WR-D-31-1)
    .pl-wrd31-tractor-agricola = Tracteur agricole avec deux remorques 22,00 m (WR-D-31-1)
    .redevu-auto-468 = Voiture 4,68 m (REDEVU)
    .redevu-auto-579 = Voiture 5,79 m (REDEVU)
    .redevu-bus-articulado-clase-c = Bus articulé classe C 18,29 m (REDEVU)
    .redevu-bus-clase-a = Bus classe A 10,91 m (REDEVU)
    .redevu-bus-clase-b = Bus classe B 13,72 m, essieu arrière tandem (REDEVU)
    .redevu-bus-interurbano = Autocar interurbain 12,20 m (REDEVU)
    .redevu-camion-2-ejes = Camion à 2 essieux 9,15 m (REDEVU)
    .redevu-tracto-semirremolque = Tracteur routier avec semi-remorque 16,70 m (REDEVU)
    .se-vgu-automovil = Voiture particulière 4,90 m (VGU)
    .se-vgu-automovil-casa-rodante = Voiture particulière avec caravane 13,30 m (VGU)
    .se-vgu-bomberos-escala = Camion-échelle de pompiers 14,30 m (VGU)
    .se-vgu-bus-3-ejes = Autobus à 3 essieux 15,00 m (VGU)
    .se-vgu-bus-3-ejes-direccional = Autobus à 3 essieux avec essieu arrière directeur 15,00 m (VGU)
    .se-vgu-bus-articulado = Bus articulé 18,00 m (VGU)
    .se-vgu-bus-largo = Autobus long 13,00 m (VGU)
    .se-vgu-bus-urbano = Autobus urbain 12,00 m (VGU)
    .se-vgu-cama-baja = Tracteur routier avec porte-engins surbaissé 19,00 m (VGU)
    .se-vgu-camion-cisterna = Camion-citerne ou benne à ordures 9,40 m (VGU)
    .se-vgu-camion-forestal = Camion grumier avec remorque 24,00 m (VGU)
    .se-vgu-camion-pesado = Camion lourd 12,00 m (VGU)
    .se-vgu-minibus = Minibus 7,00 m (VGU)
    .se-vgu-quitanieves = Camion chasse-neige 10,95 m (VGU)
    .se-vgu-semirremolque = Tracteur routier avec semi-remorque 16,00 m (VGU)
    .se-vgu-tractor-agricola = Tracteur agricole avec remorque 13,30 m (VGU)
    .se-vgu-tren-modular-25 = Camion modulaire avec remorque 25,25 m (VGU)
    .se-vgu-tren-modular-34 = Train modulaire AB double 34,50 m (VGU)
    .sk-ssc-automovil = Voiture particulière M1 4,57 m (SSC)
    .sk-ssc-bus = Autobus M3 11,79 m (SSC)
    .sk-ssc-bus-articulado = Autobus articulé M3 18,75 m (SSC)
    .sk-ssc-camion-2-ejes = Camion N2 8,68 m (SSC)
    .sk-ssc-camion-3-ejes = Camion N3 9,80 m (SSC)
    .sk-ssc-camion-remolque = Camion avec remorque N3 18,75 m (SSC)
    .sk-ssc-furgon = Fourgon N1 5,51 m (SSC)
    .sk-ssc-semirremolque = Tracteur routier avec semi-remorque 16,50 m (SSC)
    .sl-slra-bus = Autobus 12,10 m (SLRA)
    .sl-slra-camion = Camion 11,00 m (SLRA)
    .sl-slra-semirremolque = Tracteur routier avec semi-remorque 15,20 m (SLRA)
    .ss-mrb-bus = Autobus DV3 12,10 m (MRB)
    .ss-mrb-camion = Camion DV2 11,00 m (MRB)
    .ss-mrb-semirremolque = Tracteur routier avec semi-remorque DV4 15,20 m (MRB)
    .ss-mrb-utilitario = Véhicule utilitaire 4×4 DV1 5,80 m (MRB)
    .tw-motc-automovil = Voiture particulière 5,50 m (MOTC)
    .tw-motc-bus = Autobus 12,20 m (MOTC)
    .tw-motc-camion = Camion 9,00 m (MOTC)
    .tw-motc-doble-semirremolque-wb18 = Double semi-remorque WB18 20,00 m (MOTC)
    .tw-motc-semirremolque-wb12 = Tracteur routier avec semi-remorque WB12 15,00 m (MOTC)
    .tw-motc-semirremolque-wb15 = Tracteur routier avec semi-remorque WB15 16,50 m (MOTC)
    .tz-rgdm-automovil = Voiture particulière 4,80 m (RGDM)
    .tz-rgdm-bus = Autobus 12,30 m (RGDM)
    .tz-rgdm-camion = Camion 9,10 m (RGDM)
    .tz-rgdm-camion-remolque = Camion avec remorque 19,20 m (RGDM)
    .tz-rgdm-semirremolque = Tracteur routier avec semi-remorque WB-15 17,40 m (RGDM)
    .ua-hbn-automovil = Voiture particulière 5,79 m (HBN V.2.3-555)
    .ua-hbn-bus-2-ejes = Autobus à 2 essieux 13,00 m (HBN V.2.3-555)
    .ua-hbn-bus-3-ejes = Autobus à 3 essieux 14,50 m (HBN V.2.3-555)
    .ua-hbn-camion = Camion 9,15 m (HBN V.2.3-555)
    .ua-hbn-camion-remolque-22 = Camion avec remorque 22,00 m (HBN V.2.3-555)
    .ua-hbn-camion-remolque-25 = Camion avec remorque 25,25 m (HBN V.2.3-555)
    .ug-urdm-automovil = Voiture particulière 4,80 m (URDM)
    .ug-urdm-bus = Autobus DV-3 12,10 m (URDM)
    .ug-urdm-camion = Camion DV-2 9,10 m (URDM)
    .ug-urdm-semirremolque-17 = Tracteur routier avec semi-remorque DV-4 16,70 m (URDM)
    .ug-urdm-semirremolque-21 = Tracteur routier avec semi-remorque DV-5 21,00 m (URDM)
    .ug-urdm-utilitario = Véhicule utilitaire 4×4 DV-1 5,80 m (URDM)
    .us-ca-hdm-bus-12 = Autobus 12,19 m (HDM)
    .us-ca-hdm-bus-14 = Autobus ou camping-car 13,72 m (HDM)
    .us-ca-hdm-bus-articulado = Autobus articulé 18,29 m (HDM)
    .us-ca-hdm-semirremolque-legal = Tracteur routier avec semi-remorque CA Legal 19,81 m (HDM)
    .us-ca-hdm-semirremolque-staa = Tracteur routier avec semi-remorque STAA 21,95 m (HDM)
    .yutong-e12 = Yutong E12 (ZK6128BEVG)
    .yutong-e9 = Yutong E9 (ZK6890BEVG)
    .za-redbook-automovil = Voiture particulière 4,80 m (Red Book 2000)
    .za-redbook-bus = Autobus 12,30 m (Red Book 2000)
    .za-redbook-camion = Camion 9,10 m (Red Book 2000)
    .za-redbook-camion-remolque = Camion avec remorque 19,20 m (Red Book 2000)
    .za-redbook-semirremolque = Tracteur routier avec semi-remorque WB-15 17,00 m (Red Book 2000)
    .zm-rda-automovil = Voiture particulière DV1 5,00 m (RDA)
    .zm-rda-bus = Autobus DV4 12,30 m (RDA)
    .zm-rda-camion-11 = Camion DV3 11,00 m (RDA)
    .zm-rda-camion-9 = Camion SU 9,10 m (RDA)
    .zm-rda-utilitario = Véhicule utilitaire 4×4 DV2 5,80 m (RDA)

## Les marchés des fichiers de véhicules, par leur nom espagnol en
## minuscules, sans accents et avec des tirets (« Reino Unido » donne
## reino-unido)

market =
    .alemania = Allemagne
    .australia = Australie
    .austria = Autriche
    .brasil = Brésil
    .chile = Chili
    .ee-uu = États-Unis
    .estados-unidos = États-Unis
    .europa = Europe
    .francia = France
    .indonesia = Indonésie
    .internacional = International
    .internacional-catalogo-en-espanol = International (catalogue en espagnol)
    .italia = Italie
    .japon = Japon
    .latinoamerica = Amérique latine
    .mexico = Mexique
    .norteamerica = Amérique du Nord
    .reino-unido = Royaume-Uni

## Les vues du véhicule dans la bibliothèque

preview =
    .title-side = Vue de côté cotée
    .title-plan = Vue en plan cotée
    .title-3d = Vue tridimensionnelle
    .side-length = Longueur hors tout : { $value } m
    .plan-length = Longueur hors tout { $value } m
    .plan-width = Largeur { $value } m
    .hitch-to-axle = Attelage à essieu : { $value } m

## La direction arrière dans la bibliothèque : contre-phase et bogie

rear-steering =
    .steering = Direction
    .front-only = Avant seule
    .counter-phase = Avant et arrière en contre-phase
    .bogie-angle = Braquage du bogie · élément { $unit } (° ; + gauche)
    .choose-mode = Choisissez un mode de direction valide.
    .bogie-degrees = Saisissez l'angle du bogie en degrés.
    .bad-setting = Réglage de direction non valide « { $token } ».
    .no-such-unit = Le véhicule n'a pas d'élément { $unit }.
    .no-bogie = L'élément { $unit } n'a pas de bogie directeur.
    .bogie-error = Bogie de l'élément { $unit } : { $error }.

## STLN STEERING et ce que partagent les boîtes de nombres. Chaque $what est
## le sujet de la phrase : « Le rayon de braquage », « La vitesse maximale ».

steering =
    .title = Braquage
    .prompt = Remplissez la boîte de dialogue « Braquage » :
    .radius = Rayon de braquage (m) :
    .not-saved = Non enregistré : { $error }
    .the-radius = Le rayon de braquage
    .the-speed = La vitesse
    .the-lock-to-lock = Le temps de butée à butée
    .not-a-number = { $what } doit être un nombre.
    .not-positive = { $what } doit dépasser zéro.
    .below-minimum = Le rayon de braquage ({ $radius } m) est inférieur au minimum ({ $minimum } m).
    .superelevation-not-a-number = Le dévers doit être un nombre (ou vide).
    .superelevation-range = Le dévers ({ $value } %) doit être compris entre { $low } et { $high } %.
    .friction-not-a-number = Le frottement transversal doit être un nombre (ou vide).
    .friction-range = Le frottement transversal ({ $value }) doit être compris entre { $low } et { $high }.
    .no-curve = La somme du dévers ({ $superelevation } %) et du frottement ({ $friction }) est nulle ou négative.

## STLN SIMULATE

simulate =
    .title = Simuler
    .submit = Simuler
    .prompt = Remplissez la boîte de dialogue « Simuler » :
    .not-simulated = Non simulé : { $error }
    .speed = Vitesse (km/h) :
    .lock-to-lock = Temps de butée à butée du volant (s) :
    .lock-to-lock-basis = Source :
    .lock-to-lock-standard = Norme : { $seconds } s
    .lock-to-lock-vehicle = Véhicule : { $seconds } s
    .lock-to-lock-other = Autre
    .superelevation = Dévers (%) :
    .side-friction = Frottement transversal :
    .table-friction = { $friction } ({ $standard }, { $speed } km/h)
    .table-friction-from = { $friction } ({ $standard }, à partir de { $speed } km/h)
    .miss-tolerance = Marge d'atteinte (m) :
    .miss-tolerance-not-a-number = La marge d'atteinte doit être un nombre.
    .miss-tolerance-range = La marge d'atteinte ({ $value } m) doit être comprise entre { $low } et { $high } m.

## STLN PROFILE : la boîte de dialogue et le graphique qu'elle dessine

profile =
    .title = Profil de vitesse
    .prompt = Remplissez la boîte de dialogue « Profil de vitesse » :
    .graph-point = Point du graphique :
    .pick-an-entity = Sélectionnez une entité d'une trajectoire Steerline.
    .reverse = Pas de profil de vitesse en marche arrière.
    .not-drawn = Non dessiné : { $error }
    .max-speed = Vitesse maximale (km/h) :
    .start-speed = Vitesse initiale (km/h) :
    .acceleration = Accélération (m/s²) :
    .deceleration = Décélération (m/s²) :
    .marks-every = Repères tous les (m) :
    .the-max-speed = La vitesse maximale
    .the-start-speed = La vitesse initiale
    .the-acceleration = L'accélération
    .the-deceleration = La décélération
    .the-marks-spacing = L'espacement des repères
    .negative-start = La vitesse initiale ne peut pas être négative.
    .start-above-max = La vitesse initiale ({ $start } km/h) ne peut pas dépasser la vitesse maximale ({ $max } km/h).
    .marks-minimum = Les repères doivent être espacés d'au moins 1 m.
    .settings-out-of-range = ses réglages sont hors des plages de la boîte de dialogue
    .marks-too-close = ses repères ne sont pas espacés d'au moins 1 m
    .point-not-a-number = le point de son graphique n'est pas un nombre
    .axis-distance = Distance (m)
    .axis-speed = Vitesse (km/h)
    .graph-title = Profil de vitesse – { $vehicle }
    .table-max = Vmax : { $value } km/h
    .table-min = Vmin : { $value } km/h
    .table-acceleration = Accélération : { $value } m/s²
    .table-deceleration = Décélération : { $value } m/s²
    .table-superelevation = Dévers : { $value } %
    .table-friction = Frottement : { $value }
    .table-friction-from-table = Frottement : selon la table { $standard }

## STLN CLEARANCE

clearance =
    .title = Collisions et marge de sécurité
    .prompt = Remplissez la boîte de dialogue « Collisions et marge de sécurité » :
    .curbs = Bordures (roues)
    .obstacles = Murs et obstacles (carrosserie)
    .pick = Sélectionner dans le dessin
    .curb-gap = Marge par rapport aux bordures (m) :
    .obstacle-gap = Marge par rapport aux obstacles (m) :
    .outline = Dessiner la marge de sécurité
    .pick-curb = Sélectionnez une bordure :
    .pick-obstacle = Sélectionnez un obstacle :
    .nothing-chosen = Sélectionnez des bordures ou des obstacles.
    .no-lines = Il n'y a pas de lignes sur les calques sélectionnés.
    .gap-range = La marge doit aller de 0 à 10 m.
    .unread =
        { $count ->
            [one] { $count } objet des calques sélectionnés ne peut pas être comparé.
           *[other] { $count } objets des calques sélectionnés ne peuvent pas être comparés.
        }
    .picked-unread = Cet objet ne peut pas être comparé.
    .layer-missing = Le calque { $layer } n'a aucune ligne visible.
    .xref-not-loaded = Référence externe non chargée : { $name }.

## Dessiner, refaire et choisir des trajectoires. $path est l'id de la
## trajectoire.

edit =
    .no-paths = Le dessin n'a pas de trajectoires Steerline.
    .no-such-path = Le dessin n'a pas de trajectoire { $path }.
    .not-steerline = Ce n'est pas une trajectoire Steerline.
    .pasted-copy = Cette entité est une copie collée de la trajectoire { $path }.
    .template-not-simulated = Les gabarits ne sont pas simulés.
    .reverse-not-simulated = La marche arrière n'est pas simulée.
    .missing-height = Un élément n'a pas de hauteur : il n'est pas dessiné en 3D.
    .no-trailer = Le véhicule n'a pas de remorque.
    .not-uncoupled = La trajectoire n'est pas dételée.
    .invalid-vehicle = Le véhicule « { $vehicle } » n'est pas valide ({ $reason }).
    .invalid-vehicle-of-path = Le véhicule « { $vehicle } » de la trajectoire { $path } n'est pas valide ({ $reason }).
    .segment-too-long-in-path = Trajectoire { $path } : le tronçon jusqu'au point { $point } mesure { $travel } m ; le maximum est de 2 km.
    .segment-would-be-too-long = Le tronçon jusqu'au point { $point } mesurerait { $travel } m ; le maximum est de 2 km.
    .not-all-added = OCS a accepté { $added } des { $count } entités ; rien n'a été dessiné.
    .added-entities-left = OCS n'a pas retiré { $left } des entités qu'il a ajoutées.
    .appid-not-registered = L'application STEERLINE n'a pas pu être enregistrée.
    .path-not-saved = La trajectoire { $path } n'a pas pu être enregistrée ({ $error }) ; rien n'a été dessiné.
    .old-entities-left = OCS n'a pas retiré { $refused } des { $count } entités précédentes de la trajectoire { $path }.
    .entities-left = OCS n'a pas retiré { $refused } des { $count } entités de la trajectoire { $path }.
    .record-not-removed = L'enregistrement de la trajectoire { $path } n'a pas été retiré ({ $error }).
    .settings-not-saved = Les paramètres n'ont pas pu être enregistrés ({ $error }).
    .style-not-applied = Le style n'a pas été appliqué : { $problem }.
    .style-not-saved = Le style n'a pas pu être enregistré ({ $error }).
    .not-redrawn = La trajectoire « { $path } » n'a pas été redessinée : { $reason }
    .path-changed = La trajectoire { $path } a changé dans le dessin.
    .path-unreadable = La trajectoire { $path } ne peut pas être lue ({ $error }).
    .path-unreadable-because = La trajectoire « { $path } » ne peut pas être lue : { $reason }
    .pick-path-to-edit = Sélectionnez la trajectoire à modifier :
    .pick-point-to-move = Sélectionnez le point à déplacer :
    .new-start-position = Nouvelle position du point de départ :
    .new-point-position = Nouvelle position du point { $point } :
    .point-behind = Ce point est derrière le véhicule.
    .point-too-close = Ce point est trop près du véhicule.
    .point-no-longer-reached = Ce point n'est plus atteint.
    .point-inside-circle = Ce point est à l'intérieur du cercle de braquage.
    .point-ahead-of-rear-axle = Ce point est devant l'essieu arrière.
    .point-inside-rear-circle = Ce point est à l'intérieur du cercle de braquage de l'essieu arrière.
    .point-unreachable = Ce point ne peut pas être atteint.
    .no-segment-left = Avec le point à cet endroit, il ne reste aucun tronçon.
    .no-segment-with-vehicle = Avec { $vehicle }, la trajectoire { $path } n'a aucun tronçon.
    .pick-path-to-redo-with = Sélectionnez la trajectoire à refaire avec { $vehicle } ({ $id }) :
    .pick-path-to-uncouple = Sélectionnez la trajectoire à dételer :
    .pick-uncoupling-point = Sélectionnez le point de dételage :
    .pick-path-to-couple = Sélectionnez la trajectoire à atteler :
    .pick-path-to-delete = Sélectionnez la trajectoire à supprimer :
    .single-segment = La trajectoire { $path } n'a qu'un seul tronçon.
    .sheet-point = Point de la fiche :

## STLN DRIVE : conduire. Entre crochets, le mode et le rayon en vigueur.

drive =
    .no-paths = Le dessin n'a pas de trajectoires.
    .pick-path-to-continue = Sélectionnez la trajectoire à continuer :
    .pick-path-to-branch = Sélectionnez la trajectoire dont la fin sert de départ :
    .pick-path-to-copy = Sélectionnez la trajectoire à copier :
    .start-point = Point de départ (Entrée pour terminer) :
    .start-direction = Direction de départ (Entrée pour terminer) :
    .next-free = Point suivant [mode libre, { $radius }] (Entrée pour terminer) :
    .next-arc = Point suivant [mode arc, { $arc }] (Entrée pour terminer) :
    .next-straight = Point suivant [mode tout droit] (Entrée pour terminer) :
    .next-reverse-free = Point suivant de l'essieu arrière, en marche arrière [mode libre, { $radius }] (Entrée pour terminer) :
    .next-reverse-arc = Point suivant de l'essieu arrière, en marche arrière [mode arc, { $arc }] (Entrée pour terminer) :
    .next-reverse-straight = Point suivant de l'essieu arrière, en marche arrière [mode tout droit] (Entrée pour terminer) :
    .radius = rayon { $value } m
    .min-radius = rayon minimal { $value } m
    .rear-radius = rayon de l'essieu arrière { $value } m
    .min-rear-radius = rayon minimal de l'essieu arrière { $value } m
    .arc-of = arc de { $degrees }°, rayon { $value } m
    .rear-arc-of = arc de { $degrees }°, rayon de l'essieu arrière { $value } m
    .radius-last-arc = rayon { $value } m ; dernier arc : { $degrees }°
    .rear-radius-last-arc = rayon de l'essieu arrière { $value } m ; dernier arc : { $degrees }°
    .point-behind = Point derrière le véhicule.
    .point-too-close = Point trop près du véhicule.
    .point-inside-circle = Point à l'intérieur du cercle de braquage.
    .cannot-drive-there = Impossible de conduire jusqu'à ce point.
    .point-ahead-of-rear-axle = Point devant l'essieu arrière.
    .point-too-close-to-rear-axle = Point trop près de l'essieu arrière.
    .point-inside-rear-circle = Point à l'intérieur du cercle de braquage de l'essieu arrière.
    .cannot-reverse-there = Impossible de reculer jusqu'à ce point.
    .too-close-to-start = Point trop près du point de départ.

## STLN FOLLOW : suivre une ligne déjà dessinée.

follow =
    .pick-line = Sélectionnez la ligne que doit suivre le véhicule :
    .not-a-line = Sélectionnez une ligne, un arc, une polyligne, une spline ou un axe.
    .cannot-follow = Le véhicule ne peut pas suivre cette ligne.
    .too-long = La ligne mesure { $length } km ; le maximum est de { $max } km.

## La trajectoire parcourue et sa simulation

geometry =
    .segment-too-long = Le tronçon mesurerait { $travel } m ; le maximum est de 2 km.
    .no-curve = La somme du dévers et du frottement doit dépasser 0.
    .invalid-settings = La vitesse et le temps de butée à butée doivent dépasser 0.
    .clicks-do-not-match = La trajectoire n'a pas pu être simulée : ses clics ne correspondent pas au tracé dessiné.
    .not-simulated = La trajectoire n'a pas pu être simulée.

## STLN SHEET : le tableau qu'elle dessine, « Étiquette : valeur ». La
## source est celle des données du véhicule, non traduite.

stamp =
    .name = Nom : { $value }
    .source = Source : { $value }
    .width = Largeur : { $value } m
    .height = Hauteur : { $value }
    .height-of-unit = Hauteur de l'élément { $unit } : { $value }
    .track = Voie : { $value } m
    .steering-angle = Angle de braquage : { $value }°
    .rear-only = Direction : arrière seule
    .skid-steer = Direction : par ripage
    .articulated = Direction : articulation centrale
    .front-steer-articulated = Direction : avant et articulation
    .articulation = Articulation maximale : { $value }°
    .counter-phase = Direction : contre-phase
    .front-only = Direction : avant seule
    .bogie = Bogie de l'élément { $unit } : { $value }°
    .min-radius = Rayon minimal : { $value } m
    .speed = Vitesse : { $value } km/h
    .lock-to-lock = Temps de butée à butée : { $value } s
    .superelevation = Dévers : { $value } %
    .friction = Frottement : { $value }
    .friction-table = Frottement : selon la table { $standard }

## Gabarits et carrefours : les étiquettes qu'ils dessinent et pourquoi un
## gabarit enregistré n'est pas valide

template =
    .outer-wheel = R roue ext.
    .outer-body = R enveloppe
    .inner = R intérieur
    .radius-label = { $name } { $value } m
    .turn-of = Giration de { $angle }°
    .front-axle = R essieu avant { $value } m
    .inner-rear-wheel = R roue arr. int. { $value } m
    .entry = Entrée { $value } m
    .exit = Sortie { $value } m
    .bad-angle = l'angle de son gabarit ({ $angle }°) n'est pas compris entre { $low } et 180°
    .bad-radius = le rayon de son gabarit n'est pas un nombre positif
    .bad-length = une longueur d'entrée ou de sortie de son gabarit n'est pas un nombre de 0 m ou plus

## STLN TEMPLATE et STLN CORNER : les boîtes de dialogue

template-dialog =
    .template-title = Gabarit de giration
    .corner-title = Giration en carrefour
    .template-prompt = Remplissez la boîte de dialogue « Gabarit de giration » :
    .corner-prompt = Remplissez la boîte de dialogue « Giration en carrefour » :
    .start-point = Point de départ :
    .start-direction = Direction de départ :
    .not-drawn = Non dessiné : { $error }
    .angle = Angle (°) :
    .turn-angle = Angle de giration (°) :
    .side = Côté :
    .left = Gauche
    .right = Droite
    .radius = Rayon (m) :
    .entry = Distance d'entrée (m) :
    .exit = Distance de sortie (m) :
    .labels = Étiquettes :
    .yes = Oui
    .no = Non
    .the-entry = La distance d'entrée
    .the-exit = La distance de sortie
    .angle-not-listed = L'angle ({ $angle }°) doit être l'un de ceux-ci : { $angles }.
    .angle-listed = L'angle doit être l'un de ceux-ci : { $angles }.
    .angle-not-whole = L'angle ({ $angle }°) doit être un nombre entier de degrés.
    .angle-range = L'angle ({ $angle }°) doit être compris entre { $low }° et 180°.
    .angle-not-a-number = L'angle doit être un nombre entre { $low }° et 180°.
    .bad-side = Le côté doit être gauche ou droite.
    .radius-not-a-number = Le rayon doit être un nombre.
    .bad-labels = Les étiquettes doivent être oui ou non.
    .leg-too-short = { $what } ({ $value } m) doit être d'au moins { $min } m.
    .too-long = Avec un rayon de { $radius } m, un tronçon parcourt { $travel } m ; le maximum est de 2 km.
    .corner-too-long = Avec ce rayon ({ $radius } m) et ces longueurs, un tronçon parcourt { $travel } m ; le maximum est de 2 km.

## Le style des trajectoires : ses composants et pourquoi l'un n'est pas
## valide (phrases qui suivent « Le style n'a pas été appliqué : »)

style =
    .path = Trajectoire (essieu avant)
    .body = Carrosserie (épure de giration)
    .front-wheels = Roues avant
    .rear-wheels = Roues arrière
    .silhouettes = Silhouettes
    .simulation = Simulation
    .clearance = Marge de sécurité
    .bad-color = la couleur de « { $name } » doit être un indice de 1 à 255 ou ParLayer
    .bad-weight = l'épaisseur de « { $name } » n'est pas l'une des épaisseurs de ligne d'OCS
    .unnamed-linetype = le type de ligne de « { $name } » n'a pas de nom
    .unknown-hatch = la hachure « { $pattern } » n'est pas l'une de celles que Steerline connaît ({ $known })
    .transparency-range = la transparence du remplissage doit aller de 0 à { $max } %
    .spacing-range = l'espacement des hachures doit aller de { $low } à { $high } m
    .every-range = les silhouettes par distance vont tous les { $low } à { $high } m, ou 0 pour n'en ajouter aucune
    .default-not-saved = Le style par défaut n'a pas pu être enregistré dans { $path }.
    .no-default = Aucun style par défaut n'est enregistré ({ $path }).
    .default-unreadable = Le style par défaut de { $path } ne peut pas être lu : { $why }.

## La section du style de la boîte des paramètres. « ParLayer » et les
## épaisseurs s'écrivent comme dans OCS.

style-dialog =
    .not-applied = Non appliqué : { $error }
    .component = { $name } :
    .color = Couleur :
    .linetype = Type de ligne :
    .lineweight = Épaisseur de ligne :
    .by-layer = ParLayer
    .continuous = Continu
    .body-fill = Remplissage de l'épure :
    .fill = Remplissage :
    .no-fill = Aucun
    .solid = Plein
    .hatch = Hachures { $pattern }
    .transparency = Transparence (%) :
    .hatch-spacing = Espacement des hachures (m) :
    .silhouettes-every = Silhouettes tous les (m) :
    .save-default = Enregistrer comme style par défaut
    .load-default = Utiliser le style par défaut
    .pick-linetype = Choisissez un type de ligne dans la liste pour « { $name } ».
    .pick-lineweight = Choisissez une épaisseur dans la liste pour « { $name } ».
    .pick-fill = Choisissez un remplissage dans la liste.
    .the-transparency = La transparence
    .the-hatch-spacing = L'espacement des hachures
    .the-silhouettes-spacing = L'espacement des silhouettes
    .no-user-folder = Le dossier de l'utilisateur est introuvable.

## Les trajectoires enregistrées dans le dessin et pourquoi l'une ne peut pas
## s'ouvrir (phrases qui suivent « … est endommagée : »)

store =
    .unknown-format = La trajectoire enregistrée dans le dessin a un format inconnu.
    .newer = La trajectoire a été enregistrée par un Steerline plus récent (format { $version } ; cette version lit jusqu'au { $known }).
    .no-version = La trajectoire enregistrée dans le dessin n'indique pas sa version.
    .damaged = La trajectoire enregistrée dans le dessin est endommagée : { $why }.
    .path-damaged = La trajectoire { $path } enregistrée dans le dessin est endommagée : { $problem }.
    .other-path = L'enregistrement « { $record } » du dessin contient la trajectoire « { $path } » ; il n'est pas utilisé.
    .bad-scale = l'échelle du dessin (mètres par unité) n'est pas un nombre positif
    .bad-start = le point de départ ou sa direction n'est pas un nombre
    .steering-count = elle a { $modes } modes de conduite pour { $points } points
    .node-count = elle a { $marks } marques de clic pour { $points } points
    .initial-units = elle a { $poses } positions initiales d'éléments pour { $units } éléments du véhicule, ou l'une n'est pas un nombre
    .trail-count = elle a { $trails } tracés de glissement pour { $points } points
    .trail-not-dragged = le point { $point } a un tracé de glissement mais n'est pas un clic glissé
    .bad-trail = le tracé de glissement du point { $point } mesure plus de 2 km ou a un point qui n'est pas un nombre
    .open-last-click = le dernier point ne termine pas un clic
    .bad-point = le point { $point } n'est pas un nombre
    .bad-free-steering = la conduite libre du point { $point } a un rayon, une vitesse, un temps ou un frottement non positif, ou un frottement ou un dévers hors des plages de la boîte Braquage
    .bad-arc-radius = l'arc du point { $point } a un rayon qui n'est pas un nombre positif
    .bad-simulation = les réglages de sa simulation ont une vitesse, un temps ou un frottement non positif, un frottement ou un dévers hors des plages de la boîte Simuler, ou un dévers et un frottement dont la somme est nulle ou négative
    .bad-miss-tolerance = la marge d'atteinte de sa simulation n'est pas comprise entre { $low } et { $high } m
    .rear-steering-format = la direction arrière nécessite le format 11 ou ultérieur
    .format-12 = la direction arrière seule, par ripage ou par articulation centrale, et la roue centrale (voie 0) nécessitent le format 12 ou ultérieur
    .format-13 = les clics Libre sans glissement et les glissements qui suivent le curseur nécessitent le format 13 ou ultérieur
    .format-14 = la direction avant avec articulation du châssis nécessite le format 14 ou ultérieur
    .format-15 = le plan en rectangles d'un élément nécessite le format 15 ou ultérieur
    .format-20 = le point de dételage nécessite le format 20 ou ultérieur
    .format-22 = la charge d'une flèche télescopique et le braquage de l'essieu arrière par l'articulation nécessitent le format 22 ou ultérieur
    .format-23 = le clic qui suit une ligne nécessite le format 23 ou ultérieur
    .bad-uncoupling = elle dételle au point { $point } mais son dernier clic est le { $last }
    .uncoupled-rigid = elle dételle un véhicule sans remorque
    .bad-profile = son profil de vitesse n'est pas valide : { $why }

## STLN CUSTOM : la boîte « Créer un véhicule »

# .suggested-name : le nom proposé, celui du véhicule de base suivi de la marque.
# .own-vehicle-of et .copy-* : ce qui s'écrit dans le fichier du véhicule personnalisé, sa source.
# .copy-* : l'id entre guillemets sans espaces, «id» : Steerline le relit pour retrouver le véhicule d'origine.
custom =
    .title = Créer un véhicule
    .save = Enregistrer
    .prompt = Remplissez la boîte de dialogue « Créer un véhicule » :
    .name = Nom du véhicule :
    .suggested-name = { $base } (personnalisé)
    .suggested-name-numbered = { $base } (personnalisé { $n })
    .measures-metres = Dimensions (mètres)
    .measures-metres-degrees = Dimensions (mètres et degrés)
    .unit-metres = Élément { $unit } (mètres)
    .unit-metres-degrees = Élément { $unit } (mètres et degrés)
    .angles = Angles (degrés)
    .length = Longueur hors tout (m) :
    .width = Largeur de carrosserie (m) :
    .height = Hauteur hors tout (m, 0 si inconnue) :
    .front-overhang = Porte-à-faux avant (pare-chocs à essieu) (m) :
    .front-of-hitch = Avant devant l'attelage (m ; négatif s'il commence derrière) :
    .wheelbase = Empattement (m) :
    .front-to-rear-axle = De l'avant à l'essieu arrière (m) :
    .rear-overhang = Porte-à-faux arrière (essieu à pare-chocs) (m) :
    .corner-chamfer = Arrondi / chanfrein des coins (m) :
    .front-axle-position = De l'avant à l'essieu avant (m) :
    .front-track = Voie avant (m) :
    .front-tyre = Largeur du pneu avant (m) :
    .rear-track = Voie arrière (m) :
    .rear-tyre = Largeur du pneu arrière (m) :
    .counter-phase-front-lock = Braquage avant maximal en contre-phase (°) :
    .counter-phase-rear-lock = Braquage arrière maximal en contre-phase (°) :
    .bogie-lock = Braquage maximal du bogie directeur (°) :
    .articulation-joint = Articulation, derrière l'essieu avant (m) :
    .frame-articulation = Angle maximal d'articulation du châssis (°) :
    .articulation-ratio = Rapport entre le braquage de l'essieu arrière et l'articulation :
    .reach-hitch = Attelage de la flèche, derrière la traverse (m) :
    .hitch = Attelage derrière l'essieu arrière (m) :
    .towed = De l'attelage à l'essieu (m) :
    .between-bunks = Entre les deux traverses de la charge (m) :
    .max-steer = Angle de braquage maximal (°)
    .two-wheel-front-lock = Braquage avant maximal en mode deux roues directrices (°)
    .max-rear-steer = Angle de braquage arrière maximal (°)
    .skid-steer-angle = Angle cinématique équivalent en direction par ripage (°)
    .articulated-steer-angle = Angle cinématique de l'essieu avant en articulation centrale (°)
    .front-wheel-steer = Braquage maximal des roues avant sur leur châssis (°)
    .max-articulation = Angle d'articulation maximal (°)
    .field-label = { $label } :
    .unit-label = Élément { $unit } : { $label }
    .unit-prefix = Élément { $unit } :
    .reserved-id = L'identifiant « { $id } » n'est pas utilisable : Windows réserve ce nom à un périphérique.
    .invalid-id = L'identifiant « { $id } » n'est pas utilisable : n'utilisez que des lettres sans accent, des chiffres, « - » ou « _ », sans espaces.
    .taken-id = Un véhicule avec l'identifiant « { $id } » existe déjà (dans la bibliothèque ou personnalisé).
    .name-missing = Saisissez un nom pour le véhicule.
    .not-text = « { $key } » doit être un texte.
    .measure-not-a-number = La dimension « { $measure } » n'est pas un nombre.
    .measures-do-not-fit = Les dimensions ne concordent pas : { $reason }
    .no-folder = Le dossier des véhicules personnalisés est introuvable.
    .not-saved = Le véhicule n'a pas été enregistré : { $error }.
    .own-vehicle-of = Véhicule personnalisé de { $base }
    .copy-unchanged = copie de «{ $id }» sans changement de dimensions
    .copy-changed = copie de «{ $id }» avec des dimensions changées par l'utilisateur
    .copy-unchanged-of = copie de «{ $id }» (de «{ $origin }») sans changement de dimensions
    .copy-changed-of = copie de «{ $id }» (de «{ $origin }») avec des dimensions changées par l'utilisateur
    .height-rule = Dérivée du véhicule de base « { $base } » : c'est sa hauteur, inchangée dans Créer un véhicule, bien que la longueur ou la largeur de l'élément ait changé.

## Ce que dit le moteur d'un véhicule qui n'est pas valide, de sa direction
## arrière et des fichiers de véhicules. Chaque $field arrive déjà nommé :
## avec sa clé, « porte-à-faux arrière (rear_overhang) », pour un fichier ;
## avec sa seule étiquette dans la boîte « Créer un véhicule ». Les nombres
## arrivent écrits.

engine =
    .unit-in-file = élément { $unit } :
    .not-a-number = pas un nombre
    .infinity = l'infini
    .minus-infinity = moins l'infini
    .missing = manque
    .is = vaut { $value }
    .no-units = le véhicule n'a pas d'éléments
    .max-steer = { $field } : { $value } hors de la plage (0°, 80°)
    .max-articulation = { $field } : doit être un nombre fini et non négatif (vaut { $value })
    .rear-steering = { $field } : { $error }
    .not-finite = { $field } doit être un nombre fini (vaut { $value })
    .not-positive = { $field } doit être un nombre positif (vaut { $value })
    .negative = { $field } doit être un nombre fini et non négatif (vaut { $value })
    .height = { $field } doit être un nombre positif (vaut { $value })
    .height-source = la hauteur exige une source et un emplacement ({ $document } et { $locator })
    .height-rule = une hauteur de référence exige sa règle ({ $rule })
    .missing-steer-axle = { $field } est obligatoire
    .steer-axle-at-front = { $position_field } ({ $position }) doit valoir { $front_field } ({ $front })
    .wheelbase = { $field } doit être un nombre positif (vaut { $value })
    .joint = { $field } : { $joint_field } doit se trouver entre les deux essieux, à plus de 0 m et à moins de { $wheelbase } m derrière l'essieu avant (vaut { $value })
    .steer-axle-on-towed = { $field } n'est admis que sur l'élément 1 ou sur la remorque d'une charge
    .guided-axle = { $field } doit se trouver au droit de la traverse de la charge ou devant elle, et au moins { $least } m devant l'essieu arrière
    .towed-front = { $front_field } ({ $front }) doit valoir { $axle_field } − { $towed_field } ({ $from_hitch })
    .towed-from-hitch = { $field } est obligatoire et doit être un nombre positif sur un élément remorqué ({ $given })
    .hitch = { $field } est obligatoire et doit être un nombre fini quand l'élément tire l'élément { $next } ({ $given })
    .length = { $sum } = { $total } ne correspond pas à { $length_field } = { $length }
    .body = { $field } : { $error }
    .body-part = le rectangle { $part } doit rester dans la longueur, commencer avant sa fin et avoir une largeur positive (il va de { $from } à { $to } m et mesure { $width } m de large)
    .body-gap = aucun rectangle ne couvre l'élément à { $at } m derrière son avant
    .body-width = le rectangle le plus large mesure { $widest } m et doit valoir { $width_field } ({ $width } m)
    .body-chamfer = a des coins vifs : { $chamfer } doit valoir 0
    .body-wheels = au niveau de l'{ $axle }, il mesure { $width } m de large, moins que ses roues ({ $wheels } m)
    .rear-only-needs-rigid = la direction arrière seule exige un véhicule rigide à une seule caisse
    .skid-steer-needs-rigid = la direction par ripage exige un véhicule rigide à une seule caisse
    .articulation-needs-one-body = l'articulation centrale exige un véhicule représenté en une seule caisse
    .counter-phase-needs-rigid = la contre-phase exige un véhicule rigide à une seule caisse
    .front-lock-range = { $field } doit se situer entre 0° et 80°, bornes exclues
    .rear-lock-range = { $field } doit se situer entre 0° et 90°, bornes exclues
    .lock-ratio = le rapport entre les braquages maximaux est hors de la plage
    .articulation-range = { $field } doit se situer entre 0° et { $limit }, bornes exclues
    .manual-needs-towed-unit = la commande manuelle du bogie exige un élément remorqué
    .max-angle-range = { $field } doit se situer entre 0° et 90°, bornes exclues
    .angle-over-limit = l'angle { $angle } dépasse la limite de ±{ $limit }
    .articulation-steer-needs-towed-unit = le braquage de l'essieu arrière par l'articulation exige un élément remorqué
    .articulation-steer-range = { $field } doit être supérieur à 0 et ne pas dépasser 2
    .reach-needs-trailer = la charge d'une flèche télescopique doit se trouver entre l'élément tracteur et sa remorque
    .reach-range = { $field } doit être supérieur à 0 et laisser au moins { $reach } m de flèche jusqu'à l'essieu qu'elle guide
    .reach-bunk = { $hitch } de la charge doit valoir 0 et, si sa remorque n'a pas d'{ $axle }, { $towed } de la remorque aussi
    .reach-trailer-steering = non admise sur la remorque d'une charge
    .no-counter-phase = Cet élément n'a pas de direction arrière en contre-phase.
    .no-manual = Cet élément n'a pas de commande manuelle de l'essieu arrière.
    .at-line = ligne { $line } : { $what }
    .prefixed = { $subject } : { $detail }
    .missing-field = le champ « { $field } » manque
    .duplicate-key = le champ « { $field } » est répété
    .not-a-number-value = une valeur n'a pas le type attendu : elle doit être un nombre
    .wrong-type = une valeur n'a pas le type attendu
    .unknown-value = la valeur « { $value } » n'est pas reconnue
    .malformed = le fichier n'est pas un TOML valide
    .folder-unreadable = le dossier n'a pas pu être lu ({ $why })
    .file-unreadable = le fichier n'a pas pu être lu ({ $why })
    .io-not-found = il n'existe pas
    .io-permission-denied = permission refusée
    .io-already-exists = un fichier de ce nom existe déjà
    .io-not-a-directory = une partie du chemin est un fichier, pas un dossier
    .io-is-a-directory = c'est un dossier, pas un fichier
    .io-storage-full = le disque est plein
    .io-read-only = le disque est en lecture seule
    .io-not-utf8 = ce n'est pas du texte UTF-8
    .io-code = erreur système { $code }
    .io-other = erreur système
    .reserved-id = identifiant « { $id } » : Windows réserve ce nom à un périphérique
    .invalid-id = identifiant « { $id } » : n'utilisez que des lettres sans accent, des chiffres, « - » ou « _ »
    .file-exists = le fichier { $path } existe déjà
    .folder-not-created = le dossier { $path } n'a pas pu être créé : { $why }
    .file-not-written = { $path } n'a pas pu être écrit : { $why }

## Les champs d'un véhicule, tels qu'un message les nomme

field =
    .height-metres = hauteur hors tout
    .height-document = source de la hauteur
    .height-locator = emplacement de la hauteur
    .height-derived = règle de la hauteur
    .length-sum = porte-à-faux avant + empattement + porte-à-faux arrière
    .wheelbase = empattement
    .steer-axle-position = position de l'essieu avant
    .rear-axle-position = position de l'essieu arrière
    .steer-axle-tyre = pneu de l'essieu avant
    .rear-axle-tyre = pneu de l'essieu arrière
    .steer-axle-track = voie de l'essieu avant
    .rear-axle-track = voie de l'essieu arrière
    .tyre-width = largeur de pneu
    .track = voie
    .position = position
    .hitch = attelage derrière l'essieu arrière
    .towed = distance de l'attelage à l'essieu
    .front-overhang = porte-à-faux avant
    .rear-overhang = porte-à-faux arrière
    .corner-chamfer = chanfrein des coins
    .max-articulation = angle d'articulation maximal
    .max-steer = angle de braquage maximal
    .rear-steering = direction arrière
    .front-lock = braquage avant maximal en contre-phase
    .rear-lock = braquage arrière maximal en contre-phase
    .max-angle = braquage maximal du bogie directeur
    .joint = articulation
    .articulation-ratio = rapport entre le braquage et l'articulation
    .reach-hitch = attelage de la flèche
    .steer-axle = essieu avant
    .rear-axle = essieu arrière
    .length = longueur hors tout
    .width = largeur de carrosserie
    .body = plan en rectangles
