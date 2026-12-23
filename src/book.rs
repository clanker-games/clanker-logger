//! The book (D101): every kind of animal the logger has watched and every fish
//! they have caught, two pages of the map screen beside the map (`overview`).
//! Each page lists its entries, "???" until found, with a picture, where and
//! when to look, the day it was first found and how many since; a fish keeps
//! the longest caught.
//!
//! An animal is watched, not just passed: the logger sitting on a seat (D70),
//! waiting on a line cast (`fishing`) or looking through the binoculars
//! (`glass`), with the animal calm and in view for `[book] watch` seconds. At
//! night it must stand in a light, the logger's lantern or a lamp post set
//! down. The owl, never seen (D37), is found by hearing it hoot while
//! watching. A fish goes in when it is landed. The first of a kind is a
//! `Discovered`, with a line above the hint bar (`tips`).
//!
//! The book is kept in a save (`Kept::book`); the animals themselves are not
//! (D36).

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::animals::{Kind, Voice};
use crate::clock::Part;
use crate::fishing::Fish;
use crate::hud::{HUD_TAG, KEY_COLOR, TEXT_COLOR};
use crate::menu::DIM_COLOR;
use crate::{Event, World, camera, clock, decor, fishing, glass, town};

/// The id the book's pages are drawn with, under the HUD's tag.
pub const BOOK_ID: u32 = 4;

/// The top-left of a page's list and the step between its rows.
pub const LIST_AT: Vec2 = vec2(12.0, 24.0);
pub const ROW: f32 = 9.0;
/// The rows of a page's list in view at once.
pub const ROWS: usize = 14;
/// The picture of the entry picked, and the left of what is written under it.
pub const PICTURE: Rect = Rect::new(136.0, 23.0, 172.0, 40.0);
/// The line along a page's foot.
pub const FOOT_Y: f32 = 155.0;

/// The colors behind a picture, grass and water, the night an owl calls in,
/// and the dark over one not found.
pub const GRASS_COLOR: Color = Color::hex(0x4a7840);
pub const WATER_COLOR: Color = Color::hex(0x2f5e86);
const NIGHT_COLOR: Color = Color::hex(0x1e3658);
const DARK_COLOR: Color = Color::hex(0x5a64a0);

/// Pixels in from the view's edges, and up from the hint bar and the tips'
/// band, that an animal must be to count as in view.
const INSET: f32 = 6.0;
const FOOT: f32 = 24.0;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BookTuning {
    /// Seconds an animal is watched, calm and in view, before it is found.
    pub watch: f32,
    /// Seconds `b` is held before the binoculars are up.
    pub glass_raise: f32,
    /// The farthest the view swings from the logger through them, across and
    /// up or down, in pixels.
    pub glass_reach: [f32; 2],
    /// Pixels a step the view pans while an arrow is held, any way, diagonals
    /// too.
    pub glass_pan: f32,
    /// Pixels ahead the way faced the view starts when they come up.
    pub glass_lead: f32,
    /// How much nearer the lenses bring the world: 2 shows it twice as big.
    pub glass_zoom: f32,
}

/// Something the book has a place for.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Entry {
    Animal(Kind),
    /// The owl, heard and never seen.
    Owl,
    Fish(Fish),
}

/// The animals' page, in its order: the common ones, then what the water,
/// the feeders and the far places bring.
pub const ANIMALS: [Entry; 18] = [
    Entry::Animal(Kind::Deer),
    Entry::Animal(Kind::Rabbit),
    Entry::Animal(Kind::Fox),
    Entry::Animal(Kind::Bird),
    Entry::Owl,
    Entry::Animal(Kind::Squirrel),
    Entry::Animal(Kind::Duck),
    Entry::Animal(Kind::Heron),
    Entry::Animal(Kind::Cardinal),
    Entry::Animal(Kind::Turkey),
    Entry::Animal(Kind::Raccoon),
    Entry::Animal(Kind::Moose),
    Entry::Animal(Kind::Bear),
    Entry::Animal(Kind::Stag),
    // One for each season, from winter.
    Entry::Animal(Kind::SnowHare),
    Entry::Animal(Kind::Fawn),
    Entry::Animal(Kind::Turtle),
    Entry::Animal(Kind::Goose),
];

