//! The wider map (D40): 300x220 cells, the homestead its top-left corner as it
//! was drawn, the road east to the fork, the hill road's loop and its landings,
//! the road south and the old foot trail down to the river, the rail line the
//! whole height over a trestle, and a save made on the homestead's map loading
//! on it.

use crate::common;

use common::{held, tuning_at, walk_feet};
use engine::prelude::*;
use logger::save::{self, Kept, VERSION};
use logger::{Facing, World, rail};

/// The kinds a road is of: its dirt, the gravel from the yard over the
/// crossing (D44), and the rails and ballast where it crosses the line.
const ROAD: [&str; 4] = ["dirt", "gravel", "rail", "ballast"];

/// The world at `start` with no train in the hours a test walks.
fn quiet(start: &str) -> World {
    let mut tuning = tuning_at(start);
    tuning.rail.first = 100_000.0;
    World::new(1, tuning)
}

fn place(world: &World, name: &str) -> Vec<Cell> {
    world.map.spawns_of(name).collect()
}

fn on_road(world: &World, cell: Cell) -> bool {
    world.map.kind(cell).is_some_and(|kind| ROAD.contains(&kind))
}

/// The cells from the logger's to `to` over road cells only, the fewest there
/// are, the logger's own left out.
fn road_path(world: &World, to: Cell) -> Vec<Cell> {
    let map = &world.map;
    let from = map.cell_at(world.player.body.rect().center()).expect("on the map");
    let index = |cell: Cell| (cell.row * map.width() + cell.col) as usize;
    let mut came: Vec<Option<Cell>> = vec![None; (map.width() * map.height()) as usize];
    let mut queue = std::collections::VecDeque::from([from]);
    came[index(from)] = Some(from);
    while let Some(cell) = queue.pop_front() {
        if cell == to {
            break;
        }
        for (dx, dy) in [(1i64, 0i64), (-1, 0), (0, 1), (0, -1)] {
            let (col, row) = (i64::from(cell.col) + dx, i64::from(cell.row) + dy);
            if col < 0 || row < 0 || col >= i64::from(map.width()) || row >= i64::from(map.height()) {
                continue;
            }
            let next = Cell::new(col as u32, row as u32);
            if on_road(world, next) && !map.is_solid(next) && came[index(next)].is_none() {
                came[index(next)] = Some(cell);
                queue.push_back(next);
            }
        }
    }
    assert!(came[index(to)].is_some(), "no road from {from} to {to}");
    let mut cells = vec![to];
    while *cells.last().unwrap() != from {
        cells.push(came[index(*cells.last().unwrap())].unwrap());
    }
    cells.pop();
    cells.reverse();
    cells
}

/// Walks the logger along the road to `to`, cell by cell, checking that each
/// step moves them and that their feet are on the road. The steps it took.
fn walk_road(world: &mut World, to: Cell) -> u32 {
    let mut steps = 0;
    for cell in road_path(world, to) {
        let rect = world.map.cell_rect(cell);
        let mut last = world.player.feet();
        walk_feet(world, (rect.x as i32 + 4, rect.y as i32 + 6), &mut |world| {
            let feet = world.player.feet();
            assert_ne!(feet, last, "stopped on the road at {feet:?}");
            last = feet;
            for (cell, kind) in world.map.cells_in(world.player.body.rect()) {
                assert!(ROAD.contains(&kind), "off the road on {cell}, {kind}");
            }
            steps += 1;
        });
    }
    steps
}

