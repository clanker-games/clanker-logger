//! The seasons (D96): the year turns through winter, spring, summer and fall,
//! `[seasons] days` each, the first day of a new game the first of winter. The
//! season is worked out from the day's count alone, so a save keeps nothing
//! new.
//!
//! What a season changes:
//! - **Winter.** The ground is frozen: nothing is planted (`planting::Refusal::
//!   Frozen`, "ground too hard") and nothing grows, the saplings, acorns and
//!   young maples resting until spring, and mown grass staying mown. The cow's
//!   sled slides on the snow, so leading it loaded is the walk's pace. Snow on
//!   the ground, snow on the pines' tiers, the maples bare, and snow falling on
//!   some days.
//! - **Spring.** Fresh grass and maples; everything grows again.
//! - **Summer.** The art as it was drawn; mown grass back in
//!   `summer_lawn_days` mornings.
//! - **Fall.** Rain on its days, puddles on the dirt and the grass, the dirt
//!   darker with wet, and the logger slowed on foot on grass, dirt and the
//!   ford to `fall_speed`, 2 steps in 3, where the roads, the paving and the
//!   decks stay quick; the maples red and gold.
//!
//! The logger dresses for each: `outfit` grades their sprite's palette keys.
//! The ground is graded as one layer (`ground`); the trees are their own
//! sprites for each season (`tree_sprite`), written by
//! `scripts/make_seasons.py`, since the maples' crowns share the grass's keys.
//! Rain, snow and puddles, like the wind's streaks (D71), are each a hash of
//! where they are and of the clock, so nothing is kept.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::trees::{self, Species};
use crate::{World, camera, water};

/// The tags of the weather's drops and flakes and of the puddles.
pub const RAIN_TAG: &str = "rain";
pub const SNOW_TAG: &str = "snow";
pub const PUDDLE_TAG: &str = "puddle";

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SeasonsTuning {
    /// Days in each season.
    pub days: u32,
    /// Which day of winter a new game's first day is (D103): the last, so the
    /// first sleep wakes in spring.
    pub start_day: u32,
    /// The logger's walk in fall on wet ground, as `[player]`'s: 40 is 2
    /// pixels in 3 steps, the nearest even beat to 70% of the walk.
    pub fall_speed: f32,
    pub fall_diagonal_speed: f32,
    pub fall_loaded_speed: f32,
    pub fall_loaded_diagonal_speed: f32,
    /// Mornings mown grass takes to grow back in summer; `[lawn] days` the
    /// rest of the year but winter, when it stays mown.
    pub summer_lawn_days: u32,
    /// One fall day in this many rains, the first always; 0 none.
    pub rain_one_in: u32,
    /// One winter day in this many snows, the first always; 0 none.
    pub snow_one_in: u32,
    /// The light over everything on a day of rain, a cloudy grey.
    pub rain_ambient: Color,
    /// One cell of dirt in this many holds a puddle in fall, and of grass
    /// four times as few.
    pub puddle_one_in: u32,
    /// One block of the air in this many holds a raindrop at a time, and
    /// a snowflake.
    pub drop_one_in: u32,
    /// One cell of grass in this many shows a tuft through winter's snow
    /// (D103), dead grass, a sprig of berries or heather; 0 none.
    pub tuft_one_in: u32,
}

/// A season.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Season {
    Winter,
    Spring,
    Summer,
    Fall,
}

impl Season {
    /// The year, from the first day of a new game.
    pub const ALL: [Season; 4] = [Season::Winter, Season::Spring, Season::Summer, Season::Fall];

    pub fn name(self) -> &'static str {
        match self {
            Season::Winter => "Winter",
            Season::Spring => "Spring",
            Season::Summer => "Summer",
            Season::Fall => "Fall",
        }
    }

    /// The notice on its first morning (`tips::Note::Season`).
    pub fn notice(self) -> &'static str {
        match self {
            Season::Winter => "Winter: the ground is too hard to plant",
            Season::Spring => "Spring: saplings grow again",
            Season::Summer => "Summer: grass grows back fast",
            Season::Fall => "Fall: rain, and slow going off the road",
        }
    }
}

/// The weather of a day.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Weather {
    Clear,
    Rain,
    Snow,
}

