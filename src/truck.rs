//! The small truck (D39). Bought at the shop, it stands in the yard. With empty
//! hands, `a` at it gets in; driving, the arrows drive it at `speed` on any
//! ground, a diagonal on both axes at once, and `b` gets out beside it. It carries bucked pieces only, put on its bed by hand:
//! carrying a piece, `a` at the truck loads it, up to `capacity`. Driven into
//! the drop zone, `a` unloads the bed into stock, as much as the stock holds,
//! and with nothing on it to unload `a` opens the stock from the seat, to load
//! it without getting out (D119). Whole logs stay the cow's.
//!
//! At home a held `a` at it, or at its small trailer, takes its last load off
//! into the arms (D105): the last armful of goods, else the last piece light
//! enough to lift; a tap still gets in.
//!
//! Its bed takes the workshop's goods too (D59): an armful loaded by hand is
//! one load of `capacity`, and unloaded in the drop zone they go back on the
//! warehouse's shelf. Driven out the west road's end it goes to town, where it
//! keeps to the street (`errand`).
//!
//! It never gets stuck among trees. Its footprint is a box that depends only on
//! the way it faces, long along it, about the middle it turns on, and it turns
//! only where the turned box is free. Driving on, back or on a diagonal keeps
//! the box and slides it along what it meets, so it only ever passes over free
//! ground, and every place it drove through stays open behind it: nothing solid ever
//! appears where it is or was, but a sapling planted, a good set down, both
//! refused on the cells round the truck, and a gate shut (D120), refused under
//! it, which `a` opens again from the seat. So it can always go back the way it
//! came.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::player::{self, BEAT_START, BODY_H, BODY_W, STEPS_PER_S};
use crate::wood::{PX_PER_M, Piece};
use crate::turns::{self, Corner};
use crate::{Armful, Event, Facing, Item, World, felling, haul, map_rect, rail, shop, warehouse};

/// The tags of the truck, its shadow and a piece on its bed, by the piece's id.
pub const TRUCK_TAG: &str = "truck";
pub const TRUCK_SHADOW_TAG: &str = "truck_shadow";
pub const TRUCK_LOAD_TAG: &str = "truck_load";

/// The map's spawn the truck arrives on, when bought.
pub const SPAWN: &str = "truck";

/// The footprint, in whole pixels, facing along x and along y. Each has a
/// whole middle, which it turns on.
pub const ACROSS: (i32, i32) = (24, 8);
pub const ALONG: (i32, i32) = (12, 14);

/// How far down and right of the truck its shadow, its own sprite drawn darker,
/// falls (D20).
pub const SHADOW: Vec2 = vec2(3.0, 2.0);

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TruckTuning {
    /// Pixels a second along x or y, on any ground, and along each on a
    /// diagonal, as the walk (D21): 120 is 2 a step, the even beat. Grass
    /// slowed it once; the designer took that out (D43).
    pub speed: f32,
    /// Loads the bed holds: pieces, or armfuls of goods.
    pub capacity: u32,
    /// Loads the small trailer adds, once bought (D67).
    pub trailer_capacity: u32,
    /// Pixels of the truck's path between its middle and the small trailer's.
    pub trailer_gap: u32,
    /// The longest piece the bed takes from the grapple, in half meters
    /// (D60): no whole trunk.
    pub bed_half_meters: u32,
    /// Steps a U-turn on the town's street takes (D104): the side, the front,
    /// the other side, a third each.
    pub town_turn_steps: u32,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Truck {
    /// The middle of its footprint, which it turns on, in whole pixels.
    pub at: (i32, i32),
    /// The way it faces, and so drives.
    pub facing: Facing,
    /// The pieces on the bed, in the order they went on.
    pub load: Vec<Piece>,
    /// The goods on the bed, a load an armful, in the order they went on (D59).
    #[serde(default)]
    pub goods: Vec<Armful>,
    /// Where it is in town, while it is there (D59); at home, none.
    #[serde(default)]
    pub errand: Option<crate::errand::Errand>,
    /// Whether the logger is in it, driving.
    pub driven: bool,
    /// Steps `a` has been held at it with empty hands and something on the
    /// bed, until let go as a tap, which gets in, or held `lift_steps`, which
    /// takes its last load off (D105).
    #[serde(default)]
    pub press: Option<u32>,
    /// How far toward the next pixel it has gone, in sixtieths of a pixel, as
    /// the logger's walk keeps its beat.
    pub beat: u32,
    /// How far the engine is opened up (D111), from 0, idling, to `REV_STEPS`:
    /// a step up while an arrow drives it, a step down while none does.
    #[serde(default)]
    pub rev: u32,
    /// Whether the stock was opened from the seat (D119) and the truck has
    /// stood still since: `a` opens it again rather than unload.
    #[serde(default)]
    pub loading: bool,
}

impl Truck {
    /// The truck standing with its middle at `at`, facing right, empty.
    pub fn standing_at(at: (i32, i32)) -> Truck {
        Truck {
            at,
            facing: Facing::Right,
            load: Vec::new(),
            goods: Vec::new(),
            errand: None,
            driven: false,
            press: None,
            beat: BEAT_START,
            rev: 0,
            loading: false,
        }
    }

    /// Its footprint on the ground.
    pub fn rect(&self) -> Rect {
        footprint(self.at, self.facing)
    }

    /// Whether nothing is on its bed.
    pub fn empty(&self) -> bool {
        self.load.is_empty() && self.goods.is_empty()
    }

    /// The middle of its footprint.
    pub fn middle(&self) -> Vec2 {
        vec2(self.at.0 as f32, self.at.1 as f32)
    }
}

/// A vehicle's footprint, in whole pixels, facing along x and along y: the
/// truck's, or the tractor's (D56). Each has a whole middle, which it turns on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Size {
    pub across: (i32, i32),
    pub along: (i32, i32),
}

