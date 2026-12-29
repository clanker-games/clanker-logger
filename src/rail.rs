//! The rail line and the train that passes on it (D28). A train is due on a
//! schedule and enters from past one edge of the map, and leaves past the
//! other, stopping short of the logger, the cow or the sled when one is on the
//! track ahead, and waits until they are clear. Its bells ring as long before
//! it reaches the crossing whichever way it runs (D42): a train from the nearer
//! edge waits off the map through `warn` seconds of them, and one from the far
//! edge runs onto the map silently until it is as far from the crossing. From
//! the bells until its tail has passed the crossing the track is closed: the
//! logger's walk does not step onto it (`gate`), nor ever into the train. Its
//! smoke is `smoke`'s.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::smoke::{self, Puff};
use crate::{Event, Facing, World, cow, map_rect};

pub const TRAIN_TAG: &str = "train";
pub const TRAIN_SHADOW_TAG: &str = "train_shadow";
pub const SIGNAL_TAG: &str = "signal";

/// The map's spawn of each of the crossing's signals, and the kind of the rails.
pub const SIGNAL_SPAWN: &str = "signal";
pub const RAIL_KIND: &str = "rail";
/// The deck that carries the rails over the river, solid (D40).
pub const TRESTLE_KIND: &str = "trestle";

/// How far short of the station's stop a train north asks whether the car
/// has logs to take, in pixels: well before it slows for it.
pub const NEARING: i32 = 256;

/// How far past the crossing's middle a train's tail must be before the track
/// opens again: the road's half and a cell.
pub const CLEAR: f32 = 16.0;

/// The train's width, and the lengths of its engine and of a flatcar, each with
/// the coupling behind it, in pixels before the outline: its sprites' sizes.
pub const WIDTH: i32 = 12;
pub const ENGINE_LEN: i32 = 38;
pub const CAR_LEN: i32 = 28;

/// How far the funnel is behind the engine's front.
pub const FUNNEL: f32 = 5.0;

/// How far down and right of a car its shadow falls (D20).
pub const SHADOW: Vec2 = vec2(3.0, 2.0);

/// Steps each lamp of a signal stays lit while it flashes.
pub const FLASH_STEPS: u32 = 20;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RailTuning {
    /// Seconds from the start until the first train enters the map.
    pub first: f32,
    /// Seconds between one train entering and the next.
    pub every: f32,
    /// Seconds the signals flash, with the track closed, before a train enters.
    pub warn: f32,
    /// Flatcars behind the engine.
    pub cars: u32,
    /// Pixels a second the train runs at: 120 is 2 a step.
    pub speed: f32,
    /// Pixels a second it runs at within `slow_within` of where it must stop,
    /// and while it pulls away.
    pub slow_speed: f32,
    pub slow_within: f32,
    /// Pixels short of what is on the track ahead that it stops.
    pub stop_gap: f32,
    /// Seconds it pulls away at `slow_speed` after a stop.
    pub pull_away: f32,
    /// Steps between puffs of smoke while the engine is on the map.
    pub smoke_every: u32,
    /// Seconds a puff lasts, and pixels a second it drifts west and rises.
    pub smoke_life: f32,
    pub smoke_drift: f32,
    pub smoke_rise: f32,
    /// The widest a puff grows, in pixels of radius, halfway through its life.
    pub smoke_size: f32,
}

impl RailTuning {
    pub fn steps(seconds: f32) -> u32 {
        (seconds * 60.0).round().max(0.0) as u32
    }

    /// Steps from the start until the first train's signals flash.
    pub fn first_due(&self) -> u32 {
        Self::steps(self.first).saturating_sub(Self::steps(self.warn))
    }

    /// The train's length, from the front of the engine to the back of the last car.
    pub fn length(&self) -> i32 {
        ENGINE_LEN + CAR_LEN * self.cars as i32
    }

    fn px_a_step(speed: f32) -> i32 {
        (speed * DT).round().max(0.0) as i32
    }
}

