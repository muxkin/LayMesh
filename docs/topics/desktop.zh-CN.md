# 桌面工作台与 `.lmpk` 项目包

LayMesh Desktop 是基于 Tauri v2 与 Vue 3 构建的跨平台原生桌面工作室与多屏演讲客户端。它在进程内直接链接纯 Rust 核心（`laymesh-core`、`laymesh-render` 与 `laymesh-language`），开箱支持系统字体、亚毫秒级代码补全与悬停、4K WebGL2 硬件合成、多屏演讲台以及 `.lmpk` 单文件项目打包，无需额外安装 Python、Node.js 或外部语言服务器。

## 核心工作流

启动桌面端后可直接打开本地 `.lay`、`.laydoc`、项目文件夹或 `.lmpk` 单文件包，也可从欢迎页（Welcome Hub）浏览带封面缩略图的最近项目，或点击 6 套内置模板**零弹窗直接进入即时草稿**开始创作：

| 模板 ID | 名称 | 适用场景 |
| --- | --- | --- |
| `nature-figure` | Nature 风格科研单图 | 期刊单栏/双栏数据图与固定物理绘图区 |
| `research-plate` | 多面板学术组图 | 多子图拼版、标签对齐与统一配色 |
| `academic-deck` | 16:9 学术演讲文稿 | 多页 `.laydoc` 组会与学术会议演示 |
| `live-dashboard` | 动态数据看板 | 样式主题与分步动画组合展示 |
| `vector-poster` | 矢量概念海报 | 矢量路径、渐变、公式与排版海报 |
| `blank-canvas` | 空白毫米画布 | 从零开始的物理尺寸画布 |

编辑区内置离线 CodeMirror 6，共享与 VS Code / 网页工作区一致的静态语言分析能力：支持补全、悬停文档、参数签名、颜色选择器、代码格式化、系统字体解析、内置样式库以及 125 个 GL Transitions 页间转场。预览端通过单次二进制打包传输（`render_frame_packed`）将 `vello_cpu` 光栅层送入 4K WebGL2 合成器。

<a id="lmpk"></a>

## `.lmpk` 单文件项目包规范

`.lmpk`（LayMesh Project Package）是面向科研协作与报告分发设计的单文件 ZIP 容器，把源码、`.lcss` 样式、数据表、图片/音视频资源与封面缩略图封装在同一个文件中，避免分享 `.lay` 时遗漏相对资源目录。

### 容器内部结构（Schema v1）

```text
project.lmpk (标准 ZIP)
├── manifest.json     # Deflate 压缩：项目元数据与入口信息
├── preview.png       # STORE 无压缩：首页封面缩略图（供欢迎页瞬时读取）
└── <项目相对路径...>  # 全部源码、模块、样式、数据与媒体文件
```

- **压缩策略**：文本、JSON、`.lay`、`.laydoc`、`.lcss` 等采用 `Deflate` 压缩；`preview.png` 及已压缩媒体格式（`png`、`jpg`、`jpeg`、`webp`、`gif`、`mp4`、`webm`、`mp3`、`woff2`、`zip`、`lmpk`）采用 `STORE` 零拷贝直存，保证读取与保存速度。
- **自动过滤与安全校验**：打包自动跳过隐藏文件（`.` 开头）、`target`、`node_modules`、`__pycache__`、`.git`、`dist` 与嵌套 `*.lmpk`；解包严格拒绝绝对路径与 `..` 路径穿越条目。
- **即时模板草稿、影子自动保存与断电恢复**：
  - **模板草稿（Drafts）**：点击欢迎页模板后立即在应用数据目录的 `drafts/` 中打开，无需先弹出“另存为”对话框；编辑内容每 1.5 秒自动落盘，随时按 `Ctrl+S` 可正式保存为 `.lmpk` 项目包或本地文件夹。
  - **`.lmpk` 影子会话与崩溃恢复**：打开 `.lmpk` 时将其解包到独立会话目录（`lmpk-sessions/`），日常编辑每 1.5 秒自动写入影子会话而无需反复重打包 ZIP，显式保存或正常退出时自动刷新 `preview.png` 并写回 `.lmpk`。若遇断电或意外崩溃，下次打开同一 `.lmpk` 时顶部会提示“恢复未保存内容”或“放弃草稿”。
  - **本地源码文件夹（纯 VS Code 语义）**：打开普通本地目录或 `.lay`/`.laydoc` 文件时不建立影子恢复区、不介入 Git 版本管理，完全遵循高级用户熟悉的编辑器与仓库工作流。
  - **打包与解包**：随时可通过界面命令将普通项目目录打包为 `.lmpk`，或将 `.lmpk` 解包为普通文件夹以便用 CLI 或 Git 维护。

### `manifest.json` 字段说明

| 字段 | 类型 | 含义 |
| --- | --- | --- |
| `schemaVersion` | integer | 容器格式版本号（当前为 `1`） |
| `appVersion` | string | 写入该包的 LayMesh Desktop 版本 |
| `title` | string | 项目显示标题 |
| `entry` | string | 相对入口文件路径（`.lay` 或 `.laydoc`） |
| `isDocument` | boolean | 入口是否为多页 `.laydoc` 文档 |
| `pageCount` | integer | 文档总页数 |
| `widthMm` / `heightMm` | number | 首页物理尺寸（毫米） |
| `updatedUnix` | integer | 最近保存的 Unix 时间戳（秒） |
| `thumbnail` | string \| null | 封面图相对路径（默认 `"preview.png"`） |
| `desktopState` | object | 可选的工作台界面状态快照 |

