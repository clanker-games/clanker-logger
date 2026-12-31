//! The camera: the view follows the logger, centered on their feet, and stops at
//! the map's edges so nothing past them shows; with the binoculars up, past them
//! by as much as the lenses' dark surround hides (`glass::past`).

use engine::prelude::*;

use crate::map_rect;

/// The size of the view: the canvas.
pub const VIEW_W: f32 = CANVAS_W as f32;
pub const VIEW_H: f32 = CANVAS_H as f32;

/// The top-left of the view that centers `feet`, held inside the map. A map
/// smaller than the view on an axis is centered on it instead.
pub fn follow(feet: Vec2, map: &Map) -> Vec2 {
    follow_past(feet, map, Vec2::ZERO)
}

/// `follow`, the view let `past` the map's edges on each axis.
pub fn follow_past(feet: Vec2, map: &Map, past: Vec2) -> Vec2 {
    let area = map_rect(map);
    let axis = |want: f32, lo: f32, size: f32, view: f32, past: f32| {
        if size <= view {
            (lo - (view - size) / 2.0).round()
        } else {
            want.clamp(lo - past, lo + size - view + past).round()
        }
    };
    vec2(
        axis(feet.x - VIEW_W / 2.0, area.x, area.w, VIEW_W, past.x),
        axis(feet.y - VIEW_H / 2.0, area.y, area.h, VIEW_H, past.y),
    )
}

/// The top-left of the view that has `feet` at `spot` of the screen, as near
/// it as leaves nothing past the map's edges in `hole`, a rect of the screen.
pub fn through(feet: Vec2, spot: Vec2, map: &Map, hole: Rect) -> Vec2 {
    let area = map_rect(map);
    let axis = |want: f32, lo: f32, size: f32, at: f32, hole: f32| {
        let (lo, most) = (lo - at, lo + size - hole - at);
        want.clamp(lo, most.max(lo)).round()
    };
    vec2(
        axis(feet.x - spot.x, area.x, area.w, hole.x, hole.w),
        axis(feet.y - spot.y, area.y, area.h, hole.y, hole.h),
    )
}

/// The part of the world the view shows.
pub fn view(camera: Vec2) -> Rect {
    Rect::new(camera.x, camera.y, VIEW_W, VIEW_H)
}

/// The view is in whole pixels and inside the map, or no more than `past` its
/// edges.
pub fn check(camera: Vec2, map: &Map, past: Vec2) -> Result<(), String> {
    if camera.x.fract() != 0.0 || camera.y.fract() != 0.0 {
        return Err(format!(
            "the camera at ({}, {}) is not on a whole pixel",
            camera.x, camera.y
        ));
    }
    let area = map_rect(map);
    let room = Rect::new(area.x - past.x, area.y - past.y, area.w + 2.0 * past.x, area.h + 2.0 * past.y);
    if !room.contains_rect(view(camera)) {
        return Err(format!(
            "the camera at ({}, {}) shows past the map's edge",
            camera.x, camera.y
        ));
    }
    Ok(())
}
