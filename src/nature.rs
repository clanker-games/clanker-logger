//! The small life of the place (D112): what grows in the grass and bends in the
//! wind and round the logger's boots, reeds and lily pads at the water, winter's
//! ice along the banks, fall's leaves under the maples and coming down off them,
//! butterflies by day, moths at the lamps by night, fireflies on summer's, and smoke from the hearths.
//! All of it is a look, each a hash of where it is and of the clock like the
//! wind's streaks (D71), so nothing is kept and no rule reads it.

use engine::prelude::*;

use crate::animals::Kind;
use crate::clock::{self, Part};
use crate::seasons::{self, Season, Weather};
use crate::trees::{self, Species, Tree};
use crate::{Facing, World, camera, lawn, river, town, water, wind};

/// The tags of what is drawn here.
pub const SPRIG_TAG: &str = "sprig";
pub const BANK_TAG: &str = "bank";
pub const LITTER_TAG: &str = "litter";
pub const DECK_TAG: &str = "deck";
pub const FROST_TAG: &str = "frost";
pub const SCRAP_TAG: &str = "scrap";
pub const AIR_TAG: &str = "small_life";
pub const HEARTH_TAG: &str = "hearth";
pub const BREATH_TAG: &str = "winter_breath";

/// The frames of `nature.sprites`' `sprig` and `reed`: three a look, still,
/// leaning left and leaning right; four looks of sprig a season; three of reed,
/// green and then dry.
const LEANS: u32 = 3;
const LOOKS: u32 = 4;
const REEDS: u32 = 3;

/// One grass cell in this many grows a sprig.
const SPRIG_ONE_IN: u32 = 7;

/// How near the logger's feet a sprig bends away from them, in pixels.
const BRUSH: (f32, f32) = (7.0, 5.0);

/// The steps a sprig stays bent as a gust goes over it.
const BEND_STEPS: u64 = 34;

fn hash(a: i64, b: i64) -> u32 {
    trees::hash(a as u32 ^ 0x6d2b_79f5, (b as u32).wrapping_mul(0x85eb).wrapping_add((a >> 32) as u32 ^ 0x1b87))
}

/// The cells of `map` in `view` and `margin` pixels round it, with the kind of
/// each.
fn cells(map: &Map, view: Rect, margin: f32) -> Vec<(i64, i64, &str)> {
    let wider = Rect::new(view.x - margin, view.y - margin, view.w + 2.0 * margin, view.h + 2.0 * margin);
    map.cells_in(wider).into_iter().map(|(cell, kind)| (i64::from(cell.col), i64::from(cell.row), kind)).collect()
}

fn kind(map: &Map, col: i64, row: i64) -> Option<&str> {
    (col >= 0 && row >= 0).then(|| map.kind(Cell::new(col as u32, row as u32))).flatten()
}

/// Which way what grows at `at` leans now: 0 not at all, 1 to the left with a
/// gust or a breath of air, 1 or 2 away from boots beside it.
fn lean(world: &World, at: Vec2, h: u32) -> u32 {
    if !crate::truck::riding(world) {
        let off = at - world.player.feet();
        if off.x.abs() < BRUSH.0 && off.y.abs() < BRUSH.1 {
            return if off.x < 0.0 { 1 } else { 2 };
        }
    }
    let time = water::time(world);
    let tuning = &world.tuning.wind;
    let ragged = (h % 97) as f32 / 97.0 * tuning.ragged * 0.4;
    if wind::breezy(world) {
        return match wind::gust_at(tuning, time as i64, at.x, ragged) {
            Some((_, since)) if since < BEND_STEPS => 1,
            // It swings back past upright once.
            Some((_, since)) if (BEND_STEPS + 6..BEND_STEPS + 16).contains(&since) => 2,
            _ => 0,
        };
    }
    // On a calm day a breath of air now and then.
    u32::from((time + u64::from(h % 1200)) % 1200 < 40)
}

/// What grows on a cell of grass in `season`, if anything: its root and its
/// look. Flowers come in drifts, a look to each stretch of ground with others
/// among it.
fn sprig(map: &Map, col: i64, row: i64, season: Season) -> Option<(Vec2, u32, u32)> {
    let first = match season {
        Season::Spring => 0,
        Season::Summer => LOOKS,
        Season::Fall => 2 * LOOKS,
        Season::Winter => return None,
    };
    let h = hash(col ^ 0x31, row);
    if !h.is_multiple_of(SPRIG_ONE_IN) {
        return None;
    }
    if [(1, 0), (-1, 0), (0, 1), (0, -1)].iter().any(|(dc, dr)| kind(map, col + dc, row + dr) != Some("grass")) {
        return None;
    }
    let drift = hash(col.div_euclid(9), row.div_euclid(7) ^ 0x4400);
    let look = if (h >> 6).is_multiple_of(3) { (h >> 8) % LOOKS } else { drift % LOOKS };
    // Mushrooms are a find: most of theirs are dry grass.
    let look = if season == Season::Fall && look == 1 && !(h >> 21).is_multiple_of(4) { 0 } else { look };
    let rect = map.cell_rect(Cell::new(col as u32, row as u32));
    let at = vec2(rect.x + 1.0 + ((h >> 12) % 6) as f32, rect.y + 2.0 + ((h >> 16) % 6) as f32);
    Some((at, first + look, h))
}

/// Whether the water at a cell has land beside it: no more water, ford, bridge
/// or trestle that way.
fn shore(map: &Map, col: i64, row: i64) -> Option<(i64, i64)> {
    [(0, -1), (-1, 0), (1, 0), (0, 1)].into_iter().find(|&(dc, dr)| !wet(map, col + dc, row + dr))
}

/// Whether a cell is water or what stands over it, or off the map.
fn wet(map: &Map, col: i64, row: i64) -> bool {
    matches!(
        kind(map, col, row),
        None | Some(water::WATER_KIND | river::FORD_KIND | river::BRIDGE_KIND | river::GAP_KIND | crate::rail::TRESTLE_KIND | "jetty")
    )
}

