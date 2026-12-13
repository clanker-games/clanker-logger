//! The truck in town (D59). Driven out the west road's end, the truck goes to
//! town with the logger at the wheel, as the logger goes on foot (D46), and
//! comes in at the street's east end, `TRUCK_IN`, where its menu opens on the
//! Drive tab: the town's stops, a cell before each shopfront and each home and
//! on the square, and Home. In town it is never steered: it keeps to the
//! street's lower row, and since D88 to the lane south off it, turning where
//! they meet, and drives itself along them to the stop picked, seen, at the
//! truck's speed, stopping short of anyone in its way and waiting, as the
//! train does (D28). At the stop it is parked, its footprint solid to the
//! logger and the townsfolk, who walk round it, and the logger gets out on the
//! side of the place.
//!
//! On foot, `a` at the parked truck with empty hands opens its menu: the Bed
//! tab, a row a load, where `a` takes a load into the arms, or, parked at the
//! door of someone who asked for it, unloads it to them (`quests::give_from_bed`);
//! and the Drive tab, where `a` gets in and drives to the stop picked, or home.
//! With full hands, `a` at it loads what they hold onto the bed. The general
//! store buys goods off the bed of the truck at its door (`workshop::sellable`).
//!
//! Home drives to the street's east end and out, and the trip's fade brings the
//! truck to the west road's end at home, `town::TRUCK_ROAD`, the logger at the
//! wheel, driving it by hand again. While it is parked in town the logger does
//! not walk home without it (`town::Burden::Truck`). The tractor never comes to
//! town (`town::Burden::Tractor`); nor does the cow.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::folk::{Say, Talk, Who};
use crate::player::{BEAT_START, BODY_H, BODY_W, STEPS_PER_S};
use crate::projects;
use crate::quests::{self, Quest};
use crate::truck::{self, Truck};
use crate::{Armful, Event, Facing, Menu, Player, Store, Tab, World, camera, haul, town};

/// The town's spawn where the truck comes in, at the street's east end.
pub const TRUCK_IN: &str = "truck_in";

/// A stop on the town's street.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Stop {
    Goods,
    Garage,
    Hardware,
    Farm,
    /// The lot of the stage, south of the street (D88).
    Stage,
    /// The home east of the lane, down it (D88, M18b).
    LaneEast,
    /// The home west of the lane, down it.
    LaneWest,
    /// The church at the lane's end, level with its yard (D88, M18d).
    Church,
    /// June's home.
    Home2,
    /// Rosa's home, south of the street.
    Home4,
    Square,
    /// Hank's home, south of the street.
    Home3,
    /// Mabel and Otto's home.
    Home1,
}

impl Stop {
    /// Every stop, from the street's east end, where the truck comes in, west.
    pub const ALL: [Stop; 13] = [
        Stop::Garage,
        Stop::Hardware,
        Stop::Farm,
        Stop::Goods,
        Stop::Stage,
        Stop::LaneEast,
        Stop::LaneWest,
        Stop::Church,
        Stop::Home2,
        Stop::Home4,
        Stop::Square,
        Stop::Home3,
        Stop::Home1,
    ];