impl Entry {
    /// Its name in the book.
    pub fn name(self) -> &'static str {
        match self {
            Entry::Animal(Kind::Deer) => "Deer",
            Entry::Animal(Kind::Rabbit) => "Rabbit",
            Entry::Animal(Kind::Fox) => "Fox",
            Entry::Animal(Kind::Bird) => "Robin",
            Entry::Owl => "Owl",
            Entry::Animal(Kind::Squirrel) => "Squirrel",
            Entry::Animal(Kind::Duck) => "Duck",
            Entry::Animal(Kind::Heron) => "Heron",
            Entry::Animal(Kind::Cardinal) => "Cardinal",
            Entry::Animal(Kind::Turkey) => "Turkey",
            Entry::Animal(Kind::Raccoon) => "Raccoon",
            Entry::Animal(Kind::Moose) => "Moose",
            Entry::Animal(Kind::Bear) => "Bear",
            Entry::Animal(Kind::Stag) => "White stag",
            Entry::Animal(Kind::SnowHare) => "Snow hare",
            Entry::Animal(Kind::Fawn) => "Fawn",
            Entry::Animal(Kind::Turtle) => "Turtle",
            Entry::Animal(Kind::Goose) => "Goose",
            Entry::Fish(fish) => fish.name(),
        }
    }

    /// Where and when to look for it, in lines of 21 glyphs at most, three
    /// at most.
    pub fn hint(self) -> &'static str {
        match self {
            Entry::Animal(Kind::Deer) => "Woods and clearings,\nday and night.",
            Entry::Animal(Kind::Rabbit) => "Grass anywhere, in\nhops.",
            Entry::Animal(Kind::Fox) => "The woods. More of\nthem after dusk.",
            Entry::Animal(Kind::Bird) => "Grass by day. Gone\nat dusk.",
            Entry::Owl => "Never seen. Sit out\nat night and listen.",
            Entry::Animal(Kind::Squirrel) => "The woods by day.",
            Entry::Animal(Kind::Duck) => "On the pond and the\nriver. Not in winter.",
            Entry::Animal(Kind::Heron) => "The water's edge.\nShy. Not in winter.",
            Entry::Animal(Kind::Cardinal) => "Comes to a bird\nfeeder, winter too.",
            Entry::Animal(Kind::Turkey) => "Comes to a corn\ntrough by day.",
            Entry::Animal(Kind::Raccoon) => "Comes to a corn\ntrough after dusk.",
            Entry::Animal(Kind::Moose) => "The far bank. Likes\nsalt. Watch from far.",
            Entry::Animal(Kind::Bear) => "The hills of the\ngiant oaks. Sleeps\nall winter.",
            Entry::Animal(Kind::Stag) => "Comes to salt at\nfirst light. Watch\nfrom far.",
            Entry::Animal(Kind::SnowHare) => "Grass anywhere, in\nwinter only.",
            Entry::Animal(Kind::Fawn) => "Woods and clearings,\nin spring only.",
            Entry::Animal(Kind::Turtle) => "The water's edge, in\nsummer only.",
            Entry::Animal(Kind::Goose) => "On the water, in\nfall only.",
            Entry::Fish(fish) => fish.hint(),
        }
    }

    /// Whether it is a fish.
    pub fn is_fish(self) -> bool {
        matches!(self, Entry::Fish(_))
    }
}

/// The fishes' page, in its order.
pub fn fishes() -> Vec<Entry> {
    Fish::ALL.into_iter().map(Entry::Fish).collect()
}

/// An entry found.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Found {
    pub entry: Entry,
    /// The day it was first watched or caught.
    pub day: u32,
    /// How many have been watched or caught.
    pub count: u32,
    /// A fish's longest, in centimeters; 0 for an animal.
    #[serde(default)]
    pub best: u32,
}

/// The book: what has been found, in the order it was.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Book {
    pub found: Vec<Found>,
}

/// What the book has of `entry`, if it is found.
pub fn found(world: &World, entry: Entry) -> Option<&Found> {
    world.book.found.iter().find(|found| found.entry == entry)
}

/// How many of `entries` are found.
pub fn count(world: &World, entries: &[Entry]) -> usize {
    entries.iter().filter(|&&entry| found(world, entry).is_some()).count()
}

/// Writes one more of `entry` in the book, `cm` long if it is a fish.
/// Returns whether it is new to the book, and whether it is the longest of
/// its kind yet. The first of a kind is a `Discovered`.
pub fn record(world: &mut World, entry: Entry, cm: u32, events: &mut Vec<Event>) -> (bool, bool) {
    let day = world.clock.day;
    if let Some(found) = world.book.found.iter_mut().find(|found| found.entry == entry) {
        found.count = found.count.saturating_add(1);
        let best = cm > found.best;
        if best {
            found.best = cm;
        }
        return (false, best);
    }
    world.book.found.push(Found { entry, day, count: 1, best: cm });
    events.push(Event::Discovered { entry });
    (true, cm > 0)
}

