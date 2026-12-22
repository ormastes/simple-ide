# Astra and the compute/media/display migration: merged plan

22 December 2026 KST. This repository's part of the Simple release 1.0.0 merged plan
(`ormastes/simple` PR #19513, `doc/03_plan/release/1.0.0/merged_session_plan_2026-12-22.md`;
SimpleOS part: `ormastes/simple-os` `doc/03_plan/os/display_scanout_merged_plan_2026-12-22.md`).

## State

- The media session's Astra lane produced the architecture and design only. They live in `ormastes/simple`:
  `doc/04_architecture/simple_gpgpu_display_drivers_codecs_playback.md` and
  `doc/05_design/simple_gpgpu_display_drivers_codecs_playback.md`.
- No IDE or office code changes are pending from these sessions. `simple/src/app/{ide,office,office_cli}` are `phase1_frozen`.

## Next

1. Adopt the shared compute, media and display APIs in Astra only after each one is qualified in Simple:
   D3D12 on physical AMD Windows, codec conformance, and SimpleOS scanout.
2. Until then, no Astra changes are planned.
