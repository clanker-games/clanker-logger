//! The rail station (M15, D7, D66): bought at the sign on its site and
//! standing at once; its flatcar loaded in its zone by hand, from the sled,
//! the trailer, the grapple and the truck, up to its capacity; every
//! northbound train stopping for the car's logs and taking them on its last
//! car, and laying them on the log deck by the homestead's crossing (D74), as
//! many as it has room for, the rest left on the car, and a log that no
//! longer fits sold as scrap; a bare car passed by; sleep bringing the night's
//! load home; the deck laid where the woods were; and the car kept in a save.
//! The sign then sells a second flatcar and a third (D85), coupled north of
//! the first on a longer siding, the zone beside them, loaded in turn and
//! carried home on the train's last cars.

use crate::common;

use common::{A, SHIFT, held, press, world_at};
use engine::prelude::*;
use logger::hud::{hints, line};
use logger::{Event, Facing, Item, Piece, RailTuning, World, log_deck, rail, save, station, warehouse};

/// The hint bar as one line.
fn bar(world: &World) -> String {
    line(&hints(world))
}

/// Whether the frame draws anything tagged `kind`.
fn drawn(world: &World, kind: &str) -> bool {
    let list = common::draw_list(world);
    list.commands().iter().any(|c| c.tag.is_some_and(|tag| tag.kind == kind))
}

/// Steps `world` with no buttons until `event` comes, at most `steps`, every
/// step checked; the events up to it.
fn until(world: &mut World, steps: u32, event: fn(&Event) -> bool) -> Vec<Event> {
    let mut events = Vec::new();
    for _ in 0..steps {
        events.extend(held(world, Input::NONE, 1));
        if events.iter().any(event) {
            return common::no_calls(events);
        }
    }
    panic!("no such event in {steps} steps: {:?}", common::no_calls(events));
}

/// `world` driven by a vehicle put down in the station's zone, facing down,
/// a step later, the logger seated in it.
fn park_in_zone(world: &mut World) {
    let zone = station::zone(&world.map).center();
    let at = (zone.x as i32, zone.y as i32);
    let in_truck = logger::truck::driving(world);
    if let Some(truck) = world.truck.as_mut().filter(|_| in_truck) {
        (truck.at, truck.facing) = (at, Facing::Down);
    } else if let Some(tractor) = world.tractor.as_mut() {
        (tractor.at, tractor.facing) = (at, Facing::Down);
    }
    held(world, Input::NONE, 1);
}

#[test]
fn the_station_is_bought_at_its_sign_and_stands_at_once() {
    let mut world = world_at("station");
    world.check_invariants().unwrap();
    assert!(!station::owned(&world));
    assert_eq!(bar(&world), "Z buy station $4000");
    assert!(drawn(&world, station::SIGN_TAG));
    assert!(!drawn(&world, station::STATION_TAG));
    let events = common::no_calls(press(&mut world, A));
    assert_eq!(
        events,
        [Event::Bought {
            item: Item::Station,
            price: 4000,
            money: 0
        }]
    );
    assert!(station::owned(&world));
    assert_eq!(world.station.as_ref().map(|station| station.car.len()), Some(0));
    for cell in station::solid(&world.map) {
        assert!(world.map.is_solid(cell), "{cell:?}");
    }
    // The sign stays, selling the second flatcar (D85).
    assert!(drawn(&world, station::SIGN_TAG));
    for kind in [station::STATION_TAG, station::SIDING_TAG, station::CAR_TAG, station::ZONE_TAG, station::STATION_SHADOW_TAG] {
        assert!(drawn(&world, kind), "{kind}");
    }
    // The siding stands beside the line, the car between the depot and the
    // ballast, and the loading zone between them.
    let track = rail::track(&world.map);
    let (car, zone) = (station::car_rect(&world.map), station::zone(&world.map));
    assert!(car.x > track.right() && car.x - track.right() < 32.0, "{car:?} {track:?}");
    assert!(zone.x >= car.right() && zone.right() < station::rect(&world.map, station::HOUSE).x);
    assert_eq!(bar(&world), "car 2: short $3000");
}

