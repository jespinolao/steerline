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
  Open CAD Studio용 차량 회전궤적 분석.
</p>

<p align="center">
  <picture>
    <source media="(prefers-reduced-motion: reduce)" srcset="img/barrido-2d.png">
    <img src="img/barrido-2d.gif" alt="12 m 시내버스가 도로 평면도의 T자형 교차로에서 좌회전합니다. Steerline은 휩쓸린 영역, 바퀴 궤적, 그리고 출발할 때와 클릭할 때마다의 차량 윤곽을 그립니다." width="100%">
  </picture>
</p>

## 개요

Steerline은 [Open CAD Studio](https://www.opencadstudio.com)(OCS)용 네이티브 플러그인으로, 도면 안에서 차량이 어떻게 움직이는지 보여 줍니다. 몇 번의 클릭으로 버스, 트럭, 작업 기계를 평면도 위에서 주행시키면, Steerline이 차량의 실제 치수로 계산하여 차체가 휩쓸고 지나가는 영역, 바퀴 궤적, 차량 윤곽을 그립니다. 버스, 트럭, 작업 기계가 도로, 교차로, 경사로, 작업장을 지날 수 있는지 확인해야 하는 설계자를 위해 만들었습니다.

## 주요 특징

- **250종이 넘는 차량**: 공표된 기준의 설계기준자동차(AASHTO, REDEVU, DG-2018, 스페인의 Norma 3.1-IC, 일본의 道路構造令(Kozorei), 한국의 도로구조규칙(Gujo Gyuchik), 중국의 JTG D20, 멕시코 SCT의 도로 기하구조 설계 매뉴얼, 브라질 DNIT의 도시 통과도로 설계 매뉴얼, 호주 Austroads의 설계기준자동차 지침, 뉴질랜드 RTS 18의 회전궤적, 스웨덴의 VGU, 핀란드 Väylävirasto의 평면교차로 지침, 폴란드의 WR-D-31-1, 노르웨이의 N100, 대만의 公路路線設計規範(MOTC), 덴마크의 Vejregler, 캐나다 브리티시컬럼비아주의 TAC 지침 보충서(BC MoTI), 홍콩의 TPDM, 케냐의 RDM 1.3)과 제작사 데이터를 쓴 시판 차량, 버스, 트럭, 작업 기계. 직접 만드는 **사용자 차량**도 쓸 수 있습니다.
- **모든 치수에 출처**: 각 값마다 그 값을 가져온 문서를 밝힙니다.
- **트레일러와 연결차량**: 세미트레일러, 더블 트레일러, 굴절버스를 지원하며, 굴절각의 한계를 넘는 자세는 빨간색으로 그립니다.
- **뒷바퀴 조향과 차체 굴절**: 역위상 뒷바퀴 조향, 뒷바퀴만의 조향(지게차, 리치 스태커), 중앙 굴절식 로더와 덤퍼, 앞바퀴를 조향하고 차체를 굴절시키는 모터 그레이더, 스키드 스티어.
- **주행 모드**: 자유, 고정 반경 원호, 직진을 전진 또는 후진으로 쓸 수 있으며, 표준 회전 템플릿과 코너 회전도 있습니다.
- **시뮬레이션과 속도 프로파일**: 속도, 조향 록투록 시간, 편경사, 횡방향미끄럼마찰계수를 주어 궤적을 시뮬레이션하고, 궤적을 따라 운영속도를 그립니다. 횡방향미끄럼마찰계수는 도면마다 고르는 표에서 가져옵니다. 이 표는 MOP의 Manual de Carreteras(칠레), AASHTO의 A Policy on Geometric Design of Highways and Streets, 2018(미국), Norma 3.1-IC(스페인), DM 5 novembre 2001(이탈리아), 일본 道路構造令(Kozorei)과 한국 도로구조규칙(Gujo Gyuchik)의 해설, CJJ 37-2012(중국), NOM-004-SEDATU-2023과 SCT의 Manual de Proyecto Geométrico de Carreteras, 2018(멕시코), MTC의 Manual de Carreteras: Diseño Geométrico DG-2018(페루), DNER의 Manual de projeto geométrico de rodovias rurais, 1999(브라질), Main Roads Supplement to the Austroads Guide to Road Design – Part 3: Geometric Design, 2026(서오스트레일리아주), Austroads의 Guide to Road Design Part 3: Geometric Design, 2026(오스트레일리아), Trafikverket의 VGU, 2024(스웨덴), Liikennevirasto의 Tien suuntauksen suunnittelu, 2013(핀란드), 가로 설계 지침 WR-D-24-2, 2026(폴란드), Statens vegvesen의 Premisser for geometrisk utforming av veger (N-V120), 2022(노르웨이), MOTC의 公路路線設計規範, 2026(대만), Vejdirektoratet의 Vejregler, 2023(덴마크), BC Supplement to TAC Geometric Design Guide, 2019(캐나다 브리티시컬럼비아주), Road Design Manual RDM 1.3, 2025(케냐), 또는 그 최소 곡선반경에서 유도한 Sétra 2006(프랑스)을 바탕으로 합니다.
- **평면도, 측면도, 3D**: 평면도, 측면도, 치수를 담은 차량 제원표와 궤적을 따라 배치하는 3D 모델.
- **도면별 단위**: 도면의 단위를 쓰거나, OCS가 제공하는 단위(밀리미터, 센티미터, 미터, 킬로미터, 인치, 피트, 마일, 야드) 가운데 도면마다 고를 수 있습니다.

<p align="center">
  <picture>
    <source media="(prefers-reduced-motion: reduce)" srcset="img/barrido-3d.png">
    <img src="img/barrido-3d.gif" alt="같은 회전의 3D 화면: 버스 모델이 도로를 지나가며 노면과 모퉁이 안쪽의 연석 위에 휩쓸린 띠를 남깁니다." width="100%">
  </picture>
</p>

## 사용 방법

1. **Steerline** 리본 탭의 **라이브러리**에서 차량을 고릅니다.
2. 평면도에서 경로를 클릭합니다. 시작점, 방향, 그다음 각 점입니다. 자유 모드에서는 차량이 클릭할 때마다 멈춰서 바퀴를 돌릴 수 있고, 그다음 핸들을 고정한 채 다음 클릭까지 주행합니다. 커서로 끌어 그린 경로는 그린 대로 따라갑니다. Ctrl+Z는 마지막 클릭을 취소하고, **후진** 버튼은 전진과 후진을 전환합니다.
3. Steerline은 휩쓸린 영역, 바퀴 궤적, 차량 윤곽을 전용 레이어에 일반 OCS 엔터티로 그립니다.
4. 점을 편집하거나, 어떤 속도로 궤적을 시뮬레이션하거나, 3D로 볼 수 있습니다. 궤적은 도면에 저장됩니다.

전체 사용자 가이드는 [docs/guide.md](../guide.md)(영어)와 [docs/guia.md](../guia.md)(스페인어)에 있습니다.

## 설치

Steerline에는 Windows, Linux, macOS(x86_64 또는 ARM)의 **OCS 2026.52**(플러그인 API 81)가 필요합니다. 모든 변경은 Windows, Linux, macOS에서 테스트합니다. 각 릴리스는 시스템과 아키텍처마다 라이브러리를 빌드하고, 배포하기 전에 각각을 테스트합니다. OCS에서는 Windows x86_64와 Linux에서 사용되었으며, macOS에서는 아직 사용해 보지 않았습니다.

1. OCS에서 플러그인 관리자를 엽니다. 시작 페이지의 **플러그인** 또는 `PLUGINS` 명령입니다.
2. **GitHub에서 추가** 아래의 입력란에 `https://github.com/jespinolao/steerline`을 붙여 넣고 **저장소 추가**를 선택합니다.
3. 목록에서 Steerline의 **설치**를 선택합니다.
4. OCS를 다시 시작합니다. Steerline은 별도의 리본 탭으로 나타납니다.

## 언어

Steerline은 OCS에서 선택한 언어로 표시됩니다. 스페인어, 영어, 프랑스어, 독일어, 이탈리아어, 중국어(간체), 일본어, 한국어, 브라질 포르투갈어, 폴란드어, 핀란드어입니다. 포르투갈어는 유럽 포르투갈어를 포함해 브라질 포르투갈어로 표시됩니다. 그 밖의 언어는 중국어(번체)를 포함해 영어로 표시됩니다. 중국어, 일본어, 한국어에서는 Steerline이 도면에 그리는 글자(차량 제원표, 속도 프로파일, 템플릿 표기)가 영어로 그려집니다. 도면 글꼴에 이 언어들의 글자가 없을 수 있기 때문입니다. 다만 직접 만든 차량에 붙인 이름은 입력한 그대로 그려집니다. 언어를 바꾸면 OCS를 다시 시작하지 않아도 Steerline에 반영됩니다. OCS 2026.49(OCS PR #3852)부터 OCS가 새 언어로 플러그인을 다시 시작하기 때문입니다. 사용자 가이드는 영어판 [docs/guide.md](../guide.md)와 스페인어판 [docs/guia.md](../guia.md)가 있습니다.

## 기여

출처, 수정, 새 차량과 3D 모델을 환영합니다. 모든 치수에는 공표된 출처가 있어야 합니다. 기여 안내는 영어로 되어 있습니다: [CONTRIBUTING.md](../../CONTRIBUTING.md).

## 후원

Steerline이 업무에 도움이 된다면 [GitHub Sponsors](https://github.com/sponsors/jespinolao)에서 개발을 후원할 수 있습니다.

## 라이선스

`ocs_plugin_api`와 같이 GPL-3.0-only입니다. [`LICENSE`](../../LICENSE)를 참조하세요.

차량과 제작사의 이름, 그리고 3D 모델의 색상은 각 소유자의 것입니다. Steerline은 이들과 제휴하지 않았으며 이들의 승인도 받지 않았습니다.
