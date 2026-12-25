# Steerline em português do Brasil, traduzido do catálogo espanhol (es-ES),
# que é o original. Um idioma que o Steerline não tem mostra o inglês, como
# o Open CAD Studio.
#
# As chaves (à esquerda do “=”) não se traduzem, nem os nomes de comando
# (STLN …), de camada (STEERLINE-…) ou de registro. Cada { $valor } mantém
# o mesmo nome. Os números chegam já escritos, com a vírgula decimal.
#
# Terminologia: a da Resolução CONTRAN nº 882/2021 e a dos manuais do DNIT
# e do DNER (desenho de arraste e varredura, veículo de projeto, distância
# entre eixos, balanço dianteiro e traseiro, raio de giro, superelevação,
# atrito transversal, caminhão-trator, semirreboque, reboque e engate); onde
# não têm termo, a dos DERs estaduais (trajetória de giro, gabarito de giro),
# a de uma especificação federal de ônibus (esterçamento máximo) e a das
# fichas dos fabricantes (bitola).
# “Varredura” sozinha é o comando SWEEP do OCS: aqui vai sempre em “arraste
# e varredura”. “Arquivo”, não “ficheiro”, como no OCS.

## O plugin

plugin =
    .description = Trajetórias de giro de veículos: desenho de arraste e varredura de ônibus e caminhões sobre a planta.

## Textos comuns

common =
    .ok = OK
    .close = Fechar
    .cancel = Cancelar
    .point-not-valid = O ponto não é válido.
    .pick-an-entity = Selecione uma entidade de uma trajetória.
    .pick-the-path = Selecione a trajetória:

## A faixa de opções: grupos e botões. Uma quebra de linha divide o rótulo
## em dois.

ribbon =
    .vehicle = Veículo
    .library = Biblioteca
    .create-vehicle =
        Criar
        veículo
    .path = Trajetória
    .drive = Conduzir
    .follow =
        Seguir
        linha
    .continue = Continuar
    .continue-as-new = Continuar como nova
    .copy-and-continue = Copiar e continuar
    .corner = Esquina
    .free = Livre
    .straight = Reto
    .arc = Arco
    .reverse = Marcha à ré
    .edit = Editar
    .remove-segment = Remover trecho
    .change-vehicle =
        Trocar
        veículo
    .uncouple = Desengatar
    .couple = Engatar
    .sheet = Ficha
    .simulate = Simular
    .profile = Perfil
    .clearance = Colisões
    .view-3d = Vista 3D
    .delete = Excluir
    .settings = Configurações
    .commands = Comandos

## A linha de comando

commands =
    .extra-word = Palavra a mais: “{ $word }”.
    .unknown = Comando desconhecido: { $command }.
    .action = Ação <DRIVE>:
    .vehicle-id = Id do veículo <nenhum>:

## A caixa de diálogo “Comandos do Steerline” (STLN COMMANDS): o que cada
## comando faz, em uma linha. O comando é posto pelo plugin, sem tradução.

help =
    .ask = Pede a ação; com Enter, conduz.
    .drive = Conduz o veículo atual pela planta.
    .follow = Conduz o veículo atual ao longo de uma linha já desenhada.
    .continue = Continua uma trajetória de onde ela terminou.
    .continue-new = Trajetória nova a partir do fim de outra, que não muda.
    .copy = Duplica uma trajetória e continua a cópia.
    .edit = Modifica os cliques de uma trajetória.
    .remove-segment = Remove o último trecho de uma trajetória desenhada.
    .change-vehicle = Refaz uma trajetória com esse veículo ou com um da biblioteca.
    .uncouple = Deixa o reboque em um ponto e segue só com a unidade tratora.
    .couple = Volta a engatar o reboque de uma trajetória desengatada.
    .free = Modo padrão: o veículo segue o cursor.
    .straight = Ao conduzir, cada ponto segue a direção atual.
    .arc = Arco de raio fixo; o ponto fixa o seu ângulo.
    .reverse = Ao conduzir, alterna entre marcha à ré e marcha para a frente.
    .steering = Ajuste avançado: raio de giro do Livre e do Arco.
    .sheet = Ficha do veículo junto à trajetória.
    .simulate = Simula uma trajetória com velocidade e a desenha por cima.
    .profile = Velocidade de operação ao longo de uma trajetória.
    .clearance = Marca onde a trajetória toca meios-fios ou obstáculos.
    .view-3d = Mostra ou oculta os veículos 3D sobre a trajetória.
    .template = Giro padrão do veículo, com seus raios rotulados.
    .corner = Giro de qualquer ângulo com entrada, saída e rótulos.
    .style = Cor, tipo de linha, espessura de linha e preenchimento das trajetórias.
    .delete = Exclui uma trajetória desenhada.
    .library = Lista os veículos ou define o atual.
    .custom = Define um veículo personalizado a partir desse veículo ou do atual.
    .settings = Unidades do desenho, norma do atrito transversal e estilo das trajetórias.
    .commands = Lista estes comandos.

commands-dialog =
    .title = Comandos do Steerline
    .prompt = Feche a caixa de diálogo “Comandos do Steerline”:

## O veículo atual e a condução em andamento

steerline =
    .no-drive = Não há uma condução em andamento.
    .other-drawing = A condução era de outro desenho.
    .not-found-with-rejected = { $error } Veículos personalizados rejeitados: { $reasons }
    .no-such-vehicle = Não há um veículo com id “{ $id }”.
    .rejected = Veículo personalizado rejeitado: { $reason }
    .current-vehicle-missing = O veículo atual “{ $id }” não foi encontrado.

## STLN FINISH

mailbox =
    .nothing = Não há nada do Steerline para terminar.
    .superseded = Nada foi desenhado: outro comando começou antes.
    .other-drawing = Nada foi desenhado: a trajetória era de outro desenho.

## O que se lembra entre sessões

remember =
    .not-saved = Não foi possível salvar o veículo atual em { $path }.

## Unidades do desenho: os nomes do OCS (seu catálogo pt-BR)

units =
    .from-drawing = Conforme o desenho
    .millimeters = Milímetros
    .centimeters = Centímetros
    .meters = Metros
    .kilometers = Quilômetros
    .inches = Polegadas
    .feet = Pés
    .miles = Milhas
    .yards = Jardas

## Por que um registro salvo não pode ser lido (configurações ou estilo)

record =
    .unknown-format = tem um formato desconhecido
    .cut-or-invalid = seu texto está cortado ou não é válido
    .newer = foi salvo por uma versão mais nova do Steerline (formato { $version }; esta versão lê até o { $known })
    .missing-data = falta um dado ou um dado não tem o formato esperado
    .no-version = não indica sua versão

## De onde vem a altura de uma unidade

height =
    .published = fabricante
    .design = norma
    .reference = referência
    .declared = declarada
    .no-source = sem fonte

## STLN SETTINGS e STLN STYLE: a caixa de diálogo, com suas três
## seções

settings =
    .title = Configurações do Steerline
    .units = Unidades
    .drawing-units = Unidades do desenho:
    .standard = Norma
    .side-friction-table = Tabela de atrito transversal:
    .style = Estilo
    .prompt = Preencha a caixa de diálogo “Configurações do Steerline”:

## A norma do atrito transversal: seu nome na lista de Configurações, seu
## nome curto na nota das caixas de diálogo, na ficha e no perfil, e o erro
## de uma tabela salva por uma versão mais nova. Os nomes das normas não se
## traduzem.

standard =
    .mop = MOP (Chile)
    .aashto = AASHTO (EUA)
    .es-3-1-ic = Norma 3.1-IC (Espanha)
    .fr-setra-2006 = Sétra 2006, confort (França)
    .it-dm-2001-extraurbane = DM 2001 extraurbane (Itália)
    .it-dm-2001-urbane = DM 2001 urbane (Itália)
    .jp-kozorei = Kozorei (Japão)
    .kr-gujo = Gujo Gyuchik (Coreia)
    .cn-cjj-37 = CJJ 37-2012 (China)
    .mx-nom-004 = NOM-004-SEDATU-2023 (México)
    .mx-sct-2018 = SCT 2018, intersecciones (México)
    .pe-dg-2018 = DG-2018 (Peru)
    .br-dner-1999 = DNER 1999 (Brasil)
    .au-mrwa-2026 = MRWA 2026 (Austrália Ocidental)
    .au-austroads-2026 = Austroads 2026 (Austrália)
    .se-vgu-2024 = VGU 2024 (Suécia)
    .fi-lo-30 = LO 30/2013 (Finlândia)
    .pl-wr-d-24 = WR-D-24-2 (Polônia)
    .no-v120 = N-V120 (Noruega)
    .tw-motc-2026 = MOTC 2026 (Taiwan)
    .dk-vejregler-2023 = Vejregler 2023 (Dinamarca)
    .ca-bc-moti-2019 = BC MoTI 2019 (Canadá)
    .ke-rdm-2025 = RDM 1.3 (Quênia)
    .py-mopc-2019 = MOPC 2019 (Paraguai)
    .id-pdgj-2021 = PDGJ 2021 (Indonésia)
    .il-hanchayot-2020 = Hanchayot 2020 (Israel)
    .za-red-book-2000 = Red Book 2000 (África do Sul)
    .gh-rdg-2023 = RDG 2023 (Gana)
    .hn-soptravi-1996 = SOPTRAVI 1996 (Honduras)
    .am-hhshn-2022 = HHShN 32-01 (Armênia)
    .mz-ane-2019 = ANE 2019 (Moçambique)
    .us-ca-hdm-2023 = HDM 2023 (Califórnia)
    .tz-rgdm-2011 = RGDM 2011 (Tanzânia)
    .zm-rda-2019 = RDA 2019 (Zâmbia)
    .mw-lvrm-2020 = LVRM 2020 (Malaui)
    .et-era-2013 = ERA 2013 (Etiópia)
    .ss-mrb-2013 = MRB 2013 estradas não pavimentadas (Sudão do Sul)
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
    .ss-mrb-2013-short = MRB 2013 estradas não pavimentadas
    .newer = A tabela de atrito transversal do desenho foi salva por uma versão mais nova do Steerline.

## STLN LIBRARY: a caixa de diálogo da biblioteca de veículos

library =
    .title = Biblioteca de veículos — Selecionar o veículo atual
    .change-title = Biblioteca de veículos — Trocar veículo
    .select = Selecionar veículo
    .prompt = Selecione um veículo na caixa de diálogo:
    .no-vehicles = Não há veículos disponíveis.
    .category = Categoria / Norma
    .vehicle = Veículo
    .view = Vista
    .view-side = Lateral
    .view-plan = Planta
    .view-3d = 3D
    .dimensions = Dimensões
    .turning-and-configuration = Giro e configuração
    .overall-length = Comprimento total
    .width = Largura
    .max-width = Largura máxima
    .wheelbase = Distância entre eixos
    .wheelbase-unit-1 = Entre-eixos · unidade 1
    .front-overhang = Balanço dianteiro
    .front-overhang-unit-1 = Balanço diant. · unidade 1
    .rear-overhang = Balanço traseiro
    .rear-overhang-unit-1 = Balanço tras. · unidade 1
    .overall-height = Altura total
    .height-of-unit = Altura · unidade { $unit }
    .no-data = Sem dados
    .min-front-axle-radius = Raio mín. do eixo dianteiro
    .outer-tyre-radius = Raio até a borda do pneu dianteiro externo
    .max-steer = Esterçamento máximo
    .steering = Direção
    .rear-only = Somente eixo traseiro
    .skid-steer = Deslizamento diferencial
    .articulated = Articulação central
    .front-steer-articulated = Rodas dianteiras e articulação
    .outer-front-wheel-radius = Raio até o centro da roda dianteira externa
    .rear-lock = Esterçamento traseiro máximo
    .max-articulation = Articulação máxima
    .variant = Variante
    .market = Mercado

## Biblioteca: as categorias da lista

