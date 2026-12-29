//! The map screen (D52): `start`, Enter on the keyboard, opens the whole map
//! over the frame and stops the world, the clock, the train and the animals
//! with it, until `start` or `b` closes it. It is the homestead's map drawn two
//! cells a pixel from its cells as they are now, so a felled wood thins and the
//! repaired bridge shows, with the town as a box off the west edge at the far
//! end of its road. On it: the logger, blinking, in town too; the warehouse;
//! the places of the wider map (the fork, the landings, the ford, the bridge,
//! the station's and the cabin's sites); the cow, the truck and the tractor
//! once bought; each giant oak still standing, and each acorn growing into
//! one, paler (D87); and under the town's box, the asks taken, the town's
//! project taken first with each part it still wants (D99). Three asks fill
//! the room over the key, so with more than fits `up` and `down` move the
//! list an entry at a time, and its heading marks which way there is more.
//!
//! Left and right turn to the book's two pages (D101, `book`), the animals
//! watched and the fish caught, where up and down pick an entry, and to the
//! town's, what it gets back with the logger's timber (D118, `town_page`).
//!
//! It is opened only on foot or at the wheel, with no menu open, and not while
//! asleep or on the trip to town. A screen to read, it makes no sound.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::hud::{BAND_COLOR, HUD_TAG, KEY_COLOR, TEXT_COLOR};
use crate::menu::DIM_COLOR;
use crate::seasons::Season;
use crate::{Species, World, clock, river, town};

/// The id its draw commands are tagged with, under the HUD's tag.
pub const OVERVIEW_ID: u32 = 2;
/// The first id of the marks, each under the HUD's tag at this plus its own.
pub const MARK_ID: u32 = 10;

/// The panel, over the whole frame but the hint bar.
pub const PANEL: Rect = Rect::new(4.0, 3.0, 312.0, 164.0);
/// Map cells to a pixel of the screen, each way.
pub const CELLS: u32 = 2;
/// The top-left of the homestead's map on the screen.
pub const MAP_AT: Vec2 = vec2(146.0, 22.0);
/// Pixels between the town's box and the map's west edge, the road's stretch.
const ROAD_GAP: f32 = 34.0;
/// Steps of each half of the logger's blink.
const BLINK: u32 = 20;

/// A page of the map screen: the map, the book's two (D101), and the town's
/// (D118), last so that the others stay where they were and one press left of
/// the map.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Page {
    #[default]
    Map,
    Animals,
    Fish,
    Town,
}

impl Page {
    pub const ALL: [Page; 4] = [Page::Map, Page::Animals, Page::Fish, Page::Town];

    /// Its name in the row of pages along the top.
    pub fn name(self) -> &'static str {
        match self {
            Page::Map => "Map",
            Page::Animals => "Animals",
            Page::Fish => "Fish",
            Page::Town => "Town",
        }
    }

    /// The book's entries it lists; none for the map and the town.
    pub fn entries(self) -> Vec<crate::book::Entry> {
        match self {
            Page::Map | Page::Town => Vec::new(),
            Page::Animals => crate::book::ANIMALS.to_vec(),
            Page::Fish => crate::book::fishes(),
        }
    }

    /// The page `by` along from it, round the ends.
    fn turned(self, by: i32) -> Page {
        let at = Page::ALL.iter().position(|&page| page == self).unwrap_or(0) as i32;
        Page::ALL[(at + by).rem_euclid(Page::ALL.len() as i32) as usize]
    }
}

/// The map screen, while it is open.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Overview {
    /// Steps since it opened, for the logger's blink.
    pub steps: u32,
    /// The page shown, and on a page of the book the row picked (D101).
    #[serde(default)]
    pub page: Page,
    #[serde(default)]
    pub row: u32,
    /// The first entry of the asks' list in view, on the map's page (D99).
    #[serde(default)]
    pub scroll: u32,
}

/// A mark on the map, by what it marks, each tagged `MARK_ID` plus its own.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mark {
    You = 0,
    Home = 1,
    Town = 2,
    Fork = 3,
    Landing = 4,
    Ford = 5,
    Bridge = 6,
    Station = 7,
    Cabin = 8,
    Cow = 9,
    Truck = 10,
    /// The tractor (D56).
    Tractor = 11,
    /// The mill (D77): its sign till it is bought, then the mill (D78).
    Mill = 12,
    /// A standing giant oak (D87), till it is felled.
    Giant = 13,
    /// An acorn growing at a giant's place (D87), paler, till it stands.
    Acorn = 14,
}