/// A train out on the line: flashing before it comes, then running.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Train {
    /// `Down` runs south, `Up` north.
    pub heading: Facing,
    /// Steps since it was due and out on the line.
    pub age: u32,
    /// Its age when its bells began and the track closed, once they have.
    pub rang: Option<u32>,
    /// Steps it waits off the map through its bells, then 0: a train from the
    /// nearer edge rings before it enters.
    pub bells: u32,
    /// Whether its tail has passed the crossing, opening the track again.
    pub past: bool,
    /// The y of its front: the engine's bottom edge running south, its top edge
    /// running north.
    pub nose: i32,
    /// Pixels it moved on the last step.
    pub moved: i32,
    /// Steps of pulling away left after a stop.
    pub pull: u32,
    /// Whether it is stopped for something on the track.
    pub held: bool,
    /// The logs it took at the station, on its last car, until it lays them
    /// on the log deck (D66, D74).
    #[serde(default)]
    pub cargo: Vec<crate::Piece>,
    /// Whether it has passed the station, or stopped there and taken the
    /// car's logs.
    #[serde(default)]
    pub called: bool,
    /// Steps it has stood at the station, or at the log deck.
    #[serde(default)]
    pub dwell: u32,
}

/// The line's state.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Rail {
    /// Steps until the next train is due, 0 once it is and the last has not left.
    pub until: u32,
    /// The way the next train runs.
    pub next: Facing,
    pub train: Option<Train>,
    pub puffs: Vec<Puff>,
    /// Puffs made so far, for each one's shares.
    pub puffed: u32,
    /// Whether the gate held the logger off the track on the last step.
    pub held_back: bool,
}

impl Rail {
    pub fn new(tuning: &RailTuning) -> Rail {
        Rail {
            until: tuning.first_due(),
            next: Facing::Down,
            train: None,
            puffs: Vec::new(),
            puffed: 0,
            held_back: false,
        }
    }

    /// Whether the track is closed: from a train's bells until its tail has
    /// passed the crossing.
    pub fn closed(&self) -> bool {
        self.train.as_ref().is_some_and(|train| train.rang.is_some() && !train.past)
    }
}

/// The track: the columns of rail cells, the map's whole height, over the
/// river on the trestle.
pub fn track(map: &Map) -> Rect {
    let area = map_rect(map);
    let (w, _) = map.cell_size();
    let cols: Vec<u32> = (0..map.width())
        .filter(|&col| map.kind(Cell::new(col, 0)) == Some(RAIL_KIND))
        .collect();
    let (Some(first), Some(last)) = (cols.first(), cols.last()) else {
        return Rect::new(area.x, area.y, 0.0, 0.0);
    };
    let x = map.cell_rect(Cell::new(*first, 0)).x;
    Rect::new(x, area.y, ((last - first + 1) * w) as f32, area.h)
}

/// The train's box on the ground, from its front to the back of its last car.
pub fn train_rect(train: &Train, map: &Map, tuning: &RailTuning) -> Rect {
    let mid = track(map).center().x;
    let len = tuning.length();
    let top = if train.heading == Facing::Down { train.nose - len } else { train.nose };
    Rect::new(mid - (WIDTH / 2) as f32, top as f32, WIDTH as f32, len as f32)
}

/// The train going by, heard (D109): where its rumble is, the point of it
/// nearest the ear, its level and its pitch, louder and a touch higher the
/// faster it runs, and quiet but still there stopped. None with no train on
/// the map, in town, asleep, on the trip or under the map screen, where the
/// world stands still.
pub fn rumble(world: &World) -> Option<Rumble> {
    let train = world.rail.train.as_ref().filter(|train| train.bells == 0)?;
    if crate::clock::asleep(world) || crate::town::traveling(world) || crate::town::here(world) || world.overview.is_some() {
        return None;
    }
    let tuning = &world.tuning.rail;
    let whole = train_rect(train, &world.map, tuning);
    let ear = crate::animals::ear(world);
    let at = vec2(ear.x.clamp(whole.x, whole.right()), ear.y.clamp(whole.y, whole.bottom()));
    let full = (tuning.speed / 60.0).max(1.0);
    let share = (train.moved.unsigned_abs() as f32 / full).min(1.0);
    Some(Rumble { at, level: RUMBLE_STILL + (1.0 - RUMBLE_STILL) * share, pitch: 0.85 + 0.15 * share })
}

