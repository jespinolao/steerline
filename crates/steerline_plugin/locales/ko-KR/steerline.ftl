# Steerline 한국어 카탈로그. 원문인 스페인어 카탈로그(es-ES)에서 번역했다.
# Steerline에 없는 언어는 Open CAD Studio와 마찬가지로 영어로 표시한다.
#
# 키("="의 왼쪽)는 번역하지 않는다. 명령 이름(STLN …), 레이어 이름
# (STEERLINE-…), 레코드 이름도 번역하지 않는다. { $value }는 모두 같은
# 이름 그대로 둔다. 숫자는 소수점을 써서 이미 적힌 채로 들어온다.
#
# 도면에 그리는 글자(제원표, 속도 프로파일, 템플릿 표기)는 영어로 그린다.
# 도면 글꼴에 한글 글자가 있다고 장담할 수 없기 때문이다.
#
# 용어: 차량 치수는 자동차 및 자동차부품의 성능과 기준에 관한 규칙과 그
# 시행세칙의 용어를 따른다: 최소회전반경, 축간거리, 윤거, 오버행(규칙의
# 표기는 오우버행), 조향각도. 도로 용어는 도로의 구조·시설 기준에 관한
# 규칙과 그 해설을 따른다: 설계기준자동차, 회전궤적, 편경사,
# 횡방향미끄럼마찰계수. 변수 뒤에는 받침에 따라 바뀌는 조사를 붙이지
# 않는다.

## 플러그인

plugin =
    .description = 차량 회전궤적: 버스와 트럭이 회전할 때 평면도 위에서 휩쓸고 지나가는 영역.

## 공통 텍스트

common =
    .ok = 확인
    .close = 닫기
    .cancel = 취소
    .point-not-valid = 점이 올바르지 않습니다.
    .pick-an-entity = 궤적의 엔터티를 선택하세요.
    .pick-the-path = 궤적 선택:

## 리본: 그룹과 버튼. 줄바꿈으로 레이블을 두 줄로 나눈다.

ribbon =
    .vehicle = 차량
    .library = 라이브러리
    .create-vehicle =
        차량
        만들기
    .path = 궤적
    .drive = 주행
    .follow =
        선 따라
        주행
    .continue = 계속
    .continue-as-new = 새 궤적으로 계속
    .copy-and-continue = 복사 후 계속
    .corner = 코너
    .free = 자유
    .straight = 직진
    .arc = 원호
    .reverse = 후진
    .edit = 편집
    .remove-segment = 구간 삭제
    .change-vehicle =
        차량
        변경
    .uncouple = 연결 분리
    .couple = 연결
    .sheet = 제원표
    .simulate = 시뮬레이션
    .profile = 속도 프로파일
    .clearance = 충돌 검사
    .view-3d = 3D 보기
    .delete = 삭제
    .settings = 설정
    .commands = 명령

## 명령줄

commands =
    .extra-word = 불필요한 단어: "{ $word }".
    .unknown = 알 수 없는 명령: { $command }.
    .action = 동작 <DRIVE>:
    .vehicle-id = 차량 ID <없음>:

## "Steerline 명령" 대화상자(STLN COMMANDS): 각 명령이 하는 일을 한 줄로.
## 명령은 플러그인이 붙이며 번역하지 않는다.

help =
    .ask = 동작을 묻습니다. Enter를 누르면 주행합니다.
    .drive = 현재 차량을 평면도 위에서 주행시킵니다.
    .follow = 현재 차량을 이미 그려진 선을 따라 주행시킵니다.
    .continue = 궤적을 끝난 지점부터 이어 갑니다.
    .continue-new = 다른 궤적의 끝에서 새 궤적을 만듭니다. 원래 궤적은 그대로입니다.
    .copy = 궤적을 복제하고 복사본을 이어 갑니다.
    .edit = 궤적의 클릭 지점을 수정합니다.
    .remove-segment = 그린 궤적의 마지막 구간을 삭제합니다.
    .change-vehicle = 지정한 차량 또는 라이브러리의 차량으로 궤적을 다시 만듭니다.
    .uncouple = 트레일러를 한 점에 두고 견인자동차만으로 계속 갑니다.
    .couple = 연결 분리한 궤적에 트레일러를 다시 연결합니다.
    .free = 기본 모드: 차량이 커서를 따라갑니다.
    .straight = 주행 중 각 점에서 현재 방향을 유지합니다.
    .arc = 반경이 고정된 원호. 점이 각도를 정합니다.
    .reverse = 주행 중 후진과 전진을 전환합니다.
    .steering = 고급 설정: 자유·원호 모드의 회전반경.
    .sheet = 궤적 옆에 차량 제원표를 그립니다.
    .simulate = 속도를 주어 궤적을 시뮬레이션하고 위에 그립니다.
    .profile = 궤적을 따른 운영속도.
    .clearance = 궤적이 연석이나 장애물에 닿는 곳을 표시합니다.
    .view-3d = 궤적 위의 3D 차량을 표시하거나 숨깁니다.
    .template = 차량의 표준 회전. 각 반경을 표기합니다.
    .corner = 임의 각도의 회전. 진입, 진출과 표기를 포함합니다.
    .style = 궤적의 색상, 선종류, 선가중치, 채우기.
    .delete = 그린 궤적을 삭제합니다.
    .library = 차량 목록을 보거나 현재 차량을 정합니다.
    .custom = 지정한 차량 또는 현재 차량으로 사용자 차량을 정의합니다.
    .settings = 도면 단위, 횡방향미끄럼마찰계수 기준, 궤적 스타일.
    .commands = 이 명령들을 나열합니다.

commands-dialog =
    .title = Steerline 명령
    .prompt = "Steerline 명령" 대화상자를 닫으세요:

## 현재 차량과 진행 중인 주행

steerline =
    .no-drive = 진행 중인 주행이 없습니다.
    .other-drawing = 그 주행은 다른 도면에서 진행 중이었습니다.
    .not-found-with-rejected = { $error } 거부된 사용자 차량: { $reasons }
    .no-such-vehicle = id가 "{ $id }"인 차량이 없습니다.
    .rejected = 사용자 차량 거부: { $reason }
    .current-vehicle-missing = 현재 차량("{ $id }")을 찾을 수 없습니다.

## STLN FINISH

mailbox =
    .nothing = Steerline에서 마칠 작업이 없습니다.
    .superseded = 아무것도 그리지 않았습니다: 다른 명령이 먼저 시작되었습니다.
    .other-drawing = 아무것도 그리지 않았습니다: 궤적이 다른 도면에 있었습니다.

## 세션 사이에 기억하는 내용

remember =
    .not-saved = 현재 차량을 { $path }에 저장하지 못했습니다.

## 도면 단위: OCS의 이름(ko-KR 카탈로그). 마일은 마일로 쓴다.

units =
    .from-drawing = 도면 설정 사용
    .millimeters = 밀리미터
    .centimeters = 센티미터
    .meters = 미터
    .kilometers = 킬로미터
    .inches = 인치
    .feet = 피트
    .miles = 마일
    .yards = 야드

## 저장한 레코드(설정 또는 스타일)를 읽을 수 없는 이유

record =
    .unknown-format = 형식을 알 수 없습니다
    .cut-or-invalid = 텍스트가 잘렸거나 올바르지 않습니다
    .newer = 더 새로운 Steerline으로 저장되었습니다(형식 { $version }, 이 버전은 { $known }까지 읽습니다)
    .missing-data = 값이 없거나 예상한 형식이 아닙니다
    .no-version = 버전이 적혀 있지 않습니다

## 유닛 높이의 출처

height =
    .published = 제작사
    .design = 기준
    .reference = 참고
    .declared = 사용자 입력
    .no-source = 출처 없음

## STLN SETTINGS와 STLN STYLE: 대화상자와 그 세 부분

settings =
    .title = Steerline 설정
    .units = 단위
    .drawing-units = 도면 단위:
    .standard = 기준
    .side-friction-table = 횡방향미끄럼마찰계수 표:
    .style = 스타일
    .prompt = "Steerline 설정" 대화상자를 완료하세요:

## 횡방향미끄럼마찰계수의 기준: 설정 목록의 이름, 대화상자 주석·제원표·
## 속도 프로파일의 짧은 이름, 그리고 더 새로운 버전으로 저장된 표의 오류.
## 기준의 이름은 번역하지 않는다.

standard =
    .mop = MOP (칠레)
    .aashto = AASHTO (미국)
    .es-3-1-ic = Norma 3.1-IC (스페인)
    .fr-setra-2006 = Sétra 2006, confort (프랑스)
    .it-dm-2001-extraurbane = DM 2001 extraurbane (이탈리아)
    .it-dm-2001-urbane = DM 2001 urbane (이탈리아)
    .jp-kozorei = Kozorei (일본)
    .kr-gujo = Gujo Gyuchik (한국)
    .cn-cjj-37 = CJJ 37-2012 (중국)
    .mx-nom-004 = NOM-004-SEDATU-2023 (멕시코)
    .mx-sct-2018 = SCT 2018, intersecciones (멕시코)
    .pe-dg-2018 = DG-2018 (페루)
    .br-dner-1999 = DNER 1999 (브라질)
    .au-mrwa-2026 = MRWA 2026 (서오스트레일리아주)
    .au-austroads-2026 = Austroads 2026 (오스트레일리아)
    .se-vgu-2024 = VGU 2024 (스웨덴)
    .fi-lo-30 = LO 30/2013 (핀란드)
    .pl-wr-d-24 = WR-D-24-2 (폴란드)
    .no-v120 = N-V120 (노르웨이)
    .tw-motc-2026 = MOTC 2026 (대만)
    .dk-vejregler-2023 = Vejregler 2023 (덴마크)
    .ca-bc-moti-2019 = BC MoTI 2019 (캐나다)
    .ke-rdm-2025 = RDM 1.3 (케냐)
    .py-mopc-2019 = MOPC 2019 (파라과이)
    .id-pdgj-2021 = PDGJ 2021 (인도네시아)
    .il-hanchayot-2020 = Hanchayot 2020 (이스라엘)
    .za-red-book-2000 = Red Book 2000 (남아프리카공화국)
    .gh-rdg-2023 = RDG 2023 (가나)
    .hn-soptravi-1996 = SOPTRAVI 1996 (온두라스)
    .am-hhshn-2022 = HHShN 32-01 (아르메니아)
    .mz-ane-2019 = ANE 2019 (모잠비크)
    .us-ca-hdm-2023 = HDM 2023 (캘리포니아주)
    .tz-rgdm-2011 = RGDM 2011 (탄자니아)
    .zm-rda-2019 = RDA 2019 (잠비아)
    .mw-lvrm-2020 = LVRM 2020 (말라위)
    .et-era-2013 = ERA 2013 (에티오피아)
    .ss-mrb-2013 = MRB 2013 비포장 (남수단)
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
    .ss-mrb-2013-short = MRB 2013 비포장
    .newer = 도면의 횡방향미끄럼마찰계수 표가 더 새로운 Steerline으로 저장되었습니다.

## STLN LIBRARY: 차량 라이브러리 대화상자

library =
    .title = 차량 라이브러리 — 현재 차량 선택
    .change-title = 차량 라이브러리 — 차량 변경
    .select = 차량 선택
    .prompt = 대화상자에서 차량을 선택하세요:
    .no-vehicles = 사용할 수 있는 차량이 없습니다.
    .category = 범주 / 기준
    .vehicle = 차량
    .view = 보기
    .view-side = 측면
    .view-plan = 평면
    .view-3d = 3D
    .dimensions = 치수
    .turning-and-configuration = 회전과 구성
    .overall-length = 전체 길이
    .width = 너비
    .max-width = 최대 너비
    .wheelbase = 축간거리
    .wheelbase-unit-1 = 축간거리 · 유닛 1
    .front-overhang = 앞 오버행
    .front-overhang-unit-1 = 앞 오버행 · 유닛 1
    .rear-overhang = 뒤 오버행
    .rear-overhang-unit-1 = 뒤 오버행 · 유닛 1
    .overall-height = 전체 높이
    .height-of-unit = 높이 · 유닛 { $unit }
    .no-data = 데이터 없음
    .min-front-axle-radius = 앞차축 중심의 최소 반경
    .outer-tyre-radius = 바깥쪽 앞 타이어 외측까지의 반경
    .max-steer = 최대 조향각도
    .steering = 조향 방식
    .rear-only = 뒤차축만
    .skid-steer = 스키드 스티어
    .articulated = 중앙 굴절식
    .front-steer-articulated = 앞바퀴 조향과 굴절
    .outer-front-wheel-radius = 바깥쪽 앞바퀴 중심까지의 반경
    .rear-lock = 뒷바퀴 최대 조향각도
    .max-articulation = 최대 굴절각
    .variant = 사양
    .market = 시장

