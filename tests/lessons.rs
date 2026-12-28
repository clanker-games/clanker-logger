//! Lessons (D95): the first day's lesson asks for one thing at a time in the
//! tips' band, with an arrow over where to go, and moves on as soon as the
//! world shows a step done, out of order too. Its progress is kept in a save,
//! a game past its first day never starts it, and `[hud] lessons` off shows
//! nothing.

use crate::common;

use common::{draw_list, hold, world_at};
use engine::prelude::*;
use logger::hud::line;
use logger::lessons::{self, FIRST_DAY, LESSON_TAG, LESSONS};
use logger::scenarios::{tree_to_fell, stand_by};
use logger::{Facing, World, bucking, felling, haul};

/// The lesson's line, as text.
fn shown(world: &World) -> String {
    lessons::line(world).map(|hints| line(&hints)).unwrap_or_default()
}

/// The name of the step shown now.
fn step_name(world: &World) -> Option<&'static str> {
    lessons::now(world).map(|now| now.step.name)
}

/// Whether the frame draws anything tagged as the lesson's.
fn drawn(world: &World) -> bool {
    (draw_list(world).commands().iter()).any(|command| command.tag.is_some_and(|tag| tag.kind == LESSON_TAG))
}

/// A new game a step in, the lesson on its first step.
fn begun() -> World {
    let mut world = world_at("clearing");
    hold(&mut world, Input::NONE, 1);
    world
}

/// Fells the nearest pine that falls north, as the logger would.
fn fell(world: &mut World) {
    let index = tree_to_fell(world, Facing::Up, true).expect("a tree to fell north");
    world.player = stand_by(world, index, Facing::Up);
    felling::fell(world, index, Facing::Up, &mut Vec::new());
}

/// Cuts the trunk just felled 2 m from its stump.
fn buck(world: &mut World) {
    let index = world.trunks.len() - 1;
    bucking::buck(world, index, 4);
}

#[test]
fn a_new_game_starts_the_first_day_on_its_first_step() {
    let world = begun();
    assert_eq!(step_name(&world), Some("first_day_fell"));
    let text = shown(&world);
    assert!(text.ends_with("at a pine to chop it down"), "{text:?}");
    assert!(drawn(&world), "the arrow over the nearest pine");
    if let Err(problem) = lessons::check(&world) {
        panic!("{problem}");
    }
}

#[test]
fn each_step_is_done_when_the_world_shows_it() {
    let mut world = begun();
    fell(&mut world);
    hold(&mut world, Input::NONE, 1);
    assert_eq!(step_name(&world), Some("first_day_buck"));
    assert!(drawn(&world), "the arrow over the trunk");

    buck(&mut world);
    hold(&mut world, Input::NONE, 1);
    assert_eq!(step_name(&world), Some("first_day_lift"));

    haul::lift(&mut world, 0, &mut Vec::new());
    assert!(world.carry.is_some(), "the butt piece lifts");
    hold(&mut world, Input::NONE, 1);
    assert_eq!(step_name(&world), Some("first_day_stock"));
    assert_eq!(shown(&world), "Carry it to the warehouse door");

    let piece = world.carry.take().expect("carrying");
    world.stock.push(piece);
    hold(&mut world, Input::NONE, 1);
    assert_eq!(step_name(&world), Some("first_day_sell"));

    world.money = 30;
    hold(&mut world, Input::NONE, 1);
    assert_eq!(step_name(&world), None, "the lesson is over");
    assert!(world.lessons.finished(&FIRST_DAY));
    assert_eq!(shown(&world), "");
    assert!(!drawn(&world));

    // Every step and the lesson itself are goals, all reached.
    let mut goals = Goals::new();
    world.goals(&mut goals);
    let reached: Vec<_> = goals.iter().collect();
    for step in FIRST_DAY.steps {
        assert!(reached.contains(&(step.name, true)), "{} reached: {reached:?}", step.name);
    }
    assert!(reached.contains(&("first_day", true)), "{reached:?}");
}

#[test]
fn a_step_done_early_skips_the_ones_before() {
    let mut world = begun();
    fell(&mut world);
    buck(&mut world);
    haul::lift(&mut world, 0, &mut Vec::new());
    assert!(world.carry.is_some(), "the butt piece lifts");
    hold(&mut world, Input::NONE, 1);
    assert_eq!(step_name(&world), Some("first_day_stock"));
}

#[test]
fn the_progress_is_kept_in_a_save() {
    let mut world = begun();
    fell(&mut world);
    hold(&mut world, Input::NONE, 1);
    assert_eq!(step_name(&world), Some("first_day_buck"));
    let save = world.save().expect("the game saves");
    let mut loaded = World::load(1, world.tuning.clone(), &save).expect("the save loads");
    assert_eq!(loaded.lessons, world.lessons);
    hold(&mut loaded, Input::NONE, 1);
    assert!(loaded.lessons.now(LESSONS).is_some(), "the lesson goes on after a load");
}

#[test]
fn a_game_past_its_first_day_never_starts_it() {
    let mut world = world_at("clearing");
    world.clock.day = 2;
    hold(&mut world, Input::NONE, 2);
    assert_eq!(step_name(&world), None);
    assert!(world.lessons.taken.is_empty());
}

#[test]
fn with_lessons_off_nothing_starts_or_shows() {
    let mut world = world_at("clearing");
    world.tuning.hud.lessons = false;
    hold(&mut world, Input::NONE, 2);
    assert!(world.lessons.taken.is_empty());
    assert_eq!(shown(&world), "");
    assert!(!drawn(&world));
}