    /// Its spawn in `town.map`, on the street's lower row or the lane.
    pub fn spawn(self) -> &'static str {
        match self {
            Stop::Goods => "stop_goods",
            Stop::Garage => "stop_garage",
            Stop::Hardware => "stop_hardware",
            Stop::Farm => "stop_farm",
            Stop::Stage => "stop_stage",
            Stop::LaneEast => "stop_lane_east",
            Stop::LaneWest => "stop_lane_west",
            Stop::Church => "stop_church",
            Stop::Home2 => "stop_home_2",
            Stop::Home4 => "stop_home_4",
            Stop::Square => "stop_square",
            Stop::Home3 => "stop_home_3",
            Stop::Home1 => "stop_home_1",
        }
    }

    /// Its name on the Drive tab.
    pub fn name(self) -> &'static str {
        match self {
            Stop::Goods => "General store",
            Stop::Garage => "Garage",
            Stop::Hardware => "Hardware",
            Stop::Farm => "Farm",
            Stop::Stage => "The stage",
            Stop::LaneEast => "Lane, east",
            Stop::LaneWest => "Lane, west",
            Stop::Church => "The church",
            Stop::Home2 => "June's",
            Stop::Home4 => "Rosa's",
            Stop::Square => "The square",
            Stop::Home3 => "Hank's",
            Stop::Home1 => "Mabel & Otto's",
        }
    }

    /// The shopfront it is before, if any.
    pub fn store(self) -> Option<Store> {
        match self {
            Stop::Goods => Some(Store::Goods),
            Stop::Garage => Some(Store::Garage),
            Stop::Hardware => Some(Store::Hardware),
            Stop::Farm => Some(Store::Farm),
            _ => None,
        }
    }

    /// The home it is before, 0 to 5, if any.
    pub fn home(self) -> Option<usize> {
        match self {
            Stop::Home1 => Some(0),
            Stop::Home2 => Some(1),
            Stop::Home3 => Some(2),
            Stop::Home4 => Some(3),
            Stop::LaneWest => Some(4),
            Stop::LaneEast => Some(5),
            _ => None,
        }
    }

    /// Whether it is down the lane, off the street (D88): the truck turns
    /// down the lane to it and stands facing down, and the logger gets out
    /// on its place's side, west or east.
    pub fn on_lane(self) -> bool {
        matches!(self, Stop::LaneWest | Stop::LaneEast | Stop::Church)
    }

    /// Whether its place is south of the street, so the logger gets out below
    /// the truck.
    pub fn south(self) -> bool {
        matches!(self, Stop::Home3 | Stop::Home4 | Stop::Stage)
    }

    /// Whether `who` lives at it.
    pub fn lives(self, who: Who) -> bool {
        self.home() == Some(who.home())
    }
}

/// Where the Drive tab sends the truck.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Dest {
    Stop(Stop),
    /// Out the street's east end and home.
    Home,
}

impl Dest {
    /// The Drive tab's rows: every stop, then home.
    pub fn all() -> Vec<Dest> {
        let mut all: Vec<Dest> = Stop::ALL.into_iter().map(Dest::Stop).collect();
        all.push(Dest::Home);
        all
    }

    pub fn name(self) -> &'static str {
        match self {
            Dest::Stop(stop) => stop.name(),
            Dest::Home => "Home",
        }
    }
}

/// The truck in town.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Errand {
    /// The middle of its footprint, in whole pixels, on the street's lower
    /// row or the lane's line.
    pub at: (i32, i32),
    /// The way it faces: along the street, left or right, or the lane, up or
    /// down.
    pub facing: Facing,
    /// The stop it stands at; none at the street's end.
    pub stop: Option<Stop>,
    /// Where it is driving, while it drives.
    pub to: Option<Dest>,
    /// How far toward the next pixel it has gone, in sixtieths of a pixel.
    pub beat: u32,
}

/// The town's spawn where the street meets the lane (D88): the truck turns
/// there, its middle on the line between the lane's two cells.
pub const LANE_TURN: &str = "lane_turn";

/// The middle of a cell of the town's spawn `spawn`, in whole pixels.
fn spawn_middle(map: &Map, spawn: &str) -> (i32, i32) {
    let cell = (map.spawns_of(spawn).next()).unwrap_or_else(|| panic!("town.map has a `{spawn}`"));
    let middle = map.cell_rect(cell).center();
    (middle.x as i32, middle.y as i32)
}

/// Where the truck turns between the street and the lane: on the street's
/// lower row, between the lane's two cells.
pub fn lane_turn(map: &Map) -> (i32, i32) {
    let cell = (map.spawns_of(LANE_TURN).next()).unwrap_or_else(|| panic!("town.map has a `{LANE_TURN}`"));
    let rect = map.cell_rect(cell);
    (rect.right() as i32, rect.center().y as i32)
}

/// Where the truck stands at `stop`: its middle; down the lane, on the line
/// between its two cells.
pub fn stop_at(map: &Map, stop: Stop) -> (i32, i32) {
    let (x, y) = spawn_middle(map, stop.spawn());
    match stop.on_lane() {
        true => (lane_turn(map).0, y),
        false => (x, y),
    }
}