#[test]
fn the_map_is_300_by_220_with_the_homestead_its_top_left_as_it_was() {
    let world = quiet("clearing");
    let map = &world.map;
    assert_eq!((map.width(), map.height()), (300, 220));
    assert_eq!(save::HOMESTEAD, (100, 70));
    // The homestead's cells, each as its kind's key, hash as they did on the
    // 100x70 map before it grew, but for the gravel road (D44) laid over its
    // road east and the west road to town (D46), round its pines, so every
    // pine keeps its cell and its id, and the pines at that road's west end
    // cleared at a new game (D103) (FNV-1a of its rows, each ended by a
    // newline).
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for row in &map.rows()[..70] {
        for byte in row[..100].bytes().chain(*b"\n") {
            hash = (hash ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3);
        }
    }
    assert_eq!(hash, 0x8c6c_e6e1_0e98_88c2, "the homestead's cells changed");
    let spawns: Vec<(&str, u32, u32)> = (map.spawns().iter())
        .filter(|spawn| spawn.cell.col < 100 && spawn.cell.row < 70 && spawn.name != "pine")
        .map(|spawn| (spawn.name.as_str(), spawn.cell.col, spawn.cell.row))
        .collect();
    assert_eq!(
        spawns,
        [
            ("warehouse", 22, 43),
            ("cow", 18, 45),
            ("truck", 31, 45),
            ("west", 0, 46),
            ("truck_road", 5, 46),
            ("start", 25, 46),
            ("west", 0, 47),
            ("from_town", 2, 47),
            ("cow_road", 6, 47),
            ("signal", 77, 47),
            ("signal", 80, 50),
        ]
    );
    let homestead = (world.trees.iter()).filter(|tree| tree.trunk.col < 100 && tree.trunk.row < 70).count();
    // The map file's 934, but the 7 at the west road's end (D103).
    assert_eq!(homestead, 927, "the homestead's pines");
    // Every zone's trees, of their own letters, are pines for now but the far
    // bank's, which are maple (D47), and the hills' giant oaks (D87).
    assert!(world.trees.len() > 7000, "{} trees", world.trees.len());
    let maple = |tree: &&logger::Tree| tree.species == logger::Species::Maple;
    assert!(world.trees.iter().filter(maple).all(|tree| tree.trunk.row > 115 && tree.trunk.col > 110));
    assert!(
        (world.trees.iter())
            .filter(|tree| tree.trunk.row < 110 && !tree.giant)
            .all(|tree| tree.species == logger::Species::Pine)
    );
    assert!(world.trees.iter().filter(|tree| tree.giant).all(|tree| tree.species == logger::Species::Oak));
}

#[test]
fn a_gravel_road_runs_from_the_yard_over_the_crossing_and_on_as_dirt() {
    let world = quiet("clearing");
    let map = &world.map;
    let kind = |col: u32, row: u32| map.kind(Cell::new(col, row));
    // Two cells wide, from the yard's edge to ten cells past the line, the
    // rails between (D44).
    for (row, from) in [(48, 35), (49, 34)] {
        for col in from..=91 {
            let want = if (78..=79).contains(&col) { "rail" } else { "gravel" };
            assert_eq!(kind(col, row), Some(want), "({col}, {row})");
        }
        // The yard behind it, and the dirt road on east.
        assert_eq!(kind(from - 1, row), Some("dirt"), "the yard at row {row}");
        assert_eq!(kind(92, row), Some("dirt"), "the road on east at row {row}");
    }
    // The crossing is still found where the road meets the rails.
    assert_eq!(logger::scenarios::crossing(&world), Cell::new(78, 48));
}

#[test]
fn the_places_lie_on_the_roads_and_the_bridge_and_the_ford_at_the_river() {
    let world = quiet("clearing");
    let (fork, landings) = (place(&world, "fork"), place(&world, "landing"));
    let (bridge, ford) = (place(&world, "bridge"), place(&world, "ford"));
    assert_eq!((fork.len(), landings.len(), bridge.len(), ford.len()), (1, 3, 1, 1));
    for &cell in fork.iter().chain(&landings).chain(&bridge).chain(&ford) {
        assert_eq!(world.map.kind(cell), Some("dirt"), "{cell}");
    }
    // East of the near woods, the hills beyond it, all north of the river.
    assert!(fork[0].col >= 170 && fork[0].row < 70);
    assert!(landings.iter().all(|cell| cell.col >= 190 && cell.row < 110));
    // The road south ends at the bridge's deck, the trail at the ford, ford
    // downstream (D47).
    for (cell, kind) in [(bridge[0], "bridge"), (ford[0], "ford")] {
        assert_eq!(world.map.kind(Cell::new(cell.col, cell.row + 1)), Some(kind), "{cell} is at the {kind}");
    }
    assert!(ford[0].col + 20 < bridge[0].col, "the ford is downstream of the bridge");
}

#[test]
fn the_logger_walks_the_road_to_the_fork_round_the_hill_road_and_back_never_stopped() {
    let mut world = quiet("clearing");
    let start = world.map.cell_at(world.player.body.rect().center()).unwrap();
    let fork = place(&world, "fork")[0];
    let landings = place(&world, "landing");
    let mut steps = walk_road(&mut world, fork);
    // From the north landing on round the loop: east, then south, then home.
    let mut order = landings.clone();
    order.sort_by_key(|cell| cell.row);
    let east = order.remove(1);
    for landing in [order[0], east, order[1]] {
        steps += walk_road(&mut world, landing);
    }
    steps += walk_road(&mut world, fork);
    steps += walk_road(&mut world, start);
    // About 150 cells there, as many back, and some 200 round the loop.
    assert!((3500..9000).contains(&steps), "{steps} steps");
    held(&mut world, Input::NONE, 1);
    assert_eq!(world.map.cell_at(world.player.body.rect().center()), Some(start));
}