## 라이브러리: 목록의 범주. "시판": 판매 중인 차량으로, 제작사의 데이터를
## 쓴다.

category =
    .all = 모든 범주
    .redevu = 칠레 — REDEVU
    .red-urban = 칠레 — RED 시내버스
    .aashto = AASHTO
    .dg2018 = DG-2018
    .es-3-1-ic = 스페인 — 3.1-IC
    .jp-kozorei = 일본 — Kozorei
    .kr-gujo = 한국 — Gujo Gyuchik
    .cn-jtg-d20 = 중국 — JTG D20
    .mx-sct = 멕시코 — SCT
    .br-dnit = 브라질 — DNIT
    .au-austroads = 호주 — Austroads
    .nz-rts18 = 뉴질랜드 — RTS 18
    .se-vgu = 스웨덴 — VGU
    .fi-vayla = 핀란드 — Väylävirasto
    .pl-wrd31 = 폴란드 — WR-D-31-1
    .no-n100 = 노르웨이 — N100
    .tw-motc = 대만 — MOTC
    .dk-vejregler = 덴마크 — Vejregler
    .ca-bc-moti = 캐나다 (브리티시컬럼비아주) — BC MoTI
    .hk-tpdm = 홍콩 — TPDM
    .ke-rdm = 케냐 — RDM 1.3
    .nl-crow = 네덜란드 — CROW
    .ss-mrb = 남수단 — MRB
    .lr-mpw = 라이베리아 — MPW
    .sl-slra = 시에라리온 — SLRA
    .ug-urdm = 우간다 — URDM
    .et-era = 에티오피아 — ERA
    .lt-r3601 = 리투아니아 — R 36-01
    .la-rdm = 라오스 — RDM
    .mw-lvrm = 말라위 — LVRM
    .ng-fmw = 나이지리아 — FMW
    .zm-rda = 잠비아 — RDA
    .tz-rgdm = 탄자니아 — RGDM
    .ca-on-mto = 캐나다 (온타리오주) — MTO
    .ca-ab-hgdg = 캐나다 (앨버타주) — HGDG
    .us-ca-hdm = 미국 (캘리포니아주) — HDM
    .ua-hbn = 우크라이나 — HBN V.2.3-555
    .mz-ane = 모잠비크 — ANE
    .am-hhshn = 아르메니아 — HHShN 32-01
    .hr-hc = 크로아티아 — HC
    .hn-soptravi = 온두라스 — SOPTRAVI
    .gh-rdg = 가나 — RDG
    .is-vhr = 아이슬란드 — Veghönnunarreglur
    .sk-ssc = 슬로바키아 — SSC
    .cz-metodika = 체코 — Metodika 2015
    .za-redbook = 남아프리카공화국 — Red Book 2000
    .il-hanchayot = 이스라엘 — Hanchayot
    .lv-lvc = 라트비아 — LVC
    .ie-dngeo = 아일랜드 — DN-GEO-03060
    .id-pdgj = 인도네시아 — PDGJ
    .car = 시판 — 승용차 / 세단
    .suv = 시판 — SUV
    .pickup = 시판 — 픽업
    .van = 시판 — 밴
    .truck = 시판 — 트럭
    .tractor = 시판 — 견인자동차
    .bus = 시판 — 버스
    .motorcycle = 시판 — 이륜자동차
    .cycles = 시판 — 자전거
    .commercial = 시판 차량
    .emergency = 특수 — 긴급자동차
    .fire = 특수 — 소방
    .port = 특수 — 항만
    .heavy-haulage = 특수 — 중량물 운송
    .mining = 특수 — 광산
    .mobile-crane = 특수 — 이동식 크레인
    .construction = 특수 — 건설기계
    .custom = 사용자 차량

## 차량 이름: 차량 id마다 `vehicle`의 속성 하나(스페인어는 각 차량 파일의
## 이름을 읽는다). 트레일러를 뗀 차량에는 이 표시가 붙는다.

names =
    .uncoupled = { $name } (트레일러 없음)

## 수록 차량, id 순. 기준과 제작사의 이름은 그대로 두고, 모델 이름은
## 제작사의 표기를 따른다. 괄호 안의 설명은 번역하며, 그 안의 시장은
## `market`의 것과 같아야 한다(라이브러리는 시장을 따로 보여 준다). 이름의
## 괄호는 반각이며 앞에 빈칸을 둔다. 소수는 소수점으로 쓴다.