/// The truck's size.
pub const SIZE: Size = Size { across: ACROSS, along: ALONG };

impl Size {
    /// The width and height facing `facing`.
    pub fn facing(self, facing: Facing) -> (i32, i32) {
        if facing.is_across() { self.across } else { self.along }
    }
}

/// The footprint of a truck with its middle at `at`, facing `facing`.
pub fn footprint(at: (i32, i32), facing: Facing) -> Rect {
    footprint_of(SIZE, at, facing)
}

/// The footprint of a vehicle of `size` with its middle at `at`, facing `facing`.
pub fn footprint_of(size: Size, at: (i32, i32), facing: Facing) -> Rect {
    let (w, h) = size.facing(facing);
    Rect::new((at.0 - w / 2) as f32, (at.1 - h / 2) as f32, w as f32, h as f32)
}

fn body_of(rect: Rect) -> Body {
    Body::new(rect.x as i32, rect.y as i32, rect.w as i32, rect.h as i32)
}

/// Whether a footprint fits: on the map, on no solid cell.
pub fn fits(map: &Map, rect: Rect) -> bool {
    map_rect(map).contains_rect(rect) && !map.blocks(rect)
}

/// The truck, if the logger is driving it.
pub fn driven(world: &World) -> Option<&Truck> {
    world.truck.as_ref().filter(|truck| truck.driven)
}

/// Whether the logger is in the truck.
pub fn driving(world: &World) -> bool {
    driven(world).is_some()
}

/// Steps the engine takes to open up from its idle to driving, and to fall
/// back (D111).
pub const REV_STEPS: u32 = 30;

/// The level of the engine idling, of its level driven.
pub const ENGINE_IDLE: f32 = 0.6;

/// The truck's engine as heard (D111): the voice `truck_engine`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Engine {
    pub level: f32,
    pub pitch: f32,
}

/// Opens the engine up a step while an arrow drives the truck, and lets it
/// back a step while none does, or while a menu or the map screen has them.
pub fn rev(world: &mut World, input: &Input) {
    let held = world.menu.is_none() && world.overview.is_none();
    let Some(truck) = world.truck.as_mut().filter(|truck| truck.driven) else { return };
    let moving = held && (input.axis_x() != 0.0 || input.axis_y() != 0.0);
    truck.rev = if moving { (truck.rev + 1).min(REV_STEPS) } else { truck.rev.saturating_sub(1) };
}

/// The engine heard while the logger is at the wheel, at home or in town,
/// louder and higher as it opens up; none asleep, on the trip or under the
/// map screen, where the world stands still.
pub fn engine(world: &World) -> Option<Engine> {
    let truck = driven(world)?;
    if crate::clock::asleep(world) || crate::town::traveling(world) || world.overview.is_some() {
        return None;
    }
    let share = truck.rev.min(REV_STEPS) as f32 / REV_STEPS as f32;
    Some(Engine { level: ENGINE_IDLE + (1.0 - ENGINE_IDLE) * share, pitch: 1.0 + 0.3 * share })
}

/// Whether the logger is in a vehicle: the truck or the tractor (D56).
pub fn riding(world: &World) -> bool {
    driving(world) || crate::tractor::driving(world) || crate::mower::riding(world)
}

/// Whether the truck stands within the logger's reach: its footprint under
/// their feet or in front of them.
pub fn at_hand(world: &World) -> bool {
    let Some(truck) = world.truck.as_ref().filter(|truck| truck.errand.is_none()) else { return false };
    let rect = truck.rect();
    !truck.driven && (rect.overlaps(world.player.body.rect()) || rect.overlaps(felling::reach(&world.player)))
}

/// The loads on a truck's bed: each piece, and each armful of goods.
pub fn loads(truck: &Truck) -> u32 {
    (truck.load.len() + truck.goods.len()) as u32
}

/// Whether the warehouse could take anything off the truck: a piece, or goods
/// but an oak beam, which stays on (D87).
pub fn unloads(truck: &Truck) -> bool {
    !truck.load.is_empty() || truck.goods.iter().any(|load| !load.good.heavy())
}

/// Whether a fresh `a` at the wheel opens the stock, to load from the seat
/// (D119): in the drop zone with nothing to unload, or since the stock was
/// last open with the truck not moved.
pub fn opens_stock(world: &World) -> bool {
    warehouse::in_zone(world) && driven(world).is_some_and(|truck| truck.loading || !unloads(truck))
}

/// Whether the logger stands still with nothing else to do with `a`: hands
/// empty, no menu, cut or press open, no swing, no tree in reach and no piece
/// at hand, which have the press first.
pub fn idle(world: &World) -> bool {
    world.menu.is_none()
        && !haul::hands_full(world)
        && world.cut.is_none()
        && world.press.is_none()
        && world.player.chop.is_none()
        && !riding(world)
        && felling::target(&world.player, &world.map, &world.trees).is_none()
        && haul::piece_at_hand(world).is_none()
}

/// Whether the logger leads the cow, and so does not get into the truck.
pub fn leading(world: &World) -> bool {
    world.cow.as_ref().is_some_and(|cow| cow.led)
}