/// Whether a cell is water one cell in from the bank's own.
fn near_shore(map: &Map, col: i64, row: i64) -> bool {
    [(0, -1), (-1, 0), (1, 0), (0, 1)]
        .iter()
        .any(|&(dc, dr)| kind(map, col + dc, row + dr) == Some(water::WATER_KIND) && shore(map, col + dc, row + dr).is_some())
}

/// A cell of a deck's planks, with a beam along the deck's sides.
fn planks(map: &Map, (col, row): (i64, i64), of: &str, id: u32, d: &mut DrawList) {
    let ends = |by: i64| kind(map, col + by, row) != Some(of);
    let side = if ends(-1) { 1 } else { 2 * u32::from(ends(1)) };
    let look = hash(col ^ 0x91, row ^ 0x1200) % 3;
    let rect = map.cell_rect(Cell::new(col as u32, row as u32));
    d.sprite("deck", vec2(rect.x, rect.y)).frame(3 * side + look).tag(DECK_TAG, id);
}

/// What frost leaves on a bare cell in winter: ruts, an iced puddle or crumbs
/// of snow on dirt with dirt all round it, and drifts on paving, thickest along
/// its edges.
fn frost(map: &Map, (col, row): (i64, i64), of: &str, id: u32, d: &mut DrawList) {
    // One place to a block of cells, so no two crowd each other.
    let wide = if of == "dirt" { 5 } else { 4 };
    let h = hash(col.div_euclid(wide) ^ 0x57, row.div_euclid(3) ^ 0x3300) ^ (hash(row.div_euclid(3), col.div_euclid(wide)) >> 7);
    if (col.rem_euclid(wide), row.rem_euclid(3)) != (i64::from((h >> 13) % wide as u32), i64::from((h >> 17) % 3)) {
        return;
    }
    let round = |far: i64| [(far, 0), (-far, 0), (0, far), (0, -far)].iter().all(|(dc, dr)| kind(map, col + dc, row + dr) == Some(of));
    let look = if of == "dirt" {
        if (h >> 3).is_multiple_of(3) || !round(1) {
            return;
        }
        // An iced puddle is rarer than a rut.
        [0, 0, 0, 1, 1, 2, 3, 3][(h >> 6) as usize % 8]
    } else {
        if !(h >> 3).is_multiple_of(if round(2) { 3 } else { 1 }) || !round(1) {
            return;
        }
        4 + (h >> 6) % 3
    };
    let rect = map.cell_rect(Cell::new(col as u32, row as u32));
    d.sprite("frost", rect.center()).frame(look).flip_x((h >> 10).is_multiple_of(2)).tag(FROST_TAG, id);
}

/// The tag of the wheels' tracks in the snow on the road, how far each lies from
/// the road's middle, and their colors: the road where it shows, and packed snow.
pub const RUT_TAG: &str = "rut";
const RUT_APART: f32 = 4.0;
const RUTS: [Color; 2] = [Color::hex(0x7d6449), Color::hex(0x9a9ba3)];

/// Two tracks along a road under winter's snow, where wheels have packed it and
/// worn it through in places. Along a road that runs across the map alone.
fn ruts(map: &Map, (col, row): (i64, i64), id: u32, d: &mut DrawList) {
    let gravel = |col: i64, row: i64| kind(map, col, row) == Some("gravel");
    // Once to a column of the road, from its top cell.
    if gravel(col, row - 1) || !gravel(col - 1, row) || !gravel(col + 1, row) {
        return;
    }
    let deep = (1..6).find(|&down| !gravel(col, row + down)).unwrap_or(6);
    let cell = map.cell_rect(Cell::new(col as u32, row as u32));
    let middle = cell.y + deep as f32 * cell.h / 2.0;
    for (track, side) in [-1.0, 1.0].into_iter().enumerate() {
        for step in 0..2 {
            let (x, wide) = (cell.x + step as f32 * cell.w / 2.0, cell.w / 2.0);
            // The road where a run of them is worn through, else packed snow.
            let worn = hash((x as i64).div_euclid(14) ^ 0x2b, row * 2 + track as i64).is_multiple_of(3);
            let sway = ((x * 0.021).sin() * 2.0 + (x * 0.067 + side).sin() * 0.9).round();
            let rect = Rect::new(x, (middle + side * RUT_APART + sway).floor(), wide, if worn { 2.0 } else { 1.0 });
            d.rect(rect, RUTS[usize::from(!worn)]).tag(RUT_TAG, id);
        }
    }
}

/// What lies about on a cell of bare dirt but in winter: pebbles, chips, bark,
/// a rut, a little grass coming up, and in the warm seasons a weed in flower.
/// One to a block of cells at most, clear of the edges.
fn scrap(map: &Map, (col, row): (i64, i64), season: Season, id: u32, d: &mut DrawList) {
    let h = hash(col.div_euclid(4) ^ 0x91, row.div_euclid(3) ^ 0x4b00);
    if (col.rem_euclid(4), row.rem_euclid(3)) != (i64::from((h >> 5) % 4), i64::from((h >> 9) % 3)) || h.is_multiple_of(3) {
        return;
    }
    if [(1, 0), (-1, 0), (0, 1), (0, -1)].iter().any(|(dc, dr)| kind(map, col + dc, row + dr) != Some("dirt")) {
        return;
    }
    let warm = matches!(season, Season::Spring | Season::Summer);
    let look = [0, 0, 1, 2, 3, 3, 4, 4, if warm { 5 } else { 2 }][(h >> 12) as usize % 9];
    let rect = map.cell_rect(Cell::new(col as u32, row as u32));
    d.sprite("scrap", rect.center()).frame(look).flip_x((h >> 16).is_multiple_of(2)).tag(SCRAP_TAG, id);
}

