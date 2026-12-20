# 南湖漫游

[![构建与测试](https://github.com/Liunian520/whut-nanhu/actions/workflows/check.yml/badge.svg)](https://github.com/Liunian520/whut-nanhu/actions/workflows/check.yml)
[![MIT](https://img.shields.io/badge/license-MIT-166858)](LICENSE)

用 Rust 和 Macroquad 编写的第三人称校园探索游戏。以武汉理工大学南湖校区为原型，可以步行穿过博学广场，骑车绕过中央草坪，在图书馆、梅岭、宿舍区和体育场之间自由探索。

**[下载最新版本](https://github.com/Liunian520/whut-nanhu/releases/latest) · [反馈故障或校正地图](https://github.com/Liunian520/whut-nanhu/issues/new/choose) · [参与开发](CONTRIBUTING.md)**

![博学广场的游戏画面](docs/preview.png)

## 开始漫游

- **Windows x64**　下载发布页中的 Windows 压缩包，解压后打开 `nanhu.exe`。点击画面开始。
- **网页版**　解压 Web 压缩包，在解压目录运行 `python -m http.server 8367 --bind 127.0.0.1`，使用支持 WebGL 和 WebAssembly 的桌面浏览器访问 [本机游戏](http://127.0.0.1:8367/)。直接打开 HTML 文件无法正常加载。
- **第一次游玩**　按 M 查看地图，点选地标后沿路线前进。按 T 开始七处地标计时挑战。游戏还有攀爬、游泳、角色互动和追捕机制，含虚构冲突与受伤效果。

| 操作 | 按键 |
| --- | --- |
| 移动、加速、跳跃 | WASD、左 Shift、空格 |
| 蹲下、趴下 | J、N |
| 转动视角、镜头远近 | 移动鼠标、滚轮 |
| 自动跟随、切换鼠标模式 | Y、V |
| 召唤自行车、滑板车、汽车 | F、X、C，按同一个键下车，按其他载具键换车，空格刹车 |
| 地图、校园生活目录、计时挑战、返回起点 | M、L、T、R |
| 帮送导航、两处驿站、东门美食街 | 自由漫游时按回车、6 或 7、8 |
| 取件、交件、取餐、集章 | 靠近柜台或收件人按 G，骑行时可自动下车 |
| 图书馆、互动、将军桥、梅岭 | I、G、U、O |
| 观察动物、鸟瞰、隐藏界面 | K、B、H |
| 攻击、切换武器、追捕中侧闪 | 鼠标左键、Tab、A 或 D 配合空格 |
| 暂停、继续 | Esc、点击画面或按 Enter |

## 游玩提示

- **校园帮送**　自由漫游时按回车跟随青绿色箭头，也可以按 6 到菜鸟驿站或按 7 到多多驿站。进门到柜台按 G 取件，转身出站。菜鸟的包裹送到智园 12 舍，多多的包裹送到越园 5 舍。在门前找到挥手的同学，靠近后按 G 交件。可以一次带两件。回车可暂停或恢复帮送导航，包裹留在背包里。
- **东门集章**　按 8 到美食街，进店到柜台按 G。集章卡按街道两侧从西向东排列，当前店铺有青色圆环。24 家店各收集一次即可集齐。
- **进度**　看地图、切换载具和按 R 回起点都会保留包裹和印章。切换计时模式、结算重开或退出游戏会重置本轮进度。
- **计时挑战**　按 T 从博学广场出发，跟随地面金色箭头完成七处打卡。打卡顺序不限，用 M 可以改选目标。换车时继续计时，地图和暂停期间停表。最佳成绩在本次运行期间保留。
- **避开追捕**　右上角箭头指向追捕者。按住 Shift 奔跑，单按空格跳跃，A 或 D 配合空格侧闪。按提示拉开距离并保持 4 秒，或在距离追捕者超过 6 米的遮挡物后按 J 蹲下或 N 趴下，连续藏好 6 秒。重新暴露会清空藏身进度。
- **恢复生命**　脱离追捕后，步行到食堂窗口按 G 取餐，最多恢复 35 点生命。各食堂共用 20 秒的恢复间隔。

## 一起校正校园

如果你熟悉某段路，欢迎在[反馈入口](https://github.com/Liunian520/whut-nanhu/issues/new/choose)选择「校正校园场景」。写明从哪个门出发、朝向哪里、哪一处需要调整，附一张地图标注就很有帮助。

| 漫游地图 | 中央草坪与步道 |
| --- | --- |
| ![地图界面](docs/map.png) | ![草坪俯视](docs/lawn-plan.png) |

场景由代码生成，建筑位置、树位和高差根据不同时期的参考图估算。详见[地图坐标与实机校正方法](docs/SURVEY.md)。本项目为非官方作品，与学校无隶属关系。游戏角色、情节和管理机制均为虚构。

## 从源码运行

安装 [Rust 稳定版](https://rustup.rs/)。Windows 需要 MSVC 链接器和 Windows SDK，可通过 Visual Studio Build Tools 安装「使用 C++ 的桌面开发」。

```sh
git clone https://github.com/Liunian520/whut-nanhu.git
cd whut-nanhu
cargo run --locked --release
```

### 编译网页版

下面的命令适用于 PowerShell。

```powershell
rustup target add wasm32-unknown-unknown
cargo build --locked --release --target wasm32-unknown-unknown
Copy-Item target/wasm32-unknown-unknown/release/nanhu.wasm web/nanhu.wasm -Force
python -m http.server 8367 --bind 127.0.0.1 --directory web
```

## 贡献与许可

请 Fork 后在自己的分支修改，向本仓库的 `main` 提交 Pull Request。维护者会检查功能、测试和素材来源。详见[贡献指南](CONTRIBUTING.md)和[待处理反馈](https://github.com/Liunian520/whut-nanhu/issues)。

原创代码采用 [MIT 许可证](LICENSE)。中文字体子集和网页运行库各自保留原许可，详见[素材说明](web/CREDITS.txt)和[字体许可](assets/OFL.txt)。公开版使用程序绘制的湖桥图案和文字标牌，未附带校歌录音、校徽、题字或全景原片。请从干净的检出目录构建公开版本，避免带入本地专用素材。