/// A standing giant oak's mark, the dark green of its crown, ringed in ink
/// so it stands off the woods drawn round it (D87).
pub const GIANT_COLOR: Color = Color::hex(0x3a6b51);

/// A growing acorn's mark, the paler green of the grass in sun (D87).
pub const ACORN_COLOR: Color = Color::hex(0x6f9a4e);

/// The tractor's mark: its paint, the dark yellow (D56).
pub const TRACTOR_COLOR: Color = Color::hex(0xb07a2a);

impl Mark {
    /// Its id under the HUD's tag.
    pub fn id(self) -> u32 {
        MARK_ID + self as u32
    }
}

/// Whether the map screen is open.
pub fn open(world: &World) -> bool {
    world.overview.is_some()
}

/// Whether `start` would open it now: not asleep, not on the trip to town, and
/// no menu open.
pub fn can_open(world: &World) -> bool {
    !clock::asleep(world) && !town::traveling(world) && world.menu.is_none()
}

/// One step of the map screen: a fresh `start` opens it where it can open, and
/// while it is open a fresh `start` or `b` closes it, a fresh `left` or
/// `right` turns its page (D101), and a fresh `up` or `down` moves the asks'
/// list an entry where there is more of it (D99) or picks a row of the book.
/// Returns whether the step is the screen's, when the rest of the world stands
/// still.
pub fn step(world: &mut World, input: &Input) -> bool {
    let pressed = input.newly_pressed(&world.prev_input);
    if world.overview.is_some() {
        let last = last_scroll(world);
        let Some(open) = &mut world.overview else { return true };
        open.steps = open.steps.saturating_add(1);
        // Left and right turn the page, round the ends; up and down pick a
        // row of the book's, round its ends (D101), and on the map's page
        // move the asks' list (D99).
        let turn = i32::from(pressed.right) - i32::from(pressed.left);
        if turn != 0 {
            open.page = open.page.turned(turn);
            open.row = 0;
        }
        let rows = open.page.entries().len() as i32;
        let pick = i32::from(pressed.down) - i32::from(pressed.up);
        open.scroll = open.scroll.min(last);
        if rows > 0 && pick != 0 {
            open.row = (open.row as i32 + pick).rem_euclid(rows) as u32;
        } else if open.page == Page::Map && pressed.down {
            open.scroll = (open.scroll + 1).min(last);
        } else if open.page == Page::Map && pressed.up {
            open.scroll = open.scroll.saturating_sub(1);
        }
        if pressed.start || pressed.b {
            world.overview = None;
        }
        return true;
    }
    if !pressed.start || !can_open(world) {
        return false;
    }
    world.overview = Some(Overview { steps: 0, page: Page::Map, row: 0, scroll: 0 });
    world.player.walk = 0;
    true
}

/// The color of a block of the map's cells on the screen: what reads most of
/// it, the warehouse, the line, the ways over the river, water, roads, then
/// trees, over grass.
fn color_of(kind: &str) -> Option<(u8, Color)> {
    let (rank, hex) = match kind {
        "building" => (0, 0xa3343a),
        "rail" | "trestle" => (1, 0x9a9ba3),
        "bridge" => (2, 0x85603f),
        "bridge_gap" => (3, 0x1e3658),
        "ford" => (4, 0x5289b0),
        "water" => (5, 0x2f5e86),
        "ballast" => (6, 0x686b7a),
        "gravel" | "paving" | "fixture" | "decor_gravel" | "gate_gravel" => (7, 0x9a9ba3),
        "dirt" | "decor_dirt" | "gate_dirt" => (8, 0xa08257),
        "trunk" | "sapling" => (9, 0x183230),
        _ => return None,
    };
    Some((rank, Color::hex(hex)))
}

/// The trees' color in `color_of`, which the season's stands in for.
const TREES: Color = Color::hex(0x183230);
/// The grass the map is laid on, in summer.
const GRASS: Color = Color::hex(0x4a7840);
/// The places' marks, the landings among them.
const PLACE_COLOR: Color = Color::hex(0x9a9ba3);
/// The town's ground in its box, and the road to it.
const TOWN_COLOR: Color = Color::hex(0x7d6449);

