//! The mill (D77): a late purchase on the river's north bank at the far east,
//! below the hill road's southern landing, that sends logs home down the
//! river. Before it is bought a sign stands in its yard, and a fresh `a` there
//! pays the tuning's price for it (`Item::Mill`), as at the station's sign; it
//! stands at once, its yard cleared to dirt as the log deck is: the mill, a
//! loading zone beside it outlined as the warehouse's drop zone is, and a
//! chute from the zone down into the water. The sign stands at the head of the
//! yard, on the landing's open dirt where the hill road ends, so no crown
//! hides it (D78). There is no zone on the south bank (D83): maple comes
//! over the river some other way.
//!
//! The zone takes logs as the station's does: the piece carried, the sled's
//! log, the trailer's logs, the grapple's log, and the pieces on the truck's
//! bed, of any length, whole trunks too, as long as the river and the boom's
//! landing have room for one more (`room`). Each slides down the chute into
//! the river in turn, once the log before it has floated clear of the chute's
//! mouth, and floats west with the current at `drift` pixels a second along
//! the river's middle, under the bridge and the trestle and over the ford,
//! a log no nearer than `GAP` behind the one ahead, to the boom below the
//! barn (`boom`), where it is hauled onto the landing. The mill's logs, in the
//! chute and afloat, are kept in a save; the morning that sleep brings lands
//! them all, as many as the landing has room for, and the rest wait at the
//! boom.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::barn::{BUILDING_KIND, Blocker};
use crate::station::Offer;
use crate::wood::{PX_PER_M, Piece};
use crate::{Event, Item, World, boom, cow, rail, river, shop, town, water};

/// A part's box in cells, `((dc, dr), (w, h))` from the mill's site.
pub type Part = ((i32, i32), (u32, u32));

/// The map's places the mill's site is found from: the hill road's landings,
/// the one furthest south, nearest the river.
pub const SITE: &str = "landing";

/// The yard, cleared when the mill is bought: from the landing's south edge
/// down to the river's bank.
pub const YARD: Part = ((0, 3), (26, 17));
/// The mill's footprint, solid.
pub const HOUSE: Part = ((18, 13), (5, 4));
/// The loading zone west of it.
pub const ZONE: Part = ((11, 13), (5, 5));
/// The chute from the zone's foot down to the water, drawn flat and walked.
pub const CHUTE: Part = ((12, 18), (3, 2));
/// The sign's cell, at the head of the yard on the landing's dirt, clear of
/// every crown (D78).
pub const SIGN: (i32, i32) = (3, 3);

/// How near the logger's feet are to the sign's foot to pay at it, in pixels.
pub const SIGN_REACH: f32 = 14.0;

/// The pixels kept between a floating log and the one ahead of it.
pub const GAP: f32 = 4.0;

/// The river's middle, along the drive, is looked for south of this row.
pub const COURSE_FROM: u32 = 100;
/// The river's middle is the mean of the middles of this many columns either
/// side, so a log floats down it smoothly.
pub const SMOOTH: i32 = 6;

/// How far down and right the mill's shadow falls.
pub const SHADOW: Vec2 = vec2(4.0, 3.0);

/// The tags of the mill, its shadow, the zone's outline, the chute, the logs
/// afloat and the sign.
pub const MILL_TAG: &str = "mill";
pub const MILL_SHADOW_TAG: &str = "mill_shadow";
pub const ZONE_TAG: &str = "mill_zone";
pub const CHUTE_TAG: &str = "mill_chute";
pub const AFLOAT_TAG: &str = "afloat";
pub const SIGN_TAG: &str = "mill_sign";

/// The chute's planks and rails.
const PLANK: Color = Color::hex(0x85603f);
const PLANK_DARK: Color = Color::hex(0x5c3f2f);
const RAIL_COLOR: Color = Color::hex(0x36262a);

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MillTuning {
    /// Logs the boom's landing holds, and so the river and the landing together.
    pub landing: u32,
    /// Pixels a second a log floats down the river.
    pub drift: f32,
}

/// A log on the river: the piece, and the x of its west end, its nose.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Float {
    pub piece: Piece,
    pub x: f32,
}

