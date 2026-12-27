# Simple Mobile GUI Apps Suite — Operator Manual

**Spec Source:** `test/03_system/app/mobile_gui/feature/mobile_apps_suite_spec.spl`
**Status:** Complete (`0 stubs`)
**Requirements Covered:** `REQ-SUITE-001`..`REQ-SUITE-008`, `NFR-SUITE-001`..`NFR-SUITE-004`

## Overview

The **Simple Mobile GUI Apps Suite** provides a unified Phone and Tablet
launcher and adaptive shell backed by **Tauri 2.0 Simple GUI** (`app://`
custom-scheme IPC v1). It registers all 12 Simple Studio mobile apps using a
strict lightweight import-closure firewall so the shell starts with zero heavy
feature modules resident in memory.

## Registered Mobile Apps (12)

| # | App ID | Role | Lazy Feature Loading |
|---|--------|------|----------------------|
| 1 | `office` | Bare text editor with on-demand Office capsules | Yes (`dyn_smf` / `lazy_aot_capsule`) |
| 2 | `ide` | Mobile workspace browser & code review shell | Yes |
| 3 | `editor` | Fast plain-text & source editor surface | Yes |
| 4 | `files` | File Vault browser (patent-clean layered tab icon) | Yes |
| 5 | `dashboard` | Build, runtime & telemetry summary | Yes |
| 6 | `llm_dashboard` | LLM session, quota & routing telemetry | Yes |
| 7 | `pdf_viewer` | Document & PDF reading viewport | Yes |
| 8 | `simple_viewer` | Lightweight asset & source viewer | Yes |
| 9 | `scm` | Source control status & diff viewer | Yes |
| 10 | `console` | Mobile command & log console | Yes |
| 11 | `test_runner` | Spec & verification runner dashboard | Yes |
| 12 | `game` | Interactive canvas & sandbox shell | Yes |

Every registered `MobileGuiAppSpec` provides a fixed-width `tui_badge` and a
Studio `color_family` token, and renders procedural vector icons via
`render_studio_app_icon_svg(app_id, theme_name, size_px)` with zero trademark
terms (no `"Finder"`, no `"traffic"` controls).

## Studio Themes & Material Layering

All 4 canonical themes from `doc/07_guide/ui/gui_guide.md` are supported:

| Theme | Family | `--app-content-well` (Opaque, `0px` Blur) | Chrome Backdrop |
|-------|--------|------------------------------------------|-----------------|
| `aqua_light` | Clearwater Studio | `#FFFFFF` | Satin glass (`20px` blur) |
| `aqua_dark` | Clearwater Studio | `#1E1E20` | Satin glass (`20px` blur) |
| `liquid_light` | Prism Hydro | `#FCFDFE` | Optical glass (`28px` blur) |
| `liquid_dark` | Prism Hydro | `#0D1322` | Optical glass (`28px` blur) |

Content wells remain strictly opaque (`opacity: 1`, `backdrop-filter: none`)
across all apps and viewports.

## Phone & Tablet Responsive Breakpoints

| Viewport | Device Class | Navigation Pattern | Panes | Touch Target Floor |
|----------|--------------|--------------------|-------|--------------------|
| `390x844` | `phone` (portrait) | `bottom` bar | Single-pane | `48dp` Android / `44pt` iOS |
| `844x390` | `phone` (landscape) | `rail` (`72px`) | Single-pane | `48dp` Android / `44pt` iOS |
| `820x1180` | `tablet` (portrait) | `rail` (`72px`) | Single-pane | `48dp` Android / `44pt` iOS |
| `1180x820` | `tablet` (landscape) | `sidebar` (`240px`) | `two_pane = true` | `48dp` Android / `44pt` iOS |

## Lazy Feature Loading & Memory Reclaim

1. `MobileAppSuite` boots in bare mode (`is_bare_mode() == true`, `loaded_feature_count() == 0`).
2. Platform store policy defaults to `dyn_smf` on Android (dynamic `.smf` modules) and `lazy_aot_capsule` on iOS (dormant AOT capsules).
3. Opening apps and calling `load_app_feature(...)` activates only the requested feature set.
4. Calling `unload_app_feature(...)` or receiving `on_memory_warning()` evicts loaded features cleanly and returns the suite to `0` loaded features.

## Tauri 2.0 IPC v1 Contract

- Protocol: `app://` custom scheme, `ipc_version = 1`.
- Output envelope: `render_tauri_ipc_json()` emits backend `"tauri2"`, active theme CSS, layout metadata, launcher app registry, and active app state.
- Input events: `handle_tauri_event(raw)` parses pipe and JSON events (including UTF-8 BOM-prefixed JSON) for `open_app`, `return_to_launcher`, `tab`, `select_item`, `load_app_feature`, `unload_app_feature`, `memory_warning`, `resize`, and `theme_change`.

## Strict Import-Closure Firewall

Core suite modules (`src/mobile_gui/{app_registry,adaptive_shell,suite_app,main}.spl`)
are statically scanned in CI and SPipe tests to verify zero imports of:
`office.word.`, `office.sheets.`, `office.odf_ooxml`, `ide.main`,
`editor.editor_controller`, `std.io_runtime`, and `feature_bridge`, plus zero
direct `rt_env_get`, `rt_process_run`, or `rt_process_run_timeout` calls.

## Visual Proof Gallery

**Carbon (`pro`) Final Sign-Off:** **`VERDICT: PASS`** (`Average 9.51 / 10`, `0 P0 / 0 P1` defects, scores `9.3–9.6 / 10` across all 8 criteria; row-1 `liquid_dark` badge contrast `11.90:1` AAA, `aqua_light` badge contrast `7.69–7.71:1` AAA, 100% patent-clean Studio icons, 4px bottombar breathing room, uniform 60px theme pills).

![Mobile GUI Suite Launcher — Phone Liquid Dark](../../../../image/office_mobile/suite_launcher_phone_liquid_dark.png)
![Mobile GUI Suite Launcher — Tablet Aqua Light](../../../../image/office_mobile/suite_launcher_tablet_aqua_light.png)
![Mobile GUI Suite IDE — Tablet Liquid Dark](../../../../image/office_mobile/suite_ide_tablet_liquid_dark.png)
![Mobile GUI Suite Files — Phone Aqua Light](../../../../image/office_mobile/suite_files_phone_aqua_light.png)
