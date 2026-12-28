//! Heavy equipment (D56): the barn, bought in the warehouse's menu for money
//! and 8 pieces of 4 m pine from stock, a site on its lot at once and built
//! the next morning, refused short of the pine or with its lot not clear; the
//! tractor, sold at the garage once the barn stands and waiting at the west
//! road's end; driven as the truck at the walk's pace, out of the ford and
//! seen by the train; its felling head, `a` held at a tree, felling it by the
//! ghost in half a second or refused when blocked; and a save that raises the
//! barn again and stands the tractor on its apron.

use crate::common;

use common::{A, B, DOWN, LEFT, RIGHT, UP, draw_list, held, index_of, press};
use engine::prelude::*;
use logger::barn::{self, BARN_SHADOW_TAG, BARN_TAG};
use logger::felling::{self, Blocker};
use logger::hud::{hints, line};
use logger::menu::{self, Offer, Tab};
use logger::tractor::{self, TRACTOR_SHADOW_TAG, TRACTOR_TAG};
use logger::{Barn, Event, Facing, Item, PLAYER_TAG, Store, Tractor, Truck, Tuning, World, rail, save, shop, town};

/// The tuning at `start` with the prices these tests count in: the menu's,
/// the barn at $1,500 and 8 pieces of 4 m pine, the tractor at $3,000, 60 px/s
/// and a grip of 30 steps.
fn tuning(start: &str) -> Tuning {
    let mut tuning = common::priced(start);
    tuning.shop.barn_price = 1500;
    tuning.shop.barn_pieces = 8;
    tuning.shop.barn_half_meters = 8;
    tuning.shop.tractor_price = 3000;
    tuning.tractor.speed = 60.0;
    tuning.tractor.grip_steps = 30;
    tuning
}

/// The world at `start`, with no train for a long while.
fn world_at(start: &str) -> World {
    let mut world = World::new(1, tuning(start));
    world.rail.until = 1_000_000;
    world.check_invariants().unwrap();
    world
}

fn bar(world: &World) -> String {
    line(&hints(world))
}

fn the_tractor(world: &World) -> &Tractor {
    world.tractor.as_ref().expect("a tractor")
}

/// The barn bought and built, without the menu.
fn built(world: &mut World) {
    world.bought.push(Item::Barn);
    barn::raise(world);
    world.barn = Some(Barn { built: true });
}

/// Opens the warehouse's menu on its shop with the barn picked.
fn barn_row(world: &mut World) {
    press(world, A);
    while world.menu.map(|menu| menu.tab) != Some(Tab::Shop) {
        press(world, RIGHT);
    }
    let row = shop::for_sale(world, Store::Warehouse).iter().position(|&item| item == Item::Barn).unwrap();
    for _ in 0..row {
        press(world, DOWN);
    }
}

#[test]
fn the_barn_is_bought_with_pine_and_money_and_stands_the_next_morning() {
    let mut world = world_at("barn_ready");
    assert_eq!(barn::have(&world), 8);
    let before = world.stock.len();
    barn_row(&mut world);
    assert_eq!(menu::offer(&world), Offer::Buy);
    assert!(bar(&world).starts_with("Z buy"), "{}", bar(&world));
    assert_eq!(menu::about(&world), ["Takes 8 pieces of 4 m pine from", "stock. Stands by next morning."]);
    assert!(!shop::for_sale(&world, Store::Garage).contains(&Item::Tractor), "no tractor without a barn");

    let events = press(&mut world, A);
    assert_eq!(events, [Event::Bought { item: Item::Barn, price: 1500, money: 0 }]);
    // The pine is taken from stock, the rest left; the lot is a site, solid.
    assert_eq!(world.stock.len(), before - 8);
    assert_eq!(barn::have(&world), 0);
    assert_eq!(world.barn, Some(Barn { built: false }));
    assert!(barn::cells(&world).iter().all(|&cell| world.map.is_solid(cell)));
    assert_eq!(barn::sprite(world.barn.unwrap()), "barn_site");
    assert!(!shop::for_sale(&world, Store::Garage).contains(&Item::Tractor), "no tractor while it is a site");
    assert_eq!(bar(&world), "owned  ^v pick  <> tab  X close");

    // The next morning, slept or not, it stands, and the garage sells the tractor.
    let mut events = Vec::new();
    logger::clock::morning(&mut world, false, &mut events);
    assert!(events.contains(&Event::BarnBuilt));
    assert!(barn::built(&world));
    assert_eq!(barn::sprite(world.barn.unwrap()), "barn");
    assert!(shop::for_sale(&world, Store::Garage).contains(&Item::Tractor));
    world.check_invariants().unwrap();
}