category =
    .all = Todas as categorias
    .redevu = Chile — REDEVU
    .red-urban = Chile — Ônibus urbanos RED
    .aashto = AASHTO
    .dg2018 = DG-2018
    .es-3-1-ic = Espanha — 3.1-IC
    .jp-kozorei = Japão — Kozorei
    .kr-gujo = Coreia — Gujo Gyuchik
    .cn-jtg-d20 = China — JTG D20
    .mx-sct = México — SCT
    .br-dnit = Brasil — DNIT
    .au-austroads = Austrália — Austroads
    .nz-rts18 = Nova Zelândia — RTS 18
    .se-vgu = Suécia — VGU
    .fi-vayla = Finlândia — Väylävirasto
    .pl-wrd31 = Polônia — WR-D-31-1
    .no-n100 = Noruega — N100
    .tw-motc = Taiwan — MOTC
    .dk-vejregler = Dinamarca — Vejregler
    .ca-bc-moti = Canadá (Colúmbia Britânica) — BC MoTI
    .hk-tpdm = Hong Kong — TPDM
    .ke-rdm = Quênia — RDM 1.3
    .nl-crow = Países Baixos — CROW
    .ss-mrb = Sudão do Sul — MRB
    .lr-mpw = Libéria — MPW
    .sl-slra = Serra Leoa — SLRA
    .ug-urdm = Uganda — URDM
    .et-era = Etiópia — ERA
    .lt-r3601 = Lituânia — R 36-01
    .la-rdm = Laos — RDM
    .mw-lvrm = Malaui — LVRM
    .ng-fmw = Nigéria — FMW
    .zm-rda = Zâmbia — RDA
    .tz-rgdm = Tanzânia — RGDM
    .ca-on-mto = Canadá (Ontário) — MTO
    .ca-ab-hgdg = Canadá (Alberta) — HGDG
    .us-ca-hdm = EUA (Califórnia) — HDM
    .ua-hbn = Ucrânia — HBN V.2.3-555
    .mz-ane = Moçambique — ANE
    .am-hhshn = Armênia — HHShN 32-01
    .hr-hc = Croácia — HC
    .hn-soptravi = Honduras — SOPTRAVI
    .gh-rdg = Gana — RDG
    .is-vhr = Islândia — Veghönnunarreglur
    .sk-ssc = Eslováquia — SSC
    .cz-metodika = Tchéquia — Metodika 2015
    .za-redbook = África do Sul — Red Book 2000
    .il-hanchayot = Israel — Hanchayot
    .lv-lvc = Letônia — LVC
    .ie-dngeo = Irlanda — DN-GEO-03060
    .id-pdgj = Indonésia — PDGJ
    .car = Comercial — Automóvel / Sedã
    .suv = Comercial — SUV
    .pickup = Comercial — Picape
    .van = Comercial — Furgão
    .truck = Comercial — Caminhão
    .tractor = Comercial — Caminhão-trator
    .bus = Comercial — Ônibus
    .motorcycle = Comercial — Motocicleta
    .cycles = Comercial — Ciclos
    .commercial = Comercial
    .emergency = Especial — Emergência
    .fire = Especial — Bombeiros
    .port = Especial — Portuário
    .heavy-haulage = Especial — Transporte pesado
    .mining = Especial — Mineração
    .mobile-crane = Especial — Guindaste móvel
    .construction = Especial — Máquinas de construção
    .custom = Personalizados

## Os nomes dos veículos: um atributo de `vehicle` por id de veículo (o
## espanhol lê o nome de cada arquivo de veículo). Um veículo sem seus
## reboques leva esta marca.

names =
    .uncoupled = { $name } (sem reboque)

## Os veículos incluídos, por id. Os nomes das normas e dos fabricantes
## ficam; a variante entre parênteses se traduz, e o mercado nela deve ser o
## de `market`, que a biblioteca mostra à parte. Os decimais levam vírgula.