/// Whether a fresh `a` would get into the truck: at it, idle, the cow not led.
pub fn can_board(world: &World) -> bool {
    at_hand(world) && idle(world) && !leading(world)
}

/// Whether the truck is at hand but the cow's lead keeps the logger out of it.
pub fn held_by_lead(world: &World) -> bool {
    at_hand(world) && idle(world) && leading(world)
}

/// Whether a fresh `a`, carrying a piece or goods out of the drop zone, would
/// load them onto the bed, or be refused with the bed full: at the truck, or
/// at its small trailer (D67).
pub fn can_load(world: &World) -> bool {
    haul::hands_full(world)
        && (at_hand(world) || crate::truck_trailer::at_hand(world))
        && !warehouse::in_zone(world)
        // The garden's goods (D90) stay at home.
        && !world.arms.is_some_and(|arms| arms.good.garden())
}

/// The loads the truck holds: its bed's, and its small trailer's once bought
/// (D67).
pub fn capacity(world: &World) -> u32 {
    let tuning = &world.tuning.truck;
    let trailer = if shop::owned(world, Item::TruckTrailer) { tuning.trailer_capacity } else { 0 };
    tuning.capacity + trailer
}

/// Whether the bed, and the small trailer with it, are full.
pub fn full(world: &World) -> bool {
    world.truck.as_ref().is_some_and(|truck| loads(truck) >= capacity(world))
}

/// Stands the truck in the yard, on the map's `truck` spawn, once it is owned.
pub fn arrive(world: &mut World) {
    arrive_at(world, SPAWN);
}

/// Stands the truck on the homestead's spawn `spawn`, facing east, once it is
/// owned and not standing already: the yard's, or the west road's end, bought
/// in town (D46).
pub fn arrive_at(world: &mut World, spawn: &str) {
    if world.truck.is_some() || !shop::owned(world, Item::Truck) {
        return;
    }
    let cell = (world.map.spawns_of(spawn).next()).unwrap_or_else(|| panic!("homestead.map has a `{spawn}`"));
    let center = world.map.cell_rect(cell).center();
    world.truck = Some(Truck::standing_at((center.x as i32, center.y as i32)));
}

/// What a held `a` at the truck takes off its bed (D105).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Takes {
    /// The armful of goods at this place of `goods`.
    Goods(usize),
    /// The piece at this place of `load`.
    Piece(usize),
    /// Nothing it may lift: the last load weighs this many kilograms.
    TooHeavy(u32),
}

/// What a held `a` would take off the truck's bed: the last armful of goods
/// but an oak beam (D87), else the last piece light enough to lift, else
/// nothing, too heavy. None with nothing on it.
pub fn takes(world: &World) -> Option<Takes> {
    let truck = world.truck.as_ref()?;
    if let Some(index) = truck.goods.iter().rposition(|load| !load.good.heavy()) {
        return Some(Takes::Goods(index));
    }
    let tuning = &world.tuning.haul;
    let kg = |piece: &Piece| tuning.kg(piece.species, piece.half_meters);
    if let Some(index) = truck.load.iter().rposition(|piece| kg(piece) <= tuning.limit_kg) {
        return Some(Takes::Piece(index));
    }
    if let Some(piece) = truck.load.last() {
        return Some(Takes::TooHeavy(kg(piece)));
    }
    (!truck.goods.is_empty()).then(|| Takes::TooHeavy(crate::shed::beam_kg(world)))
}

/// Whether a held `a` would take a load off the truck (D105): at home, at the
/// truck or its small trailer, idle, with something on the bed.
pub fn can_take(world: &World) -> bool {
    !crate::town::here(world)
        && (at_hand(world) || crate::truck_trailer::at_hand(world))
        && idle(world)
        && world.truck.as_ref().is_some_and(|truck| !truck.empty() && truck.errand.is_none())
}

/// The truck's part of a step with empty hands, after felling and lifting have
/// had the buttons. A fresh `a` at it gets in, but with something on the bed it
/// starts a press (D105): let go before `lift_steps` it gets in, and held that
/// long it takes the last load off into the arms. Returns whether it used `a`.
pub fn press(world: &mut World, input: &Input, events: &mut Vec<Event>) -> bool {
    let lift = world.tuning.haul.lift_steps;
    if let Some(steps) = world.truck.as_ref().and_then(|truck| truck.press) {
        let steps = steps.saturating_add(1);
        let done = !input.a || steps >= lift;
        if let Some(truck) = world.truck.as_mut() {
            truck.press = (!done).then_some(steps);
        }
        if !input.a {
            if can_board(world) {
                board(world, events);
            }
        } else if done {
            take(world, events);
        }
        return true;
    }
    if !input.newly_pressed(&world.prev_input).a {
        return false;
    }
    if can_take(world) {
        if let Some(truck) = world.truck.as_mut() {
            truck.press = Some(1);
        }
        world.player.walk = 0;
        world.player.idle = 0;
        return true;
    }
    if !can_board(world) {
        return false;
    }
    board(world, events);
    true
}

/// Takes the truck's last load it may lift off into the arms (D105), or refuses
/// it too heavy.
pub fn take(world: &mut World, events: &mut Vec<Event>) {
    let Some(takes) = takes(world) else { return };
    let Some(truck) = world.truck.as_mut() else { return };
    match takes {
        Takes::Goods(index) => {
            let goods = truck.goods.remove(index);
            events.push(Event::TookOut {
                piece: None,
                good: Some(goods.good),
                count: goods.count,
            });
            world.arms = Some(goods);
        }
        Takes::Piece(index) => {
            let piece = truck.load.remove(index);
            events.push(Event::TookOut {
                piece: Some(piece.id),
                good: None,
                count: 1,
            });
            world.carry = Some(piece);
        }
        Takes::TooHeavy(kg) => events.push(Event::TakeRefused {
            why: warehouse::TakeRefusal::TooHeavy(kg),
        }),
    }
}

