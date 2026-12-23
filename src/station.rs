//! The rail station (D7, D66), a late purchase on its site far south on the
//! line, over the river, that ships logs home and never the logger. Before it
//! is bought a sign stands on the site, and a fresh `a` there pays the
//! tuning's price for it (`Item::Station`), as at the bridge's sign; it stands
//! at once: a depot, and between it and the line a siding with a flatcar on
//! it and a loading zone beside the car, outlined as the warehouse's drop
//! zone is.
//!
//! The zone takes logs onto the car as the drop zone takes them into stock:
//! the piece carried, the sled's log, the trailer's logs, the grapple's log,
//! and the pieces on the truck's bed, up to `capacity` logs of any length,
//! whole trunks too. Goods are not shipped.
//!
//! Every northbound train stops at the station if the car has logs on it when
//! it comes and the log deck at home has room for one, its last car beside
//! the station's, waits `wait` seconds, and takes as many as the deck has room
//! for, drawn on its last car (`Train::cargo`). It stops again at the log deck
//! by the homestead's crossing (D74) and lays them there, for the logger to
//! bring the rest of the way; what no longer fits sells as scrap. A train the
//! night takes away with sleep lays its logs on the deck at the morning. The
//! car's logs are kept in a save. Buying the station lays the deck.
//!
//! The sign stays once the station stands and sells a second flatcar and
//! then a third (D85), `Item::StationCar2` and `Item::StationCar3`, each
//! taking `capacity` logs more. They stand coupled north of the first on a
//! longer siding, `CAR_LEN` apart as the train's cars are, so a train's last
//! cars stop beside them; the zone stretches north beside them, and their
//! cells are cleared of the woods as the log deck's are. The cars' logs are
//! one list, the first car's `capacity` first, then the second's.
//!
//! The train runs on charcoal (M20). A coal bin by the depot holds
//! `coal_bags` bags, shown as bags in a row in the zone, and each bag runs
//! `coal_trips` trains: a train that takes logs off the car burns one. With
//! the bin empty no train stops for the car at all, so the logs wait. Charcoal
//! goes in from the arms, `a` in the zone, or off the truck's bed as it
//! unloads there. A new station comes with a bag in the bin; the bin is kept
//! in a save.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::barn::{BUILDING_KIND, Blocker};
use crate::wood::Piece;
use crate::{Event, Facing, Item, World, cow, rail, shop, town, warehouse};

/// The map's place for the station: a cell of its site, under the sign.
pub const SITE: &str = "station_site";

/// The tags of the depot, the siding, the car on it, their shadows, the
/// loading zone's outline, the logs on the car and the sign.
pub const STATION_TAG: &str = "station";
pub const STATION_SHADOW_TAG: &str = "station_shadow";
pub const SIDING_TAG: &str = "siding";
pub const CAR_TAG: &str = "station_car";
pub const ZONE_TAG: &str = "station_zone";
pub const LOAD_TAG: &str = "station_load";
pub const SIGN_TAG: &str = "station_sign";

/// The depot's footprint: its top-left cell from the site's, and its size.
pub const HOUSE: ((i32, i32), (u32, u32)) = ((-2, -5), (5, 4));
/// The siding, drawn flat: its top-left cell from the site's, and its size.
pub const SIDING: ((i32, i32), (u32, u32)) = ((-10, -4), (2, 8));
/// The cells the car stands on, solid: its top-left cell and size.
pub const CAR: ((i32, i32), (u32, u32)) = ((-10, -2), (2, 4));
/// The loading zone beside the car: its top-left cell and size.
pub const ZONE: ((i32, i32), (u32, u32)) = ((-8, -3), (3, 5));
/// The sign's cell, a row below the site's.
pub const SIGN: (i32, i32) = (0, 1);

/// How near the logger's feet are to the sign's foot to pay at it, in pixels.
pub const SIGN_REACH: f32 = 14.0;

