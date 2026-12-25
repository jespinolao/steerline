# Steerline の日本語カタログ。原文であるスペイン語カタログ (es-ES) から
# 翻訳した。Steerline にない言語は、Open CAD Studio と同じく英語で表示する。
#
# キー (「=」の左) は翻訳しない。コマンド名 (STLN …)、レイヤー名
# (STEERLINE-…)、レコード名も翻訳しない。{ $value } はすべて同じ名前の
# まま残す。数値は小数点を使って書かれた状態で渡される。
#
# 図面に描く文字 (諸元表、速度プロファイル、テンプレートの注記) は英語で
# 描く。図面のフォントに日本語の字形があるとは限らないため。
#
# 用語: 道路構造令とその解説、道路運送車両の保安基準、審査事務規程の用語
# による: 設計車両、軸距、輪距、前端オーバハング、後端オーバハング、
# 最小回転半径、かじ取角度、片勾配、横すべり摩擦係数、拡幅、
# セミトレーラ連結車、けん引自動車。「ホイールベース」「トレッド」は使わない。

## プラグイン

plugin =
    .description = 車両の旋回軌跡: バスやトラックが旋回するときに平面図上で通過する範囲。

## 共通のテキスト

common =
    .ok = OK
    .close = 閉じる
    .cancel = キャンセル
    .point-not-valid = 点が無効です。
    .pick-an-entity = 軌跡の図形を選択してください。
    .pick-the-path = 軌跡を選択:

## リボン: グループとボタン。改行でラベルを 2 行に分ける。

ribbon =
    .vehicle = 車両
    .library = ライブラリ
    .create-vehicle =
        車両を
        作成
    .path = 軌跡
    .drive = 走行
    .follow =
        線に沿って
        走行
    .continue = 続行
    .continue-as-new = 新規として続行
    .copy-and-continue = コピーして続行
    .corner = コーナー
    .free = フリー
    .straight = 直進
    .arc = 円弧
    .reverse = 後退
    .edit = 編集
    .remove-segment = 区間を削除
    .change-vehicle =
        車両を
        変更
    .uncouple = 連結解除
    .couple = 連結
    .sheet = 諸元表
    .simulate = シミュレーション
    .profile = 速度プロファイル
    .clearance = 接触チェック
    .view-3d = 3D ビュー
    .delete = 削除
    .settings = 設定
    .commands = コマンド

## コマンドライン

commands =
    .extra-word = 余分な語「{ $word }」があります。
    .unknown = 不明なコマンド: { $command }。
    .action = 操作 <DRIVE>:
    .vehicle-id = 車両 ID <なし>:

## 「Steerline コマンド」ダイアログ (STLN COMMANDS): 各コマンドの働きを
## 1 行で。コマンドはプラグインが付け、翻訳しない。

help =
    .ask = 操作を尋ねます。Enter で走行します。
    .drive = 現在の車両を平面図上で走行させます。
    .follow = 現在の車両を描画済みの線に沿って走行させます。
    .continue = 軌跡をその終点から続けます。
    .continue-new = 別の軌跡の終点から新しい軌跡を作ります。元の軌跡は変わりません。
    .copy = 軌跡を複製し、そのコピーを続けます。
    .edit = 軌跡のクリック点を変更します。
    .remove-segment = 描画済みの軌跡の最後の区間を削除します。
    .change-vehicle = 指定した車両またはライブラリの車両で軌跡を作り直します。
    .uncouple = トレーラを一点に残し、けん引自動車だけで進みます。
    .couple = 連結解除した軌跡にトレーラを再び連結します。
    .free = 既定のモード: 車両がカーソルに追従します。
    .straight = 走行中、各点で現在の方向を保ちます。
    .arc = 半径一定の円弧。点で角度を決めます。
    .reverse = 走行中、後退と前進を切り替えます。
    .steering = 詳細設定: フリーと円弧の旋回半径。
    .sheet = 軌跡の横に車両の諸元表を描きます。
    .simulate = 速度を与えて軌跡をシミュレーションし、上に描きます。
    .profile = 軌跡に沿った走行速度。
    .clearance = 軌跡が縁石や障害物に接触する箇所に印を付けます。
    .view-3d = 軌跡上の 3D 車両を表示または非表示にします。
    .template = 車両の標準的な旋回。各半径を注記します。
    .corner = 任意の角度の旋回。進入、退出、注記付き。
    .style = 軌跡の色、線種、線の太さ、塗り潰し。
    .delete = 描画済みの軌跡を削除します。
    .library = 車両を一覧表示するか、現在の車両を設定します。
    .custom = 指定した車両または現在の車両からカスタム車両を定義します。
    .settings = 図面単位、横すべり摩擦係数の基準、軌跡のスタイル。
    .commands = これらのコマンドを一覧表示します。

commands-dialog =
    .title = Steerline コマンド
    .prompt = 「Steerline コマンド」ダイアログを閉じてください:

## 現在の車両と進行中の走行

steerline =
    .no-drive = 進行中の走行はありません。
    .other-drawing = その走行は別の図面のものでした。
    .not-found-with-rejected = { $error } 拒否されたカスタム車両: { $reasons }
    .no-such-vehicle = id が「{ $id }」の車両はありません。
    .rejected = カスタム車両が拒否されました: { $reason }
    .current-vehicle-missing = 現在の車両「{ $id }」が見つかりません。

## STLN FINISH

mailbox =
    .nothing = Steerline で終了する処理はありません。
    .superseded = 何も描画されませんでした: 別のコマンドが先に開始されました。
    .other-drawing = 何も描画されませんでした: 軌跡は別の図面のものでした。

## セッション間で記憶する内容

remember =
    .not-saved = 現在の車両を { $path } に保存できませんでした。

## 図面の単位: OCS の名前 (その ja-JP カタログ)

units =
    .from-drawing = 図面から
    .millimeters = ミリメートル
    .centimeters = センチメートル
    .meters = メートル
    .kilometers = キロメートル
    .inches = インチ
    .feet = フィート
    .miles = マイル
    .yards = ヤード

## 保存したレコード (設定またはスタイル) を読み込めない理由

record =
    .unknown-format = 形式が不明です
    .cut-or-invalid = テキストが途切れているか無効です
    .newer = より新しい Steerline で保存されています (形式 { $version }、このバージョンは { $known } まで読み込めます)
    .missing-data = 値が欠けているか、想定した形式ではありません
    .no-version = バージョンが記載されていません

## ユニットの高さの出典

height =
    .published = メーカー
    .design = 基準
    .reference = 参考
    .declared = ユーザー入力
    .no-source = 出典なし

## STLN SETTINGS と STLN STYLE: ダイアログとその 3 つのセクション

settings =
    .title = Steerline 設定
    .units = 単位
    .drawing-units = 図面単位:
    .standard = 基準
    .side-friction-table = 横すべり摩擦係数の表:
    .style = スタイル
    .prompt = 「Steerline 設定」ダイアログに入力してください:

## 横すべり摩擦係数の基準: 設定の一覧での名前、ダイアログの注記・諸元表・
## 速度プロファイルでの短い名前、およびより新しいバージョンで保存された表の
## エラー。基準の名前は翻訳しない。

standard =
    .mop = MOP (チリ)
    .aashto = AASHTO (米国)
    .es-3-1-ic = Norma 3.1-IC (スペイン)
    .fr-setra-2006 = Sétra 2006, confort (フランス)
    .it-dm-2001-extraurbane = DM 2001 extraurbane (イタリア)
    .it-dm-2001-urbane = DM 2001 urbane (イタリア)
    .jp-kozorei = Kozorei (日本)
    .kr-gujo = Gujo Gyuchik (韓国)
    .cn-cjj-37 = CJJ 37-2012 (中国)
    .mx-nom-004 = NOM-004-SEDATU-2023 (メキシコ)
    .mx-sct-2018 = SCT 2018, intersecciones (メキシコ)
    .pe-dg-2018 = DG-2018 (ペルー)
    .br-dner-1999 = DNER 1999 (ブラジル)
    .au-mrwa-2026 = MRWA 2026 (西オーストラリア州)
    .au-austroads-2026 = Austroads 2026 (オーストラリア)
    .se-vgu-2024 = VGU 2024 (スウェーデン)
    .fi-lo-30 = LO 30/2013 (フィンランド)
    .pl-wr-d-24 = WR-D-24-2 (ポーランド)
    .no-v120 = N-V120 (ノルウェー)
    .tw-motc-2026 = MOTC 2026 (台湾)
    .dk-vejregler-2023 = Vejregler 2023 (デンマーク)
    .ca-bc-moti-2019 = BC MoTI 2019 (カナダ)
    .ke-rdm-2025 = RDM 1.3 (ケニア)
    .py-mopc-2019 = MOPC 2019 (パラグアイ)
    .id-pdgj-2021 = PDGJ 2021 (インドネシア)
    .il-hanchayot-2020 = Hanchayot 2020 (イスラエル)
    .za-red-book-2000 = Red Book 2000 (南アフリカ)
    .gh-rdg-2023 = RDG 2023 (ガーナ)
    .hn-soptravi-1996 = SOPTRAVI 1996 (ホンジュラス)
    .am-hhshn-2022 = HHShN 32-01 (アルメニア)
    .mz-ane-2019 = ANE 2019 (モザンビーク)
    .us-ca-hdm-2023 = HDM 2023 (カリフォルニア州)
    .tz-rgdm-2011 = RGDM 2011 (タンザニア)
    .zm-rda-2019 = RDA 2019 (ザンビア)
    .mw-lvrm-2020 = LVRM 2020 (マラウイ)
    .et-era-2013 = ERA 2013 (エチオピア)
    .ss-mrb-2013 = MRB 2013 未舗装 (南スーダン)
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
    .ss-mrb-2013-short = MRB 2013 未舗装
    .newer = 図面の横すべり摩擦係数の表はより新しい Steerline で保存されています。

## STLN LIBRARY: 車両ライブラリのダイアログ

library =
    .title = 車両ライブラリ — 現在の車両を選択
    .change-title = 車両ライブラリ — 車両を変更
    .select = 車両を選択
    .prompt = ダイアログで車両を選択してください:
    .no-vehicles = 使用できる車両がありません。
    .category = カテゴリ / 基準
    .vehicle = 車両
    .view = 表示
    .view-side = 側面
    .view-plan = 平面
    .view-3d = 3D
    .dimensions = 寸法
    .turning-and-configuration = 旋回と構成
    .overall-length = 全長
    .width = 全幅
    .max-width = 最大幅
    .wheelbase = 軸距
    .wheelbase-unit-1 = 軸距 · ユニット 1
    .front-overhang = 前端オーバハング
    .front-overhang-unit-1 = 前端オーバハング · ユニット 1
    .rear-overhang = 後端オーバハング
    .rear-overhang-unit-1 = 後端オーバハング · ユニット 1
    .overall-height = 全高
    .height-of-unit = 高さ · ユニット { $unit }
    .no-data = データなし
    .min-front-axle-radius = 前軸中心の最小回転半径
    .outer-tyre-radius = 前外輪のタイヤ外縁までの半径
    .max-steer = 最大かじ取角度
    .steering = かじ取方式
    .rear-only = 後軸のみ
    .skid-steer = スキッドステア
    .articulated = 車体屈折式
    .front-steer-articulated = 前輪かじ取と車体屈折
    .outer-front-wheel-radius = 前外輪中心までの半径
    .rear-lock = 後輪の最大切れ角
    .max-articulation = 最大屈折角
    .variant = 仕様
    .market = 市場

## ライブラリ: 一覧のカテゴリ。「市販車」: 販売中の車両で、メーカーの
## データによる。

