//! Carrying by hand (D23): a hold of `a` lifts a piece light enough and refuses
//! one too heavy, a tap still opens cut mode, a heavy load halves the walk, and
//! `b` puts the piece down where its ghost shows, or refuses where it is blocked.

use crate::common;

use common::{DOWN, LEFT, RIGHT, UP, body_at, draw_list, world_at};
use engine::prelude::*;
use logger::haul::{LOAD_TAG, PUT_TAG, heavy, piece_at_hand, put_blocker, put_spot};
use logger::scenarios::{BY_TRUNK_LENGTH, PIECES_CUTS};
use logger::{Event, Facing, World};

const A: Input = Input {
    a: true,
    ..Input::NONE
};
const B: Input = Input {
    b: true,
    ..Input::NONE
};

/// Steps `world` holding `input`, every step checked, and returns the events.
fn hold(world: &mut World, input: Input, steps: u32) -> Vec<Event> {
    let mut events = Vec::new();
    for step in 0..steps {
        world.step(&input, &mut events);
        if let Err(problem) = world.check_invariants() {
            panic!("step {step} holding {input:?}: {problem}");
        }
    }
    events
}

/// A press of `input` for one step, then a step of nothing.
fn tap(world: &mut World, input: Input) -> Vec<Event> {
    let mut events = hold(world, input, 1);
    events.extend(hold(world, Input::NONE, 1));
    events
}

/// Holds `a` long enough to lift, then lets go.
fn lift(world: &mut World) -> Vec<Event> {
    let steps = world.tuning.haul.lift_steps;
    let mut events = hold(world, A, steps);
    events.extend(hold(world, Input::NONE, 1));
    events
}

#[test]
fn a_hold_of_a_lifts_the_piece_at_hand() {
    let mut world = world_at("pieces");
    let at = body_at(&world);
    let index = piece_at_hand(&world).expect("a piece at hand");
    let piece = world.trunks[index].clone();
    assert_eq!(piece.half_meters, PIECES_CUTS[0], "the 2 m butt piece");
    let kg = world.tuning.haul.kg(piece.species, piece.half_meters);

    // Held one step short, nothing lifts yet, and the logger stands still.
    let steps = world.tuning.haul.lift_steps - 1;
    let events = hold(&mut world, Input { a: true, right: true, ..Input::NONE }, steps);
    assert!(events.is_empty(), "{events:?}");
    assert_eq!(body_at(&world), at);
    let events = hold(&mut world, A, 1);
    assert_eq!(events, [Event::Lifted { trunk: piece.id, kg }]);
    assert_eq!(world.carry.as_ref().map(|p| (p.id, p.half_meters)), Some((piece.id, piece.half_meters)));
    assert!(world.trunks.iter().all(|t| t.id != piece.id));
    // Still held, it is no tap: cut mode does not open when it is let go.
    hold(&mut world, A, 20);
    hold(&mut world, Input::NONE, 1);
    assert_eq!(world.cut, None);
    assert!(draw_list(&world).tagged(LOAD_TAG).count() > 0, "the load is drawn");
}

#[test]
fn a_piece_too_heavy_is_refused_and_stays_down() {
    // The whole 11 m trunk of `by_trunk`, 220 kg of pine.
    let mut world = world_at("by_trunk");
    let trunk = world.trunks[0].clone();
    let kg = world.tuning.haul.kg(trunk.species, BY_TRUNK_LENGTH);
    assert!(kg > world.tuning.haul.limit_kg);
    let steps = world.tuning.haul.lift_steps + 30;
    let mut events = hold(&mut world, A, steps);
    events.extend(hold(&mut world, Input::NONE, 2));
    assert_eq!(events, [Event::LiftRefused { trunk: trunk.id, kg }]);
    assert_eq!(world.carry, None);
    assert_eq!(world.trunks, [trunk]);
    assert_eq!(world.cut, None, "a hold let go is no tap");
}

#[test]
fn the_limit_is_4_m_of_pine_and_heavy_is_over_2_m() {
    let world = world_at("clearing");
    let tuning = &world.tuning.haul;
    let pine = logger::Species::Pine;
    assert!(tuning.kg(pine, 8) <= tuning.limit_kg);
    assert!(tuning.kg(pine, 9) > tuning.limit_kg);
    assert!(tuning.kg(pine, 4) <= tuning.heavy_kg);
    assert!(tuning.kg(pine, 5) > tuning.heavy_kg);
}

#[test]
fn a_tap_at_a_piece_still_opens_cut_mode() {
    let mut world = world_at("pieces");
    tap(&mut world, A);
    assert!(world.cut.is_some());
    assert_eq!(world.carry, None);
}

#[test]
fn a_heavy_load_halves_the_walk_and_a_light_one_does_not() {
    // Carrying the 3 m piece of `carrying`: 60 kg, heavy.
    let mut world = world_at("carrying");
    assert!(heavy(&world));
    let at = body_at(&world);
    hold(&mut world, DOWN, 60);
    assert_eq!(body_at(&world), (at.0, at.1 + 30), "half a pixel a step");
    let at = body_at(&world);
    hold(&mut world, Input { down: true, right: true, ..Input::NONE }, 60);
    assert_eq!(body_at(&world), (at.0 + 30, at.1 + 30), "the diagonal halves too");

    // A 2 m piece, 40 kg, is light: full speed.
    let mut world = world_at("pieces");
    lift(&mut world);
    assert!(world.carry.is_some() && !heavy(&world));
    let at = body_at(&world);
    hold(&mut world, DOWN, 30);
    assert_eq!(body_at(&world), (at.0, at.1 + 30));
}