/// What lies on the ground and the water of `map`, over the map and under every
/// shadow and figure.
pub fn draw_ground(world: &World, map: &Map, trees: &[Tree], view: Rect, d: &mut DrawList) {
    let season = seasons::now(world);
    let at_home = !town::here(world);
    if matches!(season, Season::Fall | Season::Spring) {
        // Fall's leaves under every tree that drops them, and spring's petals
        // under the maples in blossom.
        let petals = season == Season::Spring;
        for tree in trees {
            let root = trees::root(map, tree);
            let sheds = if petals { trees::in_blossom(tree) } else { tree.species != Species::Pine };
            if sheds && trees::may_show(root, view) {
                let h = hash(i64::from(tree.id), 0x11f);
                d.sprite("litter", root + vec2(((h >> 3) % 5) as f32 - 2.0, 1.0))
                    .frame(h % 2 + 2 * u32::from(petals))
                    .flip_x((h >> 8).is_multiple_of(2))
                    .tag(LITTER_TAG, tree.id);
            }
        }
    }
    if season == Season::Winter {
        ice(world, map, view, d);
    }
    for (col, row, kind) in cells(map, view, 12.0) {
        let id = (row * 1000 + col) as u32;
        match kind {
            "grass" => {
                let Some((at, look, h)) = sprig(map, col, row, season) else { continue };
                if at_home && lawn::mown(world, Cell::new(col as u32, row as u32)) {
                    continue;
                }
                d.sprite("sprig", at).frame(look * LEANS + lean(world, at, h)).tag(SPRIG_TAG, id);
            }
            water::WATER_KIND => bank(world, map, (col, row), season, id, d),
            river::BRIDGE_KIND | "jetty" => planks(map, (col, row), kind, id, d),
            "dirt" | "paving" | "ballast" if season == Season::Winter => frost(map, (col, row), kind, id, d),
            "gravel" if season == Season::Winter => ruts(map, (col, row), id, d),
            "dirt" => scrap(map, (col, row), season, id, d),
            _ => {}
        }
    }
    mist(world, map, view, d);
}

/// The looks of the snow lying on the ice.
const ICES: u32 = 3;
/// The ice of a shore from the water in: thin ice, the slab's edge and the slab,
/// each a circle a cell of this radius; then the snow behind it, on the bank.
const ICE: [(Color, f32); 3] = [(Color::hex(0x5289b0), 7.0), (Color::hex(0x9a9ba3), 6.0), (Color::hex(0xc4cfdc), 5.0)];
const ICE_BANK: f32 = 6.2;

/// The water kept open at the foot of the mill's chute once it stands: no ice
/// and no reeds where its logs go in.
fn open_water(world: &World, map: &Map) -> Option<Rect> {
    let chute = (!town::here(world) && crate::mill::owned(world)).then(|| crate::mill::chute(map))?;
    Some(Rect::new(chute.x - 4.0, chute.y, chute.w + 8.0, chute.h + 24.0))
}

/// Winter's ice along every bank: each part of it along the whole shore before
/// the next, so it is one sheet with a scalloped edge.
fn ice(world: &World, map: &Map, view: Rect, d: &mut DrawList) {
    let open = open_water(world, map);
    let mut shores: Vec<(Vec2, Vec<Vec2>, u32)> = Vec::new();
    for (col, row, _) in cells(map, view, 16.0).into_iter().filter(|cell| cell.2 == water::WATER_KIND) {
        let rect = map.cell_rect(Cell::new(col as u32, row as u32));
        if shore(map, col, row).is_none() || open.is_some_and(|open| open.overlaps(rect)) {
            continue;
        }
        let round = [(0, -1), (-1, 0), (1, 0), (0, 1), (-1, -1), (1, -1), (-1, 1), (1, 1)];
        let lands = round.into_iter().filter(|(dc, dr)| !wet(map, col + dc, row + dr)).map(|(dc, dr)| vec2(dc as f32, dr as f32));
        let mut lands: Vec<Vec2> = lands.collect();
        // An inlet a cell wide is frozen over.
        if lands.iter().any(|land| land.x * land.y == 0.0 && lands.contains(&-*land)) {
            lands.push(Vec2::ZERO);
        }
        let (middle, id) = (rect.center(), (row * 1000 + col) as u32);
        // In a corner it lies farther out, so a pond is round.
        let beside = lands.iter().filter(|land| land.x * land.y == 0.0).fold(Vec2::ZERO, |sum, &land| sum + land);
        if beside.x * beside.y != 0.0 {
            shores.push((middle - beside * 2.5, Vec::new(), id));
            lands.push(Vec2::ZERO);
        } else {
            // The bank beside it covers the land at its corners.
            lands.retain(|land| land.x * land.y == 0.0);
        }
        shores.push((middle, lands, id));
    }
    for (part, (color, r)) in ICE.into_iter().enumerate() {
        if part == ICE.len() - 1 {
            for (middle, lands, id) in &shores {
                for (way, &land) in lands.iter().enumerate() {
                    // Uneven, so it ends in no straight line on a bare yard.
                    let more = (hash(i64::from(*id), way as i64) % 5) as f32 * 0.5;
                    d.circle(*middle + land * 5.0, ICE_BANK + more, color).tag(BANK_TAG, *id);
                }
            }
        }
        for (middle, _, id) in &shores {
            // Broad here and narrow there, a few cells alike.
            let share = (hash(i64::from(*id), 0x2a00) % 3) as f32 * 0.5 + ((middle.x * 0.11).sin() + (middle.y * 0.13).cos()) * 1.1;
            d.circle(*middle, r + share, color).tag(BANK_TAG, *id);
        }
    }
    for (middle, _, id) in &shores {
        let h = hash(i64::from(*id), 0x2a01);
        d.sprite("ice", *middle).frame(h % ICES).flip_x((h >> 4).is_multiple_of(2)).tag(BANK_TAG, *id);
    }
}

