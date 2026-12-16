# Simple IDE

Self-hosted IDE, editor, and office suite written in [Simple](https://github.com/ormastes/simple).

A dogfooding vehicle — every feature exercises and hardens Simple's language,
stdlib, and compiler.

## Features

### Core IDE
- **Editor** — syntax-highlighted text editor with keymap, extensions, wiki
- **LSP** — full Language Server Protocol client (code actions, rename, formatting)
- **DAP** — Debug Adapter Protocol (breakpoints, variables, watch, multi-adapter: GDB, TRACE32, local)
- **Test Runner** — discovery, execution, coverage, async, results DB
- **File Explorer** — (planned)
- **Console Log** — (planned)
- **Source Control** — git + jj (planned)

### Viewers
- **Markdown Viewer/Editor** — headings, links, wiki index, quickfix
- **PDF Viewer** — (planned)
- **Simple Viewer** — syntax-highlighted read-only (planned)

### Office Suite (MDSOC+)
- **Word** — rich document editor with toolbar, outline sidebar
- **Sheets** — spreadsheet with cell grid, formulas, references
- **Slides** — presentation editor with thumbnails, canvas, speaker notes
- **Mail** — compose, folders, message views
- **Planner** — kanban, list, calendar, timeline views
- **DB Admin** — (planned)

### Integration
- **Agent Dashboard** — MCP tool registry, metrics
- **LLM Dashboard** — glassmorphism CSS, TUI panels, collectors
- **Game 2D/3D** — scaffold for game development support
- **VS Code Extension** — AI completion, diagnostics, debug adapter

## Structure

```
src/
  editor/         # Core editor (34 files)
  ide/            # IDE container and capabilities
  dap/            # Debug Adapter Protocol (16 files)
  office/         # Word, Sheets, Slides, Mail, Planner
  dashboard/      # Dashboard and monitoring
  llm_dashboard/  # LLM-specific dashboard
  game/           # Game support
  test_runner/    # Test framework (13K+ lines)
platform/
  vscode/         # VS Code extension
doc/
  plan/           # Migration and feature plans
  research/       # Architecture research
```

## Architecture

MDSOC+ (MDSOC outer + ECS business layer). Each document type is a capsule;
documents are ECS entities with typed components. No inheritance — traits +
composition only.

## Build

Requires the Simple compiler. From the parent `simple` repo:

```bash
bin/simple build
```

## License

MIT

## Phase 1 Reconciliation & Verification (`2026-12-16`)

- Reconciled `src/app/ide/` (22 files -> `src/ide/`) and `src/app/office/` (131 files -> `src/office/`) from `ormastes/simple` `release/1.0.0` at `e4b3a8fa0fbc2dae61c081ce1db44860a0d17571`.
- Standalone SDK check (`rc-1.0.0-rc.74` `linux-aarch64`):
  - `compile src/ide/capabilities.spl --format=smf` -> PASS (`exit 0`, `sha256: e751d81a3c99c58e5e97f52d5858470fcb485d85c7c8ffe5dcdbff715388bf1b`)
  - `compile src/office/counter.spl --format=smf` -> PASS (`exit 0`, `sha256: 9a9b20f3711b342e2983f181e62406cd8a98e2a3c8eb04f089ada73b0f2d59e7`)
  - Deliberate arity error -> `exit 1`

## Visual Gallery

All captures are `1280x800` Pure-Simple Engine2D renders using the `studio_icon_catalog_v2` 60-app icon system, Golden Layering Law (`100%` opaque content wells, `0px` interior blur, translucent glass chrome only), and WCAG AAA body text contrast (`>= 16.5:1`).

### Simple IDE

| Theme | Preview |
|---|---|
| **Liquid Dark** | ![Simple IDE Liquid Dark](doc/screenshots/ide_liquid_dark.png) |
| **Liquid Light** | ![Simple IDE Liquid Light](doc/screenshots/ide_liquid_light.png) |
| **Aqua Light** | ![Simple IDE Aqua Light](doc/screenshots/ide_aqua_light.png) |

### Simple Office Suite

| Theme | Preview |
|---|---|
| **Aqua Light** | ![Simple Office Aqua Light](doc/screenshots/office_aqua_light.png) |
| **Liquid Dark** | ![Simple Office Liquid Dark](doc/screenshots/office_liquid_dark.png) |