/// Where the truck drives next from `at`, bound for `target`: off the lane,
/// up it to the turn first; onto it, along the street to the turn first; or
/// straight there. The two always differ along one way only.
pub fn waypoint(map: &Map, at: (i32, i32), target: (i32, i32)) -> (i32, i32) {
    let turn = lane_turn(map);
    let on_street = at.1 == turn.1;
    match (on_street, target.1 == turn.1) {
        (true, true) => target,
        (true, false) if at.0 != turn.0 => turn,
        (false, true) => turn,
        _ => target,
    }
}

/// The way the truck faces driving from `at` toward `to`, or `facing` if
/// there.
fn heading(at: (i32, i32), to: (i32, i32), facing: Facing) -> Facing {
    match ((to.0 - at.0).signum(), (to.1 - at.1).signum()) {
        (1, _) => Facing::Right,
        (-1, _) => Facing::Left,
        (_, 1) => Facing::Down,
        (_, -1) => Facing::Up,
        _ => facing,
    }
}

/// Where the truck comes in and goes out: the street's east end.
pub fn way_in(map: &Map) -> (i32, i32) {
    spawn_middle(map, TRUCK_IN)
}

/// Where the truck drives to for `dest`.
pub fn dest_at(map: &Map, dest: Dest) -> (i32, i32) {
    match dest {
        Dest::Stop(stop) => stop_at(map, stop),
        Dest::Home => way_in(map),
    }
}

/// The truck's errand, while it is in town.
pub fn errand(world: &World) -> Option<&Errand> {
    world.truck.as_ref()?.errand.as_ref()
}

/// Whether the truck is in town.
pub fn in_town(world: &World) -> bool {
    errand(world).is_some()
}

/// The middle of the truck in town.
pub fn middle(world: &World) -> Option<Vec2> {
    errand(world).map(|errand| vec2(errand.at.0 as f32, errand.at.1 as f32))
}

/// The truck's footprint in town.
pub fn rect(world: &World) -> Option<Rect> {
    errand(world).map(|errand| truck::footprint(errand.at, errand.facing))
}

/// Whether the truck stands parked in town, the logger out of it.
pub fn parked(world: &World) -> bool {
    world.truck.as_ref().is_some_and(|truck| truck.errand.is_some() && !truck.driven)
}

/// Where the truck stands parked, if at a stop.
pub fn parked_at(world: &World) -> Option<Stop> {
    errand(world).filter(|_| parked(world)).and_then(|errand| errand.stop)
}

/// Whether the truck is driving itself along the street.
pub fn moving(world: &World) -> bool {
    errand(world).is_some_and(|errand| errand.to.is_some())
}

/// The goods on the bed of the truck parked before `store`'s door, if it is.
pub fn bed_at(world: &World, store: Store) -> Option<&Vec<Armful>> {
    let truck = world.truck.as_ref()?;
    (parked_at(world)?.store()? == store).then_some(&truck.goods)
}

/// Takes `count` of `good` off the bed of the truck parked at `store`'s door,
/// the last load of it first. Returns whether there were that many.
pub fn take_from_bed(world: &mut World, store: Store, good: crate::Good, count: u32) -> bool {
    let have: u32 = bed_at(world, store).map_or(0, |bed| bed.iter().filter(|load| load.good == good).map(|load| load.count).sum());
    if have < count {
        return false;
    }
    let Some(truck) = world.truck.as_mut() else { return false };
    let mut left = count;
    for load in truck.goods.iter_mut().rev().filter(|load| load.good == good) {
        let off = load.count.min(left);
        load.count -= off;
        left -= off;
    }
    truck.goods.retain(|load| load.count > 0);
    true
}

