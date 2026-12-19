//! `save` and `save-diff`: inspect legacy saved games and scenarios.

use anyhow::Result;
use sk_data::LegacyData;
use sk_formats::gamefile::{BulletDerived, FirmDerived, SaveGame, UnitDerived, Value, fields_of};
use std::collections::BTreeMap;
use std::path::Path;

/// Print a one-screen summary of each file, or every field (`path = value`) when `fields` is set.
pub fn show(game: &LegacyData, files: &[impl AsRef<Path>], fields: bool, filter: Option<&str>) -> Result<()> {
    for file in files {
        let file = file.as_ref();
        let save = game.load_save(file)?;
        if fields {
            for (path, v) in fields_of("", &save) {
                if filter.is_none_or(|f| path.contains(f)) {
                    println!("{path} = {v}");
                }
            }
        } else {
            summary(file, &save);
        }
    }
    Ok(())
}

fn summary(file: &Path, s: &SaveGame) {
    let date = format!(
        "{:04}-{:02}-{:02}",
        s.info.game_year, s.info.game_month, s.info.game_day
    );
    println!(
        "{}: version {}, {date}, frame {}, seed {}",
        file.display(),
        s.version,
        s.sys.frame_count,
        s.sys.random_seed
    );
    let mut kinds: BTreeMap<&str, usize> = BTreeMap::new();
    for (_, u) in s.units.units.live() {
        let k = match u.derived {
            UnitDerived::None => "plain",
            UnitDerived::Caravan(_) => "caravan",
            UnitDerived::Marine(_) => "marine",
            UnitDerived::ExpCart(_) => "exp_cart",
            UnitDerived::Monster(_) => "monster",
            UnitDerived::Vehicle(_) => "vehicle",
            UnitDerived::God(_) => "god",
        };
        *kinds.entry(k).or_default() += 1;
    }
    println!(
        "  units   {:>4} slots, live by class {kinds:?}",
        s.units.units.slots.len()
    );
    let mut kinds: BTreeMap<&str, usize> = BTreeMap::new();
    for (_, f) in s.firms.firms.live() {
        let k = match f.derived {
            FirmDerived::Base(_) => "base",
            FirmDerived::Factory(_) => "factory",
            FirmDerived::Inn(_) => "inn",
            FirmDerived::Market(_) => "market",
            FirmDerived::Camp(_) => "camp",
            FirmDerived::Mine(_) => "mine",
            FirmDerived::Research(_) => "research",
            FirmDerived::War(_) => "war",
            FirmDerived::Harbor(_) => "harbor",
            FirmDerived::Monster(_) => "monster",
        };
        *kinds.entry(k).or_default() += 1;
    }
    println!(
        "  firms   {:>4} slots, live by type {kinds:?}",
        s.firms.firms.slots.len()
    );
    let bullets = s.bullets.bullets.live().fold([0usize; 3], |mut a, (_, b)| {
        a[match b.derived {
            BulletDerived::None => 0,
            BulletDerived::Projectile(_) => 1,
            BulletDerived::Homing(_) => 2,
        }] += 1;
        a
    });
    println!(
        "  bullets {:>4} slots, live plain/projectile/homing {bullets:?}",
        s.bullets.bullets.slots.len()
    );
    let live = |n: usize, total: usize| format!("{n}/{total}");
    println!(
        "  towns {}  nations {}  sites {}  tornados {}  rebels {}  spies {}  news {}",
        live(s.towns.towns.live().count(), s.towns.towns.slots.len()),
        live(s.nations.nations.live().count(), s.nations.nations.slots.len()),
        s.sites.sites.len(),
        live(s.tornados.slots.live().count(), s.tornados.slots.slots.len()),
        live(s.rebels.live().count(), s.rebels.slots.len()),
        s.spies.spies.iter().filter(|x| x.spy_recno != 0).count(),
        s.news.news.len(),
    );
    println!(
        "  rocks {}  dirts {}  firm dies {}  regions {}  talk msgs {}",
        s.rocks.items.len(),
        s.dirts.items.len(),
        s.firm_dies.items.len(),
        s.regions.regions.len(),
        s.talk_res.msgs.len()
    );
}

/// Print the fields that differ between two files (and fields present in only one). Returns the count.
pub fn diff(game: &LegacyData, a: &Path, b: &Path, limit: usize) -> Result<usize> {
    let fa: BTreeMap<String, Value> = fields_of("", &game.load_save(a)?).into_iter().collect();
    let fb: BTreeMap<String, Value> = fields_of("", &game.load_save(b)?).into_iter().collect();
    let mut n = 0;
    let mut report = |line: String| {
        if n < limit {
            println!("{line}");
        }
        n += 1;
    };
    for (path, va) in &fa {
        match fb.get(path) {
            Some(vb) if vb == va => {}
            Some(vb) => report(format!("{path}: {va} -> {vb}")),
            None => report(format!("{path}: {va} -> (absent)")),
        }
    }
    for (path, vb) in &fb {
        if !fa.contains_key(path) {
            report(format!("{path}: (absent) -> {vb}"));
        }
    }
    println!("{n} differing fields");
    Ok(n)
}
