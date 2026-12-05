use crate::models::*;

pub fn max_capacity() -> usize {
    ((CENTER - LANE_W) / (CAR_LEN + GAP)).floor() as usize
}

// check if there are cars waiting in the lane, and how many
pub fn queued_cars(cars: &[Car], dir: Dir) -> usize {
    cars.iter()
        .filter(|c| c.origin == dir && !c.turned && to_line(c) >= 0.0)
        .count()
}

pub fn can_spawn(cars: &[Car], dir: Dir) -> bool {
    let start = Car::new(dir, Route::Straight);
    !cars
        .iter()
        .any(|c| c.origin == dir && (c.x - start.x).hypot(c.y - start.y) < (CAR_LEN + GAP))
}

// distance from the car to its stop line (positive = before the line)
pub fn to_line(car: &Car) -> f64 {
    let stop_north_west = CENTER - LANE_W - CAR_LEN / 2.0;
    let stop_south_east = CENTER + LANE_W + CAR_LEN / 2.0;
    match car.dir {
        Dir::North => stop_north_west - car.y,
        Dir::South => car.y - stop_south_east,
        Dir::West => stop_north_west - car.x,
        Dir::East => car.x - stop_south_east,
    }
}
// is there any car inside the crossroad box? (turned cars count too)
pub fn in_intersection(cars: &[Car]) -> bool {
    let r = LANE_W + CAR_LEN / 2.0; // same distance as the stop line
    cars.iter()
        .any(|c| (c.x - CENTER).abs() < r && (c.y - CENTER).abs() < r)
}
