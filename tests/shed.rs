//! The saw shed (D87, M17c): sold in the warehouse's menu once the jinker is
//! owned, for $6,000 and 12 pieces of 4 m pine, and standing the next
//! morning; the jinker driven into the bay below the cradle, a fresh Shift
//! rolls its giant in, and a second is refused, "cradle full"; at the shed's
//! door `a` opens the Saw tab, `a` held cuts quarters of the length picked off
//! the giant, 4 oak pieces into stock, a fresh press refused with no room for
//! 4, the crown's end cut into short pieces; oak orders once oak reaches
//! stock; and a save keeps the shed with what is left in the cradle. The
//! plan's check: a giant laid in the cradle, quarters cut until the stock is
//! full and refused, an oak order filled, and a save keeping what is left.

use crate::common;

use common::{A, SHIFT, held, no_calls, press};
use engine::prelude::*;
use logger::hud::{hints, line};
use logger::save::{self, Kept};
use logger::shed::{self, Cut, Refusal};
use logger::{Event, Item, Species, Store, Tab, Tuning, World, orders, shop};

/// The tuning at `start`: the shed at $6,000 and 12 pieces of 4 m pine, a cut
/// of 60 steps in strokes of 6, and oak orders at $20 a meter.
fn tuning(start: &str) -> Tuning {
    let mut tuning = common::tuning_at(start);
    tuning.shop.shed_price = 6000;
    tuning.shop.shed_pieces = 12;
    tuning.shop.shed_half_meters = 8;
    tuning.shed.saw_steps = 60;
    tuning.shed.stroke_steps = 6;
    tuning.orders.oak_pay_per_m = 20;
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

/// A line of hints as text.
fn line_of(hints: &[Hint]) -> String {
    line(hints)
}

/// Opens the shed's menu with a fresh `a`.
fn open(world: &mut World) {
    press(world, A);
    let menu = world.menu.expect("the shed's menu opens");
    assert_eq!((menu.store, menu.tab), (Store::Shed, Tab::Saw));
}

/// Picks row `row` on the open menu, from the top.
fn pick(world: &mut World, row: u32) {
    while world.menu.is_some_and(|menu| menu.row != row) {
        press(world, common::DOWN);
    }
}

/// Holds `a` for a whole cut, then lets go, with the events.
fn cut(world: &mut World) -> Vec<Event> {
    let steps = world.tuning.shed.saw_steps;
    let mut events = no_calls(held(world, A, steps));
    events.extend(no_calls(held(world, Input::NONE, 1)));
    events
}

/// The oak pieces in stock this long, in half meters.
fn oak(world: &World, half_meters: u32) -> usize {
    (world.stock.iter()).filter(|piece| piece.species == Species::Oak && piece.half_meters == half_meters).count()
}

#[test]
fn the_warehouse_sells_the_shed_once_the_jinker_is_owned() {
    let mut world = world_at("shed_ready");
    assert_eq!(Item::Shed.store(), Some(Store::Warehouse));
    assert_eq!(Item::Shed.price(&world.tuning.shop), 6000);
    assert!(shop::on_sale(&world, Item::Shed));
    world.bought.retain(|&item| item != Item::Jinker);
    world.jinker = None;
    assert!(!shop::on_sale(&world, Item::Shed), "not before the jinker");
    world.bought.push(Item::Jinker);
    logger::jinker::hitch(&mut world, None);

    // Short of the timber, it is refused, and the stock and money stay.
    let timber = world.stock.pop().unwrap();
    let mut events = Vec::new();
    assert!(!shop::buy(&mut world, Item::Shed, &mut events));
    assert_eq!(events, [Event::TimberShort { item: Item::Shed, have: 11, need: 12 }]);
    world.stock.push(timber);

    // With it, the timber leaves the stock, and the lot is a site.
    assert!(shop::buy(&mut world, Item::Shed, &mut Vec::new()));
    assert_eq!(world.money, 0);
    assert!(world.stock.is_empty(), "the 12 pieces went into it");
    assert!(shed::owned(&world) && !shed::built(&world));
    world.check_invariants().unwrap();
    // It stands the next morning.
    let mut events = Vec::new();
    logger::clock::morning(&mut world, true, &mut events);
    assert!(events.contains(&Event::ShedBuilt), "{events:?}");
    assert!(shed::built(&world));
    world.check_invariants().unwrap();
}

#[test]
fn something_on_the_lot_ropes_the_shed_off() {
    let mut world = world_at("shed_ready");
    // The logger standing on it.
    let middle = shed::shed_rect(&world).center();
    world.player = logger::Player::standing_at((middle.x as i32, middle.y as i32 + 8));
    let mut events = Vec::new();
    assert!(shop::buy(&mut world, Item::Shed, &mut events));
    assert_eq!(events.len(), 2, "{events:?}");
    assert_eq!(events[1], Event::LotRoped { item: Item::Shed, by: logger::barn::Blocker::Logger });
    assert!(!shed::owned(&world) && world.shed.is_none());
    assert_eq!(world.stock.len(), 0, "the timber goes with the money (D100)");
    assert_eq!(world.roped, [Item::Shed]);
}

#[test]
fn shift_in_the_bay_rolls_the_giant_into_the_cradle_and_a_second_is_refused() {
    let mut world = world_at("shed");
    let giant = world.jinker.as_ref().and_then(|jinker| jinker.log.clone()).expect("a giant on the jinker");
    assert!(shed::in_bay(&world));
    assert_eq!(bar(&world), "Shift into cradle  X get out");
    assert_eq!(no_calls(press(&mut world, SHIFT)), [Event::LaidIn { log: giant.id }]);
    assert!(!logger::jinker::loaded(&world));
    let laid = shed::in_cradle(&world).expect("the giant is in the cradle");
    assert_eq!((laid.id, laid.half_meters, laid.species), (giant.id, giant.half_meters, Species::Oak));
    world.check_invariants().unwrap();

    // Another giant on the jinker is refused: the cradle holds one.
    let mut second = giant.clone();
    second.id = world.ids.next_id();
    let log = Some(second.clone());
    logger::jinker::hitch(&mut world, log);
    assert_eq!(bar(&world), "cradle full  X get out");
    assert_eq!(no_calls(press(&mut world, SHIFT)), [Event::CradleFull { log: giant.id }]);
    assert_eq!(world.jinker.as_ref().and_then(|jinker| jinker.log.as_ref()), Some(&second));
}

#[test]
fn out_of_the_bay_shift_does_not_lay_the_giant_in() {
    let mut world = world_at("shed");
    // Driven a way east, the giant's tip past the bay.
    if let Some(tractor) = world.tractor.as_mut() {
        tractor.at.0 += 80;
    }
    let log = world.jinker.as_mut().and_then(|jinker| jinker.log.take());
    logger::jinker::hitch(&mut world, log);
    assert!(!shed::in_bay(&world));
    let events = no_calls(press(&mut world, SHIFT));
    assert!(!events.iter().any(|event| matches!(event, Event::LaidIn { .. })), "{events:?}");
    assert!(shed::in_cradle(&world).is_none());
}

#[test]
fn the_saw_tab_cuts_quarters_off_the_giant_into_stock() {
    let mut world = world_at("saw_shed");
    let giant = shed::in_cradle(&world).cloned().unwrap();
    assert_eq!(bar(&world), "Z saw shed");
    open(&mut world);
    // A row for each length of quarters, 2 to 4 m, and the beam's last.
    let cuts = shed::cuts(&world);
    assert_eq!(cuts.len(), 6);
    assert_eq!(cuts[5], Cut::Beam);
    assert_eq!(cuts[0], Cut::Quarters { half_meters: 4 });
    assert_eq!(cuts[4], Cut::Quarters { half_meters: 8 });
    assert_eq!(bar(&world), "Z saw (hold)  ^v pick  X close");

    // Let go a step short, and no cut is made; the work waits, as the
    // workshop's does, and another row loses it.
    let steps = world.tuning.shed.saw_steps;
    held(&mut world, A, steps - 1);
    held(&mut world, Input::NONE, 1);
    assert_eq!(world.menu.unwrap().work, steps - 1);
    assert!(world.stock.is_empty());
    pick(&mut world, 2);
    assert_eq!(world.menu.unwrap().work, 0);

    // Held through, 3 m off the butt end, 4 oak quarters of it into stock.
    let events = cut(&mut world);
    let strokes = (steps / world.tuning.shed.stroke_steps) as usize;
    let sawing = events.iter().filter(|event| matches!(event, Event::ShedSawing { .. })).count();
    assert_eq!(sawing, strokes);
    assert!(events.contains(&Event::Sawn { log: giant.id, pieces: 4, half_meters: 6, left: giant.half_meters - 6 }), "{events:?}");
    assert_eq!(oak(&world, 6), 4);
    assert!(world.stock.iter().all(|piece| piece.tree == giant.tree && !piece.crown));
    assert_eq!(shed::in_cradle(&world).unwrap().half_meters, giant.half_meters - 6);
    world.check_invariants().unwrap();
}

#[test]
fn the_crowns_end_is_cut_into_short_pieces_and_empties_the_cradle() {
    let mut world = world_at("saw_shed");
    if let Some(log) = world.shed.as_mut().and_then(|shed| shed.cradle.as_mut()) {
        log.half_meters = 3;
    }
    let giant = shed::in_cradle(&world).cloned().unwrap();
    open(&mut world);
    assert_eq!(shed::cuts(&world), [Cut::Ends]);
    let events = cut(&mut world);
    assert!(events.contains(&Event::Sawn { log: giant.id, pieces: 4, half_meters: 2, left: 0 }), "{events:?}");
    assert_eq!(oak(&world, 2), 4);
    assert!(world.stock.iter().all(|piece| piece.crown == giant.crown));
    assert!(shed::in_cradle(&world).is_none());
    assert!(shed::cuts(&world).is_empty());
    world.check_invariants().unwrap();
}

#[test]
fn oak_orders_come_onto_the_board_once_oak_reaches_stock() {
    let mut world = world_at("saw_shed");
    orders::top_up(&mut world);
    assert!(!orders::on_board(&world).contains(&Species::Oak));
    open(&mut world);
    cut(&mut world);
    assert!(orders::on_board(&world).contains(&Species::Oak));
    let oaks: Vec<_> = (world.orders.iter()).filter(|order| order.species == Species::Oak).collect();
    assert_eq!(oaks.len(), world.tuning.orders.slots as usize);
    for order in oaks {
        assert!((4..=8).contains(&order.half_meters) && (2..=4).contains(&order.count));
        assert_eq!(order.pay, 20 * order.count * order.half_meters / 2);
    }
    // Under pine's and maple's.
    let last_other = world.orders.iter().rposition(|order| order.species != Species::Oak).unwrap();
    let first_oak = world.orders.iter().position(|order| order.species == Species::Oak).unwrap();
    assert!(last_other < first_oak);
    world.check_invariants().unwrap();
}

#[test]
fn the_plans_check_quarters_until_the_stock_is_full_an_oak_order_filled_and_kept() {
    let mut world = world_at("saw_shed");
    let giant = shed::in_cradle(&world).cloned().unwrap();
    let capacity = logger::warehouse::capacity(&world) as usize;
    open(&mut world);
    // 2 m quarters until there is no room for 4 more.
    let mut cuts = 0;
    while world.stock.len() + 4 <= capacity {
        let events = cut(&mut world);
        assert!(events.iter().any(|event| matches!(event, Event::Sawn { .. })), "{events:?}");
        cuts += 1;
    }
    assert_eq!(world.stock.len(), cuts * 4);
    let room = (capacity - world.stock.len()) as u32;
    assert_eq!(shed::refusal(&world, Cut::Quarters { half_meters: 4 }), Some(Refusal::Room { room }));
    assert_eq!(bar(&world), "room for 4  ^v pick  X close");
    let left = shed::in_cradle(&world).unwrap().half_meters;
    assert_eq!(left, giant.half_meters - 4 * cuts as u32);
    // A fresh press is refused, and holding it does not cut.
    let events = no_calls(press(&mut world, A));
    assert_eq!(events, [Event::SawRefused { log: giant.id, why: Refusal::Room { room } }]);
    let steps = world.tuning.shed.saw_steps;
    held(&mut world, A, steps + 1);
    assert_eq!(shed::in_cradle(&world).unwrap().half_meters, left);

    // An oak order of 2 m filled, and the money is its pay.
    press(&mut world, common::B);
    let index = (world.orders.iter())
        .position(|order| order.species == Species::Oak && order.half_meters == 4)
        .unwrap_or_else(|| {
            let index = world.orders.iter().position(|order| order.species == Species::Oak).unwrap();
            world.orders[index].half_meters = 4;
            index
        });
    let order = world.orders[index].clone();
    let money = world.money;
    assert!(orders::fill(&mut world, index, &mut Vec::new()));
    assert_eq!(world.money, money + order.pay);
    assert_eq!(oak(&world, 4), cuts * 4 - order.count as usize);
    world.check_invariants().unwrap();

    // A save keeps the shed built and what is left in the cradle.
    let kept = save::kept(&world);
    assert_eq!(kept.cradle.as_ref().map(|log| (log.id, log.half_meters)), Some((giant.id, left)));
    let loaded = World::load(1, tuning("clearing"), &Save::of(&kept)).unwrap();
    loaded.check_invariants().unwrap();
    assert!(shed::built(&loaded));
    assert_eq!(shed::in_cradle(&loaded), shed::in_cradle(&world));
    assert!(loaded.known.contains(&Species::Oak));
    // A save from before the shed has none.
    assert_eq!(Kept::default().cradle, None);
}

#[test]
fn the_shed_and_its_cradle_are_drawn() {
    let world = world_at("saw_shed");
    let list = common::draw_list(&world);
    let has = |kind: &str| list.commands().iter().any(|command| command.tag.is_some_and(|tag| tag.kind == kind));
    for kind in [shed::SHED_TAG, shed::SHED_SHADOW_TAG, shed::SKID_TAG, shed::CRADLE_LOG_TAG, shed::ZONE_TAG] {
        assert!(has(kind), "{kind} is drawn");
    }
    // The site, the day it is bought, shows its cradle's skids and the rack,
    // so the yard it keeps is plain, and no zone at its door yet.
    let mut site = world_at("saw_shed");
    let shed = site.shed.as_mut().unwrap();
    shed.built = false;
    shed.cradle = None;
    let list = common::draw_list(&site);
    let has = |kind: &str| list.commands().iter().any(|command| command.tag.is_some_and(|tag| tag.kind == kind));
    assert!(has(shed::SHED_TAG) && has(shed::SKID_TAG) && has(shed::RACK_TAG));
    assert!(!has(shed::CRADLE_LOG_TAG) && !has(shed::ZONE_TAG));
}

#[test]
fn the_site_says_it_stands_by_morning_and_its_cradle_is_walked_over() {
    let mut world = world_at("shed_ready");
    let mut events = Vec::new();
    assert!(shop::buy(&mut world, Item::Shed, &mut events));
    logger::tips::step(&mut world, &events);
    let shown = logger::tips::shown(&world).map(|line| line_of(&line));
    assert_eq!(shown.as_deref(), Some("The shed stands by tomorrow morning"));
    // Only the shed and the rack's trestles are solid; the cradle and the
    // row over the rack are open ground, empty or not.
    let solid = shed::solid_cells(&world);
    for cell in shed::cells(&world) {
        assert_eq!(world.map.is_solid(cell), solid.contains(&cell), "({}, {})", cell.col, cell.row);
    }
    for cell in shed::cradle_cells(&world) {
        assert!(!world.map.is_solid(cell));
    }
    // The logger walks east along the cradle, and by the site the hint bar
    // says when it stands.
    let cradle = shed::cradle_rect(&world);
    world.player = logger::Player::standing_at((cradle.x as i32 + 4, cradle.bottom() as i32 - 2));
    let from = world.player.feet();
    common::hold(&mut world, common::RIGHT, 60);
    assert!(world.player.feet().x >= from.x + 48.0, "walked {:?} from {from:?}", world.player.feet());
    assert_eq!(bar(&world), "shed stands by morning");
    logger::clock::morning(&mut world, true, &mut Vec::new());
    assert!(shed::built(&world));
    assert_ne!(bar(&world), "shed stands by morning");
}

#[test]
fn nothing_but_the_giant_is_put_down_in_the_cradle() {
    let world = world_at("saw_shed");
    let log = shed::in_cradle(&world).cloned().expect("a giant in the cradle");
    let mut world = world;
    world.shed.as_mut().unwrap().cradle = None;
    assert!(logger::haul::put_blocker(&world, &log).is_some(), "the cradle is kept for the jinker");
}
