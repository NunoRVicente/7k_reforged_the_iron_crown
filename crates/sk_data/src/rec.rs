//! Reading DBF records the way the game does: as a packed `*Rec` struct of `char` fields, at the offsets in
//! [`crate::db_records`].

use crate::{DataError, Result};
use sk_formats::dbf::{Dbf, atoi, rtrim_fld};
use sk_formats::resdb::ResDb;

/// A field of a `*Rec` struct: offset and `sizeof` in the record.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct F {
    pub off: usize,
    pub len: usize,
}

/// One record of a table, viewed as a C++ `*Rec` struct.
#[derive(Clone, Copy)]
pub struct Rec<'a> {
    bytes: &'a [u8],
    table: &'a str,
    rec_no: usize,
}

impl<'a> Rec<'a> {
    /// `len` bytes from the start of `f`. The C++ helpers take an explicit length that may differ from the
    /// field's own; reading past the end of the record would read the next record in C++, so it is an error.
    pub fn bytes(&self, f: F, len: usize) -> Result<&'a [u8]> {
        self.bytes.get(f.off..f.off + len).ok_or_else(|| DataError::Table {
            table: self.table.to_string(),
            detail: format!(
                "record {}: {len} bytes at offset {} pass the end of the {}-byte record",
                self.rec_no,
                f.off,
                self.bytes.len()
            ),
        })
    }

    /// The whole field.
    pub fn field(&self, f: F) -> Result<&'a [u8]> {
        self.bytes(f, f.len)
    }

    /// `misc.atoi(rec->f, len)`.
    pub fn atoi(&self, f: F, len: usize) -> Result<i32> {
        Ok(atoi(self.bytes(f, len)?))
    }

    /// `misc.rtrim_fld(dest, rec->f, len)`.
    pub fn rtrim(&self, f: F, len: usize) -> Result<String> {
        Ok(rtrim_fld(self.bytes(f, len)?))
    }

    /// `misc.nullify(rec->f, len)`: right-trim spaces (not NULs), then read up to the first NUL.
    pub fn nullify(&self, f: F, len: usize) -> Result<String> {
        let b = self.bytes(f, len)?;
        let end = b.iter().rposition(|&c| c != b' ').map_or(0, |i| i + 1);
        Ok(rtrim_fld_raw(&b[..end]))
    }

    /// A single-character field (`rec->f` or `rec->f[0]`).
    pub fn ch(&self, f: F) -> Result<u8> {
        Ok(self.field(f)?[0])
    }

    /// `memcpy(&bitmapOffset, rec->f, sizeof(uint32_t))`: a little-endian bitmap offset.
    pub fn ptr(&self, f: F) -> Result<u32> {
        let b = self.bytes(f, 4)?;
        Ok(u32::from_le_bytes([b[0], b[1], b[2], b[3]]))
    }
}

/// A `*Rec` struct: its name and `sizeof`.
#[derive(Debug, Clone, Copy)]
pub struct RecDef {
    pub name: &'static str,
    pub size: usize,
}

/// A table read through a `*Rec` struct, as `Database::read` and a cast.
pub struct Table {
    name: String,
    rec: RecDef,
    dbf: Dbf,
}

impl Table {
    /// Each read is bounds-checked against the record ([`Rec::bytes`]), not the whole struct: some structs
    /// are longer than their records (`RaceNameRec` has a byte for the NUL), and the game reads only the
    /// fields it uses.
    pub fn new(name: &str, dbf: Dbf, rec: RecDef) -> Result<Self> {
        Ok(Self {
            name: name.to_string(),
            rec,
            dbf,
        })
    }

    /// The `*Rec` struct this table is read through.
    pub fn rec_def(&self) -> RecDef {
        self.rec
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    /// `db->rec_count()`.
    pub fn rec_count(&self) -> usize {
        self.dbf.len()
    }

    /// `db->read(rec_no)`, 1-based.
    pub fn read(&self, rec_no: usize) -> Result<Rec<'_>> {
        let r = self.dbf.record(rec_no).map_err(|source| DataError::Format {
            context: format!("table {}", self.name),
            source,
        })?;
        Ok(Rec {
            bytes: r.bytes(),
            table: &self.name,
            rec_no,
        })
    }

    /// An error about this table (what the C++ checks with `err_when` in debug builds).
    pub fn err(&self, detail: impl Into<String>) -> DataError {
        DataError::Table {
            table: self.name.clone(),
            detail: detail.into(),
        }
    }
}

/// `array[recno - 1]` for a 1-based record number read from data, with an error instead of a wild read.
pub fn at<'a, T>(array: &'a [T], recno: i32, what: &str) -> Result<&'a T> {
    usize::try_from(recno)
        .ok()
        .and_then(|r| r.checked_sub(1))
        .and_then(|i| array.get(i))
        .ok_or_else(|| DataError::Table {
            table: what.to_string(),
            detail: format!("record number {recno} out of 1..={}", array.len()),
        })
}

