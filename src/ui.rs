use ggez::{Context, GameResult};
use ggez::graphics::{Canvas, Color, DrawMode, DrawParam, Mesh, Rect, Text, TextFragment};
use ggez::glam::Vec2;
use crate::{WINDOW_HEIGHT, WINDOW_WIDTH};
use crate::assets::Assets;
use crate::game::{Difficulty, UiInput, Screen};
use crate::sprites::SpriteId;

pub const DEFAULT_FONT: &str = "RH";
pub const DIALOG_WITDH: f32 = 90.0*3.0;
pub const DIALOG_HEIGHT: f32 = 65.0*3.0;
pub const SETTING_DIALOG_WITDH: f32 = 90.0*3.0;
pub const SETTING_DIALOG_HEIGHT: f32 = 124.0*3.0;
pub const CLOCK_BLOCK_WIDTH: f32 = 54.0 * 3.0;
pub const CLOCK_BLOCK_HEIGHT: f32 = 22.0 * 3.0;
pub const SETTING_BLOCK_WIDTH: f32 = 22.0 * 3.0;
pub const SETTING_BLOCK_HEIGHT: f32 = 22.0 * 3.0;
pub const FLAG_BLOCK_WIDTH: f32 = 54.0 * 3.0;
pub const FLAG_BLOCK_HEIGHT: f32 = 22.0 * 3.0;

pub enum UiAction {
    StartGame,
    SetDifficulty(Difficulty),
    OpenSetting,
}

pub struct UI {

}

impl UI {
    pub fn new() -> Self {
        Self {  }
    }

    /* ================= TOP BAR ================= */
    pub fn draw_top_bar(
        &self,
        canvas: &mut Canvas,
        ctx: &mut Context,
        assets: &mut Assets,
        offset_x: f32,
        offset_y: f32,
        width: f32,
        flags_left: i32,
        time: u32,
    ) -> GameResult<()> {
        // Clock Block
        let id = SpriteId::ClockBlock;
        assets.sprites.draw(canvas, id, offset_x, offset_y, CLOCK_BLOCK_WIDTH);
        let second = time % 60;
        let minute = time / 60;

        let time_text = Text::new(
            TextFragment::new(format!("{}:{}", minute, second))
                .font(DEFAULT_FONT)
                .scale(36.0)
                .color(Color::WHITE),
        );
        canvas.draw(
            &time_text,
            DrawParam::default().dest(Vec2::new(offset_x + 80.0, offset_y + 15.0)),
        );

        // Setting Block
        let id = SpriteId::SettingButton;
        let setting_offset_x = offset_x + (width - SETTING_BLOCK_WIDTH)/2.0;
        assets.sprites.draw(canvas, id, setting_offset_x, offset_y, SETTING_BLOCK_WIDTH);

        // Flag Block
        let id = SpriteId::FlagBlock;
        let flag_offset_x = offset_x + width - FLAG_BLOCK_WIDTH;
        assets.sprites.draw(canvas, id, flag_offset_x, offset_y, FLAG_BLOCK_WIDTH);

        let flags_text = Text::new(
            TextFragment::new(format!("{}", flags_left))
                .font(DEFAULT_FONT)
                .scale(36.0)
                .color(Color::WHITE),
        );
        canvas.draw(
            &flags_text,
            DrawParam::default().dest(Vec2::new(flag_offset_x + 80.0, offset_y + 15.0)),
        );


        Ok(())
    }

    /* ================= OVERLAY ================= */
    pub fn draw_overlay(
        &self,
        canvas: &mut Canvas,
        ctx: &mut Context,
        assets: &mut Assets,
        width: f32,
        height: f32,
        screen: &Screen,
    ) -> GameResult<()> {
        let overlay = Mesh::new_rectangle(
            ctx,
            DrawMode::fill(),
            Rect::new(0.0, 0.0, width, height),
            Color::new(0.0, 0.0, 0.0, 0.6),
        )?;
        canvas.draw(&overlay, DrawParam::default());

        match screen {
            Screen::Setting => {
                let offset_x = (WINDOW_WIDTH - SETTING_DIALOG_WITDH - 8.0)/2.0;
                let offset_y = (WINDOW_HEIGHT - SETTING_DIALOG_HEIGHT - 8.0)/2.0;
                self.draw_setting_dialog(
                    canvas, 
                    ctx, 
                    assets, 
                    offset_x, 
                    offset_y, 
                    SETTING_DIALOG_WITDH
                )?;
            },
            Screen::Start => {
                let offset_x = (WINDOW_WIDTH - DIALOG_WITDH - 8.0)/2.0;
                let offset_y = (WINDOW_HEIGHT - DIALOG_HEIGHT - 8.0)/2.0;
                self.draw_dialog(
                    canvas, 
                    ctx, 
                    assets,
                    offset_x, 
                    offset_y,
                    "WELCOME",
                    DIALOG_WITDH
                )?;
            },
            Screen::GameOver => {
                let offset_x = (WINDOW_WIDTH - DIALOG_WITDH - 8.0)/2.0;
                let offset_y = (WINDOW_HEIGHT - DIALOG_HEIGHT - 8.0)/2.0;
                self.draw_dialog(
                    canvas, 
                    ctx, 
                    assets,
                    offset_x, 
                    offset_y,
                    "GAME OVER",
                    DIALOG_WITDH
                )?;
            },
            Screen::Win => {
                let offset_x = (WINDOW_WIDTH - DIALOG_WITDH - 8.0)/2.0;
                let offset_y = (WINDOW_HEIGHT - DIALOG_HEIGHT - 8.0)/2.0;
                self.draw_dialog(
                    canvas, 
                    ctx, 
                    assets,
                    offset_x, 
                    offset_y,
                    "YOU WIN",
                    DIALOG_WITDH
                )?;
            },
            _ => return Ok(()),
        };

        Ok(())
    }

