# 脚本与计算

限定在 .lay 语言中的变量、单位、函数和流程控制。

点击「在线编辑」可修改示例。在本地保留源文件与依赖的相对路径，运行 `laymesh render 源文件 -o figure.pdf` 即可导出。

## 表达式

<a id="units-builtins"></a>

### 单位与内置函数

append、len、min、max、abs、str 的结果直接写到图片中。

![单位与内置函数](../../site/media/gallery-scripting-units-builtins-960.webp)

[源码](../../examples/gallery/scripting/units-builtins.lay) · [在线编辑](https://muxkin.github.io/LayMesh/examples/gallery-scripting-units-builtins.html)

## 控制流

<a id="control-flow"></a>

### 函数与循环

自定义函数、for、while 和 if 共同计算可见的文字结果。

![函数与循环](../../site/media/gallery-scripting-control-flow-960.webp)

[源码](../../examples/gallery/scripting/control-flow.lay) · [在线编辑](https://muxkin.github.io/LayMesh/examples/gallery-scripting-control-flow.html)

## 字典与循环

<a id="dictionaries"></a>

### 有序字典与键值解包

按插入顺序遍历字典、更新副本，并通过 enumerate 和 zip 组合布局。

![有序字典与键值解包](../../site/media/gallery-scripting-dictionaries-960.webp)

[源码](../../examples/gallery/scripting/dictionaries.lay) · [在线编辑](https://muxkin.github.io/LayMesh/examples/gallery-scripting-dictionaries.html)

[画廊目录](README.zh-CN.md)
