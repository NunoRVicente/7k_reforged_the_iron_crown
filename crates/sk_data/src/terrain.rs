//! Terrain tiles, substitution patterns and animations: `RESOURCE/TERRAIN{n}.RES`, `TERSUB.RES`,
//! `TERANM{n}.RES` (`n` = `config.terrain_set`). Port of `OTERRAIN.cpp` (`TerrainRes::init`, `load_info`,
//! `load_sub_info`, `load_anim_info`, and the `terrain_code`, `terrain_mask` and `scan` helpers they use).
//!
//! Bitmaps stay as offsets in `I_TERN{n}.RES` and `I_TERA{n}.RES`. The small-map tiles (`TERA_S`…) are
//! looked up by the client.

use crate::db_records::{terrain_anim_rec as ar, terrain_rec as tr, terrain_sub_rec as sr};
use crate::rec::{Table, at};
use crate::{LegacyData, Result};
use serde::Serialize;

/// `TOTAL_TERRAIN_TYPE` (`OTERRAIN.h`).
pub const TOTAL_TERRAIN_TYPE: usize = 4;

/// `TerrainTypeCode` (`OTERRAIN.h`).
pub const TERRAIN_OCEAN: i8 = 1;
pub const TERRAIN_DARK_GRASS: i8 = 2;
pub const TERRAIN_LIGHT_GRASS: i8 = 3;
pub const TERRAIN_DARK_DIRT: i8 = 4;

/// `SubTerrainMask` (`OTERRAIN.h`).
pub const BOTTOM_MASK: i8 = 1;
pub const MIDDLE_MASK: i8 = 2;
pub const TOP_MASK: i8 = 4;
pub const NOT_TOP_MASK: i8 = BOTTOM_MASK | MIDDLE_MASK;
pub const NOT_BOTTOM_MASK: i8 = MIDDLE_MASK | TOP_MASK;
pub const ALL_MASK: i8 = BOTTOM_MASK | MIDDLE_MASK | TOP_MASK;

/// `TerrainInfo::flags`.
pub const TERRAIN_FLAG_SNOW: u8 = 1;

/// `MAX_TERRAIN_ANIM_FRAME` (`OTERRAIN.cpp`).
const MAX_TERRAIN_ANIM_FRAME: usize = 16;

/// `terrain_type_min_height_array` (`OTERRAIN.cpp`): minimum height of `-`, `0` and `+` of each type.
pub const TERRAIN_TYPE_MIN_HEIGHT_ARRAY: [[i32; 3]; TOTAL_TERRAIN_TYPE] =
    [[0, 20, 40], [60, 80, 110], [130, 150, 180], [200, 215, 240]];

/// `struct TerrainInfo`.
#[derive(Debug, Clone, Default, Serialize)]
pub struct TerrainInfo {
    pub nw_type: i8,
    pub nw_subtype: i8,
    pub ne_type: i8,
    pub ne_subtype: i8,
    pub sw_type: i8,
    pub sw_subtype: i8,
    pub se_type: i8,
    pub se_subtype: i8,
    pub average_type: i8,
    pub extra_flag: i8,
    pub special_flag: i8,
    pub secondary_type: i8,
    pub pattern_id: i8,
    /// On the first tile of a group, how many alternatives follow it; on the others, minus their distance to
    /// the first tile (`firstId - 1 - i`), as the C++ stores it.
    pub alternative_count_with_extra: i8,
    pub alternative_count_without_extra: i8,
    pub flags: u8,
    /// Bitmap offset in `I_TERN{n}.RES`.
    pub bitmap: u32,
    pub anim_frames: i32,
    /// `anim_bitmap_ptr`: bitmap offsets in `I_TERA{n}.RES`, `None` for a frame number the data skips.
    pub anim_bitmaps: Vec<Option<u32>>,
}

impl TerrainInfo {
    // port of OTERRAIN.h: TerrainInfo::can_snow()
    pub fn can_snow(&self) -> bool {
        self.flags & TERRAIN_FLAG_SNOW != 0
    }
}

