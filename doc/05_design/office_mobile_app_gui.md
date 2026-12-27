# GUI Design: Simple Office Mobile App (Phone & Tablet)

**Date:** 2026-12-27
**Theme Standards:** `doc/07_guide/ui/gui_guide.md` (`aqua_light`, `aqua_dark`, `liquid_light`, `liquid_dark`) & `doc/07_guide/ui/icon_guide.md`

## 1. Golden Material Layering Law on Mobile

- **Floating Chrome** (top bar, bottom nav bar, IME accessory strip, left rail, collapsible sidebar, feature drawer, toast): translucent studio glass (`liquid_*` 28px blur / `aqua_*` 20px micro-satin).
- **Primary Editor Well** (`--app-content-well`): **100% opaque, `0px` backdrop blur** (`#FFFFFF` `aqua_light`, `#1E1E20` `aqua_dark`, `#FCFDFE` `liquid_light`, `#0D1322` `liquid_dark`).
- **Touch Floor:** `44pt` minimum target height/width on iOS/iPadOS; `48dp` minimum on Android.
- **Safe Areas:** `padding-top: env(safe-area-inset-top)`, `padding-bottom: max(env(safe-area-inset-bottom), var(--ime-bottom))`.

## 2. Phone Portrait — Bare Text Mode (`390 x 844`, `Compact`, `bottom`)

```text
+-----------------------------------+
|  [≡]  Untitled.txt       [+ Feat] |  <- Translucent Top Bar (48dp)
+-----------------------------------+
|                                   |
|  Start typing plain text...       |  <- 100% Opaque Editor Well
|  Zero heavy features loaded.      |     (0px blur, bare mode)
|                                   |
|  Cursor 1:29   29 chars   5 words |
|                                   |
|                                   |
+-----------------------------------+
|  [Files]   [Edit]   [Undo]  [+]   |  <- Glass Bottom Bar (48dp targets)
+-----------------------------------+
```

When virtual keyboard opens (`ime_bottom > 0`), the bottom nav yields to the IME accessory strip:

```text
+-----------------------------------+
|  [Undo] [Redo] [Find+] [Rich+] ✓  |  <- Compact IME Strip (44-48u)
+-----------------------------------+
|         (System Keyboard)         |
+-----------------------------------+
```

## 3. Phone Landscape — Short Height (`844 x 390`, `height < 480`, `rail`)

```text
+--------+--------------------------------------------------+
| [File] |  Untitled.txt                          [+ Feat]  |
| [Edit] +--------------------------------------------------+
| [Undo] |  Full-height 100% opaque plain-text editor well  |
| [Feat] |  Left 72u rail maximizes vertical writing space. |
|        |                                                  |
+--------+--------------------------------------------------+
```

## 4. Tablet Portrait (`820 x 1180`, `Regular`, `rail`, Single-Pane)

```text
+--------+--------------------------------------------------+
| [File] |  [≡]  Untitled.txt             [Bare | + Feature]|
| [Edit] +--------------------------------------------------+
| [Outl] |  [B] [I] [H1] [Table]  <- Appears ONLY after     |
| [Feat] |                           office.word.rich_text  |
| [Set]  |                           is dynamically loaded! |
|        +--------------------------------------------------+
|        |                                                  |
|        |  100% Opaque Spacious Tablet Editor Well         |
|        |  12u density spacing, 44pt/48dp touch targets    |
|        |                                                  |
+--------+--------------------------------------------------+
```

## 5. Tablet Landscape (`1180 x 820`, `Expanded >= 960`, `sidebar`, Two-Pane)

```text
+--------------+-------------------+------------------------+------------------+
| Sidebar 240u | List/Outline 264u | Primary Editor Well    | Inspector (opt)  |
|              |                   | (100% opaque, 0px blur)| (when rich feat  |
| - Notes.txt  | 1. Heading        |                        |  loaded)         |
| - Spec.docx* | 2. Requirements   | Rich or bare document  | Format / Stats   |
| - Budget.xlsx| 3. Architecture   | surface synced live    | Memory: 96 KB    |
|              |                   |                        | [Unload Feature] |
| [+ Feature]  |                   |                        |                  |
+--------------+-------------------+------------------------+------------------+
```

At `840..959` width with two panes, the `240u` sidebar automatically compacts to the `72u` rail (`rail` + `two_pane`) so `list (264u) + sep (16u) + detail (440u) = 720u` always fits cleanly.

## 6. Feature Loader Drawer (Progressive Enhancement)

Lists all 10 catalog entries with state (`Dormant`, `Loaded`, `Unloaded`), estimated KB, dependencies, and store-mode badge (`dynSMF` on Android / `AOT capsule` on iOS). Tapping any dormant feature loads only it and its required dependencies; tapping `Unload` cleanly returns memory to bare-editor baseline.
