//! Unit types and their attacks: tables `UNIT` and `UNITATTK`. Port of `OUNITRES.cpp` (`UnitRes::load_info`,
//! `UnitRes::load_attack_info`).
//!
//! Per-nation counters (`nation_unit_count_array`, `nation_general_count_array`) and tech levels are game
//! state and live in the simulation; [`UnitInfo::all_know`] keeps the flag that sets the initial tech level.

use crate::db_records::{unit_attack_rec as ar, unit_rec as ur};
use crate::rec::{Table, at, is_blank};
use crate::{LegacyData, Result};
use serde::Serialize;

pub const UNIT_DB: &str = "UNIT";
pub const UNIT_ATTACK_DB: &str = "UNITATTK";

/// `UnitInfo::unit_class` values.
pub const UNIT_CLASS_HUMAN: u8 = b'H';
pub const UNIT_CLASS_CARAVAN: u8 = b'C';
pub const UNIT_CLASS_WEAPON: u8 = b'W';
pub const UNIT_CLASS_SHIP: u8 = b'S';
pub const UNIT_CLASS_MONSTER: u8 = b'M';
pub const UNIT_CLASS_GOD: u8 = b'G';

/// `UnitInfo::mobile_type` values.
pub const UNIT_LAND: u8 = b'L';
pub const UNIT_SEA: u8 = b'S';
pub const UNIT_AIR: u8 = b'A';

/// `MAX_UNIT_TYPE` (`OUNITRES.h`).
pub const MAX_UNIT_TYPE: usize = 44;

/// `struct UnitInfo`, without the per-nation arrays. Field types follow the C++ struct.
#[derive(Debug, Clone, Default, Serialize)]
pub struct UnitInfo {
    pub name: String,
    pub unit_id: i16,
    pub sprite_id: i16,
    pub dll_sprite_id: i16,
    pub race_id: i8,
    pub unit_class: u8,
    /// Set by `MonsterRes::load_monster_info`.
    pub is_monster: i8,
    pub mobile_type: u8,
    pub visual_range: i32,
    pub visual_extend: i32,
    pub shealth: i32,
    pub armor: i32,
    pub hit_points: i16,
    pub build_days: i8,
    pub build_cost: i16,
    pub year_cost: i16,
    pub weapon_power: i8,
    pub carry_unit_capacity: i8,
    pub carry_goods_capacity: i16,
    pub free_weapon_count: i8,
    pub vehicle_id: i8,
    pub vehicle_unit_id: i8,
    /// Spelled as in the C++.
    pub solider_id: i8,
    pub transform_unit_id: i8,
    pub transform_combat_level: i8,
    pub guard_combat_level: i8,
    pub first_attack: i16,
    pub attack_count: i8,
    pub die_effect_id: i16,
    /// Bitmap offsets in `I_UNITLI.RES`, `I_UNITGI.RES`, `I_UNITKI.RES` (general and king fall back to the
    /// soldier icon, as the C++ points them at it).
    pub soldier_icon: IconRef,
    pub general_icon: IconRef,
    pub king_icon: IconRef,
    /// Bitmap offsets in `I_UNITSI.RES`, `I_UNITTI.RES`, `I_UNITUI.RES`.
    pub soldier_small_icon: IconRef,
    pub general_small_icon: IconRef,
    pub king_small_icon: IconRef,
    /// `all_know == '1'`: every nation starts with tech level 1 for this unit.
    pub all_know: bool,
}

/// A bitmap offset and the `I_*.RES` file it is in.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
pub struct IconRef {
    pub file: &'static str,
    pub offset: u32,
}

