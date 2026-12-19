# Port tracker: 7kaa 2.15.7 C++ to Rust

Generated from `src/*.cpp` of 7kaa 2.15.7. The mapping is a starting point: Phase 0 refines it, and each port session updates the Status column.

Status values: `todo`, `wip`, `ported` (compiles and unit-tested), `verified` (passes differential tests), `n/a` (replaced, not ported).

Layers: `sim` = deterministic simulation, port faithfully. `sim-ai` = AI, part of the deterministic simulation. `client` = redesigned in Bevy, use the C++ only as a behaviour reference. `formats`/`data` = asset and database readers. `net`/`save` = rebuilt with the protocol and format described in the plan. `infra` = replaced by Rust std, crates or Bevy.

## Lines per milestone

| Milestone | Lines of C++ |
|---|---:|
| P0 | 12,886 |
| M0 | 11,646 |
| M1 | 8,784 |
| M2 | 20,803 |
| M2-M6 | 3,027 |
| M3 | 24,105 |
| M4 | 13,449 |
| M5 | 12,945 |
| M6 | 21,773 |
| M7 | 2,716 |
| M8 | 9,359 |
| P2 | 3,996 |
| P2-P3 | 17,254 |
| P3 | 28,891 |
| P4 | 8,525 |
| **Total** | **200,159** |

## Files

