//! Fishing (D101): with the rod bought, a fresh `a` facing water casts a line,
//! the bobber landing up to `[fishing] cast` cells out over it; the logger
//! stands and waits; after a while the bobber dips, a bite, and a fresh `a`
//! within `bite` seconds lands the fish. A card shows what it is and how
//! long, it goes in the book (`book`), and it is let go: catch and release,
//! so nothing is kept, sold or carried. A bite missed gets away and the line
//! stays out for the next; `a`, `b` or an arrow while waiting reels it in.
//!
//! What bites depends on the water (the homestead's pond, the river, the
//! town's pond), the season, the part of the day and the rain (`Fish`), each
//! with a weight, so some are common and some rare. The town's pond holds one
//! fish, Old Whiskers, who bites only after dusk, when Hank has gone home.
//!
//! The waits, the fish and its length come from a hash of the day, its step
//! and the casts so far, never an `Rng`, so the orders' draws and the
//! animals' are left alone.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::book::{self, Entry};
use crate::clock::Part;
use crate::hud::{HUD_TAG, KEY_COLOR, TEXT_COLOR};
use crate::menu::DIM_COLOR;
use crate::seasons::{Season, Weather};
use crate::{Event, Facing, Item, World, clock, seasons, shop, town, trees, water};

/// The tags of the rod and its line, of the bobber, and the HUD id of the
/// catch's card.
pub const ROD_TAG: &str = "rod";
pub const BOBBER_TAG: &str = "bobber";
pub const CARD_ID: u32 = 5;

/// The catch's card, top middle of the screen.
pub const CARD: Rect = Rect::new(60.0, 14.0, 200.0, 46.0);

/// The line's color, cream, and the rod's, bark.
const LINE_COLOR: Color = Color::hex(0xc4cfdc);
/// The line over winter's snow, where the other would be lost (D112).
const SNOW_LINE_COLOR: Color = Color::hex(0x686b7a);
const ROD_COLOR: Color = Color::hex(0x5c3f2f);

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FishingTuning {
    /// Cells out the bobber lands at most, in a straight line over water.
    pub cast: u32,
    /// Seconds until a bite, at least and at most; and in the town's pond.
    pub wait: [f32; 2],
    pub town_wait: [f32; 2],
    /// Seconds a bite lasts, and the catch's card shows.
    pub bite: f32,
    pub card: f32,
}

/// The water a line is cast in.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Water {
    /// The homestead's pond, or any still water on its map.
    Pond,
    River,
    /// The town's pond.
    Town,
}

/// A fish of the book.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Fish {
    Minnow,
    Bluegill,
    Perch,
    Bass,
    Catfish,
    Carp,
    BrookTrout,
    RainbowTrout,
    Salmon,
    Pike,
    Eel,
    OldWhiskers,
}