vehicle =
    .aashto-a-bus = Ônibus articulado A-BUS 18,29 m (AASHTO)
    .aashto-bus-12 = Ônibus rodoviário BUS-12 12,36 m (AASHTO)
    .aashto-bus-14 = Ônibus rodoviário BUS-14 13,86 m (AASHTO)
    .aashto-city-bus = Ônibus urbano CITY-BUS 12,19 m (AASHTO)
    .aashto-mh = Motor-casa MH 9,15 m (AASHTO)
    .aashto-mh-b = Motor-casa com reboque de barco MH/B 16,16 m (AASHTO)
    .aashto-p = Automóvel P 5,79 m (AASHTO)
    .aashto-p-b = Automóvel com reboque de barco P/B 12,80 m (AASHTO)
    .aashto-p-t = Automóvel com trailer P/T 14,84 m (AASHTO)
    .aashto-s-bus-11 = Ônibus escolar S-BUS-11 10,91 m (AASHTO)
    .aashto-s-bus-12 = Ônibus escolar S-BUS-12 12,19 m (AASHTO)
    .aashto-su-12 = Caminhão de 3 eixos SU-12 12,04 m (AASHTO)
    .aashto-su-9 = Caminhão de 2 eixos SU-9 9,14 m (AASHTO)
    .aashto-wb-12 = Caminhão-trator com semirreboque WB-12 13,87 m (AASHTO)
    .aashto-wb-19 = Caminhão-trator com semirreboque WB-19 21,03 m (AASHTO)
    .aashto-wb-20 = Caminhão-trator com semirreboque WB-20 22,40 m (AASHTO)
    .aashto-wb-20d = Semirreboque duplo WB-20D 22,04 m (AASHTO)
    .aashto-wb-28d = Semirreboque duplo Rocky Mountain WB-28D 29,67 m (AASHTO)
    .aashto-wb-33d = Semirreboque duplo Turnpike WB-33D 34,75 m (AASHTO)
    .am-hhshn-automovil = Automóvel 4,90 m (HHShN 32-01)
    .am-hhshn-bus = Ônibus de 3 eixos 15,00 m (HHShN 32-01)
    .am-hhshn-camion = Caminhão 12,00 m (HHShN 32-01)
    .am-hhshn-camion-remolque = Caminhão com reboque 19,80 m (HHShN 32-01)
    .am-hhshn-semirremolque = Caminhão-trator com semirreboque 16,50 m (HHShN 32-01)
    .au-austroads-automovil = Automóvel 5,20 m (Austroads)
    .au-austroads-automovil-remolque = Automóvel com reboque 17,60 m (Austroads)
    .au-austroads-bitren-25 = Bitrem 25,00 m (Austroads)
    .au-austroads-bitren-26 = Bitrem 26,00 m (Austroads)
    .au-austroads-bus-articulado = Ônibus articulado 19,00 m (Austroads)
    .au-austroads-bus-rigido-largo = Ônibus rígido longo 14,50 m (Austroads)
    .au-austroads-camion-bus-rigido = Caminhão ou ônibus rígido 12,50 m (Austroads)
    .au-austroads-semirremolque = Caminhão-trator com semirreboque 19,00 m (Austroads)
    .au-austroads-semirremolque-largo = Caminhão-trator com semirreboque longo 25,00 m (Austroads)
    .au-austroads-tren-tipo-1 = Rodotrem tipo I 36,20 m (Austroads)
    .au-austroads-tritren = Tritrem 35,40 m (Austroads)
    .au-austroads-vehiculo-servicio = Veículo de serviço 8,80 m (Austroads)
    .br-dnit-bt7 = Bitrem de 7 eixos BT7 19,80 m (DNIT)
    .br-dnit-bt9 = Bitrem de 9 eixos BT9 25,00 m (DNIT)
    .br-dnit-btl = Bitrem longo de 9 eixos BTL 30,00 m (DNIT)
    .br-dnit-ca = Carreta CA 18,60 m (DNIT)
    .br-dnit-cg = Cegonheiro CG 22,40 m (DNIT)
    .br-dnit-co = Caminhão ou ônibus convencional CO 9,10 m (DNIT)
    .br-dnit-o = Ônibus urbano longo O 12,20 m (DNIT)
    .br-dnit-or = Ônibus rodoviário OR 14,00 m (DNIT)
    .br-dnit-vp = Veículo leve VP 5,80 m (DNIT)
    .ca-ab-hgdg-automovil = Automóvel P 5,80 m (HGDG)
    .ca-ab-hgdg-automovil-casa-rodante = Automóvel com trailer Pt 14,90 m (HGDG)
    .ca-ab-hgdg-bitren-wb23 = Bitrem WB-23 25,00 m (HGDG)
    .ca-ab-hgdg-bus-articulado = Ônibus articulado A-BUS 18,40 m (HGDG)
    .ca-ab-hgdg-bus-interurbano = Ônibus rodoviário I-BUS 12,20 m (HGDG)
    .ca-ab-hgdg-bus-urbano = Ônibus urbano BUS 12,10 m (HGDG)
    .ca-ab-hgdg-camion = Caminhão de 2 eixos SU9 9,10 m (HGDG)
    .ca-ab-hgdg-doble-wb28 = Semirreboque duplo Rocky Mountain WB-28 31,00 m (HGDG)
    .ca-ab-hgdg-doble-wb36 = Semirreboque duplo Turnpike WB-36 38,00 m (HGDG)
    .ca-ab-hgdg-semirremolque-wb12 = Caminhão-trator com semirreboque WB-12 15,20 m (HGDG)
    .ca-ab-hgdg-semirremolque-wb15 = Caminhão-trator com semirreboque WB-15 16,70 m (HGDG)
    .ca-ab-hgdg-semirremolque-wb17 = Caminhão-trator com semirreboque WB-17 19,50 m (HGDG)
    .ca-ab-hgdg-semirremolque-wb21 = Caminhão-trator com semirreboque WB-21 25,00 m (HGDG)
    .ca-ab-hgdg-tracto-maderero = Caminhão-trator florestal com dolly jeep e reboque de toras LOG 30,50 m (HGDG)
    .ca-ab-hgdg-triple-wb33 = Semirreboque triplo WB-33 35,00 m (HGDG)
    .ca-bc-camion-maderero = Caminhão florestal com reboque LG3 21,78 m (BC MoTI)
    .ca-bc-doble-rmd31 = Semirreboque duplo Rocky Mountain RMD31 31,00 m (BC MoTI)
    .ca-bc-doble-rmd32 = Semirreboque duplo Rocky Mountain RMD32 32,00 m (BC MoTI)
    .ca-bc-doble-tpd41 = Semirreboque duplo Turnpike TPD41 40,97 m (BC MoTI)
    .ca-bc-semirremolque-wb15 = Caminhão-trator com semirreboque WB-15 19,55 m (BC MoTI)
    .ca-bc-semirremolque-wb24 = Caminhão-trator com semirreboque WB-24 34,70 m (BC MoTI)
    .ca-bc-tracto-maderero = Caminhão-trator florestal com dolly jeep e reboque de toras LG5 22,67 m (BC MoTI)
    .ca-on-mto-bus = Ônibus rodoviário B-12 12,20 m (MTO)
    .ca-on-mto-doble-lcv = Semirreboque duplo Turnpike LCV 40,00 m (MTO)
    .ca-on-mto-semirremolque-wb15 = Caminhão-trator com semirreboque WB-15 16,80 m (MTO)
    .ca-on-mto-semirremolque-wb175 = Caminhão-trator com semirreboque WB-17,5 19,50 m (MTO)
    .ca-on-mto-semirremolque-wb205 = Caminhão-trator com semirreboque WB-20,5 22,30 m (MTO)
    .cn-jtg-d20-bus-articulado = Ônibus articulado 18,00 m (JTG D20)
    .cn-jtg-d20-camion = Caminhão 12,00 m (JTG D20)
    .cn-jtg-d20-turismo = Automóvel 6,00 m (JTG D20)
    .cz-metodika-automovil = Automóvel O1 4,74 m (Metodika 2015)
    .cz-metodika-bus-3-ejes = Ônibus de 3 eixos BUS15 14,95 m (Metodika 2015)
    .cz-metodika-camion = Caminhão N2 10,10 m (Metodika 2015)
    .cz-metodika-semirremolque = Caminhão-trator com semirreboque NS 16,50 m (Metodika 2015)
    .dg2018-b2 = Ônibus de dois eixos B2 13,20 m (DG-2018)
    .dg2018-b3-1 = Ônibus de três eixos B3-1 14,00 m (DG-2018)
    .dg2018-b4-1 = Ônibus de quatro eixos B4-1 15,00 m (DG-2018)
    .dg2018-ba-1 = Ônibus articulado BA-1 18,30 m (DG-2018)
    .dg2018-c2r1 = Reboque simples C2R1 23,00 m (DG-2018)
    .dg2018-t2s1 = Semirreboque simples T2S1 20,50 m (DG-2018)
    .dg2018-t3s2s1s2 = Semirreboque-reboque T3S2S1S2 23,00 m (DG-2018)
    .dg2018-t3s2s2 = Semirreboque duplo T3S2S2 23,00 m (DG-2018)
    .dg2018-t3s3 = Semirreboque simples T3S3 20,50 m (DG-2018)
    .dk-vr-automovil = Automóvel 4,80 m (Vejregler)
    .dk-vr-bus-12 = Ônibus 12,00 m (Vejregler)
    .dk-vr-bus-13 = Ônibus de 3 eixos 13,70 m (Vejregler)
    .dk-vr-bus-15 = Ônibus de 3 eixos 15,00 m (Vejregler)
    .dk-vr-bus-biarticulado = Ônibus biarticulado 25,00 m (Vejregler)
    .dk-vr-camion = Caminhão 12,00 m (Vejregler)
    .dk-vr-camion-recolector = Caminhão coletor de lixo 9,62 m (Vejregler)
    .dk-vr-camion-remolque = Caminhão com reboque 18,75 m (Vejregler)
    .dk-vr-casa-rodante = Motor-casa 7,50 m (Vejregler)
    .dk-vr-semirremolque = Caminhão-trator com semirreboque 16,50 m (Vejregler)
    .dk-vr-tractor-barredor = Trator varredor com reboque 6,86 m (Vejregler)
    .dk-vr-transporte-especial = Caminhão-trator com semirreboque especial 22,00 m (Vejregler)
    .dk-vr-tren-modular = Bitrem modular 25,18 m (Vejregler)
    .es31ic-autobus-articulado = Ônibus articulado 18,75 m (3.1-IC)
    .es31ic-autobus-rigido = Ônibus rígido de 3 eixos 15,00 m (3.1-IC)
    .es31ic-camion-ligero = Caminhão leve 10,55 m (3.1-IC)
    .es31ic-furgon = Furgão 6,35 m (3.1-IC)
    .es31ic-tren-de-carretera = Caminhão com reboque 18,75 m (3.1-IC)
    .es31ic-turismo = Automóvel 4,80 m (3.1-IC)
    .es31ic-vehiculo-articulado = Veículo articulado 16,50 m (3.1-IC)
    .et-era-bus = Ônibus DV3 12,10 m (ERA)
    .et-era-camion = Caminhão DV2 11,00 m (ERA)
    .et-era-semirremolque = Caminhão-trator com semirreboque DV4 15,00 m (ERA)
    .et-era-utilitario = Utilitário 4×4 DV1 5,80 m (ERA)
    .fi-vayla-automovil = Automóvel 5,00 m (Väylävirasto)
    .fi-vayla-bus = Ônibus 13,50 m (Väylävirasto)
    .fi-vayla-camion = Caminhão 8,00 m (Väylävirasto)
    .fi-vayla-camion-remolque = Caminhão com reboque 30,60 m (Väylävirasto)
    .fi-vayla-semirremolque-remolque = Caminhão-trator com semirreboque e reboque 34,50 m (Väylävirasto)
    .fi-vayla-tren-modular = Caminhão modular com reboque 25,25 m (Väylävirasto)
    .ficha-ambulancia-sprinter-419 = Mercedes-Benz Sprinter 419 CDI · Ambulância L3H2 (Internacional)
    .ficha-automovil-toyota-auris = Toyota Auris T2 · aro 15 (Reino Unido)
    .ficha-automovil-toyota-aygo-x = Toyota Aygo X 1,0 · aro 17 (Reino Unido)
    .ficha-automovil-toyota-corolla-hatch-2023 = Toyota Corolla Hatchback 2023 · aro 16 (Reino Unido)
    .ficha-automovil-toyota-corolla-touring-2023 = Toyota Corolla Touring Sports 2023 · aro 16 (Reino Unido)
    .ficha-automovil-toyota-gt86-2017 = Toyota GT86 2017 · aro 17 (Europa)
    .ficha-automovil-toyota-prius-2021 = Toyota Prius 2021 · aro 15 (Reino Unido)
    .ficha-automovil-toyota-yaris-2022 = Toyota Yaris Hybrid 2022 · aro 16 (Reino Unido)
    .ficha-barredora-schmidt-swingo-200 = Schmidt Swingo 200+ · 2 escovas (Internacional)
    .ficha-bicicleta = Bicicleta
    .ficha-bomberos-rosenbauer-l32a-xs = Rosenbauer L32A-XS · Escada de 32 m sobre MB Econic 2635 L 6×2/4 ENA (Internacional)
    .ficha-bomberos-unimog-u5023-varus = Mercedes-Benz Unimog U 5023 · Schlingmann VARUS TLF-W (balanços estimados)
    .ficha-bus-alexander-dennis-enviro200-108 = Alexander Dennis Enviro200 · 10,8 m (Reino Unido)
    .ficha-bus-alexander-dennis-enviro200-89 = Alexander Dennis Enviro200 · 8,9 m (Reino Unido)
    .ficha-bus-alexander-dennis-enviro400-115 = Alexander Dennis Enviro400 · 2 andares 11,5 m (Reino Unido)
    .ficha-bus-alexander-dennis-enviro400ev = Alexander Dennis Enviro400EV · 2 andares 11,1 m (Reino Unido)
    .ficha-bus-alexander-dennis-enviro400ev-londres = Alexander Dennis Enviro400EV · 2 andares 10,5 m, Londres (Reino Unido)
    .ficha-bus-bluebus-12 = Bluebus 12 m (França)
    .ficha-bus-eletra-basico-piso-alto = Eletra e-Bus Básico Piso Alto (Brasil)
    .ficha-bus-eletra-basico-piso-baixo = Eletra e-Bus Básico Piso Baixo (Brasil)
    .ficha-bus-eletra-escolar = Eletra e-Bus Escolar (Brasil)
    .ficha-bus-fuso-aero-star-mp38fkfw = Mitsubishi Fuso Aero Star · 2PG-MP38FKFW, distância entre eixos 4,995 m (Japão)
    .ficha-bus-fuso-aero-star-mp38fmfw = Mitsubishi Fuso Aero Star · 2PG-MP38FMFW, distância entre eixos 5,55 m (Japão)
    .ficha-bus-fuso-rosa-lwb-standard = Fuso Rosa LWB Standard · distância entre eixos 4,55 m (Austrália)
    .ficha-bus-fuso-rosa-swb-22 = Fuso Rosa SWB Deluxe · 22 lugares (Austrália)
    .ficha-bus-heuliez-gx-337-elec = Heuliez GX 337 ELEC (França)
    .ficha-bus-heuliez-gx-437-elec = Heuliez GX 437 ELEC (França)
    .ficha-bus-irizar-ie-bus-12 = Irizar ie bus 12 m (Internacional)
    .ficha-bus-irizar-ie-tram-12 = Irizar ie tram 12 m (Internacional)
    .ficha-bus-irizar-ie-tram-18 = Irizar ie tram 18 m (Internacional)
    .ficha-bus-isuzu-erga-ev-lv828l1 = Isuzu Erga EV · ZAC-LV828L1 (Japão)
    .ficha-bus-isuzu-erga-lv290n5 = Isuzu Erga · 2WG-LV290N5, distância entre eixos 5,3 m (Japão)
    .ficha-bus-isuzu-erga-lv290q5 = Isuzu Erga · 2WG-LV290Q5, distância entre eixos 6,0 m (Japão)
    .ficha-bus-isuzu-erga-mio-lr290j6 = Isuzu Erga Mio · 2WG-LR290J6 (Japão)
    .ficha-bus-iveco-urbanway-12-gnc = IVECO Urbanway 12 m GNV (França)
    .ficha-bus-iveco-urbanway-18-gnc = IVECO Urbanway 18 m GNV (França)
    .ficha-bus-marcopolo-paradiso-1800dd = Marcopolo Paradiso G8 1800 DD · Ônibus de 2 andares 15 m 8×2 (Internacional)
    .ficha-bus-menarini-citymood-10 = Menarini Citymood 10 (Itália)
    .ficha-bus-menarini-citymood-12 = Menarini Citymood 12 (Itália)
    .ficha-bus-menarini-citymood-12e = Menarini Citymood 12e (Itália)
    .ficha-bus-menarini-citymood-18 = Menarini Citymood 18 (Internacional)
    .ficha-bus-mercedes-benz-citaro-k = Mercedes-Benz Citaro K (Reino Unido)
    .ficha-bus-mercedes-benz-ecitaro = Mercedes-Benz eCitaro (Internacional)
    .ficha-bus-mercedes-benz-ecitaro-g = Mercedes-Benz eCitaro G (Internacional)
    .ficha-bus-toyota-sora-yv828la = Toyota SORA · ZBC-YV828LA (Japão)
    .ficha-bus-volvo-7900-electric-articulated-18 = Volvo 7900 Electric Articulated · 18,0 m (Internacional)
    .ficha-bus-volvo-access-euro-6 = Volvo Access Euro 6 (México)
    .ficha-bus-volvo-procity-euro-6 = Volvo Procity Euro 6 (México)
    .ficha-bus-wrightbus-new-routemaster = Wrightbus New Routemaster · 2 andares 11,2 m, Londres (Reino Unido)
    .ficha-bus-wrightbus-streetdeck-106 = Wrightbus StreetDeck Ultroliner · 2 andares 10,6 m, Londres (Reino Unido)
    .ficha-camabaja-tracto-fontaine-55t = Kenworth T880 6×4 + Semirreboque prancha Fontaine Magnitude 55H de 3 eixos (EUA)
    .ficha-camion-hino-300-616-tolva-2525 = Hino 300 616 basculante curto · distância entre eixos 2,525 m (Austrália)
    .ficha-camion-hino-300-717-tolva = Hino 300 717 basculante largo · distância entre eixos 3,43 m (Austrália)
    .ficha-camion-mixer-arocs-3236 = Mercedes-Benz Arocs 3236 B 8×4/4 · Betoneira Liebherr HTM 905 (Internacional)
    .ficha-camion-recolector-econic-faun = Mercedes-Benz Econic 2630 L 6×2/4 ENA · Coletor compactador FAUN Variopress 22 m³ (Alemanha)
    .ficha-cargador-cat-950gc = Caterpillar 950 GC · Pá carregadeira articulada (Internacional)
    .ficha-dumper-cat-745 = Caterpillar 745 · Caminhão articulado 6×6 (Internacional)
    .ficha-excavadora-cat-320 = Caterpillar 320 · Escavadeira hidráulica de esteiras (Internacional)
    .ficha-furgon-iveco-daily-42s-3520-2026 = IVECO Daily 42S Van 2026 · distância entre eixos 3,52 m (Austrália)
    .ficha-furgon-iveco-daily-42s-4100-2026 = IVECO Daily 42S Van 2026 · distância entre eixos 4,10 m (Austrália)
    .ficha-grua-tadano-gr-500exl = Tadano GR-500EXL · lança recolhida (Internacional)
    .ficha-horquilla-linde-h25d = Linde H25 D · Série 1202 (Internacional)
    .ficha-manipulador-manitou-mt-625-h = Manitou MT 625 H · manipulador telescópico (Internacional)
    .ficha-minero-cat-777-05 = Cat 777 (05) · caçamba Dual Slope (Austrália)
    .ficha-minero-cat-798-ac = Cat 798 AC · padrão com defletores (Indonésia)
    .ficha-minero-epiroc-st14 = Epiroc Scooptram ST14 · Carregadeira de mineração subterrânea LHD (Internacional)
    .ficha-minicargador-bobcat-s650 = Bobcat S650 · minicarregadeira (Internacional)
    .ficha-moto-honda-crf250l = Honda CRF250L · JBK-MD38 (Japão)
    .ficha-moto-honda-pcx160 = Honda PCX160 · 8BK-KF47 (Japão)
    .ficha-moto-yamaha-mt03 = Yamaha New MT-03 (Chile)
    .ficha-motoniveladora-cat-140 = Caterpillar 140 · Motoniveladora (Internacional)
    .ficha-pickup-ford-f150-xl-2024 = Ford F-150 XL Regular Cab 2024 · caçamba de 6,5 pés (Estados Unidos)
    .ficha-pickup-toyota-hilux-hl3 = Toyota Hilux HL3 4×4 cabine dupla · aro 15 (Reino Unido)
    .ficha-portuario-kalmar-drg450 = Kalmar DRG450-60S5 · Reach stacker com contêiner ISO 40' (Internacional)
    .ficha-retroexcavadora-case-580n-s2 = CASE 580N Series 2 · 4×4 (América Latina)
    .ficha-retroexcavadora-deere-310sl = John Deere 310SL · MFWD (Internacional)
    .ficha-rodillo-dynapac-cc1400-vi = Dynapac CC1400 VI · rolo tandem (Internacional)
    .ficha-sedan-toyota-camry-2002 = Toyota Camry 2,4 VVT-i · modelo 2002 (Reino Unido)
    .ficha-suv-toyota-chr-2024 = Toyota C-HR 1,8 Hybrid 2024 · aro 17 (Reino Unido)
    .ficha-suv-toyota-highlander-2021 = Toyota Highlander Hybrid 2021 · aro 20 (Reino Unido)
    .ficha-suv-toyota-land-cruiser-48v-2026 = Toyota Land Cruiser 48V Invincible 2026 (Reino Unido)
    .ficha-suv-toyota-rav4-hybrid = Toyota RAV4 Hybrid · aro 17 (Reino Unido)
    .ficha-tracto-hino-ss-2848 = Hino 700 SS 2848 6×4 · distância entre eixos 3,988 m (Austrália)
    .ficha-triciclo-honda-gyro-canopy = Honda Gyro Canopy · 2BH-TA03 (Japão)
    .gh-rdg-automovil = Automóvel S-5 4,70 m (RDG)
    .gh-rdg-bus-12 = Ônibus L-12 12,10 m (RDG)
    .gh-rdg-camion-12 = Caminhão L-12 12,10 m (RDG)
    .gh-rdg-camion-9 = Caminhão L-9 9,10 m (RDG)
    .gh-rdg-furgon = Furgão M-6 6,00 m (RDG)
    .gh-rdg-semirremolque-17 = Caminhão-trator com semirreboque T-17 16,50 m (RDG)
    .gh-rdg-semirremolque-21 = Caminhão-trator com semirreboque T-21 21,00 m (RDG)
    .hk-tpdm-automovil = Automóvel 4,57 m (TPDM)
    .hk-tpdm-automovil-grande = Automóvel grande 5,49 m (TPDM)
    .hk-tpdm-bomberos = Caminhão de bombeiros com plataforma 11,80 m (TPDM)
    .hk-tpdm-bus-12 = Ônibus de dois andares 12,00 m (TPDM)
    .hk-tpdm-bus-fleetline = Ônibus de dois andares 10,01 m (TPDM)
    .hk-tpdm-bus-ligero = Micro-ônibus 6,99 m (TPDM)
    .hk-tpdm-bus-metro = Ônibus de dois andares 11,45 m (TPDM)
    .hk-tpdm-bus-turismo-austin = Ônibus de turismo 9,15 m (TPDM)
    .hk-tpdm-bus-turismo-bedford = Ônibus de turismo 9,09 m (TPDM)
    .hk-tpdm-camion-reparto = Caminhão de entregas 7,63 m (TPDM)
    .hk-tpdm-contenedor = Caminhão-trator com semirreboque porta-contêiner 16,00 m (TPDM)
    .hn-soptravi-automovil = Automóvel Ap 5,80 m (SOPTRAVI)
    .hn-soptravi-bus = Ônibus B 9,10 m (SOPTRAVI)
    .hn-soptravi-semirremolque-t2-s2 = Caminhão-trator com semirreboque T2-S2 16,00 m (SOPTRAVI)
    .hn-soptravi-semirremolque-t3-s2 = Caminhão-trator com semirreboque T3-S2 17,90 m (SOPTRAVI)
    .hr-hc-camion-remolque = Caminhão com reboque 18,75 m (HC)
    .hr-hc-camion-remolque-ejes-centrales = Caminhão com reboque de eixo central 18,75 m (HC)
    .hr-hc-semirremolque = Caminhão-trator com semirreboque 16,50 m (HC)
    .id-pdgj-automovil = Automóvel 4,19 m (PDGJ)
    .id-pdgj-bomberos-2-ejes = Caminhão de bombeiros 7,73 m (PDGJ)
    .id-pdgj-bomberos-3-ejes = Caminhão de bombeiros 9,93 m (PDGJ)
    .id-pdgj-bus-12 = Ônibus 12,10 m (PDGJ)
    .id-pdgj-bus-7 = Ônibus 7,26 m (PDGJ)
    .id-pdgj-bus-8 = Ônibus 7,68 m (PDGJ)
    .id-pdgj-bus-urbano-12 = Ônibus urbano 11,95 m (PDGJ)
    .id-pdgj-bus-urbano-7 = Ônibus urbano 7,30 m (PDGJ)
    .id-pdgj-camion-12 = Caminhão de 2 eixos 11,95 m (PDGJ)
    .id-pdgj-camion-3-ejes = Caminhão de 3 eixos 11,95 m (PDGJ)
    .id-pdgj-camion-8 = Caminhão de 2 eixos 7,60 m (PDGJ)
    .id-pdgj-camion-9 = Caminhão de 2 eixos 8,85 m (PDGJ)
    .id-pdgj-minibus-5 = Micro-ônibus 5,38 m (PDGJ)
    .id-pdgj-minibus-6 = Micro-ônibus 6,17 m (PDGJ)
    .id-pdgj-semirremolque-4-ejes = Caminhão-trator com semirreboque de 4 eixos 16,20 m (PDGJ)
    .id-pdgj-semirremolque-6-ejes = Caminhão-trator com semirreboque de 6 eixos 16,40 m (PDGJ)
    .ie-dngeo-automovil = Automóvel 4,22 m (DN-GEO-03060)
    .ie-dngeo-bus = Ônibus 12,00 m (DN-GEO-03060)
    .ie-dngeo-bus-articulado = Ônibus articulado 17,87 m (DN-GEO-03060)
    .ie-dngeo-camion = Caminhão 11,00 m (DN-GEO-03060)
    .ie-dngeo-camion-remolque = Caminhão com reboque 18,75 m (DN-GEO-03060)
    .ie-dngeo-semirremolque = Caminhão-trator com semirreboque 16,48 m (DN-GEO-03060)
    .il-hanchayot-automovil = Automóvel P 5,00 m (Hanchayot)
    .il-hanchayot-bus = Ônibus urbano BUS 12,00 m (Hanchayot)
    .il-hanchayot-bus-articulado = Ônibus articulado A-BUS 17,95 m (Hanchayot)
    .il-hanchayot-bus-articulado-largo = Ônibus articulado BRT 18,75 m (Hanchayot)
    .il-hanchayot-camion = Caminhão SU 9,00 m (Hanchayot)
    .il-hanchayot-camion-remolque = Caminhão com reboque WB-15 18,75 m (Hanchayot)
    .il-hanchayot-semirremolque-wb12 = Caminhão-trator com semirreboque WB-12 14,10 m (Hanchayot)
    .il-hanchayot-semirremolque-wb15 = Caminhão-trator com semirreboque WB-15 17,60 m (Hanchayot)
    .il-hanchayot-vehiculo-servicio = Veículo de serviço SV 9,50 m (Hanchayot)
    .is-vhr-automovil = Automóvel 4,80 m (Veghönnunarreglur)
    .is-vhr-bus-3-ejes = Ônibus de 3 eixos 15,00 m (Veghönnunarreglur)
    .is-vhr-bus-articulado = Ônibus articulado 18,00 m (Veghönnunarreglur)
    .is-vhr-camion = Caminhão 12,00 m (Veghönnunarreglur)
    .is-vhr-camion-pequeno = Caminhão pequeno 8,00 m (Veghönnunarreglur)
    .is-vhr-camion-remolque-22 = Caminhão com reboque 22,00 m (Veghönnunarreglur)
    .is-vhr-camion-remolque-25 = Caminhão com reboque 25,25 m (Veghönnunarreglur)
    .is-vhr-semirremolque-16 = Caminhão-trator com semirreboque 16,50 m (Veghönnunarreglur)
    .is-vhr-semirremolque-18 = Caminhão-trator com semirreboque 18,75 m (Veghönnunarreglur)
    .jp-kozorei-camion = Caminhão 12,00 m (Kozorei)
    .jp-kozorei-semirremolque = Caminhão-trator com semirreboque 16,50 m (Kozorei)
    .jp-kozorei-turismo = Automóvel 4,70 m (Kozorei)
    .jp-kozorei-vehiculo-pequeno = Veículo pequeno 6,00 m (Kozorei)
    .ke-rdm-bus = Ônibus DV2 12,30 m (RDM 1.3)
    .ke-rdm-bus-articulado = Ônibus articulado DV3 18,30 m (RDM 1.3)
    .ke-rdm-camion = Caminhão DV4 11,00 m (RDM 1.3)
    .ke-rdm-camion-remolque = Caminhão com reboque DV7 22,00 m (RDM 1.3)
    .ke-rdm-interlink = Semirreboque duplo interlink DV8 22,00 m (RDM 1.3)
    .ke-rdm-semirremolque-15 = Caminhão-trator com semirreboque DV5 15,00 m (RDM 1.3)
    .ke-rdm-semirremolque-18 = Caminhão-trator com semirreboque DV6 18,50 m (RDM 1.3)
    .ke-rdm-semirremolque-22 = Caminhão-trator com semirreboque DV9 22,00 m (RDM 1.3)
    .ke-rdm-utilitario = Utilitário 4×4 DV1 5,80 m (RDM 1.3)
    .kr-gujo-camion = Caminhão de 3 eixos 13,00 m (Gujo Gyuchik)
    .kr-gujo-semirremolque = Caminhão-trator com semirreboque de 4 eixos 16,70 m (Gujo Gyuchik)
    .kr-gujo-turismo = Automóvel 4,70 m (Gujo Gyuchik)
    .kr-gujo-vehiculo-pequeno = Veículo pequeno 6,00 m (Gujo Gyuchik)
    .la-rdm-bus-3-ejes = Ônibus de 3 eixos B12 12,20 m (RDM Laos)
    .la-rdm-camion = Caminhão ou ônibus SU 9,10 m (RDM Laos)
    .la-rdm-semirremolque-wb12 = Caminhão-trator com semirreboque WB12 15,20 m (RDM Laos)
    .la-rdm-semirremolque-wb15 = Caminhão-trator com semirreboque WB15 16,70 m (RDM Laos)
    .lr-mpw-bus = Ônibus 12,20 m (MPW)
    .lr-mpw-camion = Caminhão 11,00 m (MPW)
    .lt-r3601-automovil = Automóvel 4,70 m (R 36-01)
    .lt-r3601-bus-2-pisos = Ônibus de dois andares 12,00 m (R 36-01)
    .lt-r3601-bus-articulado = Ônibus articulado 17,40 m (R 36-01)
    .lt-r3601-bus-turismo = Ônibus de turismo 12,00 m (R 36-01)
    .lt-r3601-bus-urbano = Ônibus urbano 11,48 m (R 36-01)
    .lt-r3601-camion-3-ejes = Caminhão de 3 eixos 9,50 m (R 36-01)
    .lt-r3601-camion-remolque = Caminhão com reboque 18,00 m (R 36-01)
    .lt-r3601-furgon = Furgão 6,00 m (R 36-01)
    .lt-r3601-recolector-2-ejes = Caminhão coletor de lixo de 2 eixos 7,64 m (R 36-01)
    .lt-r3601-recolector-3-ejes = Caminhão coletor de lixo de 3 eixos 9,45 m (R 36-01)
    .lt-r3601-semirremolque = Caminhão-trator com semirreboque 15,39 m (R 36-01)
    .lv-lvc-automovil = Automóvel 4,88 m (LVC)
    .lv-lvc-bus-12 = Ônibus de 2 eixos 12,00 m (LVC)
    .lv-lvc-bus-13 = Ônibus de 3 eixos 13,70 m (LVC)
    .lv-lvc-bus-15 = Ônibus de 3 eixos 14,95 m (LVC)
    .lv-lvc-bus-articulado = Ônibus articulado 18,00 m (LVC)
    .lv-lvc-camion-2-ejes = Caminhão de 2 eixos 9,22 m (LVC)
    .lv-lvc-camion-3-ejes = Caminhão de 3 eixos 9,70 m (LVC)
    .lv-lvc-camion-recolector = Caminhão coletor de lixo 9,90 m (LVC)
    .lv-lvc-camion-remolque = Caminhão com reboque 18,75 m (LVC)
    .lv-lvc-furgon = Furgão 6,84 m (LVC)
    .lv-lvc-semirremolque = Caminhão-trator com semirreboque 16,50 m (LVC)
    .mercedes-benz-o500u = Mercedes-Benz O 500 U
    .mw-lvrm-automovil = Automóvel DV1 5,00 m (LVRM)
    .mw-lvrm-bus = Ônibus DV4 12,30 m (LVRM)
    .mw-lvrm-camion = Caminhão DV3 9,10 m (LVRM)
    .mx-sct-c = Caminhão de 3 eixos C 12,50 m (SCT)
    .mx-sct-de-1890 = Caminhão-trator com semirreboque DE-1890 20,88 m (SCT)
    .mx-sct-de-1980 = Caminhão-trator com semirreboque DE-1980 22,41 m (SCT)
    .mx-sct-de-2545 = Caminhão-trator com semirreboque e reboque DE-2545 27,40 m (SCT)
    .mx-sct-de-2970 = Caminhão-trator com semirreboque e reboque DE-2970 31,66 m (SCT)
    .mz-ane-bus = Ônibus DV3 12,10 m (ANE)
    .mz-ane-camion = Caminhão DV2 11,00 m (ANE)
    .mz-ane-semirremolque = Caminhão-trator com semirreboque DV4 15,00 m (ANE)
    .mz-ane-utilitario = Utilitário 4×4 DV1 5,80 m (ANE)
    .ng-fmw-automovil = Automóvel 4,80 m (FMW)
    .ng-fmw-bus = Ônibus 12,30 m (FMW)
    .ng-fmw-camion = Caminhão 9,10 m (FMW)
    .ng-fmw-semirremolque = Caminhão-trator com semirreboque WB-15 17,00 m (FMW)
    .nl-crow-ambulancia = Ambulância 6,27 m (CROW)
    .nl-crow-automovil = Automóvel 4,88 m (CROW)
    .nl-crow-automovil-bote = Automóvel com reboque de barco 12,88 m (CROW)
    .nl-crow-automovil-caballos = Automóvel com reboque para cavalos 8,38 m (CROW)
    .nl-crow-automovil-remolque = Automóvel com reboque baú 10,88 m (CROW)
    .nl-crow-bomberos = Caminhão de bombeiros 12,00 m (CROW)
    .nl-crow-bus-2-ejes = Ônibus de 2 eixos 12,02 m (CROW)
    .nl-crow-bus-3-ejes = Ônibus de 3 eixos 15,00 m (CROW)
    .nl-crow-bus-articulado = Ônibus articulado 18,75 m (CROW)
    .nl-crow-camion = Caminhão 12,00 m (CROW)
    .nl-crow-camion-remolque = Caminhão com reboque 19,25 m (CROW)
    .nl-crow-camion-rescate = Caminhão-guincho 12,00 m (CROW)
    .nl-crow-casa-rodante = Motor-casa 10,00 m (CROW)
    .nl-crow-cosechadora = Colheitadeira 12,00 m (CROW)
    .nl-crow-scooter-movilidad = Scooter de mobilidade 1,32 m (CROW)
    .nl-crow-semirremolque = Caminhão-trator com semirreboque 16,50 m (CROW)
    .nl-crow-tractor-agricola = Trator agrícola com reboque 18,00 m (CROW)
    .no-n100-automovil = Automóvel 4,80 m (N100)
    .no-n100-bus-3-ejes = Ônibus de 3 eixos 15,00 m (N100)
    .no-n100-camion = Caminhão 12,00 m (N100)
    .no-n100-camion-pequeno = Caminhão pequeno 8,00 m (N100)
    .no-n100-camion-remolque = Caminhão com reboque 22,00 m (N100)
    .no-n100-tren-modular = Bitrem modular 25,25 m (N100)
    .nz-rts18-bus-turismo = Ônibus de turismo 12,60 m (RTS 18)
    .nz-rts18-camion-grande = Caminhão rígido grande 11,50 m (RTS 18)
    .nz-rts18-camion-mediano = Caminhão rígido médio 8,00 m (RTS 18)
    .nz-rts18-semirremolque = Caminhão-trator com semirreboque 17,90 m (RTS 18)
    .pl-wrd31-automovil = Automóvel 5,10 m (WR-D-31-1)
    .pl-wrd31-bus-2-ejes = Ônibus de 2 eixos 13,50 m (WR-D-31-1)
    .pl-wrd31-bus-3-ejes = Ônibus de 3 eixos 15,00 m (WR-D-31-1)
    .pl-wrd31-bus-articulado = Ônibus articulado 18,75 m (WR-D-31-1)
    .pl-wrd31-camion = Caminhão 12,00 m (WR-D-31-1)
    .pl-wrd31-camion-municipal = Caminhão coletor de lixo 9,90 m (WR-D-31-1)
    .pl-wrd31-camion-remolque = Caminhão com reboque 18,75 m (WR-D-31-1)
    .pl-wrd31-semirremolque = Caminhão-trator com semirreboque 16,50 m (WR-D-31-1)
    .pl-wrd31-tractor-agricola = Trator agrícola com dois reboques 22,00 m (WR-D-31-1)
    .redevu-auto-468 = Automóvel 4,68 m (REDEVU)
    .redevu-auto-579 = Automóvel 5,79 m (REDEVU)
    .redevu-bus-articulado-clase-c = Ônibus articulado classe C 18,29 m (REDEVU)
    .redevu-bus-clase-a = Ônibus classe A 10,91 m (REDEVU)
    .redevu-bus-clase-b = Ônibus classe B 13,72 m, eixo traseiro duplo (REDEVU)
    .redevu-bus-interurbano = Ônibus rodoviário 12,20 m (REDEVU)
    .redevu-camion-2-ejes = Caminhão de 2 eixos 9,15 m (REDEVU)
    .redevu-tracto-semirremolque = Caminhão-trator com semirreboque 16,70 m (REDEVU)
    .se-vgu-automovil = Automóvel 4,90 m (VGU)
    .se-vgu-automovil-casa-rodante = Automóvel com trailer 13,30 m (VGU)
    .se-vgu-bomberos-escala = Caminhão de bombeiros com escada 14,30 m (VGU)
    .se-vgu-bus-3-ejes = Ônibus de 3 eixos 15,00 m (VGU)
    .se-vgu-bus-3-ejes-direccional = Ônibus de 3 eixos com eixo traseiro direcional 15,00 m (VGU)
    .se-vgu-bus-articulado = Ônibus articulado 18,00 m (VGU)
    .se-vgu-bus-largo = Ônibus longo 13,00 m (VGU)
    .se-vgu-bus-urbano = Ônibus urbano 12,00 m (VGU)
    .se-vgu-cama-baja = Caminhão-trator com semirreboque prancha 19,00 m (VGU)
    .se-vgu-camion-cisterna = Caminhão-tanque ou coletor de lixo 9,40 m (VGU)
    .se-vgu-camion-forestal = Caminhão florestal com reboque 24,00 m (VGU)
    .se-vgu-camion-pesado = Caminhão pesado 12,00 m (VGU)
    .se-vgu-minibus = Micro-ônibus 7,00 m (VGU)
    .se-vgu-quitanieves = Caminhão limpa-neve 10,95 m (VGU)
    .se-vgu-semirremolque = Caminhão-trator com semirreboque 16,00 m (VGU)
    .se-vgu-tractor-agricola = Trator agrícola com reboque 13,30 m (VGU)
    .se-vgu-tren-modular-25 = Caminhão modular com reboque 25,25 m (VGU)
    .se-vgu-tren-modular-34 = Combinação modular AB dupla 34,50 m (VGU)
    .sk-ssc-automovil = Automóvel M1 4,57 m (SSC)
    .sk-ssc-bus = Ônibus M3 11,79 m (SSC)
    .sk-ssc-bus-articulado = Ônibus articulado M3 18,75 m (SSC)
    .sk-ssc-camion-2-ejes = Caminhão N2 8,68 m (SSC)
    .sk-ssc-camion-3-ejes = Caminhão N3 9,80 m (SSC)
    .sk-ssc-camion-remolque = Caminhão com reboque N3 18,75 m (SSC)
    .sk-ssc-furgon = Furgão N1 5,51 m (SSC)
    .sk-ssc-semirremolque = Caminhão-trator com semirreboque 16,50 m (SSC)
    .sl-slra-bus = Ônibus 12,10 m (SLRA)
    .sl-slra-camion = Caminhão 11,00 m (SLRA)
    .sl-slra-semirremolque = Caminhão-trator com semirreboque 15,20 m (SLRA)
    .ss-mrb-bus = Ônibus DV3 12,10 m (MRB)
    .ss-mrb-camion = Caminhão DV2 11,00 m (MRB)
    .ss-mrb-semirremolque = Caminhão-trator com semirreboque DV4 15,20 m (MRB)
    .ss-mrb-utilitario = Utilitário 4×4 DV1 5,80 m (MRB)
    .tw-motc-automovil = Automóvel 5,50 m (MOTC)
    .tw-motc-bus = Ônibus 12,20 m (MOTC)
    .tw-motc-camion = Caminhão 9,00 m (MOTC)
    .tw-motc-doble-semirremolque-wb18 = Semirreboque duplo WB18 20,00 m (MOTC)
    .tw-motc-semirremolque-wb12 = Caminhão-trator com semirreboque WB12 15,00 m (MOTC)
    .tw-motc-semirremolque-wb15 = Caminhão-trator com semirreboque WB15 16,50 m (MOTC)
    .tz-rgdm-automovil = Automóvel 4,80 m (RGDM)
    .tz-rgdm-bus = Ônibus 12,30 m (RGDM)
    .tz-rgdm-camion = Caminhão 9,10 m (RGDM)
    .tz-rgdm-camion-remolque = Caminhão com reboque 19,20 m (RGDM)
    .tz-rgdm-semirremolque = Caminhão-trator com semirreboque WB-15 17,40 m (RGDM)
    .ua-hbn-automovil = Automóvel 5,79 m (HBN V.2.3-555)
    .ua-hbn-bus-2-ejes = Ônibus de 2 eixos 13,00 m (HBN V.2.3-555)
    .ua-hbn-bus-3-ejes = Ônibus de 3 eixos 14,50 m (HBN V.2.3-555)
    .ua-hbn-camion = Caminhão 9,15 m (HBN V.2.3-555)
    .ua-hbn-camion-remolque-22 = Caminhão com reboque 22,00 m (HBN V.2.3-555)
    .ua-hbn-camion-remolque-25 = Caminhão com reboque 25,25 m (HBN V.2.3-555)
    .ug-urdm-automovil = Automóvel 4,80 m (URDM)
    .ug-urdm-bus = Ônibus DV-3 12,10 m (URDM)
    .ug-urdm-camion = Caminhão DV-2 9,10 m (URDM)
    .ug-urdm-semirremolque-17 = Caminhão-trator com semirreboque DV-4 16,70 m (URDM)
    .ug-urdm-semirremolque-21 = Caminhão-trator com semirreboque DV-5 21,00 m (URDM)
    .ug-urdm-utilitario = Utilitário 4×4 DV-1 5,80 m (URDM)
    .us-ca-hdm-bus-12 = Ônibus 12,19 m (HDM)
    .us-ca-hdm-bus-14 = Ônibus ou motor-casa 13,72 m (HDM)
    .us-ca-hdm-bus-articulado = Ônibus articulado 18,29 m (HDM)
    .us-ca-hdm-semirremolque-legal = Caminhão-trator com semirreboque CA Legal 19,81 m (HDM)
    .us-ca-hdm-semirremolque-staa = Caminhão-trator com semirreboque STAA 21,95 m (HDM)
    .yutong-e12 = Yutong E12 (ZK6128BEVG)
    .yutong-e9 = Yutong E9 (ZK6890BEVG)
    .za-redbook-automovil = Automóvel 4,80 m (Red Book 2000)
    .za-redbook-bus = Ônibus 12,30 m (Red Book 2000)
    .za-redbook-camion = Caminhão 9,10 m (Red Book 2000)
    .za-redbook-camion-remolque = Caminhão com reboque 19,20 m (Red Book 2000)
    .za-redbook-semirremolque = Caminhão-trator com semirreboque WB-15 17,00 m (Red Book 2000)
    .zm-rda-automovil = Automóvel DV1 5,00 m (RDA)
    .zm-rda-bus = Ônibus DV4 12,30 m (RDA)
    .zm-rda-camion-11 = Caminhão DV3 11,00 m (RDA)
    .zm-rda-camion-9 = Caminhão SU 9,10 m (RDA)
    .zm-rda-utilitario = Utilitário 4×4 DV2 5,80 m (RDA)

