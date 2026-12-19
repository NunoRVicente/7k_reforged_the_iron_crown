//! Read every bundled scenario and tutorial, and the reference snapshots in `out/ref` if present.
//! Skips when the game data is absent (see `scripts/setup-reference.sh`).

use sk_data::LegacyData;
use std::path::{Path, PathBuf};

fn data_dir() -> Option<PathBuf> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../reference/7kaa/data");
    root.join("RESOURCE/STD.SET").exists().then_some(root)
}

fn files_in(dir: &Path, ext: &str) -> Vec<PathBuf> {
    let mut v: Vec<PathBuf> = std::fs::read_dir(dir)
        .map(|rd| rd.filter_map(|e| e.ok().map(|e| e.path())).collect())
        .unwrap_or_default();
    v.retain(|p| p.extension().is_some_and(|e| e.eq_ignore_ascii_case(ext)));
    v.sort();
    v
}

#[test]
fn every_scenario_and_tutorial_reads_completely() {
    let Some(root) = data_dir() else {
        eprintln!("skipped: no game data");
        return;
    };
    let data = LegacyData::open(&root).unwrap();
    let mut files = files_in(&root.join("SCENARIO"), "SCN");
    files.extend(files_in(&root.join("SCENARI2"), "SCN"));
    files.extend(files_in(&root.join("TUTORIAL"), "TUT"));
    assert!(files.len() >= 38, "found {} files", files.len());
    let mut failures = Vec::new();
    for f in &files {
        match data.load_save(f) {
            Ok(save) => println!(
                "{}: v{} date {} units {} firms {} towns {} nations {}",
                f.file_name().unwrap().to_string_lossy(),
                save.version,
                save.header.game_date,
                save.units.units.live().count(),
                save.firms.firms.live().count(),
                save.towns.towns.live().count(),
                save.nations.nations.live().count(),
            ),
            Err(e) => failures.push(format!("{}: {e}", f.display())),
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// Parse a C `%a` hex float such as `0x1.ec8p+11` or `-0x0p+0` exactly.
fn parse_hex_float(s: &str) -> f64 {
    let (neg, s) = s.strip_prefix('-').map_or((false, s), |r| (true, r));
    let s = s.strip_prefix("0x").expect("hex float");
    let (mant, exp) = s.split_once('p').expect("hex float exponent");
    let (int, frac) = mant.split_once('.').unwrap_or((mant, ""));
    let digits = u64::from_str_radix(&format!("{int}{frac}"), 16).expect("hex digits");
    let exp: i32 = exp.parse::<i32>().expect("exponent") - 4 * frac.len() as i32;
    let v = digits as f64 * 2f64.powi(exp);
    if neg { -v } else { v }
}

#[test]
fn hex_float_parser() {
    assert_eq!(parse_hex_float("0x1.388p+12"), 5000.0);
    assert_eq!(parse_hex_float("-0x1p-1"), -0.5);
    assert_eq!(parse_hex_float("0x0p+0"), 0.0);
}

/// The reference build's snapshots (`scripts/run-reference.sh <seed> <days> <every> out/ref/<name>`) must agree
/// with the trace line the same build wrote for the same frame: RNG seed, date, array sizes, and every
/// nation's cash and food to the bit.
#[test]
fn reference_snapshots_match_trace() {
    let Some(root) = data_dir() else {
        eprintln!("skipped: no game data");
        return;
    };
    let runs: Vec<PathBuf> = std::fs::read_dir(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../out/ref"))
        .map(|rd| rd.filter_map(|e| e.ok().map(|e| e.path())).collect())
        .unwrap_or_default();
    let data = LegacyData::open(&root).unwrap();
    let mut checked = 0;
    for run in runs {
        let Ok(trace) = std::fs::read_to_string(run.join("trace.txt")) else {
            continue;
        };
        for snap in files_in(&run, "SAV") {
            let save = data.load_save(&snap).unwrap();
            let want = format!("f={} ", save.sys.frame_count);
            let line = trace
                .lines()
                .find(|l| l.starts_with(&want))
                .unwrap_or_else(|| panic!("{}: no trace line for frame {}", snap.display(), save.sys.frame_count));
            let kv: Vec<(&str, &str)> = line.split(' ').filter_map(|t| t.split_once('=')).collect();
            let get = |k: &str| kv.iter().find(|(key, _)| *key == k).map(|(_, v)| *v).unwrap();
            let ctx = snap.display();
            assert_eq!(get("seed").parse::<i32>().unwrap(), save.sys.random_seed, "{ctx}: seed");
            assert_eq!(
                get("dfc").parse::<i32>().unwrap(),
                save.sys.day_frame_count,
                "{ctx}: day frame"
            );
            let info = &save.info;
            let date = format!("{:04}-{:02}-{:02}", info.game_year, info.game_month, info.game_day);
            assert_eq!(get("d"), date, "{ctx}: date");
            assert_eq!(
                get("u").parse::<usize>().unwrap(),
                save.units.units.slots.len(),
                "{ctx}: units"
            );
            // "f=" appears twice (frame, then firm count): the firm count is the second.
            let firms = kv.iter().filter(|(k, _)| *k == "f").nth(1).unwrap().1;
            assert_eq!(
                firms.parse::<usize>().unwrap(),
                save.firms.firms.slots.len(),
                "{ctx}: firms"
            );
            assert_eq!(
                get("t").parse::<usize>().unwrap(),
                save.towns.towns.slots.len(),
                "{ctx}: towns"
            );
            assert_eq!(
                get("n").parse::<usize>().unwrap(),
                save.nations.nations.slots.len(),
                "{ctx}: nations"
            );
            for (recno, nation) in save.nations.nations.live() {
                let sk_formats::gamefile::Versioned::V2(n) = &nation.nation else {
                    panic!("{ctx}: version 1 nation in a 2.15 save");
                };
                let (cash, food) = get(&format!("n{recno}")).split_once('/').unwrap();
                assert_eq!(parse_hex_float(cash), n.cash as f64, "{ctx}: nation {recno} cash");
                assert_eq!(parse_hex_float(food), n.food as f64, "{ctx}: nation {recno} food");
            }
            checked += 1;
        }
    }
    println!("checked {checked} snapshots");
}

/// Truncated or corrupted files must fail with an error, never panic or read past the end.
#[test]
fn damaged_files_are_rejected() {
    let Some(root) = data_dir() else {
        eprintln!("skipped: no game data");
        return;
    };
    let data = LegacyData::open(&root).unwrap();
    let schema = data.save_schema().unwrap();
    let bytes = std::fs::read(root.join("SCENARI2/SCN_01.SCN")).unwrap();
    sk_formats::gamefile::read_save(&bytes, &schema).unwrap();
    for cut in (0..bytes.len()).step_by(997).chain([bytes.len() - 1]) {
        assert!(
            sk_formats::gamefile::read_save(&bytes[..cut], &schema).is_err(),
            "cut at {cut}"
        );
    }
    let mut extra = bytes.clone();
    extra.push(0);
    assert!(sk_formats::gamefile::read_save(&extra, &schema).is_err());
    // Flip bytes across the file: each read either succeeds (the byte was data) or fails cleanly.
    for at in (0..bytes.len()).step_by(4093) {
        let mut b = bytes.clone();
        b[at] ^= 0x5a;
        let _ = sk_formats::gamefile::read_save(&b, &schema);
    }
    let mut future = bytes.clone();
    future[304..306].copy_from_slice(&214i16.to_le_bytes());
    let err = sk_formats::gamefile::read_save(&future, &schema).unwrap_err();
    assert!(err.to_string().contains("newer"), "{err}");
}
