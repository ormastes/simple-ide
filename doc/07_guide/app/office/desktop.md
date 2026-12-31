# Simple Office desktop

Word, Sheets, Slides, Mail and Planner in one native window.

```bash
SIMPLE_GUI=1 simple run src/office/desktop/main.spl                  # launcher
SIMPLE_GUI=1 simple run src/office/desktop/main.spl sheets budget.xlsx
```

| Option | Effect |
|---|---|
| `--backend metal` / `software` | Renderer. The default is Metal on macOS, software elsewhere. Without a Metal device the app draws on the CPU. |
| `--ui-access-port N` | Control port on 127.0.0.1 for tests: `/api/test/ready`, `/api/test/ui/{snapshot,hits,click,drag,move,scroll,type,key,command,capture,quit}` |
| `--capture-png FILE` | Save the first frame |

`SIMPLE_GUI_BACKEND` sets the renderer too. The window needs
`build/sffi/libspl_winit.dylib`; Metal needs `build/sffi/libspl_metal.dylib`.

## As a Mac app

`platform/desktop/build-mac-app.shs` compiles the suite to one native program
and packs it as `Simple Office.app` with its two libraries and fonts. The app
needs no compiler and no source tree. Options go after `--args`:

```bash
SIMPLE_ROOT=<ormastes/simple checkout> SIMPLE_BIN=<simple with native-build> \
  sh platform/desktop/build-mac-app.shs                 # build/desktop/Simple Office.app
open "build/desktop/Simple Office.app" --args sheets "$PWD/budget.xlsx"
```

The app holds one program. The window, Finder and the terminal command all start it:

```bash
ln -s "/Applications/Simple Office.app/Contents/Resources/bin/simple-calc" /usr/local/bin/simple-calc
simple-calc --mode=tui budget.xlsx        # also gui, cli, web, render
# simple-word, simple-slides, simple-mail and simple-planner are next to it.
# They open the window; simple-word and simple-slides also take --mode=cli.
```

In Finder, **Open With** offers the app for every type in the table under
Files, and for eml; it does not take over as the default. A file opened while the app runs
replaces the document of that kind, after asking about unsaved work.

Check a build with `check-mac-app.shs`, `check-calc-terminal.shs` and
`check-calc-access.shs` in `test/03_system/app/office/`. Mail reaches a server only when the build found
OpenSSL; without it the connection fails with an error.

The compile takes about 90 minutes and up to 30 GB of memory. `--binary FILE`
packs a program that is already built. The app is signed for the Mac that
built it only; giving it to others needs a Developer ID and notarization.

## Files

| App | Opens and saves | Not kept in the file |
|---|---|---|
| Word | docx (default) and md keep everything Word can edit; also odt, txt; saves html | see the save prompt; it lists what a format drops. A docx from another program is saved unchanged until it is edited; then the prompt lists what Word did not load, such as headers, fonts and page setup |
| Sheets | xlsx, ods, csv, swbk | xlsx keeps charts, alignment and column widths; the save prompt lists what ods, csv and swbk drop |
| Slides | pptx; still opens the older deck files | fonts, charts and animations from other programs, and pictures that are not PNG or JPEG; the app says so when it opens such a file |
| Mail | mbox | |
| Planner | splan | |

Formulas can read other sheets: `=Budget!D3`, `=SUM('Q1 plan'!B2:B9)`.
Renaming a sheet updates them. A sheet that does not exist gives `#REF!`.
Cells show 15 significant digits and calculate with all of them.

## Slides

Design holds the templates (Boardroom, Horizon, Midnight, Paper, Forest,
Plain) and the backgrounds: colors, gradients and pictures. A template keeps
the text, and new slides follow it. Insert > Picture places a PNG or JPEG;
dragging its corner keeps the proportions. Slides copies each picture to
`~/.simple/office/media`, so a deck keeps working when the original moves.

A new template is one entry in `src/office/slides/deck_templates.spl`.

## Mail account

Message > Mail account... takes the address, user name, password and the SMTP and
IMAP servers. The window keeps the password in memory only and asks again in
the next session. Get mail reads the newest 50 messages (the first 256 KB of
each). A message that cannot be sent stays in Outbox.

