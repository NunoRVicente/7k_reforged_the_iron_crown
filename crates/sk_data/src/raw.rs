//! Raw materials: table `RAW`. Port of `ORAWRES.cpp` (`RawRes::load_all_info`).
//!
//! The supply-firm lists (`raw_supply_firm_array`, `product_supply_firm_array`) are rebuilt every day from
//! the firms, so they are game state and live in the simulation.

use crate::db_records::raw_rec as rr;
use crate::rec::at;
use crate::{LegacyData, Result};
use serde::Serialize;

pub const RAW_DB: &str = "RAW";
/// `MAX_RAW` (`ORAWRES.h`).
pub const MAX_RAW: usize = 3;

/// `class RawInfo`, without the supply-firm arrays.
#[derive(Debug, Clone, Default, Serialize)]
pub struct RawInfo {
    pub raw_id: i8,
    pub name: String,
    pub tera_type: i8,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct RawRes {
    pub raw_info_array: Vec<RawInfo>,
}

impl RawRes {
    // port of ORAWRES.cpp: RawRes::init() and RawRes::load_all_info()
    pub fn init(data: &LegacyData) -> Result<Self> {
        let db_raw = data.open_db(RAW_DB, rr::REC)?;
        let mut raw_info_array = Vec::with_capacity(db_raw.rec_count());
        for i in 0..db_raw.rec_count() {
            let raw_rec = db_raw.read(i + 1)?;
            raw_info_array.push(RawInfo {
                name: raw_rec.rtrim(rr::name, rr::NAME_LEN)?,
                raw_id: (i + 1) as i8,
                tera_type: raw_rec.atoi(rr::tera_type, rr::TERA_TYPE_LEN)? as i8,
            });
        }
        Ok(Self { raw_info_array })
    }

    /// `raw_res[rawId]`.
    pub fn get(&self, raw_id: i32) -> Result<&RawInfo> {
        at(&self.raw_info_array, raw_id, RAW_DB)
    }
}
