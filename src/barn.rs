//! The barn (D56), which houses the heavy equipment. It is bought in the
//! warehouse's menu for money and timber from stock, `barn_pieces` pieces of
//! pine `barn_half_meters` long, and stands on a fixed lot east of the
//! woodpile, its footprint `SIZE` cells placed from the warehouse's spawn as
//! the drop zone is. Bought, the lot is a building site at once, its cells
//! solid, and the barn stands the next morning, slept or not. A stump on the
//! lot is cleared and an animal on it moves off; anything else there, the
//! logger, the cow or its sled, a vehicle, wood lying on the ground or
//! something solid, refuses the purchase. Once it stands, the garage sells the
//! tractor, which comes home to the barn's apron, below its door.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::{Event, Item, Species, World, animals, shop};

/// The tags of the barn's sprite (the site's too) and its shadow.
pub const BARN_TAG: &str = "barn";
pub const BARN_SHADOW_TAG: &str = "barn_shadow";

/// The kind the lot's cells become: solid, as the warehouse's are.
pub const BUILDING_KIND: &str = "building";

/// The lot's bottom-left cell, in cells from the warehouse's spawn (its own
/// bottom-left cell): east of the woodpile, its front on the road east.
pub const LOT: (u32, u32) = (14, 3);

/// The footprint in cells, as the warehouse's: 6 wide and 4 deep.
pub const SIZE: (u32, u32) = (6, 4);

/// The apron's cell, where the tractor stands at home, below the barn's door,
/// in cells from the warehouse's spawn.
pub const APRON: (u32, u32) = (16, 5);

/// Cells round the apron's that still count as on it, for a swap (D64).
pub const APRON_ROOM: u32 = 1;

/// How far down and right of the barn its shadow, its own sprite drawn
/// darker, falls (D20), as the warehouse's.
pub const SHADOW: Vec2 = vec2(4.0, 3.0);

/// The barn, once bought: a site until the morning after, then built.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Barn {
    pub built: bool,
}

/// What keeps the barn off its lot.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(tag = "by", rename_all = "snake_case")]
pub enum Blocker {
    /// The logger stands on it.
    Logger,
    /// The cow or its sled.
    Cow,
    /// The truck or the tractor.
    Vehicle,
    /// A trunk or a piece lying on it.
    Wood { trunk: u32 },
    /// A solid cell: a standing tree or a sapling.
    Solid { cell: Cell },
}

/// The lot's bottom-left cell.
fn corner(world: &World) -> Cell {
    Cell::new(world.warehouse.col + LOT.0, world.warehouse.row + LOT.1)
}

/// The lot's cells, in reading order.
pub fn cells(world: &World) -> Vec<Cell> {
    let corner = corner(world);
    let (w, h) = SIZE;
    let top = corner.row + 1 - h;
    (top..=corner.row)
        .flat_map(|row| (corner.col..corner.col + w).map(move |col| Cell::new(col, row)))
        .collect()
}

/// The lot's box in the world.
pub fn lot(world: &World) -> Rect {
    rect_of(world, &cells(world))
}

/// Whether the logger is within a cell of the lot of a barn bought and not
/// yet standing: the hint bar then says it stands by morning.
pub fn near_site(world: &World) -> bool {
    if world.barn.is_none() || built(world) {
        return false;
    }
    let (w, h) = world.map.cell_size();
    let (w, h) = (w as f32, h as f32);
    let lot = lot(world);
    Rect::new(lot.x - w, lot.y - h, lot.w + 2.0 * w, lot.h + 2.0 * h).overlaps(world.player.body.rect())
}

/// The box round `cells`, a block of them in reading order.
pub fn rect_of(world: &World, cells: &[Cell]) -> Rect {
    let first = world.map.cell_rect(cells[0]);
    let last = world.map.cell_rect(cells[cells.len() - 1]);
    Rect::new(first.x, first.y, last.right() - first.x, last.bottom() - first.y)
}

/// The bottom-left corner of the lot, where the barn's sprite's origin goes.
pub fn base(world: &World) -> Vec2 {
    let lot = lot(world);
    vec2(lot.x, lot.bottom())
}

