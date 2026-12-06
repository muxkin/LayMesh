# 放映与多页演示

组织多页演示的播放步骤，使用演讲者视图和播放控制。

[动画手册](animation.zh-CN.md) · [导出与排错](animation-export.zh-CN.md)

## 预览、播放与正式放映

默认打开完整静态版面。预览菜单的播放、暂停、重播、时间定位和完整排版用于检查动画。网页顶部只显示“放映”，点击直接进入全屏；右侧下拉菜单可选择“窗口放映”。全屏按 Esc 或从浏览器退出全屏会结束正式放映，直接回到常规预览。VS Code 提供内嵌放映和浏览器放映。

常规预览可以直接点击画面开始动画，并支持与放映相同的右键菜单、方向键、空格及滚轮推进。首次显示预览时，即使第一步设置 start="after-previous"，也会保持完整静态版面，直到点击才执行入场动画；之后的 after-previous 衔接、延迟、停留与自动翻页正常执行。拖拽用于平移，不触发推进。

放映默认手动推进；第一步设置 after-previous 时会在正式放映入场后自动执行。手动步骤第一次点击执行第一步；动画中再推进会完成当前步并停留；再推进执行下一步。所有步骤完成后才翻页。after-previous 步骤可自动衔接；跨页自动播放由菜单控制。无动画页直接翻页，自动模式默认停留 1 秒。

## 控制与快捷键

| 输入 | 行为 |
| --- | --- |
| 点击、空格、Enter、右/下、PageDown、N | 推进或完成当前步 |
| 左/上、PageUp、Backspace、P | 回退至步骤边界；页首回上一页 |
| 滚轮向下/向上 | 推进/回退，一次连续手势合并处理 |
| 数字后 Enter | 跳到相应页 |
| Home / End | 首页初态 / 末页完成态 |
| S | 暂停或继续 |
| F | 全屏 / 退出全屏 |
| B / W | 黑屏/白屏，再按恢复 |
| Tab | 呼出控制栏并切换按钮 |
| 右键 | 放映菜单 |
| Esc | 关闭菜单；正式放映结束并回到预览；预览恢复完整静态版面 |

菜单提供自动播放、倍速、时间定位、页面列表及控制栏显示方式。控制栏可一直显示、鼠标到位置显示或不显示，仍可用 Tab 呼出。菜单打开时暂停计时，关闭后恢复先前状态。页面进入后台暂停，返回后手动继续。

滚轮只在放映画布内导航，菜单仍可正常滚动。横向滚动及带修饰键的操作不会推进；按键自动重复不会反复翻页。

## 多页文件

.laydoc 使用同一种 Lay 语法编排独立 .lay 页面。每页保留自己的尺寸、资源、单位、样式和步骤。页序决定放映顺序，点击推进和回退可以跨页。

<!-- example:examples/animation/presentation.laydoc -->

```laydoc
doc = document(name="LCSS animation presentation")
doc.add(page(src="presentation.lay", name="入场与翻转"))
doc.add(page(src="second.lay", name="区域揭示"))
```

![presentation.laydoc 渲染结果](../../site/media/animation-presentation-960.webp)

源码 · [presentation.laydoc](../../examples/animation/presentation.laydoc) · 依赖 · [motion.lcss](../../examples/animation/motion.lcss), [presentation.lay](../../examples/animation/presentation.lay), [second.lay](../../examples/animation/second.lay)

<!-- /example -->

从 [多页文档](documents.zh-CN.md)学习页面引用、稳定 id 和导出选择。自动模式播放完当前页的窗口及 hold 后进入下一页；末页完成后保留画面。

## 准备、失败与退出

首页就绪后可以放映，后续页在后台准备。跳到未就绪页时保留当前画面并暂停时钟，目标首帧就绪才切换。失败显示页码和源码位置，可重试或取消。

正式放映固定本次文档版本，编辑更新在退出后应用。退出恢复原静态布局，以及编辑预览的页面、缩放、滚动和焦点。画面保持比例，适应屏幕而不裁切或拉伸。

VS Code 浏览器入口使用绑定 Tailscale 地址的临时会话服务，关闭会话后释放；仅需本机预览可选内嵌放映。字体、GPU、缓存与性能测量属于[播放实现与验证](animation-internals.zh-CN.md)，不需要在正常使用中配置。

[页间转场](page-transitions.zh-CN.md)提供翻页等 125 种效果，可通过 LCSS 为每页配置。

