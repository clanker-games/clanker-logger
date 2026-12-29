//! The orders board, scrap and money (D16, D26): an order is filled all at once
//! from stock, pays, and is replaced at once by a new one of another length; a
//! short one is refused; any piece in stock sells as scrap at a low rate.

use crate::common;

use common::{priced, world_at};
use engine::prelude::*;
use logger::orders::{fill, kinds, sell_scrap, top_up, wanted};
use logger::scenarios::WAREHOUSE_ORDERS;
use logger::{Event, Order, Piece, Species, World};

/// `at_warehouse` at the tests' prices: 2, 3, 3 and 3 m of pine in stock, and
/// orders for 3 of 3 m, 2 of 2 m and 2 of 4 m.
fn at_warehouse() -> World {
    World::new(1, priced("at_warehouse"))
}

fn lengths(world: &World) -> Vec<u32> {
    world.orders.iter().map(|order| order.half_meters).collect()
}

#[test]
fn at_warehouse_has_its_orders_and_the_pieces_of_one_trunk_in_stock() {
    let world = at_warehouse();
    let asked: Vec<(u32, u32)> = (world.orders.iter()).map(|o| (o.count, o.half_meters)).collect();
    assert_eq!(asked, WAREHOUSE_ORDERS);
    let stock: Vec<u32> = world.stock.iter().map(|piece| piece.half_meters).collect();
    assert_eq!(stock, [4, 6, 6, 6]);
    assert_eq!(world.money, 0);
    assert!(world.trunks.is_empty() && world.carry.is_none());
}

#[test]
fn an_order_pays_by_the_meter_and_scrap_a_fifth_of_it() {
    let tuning = priced("clearing").orders;
    // 3 pieces of 3 m at $10 a meter; a half meter rounds down to whole dollars.
    assert_eq!(tuning.pay(Species::Pine, 6, 3), 90);
    assert_eq!(tuning.pay(Species::Pine, 7, 2), 70);
    assert_eq!(tuning.scrap(Species::Pine, 6), 6);
    assert_eq!(tuning.scrap(Species::Pine, 1), 1);
    let order = Order::new(9, Species::Pine, 8, 2, &tuning);
    assert_eq!((order.pay, order.count, order.half_meters), (80, 2, 8));
}

#[test]
fn filling_an_order_pays_and_takes_the_stock() {
    let mut world = at_warehouse();
    let order = world.orders[0].clone();
    let butt = world.stock[0].clone();
    let mut events = Vec::new();
    assert!(fill(&mut world, 0, &mut events));
    assert_eq!(events, [Event::OrderFilled { order: order.id, pay: 90, money: 90 }]);
    assert_eq!(world.money, 90);
    // The three 3 m pieces went; the 2 m one, which it did not ask for, stays.
    assert_eq!(world.stock, [butt]);
    world.check_invariants().unwrap();
}

#[test]
fn an_order_short_of_its_count_is_refused_and_takes_nothing() {
    let mut world = at_warehouse();
    let before = world.clone();
    let mut events = Vec::new();
    // 2 of 2 m, and the stock holds one.
    assert!(!fill(&mut world, 1, &mut events));
    assert_eq!(events, [Event::OrderRefused { order: world.orders[1].id, short: 1 }]);
    // 2 of 4 m, and it holds none.
    assert!(!fill(&mut world, 2, &mut events));
    assert_eq!(events[1], Event::OrderRefused { order: world.orders[2].id, short: 2 });
    assert_eq!(world, before);
}

#[test]
fn an_order_takes_only_its_own_length_and_only_its_count() {
    let mut world = at_warehouse();
    // A 3.5 m piece is not a 3 m one, and a fourth 3 m piece is left over.
    let spare = Piece { id: 9001, half_meters: 6, ..world.stock[1].clone() };
    let long = Piece { id: 9002, half_meters: 7, ..world.stock[1].clone() };
    world.stock.extend([long.clone(), spare.clone()]);
    assert_eq!(world.orders[0].have(&world.stock), 3, "no more than its count");
    assert_eq!(world.orders[1].have(&world.stock), 1);
    assert!(!world.orders[0].takes(&long));
    let butt = world.stock[0].clone();
    assert!(fill(&mut world, 0, &mut Vec::new()));
    // The first three in stock went, in the order they came.
    assert_eq!(world.stock, [butt, long, spare]);
}

