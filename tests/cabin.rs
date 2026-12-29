//! The cabin (M14, D79): a ruin on the far bank from the start, never bought;
//! its zone taking the logs it still needs by hand, from the sled, the truck,
//! the grapple and the trailer, a log of another length refused and kept; the
//! last making it whole at once; sleep at its door from dusk to dawn, refused
//! by day; a save waking the logger at its door, and home again once they
//! sleep at the warehouse; and older saves a ruin with a home bed.

use crate::common;

use common::{A, B, RIGHT, SHIFT, held, press, world_at};
use engine::prelude::*;
use logger::cabin::{self, Bed};
use logger::hud::{hints, line};
use logger::{Event, Facing, Piece, Tab, World, save};

/// The hint bar as one line.
fn bar(world: &World) -> String {
    line(&hints(world))
}

/// Whether the frame draws anything tagged `kind`.
fn drawn(world: &World, kind: &str) -> bool {
    let list = common::draw_list(world);
    list.commands().iter().any(|c| c.tag.is_some_and(|tag| tag.kind == kind))
}

/// A piece of pine `half_meters` long, with its own id.
fn piece(id: u32, half_meters: u32) -> Piece {
    let like = Piece::of(&world_at("pieces").trunks[0]);
    Piece {
        id: 90_000 + id,
        half_meters,
        crown: false,
        ..like
    }
}

/// `world` driven by a vehicle put down in the cabin's zone, facing down, a
/// step later.
fn park_in_zone(world: &mut World) {
    let zone = cabin::zone(&world.map).center();
    let at = (zone.x as i32, zone.y as i32 + 4);
    let in_truck = logger::truck::driving(world);
    if let Some(truck) = world.truck.as_mut().filter(|_| in_truck) {
        (truck.at, truck.facing) = (at, Facing::Down);
    } else if let Some(tractor) = world.tractor.as_mut() {
        (tractor.at, tractor.facing) = (at, Facing::Down);
    }
    held(world, Input::NONE, 1);
}

/// The logs the cabin needs by default, but `left`, put on its pile.
fn all_but(world: &mut World, left: &[u32]) {
    let mut needs = world.tuning.cabin.half_meters();
    for &length in left {
        let index = needs.iter().position(|&need| need == length).expect("a length it needs");
        needs.remove(index);
    }
    world.cabin.logs = needs.into_iter().enumerate().map(|(id, length)| piece(500 + id as u32, length)).collect();
}

#[test]
fn the_cabin_stands_as_a_ruin_on_its_site_from_the_start() {
    let world = world_at("clearing");
    let site = cabin::site(&world.map).expect("the map has the cabin's site");
    assert!(site.col > 200 && site.row > 140, "on the far bank: {site:?}");
    for cell in cabin::cells(&world.map, cabin::HOUSE) {
        assert!(world.map.is_solid(cell), "{cell:?}");
    }
    assert!(!world.cabin.whole);
    assert_eq!(world.tuning.cabin.half_meters(), [8, 8, 5, 5, 5, 3, 3, 3]);
    world.check_invariants().unwrap();

    let world = world_at("cabin");
    assert!(cabin::in_zone(&world));
    assert_eq!(bar(&world), "cabin 2x4 3x2.5 3x1.5 m");
    assert!(drawn(&world, cabin::CABIN_TAG));
    assert!(drawn(&world, cabin::ZONE_TAG));
    assert_eq!(cabin::sprite(&world), "cabin_ruin");
}

#[test]
fn a_log_it_needs_goes_on_the_pile_and_another_length_is_refused() {
    let mut world = world_at("cabin");
    world.carry = Some(piece(1, 6));
    assert_eq!(bar(&world), "cabin needs no 3 m");
    let events = common::no_calls(press(&mut world, A));
    assert_eq!(events, [Event::CabinRefused { piece: 90_001, half_meters: 6 }]);
    assert_eq!(world.carry.as_ref().map(|piece| piece.id), Some(90_001), "the piece stays carried");

    world.carry = Some(piece(2, 5));
    assert!(bar(&world).starts_with("Z fix cabin"), "{}", bar(&world));
    let events = common::no_calls(press(&mut world, A));
    assert_eq!(events, [Event::CabinLog { piece: 90_002, left: 7 }]);
    assert!(world.carry.is_none());
    assert_eq!(world.cabin.logs.len(), 1);
    assert_eq!(bar(&world), "cabin 2x4 2x2.5 3x1.5 m");
    assert!(drawn(&world, cabin::PILE_TAG));
    world.check_invariants().unwrap();

    // A fourth of 2.5 m is one more than it needs.
    all_but(&mut world, &[8]);
    world.carry = Some(piece(3, 5));
    let events = common::no_calls(press(&mut world, A));
    assert_eq!(events, [Event::CabinRefused { piece: 90_003, half_meters: 5 }]);
}

