//! The mowers and the lawn (D91): the push mower at the hardware store and
//! the riding mower at the garage once it is owned, each delivered to its
//! spot by the west road; the push mower's handle taken and let go, the
//! grass ahead of it mown at the loaded pace in stripes the way it went; the
//! riding mower got on, driven faster and wider, and got off; Shift held
//! lifting either one's blades so it crosses grass and mows none (D110); the
//! trip to town
//! refused with either; the grass growing back a week on; nothing felled,
//! put down or planted on them; their drawing; and a save.

use crate::common;

use common::{A, B, DOWN, LEFT, RIGHT, SHIFT, UP, draw_list, held, index_of, no_calls, press, world_at};
use engine::prelude::*;
use logger::lawn::{self, DARK, LAWN_TAG, LIGHT};
use logger::mower::{self, MOWER_TAG, PUSH_SPOT, RIDING_SPOT};
use logger::shop::{self, Item, for_sale};
use logger::town::{self, Burden};
use logger::{Event, Facing, Player, Store, World, save};

/// The clearing with `items` bought and delivered.
fn owning(items: &[Item]) -> World {
    let mut world = world_at("clearing");
    world.bought.extend(items.iter().copied());
    mower::arrive(&mut world);
    world.check_invariants().expect("the mowers stand sound");
    world
}

/// The logger standing below the push mower at its spot, facing up at it.
fn below_push(world: &mut World) {
    let (x, y) = mower::push_spot(world);
    world.player = Player::standing_at((x, y + 8));
    world.player.facing = Facing::Up;
}

fn cell(col: u32, row: u32) -> Cell {
    Cell::new(col, row)
}

#[test]
fn the_hardware_store_sells_the_push_mower_and_the_garage_the_riding_mower_after_it() {
    let mut world = world_at("town");
    assert!(for_sale(&world, Store::Hardware).contains(&Item::PushMower));
    assert!(!for_sale(&world, Store::Garage).contains(&Item::RidingMower));
    world.money = 5000;
    let mut events = Vec::new();
    assert!(shop::buy(&mut world, Item::PushMower, &mut events));
    assert_eq!(events, [Event::Bought { item: Item::PushMower, price: 350, money: 4650 }]);
    // Delivered home at once, to its spot by the west road.
    let push = world.mowers.push.expect("the push mower stands at home");
    assert_eq!(push.at, mower::push_spot(&world));
    assert!(!push.held);
    let at = world.map.cell_at(vec2(push.at.0 as f32, push.at.1 as f32));
    assert_eq!(at, Some(cell(PUSH_SPOT.0, PUSH_SPOT.1)));
    // Bought once: a second is refused as owned.
    assert!(!Item::PushMower.once() || shop::owned(&world, Item::PushMower));
    // The riding mower is on sale now.
    assert!(for_sale(&world, Store::Garage).contains(&Item::RidingMower));
    events.clear();
    assert!(shop::buy(&mut world, Item::RidingMower, &mut events));
    assert_eq!(events, [Event::Bought { item: Item::RidingMower, price: 2500, money: 2150 }]);
    let riding = world.mowers.riding.expect("the riding mower stands at home");
    assert_eq!(riding.at, mower::riding_spot(&world));
    assert!(!riding.driven);
    // Its footprint covers the four cells round its spot's corner.
    let rect = riding.rect();
    let (col, row) = RIDING_SPOT;
    for spot in [cell(col, row), cell(col + 1, row), cell(col, row + 1), cell(col + 1, row + 1)] {
        assert!(world.map.cell_rect(spot).overlaps(rect), "{spot:?}");
    }
    world.check_invariants().expect("both mowers bought are sound");
}

