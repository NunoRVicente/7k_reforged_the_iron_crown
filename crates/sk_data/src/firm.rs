//! Firm types, building styles and bitmaps: tables `FIRM`, `FBUILD`, `FFRAME`, `FBITMAP`. Port of
//! `OFIRMRES.cpp` (`FirmRes::init`, `load_firm_bitmap`, `load_firm_build`, `load_firm_info`).
//!
//! Per-nation counters and tech levels are game state and live in the simulation; [`FirmInfo::all_know`]
//! keeps the flag that sets the initial tech level. Bitmap sizes come from the bitmap headers in `I_FIRM.RES`.

use crate::db_records::{firm_bitmap_rec as br, firm_build_rec as fb, firm_frame_rec as fr, firm_rec as rec};
use crate::rec::{Table, at, at_mut, bitmap_size};
use crate::{LegacyData, Result};
use serde::Serialize;
use sk_formats::resdb::ResDb;

pub const FIRM_DB: &str = "FIRM";
pub const FIRM_BUILD_DB: &str = "FBUILD";
pub const FIRM_FRAME_DB: &str = "FFRAME";
pub const FIRM_BITMAP_DB: &str = "FBITMAP";

/// `FirmBuild::BUILD_CODE_LEN`.
const BUILD_CODE_LEN: usize = 8;

/// `MAX_FIRM_FRAME` (`OFIRMRES.h`).
pub const MAX_FIRM_FRAME: usize = 11;

/// Firm ids (`OFIRMID.h`).
pub mod firm_id {
    pub const FIRM_BASE: i32 = 1;
    pub const FIRM_FACTORY: i32 = 2;
    pub const FIRM_INN: i32 = 3;
    pub const FIRM_MARKET: i32 = 4;
    pub const FIRM_CAMP: i32 = 5;
    pub const FIRM_MINE: i32 = 6;
    pub const FIRM_RESEARCH: i32 = 7;
    pub const FIRM_WAR_FACTORY: i32 = 8;
    pub const FIRM_HARBOR: i32 = 9;
    pub const FIRM_MONSTER: i32 = 10;
}

/// Skill ids (`OSKILL.h`).
pub mod skill {
    pub const SKILL_CONSTRUCTION: i8 = 1;
    pub const SKILL_LEADING: i8 = 2;
    pub const SKILL_MINING: i8 = 3;
    pub const SKILL_MFT: i8 = 4;
    pub const SKILL_RESEARCH: i8 = 5;
}

/// `struct FirmInfo`, without the per-nation arrays and `total_firm_count`.
#[derive(Debug, Clone, Default, Serialize)]
pub struct FirmInfo {
    pub firm_id: i8,
    pub name: String,
    pub short_name: String,
    pub overseer_title: String,
    pub worker_title: String,
    pub tera_type: i8,
    pub buildable: i8,
    pub live_in_town: i8,
    pub max_hit_points: i16,
    pub need_overseer: i8,
    pub need_worker: i8,
    pub setup_cost: i16,
    pub year_cost: i16,
    pub first_build_id: i16,
    pub build_count: i16,
    pub loc_width: i16,
    pub loc_height: i16,
    pub firm_skill_id: i8,
    pub firm_race_id: i8,
    pub is_linkable_to_town: i8,
    /// `all_know == '1'`: every nation starts with tech level 1 for this firm.
    pub all_know: bool,
}

/// `struct FirmBuild`: one building style of a firm.
#[derive(Debug, Clone, Default, Serialize)]
pub struct FirmBuild {
    pub build_code: String,
    pub race_id: i8,
    pub animate_full_size: i8,
    pub loc_width: i8,
    pub loc_height: i8,
    pub min_offset_x: i8,
    pub min_offset_y: i8,
    pub max_bitmap_width: i16,
    pub max_bitmap_height: i16,
    pub frame_count: i16,
    pub first_bitmap_array: [i16; MAX_FIRM_FRAME],
    pub bitmap_count_array: [i16; MAX_FIRM_FRAME],
    pub frame_delay_array: [i16; MAX_FIRM_FRAME],
    pub under_construction_bitmap_recno: i16,
    pub under_construction_bitmap_count: i16,
    pub idle_bitmap_recno: i16,
    pub ground_bitmap_recno: i16,
}

