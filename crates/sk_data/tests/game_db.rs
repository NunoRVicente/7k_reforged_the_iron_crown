//! Load every game database as `Game::init` does, and compare the tables the game also writes into saved
//! games (`FirmInfo`, `TechClass`, `TechInfo`, `GodInfo`) with the copies in the reference snapshots.
//! Skips when the game data is absent (see `scripts/setup-reference.sh`).

use sk_data::{GameDb, LegacyData, game_db::DEFAULT_TERRAIN_SET};
use sk_formats::gamefile::SaveGame;
use std::path::{Path, PathBuf};

fn data_dir() -> Option<PathBuf> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../reference/7kaa/data");
    root.join("RESOURCE/STD.SET").exists().then_some(root)
}

/// A NUL-terminated `char` array from a save, one char per byte.
fn cstr(a: &[i8]) -> String {
    a.iter().take_while(|&&c| c != 0).map(|&c| c as u8 as char).collect()
}

/// The first reference snapshot in `out/ref`, if any (see `scripts/run-reference.sh`).
fn reference_snapshot(data: &LegacyData) -> Option<(PathBuf, SaveGame)> {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../out/ref");
    let mut runs: Vec<PathBuf> = std::fs::read_dir(dir)
        .ok()?
        .filter_map(|e| e.ok().map(|e| e.path()))
        .collect();
    runs.sort();
    for run in runs {
        let mut snaps: Vec<PathBuf> = std::fs::read_dir(&run)
            .ok()?
            .filter_map(|e| e.ok().map(|e| e.path()))
            .filter(|p| p.extension().is_some_and(|e| e.eq_ignore_ascii_case("SAV")))
            .collect();
        snaps.sort();
        if let Some(snap) = snaps.into_iter().next() {
            let save = data.load_save(&snap).unwrap();
            return Some((snap, save));
        }
    }
    None
}

#[test]
fn every_terrain_set_loads() {
    let Some(root) = data_dir() else {
        eprintln!("skipped: no game data");
        return;
    };
    let data = LegacyData::open(&root).unwrap();
    for set in 1..=3 {
        let db = GameDb::load(&data, set).unwrap_or_else(|e| panic!("terrain set {set}: {e}"));
        let t = &db.terrain_res;
        println!(
            "set {set}: {} terrain tiles, {} animated, {} substitutions, {} hill blocks, {} plants, {} rocks",
            t.terrain_info_array.len(),
            t.terrain_info_array.iter().filter(|t| t.anim_frames > 0).count(),
            t.ter_sub_array.len(),
            db.hill_res.hill_block_info_array.len(),
            db.plant_res.plant_info_array.len(),
            db.rock_res.rock_info_array.len(),
        );
        for (k, tt) in t.terrain_type_array.iter().enumerate() {
            assert!(
                tt.first_terrain_id > 0 && tt.last_terrain_id >= tt.first_terrain_id,
                "set {set} type {k}: {tt:?}"
            );
        }
        assert!(
            t.terrain_info_array.iter().any(|t| t.anim_frames > 0),
            "set {set}: no animated tile"
        );
        for p in &db.plant_res.plant_info_array {
            let last = p.first_bitmap as usize + p.bitmap_count as usize - 1;
            assert!(
                p.first_bitmap >= 1 && last <= db.plant_res.plant_bitmap_array.len(),
                "set {set}: {p:?}"
            );
        }
        for r in &db.rock_res.rock_info_array {
            assert!(r.first_block_recno > 0, "set {set}: rock {} has no block", r.rock_name);
        }
    }
}

