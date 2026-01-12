// Cargo.toml
// [dependencies]
// ggez = "0.9"
// rand = "0.8"

mod game;
mod grid;
mod ui;
mod assets;
mod sprites;

use std::{env, path};
use ggez::{ContextBuilder, GameResult, conf::WindowMode, event};

use game::GameState;

const WINDOW_HEIGHT: f32 = 1000.0;
const WINDOW_WIDTH: f32 = 1800.0;

fn main() -> GameResult {
    let resource_dir = if let Ok(manifest_dir) = env::var("CARGO_MANIFEST_DIR") {
        let mut path = path::PathBuf::from(manifest_dir);
        path.push("resources");
        path
    } else {
        path::PathBuf::from("./resources")
    };

    let (mut ctx, event_loop) = ContextBuilder::new("minesweeper", "Nam")
        .add_resource_path(resource_dir)
        .window_mode(
            WindowMode::default()
            .dimensions(WINDOW_WIDTH, WINDOW_HEIGHT)
            .resizable(false)
        )
        .build()?;

    let state = GameState::new(&mut ctx)?;
    event::run(ctx, event_loop, state)
}
