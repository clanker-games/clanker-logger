//! Charcoal (D86): two kilns that burn short wood into bags of charcoal.
//!
//! The old kiln stands in ruins west of the cabin on the far bank, from the
//! start and never bought, and works once the cabin is whole (D79). The big
//! kiln, sold in the warehouse's shop once the old one has fired, stands on a
//! lot on the grass south of the yard. Each takes a fuel log at least
//! `[kiln] *_fuel` long in its firebox and a charge of `*_charge` meters of
//! pieces no longer than `short`, any wood, by every way in the cabin takes
//! logs: carried, the sled's, the truck's bed, the trailer's and the grapple's.
//! The big kiln, at home, also loads from stock with `a` and empty hands.
//!
//! Full, a kiln lights at once and burns until the next morning, slept or not;
//! then its charge is `*_bags` bags of charcoal, `Good::Charcoal`, waiting
//! beside it until `a` with empty hands takes an armful into the arms. The old
//! kiln's first firing relights the ruin.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::barn::BUILDING_KIND;
use crate::haul::Armful;
use crate::wood::Piece;
use crate::{Event, Good, Item, World, shop, town, warehouse};

/// The tags of a kiln, its shadow, its zone's outline, its bags and its smoke,
/// each by the kiln's number (`Which::id`).
pub const KILN_TAG: &str = "kiln";
pub const KILN_SHADOW_TAG: &str = "kiln_shadow";
pub const ZONE_TAG: &str = "kiln_zone";
pub const BAGS_TAG: &str = "kiln_bags";
pub const SMOKE_TAG: &str = "kiln_smoke";
pub const FIRE_TAG: &str = "kiln_fire";
pub const GLOW_TAG: &str = "kiln_glow";

/// A part of a kiln: its top-left cell from its site's, and its size.
pub type Part = ((i32, i32), (u32, u32));

/// The old kiln's footprint, solid, and its zone, from the cabin's site: west
/// of the cabin, its zone below it, a cell clear of the cabin's.
pub const OLD_HOUSE: Part = ((-6, -3), (3, 3));
pub const OLD_ZONE: Part = ((-6, 0), (3, 2));
/// The big kiln's lot, solid once bought, and its zone, from the warehouse's
/// spawn: on the grass south of the yard, west of the skid road (D77).
pub const BIG_LOT: Part = ((-2, 8), (4, 3));
pub const BIG_ZONE: Part = ((-2, 11), (4, 2));

/// How far down and right of a kiln its shadow falls, as the warehouse's.
pub const SHADOW: Vec2 = crate::station::SHADOW;

/// Where the chimney's top is from a kiln's base, the smoke's start, and its
/// firebox's door, the glow's, by kiln.
pub const OLD_CHIMNEY: Vec2 = vec2(19.0, -27.0);
pub const BIG_CHIMNEY: Vec2 = vec2(26.0, -35.0);
pub const OLD_DOOR: Vec2 = vec2(12.0, -5.0);
pub const BIG_DOOR: Vec2 = vec2(16.0, -5.0);

/// Where the fire burns in each door, from the kiln's base, and the steps each
/// of its looks shows (D112).
const OLD_FIRE: Vec2 = vec2(9.0, -1.0);
const BIG_FIRE: Vec2 = vec2(12.0, -1.0);
const FIRE_STEPS: u64 = 7;

/// The bags waiting, drawn in rows on the ground before the kiln's east end,
/// each row behind the last: this many across, this far apart.
pub const BAGS_ACROSS: u32 = 3;
pub const BAG_STEP: Vec2 = vec2(6.0, -4.0);

/// The smoke: puffs this many steps apart, each living `SMOKE_LIFE` steps.
pub const SMOKE_EVERY: u32 = 24;
pub const SMOKE_LIFE: u32 = 120;
pub const SMOKE_RISE: f32 = 14.0;
pub const SMOKE_DRIFT: f32 = 9.0;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct KilnTuning {
    /// The longest piece the charge takes, in meters.
    pub short: f32,
    /// The old kiln's fuel log, at least this long, its charge, in meters of
    /// short wood, and the bags it makes.
    pub old_fuel: f32,
    pub old_charge: f32,
    pub old_bags: u32,
    /// The big kiln's.
    pub big_fuel: f32,
    pub big_charge: f32,
    pub big_bags: u32,
}

/// Meters as half meters.
fn half(meters: f32) -> u32 {
    (meters * 2.0).round() as u32
}

/// Which kiln.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Which {
    Old,
    Big,
}