/// The level of a train's rumble stopped, of its level at full speed.
pub const RUMBLE_STILL: f32 = 0.35;

/// A train's rumble as heard: see `rumble`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rumble {
    pub at: Vec2,
    pub level: f32,
    pub pitch: f32,
}

/// Its engine and cars, front first: each one's box and its sprite, a car
/// that carries the station's logs bare under them.
pub fn parts(train: &Train, map: &Map, all: &crate::Tuning) -> Vec<(Rect, &'static str)> {
    let tuning = &all.rail;
    let whole = train_rect(train, map, tuning);
    let south = train.heading == Facing::Down;
    let mut parts = Vec::new();
    let mut from = 0;
    let car = |index: u32| if cargo_on(train, all, index).is_empty() { "flatcar" } else { "flatcar_empty" };
    for (len, name) in std::iter::once((ENGINE_LEN, "engine")).chain((0..tuning.cars).map(|index| (CAR_LEN, car(index))))
    {
        let y = if south { whole.bottom() as i32 - from - len } else { whole.y as i32 + from };
        parts.push((Rect::new(whole.x, y as f32, WIDTH as f32, len as f32), name));
        from += len;
    }
    parts
}

/// The station's logs (D66) that the train's car `index`, from the front,
/// carries: the last car the first `[station] capacity`, the car before it
/// the next, as the station's cars held them (D85), and the first car any
/// left over.
pub fn cargo_on<'a>(train: &'a Train, tuning: &crate::Tuning, index: u32) -> &'a [crate::Piece] {
    let Some(from_last) = tuning.rail.cars.checked_sub(index + 1) else { return &[] };
    let per_car = tuning.station.capacity;
    if index == 0 {
        let from = (from_last as usize * per_car.max(1) as usize).min(train.cargo.len());
        return &train.cargo[from..];
    }
    crate::station::on_car(&train.cargo, per_car, from_last as usize)
}

/// What is on the track: the logger's feet's box, and the cow's and the sled's,
/// each the box the logger's feet had at its point of the trail, and the
/// truck's footprint (D39) and its trailer's box (D67), the tractor's (D56), its trailer's parts (D58)
/// and its jinker's (D87). The logger
/// never steps into the train, and the train stops `stop_gap` short of all
/// three, so the cow and sled, coming along a trail whose bends between them
/// reach at most half their gap toward it, never run into it either.
pub fn on_track(world: &World) -> Vec<Rect> {
    let track = track(&world.map);
    let mut boxes = vec![world.player.body.rect()];
    if let Some(cow) = &world.cow {
        boxes.push(cow::body_at(cow.at()));
        boxes.push(cow.sled_rect(&world.tuning.cow));
    }
    boxes.extend(vehicles(world));
    boxes.retain(|rect| rect.overlaps(track));
    boxes
}

/// The boxes of the truck, the tractor, what they tow and the mowers (D91), as
/// `on_track` has them.
pub fn vehicles(world: &World) -> Vec<Rect> {
    let mut boxes: Vec<Rect> = world.truck.iter().map(|truck| truck.rect()).collect();
    boxes.extend(world.tractor.iter().map(|tractor| tractor.rect()));
    if let Some(trailer) = &world.trailer {
        boxes.extend(trailer.parts(world.tuning.trailer.span));
    }
    if let Some(jinker) = &world.jinker {
        boxes.extend(jinker.parts());
    }
    boxes.extend(world.truck_trailer.iter().map(|trailer| trailer.rect()));
    boxes.extend(crate::mower::rects(world));
    boxes
}

/// What the logger's walk may not newly step into: the train, and the track
/// while it is closed.
pub fn fences(world: &World) -> Vec<Rect> {
    let Some(train) = &world.rail.train else { return Vec::new() };
    let mut fences = vec![train_rect(train, &world.map, &world.tuning.rail)];
    if world.rail.closed() {
        fences.insert(0, track(&world.map));
    }
    fences
}

