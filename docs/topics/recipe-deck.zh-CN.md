# 两页组会报告

用两张 16:9 幻灯片介绍一个研究问题和相应的浓度曲线。目录文件管理页面顺序，每一页都是可以单独预览的 Lay 图版。

<!-- example:examples/recipes/deck/briefing.laydoc -->

```laydoc
# Keep page IDs fixed when changing their order in the talk.
deck = document(name="Reading a diffusion profile")
deck.add(page(src="question.lay", id="question", name="Question"))
deck.add(page(src="profile.lay", id="profile", name="Concentration profile"))
```

![briefing.laydoc 渲染结果](../../site/media/recipes-deck-briefing-960.webp)

源码 · [briefing.laydoc](../../examples/recipes/deck/briefing.laydoc) · 依赖 · [profile.csv](../../examples/recipes/deck/profile.csv), [profile.lay](../../examples/recipes/deck/profile.lay), [question.lay](../../examples/recipes/deck/question.lay)

<!-- /example -->

## 安排叙述顺序

第一页提出“界面有多宽”的问题，第二页展示一条随距离变化的示例浓度曲线。8 µm 处的数据点对应 0.50 的分数。中点可以标明界面的位置；若要报告宽度，还需先规定上下阈值，再求两次交点的距离差。

| 文件 | 职责 | 编辑时的检查 |
| --- | --- | --- |
| `briefing.laydoc` | 依次加入问题页、结果页 | 每个 `id` 唯一，路径与文档同目录 |
| `question.lay` | 提问页及标题排版 | 160 × 90 mm，能单独渲染 |
| `profile.lay` | 坐标轴、曲线和数据标注 | 与提问页使用同样的页面尺寸 |
| `profile.csv` | 距离和分数 | `um` 以 µm 表示，`fraction` 为无量纲量 |

在工作区修改结果页的曲线，先选择第二页查看。将一张幻灯片移动到其他报告时，保留相邻 CSV 和其他素材的相对路径。新增页面时，在 `.lay` 中建立画布，再到 `.laydoc` 中添加该页。

## 导出汇报和单页插图

从仓库根目录运行下列命令。PDF 适合核对分页和文字位置；PPTX 用于汇报。另存结果页为 PNG 可以供讲义或会议通知单独引用。

```sh
laymesh inspect examples/recipes/deck/briefing.laydoc --json
laymesh render examples/recipes/deck/briefing.laydoc -o briefing.pdf
laymesh render examples/recipes/deck/briefing.laydoc -o briefing.pptx
laymesh render examples/recipes/deck/briefing.laydoc --page 2 -o result.png --dpi 150
```

`--page` 从 1 开始计数。调整顺序后，先在 inspect 输出中核对 `document.pages` 的 `id` 和 `name`，再更新单页导出命令中的页号。

[多页文档](documents.zh-CN.md) · [演示与导出](export.zh-CN.md)
