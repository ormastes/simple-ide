# Simple Office Mobile App Guide

The app for Google Play and the App Store is `src/office/pocket` (engine) in
`platform/mobile/tauri` (shell): documents, sheets with formulas and slides,
Word and Excel import and export, offline, saved on every edit. How to build,
test and sign it: [platform/mobile/tauri/README.md](../../../platform/mobile/tauri/README.md).

The rest of this page describes the earlier prototype in `src/office/mobile`.
It is not part of the store app; its on-demand `.smf` loading is not allowed
there.

Simple Office ships a mobile-first application built on **Tauri 2.0 backed Simple GUI** (`TauriWebView` default) with dedicated **Phone** and **Tablet** adaptive layouts. It launches strictly as a **lightweight bare text editor** (`0` heavy office features loaded) and dynamically loads rich capabilities only when needed.

## Key Properties

- **Default Backend:** Tauri 2.0 (`TauriWebView`) over `app://` custom-scheme IPC (`packages/simple-office/mobile.sdn`).
- **Phone (`< 600` width):** Portrait bottom navigation bar (`48dp` Android / `44pt` iOS touch targets), automatic IME accessory strip when keyboard is open, and `72u` compact left rail in short landscape (`height < 480`).
- **Tablet (`>= 600` width):** Portrait `72u` rail with spacious single-pane editor; Landscape `840..959` uses `72u` rail + two-pane `list_detail`; Landscape `>= 960` uses `240u` collapsible sidebar + two-pane workspace + optional inspector when rich features are active.
- **Bare-Text Cold Start:** Opens plain text / `.txt` files with `loaded_feature_count() == 0` and zero static imports of `word`, `sheets`, `slides`, `mail`, `planner`, or document codecs.
- **Dynamic Feature Loading:** Commands (`word.bold`, `word.insert_table`, `find`, `office.export_docx`, etc.) and rich file extensions (`.docx`, `.odt`, `.xlsx`, `.ods`, `.pptx`) resolve dependencies in topological order and load on demand without losing edits or cursor position.
- **Store Compliance:** Android supports `DynSmfOnDemand` (`.smf`) and `LazyCapsuleAot`. iOS strictly enforces `LazyCapsuleAot` (dormant AOT capsules, zero downloadable code, zero JIT, zero subprocess spawning).
- **Golden Material Layering Law:** Translucent `liquid_*` / `aqua_*` chrome on navigation bars and drawers; primary editor well (`--app-content-well`) is always `100%` opaque with `0px` backdrop blur.

## Entrypoints & CLI Probe

```bash
# Phone portrait bare editor probe (Tauri 2.0 IPC JSON)
simple run src/office/mobile/main.spl -- --target android --form-factor phone --probe

# Tablet landscape probe
simple run src/office/mobile/main.spl -- --target ios --form-factor tablet --width 1180 --height 820 --theme liquid_dark --probe

# Live interactive Tauri 2.0 IPC session (stdin JSON events -> stdout render envelopes)
office_mobile_main --target android --form-factor phone --ipc
```

## Module Layout

- `src/office/mobile/bare_editor.spl` — plain-text editor, IME composition, bounded undo/redo
- `src/office/mobile/feature_manifest.spl` — 10-feature catalog and dependency graph resolver
- `src/office/mobile/dynsmf_manifest.spl` — SDN DynSMF artifact manifest & validator
- `src/office/mobile/feature_loader.spl` — dynamic loader, store policy gate, LRU eviction
- `src/office/mobile/layout.spl` — Phone/Tablet adaptive layout, Feature Drawer, Files pane & HTML/CSS builder
- `src/office/mobile/tauri_host.spl` — default Tauri 2.0 IPC envelope & lifecycle host
- `src/office/mobile/app.spl` — main `OfficeMobileApp` controller
- `src/office/mobile/feature_bridge.spl` — isolated on-demand handler registration bridge
- `src/office/mobile/main.spl` — mobile CLI/host entrypoint (`--probe` & `--ipc`)
- `packages/simple-office/mobile.sdn` — Android/iOS mobile package manifest
- `platform/mobile/tauri/` — the store app; it links `src/office/pocket`, not this prototype
