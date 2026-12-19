//! Numbered resource archive. Port of `ORES.cpp` (`Resource`).
//!
//! Layout: `u16 count`, then `count + 1` absolute `u32` offsets, then the data.
//! Record `n` (1-based) spans `offset[n-1] .. offset[n]`.

use crate::bytes::{u16_at, u32_at};
use crate::{FormatError, Result};

pub struct ResArchive {
    data: Vec<u8>,
    offsets: Vec<u32>,
}

impl ResArchive {
    pub fn parse(data: Vec<u8>) -> Result<Self> {
        let count = u16_at(&data, 0, "RES header")? as usize;
        let offsets = (0..=count)
            .map(|i| u32_at(&data, 2 + 4 * i, "RES index"))
            .collect::<Result<Vec<_>>>()?;
        if offsets.windows(2).any(|w| w[1] < w[0]) || offsets.last().is_some_and(|&o| o as usize > data.len()) {
            return Err(FormatError::Invalid {
                what: "RES index",
                detail: "offsets not increasing or past end".into(),
            });
        }
        Ok(Self { data, offsets })
    }

    pub fn len(&self) -> usize {
        self.offsets.len() - 1
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// Record by 1-based number, as `Resource::read(recNo)`.
    pub fn get(&self, rec_no: usize) -> Result<&[u8]> {
        if rec_no < 1 || rec_no > self.len() {
            return Err(FormatError::OutOfRange(rec_no));
        }
        let (a, b) = (self.offsets[rec_no - 1] as usize, self.offsets[rec_no] as usize);
        Ok(&self.data[a..b])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_records() {
        // 2 records: "ab" and "cde"; header is 2 + 3*4 = 14 bytes
        let mut d = vec![2, 0];
        for o in [14u32, 16, 19] {
            d.extend_from_slice(&o.to_le_bytes());
        }
        d.extend_from_slice(b"abcde");
        let r = ResArchive::parse(d).unwrap();
        assert_eq!(r.len(), 2);
        assert_eq!(r.get(1).unwrap(), b"ab");
        assert_eq!(r.get(2).unwrap(), b"cde");
        assert!(r.get(0).is_err() && r.get(3).is_err());
    }
}
