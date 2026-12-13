//! The binoculars (D101): once bought, `b` held on foot at home with empty
//! hands, and nothing else for `b` to do, raises them after `[book]
//! glass_raise` seconds. The logger stands, the view swings `glass_reach`
//! pixels ahead the way they face, and the arrows turn them to look round.
//! Letting `b` go lowers them and the view comes back. The hold begins with
//! a fresh press: a `b` still held from putting something down raises nothing.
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

/// `from` moved toward `to` by at most `by`.
fn toward(from: f32, to: f32, by: f32) -> f32 {
    if (to - from).abs() <= by { to } else { from + by * (to - from).signum() }
}

/// One step of the binoculars: `b` held counts up to raising them, and up,
/// the arrows turn the logger and the view swings ahead. Returns whether they
/// are up, when the logger stands still.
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
        let x = i32::from(input.right) - i32::from(input.left);
        let y = i32::from(input.down) - i32::from(input.up);
        if (x, y) != (0, 0) {
            world.player.facing = player::facing_for(x as f32, y as f32, world.player.facing);
        }
        world.player.walk = 0;
        let (dx, dy) = world.player.facing.delta();
        let [across, down] = world.tuning.book.glass_reach;
        let to = vec2(dx as f32 * across, dy as f32 * down);
        let by = world.tuning.book.glass_pan.max(1.0);
        glass.pan = vec2(toward(glass.pan.x, to.x, by), toward(glass.pan.y, to.y, by));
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
