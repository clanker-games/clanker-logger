//! Roped lots (D100): a building bought while something stands on its lot is
//! not refused. The money is taken, and the barn's or the saw shed's timber
//! with it, and the lot is roped off: stakes at its corners and a rope round
//! it. The building begins of itself the moment the lot is clear, as it would
//! have at the purchase, and until then it is not owned: nothing it sells,
//! opens or stands for is there yet.
//!
//! What is in the way is whatever kept the purchase off the lot before: the
//! logger, the cow, a vehicle, wood lying there, a standing tree, a sapling or
//! something set down. The hint bar names the first of them at the rope and
//! on the item's row in the shop. Nothing more goes into a roped lot: no
//! sapling, nothing set down, and no log put down.
//!
//! The lots waiting are `World::roped`, kept in a save.

use engine::prelude::*;

use crate::barn::Blocker;
use crate::{Event, Item, World, barn, kiln, mill, shed, station, town, workshop};

/// The buildings a lot is roped off for, in the shops' order.
pub const ITEMS: [Item; 8] = [
    Item::Workshop,
    Item::Barn,
    Item::Kiln,
    Item::Shed,
    Item::Station,
    Item::StationCar2,
    Item::StationCar3,
    Item::Mill,
];

/// The tag of the rope and its stakes, the id the item's place in `ITEMS`.
pub const ROPE_TAG: &str = "rope";

/// The rope's two colors, a dash of each in turn, and the stakes': the
/// palette's light red, cream and dark wood.
pub const ROPE_RED: Color = Color::hex(0xd4594a);
pub const ROPE_PALE: Color = crate::hud::TEXT_COLOR;
pub const STAKE_COLOR: Color = Color::hex(0x85603f);
/// The length of a dash of the rope, in pixels.
const DASH: f32 = 4.0;

/// Whether `item` is a building whose lot can be roped off.
pub fn building(item: Item) -> bool {
    ITEMS.contains(&item)
}

/// Whether `item` is bought and waits for its lot to be clear.
pub fn waiting(world: &World, item: Item) -> bool {
    world.roped.contains(&item)
}

/// What keeps `item` off its lot, if anything.
pub fn blocker(world: &World, item: Item) -> Option<Blocker> {
    match item {
        Item::Workshop => workshop::blocker(world),
        Item::Barn => barn::blocker(world),
        Item::Kiln => kiln::blocker(world),
        Item::Shed => shed::blocker(world),
        Item::Station => station::blocker(world),
        Item::StationCar2 => station::car_blocker(world, 1),
        Item::StationCar3 => station::car_blocker(world, 2),
        Item::Mill => mill::blocker(world),
        _ => None,
    }
}

/// The boxes of `item`'s lot, which the rope goes round.
pub fn rects(world: &World, item: Item) -> Vec<Rect> {
    let map = &world.map;
    let round = |cells: Vec<Cell>| -> Vec<Rect> {
        let boxes: Vec<Rect> = cells.into_iter().map(|cell| map.cell_rect(cell)).collect();
        let Some(first) = boxes.first().copied() else { return Vec::new() };
        let all = boxes.iter().fold(first, |all, rect| {
            let (x, y) = (all.x.min(rect.x), all.y.min(rect.y));
            Rect::new(x, y, all.right().max(rect.right()) - x, all.bottom().max(rect.bottom()) - y)
        });
        vec![all]
    };
    match item {
        Item::Workshop => round(workshop::cells(world)),
        Item::Barn => vec![barn::lot(world)],
        Item::Kiln => vec![kiln::rect(world, kiln::Which::Big, kiln::BIG_LOT)],
        Item::Shed => vec![shed::shed_rect(world), shed::cradle_rect(world), shed::rack_rect(world)],
        Item::Station => vec![station::rect(map, station::HOUSE), station::rect(map, station::CAR)],
        Item::StationCar2 => round(station::car_cells(map, 1)),
        Item::StationCar3 => round(station::car_cells(map, 2)),
        Item::Mill => vec![mill::rect(map, mill::HOUSE)],
        _ => Vec::new(),
    }
}