impl Fish {
    /// Every fish, in the book's order, each its frame of the sprite `fish`.
    pub const ALL: [Fish; 12] = [
        Fish::Minnow,
        Fish::Bluegill,
        Fish::Perch,
        Fish::Bass,
        Fish::Catfish,
        Fish::Carp,
        Fish::BrookTrout,
        Fish::RainbowTrout,
        Fish::Salmon,
        Fish::Pike,
        Fish::Eel,
        Fish::OldWhiskers,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Fish::Minnow => "Minnow",
            Fish::Bluegill => "Bluegill",
            Fish::Perch => "Perch",
            Fish::Bass => "Bass",
            Fish::Catfish => "Catfish",
            Fish::Carp => "Carp",
            Fish::BrookTrout => "Brook trout",
            Fish::RainbowTrout => "Rainbow trout",
            Fish::Salmon => "Salmon",
            Fish::Pike => "Pike",
            Fish::Eel => "Eel",
            Fish::OldWhiskers => "Old Whiskers",
        }
    }

    /// Where and when it bites, for the book, in lines of 21 glyphs.
    pub fn hint(self) -> &'static str {
        match self {
            Fish::Minnow => "Pond or river, by\nday.",
            Fish::Bluegill => "The pond by day.\nNot in winter.",
            Fish::Perch => "The pond, all year.",
            Fish::Bass => "The pond at dawn or\ndusk, spring and\nsummer.",
            Fish::Catfish => "The pond at night.\nNot in winter.",
            Fish::Carp => "The pond by day,\nsummer and fall.",
            Fish::BrookTrout => "The river by day.\nNot in winter.",
            Fish::RainbowTrout => "The river at dawn or\ndusk, spring and\nsummer.",
            Fish::Salmon => "The river in fall.",
            Fish::Pike => "The river, all year.\nRare.",
            Fish::Eel => "The river at night,\nor in the rain.",
            Fish::OldWhiskers => "Hank's pond in town,\nafter dark.",
        }
    }

    /// Its frame of the sprite `fish`.
    pub fn frame(self) -> u32 {
        Fish::ALL.iter().position(|&fish| fish == self).unwrap_or(0) as u32
    }

    /// Its length, in centimeters, at least and at most.
    pub fn cm(self) -> [u32; 2] {
        match self {
            Fish::Minnow => [5, 9],
            Fish::Bluegill => [12, 22],
            Fish::Perch => [15, 30],
            Fish::Bass => [30, 55],
            Fish::Catfish => [40, 80],
            Fish::Carp => [50, 90],
            Fish::BrookTrout => [20, 40],
            Fish::RainbowTrout => [30, 60],
            Fish::Salmon => [60, 100],
            Fish::Pike => [50, 110],
            Fish::Eel => [40, 90],
            Fish::OldWhiskers => [118, 126],
        }
    }

    /// How often it bites beside the others that would, 0 when it would not:
    /// by the water, the season, the part of the day and the rain.
    pub fn weight(self, water: Water, season: Season, part: Part, rain: bool) -> u32 {
        let winter = season == Season::Winter;
        let warm = matches!(season, Season::Spring | Season::Summer);
        let light = part != Part::Night;
        let edge = matches!(part, Part::Dawn | Part::Dusk);
        let (at, bites, weight) = match self {
            Fish::Minnow => (water != Water::Town, light, 6),
            Fish::Bluegill => (water == Water::Pond, !winter && part == Part::Day, 5),
            Fish::Perch => (water == Water::Pond, true, 4),
            Fish::Bass => (water == Water::Pond, warm && edge, 4),
            Fish::Catfish => (water == Water::Pond, !winter && part == Part::Night, 5),
            Fish::Carp => (water == Water::Pond, matches!(season, Season::Summer | Season::Fall) && part == Part::Day, 1),
            Fish::BrookTrout => (water == Water::River, !winter && light, 5),
            Fish::RainbowTrout => (water == Water::River, warm && edge, 5),
            Fish::Salmon => (water == Water::River, season == Season::Fall, 4),
            Fish::Pike => (water == Water::River, true, if winter { 3 } else { 1 }),
            Fish::Eel => (water == Water::River, !winter && (part == Part::Night || rain), 4),
            Fish::OldWhiskers => (water == Water::Town, matches!(part, Part::Dusk | Part::Night), 1),
        };
        if at && bites { weight } else { 0 }
    }
}

/// What the line is doing.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum State {
    /// Out, for `left` steps more until something may bite.
    Waiting { left: u32 },
    /// `fish`, `cm` long, has the bobber down for `left` steps more.
    Bite { fish: Fish, cm: u32, left: u32 },
    /// Landed: its card shows for `left` steps more. `new` to the book, and
    /// `best` when the longest of its kind yet.
    Card { fish: Fish, cm: u32, new: bool, best: bool, left: u32 },
}

/// A line cast.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Cast {
    /// The bobber, on the water.
    pub at: Vec2,
    pub water: Water,
    pub state: State,
    /// Waits begun on this cast, which with the clock picks the next.
    pub waits: u32,
    /// Steps since the cast, for the bobber's bob.
    pub age: u32,
}

/// Whether the rod is owned.
pub fn owned(world: &World) -> bool {
    shop::owned(world, Item::Rod)
}

/// Whether the logger is fishing.
pub fn fishing(world: &World) -> bool {
    world.fishing.is_some()
}

/// Whether the line is out with nothing on it yet: the logger stands still
/// and watches (`book::watching`).
pub fn waiting(world: &World) -> bool {
    matches!(world.fishing, Some(Cast { state: State::Waiting { .. } | State::Bite { .. }, .. }))
}