/// How far down and right of the depot and the car their shadows fall.
pub const SHADOW: Vec2 = vec2(4.0, 3.0);

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StationTuning {
    /// Logs the car takes, of any length.
    pub capacity: u32,
    /// Seconds a northbound train waits at the station to take them, and at
    /// the log deck to lay them (D74).
    pub wait: f32,
    /// Logs the log deck by the homestead's crossing holds (D74).
    pub deck: u32,
    /// Trains a bag of charcoal in the coal bin runs (M20): each that takes
    /// logs off the car burns one.
    pub coal_trips: u32,
    /// Bags the coal bin holds.
    pub coal_bags: u32,
}

/// The station, once bought: the logs on its car.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Station {
    pub car: Vec<Piece>,
    /// The trains the charcoal in the coal bin runs (M20). With none, no
    /// train stops for the car.
    #[serde(default)]
    pub coal: u32,
}

/// The tag of the coal bin's bags, drawn by the depot.
pub const COAL_TAG: &str = "station_coal";

/// The trains the coal bin runs now.
pub fn coal(world: &World) -> u32 {
    world.station.as_ref().map_or(0, |station| station.coal)
}

/// The bags the bin has room for.
pub fn coal_room(world: &World) -> u32 {
    let tuning = &world.tuning.station;
    let most = tuning.coal_bags * tuning.coal_trips.max(1);
    most.saturating_sub(coal(world)) / tuning.coal_trips.max(1)
}

/// The bags of charcoal the bin shows: a bag partly burnt counts whole.
pub fn coal_bags(world: &World) -> u32 {
    coal(world).div_ceil(world.tuning.station.coal_trips.max(1))
}

/// Tips up to `bags` of charcoal into the bin, as many as it has room for,
/// and returns how many went in; a full bin is refused.
pub fn fuel(world: &mut World, bags: u32, events: &mut Vec<Event>) -> u32 {
    let taken = bags.min(coal_room(world));
    if taken == 0 {
        events.push(Event::CoalFull);
        return 0;
    }
    let trips = world.tuning.station.coal_trips;
    let Some(station) = world.station.as_mut() else { return 0 };
    station.coal += taken * trips;
    events.push(Event::CoalTipped { bags: taken, trips: station.coal });
    taken
}

/// Whether `a` in the zone would tip the armful into the bin: charcoal in the
/// arms.
pub fn fuels_from_arms(world: &World) -> bool {
    in_zone(world) && world.arms.is_some_and(|arms| arms.good == crate::Good::Charcoal)
}

/// A fresh `a` in the zone with charcoal in the arms tips it into the bin, as
/// much as fits.
pub fn fuel_from_arms(world: &mut World, events: &mut Vec<Event>) {
    let Some(arms) = world.arms else { return };
    let taken = fuel(world, arms.count, events);
    crate::haul::drop_from_arms(world, taken);
}

/// The truck's bags of charcoal into the bin, as many as fit.
pub fn fuel_from_truck(world: &mut World, events: &mut Vec<Event>) {
    let bags: u32 = (world.truck.iter().flat_map(|truck| &truck.goods))
        .filter(|load| load.good == crate::Good::Charcoal)
        .map(|load| load.count)
        .sum();
    if bags == 0 {
        return;
    }
    let mut taken = fuel(world, bags, events);
    if let Some(truck) = world.truck.as_mut() {
        for load in truck.goods.iter_mut().filter(|load| load.good == crate::Good::Charcoal) {
            let off = load.count.min(taken);
            load.count -= off;
            taken -= off;
        }
        truck.goods.retain(|load| load.count > 0);
    }
}

/// Whether the station has been bought.
pub fn owned(world: &World) -> bool {
    shop::owned(world, Item::Station)
}

/// What the sign sells, in turn: the station, then its second and third
/// flatcars (D85).
pub const AT_SIGN: [Item; 3] = [Item::Station, Item::StationCar2, Item::StationCar3];

