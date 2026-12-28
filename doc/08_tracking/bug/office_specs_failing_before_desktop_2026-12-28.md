# Office specs that also fail on the original code (2026-12-28)

**Status:** open. Each fails the same way at `6ba1b51`, before the desktop work.

| Spec | Reason seen |
|---|---|
| `word_table_ops_spec` (2 of 26) | passes `lines.get(n)`, an Option, to `to_contain` |
| `word_mail_merge_spec` (1 of 10) | passes `docs.get(n)`, an Option, to a function |
| `docx_image_restore_jit_spec` | "vacuous expect" |
| `sheets/formula_finance_spec`, `sheets/formula_trig_spec` | last-digit rounding: 1.0000000000000002 |
| `office_cli_tui_ui_access_spec` (03_system, two copies) | not investigated |
| `ide/capability_truth`, `ide_plugin_hardening`, `ide_profile_launch`, `ide_tui_profile_parity`, `studio_profile`, `ide_feature_check_integration`, `simple_ide_gui_liquid_working` | not investigated |
