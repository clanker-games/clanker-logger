//! The saw shed (D87), which cuts a giant oak's log. It is bought in the
//! warehouse's menu once the jinker is owned, for money and timber from stock,
//! `shed_pieces` pieces of pine `shed_half_meters` long, as the barn is (D56),
//! and stands on a fixed lot east of the barn: the shed itself, `SIZE` cells,
//! and its cradle running east from it along the road, `CRADLE` cells. Bought,
//! the lot is a building site at once, the old trees on it taken out as if
//! felled, every id kept, as the log deck's and the mill's yard take theirs
//! (D74, D77), and the shed stands the next morning, slept or not.
//!
//! The jinker driven into the bay on the road below the cradle, its giant
//! lying along it, a fresh Shift from the seat rolls the giant into the
//! cradle, its butt at the shed's head saw. The cradle holds one giant; with
//! one in it the next is refused, "cradle full".
//!
//! At the shed's door, with empty hands, `a` opens its menu (`Store::Shed`):
//! one tab, Saw, a row for each length of quarters, 2 to 4 m by half meters,
//! the lengths an oak order wants marked. Holding `a` on a row works the head
//! saw, `saw_steps` steps, so no tool owned speeds it up; the last takes that
//! length off the giant's butt end and puts 4 oak pieces of it into stock.
//! With no room in stock for all 4, a fresh press is refused, "room for 4", so
//! one giant never floods the stock. Under 2 m left, the crown's end, the one
//! row is Ends: 4 short pieces of `END_HALF_METERS` into stock, the offcut
//! rack first (D69), and the cradle is empty.
//!
//! With 6 m or more left, a last row, Beam, takes `BEAM_HALF_METERS` off the
//! butt and lays one oak beam on the beam rack east of the cradle, `RACK`
//! beams at most; with the rack full it is refused, "rack full". A beam is
//! too heavy to lift: the grapple takes it off the rack, and lays it on the
//! truck's bed, a load of its own, or back on the rack (`crate::grapple`), and
//! the general store in town buys it (`Good::Beam`).

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::barn::{BUILDING_KIND, Blocker};
use crate::wood::{Piece, Trunk};
use crate::{Event, Facing, Item, Menu, Species, World, shop, warehouse};

/// The tags of the shed's sprite (the site's too), its shadow, the cradle's
/// skids and the giant in it.
pub const SHED_TAG: &str = "saw_shed";
pub const SHED_SHADOW_TAG: &str = "saw_shed_shadow";
pub const SKID_TAG: &str = "cradle_skid";
pub const CRADLE_LOG_TAG: &str = "cradle_log";
pub const RACK_TAG: &str = "beam_rack";
pub const ZONE_TAG: &str = "saw_shed_zone";

/// The shed's bottom-left cell, in cells from the warehouse's spawn: east of
/// the barn, a cell between them, its front on the road east.
pub const LOT: (u32, u32) = (21, 3);

/// The shed's footprint in cells: 4 wide and 4 deep.
pub const SIZE: (u32, u32) = (4, 4);

/// The cradle's cells east of the shed, its bottom row the shed's: 15 long,
/// room for the longest giant, 28 m, and 2 deep, a giant's girth.
pub const CRADLE: (u32, u32) = (15, 2);
/// The beam rack's cells, across and down, east of the cradle on its rows.
pub const RACK_CELLS: (u32, u32) = (4, 2);
/// Beams the rack holds.
pub const RACK: u32 = 4;
/// What a beam takes off the giant, in half meters: 6 m.
pub const BEAM_HALF_METERS: u32 = 12;

/// The zone at the shed's door where `a` opens its menu: its first cell this
/// many cells east of the shed's bottom-left one and down from it, and its
/// size, below the door.
pub const ZONE_CELLS: (u32, u32, u32, u32) = (1, 1, 2, 1);

/// The bay on the road below the cradle, where the jinker lays its giant in:
/// its first cell this many cells east of the shed's bottom-left one and down
/// from it, and its size in cells.
pub const BAY_CELLS: (u32, u32, u32, u32) = (1, 1, 20, 4);

/// How far into the shed, west of the cradle's first column, the giant's butt
/// lies at the head saw, in pixels.
pub const SAW_IN: f32 = 6.0;