/// Undoes the part of a step of the logger's walk, from `before`, that put
/// their feet's box newly into one of `fences`: the step along x, along y, or
/// both, so they slide along a fence's edge. Whether it held them back.
pub fn gate(body: &mut Body, before: Body, map: &Map, fences: &[Rect]) -> bool {
    let newly = |rect: Rect| fences.iter().any(|f| rect.overlaps(*f) && !before.rect().overlaps(*f));
    if !newly(body.rect()) {
        return false;
    }
    let mut along_x = *body;
    (along_x.y, along_x.rem.y) = (before.y, before.rem.y);
    let mut along_y = *body;
    (along_y.x, along_y.rem.x) = (before.x, before.rem.x);
    *body = if !newly(along_x.rect()) {
        along_x
    } else if !newly(along_y.rect()) && !map.blocks(along_y.rect()) {
        along_y
    } else {
        before
    };
    true
}

/// One step of the line: the schedule, the train, and the smoke.
pub fn step(world: &mut World, events: &mut Vec<Event>) {
    let tuning = world.tuning.rail.clone();
    let rail = &mut world.rail;
    rail.until = rail.until.saturating_sub(1);
    if rail.until == 0 && rail.train.is_none() {
        let heading = rail.next;
        let area = map_rect(&world.map);
        let nose = if heading == Facing::Down { area.y } else { area.bottom() };
        rail.train = Some(Train {
            heading,
            age: 0,
            rang: None,
            bells: 0,
            past: false,
            nose: nose as i32,
            moved: 0,
            pull: 0,
            held: false,
            cargo: Vec::new(),
            called: false,
            dwell: 0,
        });
        rail.next = heading.back();
        rail.until = RailTuning::steps(tuning.every);
    }
    run(world, &tuning, events);
    smoke::step(world, &tuning);
}

/// How near the crossing a train's nose is when its bells begin: `warn`
/// seconds of its run, and as far again as the crossing is from the nearer
/// edge, so a train from that edge rings off the map, before it enters.
pub fn ring_distance(map: &Map, tuning: &RailTuning) -> f32 {
    let (area, at) = (map_rect(map), crossing(map));
    tuning.warn * tuning.speed + (at.y - area.y).min(area.bottom() - at.y)
}

/// How far the train's nose is from the crossing's middle, along its way:
/// below 0 once past it.
pub fn to_crossing(train: &Train, map: &Map) -> f32 {
    let at = crossing(map).y;
    if train.heading == Facing::Down { at - train.nose as f32 } else { train.nose as f32 - at }
}