/// Where a cast from here would land and in what water, if the logger may
/// cast: the rod owned, on foot with empty hands, and water within two cells
/// ahead, the bobber going as far out over it as the cast reaches.
pub fn spot(world: &World) -> Option<(Vec2, Water)> {
    if !owned(world)
        || world.menu.is_some()
        || world.cut.is_some()
        || world.fishing.is_some()
        || crate::haul::hands_full(world)
        || crate::truck::riding(world)
        || crate::decor::seated(world)
        || crate::mower::pushing(world)
        || crate::mower::riding(world)
        || town::traveling(world)
        || crate::folk::talking(world)
    {
        return None;
    }
    let map = town::map(world);
    let ahead = crate::planting::ahead(&world.player, map)?;
    let (dx, dy) = world.player.facing.delta();
    let cell_at = |n: i64| {
        let (col, row) = (i64::from(ahead.col) + n * i64::from(dx), i64::from(ahead.row) + n * i64::from(dy));
        (col >= 0 && row >= 0).then(|| Cell::new(col as u32, row as u32))
    };
    let wet = |cell: Cell| map.kind(cell) == Some(water::WATER_KIND);
    // The bank may be a cell wide ahead of the logger's feet.
    let first = (0..2).find(|&n| cell_at(n).is_some_and(wet))?;
    let reach = i64::from(world.tuning.fishing.cast.max(1));
    let last = (first..first + reach).take_while(|&n| cell_at(n).is_some_and(wet)).last()?;
    let cell = cell_at(last)?;
    let water = if town::here(world) {
        Water::Town
    } else if water::on_river(map, cell) {
        Water::River
    } else {
        Water::Pond
    };
    Some((map.cell_rect(cell).center(), water))
}

/// A fresh `a` with a cast to make: the line goes out. Returns whether it
/// did, and the logger stands.
pub fn press(world: &mut World, input: &Input, events: &mut Vec<Event>) -> bool {
    if !input.newly_pressed(&world.prev_input).a {
        return false;
    }
    let Some((at, water)) = spot(world) else { return false };
    let left = wait(world, water, 0);
    world.fishing = Some(Cast { at, water, state: State::Waiting { left }, waits: 1, age: 0 });
    world.player.walk = 0;
    events.push(Event::Cast { x: at.x, y: at.y });
    true
}

/// A number from the day, its step and `salt`, the same every run.
fn roll(world: &World, salt: u32) -> u32 {
    trees::hash(world.clock.day.wrapping_mul(7919).wrapping_add(salt), world.clock.tick ^ 0x5f1d)
}

/// Steps until the next bite may come, for the `waits`th wait of a cast.
fn wait(world: &World, water: Water, waits: u32) -> u32 {
    let tuning = &world.tuning.fishing;
    let [lo, hi] = if water == Water::Town { tuning.town_wait } else { tuning.wait };
    let (lo, hi) = ((lo * 60.0).round().max(1.0) as u32, (hi * 60.0).round().max(1.0) as u32);
    lo + roll(world, waits) % (hi.saturating_sub(lo) + 1)
}

/// What would bite in `water` now, each with its weight.
pub fn biting(world: &World, water: Water) -> Vec<(Fish, u32)> {
    let season = seasons::now(world);
    let part = clock::now(world);
    let rain = seasons::weather(world) == Weather::Rain;
    (Fish::ALL.into_iter())
        .map(|fish| (fish, fish.weight(water, season, part, rain)))
        .filter(|&(_, weight)| weight > 0)
        .collect()
}

/// The fish that bites now and its length, if any would.
fn pick(world: &World, water: Water, waits: u32) -> Option<(Fish, u32)> {
    let biting = biting(world, water);
    let total: u32 = biting.iter().map(|&(_, weight)| weight).sum();
    if total == 0 {
        return None;
    }
    let mut at = roll(world, waits.wrapping_add(101)) % total;
    let fish = biting.iter().find_map(|&(fish, weight)| {
        if at < weight {
            return Some(fish);
        }
        at -= weight;
        None
    })?;
    let [lo, hi] = fish.cm();
    // The lesser of two rolls, so a long one is rarer.
    let span = hi.saturating_sub(lo) + 1;
    let (a, b) = (roll(world, waits.wrapping_add(211)) % span, roll(world, waits.wrapping_add(307)) % span);
    Some((fish, lo + a.min(b)))
}

