# Steerline in italiano, tradotto dal catalogo spagnolo (es-ES), che è
# l'originale. Una lingua che Steerline non ha mostra l'inglese, come
# Open CAD Studio.
#
# Le chiavi (a sinistra del «=») non si traducono, e nemmeno i nomi dei
# comandi (STLN …), dei layer (STEERLINE-…) e dei record. Ogni { $valore }
# conserva lo stesso nome. I numeri arrivano già scritti, con la virgola
# decimale.
#
# Terminologia: quella dei testi ufficiali italiani (DM 5/11/2001 sulle
# strade, DM 19/4/2006 sulle intersezioni, Codice della strada, art. 61, e
# Regolamento di esecuzione, art. 217): traiettoria, fascia d'ingombro,
# raggio esterno e interno, aderenza trasversale, pendenza trasversale,
# autosnodato, autoarticolato, autotreno, trattore stradale; e quella delle
# schede dei costruttori: passo, sbalzo anteriore e posteriore, volta. Nei
# decreti la «carreggiata» è la sede stradale: qui la distanza tra le ruote
# di un asse è sempre la carreggiata dell'asse.

## Il plugin

plugin =
    .description = Traiettorie di svolta dei veicoli: la fascia d'ingombro di autobus e veicoli pesanti sulla planimetria.

## Testi comuni

common =
    .ok = OK
    .close = Chiudi
    .cancel = Annulla
    .point-not-valid = Il punto non è valido.
    .pick-an-entity = Selezionare un'entità di una traiettoria.
    .pick-the-path = Selezionare la traiettoria:

## La barra multifunzione: gruppi e pulsanti. Un a capo divide un'etichetta
## in due righe.

ribbon =
    .vehicle = Veicolo
    .library = Libreria
    .create-vehicle =
        Crea
        veicolo
    .path = Traiettoria
    .drive = Conduci
    .follow =
        Segui
        linea
    .continue = Continua
    .continue-as-new = Continua come nuova
    .copy-and-continue = Copia e continua
    .corner = Incrocio
    .free = Libera
    .straight = Rettilineo
    .arc = Arco
    .reverse = Retromarcia
    .edit = Modifica
    .remove-segment = Rimuovi tratto
    .change-vehicle =
        Cambia
        veicolo
    .uncouple = Sgancia
    .couple = Aggancia
    .sheet = Scheda tecnica
    .simulate = Simula
    .profile = Profilo
    .clearance = Collisioni
    .view-3d = Vista 3D
    .delete = Elimina
    .settings = Impostazioni
    .commands = Comandi

## La riga di comando

commands =
    .extra-word = «{ $word }» di troppo.
    .unknown = Comando sconosciuto: { $command }.
    .action = Azione <DRIVE>:
    .vehicle-id = Id del veicolo <nessuno>:

## La finestra «Comandi di Steerline» (STLN COMMANDS): cosa fa ogni comando,
## in una riga. Il comando lo aggiunge il plugin, senza tradurlo.

help =
    .ask = Chiede l'azione; con Invio, conduce.
    .drive = Conduce il veicolo corrente sulla planimetria.
    .follow = Conduce il veicolo corrente lungo una linea già disegnata.
    .continue = Prosegue una traiettoria da dove è finita.
    .continue-new = Nuova traiettoria dalla fine di un'altra, che resta invariata.
    .copy = Duplica una traiettoria e prosegue la copia.
    .edit = Modifica i clic di una traiettoria.
    .remove-segment = Rimuove l'ultimo tratto di una traiettoria disegnata.
    .change-vehicle = Rifà una traiettoria con quel veicolo o con uno della libreria.
    .uncouple = Lascia il rimorchio in un punto e prosegue con il solo elemento anteriore.
    .couple = Riaggancia il rimorchio di una traiettoria sganciata.
    .free = Modalità predefinita: il veicolo segue il cursore.
    .straight = Durante la guida, ogni punto mantiene la direzione attuale.
    .arc = Arco di raggio fisso; il punto ne determina l'angolo.
    .reverse = Durante la guida, alterna retromarcia e marcia avanti.
    .steering = Impostazione avanzata: raggio di volta delle modalità Libera e Arco.
    .sheet = Scheda tecnica del veicolo accanto alla traiettoria.
    .simulate = Simula una traiettoria a una data velocità e la disegna sopra.
    .profile = Velocità operativa lungo una traiettoria.
    .clearance = Evidenzia dove la traiettoria tocca cordoli od ostacoli.
    .view-3d = Mostra o nasconde i veicoli 3D sulla traiettoria.
    .template = Svolta tipo del veicolo, con i raggi quotati.
    .corner = Svolta di qualsiasi angolo con entrata, uscita ed etichette.
    .style = Colore, tipo di linea, spessore e riempimento delle traiettorie.
    .delete = Elimina una traiettoria disegnata.
    .library = Elenca i veicoli o imposta quello corrente.
    .custom = Definisce un veicolo personalizzato da quel veicolo o da quello corrente.
    .settings = Unità del disegno, norma dell'aderenza trasversale e stile delle traiettorie.
    .commands = Elenca questi comandi.

commands-dialog =
    .title = Comandi di Steerline
    .prompt = Chiudere la finestra «Comandi di Steerline»:

## Il veicolo corrente e la guida in corso

steerline =
    .no-drive = Nessuna guida in corso.
    .other-drawing = La guida era in un altro disegno.
    .not-found-with-rejected = { $error } Veicoli personalizzati rifiutati: { $reasons }
    .no-such-vehicle = Nessun veicolo ha l'id «{ $id }».
    .rejected = Veicolo personalizzato rifiutato: { $reason }
    .current-vehicle-missing = Il veicolo corrente «{ $id }» non è stato trovato.

## STLN FINISH

mailbox =
    .nothing = Steerline non ha nulla da terminare.
    .superseded = Non è stato disegnato nulla: un altro comando è iniziato prima.
    .other-drawing = Non è stato disegnato nulla: la traiettoria era in un altro disegno.

## Ciò che si memorizza da una sessione all'altra

remember =
    .not-saved = Non è stato possibile memorizzare il veicolo corrente in { $path }.

## Unità del disegno: i nomi di OCS (il suo catalogo it-IT), tranne Pollici,
## che OCS scrive «pollici»

units =
    .from-drawing = Dal disegno
    .millimeters = Millimetri
    .centimeters = Centimetri
    .meters = Metri
    .kilometers = Chilometri
    .inches = Pollici
    .feet = Piedi
    .miles = Miglia
    .yards = Iarde

## Perché non si legge un record salvato (impostazioni o stile)

record =
    .unknown-format = ha un formato sconosciuto
    .cut-or-invalid = il suo testo è troncato o non è valido
    .newer = è stato salvato da uno Steerline più recente (formato { $version }; questa versione legge fino al { $known })
    .missing-data = manca un dato o un dato non ha il formato previsto
    .no-version = non indica la sua versione

## Da dove viene l'altezza di un elemento

height =
    .published = costruttore
    .design = norma
    .reference = riferimento
    .declared = dichiarata
    .no-source = senza fonte

## STLN SETTINGS e STLN STYLE: la finestra, con le sue tre sezioni

settings =
    .title = Impostazioni di Steerline
    .units = Unità
    .drawing-units = Unità del disegno:
    .standard = Norma
    .side-friction-table = Tabella dell'aderenza trasversale:
    .style = Stile
    .prompt = Compilare la finestra «Impostazioni di Steerline»:

## La norma dell'aderenza trasversale: il suo nome nell'elenco delle
## Impostazioni, il suo nome breve nella nota delle finestre, nella scheda e
## nel profilo, nonché l'errore di una tabella salvata da una versione più
## recente. I nomi delle norme non si traducono.

standard =
    .mop = MOP (Cile)
    .aashto = AASHTO (USA)
    .es-3-1-ic = Norma 3.1-IC (Spagna)
    .fr-setra-2006 = Sétra 2006, confort (Francia)
    .it-dm-2001-extraurbane = DM 2001 extraurbane (Italia)
    .it-dm-2001-urbane = DM 2001 urbane (Italia)
    .jp-kozorei = Kozorei (Giappone)
    .kr-gujo = Gujo Gyuchik (Corea)
    .cn-cjj-37 = CJJ 37-2012 (Cina)
    .mx-nom-004 = NOM-004-SEDATU-2023 (Messico)
    .mx-sct-2018 = SCT 2018, intersecciones (Messico)
    .pe-dg-2018 = DG-2018 (Perù)
    .br-dner-1999 = DNER 1999 (Brasile)
    .au-mrwa-2026 = MRWA 2026 (Australia Occidentale)
    .au-austroads-2026 = Austroads 2026 (Australia)
    .se-vgu-2024 = VGU 2024 (Svezia)
    .fi-lo-30 = LO 30/2013 (Finlandia)
    .pl-wr-d-24 = WR-D-24-2 (Polonia)
    .no-v120 = N-V120 (Norvegia)
    .tw-motc-2026 = MOTC 2026 (Taiwan)
    .dk-vejregler-2023 = Vejregler 2023 (Danimarca)
    .ca-bc-moti-2019 = BC MoTI 2019 (Canada)
    .ke-rdm-2025 = RDM 1.3 (Kenya)
    .py-mopc-2019 = MOPC 2019 (Paraguay)
    .id-pdgj-2021 = PDGJ 2021 (Indonesia)
    .il-hanchayot-2020 = Hanchayot 2020 (Israele)
    .za-red-book-2000 = Red Book 2000 (Sudafrica)
    .gh-rdg-2023 = RDG 2023 (Ghana)
    .hn-soptravi-1996 = SOPTRAVI 1996 (Honduras)
    .am-hhshn-2022 = HHShN 32-01 (Armenia)
    .mz-ane-2019 = ANE 2019 (Mozambico)
    .us-ca-hdm-2023 = HDM 2023 (California)
    .tz-rgdm-2011 = RGDM 2011 (Tanzania)
    .zm-rda-2019 = RDA 2019 (Zambia)
    .mw-lvrm-2020 = LVRM 2020 (Malawi)
    .et-era-2013 = ERA 2013 (Etiopia)
    .ss-mrb-2013 = MRB 2013 strade non pavimentate (Sud Sudan)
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
    .ss-mrb-2013-short = MRB 2013 strade non pavimentate
    .newer = La tabella dell'aderenza trasversale del disegno è stata salvata da uno Steerline più recente.

## STLN LIBRARY: la finestra della libreria dei veicoli

library =
    .title = Libreria dei veicoli — Scelta del veicolo corrente
    .change-title = Libreria dei veicoli — Cambio di veicolo
    .select = Seleziona veicolo
    .prompt = Selezionare un veicolo nella finestra:
    .no-vehicles = Nessun veicolo disponibile.
    .category = Categoria / Norma
    .vehicle = Veicolo
    .view = Vista
    .view-side = Laterale
    .view-plan = Pianta
    .view-3d = 3D
    .dimensions = Dimensioni
    .turning-and-configuration = Sterzata e configurazione
    .overall-length = Lunghezza totale
    .width = Larghezza
    .max-width = Larghezza massima
    .wheelbase = Passo
    .wheelbase-unit-1 = Passo · elemento 1
    .front-overhang = Sbalzo anteriore
    .front-overhang-unit-1 = Sbalzo ant. · elemento 1
    .rear-overhang = Sbalzo posteriore
    .rear-overhang-unit-1 = Sbalzo post. · elemento 1
    .overall-height = Altezza totale
    .height-of-unit = Altezza · elemento { $unit }
    .no-data = Nessun dato
    .min-front-axle-radius = Raggio min. all'asse anteriore
    .outer-tyre-radius = Raggio al bordo dello pneumatico anteriore esterno
    .max-steer = Sterzata massima
    .steering = Sterzo
    .rear-only = Solo asse posteriore
    .skid-steer = Sterzo a slittamento
    .articulated = Articolazione centrale
    .front-steer-articulated = Ruote anteriori e articolazione
    .outer-front-wheel-radius = Raggio al centro della ruota anteriore esterna
    .rear-lock = Sterzata massima posteriore
    .max-articulation = Articolazione massima
    .variant = Variante
    .market = Mercato

## Libreria: le categorie dell'elenco. «Di serie»: i veicoli in commercio,
## con i dati del costruttore.