/// What the sign sells next, if anything is left to buy there.
pub fn next(world: &World) -> Option<Item> {
    AT_SIGN.into_iter().find(|&item| !shop::owned(world, item))
}

/// The flatcars the station has: none before it is bought, then one and one
/// for each bought at its sign.
pub fn cars(world: &World) -> usize {
    AT_SIGN.iter().filter(|&&item| shop::owned(world, item)).count()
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

/// The cells the station makes solid with `cars` flatcars: the depot's and
/// the cars'.
pub fn solid_with(map: &Map, cars: usize) -> Vec<Cell> {
    let mut cells = cells(map, HOUSE);
    for index in 0..cars.max(1) {
        for cell in car_cells(map, index) {
            if !cells.contains(&cell) {
                cells.push(cell);
            }
        }
    }
    cells
}

/// The cells the station makes solid with its first car alone.
pub fn solid(map: &Map) -> Vec<Cell> {
    solid_with(map, 1)
}

/// The cells flatcar `index` stands on: the first's `CAR`, and another's
/// the rows under its box, in `CAR`'s columns.
pub fn car_cells(map: &Map, index: usize) -> Vec<Cell> {
    if index == 0 {
        return cells(map, CAR);
    }
    let Some(site) = site(map) else { return Vec::new() };
    let car = car_rect_of(map, index);
    let size = map.cell_size().1 as f32;
    let col = (site.col as i32 + CAR.0.0) as u32;
    let (top, bottom) = ((car.y / size) as u32, ((car.bottom() - 1.0) / size) as u32);
    (top..=bottom).flat_map(|row| (col..col + CAR.1.0).map(move |col| Cell::new(col, row))).collect()
}

/// The first car's box: the flatcar's, 12 by 28, in the middle of its cells.
pub fn car_rect(map: &Map) -> Rect {
    let cells = rect(map, CAR);
    let (w, h) = (rail::WIDTH as f32, rail::CAR_LEN as f32);
    Rect::new(cells.center().x - w / 2.0, cells.center().y - h / 2.0, w, h)
}

/// Flatcar `index`'s box: `index` cars north of the first, coupled.
pub fn car_rect_of(map: &Map, index: usize) -> Rect {
    let first = car_rect(map);
    Rect::new(first.x, first.y - (index as i32 * rail::CAR_LEN) as f32, first.w, first.h)
}

/// The loading zone's box with the first car alone.
pub fn zone(map: &Map) -> Rect {
    rect(map, ZONE)
}

/// The loading zone's box with `cars` flatcars: beside them all, from the
/// cell a cell above the last's top to the first's zone's foot.
pub fn zone_with(map: &Map, cars: usize) -> Rect {
    let first = zone(map);
    if cars <= 1 {
        return first;
    }
    let size = map.cell_size().1 as f32;
    let top = ((car_rect_of(map, cars - 1).y - size) / size).floor() * size;
    Rect::new(first.x, top, first.w, first.bottom() - top)
}

/// The siding's box with `cars` flatcars: the first's, lengthened north a
/// car's length for each car more.
pub fn siding_with(map: &Map, cars: usize) -> Rect {
    let first = rect(map, SIDING);
    let more = (cars.max(1) - 1) as f32 * rail::CAR_LEN as f32;
    Rect::new(first.x, first.y - more, first.w, first.h + more)
}

/// The station's zone as it stands now.
pub fn zone_now(world: &World) -> Rect {
    zone_with(&world.map, cars(world))
}

/// Whether the middle of the logger's feet is in the loading zone of a
/// station bought, at home.
pub fn in_zone(world: &World) -> bool {
    world.station.is_some() && !town::here(world) && zone_now(world).contains(world.player.body.rect().center())
}

/// Logs the cars take, every car's together, and the room left on them.
pub fn capacity(world: &World) -> u32 {
    world.tuning.station.capacity * cars(world).max(1) as u32
}

pub fn room(world: &World) -> usize {
    let load = world.station.as_ref().map_or(0, |station| station.car.len());
    (capacity(world) as usize).saturating_sub(load)
}

/// The logs on the car.
pub fn load(world: &World) -> usize {
    world.station.as_ref().map_or(0, |station| station.car.len())
}

/// The sign's foot, the bottom middle of its cell; none on a map without a
/// site.
pub fn sign(map: &Map) -> Option<Vec2> {
    let site = site(map)?;
    let cell = Cell::new((site.col as i32 + SIGN.0) as u32, (site.row as i32 + SIGN.1) as u32);
    let rect = map.cell_rect(cell);
    Some(vec2(rect.x + rect.w / 2.0, rect.bottom()))
}

/// Whether the logger, at home, stands at the sign while it has something
/// to sell: the station, or a flatcar more (D85).
pub fn at_sign(world: &World) -> bool {
    !town::here(world)
        && next(world).is_some()
        && sign(&world.map).is_some_and(|foot| foot.distance(world.player.feet()) <= SIGN_REACH)
}

/// What `a` does at the sign: buy the station, or why not.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Offer {
    /// The price, which the money covers.
    Buy(u32),
    /// The money short of the price.
    Poor(u32),
    /// Bought, its lot roped off until it is clear (D100).
    Roped(Item),
}

