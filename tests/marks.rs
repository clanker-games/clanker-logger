//! The marks on the ground (D112): the dashed line round a place, and round
//! the ghost of a fall.

use crate::common;

use common::{draw_list, hold, world_at};
use engine::prelude::*;
use logger::warehouse::{ZONE_COLOR, ZONE_INSET, ZONE_TAG, drop_zone};
use logger::{World, felling};

/// The rects drawn under `tag`, with their colors.
fn rects(world: &World, tag: &str) -> Vec<(Rect, Color)> {
    (draw_list(world).tagged(tag))
        .filter(|command| command.blend == Blend::Normal)
        .filter_map(|command| match &command.op {
            Op::Rect { rect, color, .. } => Some((*rect, *color)),
            _ => None,
        })
        .collect()
}

#[test]
fn a_place_s_mark_keeps_to_its_edge_with_a_corner_at_each_end() {
    let world = world_at("clearing");
    let zone = drop_zone(&world.map, world.warehouse);
    let edge = Rect::new(zone.x, zone.y + ZONE_INSET, zone.w, zone.h - ZONE_INSET);
    let inner = Rect::new(edge.x + 1.0, edge.y + 1.0, edge.w - 2.0, edge.h - 2.0);
    let marks = rects(&world, ZONE_TAG);
    for &(rect, _) in &marks {
        assert!(edge.contains_rect(rect), "{rect:?} is off the edge {edge:?}");
        assert!(rect.w == 1.0 || rect.h == 1.0);
        assert!(!inner.contains_rect(rect), "{rect:?} is inside");
    }
    for corner in [edge.pos(), vec2(edge.right() - 1.0, edge.y), vec2(edge.x, edge.bottom() - 1.0), vec2(edge.right() - 1.0, edge.bottom() - 1.0)] {
        assert!(marks.iter().any(|&(rect, color)| rect.contains(corner) && color == ZONE_COLOR), "a corner at {corner:?}");
    }
}

#[test]
fn the_dashes_wake_when_the_logger_stands_in_the_place_and_run_the_way_a_tree_falls() {
    let mut world = world_at("clearing");
    let bright = |world: &World| rects(world, ZONE_TAG).iter().all(|&(_, color)| color == ZONE_COLOR);
    assert!(!bright(&world), "out of it");
    let at = drop_zone(&world.map, world.warehouse).center() - world.player.body.rect().center();
    world.player.body.x += at.x as i32;
    world.player.body.y += at.y as i32;
    assert!(bright(&world), "in it");
    let mut world = world_at("ready_to_fell");
    let before = rects(&world, felling::GHOST_TAG);
    assert!(!before.is_empty());
    hold(&mut world, Input::NONE, 5);
    assert_ne!(rects(&world, felling::GHOST_TAG), before, "moved on");
}