/// `struct TerrainSubInfo`: one step of a terrain substitution.
#[derive(Debug, Clone, Default, Serialize)]
pub struct TerrainSubInfo {
    pub sub_no: i16,
    pub step_id: i16,
    pub old_pattern_id: i8,
    pub new_pattern_id: i8,
    pub sec_adj: i8,
    pub post_move: i8,
    /// `next_step`: 0-based index in [`TerrainRes::ter_sub_array`].
    pub next_step: Option<usize>,
}

/// `struct TerrainType`.
#[derive(Debug, Clone, Default, Serialize)]
pub struct TerrainType {
    pub first_terrain_id: i16,
    pub last_terrain_id: i16,
    pub min_height: i16,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct TerrainRes {
    pub terrain_info_array: Vec<TerrainInfo>,
    pub terrain_type_array: [TerrainType; TOTAL_TERRAIN_TYPE],
    pub nw_type_min: [i16; TOTAL_TERRAIN_TYPE],
    pub nw_type_max: [i16; TOTAL_TERRAIN_TYPE],
    pub ter_sub_array: Vec<TerrainSubInfo>,
    /// `ter_sub_index`: by `sub_no - 1`, the 0-based index of step 1 in [`Self::ter_sub_array`].
    pub ter_sub_index: Vec<Option<usize>>,
}

// port of OTERRAIN.cpp: TerrainRes::terrain_code()
pub fn terrain_code(tc_code: u8) -> i8 {
    match tc_code {
        b'S' => TERRAIN_OCEAN,
        b'G' => TERRAIN_DARK_GRASS,
        b'F' => TERRAIN_LIGHT_GRASS,
        b'D' => TERRAIN_DARK_DIRT,
        // err_here() in debug builds
        _ => TERRAIN_OCEAN,
    }
}

// port of OTERRAIN.cpp: TerrainRes::terrain_mask()
pub fn terrain_mask(subtc: u8) -> i8 {
    match subtc {
        b'0' => MIDDLE_MASK,
        b'+' => TOP_MASK,
        b'-' => BOTTOM_MASK,
        b'A' => NOT_BOTTOM_MASK,
        b'B' => NOT_TOP_MASK,
        b'*' => ALL_MASK,
        // err_here() in debug builds
        _ => MIDDLE_MASK,
    }
}

impl TerrainRes {
    // port of OTERRAIN.cpp: TerrainRes::init()
    pub fn init(data: &LegacyData, terrain_set: u8) -> Result<Self> {
        let mut res = Self::default();
        let file_name_array = res.load_info(&data.open_res_db(&format!("TERRAIN{terrain_set}.RES"), tr::REC)?)?;
        res.load_sub_info(&data.open_res_db("TERSUB.RES", sr::REC)?)?;
        res.load_anim_info(
            &data.open_res_db(&format!("TERANM{terrain_set}.RES"), ar::REC)?,
            &file_name_array,
        )?;

        for i in 1..=TOTAL_TERRAIN_TYPE as i32 {
            // scan for terrain of all four types. 1-take the first instance of the terrain bitmap that matches
            // the given terrain types
            let terrain_id = res.scan(
                i,
                ALL_MASK,
                i,
                ALL_MASK,
                i,
                ALL_MASK,
                i,
                ALL_MASK,
                true,
                false,
                0,
                &mut |_| 0,
            );
            let t = &mut res.terrain_type_array[i as usize - 1];
            if terrain_id != 0 {
                t.first_terrain_id = terrain_id as i16;
                t.last_terrain_id = (terrain_id
                    + res.terrain_info_array[terrain_id as usize - 1].alternative_count_with_extra as i32)
                    as i16;
            } else {
                t.first_terrain_id = 0;
                t.last_terrain_id = 0;
            }
            t.min_height = TERRAIN_TYPE_MIN_HEIGHT_ARRAY[i as usize - 1][0] as i16;
        }
        Ok(res)
    }

