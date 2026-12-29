//! The mowers (D91), which keep the lawn (`lawn`): a push mower from the
//! hardware store and a riding mower from the garage, each bought once and
//! delivered to its own spot west of the yard, by the west road.
//!
//! The push mower: with empty hands, a fresh `a` at it takes its handle. The
//! logger then walks at the loaded pace with it ahead of them, the way they
//! face, and the grass under its middle is mown, a cell at a time; `b` lets go
//! and it stays where it is. While they push it they do nothing else, and it
//! stays home: the trip to town is refused.
//!
//! Shift held lifts either one's blades: it goes on as before and mows
//! nothing, so the logger can cross grass to where they mean to mow (D110).
//!
//! The riding mower is driven as the tractor is (D56): a fresh `a` at it gets
//! on, the arrows drive it at `[lawn] riding_speed`, faster than a walk, and
//! `b` gets off. Every cell its deck passes over is mown, one or two across.
//! It is held off the closed track and out of the ford, and stays home.
//!
//! Neither is solid to the logger, who walks past them as past the truck.
//! A tree is not felled onto one, a piece is not put down on one, a sapling is
//! not planted beside one, and their spots are kept clear of decorations and
//! saplings, so each always has room to arrive.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::player::BEAT_START;
use crate::truck::{self, Size};
use crate::{Event, Facing, Item, World, felling, haul, lawn, shop};

/// The tags of the mowers and their shadows: the push mower 0, the riding 1.
pub const MOWER_TAG: &str = "mower";
pub const MOWER_SHADOW_TAG: &str = "mower_shadow";

/// The push mower's footprint, facing along x and along y.
pub const PUSH_SIZE: Size = Size { across: (14, 7), along: (10, 10) };

/// The riding mower's footprint: smaller than the tractor's.
pub const RIDING_SIZE: Size = Size { across: (16, 12), along: (12, 16) };

/// How far its shadow, its own sprite drawn darker, falls.
pub const SHADOW: Vec2 = vec2(2.0, 1.0);

/// Where each is delivered: the push mower's middle on this cell's middle,
/// and the riding mower's on the corner between these four cells' middles,
/// facing right.
pub const PUSH_SPOT: (u32, u32) = (10, 50);
pub const RIDING_SPOT: (u32, u32) = (13, 50);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PushMower {
    /// Its middle, in whole pixels.
    pub at: (i32, i32),
    /// The way it faces.
    pub facing: Facing,
    /// Whether the logger has its handle.
    pub held: bool,
}