/// Halfway through the trip to town at the wheel: the truck stands at the
/// street's east end facing west, the logger in it, and its Drive tab is open.
pub fn come_in(world: &mut World) {
    let at = way_in(&world.town.map);
    let Some(truck) = world.truck.as_mut() else { return };
    truck.errand = Some(Errand {
        at,
        facing: Facing::Left,
        stop: None,
        to: None,
        beat: BEAT_START,
    });
    truck.driven = true;
    truck::seat_at(&mut world.player, at, Facing::Left);
    world.menu = Some(Menu {
        tab: Tab::Drive,
        row: 0,
        store: Store::Truck,
        work: 0,
    });
}

/// Halfway through the trip home at the wheel: the truck stands at the west
/// road's end facing east, the logger driving it.
pub fn go_home(world: &mut World) {
    let cell = (world.map.spawns_of(town::TRUCK_ROAD).next()).expect("homestead.map has a `truck_road`");
    let middle = world.map.cell_rect(cell).center();
    let at = (middle.x as i32, middle.y as i32);
    let Some(truck) = world.truck.as_mut() else { return };
    truck.errand = None;
    truck.at = at;
    truck.facing = Facing::Right;
    truck.driven = true;
    truck.beat = BEAT_START;
    truck::seat_at(&mut world.player, at, Facing::Right);
}

/// Whether the parked truck is within the logger's reach in town: its
/// footprint under their feet or in front of them.
pub fn at_hand(world: &World) -> bool {
    if !parked(world) || !town::here(world) {
        return false;
    }
    let rects = rect(world).into_iter().chain(crate::truck_trailer::town_rect(world));
    let (body, reach) = (world.player.body.rect(), crate::felling::reach(&world.player));
    rects.into_iter().any(|rect| rect.overlaps(body) || rect.overlaps(reach))
}

/// A fresh `a` at the parked truck in town: with full hands it loads what they
/// hold onto the bed, and with empty hands it opens the truck's menu, on the
/// Bed tab if anything is on it. Returns whether it used `a`.
pub fn press(world: &mut World, input: &Input, events: &mut Vec<Event>) -> bool {
    if !input.newly_pressed(&world.prev_input).a || !at_hand(world) {
        return false;
    }
    if haul::hands_full(world) {
        truck::load(world, events);
        return true;
    }
    let empty = world.truck.as_ref().is_none_or(Truck::empty);
    world.menu = Some(Menu {
        tab: if empty { Tab::Drive } else { Tab::Bed },
        row: 0,
        store: Store::Truck,
        work: 0,
    });
    world.player.walk = 0;
    world.player.idle = 0;
    true
}

/// A row of the Bed tab: a piece on the bed, or a load of goods, by its place.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Load {
    Piece(usize),
    Goods(usize),
}

/// The Bed tab's rows: the pieces, then the goods.
pub fn loads(world: &World) -> Vec<Load> {
    let Some(truck) = &world.truck else { return Vec::new() };
    (0..truck.load.len()).map(Load::Piece).chain((0..truck.goods.len()).map(Load::Goods)).collect()
}

/// What a load is, in words: "Pine 3 m", "3 Birdhouses".
pub fn load_name(world: &World, load: Load) -> String {
    let Some(truck) = &world.truck else { return String::new() };
    match load {
        Load::Piece(index) => {
            let piece = &truck.load[index];
            format!("{} {} m", piece.species.name(), crate::bucking::meters_text(piece.half_meters))
        }
        Load::Goods(index) => {
            let load = truck.goods[index];
            load.good.count_name(load.count)
        }
    }
}

/// What an ask would want of a load to take it.
fn want_of(world: &World, load: Load) -> Option<quests::Want> {
    let truck = world.truck.as_ref()?;
    Some(match load {
        Load::Piece(index) => {
            let piece = truck.load.get(index)?;
            quests::Want::Logs(piece.species, piece.half_meters)
        }
        Load::Goods(index) => quests::Want::Goods(truck.goods.get(index)?.good),
    })
}

/// The ask taken that wants a load, wherever the truck is: the one it is for.
pub fn asked_for(world: &World, load: Load) -> Option<Quest> {
    let want = want_of(world, load)?;
    (world.quests.taken.iter().copied()).find(|&quest| quest.wants().0 == want && quests::still(world, quest) > 0)
}

