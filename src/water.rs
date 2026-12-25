//! The water's light (D51): glints that come and go on open water, the pond's
//! and the river's, and drift west with the river's current (D77). Nothing of them is
//! kept: each glint is a cell's, its place, its beat and its turn from a hash of
//! the cell and the time from the clock, so a frame draws the same every time it
//! is drawn, and a save holds nothing new.
//!
//! A cell of water holds a glint one time in `ONE_IN`. Once a turn of its own,
//! a few seconds, the glint comes up as two pixels of light, widens to a crest
//! of six with a bright middle and a dark trough under it, and narrows away, in under a second. On the
//! river, which is water that runs on along its row past `RIVER_RUN` cells, it
//! drifts west as it shows and comes up a little further along each turn; on a
//! pond it stays where it came up. A glint keeps off the banks: it shows only
//! where the cells under both its ends are open water, water with water on all
//! four sides, so it never lies over the muddy edge the ground draws.
//!
//! The river moves besides (D65). Swells, long low crests, come up on its open
//! water now and then, ride west with the current a few cells, and rise and
//! fall a pixel as the wave that runs down the river passes under them; and
//! where the current meets what stands in it, the ford's stones, the bridge's
//! deck and piles and the trestle, small splashes break against the upstream
//! face, the east one since the river runs west (D77), and fall back. The pond has neither: it lies still but for its glints.
//!
//! The glints, swells and splashes are flat rects of the palette, drawn right
//! after the tiles and under every shadow, so a tree's shadow over the water
//! darkens them too and the night's light dims them with the rest.

use engine::prelude::*;

use crate::{World, rail, river, trees};

/// The kind of the map's water, which glints show on.
pub const WATER_KIND: &str = "water";

/// The tag of each glint's rects, with the index of its cell in the map's rows.
pub const GLINT_TAG: &str = "glint";

/// One cell of water in this many holds a glint.
pub const ONE_IN: u32 = 3;

/// The shortest of the glints' turns, in steps, and how many steps longer one
/// may be: each comes up once every 2.5 to 5.5 s.
pub const TURN: u64 = 150;
pub const TURN_SPREAD: u64 = 180;

/// The steps each of a glint's widths lasts, and its widths as it comes and
/// goes: it shows for `BEAT` × 6 steps, 0.8 s, of its turn.
pub const BEAT: u64 = 8;
pub const WIDTHS: [u32; 6] = [2, 4, 6, 6, 4, 2];

/// The steps a glint on the river takes to drift a pixel west, and the pixels
/// further along its cell it comes up each turn.
pub const DRIFT: u64 = 4;
pub const ALONG: u64 = 3;

/// Water that runs on along its row for this many cells, the river's crossings
/// counted with it, is the river's; the pond is 12 across at its widest.
pub const RIVER_RUN: u32 = 20;

/// The tag of each swell's rects and of each splash's, with its cell's index.
pub const SWELL_TAG: &str = "swell";
pub const SPLASH_TAG: &str = "splash";

/// One cell of the river's open water in this many sets a swell off.
pub const SWELL_ONE_IN: u32 = 5;

/// The shortest of a swell's turns, in steps, and how many steps longer one may
/// be: each comes up once every 3 to 7 s.
pub const SWELL_TURN: u64 = 180;
pub const SWELL_SPREAD: u64 = 240;

/// The steps each of a swell's lengths lasts, and its lengths as it builds and
/// settles: it shows for `SWELL_BEAT` × 8 steps, 2 s of its turn, drifting west
/// a pixel every `DRIFT` steps as the glints do, 30 pixels.
pub const SWELL_BEAT: u64 = 15;
pub const SWELL_LENGTHS: [u32; 8] = [4, 8, 10, 12, 12, 10, 8, 4];

/// The wave that lifts the swells: a swell is up a pixel for half of each
/// `LIFT_PERIOD` steps and down for the other half, a turn later the further
/// west it is, `LIFT_WAVE` pixels a whole wave, so the lift runs down the river.
pub const LIFT_PERIOD: u64 = 72;
pub const LIFT_WAVE: u64 = 48;