/// What `a` would do at the sign, if the logger stands at it: buy `next`.
pub fn offer(world: &World) -> Option<Offer> {
    let item = next(world).filter(|_| at_sign(world))?;
    if crate::roped::waiting(world, item) {
        return Some(Offer::Roped(item));
    }
    let price = item.price(&world.tuning.shop);
    Some(if world.money >= price { Offer::Buy(price) } else { Offer::Poor(price - world.money) })
}

/// A fresh `a` at the sign buys the station or its next flatcar, or is
/// refused. Whether it was taken.
pub fn press(world: &mut World, input: &Input, events: &mut Vec<Event>) -> bool {
    if !input.newly_pressed(&world.prev_input).a || !at_sign(world) {
        return false;
    }
    let Some(item) = next(world) else { return false };
    shop::buy(world, item, events);
    true
}

/// What keeps the station off its site: anyone or anything on the depot's
/// or the car's cells.
pub fn blocker(world: &World) -> Option<Blocker> {
    blocker_on(world, &solid(&world.map))
}

/// What keeps a building off `cells`: anyone or anything on them. The
/// station's, its flatcars' (D85) and the mill's (D77).
pub fn blocker_on(world: &World, cells: &[Cell]) -> Option<Blocker> {
    let boxes: Vec<Rect> = cells.iter().map(|&cell| world.map.cell_rect(cell)).collect();
    let on = |rect: Rect| boxes.iter().any(|cell| cell.overlaps(rect));
    if on(world.player.body.rect()) {
        return Some(Blocker::Logger);
    }
    if let Some(cow) = &world.cow
        && (on(cow::body_at(cow.at())) || on(cow.sled_rect(&world.tuning.cow)))
    {
        return Some(Blocker::Cow);
    }
    let truck = world.truck.as_ref().map(|truck| truck.rect());
    let tractor = world.tractor.as_ref().map(|tractor| tractor.rect());
    if truck.into_iter().chain(tractor).any(on) {
        return Some(Blocker::Vehicle);
    }
    for trunk in &world.trunks {
        if trunk.cells(&world.map).iter().any(|cell| cells.contains(cell)) {
            return Some(Blocker::Wood { trunk: trunk.id });
        }
    }
    (cells.iter().copied()).find(|&cell| crate::decor::standing(&world.map, cell)).map(|cell| Blocker::Solid { cell })
}

