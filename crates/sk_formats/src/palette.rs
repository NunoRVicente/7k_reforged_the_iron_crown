//! 256-colour palettes (`PAL_*.RES`, `IMAGE/*.COL`). Port of `Vga::load_pal`: 8 header bytes, then 768 RGB bytes.

use crate::Result;
use crate::bytes::slice;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Rgb {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Palette(pub [Rgb; 256]);

impl Palette {
    pub fn parse(data: &[u8]) -> Result<Self> {
        let rgb = slice(data, 8, 768, "palette")?;
        let mut p = [Rgb::default(); 256];
        for (i, c) in p.iter_mut().enumerate() {
            *c = Rgb {
                r: rgb[i * 3],
                g: rgb[i * 3 + 1],
                b: rgb[i * 3 + 2],
            };
        }
        Ok(Self(p))
    }

    pub fn get(&self, index: u8) -> Rgb {
        self.0[index as usize]
    }
}
