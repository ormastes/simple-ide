# Simple Office Mobile — Tauri 2.0 Shell

This directory configures the default **Tauri 2.0 backed Simple GUI** mobile shell for Simple Office (`com.simple.office`).

- **Protocol:** `app://` custom-scheme IPC (`ipcVersion: 1`)
- **Cold start:** Lightweight bare text editor (`0` heavy office features loaded)
- **Form factors:** Adaptive Phone (`< 600` width, portrait bottom bar / short-landscape `72u` rail) and Tablet (`600..839` rail / `>= 840` two-pane `list_detail` / `>= 960` collapsible `240u` sidebar)
- **Android (`targetSdk 36`, `NDK 28`, `16 KB`):** `DynSmfOnDemand` (`.smf`) or `LazyCapsuleAot`
- **iOS / iPadOS (`>= 14.0`, `Xcode 26`):** `LazyCapsuleAot` only (App Store compliant; zero downloadable executable code, zero JIT, zero subprocess fallback)

## Build & Probe

```bash
# Plan mobile package using Simple CLI
simple package --target android --gui tauri --gpu auto --manifest packages/simple-office/mobile.sdn --dry-run
simple package --target ios --gui tauri --gpu auto --manifest packages/simple-office/mobile.sdn --dry-run

# Verify pure-Simple mobile core
simple compile src/office/mobile/app.spl --format=smf
simple compile src/office/mobile/main.spl --format=smf
```