#[test]
fn a_heavy_walk_moves_on_an_even_beat_every_way() {
    // In all eight ways, from standing and after turning mid-walk: a pixel every
    // other step on each axis pressed, both axes on the same steps, never two in
    // one step and never two steps still. A diagonal up and right once stepped x
    // and y on alternate frames, a staircase that shook the camera.
    for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (-1, -1), (1, -1), (-1, 1)] {
        for turn_first in [false, true] {
            let mut world = world_at("carrying");
            hold(&mut world, DOWN, 30);
            hold(&mut world, Input::NONE, 2);
            if turn_first {
                // Walking one way, then turning: the beat carries over.
                hold(&mut world, Input { right: dx > 0, left: dx < 0, ..Input::NONE }, 3);
            }
            let input = Input {
                right: dx > 0,
                left: dx < 0,
                down: dy > 0,
                up: dy < 0,
                ..Input::NONE
            };
            let mut last = body_at(&world);
            let mut moves = Vec::new();
            for _ in 0..40 {
                hold(&mut world, input, 1);
                let now = body_at(&world);
                moves.push((now.0 - last.0, now.1 - last.1));
                last = now;
            }
            let way = format!("{dx},{dy} turning first {turn_first}: {moves:?}");
            assert!(moves.iter().all(|&m| m == (0, 0) || m == (dx, dy)), "{way}");
            assert!(
                moves.windows(2).all(|w| (w[0] == (0, 0)) != (w[1] == (0, 0))),
                "{way}"
            );
        }
    }
}

#[test]
fn b_puts_the_piece_down_where_the_ghost_shows() {
    let mut world = world_at("carrying");
    hold(&mut world, DOWN, 40);
    tap(&mut world, RIGHT);
    let ghost = put_spot(&world).expect("a ghost while carrying");
    assert_eq!(put_blocker(&world, &ghost), None);
    assert!(draw_list(&world).tagged(PUT_TAG).count() > 1, "its box and its outline");
    let id = world.carry.as_ref().unwrap().id;
    let events = tap(&mut world, B);
    assert_eq!(events, [Event::PutDown { trunk: id }]);
    assert_eq!(world.carry, None);
    let lying = world.trunks.iter().find(|t| t.id == id).expect("lying");
    assert_eq!(lying, &ghost);
    assert_eq!((lying.toward, lying.offset), (Facing::Right, 0));
    let feet = world.map.cell_at(world.player.body.rect().center()).unwrap();
    assert_eq!(lying.base, feet);
    assert_eq!(draw_list(&world).tagged(PUT_TAG).count(), 0);
    // It lifts again, and can be cut.
    tap(&mut world, LEFT);
    tap(&mut world, RIGHT);
    lift(&mut world);
    assert_eq!(world.carry.as_ref().map(|p| p.id), Some(id));
}

#[test]
fn a_blocked_put_down_is_refused_and_the_piece_stays_carried() {
    // In the drop zone facing the warehouse: the building blocks.
    let mut world = world_at("stock_full");
    let ghost = put_spot(&world).unwrap();
    assert!(put_blocker(&world, &ghost).is_some());
    let id = world.carry.as_ref().unwrap().id;
    let events = tap(&mut world, B);
    assert_eq!(events, [Event::PutDownRefused { trunk: id }]);
    assert!(world.carry.is_some());
    // Onto another trunk too.
    let mut world = world_at("pieces");
    lift(&mut world);
    // A cell along, under the 3 m piece next to the gap the lift left.
    world.player.body.x += 8;
    world.player.facing = Facing::Up;
    let ghost = put_spot(&world).unwrap();
    let blocker = put_blocker(&world, &ghost);
    assert!(
        matches!(blocker, Some(logger::felling::Blocker::Trunk { trunk, .. }) if trunk == world.trunks[0].id),
        "the pieces lie in the way: {blocker:?}"
    );
}

#[test]
fn with_full_hands_the_logger_neither_chops_nor_cuts() {
    // By a tree, carrying.
    let mut world = world_at("ready_to_fell");
    let piece = world_at("carrying").carry;
    world.carry = piece;
    let events = hold(&mut world, A, 60);
    assert!(events.is_empty(), "{events:?}");
    assert_eq!(world.player.chop, None);
    // At a trunk, carrying: no cut mode, no lift.
    let mut world = world_at("pieces");
    lift(&mut world);
    hold(&mut world, UP, 1);
    let events = tap(&mut world, A);
    assert!(events.is_empty(), "{events:?}");
    assert_eq!(world.cut, None);
}

#[test]
fn lifting_a_piece_from_the_middle_leaves_the_rest_cuttable() {
    let mut world = world_at("pieces");
    let line = world.trunks[0].line();
    // Stand on the second piece, the first 3 m one, and lift it.
    let second = world.trunks[1].clone();
    let middle = second.point(&world.map, second.offset + second.half_meters / 2);
    world.player = logger::Player::standing_at((middle.x as i32, middle.y as i32 + 2));
    lift(&mut world);
    assert_eq!(world.carry.as_ref().map(|p| p.id), Some(second.id));
    world.check_invariants().expect("a gap in a line is fine");
    // The last piece, past the gap, still cuts.
    let last = world.trunks.iter().position(|t| t.crown).unwrap();
    let at = world.trunks[last].offset + 1;
    assert_eq!(logger::bucking::piece_at(&world.trunks, line, at), Some(last));
}