    /// Returns `file_name_array`, which `load_anim_info` matches animations against.
    // port of OTERRAIN.cpp: TerrainRes::load_info()
    fn load_info(&mut self, db: &Table) -> Result<Vec<[u8; tr::FILE_NAME_LEN]>> {
        let terrain_count = db.rec_count();
        let mut file_name_array = Vec::with_capacity(terrain_count);
        self.nw_type_min = [0; TOTAL_TERRAIN_TYPE];
        self.nw_type_max = [0; TOTAL_TERRAIN_TYPE];

        let (mut first_nw, mut first_ne, mut first_sw, mut first_se) = (0i8, 0i8, 0i8, 0i8);
        let (mut first_nw_sub, mut first_ne_sub, mut first_sw_sub, mut first_se_sub) = (0i8, 0i8, 0i8, 0i8);
        let mut first_sp_flag = 0i8;
        let mut first_id = 0usize;

        for i in 0..terrain_count {
            let r = db.read(i + 1)?;
            let mut name = [0u8; tr::FILE_NAME_LEN];
            name.copy_from_slice(r.field(tr::file_name)?);
            file_name_array.push(name);
            let code = |f| -> Result<[u8; 2]> {
                let b = r.field(f)?;
                Ok([b[0], b[1]])
            };
            let (nw, ne, sw, se) = (
                code(tr::nw_type_code)?,
                code(tr::ne_type_code)?,
                code(tr::sw_type_code)?,
                code(tr::se_type_code)?,
            );
            let mut t = TerrainInfo {
                nw_type: terrain_code(nw[0]),
                nw_subtype: terrain_mask(nw[1]),
                ne_type: terrain_code(ne[0]),
                ne_subtype: terrain_mask(ne[1]),
                sw_type: terrain_code(sw[0]),
                sw_subtype: terrain_mask(sw[1]),
                se_type: terrain_code(se[0]),
                se_subtype: terrain_mask(se[1]),
                average_type: terrain_code(r.ch(tr::represent_type)?),
                ..Default::default()
            };
            t.extra_flag = match r.ch(tr::extra_flag)? {
                0 | b' ' | b'N' | b'n' => 0,
                _ => 1,
            };
            let special = r.ch(tr::special_flag)?;
            t.special_flag = if special == b' ' { 0 } else { special as i8 };
            t.secondary_type = terrain_code(r.ch(tr::secondary_type)?);
            t.pattern_id = r.atoi(tr::pattern_id, tr::PATTERN_ID_LEN)? as i8;

            if first_nw == t.nw_type
                && first_nw_sub == t.nw_subtype
                && first_ne == t.ne_type
                && first_ne_sub == t.ne_subtype
                && first_sw == t.sw_type
                && first_sw_sub == t.sw_subtype
                && first_se == t.se_type
                && first_se_sub == t.se_subtype
                && first_sp_flag == t.special_flag
            {
                let first = &mut self.terrain_info_array[first_id - 1];
                first.alternative_count_with_extra = first.alternative_count_with_extra.wrapping_add(1);
                if t.extra_flag == 0 {
                    first.alternative_count_without_extra = first.alternative_count_without_extra.wrapping_add(1);
                }
                t.alternative_count_with_extra = (first_id as i32 - 1 - i as i32) as i8;
                t.alternative_count_without_extra = (first_id as i32 - 1 - i as i32) as i8;
            } else {
                if first_nw != t.nw_type {
                    if first_nw > 0 {
                        self.nw_type_max[first_nw as usize - 1] = i as i16;
                    }
                    self.nw_type_min[t.nw_type as usize - 1] = (i + 1) as i16;
                }
                first_nw = t.nw_type;
                first_ne = t.ne_type;
                first_sw = t.sw_type;
                first_se = t.se_type;
                first_nw_sub = t.nw_subtype;
                first_ne_sub = t.ne_subtype;
                first_sw_sub = t.sw_subtype;
                first_se_sub = t.se_subtype;
                first_sp_flag = t.special_flag;
                first_id = i + 1;
            }

            t.bitmap = r.ptr(tr::bitmap_ptr)?;
            t.anim_frames = 0;
            t.flags = 0;
            if t.average_type != TERRAIN_OCEAN && t.secondary_type != TERRAIN_OCEAN {
                t.flags |= TERRAIN_FLAG_SNOW;
            }
            self.terrain_info_array.push(t);
        }
        if let Some(last) = self.terrain_info_array.last()
            && last.nw_type > 0
        {
            self.nw_type_max[last.nw_type as usize - 1] = terrain_count as i16;
        }
        Ok(file_name_array)
    }