/// Stands the station on its site: the depot's and the car's cells solid, a
/// stump there cleared and an animal moved off, and the car empty unless it
/// stood already.
pub fn build(world: &mut World) {
    let cells = solid(&world.map);
    for &cell in &cells {
        world.map.set(cell, BUILDING_KIND);
    }
    world.stumps.retain(|stump| !cells.contains(&stump.cell));
    crate::barn::move_animals(world);
    if world.station.is_none() {
        // A new station comes with a bag of charcoal in its bin (M20).
        world.station = Some(Station {
            car: Vec::new(),
            coal: world.tuning.station.coal_trips,
        });
    }
    crate::log_deck::lay(world);
    couple(world);
}

/// The cells the flatcars past the first take from the woods (D85), with
/// `cars` in all: the siding's and the zone's.
pub fn cleared_for(map: &Map, cars: usize) -> Vec<Cell> {
    if cars <= 1 {
        return Vec::new();
    }
    let (w, h) = map.cell_size();
    let (w, h) = (w as f32, h as f32);
    let mut out = Vec::new();
    for rect in [siding_with(map, cars), zone_with(map, cars)] {
        let (left, top) = ((rect.x / w) as u32, (rect.y / h) as u32);
        let (right, bottom) = (((rect.right() - 1.0) / w) as u32, ((rect.bottom() - 1.0) / h) as u32);
        for row in top..=bottom {
            for col in left..=right {
                let cell = Cell::new(col, row);
                if !out.contains(&cell) {
                    out.push(cell);
                }
            }
        }
    }
    out
}

/// What keeps flatcar `index` off its cells: anyone or anything on them,
/// standing trees and saplings not counted, since its siding clears them,
/// nor the cars before it, where it couples on.
pub fn car_blocker(world: &World, index: usize) -> Option<Blocker> {
    let cleared = [crate::trees::TRUNK_KIND, crate::planting::SAPLING_KIND];
    let before = solid_with(&world.map, index);
    let cells: Vec<Cell> = (car_cells(&world.map, index).into_iter())
        .filter(|cell| !before.contains(cell))
        .filter(|&cell| !world.map.kind(cell).is_some_and(|kind| cleared.contains(&kind)))
        .collect();
    blocker_on(world, &cells)
}

/// The station's flatcars past the first stand on their siding (D85): the
/// woods cleared from it and from the zone beside them, and their cells
/// solid.
pub fn couple(world: &mut World) {
    let cars = cars(world);
    if cars <= 1 {
        return;
    }
    let clear = cleared_for(&world.map, cars);
    crate::log_deck::clear(world, &clear);
    for cell in solid_with(&world.map, cars) {
        world.map.set(cell, BUILDING_KIND);
    }
    crate::barn::move_animals(world);
}

/// Puts the piece carried, or else the log on the sled of a cow being led,
/// on the cars, the first with room, or refuses it when the car is full.
pub fn load_piece(world: &mut World, events: &mut Vec<Event>) {
    let Some(id) = crate::haul::put_piece(world).map(|piece| piece.id) else { return };
    if room(world) == 0 {
        events.push(Event::CarFull { piece: id });
        return;
    }
    let carried = world.carry.take();
    let sled = if carried.is_some() { None } else { world.cow.as_mut().and_then(|cow| cow.load.take()) };
    let (Some(piece), Some(station)) = (carried.or(sled), world.station.as_mut()) else { return };
    station.car.push(piece);
    events.push(Event::CarLoaded {
        piece: id,
        load: station.car.len() as u32,
    });
}

/// Moves logs from `from`, the oldest first, onto the car, as many as it has
/// room for, or refuses with it full. Returns how many moved.
pub fn take(world: &mut World, from: &mut Vec<Piece>, events: &mut Vec<Event>) -> usize {
    let room = room(world);
    let Some(first) = from.first().map(|piece| piece.id) else { return 0 };
    if room == 0 {
        events.push(Event::CarFull { piece: first });
        return 0;
    }
    let Some(station) = world.station.as_mut() else { return 0 };
    let count = room.min(from.len());
    station.car.extend(from.drain(..count));
    events.push(Event::CarLoaded {
        piece: first,
        load: station.car.len() as u32,
    });
    count
}

