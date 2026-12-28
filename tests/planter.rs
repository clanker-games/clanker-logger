//! The cow's seed planter and saplings put back (D73): sold at the farm once
//! the cow is owned, waiting in the yard, swapped for the sled with `a` and
//! refused with a log on it; Shift held walks straight on, the arrows doing
//! nothing, and plants every second tree cell from the hands, passing quietly
//! over a cell that takes none and stopping when they run out; the Stock tab
//! puts the saplings in hand back and takes them out; the crate of 25; a save.

use crate::common;

use common::{A, DOWN, LEFT, SHIFT, at_door, draw_list, held, index_of, press};
use engine::prelude::*;
use logger::cow::{self, Hitch};
use logger::hud::{hints, line};
use logger::menu::{Menu, Tab};
use logger::planter::{self, SPARE_TAG};
use logger::save::{self};
use logger::shop::{self, for_sale};
use logger::{Event, Item, Piece, Species, Store, Tuning, World, planting, trees};

fn world_at(start: &str) -> World {
    World::new(1, common::priced(start))
}

fn bar(world: &World) -> String {
    line(&hints(world))
}

fn hitch(world: &World) -> Hitch {
    world.cow.as_ref().expect("a cow").hitch
}

/// The cells of the saplings planted, in the order they were.
fn planted(world: &World) -> Vec<Cell> {
    world.planted.iter().map(|young| young.cell).collect()
}

/// Shift held, with up pressed too, which does nothing while it is.
fn shift_up() -> Input {
    Input { up: true, ..SHIFT }
}

#[test]
fn the_planter_is_sold_at_the_farm_once_the_cow_is_owned() {
    let mut world = at_door(common::priced("town"), Store::Farm);
    world.money = 2000;
    // The garden's packs (D90) follow, always on sale.
    let farm = |world: &World| -> Vec<Item> {
        (for_sale(world, Store::Farm).into_iter()).filter(|item| !matches!(item, Item::Garden(_))).collect()
    };
    assert_eq!(farm(&world), [Item::Cow]);
    assert!(shop::buy(&mut world, Item::Cow, &mut Vec::new()));
    assert_eq!(farm(&world), [Item::Cow, Item::Planter]);
    let price = world.tuning.shop.planter_price;
    assert_eq!(price, 400);
    let money = world.money;
    assert!(shop::buy(&mut world, Item::Planter, &mut Vec::new()));
    assert_eq!(world.money, money - price);
    assert!(planter::owned(&world));
    world.check_invariants().unwrap();
}

#[test]
fn bought_the_planter_waits_in_the_yard_and_is_drawn_there() {
    let world = world_at("planter_yard");
    assert_eq!(hitch(&world), Hitch::Sled);
    assert_eq!(planter::spare(&world), Some(Hitch::Planter));
    index_of(&draw_list(&world), SPARE_TAG, 0);
    // Without the planter nothing waits there.
    let world = world_at("cow_owned");
    assert_eq!(planter::spare(&world), None);
}

#[test]
fn a_at_the_planter_swaps_it_for_the_sled_and_back() {
    let mut world = world_at("planter_yard");
    assert!(bar(&world).starts_with("Z hitch planter"), "{}", bar(&world));
    let events = press(&mut world, A);
    assert!(events.contains(&Event::Hitched { hitch: Hitch::Planter }), "{events:?}");
    assert_eq!(hitch(&world), Hitch::Planter);
    assert_eq!(planter::spare(&world), Some(Hitch::Sled));
    assert!(!cow::can_load(&world), "the planter takes no log");
    assert!(bar(&world).starts_with("Z hitch sled"), "{}", bar(&world));
    let events = press(&mut world, A);
    assert!(events.contains(&Event::Hitched { hitch: Hitch::Sled }), "{events:?}");
    assert_eq!(hitch(&world), Hitch::Sled);
    assert!(cow::can_load(&world));
}

#[test]
fn the_swap_is_refused_with_a_log_on_the_sled() {
    let mut world = world_at("planter_yard");
    let log = Piece {
        id: 9000,
        species: Species::Pine,
        tree: 0,
        half_meters: 6,
        crown: false,
    };
    world.cow.as_mut().unwrap().load = Some(log);
    assert!(bar(&world).contains("unload sled to swap"), "{}", bar(&world));
    let events = press(&mut world, A);
    assert!(events.contains(&Event::HitchRefused { log: 9000 }), "{events:?}");
    assert_eq!(hitch(&world), Hitch::Sled);
}

#[test]
fn shift_held_walks_straight_on_and_plants_every_second_tree_cell() {
    let mut world = world_at("planter");
    assert!(bar(&world).starts_with("Shift row 25"), "{}", bar(&world));
    let start = world.player.feet();
    let first = world.map.cell_at(start - vec2(0.0, 1.0)).unwrap();
    let events = held(&mut world, shift_up(), 30);
    assert!(bar(&world).starts_with("planting, "), "{}", bar(&world));
    let events = [events, held(&mut world, shift_up(), 90)].concat();
    let feet = world.player.feet();
    assert_eq!(feet.y, start.y, "up did nothing while Shift was held");
    assert_eq!(feet.x, start.x + 120.0, "a pixel a step east");
    assert!(!events.iter().any(|event| matches!(event, Event::PlantRefused { .. })));
    let cells = planted(&world);
    assert!(cells.len() >= 2, "{cells:?}");
    assert_eq!(world.saplings, 25 - cells.len() as u32);
    for cell in &cells {
        assert_eq!(cell.row, first.row, "all in the row walked: {cells:?}");
        assert!(cell.col >= first.col, "none before where Shift was pressed: {cells:?}");
        assert!((cell.col as f32) * 8.0 + 8.0 <= feet.x, "behind the logger: {cells:?}");
    }
    let spacing = world.tuning.cow.spacing * trees::TREE_CELL;
    for pair in cells.windows(2) {
        assert_eq!(pair[1].col - pair[0].col, spacing, "every second tree cell: {cells:?}");
    }
}

