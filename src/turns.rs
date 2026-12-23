//! The truck and the tractor seen from a corner as they turn (D112): the rules
//! turn them a quarter round between two steps, and what is drawn passes
//! through the corner between for a few steps after. A look alone, kept in
//! `World::fx`: no rule reads it and no save keeps it. The truck's small trailer
//! is seen so as long as it is pulled at a slant.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::{Facing, World};

/// Steps a corner is seen, once for a quarter round and twice for a half.
pub const CORNER_STEPS: u32 = 4;

/// The vehicles that turn, as places in `Turns`.
pub const TRUCK: usize = 0;
pub const TRACTOR: usize = 1;

/// One vehicle's turn: the way it faced, the way it faces, and the steps since.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Turn {
    pub from: Facing,
    pub to: Facing,
    pub age: u32,
}

/// The last turn of each vehicle.
pub type Turns = [Option<Turn>; 2];

/// What is seen of a vehicle: from a corner, going right or left and coming or
/// going away.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Corner {
    pub right: bool,
    pub coming: bool,
}

/// The way the vehicle at `place` is seen facing, while it is driven at home,
/// or the truck in town.
fn driven(world: &World, place: usize) -> Option<Facing> {
    if place == TRUCK {
        if crate::errand::errand(world).is_some() {
            return crate::errand::shown(world);
        }
        crate::truck::driven(world).map(|truck| truck.facing)
    } else {
        crate::tractor::driven(world).map(|tractor| tractor.facing)
    }
}

/// A step on: each turn older, and a new one where a vehicle has turned.
pub fn step(world: &World, turns: &mut Turns) {
    for (place, turn) in turns.iter_mut().enumerate() {
        let Some(facing) = driven(world, place) else {
            *turn = None;
            continue;
        };
        *turn = Some(match *turn {
            Some(last) if last.to == facing => Turn { age: last.age.saturating_add(1), ..last },
            Some(last) => Turn { from: last.to, to: facing, age: 0 },
            None => Turn { from: facing, to: facing, age: 0 },
        });
    }
}

/// The corner seen `turn.age` steps after it, none once it is through or while
/// it drives straight on. Half round, it passes two: the first away from the
/// way it faced, by the front if it lies across the screen.
pub fn corner(turn: Turn) -> Option<Corner> {
    let Turn { from, to, age } = turn;
    if from == to {
        return None;
    }
    let between = |a: Facing, b: Facing| Corner {
        right: a == Facing::Right || b == Facing::Right,
        coming: a == Facing::Down || b == Facing::Down,
    };
    if from != to.back() {
        return (age < CORNER_STEPS).then(|| between(from, to));
    }
    let side = if from.is_across() { Facing::Down } else { Facing::Right };
    match age / CORNER_STEPS {
        0 => Some(between(from, side)),
        1 => Some(between(side, to)),
        _ => None,
    }
}

/// The corner the vehicle at `place` is seen from now, none seen square.
pub fn seen(world: &World, place: usize) -> Option<Corner> {
    let turn = world.fx.turns[place]?;
    (driven(world, place) == Some(turn.to)).then(|| corner(turn)).flatten()
}

/// The corner a trailer with its middle at `middle` is seen from, pulled toward
/// `to`: none pulled near enough straight across or up the screen.
pub fn pulled(middle: Vec2, to: Vec2) -> Option<Corner> {
    let way = to - middle;
    let (across, along) = (way.x.abs(), way.y.abs());
    (across.min(along) > 0.35 * across.max(along)).then_some(Corner { right: way.x > 0.0, coming: way.y > 0.0 })
}

/// The way a trailer with its middle at `middle` is seen facing, pulled toward
/// `to` and `facing` by the rules, which turn it a little after it has come
/// round.
pub fn squared(middle: Vec2, to: Vec2, facing: Facing) -> Facing {
    let way = to - middle;
    if way.x.abs().max(way.y.abs()) < 4.0 {
        facing
    } else if way.x.abs() > way.y.abs() {
        if way.x > 0.0 { Facing::Right } else { Facing::Left }
    } else if way.y > 0.0 {
        Facing::Down
    } else {
        Facing::Up
    }
}

/// A vehicle's sprite from `corner`, its middle at `middle`: the pair of frames
/// `pair` of `sprite`, coming and going, tagged `tag`.
pub fn draw(sprite: &'static str, pair: u32, corner: Corner, middle: Vec2, tag: &'static str, d: &mut DrawList) {
    let frame = 2 * pair + u32::from(!corner.coming);
    d.sprite(sprite, middle).frame(frame).flip_x(!corner.right).tag(tag, 0);
}

/// Its shadow, the same drawn darker.
pub fn draw_shadow(sprite: &'static str, pair: u32, corner: Corner, middle: Vec2, tag: &'static str, d: &mut DrawList) {
    let frame = 2 * pair + u32::from(!corner.coming);
    d.sprite(sprite, middle).frame(frame).flip_x(!corner.right).blend(Blend::Darker).tag(tag, 0);
}