/// `struct FirmBitmap` (and `FirmDieBitmap`, whose size stays 0 until it is drawn).
#[derive(Debug, Clone, Default, Serialize)]
pub struct FirmBitmap {
    /// Bitmap offset in `I_FIRM.RES` (`I_FIRMDI.RES` for firm ruins).
    pub bitmap: u32,
    pub width: i16,
    pub height: i16,
    pub loc_width: i8,
    pub loc_height: i8,
    pub offset_x: i8,
    pub offset_y: i8,
    pub display_layer: i8,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct FirmRes {
    pub firm_info_array: Vec<FirmInfo>,
    pub firm_build_array: Vec<FirmBuild>,
    pub firm_bitmap_array: Vec<FirmBitmap>,
}

impl FirmRes {
    // port of OFIRMRES.cpp: FirmRes::init()
    pub fn init(data: &LegacyData) -> Result<Self> {
        let res_bitmap = data.resource_db("I_FIRM.RES")?;
        let mut res = Self {
            firm_bitmap_array: load_firm_bitmap(&data.open_db(FIRM_BITMAP_DB, br::REC)?, Some(&res_bitmap))?,
            ..Default::default()
        };
        res.firm_build_array = load_firm_build(
            &data.open_db(FIRM_BUILD_DB, fb::REC)?,
            &data.open_db(FIRM_FRAME_DB, fr::REC)?,
            &res.firm_bitmap_array,
            false,
        )?;
        res.load_firm_info(&data.open_db(FIRM_DB, rec::REC)?)?;

        use firm_id::*;
        use skill::*;
        for (firm, skill) in [
            (FIRM_BASE, SKILL_LEADING),
            (FIRM_CAMP, SKILL_LEADING),
            (FIRM_MINE, SKILL_MINING),
            (FIRM_FACTORY, SKILL_MFT),
            (FIRM_RESEARCH, SKILL_RESEARCH),
            (FIRM_WAR_FACTORY, SKILL_MFT),
        ] {
            at_mut(&mut res.firm_info_array, firm, FIRM_DB)?.firm_skill_id = skill;
        }
        Ok(res)
    }

    // port of OFIRMRES.cpp: FirmRes::load_firm_info()
    fn load_firm_info(&mut self, db_firm: &Table) -> Result<()> {
        for i in 0..db_firm.rec_count() {
            let firm_rec = db_firm.read(i + 1)?;
            let mut f = FirmInfo {
                name: firm_rec.rtrim(rec::name, rec::NAME_LEN)?,
                short_name: firm_rec.rtrim(rec::short_name, rec::SHORT_NAME_LEN)?,
                overseer_title: firm_rec.rtrim(rec::overseer_title, rec::TITLE_LEN)?,
                worker_title: firm_rec.rtrim(rec::worker_title, rec::TITLE_LEN)?,
                firm_id: (i + 1) as i8,
                tera_type: firm_rec.ch(rec::tera_type)?.wrapping_sub(b'0') as i8,
                live_in_town: (firm_rec.ch(rec::live_in_town)? == b'1') as i8,
                max_hit_points: firm_rec.atoi(rec::hit_points, rec::HIT_POINTS_LEN)? as i16,
                first_build_id: firm_rec.atoi(rec::first_build, rec::FIRST_BUILD_LEN)? as i16,
                build_count: firm_rec.atoi(rec::build_count, rec::BUILD_COUNT_LEN)? as i16,
                ..Default::default()
            };
            let set = |t: &str| t.bytes().next().is_some_and(|c| c != b' ') as i8;
            f.need_overseer = set(&f.overseer_title);
            f.need_worker = set(&f.worker_title);
            f.is_linkable_to_town = (firm_rec.ch(rec::is_linkable_to_town)? == b'1') as i8;
            f.setup_cost = firm_rec.atoi(rec::setup_cost, rec::COST_LEN)? as i16;
            f.year_cost = firm_rec.atoi(rec::year_cost, rec::COST_LEN)? as i16;
            f.buildable = (f.setup_cost > 0) as i8;
            f.all_know = firm_rec.ch(rec::all_know)? == b'1';

            //------- set loc_width & loc_height in FirmInfo --------//
            let firm_build = at(&self.firm_build_array, f.first_build_id as i32, FIRM_BUILD_DB)?;
            f.loc_width = firm_build.loc_width as i16;
            f.loc_height = firm_build.loc_height as i16;
            // if only one building style for this firm, take the race id. of the building as the race of the firm
            if f.build_count == 1 {
                f.firm_race_id = firm_build.race_id;
            }
            self.firm_info_array.push(f);
        }
        Ok(())
    }

