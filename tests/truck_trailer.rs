//! The truck's small trailer (D67): sold at the garage once the truck is
//! owned and hitched behind it for good; the truck then holds 12 loads, the
//! six past the bed's riding on the trailer; `a` at it loads the truck; it
//! follows the truck's path round corners without snagging, is unloaded with
//! the truck in the drop zone, blocks a fall, a put-down and a sapling, holds
//! the train, stands behind the truck in town, solid there, and comes home
//! behind it; a save keeps its loads and hitches it again.

use crate::common;

use std::collections::BTreeSet;

use common::{A, DOWN, LEFT, RIGHT, UP, draw_list, held, index_of, press, priced, walk_feet};
use engine::prelude::*;
use logger::felling::Blocker;
use logger::hud::{hints, line};
use logger::planting::{self, Refusal};
use logger::truck::{self, TRUCK_LOAD_TAG, TRUCK_TAG};
use logger::truck_trailer::{self, TRUCK_TRAILER_LOAD_TAG, TRUCK_TRAILER_SHADOW_TAG, TRUCK_TRAILER_TAG};
use logger::{Event, Facing, Item, Piece, Store, Truck, World, shop, warehouse};

/// The world at `start` with the tests' prices (`common::priced`), the train
/// put off unless the start brings one.
fn world_at(start: &str) -> World {
    let mut world = World::new(1, priced(start));
    if !start.contains("train") && !start.contains("track") {
        world.rail.until = 1_000_000;
    }
    world
}

fn bar(world: &World) -> String {
    line(&hints(world))
}

fn the_truck(world: &World) -> &Truck {
    world.truck.as_ref().expect("a truck")
}

fn the_trailer(world: &World) -> &logger::TruckTrailer {
    world.truck_trailer.as_ref().expect("the truck's trailer at home")
}

/// The point `gap` pixels straight behind a middle at `at` facing `facing`.
fn behind(at: (i32, i32), facing: Facing, gap: i32) -> (i32, i32) {
    let (dx, dy) = facing.delta();
    (at.0 - dx * gap, at.1 - dy * gap)
}

#[test]
fn the_garage_sells_it_once_the_truck_is_owned_and_bought_it_stands_behind_the_truck() {
    let mut world = world_at("town");
    assert_eq!(shop::for_sale(&world, Store::Garage), [Item::Truck]);
    world.bought.push(Item::Truck);
    assert_eq!(shop::for_sale(&world, Store::Garage), [Item::Truck, Item::TruckTrailer]);
    assert_eq!(Item::TruckTrailer.name(&world.tuning.shop), "Truck trailer");
    assert_eq!(Item::TruckTrailer.about(&world.tuning), "Hitched behind the truck: 6 more loads, to town too.");

    // Bought with the truck in the yard, it is hitched straight behind it.
    let mut world = world_at("truck_owned");
    world.money = 1000;
    assert_eq!(truck::capacity(&world), 6);
    let mut events = Vec::new();
    assert!(shop::buy(&mut world, Item::TruckTrailer, &mut events));
    assert_eq!(events, [Event::Bought { item: Item::TruckTrailer, price: 800, money: 200 }]);
    assert_eq!(truck::capacity(&world), 12);
    held(&mut world, Input::NONE, 1);
    let truck = the_truck(&world);
    assert_eq!(the_trailer(&world).at(), behind(truck.at, truck.facing, 24));
    assert_eq!(the_trailer(&world).facing, truck.facing);
}