## Os mercados dos arquivos de veículos, pelo seu nome em espanhol em
## minúsculas, sem acentos e com hifens (“Reino Unido” é reino-unido)

market =
    .alemania = Alemanha
    .australia = Austrália
    .austria = Áustria
    .brasil = Brasil
    .chile = Chile
    .ee-uu = EUA
    .estados-unidos = Estados Unidos
    .europa = Europa
    .francia = França
    .indonesia = Indonésia
    .internacional = Internacional
    .internacional-catalogo-en-espanol = Internacional (catálogo em espanhol)
    .italia = Itália
    .japon = Japão
    .latinoamerica = América Latina
    .mexico = México
    .norteamerica = América do Norte
    .reino-unido = Reino Unido

## As vistas do veículo na biblioteca

preview =
    .title-side = Vista lateral cotada
    .title-plan = Vista em planta cotada
    .title-3d = Vista tridimensional
    .side-length = Comprimento total: { $value } m
    .plan-length = Comprimento total { $value } m
    .plan-width = Largura { $value } m
    .hitch-to-axle = Engate ao eixo: { $value } m

## A direção traseira na biblioteca: contrafase e bogie

rear-steering =
    .steering = Direção
    .front-only = Somente dianteira
    .counter-phase = Dianteira e traseira em contrafase
    .bogie-angle = Direção do bogie · unidade { $unit } (°; + esquerda)
    .choose-mode = Escolha um modo de direção válido.
    .bogie-degrees = Digite o ângulo do bogie em graus.
    .bad-setting = Ajuste de direção inválido “{ $token }”.
    .no-such-unit = O veículo não tem unidade { $unit }.
    .no-bogie = A unidade { $unit } não tem um bogie direcional.
    .bogie-error = Bogie da unidade { $unit }: { $error }.