/// The train's step: its bells, waiting off the map through them if it has not
/// entered, then running as far as the track ahead is clear.
fn run(world: &mut World, tuning: &RailTuning, events: &mut Vec<Event>) {
    let ahead = on_track(world);
    let area = map_rect(&world.map);
    let at = crossing(&world.map);
    let ring = ring_distance(&world.map, tuning);
    let stop = crate::station::stop_nose(world);
    let drop = crate::log_deck::stop_nose(world);
    // Whether the car has logs the log deck has room for (D74), asked only as
    // a train north nears the station, since it lays out the deck to find out.
    let nearing = (world.rail.train.as_ref()).zip(stop).is_some_and(|(train, stop)| {
        train.heading == Facing::Up && !train.called && (0..=NEARING).contains(&(train.nose - stop))
    });
    // No charcoal, no stop (M20).
    let loaded = nearing
        && crate::station::coal(world) > 0
        && crate::station::load(world) > 0
        && crate::station::shippable(world) > 0;
    let wait = RailTuning::steps(world.tuning.station.wait);
    let mut ship = false;
    let mut unload = false;
    let Some(train) = &mut world.rail.train else { return };
    let south = train.heading == Facing::Down;
    if train.rang.is_none() && to_crossing(train, &world.map) <= ring {
        train.rang = Some(train.age);
        let entered = if south { train.nose > area.y as i32 } else { train.nose < area.bottom() as i32 };
        if !entered {
            train.bells = RailTuning::steps(tuning.warn);
        }
        events.push(Event::TrainDue { heading: train.heading, x: at.x, y: at.y });
    }
    train.age += 1;
    // The bell rings as the lamps change, for `warn` seconds; `TrainDue` rang
    // the first.
    if let Some(rang) = train.rang {
        let since = train.age - rang;
        if since < RailTuning::steps(tuning.warn) && since.is_multiple_of(FLASH_STEPS) {
            events.push(Event::Bell { x: at.x, y: at.y });
        }
    }
    if train.bells > 0 {
        train.bells -= 1;
        return;
    }
    let len = tuning.length();
    // The pixels to the nearest thing ahead on the track, past the tail.
    let room = (ahead.iter())
        .filter_map(|rect| {
            if south {
                (rect.bottom() as i32 > train.nose - len).then(|| rect.y as i32 - train.nose)
            } else {
                (rect.y < (train.nose + len) as f32).then(|| train.nose - rect.bottom() as i32)
            }
        })
        .min();
    let blocked = room.map_or(i32::MAX, |room| room - tuning.stop_gap.round() as i32);
    // A northbound train stops at the station for the logs on its car (D66),
    // its last car beside the station's, and passes it once it has them or if
    // it comes to the station with the car bare or the log deck full; then,
    // with logs on, at the log deck by the crossing to lay them (D74).
    let calling = if south {
        None
    } else if !train.called {
        match stop {
            Some(stop) if train.nose >= stop && loaded => Some(train.nose - stop),
            Some(stop) => {
                train.called = train.nose < stop;
                None
            }
            None => None,
        }
    } else if !train.cargo.is_empty() {
        drop.filter(|&drop| train.nose >= drop).map(|drop| train.nose - drop)
    } else {
        None
    };
    let free = blocked.min(calling.unwrap_or(i32::MAX));
    if calling == Some(0) && blocked > 0 {
        if train.dwell == 0 {
            let x = track(&world.map).center().x;
            events.push(Event::TrainCalled { x, y: train.nose as f32 });
        }
        train.dwell += 1;
        if train.dwell >= wait {
            if train.called {
                unload = true;
            } else {
                ship = true;
                train.called = true;
            }
            train.dwell = 0;
            train.pull = RailTuning::steps(tuning.pull_away);
        }
    }
    let (full, slow) = (RailTuning::px_a_step(tuning.speed), RailTuning::px_a_step(tuning.slow_speed));
    let want = if free <= tuning.slow_within.round() as i32 || train.pull > 0 { slow } else { full };
    let moved = want.min(free.max(0));
    if moved > 0 && train.moved == 0 && train.held {
        train.pull = RailTuning::steps(tuning.pull_away);
    }
    train.pull = train.pull.saturating_sub(1);
    if moved == 0 && !train.held && blocked <= 0 {
        train.held = true;
        let x = track(&world.map).center().x;
        events.push(Event::TrainHeld { x, y: train.nose as f32 });
    } else if moved > 0 {
        train.held = false;
    }
    train.moved = moved;
    train.nose += if south { moved } else { -moved };
    let tail = if south { (train.nose - len) as f32 - at.y } else { at.y - (train.nose + len) as f32 };
    train.past |= train.rang.is_some() && tail > CLEAR;
    let gone = if south { train.nose - len >= area.bottom() as i32 } else { train.nose + len <= area.y as i32 };
    let heading = train.heading;
    if ship {
        crate::station::ship(world, events);
    }
    if unload {
        crate::station::arrive(world, events);
    }
    if gone {
        world.rail.train = None;
        events.push(Event::TrainPassed { heading });
    }
}

/// Where the funnel is, while the train is running.
/// The crossing, between its two signals: where its bell is heard from (D38).
pub fn crossing(map: &Map) -> Vec2 {
    let signals: Vec<Vec2> = (map.spawns_of(SIGNAL_SPAWN)).map(|cell| map.cell_rect(cell).center()).collect();
    match signals.len() {
        0 => track(map).center(),
        n => signals.iter().fold(Vec2::ZERO, |sum, &at| sum + at) / n as f32,
    }
}

pub fn funnel(train: &Train, map: &Map) -> Option<Vec2> {
    if train.bells > 0 {
        return None;
    }
    let x = track(map).center().x;
    let y = if train.heading == Facing::Down { train.nose as f32 - FUNNEL } else { train.nose as f32 + FUNNEL };
    Some(vec2(x, y))
}