#[test]
fn units_races_and_names_link_up() {
    let Some(root) = data_dir() else {
        eprintln!("skipped: no game data");
        return;
    };
    let data = LegacyData::open(&root).unwrap();
    let db = GameDb::load(&data, DEFAULT_TERRAIN_SET).unwrap();

    assert_eq!(db.unit_res.unit_info_array.len(), sk_data::unit::MAX_UNIT_TYPE);
    // The ten races' basic units: UNIT_NORMAN..UNIT_JAPANESE, then UNIT_EGYPTIAN, UNIT_INDIAN, UNIT_ZULU.
    let basic: Vec<i16> = db.race_res.race_info_array.iter().map(|r| r.basic_unit_id).collect();
    assert_eq!(basic, [1, 2, 3, 4, 5, 6, 7, 38, 39, 40]);
    for m in &db.monster_res.monster_info_array {
        let u = db.unit_res.get(m.unit_id as i32).unwrap();
        assert_eq!(u.is_monster, 1, "{}", m.name);
        assert_eq!(u.unit_class, sk_data::unit::UNIT_CLASS_MONSTER, "{}", m.name);
    }
    // Greek, Maya, Persian and Egyptian have first names only.
    let with_last: Vec<&str> = db
        .race_res
        .race_info_array
        .iter()
        .filter(|r| r.last_name_count > 0)
        .map(|r| r.code.as_str())
        .collect();
    assert_eq!(with_last, ["NORMAN", "VIKING", "CHINESE", "JAPANESE", "INDIAN", "ZULU"]);
    for r in &db.race_res.race_info_array {
        assert!(r.first_name_count > 0 && r.town_name_count > 0, "{r:?}");
        let mut names = vec![
            db.race_res.get_name(r.first_first_name_id as i32).unwrap(),
            db.race_res
                .get_name(r.first_first_name_id as i32 + r.first_name_count as i32 - 1)
                .unwrap(),
            db.town_res.get_name(r.first_town_name_recno as i32).unwrap(),
            db.town_res
                .get_name(r.first_town_name_recno as i32 + r.town_name_count as i32 - 1)
                .unwrap(),
        ];
        if r.last_name_count > 0 {
            names.push(
                db.race_res
                    .get_name(r.first_last_name_id as i32 + r.last_name_count as i32 - 1)
                    .unwrap(),
            );
        }
        assert!(
            names.iter().all(|n| !n.is_empty() && !n.starts_with('@')),
            "{}: {names:?}",
            r.code
        );
    }
    // A vehicle unit points back at its soldier.
    for (i, u) in db.unit_res.unit_info_array.iter().enumerate() {
        if u.vehicle_unit_id != 0 {
            let v = db.unit_res.get(u.vehicle_unit_id as i32).unwrap();
            assert_eq!(v.solider_id as usize, i + 1);
        }
    }
    for u in &db.unit_res.unit_info_array {
        for k in 0..u.attack_count as i32 {
            db.unit_res.get_attack_info(u.first_attack as i32 + k).unwrap();
        }
    }
    for s in &db.sprite_res.sprites {
        if let Some(first) = s.sub_sprite_info {
            assert!(
                first + s.sub_sprite_count as usize <= db.sprite_res.sub_sprites.len(),
                "{}",
                s.code
            );
        }
    }
    assert!(db.sprite_res.sprites.iter().any(|s| s.sub_sprite_count > 0));
    assert!(!db.snow_res.root_info_array.is_empty());
}

