//! Saved games and scenarios (`*.SAV`, `*.SCN`): `GameFile::save_game()` / `load_game()`.
//!
//! Port of the file layout in `OGFILE.cpp`, `OGFILE2.cpp` and `OGFILE3.cpp`. The reader is lossless and does
//! no game logic: it returns the packed records as the game wrote them (`*GF` structs from `OGF_REC.h`,
//! generated into [`records`]). Version 1 records (scenarios from the original release) are kept as
//! `Version_1_*` records; converting them (`convert_to_version_2()`) is game logic and belongs to the
//! simulation's load path.
//!
//! # File structure
//!
//! The file is a `File::STRUCTURED` stream. `file_write()` puts a `u16` byte count before each block (0 when
//! the block is larger than 0xFFFF); `file_put_short()` / `file_put_long()` write bare values. The reader
//! checks every block's byte count against the size of the record it expects, so a layout mistake fails at
//! the first wrong block instead of misreading the rest.
//!
//! 1. [`GameFileHeader`] block (`write_game_header`).
//! 2. Game version as a bare `i16`: 100 (original scenarios), 200 (add-on scenarios), 213 (2.15 saves).
//!    Negative means the shareware ("demo format") order, which is not supported.
//! 3. `write_file_2`: game, config, sys, info, power, weather, news, world, tutor, seek path (bookmarks
//!    0x1065–0x106F).
//! 4. `write_file_1`: the resource tables' play state (bookmarks 0x1001–0x1009).
//! 5. `write_file_3`: the object arrays (bookmarks 0x10C9–0x10D8). `config_adv` (0x10D8) only from 213.

mod record;
pub mod records;

pub use record::{Decode, FieldPath, Value, Visit, fields_of};
use records::*;

use crate::{FormatError, Result};

/// `GAME_VERSION` in `AM.cpp`: the newest version this reader (and the game) understands.
pub const GAME_VERSION: i16 = 213;
/// `#define BOOK_MARK 0x1000` in `OGFILE2.cpp`.
const BOOK_MARK: i16 = 0x1000;

/// `MAX_NATION` (`GAMEDEF.h`).
pub const MAX_NATION: usize = 7;
/// `MAX_WORKER` (`OFIRM.h`).
pub const MAX_WORKER: usize = 8;
/// `MAX_RAW` (`ORAWRES.h`).
pub const MAX_RAW: usize = 3;
/// `MAX_ACTIVE_MONSTER` (`OMONSRES.h`).
pub const MAX_ACTIVE_MONSTER: usize = 3;
/// `World::max_x_loc` / `max_y_loc`: every map is 200×200 (`OGENMAP.cpp`, `OWORLD.cpp`). The location
/// block is too large for its byte count, so the reader needs the size.
pub const MAP_SIZE: usize = 200;

/// `VERSION_1_*` (`OGF_V1.h`): table sizes of version 1 files.
const VERSION_1_MAX_RACE: usize = 7;
const VERSION_1_UNITRES_UNIT_INFO_COUNT: usize = 37;

/// Firm ids (`OFIRMID.h`).
pub mod firm_id {
    pub const BASE: i16 = 1;
    pub const FACTORY: i16 = 2;
    pub const INN: i16 = 3;
    pub const MARKET: i16 = 4;
    pub const CAMP: i16 = 5;
    pub const MINE: i16 = 6;
    pub const RESEARCH: i16 = 7;
    pub const WAR_FACTORY: i16 = 8;
    pub const HARBOR: i16 = 9;
    pub const MONSTER: i16 = 10;
}

/// Which derived record follows a unit: `UnitArray::unit_class_size()` (`OUNITA.cpp`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UnitClass {
    Plain,
    Caravan,
    Marine,
    ExpCart,
    Monster,
    Vehicle,
    God,
}

/// Which derived record follows a bullet: `BulletArray::bullet_class_size()` (`OBULLETA.cpp`), from the
/// bullet sprite's `sprite_sub_type`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BulletClass {
    /// `Bullet` and `BulletFlame`: no derived record.
    Plain,
    Projectile,
    Homing,
}

/// Game data the file does not carry but its layout depends on. Build it from the game databases
/// (`sk_data::LegacyData::save_schema()`).
#[derive(Debug, Clone)]
pub struct SaveSchema {
    /// `race_res.race_count`.
    pub race_count: usize,
    /// `unit_res.unit_info_count`.
    pub unit_info_count: usize,
    /// Indexed by `unit_id - 1`.
    pub unit_classes: Vec<UnitClass>,
    /// Indexed by bullet `sprite_id - 1`. Sprites that are not bullets can be anything.
    pub bullet_classes: Vec<BulletClass>,
}

impl SaveSchema {
    fn unit_class(&self, unit_id: i16) -> Result<UnitClass> {
        usize::try_from(unit_id - 1)
            .ok()
            .and_then(|i| self.unit_classes.get(i).copied())
            .ok_or_else(|| invalid(format!("unknown unit id {unit_id}")))
    }

    fn bullet_class(&self, sprite_id: i16) -> Result<BulletClass> {
        usize::try_from(sprite_id - 1)
            .ok()
            .and_then(|i| self.bullet_classes.get(i).copied())
            .ok_or_else(|| invalid(format!("unknown bullet sprite id {sprite_id}")))
    }
}

/// A whole saved game or scenario.
#[derive(Debug, Clone)]
pub struct SaveGame {
    pub header: GameFileHeader,
    /// 100, 200 or 213.
    pub version: i16,
    // write_file_2
    pub game: GameGF,
    pub config: ConfigGF,
    pub sys: SysSection,
    pub info: InfoGF,
    pub power: PowerGF,
    pub weather: WeatherGF,
    pub magic_weather: MagicWeatherGF,
    pub news: NewsSection,
    pub world: WorldSection,
    pub tutor: TutorSection,
    /// `seek_path.total_node_avail`.
    pub seek_path_total_node_avail: i16,
    // write_file_1
    pub race_res: RaceResSection,
    pub unit_res: UnitResSection,
    pub firm_res: Vec<FirmInfoGF>,
    /// `town_res.town_name_used_array`.
    pub town_name_used: Vec<u8>,
    pub tech_res: TechResSection,
    pub talk_res: TalkResSection,
    /// `raw_res.raw_info_array`.
    pub raw_res: Vec<RawInfoState>,
    pub god_res: Vec<GodInfoGF>,
    /// `monster_res.active_monster_array`.
    pub active_monsters: Vec<i16>,
    // write_file_3
    pub units: UnitArraySection,
    pub bullets: BulletArraySection,
    pub sites: SiteArraySection,
    pub towns: TownArraySection,
    pub nations: NationArraySection,
    pub firms: FirmArraySection,
    pub tornados: SpriteSlots<TornadoGF>,
    pub rebels: Slots<RebelGF>,
    pub spies: SpyArraySection,
    pub snow_ground: SnowGroundArrayGF,
    pub regions: RegionArraySection,
    /// The news array is written twice (bookmarks 108 and 212).
    pub news_again: NewsSection,
    pub rocks: RawDynArray<RockRec>,
    pub dirts: RawDynArray<RockRec>,
    pub firm_dies: RawDynArray<FirmDieRec>,
    /// Version 213 and later.
    pub config_adv: Option<ConfigAdvGF>,
}

