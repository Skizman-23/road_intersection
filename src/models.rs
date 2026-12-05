
pub const WIN_SIZE: f64 = 800.0;
pub const CENTER: f64 = 400.0;
pub const LANE_W: f64 = 40.0;
pub const CAR_LEN: f64 = 30.0;
pub const GAP: f64 = 15.0;
pub const SPEED: f64 = 150.0;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Dir { North, South, East, West }

#[derive(Clone, Copy, PartialEq)]
pub enum Route { Straight, Left, Right }

impl Route {
    pub fn color(&self) -> [f32; 4] {
        match self {
            Route::Straight => [0.2, 0.5, 1.0, 1.0], // Blue
            Route::Left => [1.0, 0.85, 0.1, 1.0],    // Yellow
            Route::Right => [0.7, 0.2, 0.9, 1.0],    // Purple
        }
    }
}