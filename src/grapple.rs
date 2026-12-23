//! The grapple (D60), one of the tractor's attachments, sold at the garage
//! once the tractor is owned and kept in the barn, on either end (D64). From
//! the seat, a fresh press of its end's key at a log lying beyond that end,
//! `REACH` deep, takes it in the grapple's jaws, any log, whole trunks too,
//! with no limit to its weight. The tractor drives with it held out, raised,
//! colliding with nothing as a piece carried by hand does. Another fresh press
//! lets it go: into stock in the drop zone, as the logger delivers; onto the
//! truck's bed with the truck in reach, a piece no longer than the bed
//! (`bed_half_meters`), up to its capacity; or else down on the ground beyond
//! the end, the way it faces, where a ghost shows it will lie, refused where a
//! put-down would be. While it holds a log, the grapple is not swapped off.
//!
//! At the saw shed's beam rack, its jaws empty, a fresh press takes an oak
//! beam off it (D87). A beam held goes only onto the truck's bed, a load of
//! goods for the general store, or back onto the rack with room on it.

use engine::prelude::*;

use crate::felling::{BLOCKED_COLOR, CLEAR_COLOR};
use crate::tractor::{self, Attachment, Button, End, Tractor};
use crate::wood::{Piece, Trunk};
use crate::{Event, World, cow, haul, warehouse};

/// The tags of the log in the jaws, by the piece's id, and of the ghost of
/// where it would lie set down.
pub const HELD_TAG: &str = "grapple_load";
pub const GHOST_TAG: &str = "grapple_ghost";

/// How far in front of the footprint a log is in the grapple's reach, in
/// pixels.
pub const REACH: i32 = 8;

/// How far above the ground a log in the jaws is drawn.
pub const LIFT: f32 = 6.0;

/// What a fresh press of its key would do with the grapple.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Offer {
    /// Take the log at this index in `trunks` in the jaws.
    Grip(usize),
    /// Put the log held into stock, in the drop zone.
    Stock,
    /// Put the log held on the rail station's flatcar, in its loading zone
    /// (D66).
    Car,
    /// Put the log held into the mill's chute, in its loading zone (D77).
    Mill,
    /// Put the log held on the cabin's pile, in its zone (D79).
    Cabin,
    /// Put the log held in a kiln, in its zone (D86).
    Kiln,
    /// Put the log held on the truck's bed, the truck in reach.
    Truck,
    /// Set the log held down beyond the grapple's end.
    SetDown,
    /// Take an oak beam off the saw shed's rack, the jaws empty, or lay the
    /// beam held back on it (D87).
    Rack,
}

/// Whether the tractor is driven with the grapple on.
pub fn on(world: &World) -> bool {
    tractor::working(world, Attachment::Grapple)
}

/// The box beyond the tractor's `end` the grapple reaches.
pub fn reach(tractor: &Tractor, end: End) -> Rect {
    tractor::edge(tractor, end, REACH)
}

/// The end the grapple is on, if it is.
pub fn end(tractor: &Tractor) -> Option<End> {
    tractor.end_of(Attachment::Grapple)
}

/// The log the grapple holds, if any.
pub fn held(world: &World) -> Option<&Piece> {
    world.tractor.as_ref()?.jaws.as_ref()
}

/// The index of the log lying in the grapple's reach, if any, its jaws empty:
/// the one nearest the tip of its end, ties to the first.
pub fn target(world: &World) -> Option<usize> {
    let tractor = tractor::driven(world)?;
    let end = end(tractor)?;
    if tractor.jaws.is_some() {
        return None;
    }
    let (near, nose) = (reach(tractor, end), tractor::tip(tractor, end));
    let mut best: Option<(f32, usize)> = None;
    for (index, trunk) in world.trunks.iter().enumerate() {
        let rect = trunk.rect(&world.map);
        if !rect.overlaps(near) {
            continue;
        }
        let nearest = vec2(nose.x.clamp(rect.x, rect.right()), nose.y.clamp(rect.y, rect.bottom()));
        let off = (nearest - nose).length();
        if best.is_none_or(|(least, _)| off < least) {
            best = Some((off, index));
        }
    }
    best.map(|(_, index)| index)
}

/// Whether the truck stands in the grapple's reach.
pub fn truck_at(world: &World) -> bool {
    let (Some(tractor), Some(truck)) = (&world.tractor, &world.truck) else { return false };
    end(tractor).is_some_and(|end| truck.rect().overlaps(reach(tractor, end)))
}

/// Whether the saw shed's beam rack stands in the grapple's reach (D87).
pub fn rack_at(world: &World) -> bool {
    let Some(tractor) = &world.tractor else { return false };
    crate::shed::built(world) && end(tractor).is_some_and(|end| crate::shed::rack_rect(world).overlaps(reach(tractor, end)))
}

