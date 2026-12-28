# Architecture: Simple Office Mobile App (MDSOC, Tauri 2.0, Bare-Text Dynamic Loading)

**Date:** 2026-12-27
**Repos:** `ormastes/simple-ide` (product) + `ormastes/simple` (`src/app/ui.tauri/`)

## 1. High-Level Architecture

```mermaid
flowchart TD
    Shell["Tauri 2.0 Mobile Shell (Android WebView / iOS WKWebView)"] -->|"app:// IPC events (touch, IME, resize, lifecycle)"| Host["TauriMobileHost (src/office/mobile/tauri_host.spl)"]
    Host -->|"render IPC JSON + liquid/aqua CSS + semantic"| Shell
    Host --> App["OfficeMobileApp (src/office/mobile/app.spl)"]
    App --> Editor["BareTextEditor (src/office/mobile/bare_editor.spl)"]
    App --> Layout["OfficeMobileLayout (src/office/mobile/layout.spl)"]
    App --> Loader["DynamicFeatureLoader (src/office/mobile/feature_loader.spl)"]
    Loader --> Manifest["FeatureManifest Catalog (src/office/mobile/feature_manifest.spl)"]
    Loader -.->|"Android/Desktop: DynSmfOnDemand (.smf)"| DynSmf["SMF Dynamic Feature Capsules"]
    Loader -.->|"iOS: LazyCapsuleAot (Store Compliant)"| AotCaps["Dormant AOT Feature Capsules"]
    Bridge["feature_bridge.spl (isolated, never imported by core)"] -.->|"Registers handlers on demand"| Loader
    Bridge --> Heavy["Heavy Office Modules (word, sheets, slides, codecs, mail, planner)"]
```

## 2. Strict Import-Closure Firewall

The core mobile runtime (`src/office/mobile/{bare_editor,feature_manifest,feature_loader,layout,tauri_host,app,main}.spl`) MUST NOT statically import any of:

- `app.office.word.*` / `office.word.*`
- `app.office.sheets.*` / `office.sheets.*`
- `app.office.slides.*` / `office.slides.*`
- `app.office.mail.*` / `office.mail.*`
- `app.office.planner.*` / `office.planner.*`
- `app.office.notes.*` / `office.notes.*`
- `app.office.database.*` / `office.database.*`
- `app.office.publisher.*` / `office.publisher.*`
- `app.office.odf_ooxml` / `office.odf_ooxml`
- `app.office.pptx_export` / `office.pptx_export`
- `app.office.mobile.feature_bridge` / `office.mobile.feature_bridge`

All feature integration crosses `DynamicFeatureLoader` via metadata records, topological dependency resolution, and explicitly registered dispatch handlers in `feature_bridge.spl`.

## 3. Module Responsibilities (MDSOC)