impl Which {
    pub const BOTH: [Which; 2] = [Which::Old, Which::Big];

    /// Its number in tags.
    pub fn id(self) -> u32 {
        self as u32
    }
}

/// What a kiln takes and makes, in half meters.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Spec {
    pub fuel: u32,
    pub charge: u32,
    pub short: u32,
    pub bags: u32,
}

/// The spec of `which` from the tuning.
pub fn spec(world: &World, which: Which) -> Spec {
    let tuning = &world.tuning.kiln;
    let short = half(tuning.short);
    match which {
        Which::Old => Spec {
            fuel: half(tuning.old_fuel),
            charge: half(tuning.old_charge),
            short,
            bags: tuning.old_bags,
        },
        Which::Big => Spec {
            fuel: half(tuning.big_fuel),
            charge: half(tuning.big_charge),
            short,
            bags: tuning.big_bags,
        },
    }
}

/// A kiln: its fuel log, its charge, whether it burns, and the bags waiting.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Kiln {
    pub fuel: Option<Piece>,
    pub charge: Vec<Piece>,
    pub burning: bool,
    pub bags: u32,
}

impl Kiln {
    /// The charge in, in half meters.
    pub fn charged(&self) -> u32 {
        self.charge.iter().map(|piece| piece.half_meters).sum()
    }
}

/// Both kilns, and whether the old one has ever fired, which relights it and
/// puts the big one on sale.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Kilns {
    pub old: Kiln,
    pub big: Kiln,
    pub fired: bool,
}

impl Kilns {
    pub fn of(&self, which: Which) -> &Kiln {
        match which {
            Which::Old => &self.old,
            Which::Big => &self.big,
        }
    }

    pub fn of_mut(&mut self, which: Which) -> &mut Kiln {
        match which {
            Which::Old => &mut self.old,
            Which::Big => &mut self.big,
        }
    }
}

/// Why a kiln took nothing.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Refusal {
    /// The old kiln works only once the cabin is whole.
    Cabin,
    /// It burns till morning.
    Burning,
    /// Longer than the charge takes and shorter than its fuel.
    Length,
    /// A long log, and its fuel is in.
    Fuelled,
    /// A short piece, and the charge has no room for it.
    Full,
    /// Nothing in stock it takes.
    Nothing,
}

/// The place a kiln's parts are counted from: the cabin's site for the old,
/// the warehouse's spawn for the big; none on a map without a cabin's site.
pub fn site(world: &World, which: Which) -> Option<Cell> {
    match which {
        Which::Old => crate::cabin::site(&world.map),
        Which::Big => Some(world.warehouse),
    }
}

/// The cells of `part` from `which`'s site, in reading order.
pub fn cells(world: &World, which: Which, ((dc, dr), (w, h)): Part) -> Vec<Cell> {
    let Some(site) = site(world, which) else { return Vec::new() };
    let (col, row) = ((site.col as i32 + dc) as u32, (site.row as i32 + dr) as u32);
    (row..row + h).flat_map(|row| (col..col + w).map(move |col| Cell::new(col, row))).collect()
}

/// The box of `part`; empty with no site.
pub fn rect(world: &World, which: Which, part: Part) -> Rect {
    let cells = cells(world, which, part);
    let (Some(first), Some(last)) = (cells.first(), cells.last()) else { return Rect::new(0.0, 0.0, 0.0, 0.0) };
    let (first, last) = (world.map.cell_rect(*first), world.map.cell_rect(*last));
    Rect::new(first.x, first.y, last.right() - first.x, last.bottom() - first.y)
}

/// A kiln's footprint.
pub fn house(which: Which) -> Part {
    match which {
        Which::Old => OLD_HOUSE,
        Which::Big => BIG_LOT,
    }
}

/// A kiln's zone's box.
pub fn zone(world: &World, which: Which) -> Rect {
    rect(world, which, if which == Which::Old { OLD_ZONE } else { BIG_ZONE })
}

/// Whether the big kiln is the logger's.
pub fn owned(world: &World) -> bool {
    shop::owned(world, Item::Kiln)
}

/// Whether `which` stands: the old one wherever the map has the cabin's site,
/// the big one once bought.
pub fn stands(world: &World, which: Which) -> bool {
    match which {
        Which::Old => site(world, which).is_some(),
        Which::Big => owned(world),
    }
}

/// Whether `which` takes wood: the old one once the cabin is whole, the big
/// one once bought.
pub fn works(world: &World, which: Which) -> bool {
    match which {
        Which::Old => stands(world, which) && world.cabin.whole,
        Which::Big => owned(world),
    }
}

