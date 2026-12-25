//! Tips (D89): a short line, once, the first time a mechanic matters, in a
//! band of its own just above the hint bar, and a notice when a shop puts
//! something new on sale. The hint bar says what the keys do where the logger
//! stands; a tip says what to do next when nothing on screen would, such as
//! where the giant oaks are or that the jinker goes on at the barn with Shift.
//!
//! Each tip shows once a game: the tips seen are kept in a save
//! (`Kept::tips`). A notice that something is new on sale is not kept: the
//! first step after a new game or a load takes what is on sale as known, so a
//! load never repeats one. One line shows at a time, for `[hud] tip_seconds`,
//! the rest waiting their turn; the clock of a line stands still while the
//! map screen, the talk box, sleep or the trip to town covers it. `[hud] tips`
//! off, nothing is queued and nothing shows.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::hud::{BAND_COLOR, COLUMNS, Hint, KEY_COLOR, TEXT_COLOR};
use crate::{Event, Item, World, shop};

/// The tag of everything a tip draws.
pub const TIP_TAG: &str = "tip";

/// The tip's band, just above the hint bar's, and its text's top-left.
pub const BAND: Rect = Rect::new(0.0, 158.0, 320.0, 11.0);
pub const TEXT_AT: Vec2 = vec2(4.0, 160.0);

/// The band as an engine `HintBar` (its A149), drawn as the hint bar is, its
/// buttons named for the device pressed last (D94).
pub const TIP_BAR: HintBar = HintBar {
    text_at: TEXT_AT,
    band_color: BAND_COLOR,
    key_color: KEY_COLOR,
    text_color: TEXT_COLOR,
    tag: (TIP_TAG, 0),
    ..HintBar::new(BAND)
};

/// The tips, each shown once a game (D89). The giant oaks' chain, in the
/// order a player meets it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Tip {
    /// The chainsaw bought: the giant oaks it fells, on the map.
    Giants,
    /// The jinker bought: put on at the barn with Shift.
    Jinker,
    /// First at the wheel with the jinker on and empty: the winch at a
    /// giant's butt.
    Winch,
    /// First with a giant on the jinker and the saw shed standing: Shift in
    /// the bay lays it in the cradle.
    Bay,
    /// First with a giant in the cradle: the Saw tab at the shed's door.
    Saw,
    /// First with logs on the station's car and its coal bin empty (M20):
    /// no train stops without charcoal.
    Coal,
    /// The rod bought (D101): cast facing water.
    Rod,
    /// The binoculars bought: hold `b` to look far.
    Glass,
    /// The first entry in the book: where the book is.
    Book,
}

impl Tip {
    pub const ALL: [Tip; 9] =
        [Tip::Giants, Tip::Jinker, Tip::Winch, Tip::Bay, Tip::Saw, Tip::Coal, Tip::Rod, Tip::Glass, Tip::Book];

    /// Its line, keys in yellow as the hint bar names them.
    pub fn line(self) -> Vec<Hint> {
        match self {
            Tip::Giants => vec![note("Giant oaks in the hills:"), key(buttons::START, "map")],
            Tip::Jinker => vec![key(buttons::SHIFT, "at the barn puts the jinker on")],
            Tip::Winch => vec![key("hold {shift}", "at a giant's butt to winch")],
            Tip::Bay => vec![key(buttons::SHIFT, "by the shed's cradle lays it in")],
            Tip::Saw => vec![key(buttons::A, "at the shed's door to saw it")],
            Tip::Coal => vec![note("No coal, no train: charcoal in the bin")],
            Tip::Rod => vec![key(buttons::A, "facing water casts the rod")],
            Tip::Glass => vec![key("hold {b}", "at home to look far ahead")],
            Tip::Book => vec![key(buttons::START, "then > for the book")],
        }
    }
}

