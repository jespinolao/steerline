# Steerline 简体中文目录，译自西班牙语目录 (es-ES)，即原文。Steerline
# 没有的语言显示英语，与 Open CAD Studio 相同。
#
# 键名（“=”左侧）不翻译；命令名 (STLN …)、图层名 (STEERLINE-…) 和记录名
# 也不翻译。每个 { $value } 保留原名。数字传入时已写好，使用小数点。
#
# 图中的文字（参数表、速度曲线和模板的标注）用英语绘制：图形字体不一定
# 有汉字字形。
#
# 术语：采用 JTG D20、CJJ 37、GB 1589 和 GB 7258 的用语：设计车辆、外廓
# 尺寸、总长、总宽、总高、前悬、后悬、轴距、轮距、最小转弯半径、转向角、
# 超高、横向力系数 f、铰接客车、铰接列车、半挂牵引车、半挂车。转弯轨迹
# 按 CJJ 37 称“车辆转向行驶轨迹”：单独的“行驶轨迹”不是转弯轨迹。横向力
# 系数总是带符号 f，以区别于路面测得的横向力系数。

## 插件

plugin =
    .description = 车辆转向行驶轨迹：大型客车和货车转弯时在平面图上扫过的范围。

## 通用文本

common =
    .ok = 确定
    .close = 关闭
    .cancel = 取消
    .point-not-valid = 该点无效。
    .pick-an-entity = 选择轨迹中的一个实体。
    .pick-the-path = 选择轨迹：

## 功能区：组和按钮。换行把标签分成两行。

ribbon =
    .vehicle = 车辆
    .library = 车辆库
    .create-vehicle =
        创建
        车辆
    .path = 轨迹
    .drive = 驾驶
    .follow =
        沿线
        行驶
    .continue = 继续
    .continue-as-new = 作为新轨迹继续
    .copy-and-continue = 复制并继续
    .corner = 街角
    .free = 自由
    .straight = 直行
    .arc = 圆弧
    .reverse = 倒车
    .edit = 编辑
    .remove-segment = 删除轨迹段
    .change-vehicle =
        更换
        车辆
    .uncouple = 脱挂
    .couple = 挂接
    .sheet = 参数表
    .simulate = 模拟
    .profile = 速度曲线
    .clearance = 碰撞检查
    .view-3d = 三维视图
    .delete = 删除
    .settings = 设置
    .commands = 命令

## 命令行

commands =
    .extra-word = 多余的“{ $word }”。
    .unknown = 未知命令：{ $command }。
    .action = 操作 <DRIVE>：
    .vehicle-id = 车辆 ID <无>：

## “Steerline 命令”对话框 (STLN COMMANDS)：每个命令的作用，一行。命令
## 由插件添加，不翻译。

help =
    .ask = 询问操作；按 Enter 即驾驶。
    .drive = 在平面图上驾驶当前车辆。
    .follow = 驾驶当前车辆沿已绘制的线行驶。
    .continue = 从轨迹的终点继续该轨迹。
    .continue-new = 从另一条轨迹的终点开始新轨迹，原轨迹不变。
    .copy = 复制一条轨迹并继续绘制副本。
    .edit = 修改轨迹的单击点。
    .remove-segment = 删除已绘轨迹的最后一段。
    .change-vehicle = 用指定的车辆或车辆库中的车辆重做轨迹。
    .uncouple = 在某点留下挂车，仅用牵引车继续行驶。
    .couple = 将脱挂轨迹的挂车重新挂接。
    .free = 默认模式：车辆跟随光标。
    .straight = 驾驶时，每个点保持当前方向。
    .arc = 固定半径的圆弧；点确定其角度。
    .reverse = 驾驶时，在倒车与前进之间切换。
    .steering = 高级设置：自由和圆弧模式的转弯半径。
    .sheet = 在轨迹旁绘制车辆参数表。
    .simulate = 按某一车速模拟轨迹，并叠加绘制。
    .profile = 沿轨迹的运行速度。
    .clearance = 标出轨迹触碰路缘石或障碍物的位置。
    .view-3d = 显示或隐藏轨迹上的三维车辆。
    .template = 车辆的标准转弯，标注各半径。
    .corner = 任意角度的转弯，含驶入段、驶出段和标注。
    .style = 轨迹的颜色、线型、线宽和填充。
    .delete = 删除已绘制的轨迹。
    .library = 列出车辆，或设置当前车辆。
    .custom = 以指定的车辆或当前车辆为基础定义自定义车辆。
    .settings = 图形单位、横向力系数 f 的标准和轨迹样式。
    .commands = 列出这些命令。

commands-dialog =
    .title = Steerline 命令
    .prompt = 关闭“Steerline 命令”对话框：

## 当前车辆和进行中的驾驶

steerline =
    .no-drive = 没有进行中的驾驶。
    .other-drawing = 进行中的驾驶在另一个图形中。
    .not-found-with-rejected = { $error } 被拒绝的自定义车辆：{ $reasons }
    .no-such-vehicle = 没有 id 为“{ $id }”的车辆。
    .rejected = 自定义车辆被拒绝：{ $reason }
    .current-vehicle-missing = 找不到当前车辆“{ $id }”。

## STLN FINISH

mailbox =
    .nothing = Steerline 没有需要完成的操作。
    .superseded = 未绘制任何内容：另一个命令先开始了。
    .other-drawing = 未绘制任何内容：该轨迹属于另一个图形。

## 会话之间记住的内容

remember =
    .not-saved = 无法将当前车辆保存到 { $path }。

## 图形单位：OCS 的名称（其 zh-CN 目录）

units =
    .from-drawing = 取自图形
    .millimeters = 毫米
    .centimeters = 厘米
    .meters = 米
    .kilometers = 公里
    .inches = 英寸
    .feet = 英尺
    .miles = 英里
    .yards = 码

## 为什么无法读取已保存的记录（设置或样式）

record =
    .unknown-format = 其格式未知
    .cut-or-invalid = 其文本被截断或无效
    .newer = 它由更新版本的 Steerline 保存（格式 { $version }；本版本最多读取 { $known }）
    .missing-data = 缺少某个值，或某个值的格式不符
    .no-version = 未注明其版本

## 单元高度的来源

height =
    .published = 制造商
    .design = 标准
    .reference = 参考
    .declared = 用户输入
    .no-source = 无来源

## STLN SETTINGS 和 STLN STYLE：对话框及其三个部分

settings =
    .title = Steerline 设置
    .units = 单位
    .drawing-units = 图形单位：
    .standard = 标准
    .side-friction-table = 横向力系数 f 的取值表：
    .style = 样式
    .prompt = 完成“Steerline 设置”对话框：

## 横向力系数的标准：设置列表中的名称，对话框说明、参数表和速度曲线中的
## 简称，以及由更新版本保存的取值表的错误。标准名称不翻译。

standard =
    .mop = MOP (智利)
    .aashto = AASHTO (美国)
    .es-3-1-ic = Norma 3.1-IC (西班牙)
    .fr-setra-2006 = Sétra 2006, confort (法国)
    .it-dm-2001-extraurbane = DM 2001 extraurbane (意大利)
    .it-dm-2001-urbane = DM 2001 urbane (意大利)
    .jp-kozorei = Kozorei (日本)
    .kr-gujo = Gujo Gyuchik (韩国)
    .cn-cjj-37 = CJJ 37-2012 (中国)
    .mx-nom-004 = NOM-004-SEDATU-2023 (墨西哥)
    .mx-sct-2018 = SCT 2018, intersecciones (墨西哥)
    .pe-dg-2018 = DG-2018 (秘鲁)
    .br-dner-1999 = DNER 1999 (巴西)
    .au-mrwa-2026 = MRWA 2026 (西澳大利亚州)
    .au-austroads-2026 = Austroads 2026 (澳大利亚)
    .se-vgu-2024 = VGU 2024 (瑞典)
    .fi-lo-30 = LO 30/2013 (芬兰)
    .pl-wr-d-24 = WR-D-24-2 (波兰)
    .no-v120 = N-V120 (挪威)
    .tw-motc-2026 = MOTC 2026 (台湾)
    .dk-vejregler-2023 = Vejregler 2023 (丹麦)
    .ca-bc-moti-2019 = BC MoTI 2019 (加拿大)
    .ke-rdm-2025 = RDM 1.3 (肯尼亚)
    .py-mopc-2019 = MOPC 2019 (巴拉圭)
    .id-pdgj-2021 = PDGJ 2021 (印度尼西亚)
    .il-hanchayot-2020 = Hanchayot 2020 (以色列)
    .za-red-book-2000 = Red Book 2000 (南非)
    .gh-rdg-2023 = RDG 2023 (加纳)
    .hn-soptravi-1996 = SOPTRAVI 1996 (洪都拉斯)
    .am-hhshn-2022 = HHShN 32-01 (亚美尼亚)
    .mz-ane-2019 = ANE 2019 (莫桑比克)
    .us-ca-hdm-2023 = HDM 2023 (加利福尼亚州)
    .tz-rgdm-2011 = RGDM 2011 (坦桑尼亚)
    .zm-rda-2019 = RDA 2019 (赞比亚)
    .mw-lvrm-2020 = LVRM 2020 (马拉维)
    .et-era-2013 = ERA 2013 (埃塞俄比亚)
    .ss-mrb-2013 = MRB 2013 未铺装 (南苏丹)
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
    .ss-mrb-2013-short = MRB 2013 未铺装
    .newer = 图形中横向力系数 f 的取值表由更新版本的 Steerline 保存。

## STLN LIBRARY：车辆库对话框

library =
    .title = 车辆库 — 选择当前车辆
    .change-title = 车辆库 — 更换车辆
    .select = 选择车辆
    .prompt = 在对话框中选择车辆：
    .no-vehicles = 没有可用的车辆。
    .category = 类别 / 标准
    .vehicle = 车辆
    .view = 视图
    .view-side = 侧视
    .view-plan = 平面
    .view-3d = 三维
    .dimensions = 外廓尺寸
    .turning-and-configuration = 转弯与构型
    .overall-length = 总长
    .width = 总宽
    .max-width = 最大宽度
    .wheelbase = 轴距
    .wheelbase-unit-1 = 轴距 · 单元 1
    .front-overhang = 前悬
    .front-overhang-unit-1 = 前悬 · 单元 1
    .rear-overhang = 后悬
    .rear-overhang-unit-1 = 后悬 · 单元 1
    .overall-height = 总高
    .height-of-unit = 高度 · 单元 { $unit }
    .no-data = 无数据
    .min-front-axle-radius = 前轴中心最小转弯半径
    .outer-tyre-radius = 前外轮外缘转弯半径
    .max-steer = 最大转向角
    .steering = 转向方式
    .rear-only = 仅后轴转向
    .skid-steer = 滑移转向
    .articulated = 中央铰接转向
    .front-steer-articulated = 前轮转向加铰接
    .outer-front-wheel-radius = 前外轮中心转弯半径
    .rear-lock = 后轮最大转角
    .max-articulation = 最大铰接角
    .variant = 版本
    .market = 市场

## 车辆库：列表的类别。“市售”：在售车辆，采用制造商的数据。