/// The edge of the water at a cell: reeds in clumps, lily pads on a pond a cell
/// or two out, and in winter ice along every bank with the reeds dry in it.
fn bank(world: &World, map: &Map, (col, row): (i64, i64), season: Season, id: u32, d: &mut DrawList) {
    let h = hash(col, row ^ 0x2a00);
    let rect = map.cell_rect(Cell::new(col as u32, row as u32));
    let middle = rect.center();
    let pond = || !water::on_river(map, Cell::new(col as u32, row as u32));
    if shore(map, col, row).is_none() {
        if !near_shore(map, col, row) {
            return;
        }
        if season == Season::Winter {
            return;
        }
        let clump = hash(col.div_euclid(5), row.div_euclid(4) ^ 0x900);
        if clump.is_multiple_of(2) && (h >> 5).is_multiple_of(2) && pond() {
            // It rides the water: a pixel to a side and back, slowly.
            let time = water::time(world) + u64::from(h % 200);
            let ride = if (time / 100).is_multiple_of(2) { 0.0 } else { 1.0 };
            let look = if season == Season::Summer && (h >> 9).is_multiple_of(4) { 3 } else { (h >> 11) % 3 };
            d.sprite("pad", middle + vec2(ride, 1.0)).frame(look).flip_x((h >> 3).is_multiple_of(2)).tag(BANK_TAG, id);
        }
        return;
    }
    let clump = hash(col.div_euclid(4), row.div_euclid(4) ^ 0x700);
    if !clump.is_multiple_of(2) || (h >> 7).is_multiple_of(4) || open_water(world, map).is_some_and(|open| open.overlaps(rect)) {
        return;
    }
    let at = vec2(rect.x + 1.0 + ((h >> 10) % 6) as f32, rect.bottom() - 1.0 - ((h >> 14) % 3) as f32);
    let dry = season == Season::Winter || (season == Season::Fall && (h >> 18).is_multiple_of(2));
    let look = (h >> 20) % REEDS + if dry { REEDS } else { 0 };
    d.sprite("reed", at).frame(look * LEANS + lean(world, at, h)).tag(BANK_TAG, id);
}

/// The size of the blocks of ground a butterfly or the fireflies keep to.
const BLOCK: (i64, i64) = (64, 48);

/// How long a butterfly stays about its block, in steps.
const FLIGHT: i64 = 1100;

/// A butterfly's wings.
const WINGS: [Color; 4] = [Color::hex(0xf2efe0), Color::hex(0xe8b83f), Color::hex(0xc4652c), Color::hex(0x5289b0)];

/// The blocks of ground `view` reaches, and a hash of each and of the turn it is
/// on, `turn` steps long, with the steps into it.
fn blocks(world: &World, view: Rect, turn: i64, salt: i64) -> Vec<(Vec2, u32, i64)> {
    let time = water::time(world) as i64;
    let mut found = Vec::new();
    for row in (view.y as i64).div_euclid(BLOCK.1)..=(view.bottom() as i64).div_euclid(BLOCK.1) {
        for col in (view.x as i64).div_euclid(BLOCK.0)..=(view.right() as i64).div_euclid(BLOCK.0) {
            let here = hash(col ^ salt, row);
            let shifted = time + i64::from(here % 4099);
            let h = hash(shifted.div_euclid(turn), i64::from(here));
            found.push((vec2((col * BLOCK.0) as f32, (row * BLOCK.1) as f32), h, shifted.rem_euclid(turn)));
        }
    }
    found
}

/// What is in the air low over the ground, over every figure: the hearths' smoke,
/// butterflies on a dry spring or summer day, and fall's leaves coming down.
pub fn draw_air(world: &World, map: &Map, trees: &[Tree], d: &mut DrawList) {
    let view = camera::view(world.camera);
    let season = seasons::now(world);
    let clear = seasons::weather(world) == Weather::Clear;
    if clear {
        clouds(world, view, d);
    }
    skeins(world, view, d);
    for (index, at) in hearths(world).into_iter().enumerate() {
        hearth(world, at, index as u32, d);
    }
    if season == Season::Winter {
        breaths(world, d);
    } else {
        leaps(world, map, view, d);
    }
    if season == Season::Fall {
        for tree in trees.iter().filter(|tree| tree.species != Species::Pine) {
            falling_leaf(world, map, tree, view, LEAVES, d);
        }
    }
    if season == Season::Spring {
        for tree in trees.iter().filter(|tree| trees::in_blossom(tree)) {
            falling_leaf(world, map, tree, view, PETALS, d);
        }
    }
    if matches!(season, Season::Spring | Season::Summer) && clear && clock::now(world) == Part::Day {
        for (index, (corner, h, since)) in blocks(world, view, FLIGHT, 0x33).into_iter().enumerate() {
            if h.is_multiple_of(4) {
                butterfly(map, corner, h, since, index as u32, d);
            }
        }
    }
}

/// The tag of the clouds' shadows.
pub const CLOUD_TAG: &str = "cloud_shadow";

/// The size of the piece of sky that may hold a cloud, and the steps a cloud
/// takes to move a pixel west.
const SKY: (i64, i64) = (420, 230);
const CLOUD_PACE: i64 = 9;

/// The looks of a cloud, whole and thinner, and the steps each thinner one
/// stays as the day begins and ends.
const CLOUD_LOOKS: u32 = 2;
const CLOUD_FADE: u32 = 150;

/// The shadows of clouds drifting west over the land on a clear day (D112), on
/// all that stands there as on the ground, a shade darker. They thicken out of
/// the morning and thin away before dusk.
fn clouds(world: &World, view: Rect, d: &mut DrawList) {
    let (tick, day) = (world.clock.tick, (world.tuning.clock.day * 60.0) as u32);
    let near = tick.min(day.saturating_sub(tick)) / CLOUD_FADE;
    if tick >= day || near == 0 {
        return;
    }
    let thin = 3 - near.min(3);
    let west = water::time(world) as i64 / CLOUD_PACE;
    let (left, right) = (view.x as i64 + west - 100, view.right() as i64 + west + 100);
    for row in (view.y as i64 - 50).div_euclid(SKY.1)..=(view.bottom() as i64 + 50).div_euclid(SKY.1) {
        for col in left.div_euclid(SKY.0)..=right.div_euclid(SKY.0) {
            let h = hash(col ^ 0x6c1, row);
            if h.is_multiple_of(3) {
                continue;
            }
            let at = vec2(
                (col * SKY.0 - west + i64::from((h >> 4) % 240)) as f32 + 90.0,
                (row * SKY.1 + i64::from((h >> 14) % 140)) as f32 + 45.0,
            );
            d.sprite("cloud_shadow", at)
                .frame(thin * CLOUD_LOOKS + (h >> 24) % CLOUD_LOOKS)
                .blend(Blend::Darker)
                .tag(CLOUD_TAG, (row * 64 + col) as u32 & 0xffff);
        }
    }
}