/// Whether `cell` is in a lot roped off, where nothing more goes.
pub fn on_cell(world: &World, cell: Cell) -> bool {
    if world.roped.is_empty() {
        return false;
    }
    let rect = world.map.cell_rect(cell);
    (world.roped.iter()).any(|&item| rects(world, item).iter().any(|lot| lot.overlaps(rect)))
}

/// The boxes of every lot roped off.
pub fn lots(world: &World) -> Vec<Rect> {
    world.roped.iter().flat_map(|&item| rects(world, item)).collect()
}

/// Ropes `item`'s lot off: bought, and waiting for `by` to be out of its way.
pub fn rope(world: &mut World, item: Item, by: Blocker, events: &mut Vec<Event>) {
    world.roped.push(item);
    events.push(Event::LotRoped { item, by });
}

/// Begins `item` on its clear lot: it is owned from now, and its building
/// rises as its purchase would have had it.
pub fn begin(world: &mut World, item: Item) {
    world.bought.push(item);
    match item {
        Item::Workshop => workshop::raise(world),
        Item::Barn => barn::begin(world),
        Item::Kiln => kiln::raise(world),
        Item::Shed => shed::begin(world),
        Item::Station => station::build(world),
        Item::StationCar2 | Item::StationCar3 => station::couple(world),
        Item::Mill => mill::build(world),
        _ => {}
    }
}

/// A step's part: each lot roped off whose way is clear now begins, in the
/// order they were bought.
pub fn step(world: &mut World, events: &mut Vec<Event>) {
    if world.roped.is_empty() {
        return;
    }
    let clear: Vec<Item> = (world.roped.iter().copied()).filter(|&item| blocker(world, item).is_none()).collect();
    for item in clear {
        world.roped.retain(|&held| held != item);
        begin(world, item);
        events.push(Event::LotCleared { item });
    }
}

/// The building's name on the hint bar.
pub fn name(item: Item) -> &'static str {
    match item {
        Item::Workshop => "lean-to",
        Item::Barn => "barn",
        Item::Kiln => "kiln",
        Item::Shed => "shed",
        Item::Station => "station",
        Item::StationCar2 | Item::StationCar3 => "flatcar",
        Item::Mill => "mill",
        _ => "lot",
    }
}

/// What to do about `by`, in the hint bar's words.
pub fn remedy(world: &World, by: Blocker) -> &'static str {
    match by {
        Blocker::Logger => "step off its lot",
        Blocker::Cow => "move the cow",
        Blocker::Vehicle => "move what is parked",
        Blocker::Wood { .. } => "move the log",
        Blocker::Solid { cell } => match world.map.kind(cell) {
            Some(crate::trees::TRUNK_KIND) => "fell the tree",
            Some(crate::planting::SAPLING_KIND) => "chop the sapling",
            _ => "pick up what is there",
        },
    }
}

/// What stays on `item`'s lot until the logger deals with it, if anything:
/// something standing there, a tree, a sapling or a good set down, but for
/// the trees and saplings a building's own clearing takes, or wood lying
/// there.
fn lasting(world: &World, item: Item) -> Option<Blocker> {
    let map = &world.map;
    let lots = rects(world, item);
    let on = |cell: Cell| lots.iter().any(|lot| lot.overlaps(map.cell_rect(cell)));
    let clears = matches!(item, Item::Shed | Item::Mill | Item::StationCar2 | Item::StationCar3);
    let grown = [crate::trees::TRUNK_KIND, crate::planting::SAPLING_KIND];
    for lot in &lots {
        let (first, last) = (map.cell_at(vec2(lot.x, lot.y)), map.cell_at(vec2(lot.right() - 1.0, lot.bottom() - 1.0)));
        let (Some(first), Some(last)) = (first, last) else { continue };
        for row in first.row..=last.row {
            for col in first.col..=last.col {
                let cell = Cell::new(col, row);
                let taken = clears && map.kind(cell).is_some_and(|kind| grown.contains(&kind));
                if crate::decor::standing(map, cell) && !taken {
                    return Some(Blocker::Solid { cell });
                }
            }
        }
    }
    (world.trunks.iter())
        .find(|trunk| trunk.cells(map).into_iter().any(on))
        .map(|trunk| Blocker::Wood { trunk: trunk.id })
}