/// The rows of the map on the screen, each a list of runs of one color that is
/// not grass: (x, y, width, color), in screen pixels from `MAP_AT`.
pub fn runs(map: &Map) -> Vec<(u32, u32, u32, Color)> {
    let (w, h) = (map.width().div_ceil(CELLS), map.height().div_ceil(CELLS));
    let mut runs: Vec<(u32, u32, u32, Color)> = Vec::new();
    for y in 0..h {
        let mut open: Option<(u32, Color)> = None;
        for x in 0..=w {
            let color = (x < w).then(|| block(map, x, y)).flatten();
            match (open, color) {
                (Some((_, was)), Some(now)) if was == now => {}
                _ => {
                    if let Some((from, was)) = open.take() {
                        runs.push((from, y, x - from, was));
                    }
                    open = color.map(|now| (x, now));
                }
            }
        }
    }
    runs
}

/// The color of the block at `(x, y)`, or None for grass.
fn block(map: &Map, x: u32, y: u32) -> Option<Color> {
    let mut best: Option<(u8, Color)> = None;
    for dy in 0..CELLS {
        for dx in 0..CELLS {
            let cell = Cell::new(x * CELLS + dx, y * CELLS + dy);
            let Some(found) = map.kind(cell).and_then(color_of) else { continue };
            if best.is_none_or(|(rank, _)| found.0 < rank) {
                best = Some(found);
            }
        }
    }
    best.map(|(_, color)| color)
}

/// The map's grass in the season (D112).
pub fn grass(season: Season) -> Color {
    match season {
        Season::Winter => Color::hex(0xc4cfdc),
        Season::Spring => Color::hex(0x6f9a4e),
        Season::Summer | Season::Fall => GRASS,
    }
}

/// The frame of `map_tree` of a tree in the season, one of two in fall and in
/// spring by `h`.
fn tree_look(season: Season, leafy: bool, h: u32) -> u32 {
    match (season, leafy) {
        (Season::Winter, false) => 1,
        (_, false) => 0,
        (Season::Spring, true) => if h.is_multiple_of(4) { 7 } else { 2 },
        (Season::Summer, true) => 3,
        (Season::Fall, true) => 4 + u32::from(h.is_multiple_of(3)),
        (Season::Winter, true) => 6,
    }
}

/// The spacing of the map's little trees, across and down, and the least of the
/// ground of one that has trees on it.
const STAND: (u32, u32) = (5, 4);
const LEAST: usize = 5;

/// The map's woods (D112): a little tree wherever the ground round it is mostly
/// trees, clear of the roads, the water and the buildings. Each is its foot from
/// the map's top left, and whether it is a leafy one.
pub fn woods(map: &Map, trees: &[crate::trees::Tree]) -> Vec<(u32, u32, bool)> {
    let (w, h) = (map.width().div_ceil(CELLS), map.height().div_ceil(CELLS));
    let at = |x: u32, y: u32| (y * w + x) as usize;
    let mut leafy = vec![false; (w * h) as usize];
    for tree in trees.iter().filter(|tree| tree.species == Species::Maple) {
        let (x, y) = (tree.trunk.col / CELLS, tree.trunk.row / CELLS);
        if x < w && y < h {
            leafy[at(x, y)] = true;
        }
    }
    let ground: Vec<Option<Color>> = (0..h).flat_map(|y| (0..w).map(move |x| (x, y))).map(|(x, y)| block(map, x, y)).collect();
    let mut found = Vec::new();
    for row in 0..h / STAND.1 {
        for col in 0..w / STAND.0 {
            let jog = crate::trees::hash(col ^ 0x91, row);
            let x = col * STAND.0 + 2 + (jog >> 9) % 4;
            let y = row * STAND.1 + 4 + (jog >> 17) % 3;
            if x + 3 > w || y >= h {
                continue;
            }
            let around = || (y.saturating_sub(4)..=y).flat_map(|y| (x - 2..=x + 2).map(move |x| (x, y)));
            let wood = around().filter(|&(x, y)| x < w && ground[at(x, y)] == Some(TREES)).count();
            let clear = around().all(|(x, y)| x >= w || ground[at(x, y)].is_none_or(|color| color == TREES));
            if wood >= LEAST && clear {
                let leaves = around().filter(|&(x, y)| x < w && leafy[at(x, y)]).count();
                found.push((x, y, leaves * 2 > wood));
            }
        }
    }
    found
}

