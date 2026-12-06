# Open Props：变量、参数与完整目录

[对照画廊：原始配方、跨端输出与差异说明](../benchmarks/gradients-2026-10-19/gallery.html)

[样式与动画库](style-libraries.zh-CN.md)

## 是什么、从哪里来

Open Props 是[开源设计变量库](https://open-props.style/)，固定使用 1.7.23 原始 CSS，MIT 许可。它提供已经配好的颜色、渐变、圆角、阴影、字体尺度和运动参数；不是给对象套上的一组外观类。

## 第一组变量

<!-- source:examples/libraries/open-props.lay -->

```lay
page=canvas(size=(100mm,65mm),stylesheet="@laymesh/open-props.css",background="#f6f7fb")
style {
 .card { background:var(--gradient-7);border-radius:var(--radius-3);box-shadow:var(--shadow-3); }
 .label { color:var(--blue-9);font-size:4mm; }
}
card=page.add(rect(size=(40mm,25mm),class="card"),anchor=center,target=page.center)
page.add(text("Open Props: variables",class="label"),anchor=top_center,target=card.bottom_center,offset=(0mm,8mm))
```

源码 · [open-props.lay](../../examples/libraries/open-props.lay)

<!-- /source -->

定义 `.card` 把变量应用到属性，再在对象上使用 `class="card"`。只导入文件不会自动给所有对象加渐变和阴影。

## 变量分别用在哪里

| 变量类型 | 用到的属性 | 参数含义 |
| --- | --- | --- |
| `--blue-*`、`--gray-*` 等 | color、background-color、border-color | 同色系不同深浅 |
| `--gradient-*` | background | 完整渐变配方 |
| `--radius-*` | border-radius | 圆角尺度 |
| `--shadow-*`、`--inner-shadow-*` | box-shadow | 多层外阴影或内阴影 |
| `--size-*` | padding 等受支持的长度属性 | 留白尺度；尺寸定位仍由 Lay 设置 |
| 字号、字重、行高变量 | 对应 font/line-height 属性 | 按实际属性选择变量，不把字体族当字号 |
| `--ease-*`、`--duration-*` | animation-timing-function、animation-duration | 缓动或时长 |
| `--animation-*` | animation | 库自己的动画配方和关键帧 |

相对长度按根字号、画布尺寸及 `layout_dpi` 计算。颜色、字体、动画和辅助变量不能互换使用；每项的适用属性见目录。

## Open Props 自己也有动画

<!-- source:examples/libraries/open-props-motion.lay -->

```lay
page=canvas(size=(100mm,65mm),stylesheet="@laymesh/open-props.css",background="#f6f7fb")
style {
 .card {background:var(--gradient-7);border-radius:var(--radius-3);box-shadow:var(--shadow-2);}
 .motion {animation:var(--animation-fade-in);animation-duration:800ms;animation-fill-mode:both;}
}
card=page.add(rect(size=(40mm,25mm),class="card"),anchor=center,target=page.center)
s=page.step(name="Open Props keyframes",start="after-previous",hold=1s)
s.animate(card,class="motion")
```

源码 · [open-props-motion.lay](../../examples/libraries/open-props-motion.lay)

<!-- /source -->

此例只导入 Open Props，用 `--animation-fade-in`；它不使用 Animate.css 的 `animate__fadeIn` 类。Open Props 运动变量与 Animate.css 效果目录是两组不同定义。

## 完整可检索目录

目录列出全部声明的变量与关键帧，包括辅助变量和当前不能用于渲染的内容。可用项都有完整案例；同类共用预览。字体族不附带字体文件；不支持的 CSS 消费属性或求值失败会说明原因。

目录案例用低具体程度的 `rect` 底色与边框，让圆角、透明度和动画可见；类声明与变量属性照常级联。

<!-- style-catalog:open-props -->

## 全部 30 组渐变配方

原始 `--gradient-1` 至 `--gradient-30` 配方均可直接引用，无需改写或拆成多个用户对象。样式库的 `@supports` 分支默认启用 OKLab；设置 `:root { --gradient-space: in srgb; }` 可对照传统插值，不必改动配方。

<!-- source:examples/libraries/open-props-gradients.lay -->

```lay
# Original Open Props recipes; one object per recipe.
page=canvas(size=(170mm,180mm),stylesheet="@laymesh/open-props.css",background="#ffffff")
style {
 .g1 { background:var(--gradient-1);border:0;border-radius:1mm; }
 .g2 { background:var(--gradient-2);border:0;border-radius:1mm; }
 .g3 { background:var(--gradient-3);border:0;border-radius:1mm; }
 .g4 { background:var(--gradient-4);border:0;border-radius:1mm; }
 .g5 { background:var(--gradient-5);border:0;border-radius:1mm; }
 .g6 { background:var(--gradient-6);border:0;border-radius:1mm; }
 .g7 { background:var(--gradient-7);border:0;border-radius:1mm; }
 .g8 { background:var(--gradient-8);border:0;border-radius:1mm; }
 .g9 { background:var(--gradient-9);border:0;border-radius:1mm; }
 .g10 { background:var(--gradient-10);border:0;border-radius:1mm; }
 .g11 { background:var(--gradient-11);border:0;border-radius:1mm; }
 .g12 { background:var(--gradient-12);border:0;border-radius:1mm; }
 .g13 { background:var(--gradient-13);border:0;border-radius:1mm; }
 .g14 { background:var(--gradient-14);border:0;border-radius:1mm; }
 .g15 { background:var(--gradient-15);border:0;border-radius:1mm; }
 .g16 { background:var(--gradient-16);border:0;border-radius:1mm; }
 .g17 { background:var(--gradient-17);border:0;border-radius:1mm; }
 .g18 { background:var(--gradient-18);border:0;border-radius:1mm; }
 .g19 { background:var(--gradient-19);border:0;border-radius:1mm; }
 .g20 { background:var(--gradient-20);border:0;border-radius:1mm; }
 .g21 { background:var(--gradient-21);border:0;border-radius:1mm; }
 .g22 { background:var(--gradient-22);border:0;border-radius:1mm; }
 .g23 { background:var(--gradient-23);border:0;border-radius:1mm; }
 .g24 { background:var(--gradient-24);border:0;border-radius:1mm; }
 .g25 { background:var(--gradient-25);border:0;border-radius:1mm; }
 .g26 { background:var(--gradient-26);border:0;border-radius:1mm; }
 .g27 { background:var(--gradient-27);border:0;border-radius:1mm; }
 .g28 { background:var(--gradient-28);border:0;border-radius:1mm; }
 .g29 { background:var(--gradient-29);border:0;border-radius:1mm; }
 .g30 { background:var(--gradient-30);border:0;border-radius:1mm; }
}
for row in range(6) {
 for col in range(5) {
  i=row*5+col+1
  page.add(rect(size=(30mm,21mm),class=f"g{i}"),offset=(5mm+col*33mm,5mm+row*29mm))
  page.add(text(f"{i}",font_family="DejaVu Sans",font_size=7pt,color="#334155"),offset=(6mm+col*33mm,27mm+row*29mm))
 }
}
```

源码 · [open-props-gradients.lay](../../examples/libraries/open-props-gradients.lay)

<!-- /source -->

[渐变语义与导出](fills.zh-CN.md#gradients)