/// Gets the logger into the truck: they sit at its middle.
pub fn board(world: &mut World, events: &mut Vec<Event>) {
    let Some(truck) = world.truck.as_mut() else { return };
    truck.driven = true;
    truck.beat = BEAT_START;
    truck.rev = 0;
    seat(world);
    events.push(Event::Boarded);
}

/// Puts the logger's feet's box at the middle of the truck, inside its
/// footprint whichever way it faces.
fn seat(world: &mut World) {
    let Some(truck) = &world.truck else { return };
    seat_at(&mut world.player, truck.at, truck.facing);
}

/// Puts the logger's feet's box at `at`, the middle of a vehicle facing
/// `facing`.
pub fn seat_at(player: &mut crate::Player, at: (i32, i32), facing: Facing) {
    let (x, y) = at;
    player.body = Body::new(x - BODY_W / 2, y - BODY_H / 2, BODY_W, BODY_H);
    player.facing = facing;
    player.walk = 0;
    player.way = (0, 0);
    player.beat = BEAT_START;
}

/// Loads the piece carried, or the goods in the arms as one load, onto the
/// bed, or refuses them with the bed full.
pub fn load(world: &mut World, events: &mut Vec<Event>) {
    if let Some(arms) = world.arms {
        if full(world) {
            events.push(Event::BedFull { good: arms.good });
            return;
        }
        let Some(truck) = world.truck.as_mut() else { return };
        truck.goods.push(arms);
        world.arms = None;
        events.push(Event::GoodsLoaded {
            good: arms.good,
            count: arms.count,
            load: loads(truck),
        });
        return;
    }
    let Some(id) = world.carry.as_ref().map(|piece| piece.id) else { return };
    if full(world) {
        events.push(Event::TruckFull { piece: id });
        return;
    }
    let Some(truck) = world.truck.as_mut() else { return };
    let Some(piece) = world.carry.take() else { return };
    truck.load.push(piece);
    events.push(Event::TruckLoaded { piece: id, load: loads(truck) });
}

/// Where the logger would stand, got out: their feet below the truck, above
/// it, left of it or right of it, the first where they could stand off the
/// closed track and out of the train, facing back at the truck.
pub fn exit_spot(world: &World) -> Option<((i32, i32), Facing)> {
    let truck = world.truck.as_ref()?;
    exit_from(world, truck.rect(), truck.at)
}

/// Where the logger would stand, got out of a vehicle with footprint `rect`
/// and its middle at `at`: as `exit_spot`.
pub fn exit_from(world: &World, rect: Rect, at: (i32, i32)) -> Option<((i32, i32), Facing)> {
    let (x, y) = at;
    let (top, bottom) = (rect.y as i32, rect.bottom() as i32);
    let (left, right) = (rect.x as i32, rect.right() as i32);
    let fences = rail::fences(world);
    [
        ((x, bottom + BODY_H), Facing::Up),
        ((x, top), Facing::Down),
        ((left - BODY_W / 2, y + BODY_H / 2), Facing::Right),
        ((right + BODY_W / 2, y + BODY_H / 2), Facing::Left),
    ]
    .into_iter()
    .find(|&(feet, _)| {
        let body = crate::cow::body_at(feet);
        crate::cow::free(&world.map, feet) && !fences.iter().any(|fence| fence.overlaps(body))
    })
}

/// Gets the logger out at `exit_spot`, or refuses where there is no room.
pub fn get_out(world: &mut World, events: &mut Vec<Event>) {
    let Some((feet, facing)) = exit_spot(world) else {
        events.push(Event::GetOutRefused);
        return;
    };
    let Some(truck) = world.truck.as_mut() else { return };
    truck.driven = false;
    truck.loading = false;
    truck.beat = BEAT_START;
    world.player = crate::Player::standing_at(feet);
    world.player.facing = facing;
    events.push(Event::GotOut);
}

/// Puts what the bed holds into the warehouse, the oldest first: the pieces
/// into stock and the goods onto the shelf, as much as each has room for;
/// with no room for any of it, refuses. An oak beam stays on the bed (D87).
pub fn unload(world: &mut World, events: &mut Vec<Event>) {
    let mut shelf = world.tuning.workshop.shelf.saturating_sub(world.goods.len() as u32);
    let Some(truck) = world.truck.as_mut() else { return };
    truck.loading = false;
    let mut moved = false;
    if let Some(first) = truck.load.first().map(|piece| piece.id) {
        let load = std::mem::take(&mut truck.load);
        let before = load.len();
        let left = warehouse::take_in(world, load);
        let count = before - left.len();
        let Some(truck) = world.truck.as_mut() else { return };
        truck.load = left;
        if count == 0 {
            events.push(Event::StockFull { piece: first });
        } else {
            moved = true;
            events.push(Event::Unloaded {
                pieces: count as u32,
                stock: world.stock.len() as u32,
            });
        }
    }
    let Some(truck) = world.truck.as_mut() else { return };
    let Some(&first) = truck.goods.iter().find(|load| !load.good.heavy()) else { return };
    let mut goods = 0;
    for load in truck.goods.iter_mut().filter(|load| !load.good.heavy()) {
        let off = load.count.min(shelf);
        world.goods.extend(std::iter::repeat_n(load.good, off as usize));
        (load.count, shelf, goods) = (load.count - off, shelf - off, goods + off);
    }
    truck.goods.retain(|load| load.count > 0);
    if goods == 0 {
        if !moved {
            events.push(Event::ShelfFull { good: first.good });
        }
        return;
    }
    events.push(Event::GoodsUnloaded {
        goods,
        shelf: world.goods.len() as u32,
    });
}

