//! Charcoal (D86): the old kiln in ruins by the cabin, working once the cabin
//! is whole; a fuel log and a charge of short wood, the wrong piece refused;
//! full, it lights, smokes and by morning is bags of charcoal, relighting the
//! ruin; the bags into the arms, never set down, and sold at the general
//! store; every way in; the big kiln on sale once the old one has fired,
//! standing south of the yard, loaded from stock; and the kilns in a save.

use crate::common;

use common::{A, B, SHIFT, at_door, held, press, priced, world_at};
use engine::prelude::*;
use logger::hud::{hints, line};
use logger::kiln::{self, Refusal, Which};
use logger::{Event, Facing, Good, Item, Piece, Store, Tab, World, save, shop};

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

/// Carries `piece` and presses `a`, the events but the animals' calls.
fn bring(world: &mut World, piece: Piece) -> Vec<Event> {
    world.carry = Some(piece);
    common::no_calls(press(world, A))
}

/// The morning's bookkeeping, unslept, its events.
fn morning(world: &mut World) -> Vec<Event> {
    let mut events = Vec::new();
    logger::clock::morning(world, false, &mut events);
    events
}

/// `world` driven by a vehicle put down in the old kiln's zone, facing down, a
/// step later.
fn park_in_zone(world: &mut World) {
    world.cabin.whole = true;
    let zone = kiln::zone(world, Which::Old).center();
    let at = (zone.x as i32, zone.y as i32 + 4);
    let in_truck = logger::truck::driving(world);
    if let Some(truck) = world.truck.as_mut().filter(|_| in_truck) {
        (truck.at, truck.facing) = (at, Facing::Down);
    } else if let Some(tractor) = world.tractor.as_mut() {
        (tractor.at, tractor.facing) = (at, Facing::Down);
    }
    held(world, Input::NONE, 1);
}

#[test]
fn the_old_kiln_stands_in_ruins_by_the_cabin_and_waits_for_it() {
    let world = world_at("clearing");
    for cell in kiln::cells(&world, Which::Old, kiln::OLD_HOUSE) {
        assert!(world.map.is_solid(cell), "{cell:?}");
    }
    let cabin = logger::cabin::rect(&world.map, logger::cabin::HOUSE);
    let house = kiln::rect(&world, Which::Old, kiln::OLD_HOUSE);
    assert!(house.right() < cabin.x && house.bottom() == cabin.bottom(), "west of the cabin, in line with it");
    assert!(!kiln::zone(&world, Which::Old).overlaps(logger::cabin::zone(&world.map)));
    assert_eq!(kiln::sprite(&world, Which::Old), "kiln_ruin");
    assert!(!kiln::stands(&world, Which::Big) && !kiln::works(&world, Which::Old));
    world.check_invariants().unwrap();

    // The cabin a ruin, the kiln takes nothing.
    let mut world = world_at("kiln");
    world.cabin.whole = false;
    assert_eq!(kiln::at(&world), Some(Which::Old));
    assert_eq!(bar(&world), "kiln: fix the cabin first");
    let events = bring(&mut world, piece(1, 2));
    assert_eq!(events, [Event::KilnRefused { kiln: Which::Old, piece: Some(90_001), why: Refusal::Cabin }]);
    assert!(world.carry.is_some(), "the piece stays carried");
    assert!(!drawn(&world, kiln::ZONE_TAG));
}