    pub fn draw_dialog(
        &self,
        canvas: &mut Canvas,
        ctx: &mut Context,
        assets: &mut Assets,
        offset_x: f32,
        offset_y: f32,
        s: &str,
        width: f32,
    ) -> GameResult<()> {
        let id = SpriteId::Dialog;
        assets.sprites.draw(canvas, id, offset_x, offset_y, width);

        let central_x = WINDOW_WIDTH/2.0;
        self.draw_centered_text_colored(
            canvas, 
            ctx, 
            s,
            central_x - 9.0,
            offset_y + 60.0,
            36.0,
            Color::BLACK
        )?;
        Ok(())
    }

    pub fn draw_setting_dialog(
        &self,
        canvas: &mut Canvas,
        ctx: &mut Context,
        assets: &mut Assets,
        offset_x: f32,
        offset_y: f32,
        width: f32,
    ) -> GameResult<()> {
        let id = SpriteId::DifficultyDialog;
        assets.sprites.draw(canvas, id, offset_x, offset_y, width);

        let central_x = WINDOW_WIDTH/2.0;
        self.draw_centered_text_colored(
            canvas, 
            ctx, 
            "DIFFICULTY",
            central_x - 9.0, 
            offset_y + 60.0, 
            36.0, 
            Color::BLACK
        )?;
        Ok(())
    }

    pub fn button(
        &self,
        canvas: &mut Canvas,
        ctx: &mut Context,
        rect: Rect,
        label: &str,
        input: &UiInput,
    ) -> GameResult<bool> {
        let hovered = rect.contains(input.mouse_pos);

        let bg = if hovered {
            Color::from_rgba(255, 255, 255, 100)
        } else {
            Color::from_rgba(255, 255, 255, 0)
        };

        let mesh = Mesh::new_rectangle(ctx, DrawMode::fill(), rect, bg).unwrap();
        canvas.draw(&mesh, DrawParam::default());

        self.draw_centered_text_colored(
            canvas, 
            ctx, 
            label, 
            rect.x + rect.w/2.0, 
            rect.y + rect.h/2.0, 
            36.0, 
            Color::WHITE,
        )?;

        Ok(hovered && input.mouse_clicked)
    }

    pub fn draw_difficulty_ui(
        &self,
        canvas: &mut Canvas,
        ctx: &mut Context,
        input: &UiInput,
        current: Difficulty,
    ) -> Option<Difficulty> {
        let dialog_x = (WINDOW_WIDTH - SETTING_DIALOG_WITDH - 8.0)/2.0;
        let dialog_y = (WINDOW_HEIGHT - SETTING_DIALOG_HEIGHT - 8.0)/2.0;
        let base_x = dialog_x + 13.0*3.0;
        let y = dialog_y + 34.0*3.0;
        let w = 60.0*3.0;
        let h = 18.0*3.0;
        let gap = 10.0*3.0;

        let diffs = [
            Difficulty::Easy,
            Difficulty::Medium,
            Difficulty::Hard,
        ];

        for (i, diff) in diffs.iter().enumerate() {
            let rect = Rect::new(
                base_x,
                y + i as f32 * (h + gap),
                w,
                h,
            );

            let label = match diff {
                Difficulty::Easy => "EASY",
                Difficulty::Medium => "MEDIUM",
                Difficulty::Hard => "HARD",
            };

            if self.button(canvas, ctx, rect, label, input).ok()? {
                return Some(*diff);
            }

            // highlight current
            if *diff == current {
                let border = Mesh::new_rectangle(
                    ctx,
                    DrawMode::stroke(3.0),
                    rect,
                    Color::YELLOW,
                ).unwrap();
                canvas.draw(&border, DrawParam::default());
            }
        }

        None
    }

    /* ================= HELPERS ================= */
    // x, y sẽ là điểm chính giữa của dòng chữ
    fn draw_centered_text_colored(
        &self,
        canvas: &mut Canvas,
        ctx: &mut Context,
        s: &str,
        x: f32,
        y: f32,
        scale: f32,
        color: Color,
    ) -> GameResult<()> {
        let text = Text::new(
            TextFragment::new(s)
                .font(DEFAULT_FONT)
                .scale(scale)
                .color(color),
        );

        let dim = text.measure(&ctx.gfx)?;
        let tx = x - (dim.x / 2.0);
        let ty = y - (dim.y / 2.0);

        canvas.draw(&text, DrawParam::default().dest(Vec2::new(tx, ty)));
        Ok(())
    }

}