/// The skids the cradle's giant lies on, one every this many pixels along it.
pub const SKID_EVERY: f32 = 16.0;

/// The length of the pieces the Ends row makes, in half meters: 1 m.
pub const END_HALF_METERS: u32 = 2;

/// Pieces each cut puts into stock: the giant's log in quarters.
pub const QUARTERS: u32 = 4;

/// The shortest and longest quarters, in half meters: 2 and 4 m.
pub const SHORTEST: u32 = 4;
pub const LONGEST: u32 = 8;

/// How far down and right of the shed its shadow falls (D20).
pub const SHADOW: Vec2 = vec2(4.0, 3.0);

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ShedTuning {
    /// Steps the head saw takes through a cut, `a` held: 10 strokes of 0.1 s.
    pub saw_steps: u32,
    /// Steps of each stroke, its sound on the first.
    pub stroke_steps: u32,
}

/// The saw shed, once bought: a site until the morning after, then built; and
/// the giant in its cradle, what is left of it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Shed {
    pub built: bool,
    #[serde(default)]
    pub cradle: Option<Trunk>,
    /// The oak beams on the rack.
    #[serde(default)]
    pub beams: u32,
}

/// A cut on the Saw tab.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(tag = "cut", rename_all = "snake_case")]
pub enum Cut {
    /// Quarters this long, in half meters.
    Quarters { half_meters: u32 },
    /// The crown's end, under 2 m, into short pieces.
    Ends,
    /// One oak beam, 6 m, onto the rack.
    Beam,
}

impl Cut {
    /// How long each piece it makes is, in half meters; a beam's length.
    pub fn piece(self) -> u32 {
        match self {
            Cut::Quarters { half_meters } => half_meters,
            Cut::Ends => END_HALF_METERS,
            Cut::Beam => BEAM_HALF_METERS,
        }
    }
}

/// Why a cut is refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(tag = "why", rename_all = "snake_case")]
pub enum Refusal {
    /// The stock has room for fewer than the cut's pieces.
    Room { room: u32 },
    /// The beam rack is full.
    RackFull,
}

/// The shed's bottom-left cell.
fn corner(world: &World) -> Cell {
    Cell::new(world.warehouse.col + LOT.0, world.warehouse.row + LOT.1)
}

/// The cells of a block `w` by `h` whose bottom-left cell is `corner`, in
/// reading order.
fn block(corner: Cell, (w, h): (u32, u32)) -> Vec<Cell> {
    let top = corner.row + 1 - h;
    (top..=corner.row)
        .flat_map(|row| (corner.col..corner.col + w).map(move |col| Cell::new(col, row)))
        .collect()
}

/// The shed's own cells, in reading order.
pub fn shed_cells(world: &World) -> Vec<Cell> {
    block(corner(world), SIZE)
}

/// The cradle's cells, in reading order.
pub fn cradle_cells(world: &World) -> Vec<Cell> {
    let corner = corner(world);
    block(Cell::new(corner.col + SIZE.0, corner.row), CRADLE)
}

/// The beam rack's cells, in reading order.
pub fn rack_cells(world: &World) -> Vec<Cell> {
    let corner = corner(world);
    block(Cell::new(corner.col + SIZE.0 + CRADLE.0, corner.row), RACK_CELLS)
}

/// The cells the shed makes solid: its own, and the rack's bottom row, where
/// its trestles stand. The cradle and the row above the rack stay open ground,
/// walked over like any log lying there.
pub fn solid_cells(world: &World) -> Vec<Cell> {
    let mut cells = shed_cells(world);
    let rack = rack_cells(world);
    let bottom = rack.iter().map(|cell| cell.row).max();
    cells.extend(rack.into_iter().filter(|cell| Some(cell.row) == bottom));
    cells
}

/// Whether `cell` is one of a bought shed's cradle's, where nothing is put
/// down but the giant the jinker lays in.
pub fn on_cradle(world: &World, cell: Cell) -> bool {
    world.shed.is_some() && cradle_cells(world).contains(&cell)
}