impl SaveGame {
    /// Whether the records are version 1 (`same_version` is false in the game).
    pub fn is_version_1(&self) -> bool {
        self.version / 100 != GAME_VERSION / 100
    }
}

/// A record that has a different layout in version 1 files.
#[derive(Debug, Clone)]
pub enum Versioned<V1, V2> {
    V1(V1),
    V2(V2),
}

/// `Sys::write_file`.
#[derive(Debug, Clone, PartialEq)]
pub struct SysSection {
    /// `misc.get_random_seed()` at save time.
    pub random_seed: i32,
    pub day_frame_count: i32,
    pub frame_count: i32,
    pub view_mode: i16,
}

/// `NewsArray::write_file`.
#[derive(Debug, Clone)]
pub struct NewsSection {
    pub news_type_option: i8,
    pub news_who_option: i16,
    pub last_clear_recno: i32,
    pub array: DynArrayGF,
    pub news: Vec<NewsGF>,
}

/// `World::write_file`.
#[derive(Debug, Clone)]
pub struct WorldSection {
    /// `MAP_SIZE * MAP_SIZE` cells, row by row.
    pub loc_matrix: Vec<LocationGF>,
    pub scan_fire_x: i16,
    pub scan_fire_y: i16,
    pub lightning_signal: i16,
    pub plant_count: i32,
    pub plant_limit: i32,
    pub map_mode: i16,
    pub power_mode: i16,
    pub map_cur_x_loc: i32,
    pub map_cur_y_loc: i32,
    pub zoom_init_lightning: i32,
    pub zoom_vibration: i32,
    pub lightning_x1: i16,
    pub lightning_y1: i16,
    pub lightning_x2: i16,
    pub lightning_y2: i16,
}

/// `Tutor::write_file`.
#[derive(Debug, Clone, PartialEq)]
pub struct TutorSection {
    pub cur_tutor_id: i16,
    pub cur_text_block_id: i16,
}

/// `RaceRes::write_file`.
#[derive(Debug, Clone)]
pub struct RaceResSection {
    /// `race_info_array[i].town_name_used_count`.
    pub town_name_used_count: Vec<i16>,
    pub name_used: Vec<u8>,
}

/// `UnitRes::write_file`.
#[derive(Debug, Clone)]
pub struct UnitResSection {
    pub mobile_monster_count: i16,
    /// Per unit type, indexed by `unit_id - 1`.
    pub units: Vec<UnitInfoState>,
}

/// The play state of one `UnitInfo`.
#[derive(Debug, Clone)]
pub struct UnitInfoState {
    pub nation_tech_level: [i8; MAX_NATION],
    pub nation_unit_count: [i16; MAX_NATION],
    pub nation_general_count: [i16; MAX_NATION],
}

/// `TechRes::write_file`.
#[derive(Debug, Clone)]
pub struct TechResSection {
    pub classes: Vec<TechClassGF>,
    pub techs: Vec<TechInfoGF>,
}

/// `TalkRes::write_file`.
#[derive(Debug, Clone)]
pub struct TalkResSection {
    pub talk_res: TalkResGF,
    pub array: DynArrayGF,
    pub msgs: Vec<TalkMsgGF>,
    pub empty_rooms: Vec<EmptyRoom>,
}

/// The play state of one `RawInfo`.
#[derive(Debug, Clone)]
pub struct RawInfoState {
    pub raw_supply_firms: ShortDynArray,
    pub product_supply_firms: ShortDynArray,
}

/// `dynarray_short_write_file` (`OGFILE2.cpp`): a `DynArray` of `short`.
#[derive(Debug, Clone)]
pub struct ShortDynArray {
    pub array: DynArrayGF,
    pub values: Vec<i16>,
}

/// `struct EmptyRoom` (`ODYNARRB.h`, packed): a deleted slot that `DynArrayB` may reuse.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EmptyRoom {
    pub recno: i16,
    pub deleted_game_date: i32,
}

impl Decode for EmptyRoom {
    const SIZE: usize = 6;
    fn decode(b: &[u8]) -> Self {
        Self {
            recno: i16::decode(b),
            deleted_game_date: i32::decode(&b[2..]),
        }
    }
}

/// Objects by record number: `slots[recno - 1]` is `None` for a deleted object. Keeps the empty-room list,
/// which decides which slot the next new object takes.
#[derive(Debug, Clone)]
pub struct Slots<T> {
    pub slots: Vec<Option<T>>,
    pub empty_rooms: Vec<EmptyRoom>,
}

impl<T> Slots<T> {
    /// Live objects as `(recno, object)`.
    pub fn live(&self) -> impl Iterator<Item = (usize, &T)> {
        self.slots
            .iter()
            .enumerate()
            .filter_map(|(i, s)| s.as_ref().map(|s| (i + 1, s)))
    }
}

/// A `SpriteArray` (tornados): slots plus `restart_recno`.
#[derive(Debug, Clone)]
pub struct SpriteSlots<T> {
    pub restart_recno: i16,
    pub slots: Slots<T>,
}

/// `UnitArray::write_file`.
#[derive(Debug, Clone)]
pub struct UnitArraySection {
    pub restart_recno: i16,
    pub selected_recno: i16,
    pub selected_count: i16,
    pub cur_group_id: i32,
    pub cur_team_id: i32,
    pub idle_blocked_unit_reset_count: i16,
    pub unit_search_tries: i32,
    pub unit_search_tries_flag: i16,
    pub visible_unit_count: i16,
    pub units: Slots<UnitRecord>,
}

/// One unit: `Unit::write_file` and `write_derived_file`.
#[derive(Debug, Clone)]
pub struct UnitRecord {
    pub unit_id: i16,
    pub unit: UnitGF,
    /// Present when `unit.has_result_node_array` is set: `result_node_count` nodes.
    pub result_nodes: Option<Vec<ResultNodeGF>>,
    /// Present when `unit.has_way_point_array` is set: `way_point_array_size` nodes.
    pub way_points: Option<Vec<ResultNodeGF>>,
    pub team_info: Option<TeamInfoGF>,
    pub derived: UnitDerived,
}