## STLN STEERING e o que as caixas de diálogo de números compartilham. Cada
## $what é o sujeito da oração: “O raio de giro”, “A velocidade máxima”.

steering =
    .title = Direção
    .prompt = Preencha a caixa de diálogo “Direção”:
    .radius = Raio de giro (m):
    .not-saved = Não foi possível salvar: { $error }
    .the-radius = O raio de giro
    .the-speed = A velocidade
    .the-lock-to-lock = O tempo de batente a batente
    .not-a-number = { $what } deve ser um número.
    .not-positive = { $what } deve ser maior que zero.
    .below-minimum = O raio de giro ({ $radius } m) é menor que o mínimo ({ $minimum } m).
    .superelevation-not-a-number = A superelevação deve ser um número (ou ficar vazia).
    .superelevation-range = A superelevação ({ $value } %) deve estar entre { $low } e { $high } %.
    .friction-not-a-number = O atrito transversal deve ser um número (ou ficar vazio).
    .friction-range = O atrito transversal ({ $value }) deve estar entre { $low } e { $high }.
    .no-curve = A superelevação ({ $superelevation } %) e o atrito ({ $friction }) somam zero ou menos.

## STLN SIMULATE

simulate =
    .title = Simular
    .submit = Simular
    .prompt = Preencha a caixa de diálogo “Simular”:
    .not-simulated = Não foi possível simular: { $error }
    .speed = Velocidade (km/h):
    .lock-to-lock = Tempo de batente a batente do volante (s):
    .lock-to-lock-basis = Fonte:
    .lock-to-lock-standard = Norma: { $seconds } s
    .lock-to-lock-vehicle = Veículo: { $seconds } s
    .lock-to-lock-other = Outro
    .superelevation = Superelevação (%):
    .side-friction = Atrito transversal:
    .table-friction = { $friction } ({ $standard }, { $speed } km/h)
    .table-friction-from = { $friction } ({ $standard }, a partir de { $speed } km/h)
    .miss-tolerance = Margem de alcance (m):
    .miss-tolerance-not-a-number = A margem de alcance deve ser um número.
    .miss-tolerance-range = A margem de alcance ({ $value } m) deve estar entre { $low } e { $high } m.

