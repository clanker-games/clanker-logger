//! A log too heavy to lift taken out of the warehouse's stock (D75): onto
//! what stands at the door, the tractor's grapple, the trailer or the sled of
//! the cow led, or else set out on the ground south of the drop zone, a row
//! clear of it, the menu staying open; refused once there is no room outside.

use crate::common;

use common::{A, B, held, no_calls, press, priced, world_at};
use engine::prelude::*;
use logger::hud::{hints, line};
use logger::menu::{Menu, Offer, Tab};
use logger::warehouse::{self, Out, Stored, TakeRefusal};
use logger::{Event, Facing, Piece, Player, Species, Store, World};

fn bar(world: &World) -> String {
    line(&hints(world))
}

fn piece(world: &mut World, species: Species, half_meters: u32) -> Piece {
    Piece { id: world.ids.next_id(), tree: 0, species, half_meters, crown: false }
}

/// The logger standing in the middle of the drop zone, facing the door, with
/// the warehouse's Stock tab open on its first row.
fn at_stock(world: &mut World) {
    let zone = warehouse::drop_zone(&world.map, world.warehouse).center();
    world.player = Player::standing_at((zone.x as i32, zone.y as i32));
    world.player.facing = Facing::Up;
    world.menu = Some(Menu { tab: Tab::Stock, row: 0, store: Store::Warehouse, work: 0 });
}

/// The drop zone's bottom row.
fn zone_bottom(world: &World) -> u32 {
    let zone = warehouse::drop_zone(&world.map, world.warehouse);
    world.map.cell_at(vec2(zone.x, zone.bottom() - 1.0)).unwrap().row
}

#[test]
fn a_log_too_heavy_to_lift_is_set_out_on_the_ground_outside_the_door() {
    let mut world = World::new(1, priced("at_warehouse"));
    let long = piece(&mut world, Species::Pine, 10);
    world.stock = vec![long.clone()];
    press(&mut world, A);
    press(&mut world, common::RIGHT);
    assert_eq!(world.menu.map(|menu| menu.tab), Some(Tab::Stock));
    assert_eq!(logger::menu::offer(&world), Offer::SetOut);
    assert!(bar(&world).starts_with("Z set outside"), "{}", bar(&world));
    let events = no_calls(press(&mut world, A));
    assert_eq!(
        events,
        [Event::TookOut { piece: Some(long.id), good: None, count: 1 }, Event::PutDown { trunk: long.id }]
    );
    assert!(world.stock.is_empty() && world.carry.is_none());
    assert!(world.menu.is_some(), "the menu stays open");
    // It lies south from a row below the zone, a row clear of it, under the
    // zone's middle.
    let trunk = world.trunks.iter().find(|trunk| trunk.id == long.id).unwrap().clone();
    assert_eq!((trunk.toward, trunk.base.row), (Facing::Down, zone_bottom(&world) + 1));
    assert_eq!(trunk.cells(&world.map)[0].row, zone_bottom(&world) + 2);
    let zone = warehouse::drop_zone(&world.map, world.warehouse);
    assert!((trunk.rect(&world.map).center().x - zone.center().x).abs() <= 8.0);
    world.check_invariants().unwrap();
    // Shut, the menu opens again: the log is out of reach of the zone.
    press(&mut world, B);
    assert!(world.menu.is_none());
    press(&mut world, A);
    assert!(world.menu.is_some(), "{}", bar(&world));
}

#[test]
fn logs_set_out_fill_the_spots_beside_each_other_then_are_refused() {
    let mut tuning = priced("at_warehouse");
    tuning.warehouse.capacity = 40;
    let mut world = World::new(1, tuning);
    world.stock = (0..30).map(|_| piece(&mut world, Species::Maple, 20)).collect();
    at_stock(&mut world);
    let mut out = 0;
    loop {
        let before = world.trunks.len();
        let events = no_calls(press(&mut world, A));
        if world.trunks.len() == before {
            assert_eq!(events, [Event::TakeRefused { why: TakeRefusal::NoRoom }]);
            break;
        }
        out += 1;
        assert!(out < 30);
    }
    assert!(out >= 8, "{out} set out");
    assert_eq!(world.stock.len(), 30 - out);
    assert_eq!(logger::menu::offer(&world), Offer::NoRoom);
    assert!(bar(&world).starts_with("no room outside"), "{}", bar(&world));
    // None on another, none on the zone.
    let zone = warehouse::drop_zone(&world.map, world.warehouse);
    let mut seen = Vec::new();
    for trunk in &world.trunks {
        assert!(!trunk.rect(&world.map).overlaps(zone));
        for cell in trunk.cells(&world.map) {
            assert!(!seen.contains(&cell), "{cell:?} under two logs");
            seen.push(cell);
        }
    }
    world.check_invariants().unwrap();
    // A piece light enough still comes out into the arms, the menu shut.
    let short = piece(&mut world, Species::Pine, 4);
    world.stock.push(short.clone());
    let row = warehouse::stored(&world).iter().position(|(what, _)| *what == Stored::Wood(Species::Pine, 4)).unwrap();
    world.menu.as_mut().unwrap().row = row as u32;
    assert_eq!(logger::menu::offer(&world), Offer::TakeOut);
    press(&mut world, A);
    assert_eq!(world.carry.as_ref().map(|piece| piece.id), Some(short.id));
    assert!(world.menu.is_none());
}

