# Road Intersection

A small Rust + Piston traffic simulation. Vehicles are generated on demand,
drive through the intersection, and obey the traffic light.

## Controls

| Key | Action |
| --- | --- |
| `Arrow Up` | Spawn a vehicle from the south |
| `Arrow Down` | Spawn a vehicle from the north |
| `Arrow Right` | Spawn a vehicle from the west |
| `Arrow Left` | Spawn a vehicle from the east |
| `R` | Spawn a vehicle from a random direction |
| `Esc` | End the simulation |

## Colors and routes

Every vehicle receives a random route, and its color identifies that route:

| Route | Color |
| --- | --- |
| Straight | Blue |
| Left | Yellow |
| Right | Purple |

A vehicle turns inside the intersection according to its route: a straight
vehicle continues across, a left vehicle exits to the left of its travel
direction, and a right vehicle exits to the right.

## Traffic lights

Only vehicles coming from the green direction may enter the intersection.
The green direction changes after a few seconds. A lane that reaches maximum
capacity is given priority so that traffic keeps moving.

## Run

```bash
cargo run
```
