use std::time::{Duration, Instant};

use ggez::glam::Vec2;
use ggez::graphics::{self, Rect};
use ggez::{
    Context, GameResult,
    event::EventHandler,
    input::mouse::MouseButton,
};

use crate::{WINDOW_HEIGHT, WINDOW_WIDTH};
use crate::grid::{Grid, RevealResult, TILE_SIZE};
use crate::ui::{DIALOG_HEIGHT, DIALOG_WITDH, SETTING_BLOCK_HEIGHT, SETTING_BLOCK_WIDTH, UI, UiAction};
use crate::assets::Assets;

pub enum Screen {
    Start,
    Playing,
    GameOver,
    Win,
    Setting,
}

#[derive(Copy, Clone, Debug, PartialEq)]
pub enum Difficulty {
    Easy,
    Medium,
    Hard,
}

pub struct DifficultyConfig {
    pub rows: usize,
    pub cols: usize,
    pub mines: usize,
}

impl Difficulty {
    pub fn config(&self) -> DifficultyConfig {
        match self {
            Difficulty::Easy => DifficultyConfig {
                rows: 9,
                cols: 9,
                mines: 10,
            },
            Difficulty::Medium => DifficultyConfig {
                rows: 16,
                cols: 16,
                mines: 40,
            },
            Difficulty::Hard => DifficultyConfig {
                rows: 16,
                cols: 30,
                mines: 99,
            },
        }
    }

}

pub struct UiInput {
    pub mouse_pos: Vec2,
    pub mouse_clicked: bool,
}

pub struct GameState {
    pub grid: Grid,
    pub screen: Screen,
    pub difficulty: Difficulty,
    pub flags_left: i32,
    pub start_time: Option<Instant>,
    pub elapsed: Duration,
    pub ui: UI,
    pub assets: Assets,
    pub hover_cell: Option<(usize, usize)>,
    pub mouse_input: UiInput,
    pub pending_action: Option<UiAction>,
}

impl GameState {
    pub fn new(ctx: &mut Context) -> GameResult<Self> {
        let dif = Difficulty::Easy;
        let cfg = dif.config();
        let mines = cfg.mines;
        Ok(Self {
            grid: Grid::new(cfg),
            screen: Screen::Start,
            difficulty: dif,
            flags_left: mines as i32,
            start_time: None,
            elapsed: Duration::ZERO,
            ui: UI::new(),
            assets: Assets::new(ctx)?,
            hover_cell: None,
            mouse_input: UiInput{
                mouse_pos: Vec2 { x: 0.0, y: 0.0 },
                mouse_clicked: false
            },
            pending_action: None,
        })
    }

    fn start_game(&mut self) {
        self.grid = Grid::new(self.difficulty.config());
        self.change_screen(Screen::Playing);
        self.flags_left = self.difficulty.config().mines as i32;
        self.start_time = Some(Instant::now());
        self.elapsed = Duration::ZERO;
    }

    fn flag_tile(&mut self, r: usize, c: usize) {
        if self.grid.cells[r][c].flagged == false {
            self.flags_left -= 1;
        } else {
            self.flags_left += 1;
        }
        self.grid.cells[r][c].flagged = !self.grid.cells[r][c].flagged;
    }

    fn change_screen(&mut self, s: Screen) {
        self.screen = s;
        self.mouse_input.mouse_clicked = false;
    }
}

impl EventHandler for GameState {
    fn update(&mut self, _ctx: &mut Context) -> GameResult {
        if let Some(action) = self.pending_action.take() {
            match action {
                UiAction::StartGame => {
                    self.start_game();
                },
                UiAction::SetDifficulty(difficulty) => {
                    self.difficulty = difficulty;
                    self.start_game();
                }
                UiAction::OpenSetting => {
                    self.change_screen(Screen::Setting);
                },
            }
        }

        let cfg = self.difficulty.config();
        let grid_width = TILE_SIZE * cfg.cols as f32;
        let grid_height = TILE_SIZE * cfg.rows as f32;
        let grid_offset_x = (WINDOW_WIDTH - grid_width) / 2.0;
        let grid_offset_y = (WINDOW_HEIGHT - grid_height) / 2.0;

        // update hover cell
        if let Screen::Playing = self.screen {
            let x = self.mouse_input.mouse_pos.x;
            let y = self.mouse_input.mouse_pos.y;

            if x > grid_offset_x && x < grid_offset_x + grid_width &&
               y > grid_offset_y && y < grid_offset_y + grid_height
            {
                let col = ((x - grid_offset_x) / TILE_SIZE) as usize;
                let row = ((y - grid_offset_y) / TILE_SIZE) as usize;

                if row < cfg.rows && col < cfg.cols {
                    self.hover_cell = Some((row, col));
                } else {
                    self.hover_cell = None;
                }
            } else {
                self.hover_cell = None;
            }
        } else {
            self.hover_cell = None;
        }

        // update time
        if let (Screen::Playing, Some(start)) = (&self.screen, self.start_time) {
            self.elapsed = start.elapsed();
        }

        Ok(())
    }

