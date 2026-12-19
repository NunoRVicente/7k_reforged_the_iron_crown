//! Sound effects: table `SOUNDRES`. Port of `OSERES.cpp` (`SERes::load_info`).
//!
//! Records stay in file order. `SERes::sort_info` (a `qsort` with `memcmp` over the in-memory struct),
//! `build_index` and the sound lookups belong to the client's audio port.

use crate::db_records::se_rec as sr;
use crate::{LegacyData, Result};
use serde::Serialize;

pub const SERES_DB: &str = "SOUNDRES";

/// `struct SEInfo`.
#[derive(Debug, Clone, Default, Serialize)]
pub struct SEInfo {
    pub subject_type: u8,
    pub subject_id: i16,
    pub action: String,
    /// 0 for none, -1 for all objects.
    pub object_type: i8,
    /// -1 for all objects of the type.
    pub object_id: i16,
    pub out_frame: i16,
    pub file_name: String,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct SERes {
    pub se_array: Vec<SEInfo>,
}

impl SERes {
    // port of OSERES.cpp: SERes::load_info()
    pub fn init(data: &LegacyData) -> Result<Self> {
        let db = data.open_db(SERES_DB, sr::REC)?;
        let mut se_array = Vec::with_capacity(db.rec_count());
        for i in 0..db.rec_count() {
            let r = db.read(i + 1)?;
            let mut se = SEInfo {
                subject_type: r.ch(sr::subject_type)?,
                subject_id: r.atoi(sr::subject_id, sr::RECNO_LEN)? as i16,
                action: r.rtrim(sr::action, sr::VERB_LEN)?,
                ..Default::default()
            };
            match r.ch(sr::object_type)? {
                b' ' | 0 => {
                    se.object_type = 0;
                    se.object_id = 0;
                }
                b'*' => {
                    se.object_type = -1; // all object
                    se.object_id = -1;
                }
                object_type => {
                    se.object_type = object_type as i8;
                    se.object_id = if r.ch(sr::object_id)? != b'*' {
                        r.atoi(sr::object_id, sr::RECNO_LEN)? as i16
                    } else {
                        -1 // all of the objectType
                    };
                }
            }
            se.out_frame = r.atoi(sr::out_frame, sr::OUT_FRAME_LEN)? as i16;
            if se.out_frame <= 0 {
                return Err(db.err(format!("record {}: out_frame {}", i + 1, se.out_frame)));
            }
            se.file_name = r.rtrim(sr::file_name, sr::FILE_NAME_LEN)?;
            se_array.push(se);
        }
        Ok(Self { se_array })
    }
}