/// The ask a load would go to, unloaded at the truck's stop: of someone who
/// lives there, taken, wanting it, and taking it now.
pub fn delivers(world: &World, load: Load) -> Option<Quest> {
    let stop = parked_at(world)?;
    let want = want_of(world, load)?;
    (world.quests.taken.iter().copied()).find(|&quest| {
        stop.lives(quest.giver()) && quest.wants().0 == want && quests::takes(world, quest, quests::on_bed(world, quest))
    })
}

/// Whether the project of the town taken still wants a load (D88).
pub fn site_wants(world: &World, load: Load) -> bool {
    let Some(truck) = &world.truck else { return false };
    match load {
        Load::Piece(index) => truck.load.get(index).is_some_and(|piece| projects::wants_piece(world, piece)),
        Load::Goods(index) => truck.goods.get(index).is_some_and(|goods| projects::wants_good(world, goods.good) > 0),
    }
}

/// The stop where `who` lives.
pub fn home_stop(who: Who) -> Stop {
    (Stop::ALL.into_iter()).find(|stop| stop.lives(who)).unwrap_or(Stop::Square)
}

/// What `a` does on a row of the Bed tab.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BedOffer {
    /// Unload it, and what else of the ask is on the bed, to the one who asked.
    Deliver(Quest),
    /// It is for this ask, whose giver lives here, but its fee is short this
    /// many dollars: they come to the door to say so.
    Fee(Quest, u32),
    /// It is for this ask, too heavy to lift: it is unloaded at its giver's
    /// home.
    Elsewhere(Quest),
    /// Take it into the arms.
    Take,
    /// The piece is too heavy to lift, this many kilograms.
    TooHeavy(u32),
    /// The logger is in the driver's seat: the bed is unloaded once out.
    Seated,
    /// Unload what the project of the town taken still wants onto its lot,
    /// parked at its stop (D88).
    Site,
    /// It is the last the project taken wants, but the money for its fee is
    /// short this many dollars (M18d).
    FeeShort(u32),
    /// It is for the project of the town taken, too heavy to lift: it is
    /// unloaded at its lot (D88).
    ToSite,
}

/// What `a` would do on the Bed tab's row `row`, if it has one.
pub fn bed_offer(world: &World, row: usize) -> Option<BedOffer> {
    let load = *loads(world).get(row)?;
    if crate::truck::driving(world) {
        return Some(BedOffer::Seated);
    }
    if let Some(quest) = delivers(world, load) {
        return Some(BedOffer::Deliver(quest));
    }
    let for_site = site_wants(world, load);
    if for_site && projects::truck_at_lot(world) {
        // The last part waits on the money for its fee (M18d).
        if projects::on_bed(world) == 0
            && let Some(short) = projects::fee_short(world)
        {
            return Some(BedOffer::FeeShort(short));
        }
        return Some(BedOffer::Site);
    }
    let asked = asked_for(world, load);
    if let Some(quest) = asked
        && parked_at(world).is_some_and(|stop| stop.lives(quest.giver()))
    {
        return Some(BedOffer::Fee(quest, quest.fee().saturating_sub(world.money)));
    }
    if let Load::Piece(index) = load {
        let piece = &world.truck.as_ref()?.load[index];
        let tuning = &world.tuning.haul;
        let kg = tuning.kg(piece.species, piece.half_meters);
        if kg > tuning.limit_kg {
            if asked.is_none() && for_site {
                return Some(BedOffer::ToSite);
            }
            return Some(asked.map_or(BedOffer::TooHeavy(kg), BedOffer::Elsewhere));
        }
    }
    // An oak beam is sold from the bed, never lifted (D87).
    if let Load::Goods(index) = load
        && world.truck.as_ref()?.goods[index].good.heavy()
    {
        return Some(BedOffer::TooHeavy(crate::shed::beam_kg(world)));
    }
    Some(BedOffer::Take)
}