<a id="presenter"></a>

## 多屏演讲控制台与 4K 观众窗口

点击工具栏中的 **开始演讲** 后，主窗口自动进入全屏演讲者控制台（支持 `F11` 随时切换全屏，退出演讲后自动还原窗口状态），同时在目标显示器上打开独立的 4K 全屏观众窗口：

- **演讲者控制台**：同屏展示当前页与下一页预览、激光笔与同步荧光笔批注墨迹、目标时长倒计时进度条、可缩放字号的演讲备注（来自顶层独立三引号字符串）、真实页面缩略图胶片条，以及屏幕识别（显示编号）与主副屏一键互换（同步在目标屏重新全屏）。
- **观众全屏窗口**：使用单上下文显存 WebGL2 管线以 60 Hz 垂直同步播放全部 125 种 GLSL 页间转场；按 `G` 键呼出毛玻璃幻灯片网格总览，鼠标移动时显示自动渐隐的舞台控制胶囊。

更多多页编排、演讲备注语法与页间转场参数见[放映与多页演示](animation-presentation.zh-CN.md)和[页间转场](page-transitions.zh-CN.md)。

## 原生导出

桌面端直接调用内置 Rust 导出管线（支持进度反馈、取消导出以及在系统文件管理器中定位输出文件），无需额外配置 CLI 路径：

- **静态矢量与办公文档**：PDF、PPTX、SVG
- **高分辨率位图**：PNG、JPEG、WebP、TIFF
- **连续时间轴动画**：MP4、GIF（复用统一 FFmpeg 探测与管理流程）
- **项目归档**：打包 / 解包 `.lmpk`

各格式编码选项与精度规则与 CLI 完全一致，详见[导出格式与分辨率](export.zh-CN.md)和[动画导出](animation-export.zh-CN.md)。

<a id="desktop-install"></a>

## 安装、启动与源码构建

### Python 可选安装（`laymesh[desktop]`）

已使用 Python 环境的用户可直接通过可选依赖安装桌面工作台，随后用 CLI 或 Python API 启动并注册当前用户的快捷方式与文件关联（完整接口见[Python API](python-reference.zh-CN.md)）：

```sh
python -m pip install "laymesh[desktop]"
laymesh desktop project.lmpk
laymesh-desktop --install-shortcut --register-files
laymesh-desktop --uninstall-shortcut
```

```python
from laymesh import open_desktop, install_desktop_shortcuts
install_desktop_shortcuts(desktop=True, start_menu=True, file_associations=True)
open_desktop("project.lmpk")
```

快捷方式安装支持跨平台用户级集成（Windows 开始菜单与桌面快捷方式、Linux XDG `.desktop` 启动器、macOS `~/Applications` `.app` 封装）。运行时依赖对应平台系统 WebView：Windows 需 WebView2，macOS 使用系统 WebKit，Linux 桌面 wheel 需系统已安装 `GTK3` 与 `WebKitGTK 4.1`（不同于核心 `laymesh` 的自包含 `manylinux` wheel）。

### Windows x64 安装包

Windows 平台提供基于 NSIS 3（MUI2 + Solid LZMA）的用户级安装程序 `LayMesh-Desktop-<version>-x64-setup.exe`：

- 默认安装至 `%LOCALAPPDATA%\Programs\LayMesh Desktop`，无需管理员权限，界面支持简体中文与英文。
- 可选注册 `.lay`、`.laydoc` 与 `.lmpk` 文件关联（双击文件即可直接启动 LayMesh Desktop 打开），并附带卸载程序清理注册表关联。
- 也可在命令行直接启动并传入路径：

```sh
laymesh-desktop.exe path/to/project.lmpk
```

### 从源码构建与验证

桌面端作为独立 Cargo 与 Vue 3 工作区维护在 `desktop/` 目录中，不影响根仓库的无 Node CLI/PyPI/VSIX 构建。构建需 Rust、Node.js 20+ 与各平台系统 WebView 依赖（Linux 需 GTK3 / WebKitGTK 4.1 与 GStreamer 插件，macOS 12+ 需 Xcode Command Line Tools，Windows 10/11 需 MSVC + WebView2）：

```sh
# 1. 准备离线 CodeMirror 6 与共享 site/live 模块
python3 scripts/stage-desktop-frontend.py

# 2. 构建 Vue 3 前端产物到 desktop/frontend/
npm --prefix desktop/ui ci
npm --prefix desktop/ui run build

# 3. 编译桌面端原生二进制
cargo build --release --manifest-path desktop/Cargo.toml

# 4. 启动桌面端（可传入 .lmpk / .lay / .laydoc 或目录路径）
./desktop/target/release/laymesh-desktop examples/animation/complex-dashboard.lay
```

构建系统安装包时可在 `desktop/` 目录运行 `cargo tauri build`，或使用 `makensis -DVERSION=<version> desktop/nsis/installer.nsi` 生成 Windows NSIS 安装程序。内置自动化验收套件可通过 `--verify-m1`、`--verify-m2`、`--verify-m3`、`--verify-m4` 分别验证编辑工作区、语言服务与转场、多屏演讲控制台以及全格式导出与 `.lmpk` 打包，详见 [desktop/README.md](../../desktop/README.md)。

## 限制与相关主题

[安装与验证](install.zh-CN.md) · [编辑器支持](editors.zh-CN.md) · [多页文档](documents.zh-CN.md) · [放映与多页演示](animation-presentation.zh-CN.md) · [导出格式与分辨率](export.zh-CN.md)