category =
    .all = Tutte le categorie
    .redevu = Cile — REDEVU
    .red-urban = Cile — Autobus urbani RED
    .aashto = AASHTO
    .dg2018 = DG-2018
    .es-3-1-ic = Spagna — 3.1-IC
    .jp-kozorei = Giappone — Kozorei
    .kr-gujo = Corea — Gujo Gyuchik
    .cn-jtg-d20 = Cina — JTG D20
    .mx-sct = Messico — SCT
    .br-dnit = Brasile — DNIT
    .au-austroads = Australia — Austroads
    .nz-rts18 = Nuova Zelanda — RTS 18
    .se-vgu = Svezia — VGU
    .fi-vayla = Finlandia — Väylävirasto
    .pl-wrd31 = Polonia — WR-D-31-1
    .no-n100 = Norvegia — N100
    .tw-motc = Taiwan — MOTC
    .dk-vejregler = Danimarca — Vejregler
    .ca-bc-moti = Canada (Columbia Britannica) — BC MoTI
    .hk-tpdm = Hong Kong — TPDM
    .ke-rdm = Kenya — RDM 1.3
    .nl-crow = Paesi Bassi — CROW
    .ss-mrb = Sud Sudan — MRB
    .lr-mpw = Liberia — MPW
    .sl-slra = Sierra Leone — SLRA
    .ug-urdm = Uganda — URDM
    .et-era = Etiopia — ERA
    .lt-r3601 = Lituania — R 36-01
    .la-rdm = Laos — RDM
    .mw-lvrm = Malawi — LVRM
    .ng-fmw = Nigeria — FMW
    .zm-rda = Zambia — RDA
    .tz-rgdm = Tanzania — RGDM
    .ca-on-mto = Canada (Ontario) — MTO
    .ca-ab-hgdg = Canada (Alberta) — HGDG
    .us-ca-hdm = USA (California) — HDM
    .ua-hbn = Ucraina — HBN V.2.3-555
    .mz-ane = Mozambico — ANE
    .am-hhshn = Armenia — HHShN 32-01
    .hr-hc = Croazia — HC
    .hn-soptravi = Honduras — SOPTRAVI
    .gh-rdg = Ghana — RDG
    .is-vhr = Islanda — Veghönnunarreglur
    .sk-ssc = Slovacchia — SSC
    .cz-metodika = Cechia — Metodika 2015
    .za-redbook = Sudafrica — Red Book 2000
    .il-hanchayot = Israele — Hanchayot
    .lv-lvc = Lettonia — LVC
    .ie-dngeo = Irlanda — DN-GEO-03060
    .id-pdgj = Indonesia — PDGJ
    .car = Di serie — Autovettura / Berlina
    .suv = Di serie — SUV
    .pickup = Di serie — Pick-up
    .van = Di serie — Furgone
    .truck = Di serie — Autocarro
    .tractor = Di serie — Trattore stradale
    .bus = Di serie — Autobus
    .motorcycle = Di serie — Motociclo
    .cycles = Di serie — Cicli
    .commercial = Di serie
    .emergency = Speciali — Emergenza
    .fire = Speciali — Vigili del fuoco
    .port = Speciali — Porto
    .heavy-haulage = Speciali — Trasporti eccezionali
    .mining = Speciali — Miniera
    .mobile-crane = Speciali — Autogrù
    .construction = Speciali — Macchine da cantiere
    .custom = Personalizzati

## I nomi dei veicoli: un attributo di `vehicle` per id di veicolo (lo
## spagnolo legge il nome di ogni file di veicolo). Un veicolo senza i suoi
## rimorchi porta questo segno.

names =
    .uncoupled = { $name } (senza rimorchio)

## I veicoli inclusi, per id. I nomi delle norme e dei costruttori restano;
## la variante tra parentesi si traduce, e il mercato che contiene deve essere
## quello di `market`, che la libreria mostra a parte. I numeri decimali si
## scrivono con la virgola.