category =
    .all = すべてのカテゴリ
    .redevu = チリ — REDEVU
    .red-urban = チリ — RED 路線バス
    .aashto = AASHTO
    .dg2018 = DG-2018
    .es-3-1-ic = スペイン — 3.1-IC
    .jp-kozorei = 日本 — Kozorei
    .kr-gujo = 韓国 — Gujo Gyuchik
    .cn-jtg-d20 = 中国 — JTG D20
    .mx-sct = メキシコ — SCT
    .br-dnit = ブラジル — DNIT
    .au-austroads = オーストラリア — Austroads
    .nz-rts18 = ニュージーランド — RTS 18
    .se-vgu = スウェーデン — VGU
    .fi-vayla = フィンランド — Väylävirasto
    .pl-wrd31 = ポーランド — WR-D-31-1
    .no-n100 = ノルウェー — N100
    .tw-motc = 台湾 — MOTC
    .dk-vejregler = デンマーク — Vejregler
    .ca-bc-moti = カナダ (ブリティッシュコロンビア州) — BC MoTI
    .hk-tpdm = 香港 — TPDM
    .ke-rdm = ケニア — RDM 1.3
    .nl-crow = オランダ — CROW
    .ss-mrb = 南スーダン — MRB
    .lr-mpw = リベリア — MPW
    .sl-slra = シエラレオネ — SLRA
    .ug-urdm = ウガンダ — URDM
    .et-era = エチオピア — ERA
    .lt-r3601 = リトアニア — R 36-01
    .la-rdm = ラオス — RDM
    .mw-lvrm = マラウイ — LVRM
    .ng-fmw = ナイジェリア — FMW
    .zm-rda = ザンビア — RDA
    .tz-rgdm = タンザニア — RGDM
    .ca-on-mto = カナダ (オンタリオ州) — MTO
    .ca-ab-hgdg = カナダ (アルバータ州) — HGDG
    .us-ca-hdm = 米国 (カリフォルニア州) — HDM
    .ua-hbn = ウクライナ — HBN V.2.3-555
    .mz-ane = モザンビーク — ANE
    .am-hhshn = アルメニア — HHShN 32-01
    .hr-hc = クロアチア — HC
    .hn-soptravi = ホンジュラス — SOPTRAVI
    .gh-rdg = ガーナ — RDG
    .is-vhr = アイスランド — Veghönnunarreglur
    .sk-ssc = スロバキア — SSC
    .cz-metodika = チェコ — Metodika 2015
    .za-redbook = 南アフリカ — Red Book 2000
    .il-hanchayot = イスラエル — Hanchayot
    .lv-lvc = ラトビア — LVC
    .ie-dngeo = アイルランド — DN-GEO-03060
    .id-pdgj = インドネシア — PDGJ
    .car = 市販車 — 乗用車 / セダン
    .suv = 市販車 — SUV
    .pickup = 市販車 — ピックアップ
    .van = 市販車 — バン
    .truck = 市販車 — トラック
    .tractor = 市販車 — けん引自動車
    .bus = 市販車 — バス
    .motorcycle = 市販車 — 二輪・三輪車
    .cycles = 市販車 — 自転車
    .commercial = 市販車
    .emergency = 特殊車両 — 緊急車両
    .fire = 特殊車両 — 消防
    .port = 特殊車両 — 港湾
    .heavy-haulage = 特殊車両 — 重量物輸送
    .mining = 特殊車両 — 鉱山
    .mobile-crane = 特殊車両 — 移動式クレーン
    .construction = 特殊車両 — 建設機械
    .custom = カスタム

## 車両の名前: 車両 id ごとに `vehicle` の属性を 1 つ (スペイン語は各車両
## ファイルの名前を読む)。トレーラを外した車両にはこの印が付く。

names =
    .uncoupled = { $name } (トレーラなし)

## 収録車両、id 順。基準とメーカーの名前はそのまま、モデル名はメーカーの
## 表記どおり。括弧内の説明は翻訳し、その中の市場は `market` のものと同じに
## する (ライブラリは市場を別に表示する)。名前の括弧は半角で、前に空白を
## 入れる。小数は小数点で書く。

