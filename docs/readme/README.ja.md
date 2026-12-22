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
  Open CAD Studio のための車両旋回軌跡の解析。
</p>

<p align="center">
  <picture>
    <source media="(prefers-reduced-motion: reduce)" srcset="img/barrido-2d.png">
    <img src="img/barrido-2d.gif" alt="12 m の路線バスが、街路の平面図上の T 字路で左折します。Steerline は、その通過範囲、車輪の軌跡、そして出発時とクリックごとの車両の輪郭を描きます。" width="100%">
  </picture>
</p>

## 概要

Steerline は [Open CAD Studio](https://www.opencadstudio.com) (OCS) のネイティブプラグインで、図面の中で車両がどのように動くかを示します。数回クリックするだけでバス、トラック、作業機械を平面図上で走らせることができ、Steerline は車両の実際の寸法から計算して、車体が通過する範囲、車輪の軌跡、車両の輪郭を描きます。バス、トラック、作業機械が街路、交差点、スロープ、ヤードを通れるかどうかを確認する必要がある設計者のために作られています。

## 主な特長

- **250 台を超える車両**: 公表された基準の設計車両 (AASHTO、REDEVU、DG-2018、スペインの Norma 3.1-IC、日本の道路構造令 (Kozorei)、韓国の도로구조규칙 (Gujo Gyuchik)、中国の JTG D20、メキシコ SCT の道路幾何設計マニュアル、ブラジル DNIT の都市部通過道路設計マニュアル、オーストラリア Austroads の設計車両ガイド、ニュージーランドの RTS 18 の走行軌跡図、スウェーデンの VGU、フィンランド Väylävirasto の平面交差点ガイド、ポーランドの WR-D-31-1、ノルウェーの N100、台湾の公路路線設計規範 (MOTC)、デンマークの Vejregler、カナダのブリティッシュコロンビア州による TAC 指針の補足 (BC MoTI)、香港の TPDM、ケニアの RDM 1.3) と、メーカーのデータによる市販車、バス、トラック、作業機械。独自の**カスタム車両**も作れます。
- **すべての寸法に出典**: 各値に、その出典となる文書を明記しています。
- **トレーラと連結車両**: セミトレーラ連結車、ダブル連結車、連節バスに対応し、屈折角の限界を超える姿勢は赤で描きます。
- **後輪かじ取と車体屈折**: 逆位相の後輪かじ取、後輪だけのかじ取 (フォークリフト、リーチスタッカ)、車体屈折式のローダとダンプ、前輪をかじ取りしフレームを屈折させるモーターグレーダ、そしてスキッドステア。
- **走行モード**: フリー、半径一定の円弧、直進を、前進でも後退でも使えます。標準の旋回テンプレートとコーナー旋回もあります。
- **シミュレーションと速度プロファイル**: 速度、ステアリングのロックトゥロック時間、片勾配、横すべり摩擦係数を与えて軌跡をシミュレーションし、その軌跡に沿った走行速度を描きます。横すべり摩擦係数は図面ごとに選ぶ表から取ります。その表は、MOP の Manual de Carreteras (チリ)、AASHTO の A Policy on Geometric Design of Highways and Streets、2018 年 (米国)、Norma 3.1-IC (スペイン)、DM 5 novembre 2001 (イタリア)、日本の道路構造令 (Kozorei) と韓国の도로구조규칙 (Gujo Gyuchik) の解説、CJJ 37-2012 (中国)、NOM-004-SEDATU-2023 と SCT の Manual de Proyecto Geométrico de Carreteras、2018 年 (メキシコ)、MTC の Manual de Carreteras: Diseño Geométrico DG-2018 (ペルー)、DNER の Manual de projeto geométrico de rodovias rurais、1999 年 (ブラジル)、Main Roads Supplement to the Austroads Guide to Road Design – Part 3: Geometric Design、2026 年 (西オーストラリア州)、Austroads の Guide to Road Design Part 3: Geometric Design、2026 年 (オーストラリア)、Trafikverket の VGU、2024 年 (スウェーデン)、Liikennevirasto の Tien suuntauksen suunnittelu、2013 年 (フィンランド)、街路の指針 WR-D-24-2、2026 年 (ポーランド)、Statens vegvesen の Premisser for geometrisk utforming av veger (N-V120)、2022 年 (ノルウェー)、MOTC の公路路線設計規範、2026 年 (台湾)、Vejdirektoratet の Vejregler、2023 年 (デンマーク)、BC Supplement to TAC Geometric Design Guide、2019 年 (カナダ、ブリティッシュコロンビア州)、Road Design Manual RDM 1.3、2025 年 (ケニア)、またはその最小曲線半径から導いた Sétra 2006 (フランス) にもとづきます。
- **平面図、側面図、3D**: 平面図、側面図、寸法を載せた車両の諸元表と、軌跡に沿って配置する 3D モデル。
- **図面ごとの単位**: 図面の単位を使うか、OCS が提供する単位 (ミリメートル、センチメートル、メートル、キロメートル、インチ、フィート、マイル、ヤード) から図面ごとに選べます。

<p align="center">
  <picture>
    <source media="(prefers-reduced-motion: reduce)" srcset="img/barrido-3d.png">
    <img src="img/barrido-3d.gif" alt="同じ旋回の 3D 表示: バスのモデルが街路を走り、路面と、コーナー内側の縁石の上に通過範囲の帯を残します。" width="100%">
  </picture>
</p>

## 使い方

1. **Steerline** リボン タブの **ライブラリ** で車両を選びます。
2. 平面図上で経路をクリックします。始点、開始方向、続いて次の各点です。フリーモードでは、車両はクリックごとに停止して車輪を切ることができ、その後はハンドルを保ったまま次のクリックまで走ります。カーソルでドラッグした経路は、描いたとおりにたどります。Ctrl+Z で最後のクリックを取り消し、**後退** ボタンで前進と後退を切り替えます。
3. Steerline は通過範囲、車輪の軌跡、車両の輪郭を、専用のレイヤーに通常の OCS の図形として描きます。
4. 点を編集したり、ある速度で軌跡をシミュレーションしたり、3D で表示したりできます。軌跡は図面に保存されます。

詳しいユーザーガイドは [docs/guide.md](../guide.md) (英語) と [docs/guia.md](../guia.md) (スペイン語) にあります。

## インストール

Steerline には、Windows、Linux、macOS (x86_64 または ARM) 上の **OCS 2026.52** (プラグイン API 81) が必要です。すべての変更は Windows、Linux、macOS でテストしています。各リリースではシステムとアーキテクチャごとにライブラリをビルドし、公開前にそれぞれをテストします。OCS 上では Windows x86_64 と Linux で使われており、macOS ではまだ試されていません。

1. OCS でプラグインマネージャーを開きます。スタートページの **プラグイン**、または `PLUGINS` コマンドです。
2. **GitHub から追加** に `https://github.com/jespinolao/steerline` を貼り付け、**リポジトリを追加** を選びます。
3. Steerline の **インストール** を選びます。
4. OCS を再起動します。Steerline は専用のリボン タブとして表示されます。

## 言語

Steerline は OCS で選んだ言語で表示されます。スペイン語、英語、フランス語、ドイツ語、イタリア語、簡体字中国語、日本語、韓国語、ブラジル・ポルトガル語、ポーランド語、フィンランド語です。ポルトガル語は、ヨーロッパのポルトガル語も含め、ブラジル・ポルトガル語で表示されます。そのほかの言語では、繁体字中国語も含め、英語で表示されます。中国語、日本語、韓国語では、Steerline が図面に描く文字 (車両の諸元表、速度プロファイル、テンプレートの注記) は英語になります。図面のフォントに、これらの言語の文字がない場合があるためです。ただし、ご自身の車両に付けた名前は、入力したとおりに描かれます。言語の変更は、OCS を再起動しなくても Steerline に反映されます。OCS 2026.49 (OCS PR #3852) から、OCS が新しい言語でプラグインを再起動するためです。ユーザーガイドには英語版 [docs/guide.md](../guide.md) とスペイン語版 [docs/guia.md](../guia.md) があります。

## 貢献

出典、修正、新しい車両、3D モデルを歓迎します。すべての寸法に、公表された出典を付けてください。貢献ガイドは英語です: [CONTRIBUTING.md](../../CONTRIBUTING.md)。

## 支援

Steerline がお仕事の役に立っているなら、[GitHub Sponsors](https://github.com/sponsors/jespinolao) で開発を支援できます。

## ライセンス

GPL-3.0-only で、`ocs_plugin_api` と同じです。[`LICENSE`](../../LICENSE) を参照してください。

車両名とメーカー名、および 3D モデルの色は、それぞれの所有者に帰属します。Steerline はそれらの所有者と提携しておらず、承認も受けていません。