vehicle =
    .aashto-a-bus = Autosnodato A-BUS 18,29 m (AASHTO)
    .aashto-bus-12 = Autobus interurbano BUS-12 12,36 m (AASHTO)
    .aashto-bus-14 = Autobus interurbano BUS-14 13,86 m (AASHTO)
    .aashto-city-bus = Autobus urbano CITY-BUS 12,19 m (AASHTO)
    .aashto-mh = Autocaravan MH 9,15 m (AASHTO)
    .aashto-mh-b = Autocaravan con rimorchio portabarche MH/B 16,16 m (AASHTO)
    .aashto-p = Autovettura P 5,79 m (AASHTO)
    .aashto-p-b = Autovettura con rimorchio portabarche P/B 12,80 m (AASHTO)
    .aashto-p-t = Autovettura con caravan P/T 14,84 m (AASHTO)
    .aashto-s-bus-11 = Scuolabus S-BUS-11 10,91 m (AASHTO)
    .aashto-s-bus-12 = Scuolabus S-BUS-12 12,19 m (AASHTO)
    .aashto-su-12 = Autocarro a 3 assi SU-12 12,04 m (AASHTO)
    .aashto-su-9 = Autocarro a 2 assi SU-9 9,14 m (AASHTO)
    .aashto-wb-12 = Autoarticolato WB-12 13,87 m (AASHTO)
    .aashto-wb-19 = Autoarticolato WB-19 21,03 m (AASHTO)
    .aashto-wb-20 = Autoarticolato WB-20 22,40 m (AASHTO)
    .aashto-wb-20d = Doppio semirimorchio WB-20D 22,04 m (AASHTO)
    .aashto-wb-28d = Doppio semirimorchio Rocky Mountain WB-28D 29,67 m (AASHTO)
    .aashto-wb-33d = Doppio semirimorchio Turnpike WB-33D 34,75 m (AASHTO)
    .am-hhshn-automovil = Autovettura 4,90 m (HHShN 32-01)
    .am-hhshn-bus = Autobus a 3 assi 15,00 m (HHShN 32-01)
    .am-hhshn-camion = Autocarro 12,00 m (HHShN 32-01)
    .am-hhshn-camion-remolque = Autotreno 19,80 m (HHShN 32-01)
    .am-hhshn-semirremolque = Autoarticolato 16,50 m (HHShN 32-01)
    .au-austroads-automovil = Autovettura 5,20 m (Austroads)
    .au-austroads-automovil-remolque = Autovettura con rimorchio 17,60 m (Austroads)
    .au-austroads-bitren-25 = Doppio semirimorchio 25,00 m (Austroads)
    .au-austroads-bitren-26 = Doppio semirimorchio 26,00 m (Austroads)
    .au-austroads-bus-articulado = Autosnodato 19,00 m (Austroads)
    .au-austroads-bus-rigido-largo = Autobus rigido lungo 14,50 m (Austroads)
    .au-austroads-camion-bus-rigido = Autocarro o autobus rigido 12,50 m (Austroads)
    .au-austroads-semirremolque = Autoarticolato 19,00 m (Austroads)
    .au-austroads-semirremolque-largo = Autoarticolato con semirimorchio lungo 25,00 m (Austroads)
    .au-austroads-tren-tipo-1 = Road train di tipo I 36,20 m (Austroads)
    .au-austroads-tritren = Triplo semirimorchio 35,40 m (Austroads)
    .au-austroads-vehiculo-servicio = Veicolo di servizio 8,80 m (Austroads)
    .br-dnit-bt7 = Doppio semirimorchio a 7 assi BT7 19,80 m (DNIT)
    .br-dnit-bt9 = Doppio semirimorchio a 9 assi BT9 25,00 m (DNIT)
    .br-dnit-btl = Doppio semirimorchio lungo a 9 assi BTL 30,00 m (DNIT)
    .br-dnit-ca = Autoarticolato CA 18,60 m (DNIT)
    .br-dnit-cg = Autoarticolato bisarca CG 22,40 m (DNIT)
    .br-dnit-co = Autocarro o autobus convenzionale CO 9,10 m (DNIT)
    .br-dnit-o = Autobus urbano lungo O 12,20 m (DNIT)
    .br-dnit-or = Autobus interurbano OR 14,00 m (DNIT)
    .br-dnit-vp = Veicolo leggero VP 5,80 m (DNIT)
    .ca-ab-hgdg-automovil = Autovettura P 5,80 m (HGDG)
    .ca-ab-hgdg-automovil-casa-rodante = Autovettura con caravan Pt 14,90 m (HGDG)
    .ca-ab-hgdg-bitren-wb23 = Doppio semirimorchio WB-23 25,00 m (HGDG)
    .ca-ab-hgdg-bus-articulado = Autosnodato A-BUS 18,40 m (HGDG)
    .ca-ab-hgdg-bus-interurbano = Autobus interurbano I-BUS 12,20 m (HGDG)
    .ca-ab-hgdg-bus-urbano = Autobus urbano BUS 12,10 m (HGDG)
    .ca-ab-hgdg-camion = Autocarro a 2 assi SU9 9,10 m (HGDG)
    .ca-ab-hgdg-doble-wb28 = Doppio semirimorchio Rocky Mountain WB-28 31,00 m (HGDG)
    .ca-ab-hgdg-doble-wb36 = Doppio semirimorchio Turnpike WB-36 38,00 m (HGDG)
    .ca-ab-hgdg-semirremolque-wb12 = Autoarticolato WB-12 15,20 m (HGDG)
    .ca-ab-hgdg-semirremolque-wb15 = Autoarticolato WB-15 16,70 m (HGDG)
    .ca-ab-hgdg-semirremolque-wb17 = Autoarticolato WB-17 19,50 m (HGDG)
    .ca-ab-hgdg-semirremolque-wb21 = Autoarticolato WB-21 25,00 m (HGDG)
    .ca-ab-hgdg-tracto-maderero = Trattore stradale per legname con dolly jeep e rimorchio per tronchi LOG 30,50 m (HGDG)
    .ca-ab-hgdg-triple-wb33 = Triplo semirimorchio WB-33 35,00 m (HGDG)
    .ca-bc-camion-maderero = Autotreno per legname LG3 21,78 m (BC MoTI)
    .ca-bc-doble-rmd31 = Doppio semirimorchio Rocky Mountain RMD31 31,00 m (BC MoTI)
    .ca-bc-doble-rmd32 = Doppio semirimorchio Rocky Mountain RMD32 32,00 m (BC MoTI)
    .ca-bc-doble-tpd41 = Doppio semirimorchio Turnpike TPD41 40,97 m (BC MoTI)
    .ca-bc-semirremolque-wb15 = Autoarticolato WB-15 19,55 m (BC MoTI)
    .ca-bc-semirremolque-wb24 = Autoarticolato WB-24 34,70 m (BC MoTI)
    .ca-bc-tracto-maderero = Trattore stradale per legname con dolly jeep e rimorchio per tronchi LG5 22,67 m (BC MoTI)
    .ca-on-mto-bus = Autobus interurbano B-12 12,20 m (MTO)
    .ca-on-mto-doble-lcv = Doppio semirimorchio Turnpike LCV 40,00 m (MTO)
    .ca-on-mto-semirremolque-wb15 = Autoarticolato WB-15 16,80 m (MTO)
    .ca-on-mto-semirremolque-wb175 = Autoarticolato WB-17,5 19,50 m (MTO)
    .ca-on-mto-semirremolque-wb205 = Autoarticolato WB-20,5 22,30 m (MTO)
    .cn-jtg-d20-bus-articulado = Autosnodato 18,00 m (JTG D20)
    .cn-jtg-d20-camion = Autocarro 12,00 m (JTG D20)
    .cn-jtg-d20-turismo = Autovettura 6,00 m (JTG D20)
    .cz-metodika-automovil = Autovettura O1 4,74 m (Metodika 2015)
    .cz-metodika-bus-3-ejes = Autobus a 3 assi BUS15 14,95 m (Metodika 2015)
    .cz-metodika-camion = Autocarro N2 10,10 m (Metodika 2015)
    .cz-metodika-semirremolque = Autoarticolato NS 16,50 m (Metodika 2015)
    .dg2018-b2 = Autobus a due assi B2 13,20 m (DG-2018)
    .dg2018-b3-1 = Autobus a tre assi B3-1 14,00 m (DG-2018)
    .dg2018-b4-1 = Autobus a quattro assi B4-1 15,00 m (DG-2018)
    .dg2018-ba-1 = Autosnodato BA-1 18,30 m (DG-2018)
    .dg2018-c2r1 = Autotreno C2R1 23,00 m (DG-2018)
    .dg2018-t2s1 = Autoarticolato T2S1 20,50 m (DG-2018)
    .dg2018-t3s2s1s2 = Autoarticolato con rimorchio T3S2S1S2 23,00 m (DG-2018)
    .dg2018-t3s2s2 = Doppio semirimorchio T3S2S2 23,00 m (DG-2018)
    .dg2018-t3s3 = Autoarticolato T3S3 20,50 m (DG-2018)
    .dk-vr-automovil = Autovettura 4,80 m (Vejregler)
    .dk-vr-bus-12 = Autobus 12,00 m (Vejregler)
    .dk-vr-bus-13 = Autobus a 3 assi 13,70 m (Vejregler)
    .dk-vr-bus-15 = Autobus a 3 assi 15,00 m (Vejregler)
    .dk-vr-bus-biarticulado = Autosnodato a due snodi 25,00 m (Vejregler)
    .dk-vr-camion = Autocarro 12,00 m (Vejregler)
    .dk-vr-camion-recolector = Compattatore 9,62 m (Vejregler)
    .dk-vr-camion-remolque = Autotreno 18,75 m (Vejregler)
    .dk-vr-casa-rodante = Autocaravan 7,50 m (Vejregler)
    .dk-vr-semirremolque = Autoarticolato 16,50 m (Vejregler)
    .dk-vr-tractor-barredor = Trattore spazzatrice con rimorchio 6,86 m (Vejregler)
    .dk-vr-transporte-especial = Autoarticolato per trasporti eccezionali 22,00 m (Vejregler)
    .dk-vr-tren-modular = Complesso modulare B doppio 25,18 m (Vejregler)
    .es31ic-autobus-articulado = Autosnodato 18,75 m (3.1-IC)
    .es31ic-autobus-rigido = Autobus rigido a 3 assi 15,00 m (3.1-IC)
    .es31ic-camion-ligero = Autocarro leggero 10,55 m (3.1-IC)
    .es31ic-furgon = Furgone 6,35 m (3.1-IC)
    .es31ic-tren-de-carretera = Autotreno 18,75 m (3.1-IC)
    .es31ic-turismo = Autovettura 4,80 m (3.1-IC)
    .es31ic-vehiculo-articulado = Autoarticolato 16,50 m (3.1-IC)
    .et-era-bus = Autobus DV3 12,10 m (ERA)
    .et-era-camion = Autocarro DV2 11,00 m (ERA)
    .et-era-semirremolque = Autoarticolato DV4 15,00 m (ERA)
    .et-era-utilitario = Fuoristrada 4×4 DV1 5,80 m (ERA)
    .fi-vayla-automovil = Autovettura 5,00 m (Väylävirasto)
    .fi-vayla-bus = Autobus 13,50 m (Väylävirasto)
    .fi-vayla-camion = Autocarro 8,00 m (Väylävirasto)
    .fi-vayla-camion-remolque = Autotreno 30,60 m (Väylävirasto)
    .fi-vayla-semirremolque-remolque = Autoarticolato con rimorchio 34,50 m (Väylävirasto)
    .fi-vayla-tren-modular = Autotreno modulare 25,25 m (Väylävirasto)
    .ficha-ambulancia-sprinter-419 = Mercedes-Benz Sprinter 419 CDI · Ambulanza L3H2 (Internazionale)
    .ficha-automovil-toyota-auris = Toyota Auris T2 · cerchi da 15 pollici (Regno Unito)
    .ficha-automovil-toyota-aygo-x = Toyota Aygo X 1,0 · cerchi da 17 pollici (Regno Unito)
    .ficha-automovil-toyota-corolla-hatch-2023 = Toyota Corolla Hatchback 2023 · cerchi da 16 pollici (Regno Unito)
    .ficha-automovil-toyota-corolla-touring-2023 = Toyota Corolla Touring Sports 2023 · cerchi da 16 pollici (Regno Unito)
    .ficha-automovil-toyota-gt86-2017 = Toyota GT86 2017 · cerchi da 17 pollici (Europa)
    .ficha-automovil-toyota-prius-2021 = Toyota Prius 2021 · cerchi da 15 pollici (Regno Unito)
    .ficha-automovil-toyota-yaris-2022 = Toyota Yaris Hybrid 2022 · cerchi da 16 pollici (Regno Unito)
    .ficha-barredora-schmidt-swingo-200 = Schmidt Swingo 200+ · 2 spazzole (Internazionale)
    .ficha-bicicleta = Bicicletta
    .ficha-bomberos-rosenbauer-l32a-xs = Rosenbauer L32A-XS · Autoscala da 32 m su MB Econic 2635 L 6×2/4 ENA (Internazionale)
    .ficha-bomberos-unimog-u5023-varus = Mercedes-Benz Unimog U 5023 · Schlingmann VARUS TLF-W (sbalzi stimati)
    .ficha-bus-alexander-dennis-enviro200-108 = Alexander Dennis Enviro200 · 10,8 m (Regno Unito)
    .ficha-bus-alexander-dennis-enviro200-89 = Alexander Dennis Enviro200 · 8,9 m (Regno Unito)
    .ficha-bus-alexander-dennis-enviro400-115 = Alexander Dennis Enviro400 · autobus a due piani 11,5 m (Regno Unito)
    .ficha-bus-alexander-dennis-enviro400ev = Alexander Dennis Enviro400EV · autobus a due piani 11,1 m (Regno Unito)
    .ficha-bus-alexander-dennis-enviro400ev-londres = Alexander Dennis Enviro400EV · autobus a due piani 10,5 m, Londra (Regno Unito)
    .ficha-bus-bluebus-12 = Bluebus 12 m (Francia)
    .ficha-bus-eletra-basico-piso-alto = Eletra e-Bus Básico Piso Alto (Brasile)
    .ficha-bus-eletra-basico-piso-baixo = Eletra e-Bus Básico Piso Baixo (Brasile)
    .ficha-bus-eletra-escolar = Eletra e-Bus Escolar (Brasile)
    .ficha-bus-fuso-aero-star-mp38fkfw = Mitsubishi Fuso Aero Star · 2PG-MP38FKFW, passo 4,995 m (Giappone)
    .ficha-bus-fuso-aero-star-mp38fmfw = Mitsubishi Fuso Aero Star · 2PG-MP38FMFW, passo 5,55 m (Giappone)
    .ficha-bus-fuso-rosa-lwb-standard = Fuso Rosa LWB Standard · passo 4,55 m (Australia)
    .ficha-bus-fuso-rosa-swb-22 = Fuso Rosa SWB Deluxe · 22 posti (Australia)
    .ficha-bus-heuliez-gx-337-elec = Heuliez GX 337 ELEC (Francia)
    .ficha-bus-heuliez-gx-437-elec = Heuliez GX 437 ELEC (Francia)
    .ficha-bus-irizar-ie-bus-12 = Irizar ie bus 12 m (Internazionale)
    .ficha-bus-irizar-ie-tram-12 = Irizar ie tram 12 m (Internazionale)
    .ficha-bus-irizar-ie-tram-18 = Irizar ie tram 18 m (Internazionale)
    .ficha-bus-isuzu-erga-ev-lv828l1 = Isuzu Erga EV · ZAC-LV828L1 (Giappone)
    .ficha-bus-isuzu-erga-lv290n5 = Isuzu Erga · 2WG-LV290N5, passo 5,3 m (Giappone)
    .ficha-bus-isuzu-erga-lv290q5 = Isuzu Erga · 2WG-LV290Q5, passo 6,0 m (Giappone)
    .ficha-bus-isuzu-erga-mio-lr290j6 = Isuzu Erga Mio · 2WG-LR290J6 (Giappone)
    .ficha-bus-iveco-urbanway-12-gnc = IVECO Urbanway 12 m CNG (Francia)
    .ficha-bus-iveco-urbanway-18-gnc = IVECO Urbanway 18 m CNG (Francia)
    .ficha-bus-marcopolo-paradiso-1800dd = Marcopolo Paradiso G8 1800 DD · Autobus a due piani 15 m 8×2 (Internazionale)
    .ficha-bus-menarini-citymood-10 = Menarini Citymood 10 (Italia)
    .ficha-bus-menarini-citymood-12 = Menarini Citymood 12 (Italia)
    .ficha-bus-menarini-citymood-12e = Menarini Citymood 12e (Italia)
    .ficha-bus-menarini-citymood-18 = Menarini Citymood 18 (Internazionale)
    .ficha-bus-mercedes-benz-citaro-k = Mercedes-Benz Citaro K (Regno Unito)
    .ficha-bus-mercedes-benz-ecitaro = Mercedes-Benz eCitaro (Internazionale)
    .ficha-bus-mercedes-benz-ecitaro-g = Mercedes-Benz eCitaro G (Internazionale)
    .ficha-bus-toyota-sora-yv828la = Toyota SORA · ZBC-YV828LA (Giappone)
    .ficha-bus-volvo-7900-electric-articulated-18 = Volvo 7900 Electric Articulated · 18,0 m (Internazionale)
    .ficha-bus-volvo-access-euro-6 = Volvo Access Euro 6 (Messico)
    .ficha-bus-volvo-procity-euro-6 = Volvo Procity Euro 6 (Messico)
    .ficha-bus-wrightbus-new-routemaster = Wrightbus New Routemaster · autobus a due piani 11,2 m, Londra (Regno Unito)
    .ficha-bus-wrightbus-streetdeck-106 = Wrightbus StreetDeck Ultroliner · autobus a due piani 10,6 m, Londra (Regno Unito)
    .ficha-camabaja-tracto-fontaine-55t = Kenworth T880 6×4 + Semirimorchio ribassato Fontaine Magnitude 55H a 3 assi (USA)
    .ficha-camion-hino-300-616-tolva-2525 = Hino 300 616 ribaltabile corto · passo 2,525 m (Australia)
    .ficha-camion-hino-300-717-tolva = Hino 300 717 ribaltabile largo · passo 3,43 m (Australia)
    .ficha-camion-mixer-arocs-3236 = Mercedes-Benz Arocs 3236 B 8×4/4 · Autobetoniera Liebherr HTM 905 (Internazionale)
    .ficha-camion-recolector-econic-faun = Mercedes-Benz Econic 2630 L 6×2/4 ENA · Compattatore FAUN Variopress 22 m³ (Germania)
    .ficha-cargador-cat-950gc = Caterpillar 950 GC · Pala gommata articolata (Internazionale)
    .ficha-dumper-cat-745 = Caterpillar 745 · Dumper articolato 6×6 (Internazionale)
    .ficha-excavadora-cat-320 = Caterpillar 320 · Escavatore idraulico cingolato (Internazionale)
    .ficha-furgon-iveco-daily-42s-3520-2026 = IVECO Daily 42S Van 2026 · passo 3,52 m (Australia)
    .ficha-furgon-iveco-daily-42s-4100-2026 = IVECO Daily 42S Van 2026 · passo 4,10 m (Australia)
    .ficha-grua-tadano-gr-500exl = Tadano GR-500EXL · braccio rientrato (Internazionale)
    .ficha-horquilla-linde-h25d = Linde H25 D · Serie 1202 (Internazionale)
    .ficha-manipulador-manitou-mt-625-h = Manitou MT 625 H · sollevatore telescopico (Internazionale)
    .ficha-minero-cat-777-05 = Cat 777 (05) · cassone Dual Slope (Australia)
    .ficha-minero-cat-798-ac = Cat 798 AC · standard con deflettori (Indonesia)
    .ficha-minero-epiroc-st14 = Epiroc Scooptram ST14 · Pala caricatrice LHD da miniera sotterranea (Internazionale)
    .ficha-minicargador-bobcat-s650 = Bobcat S650 · minipala (Internazionale)
    .ficha-moto-honda-crf250l = Honda CRF250L · JBK-MD38 (Giappone)
    .ficha-moto-honda-pcx160 = Honda PCX160 · 8BK-KF47 (Giappone)
    .ficha-moto-yamaha-mt03 = Yamaha New MT-03 (Cile)
    .ficha-motoniveladora-cat-140 = Caterpillar 140 · Motolivellatrice (Internazionale)
    .ficha-pickup-ford-f150-xl-2024 = Ford F-150 XL Regular Cab 2024 · cassone da 6,5 piedi (Stati Uniti)
    .ficha-pickup-toyota-hilux-hl3 = Toyota Hilux HL3 4×4 doppia cabina · cerchi da 15 pollici (Regno Unito)
    .ficha-portuario-kalmar-drg450 = Kalmar DRG450-60S5 · Reach stacker con container ISO 40' (Internazionale)
    .ficha-retroexcavadora-case-580n-s2 = CASE 580N Series 2 · 4×4 (America Latina)
    .ficha-retroexcavadora-deere-310sl = John Deere 310SL · MFWD (Internazionale)
    .ficha-rodillo-dynapac-cc1400-vi = Dynapac CC1400 VI · rullo tandem (Internazionale)
    .ficha-sedan-toyota-camry-2002 = Toyota Camry 2,4 VVT-i · modello 2002 (Regno Unito)
    .ficha-suv-toyota-chr-2024 = Toyota C-HR 1,8 Hybrid 2024 · cerchi da 17 pollici (Regno Unito)
    .ficha-suv-toyota-highlander-2021 = Toyota Highlander Hybrid 2021 · cerchi da 20 pollici (Regno Unito)
    .ficha-suv-toyota-land-cruiser-48v-2026 = Toyota Land Cruiser 48V Invincible 2026 (Regno Unito)
    .ficha-suv-toyota-rav4-hybrid = Toyota RAV4 Hybrid · cerchi da 17 pollici (Regno Unito)
    .ficha-tracto-hino-ss-2848 = Hino 700 SS 2848 6×4 · passo 3,988 m (Australia)
    .ficha-triciclo-honda-gyro-canopy = Honda Gyro Canopy · 2BH-TA03 (Giappone)
    .gh-rdg-automovil = Autovettura S-5 4,70 m (RDG)
    .gh-rdg-bus-12 = Autobus L-12 12,10 m (RDG)
    .gh-rdg-camion-12 = Autocarro L-12 12,10 m (RDG)
    .gh-rdg-camion-9 = Autocarro L-9 9,10 m (RDG)
    .gh-rdg-furgon = Furgone M-6 6,00 m (RDG)
    .gh-rdg-semirremolque-17 = Autoarticolato T-17 16,50 m (RDG)
    .gh-rdg-semirremolque-21 = Autoarticolato T-21 21,00 m (RDG)
    .hk-tpdm-automovil = Autovettura 4,57 m (TPDM)
    .hk-tpdm-automovil-grande = Autovettura grande 5,49 m (TPDM)
    .hk-tpdm-bomberos = Piattaforma aerea dei vigili del fuoco 11,80 m (TPDM)
    .hk-tpdm-bus-12 = Autobus a due piani 12,00 m (TPDM)
    .hk-tpdm-bus-fleetline = Autobus a due piani 10,01 m (TPDM)
    .hk-tpdm-bus-ligero = Minibus 6,99 m (TPDM)
    .hk-tpdm-bus-metro = Autobus a due piani 11,45 m (TPDM)
    .hk-tpdm-bus-turismo-austin = Autobus da turismo 9,15 m (TPDM)
    .hk-tpdm-bus-turismo-bedford = Autobus da turismo 9,09 m (TPDM)
    .hk-tpdm-camion-reparto = Autocarro per consegne 7,63 m (TPDM)
    .hk-tpdm-contenedor = Autoarticolato portacontainer 16,00 m (TPDM)
    .hn-soptravi-automovil = Autovettura Ap 5,80 m (SOPTRAVI)
    .hn-soptravi-bus = Autobus B 9,10 m (SOPTRAVI)
    .hn-soptravi-semirremolque-t2-s2 = Autoarticolato T2-S2 16,00 m (SOPTRAVI)
    .hn-soptravi-semirremolque-t3-s2 = Autoarticolato T3-S2 17,90 m (SOPTRAVI)
    .hr-hc-camion-remolque = Autotreno 18,75 m (HC)
    .hr-hc-camion-remolque-ejes-centrales = Autotreno con rimorchio ad asse centrale 18,75 m (HC)
    .hr-hc-semirremolque = Autoarticolato 16,50 m (HC)
    .id-pdgj-automovil = Autovettura 4,19 m (PDGJ)
    .id-pdgj-bomberos-2-ejes = Automezzo dei vigili del fuoco 7,73 m (PDGJ)
    .id-pdgj-bomberos-3-ejes = Automezzo dei vigili del fuoco 9,93 m (PDGJ)
    .id-pdgj-bus-12 = Autobus 12,10 m (PDGJ)
    .id-pdgj-bus-7 = Autobus 7,26 m (PDGJ)
    .id-pdgj-bus-8 = Autobus 7,68 m (PDGJ)
    .id-pdgj-bus-urbano-12 = Autobus urbano 11,95 m (PDGJ)
    .id-pdgj-bus-urbano-7 = Autobus urbano 7,30 m (PDGJ)
    .id-pdgj-camion-12 = Autocarro a 2 assi 11,95 m (PDGJ)
    .id-pdgj-camion-3-ejes = Autocarro a 3 assi 11,95 m (PDGJ)
    .id-pdgj-camion-8 = Autocarro a 2 assi 7,60 m (PDGJ)
    .id-pdgj-camion-9 = Autocarro a 2 assi 8,85 m (PDGJ)
    .id-pdgj-minibus-5 = Minibus 5,38 m (PDGJ)
    .id-pdgj-minibus-6 = Minibus 6,17 m (PDGJ)
    .id-pdgj-semirremolque-4-ejes = Autoarticolato a 4 assi 16,20 m (PDGJ)
    .id-pdgj-semirremolque-6-ejes = Autoarticolato a 6 assi 16,40 m (PDGJ)
    .ie-dngeo-automovil = Autovettura 4,22 m (DN-GEO-03060)
    .ie-dngeo-bus = Autobus 12,00 m (DN-GEO-03060)
    .ie-dngeo-bus-articulado = Autosnodato 17,87 m (DN-GEO-03060)
    .ie-dngeo-camion = Autocarro 11,00 m (DN-GEO-03060)
    .ie-dngeo-camion-remolque = Autotreno 18,75 m (DN-GEO-03060)
    .ie-dngeo-semirremolque = Autoarticolato 16,48 m (DN-GEO-03060)
    .il-hanchayot-automovil = Autovettura P 5,00 m (Hanchayot)
    .il-hanchayot-bus = Autobus urbano BUS 12,00 m (Hanchayot)
    .il-hanchayot-bus-articulado = Autosnodato A-BUS 17,95 m (Hanchayot)
    .il-hanchayot-bus-articulado-largo = Autosnodato BRT 18,75 m (Hanchayot)
    .il-hanchayot-camion = Autocarro SU 9,00 m (Hanchayot)
    .il-hanchayot-camion-remolque = Autotreno WB-15 18,75 m (Hanchayot)
    .il-hanchayot-semirremolque-wb12 = Autoarticolato WB-12 14,10 m (Hanchayot)
    .il-hanchayot-semirremolque-wb15 = Autoarticolato WB-15 17,60 m (Hanchayot)
    .il-hanchayot-vehiculo-servicio = Veicolo di servizio SV 9,50 m (Hanchayot)
    .is-vhr-automovil = Autovettura 4,80 m (Veghönnunarreglur)
    .is-vhr-bus-3-ejes = Autobus a 3 assi 15,00 m (Veghönnunarreglur)
    .is-vhr-bus-articulado = Autosnodato 18,00 m (Veghönnunarreglur)
    .is-vhr-camion = Autocarro 12,00 m (Veghönnunarreglur)
    .is-vhr-camion-pequeno = Autocarro piccolo 8,00 m (Veghönnunarreglur)
    .is-vhr-camion-remolque-22 = Autotreno 22,00 m (Veghönnunarreglur)
    .is-vhr-camion-remolque-25 = Autotreno 25,25 m (Veghönnunarreglur)
    .is-vhr-semirremolque-16 = Autoarticolato 16,50 m (Veghönnunarreglur)
    .is-vhr-semirremolque-18 = Autoarticolato 18,75 m (Veghönnunarreglur)
    .jp-kozorei-camion = Autocarro 12,00 m (Kozorei)
    .jp-kozorei-semirremolque = Autoarticolato 16,50 m (Kozorei)
    .jp-kozorei-turismo = Autovettura 4,70 m (Kozorei)
    .jp-kozorei-vehiculo-pequeno = Veicolo piccolo 6,00 m (Kozorei)
    .ke-rdm-bus = Autobus DV2 12,30 m (RDM 1.3)
    .ke-rdm-bus-articulado = Autosnodato DV3 18,30 m (RDM 1.3)
    .ke-rdm-camion = Autocarro DV4 11,00 m (RDM 1.3)
    .ke-rdm-camion-remolque = Autotreno DV7 22,00 m (RDM 1.3)
    .ke-rdm-interlink = Doppio semirimorchio interlink DV8 22,00 m (RDM 1.3)
    .ke-rdm-semirremolque-15 = Autoarticolato DV5 15,00 m (RDM 1.3)
    .ke-rdm-semirremolque-18 = Autoarticolato DV6 18,50 m (RDM 1.3)
    .ke-rdm-semirremolque-22 = Autoarticolato DV9 22,00 m (RDM 1.3)
    .ke-rdm-utilitario = Fuoristrada 4×4 DV1 5,80 m (RDM 1.3)
    .kr-gujo-camion = Autocarro a 3 assi 13,00 m (Gujo Gyuchik)
    .kr-gujo-semirremolque = Autoarticolato a 4 assi 16,70 m (Gujo Gyuchik)
    .kr-gujo-turismo = Autovettura 4,70 m (Gujo Gyuchik)
    .kr-gujo-vehiculo-pequeno = Veicolo piccolo 6,00 m (Gujo Gyuchik)
    .la-rdm-bus-3-ejes = Autobus a 3 assi B12 12,20 m (RDM Laos)
    .la-rdm-camion = Autocarro o autobus SU 9,10 m (RDM Laos)
    .la-rdm-semirremolque-wb12 = Autoarticolato WB12 15,20 m (RDM Laos)
    .la-rdm-semirremolque-wb15 = Autoarticolato WB15 16,70 m (RDM Laos)
    .lr-mpw-bus = Autobus 12,20 m (MPW)
    .lr-mpw-camion = Autocarro 11,00 m (MPW)
    .lt-r3601-automovil = Autovettura 4,70 m (R 36-01)
    .lt-r3601-bus-2-pisos = Autobus a due piani 12,00 m (R 36-01)
    .lt-r3601-bus-articulado = Autosnodato 17,40 m (R 36-01)
    .lt-r3601-bus-turismo = Autobus da turismo 12,00 m (R 36-01)
    .lt-r3601-bus-urbano = Autobus urbano 11,48 m (R 36-01)
    .lt-r3601-camion-3-ejes = Autocarro a 3 assi 9,50 m (R 36-01)
    .lt-r3601-camion-remolque = Autotreno 18,00 m (R 36-01)
    .lt-r3601-furgon = Furgone 6,00 m (R 36-01)
    .lt-r3601-recolector-2-ejes = Compattatore a 2 assi 7,64 m (R 36-01)
    .lt-r3601-recolector-3-ejes = Compattatore a 3 assi 9,45 m (R 36-01)
    .lt-r3601-semirremolque = Autoarticolato 15,39 m (R 36-01)
    .lv-lvc-automovil = Autovettura 4,88 m (LVC)
    .lv-lvc-bus-12 = Autobus a 2 assi 12,00 m (LVC)
    .lv-lvc-bus-13 = Autobus a 3 assi 13,70 m (LVC)
    .lv-lvc-bus-15 = Autobus a 3 assi 14,95 m (LVC)
    .lv-lvc-bus-articulado = Autosnodato 18,00 m (LVC)
    .lv-lvc-camion-2-ejes = Autocarro a 2 assi 9,22 m (LVC)
    .lv-lvc-camion-3-ejes = Autocarro a 3 assi 9,70 m (LVC)
    .lv-lvc-camion-recolector = Compattatore 9,90 m (LVC)
    .lv-lvc-camion-remolque = Autotreno 18,75 m (LVC)
    .lv-lvc-furgon = Furgone 6,84 m (LVC)
    .lv-lvc-semirremolque = Autoarticolato 16,50 m (LVC)
    .mercedes-benz-o500u = Mercedes-Benz O 500 U
    .mw-lvrm-automovil = Autovettura DV1 5,00 m (LVRM)
    .mw-lvrm-bus = Autobus DV4 12,30 m (LVRM)
    .mw-lvrm-camion = Autocarro DV3 9,10 m (LVRM)
    .mx-sct-c = Autocarro a 3 assi C 12,50 m (SCT)
    .mx-sct-de-1890 = Autoarticolato DE-1890 20,88 m (SCT)
    .mx-sct-de-1980 = Autoarticolato DE-1980 22,41 m (SCT)
    .mx-sct-de-2545 = Autoarticolato con rimorchio DE-2545 27,40 m (SCT)
    .mx-sct-de-2970 = Autoarticolato con rimorchio DE-2970 31,66 m (SCT)
    .mz-ane-bus = Autobus DV3 12,10 m (ANE)
    .mz-ane-camion = Autocarro DV2 11,00 m (ANE)
    .mz-ane-semirremolque = Autoarticolato DV4 15,00 m (ANE)
    .mz-ane-utilitario = Fuoristrada 4×4 DV1 5,80 m (ANE)
    .ng-fmw-automovil = Autovettura 4,80 m (FMW)
    .ng-fmw-bus = Autobus 12,30 m (FMW)
    .ng-fmw-camion = Autocarro 9,10 m (FMW)
    .ng-fmw-semirremolque = Autoarticolato WB-15 17,00 m (FMW)
    .nl-crow-ambulancia = Ambulanza 6,27 m (CROW)
    .nl-crow-automovil = Autovettura 4,88 m (CROW)
    .nl-crow-automovil-bote = Autovettura con rimorchio portabarche 12,88 m (CROW)
    .nl-crow-automovil-caballos = Autovettura con rimorchio per cavalli 8,38 m (CROW)
    .nl-crow-automovil-remolque = Autovettura con rimorchio furgonato 10,88 m (CROW)
    .nl-crow-bomberos = Automezzo dei vigili del fuoco 12,00 m (CROW)
    .nl-crow-bus-2-ejes = Autobus a 2 assi 12,02 m (CROW)
    .nl-crow-bus-3-ejes = Autobus a 3 assi 15,00 m (CROW)
    .nl-crow-bus-articulado = Autosnodato 18,75 m (CROW)
    .nl-crow-camion = Autocarro 12,00 m (CROW)
    .nl-crow-camion-remolque = Autotreno 19,25 m (CROW)
    .nl-crow-camion-rescate = Carro attrezzi 12,00 m (CROW)
    .nl-crow-casa-rodante = Autocaravan 10,00 m (CROW)
    .nl-crow-cosechadora = Mietitrebbia 12,00 m (CROW)
    .nl-crow-scooter-movilidad = Scooter per mobilità ridotta 1,32 m (CROW)
    .nl-crow-semirremolque = Autoarticolato 16,50 m (CROW)
    .nl-crow-tractor-agricola = Trattore agricolo con rimorchio 18,00 m (CROW)
    .no-n100-automovil = Autovettura 4,80 m (N100)
    .no-n100-bus-3-ejes = Autobus a 3 assi 15,00 m (N100)
    .no-n100-camion = Autocarro 12,00 m (N100)
    .no-n100-camion-pequeno = Autocarro piccolo 8,00 m (N100)
    .no-n100-camion-remolque = Autotreno 22,00 m (N100)
    .no-n100-tren-modular = Complesso modulare B doppio 25,25 m (N100)
    .nz-rts18-bus-turismo = Autobus da turismo 12,60 m (RTS 18)
    .nz-rts18-camion-grande = Autocarro grande 11,50 m (RTS 18)
    .nz-rts18-camion-mediano = Autocarro medio 8,00 m (RTS 18)
    .nz-rts18-semirremolque = Autoarticolato 17,90 m (RTS 18)
    .pl-wrd31-automovil = Autovettura 5,10 m (WR-D-31-1)
    .pl-wrd31-bus-2-ejes = Autobus a 2 assi 13,50 m (WR-D-31-1)
    .pl-wrd31-bus-3-ejes = Autobus a 3 assi 15,00 m (WR-D-31-1)
    .pl-wrd31-bus-articulado = Autosnodato 18,75 m (WR-D-31-1)
    .pl-wrd31-camion = Autocarro 12,00 m (WR-D-31-1)
    .pl-wrd31-camion-municipal = Compattatore 9,90 m (WR-D-31-1)
    .pl-wrd31-camion-remolque = Autotreno 18,75 m (WR-D-31-1)
    .pl-wrd31-semirremolque = Autoarticolato 16,50 m (WR-D-31-1)
    .pl-wrd31-tractor-agricola = Trattore agricolo con due rimorchi 22,00 m (WR-D-31-1)
    .redevu-auto-468 = Autovettura 4,68 m (REDEVU)
    .redevu-auto-579 = Autovettura 5,79 m (REDEVU)
    .redevu-bus-articulado-clase-c = Autosnodato classe C 18,29 m (REDEVU)
    .redevu-bus-clase-a = Autobus classe A 10,91 m (REDEVU)
    .redevu-bus-clase-b = Autobus classe B 13,72 m, doppio asse posteriore (REDEVU)
    .redevu-bus-interurbano = Autobus interurbano 12,20 m (REDEVU)
    .redevu-camion-2-ejes = Autocarro a 2 assi 9,15 m (REDEVU)
    .redevu-tracto-semirremolque = Autoarticolato 16,70 m (REDEVU)
    .se-vgu-automovil = Autovettura 4,90 m (VGU)
    .se-vgu-automovil-casa-rodante = Autovettura con caravan 13,30 m (VGU)
    .se-vgu-bomberos-escala = Autoscala dei vigili del fuoco 14,30 m (VGU)
    .se-vgu-bus-3-ejes = Autobus a 3 assi 15,00 m (VGU)
    .se-vgu-bus-3-ejes-direccional = Autobus a 3 assi con asse posteriore sterzante 15,00 m (VGU)
    .se-vgu-bus-articulado = Autosnodato 18,00 m (VGU)
    .se-vgu-bus-largo = Autobus lungo 13,00 m (VGU)
    .se-vgu-bus-urbano = Autobus urbano 12,00 m (VGU)
    .se-vgu-cama-baja = Autoarticolato con semirimorchio ribassato 19,00 m (VGU)
    .se-vgu-camion-cisterna = Autocisterna o compattatore 9,40 m (VGU)
    .se-vgu-camion-forestal = Autotreno per legname 24,00 m (VGU)
    .se-vgu-camion-pesado = Autocarro pesante 12,00 m (VGU)
    .se-vgu-minibus = Minibus 7,00 m (VGU)
    .se-vgu-quitanieves = Autocarro spazzaneve 10,95 m (VGU)
    .se-vgu-semirremolque = Autoarticolato 16,00 m (VGU)
    .se-vgu-tractor-agricola = Trattore agricolo con rimorchio 13,30 m (VGU)
    .se-vgu-tren-modular-25 = Autotreno modulare 25,25 m (VGU)
    .se-vgu-tren-modular-34 = Complesso modulare AB doppio 34,50 m (VGU)
    .sk-ssc-automovil = Autovettura M1 4,57 m (SSC)
    .sk-ssc-bus = Autobus M3 11,79 m (SSC)
    .sk-ssc-bus-articulado = Autosnodato M3 18,75 m (SSC)
    .sk-ssc-camion-2-ejes = Autocarro N2 8,68 m (SSC)
    .sk-ssc-camion-3-ejes = Autocarro N3 9,80 m (SSC)
    .sk-ssc-camion-remolque = Autotreno N3 18,75 m (SSC)
    .sk-ssc-furgon = Furgone N1 5,51 m (SSC)
    .sk-ssc-semirremolque = Autoarticolato 16,50 m (SSC)
    .sl-slra-bus = Autobus 12,10 m (SLRA)
    .sl-slra-camion = Autocarro 11,00 m (SLRA)
    .sl-slra-semirremolque = Autoarticolato 15,20 m (SLRA)
    .ss-mrb-bus = Autobus DV3 12,10 m (MRB)
    .ss-mrb-camion = Autocarro DV2 11,00 m (MRB)
    .ss-mrb-semirremolque = Autoarticolato DV4 15,20 m (MRB)
    .ss-mrb-utilitario = Fuoristrada 4×4 DV1 5,80 m (MRB)
    .tw-motc-automovil = Autovettura 5,50 m (MOTC)
    .tw-motc-bus = Autobus 12,20 m (MOTC)
    .tw-motc-camion = Autocarro 9,00 m (MOTC)
    .tw-motc-doble-semirremolque-wb18 = Doppio semirimorchio WB18 20,00 m (MOTC)
    .tw-motc-semirremolque-wb12 = Autoarticolato WB12 15,00 m (MOTC)
    .tw-motc-semirremolque-wb15 = Autoarticolato WB15 16,50 m (MOTC)
    .tz-rgdm-automovil = Autovettura 4,80 m (RGDM)
    .tz-rgdm-bus = Autobus 12,30 m (RGDM)
    .tz-rgdm-camion = Autocarro 9,10 m (RGDM)
    .tz-rgdm-camion-remolque = Autotreno 19,20 m (RGDM)
    .tz-rgdm-semirremolque = Autoarticolato WB-15 17,40 m (RGDM)
    .ua-hbn-automovil = Autovettura 5,79 m (HBN V.2.3-555)
    .ua-hbn-bus-2-ejes = Autobus a 2 assi 13,00 m (HBN V.2.3-555)
    .ua-hbn-bus-3-ejes = Autobus a 3 assi 14,50 m (HBN V.2.3-555)
    .ua-hbn-camion = Autocarro 9,15 m (HBN V.2.3-555)
    .ua-hbn-camion-remolque-22 = Autotreno 22,00 m (HBN V.2.3-555)
    .ua-hbn-camion-remolque-25 = Autotreno 25,25 m (HBN V.2.3-555)
    .ug-urdm-automovil = Autovettura 4,80 m (URDM)
    .ug-urdm-bus = Autobus DV-3 12,10 m (URDM)
    .ug-urdm-camion = Autocarro DV-2 9,10 m (URDM)
    .ug-urdm-semirremolque-17 = Autoarticolato DV-4 16,70 m (URDM)
    .ug-urdm-semirremolque-21 = Autoarticolato DV-5 21,00 m (URDM)
    .ug-urdm-utilitario = Fuoristrada 4×4 DV-1 5,80 m (URDM)
    .us-ca-hdm-bus-12 = Autobus 12,19 m (HDM)
    .us-ca-hdm-bus-14 = Autobus o autocaravan 13,72 m (HDM)
    .us-ca-hdm-bus-articulado = Autosnodato 18,29 m (HDM)
    .us-ca-hdm-semirremolque-legal = Autoarticolato CA Legal 19,81 m (HDM)
    .us-ca-hdm-semirremolque-staa = Autoarticolato STAA 21,95 m (HDM)
    .yutong-e12 = Yutong E12 (ZK6128BEVG)
    .yutong-e9 = Yutong E9 (ZK6890BEVG)
    .za-redbook-automovil = Autovettura 4,80 m (Red Book 2000)
    .za-redbook-bus = Autobus 12,30 m (Red Book 2000)
    .za-redbook-camion = Autocarro 9,10 m (Red Book 2000)
    .za-redbook-camion-remolque = Autotreno 19,20 m (Red Book 2000)
    .za-redbook-semirremolque = Autoarticolato WB-15 17,00 m (Red Book 2000)
    .zm-rda-automovil = Autovettura DV1 5,00 m (RDA)
    .zm-rda-bus = Autobus DV4 12,30 m (RDA)
    .zm-rda-camion-11 = Autocarro DV3 11,00 m (RDA)
    .zm-rda-camion-9 = Autocarro SU 9,10 m (RDA)
    .zm-rda-utilitario = Fuoristrada 4×4 DV2 5,80 m (RDA)

