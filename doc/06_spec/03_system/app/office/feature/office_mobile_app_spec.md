# Simple Office Mobile App — Operator Manual

**Spec Source:** `test/03_system/app/office/feature/office_mobile_app_spec.spl`
**Status:** Complete (`0 stubs`)
**Requirements Covered:** `REQ-MOB-001`..`REQ-MOB-012`, `NFR-MOB-001`..`NFR-MOB-006`

## Overview

Simple Office Mobile launches strictly as a lightweight **bare text editor**
backed by **Tauri 2.0 Simple GUI** (`TauriWebView` over `app://` custom-scheme
IPC). It automatically adapts between **Phone** and **Tablet** layouts and
loads rich Office features dynamically only when requested by user commands or
rich document extensions.

## Scenario 1: Phone Portrait Bare Editor (`REQ-MOB-001`, `REQ-MOB-002`, `REQ-MOB-005`, `REQ-MOB-012`)

1. Launch `OfficeMobileApp.new_phone("android")`.
2. Confirm default backend is `TauriWebView` (`"tauri2"`), `loaded_feature_count() == 0`, `estimated_loaded_kb() == 0`, and `is_bare_mode() == true`.
3. Confirm layout selects `device_class = "phone"`, `nav_pattern = "bottom"`, `two_pane = false`, `touch_target_min_px = 48`, `content_well_opaque = true`, and `content_well_blur_px = 0`.
4. Apply keyboard inset (`ime_bottom = 280`) and verify the rendered Tauri 2.0 IPC JSON envelope includes `"backend":"tauri2"` and swaps the bottom bar for `office-ime-strip`.

## Scenario 2: Live Phone-to-Tablet Adaptation (`REQ-MOB-003`, `REQ-MOB-004`)

1. Type unsaved text `"Mobile release notes"` on iOS phone portrait.
2. Rotate to phone short landscape (`844x390`): `nav_pattern` switches to `rail` (`72u`) and stays single-pane.
3. Resize to tablet portrait (`820x1180`): `device_class` becomes `tablet`, `nav_pattern = "rail"`, `touch_target_min_px = 44`.
4. Resize to tablet landscape (`1180x820`): `nav_pattern` becomes `sidebar` (`240u`), `two_pane = true`, and buffer text remains intact.

## Scenario 3: Dynamic Feature Loading & Clean Reclaim (`REQ-MOB-006`, `REQ-MOB-007`, `REQ-MOB-008`, `REQ-MOB-010`)

1. Open `memo.txt` and verify zero features are loaded (stays bare).
2. Invoke `word.bold`: `office.word.rich_text` loads dynamically, formatting toolbar appears, and document text `"Keep this exact text"` is preserved.
3. Trigger `on_memory_warning(0)`: clean features are LRU-evicted, returning `loaded_feature_count()` and `estimated_loaded_kb()` to `0`.

## Scenario 4: iOS Store Policy & Mobile Lifecycle (`REQ-MOB-009`, `REQ-MOB-011`)

1. On iOS, requesting `DynSmfOnDemand` fails closed with a store-policy error (`LazyCapsuleAot` required).
2. Call `suspend()` and verify snapshot token contains `rev=1`.
3. Call `resume()` and verify an idempotent Tauri 2.0 IPC render envelope is returned containing `"Persistent draft"`.

## Scenario 5: Strict Import-Closure Firewall (`NFR-MOB-001`, `NFR-MOB-006`)

1. Scan all core modules in `src/office/mobile/{bare_editor,feature_manifest,dynsmf_manifest,feature_loader,layout,tauri_host,app}.spl`.
2. Confirm zero `use` lines reference heavy Office modules (`word`, `sheets`, `slides`, `mail`, `planner`, `notes`, `database`, `publisher`, `odf_ooxml`, `pptx_export`) or `feature_bridge`.

## Scenario 6: Interactive Feature Drawer, DynSMF Manifest & Live Tauri 2.0 Shell (`REQ-MOB-006`, `REQ-MOB-007`, `REQ-MOB-011`)

1. Switch to `features` tab and confirm the Feature Loader Drawer renders all 10 features with `Load`/`Unload` controls and store mode (`dyn_smf` on Android / `lazy_aot_capsule` on iOS).
2. Send JSON `{"type":"feature_load","payload":"office.word.tables"}` over `--ipc` and verify both `office.word.rich_text` and `office.word.tables` load automatically.
3. Validate the SDN artifact manifest via `validate_dynsmf_manifest(build_dynsmf_manifest(catalog))` (`10` valid entries, `abi_version = 1`).
4. Run `cargo test` in `platform/mobile/tauri/src-tauri` to verify the Tauri 2.0 Rust IPC envelope parser, mobile `InProcess` policy, and lifecycle focus transitions.