    fn draw(&mut self, ctx: &mut Context) -> GameResult {
        let mut canvas =
            graphics::Canvas::from_frame(ctx, graphics::Color::from_rgb(72, 65, 60));
        canvas.set_sampler(graphics::Sampler::nearest_clamp());

        let cfg = self.difficulty.config();
        let grid_width = TILE_SIZE * cfg.cols as f32;
        let grid_height = TILE_SIZE * cfg.rows as f32;
        let grid_offset_x = (WINDOW_WIDTH - grid_width) / 2.0;
        let grid_offset_y = (WINDOW_HEIGHT - grid_height) / 2.0;

        let top_bar_x = grid_offset_x - 9.0;
        let top_bar_y = grid_offset_y - 66.0 - 40.0;
        let top_bar_width = grid_width + 18.0;

        self.ui.draw_top_bar(
            &mut canvas,
            ctx,
            &mut self.assets,
            top_bar_x,
            top_bar_y,
            top_bar_width,
            self.flags_left,
            self.elapsed.as_secs() as u32,
        )?;

        self.grid.draw(
            &mut canvas, 
            ctx, 
            &self.assets, 
            grid_offset_x,
            grid_offset_y, 
            &self.difficulty, 
            self.hover_cell
        )?;

        match self.screen {
            Screen::Setting => {
                self.ui.draw_overlay(
                    &mut canvas,
                    ctx,
                    &mut self.assets,
                    WINDOW_WIDTH,
                    WINDOW_HEIGHT,
                    &self.screen,
                )?;

                if let Some(diff) = self.ui.draw_difficulty_ui(
                    &mut canvas, 
                    ctx, 
                    &self.mouse_input, 
                    self.difficulty
                ) {
                    self.pending_action = Some(UiAction::SetDifficulty(diff));
                }
            },
            Screen::Start | Screen::GameOver | Screen::Win => {
                self.ui.draw_overlay(
                    &mut canvas,
                    ctx,
                    &mut self.assets,
                    WINDOW_WIDTH,
                    WINDOW_HEIGHT,
                    &self.screen,
                )?;

                // Newgame Button
                let dialog_x = (WINDOW_WIDTH - DIALOG_WITDH - 8.0)/2.0;
                let dialog_y = (WINDOW_HEIGHT - DIALOG_HEIGHT - 8.0)/2.0;
                if self.ui.button(&mut canvas,
                    ctx, 
                    Rect::new(
                        dialog_x + 13.0*3.0,
                        dialog_y + 31.0*3.0, 
                        60.0*3.0, 
                        18.0*3.0,
                    ),
                    "New Game",
                    &self.mouse_input
                )? {
                    self.pending_action = Some(UiAction::StartGame);
                };
            },
            Screen::Playing => {
                // Setting Button
                if self.ui.button(&mut canvas,
                    ctx, 
                    Rect::new(
                        top_bar_x + (top_bar_width - SETTING_BLOCK_WIDTH)/2.0 + 6.0, 
                        top_bar_y + 6.0, 
                        SETTING_BLOCK_WIDTH - 12.0, 
                        SETTING_BLOCK_HEIGHT - 12.0,
                    ),
                    "", 
                    &self.mouse_input
                )? {
                    self.pending_action = Some(UiAction::OpenSetting);
                };
            },
        }

        canvas.finish(ctx)?;

        self.mouse_input.mouse_clicked = false;
        Ok(())
    }

    fn mouse_motion_event(
        &mut self,
        _ctx: &mut Context,
        x: f32,
        y: f32,
        _dx: f32,
        _dy: f32,
    ) -> GameResult {
        self.mouse_input.mouse_pos.x = x;
        self.mouse_input.mouse_pos.y = y;
        Ok(())
    }

    fn mouse_button_down_event(
        &mut self,
        _ctx: &mut Context,
        button: MouseButton,
        x: f32,
        y: f32,
    ) -> GameResult<()> {
        match button {
            MouseButton::Left => {
                self.mouse_input.mouse_clicked = true;
            }
            _ => {}
        }
        match self.screen {
            Screen::Start| Screen::GameOver | Screen::Win | Screen::Setting => {
            }
            Screen::Playing => {
                let cfg = self.difficulty.config();
                let grid_width = TILE_SIZE * cfg.cols as f32;
                let grid_height = TILE_SIZE * cfg.rows as f32;
                let grid_offset_x = (WINDOW_WIDTH - grid_width) / 2.0;
                let grid_offset_y = (WINDOW_HEIGHT - grid_height) / 2.0;

                if  x > grid_offset_x && x < grid_offset_x + grid_width &&
                    y > grid_offset_y && y < grid_offset_y + grid_height 
                {
                    let c = ((x - grid_offset_x) / TILE_SIZE) as usize;
                    let r = ((y - grid_offset_y) / TILE_SIZE) as usize;

                    if r < cfg.rows && c < cfg.cols {
                        match button {
                            MouseButton::Left => {
                                match self.grid.reveal(r, c) {
                                    RevealResult::RevealedMine => {
                                        self.grid.reveal_all_mine();
                                        self.change_screen(Screen::GameOver);
                                    }
                                    RevealResult::RevealedSafe => {
                                        if self.grid.check_win() {
                                            self.change_screen(Screen::Win);
                                        }
                                    }
                                    RevealResult::NoChange => {}
                                }
                            }
                            MouseButton::Right => {
                                self.flag_tile(r, c);
                            }
                            _ => {}
                        }
                    }
                }
            }
        }

        Ok(())
    }

}