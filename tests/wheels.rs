//! The vehicles' wheels turning as they roll (D82): every view's sprite of
//! them on the tires of its body, drawn right over the body with its origin
//! and flip, the frame turning one way as the vehicle drives and the other
//! way back, never seeming to run backward, and still while it stands: the
//! truck, its small trailer, the tractor, the log trailer's bunks, and the
//! truck in town.

use crate::common;

use common::{DOWN, LEFT, RIGHT, UP, draw_list, hold, index_of, world_at};
use engine::prelude::*;
use logger::wheels::{self, Spin, WHEELS_TAG};
use logger::{Facing, World, tractor, trailer, truck, truck_trailer};

const INK: Color = Color::hex(0x1a1c2c);

/// The wheels' sprite command tagged `id`: its name, frame, place and flip.
fn spun(world: &World, id: u32) -> (&'static str, u32, Vec2, bool) {
    let list = draw_list(world);
    let at = index_of(&list, WHEELS_TAG, id);
    match list.commands()[at].op {
        Op::Sprite { name, frame, pos, flip_x, .. } => (name, frame, pos, flip_x),
        _ => panic!("the wheels are a sprite"),
    }
}

/// The body's sprite command, the first tagged `kind:id`.
fn body(world: &World, kind: &str, id: u32) -> (usize, Vec2, bool) {
    let list = draw_list(world);
    let at = index_of(&list, kind, id);
    match list.commands()[at].op {
        Op::Sprite { pos, flip_x, .. } => (at, pos, flip_x),
        _ => panic!("the body is a sprite"),
    }
}

/// The frames of wheels `id` over `steps` steps holding `input`, the first
/// before any.
fn frames(world: &mut World, input: Input, steps: u32, id: u32) -> Vec<u32> {
    let mut seen = vec![spun(world, id).1];
    for _ in 0..steps {
        hold(world, input, 1);
        seen.push(spun(world, id).1);
    }
    seen
}

/// Each frame one on from the last or the same, by `of` frames round, or one
/// back with `back`: turning one way, never the other, and turning.
fn turns(seen: &[u32], of: u32, back: bool) -> bool {
    let next = |f: u32| if back { (f + of - 1) % of } else { (f + 1) % of };
    seen.windows(2).all(|w| w[1] == w[0] || w[1] == next(w[0])) && seen.windows(2).any(|w| w[1] != w[0])
}

fn turns_on(seen: &[u32], of: u32) -> bool {
    turns(seen, of, false)
}

#[test]
fn every_view_s_wheels_lie_on_the_tires_of_its_body() {
    let assets = engine::assets::Assets::of::<World>().expect("the assets load");
    let mut views: Vec<(Spin, &str, usize)> = Vec::new();
    for facing in Facing::ALL {
        for spin in wheels::truck(facing) {
            views.push((*spin, truck::sprite(facing), 0));
        }
        for spin in wheels::truck_trailer(facing) {
            views.push((*spin, truck_trailer::sprite(facing), 0));
        }
        for spin in wheels::tractor(facing) {
            views.push((*spin, tractor::sprite(facing), 0));
        }
    }
    let bunk = Spin { sprite: "bunk_wheels", frames: 3, step: 2 };
    views.push((bunk, "bunk", 0));
    for (spin, body_name, body_frame) in views {
        let wheels = assets.sprite(spin.sprite).unwrap_or_else(|| panic!("no sprite {}", spin.sprite));
        let body = assets.sprite(body_name).unwrap();
        let count = if spin.sprite == "bunk_wheels" { 6 } else { spin.frames as usize };
        assert_eq!(wheels.frame_count(), count, "{}'s frames", spin.sprite);
        let ((wx, wy), (bx, by)) = (wheels.origin(), body.origin());
        for frame in 0..count {
            let on = if spin.sprite == "bunk_wheels" { frame / 3 } else { body_frame };
            let mut lit = 0;
            for y in 0..wheels.height() {
                for x in 0..wheels.width() {
                    if wheels.pixel(frame, x, y).a == 0 {
                        continue;
                    }
                    lit += 1;
                    let (sx, sy) = (x as i32 - wx + bx, y as i32 - wy + by);
                    let under = (sx >= 0 && sy >= 0 && (sx as u32) < body.width() && (sy as u32) < body.height())
                        .then(|| body.pixel(on, sx as u32, sy as u32));
                    assert_eq!(under, Some(INK), "{} frame {frame}'s {x},{y} off {body_name}'s tires", spin.sprite);
                }
            }
            assert!(lit > 0, "{} frame {frame} shows nothing", spin.sprite);
        }
    }
}