#[test]
fn the_barn_is_refused_short_of_money_or_pine_or_with_its_lot_not_clear() {
    // No money: refused as any purchase is.
    let mut world = world_at("barn_ready");
    world.money = 1000;
    barn_row(&mut world);
    assert_eq!(menu::offer(&world), Offer::Poor(500));
    assert_eq!(press(&mut world, A), [Event::PurchaseRefused { item: Item::Barn, price: 1500, money: 1000 }]);

    // The money but none of the pine: the stock holds 2, 3, 3 and 3 m.
    let mut world = world_at("at_warehouse");
    world.money = 1500;
    barn_row(&mut world);
    assert_eq!(menu::offer(&world), Offer::Timber(8));
    assert!(bar(&world).starts_with("need 8 more 4 m pine"), "{}", bar(&world));
    assert_eq!(press(&mut world, A), [Event::TimberShort { item: Item::Barn, have: 0, need: 8 }]);
    assert!(world.barn.is_none());

    // Everything but the lot, where the truck is parked.
    let mut world = world_at("barn_ready");
    world.bought.push(Item::Truck);
    let lot = barn::lot(&world).center();
    world.truck = Some(Truck::standing_at((lot.x as i32, lot.y as i32)));
    world.check_invariants().unwrap();
    barn_row(&mut world);
    // Bought all the same, the lot roped off (D100): `tests/roped.rs`.
    assert_eq!(menu::offer(&world), Offer::Buy);
    let events = press(&mut world, A);
    let bought = Event::Bought { item: Item::Barn, price: 1500, money: 0 };
    assert_eq!(events, [bought, Event::LotRoped { item: Item::Barn, by: barn::Blocker::Vehicle }]);
    assert_eq!((world.money, barn::have(&world), world.barn), (0, 0, None));
    assert_eq!(menu::offer(&world), Offer::Roped);
    assert!(bar(&world).starts_with("barn: move what is parked"), "{}", bar(&world));
}

#[test]
fn a_stump_on_the_lot_is_cleared_and_the_lot_lies_clear_of_the_yard() {
    let mut world = world_at("barn_ready");
    let lot = barn::cells(&world);
    // The lot is plain ground on the map as drawn, clear of the drop zone, the
    // woodpile's first stacks and the truck's and the cow's spots.
    assert!(lot.iter().all(|&cell| matches!(world.map.kind(cell), Some("grass" | "dirt"))));
    let zone = logger::warehouse::drop_zone(&world.map, world.warehouse);
    assert!(!barn::lot(&world).overlaps(zone));
    for spawn in ["truck", "cow", "start"] {
        let cell = world.map.spawns_of(spawn).next().unwrap();
        assert!(!lot.contains(&cell), "the {spawn} spawn is on the lot");
    }
    let stump = logger::Stump {
        id: 0,
        species: logger::Species::Pine,
        cell: lot[7],
        look: logger::Look::of(lot[7]),
        ground: 0,
        giant: false,
    };
    world.stumps.push(stump);
    barn_row(&mut world);
    press(&mut world, A);
    assert!(world.stumps.iter().all(|stump| !lot.contains(&stump.cell)));
}

#[test]
fn the_garage_sells_the_tractor_once_the_barn_stands_and_it_waits_at_the_roads_end() {
    let mut world = common::at_door(tuning("town"), Store::Garage);
    assert!(!shop::for_sale(&world, Store::Garage).contains(&Item::Tractor));
    built(&mut world);
    assert_eq!(shop::for_sale(&world, Store::Garage), [Item::Truck, Item::Tractor]);
    world.money = 3000;
    press(&mut world, A);
    press(&mut world, DOWN);
    let events = press(&mut world, A);
    assert_eq!(events, [Event::Bought { item: Item::Tractor, price: 3000, money: 0 }]);
    let spot = world.map.spawns_of(town::TRUCK_ROAD).next().unwrap();
    let middle = world.map.cell_rect(Cell::new(spot.col + tractor::ROAD_EAST, spot.row)).center();
    assert_eq!(the_tractor(&world).at, (middle.x as i32, middle.y as i32));
    world.check_invariants().unwrap();
}