/// The days in a year.
pub fn year(tuning: &SeasonsTuning) -> u32 {
    4 * tuning.days.max(1)
}

/// Day `day`'s place in the year, from 0 on the first day of winter: a new
/// game's day 1 is winter's `start_day` (D103).
pub fn year_day(tuning: &SeasonsTuning, day: u32) -> u32 {
    let days = tuning.days.max(1);
    day.max(1) - 1 + tuning.start_day.clamp(1, days) - 1
}

/// The season of day `day`, counted from 1.
pub fn of_day(tuning: &SeasonsTuning, day: u32) -> Season {
    Season::ALL[(year_day(tuning, day) / tuning.days.max(1) % 4) as usize]
}

/// The first day of `season`, from day 1: the next to come, so winter's is in
/// the second year when the game starts late in it.
pub fn first_day_of(tuning: &SeasonsTuning, season: Season) -> u32 {
    let days = tuning.days.max(1);
    let year = year(tuning);
    let index = Season::ALL.iter().position(|&each| each == season).unwrap_or(0) as u32;
    let offset = year_day(tuning, 1);
    (index * days + year - offset) % year + 1
}

/// The season today.
pub fn now(world: &World) -> Season {
    of_day(&world.tuning.seasons, world.clock.day)
}

/// Which day of its season `day` is, from 1.
pub fn day_in(tuning: &SeasonsTuning, day: u32) -> u32 {
    year_day(tuning, day) % tuning.days.max(1) + 1
}

/// The season that begins on day `day`, if one does: none on day 1, which the
/// game starts on.
pub fn begins(tuning: &SeasonsTuning, day: u32) -> Option<Season> {
    (day > 1 && day_in(tuning, day) == 1).then(|| of_day(tuning, day))
}

/// "Winter 3", the menu's title for the third day of winter.
pub fn label(world: &World) -> String {
    format!("{} {}", now(world).name(), day_in(&world.tuning.seasons, world.clock.day))
}

/// The map screen's: "Winter, 5 days left", "Winter, last day".
pub fn left_label(world: &World) -> String {
    let tuning = &world.tuning.seasons;
    let left = tuning.days.max(1) - day_in(tuning, world.clock.day);
    match left {
        0 => format!("{}, last day", now(world).name()),
        1 => format!("{}, 1 day left", now(world).name()),
        n => format!("{}, {n} days left", now(world).name()),
    }
}

/// Whether the ground is frozen: winter, when nothing is planted.
pub fn frozen(world: &World) -> bool {
    now(world) == Season::Winter
}

/// Whether what is planted grows this morning: all year but winter.
pub fn grows(world: &World) -> bool {
    now(world) != Season::Winter
}

/// The mornings mown grass takes to grow back now, none in winter.
pub fn lawn_days(world: &World) -> Option<u32> {
    match now(world) {
        Season::Winter => None,
        Season::Summer => Some(world.tuning.seasons.summer_lawn_days),
        _ => Some(world.tuning.lawn.days),
    }
}

/// Whether the cow's sled slides: in winter, led loaded at the walk's pace.
pub fn sled_slides(world: &World) -> bool {
    now(world) == Season::Winter
}

/// A well-mixed hash of two numbers.
fn hash(a: i64, b: i64) -> u32 {
    trees::hash(a as u32 ^ 0x2c1b_3c6d, (b as u32).wrapping_add((a >> 32) as u32 ^ 0x297a))
}

/// The weather of day `day`.
pub fn weather_on(tuning: &SeasonsTuning, day: u32) -> Weather {
    let first = day_in(tuning, day) == 1;
    let one_in = |n: u32, salt: i64| match n {
        0 => false,
        _ if first => true,
        n => hash(i64::from(day), salt).is_multiple_of(n),
    };
    match of_day(tuning, day) {
        Season::Fall if one_in(tuning.rain_one_in, 0x5a1) => Weather::Rain,
        Season::Winter if one_in(tuning.snow_one_in, 0x5b2) => Weather::Snow,
        _ => Weather::Clear,
    }
}

/// The weather today.
pub fn weather(world: &World) -> Weather {
    weather_on(&world.tuning.seasons, world.clock.day)
}