/// Every cell of the lot, the shed's, the cradle's and the rack's.
pub fn cells(world: &World) -> Vec<Cell> {
    let mut cells = shed_cells(world);
    cells.extend(cradle_cells(world));
    cells.extend(rack_cells(world));
    cells
}

/// The shed's box in the world.
pub fn shed_rect(world: &World) -> Rect {
    crate::barn::rect_of(world, &shed_cells(world))
}

/// The cradle's box in the world.
pub fn cradle_rect(world: &World) -> Rect {
    crate::barn::rect_of(world, &cradle_cells(world))
}

/// The beam rack's box in the world.
pub fn rack_rect(world: &World) -> Rect {
    crate::barn::rect_of(world, &rack_cells(world))
}

/// The beams on the rack.
pub fn beams(world: &World) -> u32 {
    world.shed.as_ref().map_or(0, |shed| shed.beams)
}

/// A beam as the grapple holds it: an oak piece of its length, `id` fresh.
pub fn beam_piece(id: u32) -> Piece {
    Piece {
        id,
        species: Species::Oak,
        tree: 0,
        half_meters: BEAM_HALF_METERS,
        crown: false,
    }
}

/// Whether `piece` is a beam: oak of a beam's length, which no other cut
/// makes.
pub fn is_beam(piece: &Piece) -> bool {
    piece.species == Species::Oak && piece.half_meters == BEAM_HALF_METERS && !piece.crown
}

/// What one beam weighs, as an oak piece of its length.
pub fn beam_kg(world: &World) -> u32 {
    world.tuning.haul.kg(Species::Oak, BEAM_HALF_METERS)
}

/// The bottom-left corner of the shed, where its sprite's origin goes.
pub fn base(world: &World) -> Vec2 {
    let rect = shed_rect(world);
    vec2(rect.x, rect.bottom())
}

/// A box of cells from the shed's corner: `(dc, dr, w, h)`, the first cell
/// `dc` east and `dr` down of the corner.
fn cell_box(world: &World, (dc, dr, w, h): (u32, u32, u32, u32)) -> Rect {
    let corner = corner(world);
    let first = world.map.cell_rect(Cell::new(corner.col + dc, corner.row + dr));
    Rect::new(first.x, first.y, first.w * w as f32, first.h * h as f32)
}

/// The zone at the shed's door.
pub fn zone(world: &World) -> Rect {
    cell_box(world, ZONE_CELLS)
}

/// The bay on the road below the cradle.
pub fn bay(world: &World) -> Rect {
    cell_box(world, BAY_CELLS)
}

/// Whether the saw shed has been bought, built or not.
pub fn owned(world: &World) -> bool {
    shop::owned(world, Item::Shed)
}

/// Whether the shed stands: bought, and a morning come since.
pub fn built(world: &World) -> bool {
    world.shed.as_ref().is_some_and(|shed| shed.built)
}

/// The giant in the cradle, if there is one.
pub fn in_cradle(world: &World) -> Option<&Trunk> {
    world.shed.as_ref()?.cradle.as_ref()
}

/// The timber the shed takes: its count, species and length in half meters.
pub fn timber(world: &World) -> (u32, Species, u32) {
    let shop = &world.tuning.shop;
    (shop.shed_pieces, Species::Pine, shop.shed_half_meters)
}

/// How many pieces of the shed's timber the stock holds.
pub fn have(world: &World) -> u32 {
    let (_, species, half_meters) = timber(world);
    (world.stock.iter()).filter(|piece| piece.species == species && piece.half_meters == half_meters).count() as u32
}

/// How many pieces of the shed's timber the stock is short of; 0 with enough.
pub fn short(world: &World) -> u32 {
    timber(world).0.saturating_sub(have(world))
}

/// The kinds of ground the lot's clearing takes away: a tree's trunk, a
/// sapling's, and grass.
const CLEARED: [&str; 3] = [crate::log_deck::GRASS_KIND, crate::trees::TRUNK_KIND, crate::planting::SAPLING_KIND];