vehicle =
    .aashto-a-bus = 連節バス A-BUS 18.29 m (AASHTO)
    .aashto-bus-12 = 都市間バス BUS-12 12.36 m (AASHTO)
    .aashto-bus-14 = 都市間バス BUS-14 13.86 m (AASHTO)
    .aashto-city-bus = 路線バス CITY-BUS 12.19 m (AASHTO)
    .aashto-mh = キャンピング車 MH 9.15 m (AASHTO)
    .aashto-mh-b = キャンピング車とボートトレーラ MH/B 16.16 m (AASHTO)
    .aashto-p = 乗用車 P 5.79 m (AASHTO)
    .aashto-p-b = 乗用車とボートトレーラ P/B 12.80 m (AASHTO)
    .aashto-p-t = 乗用車とキャンピングトレーラ P/T 14.84 m (AASHTO)
    .aashto-s-bus-11 = スクールバス S-BUS-11 10.91 m (AASHTO)
    .aashto-s-bus-12 = スクールバス S-BUS-12 12.19 m (AASHTO)
    .aashto-su-12 = 3軸トラック SU-12 12.04 m (AASHTO)
    .aashto-su-9 = 2軸トラック SU-9 9.14 m (AASHTO)
    .aashto-wb-12 = セミトレーラ連結車 WB-12 13.87 m (AASHTO)
    .aashto-wb-19 = セミトレーラ連結車 WB-19 21.03 m (AASHTO)
    .aashto-wb-20 = セミトレーラ連結車 WB-20 22.40 m (AASHTO)
    .aashto-wb-20d = ダブル連結車 WB-20D 22.04 m (AASHTO)
    .aashto-wb-28d = Rocky Mountain ダブル連結車 WB-28D 29.67 m (AASHTO)
    .aashto-wb-33d = Turnpike ダブル連結車 WB-33D 34.75 m (AASHTO)
    .am-hhshn-automovil = 乗用車 4.90 m (HHShN 32-01)
    .am-hhshn-bus = 3軸バス 15.00 m (HHShN 32-01)
    .am-hhshn-camion = トラック 12.00 m (HHShN 32-01)
    .am-hhshn-camion-remolque = フルトレーラ連結車 19.80 m (HHShN 32-01)
    .am-hhshn-semirremolque = セミトレーラ連結車 16.50 m (HHShN 32-01)
    .au-austroads-automovil = 乗用車 5.20 m (Austroads)
    .au-austroads-automovil-remolque = 乗用車とトレーラ 17.60 m (Austroads)
    .au-austroads-bitren-25 = Bダブル連結車 25.00 m (Austroads)
    .au-austroads-bitren-26 = Bダブル連結車 26.00 m (Austroads)
    .au-austroads-bus-articulado = 連節バス 19.00 m (Austroads)
    .au-austroads-bus-rigido-largo = 長尺バス 14.50 m (Austroads)
    .au-austroads-camion-bus-rigido = 単車のトラックまたはバス 12.50 m (Austroads)
    .au-austroads-semirremolque = セミトレーラ連結車 19.00 m (Austroads)
    .au-austroads-semirremolque-largo = 長尺セミトレーラ連結車 25.00 m (Austroads)
    .au-austroads-tren-tipo-1 = I型ロードトレイン 36.20 m (Austroads)
    .au-austroads-tritren = Bトリプル連結車 35.40 m (Austroads)
    .au-austroads-vehiculo-servicio = サービス車両 8.80 m (Austroads)
    .br-dnit-bt7 = 7軸ダブル連結車 BT7 19.80 m (DNIT)
    .br-dnit-bt9 = 9軸ダブル連結車 BT9 25.00 m (DNIT)
    .br-dnit-btl = 長尺9軸ダブル連結車 BTL 30.00 m (DNIT)
    .br-dnit-ca = セミトレーラ連結車 CA 18.60 m (DNIT)
    .br-dnit-cg = 車両運搬用セミトレーラ連結車 CG 22.40 m (DNIT)
    .br-dnit-co = 従来型のトラックまたはバス CO 9.10 m (DNIT)
    .br-dnit-o = 長尺路線バス O 12.20 m (DNIT)
    .br-dnit-or = 都市間バス OR 14.00 m (DNIT)
    .br-dnit-vp = 小型車両 VP 5.80 m (DNIT)
    .ca-ab-hgdg-automovil = 乗用車 P 5.80 m (HGDG)
    .ca-ab-hgdg-automovil-casa-rodante = 乗用車とキャンピングトレーラ Pt 14.90 m (HGDG)
    .ca-ab-hgdg-bitren-wb23 = Bダブル連結車 WB-23 25.00 m (HGDG)
    .ca-ab-hgdg-bus-articulado = 連節バス A-BUS 18.40 m (HGDG)
    .ca-ab-hgdg-bus-interurbano = 都市間バス I-BUS 12.20 m (HGDG)
    .ca-ab-hgdg-bus-urbano = 路線バス BUS 12.10 m (HGDG)
    .ca-ab-hgdg-camion = 2軸トラック SU9 9.10 m (HGDG)
    .ca-ab-hgdg-doble-wb28 = Rocky Mountain ダブル連結車 WB-28 31.00 m (HGDG)
    .ca-ab-hgdg-doble-wb36 = Turnpike ダブル連結車 WB-36 38.00 m (HGDG)
    .ca-ab-hgdg-semirremolque-wb12 = セミトレーラ連結車 WB-12 15.20 m (HGDG)
    .ca-ab-hgdg-semirremolque-wb15 = セミトレーラ連結車 WB-15 16.70 m (HGDG)
    .ca-ab-hgdg-semirremolque-wb17 = セミトレーラ連結車 WB-17 19.50 m (HGDG)
    .ca-ab-hgdg-semirremolque-wb21 = セミトレーラ連結車 WB-21 25.00 m (HGDG)
    .ca-ab-hgdg-tracto-maderero = jeep ドリー付き木材運搬用ポールトレーラ連結車 LOG 30.50 m (HGDG)
    .ca-ab-hgdg-triple-wb33 = トリプル連結車 WB-33 35.00 m (HGDG)
    .ca-bc-camion-maderero = 木材運搬用フルトレーラ連結車 LG3 21.78 m (BC MoTI)
    .ca-bc-doble-rmd31 = Rocky Mountain ダブル連結車 RMD31 31.00 m (BC MoTI)
    .ca-bc-doble-rmd32 = Rocky Mountain ダブル連結車 RMD32 32.00 m (BC MoTI)
    .ca-bc-doble-tpd41 = Turnpike ダブル連結車 TPD41 40.97 m (BC MoTI)
    .ca-bc-semirremolque-wb15 = セミトレーラ連結車 WB-15 19.55 m (BC MoTI)
    .ca-bc-semirremolque-wb24 = セミトレーラ連結車 WB-24 34.70 m (BC MoTI)
    .ca-bc-tracto-maderero = jeep ドリー付き木材運搬用ポールトレーラ連結車 LG5 22.67 m (BC MoTI)
    .ca-on-mto-bus = 都市間バス B-12 12.20 m (MTO)
    .ca-on-mto-doble-lcv = Turnpike ダブル連結車 LCV 40.00 m (MTO)
    .ca-on-mto-semirremolque-wb15 = セミトレーラ連結車 WB-15 16.80 m (MTO)
    .ca-on-mto-semirremolque-wb175 = セミトレーラ連結車 WB-17.5 19.50 m (MTO)
    .ca-on-mto-semirremolque-wb205 = セミトレーラ連結車 WB-20.5 22.30 m (MTO)
    .cn-jtg-d20-bus-articulado = 連節バス 18.00 m (JTG D20)
    .cn-jtg-d20-camion = トラック 12.00 m (JTG D20)
    .cn-jtg-d20-turismo = 乗用車 6.00 m (JTG D20)
    .cz-metodika-automovil = 乗用車 O1 4.74 m (Metodika 2015)
    .cz-metodika-bus-3-ejes = 3軸バス BUS15 14.95 m (Metodika 2015)
    .cz-metodika-camion = トラック N2 10.10 m (Metodika 2015)
    .cz-metodika-semirremolque = セミトレーラ連結車 NS 16.50 m (Metodika 2015)
    .dg2018-b2 = 2軸バス B2 13.20 m (DG-2018)
    .dg2018-b3-1 = 3軸バス B3-1 14.00 m (DG-2018)
    .dg2018-b4-1 = 4軸バス B4-1 15.00 m (DG-2018)
    .dg2018-ba-1 = 連節バス BA-1 18.30 m (DG-2018)
    .dg2018-c2r1 = フルトレーラ連結車 C2R1 23.00 m (DG-2018)
    .dg2018-t2s1 = セミトレーラ連結車 T2S1 20.50 m (DG-2018)
    .dg2018-t3s2s1s2 = ダブル連結車 T3S2S1S2 23.00 m (DG-2018)
    .dg2018-t3s2s2 = ダブル連結車 T3S2S2 23.00 m (DG-2018)
    .dg2018-t3s3 = セミトレーラ連結車 T3S3 20.50 m (DG-2018)
    .dk-vr-automovil = 乗用車 4.80 m (Vejregler)
    .dk-vr-bus-12 = バス 12.00 m (Vejregler)
    .dk-vr-bus-13 = 3軸バス 13.70 m (Vejregler)
    .dk-vr-bus-15 = 3軸バス 15.00 m (Vejregler)
    .dk-vr-bus-biarticulado = 2連節バス 25.00 m (Vejregler)
    .dk-vr-camion = トラック 12.00 m (Vejregler)
    .dk-vr-camion-recolector = ごみ収集車 9.62 m (Vejregler)
    .dk-vr-camion-remolque = フルトレーラ連結車 18.75 m (Vejregler)
    .dk-vr-casa-rodante = キャンピング車 7.50 m (Vejregler)
    .dk-vr-semirremolque = セミトレーラ連結車 16.50 m (Vejregler)
    .dk-vr-tractor-barredor = 清掃用トラクタとトレーラ 6.86 m (Vejregler)
    .dk-vr-transporte-especial = 特殊セミトレーラ連結車 22.00 m (Vejregler)
    .dk-vr-tren-modular = モジュール式Bダブル連結車 25.18 m (Vejregler)
    .es31ic-autobus-articulado = 連節バス 18.75 m (3.1-IC)
    .es31ic-autobus-rigido = 3軸バス 15.00 m (3.1-IC)
    .es31ic-camion-ligero = 軽量トラック 10.55 m (3.1-IC)
    .es31ic-furgon = バン 6.35 m (3.1-IC)
    .es31ic-tren-de-carretera = フルトレーラ連結車 18.75 m (3.1-IC)
    .es31ic-turismo = 乗用車 4.80 m (3.1-IC)
    .es31ic-vehiculo-articulado = セミトレーラ連結車 16.50 m (3.1-IC)
    .et-era-bus = バス DV3 12.10 m (ERA)
    .et-era-camion = トラック DV2 11.00 m (ERA)
    .et-era-semirremolque = セミトレーラ連結車 DV4 15.00 m (ERA)
    .et-era-utilitario = 四輪駆動ユーティリティ車 DV1 5.80 m (ERA)
    .fi-vayla-automovil = 乗用車 5.00 m (Väylävirasto)
    .fi-vayla-bus = バス 13.50 m (Väylävirasto)
    .fi-vayla-camion = トラック 8.00 m (Väylävirasto)
    .fi-vayla-camion-remolque = フルトレーラ連結車 30.60 m (Väylävirasto)
    .fi-vayla-semirremolque-remolque = ダブル連結車 34.50 m (Väylävirasto)
    .fi-vayla-tren-modular = モジュール式フルトレーラ連結車 25.25 m (Väylävirasto)
    .ficha-ambulancia-sprinter-419 = Mercedes-Benz Sprinter 419 CDI · 救急車 L3H2 (国際)
    .ficha-automovil-toyota-auris = Toyota Auris T2 · 15インチホイール (英国)
    .ficha-automovil-toyota-aygo-x = Toyota Aygo X 1.0 · 17インチホイール (英国)
    .ficha-automovil-toyota-corolla-hatch-2023 = Toyota Corolla Hatchback 2023 · 16インチホイール (英国)
    .ficha-automovil-toyota-corolla-touring-2023 = Toyota Corolla Touring Sports 2023 · 16インチホイール (英国)
    .ficha-automovil-toyota-gt86-2017 = Toyota GT86 2017 · 17インチホイール (欧州)
    .ficha-automovil-toyota-prius-2021 = Toyota Prius 2021 · 15インチホイール (英国)
    .ficha-automovil-toyota-yaris-2022 = Toyota Yaris Hybrid 2022 · 16インチホイール (英国)
    .ficha-barredora-schmidt-swingo-200 = Schmidt Swingo 200+ · ブラシ2本 (国際)
    .ficha-bicicleta = 自転車
    .ficha-bomberos-rosenbauer-l32a-xs = Rosenbauer L32A-XS · 32 m はしご、MB Econic 2635 L 6×2/4 ENA シャシ (国際)
    .ficha-bomberos-unimog-u5023-varus = Mercedes-Benz Unimog U 5023 · Schlingmann VARUS TLF-W (オーバハングは推定)
    .ficha-bus-alexander-dennis-enviro200-108 = Alexander Dennis Enviro200 · 10.8 m (英国)
    .ficha-bus-alexander-dennis-enviro200-89 = Alexander Dennis Enviro200 · 8.9 m (英国)
    .ficha-bus-alexander-dennis-enviro400-115 = Alexander Dennis Enviro400 · 2階建て 11.5 m (英国)
    .ficha-bus-alexander-dennis-enviro400ev = Alexander Dennis Enviro400EV · 2階建て 11.1 m (英国)
    .ficha-bus-alexander-dennis-enviro400ev-londres = Alexander Dennis Enviro400EV · 2階建て 10.5 m、ロンドン (英国)
    .ficha-bus-bluebus-12 = Bluebus 12 m (フランス)
    .ficha-bus-eletra-basico-piso-alto = Eletra e-Bus Básico Piso Alto (ブラジル)
    .ficha-bus-eletra-basico-piso-baixo = Eletra e-Bus Básico Piso Baixo (ブラジル)
    .ficha-bus-eletra-escolar = Eletra e-Bus Escolar (ブラジル)
    .ficha-bus-fuso-aero-star-mp38fkfw = Mitsubishi Fuso Aero Star · 2PG-MP38FKFW、軸距 4.995 m (日本)
    .ficha-bus-fuso-aero-star-mp38fmfw = Mitsubishi Fuso Aero Star · 2PG-MP38FMFW、軸距 5.55 m (日本)
    .ficha-bus-fuso-rosa-lwb-standard = Fuso Rosa LWB Standard · 軸距 4.55 m (オーストラリア)
    .ficha-bus-fuso-rosa-swb-22 = Fuso Rosa SWB Deluxe · 22席 (オーストラリア)
    .ficha-bus-heuliez-gx-337-elec = Heuliez GX 337 ELEC (フランス)
    .ficha-bus-heuliez-gx-437-elec = Heuliez GX 437 ELEC (フランス)
    .ficha-bus-irizar-ie-bus-12 = Irizar ie bus 12 m (国際)
    .ficha-bus-irizar-ie-tram-12 = Irizar ie tram 12 m (国際)
    .ficha-bus-irizar-ie-tram-18 = Irizar ie tram 18 m (国際)
    .ficha-bus-isuzu-erga-ev-lv828l1 = Isuzu Erga EV · ZAC-LV828L1 (日本)
    .ficha-bus-isuzu-erga-lv290n5 = Isuzu Erga · 2WG-LV290N5、軸距 5.3 m (日本)
    .ficha-bus-isuzu-erga-lv290q5 = Isuzu Erga · 2WG-LV290Q5、軸距 6.0 m (日本)
    .ficha-bus-isuzu-erga-mio-lr290j6 = Isuzu Erga Mio · 2WG-LR290J6 (日本)
    .ficha-bus-iveco-urbanway-12-gnc = IVECO Urbanway 12 m CNG (フランス)
    .ficha-bus-iveco-urbanway-18-gnc = IVECO Urbanway 18 m CNG (フランス)
    .ficha-bus-marcopolo-paradiso-1800dd = Marcopolo Paradiso G8 1800 DD · 2階建てバス 15 m 8×2 (国際)
    .ficha-bus-menarini-citymood-10 = Menarini Citymood 10 (イタリア)
    .ficha-bus-menarini-citymood-12 = Menarini Citymood 12 (イタリア)
    .ficha-bus-menarini-citymood-12e = Menarini Citymood 12e (イタリア)
    .ficha-bus-menarini-citymood-18 = Menarini Citymood 18 (国際)
    .ficha-bus-mercedes-benz-citaro-k = Mercedes-Benz Citaro K (英国)
    .ficha-bus-mercedes-benz-ecitaro = Mercedes-Benz eCitaro (国際)
    .ficha-bus-mercedes-benz-ecitaro-g = Mercedes-Benz eCitaro G (国際)
    .ficha-bus-toyota-sora-yv828la = Toyota SORA · ZBC-YV828LA (日本)
    .ficha-bus-volvo-7900-electric-articulated-18 = Volvo 7900 Electric Articulated · 18.0 m (国際)
    .ficha-bus-volvo-access-euro-6 = Volvo Access Euro 6 (メキシコ)
    .ficha-bus-volvo-procity-euro-6 = Volvo Procity Euro 6 (メキシコ)
    .ficha-bus-wrightbus-new-routemaster = Wrightbus New Routemaster · 2階建て 11.2 m、ロンドン (英国)
    .ficha-bus-wrightbus-streetdeck-106 = Wrightbus StreetDeck Ultroliner · 2階建て 10.6 m、ロンドン (英国)
    .ficha-camabaja-tracto-fontaine-55t = Kenworth T880 6×4 + Fontaine Magnitude 55H 3軸低床トレーラ (米国)
    .ficha-camion-hino-300-616-tolva-2525 = Hino 300 616 ショートダンプ · 軸距 2.525 m (オーストラリア)
    .ficha-camion-hino-300-717-tolva = Hino 300 717 ワイドダンプ · 軸距 3.43 m (オーストラリア)
    .ficha-camion-mixer-arocs-3236 = Mercedes-Benz Arocs 3236 B 8×4/4 · Liebherr HTM 905 コンクリートミキサ車 (国際)
    .ficha-camion-recolector-econic-faun = Mercedes-Benz Econic 2630 L 6×2/4 ENA · FAUN Variopress 22 m³ ごみ収集車 (ドイツ)
    .ficha-cargador-cat-950gc = Caterpillar 950 GC · 車体屈折式ホイールローダ (国際)
    .ficha-dumper-cat-745 = Caterpillar 745 · アーティキュレートダンプトラック 6×6 (国際)
    .ficha-excavadora-cat-320 = Caterpillar 320 · クローラ式油圧ショベル (国際)
    .ficha-furgon-iveco-daily-42s-3520-2026 = IVECO Daily 42S Van 2026 · 軸距 3.52 m (オーストラリア)
    .ficha-furgon-iveco-daily-42s-4100-2026 = IVECO Daily 42S Van 2026 · 軸距 4.10 m (オーストラリア)
    .ficha-grua-tadano-gr-500exl = Tadano GR-500EXL · ブーム格納時 (国際)
    .ficha-horquilla-linde-h25d = Linde H25 D · 1202 シリーズ (国際)
    .ficha-manipulador-manitou-mt-625-h = Manitou MT 625 H · テレスコピックハンドラ (国際)
    .ficha-minero-cat-777-05 = Cat 777 (05) · Dual Slope ボディ (オーストラリア)
    .ficha-minero-cat-798-ac = Cat 798 AC · 標準、デフレクタ付き (インドネシア)
    .ficha-minero-epiroc-st14 = Epiroc Scooptram ST14 · 坑内用ローダ LHD (国際)
    .ficha-minicargador-bobcat-s650 = Bobcat S650 · スキッドステアローダ (国際)
    .ficha-moto-honda-crf250l = Honda CRF250L · JBK-MD38 (日本)
    .ficha-moto-honda-pcx160 = Honda PCX160 · 8BK-KF47 (日本)
    .ficha-moto-yamaha-mt03 = Yamaha New MT-03 (チリ)
    .ficha-motoniveladora-cat-140 = Caterpillar 140 · モーターグレーダ (国際)
    .ficha-pickup-ford-f150-xl-2024 = Ford F-150 XL Regular Cab 2024 · 6.5フィート荷台 (米国)
    .ficha-pickup-toyota-hilux-hl3 = Toyota Hilux HL3 4×4 ダブルキャブ · 15インチホイール (英国)
    .ficha-portuario-kalmar-drg450 = Kalmar DRG450-60S5 · リーチスタッカ、ISO 40' コンテナ積載 (国際)
    .ficha-retroexcavadora-case-580n-s2 = CASE 580N Series 2 · 4×4 (中南米)
    .ficha-retroexcavadora-deere-310sl = John Deere 310SL · MFWD (国際)
    .ficha-rodillo-dynapac-cc1400-vi = Dynapac CC1400 VI · タンデムローラ (国際)
    .ficha-sedan-toyota-camry-2002 = Toyota Camry 2.4 VVT-i · 2002年モデル (英国)
    .ficha-suv-toyota-chr-2024 = Toyota C-HR 1.8 Hybrid 2024 · 17インチホイール (英国)
    .ficha-suv-toyota-highlander-2021 = Toyota Highlander Hybrid 2021 · 20インチホイール (英国)
    .ficha-suv-toyota-land-cruiser-48v-2026 = Toyota Land Cruiser 48V Invincible 2026 (英国)
    .ficha-suv-toyota-rav4-hybrid = Toyota RAV4 Hybrid · 17インチホイール (英国)
    .ficha-tracto-hino-ss-2848 = Hino 700 SS 2848 6×4 · 軸距 3.988 m (オーストラリア)
    .ficha-triciclo-honda-gyro-canopy = Honda Gyro Canopy · 2BH-TA03 (日本)
    .gh-rdg-automovil = 乗用車 S-5 4.70 m (RDG)
    .gh-rdg-bus-12 = バス L-12 12.10 m (RDG)
    .gh-rdg-camion-12 = トラック L-12 12.10 m (RDG)
    .gh-rdg-camion-9 = トラック L-9 9.10 m (RDG)
    .gh-rdg-furgon = バン M-6 6.00 m (RDG)
    .gh-rdg-semirremolque-17 = セミトレーラ連結車 T-17 16.50 m (RDG)
    .gh-rdg-semirremolque-21 = セミトレーラ連結車 T-21 21.00 m (RDG)
    .hk-tpdm-automovil = 乗用車 4.57 m (TPDM)
    .hk-tpdm-automovil-grande = 大型乗用車 5.49 m (TPDM)
    .hk-tpdm-bomberos = 屈折はしご付消防車 11.80 m (TPDM)
    .hk-tpdm-bus-12 = 2階建てバス 12.00 m (TPDM)
    .hk-tpdm-bus-fleetline = 2階建てバス 10.01 m (TPDM)
    .hk-tpdm-bus-ligero = マイクロバス 6.99 m (TPDM)
    .hk-tpdm-bus-metro = 2階建てバス 11.45 m (TPDM)
    .hk-tpdm-bus-turismo-austin = 観光バス 9.15 m (TPDM)
    .hk-tpdm-bus-turismo-bedford = 観光バス 9.09 m (TPDM)
    .hk-tpdm-camion-reparto = 配送トラック 7.63 m (TPDM)
    .hk-tpdm-contenedor = コンテナ用セミトレーラ連結車 16.00 m (TPDM)
    .hn-soptravi-automovil = 乗用車 Ap 5.80 m (SOPTRAVI)
    .hn-soptravi-bus = バス B 9.10 m (SOPTRAVI)
    .hn-soptravi-semirremolque-t2-s2 = セミトレーラ連結車 T2-S2 16.00 m (SOPTRAVI)
    .hn-soptravi-semirremolque-t3-s2 = セミトレーラ連結車 T3-S2 17.90 m (SOPTRAVI)
    .hr-hc-camion-remolque = フルトレーラ連結車 18.75 m (HC)
    .hr-hc-camion-remolque-ejes-centrales = センターアクスルトレーラ連結車 18.75 m (HC)
    .hr-hc-semirremolque = セミトレーラ連結車 16.50 m (HC)
    .id-pdgj-automovil = 乗用車 4.19 m (PDGJ)
    .id-pdgj-bomberos-2-ejes = 消防車 7.73 m (PDGJ)
    .id-pdgj-bomberos-3-ejes = 消防車 9.93 m (PDGJ)
    .id-pdgj-bus-12 = バス 12.10 m (PDGJ)
    .id-pdgj-bus-7 = バス 7.26 m (PDGJ)
    .id-pdgj-bus-8 = バス 7.68 m (PDGJ)
    .id-pdgj-bus-urbano-12 = 路線バス 11.95 m (PDGJ)
    .id-pdgj-bus-urbano-7 = 路線バス 7.30 m (PDGJ)
    .id-pdgj-camion-12 = 2軸トラック 11.95 m (PDGJ)
    .id-pdgj-camion-3-ejes = 3軸トラック 11.95 m (PDGJ)
    .id-pdgj-camion-8 = 2軸トラック 7.60 m (PDGJ)
    .id-pdgj-camion-9 = 2軸トラック 8.85 m (PDGJ)
    .id-pdgj-minibus-5 = マイクロバス 5.38 m (PDGJ)
    .id-pdgj-minibus-6 = マイクロバス 6.17 m (PDGJ)
    .id-pdgj-semirremolque-4-ejes = 4軸セミトレーラ連結車 16.20 m (PDGJ)
    .id-pdgj-semirremolque-6-ejes = 6軸セミトレーラ連結車 16.40 m (PDGJ)
    .ie-dngeo-automovil = 乗用車 4.22 m (DN-GEO-03060)
    .ie-dngeo-bus = バス 12.00 m (DN-GEO-03060)
    .ie-dngeo-bus-articulado = 連節バス 17.87 m (DN-GEO-03060)
    .ie-dngeo-camion = トラック 11.00 m (DN-GEO-03060)
    .ie-dngeo-camion-remolque = フルトレーラ連結車 18.75 m (DN-GEO-03060)
    .ie-dngeo-semirremolque = セミトレーラ連結車 16.48 m (DN-GEO-03060)
    .il-hanchayot-automovil = 乗用車 P 5.00 m (Hanchayot)
    .il-hanchayot-bus = 路線バス BUS 12.00 m (Hanchayot)
    .il-hanchayot-bus-articulado = 連節バス A-BUS 17.95 m (Hanchayot)
    .il-hanchayot-bus-articulado-largo = 連節バス BRT 18.75 m (Hanchayot)
    .il-hanchayot-camion = トラック SU 9.00 m (Hanchayot)
    .il-hanchayot-camion-remolque = フルトレーラ連結車 WB-15 18.75 m (Hanchayot)
    .il-hanchayot-semirremolque-wb12 = セミトレーラ連結車 WB-12 14.10 m (Hanchayot)
    .il-hanchayot-semirremolque-wb15 = セミトレーラ連結車 WB-15 17.60 m (Hanchayot)
    .il-hanchayot-vehiculo-servicio = サービス車両 SV 9.50 m (Hanchayot)
    .is-vhr-automovil = 乗用車 4.80 m (Veghönnunarreglur)
    .is-vhr-bus-3-ejes = 3軸バス 15.00 m (Veghönnunarreglur)
    .is-vhr-bus-articulado = 連節バス 18.00 m (Veghönnunarreglur)
    .is-vhr-camion = トラック 12.00 m (Veghönnunarreglur)
    .is-vhr-camion-pequeno = 小型トラック 8.00 m (Veghönnunarreglur)
    .is-vhr-camion-remolque-22 = フルトレーラ連結車 22.00 m (Veghönnunarreglur)
    .is-vhr-camion-remolque-25 = フルトレーラ連結車 25.25 m (Veghönnunarreglur)
    .is-vhr-semirremolque-16 = セミトレーラ連結車 16.50 m (Veghönnunarreglur)
    .is-vhr-semirremolque-18 = セミトレーラ連結車 18.75 m (Veghönnunarreglur)
    .jp-kozorei-camion = 普通自動車 12.00 m (Kozorei)
    .jp-kozorei-semirremolque = セミトレーラ連結車 16.50 m (Kozorei)
    .jp-kozorei-turismo = 小型自動車 4.70 m (Kozorei)
    .jp-kozorei-vehiculo-pequeno = 小型自動車等 6.00 m (Kozorei)
    .ke-rdm-bus = バス DV2 12.30 m (RDM 1.3)
    .ke-rdm-bus-articulado = 連節バス DV3 18.30 m (RDM 1.3)
    .ke-rdm-camion = トラック DV4 11.00 m (RDM 1.3)
    .ke-rdm-camion-remolque = フルトレーラ連結車 DV7 22.00 m (RDM 1.3)
    .ke-rdm-interlink = interlink ダブル連結車 DV8 22.00 m (RDM 1.3)
    .ke-rdm-semirremolque-15 = セミトレーラ連結車 DV5 15.00 m (RDM 1.3)
    .ke-rdm-semirremolque-18 = セミトレーラ連結車 DV6 18.50 m (RDM 1.3)
    .ke-rdm-semirremolque-22 = セミトレーラ連結車 DV9 22.00 m (RDM 1.3)
    .ke-rdm-utilitario = 四輪駆動ユーティリティ車 DV1 5.80 m (RDM 1.3)
    .kr-gujo-camion = 3軸トラック 13.00 m (Gujo Gyuchik)
    .kr-gujo-semirremolque = 4軸セミトレーラ連結車 16.70 m (Gujo Gyuchik)
    .kr-gujo-turismo = 乗用車 4.70 m (Gujo Gyuchik)
    .kr-gujo-vehiculo-pequeno = 小型車 6.00 m (Gujo Gyuchik)
    .la-rdm-bus-3-ejes = 3軸バス B12 12.20 m (RDM Laos)
    .la-rdm-camion = トラックまたはバス SU 9.10 m (RDM Laos)
    .la-rdm-semirremolque-wb12 = セミトレーラ連結車 WB12 15.20 m (RDM Laos)
    .la-rdm-semirremolque-wb15 = セミトレーラ連結車 WB15 16.70 m (RDM Laos)
    .lr-mpw-bus = バス 12.20 m (MPW)
    .lr-mpw-camion = トラック 11.00 m (MPW)
    .lt-r3601-automovil = 乗用車 4.70 m (R 36-01)
    .lt-r3601-bus-2-pisos = 2階建てバス 12.00 m (R 36-01)
    .lt-r3601-bus-articulado = 連節バス 17.40 m (R 36-01)
    .lt-r3601-bus-turismo = 観光バス 12.00 m (R 36-01)
    .lt-r3601-bus-urbano = 路線バス 11.48 m (R 36-01)
    .lt-r3601-camion-3-ejes = 3軸トラック 9.50 m (R 36-01)
    .lt-r3601-camion-remolque = フルトレーラ連結車 18.00 m (R 36-01)
    .lt-r3601-furgon = バン 6.00 m (R 36-01)
    .lt-r3601-recolector-2-ejes = 2軸ごみ収集車 7.64 m (R 36-01)
    .lt-r3601-recolector-3-ejes = 3軸ごみ収集車 9.45 m (R 36-01)
    .lt-r3601-semirremolque = セミトレーラ連結車 15.39 m (R 36-01)
    .lv-lvc-automovil = 乗用車 4.88 m (LVC)
    .lv-lvc-bus-12 = 2軸バス 12.00 m (LVC)
    .lv-lvc-bus-13 = 3軸バス 13.70 m (LVC)
    .lv-lvc-bus-15 = 3軸バス 14.95 m (LVC)
    .lv-lvc-bus-articulado = 連節バス 18.00 m (LVC)
    .lv-lvc-camion-2-ejes = 2軸トラック 9.22 m (LVC)
    .lv-lvc-camion-3-ejes = 3軸トラック 9.70 m (LVC)
    .lv-lvc-camion-recolector = ごみ収集車 9.90 m (LVC)
    .lv-lvc-camion-remolque = フルトレーラ連結車 18.75 m (LVC)
    .lv-lvc-furgon = バン 6.84 m (LVC)
    .lv-lvc-semirremolque = セミトレーラ連結車 16.50 m (LVC)
    .mercedes-benz-o500u = Mercedes-Benz O 500 U
    .mw-lvrm-automovil = 乗用車 DV1 5.00 m (LVRM)
    .mw-lvrm-bus = バス DV4 12.30 m (LVRM)
    .mw-lvrm-camion = トラック DV3 9.10 m (LVRM)
    .mx-sct-c = 3軸トラック C 12.50 m (SCT)
    .mx-sct-de-1890 = セミトレーラ連結車 DE-1890 20.88 m (SCT)
    .mx-sct-de-1980 = セミトレーラ連結車 DE-1980 22.41 m (SCT)
    .mx-sct-de-2545 = ダブル連結車 DE-2545 27.40 m (SCT)
    .mx-sct-de-2970 = ダブル連結車 DE-2970 31.66 m (SCT)
    .mz-ane-bus = バス DV3 12.10 m (ANE)
    .mz-ane-camion = トラック DV2 11.00 m (ANE)
    .mz-ane-semirremolque = セミトレーラ連結車 DV4 15.00 m (ANE)
    .mz-ane-utilitario = 四輪駆動ユーティリティ車 DV1 5.80 m (ANE)
    .ng-fmw-automovil = 乗用車 4.80 m (FMW)
    .ng-fmw-bus = バス 12.30 m (FMW)
    .ng-fmw-camion = トラック 9.10 m (FMW)
    .ng-fmw-semirremolque = セミトレーラ連結車 WB-15 17.00 m (FMW)
    .nl-crow-ambulancia = 救急車 6.27 m (CROW)
    .nl-crow-automovil = 乗用車 4.88 m (CROW)
    .nl-crow-automovil-bote = 乗用車とボートトレーラ 12.88 m (CROW)
    .nl-crow-automovil-caballos = 乗用車と馬運搬トレーラ 8.38 m (CROW)
    .nl-crow-automovil-remolque = 乗用車とバントレーラ 10.88 m (CROW)
    .nl-crow-bomberos = 消防車 12.00 m (CROW)
    .nl-crow-bus-2-ejes = 2軸バス 12.02 m (CROW)
    .nl-crow-bus-3-ejes = 3軸バス 15.00 m (CROW)
    .nl-crow-bus-articulado = 連節バス 18.75 m (CROW)
    .nl-crow-camion = トラック 12.00 m (CROW)
    .nl-crow-camion-remolque = フルトレーラ連結車 19.25 m (CROW)
    .nl-crow-camion-rescate = レッカー車 12.00 m (CROW)
    .nl-crow-casa-rodante = キャンピング車 10.00 m (CROW)
    .nl-crow-cosechadora = コンバイン 12.00 m (CROW)
    .nl-crow-scooter-movilidad = ハンドル形電動車椅子 1.32 m (CROW)
    .nl-crow-semirremolque = セミトレーラ連結車 16.50 m (CROW)
    .nl-crow-tractor-agricola = 農耕用トラクタとトレーラ 18.00 m (CROW)
    .no-n100-automovil = 乗用車 4.80 m (N100)
    .no-n100-bus-3-ejes = 3軸バス 15.00 m (N100)
    .no-n100-camion = トラック 12.00 m (N100)
    .no-n100-camion-pequeno = 小型トラック 8.00 m (N100)
    .no-n100-camion-remolque = フルトレーラ連結車 22.00 m (N100)
    .no-n100-tren-modular = モジュール式Bダブル連結車 25.25 m (N100)
    .nz-rts18-bus-turismo = 観光バス 12.60 m (RTS 18)
    .nz-rts18-camion-grande = 大型トラック 11.50 m (RTS 18)
    .nz-rts18-camion-mediano = 中型トラック 8.00 m (RTS 18)
    .nz-rts18-semirremolque = セミトレーラ連結車 17.90 m (RTS 18)
    .pl-wrd31-automovil = 乗用車 5.10 m (WR-D-31-1)
    .pl-wrd31-bus-2-ejes = 2軸バス 13.50 m (WR-D-31-1)
    .pl-wrd31-bus-3-ejes = 3軸バス 15.00 m (WR-D-31-1)
    .pl-wrd31-bus-articulado = 連節バス 18.75 m (WR-D-31-1)
    .pl-wrd31-camion = トラック 12.00 m (WR-D-31-1)
    .pl-wrd31-camion-municipal = ごみ収集車 9.90 m (WR-D-31-1)
    .pl-wrd31-camion-remolque = フルトレーラ連結車 18.75 m (WR-D-31-1)
    .pl-wrd31-semirremolque = セミトレーラ連結車 16.50 m (WR-D-31-1)
    .pl-wrd31-tractor-agricola = 農耕用トラクタと2両のトレーラ 22.00 m (WR-D-31-1)
    .redevu-auto-468 = 乗用車 4.68 m (REDEVU)
    .redevu-auto-579 = 乗用車 5.79 m (REDEVU)
    .redevu-bus-articulado-clase-c = 連節バス クラス C 18.29 m (REDEVU)
    .redevu-bus-clase-a = バス クラス A 10.91 m (REDEVU)
    .redevu-bus-clase-b = バス クラス B 13.72 m、後軸タンデム (REDEVU)
    .redevu-bus-interurbano = 都市間バス 12.20 m (REDEVU)
    .redevu-camion-2-ejes = 2軸トラック 9.15 m (REDEVU)
    .redevu-tracto-semirremolque = セミトレーラ連結車 16.70 m (REDEVU)
    .se-vgu-automovil = 乗用車 4.90 m (VGU)
    .se-vgu-automovil-casa-rodante = 乗用車とキャンピングトレーラ 13.30 m (VGU)
    .se-vgu-bomberos-escala = はしご付消防車 14.30 m (VGU)
    .se-vgu-bus-3-ejes = 3軸バス 15.00 m (VGU)
    .se-vgu-bus-3-ejes-direccional = 後軸かじ取の3軸バス 15.00 m (VGU)
    .se-vgu-bus-articulado = 連節バス 18.00 m (VGU)
    .se-vgu-bus-largo = 長尺バス 13.00 m (VGU)
    .se-vgu-bus-urbano = 路線バス 12.00 m (VGU)
    .se-vgu-cama-baja = 低床セミトレーラ連結車 19.00 m (VGU)
    .se-vgu-camion-cisterna = タンクローリまたはごみ収集車 9.40 m (VGU)
    .se-vgu-camion-forestal = 木材運搬用フルトレーラ連結車 24.00 m (VGU)
    .se-vgu-camion-pesado = 大型トラック 12.00 m (VGU)
    .se-vgu-minibus = マイクロバス 7.00 m (VGU)
    .se-vgu-quitanieves = 除雪トラック 10.95 m (VGU)
    .se-vgu-semirremolque = セミトレーラ連結車 16.00 m (VGU)
    .se-vgu-tractor-agricola = 農耕用トラクタとトレーラ 13.30 m (VGU)
    .se-vgu-tren-modular-25 = モジュール式フルトレーラ連結車 25.25 m (VGU)
    .se-vgu-tren-modular-34 = モジュール式ABダブル連結車 34.50 m (VGU)
    .sk-ssc-automovil = 乗用車 M1 4.57 m (SSC)
    .sk-ssc-bus = バス M3 11.79 m (SSC)
    .sk-ssc-bus-articulado = 連節バス M3 18.75 m (SSC)
    .sk-ssc-camion-2-ejes = トラック N2 8.68 m (SSC)
    .sk-ssc-camion-3-ejes = トラック N3 9.80 m (SSC)
    .sk-ssc-camion-remolque = フルトレーラ連結車 N3 18.75 m (SSC)
    .sk-ssc-furgon = バン N1 5.51 m (SSC)
    .sk-ssc-semirremolque = セミトレーラ連結車 16.50 m (SSC)
    .sl-slra-bus = バス 12.10 m (SLRA)
    .sl-slra-camion = トラック 11.00 m (SLRA)
    .sl-slra-semirremolque = セミトレーラ連結車 15.20 m (SLRA)
    .ss-mrb-bus = バス DV3 12.10 m (MRB)
    .ss-mrb-camion = トラック DV2 11.00 m (MRB)
    .ss-mrb-semirremolque = セミトレーラ連結車 DV4 15.20 m (MRB)
    .ss-mrb-utilitario = 四輪駆動ユーティリティ車 DV1 5.80 m (MRB)
    .tw-motc-automovil = 乗用車 5.50 m (MOTC)
    .tw-motc-bus = バス 12.20 m (MOTC)
    .tw-motc-camion = トラック 9.00 m (MOTC)
    .tw-motc-doble-semirremolque-wb18 = ダブル連結車 WB18 20.00 m (MOTC)
    .tw-motc-semirremolque-wb12 = セミトレーラ連結車 WB12 15.00 m (MOTC)
    .tw-motc-semirremolque-wb15 = セミトレーラ連結車 WB15 16.50 m (MOTC)
    .tz-rgdm-automovil = 乗用車 4.80 m (RGDM)
    .tz-rgdm-bus = バス 12.30 m (RGDM)
    .tz-rgdm-camion = トラック 9.10 m (RGDM)
    .tz-rgdm-camion-remolque = フルトレーラ連結車 19.20 m (RGDM)
    .tz-rgdm-semirremolque = セミトレーラ連結車 WB-15 17.40 m (RGDM)
    .ua-hbn-automovil = 乗用車 5.79 m (HBN V.2.3-555)
    .ua-hbn-bus-2-ejes = 2軸バス 13.00 m (HBN V.2.3-555)
    .ua-hbn-bus-3-ejes = 3軸バス 14.50 m (HBN V.2.3-555)
    .ua-hbn-camion = トラック 9.15 m (HBN V.2.3-555)
    .ua-hbn-camion-remolque-22 = フルトレーラ連結車 22.00 m (HBN V.2.3-555)
    .ua-hbn-camion-remolque-25 = フルトレーラ連結車 25.25 m (HBN V.2.3-555)
    .ug-urdm-automovil = 乗用車 4.80 m (URDM)
    .ug-urdm-bus = バス DV-3 12.10 m (URDM)
    .ug-urdm-camion = トラック DV-2 9.10 m (URDM)
    .ug-urdm-semirremolque-17 = セミトレーラ連結車 DV-4 16.70 m (URDM)
    .ug-urdm-semirremolque-21 = セミトレーラ連結車 DV-5 21.00 m (URDM)
    .ug-urdm-utilitario = 四輪駆動ユーティリティ車 DV-1 5.80 m (URDM)
    .us-ca-hdm-bus-12 = バス 12.19 m (HDM)
    .us-ca-hdm-bus-14 = バスまたはキャンピング車 13.72 m (HDM)
    .us-ca-hdm-bus-articulado = 連節バス 18.29 m (HDM)
    .us-ca-hdm-semirremolque-legal = セミトレーラ連結車 CA Legal 19.81 m (HDM)
    .us-ca-hdm-semirremolque-staa = セミトレーラ連結車 STAA 21.95 m (HDM)
    .yutong-e12 = Yutong E12 (ZK6128BEVG)
    .yutong-e9 = Yutong E9 (ZK6890BEVG)
    .za-redbook-automovil = 乗用車 4.80 m (Red Book 2000)
    .za-redbook-bus = バス 12.30 m (Red Book 2000)
    .za-redbook-camion = トラック 9.10 m (Red Book 2000)
    .za-redbook-camion-remolque = フルトレーラ連結車 19.20 m (Red Book 2000)
    .za-redbook-semirremolque = セミトレーラ連結車 WB-15 17.00 m (Red Book 2000)
    .zm-rda-automovil = 乗用車 DV1 5.00 m (RDA)
    .zm-rda-bus = バス DV4 12.30 m (RDA)
    .zm-rda-camion-11 = トラック DV3 11.00 m (RDA)
    .zm-rda-camion-9 = トラック SU 9.10 m (RDA)
    .zm-rda-utilitario = 四輪駆動ユーティリティ車 DV2 5.80 m (RDA)