/// The middle of the apron's cell, where the tractor stands at home.
pub fn apron(world: &World) -> (i32, i32) {
    let cell = Cell::new(world.warehouse.col + APRON.0, world.warehouse.row + APRON.1);
    let center = world.map.cell_rect(cell).center();
    (center.x as i32, center.y as i32)
}

/// The box round the apron where the tractor, its footprint in it, swaps
/// what it carries (D64): the apron's cell and `APRON_ROOM` cells round it,
/// so it need not stand on the cell itself.
pub fn apron_box(world: &World) -> Rect {
    let (x, y) = apron(world);
    let (w, h) = world.map.cell_size();
    let (half_w, half_h) = ((w * (2 * APRON_ROOM + 1)) as f32 / 2.0, (h * (2 * APRON_ROOM + 1)) as f32 / 2.0);
    Rect::new(x as f32 - half_w, y as f32 - half_h, 2.0 * half_w, 2.0 * half_h)
}

/// Whether the barn has been bought, built or not.
pub fn owned(world: &World) -> bool {
    shop::owned(world, Item::Barn)
}

/// Whether the barn stands: bought, and a morning come since.
pub fn built(world: &World) -> bool {
    world.barn.is_some_and(|barn| barn.built)
}

/// The timber the barn takes: its count, species and length in half meters.
pub fn timber(world: &World) -> (u32, Species, u32) {
    let shop = &world.tuning.shop;
    (shop.barn_pieces, Species::Pine, shop.barn_half_meters)
}

/// How many pieces of the barn's timber the stock holds.
pub fn have(world: &World) -> u32 {
    let (_, species, half_meters) = timber(world);
    (world.stock.iter()).filter(|piece| piece.species == species && piece.half_meters == half_meters).count() as u32
}

/// How many pieces of the barn's timber the stock is short of; 0 with enough.
pub fn short(world: &World) -> u32 {
    timber(world).0.saturating_sub(have(world))
}

/// What keeps the barn off its lot, if anything.
pub fn blocker(world: &World) -> Option<Blocker> {
    lot_blocker(world, &cells(world))
}

/// What keeps a building off `cells`, a block of them in reading order, if
/// anything: the barn's lot, or the workshop's (D69).
pub fn lot_blocker(world: &World, cells: &[Cell]) -> Option<Blocker> {
    let lot = rect_of(world, cells);
    if world.player.body.rect().overlaps(lot) {
        return Some(Blocker::Logger);
    }
    if let Some(cow) = &world.cow
        && (crate::cow::body_at(cow.at()).overlaps(lot) || cow.sled_rect(&world.tuning.cow).overlaps(lot))
    {
        return Some(Blocker::Cow);
    }
    let truck = world.truck.as_ref().map(|truck| truck.rect());
    let tractor = world.tractor.as_ref().map(|tractor| tractor.rect());
    if truck.into_iter().chain(tractor).any(|rect| rect.overlaps(lot)) {
        return Some(Blocker::Vehicle);
    }
    for trunk in &world.trunks {
        if trunk.cells(&world.map).iter().any(|cell| cells.contains(cell)) {
            return Some(Blocker::Wood { trunk: trunk.id });
        }
    }
    (cells.iter().copied()).find(|&cell| crate::decor::standing(&world.map, cell)).map(|cell| Blocker::Solid { cell })
}

/// Raises the barn's walls on its lot: its cells become building, a stump on
/// it is cleared, and an animal standing there moves to the nearest room off
/// it, or leaves.
pub fn raise(world: &mut World) {
    raise_on(world, &cells(world));
}

/// Raises a building's walls on `cells`: they become building, a stump on one
/// is cleared, and an animal standing there moves to the nearest room off
/// them, or leaves.
pub fn raise_on(world: &mut World, cells: &[Cell]) {
    for &cell in cells {
        world.map.set(cell, BUILDING_KIND);
    }
    world.stumps.retain(|stump| !cells.contains(&stump.cell));
    move_animals(world);
}

/// Moves each animal standing where there is no room for it now, a building
/// raised under it, to the nearest room, or sends it away.
pub fn move_animals(world: &mut World) {
    let mut animals = std::mem::take(&mut world.wildlife.animals);
    animals.retain_mut(|animal| {
        if animal.flying()
            || (animals::on_ground(&world.map, animal.at) && animals::room(&world.map, animal.kind, animal.at))
        {
            return true;
        }
        match animals::room_near(&world.map, animal.kind, animal.at) {
            Some(at) => {
                animal.at = at;
                true
            }
            None => false,
        }
    });
    world.wildlife.animals = animals;
}

