//! A pasture for the cow (D121). Let go on ground that is closed in all round,
//! or closed in where it stands, by a gate shut or a last post set down, the
//! cow is unhitched: what it pulled stands where it is, and the cow ambles from
//! spot to spot with its head down at the grass. Its lead taken again hitches
//! the sled or the planter behind it.
//!
//! What is solid closes the ground in, whatever it is: fences and a shut gate
//! (D120), water, trees, buildings, the map's edge. `look` tells whether the
//! cow's ground is, twice a second and not every step. With the ground open
//! again it stands where it is and never walks out; only out of a gateway it
//! steps, so a gate is never held open by it for good.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::cow::{self, CowTuning, Point, body_at, facing_along, free, touch_at, toward};
use crate::trees::{GROUND_KIND, hash};
use crate::{Event, Facing, World, animals, clock, gate, rail, seasons, sound, town};

/// The cow loose in a pasture. Its trail is the one point it stands on.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Graze {
    /// Where the sled or the planter stands, the point the lead was let go at.
    pub sled: Point,
    /// Whether it lies along x.
    pub across: bool,
    /// Where the cow is walking, or None at rest.
    pub to: Option<Point>,
    /// The order of the axes it walks there by, as `cow::toward`.
    pub order: u8,
    /// Steps left at rest.
    pub rest: u32,
}

/// What a save keeps of a cow in a pasture.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Pastured {
    pub at: Point,
    pub facing: Facing,
    pub sled: Point,
    pub across: bool,
}

/// How many spots it thinks of at a time.
const TRIES: u32 = 16;

/// The cells the cow could walk to from `at`, the nearest by steps first, until
/// there are more than `most`: four ways over cells that are not solid, since
/// its feet pass no corner between two that are.
fn reached(map: &Map, at: Point, most: usize) -> Vec<Cell> {
    let (w, h) = (map.width(), map.height());
    let index = |cell: Cell| (cell.row * w + cell.col) as usize;
    let mut seen = vec![false; (w * h) as usize];
    let mut cells: Vec<Cell> = map.cell_at(vec2(at.0 as f32, at.1 as f32 - 1.0)).into_iter().collect();
    let mut next = 0;
    if let Some(&first) = cells.first() {
        seen[index(first)] = true;
    }
    while next < cells.len() && cells.len() <= most {
        let Cell { col, row, .. } = cells[next];
        next += 1;
        // The map's edge is a wall, though `is_solid` says no past it.
        let round = [
            (col > 0).then(|| Cell::new(col - 1, row)),
            (col + 1 < w).then(|| Cell::new(col + 1, row)),
            (row > 0).then(|| Cell::new(col, row - 1)),
            (row + 1 < h).then(|| Cell::new(col, row + 1)),
        ];
        for cell in round.into_iter().flatten() {
            if !seen[index(cell)] && !map.is_solid(cell) {
                seen[index(cell)] = true;
                cells.push(cell);
            }
        }
    }
    cells
}

/// The cells of the closed-in ground round `at`, the nearest by steps first, if
/// it is a pasture: no fewer than `pasture_least` and no more than
/// `pasture_most`, and none on the rail line, where the cow could hold a train.
pub fn enclosure(map: &Map, at: Point, tuning: &CowTuning) -> Option<Vec<Cell>> {
    let (least, most) = (tuning.pasture_least as usize, tuning.pasture_most as usize);
    let cells = reached(map, at, most);
    if cells.len() < least || cells.len() > most {
        return None;
    }
    let track = rail::track(map);
    (!cells.iter().any(|&cell| map.cell_rect(cell).overlaps(track))).then_some(cells)
}

/// Looks whether the cow stands on closed-in ground, for `Cow::shut_in`. One
/// ambling stops where it is once it does not, but in a gateway, which it is
/// not to hold open.
pub fn look(world: &mut World) {
    let Some(at) = world.cow.as_ref().map(|cow| cow.at()) else { return };
    let shut_in = enclosure(&world.map, at, &world.tuning.cow).is_some();
    let stops = !shut_in && !in_gateway(&world.map, at);
    let rested = rest(&world.tuning.cow, hash(world.clock.day, world.clock.tick));
    let Some(cow) = world.cow.as_mut() else { return };
    cow.shut_in = shut_in;
    if stops
        && let Some(graze) = cow.graze.as_mut().filter(|graze| graze.to.is_some())
    {
        (graze.to, graze.rest) = (None, rested);
        cow.walk = 0;
    }
}