#[test]
fn the_push_mower_mows_the_grass_ahead_in_stripes_the_way_it_goes() {
    let mut world = owning(&[Item::PushMower]);
    below_push(&mut world);
    assert!(mower::can_push(&world));
    assert_eq!(logger::hud::line(&logger::hud::hints(&world)), "Z push mower");
    let events = no_calls(press(&mut world, A));
    assert_eq!(events, [Event::MowerTaken]);
    assert!(mower::pushing(&world));
    // Taking it mows the cell under it.
    assert!(lawn::mown(&world, cell(PUSH_SPOT.0, PUSH_SPOT.1)));
    assert_eq!(logger::hud::line(&logger::hud::hints(&world)), "mowing  X let go  Shift lift");
    // Walking right pushes it ahead at the loaded pace, half a pixel a step,
    // and the grass it passes is mown light.
    let before = world.player.feet();
    held(&mut world, RIGHT, 60);
    let moved = world.player.feet().x - before.x;
    assert!((28.0..=31.0).contains(&moved), "pushed {moved} px in a second");
    let push = world.mowers.push.expect("the push mower");
    assert_eq!(push.facing, Facing::Right);
    assert!(push.at.0 > world.player.feet().x as i32, "it is ahead of the logger");
    let row = world.map.cell_at(vec2(push.at.0 as f32, push.at.1 as f32)).expect("on the map").row;
    let mown: Vec<u32> = (0..20).filter(|&col| lawn::mown(&world, cell(col, row))).collect();
    assert!(mown.len() >= 3, "mown {mown:?}");
    for &col in &mown {
        assert!(lawn::find(&world, cell(col, row)).expect("mown").light, "col {col}");
    }
    // Back left over them, the stripe turns dark from where it turned, the
    // mower a cell ahead of the logger; the cells past the turn stay light.
    held(&mut world, LEFT, 60);
    let last = *mown.last().expect("a cell");
    assert!(lawn::find(&world, cell(last, row)).expect("mown").light);
    assert!(!lawn::find(&world, cell(last - 2, row)).expect("mown").light);
    // Up and down mow too.
    held(&mut world, DOWN, 30);
    held(&mut world, UP, 10);
    // `b` lets go, and it stays where it is.
    let at = world.mowers.push.expect("the push mower").at;
    let events = no_calls(press(&mut world, B));
    assert_eq!(events, [Event::MowerLeft]);
    assert!(!mower::pushing(&world));
    assert_eq!(world.mowers.push.expect("the push mower").at, at);
    // Walking away now mows nothing more.
    let count = world.lawn.cells.len();
    held(&mut world, RIGHT, 30);
    assert_eq!(world.lawn.cells.len(), count);
}

#[test]
fn pushing_the_mower_the_logger_does_nothing_else_and_it_stays_home() {
    let mut world = owning(&[Item::PushMower]);
    below_push(&mut world);
    press(&mut world, A);
    assert!(mower::pushing(&world));
    // `a` does nothing while they push it.
    let events = no_calls(press(&mut world, A));
    assert!(events.is_empty(), "{events:?}");
    assert!(mower::pushing(&world));
    assert_eq!(town::burden(&world), Some(Burden::Mower));
    assert_eq!(Burden::Mower.hint(), "mower stays home");
}

#[test]
fn the_riding_mower_is_driven_faster_than_a_walk_and_mows_a_wider_strip() {
    let mut world = owning(&[Item::PushMower, Item::RidingMower]);
    let riding = world.mowers.riding.expect("the riding mower");
    // The logger west of it, facing it.
    let rect = riding.rect();
    world.player = Player::standing_at((rect.x as i32 - 3, riding.at.1 + 2));
    world.player.facing = Facing::Right;
    assert!(mower::can_board(&world));
    assert_eq!(logger::hud::line(&logger::hud::hints(&world)), "Z drive");
    let events = no_calls(press(&mut world, A));
    assert_eq!(events, [Event::MowerStarted]);
    assert!(mower::riding(&world));
    assert!(logger::truck::riding(&world));
    assert_eq!(town::burden(&world), Some(Burden::Mower));
    assert_eq!(logger::hud::line(&logger::hud::hints(&world)), "mowing  X get off  Shift lift");
    // A second east: half again a walk.
    let before = world.mowers.riding.expect("the riding mower").at;
    held(&mut world, RIGHT, 60);
    let after = world.mowers.riding.expect("the riding mower").at;
    assert_eq!(after.1, before.1);
    let moved = after.0 - before.0;
    // Cut grass flies up from under it (D112).
    assert!(world.fx.bits.iter().any(|bit| bit.stuff == logger::fx::Stuff::Chip), "clippings");
    assert!((88..=91).contains(&moved), "drove {moved} px in a second");
    // Its deck mowed two rows of the grass it crossed, light.
    let rows: Vec<u32> = (40..60).filter(|&row| lawn::mown(&world, cell(17, row))).collect();
    assert_eq!(rows, [RIDING_SPOT.1, RIDING_SPOT.1 + 1]);
    for row in rows {
        assert!(lawn::find(&world, cell(17, row)).expect("mown").light);
    }
    // Past the grass, on the yard's dirt, nothing is mown.
    assert_eq!(world.map.kind(cell(22, RIDING_SPOT.1)), Some("dirt"));
    assert!(!lawn::mown(&world, cell(22, RIDING_SPOT.1)));
    // `b` gets off beside it.
    let events = no_calls(press(&mut world, B));
    assert_eq!(events, [Event::GotOut]);
    assert!(!mower::riding(&world));
    assert!(!world.player.body.rect().overlaps(world.mowers.riding.expect("the riding mower").rect()));
}