/// What a fresh press of its key would do now, driving with the grapple on.
pub fn offer(world: &World) -> Option<Offer> {
    if !on(world) {
        return None;
    }
    if held(world).is_none() {
        let rack = rack_at(world) && crate::shed::beams(world) > 0;
        return target(world).map(Offer::Grip).or(rack.then_some(Offer::Rack));
    }
    // A beam goes on the truck or back on the rack, nowhere else (D87).
    if held(world).is_some_and(crate::shed::is_beam) {
        return if truck_at(world) {
            Some(Offer::Truck)
        } else if rack_at(world) {
            Some(Offer::Rack)
        } else {
            None
        };
    }
    Some(if crate::station::in_zone(world) {
        Offer::Car
    } else if crate::mill::in_zone(world) {
        Offer::Mill
    } else if crate::cabin::in_zone(world) {
        Offer::Cabin
    } else if crate::kiln::in_zone(world) {
        Offer::Kiln
    } else if warehouse::in_zone(world) {
        Offer::Stock
    } else if truck_at(world) {
        Offer::Truck
    } else {
        Offer::SetDown
    })
}

/// Where the log held would lie, set down now: from the edge of the cell
/// under the tip of the grapple's end, the way that end faces.
pub fn drop_spot(world: &World) -> Option<Trunk> {
    if offer(world) != Some(Offer::SetDown) {
        return None;
    }
    let tractor = world.tractor.as_ref()?;
    let end = end(tractor)?;
    let base = world.map.cell_at(tractor::tip(tractor, end))?;
    Some(tractor.jaws.as_ref()?.lying(base, tractor.toward(end)))
}

/// The grapple's part of a step in the tractor, after `b` and the barn's
/// swap, with the key of its end: a fresh press does what `offer` says.
/// Returns whether the tractor stands still this step.
pub fn drive(world: &mut World, key: Button, events: &mut Vec<Event>) -> bool {
    if !key.fresh {
        return false;
    }
    match offer(world) {
        Some(Offer::Grip(index)) => grip(world, index, events),
        Some(Offer::Stock) => stock(world, events),
        Some(Offer::Car) => {
            let mut held: Vec<Piece> = world.tractor.as_mut().and_then(|tractor| tractor.jaws.take()).into_iter().collect();
            crate::station::take(world, &mut held, events);
            if let Some(tractor) = world.tractor.as_mut() {
                tractor.jaws = held.pop();
            }
        }
        Some(Offer::Mill) => {
            let mut held: Vec<Piece> = world.tractor.as_mut().and_then(|tractor| tractor.jaws.take()).into_iter().collect();
            crate::mill::take(world, &mut held, events);
            if let Some(tractor) = world.tractor.as_mut() {
                tractor.jaws = held.pop();
            }
        }
        Some(Offer::Cabin) => {
            let mut held: Vec<Piece> = world.tractor.as_mut().and_then(|tractor| tractor.jaws.take()).into_iter().collect();
            crate::cabin::take(world, &mut held, events);
            if let Some(tractor) = world.tractor.as_mut() {
                tractor.jaws = held.pop();
            }
        }
        Some(Offer::Kiln) => {
            let mut held: Vec<Piece> = world.tractor.as_mut().and_then(|tractor| tractor.jaws.take()).into_iter().collect();
            crate::kiln::take(world, &mut held, events);
            if let Some(tractor) = world.tractor.as_mut() {
                tractor.jaws = held.pop();
            }
        }
        Some(Offer::Truck) => load_truck(world, events),
        Some(Offer::SetDown) => set_down(world, events),
        Some(Offer::Rack) => rack(world, events),
        None => return false,
    }
    true
}

/// Takes the log at `index` in the jaws.
fn grip(world: &mut World, index: usize, events: &mut Vec<Event>) {
    // Nothing but the jinker moves a giant's log (D87).
    if crate::wood::too_big(&world.trunks[index]) {
        let id = world.trunks[index].id;
        events.push(Event::GiantRefused { id, why: crate::giants::Refusal::Jinker });
        return;
    }
    let trunk = world.trunks.remove(index);
    events.push(Event::Grappled { piece: trunk.id });
    if let Some(tractor) = world.tractor.as_mut() {
        tractor.jaws = Some(Piece::of(&trunk));
    }
}

/// Puts the log held into stock, or refuses it when it has no room for it.
fn stock(world: &mut World, events: &mut Vec<Event>) {
    let Some((id, half_meters)) = held(world).map(|piece| (piece.id, piece.half_meters)) else { return };
    if !warehouse::fits(world, half_meters) {
        events.push(Event::StockFull { piece: id });
        return;
    }
    let Some(piece) = world.tractor.as_mut().and_then(|tractor| tractor.jaws.take()) else { return };
    world.stock.push(piece);
    events.push(Event::Delivered { piece: id, stock: world.stock.len() as u32 });
}