/// Whether this step is one to look on.
pub fn looks(world: &World) -> bool {
    world.clock.tick.is_multiple_of(world.tuning.cow.look_steps.max(1))
}

/// Unhitches the cow, let go on closed-in ground: the sled or the planter stays
/// where it is. Not with a log on the sled, which waits to be led.
pub fn begin(world: &mut World, events: &mut Vec<Event>) {
    let tuning = &world.tuning.cow;
    let Some(cow) = world.cow.as_mut() else { return };
    if cow.led || cow.load.is_some() || cow.graze.is_some() {
        return;
    }
    let (sled, across) = (cow.sled(tuning), cow::sled_across(cow, tuning));
    let at = cow.at();
    (cow.trail, cow.place, cow.walk, cow.row) = (vec![at], 0, 0, None);
    cow.graze = Some(Graze { sled, across, to: None, order: 0, rest: tuning.graze_rest[0] / 4 });
    if !town::here(world) {
        let moo = sound::moo(&world.clock);
        events.push(Event::Grazes { moo, x: at.0 as f32, y: at.1 as f32 });
    }
}

/// The cow's part of a step while not led: closed in, it is unhitched and
/// grazes.
pub fn step(world: &mut World, events: &mut Vec<Event>) {
    let Some(cow) = world.cow.as_mut() else { return };
    if cow.graze.is_some() {
        amble(world);
        return;
    }
    cow.walk = 0;
    if looks(world) {
        look(world);
        if world.cow.as_ref().is_some_and(|cow| cow.shut_in) {
            begin(world, events);
        }
    }
}

/// What the cow keeps off as it ambles: felled wood, the vehicles and what they
/// tow, what it pulled, and the logger.
fn keep_off(world: &World) -> Vec<Rect> {
    let mut off: Vec<Rect> = world.trunks.iter().map(|trunk| trunk.rect(&world.map)).collect();
    off.extend(rail::vehicles(world));
    off.extend(world.cow.as_ref().map(|cow| cow.sled_rect(&world.tuning.cow)));
    // In town their feet are in the town's own pixels.
    if !town::here(world) {
        off.push(world.player.body.rect());
    }
    off
}

/// Whether the cow could stand with its feet at `at` and be on nothing of `off`.
fn clear(map: &Map, off: &[Rect], at: Point) -> bool {
    free(map, at) && !off.iter().any(|rect| rect.overlaps(touch_at(at)))
}

/// Whether the cow, at `at`, may take the pixel to `next`: onto nothing it keeps
/// off, but on over what it stands on already, wood it was let go on.
fn may_step(map: &Map, off: &[Rect], at: Point, next: Point) -> bool {
    free(map, next) && (clear(map, off, next) || !clear(map, off, at))
}

/// Whether the cow could amble from `at` to `to` by `order` and stand clear
/// there.
fn passes(map: &Map, off: &[Rect], at: Point, to: Point, order: u8) -> bool {
    let mut here = at;
    while here != to {
        let next = toward(here, to, order);
        if !may_step(map, off, here, next) {
            return false;
        }
        here = next;
    }
    clear(map, off, to)
}

/// Whether the cow's feet at `at` are in an open gate's way.
fn in_gateway(map: &Map, at: Point) -> bool {
    (map.cells_in(body_at(at)).iter()).any(|(_, kind)| gate::is_open_kind(kind))
}

/// Where the cow's feet are, standing in the middle of `cell`.
fn stand_in(map: &Map, cell: Cell) -> Point {
    let rect = map.cell_rect(cell);
    (rect.center().x as i32, rect.bottom() as i32)
}

/// The steps the cow stands at a spot, by `key`.
fn rest(tuning: &CowTuning, key: u32) -> u32 {
    let [from, to] = tuning.graze_rest;
    from + hash(key, 99) % (to.saturating_sub(from) + 1)
}