## STLN PROFILE: a caixa de diálogo e o gráfico que se desenha

profile =
    .title = Perfil de velocidade
    .prompt = Preencha a caixa de diálogo “Perfil de velocidade”:
    .graph-point = Ponto do gráfico:
    .pick-an-entity = Selecione uma entidade de uma trajetória do Steerline.
    .reverse = Não há perfil de velocidade com marcha à ré.
    .not-drawn = Não foi possível desenhar: { $error }
    .max-speed = Velocidade máxima (km/h):
    .start-speed = Velocidade inicial (km/h):
    .acceleration = Aceleração (m/s²):
    .deceleration = Desaceleração (m/s²):
    .marks-every = Marcas a cada (m):
    .the-max-speed = A velocidade máxima
    .the-start-speed = A velocidade inicial
    .the-acceleration = A aceleração
    .the-deceleration = A desaceleração
    .the-marks-spacing = O espaçamento das marcas
    .negative-start = A velocidade inicial não pode ser negativa.
    .start-above-max = A velocidade inicial ({ $start } km/h) não pode passar da máxima ({ $max } km/h).
    .marks-minimum = As marcas devem ficar a cada 1 m ou mais.
    .settings-out-of-range = seus ajustes estão fora dos intervalos da caixa de diálogo
    .marks-too-close = suas marcas não ficam a cada 1 m ou mais
    .point-not-a-number = o ponto do seu gráfico não é um número
    .axis-distance = Percurso (m)
    .axis-speed = Velocidade (km/h)
    .graph-title = Perfil de velocidade – { $vehicle }
    .table-max = Vmáx: { $value } km/h
    .table-min = Vmín: { $value } km/h
    .table-acceleration = Aceleração: { $value } m/s²
    .table-deceleration = Desaceleração: { $value } m/s²
    .table-superelevation = Superelevação: { $value } %
    .table-friction = Atrito: { $value }
    .table-friction-from-table = Atrito: conforme a tabela { $standard }

## STLN CLEARANCE

clearance =
    .title = Colisões e folga
    .prompt = Preencha a caixa de diálogo “Colisões e folga”:
    .curbs = Meios-fios (rodas)
    .obstacles = Muros e obstáculos (carroceria)
    .pick = Selecionar no desenho
    .curb-gap = Folga até os meios-fios (m):
    .obstacle-gap = Folga até os obstáculos (m):
    .outline = Desenhar a folga
    .pick-curb = Selecione um meio-fio:
    .pick-obstacle = Selecione um obstáculo:
    .nothing-chosen = Selecione meios-fios ou obstáculos.
    .no-lines = Não há linhas nas camadas selecionadas.
    .gap-range = A folga deve ir de 0 a 10 m.
    .unread =
        { $count ->
            [one] { $count } objeto das camadas selecionadas não pode ser comparado.
           *[other] { $count } objetos das camadas selecionadas não podem ser comparados.
        }
    .picked-unread = Esse objeto não pode ser comparado.
    .layer-missing = A camada { $layer } não tem linhas visíveis.
    .xref-not-loaded = Referência externa não carregada: { $name }.

## Desenhar, refazer e selecionar trajetórias. $path é o id da trajetória.

edit =
    .no-paths = O desenho não tem trajetórias do Steerline.
    .no-such-path = Não há uma trajetória { $path } no desenho.
    .not-steerline = Não é uma trajetória do Steerline.
    .pasted-copy = Essa entidade é uma cópia colada da trajetória { $path }.
    .template-not-simulated = Os gabaritos não são simulados.
    .reverse-not-simulated = A marcha à ré não é simulada.
    .missing-height = Falta a altura de uma unidade: não é possível desenhar em 3D.
    .no-trailer = O veículo não tem reboque.
    .not-uncoupled = A trajetória não está desengatada.
    .invalid-vehicle = O veículo “{ $vehicle }” não é válido ({ $reason }).
    .invalid-vehicle-of-path = O veículo “{ $vehicle }” da trajetória { $path } não é válido ({ $reason }).
    .segment-too-long-in-path = Trajetória { $path }: o trecho até o ponto { $point } mede { $travel } m: o máximo é 2 km.
    .segment-would-be-too-long = O trecho até o ponto { $point } mediria { $travel } m: o máximo é 2 km.
    .not-all-added = O OCS aceitou { $added } de { $count } entidades; nada foi desenhado.
    .added-entities-left = O OCS não removeu { $left } das entidades que adicionou.
    .appid-not-registered = Não foi possível registrar o aplicativo STEERLINE.
    .path-not-saved = Não foi possível salvar a trajetória { $path } ({ $error }); nada foi desenhado.
    .old-entities-left = O OCS não removeu { $refused } de { $count } entidades anteriores da trajetória { $path }.
    .entities-left = O OCS não removeu { $refused } de { $count } entidades da trajetória { $path }.
    .record-not-removed = O registro da trajetória { $path } não foi removido ({ $error }).
    .settings-not-saved = Não foi possível salvar as configurações ({ $error }).
    .style-not-applied = O estilo não foi aplicado: { $problem }.
    .style-not-saved = Não foi possível salvar o estilo ({ $error }).
    .not-redrawn = A trajetória “{ $path }” não foi redesenhada: { $reason }
    .path-changed = A trajetória { $path } mudou no desenho.
    .path-unreadable = Não é possível ler a trajetória { $path } ({ $error }).
    .path-unreadable-because = Não é possível ler a trajetória “{ $path }”: { $reason }
    .pick-path-to-edit = Selecione a trajetória a editar:
    .pick-point-to-move = Selecione o ponto a mover:
    .new-start-position = Nova posição do ponto inicial:
    .new-point-position = Nova posição do ponto { $point }:
    .point-behind = Esse ponto fica atrás do veículo.
    .point-too-close = Esse ponto fica perto demais do veículo.
    .point-no-longer-reached = Esse ponto já não é alcançado.
    .point-inside-circle = Esse ponto fica dentro do círculo de giro.
    .point-ahead-of-rear-axle = Esse ponto fica à frente do eixo traseiro.
    .point-inside-rear-circle = Esse ponto fica dentro do círculo de giro do eixo traseiro.
    .point-unreachable = Esse ponto não pode ser alcançado.
    .no-segment-left = Com o ponto ali, não sobra nenhum trecho.
    .no-segment-with-vehicle = Com { $vehicle }, a trajetória { $path } não tem nenhum trecho.
    .pick-path-to-redo-with = Selecione a trajetória a refazer com { $vehicle } ({ $id }):
    .pick-path-to-uncouple = Selecione a trajetória a desengatar:
    .pick-uncoupling-point = Selecione o ponto onde desengatar:
    .pick-path-to-couple = Selecione a trajetória a engatar:
    .pick-path-to-delete = Selecione a trajetória a excluir:
    .single-segment = A trajetória { $path } tem um só trecho.
    .sheet-point = Ponto da ficha:

## STLN DRIVE: conduzir. Entre colchetes, o modo e o raio em vigor.