/// The tag of the wild geese going over and of their shadows; the width of a lane
/// of the sky, the way between one skein in it and the next, and their pace.
pub const SKEIN_TAG: &str = "skein";
const LANE: i64 = 460;
const SKEIN_GAP: i64 = 2300;
const SKEIN_PACE: f32 = 0.8;

/// Wild geese going over by day in a V (D112): south in fall and north again in
/// spring, above everything, their shadows on the ground well to one side.
fn skeins(world: &World, view: Rect, d: &mut DrawList) {
    let way = match seasons::now(world) {
        Season::Fall => 1.0,
        Season::Spring => -1.0,
        _ => return,
    };
    if clock::now(world) != Part::Day {
        return;
    }
    let time = water::time(world);
    let flown = (time as f32 * SKEIN_PACE).floor();
    let (margin, shade) = (90, vec2(30.0, 52.0));
    for lane in (view.x as i64 - margin).div_euclid(LANE)..=(view.right() as i64 + margin).div_euclid(LANE) {
        let here = hash(lane, 0x6e35);
        // Where the lane's skeins are along it, one each `SKEIN_GAP` pixels.
        let shift = i64::from(here % 2003) + (flown * way) as i64;
        for nth in (view.y as i64 - 120 - shift).div_euclid(SKEIN_GAP)..=(view.bottom() as i64 + 120 - shift).div_euclid(SKEIN_GAP) {
            let h = hash(lane, nth ^ 0x2b7);
            // Two in three of them went some other way.
            if !(h >> 14).is_multiple_of(3) {
                continue;
            }
            let lead = vec2(
                (lane * LANE + 60 + i64::from(h % 340)) as f32 + ((time as f32 * 0.004).sin() * 6.0).round(),
                (nth * SKEIN_GAP + shift) as f32,
            );
            let count = 5 + (h >> 10) % 4;
            let birds = |d: &mut DrawList, by: Vec2, shadow: bool| {
                for bird in 0..count {
                    // The lead, then one to each side in turn, further back.
                    let back = bird.div_ceil(2) as f32;
                    let side = if bird % 2 == 0 { 1.0 } else { -1.0 };
                    let ragged = f32::from((hash(i64::from(bird), i64::from(h)) % 3) as u8);
                    let at = lead + vec2(side * back * 15.0, -way * (back * 11.0 + ragged)) + by;
                    let beat = [0, 1, 0, 2][((time / 8 + u64::from(bird) * 3) % 4) as usize];
                    let frame = beat + if way < 0.0 { 3 } else { 0 };
                    let sprite = d.sprite("goose_over", at).frame(frame);
                    match shadow {
                        true => sprite.blend(Blend::Darker).tag(SKEIN_TAG, bird + 100),
                        false => sprite.tag(SKEIN_TAG, bird),
                    }
                }
            };
            birds(d, shade, true);
            birds(d, Vec2::ZERO, false);
        }
    }
}

/// The tag of the mist, the water each wisp has to itself, and the steps from the
/// morning it takes to thin away.
pub const MIST_TAG: &str = "mist";
const MIST_PLACE: (i64, i64) = (112, 30);
const MIST_STEPS: u32 = 2700;
/// Each wisp's lobes: their middle from the wisp's, and half their width and height.
const WISPS: [[(f32, f32, f32, f32); 3]; 2] = [
    [(-20.0, 1.0, 28.0, 5.0), (8.0, -3.0, 30.0, 6.0), (28.0, 2.0, 19.0, 4.0)],
    [(-26.0, -4.0, 21.0, 4.0), (0.0, 1.0, 34.0, 6.0), (26.0, -4.0, 20.0, 5.0)],
];
/// Half a wisp's height, and the rows of pixels each of its runs is.
const WISP_TALL: i32 = 10;
const WISP_ROW: i32 = 2;

/// How thick the mist is, from 0, none, to 1: it gathers through the dawn and
/// thins away over the morning's first part.
fn mist_thick(world: &World) -> f32 {
    let [_, _, dawn, end] = world.tuning.clock.bounds();
    let tick = world.clock.tick;
    let share = if tick >= dawn {
        (tick - dawn) as f32 / (end - dawn).max(1) as f32
    } else {
        1.0 - tick as f32 / MIST_STEPS as f32
    };
    (share * 1.4).clamp(0.0, 1.0)
}

/// Mist lying on the water of a dry morning (D112), under every figure, sliding
/// slowly west and back.
fn mist(world: &World, map: &Map, view: Rect, d: &mut DrawList) {
    let thick = mist_thick(world);
    if thick < 0.1 || seasons::weather(world) != Weather::Clear {
        return;
    }
    let time = water::time(world) as f32;
    let (wide, tall) = MIST_PLACE;
    for row in (view.y as i64 - 20).div_euclid(tall)..=(view.bottom() as i64 + 20).div_euclid(tall) {
        for col in (view.x as i64 - 70).div_euclid(wide)..=(view.right() as i64 + 70).div_euclid(wide) {
            let h = hash(col ^ 0x1d7, row);
            // A row's wisps lie clear of each other and slide as one.
            let across = col * wide + row.rem_euclid(3) * 38 + i64::from(h % 14);
            let home = vec2(across as f32, (row * tall + 12 + i64::from((h >> 8) % 7)) as f32);
            // Its thick part is over water, so little of it lies on the banks.
            let wet = |over: f32| map.cell_at(home + vec2(over, 0.0)).and_then(|cell| map.kind(cell)) == Some(water::WATER_KIND);
            if ![-24.0, 0.0, 24.0].into_iter().all(wet) {
                continue;
            }
            let slide = (time * 0.0016 + row as f32 * 1.7).sin() * 14.0;
            let at = vec2((home.x + slide).round(), home.y - 2.0);
            wisp(&WISPS[(h >> 24) as usize % WISPS.len()], at, thick, (row * 64 + col) as u32 & 0xffff, d);
        }
    }
}

