//! Typed game databases, loaded from the legacy `RESOURCE/STD.SET` and friends.
//!
//! [`LegacyData`] opens a 7kaa data folder. Typed records (one module per C++ `*RES.cpp` loader) are added
//! as the simulation port needs them; each documents the C++ struct it mirrors.

use sk_formats::{dbf::Dbf, palette::Palette, resdb::ResDb, resx::ResxArchive};
use std::path::{Path, PathBuf};

pub mod save;
pub mod sprite;

#[derive(Debug, thiserror::Error)]
pub enum DataError {
    #[error("{path}: {source}")]
    Io { path: PathBuf, source: std::io::Error },
    #[error("{context}: {source}")]
    Format {
        context: String,
        source: sk_formats::FormatError,
    },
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
