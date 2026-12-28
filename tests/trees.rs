//! Standing trees: one at each pine spawn, on a solid trunk cell, each owning a
//! cell of the hidden tree grid that no other tree shares. A tree's look comes
//! from its cell and keeps its trunk inside that cell, and the woods mix every
//! shape of each species and a light tone (D51). A tree is drawn in front of
//! the logger when the logger is behind it, and behind them when they are in
//! front.

use crate::common;

use std::collections::BTreeSet;

use common::{draw_list, index_of, world_at};
use logger::PLAYER_TAG;
use logger::player::CAP_TAG;
use logger::scenarios::tree_near_start;
use engine::assets::Assets;
use logger::trees::{
    LIGHT_ONE_IN, LOOKS, Look, MAX_NUDGE, MAX_STRETCH, SHAPES, TREE_TAG, TRUNK_KIND, check, root,
    tree_cell,
};
use logger::{Species, World};

#[test]
fn each_pine_and_maple_spawn_is_a_standing_tree_on_a_solid_trunk_cell() {
    let world = world_at("clearing");
    // The spawns of every species, in reading order over the map's rows (D47).
    let mut spawns: Vec<_> = (logger::Species::ALL.into_iter())
        .flat_map(|species| world.map.spawns_of(species.spawn()).map(move |cell| (cell, species)))
        .collect();
    spawns.sort_by_key(|(cell, _)| (cell.row, cell.col));
    // But those under a giant oak's site, taken out for it (D87), and those
    // at the west road's end, cleared at a new game (D103).
    let road = logger::town::road_clear_cells(&world.map);
    let in_a_site = |cell: &engine::prelude::Cell| {
        road.contains(cell)
            || (logger::giants::SITES.iter())
                .any(|&(col, row)| (col..col + 4).contains(&cell.col) && (row..row + 4).contains(&cell.row))
    };
    spawns.retain(|(cell, _)| !in_a_site(cell));
    let map_trees: Vec<&logger::Tree> = world.trees.iter().filter(|tree| !tree.giant).collect();
    assert_eq!(map_trees.len(), spawns.len());
    assert!(spawns.len() > 500, "the woods are woods: {} trees", spawns.len());
    for (tree, &(spawn, species)) in map_trees.into_iter().zip(&spawns) {
        assert_eq!((tree.trunk, tree.species), (spawn, species));
        assert_eq!(world.map.kind(tree.trunk), Some(TRUNK_KIND));
        assert!(world.map.is_solid(tree.trunk), "trunk cell {} is solid", tree.trunk);
    }
    let ids: Vec<u32> = world.trees.iter().map(|tree| tree.id).collect();
    let mut sorted = ids.clone();
    sorted.sort();
    sorted.dedup();
    assert_eq!(ids, sorted, "ids are distinct and in order");
}

#[test]
fn no_two_trees_share_a_cell_of_the_tree_grid() {
    let world = world_at("clearing");
    let cells: BTreeSet<(u32, u32)> = world.trees.iter().map(|tree| tree.grid_cell()).collect();
    assert_eq!(cells.len(), world.trees.len());
    assert_eq!(check(&world.trees, &world.map), Ok(()));
}

#[test]
fn the_check_catches_two_trees_in_one_tree_cell() {
    let world = world_at("clearing");
    let mut trees = world.trees.clone();
    let mut map = world.map.clone();
    // A second tree on another map cell of the first tree's tree cell.
    let first = trees[0].clone();
    let (tc, tr) = first.grid_cell();
    let other = (0..2)
        .flat_map(|a| (0..2).map(move |b| engine::prelude::Cell::new(2 * tc + a, 2 * tr + b)))
        .find(|cell| *cell != first.trunk)
        .expect("a tree cell has four map cells");
    assert_eq!(tree_cell(other), (tc, tr));
    map.set(other, TRUNK_KIND);
    let mut second = first.clone();
    second.id = 99_999;
    second.trunk = other;
    trees.push(second);
    let problem = check(&trees, &map).expect_err("two trees in one tree cell");
    assert!(problem.contains("share the tree cell"), "{problem}");
}

#[test]
fn the_check_catches_a_trunk_cell_with_no_tree() {
    let world = world_at("clearing");
    let mut trees = world.trees.clone();
    trees.pop();
    let problem = check(&trees, &world.map).expect_err("a trunk cell with no tree");
    assert!(problem.contains("trunk cells"), "{problem}");
}

#[test]
fn a_look_keeps_the_trunk_inside_its_cell() {
    let world = world_at("clearing");
    for tree in &world.trees {
        let mut cell = world.map.cell_rect(tree.trunk);
        // A giant's trunk is its 2 by 2 cells (D87).
        cell.w *= tree.girth() as f32;
        cell.h *= tree.girth() as f32;
        let foot = root(&world.map, tree);
        // The trunk is 4 pixels wide, 2 left of the root to 1 right, and 5 tall.
        assert!(foot.x - 2.0 >= cell.x && foot.x + 2.0 <= cell.right(), "tree {}", tree.id);
        assert!(foot.y - 4.0 >= cell.y && foot.y + 1.0 <= cell.bottom(), "tree {}", tree.id);
        assert!(tree.look.frame < if tree.giant { logger::giants::LOOKS } else { LOOKS });
        assert!(tree.look.nudge.0.abs() <= MAX_NUDGE && tree.look.nudge.1.abs() <= MAX_NUDGE);
        assert!(tree.look.stretch.abs() <= MAX_STRETCH);
    }
}

