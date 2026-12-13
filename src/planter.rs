//! The cow's seed planter (D73). Bought at the farm once the cow is owned, it
//! is hitched in the sled's place. Whichever of the two is not hitched stands
//! in the yard, `SPARE` cells below the cow's spawn, and leading the cow there
//! `a` swaps them (`swap`), refused with a log on the sled.
//!
//! Leading the cow with the planter and saplings in hand, holding Shift walks
//! the logger straight on the way they face, the arrows doing nothing until it
//! is let go (`steer`). The planter, at the sled's place on the trail, plants
//! from the saplings in hand (`step`): once it has passed where Shift was
//! pressed, in every `spacing` tree cells along the row counted from the last
//! it planted, it picks the map cell under its middle and plants it once its
//! box and the trail ahead have left it. A cell that takes none is passed over
//! quietly and the next tried.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::cow::{self, Hitch, Point};
use crate::planting::{self, Refusal};
use crate::trees;
use crate::{Event, Facing, Item, World, felling, shop};

/// The tag of the one not hitched, standing in the yard.
pub const SPARE_TAG: &str = "spare_hitch";

/// Where the one not hitched stands, in cells from the cow's spawn: on the
/// dirt below it, clear of the warehouse, the lean-to and the west road.
pub const SPARE: (i32, i32) = (0, 3);

/// The row under way while Shift is held.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Row {
    /// The way the logger walks.
    pub way: Facing,
    /// The trail's index where Shift was pressed: planting begins once the
    /// planter is there.
    pub from: usize,
    /// The tree cell along the row of the last sapling planted.
    pub last: Option<u32>,
    /// The cell the planter will plant once it has left it.
    pub pending: Option<Cell>,
    /// The last cell passed over, which is not tried again.
    pub skipped: Option<Cell>,
}

/// Whether the planter is bought.
pub fn owned(world: &World) -> bool {
    shop::owned(world, Item::Planter)
}

/// The point the one not hitched stands on, its middle's feet.
pub fn spare_point(world: &World) -> Option<Point> {
    let cell = world.map.spawns_of(cow::SPAWN).next()?;
    let at = Cell::new(
        (cell.col as i32 + SPARE.0).max(0) as u32,
        (cell.row as i32 + SPARE.1).max(0) as u32,
    );
    let rect = world.map.cell_rect(at);
    Some((rect.center().x as i32, rect.bottom() as i32))
}

/// The box of the one not hitched on the ground: the box a sled has.
pub fn spare_rect(world: &World) -> Option<Rect> {
    spare_point(world).map(cow::body_at)
}

/// What stands in the yard, not hitched: the other of the two, once the
/// planter is bought and the cow is home.
pub fn spare(world: &World) -> Option<Hitch> {
    let cow = world.cow.as_ref()?;
    owned(world).then_some(cow.hitch.other())
}

/// The box the one not hitched is touched in, round it as the cow's is.
pub fn spare_touch(world: &World) -> Option<Rect> {
    let (x, y) = spare_point(world)?;
    Some(Rect::new(x as f32 - 7.0, y as f32 - 7.0, 14.0, 8.0))
}

/// Whether the logger, leading the cow with empty hands, touches the one not
/// hitched: `a` swaps them.
pub fn at_spare(world: &World) -> bool {
    let Some(rect) = spare_touch(world) else { return false };
    spare(world).is_some()
        && world.cow.as_ref().is_some_and(|cow| cow.led)
        && world.carry.is_none()
        && world.arms.is_none()
        && (rect.overlaps(world.player.body.rect()) || rect.overlaps(felling::reach(&world.player)))
}

/// Swaps what the cow pulls for the one in the yard, or is refused with a log
/// on the sled.
pub fn swap(world: &mut World, events: &mut Vec<Event>) {
    let Some(cow) = world.cow.as_mut() else { return };
    if let Some(log) = &cow.load {
        events.push(Event::HitchRefused { log: log.id });
        return;
    }
    cow.hitch = cow.hitch.other();
    cow.row = None;
    events.push(Event::Hitched { hitch: cow.hitch });
}

/// Whether Shift held plants a row now: leading the cow with the planter,
/// saplings in hand and nothing in the arms.
pub fn can_row(world: &World) -> bool {
    // Not on winter's frozen ground (D96).
    !crate::seasons::frozen(world)
        && world.cow.as_ref().is_some_and(|cow| cow.led && cow.hitch == Hitch::Planter)
        && world.saplings > 0
        && world.carry.is_none()
        && world.arms.is_none()
}

/// The input the logger walks by: with Shift held where a row may be planted,
/// straight on the way they faced as it was pressed, whatever the arrows say;
/// else `input` as it is. Begins the row, or ends it once Shift is let go.
pub fn steer(world: &mut World, input: &Input) -> Input {
    let rowing = input.shift && can_row(world);
    let facing = world.player.facing;
    let Some(cow) = world.cow.as_mut() else { return *input };
    if !rowing {
        cow.row = None;
        return *input;
    }
    let row = cow.row.get_or_insert_with(|| Row {
        way: facing,
        from: cow.trail.len() - 1,
        last: None,
        pending: None,
        skipped: None,
    });
    let way = row.way;
    Input {
        left: way == Facing::Left,
        right: way == Facing::Right,
        up: way == Facing::Up,
        down: way == Facing::Down,
        ..*input
    }
}

/// The tree cell of `cell` along a row walked `way`.
fn along(cell: Cell, way: Facing) -> u32 {
    let (col, row) = trees::tree_cell(cell);
    if way.is_across() { col } else { row }
}

/// The planter's part of a step, after the cow's: on a row, past where it
/// began, it picks the cell under its middle when its tree cell is due, and
/// plants a cell picked once nothing of the cow's is on it, or passes over one
/// that takes no sapling.
pub fn step(world: &mut World, events: &mut Vec<Event>) {
    let spacing = world.tuning.cow.spacing.max(1);
    let Some(cow) = world.cow.as_ref() else { return };
    let Some(row) = cow.row.clone() else { return };
    let place = cow.sled_place(&world.tuning.cow);
    if place < row.from {
        return;
    }
    let middle = cow.sled_rect(&world.tuning.cow).center();
    let mut row = row;
    if row.pending.is_none()
        && let Some(cell) = world.map.cell_at(middle)
        && row.skipped != Some(cell)
        && row.last.is_none_or(|last| along(cell, row.way).abs_diff(last) >= spacing)
    {
        row.pending = Some(cell);
    }
    if let Some(cell) = row.pending {
        match planting::refusal(world, cell) {
            Some(Refusal::Cow) => {}
            Some(_) => {
                row.skipped = Some(cell);
                row.pending = None;
            }
            None if world.saplings > 0 => {
                planting::plant(world, cell, events);
                row.last = Some(along(cell, row.way));
                row.pending = None;
            }
            None => row.pending = None,
        }
    }
    if let Some(cow) = world.cow.as_mut()
        && cow.row.is_some()
    {
        cow.row = Some(row);
    }
}

/// The one not hitched, flat on the ground in the yard, with what lies there.
pub fn draw_spare(world: &World, d: &mut DrawList) {
    let (Some(hitch), Some(rect)) = (spare(world), spare_rect(world)) else { return };
    d.sprite(hitch.sprite(), rect.center()).tag(SPARE_TAG, 0);
}
