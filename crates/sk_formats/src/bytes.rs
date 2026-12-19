use crate::{FormatError, Result};

/// Bounds-checked little-endian reads over a byte slice.
pub(crate) fn slice<'a>(data: &'a [u8], offset: usize, len: usize, what: &'static str) -> Result<&'a [u8]> {
    data.get(offset..offset.saturating_add(len))
        .ok_or(FormatError::Truncated {
            what,
            offset,
            need: len,
            have: data.len().saturating_sub(offset),
        })
}

pub(crate) fn u16_at(data: &[u8], offset: usize, what: &'static str) -> Result<u16> {
    let b = slice(data, offset, 2, what)?;
    Ok(u16::from_le_bytes([b[0], b[1]]))
}

pub(crate) fn u32_at(data: &[u8], offset: usize, what: &'static str) -> Result<u32> {
    let b = slice(data, offset, 4, what)?;
    Ok(u32::from_le_bytes([b[0], b[1], b[2], b[3]]))
}

/// A C string stored in a fixed-size field: stops at the first NUL.
pub(crate) fn c_str(field: &[u8]) -> String {
    let end = field.iter().position(|&b| b == 0).unwrap_or(field.len());
    field[..end].iter().map(|&b| b as char).collect()
}