/// The y the nose of a northbound train stops at, with logs on the car, once
/// the station stands: its last car beside the station's.
pub fn stop_nose(world: &World) -> Option<i32> {
    world.station.as_ref()?;
    let car = car_rect(&world.map);
    let len = world.tuning.rail.length();
    Some((car.center().y - (len - rail::CAR_LEN / 2) as f32).round() as i32)
}

/// The logs on the car the log deck has room for now, from the first loaded
/// (D74).
pub fn shippable(world: &World) -> usize {
    world.station.as_ref().map_or(0, |station| crate::log_deck::room_for(world, &station.car))
}

/// The car's logs go onto the train, its last car: as many as the log deck
/// has room for, the first loaded first, the rest left on the car.
pub fn ship(world: &mut World, events: &mut Vec<Event>) {
    let count = shippable(world);
    let (Some(station), Some(train)) = (world.station.as_mut(), world.rail.train.as_mut()) else { return };
    let pieces = count as u32;
    // A trip's charcoal burnt (M20).
    station.coal = station.coal.saturating_sub(1);
    train.cargo.extend(station.car.drain(..count));
    events.push(Event::Shipped { pieces });
}

/// The train's logs come home: laid on the log deck, as many as it has room
/// for, and the rest sold as scrap.
pub fn arrive(world: &mut World, events: &mut Vec<Event>) {
    let Some(train) = world.rail.train.as_mut() else { return };
    let cargo = std::mem::take(&mut train.cargo);
    crate::log_deck::unload(world, cargo, events);
}

/// Steps until the next northbound train comes onto the line: 0 while one is
/// out on its way to the station.
pub fn due(world: &World) -> u32 {
    let rail = &world.rail;
    if rail.train.as_ref().is_some_and(|train| train.heading == Facing::Up && !train.called) {
        return 0;
    }
    let every = crate::RailTuning::steps(world.tuning.rail.every);
    if rail.next == Facing::Up { rail.until } else { rail.until + every }
}

/// `steps` as minutes and seconds, "2:05".
pub fn clock_text(steps: u32) -> String {
    let seconds = steps.div_ceil(60);
    format!("{}:{:02}", seconds / 60, seconds % 60)
}

/// The sign's foot, for the figures' order, while it has something to sell.
pub fn sign_foot(world: &World) -> Option<i32> {
    next(world).and_then(|_| sign(&world.map)).map(|foot| foot.y as i32)
}

/// The sign, among the figures, while it has something to sell.
pub fn draw_sign(world: &World, d: &mut DrawList) {
    if let Some(foot) = sign(&world.map).filter(|_| next(world).is_some()) {
        d.sprite(crate::seasons::sprite_now(world, "bridge_sign"), foot).tag(SIGN_TAG, 0);
    }
}

/// The depot's base, the bottom-left of its footprint, where its sprite's
/// origin goes.
pub fn house_base(map: &Map) -> Vec2 {
    let house = rect(map, HOUSE);
    vec2(house.x, house.bottom())
}

/// The feet of the depot and of each car, the first's first, for the
/// figures' order, once the station stands.
pub fn feet(world: &World) -> Option<(i32, Vec<i32>)> {
    world.station.as_ref()?;
    let cars = (0..cars(world).max(1)).map(|index| car_rect_of(&world.map, index).bottom() as i32).collect();
    Some((house_base(&world.map).y as i32, cars))
}

/// The siding's sprite with `cars` flatcars.
pub fn siding_sprite(cars: usize) -> &'static str {
    match cars {
        0 | 1 => "siding",
        2 => "siding_2",
        _ => "siding_3",
    }
}