/// The kinds standing in the river that its current breaks against.
pub const CROSSINGS: [&str; 4] = [river::FORD_KIND, river::BRIDGE_KIND, river::GAP_KIND, rail::TRESTLE_KIND];

/// The shortest of a splash's turns, in steps, and how many steps longer one
/// may be: each breaks once every 0.75 to 2 s.
pub const SPLASH_TURN: u64 = 45;
pub const SPLASH_SPREAD: u64 = 75;

/// The steps each frame of a splash lasts, and its frames: the drops of each,
/// from the face of what it breaks on, thrown east and up and falling back,
/// light or bright.
pub const SPLASH_BEAT: u64 = 5;
pub const SPLASH: [&[(i32, i32, bool)]; 6] = [
    &[(0, 0, true), (0, 1, false)],
    &[(0, -1, true), (1, 0, true), (0, 0, false), (1, 1, false)],
    &[(1, -2, true), (2, -1, true), (0, -2, false), (1, 0, false), (3, 0, false)],
    &[(2, -3, false), (3, -2, true), (1, -1, false), (4, -1, false)],
    &[(3, -2, false), (4, 0, false), (2, 0, false)],
    &[(4, 1, false)],
];

/// The glint's crest, its bright middle as it first reaches its widest, and the
/// trough under the crest, a pixel down and in at each end: light over dark, so
/// it reads on the river's light water and its deep alike.
const LIGHT: Color = Color::hex(0x5289b0);
const BRIGHT: Color = Color::hex(0xf2efe0);
const TROUGH: Color = Color::hex(0x1e3658);

/// One glint as it shows now: where its streak starts, its width, whether its
/// middle is bright, and whether it is on the river.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Glint {
    /// The index of its cell in the map's rows: `row` × width + `col`.
    pub id: u32,
    /// The world pixel at the left of its streak.
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub bright: bool,
    pub river: bool,
}

/// One swell as it shows now: where its crest starts, its length, and whether
/// the wave has it lifted a pixel.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Swell {
    /// The index of the cell it came up in, in the map's rows.
    pub id: u32,
    /// The world pixel at the left of its crest, lifted or not.
    pub x: i32,
    pub y: i32,
    pub length: u32,
    pub lifted: bool,
}

/// One splash as it breaks now: its drops, each a world pixel and whether it is
/// bright.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Splash {
    /// The index of the cell of water it breaks in, in the map's rows.
    pub id: u32,
    pub drops: Vec<(i32, i32, bool)>,
}

/// Steps since the first morning, from the clock: it runs in town too, and sleep
/// jumps it on behind the fade. While the ending plays, its own steps, the
/// clock standing still (D115).
pub fn time(world: &World) -> u64 {
    let day = u64::from(world.tuning.clock.length());
    u64::from(world.clock.day.saturating_sub(1)) * day + u64::from(world.clock.tick) + crate::ending::played(world)
}

/// Whether `cell` is of the kind of the water.
fn is_water(map: &Map, col: i64, row: i64) -> bool {
    col >= 0
        && row >= 0
        && map.kind(Cell::new(col as u32, row as u32)) == Some(WATER_KIND)
}

/// Whether the cell is open water: water with water on all four sides.
pub fn open(map: &Map, cell: Cell) -> bool {
    let (col, row) = (i64::from(cell.col), i64::from(cell.row));
    [(0, 0), (-1, 0), (1, 0), (0, -1), (0, 1)]
        .iter()
        .all(|&(dx, dy)| is_water(map, col + dx, row + dy))
}

/// Whether the water in `cell` is the river's: it runs on along its row, with
/// the river's crossings, for `RIVER_RUN` cells or more.
pub fn on_river(map: &Map, cell: Cell) -> bool {
    let wet = |col: i64| {
        col >= 0
            && matches!(
                map.kind(Cell::new(col as u32, cell.row)),
                Some(WATER_KIND | river::FORD_KIND | river::BRIDGE_KIND | river::GAP_KIND | rail::TRESTLE_KIND)
            )
    };
    let start = i64::from(cell.col);
    let mut run = 1;
    for way in [-1, 1] {
        let mut col = start + way;
        while run < RIVER_RUN && wet(col) {
            run += 1;
            col += way;
        }
    }
    run >= RIVER_RUN
}