#[test]
fn tables_match_the_copies_in_a_reference_snapshot() {
    let Some(root) = data_dir() else {
        eprintln!("skipped: no game data");
        return;
    };
    let data = LegacyData::open(&root).unwrap();
    let Some((snap, save)) = reference_snapshot(&data) else {
        eprintln!("skipped: no reference snapshot in out/ref");
        return;
    };
    let ctx = snap.display();
    let db = GameDb::load(&data, save.config.terrain_set as u8).unwrap();

    assert_eq!(
        save.firm_res.len(),
        db.firm_res.firm_info_array.len(),
        "{ctx}: firm count"
    );
    // FirmInfo::write_record (OGF_REC.cpp) writes zeros for the names, first_build_id and build_count.
    for (gf, f) in save.firm_res.iter().zip(&db.firm_res.firm_info_array) {
        let zeroed = cstr(&gf.name) + &cstr(&gf.short_name) + &cstr(&gf.overseer_title) + &cstr(&gf.worker_title);
        assert_eq!(
            (zeroed.as_str(), gf.first_build_id, gf.build_count),
            ("", 0, 0),
            "{ctx}: firm {}",
            f.firm_id
        );
        let want = (
            gf.firm_id,
            (
                gf.tera_type,
                gf.buildable,
                gf.live_in_town,
                gf.max_hit_points,
                gf.need_overseer,
                gf.need_worker,
            ),
            (gf.setup_cost, gf.year_cost, gf.loc_width, gf.loc_height),
            (gf.firm_skill_id, gf.firm_race_id, gf.is_linkable_to_town),
        );
        let got = (
            f.firm_id,
            (
                f.tera_type,
                f.buildable,
                f.live_in_town,
                f.max_hit_points,
                f.need_overseer,
                f.need_worker,
            ),
            (f.setup_cost, f.year_cost, f.loc_width, f.loc_height),
            (f.firm_skill_id, f.firm_race_id, f.is_linkable_to_town),
        );
        assert_eq!(got, want, "{ctx}: firm {}", f.firm_id);
    }

    let tech = &save.tech_res;
    assert_eq!(
        tech.classes.len(),
        db.tech_res.tech_class_array.len(),
        "{ctx}: tech class count"
    );
    for (gf, c) in tech.classes.iter().zip(&db.tech_res.tech_class_array) {
        assert_eq!(
            (c.class_id, c.first_tech_id, c.tech_count, c.icon_index),
            (gf.class_id, gf.first_tech_id, gf.tech_count, gf.icon_index),
            "{ctx}: tech class {}",
            c.class_id
        );
    }
    assert_eq!(tech.techs.len(), db.tech_res.tech_info_array.len(), "{ctx}: tech count");
    for (gf, t) in tech.techs.iter().zip(&db.tech_res.tech_info_array) {
        assert_eq!(
            (
                t.tech_id,
                t.class_id,
                t.max_tech_level,
                t.complex_level,
                t.unit_id,
                t.firm_id
            ),
            (
                gf.tech_id,
                gf.class_id,
                gf.max_tech_level,
                gf.complex_level,
                gf.unit_id,
                gf.firm_id
            ),
            "{ctx}: tech {}",
            t.tech_id
        );
        assert_eq!(
            (t.parent_unit_id, t.parent_firm_id, t.parent_level, t.icon_index),
            (gf.parent_unit_id, gf.parent_firm_id, gf.parent_level, gf.icon_index),
            "{ctx}: tech {}",
            t.tech_id
        );
    }

    assert_eq!(save.god_res.len(), db.god_res.god_info_array.len(), "{ctx}: god count");
    for (gf, g) in save.god_res.iter().zip(&db.god_res.god_info_array) {
        assert_eq!(
            (
                g.god_id,
                g.race_id,
                g.unit_id,
                g.exist_pray_points,
                g.power_pray_points,
                g.can_cast_power
            ),
            (
                gf.god_id,
                gf.race_id,
                gf.unit_id,
                gf.exist_pray_points,
                gf.power_pray_points,
                gf.can_cast_power
            ),
            "{ctx}: god {}",
            g.god_id
        );
        assert_eq!(g.cast_power_range, gf.cast_power_range, "{ctx}: god {}", g.god_id);
    }

    // The name-usage arrays are sized by the name tables.
    assert_eq!(
        save.race_res.name_used.len(),
        db.race_res.name_array.len(),
        "{ctx}: race names"
    );
    assert_eq!(
        save.town_name_used.len(),
        db.town_res.town_name_array.len(),
        "{ctx}: town names"
    );
    assert_eq!(
        save.unit_res.units.len(),
        db.unit_res.unit_info_array.len(),
        "{ctx}: unit types"
    );
}

