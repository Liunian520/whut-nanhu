# 渲染迭代记录

## 2026-12-17：鸟瞰省去空的动态阴影通道

- 引擎：Macroquad 0.4.16。原实现即使没有人物、车辆或玩家模型，也每帧切往 1024 × 1024 的动态阴影缓冲并清屏。鸟瞰现在不提交这个通道，主着色器也不读取上一帧的动态阴影纹理；静态建筑阴影、玩家附近原有地面暗化、地面视角的动态阴影均保留。
- Windows：用 \`--preview\` 在独立目录运行新旧版本。九张截图中八张逐像素相同，包含两张鸟瞰和切回地面的步行图；地图有 28 个像素不同，同一二进制重复截取地图也不完全一致。
- Web：WASM Release 构建通过；本地 Edge 加载页面并测试 B 键，未出现浏览器控制台错误。7 项 Rust 测试、浏览器控制逻辑测试及 Clippy 均通过。
- 已验证的是鸟瞰每帧少一个离屏通道。尚未测量 GPU 帧时间，不据此声称帧率提升。

## 下一轮

1. 建立固定相机路径和帧时间基线：博学广场步行、南门驾车、全校鸟瞰；分别记录 Windows / Web 的帧时间中位数与 P95，剔除启动和截图读回。
2. 再决定画质选项：若浏览器高 DPI 受填充率限制，先测动态分辨率或阴影档位；若受提交限制，统计各视角可见网格与批次，再调整 32 米分块，避免无数据重做 LOD。
3. 体验与细节：在地图、鸟瞰切回地面及窄路驾车三段验证焦点、镜头碰撞与导航提示；场景先补一条从入口到博学广场的代表性步行路线，按 SURVEY.md 区分已核实与示意细节。

参考：[Macroquad 0.4.16 相机 API](https://docs.rs/macroquad/0.4.16/macroquad/camera/fn.set_camera.html)、[WebGL 性能实践](https://developer.mozilla.org/en-US/docs/Web/API/WebGL_API/WebGL_best_practices)。

## 2026-12-17：固定视角帧时间基线

独立 Cargo 功能 `frame-benchmark`：博学广场步行视角、卓越门驾车视角、全校鸟瞰。保留原地形、NPC 画面、导航和 HUD，固定机位与动画时刻，不读取玩家输入；每个场景预热 90 帧，再测 360 帧。实测帧缓冲 1280×720、DPI 1.00；原生配置保持 MSAA 4×，Web 沿用原 WebGL 配置。本轮每种配置采一次，不是移动路线、加载时间或多机器测试。

| 设置 | 步行，P50/P95（ms） | 驾车，P50/P95（ms） | 鸟瞰，P50/P95（ms） |
| --- | ---: | ---: | ---: |
| Windows 默认 VSync（请求 swap interval 1） | 5.556 / 5.804 | 5.552 / 5.868 | 5.555 / 5.916 |
| Windows 请求关闭 VSync（`--uncapped`） | 2.714 / 3.033 | 1.775 / 2.312 | 1.515 / 1.988 |
| Edge 前台 WebGL（浏览器控制帧节奏） | 6 / 6 | 6 / 6 | 6 / 6 |

`frame_ms` 从本帧处理前到下一帧恢复，包含队列、交换及等待；`prep_ms` 是应用侧、进入 `next_frame` 前的 CPU 经过时间（含其中的驱动调用）；`light_ms` 是其内部的 `Light::render` 区段（包括角色生成、阴影和可见场景提交），不是 GPU 耗时。未使用 GPU 时间戳，不能把解除限帧测得的时间当作实际显示 FPS，或从默认 VSync 的相近结果推断渲染成本相同。Web JS bundle 用 `Date.now()`，输出以约 1 ms 粒度取整；三个 6/6 不代表真实帧时间完全相同。Windows 解限帧时，步行的应用准备 P50 为 2.665 ms（驾车 1.716、鸟瞰 1.459），其中渲染区段为 2.215 ms（驾车 0.883、鸟瞰 0.672）。优先把步行区段细拆为角色网格生成、阴影、静态物件提交，再用一段真实的行走路线测抖动；现有数据不足以证明调低阴影画质有收益。

### 复测

- Windows：`cargo build --locked --release --features frame-benchmark --target-dir target/benchmark`。从空目录运行新建的 `target/benchmark/release/nanhu.exe` 绝对路径，等待自动结束，读取当前目录的 `nanhu-frame-benchmark.txt`。另开空目录可传 `--uncapped` 复测，系统和驱动仍可能覆盖这个请求。
- Web：`cargo build --locked --release --features frame-benchmark --target wasm32-unknown-unknown --target-dir target/bench-web`。把 `web` 的 HTML、JS 复制到独立临时目录，仅在该目录放入基准版 `nanhu.wasm`。用本地 HTTP 服务打开，页面保持前台、1280×720、缩放 100%，查浏览器控制台的三条 `NANHU_BENCH`。不要覆盖正式 Web 的 WASM。
- 检查依据：[Macroquad 计时源码](https://docs.rs/crate/macroquad/0.4.16/source/src/time.rs)、[浏览器绘制调度说明](https://developer.mozilla.org/en-US/docs/Web/API/Window/requestAnimationFrame)。

- 验证：8 项 Rust 测试（含统计计算）、Clippy、JS 输入测试、Windows 正常构建与 9 张预览截图、WASM 正常构建通过。没有更新正式 Web 二进制或发布包。独立 Web 基准首帧出现一次 `glBindTexture called with an already deleted texture ID`，时间在预热区内；之后三个场景都完成采样。普通 Web 页启动并按 B、M 时未见同类日志；该报错的具体来源尚未确认。
