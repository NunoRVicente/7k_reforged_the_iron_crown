//! Monster types: table `MONSTER`. Port of `OMONSRES.cpp` (`MonsterRes::load_monster_info`).
//!
//! Loading marks each monster's unit as `is_monster`, so it runs after [`UnitRes::init`], as in `Game::init`.

use crate::db_records::monster_rec as mr;
use crate::rec::{at, at_mut};
use crate::unit::UnitRes;
use crate::{LegacyData, Result};
use serde::Serialize;

pub const MONSTER_DB: &str = "MONSTER";
/// `MAX_MONSTER_LEVEL` (`OMONSRES.h`).
pub const MAX_MONSTER_LEVEL: i8 = 9;

/// `struct MonsterInfo`.
#[derive(Debug, Clone, Default, Serialize)]
pub struct MonsterInfo {
    pub monster_id: i16,
    pub name: String,
    pub unit_id: i16,
    pub level: i8,
    pub firm_build_code: String,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct MonsterRes {
    pub monster_info_array: Vec<MonsterInfo>,
}

impl MonsterRes {
    // port of OMONSRES.cpp: MonsterRes::init() and MonsterRes::load_monster_info()
    pub fn init(data: &LegacyData, unit_res: &mut UnitRes) -> Result<Self> {
        let db_monster = data.open_db(MONSTER_DB, mr::REC)?;
        let mut monster_info_array = Vec::with_capacity(db_monster.rec_count());
        for i in 0..db_monster.rec_count() {
            let monster_rec = db_monster.read(i + 1)?;
            let monster_info = MonsterInfo {
                monster_id: (i + 1) as i16,
                name: monster_rec.rtrim(mr::name, mr::NAME_LEN)?,
                unit_id: monster_rec.atoi(mr::unit_id, mr::UNIT_ID_LEN)? as i16,
                level: monster_rec.ch(mr::level)?.wrapping_sub(b'0') as i8,
                firm_build_code: monster_rec.rtrim(mr::firm_build_code, mr::FIRM_BUILD_CODE_LEN)?,
            };
            if monster_info.level < 1 || monster_info.level > MAX_MONSTER_LEVEL {
                return Err(db_monster.err(format!("record {}: level {}", i + 1, monster_info.level)));
            }
            at_mut(&mut unit_res.unit_info_array, monster_info.unit_id as i32, MONSTER_DB)?.is_monster = 1;
            monster_info_array.push(monster_info);
        }
        Ok(Self { monster_info_array })
    }

    /// `monster_res[monsterId]`.
    pub fn get(&self, monster_id: i32) -> Result<&MonsterInfo> {
        at(&self.monster_info_array, monster_id, MONSTER_DB)
    }
}
