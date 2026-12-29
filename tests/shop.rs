//! The shop (D5, D26): a purchase takes its price from the money and is owned
//! from then on; one without the money is refused; the bigger warehouse adds to
//! the stock's capacity, and a second and a third after it (D68), the pile
//! drawn on both sides of the warehouse.

use crate::common;

use common::{A, press, priced};
use engine::prelude::*;
use logger::shop::{buy, owned};
use logger::warehouse::{PILE_TAG, capacity, pile_spot};
use logger::{Store, barn, shop};
use logger::{Event, Item, World};

#[test]
fn a_purchase_without_the_money_is_refused() {
    let mut world = World::new(1, priced("at_warehouse"));
    world.money = 499;
    let before = world.clone();
    let mut events = Vec::new();
    assert!(!buy(&mut world, Item::Cow, &mut events));
    assert_eq!(events, [Event::PurchaseRefused { item: Item::Cow, price: 500, money: 499 }]);
    assert!(!owned(&world, Item::Cow));
    assert_eq!(world, before, "nothing is taken");
}

#[test]
fn a_purchase_takes_its_price_and_is_owned_once() {
    let mut world = World::new(1, priced("at_warehouse"));
    world.money = 620;
    let mut events = Vec::new();
    assert!(buy(&mut world, Item::Cow, &mut events));
    assert_eq!(events, [Event::Bought { item: Item::Cow, price: 500, money: 120 }]);
    assert!(owned(&world, Item::Cow));
    assert_eq!(world.bought, [Item::Cow]);
    // Owned, it is not bought again, with the money or without.
    world.money = 2000;
    assert!(!buy(&mut world, Item::Cow, &mut events));
    assert_eq!((events.len(), world.money), (1, 2000));
    world.check_invariants().unwrap();
}

#[test]
fn the_bigger_warehouse_holds_more_stock() {
    // Carrying in the zone, the stock full at 12.
    let mut world = World::new(1, priced("stock_full"));
    assert_eq!((capacity(&world), world.stock.len()), (12, 12));
    let carried = world.carry.clone().expect("carrying");
    assert_eq!(press(&mut world, A), [Event::StockFull { piece: carried.id }]);
    world.money = 150;
    assert!(buy(&mut world, Item::Capacity, &mut Vec::new()));
    assert_eq!((capacity(&world), world.money), (18, 0));
    // Now the piece goes in, and the pile draws all 13.
    assert_eq!(press(&mut world, A), [Event::Delivered { piece: carried.id, stock: 13 }]);
    let list = common::draw_list(&world);
    let mut piled: Vec<u32> = list.tagged(PILE_TAG).filter_map(|c| c.tag).map(|tag| tag.id).collect();
    piled.sort_unstable();
    piled.dedup();
    assert_eq!(piled.len(), 13);
}

#[test]
fn each_bigger_warehouse_is_sold_once_the_one_before_it_is_owned_up_to_48() {
    let mut world = World::new(1, priced("at_warehouse"));
    let listed = |world: &World| -> Vec<Item> {
        (shop::for_sale(world, Store::Warehouse).into_iter())
            .filter(|item| matches!(item, Item::Capacity | Item::Capacity2 | Item::Capacity3))
            .collect()
    };
    assert_eq!(listed(&world), [Item::Capacity]);
    world.money = 2250;
    // Out of turn, the next is not sold.
    assert!(!buy(&mut world, Item::Capacity2, &mut Vec::new()));
    assert_eq!(world.money, 2250);
    for (item, price, holds, next) in [
        (Item::Capacity, 150, 18, vec![Item::Capacity, Item::Capacity2]),
        (Item::Capacity2, 600, 30, vec![Item::Capacity, Item::Capacity2, Item::Capacity3]),
        (Item::Capacity3, 1500, 48, vec![Item::Capacity, Item::Capacity2, Item::Capacity3]),
    ] {
        let mut events = Vec::new();
        let money = world.money;
        assert!(buy(&mut world, item, &mut events));
        assert_eq!(events, [Event::Bought { item, price, money: money - price }]);
        assert_eq!(capacity(&world), holds);
        assert_eq!(listed(&world), next);
        world.check_invariants().unwrap();
    }
    assert_eq!(Item::Capacity2.name(&world.tuning.shop), "Warehouse II +12");
    assert_eq!(Item::Capacity3.about(&world.tuning), "The stock holds 18 more pieces.");
    // A save keeps them.
    let kept = logger::save::kept(&world);
    let loaded = logger::save::load(1, priced("clearing"), &Save::of(&kept)).expect("the save loads");
    assert_eq!(capacity(&loaded), 48);
}

#[test]
fn a_stock_of_48_piles_east_of_the_warehouse_and_then_west_of_it_clear_of_the_barn() {
    let mut tuning = priced("stockpile");
    tuning.start = "stockpile".to_string();
    let mut world = World::new(1, tuning);
    assert_eq!((capacity(&world), world.stock.len()), (48, 48));
    // Every piece is drawn.
    let list = common::draw_list(&world);
    let mut piled: Vec<u32> = list.tagged(PILE_TAG).filter_map(|c| c.tag).map(|tag| tag.id).collect();
    piled.sort_unstable();
    piled.dedup();
    assert_eq!(piled.len(), 48);
    // Six stacks of eight: the first three east of the warehouse as the
    // smaller stock's are, the rest west of it, behind the lean-to and clear
    // of its 32 by 28 sprite (D69); no two pieces in one place.
    let spots: Vec<Vec2> = (0..48).map(|index| pile_spot(&world, index)).collect();
    assert!(spots[..24].iter().all(|spot| spot.x > 0.0));
    assert!(spots[24..].iter().all(|spot| spot.x < 0.0));
    let at = logger::workshop::LEAN_TO_AT;
    let lean_to = Rect::new(at.x, at.y - 28.0, 32.0, 28.0);
    for spot in &spots[24..] {
        let piece = Rect::new(spot.x, spot.y - 2.0, 16.0, 2.0);
        assert!(!piece.overlaps(lean_to), "a piece at {spot:?} on the lean-to {lean_to:?}");
    }
    for (k, a) in spots.iter().enumerate() {
        assert!(spots[k + 1..].iter().all(|b| a != b), "two pieces at {a:?}");
    }
    // Twelve pieces lie as the bigger warehouse's first twelve did.
    let small = World::new(1, priced("at_warehouse"));
    for index in 0..12 {
        assert_eq!(pile_spot(&small, index), logger::warehouse::PILE_AT + vec2((index / 6) as f32 * 20.0, -((index % 6) as f32) * 4.0));
    }
    // With the barn on its lot, no 4 m piece of the pile lies on it.
    world.barn = Some(logger::Barn { built: true });
    let lot = barn::lot(&world);
    let base = world.warehouse_base();
    for spot in spots {
        let piece = Rect::new(base.x + spot.x, base.y + spot.y - 2.0, 16.0, 2.0);
        assert!(!piece.overlaps(lot), "a piece at {spot:?} on the barn's lot {lot:?}");
    }
}

#[test]
fn every_item_has_a_name_that_fits_its_row_and_a_price() {
    let tuning = priced("clearing").shop;
    for item in Item::ALL {
        let name = item.name(&tuning);
        assert!(!name.is_empty() && name.len() <= 21, "`{name}` runs into the price");
        assert!(item.price(&tuning) > 0);
    }
}
