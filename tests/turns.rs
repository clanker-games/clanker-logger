//! The truck and the tractor seen from a corner as they turn (D112): between
//! one facing and the next for `CORNER_STEPS`, through two corners half round,
//! with its shadow the same picture, a load on the bed still seen, and the
//! turn itself, its box and the way it drives, done in one step as ever.

use crate::common;

use common::{DOWN, LEFT, RIGHT, UP, draw_list, hold, index_of, world_at};
use engine::prelude::*;
use logger::turns::{self, CORNER_STEPS, Corner, Turn};
use logger::truck_trailer::TRUCK_TRAILER_TAG;
use logger::{Facing, World, tractor, truck};

/// The sprite tagged `kind:0`: its name, its frame and whether it is flipped.
fn shown(world: &World, kind: &str) -> (&'static str, u32, bool) {
    let list = draw_list(world);
    match list.commands()[index_of(&list, kind, 0)].op {
        Op::Sprite { name, frame, flip_x, .. } => (name, frame, flip_x),
        _ => panic!("{kind} is a sprite"),
    }
}

#[test]
fn a_quarter_round_passes_one_corner_and_half_round_two() {
    let at = |from, to, age| turns::corner(Turn { from, to, age });
    let corner = |right, coming| Some(Corner { right, coming });
    for (from, to, seen) in [
        (Facing::Right, Facing::Down, corner(true, true)),
        (Facing::Down, Facing::Left, corner(false, true)),
        (Facing::Left, Facing::Up, corner(false, false)),
        (Facing::Up, Facing::Right, corner(true, false)),
    ] {
        assert_eq!(at(from, to, 0), seen);
        assert_eq!(at(to, from, CORNER_STEPS - 1), seen, "the same corner back");
        assert_eq!(at(from, to, CORNER_STEPS), None);
        assert_eq!(at(from, from, 0), None, "straight on");
    }
    assert_eq!(at(Facing::Right, Facing::Left, 0), corner(true, true));
    assert_eq!(at(Facing::Right, Facing::Left, CORNER_STEPS), corner(false, true));
    assert_eq!(at(Facing::Right, Facing::Left, 2 * CORNER_STEPS), None);
    assert_eq!(at(Facing::Up, Facing::Down, 0), corner(true, false));
    assert_eq!(at(Facing::Up, Facing::Down, CORNER_STEPS), corner(true, true));
}

#[test]
fn a_vehicle_turning_is_seen_from_each_corner_and_then_square() {
    for (start, sprite, body, shadow) in [
        ("driving", "truck_turn", truck::TRUCK_TAG, truck::TRUCK_SHADOW_TAG),
        ("tractor", "tractor_turn", tractor::TRACTOR_TAG, tractor::TRACTOR_SHADOW_TAG),
    ] {
        let mut world = world_at(start);
        // The tractor starts among trees: it turns in the yard, where the truck does.
        if let Some(tractor) = world.tractor.as_mut() {
            tractor.at = world_at("driving").truck.expect("a truck").at;
        }
        hold(&mut world, RIGHT, 1);
        for (input, going, flip) in [(DOWN, 0, false), (LEFT, 0, true), (UP, 1, true), (RIGHT, 1, false)] {
            hold(&mut world, input, 1);
            for step in 0..CORNER_STEPS {
                let (name, frame, flipped) = shown(&world, body);
                assert_eq!((name, frame % 2, flipped), (sprite, going, flip), "{start}, step {step}");
                assert_eq!(shown(&world, shadow), (name, frame, flipped), "its shadow the same picture");
                hold(&mut world, input, 1);
            }
            assert_ne!(shown(&world, body).0, sprite, "{start} square again");
            hold(&mut world, input, 8);
        }
    }
}

#[test]
fn a_loaded_truck_turns_with_its_logs_and_stands_square_once_left() {
    let mut world = world_at("driving");
    let load = world_at("truck_loaded").truck.expect("a truck").load;
    world.truck.as_mut().expect("the truck driven").load = load;
    hold(&mut world, RIGHT, 1);
    hold(&mut world, DOWN, 1);
    assert_eq!(shown(&world, truck::TRUCK_TAG), ("truck_turn", 2, false), "its logs on the bed");
    assert_eq!(world.truck.as_ref().unwrap().facing, Facing::Down, "the rules' turn is done at once");
    let parked = world_at("truck_loaded");
    assert_eq!(parked.fx.turns, [None, None], "nobody at the wheel");
}

#[test]
fn the_trucks_small_trailer_is_seen_from_a_corner_while_it_is_pulled_at_a_slant() {
    let side = |way: Vec2| turns::pulled(vec2(100.0, 100.0), vec2(100.0, 100.0) + way);
    assert_eq!(side(vec2(24.0, 0.0)), None);
    assert_eq!(side(vec2(3.0, -24.0)), None, "near enough straight");
    assert_eq!(side(vec2(16.0, 16.0)), Some(Corner { right: true, coming: true }));
    assert_eq!(side(vec2(-14.0, -18.0)), Some(Corner { right: false, coming: false }));
    assert_eq!(turns::squared(Vec2::ZERO, vec2(3.0, -24.0), Facing::Right), Facing::Up);
    assert_eq!(turns::squared(Vec2::ZERO, Vec2::ZERO, Facing::Left), Facing::Left);

    let mut world = world_at("trailer_loaded");
    let seen = |world: &World| shown(world, TRUCK_TRAILER_TAG).0;
    assert_ne!(seen(&world), "truck_trailer_turn");
    let mut corners = 0;
    for _ in 0..24 {
        hold(&mut world, DOWN, 1);
        corners += u32::from(seen(&world) == "truck_trailer_turn");
    }
    assert!((3..20).contains(&corners), "{corners} steps from a corner");
    assert_ne!(seen(&world), "truck_trailer_turn", "square behind the truck again");
}
