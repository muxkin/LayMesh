# Bootstrap：类、参数与完整目录

[样式与动画库](style-libraries.zh-CN.md)

## 是什么、从哪里来

Bootstrap 是[开源网页界面框架](https://getbootstrap.com/docs/5.3/)，包含组件、网页布局和样式工具类。这里固定使用 5.3.8 的原始 CSS，MIT 许可。LayMesh 使用其中受支持的外观声明；给矩形加类不会创建网页按钮或网格。

## 第一张卡片

<!-- source:examples/libraries/bootstrap.lay -->

```lay
page=canvas(size=(100mm,65mm),stylesheet="@laymesh/bootstrap.css",background="#f6f7fb")
card=page.add(rect(size=(40mm,25mm),class="bg-primary rounded shadow"),anchor=center,target=page.center)
page.add(text("Bootstrap: classes",class="text-primary"),anchor=top_center,target=card.bottom_center,offset=(0mm,8mm))
```

源码 · [bootstrap.lay](../../examples/libraries/bootstrap.lay)

<!-- /source -->

`bg-primary` 设置背景，`rounded` 设置圆角，`shadow` 添加阴影。颜色类作用于背景或文字，要选择相应对象。

## 按功能逐步学习

| 功能 | 先尝试 | 进一步调整 |
| --- | --- | --- |
| 背景和文字 | `bg-primary`、`bg-success`、`text-primary` | 配色变体，背景/文字不透明度工具类 |
| 边框 | `border border-primary` | 颜色、宽度、移除边框 |
| 圆角 | `rounded` | 目录中的半径变体；使用显式 `border_radius` 作单次例外 |
| 阴影 | `shadow-sm`、`shadow`、`shadow-lg` | 内嵌 CSS 单项覆盖 blur/spread/offset |
| 文字 | `fw-bold`、`fst-italic` | 字号、行高、字体族；实际字体由项目提供 |
| 透明度与留白 | `opacity-50`、受支持的 padding 类 | 留白不替代锚点排版 |

[局部覆盖示例](style-shadows.zh-CN.md#partial-overrides)讲清 2mm 模糊、扩散与偏移的区别。库声明中的 `!important` 不会压过显式 `.lay` 参数。

## 完整可检索目录

每个类、变量和关键帧保留上游声明及支持状态。可用项都能切换到完整源码与实际预览；辅助类可能搭配基础类。部分支持表示只应用可实现的声明，不表示完整网页组件已实现。

目录案例用低具体程度的 `rect` 底色与边框，让圆角、透明度和动画可见；类声明与变量属性照常级联。

## 调整阴影并提取项目样式

在目录中搜索 `shadow`，选择对应的类，先查看当前预览，再展开调参区。将 `box-shadow-blur` 设为 `2mm` 并应用，源码会显示这次覆盖。留意原来的阴影方向与颜色，再把同一声明用于实际面板。这个例子可以把“换整套阴影”与“只改一个字段”在图上区分开来。

若最终图版采用物理尺寸，可先保持画布的 `layout_dpi` 固定，只改变一个样式值。再试调布局 DPI，观察库中以 px 声明的尺寸与自己用 mm 声明的覆盖项分别如何换算。

<!-- style-catalog:bootstrap -->