/// `a` on the Bed tab's row `row`: unloads it to the one who asked, who comes
/// to the door and says so, or takes it into the arms, or is refused. Returns
/// whether the menu shuts.
pub fn bed_act(world: &mut World, row: usize, events: &mut Vec<Event>) -> bool {
    let Some(offer) = bed_offer(world, row) else { return false };
    let Some(load) = loads(world).get(row).copied() else { return false };
    match offer {
        BedOffer::Deliver(quest) => {
            let done = quests::give_from_bed(world, quest, events);
            let say = if done { Say::Thanks(quest) } else { Say::Given(quest) };
            world.menu = None;
            world.town.talk = Some(Talk { who: quest.giver(), say });
            true
        }
        BedOffer::Seated => false,
        BedOffer::FeeShort(_) => {
            projects::take_from_bed(world, events);
            false
        }
        BedOffer::Site => {
            projects::take_from_bed(world, events);
            if world.town.talk.is_none() {
                world.menu = None;
            }
            true
        }
        BedOffer::Fee(quest, _) => {
            let who = quest.giver();
            events.push(Event::Reminded { who, quest });
            world.menu = None;
            world.town.talk = Some(Talk { who, say: Say::Waiting(quest) });
            true
        }
        BedOffer::Elsewhere(_) | BedOffer::ToSite => {
            let kg = match load {
                Load::Piece(index) => world.truck.as_ref().map_or(0, |truck| {
                    let piece = &truck.load[index];
                    world.tuning.haul.kg(piece.species, piece.half_meters)
                }),
                Load::Goods(_) => 0,
            };
            events.push(Event::TakeRefused { why: crate::warehouse::TakeRefusal::TooHeavy(kg) });
            false
        }
        BedOffer::TooHeavy(kg) => {
            events.push(Event::TakeRefused { why: crate::warehouse::TakeRefusal::TooHeavy(kg) });
            false
        }
        BedOffer::Take => {
            let Some(truck) = world.truck.as_mut() else { return false };
            match load {
                Load::Piece(index) => {
                    let piece = truck.load.remove(index);
                    events.push(Event::TookOut {
                        piece: Some(piece.id),
                        good: None,
                        count: 1,
                    });
                    world.carry = Some(piece);
                }
                Load::Goods(index) => {
                    let goods = truck.goods.remove(index);
                    events.push(Event::TookOut {
                        piece: None,
                        good: Some(goods.good),
                        count: goods.count,
                    });
                    world.arms = Some(goods);
                }
            }
            world.menu = None;
            true
        }
    }
}

/// What `a` does on a row of the Drive tab.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DriveOffer {
    /// Drive there.
    Go,
    /// The truck is there already.
    Here,
}

/// What `a` would do on the Drive tab's row `row`.
pub fn drive_offer(world: &World, row: usize) -> Option<DriveOffer> {
    let dest = *Dest::all().get(row)?;
    let here = errand(world).is_some_and(|errand| errand.to.is_none() && errand.stop.is_some_and(|stop| dest == Dest::Stop(stop)));
    Some(if here { DriveOffer::Here } else { DriveOffer::Go })
}

/// `a` on the Drive tab's row `row`: the logger gets in, if out, and the truck
/// sets off there; at the stop it stands at already, nothing.
pub fn drive_to(world: &mut World, row: usize, events: &mut Vec<Event>) {
    let Some(&dest) = Dest::all().get(row) else { return };
    if drive_offer(world, row) != Some(DriveOffer::Go) {
        return;
    }
    let target = dest_at(&world.town.map, dest);
    let Some(truck) = world.truck.as_mut() else { return };
    let Some(errand) = truck.errand.as_mut() else { return };
    errand.to = Some(dest);
    let next = waypoint(&world.town.map, errand.at, target);
    errand.facing = heading(errand.at, next, errand.facing);
    errand.beat = BEAT_START;
    let (at, facing) = (errand.at, errand.facing);
    if !truck.driven {
        truck.driven = true;
        events.push(Event::Boarded);
    }
    truck::seat_at(&mut world.player, at, facing);
    world.menu = None;
    world.town.talk = None;
}

/// Whether anyone about the town stands where `rect` is.
fn someone_in(world: &World, rect: Rect) -> bool {
    (world.town.folk.iter()).any(|folk| folk.about() && folk.body().overlaps(rect))
}

