//! The river (M12, D47): the ford that the logger and the cow wade and the
//! truck cannot, the broken bridge repaired at its sign, the far side laid out,
//! and maple: its trees, its weight and pay, and the board that asks for it once
//! a piece of it has reached stock.

use crate::common;

use common::{A, DOWN, RIGHT, held, press, walk_to, world_at};
use engine::prelude::*;
use logger::hud::{hints, line};
use logger::{
    Event, Facing, Item, Order, Piece, Species, Truck, World, cow, haul, orders, river, save, scenarios, trees, truck,
    warehouse,
};

/// The hint bar as one line.
fn bar(world: &World) -> String {
    line(&hints(world))
}

/// Whether the logger's feet stand on a cell of `kind`.
fn feet_on(world: &World, kind: &str) -> bool {
    let feet = world.player.feet() - vec2(0.0, 1.0);
    world.map.cell_at(feet).and_then(|cell| world.map.kind(cell)) == Some(kind)
}

#[test]
fn the_far_side_is_laid_out_with_its_ways_over_and_its_maple() {
    let world = world_at("clearing");
    let map = &world.map;
    for place in [river::FORD, river::BRIDGE, river::SIGN, "station_site", "cabin_site"] {
        assert_eq!(map.spawns_of(place).count(), 1, "{place}");
    }
    assert!(river::cells_of(map, river::FORD_KIND).len() >= 16);
    assert!(!river::cells_of(map, river::BRIDGE_KIND).is_empty());
    assert!(!river::cells_of(map, river::GAP_KIND).is_empty());
    assert!(river::cells_of(map, river::GAP_KIND).iter().all(|&cell| map.is_solid(cell)));
    assert!(!river::cells_of(map, river::FORD_KIND).iter().any(|&cell| map.is_solid(cell)));
    // The far bank's trees are maple, the home side's pine (D40).
    let ford = map.spawns_of(river::FORD).next().unwrap();
    let maples = world.trees.iter().filter(|tree| tree.species == Species::Maple).count();
    assert!(maples > 1000, "{maples} maples");
    assert!(world.trees.iter().filter(|tree| tree.species == Species::Maple).all(|tree| tree.trunk.row > ford.row));
    assert!(
        (world.trees.iter())
            .filter(|tree| tree.trunk.row < 100 && !tree.giant)
            .all(|tree| tree.species == Species::Pine)
    );
    // Every map tree takes its id in reading order, whatever its species, so a
    // save names the same trees; the giant oaks, placed by code, come after
    // them (D87).
    let map_trees: Vec<&logger::Tree> = world.trees.iter().filter(|tree| !tree.giant).collect();
    assert!(map_trees.windows(2).all(|pair| {
        (pair[0].trunk.row, pair[0].trunk.col) < (pair[1].trunk.row, pair[1].trunk.col) && pair[0].id < pair[1].id
    }));
}

#[test]
fn the_logger_wades_the_ford_at_their_own_pace() {
    let mut world = world_at("ford");
    assert_eq!(world.player.facing, Facing::Down);
    let ford = world.ford.expect("the map has a ford");
    let start = world.player.feet().y;
    let mut waded = 0;
    let mut step = 0;
    while world.player.feet().y <= ford.bottom() + 8.0 {
        step += 1;
        assert!(step <= 200, "not over: {:?}", world.player.feet());
        held(&mut world, DOWN, 1);
        assert_eq!(world.player.feet().y, start + step as f32, "stopped at step {step}");
        waded += u32::from(feet_on(&world, river::FORD_KIND));
    }
    // The ford is 5 cells across the logger's column, 40 steps at a pixel each.
    assert!(waded >= 32, "{waded} steps in the ford");
}

#[test]
fn the_truck_is_held_at_the_fords_edge() {
    let mut world = world_at("ford");
    let ford = world.ford.unwrap();
    // The truck on the trail's end, its nose at the bank, facing the ford.
    world.bought.push(Item::Truck);
    let mut parked = Truck::standing_at((ford.x as i32 + 16, ford.y as i32 - 10));
    parked.facing = Facing::Down;
    world.truck = Some(parked);
    world.player = logger::Player::standing_at((ford.x as i32 + 16, ford.y as i32 - 4));
    world.check_invariants().unwrap();
    truck::board(&mut world, &mut Vec::new());
    held(&mut world, DOWN, 120);
    let rect = world.truck.as_ref().unwrap().rect();
    assert!(!rect.overlaps(ford), "the truck drove into the ford: {rect:?}");
    assert!(rect.bottom() >= ford.y - 2.0, "it stops at the ford's edge, not short of it: {rect:?}");
}