/// One step fishing: the wait, the bite and the card. The logger stands
/// through all of it. Returns true: the step is the line's.
pub fn step(world: &mut World, input: &Input, events: &mut Vec<Event>) -> bool {
    let Some(mut cast) = world.fishing else { return false };
    let fresh = input.newly_pressed(&world.prev_input);
    let arrow = fresh.left || fresh.right || fresh.up || fresh.down;
    world.player.walk = 0;
    cast.age = cast.age.saturating_add(1);
    let tuning = &world.tuning.fishing;
    let (bite, card) = ((tuning.bite * 60.0).round().max(1.0) as u32, (tuning.card * 60.0).round().max(1.0) as u32);
    match cast.state {
        State::Waiting { .. } if fresh.a || fresh.b || arrow => {
            world.fishing = None;
            events.push(Event::ReeledIn);
            return true;
        }
        State::Waiting { left } if left > 1 => cast.state = State::Waiting { left: left - 1 },
        State::Waiting { .. } => match pick(world, cast.water, cast.waits) {
            Some((fish, cm)) => {
                cast.state = State::Bite { fish, cm, left: bite };
                events.push(Event::Bite { fish });
            }
            // Nothing bites here now: the line waits on.
            None => {
                cast.state = State::Waiting { left: wait(world, cast.water, cast.waits) };
                cast.waits += 1;
            }
        },
        State::Bite { fish, cm, .. } if fresh.a => {
            let (new, best) = book::record(world, Entry::Fish(fish), cm, events);
            events.push(Event::FishCaught { fish, cm, new, best });
            cast.state = State::Card { fish, cm, new, best, left: card };
        }
        State::Bite { .. } if fresh.b || arrow => {
            world.fishing = None;
            events.push(Event::ReeledIn);
            return true;
        }
        State::Bite { fish, cm, left } if left > 1 => cast.state = State::Bite { fish, cm, left: left - 1 },
        State::Bite { fish, .. } => {
            events.push(Event::FishAway { fish });
            cast.state = State::Waiting { left: wait(world, cast.water, cast.waits) };
            cast.waits += 1;
        }
        State::Card { fish, left, .. } if fresh.a || fresh.b || left <= 1 => {
            world.fishing = None;
            events.push(Event::Released { fish });
            return true;
        }
        State::Card { fish, cm, new, best, left } => {
            cast.state = State::Card { fish, cm, new, best, left: left - 1 };
        }
    }
    world.fishing = Some(cast);
    true
}

/// The tip of the rod, held out the way the logger faces.
pub fn tip(world: &World) -> Vec2 {
    let feet = world.player.feet();
    feet + match world.player.facing {
        Facing::Right => vec2(8.0, -13.0),
        Facing::Left => vec2(-8.0, -13.0),
        Facing::Down => vec2(4.0, -8.0),
        Facing::Up => vec2(4.0, -16.0),
    }
}

/// The logger's hand on the rod.
fn hand(world: &World) -> Vec2 {
    let feet = world.player.feet();
    feet + match world.player.facing {
        Facing::Right => vec2(3.0, -6.0),
        Facing::Left => vec2(-3.0, -6.0),
        Facing::Down | Facing::Up => vec2(4.0, -6.0),
    }
}

/// Where the bobber is drawn: on the water, a pixel down every other beat,
/// and under through a bite.
pub fn bobber(cast: &Cast) -> (Vec2, u32) {
    match cast.state {
        State::Bite { .. } => (cast.at + vec2(0.0, 1.0), 1),
        State::Card { .. } => (cast.at, 0),
        State::Waiting { .. } => (cast.at + vec2(0.0, ((cast.age / 30) % 2) as f32), 0),
    }
}

/// The steps the bobber is in the air at a cast, and the first of them, with
/// the rod still drawn back (D112): the drawing's alone, for the line is out
/// from the press.
pub const FLY_STEPS: u32 = 18;
const BACK_STEPS: u32 = 5;
/// The steps between two rings round the bobber, and how long one spreads.
const RING_TURN: u32 = 96;
const RING_STEPS: u32 = 30;

/// The rod, the line and the bobber, in the world, over the figures: the rod
/// drawn back and thrown, the line sagging as it waits and straight at a bite,
/// the rod bent to it.
pub fn draw(world: &World, d: &mut DrawList) {
    let Some(cast) = &world.fishing else { return };
    let (tip, hand) = (tip(world), hand(world));
    let bite = matches!(cast.state, State::Bite { .. });
    let card = matches!(cast.state, State::Card { .. });
    let back = cast.age < BACK_STEPS && !card;
    let toward = (cast.at - tip).normalized();
    let tip = if back {
        vec2(2.0 * hand.x - tip.x, tip.y - 1.0)
    } else if bite {
        whole(tip + toward * 2.5 + vec2(0.0, 1.5))
    } else {
        tip
    };
    if !card && cast.age > FLY_STEPS {
        rings(cast, bite, d);
    }
    // The rod in two halves, so it bends.
    let middle = whole((hand + tip) / 2.0 - vec2(0.0, if bite { 1.5 } else { 0.0 }));
    d.line(hand, middle, ROD_COLOR).tag(ROD_TAG, 0);
    d.line(middle, tip, ROD_COLOR).tag(ROD_TAG, 0);
    if card {
        return;
    }
    let (rest, frame) = bobber(cast);
    let (at, sag) = if cast.age < FLY_STEPS {
        // Up and over from the rod to the water.
        let t = cast.age.saturating_sub(BACK_STEPS) as f32 / (FLY_STEPS - BACK_STEPS) as f32;
        (whole(tip + (rest - tip) * t - vec2(0.0, 40.0 * t * (1.0 - t))), -4.0 * t)
    } else if bite {
        (rest, 0.0)
    } else {
        // Slack once it lies on the water.
        (rest, 5.0_f32.min((cast.age - FLY_STEPS) as f32 * 0.25))
    };
    let end = at - vec2(0.0, 2.0);
    let mut from = tip;
    let winter = crate::seasons::now(world) == crate::seasons::Season::Winter;
    let color = if winter { SNOW_LINE_COLOR } else { LINE_COLOR };
    for part in 1..=LINE_PARTS {
        let t = part as f32 / LINE_PARTS as f32;
        let to = whole(tip + (end - tip) * t + vec2(0.0, 4.0 * sag * t * (1.0 - t)));
        d.line(from, to, color).tag(ROD_TAG, 1);
        from = to;
    }
    d.sprite("bobber", at).frame(frame).tag(BOBBER_TAG, 0);
}

