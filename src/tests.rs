use crate::helpers::*;
use crate::models::*;
use crate::rules::*;

#[test]
// Test that the traffic light switches to the lane with the most cars waiting, and extends green time if the lane is full.
fn test_dynamic_congestion() {
    assert_eq!(max_capacity(), 8);

    let mut cars = Vec::new();
    for _ in 0..8 {
        cars.push(Car::new(Dir::East, Route::Straight));
    }
    cars.push(Car::new(Dir::South, Route::Straight));

    let mut light = TrafficLight::new();
    light.update(1.5, &cars); // switches to East (8 cars = full)
    assert_eq!(light.lit, Some(Dir::East));

    light.update(4.0, &cars); // still East after 4s (extended to 6s)
    assert_eq!(light.lit, Some(Dir::East));

    light.update(2.0, &cars); // switches to South at 6s
    assert_eq!(light.lit, Some(Dir::South));
}

#[test]
// Test that a car stops when it is too close to the car in front of it
fn test_safety_gap() {
    let mut car1 = Car::new(Dir::North, Route::Straight);
    car1.step(0.1); // move car1 slightly ahead of car2

    let car2 = Car::new(Dir::North, Route::Straight);
    let cars = vec![car1, car2];

    assert!(should_stop(&cars[1], 1, &cars, Some(Dir::North), 0.016));
}

#[test]
// Test that only one lane can have a green light at a time.
fn test_no_two_green_lights() {
    let mut light = TrafficLight::new();
    let mut car_in_box = Car::new(Dir::North, Route::Straight);
    car_in_box.y = CENTER;

    let mut cars = vec![car_in_box, Car::new(Dir::East, Route::Straight)];

    light.update(3.0, &cars); // car still in center -> all red
    assert_eq!(light.lit, None);

    cars.remove(0); // center is empty -> only East turns green
    light.update(0.5, &cars);
    assert_eq!(light.lit, Some(Dir::East));
}