#[test]
fn the_bridge_is_broken_until_repaired_at_its_sign() {
    let mut world = world_at("bridge");
    assert!(!river::repaired(&world));
    assert_eq!(bar(&world), "Z fix bridge $2000");
    let list = common::draw_list(&world);
    common::index_of(&list, river::SIGN_TAG, 0);
    // The deck from the north bank ends at the gap: the road south stops there.
    let bridge = world.map.spawns_of(river::BRIDGE).next().unwrap();
    let mut walker = world.clone();
    walker.player = logger::Player::on_cell(&walker.map, bridge);
    held(&mut walker, DOWN, 200);
    let gap_top = river::cells_of(&walker.map, river::GAP_KIND)[0].row as f32 * 8.0;
    assert_eq!(walker.player.feet().y, gap_top, "the logger stops at the gap");

    let events = press(&mut world, A);
    assert_eq!(
        common::no_calls(events),
        [Event::Bought {
            item: Item::Bridge,
            price: 2000,
            money: 0
        }]
    );
    assert!(river::repaired(&world));
    assert!(river::cells_of(&world.map, river::GAP_KIND).is_empty());
    assert!(!bar(&world).contains("bridge"), "{}", bar(&world));
    let list = common::draw_list(&world);
    assert!(!list.commands().iter().any(|c| c.tag.is_some_and(|tag| tag.kind == river::SIGN_TAG)));
    // Now the road goes over: on foot, and in the truck.
    walker.bought.push(Item::Bridge);
    river::repair(&mut walker);
    held(&mut walker, DOWN, 120);
    assert!(walker.player.feet().y > gap_top + 40.0, "the logger crosses: {:?}", walker.player.feet());
    let mut driver = world.clone();
    driver.bought.push(Item::Truck);
    let deck = world.map.cell_rect(bridge);
    let mut parked = Truck::standing_at((deck.right() as i32, deck.y as i32 - 8));
    parked.facing = Facing::Down;
    driver.truck = Some(parked);
    driver.player = logger::Player::standing_at((deck.right() as i32, deck.y as i32 - 2));
    driver.check_invariants().unwrap();
    truck::board(&mut driver, &mut Vec::new());
    held(&mut driver, DOWN, 60);
    let rect = driver.truck.as_ref().unwrap().rect();
    assert!(rect.y > gap_top + 40.0, "the truck crosses: {rect:?}");
}

#[test]
fn the_repair_is_refused_without_the_money_and_kept_in_a_save() {
    let mut world = world_at("bridge");
    world.money = 1500;
    assert_eq!(bar(&world), "bridge: short $500");
    let events = common::no_calls(press(&mut world, A));
    assert_eq!(
        events,
        [Event::PurchaseRefused {
            item: Item::Bridge,
            price: 2000,
            money: 1500
        }]
    );
    assert!(!river::repaired(&world));
    // Repaired, a save keeps it, and a load lays the deck again.
    world.money = 2000;
    press(&mut world, A);
    let kept = save::kept(&world);
    let loaded = World::load(1, common::tuning_at("clearing"), &Save::of(&kept)).unwrap();
    assert!(river::repaired(&loaded));
    assert!(river::cells_of(&loaded.map, river::GAP_KIND).is_empty());
    loaded.check_invariants().unwrap();
}