/// Whether the logger is watching: at home, sitting on a seat, waiting on a
/// line, or looking through the binoculars.
pub fn watching(world: &World) -> bool {
    !town::here(world) && (decor::seated(world) || fishing::waiting(world) || glass::up(world))
}

/// The part of the world in which an animal counts as in view.
pub fn sight(world: &World) -> Rect {
    if glass::up(world) {
        return glass::sight(world);
    }
    let view = camera::view(world.camera);
    Rect::new(view.x + INSET, view.y + INSET, view.w - 2.0 * INSET, view.h - INSET - FOOT)
}

/// The lights an animal may be watched in at night: the logger's lantern and
/// each lamp post set down, each a middle and a radius.
fn lights(world: &World) -> Vec<(Vec2, f32)> {
    let tuning = &world.tuning.clock;
    let mut lights = vec![(world.player.feet(), tuning.lantern_radius)];
    lights.extend(decor::lamps(world).into_iter().map(|(_, at)| (at, tuning.window_radius * 1.5)));
    lights
}

/// One step of watching: each animal calm and in view, and by night in a
/// light, is watched a step longer, and found once it has been watched long
/// enough; one that bolts, flies or leaves the view starts over. The owl is
/// found by a hoot in this step's `fresh` events.
pub fn step(world: &mut World, fresh: &[Event], events: &mut Vec<Event>) {
    if !watching(world) {
        return;
    }
    let sight = sight(world);
    let need = (world.tuning.book.watch * 60.0).round().max(1.0) as u32;
    let night = clock::now(world) == Part::Night;
    let lights = lights(world);
    let mut seen: Vec<Kind> = Vec::new();
    for animal in world.wildlife.animals.iter_mut() {
        if animal.logged {
            continue;
        }
        let lit = !night || lights.iter().any(|&(at, radius)| at.distance(animal.at) < radius);
        if animal.calm() && lit && sight.contains(animal.at) {
            animal.watched += 1;
            if animal.watched >= need {
                animal.logged = true;
                seen.push(animal.kind);
            }
        } else {
            animal.watched = 0;
        }
    }
    for kind in seen {
        record(world, Entry::Animal(kind), 0, events);
    }
    let hoot = fresh.iter().any(|event| matches!(event, Event::Called { voice: Voice::Hoot, .. }));
    if hoot {
        record(world, Entry::Owl, 0, events);
    }
}

/// The size of an animal's sprite, for its picture.
fn size(kind: Kind) -> (i32, i32) {
    match kind {
        Kind::Deer | Kind::Stag => (14, 13),
        Kind::Rabbit => (9, 8),
        Kind::Fox => (14, 8),
        Kind::Bird | Kind::Cardinal => (6, 5),
        Kind::Squirrel => (9, 8),
        Kind::Duck => (9, 6),
        Kind::Heron => (8, 13),
        Kind::Turkey => (11, 10),
        Kind::Raccoon => (13, 7),
        Kind::Moose => (18, 15),
        Kind::Bear => (16, 10),
        Kind::SnowHare => (9, 8),
        Kind::Fawn => (10, 9),
        Kind::Turtle => (9, 5),
        Kind::Goose => (11, 7),
    }
}

/// A fish drawn twice its size with the bottom middle of its picture at `at`.
pub fn draw_fish(d: &mut DrawList, fish: Fish, at: Vec2, id: u32) {
    d.sprite("fish", at).frame(fish.frame()).stretch(16, 8).tag(HUD_TAG, id);
}

/// Where an entry lives, round its picture (D112): pines and what grows under
/// them on land, reeds and lily pads on the water.
fn draw_place(back: Color, d: &mut DrawList) {
    let things: &[(&str, u32, f32, f32)] = match back {
        GRASS_COLOR => &[
            ("pine", 0, 9.0, 34.0),
            ("sprig", 12, 26.0, 37.0),
            ("sprig", 15, 47.0, 24.0),
            ("sprig", 21, 62.0, 36.0),
            ("sprig", 18, 116.0, 33.0),
            ("sprig", 12, 133.0, 20.0),
            ("pine", 5, 148.0, 32.0),
            ("pine", 2, 162.0, 37.0),
        ],
        WATER_COLOR => &[
            ("reed", 0, 8.0, 37.0),
            ("reed", 6, 17.0, 38.0),
            ("pad", 0, 34.0, 30.0),
            ("pad", 3, 51.0, 15.0),
            ("pad", 1, 128.0, 33.0),
            ("reed", 3, 155.0, 37.0),
            ("reed", 0, 164.0, 38.0),
        ],
        _ => &[],
    };
    for &(name, frame, x, y) in things {
        d.sprite(name, vec2(PICTURE.x + x, PICTURE.y + y)).frame(frame).tag(HUD_TAG, BOOK_ID);
    }
}