#[test]
fn the_truck_s_wheels_turn_as_it_drives_and_stand_still_with_it() {
    let mut world = world_at("driving");
    let (at, pos, flip) = body(&world, truck::TRUCK_TAG, 0);
    let list = draw_list(&world);
    assert_eq!(index_of(&list, WHEELS_TAG, wheels::TRUCK), at + 1, "right over the body");
    let (name, _, wheels_at, wheels_flip) = spun(&world, wheels::TRUCK);
    assert_eq!((wheels_at, wheels_flip), (pos, flip));
    assert_eq!(name, wheels::truck(world.truck.as_ref().unwrap().facing)[0].sprite);
    // Driving each way the wheels turn a frame a step at 2 pixels a step:
    // from the side the hub's dot clockwise facing right and, flipped,
    // the other way facing left; the lugs down the tires coming on and up
    // them going away. Standing, they stay.
    for (input, facing) in [(RIGHT, Facing::Right), (LEFT, Facing::Left), (DOWN, Facing::Down), (UP, Facing::Up)] {
        hold(&mut world, input, 12);
        assert_eq!(world.truck.as_ref().unwrap().facing, facing);
        let of = wheels::truck(facing)[0].frames;
        let seen = frames(&mut world, input, 12, wheels::TRUCK);
        assert!(turns(&seen, of, facing == Facing::Up), "{facing:?}: {seen:?}");
        assert!(seen.windows(2).all(|w| w[1] != w[0]), "{facing:?}: a frame every step at 2 pixels a step: {seen:?}");
        let (_, _, _, flip) = spun(&world, wheels::TRUCK);
        assert_eq!(flip, facing == Facing::Left);
        let still = frames(&mut world, Input::NONE, 10, wheels::TRUCK);
        assert!(still.iter().all(|&f| f == still[0]), "{facing:?} standing: {still:?}");
    }
}

#[test]
fn the_tractor_s_wheels_turn_as_it_drives() {
    let mut world = world_at("tractor");
    let (at, pos, _) = body(&world, tractor::TRACTOR_TAG, 0);
    let list = draw_list(&world);
    assert_eq!(index_of(&list, WHEELS_TAG, wheels::TRACTOR), at + 1, "right over the body");
    assert_eq!(spun(&world, wheels::TRACTOR).2, pos);
    // Its big wheel's spoke an eighth of a round each 3 pixels, the way the
    // body is flipped, as it drives left up to what stops it.
    hold(&mut world, LEFT, 1);
    let seen = frames(&mut world, LEFT, 10, wheels::TRACTOR);
    assert!(turns_on(&seen, 4), "{seen:?}");
    assert!(spun(&world, wheels::TRACTOR).3, "flipped with the body");
    // Both of a side view's wheels, each its own sprite.
    let list = draw_list(&world);
    assert_eq!(list.tagged(WHEELS_TAG).count(), 2);
}

#[test]
fn the_trailers_wheels_turn_behind_what_tows_them() {
    // The log trailer's bunks, each right over its own.
    let world = world_at("winch");
    let list = draw_list(&world);
    for (bunk, id) in [(0, wheels::BUNK_FRONT), (1, wheels::BUNK_REAR)] {
        assert_eq!(index_of(&list, WHEELS_TAG, id), index_of(&list, trailer::TRAILER_TAG, bunk) + 1);
    }
    // Driving whichever way is open, the front bunk's lugs run on, a frame
    // each 2 pixels, in the frames of the way it runs.
    let moved = [UP, DOWN, LEFT, RIGHT].into_iter().find_map(|input| {
        let mut world = world.clone();
        let from = world.trailer.as_ref().unwrap().middle();
        let seen = frames(&mut world, input, 12, wheels::BUNK_FRONT);
        let to = world.trailer.as_ref().unwrap().middle();
        (to != from).then(|| (input, world.trailer.as_ref().unwrap().facing, from, to, seen))
    });
    let (input, facing, from, to, seen) = moved.expect("the trailer drives some way");
    let first = if facing.is_across() { 0 } else { 3 };
    assert!(seen[seen.len() - 4..].iter().all(|f| (first..first + 3).contains(f)), "{facing:?}: {seen:?}");
    let back = if facing.is_across() { to.x < from.x } else { to.y < from.y };
    let tail: Vec<u32> = seen[seen.len() - 4..].iter().map(|f| f % 3).collect();
    assert!(turns(&tail, 3, back), "{input:?}, the bunk {facing:?}: {seen:?}");
    // The truck's small trailer.
    let mut world = world_at("truck_trailer");
    let (at, pos, _) = body(&world, truck_trailer::TRUCK_TRAILER_TAG, 0);
    let list = draw_list(&world);
    assert_eq!(index_of(&list, WHEELS_TAG, wheels::TRUCK_TRAILER), at + 1);
    assert_eq!(spun(&world, wheels::TRUCK_TRAILER).2, pos);
    hold(&mut world, RIGHT, 30);
    let seen = frames(&mut world, RIGHT, 12, wheels::TRUCK_TRAILER);
    assert!(turns_on(&seen, 6), "the truck's trailer: {seen:?}");
}

#[test]
fn the_truck_s_wheels_turn_in_town() {
    let world = world_at("town_truck");
    let (at, pos, _) = body(&world, truck::TRUCK_TAG, 0);
    let list = draw_list(&world);
    assert_eq!(index_of(&list, WHEELS_TAG, wheels::TRUCK), at + 1);
    assert_eq!(spun(&world, wheels::TRUCK).2, pos);
}

