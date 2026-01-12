use ggez::graphics;
use ggez::{Context, GameResult, graphics::Canvas};
use rand::Rng;

use crate::assets::Assets;
use crate::game::{Difficulty, DifficultyConfig};
use crate::sprites::SpriteId;

pub const TILE_SIZE: f32 = 48.0;

#[derive(Clone, Copy)]
pub struct Cell {
    pub mine: bool,
    pub revealed: bool,
    pub flagged: bool,
    pub adj: u8,
}

impl Cell {
    pub fn new() -> Self {
        Self { 
            mine: false, 
            revealed: false, 
            flagged: false, 
            adj: 0
        }
    }
}

pub enum RevealResult {
    NoChange,
    RevealedSafe,
    RevealedMine,
}

pub struct Grid {
    pub rows: usize,
    pub cols: usize,
    pub mines: usize,

    pub cells: Vec<Vec<Cell>>,
    pub mines_placed: bool,
}

impl Grid {
    pub fn new(cfg: DifficultyConfig) -> Self {
        let (cols, rows, mines) = (cfg.cols, cfg.rows, cfg.mines);
        let cells = vec![
            vec![
                Cell::new();
                cols
            ];
            rows
        ];

        Self {
            rows,
            cols,
            mines,
            cells,
            mines_placed: false,
        }
    }


    fn place_mines(&mut self, safe_r: usize, safe_c: usize) {
        let mut rng = rand::rng();
        let mut placed = 0;

        while placed < self.mines {
            let r = rng.random_range(0..self.rows);
            let c = rng.random_range(0..self.cols);

            // ô đầu tiên luôn không có bom xung quanh
            if (r as i32 - safe_r as i32).abs() <= 1 &&
               (c as i32 - safe_c as i32).abs() <= 1 {
                continue;
            }

            if !self.cells[r][c].mine {
                self.cells[r][c].mine = true;
                placed += 1;
            }
        }
    }

    fn compute_adj(&mut self) {
        for r in 0..self.rows {
            for c in 0..self.cols {
                if self.cells[r][c].mine {
                    continue;
                }

                let mut count = 0;
                for dr in -1..=1 {
                    for dc in -1..=1 {
                        let nr = r as i32 + dr;
                        let nc = c as i32 + dc;
                        if nr >= 0 && nr < self.rows as i32 &&
                           nc >= 0 && nc < self.cols as i32 &&
                           self.cells[nr as usize][nc as usize].mine {
                            count += 1;
                        }
                    }
                }
                self.cells[r][c].adj = count;
            }
        }
    }

    pub fn reveal(&mut self, r: usize, c: usize) -> RevealResult {
        if self.cells[r][c].revealed || self.cells[r][c].flagged {
            return RevealResult::NoChange;
        }

        if !self.mines_placed {
            self.place_mines(r, c);
            self.compute_adj();
            self.mines_placed = true;
        }

        if self.cells[r][c].mine {
            self.cells[r][c].revealed = true;
            return RevealResult::RevealedMine;
        }

        self.flood_reveal(r, c);
        RevealResult::RevealedSafe
    }

    fn flood_reveal(&mut self, r: usize, c: usize) {
        if self.cells[r][c].revealed {
            return;
        }

        self.cells[r][c].revealed = true;

        if self.cells[r][c].adj != 0 {
            return;
        }

        for dr in -1..=1 {
            for dc in -1..=1 {
                let nr = r as i32 + dr;
                let nc = c as i32 + dc;
                if nr >= 0 && nr < self.rows as i32 &&
                   nc >= 0 && nc < self.cols as i32 {
                    self.flood_reveal(nr as usize, nc as usize);
                }
            }
        }
    }

    pub fn reveal_all_mine(&mut self) {
        for r in 0..self.rows {
            for c in 0..self.cols {
                if self.cells[r][c].mine {
                    self.cells[r][c].revealed = true;
                }
            }
        }
    }

    pub fn check_win(&self) -> bool {
        for r in 0..self.rows {
            for c in 0..self.cols {
                let cell = self.cells[r][c];
                if !cell.mine && !cell.revealed {
                    return false;
                }
            }
        }
        true
    }

    pub fn draw(
        &self,
        canvas: &mut Canvas,
        ctx: &mut Context,
        assets: &Assets,
        offset_x: f32,
        offset_y: f32,
        difficulty: &Difficulty,
        hover: Option<(usize, usize)>
    ) -> GameResult<()> {
        // Nên chuyển ra chỗ khác
        // Draw Grid Border
        const BORDER_WIDTH: f32 = 4.0 * 3.0;
        let width: f32 = BORDER_WIDTH*2.0 + self.cols as f32*TILE_SIZE;

        let border_offset_x = offset_x - BORDER_WIDTH;
        let border_offset_y = offset_y - BORDER_WIDTH;

        
        let border_id = match difficulty {
            Difficulty::Easy => SpriteId::GridBorderSmall,
            Difficulty::Medium => SpriteId::GridBorderMedium,
            Difficulty::Hard => SpriteId::GridBorderLarge,
        };

        assets.sprites.draw(canvas, border_id, border_offset_x, border_offset_y, width);
        // Draw Grid
        for r in 0..self.rows {
            for c in 0..self.cols {
                let x = offset_x + c as f32 * TILE_SIZE;
                let y = offset_y + r as f32 * TILE_SIZE;
                
                let sprite = if self.cells[r][c].revealed {
                    if self.cells[r][c].mine {
                        SpriteId::Mine
                    } else {
                        if self.cells[r][c].adj == 1 {
                            SpriteId::TileOne
                        } else if self.cells[r][c].adj == 2 {
                            SpriteId::TileTwo
                        } else if self.cells[r][c].adj == 3 {
                            SpriteId::TileThree
                        } else if self.cells[r][c].adj == 4 {
                            SpriteId::TileFour
                        } else if self.cells[r][c].adj == 5 {
                            SpriteId::TileFive
                        } else if self.cells[r][c].adj == 6 {
                            SpriteId::TileSix
                        } else if self.cells[r][c].adj == 7 {
                            SpriteId::TileSeven
                        } else if self.cells[r][c].adj == 8 {
                            SpriteId::TileEight
                        } else {
                            SpriteId::TileOpen
                        }
                    }
                } else if self.cells[r][c].flagged {
                    SpriteId::Flag
                } else {
                    SpriteId::TileClosed
                };
            
                assets.sprites.draw(canvas, sprite, x, y, TILE_SIZE);
            }
        }

        // Highlight hover cell
        if let Some((hr, hc)) = hover {
            let cell = &self.cells[hr][hc];
            
            if !cell.revealed {
                let rect = graphics::Rect::new(
                    offset_x + hc as f32 * TILE_SIZE,
                    offset_y + hr as f32 * TILE_SIZE,
                    TILE_SIZE,
                    TILE_SIZE,
                );
            
                let highlight = graphics::Mesh::new_rectangle(
                    ctx,
                    graphics::DrawMode::fill(),
                    rect,
                    graphics::Color::new(1.0, 1.0, 1.0, 0.25), // trắng trong suốt
                )?;
            
                canvas.draw(&highlight, graphics::DrawParam::default());
            }
        }


        Ok(())
    }
}
