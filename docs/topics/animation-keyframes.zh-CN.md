# 自定义关键帧与 CSS 动画

将关键帧编排为带时长、延迟和重复次数的动作。

[动画手册](animation.zh-CN.md) · [效果目录](animation-catalog.zh-CN.md)

## 定义动画与调用动画

@keyframes 定义随时间变化的属性，动画声明选择定义及播放参数，animate() 把它安排到实例。仅定义关键帧不会自动播放。

<!-- example:examples/animation/keyframes.lay -->

```lay
page = canvas(size=(100mm,60mm), stylesheet="keyframes.lcss", background="#ffffff")
card = page.add(rect(size=(25mm,20mm), fill="#0d6efd", border_radius=2mm), target=page.top_left, offset=(12mm,20mm))
s = page.step(name="Custom keyframes", start="after-previous", hold=1s)
s.animate(card, class="motion")
```

![keyframes.lay 渲染结果](../../site/media/animation-keyframes-960.webp)

源码 · [keyframes.lay](../../examples/animation/keyframes.lay) · 依赖 · [keyframes.lcss](../../examples/animation/keyframes.lcss)

<!-- /example -->

在完整源码的 keyframes.lcss 标签中编辑关键帧。from 等于 0%，to 等于 100%；中间位置可用百分比。上例透明度从 0 到 1，并向右移动 35mm。中间关键帧只修改 opacity，不会突然丢失 transform。

## 简写和长属性

~~~lcss
.motion { animation:move 2s ease-in-out 200ms 2 alternate both running; }
~~~

简写包含名称、时长、缓动、延迟、次数、方向、填充、状态；第一个时间是 duration，第二个是 delay。逗号定义多个动画。重新声明 animation 会重置对应长属性；长属性列表按 CSS 的列表规则匹配动画名称。

| 属性 | 初始值与意义 |
| --- | --- |
| animation-name | none；关键帧名称列表 |
| animation-duration | 0s；每轮非负时长 |
| animation-delay | 0s；可负，负值从中途开始 |
| animation-timing-function | ease；关键帧间进度函数 |
| animation-iteration-count | 1；支持零、小数和 infinite |
| animation-direction | normal；播放方向 |
| animation-fill-mode | none；活动区间之外的取值 |
| animation-play-state | running；paused 冻结动作 |

关键帧内 !important 忽略。缺省端点从对象基础属性取得；同一位置重复声明按属性合并；动画列表后面的效果覆盖前面相同属性。不同属性可同时动画。

## 支持的动画属性和变换