/// One wisp at `at`: flat runs of thin white the water shows through, their ends
/// drawn in and out, and the same again, shorter, in its heart.
fn wisp(lobes: &[(f32, f32, f32, f32)], at: Vec2, thick: f32, id: u32, d: &mut DrawList) {
    let color = Color::hex(0xc4cfdc).with_alpha((thick * 84.0) as u8);
    for share in [1.0, 0.72, 0.4] {
        for y in (-WISP_TALL..WISP_TALL).step_by(WISP_ROW as usize) {
            let lean = (y as f32 * 1.9).sin() * 5.0;
            let mut runs: Vec<(f32, f32)> = (lobes.iter())
                .filter_map(|&(x, middle, wide, high)| {
                    let up = (y as f32 + 0.5 - middle) / (high * share);
                    let half = (up.abs() < 1.0).then(|| (wide * share * (1.0 - up * up).sqrt()).round())?;
                    Some(((x + lean).round() - half, (x + lean).round() + half))
                })
                .collect();
            runs.sort_by(|a, b| a.0.total_cmp(&b.0));
            // Lobes that meet are one run, so no part of it is twice as white.
            let mut left = f32::MIN;
            for (from, to) in runs {
                let from = from.max(left);
                if to > from {
                    d.rect(Rect::new(at.x + from, at.y + y as f32, to - from, WISP_ROW as f32), color).tag(MIST_TAG, id);
                    left = to;
                }
            }
        }
    }
}

/// A butterfly's flight about its block: from flower to flower, in and out of
/// two slow turns, its wings open and shut; it comes and goes over the block's
/// edge of its time by rising out of sight.
fn butterfly(map: &Map, corner: Vec2, h: u32, since: i64, id: u32, d: &mut DrawList) {
    let t = since as f32;
    let (a, b) = (0.011 + (h >> 4) as f32 % 7.0 * 0.001, 0.017 + (h >> 8) as f32 % 5.0 * 0.001);
    let middle = corner + vec2(BLOCK.0 as f32 / 2.0, BLOCK.1 as f32 / 2.0);
    let ground = middle + vec2((t * a).sin() * 24.0 + (t * b * 2.3).sin() * 5.0, (t * b).cos() * 15.0);
    let on_land = map.cell_at(ground).and_then(|cell| map.kind(cell)) == Some("grass");
    let edge = since.min(FLIGHT - 1 - since);
    if !on_land || edge < 20 {
        return;
    }
    let bob = (t * 0.21).sin() * 2.0;
    let at = vec2(ground.x.round(), (ground.y - 7.0 - bob).round());
    let color = WINGS[(h >> 12) as usize % WINGS.len()];
    if (since / 5) % 2 == 0 {
        d.rect(Rect::new(at.x - 1.0, at.y - 1.0, 1.0, 2.0), color).tag(AIR_TAG, id);
        d.rect(Rect::new(at.x + 1.0, at.y - 1.0, 1.0, 2.0), color).tag(AIR_TAG, id);
        d.rect(Rect::new(at.x, at.y, 1.0, 1.0), Color::hex(0x1a1c2c)).tag(AIR_TAG, id);
    } else {
        d.rect(Rect::new(at.x, at.y - 1.0, 1.0, 2.0), color).tag(AIR_TAG, id);
    }
}

/// The steps between two breaths seen, and how long one shows.
const BREATH_TURN: u64 = 170;
const BREATH_STEPS: u64 = 28;

/// Winter's breath: the townsfolk's out of doors, the cow's and the big
/// animals', a pixel or two ahead of the mouth, each in its own time. The
/// logger's is `fx`'s, quicker at work.
fn breaths(world: &World, d: &mut DrawList) {
    let time = water::time(world);
    let mut breath = |mouth: Vec2, way: f32, id: u32| {
        let age = (time + u64::from(id) * 61) % BREATH_TURN;
        if age < BREATH_STEPS {
            let at = vec2((mouth.x + way * (1.0 + age as f32 * 0.12)).round(), (mouth.y - age as f32 * 0.05).round());
            let wide = if (6..BREATH_STEPS - 8).contains(&age) { 2.0 } else { 1.0 };
            d.rect(Rect::new(at.x, at.y, wide, 1.0), Color::hex(0xf2efe0)).tag(BREATH_TAG, id);
        }
    };
    let side = |facing: Facing| if facing == Facing::Left { -1.0 } else { 1.0 };
    if town::here(world) {
        for (index, folk) in world.town.folk.iter().enumerate().filter(|(_, folk)| folk.about() && folk.facing != Facing::Up) {
            let way = side(folk.facing);
            breath(vec2(folk.feet.0 as f32 + way * 5.0, folk.feet.1 as f32 - 9.0), way, index as u32);
        }
        return;
    }
    if let Some(cow) = world.cow.as_ref().filter(|cow| cow.facing != Facing::Up) {
        let (x, y) = cow.at();
        let way = side(cow.facing);
        let mouth = if cow.facing.is_across() { vec2(way * 11.0, -5.0) } else { vec2(4.0, -5.0) };
        breath(vec2(x as f32, y as f32) + mouth, way, 40);
    }
    let view = camera::view(world.camera);
    for animal in &world.wildlife.animals {
        let up = match animal.kind {
            Kind::Moose => 11.0,
            Kind::Deer | Kind::Stag => 10.0,
            Kind::Bear => 6.0,
            _ => continue,
        };
        if view.contains(animal.at) {
            let way = if animal.facing_left { -1.0 } else { 1.0 };
            breath(animal.at + vec2(way * 8.0, -up), way, 50 + animal.id % 97);
        }
    }
}

/// How often a stretch of water may have a fish leap, and a leap's steps.
const LEAP_TURN: i64 = 840;
const LEAP_STEPS: i64 = 34;