/// A line waiting or shown: a tip, or what a shop has newly put on sale.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Note {
    Tip(Tip),
    /// New on sale at one shop: its items, in the shop's order.
    New(Vec<Item>),
    /// A season begins, on its first morning (D96).
    Season(crate::seasons::Season),
    /// Something new went in the book (D101).
    Found(crate::book::Entry),
    /// A building was bought with its lot not clear, and is roped off (D100).
    Roped(Item),
    /// A building's site was laid out, bought on a clear lot or its lot
    /// cleared: it stands the next morning.
    Site(Item),
    /// The town waits at the church for the logger, this morning (D114).
    Vows,
}

impl Note {
    /// Its line: the tip's, or "New at GARAGE: Jinker", the shop by its sign
    /// as the hint bar names it ("warehouse" at home), and with more than one
    /// item how many.
    pub fn line(&self, world: &World) -> Vec<Hint> {
        match self {
            Note::Tip(tip) => tip.line(),
            Note::Season(season) => vec![note(season.notice())],
            Note::Found(entry) => vec![note(&format!("New in the book: {}", entry.name()))],
            Note::Roped(item) => vec![note(&format!("Clear the {}'s lot and it builds", crate::roped::name(*item)))],
            Note::Site(item) => vec![note(&format!("The {} stands by tomorrow morning", crate::roped::name(*item)))],
            Note::Vows => vec![note("The church stands: they wait for you")],
            Note::New(items) => {
                let Some(&first) = items.first() else { return Vec::new() };
                let place = shop::seller(world, first).map_or("", crate::Store::sign);
                let what = if items.len() == 1 {
                    first.name(&world.tuning.shop)
                } else {
                    format!("{} things", items.len())
                };
                vec![note(&format!("New at {place}: {what}"))]
            }
        }
    }
}

/// The tips seen, the lines waiting, the one shown, and what was on sale.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Tips {
    /// Every tip queued or shown this game, kept in a save.
    pub seen: Vec<Tip>,
    /// The lines waiting their turn, first first.
    pub queue: Vec<Note>,
    /// The line shown and the steps it has left.
    pub showing: Option<(Note, u32)>,
    /// The items on sale at the last step, none before the first.
    pub listed: Option<Vec<Item>>,
    /// The last day the line on the vows was queued (D114), 0 before.
    pub vows: u32,
}

fn key(key: &'static str, text: &str) -> Hint {
    Hint {
        key: Some(key),
        text: text.to_string(),
    }
}

fn note(text: &str) -> Hint {
    Hint {
        key: None,
        text: text.to_string(),
    }
}

/// Whether tips are on: the hint bar's and their own switch.
pub fn on(world: &World) -> bool {
    world.tuning.hud.hints && world.tuning.hud.tips
}

/// The items a shop lists right now.
fn on_sale(world: &World) -> Vec<Item> {
    (Item::ALL.into_iter())
        .filter(|&item| shop::seller(world, item).is_some() && shop::on_sale(world, item))
        .collect()
}

/// Whether something covers the band: the ending, the map screen, the talk
/// box, sleep or the trip, when a line waits and its clock stands still.
fn covered(world: &World) -> bool {
    world.ending.is_some()
        || crate::overview::open(world)
        || crate::folk::talking(world)
        || crate::clock::asleep(world)
        || crate::town::traveling(world)
}

/// The logger has come to the church (D115): the line that they are waited for
/// goes.
pub fn come(world: &mut World) {
    world.tips.queue.retain(|note| *note != Note::Vows);
    if matches!(world.tips.showing, Some((Note::Vows, _))) {
        world.tips.showing = None;
    }
}

/// Queues `tip` unless it has been seen.
fn offer(world: &mut World, tip: Tip) {
    if !world.tips.seen.contains(&tip) {
        world.tips.seen.push(tip);
        world.tips.queue.push(Note::Tip(tip));
    }
}