#[test]
fn the_sled_the_truck_the_grapple_and_the_trailer_bring_what_it_needs() {
    // The sled's 4 m log, led into the zone.
    let mut world = world_at("hauling");
    world.cow.as_mut().unwrap().load = Some(piece(1, 8));
    let zone = cabin::zone(&world.map).center();
    world.player = logger::Player::standing_at((zone.x as i32, zone.y as i32));
    assert!(bar(&world).starts_with("Z fix cabin"), "{}", bar(&world));
    let events = common::no_calls(press(&mut world, A));
    assert_eq!(events, [Event::CabinLog { piece: 90_001, left: 7 }]);
    assert!(world.cow.as_ref().unwrap().load.is_none());

    // The truck's pieces: those it needs come off, a 3 m one stays on.
    let mut world = world_at("truck_loaded");
    world.truck.as_mut().unwrap().load = vec![piece(1, 6), piece(2, 8), piece(3, 3), piece(4, 3)];
    park_in_zone(&mut world);
    assert!(cabin::in_zone(&world));
    assert!(bar(&world).starts_with("Z fix cabin 3"), "{}", bar(&world));
    let events = common::no_calls(press(&mut world, A));
    assert_eq!(
        events,
        [
            Event::CabinLog { piece: 90_002, left: 7 },
            Event::CabinLog { piece: 90_003, left: 6 },
            Event::CabinLog { piece: 90_004, left: 5 },
        ]
    );
    assert_eq!(world.truck.as_ref().unwrap().load, [piece(1, 6)]);
    // Only the 3 m piece left: refused, and it stays.
    let events = common::no_calls(press(&mut world, A));
    assert_eq!(events, [Event::CabinRefused { piece: 90_001, half_meters: 6 }]);
    assert_eq!(world.truck.as_ref().unwrap().load.len(), 1);

    // The grapple's log.
    let mut world = world_at("grapple");
    world.tractor.as_mut().unwrap().jaws = Some(piece(5, 8));
    park_in_zone(&mut world);
    assert!(bar(&world).contains("fix cabin"), "{}", bar(&world));
    let events = common::no_calls(press(&mut world, A));
    assert_eq!(events, [Event::CabinLog { piece: 90_005, left: 7 }]);
    assert!(logger::grapple::held(&world).is_none());

    // The trailer's logs, a whole trunk among them left on.
    let mut world = world_at("trailer");
    let trunk = Piece::of(&world_at("by_trunk").trunks[0]);
    logger::trailer::hitch(&mut world, vec![piece(6, 8), trunk.clone()]);
    park_in_zone(&mut world);
    assert!(logger::trailer::at_cabin(&world));
    assert!(bar(&world).starts_with("Shift fix cabin"), "{}", bar(&world));
    let events = common::no_calls(press(&mut world, SHIFT));
    assert_eq!(events, [Event::CabinLog { piece: 90_006, left: 7 }]);
    assert_eq!(world.trailer.as_ref().unwrap().load, [trunk]);
}

#[test]
fn the_last_log_makes_it_whole_at_once() {
    let mut world = world_at("cabin");
    all_but(&mut world, &[3]);
    world.carry = Some(piece(1, 3));
    let events = common::no_calls(press(&mut world, A));
    assert_eq!(events, [Event::CabinLog { piece: 90_001, left: 0 }, Event::CabinRepaired]);
    assert!(world.cabin.whole);
    assert!(world.cabin.logs.is_empty(), "the pile used up");
    assert!(!cabin::in_zone(&world), "no zone once whole");
    assert_eq!(cabin::sprite(&world), "cabin");
    assert!(!drawn(&world, cabin::ZONE_TAG));
    for cell in cabin::cells(&world.map, cabin::HOUSE) {
        assert!(world.map.is_solid(cell), "{cell:?}");
    }
    world.check_invariants().unwrap();
}

#[test]
fn its_door_sleeps_from_dusk_and_refuses_by_day() {
    let mut world = world_at("cabin_whole");
    world.clock.tick = 0;
    assert!(cabin::at_door(&world));
    assert_eq!(bar(&world), "sleep after dusk");
    let events = common::no_calls(press(&mut world, A));
    assert_eq!(events, [Event::SleepRefused]);
    assert_eq!(world.cabin.bed, Bed::Home);

    let mut world = world_at("cabin_whole");
    assert_eq!(bar(&world), "Z sleep");
    let events = common::no_calls(press(&mut world, A));
    assert_eq!(events, [Event::Slept { day: 1 }]);
    assert_eq!(world.cabin.bed, Bed::Cabin);
    // A ruin's door is no bed.
    let mut ruin = world_at("cabin");
    ruin.clock.tick = ruin.tuning.clock.bounds()[0];
    assert!(!cabin::at_door(&ruin));
    assert!(common::no_calls(press(&mut ruin, A)).is_empty());
}