vehicle =
    .aashto-a-bus = 굴절버스 A-BUS 18.29 m (AASHTO)
    .aashto-bus-12 = 시외버스 BUS-12 12.36 m (AASHTO)
    .aashto-bus-14 = 시외버스 BUS-14 13.86 m (AASHTO)
    .aashto-city-bus = 시내버스 CITY-BUS 12.19 m (AASHTO)
    .aashto-mh = 캠핑용자동차 MH 9.15 m (AASHTO)
    .aashto-mh-b = 캠핑용자동차와 보트 트레일러 MH/B 16.16 m (AASHTO)
    .aashto-p = 승용차 P 5.79 m (AASHTO)
    .aashto-p-b = 승용차와 보트 트레일러 P/B 12.80 m (AASHTO)
    .aashto-p-t = 승용차와 캠핑용트레일러 P/T 14.84 m (AASHTO)
    .aashto-s-bus-11 = 통학버스 S-BUS-11 10.91 m (AASHTO)
    .aashto-s-bus-12 = 통학버스 S-BUS-12 12.19 m (AASHTO)
    .aashto-su-12 = 3축 트럭 SU-12 12.04 m (AASHTO)
    .aashto-su-9 = 2축 트럭 SU-9 9.14 m (AASHTO)
    .aashto-wb-12 = 세미트레일러 WB-12 13.87 m (AASHTO)
    .aashto-wb-19 = 세미트레일러 WB-19 21.03 m (AASHTO)
    .aashto-wb-20 = 세미트레일러 WB-20 22.40 m (AASHTO)
    .aashto-wb-20d = 더블 트레일러 WB-20D 22.04 m (AASHTO)
    .aashto-wb-28d = Rocky Mountain 더블 트레일러 WB-28D 29.67 m (AASHTO)
    .aashto-wb-33d = Turnpike 더블 트레일러 WB-33D 34.75 m (AASHTO)
    .am-hhshn-automovil = 승용차 4.90 m (HHShN 32-01)
    .am-hhshn-bus = 3축 버스 15.00 m (HHShN 32-01)
    .am-hhshn-camion = 트럭 12.00 m (HHShN 32-01)
    .am-hhshn-camion-remolque = 풀트레일러 연결자동차 19.80 m (HHShN 32-01)
    .am-hhshn-semirremolque = 세미트레일러 16.50 m (HHShN 32-01)
    .au-austroads-automovil = 승용차 5.20 m (Austroads)
    .au-austroads-automovil-remolque = 승용차와 트레일러 17.60 m (Austroads)
    .au-austroads-bitren-25 = B형 더블 트레일러 25.00 m (Austroads)
    .au-austroads-bitren-26 = B형 더블 트레일러 26.00 m (Austroads)
    .au-austroads-bus-articulado = 굴절버스 19.00 m (Austroads)
    .au-austroads-bus-rigido-largo = 긴 버스 14.50 m (Austroads)
    .au-austroads-camion-bus-rigido = 단일 트럭 또는 버스 12.50 m (Austroads)
    .au-austroads-semirremolque = 세미트레일러 19.00 m (Austroads)
    .au-austroads-semirremolque-largo = 긴 세미트레일러 25.00 m (Austroads)
    .au-austroads-tren-tipo-1 = I형 로드 트레인 36.20 m (Austroads)
    .au-austroads-tritren = B형 트리플 트레일러 35.40 m (Austroads)
    .au-austroads-vehiculo-servicio = 서비스 차량 8.80 m (Austroads)
    .br-dnit-bt7 = 7축 더블 트레일러 BT7 19.80 m (DNIT)
    .br-dnit-bt9 = 9축 더블 트레일러 BT9 25.00 m (DNIT)
    .br-dnit-btl = 긴 9축 더블 트레일러 BTL 30.00 m (DNIT)
    .br-dnit-ca = 세미트레일러 CA 18.60 m (DNIT)
    .br-dnit-cg = 차량 운반 세미트레일러 CG 22.40 m (DNIT)
    .br-dnit-co = 일반 트럭 또는 버스 CO 9.10 m (DNIT)
    .br-dnit-o = 긴 시내버스 O 12.20 m (DNIT)
    .br-dnit-or = 시외버스 OR 14.00 m (DNIT)
    .br-dnit-vp = 소형차량 VP 5.80 m (DNIT)
    .ca-ab-hgdg-automovil = 승용차 P 5.80 m (HGDG)
    .ca-ab-hgdg-automovil-casa-rodante = 승용차와 캠핑용트레일러 Pt 14.90 m (HGDG)
    .ca-ab-hgdg-bitren-wb23 = B형 더블 트레일러 WB-23 25.00 m (HGDG)
    .ca-ab-hgdg-bus-articulado = 굴절버스 A-BUS 18.40 m (HGDG)
    .ca-ab-hgdg-bus-interurbano = 시외버스 I-BUS 12.20 m (HGDG)
    .ca-ab-hgdg-bus-urbano = 시내버스 BUS 12.10 m (HGDG)
    .ca-ab-hgdg-camion = 2축 트럭 SU9 9.10 m (HGDG)
    .ca-ab-hgdg-doble-wb28 = Rocky Mountain 더블 트레일러 WB-28 31.00 m (HGDG)
    .ca-ab-hgdg-doble-wb36 = Turnpike 더블 트레일러 WB-36 38.00 m (HGDG)
    .ca-ab-hgdg-semirremolque-wb12 = 세미트레일러 WB-12 15.20 m (HGDG)
    .ca-ab-hgdg-semirremolque-wb15 = 세미트레일러 WB-15 16.70 m (HGDG)
    .ca-ab-hgdg-semirremolque-wb17 = 세미트레일러 WB-17 19.50 m (HGDG)
    .ca-ab-hgdg-semirremolque-wb21 = 세미트레일러 WB-21 25.00 m (HGDG)
    .ca-ab-hgdg-tracto-maderero = jeep 돌리와 폴 트레일러를 단 목재 운반 견인자동차 LOG 30.50 m (HGDG)
    .ca-ab-hgdg-triple-wb33 = 트리플 트레일러 WB-33 35.00 m (HGDG)
    .ca-bc-camion-maderero = 목재 운반 풀트레일러 연결자동차 LG3 21.78 m (BC MoTI)
    .ca-bc-doble-rmd31 = Rocky Mountain 더블 트레일러 RMD31 31.00 m (BC MoTI)
    .ca-bc-doble-rmd32 = Rocky Mountain 더블 트레일러 RMD32 32.00 m (BC MoTI)
    .ca-bc-doble-tpd41 = Turnpike 더블 트레일러 TPD41 40.97 m (BC MoTI)
    .ca-bc-semirremolque-wb15 = 세미트레일러 WB-15 19.55 m (BC MoTI)
    .ca-bc-semirremolque-wb24 = 세미트레일러 WB-24 34.70 m (BC MoTI)
    .ca-bc-tracto-maderero = jeep 돌리와 폴 트레일러를 단 목재 운반 견인자동차 LG5 22.67 m (BC MoTI)
    .ca-on-mto-bus = 시외버스 B-12 12.20 m (MTO)
    .ca-on-mto-doble-lcv = Turnpike 더블 트레일러 LCV 40.00 m (MTO)
    .ca-on-mto-semirremolque-wb15 = 세미트레일러 WB-15 16.80 m (MTO)
    .ca-on-mto-semirremolque-wb175 = 세미트레일러 WB-17.5 19.50 m (MTO)
    .ca-on-mto-semirremolque-wb205 = 세미트레일러 WB-20.5 22.30 m (MTO)
    .cn-jtg-d20-bus-articulado = 굴절버스 18.00 m (JTG D20)
    .cn-jtg-d20-camion = 트럭 12.00 m (JTG D20)
    .cn-jtg-d20-turismo = 승용차 6.00 m (JTG D20)
    .cz-metodika-automovil = 승용차 O1 4.74 m (Metodika 2015)
    .cz-metodika-bus-3-ejes = 3축 버스 BUS15 14.95 m (Metodika 2015)
    .cz-metodika-camion = 트럭 N2 10.10 m (Metodika 2015)
    .cz-metodika-semirremolque = 세미트레일러 NS 16.50 m (Metodika 2015)
    .dg2018-b2 = 2축 버스 B2 13.20 m (DG-2018)
    .dg2018-b3-1 = 3축 버스 B3-1 14.00 m (DG-2018)
    .dg2018-b4-1 = 4축 버스 B4-1 15.00 m (DG-2018)
    .dg2018-ba-1 = 굴절버스 BA-1 18.30 m (DG-2018)
    .dg2018-c2r1 = 풀트레일러 연결자동차 C2R1 23.00 m (DG-2018)
    .dg2018-t2s1 = 세미트레일러 T2S1 20.50 m (DG-2018)
    .dg2018-t3s2s1s2 = 더블 트레일러 T3S2S1S2 23.00 m (DG-2018)
    .dg2018-t3s2s2 = 더블 트레일러 T3S2S2 23.00 m (DG-2018)
    .dg2018-t3s3 = 세미트레일러 T3S3 20.50 m (DG-2018)
    .dk-vr-automovil = 승용차 4.80 m (Vejregler)
    .dk-vr-bus-12 = 버스 12.00 m (Vejregler)
    .dk-vr-bus-13 = 3축 버스 13.70 m (Vejregler)
    .dk-vr-bus-15 = 3축 버스 15.00 m (Vejregler)
    .dk-vr-bus-biarticulado = 이중 굴절버스 25.00 m (Vejregler)
    .dk-vr-camion = 트럭 12.00 m (Vejregler)
    .dk-vr-camion-recolector = 쓰레기 수거차 9.62 m (Vejregler)
    .dk-vr-camion-remolque = 풀트레일러 연결자동차 18.75 m (Vejregler)
    .dk-vr-casa-rodante = 캠핑용자동차 7.50 m (Vejregler)
    .dk-vr-semirremolque = 세미트레일러 16.50 m (Vejregler)
    .dk-vr-tractor-barredor = 청소용 트랙터와 트레일러 6.86 m (Vejregler)
    .dk-vr-transporte-especial = 특수 세미트레일러 22.00 m (Vejregler)
    .dk-vr-tren-modular = 모듈형 B형 더블 트레일러 25.18 m (Vejregler)
    .es31ic-autobus-articulado = 굴절버스 18.75 m (3.1-IC)
    .es31ic-autobus-rigido = 3축 버스 15.00 m (3.1-IC)
    .es31ic-camion-ligero = 경량 트럭 10.55 m (3.1-IC)
    .es31ic-furgon = 밴 6.35 m (3.1-IC)
    .es31ic-tren-de-carretera = 풀트레일러 연결자동차 18.75 m (3.1-IC)
    .es31ic-turismo = 승용차 4.80 m (3.1-IC)
    .es31ic-vehiculo-articulado = 세미트레일러 16.50 m (3.1-IC)
    .et-era-bus = 버스 DV3 12.10 m (ERA)
    .et-era-camion = 트럭 DV2 11.00 m (ERA)
    .et-era-semirremolque = 세미트레일러 DV4 15.00 m (ERA)
    .et-era-utilitario = 사륜구동 다목적차 DV1 5.80 m (ERA)
    .fi-vayla-automovil = 승용차 5.00 m (Väylävirasto)
    .fi-vayla-bus = 버스 13.50 m (Väylävirasto)
    .fi-vayla-camion = 트럭 8.00 m (Väylävirasto)
    .fi-vayla-camion-remolque = 풀트레일러 연결자동차 30.60 m (Väylävirasto)
    .fi-vayla-semirremolque-remolque = 더블 트레일러 34.50 m (Väylävirasto)
    .fi-vayla-tren-modular = 모듈형 풀트레일러 연결자동차 25.25 m (Väylävirasto)
    .ficha-ambulancia-sprinter-419 = Mercedes-Benz Sprinter 419 CDI · 구급차 L3H2 (국제)
    .ficha-automovil-toyota-auris = Toyota Auris T2 · 15인치 휠 (영국)
    .ficha-automovil-toyota-aygo-x = Toyota Aygo X 1.0 · 17인치 휠 (영국)
    .ficha-automovil-toyota-corolla-hatch-2023 = Toyota Corolla Hatchback 2023 · 16인치 휠 (영국)
    .ficha-automovil-toyota-corolla-touring-2023 = Toyota Corolla Touring Sports 2023 · 16인치 휠 (영국)
    .ficha-automovil-toyota-gt86-2017 = Toyota GT86 2017 · 17인치 휠 (유럽)
    .ficha-automovil-toyota-prius-2021 = Toyota Prius 2021 · 15인치 휠 (영국)
    .ficha-automovil-toyota-yaris-2022 = Toyota Yaris Hybrid 2022 · 16인치 휠 (영국)
    .ficha-barredora-schmidt-swingo-200 = Schmidt Swingo 200+ · 브러시 2개 (국제)
    .ficha-bicicleta = 자전거
    .ficha-bomberos-rosenbauer-l32a-xs = Rosenbauer L32A-XS · 32 m 사다리, MB Econic 2635 L 6×2/4 ENA 섀시 (국제)
    .ficha-bomberos-unimog-u5023-varus = Mercedes-Benz Unimog U 5023 · Schlingmann VARUS TLF-W (오버행 추정)
    .ficha-bus-alexander-dennis-enviro200-108 = Alexander Dennis Enviro200 · 10.8 m (영국)
    .ficha-bus-alexander-dennis-enviro200-89 = Alexander Dennis Enviro200 · 8.9 m (영국)
    .ficha-bus-alexander-dennis-enviro400-115 = Alexander Dennis Enviro400 · 2층 11.5 m (영국)
    .ficha-bus-alexander-dennis-enviro400ev = Alexander Dennis Enviro400EV · 2층 11.1 m (영국)
    .ficha-bus-alexander-dennis-enviro400ev-londres = Alexander Dennis Enviro400EV · 2층 10.5 m, 런던 (영국)
    .ficha-bus-bluebus-12 = Bluebus 12 m (프랑스)
    .ficha-bus-eletra-basico-piso-alto = Eletra e-Bus Básico Piso Alto (브라질)
    .ficha-bus-eletra-basico-piso-baixo = Eletra e-Bus Básico Piso Baixo (브라질)
    .ficha-bus-eletra-escolar = Eletra e-Bus Escolar (브라질)
    .ficha-bus-fuso-aero-star-mp38fkfw = Mitsubishi Fuso Aero Star · 2PG-MP38FKFW, 축간거리 4.995 m (일본)
    .ficha-bus-fuso-aero-star-mp38fmfw = Mitsubishi Fuso Aero Star · 2PG-MP38FMFW, 축간거리 5.55 m (일본)
    .ficha-bus-fuso-rosa-lwb-standard = Fuso Rosa LWB Standard · 축간거리 4.55 m (호주)
    .ficha-bus-fuso-rosa-swb-22 = Fuso Rosa SWB Deluxe · 22석 (호주)
    .ficha-bus-heuliez-gx-337-elec = Heuliez GX 337 ELEC (프랑스)
    .ficha-bus-heuliez-gx-437-elec = Heuliez GX 437 ELEC (프랑스)
    .ficha-bus-irizar-ie-bus-12 = Irizar ie bus 12 m (국제)
    .ficha-bus-irizar-ie-tram-12 = Irizar ie tram 12 m (국제)
    .ficha-bus-irizar-ie-tram-18 = Irizar ie tram 18 m (국제)
    .ficha-bus-isuzu-erga-ev-lv828l1 = Isuzu Erga EV · ZAC-LV828L1 (일본)
    .ficha-bus-isuzu-erga-lv290n5 = Isuzu Erga · 2WG-LV290N5, 축간거리 5.3 m (일본)
    .ficha-bus-isuzu-erga-lv290q5 = Isuzu Erga · 2WG-LV290Q5, 축간거리 6.0 m (일본)
    .ficha-bus-isuzu-erga-mio-lr290j6 = Isuzu Erga Mio · 2WG-LR290J6 (일본)
    .ficha-bus-iveco-urbanway-12-gnc = IVECO Urbanway 12 m CNG (프랑스)
    .ficha-bus-iveco-urbanway-18-gnc = IVECO Urbanway 18 m CNG (프랑스)
    .ficha-bus-marcopolo-paradiso-1800dd = Marcopolo Paradiso G8 1800 DD · 2층 버스 15 m 8×2 (국제)
    .ficha-bus-menarini-citymood-10 = Menarini Citymood 10 (이탈리아)
    .ficha-bus-menarini-citymood-12 = Menarini Citymood 12 (이탈리아)
    .ficha-bus-menarini-citymood-12e = Menarini Citymood 12e (이탈리아)
    .ficha-bus-menarini-citymood-18 = Menarini Citymood 18 (국제)
    .ficha-bus-mercedes-benz-citaro-k = Mercedes-Benz Citaro K (영국)
    .ficha-bus-mercedes-benz-ecitaro = Mercedes-Benz eCitaro (국제)
    .ficha-bus-mercedes-benz-ecitaro-g = Mercedes-Benz eCitaro G (국제)
    .ficha-bus-toyota-sora-yv828la = Toyota SORA · ZBC-YV828LA (일본)
    .ficha-bus-volvo-7900-electric-articulated-18 = Volvo 7900 Electric Articulated · 18.0 m (국제)
    .ficha-bus-volvo-access-euro-6 = Volvo Access Euro 6 (멕시코)
    .ficha-bus-volvo-procity-euro-6 = Volvo Procity Euro 6 (멕시코)
    .ficha-bus-wrightbus-new-routemaster = Wrightbus New Routemaster · 2층 11.2 m, 런던 (영국)
    .ficha-bus-wrightbus-streetdeck-106 = Wrightbus StreetDeck Ultroliner · 2층 10.6 m, 런던 (영국)
    .ficha-camabaja-tracto-fontaine-55t = Kenworth T880 6×4 + Fontaine Magnitude 55H 3축 저상 트레일러 (미국)
    .ficha-camion-hino-300-616-tolva-2525 = Hino 300 616 숏 덤프 · 축간거리 2.525 m (호주)
    .ficha-camion-hino-300-717-tolva = Hino 300 717 와이드 덤프 · 축간거리 3.43 m (호주)
    .ficha-camion-mixer-arocs-3236 = Mercedes-Benz Arocs 3236 B 8×4/4 · Liebherr HTM 905 콘크리트 믹서 트럭 (국제)
    .ficha-camion-recolector-econic-faun = Mercedes-Benz Econic 2630 L 6×2/4 ENA · FAUN Variopress 22 m³ 쓰레기 수거차 (독일)
    .ficha-cargador-cat-950gc = Caterpillar 950 GC · 굴절식 휠 로더 (국제)
    .ficha-dumper-cat-745 = Caterpillar 745 · 굴절식 덤프트럭 6×6 (국제)
    .ficha-excavadora-cat-320 = Caterpillar 320 · 크롤러식 유압 굴착기 (국제)
    .ficha-furgon-iveco-daily-42s-3520-2026 = IVECO Daily 42S Van 2026 · 축간거리 3.52 m (호주)
    .ficha-furgon-iveco-daily-42s-4100-2026 = IVECO Daily 42S Van 2026 · 축간거리 4.10 m (호주)
    .ficha-grua-tadano-gr-500exl = Tadano GR-500EXL · 붐 수납 상태 (국제)
    .ficha-horquilla-linde-h25d = Linde H25 D · 1202 시리즈 (국제)
    .ficha-manipulador-manitou-mt-625-h = Manitou MT 625 H · 텔레스코픽 핸들러 (국제)
    .ficha-minero-cat-777-05 = Cat 777 (05) · Dual Slope 적재함 (호주)
    .ficha-minero-cat-798-ac = Cat 798 AC · 표준, 디플렉터 장착 (인도네시아)
    .ficha-minero-epiroc-st14 = Epiroc Scooptram ST14 · 지하 광산용 로더 LHD (국제)
    .ficha-minicargador-bobcat-s650 = Bobcat S650 · 스키드 스티어 로더 (국제)
    .ficha-moto-honda-crf250l = Honda CRF250L · JBK-MD38 (일본)
    .ficha-moto-honda-pcx160 = Honda PCX160 · 8BK-KF47 (일본)
    .ficha-moto-yamaha-mt03 = Yamaha New MT-03 (칠레)
    .ficha-motoniveladora-cat-140 = Caterpillar 140 · 모터 그레이더 (국제)
    .ficha-pickup-ford-f150-xl-2024 = Ford F-150 XL Regular Cab 2024 · 6.5피트 적재함 (미국)
    .ficha-pickup-toyota-hilux-hl3 = Toyota Hilux HL3 4×4 더블 캡 · 15인치 휠 (영국)
    .ficha-portuario-kalmar-drg450 = Kalmar DRG450-60S5 · 리치 스태커, ISO 40' 컨테이너 적재 (국제)
    .ficha-retroexcavadora-case-580n-s2 = CASE 580N Series 2 · 4×4 (중남미)
    .ficha-retroexcavadora-deere-310sl = John Deere 310SL · MFWD (국제)
    .ficha-rodillo-dynapac-cc1400-vi = Dynapac CC1400 VI · 탠덤 롤러 (국제)
    .ficha-sedan-toyota-camry-2002 = Toyota Camry 2.4 VVT-i · 2002년형 (영국)
    .ficha-suv-toyota-chr-2024 = Toyota C-HR 1.8 Hybrid 2024 · 17인치 휠 (영국)
    .ficha-suv-toyota-highlander-2021 = Toyota Highlander Hybrid 2021 · 20인치 휠 (영국)
    .ficha-suv-toyota-land-cruiser-48v-2026 = Toyota Land Cruiser 48V Invincible 2026 (영국)
    .ficha-suv-toyota-rav4-hybrid = Toyota RAV4 Hybrid · 17인치 휠 (영국)
    .ficha-tracto-hino-ss-2848 = Hino 700 SS 2848 6×4 · 축간거리 3.988 m (호주)
    .ficha-triciclo-honda-gyro-canopy = Honda Gyro Canopy · 2BH-TA03 (일본)
    .gh-rdg-automovil = 승용차 S-5 4.70 m (RDG)
    .gh-rdg-bus-12 = 버스 L-12 12.10 m (RDG)
    .gh-rdg-camion-12 = 트럭 L-12 12.10 m (RDG)
    .gh-rdg-camion-9 = 트럭 L-9 9.10 m (RDG)
    .gh-rdg-furgon = 밴 M-6 6.00 m (RDG)
    .gh-rdg-semirremolque-17 = 세미트레일러 T-17 16.50 m (RDG)
    .gh-rdg-semirremolque-21 = 세미트레일러 T-21 21.00 m (RDG)
    .hk-tpdm-automovil = 승용차 4.57 m (TPDM)
    .hk-tpdm-automovil-grande = 대형 승용차 5.49 m (TPDM)
    .hk-tpdm-bomberos = 굴절사다리 소방차 11.80 m (TPDM)
    .hk-tpdm-bus-12 = 2층 버스 12.00 m (TPDM)
    .hk-tpdm-bus-fleetline = 2층 버스 10.01 m (TPDM)
    .hk-tpdm-bus-ligero = 소형버스 6.99 m (TPDM)
    .hk-tpdm-bus-metro = 2층 버스 11.45 m (TPDM)
    .hk-tpdm-bus-turismo-austin = 관광버스 9.15 m (TPDM)
    .hk-tpdm-bus-turismo-bedford = 관광버스 9.09 m (TPDM)
    .hk-tpdm-camion-reparto = 배송 트럭 7.63 m (TPDM)
    .hk-tpdm-contenedor = 컨테이너 세미트레일러 16.00 m (TPDM)
    .hn-soptravi-automovil = 승용차 Ap 5.80 m (SOPTRAVI)
    .hn-soptravi-bus = 버스 B 9.10 m (SOPTRAVI)
    .hn-soptravi-semirremolque-t2-s2 = 세미트레일러 T2-S2 16.00 m (SOPTRAVI)
    .hn-soptravi-semirremolque-t3-s2 = 세미트레일러 T3-S2 17.90 m (SOPTRAVI)
    .hr-hc-camion-remolque = 풀트레일러 연결자동차 18.75 m (HC)
    .hr-hc-camion-remolque-ejes-centrales = 센터차축트레일러 연결자동차 18.75 m (HC)
    .hr-hc-semirremolque = 세미트레일러 16.50 m (HC)
    .id-pdgj-automovil = 승용차 4.19 m (PDGJ)
    .id-pdgj-bomberos-2-ejes = 소방차 7.73 m (PDGJ)
    .id-pdgj-bomberos-3-ejes = 소방차 9.93 m (PDGJ)
    .id-pdgj-bus-12 = 버스 12.10 m (PDGJ)
    .id-pdgj-bus-7 = 버스 7.26 m (PDGJ)
    .id-pdgj-bus-8 = 버스 7.68 m (PDGJ)
    .id-pdgj-bus-urbano-12 = 시내버스 11.95 m (PDGJ)
    .id-pdgj-bus-urbano-7 = 시내버스 7.30 m (PDGJ)
    .id-pdgj-camion-12 = 2축 트럭 11.95 m (PDGJ)
    .id-pdgj-camion-3-ejes = 3축 트럭 11.95 m (PDGJ)
    .id-pdgj-camion-8 = 2축 트럭 7.60 m (PDGJ)
    .id-pdgj-camion-9 = 2축 트럭 8.85 m (PDGJ)
    .id-pdgj-minibus-5 = 소형버스 5.38 m (PDGJ)
    .id-pdgj-minibus-6 = 소형버스 6.17 m (PDGJ)
    .id-pdgj-semirremolque-4-ejes = 4축 세미트레일러 16.20 m (PDGJ)
    .id-pdgj-semirremolque-6-ejes = 6축 세미트레일러 16.40 m (PDGJ)
    .ie-dngeo-automovil = 승용차 4.22 m (DN-GEO-03060)
    .ie-dngeo-bus = 버스 12.00 m (DN-GEO-03060)
    .ie-dngeo-bus-articulado = 굴절버스 17.87 m (DN-GEO-03060)
    .ie-dngeo-camion = 트럭 11.00 m (DN-GEO-03060)
    .ie-dngeo-camion-remolque = 풀트레일러 연결자동차 18.75 m (DN-GEO-03060)
    .ie-dngeo-semirremolque = 세미트레일러 16.48 m (DN-GEO-03060)
    .il-hanchayot-automovil = 승용차 P 5.00 m (Hanchayot)
    .il-hanchayot-bus = 시내버스 BUS 12.00 m (Hanchayot)
    .il-hanchayot-bus-articulado = 굴절버스 A-BUS 17.95 m (Hanchayot)
    .il-hanchayot-bus-articulado-largo = 굴절버스 BRT 18.75 m (Hanchayot)
    .il-hanchayot-camion = 트럭 SU 9.00 m (Hanchayot)
    .il-hanchayot-camion-remolque = 풀트레일러 연결자동차 WB-15 18.75 m (Hanchayot)
    .il-hanchayot-semirremolque-wb12 = 세미트레일러 WB-12 14.10 m (Hanchayot)
    .il-hanchayot-semirremolque-wb15 = 세미트레일러 WB-15 17.60 m (Hanchayot)
    .il-hanchayot-vehiculo-servicio = 서비스 차량 SV 9.50 m (Hanchayot)
    .is-vhr-automovil = 승용차 4.80 m (Veghönnunarreglur)
    .is-vhr-bus-3-ejes = 3축 버스 15.00 m (Veghönnunarreglur)
    .is-vhr-bus-articulado = 굴절버스 18.00 m (Veghönnunarreglur)
    .is-vhr-camion = 트럭 12.00 m (Veghönnunarreglur)
    .is-vhr-camion-pequeno = 소형 트럭 8.00 m (Veghönnunarreglur)
    .is-vhr-camion-remolque-22 = 풀트레일러 연결자동차 22.00 m (Veghönnunarreglur)
    .is-vhr-camion-remolque-25 = 풀트레일러 연결자동차 25.25 m (Veghönnunarreglur)
    .is-vhr-semirremolque-16 = 세미트레일러 16.50 m (Veghönnunarreglur)
    .is-vhr-semirremolque-18 = 세미트레일러 18.75 m (Veghönnunarreglur)
    .jp-kozorei-camion = 트럭 12.00 m (Kozorei)
    .jp-kozorei-semirremolque = 세미트레일러 16.50 m (Kozorei)
    .jp-kozorei-turismo = 승용차 4.70 m (Kozorei)
    .jp-kozorei-vehiculo-pequeno = 소형차 6.00 m (Kozorei)
    .ke-rdm-bus = 버스 DV2 12.30 m (RDM 1.3)
    .ke-rdm-bus-articulado = 굴절버스 DV3 18.30 m (RDM 1.3)
    .ke-rdm-camion = 트럭 DV4 11.00 m (RDM 1.3)
    .ke-rdm-camion-remolque = 풀트레일러 연결자동차 DV7 22.00 m (RDM 1.3)
    .ke-rdm-interlink = interlink 더블 트레일러 DV8 22.00 m (RDM 1.3)
    .ke-rdm-semirremolque-15 = 세미트레일러 DV5 15.00 m (RDM 1.3)
    .ke-rdm-semirremolque-18 = 세미트레일러 DV6 18.50 m (RDM 1.3)
    .ke-rdm-semirremolque-22 = 세미트레일러 DV9 22.00 m (RDM 1.3)
    .ke-rdm-utilitario = 사륜구동 다목적차 DV1 5.80 m (RDM 1.3)
    .kr-gujo-camion = 3축 대형자동차 13.00 m (Gujo Gyuchik)
    .kr-gujo-semirremolque = 4축 세미트레일러 16.70 m (Gujo Gyuchik)
    .kr-gujo-turismo = 승용자동차 4.70 m (Gujo Gyuchik)
    .kr-gujo-vehiculo-pequeno = 소형자동차 6.00 m (Gujo Gyuchik)
    .la-rdm-bus-3-ejes = 3축 버스 B12 12.20 m (RDM Laos)
    .la-rdm-camion = 트럭 또는 버스 SU 9.10 m (RDM Laos)
    .la-rdm-semirremolque-wb12 = 세미트레일러 WB12 15.20 m (RDM Laos)
    .la-rdm-semirremolque-wb15 = 세미트레일러 WB15 16.70 m (RDM Laos)
    .lr-mpw-bus = 버스 12.20 m (MPW)
    .lr-mpw-camion = 트럭 11.00 m (MPW)
    .lt-r3601-automovil = 승용차 4.70 m (R 36-01)
    .lt-r3601-bus-2-pisos = 2층 버스 12.00 m (R 36-01)
    .lt-r3601-bus-articulado = 굴절버스 17.40 m (R 36-01)
    .lt-r3601-bus-turismo = 관광버스 12.00 m (R 36-01)
    .lt-r3601-bus-urbano = 시내버스 11.48 m (R 36-01)
    .lt-r3601-camion-3-ejes = 3축 트럭 9.50 m (R 36-01)
    .lt-r3601-camion-remolque = 풀트레일러 연결자동차 18.00 m (R 36-01)
    .lt-r3601-furgon = 밴 6.00 m (R 36-01)
    .lt-r3601-recolector-2-ejes = 2축 쓰레기 수거차 7.64 m (R 36-01)
    .lt-r3601-recolector-3-ejes = 3축 쓰레기 수거차 9.45 m (R 36-01)
    .lt-r3601-semirremolque = 세미트레일러 15.39 m (R 36-01)
    .lv-lvc-automovil = 승용차 4.88 m (LVC)
    .lv-lvc-bus-12 = 2축 버스 12.00 m (LVC)
    .lv-lvc-bus-13 = 3축 버스 13.70 m (LVC)
    .lv-lvc-bus-15 = 3축 버스 14.95 m (LVC)
    .lv-lvc-bus-articulado = 굴절버스 18.00 m (LVC)
    .lv-lvc-camion-2-ejes = 2축 트럭 9.22 m (LVC)
    .lv-lvc-camion-3-ejes = 3축 트럭 9.70 m (LVC)
    .lv-lvc-camion-recolector = 쓰레기 수거차 9.90 m (LVC)
    .lv-lvc-camion-remolque = 풀트레일러 연결자동차 18.75 m (LVC)
    .lv-lvc-furgon = 밴 6.84 m (LVC)
    .lv-lvc-semirremolque = 세미트레일러 16.50 m (LVC)
    .mercedes-benz-o500u = Mercedes-Benz O 500 U
    .mw-lvrm-automovil = 승용차 DV1 5.00 m (LVRM)
    .mw-lvrm-bus = 버스 DV4 12.30 m (LVRM)
    .mw-lvrm-camion = 트럭 DV3 9.10 m (LVRM)
    .mx-sct-c = 3축 트럭 C 12.50 m (SCT)
    .mx-sct-de-1890 = 세미트레일러 DE-1890 20.88 m (SCT)
    .mx-sct-de-1980 = 세미트레일러 DE-1980 22.41 m (SCT)
    .mx-sct-de-2545 = 더블 트레일러 DE-2545 27.40 m (SCT)
    .mx-sct-de-2970 = 더블 트레일러 DE-2970 31.66 m (SCT)
    .mz-ane-bus = 버스 DV3 12.10 m (ANE)
    .mz-ane-camion = 트럭 DV2 11.00 m (ANE)
    .mz-ane-semirremolque = 세미트레일러 DV4 15.00 m (ANE)
    .mz-ane-utilitario = 사륜구동 다목적차 DV1 5.80 m (ANE)
    .ng-fmw-automovil = 승용차 4.80 m (FMW)
    .ng-fmw-bus = 버스 12.30 m (FMW)
    .ng-fmw-camion = 트럭 9.10 m (FMW)
    .ng-fmw-semirremolque = 세미트레일러 WB-15 17.00 m (FMW)
    .nl-crow-ambulancia = 구급차 6.27 m (CROW)
    .nl-crow-automovil = 승용차 4.88 m (CROW)
    .nl-crow-automovil-bote = 승용차와 보트 트레일러 12.88 m (CROW)
    .nl-crow-automovil-caballos = 승용차와 말 운반 트레일러 8.38 m (CROW)
    .nl-crow-automovil-remolque = 승용차와 박스 트레일러 10.88 m (CROW)
    .nl-crow-bomberos = 소방차 12.00 m (CROW)
    .nl-crow-bus-2-ejes = 2축 버스 12.02 m (CROW)
    .nl-crow-bus-3-ejes = 3축 버스 15.00 m (CROW)
    .nl-crow-bus-articulado = 굴절버스 18.75 m (CROW)
    .nl-crow-camion = 트럭 12.00 m (CROW)
    .nl-crow-camion-remolque = 풀트레일러 연결자동차 19.25 m (CROW)
    .nl-crow-camion-rescate = 구난차 12.00 m (CROW)
    .nl-crow-casa-rodante = 캠핑용자동차 10.00 m (CROW)
    .nl-crow-cosechadora = 콤바인 12.00 m (CROW)
    .nl-crow-scooter-movilidad = 의료용 스쿠터 1.32 m (CROW)
    .nl-crow-semirremolque = 세미트레일러 16.50 m (CROW)
    .nl-crow-tractor-agricola = 농업용 트랙터와 트레일러 18.00 m (CROW)
    .no-n100-automovil = 승용차 4.80 m (N100)
    .no-n100-bus-3-ejes = 3축 버스 15.00 m (N100)
    .no-n100-camion = 트럭 12.00 m (N100)
    .no-n100-camion-pequeno = 소형 트럭 8.00 m (N100)
    .no-n100-camion-remolque = 풀트레일러 연결자동차 22.00 m (N100)
    .no-n100-tren-modular = 모듈형 B형 더블 트레일러 25.25 m (N100)
    .nz-rts18-bus-turismo = 관광버스 12.60 m (RTS 18)
    .nz-rts18-camion-grande = 대형 트럭 11.50 m (RTS 18)
    .nz-rts18-camion-mediano = 중형 트럭 8.00 m (RTS 18)
    .nz-rts18-semirremolque = 세미트레일러 17.90 m (RTS 18)
    .pl-wrd31-automovil = 승용차 5.10 m (WR-D-31-1)
    .pl-wrd31-bus-2-ejes = 2축 버스 13.50 m (WR-D-31-1)
    .pl-wrd31-bus-3-ejes = 3축 버스 15.00 m (WR-D-31-1)
    .pl-wrd31-bus-articulado = 굴절버스 18.75 m (WR-D-31-1)
    .pl-wrd31-camion = 트럭 12.00 m (WR-D-31-1)
    .pl-wrd31-camion-municipal = 쓰레기 수거차 9.90 m (WR-D-31-1)
    .pl-wrd31-camion-remolque = 풀트레일러 연결자동차 18.75 m (WR-D-31-1)
    .pl-wrd31-semirremolque = 세미트레일러 16.50 m (WR-D-31-1)
    .pl-wrd31-tractor-agricola = 농업용 트랙터와 트레일러 2대 22.00 m (WR-D-31-1)
    .redevu-auto-468 = 승용차 4.68 m (REDEVU)
    .redevu-auto-579 = 승용차 5.79 m (REDEVU)
    .redevu-bus-articulado-clase-c = C급 굴절버스 18.29 m (REDEVU)
    .redevu-bus-clase-a = A급 버스 10.91 m (REDEVU)
    .redevu-bus-clase-b = B급 버스 13.72 m, 뒤 탠덤 차축 (REDEVU)
    .redevu-bus-interurbano = 시외버스 12.20 m (REDEVU)
    .redevu-camion-2-ejes = 2축 트럭 9.15 m (REDEVU)
    .redevu-tracto-semirremolque = 세미트레일러 16.70 m (REDEVU)
    .se-vgu-automovil = 승용차 4.90 m (VGU)
    .se-vgu-automovil-casa-rodante = 승용차와 캠핑용트레일러 13.30 m (VGU)
    .se-vgu-bomberos-escala = 고가사다리 소방차 14.30 m (VGU)
    .se-vgu-bus-3-ejes = 3축 버스 15.00 m (VGU)
    .se-vgu-bus-3-ejes-direccional = 뒤차축 조향 3축 버스 15.00 m (VGU)
    .se-vgu-bus-articulado = 굴절버스 18.00 m (VGU)
    .se-vgu-bus-largo = 긴 버스 13.00 m (VGU)
    .se-vgu-bus-urbano = 시내버스 12.00 m (VGU)
    .se-vgu-cama-baja = 저상 세미트레일러 19.00 m (VGU)
    .se-vgu-camion-cisterna = 탱크로리 또는 쓰레기 수거차 9.40 m (VGU)
    .se-vgu-camion-forestal = 목재 운반 풀트레일러 연결자동차 24.00 m (VGU)
    .se-vgu-camion-pesado = 대형 트럭 12.00 m (VGU)
    .se-vgu-minibus = 소형버스 7.00 m (VGU)
    .se-vgu-quitanieves = 제설 트럭 10.95 m (VGU)
    .se-vgu-semirremolque = 세미트레일러 16.00 m (VGU)
    .se-vgu-tractor-agricola = 농업용 트랙터와 트레일러 13.30 m (VGU)
    .se-vgu-tren-modular-25 = 모듈형 풀트레일러 연결자동차 25.25 m (VGU)
    .se-vgu-tren-modular-34 = 모듈형 AB 더블 트레일러 34.50 m (VGU)
    .sk-ssc-automovil = 승용차 M1 4.57 m (SSC)
    .sk-ssc-bus = 버스 M3 11.79 m (SSC)
    .sk-ssc-bus-articulado = 굴절버스 M3 18.75 m (SSC)
    .sk-ssc-camion-2-ejes = 트럭 N2 8.68 m (SSC)
    .sk-ssc-camion-3-ejes = 트럭 N3 9.80 m (SSC)
    .sk-ssc-camion-remolque = 풀트레일러 연결자동차 N3 18.75 m (SSC)
    .sk-ssc-furgon = 밴 N1 5.51 m (SSC)
    .sk-ssc-semirremolque = 세미트레일러 16.50 m (SSC)
    .sl-slra-bus = 버스 12.10 m (SLRA)
    .sl-slra-camion = 트럭 11.00 m (SLRA)
    .sl-slra-semirremolque = 세미트레일러 15.20 m (SLRA)
    .ss-mrb-bus = 버스 DV3 12.10 m (MRB)
    .ss-mrb-camion = 트럭 DV2 11.00 m (MRB)
    .ss-mrb-semirremolque = 세미트레일러 DV4 15.20 m (MRB)
    .ss-mrb-utilitario = 사륜구동 다목적차 DV1 5.80 m (MRB)
    .tw-motc-automovil = 승용차 5.50 m (MOTC)
    .tw-motc-bus = 버스 12.20 m (MOTC)
    .tw-motc-camion = 트럭 9.00 m (MOTC)
    .tw-motc-doble-semirremolque-wb18 = 더블 트레일러 WB18 20.00 m (MOTC)
    .tw-motc-semirremolque-wb12 = 세미트레일러 WB12 15.00 m (MOTC)
    .tw-motc-semirremolque-wb15 = 세미트레일러 WB15 16.50 m (MOTC)
    .tz-rgdm-automovil = 승용차 4.80 m (RGDM)
    .tz-rgdm-bus = 버스 12.30 m (RGDM)
    .tz-rgdm-camion = 트럭 9.10 m (RGDM)
    .tz-rgdm-camion-remolque = 풀트레일러 연결자동차 19.20 m (RGDM)
    .tz-rgdm-semirremolque = 세미트레일러 WB-15 17.40 m (RGDM)
    .ua-hbn-automovil = 승용차 5.79 m (HBN V.2.3-555)
    .ua-hbn-bus-2-ejes = 2축 버스 13.00 m (HBN V.2.3-555)
    .ua-hbn-bus-3-ejes = 3축 버스 14.50 m (HBN V.2.3-555)
    .ua-hbn-camion = 트럭 9.15 m (HBN V.2.3-555)
    .ua-hbn-camion-remolque-22 = 풀트레일러 연결자동차 22.00 m (HBN V.2.3-555)
    .ua-hbn-camion-remolque-25 = 풀트레일러 연결자동차 25.25 m (HBN V.2.3-555)
    .ug-urdm-automovil = 승용차 4.80 m (URDM)
    .ug-urdm-bus = 버스 DV-3 12.10 m (URDM)
    .ug-urdm-camion = 트럭 DV-2 9.10 m (URDM)
    .ug-urdm-semirremolque-17 = 세미트레일러 DV-4 16.70 m (URDM)
    .ug-urdm-semirremolque-21 = 세미트레일러 DV-5 21.00 m (URDM)
    .ug-urdm-utilitario = 사륜구동 다목적차 DV-1 5.80 m (URDM)
    .us-ca-hdm-bus-12 = 버스 12.19 m (HDM)
    .us-ca-hdm-bus-14 = 버스 또는 캠핑용자동차 13.72 m (HDM)
    .us-ca-hdm-bus-articulado = 굴절버스 18.29 m (HDM)
    .us-ca-hdm-semirremolque-legal = 세미트레일러 CA Legal 19.81 m (HDM)
    .us-ca-hdm-semirremolque-staa = 세미트레일러 STAA 21.95 m (HDM)
    .yutong-e12 = Yutong E12 (ZK6128BEVG)
    .yutong-e9 = Yutong E9 (ZK6890BEVG)
    .za-redbook-automovil = 승용차 4.80 m (Red Book 2000)
    .za-redbook-bus = 버스 12.30 m (Red Book 2000)
    .za-redbook-camion = 트럭 9.10 m (Red Book 2000)
    .za-redbook-camion-remolque = 풀트레일러 연결자동차 19.20 m (Red Book 2000)
    .za-redbook-semirremolque = 세미트레일러 WB-15 17.00 m (Red Book 2000)
    .zm-rda-automovil = 승용차 DV1 5.00 m (RDA)
    .zm-rda-bus = 버스 DV4 12.30 m (RDA)
    .zm-rda-camion-11 = 트럭 DV3 11.00 m (RDA)
    .zm-rda-camion-9 = 트럭 SU 9.10 m (RDA)
    .zm-rda-utilitario = 사륜구동 다목적차 DV2 5.80 m (RDA)

