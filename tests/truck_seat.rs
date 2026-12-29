//! Loading the truck from its seat (D119): at the wheel in the drop zone with
//! nothing on it to unload, `a` opens the stock, its one tab, and puts a piece
//! or an armful on the truck a press; `b` shuts it with the logger still at the
//! wheel; until the truck next moves `a` opens it again, and after that it
//! unloads.

use crate::common;

use common::{A, B, DOWN, LEFT, RIGHT, UP, held, no_calls, press, priced};
use engine::prelude::*;
use logger::menu::{self, Offer, Tab, lines, open_tabs};
use logger::warehouse::{self, Stored, TakeRefusal};
use logger::{Armful, Event, Good, Item, Menu, Piece, Species, Store, Truck, World, icons, truck};

/// `truck_at_wheel` with a bed of 6 and a stock of 12, whatever the tuning
/// says, and no train.
fn at_the_wheel() -> World {
    let mut tuning = priced("truck_at_wheel");
    tuning.truck.speed = 120.0;
    tuning.truck.capacity = 6;
    let mut world = World::new(1, tuning);
    world.rail.until = 1_000_000;
    world
}

fn bar(world: &World) -> String {
    logger::hud::line(&logger::hud::hints(world))
}

fn the_truck(world: &World) -> &Truck {
    world.truck.as_ref().expect("a truck")
}

fn loads(world: &World) -> u32 {
    truck::loads(the_truck(world))
}

/// `count` pieces of pine `half_meters` long.
fn pines(world: &mut World, count: u32, half_meters: u32) -> Vec<Piece> {
    (0..count)
        .map(|_| Piece {
            id: world.ids.next_id(),
            species: Species::Pine,
            tree: 0,
            half_meters,
            crown: false,
        })
        .collect()
}

/// Presses `input` for a step and lets it go: what happened, animals' calls
/// aside.
fn tap(world: &mut World, input: Input) -> Vec<Event> {
    let events = no_calls(press(world, input));
    world.check_invariants().unwrap();
    events
}

/// The menu's line of tabs, under its title.
fn tab_line(world: &World) -> String {
    menu::line(&menu::tabs(world, Tab::Stock))
}

#[test]
fn at_the_wheel_in_the_zone_with_nothing_on_the_truck_a_opens_the_stock() {
    let mut world = at_the_wheel();
    assert!(warehouse::in_zone(&world) && the_truck(&world).empty());
    assert_eq!(bar(&world), "Z load truck  X get out");
    assert_eq!(tap(&mut world, A), []);
    assert_eq!(world.menu, Some(Menu { tab: Tab::Stock, row: 0, store: Store::Warehouse, work: 0 }));
    assert!(truck::driving(&world) && menu::at_wheel(&world));
    assert_eq!(open_tabs(&world), [Tab::Stock]);
    assert_eq!(bar(&world), "Z load truck  ^v pick  X close");
    assert_eq!(tab_line(&world), "Load truck 0/6");
    assert_eq!(menu::about(&world)[1], "Onto the truck at the door.");
}

#[test]
fn the_press_that_opens_the_stock_takes_nothing_till_let_go() {
    let mut world = at_the_wheel();
    let stock = world.stock.clone();
    assert_eq!(no_calls(held(&mut world, A, 30)), []);
    assert!(world.menu.is_some());
    assert_eq!((&world.stock, loads(&world)), (&stock, 0));
}

#[test]
fn from_the_seat_the_bed_is_filled_in_one_go() {
    let mut world = at_the_wheel();
    world.goods.clear();
    // One too heavy to lift goes on as any other.
    world.stock = pines(&mut world, 7, 6);
    let long = pines(&mut world, 1, 12);
    world.stock.extend(long);
    let ids = |world: &World| {
        let mut ids: Vec<u32> = world.stock.iter().chain(&the_truck(world).load).map(|piece| piece.id).collect();
        ids.sort_unstable();
        ids
    };
    let before = ids(&world);
    tap(&mut world, A);
    tap(&mut world, UP);
    for load in 1..=6 {
        assert_eq!(menu::offer(&world), Offer::LoadBed);
        let events = tap(&mut world, A);
        assert!(
            matches!(events[..], [Event::TookOut { count: 1, .. }, Event::TruckLoaded { load: on, .. }] if on == load),
            "{events:?}"
        );
        assert_eq!(tab_line(&world), format!("Load truck {load}/6"));
        assert!(world.menu.is_some(), "it stays open for more");
    }
    assert!(the_truck(&world).load.iter().any(|piece| piece.half_meters == 12));
    assert!(bar(&world).starts_with("truck full"), "{}", bar(&world));
    assert_eq!(tap(&mut world, A), [Event::TakeRefused { why: TakeRefusal::BedFull }]);
    assert_eq!(world.stock.len(), 2);
    assert_eq!(ids(&world), before, "none lost and none made");
}

