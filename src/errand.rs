//! The truck in town (D59, D104). Driven out the west road's end, the truck
//! goes to town with the logger at the wheel, as the logger goes on foot
//! (D46), and comes in at the street's east end, `TRUCK_IN`. In town it keeps
//! to the street's lower row and to the lane south off it (D88), and the
//! logger drives it along them with the arrows (D104): it drives the way
//! pressed, along the street with left and right, down the lane at its head
//! with down and up it again; pressed the other way, it stops and turns round
//! where it stands, a U-turn of `[truck] town_turn_steps`. It stops short of
//! anyone in its way and waits, as the train does (D28). Driven off the
//! street's east end, it goes home.
//!
//! `b` gets out where it stands, on the side of the cab. Beside a stop, a cell
//! before each shopfront and each home, on the square and down the lane
//! (`stop_near`), it is parked at that stop, its footprint solid to the logger
//! and the townsfolk, who walk round it.
//!
//! On foot, `a` facing the parked truck's cab gets in; facing its bed or its
//! trailer, with empty hands, it opens the Bed tab, a row a load, where `a`
//! takes a load into the arms, or, parked at the door of someone who asked
//! for it, unloads it to them (`quests::give_from_bed`). With full hands, `a`
//! at it loads what they hold onto the bed. The general store buys goods off
//! the bed of the truck at its door (`workshop::sellable`).
//!
//! Home, the trip's fade brings the truck to the west road's end at home,
//! `town::TRUCK_ROAD`, the logger at the wheel, driving it by hand there as
//! ever. While it is parked in town the logger does not walk home without it
//! (`town::Burden::Truck`). The tractor never comes to town
//! (`town::Burden::Tractor`); nor does the cow.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::folk::{Say, Talk, Who};
use crate::player::{BEAT_START, BODY_H, BODY_W, STEPS_PER_S};
use crate::projects;
use crate::quests::{self, Quest};
use crate::truck::{self, Truck};
use crate::{Armful, Event, Facing, Menu, Player, Store, Tab, World, camera, haul, town, turns};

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

/// A U-turn under way in town (D104): the way the truck will face, and the
/// steps left.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Turn {
    pub to: Facing,
    pub left: u32,
    /// Pixels the truck has still to pull forward the way it turns to, over
    /// the turn's steps left: where its trailer has no room straight behind
    /// it turned, at the street's end, it swings round ahead of it.
    #[serde(default)]
    pub pull: i32,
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
    /// The U-turn under way, if one is.
    pub turn: Option<Turn>,
    /// How far toward the next pixel it has gone, in sixtieths of a pixel.
    pub beat: u32,
}

/// How far from a stop's spot the truck stands and is parked at it, in
/// pixels, along its row or line (D104): the nearest within it.
pub const STOP_REACH: i32 = 10;

/// How far from the lane's line the truck on the street turns down it with
/// `down` held, in pixels: it rolls there first.
pub const LANE_REACH: i32 = 12;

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

/// The stop the truck with its middle at `at` stands at, if any: the nearest
/// whose spot is on its row or line within `STOP_REACH`.
pub fn stop_near(map: &Map, at: (i32, i32)) -> Option<Stop> {
    let street = at.1 == lane_turn(map).1;
    (Stop::ALL.into_iter())
        .filter_map(|stop| {
            let spot = stop_at(map, stop);
            let off = match street {
                true => (spot.1 == at.1).then(|| (spot.0 - at.0).abs()),
                false => (spot.0 == at.0).then(|| (spot.1 - at.1).abs()),
            }?;
            (off <= STOP_REACH).then_some((off, stop))
        })
        .min()
        .map(|(_, stop)| stop)
}

/// The stop the truck in town stands at, if any.
pub fn stop(world: &World) -> Option<Stop> {
    errand(world).and_then(|errand| stop_near(&world.town.map, errand.at))
}

/// What the hint bar calls a stop: whose home it is, once someone lives
/// there, or else its name.
pub fn label(world: &World, stop: Stop) -> String {
    stop.home().and_then(|home| town::owners(world, home)).unwrap_or_else(|| stop.name().to_string())
}

/// The way opposite `facing`.
fn opposite(facing: Facing) -> Facing {
    match facing {
        Facing::Left => Facing::Right,
        Facing::Right => Facing::Left,
        Facing::Up => Facing::Down,
        Facing::Down => Facing::Up,
    }
}

/// Where the truck comes in and goes out: the street's east end.
pub fn way_in(map: &Map) -> (i32, i32) {
    spawn_middle(map, TRUCK_IN)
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
    stop(world).filter(|_| parked(world))
}