#[test]
fn with_it_the_truck_holds_twelve_six_on_the_bed_and_six_on_the_trailer() {
    let world = world_at("trailer_loaded");
    assert_eq!(truck::loads(the_truck(&world)), 12);
    assert!(truck::full(&world));
    assert_eq!(bar(&world), "X get out  load 12/12");
    let list = draw_list(&world);
    let load = &the_truck(&world).load;
    let (bed, trailer) = load.split_at(6);
    let body = index_of(&list, TRUCK_TRAILER_TAG, 0);
    for piece in bed {
        assert!(index_of(&list, TRUCK_LOAD_TAG, piece.id) > index_of(&list, TRUCK_TAG, 0));
        assert!(list.tagged(TRUCK_TRAILER_LOAD_TAG).all(|c| c.tag.is_some_and(|t| t.id != piece.id)));
    }
    for piece in trailer {
        assert!(index_of(&list, TRUCK_TRAILER_LOAD_TAG, piece.id) > body);
        assert!(list.tagged(TRUCK_LOAD_TAG).all(|c| c.tag.is_some_and(|t| t.id != piece.id)));
    }
    // Its shadow is with the others, under every figure; the truck, ahead of
    // it, is drawn after it.
    let warehouse = index_of(&list, logger::WAREHOUSE_TAG, 0);
    assert!(index_of(&list, TRUCK_TRAILER_SHADOW_TAG, 0) < warehouse);
    assert!(body > warehouse);
    assert!(index_of(&list, truck_trailer::HITCH_TAG, 0) < warehouse);
}

#[test]
fn carrying_a_piece_a_at_the_trailer_loads_the_truck_past_its_bed() {
    let mut world = world_at("carrying");
    world.bought.extend([Item::Truck, Item::TruckTrailer]);
    truck::arrive(&mut world);
    held(&mut world, Input::NONE, 1);
    let piece = world.carry.clone().expect("carrying");
    let six: Vec<Piece> = (0..6).map(|k| Piece { id: 1000 + k, ..piece.clone() }).collect();
    world.truck.as_mut().unwrap().load = six;
    // Below the trailer, facing up at it, out of the truck's reach.
    let rect = the_trailer(&world).rect();
    let x = the_trailer(&world).at().0;
    walk_feet(&mut world, (x, rect.bottom() as i32 + 4), &mut |_| {});
    world.player.facing = Facing::Up;
    assert!(truck_trailer::at_hand(&world));
    assert!(!truck::at_hand(&world));
    assert_eq!(bar(&world), "Z load truck 6/12");
    let events = common::no_calls(press(&mut world, A));
    assert_eq!(events, [Event::TruckLoaded { piece: piece.id, load: 7 }]);
    assert!(world.carry.is_none());
    index_of(&draw_list(&world), TRUCK_TRAILER_LOAD_TAG, piece.id);
    // Full at twelve.
    let more: Vec<Piece> = (0..5).map(|k| Piece { id: 2000 + k, ..piece.clone() }).collect();
    world.truck.as_mut().unwrap().load.extend(more);
    world.carry = Some(Piece { id: 3000, ..piece });
    assert_eq!(bar(&world), "truck full 12/12");
    assert_eq!(common::no_calls(press(&mut world, A)), [Event::TruckFull { piece: 3000 }]);
}

#[test]
fn held_a_at_the_trailer_takes_the_trucks_last_load_off() {
    let mut world = world_at("carrying");
    world.bought.extend([Item::Truck, Item::TruckTrailer]);
    truck::arrive(&mut world);
    held(&mut world, Input::NONE, 1);
    let piece = world.carry.take().expect("carrying");
    let eight: Vec<Piece> = (0..8).map(|k| Piece { id: 1000 + k, ..piece.clone() }).collect();
    world.truck.as_mut().unwrap().load = eight;
    let rect = the_trailer(&world).rect();
    let x = the_trailer(&world).at().0;
    walk_feet(&mut world, (x, rect.bottom() as i32 + 4), &mut |_| {});
    world.player.facing = Facing::Up;
    assert!(truck_trailer::at_hand(&world) && !truck::at_hand(&world));
    assert_eq!(bar(&world), "hold Z take off");
    // The last load, which rides on the trailer, comes off (D105).
    let lift = world.tuning.haul.lift_steps;
    let events = common::no_calls(held(&mut world, A, lift));
    assert_eq!(events, [Event::TookOut { piece: Some(1007), good: None, count: 1 }]);
    assert_eq!(world.carry.as_ref().map(|piece| piece.id), Some(1007));
    assert_eq!(world.truck.as_ref().unwrap().load.len(), 7);
    world.check_invariants().unwrap();
    // A tap there does nothing: the truck is got into at the truck.
    world.carry = None;
    held(&mut world, Input::NONE, 1);
    assert!(common::no_calls(press(&mut world, A)).is_empty());
    assert!(!truck::driving(&world));
}