#[test]
fn the_station_is_refused_short_of_the_money_or_with_its_site_taken() {
    let mut world = world_at("station");
    world.money = 3000;
    assert_eq!(bar(&world), "station: short $1000");
    let events = common::no_calls(press(&mut world, A));
    assert_eq!(
        events,
        [Event::PurchaseRefused {
            item: Item::Station,
            price: 4000,
            money: 3000
        }]
    );
    assert!(!station::owned(&world));
    // A trunk lying over the car's cells: bought, the site roped off (D100).
    let mut world = world_at("station");
    let mut trunk = world_at("by_trunk").trunks.remove(0);
    let car = station::cells(&world.map, station::CAR)[0];
    trunk.base = car;
    trunk.toward = Facing::Down;
    world.trunks.push(trunk);
    let events = common::no_calls(press(&mut world, A));
    assert!(matches!(events[..], [Event::Bought { .. }, Event::LotRoped { item: Item::Station, .. }]), "{events:?}");
    assert!(!station::owned(&world));
    assert_eq!((world.money, &world.roped[..]), (0, &[Item::Station][..]));
    // The sign says what is in the way, and a second press buys nothing.
    assert_eq!(logger::hud::line(&logger::hud::hints(&world)), "station: move the log");
    assert!(common::no_calls(press(&mut world, A)).is_empty());
    // The trunk gone, it is built.
    world.trunks.pop();
    let events = common::no_calls(press(&mut world, Input::NONE));
    assert_eq!(events, [Event::LotCleared { item: Item::Station }]);
    assert!(station::owned(&world) && world.roped.is_empty());
    world.check_invariants().unwrap();
}

#[test]
fn the_car_takes_logs_in_its_zone_up_to_its_capacity() {
    let mut world = world_at("station_built");
    world.check_invariants().unwrap();
    assert!(station::in_zone(&world));
    assert_eq!(bar(&world), "Z load car 0/6");
    let id = world.carry.as_ref().unwrap().id;
    let events = common::no_calls(press(&mut world, A));
    assert_eq!(events, [Event::CarLoaded { piece: id, load: 1 }]);
    assert!(world.carry.is_none());
    assert!(world.stock.is_empty(), "the car's logs are not the stock's");
    assert!(drawn(&world, station::LOAD_TAG));
    // With empty hands the zone says what is on the car and when the next
    // train north comes.
    assert!(bar(&world).starts_with("car 1/6  train "), "{}", bar(&world));
    // A full car refuses one more.
    let piece = world.station.as_ref().unwrap().car[0].clone();
    world.station.as_mut().unwrap().car = (0..6).map(|id| Piece { id: 90_000 + id, ..piece.clone() }).collect();
    world.carry = Some(Piece { id: 9999, ..piece });
    assert!(bar(&world).starts_with("car full 6/6"), "{}", bar(&world));
    let events = common::no_calls(press(&mut world, A));
    assert_eq!(events, [Event::CarFull { piece: 9999 }]);
    assert!(world.carry.is_some());
}