## 차량 파일의 시장. 스페인어 이름을 소문자로 하고 악센트를 빼고
## 하이픈으로 이은 것("Reino Unido"는 reino-unido)

market =
    .alemania = 독일
    .australia = 호주
    .austria = 오스트리아
    .brasil = 브라질
    .chile = 칠레
    .ee-uu = 미국
    .estados-unidos = 미국
    .europa = 유럽
    .francia = 프랑스
    .indonesia = 인도네시아
    .internacional = 국제
    .internacional-catalogo-en-espanol = 국제 (스페인어 카탈로그)
    .italia = 이탈리아
    .japon = 일본
    .latinoamerica = 중남미
    .mexico = 멕시코
    .norteamerica = 북미
    .reino-unido = 영국

## 라이브러리의 차량 보기

preview =
    .title-side = 치수를 표시한 측면도
    .title-plan = 치수를 표시한 평면도
    .title-3d = 3차원 보기
    .side-length = 전체 길이: { $value } m
    .plan-length = 전체 길이 { $value } m
    .plan-width = 너비 { $value } m
    .hitch-to-axle = 연결점에서 차축까지: { $value } m

## 라이브러리의 뒷바퀴 조향: 역위상과 대차

rear-steering =
    .steering = 조향 방식
    .front-only = 앞바퀴만
    .counter-phase = 앞뒤 바퀴 역위상
    .bogie-angle = 대차 조향 · 유닛 { $unit } (°, +는 왼쪽)
    .choose-mode = 올바른 조향 방식을 선택하세요.
    .bogie-degrees = 대차 각도를 도 단위로 입력하세요.
    .bad-setting = 올바르지 않은 조향 설정: "{ $token }".
    .no-such-unit = 차량에 { $unit }번 유닛이 없습니다.
    .no-bogie = { $unit }번 유닛에는 조향할 수 있는 대차가 없습니다.
    .bogie-error = { $unit }번 유닛의 대차: { $error }.

