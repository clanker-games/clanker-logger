//! Saving (D29): the morning sleep brings saves the game, and a load wakes the
//! logger at home on that morning with what was kept: the day, the money, the
//! stock, the board, what was bought, the saplings, the woods as they were left,
//! and the log on the sled.

use crate::common;

use common::{held, priced, tuning_at, world_at};
use engine::prelude::*;
use logger::save::{self, Kept, LOAD_START};
use logger::scenarios::tree_to_fell;
use logger::{Event, Facing, Item, Piece, Species, Tuning, World, clock, cow, felling};

/// `evening`'s script that opens the menu, turns to its Sleep tab and sleeps,
/// then waits through the fade.
const SLEEP: &str = "a wait right wait right wait right wait right wait a wait:150";

/// A world with something of everything a save keeps: `grove` a morning on, its
/// oldest sapling grown into a pine, a map pine felled north into a stump and a
/// trunk, money, a piece in stock, the cow and the bigger warehouse bought, and a
/// log on the sled.
fn lived_in() -> World {
    let mut world = World::new(1, priced("grove"));
    let mut events = Vec::new();
    clock::morning(&mut world, false, &mut events);
    assert!(events.iter().any(|event| matches!(event, Event::TreeGrown { .. })), "{events:?}");
    let index = tree_to_fell(&world, Facing::Up, true).expect("a tree to fell north");
    felling::fell(&mut world, index, Facing::Up, &mut events);
    world.money = 345;
    let piece = |world: &mut World, half_meters| Piece {
        id: world.ids.next_id(),
        species: Species::Pine,
        tree: 0,
        half_meters,
        crown: false,
    };
    let stocked = piece(&mut world, 6);
    world.stock.push(stocked);
    world.bought.extend([Item::Cow, Item::Capacity]);
    cow::arrive(&mut world);
    let log = piece(&mut world, 16);
    world.cow.as_mut().expect("the cow arrived").load = Some(log);
    if let Err(problem) = world.check_invariants() {
        panic!("the world lived in: {problem}");
    }
    world
}

/// Every cell's kind, row by row.
fn kinds(map: &Map) -> Vec<Option<String>> {
    (0..map.height())
        .flat_map(|row| (0..map.width()).map(move |col| Cell::new(col, row)))
        .map(|cell| map.kind(cell).map(str::to_string))
        .collect()
}

#[test]
fn only_the_morning_sleep_brings_saves() {
    assert!(World::saves(&Event::Morning { day: 2, slept: true }));
    assert!(!World::saves(&Event::Morning { day: 2, slept: false }));
    assert!(!World::saves(&Event::Slept { day: 1 }), "the save waits for the morning's bookkeeping");
}

#[test]
fn a_sleep_saves_the_morning_it_brings_and_the_save_loads() {
    let run = Run::<World>::new(1, priced("evening"), Script::parse_inline(SLEEP).unwrap());
    if let Err(failure) = check_per_step(&run) {
        panic!("{failure:?}");
    }
    let mut runner = run.runner();
    runner.run_to(run.end());
    let saving: Vec<u64> = (runner.events().iter())
        .filter(|framed| World::saves(&framed.event))
        .map(|framed| framed.frame)
        .collect();
    assert_eq!(saving.len(), 1, "one save, at the morning: {saving:?}");
    let world = runner.into_state();
    assert_eq!(world.clock.day, 2);
    let kept: Kept = world.save().expect("the game saves").read().unwrap();
    assert_eq!((kept.day, kept.money), (2, world.money));
    assert_eq!((&kept.stock, &kept.orders), (&world.stock, &world.orders), "the board after the rotation");
    assert_eq!((&kept.stumps, &kept.trunks), (&world.stumps, &world.trunks));
}