/// The cars' shadows, with the others.
pub fn draw_shadows(world: &World, view: Rect, d: &mut DrawList) {
    let Some(train) = &world.rail.train else { return };
    for (rect, name) in parts(train, &world.map, &world.tuning) {
        if rect.overlaps(view) {
            d.sprite(name, rect.pos() + SHADOW)
                .frame(frame(train))
                .blend(Blend::Darker)
                .tag(TRAIN_SHADOW_TAG, 0);
        }
    }
}

fn frame(train: &Train) -> u32 {
    u32::from(train.heading == Facing::Up)
}

/// A sprite of the line for the world's sort: the y of its foot, where it is
/// drawn, its sprite and frame, and its tag.
pub type Drawable = (i32, Vec2, &'static str, u32, (&'static str, u32));

/// The train's engine and cars, front first, then the signals.
pub fn drawables(world: &World) -> Vec<Drawable> {
    let mut out = Vec::new();
    if let Some(train) = &world.rail.train {
        for (index, (rect, name)) in parts(train, &world.map, &world.tuning).into_iter().enumerate() {
            out.push((rect.bottom() as i32, rect.pos(), name, frame(train), (TRAIN_TAG, index as u32)));
        }
    }
    for (index, cell) in world.map.spawns_of(SIGNAL_SPAWN).enumerate() {
        let rect = world.map.cell_rect(cell);
        let foot = vec2(rect.center().x, rect.bottom() - 1.0);
        let frame = signal_frame(&world.rail, index);
        out.push((foot.y as i32, foot, "signal", frame, (SIGNAL_TAG, index as u32)));
    }
    out
}

/// The frame of signal `index`: dark while the track is open, and while it is
/// closed one lamp lit and then the other, the two signals by turns.
pub fn signal_frame(rail: &Rail, index: usize) -> u32 {
    let Some(train) = rail.train.as_ref().filter(|_| rail.closed()) else { return 0 };
    let since = train.age - train.rang.unwrap_or(train.age);
    let lit = 1 + (since / FLASH_STEPS) % 2;
    if index.is_multiple_of(2) { lit } else { 3 - lit }
}

/// One of `drawables`, and the station's logs over the last car that
/// carries them (D66).
pub fn draw_one(world: &World, index: usize, d: &mut DrawList) {
    let (_, at, name, frame, (kind, id)) = drawables(world)[index];
    d.sprite(name, at).frame(frame).tag(kind, id);
    if let Some(train) = world.rail.train.as_ref().filter(|_| name == "engine") {
        // Its rods, by how far it has run (D112); running north, they are up by
        // its front.
        let up = if train.heading == Facing::Up { 19.0 } else { 0.0 };
        let turn = train.nose.div_euclid(3).rem_euclid(4) as u32;
        d.sprite("engine_rods", at - vec2(0.0, up)).frame(turn).tag(kind, id);
    }
    if let Some(train) = &world.rail.train
        && kind == TRAIN_TAG
        && id > 0
    {
        let cargo = cargo_on(train, &world.tuning, id - 1);
        if !cargo.is_empty() {
            let car = Rect::new(at.x, at.y, WIDTH as f32, CAR_LEN as f32);
            crate::station::draw_logs(cargo, car, d);
        }
    }
}

/// The track and the train's box, in the debug layer.
pub fn draw_debug(world: &World, d: &mut DrawList) {
    let Some(train) = &world.rail.train else { return };
    d.debug().rect_outline(track(&world.map), Color::RED);
    d.debug().rect_outline(train_rect(train, &world.map, &world.tuning.rail), Color::YELLOW);
}

pub fn check(world: &World) -> Result<(), String> {
    let rail = &world.rail;
    if let Some(train) = &rail.train {
        if !matches!(train.heading, Facing::Down | Facing::Up) {
            return Err(format!("the train runs {:?}, not along the line", train.heading));
        }
        let rect = train_rect(train, &world.map, &world.tuning.rail);
        if let Some(on) = on_track(world).into_iter().find(|on| on.overlaps(rect)) {
            return Err(format!("the train at {rect:?} runs over {on:?} on the track"));
        }
    }
    smoke::check(world)
}