#[derive(Debug, Clone)]
pub enum UnitDerived {
    None,
    Caravan(UnitCaravanGF),
    Marine(UnitMarineGF),
    ExpCart(UnitExpCartGF),
    Monster(UnitMonsterGF),
    Vehicle(UnitVehicleGF),
    God(UnitGodGF),
}

/// `BulletArray::write_file`.
#[derive(Debug, Clone)]
pub struct BulletArraySection {
    pub restart_recno: i16,
    pub bullets: Slots<BulletRecord>,
}

/// One bullet. `sprite_id` is written before it and repeated inside `bullet`.
#[derive(Debug, Clone)]
pub struct BulletRecord {
    pub sprite_id: i16,
    pub bullet: BulletGF,
    pub derived: BulletDerived,
}

#[derive(Debug, Clone)]
pub enum BulletDerived {
    None,
    Projectile(ProjectileGF),
    Homing(BulletHomingGF),
}

/// `SiteArray::write_file`. Sites are a plain `DynArrayB` body: deleted sites stay in it.
#[derive(Debug, Clone)]
pub struct SiteArraySection {
    pub selected_recno: i16,
    pub untapped_raw_count: i16,
    pub scroll_count: i16,
    pub gold_coin_count: i16,
    pub std_raw_site_count: i16,
    pub array: DynArrayGF,
    pub sites: Vec<SiteGF>,
    pub empty_rooms: Vec<EmptyRoom>,
}

/// `TownArray::write_file`.
#[derive(Debug, Clone)]
pub struct TownArraySection {
    pub selected_recno: i16,
    pub town_array: Versioned<Version_1_TownArrayGF, TownArrayGF>,
    /// `Town::if_town_recno`.
    pub if_town_recno: i16,
    pub towns: Slots<Versioned<Version_1_TownGF, TownGF>>,
}

/// `NationArray::write_file`.
#[derive(Debug, Clone)]
pub struct NationArraySection {
    pub nation_array: Versioned<Version_1_NationArrayGF, NationArrayGF>,
    pub nations: Slots<NationRecord>,
}

/// One nation: `Nation::write_file`.
#[derive(Debug, Clone)]
pub struct NationRecord {
    pub nation: Versioned<Version_1_NationGF, NationGF>,
    pub action_array: DynArrayGF,
    pub actions: Vec<ActionNodeGF>,
    /// `ai_town_array` … `ai_general_array`, in [`AI_INFO_ARRAYS`] order.
    pub ai_info: Vec<AiInfo>,
}

/// Names of [`NationRecord::ai_info`], in file order.
pub const AI_INFO_ARRAYS: [&str; 13] = [
    "ai_town",
    "ai_base",
    "ai_mine",
    "ai_factory",
    "ai_market",
    "ai_inn",
    "ai_camp",
    "ai_research",
    "ai_war",
    "ai_harbor",
    "ai_caravan",
    "ai_ship",
    "ai_general",
];

/// `write_ai_info` (`OGFILE3.cpp`): one of a nation's AI record lists.
#[derive(Debug, Clone)]
pub struct AiInfo {
    pub count: i16,
    /// Allocated size of the array in the game; not data.
    pub size: i16,
    pub recnos: Vec<i16>,
}

/// `FirmArray::write_file`.
#[derive(Debug, Clone)]
pub struct FirmArraySection {
    pub process_recno: i16,
    pub selected_recno: i16,
    pub firm_menu_mode: i16,
    pub action_spy_recno: i16,
    pub bribe_result: i16,
    pub assassinate_result: i16,
    pub firms: Slots<FirmRecord>,
}

/// One firm: `Firm::write_file` and `write_derived_file`.
#[derive(Debug, Clone)]
pub struct FirmRecord {
    pub firm_id: i16,
    pub firm: FirmGF,
    /// `MAX_WORKER` workers, for firm types whose `FirmInfo::need_worker` is set.
    pub workers: Option<Vec<WorkerGF>>,
    pub derived: FirmDerived,
}

#[derive(Debug, Clone)]
pub enum FirmDerived {
    Base(FirmBaseGF),
    Factory(FirmFactoryGF),
    Inn(FirmInnGF),
    Market(FirmMarketGF),
    Camp(FirmCampGF),
    Mine(FirmMineGF),
    Research(FirmResearchGF),
    War(FirmWarGF),
    Harbor(FirmHarborGF),
    Monster(FirmMonsterGF),
}

/// `SpyArray::write_file`: a `DynArray` of `Spy` written field by field. Deleted spies are written as zeros.
#[derive(Debug, Clone)]
pub struct SpyArraySection {
    pub array: DynArrayGF,
    pub spies: Vec<SpyRec>,
    pub empty_rooms: Vec<EmptyRoom>,
}

/// One spy as `SpyArray::write_file` writes it (15 bytes).
#[derive(Debug, Clone, PartialEq)]
pub struct SpyRec {
    pub spy_recno: i16,
    pub spy_place: i8,
    pub spy_place_para: i16,
    pub spy_skill: i8,
    pub spy_loyalty: i8,
    pub true_nation_recno: i8,
    pub cloaked_nation_recno: i8,
    pub notify_cloaked_nation_flag: i8,
    pub exposed_flag: i8,
    pub race_id: i8,
    pub name_id: u16,
    pub action_mode: i8,
}

impl Decode for SpyRec {
    const SIZE: usize = 15;
    fn decode(b: &[u8]) -> Self {
        Self {
            spy_recno: i16::decode(b),
            spy_place: i8::decode(&b[2..]),
            spy_place_para: i16::decode(&b[3..]),
            spy_skill: i8::decode(&b[5..]),
            spy_loyalty: i8::decode(&b[6..]),
            true_nation_recno: i8::decode(&b[7..]),
            cloaked_nation_recno: i8::decode(&b[8..]),
            notify_cloaked_nation_flag: i8::decode(&b[9..]),
            exposed_flag: i8::decode(&b[10..]),
            race_id: i8::decode(&b[11..]),
            name_id: u16::decode(&b[12..]),
            action_mode: i8::decode(&b[14..]),
        }
    }
}

/// `RegionArray::write_file`.
#[derive(Debug, Clone)]
pub struct RegionArraySection {
    pub region_array: RegionArrayGF,
    pub regions: Vec<RegionInfoGF>,
    pub stats: Vec<RegionStatGF>,
    /// Region connectivity, one bit per region pair.
    pub connect_bits: Vec<u8>,
}

