//! The trailer (D56, D58), towed behind the tractor. The garage sells it once
//! the tractor is owned; bought, it is kept in the barn. It is one of the
//! tractor's attachments, the rear's only (D64), put on and taken off at the
//! barn's apron (`tractor::swap`), and a loaded trailer is not unhitched.
//!
//! It is a log trailer of two bunks, a front one on the drawbar and a rear one
//! on its own wheels, joined by a reach pole, the logs lying across both.
//! Hitched, both follow the trail of the tractor's middle, colliding with
//! nothing (D2, D27), as the sled follows the logger's feet: the front bunk
//! `gap` pixels behind it and the rear `span` behind that. A bunk's box is no
//! wider or longer than the tractor's whichever way either faces, so on a point
//! of the tractor's path it is always on open ground, and the trailer never
//! snags; only the pole and the logs swing across a turn. Its `parts`, the
//! bunks and boxes along the path between them, block a fall, a piece put down
//! and a sapling, and the train waits for them.
//!
//! Its winch loads it: from the seat, with a trunk or a piece lying within
//! `REACH` of its box, holding the rear's key, Shift, winches the log on in
//! `winch_steps`, the tractor standing still, up to `capacity` logs, whole or
//! bucked. In the drop zone, the trailer's box or the tractor's middle in it,
//! a fresh Shift puts them into stock, as the truck unloads. On foot, facing the trailer with empty
//! hands and the cow not led, `b` rolls every log off beside it at once, the
//! last loaded first: from the cell under the logger's feet, along the
//! trailer's way, toward its back, and each next one a row further from the
//! trailer, side by side (D76), passing over a row blocked as a put-down
//! would be, where ghosts show they will lie; refused with no row clear.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::cow::{self, Point};
use crate::felling::{self, BLOCKED_COLOR, CLEAR_COLOR};
use crate::tractor::Button;
use crate::truck::{self, Size};
use crate::wood::{Piece, Trunk};
use crate::{Event, Facing, Item, World, haul, shop, warehouse, wheels};

/// The tags of the trailer's bunks (the front 0, the rear 1), their shadows,
/// a log on it by the piece's id, the drawbar, the reach pole, and the ghost of
/// where a log rolled off would lie.
pub const TRAILER_TAG: &str = "trailer";
pub const TRAILER_SHADOW_TAG: &str = "trailer_shadow";
pub const TRAILER_LOAD_TAG: &str = "trailer_load";
pub const DRAWBAR_TAG: &str = "drawbar";
pub const POLE_TAG: &str = "reach_pole";
pub const ROLL_TAG: &str = "roll_ghost";

/// A bunk's footprint, in whole pixels, running along x and along y: short
/// the way it runs and wide across it, inside the tractor's whichever way it
/// faced (its `ACROSS` and `ALONG` overlap in 12 by 10), so a bunk on any point
/// of its path is on open ground.
pub const ACROSS: (i32, i32) = (8, 10);
pub const ALONG: (i32, i32) = (10, 8);
pub const SIZE: Size = Size { across: ACROSS, along: ALONG };

/// How far down and right its shadow, its own sprite drawn darker, falls.
pub const SHADOW: Vec2 = vec2(2.0, 2.0);

/// How far round its box a lying log is in the winch's reach, in pixels.
pub const REACH: i32 = 6;

/// Points of trail kept behind the front bunk: more than the longest `span`
/// the tuning would give the pole.
pub const KEEP: usize = 64;

/// Pixels of trail between the boxes `parts` lays along the pole.
pub const STRIDE: usize = 4;

/// The most a log on the trailer reaches ahead of the front bunk's middle, in
/// pixels: a log longer than the pole lies this far forward, the rest behind
/// the rear bunk; a shorter one lies centered between the bunks.
pub const LEAD: f32 = 4.0;

/// The tractor's middle more than this many pixels from the trail's end, in a
/// step, is not a drive: the trailer's trail begins again behind it.
pub const JUMP: usize = 16;

/// How far above the trailer's middle the logs on its bed lie.
pub const BED: f32 = 3.0;

/// The drawbar's and the pole's color: steel.
const DRAWBAR_COLOR: Color = Color::hex(0x45475a);

/// The pole's light top edge.
const POLE_LIGHT: Color = Color::hex(0x686b7a);

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TrailerTuning {
    /// Pixels of the tractor's trail between its middle and the front bunk's.
    pub gap: u32,
    /// Pixels of the trail between the front bunk's middle and the rear's:
    /// the reach pole, no more than `KEEP`.
    pub span: u32,
    /// Logs the trailer holds, whole trunks or pieces.
    pub capacity: u32,
    /// Steps the rear's key is held at a log for the winch to pull it on.
    pub winch_steps: u32,
}