## I mercati dei file di veicolo, per il loro nome spagnolo in minuscolo,
## senza accenti e con trattini («Reino Unido» diventa reino-unido)

market =
    .alemania = Germania
    .australia = Australia
    .austria = Austria
    .brasil = Brasile
    .chile = Cile
    .ee-uu = USA
    .estados-unidos = Stati Uniti
    .europa = Europa
    .francia = Francia
    .indonesia = Indonesia
    .internacional = Internazionale
    .internacional-catalogo-en-espanol = Internazionale (catalogo in spagnolo)
    .italia = Italia
    .japon = Giappone
    .latinoamerica = America Latina
    .mexico = Messico
    .norteamerica = America del Nord
    .reino-unido = Regno Unito

## Le viste del veicolo nella libreria

preview =
    .title-side = Vista laterale quotata
    .title-plan = Vista in pianta quotata
    .title-3d = Vista tridimensionale
    .side-length = Lunghezza totale: { $value } m
    .plan-length = Lunghezza totale { $value } m
    .plan-width = Larghezza { $value } m
    .hitch-to-axle = Distanza aggancio-asse: { $value } m

## Lo sterzo posteriore nella libreria: controfase e carrello

rear-steering =
    .steering = Sterzo
    .front-only = Solo anteriore
    .counter-phase = Anteriore e posteriore in controfase
    .bogie-angle = Sterzata del carrello · elemento { $unit } (°; + sinistra)
    .choose-mode = Scegliere una modalità di sterzo valida.
    .bogie-degrees = Inserire l'angolo del carrello in gradi.
    .bad-setting = Impostazione di sterzo non valida «{ $token }».
    .no-such-unit = Il veicolo non ha l'elemento { $unit }.
    .no-bogie = L'elemento { $unit } non ha un carrello sterzante.
    .bogie-error = Carrello dell'elemento { $unit }: { $error }.