/// A step's tips: what is newly on sale, the tips the step's `events` and the
/// world's state call for, and the line shown counted down, the next taking
/// its place.
pub fn step(world: &mut World, events: &[Event]) {
    let now = on_sale(world);
    let new: Vec<Item> = match &world.tips.listed {
        Some(before) => now.iter().copied().filter(|item| !before.contains(item)).collect(),
        None => Vec::new(),
    };
    world.tips.listed = Some(now);
    if !on(world) {
        world.tips.queue.clear();
        world.tips.showing = None;
        return;
    }
    // One notice a shop, in the shops' order of the items.
    // The shop is the one selling it now, so the nursery's seeds (D88) name
    // the nursery once it stands.
    let mut shops: Vec<Vec<Item>> = Vec::new();
    for item in new {
        let seller = shop::seller(world, item);
        match shops.iter_mut().find(|items| shop::seller(world, items[0]) == seller) {
            Some(items) => items.push(item),
            None => shops.push(vec![item]),
        }
    }
    world.tips.queue.extend(shops.into_iter().map(Note::New));
    for event in events {
        if let Event::Morning { day, .. } = event
            && let Some(season) = crate::seasons::begins(&world.tuning.seasons, *day)
        {
            world.tips.queue.push(Note::Season(season));
        }
        if let Event::LotRoped { item, .. } = event {
            world.tips.queue.push(Note::Roped(*item));
        }
        // A barn or a shed begun: a site until the next morning.
        let begun = match event {
            Event::Bought { item, .. } if !world.roped.contains(item) => Some(*item),
            Event::LotCleared { item } => Some(*item),
            _ => None,
        };
        if let Some(item @ (Item::Barn | Item::Shed)) = begun {
            world.tips.queue.push(Note::Site(item));
        }
        if let Event::Bought { item, .. } = event {
            match item {
                Item::Chainsaw => offer(world, Tip::Giants),
                Item::Jinker => offer(world, Tip::Jinker),
                Item::Rod => offer(world, Tip::Rod),
                Item::Binoculars => offer(world, Tip::Glass),
                _ => {}
            }
        }
        if let Event::Discovered { entry } = event {
            world.tips.queue.push(Note::Found(*entry));
            offer(world, Tip::Book);
        }
    }
    // Each morning the town waits for the logger at the church (D114), after a
    // load too.
    if crate::projects::vows_wait(world) && crate::projects::before_noon(world) && world.tips.vows != world.clock.day {
        world.tips.vows = world.clock.day;
        world.tips.queue.push(Note::Vows);
    }
    if crate::tractor::driving(world) && crate::jinker::hitched(world) && !crate::jinker::loaded(world) {
        offer(world, Tip::Winch);
    }
    if crate::jinker::loaded(world) && crate::shed::built(world) {
        offer(world, Tip::Bay);
    }
    if crate::shed::in_cradle(world).is_some() {
        offer(world, Tip::Saw);
    }
    if crate::station::load(world) > 0 && crate::station::coal(world) == 0 {
        offer(world, Tip::Coal);
    }
    if covered(world) {
        return;
    }
    let steps = (world.tuning.hud.tip_seconds * 60.0).round().max(1.0) as u32;
    world.tips.showing = match world.tips.showing.take() {
        Some((note, left)) if left > 1 => Some((note, left - 1)),
        _ if world.tips.queue.is_empty() => None,
        _ => Some((world.tips.queue.remove(0), steps)),
    };
}

/// The line shown now, if any and nothing covers it.
pub fn shown(world: &World) -> Option<Vec<Hint>> {
    if !on(world) || covered(world) {
        return None;
    }
    let (note, _) = world.tips.showing.as_ref()?;
    Some(note.line(world))
}

/// Checks the line shown fits the band.
pub fn check(world: &World) -> Result<(), String> {
    if let Some((note, _)) = &world.tips.showing {
        let text = crate::hud::line(&note.line(world));
        if text.len() >= COLUMNS {
            return Err(format!("the tip {text:?} is wider than the band"));
        }
    }
    Ok(())
}

/// Draws the line shown in its band, in screen space, keys in yellow.
pub fn draw(world: &World, d: &mut DrawList) {
    let Some(hints) = shown(world) else { return };
    TIP_BAR.draw(&hints, d);
}