/// A map's picture with its top left at `at`: the grass, the water, the roads
/// and what is built, then its woods.
fn picture(world: &World, map: &Map, trees: &[crate::trees::Tree], at: Vec2, id: u32, d: &mut DrawList) {
    let season = crate::seasons::now(world);
    let size = size(map);
    d.rect(Rect::new(at.x, at.y, size.x, size.y), grass(season)).tag(HUD_TAG, id);
    for (x, y, w, color) in runs(map).into_iter().filter(|run| run.3 != TREES) {
        d.rect(Rect::new(at.x + x as f32, at.y + y as f32, w as f32, 1.0), color).tag(HUD_TAG, id);
    }
    for (x, y, leafy) in woods(map, trees) {
        let look = tree_look(season, leafy, crate::trees::hash(x, y));
        d.sprite("map_tree", at + vec2(x as f32, y as f32 + 1.0)).frame(look).tag(HUD_TAG, id);
    }
}

/// The size of a map on the screen.
fn size(map: &Map) -> Vec2 {
    vec2(map.width().div_ceil(CELLS) as f32, map.height().div_ceil(CELLS) as f32)
}

/// Where a point of a map's world lies on the screen, with the map's top-left
/// at `at`.
fn place(map: &Map, at: Vec2, point: Vec2) -> Vec2 {
    let (x, y) = map.at();
    let (cw, ch) = map.cell_size();
    let scale = vec2((cw * CELLS) as f32, (ch * CELLS) as f32);
    at + vec2(
        ((point.x - x as f32) / scale.x).floor(),
        ((point.y - y as f32) / scale.y).floor(),
    )
}

/// Where a cell of a map lies on the screen.
fn place_cell(map: &Map, at: Vec2, cell: Cell) -> Vec2 {
    place(map, at, map.cell_rect(cell).center())
}

/// The top-left of the town's box: west of the map's west edge by the road's
/// stretch, its street in line with the west road's end.
pub fn town_at(world: &World) -> Vec2 {
    let town = &world.town.map;
    let road = (world.map.spawns_of("west").next()).map_or(MAP_AT, |cell| place_cell(&world.map, MAP_AT, cell));
    let street = (town.spawns_of("east").next()).map_or(Vec2::ZERO, |cell| place_cell(town, Vec2::ZERO, cell));
    vec2(MAP_AT.x - ROAD_GAP - size(town).x, road.y - street.y)
}

/// Where the logger is on the screen, on the map or in the town's box.
pub fn you(world: &World) -> Vec2 {
    let feet = world.player.feet();
    if town::here(world) {
        place(&world.town.map, town_at(world), feet)
    } else {
        place(&world.map, MAP_AT, feet)
    }
}

/// A place of the wider map, by its spawn, its mark and its label, if any.
const PLACES: [(&str, Mark, Option<&str>); 7] = [
    ("fork", Mark::Fork, Some("Fork")),
    ("landing", Mark::Landing, None),
    ("ford", Mark::Ford, Some("Ford")),
    ("bridge_sign", Mark::Bridge, Some("Bridge")),
    ("station_site", Mark::Station, Some("Station")),
    ("cabin_site", Mark::Cabin, Some("Cabin")),
    ("warehouse", Mark::Home, Some("Home")),
];

/// Where the mill's mark goes, in the world: its sign till it is bought, then
/// the middle of the mill; none on a map without its site.
pub fn mill_at(world: &World) -> Option<Vec2> {
    if crate::mill::owned(world) {
        crate::mill::site(&world.map).map(|_| crate::mill::rect(&world.map, crate::mill::HOUSE).center())
    } else {
        crate::mill::sign(&world.map)
    }
}

/// The side of its mark a label goes on.
#[derive(Clone, Copy)]
enum Side {
    Left,
    Right,
    Above,
    Below,
}

/// The side each place's label is drawn on, so that none covers another.
fn side(mark: Mark) -> Side {
    match mark {
        Mark::Home | Mark::Bridge | Mark::Station | Mark::Mill => Side::Below,
        Mark::Cabin => Side::Right,
        Mark::Town => Side::Above,
        Mark::Fork => Side::Above,
        _ => Side::Left,
    }
}

