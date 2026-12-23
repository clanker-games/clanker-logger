//! The binoculars (D101): once bought, `b` held on foot at home with empty
//! hands, and nothing else for `b` to do, raises them after `[book]
//! glass_raise` seconds. The logger stands, the view starts `glass_lead`
//! pixels ahead the way they face, and the arrows pan it `glass_pan` pixels a
//! step any way, diagonals too, as far as `glass_reach` from the logger, who
//! turns to face where it looks. Near the map's edge the view goes on past it
//! (`past`), as far as the dark round the lenses hides, so the lenses look
//! right up to the edge and no further, and the pan stops there (`within`).
//! The lenses bring the world `glass_zoom` times nearer, by the engine's ring
//! displacement (rule 34) about the middle of the two, always the same place
//! on the screen, its rim pressed a little as a lens's is. Letting `b` go lowers them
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

/// The middle of each lens on the screen and its radius: their outer edges
/// 128 pixels from `MIDDLE`, inside the ring a zoom of 2 is worked over, so
/// none of either lens lies in its pressed rim.
pub const LENSES: [Vec2; 2] = [vec2(112.0, 82.0), vec2(208.0, 82.0)];
pub const LENS_RADIUS: f32 = 80.0;

/// The middle of the view through the two lenses, on the screen, which the
/// magnification is about.
pub const MIDDLE: Vec2 = vec2(160.0, 82.0);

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

/// `pan` held inside the reach, and to where the camera stops with them up,
/// `past` the map's edge, where the lenses see right up to it: so every step
/// of a pan moves what they show.
fn within(world: &World, pan: Vec2) -> Vec2 {
    let [across, down] = world.tuning.book.glass_reach;
    let feet = world.player.feet();
    let area = crate::map_rect(town::map(world));
    let past = past_up(world);
    let x = along(pan.x, across, feet.x, area.x, area.w, crate::camera::VIEW_W, past.x);
    let y = along(pan.y, down, feet.y, area.y, area.h, crate::camera::VIEW_H, past.y);
    vec2(x, y)
}

/// One axis of `within`: the pan from `feet` held to `reach` and to where the
/// view's middle can go on a map from `lo` of `size`, a view of `view` let
/// `past` its edges.
fn along(pan: f32, reach: f32, feet: f32, lo: f32, size: f32, view: f32, past: f32) -> f32 {
    let least = (lo - past + view / 2.0 - feet).max(-reach);
    let most = (lo + size + past - view / 2.0 - feet).min(reach);
    if least > most {
        return (least + most) / 2.0;
    }
    pan.clamp(least, most)
}

/// How far from the view's middle, in the world, across and up or down, the
/// lenses show anything: the farthest their rims read from through the ring,
/// in whole pixels.
pub fn seen(world: &World) -> Vec2 {
    let (radius, amplitude) = ring(world);
    let mut most = Vec2::ZERO;
    for lens in LENSES {
        for step in 0..64 {
            let turn = step as f32 / 64.0 * std::f32::consts::TAU;
            let at = lens + vec2(turn.cos(), turn.sin()) * LENS_RADIUS - MIDDLE;
            let d = at.length();
            // The engine's ring (rule 34), `width` its radius: read `along`
            // toward the middle, most at the circle, none at twice it.
            let along = amplitude * (1.0 - (d - radius).abs() / radius).max(0.0);
            let read = at * ((d - along) / d.max(1.0));
            most = vec2(most.x.max(read.x.abs()), most.y.max(read.y.abs()));
        }
    }
    vec2(most.x.ceil() + 1.0, most.y.ceil() + 1.0)
}

/// How far the view may go past the map's edge with them up: as much as the
/// dark round the lenses hides, the nearer side of the screen to `MIDDLE` on
/// each axis, and none with them down.
pub fn past(world: &World) -> Vec2 {
    if !up(world) {
        return Vec2::ZERO;
    }
    past_up(world)
}

fn past_up(world: &World) -> Vec2 {
    let view = vec2(crate::camera::VIEW_W, crate::camera::VIEW_H);
    let near = vec2(MIDDLE.x.min(view.x - MIDDLE.x), MIDDLE.y.min(view.y - MIDDLE.y));
    let seen = seen(world);
    vec2((near.x - seen.x).max(0.0).floor(), (near.y - seen.y).max(0.0).floor())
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
    let middle = world.camera + MIDDLE;
    let half = vec2((MIDDLE.x - LENSES[0].x + LENS_RADIUS) * 0.6, MIDDLE.y) / zoom;
    Rect::new(middle.x - half.x, middle.y - half.y, 2.0 * half.x, 2.0 * half.y)
}

/// The span of row `y` inside a lens at `middle`, if the row crosses it.
fn span(middle: Vec2, y: f32) -> Option<(f32, f32)> {
    ring_span(middle, LENS_RADIUS, y)
}

/// The same of a round of `radius` about `middle`.
fn ring_span(middle: Vec2, radius: f32, y: f32) -> Option<(f32, f32)> {
    let dy = y + 0.5 - middle.y;
    let half = (radius * radius - dy * dy).sqrt();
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
                center: MIDDLE,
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
    rims(d);
}

/// The metal of a lens's rim (D112): how wide it is, and its color where the
/// light falls on it, along its sides and in its shade.
const RIM: f32 = 3.0;
const RIM_COLORS: [Color; 3] = [Color::hex(0x9a9ba3), Color::hex(0x686b7a), Color::hex(0x45475a)];

/// The lenses' rims round what is seen, lit from the top left, none across the
/// other lens, and a glint on the glass of the first.
fn rims(d: &mut DrawList) {
    for (index, middle) in LENSES.into_iter().enumerate() {
        let other = LENSES[1 - index];
        for row in 0..CANVAS_H {
            let y = row as f32;
            let Some((out, end)) = ring_span(middle, LENS_RADIUS + RIM, y) else { continue };
            let inner = span(middle, y);
            let across = span(other, y);
            // The rim's run left of the glass and right of it, or whole over it.
            let runs = match inner {
                Some((a, b)) => [Some((out, a)), Some((b, end))],
                None => [Some((out, end)), None],
            };
            for (from, to) in runs.into_iter().flatten() {
                // Clear of the other lens's glass.
                let (from, to) = match across {
                    Some((c, e)) if from < e && to > c => {
                        if from < c {
                            (from, c)
                        } else {
                            (e, to)
                        }
                    }
                    _ => (from, to),
                };
                if to <= from {
                    continue;
                }
                let lit = ((from + to) / 2.0 - middle.x) + (y - middle.y);
                let color = RIM_COLORS[if lit < -0.8 * LENS_RADIUS { 0 } else if lit < 0.5 * LENS_RADIUS { 1 } else { 2 }];
                d.rect(Rect::new(from, y, to - from, 1.0), color).tag(GLASS_TAG, 2);
            }
            // The glint: a thin arc inside the glass, up and to the left.
            let glint = (ring_span(middle, LENS_RADIUS - 5.0, y), ring_span(middle, LENS_RADIUS - 7.0, y));
            let turn = (y - middle.y) / LENS_RADIUS;
            if let (Some((a, _)), Some((b, _))) = glint
                && (-0.8..-0.42).contains(&turn)
                && index == 0
            {
                d.rect(Rect::new(a, y, b - a, 1.0), Color::WHITE).blend(Blend::Lighter).tag(GLASS_TAG, 3);
            }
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
