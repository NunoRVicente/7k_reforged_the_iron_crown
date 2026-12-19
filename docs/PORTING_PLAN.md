# 7 Kingdoms Reforged - The Iron Crown: porting plan for Seven Kingdoms: Ancient Adversaries

Source analysed: 7kaa 2.15.7 (GPL, from the 7kfans project).
Target: Rust, with Bevy for the client, 3D graphics, a rebuilt multiplayer, and the same rules, AI and gameplay.
Implementation: Claude Code sessions, steered and reviewed by the project owner.

Companion files:
- [`PORT_TRACKER.md`](PORT_TRACKER.md) lists all 281 C++ files with their size, layer, Rust target and milestone.
- [`../CLAUDE.md`](../CLAUDE.md) holds the rules every Claude session follows in this repository.

---

## 1. Summary

The C++ code is about 200,000 lines (227,000 with headers). About 108,000 of them are the simulation and AI, which hold the rules that make the game what it is. The rest is a fixed 800×600, 8-bit palette renderer, a hand-built UI, platform code and a peer-to-peer multiplayer layer.

The plan rests on four decisions:

1. **Split the simulation from the presentation.** `sk_sim` is a pure-Rust, headless, deterministic crate with no Bevy in it. It is a line-by-line faithful port of the C++ rules and AI. Bevy is only the shell around it: rendering, input, UI, audio and networking.
2. **Prove fidelity by machine, not by eye.** The original game already has a headless all-AI mode (`-demo -noif -rnd <seed>`), per-object checksums (`crc_store`) and replay files. We instrument the C++ build to dump state each frame, then run the Rust simulation on the same seeds and replays and require identical state, frame by frame. This is what makes it safe to let Claude port 100k lines.
3. **Keep deterministic lockstep for multiplayer, but rebuild everything around it:** a typed command protocol, a relay and lobby server so NAT stops mattering, cross-platform float determinism, desync detection with state diffs, reconnection, and replays.
4. **Move to 3D in two stages.** First a 3D terrain with the original sprites as billboards, so the game is playable early. Then 3D models replace them one by one through an asset manifest. The logical grid of 32-pixel cells does not change, so the visuals can never change the rules.

"Improve the algorithms" is handled as an opt-in **Enhanced ruleset**: things like better pathfinding and group movement, selected in the game settings. Classic mode stays bit-faithful to the original. Anything that changes game outcomes is opt-in and recorded.

Rough size: a playable single-player alpha in about 6 to 8 months, multiplayer beta at 9 to 12 months, and a full 3D 1.0 at 14 to 20 months. This assumes one or two people driving Claude full time, with art in parallel. Art is the largest cost outside the code (section 12).

---

## 2. What the source analysis found

### 2.1 Composition

| Subsystem | Approx. lines | Notes |
|---|---:|---|
| Units (movement, combat, actions, ships, caravans, gods, monsters) | 36k | `OUNIT*`, `OU_*`, `OSPRITE*` |
| Reports, menus, widgets, input | 31k | `OR_*`, `OGAM*`, `OBUTT*`, `OPOWER`, `OMOUSE` |
| Firms (buildings) | 23k | 10 firm types, `OFIRM*`, `OF_*` |
| Nations, spies, diplomacy, news | 18k | `ONATION*`, `OSPY*`, `OTALK*`, `ONEWS*` |
| World, map generation, nature, bullets | 18k | `OWORLD*`, `OGENMAP`, `OPLASMA`, weather, fire, tornado |
| AI | 16k + per-object AI files | `OAI_*` (24 files), `*AI.cpp`, `OF_*2.cpp` |
| Graphics, audio, platform, main loop | 16k | SDL2, OpenAL, `imgfun` blitters |
| Multiplayer | 14k | ENet, lobby, `OREMOTE*`, CRC |
| Town | 12k | `OTOWN*`, `OTownNetwork` |
| Resources and databases | 11k | RES archives, DBF tables, LZW |
| Save/load | 9k | `OGFILE*`, `OGF_REC` (versioned records) |
| Pathfinding | 7k | `OSPATH` (A*), `OSPRE*` (smoothing, reuse), regions |

The C++ code is classic late-90s OOP. There are 135 `extern` globals (`unit_array`, `firm_array`, `nation_array`, `world`, `info`, `misc`…). Objects live in `DynArrayB` arrays and refer to each other by 1-based **record numbers** (`short recno`), not pointers. That suits Rust well: recno arrays become `RecnoArray<T>` and the globals become one `SimState` passed as `&mut`.

The files are already mostly split by concern. Each object type has core, AI (`*AI.cpp`, `OF_*2.cpp`), interface (`*IF.cpp`) and drawing (`*DRW.cpp`) files, so the sim/client cut follows the existing file boundaries.

### 2.2 Runtime model (the part we must reproduce exactly)

- `Sys::main_loop` (`OSYS.cpp`) calls `Sys::process()` (`OSYS2.cpp`) once per **simulation frame**. The frame rate is the game speed setting (`config.frame_speed`, 0 to 9 levels). It is not tied to the display.
- Fixed processing order per frame: `unit_array → firm_array → town_array → nation_array → bullet_array → world → tornado_array → snow_ground_array → rock_array → dirt_array → effect_array → war_point_array → firm_die_array`.
- **10 frames make one game day** (`FRAMES_PER_DAY`). On day change: `info.next_day → world.next_day → site_array → rebel_array → spy_array → sprite_res.update_speed (weather) → raw_res → talk_res → region_array`.
- `disp_frame()` is called from inside `process()`, with the random seed locked so that drawing cannot consume synchronised random numbers. The Rust port turns this into a type rule: the sim owns its random generator, and the client cannot reach it.

### 2.3 Determinism facts (critical)

