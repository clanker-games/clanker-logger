//! The cabin (D79): a ruin on the far bank, where the map's `cabin_site` is,
//! at the end of the logging road's spur, standing from the start and never
//! bought. Before it an outlined zone takes the logs it needs to be whole, by
//! every way in the station's car takes them (carried, the sled's, the truck's
//! bed, the trailer's and the grapple's), but only those of a length it still
//! needs, any wood: `[cabin] needs`, 2 of 4 m, 3 of 2.5 m and 3 of 1.5 m. They
//! lie in a pile beside it. The last makes it whole at once, the pile used up.
//!
//! Whole, it is a second bed: a fresh `a` at its door from dusk to dawn sleeps
//! as the warehouse's Sleep row does, and a save remembers the bed, so a
//! launch wakes the logger at the cabin's door. It stores nothing else: the
//! station's train and the mill's river bring far logs home (D74, D77).

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::barn::BUILDING_KIND;
use crate::wood::Piece;
use crate::{Event, Facing, World, clock, station, town, warehouse};

/// The map's place for the cabin: the cell before its door.
pub const SITE: &str = "cabin_site";

/// The tags of the cabin, its shadow, its zone's outline and the logs piled
/// beside it.
pub const CABIN_TAG: &str = "cabin";
pub const CABIN_SHADOW_TAG: &str = "cabin_shadow";
pub const ZONE_TAG: &str = "cabin_zone";
pub const PILE_TAG: &str = "cabin_pile";

/// The cabin's footprint, solid: its top-left cell from the site's, and its
/// size. The site is the cell before its door, below the middle of its front.
pub const HOUSE: ((i32, i32), (u32, u32)) = ((-2, -4), (5, 4));
/// The zone before it that takes logs while it is a ruin.
pub const ZONE: ((i32, i32), (u32, u32)) = ((-2, 0), (5, 3));
/// Where the logs brought lie, east of it.
pub const PILE: ((i32, i32), (u32, u32)) = ((4, -4), (2, 4));

/// How near the logger's feet are to the door to sleep, in pixels.
pub const DOOR_REACH: f32 = 14.0;

/// How far down and right of the cabin its shadow falls, as the depot's.
pub const SHADOW: Vec2 = station::SHADOW;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CabinTuning {
    /// The logs it needs to be whole, a length in meters for each, by half
    /// meters, of any wood.
    pub needs: Vec<f32>,
}

impl CabinTuning {
    /// The lengths it needs, in half meters, longest first.
    pub fn half_meters(&self) -> Vec<u32> {
        let mut needs: Vec<u32> = self.needs.iter().map(|m| (m * 2.0).round() as u32).collect();
        needs.sort_by(|a, b| b.cmp(a));
        needs
    }
}

/// Which bed the logger last slept in, and wakes at after a load.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Bed {
    #[default]
    Home,
    Cabin,
}

/// The cabin: the logs brought toward it, whether it is whole, and the bed.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Cabin {
    pub logs: Vec<Piece>,
    pub whole: bool,
    pub bed: Bed,
}

/// The site's cell, if the map has one.
pub fn site(map: &Map) -> Option<Cell> {
    map.spawns_of(SITE).next()
}

/// The cells of a part, `((dc, dr), (w, h))` from the site's, in reading
/// order; none on a map without a site.
pub fn cells(map: &Map, ((dc, dr), (w, h)): ((i32, i32), (u32, u32))) -> Vec<Cell> {
    let Some(site) = site(map) else { return Vec::new() };
    let (col, row) = ((site.col as i32 + dc) as u32, (site.row as i32 + dr) as u32);
    (row..row + h).flat_map(|row| (col..col + w).map(move |col| Cell::new(col, row))).collect()
}

/// A part's box in the world; empty on a map without a site.
pub fn rect(map: &Map, part: ((i32, i32), (u32, u32))) -> Rect {
    let cells = cells(map, part);
    let (Some(first), Some(last)) = (cells.first(), cells.last()) else { return Rect::new(0.0, 0.0, 0.0, 0.0) };
    let (first, last) = (map.cell_rect(*first), map.cell_rect(*last));
    Rect::new(first.x, first.y, last.right() - first.x, last.bottom() - first.y)
}

/// Stands the cabin on its site, its cells solid: at every new game, a ruin.
pub fn stand(world: &mut World) {
    for cell in cells(&world.map, HOUSE) {
        world.map.set(cell, BUILDING_KIND);
    }
}

