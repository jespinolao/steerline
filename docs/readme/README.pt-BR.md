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
  <picture>
    <source media="(prefers-reduced-motion: reduce)" srcset="img/barrido-2d.png">
    <img src="img/barrido-2d.gif" alt="Um ônibus urbano de 12 m vira à esquerda em um cruzamento em T sobre uma planta de ruas. O Steerline desenha o seu arraste e varredura, os rastros das suas rodas e a sua silhueta no início e a cada clique." width="100%">
  </picture>
</p>

## Visão geral

O Steerline é um plugin nativo do [Open CAD Studio](https://www.opencadstudio.com) (OCS) que mostra como um veículo se move em um desenho. Conduza um ônibus, um caminhão ou uma máquina sobre a planta com alguns cliques, e o Steerline desenha o arraste e varredura da sua carroceria, os rastros das suas rodas e a sua silhueta, calculados com as dimensões reais do veículo. Ele foi feito para projetistas que precisam verificar se ônibus, caminhões e máquinas cabem em ruas, interseções, rampas e pátios.

## Destaques

- **Mais de 250 veículos**: veículos de projeto de normas publicadas (AASHTO, REDEVU, DG-2018, a Norma 3.1-IC da Espanha, o 道路構造令 do Japão (Kozorei), o 도로구조규칙 da Coreia (Gujo Gyuchik), a JTG D20 da China, o manual de projeto geométrico da SCT do México, o Manual de projeto geométrico de travessias urbanas do DNIT, o guia de veículos de projeto da Austroads, da Austrália, as trajetórias de giro da RTS 18 da Nova Zelândia, a VGU da Suécia, o guia de interseções da Väylävirasto, da Finlândia, a WR-D-31-1 da Polônia, a N100 da Noruega, a 公路路線設計規範 de Taiwan (MOTC), as Vejregler da Dinamarca, o suplemento da Colúmbia Britânica ao guia canadense da TAC (BC MoTI), o TPDM de Hong Kong e o RDM 1.3 do Quênia) e veículos comerciais, ônibus, caminhões e máquinas com os dados do fabricante, além dos seus **veículos personalizados**.
- **Cada medida tem a sua fonte**: cada valor diz de que documento vem.
- **Reboques e veículos articulados**: caminhões-tratores com semirreboque, combinações de dois semirreboques e ônibus articulados, com as posições que passam do limite de articulação em vermelho.
- **Direção traseira e articulação do chassi**: direção traseira em contrafase, direção somente traseira (empilhadeiras, reach stackers), carregadeiras e caminhões articulados no centro, motoniveladoras que esterçam as rodas dianteiras e articulam o chassi, e giro por deslizamento.
- **Modos de condução**: livre, arco de raio fixo e reto, para a frente ou em marcha à ré, além de gabaritos de giro e giros em esquina.
- **Simulação e perfil de velocidade**: simule uma trajetória com uma velocidade, um tempo de batente a batente do volante, superelevação e atrito transversal, e desenhe a velocidade de operação ao longo dela. O atrito transversal vem de uma tabela escolhida em cada desenho, baseada no Manual de Carreteras do MOP (Chile), em A Policy on Geometric Design of Highways and Streets da AASHTO, 2018 (EUA), na Norma 3.1-IC (Espanha), no DM 5 novembre 2001 (Itália), nos comentários do 道路構造令 (Kozorei, Japão) e do 도로구조규칙 (Gujo Gyuchik, Coreia), na CJJ 37-2012 (China), na NOM-004-SEDATU-2023 e no Manual de Proyecto Geométrico de Carreteras da SCT, 2018 (México), no Manual de Carreteras: Diseño Geométrico DG-2018 do MTC (Peru), no Manual de projeto geométrico de rodovias rurais do DNER, 1999 (Brasil), no Main Roads Supplement to the Austroads Guide to Road Design – Part 3: Geometric Design, 2026 (Austrália Ocidental), no Guide to Road Design Part 3: Geometric Design da Austroads, 2026 (Austrália), na VGU da Trafikverket, 2024 (Suécia), em Tien suuntauksen suunnittelu da Liikennevirasto, 2013 (Finlândia), na diretriz de vias urbanas WR-D-24-2, 2026 (Polônia), em Premisser for geometrisk utforming av veger (N-V120) da Statens vegvesen, 2022 (Noruega), na 公路路線設計規範 do MOTC, 2026 (Taiwan), nas Vejregler da Vejdirektoratet, 2023 (Dinamarca), no BC Supplement to TAC Geometric Design Guide, 2019 (Colúmbia Britânica, Canadá), no Road Design Manual RDM 1.3, 2025 (Quênia) ou, derivada dos seus raios mínimos, no Sétra 2006 (França).
- **Planta, vista lateral e 3D**: uma ficha do veículo com a sua planta, a sua vista lateral e as suas cotas, e modelos 3D ao longo da trajetória.
- **Unidades por desenho**: conforme o desenho ou escolhidas para ele entre as unidades que o OCS oferece (milímetros, centímetros, metros, quilômetros, polegadas, pés, milhas e jardas).

<p align="center">
  <picture>
    <source media="(prefers-reduced-motion: reduce)" srcset="img/barrido-3d.png">
    <img src="img/barrido-3d.gif" alt="O mesmo giro em 3D: o modelo do ônibus percorre a rua e deixa a sua faixa de arraste e varredura sobre a pista, e sobre o meio-fio no lado interno da esquina." width="100%">
  </picture>
</p>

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

O Steerline fala o idioma escolhido no OCS: espanhol, inglês, francês, alemão, italiano, chinês simplificado, japonês, coreano, português do Brasil, polonês ou finlandês. Qualquer português, inclusive o de Portugal, mostra o do Brasil; qualquer outro idioma, inclusive o chinês tradicional, mostra inglês. Em chinês, japonês e coreano, os textos que o Steerline desenha (a ficha do veículo, o perfil de velocidade e os rótulos dos gabaritos) ficam em inglês, porque as fontes do desenho podem não ter os seus caracteres; os nomes que você dá aos seus próprios veículos são desenhados como você os escreveu. Uma mudança de idioma chega ao Steerline sem reiniciar o OCS: desde o OCS 2026.49 (PR #3852 do OCS), o OCS reinicia os seus plugins com o novo idioma. O guia do usuário está em inglês, [docs/guide.md](../guide.md), e em espanhol, [docs/guia.md](../guia.md).

## Como contribuir

Fontes, correções, veículos novos e modelos 3D são bem-vindos, cada medida com a sua fonte publicada. O guia para contribuir está em inglês: [CONTRIBUTING.md](../../CONTRIBUTING.md).

## Apoie o projeto

Se o Steerline é útil no seu trabalho, você pode apoiar o seu desenvolvimento no [GitHub Sponsors](https://github.com/sponsors/jespinolao).

## Licença

GPL-3.0-only, como o `ocs_plugin_api`. Veja [`LICENSE`](../../LICENSE).

Os nomes de veículos e de fabricantes, e as cores dos modelos 3D, pertencem aos seus respectivos titulares; o Steerline não é afiliado a eles nem endossado por eles.