#[test]
fn shift_held_lifts_either_mowers_blades_and_it_mows_nothing() {
    let shift_right = Input { right: true, ..SHIFT };
    // The push mower: taken, then pushed right with Shift held.
    let mut world = owning(&[Item::PushMower, Item::RidingMower]);
    below_push(&mut world);
    press(&mut world, A);
    assert!(mower::pushing(&world));
    let count = world.lawn.cells.len();
    let before = world.player.feet();
    held(&mut world, shift_right, 60);
    // It goes on at the loaded pace as before, the mower ahead.
    let moved = world.player.feet().x - before.x;
    assert!((28.0..=31.0).contains(&moved), "pushed {moved} px in a second");
    assert!(mower::pushing(&world));
    assert_eq!(world.mowers.push.expect("the push mower").facing, Facing::Right);
    // Nothing new is mown, and the bar says so.
    assert_eq!(world.lawn.cells.len(), count);
    assert_eq!(logger::hud::line(&logger::hud::hints(&world)), "blades up  X let go");
    // Let go of Shift and it mows again.
    held(&mut world, RIGHT, 30);
    assert!(world.lawn.cells.len() > count);
    assert_eq!(logger::hud::line(&logger::hud::hints(&world)), "mowing  X let go  Shift lift");

    // The riding mower: got on, then driven east with Shift held.
    let mut world = owning(&[Item::PushMower, Item::RidingMower]);
    let riding = world.mowers.riding.expect("the riding mower");
    let rect = riding.rect();
    world.player = Player::standing_at((rect.x as i32 - 3, riding.at.1 + 2));
    world.player.facing = Facing::Right;
    press(&mut world, A);
    assert!(mower::riding(&world));
    let count = world.lawn.cells.len();
    held(&mut world, shift_right, 30);
    let after = world.mowers.riding.expect("the riding mower").at;
    assert!(after.0 - riding.at.0 >= 40, "drove {} px", after.0 - riding.at.0);
    assert_eq!(world.lawn.cells.len(), count);
    assert_eq!(logger::hud::line(&logger::hud::hints(&world)), "blades up  X get off");
    held(&mut world, RIGHT, 10);
    assert!(world.lawn.cells.len() > count);
}

#[test]
fn mown_grass_grows_back_a_week_after_it_was_last_mown() {
    let mut world = owning(&[]);
    let (spot, other) = (cell(30, 53), cell(31, 53));
    assert!(lawn::mow(&mut world, spot, Facing::Right));
    // Not grass: nothing mown.
    let trunk = cell(1, 0);
    assert_eq!(world.map.kind(trunk), Some("trunk"));
    assert!(!lawn::mow(&mut world, trunk, Facing::Right));
    let mut events = Vec::new();
    for _ in 0..3 {
        logger::clock::morning(&mut world, true, &mut events);
    }
    // Mown again on the fourth day: its week starts again.
    assert!(lawn::mow(&mut world, other, Facing::Left));
    for _ in 0..3 {
        logger::clock::morning(&mut world, true, &mut events);
    }
    assert!(lawn::mown(&world, spot), "six mornings on, still mown");
    logger::clock::morning(&mut world, true, &mut events);
    assert!(!lawn::mown(&world, spot), "the seventh morning it has grown back");
    assert!(lawn::mown(&world, other));
    for _ in 0..3 {
        logger::clock::morning(&mut world, true, &mut events);
    }
    assert!(world.lawn.cells.is_empty());
    world.check_invariants().expect("the lawn is sound");
}

#[test]
fn nothing_falls_lies_or_is_planted_on_a_mower_or_its_spot() {
    let world = owning(&[Item::PushMower, Item::RidingMower]);
    let push = world.mowers.push.expect("the push mower");
    let under = world.map.cell_at(vec2(push.at.0 as f32, push.at.1 as f32)).expect("on the map");
    assert_eq!(mower::in_the_way(&world, &[cell(40, 60), under]), Some(under));
    assert!(mower::near_cell(&world, under));
    let (col, row) = RIDING_SPOT;
    assert!(mower::near_cell(&world, cell(col, row)));
    // Their spots are kept even before they are bought.
    let bare = world_at("clearing");
    assert!(mower::near_cell(&bare, cell(col + 1, row + 1)));
    assert!(!mower::near_cell(&bare, cell(30, 53)));
    // A sapling there is refused.
    let mut planting = owning(&[Item::PushMower]);
    planting.saplings = 1;
    let next = cell(PUSH_SPOT.0 + 1, PUSH_SPOT.1);
    assert!(logger::planting::refusal(&planting, next).is_some());
}