/// One step at the wheel in town, the menu shut: the truck drives a step
/// toward where it is bound, a pixel at a time on its beat, and stops short of
/// anyone in its way; there, at a stop it parks and the logger gets out, and
/// at the street's end it goes home. Not bound anywhere, its Drive tab opens.
pub fn step(world: &mut World, events: &mut Vec<Event>) {
    if town::traveling(world) {
        return;
    }
    let Some(errand) = errand(world).copied() else { return };
    let Some(dest) = errand.to else {
        world.menu = Some(Menu {
            tab: Tab::Drive,
            row: 0,
            store: Store::Truck,
            work: 0,
        });
        return;
    };
    let target = dest_at(&world.town.map, dest);
    let mut moved = errand;
    let speed = world.tuning.truck.speed.round().max(0.0) as u32;
    moved.beat += speed;
    let whole = moved.beat / STEPS_PER_S;
    moved.beat %= STEPS_PER_S;
    for _ in 0..whole {
        if moved.at == target {
            break;
        }
        let toward = waypoint(&world.town.map, moved.at, target);
        let facing = heading(moved.at, toward, moved.facing);
        let (dx, dy) = facing.delta();
        let next = (moved.at.0 + dx, moved.at.1 + dy);
        let trailer = crate::truck_trailer::town_rect_at(world, next, facing);
        if someone_in(world, truck::footprint(next, facing)) || trailer.is_some_and(|rect| someone_in(world, rect)) {
            moved.beat = BEAT_START;
            break;
        }
        (moved.at, moved.facing) = (next, facing);
    }
    if let Some(truck) = world.truck.as_mut() {
        truck.errand = Some(moved);
    }
    truck::seat_at(&mut world.player, moved.at, moved.facing);
    world.player.idle = world.player.idle.saturating_add(1);
    if moved.at != target {
        return;
    }
    match dest {
        Dest::Home => {
            world.town.trip = Some(0);
            events.push(Event::Traveled { to: town::Place::Home });
        }
        Dest::Stop(stop) => {
            if let Some(errand) = world.truck.as_mut().and_then(|truck| truck.errand.as_mut()) {
                (errand.stop, errand.to) = (Some(stop), None);
            }
            events.push(Event::Parked { stop });
            get_out(world, events);
        }
    }
}

/// Where the logger stands, got out of the truck in town: on the side of its
/// stop's place, or else the other, where no one stands, facing away from the
/// truck toward the place.
pub fn exit_spot(world: &World) -> Option<((i32, i32), Facing)> {
    let errand = errand(world)?;
    let rect = truck::footprint(errand.at, errand.facing);
    let x = errand.at.0;
    let above = ((x, rect.y as i32), Facing::Up);
    let below = ((x, rect.bottom() as i32 + BODY_H), Facing::Down);
    // Down the lane (D88), beside it: west or east, level with its back.
    let foot = rect.y as i32 + BODY_H + 1;
    let west = ((rect.x as i32 - BODY_W / 2 - 1, foot), Facing::Left);
    let east = ((rect.right() as i32 + BODY_W / 2 + 1, foot), Facing::Right);
    let sides = match errand.stop {
        Some(Stop::LaneWest | Stop::Church) => [west, east],
        Some(Stop::LaneEast) => [east, west],
        Some(stop) if stop.south() => [below, above],
        _ => [above, below],
    };
    let map = &world.town.map;
    sides.into_iter().find(|&(feet, _)| {
        let body = crate::cow::body_at(feet);
        crate::cow::free(map, feet) && !someone_in(world, body)
    })
}

/// Gets the logger out of the truck in town, at `exit_spot`, or refuses where
/// there is no room, the Drive tab open again.
pub fn get_out(world: &mut World, events: &mut Vec<Event>) {
    let Some((feet, facing)) = exit_spot(world) else {
        events.push(Event::GetOutRefused);
        return;
    };
    let Some(truck) = world.truck.as_mut() else { return };
    truck.driven = false;
    world.player = Player::standing_at(feet);
    world.player.facing = facing;
    world.menu = None;
    world.camera = camera::follow(world.player.feet(), &world.town.map);
    events.push(Event::GotOut);
}