| Fact | Where | Consequence for the port |
|---|---|---|
| Random generator is a 32-bit LCG: `seed = 0x015a4e35*seed + 1`, result `max*((seed>>16)&0x7FFF)/0x8000` | `OMISC.cpp` `Misc::random` | Port exactly with `wrapping_mul`. The C++ relies on signed overflow, which is undefined behaviour. |
| Two generators: `misc` (synchronised) and `misc2` (local only), plus `lock_seed()` guards | `OMISC.h`, `OSYS.cpp` | `SimRng` lives in `SimState`. `LocalRng` lives in the client. The compiler enforces the split. |
| **Floats in game state**: `Nation::cash/food/reputation`, `Unit::hit_points`, `Town::race_loyalty_array/race_resistance_array`, import/profit statistics | `ONATIONB.h`, `OUNIT.h`, `OTOWN.h` | Keep `f32` and reproduce the exact C++ evaluation order and type promotions (`float * 0.5` is a **double** operation in C++). Rust does not fuse multiply-add on its own, so IEEE `f32` + − × ÷ √ give the same result on x86-64 and ARM. This is how we lift the original "multiplayer is x86 only" limit. |
| Transcendental math in the simulation: `sin`/`cos` in tornado movement and damage offsets | `OTORNADO.cpp` | Use the `libm` crate (pure Rust, identical on every platform), or tables, in the sim. `std` `sin`/`cos` are banned in `sk_sim`. Lightning and rain are visual only. |
| Pathfinding has a **per-frame node budget** (`seek_path.reset_total_node_avail()` after the unit pass) | `OSPATH.cpp` | The budget is part of the rules, because it decides which units find paths this frame. Classic mode keeps it. |
| Iteration order is array order, and deleted slots are skipped | `DynArrayB` | `RecnoArray` must keep slot reuse and iteration order exactly. Never iterate a `HashMap` in the sim. |
| Multiplayer checks per-object CRCs every `delay+3` frames | `OMP_CRC.cpp`, `OCRC_STO.cpp` | Port the CRC records first, as a free per-frame hash for differential tests. |
| `#pragma pack(1)` classes, some raw-memory saves (`file_write((char*)this + sizeof(Unit), …)`) | `OUNIT.h`, `OGFILE3.cpp` | Legacy save import needs explicit layouts. The new save format is serde-based. |

### 2.4 Assets and data formats

| Format | Files | Content | Plan |
|---|---|---|---|
| `.SET` | `RESOURCE/STD.SET` | Packed dBase (DBF) tables: 34 databases such as `UNIT`, `FIRM`, `TECH`, `RACE`, `SPRITE`, `SFRAME`, `SACTION`, `TOWNLAYOUT`, `TOWNSLOT`, `TERRAIN`, `MONSTER`, `GOD`, `RAW`… | `sk_formats::set`, `sk_formats::dbf` read them into typed `sk_data` structs. Also export to RON for review and modding. |
| `.RES` / RESX | `RESOURCE/*.RES` (107) | Indexed archives: interface bitmaps (`I_*.RES`), terrain (64×64 tiles), hills, rocks, plants, fonts, palettes, help, tutorial text | `sk_formats::res`. Re-export as PNG atlases. |
| `.SPR` | `SPRITE/*.SPR` (97) | RLE-compressed 8-bit frames with a transparent colour key. Frames are indexed by `SFRAME` (action, 8 directions, frame number, offset). | Decoder ported from `imgfun/generic/IB_*`. Output RGBA atlases plus a mask channel for nation-colour remapping. |
| `.COL` / `PAL_*.RES` | palettes | 256-colour palettes. Nation colours are done by colour-remap tables (`OCOLTBL`). | Decode palettes. Bake team colour into a mask texture. |
| `.ICN` | `IMAGE/*` | Full-screen pictures (menus, race portraits, credits) | PNG. Use as concept art and UI backdrops. |
| `.SCN` + `.SCP` + `.SCT` | `SCENARIO`, `SCENARI2` (≈38 scenarios) | **Scenarios are saved games** loaded by `game_file.load_game`, with a picture and text | The legacy save reader is required for scenarios, not optional. |
| `.WAV` | `SOUND`, music package | Effects and music | Load directly. Check the licence of the separate `7kaa-music` package. |
| `po/` | 7 translations (de, eo, es, fr, pl, pt_BR, ru) | gettext catalogues | Convert to Fluent, or load `.po` directly. Keep the translators' work. |
| `doc/` | LaTeX manual | Game manual | Feeds the in-game encyclopedia and tooltips. Also a source of truth for Claude on intended mechanics. |

The `tools/` folder has Perl and C utilities (`libdb`, `deresx`, `fontdump`, `rpldump`, `dbfdump`). They are the quickest specification of each format, and `sk_formats` tests should match their output.

### 2.5 Rendering

- 800×600 pixels, 8 bits per pixel, palette. The world view is 576 px wide (18 cells × 32 px). The rest is fixed side panels.
- Top-down 3/4 view on a square grid. One location (cell) is 32×32 px. Terrain tiles are 64×64. Maps are up to **200×200** cells (`World::max_x_loc`), with 120×120 also used.
- **The world has no elevation in the rules.** Hills, rocks and plants are images over terrain types, and walkability comes from the terrain type and the occupants of each cell (`Location`: terrain, cargo recno for ground and air, fire level, flammability, power nation, region id, visibility level). Any 3D height we add is cosmetic.
- Sprites have 8 directions and actions (idle, move, attack ×3, die), with ships and air units on separate layers (`cargo_recno`, `air_cargo_recno`).
- Fog of war: per-nation `visit_level` that fades from full to zero, plus an explored mask.

### 2.6 Multiplayer and why it is broken

- **Topology:** ENet over UDP, full mesh peer-to-peer, port 19255. LAN discovery by broadcast. Internet play depends on a 7kfans "service provider" (monitor port) for session listing and **NAT punching**, and on a libcurl login against the 7kfans forum.
- **Model:** deterministic lockstep. Each player's commands for frame *N* run at frame *N + delay*, with a delay of up to 8 frames (`MAX_PROCESS_FRAME_DELAY`). Every peer must have every other peer's frame before it can step (`Sys::is_mp_sync`).
- **Wire format:** about 110 message types (`MSG_UNIT_MOVE`, `MSG_FIRM_*`, `MSG_SPY_*`, `MSG_NATION_*`…), dispatched through a function-pointer table, as raw C structs with `uint16` length prefixes.

