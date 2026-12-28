//! The logger: they walk at their speed, a pixel a step on each axis even on a
//! diagonal, stop flush
//! against the warehouse and against standing trees from either side, never leave
//! the map, face the way they walk, and show the frames of that way.

use crate::common;

use common::{DOWN, LEFT, RIGHT, UP, after, body_at, draw_list, held, hold, index_of, world_at};
use engine::prelude::*;
use logger::player::{
    BODY_H, BROW_FRAMES, DOWN_FRAMES, EASE_TURN, IDLE_FRAMES, PLAYER_TAG, SIDE_FRAMES, STRETCH_FRAMES, UP_FRAMES, facing_for,
};
use logger::scenarios::tree_near_start;
use logger::{Facing, Player, World};

#[test]
fn walking_moves_at_the_tuned_speed() {
    let start = world_at("clearing").player.feet();
    // Down the yard: nothing in the way for a second.
    let world = after("clearing", "down:60");
    let speed = world.tuning.player.speed;
    let walked = world.player.feet().y - start.y;
    assert!((walked - speed).abs() <= 1.0, "walked {walked} px in a second at {speed} px/s");
}

#[test]
fn a_diagonal_walks_its_speed_along_each_axis() {
    let start = world_at("clearing").player.feet();
    let world = after("clearing", "down+right:60");
    let walked = world.player.feet() - start;
    let speed = world.tuning.player.diagonal_speed;
    assert!((walked.x - speed).abs() <= 1.0, "walked {walked:?} px in a second, not {speed} a side");
    assert_eq!(walked.x, walked.y, "a clean diagonal");
}

/// The feet's move on each of `steps` steps holding `input`.
fn moves(world: &mut logger::World, input: Input, steps: u32) -> Vec<(i32, i32)> {
    (0..steps)
        .map(|_| {
            let before = world.player.feet();
            hold(world, input, 1);
            let after = world.player.feet();
            ((after.x - before.x) as i32, (after.y - before.y) as i32)
        })
        .collect()
}

#[test]
fn along_an_axis_the_logger_moves_one_pixel_every_step() {
    // A hitch, a step with no move, makes the whole world jump under the camera.
    let mut world = world_at("clearing");
    assert_eq!(moves(&mut world, DOWN, 40), vec![(0, 1); 40]);
    assert_eq!(moves(&mut world, RIGHT, 40), vec![(1, 0); 40]);
}

#[test]
fn on_a_diagonal_both_axes_move_one_pixel_every_step() {
    let mut world = world_at("clearing");
    // A fraction of a pixel left on x from walking right, none on y.
    hold(&mut world, Input { right: true, ..Input::NONE }, 1);
    world.player.body.rem.x = 0.3;
    let down_right = Input {
        down: true,
        right: true,
        ..Input::NONE
    };
    let steps = moves(&mut world, down_right, 30);
    // A step with no move makes the whole world hitch under the camera (D21), and
    // x moving without y is a staircase.
    assert_eq!(steps, vec![(1, 1); 30]);
}

#[test]
fn walking_up_from_the_start_stops_flush_against_the_warehouse() {
    let world = after("clearing", "up:120");
    let base = world.warehouse_base();
    assert_eq!(body_at(&world).1, base.y as i32, "the body's top is the warehouse's base");
    assert_eq!(world.player.facing, Facing::Up);
}

#[test]
fn walking_up_to_a_tree_stops_flush_against_its_trunk() {
    let mut world = world_at("by_tree");
    let trunk = world.trees[tree_near_start(&world)].trunk;
    hold(&mut world, UP, 60);
    let cell = world.map.cell_rect(trunk);
    assert_eq!(body_at(&world).1, cell.bottom() as i32, "stopped just below trunk cell {trunk}");
}

#[test]
fn walking_down_onto_a_tree_from_behind_stops_flush_against_its_trunk() {
    let mut world = world_at("behind_tree");
    let trunk = world.trees[tree_near_start(&world)].trunk;
    hold(&mut world, DOWN, 60);
    let cell = world.map.cell_rect(trunk);
    assert_eq!(
        body_at(&world).1 + BODY_H,
        cell.y as i32,
        "stopped just above trunk cell {trunk}"
    );
}

#[test]
fn the_logger_never_leaves_the_map() {
    let mut world = world_at("clearing");
    // A cell on the left edge with room to stand and walk into the edge.
    let row = (2..world.map.height() - 2)
        .find(|&row| (0..3).all(|col| !world.map.is_solid(Cell::new(col, row))))
        .expect("a free run of cells on the left edge");
    world.player = Player::on_cell(&world.map, Cell::new(1, row));
    hold(&mut world, LEFT, 60);
    assert_eq!(body_at(&world).0, 0, "the body stops at the map's left edge");
    assert_eq!(world.player.body.rem.x, 0.0, "with nothing left over to move");
}