#[test]
fn a_load_gives_the_kept_parts_back_waking_at_home() {
    let world = lived_in();
    let save = world.save().expect("the game saves");
    // Another seed and the tuning's own start: neither changes what was kept.
    let loaded = World::load(7, Tuning::default(), &save).expect("the save loads");
    if let Err(problem) = loaded.check_invariants() {
        panic!("the world loaded: {problem}");
    }
    assert_eq!(loaded.save(), Some(save.clone()), "a load saves what it loaded");

    assert_eq!((loaded.clock.day, loaded.clock.tick, loaded.clock.sleep), (world.clock.day, 0, None));
    assert_eq!((loaded.money, &loaded.stock), (345, &world.stock));
    assert_eq!((&loaded.orders, &loaded.bought), (&world.orders, &world.bought));
    assert_eq!(loaded.saplings, world.saplings);
    assert_eq!((&loaded.planted, &loaded.stumps), (&world.planted, &world.stumps));
    assert_eq!(loaded.trunks, world.trunks);
    let standing = |world: &World| -> Vec<_> {
        (world.trees.iter()).map(|tree| (tree.id, tree.species, tree.trunk, tree.look)).collect()
    };
    assert_eq!(standing(&loaded), standing(&world), "the same trees, the grown one among them");
    assert!(kinds(&loaded.map) == kinds(&world.map), "every cell of the map as it was left");
    assert_eq!(loaded.ids.count(), world.ids.count());

    // Waking at home: in front of the door, the cow in the yard with its log.
    let start = World::new(1, tuning_at(LOAD_START));
    assert_eq!(loaded.player, start.player);
    assert!(loaded.menu.is_none() && loaded.carry.is_none() && loaded.cut.is_none());
    let cow = loaded.cow.as_ref().expect("the cow, bought");
    assert!(!cow.led);
    assert_eq!(cow.load, world.cow.as_ref().unwrap().load);
    assert_eq!(loaded.tuning, Tuning::default(), "the tuning as given, its start too");
}

#[test]
fn a_loaded_game_plays_on() {
    let save = lived_in().save().unwrap();
    let run = Run::<World> {
        start: Start::Save {
            seed: 1,
            tuning: priced("clearing"),
            save,
        },
        script: Script::parse_inline("right:30 down:60 a:30 wait:30").unwrap(),
        tuning_changes: Vec::new(),
    };
    if let Err(failure) = check_per_step(&run) {
        panic!("{failure:?}");
    }
}

#[test]
fn a_save_missing_fields_loads_them_as_a_new_game_has_them() {
    let save = Save::of(&MoneyOnly { money: 120 });
    let loaded = World::load(1, Tuning::default(), &save).expect("an old save loads");
    assert_eq!((loaded.money, loaded.clock.day), (120, 1));
    assert!(loaded.stock.is_empty() && loaded.bought.is_empty());
    let fresh = world_at(LOAD_START);
    assert_eq!(loaded.trees.len(), fresh.trees.len(), "the woods of a new game");
}

#[test]
fn a_save_newer_than_the_game_is_refused() {
    let kept = Kept {
        version: save::VERSION + 1,
        ..Kept::default()
    };
    let error = World::load(1, Tuning::default(), &Save::of(&kept)).unwrap_err();
    assert!(error.contains("newer"), "{error}");
}

#[test]
fn sleeping_in_the_world_held_saves_nothing_until_morning() {
    let mut world = World::new(1, priced("evening"));
    common::press(&mut world, common::A);
    for _ in 0..4 {
        common::press(&mut world, common::RIGHT);
    }
    let events = held(&mut world, common::A, 1);
    assert!(!events.iter().any(World::saves), "falling asleep: {events:?}");
    let fade = world.tuning.clock.fade_steps();
    let events = held(&mut world, Input::NONE, 2 * fade);
    assert_eq!(events.iter().filter(|event| World::saves(event)).count(), 1, "{events:?}");
}

/// A save written before most of `Kept`'s fields: only its money.
#[derive(serde::Serialize)]
struct MoneyOnly {
    money: u32,
}

/// The shipped player's Esc menu offers `Save` only to a game that saves at
/// any frame (the engine's A138). This one saves at sleep alone (D50), so its
/// menu is `Resume`, `Sound` and `Exit`.
#[test]
fn the_esc_menu_has_no_save() {
    const { assert!(!<World as Game>::SAVE_ANYWHERE, "a save anywhere would wake mid-day saves at that morning") }
}

/// A slot on the engine's title screen (its A147, D92) says the day the save
/// wakes to and the money, short enough for its row.
#[test]
fn three_save_slots_and_a_slots_line_of_the_day_and_the_money() {
    assert_eq!(World::SLOTS, 3);
    let mut world = lived_in();
    world.clock.day = 12;
    let line = world.summary().expect("a line");
    assert_eq!(line, "Day 12, $345");
    assert!(line.len() <= 19, "{line} is too long for a slot's row");
}