#[test]
fn a_fuel_log_and_a_charge_of_short_wood_light_it_and_morning_makes_charcoal() {
    let mut world = world_at("kiln");
    assert_eq!(bar(&world), "kiln: fuel 2 m+, wood 0/4 m");
    assert!(drawn(&world, kiln::KILN_TAG) && drawn(&world, kiln::ZONE_TAG));

    // 1.5 m is neither.
    world.carry = Some(piece(1, 3));
    assert!(bar(&world).starts_with("kiln: 1 m or less, fuel 2 m+"), "{}", bar(&world));
    let events = bring(&mut world, piece(1, 3));
    assert_eq!(events, [Event::KilnRefused { kiln: Which::Old, piece: Some(90_001), why: Refusal::Length }]);

    // A 2 m log is its fuel, and a second is refused.
    world.carry = Some(piece(2, 4));
    assert!(bar(&world).starts_with("Z load kiln  X put down"), "{}", bar(&world));
    let events = bring(&mut world, piece(2, 4));
    assert_eq!(events, [Event::KilnLoaded { kiln: Which::Old, pieces: 1, fuel: true, charge: 0 }]);
    assert!(world.carry.is_none());
    let events = bring(&mut world, piece(3, 5));
    assert_eq!(events, [Event::KilnRefused { kiln: Which::Old, piece: Some(90_003), why: Refusal::Fuelled }]);
    world.carry = None;
    assert_eq!(bar(&world), "kiln: wood 0/4 m");

    // The charge, in meters: three of 1 m and one of 0.5 m; a fourth 1 m has no room.
    for id in 4..7 {
        bring(&mut world, piece(id, 2));
    }
    bring(&mut world, piece(7, 1));
    assert_eq!(world.kilns.old.charged(), 7);
    assert_eq!(bar(&world), "kiln: wood 3.5/4 m");
    let events = bring(&mut world, piece(8, 2));
    assert_eq!(events, [Event::KilnRefused { kiln: Which::Old, piece: Some(90_008), why: Refusal::Full }]);

    // The last half meter lights it.
    world.carry = Some(piece(9, 1));
    assert!(bar(&world).starts_with("Z light kiln"), "{}", bar(&world));
    let events = bring(&mut world, piece(9, 1));
    let lit = Event::KilnLit { kiln: Which::Old };
    assert_eq!(events, [Event::KilnLoaded { kiln: Which::Old, pieces: 1, fuel: true, charge: 8 }, lit.clone()]);
    assert_eq!(World::sound(&lit), Some("kiln_lit"));
    assert!(world.kilns.old.burning);
    assert_eq!(bar(&world), "kiln burning till dawn");
    let events = bring(&mut world, piece(10, 1));
    assert_eq!(events, [Event::KilnRefused { kiln: Which::Old, piece: Some(90_010), why: Refusal::Burning }]);
    world.carry = None;
    assert!(drawn(&world, kiln::SMOKE_TAG), "smoke from the chimney");
    assert!(drawn(&world, kiln::FIRE_TAG), "and the fire in its door");
    world.check_invariants().unwrap();

    // Night: its door glows.
    world.clock.tick = world.tuning.clock.bounds()[1] + 60;
    assert!(drawn(&world, kiln::GLOW_TAG));

    // Morning, slept or not: two bags, the kiln empty and whole.
    let events = morning(&mut world);
    assert!(events.contains(&Event::CharcoalMade { kiln: Which::Old, bags: 2 }), "{events:?}");
    assert_eq!(world.kilns.old, kiln::Kiln { bags: 2, ..kiln::Kiln::default() });
    assert!(world.kilns.fired);
    assert_eq!(kiln::sprite(&world, Which::Old), "kiln");
    assert!(drawn(&world, kiln::BAGS_TAG));
    assert!(!drawn(&world, kiln::SMOKE_TAG) && !drawn(&world, kiln::FIRE_TAG));
    assert_eq!(bar(&world), "Z take charcoal 2  no fuel, wood 0/4 m");
    world.check_invariants().unwrap();
}

#[test]
fn the_bags_go_into_the_arms_are_never_set_down_and_sell_at_the_general_store() {
    let mut world = world_at("kiln");
    world.kilns.old.bags = 3;
    world.kilns.fired = true;
    let events = common::no_calls(press(&mut world, A));
    assert_eq!(events, [Event::CharcoalTaken { kiln: Which::Old, count: 2 }]);
    assert_eq!(World::sound(&events[0]), Some("lift"));
    assert_eq!(world.arms, Some(logger::Armful { good: Good::Charcoal, count: 2 }));
    assert_eq!(world.kilns.old.bags, 1);
    // Not set down.
    assert!(logger::decor::spot(&world).is_none());
    assert!(common::no_calls(press(&mut world, B)).is_empty());
    assert_eq!(world.arms.map(|arms| arms.count), Some(2));
    assert!(world.yard.placed.is_empty());
    // The workshop does not make it.
    assert!(!Good::ALL.contains(&Good::Charcoal));
    assert!(Good::EVERY.contains(&Good::Charcoal));

    // At the general store, $20 a bag.
    let mut world = at_door(priced("selling"), Store::Goods);
    world.arms = Some(logger::Armful { good: Good::Charcoal, count: 2 });
    press(&mut world, A);
    assert_eq!(world.menu.map(|menu| (menu.store, menu.tab)), Some((Store::Goods, Tab::Sell)));
    assert_eq!(logger::menu::lines(&world)[2], format!("{:<2}{:<16}{}", ">", "2 Charcoal bag", "$20 each"));
    let events = common::no_calls(press(&mut world, A));
    assert_eq!(events, [Event::GoodSold { good: Good::Charcoal, pay: 20, money: 20 }]);
}