/// A label beside a mark at `at`, edged in ink so it reads over the map.
fn label(d: &mut DrawList, at: Vec2, text: &str, side: Side, color: Color) {
    let w = 8.0 * text.len() as f32;
    let top_left = match side {
        Side::Left => vec2(at.x - w - 3.0, at.y - 4.0),
        Side::Right => vec2(at.x + 4.0, at.y - 4.0),
        Side::Above => vec2(at.x - (w / 2.0).floor(), at.y - 12.0),
        Side::Below => vec2(at.x - (w / 2.0).floor(), at.y + 4.0),
    };
    for (x, y) in [(-1.0, -1.0), (0.0, -1.0), (1.0, -1.0), (-1.0, 0.0), (1.0, 0.0), (-1.0, 1.0), (0.0, 1.0), (1.0, 1.0)] {
        d.text(top_left + vec2(x, y), text, BAND_COLOR).tag(HUD_TAG, OVERVIEW_ID);
    }
    d.text(top_left, text, color).tag(HUD_TAG, OVERVIEW_ID);
}

/// A square mark of `size` with its middle at `at`, ringed in ink.
fn dot(d: &mut DrawList, at: Vec2, size: f32, color: Color, mark: Mark) {
    let half = (size / 2.0).floor();
    let inner = Rect::new(at.x - half, at.y - half, size, size);
    let ring = Rect::new(inner.x - 1.0, inner.y - 1.0, size + 2.0, size + 2.0);
    d.rect(ring, BAND_COLOR).tag(HUD_TAG, mark.id());
    d.rect(inner, color).tag(HUD_TAG, mark.id());
}

/// The building over a place's mark, if one stands there: its frame of
/// `map_house`.
fn house(world: &World, mark: Mark) -> Option<u32> {
    match mark {
        Mark::Home => Some(0),
        Mark::Mill => crate::mill::owned(world).then_some(1),
        Mark::Station => world.station.is_some().then_some(2),
        Mark::Cabin => Some(3),
        _ => None,
    }
}

/// A place's mark, or its building over it.
fn place_mark(world: &World, at: Vec2, color: Color, mark: Mark, d: &mut DrawList) {
    dot(d, at, 2.0, color, mark);
    if let Some(look) = house(world, mark) {
        d.sprite("map_house", at + vec2(0.0, 3.0)).frame(look).tag(HUD_TAG, mark.id());
    }
}