#[test]
fn maple_is_heavier_longer_and_better_paid() {
    let haul = &logger::Tuning::default().haul;
    let pay = &logger::Tuning::default().orders;
    // 30 kg a meter: 2.5 m lifts, 3 m does not, over 1.3 m is heavy (D47).
    assert_eq!(haul.kg(Species::Maple, 5), 75);
    assert!(haul.kg(Species::Maple, 5) <= haul.limit_kg && haul.kg(Species::Maple, 6) > haul.limit_kg);
    assert!(haul.kg(Species::Maple, 2) <= haul.heavy_kg && haul.kg(Species::Maple, 3) > haul.heavy_kg);
    // Four times pine's pay and scrap (D61).
    assert_eq!(Order::new(0, Species::Maple, 6, 2, pay).pay, 240);
    assert_eq!(Order::new(0, Species::Pine, 6, 2, pay).pay, 60);
    assert_eq!(pay.scrap(Species::Maple, 6), 24);
    // Trunks of 10 to 14 m, by a hash of the cell, every length among them.
    let world = world_at("clearing");
    let lengths: std::collections::BTreeSet<u32> =
        (world.trees.iter()).filter(|tree| tree.species == Species::Maple).map(|tree| tree.length()).collect();
    assert_eq!(lengths, (20..=28).collect());
}

#[test]
fn a_maple_falls_as_a_maple_trunk_drawn_as_one() {
    let mut world = world_at("maple");
    let index = logger::felling::target(&world.player, &world.map, &world.trees).expect("a maple in reach");
    let tree = world.trees[index].clone();
    assert_eq!(tree.species, Species::Maple);
    for _ in 0..400 {
        held(&mut world, A, 1);
        if !world.trunks.is_empty() {
            break;
        }
    }
    let trunk = world.trunks[0].clone();
    assert_eq!((trunk.species, trunk.half_meters, trunk.crown), (Species::Maple, tree.length(), true));
    assert_eq!(world.stumps[0].species, Species::Maple);
    // It is drawn once it has come down (D112).
    held(&mut world, Input::NONE, logger::fx::FALL_STEPS);
    let list = common::draw_list(&world);
    // Every command tagged with it, its shadow's among them, as text.
    let drawn = |tag: &str, id: u32| -> String {
        (list.commands().iter())
            .filter(|command| command.tag.is_some_and(|t| t.kind == tag && t.id == id))
            .map(|command| format!("{:?}", command.op))
            .collect()
    };
    assert!(drawn("trunk", trunk.id).contains("maple_log_butt_across"), "{}", drawn("trunk", trunk.id));
    assert!(drawn("trunk", trunk.id).contains("maple_log_tip_across"));
    assert!(!drawn("trunk", trunk.id).contains("\"log_"));
    assert!(drawn(trees::STUMP_TAG, tree.id).contains("maple_stump"));
}

#[test]
fn the_board_asks_for_maple_once_a_piece_of_it_reaches_stock() {
    let mut world = world_at("at_warehouse");
    let species = |world: &mut World, rounds: u32| {
        let mut maples = 0;
        for _ in 0..rounds {
            orders::rotate(world, &mut Vec::new());
            maples += world.orders.iter().filter(|order| order.species == Species::Maple).count();
        }
        maples
    };
    assert_eq!(species(&mut world, 60), 0, "maple asked for before any reached stock");
    // A maple piece carried into the drop zone and delivered.
    world.carry = Some(Piece {
        id: world.ids.next_id(),
        species: Species::Maple,
        tree: 0,
        half_meters: 4,
        crown: false,
    });
    let stock = world.stock.len() as u32;
    assert!(warehouse::in_zone(&world));
    warehouse::deliver(&mut world, &mut Vec::new());
    assert_eq!(world.stock.len() as u32, stock + 1);
    held(&mut world, Input::NONE, 1);
    assert_eq!(world.known, [Species::Pine, Species::Maple]);
    // From then on the board holds three maple orders under its three pine
    // ones, each of its own length among its species, though the piece is
    // sold, and every morning's new order is of the species it replaces (D61).
    let board = |world: &World| -> Vec<Species> { world.orders.iter().map(|order| order.species).collect() };
    let six = [Species::Pine, Species::Pine, Species::Pine, Species::Maple, Species::Maple, Species::Maple];
    assert_eq!(board(&world), six);
    while let Some((kind, half, _)) = orders::kinds(&world.stock).first().copied() {
        orders::sell_scrap(&mut world, kind, half, &mut Vec::new());
    }
    for _ in 0..60 {
        orders::rotate(&mut world, &mut Vec::new());
        held(&mut world, Input::NONE, 1);
        assert_eq!(board(&world), six);
        for species in [Species::Pine, Species::Maple] {
            let mut lengths: Vec<u32> = (world.orders.iter())
                .filter(|order| order.species == species)
                .map(|order| order.half_meters)
                .collect();
            lengths.sort_unstable();
            lengths.dedup();
            assert_eq!(lengths.len(), 3, "{:?}", world.orders);
        }
    }
    // A save keeps what the board knows, and the board with it.
    let loaded = World::load(1, common::tuning_at("clearing"), &Save::of(&save::kept(&world))).unwrap();
    assert_eq!(loaded.known, [Species::Pine, Species::Maple]);
    assert_eq!(loaded.orders, world.orders);
}

