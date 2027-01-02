# 3D scenes in the IDE window

`simple ide --gui part.scene.sdn` shows the scene in 3D. Files with that ending come from `partdown build --out part.scene.sdn` or are written by hand; the format is the one of `simple model3d`.

To open a Partdown source directly, set `SIMPLE_PARTDOWN` to the absolute path of the trusted Engineering workbench executable before starting the IDE. Open a `.partdown.sdn`, `.part` or `.asm` file. The IDE calls `partdown build` on the saved file when opening or reloading. It waits up to 30 seconds and discards the private scene file. Ctrl+T edits the original source. Save before switching back. Leave the variable unset to keep these extensions in the text editor.

| Input | Effect |
|---|---|
| drag, arrow keys | turn |
| wheel, `+`, `-` | zoom |
| click | select a node and name it in the status bar |
| `W`, `H`, `I`, `A` | wider selection, hide, isolate, show all |
| `1` to `7`, `F` | standard views, fit |
| `S` | shading on or off |
| `X`, `Y`, `Z`, then `[`, `]`, `C` | section, move it, remove it |
| `R` | read the file again after a new build |
| Ctrl+T | the text of the scene, and back |

The view never changes the file. A file that no longer reads keeps the last good picture and says so. A scene that cannot be shown opens as text.

Terminal and HTML shells show the text. Partdown sources are edited as text; build them again and press `R`.
