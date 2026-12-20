# Tracking — `simple-ide` (IDE & Office)

Use this repository's SDN files as the record of product work. Run the Simple tracking commands from this checkout.

- Bugs use the [base snapshot](bug/bug_db.sdn) and [per-bug SDN shards](bug/db/). Keep both paths when using the Simple tracking commands.
- Todos use [the todo database](todo/todo_db.sdn).
- Feature requests use [the feature database](feature/feature_db.sdn).

Use [GitHub Issues](https://github.com/ormastes/simple-ide/issues) for external reports and link them from the local records.

## Provenance from `ormastes/simple`
- Donor paths on `release/1.0.0` (`e4b3a8fa0fbc2dae61c081ce1db44860a0d17571`): `src/app/ide/` (22 files -> `src/ide/`) and `src/app/office/` (131 files -> `src/office/`).
- Preserves existing upstream `simple-ide` modules (`console`, `dap`, `dashboard`, `editor`, `file_explorer`, `game`, `lib`, `llm_dashboard`, `pdf_viewer`, `scm`, `simple_viewer`, `test_runner`, `platform/`, `doc/`, `LICENSE`).
