//! A gate for a fence of posts (D120): `Good::Gate`, made at the bench and set
//! down two cells long, across or down, facing the logger as a good with a
//! front does. A tap of `a` on foot opens it or shuts it, and held it is lifted
//! as any good is; with full hands a fresh `a` does it at once. From a seat `a`
//! opens a shut gate right ahead, and shuts an open one while no arrow is held.
//!
//! Shut, its cells are the solid ones every decoration has. Open, they are
//! walkable kinds of their own, each looking like the ground it stands on, so
//! the logger, the cow, the vehicles and the animals pass, and nothing is
//! planted, raised or set down there. It is not shut on what stands in the
//! gateway or has yet to pass it (`refusal`); a trail already walked does not
//! hold it, and the jinker's, which its dolly may roll back along, is forgotten
//! behind it (`jinker::forget`).

use engine::prelude::*;
use serde::Serialize;

use crate::cow::{self, Hitch, Holds};
use crate::decor::{self, DECOR_SHADOW_TAG, DECOR_TAG, Decor, Ground};
use crate::{Event, Facing, Good, World, felling, fishing, grinding, haul, jinker, mower, planting, tractor, trailer, truck, truck_trailer};

/// The kinds under an open gate, by the ground they look like.
pub const OPEN_KINDS: [&str; 3] = ["gate_grass", "gate_dirt", "gate_gravel"];

/// How far ahead of a vehicle's footprint a gate is in reach, in pixels.
pub const SEAT_REACH: f32 = 8.0;

/// How far off an open gate is in reach on foot, in pixels. Nothing stops the
/// logger at one as a solid thing does, so `felling::REACH` is walked through in
/// a twentieth of a second.
pub const FOOT_REACH: i32 = 16;

/// How far north of its base the far post of a gate set down to the side
/// stands, which its leaf hangs on.
pub const FAR: f32 = 14.0;

/// Why a gate is not shut: what stands in the gateway, or has yet to pass it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(tag = "by", rename_all = "snake_case")]
pub enum Refusal {
    /// Felled trunk or piece `trunk` lies in it.
    Trunk { trunk: u32 },
    /// The cow, or the way it has yet to walk to the logger.
    Cow,
    /// The cow's sled or planter alone, the cow clear of it.
    Hitch { hitch: Hitch },
    /// The truck, the tractor, a mower or a trailer.
    Vehicle,
    /// An animal.
    Animal,
}

impl Refusal {
    /// What the hint bar says of it.
    pub fn hint(self) -> &'static str {
        match self {
            Refusal::Trunk { .. } => "wood in the way",
            Refusal::Cow => "cow in the way",
            Refusal::Hitch { hitch: Hitch::Sled } => "sled in the way",
            Refusal::Hitch { hitch: Hitch::Planter } => "planter in the way",
            Refusal::Vehicle => "vehicle in the way",
            Refusal::Animal => "animal in the way",
        }
    }
}

/// The kind of an open gate's cell on `ground`.
pub fn open_kind(ground: Ground) -> &'static str {
    match ground {
        Ground::Grass => OPEN_KINDS[0],
        Ground::Dirt => OPEN_KINDS[1],
        Ground::Gravel => OPEN_KINDS[2],
    }
}

/// Whether a cell of `kind` is under an open gate.
pub fn is_open_kind(kind: &str) -> bool {
    OPEN_KINDS.contains(&kind)
}

/// The index of the shut gate in front of the logger on foot, if that is what
/// they face.
pub fn faced_shut(world: &World) -> Option<usize> {
    decor::faced(world).filter(|&index| world.yard.placed[index].good == Good::Gate)
}

/// Whether the logger's feet are in a gateway.
pub fn in_gateway(world: &World) -> bool {
    world.map.cells_in(world.player.body.rect()).iter().any(|(_, kind)| is_open_kind(kind))
}

/// The index of the open gate in reach in front of the logger on foot, as near
/// as a shut one is, if it is nearer than any standing decoration
/// (`decor::target`). None while they stand in a gateway.
pub fn faced_open(world: &World) -> Option<usize> {
    let cell = decor::target(world)?;
    world.map.kind(cell).filter(|kind| is_open_kind(kind))?;
    decor::at(world, cell)
}

/// The index of the open gate the logger on foot walks up to, no more than
/// `FOOT_REACH` off, if it is the first thing in their way: with the end of the
/// fence as near, the nearer the middle of their feet. What has `a` before it is
/// `farther`'s to say.
pub(crate) fn beyond(world: &World) -> Option<usize> {
    if !decor::about(world) || in_gateway(world) {
        return None;
    }
    let (map, player) = (&world.map, &world.player);
    let nearest = |depth: i32, wanted: &dyn Fn(&str) -> bool| {
        felling::nearest_in(map, felling::reach_to(player, depth), player.body.center(), player.facing, wanted)
    };
    nearest(FOOT_REACH, &is_open_kind)?;
    let met = |&depth: &i32| {
        let cells = map.cells_in(felling::reach_to(player, depth));
        cells.iter().any(|&(cell, kind)| map.is_solid(cell) || is_open_kind(kind))
    };
    let depth = (1..=FOOT_REACH).find(met)?;
    let cell = nearest(depth, &|kind| decor::SOLID_KINDS.contains(&kind) || is_open_kind(kind))?;
    map.kind(cell).filter(|kind| is_open_kind(kind))?;
    decor::at(world, cell)
}