/// The winch's pull on a log lying beside the trailer.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Winch {
    /// The trunk or piece pulled.
    pub piece: u32,
    /// Steps held so far.
    pub step: u32,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Trailer {
    /// The trail, oldest first: every point a place the tractor's middle was,
    /// each a pixel from the last, ending at the tractor's middle.
    pub trail: Vec<Point>,
    /// The front bunk's place on the trail, an index into it; the rear bunk's
    /// is `span` before it, or the trail's start.
    pub place: usize,
    /// The way the front bunk runs, toward the tractor.
    pub facing: Facing,
    /// The logs on it, in the order they went on.
    pub load: Vec<Piece>,
    /// The winch's pull, while the rear's key is held at a log.
    pub winch: Option<Winch>,
}

impl Trailer {
    /// The trailer straight behind a tractor with its middle at `at` facing
    /// `facing`, its front bunk `gap` pixels back and its rear `span` more, as
    /// far back as that is open ground; where it is not, the bunks stand
    /// closer, or under the tractor, to come out behind it as it drives.
    pub fn behind(map: &Map, at: Point, facing: Facing, (gap, span): (u32, u32)) -> Trailer {
        let (dx, dy) = facing.delta();
        let mut trail: Vec<Point> = (0..=(gap + span) as i32)
            .map(|k| (at.0 - dx * k, at.1 - dy * k))
            .take_while(|&point| point == at || free(map, point))
            .collect();
        trail.reverse();
        let place = trail.len().saturating_sub(1 + gap as usize);
        Trailer {
            trail,
            place,
            facing,
            load: Vec::new(),
            winch: None,
        }
    }

    /// The point of the trail the front bunk stands on, its middle.
    pub fn at(&self) -> Point {
        self.trail[self.place.min(self.trail.len() - 1)]
    }

    /// The front bunk's middle.
    pub fn middle(&self) -> Vec2 {
        let (x, y) = self.at();
        vec2(x as f32, y as f32)
    }

    /// The front bunk's box on the ground.
    pub fn rect(&self) -> Rect {
        truck::footprint_of(SIZE, self.at(), self.facing)
    }

    /// The rear bunk's place on the trail: `span` before the front's, or the
    /// trail's first point.
    pub fn rear(&self, span: u32) -> usize {
        self.place.min(self.trail.len() - 1).saturating_sub(span as usize)
    }

    /// The point the rear bunk stands on.
    pub fn rear_at(&self, span: u32) -> Point {
        self.trail[self.rear(span)]
    }

    /// The rear bunk's middle.
    pub fn rear_middle(&self, span: u32) -> Vec2 {
        let (x, y) = self.rear_at(span);
        vec2(x as f32, y as f32)
    }

    /// The way the rear bunk runs: toward the next points of the trail.
    pub fn rear_facing(&self, span: u32) -> Facing {
        heading(&self.trail, self.rear(span), self.facing)
    }

    /// The rear bunk's box on the ground.
    pub fn rear_rect(&self, span: u32) -> Rect {
        truck::footprint_of(SIZE, self.rear_at(span), self.rear_facing(span))
    }

    /// The boxes the trailer stands in: the front bunk's first, the rear's,
    /// and a bunk's box every `STRIDE` pixels of the path between them, under
    /// the pole and the logs.
    pub fn parts(&self, span: u32) -> Vec<Rect> {
        let (rear, front) = (self.rear(span), self.place.min(self.trail.len() - 1));
        let mut parts = vec![self.rect(), self.rear_rect(span)];
        parts.extend(
            ((rear + STRIDE..front).step_by(STRIDE))
                .map(|index| truck::footprint_of(SIZE, self.trail[index], heading(&self.trail, index, self.facing))),
        );
        parts
    }

    /// The box round all its parts.
    pub fn bounds(&self, span: u32) -> Rect {
        let parts = self.parts(span);
        let (mut left, mut top) = (f32::MAX, f32::MAX);
        let (mut right, mut bottom) = (f32::MIN, f32::MIN);
        for part in parts {
            (left, top) = (left.min(part.x), top.min(part.y));
            (right, bottom) = (right.max(part.right()), bottom.max(part.bottom()));
        }
        Rect::new(left, top, right - left, bottom - top)
    }

    /// The pixels of trail between it and the tractor.
    pub fn rope(&self) -> usize {
        self.trail.len() - 1 - self.place
    }
}

/// Whether a bunk's box, running either way, fits with its middle at `at`:
/// every point of its trail is such a place.
pub fn free(map: &Map, at: Point) -> bool {
    free_for(map, SIZE, at)
}

/// Whether a box of `size`, running either way, fits with its middle at `at`:
/// a bunk's, or the truck's small trailer's (D67).
pub fn free_for(map: &Map, size: Size, at: Point) -> bool {
    truck::fits(map, truck::footprint_of(size, at, Facing::Right))
        && truck::fits(map, truck::footprint_of(size, at, Facing::Down))
}