/// Mutable [`at`].
pub fn at_mut<'a, T>(array: &'a mut [T], recno: i32, what: &str) -> Result<&'a mut T> {
    let len = array.len();
    usize::try_from(recno)
        .ok()
        .and_then(|r| r.checked_sub(1))
        .and_then(|i| array.get_mut(i))
        .ok_or_else(|| DataError::Table {
            table: what.to_string(),
            detail: format!("record number {recno} out of 1..={len}"),
        })
}

/// The `{ short width; short height; }` header of a bitmap in an `I_*.RES` file (`ResourceDb::read_imported`).
pub fn bitmap_size(res: &ResDb, offset: u32, what: &str) -> Result<(i16, i16)> {
    let b = res.read(offset).map_err(|source| DataError::Format {
        context: what.to_string(),
        source,
    })?;
    if b.len() < 4 {
        return Err(DataError::Table {
            table: what.to_string(),
            detail: format!("bitmap at offset {offset} has {} bytes", b.len()),
        });
    }
    Ok((i16::from_le_bytes([b[0], b[1]]), i16::from_le_bytes([b[2], b[3]])))
}

/// `Misc::dos_encoding_to_win`: the DOS code page bytes 0x80–0xFF mapped to Windows-1252 (`?` = unchanged).
const DOS_TO_WIN: [u8; 128] = [
    0xc7, 0xfc, 0xe9, 0xe2, 0xe4, 0xe0, 0xe5, 0xe7, 0xea, 0xeb, 0xe8, 0xef, 0xee, 0xec, 0xc4, 0xc5, 0xc9, 0xe6, 0xc6,
    0xf4, 0xf6, 0xf2, 0xfb, 0xf9, 0xff, 0xd6, 0xdc, 0xf8, 0xa3, 0xd8, 0xd7, 0x83, 0xe1, 0xed, 0xf3, 0xfa, 0xf1, 0xd1,
    0xaa, 0xba, 0xbf, 0xae, 0xac, 0xbd, 0xbc, 0xa1, 0xab, 0xbb, 0x3f, 0x3f, 0x3f, 0x3f, 0x3f, 0xc1, 0xc2, 0xc0, 0xa9,
    0x3f, 0x3f, 0x3f, 0x3f, 0xa2, 0xa5, 0x3f, 0x3f, 0x3f, 0x3f, 0x3f, 0x3f, 0x3f, 0xe3, 0xc3, 0x3f, 0x3f, 0x3f, 0x3f,
    0x3f, 0x3f, 0x3f, 0xa4, 0xf0, 0xd0, 0xca, 0xcb, 0xc8, 0x27, 0xcd, 0xce, 0xcf, 0x3f, 0x3f, 0x3f, 0x3f, 0xa6, 0xcc,
    0x3f, 0xd3, 0xdf, 0xd4, 0xd2, 0xf5, 0xd5, 0xb5, 0xde, 0xfe, 0xda, 0xdb, 0xd9, 0xfd, 0xdd, 0x3f, 0xb4, 0xb7, 0xb1,
    0x3d, 0xbe, 0xb6, 0xa7, 0xf7, 0x3f, 0xb0, 0xa8, 0x3f, 0xb9, 0xb3, 0xb2, 0x3f, 0x3f,
];

/// Windows-1252 bytes 0x80–0x9F as Unicode (the rest of the code page equals Latin-1).
const WIN_80_9F: [char; 32] = [
    '€', '\u{81}', '‚', 'ƒ', '„', '…', '†', '‡', 'ˆ', '‰', 'Š', '‹', 'Œ', '\u{8d}', 'Ž', '\u{8f}', '\u{90}', '‘', '’',
    '“', '”', '•', '–', '—', '˜', '™', 'š', '›', 'œ', '\u{9d}', 'ž', 'Ÿ',
];

/// The bytes up to the first NUL, one char per byte (Latin-1), as [`rtrim_fld`] decodes them.
fn rtrim_fld_raw(b: &[u8]) -> String {
    b.iter().take_while(|&&c| c != 0).map(|&c| c as char).collect()
}

/// A space or NUL first byte: the C++ test for an empty `*Rec` field.
pub fn is_blank(c: u8) -> bool {
    c == 0 || c == b' '
}

/// `misc.dos_encoding_to_win` on a name taken with `rtrim_fld`, decoded from Windows-1252 to Unicode.
///
/// [`rtrim_fld`] maps bytes to chars one to one (Latin-1), so the original bytes are recovered first.
pub fn dos_to_unicode(latin1: &str) -> String {
    latin1
        .chars()
        .map(|c| {
            let mut b = c as u32 as u8;
            if b >= 0x80 && DOS_TO_WIN[(b - 0x80) as usize] != b'?' {
                b = DOS_TO_WIN[(b - 0x80) as usize];
            }
            match b {
                0x80..=0x9f => WIN_80_9F[(b - 0x80) as usize],
                _ => b as char,
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dos_names_decode() {
        // 0x82 is é in the DOS code page, 0x9f is ƒ (0x83 in Windows-1252), 0xb0 is left as it is.
        assert_eq!(dos_to_unicode("Ren\u{82}"), "René");
        assert_eq!(dos_to_unicode("\u{9f}"), "ƒ");
        assert_eq!(dos_to_unicode("\u{b0}"), "°");
    }
}
