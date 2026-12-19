//! Sprite tables: `SPRITE`, `SACTION`, `SFRAME`, `SUB_SPR`. Mirrors `OSPRTRES.h` (`SpriteRec`,
//! `SpriteActionRec`, `SubSpriteRec`) and `OSFRMRES.h` (`SpriteFrameRec`). Record numbers stay 1-based, as the
//! game indexes them.

use crate::db_records::sub_sprite_rec as ssr;
use crate::{LegacyData, Result, fmt_err};
use serde::Serialize;

/// One `SPRITE` record (`SpriteRec`).
#[derive(Debug, Clone, Serialize)]
pub struct SpriteInfo {
    pub code: String,
    pub sprite_type: u8,
    pub sprite_sub_type: u8,
    pub need_turning: bool,
    pub turn_resolution: i32,
    pub loc_width: i32,
    pub loc_height: i32,
    pub speed: i32,
    pub frames_per_step: i32,
    pub max_rain_slowdown: i32,
    pub max_snow_slowdown: i32,
    pub lightning_damage: i32,
    pub remap_bitmap: bool,
    /// 1-based record number in `SACTION` of the first action.
    pub first_action: usize,
    pub action_count: usize,
    /// `sub_sprite_info`: 0-based index of the first sub-sprite in [`SpriteTables::sub_sprites`].
    pub sub_sprite_info: Option<usize>,
    pub sub_sprite_count: i32,
}

/// `struct SubSpriteInfo`: a sprite drawn as part of another (`SUB_SPR`).
#[derive(Debug, Clone, Serialize)]
pub struct SubSpriteInfo {
    /// 1-based `SPRITE` record of the sub-sprite.
    pub sprite_id: i16,
    pub offset_x: i16,
    pub offset_y: i16,
}

/// One `SACTION` record (`SpriteActionRec`): an action in one direction.
#[derive(Debug, Clone, Serialize)]
pub struct SpriteAction {
    pub sprite: String,
    /// Action code: `M` move, `A1`/`A2`… attack, `S` stop, `D` die, and others (see `OSPRTRES.cpp`).
    pub action: String,
    pub dir_id: i32,
    /// 1-based record number in `SFRAME`.
    pub first_frame: usize,
    pub frame_count: usize,
}

/// One `SFRAME` record (`SpriteFrameRec`).
#[derive(Debug, Clone, Serialize)]
pub struct SpriteFrame {
    pub sprite: String,
    pub action: String,
    pub dir: String,
    pub frame: String,
    pub offset_x: i32,
    pub offset_y: i32,
    pub width: i32,
    pub height: i32,
    /// Byte offset of the frame's bitmap inside `SPRITE/<sprite>.SPR`.
    pub bitmap_ptr: u32,
}

#[derive(Serialize)]
pub struct SpriteTables {
    pub sprites: Vec<SpriteInfo>,
    pub actions: Vec<SpriteAction>,
    pub frames: Vec<SpriteFrame>,
    pub sub_sprites: Vec<SubSpriteInfo>,
}

fn yes(c: u8) -> bool {
    c == b'Y' || c == b'y' || c == b'1'
}