#[test]
fn the_sled_the_trailer_the_grapple_and_the_truck_load_the_car() {
    // The sled's whole trunk, led into the zone.
    let mut world = world_at("hauling");
    world.bought.push(Item::Station);
    station::build(&mut world);
    let zone = station::zone(&world.map).center();
    world.player = logger::Player::standing_at((zone.x as i32, zone.y as i32));
    assert_eq!(bar(&world), "Z load car 0/6  X put down");
    let id = world.cow.as_ref().and_then(|cow| cow.load.as_ref()).unwrap().id;
    let events = common::no_calls(press(&mut world, A));
    assert_eq!(events, [Event::CarLoaded { piece: id, load: 1 }]);
    assert!(world.cow.as_ref().unwrap().load.is_none());

    // The truck's pieces, driven into the zone.
    let mut world = world_at("truck_loaded");
    world.bought.push(Item::Station);
    station::build(&mut world);
    park_in_zone(&mut world);
    assert!(station::in_zone(&world));
    assert!(bar(&world).starts_with("Z load car 4"), "{}", bar(&world));
    let first = world.truck.as_ref().unwrap().load[0].id;
    let events = common::no_calls(press(&mut world, A));
    assert_eq!(events, [Event::CarLoaded { piece: first, load: 4 }]);
    assert!(world.truck.as_ref().unwrap().load.is_empty());

    // The grapple's log, a whole trunk, carried into the zone.
    let mut world = world_at("grapple");
    world.bought.push(Item::Station);
    station::build(&mut world);
    press(&mut world, A);
    let id = logger::grapple::held(&world).expect("the grapple holds the trunk").id;
    park_in_zone(&mut world);
    assert!(bar(&world).starts_with("Z load car 0/6"), "{}", bar(&world));
    let events = common::no_calls(press(&mut world, A));
    assert_eq!(events, [Event::CarLoaded { piece: id, load: 1 }]);
    assert!(logger::grapple::held(&world).is_none());

    // The trailer's logs, towed into the zone, as many as the car has room
    // for.
    let mut world = world_at("trailer");
    world.bought.push(Item::Station);
    station::build(&mut world);
    let pieces: Vec<Piece> = world_at("pieces").trunks.iter().map(Piece::of).take(3).collect();
    logger::trailer::hitch(&mut world, pieces.clone());
    assert!(world.trailer.is_some(), "the trailer is on");
    let filler = pieces[0].clone();
    world.station.as_mut().unwrap().car = (0..4).map(|id| Piece { id: 90_000 + id, ..filler.clone() }).collect();
    park_in_zone(&mut world);
    assert!(logger::trailer::at_car(&world));
    assert!(bar(&world).starts_with("Shift load car 2"), "{}", bar(&world));
    let events = common::no_calls(press(&mut world, SHIFT));
    assert_eq!(events, [Event::CarLoaded { piece: pieces[0].id, load: 6 }]);
    assert_eq!(world.trailer.as_ref().unwrap().load, pieces[2..]);
}

#[test]
fn a_northbound_train_stops_for_the_cars_logs_and_brings_them_home() {
    let mut world = world_at("station_loaded");
    world.check_invariants().unwrap();
    let loaded: Vec<u32> = world.station.as_ref().unwrap().car.iter().map(|piece| piece.id).collect();
    assert_eq!(loaded.len(), 4);
    assert_eq!(bar(&world), "car 4/6  train 0:01  coal 10");
    let events = until(&mut world, 900, |event| matches!(event, Event::TrainCalled { .. }));
    assert!(!events.iter().any(|event| matches!(event, Event::TrainHeld { .. })));
    // It stands with its last car beside the station's, and whistles.
    let train = world.rail.train.clone().expect("the train is out");
    assert_eq!(train.heading, Facing::Up);
    let parts = rail::parts(&train, &world.map, &world.tuning);
    let (last, _) = parts.last().unwrap();
    assert_eq!(last.center().y, station::car_rect(&world.map).center().y);
    let wait = RailTuning::steps(world.tuning.station.wait);
    let nose = train.nose;
    let events = until(&mut world, wait + 2, |event| matches!(event, Event::Shipped { .. }));
    assert!(events.contains(&Event::Shipped { pieces: 4 }), "{events:?}");
    assert_eq!(world.rail.train.as_ref().unwrap().nose, nose, "it stood the whole wait");
    // The logs ride on its last car, drawn there, and the car is bare.
    let cargo: Vec<u32> = world.rail.train.as_ref().unwrap().cargo.iter().map(|piece| piece.id).collect();
    assert_eq!(cargo, loaded);
    assert_eq!(station::load(&world), 0);
    assert!(drawn(&world, station::LOAD_TAG));
    // It stops again past the crossing, its last car beside the log deck,
    // the track open behind it, and lays them there, not into stock (D74).
    until(&mut world, 1500, |event| matches!(event, Event::TrainCalled { .. }));
    let train = world.rail.train.clone().unwrap();
    let parts = rail::parts(&train, &world.map, &world.tuning);
    let (last, _) = parts.last().unwrap();
    assert_eq!(last.center().y, log_deck::rect(&world.map).center().y);
    assert!(!world.rail.closed(), "the track is open behind it");
    let events = until(&mut world, wait + 2, |event| matches!(event, Event::ShipmentIn { .. }));
    assert_eq!(
        events.last(),
        Some(&Event::ShipmentIn {
            pieces: 4,
            deck: 4,
            scrapped: 0,
            pay: 0,
            money: 0
        })
    );
    assert!(world.stock.is_empty());
    let deck: Vec<u32> = world.trunks.iter().map(|trunk| trunk.id).collect();
    assert_eq!(deck, loaded);
    assert_eq!(log_deck::logs(&world), 4);
    // Each lies north and south, all on the deck's dirt, none on another.
    let area = log_deck::cells(&world.map);
    let mut seen = Vec::new();
    for trunk in &world.trunks {
        assert_eq!(trunk.toward, Facing::Down);
        for cell in trunk.cells(&world.map) {
            assert!(area.contains(&cell), "{cell:?} off the deck");
            assert!(!seen.contains(&cell), "{cell:?} under two logs");
            seen.push(cell);
        }
    }
    assert!(world.rail.train.as_ref().unwrap().cargo.is_empty());
    world.check_invariants().unwrap();
    until(&mut world, 600, |event| matches!(event, Event::TrainPassed { .. }));
}