/// The map screen, in screen space, over the frame and under the hint bar.
pub fn draw(world: &World, d: &mut DrawList) {
    let Some(open) = world.overview else { return };
    crate::hud::panel(PANEL, OVERVIEW_ID, d);
    // The pages along the top, the one shown in cream (D101).
    let mut x = 12.0;
    for page in Page::ALL {
        let color = if page == open.page { TEXT_COLOR } else { DIM_COLOR };
        d.text(vec2(x, 8.0), page.name(), color).tag(HUD_TAG, OVERVIEW_ID);
        x += 8.0 * (page.name().len() + 1) as f32;
    }
    // A page of the book: its entries, and how many are found.
    let entries = open.page.entries();
    if !entries.is_empty() {
        let found = format!("{}/{}", crate::book::count(world, &entries), entries.len());
        let right = PANEL.right() - 8.0 - 8.0 * found.len() as f32;
        d.text(vec2(right, 8.0), &found, DIM_COLOR).tag(HUD_TAG, OVERVIEW_ID);
        crate::book::draw_page(world, &entries, open.row as usize, d);
        return;
    }
    if open.page == Page::Town {
        let asks = crate::town_page::asks(world);
        let right = PANEL.right() - 8.0 - 8.0 * asks.len() as f32;
        d.text(vec2(right, 8.0), &asks, DIM_COLOR).tag(HUD_TAG, OVERVIEW_ID);
        crate::town_page::draw(world, d);
        return;
    }
    // The season and the day of it (D96).
    let day = crate::seasons::of_label(world);
    let right = PANEL.right() - 8.0 - 8.0 * day.len() as f32;
    d.text(vec2(right, 8.0), &day, DIM_COLOR).tag(HUD_TAG, OVERVIEW_ID);

    // The homestead's map, grass first and the runs of everything else on it.
    let map = &world.map;
    let area = Rect::new(MAP_AT.x, MAP_AT.y, size(map).x, size(map).y);
    d.rect_outline(Rect::new(area.x - 1.0, area.y - 1.0, area.w + 2.0, area.h + 2.0), DIM_COLOR)
        .tag(HUD_TAG, OVERVIEW_ID);
    picture(world, map, &world.trees, MAP_AT, OVERVIEW_ID, d);

    // The town, a box of its own at the far end of the west road.
    let town = &world.town.map;
    let box_at = town_at(world);
    let town_box = Rect::new(box_at.x, box_at.y, size(town).x, size(town).y);
    d.rect_outline(
        Rect::new(town_box.x - 1.0, town_box.y - 1.0, town_box.w + 2.0, town_box.h + 2.0),
        DIM_COLOR,
    )
    .tag(HUD_TAG, Mark::Town.id());
    picture(world, town, &[], box_at, Mark::Town.id(), d);
    if let Some(west) = map.spawns_of("west").next() {
        let end = place_cell(map, MAP_AT, west);
        let mut x = town_box.right() + 1.0;
        while x < MAP_AT.x - 1.0 {
            d.rect(Rect::new(x, end.y, 2.0, 1.0), TOWN_COLOR).tag(HUD_TAG, Mark::Town.id());
            x += 4.0;
        }
    }
    let top = vec2(town_box.x + (town_box.w / 2.0).floor(), town_box.y);
    label(d, top, "Town", side(Mark::Town), TEXT_COLOR);

    // The places, the warehouse and the wider map's.
    for (spawn, mark, text) in PLACES {
        let cells: Vec<Cell> = map.spawns_of(spawn).collect();
        for cell in &cells {
            let at = place_cell(map, MAP_AT, *cell);
            let color = match mark {
                Mark::Bridge if !river::repaired(world) => Color::hex(0xd4594a),
                Mark::Home => Color::hex(0xd4594a),
                _ => PLACE_COLOR,
            };
            place_mark(world, at, color, mark, d);
        }
        if let (Some(text), Some(cell)) = (text, cells.first()) {
            let at = place_cell(map, MAP_AT, *cell);
            label(d, at, text, side(mark), TEXT_COLOR);
        }
    }

    // The mill, at its sign till it is bought and then at the mill (D78).
    if let Some(at) = mill_at(world) {
        let at = place(map, MAP_AT, at);
        place_mark(world, at, PLACE_COLOR, Mark::Mill, d);
        label(d, at, "Mill", side(Mark::Mill), TEXT_COLOR);
    }

    // Each giant oak still standing, a dark green dot till it is felled (D87).
    for tree in giants(world) {
        dot(d, place_cell(map, MAP_AT, tree.trunk), 2.0, GIANT_COLOR, Mark::Giant);
    }
    // And each acorn growing into one, paler, so it is easy to find again.
    for young in acorns(world) {
        dot(d, place_cell(map, MAP_AT, young.cell), 2.0, ACORN_COLOR, Mark::Acorn);
    }

    // The cow and the truck, then the logger over them, blinking.
    if let Some(cow) = &world.cow {
        let (x, y) = cow.at();
        dot(d, place(map, MAP_AT, vec2(x as f32, y as f32)), 2.0, TEXT_COLOR, Mark::Cow);
    }
    if let Some(truck) = &world.truck {
        // In town (D59), in the town's box.
        let at = match crate::errand::middle(world) {
            Some(middle) => place(&world.town.map, town_at(world), middle),
            None => place(map, MAP_AT, truck.middle()),
        };
        dot(d, at, 2.0, Color::hex(0x5289b0), Mark::Truck);
    }
    if let Some(tractor) = &world.tractor {
        dot(d, place(map, MAP_AT, tractor.middle()), 2.0, TRACTOR_COLOR, Mark::Tractor);
    }
    let lit = (open.steps / BLINK).is_multiple_of(2);
    let color = if lit { KEY_COLOR } else { TEXT_COLOR };
    dot(d, you(world), 3.0, color, Mark::You);

    // The asks taken, under the town's box, as many as fit over the key.
    let mut y = town_box.bottom() + ASKS_GAP;
    for (index, (text, color)) in listed(world).into_iter().enumerate() {
        d.text(vec2(ASKS_LEFT, y), &text, color).tag(HUD_TAG, ASKS_ID);
        y += if index == 0 { ASKS_HEAD } else { ASKS_ROW };
    }

    // A key to the marks, under the map, in as many rows as it takes.
    for (x, y, color, text) in key_at(world) {
        d.rect(Rect::new(x, y + 1.0, 5.0, 5.0), BAND_COLOR).tag(HUD_TAG, OVERVIEW_ID);
        d.rect(Rect::new(x + 1.0, y + 2.0, 3.0, 3.0), color).tag(HUD_TAG, OVERVIEW_ID);
        d.text(vec2(x + 8.0, y), text, DIM_COLOR).tag(HUD_TAG, OVERVIEW_ID);
    }
}