/// What holds the truck back: the closed track and the train (D28), the ford,
/// which it cannot take (D47), and the tractor (D56).
pub fn fences(world: &World) -> Vec<Rect> {
    let mut fences = rail::fences(world);
    fences.extend(world.ford);
    fences.extend(world.tractor.as_ref().map(|tractor| tractor.rect()));
    fences.extend(world.mowers.riding.map(|riding| riding.rect()));
    fences
}

/// The way the truck turns to for a press of `x` and `y`: the way pressed,
/// keeping the way it faces on a diagonal that holds it. A turn across, which
/// changes its footprint, only where the turned footprint fits off the closed
/// track; failing that, the other way pressed along its own line, or none.
pub fn heading(world: &World, truck: &Truck, x: f32, y: f32) -> Option<Facing> {
    turn(world, SIZE, &fences(world), truck.at, truck.facing, x, y)
}

/// The way a vehicle of `size` at `at` facing `facing`, held back by
/// `fences`, turns to for a press of `x` and `y`: as `heading`.
pub fn turn(world: &World, size: Size, fences: &[Rect], at: (i32, i32), facing: Facing, x: f32, y: f32) -> Option<Facing> {
    let want = player::facing_for(x, y, facing);
    if want.is_across() == facing.is_across() {
        return Some(want);
    }
    let turned = footprint_of(size, at, want);
    let now = footprint_of(size, at, facing);
    let newly = fences.iter().any(|fence| fence.overlaps(turned) && !fence.overlaps(now));
    if fits(&world.map, turned) && !newly {
        return Some(want);
    }
    if facing.is_across() {
        (x < 0.0).then_some(Facing::Left).or((x > 0.0).then_some(Facing::Right))
    } else {
        (y < 0.0).then_some(Facing::Up).or((y > 0.0).then_some(Facing::Down))
    }
}

/// The bags of charcoal on the truck's bed (M20).
pub fn truck_coal(world: &World) -> u32 {
    (world.truck.iter().flat_map(|truck| &truck.goods))
        .filter(|load| load.good == crate::Good::Charcoal)
        .map(|load| load.count)
        .sum()
}

/// One step in the truck: a fresh `b` gets out; a fresh `a` opens a shut gate
/// right ahead (D120), before anything else it does; in the drop zone it
/// unloads, or with nothing to unload opens the stock (D119), the truck
/// standing still that step; and the arrows drive it, turning where it may. It
/// moves the way pressed, a diagonal on both axes at once whichever way it
/// faces (D43), so it follows a road that runs aslant; a press across it alone
/// that it cannot turn for moves it nowhere, since it does not crab.
pub fn drive(world: &mut World, input: &Input, events: &mut Vec<Event>) {
    let pressed = input.newly_pressed(&world.prev_input);
    if pressed.b {
        get_out(world, events);
        return;
    }
    let shut = crate::gate::shut_ahead(world).filter(|_| pressed.a);
    if shut.is_none() && pressed.a && opens_stock(world) {
        crate::menu::open_at_wheel(world);
        return;
    }
    if let Some(gate) = shut {
        crate::gate::toggle(world, gate, events);
    } else if pressed.a && warehouse::in_zone(world) {
        unload(world, events);
    } else if pressed.a && crate::station::in_zone(world) && (world.truck.as_ref().is_some_and(|truck| !truck.load.is_empty()) || truck_coal(world) > 0) {
        // Its pieces onto the station's flatcar (D66); goods are not shipped,
        // but its charcoal goes into the coal bin (M20).
        let mut load = world.truck.as_mut().map(|truck| std::mem::take(&mut truck.load)).unwrap_or_default();
        if !load.is_empty() {
            crate::station::take(world, &mut load, events);
        }
        if let Some(truck) = world.truck.as_mut() {
            truck.load = load;
        }
        crate::station::fuel_from_truck(world, events);
    } else if pressed.a && crate::mill::in_zone(world) && world.truck.as_ref().is_some_and(|truck| !truck.load.is_empty()) {
        // Its pieces into the mill's chute (D77); goods do not float home.
        let mut load = world.truck.as_mut().map(|truck| std::mem::take(&mut truck.load)).unwrap_or_default();
        crate::mill::take(world, &mut load, events);
        if let Some(truck) = world.truck.as_mut() {
            truck.load = load;
        }
    } else if pressed.a && crate::cabin::in_zone(world) && world.truck.as_ref().is_some_and(|truck| !truck.load.is_empty()) {
        // The pieces the cabin needs onto its pile (D79); the rest stay on.
        let mut load = world.truck.as_mut().map(|truck| std::mem::take(&mut truck.load)).unwrap_or_default();
        crate::cabin::take(world, &mut load, events);
        if let Some(truck) = world.truck.as_mut() {
            truck.load = load;
        }
    } else if pressed.a && crate::kiln::in_zone(world) && world.truck.as_ref().is_some_and(|truck| !truck.load.is_empty()) {
        // The pieces a kiln takes into it (D86); the rest stay on.
        let mut load = world.truck.as_mut().map(|truck| std::mem::take(&mut truck.load)).unwrap_or_default();
        crate::kiln::take(world, &mut load, events);
        if let Some(truck) = world.truck.as_mut() {
            truck.load = load;
        }
    } else if pressed.a
        && let Some(gate) = crate::gate::open_ahead(world, input)
    {
        crate::gate::toggle(world, gate, events);
    }
    let Some(truck) = world.truck.clone() else { return };
    let mut moved = truck.clone();
    let mut others: Vec<Rect> = world.ford.into_iter().collect();
    others.extend(world.tractor.as_ref().map(|tractor| tractor.rect()));
    others.extend(world.mowers.riding.map(|riding| riding.rect()));
    let (at, facing, beat, held_back) =
        travel(world, SIZE, &others, (truck.at, truck.facing, truck.beat), world.tuning.truck.speed, input);
    (moved.at, moved.facing, moved.beat) = (at, facing, beat);
    moved.loading &= (at, facing) == (truck.at, truck.facing);
    world.rail.held_back = held_back;
    world.truck = Some(moved);
    seat(world);
    world.player.idle = world.player.idle.saturating_add(1);
}