/// The light everywhere by day: white, or grey under rain.
pub fn day_ambient(world: &World) -> Color {
    match weather(world) {
        Weather::Rain => world.tuning.seasons.rain_ambient,
        _ => Color::WHITE,
    }
}

/// The kinds of ground that are wet in fall and slow the walk.
pub const WET: [&str; 4] = ["grass", "dirt", "ford", "bed"];

/// Whether the logger walks slowed now: in fall, their feet on wet ground.
pub fn slowed(world: &World, map: &Map) -> bool {
    if now(world) != Season::Fall {
        return false;
    }
    let feet = world.player.body.rect().center();
    map.cell_at(feet).and_then(|cell| map.kind(cell)).is_some_and(|kind| WET.contains(&kind))
}

/// The logger's walking tuning now: fall's on wet ground, or `[player]`'s.
pub fn walk(world: &World, map: &Map) -> crate::player::PlayerTuning {
    let mut tuning = world.tuning.player.clone();
    if slowed(world, map) {
        let fall = &world.tuning.seasons;
        tuning.speed = fall.fall_speed;
        tuning.diagonal_speed = fall.fall_diagonal_speed;
        tuning.loaded_speed = fall.fall_loaded_speed;
        tuning.loaded_diagonal_speed = fall.fall_loaded_diagonal_speed;
    }
    tuning
}

/// The grade of the ground in `season`, palette key to key: winter's snow on
/// the grass and the light of the dirt, spring's fresh grass, fall's dark wet
/// dirt and tired grass.
pub fn ground_grade(season: Season) -> &'static [(char, char)] {
    match season {
        Season::Winter => &[('a', 'q'), ('b', 'S'), ('c', 'S'), ('d', 'w'), ('G', 'w'), ('m', 'S'), ('n', 'm'), ('E', 'w'), ('F', 'S'), ('o', 'p'), ('p', 'q'), ('q', 'S')],
        Season::Spring => &[('b', 'c'), ('c', 'd'), ('d', 'G')],
        Season::Summer => &[],
        Season::Fall => &[('l', 'h'), ('m', 'l'), ('n', 'm'), ('d', 'F'), ('G', 'E')],
    }
}

/// The logger's clothes in `season`, palette key to key, from the summer
/// they were drawn in (a yellow cap, red flannel, jeans): winter's red toque,
/// navy coat and grey wool trousers; spring's green flannel and brown cap;
/// fall's yellow rain slicker and hat.
pub fn outfit(season: Season) -> &'static [(char, char)] {
    match season {
        Season::Winter => &[
            ('F', 'u'),
            ('E', 'v'),
            ('u', 'r'),
            ('v', 's'),
            ('x', 't'),
            ('r', 'o'),
            ('s', 'p'),
            ('t', 'q'),
        ],
        Season::Spring => &[('F', 'l'), ('E', 'm'), ('u', 'a'), ('v', 'c'), ('x', 'd')],
        Season::Summer => &[],
        Season::Fall => &[('u', 'F'), ('v', 'F'), ('x', 'E')],
    }
}

/// Draws `draw` in a layer graded by `pairs`, or plainly with none.
pub fn graded(d: &mut DrawList, pairs: &[(char, char)], tag: &'static str, draw: impl FnOnce(&mut DrawList)) {
    if pairs.is_empty() {
        draw(d);
        return;
    }
    d.layer();
    draw(d);
    d.end_layer().grade(pairs).tag(tag, 0);
}

/// The tag of the ground's layer and of the logger's.
pub const GROUND_LAYER_TAG: &str = "season_ground";
pub const OUTFIT_TAG: &str = "outfit";

/// Draws the logger's sprite by `draw` in their clothes for the season.
pub fn dressed(world: &World, d: &mut DrawList, draw: impl FnOnce(&mut DrawList)) {
    graded(d, outfit(now(world)), OUTFIT_TAG, draw);
}