/// The y of the truck's foot in town, for the town's sort.
pub fn foot(world: &World) -> Option<i32> {
    rect(world).map(|rect| rect.bottom() as i32)
}

/// The truck's shadow in town, among the town's shadows, and its small
/// trailer's with the drawbar between them, low on the ground (D67).
pub fn draw_shadow(world: &World, d: &mut DrawList) {
    let (Some(errand), Some(middle)) = (errand(world), middle(world)) else { return };
    d.sprite(truck::sprite(errand.facing), middle + truck::SHADOW)
        .flip_x(errand.facing == Facing::Left)
        .blend(Blend::Darker)
        .tag(truck::TRUCK_SHADOW_TAG, 0);
    let Some(((x, y), facing)) = crate::truck_trailer::in_town(world) else { return };
    crate::truck_trailer::draw_shadow_at(vec2(x as f32, y as f32), facing, d);
    let (trailer, truck) = (crate::truck_trailer::town_rect(world), rect(world));
    if let (Some(trailer), Some(truck)) = (trailer, truck) {
        crate::truck_trailer::draw_hitch(trailer, facing, truck, errand.facing, d);
    }
}

/// The truck's small trailer in town among its figures, with the loads past
/// the bed's (D67).
pub fn draw_trailer(world: &World, d: &mut DrawList) {
    let (Some(truck), Some(((x, y), facing))) = (&world.truck, crate::truck_trailer::in_town(world)) else { return };
    crate::truck_trailer::draw_at(world, truck, vec2(x as f32, y as f32), facing, d);
}

/// The truck in town among its figures, with its bed's load.
pub fn draw(world: &World, d: &mut DrawList) {
    let (Some(truck), Some(middle)) = (&world.truck, middle(world)) else { return };
    let Some(errand) = truck.errand else { return };
    d.sprite(truck::sprite(errand.facing), middle)
        .flip_x(errand.facing == Facing::Left)
        .tag(truck::TRUCK_TAG, 0);
    crate::wheels::draw(crate::wheels::truck(errand.facing), middle, errand.facing, crate::wheels::TRUCK, d);
    let shown = Truck {
        facing: errand.facing,
        ..truck.clone()
    };
    truck::draw_bed(&truck::on_bed(world, &shown), middle, &truck::TRUCK_BED, d);
}

/// The truck is in town only with the logger there or on the trip; it keeps
/// to the street's lower row facing along it, or the lane's line facing up
/// or down it, on the town's open cells; and it is
/// bound somewhere only with the logger at the wheel.
pub fn check(world: &World) -> Result<(), String> {
    let Some(truck) = &world.truck else { return Ok(()) };
    let Some(errand) = truck.errand else { return Ok(()) };
    if !town::here(world) && !town::traveling(world) {
        return Err("the truck is in town without the logger".to_string());
    }
    let turn = lane_turn(&world.town.map);
    let on_street = errand.at.1 == turn.1 && errand.facing.is_across();
    let on_lane = errand.at.0 == turn.0 && errand.at.1 >= turn.1 && !errand.facing.is_across();
    if !on_street && !on_lane {
        return Err(format!(
            "the truck in town at {:?} facing {:?}, off the street's row {} and the lane's line {}",
            errand.at, errand.facing, turn.1, turn.0
        ));
    }
    if !truck::fits(&world.town.map, truck::footprint(errand.at, errand.facing)) {
        return Err(format!("the truck in town at {:?} is off the map or on a solid cell", errand.at));
    }
    if errand.to.is_some() && !truck.driven {
        return Err(format!("the truck in town bound for {:?} with no one at the wheel", errand.to));
    }
    if !truck.driven && world.player.body.rect().overlaps(truck::footprint(errand.at, errand.facing)) {
        return Err("the logger stands in the parked truck".to_string());
    }
    let trailer = crate::truck_trailer::town_rect(world);
    if !truck.driven && trailer.is_some_and(|rect| world.player.body.rect().overlaps(rect)) {
        return Err("the logger stands in the parked truck's trailer".to_string());
    }
    Ok(())
}
