//! All game databases, loaded in the order of `Game::init` (`OGAME.cpp`), which some loaders depend on:
//! monsters mark their units, races look up their basic unit, towns fill the races' town-name ranges.

use crate::firm::FirmRes;
use crate::firm_die::FirmDieRes;
use crate::god::GodRes;
use crate::hill::HillRes;
use crate::monster::MonsterRes;
use crate::plant::PlantRes;
use crate::race::RaceRes;
use crate::raw::RawRes;
use crate::rock::RockRes;
use crate::snow::SnowRes;
use crate::sound::SERes;
use crate::sprite::SpriteTables;
use crate::tech::TechRes;
use crate::terrain::TerrainRes;
use crate::town::TownRes;
use crate::unit::UnitRes;
use crate::{LegacyData, Result};
use serde::Serialize;

/// `config.terrain_set` when the game starts (`Config::default_game_setting`).
pub const DEFAULT_TERRAIN_SET: u8 = 1;

#[derive(Serialize)]
pub struct GameDb {
    pub terrain_set: u8,
    pub terrain_res: TerrainRes,
    pub plant_res: PlantRes,
    pub tech_res: TechRes,
    pub god_res: GodRes,
    pub sprite_res: SpriteTables,
    pub unit_res: UnitRes,
    pub monster_res: MonsterRes,
    pub raw_res: RawRes,
    pub race_res: RaceRes,
    pub firm_res: FirmRes,
    pub firm_die_res: FirmDieRes,
    pub town_res: TownRes,
    pub hill_res: HillRes,
    pub snow_res: SnowRes,
    pub rock_res: RockRes,
    pub se_res: SERes,
}

impl GameDb {
    // port of OGAME.cpp: Game::init() (the resource part)
    pub fn load(data: &LegacyData, terrain_set: u8) -> Result<Self> {
        let terrain_res = TerrainRes::init(data, terrain_set)?;
        let plant_res = PlantRes::init(data, terrain_set)?;
        let tech_res = TechRes::init(data)?;
        let god_res = GodRes::init(data)?;
        let sprite_res = SpriteTables::load(data)?;
        let mut unit_res = UnitRes::init(data)?;
        let monster_res = MonsterRes::init(data, &mut unit_res)?;
        let raw_res = RawRes::init(data)?;
        let mut race_res = RaceRes::init(data, &unit_res)?;
        let firm_res = FirmRes::init(data)?;
        let firm_die_res = FirmDieRes::init(data)?;
        let town_res = TownRes::init(data, &mut race_res)?;
        let hill_res = HillRes::init(data, terrain_set)?;
        let snow_res = SnowRes::init(data)?;
        let rock_res = RockRes::init(data, terrain_set)?;
        let se_res = SERes::init(data)?;
        Ok(Self {
            terrain_set,
            terrain_res,
            plant_res,
            tech_res,
            god_res,
            sprite_res,
            unit_res,
            monster_res,
            raw_res,
            race_res,
            firm_res,
            firm_die_res,
            town_res,
            hill_res,
            snow_res,
            rock_res,
            se_res,
        })
    }
}