## STLN STEERING e ciò che condividono le finestre dei numeri. Ogni $what è il
## soggetto della frase: «Il raggio di volta», «La velocità massima».

steering =
    .title = Sterzo
    .prompt = Compilare la finestra «Sterzo»:
    .radius = Raggio di volta (m):
    .not-saved = Non salvato: { $error }
    .the-radius = Il raggio di volta
    .the-speed = La velocità
    .the-lock-to-lock = Il tempo da battuta a battuta
    .not-a-number = { $what } deve essere un numero.
    .not-positive = { $what } deve essere maggiore di zero.
    .below-minimum = Il raggio di volta ({ $radius } m) è inferiore al minimo ({ $minimum } m).
    .superelevation-not-a-number = La pendenza trasversale deve essere un numero (o vuota).
    .superelevation-range = La pendenza trasversale ({ $value } %) deve essere compresa tra { $low } e { $high } %.
    .friction-not-a-number = L'aderenza trasversale deve essere un numero (o vuota).
    .friction-range = L'aderenza trasversale ({ $value }) deve essere compresa tra { $low } e { $high }.
    .no-curve = La pendenza trasversale ({ $superelevation } %) e l'aderenza ({ $friction }) hanno somma nulla o negativa.

## STLN SIMULATE

simulate =
    .title = Simula
    .submit = Simula
    .prompt = Compilare la finestra «Simula»:
    .not-simulated = Non simulata: { $error }
    .speed = Velocità (km/h):
    .lock-to-lock = Tempo del volante da battuta a battuta (s):
    .lock-to-lock-basis = Fonte:
    .lock-to-lock-standard = Norma: { $seconds } s
    .lock-to-lock-vehicle = Veicolo: { $seconds } s
    .lock-to-lock-other = Altro
    .superelevation = Pendenza trasversale (%):
    .side-friction = Aderenza trasversale:
    .table-friction = { $friction } ({ $standard }, { $speed } km/h)
    .table-friction-from = { $friction } ({ $standard }, da { $speed } km/h)
    .miss-tolerance = Tolleranza di raggiungimento (m):
    .miss-tolerance-not-a-number = La tolleranza di raggiungimento deve essere un numero.
    .miss-tolerance-range = La tolleranza di raggiungimento ({ $value } m) deve essere compresa tra { $low } e { $high } m.

