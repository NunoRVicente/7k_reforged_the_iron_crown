//! Sprite export: one RGBA PNG and one mask PNG per unique bitmap, plus a RON manifest per sprite.
//!
//! Colours are baked as an unselected sprite is drawn (`Game::get_color_remap_table`): outline pixels
//! (`0xF2`) are transparent, outline-shadow pixels (`0xF3`) become the shadow colour, and nation-colour keys
//! (`0xE0..=0xE7`) keep their palette colour. The mask PNG records what the 3D client recolours at runtime:
//! red = remap key (1..=8, times 32), green = 255 on outline pixels (drawn only when selected).

use anyhow::{Context, Result};
use serde::Serialize;
use sk_data::sprite::SpriteTables;
use sk_formats::bitmap::{self, FIRST_REMAP_KEY, OUTLINE_CODE, OUTLINE_SHADOW_CODE, SHADOW_CODE};
use sk_formats::palette::Palette;
use std::collections::BTreeMap;
use std::path::Path;

#[derive(Serialize)]
struct FrameEntry {
    action: String,
    dir: String,
    frame: String,
    offset_x: i32,
    offset_y: i32,
    image: String,
}

#[derive(Serialize)]
struct SpriteManifest {
    sprite: sk_data::sprite::SpriteInfo,
    frames: Vec<FrameEntry>,
}

pub fn sprites(game: &sk_data::LegacyData, out: &Path) -> Result<()> {
    let tables = SpriteTables::load(game)?;
    let pal = game.game_palette()?;
    let mut total = 0usize;
    for sprite in &tables.sprites {
        let dir = out.join(&sprite.code);
        std::fs::create_dir_all(&dir)?;
        let spr = game.sprite_file(&sprite.code)?;
        let mut written: BTreeMap<u32, String> = BTreeMap::new();
        let mut frames = Vec::new();
        for action in tables.actions_of(sprite) {
            for f in tables.frames_of(action) {
                let name = match written.get(&f.bitmap_ptr) {
                    Some(n) => n.clone(),
                    None => {
                        let blob = spr
                            .read(f.bitmap_ptr)
                            .with_context(|| format!("{} frame at {}", sprite.code, f.bitmap_ptr))?;
                        let img = bitmap::decode_compressed(blob)?;
                        let name = format!("{:08x}", f.bitmap_ptr);
                        let (rgba, mask) = to_rgba(&img, &pal);
                        rgba.save(dir.join(format!("{name}.png")))?;
                        mask.save(dir.join(format!("{name}.mask.png")))?;
                        written.insert(f.bitmap_ptr, name.clone());
                        total += 1;
                        name
                    }
                };
                frames.push(FrameEntry {
                    action: f.action.clone(),
                    dir: f.dir.clone(),
                    frame: f.frame.clone(),
                    offset_x: f.offset_x,
                    offset_y: f.offset_y,
                    image: name,
                });
            }
        }
        let manifest = SpriteManifest {
            sprite: sprite.clone(),
            frames,
        };
        std::fs::write(
            dir.join("sprite.ron"),
            ron::ser::to_string_pretty(&manifest, Default::default())?,
        )?;
    }
    println!(
        "wrote {total} unique frames for {} sprites to {}",
        tables.sprites.len(),
        out.display()
    );
    Ok(())
}

fn to_rgba(img: &bitmap::IndexedImage, pal: &Palette) -> (image::RgbaImage, image::RgbaImage) {
    let (w, h) = (img.width as u32, img.height as u32);
    let mut rgba = image::RgbaImage::new(w, h);
    let mut mask = image::RgbaImage::new(w, h);
    for y in 0..h {
        for x in 0..w {
            let Some(p) = img.get(x as usize, y as usize) else {
                continue;
            };
            let shown = match p {
                OUTLINE_CODE => None,
                OUTLINE_SHADOW_CODE => Some(SHADOW_CODE),
                other => Some(other),
            };
            if let Some(i) = shown {
                let c = pal.get(i);
                rgba.put_pixel(x, y, image::Rgba([c.r, c.g, c.b, 255]));
            }
            let key = if bitmap::is_remap_key(p) {
                (p - FIRST_REMAP_KEY + 1) * 32
            } else {
                0
            };
            let outline = if p == OUTLINE_CODE || p == OUTLINE_SHADOW_CODE {
                255
            } else {
                0
            };
            if key != 0 || outline != 0 {
                mask.put_pixel(x, y, image::Rgba([key, outline, 0, 255]));
            }
        }
    }
    (rgba, mask)
}