/// Each `*Rec` struct laid over its table: every field the struct declares sits on a DBF column of the same
/// offset and length. Tables may have trailing columns the game never reads.
#[test]
fn rec_structs_match_the_table_columns() {
    use sk_data::db_records::*;
    let Some(root) = data_dir() else {
        eprintln!("skipped: no game data");
        return;
    };
    let data = LegacyData::open(&root).unwrap();
    type Layout = &'static [(&'static str, sk_data::rec::F)];
    let std_set: &[(&str, Layout)] = &[
        ("UNIT", unit_rec::FIELDS),
        ("UNITATTK", unit_attack_rec::FIELDS),
        ("RACE", race_rec::FIELDS),
        ("GOD", god_rec::FIELDS),
        ("MONSTER", monster_rec::FIELDS),
        ("FIRM", firm_rec::FIELDS),
        ("FBUILD", firm_build_rec::FIELDS),
        ("FFRAME", firm_frame_rec::FIELDS),
        ("FBITMAP", firm_bitmap_rec::FIELDS),
        ("FDBUILD", firm_build_rec::FIELDS),
        ("FDFRAME", firm_frame_rec::FIELDS),
        ("FDBITMAP", firm_bitmap_rec::FIELDS),
        ("RAW", raw_rec::FIELDS),
        ("TECH", tech_rec::FIELDS),
        ("TECHCLAS", tech_class_rec::FIELDS),
        ("TOWNLAY", town_layout_rec::FIELDS),
        ("TOWNSLOT", town_slot_rec::FIELDS),
        ("TOWNBTYP", town_build_type_rec::FIELDS),
        ("TOWNBULD", town_build_rec::FIELDS),
        ("TOWNNAME", town_name_rec::FIELDS),
        ("SNOWG", snow_rec::FIELDS),
        ("SOUNDRES", se_rec::FIELDS),
        ("SUB_SPR", sub_sprite_rec::FIELDS),
        ("SPRITE", sprite_rec::FIELDS),
        ("SACTION", sprite_action_rec::FIELDS),
        ("SFRAME", sprite_frame_rec::FIELDS),
        // `RaceNameRec::name` has a byte for the NUL; the loader reads NAME_LEN bytes.
        ("RACENAME", &[]),
    ];
    let res_files: &[(&str, Layout)] = &[
        ("TERRAIN1.RES", terrain_rec::FIELDS),
        ("TERSUB.RES", terrain_sub_rec::FIELDS),
        ("TERANM1.RES", terrain_anim_rec::FIELDS),
        ("HILL1.RES", hill_block_rec::FIELDS),
        ("PLANT1.RES", plant_rec::FIELDS),
        ("PLANTBM1.RES", plant_bitmap_rec::FIELDS),
        ("ROCK1.RES", rock_rec::FIELDS),
        ("ROCKBLK1.RES", rock_block_rec::FIELDS),
        ("ROCKBMP1.RES", rock_bitmap_rec::FIELDS),
        ("ROCKANI1.RES", rock_anim_rec::FIELDS),
    ];
    let mut checked = 0;
    for &(name, fields) in std_set.iter().chain(res_files) {
        let dbf = if name.ends_with(".RES") {
            sk_formats::dbf::Dbf::parse(data.resource(name).unwrap()).unwrap()
        } else {
            data.table(name).unwrap()
        };
        let cols = dbf.fields();
        assert!(
            fields.len() <= cols.len(),
            "{name}: {} fields, {} columns",
            fields.len(),
            cols.len()
        );
        for ((field, f), col) in fields.iter().zip(cols) {
            assert_eq!(
                (f.off, f.len),
                (col.offset, col.len),
                "{name}: field {field} vs column {}",
                col.name
            );
        }
        checked += 1;
    }
    assert_eq!(checked, std_set.len() + res_files.len());
}
