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
  Análise de trajetórias de giro de veículos para o Open CAD Studio.
</p>

<p align="center">
  <img src="img/calle-3d.png" alt="Um cruzamento desenhado em 3D no Open CAD Studio: um ônibus articulado vira à esquerda a partir de uma avenida com canteiro central arborizado, e o seu arraste e varredura fica em vermelho sobre a pista." width="100%">
</p>

## Visão geral

O Steerline é um plugin nativo do [Open CAD Studio](https://www.opencadstudio.com) (OCS) que mostra como um veículo se move em um desenho. Conduza um ônibus, um caminhão ou uma máquina sobre a planta com alguns cliques, e o Steerline desenha o arraste e varredura da sua carroceria, os rastros das suas rodas e a sua silhueta, calculados com as dimensões reais do veículo. Ele foi feito para projetistas que precisam verificar se ônibus, caminhões e máquinas cabem em ruas, interseções, rampas e pátios.

## Destaques

- **Mais de 400 veículos**: veículos de projeto das normas de mais de 40 países e regiões, e automóveis, ônibus, caminhões, motocicletas e máquinas com os dados do fabricante, além dos seus **veículos personalizados**.
- **Cada medida tem a sua fonte**: cada valor diz de que documento vem.
- **Reboques e veículos articulados**: caminhões-tratores com semirreboque, combinações de dois semirreboques e ônibus articulados, com as posições que passam do limite de articulação em vermelho.
- **Direção traseira e articulação do chassi**: direção traseira em contrafase, direção somente traseira (empilhadeiras, reach stackers), carregadeiras e caminhões articulados no centro, motoniveladoras que esterçam as rodas dianteiras e articulam o chassi, e giro por deslizamento.
- **Modos de condução**: livre, arco de raio fixo e reto, para a frente ou em marcha à ré, além de gabaritos de giro e giros em esquina.
- **Simulação e perfil de velocidade**: simule uma trajetória com uma velocidade, um tempo de batente a batente do volante, superelevação e atrito transversal, e desenhe a velocidade de operação ao longo dela. O atrito transversal vem da tabela da norma escolhida para o desenho.
- **Planta, vista lateral e 3D**: uma ficha do veículo com a sua planta, a sua vista lateral e as suas cotas, e modelos 3D ao longo da trajetória.
- **Unidades por desenho**: conforme o desenho ou escolhidas para ele entre as unidades que o OCS oferece (milímetros, centímetros, metros, quilômetros, polegadas, pés, milhas e jardas).

<p align="center">
  <img src="img/curva-3d.png" alt="Uma curva ampla de estrada com defensa metálica e muro de gabiões, desenhada em 3D: um caminhão com toras e o seu reboque fazem a curva, e o seu arraste e varredura, em vermelho, cabe na sua faixa." width="100%">
</p>

## Países e normas

| País ou região | Norma | Veículos de projeto | Tabela de atrito transversal |
|---|---|---:|---|
| EUA | AASHTO | 19 | AASHTO |
| EUA (Califórnia) | HDM | 5 | HDM 2023 |
| Canadá (Colúmbia Britânica) | BC MoTI | 7 | BC MoTI 2019 |
| Canadá (Alberta) | HGDG | 15 | BC MoTI 2019 |
| Canadá (Ontário) | MTO | 5 | — |
| México | SCT | 5 | NOM-004-SEDATU-2023, SCT 2018 |
| Honduras | SOPTRAVI | 4 | SOPTRAVI 1996 |
| Chile | REDEVU | 8 | MOP |
| Peru | DG-2018 | 9 | DG-2018 |
| Paraguai | AASHTO | 15 | MOPC 2019 |
| Brasil | DNIT | 9 | DNER 1999 |
| Espanha | Norma 3.1-IC | 7 | Norma 3.1-IC |
| França | — | — | Sétra 2006 |
| Itália | — | — | DM 2001 |
| Irlanda | DN-GEO-03060 | 6 | — |
| Países Baixos | CROW ¹ | 17 | — |
| Dinamarca | Vejregler | 13 | Vejregler 2023 |
| Suécia | VGU | 18 | VGU 2024 |
| Noruega | N100 | 6 | N-V120 |
| Islândia | Veghönnunarreglur | 9 | — |
| Finlândia | Väylävirasto | 6 | LO 30/2013 |
| Letônia | LVC | 11 | — |
| Lituânia | R 36-01 | 11 | — |
| Polônia | WR-D-31-1 | 9 | WR-D-24-2 |
| Tchéquia | Metodika 2015 | 4 | — |
| Eslováquia | SSC | 8 | — |
| Croácia | HC | 3 | — |
| Ucrânia | ГБН В.2.3-37641918-555 (HBN V.2.3-555) | 6 | — |
| Israel | הנחיות לתכנון רחובות בערים (Hanchayot) | 9 | Hanchayot 2020 |
| Armênia | ՀՀՇՆ 32-01 (HHShN 32-01) | 5 | HHShN 32-01 |
| China | JTG D20 | 3 | CJJ 37-2012 |
| Hong Kong | TPDM | 11 | — |
| Taiwan | 公路路線設計規範 (MOTC) | 6 | MOTC 2026 |
| Japão | 道路構造令 (Kozorei) | 4 | Kozorei |
| Coreia | 도로구조규칙 (Gujo Gyuchik) | 4 | Gujo Gyuchik |
| Laos | RDM | 4 | AASHTO |
| Indonésia | PDGJ | 16 | PDGJ 2021 |
| Austrália | Austroads | 12 | Austroads 2026, MRWA 2026 (Austrália Ocidental) |
| Nova Zelândia | RTS 18 | 4 | — |
| Serra Leoa | SLRA | 3 | — |
| Libéria | MPW | 2 | — |
| Gana | RDG | 7 | RDG 2023 |
| Nigéria | FMW | 4 | AASHTO |
| Sudão do Sul | MRB | 4 | MRB 2013 (estradas não pavimentadas) |
| Etiópia | ERA | 4 | ERA 2013 |
| Uganda | URDM | 6 | — |
| Quênia | RDM 1.3 | 9 | RDM 1.3 |
| Tanzânia | RGDM | 5 | RGDM 2011 |
| Malaui | LVRM | 3 | LVRM 2020 |
| Zâmbia | RDA | 5 | RDA 2019 |
| Moçambique | ANE | 4 | ANE 2019 |
| África do Sul | Red Book 2000 | 5 | Red Book 2000 |

¹ Medidas do pedido de um usuário. Por enquanto, cinco dos 17 veículos foram conferidos com os dados do CROW.

Outros 87 veículos têm os dados do fabricante: automóveis, furgões, ônibus, caminhões, motocicletas, veículos de emergência e máquinas.

## Como funciona

1. Escolha um veículo com **Biblioteca**, na guia **Steerline** da faixa de opções.
2. Clique no seu percurso sobre a planta: o ponto inicial, a direção e depois cada ponto seguinte. No modo livre, o veículo pode parar a cada clique e esterçar as rodas, e segue com o volante fixo até o clique seguinte; um caminho arrastado com o cursor é seguido tal como foi desenhado. Ctrl+Z desfaz o último clique, e o botão **Marcha à ré** alterna entre marcha para a frente e marcha à ré.
3. O Steerline desenha o arraste e varredura, os rastros das rodas e as silhuetas do veículo como entidades comuns do OCS, em camadas próprias.
4. Edite os pontos, simule a trajetória a uma velocidade ou veja-a em 3D. A trajetória fica salva no desenho.

O guia do usuário completo está em [docs/guide.md](../guide.md) (inglês) e em [docs/guia.md](../guia.md) (espanhol).

## Instalação

O Steerline requer o **OCS 2026.52** (API de plugins 81) no Windows, no Linux ou no macOS, em x86_64 ou ARM. Cada alteração é testada no Windows, no Linux e no macOS. Cada versão compila uma biblioteca para cada sistema e arquitetura, e testa cada uma antes de publicá-la. No próprio OCS, ele já foi usado no Windows x86_64 e no Linux; o macOS ainda não foi testado.

1. No OCS, abra o gerenciador de plugins: **Plugins** na página inicial, ou o comando `PLUGINS`.
2. Em **Adicionar do GitHub**, cole `https://github.com/jespinolao/steerline` e escolha **Adicionar repositório**.
3. Escolha **Instalar** no Steerline.
4. Reinicie o OCS. O Steerline aparece como uma guia própria da faixa de opções.

## Idiomas

O Steerline está em **onze idiomas** e usa o escolhido no OCS: espanhol, inglês, francês, alemão, italiano, chinês simplificado, japonês, coreano, português do Brasil, polonês ou finlandês. Com qualquer português, mostra o do Brasil; com qualquer outro idioma, inglês.

Em chinês, japonês e coreano, os textos que o Steerline desenha ficam em inglês, porque as fontes do desenho podem não ter os seus caracteres. O guia do usuário está em inglês, [docs/guide.md](../guide.md), e em espanhol, [docs/guia.md](../guia.md).

## Como contribuir

Fontes, correções, veículos novos e modelos 3D são bem-vindos, cada medida com a sua fonte publicada. O guia para contribuir está em inglês: [CONTRIBUTING.md](../../CONTRIBUTING.md).

## Apoie o projeto

Se o Steerline é útil no seu trabalho, você pode apoiar o seu desenvolvimento no [GitHub Sponsors](https://github.com/sponsors/jespinolao).

## Licença

GPL-3.0-only, como o `ocs_plugin_api`. Veja [`LICENSE`](../../LICENSE).

Os nomes de veículos e de fabricantes, e as cores dos modelos 3D, pertencem aos seus respectivos titulares; o Steerline não é afiliado a eles nem endossado por eles.