/// Now and then a fish leaps, over open water outside winter: up and over in an
/// arc, a ring where it left and another where it goes back in.
fn leaps(world: &World, map: &Map, view: Rect, d: &mut DrawList) {
    for (index, (corner, h, since)) in blocks(world, view, LEAP_TURN, 0x9d).into_iter().enumerate() {
        if since >= LEAP_STEPS + 18 || !h.is_multiple_of(3) {
            continue;
        }
        let from = corner + vec2(((h >> 5) % 56) as f32 + 4.0, ((h >> 12) % 48) as f32);
        let way = if (h >> 20).is_multiple_of(2) { 1.0 } else { -1.0 };
        let to = from + vec2(12.0 * way, 0.0);
        let open = |at: Vec2| map.cell_at(at).is_some_and(|cell| water::open(map, cell));
        if !open(from) || !open(to) {
            continue;
        }
        let id = 1000 + index as u32;
        let ring = |at: Vec2, age: i64, d: &mut DrawList| {
            if (0..18).contains(&age) {
                let r = 1.0 + age as f32 / 4.0;
                for (dx, dy) in [(-r, 0.0), (r, 0.0), (-r * 0.6, -1.0), (r * 0.6, -1.0), (-r * 0.6, 1.0), (r * 0.6, 1.0)] {
                    let dot = vec2((at.x + dx).round(), (at.y + dy).round());
                    d.rect(Rect::new(dot.x, dot.y, 1.0, 1.0), Color::hex(0x9a9ba3)).tag(AIR_TAG, id);
                }
            }
        };
        ring(from, since, d);
        ring(to, since - LEAP_STEPS, d);
        if since < LEAP_STEPS {
            let t = since as f32 / LEAP_STEPS as f32;
            let at = from + vec2(12.0 * way * t, -4.0 * 11.0 * t * (1.0 - t));
            let at = vec2(at.x.round(), at.y.round());
            // Nose up, level, then down.
            let tilt = if t < 0.35 { 1.0 } else if t < 0.65 { 0.0 } else { -1.0 };
            for (back, color) in [(0.0, 0x9a9ba3), (1.0, 0xf2efe0), (2.0, 0x9a9ba3), (3.0, 0x686b7a)] {
                let drop = if back >= 2.0 { tilt } else { 0.0 };
                d.rect(Rect::new(at.x - back * way, at.y + drop, 1.0, if back == 1.0 { 2.0 } else { 1.0 }), Color::hex(color))
                    .tag(AIR_TAG, id);
            }
        }
    }
}

/// The steps between a maple's leaves let go, and a leaf's way down.
const LEAF_TURN: u64 = 520;
const LEAF_LIFE: u64 = 130;

/// The colors of what comes down: fall's leaves and spring's petals.
const LEAVES: [Color; 3] = [Color::hex(0xc4652c), Color::hex(0xe8b83f), Color::hex(0xa3343a)];
const PETALS: [Color; 3] = [Color::hex(0xf2efe0), Color::hex(0xf2c49b), Color::hex(0xf2efe0)];

/// A leaf off `tree` in fall or a petal in spring, in one of `colors`, on its way down out of the crown, if one is.
fn falling_leaf(world: &World, map: &Map, tree: &Tree, view: Rect, colors: [Color; 3], d: &mut DrawList) {
    let h = hash(i64::from(tree.id), 0x5ea);
    let shifted = water::time(world) + u64::from(h % 1021);
    let age = shifted % LEAF_TURN;
    if age >= LEAF_LIFE {
        return;
    }
    let pick = hash((shifted / LEAF_TURN) as i64, i64::from(tree.id));
    let t = age as f32 / LEAF_LIFE as f32;
    let root = trees::root(map, tree);
    let side = ((pick >> 3) % 17) as f32 - 8.0;
    let sway = (age as f32 * 0.12).sin() * 2.5;
    let at = root + vec2(side + sway - 5.0 * t, -20.0 + 22.0 * t);
    let at = vec2(at.x.round(), at.y.round());
    if !view.contains(at) {
        return;
    }
    let color = colors[pick as usize % 3];
    let wide = if (age / 8).is_multiple_of(2) { 2.0 } else { 1.0 };
    d.rect(Rect::new(at.x, at.y, wide, 1.0), color).tag(AIR_TAG, tree.id);
}

/// The chimneys of the hearths lit now, their tops: the homes in town and the
/// cabin once it is whole, all winter through, and on spring's and fall's cold
/// evenings, nights and mornings.
pub fn hearths(world: &World) -> Vec<Vec2> {
    let lit = match seasons::now(world) {
        Season::Winter => true,
        Season::Spring | Season::Fall => clock::now(world) != Part::Day,
        Season::Summer => false,
    };
    if !lit {
        return Vec::new();
    }
    // Every home is drawn with its chimney at one place.
    let top = vec2(30.0, -40.0);
    if town::here(world) {
        let mut found: Vec<Vec2> = (0..town::HOMES).map(|home| town::home_base(&world.town.map, home) + top).collect();
        let lane = [crate::projects::Project::HomeWest, crate::projects::Project::HomeEast];
        found.extend(
            (lane.into_iter())
                .filter(|&home| crate::projects::built(world, home))
                .filter_map(|home| crate::projects::base(&world.town.map, home))
                .map(|base| base + top),
        );
        found
    } else if world.cabin.whole {
        vec![crate::cabin::base(&world.map) + vec2(31.0, -41.0)]
    } else {
        Vec::new()
    }
}

/// The puffs over a hearth's chimney: steps apart, how long each lasts, and how
/// far it rises.
const PUFF_EVERY: u64 = 26;
const PUFF_LIFE: u64 = 156;
const PUFF_RISE: f32 = 26.0;

fn hearth(world: &World, top: Vec2, id: u32, d: &mut DrawList) {
    let view = camera::view(world.camera);
    if !Rect::new(top.x - 30.0, top.y - 40.0, 40.0, 44.0).overlaps(view) {
        return;
    }
    let tick = water::time(world) + u64::from(id) * 57;
    let drift = if wind::breezy(world) { 20.0 } else { 7.0 };
    for k in 0..PUFF_LIFE / PUFF_EVERY {
        let shifted = tick + k * PUFF_EVERY;
        let t = (shifted % PUFF_LIFE) as f32 / PUFF_LIFE as f32;
        let sway = (hash((shifted / PUFF_LIFE) as i64, i64::from(id) * 8 + k as i64) % 3) as f32 - 1.0;
        let at = top + vec2(sway * 2.0 * t - drift * t * t, -PUFF_RISE * t);
        let r = if t < 0.6 { 1.2 + 3.0 * t } else { 3.0 * (1.0 - t) / 0.4 };
        if r >= 0.6 {
            crate::smoke::billow(vec2(at.x.round(), at.y.round()), r, k as u32 + id, (HEARTH_TAG, id * 10 + k as u32), d);
        }
    }
}

