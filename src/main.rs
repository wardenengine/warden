//game
use anyhow::Result;

mod app;
use crate::app::window_start;
mod engine;
mod game;
mod graphics;
mod math;
mod scene;
fn main() -> Result<()> {
    window_start()
}