#[test]
fn the_logger_faces_the_way_they_walk() {
    let mut world = world_at("clearing");
    hold(&mut world, LEFT, 2);
    assert_eq!(world.player.facing, Facing::Left);
    hold(&mut world, RIGHT, 2);
    assert_eq!(world.player.facing, Facing::Right);
    hold(&mut world, DOWN, 2);
    assert_eq!(world.player.facing, Facing::Down);
    hold(&mut world, Input::NONE, 2);
    assert_eq!(world.player.facing, Facing::Down, "standing keeps the way they faced");
}

#[test]
fn on_a_diagonal_the_logger_keeps_a_way_they_already_face() {
    assert_eq!(facing_for(1.0, -1.0, Facing::Up), Facing::Up);
    assert_eq!(facing_for(1.0, -1.0, Facing::Right), Facing::Right);
    assert_eq!(facing_for(1.0, -1.0, Facing::Down), Facing::Right);
    assert_eq!(facing_for(-1.0, 1.0, Facing::Up), Facing::Left);
}

#[test]
fn each_way_shows_its_own_frames_and_left_is_right_flipped() {
    let tuning = world_at("clearing").tuning.player;
    let frames = |script: &str| {
        let world = after("clearing", script);
        let list = common::draw_list(&world);
        let player = &list.commands()[common::index_of(&list, logger::PLAYER_TAG, 0)];
        match player.op {
            Op::Sprite { frame, flip_x, .. } => (world.player.frame(&tuning), frame, flip_x),
            _ => panic!("the logger is a sprite"),
        }
    };
    let walk = |first: u32| first + IDLE_FRAMES..first + IDLE_FRAMES + 4;

    let (_, frame, flip) = frames("down:20");
    assert!(walk(DOWN_FRAMES).contains(&frame) && !flip, "walking down shows {frame}");
    let (_, frame, flip) = frames("down:20 up:10");
    assert!(walk(UP_FRAMES).contains(&frame) && !flip, "walking up shows {frame}");
    let (_, frame, flip) = frames("down:20 right:10");
    assert!(walk(SIDE_FRAMES).contains(&frame) && !flip, "walking right shows {frame}");
    let (_, frame, flip) = frames("down:20 left:10");
    assert!(walk(SIDE_FRAMES).contains(&frame) && flip, "walking left shows {frame}, flipped");
    let (_, frame, _) = frames("down:20 wait:5");
    assert_eq!(frame, DOWN_FRAMES, "standing still shows the first idle frame");
}

#[test]
fn standing_breathes_between_the_two_idle_frames() {
    let mut world = world_at("clearing");
    let tuning = world.tuning.player.clone();
    let mut seen = Vec::new();
    for _ in 0..(tuning.idle_frame_steps * 3) {
        hold(&mut world, Input::NONE, 1);
        let frame = world.player.frame(&tuning);
        if seen.last() != Some(&frame) {
            seen.push(frame);
        }
    }
    assert_eq!(seen, [DOWN_FRAMES, DOWN_FRAMES + 1, DOWN_FRAMES, DOWN_FRAMES + 1]);
}

#[test]
fn standing_idle_a_while_the_logger_stretches_then_wipes_their_brow_with_empty_hands() {
    let mut world = world_at("summer");
    let frame = |world: &World| {
        let list = draw_list(world);
        match list.commands()[index_of(&list, PLAYER_TAG, 0)].op {
            Op::Sprite { frame, .. } => frame,
            _ => panic!("the logger is a sprite"),
        }
    };
    world.player.facing = Facing::Down;
    let seen = |world: &mut World, steps: u32| {
        let mut seen = std::collections::BTreeSet::new();
        for _ in 0..steps {
            held(world, Input::NONE, 1);
            seen.insert(frame(world));
        }
        seen
    };
    let first = seen(&mut world, EASE_TURN - 1);
    assert!(STRETCH_FRAMES.iter().chain(&BROW_FRAMES).all(|frame| !first.contains(frame)), "not at once: {first:?}");
    let second = seen(&mut world, EASE_TURN);
    assert!(STRETCH_FRAMES.iter().all(|frame| second.contains(frame)), "{second:?}");
    let third = seen(&mut world, EASE_TURN);
    assert!(BROW_FRAMES.iter().all(|frame| third.contains(frame)), "{third:?}");
    // Never with something in hand.
    let mut carrying = world_at("carrying");
    carrying.player.facing = Facing::Down;
    carrying.player.idle = EASE_TURN + 20;
    assert!(!STRETCH_FRAMES.contains(&frame(&carrying)));
}