/// The check that ends M12 (plan.md): from `cow_owned`, the cow is led from the
/// yard by the old foot trail over the ford, a maple is felled on the far bank,
/// its whole trunk loaded on the sled and brought back over the ford and
/// delivered, and the board then asks for maple; at no step is the cow or the
/// sled on a solid cell, and both wade the ford.
#[test]
fn a_maple_is_brought_home_over_the_ford_with_the_cow() {
    let mut world = world_at("cow_owned");
    let yard = world.map.spawns_of(cow::SPAWN).next().unwrap();
    walk_to(&mut world, yard, &mut |_| {});
    assert!(matches!(common::no_calls(press(&mut world, A))[..], [Event::LeadTaken { .. }]));
    let (mut cow_waded, mut sled_waded) = (0, 0);
    let mut watch = |world: &World| {
        let cow = world.cow.as_ref().unwrap();
        let tuning = &world.tuning.cow;
        assert!(!world.map.blocks(cow.sled_rect(tuning)), "the sled is on a solid cell");
        assert!(!world.map.blocks(cow::body_at(cow.at())), "the cow is on a solid cell");
        let ford = world.ford.unwrap();
        cow_waded += u32::from(cow::body_at(cow.at()).overlaps(ford));
        sled_waded += u32::from(cow.sled_rect(tuning).overlaps(ford));
    };
    // Over the ford to the maple nearest it that falls east.
    let ford = world.map.spawns_of(river::FORD).next().unwrap();
    let index = scenarios::tree_to_fell_from(&world, ford, Facing::Right, true, Some(Species::Maple))
        .expect("a maple to fell");
    let tree = world.trees[index].clone();
    let spot = scenarios::stand_by(&world, index, Facing::Right);
    let cell = world.map.cell_at(spot.body.rect().center()).unwrap();
    walk_to(&mut world, cell, &mut watch);
    let to = spot.feet();
    common::walk_feet(&mut world, (to.x as i32, to.y as i32), &mut watch);
    held(&mut world, RIGHT, 1);
    for _ in 0..400 {
        held(&mut world, A, 1);
        if !world.trunks.is_empty() {
            break;
        }
    }
    let trunk = world.trunks.first().expect("the maple fell").clone();
    assert_eq!((trunk.species, trunk.half_meters), (Species::Maple, tree.length()));
    held(&mut world, Input::NONE, 30);
    // The whole trunk on the sled, too heavy to lift.
    let first = trunk.cells(&world.map)[0];
    walk_to(&mut world, first, &mut watch);
    assert_eq!(haul::piece_at_hand(&world), Some(0));
    let kg = world.tuning.haul.kg(trunk.species, trunk.half_meters);
    assert!(kg > world.tuning.haul.limit_kg);
    let events = common::no_calls(held(&mut world, A, 18));
    assert_eq!(events, [Event::Loaded { trunk: trunk.id, kg }], "{}", bar(&world));
    held(&mut world, Input::NONE, 1);
    // Home over the ford, and into stock.
    let zone = Cell::new(world.warehouse.col + 2, world.warehouse.row + 1);
    walk_to(&mut world, zone, &mut watch);
    assert!(warehouse::in_zone(&world));
    let delivered = common::no_calls(press(&mut world, A));
    assert_eq!(delivered, [Event::Delivered { piece: trunk.id, stock: 1 }]);
    assert!(cow_waded > 20 && sled_waded > 20, "the cow waded {cow_waded} steps, the sled {sled_waded}");
    assert!(world.known.contains(&Species::Maple), "{:?}", world.known);
    let mut rotations = 0;
    while !world.orders.iter().any(|order| order.species == Species::Maple) {
        rotations += 1;
        assert!(rotations <= 30, "no maple order after 30 mornings");
        orders::rotate(&mut world, &mut Vec::new());
    }
}
