//! Town layouts, slots, buildings and names: tables `TOWNLAY`, `TOWNSLOT`, `TOWNBTYP`, `TOWNBULD`,
//! `TOWNNAME`. Port of `OTOWNRES.cpp` (`TownRes::init` and its loaders).
//!
//! Town-name usage (`town_name_used_array`) is game state and lives in the simulation. Building sizes come
//! from the bitmap headers in `I_TOWN.RES`; a layout's ground bitmap is kept by name, as it is looked up in
//! the terrain-set picture file `I_TPICT{n}.RES`.

use crate::db_records::{
    town_build_rec as bdr, town_build_type_rec as btr, town_layout_rec as lr, town_name_rec as nr, town_slot_rec as sr,
};
use crate::race::{MAX_RACE, RaceRes};
use crate::rec::{Table, at, bitmap_size};
use crate::{LegacyData, Result};
use serde::Serialize;
use sk_formats::resdb::ResDb;

pub const TOWN_LAYOUT_DB: &str = "TOWNLAY";
pub const TOWN_SLOT_DB: &str = "TOWNSLOT";
pub const TOWN_BUILD_TYPE_DB: &str = "TOWNBTYP";
pub const TOWN_BUILD_DB: &str = "TOWNBULD";
pub const TOWN_NAME_DB: &str = "TOWNNAME";

/// `MAX_TOWN_LAYOUT_SLOT` (`OTOWNRES.h`).
pub const MAX_TOWN_LAYOUT_SLOT: usize = 25;

/// Town object types (`OTOWNRES.h`).
pub const TOWN_OBJECT_HOUSE: i8 = 1;
pub const TOWN_OBJECT_PLANT: i8 = 2;
pub const TOWN_OBJECT_FARM: i8 = 3;
pub const TOWN_OBJECT_FLAG: i8 = 4;

/// `struct TownLayout`.
#[derive(Debug, Clone, Default, Serialize)]
pub struct TownLayout {
    pub build_count: i8,
    pub first_slot_recno: i16,
    pub slot_count: i8,
    /// `ground_bitmap_ptr`: the picture's name in `I_TPICT{n}.RES`.
    pub ground_name: String,
}

/// `struct TownSlot`.
#[derive(Debug, Clone, Default, Serialize)]
pub struct TownSlot {
    pub base_x: i16,
    pub base_y: i16,
    pub build_type: i8,
    pub build_code: i8,
}

/// `struct TownBuildType`.
#[derive(Debug, Clone, Default, Serialize)]
pub struct TownBuildType {
    pub first_build_recno: i16,
    pub build_count: i32,
}

/// `struct TownBuild`.
#[derive(Debug, Clone, Default, Serialize)]
pub struct TownBuild {
    pub build_type: i8,
    pub race_id: i8,
    pub build_code: i8,
    /// Bitmap offset in `I_TOWN.RES`.
    pub bitmap: u32,
    pub bitmap_width: i16,
    pub bitmap_height: i16,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct TownRes {
    pub town_layout_array: Vec<TownLayout>,
    pub town_slot_array: Vec<TownSlot>,
    pub town_build_type_array: Vec<TownBuildType>,
    pub town_build_array: Vec<TownBuild>,
    /// `town_name_array`, `@` race headers included.
    pub town_name_array: Vec<String>,
}

impl TownRes {
    // port of OTOWNRES.cpp: TownRes::init()
    pub fn init(data: &LegacyData, race_res: &mut RaceRes) -> Result<Self> {
        let res_bitmap = data.resource_db("I_TOWN.RES")?;
        let mut res = Self::default();
        // load_town_slot() must be called first before load_town_layout(), as load_town_layout() accesses
        // town_slot_array
        res.load_town_slot(&data.open_db(TOWN_SLOT_DB, sr::REC)?)?;
        res.load_town_layout(&data.open_db(TOWN_LAYOUT_DB, lr::REC)?)?;
        res.load_town_build_type(&data.open_db(TOWN_BUILD_TYPE_DB, btr::REC)?)?;
        res.load_town_build(&data.open_db(TOWN_BUILD_DB, bdr::REC)?, &res_bitmap)?;
        res.load_town_name(&data.open_db(TOWN_NAME_DB, nr::REC)?, race_res)?;
        Ok(res)
    }

    // port of OTOWNRES.cpp: TownRes::load_town_layout()
    fn load_town_layout(&mut self, db: &Table) -> Result<()> {
        for i in 0..db.rec_count() {
            let r = db.read(i + 1)?;
            let mut layout = TownLayout {
                first_slot_recno: r.atoi(lr::first_slot, lr::FIRST_SLOT_LEN)? as i16,
                slot_count: r.atoi(lr::slot_count, lr::SLOT_COUNT_LEN)? as i8,
                ground_name: r.nullify(lr::ground_name, lr::GROUND_NAME_LEN)?,
                ..Default::default()
            };
            if layout.slot_count as usize > MAX_TOWN_LAYOUT_SLOT {
                return Err(db.err("Error: MAX_TOWN_LAYOUT_SLOT limit exceeded."));
            }
            for j in 0..layout.slot_count as i32 {
                let slot = at(&self.town_slot_array, layout.first_slot_recno as i32 + j, TOWN_SLOT_DB)?;
                if slot.build_type == TOWN_OBJECT_HOUSE {
                    layout.build_count += 1;
                }
            }
            self.town_layout_array.push(layout);
        }
        Ok(())
    }