category =
    .all = 全部类别
    .redevu = 智利 — REDEVU
    .red-urban = 智利 — RED 城市公交车
    .aashto = AASHTO
    .dg2018 = DG-2018
    .es-3-1-ic = 西班牙 — 3.1-IC
    .jp-kozorei = 日本 — Kozorei
    .kr-gujo = 韩国 — Gujo Gyuchik
    .cn-jtg-d20 = 中国 — JTG D20
    .mx-sct = 墨西哥 — SCT
    .br-dnit = 巴西 — DNIT
    .au-austroads = 澳大利亚 — Austroads
    .nz-rts18 = 新西兰 — RTS 18
    .se-vgu = 瑞典 — VGU
    .fi-vayla = 芬兰 — Väylävirasto
    .pl-wrd31 = 波兰 — WR-D-31-1
    .no-n100 = 挪威 — N100
    .tw-motc = 台湾 — MOTC
    .dk-vejregler = 丹麦 — Vejregler
    .ca-bc-moti = 加拿大 (不列颠哥伦比亚省) — BC MoTI
    .hk-tpdm = 香港 — TPDM
    .ke-rdm = 肯尼亚 — RDM 1.3
    .nl-crow = 荷兰 — CROW
    .ss-mrb = 南苏丹 — MRB
    .lr-mpw = 利比里亚 — MPW
    .sl-slra = 塞拉利昂 — SLRA
    .ug-urdm = 乌干达 — URDM
    .et-era = 埃塞俄比亚 — ERA
    .lt-r3601 = 立陶宛 — R 36-01
    .la-rdm = 老挝 — RDM
    .mw-lvrm = 马拉维 — LVRM
    .ng-fmw = 尼日利亚 — FMW
    .zm-rda = 赞比亚 — RDA
    .tz-rgdm = 坦桑尼亚 — RGDM
    .ca-on-mto = 加拿大 (安大略省) — MTO
    .ca-ab-hgdg = 加拿大 (艾伯塔省) — HGDG
    .us-ca-hdm = 美国 (加利福尼亚州) — HDM
    .ua-hbn = 乌克兰 — HBN V.2.3-555
    .mz-ane = 莫桑比克 — ANE
    .am-hhshn = 亚美尼亚 — HHShN 32-01
    .hr-hc = 克罗地亚 — HC
    .hn-soptravi = 洪都拉斯 — SOPTRAVI
    .gh-rdg = 加纳 — RDG
    .is-vhr = 冰岛 — Veghönnunarreglur
    .sk-ssc = 斯洛伐克 — SSC
    .cz-metodika = 捷克 — Metodika 2015
    .za-redbook = 南非 — Red Book 2000
    .il-hanchayot = 以色列 — Hanchayot
    .lv-lvc = 拉脱维亚 — LVC
    .ie-dngeo = 爱尔兰 — DN-GEO-03060
    .id-pdgj = 印度尼西亚 — PDGJ
    .car = 市售 — 轿车
    .suv = 市售 — SUV
    .pickup = 市售 — 皮卡
    .van = 市售 — 厢式车
    .truck = 市售 — 货车
    .tractor = 市售 — 半挂牵引车
    .bus = 市售 — 客车
    .motorcycle = 市售 — 摩托车
    .cycles = 市售 — 自行车
    .commercial = 市售车辆
    .emergency = 特种 — 应急
    .fire = 特种 — 消防
    .port = 特种 — 港口
    .heavy-haulage = 特种 — 大件运输
    .mining = 特种 — 矿用
    .mobile-crane = 特种 — 流动式起重机
    .construction = 特种 — 工程机械
    .custom = 自定义

## 车辆名称：每个车辆 id 一个 `vehicle` 属性（西班牙语读取每个车辆文件的
## 名称）。不带挂车的车辆带此标记。

names =
    .uncoupled = { $name } (无挂车)

## 内置车辆，按 id。标准名和制造商名保留，车型名按制造商的写法；括号中的
## 说明要翻译，其中的市场必须与 `market` 中的相同，车辆库另行显示市场。
## 名称中的括号用半角括号，前加空格。小数用小数点。