/// The giant oaks standing on the homestead's map (D87).
pub fn giants(world: &World) -> impl Iterator<Item = &crate::trees::Tree> {
    world.trees.iter().filter(|tree| tree.giant)
}

/// The acorns growing on the homestead's map (D87).
pub fn acorns(world: &World) -> impl Iterator<Item = &crate::Sapling> {
    world.planted.iter().filter(|young| young.species == crate::Species::Oak)
}

/// The id the asks under the town's box are tagged with, under the HUD's tag.
pub const ASKS_ID: u32 = 3;
/// The left of the asks' text, the gap over them under the town's box, and
/// the steps down from the heading and from each line after it.
const ASKS_LEFT: f32 = 12.0;
const ASKS_GAP: f32 = 8.0;
const ASKS_HEAD: f32 = 11.0;
const ASKS_ROW: f32 = 9.0;
/// The glyphs across the room west of the map that the asks have.
pub const ASKS_COLUMNS: usize = 16;

/// A name and a status at the two ends of a line of the list.
fn ends(name: &str, status: &str) -> String {
    let pad = ASKS_COLUMNS.saturating_sub(name.len() + status.len()).max(1);
    format!("{name}{}{status}", " ".repeat(pad))
}

/// The entries of the list under the town's box, each its lines. The town's
/// project taken first (D99): its name with how many parts are brought, and
/// under it, a glyph in, each part it still wants, the church's bell among
/// them, in red while the money is short of it. Then each ask taken: who
/// asked, with how much is handed over or "ready" in the arms, and under it
/// what they want.
pub fn entries(world: &World) -> Vec<Vec<(String, Color)>> {
    let mut entries = Vec::new();
    if let Some(project) = world.projects.taken {
        let total = crate::projects::total(project);
        let brought = total - crate::projects::left(world).min(total);
        let mut lines = vec![(ends(project.name(), &format!("{brought}/{total}")), DIM_COLOR)];
        for part in crate::projects::parts_left(world) {
            let short = part.starts_with('$') && crate::projects::fee_short(world).is_some();
            let color = if short { crate::menu::SHORT_COLOR } else { TEXT_COLOR };
            lines.push((format!(" {part}"), color));
        }
        entries.push(lines);
    }
    for &quest in &world.quests.taken {
        let (status, color) = if crate::quests::ready(world, quest) {
            ("ready".to_string(), KEY_COLOR)
        } else {
            (format!("{}/{}", crate::quests::given(world, quest), quest.wants().1), DIM_COLOR)
        };
        entries.push(vec![
            (ends(quest.giver().name(), &status), color),
            (format!(" {}", crate::quests::wanted(quest)), TEXT_COLOR),
        ]);
    }
    entries
}

/// The whole list as lines: "Asks", then every entry's. Empty with nothing
/// taken.
pub fn asks(world: &World) -> Vec<(String, Color)> {
    let entries = entries(world);
    if entries.is_empty() {
        return Vec::new();
    }
    let mut lines = vec![("Asks".to_string(), TEXT_COLOR)];
    lines.extend(entries.into_iter().flatten());
    lines
}

/// How many lines under the heading fit between the town's box and the key.
pub fn room(world: &World) -> usize {
    let town = &world.town.map;
    let top = town_at(world).y + size(town).y + ASKS_GAP + ASKS_HEAD;
    let key = key_at(world).first().map_or(KEY_Y, |entry| entry.1);
    let mut rows = 0;
    while top + ASKS_ROW * rows as f32 + 8.0 < key {
        rows += 1;
    }
    rows
}

