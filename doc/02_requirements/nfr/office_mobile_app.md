# Non-Functional Requirements: Simple Office Mobile App

**Date:** 2026-12-27

| ID | Category | Target | Verification Mechanism |
|----|----------|--------|------------------------|
| `NFR-MOB-001` | Import-Closure Isolation | `0` static imports of heavy Office modules (`word`, `sheets`, `slides`, `mail`, `planner`, `notes`, `database`, `publisher`, `odf_ooxml`, `pptx_export`) in `src/office/mobile/{bare_editor,feature_manifest,feature_loader,layout,tauri_host,app}.spl`. | Static source-scan assertion in `test/03_system/app/office/feature/office_mobile_app_spec.spl`. |
| `NFR-MOB-002` | Cold-Start Footprint | `loaded_feature_count() == 0` and `estimated_loaded_kb() == 0` immediately after `OfficeMobileApp.new_phone` / `new_tablet` and after opening `.txt`. | Unit + integration + system specs asserting exact zero baseline. |
| `NFR-MOB-003` | Touch Ergonomics | Minimum interactive touch target `>= 44` (iOS/iPadOS) and `>= 48` (Android); spacing `8` (Phone) and `12` (Tablet). | Layout unit spec + CSS token check in `tauri_host_spec.spl`. |
| `NFR-MOB-004` | Bounded Editor Undo Memory | Undo stack obeys both `max_depth` (`100`) and `max_bytes` (`65536`), evicting oldest entries deterministically on overflow. | `bare_editor_spec.spl` overflow & eviction test. |
| `NFR-MOB-005` | Clean Reclaim on Unload | Unloading all clean features returns `loaded_feature_count() == 0` and `estimated_loaded_kb() == 0` without corrupting buffer text or cursor. | `feature_loader_spec.spl` + `office_mobile_dynload_integration_spec.spl`. |
| `NFR-MOB-006` | Facade & Packaging Hygiene | `0` direct `rt_env_get`, `rt_process_run`, or `rt_process_run_timeout` calls in `src/office/mobile/` or `src/app/ui.tauri/`; `0` executable `*_spec.spl` files under `doc/06_spec/`. | `direct-env-runtime-guard.shs` + `doc/06_spec` layout guard. |