/// One step of the cow loose: at rest, or a pixel nearer its next spot every
/// `graze_walk_steps`. It waits for a logger who faces it near enough to take
/// its lead, but in a gateway it waits for no one.
fn amble(world: &mut World) {
    let Some(at) = world.cow.as_ref().map(|cow| cow.at()) else { return };
    let gateway = in_gateway(&world.map, at);
    let waits = !gateway && !town::here(world) && cow::faced(world);
    if !waits && gateway && looks(world) {
        step_off(world, at);
    }
    let walks = world.cow.as_ref().and_then(|cow| cow.graze.as_ref()).is_some_and(|graze| graze.to.is_some());
    if walks && looks(world) {
        look(world);
    }
    let key = hash(world.clock.day, world.clock.tick);
    let every = world.tuning.cow.graze_walk_steps.max(1);
    let rested = rest(&world.tuning.cow, key);
    let Some(cow) = world.cow.as_mut() else { return };
    let Some(graze) = cow.graze.as_mut() else { return };
    if waits {
        cow.walk = 0;
        return;
    }
    let Some(to) = graze.to else {
        cow.walk = 0;
        if graze.rest > 0 {
            graze.rest -= 1;
        } else {
            choose(world, at, key);
        }
        return;
    };
    let order = graze.order;
    cow.walk = cow.walk.saturating_add(1);
    if !cow.walk.is_multiple_of(every) {
        return;
    }
    let next = toward(at, to, order);
    let may = may_step(&world.map, &keep_off(world), at, next);
    let Some(cow) = world.cow.as_mut() else { return };
    if may {
        cow.trail = vec![next];
        cow.facing = facing_along(at, next, cow.facing);
    }
    if (!may || next == to)
        && let Some(graze) = cow.graze.as_mut()
    {
        (graze.to, graze.rest) = (None, rested);
        cow.walk = 0;
    }
}

/// Sends the cow at `at` to a spot of its pasture near it, by `key`, or leaves
/// it at rest a while longer: at night, with the ground open, or with no way to
/// any it thinks of. The first half of the spots it thinks of are on grass with
/// room for all of it, so it does not stand with its head through the fence.
fn choose(world: &mut World, at: Point, key: u32) {
    let tuning = &world.tuning.cow;
    let map = &world.map;
    let night = clock::now(world) == clock::Part::Night;
    let cells = if night { None } else { enclosure(map, at, tuning) };
    let off = keep_off(world);
    let found = cells.and_then(|cells| {
        let near = (cells.len() as u32).min(tuning.graze_near.max(1));
        (0..TRIES).find_map(|k| {
            let cell = cells[(hash(key, k) % near) as usize];
            let kind = map.kind(cell)?;
            let to = stand_in(map, cell);
            let order = (k % 3) as u8;
            let roomy = || {
                let (x, y) = (to.0 as f32, to.1 as f32);
                kind == GROUND_KIND && !map.blocks(Rect::new(x - 7.0, y - 6.0, 14.0, 6.0))
            };
            let good = to != at
                && animals::GROUND.contains(&kind)
                && !gate::is_open_kind(kind)
                && (k >= TRIES / 2 || roomy())
                && passes(map, &off, at, to, order);
            good.then_some((to, order))
        })
    });
    let rested = rest(tuning, key);
    let Some(graze) = world.cow.as_mut().and_then(|cow| cow.graze.as_mut()) else { return };
    match found {
        Some((to, order)) => (graze.to, graze.order) = (Some(to), order),
        None => graze.rest = rested,
    }
}

/// Sends the cow at `at`, at rest in a gateway, to the nearest cell out of it
/// that it can stand in, by day or night and with the ground open too, so the
/// gate can be shut.
fn step_off(world: &mut World, at: Point) {
    if world.cow.as_ref().and_then(|cow| cow.graze.as_ref()).is_none_or(|graze| graze.to.is_some()) {
        return;
    }
    let map = &world.map;
    let off = keep_off(world);
    let found = reached(map, at, world.tuning.cow.graze_near as usize).into_iter().find_map(|cell| {
        let kind = map.kind(cell)?;
        if !animals::GROUND.contains(&kind) || gate::is_open_kind(kind) {
            return None;
        }
        let to = stand_in(map, cell);
        (0..3).find(|&order| passes(map, &off, at, to, order)).map(|order| (to, order))
    });
    if let Some((to, order)) = found
        && let Some(graze) = world.cow.as_mut().and_then(|cow| cow.graze.as_mut())
    {
        (graze.to, graze.order) = (Some(to), order);
    }
}