/// Whether the truck is turning round in town.
pub fn turning(world: &World) -> bool {
    errand(world).is_some_and(|errand| errand.turn.is_some())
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
/// street's east end facing west, the logger at the wheel.
pub fn come_in(world: &mut World) {
    let at = way_in(&world.town.map);
    let Some(truck) = world.truck.as_mut() else { return };
    truck.errand = Some(Errand {
        at,
        facing: Facing::Left,
        turn: None,
        beat: BEAT_START,
    });
    truck.driven = true;
    truck::seat_at(&mut world.player, at, Facing::Left);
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

/// A part of the truck in town: its cab, or its bed, its trailer with it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Part {
    Cab,
    Bed,
}

/// The cab of a truck with its middle at `at`, facing `facing`: the front
/// half of its footprint.
pub fn cab(at: (i32, i32), facing: Facing) -> Rect {
    let rect = truck::footprint(at, facing);
    let (w, h) = (rect.w / 2.0, rect.h / 2.0);
    match facing {
        Facing::Left => Rect::new(rect.x, rect.y, w, rect.h),
        Facing::Right => Rect::new(rect.x + w, rect.y, w, rect.h),
        Facing::Up => Rect::new(rect.x, rect.y, rect.w, h),
        Facing::Down => Rect::new(rect.x, rect.y + h, rect.w, h),
    }
}

/// Its bed: the back half.
pub fn bed(at: (i32, i32), facing: Facing) -> Rect {
    let rect = truck::footprint(at, facing);
    let (w, h) = (rect.w / 2.0, rect.h / 2.0);
    match facing {
        Facing::Left => Rect::new(rect.x + w, rect.y, w, rect.h),
        Facing::Right => Rect::new(rect.x, rect.y, w, rect.h),
        Facing::Up => Rect::new(rect.x, rect.y + h, rect.w, h),
        Facing::Down => Rect::new(rect.x, rect.y, rect.w, h),
    }
}

/// The area two boxes share.
fn shared(a: Rect, b: Rect) -> f32 {
    let w = a.right().min(b.right()) - a.x.max(b.x);
    let h = a.bottom().min(b.bottom()) - a.y.max(b.y);
    w.max(0.0) * h.max(0.0)
}

/// The part of the parked truck within the logger's reach in town, if any:
/// of the boxes under their feet or in front of them, the cab's or the bed's
/// and its trailer's, the one more of them reaches; the cab on a tie.
pub fn part_at_hand(world: &World) -> Option<Part> {
    if !parked(world) || !town::here(world) {
        return None;
    }
    let errand = errand(world)?;
    let (body, reach) = (world.player.body.rect(), crate::felling::reach(&world.player));
    let score = |rect: Rect| (rect.overlaps(body) || rect.overlaps(reach)).then(|| shared(rect, reach) + shared(rect, body));
    let cab = score(cab(errand.at, errand.facing));
    let beds = std::iter::once(bed(errand.at, errand.facing)).chain(crate::truck_trailer::town_rect(world));
    let bed = beds.filter_map(score).reduce(f32::max);
    match (cab, bed) {
        (None, None) => None,
        (Some(cab), Some(bed)) if bed > cab => Some(Part::Bed),
        (None, Some(_)) => Some(Part::Bed),
        _ => Some(Part::Cab),
    }
}

/// Whether the parked truck is within the logger's reach in town.
pub fn at_hand(world: &World) -> bool {
    part_at_hand(world).is_some()
}

/// A fresh `a` at the parked truck in town: with full hands it loads what they
/// hold onto the bed; with empty hands, at the cab it gets in, and at the bed
/// it opens the Bed tab. Returns whether it used `a`.
pub fn press(world: &mut World, input: &Input, events: &mut Vec<Event>) -> bool {
    if !input.newly_pressed(&world.prev_input).a {
        return false;
    }
    let Some(part) = part_at_hand(world) else { return false };
    if haul::hands_full(world) {
        truck::load(world, events);
        return true;
    }
    match part {
        Part::Cab => board(world, events),
        Part::Bed => {
            world.menu = Some(Menu {
                tab: Tab::Bed,
                row: 0,
                store: Store::Truck,
                work: 0,
            });
            world.player.walk = 0;
            world.player.idle = 0;
        }
    }
    true
}

/// Gets the logger into the truck in town, at the wheel where it stands.
pub fn board(world: &mut World, events: &mut Vec<Event>) {
    let Some(truck) = world.truck.as_mut() else { return };
    let Some(errand) = truck.errand.as_mut() else { return };
    errand.beat = BEAT_START;
    let (at, facing) = (errand.at, errand.facing);
    truck.driven = true;
    truck::seat_at(&mut world.player, at, facing);
    world.menu = None;
    world.town.talk = None;
    events.push(Event::Boarded);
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

/// Whether `quest` asks for what a load is: by the same rule it is counted
/// and taken off the bed by, so a longer log will do where the ask says so.
fn wanted_by(world: &World, quest: Quest, load: Load) -> bool {
    let Some(truck) = &world.truck else { return false };
    let want = quest.wants().0;
    match load {
        Load::Piece(index) => truck.load.get(index).is_some_and(|piece| quests::wants_piece(want, piece)),
        Load::Goods(index) => truck.goods.get(index).is_some_and(|goods| want == quests::Want::Goods(goods.good)),
    }
}

/// The ask taken that wants a load, wherever the truck is: the one it is for.
pub fn asked_for(world: &World, load: Load) -> Option<Quest> {
    (world.quests.taken.iter().copied()).find(|&quest| wanted_by(world, quest, load) && quests::still(world, quest) > 0)
}

/// The ask a load would go to, unloaded at the truck's stop: of someone who
/// lives there, taken, wanting it, and taking it now.
pub fn delivers(world: &World, load: Load) -> Option<Quest> {
    let stop = parked_at(world)?;
    (world.quests.taken.iter().copied()).find(|&quest| {
        stop.lives(quest.giver()) && wanted_by(world, quest, load) && quests::takes(world, quest, quests::on_bed(world, quest))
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

/// What the arrows ask of the truck in town.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Way {
    /// Drive this way, facing it.
    Go(Facing),
    /// Turn round to face this way.
    Round(Facing),
}

/// What the arrows held ask of the truck: on the street, left and right
/// along it, and down the lane near its head; down the lane, up and down it,
/// and left or right up it to the street. The way it faces away from is a
/// U-turn.
fn way(map: &Map, errand: &Errand, input: &Input) -> Option<Way> {
    let turn = lane_turn(map);
    let along = i32::from(input.right) - i32::from(input.left);
    let down = i32::from(input.down) - i32::from(input.up);
    let want = if errand.at.1 == turn.1 {
        match (along, down) {
            (1, _) => Facing::Right,
            (-1, _) => Facing::Left,
            (_, 1) if errand.facing == Facing::Down || (errand.at.0 - turn.0).abs() <= LANE_REACH => Facing::Down,
            _ => return None,
        }
    } else {
        match (along, down) {
            (_, 1) => Facing::Down,
            (0, 0) => return None,
            _ => Facing::Up,
        }
    };
    Some(if want == opposite(errand.facing) { Way::Round(want) } else { Way::Go(want) })
}

/// Whether anyone about the town stands where `rect` is.
fn someone_in(world: &World, rect: Rect) -> bool {
    (world.town.folk.iter()).any(|folk| folk.about() && folk.body().overlaps(rect))
}

/// Whether the truck, and its trailer straight behind it, would fit with its
/// middle at `at` facing `facing`, no one in the way: the trailer's box only
/// with `trailer`.
fn room(world: &World, at: (i32, i32), facing: Facing, trailer: bool) -> bool {
    let rect = truck::footprint(at, facing);
    let behind = crate::truck_trailer::town_rect_at(world, at, facing);
    truck::fits(&world.town.map, rect)
        && !someone_in(world, rect)
        && behind.is_none_or(|rect| !someone_in(world, rect) && (!trailer || truck::fits(&world.town.map, rect)))
}

/// The most pixels a U-turn pulls the truck forward to find room for its
/// trailer behind it: the trailer's gap and length.
const MOST_PULL: i32 = 48;

/// Where a U-turn at `at` to face `to` ends: the pixels the truck pulls
/// forward the way it turns to, the fewest from none to `MOST_PULL` with room
/// for it and its trailer straight behind it there, and for the truck all the
/// way along, on the street or between the lane's ends; none if there is no
/// such place.
fn turn_room(world: &World, at: (i32, i32), to: Facing) -> Option<i32> {
    let (dx, dy) = to.delta();
    let most = if crate::truck_trailer::owned(world) { MOST_PULL } else { 0 };
    let (head, end) = (lane_turn(&world.town.map).1, stop_at(&world.town.map, Stop::Church).1);
    for pull in 0..=most {
        // Down the lane, no further up than the street nor down past its end.
        let y = at.1 + dy * pull;
        if pull > 0 && (y < head || y > end) {
            return None;
        }
        if !room(world, (at.0 + dx * pull, y), to, false) {
            return None;
        }
        if room(world, (at.0 + dx * pull, y), to, true) {
            return Some(pull);
        }
    }
    None
}

/// The truck rolls a step's whole pixels toward `want`, at its speed on its
/// beat: down from the street, along it to the lane's line first, facing as it
/// was; no further up the lane than the street, nor down it past the church's
/// stop; stopping short of anyone in its way; and off the street's east end,
/// home.
fn roll(world: &mut World, errand: &mut Errand, want: Facing, events: &mut Vec<Event>) {
    let speed = world.tuning.truck.speed.round().max(0.0) as u32;
    errand.beat += speed;
    let whole = errand.beat / STEPS_PER_S;
    errand.beat %= STEPS_PER_S;
    let map = &world.town.map;
    let (turn, out, end) = (lane_turn(map), way_in(map).0, stop_at(map, Stop::Church).1);
    for _ in 0..whole {
        let at = errand.at;
        let to_lane = want == Facing::Down && at.1 == turn.1 && at.0 != turn.0;
        let (dir, facing) = match to_lane {
            true => (if turn.0 > at.0 { Facing::Right } else { Facing::Left }, errand.facing),
            false => (want, want),
        };
        if dir == Facing::Right && at.1 == turn.1 && at.0 >= out {
            world.town.trip = Some(0);
            events.push(Event::Traveled { to: town::Place::Home });
            errand.beat = BEAT_START;
            return;
        }
        let stop = match dir {
            Facing::Up => at.1 <= turn.1,
            Facing::Down => at.1 >= end,
            _ => false,
        };
        let (dx, dy) = dir.delta();
        let next = (at.0 + dx, at.1 + dy);
        if stop || !room(world, next, facing, false) {
            errand.beat = BEAT_START;
            return;
        }
        (errand.at, errand.facing) = (next, facing);
    }
}

/// One step at the wheel in town, the menu shut: a U-turn under way goes on;
/// `b` gets out where the truck stands; and the arrows drive it, or turn it
/// round where there is room for it and its trailer the other way.
pub fn step(world: &mut World, input: &Input, events: &mut Vec<Event>) {
    if town::traveling(world) {
        return;
    }
    let Some(mut errand) = errand(world).copied() else { return };
    world.player.idle = world.player.idle.saturating_add(1);
    if let Some(turn) = errand.turn {
        let now = (turn.pull + turn.left as i32 - 1) / (turn.left.max(1) as i32);
        let (dx, dy) = turn.to.delta();
        errand.at = (errand.at.0 + dx * now, errand.at.1 + dy * now);
        errand.turn = (turn.left > 1).then_some(Turn { left: turn.left - 1, pull: turn.pull - now, ..turn });
        if errand.turn.is_none() {
            (errand.facing, errand.beat) = (turn.to, BEAT_START);
        }
    } else if input.newly_pressed(&world.prev_input).b {
        get_out(world, events);
        return;
    } else {
        match way(&world.town.map, &errand, input) {
            None => errand.beat = BEAT_START,
            Some(Way::Round(to)) => {
                if let Some(pull) = turn_room(world, errand.at, to) {
                    let left = world.tuning.truck.town_turn_steps.max(1);
                    errand.turn = Some(Turn { to, left, pull });
                }
                errand.beat = BEAT_START;
            }
            Some(Way::Go(want)) => roll(world, &mut errand, want, events),
        }
    }
    if let Some(truck) = world.truck.as_mut() {
        truck.errand = Some(errand);
    }
    truck::seat_at(&mut world.player, errand.at, errand.facing);
}

/// Where the logger stands, got out of the truck in town: beside its cab, on
/// the side of the place at its stop, or else the other, where no one
/// stands, facing away from the truck toward the place.
pub fn exit_spot(world: &World) -> Option<((i32, i32), Facing)> {
    let errand = errand(world)?;
    let rect = truck::footprint(errand.at, errand.facing);
    let cab = cab(errand.at, errand.facing).center();
    let x = cab.x as i32;
    let above = ((x, rect.y as i32), Facing::Up);
    let below = ((x, rect.bottom() as i32 + BODY_H), Facing::Down);
    // Down the lane (D88), beside it: west or east, level with the cab.
    let foot = cab.y as i32 + BODY_H / 2;
    let west = ((rect.x as i32 - BODY_W / 2 - 1, foot), Facing::Left);
    let east = ((rect.right() as i32 + BODY_W / 2 + 1, foot), Facing::Right);
    let stop = stop_near(&world.town.map, errand.at);
    let sides = match (errand.facing.is_across(), stop) {
        (false, Some(Stop::LaneEast)) => [east, west],
        (false, _) => [west, east],
        (true, Some(stop)) if stop.south() => [below, above],
        (true, _) => [above, below],
    };
    let map = &world.town.map;
    sides.into_iter().find(|&(feet, _)| {
        let body = crate::cow::body_at(feet);
        crate::cow::free(map, feet) && !someone_in(world, body)
    })
}

/// Gets the logger out of the truck in town, at `exit_spot`, parked at the
/// stop it stands at if any, or refuses where there is no room.
pub fn get_out(world: &mut World, events: &mut Vec<Event>) {
    let Some((feet, facing)) = exit_spot(world) else {
        events.push(Event::GetOutRefused);
        return;
    };
    let stop = stop(world);
    let Some(truck) = world.truck.as_mut() else { return };
    truck.driven = false;
    if let Some(stop) = stop {
        events.push(Event::Parked { stop });
    }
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
    let (Some(errand), Some(middle), Some(facing)) = (errand(world), middle(world), shown(world)) else { return };
    if let Some(corner) = turns::seen(world, turns::TRUCK) {
        turns::draw_shadow("truck_turn", 0, corner, middle + truck::SHADOW, truck::TRUCK_SHADOW_TAG, d);
    } else {
        d.sprite(truck::sprite(facing), middle + truck::SHADOW)
            .flip_x(facing == Facing::Left)
            .blend(Blend::Darker)
            .tag(truck::TRUCK_SHADOW_TAG, 0);
    }
    let Some(((x, y), facing)) = crate::truck_trailer::in_town(world) else { return };
    crate::truck_trailer::draw_shadow_at(vec2(x as f32, y as f32), facing, middle, d);
    let (trailer, truck) = (crate::truck_trailer::town_rect(world), rect(world));
    if let (Some(trailer), Some(truck)) = (trailer, truck) {
        crate::truck_trailer::draw_hitch(trailer, facing, truck, errand.facing, d);
    }
}

/// The truck's small trailer in town among its figures, with the loads past
/// the bed's (D67).
pub fn draw_trailer(world: &World, d: &mut DrawList) {
    let (Some(truck), Some(((x, y), facing))) = (&world.truck, crate::truck_trailer::in_town(world)) else { return };
    let at = vec2(x as f32, y as f32);
    crate::truck_trailer::draw_at(world, truck, at, facing, middle(world).unwrap_or(at), d);
}

/// The way the truck in town is drawn facing: through a U-turn, the way it
/// faced, then across it (from the front, or the side), then the way it
/// turns to, a third of the turn each.
pub fn shown(world: &World) -> Option<Facing> {
    let errand = errand(world)?;
    let Some(turn) = errand.turn else { return Some(errand.facing) };
    let third = world.tuning.truck.town_turn_steps.max(1).div_ceil(3);
    let across = if turn.to.is_across() { Facing::Down } else { Facing::Right };
    Some(match turn.left {
        left if left > 2 * third => errand.facing,
        left if left > third => across,
        _ => turn.to,
    })
}

/// The truck in town among its figures, with its bed's load.
pub fn draw(world: &World, d: &mut DrawList) {
    let (Some(truck), Some(middle), Some(facing)) = (&world.truck, middle(world), shown(world)) else { return };
    if let Some(corner) = turns::seen(world, turns::TRUCK) {
        truck::draw_corner(&truck::on_bed(world, truck), middle, corner, d);
        return;
    }
    d.sprite(truck::sprite(facing), middle)
        .flip_x(facing == Facing::Left)
        .tag(truck::TRUCK_TAG, 0);
    crate::wheels::draw(crate::wheels::truck(facing), middle, facing, crate::wheels::TRUCK, d);
    let shown = Truck { facing, ..truck.clone() };
    truck::draw_bed(&truck::on_bed(world, &shown), middle, &truck::TRUCK_BED, d);
}

/// The truck is in town only with the logger there or on the trip; it keeps
/// to the street's lower row facing along it, or the lane's line facing up
/// or down it, its head facing either, on the town's open cells; and it
/// turns round only with the logger at the wheel.
pub fn check(world: &World) -> Result<(), String> {
    let Some(truck) = &world.truck else { return Ok(()) };
    let Some(errand) = truck.errand else { return Ok(()) };
    if !town::here(world) && !town::traveling(world) {
        return Err("the truck is in town without the logger".to_string());
    }
    let turn = lane_turn(&world.town.map);
    let on_street = errand.at.1 == turn.1 && (errand.facing.is_across() || errand.at.0 == turn.0);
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
    if errand.turn.is_some() && !truck.driven {
        return Err("the truck in town turning round with no one at the wheel".to_string());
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