/// The index of the open gate in reach that a fresh `a` shuts before anything
/// else it does, as it opened it: with its gateway clear and no cow ahead to
/// lead.
pub fn ready(world: &World) -> Option<usize> {
    faced_open(world).filter(|&index| !cow::ahead(world) && refusal(world, index).is_none())
}

/// The index of the open gate a fresh `a` is for only when nothing else wants
/// it: one in reach but not `ready`, or one `farther` off.
pub fn later(world: &World) -> Option<usize> {
    faced_open(world).filter(|_| !felling::wanted(world)).or_else(|| farther(world))
}

/// The index of the open gate `beyond` reach, if nothing nearer has a fresh `a`:
/// with full hands a path to add to the armful, and with empty hands whatever is
/// at hand and, unless the gate is the very next cell, water to cast in, a path
/// to lift or ground that takes a sapling.
fn farther(world: &World) -> Option<usize> {
    let index = beyond(world)?;
    if haul::hands_full(world) {
        return (!decor::can_add(world)).then_some(index);
    }
    let next = planting::ahead(&world.player, &world.map).and_then(|cell| world.map.kind(cell)).is_some_and(is_open_kind);
    let lies = || {
        fishing::spot(world).is_some()
            || decor::faced_flat(world).is_some()
            || planting::spot(world).is_some_and(|spot| spot.refused.is_none())
    };
    let nearer = felling::wanted(world)
        || planting::chop_target(world).is_some()
        || grinding::target(world).is_some()
        || !next && lies();
    (!nearer).then_some(index)
}

/// The index of the gate in front of the logger on foot, shut or open.
pub fn at_hand(world: &World) -> Option<usize> {
    faced_shut(world).or_else(|| faced_open(world)).or_else(|| farther(world))
}

/// The footprint of the vehicle the logger drives at home and the way it
/// faces.
fn seat(world: &World) -> Option<(Rect, Facing)> {
    if let Some(truck) = truck::driven(world) {
        return truck.errand.is_none().then(|| (truck.rect(), truck.facing));
    }
    if let Some(tractor) = tractor::driven(world) {
        return Some((tractor.rect(), tractor.facing));
    }
    let riding = world.mowers.riding.filter(|riding| riding.driven)?;
    Some((riding.rect(), riding.facing))
}

/// Of the gates that stand `open` or shut, the index of the one right ahead of
/// the vehicle driven, nearest its middle across the way it faces.
fn ahead(world: &World, open: bool) -> Option<usize> {
    let (rect, facing) = seat(world)?;
    let reach = match facing {
        Facing::Up => Rect::new(rect.x, rect.y - SEAT_REACH, rect.w, SEAT_REACH),
        Facing::Down => Rect::new(rect.x, rect.bottom(), rect.w, SEAT_REACH),
        Facing::Left => Rect::new(rect.x - SEAT_REACH, rect.y, SEAT_REACH, rect.h),
        Facing::Right => Rect::new(rect.right(), rect.y, SEAT_REACH, rect.h),
    };
    let off = |gate: Rect| {
        let (gate, middle) = (gate.center(), rect.center());
        if facing.is_across() { (gate.y - middle.y).abs() } else { (gate.x - middle.x).abs() }
    };
    (world.yard.placed.iter().enumerate())
        .filter(|(_, decor)| decor.good == Good::Gate && decor.open == open)
        .map(|(index, decor)| (index, decor.rect(&world.map)))
        .filter(|(_, gate)| gate.overlaps(reach) && !gate.overlaps(rect))
        .min_by(|a, b| off(a.1).total_cmp(&off(b.1)))
        .map(|(index, _)| index)
}

/// The index of the shut gate a fresh `a` opens from the seat, if any.
pub fn shut_ahead(world: &World) -> Option<usize> {
    ahead(world, false)
}

/// The index of the open gate a fresh `a` shuts from the seat, if nothing else
/// wants `a`: only while no arrow of `input` is held, so driving through one
/// offers nothing, and only with the gateway clear.
pub fn open_ahead(world: &World, input: &Input) -> Option<usize> {
    if input.left || input.right || input.up || input.down {
        return None;
    }
    ahead(world, true).filter(|&index| refusal(world, index).is_none())
}

