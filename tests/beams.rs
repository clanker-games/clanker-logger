//! Beams and the map (D87, M17d): the Saw tab's Beam row takes 6 m off the
//! giant onto the shed's rack, 4 at most; the grapple takes a beam off the
//! rack and lays it on the truck's bed as a load of goods, or back on the
//! rack, and nowhere else; the beam stays on the bed at the warehouse and is
//! too heavy to take off it in town, where the general store buys it for
//! $1,000, half again on market day; a save keeps the beams on the rack; the
//! oak rows leave the board once no oak is left to come; and each giant still
//! standing is a dark green dot on the map screen. The plan's check: a beam
//! sold in town, and the board dropping oak once the last giant is cut and
//! sold.

use crate::common;

use common::{A, B, DOWN, held, no_calls, press, priced};
use engine::prelude::*;
use logger::errand::{self, BedOffer, Stop};
use logger::grapple::{self, Offer};
use logger::hud::{HUD_TAG, hints, line};
use logger::overview::{self, Mark};
use logger::save::{self, Kept};
use logger::shed::{self, Cut, Refusal};
use logger::{Armful, Event, Facing, Good, Species, Store, Tab, Tuning, World, orders, town, workshop};

/// The tuning at `start`: a cut of 60 steps in strokes of 6, oak orders at
/// $20 a meter and a beam at $1,000.
fn tuning(start: &str) -> Tuning {
    let mut tuning = common::tuning_at(start);
    tuning.shed.saw_steps = 60;
    tuning.shed.stroke_steps = 6;
    tuning.orders.oak_pay_per_m = 20;
    tuning.workshop.beam.pay = 1000;
    tuning
}

/// The world at `start`, with no train for a long while.
fn world_at(start: &str) -> World {
    let mut world = World::new(1, tuning(start));
    world.rail.until = 1_000_000;
    world.check_invariants().unwrap();
    world
}

/// The hint bar's line.
fn bar(world: &World) -> String {
    line(&hints(world))
}

/// Opens the shed's menu with a fresh `a`.
fn open(world: &mut World) {
    press(world, A);
    let menu = world.menu.expect("the shed's menu opens");
    assert_eq!((menu.store, menu.tab), (Store::Shed, Tab::Saw));
}

/// Picks the row of `cut` on the open menu.
fn pick(world: &mut World, cut: Cut) {
    let row = shed::cuts(world).iter().position(|&each| each == cut).expect("the cut is offered") as u32;
    while world.menu.is_some_and(|menu| menu.row < row) {
        press(world, DOWN);
    }
    while world.menu.is_some_and(|menu| menu.row > row) {
        press(world, common::UP);
    }
}

/// Holds `a` for a whole cut, then lets go, with the events.
fn cut(world: &mut World) -> Vec<Event> {
    let steps = world.tuning.shed.saw_steps;
    let mut events = no_calls(held(world, A, steps));
    events.extend(no_calls(held(world, Input::NONE, 1)));
    events
}

/// Puts the tractor, driven, at the first place round `near` where `ok`
/// holds and the world holds together.
fn park(world: &mut World, near: Rect, ok: impl Fn(&World) -> bool) {
    let log = world.jinker.as_ref().and_then(|jinker| jinker.log.clone());
    for facing in [Facing::Left, Facing::Right, Facing::Up, Facing::Down] {
        for y in (near.y as i32 - 40..near.bottom() as i32 + 40).step_by(2) {
            for x in (near.x as i32 - 40..near.right() as i32 + 40).step_by(2) {
                let tractor = world.tractor.as_mut().unwrap();
                (tractor.at, tractor.facing) = ((x, y), facing);
                logger::jinker::hitch(world, log.clone());
                logger::truck::seat_at(&mut world.player, (x, y), facing);
                if ok(world) && world.check_invariants().is_ok() {
                    return;
                }
            }
        }
    }
    panic!("no room for the tractor");
}

/// Puts the tractor by the truck, the grapple reaching it and not the rack.
fn by_the_truck(world: &mut World) {
    let truck = world.truck.as_ref().unwrap().rect();
    park(world, truck, |world| grapple::truck_at(world) && !grapple::rack_at(world));
}

