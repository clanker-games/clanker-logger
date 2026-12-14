//! The binoculars (D101): once bought, `b` held on foot at home with empty
//! hands, and nothing else for `b` to do, raises them after `[book]
//! glass_raise` seconds. The logger stands, the view starts `glass_lead`
//! pixels ahead the way they face, and the arrows pan it `glass_pan` pixels a
//! step any way, diagonals too, as far as `glass_reach` from the logger, who
//! turns to face where it looks. Where the camera stops at the map's edge the
//! lenses look on off the screen's middle toward it, by `LOOK_SHIFT` at most,
//! and the pan goes no further than that, so it never runs on out of sight. The lenses bring the world `glass_zoom` times
//! nearer, by the engine's ring displacement (rule 34) about the middle of the
//! two, its rim pressed a little as a lens's is. Letting `b` go lowers them
//! and the view comes back. The hold begins with a fresh press: a `b` still
//! held from putting something down raises nothing.
//!
//! Through them the logger sees an animal from farther off than it is shy,
//! which is the only way to watch the wary ones (`animals::Kind::wary`), and
//! what is watched goes in the book (`book::watching`).

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::{Item, World, player, shop, town};

/// The tag of the lenses' dark surround.
pub const GLASS_TAG: &str = "glass";

/// The middle of each lens on the screen and its radius.
pub const LENSES: [Vec2; 2] = [vec2(104.0, 82.0), vec2(216.0, 82.0)];
pub const LENS_RADIUS: f32 = 86.0;

/// The middle of the view through the two lenses, on the screen, which the
/// magnification is about.
pub const MIDDLE: Vec2 = vec2(160.0, 82.0);

/// How far the lenses' middle may move off the screen's from `MIDDLE`, each
/// way, when the camera stops at the map's edge and cannot carry the view on:
/// the lenses then look off-center toward the edge instead.
pub const LOOK_SHIFT: Vec2 = vec2(100.0, 56.0);

/// The largest ring the magnification is worked over, and the engine's most
/// displacement (`MAX_DISPLACE`), which bounds it.
const MOST_RADIUS: f32 = 160.0;

/// The surround's color, ink.
const SURROUND: Color = Color::hex(0x1a1c2c);

/// The binoculars while `b` is held.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Glass {
    /// Steps `b` has been held.
    pub held: u32,
    /// How far the view has swung from the logger.
    pub pan: Vec2,
}

/// Whether the binoculars are owned.
pub fn owned(world: &World) -> bool {
    shop::owned(world, Item::Binoculars)
}

/// Whether `b` held would raise them: owned, at home, on foot, hands empty,
/// and nothing else that `b` does at hand.
pub fn can(world: &World) -> bool {
    owned(world)
        && !town::here(world)
        && !town::traveling(world)
        && !crate::clock::asleep(world)
        && world.menu.is_none()
        && world.cut.is_none()
        && world.overview.is_none()
        && world.fishing.is_none()
        && world.press.is_none()
        && world.yard.press.is_none()
        && !crate::truck::riding(world)
        && !crate::mower::riding(world)
        && !crate::mower::pushing(world)
        && !crate::decor::seated(world)
        && !crate::haul::hands_full(world)
        && !crate::cow::can_let_go(world)
        && crate::trailer::roll_spot(world).is_none()
        && crate::jinker::roll_spot(world).is_none()
}

/// Whether they are up.
pub fn up(world: &World) -> bool {
    let raise = raise_steps(world);
    world.glass.is_some_and(|glass| glass.held >= raise)
}

fn raise_steps(world: &World) -> u32 {
    (world.tuning.book.glass_raise * 60.0).round().max(1.0) as u32
}

/// `pan` held inside the reach, and inside what the view can show: where the
/// camera stops at the map's edge, as far as the lenses' middle can move off
/// the screen's (`LOOK_SHIFT`) and no further, and from no nearer the edge
/// than that, so every step of a pan moves what the lenses show.
fn within(world: &World, pan: Vec2) -> Vec2 {
    let [across, down] = world.tuning.book.glass_reach;
    let feet = world.player.feet();
    let area = crate::map_rect(town::map(world));
    let x = along(pan.x, across, feet.x, area.x, area.w, crate::camera::VIEW_W, LOOK_SHIFT.x);
    let y = along(pan.y, down, feet.y, area.y, area.h, crate::camera::VIEW_H, LOOK_SHIFT.y);
    vec2(x, y)
}

/// One axis of `within`: the pan from `feet` held to `reach` and to where the
/// view's middle can go on a map from `lo` of `size`, a view of `view` and the
/// lenses `shift` off its middle.
fn along(pan: f32, reach: f32, feet: f32, lo: f32, size: f32, view: f32, shift: f32) -> f32 {
    let least = (lo + view / 2.0 - shift - feet).max(-reach);
    let most = (lo + size - view / 2.0 + shift - feet).min(reach);
    if least > most {
        return (least + most) / 2.0;
    }
    pan.clamp(least, most)
}

/// The middle of the lenses' view on the screen: where the logger's feet and
/// the pan put it, which is `MIDDLE` unless the camera has stopped at the
/// map's edge, held to `LOOK_SHIFT` of it.
pub fn look(world: &World) -> Vec2 {
    if !up(world) {
        return MIDDLE;
    }
    let half = vec2(crate::camera::VIEW_W, crate::camera::VIEW_H) / 2.0;
    let off = world.player.feet() + offset(world) - (world.camera + half);
    MIDDLE + vec2(
        off.x.clamp(-LOOK_SHIFT.x, LOOK_SHIFT.x).round(),
        off.y.clamp(-LOOK_SHIFT.y, LOOK_SHIFT.y).round(),
    )
}