drive =
    .no-paths = O desenho não tem trajetórias.
    .pick-path-to-continue = Selecione a trajetória a continuar:
    .pick-path-to-branch = Selecione a trajetória para seguir a partir do seu fim:
    .pick-path-to-copy = Selecione a trajetória a copiar:
    .start-point = Ponto inicial (Enter para concluir):
    .start-direction = Direção inicial (Enter para concluir):
    .next-free = Próximo ponto [modo livre, { $radius }] (Enter para concluir):
    .next-arc = Próximo ponto [modo arco, { $arc }] (Enter para concluir):
    .next-straight = Próximo ponto [modo reto] (Enter para concluir):
    .next-reverse-free = Próximo ponto do eixo traseiro, em marcha à ré [modo livre, { $radius }] (Enter para concluir):
    .next-reverse-arc = Próximo ponto do eixo traseiro, em marcha à ré [modo arco, { $arc }] (Enter para concluir):
    .next-reverse-straight = Próximo ponto do eixo traseiro, em marcha à ré [modo reto] (Enter para concluir):
    .radius = raio { $value } m
    .min-radius = raio mínimo { $value } m
    .rear-radius = raio do eixo traseiro { $value } m
    .min-rear-radius = raio mínimo do eixo traseiro { $value } m
    .arc-of = arco de { $degrees }°, raio { $value } m
    .rear-arc-of = arco de { $degrees }°, raio do eixo traseiro { $value } m
    .radius-last-arc = raio { $value } m; último arco: { $degrees }°
    .rear-radius-last-arc = raio do eixo traseiro { $value } m; último arco: { $degrees }°
    .point-behind = Ponto atrás do veículo.
    .point-too-close = Ponto perto demais do veículo.
    .point-inside-circle = Ponto dentro do círculo de giro.
    .cannot-drive-there = Não é possível conduzir até esse ponto.
    .point-ahead-of-rear-axle = Ponto à frente do eixo traseiro.
    .point-too-close-to-rear-axle = Ponto perto demais do eixo traseiro.
    .point-inside-rear-circle = Ponto dentro do círculo de giro do eixo traseiro.
    .cannot-reverse-there = Não é possível dar ré até esse ponto.
    .too-close-to-start = Ponto perto demais do inicial.

## STLN FOLLOW: seguir uma linha já desenhada.

follow =
    .pick-line = Selecione a linha que o veículo deve seguir:
    .not-a-line = Selecione uma linha, um arco, uma polilinha, uma spline ou um alinhamento.
    .cannot-follow = O veículo não pode seguir essa linha.
    .too-long = A linha mede { $length } km: o máximo é { $max } km.

## O percurso e a sua simulação

geometry =
    .segment-too-long = O trecho mediria { $travel } m: o máximo é 2 km.
    .no-curve = A soma de superelevação e atrito deve ser maior que 0.
    .invalid-settings = A velocidade e o tempo de batente a batente devem ser maiores que 0.
    .clicks-do-not-match = Não foi possível simular a trajetória: seus cliques não coincidem com o percurso desenhado.
    .not-simulated = Não foi possível simular a trajetória.

## STLN SHEET: a tabela que se desenha, “Rótulo: valor”. A fonte é a dos
## dados do veículo, sem tradução.

stamp =
    .name = Nome: { $value }
    .source = Fonte: { $value }
    .width = Largura: { $value } m
    .height = Altura: { $value }
    .height-of-unit = Altura da unidade { $unit }: { $value }
    .track = Bitola: { $value } m
    .steering-angle = Ângulo de esterçamento: { $value }°
    .rear-only = Direção: somente traseira
    .skid-steer = Direção: deslizamento diferencial
    .articulated = Direção: articulação central
    .front-steer-articulated = Direção: dianteira e articulação
    .articulation = Articulação máxima: { $value }°
    .counter-phase = Direção: contrafase
    .front-only = Direção: somente dianteira
    .bogie = Bogie da unidade { $unit }: { $value }°
    .min-radius = Raio mínimo: { $value } m
    .speed = Velocidade: { $value } km/h
    .lock-to-lock = Tempo de batente a batente: { $value } s
    .superelevation = Superelevação: { $value } %
    .friction = Atrito: { $value }
    .friction-table = Atrito: conforme a tabela { $standard }

## Gabaritos e esquinas: os rótulos que se desenham e por que um salvo não
## serve

template =
    .outer-wheel = R roda ext.
    .outer-body = R carroceria ext.
    .inner = R interno
    .radius-label = { $name } { $value } m
    .turn-of = Giro de { $angle }°
    .front-axle = R eixo dianteiro { $value } m
    .inner-rear-wheel = R roda tras. int. { $value } m
    .entry = Entrada { $value } m
    .exit = Saída { $value } m
    .bad-angle = o ângulo do seu gabarito ({ $angle }°) não está entre { $low } e 180°
    .bad-radius = o raio do seu gabarito não é um número positivo
    .bad-length = um comprimento de entrada ou de saída do seu gabarito não é um número de 0 m ou mais

## STLN TEMPLATE e STLN CORNER: as caixas de diálogo

template-dialog =
    .template-title = Gabarito de giro
    .corner-title = Giro em esquina
    .template-prompt = Preencha a caixa de diálogo “Gabarito de giro”:
    .corner-prompt = Preencha a caixa de diálogo “Giro em esquina”:
    .start-point = Ponto inicial:
    .start-direction = Direção inicial:
    .not-drawn = Não foi possível desenhar: { $error }
    .angle = Ângulo (°):
    .turn-angle = Ângulo de giro (°):
    .side = Lado:
    .left = Esquerda
    .right = Direita
    .radius = Raio (m):
    .entry = Distância de entrada (m):
    .exit = Distância de saída (m):
    .labels = Rótulos:
    .yes = Sim
    .no = Não
    .the-entry = A distância de entrada
    .the-exit = A distância de saída
    .angle-not-listed = O ângulo ({ $angle }°) deve ser um destes: { $angles }.
    .angle-listed = O ângulo deve ser um destes: { $angles }.
    .angle-not-whole = O ângulo ({ $angle }°) deve ser um número inteiro de graus.
    .angle-range = O ângulo ({ $angle }°) deve estar entre { $low }° e 180°.
    .angle-not-a-number = O ângulo deve ser um número entre { $low }° e 180°.
    .bad-side = O lado deve ser esquerda ou direita.
    .radius-not-a-number = O raio deve ser um número.
    .bad-labels = Os rótulos devem ser sim ou não.
    .leg-too-short = { $what } ({ $value } m) deve ser de pelo menos { $min } m.
    .too-long = Com um raio de { $radius } m, um trecho percorre { $travel } m: o máximo é 2 km.
    .corner-too-long = Com esse raio ({ $radius } m) e esses comprimentos, um trecho percorre { $travel } m: o máximo é 2 km.

## O estilo das trajetórias: seus componentes e por que um não serve
## (frases que seguem “O estilo não foi aplicado:”)

style =
    .path = Percurso (eixo dianteiro)
    .body = Carroceria (arraste e varredura)
    .front-wheels = Rodas dianteiras
    .rear-wheels = Rodas traseiras
    .silhouettes = Silhuetas
    .simulation = Simulação
    .clearance = Folga
    .bad-color = a cor de “{ $name }” deve ser um índice de 1 a 255 ou PorCamada
    .bad-weight = a espessura de linha de “{ $name }” não é uma das espessuras de linha do OCS
    .unnamed-linetype = o tipo de linha de “{ $name }” não tem nome
    .unknown-hatch = a hachura “{ $pattern }” não é uma das que o Steerline conhece ({ $known })
    .transparency-range = a transparência do preenchimento deve ir de 0 a { $max } %
    .spacing-range = o espaçamento da hachura deve ir de { $low } a { $high } m
    .every-range = as silhuetas por distância vão a cada { $low } a { $high } m, ou 0 para não adicioná-las
    .default-not-saved = Não foi possível salvar o estilo padrão em { $path }.
    .no-default = Não há um estilo padrão salvo ({ $path }).
    .default-unreadable = O estilo padrão de { $path } não pode ser lido: { $why }.

## A seção do estilo da caixa de diálogo de configurações. “PorCamada” e as
## espessuras de linha se escrevem como no OCS.

style-dialog =
    .not-applied = Não foi possível aplicar: { $error }
    .component = { $name }:
    .color = Cor:
    .linetype = Tipo de linha:
    .lineweight = Espessura de linha:
    .by-layer = PorCamada
    .continuous = Contínua
    .body-fill = Preenchimento do arraste e varredura:
    .fill = Preenchimento:
    .no-fill = Nenhum
    .solid = Sólido
    .hatch = Hachura { $pattern }
    .transparency = Transparência (%):
    .hatch-spacing = Espaçamento da hachura (m):
    .silhouettes-every = Silhuetas a cada (m):
    .save-default = Salvar como padrão
    .load-default = Usar o padrão
    .pick-linetype = Escolha um tipo de linha da lista para “{ $name }”.
    .pick-lineweight = Escolha uma espessura de linha da lista para “{ $name }”.
    .pick-fill = Escolha um preenchimento da lista.
    .the-transparency = A transparência
    .the-hatch-spacing = O espaçamento da hachura
    .the-silhouettes-spacing = O espaçamento das silhuetas
    .no-user-folder = A pasta do usuário não foi encontrada.

## As trajetórias salvas no desenho e por que uma não pode ser aberta (frases
## que seguem “… está danificada:”)

store =
    .unknown-format = A trajetória salva no desenho tem um formato desconhecido.
    .newer = A trajetória foi salva por uma versão mais nova do Steerline (formato { $version }; esta versão lê até o { $known }).
    .no-version = A trajetória salva no desenho não indica sua versão.
    .damaged = A trajetória salva no desenho está danificada: { $why }.
    .path-damaged = A trajetória { $path } salva no desenho está danificada: { $problem }.
    .other-path = O registro “{ $record }” do desenho guarda a trajetória “{ $path }”; não é usado.
    .bad-scale = a escala do desenho (metros por unidade) não é um número positivo
    .bad-start = o ponto inicial ou a sua direção não é um número
    .steering-count = tem { $modes } modos de condução para { $points } pontos
    .node-count = tem { $marks } marcas de clique para { $points } pontos
    .initial-units = tem { $poses } posições iniciais de unidades para { $units } unidades do veículo, ou alguma não é um número
    .trail-count = tem { $trails } rastros de arrasto para { $points } pontos
    .trail-not-dragged = o ponto { $point } tem um rastro de arrasto e não é um clique arrastado
    .bad-trail = o rastro de arrasto do ponto { $point } tem mais de 2 km ou tem um ponto que não é um número
    .open-last-click = o último ponto não fecha um clique
    .bad-point = o ponto { $point } não é um número
    .bad-free-steering = a condução livre do ponto { $point } tem um raio, velocidade, tempo ou atrito que não são positivos, ou um atrito ou uma superelevação fora dos intervalos da caixa de diálogo Direção
    .bad-arc-radius = o arco do ponto { $point } tem um raio que não é um número positivo
    .bad-simulation = os ajustes da sua simulação têm uma velocidade, um tempo ou um atrito que não são positivos, um atrito ou uma superelevação fora dos intervalos da caixa de diálogo Simular, ou uma superelevação e um atrito que somam zero ou menos
    .bad-miss-tolerance = a margem de alcance da sua simulação não está entre { $low } e { $high } m
    .rear-steering-format = a direção traseira requer o formato 11 ou posterior
    .format-12 = a direção somente traseira, por deslizamento ou de articulação central, e a roda central (bitola 0), requerem o formato 12 ou posterior
    .format-13 = os cliques Livre sem arrasto e os arrastos que seguem o cursor requerem o formato 13 ou posterior
    .format-14 = a direção dianteira com articulação do chassi requer o formato 14 ou posterior
    .format-15 = a planta de retângulos de uma unidade requer o formato 15 ou posterior
    .format-20 = o ponto de desengate requer o formato 20 ou posterior
    .format-22 = a carga de uma lança telescópica e o esterçamento do eixo traseiro pela articulação requerem o formato 22 ou posterior
    .format-23 = o clique que segue uma linha requer o formato 23 ou posterior
    .bad-uncoupling = desengata no ponto { $point } e seu último clique é o { $last }
    .uncoupled-rigid = desengata um veículo sem reboque
    .bad-profile = seu perfil de velocidade não é válido: { $why }

