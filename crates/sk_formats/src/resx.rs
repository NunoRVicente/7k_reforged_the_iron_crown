//! Named resource archive. Port of `ORESX.cpp` (`ResourceIdx`). `STD.SET` uses it to hold DBF tables.
//!
//! Layout: `u16 count`, then `count + 1` entries of `{ char name[9]; u32 offset }` (13 bytes, packed),
//! the last entry being a dummy that only gives the end offset. Then the data.

use crate::bytes::{c_str, slice, u16_at, u32_at};
use crate::{FormatError, Result};

const ENTRY: usize = 13;

pub struct ResxArchive {
    data: Vec<u8>,
    names: Vec<String>,
    offsets: Vec<u32>,
}

impl ResxArchive {
    pub fn parse(data: Vec<u8>) -> Result<Self> {
        let count = u16_at(&data, 0, "RESX header")? as usize;
        let mut names = Vec::with_capacity(count);
        let mut offsets = Vec::with_capacity(count + 1);
        for i in 0..=count {
            let base = 2 + ENTRY * i;
            if i < count {
                names.push(c_str(slice(&data, base, 9, "RESX index")?));
            }
            offsets.push(u32_at(&data, base + 9, "RESX index")?);
        }
        if offsets.windows(2).any(|w| w[1] < w[0]) || offsets.last().is_some_and(|&o| o as usize > data.len()) {
            return Err(FormatError::Invalid {
                what: "RESX index",
                detail: "offsets not increasing or past end".into(),
            });
        }
        Ok(Self { data, names, offsets })
    }

    pub fn names(&self) -> &[String] {
        &self.names
    }

    pub fn len(&self) -> usize {
        self.names.len()
    }

    pub fn is_empty(&self) -> bool {
        self.names.is_empty()
    }

    /// Entry by name. Linear search with exact match, as `ResourceIdx::get_index`.
    pub fn get(&self, name: &str) -> Result<&[u8]> {
        let i = self
            .names
            .iter()
            .position(|n| n == name)
            .ok_or_else(|| FormatError::NotFound(name.to_string()))?;
        Ok(self.get_index(i))
    }

    /// Entry by 0-based index.
    pub fn get_index(&self, i: usize) -> &[u8] {
        &self.data[self.offsets[i] as usize..self.offsets[i + 1] as usize]
    }

    pub fn iter(&self) -> impl Iterator<Item = (&str, &[u8])> {
        (0..self.len()).map(|i| (self.names[i].as_str(), self.get_index(i)))
    }
}
