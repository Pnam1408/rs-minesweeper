use std::collections::HashMap;

use ggez::{
    Context, GameResult,
    graphics::{Canvas, DrawParam, Drawable, Image, Rect},
};

#[derive(Copy, Clone, Hash, Eq, PartialEq)]
pub enum SpriteId {
    TileClosed,
    TileOpen,
    Flag,
    Mine,
    TileOne,
    TileTwo,
    TileThree,
    TileFour,
    TileFive,
    TileSix,
    TileSeven,
    TileEight,
    GridBorderSmall,
    GridBorderMedium,
    GridBorderLarge,
    ClockBlock,
    FlagBlock,
    SettingButton,
    Dialog,
    DifficultyDialog,
}

pub enum SpriteSource {
    Atlas {
        image: Image,
        rect: Rect,
        tile_size: u32,
    },
    Single {
        image: Image,
        width: f32,
        height: f32,
    }

}

pub struct SpriteManager {
    sprites: HashMap<SpriteId, SpriteSource>,
}

impl SpriteManager {
    pub fn new(ctx: &mut Context) -> GameResult<Self> {
        let mut sprites = HashMap::new();
        let tiles_atlas = Image::from_path(&ctx.gfx, "/images/tiles.png")?;

        // atlas sprites
        sprites.insert(
            SpriteId::TileClosed,
            SpriteSource::Atlas {
                image: tiles_atlas.clone(),
                rect: Self::rect(3, 3, 4, 4),
                tile_size: 16,
            },
        );

        sprites.insert(
            SpriteId::Mine,
            SpriteSource::Atlas {
                image: tiles_atlas.clone(),
                rect: Self::rect(2, 3, 4, 4),
                tile_size: 16,
            },
        );

        sprites.insert(
            SpriteId::TileOpen,
            SpriteSource::Atlas {
                image: tiles_atlas.clone(),
                rect: Self::rect(4, 3, 4, 4),
                tile_size: 16,
            },
        );

        sprites.insert(
            SpriteId::Flag,
            SpriteSource::Atlas {
                image: tiles_atlas.clone(),
                rect: Self::rect(1, 3, 4, 4),
                tile_size: 16,
            },
        );

        sprites.insert(
            SpriteId::TileOne,
            SpriteSource::Atlas {
                image: tiles_atlas.clone(),
                rect: Self::rect(1, 1, 4, 4),
                tile_size: 16,
            },
        );

        sprites.insert(
            SpriteId::TileTwo,
            SpriteSource::Atlas {
                image: tiles_atlas.clone(),
                rect: Self::rect(2, 1, 4, 4),
                tile_size: 16,
            },
        );

        sprites.insert(
            SpriteId::TileThree,
            SpriteSource::Atlas {
                image: tiles_atlas.clone(),
                rect: Self::rect(3, 1, 4, 4),
                tile_size: 16,
            },
        );

        sprites.insert(
            SpriteId::TileFour,
            SpriteSource::Atlas {
                image: tiles_atlas.clone(),
                rect: Self::rect(4, 1, 4, 4),
                tile_size: 16,
            },
        );

        sprites.insert(
            SpriteId::TileFive,
            SpriteSource::Atlas {
                image: tiles_atlas.clone(),
                rect: Self::rect(1, 2, 4, 4),
                tile_size: 16,
            },
        );

        sprites.insert(
            SpriteId::TileSix,
            SpriteSource::Atlas {
                image: tiles_atlas.clone(),
                rect: Self::rect(2, 2, 4, 4),
                tile_size: 16,
            },
        );

        sprites.insert(
            SpriteId::TileSeven,
            SpriteSource::Atlas {
                image: tiles_atlas.clone(),
                rect: Self::rect(3, 2, 4, 4),
                tile_size: 16,
            },
        );

        sprites.insert(
            SpriteId::TileEight,
            SpriteSource::Atlas {
                image: tiles_atlas.clone(),
                rect: Self::rect(4, 2, 4, 4),
                tile_size: 16,
            },
        );

        // sprite rời
        let grid_border = Image::from_path(&ctx.gfx, "/images/border_152x152.png")?;
        let w = grid_border.dimensions(&ctx.gfx).w;
        let h = grid_border.dimensions(&ctx.gfx).h;
        sprites.insert(
            SpriteId::GridBorderSmall,
            SpriteSource::Single {
                image: grid_border,
                width: w as f32,
                height: h as f32,
            }
        );

        let grid_border = Image::from_path(&ctx.gfx, "/images/border_264x264.png")?;
        let w = grid_border.dimensions(&ctx.gfx).w;
        let h = grid_border.dimensions(&ctx.gfx).h;
        sprites.insert(
            SpriteId::GridBorderMedium,
            SpriteSource::Single {
                image: grid_border,
                width: w as f32,
                height: h as f32,
            }
        );

        let grid_border = Image::from_path(&ctx.gfx, "/images/border_488x264.png")?;
        let w = grid_border.dimensions(&ctx.gfx).w;
        let h = grid_border.dimensions(&ctx.gfx).h;
        sprites.insert(
            SpriteId::GridBorderLarge,
            SpriteSource::Single {
                image: grid_border,
                width: w as f32,
                height: h as f32,
            }
        );

        let clock_block = Image::from_path(&ctx.gfx, "/images/clock_54x22.png")?;
        let w = clock_block.dimensions(&ctx.gfx).w;
        let h = clock_block.dimensions(&ctx.gfx).h;
        sprites.insert(
            SpriteId::ClockBlock,
            SpriteSource::Single {
                image: clock_block,
                width: w as f32,
                height: h as f32,
            }
        );

        let flag_block = Image::from_path(&ctx.gfx, "/images/flag_54x22.png")?;
        let w = flag_block.dimensions(&ctx.gfx).w;
        let h = flag_block.dimensions(&ctx.gfx).h;
        sprites.insert(
            SpriteId::FlagBlock,
            SpriteSource::Single {
                image: flag_block,
                width: w as f32,
                height: h as f32,
            }
        );

        let setting = Image::from_path(&ctx.gfx, "/images/setting_22x22.png")?;
        let w = setting.dimensions(&ctx.gfx).w;
        let h = setting.dimensions(&ctx.gfx).h;
        sprites.insert(
            SpriteId::SettingButton,
            SpriteSource::Single {
                image: setting,
                width: w as f32,
                height: h as f32,
            }
        );

        let dialog = Image::from_path(&ctx.gfx, "/images/dialog_90x65.png")?;
        let w = dialog.dimensions(&ctx.gfx).w;
        let h = dialog.dimensions(&ctx.gfx).h;
        sprites.insert(
            SpriteId::Dialog,
            SpriteSource::Single {
                image: dialog,
                width: w as f32,
                height: h as f32,
            }
        );

        let difficulty_dialog = Image::from_path(&ctx.gfx, "/images/difficulty_dialog_90x124.png")?;
        let w = difficulty_dialog.dimensions(&ctx.gfx).w;
        let h = difficulty_dialog.dimensions(&ctx.gfx).h;
        sprites.insert(
            SpriteId::DifficultyDialog,
            SpriteSource::Single {
                image: difficulty_dialog,
                width: w as f32,
                height: h as f32,
            }
        );

        Ok(Self { sprites })
    }

    fn rect(col: u32, row: u32, cols: u32, rows: u32) -> Rect {
        Rect::new(
            (col - 1) as f32 / cols as f32,
            (row - 1) as f32 / rows as f32,
            1.0 / cols as f32,
            1.0 / rows as f32,
        )
    }

    pub fn draw(
        &self,
        canvas: &mut Canvas,
        id: SpriteId,
        x: f32,
        y: f32,
        size: f32, // width mong muốn
    ) {
        match &self.sprites[&id] {
            SpriteSource::Atlas {
                image,
                rect,
                tile_size,
            } => {
                let scale = size / *tile_size as f32;

                canvas.draw(
                    image,
                    DrawParam::default()
                        .src(*rect)
                        .dest([x, y])
                        .scale([scale, scale]),
                );
            }

            SpriteSource::Single {
                image,
                width,
                height,
            } => {
                let scale = size / *width;
                let scaled_h = height * scale;

                canvas.draw(
                    image,
                    DrawParam::default()
                        .dest([x, y])
                        .scale([scale, scale]),
                );
            }
        }
    }

}