/// The moths round a lamp, at most.
const MOTHS: u32 = 3;

/// Moths about the lit lamps on a dry night but winter's (D112): each round and
/// round its lamp and in at it, never quite the same way twice, pale near the
/// light and dim further out.
fn moths(world: &World, map: &Map, d: &mut DrawList) {
    let lit = clock::lamps_lit(&world.tuning.clock, world.clock.tick);
    if !lit || seasons::now(world) == Season::Winter || seasons::weather(world) != Weather::Clear {
        return;
    }
    let lamps: Vec<Vec2> = if town::here(world) {
        town::lamps(map)
    } else {
        crate::decor::lamps(world).into_iter().map(|(_, at)| at).collect()
    };
    let view = camera::view(world.camera);
    let time = water::time(world) as f32;
    for (index, lamp) in lamps.into_iter().enumerate().filter(|&(_, at)| view.contains(at)) {
        let h = hash(index as i64, 0x4d);
        for moth in 0..1 + h % MOTHS {
            let t = time * (0.045 + 0.011 * moth as f32) + (h >> (4 + 5 * moth)) as f32 % 40.0;
            let far = 5.0 + 4.0 * (t * 0.37).sin();
            let out = vec2(t.cos() * far + (t * 3.1).sin() * 1.5, (t * 1.3).sin() * far * 0.6 + (t * 4.3).cos());
            let at = lamp + vec2(out.x.round(), out.y.round());
            let color = Color::hex(if out.x.abs() + out.y.abs() < 6.0 { 0xf2efe0 } else { 0xa08257 });
            // Its wings open and shut.
            let wide = if (time as u64 / 4 + u64::from(moth)).is_multiple_of(2) { 2.0 } else { 1.0 };
            d.rect(Rect::new(at.x, at.y, wide, 1.0), color).tag(AIR_TAG, 0x100 + 4 * index as u32 + moth);
        }
    }
}

/// The steps a firefly's light comes and goes in, and how long it shows.
const GLOW_TURN: i64 = 170;
const GLOW_STEPS: i64 = 58;

/// The tag of the moon's light on the water, the steps a spark of it takes to
/// come and go, and how long it shows.
pub const MOON_TAG: &str = "moonlight";
const SPARK_TURN: u64 = 78;
const SPARK_STEPS: u64 = 24;

/// The moon broken up on the water of a clear night (D112): sparks that come and
/// go over the dark, more of them down the middle of the view.
fn moonlight(world: &World, map: &Map, d: &mut DrawList) {
    if clock::now(world) != Part::Night || seasons::weather(world) != Weather::Clear {
        return;
    }
    let view = camera::view(world.camera);
    let time = water::time(world);
    let middle = view.center().x + 40.0;
    for (cell, _) in map.cells_in(view).into_iter().filter(|&(_, kind)| kind == water::WATER_KIND) {
        let rect = map.cell_rect(cell);
        let far = ((rect.center().x - middle).abs() / 14.0) as u32;
        let here = hash(i64::from(cell.col) ^ 0x4e1, i64::from(cell.row));
        let shifted = time + u64::from(here % 911);
        let h = hash((shifted / SPARK_TURN) as i64, i64::from(here));
        let since = shifted % SPARK_TURN;
        if since >= SPARK_STEPS || h % 12 < far.min(11) || !water::open(map, cell) {
            continue;
        }
        let full = (6..SPARK_STEPS - 6).contains(&since);
        let wide = if full { 3.0 + (h >> 6 & 1) as f32 * 2.0 } else { 1.0 };
        let at = vec2(rect.x + ((h >> 8) % 6) as f32 - (wide / 2.0).floor(), rect.y + ((h >> 12) % 8) as f32);
        let color = if full { Color::hex(0xc4cfdc) } else { Color::hex(0x5289b0) };
        d.rect(Rect::new(at.x + 1.0, at.y, wide, 1.0), color).tag(MOON_TAG, cell.row * map.width() + cell.col);
    }
}

/// Fireflies on a dry summer's night, over the night's dark: each a light that
/// comes, drifts up a little and goes, somewhere else each time.
pub fn draw_glows(world: &World, map: &Map, d: &mut DrawList) {
    if clock::brightness(world) < 1.0 {
        return;
    }
    moths(world, map, d);
    moonlight(world, map, d);
    let part = clock::now(world);
    if seasons::now(world) != Season::Summer || seasons::weather(world) != Weather::Clear || !matches!(part, Part::Night | Part::Dusk) {
        return;
    }
    let view = camera::view(world.camera);
    for swarm in 0..3 {
        for (index, (corner, h, since)) in blocks(world, view, GLOW_TURN + 23 * swarm, 0x71 + swarm).into_iter().enumerate() {
            if since >= GLOW_STEPS || h.is_multiple_of(3) {
                continue;
            }
            let at = corner + vec2(((h >> 5) % 64) as f32, ((h >> 12) % 48) as f32);
            let at = at + vec2((since as f32 * 0.07).sin() * 2.0, -(since as f32) * 0.08);
            let at = vec2(at.x.round(), at.y.round());
            if !view.contains(at) || !matches!(map.cell_at(at).and_then(|cell| map.kind(cell)), Some("grass" | water::WATER_KIND)) {
                continue;
            }
            let id = index as u32 * 3 + swarm as u32;
            if (8..GLOW_STEPS - 14).contains(&since) {
                d.rect(Rect::new(at.x - 1.0, at.y, 3.0, 1.0), Color::hex(0x6f9a4e)).tag(AIR_TAG, id);
                d.rect(Rect::new(at.x, at.y - 1.0, 1.0, 3.0), Color::hex(0x6f9a4e)).tag(AIR_TAG, id);
            }
            d.rect(Rect::new(at.x, at.y, 1.0, 1.0), Color::hex(0xe8b83f)).tag(AIR_TAG, id);
        }
    }
}
