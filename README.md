# Road Intersection Simulation

A 2D traffic intersection simulation written in Rust using `piston_window` and `rand`. Vehicles spawn on four approaches (`North`, `South`, `East`, `West`), choose a route (`Straight`, `Left`, or `Right`), keep a safe distance from each other, and cross a signalized intersection.

## Project Structure

```text
road_intersection/
├── Cargo.toml
└── src/
    ├── main.rs     # Window setup, keyboard input, and 2D rendering loop
    ├── models.rs   # Simulation constants, Dir, Route, and Car movement/turning logic
    ├── helpers.rs  # Lane capacity, queue counting, spawn check, stop-line & intersection checks
    └── rules.rs    # Stopping rules, TrafficLight, and one simulation step
```

## Controls

| Key     | Action                                             |
| ------- | -------------------------------------------------- |
| `Up`    | Spawn a car coming from the `South` (heading up)   |
| `Down`  | Spawn a car coming from the `North` (heading down) |
| `Right` | Spawn a car coming from the `West` (heading right) |
| `Left`  | Spawn a car coming from the `East` (heading left)  |
| `R`     | Spawn a car from a random direction                |
| `Esc`   | Exit the simulation window                         |

Every new car gets a random route.

## Route Colors

- **Blue (`Route::Straight`)**: Goes straight through the intersection.
- **Yellow (`Route::Left`)**: Turns left.
- **Purple (`Route::Right`)**: Turns right.

A car never changes its route.

## Traffic Light & Movement Rules

- **Signal Timing (`src/rules.rs`)**:
  - `MIN_GREEN` (`1.5s`): Minimum green time before the light can switch.
  - `NORMAL_GREEN` (`3.0s`): Normal green time when the green lane is not full.
  - `MAX_GREEN` (`8.0s`): Maximum green time when another lane is waiting.
  - `MIN_ALL_RED` (`0.5s`): Minimum time with all lights red between two greens.
- **One lane at a time**: Only one lane is green, so cars from different sides never cross each other. When a switch starts, all lights go red and nobody new enters until the intersection is empty. The switch decision is kept until it is done, so the lights do not blink.
- **Next Green Lane**: The controller checks the lanes in order (`North -> East -> South -> West`) starting after the current green lane, and gives green to the first lane with `queued_cars > 0`. This way a lane with only one car is never forgotten, even when other lanes are full.
- **Lane Capacity**: `floor(lane_length / (CAR_LEN + GAP))` = `floor(360 / 45)` = `8` cars. If another lane is full, the light switches after `MIN_GREEN`.
- **Spacing & Collision Prevention**:
  - Cars stop before the stop line on red when `to_line(car)` is within `SPEED * dt + 0.01`.
  - A car stays at least `CAR_LEN + GAP` (`45.0` px) behind the car in front, plus one step `SPEED * dt`.
  - A new car is created only if the start of its lane is free (`CAR_LEN + GAP`), so holding or spamming a key cannot create cars too close together.
  - Delta time `dt` is clamped with `.min(0.05)` in `main.rs` to prevent big jumps on slow frames.
  - Cars past `-30.0` or `WIN_SIZE + 30.0` on `x` or `y` are removed.

## Running the Project

From the `road_intersection` directory:

```bash
cargo run
```