## STLN PROFILE: la finestra e il grafico che disegna

profile =
    .title = Profilo di velocità
    .prompt = Compilare la finestra «Profilo di velocità»:
    .graph-point = Punto del grafico:
    .pick-an-entity = Selezionare un'entità di una traiettoria di Steerline.
    .reverse = Non c'è profilo di velocità in retromarcia.
    .not-drawn = Non disegnato: { $error }
    .max-speed = Velocità massima (km/h):
    .start-speed = Velocità iniziale (km/h):
    .acceleration = Accelerazione (m/s²):
    .deceleration = Decelerazione (m/s²):
    .marks-every = Tacche ogni (m):
    .the-max-speed = La velocità massima
    .the-start-speed = La velocità iniziale
    .the-acceleration = L'accelerazione
    .the-deceleration = La decelerazione
    .the-marks-spacing = La distanza tra le tacche
    .negative-start = La velocità iniziale non può essere negativa.
    .start-above-max = La velocità iniziale ({ $start } km/h) non può superare quella massima ({ $max } km/h).
    .marks-minimum = Le tacche devono distare almeno 1 m.
    .settings-out-of-range = le sue impostazioni sono fuori dagli intervalli della finestra
    .marks-too-close = le sue tacche non distano almeno 1 m
    .point-not-a-number = il punto del suo grafico non è un numero
    .axis-distance = Progressiva (m)
    .axis-speed = Velocità (km/h)
    .graph-title = Profilo di velocità – { $vehicle }
    .table-max = Vmax: { $value } km/h
    .table-min = Vmin: { $value } km/h
    .table-acceleration = Accelerazione: { $value } m/s²
    .table-deceleration = Decelerazione: { $value } m/s²
    .table-superelevation = Pendenza trasversale: { $value } %
    .table-friction = Aderenza trasversale: { $value }
    .table-friction-from-table = Aderenza trasversale: secondo la tabella { $standard }

## STLN CLEARANCE

clearance =
    .title = Collisioni e franco
    .prompt = Compilare la finestra «Collisioni e franco»:
    .curbs = Cordoli (ruote)
    .obstacles = Muri e ostacoli (carrozzeria)
    .pick = Seleziona nel disegno
    .curb-gap = Franco dai cordoli (m):
    .obstacle-gap = Franco dagli ostacoli (m):
    .outline = Disegna il franco
    .pick-curb = Selezionare un cordolo:
    .pick-obstacle = Selezionare un ostacolo:
    .nothing-chosen = Selezionare cordoli od ostacoli.
    .no-lines = Sui layer selezionati non ci sono linee.
    .gap-range = Il franco deve andare da 0 a 10 m.
    .unread =
        { $count ->
            [one] { $count } oggetto sui layer selezionati non può essere confrontato.
           *[other] { $count } oggetti sui layer selezionati non possono essere confrontati.
        }
    .picked-unread = Questo oggetto non può essere confrontato.
    .layer-missing = Il layer { $layer } non ha linee visibili.
    .xref-not-loaded = Riferimento esterno non caricato: { $name }.

## Disegnare, rifare e scegliere traiettorie. $path è l'id della traiettoria.

edit =
    .no-paths = Il disegno non ha traiettorie di Steerline.
    .no-such-path = Nel disegno non c'è una traiettoria { $path }.
    .not-steerline = Non è una traiettoria di Steerline.
    .pasted-copy = Quell'entità è una copia incollata della traiettoria { $path }.
    .template-not-simulated = Le svolte tipo non possono essere simulate.
    .reverse-not-simulated = La retromarcia non può essere simulata.
    .missing-height = Manca l'altezza di un elemento: il veicolo non viene disegnato in 3D.
    .no-trailer = Il veicolo non ha rimorchio.
    .not-uncoupled = La traiettoria non è sganciata.
    .invalid-vehicle = Il veicolo «{ $vehicle }» non è valido ({ $reason }).
    .invalid-vehicle-of-path = Il veicolo «{ $vehicle }» della traiettoria { $path } non è valido ({ $reason }).
    .segment-too-long-in-path = Traiettoria { $path }: il tratto fino al punto { $point } misura { $travel } m; il massimo è 2 km.
    .segment-would-be-too-long = Il tratto fino al punto { $point } misurerebbe { $travel } m; il massimo è 2 km.
    .not-all-added = OCS ha accettato { $added } entità su { $count }; non è stato disegnato nulla.
    .added-entities-left = OCS non ha rimosso { $left } delle entità che aveva aggiunto.
    .appid-not-registered = Non è stato possibile registrare l'applicazione STEERLINE.
    .path-not-saved = Non è stato possibile salvare la traiettoria { $path } ({ $error }); non è stato disegnato nulla.
    .old-entities-left = OCS non ha rimosso { $refused } delle { $count } entità precedenti della traiettoria { $path }.
    .entities-left = OCS non ha rimosso { $refused } delle { $count } entità della traiettoria { $path }.
    .record-not-removed = Il record della traiettoria { $path } non è stato rimosso ({ $error }).
    .settings-not-saved = Non è stato possibile salvare le impostazioni ({ $error }).
    .style-not-applied = Lo stile non è stato applicato: { $problem }.
    .style-not-saved = Non è stato possibile salvare lo stile ({ $error }).
    .not-redrawn = La traiettoria «{ $path }» non è stata ridisegnata: { $reason }
    .path-changed = La traiettoria { $path } è cambiata nel disegno.
    .path-unreadable = Impossibile leggere la traiettoria { $path } ({ $error }).
    .path-unreadable-because = Impossibile leggere la traiettoria «{ $path }»: { $reason }
    .pick-path-to-edit = Selezionare la traiettoria da modificare:
    .pick-point-to-move = Selezionare il punto da spostare:
    .new-start-position = Nuova posizione del punto iniziale:
    .new-point-position = Nuova posizione del punto { $point }:
    .point-behind = Quel punto è dietro il veicolo.
    .point-too-close = Quel punto è troppo vicino al veicolo.
    .point-no-longer-reached = Quel punto non è più raggiungibile.
    .point-inside-circle = Quel punto è dentro il cerchio di volta.
    .point-ahead-of-rear-axle = Quel punto è davanti all'asse posteriore.
    .point-inside-rear-circle = Quel punto è dentro il cerchio di volta dell'asse posteriore.
    .point-unreachable = Quel punto non è raggiungibile.
    .no-segment-left = Con il punto lì non resta nessun tratto.
    .no-segment-with-vehicle = Con { $vehicle } la traiettoria { $path } non ha nessun tratto.
    .pick-path-to-redo-with = Selezionare la traiettoria da rifare con { $vehicle } ({ $id }):
    .pick-path-to-uncouple = Selezionare la traiettoria da sganciare:
    .pick-uncoupling-point = Selezionare il punto di sgancio:
    .pick-path-to-couple = Selezionare la traiettoria da agganciare:
    .pick-path-to-delete = Selezionare la traiettoria da eliminare:
    .single-segment = La traiettoria { $path } ha un solo tratto.
    .sheet-point = Punto della scheda tecnica:

## STLN DRIVE: guidare. Tra parentesi quadre, la modalità e il raggio in vigore.

