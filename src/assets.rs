use ggez::{
    Context, GameResult,
    graphics,
};

use crate::sprites::SpriteManager;

pub struct Assets {
    pub sprites: SpriteManager,
}

impl Assets {
    pub fn new(ctx: &mut Context) -> GameResult<Self> {
        // ---------- FONT ----------
        ctx.gfx.add_font(
            "RH",
            graphics::FontData::from_path(ctx, "/fonts/rainyhearts.ttf")?,
        );

        // ---------- SPRITES ----------
        let sprites = SpriteManager::new(ctx)?;

        Ok(Self {
            sprites,
        })
    }
}