/// The glints showing in `view` of `map` at `time`.
pub fn glints(map: &Map, view: Rect, time: u64) -> Vec<Glint> {
    let mut found = Vec::new();
    for (cell, kind) in map.cells_in(view) {
        if kind != WATER_KIND {
            continue;
        }
        let h = trees::hash(cell.col ^ 0x2c5d, cell.row.wrapping_add(0x9e3));
        if !h.is_multiple_of(ONE_IN) {
            continue;
        }
        let turn = TURN + u64::from(h >> 4) % TURN_SPREAD;
        let at = (time + u64::from(h >> 12)) % turn;
        let Some(&width) = WIDTHS.get((at / BEAT) as usize) else {
            continue;
        };
        let river = on_river(map, cell);
        let rect = map.cell_rect(cell);
        let mut middle = u64::from(h >> 20) % 8;
        if river {
            let round = (time + u64::from(h >> 12)) / turn;
            middle = (middle + round * ALONG) % 8 + at / DRIFT;
        }
        // On the river it comes up at the east of its cell and drifts west.
        let middle = if river { rect.x as i32 + 7 - middle as i32 } else { rect.x as i32 + middle as i32 };
        let y = rect.y as i32 + 2 + ((h >> 24) % 4) as i32;
        let left = middle - (width / 2) as i32;
        let ends = [left, left + width as i32 - 1];
        let all_open = ends.iter().all(|&x| {
            map.cell_at(vec2(x as f32 + 0.5, y as f32 + 0.5)).is_some_and(|under| open(map, under))
        });
        if all_open {
            found.push(Glint {
                id: cell.row * map.width() + cell.col,
                x: left,
                y,
                width,
                bright: width == WIDTHS[2] && at / BEAT == 2,
                river,
            });
        }
    }
    found
}

/// Whether the pixel at `x`, `y` lies over open water.
fn open_at(map: &Map, x: i32, y: i32) -> bool {
    map.cell_at(vec2(x as f32 + 0.5, y as f32 + 0.5)).is_some_and(|under| open(map, under))
}

/// Whether the wave has the pixel column `x` lifted at `time`: up for half of
/// each period, the turn later the further west, downstream (D77).
pub fn lifted(x: i32, time: u64) -> bool {
    let along = u64::from(x.max(0).unsigned_abs()) % LIFT_WAVE;
    let west = (LIFT_WAVE - along) % LIFT_WAVE * LIFT_PERIOD / LIFT_WAVE;
    (time + LIFT_PERIOD - west) % LIFT_PERIOD < LIFT_PERIOD / 2
}

/// The swells showing in `view` of `map` at `time`: on the river's open water
/// only, its crest and the trough under it, wherever they are, over open water.
pub fn swells(map: &Map, view: Rect, time: u64) -> Vec<Swell> {
    let mut found = Vec::new();
    // A swell rides west out of its cell: look a little east of the view too.
    let reach = (SWELL_BEAT * SWELL_LENGTHS.len() as u64 / DRIFT) as f32 + 8.0;
    let wider = Rect::new(view.x, view.y, view.w + reach, view.h);
    for (cell, kind) in map.cells_in(wider) {
        if kind != WATER_KIND {
            continue;
        }
        let h = trees::hash(cell.col.wrapping_add(0x71b3), cell.row ^ 0x4e5);
        if !h.is_multiple_of(SWELL_ONE_IN) || !open(map, cell) {
            continue;
        }
        let turn = SWELL_TURN + u64::from(h >> 4) % SWELL_SPREAD;
        let at = (time + u64::from(h >> 12)) % turn;
        let Some(&length) = SWELL_LENGTHS.get((at / SWELL_BEAT) as usize) else {
            continue;
        };
        if !on_river(map, cell) {
            continue;
        }
        let rect = map.cell_rect(cell);
        let middle = rect.x as i32 + 7 - (h >> 20) as i32 % 8 - (at / DRIFT) as i32;
        let x = middle - (length / 2) as i32;
        let lifted = lifted(middle, time);
        let y = rect.y as i32 + 2 + ((h >> 24) % 4) as i32 - i32::from(lifted);
        let ends = [(x, y), (x + length as i32 - 1, y), (x, y + 1), (x + length as i32 - 1, y + 1)];
        if ends.iter().all(|&(x, y)| open_at(map, x, y)) {
            found.push(Swell { id: cell.row * map.width() + cell.col, x, y, length, lifted });
        }
    }
    found
}