/// The way the trail runs at `index`, toward the point `STRIDE` on, or
/// `fallback` where it has not moved.
pub fn heading(trail: &[Point], index: usize, fallback: Facing) -> Facing {
    let here = trail[index];
    let ahead = trail[(index + STRIDE).min(trail.len() - 1)];
    let (dx, dy) = (ahead.0 - here.0, ahead.1 - here.1);
    match (dx, dy) {
        (0, 0) => fallback,
        _ if dx.abs() >= dy.abs() => {
            if dx > 0 { Facing::Right } else { Facing::Left }
        }
        _ if dy > 0 => Facing::Down,
        _ => Facing::Up,
    }
}

/// The tuning's gap and span, as `Trailer::behind` takes them.
pub fn lengths(world: &World) -> (u32, u32) {
    (world.tuning.trailer.gap, world.tuning.trailer.span)
}

/// A way from `from` to `to` over free points only, no longer than `JUMP`.
fn way(map: &Map, from: Point, to: Point) -> Option<Vec<Point>> {
    way_for(map, SIZE, from, to)
}

/// A way from `from` to `to` over points where a box of `size` is free, no
/// longer than `JUMP`.
pub fn way_for(map: &Map, size: Size, from: Point, to: Point) -> Option<Vec<Point>> {
    (0..3)
        .map(|order| pixels(from, to, order))
        .find(|path| path.len() <= JUMP && path.iter().all(|&at| free_for(map, size, at)))
}

/// The pixels from `from` to `to`, `to` the last and `from` left out: both
/// axes at once and then the longer alone, or along x first, or along y first.
fn pixels(from: Point, to: Point, order: u8) -> Vec<Point> {
    let mut at = from;
    let mut out = Vec::new();
    while at != to {
        let (dx, dy) = ((to.0 - at.0).signum(), (to.1 - at.1).signum());
        at = match order {
            1 if dx != 0 => (at.0 + dx, at.1),
            2 if dy != 0 => (at.0, at.1 + dy),
            _ => (at.0 + dx, at.1 + dy),
        };
        out.push(at);
    }
    out
}

/// Whether the trailer is hitched to the tractor.
pub fn hitched(world: &World) -> bool {
    world.trailer.is_some()
}

/// Hitches the trailer behind the tractor, on its rear in place of what it
/// carried there, with `load` on it: a swap's, a load's, and a start's.
pub fn hitch(world: &mut World, load: Vec<Piece>) {
    if !shop::owned(world, Item::Trailer) {
        return;
    }
    let lengths = lengths(world);
    let Some(tractor) = world.tractor.as_mut() else { return };
    if tractor.rear.is_some_and(|on| on != crate::tractor::Attachment::Trailer) {
        crate::tractor::fit(world, crate::tractor::End::Rear, None);
    }
    let Some(tractor) = world.tractor.as_mut() else { return };
    tractor.rear = Some(crate::tractor::Attachment::Trailer);
    if tractor.front == tractor.rear {
        tractor.front = None;
    }
    let mut trailer = Trailer::behind(&world.map, tractor.at, tractor.facing, lengths);
    trailer.load = load;
    world.trailer = Some(trailer);
}

/// The box round the trailer, both bunks and the pole, that the winch reaches.
pub fn reach(trailer: &Trailer, span: u32) -> Rect {
    let rect = trailer.bounds(span);
    let r = REACH as f32;
    Rect::new(rect.x - r, rect.y - r, rect.w + 2.0 * r, rect.h + 2.0 * r)
}

/// The index of the log lying in the winch's reach, if any: the one nearest
/// the middle between the bunks, ties to the first.
pub fn target(world: &World) -> Option<usize> {
    let trailer = world.trailer.as_ref()?;
    let span = world.tuning.trailer.span;
    let near = reach(trailer, span);
    let middle = (trailer.middle() + trailer.rear_middle(span)) * 0.5;
    let mut best: Option<(f32, usize)> = None;
    for (index, trunk) in world.trunks.iter().enumerate() {
        let rect = trunk.rect(&world.map);
        if !rect.overlaps(near) {
            continue;
        }
        let nearest = vec2(middle.x.clamp(rect.x, rect.right()), middle.y.clamp(rect.y, rect.bottom()));
        let off = (nearest - middle).length();
        if best.is_none_or(|(least, _)| off < least) {
            best = Some((off, index));
        }
    }
    best.map(|(_, index)| index)
}

/// Whether the trailer holds all it takes.
pub fn full(world: &World) -> bool {
    world.trailer.as_ref().is_some_and(|trailer| trailer.load.len() as u32 >= world.tuning.trailer.capacity)
}