/// How many of `entries` fit whole in `room` lines from `first`, one at least.
fn fitting(entries: &[Vec<(String, Color)>], first: usize, room: usize) -> usize {
    let mut lines = 0;
    let mut count = 0;
    for entry in entries.iter().skip(first) {
        lines += entry.len();
        if lines > room && count > 0 {
            break;
        }
        count += 1;
    }
    count
}

/// The furthest the list scrolls: the first entry from which the rest fits.
pub fn last_scroll(world: &World) -> u32 {
    let (entries, room) = (entries(world), room(world));
    let last = (0..entries.len()).find(|&first| first + fitting(&entries, first, room) >= entries.len());
    last.unwrap_or(0) as u32
}

/// Whether the list has entries out of view above and below.
pub fn more(world: &World) -> (bool, bool) {
    let scroll = world.overview.map_or(0, |open| open.scroll).min(last_scroll(world));
    (scroll > 0, scroll < last_scroll(world))
}

/// The list as it is drawn: the heading, with `^` and `v` at its end where
/// there is more above and below, then the entries in view from the one
/// scrolled to, each whole.
pub fn listed(world: &World) -> Vec<(String, Color)> {
    let entries = entries(world);
    if entries.is_empty() {
        return Vec::new();
    }
    let first = world.overview.map_or(0, |open| open.scroll).min(last_scroll(world)) as usize;
    let count = fitting(&entries, first, room(world));
    let heading = match more(world) {
        (false, false) => "Asks".to_string(),
        (above, below) => ends("Asks", &format!("{}{}", if above { "^" } else { " " }, if below { "v" } else { " " })),
    };
    let mut lines = vec![(heading, TEXT_COLOR)];
    lines.extend(entries.into_iter().skip(first).take(count).flatten());
    lines
}

/// The key's entries, each at its place on the screen: (x, y, color, words),
/// in rows from left to right that end at the panel's right edge, the last row
/// along the panel's foot.
pub fn key_at(world: &World) -> Vec<(f32, f32, Color, &'static str)> {
    let mut entries: Vec<(Color, &'static str)> = vec![(KEY_COLOR, "You")];
    if world.cow.is_some() {
        entries.push((TEXT_COLOR, "Cow"));
    }
    if world.truck.is_some() {
        entries.push((Color::hex(0x5289b0), "Truck"));
    }
    if world.tractor.is_some() {
        entries.push((TRACTOR_COLOR, "Tractor"));
    }
    entries.push((PLACE_COLOR, "Landing"));
    if giants(world).next().is_some() {
        entries.push((GIANT_COLOR, "Giant oak"));
    }
    if acorns(world).next().is_some() {
        entries.push((ACORN_COLOR, "Young oak"));
    }
    if !river::repaired(world) {
        entries.push((Color::hex(0xd4594a), "Bridge out"));
    }
    let (left, right) = (12.0, PANEL.right() - 4.0);
    let mut rows: Vec<Vec<(f32, Color, &'static str)>> = vec![Vec::new()];
    let mut x = left;
    for (color, text) in entries {
        let w = 8.0 + 8.0 * text.len() as f32;
        if x + w > right && x > left {
            rows.push(Vec::new());
            x = left;
        }
        rows.last_mut().expect("a row").push((x, color, text));
        x += w + 8.0;
    }
    let first = KEY_Y - KEY_ROW * (rows.len() - 1) as f32;
    (rows.into_iter().enumerate())
        .flat_map(|(row, entries)| {
            let y = first + KEY_ROW * row as f32;
            entries.into_iter().map(move |(x, color, text)| (x, y, color, text))
        })
        .collect()
}

/// The top of the key's last row, and the step between its rows.
const KEY_Y: f32 = 150.0;
const KEY_ROW: f32 = 11.0;

/// The screen is open only with no menu and no trip under way, and the row
/// picked is one of its page's.
pub fn check(world: &World) -> Result<(), String> {
    if let Some(open) = world.overview {
        let rows = open.page.entries().len() as u32;
        if open.row > 0 && open.row >= rows {
            return Err(format!("row {} is picked of the {rows} on {:?}", open.row, open.page));
        }
    }
    if world.overview.is_some() && (world.menu.is_some() || town::traveling(world)) {
        return Err("the map screen is open with a menu or on the trip to town".to_string());
    }
    Ok(())
}