/// Takes a beam off the rack in the jaws, or lays the beam held back on it,
/// refused with the rack full (D87).
fn rack(world: &mut World, events: &mut Vec<Event>) {
    let held = world.tractor.as_ref().and_then(|tractor| tractor.jaws.clone());
    match held {
        None => {
            if crate::shed::beams(world) == 0 {
                return;
            }
            let id = world.ids.next_id();
            let (Some(shed), Some(tractor)) = (world.shed.as_mut(), world.tractor.as_mut()) else { return };
            shed.beams -= 1;
            tractor.jaws = Some(crate::shed::beam_piece(id));
            events.push(Event::BeamGrappled { rack: shed.beams });
        }
        Some(_) => {
            if crate::shed::beams(world) >= crate::shed::RACK {
                events.push(Event::SawRefused {
                    log: 0,
                    why: crate::shed::Refusal::RackFull,
                });
                return;
            }
            let (Some(shed), Some(tractor)) = (world.shed.as_mut(), world.tractor.as_mut()) else { return };
            tractor.jaws = None;
            shed.beams += 1;
            events.push(Event::BeamRacked { rack: shed.beams });
        }
    }
}

/// Puts the log held on the truck's bed, or refuses one longer than the bed,
/// or a full bed. A beam goes on as a load of goods, for the general store
/// (D87).
fn load_truck(world: &mut World, events: &mut Vec<Event>) {
    let Some(piece) = held(world).cloned() else { return };
    if crate::shed::is_beam(&piece) {
        if crate::truck::full(world) {
            events.push(Event::BedFull { good: crate::Good::Beam });
            return;
        }
        let (Some(truck), Some(tractor)) = (world.truck.as_mut(), world.tractor.as_mut()) else { return };
        tractor.jaws = None;
        truck.goods.push(crate::Armful {
            good: crate::Good::Beam,
            count: 1,
        });
        events.push(Event::GoodsLoaded {
            good: crate::Good::Beam,
            count: 1,
            load: crate::truck::loads(truck),
        });
        return;
    }
    let longest = world.tuning.truck.bed_half_meters;
    if piece.half_meters > longest {
        events.push(Event::BedTooShort { piece: piece.id, half_meters: piece.half_meters });
        return;
    }
    if crate::truck::full(world) {
        events.push(Event::TruckFull { piece: piece.id });
        return;
    }
    let (Some(truck), Some(tractor)) = (world.truck.as_mut(), world.tractor.as_mut()) else { return };
    tractor.jaws = None;
    truck.load.push(piece.clone());
    events.push(Event::TruckLoaded { piece: piece.id, load: crate::truck::loads(truck) });
}

/// Sets the log held down at `drop_spot`, or refuses where it is blocked.
fn set_down(world: &mut World, events: &mut Vec<Event>) {
    let Some(trunk) = drop_spot(world) else { return };
    if haul::put_blocker(world, &trunk).is_some() {
        events.push(Event::PutDownRefused { trunk: trunk.id });
        return;
    }
    events.push(Event::PutDown { trunk: trunk.id });
    world.trunks.push(trunk);
    if let Some(tractor) = world.tractor.as_mut() {
        tractor.jaws = None;
    }
}

/// The log in the jaws, raised `LIFT` off the ground, lying from the tip of
/// the grapple's end out beyond it the way it faces: drawn with the tractor.
pub fn draw_held(tractor: &Tractor, d: &mut DrawList) {
    let (Some(piece), Some(end)) = (&tractor.jaws, end(tractor)) else { return };
    let (dx, dy) = tractor.toward(end).delta();
    let butt = tractor::tip(tractor, end) - vec2(0.0, LIFT);
    cow::draw_log(butt, vec2(dx as f32, dy as f32), piece, (HELD_TAG, piece.id), d);
}

/// The ghost of where the log held would lie set down, on the ground.
pub fn draw_ground(world: &World, d: &mut DrawList) {
    let Some(trunk) = drop_spot(world) else { return };
    d.rect(trunk.rect(&world.map), Color::WHITE)
        .blend(Blend::Lighter)
        .tag(GHOST_TAG, trunk.id);
}

/// That ghost's outline, cream, or barn red where it is blocked: over the
/// figures.
pub fn draw_over(world: &World, d: &mut DrawList) {
    let Some(trunk) = drop_spot(world) else { return };
    let color = if haul::put_blocker(world, &trunk).is_some() { BLOCKED_COLOR } else { CLEAR_COLOR };
    crate::marks::ghost(world, trunk.rect(&world.map), color, None, (GHOST_TAG, trunk.id), d);
}
