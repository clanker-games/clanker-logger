//! The river's ways over (D6, D12, D47). The ford, cells of the kind `ford`, is
//! shallow water that the logger walks at their own pace, loaded or not, and the
//! cow wades behind them on their trail; the truck cannot enter it, held at its
//! edge as at the closed track. The bridge on the road south is broken: deck from
//! each bank, kind `bridge`, and between them a gap, kind `bridge_gap`, solid as
//! water is. At the sign by its north end, `a` pays the tuning's price to repair
//! it, as a purchase (`Item::Bridge`), and the gap becomes deck, which the truck
//! drives over. A save keeps it among what was bought, and a load lays the deck
//! again.

use engine::prelude::*;

use crate::{Event, Item, World, shop, town};

/// The kinds of the river's ways over.
pub const FORD_KIND: &str = "ford";
pub const BRIDGE_KIND: &str = "bridge";
pub const GAP_KIND: &str = "bridge_gap";

/// The map's places: the last cell of the trail before the ford, of the road
/// south before the bridge, and the sign by the bridge.
pub const FORD: &str = "ford";
pub const BRIDGE: &str = "bridge";
pub const SIGN: &str = "bridge_sign";

/// The tag of the sign's sprite.
pub const SIGN_TAG: &str = "bridge_sign";

/// How near the logger's feet are to the sign's foot to pay at it, in pixels.
pub const SIGN_REACH: f32 = 14.0;

/// The cells of `kind` in the map, in reading order: a scan of its rows.
pub fn cells_of(map: &Map, kind: &str) -> Vec<Cell> {
    let Some(key) = map.kinds().iter().find(|known| known.name == kind).map(|known| known.key) else {
        return Vec::new();
    };
    let mut cells = Vec::new();
    for (row, text) in map.rows().iter().enumerate() {
        for (col, ch) in text.chars().enumerate() {
            if ch == key {
                cells.push(Cell::new(col as u32, row as u32));
            }
        }
    }
    cells
}

/// The row of the wider map from which the river runs: the homestead's pond
/// lies above it.
pub const RIVER_FROM_ROW: u32 = 70;

/// Whether `cell` is on the far bank (D47, D87): south of the river in its
/// column, past water, the ford, the bridge or the trestle.
pub fn far_bank(map: &Map, cell: Cell) -> bool {
    let river = [crate::water::WATER_KIND, FORD_KIND, BRIDGE_KIND, GAP_KIND, crate::rail::TRESTLE_KIND];
    (RIVER_FROM_ROW..cell.row).any(|row| map.kind(Cell::new(cell.col, row)).is_some_and(|kind| river.contains(&kind)))
}

/// The box round the ford's cells, which the truck is held out of; none on a
/// map without one.
pub fn ford(map: &Map) -> Option<Rect> {
    let cells = cells_of(map, FORD_KIND);
    let first = map.cell_rect(*cells.first()?);
    Some(cells.iter().fold(first, |round, &cell| {
        let rect = map.cell_rect(cell);
        let (x, y) = (round.x.min(rect.x), round.y.min(rect.y));
        Rect::new(x, y, round.right().max(rect.right()) - x, round.bottom().max(rect.bottom()) - y)
    }))
}

/// Whether the bridge has been repaired.
pub fn repaired(world: &World) -> bool {
    shop::owned(world, Item::Bridge)
}

/// Lays deck over the bridge's gap.
pub fn repair(world: &mut World) {
    for cell in cells_of(&world.map, GAP_KIND) {
        world.map.set(cell, BRIDGE_KIND);
    }
}

/// The foot of the sign, the bottom middle of its cell; none on a map without
/// one.
pub fn sign(map: &Map) -> Option<Vec2> {
    let rect = map.cell_rect(map.spawns_of(SIGN).next()?);
    Some(vec2(rect.x + rect.w / 2.0, rect.bottom()))
}

/// Whether the logger, at home, stands at the sign of a bridge still broken.
pub fn at_sign(world: &World) -> bool {
    !town::here(world)
        && !repaired(world)
        && sign(&world.map).is_some_and(|foot| foot.distance(world.player.feet()) <= SIGN_REACH)
}

/// What `a` does at the sign: repair the bridge, or why not.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Offer {
    /// The price, which the money covers.
    Repair(u32),
    /// The money short of the price.
    Poor(u32),
}

/// What `a` would do at the sign, if the logger stands at it.
pub fn offer(world: &World) -> Option<Offer> {
    if !at_sign(world) {
        return None;
    }
    let price = Item::Bridge.price(&world.tuning.shop);
    Some(if world.money >= price { Offer::Repair(price) } else { Offer::Poor(price - world.money) })
}

/// A fresh `a` at the sign pays for the repair, or is refused for want of the
/// money. Whether it was taken.
pub fn press(world: &mut World, input: &Input, events: &mut Vec<Event>) -> bool {
    if !input.newly_pressed(&world.prev_input).a || !at_sign(world) {
        return false;
    }
    shop::buy(world, Item::Bridge, events);
    true
}

/// The sign's foot, for the figures' order, while the bridge is broken.
pub fn sign_foot(world: &World) -> Option<i32> {
    (!repaired(world)).then(|| sign(&world.map)).flatten().map(|foot| foot.y as i32)
}

/// The sign, among the figures, while the bridge is broken.
pub fn draw_sign(world: &World, d: &mut DrawList) {
    if repaired(world) {
        return;
    }
    if let Some(foot) = sign(&world.map) {
        d.sprite(crate::seasons::sprite_now(world, "bridge_sign"), foot).tag(SIGN_TAG, 0);
    }
}

/// The gap is there while the bridge is broken and gone once it is repaired.
pub fn check(world: &World) -> Result<(), String> {
    let gap = crate::trees::count_kind(&world.map, GAP_KIND);
    match (repaired(world), gap) {
        (true, gap) if gap > 0 => Err(format!("the bridge is repaired with {gap} cells of its gap left")),
        (false, 0) if world.map.spawns_of(BRIDGE).next().is_some() => {
            Err("the bridge is broken with no gap".to_string())
        }
        _ => Ok(()),
    }
}