## STLN STEERING과 숫자 대화상자가 함께 쓰는 문장. 각 $what은 문장의
## 주어: "회전반경", "최고 속도".

steering =
    .title = 조향
    .prompt = "조향" 대화상자를 완료하세요:
    .radius = 회전반경(m):
    .not-saved = 저장하지 않았습니다: { $error }
    .the-radius = 회전반경
    .the-speed = 속도
    .the-lock-to-lock = 록투록 시간
    .not-a-number = { $what }: 숫자여야 합니다.
    .not-positive = { $what }: 0보다 커야 합니다.
    .below-minimum = 회전반경({ $radius } m)이 최솟값({ $minimum } m)보다 작습니다.
    .superelevation-not-a-number = 편경사는 숫자이거나 비어 있어야 합니다.
    .superelevation-range = 편경사({ $value } %)는 { $low }에서 { $high } % 사이여야 합니다.
    .friction-not-a-number = 횡방향미끄럼마찰계수는 숫자이거나 비어 있어야 합니다.
    .friction-range = 횡방향미끄럼마찰계수({ $value })는 { $low }에서 { $high } 사이여야 합니다.
    .no-curve = 편경사({ $superelevation } %)와 횡방향미끄럼마찰계수({ $friction })의 합이 0 이하입니다.