    // port of OTERRAIN.cpp: TerrainRes::load_sub_info()
    fn load_sub_info(&mut self, db: &Table) -> Result<()> {
        let mut max_sub_no = 0i16;
        for i in 0..db.rec_count() {
            let r = db.read(i + 1)?;
            let post_move = r.field(sr::post_move)?;
            let s = TerrainSubInfo {
                sub_no: r.atoi(sr::sub_no, sr::SUB_NO_LEN)? as i16,
                step_id: r.atoi(sr::step_id, sr::STEP_ID_LEN)? as i16,
                old_pattern_id: r.atoi(sr::old_pattern_id, sr::PATTERN_ID_LEN)? as i8,
                new_pattern_id: r.atoi(sr::new_pattern_id, sr::PATTERN_ID_LEN)? as i8,
                sec_adj: r.atoi(sr::sec_adj, sr::SEC_ADJ_LEN)? as i8,
                post_move: match (post_move[0], post_move[1]) {
                    (b'N', b'E') => 2,
                    (b'N', b'W') => 8,
                    (b'N', _) => 1,
                    (b'S', b'E') => 4,
                    (b'S', b'W') => 6,
                    (b'S', _) => 5,
                    (b'E', _) => 3,
                    (b'W', _) => 7,
                    (b'X', _) => 0,
                    _ => return Err(db.err(format!("record {}: post_move {:?}", i + 1, post_move))),
                },
                next_step: None,
            };
            max_sub_no = max_sub_no.max(s.sub_no);
            self.ter_sub_array.push(s);
        }

        //------ build the index of each substitution's first step, and link the steps ------//
        self.ter_sub_index = vec![None; max_sub_no.max(0) as usize];
        let mut last: Option<usize> = None;
        for i in 0..self.ter_sub_array.len() {
            let (sub_no, step_id) = (self.ter_sub_array[i].sub_no, self.ter_sub_array[i].step_id);
            if step_id == 1 {
                let slot = usize::try_from(sub_no - 1)
                    .ok()
                    .and_then(|k| self.ter_sub_index.get_mut(k))
                    .ok_or_else(|| db.err(format!("record {}: sub_no {sub_no}", i + 1)))?;
                if slot.is_some() {
                    return Err(db.err(format!("record {}: sub_no {sub_no} has two first steps", i + 1)));
                }
                *slot = Some(i);
            } else if let Some(l) =
                last.filter(|&l| self.ter_sub_array[l].sub_no == sub_no && self.ter_sub_array[l].step_id == step_id - 1)
            {
                self.ter_sub_array[l].next_step = Some(i);
            } else {
                let j = (0..self.ter_sub_array.len())
                    .find(|&j| self.ter_sub_array[j].sub_no == sub_no && self.ter_sub_array[j].step_id == step_id - 1)
                    .ok_or_else(|| db.err(format!("record {}: no step {} of sub_no {sub_no}", i + 1, step_id - 1)))?;
                self.ter_sub_array[j].next_step = Some(i);
            }
            last = Some(i);
        }
        Ok(())
    }

    // port of OTERRAIN.cpp: TerrainRes::load_anim_info()
    fn load_anim_info(&mut self, db: &Table, file_name_array: &[[u8; tr::FILE_NAME_LEN]]) -> Result<()> {
        let mut last_filename0 = b' ';
        let mut last_base_file = [b' '; ar::FILE_NAME_LEN];
        let mut anim_frame_count = 0usize;
        let mut anim_frame_bitmap = [None; MAX_TERRAIN_ANIM_FRAME];

        for i in 0..db.rec_count() {
            let r = db.read(i + 1)?;
            let bitmap = r.ptr(ar::bitmap_ptr)?;
            let base_file = r.field(ar::base_file)?;
            if base_file != last_base_file {
                if last_filename0 != b' ' && anim_frame_count > 0 {
                    self.set_anim(
                        db,
                        file_name_array,
                        &last_base_file,
                        &anim_frame_bitmap[..anim_frame_count],
                    )?;
                }
                last_base_file.copy_from_slice(base_file);
                last_filename0 = r.ch(ar::filename)?;
                anim_frame_count = 0;
                anim_frame_bitmap = [None; MAX_TERRAIN_ANIM_FRAME];
            }
            anim_frame_count += 1;
            let frame_no = r.atoi(ar::frame_no, ar::FRAME_NO_LEN)?;
            if anim_frame_count > MAX_TERRAIN_ANIM_FRAME || !(1..=MAX_TERRAIN_ANIM_FRAME as i32).contains(&frame_no) {
                return Err(db.err(format!("record {}: frame {frame_no} of {anim_frame_count}", i + 1)));
            }
            anim_frame_bitmap[frame_no as usize - 1] = Some(bitmap);
        }
        if last_filename0 != b' ' && anim_frame_count > 0 {
            self.set_anim(
                db,
                file_name_array,
                &last_base_file,
                &anim_frame_bitmap[..anim_frame_count],
            )?;
        }
        Ok(())
    }