#[test]
fn a_filled_order_is_replaced_at_once_by_one_of_another_length() {
    let mut world = at_warehouse();
    let tuning = world.tuning.orders.clone();
    let offered = tuning.half_meters();
    for round in 0..40 {
        let row = round % world.orders.len();
        let order = world.orders[row].clone();
        // Stock what the order asks for, then fill it.
        world.stock = (0..order.count)
            .map(|n| Piece {
                id: 10_000 + n,
                species: order.species,
                tree: 0,
                half_meters: order.half_meters,
                crown: false,
            })
            .collect();
        let others: Vec<u32> = (world.orders.iter())
            .filter(|other| other.id != order.id)
            .map(|other| other.half_meters)
            .collect();
        assert!(fill(&mut world, row, &mut Vec::new()), "round {round}");
        assert!(world.stock.is_empty());
        assert_eq!(world.orders.len() as u32, tuning.slots, "the board stays full");
        let new = &world.orders[row];
        assert_ne!(new.id, order.id);
        assert_ne!(new.half_meters, order.half_meters, "round {round}: the same length again");
        assert!(!others.contains(&new.half_meters), "round {round}: {:?}", lengths(&world));
        assert!(offered.contains(&new.half_meters));
        assert!((tuning.count_min..=tuning.count_max).contains(&new.count), "{new:?}");
        assert_eq!(new.pay, tuning.pay(new.species, new.half_meters, new.count));
        world.check_invariants().unwrap();
    }
}

#[test]
fn the_board_is_full_from_the_start_and_the_same_for_a_seed() {
    let world = world_at("clearing");
    let tuning = &world.tuning.orders;
    assert_eq!(world.orders.len() as u32, tuning.slots);
    let mut asked = lengths(&world);
    asked.sort_unstable();
    asked.dedup();
    assert_eq!(asked.len() as u32, tuning.slots, "each order asks for its own length");
    assert_eq!(world.orders, world_at("clearing").orders);
    // Another seed, another board, among a few.
    let differs = (2..10).any(|seed| World::new(seed, common::tuning_at("clearing")).orders != world.orders);
    assert!(differs);
}

#[test]
fn the_board_follows_its_slots() {
    let mut world = at_warehouse();
    world.tuning.orders.slots = 5;
    top_up(&mut world);
    assert_eq!(world.orders.len(), 5);
    let mut asked = lengths(&world);
    asked.sort_unstable();
    asked.dedup();
    assert_eq!(asked.len(), 5, "five lengths offered, five asked for");
    world.tuning.orders.slots = 2;
    common::held(&mut world, Input::NONE, 1);
    assert_eq!(lengths(&world), [6, 4], "the first orders stay");
}

#[test]
fn each_species_known_keeps_its_own_orders_and_a_filled_one_is_replaced_in_kind() {
    let mut world = at_warehouse();
    let pine: Vec<Order> = world.orders.clone();
    // Maple reaching stock adds three maple orders under the pine ones (D61).
    world.stock.push(Piece {
        id: world.ids.next_id(),
        species: Species::Maple,
        tree: 0,
        half_meters: 6,
        crown: false,
    });
    common::held(&mut world, Input::NONE, 1);
    let species: Vec<Species> = world.orders.iter().map(|order| order.species).collect();
    assert_eq!(species, [Species::Pine, Species::Pine, Species::Pine, Species::Maple, Species::Maple, Species::Maple]);
    assert_eq!(world.orders[..3], pine[..], "the pine orders stay as they were");
    // A maple order filled gives way to another maple one in its row.
    let row = 4;
    let order = world.orders[row].clone();
    for _ in 0..order.count {
        world.stock.push(Piece {
            id: world.ids.next_id(),
            species: Species::Maple,
            tree: 0,
            half_meters: order.half_meters,
            crown: false,
        });
    }
    let money = world.money;
    assert!(fill(&mut world, row, &mut Vec::new()));
    assert_eq!(world.money, money + order.pay);
    assert_eq!(world.orders[row].species, Species::Maple);
    assert_ne!(world.orders[row].id, order.id);
    assert_eq!(world.orders.len(), 6);
    world.check_invariants().unwrap();
}