    /// `firm_res[firmId]`.
    pub fn get(&self, firm_id: i32) -> Result<&FirmInfo> {
        at(&self.firm_info_array, firm_id, FIRM_DB)
    }

    /// `firm_res.get_build(buildId)`.
    pub fn get_build(&self, build_id: i32) -> Result<&FirmBuild> {
        at(&self.firm_build_array, build_id, FIRM_BUILD_DB)
    }

    /// `firm_res.get_bitmap(bitmapId)`.
    pub fn get_bitmap(&self, bitmap_id: i32) -> Result<&FirmBitmap> {
        at(&self.firm_bitmap_array, bitmap_id, FIRM_BITMAP_DB)
    }

    // port of OFIRMRES.cpp: FirmInfo::get_build_id()
    pub fn get_build_id(&self, firm_id: i32, build_code: &str) -> Result<i16> {
        let f = self.get(firm_id)?;
        if f.build_count == 1 {
            return Ok(f.first_build_id);
        }
        for firm_build_id in (f.first_build_id..).take(f.build_count.max(0) as usize) {
            if self.get_build(firm_build_id as i32)?.build_code == build_code {
                return Ok(firm_build_id);
            }
        }
        Ok(0)
    }
}

/// `FirmRes::load_firm_bitmap()` and, without `res_bitmap`, `FirmDieRes::load_bitmap_info()`, which leaves
/// the size at 0.
// port of OFIRMRES.cpp: FirmRes::load_firm_bitmap()
pub(crate) fn load_firm_bitmap(db: &Table, res_bitmap: Option<&ResDb>) -> Result<Vec<FirmBitmap>> {
    let mut out = Vec::with_capacity(db.rec_count());
    for i in 0..db.rec_count() {
        let r = db.read(i + 1)?;
        let bitmap = r.ptr(br::bitmap_ptr)?;
        let (width, height) = match res_bitmap {
            Some(res) => bitmap_size(res, bitmap, db.name())?,
            None => (0, 0),
        };
        out.push(FirmBitmap {
            bitmap,
            width,
            height,
            offset_x: r.atoi(br::offset_x, br::OFFSET_LEN)? as i8,
            offset_y: r.atoi(br::offset_y, br::OFFSET_LEN)? as i8,
            loc_width: r.atoi(br::loc_width, br::LOC_LEN)? as i8,
            loc_height: r.atoi(br::loc_height, br::LOC_LEN)? as i8,
            display_layer: r.ch(br::layer)?.wrapping_sub(b'0') as i8,
        });
    }
    Ok(out)
}

/// `FirmRes::load_firm_build()` and, with `for_firm_die`, `FirmDieRes::load_build_info()`. The ruins
/// version does not read `under_construction_bitmap_count` and leaves it 0 when it defaults the recno.
// port of OFIRMRES.cpp: FirmRes::load_firm_build()
pub(crate) fn load_firm_build(
    db_build: &Table,
    db_frame: &Table,
    bitmaps: &[FirmBitmap],
    for_firm_die: bool,
) -> Result<Vec<FirmBuild>> {
    let mut builds = Vec::with_capacity(db_build.rec_count());
    let mut first_frame_array = Vec::with_capacity(db_build.rec_count());
    for i in 0..db_build.rec_count() {
        let r = db_build.read(i + 1)?;
        let mut b = FirmBuild {
            build_code: r.rtrim(fb::race_code, BUILD_CODE_LEN)?,
            animate_full_size: (r.ch(fb::animate_full_size)? == b'1') as i8,
            race_id: r.atoi(fb::race_id, fb::RACE_ID_LEN)? as i8,
            frame_count: r.atoi(fb::frame_count, fb::FRAME_COUNT_LEN)? as i16,
            under_construction_bitmap_recno: r.atoi(fb::under_construction_bitmap_recno, fb::BITMAP_RECNO_LEN)? as i16,
            ..Default::default()
        };
        if !for_firm_die {
            b.under_construction_bitmap_count =
                r.atoi(fb::under_construction_bitmap_count, fb::FRAME_COUNT_LEN)? as i16;
        }
        b.idle_bitmap_recno = r.atoi(fb::idle_bitmap_recno, fb::BITMAP_RECNO_LEN)? as i16;
        b.ground_bitmap_recno = r.atoi(fb::ground_bitmap_recno, fb::BITMAP_RECNO_LEN)? as i16;
        if !(1..=MAX_FIRM_FRAME as i16).contains(&b.frame_count) {
            return Err(db_build.err(format!("record {}: frame_count {}", i + 1, b.frame_count)));
        }
        first_frame_array.push(r.atoi(fb::first_frame, fb::FIRST_FRAME_LEN)? as i16);
        builds.push(b);
    }

    //------ load the frames and find the bounding box of each building ------//
    for (b, &first_frame) in builds.iter_mut().zip(&first_frame_array) {
        let mut min_offset_x: i32 = 0xFFFF;
        let mut min_offset_y: i32 = 0xFFFF;
        let mut max_x2: i32 = 0;
        let mut max_y2: i32 = 0;
        for (j, frame_recno) in (0..b.frame_count as usize).zip(first_frame as i32..) {
            let fr_rec = db_frame.read(usize::try_from(frame_recno).unwrap_or(0))?;
            b.first_bitmap_array[j] = fr_rec.atoi(fr::first_bitmap, fr::FIRST_BITMAP_LEN)? as i16;
            b.bitmap_count_array[j] = fr_rec.atoi(fr::bitmap_count, fr::BITMAP_COUNT_LEN)? as i16;
            b.frame_delay_array[j] = fr_rec.atoi(fr::delay, fr::DELAY_LEN)? as i16;
            for k in 0..b.bitmap_count_array[j] as i32 {
                let bm = at(bitmaps, b.first_bitmap_array[j] as i32 + k, db_frame.name())?;
                min_offset_x = min_offset_x.min(bm.offset_x as i32);
                min_offset_y = min_offset_y.min(bm.offset_y as i32);
                max_x2 = max_x2.max(bm.offset_x as i32 + bm.width as i32);
                max_y2 = max_y2.max(bm.offset_y as i32 + bm.height as i32);
            }
        }
        //------- set FirmBuild Info -------//
        let bitmap_recno = b.first_bitmap_array[0];
        let first_bitmap = at(bitmaps, bitmap_recno as i32, db_build.name())?;
        b.loc_width = first_bitmap.loc_width;
        b.loc_height = first_bitmap.loc_height;
        b.min_offset_x = min_offset_x as i8;
        b.min_offset_y = min_offset_y as i8;
        b.max_bitmap_width = (max_x2 - min_offset_x) as i16;
        b.max_bitmap_height = (max_y2 - min_offset_y) as i16;
        if b.under_construction_bitmap_recno == 0 {
            b.under_construction_bitmap_recno = bitmap_recno;
            if !for_firm_die {
                b.under_construction_bitmap_count = 1;
            }
        }
        if b.idle_bitmap_recno == 0 {
            b.idle_bitmap_recno = bitmap_recno;
        }
    }
    Ok(builds)
}
