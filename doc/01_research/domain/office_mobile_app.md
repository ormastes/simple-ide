# Domain Research: Mobile Office Suites, Tauri 2.0 Mobile, and Lazy Feature Loading

**Date:** 2026-12-27

## 1. Phone & Tablet Adaptive UX (iOS/iPadOS & Android)

- **Canonical Size Classes (Material 3 `WindowSizeClass` + Apple Size Classes):**
  - Compact width (`< 600` logical px): single-pane primary focus, bottom navigation bar in portrait, compact left rail (`72u`) in short landscape (`height < 480`, width `>= 392`) to preserve vertical writing area.
  - Regular width (`600..839`): tablet portrait / unfolded foldable — left navigation rail (`72u`) with generous single-pane editor well and toggleable drawer for files/outline.
  - Expanded width (`>= 840`):
    - `840..959` with two panes: `72u` rail + two-pane `list_detail` (`>= 720u` for list + separator + detail).
    - `>= 960`: collapsible `240u` sidebar + primary editor well + optional inspector pane when a rich feature is active.
- **Touch Ergonomics:** Minimum touch targets of `44pt` (iOS/iPadOS Human Interface Guidelines) and `48dp` (Android Material Design). Spacing scales from `8u` (phone) to `12u` (tablet).
- **Safe-Area & IME Insets:** Mobile shells must honor `top` (status bar / notch / Dynamic Island), `bottom` (home indicator), `left`/`right` (rounded corners / hinge), and dynamic `ime_bottom` (virtual keyboard height). When the virtual keyboard opens on phone portrait, the bottom navigation bar yields to a compact IME accessory strip (Undo, Redo, Load Feature, Done) so the cursor remains visible.

## 2. Tauri 2.0 Mobile Architecture

- **WebView + Native IPC Host:** Tauri 2.0 runs the platform's system WebView (`WKWebView` on iOS/iPadOS, Android System `WebView` on Android) controlled by a Rust shell over `app://` custom-scheme IPC and `stdin/stdout` or in-process event bridges.
- **Single Semantic Render Path:** Simple GUI renders HTML/CSS tokens (`liquid_*` / `aqua_*`) and a structured semantic snapshot once; Tauri 2.0 presents the frame, dispatches touch/IME/resize/lifecycle events back, and stays synchronized across phone, tablet, and desktop.
- **Background/Foreground Lifecycle:** Mobile OSes aggressively suspend or kill background apps. On `suspend()`, the host saves a versioned state snapshot token; on `resume()`, it re-emits an idempotent render envelope for the current viewport size so the WebView never displays a blank or stale frame.
- **Store Compliance Split:**
  - **Android (Play Store):** Supports AOT core plus dynamic feature loading via `.smf` modules (Play Feature Delivery / in-app local dynSMF).
  - **iOS / iPadOS (App Store):** Prohibits downloading executable code, JIT compilation, and subprocess spawning in production builds. Therefore, dynamic feature loading on iOS uses **dormant AOT capsules** linked in the binary that consume zero runtime state and are initialized lazily on demand via the exact same `DynamicFeatureLoader` contract.

## 3. Bare-Text-First Progressive Feature Loading

- **Cold-Start Minimalism:** Users opening a quick note or plain `.txt` file pay only the cost of a bare text buffer (`BareTextBuffer` + bounded undo stack + IME composition state + minimal chrome). No formatting ribbon, table engine, OOXML/ODF codec, spreadsheet formula engine, slide renderer, mail, or planner modules are loaded at startup.
- **Trigger-Based Activation:**
  1. *Explicit command trigger* (e.g., tapping `Bold`, `Heading`, `Table`, `Outline`, `Find`, `Export DOCX`, `Open Calc`, `Open Slides`).
  2. *Document extension trigger* (e.g., opening `.docx`/`.odt` loads `office.word.rich_text` + `office.codec.ooxml_odf`; opening `.xlsx`/`.ods`/`.csv` loads `office.sheets.calc`; opening `.pptx`/`.odp`/`.deck` loads `office.slides.impress`; opening `.txt` keeps the app bare!).
- **Dependency Graph Resolution:** Features declare explicit dependencies (e.g., `office.word.tables` -> `office.word.rich_text`; `office.codec.ooxml_odf` -> `office.word.rich_text`). Activation computes a deterministic topological load order and rejects cycles or missing dependencies before mutating live state.
- **State-Preserving Upgrade & Memory-Pressure Eviction:** Upgrading from bare text to rich mode preserves exact text content, cursor, selection, undo history, and dirty flag. On OS memory warnings (`on_memory_warning`), non-dirty loaded features are LRU-evicted and unloaded cleanly, returning the editor to bare-mode footprint without discarding unsaved user edits.