## STLN SIMULATE

simulate =
    .title = 시뮬레이션
    .submit = 시뮬레이션
    .prompt = "시뮬레이션" 대화상자를 완료하세요:
    .not-simulated = 시뮬레이션하지 않았습니다: { $error }
    .speed = 속도(km/h):
    .lock-to-lock = 조향 록투록 시간(s):
    .lock-to-lock-basis = 출처:
    .lock-to-lock-standard = 기준: { $seconds } s
    .lock-to-lock-vehicle = 차량: { $seconds } s
    .lock-to-lock-other = 기타
    .superelevation = 편경사(%):
    .side-friction = 횡방향미끄럼마찰계수:
    .table-friction = { $friction } ({ $standard }, { $speed } km/h)
    .table-friction-from = { $friction } ({ $standard }, { $speed } km/h부터)
    .miss-tolerance = 도달 허용오차(m):
    .miss-tolerance-not-a-number = 도달 허용오차는 숫자여야 합니다.
    .miss-tolerance-range = 도달 허용오차({ $value } m)는 { $low }에서 { $high } m 사이여야 합니다.

## STLN PROFILE: 대화상자와 그것이 그리는 그래프

profile =
    .title = 속도 프로파일
    .prompt = "속도 프로파일" 대화상자를 완료하세요:
    .graph-point = 그래프 삽입점 지정:
    .pick-an-entity = Steerline 궤적의 엔터티를 선택하세요.
    .reverse = 후진이 있는 궤적에는 속도 프로파일이 없습니다.
    .not-drawn = 그리지 않았습니다: { $error }
    .max-speed = 최고 속도(km/h):
    .start-speed = 시작 속도(km/h):
    .acceleration = 가속도(m/s²):
    .deceleration = 감속도(m/s²):
    .marks-every = 표시 간격(m):
    .the-max-speed = 최고 속도
    .the-start-speed = 시작 속도
    .the-acceleration = 가속도
    .the-deceleration = 감속도
    .the-marks-spacing = 표시 간격
    .negative-start = 시작 속도는 음수일 수 없습니다.
    .start-above-max = 시작 속도({ $start } km/h)는 최고 속도({ $max } km/h)를 넘을 수 없습니다.
    .marks-minimum = 표시 간격은 1 m 이상이어야 합니다.
    .settings-out-of-range = 설정이 대화상자의 범위를 벗어납니다
    .marks-too-close = 표시 간격이 1 m 미만입니다
    .point-not-a-number = 그래프 삽입점이 숫자가 아닙니다
    .axis-distance = 거리(m)
    .axis-speed = 속도(km/h)
    .graph-title = 속도 프로파일 – { $vehicle }
    .table-max = Vmax: { $value } km/h
    .table-min = Vmin: { $value } km/h
    .table-acceleration = 가속도: { $value } m/s²
    .table-deceleration = 감속도: { $value } m/s²
    .table-superelevation = 편경사: { $value } %
    .table-friction = 횡방향미끄럼마찰계수: { $value }
    .table-friction-from-table = 횡방향미끄럼마찰계수: { $standard } 표에서

## STLN CLEARANCE

clearance =
    .title = 충돌 및 이격거리
    .prompt = "충돌 및 이격거리" 대화상자를 완료하세요:
    .curbs = 연석(바퀴)
    .obstacles = 벽 및 장애물(차체)
    .pick = 도면에서 선택
    .curb-gap = 연석과의 이격거리(m):
    .obstacle-gap = 장애물과의 이격거리(m):
    .outline = 이격거리 그리기
    .pick-curb = 연석 선택:
    .pick-obstacle = 장애물 선택:
    .nothing-chosen = 연석 또는 장애물을 선택하세요.
    .no-lines = 선택한 레이어에 선이 없습니다.
    .gap-range = 이격거리는 0~10 m여야 합니다.
    .unread = 선택한 레이어의 객체 { $count }개는 비교할 수 없습니다.
    .picked-unread = 해당 객체는 비교할 수 없습니다.
    .layer-missing = { $layer } 레이어에 보이는 선이 없습니다.
    .xref-not-loaded = 외부 참조가 로드되지 않았습니다: { $name }.

## 궤적 그리기, 다시 만들기, 선택. $path는 궤적의 id.

edit =
    .no-paths = 도면에 Steerline 궤적이 없습니다.
    .no-such-path = 도면에 { $path } 궤적이 없습니다.
    .not-steerline = Steerline 궤적이 아닙니다.
    .pasted-copy = 이 엔터티는 { $path } 궤적을 붙여 넣은 복사본입니다.
    .template-not-simulated = 템플릿은 시뮬레이션하지 않습니다.
    .reverse-not-simulated = 후진은 시뮬레이션하지 않습니다.
    .missing-height = 높이가 없는 유닛이 있습니다: 3D로 그리지 않습니다.
    .no-trailer = 차량에 트레일러가 없습니다.
    .not-uncoupled = 궤적이 연결 분리되어 있지 않습니다.
    .invalid-vehicle = "{ $vehicle }" 차량이 올바르지 않습니다({ $reason }).
    .invalid-vehicle-of-path = { $path } 궤적의 "{ $vehicle }" 차량이 올바르지 않습니다({ $reason }).
    .segment-too-long-in-path = { $path } 궤적: { $point }번 점까지의 구간 길이는 { $travel } m입니다. 최대는 2 km입니다.
    .segment-would-be-too-long = { $point }번 점까지의 구간 길이는 { $travel } m가 됩니다. 최대는 2 km입니다.
    .not-all-added = OCS가 엔터티 { $count }개 중 { $added }개를 받아들였습니다. 아무것도 그리지 않았습니다.
    .added-entities-left = OCS가 추가한 엔터티 중 { $left }개를 제거하지 않았습니다.
    .appid-not-registered = STEERLINE 애플리케이션을 등록하지 못했습니다.
    .path-not-saved = { $path } 궤적을 저장하지 못했습니다({ $error }). 아무것도 그리지 않았습니다.
    .old-entities-left = OCS가 { $path } 궤적의 이전 엔터티 { $count }개 중 { $refused }개를 제거하지 않았습니다.
    .entities-left = OCS가 { $path } 궤적의 엔터티 { $count }개 중 { $refused }개를 제거하지 않았습니다.
    .record-not-removed = { $path } 궤적의 레코드를 제거하지 않았습니다({ $error }).
    .settings-not-saved = 설정을 저장하지 못했습니다({ $error }).
    .style-not-applied = 스타일을 적용하지 않았습니다: { $problem }.
    .style-not-saved = 스타일을 저장하지 못했습니다({ $error }).
    .not-redrawn = "{ $path }" 궤적을 다시 그리지 않았습니다: { $reason }
    .path-changed = 도면에서 { $path } 궤적이 바뀌었습니다.
    .path-unreadable = { $path } 궤적을 읽을 수 없습니다({ $error }).
    .path-unreadable-because = "{ $path }" 궤적을 읽을 수 없습니다: { $reason }
    .pick-path-to-edit = 편집할 궤적 선택:
    .pick-point-to-move = 이동할 점 선택:
    .new-start-position = 시작점의 새 위치 지정:
    .new-point-position = { $point }번 점의 새 위치 지정:
    .point-behind = 그 점은 차량 뒤에 있습니다.
    .point-too-close = 그 점은 차량에 너무 가깝습니다.
    .point-no-longer-reached = 그 점에 더 이상 도달하지 않습니다.
    .point-inside-circle = 그 점은 회전 원 안에 있습니다.
    .point-ahead-of-rear-axle = 그 점은 뒤차축보다 앞에 있습니다.
    .point-inside-rear-circle = 그 점은 뒤차축의 회전 원 안에 있습니다.
    .point-unreachable = 그 점에 도달할 수 없습니다.
    .no-segment-left = 점이 그 위치에 있으면 구간이 남지 않습니다.
    .no-segment-with-vehicle = { $vehicle } 차량으로는 { $path } 궤적에 구간이 없습니다.
    .pick-path-to-redo-with = { $vehicle }({ $id }) 차량으로 다시 만들 궤적 선택:
    .pick-path-to-uncouple = 연결을 분리할 궤적 선택:
    .pick-uncoupling-point = 연결을 분리할 점 선택:
    .pick-path-to-couple = 연결할 궤적 선택:
    .pick-path-to-delete = 삭제할 궤적 선택:
    .single-segment = { $path } 궤적에는 구간이 하나뿐입니다.
    .sheet-point = 제원표 삽입점 지정:

## STLN DRIVE: 주행. 대괄호 안은 현재 모드와 반경.

drive =
    .no-paths = 도면에 궤적이 없습니다.
    .pick-path-to-continue = 계속할 궤적 선택:
    .pick-path-to-branch = 끝점에서 이어 갈 궤적 선택:
    .pick-path-to-copy = 복사할 궤적 선택:
    .start-point = 시작점 지정(Enter로 종료):
    .start-direction = 시작 방향 지정(Enter로 종료):
    .next-free = 다음 점 지정 [자유 모드, { $radius }](Enter로 종료):
    .next-arc = 다음 점 지정 [원호 모드, { $arc }](Enter로 종료):
    .next-straight = 다음 점 지정 [직진 모드](Enter로 종료):
    .next-reverse-free = 후진 시 뒤차축의 다음 점 지정 [자유 모드, { $radius }](Enter로 종료):
    .next-reverse-arc = 후진 시 뒤차축의 다음 점 지정 [원호 모드, { $arc }](Enter로 종료):
    .next-reverse-straight = 후진 시 뒤차축의 다음 점 지정 [직진 모드](Enter로 종료):
    .radius = 반경 { $value } m
    .min-radius = 최소 반경 { $value } m
    .rear-radius = 뒤차축 반경 { $value } m
    .min-rear-radius = 뒤차축 최소 반경 { $value } m
    .arc-of = { $degrees }° 원호, 반경 { $value } m
    .rear-arc-of = { $degrees }° 원호, 뒤차축 반경 { $value } m
    .radius-last-arc = 반경 { $value } m; 마지막 원호: { $degrees }°
    .rear-radius-last-arc = 뒤차축 반경 { $value } m; 마지막 원호: { $degrees }°
    .point-behind = 점이 차량 뒤에 있습니다.
    .point-too-close = 점이 차량에 너무 가깝습니다.
    .point-inside-circle = 점이 회전 원 안에 있습니다.
    .cannot-drive-there = 그 점까지 주행할 수 없습니다.
    .point-ahead-of-rear-axle = 점이 뒤차축보다 앞에 있습니다.
    .point-too-close-to-rear-axle = 점이 뒤차축에 너무 가깝습니다.
    .point-inside-rear-circle = 점이 뒤차축의 회전 원 안에 있습니다.
    .cannot-reverse-there = 그 점까지 후진할 수 없습니다.
    .too-close-to-start = 점이 시작점에 너무 가깝습니다.

