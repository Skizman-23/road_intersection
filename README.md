# Road Intersection Simulation

A 2D traffic intersection simulation written in Rust using `piston_window` and `rand`. Vehicles spawn across four directions, follow safety-gap and stop-line rules, and are controlled by a dynamic traffic light that extends green time when a lane reaches capacity.

## Project Structure

| File | Purpose |
| :--- | :--- |
| `src/main.rs` | Window setup, keyboard controls, 2D rendering, and main loop |
| `src/models.rs` | Simulation constants, `Dir`, `Route`, and `Car` movement/turning |
| `src/helpers.rs` | Lane capacity, queue counting, spawn checks, stop-line distance, and intersection box check |
| `src/rules.rs` | Collision/stop rules (`should_stop`), `TrafficLight` controller, and `update_world` |
| `src/tests.rs` | Unit tests for congestion rules, safety gap, and traffic light safety |

## Controls

| Key | Action |
| :--- | :--- |
| `Up` | Spawn a car from `Dir::South` |
| `Down` | Spawn a car from `Dir::North` |
| `Left` | Spawn a car from `Dir::East` |
| `Right` | Spawn a car from `Dir::West` |
| `R` | Spawn a car in a random direction |
| `Esc` | Exit the simulation |

Each spawned car is assigned a random `Route`:
- **Straight** (Blue)
- **Left** (Yellow)
- **Right** (Purple)

## Traffic Rules

- **Safety Gap & Stop Line (`should_stop`)**: Cars stop before the stop line on red lights and stop before breaching `CAR_LEN + GAP` (`45.0`) behind a car ahead in the same lane.
- **Dynamic Congestion (`TrafficLight`)**:
  - `MIN_GREEN`: `1.5s` (switches early if the active lane is empty and another lane is waiting)
  - `NORMAL_GREEN`: `3.0s`
  - `FULL_GREEN`: `6.0s` (granted when `queued_cars >= max_capacity()`, which is `8`)
  - `MIN_ALL_RED`: `0.5s` (plus waiting until `in_intersection` is `false` before giving green to the next lane)

## Running and Testing

Run the simulation:

```bash
cargo run
```

Run the unit tests:

```bash
cargo test
```