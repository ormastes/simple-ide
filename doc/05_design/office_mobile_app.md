# Detail Design: Simple Office Mobile App

**Date:** 2026-12-27

## 1. Core Data Structures

### 1.1 `bare_editor.spl`
- `BareCursor { line: i64, col: i64 }`
- `BareSelection { anchor_line: i64, anchor_col: i64, focus_line: i64, focus_col: i64 }`
- `BareUndoEntry { before_text: text, before_line: i64, before_col: i64, byte_cost: i64 }`
- `BareTextBuffer { title: text, file_path: text, content: text, cursor: BareCursor, selection: BareSelection, ime_preedit: text, ime_active: bool, modified: bool, revision: i64 }`
- `BareTextEditor { buffer: BareTextBuffer, undo_stack: [BareUndoEntry], redo_stack: [BareUndoEntry], undo_max_depth: i64, undo_max_bytes: i64, undo_bytes: i64 }`

### 1.2 `feature_manifest.spl`
- `enum FeatureLoadPolicy`: `DynSmf`, `LazyAotCapsule`
- `enum FeatureCategory`: `EditorCore`, `WordWriter`, `Codec`, `SheetsCalc`, `SlidesImpress`, `Productivity`
- `struct FeatureManifest`: `id`, `title`, `category`, `file_extensions: [text]`, `trigger_commands: [text]`, `dependencies: [text]`, `estimated_kb: i64`, `smf_artifact: text`, `allow_ios_aot: bool`, `allow_android_dynsmf: bool`
- `resolve_load_order(catalog, target_id) -> Result<[text], text>`: DFS post-order with `visiting` set (cycle detection) and missing-dep error reporting.

### 1.3 `feature_loader.spl`
- `enum FeatureState`: `Dormant`, `Loading`, `Loaded`, `Unloading`, `Unloaded`, `Failed`
- `enum FeatureLoadMode`: `DynSmfOnDemand`, `LazyCapsuleAot`
- `struct FeatureSlot`: `manifest`, `state`, `mode`, `load_seq: i64`, `last_used_seq: i64`, `dirty: bool`, `error_message: text`
- `struct FeatureLoadReceipt`: `feature_id`, `loaded_ids: [text]`, `mode`, `total_loaded_count: i64`, `estimated_loaded_kb: i64`
- `class DynamicFeatureLoader`:
  - `new(platform, preferred_mode, catalog)`
  - `load(feature_id) -> Result<FeatureLoadReceipt, text>`
  - `load_for_command(cmd) -> Result<FeatureLoadReceipt?, text>` (returns `Ok(None)` when command is bare)
  - `load_for_file(path) -> Result<FeatureLoadReceipt?, text>` (returns `Ok(None)` for `.txt` / plain files)
  - `unload(feature_id, force: bool) -> Result<i64, text>`
  - `handle_memory_pressure(target_kb: i64) -> [text]` (returns evicted IDs, skips dirty features)
  - `register_handler(feature_id, handler_name)` / `dispatch_loaded(feature_id, command, doc_text) -> Result<text, text>`

### 1.4 `layout.spl`
- `enum MobileFormFactorPreset`: `Auto`, `PhonePortrait`, `PhoneLandscape`, `TabletPortrait`, `TabletLandscape`
- `struct MobileSafeInsets`: `top: i32`, `bottom: i32`, `left: i32`, `right: i32`, `ime_bottom: i32`
- `struct OfficeMobileLayoutSpec`: device class (`"phone"`/`"tablet"`), size classes (`"compact"`/`"regular"`/`"expanded"`), orientation, `nav_pattern` (`"bottom"`/`"rail"`/`"sidebar"`), `nav_width`, `two_pane`, `list_detail_mode`, `show_outline_pane`, `show_inspector_pane`, `show_feature_toolbar`, `show_ime_strip`, `touch_target_min_px`, `density_spacing_px`, `editor_width`, `editor_height`, `theme_name`, `content_well_opaque`, `content_well_blur_px`

