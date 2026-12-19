//! Readers for the legacy 7kaa file formats.
//!
//! | Format | Module | C++ origin |
//! |---|---|---|
//! | Numbered resource archive (`*.RES`) | [`res`] | `ORES.cpp` `Resource` |
//! | Named resource archive (`*.RES`, `STD.SET`) | [`resx`] | `ORESX.cpp` `ResourceIdx` |
//! | Offset-addressed blob file (`*.SPR`, many `*.RES`) | [`resdb`] | `ORESDB.cpp` `ResourceDb` |
//! | dBase III table (inside `STD.SET`) | [`dbf`] | `ODB.cpp` `Database`, `tools/dbf.pm` |
//! | 256-colour palette (`PAL_*.RES`, `*.COL`) | [`palette`] | `OVGA.cpp` `Vga::load_pal` |
//! | Raw and RLE bitmaps (`*.ICN`, sprite frames) | [`bitmap`] | `imgfun/generic/IB_*.cpp` |
//! | Saved games and scenarios (`*.SAV`, `*.SCN`) | [`gamefile`] | `OGFILE*.cpp`, `OGF_REC.h` |
//!
//! All multi-byte integers are little-endian, as written by the original x86 build.

pub mod bitmap;
pub mod dbf;
pub mod gamefile;
pub mod palette;
pub mod res;
pub mod resdb;
pub mod resx;

mod bytes;

/// Errors from parsing legacy data.
#[derive(Debug, thiserror::Error)]
pub enum FormatError {
    #[error("{what}: data truncated (need {need} bytes at offset {offset}, have {have})")]
    Truncated {
        what: &'static str,
        offset: usize,
        need: usize,
        have: usize,
    },
    #[error("{what}: {detail}")]
    Invalid { what: &'static str, detail: String },
    #[error("record {0} out of range")]
    OutOfRange(usize),
    #[error("no entry named {0:?}")]
    NotFound(String),
    #[error(transparent)]
    Io(#[from] std::io::Error),
}

pub type Result<T> = std::result::Result<T, FormatError>;