drive =
    .no-paths = Il disegno non ha traiettorie.
    .pick-path-to-continue = Selezionare la traiettoria da proseguire:
    .pick-path-to-branch = Selezionare la traiettoria dalla cui fine proseguire:
    .pick-path-to-copy = Selezionare la traiettoria da copiare:
    .start-point = Punto iniziale (Invio per terminare):
    .start-direction = Direzione iniziale (Invio per terminare):
    .next-free = Punto successivo [modalità libera, { $radius }] (Invio per terminare):
    .next-arc = Punto successivo [modalità arco, { $arc }] (Invio per terminare):
    .next-straight = Punto successivo [modalità rettilinea] (Invio per terminare):
    .next-reverse-free = Punto successivo dell'asse posteriore, in retromarcia [modalità libera, { $radius }] (Invio per terminare):
    .next-reverse-arc = Punto successivo dell'asse posteriore, in retromarcia [modalità arco, { $arc }] (Invio per terminare):
    .next-reverse-straight = Punto successivo dell'asse posteriore, in retromarcia [modalità rettilinea] (Invio per terminare):
    .radius = raggio { $value } m
    .min-radius = raggio minimo { $value } m
    .rear-radius = raggio dell'asse posteriore { $value } m
    .min-rear-radius = raggio minimo dell'asse posteriore { $value } m
    .arc-of = arco di { $degrees }°, raggio { $value } m
    .rear-arc-of = arco di { $degrees }°, raggio dell'asse posteriore { $value } m
    .radius-last-arc = raggio { $value } m; ultimo arco: { $degrees }°
    .rear-radius-last-arc = raggio dell'asse posteriore { $value } m; ultimo arco: { $degrees }°
    .point-behind = Punto dietro il veicolo.
    .point-too-close = Punto troppo vicino al veicolo.
    .point-inside-circle = Punto dentro il cerchio di volta.
    .cannot-drive-there = Impossibile guidare fino a quel punto.
    .point-ahead-of-rear-axle = Punto davanti all'asse posteriore.
    .point-too-close-to-rear-axle = Punto troppo vicino all'asse posteriore.
    .point-inside-rear-circle = Punto dentro il cerchio di volta dell'asse posteriore.
    .cannot-reverse-there = Impossibile retrocedere fino a quel punto.
    .too-close-to-start = Punto troppo vicino al punto iniziale.

## STLN FOLLOW: seguire una linea già disegnata.

follow =
    .pick-line = Selezionare la linea che il veicolo deve seguire:
    .not-a-line = Selezionare una linea, un arco, una polilinea, una spline o un tracciato.
    .cannot-follow = Il veicolo non può seguire quella linea.
    .too-long = La linea misura { $length } km; il massimo è { $max } km.

## La traiettoria percorsa e la sua simulazione

geometry =
    .segment-too-long = Il tratto misurerebbe { $travel } m; il massimo è 2 km.
    .no-curve = La somma di pendenza trasversale e aderenza deve essere maggiore di 0.
    .invalid-settings = La velocità e il tempo da battuta a battuta devono essere maggiori di 0.
    .clicks-do-not-match = Non è stato possibile simulare la traiettoria: i suoi clic non coincidono con il percorso disegnato.
    .not-simulated = Non è stato possibile simulare la traiettoria.

## STLN SHEET: la tabella che disegna, «Etichetta: valore». La fonte è
## quella dei dati del veicolo, non tradotta.

stamp =
    .name = Nome: { $value }
    .source = Fonte: { $value }
    .width = Larghezza: { $value } m
    .height = Altezza: { $value }
    .height-of-unit = Altezza elemento { $unit }: { $value }
    .track = Carreggiata dell'asse: { $value } m
    .steering-angle = Angolo di sterzata: { $value }°
    .rear-only = Sterzo: solo posteriore
    .skid-steer = Sterzo: a slittamento
    .articulated = Sterzo: articolazione centrale
    .front-steer-articulated = Sterzo: anteriore e articolazione
    .articulation = Articolazione massima: { $value }°
    .counter-phase = Sterzo: in controfase
    .front-only = Sterzo: solo anteriore
    .bogie = Carrello elemento { $unit }: { $value }°
    .min-radius = Raggio minimo: { $value } m
    .speed = Velocità: { $value } km/h
    .lock-to-lock = Tempo da battuta a battuta: { $value } s
    .superelevation = Pendenza trasversale: { $value } %
    .friction = Aderenza trasversale: { $value }
    .friction-table = Aderenza trasversale: secondo la tabella { $standard }

## Svolte tipo e incroci: le etichette che disegnano e perché una svolta
## salvata non è valida

template =
    .outer-wheel = R ruota est.
    .outer-body = R esterno
    .inner = R interno
    .radius-label = { $name } { $value } m
    .turn-of = Svolta di { $angle }°
    .front-axle = R asse anteriore { $value } m
    .inner-rear-wheel = R ruota post. int. { $value } m
    .entry = Entrata { $value } m
    .exit = Uscita { $value } m
    .bad-angle = l'angolo della sua svolta ({ $angle }°) non è tra { $low } e 180°
    .bad-radius = il raggio della sua svolta non è un numero positivo
    .bad-length = una lunghezza di entrata o di uscita della sua svolta non è un numero pari o superiore a 0 m

## STLN TEMPLATE e STLN CORNER: le finestre

template-dialog =
    .template-title = Svolta tipo
    .corner-title = Svolta all'incrocio
    .template-prompt = Compilare la finestra «Svolta tipo»:
    .corner-prompt = Compilare la finestra «Svolta all'incrocio»:
    .start-point = Punto iniziale:
    .start-direction = Direzione iniziale:
    .not-drawn = Non disegnata: { $error }
    .angle = Angolo (°):
    .turn-angle = Angolo di svolta (°):
    .side = Lato:
    .left = Sinistra
    .right = Destra
    .radius = Raggio (m):
    .entry = Distanza di entrata (m):
    .exit = Distanza di uscita (m):
    .labels = Etichette:
    .yes = Sì
    .no = No
    .the-entry = La distanza di entrata
    .the-exit = La distanza di uscita
    .angle-not-listed = L'angolo ({ $angle }°) deve essere uno di questi: { $angles }.
    .angle-listed = L'angolo deve essere uno di questi: { $angles }.
    .angle-not-whole = L'angolo ({ $angle }°) deve essere un numero intero di gradi.
    .angle-range = L'angolo ({ $angle }°) deve essere compreso tra { $low }° e 180°.
    .angle-not-a-number = L'angolo deve essere un numero tra { $low }° e 180°.
    .bad-side = Il lato deve essere sinistra o destra.
    .radius-not-a-number = Il raggio deve essere un numero.
    .bad-labels = Le etichette devono essere sì o no.
    .leg-too-short = { $what } ({ $value } m) deve essere di almeno { $min } m.
    .too-long = Con un raggio di { $radius } m un tratto percorre { $travel } m; il massimo è 2 km.
    .corner-too-long = Con quel raggio ({ $radius } m) e quelle lunghezze un tratto percorre { $travel } m; il massimo è 2 km.

## Lo stile delle traiettorie: i suoi componenti e perché uno non è valido
## (frasi che seguono «Lo stile non è stato applicato:»)