/// The mill, once bought: the logs waiting in its chute, the first loaded
/// first, and those afloat, the furthest west first.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Mill {
    pub chute: Vec<Piece>,
    pub afloat: Vec<Float>,
}

/// Whether the mill has been bought.
pub fn owned(world: &World) -> bool {
    shop::owned(world, Item::Mill)
}

/// The site's cell: the southern landing's, if the map has one.
pub fn site(map: &Map) -> Option<Cell> {
    map.spawns_of(SITE).max_by_key(|cell| (cell.row, cell.col))
}

/// A part's cells, in reading order; none on a map without a site.
pub fn cells(map: &Map, ((dc, dr), (w, h)): Part) -> Vec<Cell> {
    let Some(site) = site(map) else { return Vec::new() };
    let (col, row) = ((site.col as i32 + dc) as u32, (site.row as i32 + dr) as u32);
    (row..row + h).flat_map(|row| (col..col + w).map(move |col| Cell::new(col, row))).collect()
}

/// A part's box in the world; empty on a map without a site.
pub fn rect(map: &Map, part: Part) -> Rect {
    let cells = cells(map, part);
    let (Some(first), Some(last)) = (cells.first(), cells.last()) else { return Rect::new(0.0, 0.0, 0.0, 0.0) };
    let (first, last) = (map.cell_rect(*first), map.cell_rect(*last));
    Rect::new(first.x, first.y, last.right() - first.x, last.bottom() - first.y)
}

/// The loading zone's box.
pub fn zone(map: &Map) -> Rect {
    rect(map, ZONE)
}

/// The chute's box.
pub fn chute(map: &Map) -> Rect {
    rect(map, CHUTE)
}

/// Whether the middle of the logger's feet is in the loading zone of a mill
/// bought, at home.
pub fn in_zone(world: &World) -> bool {
    let middle = world.player.body.rect().center();
    world.mill.is_some() && !town::here(world) && zone(&world.map).contains(middle)
}

/// The logs the mill has sent off and not landed: in the chute and afloat.
pub fn river(world: &World) -> usize {
    world.mill.as_ref().map_or(0, |mill| mill.chute.len() + mill.afloat.len())
}

/// The logs the river and the landing hold together, the landing's capacity.
pub fn capacity(world: &World) -> u32 {
    boom::capacity(world)
}

/// The logs the mill takes now: the landing's capacity less what is on the
/// river and on the landing.
pub fn room(world: &World) -> usize {
    (capacity(world) as usize).saturating_sub(river(world) + boom::logs(world))
}

/// The sign's foot, the bottom middle of its cell; none on a map without a
/// site.
pub fn sign(map: &Map) -> Option<Vec2> {
    let site = site(map)?;
    let cell = Cell::new((site.col as i32 + SIGN.0) as u32, (site.row as i32 + SIGN.1) as u32);
    let rect = map.cell_rect(cell);
    Some(vec2(rect.x + rect.w / 2.0, rect.bottom()))
}

/// Whether the logger, at home, stands at the sign of a mill not bought.
pub fn at_sign(world: &World) -> bool {
    !town::here(world)
        && !owned(world)
        && sign(&world.map).is_some_and(|foot| foot.distance(world.player.feet()) <= SIGN_REACH)
}

/// What `a` would do at the sign, if the logger stands at it.
pub fn offer(world: &World) -> Option<Offer> {
    if !at_sign(world) {
        return None;
    }
    if crate::roped::waiting(world, Item::Mill) {
        return Some(Offer::Roped(Item::Mill));
    }
    let price = Item::Mill.price(&world.tuning.shop);
    Some(if world.money >= price { Offer::Buy(price) } else { Offer::Poor(price - world.money) })
}

/// A fresh `a` at the sign buys the mill, or is refused. Whether it was taken.
pub fn press(world: &mut World, input: &Input, events: &mut Vec<Event>) -> bool {
    if !input.newly_pressed(&world.prev_input).a || !at_sign(world) {
        return false;
    }
    shop::buy(world, Item::Mill, events);
    true
}