vehicle =
    .aashto-a-bus = 铰接客车 A-BUS 18.29 m (AASHTO)
    .aashto-bus-12 = 城际客车 BUS-12 12.36 m (AASHTO)
    .aashto-bus-14 = 城际客车 BUS-14 13.86 m (AASHTO)
    .aashto-city-bus = 城市客车 CITY-BUS 12.19 m (AASHTO)
    .aashto-mh = 旅居车 MH 9.15 m (AASHTO)
    .aashto-mh-b = 旅居车牵引船艇挂车 MH/B 16.16 m (AASHTO)
    .aashto-p = 小客车 P 5.79 m (AASHTO)
    .aashto-p-b = 小客车牵引船艇挂车 P/B 12.80 m (AASHTO)
    .aashto-p-t = 小客车牵引旅居挂车 P/T 14.84 m (AASHTO)
    .aashto-s-bus-11 = 校车 S-BUS-11 10.91 m (AASHTO)
    .aashto-s-bus-12 = 校车 S-BUS-12 12.19 m (AASHTO)
    .aashto-su-12 = 三轴载重汽车 SU-12 12.04 m (AASHTO)
    .aashto-su-9 = 两轴载重汽车 SU-9 9.14 m (AASHTO)
    .aashto-wb-12 = 铰接列车 WB-12 13.87 m (AASHTO)
    .aashto-wb-19 = 铰接列车 WB-19 21.03 m (AASHTO)
    .aashto-wb-20 = 铰接列车 WB-20 22.40 m (AASHTO)
    .aashto-wb-20d = 双挂列车 WB-20D 22.04 m (AASHTO)
    .aashto-wb-28d = Rocky Mountain 双挂列车 WB-28D 29.67 m (AASHTO)
    .aashto-wb-33d = Turnpike 双挂列车 WB-33D 34.75 m (AASHTO)
    .am-hhshn-automovil = 小客车 4.90 m (HHShN 32-01)
    .am-hhshn-bus = 三轴客车 15.00 m (HHShN 32-01)
    .am-hhshn-camion = 载重汽车 12.00 m (HHShN 32-01)
    .am-hhshn-camion-remolque = 全挂汽车列车 19.80 m (HHShN 32-01)
    .am-hhshn-semirremolque = 铰接列车 16.50 m (HHShN 32-01)
    .au-austroads-automovil = 小客车 5.20 m (Austroads)
    .au-austroads-automovil-remolque = 小客车牵引挂车 17.60 m (Austroads)
    .au-austroads-bitren-25 = B 型双挂列车 25.00 m (Austroads)
    .au-austroads-bitren-26 = B 型双挂列车 26.00 m (Austroads)
    .au-austroads-bus-articulado = 铰接客车 19.00 m (Austroads)
    .au-austroads-bus-rigido-largo = 长型单体客车 14.50 m (Austroads)
    .au-austroads-camion-bus-rigido = 单体载重汽车或客车 12.50 m (Austroads)
    .au-austroads-semirremolque = 铰接列车 19.00 m (Austroads)
    .au-austroads-semirremolque-largo = 长半挂铰接列车 25.00 m (Austroads)
    .au-austroads-tren-tipo-1 = I 型公路列车 36.20 m (Austroads)
    .au-austroads-tritren = B 型三挂列车 35.40 m (Austroads)
    .au-austroads-vehiculo-servicio = 服务车 8.80 m (Austroads)
    .br-dnit-bt7 = 七轴双挂列车 BT7 19.80 m (DNIT)
    .br-dnit-bt9 = 九轴双挂列车 BT9 25.00 m (DNIT)
    .br-dnit-btl = 加长九轴双挂列车 BTL 30.00 m (DNIT)
    .br-dnit-ca = 铰接列车 CA 18.60 m (DNIT)
    .br-dnit-cg = 车辆运输铰接列车 CG 22.40 m (DNIT)
    .br-dnit-co = 普通载重汽车或客车 CO 9.10 m (DNIT)
    .br-dnit-o = 长型城市客车 O 12.20 m (DNIT)
    .br-dnit-or = 城际客车 OR 14.00 m (DNIT)
    .br-dnit-vp = 轻型车 VP 5.80 m (DNIT)
    .ca-ab-hgdg-automovil = 小客车 P 5.80 m (HGDG)
    .ca-ab-hgdg-automovil-casa-rodante = 小客车牵引旅居挂车 Pt 14.90 m (HGDG)
    .ca-ab-hgdg-bitren-wb23 = B 型双挂列车 WB-23 25.00 m (HGDG)
    .ca-ab-hgdg-bus-articulado = 铰接客车 A-BUS 18.40 m (HGDG)
    .ca-ab-hgdg-bus-interurbano = 城际客车 I-BUS 12.20 m (HGDG)
    .ca-ab-hgdg-bus-urbano = 城市客车 BUS 12.10 m (HGDG)
    .ca-ab-hgdg-camion = 两轴载重汽车 SU9 9.10 m (HGDG)
    .ca-ab-hgdg-doble-wb28 = Rocky Mountain 双挂列车 WB-28 31.00 m (HGDG)
    .ca-ab-hgdg-doble-wb36 = Turnpike 双挂列车 WB-36 38.00 m (HGDG)
    .ca-ab-hgdg-semirremolque-wb12 = 铰接列车 WB-12 15.20 m (HGDG)
    .ca-ab-hgdg-semirremolque-wb15 = 铰接列车 WB-15 16.70 m (HGDG)
    .ca-ab-hgdg-semirremolque-wb17 = 铰接列车 WB-17 19.50 m (HGDG)
    .ca-ab-hgdg-semirremolque-wb21 = 铰接列车 WB-21 25.00 m (HGDG)
    .ca-ab-hgdg-tracto-maderero = 木材运输牵引车带 jeep 拖台和长货挂车 LOG 30.50 m (HGDG)
    .ca-ab-hgdg-triple-wb33 = 三挂列车 WB-33 35.00 m (HGDG)
    .ca-bc-camion-maderero = 木材运输全挂汽车列车 LG3 21.78 m (BC MoTI)
    .ca-bc-doble-rmd31 = Rocky Mountain 双挂列车 RMD31 31.00 m (BC MoTI)
    .ca-bc-doble-rmd32 = Rocky Mountain 双挂列车 RMD32 32.00 m (BC MoTI)
    .ca-bc-doble-tpd41 = Turnpike 双挂列车 TPD41 40.97 m (BC MoTI)
    .ca-bc-semirremolque-wb15 = 铰接列车 WB-15 19.55 m (BC MoTI)
    .ca-bc-semirremolque-wb24 = 铰接列车 WB-24 34.70 m (BC MoTI)
    .ca-bc-tracto-maderero = 木材运输牵引车带 jeep 拖台和长货挂车 LG5 22.67 m (BC MoTI)
    .ca-on-mto-bus = 城际客车 B-12 12.20 m (MTO)
    .ca-on-mto-doble-lcv = Turnpike 双挂列车 LCV 40.00 m (MTO)
    .ca-on-mto-semirremolque-wb15 = 铰接列车 WB-15 16.80 m (MTO)
    .ca-on-mto-semirremolque-wb175 = 铰接列车 WB-17.5 19.50 m (MTO)
    .ca-on-mto-semirremolque-wb205 = 铰接列车 WB-20.5 22.30 m (MTO)
    .cn-jtg-d20-bus-articulado = 铰接客车 18.00 m (JTG D20)
    .cn-jtg-d20-camion = 载重汽车 12.00 m (JTG D20)
    .cn-jtg-d20-turismo = 小客车 6.00 m (JTG D20)
    .cz-metodika-automovil = 小客车 O1 4.74 m (Metodika 2015)
    .cz-metodika-bus-3-ejes = 三轴客车 BUS15 14.95 m (Metodika 2015)
    .cz-metodika-camion = 载重汽车 N2 10.10 m (Metodika 2015)
    .cz-metodika-semirremolque = 铰接列车 NS 16.50 m (Metodika 2015)
    .dg2018-b2 = 两轴客车 B2 13.20 m (DG-2018)
    .dg2018-b3-1 = 三轴客车 B3-1 14.00 m (DG-2018)
    .dg2018-b4-1 = 四轴客车 B4-1 15.00 m (DG-2018)
    .dg2018-ba-1 = 铰接客车 BA-1 18.30 m (DG-2018)
    .dg2018-c2r1 = 全挂汽车列车 C2R1 23.00 m (DG-2018)
    .dg2018-t2s1 = 铰接列车 T2S1 20.50 m (DG-2018)
    .dg2018-t3s2s1s2 = 双挂列车 T3S2S1S2 23.00 m (DG-2018)
    .dg2018-t3s2s2 = 双挂列车 T3S2S2 23.00 m (DG-2018)
    .dg2018-t3s3 = 铰接列车 T3S3 20.50 m (DG-2018)
    .dk-vr-automovil = 小客车 4.80 m (Vejregler)
    .dk-vr-bus-12 = 客车 12.00 m (Vejregler)
    .dk-vr-bus-13 = 三轴客车 13.70 m (Vejregler)
    .dk-vr-bus-15 = 三轴客车 15.00 m (Vejregler)
    .dk-vr-bus-biarticulado = 双铰接客车 25.00 m (Vejregler)
    .dk-vr-camion = 载重汽车 12.00 m (Vejregler)
    .dk-vr-camion-recolector = 垃圾收集车 9.62 m (Vejregler)
    .dk-vr-camion-remolque = 全挂汽车列车 18.75 m (Vejregler)
    .dk-vr-casa-rodante = 旅居车 7.50 m (Vejregler)
    .dk-vr-semirremolque = 铰接列车 16.50 m (Vejregler)
    .dk-vr-tractor-barredor = 清扫拖拉机牵引挂车 6.86 m (Vejregler)
    .dk-vr-transporte-especial = 特种运输铰接列车 22.00 m (Vejregler)
    .dk-vr-tren-modular = 模块化 B 型双挂列车 25.18 m (Vejregler)
    .es31ic-autobus-articulado = 铰接客车 18.75 m (3.1-IC)
    .es31ic-autobus-rigido = 三轴客车 15.00 m (3.1-IC)
    .es31ic-camion-ligero = 轻型载重汽车 10.55 m (3.1-IC)
    .es31ic-furgon = 厢式货车 6.35 m (3.1-IC)
    .es31ic-tren-de-carretera = 全挂汽车列车 18.75 m (3.1-IC)
    .es31ic-turismo = 小客车 4.80 m (3.1-IC)
    .es31ic-vehiculo-articulado = 铰接列车 16.50 m (3.1-IC)
    .et-era-bus = 客车 DV3 12.10 m (ERA)
    .et-era-camion = 载重汽车 DV2 11.00 m (ERA)
    .et-era-semirremolque = 铰接列车 DV4 15.00 m (ERA)
    .et-era-utilitario = 四驱多用途车 DV1 5.80 m (ERA)
    .fi-vayla-automovil = 小客车 5.00 m (Väylävirasto)
    .fi-vayla-bus = 客车 13.50 m (Väylävirasto)
    .fi-vayla-camion = 载重汽车 8.00 m (Väylävirasto)
    .fi-vayla-camion-remolque = 全挂汽车列车 30.60 m (Väylävirasto)
    .fi-vayla-semirremolque-remolque = 双挂列车 34.50 m (Väylävirasto)
    .fi-vayla-tren-modular = 模块化全挂汽车列车 25.25 m (Väylävirasto)
    .ficha-ambulancia-sprinter-419 = Mercedes-Benz Sprinter 419 CDI · 救护车 L3H2 (国际)
    .ficha-automovil-toyota-auris = Toyota Auris T2 · 15 英寸轮辋 (英国)
    .ficha-automovil-toyota-aygo-x = Toyota Aygo X 1.0 · 17 英寸轮辋 (英国)
    .ficha-automovil-toyota-corolla-hatch-2023 = Toyota Corolla Hatchback 2023 · 16 英寸轮辋 (英国)
    .ficha-automovil-toyota-corolla-touring-2023 = Toyota Corolla Touring Sports 2023 · 16 英寸轮辋 (英国)
    .ficha-automovil-toyota-gt86-2017 = Toyota GT86 2017 · 17 英寸轮辋 (欧洲)
    .ficha-automovil-toyota-prius-2021 = Toyota Prius 2021 · 15 英寸轮辋 (英国)
    .ficha-automovil-toyota-yaris-2022 = Toyota Yaris Hybrid 2022 · 16 英寸轮辋 (英国)
    .ficha-barredora-schmidt-swingo-200 = Schmidt Swingo 200+ · 2 个扫刷 (国际)
    .ficha-bicicleta = 自行车
    .ficha-bomberos-rosenbauer-l32a-xs = Rosenbauer L32A-XS · 32 m 云梯，MB Econic 2635 L 6×2/4 ENA 底盘 (国际)
    .ficha-bomberos-unimog-u5023-varus = Mercedes-Benz Unimog U 5023 · Schlingmann VARUS TLF-W (前后悬为估算值)
    .ficha-bus-alexander-dennis-enviro200-108 = Alexander Dennis Enviro200 · 10.8 m (英国)
    .ficha-bus-alexander-dennis-enviro200-89 = Alexander Dennis Enviro200 · 8.9 m (英国)
    .ficha-bus-alexander-dennis-enviro400-115 = Alexander Dennis Enviro400 · 双层 11.5 m (英国)
    .ficha-bus-alexander-dennis-enviro400ev = Alexander Dennis Enviro400EV · 双层 11.1 m (英国)
    .ficha-bus-alexander-dennis-enviro400ev-londres = Alexander Dennis Enviro400EV · 双层 10.5 m，伦敦 (英国)
    .ficha-bus-bluebus-12 = Bluebus 12 m (法国)
    .ficha-bus-eletra-basico-piso-alto = Eletra e-Bus Básico Piso Alto (巴西)
    .ficha-bus-eletra-basico-piso-baixo = Eletra e-Bus Básico Piso Baixo (巴西)
    .ficha-bus-eletra-escolar = Eletra e-Bus Escolar (巴西)
    .ficha-bus-fuso-aero-star-mp38fkfw = Mitsubishi Fuso Aero Star · 2PG-MP38FKFW，轴距 4.995 m (日本)
    .ficha-bus-fuso-aero-star-mp38fmfw = Mitsubishi Fuso Aero Star · 2PG-MP38FMFW，轴距 5.55 m (日本)
    .ficha-bus-fuso-rosa-lwb-standard = Fuso Rosa LWB Standard · 轴距 4.55 m (澳大利亚)
    .ficha-bus-fuso-rosa-swb-22 = Fuso Rosa SWB Deluxe · 22 座 (澳大利亚)
    .ficha-bus-heuliez-gx-337-elec = Heuliez GX 337 ELEC (法国)
    .ficha-bus-heuliez-gx-437-elec = Heuliez GX 437 ELEC (法国)
    .ficha-bus-irizar-ie-bus-12 = Irizar ie bus 12 m (国际)
    .ficha-bus-irizar-ie-tram-12 = Irizar ie tram 12 m (国际)
    .ficha-bus-irizar-ie-tram-18 = Irizar ie tram 18 m (国际)
    .ficha-bus-isuzu-erga-ev-lv828l1 = Isuzu Erga EV · ZAC-LV828L1 (日本)
    .ficha-bus-isuzu-erga-lv290n5 = Isuzu Erga · 2WG-LV290N5，轴距 5.3 m (日本)
    .ficha-bus-isuzu-erga-lv290q5 = Isuzu Erga · 2WG-LV290Q5，轴距 6.0 m (日本)
    .ficha-bus-isuzu-erga-mio-lr290j6 = Isuzu Erga Mio · 2WG-LR290J6 (日本)
    .ficha-bus-iveco-urbanway-12-gnc = IVECO Urbanway 12 m CNG (法国)
    .ficha-bus-iveco-urbanway-18-gnc = IVECO Urbanway 18 m CNG (法国)
    .ficha-bus-marcopolo-paradiso-1800dd = Marcopolo Paradiso G8 1800 DD · 双层客车 15 m 8×2 (国际)
    .ficha-bus-menarini-citymood-10 = Menarini Citymood 10 (意大利)
    .ficha-bus-menarini-citymood-12 = Menarini Citymood 12 (意大利)
    .ficha-bus-menarini-citymood-12e = Menarini Citymood 12e (意大利)
    .ficha-bus-menarini-citymood-18 = Menarini Citymood 18 (国际)
    .ficha-bus-mercedes-benz-citaro-k = Mercedes-Benz Citaro K (英国)
    .ficha-bus-mercedes-benz-ecitaro = Mercedes-Benz eCitaro (国际)
    .ficha-bus-mercedes-benz-ecitaro-g = Mercedes-Benz eCitaro G (国际)
    .ficha-bus-toyota-sora-yv828la = Toyota SORA · ZBC-YV828LA (日本)
    .ficha-bus-volvo-7900-electric-articulated-18 = Volvo 7900 Electric Articulated · 18.0 m (国际)
    .ficha-bus-volvo-access-euro-6 = Volvo Access Euro 6 (墨西哥)
    .ficha-bus-volvo-procity-euro-6 = Volvo Procity Euro 6 (墨西哥)
    .ficha-bus-wrightbus-new-routemaster = Wrightbus New Routemaster · 双层 11.2 m，伦敦 (英国)
    .ficha-bus-wrightbus-streetdeck-106 = Wrightbus StreetDeck Ultroliner · 双层 10.6 m，伦敦 (英国)
    .ficha-camabaja-tracto-fontaine-55t = Kenworth T880 6×4 + Fontaine Magnitude 55H 三轴低平板半挂车 (美国)
    .ficha-camion-hino-300-616-tolva-2525 = Hino 300 616 短厢自卸车 · 轴距 2.525 m (澳大利亚)
    .ficha-camion-hino-300-717-tolva = Hino 300 717 宽厢自卸车 · 轴距 3.43 m (澳大利亚)
    .ficha-camion-mixer-arocs-3236 = Mercedes-Benz Arocs 3236 B 8×4/4 · Liebherr HTM 905 混凝土搅拌运输车 (国际)
    .ficha-camion-recolector-econic-faun = Mercedes-Benz Econic 2630 L 6×2/4 ENA · FAUN Variopress 22 m³ 垃圾收集车 (德国)
    .ficha-cargador-cat-950gc = Caterpillar 950 GC · 铰接式轮式装载机 (国际)
    .ficha-dumper-cat-745 = Caterpillar 745 · 铰接式自卸车 6×6 (国际)
    .ficha-excavadora-cat-320 = Caterpillar 320 · 履带式液压挖掘机 (国际)
    .ficha-furgon-iveco-daily-42s-3520-2026 = IVECO Daily 42S Van 2026 · 轴距 3.52 m (澳大利亚)
    .ficha-furgon-iveco-daily-42s-4100-2026 = IVECO Daily 42S Van 2026 · 轴距 4.10 m (澳大利亚)
    .ficha-grua-tadano-gr-500exl = Tadano GR-500EXL · 吊臂全缩 (国际)
    .ficha-horquilla-linde-h25d = Linde H25 D · 1202 系列 (国际)
    .ficha-manipulador-manitou-mt-625-h = Manitou MT 625 H · 伸缩臂叉装机 (国际)
    .ficha-minero-cat-777-05 = Cat 777 (05) · Dual Slope 车斗 (澳大利亚)
    .ficha-minero-cat-798-ac = Cat 798 AC · 标准型，带挡板 (印度尼西亚)
    .ficha-minero-epiroc-st14 = Epiroc Scooptram ST14 · 地下铲运机 LHD (国际)
    .ficha-minicargador-bobcat-s650 = Bobcat S650 · 滑移装载机 (国际)
    .ficha-moto-honda-crf250l = Honda CRF250L · JBK-MD38 (日本)
    .ficha-moto-honda-pcx160 = Honda PCX160 · 8BK-KF47 (日本)
    .ficha-moto-yamaha-mt03 = Yamaha New MT-03 (智利)
    .ficha-motoniveladora-cat-140 = Caterpillar 140 · 平地机 (国际)
    .ficha-pickup-ford-f150-xl-2024 = Ford F-150 XL Regular Cab 2024 · 6.5 英尺货箱 (美国)
    .ficha-pickup-toyota-hilux-hl3 = Toyota Hilux HL3 4×4 双排座 · 15 英寸轮辋 (英国)
    .ficha-portuario-kalmar-drg450 = Kalmar DRG450-60S5 · 正面吊，载 ISO 40' 集装箱 (国际)
    .ficha-retroexcavadora-case-580n-s2 = CASE 580N Series 2 · 4×4 (拉丁美洲)
    .ficha-retroexcavadora-deere-310sl = John Deere 310SL · MFWD (国际)
    .ficha-rodillo-dynapac-cc1400-vi = Dynapac CC1400 VI · 双钢轮压路机 (国际)
    .ficha-sedan-toyota-camry-2002 = Toyota Camry 2.4 VVT-i · 2002 款 (英国)
    .ficha-suv-toyota-chr-2024 = Toyota C-HR 1.8 Hybrid 2024 · 17 英寸轮辋 (英国)
    .ficha-suv-toyota-highlander-2021 = Toyota Highlander Hybrid 2021 · 20 英寸轮辋 (英国)
    .ficha-suv-toyota-land-cruiser-48v-2026 = Toyota Land Cruiser 48V Invincible 2026 (英国)
    .ficha-suv-toyota-rav4-hybrid = Toyota RAV4 Hybrid · 17 英寸轮辋 (英国)
    .ficha-tracto-hino-ss-2848 = Hino 700 SS 2848 6×4 · 轴距 3.988 m (澳大利亚)
    .ficha-triciclo-honda-gyro-canopy = Honda Gyro Canopy · 2BH-TA03 (日本)
    .gh-rdg-automovil = 小客车 S-5 4.70 m (RDG)
    .gh-rdg-bus-12 = 客车 L-12 12.10 m (RDG)
    .gh-rdg-camion-12 = 载重汽车 L-12 12.10 m (RDG)
    .gh-rdg-camion-9 = 载重汽车 L-9 9.10 m (RDG)
    .gh-rdg-furgon = 厢式货车 M-6 6.00 m (RDG)
    .gh-rdg-semirremolque-17 = 铰接列车 T-17 16.50 m (RDG)
    .gh-rdg-semirremolque-21 = 铰接列车 T-21 21.00 m (RDG)
    .hk-tpdm-automovil = 小客车 4.57 m (TPDM)
    .hk-tpdm-automovil-grande = 大尺寸小客车 5.49 m (TPDM)
    .hk-tpdm-bomberos = 登高平台消防车 11.80 m (TPDM)
    .hk-tpdm-bus-12 = 双层客车 12.00 m (TPDM)
    .hk-tpdm-bus-fleetline = 双层客车 10.01 m (TPDM)
    .hk-tpdm-bus-ligero = 小型客车 6.99 m (TPDM)
    .hk-tpdm-bus-metro = 双层客车 11.45 m (TPDM)
    .hk-tpdm-bus-turismo-austin = 旅游客车 9.15 m (TPDM)
    .hk-tpdm-bus-turismo-bedford = 旅游客车 9.09 m (TPDM)
    .hk-tpdm-camion-reparto = 配送货车 7.63 m (TPDM)
    .hk-tpdm-contenedor = 集装箱铰接列车 16.00 m (TPDM)
    .hn-soptravi-automovil = 小客车 Ap 5.80 m (SOPTRAVI)
    .hn-soptravi-bus = 客车 B 9.10 m (SOPTRAVI)
    .hn-soptravi-semirremolque-t2-s2 = 铰接列车 T2-S2 16.00 m (SOPTRAVI)
    .hn-soptravi-semirremolque-t3-s2 = 铰接列车 T3-S2 17.90 m (SOPTRAVI)
    .hr-hc-camion-remolque = 全挂汽车列车 18.75 m (HC)
    .hr-hc-camion-remolque-ejes-centrales = 中置轴挂车列车 18.75 m (HC)
    .hr-hc-semirremolque = 铰接列车 16.50 m (HC)
    .id-pdgj-automovil = 小客车 4.19 m (PDGJ)
    .id-pdgj-bomberos-2-ejes = 消防车 7.73 m (PDGJ)
    .id-pdgj-bomberos-3-ejes = 消防车 9.93 m (PDGJ)
    .id-pdgj-bus-12 = 客车 12.10 m (PDGJ)
    .id-pdgj-bus-7 = 客车 7.26 m (PDGJ)
    .id-pdgj-bus-8 = 客车 7.68 m (PDGJ)
    .id-pdgj-bus-urbano-12 = 城市客车 11.95 m (PDGJ)
    .id-pdgj-bus-urbano-7 = 城市客车 7.30 m (PDGJ)
    .id-pdgj-camion-12 = 两轴载重汽车 11.95 m (PDGJ)
    .id-pdgj-camion-3-ejes = 三轴载重汽车 11.95 m (PDGJ)
    .id-pdgj-camion-8 = 两轴载重汽车 7.60 m (PDGJ)
    .id-pdgj-camion-9 = 两轴载重汽车 8.85 m (PDGJ)
    .id-pdgj-minibus-5 = 小型客车 5.38 m (PDGJ)
    .id-pdgj-minibus-6 = 小型客车 6.17 m (PDGJ)
    .id-pdgj-semirremolque-4-ejes = 四轴铰接列车 16.20 m (PDGJ)
    .id-pdgj-semirremolque-6-ejes = 六轴铰接列车 16.40 m (PDGJ)
    .ie-dngeo-automovil = 小客车 4.22 m (DN-GEO-03060)
    .ie-dngeo-bus = 客车 12.00 m (DN-GEO-03060)
    .ie-dngeo-bus-articulado = 铰接客车 17.87 m (DN-GEO-03060)
    .ie-dngeo-camion = 载重汽车 11.00 m (DN-GEO-03060)
    .ie-dngeo-camion-remolque = 全挂汽车列车 18.75 m (DN-GEO-03060)
    .ie-dngeo-semirremolque = 铰接列车 16.48 m (DN-GEO-03060)
    .il-hanchayot-automovil = 小客车 P 5.00 m (Hanchayot)
    .il-hanchayot-bus = 城市客车 BUS 12.00 m (Hanchayot)
    .il-hanchayot-bus-articulado = 铰接客车 A-BUS 17.95 m (Hanchayot)
    .il-hanchayot-bus-articulado-largo = 铰接客车 BRT 18.75 m (Hanchayot)
    .il-hanchayot-camion = 载重汽车 SU 9.00 m (Hanchayot)
    .il-hanchayot-camion-remolque = 全挂汽车列车 WB-15 18.75 m (Hanchayot)
    .il-hanchayot-semirremolque-wb12 = 铰接列车 WB-12 14.10 m (Hanchayot)
    .il-hanchayot-semirremolque-wb15 = 铰接列车 WB-15 17.60 m (Hanchayot)
    .il-hanchayot-vehiculo-servicio = 服务车 SV 9.50 m (Hanchayot)
    .is-vhr-automovil = 小客车 4.80 m (Veghönnunarreglur)
    .is-vhr-bus-3-ejes = 三轴客车 15.00 m (Veghönnunarreglur)
    .is-vhr-bus-articulado = 铰接客车 18.00 m (Veghönnunarreglur)
    .is-vhr-camion = 载重汽车 12.00 m (Veghönnunarreglur)
    .is-vhr-camion-pequeno = 小型载重汽车 8.00 m (Veghönnunarreglur)
    .is-vhr-camion-remolque-22 = 全挂汽车列车 22.00 m (Veghönnunarreglur)
    .is-vhr-camion-remolque-25 = 全挂汽车列车 25.25 m (Veghönnunarreglur)
    .is-vhr-semirremolque-16 = 铰接列车 16.50 m (Veghönnunarreglur)
    .is-vhr-semirremolque-18 = 铰接列车 18.75 m (Veghönnunarreglur)
    .jp-kozorei-camion = 载重汽车 12.00 m (Kozorei)
    .jp-kozorei-semirremolque = 铰接列车 16.50 m (Kozorei)
    .jp-kozorei-turismo = 小客车 4.70 m (Kozorei)
    .jp-kozorei-vehiculo-pequeno = 小型车 6.00 m (Kozorei)
    .ke-rdm-bus = 客车 DV2 12.30 m (RDM 1.3)
    .ke-rdm-bus-articulado = 铰接客车 DV3 18.30 m (RDM 1.3)
    .ke-rdm-camion = 载重汽车 DV4 11.00 m (RDM 1.3)
    .ke-rdm-camion-remolque = 全挂汽车列车 DV7 22.00 m (RDM 1.3)
    .ke-rdm-interlink = interlink 双挂列车 DV8 22.00 m (RDM 1.3)
    .ke-rdm-semirremolque-15 = 铰接列车 DV5 15.00 m (RDM 1.3)
    .ke-rdm-semirremolque-18 = 铰接列车 DV6 18.50 m (RDM 1.3)
    .ke-rdm-semirremolque-22 = 铰接列车 DV9 22.00 m (RDM 1.3)
    .ke-rdm-utilitario = 四驱多用途车 DV1 5.80 m (RDM 1.3)
    .kr-gujo-camion = 三轴载重汽车 13.00 m (Gujo Gyuchik)
    .kr-gujo-semirremolque = 四轴铰接列车 16.70 m (Gujo Gyuchik)
    .kr-gujo-turismo = 小客车 4.70 m (Gujo Gyuchik)
    .kr-gujo-vehiculo-pequeno = 小型车 6.00 m (Gujo Gyuchik)
    .la-rdm-bus-3-ejes = 三轴客车 B12 12.20 m (RDM Laos)
    .la-rdm-camion = 载重汽车或客车 SU 9.10 m (RDM Laos)
    .la-rdm-semirremolque-wb12 = 铰接列车 WB12 15.20 m (RDM Laos)
    .la-rdm-semirremolque-wb15 = 铰接列车 WB15 16.70 m (RDM Laos)
    .lr-mpw-bus = 客车 12.20 m (MPW)
    .lr-mpw-camion = 载重汽车 11.00 m (MPW)
    .lt-r3601-automovil = 小客车 4.70 m (R 36-01)
    .lt-r3601-bus-2-pisos = 双层客车 12.00 m (R 36-01)
    .lt-r3601-bus-articulado = 铰接客车 17.40 m (R 36-01)
    .lt-r3601-bus-turismo = 旅游客车 12.00 m (R 36-01)
    .lt-r3601-bus-urbano = 城市客车 11.48 m (R 36-01)
    .lt-r3601-camion-3-ejes = 三轴载重汽车 9.50 m (R 36-01)
    .lt-r3601-camion-remolque = 全挂汽车列车 18.00 m (R 36-01)
    .lt-r3601-furgon = 厢式货车 6.00 m (R 36-01)
    .lt-r3601-recolector-2-ejes = 两轴垃圾收集车 7.64 m (R 36-01)
    .lt-r3601-recolector-3-ejes = 三轴垃圾收集车 9.45 m (R 36-01)
    .lt-r3601-semirremolque = 铰接列车 15.39 m (R 36-01)
    .lv-lvc-automovil = 小客车 4.88 m (LVC)
    .lv-lvc-bus-12 = 两轴客车 12.00 m (LVC)
    .lv-lvc-bus-13 = 三轴客车 13.70 m (LVC)
    .lv-lvc-bus-15 = 三轴客车 14.95 m (LVC)
    .lv-lvc-bus-articulado = 铰接客车 18.00 m (LVC)
    .lv-lvc-camion-2-ejes = 两轴载重汽车 9.22 m (LVC)
    .lv-lvc-camion-3-ejes = 三轴载重汽车 9.70 m (LVC)
    .lv-lvc-camion-recolector = 垃圾收集车 9.90 m (LVC)
    .lv-lvc-camion-remolque = 全挂汽车列车 18.75 m (LVC)
    .lv-lvc-furgon = 厢式货车 6.84 m (LVC)
    .lv-lvc-semirremolque = 铰接列车 16.50 m (LVC)
    .mercedes-benz-o500u = Mercedes-Benz O 500 U
    .mw-lvrm-automovil = 小客车 DV1 5.00 m (LVRM)
    .mw-lvrm-bus = 客车 DV4 12.30 m (LVRM)
    .mw-lvrm-camion = 载重汽车 DV3 9.10 m (LVRM)
    .mx-sct-c = 三轴载重汽车 C 12.50 m (SCT)
    .mx-sct-de-1890 = 铰接列车 DE-1890 20.88 m (SCT)
    .mx-sct-de-1980 = 铰接列车 DE-1980 22.41 m (SCT)
    .mx-sct-de-2545 = 双挂列车 DE-2545 27.40 m (SCT)
    .mx-sct-de-2970 = 双挂列车 DE-2970 31.66 m (SCT)
    .mz-ane-bus = 客车 DV3 12.10 m (ANE)
    .mz-ane-camion = 载重汽车 DV2 11.00 m (ANE)
    .mz-ane-semirremolque = 铰接列车 DV4 15.00 m (ANE)
    .mz-ane-utilitario = 四驱多用途车 DV1 5.80 m (ANE)
    .ng-fmw-automovil = 小客车 4.80 m (FMW)
    .ng-fmw-bus = 客车 12.30 m (FMW)
    .ng-fmw-camion = 载重汽车 9.10 m (FMW)
    .ng-fmw-semirremolque = 铰接列车 WB-15 17.00 m (FMW)
    .nl-crow-ambulancia = 救护车 6.27 m (CROW)
    .nl-crow-automovil = 小客车 4.88 m (CROW)
    .nl-crow-automovil-bote = 小客车牵引船艇挂车 12.88 m (CROW)
    .nl-crow-automovil-caballos = 小客车牵引运马挂车 8.38 m (CROW)
    .nl-crow-automovil-remolque = 小客车牵引厢式挂车 10.88 m (CROW)
    .nl-crow-bomberos = 消防车 12.00 m (CROW)
    .nl-crow-bus-2-ejes = 两轴客车 12.02 m (CROW)
    .nl-crow-bus-3-ejes = 三轴客车 15.00 m (CROW)
    .nl-crow-bus-articulado = 铰接客车 18.75 m (CROW)
    .nl-crow-camion = 载重汽车 12.00 m (CROW)
    .nl-crow-camion-remolque = 全挂汽车列车 19.25 m (CROW)
    .nl-crow-camion-rescate = 清障车 12.00 m (CROW)
    .nl-crow-casa-rodante = 旅居车 10.00 m (CROW)
    .nl-crow-cosechadora = 联合收割机 12.00 m (CROW)
    .nl-crow-scooter-movilidad = 电动代步车 1.32 m (CROW)
    .nl-crow-semirremolque = 铰接列车 16.50 m (CROW)
    .nl-crow-tractor-agricola = 拖拉机牵引挂车 18.00 m (CROW)
    .no-n100-automovil = 小客车 4.80 m (N100)
    .no-n100-bus-3-ejes = 三轴客车 15.00 m (N100)
    .no-n100-camion = 载重汽车 12.00 m (N100)
    .no-n100-camion-pequeno = 小型载重汽车 8.00 m (N100)
    .no-n100-camion-remolque = 全挂汽车列车 22.00 m (N100)
    .no-n100-tren-modular = 模块化 B 型双挂列车 25.25 m (N100)
    .nz-rts18-bus-turismo = 旅游客车 12.60 m (RTS 18)
    .nz-rts18-camion-grande = 大型载重汽车 11.50 m (RTS 18)
    .nz-rts18-camion-mediano = 中型载重汽车 8.00 m (RTS 18)
    .nz-rts18-semirremolque = 铰接列车 17.90 m (RTS 18)
    .pl-wrd31-automovil = 小客车 5.10 m (WR-D-31-1)
    .pl-wrd31-bus-2-ejes = 两轴客车 13.50 m (WR-D-31-1)
    .pl-wrd31-bus-3-ejes = 三轴客车 15.00 m (WR-D-31-1)
    .pl-wrd31-bus-articulado = 铰接客车 18.75 m (WR-D-31-1)
    .pl-wrd31-camion = 载重汽车 12.00 m (WR-D-31-1)
    .pl-wrd31-camion-municipal = 垃圾收集车 9.90 m (WR-D-31-1)
    .pl-wrd31-camion-remolque = 全挂汽车列车 18.75 m (WR-D-31-1)
    .pl-wrd31-semirremolque = 铰接列车 16.50 m (WR-D-31-1)
    .pl-wrd31-tractor-agricola = 拖拉机牵引两辆挂车 22.00 m (WR-D-31-1)
    .redevu-auto-468 = 小客车 4.68 m (REDEVU)
    .redevu-auto-579 = 小客车 5.79 m (REDEVU)
    .redevu-bus-articulado-clase-c = C 类铰接客车 18.29 m (REDEVU)
    .redevu-bus-clase-a = A 类客车 10.91 m (REDEVU)
    .redevu-bus-clase-b = B 类客车 13.72 m，后轴为双联轴 (REDEVU)
    .redevu-bus-interurbano = 城际客车 12.20 m (REDEVU)
    .redevu-camion-2-ejes = 两轴载重汽车 9.15 m (REDEVU)
    .redevu-tracto-semirremolque = 铰接列车 16.70 m (REDEVU)
    .se-vgu-automovil = 小客车 4.90 m (VGU)
    .se-vgu-automovil-casa-rodante = 小客车牵引旅居挂车 13.30 m (VGU)
    .se-vgu-bomberos-escala = 云梯消防车 14.30 m (VGU)
    .se-vgu-bus-3-ejes = 三轴客车 15.00 m (VGU)
    .se-vgu-bus-3-ejes-direccional = 后轴转向三轴客车 15.00 m (VGU)
    .se-vgu-bus-articulado = 铰接客车 18.00 m (VGU)
    .se-vgu-bus-largo = 长型客车 13.00 m (VGU)
    .se-vgu-bus-urbano = 城市客车 12.00 m (VGU)
    .se-vgu-cama-baja = 低平板铰接列车 19.00 m (VGU)
    .se-vgu-camion-cisterna = 罐车或垃圾收集车 9.40 m (VGU)
    .se-vgu-camion-forestal = 木材运输全挂汽车列车 24.00 m (VGU)
    .se-vgu-camion-pesado = 重型载重汽车 12.00 m (VGU)
    .se-vgu-minibus = 小型客车 7.00 m (VGU)
    .se-vgu-quitanieves = 除雪车 10.95 m (VGU)
    .se-vgu-semirremolque = 铰接列车 16.00 m (VGU)
    .se-vgu-tractor-agricola = 拖拉机牵引挂车 13.30 m (VGU)
    .se-vgu-tren-modular-25 = 模块化全挂汽车列车 25.25 m (VGU)
    .se-vgu-tren-modular-34 = 模块化 AB 双挂列车 34.50 m (VGU)
    .sk-ssc-automovil = 小客车 M1 4.57 m (SSC)
    .sk-ssc-bus = 客车 M3 11.79 m (SSC)
    .sk-ssc-bus-articulado = 铰接客车 M3 18.75 m (SSC)
    .sk-ssc-camion-2-ejes = 载重汽车 N2 8.68 m (SSC)
    .sk-ssc-camion-3-ejes = 载重汽车 N3 9.80 m (SSC)
    .sk-ssc-camion-remolque = 全挂汽车列车 N3 18.75 m (SSC)
    .sk-ssc-furgon = 厢式货车 N1 5.51 m (SSC)
    .sk-ssc-semirremolque = 铰接列车 16.50 m (SSC)
    .sl-slra-bus = 客车 12.10 m (SLRA)
    .sl-slra-camion = 载重汽车 11.00 m (SLRA)
    .sl-slra-semirremolque = 铰接列车 15.20 m (SLRA)
    .ss-mrb-bus = 客车 DV3 12.10 m (MRB)
    .ss-mrb-camion = 载重汽车 DV2 11.00 m (MRB)
    .ss-mrb-semirremolque = 铰接列车 DV4 15.20 m (MRB)
    .ss-mrb-utilitario = 四驱多用途车 DV1 5.80 m (MRB)
    .tw-motc-automovil = 小客车 5.50 m (MOTC)
    .tw-motc-bus = 客车 12.20 m (MOTC)
    .tw-motc-camion = 载重汽车 9.00 m (MOTC)
    .tw-motc-doble-semirremolque-wb18 = 双挂列车 WB18 20.00 m (MOTC)
    .tw-motc-semirremolque-wb12 = 铰接列车 WB12 15.00 m (MOTC)
    .tw-motc-semirremolque-wb15 = 铰接列车 WB15 16.50 m (MOTC)
    .tz-rgdm-automovil = 小客车 4.80 m (RGDM)
    .tz-rgdm-bus = 客车 12.30 m (RGDM)
    .tz-rgdm-camion = 载重汽车 9.10 m (RGDM)
    .tz-rgdm-camion-remolque = 全挂汽车列车 19.20 m (RGDM)
    .tz-rgdm-semirremolque = 铰接列车 WB-15 17.40 m (RGDM)
    .ua-hbn-automovil = 小客车 5.79 m (HBN V.2.3-555)
    .ua-hbn-bus-2-ejes = 两轴客车 13.00 m (HBN V.2.3-555)
    .ua-hbn-bus-3-ejes = 三轴客车 14.50 m (HBN V.2.3-555)
    .ua-hbn-camion = 载重汽车 9.15 m (HBN V.2.3-555)
    .ua-hbn-camion-remolque-22 = 全挂汽车列车 22.00 m (HBN V.2.3-555)
    .ua-hbn-camion-remolque-25 = 全挂汽车列车 25.25 m (HBN V.2.3-555)
    .ug-urdm-automovil = 小客车 4.80 m (URDM)
    .ug-urdm-bus = 客车 DV-3 12.10 m (URDM)
    .ug-urdm-camion = 载重汽车 DV-2 9.10 m (URDM)
    .ug-urdm-semirremolque-17 = 铰接列车 DV-4 16.70 m (URDM)
    .ug-urdm-semirremolque-21 = 铰接列车 DV-5 21.00 m (URDM)
    .ug-urdm-utilitario = 四驱多用途车 DV-1 5.80 m (URDM)
    .us-ca-hdm-bus-12 = 客车 12.19 m (HDM)
    .us-ca-hdm-bus-14 = 客车或旅居车 13.72 m (HDM)
    .us-ca-hdm-bus-articulado = 铰接客车 18.29 m (HDM)
    .us-ca-hdm-semirremolque-legal = 铰接列车 CA Legal 19.81 m (HDM)
    .us-ca-hdm-semirremolque-staa = 铰接列车 STAA 21.95 m (HDM)
    .yutong-e12 = Yutong E12 (ZK6128BEVG)
    .yutong-e9 = Yutong E9 (ZK6890BEVG)
    .za-redbook-automovil = 小客车 4.80 m (Red Book 2000)
    .za-redbook-bus = 客车 12.30 m (Red Book 2000)
    .za-redbook-camion = 载重汽车 9.10 m (Red Book 2000)
    .za-redbook-camion-remolque = 全挂汽车列车 19.20 m (Red Book 2000)
    .za-redbook-semirremolque = 铰接列车 WB-15 17.00 m (Red Book 2000)
    .zm-rda-automovil = 小客车 DV1 5.00 m (RDA)
    .zm-rda-bus = 客车 DV4 12.30 m (RDA)
    .zm-rda-camion-11 = 载重汽车 DV3 11.00 m (RDA)
    .zm-rda-camion-9 = 载重汽车 SU 9.10 m (RDA)
    .zm-rda-utilitario = 四驱多用途车 DV2 5.80 m (RDA)

