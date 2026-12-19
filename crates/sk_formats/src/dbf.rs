//! dBase III tables, as stored inside `STD.SET`. Port of `ODB.cpp` (`Database`), cross-checked with `tools/dbf.pm`.
//!
//! Header (32 bytes): `u8 id; u8 yy,mm,dd; u32 rec_count; u16 header_size; u16 rec_size; 20 reserved`.
//! Field descriptors (32 bytes each) follow until a `0x0D` byte: `char name[11]; char type; u32 reserved;
//! u8 len; u8 dec; 14 reserved`. Records start at `header_size`; each begins with a deletion-flag byte.
//!
//! The original game reads records as raw C structs of fixed-width character fields, so values are kept
//! as bytes here and converted with the same rules as `Misc::atoi` and `Misc::rtrim_fld`.

use crate::bytes::{c_str, slice, u16_at, u32_at};
use crate::{FormatError, Result};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Field {
    pub name: String,
    /// `C` (character) or `N` (numeric). Binary pointers are stored in `C` fields.
    pub kind: char,
    /// Offset inside the record, after the deletion flag.
    pub offset: usize,
    pub len: usize,
}

pub struct Dbf {
    data: Vec<u8>,
    fields: Vec<Field>,
    rec_count: usize,
    header_size: usize,
    rec_size: usize,
}

impl Dbf {
    pub fn parse(data: Vec<u8>) -> Result<Self> {
        let rec_count = u32_at(&data, 4, "DBF header")? as usize;
        let header_size = u16_at(&data, 8, "DBF header")? as usize;
        let rec_size = u16_at(&data, 10, "DBF header")? as usize;

        let mut fields = Vec::new();
        let mut offset = 0;
        let mut pos = 32;
        loop {
            let first = *slice(&data, pos, 1, "DBF fields")?.first().unwrap_or(&0x0D);
            if first == 0x0D || pos + 32 > header_size {
                break;
            }
            let d = slice(&data, pos, 32, "DBF field")?;
            let len = d[16] as usize;
            fields.push(Field {
                name: c_str(&d[..11]),
                kind: d[11] as char,
                offset,
                len,
            });
            offset += len;
            pos += 32;
        }
        if offset + 1 > rec_size {
            return Err(FormatError::Invalid {
                what: "DBF",
                detail: format!("fields need {} bytes, rec_size is {rec_size}", offset + 1),
            });
        }
        // The table may be followed by a 0x1A end marker, and the game never reads past rec_count.
        slice(&data, header_size, rec_size * rec_count, "DBF records")?;
        Ok(Self {
            data,
            fields,
            rec_count,
            header_size,
            rec_size,
        })
    }

    pub fn len(&self) -> usize {
        self.rec_count
    }

    pub fn is_empty(&self) -> bool {
        self.rec_count == 0
    }

    pub fn fields(&self) -> &[Field] {
        &self.fields
    }

    pub fn field(&self, name: &str) -> Option<&Field> {
        self.fields.iter().find(|f| f.name.eq_ignore_ascii_case(name))
    }

    /// Record by 1-based number, as `Database::read(recNo)`.
    pub fn record(&self, rec_no: usize) -> Result<Record<'_>> {
        if rec_no < 1 || rec_no > self.rec_count {
            return Err(FormatError::OutOfRange(rec_no));
        }
        let start = self.header_size + self.rec_size * (rec_no - 1);
        Ok(Record {
            dbf: self,
            bytes: &self.data[start + 1..start + self.rec_size],
        })
    }

    pub fn records(&self) -> impl Iterator<Item = Record<'_>> {
        (1..=self.rec_count).map(|n| self.record(n).expect("in range"))
    }
}

#[derive(Clone, Copy)]
pub struct Record<'a> {
    dbf: &'a Dbf,
    bytes: &'a [u8],
}