#[test]
fn a_board_of_mixed_species_comes_back_to_its_slots_of_each() {
    // A board as an old save kept it: maple orders among pine ones, too many
    // of maple and too few of pine.
    let mut world = at_warehouse();
    world.known.push(Species::Maple);
    let tuning = world.tuning.orders.clone();
    let ids = [world.ids.next_id(), world.ids.next_id(), world.ids.next_id(), world.ids.next_id()];
    world.orders = vec![
        Order::new(ids[0], Species::Maple, 4, 2, &tuning),
        Order::new(ids[1], Species::Pine, 6, 3, &tuning),
        Order::new(ids[2], Species::Maple, 6, 2, &tuning),
        Order::new(ids[3], Species::Maple, 8, 2, &tuning),
    ];
    world.orders.push(Order::new(world.ids.next_id(), Species::Maple, 5, 2, &tuning));
    top_up(&mut world);
    let species: Vec<Species> = world.orders.iter().map(|order| order.species).collect();
    assert_eq!(species, [Species::Pine, Species::Pine, Species::Pine, Species::Maple, Species::Maple, Species::Maple]);
    assert_eq!(world.orders[0].id, ids[1], "the pine order kept, first");
    let maple: Vec<u32> = world.orders[3..].iter().map(|order| order.id).collect();
    assert_eq!(maple, ids[..1].iter().chain(&ids[2..]).copied().collect::<Vec<_>>(), "the first three maple kept");
    world.check_invariants().unwrap();
}

#[test]
fn scrap_sells_one_piece_of_a_kind_at_the_scrap_rate() {
    let mut world = at_warehouse();
    assert_eq!(kinds(&world.stock), [(Species::Pine, 4, 1), (Species::Pine, 6, 3)]);
    let last = world.stock[3].clone();
    let mut events = Vec::new();
    assert!(sell_scrap(&mut world, Species::Pine, 6, &mut events));
    // The one that came last goes, for 3 m at $2.
    assert_eq!(events, [Event::ScrapSold { piece: last.id, pay: 6, money: 6 }]);
    assert_eq!(world.stock.len(), 3);
    assert!(!world.stock.contains(&last));
    assert_eq!(kinds(&world.stock), [(Species::Pine, 4, 1), (Species::Pine, 6, 2)]);
    // None of a kind, nothing sold.
    assert!(!sell_scrap(&mut world, Species::Pine, 7, &mut events));
    assert_eq!((events.len(), world.money), (1, 6));
    // Both kinds here are on order, and a 3.5 m piece would not be.
    assert!(wanted(&world.orders, Species::Pine, 6) && wanted(&world.orders, Species::Pine, 4));
    assert!(!wanted(&world.orders, Species::Pine, 7));
}

#[test]
fn a_run_through_the_menu_is_the_same_every_time_and_restores_halfway() {
    let script = "a wait a wait down a wait right a wait:3 a wait right down a wait b wait:5 a wait a";
    let script = Script::parse_inline(script).unwrap();
    let run = Run::<World>::new(3, priced("at_warehouse"), script);
    if let Err(divergence) = check_determinism(&run) {
        panic!("{divergence:?}");
    }
    if let Err(failure) = check_restore(&run) {
        panic!("{failure:?}");
    }
}
