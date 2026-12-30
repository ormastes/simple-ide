# Opening and saving a file loses its content in the compiled app

**Status:** FIXED on macOS, except the last section. Interpreted runs were right, so unit tests passed.

## Lost before the fix (Mac app, open and save)

- PowerPoint: the text of every slide.
- Word: the text of every table.
- Excel: merged cells, links, comments, frozen panes and more, without the
  warning. Column widths and charts were not read either.
- Terminal Calc, `.xlsx`: every sheet but the first, and all formats. A file
  that could not be read was overwritten.

## Cause

Compiler v1.0.1 frees a text list right after it is sliced when the list is not
used again, and the slice then reads freed text. See
`native_slice_of_dead_list_freed_2026-12-30.md` in `ormastes/simple`. Until that
is fixed, loop by index. `platform/desktop/build-mac-app.shs` stops when the
Office program frees a list directly after `rt_slice` or `rt_array_copy`.

Terminal Calc wrote only the sheet it showed. `sheets/sheet_io.spl` now puts
that sheet back into the workbook, or refuses and says what would be lost.

## Checks

- `test/03_system/app/office/check-calc-terminal.shs`
- `test/03_system/app/office/check-mac-app.shs`

## Open

- `.ods` cell formats are lost on save without a warning, in the window and in
  the terminal. Only the first sheet is read; the window warns, the terminal refuses.