#[test]
fn letting_go_of_shift_gives_the_arrows_back() {
    let mut world = world_at("planter");
    held(&mut world, SHIFT, 40);
    assert!(world.cow.as_ref().unwrap().row.is_some());
    let x = world.player.feet().x;
    held(&mut world, LEFT, 8);
    assert!(world.cow.as_ref().unwrap().row.is_none());
    assert_eq!(world.player.feet().x, x - 8.0);
    // Pressed again, a new row begins where the logger is now.
    held(&mut world, Input { left: true, ..SHIFT }, 4);
    assert_eq!(world.player.feet().x, x - 12.0, "a row walked west, the way they face");
}

#[test]
fn the_row_stops_when_the_saplings_in_hand_run_out() {
    let mut world = world_at("planter");
    world.saplings = 2;
    let x = world.player.feet().x;
    held(&mut world, SHIFT, 160);
    assert_eq!(planted(&world).len(), 2);
    assert_eq!(world.saplings, 0);
    assert!(world.cow.as_ref().unwrap().row.is_none());
    assert!(world.player.feet().x < x + 160.0, "the logger stops walking on");
    assert!(bar(&world).contains("no saplings"), "{}", bar(&world));
}

#[test]
fn the_row_passes_quietly_over_a_cell_that_takes_none() {
    let mut probe = world_at("planter");
    held(&mut probe, SHIFT, 120);
    let cells = planted(&probe);
    let skip = cells[1];
    // The second sapling's tree cell, both cells of its row, made dirt.
    let mut world = world_at("planter");
    let left = skip.col - skip.col % trees::TREE_CELL;
    for col in left..left + trees::TREE_CELL {
        world.map.set(Cell::new(col, skip.row), "dirt");
    }
    let events = held(&mut world, SHIFT, 120);
    assert!(!events.iter().any(|event| matches!(event, Event::PlantRefused { .. })), "quietly");
    let cells = planted(&world);
    assert_eq!(cells[0], probe.planted[0].cell);
    assert!(cells.iter().all(|cell| cell.col / trees::TREE_CELL != left / trees::TREE_CELL));
    assert_eq!(cells[1].col / trees::TREE_CELL, left / trees::TREE_CELL + 1, "the next tree cell: {cells:?}");
}

#[test]
fn the_stock_tab_puts_the_saplings_in_hand_back_and_takes_them_out() {
    let mut world = world_at("at_warehouse");
    world.saplings = 7;
    world.menu = Some(Menu {
        tab: Tab::Stock,
        row: 0,
        store: Store::Warehouse,
        work: 0,
    });
    let rows = logger::menu::row_count(&world, Tab::Stock);
    for _ in 1..rows {
        press(&mut world, DOWN);
    }
    assert!(logger::menu::lines(&world).iter().any(|line| line.contains("7 saplings") && line.contains("in hand")));
    assert!(bar(&world).starts_with("Z put back"), "{}", bar(&world));
    let events = press(&mut world, A);
    assert!(events.contains(&Event::SaplingsStored { count: 7 }), "{events:?}");
    assert_eq!((world.saplings, world.saplings_kept), (0, 7));
    assert!(world.menu.is_some(), "the menu stays open");
    assert!(logger::menu::lines(&world).iter().any(|line| line.contains("7 saplings") && line.contains("kept")));
    assert!(bar(&world).starts_with("Z take out"), "{}", bar(&world));
    // Kept, they offer no planting.
    let mut shut = world.clone();
    shut.menu = None;
    assert!(planting::spot(&shut).is_none());
    let events = press(&mut world, A);
    assert!(events.contains(&Event::SaplingsTaken { count: 7 }), "{events:?}");
    assert_eq!((world.saplings, world.saplings_kept), (7, 0));
}

#[test]
fn a_crate_brings_25_saplings_and_is_bought_again_and_again() {
    let mut world = world_at("at_warehouse");
    world.money = 500;
    assert!(for_sale(&world, Store::Warehouse).contains(&Item::SaplingCrate));
    for round in 1..=2 {
        assert!(shop::buy(&mut world, Item::SaplingCrate, &mut Vec::new()));
        assert_eq!(world.saplings, 25 * round);
    }
    assert_eq!(world.money, 500 - 2 * 110);
    assert!(!shop::owned(&world, Item::SaplingCrate));
}

#[test]
fn a_save_keeps_the_planter_hitched_and_the_saplings_kept() {
    let mut world = world_at("planter");
    world.saplings_kept = 4;
    let kept = save::kept(&world);
    let loaded = World::load(1, Tuning::default(), &Save::of(&kept)).expect("the save loads");
    assert_eq!(hitch(&loaded), Hitch::Planter);
    assert_eq!((loaded.saplings, loaded.saplings_kept), (25, 4));
    assert_eq!(planter::spare(&loaded), Some(Hitch::Sled));
    loaded.check_invariants().unwrap();
    // A save from before has the sled on.
    let old = save::Kept {
        bought: vec![Item::Cow],
        ..save::Kept::default()
    };
    let loaded = World::load(1, Tuning::default(), &Save::of(&old)).expect("the save loads");
    assert_eq!(hitch(&loaded), Hitch::Sled);
}

