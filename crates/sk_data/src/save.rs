//! The game data a saved game's layout depends on ([`SaveSchema`]), and loading saved games with it.

use crate::db_records::{race_rec, sprite_rec};
use crate::god::GodRes;
use crate::monster::MonsterRes;
use crate::race::RACE_DB;
use crate::unit::UnitRes;
use crate::{LegacyData, Result, fmt_err, read};
use sk_formats::gamefile::{BulletClass, SaveGame, SaveSchema, UnitClass, read_save};
use std::path::Path;

/// Unit ids with their own class in `UnitArray::unit_class_size()` (`OUNITRES.h` enum).
const UNIT_CARAVAN: usize = 8;
const UNIT_EXPLOSIVE_CART: usize = 13;
const UNIT_VESSEL: usize = 14;
const UNIT_GALLEON: usize = 17;

impl LegacyData {
    /// The schema for [`read_save`], from the unit, monster, god, race and sprite tables as the game loads them.
    pub fn save_schema(&self) -> Result<SaveSchema> {
        let mut unit_res = UnitRes::init(self)?;
        MonsterRes::init(self, &mut unit_res)?;
        let god_res = GodRes::init(self)?;
        let race_count = self.open_db(RACE_DB, race_rec::REC)?.rec_count();
        let unit_info_count = unit_res.unit_info_array.len();

        // port of OUNITA.cpp: UnitArray::unit_class_size()
        let unit_classes = unit_res
            .unit_info_array
            .iter()
            .map(|u| match u.unit_id as usize {
                UNIT_CARAVAN => UnitClass::Caravan,
                UNIT_VESSEL..=UNIT_GALLEON => UnitClass::Marine,
                UNIT_EXPLOSIVE_CART => UnitClass::ExpCart,
                _ if u.is_monster != 0 => UnitClass::Monster,
                _ if u.solider_id != 0 => UnitClass::Vehicle,
                // GodRes::is_god_unit()
                _ if god_res.god_info_array.iter().any(|g| g.unit_id as i16 == u.unit_id) => UnitClass::God,
                _ => UnitClass::Plain,
            })
            .collect();

        // port of OBULLETA.cpp: BulletArray::bullet_class_size()
        let sprites = self.open_db("SPRITE", sprite_rec::REC)?;
        let bullet_classes = (1..=sprites.rec_count())
            .map(|i| {
                Ok(match sprites.read(i)?.ch(sprite_rec::sprite_sub_type)? {
                    b'P' => BulletClass::Projectile,
                    b'H' => BulletClass::Homing,
                    _ => BulletClass::Plain,
                })
            })
            .collect::<Result<_>>()?;

        Ok(SaveSchema {
            race_count,
            unit_info_count,
            unit_classes,
            bullet_classes,
        })
    }

    /// Read a saved game or scenario file.
    pub fn load_save(&self, path: &Path) -> Result<SaveGame> {
        read_save(&read(path)?, &self.save_schema()?).map_err(fmt_err(path.display().to_string()))
    }
}
