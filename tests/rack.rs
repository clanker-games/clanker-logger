//! The offcut rack (D69): sold in the workshop's own menu once the workshop is
//! owned, holding `rack` pieces of `rack_half_meters` or less apart from the
//! woodpile's capacity, short pieces filling it first, whether carried, on the
//! sled, from the grapple, the trailer or the truck; the woodpile's limit
//! unchanged for long pieces; the hints and the Stock tab's foot; the rack and
//! its ends drawn and the pile without them; and kept in a save.

use crate::common;

use common::{A, RIGHT, draw_list, no_calls, press, priced};
use engine::prelude::*;
use logger::hud::{hints, line};
use logger::scenarios::WORKSHOP_STOCK;
use logger::warehouse::{self, PILE_TAG};
use logger::workshop::{self, RACK_END_TAG, RACK_TAG};
use logger::{Event, Item, Piece, Species, Store, Tab, World};

fn bar(world: &World) -> String {
    line(&hints(world))
}

fn piece(world: &mut World, half_meters: u32) -> Piece {
    Piece {
        id: world.ids.next_id(),
        species: Species::Pine,
        tree: 0,
        half_meters,
        crown: false,
    }
}

/// `rack` with the logger in the drop zone, the menu shut.
fn at_door(start: &str) -> World {
    let mut world = World::new(1, priced(start));
    let zone = warehouse::drop_zone(&world.map, world.warehouse);
    let feet = zone.center() + vec2(0.0, 2.0);
    world.player = logger::Player::standing_at((feet.x as i32, feet.y as i32));
    world
}

/// Delivers a piece `half_meters` long, carried into the drop zone.
fn deliver(world: &mut World, half_meters: u32) -> Vec<Event> {
    world.carry = Some(piece(world, half_meters));
    let mut events = Vec::new();
    warehouse::deliver(world, &mut events);
    events
}

#[test]
fn the_rack_is_sold_in_the_workshops_menu() {
    let mut world = World::new(1, priced("bench"));
    world.money = 150;
    press(&mut world, A);
    press(&mut world, RIGHT);
    let menu = world.menu.expect("the workshop's menu is open");
    assert_eq!((menu.store, menu.tab), (Store::Workshop, Tab::Shop));
    assert_eq!(logger::shop::for_sale(&world, Store::Workshop), [Item::Rack]);
    assert_eq!(logger::menu::about(&world), ["Holds 12 pieces of 1.5 m or less,", "besides the woodpile."]);
    assert_eq!(bar(&world), "Z buy  <> tab  X close");
    let events = no_calls(press(&mut world, A));
    assert_eq!(events, [Event::Bought { item: Item::Rack, price: 150, money: 0 }]);
    assert_eq!(logger::menu::lines(&world)[2], format!("{:<2}{:<22}{}", ">", "Offcut rack", "owned"));
    // The warehouse's own shop never lists it, nor before the workshop.
    assert!(!logger::shop::for_sale(&world, Store::Warehouse).contains(&Item::Rack));
    world.bought.clear();
    assert!(!logger::shop::on_sale(&world, Item::Rack));
}

#[test]
fn short_pieces_go_in_the_rack_and_the_rest_on_the_pile() {
    let world = World::new(1, priced("rack"));
    // `WORKSHOP_STOCK`'s pieces of 1.5 m and less are racked, the rest piled.
    let short = WORKSHOP_STOCK.iter().filter(|&&half| half <= 3).count();
    assert_eq!(warehouse::racked(&world).len(), short);
    assert_eq!(warehouse::piled(&world) as usize, WORKSHOP_STOCK.len() - short);
    assert!(warehouse::racked(&world).iter().all(|piece| piece.half_meters <= 3));
    assert_eq!(warehouse::room(&world), warehouse::Room { rack: 12 - short as u32, pile: 12 - 2 });
    // A 2 m piece is not short: orders ask for it.
    assert!(warehouse::rackable(&world, 3) && !warehouse::rackable(&world, 4));
}