#[test]
fn a_bare_car_is_passed_by_and_a_train_south_never_stops() {
    // North with the car bare: it never stops at the station.
    let mut world = world_at("station_loaded");
    world.station.as_mut().unwrap().car.clear();
    let mut events = Vec::new();
    let mut stood = false;
    for _ in 0..900 {
        events.extend(held(&mut world, Input::NONE, 1));
        stood |= world.rail.train.as_ref().is_some_and(|train| train.moved == 0 && train.bells == 0 && train.age > 0);
        if events.iter().any(|event| matches!(event, Event::TrainPassed { .. })) {
            break;
        }
    }
    assert!(!stood, "the train stood still");
    assert!(!events.iter().any(|event| matches!(event, Event::TrainCalled { .. } | Event::Shipped { .. })));
    // South with the car loaded: it runs past, and the logs wait.
    let mut world = world_at("station_loaded");
    world.rail.next = Facing::Down;
    let events = until(&mut world, 1500, |event| matches!(event, Event::TrainPassed { .. }));
    assert!(!events.iter().any(|event| matches!(event, Event::TrainCalled { .. } | Event::Shipped { .. })));
    assert_eq!(station::load(&world), 4);
}

/// `count` logs like `like` lying on the deck, each a whole lane, from the
/// rails west.
fn fill_deck(world: &mut World, like: &Piece, count: u32) {
    let pieces: Vec<Piece> = (0..count).map(|id| Piece { id: 90_000 + id, half_meters: 4, ..like.clone() }).collect();
    let spots = log_deck::spots(world, &pieces);
    assert_eq!(spots.len() as u32, count);
    world.trunks.extend(spots);
}

#[test]
fn the_deck_holds_its_capacity_and_the_train_takes_no_more() {
    let mut world = world_at("station_loaded");
    let car = world.station.as_ref().unwrap().car.clone();
    let capacity = log_deck::capacity(&world);
    assert_eq!(capacity, 32);
    // With room for one log, the train takes the first loaded and leaves the
    // rest on the car.
    fill_deck(&mut world, &car[0], capacity - 1);
    assert_eq!(station::shippable(&world), 1);
    let events = until(&mut world, 900, |event| matches!(event, Event::Shipped { .. }));
    assert!(events.contains(&Event::Shipped { pieces: 1 }), "{events:?}");
    assert_eq!(station::load(&world), 3);
    let events = until(&mut world, 2000, |event| matches!(event, Event::ShipmentIn { .. }));
    assert!(
        events.contains(&Event::ShipmentIn { pieces: 1, deck: capacity, scrapped: 0, pay: 0, money: 0 }),
        "{events:?}"
    );
    assert!(world.trunks.iter().any(|trunk| trunk.id == car[0].id));
    world.check_invariants().unwrap();
    // With the deck full, the next train north passes the station by and the
    // car keeps its logs; the hint bar in its zone says why.
    assert_eq!(station::shippable(&world), 0);
    let mut world = world_at("station_loaded");
    fill_deck(&mut world, &car[0], capacity);
    let zone = station::cells(&world.map, station::ZONE)[7];
    common::walk_to(&mut world, zone, &mut |_| {});
    assert!(bar(&world).ends_with("deck full"), "{}", bar(&world));
    let events = until(&mut world, 3000, |event| matches!(event, Event::TrainPassed { .. }));
    assert!(!events.iter().any(|event| matches!(event, Event::Shipped { .. } | Event::ShipmentIn { .. })));
    assert_eq!(station::load(&world), 4);
}