/// Stands the old kiln's ruin on its cells, solid: at every new game.
pub fn stand(world: &mut World) {
    for cell in cells(world, Which::Old, OLD_HOUSE) {
        world.map.set(cell, BUILDING_KIND);
    }
}

/// What keeps the big kiln off its lot when it is bought, if anything, as the
/// workshop's lean-to (D69).
pub fn blocker(world: &World) -> Option<crate::barn::Blocker> {
    crate::barn::lot_blocker(world, &cells(world, Which::Big, BIG_LOT))
}

/// Raises the big kiln on its lot, once it is owned.
pub fn raise(world: &mut World) {
    if owned(world) {
        let cells = cells(world, Which::Big, BIG_LOT);
        crate::barn::raise_on(world, &cells);
    }
}

/// The kiln whose zone the middle of the logger's feet is in, if one stands
/// there, at home.
pub fn at(world: &World) -> Option<Which> {
    if town::here(world) {
        return None;
    }
    let feet = world.player.body.rect().center();
    Which::BOTH.into_iter().find(|&which| stands(world, which) && zone(world, which).contains(feet))
}

/// Whether the logger is in a kiln's zone.
pub fn in_zone(world: &World) -> bool {
    at(world).is_some()
}

/// Whether `which` would take a piece of `half_meters` now: as its fuel
/// (`true`) or into its charge (`false`), or why not.
pub fn fits(world: &World, which: Which, half_meters: u32) -> Result<bool, Refusal> {
    fits_in(world, which, world.kilns.of(which), half_meters)
}

fn fits_in(world: &World, which: Which, kiln: &Kiln, half_meters: u32) -> Result<bool, Refusal> {
    if !works(world, which) {
        return Err(Refusal::Cabin);
    }
    if kiln.burning {
        return Err(Refusal::Burning);
    }
    let spec = spec(world, which);
    if half_meters <= spec.short {
        return if kiln.charged() + half_meters <= spec.charge { Ok(false) } else { Err(Refusal::Full) };
    }
    if half_meters >= spec.fuel {
        return if kiln.fuel.is_none() { Ok(true) } else { Err(Refusal::Fuelled) };
    }
    Err(Refusal::Length)
}

/// How many of `pieces`, in order, `which` would take now, and whether it
/// would be full then and light.
pub fn would_take(world: &World, which: Which, pieces: &[Piece]) -> (usize, bool) {
    let mut kiln = world.kilns.of(which).clone();
    let mut count = 0;
    for piece in pieces {
        match fits_in(world, which, &kiln, piece.half_meters) {
            Ok(true) => kiln.fuel = Some(piece.clone()),
            Ok(false) => kiln.charge.push(piece.clone()),
            Err(_) => continue,
        }
        count += 1;
    }
    (count, kiln.fuel.is_some() && kiln.charged() >= spec(world, which).charge)
}

/// Puts the piece carried, or else the log on the sled of a cow being led, in
/// the kiln whose zone the logger is in, or refuses it.
pub fn load_piece(world: &mut World, events: &mut Vec<Event>) {
    let Some(which) = at(world) else { return };
    let Some((id, half_meters)) = crate::haul::put_piece(world).map(|piece| (piece.id, piece.half_meters)) else {
        return;
    };
    let fuel = match fits(world, which, half_meters) {
        Ok(fuel) => fuel,
        Err(why) => {
            events.push(Event::KilnRefused { kiln: which, piece: Some(id), why });
            return;
        }
    };
    let carried = world.carry.take();
    let sled = if carried.is_some() { None } else { world.cow.as_mut().and_then(|cow| cow.load.take()) };
    let Some(piece) = carried.or(sled) else { return };
    put_in(world, which, piece, fuel);
    loaded(world, which, 1, events);
}

/// Moves the pieces of `from` the kiln whose zone the logger is in takes into
/// it, the first first, and leaves the rest; refuses with none of them taken.
/// Returns how many moved.
pub fn take(world: &mut World, from: &mut Vec<Piece>, events: &mut Vec<Event>) -> usize {
    let Some(which) = at(world) else { return 0 };
    take_into(world, which, from, events)
}

