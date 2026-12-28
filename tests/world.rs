//! The game as a whole: its assets folder is its asset list, every start builds
//! and keeps the invariants, a run is the same every time and restores halfway,
//! the camera follows the logger and stays on the map, and the frame draws the
//! map, the warehouse, the logger once and the trees near the view.

use crate::common;

use std::path::Path;

use common::{after, draw_list, run, world_at};
use engine::assets::check_folder;
use engine::prelude::*;
use logger::animals::{ANIMAL_SHADOW_TAG, FLYING_TAG};
use logger::camera::{VIEW_H, VIEW_W, view};
use logger::scenarios::STARTS;
use logger::trees::{
    STUMP_SHADOW_TAG, STUMP_TAG, TREE_SHADOW_TAG, TREE_TAG, may_show, root, shadow_may_show,
    stump_root,
};
use logger::player::SHADOW_TAG;
use logger::{PLAYER_TAG, WAREHOUSE_SHADOW, WAREHOUSE_SHADOW_TAG, WAREHOUSE_TAG, World};

#[test]
fn the_assets_folder_is_the_asset_list_and_it_loads() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("assets");
    if let Err(problems) = check_folder(&folder, World::ASSETS) {
        panic!("assets:\n{problems}");
    }
}

#[test]
fn every_start_builds_and_keeps_the_invariants() {
    for start in STARTS {
        let world = world_at(start);
        if let Err(problem) = world.check_invariants() {
            panic!("start `{start}`: {problem}");
        }
    }
}

#[test]
#[should_panic(expected = "the starts are clearing, by_tree, behind_tree")]
fn an_unknown_start_names_the_starts() {
    world_at("nowhere");
}

#[test]
fn the_game_starts_in_front_of_the_warehouse_door() {
    let world = world_at("clearing");
    let start = world.map.spawns_of("start").next().expect("a start");
    let cell = world.map.cell_rect(start);
    assert_eq!(world.player.feet(), vec2(cell.center().x, cell.bottom()));
    let base = world.warehouse_base();
    assert!(
        world.player.feet().y > base.y && (world.player.feet().y - base.y) < 32.0,
        "the logger's feet at {:?} are a little south of the warehouse's base at {base:?}",
        world.player.feet()
    );
}

#[test]
fn a_run_is_the_same_every_time_and_restores_halfway() {
    let run = run("clearing", "down:20 right:120 up+right:40 left:30 wait:10");
    if let Err(divergence) = check_determinism(&run) {
        panic!("{divergence:?}");
    }
    if let Err(failure) = check_restore(&run) {
        panic!("{failure:?}");
    }
}

#[test]
fn the_camera_centers_the_logger_away_from_the_edges() {
    let world = after("clearing", "down:20 right:200");
    let feet = world.player.feet();
    assert_eq!(world.camera, feet - vec2(VIEW_W / 2.0, VIEW_H / 2.0));
}

#[test]
fn the_camera_stops_at_the_map_s_edge() {
    // The yard is 15 cells from the map's west edge: walking west, the view
    // stops at it and the logger walks on left of its middle.
    let world = after("clearing", "left:200");
    let area = world.map_rect();
    assert_eq!(world.camera.x, area.x, "the view's left edge is the map's");
    assert!(world.player.feet().x < world.camera.x + VIEW_W / 2.0, "the logger is left of the middle");
    // At the far corner of the wider map (D40), the view's right and bottom
    // edges are the map's.
    let corner = vec2(area.right() - 4.0, area.bottom() - 4.0);
    let camera = logger::camera::follow(corner, &world.map);
    assert_eq!(camera, vec2(area.right() - VIEW_W, area.bottom() - VIEW_H));
    logger::camera::check(camera, &world.map, Vec2::ZERO).unwrap();
}

