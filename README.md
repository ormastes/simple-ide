<p align="center"><img src="https://raw.githubusercontent.com/ormastes/simple/release/1.0.0/assets/brand/simple-iceman.svg" width="72" alt="Simple"></p>

# Simple IDE

An IDE, editor and office suite written in [Simple](https://github.com/ormastes/simple).

Part of the [Simple](https://github.com/ormastes/simple) ecosystem ([Simple language](https://github.com/ormastes/simple), [simply](https://github.com/ormastes/simply)).

## Status

Early (v0.1.0). Some components are scaffolds; planned items are marked below.
Requires a Simple toolchain (`simple`) to compile and run the sources.

## Features

- **Editor** - syntax-highlighted editor with keymap, extensions and wiki
- **LSP client** - code actions, rename, formatting
- **DAP** - debug adapter protocol (breakpoints, variables, watch; GDB, TRACE32, local)
- **Test runner** - discovery, execution, coverage, results DB
- **Markdown viewer/editor**
- **Office suite** - Word, Sheets, Slides, Mail, Planner
- **Dashboards** - agent and LLM dashboards
- **VS Code extension** - under `platform/vscode`
- Scaffolds: file explorer, console, source control, PDF viewer, Simple viewer, 2D/3D game support

### Mail files

Mail opens an `.eml` file as one message. A body line beginning with
`From ` or `>From ` stays as written. For `.mbox` files, Mail reads and
writes mboxrd quoting. Each message starts with a `From ` envelope line.
On save, Mail prefixes a body line matching `^>*From ` with one extra
`>`. On import, it removes exactly that one prefix. Both formats accept
LF and CRLF line endings. Mail writes mailboxes with LF line endings.

## Quick start

```bash
simple compile src/ide/capabilities.spl --format=smf
simple compile src/office/counter.spl --format=smf
```

Entry points: `src/ide/main.spl` (IDE) and `src/office/mod.spl` (office suite), as declared in `package.sdn`.

To build the office suite as a Mac app that runs without the compiler:

```bash
SIMPLE_ROOT=<ormastes/simple checkout> SIMPLE_BIN=<simple with native-build> \
  sh platform/desktop/build-mac-app.shs      # build/desktop/Simple Office.app
```

## Layout

```
src/       editor, ide, dap, office, office_cli, dashboard, llm_dashboard,
           file_explorer, console, scm, pdf_viewer, simple_viewer, game, test_runner
packages/  simple-ide, simple-office package manifests
platform/  vscode extension, mobile app, Mac desktop app
scripts/   spec conversion for CI
test/      01_unit, 02_integration, 03_system
doc/       research, plans, specs
```

## Testing

The released compiler has no `test` command. CI turns the specs into plain
modules (`scripts/native_specs.shs`), builds them with the released Linux compiler
and runs the programs. `test/specs_not_run.txt` lists each spec that CI does not
run, with the reason; CI fails when a spec is neither run nor listed.

With a full Simple toolchain, which has the test runner:

```bash
simple test test/01_unit
```

## Screenshots

| IDE (Liquid Dark) | Office (Aqua Light) |
|---|---|
| ![Simple IDE](doc/screenshots/ide_liquid_dark.png) | ![Simple Office](doc/screenshots/office_aqua_light.png) |

## License

Apache-2.0 - see [LICENSE](LICENSE).