/// The tag of the card of a first find.
pub const FIND_TAG: &str = "book_find";

/// The card of an animal new to the book (D112): its picture and its name on a
/// little board that slides in from the left, stays a while and slides back.
pub fn draw_find(world: &World, d: &mut DrawList) {
    let Some(find) = world.fx.finds.first() else { return };
    let name = find.entry.name();
    let wide = 46.0 + 8.0 * name.len().max(8) as f32;
    let near = find.age.min(crate::fx::FIND_STEPS - 1 - find.age).min(16) as f32 / 16.0;
    // Quick at first, then easing to its place.
    let out = 1.0 - (1.0 - near) * (1.0 - near);
    let at = vec2((-wide + (wide + 6.0) * out).round(), 6.0);
    crate::hud::panel(Rect::new(at.x, at.y, wide, 32.0), BOOK_ID, d);
    let tile = Rect::new(at.x + 5.0, at.y + 5.0, 32.0, 22.0);
    let back = match find.entry {
        Entry::Animal(Kind::Duck | Kind::Goose) => WATER_COLOR,
        Entry::Animal(_) => GRASS_COLOR,
        _ => NIGHT_COLOR,
    };
    d.rect(tile, back).tag(FIND_TAG, 0);
    let foot = vec2(tile.center().x, tile.bottom() - 3.0);
    match find.entry {
        Entry::Animal(kind) => {
            let frame = (find.age / 40) % 2;
            d.sprite(kind.sprite(), foot).frame(frame).tag(FIND_TAG, 1);
        }
        _ => d.text(vec2(tile.x + 4.0, tile.y + 7.0), "hoo", TEXT_COLOR).tag(FIND_TAG, 1),
    }
    d.text(vec2(tile.right() + 5.0, at.y + 6.0), name, TEXT_COLOR).tag(FIND_TAG, 2);
    d.text(vec2(tile.right() + 5.0, at.y + 18.0), "new find", KEY_COLOR).tag(FIND_TAG, 3);
}

/// The picture of `entry`, found or not, in `PICTURE`.
fn draw_picture(world: &World, entry: Entry, d: &mut DrawList) {
    let known = found(world, entry).is_some();
    let back = match entry {
        Entry::Fish(_) | Entry::Animal(Kind::Duck | Kind::Goose) => WATER_COLOR,
        Entry::Owl | Entry::Animal(_) => GRASS_COLOR,
    };
    d.rect(PICTURE, back).tag(HUD_TAG, BOOK_ID);
    draw_place(back, d);
    // One not found yet, or only heard, is somewhere out there in the dark.
    if !known || entry == Entry::Owl {
        d.rect(PICTURE, DARK_COLOR).blend(Blend::Multiply).tag(HUD_TAG, BOOK_ID);
    }
    if known && entry == Entry::Owl {
        d.sprite("moon", vec2(PICTURE.right() - 38.0, PICTURE.y + 13.0)).tag(HUD_TAG, BOOK_ID);
    }
    d.rect_outline(PICTURE, DIM_COLOR).tag(HUD_TAG, BOOK_ID);
    let foot = vec2(PICTURE.center().x.floor(), PICTURE.bottom() - 8.0);
    match entry {
        _ if !known => {
            d.text(vec2(foot.x - 4.0, PICTURE.center().y - 4.0), "?", TEXT_COLOR).tag(HUD_TAG, BOOK_ID);
        }
        Entry::Owl => {
            d.text(vec2(foot.x - 28.0, PICTURE.center().y - 4.0), "hoo-hoo", TEXT_COLOR).tag(HUD_TAG, BOOK_ID);
        }
        Entry::Fish(fish) => draw_fish(d, fish, foot, BOOK_ID),
        Entry::Animal(kind) => {
            let (w, h) = size(kind);
            d.sprite(kind.sprite(), foot).stretch(w, h).tag(HUD_TAG, BOOK_ID);
        }
    }
}

