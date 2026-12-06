mod helpers;
mod models;
mod rules;

use helpers::*;
use models::*;
use piston_window::*;
use rand::Rng;
use rules::*;
#[cfg(test)]
mod tests;

fn main() {
    let mut window: PistonWindow = WindowSettings::new("Intersection", [WIN_SIZE, WIN_SIZE])
        .exit_on_esc(true)
        .build()
        .unwrap();
    let mut cars: Vec<Car> = Vec::new();
    let mut light = TrafficLight::new();

    while let Some(event) = window.next() {
        if let Some(Button::Keyboard(key)) = event.press_args() {
            let spawn_dir = match key {
                Key::Up => Some(Dir::South),
                Key::Down => Some(Dir::North),
                Key::Right => Some(Dir::West),
                Key::Left => Some(Dir::East),
                Key::R => Some(DIRS[rand::thread_rng().gen_range(0..4)]),
                _ => None,
            };
            if let Some(d) = spawn_dir {
                if can_spawn(&cars, d) {
                    let route = match rand::thread_rng().gen_range(0..3) {
                        0 => Route::Straight,
                        1 => Route::Left,
                        _ => Route::Right,
                    };
                    cars.push(Car::new(d, route));
                }
            }
        }
        //update the roads if the time has passed
        if let Some(args) = event.update_args() {
            // .min(0.05) : a slow frame can not make the cars jump
            update_world(&mut cars, &mut light, args.dt.min(0.05));
        }

        let lit = light.lit;
        window.draw_2d(&event, |c, g, _| {
            clear([0.15, 0.45, 0.15, 1.0], g);
            rectangle(
                [0.2, 0.2, 0.2, 1.0],
                [CENTER - LANE_W, 0.0, LANE_W * 2.0, WIN_SIZE],
                c.transform,
                g,
            );
            rectangle(
                [0.2, 0.2, 0.2, 1.0],
                [0.0, CENTER - LANE_W, WIN_SIZE, LANE_W * 2.0],
                c.transform,
                g,
            );
            for (d, x, y) in [
                (Dir::North, 345.0, 345.0),
                (Dir::South, 443.0, 443.0),
                (Dir::West, 345.0, 443.0),
                (Dir::East, 443.0, 345.0),
            ] {
                let color = if lit == Some(d) {
                    [0.0, 1.0, 0.0, 1.0]
                } else {
                    [1.0, 0.0, 0.0, 1.0]
                };
                rectangle(color, [x, y, 12.0, 12.0], c.transform, g);
            }
            for car in &cars {
                let (w, h) = if car.dir == Dir::North || car.dir == Dir::South {
                    (20.0, CAR_LEN)
                } else {
                    (CAR_LEN, 20.0)
                };
                //(top-left corner x, top-left corner y, width, height)
                rectangle(
                    car.route.color(),
                    [car.x - w / 2.0, car.y - h / 2.0, w, h],
                    c.transform,
                    g,
                );  
            }
        });
    }
}