impl SpriteTables {
    pub fn load(data: &LegacyData) -> Result<Self> {
        let e = |t: &'static str| fmt_err(t);
        let sprites = data
            .table("SPRITE")?
            .records()
            .map(|r| -> sk_formats::Result<_> {
                Ok(SpriteInfo {
                    code: r.str("NAME")?,
                    sprite_type: r.char("TYPE")?,
                    sprite_sub_type: r.char("SUB_TYPE")?,
                    need_turning: yes(r.char("NEED_TURN")?),
                    turn_resolution: r.int("TURN_RES")?,
                    loc_width: r.int("LOC_WIDTH")?,
                    loc_height: r.int("LOC_HEIGHT")?,
                    speed: r.int("SPEED")?,
                    frames_per_step: r.int("FRAMESTEP")?,
                    max_rain_slowdown: r.int("RAIN_SLOW")?,
                    max_snow_slowdown: r.int("SNOW_SLOW")?,
                    lightning_damage: r.int("LIGHTN_DMG")?,
                    remap_bitmap: yes(r.char("REMAP_BMP")?),
                    first_action: r.int("FIRSTACT")? as usize,
                    action_count: r.int("ACTCOUNT")? as usize,
                    sub_sprite_info: None,
                    sub_sprite_count: 0,
                })
            })
            .collect::<sk_formats::Result<Vec<_>>>()
            .map_err(e("SPRITE"))?;
        let actions = data
            .table("SACTION")?
            .records()
            .map(|r| -> sk_formats::Result<_> {
                Ok(SpriteAction {
                    sprite: r.str("SPRITE")?,
                    action: r.str("ACTION")?,
                    dir_id: r.int("DIRID")?,
                    first_frame: r.int("FIRSTFRAME")? as usize,
                    frame_count: r.int("FRAMECOUNT")? as usize,
                })
            })
            .collect::<sk_formats::Result<Vec<_>>>()
            .map_err(e("SACTION"))?;
        let mut sprites = sprites;
        let sub_sprites = load_sub_sprite_info(data, &mut sprites)?;
        let frames = data
            .table("SFRAME")?
            .records()
            .map(|r| -> sk_formats::Result<_> {
                Ok(SpriteFrame {
                    sprite: r.str("SPRITE")?,
                    action: r.str("ACTION")?,
                    dir: r.str("DIR")?,
                    frame: r.str("FRAME")?,
                    offset_x: r.int("OFFSET_X")?,
                    offset_y: r.int("OFFSET_Y")?,
                    width: r.int("WIDTH")?,
                    height: r.int("HEIGHT")?,
                    bitmap_ptr: r.ptr("BITMAPPTR")?,
                })
            })
            .collect::<sk_formats::Result<Vec<_>>>()
            .map_err(e("SFRAME"))?;
        Ok(Self {
            sprites,
            actions,
            frames,
            sub_sprites,
        })
    }

    /// Actions of one sprite (its `SACTION` range).
    pub fn actions_of(&self, sprite: &SpriteInfo) -> &[SpriteAction] {
        let start = sprite.first_action.saturating_sub(1).min(self.actions.len());
        let end = (start + sprite.action_count).min(self.actions.len());
        &self.actions[start..end]
    }

    /// Frames of one action (its `SFRAME` range).
    pub fn frames_of(&self, action: &SpriteAction) -> &[SpriteFrame] {
        let start = action.first_frame.saturating_sub(1).min(self.frames.len());
        let end = (start + action.frame_count).min(self.frames.len());
        &self.frames[start..end]
    }
}

// port of OSPRTRES.cpp: SpriteRes::load_sub_sprite_info()
fn load_sub_sprite_info(data: &LegacyData, sprites: &mut [SpriteInfo]) -> Result<Vec<SubSpriteInfo>> {
    let db = data.open_db("SUB_SPR", ssr::REC)?;
    let mut out = Vec::with_capacity(db.rec_count());
    for i in 0..db.rec_count() {
        let r = db.read(i + 1)?;
        let info = SubSpriteInfo {
            sprite_id: r.atoi(ssr::sub_sprite_id, ssr::RECNO_LEN)? as i16,
            offset_x: r.atoi(ssr::offset_x, ssr::OFFSET_LEN)? as i16,
            offset_y: r.atoi(ssr::offset_y, ssr::OFFSET_LEN)? as i16,
        };
        crate::rec::at(sprites, info.sprite_id as i32, "SPRITE")?;
        let sub_no = r.atoi(ssr::sub_no, ssr::SUB_NO_LEN)?;
        let parent = crate::rec::at_mut(sprites, r.atoi(ssr::sprite_id, ssr::RECNO_LEN)?, "SPRITE")?;
        if sub_no == 1 {
            parent.sub_sprite_info = Some(i);
        }
        parent.sub_sprite_count = sub_no;
        out.push(info);
    }
    Ok(out)
}