/// A step of a vehicle of `size` at `at`, facing `facing` on its `beat`,
/// driven at `speed` by the arrows of `input`: turning where it may, moving the
/// way pressed, a diagonal on both axes at once, held off the closed track and
/// the train, and out of `others` (the ford, the other vehicle). Its middle,
/// the way it faces and its beat after, and whether the track held it back.
pub fn travel(
    world: &World,
    size: Size,
    others: &[Rect],
    (at, facing, beat): ((i32, i32), Facing, u32),
    speed: f32,
    input: &Input,
) -> ((i32, i32), Facing, u32, bool) {
    let (x, y) = (input.axis_x(), input.axis_y());
    if (x, y) == (0.0, 0.0) {
        return (at, facing, BEAT_START, false);
    }
    let mut fences = rail::fences(world);
    fences.extend_from_slice(others);
    let Some(facing) = turn(world, size, &fences, at, facing, x, y) else {
        return (at, facing, beat, false);
    };
    let mut beat = beat + speed.round().max(0.0) as u32;
    let whole = beat / STEPS_PER_S;
    beat %= STEPS_PER_S;
    let before = body_of(footprint_of(size, at, facing));
    let mut body = before;
    let mut held_back = false;
    if whole > 0 {
        let (dx, dy) = facing.delta();
        let way = if x != 0.0 && y != 0.0 { vec2(x, y) } else { vec2(dx as f32, dy as f32) };
        world.map.move_body(&mut body, way * whole as f32);
        player::keep_on_map(&mut body, &world.map);
        held_back = rail::gate(&mut body, before, &world.map, &rail::fences(world));
        rail::gate(&mut body, before, &world.map, others);
    }
    let (w, h) = size.facing(facing);
    ((body.x + w / 2, body.y + h / 2), facing, beat, held_back)
}

/// The first of `cells` the truck stands on: no tree falls and no piece is put
/// down there.
pub fn in_the_way(world: &World, cells: &[Cell]) -> Option<Cell> {
    let rect = world.truck.as_ref()?.rect();
    (cells.iter().copied()).find(|&cell| world.map.cell_rect(cell).overlaps(rect))
}

/// Whether `cell` is under the truck or next to its footprint: no sapling goes
/// there, so the truck always has room to leave the way it came.
pub fn near_cell(world: &World, cell: Cell) -> bool {
    let Some(truck) = &world.truck else { return false };
    let (w, h) = world.map.cell_size();
    let rect = truck.rect();
    let round = Rect::new(rect.x - w as f32, rect.y - h as f32, rect.w + 2.0 * w as f32, rect.h + 2.0 * h as f32);
    world.map.cell_rect(cell).overlaps(round)
}

/// The sprite the truck shows facing `facing`: from the side, flipped to face
/// left, from the front, or from behind.
pub fn sprite(facing: Facing) -> &'static str {
    match facing {
        Facing::Left | Facing::Right => "truck_side",
        Facing::Down => "truck_front",
        Facing::Up => "truck_back",
    }
}

/// The y of the truck's foot, for the world's sort: the bottom of its
/// footprint.
pub fn foot(truck: &Truck) -> i32 {
    truck.rect().bottom() as i32
}

/// The truck's shadow: its own sprite, `SHADOW` down and right, drawn darker
/// with the other shadows.
pub fn draw_shadow(world: &World, d: &mut DrawList) {
    let Some(truck) = world.truck.as_ref().filter(|truck| truck.errand.is_none()) else { return };
    if let Some(corner) = turns::seen(world, turns::TRUCK) {
        turns::draw_shadow("truck_turn", 0, corner, truck.middle() + SHADOW, TRUCK_SHADOW_TAG, d);
        return;
    }
    d.sprite(sprite(truck.facing), truck.middle() + SHADOW)
        .flip_x(truck.facing == Facing::Left)
        .blend(Blend::Darker)
        .tag(TRUCK_SHADOW_TAG, 0);
}