### 1.5 `tauri_host.spl`
- `enum MobileBackendKind`: `TauriWebView` (default), `PureSimpleVulkan`, `PureSimpleMetal`, `SoftwareCpu`
- `struct TauriMobileConfig`: `backend`, `platform`, `theme_name`, `form_factor`, `width`, `height`, `scale_permille`, `tauri_protocol`, `ipc_version`
- `struct TauriMobileEvent`: `kind`, `payload`, `arg1`, `arg2`, `width`, `height`, `insets`
- `tauri_render_envelope_json(...)` & `parse_tauri_mobile_event(raw_json_or_cmd)` & `generate_mobile_theme_css(theme, touch_min_px, insets)`

### 1.6 `app.spl`
- `class OfficeMobileApp`:
  - `new_phone(platform) -> OfficeMobileApp` (`390x844`, `TauriWebView`, bare mode)
  - `new_tablet(platform) -> OfficeMobileApp` (`820x1180`, `TauriWebView`, bare mode)
  - `new_with_config(cfg) -> OfficeMobileApp`
  - Editing: `type_text`, `backspace`, `set_cursor`, `ime_compose`, `ime_commit`, `ime_cancel`, `undo`, `redo`
  - Files & Features: `open_file(path, content)`, `invoke_command(cmd)`, `unload_feature(id, force)`, `on_memory_warning(target_kb)`
  - Layout & Lifecycle: `resize(width, height)`, `set_safe_insets(insets)`, `set_theme(theme)`, `navigate_back()`, `switch_tab(tab)`, `suspend()`, `resume()`, `save_state()`
  - Rendering: `current_layout()`, `render_tauri_ipc_json()`, `handle_tauri_event(raw)`

### 1.7 `dynsmf_manifest.spl` (Phase 2)
- `struct DynSmfArtifactEntry`: `feature_id`, `smf_path`, `abi_version` (`1`), `max_kb`, `android_dynsmf`, `ios_aot_capsule`, `dependencies: [text]`
- `build_dynsmf_manifest(catalog)` / `render_dynsmf_manifest_sdn(entries)` / `validate_dynsmf_manifest(entries) -> Result<i64, text>`

### 1.8 Phase 2 Interactive Shell & IPC
- `layout.spl`: `FeatureDrawerItem`, `RecentDocItem`, `build_mobile_ui_html_full(...)` rendering Feature Loader Drawer (`active_tab == "features"`), Files/Recent pane (`active_tab == "files"` or Tablet `two_pane`), and contextual output panel / Inspector.
- `tauri_host.spl`: adds `feature_load`, `save_file`, `new_doc`, `dismiss_panel`, `quit` event types and `active_tab`, `store_mode`, `modified` fields on the render JSON envelope.
- `main.spl`: `--ipc` runs the live stdin/stdout JSON event loop (`rt_stdin_read_line()` -> `handle_tauri_event` -> render JSON envelope).
- `platform/mobile/tauri/src-tauri/`: Rust Tauri 2.0 shell (`engine.rs`, `lib.rs`, `main.rs`) around the AOT engine `src/office/pocket`; `pocket_step(state, message)` returns the next state and the reply, so each event's memory is released at once.

## 2. Error Handling Rules

- Missing feature ID -> `Err("unknown feature: ...")`
- Dependency cycle -> `Err("dependency cycle detected involving: ...")`
- Missing dependency -> `Err("missing dependency: ...")`
- iOS `DynSmfOnDemand` request -> `Err("store policy violation: DynSmfOnDemand is not permitted on iOS; use LazyCapsuleAot")`
- Unloading feature with active dependents -> `Err("cannot unload '...': required by active feature '...'")`
- Unloading dirty feature with `force = false` -> `Err("cannot unload '...': unsaved state")`
- Non-positive resize dimensions -> clamped to `>= 1`