#[test]
fn the_pile_keeps_its_limit_and_short_pieces_fill_the_rack_past_it() {
    let mut world = at_door("rack");
    // Fill the pile with 4 m pieces to its capacity.
    while warehouse::piled(&world) < warehouse::capacity(&world) {
        let events = deliver(&mut world, 8);
        assert!(matches!(events[..], [Event::Delivered { .. }]), "{events:?}");
    }
    assert_eq!(bar(&world), "Z warehouse");
    world.carry = Some(piece(&mut world, 8));
    assert!(bar(&world).starts_with("stock full 12/12"), "{}", bar(&world));
    let id = world.carry.as_ref().map(|piece| piece.id).unwrap();
    let mut events = Vec::new();
    warehouse::deliver(&mut world, &mut events);
    assert_eq!(events, [Event::StockFull { piece: id }]);
    // A short piece still goes in, into the rack.
    world.carry = Some(piece(&mut world, 2));
    let racked = warehouse::racked(&world).len();
    assert!(bar(&world).starts_with(&format!("Z rack {racked}/12")), "{}", bar(&world));
    world.carry = None;
    while warehouse::racked(&world).len() < 12 {
        let events = deliver(&mut world, 1);
        assert!(matches!(events[..], [Event::Delivered { .. }]), "{events:?}");
    }
    assert_eq!(world.stock.len(), 24);
    world.check_invariants().unwrap();
    // Both full, a short piece is refused too.
    let events = deliver(&mut world, 1);
    assert!(matches!(events[..], [Event::StockFull { .. }]), "{events:?}");
}

#[test]
fn without_the_rack_a_short_piece_takes_the_piles_room() {
    let mut world = at_door("workshop");
    while (world.stock.len() as u32) < warehouse::capacity(&world) {
        deliver(&mut world, 1);
    }
    assert_eq!(warehouse::racked(&world).len(), 0);
    let events = deliver(&mut world, 1);
    assert!(matches!(events[..], [Event::StockFull { .. }]), "{events:?}");
}

#[test]
fn a_load_unloads_each_piece_that_fits_in_order() {
    let mut world = World::new(1, priced("rack"));
    while warehouse::piled(&world) < warehouse::capacity(&world) {
        let long = piece(&mut world, 8);
        world.stock.push(long);
    }
    let load: Vec<Piece> = [8, 2, 6, 3].into_iter().map(|half| piece(&mut world, half)).collect();
    assert_eq!(warehouse::would_take(&world, &load), 2);
    let left = warehouse::take_in(&mut world, load.clone());
    assert_eq!(left, [load[0].clone(), load[2].clone()]);
    assert!(world.stock.contains(&load[1]) && world.stock.contains(&load[3]));
}

#[test]
fn the_stock_tab_says_how_full_the_pile_and_the_rack_are() {
    let mut world = at_door("rack");
    press(&mut world, A);
    press(&mut world, RIGHT);
    assert_eq!(world.menu.map(|menu| menu.tab), Some(Tab::Stock));
    let short = WORKSHOP_STOCK.iter().filter(|&&half| half <= 3).count();
    let piled = WORKSHOP_STOCK.len() - short;
    assert_eq!(
        logger::menu::about(&world),
        [format!("Wood {piled}/12, rack {short}/12."), "Goods 0/12, out in your arms.".to_string()]
    );
    for line in logger::menu::lines(&world) {
        assert!(line.len() <= logger::menu::COLUMNS, "`{line}`");
    }
}

#[test]
fn the_rack_is_drawn_with_an_end_for_each_piece_and_the_pile_without_them() {
    let world = World::new(1, priced("workshop"));
    let list = draw_list(&world);
    assert_eq!(list.tagged(RACK_TAG).count(), 0);
    let piled = |list: &DrawList| {
        let mut ids: Vec<u32> = list.tagged(PILE_TAG).map(|command| command.tag.unwrap().id).collect();
        ids.dedup();
        ids.len()
    };
    assert_eq!(piled(&list), WORKSHOP_STOCK.len());
    let world = World::new(1, priced("rack"));
    let list = draw_list(&world);
    assert_eq!(list.tagged(RACK_TAG).count(), 1);
    let racked = warehouse::racked(&world);
    assert_eq!(list.tagged(RACK_END_TAG).count(), racked.len());
    assert_eq!(piled(&list), WORKSHOP_STOCK.len() - racked.len());
    for piece in &racked {
        assert_eq!(list.tagged(RACK_END_TAG).filter(|command| command.tag.unwrap().id == piece.id).count(), 1);
        assert_eq!(list.tagged(PILE_TAG).filter(|command| command.tag.unwrap().id == piece.id).count(), 0);
    }
    // The rack and its ends right after the lean-to, among the figures.
    let lean_to = common::index_of(&list, workshop::LEAN_TO_TAG, 0);
    assert_eq!(common::index_of(&list, RACK_TAG, 0), lean_to + 1);
}

#[test]
fn the_rack_and_what_it_holds_are_kept_in_a_save() {
    let world = World::new(1, priced("rack"));
    let save = world.save().expect("the game saves");
    let loaded = World::load(1, priced("clearing"), &save).expect("the save loads");
    assert!(logger::shop::owned(&loaded, Item::Rack));
    assert_eq!(warehouse::racked(&loaded).len(), warehouse::racked(&world).len());
    loaded.check_invariants().unwrap();
}