## 车辆文件的市场，按其西班牙语名称的小写形式，去掉重音，用连字符
## （“Reino Unido”为 reino-unido）

market =
    .alemania = 德国
    .australia = 澳大利亚
    .austria = 奥地利
    .brasil = 巴西
    .chile = 智利
    .ee-uu = 美国
    .estados-unidos = 美国
    .europa = 欧洲
    .francia = 法国
    .indonesia = 印度尼西亚
    .internacional = 国际
    .internacional-catalogo-en-espanol = 国际 (西班牙语目录)
    .italia = 意大利
    .japon = 日本
    .latinoamerica = 拉丁美洲
    .mexico = 墨西哥
    .norteamerica = 北美
    .reino-unido = 英国

## 车辆库中的车辆视图

preview =
    .title-side = 标注尺寸的侧视图
    .title-plan = 标注尺寸的平面图
    .title-3d = 三维视图
    .side-length = 总长：{ $value } m
    .plan-length = 总长 { $value } m
    .plan-width = 总宽 { $value } m
    .hitch-to-axle = 铰接点至车轴：{ $value } m

## 车辆库中的后轮转向：反相转向和转向轴组

rear-steering =
    .steering = 转向方式
    .front-only = 仅前轮
    .counter-phase = 前后轮反相转向
    .bogie-angle = 转向轴组转角 · 单元 { $unit }（°；+ 向左）
    .choose-mode = 请选择有效的转向方式。
    .bogie-degrees = 请输入转向轴组的转角（度）。
    .bad-setting = 转向设置“{ $token }”无效。
    .no-such-unit = 该车辆没有单元 { $unit }。
    .no-bogie = 单元 { $unit } 没有可转向的轴组。
    .bogie-error = 单元 { $unit } 的转向轴组：{ $error }。