/// Whether a part of the trailer, or the tractor's middle, is in the drop
/// zone.
pub fn in_zone(world: &World) -> bool {
    let Some(trailer) = &world.trailer else { return false };
    let zone = warehouse::drop_zone(&world.map, world.warehouse);
    warehouse::in_zone(world) || trailer.parts(world.tuning.trailer.span).iter().any(|part| part.overlaps(zone))
}

/// Whether a part of the trailer, or the tractor's middle, is in the rail
/// station's loading zone (D66).
pub fn at_car(world: &World) -> bool {
    let Some(trailer) = &world.trailer else { return false };
    if world.station.is_none() {
        return false;
    }
    let zone = crate::station::zone(&world.map);
    crate::station::in_zone(world) || trailer.parts(world.tuning.trailer.span).iter().any(|part| part.overlaps(zone))
}

/// Whether a part of the trailer, or the tractor's middle, is in the mill's
/// loading zone (D77).
pub fn at_mill(world: &World) -> bool {
    let Some(trailer) = &world.trailer else { return false };
    if world.mill.is_none() {
        return false;
    }
    let zone = crate::mill::zone(&world.map);
    crate::mill::in_zone(world) || trailer.parts(world.tuning.trailer.span).iter().any(|part| part.overlaps(zone))
}

/// Whether a part of the trailer, or the tractor's middle, is in the zone of
/// the cabin not yet whole (D79).
pub fn at_cabin(world: &World) -> bool {
    let Some(trailer) = &world.trailer else { return false };
    if world.cabin.whole || crate::cabin::site(&world.map).is_none() {
        return false;
    }
    let zone = crate::cabin::zone(&world.map);
    crate::cabin::in_zone(world) || trailer.parts(world.tuning.trailer.span).iter().any(|part| part.overlaps(zone))
}

/// Whether a part of the trailer, or the tractor's middle, is in the zone of
/// a kiln that stands (D86), and which.
pub fn at_kiln(world: &World) -> Option<crate::kiln::Which> {
    let trailer = world.trailer.as_ref()?;
    if let Some(which) = crate::kiln::at(world) {
        return Some(which);
    }
    let parts = trailer.parts(world.tuning.trailer.span);
    (crate::kiln::Which::BOTH.into_iter()).find(|&which| {
        crate::kiln::stands(world, which) && {
            let zone = crate::kiln::zone(world, which);
            parts.iter().any(|part| part.overlaps(zone))
        }
    })
}

/// The trailer's part of a step in the tractor, after `b` and the barn's
/// swap, with the rear's key: hitched, a fresh press in the drop zone unloads,
/// and the key held at a log in reach winches it on. Returns whether the
/// tractor stands still this step.
pub fn drive(world: &mut World, key: Button, events: &mut Vec<Event>) -> bool {
    if !hitched(world) {
        return false;
    }
    let loaded = world.trailer.as_ref().is_some_and(|trailer| !trailer.load.is_empty());
    if key.fresh && loaded && at_car(world) {
        let mut load = world.trailer.as_mut().map(|trailer| std::mem::take(&mut trailer.load)).unwrap_or_default();
        crate::station::take(world, &mut load, events);
        if let Some(trailer) = world.trailer.as_mut() {
            trailer.load = load;
        }
        return true;
    }
    if key.fresh && loaded && at_mill(world) {
        let mut load = world.trailer.as_mut().map(|trailer| std::mem::take(&mut trailer.load)).unwrap_or_default();
        crate::mill::take(world, &mut load, events);
        if let Some(trailer) = world.trailer.as_mut() {
            trailer.load = load;
        }
        return true;
    }
    if key.fresh && loaded && at_cabin(world) {
        let mut load = world.trailer.as_mut().map(|trailer| std::mem::take(&mut trailer.load)).unwrap_or_default();
        crate::cabin::take(world, &mut load, events);
        if let Some(trailer) = world.trailer.as_mut() {
            trailer.load = load;
        }
        return true;
    }
    if key.fresh && loaded && let Some(which) = at_kiln(world) {
        let mut load = world.trailer.as_mut().map(|trailer| std::mem::take(&mut trailer.load)).unwrap_or_default();
        crate::kiln::take_into(world, which, &mut load, events);
        if let Some(trailer) = world.trailer.as_mut() {
            trailer.load = load;
        }
        return true;
    }
    if key.fresh && loaded && in_zone(world) {
        unload(world, events);
        return true;
    }
    let winching = world.trailer.as_ref().is_some_and(|trailer| trailer.winch.is_some());
    if key.held
        && (key.fresh || winching)
        && let Some(index) = target(world)
    {
        winch(world, index, key.fresh, events);
        return true;
    }
    if let Some(trailer) = world.trailer.as_mut() {
        trailer.winch = None;
    }
    false
}