/// What keeps the mill off its footprint: anyone or anything on it but a
/// standing tree or a sapling, which the yard's clearing takes away.
pub fn blocker(world: &World) -> Option<Blocker> {
    let cleared = [crate::trees::TRUNK_KIND, crate::planting::SAPLING_KIND];
    let house: Vec<Cell> = (cells(&world.map, HOUSE).into_iter())
        .filter(|&cell| !world.map.kind(cell).is_some_and(|kind| cleared.contains(&kind)))
        .collect();
    crate::station::blocker_on(world, &house)
}

/// Stands the mill: its yard cleared, its footprint solid, the mill's logs
/// none unless it stood already, and the boom's landing and road laid.
pub fn build(world: &mut World) {
    let yard = cells(&world.map, YARD);
    crate::log_deck::clear(world, &yard);
    let house = cells(&world.map, HOUSE);
    for &cell in &house {
        world.map.set(cell, BUILDING_KIND);
    }
    crate::cow::forget(world, &house);
    crate::barn::move_animals(world);
    if world.mill.is_none() {
        world.mill = Some(Mill::default());
    }
    boom::lay(world);
}

/// Puts the piece carried, or else the log on the sled of a cow being led,
/// into the chute, or refuses it when the river has no room.
pub fn load_piece(world: &mut World, events: &mut Vec<Event>) {
    let Some(id) = crate::haul::put_piece(world).map(|piece| piece.id) else { return };
    if room(world) == 0 {
        events.push(Event::MillFull { piece: id });
        return;
    }
    let carried = world.carry.take();
    let sled = if carried.is_some() { None } else { world.cow.as_mut().and_then(|cow| cow.load.take()) };
    let Some(piece) = carried.or(sled) else { return };
    let Some(mill) = world.mill.as_mut() else { return };
    mill.chute.push(piece);
    let river = river(world) as u32;
    events.push(Event::MillLoaded { piece: id, river });
}

/// Moves logs from `from`, the oldest first, into the chute, as many as the
/// river has room for, or refuses with none. Returns how many moved.
pub fn take(world: &mut World, from: &mut Vec<Piece>, events: &mut Vec<Event>) -> usize {
    let room = room(world);
    let Some(first) = from.first().map(|piece| piece.id) else { return 0 };
    if room == 0 {
        events.push(Event::MillFull { piece: first });
        return 0;
    }
    let Some(mill) = world.mill.as_mut() else { return 0 };
    let count = room.min(from.len());
    mill.chute.extend(from.drain(..count));
    let river = river(world) as u32;
    events.push(Event::MillLoaded { piece: first, river });
    count
}

/// Whether `cell` is the river's, or what crosses it: water, the ford, the
/// bridge's deck and gap, the trestle.
pub fn wet(map: &Map, cell: Cell) -> bool {
    matches!(
        map.kind(cell),
        Some(water::WATER_KIND | river::FORD_KIND | river::BRIDGE_KIND | river::GAP_KIND | rail::TRESTLE_KIND)
    )
}

/// The y of the river's middle at each column of the map, in pixels: the
/// middle of the first run of its cells south of `COURSE_FROM`, the mean of
/// `SMOOTH` columns either side.
pub fn course(map: &Map) -> Vec<f32> {
    let (_, h) = map.cell_size();
    let middles: Vec<Option<f32>> = (0..map.width())
        .map(|col| {
            let mut rows = (COURSE_FROM..map.height()).skip_while(|&row| !wet(map, Cell::new(col, row)));
            let top = rows.next()?;
            let bottom = rows.take_while(|&row| wet(map, Cell::new(col, row))).last().unwrap_or(top);
            Some((top + bottom + 1) as f32 / 2.0 * h as f32)
        })
        .collect();
    (0..map.width() as i32)
        .map(|col| {
            let near: Vec<f32> = (col - SMOOTH..=col + SMOOTH)
                .filter_map(|c| usize::try_from(c).ok().and_then(|c| middles.get(c).copied().flatten()))
                .collect();
            if near.is_empty() { 0.0 } else { near.iter().sum::<f32>() / near.len() as f32 }
        })
        .collect()
}

/// The river's middle at `x`, between the columns' middles.
pub fn y_at(map: &Map, course: &[f32], x: f32) -> f32 {
    let (w, _) = map.cell_size();
    let at = (x / w as f32 - 0.5).max(0.0);
    let col = (at.floor() as usize).min(course.len().saturating_sub(1));
    let next = (col + 1).min(course.len().saturating_sub(1));
    let share = (at - col as f32).clamp(0.0, 1.0);
    course[col] * (1.0 - share) + course[next] * share
}