## 車両ファイルの市場。スペイン語の名前を小文字にし、アクセントを外して
## ハイフンでつないだもの (「Reino Unido」は reino-unido)

market =
    .alemania = ドイツ
    .australia = オーストラリア
    .austria = オーストリア
    .brasil = ブラジル
    .chile = チリ
    .ee-uu = 米国
    .estados-unidos = 米国
    .europa = 欧州
    .francia = フランス
    .indonesia = インドネシア
    .internacional = 国際
    .internacional-catalogo-en-espanol = 国際 (スペイン語カタログ)
    .italia = イタリア
    .japon = 日本
    .latinoamerica = 中南米
    .mexico = メキシコ
    .norteamerica = 北米
    .reino-unido = 英国

## ライブラリの車両の表示

preview =
    .title-side = 寸法付き側面図
    .title-plan = 寸法付き平面図
    .title-3d = 3D 表示
    .side-length = 全長: { $value } m
    .plan-length = 全長 { $value } m
    .plan-width = 全幅 { $value } m
    .hitch-to-axle = 連結点から車軸まで: { $value } m

## ライブラリの後輪かじ取: 逆位相とボギー

rear-steering =
    .steering = かじ取方式
    .front-only = 前輪のみ
    .counter-phase = 前後輪の逆位相
    .bogie-angle = ボギーのかじ取角度 · ユニット { $unit } (°、+ は左)
    .choose-mode = 有効なかじ取方式を選択してください。
    .bogie-degrees = ボギーの角度を度で入力してください。
    .bad-setting = かじ取の設定「{ $token }」は無効です。
    .no-such-unit = この車両にはユニット { $unit } がありません。
    .no-bogie = ユニット { $unit } にはかじ取ボギーがありません。
    .bogie-error = ユニット { $unit } のボギー: { $error }。