/// Why gate `index` may not be shut, if it may not. Only what truly stands in
/// the gateway counts, and what a trailer or the cow has yet to walk over.
pub fn refusal(world: &World, index: usize) -> Option<Refusal> {
    let map = &world.map;
    let cells = world.yard.placed[index].cells();
    if let Some(trunk) = (world.trunks.iter()).find(|trunk| trunk.cells(map).iter().any(|cell| cells.contains(cell))) {
        return Some(Refusal::Trunk { trunk: trunk.id });
    }
    match cow::holds(world, &cells) {
        Some(Holds::Cow) => return Some(Refusal::Cow),
        Some(Holds::Hitch(hitch)) => return Some(Refusal::Hitch { hitch }),
        None => {}
    }
    let parked = truck::in_the_way(world, &cells)
        .or_else(|| tractor::in_the_way(world, &cells))
        .or_else(|| mower::in_the_way(world, &cells));
    let towed = |&cell: &Cell| {
        trailer::on_trail(world, cell) || jinker::on_trail(world, cell) || truck_trailer::on_trail(world, cell)
    };
    if parked.is_some() || cells.iter().any(towed) {
        return Some(Refusal::Vehicle);
    }
    let rects: Vec<Rect> = cells.iter().map(|&cell| map.cell_rect(cell)).collect();
    decor::animal_on(world, &rects).then_some(Refusal::Animal)
}

/// Opens gate `index`, or shuts it, unless something is in the gateway. Shut,
/// the jinker's trail back through it is forgotten.
pub fn toggle(world: &mut World, index: usize, events: &mut Vec<Event>) {
    let id = world.yard.placed[index].id;
    if world.yard.placed[index].open
        && let Some(why) = refusal(world, index)
    {
        events.push(Event::GateRefused { decor: id, why });
        return;
    }
    let gate = &mut world.yard.placed[index];
    gate.open = !gate.open;
    let (open, cells) = (gate.open, gate.cells());
    for (&cell, kind) in cells.iter().zip(gate.kinds()) {
        world.map.set(cell, kind);
    }
    // The hint bar names letting go of the cow by it at once (D121).
    crate::pasture::look(world);
    if open {
        events.push(Event::GateOpened { decor: id });
        return;
    }
    jinker::forget(world);
    events.push(Event::GateShut { decor: id });
}

/// The swung leaf of an open gate: its sprite, where its origin goes from the
/// gate's base, and whether it is flipped. Lying across, it is swung back
/// behind the fence, off the post it hangs on; set down to the side, it stands
/// out from the far post, which is drawn with it.
fn leaf(decor: &Decor) -> Option<(&'static str, Vec2, bool)> {
    if decor.good != Good::Gate || !decor.open {
        return None;
    }
    Some(match decor.facing {
        Facing::Down => ("gate_leaf", Vec2::ZERO, false),
        Facing::Up => ("gate_leaf", vec2(16.0, 0.0), true),
        Facing::Right => ("gate_leaf_side", vec2(0.0, -FAR), false),
        Facing::Left => ("gate_leaf_side", vec2(8.0, -FAR), true),
    })
}

/// The y the swung leaf is sorted by among the figures: behind the fence of a
/// gate lying across; at the far post of one set down to the side, so what
/// passes is in front of that post and behind the near one.
pub fn leaf_foot(map: &Map, decor: &Decor) -> Option<i32> {
    let (_, at, _) = leaf(decor)?;
    let base = decor::base(map, decor).y as i32;
    Some(if at.y == 0.0 { base - 1 } else { base + at.y as i32 })
}

/// The swung leaf, among the figures.
pub fn draw_leaf(world: &World, index: usize, d: &mut DrawList) {
    let decor = &world.yard.placed[index];
    let Some((name, at, flip)) = leaf(decor) else { return };
    d.sprite(name, decor::base(&world.map, decor) + at).flip_x(flip).tag(DECOR_TAG, decor.id);
}

/// The swung leaf's shadow, with the others.
pub fn draw_leaf_shadow(world: &World, decor: &Decor, d: &mut DrawList) {
    let Some((name, at, flip)) = leaf(decor) else { return };
    d.sprite(name, decor::base(&world.map, decor) + at + decor::SHADOW)
        .flip_x(flip)
        .blend(Blend::Darker)
        .tag(DECOR_SHADOW_TAG, decor.id);
}

/// The rails that join a gate to the fence posts in line with it: at both ends
/// of one lying across, and below one set down to the side, whose far post the
/// posts above it meet.
pub fn draw_rails(world: &World, index: usize, d: &mut DrawList) {
    let decor = &world.yard.placed[index];
    if decor.good != Good::Gate {
        return;
    }
    let base = decor::base(&world.map, decor);
    let Cell { col, row, .. } = decor.cell;
    if decor.facing.is_across() {
        if decor::posts_in(world, Cell::new(col, row + 1)) {
            d.sprite("fence_rail_down", base).tag(DECOR_TAG, decor.id);
        }
        return;
    }
    if col > 0 && decor::posts_in(world, Cell::new(col - 1, row)) {
        d.sprite("gate_rail", base - vec2(3.0, 0.0)).tag(DECOR_TAG, decor.id);
    }
    if decor::posts_in(world, Cell::new(col + 2, row)) {
        d.sprite("gate_rail", base + vec2(16.0, 0.0)).tag(DECOR_TAG, decor.id);
    }
}