/// What keeps the shed off its lot, if anything: the logger, the cow, a
/// vehicle, the jinker, wood lying there, or a solid cell that is not a tree
/// or a sapling, which the clearing takes.
pub fn blocker(world: &World) -> Option<Blocker> {
    let cells = cells(world);
    let lots = [shed_rect(world), cradle_rect(world), rack_rect(world)];
    let on = |rect: Rect| lots.iter().any(|lot| lot.overlaps(rect));
    if on(world.player.body.rect()) {
        return Some(Blocker::Logger);
    }
    if let Some(cow) = &world.cow
        && (on(crate::cow::body_at(cow.at())) || on(cow.sled_rect(&world.tuning.cow)))
    {
        return Some(Blocker::Cow);
    }
    let truck = world.truck.as_ref().map(|truck| truck.rect());
    let tractor = world.tractor.as_ref().map(|tractor| tractor.rect());
    if truck.into_iter().chain(tractor).any(on)
        || crate::trailer::in_the_way(world, &cells).is_some()
        || crate::jinker::in_the_way(world, &cells).is_some()
        || crate::truck_trailer::in_the_way(world, &cells).is_some()
    {
        return Some(Blocker::Vehicle);
    }
    for trunk in &world.trunks {
        if trunk.cells(&world.map).iter().any(|cell| cells.contains(cell)) {
            return Some(Blocker::Wood { trunk: trunk.id });
        }
    }
    (cells.iter().copied())
        .find(|&cell| {
            crate::decor::standing(&world.map, cell) && !world.map.kind(cell).is_some_and(|kind| CLEARED.contains(&kind))
        })
        .map(|cell| Blocker::Solid { cell })
}

/// Raises the shed on its lot: the old trees, stumps and saplings there taken
/// away as the log deck's are, the grass dirt, then the shed's and the rack's
/// trestles' cells building.
pub fn raise(world: &mut World) {
    let cells = cells(world);
    crate::log_deck::clear(world, &cells);
    let solid = solid_cells(world);
    crate::barn::raise_on(world, &solid);
}

/// Takes the shed's timber from stock, the first pieces of it that came, and
/// lays out the site: the lot cleared and solid, the shed to stand the next
/// morning. The timber, the lot and the money have been checked.
pub fn start(world: &mut World) {
    take_timber(world);
    begin(world);
}

/// Takes the shed's timber from stock, the first pieces of it that came: at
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

/// Lays out the site on a clear lot: cleared and solid, the shed to stand
/// the next morning.
pub fn begin(world: &mut World) {
    raise(world);
    world.shed = Some(Shed {
        built: false,
        cradle: None,
        beams: 0,
    });
}

/// The morning's work: a site bought the day before stands as a shed.
pub fn morning(world: &mut World, events: &mut Vec<Event>) {
    if let Some(shed) = world.shed.as_mut()
        && !shed.built
    {
        shed.built = true;
        events.push(Event::ShedBuilt);
    }
}

/// Whether the tractor, driven, has the jinker in the bay with a giant on it
/// lying along the cradle: both ends of the giant inside the bay.
pub fn in_bay(world: &World) -> bool {
    if !built(world) || !crate::tractor::driving(world) {
        return false;
    }
    let Some(jinker) = &world.jinker else { return false };
    let Some(log) = &jinker.log else { return false };
    let (butt, way) = crate::jinker::load_line(jinker);
    let tip = butt + way * (log.half_meters * crate::wood::PX_PER_M / 2) as f32;
    let bay = bay(world);
    way.y.abs() < 0.5 && bay.contains(butt) && bay.contains(tip)
}

/// How far round the bay the loaded jinker counts as near it (D89).
pub const NEAR_BAY: f32 = 24.0;

/// Whether the tractor's loaded jinker is near the shed's bay but not lined
/// up in it (D89): the hint bar then says to line up along the cradle, or
/// with the shed still a site, that it stands by morning.
pub fn near_bay(world: &World) -> bool {
    if world.shed.is_none() || !crate::tractor::driving(world) || in_bay(world) {
        return false;
    }
    let Some(jinker) = &world.jinker else { return false };
    if jinker.log.is_none() {
        return false;
    }
    let bay = bay(world);
    let near = Rect::new(bay.x - NEAR_BAY, bay.y - NEAR_BAY, bay.w + 2.0 * NEAR_BAY, bay.h + 2.0 * NEAR_BAY);
    jinker.path.rect().overlaps(near)
}

