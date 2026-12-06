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
// check if a new car can be spawned in the lane 
pub fn can_spawn(cars: &[Car], dir: Dir) -> bool {
    let start = Car::new(dir, Route::Straight);
    for c in cars {
        if c.origin == dir {
            let dist = if dir == Dir::North || dir == Dir::South {
                (c.y - start.y).abs() // up/down lanes: only y changes
            } else {
                (c.x - start.x).abs() // left/right lanes: only x changes
            };
            if dist < CAR_LEN + GAP {
                return false; // a car is too close to the start
            }
        }
    }
    true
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

//creat box and check if a car is inside the box 
pub fn in_intersection(cars: &[Car]) -> bool {
    let size = LANE_W + CAR_LEN / 2.0; // half size of the crossroad box
    let min = CENTER - size;
    let max = CENTER + size;
    for c in cars {
        // is the car between min and max, on both x and y?
        if c.x > min && c.x < max && c.y > min && c.y < max {
            return true; // a car is inside the box
        }
    }
    false
}