#[test]
fn the_tractor_is_boarded_and_driven_at_the_walks_pace() {
    let mut world = world_at("barn");
    let tractor = the_tractor(&world).clone();
    assert_eq!(tractor.at, barn::apron(&world));
    // Below it, facing up at it: `a` gets in.
    let rect = tractor.rect();
    world.player = logger::Player::standing_at((tractor.at.0, rect.bottom() as i32 + 4));
    world.player.facing = Facing::Up;
    assert_eq!(bar(&world), "Z drive");
    let events = common::no_calls(press(&mut world, A));
    assert_eq!(events, [Event::TractorStarted]);
    assert!(tractor::driving(&world));
    // On the apron, `a` would take the head off the front (D64).
    assert_eq!(bar(&world), "Z head off  X get out");
    // West along the road a second: 60 px, a pixel a step.
    held(&mut world, LEFT, 60);
    assert_eq!(the_tractor(&world).at, (tractor.at.0 - 60, tractor.at.1));
    assert_eq!(the_tractor(&world).facing, Facing::Left);
    // Up into the yard it turns where it fits.
    held(&mut world, UP, 20);
    assert_eq!(the_tractor(&world).facing, Facing::Up);
    let events = common::no_calls(press(&mut world, B));
    assert_eq!(events, [Event::GotOut]);
    assert!(!tractor::driving(&world));
}

#[test]
fn the_tractor_is_held_at_the_fords_edge_and_the_train_sees_it() {
    let mut world = world_at("ford");
    let ford = world.ford.unwrap();
    built(&mut world);
    world.bought.push(Item::Tractor);
    let mut parked = Tractor::standing_at((ford.x as i32 + 16, ford.y as i32 - 10));
    parked.facing = Facing::Down;
    world.tractor = Some(parked);
    world.player = logger::Player::standing_at((ford.x as i32 + 16, ford.y as i32 - 4));
    world.check_invariants().unwrap();
    tractor::board(&mut world, &mut Vec::new());
    held(&mut world, DOWN, 120);
    let rect = the_tractor(&world).rect();
    assert!(!rect.overlaps(ford), "the tractor drove into the ford: {rect:?}");
    assert!(rect.bottom() >= ford.y - 2.0, "it stops at the ford's edge: {rect:?}");

    // On the rails, it is among what the train stops short of.
    let mut world = world_at("on_track");
    built(&mut world);
    world.bought.push(Item::Tractor);
    let feet = world.player.feet();
    world.player = logger::Player::standing_at((feet.x as i32 - 40, feet.y as i32));
    world.tractor = Some(Tractor::standing_at((feet.x as i32, feet.y as i32 - 4)));
    world.check_invariants().unwrap();
    assert!(rail::on_track(&world).contains(&the_tractor(&world).rect()));
}

#[test]
fn holding_a_in_the_tractor_fells_the_tree_by_the_ghost_in_half_a_second() {
    let mut world = world_at("tractor");
    let index = tractor::target(&world).expect("a tree in the head's reach");
    let id = world.trees[index].id;
    let ghost = felling::ghost(&world).expect("the ghost shows from the seat");
    assert_eq!((ghost.tree, ghost.toward, ghost.blocked), (id, Facing::Right, None));
    assert_eq!(bar(&world), "hold Z fell  X get out");

    // Let go early, it lets go, and the tree stands.
    let events = common::no_calls(held(&mut world, A, 10));
    assert_eq!(events, [Event::Gripped { tree: id }]);
    held(&mut world, Input::NONE, 1);
    assert_eq!(the_tractor(&world).grip, None);
    assert!(world.trees.iter().any(|tree| tree.id == id));

    // Held, it fells it on the 30th step, onto the ghost's cells.
    let events = common::no_calls(held(&mut world, A, 29));
    assert_eq!(events, [Event::Gripped { tree: id }]);
    let events = common::no_calls(held(&mut world, A, 1));
    assert!(
        matches!(events[..], [Event::TreeFelled { tree, toward: Facing::Right, .. }] if tree == id),
        "{events:?}"
    );
    let trunk = world.trunks.last().expect("the trunk lies");
    assert_eq!(trunk.cells(&world.map), ghost.cells);
    assert_eq!(the_tractor(&world).grip, None);
}