/// A `DynArrayB` written with `DynArrayB::write_file`: the raw in-memory objects.
#[derive(Debug, Clone)]
pub struct RawDynArray<T> {
    pub array: DynArrayGF,
    pub items: Vec<T>,
    pub empty_rooms: Vec<EmptyRoom>,
}

/// `class Rock` (`OROCK.h`) as the C++ compiler lays it out in memory (12 bytes, `seed` 4-aligned at offset
/// 8, no padding). Also used for dirt. The game writes the object raw, so the layout is the compiler's.
#[derive(Debug, Clone, PartialEq)]
pub struct RockRec {
    pub rock_recno: i16,
    pub cur_frame: i8,
    pub delay_remain: i8,
    pub loc_x: i16,
    pub loc_y: i16,
    /// The rock's own random seed (`Rock::random()`).
    pub seed: u32,
}

impl Decode for RockRec {
    const SIZE: usize = 12;
    fn decode(b: &[u8]) -> Self {
        Self {
            rock_recno: i16::decode(b),
            cur_frame: i8::decode(&b[2..]),
            delay_remain: i8::decode(&b[3..]),
            loc_x: i16::decode(&b[4..]),
            loc_y: i16::decode(&b[6..]),
            seed: u32::decode(&b[8..]),
        }
    }
}

/// `class FirmDie` (`OFIRMDIE.h`): nine shorts, written raw.
#[derive(Debug, Clone, PartialEq)]
pub struct FirmDieRec {
    pub firm_id: i16,
    pub firm_build_id: i16,
    pub nation_recno: i16,
    pub frame: i16,
    pub frame_delay_count: i16,
    pub loc_x1: i16,
    pub loc_y1: i16,
    pub loc_x2: i16,
    pub loc_y2: i16,
}

impl Decode for FirmDieRec {
    const SIZE: usize = 18;
    fn decode(b: &[u8]) -> Self {
        let s: [i16; 9] = Decode::decode(b);
        Self {
            firm_id: s[0],
            firm_build_id: s[1],
            nation_recno: s[2],
            frame: s[3],
            frame_delay_count: s[4],
            loc_x1: s[5],
            loc_y1: s[6],
            loc_x2: s[7],
            loc_y2: s[8],
        }
    }
}

// ------------------------------------------------------------------------------------------------------
// Reading

fn invalid(detail: String) -> FormatError {
    FormatError::Invalid {
        what: "saved game",
        detail,
    }
}

/// A cursor over a `File::STRUCTURED` stream.
struct Rd<'a> {
    b: &'a [u8],
    pos: usize,
}