/// `take`, into `which`: the trailer's, whose bunks may reach its zone with
/// the logger outside it.
pub fn take_into(world: &mut World, which: Which, from: &mut Vec<Piece>, events: &mut Vec<Event>) -> usize {
    let Some(first) = from.first().map(|piece| (piece.id, piece.half_meters)) else { return 0 };
    let mut moved = 0;
    let mut index = 0;
    while index < from.len() {
        match fits(world, which, from[index].half_meters) {
            Ok(fuel) => {
                let piece = from.remove(index);
                put_in(world, which, piece, fuel);
                moved += 1;
            }
            Err(_) => index += 1,
        }
    }
    if moved == 0 {
        let why = fits(world, which, first.1).err().unwrap_or(Refusal::Full);
        events.push(Event::KilnRefused { kiln: which, piece: Some(first.0), why });
    } else {
        loaded(world, which, moved as u32, events);
    }
    moved
}

/// One piece into `which`, as fuel or into its charge.
fn put_in(world: &mut World, which: Which, piece: Piece, fuel: bool) {
    let kiln = world.kilns.of_mut(which);
    if fuel {
        kiln.fuel = Some(piece);
    } else {
        kiln.charge.push(piece);
    }
}

/// Says what `pieces` went in, and lights the kiln once it is full.
fn loaded(world: &mut World, which: Which, pieces: u32, events: &mut Vec<Event>) {
    let spec = spec(world, which);
    let kiln = world.kilns.of_mut(which);
    events.push(Event::KilnLoaded {
        kiln: which,
        pieces,
        fuel: kiln.fuel.is_some(),
        charge: kiln.charged(),
    });
    if kiln.fuel.is_some() && kiln.charged() >= spec.charge {
        kiln.burning = true;
        events.push(Event::KilnLit { kiln: which });
    }
}

/// What a fresh `a` with empty hands does in a kiln's zone.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Offer {
    /// Takes this many bags into the arms.
    Bags(u32),
    /// Loads the big kiln from stock.
    Stock,
}

/// What a fresh `a` with empty hands would do in the zone of the kiln the
/// logger is in, if anything.
pub fn offer(world: &World) -> Option<Offer> {
    let which = at(world)?;
    let kiln = world.kilns.of(which);
    if kiln.bags > 0 {
        return Some(Offer::Bags(kiln.bags.min(Good::Charcoal.armful())));
    }
    (which == Which::Big && works(world, which)).then_some(Offer::Stock)
}

/// A fresh `a` with empty hands in a kiln's zone: takes an armful of its bags,
/// or loads the big kiln from stock. Returns whether it was taken.
pub fn press(world: &mut World, input: &Input, events: &mut Vec<Event>) -> bool {
    if !input.newly_pressed(&world.prev_input).a || crate::haul::hands_full(world) {
        return false;
    }
    let Some(which) = at(world) else { return false };
    match offer(world) {
        Some(Offer::Bags(count)) => {
            world.kilns.of_mut(which).bags -= count;
            world.arms = Some(Armful { good: Good::Charcoal, count });
            events.push(Event::CharcoalTaken { kiln: which, count });
            true
        }
        Some(Offer::Stock) => {
            from_stock(world, which, events);
            true
        }
        None => false,
    }
}

/// The pieces of stock `which` would take now, by their index in stock: the
/// shortest long enough for its fuel, if it has none, then the longest that
/// fit the charge, one at a time.
pub fn from_stock_picks(world: &World, which: Which) -> Vec<usize> {
    let mut kiln = world.kilns.of(which).clone();
    let mut picks: Vec<usize> = Vec::new();
    if fits_in(world, which, &kiln, spec(world, which).fuel).is_ok() {
        let fuel = (0..world.stock.len())
            .filter(|&index| fits_in(world, which, &kiln, world.stock[index].half_meters) == Ok(true))
            .min_by_key(|&index| (world.stock[index].half_meters, std::cmp::Reverse(index)));
        if let Some(index) = fuel {
            kiln.fuel = Some(world.stock[index].clone());
            picks.push(index);
        }
    }
    loop {
        let next = (0..world.stock.len())
            .filter(|index| !picks.contains(index))
            .filter(|&index| fits_in(world, which, &kiln, world.stock[index].half_meters) == Ok(false))
            .max_by_key(|&index| (world.stock[index].half_meters, index));
        let Some(index) = next else { break };
        kiln.charge.push(world.stock[index].clone());
        picks.push(index);
    }
    picks
}