/// The truck among the figures, and its bed's share of the loads over it.
pub fn draw(world: &World, d: &mut DrawList) {
    let Some(truck) = &world.truck else { return };
    if truck.errand.is_some() {
        return;
    }
    if let Some(corner) = turns::seen(world, turns::TRUCK) {
        draw_corner(&on_bed(world, truck), truck.middle(), corner, d);
        return;
    }
    d.sprite(sprite(truck.facing), truck.middle())
        .flip_x(truck.facing == Facing::Left)
        .tag(TRUCK_TAG, 0);
    crate::wheels::draw(crate::wheels::truck(truck.facing), truck.middle(), truck.facing, crate::wheels::TRUCK, d);
    if truck.driven {
        draw_driver(world, "truck_driver", truck.middle(), truck.facing, d);
    }
    draw_bed(&on_bed(world, truck), truck.middle(), &TRUCK_BED, d);
}

/// The truck's middle at `middle`, from a corner as it turns (D112), its pieces a load of logs and
/// its goods in a heap in the middle of its bed.
pub fn draw_corner(truck: &Truck, middle: Vec2, corner: Corner, d: &mut DrawList) {
    turns::draw("truck_turn", u32::from(!truck.load.is_empty()), corner, middle, TRUCK_TAG, d);
    let back = vec2(if corner.right { -4.0 } else { 4.0 }, if corner.coming { -2.0 } else { 2.0 });
    draw_heap(truck, middle, back, d);
}

/// The goods of `truck`, a truck to draw from a corner, in a heap `back` from
/// `middle` on its bed's floor or on its logs.
pub fn draw_heap(truck: &Truck, middle: Vec2, back: Vec2, d: &mut DrawList) {
    let floor = if truck.load.is_empty() { -5.0 } else { -9.0 };
    for (k, load) in truck.goods.iter().enumerate() {
        let one = Armful { good: load.good, count: 1 };
        haul::draw_armful(one, middle + back + vec2(0.0, floor - 3.0 * k as f32), TRUCK_LOAD_TAG, d);
    }
}

/// The tag of the logger seen at a wheel.
pub const DRIVER_TAG: &str = "driver";

/// The logger through a window of what they drive (D112), in their clothes for
/// the season: `sprite`'s frames are from the side, the front and behind, its
/// origin the vehicle's middle, `at`.
pub fn draw_driver(world: &World, sprite: &'static str, at: Vec2, facing: Facing, d: &mut DrawList) {
    let frame = match facing {
        Facing::Left | Facing::Right => 0,
        Facing::Down => 1,
        Facing::Up => 2,
    };
    crate::seasons::dressed(world, d, |d| {
        d.sprite(sprite, at).frame(frame).flip_x(facing == Facing::Left).tag(DRIVER_TAG, 0);
    });
}

/// The loads on the truck's bed itself, as a truck to draw: its first
/// `capacity`, the pieces before the goods. The rest ride on its small trailer
/// (D67).
pub fn on_bed(world: &World, truck: &Truck) -> Truck {
    let bed = world.tuning.truck.capacity as usize;
    let pieces = truck.load.len().min(bed);
    let goods = truck.goods.len().min(bed - pieces);
    Truck {
        load: truck.load[..pieces].to_vec(),
        goods: truck.goods[..goods].to_vec(),
        ..truck.clone()
    }
}

/// The loads past the bed's, which ride on the small trailer (D67), as a
/// truck to draw.
pub fn on_trailer(world: &World, truck: &Truck) -> Truck {
    let bed = on_bed(world, truck);
    Truck {
        load: truck.load[bed.load.len()..].to_vec(),
        goods: truck.goods[bed.goods.len()..].to_vec(),
        ..truck.clone()
    }
}

/// Where a bed's loads lie, from its middle, and their tag: the truck's, or
/// its small trailer's (D67).
#[derive(Clone, Copy, Debug)]
pub struct Bed {
    /// Seen from the side, facing right: its left end, the row the lowest
    /// piece lies on, and its length.
    pub side: (f32, f32, f32),
    /// From the front and from behind: the box the pieces' cut ends show in,
    /// which they fill from the bottom.
    pub front: Rect,
    pub back: Rect,
    /// The goods seen from the side, after the pieces, each load a frame of
    /// `ware` standing on what is under it: the first's offset from the
    /// middle toward the back, and the step to the next.
    pub goods_from: f32,
    pub goods_step: f32,
    /// The tag of a load drawn, by a piece's id.
    pub tag: &'static str,
}

/// The truck's bed: behind the cab, 16 px long.
pub const TRUCK_BED: Bed = Bed {
    side: (-14.0, -3.0, 16.0),
    front: Rect::new(-5.0, -11.0, 10.0, 4.0),
    back: Rect::new(-5.0, -7.0, 10.0, 7.0),
    goods_from: -2.0,
    goods_step: 4.0,
    tag: TRUCK_LOAD_TAG,
};

/// The loads of `truck` on `bed`, its middle at `middle`: from the side, each
/// piece lying along it, two pixels high, end to end in rows from the floor
/// (`packed`); from the
/// front or behind, their cut ends, three to a row. Then the goods, a load at
/// a time along the bed.
pub fn draw_bed(truck: &Truck, middle: Vec2, bed: &Bed, d: &mut DrawList) {
    draw_pieces(truck, middle, bed, d);
    let (_, floor, long) = bed.side;
    let rows = if truck.facing.is_across() {
        packed(&truck.load, long).iter().map(|&(row, _)| row + 1).max().unwrap_or(0)
    } else {
        truck.load.len() as u32
    };
    let top = middle.y + floor - 2.0 * rows as f32 + 1.0;
    let back = if truck.facing == Facing::Left { 1.0 } else { -1.0 };
    for (k, load) in truck.goods.iter().enumerate() {
        let along = if truck.facing.is_across() { back * (bed.goods_from + bed.goods_step * k as f32) } else { 0.0 };
        let lift = if truck.facing.is_across() { 0.0 } else { 3.0 * k as f32 };
        let one = Armful { good: load.good, count: 1 };
        haul::draw_armful(one, vec2(middle.x + along, top - lift), bed.tag, d);
    }
}