impl<'a> Rd<'a> {
    fn take(&mut self, n: usize, what: &'static str) -> Result<&'a [u8]> {
        let s = crate::bytes::slice(self.b, self.pos, n, what)?;
        self.pos += n;
        Ok(s)
    }

    fn val<T: Decode>(&mut self, what: &'static str) -> Result<T> {
        Ok(T::decode(self.take(T::SIZE, what)?))
    }

    fn i16(&mut self, what: &'static str) -> Result<i16> {
        self.val(what)
    }

    fn i32(&mut self, what: &'static str) -> Result<i32> {
        self.val(what)
    }

    /// One `file_write` block of exactly `len` bytes.
    fn block(&mut self, len: usize, what: &'static str) -> Result<&'a [u8]> {
        let at = self.pos;
        let prefix = self.val::<u16>(what)? as usize;
        let expect = if len > 0xFFFF { 0 } else { len };
        if prefix != expect {
            return Err(invalid(format!(
                "{what}: block at byte {at} has {prefix} bytes, expected {expect} ({len} bytes of data)"
            )));
        }
        self.take(len, what)
    }

    /// One block holding a single record.
    fn rec<T: Decode>(&mut self, what: &'static str) -> Result<T> {
        Ok(T::decode(self.block(T::SIZE, what)?))
    }

    /// One block holding `n` records.
    fn recs<T: Decode>(&mut self, n: usize, what: &'static str) -> Result<Vec<T>> {
        let b = self.block(n * T::SIZE, what)?;
        Ok((0..n).map(|i| T::decode(&b[i * T::SIZE..])).collect())
    }

    /// One block of records whose count is given by the block's own byte count (must be under 64 KiB).
    fn recs_sized<T: Decode>(&mut self, what: &'static str) -> Result<Vec<T>> {
        let at = self.pos;
        let len = self.val::<u16>(what)? as usize;
        if !len.is_multiple_of(T::SIZE) {
            return Err(invalid(format!(
                "{what}: block at byte {at} has {len} bytes, not a multiple of {}",
                T::SIZE
            )));
        }
        let b = self.take(len, what)?;
        Ok(b.chunks_exact(T::SIZE).map(T::decode).collect())
    }

    /// `file_put_short_array`: a block of `n` shorts.
    fn shorts(&mut self, n: usize, what: &'static str) -> Result<Vec<i16>> {
        self.recs(n, what)
    }

    fn book_mark(&mut self, n: i16) -> Result<()> {
        let at = self.pos;
        let got = self.i16("book mark")?;
        if got != BOOK_MARK + n {
            return Err(invalid(format!(
                "byte {at}: book mark {got:#x}, expected {:#x}",
                BOOK_MARK + n
            )));
        }
        Ok(())
    }

    /// `DynArrayB::write_empty_room`.
    fn empty_rooms(&mut self) -> Result<Vec<EmptyRoom>> {
        let n = count(self.i16("empty room count")?, "empty room count")?;
        if n == 0 {
            Ok(Vec::new())
        } else {
            self.recs(n, "empty rooms")
        }
    }

    /// The per-slot loop of `write_ptr_array` style arrays: a bare `i16` per slot, 0 for a deleted object,
    /// then the object.
    fn slots<T>(&mut self, n: usize, mut read: impl FnMut(&mut Self, i16) -> Result<T>) -> Result<Slots<T>> {
        let mut slots = Vec::with_capacity(n);
        for _ in 0..n {
            let tag = self.i16("slot tag")?;
            slots.push(if tag == 0 { None } else { Some(read(self, tag)?) });
        }
        Ok(Slots {
            slots,
            empty_rooms: self.empty_rooms()?,
        })
    }
}

fn count(v: impl TryInto<usize> + Copy + std::fmt::Display, what: &str) -> Result<usize> {
    v.try_into().map_err(|_| invalid(format!("negative {what}: {v}")))
}

/// Read a saved game or scenario.
pub fn read_save(data: &[u8], schema: &SaveSchema) -> Result<SaveGame> {
    let mut r = Rd { b: data, pos: 0 };

    let header: GameFileHeader = r.rec("header")?;
    let version = r.i16("version")?;
    if version < 0 {
        return Err(invalid(format!("shareware (demo format) file, version {version}")));
    }
    if version > GAME_VERSION {
        return Err(invalid(format!("version {version} is newer than {GAME_VERSION}")));
    }
    let v1 = version / 100 != GAME_VERSION / 100;

    // ---- write_file_2 ----
    r.book_mark(101)?;
    let game = r.rec("game")?;
    r.book_mark(102)?;
    let config = r.rec("config")?;
    r.book_mark(103)?;
    let sys = SysSection {
        random_seed: r.i32("sys")?,
        day_frame_count: r.i32("sys")?,
        frame_count: r.i32("sys")?,
        view_mode: r.i16("sys")?,
    };
    r.book_mark(104)?;
    let info = r.rec("info")?;
    r.book_mark(105)?;
    let power = r.rec("power")?;
    r.book_mark(106)?;
    let weather = r.rec("weather")?;
    r.book_mark(107)?;
    let magic_weather = r.rec("magic weather")?;
    r.book_mark(108)?;
    let news = read_news(&mut r)?;
    r.book_mark(109)?;
    let world = read_world(&mut r)?;
    r.book_mark(110)?;
    let tutor = TutorSection {
        cur_tutor_id: r.i16("tutor")?,
        cur_text_block_id: r.i16("tutor")?,
    };
    r.book_mark(111)?;
    let seek_path_total_node_avail = r.i16("seek path")?;

    // ---- write_file_1 ----
    r.book_mark(1)?;
    let race_count = if v1 { VERSION_1_MAX_RACE } else { schema.race_count };
    let race_res = RaceResSection {
        town_name_used_count: (0..race_count)
            .map(|_| r.i16("race town name count"))
            .collect::<Result<_>>()?,
        name_used: r.recs_sized("race name used")?,
    };
    r.book_mark(2)?;
    let mobile_monster_count = r.i16("unit res")?;
    let unit_info_count = if v1 {
        VERSION_1_UNITRES_UNIT_INFO_COUNT
    } else {
        schema.unit_info_count
    };
    let mut units_state = Vec::with_capacity(unit_info_count);
    for _ in 0..unit_info_count {
        units_state.push(UnitInfoState {
            nation_tech_level: r.rec("unit tech level")?,
            nation_unit_count: r.rec("unit count")?,
            nation_general_count: r.rec("general count")?,
        });
    }
    let unit_res = UnitResSection {
        mobile_monster_count,
        units: units_state,
    };
    r.book_mark(3)?;
    let firm_res: Vec<FirmInfoGF> = r.recs_sized("firm res")?;
    r.book_mark(4)?;
    let town_name_used = r.recs_sized("town name used")?;
    r.book_mark(5)?;
    let tech_res = TechResSection {
        classes: r.recs_sized("tech classes")?,
        techs: r.recs_sized("techs")?,
    };
    r.book_mark(6)?;
    let talk_res = {
        let talk_res = r.rec("talk res")?;
        let array: DynArrayGF = r.rec("talk msg array")?;
        let n = count(array.last_ele, "talk msg count")?;
        let msgs = if n > 0 { r.recs(n, "talk msgs")? } else { Vec::new() };
        TalkResSection {
            talk_res,
            array,
            msgs,
            empty_rooms: r.empty_rooms()?,
        }
    };
    r.book_mark(7)?;
    let mut raw_res = Vec::with_capacity(MAX_RAW);
    for _ in 0..MAX_RAW {
        raw_res.push(RawInfoState {
            raw_supply_firms: read_short_dynarray(&mut r)?,
            product_supply_firms: read_short_dynarray(&mut r)?,
        });
    }
    r.book_mark(8)?;
    let god_res = r.recs_sized("god res")?;
    r.book_mark(9)?;
    let active_monsters = r.shorts(MAX_ACTIVE_MONSTER, "active monsters")?;

    // ---- write_file_3 ----
    r.book_mark(201)?;
    let units = read_units(&mut r, schema)?;
    r.book_mark(202)?;
    let bullets = read_bullets(&mut r, schema)?;
    r.book_mark(203)?;
    let sites = read_sites(&mut r)?;
    r.book_mark(204)?;
    let towns = read_towns(&mut r, v1)?;
    r.book_mark(205)?;
    let nations = read_nations(&mut r, v1)?;
    r.book_mark(206)?;
    let firms = read_firms(&mut r, &firm_res)?;
    r.book_mark(207)?;
    let tornados = {
        let restart_recno = r.i16("tornado restart recno")?;
        let n = count(r.i16("tornado count")?, "tornado count")?;
        SpriteSlots {
            restart_recno,
            slots: r.slots(n, |r, _| r.rec("tornado"))?,
        }
    };
    r.book_mark(208)?;
    let rebels = {
        let n = count(r.i16("rebel count")?, "rebel count")?;
        r.slots(n, |r, _| r.rec("rebel"))?
    };
    r.book_mark(209)?;
    let spies = read_spies(&mut r)?;
    r.book_mark(210)?;
    let snow_ground = r.rec("snow ground")?;
    r.book_mark(211)?;
    let regions = read_regions(&mut r)?;
    r.book_mark(212)?;
    let news_again = read_news(&mut r)?;
    r.book_mark(213)?;
    let rocks = read_raw_dynarray(&mut r, "rocks")?;
    r.book_mark(214)?;
    let dirts = read_raw_dynarray(&mut r, "dirts")?;
    r.book_mark(215)?;
    let firm_dies = read_raw_dynarray(&mut r, "firm dies")?;
    let config_adv = if version >= 213 {
        r.book_mark(216)?;
        Some(r.rec("config adv")?)
    } else {
        None
    };

    if r.pos != data.len() {
        return Err(invalid(format!(
            "{} bytes left after the last section (at byte {})",
            data.len() - r.pos,
            r.pos
        )));
    }

    Ok(SaveGame {
        header,
        version,
        game,
        config,
        sys,
        info,
        power,
        weather,
        magic_weather,
        news,
        world,
        tutor,
        seek_path_total_node_avail,
        race_res,
        unit_res,
        firm_res,
        town_name_used,
        tech_res,
        talk_res,
        raw_res,
        god_res,
        active_monsters,
        units,
        bullets,
        sites,
        towns,
        nations,
        firms,
        tornados,
        rebels,
        spies,
        snow_ground,
        regions,
        news_again,
        rocks,
        dirts,
        firm_dies,
        config_adv,
    })
}

/// Read only the header (`GameFile::read_game_header`), for listing saved games.
pub fn read_header(data: &[u8]) -> Result<GameFileHeader> {
    Rd { b: data, pos: 0 }.rec("header")
}

// port of OGFILE3.cpp: NewsArray::write_file()
fn read_news(r: &mut Rd) -> Result<NewsSection> {
    let news_type_option = r.rec("news type option")?;
    let news_who_option = r.i16("news who option")?;
    let last_clear_recno = r.i32("news last clear recno")?;
    let array: DynArrayGF = r.rec("news array")?;
    let n = count(array.last_ele, "news count")?;
    let news = if n > 0 { r.recs(n, "news")? } else { Vec::new() };
    Ok(NewsSection {
        news_type_option,
        news_who_option,
        last_clear_recno,
        array,
        news,
    })
}

// port of OGFILE2.cpp: World::write_file()
fn read_world(r: &mut Rd) -> Result<WorldSection> {
    Ok(WorldSection {
        loc_matrix: r.recs(MAP_SIZE * MAP_SIZE, "location matrix")?,
        scan_fire_x: r.i16("world")?,
        scan_fire_y: r.i16("world")?,
        lightning_signal: r.i16("world")?,
        plant_count: r.i32("world")?,
        plant_limit: r.i32("world")?,
        map_mode: r.i16("world")?,
        power_mode: r.i16("world")?,
        map_cur_x_loc: r.i32("world")?,
        map_cur_y_loc: r.i32("world")?,
        zoom_init_lightning: r.i32("world")?,
        zoom_vibration: r.i32("world")?,
        lightning_x1: r.i16("world")?,
        lightning_y1: r.i16("world")?,
        lightning_x2: r.i16("world")?,
        lightning_y2: r.i16("world")?,
    })
}

// port of OGFILE2.cpp: dynarray_short_write_file()
fn read_short_dynarray(r: &mut Rd) -> Result<ShortDynArray> {
    let array: DynArrayGF = r.rec("short dyn array")?;
    let n = count(array.last_ele, "short dyn array count")?;
    let values = if n > 0 {
        r.shorts(n, "short dyn array body")?
    } else {
        Vec::new()
    };
    Ok(ShortDynArray { array, values })
}

// port of OGFILE3.cpp: UnitArray::write_file(), Unit::write_file(), Unit*::write_derived_file()
fn read_units(r: &mut Rd, schema: &SaveSchema) -> Result<UnitArraySection> {
    let restart_recno = r.i16("unit array")?;
    let n = count(r.i16("unit count")?, "unit count")?;
    let selected_recno = r.i16("unit array")?;
    let selected_count = r.i16("unit array")?;
    let cur_group_id = r.i32("unit array")?;
    let cur_team_id = r.i32("unit array")?;
    let idle_blocked_unit_reset_count = r.i16("unit array")?;
    let unit_search_tries = r.i32("unit array")?;
    let unit_search_tries_flag = r.i16("unit array")?;
    let visible_unit_count = r.i16("unit array")?;
    for _ in 0..4 {
        r.i16("unit array unused")?;
    }
    let units = r.slots(n, |r, unit_id| {
        let unit: UnitGF = r.rec("unit")?;
        let result_nodes = if unit.has_result_node_array != 0 {
            Some(r.recs(count(unit.result_node_count, "result node count")?, "result nodes")?)
        } else {
            None
        };
        let way_points = if unit.has_way_point_array != 0 {
            Some(r.recs(count(unit.way_point_array_size, "way point array size")?, "way points")?)
        } else {
            None
        };
        let team_info = if unit.has_team_info != 0 {
            Some(r.rec("team info")?)
        } else {
            None
        };
        let derived = match schema.unit_class(unit_id)? {
            UnitClass::Plain => UnitDerived::None,
            UnitClass::Caravan => UnitDerived::Caravan(r.rec("unit caravan")?),
            UnitClass::Marine => UnitDerived::Marine(r.rec("unit marine")?),
            UnitClass::ExpCart => UnitDerived::ExpCart(r.rec("unit explosive cart")?),
            UnitClass::Monster => UnitDerived::Monster(r.rec("unit monster")?),
            UnitClass::Vehicle => UnitDerived::Vehicle(r.rec("unit vehicle")?),
            UnitClass::God => UnitDerived::God(r.rec("unit god")?),
        };
        Ok(UnitRecord {
            unit_id,
            unit,
            result_nodes,
            way_points,
            team_info,
            derived,
        })
    })?;
    Ok(UnitArraySection {
        restart_recno,
        selected_recno,
        selected_count,
        cur_group_id,
        cur_team_id,
        idle_blocked_unit_reset_count,
        unit_search_tries,
        unit_search_tries_flag,
        visible_unit_count,
        units,
    })
}

// port of OGFILE3.cpp: BulletArray::write_file(), Bullet::write_file(), Bullet*::write_derived_file()
fn read_bullets(r: &mut Rd, schema: &SaveSchema) -> Result<BulletArraySection> {
    let restart_recno = r.i16("bullet array")?;
    let n = count(r.i16("bullet count")?, "bullet count")?;
    let bullets = r.slots(n, |r, sprite_id| {
        let bullet = r.rec("bullet")?;
        let derived = match schema.bullet_class(sprite_id)? {
            BulletClass::Plain => BulletDerived::None,
            BulletClass::Projectile => BulletDerived::Projectile(r.rec("projectile")?),
            BulletClass::Homing => BulletDerived::Homing(r.rec("homing bullet")?),
        };
        Ok(BulletRecord {
            sprite_id,
            bullet,
            derived,
        })
    })?;
    Ok(BulletArraySection { restart_recno, bullets })
}

// port of OGFILE3.cpp: SiteArray::write_file()
fn read_sites(r: &mut Rd) -> Result<SiteArraySection> {
    let selected_recno = r.i16("site array")?;
    let untapped_raw_count = r.i16("site array")?;
    let scroll_count = r.i16("site array")?;
    let gold_coin_count = r.i16("site array")?;
    let std_raw_site_count = r.i16("site array")?;
    let array: DynArrayGF = r.rec("site dyn array")?;
    let n = count(array.last_ele, "site count")?;
    let sites = if n > 0 { r.recs(n, "sites")? } else { Vec::new() };
    Ok(SiteArraySection {
        selected_recno,
        untapped_raw_count,
        scroll_count,
        gold_coin_count,
        std_raw_site_count,
        array,
        sites,
        empty_rooms: r.empty_rooms()?,
    })
}

// port of OGFILE3.cpp: TownArray::write_file()
fn read_towns(r: &mut Rd, v1: bool) -> Result<TownArraySection> {
    let n = count(r.i16("town count")?, "town count")?;
    let selected_recno = r.i16("town array")?;
    let town_array = if v1 {
        Versioned::V1(r.rec("town array v1")?)
    } else {
        Versioned::V2(r.rec("town array")?)
    };
    let if_town_recno = r.i16("town array")?;
    let towns = r.slots(n, |r, _| {
        Ok(if v1 {
            Versioned::V1(r.rec("town v1")?)
        } else {
            Versioned::V2(r.rec("town")?)
        })
    })?;
    Ok(TownArraySection {
        selected_recno,
        town_array,
        if_town_recno,
        towns,
    })
}

// port of OGFILE3.cpp: NationArray::write_file(), Nation::write_file(), write_ai_info()
fn read_nations(r: &mut Rd, v1: bool) -> Result<NationArraySection> {
    let nation_array = if v1 {
        Versioned::V1(r.rec("nation array v1")?)
    } else {
        Versioned::V2(r.rec("nation array")?)
    };
    let n = count(r.i16("nation count")?, "nation count")?;
    let nations = r.slots(n, |r, _| {
        let nation = if v1 {
            Versioned::V1(r.rec("nation v1")?)
        } else {
            Versioned::V2(r.rec("nation")?)
        };
        let action_array: DynArrayGF = r.rec("nation action array")?;
        let na = count(action_array.last_ele, "nation action count")?;
        let actions = if na > 0 {
            r.recs(na, "nation actions")?
        } else {
            Vec::new()
        };
        let mut ai_info = Vec::with_capacity(AI_INFO_ARRAYS.len());
        for _ in AI_INFO_ARRAYS {
            let count_ = r.i16("ai info count")?;
            let size = r.i16("ai info size")?;
            let recnos = r.shorts(count(count_, "ai info count")?, "ai info")?;
            ai_info.push(AiInfo {
                count: count_,
                size,
                recnos,
            });
        }
        Ok(NationRecord {
            nation,
            action_array,
            actions,
            ai_info,
        })
    })?;
    Ok(NationArraySection { nation_array, nations })
}

// port of OGFILE3.cpp: FirmArray::write_file(), Firm::write_file(), Firm*::write_derived_file()
fn read_firms(r: &mut Rd, firm_res: &[FirmInfoGF]) -> Result<FirmArraySection> {
    let n = count(r.i16("firm count")?, "firm count")?;
    let process_recno = r.i16("firm array")?;
    let selected_recno = r.i16("firm array")?;
    let firm_menu_mode = r.i16("firm array")?;
    let action_spy_recno = r.i16("firm array")?;
    let bribe_result = r.i16("firm array")?;
    let assassinate_result = r.i16("firm array")?;
    let firms = r.slots(n, |r, firm_id| {
        let firm = r.rec("firm")?;
        let info = usize::try_from(firm_id - 1)
            .ok()
            .and_then(|i| firm_res.get(i))
            .ok_or_else(|| invalid(format!("unknown firm id {firm_id}")))?;
        // Firm::read_file reads the workers when firm_res[firm_id]->need_worker.
        let workers = if info.need_worker != 0 {
            Some(r.recs(MAX_WORKER, "workers")?)
        } else {
            None
        };
        let derived = match firm_id {
            firm_id::BASE => FirmDerived::Base(r.rec("firm base")?),
            firm_id::FACTORY => FirmDerived::Factory(r.rec("firm factory")?),
            firm_id::INN => FirmDerived::Inn(r.rec("firm inn")?),
            firm_id::MARKET => FirmDerived::Market(r.rec("firm market")?),
            firm_id::CAMP => FirmDerived::Camp(r.rec("firm camp")?),
            firm_id::MINE => FirmDerived::Mine(r.rec("firm mine")?),
            firm_id::RESEARCH => FirmDerived::Research(r.rec("firm research")?),
            firm_id::WAR_FACTORY => FirmDerived::War(r.rec("firm war factory")?),
            firm_id::HARBOR => FirmDerived::Harbor(r.rec("firm harbor")?),
            firm_id::MONSTER => FirmDerived::Monster(r.rec("firm monster")?),
            _ => return Err(invalid(format!("unknown firm id {firm_id}"))),
        };
        Ok(FirmRecord {
            firm_id,
            firm,
            workers,
            derived,
        })
    })?;
    Ok(FirmArraySection {
        process_recno,
        selected_recno,
        firm_menu_mode,
        action_spy_recno,
        bribe_result,
        assassinate_result,
        firms,
    })
}

// port of OGFILE3.cpp: SpyArray::write_file()
fn read_spies(r: &mut Rd) -> Result<SpyArraySection> {
    // The header is written field by field but has the same 29-byte layout as DynArrayGF.
    let array: DynArrayGF = r.rec("spy array")?;
    let n = count(array.last_ele, "spy count")?;
    let spies = if n > 0 { r.recs(n, "spies")? } else { Vec::new() };
    Ok(SpyArraySection {
        array,
        spies,
        empty_rooms: r.empty_rooms()?,
    })
}

// port of OGFILE3.cpp: RegionArray::write_file()
fn read_regions(r: &mut Rd) -> Result<RegionArraySection> {
    let region_array: RegionArrayGF = r.rec("region array")?;
    let info_count = count(region_array.region_info_count, "region count")?;
    let regions = r.recs(info_count, "regions")?;
    let stat_count = count(r.i16("region stat count")?, "region stat count")?;
    let stats = r.recs(stat_count, "region stats")?;
    let connect_bits_len = (info_count.saturating_sub(1) * info_count / 2).div_ceil(8);
    let connect_bits = if connect_bits_len > 0 {
        r.block(connect_bits_len, "region connect bits")?.to_vec()
    } else {
        Vec::new()
    };
    Ok(RegionArraySection {
        region_array,
        regions,
        stats,
        connect_bits,
    })
}

// port of ODYNARRB.cpp: DynArrayB::write_file()
fn read_raw_dynarray<T: Decode>(r: &mut Rd, what: &'static str) -> Result<RawDynArray<T>> {
    let array: DynArrayGF = r.rec(what)?;
    let n = count(array.last_ele, what)?;
    if n > 0 && array.ele_size as usize != T::SIZE {
        return Err(invalid(format!(
            "{what}: element size {} in file, expected {}",
            array.ele_size,
            T::SIZE
        )));
    }
    let items = if n > 0 { r.recs(n, what)? } else { Vec::new() };
    Ok(RawDynArray {
        array,
        items,
        empty_rooms: r.empty_rooms()?,
    })
}

// ------------------------------------------------------------------------------------------------------
// Field visiting: every leaf of a saved game with its path, for dumps and differential comparison.

macro_rules! visit_fields {
    ($($t:ty { $($f:ident),* $(,)? })*) => {$(
        impl Visit for $t {
            fn visit(&self, p: &mut FieldPath, f: &mut dyn FnMut(&FieldPath, Value)) {
                $( p.field(stringify!($f), &self.$f, f); )*
            }
        }
    )*};
}

visit_fields! {
    SaveGame {
        header, version, game, config, sys, info, power, weather, magic_weather, news, world, tutor,
        seek_path_total_node_avail, race_res, unit_res, firm_res, town_name_used, tech_res, talk_res, raw_res,
        god_res, active_monsters, units, bullets, sites, towns, nations, firms, tornados, rebels, spies,
        snow_ground, regions, news_again, rocks, dirts, firm_dies, config_adv,
    }
    SysSection { random_seed, day_frame_count, frame_count, view_mode }
    NewsSection { news_type_option, news_who_option, last_clear_recno, array, news }
    WorldSection {
        loc_matrix, scan_fire_x, scan_fire_y, lightning_signal, plant_count, plant_limit, map_mode, power_mode,
        map_cur_x_loc, map_cur_y_loc, zoom_init_lightning, zoom_vibration, lightning_x1, lightning_y1,
        lightning_x2, lightning_y2,
    }
    TutorSection { cur_tutor_id, cur_text_block_id }
    RaceResSection { town_name_used_count, name_used }
    UnitResSection { mobile_monster_count, units }
    UnitInfoState { nation_tech_level, nation_unit_count, nation_general_count }
    TechResSection { classes, techs }
    TalkResSection { talk_res, array, msgs, empty_rooms }
    RawInfoState { raw_supply_firms, product_supply_firms }
    ShortDynArray { array, values }
    EmptyRoom { recno, deleted_game_date }
    UnitArraySection {
        restart_recno, selected_recno, selected_count, cur_group_id, cur_team_id, idle_blocked_unit_reset_count,
        unit_search_tries, unit_search_tries_flag, visible_unit_count, units,
    }
    UnitRecord { unit_id, unit, result_nodes, way_points, team_info, derived }
    BulletArraySection { restart_recno, bullets }
    BulletRecord { sprite_id, bullet, derived }
    SiteArraySection {
        selected_recno, untapped_raw_count, scroll_count, gold_coin_count, std_raw_site_count, array, sites,
        empty_rooms,
    }
    TownArraySection { selected_recno, town_array, if_town_recno, towns }
    NationArraySection { nation_array, nations }
    NationRecord { nation, action_array, actions, ai_info }
    AiInfo { count, size, recnos }
    FirmArraySection {
        process_recno, selected_recno, firm_menu_mode, action_spy_recno, bribe_result, assassinate_result, firms,
    }
    FirmRecord { firm_id, firm, workers, derived }
    SpyArraySection { array, spies, empty_rooms }
    SpyRec {
        spy_recno, spy_place, spy_place_para, spy_skill, spy_loyalty, true_nation_recno, cloaked_nation_recno,
        notify_cloaked_nation_flag, exposed_flag, race_id, name_id, action_mode,
    }
    RegionArraySection { region_array, regions, stats, connect_bits }
    RockRec { rock_recno, cur_frame, delay_remain, loc_x, loc_y, seed }
    FirmDieRec { firm_id, firm_build_id, nation_recno, frame, frame_delay_count, loc_x1, loc_y1, loc_x2, loc_y2 }
}

/// Slots are visited by record number (`[#12]`); deleted slots produce no fields.
impl<T: Visit> Visit for Slots<T> {
    fn visit(&self, p: &mut FieldPath, f: &mut dyn FnMut(&FieldPath, Value)) {
        for (recno, v) in self.live() {
            p.recno(recno, v, f);
        }
        p.field("empty_rooms", &self.empty_rooms, f);
    }
}

impl<T: Visit> Visit for SpriteSlots<T> {
    fn visit(&self, p: &mut FieldPath, f: &mut dyn FnMut(&FieldPath, Value)) {
        p.field("restart_recno", &self.restart_recno, f);
        self.slots.visit(p, f);
    }
}

impl<T: Visit> Visit for RawDynArray<T> {
    fn visit(&self, p: &mut FieldPath, f: &mut dyn FnMut(&FieldPath, Value)) {
        p.field("array", &self.array, f);
        p.field("items", &self.items, f);
        p.field("empty_rooms", &self.empty_rooms, f);
    }
}

/// The version is visible in the field names (`v1.` / `v2.`), so a V1 and a V2 record never compare equal.
impl<A: Visit, B: Visit> Visit for Versioned<A, B> {
    fn visit(&self, p: &mut FieldPath, f: &mut dyn FnMut(&FieldPath, Value)) {
        match self {
            Versioned::V1(v) => p.field("v1", v, f),
            Versioned::V2(v) => p.field("v2", v, f),
        }
    }
}

impl Visit for UnitDerived {
    fn visit(&self, p: &mut FieldPath, f: &mut dyn FnMut(&FieldPath, Value)) {
        match self {
            UnitDerived::None => {}
            UnitDerived::Caravan(v) => p.field("caravan", v, f),
            UnitDerived::Marine(v) => p.field("marine", v, f),
            UnitDerived::ExpCart(v) => p.field("exp_cart", v, f),
            UnitDerived::Monster(v) => p.field("monster", v, f),
            UnitDerived::Vehicle(v) => p.field("vehicle", v, f),
            UnitDerived::God(v) => p.field("god", v, f),
        }
    }
}

impl Visit for BulletDerived {
    fn visit(&self, p: &mut FieldPath, f: &mut dyn FnMut(&FieldPath, Value)) {
        match self {
            BulletDerived::None => {}
            BulletDerived::Projectile(v) => p.field("projectile", v, f),
            BulletDerived::Homing(v) => p.field("homing", v, f),
        }
    }
}

impl Visit for FirmDerived {
    fn visit(&self, p: &mut FieldPath, f: &mut dyn FnMut(&FieldPath, Value)) {
        match self {
            FirmDerived::Base(v) => p.field("base", v, f),
            FirmDerived::Factory(v) => p.field("factory", v, f),
            FirmDerived::Inn(v) => p.field("inn", v, f),
            FirmDerived::Market(v) => p.field("market", v, f),
            FirmDerived::Camp(v) => p.field("camp", v, f),
            FirmDerived::Mine(v) => p.field("mine", v, f),
            FirmDerived::Research(v) => p.field("research", v, f),
            FirmDerived::War(v) => p.field("war", v, f),
            FirmDerived::Harbor(v) => p.field("harbor", v, f),
            FirmDerived::Monster(v) => p.field("monster", v, f),
        }
    }
}