/// A step of the winch's pull on the log at `index`: started on a fresh press
/// at it, kept while `a` is held, and on the last step the log is on the
/// trailer. A full trailer is refused out loud on a fresh press.
fn winch(world: &mut World, index: usize, fresh: bool, events: &mut Vec<Event>) {
    let id = world.trunks[index].id;
    // Nothing but the jinker moves a giant's log (D87).
    if crate::wood::too_big(&world.trunks[index]) {
        if fresh {
            events.push(Event::GiantRefused { id, why: crate::giants::Refusal::Jinker });
        }
        return;
    }
    if full(world) {
        if fresh {
            events.push(Event::TrailerFull { piece: id });
        }
        return;
    }
    let steps = world.tuning.trailer.winch_steps;
    let Some(trailer) = world.trailer.as_mut() else { return };
    let step = match trailer.winch {
        Some(pull) if pull.piece == id => pull.step + 1,
        _ => {
            events.push(Event::Winching { piece: id });
            1
        }
    };
    if step < steps {
        trailer.winch = Some(Winch { piece: id, step });
        return;
    }
    trailer.winch = None;
    let trunk = world.trunks.remove(index);
    trailer.load.push(Piece::of(&trunk));
    events.push(Event::Winched {
        piece: id,
        load: trailer.load.len() as u32,
    });
}

/// Puts the logs on the trailer into stock, the oldest first, each the stock
/// has room for; with room for none, refuses.
pub fn unload(world: &mut World, events: &mut Vec<Event>) {
    let Some(trailer) = world.trailer.as_mut() else { return };
    let Some(first) = trailer.load.first().map(|piece| piece.id) else { return };
    let load = std::mem::take(&mut trailer.load);
    let before = load.len();
    let left = warehouse::take_in(world, load);
    let count = before - left.len();
    if let Some(trailer) = world.trailer.as_mut() {
        trailer.load = left;
    }
    if count == 0 {
        events.push(Event::StockFull { piece: first });
        return;
    }
    events.push(Event::Unloaded {
        pieces: count as u32,
        stock: world.stock.len() as u32,
    });
}

/// One step of the trailer, after the tractor's: the trail grows to the
/// tractor's middle and the front bunk goes along it until it is `gap`
/// behind, the rear `span` behind that. A jump that is no drive starts the
/// trail again behind the tractor.
pub fn step(world: &mut World) {
    let Some(tractor) = world.tractor.as_ref() else {
        world.trailer = None;
        return;
    };
    let (to, facing) = (tractor.at, tractor.facing);
    let lengths = lengths(world);
    let Some(trailer) = world.trailer.as_mut() else { return };
    follow(trailer, &world.map, (to, facing), lengths, KEEP);
}

/// The front bunk of `trailer` follows the tractor's middle at `to`, facing
/// `facing`: its trail grows to it and the bunk goes along until it is `gap`
/// behind, `keep` points of trail kept behind the bunk; a jump that is no
/// drive starts the trail again behind the tractor, `span` long. The log
/// trailer's step, and the jinker's (D87).
pub fn follow(trailer: &mut Trailer, map: &Map, (to, facing): (Point, Facing), lengths: (u32, u32), keep: usize) {
    let gap = lengths.0 as usize;
    let last = *trailer.trail.last().expect("a trail has a point");
    if to != last {
        match way(map, last, to) {
            Some(path) => trailer.trail.extend(path),
            None => {
                let fresh = Trailer::behind(map, to, facing, lengths);
                (trailer.trail, trailer.place, trailer.facing) = (fresh.trail, fresh.place, fresh.facing);
            }
        }
    }
    while trailer.rope() > gap {
        trailer.place += 1;
    }
    trailer.facing = heading(&trailer.trail, trailer.place, trailer.facing);
    if trailer.place > keep {
        trailer.trail.drain(..trailer.place - keep);
        trailer.place = keep;
    }
}

/// Whether the trailer stands within the logger's reach, on foot: a part of
/// it under their feet or in front of them.
pub fn at_hand(world: &World) -> bool {
    let Some(trailer) = &world.trailer else { return false };
    let (body, reach) = (world.player.body.rect(), felling::reach(&world.player));
    !truck::riding(world)
        && (trailer.parts(world.tuning.trailer.span).iter()).any(|part| part.overlaps(body) || part.overlaps(reach))
}

/// Whether `b` would roll a log off the trailer: on foot at it, hands empty,
/// nothing else under way, the cow not led, and a log on it.
pub fn can_roll(world: &World) -> bool {
    at_hand(world)
        && world.carry.is_none()
        && world.cut.is_none()
        && world.menu.is_none()
        && world.press.is_none()
        && world.player.chop.is_none()
        && !truck::leading(world)
        && world.trailer.as_ref().is_some_and(|trailer| !trailer.load.is_empty())
}

