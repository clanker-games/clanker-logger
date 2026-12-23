//! The marks on the ground (D112): a place to stand or to bring wood, with
//! four painted corners and a dashed line between them, and the ghost of where
//! a tree or a log would lie, the same in cream or red. Drawing alone.

use engine::prelude::*;

use crate::warehouse::ZONE_COLOR;
use crate::{Facing, World, water};

/// A dash of the line round a place no one stands in: `ZONE_COLOR`'s shade.
const ZONE_DIM: Color = Color::hex(0xb07a2a);
/// Between a ghost's dashes, so its cream shows on the snow.
const GHOST_DARK: Color = Color::hex(0x45475a);
/// The length of a corner's arms, of a dash and of the gap after it.
const ARM: f32 = 5.0;
const DASH: i32 = 3;
const GAP: i32 = 3;
/// The steps the dashes take to move on a pixel.
const MARCH: u64 = 5;

/// How the dashes along an edge look: their colors, and how far they have moved
/// on along the edges that run across and those that run down.
#[derive(Clone, Copy)]
struct Line {
    color: Color,
    /// The color between the dashes, if any.
    between: Option<Color>,
    across: i32,
    down: i32,
}

/// Four corners in `color`, and dashes along the edges between them.
fn frame(rect: Rect, color: Color, line: Line, (tag, id): (&'static str, u32), d: &mut DrawList) {
    let arm = ARM.min((rect.w.min(rect.h) / 3.0).floor()).max(1.0);
    let (right, bottom) = (rect.right() - 1.0, rect.bottom() - 1.0);
    for (x, y) in [(rect.x, rect.y), (right, rect.y), (rect.x, bottom), (right, bottom)] {
        let across = if x == rect.x { x } else { x + 1.0 - arm };
        let down = if y == rect.y { y } else { y + 1.0 - arm };
        d.rect(Rect::new(across, y, arm, 1.0), color).tag(tag, id);
        d.rect(Rect::new(x, down, 1.0, arm), color).tag(tag, id);
    }
    // The dashes stop a pixel short of the corners' arms.
    let mut run = |from: Vec2, way: Vec2, length: f32, moved: i32| {
        let length = length as i32;
        if let Some(between) = line.between.filter(|_| length > 0) {
            let long = length as f32;
            d.rect(Rect::new(from.x, from.y, (way.x * long).max(1.0), (way.y * long).max(1.0)), between).tag(tag, id);
        }
        let mut at = moved.rem_euclid(DASH + GAP) - (DASH + GAP);
        while at < length {
            let (start, end) = (at.max(0), (at + DASH).min(length));
            if end > start {
                let long = (end - start) as f32;
                let corner = from + way * start as f32;
                d.rect(Rect::new(corner.x, corner.y, (way.x * long).max(1.0), (way.y * long).max(1.0)), line.color).tag(tag, id);
            }
            at += DASH + GAP;
        }
    };
    let (w, h) = (rect.w - 2.0 * arm - 2.0, rect.h - 2.0 * arm - 2.0);
    for y in [rect.y, bottom] {
        run(vec2(rect.x + arm + 1.0, y), vec2(1.0, 0.0), w, line.across);
    }
    for x in [rect.x, right] {
        run(vec2(x, rect.y + arm + 1.0), vec2(0.0, 1.0), h, line.down);
    }
}

/// The mark of a place on the ground. The dashes are bright, and moving, while
/// the logger stands in it.
pub fn zone(world: &World, rect: Rect, tag: (&'static str, u32), d: &mut DrawList) {
    let inside = rect.contains(world.player.body.rect().center());
    let moved = if inside { (water::time(world) / MARCH % 60) as i32 } else { 0 };
    let color = if inside { ZONE_COLOR } else { ZONE_DIM };
    frame(rect, ZONE_COLOR, Line { color, between: None, across: moved, down: moved }, tag, d);
}

/// The outline of a ghost in `color`: its dashes run the way a tree would fall
/// if it is one, and stand still else.
pub fn ghost(world: &World, rect: Rect, color: Color, fall: Option<Facing>, tag: (&'static str, u32), d: &mut DrawList) {
    let moved = (water::time(world) / MARCH % 60) as i32;
    let (across, down) = match fall {
        Some(Facing::Right) => (moved, 0),
        Some(Facing::Left) => (-moved, 0),
        Some(Facing::Down) => (0, moved),
        Some(Facing::Up) => (0, -moved),
        None => (0, 0),
    };
    frame(rect, color, Line { color, between: Some(GHOST_DARK), across, down }, tag, d);
}
