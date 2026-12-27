# Feature Requirements: Simple Office Mobile App

**Date:** 2026-12-27
**Status:** Finalized (per user `/goal` directive)
**Scope:** `ormastes/simple-ide` (`src/office/mobile/`) + `ormastes/simple` (`src/app/ui.tauri/`)

## Requirements Table

| ID | Title | Priority | Acceptance Summary |
|----|-------|----------|--------------------|
| `REQ-MOB-001` | Tauri 2.0 Default Backend | Must | `TauriWebView` is the default mobile GUI backend in `TauriMobileConfig`, `mobile.sdn`, and `platform/mobile/tauri/tauri.conf.json`. Pure-Simple Vulkan/Metal/SoftwareCpu remain selectable fallback kinds. |
| `REQ-MOB-002` | Phone Form-Factor Layout | Must | Width `< 600` (portrait) uses single-pane full-bleed opaque editor with bottom bar (or IME accessory strip when keyboard inset `> 0`) and Back stack. Short landscape (`height < 480`, `width >= 392`) switches to compact `72u` left rail to maximize writing height. |
| `REQ-MOB-003` | Tablet Form-Factor Layout | Must | Width `600..839` uses `72u` rail with single-pane editor + drawer toggle. Width `840..959` with two panes uses `72u` rail + `list_detail` two-pane. Width `>= 960` uses `240u` collapsible sidebar + two-pane workspace + optional inspector when rich feature is loaded. |
| `REQ-MOB-004` | Live Rotation & Split-Screen Adaptation | Must | `resize(width, height)` and `UIEvent.Resize(w, h)` dynamically recompute form factor, nav pattern, and viewport dimensions while preserving document text, cursor, selection, undo history, dirty state, and loaded features. |
| `REQ-MOB-005` | Cold-Start Bare Text Editor | Must | On launch (and when opening `.txt` files), `loaded_feature_count() == 0` and `is_bare_mode() == true`. Core mobile modules have zero static imports of `word`, `sheets`, `slides`, `mail`, `planner`, `notes`, `database`, `publisher`, `odf_ooxml`, or `pptx_export`. |
| `REQ-MOB-006` | Declarative Feature Catalog | Must | `feature_manifest.spl` declares metadata-only manifests for 10 loadable Office features with stable IDs, categories, file extensions, trigger commands, dependencies, estimated KB footprint, SMF artifact paths, and per-platform policy flags (`allow_ios_aot`, `allow_android_dynsmf`). |
| `REQ-MOB-007` | On-Demand Dynamic Feature Loading | Must | Commands and file extensions resolve dependencies in topological order, reject cycles/missing deps, transition `Dormant -> Loading -> Loaded`, and load only required features. Plain text edits and `.txt` opens trigger zero loads. |
| `REQ-MOB-008` | State-Preserving Bare-to-Rich Upgrade | Must | Dynamically loading a feature (e.g., `word.bold` -> `office.word.rich_text`) preserves exact buffer text, cursor line/col, modified flag, and undo depth. |
| `REQ-MOB-009` | Dual-Backend Store-Compliant Dynamic Loading | Must | Android/Desktop support `DynSmfOnDemand` (dynamic `.smf` loading) and `LazyCapsuleAot`. iOS strictly enforces `LazyCapsuleAot` and rejects downloadable `DynSmfOnDemand` code per App Store policy (`embedded_runtime.spl`). |
| `REQ-MOB-010` | Unload & Memory-Pressure Eviction | Must | Explicit `unload(id, force)` refuses if live dependents exist or dirty state would be lost without `force`. `handle_memory_pressure(target_kb)` LRU-evicts clean loaded features while keeping the bare editor intact. |
| `REQ-MOB-011` | Mobile Lifecycle & Tauri 2.0 IPC Contract | Must | `OfficeMobileApp` and `TauriMobileHost` implement `suspend()`, `resume()`, `save_state()`, versioned render IPC JSON envelopes (`render`, `backend`, `form_factor`, `nav`, `loaded_features`, `html`, `css`, `semantic`), and deterministic event parsing for text, IME, command, open_file, resize, safe_insets, theme_change, feature_unload, memory_warning, lifecycle, and back. |
| `REQ-MOB-012` | Visual Guide & Touch Compliance | Must | Chrome honors `gui_guide.md` Golden Material Layering Law: translucent `liquid_*`/`aqua_*` glass strictly on floating chrome; primary `--app-content-well` is `>= 97-100%` opaque with `0px` blur; touch target floor is `44pt` (iOS/iPadOS) and `48dp` (Android); CSS honors `env(safe-area-inset-*)`. |