#[test]
fn a_blocked_fall_is_refused_and_the_head_never_grips() {
    let mut world = world_at("tractor");
    let index = tractor::target(&world).unwrap();
    let ghost = felling::ghost(&world).unwrap();
    // The truck parked across the way the tree would fall.
    world.bought.push(Item::Truck);
    let lie = world.map.cell_rect(ghost.cells[ghost.cells.len() / 2]).center();
    let mut parked = Truck::standing_at((lie.x as i32, lie.y as i32));
    parked.facing = Facing::Down;
    world.truck = Some(parked);
    world.check_invariants().unwrap();
    let blocked = felling::ghost(&world).unwrap().blocked;
    assert!(matches!(blocked, Some(Blocker::Truck { .. })), "{blocked:?}");
    assert!(bar(&world).starts_with("blocked: fell another way"), "{}", bar(&world));
    let id = world.trees[index].id;
    let events = common::no_calls(held(&mut world, A, 40));
    assert_eq!(events, [Event::FellRefused { tree: id, toward: Facing::Right }]);
    assert!(world.trees.iter().any(|tree| tree.id == id));
}

#[test]
fn the_barn_and_the_tractor_are_drawn_with_their_shadows_and_the_driver_hidden() {
    let world = world_at("tractor");
    let list = draw_list(&world);
    index_of(&list, BARN_TAG, 0);
    index_of(&list, TRACTOR_TAG, 0);
    assert!(index_of(&list, BARN_SHADOW_TAG, 0) < index_of(&list, BARN_TAG, 0));
    assert!(index_of(&list, TRACTOR_SHADOW_TAG, 0) < index_of(&list, TRACTOR_TAG, 0));
    assert!(list.tagged(PLAYER_TAG).next().is_none(), "the logger is hidden in the tractor");
}

#[test]
fn a_save_raises_the_barn_and_stands_the_tractor_on_its_apron() {
    let mut world = world_at("tractor");
    held(&mut world, A, 30);
    let kept = save::kept(&world);
    let loaded = World::load(7, Tuning::default(), &Save::of(&kept)).expect("the save loads");
    loaded.check_invariants().unwrap();
    assert!(barn::built(&loaded));
    assert!(barn::cells(&loaded).iter().all(|&cell| loaded.map.kind(cell) == Some(barn::BUILDING_KIND)));
    let tractor = loaded.tractor.as_ref().expect("the tractor");
    assert_eq!((tractor.at, tractor.driven), (barn::apron(&loaded), false));
}

#[test]
fn the_plans_check_barn_from_stock_tractor_driven_home_a_pine_felled_and_a_load() {
    // The barn from stock, and the morning it stands.
    let mut world = world_at("barn_ready");
    barn_row(&mut world);
    press(&mut world, A);
    press(&mut world, B);
    logger::clock::morning(&mut world, true, &mut Vec::new());
    assert!(barn::built(&world));
    // The tractor bought (the garage's menu is tested above): it waits at the
    // west road's end.
    world.money = 3000;
    assert!(shop::buy(&mut world, Item::Tractor, &mut Vec::new()));
    let waiting = the_tractor(&world).clone();
    world.player = logger::Player::standing_at((waiting.at.0, waiting.rect().bottom() as i32 + 4));
    world.player.facing = Facing::Up;
    assert_eq!(common::no_calls(press(&mut world, A)), [Event::TractorStarted]);
    // Home along the road east, down past the barn's front, and on to its apron.
    let apron = barn::apron(&world);
    held(&mut world, RIGHT, 150);
    held(&mut world, DOWN, 16);
    while the_tractor(&world).at.0 < apron.0 {
        let before = the_tractor(&world).at;
        held(&mut world, RIGHT, 1);
        assert_ne!(the_tractor(&world).at, before, "stuck at {before:?} on the way home");
    }
    let home = the_tractor(&world).at;
    assert!(home.0 == apron.0 && (home.1 - apron.1).abs() <= 16, "home at {home:?}, the apron {apron:?}");
    // A pine felled with the head, then a save and a load.
    let (index, at) = logger::scenarios::tractor_by(&world, Facing::Right).expect("a pine to fell");
    let id = world.trees[index].id;
    if let Some(tractor) = world.tractor.as_mut() {
        (tractor.at, tractor.facing) = (at, Facing::Right);
    }
    held(&mut world, Input::NONE, 1);
    let events = common::no_calls(held(&mut world, A, 30));
    assert!(events.iter().any(|event| matches!(event, Event::TreeFelled { tree, .. } if *tree == id)), "{events:?}");
    let loaded = World::load(1, tuning("clearing"), &Save::of(&save::kept(&world))).expect("the save loads");
    loaded.check_invariants().unwrap();
    assert!(barn::built(&loaded));
    assert_eq!(loaded.tractor.as_ref().map(|tractor| tractor.at), Some(apron));
    assert!(!loaded.trees.iter().any(|tree| tree.id == id), "the pine stays felled");
}