/// A fresh Shift from the seat in the bay: the giant on the jinker rolls into
/// the cradle, its butt at the head saw, or is refused with the cradle full.
pub fn lay_in(world: &mut World, events: &mut Vec<Event>) {
    if let Some(log) = in_cradle(world) {
        events.push(Event::CradleFull { log: log.id });
        return;
    }
    let Some(log) = world.jinker.as_mut().and_then(|jinker| jinker.log.take()) else { return };
    let cradle = cradle_cells(world);
    let log = Trunk {
        base: cradle[CRADLE.0 as usize],
        toward: Facing::Right,
        offset: 0,
        ..log
    };
    events.push(Event::LaidIn { log: log.id });
    if let Some(shed) = world.shed.as_mut() {
        shed.cradle = Some(log);
    }
}

/// Whether the logger is within a cell of the lot of a shed bought and not
/// yet standing: the hint bar then says it stands by morning.
pub fn near_site(world: &World) -> bool {
    if world.shed.is_none() || built(world) {
        return false;
    }
    let (w, h) = world.map.cell_size();
    let (w, h) = (w as f32, h as f32);
    let body = world.player.body.rect();
    [shed_rect(world), cradle_rect(world), rack_rect(world)]
        .iter()
        .any(|lot| Rect::new(lot.x - w, lot.y - h, lot.w + 2.0 * w, lot.h + 2.0 * h).overlaps(body))
}

/// Whether the logger stands in the zone at the shed's door.
pub fn in_zone(world: &World) -> bool {
    built(world) && world.player.body.rect().overlaps(zone(world))
}

/// The cuts the Saw tab offers for the giant in the cradle: quarters of each
/// length from 2 to 4 m that it still has, and with 6 m left a beam; or,
/// under 2 m left, its ends.
pub fn cuts(world: &World) -> Vec<Cut> {
    let Some(log) = in_cradle(world) else { return Vec::new() };
    if log.half_meters < SHORTEST {
        return vec![Cut::Ends];
    }
    let mut cuts: Vec<Cut> = (SHORTEST..=LONGEST.min(log.half_meters)).map(|half_meters| Cut::Quarters { half_meters }).collect();
    if log.half_meters >= BEAM_HALF_METERS {
        cuts.push(Cut::Beam);
    }
    cuts
}

/// The cut on the row picked, with the shed's menu open on it.
pub fn picked(world: &World) -> Option<Cut> {
    let menu = world.menu?;
    (menu.tab == crate::Tab::Saw).then(|| cuts(world).get(menu.row as usize).copied())?
}

/// How far through the cut picked the saw is, from 0 to 1; None with none.
pub fn progress(world: &World) -> Option<f32> {
    let menu = world.menu?;
    picked(world)?;
    (menu.work > 0).then(|| menu.work as f32 / world.tuning.shed.saw_steps.max(1) as f32)
}

/// The pieces `cut` would put into stock, fresh ids not yet drawn.
fn pieces(log: &Trunk, cut: Cut) -> Vec<Piece> {
    let crown = cut == Cut::Ends && log.crown;
    (0..QUARTERS)
        .map(|_| Piece {
            id: 0,
            species: log.species,
            tree: log.tree,
            half_meters: cut.piece(),
            crown,
        })
        .collect()
}

/// Why `cut` cannot be made now, if it cannot: the stock's room, or for a
/// beam the rack's.
pub fn refusal(world: &World, cut: Cut) -> Option<Refusal> {
    let log = in_cradle(world)?;
    if cut == Cut::Beam {
        return (beams(world) >= RACK).then_some(Refusal::RackFull);
    }
    let made = pieces(log, cut);
    let room = warehouse::would_take(world, &made) as u32;
    (room < made.len() as u32).then_some(Refusal::Room { room })
}