#[test]
fn goods_go_on_from_the_seat_an_armful_a_press() {
    let mut world = at_the_wheel();
    world.stock.clear();
    world.goods = vec![Good::Birdhouse; 5];
    tap(&mut world, A);
    let armful = Good::Birdhouse.armful();
    assert_eq!(
        tap(&mut world, A),
        [
            Event::TookOut { piece: None, good: Some(Good::Birdhouse), count: armful },
            Event::GoodsLoaded { good: Good::Birdhouse, count: armful, load: 1 },
        ]
    );
    assert_eq!(world.goods.len() as u32, 5 - armful);
    assert!(world.arms.is_none() && world.menu.is_some());
}

#[test]
fn b_shuts_the_stock_with_the_logger_still_at_the_wheel() {
    let mut world = at_the_wheel();
    let at = the_truck(&world).at;
    tap(&mut world, A);
    assert_eq!(no_calls(held(&mut world, B, 20)), []);
    assert!(world.menu.is_none() && truck::driving(&world));
    assert_eq!(the_truck(&world).at, at);
    // Let go and pressed again, it gets out.
    held(&mut world, Input::NONE, 1);
    assert_eq!(tap(&mut world, B), [Event::GotOut]);
    assert!(!the_truck(&world).loading);
}

#[test]
fn the_truck_stands_still_with_the_stock_open() {
    let mut world = at_the_wheel();
    let stood = (the_truck(&world).at, the_truck(&world).facing);
    // Opened with an arrow held, it does not move on that step either.
    held(&mut world, Input { a: true, ..RIGHT }, 1);
    assert!(menu::at_wheel(&world));
    for arrow in [LEFT, RIGHT, UP, DOWN] {
        held(&mut world, arrow, 20);
        assert_eq!((the_truck(&world).at, the_truck(&world).facing), stood);
        assert_eq!(world.menu.map(|menu| menu.tab), Some(Tab::Stock));
        world.check_invariants().unwrap();
    }
}

#[test]
fn a_opens_the_stock_again_until_the_truck_moves_and_then_unloads() {
    let mut world = at_the_wheel();
    let stocked = world.stock.len();
    tap(&mut world, A);
    tap(&mut world, A);
    tap(&mut world, A);
    assert_eq!(loads(&world), 2);
    // Shut to look about, and opened again: the part load stays on and is
    // added to.
    tap(&mut world, B);
    held(&mut world, Input::NONE, 120);
    assert_eq!(bar(&world), "Z load truck  X get out");
    assert_eq!(tap(&mut world, A), []);
    assert!(menu::at_wheel(&world));
    tap(&mut world, A);
    assert_eq!((loads(&world), world.stock.len()), (3, stocked - 3));
    tap(&mut world, B);
    // Moved, still in the zone, `a` unloads, and does not open the menu too.
    held(&mut world, RIGHT, 2);
    held(&mut world, Input::NONE, 1);
    assert!(warehouse::in_zone(&world));
    assert_eq!(bar(&world), "Z unload 3  X get out");
    assert_eq!(tap(&mut world, A), [Event::Unloaded { pieces: 3, stock: stocked as u32 }]);
    assert!(world.menu.is_none());
    // The next press opens it, with nothing on the truck.
    assert_eq!(bar(&world), "Z load truck  X get out");
    tap(&mut world, A);
    assert!(menu::at_wheel(&world));
}

#[test]
fn turned_or_got_out_of_and_into_again_the_truck_unloads() {
    // Turned where it stands: the way it faces is enough.
    let mut world = at_the_wheel();
    tap(&mut world, A);
    tap(&mut world, A);
    tap(&mut world, B);
    assert!(truck::opens_stock(&world));
    held(&mut world, LEFT, 1);
    assert!(!truck::opens_stock(&world));
    // Out and in again.
    let mut world = at_the_wheel();
    tap(&mut world, A);
    tap(&mut world, A);
    tap(&mut world, B);
    assert_eq!(tap(&mut world, B), [Event::GotOut]);
    truck::board(&mut world, &mut Vec::new());
    assert_eq!(bar(&world), "Z unload 1  X get out");
    world.check_invariants().unwrap();
}

