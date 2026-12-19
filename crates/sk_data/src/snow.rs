//! Snow ground patterns: table `SNOWG`. Port of `OSNOWRES.cpp` (`SnowRes::load_info`). Bitmap sizes come
//! from the bitmap headers in `I_SNOW.RES`.

use crate::db_records::snow_rec as sr;
use crate::rec::{at, bitmap_size, is_blank};
use crate::{LegacyData, Result};
use serde::Serialize;

pub const SNOW_DB: &str = "SNOWG";

/// `struct SnowInfo`. Links are 1-based `snow_map_id`s.
#[derive(Debug, Clone, Default, Serialize)]
pub struct SnowInfo {
    pub snow_map_id: i32,
    /// Bitmap offset in `I_SNOW.RES`.
    pub bitmap: u32,
    pub bitmap_width: i16,
    pub bitmap_height: i16,
    pub next_file: Vec<i32>,
    pub prev_file: Vec<i32>,
    pub offset_x: i16,
    pub offset_y: i16,
}

impl SnowInfo {
    // port of OSNOWRES.h: SnowInfo::is_root()
    pub fn is_root(&self) -> bool {
        self.prev_file.is_empty()
    }
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct SnowRes {
    pub snow_info_array: Vec<SnowInfo>,
    /// `root_info_array`: the `snow_map_id` of each root.
    pub root_info_array: Vec<i32>,
}

impl SnowRes {
    // port of OSNOWRES.cpp: SnowRes::init() and SnowRes::load_info()
    pub fn init(data: &LegacyData) -> Result<Self> {
        let res_bitmap = data.resource_db("I_SNOW.RES")?;
        let db = data.open_db(SNOW_DB, sr::REC)?;
        let count = db.rec_count() as i32;
        let mut res = Self::default();
        for i in 0..db.rec_count() {
            let r = db.read(i + 1)?;
            let bitmap = r.ptr(sr::bitmap_ptr)?;
            let (bitmap_width, bitmap_height) = bitmap_size(&res_bitmap, bitmap, "I_SNOW.RES")?;
            let mut s = SnowInfo {
                snow_map_id: (i + 1) as i32,
                bitmap,
                bitmap_width,
                bitmap_height,
                ..Default::default()
            };
            s.offset_x = if !is_blank(r.ch(sr::offset_x)?) {
                r.atoi(sr::offset_x, sr::OFFSET_LEN)? as i16
            } else {
                -(bitmap_width / 2)
            };
            s.offset_y = if !is_blank(r.ch(sr::offset_y)?) {
                r.atoi(sr::offset_y, sr::OFFSET_LEN)? as i16
            } else {
                -(bitmap_height / 2)
            };
            let link = |file, ptr| -> Result<Option<i32>> {
                if is_blank(r.ch(file)?) {
                    return Ok(None);
                }
                let id = r.atoi(ptr, sr::RECNO_LEN)?;
                if !(1..=count).contains(&id) {
                    return Err(db.err(format!("record {}: link to snow map {id}", i + 1)));
                }
                Ok(Some(id))
            };
            for (file, ptr) in [
                (sr::next_file1, sr::next_ptr1),
                (sr::next_file2, sr::next_ptr2),
                (sr::next_file3, sr::next_ptr3),
                (sr::next_file4, sr::next_ptr4),
            ] {
                s.next_file.extend(link(file, ptr)?);
            }
            for (file, ptr) in [(sr::prev_file1, sr::prev_ptr1), (sr::prev_file2, sr::prev_ptr2)] {
                s.prev_file.extend(link(file, ptr)?);
            }
            res.snow_info_array.push(s);
        }
        res.root_info_array = res
            .snow_info_array
            .iter()
            .filter(|s| s.is_root())
            .map(|s| s.snow_map_id)
            .collect();
        Ok(res)
    }

    /// `snow_res[snowMapId]`.
    pub fn get(&self, snow_map_id: i32) -> Result<&SnowInfo> {
        at(&self.snow_info_array, snow_map_id, SNOW_DB)
    }
}