## STLN STEERING と数値のダイアログに共通の文。$what はそれぞれ文の主語:
## 「旋回半径」「最高速度」。

steering =
    .title = ステアリング
    .prompt = 「ステアリング」ダイアログに入力してください:
    .radius = 旋回半径 (m):
    .not-saved = 保存されませんでした: { $error }
    .the-radius = 旋回半径
    .the-speed = 速度
    .the-lock-to-lock = ロックトゥロック時間
    .not-a-number = { $what }は数値でなければなりません。
    .not-positive = { $what }は 0 より大きくなければなりません。
    .below-minimum = 旋回半径 ({ $radius } m) が最小値 ({ $minimum } m) を下回っています。
    .superelevation-not-a-number = 片勾配は数値 (または空欄) でなければなりません。
    .superelevation-range = 片勾配 ({ $value } %) は { $low } ～ { $high } % の範囲でなければなりません。
    .friction-not-a-number = 横すべり摩擦係数は数値 (または空欄) でなければなりません。
    .friction-range = 横すべり摩擦係数 ({ $value }) は { $low } ～ { $high } の範囲でなければなりません。
    .no-curve = 片勾配 ({ $superelevation } %) と横すべり摩擦係数 ({ $friction }) の和が 0 以下です。

## STLN SIMULATE

