//! The small truck (D39): bought, it stands in the yard; `a` at it gets in and
//! `b` gets out; it drives as fast on grass as off it, on a diagonal on both
//! axes at once, turns only where it fits, and never gets stuck; carrying a piece, `a` at it loads the bed, and
//! driven into the drop zone, `a` unloads the bed into stock. Trees do not fall
//! on it, saplings are not planted round it, the closed track keeps it off and
//! the train waits for it, and a save keeps what is on its bed. At home a held
//! `a` at it takes its last load off into the arms (D105).

use crate::common;

use common::{A, B, DOWN, LEFT, RIGHT, UP, draw_list, held, index_of, press, walk_feet, walk_to};
use engine::prelude::*;
use logger::felling::{self, Blocker};
use logger::hud::{hints, line};
use logger::planting::{self, Refusal};
use logger::truck::{self, ACROSS, ALONG, TRUCK_LOAD_TAG, TRUCK_SHADOW_TAG, TRUCK_TAG, footprint};
use logger::{Event, Facing, Item, PLAYER_TAG, Piece, Truck, Tuning, World, shop, warehouse};

/// The tuning at `start` with the numbers these tests count in: the truck at
/// 120 px/s, a bed of 6, the shop's prices and a stock
/// of 12, and no train for a long while unless a test brings one.
fn tuning(start: &str) -> Tuning {
    let mut tuning = common::priced(start);
    tuning.truck.speed = 120.0;
    tuning.truck.capacity = 6;
    tuning
}