    /// Gives an animation to every tile drawn from `base_file` (the replace loop of `load_anim_info`).
    fn set_anim(
        &mut self,
        db: &Table,
        file_name_array: &[[u8; tr::FILE_NAME_LEN]],
        base_file: &[u8],
        frames: &[Option<u32>],
    ) -> Result<()> {
        let mut replace_count = 0;
        for (t, name) in self.terrain_info_array.iter_mut().zip(file_name_array) {
            if name.as_slice() == base_file {
                if t.anim_frames > 0 {
                    return Err(db.err(format!("{} has two animations", String::from_utf8_lossy(base_file))));
                }
                t.anim_frames = frames.len() as i32;
                t.anim_bitmaps = frames.to_vec();
                replace_count += 1;
            }
        }
        if replace_count == 0 {
            return Err(db.err(format!("no terrain tile uses {}", String::from_utf8_lossy(base_file))));
        }
        Ok(())
    }

    /// `random(n)` is `misc.random`; it is called only when `first_instance` is false.
    // port of OTERRAIN.cpp: TerrainRes::scan()
    #[allow(clippy::too_many_arguments)]
    pub fn scan(
        &self,
        nw_type: i32,
        nw_sub_type: i8,
        ne_type: i32,
        ne_sub_type: i8,
        sw_type: i32,
        sw_sub_type: i8,
        se_type: i32,
        se_sub_type: i8,
        first_instance: bool,
        include_extra: bool,
        special: i8,
        random: &mut dyn FnMut(i32) -> i32,
    ) -> i32 {
        let Some(k) = usize::try_from(nw_type - 1).ok().filter(|&k| k < TOTAL_TERRAIN_TYPE) else {
            return 0;
        };
        let mut terrain_id = self.nw_type_min[k] as i32;
        let terrain_id_max = self.nw_type_max[k] as i32;
        if terrain_id <= 0 || terrain_id_max <= 0 {
            return 0;
        }
        while terrain_id <= terrain_id_max {
            let Some(t) = usize::try_from(terrain_id - 1)
                .ok()
                .and_then(|k| self.terrain_info_array.get(k))
            else {
                return 0;
            };
            if t.nw_type as i32 == nw_type
                && t.nw_subtype & nw_sub_type != 0
                && t.ne_type as i32 == ne_type
                && t.ne_subtype & ne_sub_type != 0
                && t.sw_type as i32 == sw_type
                && t.sw_subtype & sw_sub_type != 0
                && t.se_type as i32 == se_type
                && t.se_subtype & se_sub_type != 0
                && t.special_flag == special
            {
                if first_instance {
                    return terrain_id;
                } else if include_extra {
                    return terrain_id + random(t.alternative_count_with_extra as i32 + 1);
                } else {
                    return terrain_id + random(t.alternative_count_without_extra as i32 + 1);
                }
            }
            terrain_id += t.alternative_count_with_extra as i32;
            terrain_id += 1;
        }
        0
    }

    /// `terrain_res[terrainId]`.
    pub fn get(&self, terrain_id: i32) -> Result<&TerrainInfo> {
        at(&self.terrain_info_array, terrain_id, "TERRAIN")
    }

    // port of OTERRAIN.cpp: TerrainRes::get_tera_type_id()
    pub fn get_tera_type_id(tera_type_code: u8) -> i8 {
        terrain_code(tera_type_code)
    }
}