#[test]
fn the_beam_row_cuts_6_m_onto_the_rack_and_a_full_rack_refuses() {
    let mut world = world_at("saw_shed");
    let length = shed::in_cradle(&world).unwrap().half_meters;
    assert!(length >= shed::BEAM_HALF_METERS);
    open(&mut world);
    // The quarters, then the beam, last.
    assert_eq!(shed::cuts(&world).last(), Some(&Cut::Beam));
    let rows = logger::menu::lines(&world);
    assert!(rows.iter().any(|row| row.contains("Beam, oak 6 m") && row.contains("ready")), "{rows:?}");
    assert!(rows.iter().any(|row| row.contains("rack 0/4")), "{rows:?}");
    pick(&mut world, Cut::Beam);
    assert_eq!(bar(&world), "Z saw (hold)  ^v pick  X close");
    let events = cut(&mut world);
    let log = shed::in_cradle(&world).unwrap().id;
    let left = length - shed::BEAM_HALF_METERS;
    assert!(events.contains(&Event::BeamCut { log, rack: 1, left }), "{events:?}");
    assert_eq!(World::sound(&Event::BeamCut { log, rack: 1, left }), Some("thud"));
    assert_eq!((shed::beams(&world), shed::in_cradle(&world).unwrap().half_meters), (1, left));
    assert!(world.stock.is_empty(), "a beam is not stock");
    world.check_invariants().unwrap();

    // With the rack full, the row says so and a fresh press is refused.
    world.shed.as_mut().unwrap().beams = shed::RACK;
    pick(&mut world, Cut::Beam);
    assert_eq!(shed::refusal(&world, Cut::Beam), Some(Refusal::RackFull));
    assert!(bar(&world).starts_with("rack full"), "{}", bar(&world));
    let events = no_calls(press(&mut world, A));
    assert_eq!(events, [Event::SawRefused { log, why: Refusal::RackFull }]);
    assert_eq!(shed::in_cradle(&world).unwrap().half_meters, left);
    let rows = logger::menu::lines(&world);
    assert!(rows.iter().any(|row| row.contains("Beam") && row.contains("rack full")), "{rows:?}");

    // Under 6 m left, no beam is offered.
    world.shed.as_mut().unwrap().cradle.as_mut().unwrap().half_meters = shed::BEAM_HALF_METERS - 1;
    assert!(!shed::cuts(&world).contains(&Cut::Beam));
    // The rack's beams are drawn on it, one a place.
    let list = common::draw_list(&world);
    assert_eq!(list.tagged(shed::RACK_TAG).filter(|command| command.tag.unwrap().id < shed::RACK).count(), 16);
}

#[test]
fn the_grapple_takes_a_beam_off_the_rack_to_the_truck_or_back() {
    let mut world = world_at("beams");
    assert_eq!(shed::beams(&world), 3);
    assert!(grapple::rack_at(&world));
    assert_eq!(grapple::offer(&world), Some(Offer::Rack));
    assert!(bar(&world).contains("Z take beam"), "{}", bar(&world));
    let events = no_calls(press(&mut world, A));
    assert_eq!(events, [Event::BeamGrappled { rack: 2 }]);
    let held = grapple::held(&world).cloned().unwrap();
    assert!(shed::is_beam(&held));
    world.check_invariants().unwrap();
    // Back on the rack.
    assert!(bar(&world).contains("Z rack beam"), "{}", bar(&world));
    assert_eq!(no_calls(press(&mut world, A)), [Event::BeamRacked { rack: 3 }]);
    assert!(grapple::held(&world).is_none());
    no_calls(press(&mut world, A));
    // With the rack full, it stays in the jaws.
    world.shed.as_mut().unwrap().beams = shed::RACK;
    assert!(bar(&world).contains("rack full"), "{}", bar(&world));
    no_calls(press(&mut world, A));
    assert!(grapple::held(&world).is_some());
    world.shed.as_mut().unwrap().beams = 2;

    // Away from the truck and the rack, it goes nowhere: not set down.
    let rack = shed::rack_rect(&world);
    let bay = shed::bay(&world);
    park(&mut world, bay, |world| !grapple::truck_at(world) && !grapple::rack_at(world));
    assert_eq!(grapple::offer(&world), None);
    assert!(bar(&world).contains("beam: truck or rack"), "{}", bar(&world));
    assert!(no_calls(press(&mut world, A)).is_empty());
    assert!(grapple::held(&world).is_some());
    assert!(!rack.overlaps(world.tractor.as_ref().unwrap().rect()));

    // At the truck, onto its bed as a load of its own.
    by_the_truck(&mut world);
    assert_eq!(grapple::offer(&world), Some(Offer::Truck));
    let events = no_calls(press(&mut world, A));
    assert_eq!(events, [Event::GoodsLoaded { good: Good::Beam, count: 1, load: 1 }]);
    assert_eq!(world.truck.as_ref().unwrap().goods, [Armful { good: Good::Beam, count: 1 }]);
    assert!(grapple::held(&world).is_none());
    world.check_invariants().unwrap();
}

