use crate::helpers::*;
use crate::models::*;

pub const DIRS: [Dir; 4] = [Dir::North, Dir::East, Dir::South, Dir::West];

const MIN_GREEN: f64 = 1.5; // a green is never shorter than this
const NORMAL_GREEN: f64 = 3.0; // green time of a lane that is not full
const FULL_GREEN: f64 = 6.0; // green time of a FULL lane 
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
pub struct TrafficLight {
    green: Dir,
    timer: f64,
    green_time: f64,      // how long this green should last (decided when the green starts)
    pending: bool,        // true = we decided to switch, waiting for the crossroad to empty
    red_time: f64,        // how long all lights are red in this switch
    pub lit: Option<Dir>, // the lane that is green now (None = all red)
}

impl TrafficLight {
    pub fn new() -> Self {
        Self { green: Dir::North, timer: 0.0, green_time: NORMAL_GREEN, pending: false, red_time: 0.0, lit: Some(Dir::North) }
    }

    pub fn update(&mut self, dt: f64, cars: &[Car]) {
        self.timer += dt;
        if !self.pending {
            let others_waiting = DIRS.iter().any(|&d| d != self.green && queued_cars(cars, d) > 0);
            let green_empty = queued_cars(cars, self.green) == 0;

            if others_waiting && (self.timer >= self.green_time || (green_empty && self.timer >= MIN_GREEN)) {
                self.pending = true; // the decision is kept until the switch is done (no flicker)
            }
        }

        // 2. when the crossroad is empty (and all red was long enough), give green to the next lane
        if self.pending {
            self.red_time += dt;
        }
        if self.pending && self.red_time >= MIN_ALL_RED && !in_intersection(cars) {
            // next lane (in order) that has cars
            let i = DIRS.iter().position(|&d| d == self.green).unwrap();
            let order: Vec<Dir> = (1..4).map(|k| DIRS[(i + k) % 4]).collect();
            self.green = order.iter().copied()
                .find(|&d| queued_cars(cars, d) > 0)
                .unwrap_or(order[0]);
            // a FULL lane gets a longer green than a lane with only a few cars
            self.green_time = if queued_cars(cars, self.green) >= max_capacity() { FULL_GREEN } else { NORMAL_GREEN };
            self.timer = 0.0;
            self.red_time = 0.0;
            self.pending = false;
        }

        self.lit = if self.pending { None } else { Some(self.green) };
    }
}

// one step of the whole simulation
pub fn update_world(cars: &mut Vec<Car>, light: &mut TrafficLight, dt: f64) {
    light.update(dt, cars);
    let snap = cars.clone();
    for (i, car) in cars.iter_mut().enumerate() {
        if !should_stop(car, i, &snap, light.lit, dt) {
            car.step(dt);
        }
    }
    cars.retain(|c| c.x > -30.0 && c.x < WIN_SIZE + 30.0 && c.y > -30.0 && c.y < WIN_SIZE + 30.0);
}