/// Loads `which` from stock with what `from_stock_picks` finds, or refuses
/// with nothing to take.
pub fn from_stock(world: &mut World, which: Which, events: &mut Vec<Event>) {
    let picks = from_stock_picks(world, which);
    if picks.is_empty() {
        let why = match fits(world, which, spec(world, which).short) {
            Err(Refusal::Burning) => Refusal::Burning,
            Err(Refusal::Cabin) => Refusal::Cabin,
            _ => Refusal::Nothing,
        };
        events.push(Event::KilnRefused { kiln: which, piece: None, why });
        return;
    }
    let mut sorted = picks.clone();
    sorted.sort_unstable_by(|a, b| b.cmp(a));
    let mut taken: Vec<(usize, Piece)> = sorted.into_iter().map(|index| (index, world.stock.remove(index))).collect();
    // Back in the order picked: the fuel first.
    taken.sort_by_key(|(index, _)| picks.iter().position(|pick| pick == index));
    for (_, piece) in taken {
        let fuel = fits(world, which, piece.half_meters) == Ok(true);
        put_in(world, which, piece, fuel);
    }
    loaded(world, which, picks.len() as u32, events);
}

/// Each kiln burning is charcoal by morning, slept or not: its charge and fuel
/// gone, its bags waiting beside it. The old kiln's first is its relighting.
pub fn morning(world: &mut World, events: &mut Vec<Event>) {
    for which in Which::BOTH {
        if !world.kilns.of(which).burning {
            continue;
        }
        let bags = spec(world, which).bags;
        let kiln = world.kilns.of_mut(which);
        *kiln = Kiln {
            bags: kiln.bags + bags,
            ..Kiln::default()
        };
        if which == Which::Old {
            world.kilns.fired = true;
        }
        events.push(Event::CharcoalMade { kiln: which, bags });
    }
}

/// The base of a kiln, the bottom-left of its footprint, where its sprite's
/// origin goes.
pub fn base(world: &World, which: Which) -> Vec2 {
    let house = rect(world, which, house(which));
    vec2(house.x, house.bottom())
}

/// The sprite of a kiln as it stands.
pub fn sprite(world: &World, which: Which) -> &'static str {
    match which {
        Which::Old if world.kilns.fired => "kiln",
        Which::Old => "kiln_ruin",
        Which::Big => "kiln_big",
    }
}

/// Whether a kiln, its zone, its shadow or its smoke may show in the view.
pub fn in_view(world: &World, which: Which) -> bool {
    if town::here(world) || !stands(world, which) {
        return false;
    }
    let (house, zone) = (rect(world, which, house(which)), zone(world, which));
    let top = house.bottom() - 48.0;
    let all = Rect::new(house.x - 24.0, top, house.w + 24.0 + SHADOW.x, zone.bottom() - top + SHADOW.y);
    all.overlaps(crate::camera::view(world.camera))
}

/// The feet of each kiln that may show, for the figures' order.
pub fn feet(world: &World) -> Vec<(i32, Which)> {
    (Which::BOTH.into_iter())
        .filter(|&which| in_view(world, which))
        .map(|which| (base(world, which).y as i32, which))
        .collect()
}

/// The zone of each kiln that works, flat on the ground.
pub fn draw_ground(world: &World, d: &mut DrawList) {
    for which in Which::BOTH {
        if works(world, which) && in_view(world, which) {
            let zone = zone(world, which);
            let inset = warehouse::ZONE_INSET;
            let outline = Rect::new(zone.x, zone.y + inset, zone.w, zone.h - inset);
            d.rect_outline(outline, warehouse::ZONE_COLOR).tag(ZONE_TAG, which.id());
        }
    }
}

/// Each kiln's shadow, with the others.
pub fn draw_shadow(world: &World, d: &mut DrawList) {
    for which in Which::BOTH {
        if in_view(world, which) {
            let at = base(world, which) + SHADOW;
            d.sprite(sprite(world, which), at).blend(Blend::Darker).tag(KILN_SHADOW_TAG, which.id());
        }
    }
}

/// A kiln among the figures, and its bags against its front.
pub fn draw(world: &World, which: Which, d: &mut DrawList) {
    let base = base(world, which);
    d.sprite(crate::seasons::sprite_now(world, sprite(world, which)), base).tag(KILN_TAG, which.id());
    if world.kilns.of(which).burning {
        // The fire in its door (D112).
        let (fire, at) = if which == Which::Old { ("kiln_fire", OLD_FIRE) } else { ("grate_fire", BIG_FIRE) };
        let frame = (crate::water::time(world) / FIRE_STEPS + u64::from(which.id())) % 4;
        d.sprite(fire, base + at).frame(frame as u32).tag(FIRE_TAG, which.id());
    }
    let house = rect(world, which, house(which));
    let bags = world.kilns.of(which).bags;
    let first = vec2(house.right() - 6.0, house.bottom() + 7.0);
    for bag in 0..bags.min(12) {
        let (col, row) = ((bag % BAGS_ACROSS) as f32, (bag / BAGS_ACROSS) as f32);
        let at = first - vec2(col * BAG_STEP.x + row * 2.0, -row * BAG_STEP.y);
        d.sprite("ware", vec2(at.x.round(), at.y.round())).frame(Good::Charcoal.frame()).tag(BAGS_TAG, which.id() * 100 + bag);
    }
}

