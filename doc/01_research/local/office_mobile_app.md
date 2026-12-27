# Local Research: Simple Office Mobile App (Tauri 2.0, Tablet/Phone, Bare-Text Dynamic Loading)

**Date:** 2026-12-27
**Repository:** `ormastes/simple-ide` (product owner for `src/office/`, `src/ide/`, `src/office_cli/`)
**SDK Baseline:** `ormastes/simple` (`release/1.0.0`)

## 1. Existing Simple Office Suite Modules (`src/office/`)

Inspected in `C:\dev\simple-ide\src\office\`:

- **Entrypoint:** `src/office/mod.spl` (1861 lines) statically imports Word, Sheets, Slides, Mail, Planner, Notes, Database, Publisher, `odf_ooxml`, `odf_export`, `pptx_export`, `gui`, `gui_native_host`, `interactive`, and `access_server`. This monolithic import closure is far too heavy for a mobile cold start.
- **Word/Writer:** `src/office/word/word_app.spl` (`WordApp`, `WORD_DEFAULT_UNDO_MAX_DEPTH = 100`, `WORD_DEFAULT_UNDO_MAX_BYTES = 65536`), `edit_ops.spl`, `toolbar.spl`, `sidebar.spl`, `render.spl`, `html_render.spl`, `table_ops.spl`, `toc.spl`, `footnotes.spl`, `mail_merge.spl`, `mail_merge_ui.spl`, `page_setup.spl`, `bibliography.spl`, `protection.spl`.
- **Launcher:** `src/office/launcher.spl` builds a fixed 2x3 desktop card grid using `common.ui.widget`, `common.ui.builder`, `common.ui.ios.builder.{navigation_bar, card}`, and `common.ui.app_icon_registry`.
- **Plugin Registration:** `src/office/plugins.spl` registers `office-word`, `office-ppt`, and `office-excel` as separate `PluginEntry` records layered over `std.editor.extensions.builtin.index.builtin_manifest_providers()`.
- **Other Office Capsules:** `src/office/sheets/`, `src/office/slides/`, `src/office/mail/`, `src/office/planner/`, `src/office/notes/`, `src/office/database/`, `src/office/publisher/`, plus `src/office/md_wysiwyg.spl`, `src/office/math_editor.spl`.

## 2. Existing SDK Infrastructure (`ormastes/simple` `release/1.0.0`)

- **Tauri 2.0 Backend:** `src/app/ui.tauri/backend.spl` (`TauriBackend`) and `src/app/ui.tauri/app.spl` (`TauriApp`):
  - Implements `RenderBackend` using `common.ui.web_render_api` (`WEB_RENDER_TARGET_TAURI`) and `app.ui.ipc.protocol`.
  - Already has `new_mobile(port)`, `new_android(port)`, `new_ios(port)`, `new_mobile_with_policy(port, policy)`, `touch_supported`, and `platform_hint`.
  - **Gap discovered:** `viewport_width()` and `viewport_height()` were hardcoded to `1280` / `720`, and `UIEvent.Resize(w, h)` did not update backend viewport dimensions before re-rendering.
- **Responsive Form Factor & Scaffolds:**
  - `src/lib/common/ui/profile.spl`: Material-aligned breakpoints `default_breakpoints()` (`600` / `840` width) and `height_breakpoints()` (`480` / `900` height).
  - `src/lib/common/ui/form_factor.spl`: `DeviceClass` (`Phone`, `Tablet`, `Desktop`), `FormFactorProfile`, `detect_device_class(platform, touch, shortest_side)` (shortest side `>= 600` => `Tablet`, else `Phone`), `min_touch_target()` (`44pt` Apple iOS/iPadOS, `48dp` Android/other touch, `32px` desktop), `density_spacing()` (`8` Phone, `12` Tablet, `8` Desktop).
  - `src/lib/common/ui/adaptive_scaffold.spl`: Single authoritative layout policy (`ADAPTIVE_NAV_RAIL_WIDTH = 72`, `ADAPTIVE_NAV_SIDEBAR_WIDTH = 240`, `ADAPTIVE_LIST_MIN_WIDTH = 264`, `ADAPTIVE_SPLIT_SEP_WIDTH = 16`, `ADAPTIVE_DETAIL_MIN_WIDTH = 440`, `ADAPTIVE_TWO_PANE_MIN_WIDTH = 720`, `ADAPTIVE_COMPACT_CONTENT_MIN_WIDTH = 320`, `ADAPTIVE_TWO_PANE_MIN_HEIGHT = 480`).
- **Embedded Runtime & Mobile A2UI Host:**
  - `src/lib/common/ui/embedded_runtime.spl`: `EMBEDDED_RUNTIME_ABI_VERSION = 1`, `EmbeddedExecutionMode` (`SubprocessInterpreter`, `InProcessInterpreter`, `AotCompiled`, `WasmInterpreter`), `MobilePlatformTarget` (`Android`, `Ios`, `Desktop`, `SimpleOs`), `MobileGuiBackendKind` (`TauriWebView`, `PureSimpleVulkan`, `PureSimpleMetal`, `PureSimpleWasm`, `SoftwareCpu`), `EmbeddedApplication` trait.
  - `src/lib/common/ui/mobile_a2ui_host.spl`: Pure zero-I/O adaptive A2UI host delegating directly to `adaptive_scaffold`.
- **Mobile Packager & CLI:**
  - `src/app/package/mobile_cli.spl` and `src/lib/nogc_sync_mut/package/mobile/{manifest,planner,android_adapter,ios_adapter,validator}.spl`.
  - Strict defaults: Android `target_sdk = 36`, `ndk_major = 28`, `page_size_16kb = true`; iOS `deployment_target = "14.0"`, `xcode_major = 26`, `runtime.execution = "aot"`, `jit_enabled = false`, `subprocess_fallback = false`.
- **Dynamic SMF Loading:**
  - `src/os/smf/smf_dynlib.spl` and `src/os/posix/dynlib.spl` provide `dlopen`/`dlsym`/`dlclose` and SMF dynamic loading for Android/desktop hosts.
- **Tauri 2.0 Mobile Shell Plan:**
  - `doc/03_plan/platform/mobile/tauri2_mobile_production_plan.md` establishes `app://` custom scheme IPC, lifecycle focus/resume idempotent re-render (`resize_shell_message`), and the iOS App Store rule prohibiting downloadable executable code and subprocess spawning.
- **GUI & Icon Standards:**
  - `doc/07_guide/ui/gui_guide.md`: Golden Material Layering Law — translucent glass (`liquid_*` / `aqua_*`) strictly on floating chrome; primary editor content well (`--app-content-well`) must be `>= 97-100%` opaque with `0px` backdrop blur.
  - `doc/07_guide/ui/icon_guide.md`: `82%` keyline grid, integer stroke snapping at `16/20/24 px`, WCAG AAA focal contrast (`>= 7.0:1`), patent-clean glyphs.

## 3. Key Architectural Gaps Closed by This Work

1. There is no mobile-specific Office entrypoint under `src/office/mobile/` in `ormastes/simple-ide`.
2. `src/office/mod.spl` eagerly pulls in the entire suite instead of launching as a lightweight bare text editor and dynamically loading features on demand.
3. `src/app/ui.tauri/backend.spl` and `app.spl` lacked dynamic `set_viewport` / `new_phone` / `new_tablet` / `form_factor_profile` support needed for live mobile rotation and split-screen adaptation.
4. No `packages/simple-office/mobile.sdn` manifest or `platform/mobile/tauri/tauri.conf.json` existed in `ormastes/simple-ide`.
