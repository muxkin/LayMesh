# 容器与组件

使用局部坐标组织多个对象，并通过组和本地模块复用布局。

点击「在线编辑」可修改示例。在本地保留源文件与依赖的相对路径，运行 `laymesh render 源文件 -o figure.pdf` 即可导出。

## 组坐标

<a id="group-local"></a>

### 组内坐标

子元素围绕组内已有实例的中心定位，再整体放到页面。

![组内坐标](../../site/media/gallery-containers-group-local-960.webp)

[源码](../../examples/gallery/containers/group-local.lay) · [在线编辑](https://muxkin.github.io/LayMesh/examples/gallery-containers-group-local.html)

<a id="group-nested"></a>

### 嵌套与缩放

内层组被外层组包含，外层实例统一缩放并旋转。

![嵌套与缩放](../../site/media/gallery-containers-group-nested-960.webp)

[源码](../../examples/gallery/containers/group-nested.lay) · [在线编辑](https://muxkin.github.io/LayMesh/examples/gallery-containers-group-nested.html)

## 复用

<a id="group-reuse"></a>

### 同一组放置两次

同一组以不同尺寸放置两次，不回写组内原始定义。

![同一组放置两次](../../site/media/gallery-containers-group-reuse-960.webp)

[源码](../../examples/gallery/containers/group-reuse.lay) · [在线编辑](https://muxkin.github.io/LayMesh/examples/gallery-containers-group-reuse.html)

<a id="module-import"></a>

### 本地模块组件

从同目录 .lay 模块导入卡片函数，产生两个独立实例。

![本地模块组件](../../site/media/gallery-containers-module-import-960.webp)

[源码](../../examples/gallery/containers/module-import.lay) · [在线编辑](https://muxkin.github.io/LayMesh/examples/gallery-containers-module-import.html)

[画廊目录](README.zh-CN.md)
