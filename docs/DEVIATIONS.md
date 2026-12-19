# Deviations from the original 7kaa 2.15.7 behaviour

Every deliberate difference between `sk_sim` (Classic ruleset) and the C++ reference goes here. Enhanced-ruleset changes are listed separately.

| # | Area | C++ location | Original behaviour | Rust behaviour | Reason | Mirrored in reference patch? |
|---|---|---|---|---|---|---|
| R1 | Save header (reference only) | `OGFILE.cpp` `GameFile::write_game_header` | Dereferences the player's nation; crashes when an all-AI demo game is saved | Not applicable (Rust has its own save format) | Lets the reference write state snapshots during `-demo` runs. Affects only the header's player name, race and colour, never game state. | Yes: `reference/patches/0001-ic-instrumentation.patch` |
| R2 | Instrumentation hook (reference only) | `OSYS2.cpp` `Sys::process` | n/a | n/a | `ic_after_frame()` writes traces and snapshots when `IC_*` variables are set; does nothing otherwise and reads no random numbers | Yes: same patch |

Rows prefixed `R` change only the C++ reference, to make it testable. Rows numbered without a prefix change the Rust port.

## Enhanced ruleset changes

| Flag | Description | Measured effect (A/B corpus) |
|---|---|---|
| | | |