#[test]
fn it_follows_the_trucks_path_round_corners_and_never_snags() {
    let mut world = world_at("truck_trailer");
    let ways = [
        UP,
        DOWN,
        LEFT,
        RIGHT,
        Input { up: true, left: true, ..Input::NONE },
        Input { up: true, right: true, ..Input::NONE },
        Input { down: true, left: true, ..Input::NONE },
        Input { down: true, right: true, ..Input::NONE },
    ];
    let mut rng = Rng::new(11);
    // It starts on the truck's line behind it, its first trail; after, it is
    // never more than a step's two pixels from where the truck's middle was:
    // its trail joins the truck's places a pixel at a time.
    let mut been: BTreeSet<(i32, i32)> = the_trailer(&world).trail.iter().copied().collect();
    let near = |been: &BTreeSet<(i32, i32)>, (x, y): (i32, i32)| {
        (-2..=2).any(|dx| (-2..=2).any(|dy| been.contains(&(x + dx, y + dy))))
    };
    let mut turns = 0;
    let mut last = the_truck(&world).facing;
    for _ in 0..160 {
        let input = ways[rng.index(ways.len())];
        for _ in 0..rng.range_i32(4, 50) {
            // Every step checks the invariants: its trail is open ground.
            held(&mut world, input, 1);
            been.insert(the_truck(&world).at);
            let trailer = the_trailer(&world);
            assert!(near(&been, trailer.at()), "the trailer at {:?}, where the truck never was", trailer.at());
            assert!(trailer.rope() <= 24);
        }
        turns += usize::from(the_truck(&world).facing != last);
        last = the_truck(&world).facing;
    }
    assert!(turns > 40, "it turned {turns} times");
    // Driven straight a while, it is the gap behind.
    for _ in 0..30 {
        held(&mut world, RIGHT, 1);
    }
    let rope = the_trailer(&world).rope();
    assert!(rope == 24 || the_trailer(&world).trail.len() <= 25, "a rope of {rope}");
}

#[test]
fn driven_into_the_drop_zone_a_unloads_the_bed_and_the_trailer_into_stock() {
    let mut world = world_at("trailer_loaded");
    world.bought.extend([Item::Capacity]);
    let load: Vec<u32> = the_truck(&world).load.iter().map(|piece| piece.id).collect();
    for _ in 0..60 {
        if warehouse::in_zone(&world) {
            break;
        }
        held(&mut world, LEFT, 1);
    }
    assert!(warehouse::in_zone(&world));
    held(&mut world, Input::NONE, 1);
    assert_eq!(bar(&world), "Z unload 12  X get out");
    let events = common::no_calls(press(&mut world, A));
    assert_eq!(events, [Event::Unloaded { pieces: 12, stock: 12 }]);
    let stocked: Vec<u32> = world.stock.iter().map(|piece| piece.id).collect();
    assert_eq!(stocked, load);
    assert!(the_truck(&world).empty());
}