#[test]
fn a_log_too_heavy_to_lift_goes_on_the_sled_of_the_cow_led() {
    let mut world = world_at("leading");
    world.trunks.clear();
    let zone = world.map.cell_at(warehouse::drop_zone(&world.map, world.warehouse).center()).unwrap();
    common::walk_to(&mut world, zone, &mut |_| {});
    let long = piece(&mut world, Species::Pine, 22);
    world.stock = vec![long.clone()];
    world.menu = Some(Menu { tab: Tab::Stock, row: 0, store: Store::Warehouse, work: 0 });
    assert_eq!(warehouse::out_to(&world, Stored::Wood(Species::Pine, 22)), Ok(Out::Sled));
    assert_eq!(logger::menu::offer(&world), Offer::LoadSled);
    assert!(bar(&world).starts_with("Z load sled"), "{}", bar(&world));
    let events = no_calls(press(&mut world, A));
    assert!(events.contains(&Event::Loaded { trunk: long.id, kg: 220 }), "{events:?}");
    assert_eq!(world.cow.as_ref().unwrap().load.as_ref().map(|piece| piece.id), Some(long.id));
    world.check_invariants().unwrap();
    // The sled loaded, the next goes outside.
    let next = piece(&mut world, Species::Pine, 22);
    world.stock = vec![next];
    assert!(matches!(warehouse::out_to(&world, Stored::Wood(Species::Pine, 22)), Ok(Out::Ground(_))));
}

/// `start`'s tractor parked unridden east of the drop zone facing `facing`,
/// `dy` below the zone's middle, and the logger at the Stock tab.
fn parked(start: &str, facing: Facing, dx: i32, dy: i32) -> World {
    let mut world = world_at(start);
    let zone = warehouse::drop_zone(&world.map, world.warehouse);
    let at = ((zone.right() as i32) + dx, zone.center().y as i32 + dy);
    if let Some(tractor) = world.tractor.as_mut() {
        (tractor.at, tractor.facing) = (at, facing);
    }
    // The trailer, if on, hitched again behind it, then out of the seat.
    if world.trailer.is_some() {
        logger::trailer::hitch(&mut world, Vec::new());
    }
    held(&mut world, Input::NONE, 1);
    if let Some(tractor) = world.tractor.as_mut() {
        tractor.driven = false;
    }
    at_stock(&mut world);
    world
}

#[test]
fn a_log_too_heavy_to_lift_goes_in_the_grapple_at_the_door() {
    let mut world = parked("grapple", Facing::Left, 18, 0);
    assert!(warehouse::grapple_at_door(&world));
    let long = piece(&mut world, Species::Maple, 28);
    world.stock = vec![long.clone()];
    assert_eq!(logger::menu::offer(&world), Offer::LoadGrapple);
    assert!(bar(&world).starts_with("Z to grapple"), "{}", bar(&world));
    let events = no_calls(press(&mut world, A));
    assert!(events.contains(&Event::Grappled { piece: long.id }), "{events:?}");
    assert_eq!(world.tractor.as_ref().unwrap().jaws.as_ref().map(|piece| piece.id), Some(long.id));
    assert!(world.menu.is_some());
    // The jaws full, the next goes outside.
    assert!(!warehouse::grapple_at_door(&world));
    world.stock = vec![piece(&mut world, Species::Maple, 28)];
    assert_eq!(logger::menu::offer(&world), Offer::SetOut);
    // Parked away from the door, the grapple takes none.
    let mut world = parked("grapple", Facing::Right, 18, 0);
    world.stock = vec![piece(&mut world, Species::Maple, 28)];
    assert!(!warehouse::grapple_at_door(&world));
}

#[test]
fn a_log_too_heavy_to_lift_goes_on_the_trailer_at_the_door() {
    let mut world = parked("winch", Facing::Right, 40, 14);
    world.trunks.clear();
    if let Some(trailer) = world.trailer.as_mut() {
        trailer.load.clear();
    }
    assert!(warehouse::trailer_at_door(&world), "{:?}", world.trailer);
    let long = piece(&mut world, Species::Pine, 22);
    world.stock = vec![long.clone()];
    assert_eq!(logger::menu::offer(&world), Offer::LoadTrailer);
    assert!(bar(&world).starts_with("Z load trailer"), "{}", bar(&world));
    let events = no_calls(press(&mut world, A));
    assert!(events.contains(&Event::Winched { piece: long.id, load: 1 }), "{events:?}");
    assert_eq!(world.trailer.as_ref().unwrap().load.len(), 1);
    world.check_invariants().unwrap();
    // Full, it takes no more, and the next goes outside.
    let capacity = world.tuning.trailer.capacity as usize;
    while world.trailer.as_ref().unwrap().load.len() < capacity {
        let more = piece(&mut world, Species::Pine, 22);
        world.trailer.as_mut().unwrap().load.push(more);
    }
    world.stock = vec![piece(&mut world, Species::Pine, 22)];
    assert_eq!(logger::menu::offer(&world), Offer::SetOut);
}