#[test]
fn the_sled_the_truck_the_grapple_and_the_trailer_load_a_kiln() {
    // The sled's 2 m log, led into the zone.
    let mut world = world_at("hauling");
    world.cabin.whole = true;
    world.cow.as_mut().unwrap().load = Some(piece(1, 4));
    let zone = kiln::zone(&world, Which::Old).center();
    world.player = logger::Player::standing_at((zone.x as i32, zone.y as i32));
    assert!(bar(&world).starts_with("Z load kiln"), "{}", bar(&world));
    let events = common::no_calls(press(&mut world, A));
    assert_eq!(events, [Event::KilnLoaded { kiln: Which::Old, pieces: 1, fuel: true, charge: 0 }]);
    assert!(world.cow.as_ref().unwrap().load.is_none());

    // The truck's pieces: those it takes go in, a 1.5 m one stays on.
    let mut world = world_at("truck_loaded");
    world.truck.as_mut().unwrap().load = vec![piece(1, 3), piece(2, 4), piece(3, 2), piece(4, 1)];
    park_in_zone(&mut world);
    assert_eq!(kiln::at(&world), Some(Which::Old));
    assert_eq!(bar(&world).split("  ").next(), Some("Z load kiln 3"));
    let events = common::no_calls(press(&mut world, A));
    assert_eq!(events, [Event::KilnLoaded { kiln: Which::Old, pieces: 3, fuel: true, charge: 3 }]);
    assert_eq!(world.truck.as_ref().unwrap().load, [piece(1, 3)]);
    let events = common::no_calls(press(&mut world, A));
    assert_eq!(events, [Event::KilnRefused { kiln: Which::Old, piece: Some(90_001), why: Refusal::Length }]);

    // The grapple's log.
    let mut world = world_at("grapple");
    world.tractor.as_mut().unwrap().jaws = Some(piece(5, 8));
    park_in_zone(&mut world);
    assert!(bar(&world).contains("load kiln"), "{}", bar(&world));
    let events = common::no_calls(press(&mut world, A));
    assert_eq!(events, [Event::KilnLoaded { kiln: Which::Old, pieces: 1, fuel: true, charge: 0 }]);
    assert!(logger::grapple::held(&world).is_none());

    // The trailer's logs, a whole trunk among them left on.
    let mut world = world_at("trailer");
    let trunk = Piece::of(&world_at("by_trunk").trunks[0]);
    world.kilns.old.fuel = Some(piece(9, 4));
    world.kilns.old.charge = vec![piece(10, 2), piece(11, 2), piece(12, 2)];
    logger::trailer::hitch(&mut world, vec![trunk.clone(), piece(6, 2)]);
    park_in_zone(&mut world);
    assert_eq!(logger::trailer::at_kiln(&world), Some(Which::Old));
    assert!(bar(&world).starts_with("Shift light kiln"), "{}", bar(&world));
    let events = common::no_calls(press(&mut world, SHIFT));
    assert_eq!(
        events,
        [
            Event::KilnLoaded { kiln: Which::Old, pieces: 1, fuel: true, charge: 8 },
            Event::KilnLit { kiln: Which::Old },
        ]
    );
    assert_eq!(world.trailer.as_ref().unwrap().load, [trunk]);
    world.check_invariants().unwrap();
}