    // port of OTOWNRES.cpp: TownRes::load_town_slot()
    fn load_town_slot(&mut self, db: &Table) -> Result<()> {
        for i in 0..db.rec_count() {
            let r = db.read(i + 1)?;
            let slot = TownSlot {
                base_x: r.atoi(sr::base_x, sr::POS_LEN)? as i16,
                base_y: r.atoi(sr::base_y, sr::POS_LEN)? as i16,
                build_type: r.atoi(sr::type_id, sr::TYPE_ID_LEN)? as i8,
                build_code: r.atoi(sr::build_code, sr::BUILD_CODE_LEN)? as i8,
            };
            if slot.build_type == TOWN_OBJECT_FARM && !(1..=9).contains(&slot.build_code) {
                return Err(db.err(format!("record {}: farm build_code {}", i + 1, slot.build_code)));
            }
            self.town_slot_array.push(slot);
        }
        Ok(())
    }

    // port of OTOWNRES.cpp: TownRes::load_town_build_type()
    fn load_town_build_type(&mut self, db: &Table) -> Result<()> {
        for i in 0..db.rec_count() {
            let r = db.read(i + 1)?;
            self.town_build_type_array.push(TownBuildType {
                first_build_recno: r.atoi(btr::first_build, btr::FIRST_BUILD_LEN)? as i16,
                build_count: r.atoi(btr::build_count, btr::BUILD_COUNT_LEN)?,
            });
        }
        Ok(())
    }

    // port of OTOWNRES.cpp: TownRes::load_town_build()
    fn load_town_build(&mut self, db: &Table, res_bitmap: &ResDb) -> Result<()> {
        if db.rec_count() > 255 {
            // BYTE is used in TownZone::slot_array[]
            return Err(db.err(format!("{} records, at most 255", db.rec_count())));
        }
        for i in 0..db.rec_count() {
            let r = db.read(i + 1)?;
            let bitmap = r.ptr(bdr::bitmap_ptr)?;
            let (bitmap_width, bitmap_height) = bitmap_size(res_bitmap, bitmap, "I_TOWN.RES")?;
            self.town_build_array.push(TownBuild {
                build_type: r.atoi(bdr::type_id, bdr::TYPE_ID_LEN)? as i8,
                build_code: r.atoi(bdr::build_code, bdr::BUILD_CODE_LEN)? as i8,
                race_id: r.atoi(bdr::race_id, bdr::RACE_ID_LEN)? as i8,
                bitmap,
                bitmap_width,
                bitmap_height,
            });
        }
        Ok(())
    }

    // port of OTOWNRES.cpp: TownRes::load_town_name()
    fn load_town_name(&mut self, db: &Table, race_res: &mut RaceRes) -> Result<()> {
        let town_name_count = db.rec_count();
        let mut race_id = 0;
        let mut i = 1;
        while i <= town_name_count {
            let name = db.read(i)?.rtrim(nr::name, nr::NAME_LEN)?;
            if let Some(code) = name.strip_prefix('@') {
                // next race
                let j = (1..=MAX_RACE)
                    .find(|&j| race_res.get(j as i32).is_ok_and(|r| r.code == code))
                    .ok_or_else(|| db.err(format!("record {i}: unknown race in {name:?}")))?;
                if race_id != 0 {
                    let race = race_res.get_mut(race_id)?;
                    race.town_name_count = i as i16 - race.first_town_name_recno;
                }
                race_id = j as i32;
                race_res.get_mut(race_id)?.first_town_name_recno = (i + 1) as i16;
            }
            self.town_name_array.push(name);
            i += 1;
        }
        let race = race_res.get_mut(race_id)?;
        race.town_name_count = i as i16 - race.first_town_name_recno;
        Ok(())
    }

    /// `town_res.get_layout(recNo)`.
    pub fn get_layout(&self, rec_no: i32) -> Result<&TownLayout> {
        at(&self.town_layout_array, rec_no, TOWN_LAYOUT_DB)
    }

    /// `town_res.get_slot(recNo)`.
    pub fn get_slot(&self, rec_no: i32) -> Result<&TownSlot> {
        at(&self.town_slot_array, rec_no, TOWN_SLOT_DB)
    }

    /// `town_res.get_build_type(recNo)`.
    pub fn get_build_type(&self, rec_no: i32) -> Result<&TownBuildType> {
        at(&self.town_build_type_array, rec_no, TOWN_BUILD_TYPE_DB)
    }

    /// `town_res.get_build(recNo)`.
    pub fn get_build(&self, rec_no: i32) -> Result<&TownBuild> {
        at(&self.town_build_array, rec_no, TOWN_BUILD_DB)
    }

    /// `town_res.get_name(recNo)`.
    pub fn get_name(&self, rec_no: i32) -> Result<&str> {
        at(&self.town_name_array, rec_no, TOWN_NAME_DB).map(String::as_str)
    }
}