/// Where the last log on the trailer would lie, rolled off now: from the cell
/// under the middle of the logger's feet, along the trailer's way, toward its
/// back; or, where that would lie on the trailer itself, from the cell behind
/// the logger, the way they face away from it.
pub fn roll_spot(world: &World) -> Option<Trunk> {
    if !can_roll(world) {
        return None;
    }
    let trailer = world.trailer.as_ref()?;
    let piece = trailer.load.last()?;
    let toward = trailer.facing.back();
    let base = world.map.cell_at(world.player.body.rect().center())?;
    let lying = piece.lying(base, toward);
    if in_the_way(world, &lying.cells(&world.map)).is_none() {
        return Some(lying);
    }
    let (dx, dy) = world.player.facing.back().delta();
    let (col, row) = (base.col as i32 + dx, base.row as i32 + dy);
    let (cols, rows) = (world.map.width(), world.map.height());
    if col < 0 || row < 0 || col >= cols as i32 || row >= rows as i32 {
        return Some(lying);
    }
    Some(piece.lying(Cell::new(col as u32, row as u32), toward))
}

/// How many rows past the logs' own a roll looks for clear ones (D76).
pub const ROLL_SKIP: usize = 3;

/// Where every log on the trailer would lie, rolled off now (D76), the last
/// loaded first: the first in `roll_spot`'s row, or the next clear one, each
/// next one in a row further from the trailer, a row blocked as a put-down
/// would be passed over, looking `ROLL_SKIP` rows past the logs' count. As
/// many as find a clear row, which may be none.
pub fn roll_spots(world: &World) -> Vec<Trunk> {
    let (Some(first), Some(trailer)) = (roll_spot(world), world.trailer.as_ref()) else { return Vec::new() };
    let from = world.map.cell_rect(first.base).center();
    let middle = trailer.middle();
    let away = if first.toward.is_across() {
        if from.y < middle.y { Facing::Up } else { Facing::Down }
    } else if from.x < middle.x {
        Facing::Left
    } else {
        Facing::Right
    };
    let (dx, dy) = away.delta();
    let (cols, rows) = (world.map.width() as i32, world.map.height() as i32);
    let mut logs = trailer.load.iter().rev();
    let mut spots = Vec::new();
    let Some(mut piece) = logs.next() else { return spots };
    for row in 0..(trailer.load.len() + ROLL_SKIP) as i32 {
        let (col, line) = (first.base.col as i32 + dx * row, first.base.row as i32 + dy * row);
        if col < 0 || line < 0 || col >= cols || line >= rows {
            break;
        }
        let lying = piece.lying(Cell::new(col as u32, line as u32), first.toward);
        if haul::put_blocker(world, &lying).is_some() {
            continue;
        }
        spots.push(lying);
        match logs.next() {
            Some(next) => piece = next,
            None => break,
        }
    }
    spots
}

/// Rolls every log off the trailer that `roll_spots` finds a row for, the
/// last loaded first, or refuses the last loaded with no row clear.
pub fn roll(world: &mut World, events: &mut Vec<Event>) {
    let spots = roll_spots(world);
    if spots.is_empty() {
        if let Some(trunk) = roll_spot(world) {
            events.push(Event::PutDownRefused { trunk: trunk.id });
        }
        return;
    }
    for trunk in spots {
        if let Some(trailer) = world.trailer.as_mut() {
            trailer.load.pop();
        }
        events.push(Event::RolledOff { trunk: trunk.id });
        world.trunks.push(trunk);
    }
}

/// The trailer's part of a step on foot with empty hands: a fresh `b` at it
/// rolls a log off. It never takes `a`, so it returns false.
pub fn press(world: &mut World, input: &Input, events: &mut Vec<Event>) -> bool {
    if input.newly_pressed(&world.prev_input).b && can_roll(world) {
        roll(world, events);
    }
    false
}

/// The first of `cells` a part of the trailer stands on: no tree falls and no
/// piece is put down there.
pub fn in_the_way(world: &World, cells: &[Cell]) -> Option<Cell> {
    let parts = world.trailer.as_ref()?.parts(world.tuning.trailer.span);
    (cells.iter().copied()).find(|&cell| parts.iter().any(|part| world.map.cell_rect(cell).overlaps(*part)))
}

/// Whether `cell` is next to a bunk's box on any point of its trail still
/// ahead of the rear bunk: no sapling goes there, which would stand where the
/// trailer must pass.
pub fn near_cell(world: &World, cell: Cell) -> bool {
    passes(world, beside(&world.map, cell))
}

/// Whether a bunk still has to pass over `cell`, or stands on it (D120).
pub fn on_trail(world: &World, cell: Cell) -> bool {
    passes(world, world.map.cell_rect(cell))
}