#[test]
fn the_frame_draws_the_map_the_warehouse_and_the_logger_once() {
    let world = world_at("clearing");
    let list = draw_list(&world);
    assert_eq!(list.tagged("map").count(), 1);
    assert_eq!(list.tagged(WAREHOUSE_TAG).count(), 1);
    assert_eq!(list.tagged(PLAYER_TAG).count(), 1);
}

/// Whether what `kind` tags lies flat on the ground under every shadow: winter's
/// tufts (D103), and what grows in the grass and along the banks (D112).
fn lies_flat(kind: &str) -> bool {
    use logger::nature::{BANK_TAG, DECK_TAG, FROST_TAG, LITTER_TAG, MIST_TAG, RUT_TAG, SCRAP_TAG, SPRIG_TAG};
    [logger::seasons::TUFT_TAG, BANK_TAG, DECK_TAG, FROST_TAG, LITTER_TAG, MIST_TAG, RUT_TAG, SCRAP_TAG, SPRIG_TAG].contains(&kind)
}

#[test]
fn the_logger_s_shadow_darkens_the_ground_under_their_feet_before_any_figure() {
    let world = world_at("clearing");
    let list = draw_list(&world);
    let shadow = common::index_of(&list, SHADOW_TAG, 0);
    let command = &list.commands()[shadow];
    assert_eq!(command.blend, Blend::Darker, "a shadow keeps to the palette");
    match command.op {
        Op::Sprite { pos, .. } => assert_eq!(pos, world.player.feet()),
        _ => panic!("the shadow is a sprite"),
    }
    // Winter's tufts (D103) lie flat on the ground, under the shadows.
    let first_figure = (list.commands().iter())
        .position(|c| {
            let flat = c.tag.is_some_and(|tag| lies_flat(tag.kind));
            matches!(c.op, Op::Sprite { .. }) && c.blend != Blend::Darker && !flat
        })
        .expect("figures");
    assert!(shadow < first_figure, "the shadow is drawn on the ground, under every figure");

    // On the yard's dirt, the ground round the feet takes the next darker shade
    // of the dirt's ramp: dirt_light to dirt, dirt to dirt_dark; and the snow
    // lying on it in winter to stone_light.
    let (dirt_dark, dirt, dirt_light) =
        (Color::hex(0x5e4a3c), Color::hex(0x7d6449), Color::hex(0xa08257));
    let (snow_shade, stone_light) = (Color::hex(0xc4cfdc), Color::hex(0x9a9ba3));
    let mut moved = world.clone();
    moved.player.body.y -= 16;
    let (with, without) = (render(&world, Overlay::Off), render(&moved, Overlay::Off));
    let feet = world.player.feet() - world.camera;
    let darkened = (-4..4).flat_map(|dx| (-2..1).map(move |dy| (dx, dy))).any(|(dx, dy)| {
        let (x, y) = ((feet.x as i32 + dx) as u32, (feet.y as i32 + dy) as u32);
        let (w, wo) = (with.pixel(x, y), without.pixel(x, y));
        (wo == dirt && w == dirt_dark) || (wo == dirt_light && w == dirt) || (wo == snow_shade && w == stone_light)
    });
    assert!(darkened, "the dirt under the logger's feet is a shade darker");
}

#[test]
fn the_frame_draws_the_trees_near_the_view_and_no_others() {
    let world = world_at("clearing");
    let list = draw_list(&world);
    let drawn: Vec<u32> = list.tagged(TREE_TAG).filter_map(|c| c.tag).map(|tag| tag.id).collect();
    let near: Vec<u32> = (world.trees.iter())
        .filter(|tree| may_show(root(&world.map, tree), view(world.camera)))
        .map(|tree| tree.id)
        .collect();
    assert!(!drawn.is_empty(), "some trees show from the start");
    assert!(drawn.len() < world.trees.len() / 4, "{} of {} trees drawn", drawn.len(), world.trees.len());
    let mut sorted = drawn.clone();
    sorted.sort();
    assert_eq!(sorted, near);
}

