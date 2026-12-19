//! Checks against the real 7kaa 2.15.7 data. Skipped when the data folder is absent
//! (set SK_DATA_DIR, or run scripts/setup-reference.sh to populate reference/7kaa/data).

use sk_formats::{bitmap, dbf::Dbf, palette::Palette, resdb::ResDb, resx::ResxArchive};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

fn data_dir() -> Option<PathBuf> {
    let dir = std::env::var_os("SK_DATA_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../reference/7kaa/data"));
    if dir.join("RESOURCE/STD.SET").exists() {
        Some(dir)
    } else {
        eprintln!("skipping: no game data at {}", dir.display());
        None
    }
}

fn std_set(dir: &Path) -> ResxArchive {
    ResxArchive::parse(std::fs::read(dir.join("RESOURCE/STD.SET")).unwrap()).unwrap()
}

#[test]
fn every_table_in_std_set_parses() {
    let Some(dir) = data_dir() else { return };
    let set = std_set(&dir);
    assert!(set.len() >= 34, "expected at least 34 tables, got {}", set.len());
    for (name, bytes) in set.iter() {
        let db = Dbf::parse(bytes.to_vec()).unwrap_or_else(|e| panic!("table {name}: {e}"));
        assert!(!db.fields().is_empty(), "table {name} has no fields");
    }
    for name in [
        "UNIT", "FIRM", "TECH", "RACE", "SPRITE", "SFRAME", "SACTION", "TOWNLAY", "MONSTER", "GOD", "RAW",
    ] {
        assert!(
            set.names().iter().any(|n| n.starts_with(name)),
            "missing table {name}: {:?}",
            set.names()
        );
    }
}

#[test]
fn palettes_parse() {
    let Some(dir) = data_dir() else { return };
    for f in ["PAL_STD.RES", "PAL_MENU.RES", "PAL_ENC.RES", "PAL_WIN.RES"] {
        Palette::parse(&std::fs::read(dir.join("RESOURCE").join(f)).unwrap()).unwrap();
    }
}

/// Every sprite frame referenced by SFRAME decodes to the width and height that SFRAME records.
#[test]
fn every_sprite_frame_decodes_with_recorded_size() {
    let Some(dir) = data_dir() else { return };
    let set = std_set(&dir);
    let sframe = Dbf::parse(set.get("SFRAME").unwrap().to_vec()).unwrap();
    let mut files: BTreeMap<String, ResDb> = BTreeMap::new();
    let mut decoded = 0;
    for rec in sframe.records() {
        let file = rec.str("SPRITE").unwrap(); // OSPRTRES.cpp loads <sprite_code>.SPR; FILENAME is the source bitmap name
        let spr = files
            .entry(file.clone())
            .or_insert_with(|| ResDb::new(std::fs::read(dir.join("SPRITE").join(format!("{file}.SPR"))).unwrap()));
        let blob = spr.read(rec.ptr("BITMAPPTR").unwrap()).unwrap();
        let img = bitmap::decode_compressed(blob).unwrap();
        assert_eq!(img.width as i32, rec.int("WIDTH").unwrap(), "{file} width");
        assert_eq!(img.height as i32, rec.int("HEIGHT").unwrap(), "{file} height");
        decoded += 1;
    }
    assert!(decoded > 1000, "only {decoded} frames");
    eprintln!("decoded {decoded} sprite frames from {} files", files.len());
}