/// One step of the Saw tab, with `a` held or freshly pressed on the row
/// picked: a fresh press that cannot cut is refused, and `a` held where it can
/// works the head saw a step, a stroke heard every `stroke_steps`, and cuts on
/// the last.
pub fn work(world: &mut World, menu: &mut Menu, held: bool, fresh: bool, events: &mut Vec<Event>) {
    let Some(&cut) = cuts(world).get(menu.row as usize) else { return };
    let Some(log) = in_cradle(world).map(|log| log.id) else { return };
    if let Some(why) = refusal(world, cut) {
        if fresh {
            events.push(Event::SawRefused { log, why });
        }
        menu.work = 0;
        return;
    }
    if !held {
        return;
    }
    let tuning = &world.tuning.shed;
    menu.work += 1;
    if (menu.work - 1).is_multiple_of(tuning.stroke_steps.max(1)) {
        events.push(Event::ShedSawing { log });
    }
    if menu.work >= tuning.saw_steps.max(1) {
        menu.work = 0;
        saw(world, cut, events);
    }
}

/// Makes `cut` off the giant's butt end: its pieces into stock, or a beam
/// onto the rack, the giant shorter by its length, or gone from the cradle
/// with its ends cut.
pub fn saw(world: &mut World, cut: Cut, events: &mut Vec<Event>) {
    let Some(log) = in_cradle(world).cloned() else { return };
    if cut == Cut::Beam {
        let left = log.half_meters.saturating_sub(BEAM_HALF_METERS);
        if let Some(shed) = world.shed.as_mut() {
            shed.beams += 1;
            shed.cradle = (left > 0).then(|| Trunk {
                half_meters: left,
                ..log.clone()
            });
        }
        events.push(Event::BeamCut {
            log: log.id,
            rack: beams(world),
            left,
        });
        crate::orders::top_up(world);
        return;
    }
    let mut made = pieces(&log, cut);
    for piece in &mut made {
        piece.id = world.ids.next_id();
    }
    let count = made.len() as u32;
    let left = match cut {
        Cut::Quarters { half_meters } => log.half_meters.saturating_sub(half_meters),
        Cut::Ends | Cut::Beam => 0,
    };
    let refused = warehouse::take_in(world, made);
    debug_assert!(refused.is_empty(), "the stock's room was checked");
    if let Some(shed) = world.shed.as_mut() {
        shed.cradle = (left > 0).then(|| Trunk {
            half_meters: left,
            ..log.clone()
        });
    }
    events.push(Event::Sawn {
        log: log.id,
        pieces: count - refused.len() as u32,
        half_meters: cut.piece(),
        left,
    });
    crate::orders::top_up(world);
}

/// The sprite the shed shows: the site or the shed.
pub fn sprite(shed: &Shed) -> &'static str {
    if shed.built { "saw_shed" } else { "saw_shed_site" }
}

/// The y of the shed's foot, for the world's sort, if there is one.
pub fn foot(world: &World) -> Option<i32> {
    world.shed.as_ref().map(|_| base(world).y as i32)
}

/// The y of the cradle's foot, for the world's sort: its bottom edge.
pub fn cradle_foot(world: &World) -> Option<i32> {
    world.shed.as_ref().map(|_| cradle_rect(world).bottom() as i32)
}

/// The middle of the giant's width where it lies in the cradle, its butt at
/// the head saw, and the way it runs.
pub fn cradle_line(world: &World) -> (Vec2, Vec2) {
    let rect = cradle_rect(world);
    (vec2(rect.x - SAW_IN, rect.y + rect.h / 2.0), vec2(1.0, 0.0))
}

/// The shed's shadow, with the others.
pub fn draw_shadow(world: &World, d: &mut DrawList) {
    let Some(shed) = &world.shed else { return };
    d.sprite(sprite(shed), base(world) + SHADOW)
        .blend(Blend::Darker)
        .tag(SHED_SHADOW_TAG, 0);
}

/// The outline of the zone at the shed's door, on the ground.
pub fn draw_zone(world: &World, d: &mut DrawList) {
    if built(world) {
        d.rect_outline(zone(world), crate::warehouse::ZONE_COLOR).tag(ZONE_TAG, 0);
    }
}

/// The shed, or its site, among the figures.
pub fn draw(world: &World, d: &mut DrawList) {
    let Some(shed) = &world.shed else { return };
    d.sprite(crate::seasons::sprite_now(world, sprite(shed)), base(world)).tag(SHED_TAG, 0);
}