/// Takes the barn's timber from stock, the first pieces of it that came, and
/// lays out the site: the lot's cells solid, the barn to stand the next
/// morning. The timber, the lot and the money have been checked.
pub fn start(world: &mut World) {
    take_timber(world);
    begin(world);
}

/// Takes the barn's timber from stock, the first pieces of it that came: at
/// its purchase, its lot clear or not (D100).
pub fn take_timber(world: &mut World) {
    let (count, species, half_meters) = timber(world);
    let mut left = count;
    world.stock.retain(|piece| {
        let take = left > 0 && piece.species == species && piece.half_meters == half_meters;
        left -= u32::from(take);
        !take
    });
}

/// Lays out the site on a clear lot: its cells solid, the barn to stand the
/// next morning.
pub fn begin(world: &mut World) {
    raise(world);
    world.barn = Some(Barn { built: false });
}

/// The morning's work: a site bought the day before stands as a barn.
pub fn morning(world: &mut World, events: &mut Vec<Event>) {
    if let Some(barn) = world.barn.as_mut()
        && !barn.built
    {
        barn.built = true;
        events.push(Event::BarnBuilt);
    }
}

/// The sprite the barn shows: the site or the barn.
pub fn sprite(barn: Barn) -> &'static str {
    if barn.built { "barn" } else { "barn_site" }
}

/// The y of the barn's foot, for the world's sort, if there is one.
pub fn foot(world: &World) -> Option<i32> {
    world.barn.map(|_| base(world).y as i32)
}

/// The barn's shadow, with the others.
pub fn draw_shadow(world: &World, d: &mut DrawList) {
    let Some(barn) = world.barn else { return };
    d.sprite(sprite(barn), base(world) + SHADOW)
        .blend(Blend::Darker)
        .tag(BARN_SHADOW_TAG, 0);
}

/// The barn, or its site, among the figures.
pub fn draw(world: &World, d: &mut DrawList) {
    let Some(barn) = world.barn else { return };
    d.sprite(crate::seasons::sprite_now(world, sprite(barn)), base(world)).tag(BARN_TAG, 0);
    if barn.built {
        d.sprite("vane", base(world) + VANE).frame(vane(world)).tag(VANE_TAG, 0);
    }
}

/// The tag of the weathervane, and its foot on the ridge of the roof, from the
/// barn's bottom left.
pub const VANE_TAG: &str = "weathervane";
const VANE: Vec2 = vec2(24.0, -47.0);

/// How the weathervane stands (D112): into the wind, swinging about it now and
/// then, and to and fro as a gust passes.
pub fn vane(world: &World) -> u32 {
    let time = crate::water::time(world);
    let gust = crate::wind::gust_at(&world.tuning.wind, time as i64, base(world).x, 0.0);
    if let Some((_, since)) = gust.filter(|&(_, since)| since < 130 && crate::wind::breezy(world)) {
        return [1, 2, 1, 0, 1, 2, 2, 1, 0, 0, 1, 1, 0][(since / 10) as usize % 13];
    }
    [0, 0, 0, 0, 1, 1, 0, 0][(time / 45) as usize % 8]
}

/// A barn there is has been bought, and one bought is there; its lot is
/// building through and through; and the lot is plain ground while it is not.
pub fn check(world: &World) -> Result<(), String> {
    if world.barn.is_some() != owned(world) {
        return Err(format!("the barn is {:?} but bought {}", world.barn, owned(world)));
    }
    let raised = world.barn.is_some();
    for cell in cells(world) {
        let kind = world.map.kind(cell);
        if raised && kind != Some(BUILDING_KIND) {
            return Err(format!("the barn's cell ({}, {}) is {kind:?}", cell.col, cell.row));
        }
        if !raised && kind == Some(BUILDING_KIND) {
            return Err(format!("the barn's lot has building at ({}, {}) with no barn", cell.col, cell.row));
        }
    }
    Ok(())
}