#[test]
fn it_blocks_a_put_down_and_a_sapling_and_the_train_waits_for_it() {
    // A piece put down on it is refused, as on the truck.
    let world = world_at("truck_trailer");
    let cell = world.map.cell_at(the_trailer(&world).middle()).expect("on the map");
    assert_eq!(truck_trailer::in_the_way(&world, &[cell]), Some(cell));
    let piece = Piece { id: 9000, species: logger::Species::Pine, tree: 0, half_meters: 4, crown: false };
    // Laid down from the cell above it, it would lie across the trailer.
    let lying = piece.lying(Cell::new(cell.col, cell.row - 1), Facing::Down);
    assert!(lying.cells(&world.map).contains(&cell));
    let blocker = logger::haul::put_blocker(&world, &lying);
    assert!(matches!(blocker, Some(Blocker::Truck { .. })), "{blocker:?}");

    // A sapling a cell from it is refused, as beside the truck: the trailer a
    // cell beyond the cell ahead, the truck past it out of the way.
    let mut world = world_at("planting");
    let ahead = planting::ahead(&world.player, &world.map).expect("a cell ahead");
    assert_eq!(planting::refusal(&world, ahead), None);
    let target = {
        let c = world.map.cell_rect(ahead).center();
        (c.x as i32, c.y as i32 - 8)
    };
    world.bought.extend([Item::Truck, Item::TruckTrailer]);
    let placed = [Facing::Up, Facing::Left, Facing::Right].into_iter().any(|facing| {
        let at = behind(target, facing, -24);
        world.truck = Some(Truck { at, facing, ..Truck::standing_at(at) });
        world.truck_trailer = None;
        truck_trailer::step(&mut world);
        truck::fits(&world.map, the_truck(&world).rect())
            && the_trailer(&world).at() == target
            && !truck::near_cell(&world, ahead)
    });
    assert!(placed, "a place for the truck with its trailer above the cell ahead");
    world.check_invariants().unwrap();
    assert!(truck_trailer::near_cell(&world, ahead));
    assert_eq!(planting::refusal(&world, ahead), Some(Refusal::Truck));

    // The truck past the rails, the trailer on them: the train stops short.
    let mut world = world_at("on_track");
    let feet = world.player.feet();
    let at = (feet.x as i32 + 24, feet.y as i32 - 4);
    world.bought.extend([Item::Truck, Item::TruckTrailer]);
    world.truck = Some(Truck { at, ..Truck::standing_at(at) });
    truck_trailer::step(&mut world);
    let crossing = logger::scenarios::crossing(&world);
    world.player = logger::Player::on_cell(&world.map, Cell::new(crossing.col - 4, crossing.row));
    let track = logger::rail::track(&world.map);
    assert!(!the_truck(&world).rect().overlaps(track), "the truck is off the rails");
    assert!(the_trailer(&world).rect().overlaps(track), "the trailer is on them");
    assert!(logger::rail::on_track(&world).contains(&the_trailer(&world).rect()));
    let events = held(&mut world, Input::NONE, 60 * 12);
    assert!(events.iter().any(|event| matches!(event, Event::TrainHeld { .. })));
    assert!(world.rail.train.as_ref().expect("the train waits").held);
}

#[test]
fn in_town_it_stands_behind_the_truck_solid_and_comes_home_behind_it() {
    let mut tuning = priced("truck_parked");
    tuning.start = "truck_parked".to_string();
    let mut world = World::new(1, tuning);
    world.bought.push(Item::TruckTrailer);
    held(&mut world, Input::NONE, 1);
    // None at home; in town, the gap behind the truck along the street.
    assert!(world.truck_trailer.is_none());
    let errand = *logger::errand::errand(&world).expect("the truck in town");
    let ((x, y), facing) = truck_trailer::in_town(&world).expect("its place in town");
    assert_eq!(((x, y), facing), (behind(errand.at, errand.facing, 24), errand.facing));
    let rect = truck_trailer::town_rect(&world).expect("its box");
    assert!(logger::folk::fences(&world).contains(&rect), "the logger and the townsfolk go round it");
    index_of(&draw_list(&world), TRUCK_TRAILER_TAG, 0);
    // Home, it is hitched behind the truck at the west road's end.
    logger::errand::go_home(&mut world);
    world.town.place = logger::town::Place::Home;
    truck_trailer::step(&mut world);
    // On its line behind it, as far back as the road's end leaves room for.
    let (truck, trailer) = (the_truck(&world), the_trailer(&world).at());
    assert_eq!((truck.facing, trailer.1), (Facing::Right, truck.at.1));
    assert!((16..=24).contains(&(truck.at.0 - trailer.0)), "the trailer at {trailer:?}, the truck at {:?}", truck.at);
}

#[test]
fn a_save_keeps_its_loads_with_the_trucks_and_hitches_it_behind_the_truck_again() {
    let mut world = world_at("trailer_loaded");
    held(&mut world, RIGHT, 10);
    let load = the_truck(&world).load.clone();
    assert_eq!(load.len(), 12);
    let kept = logger::save::kept(&world);
    assert_eq!(kept.truck, load);
    let loaded = logger::save::load(1, priced("clearing"), &Save::of(&kept)).expect("the save loads");
    let truck = the_truck(&loaded);
    assert_eq!(truck.load, load);
    assert_eq!(the_trailer(&loaded).at(), behind(truck.at, truck.facing, 24));
    loaded.check_invariants().unwrap();
}