网页与离线版支持从当前页放映、页面缩略图及双窗口控制台，详见[演讲者视图与页面备注](#presenter)。

<a id="presenter"></a>

## 从当前页放映与演讲者视图

放映按钮默认从当前预览页开始，该页的动画从头播放。放映菜单也提供从头窗口放映、从头全屏放映和演讲者视图。退出后恢复原来的预览状态。

主“放映”按钮始终从当前页进入普通全屏，只显示幻灯片；连接多个屏幕也不会自动打开演讲者控制台。菜单保留“窗口放映”“仅幻灯片”“从头放映”和“演讲者视图”。

需要讲稿和控制台时，从菜单手动选择**演讲者视图**。原窗口显示观众画面，新窗口显示控制台，默认均保持窗口状态。先将两个窗口拖到所需屏幕并调整大小，再在观众窗口点击“进入全屏”（或按 F）。窗口位置完全由用户安排；LayMesh 不检测主副屏、不请求屏幕管理权限、不选择目标屏幕，也不自动移动、缩放或交换窗口。

控制台的“前往观众窗口全屏”只定位观众窗口并显示操作提示；须在观众窗口实际点击全屏，不通过消息自动申请。退出全屏后仍保留演讲者会话，方便继续移动窗口。结束放映才关闭附属控制台，并恢复原来的预览页和状态。

弹窗被拦截时，观众窗口提供“打开演讲者控制台”按钮；允许弹窗后点击重试。关闭控制台不会结束观众放映，可从观众窗口重新打开。全屏失败时仍可窗口放映并手动重试。屏幕连接变化不自动调整窗口或关闭控制台，由用户处理。

网页、离线文件和 VS Code 外部浏览器使用同一规则。VS Code 的显式“演讲者视图”入口会在浏览器提示点击开始，以便用户操作打开控制台；普通放映入口仍只显示幻灯片。

观众窗口维护实际播放进度。控制台的上一步、下一步、暂停、重播、黑屏和白屏均操作这一个时间线。演讲计时独立运行，暂停动画不会停止计时；计时可单独暂停或归零。

当前页预览直接接收已绘制的观众画面，包括页间转场，不再重复采样和渲染动画。镜像上限 15 fps、1280 像素宽；复制较慢时自动降为 10 或 5 fps，仅允许一帧传输在途；隐藏控制台时停止镜像。下一页和缩略图复用观众端的 CanvasKit 实例，在空闲时生成。控制台没有第二套动画渲染器，也无需网络或视频编码器。

“页内动画”进度只计算动画本身。最后一步完成即达到 100%；自动播放中额外的末尾停留显示为“等待切页”，保留作品配置的停留时长。已完成、暂停、等待点击、静态页面分别显示，完成后通过“重播本页”再次播放。

启动接口 `startPresentation(view, {mode, fullscreen, startPageId})` 支持 `slides`（默认）和 `presenter`；旧调用中的 `auto` 作为 `slides` 的兼容别名，不再检测屏幕。未指定 `fullscreen` 时，普通放映默认全屏，演讲者视图默认窗口模式。`enterFullscreen()` 仅在当前窗口申请全屏并返回包含 `ok`、`reason` 和可选 `message` 的结果；`toggleFullscreen()` 切换全屏。观众输出 `animationProgress`、`animationStatus`、`holdRemaining`，控制台不再自行从普通动画元数据计算进度。

### 在页面中写备注

在当前页面的 `.lay` 顶层写独立的三引号字符串：

```python
"""
    先介绍这一页的结构。

    再解释图中的关系。
"""
p = canvas(size=(160mm, 90mm))

'''
补充说明按出现顺序合并。
'''
```

只收集独立的三引号纯文本语句。赋值、调用参数、函数体、条件、循环和导入文件中的文字不作为本页讲稿；不执行字符串插值。公共缩进与首尾空行会清除，内部段落保留。演讲中备注只读，在源码中修改后重新放映。

备注通过可选的 `inspection.speakerNotes` 保存，旧作品没有此字段时显示“本页没有演讲备注”。备注不出现在观众画面和 PDF、SVG、图片中；离线作品会携带该文本，便于再次打开演讲者视图。

### 页面预览和绘制动画

播放版左侧显示页面缩略图。拖动分隔条调整宽度，缩略图保持页面比例；可以折叠侧栏，键盘方向键定位并用 Enter 切页。普通放映时隐藏侧栏，退出后恢复。

`draw` 支持线条、曲线、箭头、虚线和复合描边。末端箭头跟随绘制前端，完成态与静态排版一致。对纯填充、零长度或无可见描边对象，编译产生 `W_ANIMATION`，忽略绘制属性，保留对象、其他动画和步骤时序。旧离线文件中缺少中心线数据的对象保留静态显示并提示重新导出。

<!-- example:examples/animation/presenter/demo.laydoc -->

```laydoc
doc=document(name="演讲者视图示例", transition=transition(name="fade",duration=500ms))
doc.add(page(src="welcome.lay",id="welcome",name="欢迎",transition="none"))
doc.add(page(src="draw.lay",id="draw",name="箭头绘制与讲稿"))
```

![demo.laydoc 渲染结果](../../site/media/animation-presenter-demo-960.webp)

源码 · [demo.laydoc](../../examples/animation/presenter/demo.laydoc) · 依赖 · [draw.lay](../../examples/animation/presenter/draw.lay), [welcome.lay](../../examples/animation/presenter/welcome.lay)

<!-- /example -->

当前验证：[v006 手动安排窗口](https://github.com/muxkin/LayMesh/blob/v0.8.2/docs/benchmarks/presenter-manual-v006.zh-CN.md)。历史记录（自动选屏已移除）：[v005 主副屏、授权与实际位置检查](https://github.com/muxkin/LayMesh/blob/v0.8.2/docs/benchmarks/presenter-screens-v005.zh-CN.md)，[v004 镜像及完成进度历史记录](https://github.com/muxkin/LayMesh/blob/v0.8.2/docs/benchmarks/presenter-mirror.zh-CN.md)。
