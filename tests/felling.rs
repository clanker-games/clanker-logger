//! Felling (D17, D18): chops of the axe fell a tree the way the logger faces,
//! onto the cells the ghost shows; a blocked way refuses the last chop; the
//! stump and the trunk lying down never block the logger, and a standing tree
//! does.

use crate::common;

use common::{UP, body_at, draw_list, world_at};
use engine::prelude::*;
use logger::felling::{Blocker, GHOST_TAG, preview, target};
use logger::scenarios::{stand_by, tree_to_fell};
use logger::trees::{GROUND_KIND, STUMP_TAG, TRUNK_KIND};
use logger::wood::{RAIL_KINDS, TRUNK_TAG};
use logger::{Event, Facing, Trunk, World};

const A: Input = Input {
    a: true,
    ..Input::NONE
};

/// Steps `world` holding `input`, every step checked, and returns the events.
fn hold(world: &mut World, input: Input, steps: u32) -> Vec<Event> {
    let mut events = Vec::new();
    for step in 0..steps {
        world.step(&input, &mut events);
        if let Err(problem) = world.check_invariants() {
            panic!("step {step} holding {input:?}: {problem}");
        }
    }
    events
}

fn chops(events: &[Event]) -> usize {
    events.iter().filter(|e| matches!(e, Event::Chopped { .. })).count()
}

/// The world at `clearing` with the logger standing by the nearest tree they
/// can fell `toward` with the way clear, and that tree's index.
fn ready(toward: Facing) -> (World, usize) {
    let mut world = world_at("clearing");
    let index = tree_to_fell(&world, toward, true).expect("a tree to fell");
    world.player = stand_by(&world, index, toward);
    assert_eq!(target(&world.player, &world.map, &world.trees), Some(index));
    (world, index)
}

/// Steps enough to swing `n` times, holding `a`.
fn swings(world: &World, n: u32) -> u32 {
    world.tuning.tools.axe.steps * n
}

#[test]
fn the_tunings_chops_fell_a_tree_the_way_the_logger_faces() {
    for toward in Facing::ALL {
        let (mut world, index) = ready(toward);
        let tree = world.trees[index].clone();
        let needed = world.tuning.felling.chops;
        let ghost = preview(&tree, toward, &world.map, &world.trunks, &world.player);
        assert_eq!(ghost.blocked, None);

        // One swing short of the last chop, the tree still stands.
        let steps = swings(&world, needed - 1);
        let mut events = hold(&mut world, A, steps);
        assert_eq!(chops(&events), needed as usize - 1, "{toward:?}");
        assert!(world.trees.iter().any(|t| t.id == tree.id), "{toward:?}: still standing");

        let steps = swings(&world, 1);
        events.extend(hold(&mut world, A, steps));
        assert_eq!(chops(&events), needed as usize, "{toward:?}");
        let felled: Vec<&Event> = (events.iter())
            .filter(|e| matches!(e, Event::TreeFelled { .. }))
            .collect();
        assert_eq!(felled.len(), 1, "{toward:?}: {events:?}");
        let Event::TreeFelled { tree: id, toward: fell, .. } = felled[0] else { unreachable!() };
        assert_eq!((*id, *fell), (tree.id, toward));

        assert!(world.trees.iter().all(|t| t.id != tree.id), "{toward:?}: gone");
        assert_eq!(world.map.kind(tree.trunk), Some(GROUND_KIND));
        assert_eq!(world.stumps.len(), 1);
        assert_eq!(world.stumps[0].cell, tree.trunk);
        let trunk: &Trunk = &world.trunks[0];
        assert_eq!((trunk.tree, trunk.toward, trunk.base), (tree.id, toward, tree.trunk));
        assert_eq!(trunk.half_meters, tree.length());
        assert_eq!(trunk.cells(&world.map), ghost.cells, "{toward:?}: where the ghost said");
        assert_eq!(trunk.rect(&world.map), ghost.rect);
    }
}

#[test]
fn a_trunk_lies_on_the_cells_from_its_stump_the_way_it_fell() {
    let (world, index) = ready(Facing::Right);
    let tree = &world.trees[index];
    let ghost = preview(tree, Facing::Right, &world.map, &world.trunks, &world.player);
    let first = tree.trunk.col + 1;
    let want: Vec<Cell> = (0..ghost.cells.len() as u32)
        .map(|n| Cell::new(first + n, tree.trunk.row))
        .collect();
    assert_eq!(ghost.cells, want);
    // 4 pixels a meter, so 2 a half meter (D19).
    assert_eq!(ghost.rect.w, (tree.length() * 2) as f32);
    assert_eq!(ghost.cells.len() as u32, (tree.length() * 2).div_ceil(8));
}

#[test]
fn pines_are_8_to_11_meters_and_4_to_6_cells() {
    let world = world_at("clearing");
    let pines = || world.trees.iter().filter(|tree| tree.species == logger::Species::Pine);
    let lengths: std::collections::BTreeSet<u32> = pines().map(|tree| tree.length()).collect();
    assert_eq!(lengths.first(), Some(&16));
    assert_eq!(lengths.last(), Some(&22));
    for tree in pines() {
        let cells = (tree.length() * 2).div_ceil(8);
        assert!((4..=6).contains(&cells), "tree {} covers {cells} cells", tree.id);
    }
}

