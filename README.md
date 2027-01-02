<p align="center"><img src="https://raw.githubusercontent.com/ormastes/simple/release/1.0.0/assets/brand/simple-iceman.svg" width="72" alt="Simple"></p>

# Simple IDE

An IDE and editor written in [Simple](https://github.com/ormastes/simple).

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
- **Dashboards** - agent and LLM dashboards
- **VS Code extension** - under `platform/vscode`
- Scaffolds: file explorer, console, source control, PDF viewer, Simple viewer, 2D/3D game support

## Quick start

```bash
simple compile src/ide/capabilities.spl --format=smf
```

The IDE entry point is `src/ide/main.spl`. Office development belongs in [Simple Office](https://github.com/ormastes/simple-office) (use `simple office word`; `writer` remains a compatibility alias).

## Layout

```
src/       editor, ide, dap, dashboard, llm_dashboard,
           file_explorer, console, scm, pdf_viewer, simple_viewer, game, test_runner
packages/  simple-ide package manifest
platform/  VS Code extension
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

![Simple IDE](doc/screenshots/ide_liquid_dark.png)

## License

Apache-2.0 - see [LICENSE](LICENSE).