- Connections need TLS or STARTTLS with a certificate the system trusts.
- There is no OAuth, so Gmail needs an app password; a provider that accepts
  only OAuth cannot be used.
- The window waits while it talks to the server, up to 15 seconds per answer.

## Code

`src/office/desktop/` holds the app. `state` is the document state and undo,
`commands` runs every menu and shortcut command, `input` handles mouse and
keys, `render` paints a frame through the `view_*` files, and `ui` is the
drawing toolkit on Engine2D. `src/office/gui_native_host.spl` owns the window
and the control port. Web preview (Cmd P) renders the document's HTML with the
Simple web engine.

A control registers its hit box where it is painted, so a new button needs one
`ui.hit("cmd:<name>", ...)` and one branch in `run_command`.

`text.len()` counts characters, while `slice` and `index_of` use bytes. Bound a
slice with `byte_len()`, or Korean text loses its end.

Compiled code does not free copies of a struct or an array, so memory grows
with use. A struct is copied, with everything it holds, each time it is passed
to a function; so is an array that goes from a local into a struct. So
`OfficeNativeState`, the frame, the undo records and the sheet formats are
classes. An action returns the state it was given, changed: read what you need
from the old state before you call the next action. Do nothing in an idle pass
of the window loop.

Measured 2026-12-29 at 1920x935, native app: opens in under 1 s with about
260 MB; a repaint takes 40 to 70 ms and keeps 0.2 to 0.8 MB. Opened from source
with `simple run` it compiles first (about 25 s) and uses about 4.4 GB.

Tests: `test/02_integration/app/office/office_desktop_workflows_spec.spl` drives
each app through clicks and keys and reads its files back.

## Word's Markdown

`.md` holds a whole Word document. Beside the usual marks it uses:

| Feature | Written as |
|---|---|
| Strikethrough, underline | `~~text~~`, `<u>text</u>` |
| Comment | `text[>>Author: note<<]`; `{==text==}[>>...<<]` when the range needs marking |
| Tracked change | CriticMarkup: `{++added++}{>>id \| time \| author<<}`, `{--removed--}{>>...<<}` |
| Empty paragraph | a line with only `<br>` |
| Formatting inside code | a code block opened with `styled` |
| A mark typed as text | `\*`, only where it would otherwise be read as formatting |

Not modelled when opening someone else's Markdown: nested list levels, headings
below level 3 (kept as text) and a code block's language name.

## Pivot tables

Data > Pivot table... asks for the fields by heading or column letter: the row
field, a column field if wanted, the value field, then `sum`, `count`,
`average`, `min` or `max`. `Region, Month, Sales, sum` puts regions down and
months across. The result is a new sheet of plain values; it does not follow
later changes to the data.

## Word comments

Insert > Comment... comments on the selection. With the cursor inside a comment
it changes that comment, and an empty answer removes it. Comments are listed
under the outline; a click goes to the place. DOCX and Markdown keep them.

## Nested lists

In a list, Tab moves the item one level down and Shift+Tab one level up; Enter
on an empty item goes back out. Lists nest up to nine levels, each with its own
numbers, and DOCX, ODT and Markdown keep them. Markdown is written with four
spaces a level and read by the CommonMark rule: an item is nested when it starts
at or after the text of the item above it.

## Tracked changes

A document with tracked changes shows new text green and underlined, and deleted
text red and struck out. The Insert menu accepts or rejects the change at the
cursor, or all of them. Word does not record new edits as tracked changes.

## Drafts

Save draft keeps the message in Drafts. Edit, on a message in Drafts or the
Outbox, opens it again with its addresses and files; saving or sending replaces
the older text, and Discard leaves it as it was.

## Mail attachments

Attach... in a new message adds a file, up to 20 MB for the whole message.
Forwarding takes the attachments along. A click on a received attachment saves
it, never over an existing file. Messages are fetched up to 8 MB; what does not
fit stays on the server and the message says so.

The files are kept once in `~/.simple/office/attachments/<content key>/`. The
mailbox file stores that key and no path, so opening a mailbox from somewhere
else cannot make Mail read other files. Other mail programs do not see these
attachments in a mailbox saved by Mail; Mail does read theirs.
