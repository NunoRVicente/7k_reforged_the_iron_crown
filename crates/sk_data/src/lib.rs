//! Typed game databases, loaded from the legacy `RESOURCE/STD.SET` and friends.
//!
//! [`LegacyData`] opens a 7kaa data folder. [`GameDb`] loads every database in `Game::init` order, with one
//! module per C++ `*RES.cpp` loader; each documents the C++ functions and structs it mirrors. Loaders read
//! the fields of the C++ `*Rec` structs at the offsets in [`db_records`] (see [`rec`]).

use sk_formats::{dbf::Dbf, palette::Palette, resdb::ResDb, resx::ResxArchive};
use std::path::{Path, PathBuf};

pub mod db_records;
pub mod firm;
pub mod firm_die;
pub mod game_db;
pub mod god;
pub mod hill;
pub mod monster;
pub mod plant;
pub mod race;
pub mod raw;
pub mod rec;
pub mod rock;
pub mod save;
pub mod snow;
pub mod sound;
pub mod sprite;
pub mod tech;
pub mod terrain;
pub mod town;
pub mod unit;

pub use game_db::GameDb;

#[derive(Debug, thiserror::Error)]
pub enum DataError {
    #[error("{path}: {source}")]
    Io { path: PathBuf, source: std::io::Error },
    #[error("{context}: {source}")]
    Format {
        context: String,
        source: sk_formats::FormatError,
    },
    #[error("{table}: {detail}")]
    Table { table: String, detail: String },
}

pub type Result<T> = std::result::Result<T, DataError>;

pub(crate) fn fmt_err(context: impl Into<String>) -> impl FnOnce(sk_formats::FormatError) -> DataError {
    let context = context.into();
    move |source| DataError::Format { context, source }
}

/// A 7kaa data folder (`RESOURCE/`, `SPRITE/`, `IMAGE/`…).
pub struct LegacyData {
    root: PathBuf,
    std_set: ResxArchive,
}

impl LegacyData {
    pub fn open(root: &Path) -> Result<Self> {
        let std_set = ResxArchive::parse(read(&root.join("RESOURCE/STD.SET"))?).map_err(fmt_err("STD.SET"))?;
        Ok(Self {
            root: root.to_path_buf(),
            std_set,
        })
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    /// One table from STD.SET, as `GameSet::open_db`.
    pub fn table(&self, name: &str) -> Result<Dbf> {
        let bytes = self.std_set.get(name).map_err(fmt_err("STD.SET"))?;
        Dbf::parse(bytes.to_vec()).map_err(fmt_err(format!("table {name}")))
    }

    /// A table from STD.SET read through a `*Rec` struct, as `game_set.open_db(name)`.
    pub fn open_db(&self, name: &str, rec: rec::RecDef) -> Result<rec::Table> {
        rec::Table::new(name, self.table(name)?, rec)
    }

    /// A standalone DBF file in `RESOURCE/`, as `Database(DIR_RES name, 1)`.
    pub fn open_res_db(&self, file_name: &str, rec: rec::RecDef) -> Result<rec::Table> {
        let dbf = Dbf::parse(self.resource(file_name)?).map_err(fmt_err(file_name.to_string()))?;
        rec::Table::new(file_name, dbf, rec)
    }

    /// The bytes of `RESOURCE/<file_name>`.
    pub fn resource(&self, file_name: &str) -> Result<Vec<u8>> {
        read(&self.root.join("RESOURCE").join(file_name))
    }

    /// An `I_*.RES` bitmap file, as `ResourceDb::init_imported`.
    pub fn resource_db(&self, file_name: &str) -> Result<ResDb> {
        Ok(ResDb::new(self.resource(file_name)?))
    }

    /// A named resource file (`ResourceIdx`), such as `I_TECH.RES`.
    pub fn resource_idx(&self, file_name: &str) -> Result<ResxArchive> {
        ResxArchive::parse(self.resource(file_name)?).map_err(fmt_err(file_name.to_string()))
    }

    pub fn tables(&self) -> Result<Vec<(String, Dbf)>> {
        self.std_set
            .names()
            .iter()
            .map(|n| Ok((n.clone(), self.table(n)?)))
            .collect()
    }

    /// The in-game palette (`RESOURCE/PAL_STD.RES`).
    pub fn game_palette(&self) -> Result<Palette> {
        Palette::parse(&read(&self.root.join("RESOURCE/PAL_STD.RES"))?).map_err(fmt_err("PAL_STD.RES"))
    }

    /// A sprite bitmap file (`SPRITE/<name>.SPR`).
    pub fn sprite_file(&self, file_name: &str) -> Result<ResDb> {
        Ok(ResDb::new(read(
            &self.root.join("SPRITE").join(format!("{file_name}.SPR")),
        )?))
    }
}

pub(crate) fn read(path: &Path) -> Result<Vec<u8>> {
    std::fs::read(path).map_err(|source| DataError::Io {
        path: path.to_path_buf(),
        source,
    })
}