#[test]
fn a_blocked_way_refuses_the_last_chop_but_not_the_ones_before() {
    let mut world = world_at("fell_blocked");
    let index = target(&world.player, &world.map, &world.trees).expect("a tree in reach");
    let id = world.trees[index].id;
    let ghost = logger::felling::ghost(&world).expect("a ghost");
    assert!(ghost.blocked.is_some());
    let needed = world.tuning.felling.chops;

    // Held long past the chops: all but the last land, and nothing falls.
    let steps = swings(&world, needed + 3);
    let events = hold(&mut world, A, steps);
    assert_eq!(chops(&events), needed as usize - 1);
    assert!(!events.iter().any(|e| matches!(e, Event::TreeFelled { .. })));
    assert_eq!(world.trees[index].id, id);
    assert_eq!(world.trees[index].chops, needed - 1);
    assert_eq!(world.player.chop, None, "no swing starts");

    // A fresh press is refused out loud, and still swings nothing.
    hold(&mut world, Input::NONE, 1);
    let events = hold(&mut world, A, 5);
    assert_eq!(events, [Event::FellRefused { tree: id, toward: Facing::Up }]);
    assert_eq!(world.player.chop, None);
    assert!(world.trunks.is_empty() && world.stumps.is_empty());
}

#[test]
fn each_blocker_turns_the_ghost_red() {
    let (world, index) = ready(Facing::Up);
    let tree = world.trees[index].clone();
    let clear = preview(&tree, Facing::Up, &world.map, &world.trunks, &world.player);
    let cell = clear.cells[1];

    // A standing tree, a building and water: solid cells.
    for kind in [TRUNK_KIND, "building", "water"] {
        let mut map = world.map.clone();
        map.set(cell, kind);
        let blocked = preview(&tree, Facing::Up, &map, &world.trunks, &world.player).blocked;
        assert_eq!(blocked, Some(Blocker::Solid { cell }), "{kind}");
    }
    // The rail line.
    for kind in RAIL_KINDS {
        let mut map = world.map.clone();
        map.set(cell, kind);
        let blocked = preview(&tree, Facing::Up, &map, &world.trunks, &world.player).blocked;
        assert_eq!(blocked, Some(Blocker::Rail { cell }), "{kind}");
    }
    // Another trunk, lying across the way.
    let across = Trunk {
        id: 77_777,
        species: tree.species,
        tree: 77_777,
        base: Cell::new(cell.col - 1, cell.row),
        toward: Facing::Right,
        offset: 0,
        half_meters: 16,
        crown: true,
        girth: 1,
    };
    let blocked = preview(&tree, Facing::Up, &world.map, &[across], &world.player).blocked;
    assert_eq!(blocked, Some(Blocker::Trunk { cell, trunk: 77_777 }));
    // The logger.
    let mut player = world.player.clone();
    let spot = world.map.cell_rect(cell);
    player.body.x = spot.x as i32 + 1;
    player.body.y = spot.y as i32 + 2;
    let blocked = preview(&tree, Facing::Up, &world.map, &world.trunks, &player).blocked;
    assert_eq!(blocked, Some(Blocker::Logger { cell }));
    // The map's edge.
    let mut edge = tree.clone();
    edge.trunk = Cell::new(tree.trunk.col, 1);
    let blocked = preview(&edge, Facing::Up, &world.map, &world.trunks, &world.player).blocked;
    assert_eq!(blocked, Some(Blocker::Edge));
}

#[test]
fn the_ghost_shows_while_a_tree_is_in_reach_and_only_then() {
    let world = world_at("ready_to_fell");
    assert!(draw_list(&world).tagged(GHOST_TAG).count() > 0);
    let world = world_at("clearing");
    assert_eq!(logger::felling::ghost(&world), None);
    assert_eq!(draw_list(&world).tagged(GHOST_TAG).count(), 0);
}

#[test]
fn a_tap_swings_once_and_the_logger_stands_still_through_it() {
    let mut world = world_at("ready_to_fell");
    let at = body_at(&world);
    let mut events = hold(&mut world, A, 1);
    // Walking during the swing goes nowhere.
    let rest = world.tuning.tools.axe.steps - 1;
    events.extend(hold(&mut world, UP, rest));
    assert_eq!(body_at(&world), at);
    assert_eq!(chops(&events), 1);
    events.extend(hold(&mut world, Input::NONE, 60));
    assert_eq!(chops(&events), 1, "a tap is one swing");
    assert_eq!(world.player.chop, None);
}

#[test]
fn the_logger_walks_over_the_stump_and_the_trunk_but_not_a_standing_tree() {
    // Standing, the tree stops them flush.
    let mut world = world_at("ready_to_fell");
    let at = body_at(&world);
    hold(&mut world, UP, 30);
    assert_eq!(body_at(&world), at, "a standing tree blocks");

    // Felled, they walk up over the stump and along the trunk.
    let mut world = world_at("tree_felled");
    let at = body_at(&world);
    let trunk = world.trunks[0].clone();
    let tip = trunk.rect(&world.map).y as i32;
    hold(&mut world, UP, 80);
    let now = body_at(&world);
    assert_eq!(now.0, at.0);
    assert!(now.1 < tip, "walked past the trunk's tip at y {tip}: at {now:?}");
    assert!(!world.map.is_solid(world.stumps[0].cell));
}

#[test]
fn the_stump_and_the_trunk_are_drawn_where_the_tree_was() {
    let world = world_at("tree_felled");
    let list = draw_list(&world);
    let stump = world.stumps[0].id;
    let trunk = world.trunks[0].id;
    assert_eq!(list.tagged(STUMP_TAG).count(), 1);
    assert!((list.tagged(TRUNK_TAG)).filter(|c| c.tag.is_some_and(|t| t.id == trunk)).count() > 3);
    assert!(list.tagged("tree").all(|c| c.tag.is_some_and(|t| t.id != stump)));
}