/// `struct AttackInfo`.
#[derive(Debug, Clone, Default, Serialize)]
pub struct AttackInfo {
    pub combat_level: u8,
    pub attack_delay: u8,
    pub attack_range: u8,
    pub attack_damage: u8,
    pub pierce_damage: u8,
    pub bullet_out_frame: i16,
    pub bullet_speed: i8,
    pub bullet_radius: i8,
    pub bullet_sprite_id: i8,
    pub dll_bullet_sprite_id: i8,
    pub eqv_attack_next: i8,
    pub min_power: i16,
    pub consume_power: i16,
    pub fire_radius: i8,
    pub effect_id: i16,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct UnitRes {
    pub unit_info_array: Vec<UnitInfo>,
    pub attack_info_array: Vec<AttackInfo>,
}

impl UnitRes {
    // port of OUNITRES.cpp: UnitRes::init()
    pub fn init(data: &LegacyData) -> Result<Self> {
        let mut res = Self::default();
        res.load_info(&data.open_db(UNIT_DB, ur::REC)?)?;
        res.load_attack_info(&data.open_db(UNIT_ATTACK_DB, ar::REC)?)?;
        Ok(res)
    }

    // port of OUNITRES.cpp: UnitRes::load_info()
    fn load_info(&mut self, db_unit: &Table) -> Result<()> {
        for i in 0..db_unit.rec_count() {
            let unit_rec = db_unit.read(i + 1)?;
            let mut u = UnitInfo {
                name: unit_rec.rtrim(ur::name, ur::NAME_LEN)?,
                unit_id: (i + 1) as i16,
                sprite_id: unit_rec.atoi(ur::sprite_id, ur::SPRITE_ID_LEN)? as i16,
                dll_sprite_id: unit_rec.atoi(ur::dll_sprite_id, ur::SPRITE_ID_LEN)? as i16,
                race_id: unit_rec.atoi(ur::race_id, ur::RACE_ID_LEN)? as i8,
                unit_class: unit_rec.ch(ur::unit_class)?,
                mobile_type: unit_rec.ch(ur::mobile_type)?,
                visual_range: unit_rec.atoi(ur::visual_range, ur::UNIT_PARA_LEN)?,
                visual_extend: unit_rec.atoi(ur::visual_extend, ur::UNIT_PARA_LEN)?,
                shealth: unit_rec.atoi(ur::shealth, ur::UNIT_PARA_LEN)?,
                hit_points: unit_rec.atoi(ur::hit_points, ur::UNIT_PARA_LEN)? as i16,
                armor: unit_rec.atoi(ur::armor, ur::UNIT_PARA_LEN)?,
                build_days: unit_rec.atoi(ur::build_days, ur::BUILD_DAYS_LEN)? as i8,
                year_cost: unit_rec.atoi(ur::year_cost, ur::YEAR_COST_LEN)? as i16,
                ..Default::default()
            };
            u.build_cost = u.year_cost;
            if u.unit_class == UNIT_CLASS_WEAPON {
                u.weapon_power = unit_rec.ch(ur::weapon_power)?.wrapping_sub(b'0') as i8;
            }
            u.carry_unit_capacity = unit_rec.atoi(ur::carry_unit_capacity, ur::CARRY_CAPACITY_LEN)? as i8;
            u.carry_goods_capacity = unit_rec.atoi(ur::carry_goods_capacity, ur::CARRY_CAPACITY_LEN)? as i16;
            u.free_weapon_count = unit_rec.atoi(ur::free_weapon_count, ur::FREE_WEAPON_COUNT_LEN)? as i8;
            u.vehicle_id = unit_rec.atoi(ur::vehicle_id, ur::SPRITE_ID_LEN)? as i8;
            u.vehicle_unit_id = unit_rec.atoi(ur::vehicle_unit_id, ur::SPRITE_ID_LEN)? as i8;
            u.transform_unit_id = unit_rec.atoi(ur::transform_unit_id, ur::SPRITE_ID_LEN)? as i8;
            u.transform_combat_level = unit_rec.atoi(ur::transform_combat_level, ur::UNIT_PARA_LEN)? as i8;
            u.guard_combat_level = unit_rec.atoi(ur::guard_combat_level, ur::UNIT_PARA_LEN)? as i8;

            let icon = |file, ptr| -> Result<IconRef> {
                Ok(IconRef {
                    file,
                    offset: unit_rec.ptr(ptr)?,
                })
            };
            u.soldier_icon = icon("I_UNITLI.RES", ur::large_icon_ptr)?;
            u.general_icon = if !is_blank(unit_rec.ch(ur::general_icon_file_name)?) {
                icon("I_UNITGI.RES", ur::general_icon_ptr)?
            } else {
                u.soldier_icon
            };
            u.king_icon = if !is_blank(unit_rec.ch(ur::king_icon_file_name)?) {
                icon("I_UNITKI.RES", ur::king_icon_ptr)?
            } else {
                u.soldier_icon
            };
            u.soldier_small_icon = icon("I_UNITSI.RES", ur::small_icon_ptr)?;
            u.general_small_icon = if !is_blank(unit_rec.ch(ur::general_small_icon_file_name)?) {
                icon("I_UNITTI.RES", ur::general_small_icon_ptr)?
            } else {
                u.soldier_small_icon
            };
            u.king_small_icon = if !is_blank(unit_rec.ch(ur::king_small_icon_file_name)?) {
                icon("I_UNITUI.RES", ur::king_small_icon_ptr)?
            } else {
                u.soldier_small_icon
            };

            u.first_attack = unit_rec.atoi(ur::first_attack, ur::UNIT_PARA_LEN)? as i16;
            u.attack_count = unit_rec.atoi(ur::attack_count, ur::UNIT_PARA_LEN)? as i8;
            u.die_effect_id = unit_rec.atoi(ur::die_effect_id, ur::UNIT_PARA_LEN)? as i16;
            u.all_know = unit_rec.ch(ur::all_know)? == b'1';
            self.unit_info_array.push(u);
        }

        //--------- set vehicle info  --------//
        for i in 0..self.unit_info_array.len() {
            let (vehicle_unit_id, vehicle_id) = {
                let u = &self.unit_info_array[i];
                (u.vehicle_unit_id, u.vehicle_id)
            };
            if vehicle_unit_id != 0 {
                at(&self.unit_info_array, vehicle_unit_id as i32, db_unit.name())?;
                let v = &mut self.unit_info_array[vehicle_unit_id as usize - 1];
                v.vehicle_id = vehicle_id;
                v.solider_id = (i + 1) as i8;
            }
        }
        Ok(())
    }

