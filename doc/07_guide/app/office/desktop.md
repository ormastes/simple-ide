# Simple Office desktop

Word, Sheets, Slides, Mail and Planner in one native window.

```bash
SIMPLE_GUI=1 simple run src/office/desktop/main.spl                  # launcher
SIMPLE_GUI=1 simple run src/office/desktop/main.spl sheets budget.xlsx
```

| Option | Effect |
|---|---|
| `--backend metal` / `software` | Renderer. The default is Metal on macOS, software elsewhere. Without a Metal device the app draws on the CPU. |
| `--ui-access-port N` | Control port on 127.0.0.1 for tests: `/api/test/ready`, `/api/test/ui/{snapshot,hits,click,drag,move,scroll,type,key,command,capture,quit}` |
| `--capture-png FILE` | Save the first frame |

`SIMPLE_GUI_BACKEND` sets the renderer too. The window needs
`build/sffi/libspl_winit.dylib`; Metal needs `build/sffi/libspl_metal.dylib`.

## Files

| App | Opens and saves | Not kept in the file |
|---|---|---|
| Word | docx, odt, md, txt; saves html | see the save prompt; it lists what a format drops |
| Sheets | xlsx, ods, csv, swbk | charts, cell alignment |
| Slides | pptx, deck | see the save prompt |
| Mail | mbox | Send files the message in Outbox. No mail account can be set up yet, so nothing is sent. |
| Planner | splan | |

## Code

`src/office/desktop/` holds the app. `state` is the document state and undo,
`commands` runs every menu and shortcut command, `input` handles mouse and
keys, `render` paints a frame through the `view_*` files, and `ui` is the
drawing toolkit on Engine2D. `src/office/gui_native_host.spl` owns the window
and the control port. Web preview (Cmd P) renders the document's HTML with the
Simple web engine.

A control registers its hit box where it is painted, so a new button needs one
`ui.hit("cmd:<name>", ...)` and one branch in `run_command`.

`text.len()` counts characters, while `slice` and `index_of` use bytes. Bound a
slice with `byte_len()`, or Korean text loses its end.

Tests: `test/02_integration/app/office/office_desktop_workflows_spec.spl` drives
each app through clicks and keys and reads its files back.
