# Agent Task Breakdown: Simple Office Mobile App

**Date:** 2026-12-27
**Merge Owner:** Primary agent (single-lane execution)
**Final Reviewer:** Exact-head PR review + GitHub Actions CI (`build-and-test`)
**Sidecar Lanes:** `N/A` (well-scoped greenfield module set in `src/office/mobile/` + additive 2-file SDK viewport change)

## Tasks

1. **SDK Tauri 2.0 Mobile Viewport (`ormastes/simple` `release/1.0.0`)**
   - `src/app/ui.tauri/backend.spl` — dynamic `viewport_w`/`viewport_h`, `new_phone`, `new_tablet`, `set_viewport`, `form_factor_profile`.
   - `src/app/ui.tauri/app.spl` — `UIEvent.Resize` propagation, `new_phone`, `new_tablet`.
   - `test/01_unit/app/ui/tauri_mobile_viewport_spec.spl`.
2. **SPipe Research, Requirements, Architecture, Design, Plan, Guide (`ormastes/simple-ide`)**
   - `doc/01_research/{local,domain}/office_mobile_app.md`
   - `doc/02_requirements/{feature,nfr}/office_mobile_app.md`
   - `doc/04_architecture/office_mobile_app.md`
   - `doc/05_design/office_mobile_app{,_gui}.md`
   - `doc/03_plan/{sys_test,agent_tasks}/office_mobile_app.md`
   - `doc/07_guide/app/office_mobile_app.md`
3. **Office Mobile Implementation (`ormastes/simple-ide`)**
   - `src/office/mobile/{__init__,bare_editor,feature_manifest,feature_loader,layout,tauri_host,app,feature_bridge,main}.spl`
   - `packages/simple-office/mobile.sdn` + update `packages/simple-office/package.sdn`
   - `platform/mobile/tauri/{tauri.conf.json,README.md}`
   - `.github/workflows/ci.yml` sparse-checkout + mobile compile checks
4. **Tests & Generated Operator Manual (`ormastes/simple-ide`)**
   - `test/01_unit/app/office/mobile/{bare_editor,feature_loader,mobile_layout,tauri_host}_spec.spl`
   - `test/02_integration/app/office/mobile/office_mobile_dynload_integration_spec.spl`
   - `test/03_system/app/office/feature/office_mobile_app_spec.spl`
   - `doc/06_spec/03_system/app/office/feature/office_mobile_app_spec.md`
5. **Pure-Simple Compile, Native Execution Verification, Audits & PR Merge**
   - Compile all new modules (`--format=smf`) + run native test harnesses + deliberate-fail probe + layout/env guards.
   - Open & merge PRs in both `ormastes/simple` and `ormastes/simple-ide`.
