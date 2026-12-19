//! Firm ruins: tables `FDBUILD`, `FDFRAME`, `FDBITMAP`. Port of `OFIRMDIE.cpp` (`FirmDieRes::init`,
//! `load_bitmap_info`, `load_build_info`). The records have the same layout as the firm tables.
//!
//! The game reads ruin bitmaps lazily (`I_FIRMDI.RES` is not cached), so their size stays 0 here as in the
//! C++, and the bounding boxes in [`FirmBuild`] come from the offsets alone.

use crate::db_records::{firm_bitmap_rec as br, firm_build_rec as fb, firm_frame_rec as fr};
use crate::firm::{FirmBitmap, FirmBuild, load_firm_bitmap, load_firm_build};
use crate::rec::at;
use crate::{LegacyData, Result};
use serde::Serialize;

pub const FIRM_DIE_BUILD_DB: &str = "FDBUILD";
pub const FIRM_DIE_FRAME_DB: &str = "FDFRAME";
pub const FIRM_DIE_BITMAP_DB: &str = "FDBITMAP";

#[derive(Debug, Clone, Default, Serialize)]
pub struct FirmDieRes {
    pub firm_build_array: Vec<FirmBuild>,
    /// `FirmDieBitmap`: [`FirmBitmap::bitmap`] is `bitmap_offset` in `I_FIRMDI.RES`.
    pub firm_bitmap_array: Vec<FirmBitmap>,
}

impl FirmDieRes {
    // port of OFIRMDIE.cpp: FirmDieRes::init()
    pub fn init(data: &LegacyData) -> Result<Self> {
        let firm_bitmap_array = load_firm_bitmap(&data.open_db(FIRM_DIE_BITMAP_DB, br::REC)?, None)?;
        let firm_build_array = load_firm_build(
            &data.open_db(FIRM_DIE_BUILD_DB, fb::REC)?,
            &data.open_db(FIRM_DIE_FRAME_DB, fr::REC)?,
            &firm_bitmap_array,
            true,
        )?;
        Ok(Self {
            firm_build_array,
            firm_bitmap_array,
        })
    }

    /// `firm_die_res.get_build(buildId)`.
    pub fn get_build(&self, build_id: i32) -> Result<&FirmBuild> {
        at(&self.firm_build_array, build_id, FIRM_DIE_BUILD_DB)
    }

    /// `firm_die_res.get_bitmap(bitmapId)`.
    pub fn get_bitmap(&self, bitmap_id: i32) -> Result<&FirmBitmap> {
        at(&self.firm_bitmap_array, bitmap_id, FIRM_DIE_BITMAP_DB)
    }
}
