# Groups and components

Organize objects in local coordinates and reuse layouts through groups and local modules.

Open an example to edit it in the browser. To reproduce it locally, keep the source and its relative assets together and run `laymesh render SOURCE -o figure.pdf`.

## Group coordinates

<a id="group-local"></a>

### Local group coordinates

Position a child relative to another placement inside a group, then place the whole group on the page.

![Local group coordinates](../../site/media/gallery-containers-group-local-960.webp)

[Source](../../examples/gallery/containers/group-local.lay) · [Open in editor](https://muxkin.github.io/LayMesh/en/examples/gallery-containers-group-local.html)

<a id="group-nested"></a>

### Nested groups and scaling

Nest one group inside another, then scale and rotate the outer placement.

![Nested groups and scaling](../../site/media/gallery-containers-group-nested-960.webp)

[Source](../../examples/gallery/containers/group-nested.lay) · [Open in editor](https://muxkin.github.io/LayMesh/en/examples/gallery-containers-group-nested.html)

## Reuse

<a id="group-reuse"></a>

### Place one group twice

Place the same group at two sizes without changing its original definition.

![Place one group twice](../../site/media/gallery-containers-group-reuse-960.webp)

[Source](../../examples/gallery/containers/group-reuse.lay) · [Open in editor](https://muxkin.github.io/LayMesh/en/examples/gallery-containers-group-reuse.html)

<a id="module-import"></a>

### Local module component

Import a card function from a neighboring .lay module to create two independent placements.

![Local module component](../../site/media/gallery-containers-module-import-960.webp)

[Source](../../examples/gallery/containers/module-import.lay) · [Open in editor](https://muxkin.github.io/LayMesh/en/examples/gallery-containers-module-import.html)

[Gallery index](README.en.md)