## STLN STEERING 以及数值对话框共用的文本。每个 $what 是句子的主语：
## “转弯半径”“最高车速”。

steering =
    .title = 转向
    .prompt = 完成“转向”对话框：
    .radius = 转弯半径（m）：
    .not-saved = 未保存：{ $error }
    .the-radius = 转弯半径
    .the-speed = 车速
    .the-lock-to-lock = 转向盘全程转动时间
    .not-a-number = { $what }必须是数字。
    .not-positive = { $what }必须大于零。
    .below-minimum = 转弯半径（{ $radius } m）小于最小值（{ $minimum } m）。
    .superelevation-not-a-number = 超高必须是数字（或留空）。
    .superelevation-range = 超高（{ $value } %）必须在 { $low } 与 { $high } % 之间。
    .friction-not-a-number = 横向力系数 f 必须是数字（或留空）。
    .friction-range = 横向力系数 f（{ $value }）必须在 { $low } 与 { $high } 之间。
    .no-curve = 超高（{ $superelevation } %）与横向力系数 f（{ $friction }）之和不大于零。

## STLN SIMULATE

simulate =
    .title = 模拟
    .submit = 模拟
    .prompt = 完成“模拟”对话框：
    .not-simulated = 未模拟：{ $error }
    .speed = 车速（km/h）：
    .lock-to-lock = 转向盘全程转动时间（s）：
    .lock-to-lock-basis = 来源：
    .lock-to-lock-standard = 标准：{ $seconds } s
    .lock-to-lock-vehicle = 车辆：{ $seconds } s
    .lock-to-lock-other = 其他
    .superelevation = 超高（%）：
    .side-friction = 横向力系数 f：
    .table-friction = { $friction }（{ $standard }，{ $speed } km/h）
    .table-friction-from = { $friction }（{ $standard }，自 { $speed } km/h 起）
    .miss-tolerance = 到达容差（m）：
    .miss-tolerance-not-a-number = 到达容差必须是数字。
    .miss-tolerance-range = 到达容差（{ $value } m）必须在 { $low } 与 { $high } m 之间。