Why it fails in practice:
1. Float state makes desyncs likely across compilers and CPUs ("multiplayer: x86 only").
2. It depends on 7kfans web services and NAT punching, which fail behind modern NATs and CGNAT.
3. A full mesh needs every pair of players to connect, so one bad link stalls the game.
4. A desync is fatal. There is no state diff, no recovery, no reconnection, no late join.
5. Raw struct packets are fragile across builds.

### 2.7 Built-in tools we will reuse

- `-demo -noif -rnd <seed> -speed <n>` runs a **headless all-AI game** (`battle.run(0)` with no player nation). This is a free source of full-game regression cases.
- `ReplayFile` (`7KRP` format) records the command queue. `rpldump` reads it.
- `crc_store.record_all()` gives per-object checksums. `DEBUG_LONG_LOG` logs every step, including the random seed between subsystems (`LOG_MSG(misc.get_random_seed())`).

---

## 3. Guiding principles

1. **Rules are sacred in Classic mode.** The port reproduces the C++ behaviour, quirks included, unless a behaviour is a crash or undefined behaviour. Every deliberate difference goes in `docs/DEVIATIONS.md` with the reason, and, where possible, the reference build gets the same patch so differential tests stay exact.
2. **Port, then modernise.** Never translate and redesign in the same step. A system is first ported and verified, and only then improved behind a flag.
3. **The simulation never knows about presentation.** No Bevy, no time, no I/O, no threads, no hash-map iteration, no `std` transcendental functions in `sk_sim`.
4. **Every claim is checked by a test.** Claude's output is accepted when the differential harness, unit tests and clippy pass, not when it looks right.
5. **Small, traceable steps.** One C++ file or class per port session, with `// port of OUNITM.cpp: Unit::move_to()` markers, so a reviewer can put the two side by side.

---

## 4. Target architecture

### 4.1 Cargo workspace

```
7k_reforged_the_iron_crown/
├─ crates/
│  ├─ sk_formats/      # RES, RESX, SET/DBF, SPR, ICN, COL, fonts, LZW, 7KRP replays, legacy .SAV/.SCN reader
│  ├─ sk_data/         # typed game databases (UnitInfo, FirmInfo, TechInfo, RaceInfo…) and RON export
│  ├─ sk_sim/          # deterministic simulation: world, units, firms, towns, nations, spies, AI, nature
│  ├─ sk_sim_diff/     # differential harness against the C++ reference (state dumps, first-divergence finder)
│  ├─ sk_net/          # lockstep protocol, Command codec (serde + postcard), transports, session state
│  ├─ sk_server/       # lobby + relay server binary (tokio), headless, Docker-ready
│  ├─ sk_assets/       # CLI: legacy assets → PNG atlases, sprite manifests, glTF manifest validation
│  └─ sk_client/       # Bevy app: render, camera, input, UI, audio, i18n, settings, lobby
├─ reference/          # 7kaa C++ as a git submodule + our instrumentation patches + build scripts
├─ assets/             # generated (git-ignored) and authored (3D models, UI art) assets
├─ docs/               # this plan, tracker, deviations, format specs, ADRs
└─ CLAUDE.md
```

The project is a derivative of GPL code, so it must be GPL. **Decided: GPL-3.0-or-later** (allowed because 7kaa is GPL-2.0-or-later). Bevy (MIT/Apache-2.0) is compatible.

### 4.2 Why the simulation is not built on Bevy ECS

The rules are about 100k lines of tightly coupled object code. A unit's step reads and writes firms, towns, nations and the world through globals, in a fixed order. Bevy ECS adds borrow-checked queries, parallel schedules and entity IDs, and none of those match that. Forcing the port into ECS would mean rewriting the logic instead of porting it, and would break both determinism and differential testing.

So `sk_sim` uses plain data. Bevy keeps everything it is good at: rendering, UI, input, assets, audio and scheduling the client. A thin sync layer mirrors sim objects into Bevy entities for display.

### 4.3 Mapping C++ to Rust inside `sk_sim`

| C++ | Rust |
|---|---|
| `DynArrayB` + `short recno`, `is_deleted()` | `RecnoArray<T>`: `Vec<Option<T>>` with 1-based typed IDs (`UnitId(NonZeroU16)`) and the same slot reuse and iteration order |
| 135 globals (`unit_array`, `world`, `info`, `misc`…) | One `SimState` struct. Functions take `&mut SimState` or split borrows. No `static mut`. |
| `class UnitMarine : public Unit` + 31 virtuals | `struct Unit { common…, kind: UnitKind }` with `enum UnitKind { Normal, Caravan(..), Marine(..), God(..), Monster(..), Vehicle(..), ExpCart(..) }`. Virtuals become `match`. The same pattern applies to `Firm` (10 kinds) and `Bullet` (3 kinds). |
| Pointer obtained from an array then used after another call that may delete | Re-fetch by ID after each call. The borrow checker will surface most of these. Each one gets a test. |
| `misc.random()` | `state.rng.random(max)`, same LCG |
| `float` | `f32`, with C++ promotions written out explicitly (`(x as f64 * 0.5) as f32`) |
| `char name[N]` | `ArrayString<N>` or `String`. Only legacy I/O sees fixed bytes. |
| UI side effects inside the sim (`news_array.add`, `se_ctrl.request`, `box.msg`) | The sim emits **`SimEvent`s** (news, sound, visual effect, alert) into a per-frame buffer. The client consumes them. |
| `remote.new_send_queue_msg(MSG_UNIT_MOVE, …)` at the call site | The client builds `Command::UnitMove { … }`. The sim applies commands at the start of their scheduled frame, in player order. |

### 4.4 Simulation API

```rust
let mut sim = Sim::new(GameSettings { seed, map_size, nations, ruleset: Ruleset::Classic, .. }, &game_data);
loop {
    sim.step(&commands_for_this_frame);    // exactly one C++ Sys::process()
    let events = sim.drain_events();       // news, sounds, effects, alerts
    let hash   = sim.state_hash();         // for desync checks and diff tests
}
sim.save(&mut writer)?; Sim::load(&mut reader, &game_data)?;
```

The client reads `&SimState` through read-only view functions. These replace the C++ `disp_*` and `*IF.cpp` queries, such as "what does the firm panel show".

### 4.5 Client loop (Bevy)

