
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