style =
    .path = Percorso (asse anteriore)
    .body = Carrozzeria (fascia d'ingombro)
    .front-wheels = Ruote anteriori
    .rear-wheels = Ruote posteriori
    .silhouettes = Sagome
    .simulation = Simulazione
    .clearance = Franco
    .bad-color = il colore di «{ $name }» deve essere un indice da 1 a 255 o DaLayer
    .bad-weight = lo spessore di «{ $name }» non è uno degli spessori di linea di OCS
    .unnamed-linetype = il tipo di linea di «{ $name }» non ha nome
    .unknown-hatch = il tratteggio «{ $pattern }» non è tra quelli che Steerline conosce ({ $known })
    .transparency-range = la trasparenza del riempimento deve andare da 0 a { $max } %
    .spacing-range = la spaziatura del tratteggio deve andare da { $low } a { $high } m
    .every-range = la distanza tra le sagome deve andare da { $low } a { $high } m, o essere 0 per nessuna
    .default-not-saved = Non è stato possibile salvare lo stile predefinito in { $path }.
    .no-default = Non c'è uno stile predefinito salvato ({ $path }).
    .default-unreadable = Impossibile leggere lo stile predefinito in { $path }: { $why }.

## La sezione dello stile della finestra delle impostazioni. «DaLayer» e gli
## spessori si scrivono come in OCS.

style-dialog =
    .not-applied = Non applicato: { $error }
    .component = { $name }:
    .color = Colore:
    .linetype = Tipo di linea:
    .lineweight = Spessore linea:
    .by-layer = DaLayer
    .continuous = Continua
    .body-fill = Riempimento della fascia d'ingombro:
    .fill = Riempimento:
    .no-fill = Nessuno
    .solid = Pieno
    .hatch = Tratteggio { $pattern }
    .transparency = Trasparenza (%):
    .hatch-spacing = Spaziatura del tratteggio (m):
    .silhouettes-every = Sagome ogni (m):
    .save-default = Salva come stile predefinito
    .load-default = Usa lo stile predefinito
    .pick-linetype = Scegliere un tipo di linea dall'elenco per «{ $name }».
    .pick-lineweight = Scegliere uno spessore dall'elenco per «{ $name }».
    .pick-fill = Scegliere un riempimento dall'elenco.
    .the-transparency = La trasparenza
    .the-hatch-spacing = La spaziatura del tratteggio
    .the-silhouettes-spacing = La distanza tra le sagome
    .no-user-folder = Cartella dell'utente non trovata.

## Le traiettorie salvate nel disegno e perché una non si può aprire (frasi
## che seguono «… è danneggiata:»)

store =
    .unknown-format = La traiettoria salvata nel disegno ha un formato sconosciuto.
    .newer = La traiettoria è stata salvata da uno Steerline più recente (formato { $version }; questa versione legge fino al { $known }).
    .no-version = La traiettoria salvata nel disegno non indica la sua versione.
    .damaged = La traiettoria salvata nel disegno è danneggiata: { $why }.
    .path-damaged = La traiettoria { $path } salvata nel disegno è danneggiata: { $problem }.
    .other-path = Il record «{ $record }» del disegno contiene la traiettoria «{ $path }»; non viene usato.
    .bad-scale = la scala del disegno (metri per unità) non è un numero positivo
    .bad-start = il punto iniziale o la sua direzione non è un numero
    .steering-count = ha { $modes } modalità di guida per { $points } punti
    .node-count = ha { $marks } segni di clic per { $points } punti
    .initial-units = ha { $poses } posizioni iniziali di elementi per { $units } elementi del veicolo, o una non è un numero
    .trail-count = ha { $trails } tracce di trascinamento per { $points } punti
    .trail-not-dragged = il punto { $point } ha una traccia di trascinamento ma non è un clic trascinato
    .bad-trail = la traccia di trascinamento del punto { $point } è più lunga di 2 km o ha un punto che non è un numero
    .open-last-click = l'ultimo punto non chiude un clic
    .bad-point = il punto { $point } non è un numero
    .bad-free-steering = la guida libera del punto { $point } ha un raggio, una velocità, un tempo o un'aderenza non positivi, o un'aderenza o una pendenza trasversale fuori dagli intervalli della finestra Sterzo
    .bad-arc-radius = l'arco del punto { $point } ha un raggio che non è un numero positivo
    .bad-simulation = le impostazioni della sua simulazione hanno una velocità, un tempo o un'aderenza non positivi, un'aderenza o una pendenza trasversale fuori dagli intervalli della finestra Simula, o una pendenza trasversale e un'aderenza con somma nulla o negativa
    .bad-miss-tolerance = la tolleranza di raggiungimento della sua simulazione non è tra { $low } e { $high } m
    .rear-steering-format = lo sterzo posteriore richiede il formato 11 o successivo
    .format-12 = lo sterzo solo posteriore, a slittamento o ad articolazione centrale, e la ruota centrale (carreggiata dell'asse 0) richiedono il formato 12 o successivo
    .format-13 = i clic in modalità Libera senza trascinamento e i trascinamenti che seguono il cursore richiedono il formato 13 o successivo
    .format-14 = lo sterzo anteriore con articolazione del telaio richiede il formato 14 o successivo
    .format-15 = la pianta a rettangoli di un elemento richiede il formato 15 o successivo
    .format-20 = il punto di sgancio richiede il formato 20 o successivo
    .format-22 = il carico di un timone telescopico e la sterzata dell'asse posteriore comandata dall'articolazione richiedono il formato 22 o successivo
    .format-23 = il clic che segue una linea richiede il formato 23 o successivo
    .bad-uncoupling = sgancia al punto { $point } ma il suo ultimo clic è il { $last }
    .uncoupled-rigid = sgancia un veicolo senza rimorchio
    .bad-profile = il suo profilo di velocità non è valido: { $why }

## STLN CUSTOM: la finestra «Crea veicolo»

# .suggested-name: il nome proposto, quello del veicolo di base seguito dal segno.
# .own-vehicle-of e .copy-*: ciò che si scrive nel file del veicolo personalizzato, la sua fonte.
# .copy-*: l'id tra caporali senza spazi, «id»: Steerline lo rilegge per trovare il veicolo d'origine.
custom =
    .title = Crea veicolo
    .save = Salva
    .prompt = Compilare la finestra «Crea veicolo»:
    .name = Nome del veicolo:
    .suggested-name = { $base } (personalizzato)
    .suggested-name-numbered = { $base } (personalizzato { $n })
    .measures-metres = Misure (metri)
    .measures-metres-degrees = Misure (metri e gradi)
    .unit-metres = Elemento { $unit } (metri)
    .unit-metres-degrees = Elemento { $unit } (metri e gradi)
    .angles = Angoli (gradi)
    .length = Lunghezza totale (m):
    .width = Larghezza della carrozzeria (m):
    .height = Altezza totale (m, 0 se ignota):
    .front-overhang = Sbalzo anteriore (paraurti-asse) (m):
    .front-of-hitch = Parte anteriore davanti all'aggancio (m; negativa se inizia dietro di esso):
    .wheelbase = Passo (m):
    .front-to-rear-axle = Dalla parte anteriore all'asse posteriore (m):
    .rear-overhang = Sbalzo posteriore (asse-paraurti) (m):
    .corner-chamfer = Arrotondamento / smusso degli spigoli (m):
    .front-axle-position = Dalla parte anteriore all'asse anteriore (m):
    .front-track = Carreggiata dell'asse anteriore (m):
    .front-tyre = Larghezza dello pneumatico anteriore (m):
    .rear-track = Carreggiata dell'asse posteriore (m):
    .rear-tyre = Larghezza dello pneumatico posteriore (m):
    .counter-phase-front-lock = Sterzata massima anteriore in controfase (°):
    .counter-phase-rear-lock = Sterzata massima posteriore in controfase (°):
    .bogie-lock = Sterzata massima del carrello sterzante (°):
    .articulation-joint = Snodo dell'articolazione, dietro l'asse anteriore (m):
    .frame-articulation = Articolazione massima del telaio (°):
    .articulation-ratio = Sterzata dell'asse posteriore rispetto all'articolazione (rapporto):
    .reach-hitch = Aggancio del timone, dietro la ralla del carico (m):
    .hitch = Aggancio dietro l'asse posteriore (m):
    .towed = Dall'aggancio all'asse (m):
    .between-bunks = Tra le due ralle del carico (m):
    .max-steer = Angolo massimo di sterzata (°)
    .two-wheel-front-lock = Sterzata massima anteriore con due ruote sterzanti (°)
    .max-rear-steer = Angolo massimo di sterzata posteriore (°)
    .skid-steer-angle = Angolo cinematico equivalente nello sterzo a slittamento (°)
    .articulated-steer-angle = Angolo cinematico dell'asse anteriore con articolazione centrale (°)
    .front-wheel-steer = Sterzata massima delle ruote anteriori sul loro telaio (°)
    .max-articulation = Angolo massimo di articolazione (°)
    .field-label = { $label }:
    .unit-label = Elemento { $unit }: { $label }
    .unit-prefix = Elemento { $unit }:
    .reserved-id = L'id «{ $id }» non è utilizzabile: Windows riserva quel nome a un dispositivo.
    .invalid-id = L'id «{ $id }» non è utilizzabile: usare solo lettere senza accento, cifre, «-» o «_», senza spazi.
    .taken-id = Esiste già un veicolo con l'id «{ $id }» (della libreria o personalizzato).
    .name-missing = Inserire un nome per il veicolo.
    .not-text = «{ $key }» deve essere un testo.
    .measure-not-a-number = La misura «{ $measure }» non è un numero.
    .measures-do-not-fit = Le misure non tornano: { $reason }
    .no-folder = Cartella dei veicoli personalizzati non trovata.
    .not-saved = Il veicolo non è stato salvato: { $error }.
    .own-vehicle-of = Veicolo personalizzato da { $base }
    .copy-unchanged = copia di «{ $id }» senza modifiche alle misure
    .copy-changed = copia di «{ $id }» con misure modificate dall'utente
    .copy-unchanged-of = copia di «{ $id }» (da «{ $origin }») senza modifiche alle misure
    .copy-changed-of = copia di «{ $id }» (da «{ $origin }») con misure modificate dall'utente
    .height-rule = Derivata dal veicolo di base «{ $base }»: è la sua altezza, non modificata in Crea veicolo, anche se la lunghezza o la larghezza dell'elemento sono cambiate.

## Ciò che il motore dice di un veicolo non valido, del suo sterzo posteriore
## e dei file dei veicoli. Ogni $field arriva già nominato: con la sua chiave,
## «sbalzo posteriore (rear_overhang)», in un file; solo con la sua etichetta,
## nella finestra «Crea veicolo». I numeri arrivano scritti.

engine =
    .unit-in-file = elemento { $unit }:
    .not-a-number = non è un numero
    .infinity = infinito
    .minus-infinity = meno infinito
    .missing = manca
    .is = vale { $value }
    .no-units = il veicolo non ha elementi
    .max-steer = { $field }: { $value } fuori dall'intervallo (0°, 80°)
    .max-articulation = { $field }: deve essere un numero finito e non negativo (vale { $value })
    .rear-steering = { $field }: { $error }
    .not-finite = { $field } deve essere un numero finito (vale { $value })
    .not-positive = { $field } deve essere un numero positivo (vale { $value })
    .negative = { $field } deve essere un numero finito e non negativo (vale { $value })
    .height = { $field } deve essere un numero positivo (vale { $value })
    .height-source = l'altezza richiede una fonte e una posizione nella fonte ({ $document } e { $locator })
    .height-rule = un'altezza di riferimento richiede la sua regola ({ $rule })
    .missing-steer-axle = { $field } è obbligatorio
    .steer-axle-at-front = { $position_field } ({ $position }) deve essere uguale a { $front_field } ({ $front })
    .wheelbase = { $field } deve essere un numero positivo (vale { $value })
    .joint = { $field }: lo { $joint_field } deve stare tra i due assi, a più di 0 m e a meno di { $wheelbase } m dietro l'asse anteriore (vale { $value })
    .steer-axle-on-towed = { $field } è ammesso solo sull'elemento 1 o sul rimorchio di un carico
    .guided-axle = { $field } deve trovarsi in corrispondenza della ralla del carico o davanti a essa, e almeno { $least } m davanti all'asse posteriore
    .towed-front = { $front_field } ({ $front }) deve essere { $axle_field } − { $towed_field } ({ $from_hitch })
    .towed-from-hitch = { $field } è obbligatoria e positiva su un elemento trainato ({ $given })
    .hitch = { $field } è obbligatorio e finito se l'elemento traina l'elemento { $next } ({ $given })
    .length = { $sum } = { $total } non coincide con { $length_field } = { $length }
    .body = { $field }: { $error }
    .body-part = il rettangolo { $part } deve stare entro la lunghezza, con l'inizio prima della fine e una larghezza positiva (va da { $from } a { $to } m ed è largo { $width } m)
    .body-gap = nessun rettangolo copre l'elemento a { $at } m dalla sua parte anteriore
    .body-width = il rettangolo più largo misura { $widest } m e deve misurare quanto la { $width_field } ({ $width } m)
    .body-chamfer = ha spigoli vivi: { $chamfer } deve essere 0
    .body-wheels = all'altezza dell'{ $axle } misura { $width } m, meno delle sue ruote ({ $wheels } m)
    .rear-only-needs-rigid = lo sterzo solo posteriore richiede un veicolo rigido con un'unica carrozzeria
    .skid-steer-needs-rigid = lo sterzo a slittamento richiede un veicolo rigido con un'unica carrozzeria
    .articulation-needs-one-body = l'articolazione centrale richiede un veicolo rappresentato con un'unica carrozzeria
    .counter-phase-needs-rigid = la controfase richiede un veicolo rigido con un'unica carrozzeria
    .front-lock-range = { $field } deve essere tra 0° e 80°, estremi esclusi
    .rear-lock-range = { $field } deve essere tra 0° e 90°, estremi esclusi
    .lock-ratio = il rapporto tra le sterzate massime è fuori intervallo
    .articulation-range = { $field } deve essere tra 0° e { $limit }, estremi esclusi
    .manual-needs-towed-unit = il comando manuale del carrello richiede un elemento trainato
    .max-angle-range = { $field } deve essere tra 0° e 90°, estremi esclusi
    .angle-over-limit = l'angolo { $angle } supera il limite di ±{ $limit }
    .articulation-steer-needs-towed-unit = la sterzata dell'asse posteriore comandata dall'articolazione richiede un elemento trainato
    .articulation-steer-range = { $field } deve essere maggiore di 0 e non superare 2
    .reach-needs-trailer = il carico di un timone telescopico deve trovarsi tra l'elemento trainante e il suo rimorchio
    .reach-range = { $field } deve essere maggiore di 0 e lasciare almeno { $reach } m di timone fino all'asse guidato
    .reach-bunk = { $hitch } del carico deve essere 0 e, se il suo rimorchio non ha { $axle }, anche { $towed } del rimorchio
    .reach-trailer-steering = non ammesso sul rimorchio di un carico
    .no-counter-phase = Questo elemento non ha sterzo posteriore in controfase.
    .no-manual = Questo elemento non ha comando manuale dell'asse posteriore.
    .at-line = riga { $line }: { $what }
    .prefixed = { $subject }: { $detail }
    .missing-field = manca il campo «{ $field }»
    .duplicate-key = il campo «{ $field }» è ripetuto
    .not-a-number-value = un valore non è del tipo previsto: deve essere un numero
    .wrong-type = un valore non è del tipo previsto
    .unknown-value = il valore «{ $value }» non è riconosciuto
    .malformed = il file non è un TOML valido
    .folder-unreadable = non è stato possibile leggere la cartella ({ $why })
    .file-unreadable = non è stato possibile leggere il file ({ $why })
    .io-not-found = non esiste
    .io-permission-denied = accesso negato
    .io-already-exists = esiste già un file con quel nome
    .io-not-a-directory = una parte del percorso è un file, non una cartella
    .io-is-a-directory = è una cartella, non un file
    .io-storage-full = il disco è pieno
    .io-read-only = il disco è di sola lettura
    .io-not-utf8 = non è testo UTF-8
    .io-code = errore di sistema { $code }
    .io-other = errore di sistema
    .reserved-id = id «{ $id }»: Windows riserva quel nome a un dispositivo
    .invalid-id = id «{ $id }»: usare solo lettere senza accento, cifre, «-» o «_»
    .file-exists = il file { $path } esiste già
    .folder-not-created = non è stato possibile creare la cartella { $path }: { $why }
    .file-not-written = non è stato possibile scrivere { $path }: { $why }

## I campi di un veicolo, come li nomina un messaggio

field =
    .height-metres = altezza totale
    .height-document = fonte dell'altezza
    .height-locator = posizione dell'altezza nella fonte
    .height-derived = regola dell'altezza
    .length-sum = sbalzo anteriore + passo + sbalzo posteriore
    .wheelbase = passo
    .steer-axle-position = posizione dell'asse anteriore
    .rear-axle-position = posizione dell'asse posteriore
    .steer-axle-tyre = pneumatico dell'asse anteriore
    .rear-axle-tyre = pneumatico dell'asse posteriore
    .steer-axle-track = carreggiata dell'asse anteriore
    .rear-axle-track = carreggiata dell'asse posteriore
    .tyre-width = larghezza dello pneumatico
    .track = carreggiata dell'asse
    .position = posizione
    .hitch = aggancio dietro l'asse posteriore
    .towed = distanza dall'aggancio all'asse
    .front-overhang = sbalzo anteriore
    .rear-overhang = sbalzo posteriore
    .corner-chamfer = smusso degli spigoli
    .max-articulation = angolo massimo di articolazione
    .max-steer = angolo massimo di sterzata
    .rear-steering = sterzo posteriore
    .front-lock = sterzata massima anteriore in controfase
    .rear-lock = sterzata massima posteriore in controfase
    .max-angle = sterzata massima del carrello sterzante
    .joint = snodo dell'articolazione
    .articulation-ratio = rapporto tra sterzata e articolazione
    .reach-hitch = aggancio del timone
    .steer-axle = asse anteriore
    .rear-axle = asse posteriore
    .length = lunghezza totale
    .width = larghezza della carrozzeria
    .body = pianta a rettangoli
