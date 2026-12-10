# LayMesh Desktop (`laymesh-desktop`)

Optional native Tauri v2 desktop studio and dual-monitor presentation client for [LayMesh](https://muxkin.github.io/LayMesh/).

## Install

```bash
pip install "laymesh[desktop]"
# or directly:
pip install laymesh-desktop
```

## Launch

```bash
laymesh-desktop                # launch Welcome Hub / last workspace
laymesh-desktop deck.lmpk      # open a .lmpk package, .lay, .laydoc, or folder
laymesh desktop deck.lmpk      # via the main laymesh CLI
```

From Python / Jupyter:

```python
import laymesh
laymesh.open_desktop("deck.lmpk")
```

## Register Start Menu / Desktop Shortcuts & App Icon

Because PEP 427 wheels do not execute arbitrary post-install scripts during `pip install`, register OS shortcuts explicitly with one command (no administrator rights required):

```bash
# Windows (Start Menu + Desktop), Linux (~/.local/share/applications), macOS (~/Applications)
laymesh-desktop --install-shortcut

# Windows: also register .lmpk / .lay / .laydoc per-user file associations
laymesh-desktop --install-shortcut --register-files

# Check or remove shortcuts
laymesh-desktop --shortcut-status
laymesh-desktop --uninstall-shortcut
```
