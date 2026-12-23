//! The boom (D77): where the logs the mill sends down the river come out. A
//! landing of packed dirt on the river's north bank below the barn, `LANDING`
//! from the warehouse's spawn, with a skid road, `ROAD`, cut down to it from
//! the yard through the woods, both cleared when the mill is bought, as the
//! log deck is (D74): the trees on them taken away, ids and all kept, with
//! their stumps, and their grass turned to dirt.
//!
//! A boom of chained logs across the river at the landing's west end stops
//! what floats down to it. The log at the boom is hauled onto the landing as
//! soon as it has room for it, in a lane running east and west, the lane
//! nearest the water first, from the boom's end east; then it lies there as
//! any log does, to be carried, sledded, winched, gripped or loaded onto the
//! truck. The landing holds `landing` logs at most, counting every log on it;
//! the mill takes no more than the river and the landing have room for, and a
//! log with no room waits at the boom, the ones behind it waiting behind it.

use std::collections::BTreeSet;

use engine::prelude::*;

use crate::wood::{Piece, RAIL_KINDS, Trunk};
use crate::{Facing, World, town};

/// A part's box in cells, `((dc, dr), (w, h))` from the warehouse's spawn.
pub type Part = ((i32, i32), (u32, u32));

/// The landing on the river's bank, below the barn: its bottom rows run to
/// the water, which stays water.
pub const LANDING: Part = ((2, 65), (24, 12));
/// The skid road from the yard south through the woods to the landing.
pub const ROAD: Part = ((5, 8), (4, 57));

/// The tag of the landing's outline and of the boom's links.
pub const LANDING_TAG: &str = "boom_landing";
pub const BOOM_TAG: &str = "boom";

/// The boom's links: bark, a link this long and a gap between.
const LINK: f32 = 5.0;
const LINK_GAP: f32 = 1.0;
const LINK_DARK: Color = Color::hex(0x36262a);
const LINK_LIGHT: Color = Color::hex(0x85603f);

/// A part's cells, in reading order.
pub fn part(world: &World, ((dc, dr), (w, h)): Part) -> Vec<Cell> {
    let at = world.warehouse;
    let (col, row) = ((at.col as i32 + dc) as u32, (at.row as i32 + dr) as u32);
    (row..row + h).flat_map(|row| (col..col + w).map(move |col| Cell::new(col, row))).collect()
}

/// The landing's cells, in reading order.
pub fn cells(world: &World) -> Vec<Cell> {
    part(world, LANDING)
}

/// The landing's box in the world.
pub fn rect(world: &World) -> Rect {
    let cells = cells(world);
    let (first, last) = (world.map.cell_rect(cells[0]), world.map.cell_rect(cells[cells.len() - 1]));
    Rect::new(first.x, first.y, last.right() - first.x, last.bottom() - first.y)
}

/// Whether the landing is there: the mill bought.
pub fn laid(world: &World) -> bool {
    world.mill.is_some()
}

/// Lays the landing and its road: their trees, stumps and saplings cleared
/// and their grass made dirt.
pub fn lay(world: &mut World) {
    let mut all = part(world, ROAD);
    all.extend(cells(world));
    crate::log_deck::clear(world, &all);
}

/// The x a floating log's west end stops at: the boom's, at the landing's
/// west edge.
pub fn stop_x(world: &World) -> f32 {
    rect(world).x
}

/// The logs lying on the landing: every trunk with a cell on it.
pub fn logs(world: &World) -> usize {
    let on: BTreeSet<Cell> = cells(world).into_iter().collect();
    (world.trunks.iter()).filter(|trunk| trunk.cells(&world.map).iter().any(|cell| on.contains(cell))).count()
}

/// The most logs the landing holds.
pub fn capacity(world: &World) -> u32 {
    world.tuning.mill.landing
}

/// The landing's cells a log may not lie on now: solid (the water among
/// them), the rails', under a log already, or under a vehicle.
fn taken(world: &World) -> BTreeSet<Cell> {
    let map = &world.map;
    let mut taken: BTreeSet<Cell> = BTreeSet::new();
    for cell in cells(world) {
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

/// Where `pieces` would lie on the landing now, in turn, as many of them from
/// the first as fit: each in the first lane up from the water with room for
/// it, as far west, toward the boom, as it goes, up to the landing's capacity.
pub fn spots(world: &World, pieces: &[Piece]) -> Vec<Trunk> {
    if !laid(world) || town::here(world) {
        return Vec::new();
    }
    let map = &world.map;
    let landing = cells(world);
    let (first, last) = (landing[0], landing[landing.len() - 1]);
    let on: BTreeSet<Cell> = landing.iter().copied().collect();
    let mut taken = taken(world);
    let room = capacity(world).saturating_sub(logs(world) as u32) as usize;
    let mut placed = Vec::new();
    for piece in pieces.iter().take(room) {
        let spot = (first.row..=last.row).rev().find_map(|row| {
            (first.col - 1..last.col).find_map(|col| {
                let trunk = piece.lying(Cell::new(col, row), Facing::Right);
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

/// Whether the middle of the logger's feet is on the landing, at home.
pub fn on_landing(world: &World) -> bool {
    laid(world) && !town::here(world) && rect(world).contains(world.player.body.rect().center())
}

/// The river's rows at the boom's column: the first and last, in pixels.
fn span(world: &World) -> Option<(f32, f32)> {
    let map = &world.map;
    let (_, h) = map.cell_size();
    let col = map.cell_at(vec2(stop_x(world) - 1.0, rect(world).y))?.col;
    let mut rows = (rect(world).y as u32 / h..map.height()).skip_while(|&row| !crate::mill::wet(map, Cell::new(col, row)));
    let top = rows.next()?;
    let bottom = rows.take_while(|&row| crate::mill::wet(map, Cell::new(col, row))).last().unwrap_or(top);
    Some(((top * h) as f32, ((bottom + 1) * h) as f32))
}

/// The landing's outline and the boom across the river, once laid.
pub fn draw_ground(world: &World, d: &mut DrawList) {
    if !laid(world) || town::here(world) {
        return;
    }
    crate::marks::zone(world, rect(world), (LANDING_TAG, 0), d);
    let Some((top, bottom)) = span(world) else { return };
    let x = stop_x(world) - 4.0;
    let mut y = top + 1.0;
    let mut link = 0;
    while y + LINK <= bottom - 1.0 {
        d.rect(Rect::new(x, y, 3.0, LINK), LINK_DARK).tag(BOOM_TAG, link);
        d.rect(Rect::new(x + 1.0, y, 1.0, LINK - 1.0), LINK_LIGHT).tag(BOOM_TAG, link);
        y += LINK + LINK_GAP;
        link += 1;
    }
}

/// Once laid, the landing and its road have no tree on them and no grass.
pub fn check(world: &World) -> Result<(), String> {
    if !laid(world) {
        return Ok(());
    }
    let mut all = part(world, ROAD);
    all.extend(cells(world));
    let on: BTreeSet<Cell> = all.into_iter().collect();
    if let Some(tree) = world.trees.iter().find(|tree| on.contains(&tree.trunk)) {
        return Err(format!("tree {} stands on the boom's landing or road", tree.id));
    }
    if let Some(cell) = on.iter().find(|&&cell| world.map.kind(cell) == Some(crate::log_deck::GRASS_KIND)) {
        return Err(format!("the boom's cell ({}, {}) is grass", cell.col, cell.row));
    }
    Ok(())
}
