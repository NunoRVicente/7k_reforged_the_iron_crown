//! Races and their name lists: tables `RACE` and `RACENAME`. Port of `ORACERES.cpp` (`RaceRes::load_race_info`,
//! `RaceRes::load_name`). `TownRes::load_town_name` fills the town-name fields.
//!
//! Name usage counts (`name_used_array`, `town_name_used_count`) are game state and live in the simulation.

use crate::db_records::{race_name_rec as nr, race_rec as rr};
use crate::rec::{Table, at_mut, dos_to_unicode};
use crate::unit::{MAX_UNIT_TYPE, UnitRes};
use crate::{LegacyData, Result};
use serde::Serialize;

pub const RACE_DB: &str = "RACE";
pub const RACE_NAME_DB: &str = "RACENAME";

/// `MAX_RACE` (`GAMEDEF.h`).
pub const MAX_RACE: usize = 10;
/// `MAX_SINGLE_RACE_NAME` (`RaceRes::load_name`).
const MAX_SINGLE_RACE_NAME: i16 = 255;

/// `struct RaceInfo`, without `town_name_used_count`.
#[derive(Debug, Clone, Default, Serialize)]
pub struct RaceInfo {
    pub race_id: i8,
    pub code: String,
    pub name: String,
    pub adjective: String,
    /// Bitmap offset in `I_RACE.RES`.
    pub icon_bitmap: u32,
    pub first_first_name_id: i16,
    pub first_last_name_id: i16,
    pub first_name_count: i16,
    pub last_name_count: i16,
    pub first_town_name_recno: i16,
    pub town_name_count: i16,
    pub basic_unit_id: i16,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct RaceRes {
    pub race_info_array: Vec<RaceInfo>,
    /// `name_array`: the `RACENAME` records, `@` group headers included, decoded from the DOS code page.
    pub name_array: Vec<String>,
}

impl RaceRes {
    // port of ORACERES.cpp: RaceRes::init()
    pub fn init(data: &LegacyData, unit_res: &UnitRes) -> Result<Self> {
        let mut res = Self::default();
        res.load_race_info(&data.open_db(RACE_DB, rr::REC)?, unit_res)?;
        res.load_name(&data.open_db(RACE_NAME_DB, nr::REC)?)?;
        Ok(res)
    }

    // port of ORACERES.cpp: RaceRes::load_race_info()
    fn load_race_info(&mut self, db_race: &Table, unit_res: &UnitRes) -> Result<()> {
        for i in 0..db_race.rec_count() {
            let race_rec = db_race.read(i + 1)?;
            let mut race_info = RaceInfo {
                race_id: (i + 1) as i8,
                code: race_rec.rtrim(rr::code, rr::CODE_LEN)?,
                name: race_rec.rtrim(rr::name, rr::NAME_LEN)?,
                adjective: race_rec.rtrim(rr::adjective, rr::ADJECTIVE_LEN)?,
                icon_bitmap: race_rec.ptr(rr::icon_bitmap_ptr)?,
                ..Default::default()
            };
            //--- set the basic unit of this race: the first unit of the race ---//
            for unit_id in 1..=MAX_UNIT_TYPE {
                if unit_res.get(unit_id as i32)?.race_id as usize == i + 1 {
                    race_info.basic_unit_id = unit_id as i16;
                    break;
                }
            }
            self.race_info_array.push(race_info);
        }
        Ok(())
    }

    // port of ORACERES.cpp: RaceRes::load_name()
    fn load_name(&mut self, db_race_name: &Table) -> Result<()> {
        let name_count = db_race_name.rec_count();
        let mut race_id = 0;
        let mut is_first_name = false;
        let mut i = 1;
        while i <= name_count {
            let name = dos_to_unicode(&db_race_name.read(i)?.rtrim(nr::name, nr::NAME_LEN)?);
            if name.starts_with('@') {
                if race_id != 0 {
                    self.close_name_group(db_race_name, race_id, is_first_name, i)?;
                }
                // "@1NORMAN": the race code starts after the group digit.
                let code = name.get(2..).unwrap_or("");
                race_id = (1..=MAX_RACE.min(self.race_info_array.len()))
                    .find(|&j| self.race_info_array[j - 1].code == code)
                    .ok_or_else(|| db_race_name.err(format!("record {i}: unknown race in {name:?}")))?;
                is_first_name = name.as_bytes().get(1) == Some(&b'1');
                let race = &mut self.race_info_array[race_id - 1];
                if is_first_name {
                    race.first_first_name_id = (i + 1) as i16;
                } else {
                    race.first_last_name_id = (i + 1) as i16;
                }
            }
            self.name_array.push(name);
            i += 1;
        }
        if race_id != 0 {
            self.close_name_group(db_race_name, race_id, is_first_name, i)?;
        }
        Ok(())
    }

    /// The name-count part of `RaceRes::load_name`, run when a group ends at record `i`.
    fn close_name_group(&mut self, db: &Table, race_id: usize, is_first_name: bool, i: usize) -> Result<()> {
        let race = &mut self.race_info_array[race_id - 1];
        if is_first_name {
            race.first_name_count = i as i16 - race.first_first_name_id;
        } else {
            race.last_name_count = i as i16 - race.first_last_name_id;
        }
        if race.first_name_count > MAX_SINGLE_RACE_NAME || race.last_name_count > MAX_SINGLE_RACE_NAME {
            return Err(db.err(format!("race {}: more than {MAX_SINGLE_RACE_NAME} names", race.code)));
        }
        Ok(())
    }

    /// `race_res[raceId]`.
    pub fn get(&self, race_id: i32) -> Result<&RaceInfo> {
        crate::rec::at(&self.race_info_array, race_id, RACE_DB)
    }

    pub(crate) fn get_mut(&mut self, race_id: i32) -> Result<&mut RaceInfo> {
        at_mut(&mut self.race_info_array, race_id, RACE_DB)
    }

    /// `race_res.get_name(nameId)`: a `RACENAME` record, 1-based.
    pub fn get_name(&self, name_id: i32) -> Result<&str> {
        crate::rec::at(&self.name_array, name_id, RACE_NAME_DB).map(String::as_str)
    }
}