fn world_at(start: &str) -> World {
    let mut world = World::new(1, tuning(start));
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

/// Stands a truck, owned, with its middle at `at`, facing `facing`, and gets
/// the logger in it if `driven`.
fn place(world: &mut World, at: (i32, i32), facing: Facing, driven: bool) {
    if !world.bought.contains(&Item::Truck) {
        world.bought.push(Item::Truck);
    }
    world.truck = Some(Truck {
        at,
        facing,
        ..Truck::standing_at(at)
    });
    if driven {
        truck::board(world, &mut Vec::new());
    }
    world.check_invariants().unwrap();
}

/// Walks the logger to just below the truck in the yard, facing up at it.
fn below_the_truck(world: &mut World) {
    let spawn = world.map.spawns_of(truck::SPAWN).next().unwrap();
    walk_to(world, Cell::new(spawn.col, spawn.row + 1), &mut |_| {});
    let rect = the_truck(world).rect();
    let x = the_truck(world).at.0;
    walk_feet(world, (x, rect.bottom() as i32 + 4), &mut |_| {});
    world.player.facing = Facing::Up;
}

/// Stands a truck, owned and empty, on the first of `places` where it fits.
fn place_first(world: &mut World, places: &[((i32, i32), Facing)]) {
    let &(at, facing) = (places.iter())
        .find(|(at, facing)| truck::fits(&world.map, footprint(*at, *facing)))
        .expect("a place the truck fits");
    place(world, at, facing, false);
}

/// The middle of a cell.
fn middle(world: &World, cell: Cell) -> (i32, i32) {
    let center = world.map.cell_rect(cell).center();
    (center.x as i32, center.y as i32)
}

fn on_grass(world: &World, at: (i32, i32)) -> bool {
    let cell = world.map.cell_at(vec2(at.0 as f32, at.1 as f32));
    cell.and_then(|cell| world.map.kind(cell)) == Some("grass")
}

/// The first middle, in reading order, from which a truck facing right drives
/// `px` along open grass: every footprint on the way fits and every middle is
/// on grass.
fn open_grass(world: &World, px: i32) -> (i32, i32) {
    let area = logger::map_rect(&world.map);
    // Two cells in from the map's edges, so a ring of cells round it is all on
    // the map: off it nothing is solid.
    for y in (area.y as i32 + 24..area.bottom() as i32 - 24).step_by(4) {
        for x in (area.x as i32 + 16..area.right() as i32 - px - 16).step_by(4) {
            let clear = (0..=px).all(|k| {
                let at = (x + k, y);
                truck::fits(&world.map, footprint(at, Facing::Right)) && on_grass(world, at)
            });
            if clear {
                return (x, y);
            }
        }
    }
    panic!("no open grass {px} px long");
}

#[test]
fn bought_the_truck_waits_at_the_west_roads_end_and_stands_in_the_yard_on_a_load() {
    let mut world = world_at("at_warehouse");
    assert!(world.truck.is_none());
    world.money = 800;
    assert!(shop::buy(&mut world, Item::Truck, &mut Vec::new()));
    assert_eq!(world.money, 0);
    // Bought in town, it waits on the homestead's side of the road (D46).
    let cell = world.map.spawns_of(logger::town::TRUCK_ROAD).next().expect("the map has a truck_road");
    let truck = the_truck(&world);
    assert_eq!(truck.at, middle(&world, cell));
    assert_eq!(truck.facing, Facing::Right);
    assert!(!truck.driven && truck.load.is_empty());
    assert_eq!(truck.rect().w as i32, ACROSS.0);
    world.check_invariants().unwrap();
    // The start `truck_owned`, as a load does, stands it in the yard, clear of
    // the drop zone, so the menu still opens there.
    let owned = world_at("truck_owned");
    let cell = owned.map.spawns_of(truck::SPAWN).next().expect("the map has a truck");
    let yard = the_truck(&owned);
    assert_eq!((yard.at, yard.facing), (middle(&owned, cell), Facing::Right));
    assert!(!warehouse::drop_zone(&owned.map, owned.warehouse).overlaps(yard.rect()));
    let mut home = world_at("at_warehouse");
    home.bought.push(Item::Truck);
    truck::arrive(&mut home);
    assert_eq!(home.truck.as_ref(), Some(yard));
    assert!(logger::menu::can_open(&home));
}

#[test]
fn a_at_the_truck_gets_in_and_b_gets_out_beside_it_facing_it() {
    let mut world = world_at("truck_owned");
    below_the_truck(&mut world);
    assert_eq!(bar(&world), "Z drive");
    let events = common::no_calls(press(&mut world, A));
    assert_eq!(events, [Event::Boarded]);
    assert!(truck::driving(&world));
    assert_eq!(world.player.body.rect().center(), the_truck(&world).middle());
    assert_eq!(bar(&world), "X get out");
    // In it, the logger and their shadow are not drawn; the truck is.
    let list = draw_list(&world);
    assert!(list.tagged(PLAYER_TAG).next().is_none());
    index_of(&list, TRUCK_TAG, 0);
    let events = common::no_calls(press(&mut world, B));
    assert_eq!(events, [Event::GotOut]);
    assert!(!truck::driving(&world));
    // Out below it, facing up at it, where `a` gets in again.
    let rect = the_truck(&world).rect();
    assert_eq!(world.player.body.rect().y, rect.bottom());
    assert_eq!(world.player.facing, Facing::Up);
    assert_eq!(bar(&world), "Z drive");
}

/// A pine piece of `half_meters`, for the bed.
fn pine(id: u32, half_meters: u32) -> Piece {
    Piece { id, species: logger::Species::Pine, tree: 0, half_meters, crown: false }
}

#[test]
fn held_a_at_the_truck_takes_its_last_load_off_and_a_tap_still_gets_in() {
    let mut world = world_at("truck_owned");
    world.bought.push(Item::Workshop);
    below_the_truck(&mut world);
    let lift = world.tuning.haul.lift_steps;
    {
        let truck = world.truck.as_mut().expect("a truck");
        truck.load = vec![pine(900, 4), pine(901, 6), pine(902, 22)];
        truck.goods = vec![logger::Armful { good: logger::Good::Lamp, count: 1 }];
    }
    world.check_invariants().unwrap();
    assert_eq!(bar(&world), "Z drive  hold Z take off");
    // A tap gets in, once it is let go.
    let events = common::no_calls(press(&mut world, A));
    assert_eq!(events, [Event::Boarded]);
    common::no_calls(press(&mut world, B));
    // Held, the goods come off first, the last armful.
    let events = common::no_calls(held(&mut world, A, lift));
    assert_eq!(events, [Event::TookOut { piece: None, good: Some(logger::Good::Lamp), count: 1 }]);
    assert_eq!(World::sound(&events[0]), Some("lift"));
    assert_eq!(world.arms, Some(logger::Armful { good: logger::Good::Lamp, count: 1 }));
    assert!(!truck::driving(&world));
    world.check_invariants().unwrap();
    // With full hands, `a` loads them back on.
    common::no_calls(held(&mut world, Input::NONE, 1));
    let events = common::no_calls(press(&mut world, A));
    assert!(matches!(events[..], [Event::GoodsLoaded { .. }]), "{events:?}");
    the_truck(&world).goods.clone().pop().expect("back on the bed");
    world.truck.as_mut().unwrap().goods.clear();
    // Then the last piece light enough to lift: the 11 m piece is passed over.
    let events = common::no_calls(held(&mut world, A, lift));
    assert_eq!(events, [Event::TookOut { piece: Some(901), good: None, count: 1 }]);
    assert_eq!(world.carry.as_ref().map(|piece| piece.id), Some(901));
    world.carry = None;
    common::no_calls(held(&mut world, Input::NONE, 1));
    let events = common::no_calls(held(&mut world, A, lift));
    assert_eq!(events, [Event::TookOut { piece: Some(900), good: None, count: 1 }]);
    world.carry = None;
    common::no_calls(held(&mut world, Input::NONE, 1));
    // Only a piece too heavy to lift left: refused, and it stays.
    let events = common::no_calls(held(&mut world, A, lift));
    assert!(matches!(events[..], [Event::TakeRefused { why: warehouse::TakeRefusal::TooHeavy(_) }]), "{events:?}");
    assert_eq!(the_truck(&world).load.len(), 1);
    assert!(world.carry.is_none());
    // An empty bed: a press gets in at once, as it always did.
    world.truck.as_mut().unwrap().load.clear();
    common::no_calls(held(&mut world, Input::NONE, 1));
    assert_eq!(bar(&world), "Z drive");
    assert_eq!(common::no_calls(held(&mut world, A, 1)), [Event::Boarded]);
}

#[test]
fn leading_the_cow_the_logger_does_not_get_in() {
    let mut world = world_at("cow_owned");
    let cell = world.map.spawns_of(logger::cow::SPAWN).next().unwrap();
    walk_to(&mut world, cell, &mut |_| {});
    assert!(matches!(common::no_calls(press(&mut world, A))[..], [Event::LeadTaken { .. }]));
    let feet = world.player.feet();
    world.player.facing = Facing::Right;
    let at = (feet.x as i32 + 3 + ACROSS.0 / 2, feet.y as i32 - 2);
    place(&mut world, at, Facing::Right, false);
    assert!(truck::held_by_lead(&world));
    assert!(bar(&world).contains("let go of cow to drive"), "{}", bar(&world));
    press(&mut world, A);
    assert!(!truck::driving(&world));
}

#[test]
fn it_drives_two_pixels_a_step_on_the_road_and_on_grass_alike() {
    let mut world = world_at("truck_owned");
    // The road east from the yard, gravel to the crossing (D44).
    let road = Cell::new(40, 48);
    assert_eq!(world.map.kind(road), Some("gravel"));
    let at = middle(&world, road);
    place(&mut world, at, Facing::Right, true);
    let from = the_truck(&world).at;
    held(&mut world, RIGHT, 30);
    assert_eq!(the_truck(&world).at, (from.0 + 60, from.1));
    // On open grass, as fast: grass no longer slows it (D43).
    let grass = open_grass(&world, 64);
    place(&mut world, grass, Facing::Right, true);
    held(&mut world, RIGHT, 30);
    assert_eq!(the_truck(&world).at, (grass.0 + 60, grass.1));
    // Back the other way, on the same line, at the same pace.
    held(&mut world, LEFT, 30);
    assert_eq!(the_truck(&world).at, grass);
    assert_eq!(the_truck(&world).facing, Facing::Left);
}

#[test]
fn its_footprint_is_long_the_way_it_faces_and_turns_on_its_middle() {
    let mut world = world_at("truck_owned");
    let area = logger::map_rect(&world.map);
    let at = (area.y as i32 + 16..area.bottom() as i32 - 16)
        .flat_map(|y| (area.x as i32 + 16..area.right() as i32 - 16).map(move |x| (x, y)))
        .find(|&at| {
            Facing::ALL.iter().all(|&facing| truck::fits(&world.map, footprint(at, facing)))
                && on_grass(&world, at)
                && truck::fits(&world.map, footprint((at.0, at.1 - 1), Facing::Up))
        })
        .expect("open grass to turn on");
    place(&mut world, at, Facing::Right, true);
    assert_eq!((the_truck(&world).rect().w as i32, the_truck(&world).rect().h as i32), ACROSS);
    // A turn up keeps the middle and stands the box on end; on grass it moves
    // on the first step, as the walk's beat does.
    held(&mut world, UP, 1);
    let truck = the_truck(&world);
    assert_eq!(truck.facing, Facing::Up);
    assert_eq!((truck.rect().w as i32, truck.rect().h as i32), ALONG);
    assert_eq!(truck.at, (at.0, at.1 - 1));
}

#[test]
fn a_turn_where_the_turned_truck_does_not_fit_is_refused_and_it_backs_out() {
    let mut world = world_at("truck_owned");
    // A place on grass among the trees where the truck fits facing right but
    // not facing up, and backs a cell to the left.
    let area = logger::map_rect(&world.map);
    let spot = (area.y as i32 + 8..area.bottom() as i32 - 8)
        .flat_map(|y| (area.x as i32 + 24..area.right() as i32 - 24).map(move |x| (x, y)))
        .find(|&at| {
            let left = (at.0 - 8, at.1);
            truck::fits(&world.map, footprint(at, Facing::Right))
                && !truck::fits(&world.map, footprint(at, Facing::Up))
                && !truck::fits(&world.map, footprint(at, Facing::Down))
                && (0..=8).all(|k| {
                    truck::fits(&world.map, footprint((at.0 - k, at.1), Facing::Right)) && on_grass(&world, (at.0 - k, at.1))
                })
                && on_grass(&world, left)
        })
        .expect("a narrow place among the trees");
    place(&mut world, spot, Facing::Right, true);
    held(&mut world, UP, 8);
    assert_eq!(the_truck(&world).at, spot, "it neither turns nor moves");
    assert_eq!(the_truck(&world).facing, Facing::Right);
    // Up and left together: the turn is refused, and it goes left along its
    // line, and up as far as the trees let it, its box kept.
    let up_left = Input { up: true, left: true, ..Input::NONE };
    held(&mut world, up_left, 4);
    let truck = the_truck(&world);
    assert_eq!(truck.facing, Facing::Left);
    assert_eq!(truck.at.0, spot.0 - 8);
    assert!(truck.at.1 <= spot.1 && truck::fits(&world.map, truck.rect()), "{:?}", truck.at);
}

#[test]
fn on_a_diagonal_it_keeps_the_way_it_faces_and_moves_on_both_axes() {
    let mut world = world_at("truck_owned");
    // Open grass with room for the box both ways, 24 px down and right.
    let area = logger::map_rect(&world.map);
    let open = |world: &World, at: (i32, i32)| {
        (0..=24).all(|k| {
            let there = (at.0 + k, at.1 + k);
            Facing::ALL.iter().all(|&facing| truck::fits(&world.map, footprint(there, facing))) && on_grass(world, there)
        })
    };
    let at = (area.y as i32 + 16..area.bottom() as i32 - 40)
        .flat_map(|y| (area.x as i32 + 16..area.right() as i32 - 40).map(move |x| (x, y)))
        .find(|&at| open(&world, at))
        .expect("open grass to drive aslant");
    let down_right = Input { down: true, right: true, ..Input::NONE };
    for facing in [Facing::Right, Facing::Down] {
        place(&mut world, at, facing, true);
        held(&mut world, down_right, 12);
        let truck = the_truck(&world);
        assert_eq!(truck.facing, facing, "a diagonal that holds the way it faces keeps it");
        assert_eq!(truck.at, (at.0 + 24, at.1 + 24), "two pixels a step on each axis, facing {facing:?}");
        // Back up the same diagonal to where it began.
        held(&mut world, Input { up: true, left: true, ..Input::NONE }, 12);
        assert_eq!(the_truck(&world).at, at);
    }
}

#[test]
fn a_diagonal_into_a_wall_slides_along_it() {
    let mut world = world_at("truck_owned");
    // A place facing right with something solid right below the box all the
    // way along 40 px to the right, and the box free along them.
    let area = logger::map_rect(&world.map);
    let fits = |world: &World, at: (i32, i32)| truck::fits(&world.map, footprint(at, Facing::Right));
    let at = (area.y as i32 + 16..area.bottom() as i32 - 16)
        .flat_map(|y| (area.x as i32 + 16..area.right() as i32 - 64).map(move |x| (x, y)))
        .find(|&at| (0..=40).all(|k| fits(&world, (at.0 + k, at.1)) && !fits(&world, (at.0 + k, at.1 + 1))))
        .expect("a wall to slide along");
    place(&mut world, at, Facing::Right, true);
    held(&mut world, Input { down: true, right: true, ..Input::NONE }, 20);
    let truck = the_truck(&world);
    assert_eq!(truck.facing, Facing::Right);
    assert_eq!(truck.at, (at.0 + 40, at.1), "along the wall, at the pace of a straight drive");
}

/// The eight ways the arrows press.
const WAYS: [Input; 8] = [
    UP,
    DOWN,
    LEFT,
    RIGHT,
    Input { up: true, left: true, ..Input::NONE },
    Input { up: true, right: true, ..Input::NONE },
    Input { down: true, left: true, ..Input::NONE },
    Input { down: true, right: true, ..Input::NONE },
];

/// Some arrow or diagonal moves the truck within a few steps. A diagonal can
/// slide it sideways into a pocket as long as its box, where only a diagonal
/// moves it out again (D43).
fn can_move(world: &World) -> bool {
    WAYS.iter().any(|&input| {
        let mut probe = world.clone();
        let from = the_truck(&probe).at;
        held(&mut probe, input, 4);
        the_truck(&probe).at != from
    })
}

#[test]
fn driven_every_way_through_the_woods_it_never_gets_stuck() {
    let mut world = world_at("truck_owned");
    // From the yard, a long drive of every arrow and diagonal, each held a
    // while, over the yard and the grass, into the trees and out, as the dice
    // of a fixed seed fall.
    truck::board(&mut world, &mut Vec::new());
    // The west road's end walled off, open since D103: the drive stays home
    // and never sets off for town.
    for cell in world.map.spawns_of(logger::town::WEST).collect::<Vec<_>>() {
        world.map.set(cell, "building");
    }
    let mut rng = Rng::new(7);
    let ways = WAYS;
    let mut checked = 0;
    let mut cells = std::collections::BTreeSet::new();
    for _ in 0..240 {
        let input = ways[rng.index(ways.len())];
        let steps = rng.range_i32(4, 60) as u32;
        held(&mut world, input, steps);
        let at = the_truck(&world).at;
        cells.insert((at.0 / 8, at.1 / 8));
        assert!(can_move(&world), "stuck at {at:?} facing {:?}", the_truck(&world).facing);
        checked += 1;
    }
    assert_eq!(checked, 240);
    let grass = cells.iter().filter(|&&(col, row)| world.map.kind(Cell::new(col as u32, row as u32)) == Some("grass")).count();
    assert!(cells.len() > 40 && grass > 20, "it went somewhere: {} cells, {grass} of grass", cells.len());
}

#[test]
fn a_tree_does_not_fall_on_the_truck() {
    let mut world = world_at("ready_to_fell");
    let ghost = felling::ghost(&world).expect("a tree in reach");
    assert_eq!(ghost.blocked, None);
    // The truck stands across the fall, on one of its cells.
    let places: Vec<((i32, i32), Facing)> = (ghost.cells.iter().rev())
        .flat_map(|&cell| Facing::ALL.map(|facing| (middle(&world, cell), facing)))
        .filter(|&(at, facing)| !footprint(at, facing).overlaps(world.player.body.rect()))
        .collect();
    place_first(&mut world, &places);
    let ghost = felling::ghost(&world).expect("a tree in reach");
    assert!(matches!(ghost.blocked, Some(Blocker::Truck { .. })), "{:?}", ghost.blocked);
}

#[test]
fn no_sapling_goes_under_the_truck_or_beside_it() {
    let mut world = world_at("planting");
    let ahead = planting::ahead(&world.player, &world.map).expect("a cell ahead");
    assert_eq!(planting::refusal(&world, ahead), None);
    // The truck half a cell beyond the cell ahead, out of the logger's reach.
    let cell = world.map.cell_rect(ahead);
    let x = cell.center().x as i32;
    let top = cell.y as i32 - 4;
    place_first(
        &mut world,
        &[
            ((x, top - ALONG.1 / 2), Facing::Up),
            ((x, top - ACROSS.1 / 2), Facing::Right),
            ((x - 8, top - ACROSS.1 / 2), Facing::Right),
            ((x + 8, top - ACROSS.1 / 2), Facing::Right),
        ],
    );
    assert!(!truck::at_hand(&world));
    assert_eq!(planting::refusal(&world, ahead), Some(Refusal::Truck));
    assert_eq!(bar(&world), "truck in the way");
}

#[test]
fn carrying_a_piece_a_at_the_truck_loads_it_until_the_bed_is_full() {
    let mut world = world_at("carrying");
    world.bought.push(Item::Truck);
    truck::arrive(&mut world);
    below_the_truck(&mut world);
    let piece = world.carry.clone().expect("carrying");
    // Put down, it would lie on the truck: only loading is offered.
    let spot = logger::haul::put_spot(&world).expect("a spot");
    assert!(matches!(logger::haul::put_blocker(&world, &spot), Some(Blocker::Truck { .. })));
    assert_eq!(bar(&world), "Z load truck 0/6");
    let events = common::no_calls(press(&mut world, A));
    assert_eq!(events, [Event::TruckLoaded { piece: piece.id, load: 1 }]);
    assert!(world.carry.is_none());
    assert_eq!(the_truck(&world).load, std::slice::from_ref(&piece));
    // Drawn on the bed.
    index_of(&draw_list(&world), TRUCK_LOAD_TAG, piece.id);
    // A full bed refuses the next.
    let more: Vec<Piece> = (0..5).map(|k| Piece { id: 1000 + k, ..piece.clone() }).collect();
    world.truck.as_mut().unwrap().load.extend(more);
    world.carry = Some(Piece { id: 2000, ..piece.clone() });
    assert_eq!(bar(&world), "truck full 6/6");
    let events = common::no_calls(press(&mut world, A));
    assert_eq!(events, [Event::TruckFull { piece: 2000 }]);
    assert_eq!(logger::sound::of(&events[0]), Some("refused"));
    assert!(world.carry.is_some());
}

#[test]
fn driven_into_the_drop_zone_a_unloads_the_bed_into_stock() {
    let mut world = world_at("truck_loaded");
    let load: Vec<u32> = the_truck(&world).load.iter().map(|piece| piece.id).collect();
    assert_eq!(load.len(), 4);
    assert_eq!(bar(&world), "X get out  load 4/6");
    // Back west along the yard until the logger in it is in the zone.
    let zone = warehouse::drop_zone(&world.map, world.warehouse);
    for _ in 0..60 {
        if warehouse::in_zone(&world) {
            break;
        }
        held(&mut world, LEFT, 1);
    }
    assert!(warehouse::in_zone(&world), "the truck at {:?}, the zone {zone:?}", the_truck(&world).at);
    held(&mut world, Input::NONE, 1);
    assert_eq!(bar(&world), "Z unload 4  X get out");
    // The stock has room for two of them: those go, the rest stay on.
    let filler = world.truck.as_ref().unwrap().load[0].clone();
    world.stock = (0..10).map(|k| Piece { id: 3000 + k, ..filler.clone() }).collect();
    assert_eq!(bar(&world), "Z unload 2  X get out");
    let events = common::no_calls(press(&mut world, A));
    assert_eq!(events, [Event::Unloaded { pieces: 2, stock: 12 }]);
    assert_eq!(logger::sound::of(&events[0]), Some("stack"));
    let stocked: Vec<u32> = world.stock[10..].iter().map(|piece| piece.id).collect();
    assert_eq!(stocked, load[..2]);
    assert_eq!(the_truck(&world).load.len(), 2);
    // Full, the stock refuses.
    assert_eq!(bar(&world), "stock full 12/12  X get out");
    let events = common::no_calls(press(&mut world, A));
    assert_eq!(events, [Event::StockFull { piece: load[2] }]);
    // Room again, the rest go.
    world.stock.truncate(8);
    let events = common::no_calls(press(&mut world, A));
    assert_eq!(events, [Event::Unloaded { pieces: 2, stock: 10 }]);
    assert!(the_truck(&world).load.is_empty());
    // With nothing left on it, `a` loads it from the seat (D119).
    assert_eq!(bar(&world), "Z load truck  X get out");
}

#[test]
fn with_no_room_beside_it_the_logger_stays_in() {
    let mut world = world_at("truck_owned");
    // A spot on grass where the footprint lies on whole cells, so every cell
    // round it can be made water: a cell the truck half covers cannot.
    let area = logger::map_rect(&world.map);
    let grass = (area.y as i32 + 28..area.bottom() as i32 - 24)
        .step_by(8)
        .flat_map(|y| (area.x as i32 + 28..area.right() as i32 - 28).step_by(8).map(move |x| (x, y)))
        .find(|&at| truck::fits(&world.map, footprint(at, Facing::Right)) && on_grass(&world, at))
        .expect("open grass on whole cells");
    place(&mut world, grass, Facing::Right, true);
    // Water all round the truck's footprint, a cell out.
    let rect = the_truck(&world).rect();
    let round = Rect::new(rect.x - 8.0, rect.y - 8.0, rect.w + 16.0, rect.h + 16.0);
    let cells: Vec<Cell> = world.map.cells_in(round).into_iter().map(|(cell, _)| cell).collect();
    for cell in cells {
        if !world.map.cell_rect(cell).overlaps(rect) && !world.map.is_solid(cell) {
            world.map.set(cell, "water");
        }
    }
    assert_eq!(truck::exit_spot(&world), None);
    assert_eq!(bar(&world), "no room to get out");
    let events = common::no_calls(press(&mut world, B));
    assert_eq!(events, [Event::GetOutRefused]);
    assert_eq!(logger::sound::of(&events[0]), Some("refused"));
    assert!(truck::driving(&world));
}

#[test]
fn the_closed_track_keeps_the_truck_off_and_the_train_waits_for_it_on_the_rails() {
    // Four cells west of the rails on the road, a train due in a second.
    let mut world = world_at("train_due");
    let feet = world.player.feet();
    place(&mut world, (feet.x as i32, feet.y as i32 - 4), Facing::Right, true);
    held(&mut world, Input::NONE, 61);
    assert!(world.rail.closed());
    held(&mut world, RIGHT, 40);
    let track = logger::rail::track(&world.map);
    assert!(!the_truck(&world).rect().overlaps(track), "the truck is on the closed track");
    assert!(world.rail.held_back);
    assert!(bar(&world).ends_with("train passing"), "{}", bar(&world));

    // Parked on the rails at the crossing, the train stops short and waits.
    let mut world = world_at("on_track");
    let feet = world.player.feet();
    place(&mut world, (feet.x as i32, feet.y as i32 - 4), Facing::Up, false);
    let crossing = logger::scenarios::crossing(&world);
    world.player = logger::Player::on_cell(&world.map, Cell::new(crossing.col - 4, crossing.row));
    let events = held(&mut world, Input::NONE, 60 * 12);
    assert!(events.iter().any(|event| matches!(event, Event::TrainHeld { .. })));
    let train = world.rail.train.as_ref().expect("the train waits");
    assert!(train.held);
}

#[test]
fn a_save_keeps_the_pieces_on_the_bed_and_the_truck_wakes_in_the_yard() {
    let mut world = world_at("truck_loaded");
    held(&mut world, RIGHT, 10);
    let load = the_truck(&world).load.clone();
    let kept = logger::save::kept(&world);
    assert_eq!(kept.truck, load);
    let loaded = logger::save::load(1, tuning("clearing"), &Save::of(&kept)).expect("the save loads");
    let truck = the_truck(&loaded);
    assert_eq!(truck.load, load);
    assert!(!truck.driven);
    let spawn = loaded.map.spawns_of(truck::SPAWN).next().unwrap();
    assert_eq!(truck.at, middle(&loaded, spawn));
    loaded.check_invariants().unwrap();
}

#[test]
fn the_truck_is_drawn_among_the_figures_with_its_shadow_under_them() {
    let world = world_at("truck_loaded");
    let list = draw_list(&world);
    let shadow = index_of(&list, TRUCK_SHADOW_TAG, 0);
    let body = index_of(&list, TRUCK_TAG, 0);
    let warehouse = index_of(&list, logger::WAREHOUSE_TAG, 0);
    assert!(shadow < warehouse, "the shadow is with the others, under every figure");
    assert!(body > warehouse, "the truck, lower on the screen, is drawn over the warehouse");
    for piece in &the_truck(&world).load {
        assert!(index_of(&list, TRUCK_LOAD_TAG, piece.id) > body);
    }
}

#[test]
fn short_logs_lie_end_to_end_on_the_bed_and_not_one_to_a_row() {
    let piece = |half_meters: u32| Piece { id: half_meters, tree: 0, species: logger::Species::Pine, half_meters, crown: false };
    let long = truck::TRUCK_BED.side.2;
    // Four of 1 m and two of 2 m: two rows, each as long as the bed.
    let load = [piece(2), piece(2), piece(4), piece(2), piece(2), piece(4)];
    let rows = truck::packed(&load, long);
    assert_eq!(rows, [(0, 0.0), (0, 4.0), (0, 8.0), (1, 0.0), (1, 4.0), (1, 8.0)]);
    // A 3 m log leaves no room for another; a 1 m one goes beside it.
    let rows = truck::packed(&[piece(6), piece(6), piece(2)], long);
    assert_eq!(rows, [(0, 0.0), (1, 0.0), (0, 12.0)]);
    // A log longer than the bed lies on it alone.
    assert_eq!(truck::packed(&[piece(22), piece(2)], long), [(0, 0.0), (1, 0.0)]);
}