    // port of OUNITRES.cpp: UnitRes::load_attack_info()
    fn load_attack_info(&mut self, db: &Table) -> Result<()> {
        for i in 0..db.rec_count() {
            let r = db.read(i + 1)?;
            let p = |f| -> Result<i32> { r.atoi(f, ar::UNIT_PARA_LEN) };
            self.attack_info_array.push(AttackInfo {
                combat_level: r.atoi(ar::combat_level, ar::COMBAT_LEVEL_LEN)? as u8,
                attack_delay: p(ar::attack_delay)? as u8,
                attack_range: p(ar::attack_range)? as u8,
                attack_damage: p(ar::attack_damage)? as u8,
                pierce_damage: p(ar::pierce_damage)? as u8,
                bullet_out_frame: p(ar::bullet_out_frame)? as i16,
                bullet_speed: p(ar::bullet_speed)? as i8,
                bullet_radius: p(ar::bullet_radius)? as i8,
                bullet_sprite_id: p(ar::bullet_sprite_id)? as i8,
                dll_bullet_sprite_id: p(ar::dll_bullet_sprite_id)? as i8,
                eqv_attack_next: p(ar::eqv_attack_next)? as i8,
                min_power: p(ar::min_power)? as i16,
                consume_power: p(ar::consume_power)? as i16,
                fire_radius: p(ar::fire_radius)? as i8,
                effect_id: p(ar::effect_id)? as i16,
            });
        }
        Ok(())
    }

    /// `unit_res[unitId]`.
    pub fn get(&self, unit_id: i32) -> Result<&UnitInfo> {
        at(&self.unit_info_array, unit_id, UNIT_DB)
    }

    /// `unit_res.get_attack_info(attackId)`.
    pub fn get_attack_info(&self, attack_id: i32) -> Result<&AttackInfo> {
        at(&self.attack_info_array, attack_id, UNIT_ATTACK_DB)
    }
}