#[test]
fn an_oak_beam_alone_on_the_bed_does_not_keep_the_stock_shut() {
    let mut world = at_the_wheel();
    let beam = Armful { good: Good::Beam, count: 1 };
    world.truck.as_mut().unwrap().goods = vec![beam];
    assert_eq!(bar(&world), "Z load truck  X get out");
    tap(&mut world, A);
    assert_eq!(tab_line(&world), "Load truck 1/6");
    tap(&mut world, A);
    assert_eq!((loads(&world), &the_truck(&world).goods), (2, &vec![beam]));
}

#[test]
fn an_empty_stock_opens_and_says_so() {
    let mut world = at_the_wheel();
    world.stock.clear();
    world.goods.clear();
    tap(&mut world, A);
    assert!(lines(&world).iter().any(|line| line.trim() == "Nothing to load."), "{:?}", lines(&world));
    assert_eq!(bar(&world), "nothing to load  X close");
    assert_eq!(tap(&mut world, A), []);
    tap(&mut world, B);
    assert!(world.menu.is_none() && truck::driving(&world));
}

#[test]
fn the_last_of_everything_taken_leaves_the_stock_open_and_empty() {
    let mut world = at_the_wheel();
    world.stock = pines(&mut world, 1, 6);
    world.goods.clear();
    tap(&mut world, A);
    assert_eq!(bar(&world), "Z load truck  X close");
    tap(&mut world, A);
    assert_eq!(bar(&world), "nothing to load  X close");
    assert_eq!(world.menu.map(|menu| menu.row), Some(0));
}

#[test]
fn from_the_seat_the_garden_and_the_saplings_are_not_listed() {
    let mut world = at_the_wheel();
    world.garden = vec![Good::GravelPath; 8];
    (world.saplings, world.saplings_kept) = (3, 4);
    let stays = |&(what, _): &(Stored, u32)| {
        matches!(what, Stored::Garden(_) | Stored::SaplingsKept | Stored::SaplingsInHand)
    };
    assert_eq!(warehouse::stored(&world).iter().filter(|row| stays(row)).count(), 3);
    tap(&mut world, A);
    let rows = warehouse::stored(&world);
    assert!(!rows.is_empty() && !rows.iter().any(stays), "{rows:?}");
    // With only those inside there is nothing to load.
    world.stock.clear();
    world.goods.clear();
    assert_eq!(bar(&world), "nothing to load  X close");
    tap(&mut world, A);
    tap(&mut world, B);
    assert_eq!((world.garden.len(), world.saplings, world.saplings_kept), (8, 3, 4));
    assert_eq!(warehouse::stored(&world).len(), 3, "listed again");
}

#[test]
fn with_the_small_trailer_twelve_loads_go_on_in_one_go() {
    let mut world = at_the_wheel();
    world.bought.push(Item::TruckTrailer);
    world.goods.clear();
    world.stock = pines(&mut world, 12, 6);
    held(&mut world, Input::NONE, 1);
    tap(&mut world, A);
    for _ in 0..12 {
        tap(&mut world, A);
    }
    assert_eq!((loads(&world), world.stock.len()), (12, 0));
    assert_eq!(tab_line(&world), "Load truck 12/12");
    world.stock = pines(&mut world, 1, 6);
    assert_eq!(tap(&mut world, A), [Event::TakeRefused { why: TakeRefusal::BedFull }]);
}

#[test]
fn every_row_from_the_seat_has_a_picture_and_fits_the_panel() {
    let mut world = at_the_wheel();
    world.stock.clear();
    for half_meters in [2, 3, 5, 12, 22] {
        let more = pines(&mut world, 2, half_meters);
        world.stock.extend(more);
    }
    world.goods.push(Good::Bench);
    tap(&mut world, A);
    let count = menu::row_count(&world, Tab::Stock) as usize;
    assert_eq!(count, warehouse::stored(&world).len());
    assert!((0..count).all(|row| icons::icon(&world, Tab::Stock, row).is_some()));
    for _ in 0..count {
        for line in lines(&world) {
            assert!(line.len() <= menu::COLUMNS, "`{line}`");
        }
        tap(&mut world, DOWN);
    }
}