/// The puffs of smoke rising from each burning kiln's chimney: where and how
/// big, by the clock alone, so nothing is kept.
pub fn puffs(world: &World) -> Vec<(Which, Vec2, f32)> {
    let mut puffs = Vec::new();
    for which in Which::BOTH {
        if !world.kilns.of(which).burning || !in_view(world, which) {
            continue;
        }
        let chimney = base(world, which) + if which == Which::Old { OLD_CHIMNEY } else { BIG_CHIMNEY };
        let tick = world.clock.tick + world.clock.day * 7;
        for k in 0..SMOKE_LIFE / SMOKE_EVERY {
            let age = (tick + k * SMOKE_EVERY) % SMOKE_LIFE;
            let t = age as f32 / SMOKE_LIFE as f32;
            let sway = ((tick / SMOKE_LIFE + k) % 3) as f32 - 1.0;
            let at = chimney + vec2(-SMOKE_DRIFT * t * t * 3.0 + sway * t * 2.0, -SMOKE_RISE * t * 2.5);
            let r = 1.0 + 3.0 * t.min(0.7) / 0.7 * (1.0 - t).min(0.3) / 0.3;
            puffs.push((which, vec2(at.x.round(), at.y.round()), r.max(1.0)));
        }
    }
    puffs
}

/// The smoke over every figure.
pub fn draw_smoke(world: &World, d: &mut DrawList) {
    for (index, (which, at, r)) in puffs(world).into_iter().enumerate() {
        crate::smoke::billow(at, r, index as u32, (SMOKE_TAG, which.id() * 100 + index as u32), d);
    }
}

/// The glow at each burning kiln's firebox door, for the night's lights.
pub fn glows(world: &World) -> Vec<(u32, Vec2)> {
    (Which::BOTH.into_iter())
        .filter(|&which| world.kilns.of(which).burning && stands(world, which) && !town::here(world))
        .map(|which| (which.id(), base(world, which) + if which == Which::Old { OLD_DOOR } else { BIG_DOOR }))
        .collect()
}

/// The kilns' cells are building where they stand; a charge is short pieces
/// within its room, a fuel log long enough; a kiln burns only full, and holds
/// nothing where it does not work; the old kiln is whole only once fired.
pub fn check(world: &World) -> Result<(), String> {
    for which in Which::BOTH {
        if stands(world, which)
            && let Some(cell) = (cells(world, which, house(which)).into_iter()).find(|&cell| world.map.kind(cell) != Some(BUILDING_KIND))
        {
            return Err(format!("the {which:?} kiln's cell ({}, {}) is not building", cell.col, cell.row));
        }
        let kiln = world.kilns.of(which);
        let spec = spec(world, which);
        if let Some(piece) = kiln.charge.iter().find(|piece| piece.half_meters > spec.short) {
            return Err(format!("the {which:?} kiln's charge holds piece {} of {} half meters", piece.id, piece.half_meters));
        }
        if kiln.charged() > spec.charge {
            return Err(format!("the {which:?} kiln's charge is {} half meters of {}", kiln.charged(), spec.charge));
        }
        if let Some(fuel) = &kiln.fuel
            && fuel.half_meters < spec.fuel
        {
            return Err(format!("the {which:?} kiln's fuel is {} half meters, short of {}", fuel.half_meters, spec.fuel));
        }
        if kiln.burning && (kiln.fuel.is_none() || kiln.charged() < spec.charge) {
            return Err(format!("the {which:?} kiln burns not full"));
        }
        let empty = kiln.fuel.is_none() && kiln.charge.is_empty() && !kiln.burning;
        if which == Which::Big && !owned(world) && (!empty || kiln.bags > 0) {
            return Err("the big kiln holds something unbought".to_string());
        }
    }
    if owned(world) && !world.kilns.fired {
        return Err("the big kiln is owned and the old one never fired".to_string());
    }
    Ok(())
}
