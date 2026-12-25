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
  Analisi delle traiettorie di svolta dei veicoli per Open CAD Studio.
</p>

<p align="center">
  <img src="img/calle-3d.png" alt="Un incrocio disegnato in 3D in Open CAD Studio: un autobus autosnodato svolta a sinistra da un viale con spartitraffico alberato, e la sua fascia d'ingombro è in rosso sulla carreggiata." width="100%">
</p>

## Panoramica

Steerline è un plugin nativo per [Open CAD Studio](https://www.opencadstudio.com) (OCS) che mostra come si muove un veicolo in un disegno. Si guida un autobus, un autocarro o una macchina operatrice sulla planimetria con pochi clic, e Steerline disegna la fascia d'ingombro della carrozzeria, le tracce delle ruote e la sagoma del veicolo, calcolate dalle sue dimensioni reali. È pensato per i progettisti che devono verificare se autobus, veicoli pesanti e macchine operatrici passano in strade, intersezioni, rampe e piazzali.

## Punti di forza

- **Più di 400 veicoli**: veicoli di progetto delle norme di oltre 40 paesi e regioni, e autovetture, autobus, autocarri, motocicli e macchine operatrici con i dati del costruttore, più i propri **veicoli personalizzati**.
- **Ogni misura ha la sua fonte**: ogni valore indica il documento da cui proviene.
- **Rimorchi e veicoli articolati**: autoarticolati, doppi semirimorchi e autosnodati, con le posizioni oltre il limite di articolazione disegnate in rosso.
- **Sterzo posteriore e articolazione**: ruote posteriori sterzanti in controfase, sterzo sul solo asse posteriore (carrelli elevatori, reach stacker), pale e dumper ad articolazione centrale, motolivellatrici che sterzano le ruote anteriori e articolano il telaio, e sterzo a slittamento.
- **Modalità di guida**: libera, ad arco di raggio fisso e rettilinea, in marcia avanti o in retromarcia, più svolte tipo e svolte agli incroci.
- **Simulazione e profilo di velocità**: si simula una traiettoria a una data velocità, con un tempo del volante da battuta a battuta, una pendenza trasversale e un'aderenza trasversale, e si disegna la velocità operativa lungo la traiettoria. L'aderenza trasversale viene dalla tabella della norma scelta per il disegno.
- **Pianta, vista laterale e 3D**: una scheda tecnica del veicolo con la sua pianta, la vista laterale e le quote, e modelli 3D lungo la traiettoria.
- **Unità per disegno**: quelle del disegno, o scelte per esso tra le unità che offre OCS (millimetri, centimetri, metri, chilometri, pollici, piedi, miglia e iarde).

<p align="center">
  <img src="img/curva-3d.png" alt="Un'ampia curva stradale con barriera metallica e muro di gabbioni, disegnata in 3D: un autocarro per tronchi con rimorchio percorre la curva, e la sua fascia d'ingombro, in rosso, resta nella sua corsia." width="100%">
</p>

## Paesi e norme

| Paese o regione | Norma | Veicoli di progetto | Tabella dell'aderenza trasversale |
|---|---|---:|---|
| USA | AASHTO | 19 | AASHTO |
| USA (California) | HDM | 5 | HDM 2023 |
| Canada (Columbia Britannica) | BC MoTI | 7 | BC MoTI 2019 |
| Canada (Alberta) | HGDG | 15 | BC MoTI 2019 |
| Canada (Ontario) | MTO | 5 | — |
| Messico | SCT | 5 | NOM-004-SEDATU-2023, SCT 2018 |
| Honduras | SOPTRAVI | 4 | SOPTRAVI 1996 |
| Cile | REDEVU | 8 | MOP |
| Perù | DG-2018 | 9 | DG-2018 |
| Paraguay | AASHTO | 15 | MOPC 2019 |
| Brasile | DNIT | 9 | DNER 1999 |
| Spagna | Norma 3.1-IC | 7 | Norma 3.1-IC |
| Francia | — | — | Sétra 2006 |
| Italia | — | — | DM 2001 |
| Irlanda | DN-GEO-03060 | 6 | — |
| Paesi Bassi | CROW ¹ | 17 | — |
| Danimarca | Vejregler | 13 | Vejregler 2023 |
| Svezia | VGU | 18 | VGU 2024 |
| Norvegia | N100 | 6 | N-V120 |
| Islanda | Veghönnunarreglur | 9 | — |
| Finlandia | Väylävirasto | 6 | LO 30/2013 |
| Lettonia | LVC | 11 | — |
| Lituania | R 36-01 | 11 | — |
| Polonia | WR-D-31-1 | 9 | WR-D-24-2 |
| Cechia | Metodika 2015 | 4 | — |
| Slovacchia | SSC | 8 | — |
| Croazia | HC | 3 | — |
| Ucraina | ГБН В.2.3-37641918-555 (HBN V.2.3-555) | 6 | — |
| Israele | הנחיות לתכנון רחובות בערים (Hanchayot) | 9 | Hanchayot 2020 |
| Armenia | ՀՀՇՆ 32-01 (HHShN 32-01) | 5 | HHShN 32-01 |
| Cina | JTG D20 | 3 | CJJ 37-2012 |
| Hong Kong | TPDM | 11 | — |
| Taiwan | 公路路線設計規範 (MOTC) | 6 | MOTC 2026 |
| Giappone | 道路構造令 (Kozorei) | 4 | Kozorei |
| Corea | 도로구조규칙 (Gujo Gyuchik) | 4 | Gujo Gyuchik |
| Laos | RDM | 4 | AASHTO |
| Indonesia | PDGJ | 16 | PDGJ 2021 |
| Australia | Austroads | 12 | Austroads 2026, MRWA 2026 (Australia Occidentale) |
| Nuova Zelanda | RTS 18 | 4 | — |
| Sierra Leone | SLRA | 3 | — |
| Liberia | MPW | 2 | — |
| Ghana | RDG | 7 | RDG 2023 |
| Nigeria | FMW | 4 | AASHTO |
| Sud Sudan | MRB | 4 | MRB 2013 (strade non pavimentate) |
| Etiopia | ERA | 4 | ERA 2013 |
| Uganda | URDM | 6 | — |
| Kenya | RDM 1.3 | 9 | RDM 1.3 |
| Tanzania | RGDM | 5 | RGDM 2011 |
| Malawi | LVRM | 3 | LVRM 2020 |
| Zambia | RDA | 5 | RDA 2019 |
| Mozambico | ANE | 4 | ANE 2019 |
| Sudafrica | Red Book 2000 | 5 | Red Book 2000 |

¹ Misure tratte dalla richiesta di un utente. Per ora cinque dei 17 veicoli sono verificati con i dati del CROW.

Altri 87 veicoli hanno i dati del costruttore: autovetture, furgoni, autobus, autocarri, motocicli, veicoli di emergenza e macchine operatrici.

## Come funziona

1. Scegliere un veicolo con **Libreria**, nella scheda **Steerline** della barra multifunzione.
2. Indicare il percorso sulla planimetria con dei clic: il punto iniziale, la direzione e poi ogni punto successivo. In modalità libera, il veicolo può fermarsi a ogni clic e sterzare le ruote, poi procede con il volante fermo fino al clic successivo; un percorso trascinato con il cursore viene seguito così come è tracciato. Ctrl+Z annulla l'ultimo clic, e il pulsante **Retromarcia** alterna marcia avanti e retromarcia.
3. Steerline disegna la fascia d'ingombro, le tracce delle ruote e le sagome del veicolo come normali entità di OCS, su layer propri.
4. Modificare i punti, simulare la traiettoria a una data velocità o vederla in 3D. La traiettoria è salvata nel disegno.

La guida d'uso completa è in [docs/guide.md](../guide.md) (inglese) e in [docs/guia.md](../guia.md) (spagnolo).

## Installazione

Steerline richiede **OCS 2026.52** (API dei plugin 81) su Windows, Linux o macOS, su x86_64 o ARM. Ogni modifica viene provata su Windows, Linux e macOS. Ogni versione compila una libreria per ciascun sistema e architettura, e la prova prima di pubblicarla. In OCS stesso è stato usato su Windows x86_64 e su Linux; macOS non è stato ancora provato.

1. In OCS, aprire il gestore dei plugin: **Plugin** nella pagina iniziale, o il comando `PLUGINS`.
2. In **Aggiungi da GitHub**, incollare `https://github.com/jespinolao/steerline` e scegliere **Aggiungi archivio**.
3. Scegliere **Installa** per Steerline.
4. Riavviare OCS. Steerline compare in una propria scheda della barra multifunzione.

## Lingue

Steerline è disponibile in **undici lingue** e usa quella scelta in OCS: spagnolo, inglese, francese, tedesco, italiano, cinese semplificato, giapponese, coreano, portoghese brasiliano, polacco o finlandese. Con qualsiasi portoghese mostra quello brasiliano; con qualsiasi altra lingua, l'inglese.

In cinese, giapponese e coreano, i testi che Steerline disegna sono in inglese, perché i font del disegno potrebbero non averne i caratteri. La guida d'uso è in inglese, [docs/guide.md](../guide.md), e in spagnolo, [docs/guia.md](../guia.md).

## Contribuire

Fonti, correzioni, nuovi veicoli e modelli 3D sono benvenuti, ogni misura con la sua fonte pubblicata. La guida per contribuire è in inglese: [CONTRIBUTING.md](../../CONTRIBUTING.md).

## Sostenere il progetto

Se Steerline è utile nel proprio lavoro, se ne può sostenere lo sviluppo su [GitHub Sponsors](https://github.com/sponsors/jespinolao).

## Licenza

GPL-3.0-only, come `ocs_plugin_api`. Vedere [`LICENSE`](../../LICENSE).

I nomi dei veicoli e dei costruttori, e i colori dei modelli 3D, appartengono ai rispettivi proprietari; Steerline non è affiliato a loro né da loro approvato.
