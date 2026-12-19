//! Technologies: tables `TECHCLAS` and `TECH`. Port of `OTECHRES.cpp` (`TechRes::load_tech_class`,
//! `TechRes::load_tech_info`).
//!
//! Per-nation research state (tech levels, progress, research firms) is game state and lives in the
//! simulation. Icons are indices into `I_TECH.RES`, as `ResourceIdx::get_index` returns them (0 = not found).

use crate::db_records::{tech_class_rec as cr, tech_rec as tr};
use crate::rec::{Table, at, at_mut};
use crate::{LegacyData, Result};
use serde::Serialize;
use sk_formats::resx::ResxArchive;

pub const TECH_DB: &str = "TECH";
pub const TECH_CLASS_DB: &str = "TECHCLAS";

/// `struct TechInfo`, without the per-nation arrays.
#[derive(Debug, Clone, Default, Serialize)]
pub struct TechInfo {
    pub tech_id: i16,
    pub class_id: i16,
    pub max_tech_level: i16,
    pub complex_level: i16,
    pub unit_id: i16,
    pub firm_id: i16,
    pub parent_unit_id: i16,
    pub parent_firm_id: i16,
    pub parent_level: i8,
    pub icon_index: i16,
}

/// `struct TechClass`, without `nation_research_firm_recno_array`.
#[derive(Debug, Clone, Default, Serialize)]
pub struct TechClass {
    pub class_id: i16,
    pub first_tech_id: i16,
    pub tech_count: i16,
    pub icon_index: i16,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct TechRes {
    pub tech_class_array: Vec<TechClass>,
    pub tech_info_array: Vec<TechInfo>,
    pub total_tech_level: i32,
}

/// `ResourceIdx::get_index`: the 1-based position of a name, 0 if absent.
fn get_index(res: &ResxArchive, name: &str) -> i16 {
    res.names().iter().position(|n| n == name).map_or(0, |i| (i + 1) as i16)
}

impl TechRes {
    // port of OTECHRES.cpp: TechRes::init()
    pub fn init(data: &LegacyData) -> Result<Self> {
        let res_bitmap = data.resource_idx("I_TECH.RES")?;
        let mut res = Self::default();
        res.load_tech_class(&data.open_db(TECH_CLASS_DB, cr::REC)?, &res_bitmap)?;
        res.load_tech_info(&data.open_db(TECH_DB, tr::REC)?, &res_bitmap)?;
        Ok(res)
    }

    // port of OTECHRES.cpp: TechRes::load_tech_class()
    fn load_tech_class(&mut self, db: &Table, res_bitmap: &ResxArchive) -> Result<()> {
        for i in 0..db.rec_count() {
            let r = db.read(i + 1)?;
            let icon_name = r.nullify(cr::icon_name, cr::ICON_NAME_LEN)?;
            let icon_index = get_index(res_bitmap, &icon_name);
            if icon_index == 0 {
                return Err(db.err(format!("record {}: icon {icon_name:?} not in I_TECH.RES", i + 1)));
            }
            self.tech_class_array.push(TechClass {
                class_id: (i + 1) as i16,
                icon_index,
                ..Default::default()
            });
        }
        Ok(())
    }

    // port of OTECHRES.cpp: TechRes::load_tech_info()
    fn load_tech_info(&mut self, db: &Table, res_bitmap: &ResxArchive) -> Result<()> {
        let mut tech_class_id = 0;
        self.total_tech_level = 0;
        for i in 0..db.rec_count() {
            let r = db.read(i + 1)?;
            let id = |f| -> Result<i16> { Ok(r.atoi(f, tr::ID_LEN)? as i16) };
            let t = TechInfo {
                tech_id: (i + 1) as i16,
                class_id: id(tr::class_id)?,
                max_tech_level: r.atoi(tr::max_tech_level, tr::MAX_TECH_LEVEL_LEN)? as i16,
                complex_level: r.atoi(tr::complex_level, tr::COMPLEX_LEVEL_LEN)? as i16,
                unit_id: id(tr::unit_id)?,
                firm_id: id(tr::firm_id)?,
                parent_unit_id: id(tr::parent_unit_id)?,
                parent_firm_id: id(tr::parent_firm_id)?,
                parent_level: r.ch(tr::parent_level)?.wrapping_sub(b'0') as i8,
                icon_index: get_index(res_bitmap, &r.nullify(tr::icon_name, tr::ICON_NAME_LEN)?),
            };
            if (t.parent_unit_id != 0 || t.parent_firm_id != 0) && !(1..=9).contains(&t.parent_level) {
                return Err(db.err(format!("record {}: parent_level {}", i + 1, t.parent_level)));
            }
            let tech_class = at_mut(&mut self.tech_class_array, t.class_id as i32, TECH_CLASS_DB)?;
            if tech_class_id != t.class_id {
                tech_class_id = t.class_id;
                tech_class.first_tech_id = (i + 1) as i16;
                tech_class.tech_count = 1;
            } else {
                tech_class.tech_count += 1;
            }
            self.total_tech_level += t.max_tech_level as i32;
            self.tech_info_array.push(t);
        }
        Ok(())
    }

    /// `tech_res[techId]`.
    pub fn get(&self, tech_id: i32) -> Result<&TechInfo> {
        at(&self.tech_info_array, tech_id, TECH_DB)
    }

    /// `tech_res.tech_class(techClassId)`.
    pub fn tech_class(&self, class_id: i32) -> Result<&TechClass> {
        at(&self.tech_class_array, class_id, TECH_CLASS_DB)
    }
}