| Module | Concern | Depends On |
|--------|---------|------------|
| `src/office/mobile/bare_editor.spl` | Plain-text buffer, cursor, selection, IME composition, bounded undo/redo | Pure Simple std types only |
| `src/office/mobile/feature_manifest.spl` | Declarative metadata catalog (10 features), trigger index, topological DFS with cycle check | Pure Simple std types only |
| `src/office/mobile/dynsmf_manifest.spl` | Versioned SDN DynSMF artifact manifest builder, serializer, and validator (`abi_version = 1`) | `feature_manifest` |
| `src/office/mobile/feature_loader.spl` | State machine (`Dormant`/`Loading`/`Loaded`/`Unloading`/`Unloaded`/`Failed`), store policy gate (`DynSmfOnDemand` vs `LazyCapsuleAot`), LRU memory eviction, handler dispatch | `feature_manifest` |
| `src/office/mobile/layout.spl` | Phone/Tablet breakpoints (`600/840` W, `480/900` H), safe-area & IME insets, nav pattern (`bottom`/`rail`/`sidebar`), Feature Loader Drawer, Files/Recent list, contextual output panel, Golden Material Layering Law HTML/CSS generation | Pure Simple std types only |
| `src/office/mobile/tauri_host.spl` | Default Tauri 2.0 backend config, render IPC JSON envelope (`active_tab`, `store_mode`, `modified`), pipe + JSON event parser (`feature_load`, `save_file`, `new_doc`, `dismiss_panel`, `quit`), suspend/resume snapshot contract | `layout` |
| `src/office/mobile/app.spl` | Coordinator owning `BareTextEditor`, `DynamicFeatureLoader`, `TauriMobileHost`, Back stack, active tab, recent docs, contextual panel, live resize reflow | `bare_editor`, `feature_manifest`, `feature_loader`, `layout`, `tauri_host` |
| `src/office/mobile/feature_bridge.spl` | Isolated adapter registering concrete feature handlers (Word rich text, Tables, Outline, Find/Replace, Markdown, OOXML/ODF codec, Calc, Slides, Mail, Planner) | `feature_loader`, `feature_manifest` |
| `src/office/mobile/main.spl` | CLI/host entrypoint (`--target`, `--form-factor`, `--gui`, `--width`, `--height`, `--theme`, `--file`, `--probe`, `--ipc` live loop) | `app`, `tauri_host`, `layout`, `feature_loader` |
| `platform/mobile/tauri/` | Runnable Tauri 2.0 Rust + WebView shell (`dist/`, `src-tauri/src/{engine,lib,main}.rs`); it links the AOT engine `src/office/pocket` in process | Tauri 2.0 (`ipc_version = 1`) |

## 4. SDK Integration (`ormastes/simple` `release/1.0.0`)

`src/app/ui.tauri/backend.spl` and `src/app/ui.tauri/app.spl` receive additive, backwards-compatible viewport and form-factor support:

- `TauriBackend` stores `viewport_w: i32` and `viewport_h: i32` (desktop default `1280x720`; mobile default `390x844`; tablet constructor `820x1180`).
- `TauriBackend.new_phone(port, platform)` and `TauriBackend.new_tablet(port, platform)` construct touch-enabled backends with canonical starting viewports.
- `TauriBackend.set_viewport(width, height)` clamps dimensions to `>= 1` so `UIEvent.Resize(w, h)` updates rendered envelopes live.
- `TauriBackend.form_factor_profile(scale_permille)` delegates directly to `common.ui.form_factor.compute_form_factor`.

## 5. Platform Execution & Store Policy

| Platform | Default GUI Backend | Feature Loading Mode | Subprocess / JIT |
|----------|---------------------|----------------------|------------------|
| Android (`targetSdk 36`, `NDK 28`, `16 KB`) | `TauriWebView` (Tauri 2.0) | `DynSmfOnDemand` (or `LazyCapsuleAot`) | Disabled in release |
| iOS / iPadOS (`>= 14.0`, `Xcode 26`) | `TauriWebView` (Tauri 2.0 WKWebView) | `LazyCapsuleAot` ONLY (`DynSmfOnDemand` rejected) | Forbidden (`jit_enabled=false`, `subprocess_fallback=false`) |
| Desktop Host / Probe | `TauriWebView` (or `PureSimpleVulkan`/`PureSimpleMetal`/`SoftwareCpu`) | `DynSmfOnDemand` or `LazyCapsuleAot` | Development only |

## 6. Tauri 2.0 IPC Wire Contract (`ipc_version = 1`)

- **Simple -> WebView (`render` envelope):**
  `{"type":"render","ipc_version":1,"protocol":"app://","backend":"tauri2","platform":"android|ios|desktop","form_factor":"phone|tablet","nav":"bottom|rail|sidebar","two_pane":false,"bare_mode":true,"loaded_count":0,"loaded_kb":0,"loaded_features":[],"theme":"aqua_light","width":390,"height":844,"revision":0,"html":"...","css":"...","semantic":{...}}`
- **WebView -> Simple (events):**
  `text_input`, `ime_compose`, `ime_commit`, `ime_cancel`, `backspace`, `undo`, `redo`, `command`, `open_file`, `resize`, `safe_insets`, `theme_change`, `feature_unload`, `memory_warning`, `lifecycle_suspend`, `lifecycle_resume`, `back`, `tab`.