## STLN CUSTOM: a caixa de diálogo “Criar veículo”

# .suggested-name: o nome sugerido, o do veículo base com a marca depois.
# .own-vehicle-of e .copy-*: o que fica escrito no arquivo do veículo personalizado, sua fonte.
# .copy-*: o id entre aspas retas, "id": o Steerline volta a lê-lo para encontrar o veículo de origem.
custom =
    .title = Criar veículo
    .save = Salvar
    .prompt = Preencha a caixa de diálogo “Criar veículo”:
    .name = Nome do veículo:
    .suggested-name = { $base } (personalizado)
    .suggested-name-numbered = { $base } (personalizado { $n })
    .measures-metres = Medidas (metros)
    .measures-metres-degrees = Medidas (metros e graus)
    .unit-metres = Unidade { $unit } (metros)
    .unit-metres-degrees = Unidade { $unit } (metros e graus)
    .angles = Ângulos (graus)
    .length = Comprimento total (m):
    .width = Largura da carroceria (m):
    .height = Altura total (m, 0 = sem dados):
    .front-overhang = Balanço dianteiro (do para-choque ao eixo) (m):
    .front-of-hitch = Frente adiante do engate (m; negativo se começar atrás dele):
    .wheelbase = Distância entre eixos (m):
    .front-to-rear-axle = Da frente ao eixo traseiro (m):
    .rear-overhang = Balanço traseiro (do eixo ao para-choque) (m):
    .corner-chamfer = Arredondamento / chanfro dos cantos (m):
    .front-axle-position = Da frente ao eixo dianteiro (m):
    .front-track = Bitola dianteira (m):
    .front-tyre = Largura do pneu dianteiro (m):
    .rear-track = Bitola traseira (m):
    .rear-tyre = Largura do pneu traseiro (m):
    .counter-phase-front-lock = Esterçamento dianteiro máximo em contrafase (°):
    .counter-phase-rear-lock = Esterçamento traseiro máximo em contrafase (°):
    .bogie-lock = Esterçamento máximo do bogie direcional (°):
    .articulation-joint = Ponto de articulação, atrás do eixo dianteiro (m):
    .frame-articulation = Articulação máxima do chassi (°):
    .articulation-ratio = Esterçamento do eixo traseiro em relação à articulação (proporção):
    .reach-hitch = Engate da lança, atrás do apoio da carga (m):
    .hitch = Engate atrás do eixo traseiro (m):
    .towed = Do engate ao eixo (m):
    .between-bunks = Entre os dois apoios da carga (m):
    .max-steer = Ângulo máximo de esterçamento (°)
    .two-wheel-front-lock = Esterçamento dianteiro máximo no modo de duas rodas (°)
    .max-rear-steer = Ângulo máximo de esterçamento traseiro (°)
    .skid-steer-angle = Ângulo cinemático equivalente no giro por deslizamento (°)
    .articulated-steer-angle = Ângulo cinemático do eixo dianteiro na articulação central (°)
    .front-wheel-steer = Ângulo máximo das rodas dianteiras no seu chassi (°)
    .max-articulation = Ângulo máximo de articulação (°)
    .field-label = { $label }:
    .unit-label = Unidade { $unit }: { $label }
    .unit-prefix = Unidade { $unit }:
    .reserved-id = O id “{ $id }” não pode ser usado: o Windows reserva esse nome para um dispositivo.
    .invalid-id = O id “{ $id }” não pode ser usado: use só letras sem acento, dígitos, “-” ou “_”, sem espaços.
    .taken-id = Já existe um veículo com o id “{ $id }” (da biblioteca ou personalizado).
    .name-missing = Digite um nome para o veículo.
    .not-text = “{ $key }” deve ser um texto.
    .measure-not-a-number = A medida “{ $measure }” não é um número.
    .measures-do-not-fit = As medidas não batem: { $reason }
    .no-folder = A pasta dos veículos personalizados não foi encontrada.
    .not-saved = O veículo não foi salvo: { $error }.
    .own-vehicle-of = Veículo personalizado a partir de { $base }
    .copy-unchanged = cópia de "{ $id }" sem alterações de medidas
    .copy-changed = cópia de "{ $id }" com medidas alteradas pelo usuário
    .copy-unchanged-of = cópia de "{ $id }" (de "{ $origin }") sem alterações de medidas
    .copy-changed-of = cópia de "{ $id }" (de "{ $origin }") com medidas alteradas pelo usuário
    .height-rule = Derivada do veículo base “{ $base }”: é a sua altura, sem alteração em Criar veículo, embora o comprimento ou a largura da unidade tenha mudado.

## O que o motor diz de um veículo que não serve, da sua direção traseira e
## dos arquivos de veículos. Cada $field chega já nomeado: com a sua chave,
## “balanço traseiro (rear_overhang)”, se é de um arquivo; só com o seu
## rótulo, na caixa de diálogo “Criar veículo”. Os números chegam escritos.

engine =
    .unit-in-file = unidade { $unit }:
    .not-a-number = não é um número
    .infinity = infinito
    .minus-infinity = menos infinito
    .missing = falta
    .is = vale { $value }
    .no-units = o veículo não tem unidades
    .max-steer = { $field }: { $value } fora do intervalo (0°, 80°)
    .max-articulation = { $field }: deve ser um número finito e não negativo (vale { $value })
    .rear-steering = { $field }: { $error }
    .not-finite = { $field } deve ser um número finito (vale { $value })
    .not-positive = { $field } deve ser um número positivo (vale { $value })
    .negative = { $field } deve ser um número finito e não negativo (vale { $value })
    .height = { $field } deve ser um número positivo (vale { $value })
    .height-source = a altura requer fonte e localização ({ $document } e { $locator })
    .height-rule = uma altura de referência requer a sua regra ({ $rule })
    .missing-steer-axle = { $field } é obrigatório
    .steer-axle-at-front = { $position_field } ({ $position }) deve ser igual a { $front_field } ({ $front })
    .wheelbase = { $field } deve ser um número positivo (vale { $value })
    .joint = { $field }: o { $joint_field } deve ficar entre os dois eixos, a mais de 0 m e a menos de { $wheelbase } m do eixo dianteiro (vale { $value })
    .steer-axle-on-towed = { $field } só é admitido na unidade 1 ou no reboque de uma carga
    .guided-axle = { $field } deve ficar no apoio da carga ou à frente dele, e pelo menos { $least } m à frente do eixo traseiro
    .towed-front = { $front_field } ({ $front }) deve ser { $axle_field } − { $towed_field } ({ $from_hitch })
    .towed-from-hitch = { $field } requer um valor positivo em uma unidade rebocada ({ $given })
    .hitch = { $field } requer um valor finito quando a unidade reboca a unidade { $next } ({ $given })
    .length = { $sum } = { $total } não coincide com { $length_field } = { $length }
    .body = { $field }: { $error }
    .body-part = o retângulo { $part } deve ficar dentro do comprimento, com seu início antes do seu fim e uma largura positiva (vai de { $from } a { $to } m e mede { $width } m)
    .body-gap = nenhum retângulo cobre a unidade a { $at } m da sua frente
    .body-width = o retângulo mais largo mede { $widest } m e deve medir o mesmo que { $width_field } ({ $width } m)
    .body-chamfer = tem cantos vivos: { $chamfer } deve ser 0
    .body-wheels = na altura do { $axle } mede { $width } m, menos que as suas rodas ({ $wheels } m)
    .rear-only-needs-rigid = a direção exclusivamente traseira requer um veículo rígido com um só corpo
    .skid-steer-needs-rigid = a direção por deslizamento requer um veículo rígido com um só corpo
    .articulation-needs-one-body = a articulação central requer um veículo representado em um só corpo
    .counter-phase-needs-rigid = a contrafase requer um veículo rígido com um só corpo
    .front-lock-range = { $field } deve estar entre 0° e 80°, ambos excluídos
    .rear-lock-range = { $field } deve estar entre 0° e 90°, ambos excluídos
    .lock-ratio = relação entre os esterçamentos máximos fora do intervalo
    .articulation-range = { $field } deve estar entre 0° e { $limit }, ambos excluídos
    .manual-needs-towed-unit = o comando manual do bogie requer uma unidade rebocada
    .max-angle-range = { $field } deve estar entre 0° e 90°, ambos excluídos
    .angle-over-limit = o ângulo { $angle } supera o limite de ±{ $limit }
    .articulation-steer-needs-towed-unit = o esterçamento do eixo traseiro pela articulação requer uma unidade rebocada
    .articulation-steer-range = { $field } deve ser maior que 0 e não passar de 2
    .reach-needs-trailer = a carga de uma lança telescópica deve ficar entre a unidade que traciona e o seu reboque
    .reach-range = { $field } deve ser maior que 0 e deixar pelo menos { $reach } m de lança até o eixo que ela guia
    .reach-bunk = { $hitch } da carga deve ser 0 e, se o seu reboque não tiver { $axle }, { $towed } do reboque também
    .reach-trailer-steering = não admitida no reboque de uma carga
    .no-counter-phase = Esta unidade não tem direção traseira em contrafase.
    .no-manual = Esta unidade não tem comando manual do eixo traseiro.
    .at-line = linha { $line }: { $what }
    .prefixed = { $subject }: { $detail }
    .missing-field = falta o campo “{ $field }”
    .duplicate-key = o campo “{ $field }” está repetido
    .not-a-number-value = um valor não é do tipo esperado: deve ser um número
    .wrong-type = um valor não é do tipo esperado
    .unknown-value = o valor “{ $value }” não é reconhecido
    .malformed = o arquivo não tem a forma de um TOML válido
    .folder-unreadable = não foi possível ler a pasta ({ $why })
    .file-unreadable = não foi possível ler o arquivo ({ $why })
    .io-not-found = não existe
    .io-permission-denied = sem permissão
    .io-already-exists = já existe um arquivo com esse nome
    .io-not-a-directory = uma parte do caminho é um arquivo, não uma pasta
    .io-is-a-directory = é uma pasta, não um arquivo
    .io-storage-full = o disco está cheio
    .io-read-only = o disco é somente leitura
    .io-not-utf8 = não é texto UTF-8
    .io-code = erro { $code } do sistema
    .io-other = erro do sistema
    .reserved-id = id “{ $id }”: o Windows reserva esse nome para um dispositivo
    .invalid-id = id “{ $id }”: use só letras sem acento, dígitos, “-” ou “_”
    .file-exists = o arquivo { $path } já existe
    .folder-not-created = não foi possível criar a pasta { $path }: { $why }
    .file-not-written = não foi possível gravar { $path }: { $why }

## Os campos de um veículo, como uma mensagem os nomeia

field =
    .height-metres = altura total
    .height-document = fonte da altura
    .height-locator = localização da altura
    .height-derived = regra da altura
    .length-sum = balanço dianteiro + distância entre eixos + balanço traseiro
    .wheelbase = distância entre eixos
    .steer-axle-position = posição do eixo dianteiro
    .rear-axle-position = posição do eixo traseiro
    .steer-axle-tyre = pneu do eixo dianteiro
    .rear-axle-tyre = pneu do eixo traseiro
    .steer-axle-track = bitola do eixo dianteiro
    .rear-axle-track = bitola do eixo traseiro
    .tyre-width = largura do pneu
    .track = bitola
    .position = posição
    .hitch = engate atrás do eixo traseiro
    .towed = distância do engate ao eixo
    .front-overhang = balanço dianteiro
    .rear-overhang = balanço traseiro
    .corner-chamfer = chanfro dos cantos
    .max-articulation = ângulo máximo de articulação
    .max-steer = ângulo máximo de esterçamento
    .rear-steering = direção traseira
    .front-lock = esterçamento dianteiro máximo em contrafase
    .rear-lock = esterçamento traseiro máximo em contrafase
    .max-angle = esterçamento máximo do bogie direcional
    .joint = ponto de articulação
    .articulation-ratio = proporção do esterçamento em relação à articulação
    .reach-hitch = engate da lança
    .steer-axle = eixo dianteiro
    .rear-axle = eixo traseiro
    .length = comprimento total
    .width = largura da carroceria
    .body = planta de retângulos
