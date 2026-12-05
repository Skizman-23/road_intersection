use crate::helpers::*;
use crate::models::*;

pub const DIRS: [Dir; 4] = [Dir::North, Dir::East, Dir::South, Dir::West];

const MIN_GREEN: f64 = 1.5; // a green is never shorter than this
const NORMAL_GREEN: f64 = 3.0; // normal green time
const MAX_GREEN: f64 = 8.0; // a green is never longer than this (if someone waits)
const MIN_ALL_RED: f64 = 0.5; // all lights stay red at least this long between two greens

pub fn should_stop(car: &Car, idx: usize, all: &[Car], green: Option<Dir>, dt: f64) -> bool {
    let d = to_line(car);
    if !car.turned && green != Some(car.dir) && d >= 0.0 && d < SPEED * dt + 0.01 {
        return true;
    }

    // car in front (same lane): stop one step BEFORE the safe distance is lost
    all.iter().enumerate().any(|(j, other)| {
        let ahead = match car.dir {
            Dir::North => other.y > car.y,
            Dir::South => other.y < car.y,
            Dir::West  => other.x > car.x,
            Dir::East  => other.x < car.x,
        };
        let same_lane = match car.dir {
            Dir::North | Dir::South => (car.x - other.x).abs() < LANE_W / 2.0,
            Dir::East | Dir::West => (car.y - other.y).abs() < LANE_W / 2.0,
        };
        idx != j && ahead && same_lane && (car.x - other.x).hypot(car.y - other.y) < (CAR_LEN + GAP) + SPEED * dt
    })
}
