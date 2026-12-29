# Calc accepts an unfinished formula and shows 0

Status: open. Found 2026-12-30 in the compiled Calc.

Through UI access on a live `--mode=tui` session, `type_text` with `=SUM(` on
`formula_input`, then `invoke` on `confirm_edit`, over a cell with a value. The
cell shows `0` and the old value is gone. Expected: an error message, with the
editor still open and the old value kept.

Not tried from the keyboard or in the window.
