//! What is seen for a moment and gone (D112): a felled tree comes down in the
//! beats of its sound while its trunk already lies on its cells, chips fly from
//! the cut, marks are left in snow and dirt, and none of it changes the world or
//! grows without end.

mod common;

use common::{LEFT, UP, after, draw_list, held, world_at};
use engine::prelude::*;
use logger::fx::{self, BIT_TAG, CRACK_STEPS, FALL_STEPS, FALL_TAG, MARK_TAG, MOST_BITS, MOST_MARKS};
use logger::wood::TRUNK_TAG;
use logger::{Event, World};

const A: Input = Input {
    a: true,
    ..Input::NONE
};

/// How many commands the world's picture has under `tag`.
fn drawn(world: &World, tag: &str) -> usize {
    draw_list(world).commands().iter().filter(|command| command.tag.is_some_and(|each| each.kind == tag)).count()
}

/// A world the step its tree is felled, holding `a`.
fn just_felled() -> World {
    let mut world = world_at("ready_to_fell");
    for _ in 0..200 {
        let events = held(&mut world, A, 1);
        if events.iter().any(|event| matches!(event, Event::TreeFelled { .. })) {
            return world;
        }
    }
    panic!("no tree came down");
}

#[test]
fn a_felled_tree_comes_down_in_its_sounds_beats_while_its_trunk_already_lies() {
    let mut world = just_felled();
    let fall = world.fx.falls.first().expect("a tree comes down").clone();
    assert!(world.fx.falling(fall.trunk));
    assert!(world.trunks.iter().any(|trunk| trunk.id == fall.trunk), "the trunk lies from the first step");
    let trunks = drawn(&world, TRUNK_TAG);
    assert_eq!(drawn(&world, FALL_TAG), 1, "the tree is drawn standing, cracking");
    held(&mut world, Input::NONE, FALL_STEPS - 1);
    assert!(world.fx.falling(fall.trunk), "still on its way");
    held(&mut world, Input::NONE, 1);
    assert!(!world.fx.falling(fall.trunk), "down on its beat");
    assert_eq!(drawn(&world, FALL_TAG), 0);
    assert!(drawn(&world, TRUNK_TAG) > trunks, "and the trunk is drawn now");
    assert!(drawn(&world, BIT_TAG) > 10, "with what it threw up");
}

#[test]
fn a_tree_stands_through_its_cracks_and_then_only_goes_down() {
    assert_eq!(fx::down(CRACK_STEPS), 0.0);
    assert_eq!(fx::down(FALL_STEPS), 1.0);
    for age in CRACK_STEPS..FALL_STEPS {
        assert!(fx::down(age + 1) > fx::down(age), "step {age}");
    }
}

#[test]
fn a_trunk_taken_before_its_tree_landed_ends_the_fall() {
    let mut world = just_felled();
    let trunk = world.fx.falls[0].trunk;
    world.trunks.retain(|each| each.id != trunk);
    held(&mut world, Input::NONE, 1);
    assert!(world.fx.falls.is_empty());
}

#[test]
fn a_walk_in_the_snow_leaves_footprints_that_fill_in() {
    let mut world = after("winter", "left:60");
    let marks = world.fx.marks.len();
    assert!(marks >= 3, "{marks} prints");
    assert!(drawn(&world, MARK_TAG) >= 3);
    held(&mut world, Input::NONE, fx::SNOW_MARK_STEPS);
    assert!(world.fx.marks.is_empty(), "the snow has filled them");
}

#[test]
fn nothing_is_left_on_summers_grass() {
    let world = after("summer", "left:20 up:20");
    let on_grass = world.fx.marks.iter().filter(|mark| {
        world.map.cell_at(mark.rect.center()).and_then(|cell| world.map.kind(cell)) == Some("grass")
    });
    assert_eq!(on_grass.count(), 0);
}

#[test]
fn what_flies_never_passes_its_bounds() {
    let mut world = world_at("chainsaw");
    for turn in 0..40 {
        held(&mut world, if turn % 4 == 3 { LEFT } else { A }, 15);
        assert!(world.fx.bits.len() <= MOST_BITS && world.fx.marks.len() <= MOST_MARKS);
        fx::check(&world).expect("sound");
    }
}

#[test]
fn a_world_without_its_look_plays_the_same() {
    // Emptying it every step changes nothing but itself: no rule reads it.
    let (mut with, mut without) = (world_at("ready_to_fell"), world_at("ready_to_fell"));
    for step in 0..260 {
        let input = if step < 90 { A } else { UP };
        let seen = held(&mut with, input, 1);
        without.fx = fx::Fx::default();
        assert_eq!(held(&mut without, input, 1), seen, "step {step}");
    }
    with.fx = fx::Fx::default();
    without.fx = fx::Fx::default();
    assert!(with == without, "the worlds are one");
}