#[test]
fn the_lawn_and_the_mowers_are_drawn() {
    let mut world = owning(&[Item::PushMower, Item::RidingMower]);
    let near = cell(PUSH_SPOT.0 + 2, PUSH_SPOT.1 + 2);
    let dark = cell(PUSH_SPOT.0 + 3, PUSH_SPOT.1 + 2);
    lawn::mow(&mut world, near, Facing::Down);
    lawn::mow(&mut world, dark, Facing::Up);
    world.player = Player::on_cell(&world.map, cell(PUSH_SPOT.0 + 2, PUSH_SPOT.1 + 4));
    world.camera = logger::camera::follow(world.player.feet(), &world.map);
    let list = draw_list(&world);
    let stripe = index_of(&list, LAWN_TAG, 0);
    let mower = index_of(&list, MOWER_TAG, 0);
    let riding = index_of(&list, MOWER_TAG, 1);
    assert!(stripe < mower && stripe < riding, "the stripes lie under the mowers");
    let names: Vec<String> = list
        .commands()
        .iter()
        .filter(|command| command.tag.is_some_and(|tag| tag.kind == LAWN_TAG))
        .map(|command| match &command.op {
            Op::Sprite { name, .. } => name.to_string(),
            _ => panic!("not a sprite"),
        })
        .collect();
    assert_eq!(names, [LIGHT, DARK].map(String::from));
    // Each stripe fades into the unmown grass beside it, never onto a mown
    // cell, a trunk or the dirt: one soft edge for each such neighbour.
    let edges: Vec<Cell> = (list.commands().iter())
        .filter(|command| command.tag.is_some_and(|tag| tag.kind == lawn::EDGE_TAG))
        .map(|command| match &command.op {
            Op::Sprite { pos, .. } => world.map.cell_at(*pos + vec2(1.0, 1.0)).expect("on the map"),
            _ => panic!("not a sprite"),
        })
        .collect();
    let mut expected = 0;
    for mown in [near, dark] {
        for (dc, dr) in [(1i32, 0i32), (-1, 0), (0, -1), (0, 1)] {
            let next = cell((mown.col as i32 + dc) as u32, (mown.row as i32 + dr) as u32);
            if world.map.kind(next) == Some("grass") && !lawn::mown(&world, next) {
                expected += 1;
                assert!(edges.contains(&next), "{next:?}");
            }
        }
    }
    assert_eq!(edges.len(), expected);
    assert!(expected >= 4);
}

#[test]
fn the_mowers_and_the_lawn_are_kept_in_a_save() {
    let mut world = owning(&[Item::PushMower, Item::RidingMower]);
    below_push(&mut world);
    press(&mut world, A);
    held(&mut world, RIGHT, 40);
    assert!(mower::pushing(&world));
    let kept = save::kept(&world);
    assert!(!kept.lawn.cells.is_empty());
    assert!(!kept.mowers.push.expect("kept").held, "kept let go");
    let loaded = World::load(3, logger::Tuning::default(), &Save::of(&kept)).expect("the save loads");
    loaded.check_invariants().expect("the loaded mowers are sound");
    assert_eq!(loaded.lawn, world.lawn);
    assert_eq!(loaded.mowers.push.expect("loaded").at, world.mowers.push.expect("pushed").at);
    assert!(!mower::pushing(&loaded));
    assert_eq!(loaded.mowers.riding.expect("loaded").at, mower::riding_spot(&loaded));
    // A save from before the mowers loads with none, and a bought mower with
    // no place kept stands at its spot.
    let mut old = kept.clone();
    old.mowers = mower::Mowers::default();
    old.lawn = lawn::Lawn::default();
    let loaded = World::load(3, logger::Tuning::default(), &Save::of(&old)).expect("an older save loads");
    assert!(loaded.lawn.cells.is_empty());
    assert_eq!(loaded.mowers.push.expect("at its spot").at, mower::push_spot(&loaded));
    old.bought.retain(|item| !matches!(item, Item::PushMower | Item::RidingMower));
    let loaded = World::load(3, logger::Tuning::default(), &Save::of(&old)).expect("an older save loads");
    assert_eq!(loaded.mowers, mower::Mowers::default());
}
