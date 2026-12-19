//! Rocks: `RESOURCE/ROCK{n}.RES`, `ROCKBMP{n}.RES`, `ROCKBLK{n}.RES`, `ROCKANI{n}.RES` (`n` =
//! `config.terrain_set`). Port of `OROCKRES.cpp` (`RockRes::init`, `load_info`, `load_bitmap_info`,
//! `load_block_info`, `load_anim_info`). Bitmaps stay as offsets in `I_ROCK{n}.RES`.
//!
//! The `#ifdef DEBUG` consistency checks of the C++ are not ported.

use crate::db_records::{rock_anim_rec as anr, rock_bitmap_rec as bmr, rock_block_rec as blr, rock_rec as rr};
use crate::rec::{Table, at, is_blank};
use crate::terrain::terrain_code;
use crate::{LegacyData, Result};
use serde::Serialize;

/// `MAX_ROCK_WIDTH`, `MAX_ROCK_HEIGHT` (`OROCKRES.h`).
pub const MAX_ROCK_WIDTH: usize = 4;
pub const MAX_ROCK_HEIGHT: usize = 4;

/// `struct RockInfo`.
#[derive(Debug, Clone, Default, Serialize)]
pub struct RockInfo {
    pub rock_name: String,
    pub rock_type: u8,
    pub loc_width: i8,
    pub loc_height: i8,
    pub terrain_1: i8,
    pub terrain_2: i8,
    pub first_anim_recno: i16,
    pub max_frame: i8,
    pub first_block_recno: i16,
    pub block_offset: [[i16; MAX_ROCK_WIDTH]; MAX_ROCK_HEIGHT],
}

/// `struct RockBlockInfo`.
#[derive(Debug, Clone, Default, Serialize)]
pub struct RockBlockInfo {
    pub loc_x: i8,
    pub loc_y: i8,
    pub rock_recno: i16,
    pub first_bitmap: i16,
}

/// `struct RockBitmapInfo`.
#[derive(Debug, Clone, Default, Serialize)]
pub struct RockBitmapInfo {
    pub loc_x: i8,
    pub loc_y: i8,
    pub frame: i8,
    /// Bitmap offset in `I_ROCK{n}.RES`.
    pub bitmap: u32,
}

/// `struct RockAnimInfo`.
#[derive(Debug, Clone, Default, Serialize)]
pub struct RockAnimInfo {
    pub frame: i8,
    pub delay: i8,
    pub next_frame: i8,
    pub alt_next: i8,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct RockRes {
    pub rock_info_array: Vec<RockInfo>,
    pub rock_bitmap_array: Vec<RockBitmapInfo>,
    pub rock_block_array: Vec<RockBlockInfo>,
    pub rock_anim_array: Vec<RockAnimInfo>,
}

impl RockRes {
    // port of OROCKRES.cpp: RockRes::init()
    pub fn init(data: &LegacyData, terrain_set: u8) -> Result<Self> {
        let mut res = Self::default();
        res.load_info(&data.open_res_db(&format!("ROCK{terrain_set}.RES"), rr::REC)?)?;
        res.load_bitmap_info(&data.open_res_db(&format!("ROCKBMP{terrain_set}.RES"), bmr::REC)?)?;
        res.load_block_info(&data.open_res_db(&format!("ROCKBLK{terrain_set}.RES"), blr::REC)?)?;
        res.load_anim_info(&data.open_res_db(&format!("ROCKANI{terrain_set}.RES"), anr::REC)?)?;
        Ok(res)
    }

    // port of OROCKRES.cpp: RockRes::load_info()
    fn load_info(&mut self, db: &Table) -> Result<()> {
        for i in 0..db.rec_count() {
            let r = db.read(i + 1)?;
            let terrain = |c: u8| if is_blank(c) { 0 } else { terrain_code(c) };
            let mut rock = RockInfo {
                rock_name: r.rtrim(rr::rock_id, rr::ROCKID_LEN)?,
                rock_type: r.ch(rr::rock_type)?,
                loc_width: r.atoi(rr::loc_width, rr::LOC_LEN)? as i8,
                loc_height: r.atoi(rr::loc_height, rr::LOC_LEN)? as i8,
                terrain_1: terrain(r.ch(rr::terrain_1)?),
                terrain_2: terrain(r.ch(rr::terrain_2)?),
                first_anim_recno: r.atoi(rr::first_anim_recno, rr::RECNO_LEN)? as i16,
                ..Default::default()
            };
            rock.max_frame = if rock.first_anim_recno != 0 {
                r.atoi(rr::max_frame, rr::MAX_FRAME_LEN)? as i8
            } else {
                1 // unanimated, rock anim recno must be -1
            };
            rock.first_block_recno = 0;
            self.rock_info_array.push(rock);
        }
        Ok(())
    }