impl<'a> Record<'a> {
    /// Raw bytes of all fields (the C struct the game reads).
    pub fn bytes(&self) -> &'a [u8] {
        self.bytes
    }

    pub fn raw(&self, name: &str) -> Result<&'a [u8]> {
        let f = self
            .dbf
            .field(name)
            .ok_or_else(|| FormatError::NotFound(name.to_string()))?;
        Ok(&self.bytes[f.offset..f.offset + f.len])
    }

    /// Text with trailing spaces removed, as `Misc::rtrim_fld`. Stops at a NUL like the C string it becomes.
    pub fn str(&self, name: &str) -> Result<String> {
        Ok(rtrim_fld(self.raw(name)?))
    }

    /// Integer with C `atoi` semantics over the fixed-width field, as `Misc::atoi`.
    pub fn int(&self, name: &str) -> Result<i32> {
        Ok(atoi(self.raw(name)?))
    }

    /// First character of a one-byte flag field (`'Y'`, `'N'`, `' '`…).
    pub fn char(&self, name: &str) -> Result<u8> {
        Ok(*self.raw(name)?.first().unwrap_or(&b' '))
    }

    /// Little-endian binary `u32` stored in a 4-byte character field (bitmap pointers).
    pub fn ptr(&self, name: &str) -> Result<u32> {
        let r = self.raw(name)?;
        if r.len() < 4 {
            return Err(FormatError::Invalid {
                what: "DBF ptr",
                detail: format!("field {name} has {} bytes", r.len()),
            });
        }
        Ok(u32::from_le_bytes([r[0], r[1], r[2], r[3]]))
    }
}

/// `Misc::rtrim_fld`: copy the field, cut at NUL, remove trailing spaces.
pub fn rtrim_fld(field: &[u8]) -> String {
    let mut s = c_str(field);
    s.truncate(s.trim_end_matches(' ').len());
    s
}

/// C `atoi` over a fixed-width field: skip leading whitespace, optional sign, then digits.
/// Like the original, overflow wraps (the C behaviour is undefined, the x86 build wrapped).
pub fn atoi(field: &[u8]) -> i32 {
    let mut it = field
        .iter()
        .copied()
        .take_while(|&b| b != 0)
        .skip_while(|b| b.is_ascii_whitespace())
        .peekable();
    let neg = match it.peek() {
        Some(b'-') => {
            it.next();
            true
        }
        Some(b'+') => {
            it.next();
            false
        }
        _ => false,
    };
    let mut v: i32 = 0;
    for b in it.take_while(u8::is_ascii_digit) {
        v = v.wrapping_mul(10).wrapping_add((b - b'0') as i32);
    }
    if neg { v.wrapping_neg() } else { v }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn atoi_matches_c() {
        assert_eq!(atoi(b"  42"), 42);
        assert_eq!(atoi(b"-7 "), -7);
        assert_eq!(atoi(b"   "), 0);
        assert_eq!(atoi(b"12ab"), 12);
        assert_eq!(atoi(b"+3"), 3);
    }

    #[test]
    fn rtrim() {
        assert_eq!(rtrim_fld(b"ABC  "), "ABC");
        assert_eq!(rtrim_fld(b"AB\0CD"), "AB");
    }

    fn build(fields: &[(&str, u8)], rows: &[&[u8]]) -> Vec<u8> {
        let rec_size = 1 + fields.iter().map(|f| f.1 as usize).sum::<usize>();
        let header_size = 32 + 32 * fields.len() + 1;
        let mut d = vec![3u8, 98, 1, 1];
        d.extend_from_slice(&(rows.len() as u32).to_le_bytes());
        d.extend_from_slice(&(header_size as u16).to_le_bytes());
        d.extend_from_slice(&(rec_size as u16).to_le_bytes());
        d.resize(32, 0);
        for (name, len) in fields {
            let mut f = [0u8; 32];
            f[..name.len()].copy_from_slice(name.as_bytes());
            f[11] = b'C';
            f[16] = *len;
            d.extend_from_slice(&f);
        }
        d.push(0x0D);
        for r in rows {
            d.push(b' ');
            d.extend_from_slice(r);
        }
        d.push(0x1A);
        d
    }

    #[test]
    fn reads_fields() {
        let d = build(
            &[("CODE", 4), ("COUNT", 3), ("PTR", 4)],
            &[b"AB    7\x10\x00\x00\x00", b"XYZW-12\x01\x02\x00\x00"],
        );
        let db = Dbf::parse(d).unwrap();
        assert_eq!(db.len(), 2);
        let r1 = db.record(1).unwrap();
        assert_eq!(r1.str("CODE").unwrap(), "AB");
        assert_eq!(r1.int("count").unwrap(), 7);
        assert_eq!(r1.ptr("PTR").unwrap(), 16);
        let r2 = db.record(2).unwrap();
        assert_eq!(r2.str("CODE").unwrap(), "XYZW");
        assert_eq!(r2.int("COUNT").unwrap(), -12);
        assert_eq!(r2.ptr("PTR").unwrap(), 0x0201);
    }
}
