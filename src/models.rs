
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

#[derive(Clone)]
pub struct Car {
    pub x: f64,
    pub y: f64,
    pub origin: Dir,
    pub dir: Dir,
    pub route: Route,
    pub turned: bool,
}

impl Car {
    pub fn new(dir: Dir, route: Route) -> Self {
        let (x, y) = match dir {
            Dir::North => (CENTER - LANE_W / 2.0, 10.0),
            Dir::South => (CENTER + LANE_W / 2.0, WIN_SIZE - 10.0),
            Dir::West  => (10.0, CENTER + LANE_W / 2.0),
            Dir::East  => (WIN_SIZE - 10.0, CENTER - LANE_W / 2.0),
        };
        Self { x, y, origin: dir, dir, route, turned: false }
    }

    pub fn step(&mut self, dt: f64) {
        match self.dir {
            Dir::North => self.y += SPEED * dt,
            Dir::South => self.y -= SPEED * dt,
            Dir::West  => self.x += SPEED * dt,
            Dir::East  => self.x -= SPEED * dt,
        }
        if !self.turned {
            let turn = match (self.dir, self.route) {
                (Dir::North, Route::Right) => self.y >= CENTER - LANE_W / 2.0,
                (Dir::North, Route::Left)  => self.y >= CENTER + LANE_W / 2.0,
                (Dir::South, Route::Right) => self.y <= CENTER + LANE_W / 2.0,
                (Dir::South, Route::Left)  => self.y <= CENTER - LANE_W / 2.0,
                (Dir::West, Route::Right)  => self.x >= CENTER - LANE_W / 2.0,
                (Dir::West, Route::Left)   => self.x >= CENTER + LANE_W / 2.0,
                (Dir::East, Route::Right)  => self.x <= CENTER + LANE_W / 2.0,
                (Dir::East, Route::Left)   => self.x <= CENTER - LANE_W / 2.0,
                _ => false,
            };
            if turn {
                self.turned = true;
                self.dir = match (self.dir, self.route) {
                    (Dir::North, Route::Right) | (Dir::South, Route::Left) => Dir::East,
                    (Dir::North, Route::Left)  | (Dir::South, Route::Right) => Dir::West,
                    (Dir::West, Route::Right)  | (Dir::East, Route::Left) => Dir::North,
                    (Dir::West, Route::Left)   | (Dir::East, Route::Right) => Dir::South,
                    _ => self.dir,
                };
            }
        }
    }
}