/// The splashes breaking in `view` of `map` at `time`: in each cell of the
/// river's water with something standing in the river west of it, the
/// current coming from the east (D77), and water or
/// the same crossing above and below, so never at a bank.
pub fn splashes(map: &Map, view: Rect, time: u64) -> Vec<Splash> {
    let crossing = |col: u32, row: u32| map.kind(Cell::new(col, row)).filter(|kind| CROSSINGS.contains(kind));
    let wet = |col: u32, row: u32| {
        map.kind(Cell::new(col, row)).is_some_and(|kind| kind == WATER_KIND || CROSSINGS.contains(&kind))
    };
    let mut found = Vec::new();
    for (cell, kind) in map.cells_in(view) {
        if kind != WATER_KIND || cell.row == 0 || cell.col == 0 || crossing(cell.col - 1, cell.row).is_none() {
            continue;
        }
        if !wet(cell.col, cell.row - 1) || !wet(cell.col, cell.row + 1) || !on_river(map, cell) {
            continue;
        }
        let h = trees::hash(cell.col ^ 0x5a17, cell.row.wrapping_add(0x3c1));
        let turn = SPLASH_TURN + u64::from(h >> 4) % SPLASH_SPREAD;
        let at = (time + u64::from(h >> 12)) % turn;
        let Some(drops) = SPLASH.get((at / SPLASH_BEAT) as usize) else {
            continue;
        };
        let rect = map.cell_rect(cell);
        let (x, y) = (rect.x as i32, rect.y as i32 + 3 + ((h >> 20) % 4) as i32);
        found.push(Splash {
            id: cell.row * map.width() + cell.col,
            drops: drops.iter().map(|&(dx, dy, bright)| (x + dx, y + dy, bright)).collect(),
        });
    }
    found
}

/// The glints, swells and splashes in view on `map`, flat on the water under
/// every shadow.
pub fn draw(world: &World, map: &Map, view: Rect, d: &mut DrawList) {
    let time = time(world);
    for swell in swells(map, view, time) {
        let (x, y, length) = (swell.x as f32, swell.y as f32, swell.length as f32);
        d.rect(Rect::new(x, y, length, 1.0), LIGHT).tag(SWELL_TAG, swell.id);
        d.rect(Rect::new(x + 1.0, y + 1.0, length - 2.0, 1.0), TROUGH).tag(SWELL_TAG, swell.id);
    }
    for splash in splashes(map, view, time) {
        for (x, y, bright) in splash.drops {
            let color = if bright { BRIGHT } else { LIGHT };
            d.rect(Rect::new(x as f32, y as f32, 1.0, 1.0), color).tag(SPLASH_TAG, splash.id);
        }
    }
    for glint in glints(map, view, time) {
        let (x, y) = (glint.x as f32, glint.y as f32);
        let width = glint.width as f32;
        d.rect(Rect::new(x, y, width, 1.0), LIGHT).tag(GLINT_TAG, glint.id);
        if width > 2.0 {
            d.rect(Rect::new(x + 1.0, y + 1.0, width - 2.0, 1.0), TROUGH).tag(GLINT_TAG, glint.id);
        }
        if glint.bright {
            d.rect(Rect::new(x + width / 2.0 - 1.0, y, 2.0, 1.0), BRIGHT).tag(GLINT_TAG, glint.id);
        }
    }
}