    // port of OROCKRES.cpp: RockRes::load_bitmap_info()
    fn load_bitmap_info(&mut self, db: &Table) -> Result<()> {
        for i in 0..db.rec_count() {
            let r = db.read(i + 1)?;
            self.rock_bitmap_array.push(RockBitmapInfo {
                loc_x: r.atoi(bmr::loc_x, bmr::LOC_LEN)? as i8,
                loc_y: r.atoi(bmr::loc_y, bmr::LOC_LEN)? as i8,
                frame: r.atoi(bmr::frame, bmr::FRAME_NO_LEN)? as i8,
                bitmap: r.ptr(bmr::bitmap_ptr)?,
            });
        }
        Ok(())
    }

    // port of OROCKRES.cpp: RockRes::load_block_info()
    fn load_block_info(&mut self, db: &Table) -> Result<()> {
        for i in 0..db.rec_count() {
            let r = db.read(i + 1)?;
            let block = RockBlockInfo {
                loc_x: r.atoi(blr::loc_x, blr::LOC_LEN)? as i8,
                loc_y: r.atoi(blr::loc_y, blr::LOC_LEN)? as i8,
                rock_recno: r.atoi(blr::rock_recno, blr::RECNO_LEN)? as i16,
                first_bitmap: r.atoi(blr::first_bitmap, blr::RECNO_LEN)? as i16,
            };
            let rock_count = self.rock_info_array.len();
            let rock = usize::try_from(block.rock_recno - 1)
                .ok()
                .and_then(|k| self.rock_info_array.get_mut(k))
                .ok_or_else(|| {
                    db.err(format!(
                        "record {}: rock_recno {} of {rock_count}",
                        i + 1,
                        block.rock_recno
                    ))
                })?;
            if !r.field(blr::rock_id)?.starts_with(rock.rock_name.as_bytes()) {
                return Err(db.err(format!("record {}: rock id is not {}", i + 1, rock.rock_name)));
            }
            if rock.first_block_recno == 0 {
                rock.first_block_recno = (i + 1) as i16;
            }
            if (0..MAX_ROCK_WIDTH as i8).contains(&block.loc_x) && (0..MAX_ROCK_HEIGHT as i8).contains(&block.loc_y) {
                rock.block_offset[block.loc_y as usize][block.loc_x as usize] = (i + 1) as i16;
            }
            self.rock_block_array.push(block);
        }
        Ok(())
    }

    // port of OROCKRES.cpp: RockRes::load_anim_info()
    fn load_anim_info(&mut self, db: &Table) -> Result<()> {
        for i in 0..db.rec_count() {
            let r = db.read(i + 1)?;
            let mut a = RockAnimInfo {
                frame: r.atoi(anr::frame, anr::FRAME_NO_LEN)? as i8,
                delay: r.atoi(anr::delay, anr::DELAY_LEN)? as i8,
                next_frame: r.atoi(anr::next_frame, anr::FRAME_NO_LEN)? as i8,
                alt_next: r.atoi(anr::alt_next, anr::FRAME_NO_LEN)? as i8,
            };
            if a.alt_next == 0 {
                a.alt_next = a.next_frame;
            }
            self.rock_anim_array.push(a);
        }
        Ok(())
    }

    /// `rock_res.get_rock_info(rockRecno)`.
    pub fn get_rock_info(&self, rock_recno: i32) -> Result<&RockInfo> {
        at(&self.rock_info_array, rock_recno, "ROCK")
    }

    /// `rock_res.get_block_info(rockBlockRecno)`.
    pub fn get_block_info(&self, rock_block_recno: i32) -> Result<&RockBlockInfo> {
        at(&self.rock_block_array, rock_block_recno, "ROCKBLK")
    }

    /// `rock_res.get_bitmap_info(rockBitmapRecno)`.
    pub fn get_bitmap_info(&self, rock_bitmap_recno: i32) -> Result<&RockBitmapInfo> {
        at(&self.rock_bitmap_array, rock_bitmap_recno, "ROCKBMP")
    }

    /// `rock_res.get_anim_info(rockAnimRecno)`.
    pub fn get_anim_info(&self, rock_anim_recno: i32) -> Result<&RockAnimInfo> {
        at(&self.rock_anim_array, rock_anim_recno, "ROCKANI")
    }
}