- `FixedUpdate` is not used for the sim. A `SimDriver` resource steps the sim at `frame_speed` Hz in single player, or when the lockstep turn is complete in multiplayer, at most N steps per render frame.
- Rendering **interpolates** between the last two sim frames (positions, facing, animation time), so movement is smooth at any monitor refresh rate even though the sim runs at about 10 to 30 Hz.
- Each sim frame, the sync system creates, updates and despawns Bevy entities from sim IDs (`SimEntity(UnitId)` component).

---

## 5. Verification strategy (the core of Claude-driven porting)

### 5.1 Reference build (Phase 0)

1. Vendor 7kaa 2.15.7 as `reference/` and build it on macOS and Linux with SDL2, ENet and OpenAL, or in a Linux container to avoid display issues.
2. Add an **instrumentation patch**, kept as a `.patch` file:
   - `--dump-state <dir> --dump-every <n>`: after each `Sys::process()`, write a canonical binary or JSON dump of all simulation state, field by field from the `OGF_REC`/CRC record definitions, plus the random seed after each subsystem.
   - `--max-days <n>`: quit after N game days.
   - A truly headless mode: no SDL window, using the existing `-noif` path.
   - A scenario or save-file runner: load `.SCN`/`.SAV`, then run headless.
   - Replay playback headless (`remote.is_replay()`), to cover commands from human players.
3. Fix only undefined behaviour that makes the reference itself non-deterministic, and record each fix in `DEVIATIONS.md`.

### 5.2 Corpus

- **AI-versus-AI games:** hundreds of seeds × map sizes × nation counts × difficulty, run for 5 to 100 game years. They cover economy, war, diplomacy, espionage, research, monsters and rebellion for free.
- **Scenarios:** all bundled `.SCN` files, each run for K days.
- **Replays:** record human games in the reference build (owner plus volunteers) for player-only commands such as caravan routes, spies and ship loading.
- **Targeted micro-scenarios:** small saves set up for one mechanic (a spy mission, a ship unloading, a town rebellion).

### 5.3 Harness (`sk_sim_diff`)

- Run C++ and Rust on the same input. Compare the state hash every frame. On the first mismatch, load both full dumps and report **the first divergent frame, the subsystem (from the per-subsystem seed log) and the exact fields**, for example `frame 18342, after town_array.process, Town#12.race_loyalty_array[3]: 54.30001 vs 54.3`.
- This report is the input of a Claude "fix divergence" session (section 10.3).
- CI runs a fast corpus (about 60 seeds × 2,000 frames) on every PR, and the full corpus nightly on Linux x86-64, macOS ARM and Windows x86-64. This also proves cross-platform determinism for multiplayer.

### 5.4 Milestone order inside Phase 1

The port goes leaf-first, and each milestone has its own diff target, so divergence is always local:

| Milestone | Content | Exit test |
|---|---|---|
| **M0 Core** | `RecnoArray`, `SimRng`, date and calendar, settings, skills, state hash, `SimEvent`, command skeleton, `sk_data` complete | RNG streams equal. Databases load and match `dbfdump`. |
| **M1 World** | Map generation (plasma, hills, rocks, plants, sites, regions), initial nation and town placement (`OBATTLE`) | Frame-0 state identical for 500 seeds |
| **M2 Units and movement** | Sprite and unit base, movement, A* with node budget, path smoothing and reuse, idle, ships | Movement-only replays identical. AI games identical until the first non-movement divergence. |
| **M3 Economy** | Towns (growth, loyalty, taxes, links, layouts), all firms, mines, factories, markets, caravans and trade, harbours | 5-year AI games identical with combat disabled in both builds |
| **M4 Combat** | Attack logic, bullets, projectiles, defence, rebels, firm destruction, war points | Full AI games identical to year 10 |
| **M5 Nations** | Diplomacy (`TalkRes`), treaties, reputation, spies, research, gods, Fryhtans and lairs, independent towns and units, news events | Full AI games identical to year 30 |
| **M6 AI** | All `OAI_*` and per-object AI (runs inside the sim) | Full AI games identical to the end, for 100% of the corpus |
| **M7 Nature** | Weather, fire, tornado, lightning damage, snow | Weather-enabled corpus identical |
| **M8 Save/Load** | New serde save format, legacy `.SAV`/`.SCN` reader (all `OGF_REC` versions, including version 1) | All bundled scenarios load, and their runs match the reference |

In practice M3 to M6 overlap, because AI code is reached from everywhere. The harness supports **stubbing**: running both builds with a subsystem disabled through instrumentation flags. That lets each milestone be verified on its own.

---

## 6. 3D graphics plan

### 6.1 Principles

- **Readability beats spectacle.** It is an RTS, so the camera defaults to a fixed-angle perspective with a low field of view (or orthographic as an option), at roughly the original's 3/4 angle. Rotation and zoom are limited and can be reset with one key.
- One sim cell is one world unit. Visual positions come from sim pixel coordinates divided by 32, interpolated.
- Height is cosmetic. A heightmap made from the generator's plasma altitude and terrain types gives rolling land, coasts and hills, but units always stand on the visual surface and the rules never see it.

### 6.2 Stage A: 3D world with original art (fast path to playable)

- **Terrain:** a chunked mesh from the 200×200 grid with a splat-map shader blending the original terrain tiles (upscaled), plus water with an animated shader for sea cells. Shorelines come from the terrain sub-type masks.
- **Units and projectiles:** camera-facing billboards from the decoded `.SPR` atlases, choosing the direction frame from the angle between camera and unit, with nation colour applied by the mask in the shader.
- **Buildings and towns:** billboards or flat-projected quads from the firm and town bitmaps, laid out from `TOWNLAYOUT`/`TOWNSLOT`.
- **Fog of war:** a texture updated from `visit_level` and the explored mask, sampled by terrain and object shaders.
- **Minimap:** a render-to-texture of a simplified terrain plus dots.

This gives a full-feature playable client early, and a fallback for any object that has no model yet.

### 6.3 Stage B: full 3D assets