/// The way the logger faces looking along `pan`: its longer axis, the way
/// they face kept when it is too short to tell.
fn facing_along(pan: Vec2, now: crate::Facing) -> crate::Facing {
    if pan.length() < 4.0 {
        return now;
    }
    if pan.x.abs() >= pan.y.abs() {
        player::facing_for(pan.x, 0.0, now)
    } else {
        player::facing_for(0.0, pan.y, now)
    }
}

/// One step of the binoculars: `b` held counts up to raising them; as they
/// come up the view starts ahead the way faced, and up, the arrows pan it and
/// the logger turns to face it. Returns whether they are up, when the logger
/// stands still.
pub fn step(world: &mut World, input: &Input) -> bool {
    // A hold begins with a fresh press, so the `b` that put something down
    // and is still held raises nothing.
    let begun = world.glass.is_some() || !world.prev_input.b;
    if !input.b || input.a || !begun || !can(world) {
        world.glass = None;
        return false;
    }
    let mut glass = world.glass.unwrap_or_default();
    glass.held = glass.held.saturating_add(1);
    let up = glass.held >= raise_steps(world);
    if up {
        let book = &world.tuning.book;
        if glass.held == raise_steps(world) {
            let (dx, dy) = world.player.facing.delta();
            glass.pan = within(world, vec2(dx as f32, dy as f32) * book.glass_lead);
        }
        let x = i32::from(input.right) - i32::from(input.left);
        let y = i32::from(input.down) - i32::from(input.up);
        if (x, y) != (0, 0) {
            let way = vec2(x as f32, y as f32).normalized();
            glass.pan = within(world, glass.pan + way * book.glass_pan.max(0.0));
        }
        world.player.facing = facing_along(glass.pan, world.player.facing);
        world.player.walk = 0;
    }
    world.glass = Some(glass);
    up
}

/// How far the view is from the logger: the swing of the binoculars, up.
pub fn offset(world: &World) -> Vec2 {
    match world.glass {
        Some(glass) if up(world) => glass.pan,
        _ => Vec2::ZERO,
    }
}

/// The ring the magnification is worked over: its radius, inside which the
/// world shows `glass_zoom` times bigger, and the displacement at its edge.
fn ring(world: &World) -> (f32, f32) {
    let zoom = world.tuning.book.glass_zoom.max(1.0);
    let shrink = 1.0 - 1.0 / zoom;
    if shrink <= 0.0 {
        return (MOST_RADIUS, 0.0);
    }
    let radius = (engine::MAX_DISPLACE / shrink).min(MOST_RADIUS);
    (radius, radius * shrink)
}

/// The part of the world seen through the lenses, up: round the view's
/// middle, the lenses' reach on the screen over the zoom.
pub fn sight(world: &World) -> Rect {
    let zoom = world.tuning.book.glass_zoom.max(1.0);
    let middle = world.camera + look(world);
    let half = vec2((MIDDLE.x - LENSES[0].x + LENS_RADIUS) * 0.6, MIDDLE.y) / zoom;
    Rect::new(middle.x - half.x, middle.y - half.y, 2.0 * half.x, 2.0 * half.y)
}

/// The span of row `y` inside a lens at `middle`, if the row crosses it.
fn span(middle: Vec2, y: f32) -> Option<(f32, f32)> {
    let dy = y + 0.5 - middle.y;
    let half = (LENS_RADIUS * LENS_RADIUS - dy * dy).sqrt();
    (half.is_finite() && half >= 1.0).then(|| ((middle.x - half).round(), (middle.x + half).round()))
}

/// The dark surround of the two lenses, in screen space, over the world and
/// under the hint bar.
pub fn draw(world: &World, d: &mut DrawList) {
    if !up(world) {
        return;
    }
    // The world through the lenses, nearer: each pixel inside the ring read
    // from nearer the middle, by the engine's displacement (rule 34), which
    // works on the frame drawn so far whatever the layer itself draws.
    let (radius, amplitude) = ring(world);
    if amplitude > 0.0 {
        d.layer();
        d.end_layer()
            .displace(Displace::Ring {
                center: look(world),
                radius,
                width: radius,
                amplitude,
            })
            .tag(GLASS_TAG, 1);
    }
    let w = CANVAS_W as f32;
    let mut dark = |x: f32, y: f32, to: f32| {
        if to > x {
            d.rect(Rect::new(x, y, to - x, 1.0), SURROUND).tag(GLASS_TAG, 0);
        }
    };
    for row in 0..CANVAS_H {
        let y = row as f32;
        match (span(LENSES[0], y), span(LENSES[1], y)) {
            (Some((a, b)), Some((c, e))) => {
                dark(0.0, y, a.max(0.0));
                dark(b, y, c);
                dark(e.min(w), y, w);
            }
            _ => dark(0.0, y, w),
        }
    }
}

/// The binoculars are raised only where they can be.
pub fn check(world: &World) -> Result<(), String> {
    if world.glass.is_some() && !owned(world) {
        return Err("the binoculars are up, and not owned".to_string());
    }
    if up(world) && (town::here(world) || crate::truck::riding(world) || world.menu.is_some()) {
        return Err("the binoculars are up in town, at a wheel or over a menu".to_string());
    }
    Ok(())
}