/// The siding and the loading zone, flat on the ground, once the station
/// stands.
pub fn draw_ground(world: &World, d: &mut DrawList) {
    if world.station.is_none() {
        return;
    }
    let cars = cars(world);
    d.sprite(siding_sprite(cars), siding_with(&world.map, cars).pos()).tag(SIDING_TAG, 0);
    d.rect_outline(zone_now(world), warehouse::ZONE_COLOR).tag(ZONE_TAG, 0);
    // The coal bin's bags, in a row inside the zone's top edge (M20).
    let zone = zone_now(world);
    for bag in 0..coal_bags(world) {
        let at = vec2(zone.right() - 5.0 - 5.0 * bag as f32, zone.y + 9.0);
        d.sprite("ware", at).frame(crate::Good::Charcoal.frame()).tag(COAL_TAG, bag);
    }
}

/// The depot's and the car's shadows, with the others.
pub fn draw_shadow(world: &World, d: &mut DrawList) {
    if world.station.is_none() {
        return;
    }
    d.sprite("station", house_base(&world.map) + SHADOW).blend(Blend::Darker).tag(STATION_SHADOW_TAG, 0);
    for index in 0..cars(world).max(1) {
        d.sprite("flatcar_empty", car_rect_of(&world.map, index).pos() + rail::SHADOW)
            .blend(Blend::Darker)
            .tag(STATION_SHADOW_TAG, 1 + index as u32);
    }
}

/// The depot, among the figures.
pub fn draw_house(world: &World, d: &mut DrawList) {
    d.sprite(crate::seasons::sprite_now(world, "station"), house_base(&world.map)).tag(STATION_TAG, 0);
}

/// Flatcar `index` on its siding, and its logs, among the figures.
pub fn draw_car(world: &World, index: usize, d: &mut DrawList) {
    let Some(station) = &world.station else { return };
    let car = car_rect_of(&world.map, index);
    d.sprite("flatcar_empty", car.pos()).tag(CAR_TAG, index as u32);
    draw_logs(on_car(&station.car, world.tuning.station.capacity, index), car, d);
}

/// The logs of `pieces` on car `index`, each car taking `per_car`, the first
/// car's first.
pub fn on_car(pieces: &[Piece], per_car: u32, index: usize) -> &[Piece] {
    let per_car = per_car.max(1) as usize;
    let from = (index * per_car).min(pieces.len());
    &pieces[from..(from + per_car).min(pieces.len())]
}

/// Logs lying along a car whose box is `car`, two side by side, each pair a
/// layer higher than the last, their middles on the car's.
pub fn draw_logs(pieces: &[Piece], car: Rect, d: &mut DrawList) {
    for (index, piece) in pieces.iter().enumerate() {
        let layer = (index / 2) as f32;
        let x = car.x + if index % 2 == 0 { 3.0 } else { 9.0 };
        let long = (piece.half_meters * crate::wood::PX_PER_M / 2) as f32;
        let butt = vec2(x, (car.center().y - long / 2.0 - layer * 2.0).round());
        cow::draw_log(butt, vec2(0.0, 1.0), piece, (LOAD_TAG, piece.id), d);
    }
}

/// A station there is has been bought, and one bought is there; its cells
/// are building; the car holds no more than it takes.
pub fn check(world: &World) -> Result<(), String> {
    if world.station.is_some() != owned(world) {
        return Err(format!("the station is {} but bought {}", world.station.is_some(), owned(world)));
    }
    let Some(station) = &world.station else { return Ok(()) };
    if let Some(cell) = solid_with(&world.map, cars(world)).into_iter().find(|&cell| world.map.kind(cell) != Some(BUILDING_KIND)) {
        return Err(format!("the station's cell ({}, {}) is not building", cell.col, cell.row));
    }
    for (item, before) in [(Item::StationCar2, Item::Station), (Item::StationCar3, Item::StationCar2)] {
        if shop::owned(world, item) && !shop::owned(world, before) {
            return Err(format!("{item:?} is owned without {before:?}"));
        }
    }
    if station.car.len() as u32 > capacity(world) {
        return Err(format!("{} logs on the station's car, over its {}", station.car.len(), capacity(world)));
    }
    Ok(())
}
