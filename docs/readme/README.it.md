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
  <picture>
    <source media="(prefers-reduced-motion: reduce)" srcset="img/barrido-2d.png">
    <img src="img/barrido-2d.gif" alt="Un autobus urbano di 12 m svolta a sinistra a un incrocio a T su una planimetria stradale. Steerline disegna la sua fascia d'ingombro, le tracce delle ruote e la sua sagoma alla partenza e a ogni clic." width="100%">
  </picture>
</p>

## Panoramica

Steerline è un plugin nativo per [Open CAD Studio](https://www.opencadstudio.com) (OCS) che mostra come si muove un veicolo in un disegno. Si guida un autobus, un autocarro o una macchina operatrice sulla planimetria con pochi clic, e Steerline disegna la fascia d'ingombro della carrozzeria, le tracce delle ruote e la sagoma del veicolo, calcolate dalle sue dimensioni reali. È pensato per i progettisti che devono verificare se autobus, veicoli pesanti e macchine operatrici passano in strade, intersezioni, rampe e piazzali.

## Punti di forza

- **Più di 250 veicoli**: veicoli di progetto delle norme pubblicate (AASHTO, REDEVU, DG-2018, la Norma 3.1-IC spagnola, il 道路構造令 giapponese (Kozorei), il 도로구조규칙 coreano (Gujo Gyuchik), la JTG D20 cinese, il manuale di progettazione stradale della SCT messicana, il manuale degli attraversamenti urbani del DNIT brasiliano, la guida ai veicoli di progetto dell'Austroads australiano, le traiettorie di svolta della RTS 18 neozelandese, la VGU svedese, la guida alle intersezioni di Väylävirasto, in Finlandia, la WR-D-31-1 polacca, la N100 norvegese, la 公路路線設計規範 di Taiwan (MOTC), le Vejregler danesi, il supplemento della Columbia Britannica alla guida canadese della TAC (BC MoTI), il TPDM di Hong Kong e l'RDM 1.3 del Kenya) e veicoli di serie, autobus, autocarri e macchine operatrici con i dati del costruttore, più i propri **veicoli personalizzati**.
- **Ogni misura ha la sua fonte**: ogni valore indica il documento da cui proviene.
- **Rimorchi e veicoli articolati**: autoarticolati, doppi semirimorchi e autosnodati, con le posizioni oltre il limite di articolazione disegnate in rosso.
- **Sterzo posteriore e articolazione**: ruote posteriori sterzanti in controfase, sterzo sul solo asse posteriore (carrelli elevatori, reach stacker), pale e dumper ad articolazione centrale, motolivellatrici che sterzano le ruote anteriori e articolano il telaio, e sterzo a slittamento.
- **Modalità di guida**: libera, ad arco di raggio fisso e rettilinea, in marcia avanti o in retromarcia, più svolte tipo e svolte agli incroci.
- **Simulazione e profilo di velocità**: si simula una traiettoria a una data velocità, con un tempo del volante da battuta a battuta, una pendenza trasversale e un'aderenza trasversale, e si disegna la velocità operativa lungo la traiettoria. L'aderenza trasversale viene da una tabella scelta per ogni disegno, basata sul Manual de Carreteras del MOP (Cile), su A Policy on Geometric Design of Highways and Streets dell'AASHTO, 2018 (USA), sulla Norma 3.1-IC (Spagna), sul DM 5 novembre 2001 (Italia), sui commenti al 道路構造令 (Kozorei, Giappone) e al 도로구조규칙 (Gujo Gyuchik, Corea), sulla CJJ 37-2012 (Cina), sulla NOM-004-SEDATU-2023 e sul Manual de Proyecto Geométrico de Carreteras della SCT, 2018 (Messico), sul Manual de Carreteras: Diseño Geométrico DG-2018 del MTC (Perù), sul Manual de projeto geométrico de rodovias rurais del DNER, 1999 (Brasile), sul Main Roads Supplement to the Austroads Guide to Road Design – Part 3: Geometric Design, 2026 (Australia Occidentale), sulla Guide to Road Design Part 3: Geometric Design di Austroads, 2026 (Australia), sulla VGU di Trafikverket, 2024 (Svezia), su Tien suuntauksen suunnittelu di Liikennevirasto, 2013 (Finlandia), sulle linee guida per le strade urbane WR-D-24-2, 2026 (Polonia), su Premisser for geometrisk utforming av veger (N-V120) di Statens vegvesen, 2022 (Norvegia), sulla 公路路線設計規範 del MOTC, 2026 (Taiwan), sulle Vejregler di Vejdirektoratet, 2023 (Danimarca), sul BC Supplement to TAC Geometric Design Guide, 2019 (Columbia Britannica, Canada), sul Road Design Manual RDM 1.3, 2025 (Kenya) o, ricavata dai suoi raggi minimi, sul Sétra 2006 (Francia).
- **Pianta, vista laterale e 3D**: una scheda tecnica del veicolo con la sua pianta, la vista laterale e le quote, e modelli 3D lungo la traiettoria.
- **Unità per disegno**: quelle del disegno, o scelte per esso tra le unità che offre OCS (millimetri, centimetri, metri, chilometri, pollici, piedi, miglia e iarde).

<p align="center">
  <picture>
    <source media="(prefers-reduced-motion: reduce)" srcset="img/barrido-3d.png">
    <img src="img/barrido-3d.gif" alt="La stessa svolta in 3D: il modello dell'autobus percorre la strada e lascia la sua fascia d'ingombro sulla carreggiata e, all'interno della curva, sul marciapiede." width="100%">
  </picture>
</p>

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

Steerline parla la lingua scelta in OCS: spagnolo, inglese, francese, tedesco, italiano, cinese semplificato, giapponese, coreano, portoghese brasiliano, polacco o finlandese. Con qualsiasi portoghese, compreso quello europeo, mostra il portoghese brasiliano; con qualsiasi altra lingua, compreso il cinese tradizionale, mostra l'inglese. In cinese, giapponese e coreano, i testi che Steerline disegna (la scheda tecnica del veicolo, il profilo di velocità e le etichette delle svolte tipo) sono in inglese, perché i font del disegno potrebbero non averne i caratteri; i nomi che si danno ai propri veicoli si disegnano come sono stati scritti. Steerline recepisce un cambio di lingua senza riavviare OCS: da OCS 2026.49 (PR #3852 di OCS), OCS riavvia i suoi plugin con la nuova lingua. La guida d'uso è in inglese, [docs/guide.md](../guide.md), e in spagnolo, [docs/guia.md](../guia.md).

## Contribuire

Fonti, correzioni, nuovi veicoli e modelli 3D sono benvenuti, ogni misura con la sua fonte pubblicata. La guida per contribuire è in inglese: [CONTRIBUTING.md](../../CONTRIBUTING.md).

## Sostenere il progetto

Se Steerline è utile nel proprio lavoro, se ne può sostenere lo sviluppo su [GitHub Sponsors](https://github.com/sponsors/jespinolao).

## Licenza

GPL-3.0-only, come `ocs_plugin_api`. Vedere [`LICENSE`](../../LICENSE).

I nomi dei veicoli e dei costruttori, e i colori dei modelli 3D, appartengono ai rispettivi proprietari; Steerline non è affiliato a loro né da loro approvato.