/// M14's check, the cabin's half: from `cabin`, its logs brought by hand, by
/// the sled and by the truck, a wrong length refused, the cabin whole, a sleep
/// at its door at dusk, and a load of that morning's save waking the logger
/// there; a sleep at the warehouse makes home the bed again.
#[test]
fn the_cabin_fixed_up_and_slept_in_wakes_the_logger_at_its_door() {
    let mut world = world_at("cabin");
    // By hand: the three of 1.5 m and one of 3 m, refused.
    world.carry = Some(piece(1, 6));
    assert!(matches!(common::no_calls(press(&mut world, A))[..], [Event::CabinRefused { .. }]));
    for id in 2..5 {
        world.carry = Some(piece(id, 3));
        press(&mut world, A);
        world.carry = Some(piece(id + 10, 5));
        press(&mut world, A);
    }
    assert_eq!(cabin::needed(&world), [8, 8]);
    // A 4 m log on the sled.
    let mut sled = world_at("hauling");
    sled.cow.as_mut().unwrap().load = Some(piece(20, 8));
    world.cow = sled.cow;
    world.bought = sled.bought;
    world.carry = None;
    press(&mut world, A);
    assert_eq!(cabin::needed(&world), [8]);
    // The last on the truck.
    let mut truck = world_at("truck_loaded");
    truck.truck.as_mut().unwrap().load = vec![piece(21, 8)];
    let site = cabin::site(&world.map).unwrap();
    truck.cabin = world.cabin.clone();
    truck.player = logger::Player::on_cell(&truck.map, site);
    let mut world = truck;
    park_in_zone(&mut world);
    let events = common::no_calls(press(&mut world, A));
    assert!(events.contains(&Event::CabinRepaired), "{events:?}");

    // Out of the truck, at the door at dusk, to sleep.
    press(&mut world, B);
    assert!(!logger::truck::riding(&world), "out of the truck");
    world.player = logger::Player::on_cell(&world.map, site);
    world.player.facing = Facing::Up;
    world.clock.tick = world.tuning.clock.bounds()[0];
    held(&mut world, Input::NONE, 1);
    assert!(cabin::at_door(&world), "{:?}", world.player.feet());
    press(&mut world, A);
    let mut morning = false;
    for _ in 0..600 {
        let events = held(&mut world, Input::NONE, 1);
        if events.iter().any(save::saves) {
            morning = true;
            break;
        }
    }
    assert!(morning, "the morning comes and saves");
    let kept = save::kept(&world);
    assert!(kept.cabin.whole);
    assert_eq!(kept.cabin.bed, Bed::Cabin);
    let loaded = World::load(1, common::tuning_at("clearing"), &Save::of(&kept)).unwrap();
    loaded.check_invariants().unwrap();
    assert!(loaded.cabin.whole);
    assert_eq!(loaded.map.cell_at(loaded.player.feet() - vec2(0.0, 1.0)), Some(site));
    assert!(cabin::at_door(&loaded));

    // A sleep at the warehouse makes home the bed again.
    let mut home = world_at("evening");
    home.cabin = loaded.cabin.clone();
    press(&mut home, A);
    for _ in 0..4 {
        press(&mut home, RIGHT);
    }
    assert_eq!(home.menu.map(|menu| menu.tab), Some(Tab::Sleep));
    press(&mut home, A);
    assert_eq!(home.cabin.bed, Bed::Home);
}

#[test]
fn a_save_keeps_the_pile_and_older_saves_load_a_ruin_and_a_home_bed() {
    let mut world = world_at("cabin");
    all_but(&mut world, &[8, 3]);
    let loaded = World::load(1, common::tuning_at("clearing"), &Save::of(&save::kept(&world))).unwrap();
    loaded.check_invariants().unwrap();
    assert_eq!(loaded.cabin.logs, world.cabin.logs);
    assert!(!loaded.cabin.whole);
    // Home, not the cabin, for a save without one.
    let start = world_at("clearing").player.feet();
    assert_eq!(loaded.player.feet(), start);

    let save = read_save::<World>(include_str!("saves/v1_homestead.json")).expect("a save file of this game");
    let loaded = World::load(1, common::tuning_at("clearing"), &save).unwrap();
    assert_eq!(loaded.cabin, logger::Cabin::default());
}