#[test]
fn a_log_with_no_room_on_the_deck_when_the_train_comes_sells_as_scrap() {
    let mut world = world_at("station_loaded");
    let car = world.station.as_ref().unwrap().car.clone();
    until(&mut world, 900, |event| matches!(event, Event::Shipped { .. }));
    // Filled in the meantime, the deck takes one of the four.
    let capacity = log_deck::capacity(&world);
    fill_deck(&mut world, &car[0], capacity - 1);
    let pay: u32 = car[1..].iter().map(|piece| world.tuning.orders.scrap(piece.species, piece.half_meters)).sum();
    assert!(pay > 0);
    let events = until(&mut world, 2000, |event| matches!(event, Event::ShipmentIn { .. }));
    assert_eq!(
        events.last(),
        Some(&Event::ShipmentIn { pieces: 4, deck: log_deck::capacity(&world), scrapped: 3, pay, money: pay })
    );
    assert_eq!(world.money, pay);
    assert!(world.stock.is_empty());
}

#[test]
fn buying_the_station_lays_the_deck_where_the_woods_were() {
    let world = world_at("station");
    let area = log_deck::cells(&world.map);
    assert_eq!(area.len(), 16 * 14);
    let trees = world.trees.iter().filter(|tree| area.contains(&tree.trunk)).count();
    assert!(trees > 10, "the deck's woods stand till then: {trees}");
    assert!(!drawn(&world, log_deck::DECK_TAG));
    let ids: Vec<u32> = world.trees.iter().filter(|tree| !area.contains(&tree.trunk)).map(|tree| tree.id).collect();
    let mut world = world;
    press(&mut world, A);
    assert!(station::owned(&world));
    world.check_invariants().unwrap();
    // The trees on it are gone, the rest keep their ids, and it is dirt,
    // beside the ballast and along the road.
    let left: Vec<u32> = world.trees.iter().map(|tree| tree.id).collect();
    assert_eq!(left, ids);
    for &cell in &area {
        assert_eq!(world.map.kind(cell), Some(log_deck::DECK_KIND), "{cell:?}");
    }
    let deck = log_deck::rect(&world.map);
    let ballast = Cell::new(area.last().unwrap().col + 1, area.last().unwrap().row);
    assert_eq!(world.map.kind(ballast), Some("ballast"));
    let road = Cell::new(area.last().unwrap().col, area.last().unwrap().row + 1);
    assert_eq!(world.map.kind(road), Some("gravel"));
    assert!(drawn(&world, log_deck::DECK_TAG));
    // A whole lane holds the longest maple, 14 m.
    let long = Piece { id: 99_999, species: logger::Species::Maple, tree: 0, half_meters: 28, crown: true };
    let spot = log_deck::spots(&world, &[long]);
    assert_eq!(spot.len(), 1);
    assert!(deck.contains(spot[0].rect(&world.map).center()));
    // A save keeps it laid: the trees there felled, none come back.
    let loaded = World::load(1, common::tuning_at("clearing"), &Save::of(&save::kept(&world))).unwrap();
    loaded.check_invariants().unwrap();
    assert!(loaded.trees.iter().all(|tree| !area.contains(&tree.trunk)));
    assert_eq!(loaded.map.kind(area[0]), Some(log_deck::DECK_KIND));
}

