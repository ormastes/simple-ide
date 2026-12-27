# System Test Plan: Simple Office Mobile App

**Date:** 2026-12-27
**Spec:** `test/03_system/app/office/feature/office_mobile_app_spec.spl`
**Manual:** `doc/06_spec/03_system/app/office/feature/office_mobile_app_spec.md`

## Coverage Matrix

| Requirement | Test Scenarios | Verification Layer |
|-------------|----------------|--------------------|
| `REQ-MOB-001` | Default `TauriWebView` backend, `mobile.sdn`, `tauri.conf.json` | Unit + System |
| `REQ-MOB-002` | Phone portrait bottom bar, IME strip, Phone short-landscape 72u rail, Back stack | Unit + System |
| `REQ-MOB-003` | Tablet portrait 72u rail, Tablet 840..959 rail+two-pane, Tablet >=960 sidebar+two-pane+inspector | Unit + System |
| `REQ-MOB-004` | Live rotation & split-screen preserving text, cursor, undo, loaded features | Integration + System |
| `REQ-MOB-005` | Cold-start bare editor (0 loaded features) + static import-closure firewall scan | Unit + System |
| `REQ-MOB-006` | 10-feature catalog metadata, extension & command lookup | Unit |
| `REQ-MOB-007` | Topological dependency loading, cycle rejection, `.txt` stays bare, `.docx`/`.xlsx`/`.pptx` dynload | Unit + Integration + System |
| `REQ-MOB-008` | State-preserving bare-to-rich upgrade on `word.bold` | Integration + System |
| `REQ-MOB-009` | Android `DynSmfOnDemand` allowed vs iOS `DynSmfOnDemand` rejected (`LazyCapsuleAot` required) | Unit + System |
| `REQ-MOB-010` | Dependent-block unload, dirty guard, LRU memory-pressure eviction back to bare mode | Unit + Integration + System |
| `REQ-MOB-011` | `suspend()`/`resume()`/`save_state()`, Tauri 2.0 IPC JSON envelope & event routing | Unit + System |
| `REQ-MOB-012` | Opaque 0px-blur `--app-content-well`, 44pt iOS / 48dp Android touch targets, safe-area insets | Unit + System |
| `NFR-MOB-001..006` | Import scan, zero baseline, touch floors, bounded undo, reclaim, hygiene guards | Unit + System + Audit |