/// Whether a bunk on any point of the trail from the rear one on is on `rect`.
fn passes(world: &World, rect: Rect) -> bool {
    let Some(trailer) = &world.trailer else { return false };
    crosses(&trailer.trail[trailer.rear(world.tuning.trailer.span)..], SIZE, rect)
}

/// `cell`'s box and the cells round it.
pub fn beside(map: &Map, cell: Cell) -> Rect {
    let (w, h) = map.cell_size();
    let (w, h) = (w as f32, h as f32);
    let rect = map.cell_rect(cell);
    Rect::new(rect.x - w, rect.y - h, rect.w + 2.0 * w, rect.h + 2.0 * h)
}

/// Whether a box of `size`, running either way, is on `rect` with its middle
/// on any point of `trail`.
pub fn crosses(trail: &[Point], size: Size, rect: Rect) -> bool {
    trail.iter().any(|&at| {
        truck::footprint_of(size, at, Facing::Right).overlaps(rect) || truck::footprint_of(size, at, Facing::Down).overlaps(rect)
    })
}

/// The frame of a bunk's sprite: running along x, or along y.
pub fn frame(facing: Facing) -> u32 {
    u32::from(!facing.is_across())
}

/// The y of the trailer's foot, for the world's sort: the lower bunk's.
pub fn foot(trailer: &Trailer, span: u32) -> i32 {
    trailer.rect().bottom().max(trailer.rear_rect(span).bottom()) as i32
}

/// The bunks' shadows, with the others.
pub fn draw_shadow(world: &World, d: &mut DrawList) {
    let Some(trailer) = &world.trailer else { return };
    let span = world.tuning.trailer.span;
    let bunks = [(trailer.middle(), trailer.facing), (trailer.rear_middle(span), trailer.rear_facing(span))];
    for (id, (middle, facing)) in bunks.into_iter().enumerate() {
        d.sprite("bunk", middle + SHADOW)
            .frame(frame(facing))
            .blend(Blend::Darker)
            .tag(TRAILER_SHADOW_TAG, id as u32);
    }
}

/// What lies low on the ground: the drawbar from the front bunk to the
/// tractor's back, the reach pole from it to the rear bunk, and the ghost of
/// where a log rolled off would lie.
pub fn draw_ground(world: &World, d: &mut DrawList) {
    let (Some(trailer), Some(tractor)) = (&world.trailer, &world.tractor) else { return };
    let front = edge(trailer.rect(), trailer.facing, trailer.middle());
    let back = edge(tractor.rect(), tractor.facing.back(), tractor.middle());
    d.line(front, back, DRAWBAR_COLOR).tag(DRAWBAR_TAG, 0);
    let (from, to) = (trailer.middle(), trailer.rear_middle(world.tuning.trailer.span));
    let way = to - from;
    let side = if way.x.abs() >= way.y.abs() { vec2(0.0, 1.0) } else { vec2(1.0, 0.0) };
    d.line(from - side, to - side, POLE_LIGHT).tag(POLE_TAG, 0);
    d.line(from, to, DRAWBAR_COLOR).tag(POLE_TAG, 0);
    for trunk in ghosts(world) {
        d.rect(trunk.rect(&world.map), Color::WHITE)
            .blend(Blend::Lighter)
            .tag(ROLL_TAG, trunk.id);
    }
}

/// The middle of `rect`'s edge the way `facing` points from `middle`.
pub fn edge(rect: Rect, facing: Facing, middle: Vec2) -> Vec2 {
    match facing {
        Facing::Right => vec2(rect.right() - 1.0, middle.y),
        Facing::Left => vec2(rect.x, middle.y),
        Facing::Down => vec2(middle.x, rect.bottom() - 1.0),
        Facing::Up => vec2(middle.x, rect.y),
    }
}

/// Where a log on the trailer lies: its butt and the way from it to its tip,
/// a unit vector, straight from the front bunk toward the rear, as rigid
/// logs lie across two bunks. One longer than the pole reaches `LEAD` ahead
/// of the front bunk and the rest out behind the rear; a shorter one lies
/// centered between them.
pub fn load_line(trailer: &Trailer, span: u32, piece: &Piece) -> (Vec2, Vec2) {
    let (front, rear) = (trailer.middle(), trailer.rear_middle(span));
    let way = if rear == front {
        let (dx, dy) = trailer.facing.delta();
        vec2(-dx as f32, -dy as f32)
    } else {
        (rear - front).normalized()
    };
    let long = (piece.half_meters * crate::wood::PX_PER_M / 2) as f32;
    let lead = ((long - (rear - front).length()) / 2.0).min(LEAD);
    (front - way * lead.round(), way)
}