- `assets/manifest.ron` maps each sprite or firm code to `{ model.glb, scale, animations: { idle, walk, attack1..3, die }, team_color_material, fallback: billboard }`.
- Animation sync: the sim's `cur_action` and `cur_frame / frame_count` set the clip and its normalised time, so animation stays tied to the rules (attack impact frames line up). Facing is smoothed between the 8 directions for display only.
- **Inventory to build** (exact counts come from `sk_assets` in Phase 0): about 10 races × (peasant/labourer, infantry, general/king) unit sets; siege and war machines (catapult, ballista, cannon, and the others); ships (transport, caravel and similar); caravans; 13 Fryhtan monster types and their lair structures; 10 race gods (Greater Beings); about 10 firm types × race variants × construction states and destroyed state; town building sets per race; walls; trees, plants, rocks, mines and raw sites; projectiles and effects.
- **Pipeline:** Blender → glTF 2.0 (`.glb`), shared rigs per body type to reuse animations, a style guide (stylised, readable silhouettes, strong team-colour areas), LODs, and an `sk_assets validate` CI check for scale, pivots, clip names and team-colour material slots.
- **Sourcing:** commissioned or community artists, kits under compatible licences, and AI-assisted 3D generation for prototypes and placeholders. Every asset's licence is recorded in `assets/LICENSES.md`.
- **Effects** (Bevy plus a particle crate such as `bevy_hanabi`): fire spread, smoke, rain, snow, lightning, tornado, explosions, god powers, all driven by `SimEvent`s and sim state.
- **Lighting:** a cosmetic day/night cycle and weather lighting, with shadows and ambient occlusion within Bevy's PBR. Graphics presets (Low to Ultra) keep low-end laptops supported.

---

## 7. User experience plan

Rule: **UX features may only issue commands the original game already had.** Anything else (a new kind of order) is a rules change and goes through the Enhanced ruleset.

