//! The game data a saved game's layout depends on ([`SaveSchema`]), and loading saved games with it.

use crate::{DataError, LegacyData, Result, fmt_err, read};
use sk_formats::gamefile::{BulletClass, SaveGame, SaveSchema, UnitClass, read_save};
use std::path::Path;

/// Unit ids with their own class in `UnitArray::unit_class_size()` (`OUNITRES.h` enum).
const UNIT_CARAVAN: usize = 8;
const UNIT_EXPLOSIVE_CART: usize = 13;
const UNIT_VESSEL: usize = 14;
const UNIT_GALLEON: usize = 17;

impl LegacyData {
    /// The schema for [`read_save`], from the `RACE`, `UNIT`, `MONSTER`, `GOD` and `SPRITE` tables.
    pub fn save_schema(&self) -> Result<SaveSchema> {
        let race_count = self.table("RACE")?.len();
        let unit = self.table("UNIT")?;
        let unit_info_count = unit.len();
        let e = |source| DataError::Format {
            context: "save schema".into(),
            source,
        };

        // UnitRes::load_info(): solider_id is set on the unit that a vehicle unit's VEHUNIT_ID names.
        let mut has_solider = vec![false; unit_info_count];
        for rec in unit.records() {
            let vehicle_unit_id = rec.int("VEHUNIT_ID").map_err(e)?;
            if vehicle_unit_id > 0
                && let Some(s) = has_solider.get_mut(vehicle_unit_id as usize - 1)
            {
                *s = true;
            }
        }
        // MonsterRes::load_monster_info(): unit_res[monsterInfo->unit_id]->is_monster = 1.
        let mut is_monster = vec![false; unit_info_count];
        for rec in self.table("MONSTER")?.records() {
            if let Some(m) = usize::try_from(rec.int("UNITID").map_err(e)? - 1)
                .ok()
                .and_then(|i| is_monster.get_mut(i))
            {
                *m = true;
            }
        }
        // GodRes::is_god_unit().
        let god_units = self
            .table("GOD")?
            .records()
            .map(|r| r.int("UNIT_ID").map(|v| v as usize))
            .collect::<std::result::Result<Vec<_>, _>>()
            .map_err(e)?;

        // port of OUNITA.cpp: UnitArray::unit_class_size()
        let unit_classes = (1..=unit_info_count)
            .map(|unit_id| match unit_id {
                UNIT_CARAVAN => UnitClass::Caravan,
                UNIT_VESSEL..=UNIT_GALLEON => UnitClass::Marine,
                UNIT_EXPLOSIVE_CART => UnitClass::ExpCart,
                _ if is_monster[unit_id - 1] => UnitClass::Monster,
                _ if has_solider[unit_id - 1] => UnitClass::Vehicle,
                _ if god_units.contains(&unit_id) => UnitClass::God,
                _ => UnitClass::Plain,
            })
            .collect();

        // port of OBULLETA.cpp: BulletArray::bullet_class_size()
        let bullet_classes = self
            .table("SPRITE")?
            .records()
            .map(|r| {
                Ok(match r.char("SUB_TYPE")? {
                    b'P' => BulletClass::Projectile,
                    b'H' => BulletClass::Homing,
                    _ => BulletClass::Plain,
                })
            })
            .collect::<sk_formats::Result<_>>()
            .map_err(e)?;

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