## STLN FOLLOW: 이미 그려진 선을 따라 주행.

follow =
    .pick-line = 차량이 따라갈 선 선택:
    .not-a-line = 선, 호, 폴리선, 스플라인 또는 선형을 선택하세요.
    .cannot-follow = 차량이 그 선을 따라 주행할 수 없습니다.
    .too-long = 선의 길이가 { $length } km입니다. 최대는 { $max } km입니다.

## 주행한 궤적과 그 시뮬레이션

geometry =
    .segment-too-long = 구간 길이가 { $travel } m가 됩니다. 최대는 2 km입니다.
    .no-curve = 편경사와 횡방향미끄럼마찰계수의 합은 0보다 커야 합니다.
    .invalid-settings = 속도와 록투록 시간은 0보다 커야 합니다.
    .clicks-do-not-match = 궤적을 시뮬레이션하지 못했습니다: 클릭 지점이 그린 궤적과 맞지 않습니다.
    .not-simulated = 궤적을 시뮬레이션하지 못했습니다.

## STLN SHEET: 그리는 표, "레이블: 값". 출처는 차량 데이터의 것으로 번역하지
## 않는다. 한국어 인터페이스에서는 이 표를 영어로 그린다.

stamp =
    .name = 이름: { $value }
    .source = 출처: { $value }
    .width = 너비: { $value } m
    .height = 높이: { $value }
    .height-of-unit = 유닛 { $unit } 높이: { $value }
    .track = 윤거: { $value } m
    .steering-angle = 조향각도: { $value }°
    .rear-only = 조향: 뒤차축만
    .skid-steer = 조향: 스키드 스티어
    .articulated = 조향: 중앙 굴절식
    .front-steer-articulated = 조향: 앞바퀴와 굴절
    .articulation = 최대 굴절각: { $value }°
    .counter-phase = 조향: 역위상
    .front-only = 조향: 앞바퀴만
    .bogie = 유닛 { $unit } 대차: { $value }°
    .min-radius = 최소 반경: { $value } m
    .speed = 속도: { $value } km/h
    .lock-to-lock = 록투록 시간: { $value } s
    .superelevation = 편경사: { $value } %
    .friction = 횡방향미끄럼마찰계수: { $value }
    .friction-table = 횡방향미끄럼마찰계수: { $standard } 표에서

## 표준 회전과 코너 회전: 그리는 표기와, 저장한 것이 올바르지 않은 이유

template =
    .outer-wheel = R 바깥쪽 바퀴
    .outer-body = R 차체 바깥쪽
    .inner = R 안쪽
    .radius-label = { $name } { $value } m
    .turn-of = { $angle }° 회전
    .front-axle = R 앞차축 { $value } m
    .inner-rear-wheel = R 안쪽 뒷바퀴 { $value } m
    .entry = 진입 { $value } m
    .exit = 진출 { $value } m
    .bad-angle = 템플릿의 각도({ $angle }°)가 { $low }에서 180° 사이가 아닙니다
    .bad-radius = 템플릿의 반경이 양수가 아닙니다
    .bad-length = 템플릿의 진입 또는 진출 길이가 0 m 이상의 숫자가 아닙니다

## STLN TEMPLATE과 STLN CORNER: 대화상자

template-dialog =
    .template-title = 회전 템플릿
    .corner-title = 코너 회전
    .template-prompt = "회전 템플릿" 대화상자를 완료하세요:
    .corner-prompt = "코너 회전" 대화상자를 완료하세요:
    .start-point = 시작점 지정:
    .start-direction = 시작 방향 지정:
    .not-drawn = 그리지 않았습니다: { $error }
    .angle = 각도(°):
    .turn-angle = 회전 각도(°):
    .side = 방향:
    .left = 왼쪽
    .right = 오른쪽
    .radius = 반경(m):
    .entry = 진입 거리(m):
    .exit = 진출 거리(m):
    .labels = 표기:
    .yes = 예
    .no = 아니요
    .the-entry = 진입 거리
    .the-exit = 진출 거리
    .angle-not-listed = 각도({ $angle }°)는 다음 중 하나여야 합니다: { $angles }.
    .angle-listed = 각도는 다음 중 하나여야 합니다: { $angles }.
    .angle-not-whole = 각도({ $angle }°)는 도 단위의 정수여야 합니다.
    .angle-range = 각도({ $angle }°)는 { $low }°에서 180° 사이여야 합니다.
    .angle-not-a-number = 각도는 { $low }°에서 180° 사이의 숫자여야 합니다.
    .bad-side = 방향은 왼쪽 또는 오른쪽이어야 합니다.
    .radius-not-a-number = 반경은 숫자여야 합니다.
    .bad-labels = 표기는 "예" 또는 "아니요"여야 합니다.
    .leg-too-short = { $what }({ $value } m): { $min } m 이상이어야 합니다.
    .too-long = 반경 { $radius } m에서는 한 구간의 주행 거리가 { $travel } m입니다. 최대는 2 km입니다.
    .corner-too-long = 그 반경({ $radius } m)과 그 길이로는 한 구간의 주행 거리가 { $travel } m입니다. 최대는 2 km입니다.

## 궤적 스타일: 그 구성 요소와, 올바르지 않은 이유("스타일을 적용하지
## 않았습니다:" 뒤에 오는 구)

style =
    .path = 궤적(앞차축)
    .body = 차체(휩쓸린 영역)
    .front-wheels = 앞바퀴
    .rear-wheels = 뒷바퀴
    .silhouettes = 윤곽
    .simulation = 시뮬레이션
    .clearance = 이격거리
    .bad-color = "{ $name }"의 색상은 1~255의 인덱스 또는 레이어별이어야 합니다
    .bad-weight = "{ $name }"의 선가중치가 OCS의 선가중치가 아닙니다
    .unnamed-linetype = "{ $name }"의 선종류에 이름이 없습니다
    .unknown-hatch = Steerline이 모르는 해치입니다: "{ $pattern }" ({ $known })
    .transparency-range = 채우기 투명도는 0~{ $max } %여야 합니다
    .spacing-range = 해치 간격은 { $low }~{ $high } m여야 합니다
    .every-range = 거리별 윤곽 간격은 { $low }~{ $high } m 또는 0(없음)이어야 합니다
    .default-not-saved = 기본 스타일을 { $path }에 저장하지 못했습니다.
    .no-default = 저장된 기본 스타일이 없습니다({ $path }).
    .default-unreadable = { $path }의 기본 스타일을 읽을 수 없습니다: { $why }.

## 설정 대화상자의 스타일 부분. "레이어별"과 선가중치는 OCS와 같이 쓴다.

style-dialog =
    .not-applied = 적용하지 않았습니다: { $error }
    .component = { $name }:
    .color = 색상:
    .linetype = 선종류:
    .lineweight = 선가중치:
    .by-layer = 레이어별
    .continuous = Continuous
    .body-fill = 휩쓸린 영역 채우기:
    .fill = 채우기:
    .no-fill = 없음
    .solid = 솔리드
    .hatch = 해치 { $pattern }
    .transparency = 투명도(%):
    .hatch-spacing = 해치 간격(m):
    .silhouettes-every = 윤곽 간격(m):
    .save-default = 기본값으로 저장
    .load-default = 기본값 사용
    .pick-linetype = 목록에서 "{ $name }"의 선종류를 선택하세요.
    .pick-lineweight = 목록에서 "{ $name }"의 선가중치를 선택하세요.
    .pick-fill = 목록에서 채우기를 선택하세요.
    .the-transparency = 투명도
    .the-hatch-spacing = 해치 간격
    .the-silhouettes-spacing = 윤곽 간격
    .no-user-folder = 사용자 폴더를 찾을 수 없습니다.

## 도면에 저장한 궤적과, 그것을 열 수 없는 이유("… 손상되었습니다:" 뒤에
## 오는 구)

store =
    .unknown-format = 도면에 저장된 궤적의 형식을 알 수 없습니다.
    .newer = 궤적이 더 새로운 Steerline으로 저장되었습니다(형식 { $version }, 이 버전은 { $known }까지 읽습니다).
    .no-version = 도면에 저장된 궤적에 버전이 적혀 있지 않습니다.
    .damaged = 도면에 저장된 궤적이 손상되었습니다: { $why }.
    .path-damaged = 도면에 저장된 { $path } 궤적이 손상되었습니다: { $problem }.
    .other-path = 도면 레코드 "{ $record }"에는 "{ $path }" 궤적이 들어 있습니다. 사용하지 않습니다.
    .bad-scale = 도면 축척(단위당 미터)이 양수가 아닙니다
    .bad-start = 시작점 또는 그 방향이 숫자가 아닙니다
    .steering-count = 점 { $points }개에 주행 모드가 { $modes }개 있습니다
    .node-count = 점 { $points }개에 클릭 표시가 { $marks }개 있습니다
    .initial-units = 차량 유닛 { $units }개에 유닛 초기 자세가 { $poses }개 있거나, 그중 하나가 숫자가 아닙니다
    .trail-count = 점 { $points }개에 드래그 경로가 { $trails }개 있습니다
    .trail-not-dragged = { $point }번 점에 드래그 경로가 있지만 드래그한 클릭이 아닙니다
    .bad-trail = { $point }번 점의 드래그 경로가 2 km보다 길거나, 경로에 숫자가 아닌 점이 있습니다
    .open-last-click = 마지막 점이 클릭을 끝내지 않습니다
    .bad-point = { $point }번 점이 숫자가 아닙니다
    .bad-free-steering = { $point }번 점의 자유 주행에서 반경, 속도, 시간 또는 마찰계수가 양수가 아니거나, 마찰계수 또는 편경사가 "조향" 대화상자의 범위를 벗어납니다
    .bad-arc-radius = { $point }번 점의 원호 반경이 양수가 아닙니다
    .bad-simulation = 시뮬레이션 설정에서 속도, 시간 또는 마찰계수가 양수가 아니거나, 마찰계수 또는 편경사가 "시뮬레이션" 대화상자의 범위를 벗어나거나, 편경사와 마찰계수의 합이 0 이하입니다
    .bad-miss-tolerance = 시뮬레이션의 도달 허용오차가 { $low }에서 { $high } m 사이가 아닙니다
    .rear-steering-format = 뒷바퀴 조향에는 형식 11 이상이 필요합니다
    .format-12 = 뒤차축만 조향, 스키드 스티어, 굴절식 조향과 가운데 바퀴(윤거 0)에는 형식 12 이상이 필요합니다
    .format-13 = 드래그 없는 자유 모드 클릭과 커서를 따라가는 드래그에는 형식 13 이상이 필요합니다
    .format-14 = 차체 굴절이 있는 앞바퀴 조향에는 형식 14 이상이 필요합니다
    .format-15 = 직사각형으로 된 유닛 차체 평면에는 형식 15 이상이 필요합니다
    .format-20 = 연결 분리 점에는 형식 20 이상이 필요합니다
    .format-22 = 굴절각에 따른 뒤차축 조향과 신축식 견인봉의 적재물에는 형식 22 이상이 필요합니다
    .format-23 = 선을 따라가는 클릭에는 형식 23 이상이 필요합니다
    .bad-uncoupling = { $point }번 점에서 연결 분리하지만 마지막 클릭은 { $last }번입니다
    .uncoupled-rigid = 트레일러가 없는 차량을 연결 분리합니다
    .bad-profile = 속도 프로파일이 올바르지 않습니다: { $why }

## STLN CUSTOM: "차량 만들기" 대화상자