- **Resolution-independent UI** in Bevy UI. Panels mirror the original information (unit, firm, town, nation panels, the 10 report screens: nation, military, economy, trade, tech, spy, town, rank, news, AI). The layout is modern: bottom HUD and contextual side panel, with UI scaling.
- **Selection and orders:** box select, double-click to select same type, control groups (Ctrl+1..9), a hotkey for idle units, a right-click context order with a preview cursor, and a waypoint preview. Waypoints and multi-order queues are implemented on the client as sequences of existing commands, so they stay lockstep-safe.
- **Information:** rich tooltips (costs, production, loyalty breakdown) computed by read-only sim views, an alerts feed fed by `SimEvent`s, a news ticker, and an encyclopedia built from the manual and `ENCYC` art.
- **Accessibility:** key rebinding (`leafwing-input-manager` or Bevy's input mapping), colour-blind team palettes, text scaling, and pause at any game speed in single player.
- **Localisation:** keep the 7 `po` translations and the diplomacy text tables (`OTALKENG/FRE/GER/SPA`).
- **Onboarding:** port the tutorials (`TUTORIAL/`, `TUT_*.RES`) as scripted overlays, then modern contextual hints.
- **Quality of life:** auto-save rotation, save previews, quick save/load, a replay viewer with a timeline, observer mode, and game-speed presets.

---

## 8. Algorithm improvements (Enhanced ruleset)

All of these come after the Classic port is verified. Each one is a `Ruleset` flag stored in saves, replays and multiplayer settings, with A/B AI-vs-AI statistics against Classic (win rates, game length, economy curves) so balance drift is measured, not guessed.

| Area | Classic behaviour | Enhanced candidate | Changes outcomes? |
|---|---|---|---|
| Pathfinding | A* with a per-frame node budget, so units can fail or wait. Squared-distance heuristic. | Hierarchical pathfinding over the existing `region_array` plus cached flow fields for groups, without the budget | Yes (units arrive more reliably) |
| Group movement | Units path one by one and block each other (`OUNITHB`) | Formation-aware movement and local avoidance on the grid | Yes |
| Target and threat search | Scans by radius | Spatial hash per nation | No, if the tie-break order is kept |
| AI | 16k lines of rule-based AI with known exploits | Classic AI kept as "Classic" difficulty, plus improved AI levels (better wall-ins, sea logistics, spy use) | Yes, opt-in per AI player |
| Performance | Single-threaded | Read-only parallel work outside the sim step (fog texture, minimap, UI views). The sim stays single-threaded and deterministic. | No |

Performance is not a real problem at 200×200 and a few thousand units on modern hardware. The work goes into **behaviour quality**, not speed.

---

## 9. Multiplayer plan

### 9.1 Model

Keep **deterministic lockstep** (it is how the game was designed, it needs little bandwidth with up to 7 players, and it makes replays free). Rebuild the rest:

- **Typed protocol:** `enum Command` with about 110 variants that mirror the `MSG_*` list, encoded with serde and postcard, with versioned envelopes `{ protocol_version, game_build_hash, frame, player, commands }`. Every command is validated before it is applied (it must be the sender's nation and refer to a live object). The original trusted all peers.
- **Topology:** a **relay server** (`sk_server`) by default. Clients only open outbound connections, so NAT problems disappear. The server orders and broadcasts turns and never simulates. Direct LAN host mode uses the same protocol, with the host acting as relay.
- **Transport:** a `Transport` trait. The first implementation is QUIC (`quinn`) or WebSocket. WebRTC (`matchbox`) is an option if a browser build is wanted later. Steam networking is an optional extra.
- **Turn timing:** adaptive input delay from measured RTT (the original used a fixed delay of up to 8 frames). Slow-player handling: a "waiting for…" banner, then a vote to drop that player, who becomes AI-controlled.
- **Desync handling:** exchange the state hash every N frames. On mismatch, every client uploads a full dump to the server, the server runs the `sk_sim_diff` first-divergence report and keeps it as a bug artefact, and players are offered a resync from the host's state.
- **Reconnection and late join:** send a save snapshot plus the buffered commands since that frame, and the client fast-forwards. This works because the sim is deterministic and save/load is exact.
- **Lobby:** game list, password, chat, ready check, map and seed and ruleset settings, race and colour selection, spectators. No dependency on 7kfans services. Optional accounts later.
- **Replays:** every game writes `seed + settings + command log`. The viewer can scrub by re-simulating from periodic snapshots.

### 9.2 Cross-platform determinism gate

Multiplayer ships only after the nightly corpus is hash-identical on Linux x86-64, macOS ARM64 and Windows x86-64, plus a 4-player soak test across three OSes for 2 hours with zero desyncs.

---

## 10. How Claude implements this

### 10.1 Session types

| Session | Input | Output | Done when |
|---|---|---|---|
| **Format reader** | A format, its C++ loader, the matching `tools/` script | `sk_formats` module plus tests against real files | Matches the tool's dump |
| **Port unit** | One C++ file or class (from `PORT_TRACKER.md`), plus the headers it needs | A Rust module with `// port of` markers, unit tests, the tracker row set to `ported` | Compiles, clippy clean, unit tests pass, no new divergence in the harness |
| **Fix divergence** | An `sk_sim_diff` first-divergence report | The minimal fix, plus a regression test for that frame | That corpus case passes |
| **Client feature** | A UI or render spec, plus the C++ `*IF.cpp` / `*DRW.cpp` as reference | A Bevy plugin | Screenshot review by the owner, plus interaction tests |
| **Asset integration** | A model or animation set | A manifest entry | `sk_assets validate` passes, plus an in-game check |
| **Review** | A PR | Findings (the `/code-review` skill) | No open important findings |

### 10.2 Parallelism

- Phase 0 is sequential (foundations and interfaces).
- Once M0 and M2 are done, the work splits into **parallel worktree sessions by milestone and file group**: economy, combat and nation subsystems in parallel, each owning its files in the tracker, while client sessions build on the read-only sim views.
- AI (M6) is split by `OAI_*` file across parallel sessions once M5 lands.
- Shared types (`SimState` fields, `Command`, `SimEvent`) change only in dedicated "interface" sessions, to avoid merge conflicts.

### 10.3 Standard prompts (keep them in `docs/prompts/`)

- *Port unit:* "Port `src/OF_MINE.cpp` (FirmMine, non-AI parts) into `crates/sk_sim/src/firm/mine.rs` following CLAUDE.md. Keep the function order and names (snake_case), add `// port of` markers, write explicit float promotions, emit `SimEvent`s instead of UI calls, and add unit tests for production and stock limits. Update PORT_TRACKER.md."
- *Fix divergence:* "Here is the sk_sim_diff report [...]. Find the earliest cause (read the C++ at the reported subsystem), fix the Rust to match, add a regression test from this seed and frame, and do not change unrelated behaviour."

### 10.4 Guardrails

- `sk_sim` lint wall: `#![forbid(unsafe_code)]`, plus clippy `disallowed_methods` for `f32::sin`, `f32::cos`, `f32::powf`, `HashMap::iter`, `std::time` and `rand`. A test fails if `sk_sim` depends on `bevy`.
- Required in CI: `cargo fmt --check`, `cargo clippy -D warnings`, `cargo test`, the fast differential corpus, and `cargo deny` (licences).
- `DEVIATIONS.md` and `PORT_TRACKER.md` are updated in the same PR as the code.

---

## 11. Phased roadmap

Durations assume one or two people driving Claude, with art in parallel from Phase 2. They are estimates to revisit after Phase 0.

| Phase | Scope | Approx. duration | Exit criteria |
|---|---|---|---|
| **0 Foundations** | Workspace, CI, CLAUDE.md, instrumented reference build, headless dumps, corpus generator, `sk_formats` (SET/DBF, RES, SPR, palettes, ICN, fonts), `sk_data`, `sk_assets` export, asset inventory, a Bevy asset viewer (sprites in 3D on a grid) | 4–6 weeks | Every legacy asset decodes. Reference dumps are reproducible. Asset counts known. |
| **1 Simulation port** | M0 to M8 (section 5.4) | 4–6 months (M3–M6 in parallel sessions) | 100% of the corpus identical, including scenarios and replays |
| **2 Vertical slice client** (starts after M2) | 3D terrain, billboards, camera, selection, orders → `Command`, interpolation, a minimal HUD, sound events, single-player new game | 2–3 months, in parallel with Phase 1 | A full single-player game from start to victory is playable |
| **3 Full client and UX** | All panels and reports, menus, scenarios, tutorials, encyclopedia, hall of fame, settings, rebinding, i18n, save/load UI, replay viewer | 2–3 months | Feature parity checklist against the original complete |
| **4 Multiplayer** (starts after M6) | `sk_net`, `sk_server`, lobby, adaptive delay, desync tooling, reconnection, cross-platform gate | 2–3 months | 9.2 gate passes. Public beta. |
| **5 3D art** (starts in Phase 2) | Stage B models, animations, effects, lighting, graphics presets | 6–12 months, mostly art | All manifest entries use models. Billboard fallback unused. |
| **6 Enhanced ruleset and release** | Section 8 items, A/B balance runs, performance, packaging (Windows, macOS notarised, Linux), docs | 2 months | 1.0 |

**Main milestones:** a playable single-player alpha around month 6–8, multiplayer beta around month 9–12, 3D 1.0 around month 14–20.

---

## 12. Risks and mitigations

| Risk | Impact | Mitigation |
|---|---|---|
| The C++ relies on undefined behaviour (uninitialised reads, out-of-bounds reads, signed overflow) that happens to be deterministic | The port cannot match without copying the undefined behaviour | Run the reference under ASan and UBSan in Phase 0. Fix it in both builds and record it in `DEVIATIONS.md`. |
| Float divergence from x87 or `-ffast-math` in the reference | Hash mismatches that are noise | Build the reference with SSE2 and no fast-math (`-ffp-contract=off`). Treat the reference flags as part of the spec. |
| AI port size and coupling (≈22k lines) | Long tail of divergences | Stub flags. Per-file sessions. AI-vs-AI corpus as the main oracle. |
| Bevy API churn (a new 0.x every 3 to 4 months) | Upgrade cost | Pin a version (currently 0.20). Keep Bevy out of `sk_sim`. One upgrade session per Bevy release, after a release has had a patch. |
| 3D art volume and style consistency | Schedule and cost | Stage A billboards ship first. Shared rigs. A style guide. Prioritise by on-screen frequency (peasants, soldiers, the common firms). |
| 3D readability in a dense RTS | Worse gameplay than 2D | Fixed-angle default camera, outlines on selection, team-colour rims, early playtests from Phase 2 |
| Licence: GPL obligations, the separate music package licence, the "Seven Kingdoms" trademark (Enlight) | Distribution problems | Publish the source under GPL. Check the music licence. Brand as "7 Kingdoms Reforged - The Iron Crown" with "based on Seven Kingdoms: Ancient Adversaries (GPL)" credit, and check trademark use with Enlight or 7kfans before using the original name in marketing. |
| Legacy save quirks (raw memory blocks, version 1 records) | Scenarios fail to load | Use the per-version `OGF_REC` readers and test every bundled `.SCN` in CI |

---

## 13. Decisions needed from the owner

1. ~~**Licence:** GPL-2.0-or-later or GPL-3.0-or-later.~~ Decided: GPL-3.0-or-later.
2. **Platforms:** Windows, macOS, Linux at launch? A browser (WebAssembly) build later? This affects the transport choice.
3. **Art direction:** stylised low-poly, painterly, or realistic. Budget and sourcing for Stage B art.
4. **Enhanced ruleset default:** Classic by default, with Enhanced as an option (recommended until balance data exists).
5. **Legacy compatibility:** import original `.SAV` files (scenarios need the reader anyway), and interoperate with 7kaa 2.15 multiplayer (recommended: no).
6. **Distribution:** itch.io, Steam, or GitHub releases. This decides whether to integrate Steam networking.
7. **Community:** contact the 7kfans maintainers early, for testers, human replays and goodwill.

---

## 14. Candidate crates and tools (pin and verify in Phase 0)

- Engine: `bevy` 0.20 (latest stable at the time of writing, October 2026), `bevy_egui` and `bevy-inspector-egui` (debug tools), a particle crate (`bevy_hanabi`), an input-mapping crate (`leafwing-input-manager` or Bevy's built-in), Fluent-based i18n.
- Simulation: `libm` (deterministic maths), `arrayvec` or `arraystring`, `serde`, `postcard`, `insta` (snapshot tests), `proptest`, `criterion`.
- Network and server: `quinn` or `tokio-tungstenite`, `tokio`, `axum` (lobby HTTP API), optionally `matchbox_socket` and `steamworks`.
- Assets: `image`, `gltf`, Blender as the authoring tool, `cargo-deny` for licences.
- Reference: GCC or Clang with ASan/UBSan, SDL2, ENet, OpenAL, run in a Docker image for reproducible dumps.

---

## 15. Phase 0 progress (updated 2026-12-19)

Done in the first Phase 0 session:

| Item | Result |
|---|---|
| Workspace | `sk_formats`, `sk_data`, `sk_sim`, `sk_assets`; GPL-3.0-or-later; CI for Linux, macOS, Windows (fmt, clippy, tests, sk_sim dependency check) |
| Reference build | `scripts/build-reference.sh` builds 7kaa natively on macOS ARM (`-ffp-contract=off`) |
| Instrumentation | `reference/patches/0001-ic-instrumentation.patch`: per-frame trace (`IC_TRACE`), state snapshots through the game's own save writer (`IC_SAVE_EVERY`), stop after N days (`IC_MAX_DAYS`). Runner: `scripts/run-reference.sh <seed> <days> <every> <out>` |
| Reference determinism | Two runs of seed 1234 for one game year: traces identical. Save snapshots differ only in wall-clock fields and in fields the C++ leaves uninitialised until first use (finding 6) |
| Formats | RES, RESX (`STD.SET`), offset-addressed blobs (`*.SPR`), DBF, palettes, raw and RLE bitmaps. All 36 tables parse; all 9,048 sprite frames decode at their recorded size. |
| Legacy save reader | `sk_formats::gamefile`: lossless reader for saved games and scenarios, versions 100, 200 and 213. The 75 `*GF` records are generated from `OGF_REC.h` by `scripts/gen-gf-records.py`, using offsets and sizes measured by the C++ compiler; every block's byte count is checked against the record it should hold. Reads all 51 bundled scenarios and tutorials, and 423 reference snapshots whose RNG seed, date, array sizes and nation cash/food match the trace bit for bit. Every field can be walked by path (`Visit`), so two saves can be diffed field by field. CLI: `sk-assets save` (summary or `--fields`) and `sk-assets save-diff`. |
| Game databases | `sk_data::GameDb` loads every database in `Game::init` order, one module per C++ loader (unit, race, god, monster, firm, firm ruins, raw, tech, town, terrain, hill, rock, plant, snow, sound, sub-sprites). Fields are read at the offsets of the C++ `*Rec` structs, which `scripts/gen-db-records.py` measures with the compiler (`sk_data::db_records`), with the C++ lengths, conversions and integer widths. Tested on all three terrain sets; the firm, tech and god tables match the copies in the reference snapshots field for field; every struct field sits on a DBF column of the same offset and length. The save schema now comes from these loaders. CLI: `sk-assets db [unit_res…]` prints them as RON. |
| Assets | `sk-assets tables / dump / inventory / export-sprites`. [`ASSET_INVENTORY.md`](ASSET_INVENTORY.md) lists 90 sprites, 3,705 unique bitmaps, 44 unit types, 10 firm types (Seat of Power in 10 race variants), 120 town building bitmaps, 13 Fryhtans, 10 Greater Beings. Export writes RGBA PNGs plus nation-colour and outline masks. |
| M0 start | `SimRng` (matches C++ test vectors bit for bit), `RecnoArray` (LIFO and date-gated FIFO slot reuse, as `DynArrayB`) |
| Guardrails | `crates/sk_sim/clippy.toml` rejects platform `sin`/`cos`/`powf`…, fused multiply-add, `HashMap`/`HashSet` and wall-clock time in the simulation |

Findings that change the plan:

1. **The game's own save files are the state oracle.** `GameFile::save_game` writes every object field by field and is safe to call between frames (`save_process` only updates play-time counters). Instead of writing a separate state dumper, M8's legacy save reader becomes the comparison tool: load the C++ snapshot and the Rust state into the same structs and diff them. **The legacy save reader moves from M8 to M0/M1.**
2. **Game setup depends on `CONFIG.DAT`.** Without one, a demo game has 3 nations; with the owner's config it had 7. The corpus must pin a config file per case (`IC_CONFIG_DAT` in the runner). A small tool to write `CONFIG.DAT` variants is needed.
3. **The reference runs about 3,650 frames (one game year) per second** with `-speed 99` (the unthrottled speed). A 100-seed × 10-year corpus takes minutes, so nightly full corpora are cheap.
4. **Upstream confirms the float problem:** `configure.ac` disables multiplayer on any machine without an x87 FPU. On Apple Silicon the reference has no multiplayer, so multiplayer replays for the corpus must be recorded on x86 (or via Rust once M2+ exist).
5. **The game ignores `HOME`** and writes to SDL's preference path unless `SKCONFIG` is set. The runner always sets it, so test runs never touch a player's saves.
6. **Some saved fields are uninitialised memory.** Two runs of the same seed produce identical traces, but their snapshots differ in `info.start_play_time`/`total_play_time` (wall clock) and in fields of the first nation that the C++ never initialises until first use: `attack_camp_array`, `ai_capture_enemy_town_plan_date`, `ai_capture_enemy_town_use_all_camp`, `action_array.sort_type`. The game writes them before reading them (`ai_capture_enemy_town_plan_date` is only read while `ai_capture_enemy_town_recno` is set, `attack_camp_array` only below `attack_camp_count`), so this is not a determinism bug. `sk_sim_diff` needs an explicit, documented list of such don't-care fields, each with the C++ reason; it must stay short and must never hide a simulated value. Zeroing these allocations in the reference patch would be the alternative. An MSan/Valgrind run over the corpus should confirm no other uninitialised reads exist.
7. **`CONFIG.DAT` is a raw `ConfigGF` record** (144 bytes, no block header). Corpus configs can be written by patching fields, e.g. byte 2 is `ai_nation_count`, byte 7 `ai_aggressiveness`. A 6-AI, high-aggression run (`out/ref/war7`, 20 years) produced wars, destroyed nations, rebels and projectiles within minutes of CPU time.
8. **Saved games carry partial copies of the static tables.** `FirmInfo::write_record` writes zeros for the names, `first_build_id` and `build_count`, and loading a save overwrites the other `FirmInfo`, `TechInfo`, `TechClass` and `GodInfo` fields with the saved values. When `SimState` loads a legacy save it must do the same, field by field (`OGF_REC.cpp` `read_record`), not keep the database values. Also: `WallRes` is never initialised in 2.15.7 (no walls in the game), so it is not ported; four races (Greek, Maya, Persian, Egyptian) have first names only.

## 16. Phase 0 task list (remaining)

1. ~~Workspace, CI, licence, `CLAUDE.md`, ADR folder.~~ Done.
2. ~~Reference build scripts (native).~~ Done. Still to do: a Linux Docker image, and an ASan/UBSan build run on 20 demo seeds with findings logged in `DEVIATIONS.md`.
3. ~~Instrumentation: trace, snapshots, max days.~~ Done. Still to do: per-subsystem seed log (the `LOG_MSG` points in `Sys::process`), scenario/save headless runner, replay headless runner, `CONFIG.DAT` writer.
4. ~~`sk_formats`: SET/DBF, RES/RESX, palettes, raw and RLE bitmaps.~~ Done. Still to do: fonts, `.ICN` export, terrain and interface `*.RES` exports.
5. ~~Legacy save reader (`OGF_REC.cpp` records, all versions), tested on the reference snapshots and the bundled scenarios.~~ Done: `sk_formats::gamefile`. Still to do: map records to `SimState` objects (`OGF_REC.cpp` `read_record`) as each object type is ported, and the version 1 conversion (`OGF_V1.cpp`) for the original scenarios. Not yet seen in any test file: homing bullets and vehicle units (no unit type in the data uses the vehicle class).
6. ~~`sk_data`: the remaining typed tables, each mirroring its C++ `*RES.cpp` loader.~~ Done: `sk_data::GameDb`. Still to do: the runtime functions of those files (`TerrainRes::scan` by pattern, hill/rock/plant scans for map generation, name allocation, tech progress) as `sk_sim` needs them; `SERes` sorting and index with the client audio; `SpriteRes::load_sprite_info` still reads columns by name and should move to `SpriteRec` offsets.
7. `sk_client` spike: Bevy 0.20 app showing exported sprites as billboards on a grid, with nation colours from the mask.
8. Corpus generator: N seeds × pinned configs → reference traces and snapshots, stored compressed.
9. `sk_sim_diff` skeleton: compare the Rust trace and snapshot structs with the reference ones and report the first divergence.
10. Continue M0: `GameDate`/`Info`, `SimState` skeleton, `Command`/`SimEvent` skeletons, state hash.

## 17. Original Phase 0 task list (kept for reference)

1. Initialise the workspace, CI (fmt, clippy, test, deny), licence, `CLAUDE.md`, ADR folder.
2. Add `reference/` (7kaa 2.15.7) and scripts to build it headless in Docker and natively on macOS. Run it under ASan/UBSan on 20 demo seeds and log findings.
3. Write the instrumentation patch: state dump, per-subsystem seed log, `--max-days`, scenario and replay headless runners.
4. `sk_formats`: SET/DBF → typed records, with tests against `dbfdump`.
5. `sk_formats`: RES/RESX, palettes, ICN, then SPR decoding (port `IB_*` RLE logic) with golden PNGs.
6. `sk_data`: all 34 databases as typed structs, plus RON export.
7. `sk_assets`: export sprite atlases with team-colour masks, terrain tiles and UI bitmaps. Produce `docs/ASSET_INVENTORY.md` (every unit, firm and town building per race, with frame counts). This sizes the 3D art budget.
8. `sk_client` spike: Bevy 0.20 app showing a generated-test map grid with animated sprite billboards and nation colours.
9. Corpus generator script: N seeds × settings → reference dumps stored as compressed artefacts.
10. Start M0: `RecnoArray`, `SimRng`, `GameDate`, `SimState` skeleton, state hash, `Command`/`SimEvent` skeletons.
