//! What is seen for a moment and gone (D112): a felled tree comes down in the
//! beats of its sound while its trunk already lies on its cells, chips fly from
//! the cut, marks are left in snow and dirt, and none of it changes the world or
//! grows without end.

use crate::common;

use common::{LEFT, RIGHT, UP, after, draw_list, held, hold, press, world_at};
use engine::prelude::*;
use logger::fx::{self, BIT_TAG, CRACK_STEPS, FALL_STEPS, FALL_TAG, MARK_TAG, MOST_BITS, MOST_MARKS, Stuff};
use logger::haul::LOAD_TAG;
use logger::wood::TRUNK_TAG;
use logger::{Event, Player, World, seasons};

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
fn a_boot_in_one_of_falls_puddles_splashes_and_leaves_no_mark() {
    let mut world = world_at("fall");
    assert_eq!(seasons::now(&world), seasons::Season::Fall);
    let (cols, rows) = (world.map.width(), world.map.height());
    let feet = world.player.feet();
    let puddle = (0..rows)
        .flat_map(|row| (0..cols).map(move |col| (col, row)))
        .filter_map(|(col, row)| seasons::puddle(&world.tuning.seasons, &world.map, i64::from(col), i64::from(row)))
        .filter(|&(_, look, _)| look < 3)
        .min_by(|a, b| a.0.distance(feet).total_cmp(&b.0.distance(feet)))
        .expect("a big puddle");
    let cell = world.map.cell_at(puddle.0).expect("on the map");
    world.player = Player::on_cell(&world.map, cell);
    world.wildlife.animals.clear();
    held(&mut world, Input::NONE, 1);
    world.fx.bits.clear();
    let mut splashed = false;
    for step in 0..80 {
        // To and fro across it.
        held(&mut world, if step % 16 < 8 { LEFT } else { RIGHT }, 1);
        splashed |= world.fx.bits.iter().any(|bit| bit.stuff == Stuff::Drop);
    }
    assert!(splashed, "drops fly from the puddle at {:?}", puddle.0);
    assert!(drawn(&world, seasons::PUDDLE_TAG) > 0, "and it is drawn");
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

#[test]
fn money_come_in_shows_its_sum_and_its_coins_a_moment() {
    let mut world = world_at("menu");
    held(&mut world, Input::NONE, 2);
    assert_eq!(drawn(&world, fx::PAY_TAG), 0);
    let before = world.money;
    let events = held(&mut world, A, 1);
    assert!(events.iter().any(|event| matches!(event, Event::OrderFilled { .. })), "{events:?}");
    held(&mut world, Input::NONE, 12);
    assert_eq!(world.fx.pay.map(|pay| pay.sum), Some(world.money - before));
    assert!(drawn(&world, fx::PAY_TAG) > 4, "its card and its coins");
    held(&mut world, Input::NONE, fx::PAY_STEPS);
    assert_eq!((world.fx.pay, drawn(&world, fx::PAY_TAG)), (None, 0));
}

#[test]
fn a_load_comes_up_off_the_ground_into_the_arms() {
    let mut world = world_at("yard");
    let load = |world: &World| {
        let list = draw_list(world);
        list.tagged(LOAD_TAG).find_map(|command| match command.op {
            Op::Sprite { pos, .. } => Some(pos.y),
            _ => None,
        })
    };
    let mut heights = Vec::new();
    for _ in 0..60 {
        held(&mut world, A, 1);
        heights.extend(load(&world));
    }
    // Past it, only the breath moves it.
    heights.truncate(fx::LIFT_STEPS as usize);
    let (first, last) = (heights[0], heights[heights.len() - 1]);
    assert!(first > last + 4.0, "{heights:?}");
    assert!(heights.windows(2).all(|pair| pair[1] <= pair[0]), "{heights:?}");
}

#[test]
fn the_logger_stoops_to_plant_and_stands_up_again_unless_they_walk_off() {
    use logger::player::{PLAYER_TAG, STOOP_FRAMES};
    let frame = |world: &World| {
        (draw_list(world).tagged(PLAYER_TAG))
            .find_map(|command| match &command.op {
                Op::Sprite { name, frame, .. } if *name == "logger" => Some(*frame),
                _ => None,
            })
            .expect("the logger")
    };
    let mut world = world_at("planting");
    press(&mut world, Input { right: true, ..Input::NONE });
    let events = press(&mut world, Input { a: true, ..Input::NONE });
    assert!(events.iter().any(|event| matches!(event, Event::Planted { .. })), "{events:?}");
    let side = STOOP_FRAMES + 4;
    assert_eq!(frame(&world), side, "on the way down");
    let mut walked = world.clone();
    hold(&mut world, Input::NONE, 8);
    assert_eq!(frame(&world), side + 1, "right down");
    hold(&mut world, Input::NONE, fx::STOOP_STEPS);
    assert!(frame(&world) < STOOP_FRAMES, "up again");
    hold(&mut walked, Input { left: true, ..Input::NONE }, 3);
    assert!(frame(&walked) < STOOP_FRAMES, "off already");
}