/// A piece's length on a bed `long` pixels long, seen from the side.
fn side_len(piece: &Piece, long: f32) -> f32 {
    ((piece.half_meters * PX_PER_M / 2) as f32).min(long).max(1.0)
}

/// Where each of `pieces` lies on a bed `long` pixels long seen from the
/// side: its row up from the floor, and how far it lies from the cab's end.
/// Each goes on the lowest row with room for it, end to end after the ones
/// already there, so short logs lie in a low, even load and not one to a
/// row in a stair of them.
pub fn packed(pieces: &[Piece], long: f32) -> Vec<(u32, f32)> {
    let mut used: Vec<f32> = Vec::new();
    (pieces.iter())
        .map(|piece| {
            let len = side_len(piece, long);
            let row = match used.iter().position(|&taken| taken + len <= long) {
                Some(row) => row,
                None => {
                    used.push(0.0);
                    used.len() - 1
                }
            };
            let from = used[row];
            used[row] += len;
            (row as u32, from)
        })
        .collect()
}

fn draw_pieces(truck: &Truck, middle: Vec2, bed: &Bed, d: &mut DrawList) {
    if truck.facing.is_across() {
        let (left, floor, long) = bed.side;
        for (piece, (row, from)) in truck.load.iter().zip(packed(&truck.load, long)) {
            let len = side_len(piece, long);
            let x = if truck.facing == Facing::Right {
                middle.x + left + long - from - len
            } else {
                middle.x - left - long + from
            };
            let y = middle.y + floor - 2.0 * row as f32;
            let tag = (bed.tag, piece.id);
            let [bark_light, bark_dark, cut_light, _] = piece.species.colors();
            d.rect(Rect::new(x, y - 1.0, len, 1.0), bark_light).tag(tag.0, tag.1);
            d.rect(Rect::new(x, y, len, 1.0), bark_dark).tag(tag.0, tag.1);
            d.rect(Rect::new(x, y - 1.0, 1.0, 2.0), cut_light).tag(tag.0, tag.1);
            d.rect(Rect::new(x + len - 1.0, y - 1.0, 1.0, 2.0), cut_light).tag(tag.0, tag.1);
        }
        return;
    }
    let ends = if truck.facing == Facing::Down { bed.front } else { bed.back };
    for (k, piece) in truck.load.iter().enumerate() {
        let (col, row) = ((k % 3) as f32, (k / 3) as f32);
        let at = middle + vec2(ends.x + 1.0 + 3.0 * col, ends.bottom() - 2.0 - 2.0 * row);
        let [.., cut_light, cut_dark] = piece.species.colors();
        d.rect(Rect::new(at.x, at.y, 2.0, 2.0), cut_dark).tag(bed.tag, piece.id);
        d.rect(Rect::new(at.x, at.y, 1.0, 1.0), cut_light).tag(bed.tag, piece.id);
    }
}

/// The footprint, in the debug layer.
pub fn draw_debug(world: &World, d: &mut DrawList) {
    let Some(truck) = &world.truck else { return };
    d.debug().rect_outline(truck.rect(), Color::CYAN);
}

/// A truck there is has been bought; its footprint fits; its bed holds no more
/// than its capacity, of pieces the logger could lift; and driving, the logger
/// sits at its middle with nothing else under way but, in the drop zone, the
/// stock open to load it (D119).
pub fn check(world: &World) -> Result<(), String> {
    let Some(truck) = &world.truck else { return Ok(()) };
    if !shop::owned(world, Item::Truck) {
        return Err("a truck that was never bought".to_string());
    }
    let rect = truck.rect();
    if !fits(&world.map, rect) {
        return Err(format!("the truck at {:?} facing {:?} is off the map or on a solid cell", truck.at, truck.facing));
    }
    let capacity = capacity(world);
    if loads(truck) > capacity {
        return Err(format!("{} loads on the truck, over its {capacity}", loads(truck)));
    }
    if truck.press.is_some() && (truck.driven || haul::hands_full(world)) {
        return Err("a press at the truck while driving it or with full hands".to_string());
    }
    if let Some(load) = truck.goods.iter().find(|load| load.count == 0 || load.count > load.good.armful()) {
        return Err(format!("a load of {} {:?} on the truck, an armful being {}", load.count, load.good, load.good.armful()));
    }
    if truck.loading && !(truck.driven && warehouse::in_zone(world)) {
        return Err("the truck loading from the seat with nobody in it, or out of the drop zone".to_string());
    }
    if truck.driven && !crate::town::traveling(world) {
        let seat = world.player.body.rect().center();
        let middle = crate::errand::middle(world).unwrap_or(truck.middle());
        if seat != middle {
            return Err(format!("driving with the logger at {seat:?}, not the truck's middle {middle:?}"));
        }
        let menu = world.menu.is_some_and(|menu| match menu.store {
            crate::Store::Truck => false,
            crate::Store::Warehouse => !warehouse::in_zone(world),
            _ => true,
        });
        if haul::hands_full(world) || world.cut.is_some() || menu || world.player.chop.is_some() {
            return Err("driving while carrying, cutting, in the menu or swinging".to_string());
        }
    }
    crate::errand::check(world)
}