/// A piece's length in pixels.
pub fn length(piece: &Piece) -> f32 {
    (piece.half_meters * PX_PER_M / 2) as f32
}

/// The x a log slides into the river at: the middle of the chute.
pub fn mouth(map: &Map) -> f32 {
    rect(map, CHUTE).center().x
}

/// The river's part of a step: each log afloat floats west toward the boom,
/// or behind the one ahead; the chute's first slides in once the last afloat
/// is clear of its mouth; and the log at the boom is hauled onto the landing
/// if it has room.
pub fn step(world: &mut World, events: &mut Vec<Event>) {
    let Some(mill) = world.mill.as_ref() else { return };
    if mill.chute.is_empty() && mill.afloat.is_empty() {
        return;
    }
    let speed = world.tuning.mill.drift / 60.0;
    let (stop, mouth) = (boom::stop_x(world), mouth(&world.map));
    let Some(mill) = world.mill.as_mut() else { return };
    let mut ahead = stop;
    for float in &mut mill.afloat {
        if float.x > ahead {
            float.x = (float.x - speed).max(ahead);
        }
        ahead = float.x + length(&float.piece) + GAP;
    }
    let clear = mill.afloat.last().is_none_or(|last| last.x + length(&last.piece) + GAP <= mouth);
    if clear && !mill.chute.is_empty() {
        let piece = mill.chute.remove(0);
        events.push(Event::Launched { piece: piece.id });
        mill.afloat.push(Float { piece, x: mouth });
    }
    let at_boom = mill.afloat.first().is_some_and(|float| float.x <= stop);
    if at_boom {
        let head = world.mill.as_ref().map(|mill| mill.afloat[0].piece.clone());
        let Some(head) = head else { return };
        if let Some(trunk) = boom::spots(world, std::slice::from_ref(&head)).pop() {
            world.trunks.push(trunk);
            if let Some(mill) = world.mill.as_mut() {
                mill.afloat.remove(0);
            }
            events.push(Event::Landed { pieces: 1, landing: boom::logs(world) as u32 });
        }
    }
}

/// The logs at the boom, `pieces` in order, waiting one behind another.
pub fn queue(world: &mut World, pieces: Vec<Piece>) {
    let mut x = boom::stop_x(world);
    let Some(mill) = world.mill.as_mut() else { return };
    mill.chute.clear();
    mill.afloat = pieces
        .into_iter()
        .map(|piece| {
            let float = Float { x, piece };
            x += length(&float.piece) + GAP;
            float
        })
        .collect();
}

/// Every log of the mill's, in the order it would land: afloat, the furthest
/// west first, then the chute's.
pub fn all(world: &World) -> Vec<Piece> {
    let Some(mill) = &world.mill else { return Vec::new() };
    (mill.afloat.iter().map(|float| float.piece.clone())).chain(mill.chute.iter().cloned()).collect()
}

/// The morning's landing: every log of the mill's lands, as many as the
/// landing has room for, and the rest wait at the boom.
pub fn morning(world: &mut World, events: &mut Vec<Event>) {
    let pieces = all(world);
    if pieces.is_empty() {
        return;
    }
    let spots = boom::spots(world, &pieces);
    let landed = spots.len();
    world.trunks.extend(spots);
    queue(world, pieces[landed..].to_vec());
    if landed > 0 {
        events.push(Event::Landed { pieces: landed as u32, landing: boom::logs(world) as u32 });
    }
}

/// The sign's foot, for the figures' order, while the mill is not bought.
pub fn sign_foot(world: &World) -> Option<i32> {
    (!owned(world)).then(|| sign(&world.map)).flatten().map(|foot| foot.y as i32)
}

/// The sign, among the figures, while the mill is not bought.
pub fn draw_sign(world: &World, d: &mut DrawList) {
    if let Some(foot) = sign(&world.map).filter(|_| !owned(world)) {
        d.sprite(crate::seasons::sprite_now(world, "bridge_sign"), foot).tag(SIGN_TAG, 0);
    }
}