## STLN PROFILE：对话框及其绘制的图表

profile =
    .title = 速度曲线
    .prompt = 完成“速度曲线”对话框：
    .graph-point = 指定图表插入点：
    .pick-an-entity = 选择 Steerline 轨迹中的一个实体。
    .reverse = 含倒车的轨迹没有速度曲线。
    .not-drawn = 未绘制：{ $error }
    .max-speed = 最高车速（km/h）：
    .start-speed = 起始车速（km/h）：
    .acceleration = 加速度（m/s²）：
    .deceleration = 减速度（m/s²）：
    .marks-every = 标记间距（m）：
    .the-max-speed = 最高车速
    .the-start-speed = 起始车速
    .the-acceleration = 加速度
    .the-deceleration = 减速度
    .the-marks-spacing = 标记间距
    .negative-start = 起始车速不能为负。
    .start-above-max = 起始车速（{ $start } km/h）不能超过最高车速（{ $max } km/h）。
    .marks-minimum = 标记间距不能小于 1 m。
    .settings-out-of-range = 其设置超出对话框的范围
    .marks-too-close = 其标记间距小于 1 m
    .point-not-a-number = 其图表插入点不是数字
    .axis-distance = 距离（m）
    .axis-speed = 车速（km/h）
    .graph-title = 速度曲线 – { $vehicle }
    .table-max = Vmax：{ $value } km/h
    .table-min = Vmin：{ $value } km/h
    .table-acceleration = 加速度：{ $value } m/s²
    .table-deceleration = 减速度：{ $value } m/s²
    .table-superelevation = 超高：{ $value } %
    .table-friction = 横向力系数 f：{ $value }
    .table-friction-from-table = 横向力系数 f：取自 { $standard } 表

## STLN CLEARANCE

clearance =
    .title = 碰撞与安全距离
    .prompt = 完成“碰撞与安全距离”对话框：
    .curbs = 路缘石（车轮）
    .obstacles = 墙体和障碍物（车身）
    .pick = 在图形中选择
    .curb-gap = 与路缘石的安全距离（m）：
    .obstacle-gap = 与障碍物的安全距离（m）：
    .outline = 绘制安全距离线
    .pick-curb = 选择路缘石：
    .pick-obstacle = 选择障碍物：
    .nothing-chosen = 选择路缘石或障碍物。
    .no-lines = 所选图层上没有线。
    .gap-range = 安全距离必须在 0 到 10 m 之间。
    .unread = 所选图层上有 { $count } 个对象无法比较。
    .picked-unread = 该对象无法比较。
    .layer-missing = 图层 { $layer } 上没有可见的线。
    .xref-not-loaded = 外部参照未加载：{ $name }。

## 绘制、重做和选择轨迹。$path 是轨迹的 id。

edit =
    .no-paths = 图形中没有 Steerline 轨迹。
    .no-such-path = 图形中没有轨迹 { $path }。
    .not-steerline = 所选对象不是 Steerline 轨迹。
    .pasted-copy = 该实体是轨迹 { $path } 的粘贴副本。
    .template-not-simulated = 模板不进行模拟。
    .reverse-not-simulated = 倒车不进行模拟。
    .missing-height = 有一个单元没有高度：不绘制三维车辆。
    .no-trailer = 该车辆没有挂车。
    .not-uncoupled = 该轨迹未脱挂。
    .invalid-vehicle = 车辆“{ $vehicle }”无效（{ $reason }）。
    .invalid-vehicle-of-path = 轨迹 { $path } 的车辆“{ $vehicle }”无效（{ $reason }）。
    .segment-too-long-in-path = 轨迹 { $path }：到点 { $point } 的轨迹段长 { $travel } m，最大为 2 km。
    .segment-would-be-too-long = 到点 { $point } 的轨迹段将长 { $travel } m，最大为 2 km。
    .not-all-added = OCS 接受了 { $count } 个实体中的 { $added } 个；未绘制任何内容。
    .added-entities-left = OCS 未删除其添加的实体中的 { $left } 个。
    .appid-not-registered = 无法注册 STEERLINE 应用程序。
    .path-not-saved = 无法保存轨迹 { $path }（{ $error }）；未绘制任何内容。
    .old-entities-left = OCS 未删除轨迹 { $path } 原有 { $count } 个实体中的 { $refused } 个。
    .entities-left = OCS 未删除轨迹 { $path } 的 { $count } 个实体中的 { $refused } 个。
    .record-not-removed = 未删除轨迹 { $path } 的记录（{ $error }）。
    .settings-not-saved = 无法保存设置（{ $error }）。
    .style-not-applied = 未应用样式：{ $problem }。
    .style-not-saved = 无法保存样式（{ $error }）。
    .not-redrawn = 未重绘轨迹“{ $path }”：{ $reason }
    .path-changed = 轨迹 { $path } 已在图形中更改。
    .path-unreadable = 无法读取轨迹 { $path }（{ $error }）。
    .path-unreadable-because = 无法读取轨迹“{ $path }”：{ $reason }
    .pick-path-to-edit = 选择要编辑的轨迹：
    .pick-point-to-move = 选择要移动的点：
    .new-start-position = 指定起点的新位置：
    .new-point-position = 指定点 { $point } 的新位置：
    .point-behind = 该点在车辆后方。
    .point-too-close = 该点离车辆太近。
    .point-no-longer-reached = 已无法到达该点。
    .point-inside-circle = 该点在转弯圆内。
    .point-ahead-of-rear-axle = 该点在后轴前方。
    .point-inside-rear-circle = 该点在后轴的转弯圆内。
    .point-unreachable = 无法到达该点。
    .no-segment-left = 点在该位置时，不剩任何轨迹段。
    .no-segment-with-vehicle = 使用 { $vehicle } 时，轨迹 { $path } 没有轨迹段。
    .pick-path-to-redo-with = 选择要用 { $vehicle }（{ $id }）重做的轨迹：
    .pick-path-to-uncouple = 选择要脱挂的轨迹：
    .pick-uncoupling-point = 选择脱挂点：
    .pick-path-to-couple = 选择要挂接的轨迹：
    .pick-path-to-delete = 选择要删除的轨迹：
    .single-segment = 轨迹 { $path } 只有一个轨迹段。
    .sheet-point = 指定参数表插入点：