simulate =
    .title = シミュレーション
    .submit = シミュレーション
    .prompt = 「シミュレーション」ダイアログに入力してください:
    .not-simulated = シミュレーションされませんでした: { $error }
    .speed = 速度 (km/h):
    .lock-to-lock = ロックトゥロック時間 (s):
    .lock-to-lock-basis = 出典:
    .lock-to-lock-standard = 基準: { $seconds } s
    .lock-to-lock-vehicle = 車両: { $seconds } s
    .lock-to-lock-other = その他
    .superelevation = 片勾配 (%):
    .side-friction = 横すべり摩擦係数:
    .table-friction = { $friction } ({ $standard }、{ $speed } km/h)
    .table-friction-from = { $friction } ({ $standard }、{ $speed } km/h から)
    .miss-tolerance = 到達許容差 (m):
    .miss-tolerance-not-a-number = 到達許容差は数値でなければなりません。
    .miss-tolerance-range = 到達許容差 ({ $value } m) は { $low } ～ { $high } m の範囲でなければなりません。

## STLN PROFILE: ダイアログと、それが描くグラフ

profile =
    .title = 速度プロファイル
    .prompt = 「速度プロファイル」ダイアログに入力してください:
    .graph-point = グラフの挿入点を指定:
    .pick-an-entity = Steerline の軌跡の図形を選択してください。
    .reverse = 後退を含む軌跡には速度プロファイルがありません。
    .not-drawn = 描画されませんでした: { $error }
    .max-speed = 最高速度 (km/h):
    .start-speed = 開始速度 (km/h):
    .acceleration = 加速度 (m/s²):
    .deceleration = 減速度 (m/s²):
    .marks-every = 速度マークの間隔 (m):
    .the-max-speed = 最高速度
    .the-start-speed = 開始速度
    .the-acceleration = 加速度
    .the-deceleration = 減速度
    .the-marks-spacing = 速度マークの間隔
    .negative-start = 開始速度は負にできません。
    .start-above-max = 開始速度 ({ $start } km/h) は最高速度 ({ $max } km/h) を超えられません。
    .marks-minimum = 速度マークの間隔は 1 m 以上でなければなりません。
    .settings-out-of-range = 設定がダイアログの範囲外です
    .marks-too-close = 速度マークの間隔が 1 m 未満です
    .point-not-a-number = グラフの挿入点が数値ではありません
    .axis-distance = 距離 (m)
    .axis-speed = 速度 (km/h)
    .graph-title = 速度プロファイル – { $vehicle }
    .table-max = Vmax: { $value } km/h
    .table-min = Vmin: { $value } km/h
    .table-acceleration = 加速度: { $value } m/s²
    .table-deceleration = 減速度: { $value } m/s²
    .table-superelevation = 片勾配: { $value } %
    .table-friction = 横すべり摩擦係数: { $value }
    .table-friction-from-table = 横すべり摩擦係数: { $standard } の表による

## STLN CLEARANCE

clearance =
    .title = 接触と余裕幅
    .prompt = 「接触と余裕幅」ダイアログに入力してください:
    .curbs = 縁石 (車輪)
    .obstacles = 壁と障害物 (車体)
    .pick = 図面で選択
    .curb-gap = 縁石との余裕幅 (m):
    .obstacle-gap = 障害物との余裕幅 (m):
    .outline = 余裕幅を描画
    .pick-curb = 縁石を選択:
    .pick-obstacle = 障害物を選択:
    .nothing-chosen = 縁石または障害物を選択してください。
    .no-lines = 選択したレイヤーに線がありません。
    .gap-range = 余裕幅は 0 ～ 10 m でなければなりません。
    .unread = 選択したレイヤーの図形 { $count } 個は比較できません。
    .picked-unread = その図形は比較できません。
    .layer-missing = レイヤー { $layer } に表示されている線がありません。
    .xref-not-loaded = 外部参照が読み込まれていません: { $name }。

## 軌跡の描画、作り直し、選択。$path は軌跡の id。

edit =
    .no-paths = 図面に Steerline の軌跡がありません。
    .no-such-path = 図面に軌跡 { $path } がありません。
    .not-steerline = Steerline の軌跡ではありません。
    .pasted-copy = その図形は軌跡 { $path } を貼り付けたコピーです。
    .template-not-simulated = テンプレートはシミュレーションできません。
    .reverse-not-simulated = 後退を含む軌跡はシミュレーションできません。
    .missing-height = 高さのないユニットがあります: 3D では描画しません。
    .no-trailer = この車両にはトレーラがありません。
    .not-uncoupled = この軌跡は連結解除されていません。
    .invalid-vehicle = 車両「{ $vehicle }」は無効です ({ $reason })。
    .invalid-vehicle-of-path = 軌跡 { $path } の車両「{ $vehicle }」は無効です ({ $reason })。
    .segment-too-long-in-path = 軌跡 { $path }: 点 { $point } までの区間の長さは { $travel } m です。最大は 2 km です。
    .segment-would-be-too-long = 点 { $point } までの区間の長さは { $travel } m になります。最大は 2 km です。
    .not-all-added = OCS は { $count } 個の図形のうち { $added } 個を受け付けました。何も描画されませんでした。
    .added-entities-left = OCS は追加した図形のうち { $left } 個を削除しませんでした。
    .appid-not-registered = STEERLINE アプリケーションを登録できませんでした。
    .path-not-saved = 軌跡 { $path } を保存できませんでした ({ $error })。何も描画されませんでした。
    .old-entities-left = OCS は軌跡 { $path } の以前の図形 { $count } 個のうち { $refused } 個を削除しませんでした。
    .entities-left = OCS は軌跡 { $path } の図形 { $count } 個のうち { $refused } 個を削除しませんでした。
    .record-not-removed = 軌跡 { $path } のレコードは削除されませんでした ({ $error })。
    .settings-not-saved = 設定を保存できませんでした ({ $error })。
    .style-not-applied = スタイルは適用されませんでした: { $problem }。
    .style-not-saved = スタイルを保存できませんでした ({ $error })。
    .not-redrawn = 軌跡「{ $path }」は再描画されませんでした: { $reason }
    .path-changed = 軌跡 { $path } は図面内で変更されました。
    .path-unreadable = 軌跡 { $path } を読み込めません ({ $error })。
    .path-unreadable-because = 軌跡「{ $path }」を読み込めません: { $reason }
    .pick-path-to-edit = 編集する軌跡を選択:
    .pick-point-to-move = 移動する点を選択:
    .new-start-position = 始点の新しい位置を指定:
    .new-point-position = 点 { $point } の新しい位置を指定:
    .point-behind = その点は車両の後方にあります。
    .point-too-close = その点は車両に近すぎます。
    .point-no-longer-reached = その点にはもう到達しません。
    .point-inside-circle = その点は旋回円の内側にあります。
    .point-ahead-of-rear-axle = その点は後軸より前にあります。
    .point-inside-rear-circle = その点は後軸の旋回円の内側にあります。
    .point-unreachable = その点には到達できません。
    .no-segment-left = その位置に点を置くと、区間が残りません。
    .no-segment-with-vehicle = { $vehicle } では、軌跡 { $path } に区間がありません。
    .pick-path-to-redo-with = { $vehicle } ({ $id }) で作り直す軌跡を選択:
    .pick-path-to-uncouple = 連結を解除する軌跡を選択:
    .pick-uncoupling-point = 連結を解除する点を選択:
    .pick-path-to-couple = 連結する軌跡を選択:
    .pick-path-to-delete = 削除する軌跡を選択:
    .single-segment = 軌跡 { $path } には区間が 1 つしかありません。
    .sheet-point = 諸元表の挿入点を指定:

## STLN DRIVE: 走行。角括弧内は現在のモードと半径。