/// The lengths still needed, in half meters, longest first.
pub fn needed(world: &World) -> Vec<u32> {
    if world.cabin.whole {
        return Vec::new();
    }
    let mut needs = world.tuning.cabin.half_meters();
    for log in &world.cabin.logs {
        if let Some(index) = needs.iter().position(|&need| need == log.half_meters) {
            needs.remove(index);
        }
    }
    needs
}

/// Whether the cabin still needs a log of `half_meters`.
pub fn wants(world: &World, half_meters: u32) -> bool {
    needed(world).contains(&half_meters)
}

/// The zone's box.
pub fn zone(map: &Map) -> Rect {
    rect(map, ZONE)
}

/// Whether the middle of the logger's feet is in the zone of a cabin not yet
/// whole, at home.
pub fn in_zone(world: &World) -> bool {
    !world.cabin.whole && !town::here(world) && zone(&world.map).contains(world.player.body.rect().center())
}

/// Puts the piece carried, or else the log on the sled of a cow being led,
/// on the pile, or refuses it when the cabin needs none of its length.
pub fn load_piece(world: &mut World, events: &mut Vec<Event>) {
    let Some((id, half_meters)) = crate::haul::put_piece(world).map(|piece| (piece.id, piece.half_meters)) else {
        return;
    };
    if !wants(world, half_meters) {
        events.push(Event::CabinRefused { piece: id, half_meters });
        return;
    }
    let carried = world.carry.take();
    let sled = if carried.is_some() { None } else { world.cow.as_mut().and_then(|cow| cow.load.take()) };
    let Some(piece) = carried.or(sled) else { return };
    bring(world, piece, events);
}

/// Moves the logs of `from` the cabin still needs onto the pile, the first
/// first, and leaves the rest; refuses with none of them needed. Returns how
/// many moved.
pub fn take(world: &mut World, from: &mut Vec<Piece>, events: &mut Vec<Event>) -> usize {
    let Some(first) = from.first().map(|piece| (piece.id, piece.half_meters)) else { return 0 };
    let mut moved = 0;
    let mut index = 0;
    while index < from.len() {
        if wants(world, from[index].half_meters) {
            let piece = from.remove(index);
            bring(world, piece, events);
            moved += 1;
        } else {
            index += 1;
        }
    }
    if moved == 0 {
        events.push(Event::CabinRefused {
            piece: first.0,
            half_meters: first.1,
        });
    }
    moved
}

/// One log onto the pile; the last it needs makes the cabin whole.
fn bring(world: &mut World, piece: Piece, events: &mut Vec<Event>) {
    let id = piece.id;
    world.cabin.logs.push(piece);
    let left = needed(world).len() as u32;
    events.push(Event::CabinLog { piece: id, left });
    if left == 0 {
        world.cabin.logs.clear();
        world.cabin.whole = true;
        events.push(Event::CabinRepaired);
    }
}

/// The door's foot, the bottom middle of the cabin's front; none on a map
/// without a site.
pub fn door(map: &Map) -> Option<Vec2> {
    site(map)?;
    let house = rect(map, HOUSE);
    Some(vec2(house.center().x, house.bottom()))
}

/// Whether the logger, on foot at home, stands at the door of the cabin
/// whole.
pub fn at_door(world: &World) -> bool {
    world.cabin.whole
        && !town::here(world)
        && !crate::truck::riding(world)
        && door(&world.map).is_some_and(|foot| foot.distance(world.player.feet()) <= DOOR_REACH)
}

/// A fresh `a` at the door of the cabin whole sleeps there from dusk until
/// dawn, or is refused by day. Whether it was taken.
pub fn press(world: &mut World, input: &Input, events: &mut Vec<Event>) -> bool {
    if !input.newly_pressed(&world.prev_input).a || !at_door(world) {
        return false;
    }
    if clock::sleep(world, events) {
        world.cabin.bed = Bed::Cabin;
    } else {
        events.push(Event::SleepRefused);
    }
    true
}

/// The cell the logger wakes on at the cabin: the one before its door.
pub fn wake_cell(map: &Map) -> Option<Cell> {
    site(map)
}

/// Stands the logger before the cabin's door, facing down, after a load whose
/// bed is the cabin.
pub fn wake(world: &mut World) {
    if !world.cabin.whole || world.cabin.bed != Bed::Cabin {
        return;
    }
    let Some(cell) = wake_cell(&world.map) else { return };
    world.player = crate::Player::on_cell(&world.map, cell);
    world.player.facing = Facing::Down;
}

/// The cabin's base, the bottom-left of its footprint, where its sprite's
/// origin goes.
pub fn base(map: &Map) -> Vec2 {
    let house = rect(map, HOUSE);
    vec2(house.x, house.bottom())
}