## STLN DRIVE：驾驶。方括号中为当前模式和半径。

drive =
    .no-paths = 图形中没有轨迹。
    .pick-path-to-continue = 选择要继续的轨迹：
    .pick-path-to-branch = 选择要从其终点继续的轨迹：
    .pick-path-to-copy = 选择要复制的轨迹：
    .start-point = 指定起点（按 Enter 结束）：
    .start-direction = 指定起始方向（按 Enter 结束）：
    .next-free = 指定下一点 [自由模式，{ $radius }]（按 Enter 结束）：
    .next-arc = 指定下一点 [圆弧模式，{ $arc }]（按 Enter 结束）：
    .next-straight = 指定下一点 [直行模式]（按 Enter 结束）：
    .next-reverse-free = 指定倒车时后轴的下一点 [自由模式，{ $radius }]（按 Enter 结束）：
    .next-reverse-arc = 指定倒车时后轴的下一点 [圆弧模式，{ $arc }]（按 Enter 结束）：
    .next-reverse-straight = 指定倒车时后轴的下一点 [直行模式]（按 Enter 结束）：
    .radius = 半径 { $value } m
    .min-radius = 最小半径 { $value } m
    .rear-radius = 后轴半径 { $value } m
    .min-rear-radius = 后轴最小半径 { $value } m
    .arc-of = { $degrees }° 圆弧，半径 { $value } m
    .rear-arc-of = { $degrees }° 圆弧，后轴半径 { $value } m
    .radius-last-arc = 半径 { $value } m；上一段圆弧：{ $degrees }°
    .rear-radius-last-arc = 后轴半径 { $value } m；上一段圆弧：{ $degrees }°
    .point-behind = 点在车辆后方。
    .point-too-close = 点离车辆太近。
    .point-inside-circle = 点在转弯圆内。
    .cannot-drive-there = 无法驶向该点。
    .point-ahead-of-rear-axle = 点在后轴前方。
    .point-too-close-to-rear-axle = 点离后轴太近。
    .point-inside-rear-circle = 点在后轴的转弯圆内。
    .cannot-reverse-there = 无法倒车至该点。
    .too-close-to-start = 点离起点太近。

## STLN FOLLOW：沿已绘制的线行驶。

follow =
    .pick-line = 选择车辆沿其行驶的线：
    .not-a-line = 选择直线、圆弧、多段线、样条曲线或路线。
    .cannot-follow = 车辆无法沿该线行驶。
    .too-long = 该线长 { $length } km，最大为 { $max } km。

## 行驶的轨迹及其模拟

geometry =
    .segment-too-long = 轨迹段将长 { $travel } m，最大为 2 km。
    .no-curve = 超高与横向力系数 f 之和必须大于 0。
    .invalid-settings = 车速和转向盘全程转动时间必须大于 0。
    .clicks-do-not-match = 无法模拟该轨迹：其单击点与绘制的轨迹不符。
    .not-simulated = 无法模拟该轨迹。

## STLN SHEET：绘制的表格，“标签：值”。来源为车辆数据中的来源，不翻译。
## 中文界面下，此表用英语绘制。

stamp =
    .name = 名称：{ $value }
    .source = 来源：{ $value }
    .width = 总宽：{ $value } m
    .height = 高度：{ $value }
    .height-of-unit = 单元 { $unit } 高度：{ $value }
    .track = 轮距：{ $value } m
    .steering-angle = 转向角：{ $value }°
    .rear-only = 转向方式：仅后轴
    .skid-steer = 转向方式：滑移转向
    .articulated = 转向方式：中央铰接
    .front-steer-articulated = 转向方式：前轮转向加铰接
    .articulation = 最大铰接角：{ $value }°
    .counter-phase = 转向方式：反相
    .front-only = 转向方式：仅前轮
    .bogie = 单元 { $unit } 转向轴组：{ $value }°
    .min-radius = 最小半径：{ $value } m
    .speed = 车速：{ $value } km/h
    .lock-to-lock = 转向盘全程转动时间：{ $value } s
    .superelevation = 超高：{ $value } %
    .friction = 横向力系数 f：{ $value }
    .friction-table = 横向力系数 f：取自 { $standard } 表

## 标准转弯和街角转弯：绘制的标注，以及已保存的转弯为何无效

template =
    .outer-wheel = R 外轮
    .outer-body = R 车身外缘
    .inner = R 内侧
    .radius-label = { $name } { $value } m
    .turn-of = { $angle }° 转弯
    .front-axle = R 前轴 { $value } m
    .inner-rear-wheel = R 后内轮 { $value } m
    .entry = 驶入 { $value } m
    .exit = 驶出 { $value } m
    .bad-angle = 其模板的角度（{ $angle }°）不在 { $low } 与 180° 之间
    .bad-radius = 其模板的半径不是正数
    .bad-length = 其模板的驶入或驶出长度不是数字或小于 0 m

## STLN TEMPLATE 和 STLN CORNER：对话框

template-dialog =
    .template-title = 转弯模板
    .corner-title = 街角转弯
    .template-prompt = 完成“转弯模板”对话框：
    .corner-prompt = 完成“街角转弯”对话框：
    .start-point = 指定起点：
    .start-direction = 指定起始方向：
    .not-drawn = 未绘制：{ $error }
    .angle = 角度（°）：
    .turn-angle = 转弯角度（°）：
    .side = 转弯方向：
    .left = 左
    .right = 右
    .radius = 半径（m）：
    .entry = 驶入距离（m）：
    .exit = 驶出距离（m）：
    .labels = 标注：
    .yes = 是
    .no = 否
    .the-entry = 驶入距离
    .the-exit = 驶出距离
    .angle-not-listed = 角度（{ $angle }°）必须是以下之一：{ $angles }。
    .angle-listed = 角度必须是以下之一：{ $angles }。
    .angle-not-whole = 角度（{ $angle }°）必须是整数度。
    .angle-range = 角度（{ $angle }°）必须在 { $low }° 与 180° 之间。
    .angle-not-a-number = 角度必须是 { $low }° 与 180° 之间的数。
    .bad-side = 转弯方向必须是左或右。
    .radius-not-a-number = 半径必须是数字。
    .bad-labels = 标注必须是“是”或“否”。
    .leg-too-short = { $what }（{ $value } m）不能小于 { $min } m。
    .too-long = 半径为 { $radius } m 时，有一段轨迹长 { $travel } m，最大为 2 km。
    .corner-too-long = 在该半径（{ $radius } m）和这些距离下，有一段轨迹长 { $travel } m，最大为 2 km。

## 轨迹样式：其组成部分，以及某一项为何无效（接在“未应用样式：”之后
## 的短语）

style =
    .path = 轨迹（前轴）
    .body = 车身（扫掠范围）
    .front-wheels = 前轮
    .rear-wheels = 后轮
    .silhouettes = 轮廓
    .simulation = 模拟
    .clearance = 安全距离线
    .bad-color = “{ $name }”的颜色必须是 1 到 255 的索引或随层
    .bad-weight = “{ $name }”的线宽不是 OCS 的线宽之一
    .unnamed-linetype = “{ $name }”的线型没有名称
    .unknown-hatch = 图案“{ $pattern }”不是 Steerline 已知的图案（{ $known }）
    .transparency-range = 填充透明度必须在 0 到 { $max } % 之间
    .spacing-range = 图案填充间距必须在 { $low } 到 { $high } m 之间
    .every-range = 按距离绘制的轮廓间隔必须为 { $low } 到 { $high } m，0 表示不绘制
    .default-not-saved = 无法在 { $path } 中保存默认样式。
    .no-default = 没有已保存的默认样式（{ $path }）。
    .default-unreadable = 无法读取 { $path } 中的默认样式：{ $why }。

## 设置对话框中的样式部分。“随层”和线宽的写法与 OCS 相同。

style-dialog =
    .not-applied = 未应用：{ $error }
    .component = { $name }：
    .color = 颜色：
    .linetype = 线型：
    .lineweight = 线宽：
    .by-layer = 随层
    .continuous = Continuous
    .body-fill = 扫掠范围填充：
    .fill = 填充：
    .no-fill = 无
    .solid = 实心
    .hatch = 图案填充 { $pattern }
    .transparency = 透明度（%）：
    .hatch-spacing = 图案填充间距（m）：
    .silhouettes-every = 轮廓间隔（m）：
    .save-default = 保存为默认值
    .load-default = 使用默认值
    .pick-linetype = 从列表中为“{ $name }”选择线型。
    .pick-lineweight = 从列表中为“{ $name }”选择线宽。
    .pick-fill = 从列表中选择填充。
    .the-transparency = 透明度
    .the-hatch-spacing = 图案填充间距
    .the-silhouettes-spacing = 轮廓间隔
    .no-user-folder = 找不到用户文件夹。

## 图形中保存的轨迹，以及某条轨迹为何无法打开（接在“……已损坏：”之后
## 的短语）

store =
    .unknown-format = 图形中保存的轨迹格式未知。
    .newer = 该轨迹由更新版本的 Steerline 保存（格式 { $version }；本版本最多读取 { $known }）。
    .no-version = 图形中保存的轨迹未注明其版本。
    .damaged = 图形中保存的轨迹已损坏：{ $why }。
    .path-damaged = 图形中保存的轨迹 { $path } 已损坏：{ $problem }。
    .other-path = 图形记录“{ $record }”保存的是轨迹“{ $path }”；不使用该记录。
    .bad-scale = 图形比例（每单位的米数）不是正数
    .bad-start = 起点或其方向不是数字
    .steering-count = 它有 { $points } 个点，却有 { $modes } 个驾驶模式
    .node-count = 它有 { $points } 个点，却有 { $marks } 个单击标记
    .initial-units = 车辆有 { $units } 个单元，它却有 { $poses } 个单元初始姿态，或其中有一个不是数字
    .trail-count = 它有 { $points } 个点，却有 { $trails } 条拖动路径
    .trail-not-dragged = 点 { $point } 有拖动路径，但不是拖动的单击
    .bad-trail = 点 { $point } 的拖动路径长度超过 2 km，或其中有一个点不是数字
    .open-last-click = 最后一个点没有完成单击
    .bad-point = 点 { $point } 不是数字
    .bad-free-steering = 点 { $point } 的自由驾驶中，半径、车速、时间或横向力系数 f 不是正数，或者横向力系数 f 或超高超出“转向”对话框的范围
    .bad-arc-radius = 点 { $point } 的圆弧半径不是正数
    .bad-simulation = 其模拟设置中，车速、时间或横向力系数 f 不是正数，横向力系数 f 或超高超出“模拟”对话框的范围，或者超高与横向力系数 f 之和不大于零
    .bad-miss-tolerance = 其模拟的到达容差不在 { $low } 与 { $high } m 之间
    .rear-steering-format = 后轮转向需要格式 11 或更高版本
    .format-12 = 仅后轴转向、滑移转向或中央铰接转向，以及中间车轮（轮距 0），需要格式 12 或更高版本
    .format-13 = 自由模式下不带拖动的单击，以及跟随光标的拖动，需要格式 13 或更高版本
    .format-14 = 带车架铰接的前轮转向需要格式 14 或更高版本
    .format-15 = 由矩形组成的单元车身平面需要格式 15 或更高版本
    .format-20 = 脱挂点需要格式 20 或更高版本
    .format-22 = 伸缩牵引杆的货物，以及由铰接角控制的后轴转向，需要格式 22 或更高版本
    .format-23 = 沿线行驶的单击需要格式 23 或更高版本
    .bad-uncoupling = 在点 { $point } 脱挂，但最后一次单击是第 { $last } 次
    .uncoupled-rigid = 对没有挂车的车辆脱挂
    .bad-profile = 其速度曲线无效：{ $why }