/// The bunks among the figures, and the logs over them: side by side across
/// the trailer, the first lowest, each lying across both bunks.
pub fn draw(world: &World, d: &mut DrawList) {
    let Some(trailer) = &world.trailer else { return };
    let span = world.tuning.trailer.span;
    d.sprite("bunk", trailer.rear_middle(span))
        .frame(frame(trailer.rear_facing(span)))
        .tag(TRAILER_TAG, 1);
    wheels::draw_bunk(trailer.rear_middle(span), trailer.rear_facing(span), wheels::BUNK_REAR, d);
    d.sprite("bunk", trailer.middle()).frame(frame(trailer.facing)).tag(TRAILER_TAG, 0);
    wheels::draw_bunk(trailer.middle(), trailer.facing, wheels::BUNK_FRONT, d);
    let across = trailer.facing.is_across();
    for (k, piece) in trailer.load.iter().enumerate() {
        let shift = if across {
            vec2(0.0, -3.0 * k as f32)
        } else {
            vec2([-3.0, 3.0, 0.0][k % 3], -3.0 * (k / 2) as f32)
        };
        let (butt, way) = load_line(trailer, span, piece);
        cow::draw_log(butt - vec2(0.0, BED) + shift, way, piece, (TRAILER_LOAD_TAG, piece.id), d);
    }
}

/// The ghost's outline, cream, or barn red where it is blocked: over the
/// figures.
pub fn draw_over(world: &World, d: &mut DrawList) {
    for trunk in ghosts(world) {
        let color = if haul::put_blocker(world, &trunk).is_some() { BLOCKED_COLOR } else { CLEAR_COLOR };
        crate::marks::ghost(world, trunk.rect(&world.map), color, None, (ROLL_TAG, trunk.id), d);
    }
}

/// The ghosts of a roll: where each log would lie, or, with no row clear, the
/// last loaded's in its blocked row.
fn ghosts(world: &World) -> Vec<Trunk> {
    let spots = roll_spots(world);
    if spots.is_empty() { roll_spot(world).into_iter().collect() } else { spots }
}

/// The parts and the winch's reach, in the debug layer.
pub fn draw_debug(world: &World, d: &mut DrawList) {
    let Some(trailer) = &world.trailer else { return };
    let span = world.tuning.trailer.span;
    for part in trailer.parts(span) {
        d.debug().rect_outline(part, Color::LIME);
    }
    d.debug().rect_outline(reach(trailer, span), Color::YELLOW);
}

/// A trailer hitched has been bought, with the tractor; its trail ends at the
/// tractor's middle, a pixel a point, and is open ground from the rear bunk
/// on, which is `span` behind the front unless the trail is shorter;
/// it holds no more than its capacity; and the winch pulls only while the
/// tractor is driven, a log lying on the ground, short of its last step.
pub fn check(world: &World) -> Result<(), String> {
    let Some(trailer) = &world.trailer else { return Ok(()) };
    let Some(tractor) = &world.tractor else {
        return Err("a trailer with no tractor".to_string());
    };
    if !shop::owned(world, Item::Trailer) {
        return Err("a trailer that was never bought".to_string());
    }
    if trailer.trail.is_empty() || trailer.place >= trailer.trail.len() {
        return Err(format!("the trailer is at {} of a trail of {}", trailer.place, trailer.trail.len()));
    }
    let last = *trailer.trail.last().expect("the trail has a point");
    if last != tractor.at {
        return Err(format!("the trailer's trail ends at {last:?}, not at the tractor's middle {:?}", tractor.at));
    }
    if let Some(pair) = (trailer.trail.windows(2))
        .find(|pair| (pair[1].0 - pair[0].0).abs() > 1 || (pair[1].1 - pair[0].1).abs() > 1)
    {
        return Err(format!("the trailer's trail jumps from {:?} to {:?}", pair[0], pair[1]));
    }
    let span = world.tuning.trailer.span;
    let rear = trailer.rear(span);
    if span as usize > KEEP {
        return Err(format!("a span of {span}, over the {KEEP} points of trail kept"));
    }
    if let Some(at) = trailer.trail[rear..].iter().find(|&&at| !free(&world.map, at)) {
        return Err(format!("the trailer's trail crosses ({}, {}), where it does not fit", at.0, at.1));
    }
    let capacity = world.tuning.trailer.capacity;
    if trailer.load.len() as u32 > capacity {
        return Err(format!("{} logs on the trailer, over its {capacity}", trailer.load.len()));
    }
    if let Some(pull) = trailer.winch {
        if !tractor.driven || pull.step >= world.tuning.trailer.winch_steps {
            return Err(format!("the winch pulls {pull:?}, driven {}", tractor.driven));
        }
        if !world.trunks.iter().any(|trunk| trunk.id == pull.piece) {
            return Err(format!("the winch pulls log {}, which is not lying", pull.piece));
        }
    }
    Ok(())
}
