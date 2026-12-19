//! Plants: `RESOURCE/PLANT{n}.RES` and `PLANTBM{n}.RES` (`n` = `config.terrain_set`). Port of `OPLANT.cpp`
//! (`PlantRes::init`, `load_plant_info`, `load_plant_bitmap`). Bitmap sizes come from the bitmap headers in
//! `I_PLANT{n}.RES`.

use crate::db_records::{plant_bitmap_rec as br, plant_rec as pr};
use crate::rec::{Table, at, bitmap_size};
use crate::terrain::TerrainRes;
use crate::{LegacyData, Result};
use serde::Serialize;
use sk_formats::resdb::ResDb;

/// `struct PlantInfo`.
#[derive(Debug, Clone, Default, Serialize)]
pub struct PlantInfo {
    pub climate_zone: i8,
    /// Terrain type ids, `b'T'` (84) for a town plant, 0 for none.
    pub tera_type: [i8; 3],
    pub first_bitmap: i16,
    pub bitmap_count: i16,
}

/// `struct PlantBitmap`.
#[derive(Debug, Clone, Default, Serialize)]
pub struct PlantBitmap {
    pub size: i8,
    pub offset_x: i16,
    pub offset_y: i16,
    pub town_age: i8,
    pub bitmap_width: i16,
    pub bitmap_height: i16,
    /// Bitmap offset in `I_PLANT{n}.RES`.
    pub bitmap: u32,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct PlantRes {
    pub plant_info_array: Vec<PlantInfo>,
    pub plant_bitmap_array: Vec<PlantBitmap>,
}

impl PlantRes {
    // port of OPLANT.cpp: PlantRes::init()
    pub fn init(data: &LegacyData, terrain_set: u8) -> Result<Self> {
        let res_bitmap = data.resource_db(&format!("I_PLANT{terrain_set}.RES"))?;
        let mut res = Self::default();
        res.load_plant_info(&data.open_res_db(&format!("PLANT{terrain_set}.RES"), pr::REC)?)?;
        res.load_plant_bitmap(
            &data.open_res_db(&format!("PLANTBM{terrain_set}.RES"), br::REC)?,
            &res_bitmap,
        )?;
        Ok(res)
    }

    // port of OPLANT.cpp: PlantRes::load_plant_info()
    fn load_plant_info(&mut self, db: &Table) -> Result<()> {
        for i in 0..db.rec_count() {
            let r = db.read(i + 1)?;
            let mut p = PlantInfo {
                climate_zone: r.atoi(pr::climate_zone, pr::ZONE_LEN)? as i8,
                ..Default::default()
            };
            for (k, f) in [pr::tera_type1, pr::tera_type2, pr::tera_type3].into_iter().enumerate() {
                let c = r.ch(f)?;
                p.tera_type[k] = match c {
                    b'T' => b'T' as i8, // town plant
                    b' ' => 0,
                    _ => TerrainRes::get_tera_type_id(c),
                };
            }
            p.first_bitmap = r.atoi(pr::first_bitmap, pr::FIRST_BITMAP_LEN)? as i16;
            p.bitmap_count = (1 + r.atoi(pr::bitmap_count, pr::BITMAP_COUNT_LEN)?) as i16;
            self.plant_info_array.push(p);
        }
        Ok(())
    }

    // port of OPLANT.cpp: PlantRes::load_plant_bitmap()
    fn load_plant_bitmap(&mut self, db: &Table, res_bitmap: &ResDb) -> Result<()> {
        for i in 0..db.rec_count() {
            let r = db.read(i + 1)?;
            let bitmap = r.ptr(br::bitmap_ptr)?;
            let (bitmap_width, bitmap_height) = bitmap_size(res_bitmap, bitmap, db.name())?;
            let town_age = r.ch(br::town_age)?;
            self.plant_bitmap_array.push(PlantBitmap {
                size: r.atoi(br::size, br::SIZE_LEN)? as i8,
                bitmap,
                bitmap_width,
                bitmap_height,
                offset_x: r.atoi(br::offset_x, br::OFFSET_LEN)? as i16,
                offset_y: r.atoi(br::offset_y, br::OFFSET_LEN)? as i16,
                town_age: if (b'1'..=b'9').contains(&town_age) {
                    (town_age - b'0') as i8
                } else {
                    0
                },
            });
        }
        Ok(())
    }

    /// `plant_res[plantId]`.
    pub fn get(&self, plant_id: i32) -> Result<&PlantInfo> {
        at(&self.plant_info_array, plant_id, "PLANT")
    }

    /// `plant_res.get_bitmap(bitmapId)`.
    pub fn get_bitmap(&self, bitmap_id: i32) -> Result<&PlantBitmap> {
        at(&self.plant_bitmap_array, bitmap_id, "PLANTBM")
    }
}