# .suggested-name: 제안하는 이름. 기본 차량의 이름에 표시를 붙인 것.
# .own-vehicle-of와 .copy-*: 사용자 차량 파일에 쓰는 출처. 제원표가 출처를 그리므로 한국어 인터페이스에서는 영어로 쓴다.
# .copy-*: id는 반각 큰따옴표로 감싼다("id"). Steerline은 그것을 다시 읽어 원래 차량을 찾는다.
custom =
    .title = 차량 만들기
    .save = 저장
    .prompt = "차량 만들기" 대화상자를 완료하세요:
    .name = 차량 이름:
    .suggested-name = { $base } (사용자)
    .suggested-name-numbered = { $base } (사용자 { $n })
    .measures-metres = 치수(미터)
    .measures-metres-degrees = 치수(미터와 도)
    .unit-metres = 유닛 { $unit }(미터)
    .unit-metres-degrees = 유닛 { $unit }(미터와 도)
    .angles = 각도(도)
    .length = 전체 길이(m):
    .width = 차체 너비(m):
    .height = 전체 높이(m, 모르면 0):
    .front-overhang = 앞 오버행(범퍼에서 차축까지)(m):
    .front-of-hitch = 연결점 앞부분(m, 연결점 뒤에서 시작하면 음수):
    .wheelbase = 축간거리(m):
    .front-to-rear-axle = 앞끝에서 뒤차축까지(m):
    .rear-overhang = 뒤 오버행(차축에서 범퍼까지)(m):
    .corner-chamfer = 모서리 둥글림 / 모따기(m):
    .front-axle-position = 앞끝에서 앞차축까지(m):
    .front-track = 앞 윤거(m):
    .front-tyre = 앞 타이어 폭(m):
    .rear-track = 뒤 윤거(m):
    .rear-tyre = 뒤 타이어 폭(m):
    .counter-phase-front-lock = 역위상 앞바퀴 최대 조향각도(°):
    .counter-phase-rear-lock = 역위상 뒷바퀴 최대 조향각도(°):
    .bogie-lock = 조향 대차 최대 각도(°):
    .articulation-joint = 굴절점, 앞차축 뒤(m):
    .frame-articulation = 차체 굴절 최대 각도(°):
    .articulation-ratio = 굴절각에 대한 뒤차축 조향각도의 비율:
    .reach-hitch = 견인봉 연결점, 적재 받침 뒤(m):
    .hitch = 연결점, 뒤차축 뒤(m):
    .towed = 연결점에서 차축까지(m):
    .between-bunks = 두 적재 받침 사이(m):
    .max-steer = 최대 조향각도(°)
    .two-wheel-front-lock = 2륜 조향 모드의 앞바퀴 최대 조향각도(°)
    .max-rear-steer = 뒷바퀴 최대 조향각도(°)
    .skid-steer-angle = 스키드 스티어의 등가 기구학적 각도(°)
    .articulated-steer-angle = 굴절식 조향의 앞차축 기구학적 각도(°)
    .front-wheel-steer = 차체에 대한 앞바퀴 최대 각도(°)
    .max-articulation = 최대 굴절각(°)
    .field-label = { $label }:
    .unit-label = 유닛 { $unit }: { $label }
    .unit-prefix = 유닛 { $unit }:
    .reserved-id = id "{ $id }": 사용할 수 없습니다. Windows가 장치 이름으로 예약한 이름입니다.
    .invalid-id = id "{ $id }": 사용할 수 없습니다. 악센트 없는 영문자, 숫자, "-", "_"만 쓰고 공백은 넣지 마세요.
    .taken-id = id가 "{ $id }"인 차량이 이미 있습니다(라이브러리 또는 사용자 차량).
    .name-missing = 차량 이름을 입력하세요.
    .not-text = "{ $key }": 텍스트여야 합니다.
    .measure-not-a-number = 치수 "{ $measure }": 숫자가 아닙니다.
    .measures-do-not-fit = 치수가 맞지 않습니다: { $reason }
    .no-folder = 사용자 차량 폴더를 찾을 수 없습니다.
    .not-saved = 차량을 저장하지 않았습니다: { $error }.
    .own-vehicle-of = { $base } 기반 사용자 차량
    .copy-unchanged = "{ $id }"의 복사본, 치수 변경 없음
    .copy-changed = "{ $id }"의 복사본, 사용자가 치수 변경
    .copy-unchanged-of = "{ $id }"의 복사본("{ $origin }" 기반), 치수 변경 없음
    .copy-changed-of = "{ $id }"의 복사본("{ $origin }" 기반), 사용자가 치수 변경
    .height-rule = 기본 차량 "{ $base }"에서 가져옴: 그 차량의 높이이며 "차량 만들기"에서 바꾸지 않았지만, 유닛의 길이나 너비는 바뀌었습니다.

## 엔진이 알리는, 올바르지 않은 차량과 그 뒷바퀴 조향, 차량 파일에 관한
## 내용. 각 $field는 이미 이름이 붙어 들어온다: 파일에서는 키와 함께
## "뒤 오버행 (rear_overhang)", "차량 만들기" 대화상자에서는 레이블만.
## 숫자는 이미 적힌 채로 들어온다.

engine =
    .unit-in-file = 유닛 { $unit }:
    .not-a-number = 숫자 아님
    .infinity = 무한대
    .minus-infinity = 음의 무한대
    .missing = 없음
    .is = 값 { $value }
    .no-units = 차량에 유닛이 없습니다
    .max-steer = { $field }: { $value }, 범위 (0°, 80°)를 벗어납니다
    .max-articulation = { $field }: 유한하고 음수가 아니어야 합니다(값: { $value })
    .rear-steering = { $field }: { $error }
    .not-finite = { $field }: 유한해야 합니다(값: { $value })
    .not-positive = { $field }: 양수여야 합니다(값: { $value })
    .negative = { $field }: 유한하고 음수가 아니어야 합니다(값: { $value })
    .height = { $field }: 양수여야 합니다(값: { $value })
    .height-source = 높이에는 출처와 출처 내 위치가 필요합니다({ $document }, { $locator })
    .height-rule = 참고 높이에는 산정 근거가 필요합니다({ $rule })
    .missing-steer-axle = { $field }: 필수입니다
    .steer-axle-at-front = { $position_field }({ $position })의 값은 { $front_field }({ $front })의 값과 같아야 합니다
    .wheelbase = { $field }: 양수여야 합니다(값: { $value })
    .joint = { $field }: { $joint_field }의 위치는 두 차축 사이, 앞차축 뒤 0 m 초과 { $wheelbase } m 미만이어야 합니다(값: { $value })
    .steer-axle-on-towed = { $field }: 유닛 1이나 적재물의 트레일러에만 쓸 수 있습니다
    .guided-axle = { $field }: 적재 받침 위치이거나 그 앞이어야 하고, 뒤차축보다 { $least } m 이상 앞이어야 합니다
    .towed-front = { $front_field }({ $front })의 값은 { $axle_field } − { $towed_field }({ $from_hitch }) 값과 같아야 합니다
    .towed-from-hitch = { $field }: 피견인 유닛에서는 필수이며 양수여야 합니다({ $given })
    .hitch = { $field }: 유닛이 { $next }번 유닛을 견인할 때는 필수이며 유한해야 합니다({ $given })
    .length = { $sum } = { $total }, { $length_field } = { $length }: 서로 맞지 않습니다
    .body = { $field }: { $error }
    .body-part = { $part }번 직사각형은 길이 안에 있고, 끝나기 전에 시작하며, 폭이 양수여야 합니다({ $from }에서 { $to } m까지, 폭 { $width } m)
    .body-gap = 유닛 앞끝에서 { $at } m 뒤를 덮는 직사각형이 없습니다
    .body-width = 가장 넓은 직사각형의 폭은 { $widest } m이며, { $width_field }({ $width } m)의 값과 같아야 합니다
    .body-chamfer = 모서리가 각져 있습니다: { $chamfer }의 값은 0이어야 합니다
    .body-wheels = { $axle }에서 폭이 { $width } m로, 바퀴({ $wheels } m)보다 좁습니다
    .rear-only-needs-rigid = 뒤차축만 조향하려면 차체가 하나인 비굴절 차량이어야 합니다
    .skid-steer-needs-rigid = 스키드 스티어에는 차체가 하나인 비굴절 차량이 필요합니다
    .articulation-needs-one-body = 굴절식 조향에는 하나의 차체로 그린 차량이 필요합니다
    .counter-phase-needs-rigid = 역위상 조향에는 차체가 하나인 비굴절 차량이 필요합니다
    .front-lock-range = { $field }: 0°와 80° 사이여야 합니다(양 끝 제외)
    .rear-lock-range = { $field }: 0°와 90° 사이여야 합니다(양 끝 제외)
    .lock-ratio = 조향각도 사이의 비율이 범위를 벗어납니다
    .articulation-range = { $field }: 0°에서 { $limit } 사이여야 합니다(양 끝 제외)
    .manual-needs-towed-unit = 수동 대차 조향에는 피견인 유닛이 필요합니다
    .max-angle-range = { $field }: 0°와 90° 사이여야 합니다(양 끝 제외)
    .angle-over-limit = 각도 { $angle }: 한계(±{ $limit })를 넘습니다
    .articulation-steer-needs-towed-unit = 굴절각에 따른 뒤차축 조향에는 피견인 유닛이 필요합니다
    .articulation-steer-range = { $field }: 0보다 크고 2 이하여야 합니다
    .reach-needs-trailer = 신축식 견인봉의 적재물은 견인 유닛과 그 트레일러 사이에 있어야 합니다
    .reach-range = { $field }: 0보다 커야 하고, 견인봉이 유도하는 차축까지의 길이가 { $reach } m 이상이어야 합니다
    .reach-bunk = 적재물의 { $hitch }의 값은 0이어야 하고, 그 트레일러에 "{ $axle }" 필드가 없으면 트레일러의 { $towed }의 값도 0이어야 합니다
    .reach-trailer-steering = 적재물의 트레일러에는 쓸 수 없습니다
    .no-counter-phase = 이 유닛에는 역위상 뒷바퀴 조향이 없습니다.
    .no-manual = 이 유닛에는 수동 뒤차축 조향이 없습니다.
    .at-line = { $line }행: { $what }
    .prefixed = { $subject }: { $detail }
    .missing-field = "{ $field }" 필드가 없습니다
    .duplicate-key = "{ $field }" 필드가 중복되었습니다
    .not-a-number-value = 값의 형식이 예상과 다릅니다: 숫자여야 합니다
    .wrong-type = 값의 형식이 예상과 다릅니다
    .unknown-value = 알 수 없는 값: "{ $value }"
    .malformed = 올바른 TOML 파일이 아닙니다
    .folder-unreadable = 폴더를 읽지 못했습니다({ $why })
    .file-unreadable = 파일을 읽지 못했습니다({ $why })
    .io-not-found = 존재하지 않습니다
    .io-permission-denied = 권한이 거부되었습니다
    .io-already-exists = 같은 이름의 파일이 이미 있습니다
    .io-not-a-directory = 경로의 일부가 폴더가 아닌 파일입니다
    .io-is-a-directory = 파일이 아닌 폴더입니다
    .io-storage-full = 디스크가 가득 찼습니다
    .io-read-only = 디스크가 읽기 전용입니다
    .io-not-utf8 = UTF-8 텍스트가 아닙니다
    .io-code = 시스템 오류 { $code }
    .io-other = 시스템 오류
    .reserved-id = id "{ $id }": Windows가 장치 이름으로 예약한 이름입니다
    .invalid-id = id "{ $id }": 악센트 없는 영문자, 숫자, "-", "_"만 쓰세요
    .file-exists = { $path } 파일이 이미 있습니다
    .folder-not-created = { $path } 폴더를 만들지 못했습니다: { $why }
    .file-not-written = { $path }에 쓰지 못했습니다: { $why }

## 메시지가 이름을 드는 차량의 필드

field =
    .height-metres = 전체 높이
    .height-document = 높이 출처
    .height-locator = 높이 출처 내 위치
    .height-derived = 높이 산정 근거
    .length-sum = 앞 오버행 + 축간거리 + 뒤 오버행
    .wheelbase = 축간거리
    .steer-axle-position = 앞차축 위치
    .rear-axle-position = 뒤차축 위치
    .steer-axle-tyre = 앞차축 타이어
    .rear-axle-tyre = 뒤차축 타이어
    .steer-axle-track = 앞차축 윤거
    .rear-axle-track = 뒤차축 윤거
    .tyre-width = 타이어 폭
    .track = 윤거
    .position = 위치
    .hitch = 뒤차축 뒤 연결점
    .towed = 연결점에서 차축까지의 거리
    .front-overhang = 앞 오버행
    .rear-overhang = 뒤 오버행
    .corner-chamfer = 모서리 모따기
    .max-articulation = 최대 굴절각
    .max-steer = 최대 조향각도
    .rear-steering = 뒷바퀴 조향
    .front-lock = 역위상 앞바퀴 최대 조향각도
    .rear-lock = 역위상 뒷바퀴 최대 조향각도
    .max-angle = 조향 대차 최대 각도
    .joint = 굴절점
    .articulation-ratio = 굴절각에 대한 조향각도의 비율
    .reach-hitch = 견인봉 연결점
    .steer-axle = 앞차축
    .rear-axle = 뒤차축
    .length = 전체 길이
    .width = 차체 너비
    .body = 차체 평면