/// What is written under the picture of `entry`: its name, where to look,
/// and what the book has of it.
pub fn lines(world: &World, entry: Entry) -> Vec<(String, Color)> {
    let found = found(world, entry);
    let mut lines = vec![(if found.is_some() { entry.name() } else { "???" }.to_string(), TEXT_COLOR)];
    lines.extend(entry.hint().split('\n').map(|line| (line.to_string(), DIM_COLOR)));
    while lines.len() < 4 {
        lines.push((String::new(), DIM_COLOR));
    }
    match (found, entry) {
        (Some(found), Entry::Fish(_)) => {
            lines.push((format!("First on day {}", found.day), TEXT_COLOR));
            lines.push((format!("Caught {}", found.count), TEXT_COLOR));
            lines.push((format!("Longest {} cm", found.best), KEY_COLOR));
        }
        (Some(found), Entry::Owl) => {
            lines.push((format!("First on day {}", found.day), TEXT_COLOR));
            lines.push((format!("Heard {}", found.count), TEXT_COLOR));
        }
        (Some(found), Entry::Animal(_)) => {
            lines.push((format!("First on day {}", found.day), TEXT_COLOR));
            lines.push((format!("Watched {}", found.count), TEXT_COLOR));
        }
        (None, Entry::Fish(_)) => lines.push(("Not caught yet".to_string(), DIM_COLOR)),
        (None, Entry::Owl) => lines.push(("Not heard yet".to_string(), DIM_COLOR)),
        (None, Entry::Animal(_)) => lines.push(("Not watched yet".to_string(), DIM_COLOR)),
    }
    lines
}

/// The first row a page of `len` rows shows with `row` picked: the list
/// scrolls to keep the row picked in view, a row from its foot until the
/// page's last.
pub fn top(len: usize, row: usize) -> usize {
    (row + 2).saturating_sub(ROWS).min(len.saturating_sub(ROWS))
}

/// A page of the book in the map screen's panel: its `entries` listed down
/// the left, the one at `row` marked, and to the right that one's picture
/// and what the book has of it; along the foot, how to fill the page.
pub fn draw_page(world: &World, entries: &[Entry], row: usize, d: &mut DrawList) {
    let top = top(entries.len(), row);
    let last = (top + ROWS).min(entries.len());
    for (index, &entry) in entries.iter().enumerate().take(last).skip(top) {
        let y = LIST_AT.y + ROW * (index - top) as f32;
        let known = found(world, entry).is_some();
        if index == row {
            let band = Rect::new(LIST_AT.x - 2.0, y - 1.0, PICTURE.x - LIST_AT.x - 4.0, ROW);
            d.rect(band, crate::menu::BAND_COLOR).tag(HUD_TAG, BOOK_ID);
            d.text(vec2(LIST_AT.x, y), ">", KEY_COLOR).tag(HUD_TAG, BOOK_ID);
        }
        let (name, color) = if known { (entry.name(), TEXT_COLOR) } else { ("???", DIM_COLOR) };
        d.text(vec2(LIST_AT.x + 10.0, y), name, color).tag(HUD_TAG, BOOK_ID);
    }
    // More rows above or below the list, marked beside its first and last.
    if top > 0 {
        d.text(vec2(LIST_AT.x, LIST_AT.y), "^", DIM_COLOR).tag(HUD_TAG, BOOK_ID);
    }
    if last < entries.len() {
        d.text(vec2(LIST_AT.x, LIST_AT.y + ROW * (ROWS - 1) as f32), "v", DIM_COLOR).tag(HUD_TAG, BOOK_ID);
    }
    let Some(&entry) = entries.get(row) else { return };
    draw_picture(world, entry, d);
    let mut y = PICTURE.bottom() + 6.0;
    for (line, color) in lines(world, entry) {
        if !line.is_empty() {
            d.text(vec2(PICTURE.x, y), &line, color).tag(HUD_TAG, BOOK_ID);
        }
        y += 10.0;
    }
    let foot = match entry.is_fish() {
        true => "Cast the rod facing water.",
        false => "Watch from a seat or with binoculars.",
    };
    d.text(vec2(LIST_AT.x, FOOT_Y), foot, DIM_COLOR).tag(HUD_TAG, BOOK_ID);
}

/// Nothing is found twice, a found entry has been found at least once on a
/// day there was, and only a fish has a length.
pub fn check(world: &World) -> Result<(), String> {
    let found = &world.book.found;
    for (index, entry) in found.iter().enumerate() {
        if found[..index].iter().any(|other| other.entry == entry.entry) {
            return Err(format!("{:?} is in the book twice", entry.entry));
        }
        if entry.count == 0 || entry.day == 0 || entry.day > world.clock.day {
            return Err(format!("{:?} was found {} times, first on day {}", entry.entry, entry.count, entry.day));
        }
        if entry.best > 0 && !entry.entry.is_fish() {
            return Err(format!("{:?} is {} cm long, and no fish", entry.entry, entry.best));
        }
    }
    Ok(())
}