/// The cradle's skids, and the giant on them if there is one, among the
/// figures; on the site too, so the yard it keeps shows from the purchase.
pub fn draw_cradle(world: &World, d: &mut DrawList) {
    let Some(shed) = &world.shed else { return };
    let rect = cradle_rect(world);
    let mut x = rect.x + SKID_EVERY / 2.0;
    let mut id = 0;
    while x < rect.right() {
        d.sprite("cradle_skid", vec2(x.round(), rect.bottom())).tag(SKID_TAG, id);
        x += SKID_EVERY;
        id += 1;
    }
    draw_rack(world, shed.beams, d);
    if let Some(log) = &shed.cradle {
        let (butt, way) = cradle_line(world);
        let piece = Piece::of(log);
        crate::cow::draw_wide_log(butt, way, &piece, log.girth, (CRADLE_LOG_TAG, log.id), d);
    }
}

/// The beam rack: two trestles with a bar along them, and the beams on it,
/// squared oak stacked from the bar up, each ringed in ink and tagged by its
/// place; the trestles and the bar are tagged `RACK`.
fn draw_rack(world: &World, beams: u32, d: &mut DrawList) {
    let rect = rack_rect(world);
    let long = (BEAM_HALF_METERS * crate::wood::PX_PER_M / 2) as f32;
    let left = rect.x + ((rect.w - long) / 2.0).floor();
    let bar = rect.bottom() - 6.0;
    let [bark, bark_dark, cut_light, _] = Species::Oak.colors();
    let ink = crate::hud::BAND_COLOR;
    for x in [left + 2.0, left + long - 4.0] {
        d.rect(Rect::new(x, bar, 2.0, 5.0), bark_dark).tag(RACK_TAG, RACK);
    }
    d.rect(Rect::new(left, bar, long, 1.0), bark_dark).tag(RACK_TAG, RACK);
    for k in 0..beams {
        let top = bar - 5.0 * (k + 1) as f32;
        d.rect(Rect::new(left - 1.0, top - 1.0, long + 2.0, 6.0), ink).tag(RACK_TAG, k);
        d.rect(Rect::new(left, top, long, 1.0), cut_light).tag(RACK_TAG, k);
        d.rect(Rect::new(left, top + 1.0, long, 2.0), bark).tag(RACK_TAG, k);
        d.rect(Rect::new(left, top + 3.0, long, 1.0), bark_dark).tag(RACK_TAG, k);
    }
}

/// A shed there is has been bought, and one bought is there; its shed and
/// its rack's trestles are building, and its cradle open ground; a giant in the cradle is a giant's log with
/// some length left, in a shed built; the rack holds no more than it can, and
/// beams only once built; and the head saw, at work, works on a cut and is
/// not past its last step.
pub fn check(world: &World) -> Result<(), String> {
    if world.shed.is_some() != owned(world) {
        return Err(format!("the saw shed is {:?} but bought {}", world.shed.is_some(), owned(world)));
    }
    let raised = world.shed.is_some();
    let solid = solid_cells(world);
    for cell in cells(world) {
        let kind = world.map.kind(cell);
        if raised && (kind == Some(BUILDING_KIND)) != solid.contains(&cell) {
            return Err(format!("the saw shed's cell ({}, {}) is {kind:?}", cell.col, cell.row));
        }
    }
    if let Some(log) = in_cradle(world) {
        if !built(world) {
            return Err("a giant lies in the cradle of a saw shed not yet built".to_string());
        }
        if !crate::wood::too_big(log) || log.half_meters == 0 {
            return Err(format!("the cradle holds {log:?}, not a giant's log"));
        }
        if world.trunks.iter().any(|trunk| trunk.id == log.id) {
            return Err(format!("the cradle's giant {} also lies on the ground", log.id));
        }
    }
    if beams(world) > RACK || (beams(world) > 0 && !built(world)) {
        return Err(format!("{} beams on the rack, of {RACK}, the shed built {}", beams(world), built(world)));
    }
    if let Some(menu) = world.menu
        && menu.tab == crate::Tab::Saw
        && menu.work > 0
    {
        if picked(world).is_none() {
            return Err("the head saw works on no cut".to_string());
        }
        if menu.work >= world.tuning.shed.saw_steps {
            return Err(format!("the head saw at {} of {}", menu.work, world.tuning.shed.saw_steps));
        }
    }
    Ok(())
}
