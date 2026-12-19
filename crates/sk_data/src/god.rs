//! Greater beings: table `GOD`. Port of `OGODRES.cpp` (`GodRes::load_god_info`).
//!
//! `nation_know_array` is game state and lives in the simulation.

use crate::db_records::god_rec as gr;
use crate::rec::at;
use crate::{LegacyData, Result};
use serde::Serialize;

pub const GOD_DB: &str = "GOD";

/// `struct GodInfo`, without `nation_know_array`.
#[derive(Debug, Clone, Default, Serialize)]
pub struct GodInfo {
    pub god_id: i8,
    pub race_id: i8,
    pub unit_id: i8,
    pub exist_pray_points: i16,
    pub power_pray_points: i16,
    pub can_cast_power: i8,
    pub cast_power_range: i8,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct GodRes {
    pub god_info_array: Vec<GodInfo>,
}

impl GodRes {
    // port of OGODRES.cpp: GodRes::init() and GodRes::load_god_info()
    pub fn init(data: &LegacyData) -> Result<Self> {
        let db_god = data.open_db(GOD_DB, gr::REC)?;
        let mut god_info_array = Vec::with_capacity(db_god.rec_count());
        for i in 0..db_god.rec_count() {
            let god_rec = db_god.read(i + 1)?;
            god_info_array.push(GodInfo {
                god_id: (i + 1) as i8,
                race_id: god_rec.atoi(gr::race_id, gr::RACE_ID_LEN)? as i8,
                unit_id: god_rec.atoi(gr::unit_id, gr::UNIT_ID_LEN)? as i8,
                exist_pray_points: god_rec.atoi(gr::exist_pray_points, gr::PRAY_POINTS_LEN)? as i16,
                power_pray_points: god_rec.atoi(gr::power_pray_points, gr::PRAY_POINTS_LEN)? as i16,
                can_cast_power: (god_rec.ch(gr::can_cast_power)? == b'1') as i8,
                cast_power_range: god_rec.atoi(gr::cast_power_range, gr::CAST_POWER_RANGE_LEN)? as i8,
            });
        }
        Ok(Self { god_info_array })
    }

    /// `god_res[godId]`.
    pub fn get(&self, god_id: i32) -> Result<&GodInfo> {
        at(&self.god_info_array, god_id, GOD_DB)
    }
}