/// The hint for `item`'s lot roped off: its name and what to do first, or
/// that it is about to begin. With the logger, the cow or a vehicle on it,
/// what will still be there once they are gone comes first.
pub fn hint(world: &World, item: Item) -> String {
    let by = match blocker(world, item) {
        Some(by @ (Blocker::Logger | Blocker::Cow | Blocker::Vehicle)) => lasting(world, item).unwrap_or(by),
        Some(by) => by,
        None => return format!("{}: lot clear", name(item)),
    };
    format!("{}: {}", name(item), remedy(world, by))
}

/// The lot roped off the logger stands at, at home: the first whose boxes,
/// grown a cell each way, their body touches.
pub fn near(world: &World) -> Option<Item> {
    if town::here(world) {
        return None;
    }
    let (w, h) = world.map.cell_size();
    let body = world.player.body.rect();
    (world.roped.iter().copied()).find(|&item| {
        (rects(world, item).iter())
            .any(|lot| Rect::new(lot.x - w as f32, lot.y - h as f32, lot.w + 2.0 * w as f32, lot.h + 2.0 * h as f32).overlaps(body))
    })
}

/// A rope of two colors round `rect`, a pixel thick, and a stake at each
/// corner.
fn draw_round(rect: Rect, id: u32, d: &mut DrawList) {
    let mut dash = |x: f32, y: f32, w: f32, h: f32, index: u32| {
        let color = if index.is_multiple_of(2) { ROPE_RED } else { ROPE_PALE };
        d.rect(Rect::new(x, y, w, h), color).tag(ROPE_TAG, id);
    };
    let mut index = 0;
    let mut x = rect.x;
    while x < rect.right() {
        let w = DASH.min(rect.right() - x);
        dash(x, rect.y, w, 1.0, index);
        dash(x, rect.bottom() - 1.0, w, 1.0, index);
        x += DASH;
        index += 1;
    }
    let mut index = 0;
    let mut y = rect.y;
    while y < rect.bottom() {
        let h = DASH.min(rect.bottom() - y);
        dash(rect.x, y, 1.0, h, index);
        dash(rect.right() - 1.0, y, 1.0, h, index);
        y += DASH;
        index += 1;
    }
    for (x, y) in [(rect.x, rect.y), (rect.right(), rect.y), (rect.x, rect.bottom()), (rect.right(), rect.bottom())] {
        d.rect(Rect::new(x - 1.0, y - 2.0, 2.0, 3.0), STAKE_COLOR).tag(ROPE_TAG, id);
    }
}

/// The ropes, flat on the ground.
pub fn draw(world: &World, d: &mut DrawList) {
    for &item in &world.roped {
        let id = ITEMS.iter().position(|&held| held == item).unwrap_or(0) as u32;
        for rect in rects(world, item) {
            draw_round(rect, id, d);
        }
    }
}

/// Every lot roped off is a building's, bought once and not yet owned.
pub fn check(world: &World) -> Result<(), String> {
    for (index, &item) in world.roped.iter().enumerate() {
        if !building(item) {
            return Err(format!("{item:?} has a lot roped off and is no building"));
        }
        if crate::shop::owned(world, item) {
            return Err(format!("{item:?} is owned with its lot still roped off"));
        }
        if world.roped[..index].contains(&item) {
            return Err(format!("{item:?}'s lot is roped off twice"));
        }
    }
    Ok(())
}
