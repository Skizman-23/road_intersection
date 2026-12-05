
mod models;
mod rules;

use models::*;
use piston_window::*;
use rand::Rng;
use rules::*;

fn main() {
    let mut window: PistonWindow = WindowSettings::new("Intersection", [WIN_SIZE, WIN_SIZE])
        .exit_on_esc(true)
        .build()
        .unwrap();
}