#[test]
fn the_big_kiln_goes_on_sale_once_the_old_one_has_fired_and_stands_south_of_the_yard() {
    let mut world = world_at("at_warehouse");
    world.money = 5_000;
    assert!(!shop::for_sale(&world, Store::Warehouse).contains(&Item::Kiln));
    world.kilns.fired = true;
    assert!(shop::for_sale(&world, Store::Warehouse).contains(&Item::Kiln));
    assert!(Item::Kiln.about(&world.tuning).contains("12 bags"), "{}", Item::Kiln.about(&world.tuning));

    // The logger on its lot: bought, and roped off until they step off (D100).
    let mut blocked = world.clone();
    let lot = kiln::rect(&blocked, Which::Big, kiln::BIG_LOT).center();
    blocked.player = logger::Player::standing_at((lot.x as i32, lot.y as i32));
    let mut events = Vec::new();
    assert!(shop::buy(&mut blocked, Item::Kiln, &mut events));
    assert!(matches!(events[..], [Event::Bought { .. }, Event::LotRoped { item: Item::Kiln, .. }]), "{events:?}");
    assert!(!kiln::stands(&blocked, Which::Big) && blocked.roped == [Item::Kiln]);

    let mut events = Vec::new();
    assert!(shop::buy(&mut world, Item::Kiln, &mut events));
    assert_eq!(world.money, 5_000 - world.tuning.shop.kiln_price);
    assert!(kiln::stands(&world, Which::Big) && kiln::works(&world, Which::Big));
    let cells = kiln::cells(&world, Which::Big, kiln::BIG_LOT);
    assert!(cells.iter().all(|&cell| world.map.is_solid(cell)));
    let yard = logger::warehouse::drop_zone(&world.map, world.warehouse);
    let lot = kiln::rect(&world, Which::Big, kiln::BIG_LOT);
    assert!(lot.y > yard.bottom(), "south of the yard");
    let road = logger::boom::part(&world, logger::boom::ROAD);
    assert!(cells.iter().all(|cell| !road.contains(cell)), "clear of the skid road");
    world.check_invariants().unwrap();
}

#[test]
fn the_big_kiln_loads_from_stock_and_makes_twelve_bags() {
    let mut world = world_at("kiln_big");
    assert_eq!(kiln::at(&world), Some(Which::Big));
    assert_eq!(bar(&world), "Z load from stock  no fuel, wood 0/30 m");
    let events = common::no_calls(press(&mut world, A));
    assert_eq!(
        events,
        [
            Event::KilnLoaded { kiln: Which::Big, pieces: 37, fuel: true, charge: 60 },
            Event::KilnLit { kiln: Which::Big },
        ]
    );
    assert_eq!(world.kilns.big.fuel.as_ref().map(|fuel| fuel.half_meters), Some(8), "the 4 m log, not the 2 m");
    let left: Vec<u32> = world.stock.iter().map(|piece| piece.half_meters).collect();
    assert_eq!(left, [4, 3]);
    world.check_invariants().unwrap();
    morning(&mut world);
    assert_eq!(world.kilns.big.bags, 12);
    for left in (0..6).rev() {
        world.arms = None;
        let events = common::no_calls(press(&mut world, A));
        assert_eq!(events, [Event::CharcoalTaken { kiln: Which::Big, count: 2 }]);
        assert_eq!(world.kilns.big.bags, left * 2);
    }

    // Short wood without a fuel log goes in, unlit; nothing that fits is refused.
    let mut world = world_at("kiln_big");
    world.stock.retain(|piece| piece.half_meters <= 2);
    world.stock.truncate(5);
    press(&mut world, A);
    assert_eq!((world.kilns.big.fuel.is_none(), world.kilns.big.charged(), world.kilns.big.burning), (true, 10, false));
    assert!(world.stock.is_empty());
    let events = common::no_calls(press(&mut world, A));
    assert_eq!(events, [Event::KilnRefused { kiln: Which::Big, piece: None, why: Refusal::Nothing }]);
    assert_eq!(bar(&world), "kiln: fuel 4 m+, wood 5/30 m");
}

#[test]
fn a_save_keeps_the_kilns_and_older_saves_have_none() {
    let mut world = world_at("kiln_big");
    world.kilns.big.charge = vec![piece(1, 2), piece(2, 1)];
    world.kilns.big.bags = 4;
    world.kilns.old.bags = 2;
    let loaded = World::load(1, common::tuning_at("clearing"), &Save::of(&save::kept(&world))).unwrap();
    loaded.check_invariants().unwrap();
    assert_eq!(loaded.kilns, world.kilns);
    assert!(kiln::cells(&loaded, Which::Big, kiln::BIG_LOT).iter().all(|&cell| loaded.map.is_solid(cell)));
    assert_eq!(kiln::sprite(&loaded, Which::Old), "kiln");

    let save = read_save::<World>(include_str!("saves/v1_homestead.json")).expect("a save file of this game");
    let loaded = World::load(1, common::tuning_at("clearing"), &save).unwrap();
    assert_eq!(loaded.kilns, logger::Kilns::default());
    assert!(!kiln::stands(&loaded, Which::Big));
}
