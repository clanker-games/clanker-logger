//! The log deck (D74): where the logs the rail station ships come home. It is a
//! patch of packed dirt beside the track, west of it and just north of the
//! homestead's crossing, `AREA` from the crossing's northern signal, cleared
//! when the station is bought: the map's pines on it are taken away, ids and
//! all kept, with their stumps, and its grass turns to dirt. A northbound
//! train with logs on its last car stops with that car beside the deck,
//! waits the station's `wait`, and lays them on it, each in a lane running
//! north and south, the lane nearest the rails first, from the road up; then
//! they lie there as any log does, to be carried, sledded, winched, gripped
//! or loaded onto the truck. The deck holds `deck` logs at most, counting
//! every log lying on it; a train takes from the station's car only as many
//! as the deck has room for, and none, passing it by, when it has none. A log
//! that no longer fits when the train comes, something left on the deck in
//! the meantime, sells as scrap.

use std::collections::BTreeSet;

use engine::prelude::*;

use crate::wood::{Piece, RAIL_KINDS, Trunk};
use crate::{Event, Facing, World, rail, town};

/// The deck's box in cells, `((dc, dr), (w, h))` from the crossing's northern
/// signal: west of the ballast, its bottom row along the road's.
pub const AREA: ((i32, i32), (u32, u32)) = ((-17, -13), (16, 14));

/// The ground the deck is laid with.
pub const DECK_KIND: &str = "dirt";
/// The ground the deck's grass turns from.
pub const GRASS_KIND: &str = crate::trees::GROUND_KIND;

/// The tag of the deck's outline.
pub const DECK_TAG: &str = "log_deck";

/// The crossing's northern signal, from which the deck is laid out.
fn signal(map: &Map) -> Option<Cell> {
    map.spawns_of(rail::SIGNAL_SPAWN).min_by_key(|cell| (cell.row, cell.col))
}

/// The deck's cells, in reading order; none on a map without the crossing.
pub fn cells(map: &Map) -> Vec<Cell> {
    let Some(signal) = signal(map) else { return Vec::new() };
    let ((dc, dr), (w, h)) = AREA;
    let (col, row) = ((signal.col as i32 + dc) as u32, (signal.row as i32 + dr) as u32);
    (row..row + h).flat_map(|row| (col..col + w).map(move |col| Cell::new(col, row))).collect()
}

/// The deck's box in the world.
pub fn rect(map: &Map) -> Rect {
    let cells = cells(map);
    let (Some(first), Some(last)) = (cells.first(), cells.last()) else { return Rect::new(0.0, 0.0, 0.0, 0.0) };
    let (first, last) = (map.cell_rect(*first), map.cell_rect(*last));
    Rect::new(first.x, first.y, last.right() - first.x, last.bottom() - first.y)
}

/// Whether the deck is there: the station bought.
pub fn laid(world: &World) -> bool {
    world.station.is_some()
}

/// Lays the deck: every tree on it taken away and its trunk's cell made
/// ground, the stumps there cleared, a sapling planted there dug up and back
/// in hand, and its grass turned to dirt. What else stands there (a good set
/// down) stays, and the logs lie round it.
pub fn lay(world: &mut World) {
    let cells = cells(&world.map);
    clear(world, &cells);
}

/// Clears `cells` for a deck or a yard, as `lay` does: their trees and stumps
/// taken away, a sapling there back in hand, their grass made dirt, and an
/// animal moved off. The mill's yard and the boom's landing and road (D77)
/// are cleared so too.
pub fn clear(world: &mut World, cells: &[Cell]) {
    let on: BTreeSet<Cell> = cells.iter().copied().collect();
    world.trees.retain(|tree| !on.contains(&tree.trunk));
    world.stumps.retain(|stump| !on.contains(&stump.cell));
    let (out, kept): (Vec<_>, Vec<_>) =
        world.planted.drain(..).partition(|young| young.cells().iter().any(|cell| on.contains(cell)));
    world.planted = kept;
    for young in &out {
        crate::planting::back_in_hand(world, young);
    }
    for &cell in cells {
        let cleared = [GRASS_KIND, crate::trees::TRUNK_KIND, crate::planting::SAPLING_KIND];
        if world.map.kind(cell).is_some_and(|kind| cleared.contains(&kind)) {
            world.map.set(cell, DECK_KIND);
        }
    }
    crate::barn::move_animals(world);
}

/// The logs lying on the deck: every trunk with a cell on it.
pub fn logs(world: &World) -> usize {
    let on: BTreeSet<Cell> = cells(&world.map).into_iter().collect();
    (world.trunks.iter()).filter(|trunk| trunk.cells(&world.map).iter().any(|cell| on.contains(cell))).count()
}

/// The most logs the deck holds.
pub fn capacity(world: &World) -> u32 {
    world.tuning.station.deck
}

