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
  用于 Open CAD Studio 的车辆转向行驶轨迹分析。
</p>

<p align="center">
  <picture>
    <source media="(prefers-reduced-motion: reduce)" srcset="img/barrido-2d.png">
    <img src="img/barrido-2d.gif" alt="一辆 12 m 城市公交车在街道平面图上的丁字路口左转。Steerline 绘制它的扫掠范围、车轮轨迹，以及起点和每次单击处的车辆轮廓。" width="100%">
  </picture>
</p>

## 概述

Steerline 是 [Open CAD Studio](https://www.opencadstudio.com)（OCS）的原生插件，用于显示车辆在图形中如何行驶。只需单击几次，即可让客车、货车或工程机械在平面图上行驶，Steerline 根据车辆的实际尺寸，绘制车身扫过的范围、车轮轨迹和车辆轮廓。它面向需要检查客车、货车和工程机械能否通过街道、交叉口、坡道和场地的设计人员。

## 主要特点

- **250 多种车辆**：已发布标准中的设计车辆（AASHTO、REDEVU、DG-2018、西班牙的 Norma 3.1-IC、日本的《道路構造令》（Kozorei）、韩国的《도로구조규칙》（Gujo Gyuchik）、中国的《公路路线设计规范》（JTG D20）、墨西哥 SCT 的公路几何设计手册、巴西 DNIT 的城镇过境道路设计手册、澳大利亚 Austroads 的设计车辆指南、新西兰 RTS 18 的车辆转向行驶轨迹、瑞典的 VGU、芬兰 Väylävirasto 的平面交叉口指南、波兰的 WR-D-31-1、挪威的 N100、台湾 MOTC 的《公路路線設計規範》、丹麦的 Vejregler、加拿大不列颠哥伦比亚省对 TAC 指南的补充规定（BC MoTI）、香港的 TPDM 和肯尼亚的 RDM 1.3），以及采用制造商数据的市售车辆、客车、货车和工程机械，另外还可以创建自己的**自定义车辆**。
- **每个尺寸都有来源**：每个数值都注明其来源文件。
- **挂车和铰接车辆**：铰接列车、双挂列车和铰接客车，超出铰接角极限的姿态以红色绘制。
- **后轴转向和铰接转向**：后轮反相转向、仅后轴转向（叉车、正面吊）、中央铰接式装载机和自卸车、前轮转向加车架铰接的平地机，以及滑移转向。
- **驾驶模式**：自由、固定半径的圆弧和直行，可前进或倒车，另有标准转弯模板和街角转弯。
- **模拟和速度曲线**：以给定的车速、转向盘全程转动时间、超高和横向力系数 f 模拟轨迹，并沿轨迹绘制运行速度。横向力系数 f 取自每个图形选定的取值表，其依据为 MOP 的《Manual de Carreteras》（智利）、AASHTO 的《A Policy on Geometric Design of Highways and Streets》（2018 年，美国）、Norma 3.1-IC（西班牙）、DM 5 novembre 2001（意大利）、日本《道路構造令》（Kozorei）和韩国《도로구조규칙》（Gujo Gyuchik）的解说、CJJ 37-2012（中国）、NOM-004-SEDATU-2023 和 SCT 的《Manual de Proyecto Geométrico de Carreteras》（2018 年，墨西哥）、MTC 的《Manual de Carreteras: Diseño Geométrico》DG-2018（秘鲁）、DNER 的《Manual de projeto geométrico de rodovias rurais》（1999 年，巴西）、《Main Roads Supplement to the Austroads Guide to Road Design – Part 3: Geometric Design》（2026 年，西澳大利亚州）、Austroads 的《Guide to Road Design Part 3: Geometric Design》（2026 年，澳大利亚）、Trafikverket 的 VGU（2024 年，瑞典）、Liikennevirasto 的《Tien suuntauksen suunnittelu》（2013 年，芬兰）、城市道路指南 WR-D-24-2（2026 年，波兰）、Statens vegvesen 的《Premisser for geometrisk utforming av veger》（N-V120，2022 年，挪威）、MOTC 的《公路路線設計規範》（2026 年，台湾）、Vejdirektoratet 的 Vejregler（2023 年，丹麦）、《BC Supplement to TAC Geometric Design Guide》（2019 年，加拿大不列颠哥伦比亚省）、《Road Design Manual》RDM 1.3（2025 年，肯尼亚），或由其最小圆曲线半径推导的 Sétra 2006（法国）。
- **平面图、侧视图和三维**：车辆参数表，包含平面图、侧视图和尺寸标注，以及沿轨迹放置的三维模型。
- **按图形设置单位**：采用图形的单位，或从 OCS 提供的单位中为图形选择（毫米、厘米、米、公里、英寸、英尺、英里和码）。

<p align="center">
  <picture>
    <source media="(prefers-reduced-motion: reduce)" srcset="img/barrido-3d.png">
    <img src="img/barrido-3d.gif" alt="同一转弯的三维视图：公交车模型驶过街道，在路面上留下扫掠带，扫掠带在转角内侧越过路缘石。" width="100%">
  </picture>
</p>

## 工作原理

1. 在 **Steerline** 功能区选项卡上，用 **车辆库** 选择车辆。
2. 在平面图上单击给出轨迹：起点、方向，然后依次单击后续各点。在自由模式下，车辆可以在每次单击处停下并转动车轮，然后保持转向盘不动行驶到下一次单击处；对用光标拖出的路径，车辆会按原样沿其行驶。Ctrl+Z 撤销最后一次单击，**倒车** 按钮在前进和倒车之间切换。
3. Steerline 将扫掠范围、车轮轨迹和车辆轮廓绘制为普通的 OCS 实体，放在各自的图层上。
4. 可以编辑这些点、以某一车速模拟轨迹，或在三维中查看。轨迹保存在图形中。

完整的用户指南见 [docs/guide.md](../guide.md)（英语）和 [docs/guia.md](../guia.md)（西班牙语）。

## 安装

Steerline 需要 Windows、Linux 或 macOS（x86_64 或 ARM）上的 **OCS 2026.52**（插件 API 81）。每项更改都在 Windows、Linux 和 macOS 上测试。每个版本都为每种系统和架构编译一个库，并在发布前逐一测试。在 OCS 中，它已在 Windows x86_64 和 Linux 上使用过；尚未在 macOS 上试用。

1. 在 OCS 中打开插件管理器：起始页上的 **插件**，或 `PLUGINS` 命令。
2. 在 **从 GitHub 添加** 下，粘贴 `https://github.com/jespinolao/steerline`，然后选择 **添加仓库**。
3. 在 Steerline 上选择 **安装**。
4. 重新启动 OCS。Steerline 会显示为单独的功能区选项卡。

## 语言

Steerline 使用 OCS 中选择的语言：西班牙语、英语、法语、德语、意大利语、简体中文、日语、韩语、巴西葡萄牙语、波兰语或芬兰语。任何葡萄牙语（包括欧洲葡萄牙语）都显示巴西葡萄牙语；其他任何语言（包括繁体中文）都显示英语。使用中文、日语或韩语界面时，Steerline 绘制到图形中的文字（车辆参数表、速度曲线和模板标注）使用英语，因为图形字体可能没有这些语言的字符；您为自己的车辆起的名称按输入的原样绘制。更改语言后，Steerline 无需重新启动 OCS 即可切换：自 OCS 2026.49 起（OCS PR #3852），OCS 会以新语言重新启动其插件。用户指南有英语版 [docs/guide.md](../guide.md) 和西班牙语版 [docs/guia.md](../guia.md)。

## 参与贡献

欢迎提供来源、更正、新车辆和三维模型，每个尺寸都要附上其已发布的来源。贡献指南为英文：[CONTRIBUTING.md](../../CONTRIBUTING.md)。

## 支持

如果 Steerline 对您的工作有帮助，可以通过 [GitHub Sponsors](https://github.com/sponsors/jespinolao) 支持其开发。

## 许可证

GPL-3.0-only，与 `ocs_plugin_api` 相同。参见 [`LICENSE`](../../LICENSE)。

车辆和制造商的名称以及三维模型的颜色归各自所有者所有；Steerline 与他们没有关联，也未获得他们的认可。
