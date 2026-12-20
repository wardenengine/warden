//game
use anyhow::Result;

mod app;
use crate::{app::window_start, math::transform::test};
mod engine;
mod game;
mod graphics;
mod math;
mod scene;
fn main() -> Result<()> {
    test();

    window_start()
}
