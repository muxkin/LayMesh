# Rust + RaTeX 架构

LayMesh 使用同一套 Rust 代码完成 `.lay` 解析、LCSS 样式、资源解析、布局和绘图。原生 CLI、Python/Jupyter 及浏览器 WASM 共享这些实现；无需 Node.js、npm 或动态 JavaScript 引擎。

| 组件 | 职责 |
| --- | --- |
| [laymesh-core](../crates/laymesh-core/src/lib.rs) | 受限 DSL、物理单位、布局、绘图、字体和 RaTeX 公式 |
| [laymesh-render](../crates/laymesh-render/src/lib.rs) | 带版本的 DisplayList；纯 Rust `vello_cpu` 统一位图与 `krilla` 矢量 PDF；直接 DrawingML PPTX；SVG 文件适配 |
| [laymesh-language](../crates/laymesh-language/src/lib.rs) | 不执行用户代码的补全、诊断、悬停、签名与导入解析 |
| [laymesh-cli](../crates/laymesh-cli/src/main.rs) | validate、render、inspect、LSP 标准输入输出服务 |
| [laymesh-wasm](../crates/laymesh-wasm/src/lib.rs) | 浏览器 Worker 的编译、场景、动画采样与语言服务绑定 |

字体库只嵌入公式所需 KaTeX 字体，正文从系统或用户文件读取；浏览器必须由用户授权载入。无法提供字符时警告并绘制方框，继续完成输出。

Python 平台 wheel 只携带一个 Rust 原生程序，保留桥接 API、Notebook magic 和独立保存源码功能。网页使用预先锁版本的静态 ESM 编辑模块，Python 脚本生成文档、资源清单和站点，Cargo 与 wasm-bindgen 编译 WASM。

VS Code 扩展使用宿主提供的基础接口启动原生 `laymesh lsp --stdio`，不携带 npm 依赖树。其客户端负责协议与编辑器接口转换，扩展离线内置纯 Rust `vello_cpu` WASM 渲染器（无需 CanvasKit 或外部 C++ 动态库），优先使用 Worker OffscreenCanvas，不支持 Worker 绘制时退回主线程 WASM；原生编译器通过协议 3 发送毫米坐标的绘制指令、独立字体与图片资源、inspection 和 generation，预览使用 Canvas。正文字体由原生服务选择并作为资源传递，扩展无需联网。

渲染从 `Scene → DisplayList v1 → 输出后端` 进行。字形 ID、整形后位置、原始字符区间与公式源文本由 Rust 共用；图片保留编码资源。SVG 只在导入适配器和导出序列化器中使用；位图、PDF、PPTX 和新预览均不生成或解析内部 SVG。显式协议 1/2 兼容调用及 WASM `svg()` 保留，新预览不会自动退回 SVG。

原生与浏览器光栅渲染统一由纯 Rust `vello_cpu` 0.5.0（原生开启多线程 SIMD，WASM 开启 `simd128`）完成，不依赖显卡或系统 C++ 库（Linux 二进制仅链接 `libc` / `libm` / `libgcc_s`），在无损资源下原生与 Web 逐像素比特级一致。光栅表面保留 100,000,000 总像素上限，支持边长超过 65535 像素的超宽/超高图像。矢量 PDF 页面由纯 Rust `krilla` 0.8.2 生成；阴影、发光、软边、倒影、3D 表面与锥形/重复渐变通过同一套 `vello_cpu` 管线按局部高 DPI 分块绘制，主体图形与公式文字保持矢量与可选中文本（TagTree `ActualText` + 不可见 `Tr 3` 语义回退），并保留原始 16 位颜色/透明度与精确物理页面尺寸。SVG 与可编辑 DrawingML 保留专用序列化器。

播放使用 `RetainedScene` 与 Rust 统一的 `PreparedRaster` 多级缓存：节点路径在同一场景版本内稳定，资源具有独立 ID。WASM `presentation_state()` 返回矩阵、透明度、可见性，以及普通揭示动画的裁剪范围；`frame_state()` 保留完整几何采样接口。网页、`.zip.html` 离线包与 VS Code 共用 `site/live/vello-renderer.mjs`（封装 Rust WASM `VelloSurface` 与轻量化 WebGL2 硬件透视合成器 `site/live/webgl-compositor.mjs`）：所有矢量、字形、公式、阴影与 3D 表面仍 100% 由 Rust `vello_cpu` 统一光栅化为预乘纹理，并通过 `EffectCache`（相同几何阴影去重）、`StaticRunCache`（整数像素对齐静态层缓存）与 `NodeLayerCache`（运动/特效与 3D 透视节点缓存）受 `set_cache_budget` LRU 管理；在存在硬件 GPU 时由 WebGL2 直接硬件执行 3×3 透视贴图、透明度、揭示裁剪与 4K 合成（无 GPU 或软件导出时自动无缝回退 `vello_cpu` CPU 合成）。翻页转场支持 2D/WebGL2 淡入淡出与独立 WebGL2 着色器（覆盖全部 125 个 GL Transitions，含纹理转场，不可用时自动降级）。支持 OffscreenCanvas 的窗口放映使用独立的播放与预加载 Worker；压缩页面直接交给 Worker 解包，避免 UI 线程重复构造大对象。

所有浏览器 WASM 模块使用同源内容哈希文件名。`wasm_assets.py` 记录原始/gzip/Brotli 体积；预览服务器发送 Content-Encoding 并对哈希资源启用不可变缓存。VSIX 不包含重复的 `.gz`/`.br` 副本，完整离线工作；`.zip.html` 播放包仅携带单个 `runtime/wasm/laymesh.wasm`（压缩约 1 MiB）。

性能测量边界见[动画验证](topics/animation.zh-CN.md)。[4K 测试页](../tests/render/benchmark.html)在文档构建时复制为 `/render-benchmark.html`：固定 3840×2160 缓冲区，排除静止停留，十档递增压力场景（也可选择原有三个动画场景）可选择快速或五轮、每轮 30 秒的完整测量。提交耗时与浏览器呈现估计分开记录；这些数据不能证明显示器实际扫描输出。硬件达标仍需两台目标电脑的真实 GPU/合成器证据与活动的 60 Hz 显示器。

基准页提供 60 fps 提交上限与跟随屏幕两档，两者保持同一 4K 缓冲区；快速模式为每场景一轮 10 秒。结果包含 WebGL 设备名称、刷新间隔统计、GPU 缓存用量及相对所选频率的帧数缺口。在 160 Hz 屏幕限到 60 fps 可比较负载，但不能代替 60 Hz 显示环境下的呈现测试。[外部独显测量摘要](../tests/render/user-hardware-summary.json) 留作证据，核显验收仍待实测。

<a id="benchmark-archive"></a>

## 历史基准数据

发布快照保存了各项基准的输入文件、测量环境和原始结果。 [查看 v0.8.2 基准归档](https://github.com/muxkin/LayMesh/tree/v0.8.2/docs/benchmarks)
