# 地图校正与场景验证

模型使用近似米制坐标，原点靠近南湖图书馆。X 沿地图向右，Z 沿校园主轴向卓越门，Y 表示高度。场景根据校园地图、南湖 56889 全景与后期俯视影像建模，未逐栋测绘。楼顶和树冠在斜拍中存在位移，优先对照入口、道路交点与地面边线。不同年份的建筑和施工区可能不同。

## 从哪里改

| 对象 | 主要位置 | 核对内容 |
| --- | --- | --- |
| 车道和过街线 | `src/campus/roads.rs` | 宽度、坡面、主轴路缘和减速带 |
| 人行道和绿带 | `src/campus/verges.rs` | 开口、横坡、树位与高度采样 |
| 草地和园路 | `src/campus/landscape.rs` | 草坡边界、路面贴合、树干避让 |
| 广场花池 | `src/campus/beds.rs` | 边石、台阶及地下入口净空 |
| 博学、宿舍、图书馆、体育区 | `src/boxue`、`src/residence`、`src/library`、`src/sports` | 建筑外形、门位、平台和导航点 |
| 走路与碰撞 | `src/traversal.rs` | 角色落脚与车辆支撑 |
| 机位与导出 | `src/survey.rs` | 保持前后对比使用相同机位 |

## 查看改动

在带图形界面的 Windows 环境从项目根目录运行。目标目录中的同名截图会被刷新。

```powershell
cargo run --locked --release -- --survey target/landscape --landscape
python tools/landscape.py target/landscape
```

用浏览器打开生成的 `校正报告/绿植与步道.html`。可平移或缩放地图、切换道路和树冠图层、查看 17 个实机机位及下载坐标表。校正页默认只显示模型，可自行选择有权使用的匹配底图或相应全景面文件，图像在本机处理。

初版按各侧路缘统计有 165 段路侧步道，累计约 7.60 公里，单独建模的主轴直道另计。普通路缘高约 15.2 厘米，主轴路缘约 14.5 厘米。这些都是模型参数。对地面高差的修正要同时检查侧视画面、步行越过路缘、快速骑行受阻和从平坡顺利通过。

需要核对特定建筑时，可将第一条命令的最后两项换为 `target/north --north`、`target/doors --doors`、`target/library --library` 或 `target/sports --sports`。
