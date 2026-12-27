# Simple Office Mobile — Tauri 2.0 Shell

Runnable **Tauri 2.0 backed Simple GUI** shell (`com.simple.office`) for
Android, iOS/iPadOS, and desktop development.

- **Protocol:** `app://` custom-scheme IPC (`ipcVersion: 1`)
- **Frontend:** [dist/index.html](dist/index.html) (zero-CDN WebView host wiring IME, touch, Feature Loader Drawer, Files/Recent docs, `visualViewport` keyboard insets, resize, and `visibilitychange` lifecycle events)
- **Rust Shell:** [src-tauri/src/lib.rs](src-tauri/src/lib.rs) & [src-tauri/src/ipc.rs](src-tauri/src/ipc.rs)
  - Mobile (`cfg!(mobile)`): defaults to `InProcess` (never spawns subprocesses on iOS App Store builds)
  - Desktop/Dev: supports `SIMPLE_OFFICE_BINARY=<path> cargo run` driving `office_mobile_main --ipc` over stdin/stdout JSON
- **Cold start:** Lightweight bare text editor (`0` heavy office features loaded)
- **Form factors:** Adaptive Phone (`< 600` width, portrait bottom bar / short-landscape `72u` rail) and Tablet (`600..839` rail / `840..959` rail+two-pane / `>= 960` `240u` sidebar+two-pane+inspector)

## Commands

```bash
# Run Rust IPC & policy unit tests
cd platform/mobile/tauri/src-tauri
cargo test

# Live interactive IPC session against the compiled Simple binary
SIMPLE_OFFICE_BINARY=/path/to/office_mobile_main SIMPLE_OFFICE_FORM_FACTOR=phone cargo run

# Plan mobile package via Simple CLI
simple package --target android --gui tauri --gpu auto --manifest packages/simple-office/mobile.sdn --dry-run
simple package --target ios --gui tauri --gpu auto --manifest packages/simple-office/mobile.sdn --dry-run
```