#[test]
fn sleep_brings_the_nights_load_home_and_a_save_keeps_the_car() {
    let mut world = world_at("station_loaded");
    until(&mut world, 900, |event| matches!(event, Event::Shipped { .. }));
    let mut events = Vec::new();
    logger::clock::morning(&mut world, true, &mut events);
    assert!(events.iter().any(|event| matches!(event, Event::ShipmentIn { pieces: 4, deck: 4, .. })), "{events:?}");
    assert_eq!(log_deck::logs(&world), 4);
    assert!(world.rail.train.is_none());
    world.check_invariants().unwrap();
    // Logs left on the car are there after a load, the station standing.
    let pieces: Vec<Piece> = world.trunks.drain(..2).map(|trunk| Piece::of(&trunk)).collect();
    world.station.as_mut().unwrap().car = pieces.clone();
    let kept = save::kept(&world);
    let loaded = World::load(1, common::tuning_at("clearing"), &Save::of(&kept)).unwrap();
    loaded.check_invariants().unwrap();
    assert!(station::owned(&loaded));
    assert_eq!(loaded.station.as_ref().unwrap().car, pieces);
    for cell in station::solid(&loaded.map) {
        assert!(loaded.map.is_solid(cell), "{cell:?}");
    }
    // A save without the station loads without it.
    let bare = World::load(1, common::tuning_at("clearing"), &Save::of(&save::kept(&world_at("clearing")))).unwrap();
    assert!(bare.station.is_none());
}

/// M15's check: from the sign with its price, the station bought, a piece
/// carried into its zone and loaded on the car, the next train north laying
/// it on the log deck (D74), and the logger carrying it from there into stock.
#[test]
fn a_piece_loaded_at_the_station_reaches_stock_by_train() {
    let mut world = world_at("station");
    press(&mut world, A);
    assert!(station::owned(&world));
    let piece = world_at("carrying").carry.expect("a piece carried");
    let id = piece.id;
    world.carry = Some(piece);
    let zone = station::cells(&world.map, station::ZONE)[7];
    common::walk_to(&mut world, zone, &mut |world| world.check_invariants().unwrap());
    assert!(station::in_zone(&world));
    let events = common::no_calls(press(&mut world, A));
    assert_eq!(events, [Event::CarLoaded { piece: id, load: 1 }]);
    // Waited for, whatever the schedule says, the next train north takes it
    // and brings it home.
    let steps = station::due(&world) + RailTuning::steps(world.tuning.rail.every) * 2;
    until(&mut world, steps, |event| matches!(event, Event::ShipmentIn { pieces: 1, .. }));
    assert!(world.stock.is_empty());
    assert_eq!(station::load(&world), 0);
    let lying = world.trunks.iter().find(|trunk| trunk.id == id).expect("on the deck").clone();
    // Carried home from the deck: lifted where it lies, into the drop zone.
    let road = log_deck::rect(&world.map);
    world.player = logger::Player::standing_at((road.center().x as i32, road.bottom() as i32 + 6));
    let cell = lying.cells(&world.map)[0];
    common::walk_to(&mut world, cell, &mut |world| world.check_invariants().unwrap());
    let lift = world.tuning.haul.lift_steps + 1;
    let events = common::no_calls(held(&mut world, A, lift));
    assert!(events.iter().any(|event| matches!(event, Event::Lifted { trunk, .. } if *trunk == id)), "{events:?}");
    held(&mut world, Input::NONE, 1);
    let zone = world.map.cell_at(warehouse::drop_zone(&world.map, world.warehouse).center()).unwrap();
    common::walk_to(&mut world, zone, &mut |world| world.check_invariants().unwrap());
    press(&mut world, A);
    assert_eq!(world.stock.iter().map(|piece| piece.id).collect::<Vec<_>>(), [id]);
}

/// `world` with the station bought and the money for both its flatcars more.
fn station_with_money_for_cars() -> World {
    let mut world = world_at("station");
    press(&mut world, A);
    assert!(station::owned(&world));
    world.money = 3000 + 5000;
    world
}