fn whole(at: Vec2) -> Vec2 {
    vec2(at.x.round(), at.y.round())
}

/// The straight pieces the line is drawn in.
const LINE_PARTS: u32 = 8;

/// A ring spreading round the bobber now and then, and one after another at a
/// bite: its two sides, paler as it is young.
fn rings(cast: &Cast, bite: bool, d: &mut DrawList) {
    let turn = if bite { RING_STEPS / 2 } else { RING_TURN };
    let age = (cast.age - FLY_STEPS) % turn;
    if age >= RING_STEPS {
        return;
    }
    let r = 2.0 + (age as f32 * 0.2).floor();
    let color = Color::hex(if age < RING_STEPS / 2 { 0xc4cfdc } else { 0x5289b0 });
    for (x, y, w) in [(-r - 1.0, -1.0, 1.0), (r, -1.0, 1.0), (-r, 0.0, 2.0), (r - 2.0, 0.0, 2.0), (-r + 1.0, -2.0, 2.0), (r - 3.0, -2.0, 2.0)] {
        d.rect(Rect::new(cast.at.x.round() + x, cast.at.y.round() + y, w, 1.0), color).tag(BOBBER_TAG, 1);
    }
}

/// The catch's card, in screen space: the fish, its name and its length.
pub fn draw_card(world: &World, d: &mut DrawList) {
    let Some(Cast { state: State::Card { fish, cm, new, best, .. }, .. }) = world.fishing else { return };
    crate::hud::panel(CARD, CARD_ID, d);
    let picture = Rect::new(CARD.x + 6.0, CARD.y + 6.0, 44.0, 34.0);
    d.rect(picture, book::WATER_COLOR).tag(HUD_TAG, CARD_ID);
    book::draw_fish(d, fish, vec2(picture.center().x, picture.center().y + 8.0), CARD_ID);
    let left = CARD.x + 58.0;
    d.text(vec2(left, CARD.y + 6.0), fish.name(), TEXT_COLOR).tag(HUD_TAG, CARD_ID);
    d.text(vec2(left, CARD.y + 18.0), format!("{cm} cm"), TEXT_COLOR).tag(HUD_TAG, CARD_ID);
    let (note, color) = match (new, best) {
        (true, _) => ("New in the book", KEY_COLOR),
        (false, true) => ("Your longest yet", KEY_COLOR),
        _ => ("Back it goes", DIM_COLOR),
    };
    d.text(vec2(left, CARD.y + 30.0), note, color).tag(HUD_TAG, CARD_ID);
}

/// A line is out only with the rod owned, on foot, its bobber over water of
/// the map the logger is on.
pub fn check(world: &World) -> Result<(), String> {
    let Some(cast) = &world.fishing else { return Ok(()) };
    if !owned(world) {
        return Err("a line is cast with no rod".to_string());
    }
    if crate::truck::riding(world) || crate::decor::seated(world) || world.menu.is_some() {
        return Err("a line is cast from a seat, a wheel or a menu".to_string());
    }
    let map = town::map(world);
    if map.cell_at(cast.at).and_then(|cell| map.kind(cell)) != Some(water::WATER_KIND) {
        return Err(format!("the bobber at {:?} is not on water", cast.at));
    }
    if (cast.water == Water::Town) != town::here(world) {
        return Err(format!("a line in the {:?} with the logger at {:?}", cast.water, world.town.place));
    }
    Ok(())
}