#[test]
fn the_road_south_and_the_old_foot_trail_go_down_to_the_river() {
    let mut world = quiet("clearing");
    let (bridge, ford) = (place(&world, "bridge")[0], place(&world, "ford")[0]);
    let to_bridge = walk_road(&mut world, bridge);
    let to_ford = walk_road(&mut world, ford);
    let mut world = quiet("clearing");
    let straight_to_ford = walk_road(&mut world, ford);
    // The trail cuts through the near woods: the ford is nearer from the door
    // than the bridge, which is round by the fork.
    assert!(straight_to_ford < to_bridge, "ford {straight_to_ford} steps, bridge {to_bridge}");
    assert!(to_ford > 0);
    // Across, the ford wades and the broken bridge stops at its gap (D47).
    assert!(!world.map.is_solid(Cell::new(ford.col, ford.row + 1)));
    let gap = (1..10).map(|down| Cell::new(bridge.col, bridge.row + down));
    assert!(gap.into_iter().any(|cell| world.map.is_solid(cell)), "the bridge is broken");
}

#[test]
fn a_train_from_the_far_edge_runs_the_whole_line_and_stops_short_of_the_logger_at_the_crossing() {
    let mut tuning = tuning_at("on_track");
    tuning.rail.first = 2.0;
    let mut world = World::new(1, tuning);
    world.rail.next = Facing::Up;
    let area = world.map_rect();
    let mut entered = None;
    let mut held_at = None;
    for _ in 0..60 * 40 {
        let events = held(&mut world, Input::NONE, 1);
        if let Some(train) = &world.rail.train {
            if entered.is_none() {
                assert!(!world.rail.closed(), "it enters silently, the track open");
            }
            entered.get_or_insert(train.nose);
            if events.iter().any(|event| matches!(event, logger::Event::TrainHeld { .. })) {
                held_at = Some(train.nose);
                break;
            }
        }
    }
    // Its first step, 2 px, is on the step it is due.
    assert_eq!(entered, Some(area.bottom() as i32 - 2), "it came from past the map's bottom");
    let nose = held_at.expect("it stopped for the logger");
    assert_eq!(nose - world.player.body.rect().bottom() as i32, 12, "12 px short of them");
    assert!(world.rail.closed());
    let track = rail::track(&world.map);
    assert_eq!(track.h, area.h, "the line runs the map's whole height");
}

#[test]
fn a_save_made_on_the_homestead_s_map_loads_on_the_wider_one() {
    // Written by the game at version 1, on the 100x70 map: a map pine felled at
    // (31, 55) with its stump and trunk, a pine grown from a sapling at (33, 52),
    // saplings growing, orders, a piece in stock and a log on the sled.
    let text = include_str!("saves/v1_homestead.json");
    let save = read_save::<World>(text).expect("a save file of this game");
    assert_eq!(save.read::<Kept>().unwrap().version, 1);
    let world = World::load(1, tuning_at("clearing"), &save).expect("the old save loads");
    world.check_invariants().unwrap();
    assert_eq!((world.clock.day, world.money), (2, 345));
    let felled = Cell::new(31, 55);
    assert!(world.trees.iter().all(|tree| tree.trunk != felled), "the felled pine stays felled");
    let stump = world.stumps.iter().find(|stump| stump.cell == felled).expect("its stump");
    let trunk = &world.trunks[0];
    assert_eq!(trunk.tree, stump.id, "the trunk is still its tree's");
    // The ids are the wider map's: the felled pine's is the id the pine in its
    // cell has on a new game, and the rest come after every map pine.
    let fresh = quiet("clearing");
    let map_pines = fresh.trees.len() as u32;
    assert_eq!(fresh.trees.iter().find(|tree| tree.trunk == felled).map(|tree| tree.id), Some(stump.id));
    let grown = world.trees.iter().find(|tree| tree.trunk == Cell::new(33, 52)).expect("the grown pine");
    assert!(grown.id >= map_pines, "the grown pine's id {} is past the map's", grown.id);
    let mut ids: Vec<u32> = (world.trees.iter().map(|tree| tree.id))
        .chain(world.planted.iter().map(|young| young.id))
        .chain(world.trunks.iter().map(|trunk| trunk.id))
        .chain(world.stock.iter().map(|piece| piece.id))
        .chain(world.orders.iter().map(|order| order.id))
        .chain(world.cow.iter().filter_map(|cow| cow.load.as_ref()).map(|piece| piece.id))
        .collect();
    let all = ids.len();
    ids.sort_unstable();
    ids.dedup();
    assert_eq!(ids.len(), all, "no two share an id");
    assert!(world.ids.count() > *ids.last().unwrap());
    // Saved again, it is a save of this version, and loads to the same.
    let kept = save::kept(&world);
    assert_eq!(kept.version, VERSION);
    let again = World::load(1, tuning_at("clearing"), &Save::of(&kept)).unwrap();
    assert_eq!(save::kept(&again), kept);
}