impl PushMower {
    pub fn rect(&self) -> Rect {
        truck::footprint_of(PUSH_SIZE, self.at, self.facing)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RidingMower {
    /// The middle of its footprint, which it turns on, in whole pixels.
    pub at: (i32, i32),
    /// The way it faces, and so drives.
    pub facing: Facing,
    /// Whether the logger is on it, driving.
    pub driven: bool,
    /// How far toward the next pixel it has gone, in sixtieths of a pixel.
    pub beat: u32,
}

impl RidingMower {
    pub fn rect(&self) -> Rect {
        truck::footprint_of(RIDING_SIZE, self.at, self.facing)
    }

    /// The deck under it, which cuts: the footprint two pixels in all round.
    pub fn deck(&self) -> Rect {
        let rect = self.rect();
        Rect::new(rect.x + 2.0, rect.y + 2.0, rect.w - 4.0, rect.h - 4.0)
    }
}

/// The mowers owned, where they stand.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Mowers {
    pub push: Option<PushMower>,
    pub riding: Option<RidingMower>,
}

/// The push mower's middle at its spot.
pub fn push_spot(world: &World) -> (i32, i32) {
    let (col, row) = PUSH_SPOT;
    let center = world.map.cell_rect(Cell::new(col, row)).center();
    (center.x as i32, center.y as i32)
}

/// The riding mower's middle at its spot.
pub fn riding_spot(world: &World) -> (i32, i32) {
    let (col, row) = RIDING_SPOT;
    let rect = world.map.cell_rect(Cell::new(col, row));
    (rect.right() as i32, rect.bottom() as i32)
}

/// The two spots, kept clear: each one's footprint there.
pub fn spots(world: &World) -> [Rect; 2] {
    [
        truck::footprint_of(PUSH_SIZE, push_spot(world), Facing::Right),
        truck::footprint_of(RIDING_SIZE, riding_spot(world), Facing::Right),
    ]
}

/// Stands each mower owned and not standing at its spot: bought, and on a
/// load.
pub fn arrive(world: &mut World) {
    if world.mowers.push.is_none() && shop::owned(world, Item::PushMower) {
        world.mowers.push = Some(PushMower { at: push_spot(world), facing: Facing::Right, held: false });
    }
    if world.mowers.riding.is_none() && shop::owned(world, Item::RidingMower) {
        world.mowers.riding = Some(RidingMower {
            at: riding_spot(world),
            facing: Facing::Right,
            driven: false,
            beat: BEAT_START,
        });
    }
}

/// Whether the logger has the push mower's handle.
pub fn pushing(world: &World) -> bool {
    world.mowers.push.is_some_and(|push| push.held)
}

/// Whether the logger is on the riding mower.
pub fn riding(world: &World) -> bool {
    world.mowers.riding.is_some_and(|riding| riding.driven)
}

/// Whether `rect` is under the logger's feet or in their reach.
fn in_reach(world: &World, rect: Rect) -> bool {
    rect.overlaps(world.player.body.rect()) || rect.overlaps(felling::reach(&world.player))
}

/// Whether a fresh `a` would take the push mower's handle: at it, idle, the
/// cow not led.
pub fn can_push(world: &World) -> bool {
    let Some(push) = world.mowers.push else { return false };
    !push.held && in_reach(world, push.rect()) && truck::idle(world) && !truck::leading(world)
}

/// Whether a fresh `a` would get on the riding mower: at it, idle, the cow
/// not led, and neither the truck nor the tractor at hand first.
pub fn can_board(world: &World) -> bool {
    let Some(riding) = world.mowers.riding else { return false };
    !riding.driven
        && in_reach(world, riding.rect())
        && truck::idle(world)
        && !truck::leading(world)
        && !truck::can_board(world)
        && !crate::tractor::can_board(world)
}

/// The mowers' part of a step with empty hands: a fresh `a` at the riding
/// mower gets on, at the push mower takes its handle. Returns whether it
/// used `a`.
pub fn press(world: &mut World, input: &Input, events: &mut Vec<Event>) -> bool {
    if !input.newly_pressed(&world.prev_input).a {
        return false;
    }
    if can_board(world) {
        let Some(riding) = world.mowers.riding.as_mut() else { return false };
        riding.driven = true;
        riding.beat = BEAT_START;
        let (at, facing) = (riding.at, riding.facing);
        truck::seat_at(&mut world.player, at, facing);
        events.push(Event::MowerStarted);
        return true;
    }
    if can_push(world) {
        let facing = world.player.facing;
        let at = ahead(world, facing);
        world.mowers.push = Some(PushMower { at, facing, held: true });
        events.push(Event::MowerTaken);
        return true;
    }
    false
}

/// Where the push mower's middle is, held by a logger facing `facing`.
fn ahead(world: &World, facing: Facing) -> (i32, i32) {
    let feet = world.player.feet();
    let (x, y) = (feet.x as i32, feet.y as i32);
    match facing {
        Facing::Right => (x + 11, y - 2),
        Facing::Left => (x - 11, y - 2),
        Facing::Down => (x, y + 8),
        Facing::Up => (x, y - 11),
    }
}

/// The part of a step pushing the mower, before the walk: a fresh `b` lets go
/// and it stays where it is, and a fresh `a` at a shut gate opens it (D120); an
/// open one is not shut, the mower held out into the gateway. Returns whether
/// the logger stands still.
pub fn step_push(world: &mut World, input: &Input, events: &mut Vec<Event>) -> bool {
    let pressed = input.newly_pressed(&world.prev_input);
    if pressed.a
        && let Some(gate) = crate::gate::faced_shut(world)
    {
        crate::gate::toggle(world, gate, events);
        return true;
    }
    if pressed.b
        && let Some(push) = world.mowers.push.as_mut()
    {
        push.held = false;
        events.push(Event::MowerLeft);
        return true;
    }
    false
}

/// Whether Shift lifts the blades (D110): held, nothing is mown.
pub fn blades_up(input: &Input) -> bool {
    input.shift
}

/// After the walk: the push mower held comes along ahead of the logger, and
/// the grass under its middle and every cell whose middle its deck covers is
/// mown, so it cuts right up to a trunk the logger stops short of; with the
/// blades up, nothing is.
pub fn follow(world: &mut World, input: &Input) {
    if !pushing(world) {
        return;
    }
    let facing = world.player.facing;
    let at = ahead(world, facing);
    let push = PushMower { at, facing, held: true };
    world.mowers.push = Some(push);
    if blades_up(input) {
        return;
    }
    let deck = push.rect();
    let mut cells: Vec<Cell> = world.map.cell_at(vec2(at.0 as f32, at.1 as f32)).into_iter().collect();
    for cell in cells_under(world, deck) {
        if deck.contains(world.map.cell_rect(cell).center()) && !cells.contains(&cell) {
            cells.push(cell);
        }
    }
    for cell in cells {
        lawn::mow(world, cell, facing);
    }
}

/// What holds the riding mower back besides the closed track: the ford, the
/// truck and the tractor.
fn others(world: &World) -> Vec<Rect> {
    let mut others: Vec<Rect> = world.ford.into_iter().collect();
    others.extend(world.truck.as_ref().map(|truck| truck.rect()));
    others.extend(world.tractor.as_ref().map(|tractor| tractor.rect()));
    others
}

/// The part of a step on the riding mower: `b` gets off, `a` opens a gate ahead
/// or shuts it (D120), the arrows drive it, and its deck mows the grass under it, unless Shift holds the blades up.
pub fn drive(world: &mut World, input: &Input, events: &mut Vec<Event>) {
    let pressed = input.newly_pressed(&world.prev_input);
    if pressed.b {
        get_off(world, events);
        return;
    }
    if pressed.a
        && let Some(gate) = crate::gate::shut_ahead(world).or_else(|| crate::gate::open_ahead(world, input))
    {
        crate::gate::toggle(world, gate, events);
    }
    world.player.idle = world.player.idle.saturating_add(1);
    let Some(riding) = world.mowers.riding else { return };
    let others = others(world);
    let speed = world.tuning.lawn.riding_speed;
    let (at, facing, beat, held_back) =
        truck::travel(world, RIDING_SIZE, &others, (riding.at, riding.facing, riding.beat), speed, input);
    world.rail.held_back = held_back;
    let moved = RidingMower { at, facing, beat, ..riding };
    world.mowers.riding = Some(moved);
    truck::seat_at(&mut world.player, at, facing);
    if at != riding.at && !blades_up(input) {
        for cell in cells_under(world, moved.deck()) {
            lawn::mow(world, cell, facing);
        }
    }
}

/// The cells `rect` overlaps.
fn cells_under(world: &World, rect: Rect) -> Vec<Cell> {
    let (w, h) = world.map.cell_size();
    let (w, h) = (w as i32, h as i32);
    let (left, top) = (rect.x as i32, rect.y as i32);
    let (right, bottom) = (rect.right() as i32 - 1, rect.bottom() as i32 - 1);
    let mut cells = Vec::new();
    for row in (top.max(0) / h)..=(bottom.max(0) / h) {
        for col in (left.max(0) / w)..=(right.max(0) / w) {
            if (col as u32) < world.map.width() && (row as u32) < world.map.height() {
                cells.push(Cell::new(col as u32, row as u32));
            }
        }
    }
    cells
}

/// Where the logger would stand, got off: as the truck's `exit_spot`.
pub fn exit_spot(world: &World) -> Option<((i32, i32), Facing)> {
    let riding = world.mowers.riding?;
    truck::exit_from(world, riding.rect(), riding.at)
}

/// Gets the logger off at `exit_spot`, or refuses where there is no room.
pub fn get_off(world: &mut World, events: &mut Vec<Event>) {
    let Some((feet, facing)) = exit_spot(world) else {
        events.push(Event::GetOutRefused);
        return;
    };
    let Some(riding) = world.mowers.riding.as_mut() else { return };
    riding.driven = false;
    riding.beat = BEAT_START;
    world.player = crate::Player::standing_at(feet);
    world.player.facing = facing;
    events.push(Event::GotOut);
}

/// The boxes of the mowers on the ground.
pub fn rects(world: &World) -> Vec<Rect> {
    let push = world.mowers.push.map(|push| push.rect());
    let riding = world.mowers.riding.map(|riding| riding.rect());
    push.into_iter().chain(riding).collect()
}

/// The first of `cells` a mower stands on: no tree falls and no piece is put
/// down there.
pub fn in_the_way(world: &World, cells: &[Cell]) -> Option<Cell> {
    let rects = rects(world);
    (cells.iter().copied()).find(|&cell| {
        let rect = world.map.cell_rect(cell);
        rects.iter().any(|mower| mower.overlaps(rect))
    })
}

/// Whether `cell` is under a mower, next to one, or on a mower's spot: no
/// sapling goes there.
pub fn near_cell(world: &World, cell: Cell) -> bool {
    let (w, h) = world.map.cell_size();
    let (w, h) = (w as f32, h as f32);
    let rect = world.map.cell_rect(cell);
    let round = |r: Rect| Rect::new(r.x - w, r.y - h, r.w + 2.0 * w, r.h + 2.0 * h);
    rects(world).into_iter().map(round).chain(spots(world)).any(|mower| mower.overlaps(rect))
}

/// The sprite of the push mower facing `facing`, and whether it is flipped.
fn push_sprite(facing: Facing) -> (&'static str, bool) {
    match facing {
        Facing::Right => ("push_mower_side", false),
        Facing::Left => ("push_mower_side", true),
        Facing::Down => ("push_mower_down", false),
        Facing::Up => ("push_mower_up", false),
    }
}

/// The sprite of the riding mower facing `facing`, and whether it is flipped.
fn riding_sprite(facing: Facing) -> (&'static str, bool) {
    match facing {
        Facing::Right => ("riding_mower_side", false),
        Facing::Left => ("riding_mower_side", true),
        Facing::Down => ("riding_mower_down", false),
        Facing::Up => ("riding_mower_up", false),
    }
}

/// The y of the push mower's foot, which it is drawn in order of.
pub fn push_foot(push: &PushMower) -> i32 {
    push.rect().bottom() as i32
}

/// The y of the riding mower's foot.
pub fn riding_foot(riding: &RidingMower) -> i32 {
    riding.rect().bottom() as i32
}

/// The mowers' shadows, with the others.
pub fn draw_shadow(world: &World, d: &mut DrawList) {
    if let Some(push) = world.mowers.push {
        let (sprite, flip) = push_sprite(push.facing);
        let at = vec2(push.at.0 as f32, push.at.1 as f32) + SHADOW;
        d.sprite(sprite, at).flip_x(flip).blend(Blend::Darker).tag(MOWER_SHADOW_TAG, 0);
    }
    if let Some(riding) = world.mowers.riding {
        let (sprite, flip) = riding_sprite(riding.facing);
        let at = vec2(riding.at.0 as f32, riding.at.1 as f32) + SHADOW;
        d.sprite(sprite, at)
            .frame(u32::from(riding.driven))
            .flip_x(flip)
            .blend(Blend::Darker)
            .tag(MOWER_SHADOW_TAG, 1);
    }
}

/// The push mower among the figures.
pub fn draw_push(world: &World, d: &mut DrawList) {
    let Some(push) = world.mowers.push else { return };
    let (sprite, flip) = push_sprite(push.facing);
    d.sprite(sprite, vec2(push.at.0 as f32, push.at.1 as f32)).flip_x(flip).tag(MOWER_TAG, 0);
}

/// The riding mower among the figures, with the logger on it when driven.
pub fn draw_riding(world: &World, d: &mut DrawList) {
    let Some(riding) = world.mowers.riding else { return };
    let (sprite, flip) = riding_sprite(riding.facing);
    d.sprite(sprite, vec2(riding.at.0 as f32, riding.at.1 as f32))
        .frame(u32::from(riding.driven))
        .flip_x(flip)
        .tag(MOWER_TAG, 1);
}

/// A mower there is has been bought; the push mower is held only with empty
/// hands and the riding mower driven only with the logger in its seat; and
/// never both at once.
pub fn check(world: &World) -> Result<(), String> {
    if world.mowers.push.is_some() != shop::owned(world, Item::PushMower) {
        return Err("the push mower stands without being bought, or is bought and missing".to_string());
    }
    if world.mowers.riding.is_some() != shop::owned(world, Item::RidingMower) {
        return Err("the riding mower stands without being bought, or is bought and missing".to_string());
    }
    if pushing(world) && riding(world) {
        return Err("the logger pushes one mower and rides the other".to_string());
    }
    if pushing(world) && haul::hands_full(world) {
        return Err("the logger pushes the mower with their hands full".to_string());
    }
    if let Some(riding) = world.mowers.riding.filter(|riding| riding.driven) {
        let seat = world.player.body.rect().center();
        if seat.distance(vec2(riding.at.0 as f32, riding.at.1 as f32)) > 3.0 {
            return Err(format!("the logger at {seat:?} is not in the riding mower's seat at {:?}", riding.at));
        }
    }
    Ok(())
}
