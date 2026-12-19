//! 8-bit indexed bitmaps. Ports of the decoders in `imgfun/generic`.
//!
//! Both formats start with `u16 width; u16 height`.
//! - Raw (`*.ICN`, interface bitmaps): `width*height` palette indices. Index 255 (`TRANSPARENT_CODE`) is
//!   transparent when the game blits with transparency.
//! - Compressed (sprite frames, `IMGbltTransDecompress` in `IB_TD.cpp`): a byte below `0xF8` is a pixel;
//!   `0xF8 n` skips `n` pixels; `0xF9..=0xFF` skips `256 - code` pixels (1 to 7). Skips run across row ends.

use crate::bytes::{slice, u16_at};
use crate::{FormatError, Result};

/// Palette index used for transparency in raw bitmaps (`COLCODE.h` `TRANSPARENT_CODE`).
pub const TRANSPARENT_CODE: u8 = 0xFF;
/// First code of the compressed transparent run codes (`MIN_TRANSPARENT_CODE`).
pub const MIN_TRANSPARENT_CODE: u8 = 0xF8;
/// `MANY_TRANSPARENT_CODE`: followed by a count byte.
pub const MANY_TRANSPARENT_CODE: u8 = 0xF8;
/// Shadow pixels are drawn as a darkening of the background (`SHADOW_CODE`).
pub const SHADOW_CODE: u8 = 0x00;
/// Selection outline colours, only drawn for selected units (`OUTLINE_CODE`, `OUTLINE_SHADOW_CODE`).
pub const OUTLINE_CODE: u8 = 0xF2;
pub const OUTLINE_SHADOW_CODE: u8 = 0xF3;
/// Palette indices replaced by the nation colour (`Game::init_remap_table`): 4 primary, then 4 secondary shades.
pub const FIRST_REMAP_KEY: u8 = 0xE0;
pub const REMAP_KEY_COUNT: u8 = 8;

/// An indexed image. `None` pixels are transparent.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IndexedImage {
    pub width: u16,
    pub height: u16,
    pub pixels: Vec<Option<u8>>,
}

impl IndexedImage {
    pub fn get(&self, x: usize, y: usize) -> Option<u8> {
        self.pixels[y * self.width as usize + x]
    }

    /// Whether any pixel uses a nation-colour remap key.
    pub fn has_remap_keys(&self) -> bool {
        self.pixels.iter().flatten().any(|&p| is_remap_key(p))
    }
}

pub fn is_remap_key(index: u8) -> bool {
    (FIRST_REMAP_KEY..FIRST_REMAP_KEY + REMAP_KEY_COUNT).contains(&index)
}

fn dims(data: &[u8]) -> Result<(u16, u16)> {
    Ok((u16_at(data, 0, "bitmap header")?, u16_at(data, 2, "bitmap header")?))
}

/// Raw bitmap. `transparent` treats index 255 as transparent.
pub fn decode_raw(data: &[u8], transparent: bool) -> Result<IndexedImage> {
    let (w, h) = dims(data)?;
    let px = slice(data, 4, w as usize * h as usize, "raw bitmap")?;
    let pixels = px
        .iter()
        .map(|&p| {
            if transparent && p == TRANSPARENT_CODE {
                None
            } else {
                Some(p)
            }
        })
        .collect();
    Ok(IndexedImage {
        width: w,
        height: h,
        pixels,
    })
}

/// Compressed bitmap, same decoding order as `IMGbltTransDecompress`.
pub fn decode_compressed(data: &[u8]) -> Result<IndexedImage> {
    let (w, h) = dims(data)?;
    let (w_us, h_us) = (w as usize, h as usize);
    let mut pixels = vec![None; w_us * h_us];
    let mut src = 4usize;
    let mut skip = 0usize;
    let next = |src: &mut usize| -> Result<u8> {
        let b = *data.get(*src).ok_or(FormatError::Truncated {
            what: "compressed bitmap",
            offset: *src,
            need: 1,
            have: 0,
        })?;
        *src += 1;
        Ok(b)
    };
    for y in 0..h_us {
        let mut x = 0usize;
        while x < w_us {
            if skip != 0 {
                if skip >= w_us - x {
                    skip -= w_us - x; // run continues on the next row
                    break;
                }
                x += skip;
                skip = 0;
            }
            let code = next(&mut src)?;
            if code < MIN_TRANSPARENT_CODE {
                pixels[y * w_us + x] = Some(code);
            } else if code == MANY_TRANSPARENT_CODE {
                skip = next(&mut src)? as usize - 1;
            } else {
                skip = 256 - code as usize - 1;
            }
            x += 1;
        }
    }
    Ok(IndexedImage {
        width: w,
        height: h,
        pixels,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compressed_runs_cross_rows() {
        // 3x2: [1, _, _] [_, 2, 3]; 0xF8 0x03 skips 3 pixels across the row end.
        let d = [3, 0, 2, 0, 1, 0xF8, 3, 2, 3];
        let img = decode_compressed(&d).unwrap();
        assert_eq!(img.pixels, vec![Some(1), None, None, None, Some(2), Some(3)]);
    }

    #[test]
    fn few_transparent_code() {
        // 0xFE skips 2 pixels.
        let d = [4, 0, 1, 0, 5, 0xFE, 6];
        let img = decode_compressed(&d).unwrap();
        assert_eq!(img.pixels, vec![Some(5), None, None, Some(6)]);
    }

    #[test]
    fn raw_with_transparency() {
        let d = [2, 0, 1, 0, 0xFF, 7];
        assert_eq!(decode_raw(&d, true).unwrap().pixels, vec![None, Some(7)]);
        assert_eq!(decode_raw(&d, false).unwrap().pixels, vec![Some(0xFF), Some(7)]);
    }
}