#[test]
fn a_beam_stays_on_the_bed_at_the_warehouse_and_off_the_shelf() {
    let mut world = world_at("beams");
    let truck = world.truck.as_mut().unwrap();
    truck.goods = vec![Armful { good: Good::Beam, count: 1 }, Armful { good: Good::Beam, count: 1 }];
    let mut events = Vec::new();
    logger::truck::unload(&mut world, &mut events);
    assert!(events.is_empty(), "{events:?}");
    assert_eq!(world.truck.as_ref().unwrap().goods.len(), 2);
    assert!(world.goods.is_empty());
    assert!(Good::Beam.heavy() && !Good::Beam.decor());
    assert!(!Good::ALL.contains(&Good::Beam), "never made at the bench");
    world.check_invariants().unwrap();
}

#[test]
fn the_general_store_buys_a_beam_off_the_bed_and_half_again_on_market_day() {
    let mut world = World::new(1, priced("town_truck"));
    world.tuning.workshop.beam.pay = 1000;
    world.truck.as_mut().unwrap().goods = vec![Armful { good: Good::Beam, count: 1 }, Armful { good: Good::Beam, count: 1 }];
    // Driven to the general store and parked.
    common::park_in_town(&mut world, Stop::Goods);
    assert_eq!(errand::parked_at(&world), Some(Stop::Goods));
    // Too heavy to take off the bed by hand.
    let kg = shed::beam_kg(&world);
    assert_eq!(kg, world.tuning.haul.kg(Species::Oak, shed::BEAM_HALF_METERS));
    assert_eq!(errand::bed_offer(&world, 0), Some(BedOffer::TooHeavy(kg)));

    // At the store's door, the Sell tab buys it off the bed.
    let zone = town::door_zone(&world.town.map, Store::Goods);
    let cell = world.town.map.cell_at(zone.center()).unwrap();
    world.player = logger::Player::on_cell(&world.town.map, cell);
    world.player.facing = Facing::Up;
    world.check_invariants().unwrap();
    press(&mut world, A);
    assert_eq!(world.menu.map(|menu| (menu.store, menu.tab)), Some((Store::Goods, Tab::Sell)));
    let rows = logger::menu::lines(&world);
    assert!(rows.iter().any(|row| row.contains("Oak beam")), "{rows:?}");
    let money = world.money;
    let events = no_calls(press(&mut world, A));
    assert_eq!(events, [Event::GoodSold { good: Good::Beam, pay: 1000, money: money + 1000 }]);
    assert_eq!(world.truck.as_ref().unwrap().goods, [Armful { good: Good::Beam, count: 1 }]);

    world.check_invariants().unwrap();

    // On market day, half again (D57).
    world.quests.done.push(logger::quests::Quest::Market);
    world.quests.market_from = world.clock.day;
    assert!(logger::quests::market_day(&world));
    assert_eq!(workshop::price(&world, Good::Beam), 1500);
}

#[test]
fn a_save_keeps_the_beams_on_the_rack() {
    let world = world_at("beams");
    let kept = save::kept(&world);
    assert_eq!(kept.beams, 3);
    let loaded = World::load(1, tuning("clearing"), &Save::of(&kept)).unwrap();
    assert_eq!(shed::beams(&loaded), 3);
    loaded.check_invariants().unwrap();
    assert_eq!(Kept::default().beams, 0);
}