/// The sprite of the cabin as it stands.
pub fn sprite(world: &World) -> &'static str {
    if world.cabin.whole { "cabin" } else { "cabin_ruin" }
}

/// Whether the cabin, its pile, its zone or its shadow may show in the view,
/// at home: the cabin is drawn only then.
pub fn in_view(world: &World) -> bool {
    if town::here(world) || site(&world.map).is_none() {
        return false;
    }
    let (house, zone, pile) = (rect(&world.map, HOUSE), zone(&world.map), rect(&world.map, PILE));
    let (left, top) = (house.x.min(zone.x), house.bottom() - 40.0);
    let all = Rect::new(left, top, pile.right() - left + SHADOW.x, zone.bottom() - top + SHADOW.y);
    all.overlaps(crate::camera::view(world.camera))
}

/// The feet of the cabin and of its pile, for the figures' order, while it
/// may show; no pile with no logs.
pub fn feet(world: &World) -> Option<(i32, Option<i32>)> {
    if !in_view(world) {
        return None;
    }
    let pile = (!world.cabin.logs.is_empty()).then(|| pile_rect(&world.map).bottom() as i32);
    Some((base(&world.map).y as i32, pile))
}

/// The pile's box: 12 by 28 in the middle of its cells, as a flatcar's.
pub fn pile_rect(map: &Map) -> Rect {
    let cells = rect(map, PILE);
    let (w, h) = (crate::rail::WIDTH as f32, crate::rail::CAR_LEN as f32);
    Rect::new(cells.center().x - w / 2.0, cells.center().y - h / 2.0, w, h)
}

/// The zone, flat on the ground, while the cabin is a ruin.
pub fn draw_ground(world: &World, d: &mut DrawList) {
    if world.cabin.whole || !in_view(world) {
        return;
    }
    d.rect_outline(zone(&world.map), warehouse::ZONE_COLOR).tag(ZONE_TAG, 0);
}

/// The cabin's shadow, with the others.
pub fn draw_shadow(world: &World, d: &mut DrawList) {
    if !in_view(world) {
        return;
    }
    d.sprite(sprite(world), base(&world.map) + SHADOW).blend(Blend::Darker).tag(CABIN_SHADOW_TAG, 0);
}

/// The cabin, among the figures.
pub fn draw_house(world: &World, d: &mut DrawList) {
    d.sprite(crate::seasons::sprite_now(world, sprite(world)), base(&world.map)).tag(CABIN_TAG, 0);
    if world.cabin.whole {
        clock::draw_panes(world, base(&world.map), &clock::CABIN_PANES, 20, d);
    }
}

/// The logs brought, lying in a pile beside it.
pub fn draw_pile(world: &World, d: &mut DrawList) {
    let pile = pile_rect(&world.map);
    for (index, piece) in world.cabin.logs.iter().enumerate() {
        let layer = (index / 2) as f32;
        let x = pile.x + if index % 2 == 0 { 3.0 } else { 9.0 };
        let long = (piece.half_meters * crate::wood::PX_PER_M / 2) as f32;
        let butt = vec2(x, (pile.bottom() - long - layer * 2.0).round());
        crate::cow::draw_log(butt, vec2(0.0, 1.0), piece, (PILE_TAG, piece.id), d);
    }
}

/// Its cells are building; the pile holds only logs it needs, and none once
/// it is whole; the bed is the cabin only once it is whole.
pub fn check(world: &World) -> Result<(), String> {
    if site(&world.map).is_none() {
        return Ok(());
    }
    if let Some(cell) = cells(&world.map, HOUSE).into_iter().find(|&cell| world.map.kind(cell) != Some(BUILDING_KIND)) {
        return Err(format!("the cabin's cell ({}, {}) is not building", cell.col, cell.row));
    }
    if world.cabin.whole && !world.cabin.logs.is_empty() {
        return Err(format!("the cabin is whole with {} logs on its pile", world.cabin.logs.len()));
    }
    let mut needs = world.tuning.cabin.half_meters();
    for log in &world.cabin.logs {
        let Some(index) = needs.iter().position(|&need| need == log.half_meters) else {
            return Err(format!("log {} of {} half meters on the cabin's pile is not needed", log.id, log.half_meters));
        };
        needs.remove(index);
    }
    if world.cabin.bed == Bed::Cabin && !world.cabin.whole {
        return Err("the bed is a cabin not yet whole".to_string());
    }
    Ok(())
}