/// Hitches what the cow pulled behind it again, its lead being taken: the trail
/// runs straight back from it as far as the ground is free and off the rails, up
/// to the sled's gap. With no room the sled begins under it and comes out behind
/// as it walks. Whether it was loose.
pub fn hitch_up(world: &mut World) -> bool {
    let track = rail::track(&world.map);
    let gap = world.tuning.cow.sled_gap as i32;
    let Some(cow) = world.cow.as_mut() else { return false };
    if cow.graze.take().is_none() {
        return false;
    }
    let (at, (dx, dy)) = (cow.at(), cow.facing.delta());
    let map = &world.map;
    let mut trail: Vec<Point> = (0..=gap)
        .map(|k| (at.0 - dx * k, at.1 - dy * k))
        .take_while(|&point| point == at || free(map, point) && !body_at(point).overlaps(track))
        .collect();
    trail.reverse();
    cow.place = trail.len() - 1;
    cow.trail = trail;
    true
}

/// What a save keeps of the cow in a pasture, if it is in one.
pub fn kept(world: &World) -> Option<Pastured> {
    let cow = world.cow.as_ref()?;
    let graze = cow.graze.as_ref()?;
    Some(Pastured { at: cow.at(), facing: cow.facing, sled: graze.sled, across: graze.across })
}

/// Puts a cow a save kept in its pasture back there, last in a load. In the
/// yard, where a load stands it, it stays if the ground is not closed in any
/// more, or a vehicle now stands on its spot or its sled's.
pub fn settle(world: &mut World, kept: Option<Pastured>) {
    let Some(kept) = kept else { return };
    let map = &world.map;
    let parked = rail::vehicles(world);
    let taken = |rect: Rect| parked.iter().any(|vehicle| vehicle.overlaps(rect));
    let sound = free(map, kept.at)
        && free(map, kept.sled)
        && !taken(touch_at(kept.at))
        && !taken(body_at(kept.sled))
        && enclosure(map, kept.at, &world.tuning.cow).is_some();
    let rest = world.tuning.cow.graze_rest[0];
    let Some(cow) = world.cow.as_mut().filter(|cow| sound && cow.load.is_none()) else { return };
    (cow.trail, cow.place, cow.facing, cow.shut_in) = (vec![kept.at], 0, kept.facing, true);
    cow.graze = Some(Graze { sled: kept.sled, across: kept.across, to: None, order: 0, rest });
}

/// The frame of the cow's sprite at rest in its pasture on step `time`: head down at the grass but for a look up now and then,
/// which from in front is chewing. None where it only stands: at night, in
/// winter and off the grass.
pub fn frame(world: &World, time: u64) -> Option<u32> {
    let cow = world.cow.as_ref().filter(|cow| cow.graze.is_some() && cow.walk == 0)?;
    let (x, y) = cow.at();
    let grass = world.map.cell_at(vec2(x as f32, y as f32 - 1.0)).and_then(|cell| world.map.kind(cell)) == Some(GROUND_KIND);
    if !grass || seasons::frozen(world) || clock::now(world) == clock::Part::Night {
        return None;
    }
    let first = if cow.facing == Facing::Up { 8 } else { 0 };
    let up = time % 300 < 50 || cow.facing == Facing::Down && !(time / 14).is_multiple_of(2);
    Some(if up { first } else { first + 7 })
}

/// A cow loose is not led, has no log and no row, stands on a trail of one
/// point, and what it pulled is on no solid cell. The ground need not be closed
/// in, since a gate may be open.
pub fn check(world: &World) -> Result<(), String> {
    let Some(cow) = &world.cow else { return Ok(()) };
    let Some(graze) = &cow.graze else { return Ok(()) };
    if cow.led || cow.load.is_some() || cow.row.is_some() {
        return Err("a cow led, loaded or planting while it grazes".to_string());
    }
    if cow.trail.len() != 1 {
        return Err(format!("a cow grazing with a trail of {}", cow.trail.len()));
    }
    if !free(&world.map, graze.sled) {
        return Err(format!("what the cow pulled stands at {:?}, where nothing can", graze.sled));
    }
    Ok(())
}