/// The deck's cells a log may not lie on now: solid, the rails', under a
/// log already, or under a vehicle.
fn taken(world: &World) -> BTreeSet<Cell> {
    let map = &world.map;
    let mut taken: BTreeSet<Cell> = BTreeSet::new();
    for cell in cells(map) {
        let blocked = map.is_solid(cell)
            || map.kind(cell).is_none_or(|kind| RAIL_KINDS.contains(&kind))
            || crate::truck::in_the_way(world, &[cell]).is_some()
            || crate::truck_trailer::in_the_way(world, &[cell]).is_some()
            || crate::tractor::in_the_way(world, &[cell]).is_some()
            || crate::trailer::in_the_way(world, &[cell]).is_some()
            || crate::jinker::in_the_way(world, &[cell]).is_some();
        if blocked {
            taken.insert(cell);
        }
    }
    taken.extend(world.trunks.iter().flat_map(|trunk| trunk.cells(map)));
    taken
}

/// Where `pieces` would lie on the deck now, in turn, as many of them from
/// the first as fit: each in the first lane from the rails with room for it,
/// as low in it, toward the road, as it goes, up to the deck's capacity.
pub fn spots(world: &World, pieces: &[Piece]) -> Vec<Trunk> {
    if !laid(world) || town::here(world) {
        return Vec::new();
    }
    let map = &world.map;
    let deck = cells(map);
    let (Some(first), Some(last)) = (deck.first().copied(), deck.last().copied()) else { return Vec::new() };
    let on: BTreeSet<Cell> = deck.iter().copied().collect();
    let mut taken = taken(world);
    let room = capacity(world).saturating_sub(logs(world) as u32) as usize;
    let mut placed = Vec::new();
    for piece in pieces.iter().take(room) {
        let spot = (first.col..=last.col).rev().find_map(|col| {
            (first.row - 1..last.row).rev().find_map(|row| {
                let trunk = piece.lying(Cell::new(col, row), Facing::Down);
                let cells = trunk.cells(map);
                let fits = cells.len() as u32
                    == crate::wood::span_cell_count(map, trunk.toward, trunk.offset, trunk.half_meters)
                    && cells.iter().all(|cell| on.contains(cell) && !taken.contains(cell));
                fits.then_some(trunk)
            })
        });
        let Some(trunk) = spot else { break };
        taken.extend(trunk.cells(map));
        placed.push(trunk);
    }
    placed
}

/// How many of `pieces`, from the first, the deck has room for now.
pub fn room_for(world: &World, pieces: &[Piece]) -> usize {
    spots(world, pieces).len()
}

/// The y the nose of a northbound train stops at to lay its logs on the deck:
/// its last car beside the deck's middle.
pub fn stop_nose(world: &World) -> Option<i32> {
    if !laid(world) {
        return None;
    }
    let deck = rect(&world.map);
    let len = world.tuning.rail.length();
    Some((deck.center().y - (len - rail::CAR_LEN / 2) as f32).round() as i32)
}

/// Lays `cargo` on the deck, as much as fits, and sells the rest as scrap.
pub fn unload(world: &mut World, cargo: Vec<Piece>, events: &mut Vec<Event>) {
    if cargo.is_empty() {
        return;
    }
    let pieces = cargo.len() as u32;
    let spots = spots(world, &cargo);
    let laid = spots.len();
    world.trunks.extend(spots);
    let left = &cargo[laid..];
    let scrapped = left.len() as u32;
    let pay: u32 = left.iter().map(|piece| world.tuning.orders.scrap(piece.species, piece.half_meters)).sum();
    world.money = world.money.saturating_add(pay);
    events.push(Event::ShipmentIn {
        pieces,
        deck: logs(world) as u32,
        scrapped,
        pay,
        money: world.money,
    });
}

/// Whether the middle of the logger's feet is on the deck, at home.
pub fn on_deck(world: &World) -> bool {
    laid(world) && !town::here(world) && rect(&world.map).contains(world.player.body.rect().center())
}

/// The deck's outline on the ground, once laid.
pub fn draw_ground(world: &World, d: &mut DrawList) {
    if !laid(world) || town::here(world) {
        return;
    }
    crate::marks::zone(world, rect(&world.map), (DECK_TAG, 0), d);
}

/// Once laid, the deck has no tree or stump on it and no grass.
pub fn check(world: &World) -> Result<(), String> {
    if !laid(world) {
        return Ok(());
    }
    let on: BTreeSet<Cell> = cells(&world.map).into_iter().collect();
    if let Some(tree) = world.trees.iter().find(|tree| on.contains(&tree.trunk)) {
        return Err(format!("tree {} stands on the log deck", tree.id));
    }
    if let Some(cell) = on.iter().find(|&&cell| world.map.kind(cell) == Some(GRASS_KIND)) {
        return Err(format!("the log deck's cell ({}, {}) is grass", cell.col, cell.row));
    }
    Ok(())
}