动画改变 opacity、transform、transform-origin、visibility、backface-visibility，以及[LayMesh 扩展](animation-internals.zh-CN.md#animation-extensions)。不提供任意颜色动画、形状变形或数据插值。

| 变换 | 用途 |
| --- | --- |
| translate、translateX/Y/Z、translate3d | 移动 |
| scale、scaleX/Y/Z、scale3d | 缩放 |
| rotate、rotateX/Y/Z、rotate3d | 旋转 |
| skew、skewX/Y | 斜切 |
| matrix、matrix3d | 直接矩阵 |
| perspective | 透视 |

变换顺序影响结果。百分比平移与原点以未变换布局框为基准；px 使用 layout_dpi，角度用 deg/rad 等。transform-origin 默认中心；backface-visibility:hidden 可隐藏翻转后的背面。三维效果使用局部投影，不引入网页三维场景排版。

动画透明度替换对象自身 opacity，父级透明度仍相乘。动画变换不修改静态锚点，也不会让其他对象重新定位。

## 缓动

linear 匀速；ease、ease-in、ease-out、ease-in-out 改变加减速；cubic-bezier(x1,y1,x2,y2) 自定义进度曲线，x 控制点在 0–1。steps(n, jump-start|jump-end|jump-none|jump-both) 分段跳变，start/end 也可作为常用位置名称。CSS steps() 是缓动函数，不是 Lay 的演示步骤。

关键帧中的 animation-timing-function 控制从该帧到下一帧的区间。上例在 50% 之后使用 ease-out。

## 方向、重复和终态

normal 正向，reverse 反向，alternate 每轮交替，alternate-reverse 从反向开始交替。小数次数停在最后一轮的部分进度；无限动画需要有限步骤窗口。

| fill | 活动区间外 |
| --- | --- |
| none | 不保留动画值 |
| backwards | 延迟期间应用起始值 |
| forwards | 结束后保留最终值 |
| both | 同时采用 backwards 和 forwards |

Animate.css 基础类已设置 both，退出效果因此通常保持消失。fill=none 结束后恢复基础值。移动是否保持取决于最后关键帧和 fill；pulse 首尾相同，自然回到原处。

第一步的 backwards/both 可预置入场初态；后续尚未激活动作不会抢占同一属性。回退和定位重新采样，退出放映恢复完整原始静态布局。

## 样式与动画综合案例

[三库卡片与艺术字海报](style-animation-examples.zh-CN.md)展示主题、布局、关键帧和步骤如何一起使用，并提供已有复杂仪表板场景的完整源码。

<a id="animation-timing"></a>

## 步骤与动作参数

[动画手册](animation.zh-CN.md) · 下一章：[自定义关键帧](animation-keyframes.zh-CN.md)

### step 的参数

page.step() 按创建顺序增加步骤。同一步的动作默认并行，动作顺序只在指定衔接方式时影响起点。

| 参数 | 值与默认 | 用途 |
| --- | --- | --- |
| name | 字符串，可省略 | 步骤名称 |
| duration | 有限时间，可省略 | 手动指定动画窗口；无限或永久暂停动画必须指定 |
| hold | 时间，默认 1s | 动作窗口结束后的停留 |
| start | click（默认）/ after-previous | 等待点击，或前一步停留结束后自动开始；第一步后者随页面开始 |

未提供 duration 时，窗口取所有有限动作的最晚结束时间，计入 delay、重复次数、媒体条件和单次覆盖。hold 是窗口结束后的停留，不是每个动作的时长。

### animate 的参数

~~~lay fragment
s.animate(target,class="animate__animated animate__fadeInUp",duration=800ms)
~~~

| 参数 | 值 | 未提供时 |
| --- | --- | --- |
| target | add() 返回的实例 | 必需 |
| class | 空格分隔的临时类 | 使用目标的样式上下文 |
| name | @keyframes 名称或 none | 取 CSS animation-name |
| duration | 非负 s/ms | 取 CSS，初始 0s |
| delay | s/ms，可负 | 取 CSS，初始 0s |
| easing | linear、ease 系列、cubic-bezier、steps | 取 CSS，初始 ease |
| iterations | 非负数、小数或 infinite | 取 CSS，初始 1 |
| direction | normal/reverse/alternate/alternate-reverse | 取 CSS，初始 normal |
| fill | none/forwards/backwards/both | 取 CSS，初始 none；Animate.css 基础类为 both |
| vars | 自定义属性字典 | 取继承及主题变量 |
| play_state | running/paused | 取 CSS，初始 running |
| start | step/with-previous/after-previous | step |

所有显式动作参数优先于 CSS。vars 可用于本次动作的 --animate-duration 等变量。start 是 Lay 调度参数，与 CSS animation-delay、CSS steps() 不同。

### 并行与先后衔接

<!-- example:examples/animation/timing.lay -->

```lay
page = canvas(size=(120mm,65mm), stylesheet="@laymesh/animate.css", background="#ffffff")
title = page.add(text("Title", font_size=6mm), target=page.top_left, offset=(12mm,8mm))
chart = page.add(rect(size=(45mm,25mm), fill="#0d6efd"), target=title.bottom_left, offset=(0mm,9mm))
note = page.add(text("Conclusion", font_size=4mm), target=chart.middle_right, anchor=middle_left, offset=(11mm,0mm))
first = page.step(name="Title and chart", hold=500ms)
first.animate(title, class="animate__animated animate__fadeInUp", duration=600ms)
first.animate(chart, name="laymesh-reveal", duration=800ms, fill="both", start="with-previous")
first.animate(note, class="animate__animated animate__fadeIn", duration=400ms, start="after-previous", delay=200ms)
second = page.step(name="Emphasis", start="after-previous", hold=1s)
second.animate(title, class="animate__animated animate__pulse", duration=800ms)
```

![timing.lay 渲染结果](../../site/media/animation-timing-960.webp)

源码 · [timing.lay](../../examples/animation/timing.lay)

<!-- /example -->

| 时间段 | 示例行为 |
| --- | --- |
| 0–0.6s | 标题入场 |
| 0–0.8s | 图表与前一动作同时开始并揭示 |
| 1.0–1.4s | 结论在图表结束后延迟 0.2s 入场 |
| 1.4–1.9s | 第一窗口结束，停留 0.5s |
| 1.9s 起 | 第二步自动强调标题 |

with-previous 引用上一次 animate() 的最早实际开始时间；after-previous 引用它的最晚结束时间。该调用有多个 CSS 动画时，比较整个列表。第一项没有前项时，以步骤起点为基准。delay 相对于所选起点；负 delay 从动画中途开始。

无限或永久暂停动作没有可供衔接的结束时间，不能被同一步 after-previous 引用。把它放在指定有限 duration 的独立步骤，再接自动步骤。显式窗口决定步骤何时结束，不改变原 CSS 重复次数。

### 手动、自动与跳过

手动模式的普通步骤结束后等待点击；紧接 after-previous 步骤则在 hold 后启动。点击跳过进行中的动画会停留，回退和定位保持暂停。全部步骤设置 after-previous 可自动执行页内动作；跨页自动推进由放映菜单的自动播放控制。

全局自动播放及 MP4/GIF 导出采用包含 hold 的连续时间线，不等待点击。动作的填充模式决定停留时保留哪个属性值，见[关键帧](animation-keyframes.zh-CN.md)。
