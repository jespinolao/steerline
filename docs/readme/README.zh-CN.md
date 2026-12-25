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
  <img src="img/calle-3d.png" alt="在 Open CAD Studio 中绘制的路口三维图形：铰接客车从带绿化分隔带的主干道左转，红色的扫掠范围位于车行道上。" width="100%">
</p>

## 概述

Steerline 是 [Open CAD Studio](https://www.opencadstudio.com)（OCS）的原生插件，用于显示车辆在图形中如何行驶。只需单击几次，即可让客车、货车或工程机械在平面图上行驶，Steerline 根据车辆的实际尺寸，绘制车身扫过的范围、车轮轨迹和车辆轮廓。它面向需要检查客车、货车和工程机械能否通过街道、交叉口、坡道和场地的设计人员。

## 主要特点

- **400 多种车辆**：40 多个国家和地区标准中的设计车辆，以及采用制造商数据的轿车、客车、货车、摩托车和工程机械，另外还可以创建自己的**自定义车辆**。
- **每个尺寸都有来源**：每个数值都注明其来源文件。
- **挂车和铰接车辆**：铰接列车、双挂列车和铰接客车，超出铰接角极限的姿态以红色绘制。
- **后轴转向和铰接转向**：后轮反相转向、仅后轴转向（叉车、正面吊）、中央铰接式装载机和自卸车、前轮转向加车架铰接的平地机，以及滑移转向。
- **驾驶模式**：自由、固定半径的圆弧和直行，可前进或倒车，另有标准转弯模板和街角转弯。
- **模拟和速度曲线**：以给定的车速、转向盘全程转动时间、超高和横向力系数 f 模拟轨迹，并沿轨迹绘制运行速度。横向力系数 f 取自为图形选定的标准的取值表。
- **平面图、侧视图和三维**：车辆参数表，包含平面图、侧视图和尺寸标注，以及沿轨迹放置的三维模型。
- **按图形设置单位**：采用图形的单位，或从 OCS 提供的单位中为图形选择（毫米、厘米、米、公里、英寸、英尺、英里和码）。

<p align="center">
  <img src="img/curva-3d.png" alt="带金属护栏和石笼挡墙的公路大弯道，三维绘制：运输原木的货车和挂车通过弯道，红色的扫掠范围保持在本车道内。" width="100%">
</p>

## 国家、地区和标准

| 国家或地区 | 标准 | 设计车辆 | 横向力系数 f 的取值表 |
|---|---|---:|---|
| 美国 | AASHTO | 19 | AASHTO |
| 美国（加利福尼亚州） | HDM | 5 | HDM 2023 |
| 加拿大（不列颠哥伦比亚省） | BC MoTI | 7 | BC MoTI 2019 |
| 加拿大（艾伯塔省） | HGDG | 15 | BC MoTI 2019 |
| 加拿大（安大略省） | MTO | 5 | — |
| 墨西哥 | SCT | 5 | NOM-004-SEDATU-2023, SCT 2018 |
| 洪都拉斯 | SOPTRAVI | 4 | SOPTRAVI 1996 |
| 智利 | REDEVU | 8 | MOP |
| 秘鲁 | DG-2018 | 9 | DG-2018 |
| 巴拉圭 | AASHTO | 15 | MOPC 2019 |
| 巴西 | DNIT | 9 | DNER 1999 |
| 西班牙 | Norma 3.1-IC | 7 | Norma 3.1-IC |
| 法国 | — | — | Sétra 2006 |
| 意大利 | — | — | DM 2001 |
| 爱尔兰 | DN-GEO-03060 | 6 | — |
| 荷兰 | CROW ¹ | 17 | — |
| 丹麦 | Vejregler | 13 | Vejregler 2023 |
| 瑞典 | VGU | 18 | VGU 2024 |
| 挪威 | N100 | 6 | N-V120 |
| 冰岛 | Veghönnunarreglur | 9 | — |
| 芬兰 | Väylävirasto | 6 | LO 30/2013 |
| 拉脱维亚 | LVC | 11 | — |
| 立陶宛 | R 36-01 | 11 | — |
| 波兰 | WR-D-31-1 | 9 | WR-D-24-2 |
| 捷克 | Metodika 2015 | 4 | — |
| 斯洛伐克 | SSC | 8 | — |
| 克罗地亚 | HC | 3 | — |
| 乌克兰 | ГБН В.2.3-37641918-555 (HBN V.2.3-555) | 6 | — |
| 以色列 | הנחיות לתכנון רחובות בערים (Hanchayot) | 9 | Hanchayot 2020 |
| 亚美尼亚 | ՀՀՇՆ 32-01 (HHShN 32-01) | 5 | HHShN 32-01 |
| 中国 | JTG D20 | 3 | CJJ 37-2012 |
| 香港 | TPDM | 11 | — |
| 台湾 | 公路路線設計規範 (MOTC) | 6 | MOTC 2026 |
| 日本 | 道路構造令 (Kozorei) | 4 | Kozorei |
| 韩国 | 도로구조규칙 (Gujo Gyuchik) | 4 | Gujo Gyuchik |
| 老挝 | RDM | 4 | AASHTO |
| 印度尼西亚 | PDGJ | 16 | PDGJ 2021 |
| 澳大利亚 | Austroads | 12 | Austroads 2026, MRWA 2026（西澳大利亚州） |
| 新西兰 | RTS 18 | 4 | — |
| 塞拉利昂 | SLRA | 3 | — |
| 利比里亚 | MPW | 2 | — |
| 加纳 | RDG | 7 | RDG 2023 |
| 尼日利亚 | FMW | 4 | AASHTO |
| 南苏丹 | MRB | 4 | MRB 2013（未铺装道路） |
| 埃塞俄比亚 | ERA | 4 | ERA 2013 |
| 乌干达 | URDM | 6 | — |
| 肯尼亚 | RDM 1.3 | 9 | RDM 1.3 |
| 坦桑尼亚 | RGDM | 5 | RGDM 2011 |
| 马拉维 | LVRM | 3 | LVRM 2020 |
| 赞比亚 | RDA | 5 | RDA 2019 |
| 莫桑比克 | ANE | 4 | ANE 2019 |
| 南非 | Red Book 2000 | 5 | Red Book 2000 |

¹ 尺寸来自用户的请求。目前 17 种车辆中有 5 种已与 CROW 的数据核对。

另有 87 种车辆采用制造商数据：轿车、厢式车、客车、货车、摩托车、应急车辆和工程机械。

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

Steerline 提供**十一种语言**，并使用 OCS 中选择的语言：西班牙语、英语、法语、德语、意大利语、简体中文、日语、韩语、巴西葡萄牙语、波兰语或芬兰语。任何葡萄牙语都显示巴西葡萄牙语，其他任何语言都显示英语。

使用中文、日语或韩语界面时，Steerline 绘制到图形中的文字使用英语，因为图形字体可能没有这些语言的字符。用户指南有英语版 [docs/guide.md](../guide.md) 和西班牙语版 [docs/guia.md](../guia.md)。

## 参与贡献

欢迎提供来源、更正、新车辆和三维模型，每个尺寸都要附上其已发布的来源。贡献指南为英文：[CONTRIBUTING.md](../../CONTRIBUTING.md)。

## 支持

如果 Steerline 对您的工作有帮助，可以通过 [GitHub Sponsors](https://github.com/sponsors/jespinolao) 支持其开发。

## 许可证

GPL-3.0-only，与 `ocs_plugin_api` 相同。参见 [`LICENSE`](../../LICENSE)。

车辆和制造商的名称以及三维模型的颜色归各自所有者所有；Steerline 与他们没有关联，也未获得他们的认可。