#[test]
fn the_sign_sells_a_second_and_a_third_flatcar_coupled_north() {
    let mut world = station_with_money_for_cars();
    assert_eq!(station::cars(&world), 1);
    assert_eq!(station::capacity(&world), 6);
    let before = station::cleared_for(&world.map, 3);
    let trees = world.trees.iter().filter(|tree| before.contains(&tree.trunk)).count();
    assert!(trees > 0, "the siding's way north is woods till then");
    let kept: Vec<u32> = world.trees.iter().filter(|tree| !before.contains(&tree.trunk)).map(|tree| tree.id).collect();
    assert_eq!(bar(&world), "Z buy car 2 $3000");
    let events = common::no_calls(press(&mut world, A));
    assert_eq!(events, [Event::Bought { item: Item::StationCar2, price: 3000, money: 5000 }]);
    assert_eq!(station::cars(&world), 2);
    assert_eq!(station::capacity(&world), 12);
    world.check_invariants().unwrap();
    assert_eq!(bar(&world), "Z buy car 3 $5000");
    let events = common::no_calls(press(&mut world, A));
    assert_eq!(events, [Event::Bought { item: Item::StationCar3, price: 5000, money: 0 }]);
    assert_eq!(station::cars(&world), 3);
    assert_eq!(station::capacity(&world), 18);
    assert_eq!(station::next(&world), None);
    world.check_invariants().unwrap();
    // The sign is gone with nothing left to sell.
    assert!(!drawn(&world, station::SIGN_TAG));
    assert!(!bar(&world).contains("buy"), "{}", bar(&world));
    // Each car is coupled north of the one before, a train's car apart, on
    // solid cells, and drawn with its shadow.
    for index in 1..3 {
        let (car, before) = (station::car_rect_of(&world.map, index), station::car_rect_of(&world.map, index - 1));
        assert_eq!((car.x, car.bottom()), (before.x, before.y));
        assert_eq!(car.h, rail::CAR_LEN as f32);
        for cell in station::car_cells(&world.map, index) {
            assert!(world.map.is_solid(cell), "{cell:?}");
            assert!(world.map.cell_rect(cell).overlaps(car), "{cell:?}");
        }
    }
    let list = common::draw_list(&world);
    let tagged = |kind: &str| list.commands().iter().filter(|c| c.tag.is_some_and(|tag| tag.kind == kind)).count();
    assert_eq!(tagged(station::CAR_TAG), 3);
    // The siding runs beside them all, and the zone stretches beside them.
    let siding = station::siding_with(&world.map, 3);
    let zone = station::zone_now(&world);
    for index in 0..3 {
        let car = station::car_rect_of(&world.map, index);
        assert!(siding.contains(car.pos()) && siding.bottom() > car.bottom(), "{car:?} {siding:?}");
        assert!(zone.y < car.y && zone.bottom() > car.bottom() - 1.0 && zone.x >= car.right(), "{car:?} {zone:?}");
    }
    // Their woods are cleared, the rest keep their ids.
    let left: Vec<u32> = world.trees.iter().map(|tree| tree.id).collect();
    assert_eq!(left, kept);
    for cell in station::cleared_for(&world.map, 3) {
        assert!(!world.map.kind(cell).is_some_and(|kind| kind == "grass" || kind == "trunk"), "{cell:?}");
    }
    // The zone's north end loads the cars too.
    let top = world.map.cell_at(vec2(zone.center().x, zone.y + 4.0)).unwrap();
    common::walk_to(&mut world, top, &mut |world| world.check_invariants().unwrap());
    assert!(station::in_zone(&world));
    assert!(bar(&world).starts_with("car 0/18"), "{}", bar(&world));
}

#[test]
fn a_flatcar_is_refused_short_of_the_money_or_with_its_cells_taken() {
    let mut world = station_with_money_for_cars();
    world.money = 1000;
    assert_eq!(bar(&world), "car 2: short $2000");
    let events = common::no_calls(press(&mut world, A));
    assert_eq!(events, [Event::PurchaseRefused { item: Item::StationCar2, price: 3000, money: 1000 }]);
    assert_eq!(station::cars(&world), 1);
    // The third is not sold before the second.
    let mut events = Vec::new();
    assert!(!logger::shop::buy(&mut world, Item::StationCar3, &mut events));
    // A trunk lying over the second car's cells: bought, and roped off.
    let mut world = station_with_money_for_cars();
    let mut trunk = world_at("by_trunk").trunks.remove(0);
    let row = station::car_cells(&world.map, 1)[0].row + 2;
    trunk.base = *station::car_cells(&world.map, 1).iter().find(|cell| cell.row == row).unwrap();
    trunk.toward = Facing::Right;
    world.trunks.push(trunk);
    let events = common::no_calls(press(&mut world, A));
    assert!(matches!(events[..], [Event::Bought { .. }, Event::LotRoped { item: Item::StationCar2, .. }]), "{events:?}");
    assert_eq!(station::cars(&world), 1);
    assert_eq!(world.money, 5000);
    world.trunks.pop();
    press(&mut world, Input::NONE);
    assert_eq!(station::cars(&world), 2);
}

