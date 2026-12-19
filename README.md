# 7 Kingdoms Reforged - The Iron Crown

A Rust and Bevy port of **Seven Kingdoms: Ancient Adversaries** (7kaa 2.15.7, GPL, from the 7kfans project), keeping the original rules, AI and gameplay, with a 3D client, modern UX and rebuilt multiplayer.

Status: Phase 0 (foundations). See [docs/PORTING_PLAN.md](docs/PORTING_PLAN.md) for the plan and progress, and [docs/PORT_TRACKER.md](docs/PORT_TRACKER.md) for the file-by-file status.

## Layout

| Path | What |
|---|---|
| `crates/sk_formats` | Readers for the legacy file formats (RES, RESX/SET, DBF, SPR, palettes, bitmaps, saved games and scenarios) |
| `crates/sk_data` | Typed game databases (`GameDb`), loaded from `STD.SET` and `RESOURCE/*.RES` as the game loads them |
| `crates/sk_sim` | The deterministic simulation (faithful port of the C++ rules and AI) |
| `crates/sk_assets` | `sk-assets` CLI: list and dump tables, print the typed databases, write the asset inventory, export sprites to PNG, inspect and diff saved games |
| `reference/7kaa` | The original C++ source, used as the behaviour reference |
| `reference/patches` | Instrumentation applied to the reference (traces and state snapshots) |
| `scripts/` | Build and run the reference, set up game data, generate the saved-game records from `OGF_REC.h` |
| `docs/` | Plan, tracker, deviations log, asset inventory |

## Getting started

Game data is GPL but large, so it is not in git. Copy it from a 7kaa 2.15.7 release:

```bash
scripts/setup-reference.sh ~/Downloads/7kaa-2.15.7
```

Build and test:

```bash
cargo test --workspace
```

Inspect the legacy data:

```bash
cargo run -p sk_assets -- tables
```

```bash
cargo run -p sk_assets -- export-sprites out/sprites
```

Build the C++ reference (macOS: `brew install sdl2-compat enet openal-soft`) and record an all-AI game (seed 1234, 365 days, a state snapshot every 90 days):

```bash
scripts/build-reference.sh
```

```bash
scripts/run-reference.sh 1234 365 90 out/ref/seed-1234
```

Inspect a snapshot or scenario, or compare two snapshots field by field:

```bash
cargo run -p sk_assets -- save out/ref/seed-1234/IC_D00360.SAV
```

```bash
cargo run -p sk_assets -- save-diff out/ref/seed-1234/IC_D00270.SAV out/ref/seed-1234/IC_D00360.SAV
```

Print the typed game databases (all of them, or one such as `unit_res` or `firm_res`) as RON:

```bash
cargo run -p sk_assets -- db firm_res
```

Two files are generated from the C++ headers, using sizes and offsets measured by the compiler: the saved-game records in `crates/sk_formats/src/gamefile/records.rs` (from `OGF_REC.h`) and the database record layouts in `crates/sk_data/src/db_records.rs` (from the `*Rec` structs). After changing those headers, rebuild the reference and regenerate them:

```bash
python3 scripts/gen-gf-records.py
```

```bash
python3 scripts/gen-db-records.py
```

## Licence

GPL-3.0-or-later. See [LICENSE](LICENSE). The original 7kaa code in `reference/7kaa` keeps its own licence (GPL-2.0-or-later, `reference/7kaa/COPYING`). Seven Kingdoms is a trademark of Enlight Software; this project is not affiliated with Enlight.