#[test]
fn the_world_s_sprites_are_drawn_from_the_top_of_the_screen_down() {
    let world = after("clearing", "down:20 right:200");
    let list = draw_list(&world);
    // A bird in flight is drawn over every figure, where it flies, and
    // winter's tufts (D103) lie flat on the ground under them all.
    let feet: Vec<f32> = (list.commands().iter())
        .filter(|command| !command.debug && command.blend != Blend::Darker)
        .filter(|command| command.tag.is_none_or(|tag| tag.kind != FLYING_TAG && !lies_flat(tag.kind)))
        .filter_map(|command| match &command.op {
            Op::Sprite { pos, .. } => Some(pos.y),
            _ => None,
        })
        .collect();
    assert!(
        feet.windows(2).all(|pair| pair[0].floor() <= pair[1].floor()),
        "the sprites' feet go down the screen: {feet:?}"
    );
}

#[test]
fn trees_stumps_and_the_warehouse_cast_shadows_down_and_right_in_one_run_under_every_figure() {
    let mut world = world_at("tree_felled");
    // Shake every tree mid-chop: the shadows stay where the light puts them.
    for tree in &mut world.trees {
        tree.shake = 2;
    }
    let list = draw_list(&world);
    let commands = list.commands();
    let shadow_tags =
        [SHADOW_TAG, TREE_SHADOW_TAG, STUMP_SHADOW_TAG, WAREHOUSE_SHADOW_TAG, ANIMAL_SHADOW_TAG, "trunk"];
    let in_run: Vec<usize> = (0..commands.len())
        .filter(|&i| commands[i].blend == Blend::Darker)
        .collect();
    assert!(!in_run.is_empty());
    let (first, last) = (in_run[0], *in_run.last().unwrap());
    assert_eq!(in_run.len(), last - first + 1, "the shadows are one run, so overlaps darken once");
    for &i in &in_run {
        let kind = commands[i].tag.expect("a shadow is tagged").kind;
        assert!(shadow_tags.contains(&kind), "{kind} is drawn darker");
    }
    let first_figure = (commands.iter())
        .position(|c| c.tag.is_some_and(|t| [TREE_TAG, STUMP_TAG, WAREHOUSE_TAG, PLAYER_TAG].contains(&t.kind)))
        .expect("figures");
    assert!(last < first_figure, "every shadow lies under every figure");

    // Each tree near the view casts one, at its foot, unflipped and unshaken.
    let view = view(world.camera);
    for tree in &world.trees {
        let foot = root(&world.map, tree);
        let shadows: Vec<_> = (list.tagged(TREE_SHADOW_TAG))
            .filter(|c| c.tag.is_some_and(|t| t.id == tree.id))
            .collect();
        assert_eq!(shadows.len(), usize::from(shadow_may_show(foot, view)), "tree {}", tree.id);
        for shadow in shadows {
            match &shadow.op {
                Op::Sprite { pos, flip_x, .. } => assert_eq!((*pos, *flip_x), (foot, false)),
                _ => panic!("a tree's shadow is a sprite"),
            }
        }
    }
    // The stump casts one at its foot.
    let stump = &world.stumps[0];
    match &commands[common::index_of(&list, STUMP_SHADOW_TAG, stump.id)].op {
        Op::Sprite { pos, .. } => assert_eq!(*pos, stump_root(&world.map, stump)),
        _ => panic!("a stump's shadow is a sprite"),
    }
    // The warehouse's is its own sprite, down and right of it.
    match &commands[common::index_of(&list, WAREHOUSE_SHADOW_TAG, 0)].op {
        Op::Sprite { name, pos, .. } => {
            assert_eq!(*name, "warehouse");
            assert_eq!(*pos, world.warehouse_base() + WAREHOUSE_SHADOW);
        }
        _ => panic!("the warehouse's shadow is a sprite"),
    }
}
