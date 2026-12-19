//! `sk-assets`: inspect and export the legacy 7kaa data.
//!
//! - `tables`: list the DBF tables in STD.SET with their fields and record counts
//! - `dump <TABLE>`: print a table as tab-separated text
//! - `inventory`: write docs/ASSET_INVENTORY.md (sprites, actions, frame counts)
//! - `export-sprites <OUT>`: write every sprite frame as PNG, plus a nation-colour mask
//! - `db [RES]`: print the typed game databases (or one, such as `unit_res`) as RON
//! - `save <FILE>...`: summarise saved games and scenarios, or print every field with `--fields`
//! - `save-diff <A> <B>`: print the fields that differ between two saved games

use anyhow::{Context, Result};
use clap::{Parser, Subcommand};
use std::path::PathBuf;

mod db;
mod export;
mod inventory;
mod save;

#[derive(Parser)]
#[command(about = "Inspect and export legacy Seven Kingdoms assets")]
struct Cli {
    /// The 7kaa data folder (contains RESOURCE/, SPRITE/…). Defaults to $SK_DATA_DIR, then reference/7kaa/data.
    #[arg(long, global = true)]
    data: Option<PathBuf>,
    #[command(subcommand)]
    cmd: Cmd,
}

#[derive(Subcommand)]
enum Cmd {
    /// List the tables inside STD.SET.
    Tables,
    /// Print one table as tab-separated text.
    Dump { table: String },
    /// Write a Markdown inventory of sprites, actions and frames.
    Inventory {
        #[arg(long, default_value = "docs/ASSET_INVENTORY.md")]
        out: PathBuf,
    },
    /// Export every sprite frame to PNG (RGBA) plus a team-colour mask PNG.
    ExportSprites { out: PathBuf },
    /// Print the game databases as `Game::init` loads them, as RON. Name one (`unit_res`, `firm_res`…) to
    /// print only it.
    Db {
        res: Option<String>,
        /// `config.terrain_set` (1–3).
        #[arg(long, default_value_t = sk_data::game_db::DEFAULT_TERRAIN_SET)]
        terrain_set: u8,
    },
    /// Summarise saved games or scenarios (*.SAV, *.SCN, *.TUT).
    Save {
        #[arg(required = true)]
        files: Vec<PathBuf>,
        /// Print every field as `path = value`.
        #[arg(long)]
        fields: bool,
        /// With --fields: only paths containing this text.
        #[arg(long)]
        grep: Option<String>,
    },
    /// Print the fields that differ between two saved games. Exits with 1 when they differ.
    SaveDiff {
        a: PathBuf,
        b: PathBuf,
        /// Print at most this many differences.
        #[arg(long, default_value_t = 50)]
        limit: usize,
    },
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    let data = cli
        .data
        .or_else(|| std::env::var_os("SK_DATA_DIR").map(PathBuf::from))
        .unwrap_or_else(|| PathBuf::from("reference/7kaa/data"));
    let game = sk_data::LegacyData::open(&data).with_context(|| format!("opening game data at {}", data.display()))?;

    match cli.cmd {
        Cmd::Tables => {
            for (name, db) in game.tables()? {
                let fields: Vec<String> = db
                    .fields()
                    .iter()
                    .map(|f| format!("{}({}{})", f.name, f.kind, f.len))
                    .collect();
                println!("{name:<9} {:>6} records  {}", db.len(), fields.join(" "));
            }
        }
        Cmd::Dump { table } => {
            let db = game.table(&table)?;
            let names: Vec<&str> = db.fields().iter().map(|f| f.name.as_str()).collect();
            println!("#\t{}", names.join("\t"));
            for (i, rec) in db.records().enumerate() {
                let vals: Vec<String> = db
                    .fields()
                    .iter()
                    .map(|f| {
                        let raw = rec.raw(&f.name).unwrap_or_default();
                        if raw.iter().all(|b| b.is_ascii_graphic() || *b == b' ') {
                            sk_formats::dbf::rtrim_fld(raw)
                        } else {
                            format!("0x{}", raw.iter().rev().map(|b| format!("{b:02x}")).collect::<String>())
                        }
                    })
                    .collect();
                println!("{}\t{}", i + 1, vals.join("\t"));
            }
        }
        Cmd::Inventory { out } => inventory::write(&game, &out)?,
        Cmd::ExportSprites { out } => export::sprites(&game, &out)?,
        Cmd::Db { res, terrain_set } => db::show(&game, terrain_set, res.as_deref())?,
        Cmd::Save { files, fields, grep } => save::show(&game, &files, fields, grep.as_deref())?,
        Cmd::SaveDiff { a, b, limit } => {
            if save::diff(&game, &a, &b, limit)? > 0 {
                std::process::exit(1);
            }
        }
    }
    Ok(())
}