drive =
    .no-paths = 図面に軌跡がありません。
    .pick-path-to-continue = 続行する軌跡を選択:
    .pick-path-to-branch = 終点から続ける軌跡を選択:
    .pick-path-to-copy = コピーする軌跡を選択:
    .start-point = 始点を指定 (Enter で終了):
    .start-direction = 開始方向を指定 (Enter で終了):
    .next-free = 次の点を指定 [フリーモード、{ $radius }] (Enter で終了):
    .next-arc = 次の点を指定 [円弧モード、{ $arc }] (Enter で終了):
    .next-straight = 次の点を指定 [直進モード] (Enter で終了):
    .next-reverse-free = 後退時の後軸の次の点を指定 [フリーモード、{ $radius }] (Enter で終了):
    .next-reverse-arc = 後退時の後軸の次の点を指定 [円弧モード、{ $arc }] (Enter で終了):
    .next-reverse-straight = 後退時の後軸の次の点を指定 [直進モード] (Enter で終了):
    .radius = 半径 { $value } m
    .min-radius = 最小半径 { $value } m
    .rear-radius = 後軸の半径 { $value } m
    .min-rear-radius = 後軸の最小半径 { $value } m
    .arc-of = { $degrees }° の円弧、半径 { $value } m
    .rear-arc-of = { $degrees }° の円弧、後軸の半径 { $value } m
    .radius-last-arc = 半径 { $value } m、直前の円弧: { $degrees }°
    .rear-radius-last-arc = 後軸の半径 { $value } m、直前の円弧: { $degrees }°
    .point-behind = 点が車両の後方にあります。
    .point-too-close = 点が車両に近すぎます。
    .point-inside-circle = 点が旋回円の内側にあります。
    .cannot-drive-there = その点へは走行できません。
    .point-ahead-of-rear-axle = 点が後軸より前にあります。
    .point-too-close-to-rear-axle = 点が後軸に近すぎます。
    .point-inside-rear-circle = 点が後軸の旋回円の内側にあります。
    .cannot-reverse-there = その点へは後退できません。
    .too-close-to-start = 点が始点に近すぎます。

## STLN FOLLOW: 描画済みの線に沿って走行。

follow =
    .pick-line = 車両が沿って走行する線を選択:
    .not-a-line = 線分、円弧、ポリライン、スプライン、線形のいずれかを選択してください。
    .cannot-follow = 車両はその線に沿って走行できません。
    .too-long = 線の長さは { $length } km です。最大は { $max } km です。

## 走行した軌跡とそのシミュレーション

geometry =
    .segment-too-long = 区間の長さは { $travel } m になります。最大は 2 km です。
    .no-curve = 片勾配と横すべり摩擦係数の和は 0 より大きくなければなりません。
    .invalid-settings = 速度とロックトゥロック時間は 0 より大きくなければなりません。
    .clicks-do-not-match = 軌跡をシミュレーションできませんでした: クリック点が描画された軌跡と一致しません。
    .not-simulated = 軌跡をシミュレーションできませんでした。

## STLN SHEET: 描画する表、「ラベル: 値」。出典は車両データのもので、翻訳
## しない。日本語のインターフェースでは、この表は英語で描く。

stamp =
    .name = 名前: { $value }
    .source = 出典: { $value }
    .width = 全幅: { $value } m
    .height = 高さ: { $value }
    .height-of-unit = ユニット { $unit } の高さ: { $value }
    .track = 輪距: { $value } m
    .steering-angle = かじ取角度: { $value }°
    .rear-only = かじ取: 後軸のみ
    .skid-steer = かじ取: スキッドステア
    .articulated = かじ取: 車体屈折式
    .front-steer-articulated = かじ取: 前輪と車体屈折
    .articulation = 最大屈折角: { $value }°
    .counter-phase = かじ取: 逆位相
    .front-only = かじ取: 前輪のみ
    .bogie = ユニット { $unit } のボギー: { $value }°
    .min-radius = 最小半径: { $value } m
    .speed = 速度: { $value } km/h
    .lock-to-lock = ロックトゥロック時間: { $value } s
    .superelevation = 片勾配: { $value } %
    .friction = 横すべり摩擦係数: { $value }
    .friction-table = 横すべり摩擦係数: { $standard } の表による

## 標準の旋回とコーナー旋回: 描画する注記と、保存したものが無効な理由

template =
    .outer-wheel = R 外輪
    .outer-body = R 車体外側
    .inner = R 内側
    .radius-label = { $name } { $value } m
    .turn-of = { $angle }° の旋回
    .front-axle = R 前軸 { $value } m
    .inner-rear-wheel = R 後内輪 { $value } m
    .entry = 進入 { $value } m
    .exit = 退出 { $value } m
    .bad-angle = テンプレートの角度 ({ $angle }°) が { $low } ～ 180° の範囲にありません
    .bad-radius = テンプレートの半径が正の数ではありません
    .bad-length = テンプレートの進入または退出の長さが 0 m 以上の数ではありません

## STLN TEMPLATE と STLN CORNER: ダイアログ

template-dialog =
    .template-title = 旋回テンプレート
    .corner-title = コーナー旋回
    .template-prompt = 「旋回テンプレート」ダイアログに入力してください:
    .corner-prompt = 「コーナー旋回」ダイアログに入力してください:
    .start-point = 始点を指定:
    .start-direction = 開始方向を指定:
    .not-drawn = 描画されませんでした: { $error }
    .angle = 角度 (°):
    .turn-angle = 旋回角度 (°):
    .side = 旋回方向:
    .left = 左
    .right = 右
    .radius = 半径 (m):
    .entry = 進入距離 (m):
    .exit = 退出距離 (m):
    .labels = 注記:
    .yes = はい
    .no = いいえ
    .the-entry = 進入距離
    .the-exit = 退出距離
    .angle-not-listed = 角度 ({ $angle }°) は次のいずれかでなければなりません: { $angles }。
    .angle-listed = 角度は次のいずれかでなければなりません: { $angles }。
    .angle-not-whole = 角度 ({ $angle }°) は整数でなければなりません。
    .angle-range = 角度 ({ $angle }°) は { $low }° ～ 180° の範囲でなければなりません。
    .angle-not-a-number = 角度は { $low }° ～ 180° の数値でなければなりません。
    .bad-side = 旋回方向は左または右でなければなりません。
    .radius-not-a-number = 半径は数値でなければなりません。
    .bad-labels = 注記は「はい」または「いいえ」でなければなりません。
    .leg-too-short = { $what } ({ $value } m) は { $min } m 以上でなければなりません。
    .too-long = 半径 { $radius } m では、区間の走行距離が { $travel } m になります。最大は 2 km です。
    .corner-too-long = その半径 ({ $radius } m) と進入・退出距離では、区間の走行距離が { $travel } m になります。最大は 2 km です。

## 軌跡のスタイル: その構成要素と、無効な理由 (「スタイルは適用されません
## でした:」に続く句)

style =
    .path = 軌跡 (前軸)
    .body = 車体 (通過範囲)
    .front-wheels = 前輪
    .rear-wheels = 後輪
    .silhouettes = 輪郭
    .simulation = シミュレーション
    .clearance = 余裕幅
    .bad-color = 「{ $name }」の色は 1 ～ 255 のインデックスかレイヤー依存でなければなりません
    .bad-weight = 「{ $name }」の線の太さが OCS の線の太さではありません
    .unnamed-linetype = 「{ $name }」の線種に名前がありません
    .unknown-hatch = ハッチング「{ $pattern }」は Steerline が認識しないものです ({ $known })
    .transparency-range = 塗り潰しの透明度は 0 ～ { $max } % でなければなりません
    .spacing-range = ハッチングの間隔は { $low } ～ { $high } m でなければなりません
    .every-range = 輪郭の間隔は { $low } ～ { $high } m、または 0 (なし) でなければなりません
    .default-not-saved = 既定のスタイルを { $path } に保存できませんでした。
    .no-default = 既定のスタイルが保存されていません ({ $path })。
    .default-unreadable = { $path } の既定のスタイルを読み込めません: { $why }。

## 設定ダイアログのスタイルのセクション。「レイヤー依存」と線の太さは OCS
## と同じ書き方にする。

style-dialog =
    .not-applied = 適用されませんでした: { $error }
    .component = { $name }:
    .color = 色:
    .linetype = 線種:
    .lineweight = 線の太さ:
    .by-layer = レイヤー依存
    .continuous = Continuous
    .body-fill = 通過範囲の塗り潰し:
    .fill = 塗り潰し:
    .no-fill = なし
    .solid = ソリッド
    .hatch = ハッチング { $pattern }
    .transparency = 透明度 (%):
    .hatch-spacing = ハッチングの間隔 (m):
    .silhouettes-every = 輪郭の間隔 (m):
    .save-default = 既定として保存
    .load-default = 既定を使用
    .pick-linetype = 「{ $name }」の線種を一覧から選択してください。
    .pick-lineweight = 「{ $name }」の線の太さを一覧から選択してください。
    .pick-fill = 塗り潰しを一覧から選択してください。
    .the-transparency = 透明度
    .the-hatch-spacing = ハッチングの間隔
    .the-silhouettes-spacing = 輪郭の間隔
    .no-user-folder = ユーザー フォルダーが見つかりませんでした。

## 図面に保存した軌跡と、開けない理由 (「… が破損しています:」に続く句)

store =
    .unknown-format = 図面に保存された軌跡の形式が不明です。
    .newer = 軌跡はより新しい Steerline で保存されています (形式 { $version }、このバージョンは { $known } まで読み込めます)。
    .no-version = 図面に保存された軌跡にバージョンが記載されていません。
    .damaged = 図面に保存された軌跡が破損しています: { $why }。
    .path-damaged = 図面に保存された軌跡 { $path } が破損しています: { $problem }。
    .other-path = 図面のレコード「{ $record }」には軌跡「{ $path }」が入っています。使用しません。
    .bad-scale = 図面の尺度 (1 単位あたりのメートル数) が正の数ではありません
    .bad-start = 始点またはその方向が数値ではありません
    .steering-count = 点 { $points } 個に対して走行モードが { $modes } 個あります
    .node-count = 点 { $points } 個に対してクリックの印が { $marks } 個あります
    .initial-units = 車両のユニット { $units } 個に対してユニットの初期姿勢が { $poses } 個あるか、そのいずれかが数値ではありません
    .trail-count = 点 { $points } 個に対してドラッグの経路が { $trails } 個あります
    .trail-not-dragged = 点 { $point } にはドラッグの経路がありますが、ドラッグしたクリックではありません
    .bad-trail = 点 { $point } のドラッグの経路の長さが 2 km を超えるか、経路に数値でない点があります
    .open-last-click = 最後の点がクリックを終えていません
    .bad-point = 点 { $point } が数値ではありません
    .bad-free-steering = 点 { $point } のフリー走行で、半径、速度、時間、摩擦係数のいずれかが正でないか、摩擦係数または片勾配が「ステアリング」ダイアログの範囲外です
    .bad-arc-radius = 点 { $point } の円弧の半径が正の数ではありません
    .bad-simulation = シミュレーションの設定で、速度、時間、摩擦係数のいずれかが正でないか、摩擦係数または片勾配が「シミュレーション」ダイアログの範囲外か、片勾配と摩擦係数の和が 0 以下です
    .bad-miss-tolerance = シミュレーションの到達許容差が { $low } ～ { $high } m の範囲にありません
    .rear-steering-format = 後輪かじ取には形式 11 以降が必要です
    .format-12 = 後軸のみ、スキッドステア、車体屈折式のかじ取と、中央の車輪 (輪距 0) には形式 12 以降が必要です
    .format-13 = ドラッグなしのフリーのクリックと、カーソルに追従するドラッグには形式 13 以降が必要です
    .format-14 = 車体屈折を伴う前輪かじ取には形式 14 以降が必要です
    .format-15 = 長方形で構成したユニットの車体平面形には形式 15 以降が必要です
    .format-20 = 連結解除の点には形式 20 以降が必要です
    .format-22 = 伸縮式ドローバーの積荷と、屈折角による後軸のかじ取には形式 22 以降が必要です
    .format-23 = 線に沿って走行するクリックには形式 23 以降が必要です
    .bad-uncoupling = 点 { $point } で連結解除しますが、最後のクリックは { $last } 番目です
    .uncoupled-rigid = トレーラのない車両を連結解除しています
    .bad-profile = 速度プロファイルが無効です: { $why }

## STLN CUSTOM: 「車両の作成」ダイアログ

