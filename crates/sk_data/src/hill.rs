//! Hill blocks: `RESOURCE/HILL{n}.RES` (`n` = `config.terrain_set`). Port of `OHILLRES.cpp`
//! (`HillRes::load_hill_block_info`). Bitmaps stay as offsets in `I_HILL{n}.RES`.

use crate::db_records::hill_block_rec as hr;
use crate::rec::at;
use crate::{LegacyData, Result};
use serde::Serialize;

/// `struct HillBlockInfo`.
#[derive(Debug, Clone, Default, Serialize)]
pub struct HillBlockInfo {
    pub block_id: i16,
    pub pattern_id: i8,
    pub sub_pattern_id: i8,
    pub special_flag: i8,
    pub priority: i8,
    pub layer: i8,
    pub bitmap_type: u8,
    pub offset_x: i16,
    pub offset_y: i16,
    /// Bitmap offset in `I_HILL{n}.RES`.
    pub bitmap: u32,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct HillRes {
    pub hill_block_info_array: Vec<HillBlockInfo>,
    pub max_pattern_id: i8,
    /// By `pattern_id - 1`, the first block id of that pattern or of the next pattern present.
    pub first_block_index: Vec<i16>,
}

impl HillRes {
    // port of OHILLRES.cpp: HillRes::init() and HillRes::load_hill_block_info()
    pub fn init(data: &LegacyData, terrain_set: u8) -> Result<Self> {
        let db = data.open_res_db(&format!("HILL{terrain_set}.RES"), hr::REC)?;
        let mut res = Self::default();
        for i in 0..db.rec_count() {
            let r = db.read(i + 1)?;
            let mut h = HillBlockInfo {
                block_id: (i + 1) as i16,
                pattern_id: r.atoi(hr::pattern_id, hr::PATTERN_ID_LEN)? as i8,
                ..Default::default()
            };
            if h.pattern_id > res.max_pattern_id {
                res.max_pattern_id = h.pattern_id;
            }
            h.sub_pattern_id = r.atoi(hr::sub_pattern_id, hr::SUB_PATTERN_ID_LEN)? as i8;
            h.special_flag = r.ch(hr::special_flag)? as i8;
            if r.ch(hr::special_flag)? == b' ' {
                h.special_flag = 0;
            }
            h.layer = r.ch(hr::layer)?.wrapping_sub(b'0') as i8;
            h.priority = r.atoi(hr::priority, hr::PRIORITY_LEN)? as i8;
            h.bitmap_type = r.ch(hr::bitmap_type)?;
            h.offset_x = r.atoi(hr::offset_x, hr::OFFSET_LEN)? as i16;
            h.offset_y = r.atoi(hr::offset_y, hr::OFFSET_LEN)? as i16;
            h.bitmap = r.ptr(hr::bitmap_ptr)?;
            res.hill_block_info_array.push(h);
        }

        // ------- build first_block_index --------//
        res.first_block_index = vec![0; res.max_pattern_id.max(0) as usize];
        let mut pattern_marked = 0i8;
        for (i, h) in res.hill_block_info_array.iter().enumerate() {
            if h.pattern_id < pattern_marked {
                return Err(db.err(format!("record {}: pattern {} out of order", i + 1, h.pattern_id)));
            }
            while pattern_marked < h.pattern_id {
                res.first_block_index[pattern_marked as usize] = (i + 1) as i16;
                pattern_marked += 1;
            }
        }
        Ok(res)
    }

    /// `hill_res[hillBlockId]`.
    pub fn get(&self, hill_block_id: i32) -> Result<&HillBlockInfo> {
        at(&self.hill_block_info_array, hill_block_id, "HILL")
    }

    // port of OHILLRES.cpp: HillRes::first_block()
    pub fn first_block(&self, hill_pattern_id: i32) -> Result<i16> {
        if hill_pattern_id > self.max_pattern_id as i32 {
            return Ok((self.hill_block_info_array.len() + 1) as i16); // return last block+1
        }
        at(&self.first_block_index, hill_pattern_id, "HILL first_block_index").copied()
    }
}