/// The mill's base, the bottom-left of its footprint, where its sprite's
/// origin goes.
pub fn house_base(map: &Map) -> Vec2 {
    let house = rect(map, HOUSE);
    vec2(house.x, house.bottom())
}

/// The mill's foot, for the figures' order, once it stands.
pub fn foot(world: &World) -> Option<i32> {
    world.mill.as_ref()?;
    Some(house_base(&world.map).y as i32)
}

/// The chute and the zone, flat on the ground, once the mill stands, and the
/// logs afloat in `view`, on the water: hidden under the bridge's deck and
/// the trestle column by column as they pass, and rising and falling a pixel
/// with the wave.
pub fn draw_ground(world: &World, view: Rect, d: &mut DrawList) {
    let Some(mill) = &world.mill else { return };
    if town::here(world) {
        return;
    }
    let map = &world.map;
    draw_chute(chute(map), d);
    crate::marks::zone(world, zone(map), (ZONE_TAG, 0), d);
    if mill.afloat.is_empty() {
        return;
    }
    let course = course(map);
    let time = water::time(world);
    for float in &mill.afloat {
        let long = length(&float.piece);
        if float.x > view.right() || float.x + long < view.x {
            continue;
        }
        let middle = float.x + long / 2.0;
        let y = y_at(map, &course, middle);
        let bob = if water::lifted(middle as i32, time) { 1.0 } else { 0.0 };
        let butt = vec2(float.x.round(), (y - bob).round());
        let shows = |x: i32| !decked(map, vec2(x as f32 + 0.5, y));
        cow::draw_log_east(butt, &float.piece, &shows, (AFLOAT_TAG, float.piece.id), d);
    }
}

/// Whether `at` is under a deck over the river: the bridge's or the
/// trestle's, which a log afloat passes under column by column.
pub fn decked(map: &Map, at: Vec2) -> bool {
    let kind = map.cell_at(at).and_then(|cell| map.kind(cell));
    matches!(kind, Some(river::BRIDGE_KIND | rail::TRESTLE_KIND))
}

/// The chute's planks and rails, the rails running 3 pixels on down into the
/// water.
fn draw_chute(chute: Rect, d: &mut DrawList) {
    d.rect(chute, PLANK).tag(CHUTE_TAG, 0);
    let mut y = chute.y + 3.0;
    while y < chute.bottom() {
        d.rect(Rect::new(chute.x, y, chute.w, 1.0), PLANK_DARK).tag(CHUTE_TAG, 0);
        y += 4.0;
    }
    for x in [chute.x, chute.right() - 2.0] {
        d.rect(Rect::new(x, chute.y, 2.0, chute.h + 3.0), RAIL_COLOR).tag(CHUTE_TAG, 0);
    }
}

/// The mill's shadow, with the others.
pub fn draw_shadow(world: &World, d: &mut DrawList) {
    if world.mill.is_none() || town::here(world) {
        return;
    }
    d.sprite("mill", house_base(&world.map) + SHADOW).blend(Blend::Darker).tag(MILL_SHADOW_TAG, 0);
}

/// The mill, among the figures.
pub fn draw_house(world: &World, d: &mut DrawList) {
    d.sprite(crate::seasons::sprite_now(world, "mill"), house_base(&world.map)).tag(MILL_TAG, 0);
}

/// A mill there is has been bought, and one bought is there; its footprint
/// is building; no log is both in the chute and afloat, and the logs afloat
/// lie west of one another in order.
pub fn check(world: &World) -> Result<(), String> {
    if world.mill.is_some() != owned(world) {
        return Err(format!("the mill is {} but bought {}", world.mill.is_some(), owned(world)));
    }
    let Some(mill) = &world.mill else { return Ok(()) };
    let map = &world.map;
    if let Some(cell) = cells(map, HOUSE).into_iter().find(|&cell| map.kind(cell) != Some(BUILDING_KIND)) {
        return Err(format!("the mill's cell ({}, {}) is not building", cell.col, cell.row));
    }
    for pair in mill.afloat.windows(2) {
        if pair[1].x < pair[0].x + length(&pair[0].piece) + GAP - 0.01 {
            return Err(format!("log {} floats into log {}", pair[1].piece.id, pair[0].piece.id));
        }
    }
    Ok(())
}