# .suggested-name: 提案する名前。基本車両の名前に印を付けたもの。
# .own-vehicle-of と .copy-*: カスタム車両のファイルに書く出典。諸元表が出典を描くため、日本語のインターフェースでは英語で書く。
# .copy-*: id は半角の二重引用符で囲む ("id")。Steerline はそれを読み戻して元の車両を見つける。
custom =
    .title = 車両の作成
    .save = 保存
    .prompt = 「車両の作成」ダイアログに入力してください:
    .name = 車両名:
    .suggested-name = { $base } (カスタム)
    .suggested-name-numbered = { $base } (カスタム { $n })
    .measures-metres = 寸法 (メートル)
    .measures-metres-degrees = 寸法 (メートルと度)
    .unit-metres = ユニット { $unit } (メートル)
    .unit-metres-degrees = ユニット { $unit } (メートルと度)
    .angles = 角度 (度)
    .length = 全長 (m):
    .width = 車体の幅 (m):
    .height = 全高 (m、不明なら 0):
    .front-overhang = 前端オーバハング (バンパから車軸まで) (m):
    .front-of-hitch = 連結点より前の長さ (m、連結点より後ろから始まる場合は負):
    .wheelbase = 軸距 (m):
    .front-to-rear-axle = 前端から後軸まで (m):
    .rear-overhang = 後端オーバハング (車軸からバンパまで) (m):
    .corner-chamfer = 角の丸み / 面取り (m):
    .front-axle-position = 前端から前軸まで (m):
    .front-track = 前輪の輪距 (m):
    .front-tyre = 前輪のタイヤ幅 (m):
    .rear-track = 後輪の輪距 (m):
    .rear-tyre = 後輪のタイヤ幅 (m):
    .counter-phase-front-lock = 逆位相時の前輪の切れ角 (°):
    .counter-phase-rear-lock = 逆位相時の後輪の切れ角 (°):
    .bogie-lock = かじ取ボギーの切れ角 (°):
    .articulation-joint = 前軸から屈折点まで (m):
    .frame-articulation = 車体屈折の最大角 (°):
    .articulation-ratio = 屈折角に対する後軸のかじ取角度の比:
    .reach-hitch = 荷台の支点からドローバーの連結点まで (m):
    .hitch = 後軸から連結点まで (m):
    .towed = 連結点から車軸まで (m):
    .between-bunks = 荷台の 2 つの支点の間隔 (m):
    .max-steer = 最大かじ取角度 (°)
    .two-wheel-front-lock = 2 輪かじ取モードの前輪の切れ角 (°)
    .max-rear-steer = 後輪の最大かじ取角度 (°)
    .skid-steer-angle = スキッドステアの等価な運動学的角度 (°)
    .articulated-steer-angle = 車体屈折式での前軸の運動学的角度 (°)
    .front-wheel-steer = 車体に対する前輪の最大角度 (°)
    .max-articulation = 最大屈折角 (°)
    .field-label = { $label }:
    .unit-label = ユニット { $unit }: { $label }
    .unit-prefix = ユニット { $unit }:
    .reserved-id = id「{ $id }」は使用できません: Windows がデバイス名として予約しています。
    .invalid-id = id「{ $id }」は使用できません: アクセントのない英字、数字、「-」、「_」だけを使い、空白は入れないでください。
    .taken-id = id が「{ $id }」の車両はすでにあります (ライブラリまたはカスタム車両)。
    .name-missing = 車両の名前を入力してください。
    .not-text = 「{ $key }」はテキストでなければなりません。
    .measure-not-a-number = 寸法「{ $measure }」が数値ではありません。
    .measures-do-not-fit = 寸法が合いません: { $reason }
    .no-folder = カスタム車両のフォルダーが見つかりませんでした。
    .not-saved = 車両は保存されませんでした: { $error }。
    .own-vehicle-of = { $base } をもとにしたカスタム車両
    .copy-unchanged = "{ $id }" のコピー、寸法の変更なし
    .copy-changed = "{ $id }" のコピー、寸法はユーザーが変更
    .copy-unchanged-of = "{ $id }" ("{ $origin }" から) のコピー、寸法の変更なし
    .copy-changed-of = "{ $id }" ("{ $origin }" から) のコピー、寸法はユーザーが変更
    .height-rule = 基本車両「{ $base }」による: その高さで、「車両の作成」では変更していないが、ユニットの長さまたは幅は変更されている。

## エンジンが伝える、無効な車両、その後輪かじ取、車両ファイルについての
## 内容。$field はすでに名前の付いた形で渡される: ファイルではキー付きで
## 「後端オーバハング (rear_overhang)」、「車両の作成」ダイアログではラベル
## だけ。数値は書かれた状態で渡される。

engine =
    .unit-in-file = ユニット { $unit }:
    .not-a-number = 数値ではない
    .infinity = 無限大
    .minus-infinity = 負の無限大
    .missing = 未指定
    .is = 値: { $value }
    .no-units = 車両にユニットがありません
    .max-steer = { $field }: { $value } は範囲 (0°, 80°) の外です
    .max-articulation = { $field }: 有限で負でない値でなければなりません (値: { $value })
    .rear-steering = { $field }: { $error }
    .not-finite = { $field }は有限でなければなりません (値: { $value })
    .not-positive = { $field }は正でなければなりません (値: { $value })
    .negative = { $field }は有限で負でない値でなければなりません (値: { $value })
    .height = { $field }は正の数でなければなりません (値: { $value })
    .height-source = 高さには出典と掲載箇所が必要です ({ $document } と { $locator })
    .height-rule = 参考の高さには算定根拠が必要です ({ $rule })
    .missing-steer-axle = { $field }は必須です
    .steer-axle-at-front = { $position_field } ({ $position }) は { $front_field } ({ $front }) と等しくなければなりません
    .wheelbase = { $field }は正でなければなりません (値: { $value })
    .joint = { $field }: { $joint_field }は 2 つの車軸の間、前軸の後方 0 m より大きく { $wheelbase } m 未満になければなりません (値: { $value })
    .steer-axle-on-towed = { $field }はユニット 1 と積荷のトレーラにだけ使えます
    .guided-axle = { $field }は荷台の支点の位置またはその前方で、かつ後軸より { $least } m 以上前になければなりません
    .towed-front = { $front_field } ({ $front }) は { $axle_field } − { $towed_field } ({ $from_hitch }) でなければなりません
    .towed-from-hitch = けん引されるユニットでは、{ $field }は必須で正でなければなりません ({ $given })
    .hitch = ユニットがユニット { $next } をけん引するときは、{ $field }は必須で有限でなければなりません ({ $given })
    .length = { $sum } = { $total } が { $length_field } = { $length } と一致しません
    .body = { $field }: { $error }
    .body-part = 長方形 { $part } は全長の内側にあり、終わる前に始まり、幅が正でなければなりません ({ $from } ～ { $to } m、幅 { $width } m)
    .body-gap = ユニットの前端から { $at } m 後方を覆う長方形がありません
    .body-width = 最も幅の広い長方形の幅は { $widest } m で、{ $width_field } ({ $width } m) と一致しなければなりません
    .body-chamfer = 角がとがっています: { $chamfer } は 0 でなければなりません
    .body-wheels = { $axle }で幅が { $width } m と、車輪 ({ $wheels } m) より狭くなっています
    .rear-only-needs-rigid = 後軸のみのかじ取には、車体が 1 つの単車が必要です
    .skid-steer-needs-rigid = スキッドステアには、車体が 1 つの単車が必要です
    .articulation-needs-one-body = 車体屈折式のかじ取には、1 つの車体として描いた車両が必要です
    .counter-phase-needs-rigid = 逆位相のかじ取には、車体が 1 つの単車が必要です
    .front-lock-range = { $field }は 0° と 80° の間 (両端を除く) でなければなりません
    .rear-lock-range = { $field }は 0° と 90° の間 (両端を除く) でなければなりません
    .lock-ratio = 切れ角の比が範囲外です
    .articulation-range = { $field }は 0° と { $limit } の間 (両端を除く) でなければなりません
    .manual-needs-towed-unit = 手動のボギーかじ取には、けん引されるユニットが必要です
    .max-angle-range = { $field }は 0° と 90° の間 (両端を除く) でなければなりません
    .angle-over-limit = 角度 { $angle } が限度 ±{ $limit } を超えています
    .articulation-steer-needs-towed-unit = 屈折角による後軸のかじ取には、けん引されるユニットが必要です
    .articulation-steer-range = { $field }は 0 より大きく、2 以下でなければなりません
    .reach-needs-trailer = 伸縮式ドローバーの積荷は、けん引するユニットとそのトレーラの間になければなりません
    .reach-range = { $field }は 0 より大きく、ドローバーが導く車軸までの長さが { $reach } m 以上でなければなりません
    .reach-bunk = 積荷の{ $hitch }は 0 でなければならず、そのトレーラに{ $axle }がない場合はトレーラの{ $towed }も 0 でなければなりません
    .reach-trailer-steering = 積荷のトレーラには使えません
    .no-counter-phase = このユニットには逆位相の後輪かじ取がありません。
    .no-manual = このユニットには手動の後軸かじ取がありません。
    .at-line = { $line } 行目: { $what }
    .prefixed = { $subject }: { $detail }
    .missing-field = フィールド「{ $field }」がありません
    .duplicate-key = フィールド「{ $field }」が重複しています
    .not-a-number-value = 値の型が想定と異なります: 数値でなければなりません
    .wrong-type = 値の型が想定と異なります
    .unknown-value = 値「{ $value }」を認識できません
    .malformed = ファイルが有効な TOML ではありません
    .folder-unreadable = フォルダーを読み込めませんでした ({ $why })
    .file-unreadable = ファイルを読み込めませんでした ({ $why })
    .io-not-found = 存在しません
    .io-permission-denied = アクセスが拒否されました
    .io-already-exists = 同じ名前のファイルがすでにあります
    .io-not-a-directory = パスの一部がフォルダーではなくファイルです
    .io-is-a-directory = ファイルではなくフォルダーです
    .io-storage-full = ディスクがいっぱいです
    .io-read-only = ディスクは読み取り専用です
    .io-not-utf8 = UTF-8 のテキストではありません
    .io-code = システム エラー { $code }
    .io-other = システム エラー
    .reserved-id = id「{ $id }」: Windows がデバイス名として予約しています
    .invalid-id = id「{ $id }」: アクセントのない英字、数字、「-」、「_」だけを使ってください
    .file-exists = ファイル { $path } はすでにあります
    .folder-not-created = フォルダー { $path } を作成できませんでした: { $why }
    .file-not-written = { $path } に書き込めませんでした: { $why }

## メッセージで名前を挙げる車両のフィールド

field =
    .height-metres = 全高
    .height-document = 高さの出典
    .height-locator = 高さの掲載箇所
    .height-derived = 高さの算定根拠
    .length-sum = 前端オーバハング + 軸距 + 後端オーバハング
    .wheelbase = 軸距
    .steer-axle-position = 前軸の位置
    .rear-axle-position = 後軸の位置
    .steer-axle-tyre = 前軸のタイヤ
    .rear-axle-tyre = 後軸のタイヤ
    .steer-axle-track = 前軸の輪距
    .rear-axle-track = 後軸の輪距
    .tyre-width = タイヤ幅
    .track = 輪距
    .position = 位置
    .hitch = 後軸から連結点までの距離
    .towed = 連結点から車軸までの距離
    .front-overhang = 前端オーバハング
    .rear-overhang = 後端オーバハング
    .corner-chamfer = 角の面取り
    .max-articulation = 最大屈折角
    .max-steer = 最大かじ取角度
    .rear-steering = 後輪かじ取
    .front-lock = 逆位相時の前輪の切れ角
    .rear-lock = 逆位相時の後輪の切れ角
    .max-angle = かじ取ボギーの切れ角
    .joint = 屈折点
    .articulation-ratio = 屈折角に対するかじ取角度の比
    .reach-hitch = ドローバーの連結点
    .steer-axle = 前軸
    .rear-axle = 後軸
    .length = 全長
    .width = 車体の幅
    .body = 車体平面形
