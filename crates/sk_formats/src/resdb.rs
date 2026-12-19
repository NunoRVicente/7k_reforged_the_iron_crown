//! Offset-addressed blob file. Port of `ORESDB.cpp` (`ResourceDb::read_imported`).
//!
//! The file is a sequence of `{ u32 size; u8 data[size] }`. Records are addressed by the byte offset of
//! their size prefix, which a DBF table stores in a 4-byte binary field (for example `SFRAME.bitmap_offset`).

use crate::Result;
use crate::bytes::{slice, u32_at};

pub struct ResDb {
    data: Vec<u8>,
}

impl ResDb {
    pub fn new(data: Vec<u8>) -> Self {
        Self { data }
    }

    /// The blob whose size prefix starts at `offset`.
    pub fn read(&self, offset: u32) -> Result<&[u8]> {
        let size = u32_at(&self.data, offset as usize, "ResDb size")? as usize;
        slice(&self.data, offset as usize + 4, size, "ResDb blob")
    }

    /// Walks the file from the start, yielding `(offset, blob)`. Useful for inventories and exports.
    pub fn iter(&self) -> impl Iterator<Item = Result<(u32, &[u8])>> {
        let mut pos = 0usize;
        std::iter::from_fn(move || {
            if pos >= self.data.len() {
                return None;
            }
            let r = self.read(pos as u32).map(|b| (pos as u32, b));
            match &r {
                Ok((_, b)) => pos += 4 + b.len(),
                Err(_) => pos = self.data.len(),
            }
            Some(r)
        })
    }
}