#[test]
fn the_cars_fill_in_turn_and_the_train_takes_them_all_on_its_last_cars() {
    let mut world = world_at("station_cars");
    world.check_invariants().unwrap();
    let loaded: Vec<u32> = world.station.as_ref().unwrap().car.iter().map(|piece| piece.id).collect();
    assert_eq!(loaded.len(), 18);
    assert!(bar(&world).starts_with("car 18/18"), "{}", bar(&world));
    // Each car holds its six, the first loaded on the first car.
    let car = &world.station.as_ref().unwrap().car;
    for index in 0..3 {
        let on: Vec<u32> = station::on_car(car, 6, index).iter().map(|piece| piece.id).collect();
        assert_eq!(on, loaded[index * 6..index * 6 + 6]);
    }
    // A full set of cars refuses one more.
    let piece = world.station.as_ref().unwrap().car[0].clone();
    world.carry = Some(Piece { id: 9999, ..piece });
    let events = common::no_calls(press(&mut world, A));
    assert_eq!(events, [Event::CarFull { piece: 9999 }]);
    world.carry = None;
    // The train north stands with its last three cars beside the station's
    // three, and takes all eighteen.
    until(&mut world, 900, |event| matches!(event, Event::TrainCalled { .. }));
    let train = world.rail.train.clone().unwrap();
    let parts = rail::parts(&train, &world.map, &world.tuning);
    for index in 0..3 {
        let (part, _) = parts[parts.len() - 1 - index];
        let car = station::car_rect_of(&world.map, index);
        assert_eq!(part.center().y, car.center().y, "car {index}");
    }
    let wait = RailTuning::steps(world.tuning.station.wait);
    let events = until(&mut world, wait + 2, |event| matches!(event, Event::Shipped { .. }));
    assert!(events.contains(&Event::Shipped { pieces: 18 }), "{events:?}");
    assert_eq!(station::load(&world), 0);
    // Six ride on each of its last three cars, bare under them, and the car
    // ahead of them keeps its own load.
    let train = world.rail.train.clone().unwrap();
    let parts = rail::parts(&train, &world.map, &world.tuning);
    let names: Vec<&str> = parts.iter().map(|(_, name)| *name).collect();
    assert_eq!(names, ["engine", "flatcar", "flatcar_empty", "flatcar_empty", "flatcar_empty"]);
    for index in 0..3u32 {
        let on: Vec<u32> = rail::cargo_on(&train, &world.tuning, 3 - index).iter().map(|piece| piece.id).collect();
        assert_eq!(on, loaded[index as usize * 6..index as usize * 6 + 6]);
    }
    assert!(rail::cargo_on(&train, &world.tuning, 0).is_empty());
    let list = common::draw_list(&world);
    let logs = list.commands().iter().filter(|c| c.tag.is_some_and(|tag| tag.kind == station::LOAD_TAG)).count();
    assert!(logs > 0, "the train's logs are drawn");
    // Home, on the deck.
    let events = until(&mut world, 2000, |event| matches!(event, Event::ShipmentIn { .. }));
    assert!(matches!(events.last(), Some(Event::ShipmentIn { pieces: 18, deck: 18, scrapped: 0, .. })), "{events:?}");
    world.check_invariants().unwrap();
}

#[test]
fn a_save_keeps_the_flatcars_and_their_logs() {
    let world = world_at("station_cars");
    let car = world.station.as_ref().unwrap().car.clone();
    let loaded = World::load(1, common::tuning_at("clearing"), &Save::of(&save::kept(&world))).unwrap();
    loaded.check_invariants().unwrap();
    assert_eq!(station::cars(&loaded), 3);
    assert_eq!(loaded.station.as_ref().unwrap().car, car);
    for cell in station::solid_with(&loaded.map, 3) {
        assert!(loaded.map.is_solid(cell), "{cell:?}");
    }
    let cleared = station::cleared_for(&loaded.map, 3);
    assert!(loaded.trees.iter().all(|tree| !cleared.contains(&tree.trunk)));
}
