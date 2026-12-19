# 7 Kingdoms Reforged - The Iron Crown: rules for Claude sessions

A Rust and Bevy port of Seven Kingdoms: Ancient Adversaries (7kaa 2.15.7, GPL). Same rules, AI and gameplay. New 3D client, new UX, new multiplayer.

Read first: `docs/PORTING_PLAN.md` (architecture, phases, verification) and `docs/PORT_TRACKER.md` (file-by-file status).
C++ reference source: `reference/7kaa` (until it is vendored: `~/Downloads/7kaa-2.15.7`).

## Crates and boundaries

- `sk_formats`: legacy file readers. `sk_data`: typed game databases.
- `sk_sim`: the deterministic simulation. **No Bevy, no I/O, no time, no threads, no randomness except `SimRng`.**
- `sk_sim_diff`: differential harness against the instrumented C++ build.
- `sk_net`: lockstep protocol. `sk_server`: lobby and relay. `sk_client`: the Bevy app. `sk_assets`: asset CLI.
- `sk_client` reads sim state only through read-only views and `SimEvent`s, and changes it only by sending `Command`s.

## Porting rules (sk_sim)

1. **Port faithfully, do not redesign.** Keep the C++ control flow, function order and names (snake_case). Put a marker above each function: `// port of OUNITM.cpp: Unit::move_to()`.
2. One C++ file or class per session. Update its row in `docs/PORT_TRACKER.md` in the same change.
3. Globals become fields of `SimState`. Recno arrays become `RecnoArray<T>` with typed 1-based IDs, keeping slot reuse and iteration order. Never keep a reference across a call that can delete objects: re-fetch by ID.
4. Inheritance becomes a shared struct plus `enum ...Kind`. Virtual calls become `match`.
5. **Floats:** game state that is `float` in C++ stays `f32`. Write C++ promotions explicitly: `float * 0.5` in C++ is a double operation, so write `((x as f64) * 0.5) as f32`. Keep the C++ operation order. Float-to-int casts truncate the way C does. Note any value that could be NaN or out of range.
6. Banned in `sk_sim`: `std` `sin`/`cos`/`tan`/`atan2`/`exp`/`ln`/`powf` (use `libm`), `HashMap`/`HashSet` iteration (use `Vec`, `BTreeMap`, `IndexMap`), `rand`, `std::time`, `unsafe`, threads, and anything from Bevy.
7. `misc.random(n)` becomes `state.rng.random(n)`, the same LCG with `wrapping_mul`. Call it in exactly the same places and order as the C++. `misc2` (local random) is client-only.
8. UI side effects in C++ (`news_array.add…`, `se_ctrl.request`, `box.msg`, `disp_*`) become `SimEvent`s pushed to the frame's event buffer. Do not port drawing code into `sk_sim`.
9. `remote.new_send_queue_msg(MSG_X…)` call sites become the client building `Command::X`. `RemoteMsg::x()` handlers become `apply_command` arms in `sk_sim::command`.
10. A bug in the original stays, unless it crashes, is undefined behaviour, or breaks determinism. Every deliberate difference goes in `docs/DEVIATIONS.md` (what, why, the C++ location, and whether the reference patch mirrors it).
11. Improvements to rules or algorithms go only behind `Ruleset::Enhanced`, never in Classic code paths.

## Verification

- A ported module is `ported` when it compiles, clippy passes with `-D warnings`, and its unit tests pass. It is `verified` when the differential corpus for its milestone shows no new divergence.
- Fixing a divergence: start from the `sk_sim_diff` report (first frame, subsystem, fields). Read the C++ for that subsystem, fix the root cause, and add a regression test for that seed and frame. Do not loosen comparisons or add tolerances.
- Before finishing: `cargo fmt --all`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`, and the fast differential corpus once it exists.

## Client (sk_client, Bevy)

- Pin the Bevy version in the workspace `Cargo.toml`. Do not upgrade it in a feature session.
- Organise by plugin (`render::terrain`, `render::units`, `ui::panels`, `input::orders`…).
- Render positions come from sim pixel coordinates divided by 32 (one cell is one world unit), interpolated between the last two sim frames. Visual height never feeds back into the sim.
- UX features may only send commands the original game has. A new kind of order is a rules change (Enhanced ruleset).
- Use the original `*IF.cpp` / `*DRW.cpp` files as the spec for what information a panel shows, not for how it is drawn.

## Conventions

- Rust 2024 edition, stable toolchain. `thiserror` in libraries, `anyhow` only in binaries.
- Tests sit next to the code. Golden files go in `tests/golden/`.
- `crates/sk_formats/src/gamefile/records.rs` is generated from `OGF_REC.h` by `scripts/gen-gf-records.py`, and `crates/sk_data/src/db_records.rs` from the `*Rec` structs by `scripts/gen-db-records.py`. Do not edit them by hand.
- `sk_data` loaders read a `*Rec` field at its C++ offset with the length the C++ passes (`misc.atoi(rec->f, LEN)` becomes `rec.atoi(f, LEN)`), and store it in the C++ field's integer width.
- To compare simulation state with the reference, read its snapshots with `sk_formats::gamefile` and walk the fields with `Visit`.
- Licence: GPL-3.0-or-later (see LICENSE). Every new asset gets a line in `assets/LICENSES.md`.
- Commit messages: imperative mood, prefixed with the crate (`sk_sim: port OF_MINE.cpp FirmMine`).
