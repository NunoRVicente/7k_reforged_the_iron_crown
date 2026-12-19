//! `sk-assets db`: print the typed game databases.

use anyhow::{Result, bail};
use serde::Serialize;
use sk_data::{GameDb, LegacyData};

pub fn show(game: &LegacyData, terrain_set: u8, res: Option<&str>) -> Result<()> {
    let db = GameDb::load(game, terrain_set)?;
    let Some(res) = res else {
        return print(&db);
    };
    match res {
        "terrain_res" => print(&db.terrain_res),
        "plant_res" => print(&db.plant_res),
        "tech_res" => print(&db.tech_res),
        "god_res" => print(&db.god_res),
        "sprite_res" => print(&db.sprite_res),
        "unit_res" => print(&db.unit_res),
        "monster_res" => print(&db.monster_res),
        "raw_res" => print(&db.raw_res),
        "race_res" => print(&db.race_res),
        "firm_res" => print(&db.firm_res),
        "firm_die_res" => print(&db.firm_die_res),
        "town_res" => print(&db.town_res),
        "hill_res" => print(&db.hill_res),
        "snow_res" => print(&db.snow_res),
        "rock_res" => print(&db.rock_res),
        "se_res" => print(&db.se_res),
        _ => bail!("unknown database {res:?}: use a GameDb field name such as unit_res or firm_res"),
    }
}

fn print<T: Serialize>(v: &T) -> Result<()> {
    println!("{}", ron::ser::to_string_pretty(v, ron::ser::PrettyConfig::default())?);
    Ok(())
}