| Milestone | Layer | C++ file | Lines | Rust target | Original description | Status |
|---|---|---|---:|---|---|---|
| P0 | data | `OFIRMRES.cpp` | 620 | sk_data | Firm material resource object | wip: loaders ported (sk_data::firm); FirmInfo runtime helpers (can_build, link status, nation counts) go to sk_sim |
| P0 | data | `OGODRES.cpp` | 237 | sk_data | God resource class | wip: loader ported (sk_data::god); GodInfo runtime (invoke, nation_know) goes to sk_sim |
| P0 | data | `OHILLRES.cpp` | 368 | sk_data | Hill resource object | wip: loader ported (sk_data::hill); locate/scan (map generation) and drawing to do |
| P0 | data | `OMONSRES.cpp` | 337 | sk_data | Monster resource class | wip: loader ported (sk_data::monster); monster generation goes to sk_sim |
| P0 | data | `OPLANT.cpp` | 451 | sk_data | Plant resource object | wip: loaders ported (sk_data::plant); scan (map generation) and drawing to do |
| P0 | data | `ORACERES.cpp` | 484 | sk_data | Race resource object | wip: loaders ported (sk_data::race); name allocation and race helpers go to sk_sim |
| P0 | data | `ORAWRES.cpp` | 295 | sk_data | Raw material resource object | wip: loader ported (sk_data::raw); supply-firm lists (next_day) go to sk_sim |
| P0 | data | `OROCKRES.cpp` | 683 | sk_data | rock resource | wip: loaders ported (sk_data::rock); search/locate/choose_next and drawing to do |
| P0 | data | `OSFRMRES.cpp` | 111 | sk_data | Object Sprite Frame Resource | wip: tables loaded (sk_data::sprite) |
| P0 | data | `OSNOWRES.cpp` | 243 | sk_data | Snow Resource | wip: loader ported (sk_data::snow); rand_root and drawing to do |
| P0 | data | `OSPRTRES.cpp` | 400 | sk_data | Object Sprite resource | wip: tables and sub-sprites loaded (sk_data::sprite) |
| P0 | data | `OTECHRES.cpp` | 439 | sk_data | Tech class | wip: loaders ported (sk_data::tech); research progress and tech levels go to sk_sim |
| P0 | data | `OTERRAIN.cpp` | 966 | sk_data | Terrain resource object | wip: loaders and scan ported (sk_data::terrain); pattern scan, height helpers and drawing to do |
| P0 | data | `OTOWNRES.cpp` | 488 | sk_data | Town resource object | wip: loaders ported (sk_data::town); scan_build and town-name allocation go to sk_sim |
| P0 | data | `OUNITRES.cpp` | 535 | sk_data | Object Sprite Frame Resource | wip: loaders ported (sk_data::unit); nation counts and mobile_type_to_mask go to sk_sim |
| P0 | data | `OWALLRES.cpp` | 356 | sk_data | Wall resource object | n/a: wall_res is never initialised in 2.15.7 (Game::init does not call it) |
| P0 | formats | `LocaleRes.cpp` | 285 | sk_formats | Locale Resources | todo |
| P0 | formats | `ODB.cpp` | 178 | sk_formats | Object Database handling, it read DBF files | ported (sk_formats::dbf) |
| P0 | formats | `OGAMESET.cpp` | 201 | sk_formats | Object Game Set | ported (sk_data::LegacyData::table) |
| P0 | formats | `OIMGRES.cpp` | 277 | sk_formats | Object ImageRes | todo |
| P0 | formats | `OLZW.cpp` | 528 | sk_formats | LZW compression and decompression | todo |
| P0 | formats | `ORES.cpp` | 223 | sk_formats | Resource library handling object | ported (sk_formats::res) |
| P0 | formats | `ORESDB.cpp` | 147 | sk_formats | Resource library with database index reading object | ported (sk_formats::resdb) |
| P0 | formats | `ORESX.cpp` | 412 | sk_formats | Object of resource library with name index | ported (sk_formats::resx) |
| P0 | infra | `AM.cpp` | 414 | std / sk_client::app | Ambition Entry Program | todo |
| P0 | infra | `CmdLine.cpp` | 141 | std / sk_client::app | Command line processing | todo |
| P0 | infra | `OBLOB.cpp` | 63 | std / sk_client::app | fixed size binary block | todo |
| P0 | infra | `ODIR.cpp` | 148 | std / sk_client::app | Object Directory | todo |
| P0 | infra | `OERROR.cpp` | 281 | std / sk_client::app | Object Error Handling | todo |
| P0 | infra | `OFILE.cpp` | 496 | std / sk_client::app | Object File | todo |
| P0 | infra | `OFILETXT.cpp` | 349 | std / sk_client::app | Object Text file | todo |
| P0 | infra | `OLOG.cpp` | 146 | std / sk_client::app | logging class | todo |
| P0 | infra | `OLONGLOG.cpp` | 55 | std / sk_client::app |  | todo |
| P0 | infra | `OMEM.cpp` | 535 | std / sk_client::app | Object Memory Management (Debug Version) | todo |
| P0 | infra | `OSTR.cpp` | 260 | std / sk_client::app | Object String | todo |
| P0 | infra | `OSYS3.cpp` | 213 | std / sk_client::app |  | todo |
| P0 | infra | `dbglog.cpp` | 136 | std / sk_client::app |  | todo |
| P0 | infra | `file_input_stream.cpp` | 91 | std / sk_client::app |  | todo |
| P0 | infra | `file_output_stream.cpp` | 72 | std / sk_client::app |  | todo |
| P0 | infra | `file_util.cpp` | 40 | std / sk_client::app |  | todo |
| P0 | infra | `input_stream.cpp` | 48 | std / sk_client::app |  | todo |
| P0 | infra | `mem_input_stream.cpp` | 90 | std / sk_client::app |  | todo |
| P0 | infra | `output_stream.cpp` | 44 | std / sk_client::app |  | todo |
| M0 | config | `ConfigAdv.cpp` | 704 | sk_sim::settings + sk_client::settings | Advanced Config | todo |
| M0 | config | `OCONFIG.cpp` | 549 | sk_sim::settings + sk_client::settings | Config Object | todo |
| M0 | infra | `ODYNARR.cpp` | 755 | sk_sim::recno (RecnoArray<T>) | : Dynamic Array object | todo |
| M0 | infra | `ODYNARRB.cpp` | 453 | sk_sim::recno (RecnoArray<T>) | Object Dynamic Array Version B | ported (sk_sim::recno::RecnoArray) |
| M0 | net+sim | `OCRC_STO.cpp` | 322 | sk_sim::checksum | store of crc of objects | todo |
| M0 | net+sim | `OMP_CRC.cpp` | 1,492 | sk_sim::checksum | crc checking for multiplayer debugging | todo |
| M0 | sim | `ODATE.cpp` | 472 | sk_sim::core | Date Information Object | todo |
| M0 | sim | `OINFO.cpp` | 797 | sk_sim::core | Info class | todo |
| M0 | sim | `OMISC.cpp` | 1,645 | sk_sim::core | Object of Misc useful functions | wip: random/rand/seed ported (sk_sim::rng) |
| M0 | sim | `OSKILL.cpp` | 96 | sk_sim::core | Skill class | todo |
| M0 | split | `OSYS.cpp` | 3,188 | sk_sim::step (process order) + sk_client (loop, input, hotkeys) | System resource management object | todo |
| M0 | split | `OSYS2.cpp` | 1,173 | sk_sim::step (process order) + sk_client (loop, input, hotkeys) | System resource management object | todo |
| M1 | sim | `OBATTLE.cpp` | 1,009 | sk_sim::world / mapgen | Battle Object | todo |
| M1 | sim | `OGENHILL.cpp` | 632 | sk_sim::world / mapgen | Generate hill | todo |
| M1 | sim | `OGENMAP.cpp` | 822 | sk_sim::world / mapgen | World Map generation function part 1 | todo |
| M1 | sim | `OMATRIX.cpp` | 971 | sk_sim::world / mapgen | Object road direction turn, derived by World, Chain class | todo |
| M1 | sim | `OPLASMA.cpp` | 550 | sk_sim::world / mapgen | plasma map generator | todo |
| M1 | sim | `OREGION.cpp` | 281 | sk_sim::world / mapgen | Class RegionArray , info on regions | todo |
| M1 | sim | `OREGIONS.cpp` | 338 | sk_sim::world / mapgen | functions on RegionStat | todo |
| M1 | sim | `OROCK.cpp` | 111 | sk_sim::world / mapgen | class Rock and RockArray | todo |
| M1 | sim | `OSITE.cpp` | 900 | sk_sim::world / mapgen | Object Site | todo |
| M1 | sim | `OWORLD.cpp` | 2,250 | sk_sim::world / mapgen | Object World | todo |
| M1 | sim | `OW_PLANT.cpp` | 534 | sk_sim::world / mapgen | growth of plant | todo |
| M1 | sim | `OW_ROCK.cpp` | 386 | sk_sim::world / mapgen | generate random rock on map | todo |
| M2 | sim | `OSPATH.cpp` | 3,290 | sk_sim::unit / pathfind | Object SeekPath | todo |
| M2 | sim | `OSPATHBT.cpp` | 162 | sk_sim::unit / pathfind |  | todo |
| M2 | sim | `OSPREDBG.cpp` | 112 | sk_sim::unit / pathfind |  | todo |
| M2 | sim | `OSPREOFF.cpp` | 965 | sk_sim::unit / pathfind |  | todo |
| M2 | sim | `OSPRESMO.cpp` | 815 | sk_sim::unit / pathfind |  | todo |
| M2 | sim | `OSPREUSE.cpp` | 856 | sk_sim::unit / pathfind |  | todo |
| M2 | sim | `OSPRITE.cpp` | 378 | sk_sim::unit / pathfind | Object Sprite | todo |
| M2 | sim | `OSPRITE2.cpp` | 520 | sk_sim::unit / pathfind | Object Sprite | todo |
| M2 | sim | `OSPRITEA.cpp` | 381 | sk_sim::unit / pathfind | Object SpriteArray | todo |
| M2 | sim | `OUNIT.cpp` | 2,852 | sk_sim::unit / pathfind | Object Unit | todo |
| M2 | sim | `OUNIT2.cpp` | 426 | sk_sim::unit / pathfind | Unit functions | todo |
| M2 | sim | `OUNITA.cpp` | 848 | sk_sim::unit / pathfind | Object UnitArray | todo |
| M2 | sim | `OUNITAAC.cpp` | 1,292 | sk_sim::unit / pathfind | Object UnitArray - misc functions | todo |
| M2 | sim | `OUNITAM.cpp` | 1,327 | sk_sim::unit / pathfind | Object UnitArray - part 2 | todo |
| M2 | sim | `OUNITHB.cpp` | 567 | sk_sim::unit / pathfind | Object Unit attack functions to handle blocked movement and | todo |
| M2 | sim | `OUNITI.cpp` | 1,233 | sk_sim::unit / pathfind | Object Unit idle processing | todo |
| M2 | sim | `OUNITM.cpp` | 3,037 | sk_sim::unit / pathfind | Object Unit movement | todo |
| M2 | sim | `OUNITS.cpp` | 660 | sk_sim::unit / pathfind | Object Unit(Ship) functions | todo |
| M2 | sim | `OU_MARI.cpp` | 840 | sk_sim::unit / pathfind | sea unit | todo |
| M2 | sim | `OU_MARIS.cpp` | 142 | sk_sim::unit / pathfind |  | todo |
| M2 | sim | `OU_VEHI.cpp` | 100 | sk_sim::unit / pathfind | Unit Vehicle | todo |
| M2-M6 | net+sim | `OREMOTEM.cpp` | 3,027 | sk_sim::command (Command enum + apply) / sk_net codec | Object RemoteMsg | todo |
| M3 | sim | `OFIRM.cpp` | 4,005 | sk_sim::town / firm / trade | Object Firm | todo |
| M3 | sim | `OFIRM2.cpp` | 276 | sk_sim::town / firm / trade | Class Firm - part 2 | todo |
| M3 | sim | `OFIRMA.cpp` | 800 | sk_sim::town / firm / trade | Object Firm Array | todo |
| M3 | sim | `OF_BASE.cpp` | 657 | sk_sim::town / firm / trade | Firm Base | todo |
| M3 | sim | `OF_CAMP.cpp` | 1,312 | sk_sim::town / firm / trade | Firm Military Camp | todo |
| M3 | sim | `OF_FACT.cpp` | 630 | sk_sim::town / firm / trade | Firm Factory | todo |
| M3 | sim | `OF_HARB.cpp` | 1,417 | sk_sim::town / firm / trade | Firm Harbor | todo |
| M3 | sim | `OF_INN.cpp` | 737 | sk_sim::town / firm / trade | Firm Military Inn | todo |
| M3 | sim | `OF_MARK.cpp` | 1,018 | sk_sim::town / firm / trade | Firm Market Place | todo |
| M3 | sim | `OF_MINE.cpp` | 457 | sk_sim::town / firm / trade | Firm Mine | todo |
| M3 | sim | `OF_RESE.cpp` | 625 | sk_sim::town / firm / trade | Firm Magic Tower | todo |
| M3 | sim | `OF_WAR.cpp` | 982 | sk_sim::town / firm / trade | Firm War Factory | todo |
| M3 | sim | `OTOWN.cpp` | 4,658 | sk_sim::town / firm / trade | Object Town | todo |
| M3 | sim | `OTOWNA.cpp` | 918 | sk_sim::town / firm / trade | Object Town Array | todo |
| M3 | sim | `OTOWNBLD.cpp` | 87 | sk_sim::town / firm / trade | Object TownZone | todo |
| M3 | sim | `OTownNetwork.cpp` | 588 | sk_sim::town / firm / trade | Source file for TownNetwork, an extension to linked towns | todo |
| M3 | sim | `OU_CARA.cpp` | 1,640 | sk_sim::town / firm / trade | Unit Caravan | todo |
| M3 | sim | `OU_CARAS.cpp` | 216 | sk_sim::town / firm / trade | Unit Caravan - Stops | todo |
| M3 | sim | `OU_CARAT.cpp` | 560 | sk_sim::town / firm / trade | Unit Caravan unload/load functions | todo |
| M3 | sim | `OU_MARIT.cpp` | 1,410 | sk_sim::town / firm / trade | UnitMarine - functions for loading/unloading goods, trading | todo |
| M3 | sim | `OW_WALL.cpp` | 1,112 | sk_sim::town / firm / trade | class World for building wall | todo |
| M4 | sim | `OBULLET.cpp` | 642 | sk_sim::combat | Object Bullet | todo |
| M4 | sim | `OBULLETA.cpp` | 477 | sk_sim::combat | Object Bullet Array | todo |
| M4 | sim | `OB_FLAME.cpp` | 78 | sk_sim::combat | non-moving bullet attack (flamethrower) | todo |
| M4 | sim | `OB_HOMIN.cpp` | 231 | sk_sim::combat | BulletHoming, Homing bullet | todo |
| M4 | sim | `OB_PROJ.cpp` | 158 | sk_sim::combat | header file for Projectile | todo |
| M4 | sim | `OEFFECT.cpp` | 142 | sk_sim::combat | effect array | todo |
| M4 | sim | `OFIRMDIE.cpp` | 451 | sk_sim::combat | destruting firm | wip: FirmDieRes loaders ported (sk_data::firm_die); FirmDie/FirmDieArray to do |
| M4 | sim | `OREBEL.cpp` | 1,131 | sk_sim::combat | Object Rebel | todo |
| M4 | sim | `OUNITAAT.cpp` | 2,002 | sk_sim::combat | Object UnitArray - part 2 | todo |
| M4 | sim | `OUNITAC.cpp` | 1,685 | sk_sim::combat | Object Unit misc. actions excluding attacking and moving fun | todo |
| M4 | sim | `OUNITAT.cpp` | 1,415 | sk_sim::combat | Object Unit attack supporting functions | todo |
| M4 | sim | `OUNITAT2.cpp` | 2,322 | sk_sim::combat | Object Unit attack processing function | todo |
| M4 | sim | `OUNITAT3.cpp` | 980 | sk_sim::combat | Object Unit's decision making functions for attacking same o | todo |
| M4 | sim | `OUNITATB.cpp` | 408 | sk_sim::combat | Object UnitArray - table for attacking | todo |
| M4 | sim | `OUNITD.cpp` | 1,147 | sk_sim::combat | Object Unit defense functions | todo |
| M4 | sim | `OWARPT.cpp` | 180 | sk_sim::combat | War point | todo |
| M5 | sim | `OF_MONS.cpp` | 1,315 | sk_sim::nation / spy / diplomacy / monsters | Fryhtan Lair | todo |
| M5 | sim | `ONATIONA.cpp` | 1,040 | sk_sim::nation / spy / diplomacy / monsters | Object Nation Array | todo |
| M5 | sim | `ONATIONB.cpp` | 2,421 | sk_sim::nation / spy / diplomacy / monsters | Object Nation - part 1 | todo |
| M5 | sim | `ONEWS.cpp` | 515 | sk_sim::nation / spy / diplomacy / monsters | Object News | todo |
| M5 | sim | `ONEWS2.cpp` | 1,303 | sk_sim::nation / spy / diplomacy / monsters | News adding functions | todo |
| M5 | sim | `OSPY.cpp` | 1,505 | sk_sim::nation / spy / diplomacy / monsters | Object Spy | todo |
| M5 | sim | `OSPYA.cpp` | 734 | sk_sim::nation / spy / diplomacy / monsters | Object Spy | todo |
| M5 | sim | `OTALKMSG.cpp` | 368 | sk_sim::nation / spy / diplomacy / monsters | Object TalkMsg | todo |
| M5 | sim | `OTALKRE2.cpp` | 279 | sk_sim::nation / spy / diplomacy / monsters | Object TalkRes Message Processing | todo |
| M5 | sim | `OTALKRES.cpp` | 1,405 | sk_sim::nation / spy / diplomacy / monsters | Object Talk | todo |
| M5 | sim | `OTOWNIND.cpp` | 462 | sk_sim::nation / spy / diplomacy / monsters | Independent town thining | todo |
| M5 | sim | `OUNITIND.cpp` | 142 | sk_sim::nation / spy / diplomacy / monsters | Object independent Unit AI | todo |
| M5 | sim | `OU_CART.cpp` | 163 | sk_sim::nation / spy / diplomacy / monsters | Explosive Cart | todo |
| M5 | sim | `OU_GOD.cpp` | 786 | sk_sim::nation / spy / diplomacy / monsters | God Unit | todo |
| M5 | sim | `OU_MONS.cpp` | 507 | sk_sim::nation / spy / diplomacy / monsters | Unit Monster | todo |
| M6 | sim-ai | `OAI_ACT.cpp` | 754 | sk_sim::ai | AI - action progressing functions | todo |
| M6 | sim-ai | `OAI_ACT2.cpp` | 494 | sk_sim::ai | AI - action progressing functions | todo |
| M6 | sim-ai | `OAI_ATTK.cpp` | 931 | sk_sim::ai | AI - attacking | todo |
| M6 | sim-ai | `OAI_BUIL.cpp` | 343 | sk_sim::ai | AI - building firms | todo |
| M6 | sim-ai | `OAI_CAP2.cpp` | 619 | sk_sim::ai | AI - capturing AI towns | todo |
| M6 | sim-ai | `OAI_CAPT.cpp` | 599 | sk_sim::ai | AI - capturing independent towns | todo |
| M6 | sim-ai | `OAI_DEFE.cpp` | 151 | sk_sim::ai | AI on defense | todo |
| M6 | sim-ai | `OAI_DIPL.cpp` | 1,094 | sk_sim::ai | AI functions on diplomacy | todo |
| M6 | sim-ai | `OAI_ECO.cpp` | 131 | sk_sim::ai | AI economy functions | todo |
| M6 | sim-ai | `OAI_GRAN.cpp` | 1,023 | sk_sim::ai | AI grand plans | todo |
| M6 | sim-ai | `OAI_INFO.cpp` | 441 | sk_sim::ai |  | todo |
| M6 | sim-ai | `OAI_MAIN.cpp` | 683 | sk_sim::ai | AI - main functions | todo |
| M6 | sim-ai | `OAI_MAR2.cpp` | 453 | sk_sim::ai | AI functions for processing AI marine actions | todo |
| M6 | sim-ai | `OAI_MAR3.cpp` | 448 | sk_sim::ai | AI functions on sea exploration, trading | todo |
| M6 | sim-ai | `OAI_MARI.cpp` | 664 | sk_sim::ai | AI functions on sea exploration, trading | todo |
| M6 | sim-ai | `OAI_MILI.cpp` | 188 | sk_sim::ai | AI - think about expanding the military force | todo |
| M6 | sim-ai | `OAI_MONS.cpp` | 141 | sk_sim::ai | AI functions for dealing with the monsters. | todo |
| M6 | sim-ai | `OAI_QUER.cpp` | 108 | sk_sim::ai | AI - query functions | todo |
| M6 | sim-ai | `OAI_SEEK.cpp` | 756 | sk_sim::ai | AI - action progressing functions | todo |
| M6 | sim-ai | `OAI_SPY.cpp` | 509 | sk_sim::ai | AI - Spy activities | todo |
| M6 | sim-ai | `OAI_TALK.cpp` | 1,113 | sk_sim::ai | AI routines on diplomacy. | todo |
| M6 | sim-ai | `OAI_TOWN.cpp` | 146 | sk_sim::ai | AI - processing town | todo |
| M6 | sim-ai | `OAI_TRAD.cpp` | 36 | sk_sim::ai | AI - process trading | todo |
| M6 | sim-ai | `OAI_UNIT.cpp` | 700 | sk_sim::ai | AI - unit related functions | todo |
| M6 | sim-ai | `OFIRMAI.cpp` | 556 | sk_sim::ai | AI functions for the class Firm | todo |
| M6 | sim-ai | `OF_BASE2.cpp` | 75 | sk_sim::ai | Firm Base - part 2, the AI functions | todo |
| M6 | sim-ai | `OF_CAMP2.cpp` | 1,555 | sk_sim::ai | Firm Military Camp - AI functions | todo |
| M6 | sim-ai | `OF_FACT2.cpp` | 288 | sk_sim::ai | Firm Factory - AI functions | todo |
| M6 | sim-ai | `OF_HARB2.cpp` | 291 | sk_sim::ai | Firm Harbor - AI functions | todo |
| M6 | sim-ai | `OF_INN2.cpp` | 261 | sk_sim::ai | Firm Inn - AI functions | todo |
| M6 | sim-ai | `OF_MARK2.cpp` | 916 | sk_sim::ai | Firm Market Place - AI functions | todo |
| M6 | sim-ai | `OF_MINE2.cpp` | 189 | sk_sim::ai | Firm Mine - AI functions | todo |
| M6 | sim-ai | `OF_RESE2.cpp` | 127 | sk_sim::ai | Firm Research Center - AI functions | todo |
| M6 | sim-ai | `OF_WAR2.cpp` | 197 | sk_sim::ai | Firm War Factory - AI functions | todo |
| M6 | sim-ai | `OSPY2.cpp` | 487 | sk_sim::ai | Spy AI functions | todo |
| M6 | sim-ai | `OTOWNAI.cpp` | 1,829 | sk_sim::ai | Object Town AI | todo |
| M6 | sim-ai | `OUNITAI.cpp` | 1,293 | sk_sim::ai | Object Unit AI | todo |
| M6 | sim-ai | `OU_CARA2.cpp` | 338 | sk_sim::ai | Unit Caravan - AI functions | todo |
| M6 | sim-ai | `OU_GOD2.cpp` | 642 | sk_sim::ai | God Unit - AI functions | todo |
| M6 | sim-ai | `OU_MARI2.cpp` | 204 | sk_sim::ai | Marine Units AI functions | todo |
| M7 | sim | `OFLAME.cpp` | 834 | sk_sim::nature (+ client visuals) | class Flame | todo |
| M7 | sim | `OLIGHTN.cpp` | 298 | sk_sim::nature (+ client visuals) | Lightning class | todo |
| M7 | sim | `OLIGHTN2.cpp` | 134 | sk_sim::nature (+ client visuals) | class YLightning | todo |
| M7 | sim | `OSNOWG.cpp` | 190 | sk_sim::nature (+ client visuals) | the bitmap of a snow ground bitmap | todo |
| M7 | sim | `OTORNADO.cpp` | 401 | sk_sim::nature (+ client visuals) | Object Tornado | todo |
| M7 | sim | `OWEATHER.cpp` | 534 | sk_sim::nature (+ client visuals) | class Weather | todo |
| M7 | sim | `OW_FIRE.cpp` | 325 | sk_sim::nature (+ client visuals) | World class function related to spreading of fire | todo |
| M8 | save | `OGFILE.cpp` | 501 | sk_sim::save + sk_formats::gamefile | Object Game file, save game and restore game | wip (layout read: sk_formats::gamefile::read_header; save/load logic todo) |
| M8 | save | `OGFILE2.cpp` | 1,649 | sk_sim::save + sk_formats::gamefile | Object Game file, save game and restore game, part 2 | wip (layout read: sk_formats::gamefile::read_save, sections 1–9 and 101–111) |
| M8 | save | `OGFILE3.cpp` | 2,360 | sk_sim::save + sk_formats::gamefile | Object Game file, save game and restore game, part 3 | wip (layout read: sk_formats::gamefile::read_save, sections 201–216) |
| M8 | save | `OGFILEA.cpp` | 1,049 | sk_sim::save + sk_formats::gamefile | Game File Array / UI. | todo |
| M8 | save | `OGF_REC.cpp` | 3,413 | sk_sim::save + sk_formats::gamefile | Read and write records to file and their objects | wip (GF records generated: sk_formats::gamefile::records; record ↔ object mapping todo) |
| M8 | save | `OGF_V1.cpp` | 387 | sk_sim::save + sk_formats::gamefile | Old Class structures for save game conversion | wip (version 1 records readable; convert_to_version_2 todo) |
| P2 | client | `OGRPSEL.cpp` | 170 | sk_client::input (selection, orders -> Command) |  | todo |
| P2 | client | `OMUSIC.cpp` | 299 | sk_client::audio | music | todo |
| P2 | client | `OPOWER.cpp` | 2,318 | sk_client::input (selection, orders -> Command) | Object Power | todo |
| P2 | client | `OSE.cpp` | 534 | sk_client::audio | Sound Effect Controller | todo |
| P2 | client | `OSERES.cpp` | 511 | sk_client::audio | Sound resource | wip: SERes::load_info ported (sk_data::sound); sort_info, build_index and playback to do |
| P2 | client | `OVOLUME.cpp` | 107 | sk_client::audio | volume unit type | todo |
| P2 | client | `OW_SOUND.cpp` | 57 | sk_client::audio | Ambient Sound Functions | todo |
| P2-P3 | client | `OANLINE.cpp` | 524 | sk_client::render / ui (re-designed, not ported) | animated line | todo |
| P2-P3 | client | `OCOLTBL.cpp` | 869 | sk_client::render / ui (re-designed, not ported) | generated color remap table | todo |
| P2-P3 | client | `OEXPMASK.cpp` | 108 | sk_client::render / ui (re-designed, not ported) | explored area mask | todo |
| P2-P3 | client | `OFIRMDRW.cpp` | 647 | sk_client::render / ui (re-designed, not ported) | Firm drawing routines | todo |
| P2-P3 | client | `OFIRMIF.cpp` | 832 | sk_client::render / ui (re-designed, not ported) | Firm interface routines | todo |
| P2-P3 | client | `OFIRMIF2.cpp` | 724 | sk_client::render / ui (re-designed, not ported) | Firm interface functions - part 2 | todo |
| P2-P3 | client | `OFIRMIF3.cpp` | 606 | sk_client::render / ui (re-designed, not ported) | Firm interface functions - part 3 | todo |
| P2-P3 | client | `ORAIN1.cpp` | 107 | sk_client::render / ui (re-designed, not ported) | Class RainDrop | todo |
| P2-P3 | client | `ORAIN2.cpp` | 185 | sk_client::render / ui (re-designed, not ported) | class Rain | todo |
| P2-P3 | client | `ORAIN3.cpp` | 99 | sk_client::render / ui (re-designed, not ported) | class rain spot | todo |
| P2-P3 | client | `OSITEDRW.cpp` | 255 | sk_client::render / ui (re-designed, not ported) | Object Site Material - display info functions | todo |
| P2-P3 | client | `OSNOW1.cpp` | 169 | sk_client::render / ui (re-designed, not ported) | class SnowLayer | todo |
| P2-P3 | client | `OSNOW2.cpp` | 68 | sk_client::render / ui (re-designed, not ported) | Class Snow | todo |
| P2-P3 | client | `OTOWNDRW.cpp` | 403 | sk_client::render / ui (re-designed, not ported) | Town drawing routines | todo |
| P2-P3 | client | `OTOWNIF.cpp` | 2,249 | sk_client::render / ui (re-designed, not ported) | Town interface routines | todo |
| P2-P3 | client | `OUNITDRW.cpp` | 488 | sk_client::render / ui (re-designed, not ported) | Object Unit Drawing routines | todo |
| P2-P3 | client | `OUNITIF.cpp` | 1,720 | sk_client::render / ui (re-designed, not ported) | Unit Interface Routines | todo |
| P2-P3 | client | `OU_MARIF.cpp` | 1,224 | sk_client::render / ui (re-designed, not ported) | UnitMarine - functions for displaying info. | todo |
| P2-P3 | client | `OVGA.cpp` | 1,090 | sk_client::render / ui (re-designed, not ported) | VGA management class (SDL version) | todo |
| P2-P3 | client | `OVGABUF.cpp` | 489 | sk_client::render / ui (re-designed, not ported) | VgaBuf class, SDL_Surface version | todo |
| P2-P3 | client | `OVGABUF2.cpp` | 779 | sk_client::render / ui (re-designed, not ported) | OVGABUF direct draw surface class - part 2 | todo |
| P2-P3 | client | `OVGALOCK.cpp` | 76 | sk_client::render / ui (re-designed, not ported) | object to vga_front.temp_unlock and temp_restore_lock | todo |
| P2-P3 | client | `OVIDEO.cpp` | 565 | sk_client::render / ui (re-designed, not ported) | Video for Windows playback class | todo |
| P2-P3 | client | `OWORLD_M.cpp` | 442 | sk_client::render / ui (re-designed, not ported) | Object MapMatrix | todo |
| P2-P3 | client | `OWORLD_Z.cpp` | 2,092 | sk_client::render / ui (re-designed, not ported) | Object ZoomMatrix | todo |
| P2-P3 | client | `vgautil.cpp` | 118 | sk_client::render / ui (re-designed, not ported) | Functions for display big image | todo |
| P2-P3 | client | `vgautil2.cpp` | 326 | sk_client::render / ui (re-designed, not ported) | VGA drawing functions | todo |
| P3 | client | `OBOX.cpp` | 626 | sk_client::ui | A collection of box objects | todo |
| P3 | client | `OBUTT3D.cpp` | 383 | sk_client::ui | 3D Button Object | todo |
| P3 | client | `OBUTTCUS.cpp` | 387 | sk_client::ui | Custom Button Object | todo |
| P3 | client | `OBUTTON.cpp` | 632 | sk_client::ui | Button Object | todo |
| P3 | client | `OFONT.cpp` | 1,494 | sk_client::ui | Font Object | todo |
| P3 | client | `OGAMCRED.cpp` | 336 | sk_client::ui | viewing credits | todo |
| P3 | client | `OGAME.cpp` | 440 | sk_client::ui | Main Game Object | todo |
| P3 | client | `OGAMENCY.cpp` | 609 | sk_client::ui | view encyclopedia | todo |
| P3 | client | `OGAMEND.cpp` | 656 | sk_client::ui | Game ending screen | todo |
| P3 | client | `OGAMHALL.cpp` | 323 | sk_client::ui | Hall of Fame | todo |
| P3 | client | `OGAMMAIN.cpp` | 902 | sk_client::ui | Main Game Object - Main menu | todo |
| P3 | client | `OGAMMENU.cpp` | 60 | sk_client::ui | In Game Menu | todo |
| P3 | client | `OGAMSCE2.cpp` | 636 | sk_client::ui | select scenario menu | todo |
| P3 | client | `OGAMSCEN.cpp` | 302 | sk_client::ui | Select Game Scenario | todo |
| P3 | client | `OGAMSING.cpp` | 1,100 | sk_client::ui | Single player game interface | todo |
| P3 | client | `OGETA.cpp` | 670 | sk_client::ui | simple get field | todo |
| P3 | client | `OHELP.cpp` | 660 | sk_client::ui | Object Help | todo |
| P3 | client | `OINGMENU.cpp` | 310 | sk_client::ui | in-game menu (async version) | todo |
| P3 | client | `OMOUSE.cpp` | 1,748 | sk_client::ui | Input event class | todo |
| P3 | client | `OMOUSECR.cpp` | 528 | sk_client::ui | Object Cursor Resource | todo |
| P3 | client | `ONEWSENG.cpp` | 1,960 | sk_client::news_text | Object news msg generating routines | todo |
| P3 | client | `OOPTMENU.cpp` | 562 | sk_client::ui | in-game option menu (async version) | todo |
| P3 | client | `OR_AI.cpp` | 222 | sk_client::ui | Report for displaying AI actions | todo |
| P3 | client | `OR_ECO.cpp` | 262 | sk_client::ui | Economy information screen | todo |
| P3 | client | `OR_MIL.cpp` | 507 | sk_client::ui | Economy information screen | todo |
| P3 | client | `OR_NAT.cpp` | 1,079 | sk_client::ui | Nation Report | todo |
| P3 | client | `OR_NEWS.cpp` | 128 | sk_client::ui | Report for displaying AI actions | todo |
| P3 | client | `OR_RANK.cpp` | 581 | sk_client::ui | Ranking report | todo |
| P3 | client | `OR_SPY.cpp` | 287 | sk_client::ui | Spy Report | todo |
| P3 | client | `OR_TECH.cpp` | 407 | sk_client::ui | Technology Report | todo |
| P3 | client | `OR_TOWN.cpp` | 441 | sk_client::ui | Town Report | todo |
| P3 | client | `OR_TRADE.cpp` | 1,213 | sk_client::ui | Trade Report | todo |
| P3 | client | `OSCROLL.cpp` | 537 | sk_client::ui | Object scroll bar | todo |
| P3 | client | `OSLIDCUS.cpp` | 458 | sk_client::ui | custom slide bar | todo |
| P3 | client | `OTALKENG.cpp` | 1,330 | sk_client::i18n (diplomacy strings) | English version of the talk messages | todo |
| P3 | client | `OTALKFRE.cpp` | 1,357 | sk_client::i18n (diplomacy strings) | French version of the talk messages | todo |
| P3 | client | `OTALKGER.cpp` | 1,316 | sk_client::i18n (diplomacy strings) | German version of the talk messages | todo |
| P3 | client | `OTALKSPA.cpp` | 1,340 | sk_client::i18n (diplomacy strings) | Spanish version of the talk messages | todo |
| P3 | client | `OTUTOR.cpp` | 683 | sk_client::ui | Class Tutor | todo |
| P3 | client | `OTUTOR2.cpp` | 427 | sk_client::ui | Class Tutor | todo |
| P3 | client | `OVBROWIF.cpp` | 197 | sk_client::ui | Object Visual Browse for the Interface | todo |
| P3 | client | `OVBROWSE.cpp` | 599 | sk_client::ui | Object Visual Browse | todo |
| P3 | client | `PlayerStats.cpp` | 196 | sk_client::profile | Handles file IO for player statistics information | todo |
| P4 | client+net | `OGAMEMP.cpp` | 5,722 | sk_client::lobby + sk_net::session | Main Game Object - Multiplayer Game (using Imagic multiplaye | todo |
| P4 | infra | `OVQUEUE.cpp` | 152 | sk_net::queue | variable length queue | todo |
| P4 | net | `OERRCTRL.cpp` | 719 | sk_net |  | todo |
| P4 | net | `OREMOTE.cpp` | 361 | sk_net | Object Remote | todo |
| P4 | net | `OREMOTE2.cpp` | 805 | sk_net | Object Remote - part 2 | todo |
| P4 | net | `OREMOTEQ.cpp` | 122 | sk_net | remote message queue | todo |
| P4 | net | `ReplayFile.cpp` | 211 | sk_net | Replay File IO | todo |
| P4 | net | `misc_uuid.cpp` | 356 | sk_net |  | todo |
| P4 | net | `player_desc.cpp` | 36 | sk_net | PlayerDesc tracks the connection of human opponents during | todo |
| P4 | net | `session_desc.cpp` | 41 | sk_net |  | todo |
