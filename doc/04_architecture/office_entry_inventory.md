# Office entries, artifacts and modes

Baseline: `simple-ide` `fe42e74`, 2026-12-29. Wave 0 of the Office binary and
format consolidation. Update a row in the change that moves its entry.

## Entries

| Entry (`src/`) | Artifact | Channel | Modes today | Goes to |
|---|---|---|---|---|
| `office/mod.spl` | `simple-office` | release SPK (source), native release job | every suite command below | compatibility adapter |
| `office_cli/main.spl` | `office`; the one program in `Simple Office.app`, also started by its `simple-calc`, `simple-word`, `simple-slides`, `simple-mail` and `simple-planner` commands | cached executable that `bin/office` of the SDK looks for | `calc` itself, everything else through the suite | compatibility adapter |
| `office/desktop/main.spl` | none; the Mac app now packs `office_cli/main.spl` | `simple run` during development | one window, six apps, launcher and counter | GUI adapter of each product |
| `office/pocket/main.spl` | `com.simple.office` (AAB, APK, IPA) | store manifest `packages/simple-office/mobile.sdn` | library inside the Tauri shell; its stdin loop is a test driver | the one mobile entry |
| `office/mobile/main.spl` | none | listed in `packages/simple-office/package.sdn` | older prototype | dev only |
| `test/03_system/app/office/md_wysiwyg_gui.spl`, `md_wysiwyg_ppm.spl` | none | none | Markdown preview, image probe | tests (moved in Wave 2) |

The SDK keeps a frozen copy under `src/app/office` and `src/app/office_cli`;
change the code here, not there. The two entries `office` and `simple-office`
contain the same engines, so installing both installs every app twice.

Native baseline on macOS arm64 (`office_cli/main.spl`, before the Calc mode change):
31.6 MB, links only `libSystem`, first Calc frame in under 10 ms with 7.5 MB resident.
A native build needs `src/runtime` in the SDK checkout and `std.linalg.dense`;
`std.linalg` pulls in PyTorch symbols and fails to link.

## Commands of the suite

| Group | Commands | Release, or test |
|---|---|---|
| Apps | `launcher`, `word`, `writer`, `sheets`, `calc`, `slides`, `mail`, `planner`, `counter` | release. Without a flag they print a summary; `--gui` draws one frame; `--gui-native` opens the window |
| Calc | see [the Calc modes](../07_guide/app/ide_office_plugin_suite.md) | release |
| Files | `open`, `convert`, `render`, `toc`, `merge`, `mail-merge`, `sort-sheet`, `find`, `find-sheet`, `stats`, `chart`, `pivot` | release |
| Edits | `edit-sheet`, `md-edit`, `sheet-edit`, `slide-edit` | release |
| ERP | `erp-to-sheet`, `erp-invoice` | release |
| Samples | `notes-demo`, `db-demo`, `report-demo`, `publisher-demo`, `sheet-gui*`, `chart-gui`, `pivot-gui`, `slides-gui*` | test. Not in the suite: `test/03_system/app/office/office_demos.spl` |

## Format routes

| Route | Reads | Writes |
|---|---|---|
| Desktop window | see [desktop guide](../07_guide/app/office/desktop.md) | same guide |
| Calc `sheet_io` | csv, ods, xlsx | csv, ods, xlsx, fods |
| `office convert word` | docx, odt, md, txt | docx, odt, fodt, md, html, txt |
| `office convert sheets` | xlsx, ods, fods, swbk, csv, txt | xlsx, ods, fods, swbk, csv, txt (as CSV) |
| `office convert slides` | pptx, deck, md, txt | pptx, deck, md, txt (as a text deck) |
| Pocket import | docx as Markdown, xlsx as CSV, csv, md, slides | see [mobile guide](../07_guide/app/office_mobile_app.md) |

`src/office/file_types.spl` says which app opens a file and what the desktop saves.
The desktop window, `office convert` and Pocket read a file's type through it.
`office convert` refuses other types, uses the suite's atomic save, and prints what
the new type cannot hold. A name without an extension is plain text. Calc
`sheet_io` still has its own check.

## To retire in Wave 6

Seven source snapshots with no importer: `office_api.spl.pre-erp`,
`mod.spl.pre-erp`, `erp_bridge.spl.pre-erp`, `odf_ooxml.spl.pre-comments`,
`odf_ooxml.spl.pre-styles`, `file_formats.spl.pre-comments`,
`word/html_render.spl.pre-comments`.
