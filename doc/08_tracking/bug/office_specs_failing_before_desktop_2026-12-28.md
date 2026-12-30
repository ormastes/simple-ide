# Office specs that also fail on the original code (2026-12-28)

**Status:** open for the rows below. Each failed the same way at `6ba1b51`,
before the desktop work.

| Spec | Reason |
|---|---|
| `office_cli_tui_ui_access_spec` (03_system, two copies) | needs the compiled Office binary: `OFFICE_GATE_BINARY`, `OFFICE_BINARY` |
| `ide/capability_truth`, `ide_plugin_hardening` | `runtime_check_permission` in the std editor extensions is private |
| `ide_profile_launch`, `ide_tui_profile_parity` | fixed: the editor profile started `markdown-language` at once; it now starts with the first Markdown document. `ide_tui_profile_parity` has not run since: CI lists it as not yet run natively |
| `studio_profile` | imports `app.game.export`, which is not in this repository |
| `ide_feature_check_integration` | runs a `bin/simple` that is not there (exit 127) |
| `simple_ide_gui_liquid_working` | not investigated |

Fixed on 2026-12-28:

- `word_table_ops_spec`, `word_mail_merge_spec`: the specs passed an Option
  where text was wanted.
- `sheets/formula_finance_spec`, `sheets/formula_trig_spec`: cells showed all
  17 digits of a float; they now show 15, as spreadsheets do.
- `docx_image_restore_jit_spec`: its fixture had stayed in the `simple`
  repository.