/// The sprite of a grown tree of `species` in `season`: the pine's and the
/// maple's of their own, and the giant oak's (D112).
pub fn tree_sprite(species: Species, season: Season) -> &'static str {
    match (species, season) {
        (Species::Pine, Season::Winter) => "pine_winter",
        (Species::Maple, Season::Winter) => "maple_winter",
        (Species::Maple, Season::Spring) => "maple_spring",
        (Species::Maple, Season::Fall) => "maple_fall",
        (Species::Oak, Season::Winter) => "giant_oak_winter",
        (Species::Oak, Season::Spring) => "giant_oak_spring",
        (Species::Oak, Season::Fall) => "giant_oak_fall",
        _ => species.sprite(),
    }
}

/// What has snow on it in winter (D112): each sprite and the one of it under
/// snow, in `assets/snow.sprites`, written by `scripts/make_snow.py`.
pub const SNOWED: [(&str, &str); 41] = [
    ("warehouse", "warehouse_snow"),
    ("workshop", "workshop_snow"),
    ("barn", "barn_snow"),
    ("station", "station_snow"),
    ("mill", "mill_snow"),
    ("cabin", "cabin_snow"),
    ("cabin_ruin", "cabin_ruin_snow"),
    ("kiln_big", "kiln_big_snow"),
    ("farm", "farm_snow"),
    ("hardware", "hardware_snow"),
    ("garage", "garage_snow"),
    ("goods", "goods_snow"),
    ("home", "home_snow"),
    ("lane_home", "lane_home_snow"),
    ("saw_shed", "saw_shed_snow"),
    ("church", "church_snow"),
    ("stage", "stage_snow"),
    ("bridge_sign", "bridge_sign_snow"),
    ("well", "well_snow"),
    ("board", "board_snow"),
    ("bench", "bench_snow"),
    ("lamp", "lamp_snow"),
    ("birdhouse_post", "birdhouse_post_snow"),
    ("signpost", "signpost_snow"),
    ("signpost_side", "signpost_side_snow"),
    ("mailbox", "mailbox_snow"),
    ("mailbox_side", "mailbox_side_snow"),
    ("picnic", "picnic_snow"),
    ("picnic_side", "picnic_side_snow"),
    ("shrub", "shrub_snow"),
    ("bird_feeder", "bird_feeder_snow"),
    ("stool", "stool_snow"),
    ("chair", "chair_snow"),
    ("roses", "roses_snow"),
    ("bird_bath", "bird_bath_snow"),
    ("fountain", "fountain_snow"),
    ("tulips", "tulips_snow"),
    ("daisies", "daisies_snow"),
    ("bluebells", "bluebells_snow"),
    ("planter", "planter_snow"),
    ("planter_side", "planter_side_snow"),
];