#[test]
fn the_board_drops_oak_once_the_last_giant_is_cut_and_sold() {
    let mut world = world_at("saw_shed");
    // The other giants felled and gone: the one in the cradle is the last.
    clear_giants(&mut world);
    assert!(orders::oak_left(&world));
    open(&mut world);
    // A beam first, then quarters and the ends, selling the oak as it comes.
    pick(&mut world, Cut::Beam);
    cut(&mut world);
    assert_eq!(shed::beams(&world), 1);
    let mut filled = false;
    while shed::in_cradle(&world).is_some() {
        let pick_cut = *shed::cuts(&world).iter().rev().find(|cut| **cut != Cut::Beam).unwrap();
        if shed::refusal(&world, pick_cut).is_some() {
            sell_oak(&mut world, &mut filled);
        }
        pick(&mut world, pick_cut);
        let events = cut(&mut world);
        assert!(events.iter().any(|event| matches!(event, Event::Sawn { .. })), "{events:?}");
        assert!(world.orders.iter().any(|order| order.species == Species::Oak), "oak is still on its way");
        world.check_invariants().unwrap();
    }
    press(&mut world, B);
    assert!(world.menu.is_none());
    // The cradle empty, the oak in stock still keeps its rows.
    assert!(orders::on_board(&world).contains(&Species::Oak));
    sell_oak(&mut world, &mut filled);
    assert!(filled, "an oak order was filled on the way");
    held(&mut world, Input::NONE, 1);
    // The beam on the rack is not oak for the board.
    assert_eq!(shed::beams(&world), 1);
    assert!(!orders::oak_left(&world));
    assert!(!orders::on_board(&world).contains(&Species::Oak));
    assert!(world.orders.iter().all(|order| order.species != Species::Oak), "{:?}", world.orders);
    assert!(world.orders.iter().any(|order| order.species == Species::Pine));
    world.check_invariants().unwrap();

    // Oak lying in the woods would have kept them.
    let mut kept = world.clone();
    let piece = logger::Piece { id: kept.ids.next_id(), species: Species::Oak, tree: 0, half_meters: 8, crown: false };
    kept.stock.push(piece);
    assert!(orders::oak_left(&kept));
}

/// Takes away every giant still standing, as if felled and gone: their
/// trunks' cells grass again.
fn clear_giants(world: &mut World) {
    let giants: Vec<_> = world.trees.iter().filter(|tree| tree.giant).cloned().collect();
    world.trees.retain(|tree| !tree.giant);
    for cell in giants.iter().flat_map(|tree| tree.trunk_cells()) {
        world.map.set(cell, logger::trees::GROUND_KIND);
    }
}

/// Sells every oak piece in stock: an oak order filled where the stock holds
/// one, the rest as scrap.
fn sell_oak(world: &mut World, filled: &mut bool) {
    let mut events = Vec::new();
    loop {
        let fits = (world.orders.iter()).position(|order| {
            let have = (world.stock.iter()).filter(|piece| piece.species == order.species && piece.half_meters == order.half_meters).count();
            order.species == Species::Oak && have as u32 >= order.count
        });
        let Some(index) = fits else { break };
        assert!(orders::fill(world, index, &mut events));
        *filled = true;
    }
    while let Some(piece) = world.stock.iter().find(|piece| piece.species == Species::Oak).cloned() {
        assert!(orders::sell_scrap(world, piece.species, piece.half_meters, &mut events));
    }
}

#[test]
fn each_giant_standing_is_a_dark_green_dot_on_the_map() {
    let mut world = world_at("clearing");
    let standing = overview::giants(&world).count();
    assert_eq!(standing, 24);
    assert_eq!(dots(&mut world), standing);
    // The key names them.
    assert!(overview::key_at(&world).iter().any(|&(.., text)| text == "Giant oak"));
    // One felled, one dot fewer.
    let mut world = world_at("giant_felled");
    assert_eq!(dots(&mut world), standing - 1);
    // None left, no key entry.
    clear_giants(&mut world);
    assert_eq!(dots(&mut world), 0);
    assert!(!overview::key_at(&world).iter().any(|&(.., text)| text == "Giant oak"));
}

/// Opens the map screen and counts the giants' dots on it: a ring and a mark
/// each.
fn dots(world: &mut World) -> usize {
    let start = Input { start: true, ..Input::NONE };
    if !overview::open(world) {
        common::hold(world, start, 1);
        common::hold(world, Input::NONE, 1);
    }
    assert!(overview::open(world));
    let list = common::draw_list(world);
    let marks = (list.tagged(HUD_TAG)).filter(|command| command.tag.is_some_and(|tag| tag.id == Mark::Giant.id())).count();
    assert_eq!(marks % 2, 0);
    let color = (list.tagged(HUD_TAG))
        .filter(|command| command.tag.is_some_and(|tag| tag.id == Mark::Giant.id()))
        .any(|command| matches!(command.op, Op::Rect { color, .. } if color == overview::GIANT_COLOR));
    assert_eq!(color, marks > 0);
    marks / 2
}