#[test]
fn a_look_comes_from_the_cell_and_varies_between_neighbors() {
    let world = world_at("clearing");
    for tree in world.trees.iter().take(50) {
        assert_eq!(tree.look, Look::of(tree.trunk));
    }
    let looks: BTreeSet<(u32, bool, (i32, i32), i32)> = (world.trees.iter().take(40))
        .map(|tree| (tree.look.frame, tree.look.flip, tree.look.nudge, tree.look.stretch))
        .collect();
    assert!(looks.len() > 20, "40 trees have only {} looks", looks.len());
}

#[test]
fn the_woods_mix_every_shape_of_each_species_and_a_light_tone_in_about_one_tree_in_four() {
    // D51: four shapes a species, each again a shade lighter, so the woods look
    // grown rather than planted.
    let world = world_at("clearing");
    let assets = Assets::of::<World>().expect("the assets load");
    for species in Species::ALL {
        let sprite = assets.sprite(species.sprite()).expect("the species' sprite");
        assert_eq!(sprite.frame_count(), logger::trees::FRAMES as usize, "{}'s frames", species.name());
        let frames: Vec<u32> = (world.trees.iter())
            .filter(|tree| tree.species == species)
            .map(|tree| tree.look.frame)
            .collect();
        let seen: BTreeSet<u32> = frames.iter().copied().collect();
        assert_eq!(seen, (0..LOOKS).collect(), "{} shows every shape in both tones", species.name());
        let light = frames.iter().filter(|&&frame| frame >= SHAPES).count() as f32 / frames.len() as f32;
        let share = 1.0 / LIGHT_ONE_IN as f32;
        assert!(
            (share * 0.7..share * 1.3).contains(&light),
            "{:.0}% of {} trees are light",
            light * 100.0,
            species.name()
        );
    }
}

#[test]
fn neighbors_seldom_share_a_shape() {
    let world = world_at("clearing");
    let shape = |cell: (u32, u32)| {
        (world.trees.iter())
            .find(|tree| tree.grid_cell() == cell)
            .map(|tree| tree.look.frame % SHAPES)
    };
    let (mut pairs, mut same) = (0, 0);
    for tree in &world.trees {
        let (col, row) = tree.grid_cell();
        if let Some(right) = shape((col + 1, row)) {
            pairs += 1;
            same += usize::from(right == tree.look.frame % SHAPES);
        }
        if pairs >= 400 {
            break;
        }
    }
    assert!(pairs >= 100, "{pairs} pairs side by side");
    assert!(same * 3 < pairs, "{same} of {pairs} neighbors share a shape");
}

#[test]
fn a_tree_is_drawn_over_the_logger_behind_it_and_under_the_logger_in_front() {
    let world = world_at("by_tree");
    let tree = world.trees[tree_near_start(&world)].id;
    let list = draw_list(&world);
    assert!(
        index_of(&list, TREE_TAG, tree) < index_of(&list, PLAYER_TAG, 0),
        "in front of the tree, the logger is drawn after it"
    );

    let world = world_at("behind_tree");
    let list = draw_list(&world);
    assert!(
        index_of(&list, PLAYER_TAG, 0) < index_of(&list, TREE_TAG, tree),
        "behind the tree, the logger is drawn before it"
    );
}

#[test]
fn a_logger_hidden_behind_a_tree_shows_their_cap_over_it() {
    // Walked down against the trunk, the canopy covers the head.
    let world = common::after("behind_tree", "down:40");
    let list = draw_list(&world);
    assert_eq!(list.tagged(CAP_TAG).count(), 1, "behind a tree, the cap is drawn");
    let tree = world.trees[tree_near_start(&world)].id;
    assert!(
        index_of(&list, TREE_TAG, tree) < index_of(&list, CAP_TAG, 0),
        "over the tree that hides them"
    );

    for start in ["by_tree", "clearing"] {
        let list = draw_list(&world_at(start));
        assert_eq!(list.tagged(CAP_TAG).count(), 0, "at `{start}` nothing hides the logger");
    }
}

#[test]
fn a_head_only_partly_behind_a_tree_gets_no_cap() {
    // Against the trunk but five pixels to a side, the head shows on that side.
    let mut world = common::after("behind_tree", "down:40");
    world.player.body.x += 5;
    assert_eq!(draw_list(&world).tagged(CAP_TAG).count(), 0);
    world.player.body.x -= 10;
    assert_eq!(draw_list(&world).tagged(CAP_TAG).count(), 0);
}