/// The sprite in `season` of a building or a thing drawn as `sprite`: in
/// winter with snow on it, if it has one so (`SNOWED`), and the square's old
/// tree of each season's own (D112); everything else as it is all year.
pub fn dressed_sprite(sprite: &'static str, season: Season) -> &'static str {
    match (sprite, season) {
        ("old_tree", Season::Winter) => "old_tree_winter",
        ("old_tree", Season::Spring) => "old_tree_spring",
        ("old_tree", Season::Fall) => "old_tree_fall",
        (_, Season::Winter) => SNOWED.iter().find(|(plain, _)| *plain == sprite).map_or(sprite, |(_, snowed)| snowed),
        _ => sprite,
    }
}

/// `dressed_sprite` today.
pub fn sprite_now(world: &World, sprite: &'static str) -> &'static str {
    dressed_sprite(sprite, now(world))
}

/// The sprite of a young tree of `species` in `season`.
pub fn young_sprite(species: Species, season: Season) -> &'static str {
    match (species, season) {
        (Species::Pine, Season::Winter) => "pine_young_winter",
        (Species::Maple, Season::Winter) => "maple_young_winter",
        (Species::Maple, Season::Fall) => "maple_young_fall",
        _ => crate::planting::sprite(species),
    }
}

/// The steps since the first morning.
fn time(world: &World) -> i64 {
    water::time(world) as i64
}

/// The blocks of cells that each may hold a puddle, and a puddle's looks: the
/// first `BIG` for the bare ground, the rest small (D112).
const HOLLOW: (i64, i64) = (4, 3);
const BIG: u32 = 3;
const PUDDLES: u32 = 6;
/// The steps a drop's ring takes to run out over a puddle, by its frames.
const RING_STEPS: i64 = 21;
const RINGS: i64 = 3;

/// The puddle of `cell` in fall: its middle, its look and whether it lies the
/// other way, if it holds one. One to a block of cells at most, on dirt or a
/// road, or more rarely grass, with the like on every side, so it never lies
/// over an edge.
pub fn puddle(tuning: &SeasonsTuning, map: &Map, col: i64, row: i64) -> Option<(Vec2, u32, bool)> {
    if tuning.puddle_one_in == 0 || col < 1 || row < 1 {
        return None;
    }
    let (wide, tall) = HOLLOW;
    let h = hash(col.div_euclid(wide), row.div_euclid(tall) ^ 0x3f00);
    let spot = (i64::from((h >> 5) % wide as u32), i64::from((h >> 9) % tall as u32));
    if (col.rem_euclid(wide), row.rem_euclid(tall)) != spot {
        return None;
    }
    // A road and its shoulders are one bare ground.
    let kind = |c: i64, r: i64| match map.kind(Cell::new(c as u32, r as u32)) {
        Some("gravel") => Some("dirt"),
        kind => kind,
    };
    let here = kind(col, row)?;
    let one_in = match here {
        "dirt" => tuning.puddle_one_in,
        "grass" => tuning.puddle_one_in * 8,
        _ => return None,
    };
    if h % one_in >= (wide * tall / 2) as u32 {
        return None;
    }
    if (-1..=1).any(|dr| (-1..=1).any(|dc| kind(col + dc, row + dr) != Some(here))) {
        return None;
    }
    let look = if here == "grass" { BIG + (h >> 13) % (PUDDLES - BIG) } else { (h >> 13) % PUDDLES };
    let middle = map.cell_rect(Cell::new(col as u32, row as u32)).center();
    Some((middle, look, (h >> 17).is_multiple_of(2)))
}

/// The puddle on `map` that `at` stands in, by its middle, in fall.
pub fn in_puddle(world: &World, map: &Map, at: Vec2) -> bool {
    if now(world) != Season::Fall {
        return false;
    }
    let Some(cell) = map.cell_at(at) else { return false };
    (-1..=1).any(|dr| {
        (-1..=1).any(|dc| {
            let found = puddle(&world.tuning.seasons, map, i64::from(cell.col) + dc, i64::from(cell.row) + dr);
            found.is_some_and(|(middle, look, _)| {
                let half = if look < BIG { vec2(9.0, 3.5) } else { vec2(4.5, 2.0) };
                (at.x - middle.x).abs() < half.x && (at.y - middle.y).abs() < half.y
            })
        })
    })
}

/// The puddles in `view` in fall, on `map`: flat water over the ground, drawn
/// after the tiles and under the shadows, with drops' rings running out over
/// them while it rains.
pub fn draw_puddles(world: &World, map: &Map, view: Rect, d: &mut DrawList) {
    if now(world) != Season::Fall {
        return;
    }
    let tuning = &world.tuning.seasons;
    let (cw, ch) = map.cell_size();
    let (cw, ch) = (cw as i64, ch as i64);
    let raining = weather(world) == Weather::Rain;
    let t = time(world);
    // The cells in view, counted from the map's own corner, as the tufts'.
    let (ax, ay) = map.at();
    let (x, y) = (view.x as i64 - i64::from(ax), view.y as i64 - i64::from(ay));
    for row in y.div_euclid(ch) - 1..=(y + view.h as i64).div_euclid(ch) + 1 {
        for col in x.div_euclid(cw) - 1..=(x + view.w as i64).div_euclid(cw) + 1 {
            let Some((middle, look, flip)) = puddle(tuning, map, col, row) else { continue };
            let id = (row * 1000 + col) as u32;
            d.sprite("puddle", middle).frame(look).flip_x(flip).tag(PUDDLE_TAG, id);
            if !raining {
                continue;
            }
            let (drops, reach) = if look < BIG { (3, vec2(6.0, 1.0)) } else { (1, vec2(2.0, 0.0)) };
            for drop in 0..drops {
                let turn = 34 + i64::from(hash(col ^ drop, row) % 40);
                let shifted = t + i64::from(hash(row, col + 7 * drop) % 97);
                let age = shifted.rem_euclid(turn);
                if age < RING_STEPS {
                    let pick = hash(shifted.div_euclid(turn), col ^ (row << 9) ^ (drop << 20));
                    let at = middle + vec2(unit(pick) * reach.x, unit(pick >> 11) * reach.y);
                    d.sprite("ripple", vec2(at.x.round(), at.y.round()))
                        .frame((age * RINGS / RING_STEPS) as u32)
                        .tag(PUDDLE_TAG, id);
                }
            }
        }
    }
}

/// `pick`'s low bits as a number from -1 to 1.
fn unit(pick: u32) -> f32 {
    (pick % 1024) as f32 / 511.5 - 1.0
}

/// The tag of a winter tuft (D103), and its sprite and its frames.
pub const TUFT_TAG: &str = "winter_tuft";
pub const TUFT_SPRITE: &str = "winter_tuft";
pub const TUFT_FRAMES: u32 = 4;

/// The patch of tufts through the snow on a cell in winter (D103): one to
/// three, each its root and its frame, if the cell shows any. Only on grass
/// with grass on all four sides, so none stands at an edge, against a trunk
/// or a building.
pub fn tufts(tuning: &SeasonsTuning, map: &Map, col: i64, row: i64) -> Vec<(Vec2, u32)> {
    if tuning.tuft_one_in == 0 || col < 1 || row < 1 {
        return Vec::new();
    }
    let kind = |c: i64, r: i64| map.kind(Cell::new(c as u32, r as u32));
    if kind(col, row) != Some("grass") {
        return Vec::new();
    }
    let h = hash(col ^ 0x7e11, row);
    if !h.is_multiple_of(tuning.tuft_one_in) {
        return Vec::new();
    }
    if [(1, 0), (-1, 0), (0, 1), (0, -1)].iter().any(|(dc, dr)| kind(col + dc, row + dr) != Some("grass")) {
        return Vec::new();
    }
    let rect = map.cell_rect(Cell::new(col as u32, row as u32));
    let middle = vec2(rect.x + 2.0 + ((h >> 8) % 4) as f32, rect.y + 3.0 + ((h >> 12) % 4) as f32);
    let count = 1 + (h >> 20) % 3;
    // The rest of the patch beside the first, each a few pixels off it, the
    // patch of one look but now and then another among it.
    let look = (h >> 16) % TUFT_FRAMES;
    (0..count)
        .map(|index| {
            let each = hash(i64::from(h), i64::from(index));
            let off = match index {
                0 => vec2(0.0, 0.0),
                _ => vec2(
                    if index == 1 { 4.0 } else { -4.0 } + (each % 3) as f32 - 1.0,
                    ((each >> 4) % 5) as f32 - 2.0,
                ),
            };
            let frame = if (each >> 8).is_multiple_of(4) { (look + 1 + (each >> 12) % 3) % TUFT_FRAMES } else { look };
            (middle + off, frame)
        })
        .collect()
}

/// The tufts in `view` in winter, on `map` (D103): drawn after the ground in
/// their own colors, not the snow's grade, and under the shadows, as low as
/// what lies flat.
pub fn draw_tufts(world: &World, map: &Map, view: Rect, d: &mut DrawList) {
    if now(world) != Season::Winter {
        return;
    }
    let tuning = &world.tuning.seasons;
    let (cw, ch) = map.cell_size();
    let (cw, ch) = (cw as i64, ch as i64);
    // The cells in view, counted from the map's own corner: the town's lies
    // far west of the homestead's.
    let (ax, ay) = map.at();
    let (x, y) = (view.x as i64 - i64::from(ax), view.y as i64 - i64::from(ay));
    for row in y.div_euclid(ch)..=(y + view.h as i64 + 8).div_euclid(ch) {
        for col in (x - 8).div_euclid(cw)..=(x + view.w as i64 + 8).div_euclid(cw) {
            for (at, frame) in tufts(tuning, map, col, row) {
                d.sprite(TUFT_SPRITE, at).frame(frame).tag(TUFT_TAG, (row * 1000 + col) as u32);
            }
        }
    }
}

/// The tag of what blows by as a season begins.
pub const TURN_TAG: &str = "season_turn";

/// The steps of a season's first morning it blows by for, and how much of it.
pub const TURN_STEPS: u32 = 480;
const TURN_BITS: u32 = 56;

/// A season's first morning (D112): on its wind, petals blow by for spring, the
/// down of seeds for summer, leaves for fall and a flurry for winter, all from
/// the east across the view, for eight seconds.
pub fn draw_turn(world: &World, d: &mut DrawList) {
    let (day, tick) = (world.clock.day, world.clock.tick);
    if day < 2 || day_in(&world.tuning.seasons, day) != 1 || tick >= TURN_STEPS || crate::clock::brightness(world) < 0.5 {
        return;
    }
    let view = camera::view(world.camera);
    let season = now(world);
    for bit in 0..TURN_BITS {
        let h = hash(i64::from(bit) ^ 0x1f3, i64::from(day));
        let since = tick as f32 - (h % 230) as f32;
        let pace = 1.35 + ((h >> 8) % 100) as f32 / 80.0;
        let across = view.right() + 6.0 - pace * since;
        if since < 0.0 || across < view.x {
            continue;
        }
        let phase = since * 0.06 + ((h >> 15) % 7) as f32;
        let down = ((h >> 18) % 170) as f32 + 0.12 * since + 5.0 * phase.sin();
        let at = vec2(across.round(), (view.y + down).round());
        let mut put = |x: f32, y: f32, w: f32, h: f32, color: u32| {
            d.rect(Rect::new(at.x + x, at.y + y, w, h), Color::hex(color)).tag(TURN_TAG, bit);
        };
        // Turning over as it flies.
        let flat = (since as u32 / 9 + bit).is_multiple_of(2);
        match season {
            Season::Spring => {
                let color = [0xf2efe0, 0xf2c49b, 0xf2c49b, 0xd4594a][(h >> 5) as usize % 4];
                if flat {
                    put(0.0, 0.0, 3.0, 1.0, color);
                    put(1.0, 1.0, 1.0, 1.0, 0xd99a73);
                } else {
                    put(0.0, 0.0, 1.0, 2.0, color);
                }
            }
            Season::Summer => {
                put(-1.0, -1.0, 1.0, 1.0, 0xf2efe0);
                put(1.0, -1.0, 1.0, 1.0, 0xf2efe0);
                put(0.0, if flat { -2.0 } else { -1.0 }, 1.0, 1.0, 0xf2efe0);
                put(0.0, 0.0, 1.0, 2.0, 0xc4cfdc);
                put(0.0, 2.0, 1.0, 1.0, 0x5e4a3c);
            }
            Season::Fall => {
                let (light, dark) = [(0xe8b83f, 0xb07a2a), (0xc4652c, 0x5e1f2e), (0xd4594a, 0xa3343a)][(h >> 5) as usize % 3];
                if flat {
                    put(0.0, 0.0, 3.0, 1.0, light);
                    put(1.0, 1.0, 2.0, 1.0, dark);
                } else {
                    put(0.0, 0.0, 1.0, 3.0, light);
                    put(1.0, 1.0, 1.0, 1.0, dark);
                }
            }
            Season::Winter => {
                put(0.0, 0.0, 2.0, 2.0, 0xf2efe0);
                if flat {
                    put(2.0, 1.0, 2.0, 1.0, 0xc4cfdc);
                }
            }
        }
    }
}

/// The size of the blocks of the air that each may hold a drop or a flake.
pub const BLOCK: (i64, i64) = (24, 24);

/// A drop's fall through its block: steps from its top to the ground, and
/// pixels it falls a step, down and to the west.
pub const DROP_LIFE: i64 = 14;
pub const DROP_FALL: (f32, f32) = (-1.0, 4.0);
/// The steps a drop's splash shows.
const DROP_SPLASH: i64 = 6;
const DROP: Color = Color::hex(0x9a9ba3);
const DROP_HEAD: Color = Color::hex(0xf2efe0);

/// A flake's drift: steps it shows, and pixels a step down and west.
pub const FLAKE_LIFE: i64 = 160;
pub const FLAKE_FALL: (f32, f32) = (-0.25, 0.5);
const FLAKE: Color = Color::hex(0xf2efe0);
const FLAKE_SHADE: Color = Color::hex(0x9a9ba3);

/// The rain or the snow over every figure, in `view`, while it falls.
pub fn draw_weather(world: &World, d: &mut DrawList) {
    let weather = weather(world);
    if weather == Weather::Clear || world.tuning.seasons.drop_one_in == 0 {
        return;
    }
    let view = camera::view(world.camera);
    let one_in = world.tuning.seasons.drop_one_in;
    let t = time(world);
    let (bw, bh) = BLOCK;
    let (life, fall, tag) = match weather {
        Weather::Rain => (DROP_LIFE, DROP_FALL, RAIN_TAG),
        _ => (FLAKE_LIFE, FLAKE_FALL, SNOW_TAG),
    };
    // A drop starts in its block and falls beyond it: the blocks above and
    // east of the view may send one in.
    let reach_x = (fall.0.abs() * life as f32).ceil() as i64;
    let reach_y = (fall.1 * life as f32).ceil() as i64;
    let first_col = (view.x as i64).div_euclid(bw);
    let last_col = (view.right() as i64 + reach_x).div_euclid(bw);
    let first_row = (view.y as i64 - reach_y).div_euclid(bh);
    let last_row = (view.bottom() as i64).div_euclid(bh);
    for row in first_row..=last_row {
        for col in first_col..=last_col {
            let h = hash(col, row ^ 0x1d00);
            let turn = life + 10 + i64::from(h % 30);
            let shifted = t + i64::from((h >> 8) % 991);
            let index = shifted.div_euclid(turn);
            let age = shifted.rem_euclid(turn);
            let pick = hash(index, col ^ (row << 16));
            // A raindrop's splash shows a moment after it lands (D112).
            let splash = if weather == Weather::Rain { DROP_SPLASH } else { 0 };
            if age >= life + splash || !pick.is_multiple_of(one_in) {
                continue;
            }
            let start = vec2((col * bw) as f32 + ((pick >> 4) % bw as u32) as f32, (row * bh) as f32 + ((pick >> 12) % bh as u32) as f32);
            let id = ((row & 0xffff) << 16 | (col & 0xffff)) as u32;
            match weather {
                Weather::Rain if age >= life => {
                    let at = start + vec2(fall.0, fall.1) * (life - 1) as f32;
                    let at = vec2(at.x.round(), at.y.round());
                    if !view.contains(at) {
                        continue;
                    }
                    let out = 1.0 + ((age - life) / 3) as f32;
                    d.rect(Rect::new(at.x - out, at.y - out, 1.0, 1.0), DROP).tag(tag, id);
                    d.rect(Rect::new(at.x + out, at.y - out, 1.0, 1.0), DROP).tag(tag, id);
                }
                Weather::Rain => {
                    let at = start + vec2(fall.0, fall.1) * age as f32;
                    let at = vec2(at.x.round(), at.y.round());
                    if !view.contains(at) {
                        continue;
                    }
                    d.rect(Rect::new(at.x + 1.0, at.y - 4.0, 1.0, 3.0), DROP).tag(tag, id);
                    d.rect(Rect::new(at.x, at.y - 1.0, 1.0, 2.0), DROP_HEAD).tag(tag, id);
                }
                _ => {
                    // A flake sways a pixel either way as it falls.
                    let sway = if (age / 20) % 2 == 0 { 0.0 } else { 1.0 };
                    let at = start + vec2(fall.0, fall.1) * age as f32 + vec2(sway, 0.0);
                    let at = vec2(at.x.round(), at.y.round());
                    if !view.contains(at) {
                        continue;
                    }
                    // One in three is near, two pixels and a crumb (D112).
                    if pick.is_multiple_of(3 * one_in) {
                        d.rect(Rect::new(at.x, at.y, 2.0, 1.0), FLAKE).tag(tag, id);
                        d.rect(Rect::new(at.x, at.y + 1.0, 1.0, 1.0), FLAKE_SHADE).tag(tag, id);
                    } else {
                        d.rect(Rect::new(at.x, at.y, 1.0, 1.0), FLAKE).tag(tag, id);
                    }
                }
            }
        }
    }
}

/// Checks the tuning's days.
pub fn check(world: &World) -> Result<(), String> {
    if world.tuning.seasons.days == 0 {
        return Err("a season of 0 days".to_string());
    }
    Ok(())
}