## STLN CUSTOM：“创建车辆”对话框

# .suggested-name：建议的名称，即基础车辆的名称加上标记。
# .own-vehicle-of 和 .copy-*：写入自定义车辆文件的内容，即其来源。中文界面下用英语书写，因为参数表会绘制来源。
# .copy-*：id 放在半角直引号中，"id"：Steerline 读回它以找到原始车辆。
custom =
    .title = 创建车辆
    .save = 保存
    .prompt = 完成“创建车辆”对话框：
    .name = 车辆名称：
    .suggested-name = { $base } (自定义)
    .suggested-name-numbered = { $base } (自定义 { $n })
    .measures-metres = 尺寸（米）
    .measures-metres-degrees = 尺寸（米和度）
    .unit-metres = 单元 { $unit }（米）
    .unit-metres-degrees = 单元 { $unit }（米和度）
    .angles = 角度（度）
    .length = 总长（m）：
    .width = 车身宽度（m）：
    .height = 总高（m，未知时填 0）：
    .front-overhang = 前悬（保险杠至车轴）（m）：
    .front-of-hitch = 铰接点前方的长度（m；若从其后方开始则为负）：
    .wheelbase = 轴距（m）：
    .front-to-rear-axle = 车头至后轴（m）：
    .rear-overhang = 后悬（车轴至保险杠）（m）：
    .corner-chamfer = 车角圆角 / 倒角（m）：
    .front-axle-position = 前轴，距前端（m）：
    .front-track = 前轮距（m）：
    .front-tyre = 前轮胎宽度（m）：
    .rear-track = 后轮距（m）：
    .rear-tyre = 后轮胎宽度（m）：
    .counter-phase-front-lock = 反相转向时前轮最大转角（°）：
    .counter-phase-rear-lock = 反相转向时后轮最大转角（°）：
    .bogie-lock = 可转向轴组最大转角（°）：
    .articulation-joint = 车架铰接点，位于前轴后方（m）：
    .frame-articulation = 车架铰接最大角（°）：
    .articulation-ratio = 后轴转角与铰接角之比：
    .reach-hitch = 牵引杆铰接点，位于承载架后方（m）：
    .hitch = 铰接点，位于后轴后方（m）：
    .towed = 铰接点至车轴（m）：
    .between-bunks = 两个承载架的间距（m）：
    .max-steer = 最大转向角（°）
    .two-wheel-front-lock = 两轮转向模式下前轮最大转角（°）
    .max-rear-steer = 后轮最大转向角（°）
    .skid-steer-angle = 滑移转向的等效运动学转角（°）
    .articulated-steer-angle = 中央铰接转向时前轴的运动学转角（°）
    .front-wheel-steer = 前轮相对其车架的最大转角（°）
    .max-articulation = 最大铰接角（°）
    .field-label = { $label }：
    .unit-label = 单元 { $unit }：{ $label }
    .unit-prefix = 单元 { $unit }：
    .reserved-id = 不能使用 id“{ $id }”：Windows 将该名称保留给设备。
    .invalid-id = 不能使用 id“{ $id }”：只能使用英文字母、数字、“-”或“_”，不含空格。
    .taken-id = 已存在 id 为“{ $id }”的车辆（在车辆库或自定义车辆中）。
    .name-missing = 请输入车辆名称。
    .not-text = “{ $key }”必须是文本。
    .measure-not-a-number = 尺寸“{ $measure }”不是数字。
    .measures-do-not-fit = 尺寸不相符：{ $reason }
    .no-folder = 找不到自定义车辆文件夹。
    .not-saved = 未保存车辆：{ $error }。
    .own-vehicle-of = 基于 { $base } 的自定义车辆
    .copy-unchanged = "{ $id }" 的副本，尺寸未更改
    .copy-changed = "{ $id }" 的副本，尺寸已由用户更改
    .copy-unchanged-of = "{ $id }"（源自 "{ $origin }"）的副本，尺寸未更改
    .copy-changed-of = "{ $id }"（源自 "{ $origin }"）的副本，尺寸已由用户更改
    .height-rule = 取自基础车辆“{ $base }”：沿用其高度，在“创建车辆”中未作更改，尽管该单元的长度或宽度已更改。

## 引擎对无效车辆、其后轮转向以及车辆文件的提示。每个 $field 传入时已
## 命名：在文件中带其键名，如“后悬 (rear_overhang)”；在“创建车辆”对话框
## 中只有标签。数字传入时已写好。

engine =
    .unit-in-file = 单元 { $unit }：
    .not-a-number = 不是数字
    .infinity = 无穷大
    .minus-infinity = 负无穷大
    .missing = 缺失
    .is = 当前为 { $value }
    .no-units = 该车辆没有单元
    .max-steer = { $field }：{ $value } 超出范围 (0°, 80°)
    .max-articulation = { $field }：必须为有限值且不为负（当前为 { $value }）
    .rear-steering = { $field }：{ $error }
    .not-finite = { $field } 必须为有限值（当前为 { $value }）
    .not-positive = { $field } 必须为正（当前为 { $value }）
    .negative = { $field } 必须为有限值且不为负（当前为 { $value }）
    .height = { $field } 必须是正数（当前为 { $value }）
    .height-source = 高度需要来源及其位置（{ $document } 和 { $locator }）
    .height-rule = 参考高度需要其推导依据（{ $rule }）
    .missing-steer-axle = 必须填写 { $field }
    .steer-axle-at-front = { $position_field }（{ $position }）必须等于 { $front_field }（{ $front }）
    .wheelbase = { $field } 必须为正（当前为 { $value }）
    .joint = { $field }：{ $joint_field } 必须位于两轴之间，在前轴后方大于 0 m 且小于 { $wheelbase } m 处（当前为 { $value }）
    .steer-axle-on-towed = { $field } 只允许用于单元 1 或货物的挂车
    .guided-axle = { $field } 必须位于货物承载架处或其前方，且在后轴前方不少于 { $least } m
    .towed-front = { $front_field }（{ $front }）必须为 { $axle_field } − { $towed_field }（{ $from_hitch }）
    .towed-from-hitch = 被牵引单元的 { $field } 为必填项且必须为正（{ $given }）
    .hitch = 该单元牵引单元 { $next } 时，{ $field } 为必填项且必须为有限值（{ $given }）
    .length = { $sum } = { $total } 与 { $length_field } = { $length } 不符
    .body = { $field }：{ $error }
    .body-part = 矩形 { $part } 必须位于总长范围内，起点在终点之前，宽度为正（它从 { $from } 到 { $to } m，宽 { $width } m）
    .body-gap = 没有矩形覆盖单元前端后方 { $at } m 处
    .body-width = 最宽的矩形宽 { $widest } m，必须与 { $width_field }（{ $width } m）一致
    .body-chamfer = 有尖角：{ $chamfer } 必须为 0
    .body-wheels = 在 { $axle } 处宽 { $width } m，比其车轮（{ $wheels } m）窄
    .rear-only-needs-rigid = 仅后轴转向需要单一车身的非铰接车辆
    .skid-steer-needs-rigid = 滑移转向需要单一车身的非铰接车辆
    .articulation-needs-one-body = 中央铰接转向需要绘制为单一车身的车辆
    .counter-phase-needs-rigid = 反相转向需要单一车身的非铰接车辆
    .front-lock-range = { $field } 必须在 0° 与 80° 之间（不含两端）
    .rear-lock-range = { $field } 必须在 0° 与 90° 之间（不含两端）
    .lock-ratio = 转角之间的比值超出范围
    .articulation-range = { $field } 必须在 0° 与 { $limit } 之间（不含两端）
    .manual-needs-towed-unit = 手动转向轴组需要被牵引单元
    .max-angle-range = { $field } 必须在 0° 与 90° 之间（不含两端）
    .angle-over-limit = 角度 { $angle } 超过 ±{ $limit } 的限值
    .articulation-steer-needs-towed-unit = 由铰接角控制的后轴转向需要被牵引单元
    .articulation-steer-range = { $field } 必须大于 0 且不超过 2
    .reach-needs-trailer = 伸缩牵引杆的货物必须位于牵引单元与其挂车之间
    .reach-range = { $field } 必须大于 0，且到所引导车轴的牵引杆长度不小于 { $reach } m
    .reach-bunk = 货物的 { $hitch } 必须为 0；其挂车没有 { $axle } 时，挂车的 { $towed } 也必须为 0
    .reach-trailer-steering = 货物的挂车不允许使用
    .no-counter-phase = 该单元没有反相后轮转向。
    .no-manual = 该单元没有手动后轴转向。
    .at-line = 第 { $line } 行：{ $what }
    .prefixed = { $subject }：{ $detail }
    .missing-field = 缺少字段“{ $field }”
    .duplicate-key = 字段“{ $field }”重复
    .not-a-number-value = 某个值的类型不符：必须是数字
    .wrong-type = 某个值的类型不符
    .unknown-value = 无法识别值“{ $value }”
    .malformed = 该文件不是有效的 TOML
    .folder-unreadable = 无法读取该文件夹（{ $why }）
    .file-unreadable = 无法读取该文件（{ $why }）
    .io-not-found = 不存在
    .io-permission-denied = 权限被拒绝
    .io-already-exists = 已存在同名文件
    .io-not-a-directory = 路径的一部分是文件，不是文件夹
    .io-is-a-directory = 这是文件夹，不是文件
    .io-storage-full = 磁盘已满
    .io-read-only = 磁盘为只读
    .io-not-utf8 = 不是 UTF-8 文本
    .io-code = 系统错误 { $code }
    .io-other = 系统错误
    .reserved-id = id“{ $id }”：Windows 将该名称保留给设备
    .invalid-id = id“{ $id }”：只能使用英文字母、数字、“-”或“_”
    .file-exists = 文件 { $path } 已存在
    .folder-not-created = 无法创建文件夹 { $path }：{ $why }
    .file-not-written = 无法写入 { $path }：{ $why }

## 消息中提到的车辆字段

field =
    .height-metres = 总高
    .height-document = 高度来源
    .height-locator = 高度来源位置
    .height-derived = 高度推导依据
    .length-sum = 前悬 + 轴距 + 后悬
    .wheelbase = 轴距
    .steer-axle-position = 前轴位置
    .rear-axle-position = 后轴位置
    .steer-axle-tyre = 前轴轮胎
    .rear-axle-tyre = 后轴轮胎
    .steer-axle-track = 前轴轮距
    .rear-axle-track = 后轴轮距
    .tyre-width = 轮胎宽度
    .track = 轮距
    .position = 位置
    .hitch = 后轴后方的铰接点
    .towed = 铰接点至车轴的距离
    .front-overhang = 前悬
    .rear-overhang = 后悬
    .corner-chamfer = 车角倒角
    .max-articulation = 最大铰接角
    .max-steer = 最大转向角
    .rear-steering = 后轮转向
    .front-lock = 反相转向时前轮最大转角
    .rear-lock = 反相转向时后轮最大转角
    .max-angle = 可转向轴组最大转角
    .joint = 车架铰接点
    .articulation-ratio = 转角与铰接角之比
    .reach-hitch = 牵引杆的铰接点
    .steer-axle = 前轴
    .rear-axle = 后轴
    .length = 总长
    .width = 车身宽度
    .body = 车身平面
