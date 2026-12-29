//! Decorations on the homestead (D70). The workshop's goods, taken out of
//! the warehouse an armful at a time, are set down on the homestead's open
//! ground: carrying them, `b` puts one down where a ghost shows on the cells
//! ahead of the logger, a good's `size` of them, cream where it may stand and
//! barn red where it may not. It stands there, solid, until it is picked up
//! again: `a` held at it lifts it into the arms, as a piece is lifted (D23),
//! or a fresh `a` adds it to an armful of the same good with room.
//!
//! Each decoration's cells are of a solid kind that looks like the ground it
//! stands on: `prop` on grass, whose tile is nothing, `decor_dirt` on dirt and
//! `decor_gravel` on gravel, so walking, driving, falls, pieces put down and
//! the animals all keep off it as they keep off a building. Picked up, its
//! cells are the ground they were.
//!
//! Grass, dirt and gravel take a decoration; water, the track, buildings and
//! trees do not, and what has to stay clear does not: the drop zone, the barn's
//! lot and apron, the track, and where the logger wakes, the cow, the truck
//! and the tractor arrive or wait. Wood lying on a cell, a stump, the cow and
//! its trail, the truck, the tractor and its trailer, and an animal on it
//! refuse it.
//!
//! A good with a front (a bench, a chair, a table, a planter, a picnic table,
//! a signpost or a mailbox) is set down facing the logger (D105): its front
//! toward where they stand, so the way it faces is picked by the side it is
//! set down from. One turned to face left or right takes its cells across and
//! down swapped and is drawn from the side; one facing up is drawn from behind.
//!
//! Small touches: a tap of `a` at a seat (a stool, a chair, a bench or a
//! picnic table) sits the logger on it and any button gets them up. They sit
//! facing a bench's or a chair's front, whichever way it was turned; on a
//! picnic table, on the bench on their side, facing across it; on a stool,
//! turned round, facing back the way they came (D105); sitting still, they startle no animal. A bird visits a birdhouse by
//! day, now and then, and flies off when the logger comes near. A lamp post
//! is lit from dusk to dawn as the town's lamps are (`clock`).
//!
//! The garden's goods (D90) are set down and picked up the same way: a path
//! flat, its cells a walkable kind of its own (`garden`), the rest solid. A
//! bird visits a bird bath as it does a birdhouse.
//!
//! A gate (D120) opens and shuts with a tap of `a`, its cells walkable while
//! it is open (`gate`).

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::felling::{BLOCKED_COLOR, CLEAR_COLOR};
use crate::trees::GROUND_KIND;
use crate::{Armful, Event, Facing, Good, World, barn, clock, cow, felling, gate, planting, rail, town, warehouse};

/// The solid kinds under a decoration, by the ground they look like.
pub const ON_GRASS: &str = "prop";
pub const ON_DIRT: &str = "decor_dirt";
pub const ON_GRAVEL: &str = "decor_gravel";
pub const SOLID_KINDS: [&str; 3] = [ON_GRASS, ON_DIRT, ON_GRAVEL];

/// The tags of a decoration's sprites and shadow, with its id; of the ghost;
/// of a bird on a birdhouse; and of a lamp post's light.
pub const DECOR_TAG: &str = "decor";
pub const DECOR_SHADOW_TAG: &str = "decor_shadow";
pub const GHOST_TAG: &str = "decor_ghost";
pub const PERCH_TAG: &str = "perch";
pub const LAMP_LIGHT_TAG: &str = "decor_lamp";

/// The logger's frame sitting, facing down (D70), as the townsfolk's (D54);
/// facing up, seen from behind, and facing right, flipped to face left (D105).
pub const SIT_FRAME: u32 = 18;
pub const SIT_UP_FRAME: u32 = 19;
pub const SIT_SIDE_FRAME: u32 = 20;

/// How far a decoration's shadow falls from it, as the warehouse's does.
pub const SHADOW: Vec2 = vec2(3.0, 2.0);

/// Where a bird sits on a birdhouse post, from its base; how long a visit
/// lasts, in steps of the day; and how few visits bring one.
pub const PERCH: Vec2 = vec2(4.0, -14.0);
pub const VISIT_STEPS: u32 = 120 * 60;
pub const VISIT_ONE_IN: u32 = 2;
/// Where a bird sits on a bird bath's rim (D90), from its base.
pub const BATH_PERCH: Vec2 = vec2(6.0, -8.0);

/// How far above its foot a lamp post's lantern is.
pub const LAMP_UP: f32 = 16.0;

/// The spawns kept clear of decorations, and how many cells round each,
/// across and down: where the logger wakes and comes home from town, and
/// where the cow, the truck and the tractor arrive or wait.
pub const KEEP_CLEAR: [(&str, u32, u32); 6] = [
    ("start", 1, 1),
    (town::FROM_TOWN, 1, 1),
    ("cow", 3, 2),
    ("truck", 3, 2),
    (town::COW_ROAD, 3, 2),
    (town::TRUCK_ROAD, 3 + crate::tractor::ROAD_EAST, 2),
];

/// The ground a decoration stands on, which its cells are again once it is
/// picked up.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Ground {
    Grass,
    Dirt,
    Gravel,
}

impl Ground {
    /// The ground of a cell of `kind`, if it takes a decoration.
    pub fn of(kind: &str) -> Option<Ground> {
        match kind {
            GROUND_KIND => Some(Ground::Grass),
            "dirt" => Some(Ground::Dirt),
            "gravel" => Some(Ground::Gravel),
            _ => None,
        }
    }

    /// Its kind of cell.
    pub fn kind(self) -> &'static str {
        match self {
            Ground::Grass => GROUND_KIND,
            Ground::Dirt => "dirt",
            Ground::Gravel => "gravel",
        }
    }

    /// The solid kind that looks like it, under a decoration.
    pub fn solid(self) -> &'static str {
        match self {
            Ground::Grass => ON_GRASS,
            Ground::Dirt => ON_DIRT,
            Ground::Gravel => ON_GRAVEL,
        }
    }
}

/// The kind of a cell under `good` set down on `ground`: a path's own kind,
/// walked on (D90), or else the solid kind that looks like the ground.
pub fn cell_kind(good: Good, ground: Ground) -> &'static str {
    crate::garden::path_kind(good).unwrap_or(ground.solid())
}

/// Whether a cell of `kind` is under a decoration: solid, a path, or an open
/// gate's.
pub fn under_decor(kind: &str) -> bool {
    SOLID_KINDS.contains(&kind) || crate::garden::is_path(kind) || gate::is_open_kind(kind)
}

/// Whether `cell` keeps a building off it: solid, or a path (D90) or an open
/// gate (D120), which a building is not raised over.
pub fn standing(map: &Map, cell: Cell) -> bool {
    map.is_solid(cell) || map.kind(cell).is_some_and(under_decor)
}

/// A good set down on the homestead.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Decor {
    pub id: u32,
    pub good: Good,
    /// The bottom-left cell of its cells.
    pub cell: Cell,
    /// The ground under each of its cells, in reading order.
    pub under: Vec<Ground>,
    /// The way its front faces (D105): toward the logger who set it down, for
    /// a good that `turns`; down for the rest. Older saves had none, and every
    /// good faced down.
    #[serde(default = "facing_down")]
    pub facing: Facing,
    /// Whether a gate stands open (D120); false for everything else.
    #[serde(default)]
    pub open: bool,
}

fn facing_down() -> Facing {
    Facing::Down
}

impl Decor {
    /// Its cells, in reading order.
    pub fn cells(&self) -> Vec<Cell> {
        cells_from(self.cell, self.size())
    }

    /// The cells it takes, across and down, turned the way it faces.
    pub fn size(&self) -> (u32, u32) {
        size_facing(self.good, self.facing)
    }

    /// The kind each of its cells is now, in the order of `cells`.
    pub fn kinds(&self) -> Vec<&'static str> {
        let kind = |&ground| if self.open { gate::open_kind(ground) } else { cell_kind(self.good, ground) };
        self.under.iter().map(kind).collect()
    }

    /// The box round its cells.
    pub fn rect(&self, map: &Map) -> Rect {
        let corner = map.cell_rect(self.cell);
        let (w, h) = self.size();
        let (w, h) = (w as f32 * corner.w, h as f32 * corner.h);
        Rect::new(corner.x, corner.bottom() - h, w, h)
    }
}

/// Whether `good` is set down facing the logger, with a sprite for each way
/// (D105): the goods with a front.
pub fn turns(good: Good) -> bool {
    matches!(
        good,
        Good::Gate | Good::Bench | Good::Chair | Good::Table | Good::Planter | Good::Picnic | Good::Signpost | Good::Mailbox
    )
}

/// The way `good` faces set down by a logger facing `facing`: toward them if
/// it `turns`, else down.
pub fn facing_for(good: Good, facing: Facing) -> Facing {
    if turns(good) { facing.back() } else { Facing::Down }
}

/// The cells `good` takes facing `facing`, across and down (D105): its `size`
/// facing up or down, and that turned, across and down swapped, facing left or
/// right.
pub fn size_facing(good: Good, facing: Facing) -> (u32, u32) {
    let (w, h) = good.size();
    if facing.is_across() { (h, w) } else { (w, h) }
}

/// Where the logger sits: the decoration's id and which of its seats, from
/// the left.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Seat {
    pub decor: u32,
    pub place: u32,
}

/// The decorations and what the logger is doing with them.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Yard {
    /// What stands on the homestead, in the order it was set down.
    pub placed: Vec<Decor>,
    /// Steps `a` has been held at a decoration, until it is let go as a tap
    /// or held long enough to lift.
    pub press: Option<u32>,
    /// The seat the logger sits on.
    pub seat: Option<Seat>,
    /// The birdhouses whose bird has flown off this visit, with the visit.
    pub flown: Vec<(u32, u32)>,
}

/// Why a decoration is not set down where its ghost shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(tag = "by", rename_all = "snake_case")]
pub enum Refusal {
    /// A cell is not grass, dirt or gravel, or off the map.
    Ground,
    /// A decoration stands on a cell.
    Taken { decor: u32 },
    /// A cell has to stay clear: the drop zone, the barn's lot or apron, the
    /// track, or where something arrives.
    KeepClear,
    /// A stump stands on it.
    Stump,
    /// Felled trunk or piece `trunk` lies on it.
    Trunk { trunk: u32 },
    /// The cow, its sled or its trail is on it.
    Cow,
    /// The truck, the tractor or the trailer.
    Truck,
    /// An animal stands on it.
    Animal,
}

/// The cells ahead where the armful's good would stand, its bottom-left, the
/// way it would face, and why it may not, if it may not.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Spot {
    pub corner: Cell,
    pub cells: Vec<Cell>,
    pub facing: Facing,
    pub refused: Option<Refusal>,
}

/// The `size` cells up and right of `corner`, the bottom-left, in reading
/// order.
pub fn cells_from(corner: Cell, (w, h): (u32, u32)) -> Vec<Cell> {
    let top = (corner.row + 1).saturating_sub(h);
    (top..=corner.row)
        .flat_map(|row| (corner.col..corner.col + w).map(move |col| Cell::new(col, row)))
        .collect()
}

/// The bottom-left of a good of `size` set down from `ahead`, the cell ahead
/// of the logger: away from them the way they face, and across it from that
/// cell, centered on it when it is three wide. None off the map's top or left.
pub fn corner_from(ahead: Cell, facing: Facing, (w, h): (u32, u32)) -> Option<Cell> {
    let (col, row) = (ahead.col as i64, ahead.row as i64);
    let (w, h) = (w as i64, h as i64);
    let (col, row) = match facing {
        Facing::Up => (col - (w - 1) / 2, row),
        Facing::Down => (col - (w - 1) / 2, row + h - 1),
        Facing::Right => (col, row),
        Facing::Left => (col - w + 1, row),
    };
    let top = row - h + 1;
    (col >= 0 && top >= 0).then(|| Cell::new(col as u32, row as u32))
}

/// Whether the logger can do anything with decorations now: at home, on foot,
/// with no menu and cut mode shut.
pub(crate) fn about(world: &World) -> bool {
    !town::here(world)
        && world.menu.is_none()
        && world.cut.is_none()
        && !crate::truck::riding(world)
        && world.overview.is_none()
}

/// Where the good in the arms would stand set down now, and whether it may.
pub fn spot(world: &World) -> Option<Spot> {
    let arms = world.arms?;
    // Charcoal (D86) is sold, not set down.
    if !about(world) || !arms.good.decor() {
        return None;
    }
    let ahead = planting::ahead(&world.player, &world.map)?;
    // A good with a front faces the logger (D105).
    let facing = facing_for(arms.good, world.player.facing);
    let size = size_facing(arms.good, facing);
    let Some(corner) = corner_from(ahead, world.player.facing, size) else {
        return Some(Spot {
            corner: ahead,
            cells: vec![ahead],
            facing,
            refused: Some(Refusal::Ground),
        });
    };
    let cells = cells_from(corner, size);
    let refused = refusal(world, &cells);
    Some(Spot { corner, cells, facing, refused })
}

/// The boxes kept clear of decorations: the drop zone, the barn's lot and
/// its apron, the track, the workshop's lean-to and the zone at its bench
/// (D69), the saw shed's lot, cradle, zone and bay (D87), the rail station's
/// depot, car and loading zone (D66), and round the
/// spawns of `KEEP_CLEAR`.
pub fn kept_clear(world: &World) -> Vec<Rect> {
    let map = &world.map;
    let (w, h) = map.cell_size();
    let (w, h) = (w as f32, h as f32);
    let mut rects = vec![warehouse::drop_zone(map, world.warehouse), barn::lot(world), rail::track(map)];
    // Every lot roped off for a building bought (D100).
    rects.extend(crate::roped::lots(world));
    let (x, y) = barn::apron(world);
    rects.push(Rect::new(x as f32 - 2.5 * w, y as f32 - 1.5 * h, 5.0 * w, 3.0 * h));
    rects.extend(crate::workshop::cells(world).into_iter().map(|cell| map.cell_rect(cell)));
    rects.push(crate::workshop::zone(world));
    // The saw shed's lot, its cradle, the zone at its door and the bay
    // below, bought or not (D87).
    rects.extend([crate::shed::shed_rect(world), crate::shed::cradle_rect(world)]);
    rects.extend([crate::shed::zone(world), crate::shed::bay(world)]);
    // Where the one of the cow's sled and planter not hitched waits (D73).
    rects.extend(crate::planter::spare(world).and_then(|_| crate::planter::spare_touch(world)));
    if crate::station::site(map).is_some() {
        rects.extend(crate::station::solid(map).into_iter().map(|cell| map.cell_rect(cell)));
        rects.push(crate::station::zone(map));
    }
    // Each kiln's footprint and its zone (D86), the big one once bought.
    for which in crate::kiln::Which::BOTH {
        if crate::kiln::stands(world, which) {
            rects.push(crate::kiln::rect(world, which, crate::kiln::house(which)));
            rects.push(crate::kiln::zone(world, which));
        }
    }
    // The mill's footprint, its loading zone and its chute (D77).
    if crate::mill::site(map).is_some() {
        rects.push(crate::mill::rect(map, crate::mill::HOUSE));
        rects.push(crate::mill::zone(map));
        rects.push(crate::mill::chute(map));
    }
    for (spawn, across, down) in KEEP_CLEAR {
        for cell in map.spawns_of(spawn) {
            let rect = map.cell_rect(cell);
            let (across, down) = (across as f32, down as f32);
            rects.push(Rect::new(
                rect.x - across * w,
                rect.y - down * h,
                (2.0 * across + 1.0) * w,
                (2.0 * down + 1.0) * h,
            ));
        }
    }
    rects
}

/// Why `cells` take no decoration, if they do not.
pub fn refusal(world: &World, cells: &[Cell]) -> Option<Refusal> {
    let map = &world.map;
    if let Some(decor) = (world.yard.placed.iter()).find(|decor| decor.cells().iter().any(|cell| cells.contains(cell))) {
        return Some(Refusal::Taken { decor: decor.id });
    }
    if cells.iter().any(|&cell| map.kind(cell).and_then(Ground::of).is_none()) {
        return Some(Refusal::Ground);
    }
    let rects: Vec<Rect> = cells.iter().map(|&cell| map.cell_rect(cell)).collect();
    let clear = kept_clear(world);
    // A box only touching a cell along its edge does not hold it.
    let inside = |a: Rect, b: Rect| a.overlaps(Rect::new(b.x + 0.5, b.y + 0.5, b.w - 1.0, b.h - 1.0));
    if rects.iter().any(|&rect| clear.iter().any(|&keep| inside(keep, rect))) {
        return Some(Refusal::KeepClear);
    }
    if world.stumps.iter().any(|stump| cells.contains(&stump.cell)) {
        return Some(Refusal::Stump);
    }
    if let Some(trunk) = (world.trunks.iter()).find(|trunk| trunk.cells(map).iter().any(|cell| cells.contains(cell))) {
        return Some(Refusal::Trunk { trunk: trunk.id });
    }
    if cells.iter().any(|&cell| cow::on_cell(world, cell)) {
        return Some(Refusal::Cow);
    }
    if cells.iter().any(|&cell| {
        crate::truck::near_cell(world, cell)
            || crate::tractor::near_cell(world, cell)
            || crate::mower::near_cell(world, cell)
            || crate::trailer::near_cell(world, cell)
            || crate::jinker::near_cell(world, cell)
            || crate::truck_trailer::near_cell(world, cell)
    }) {
        return Some(Refusal::Truck);
    }
    animal_on(world, &rects).then_some(Refusal::Animal)
}

/// Whether an animal stands on any of `rects`.
pub(crate) fn animal_on(world: &World, rects: &[Rect]) -> bool {
    let on = |animal: &crate::Animal, rect: Rect| {
        crate::animals::body_rect(animal.kind, animal.at).overlaps(rect)
            || crate::animals::feet_rect(animal.at).overlaps(rect)
    };
    let mut standing = world.wildlife.animals.iter().filter(|animal| !animal.flying());
    standing.any(|animal| rects.iter().any(|&rect| on(animal, rect)))
}

/// The index of the decoration `cell` is one of the cells of, if any.
pub(crate) fn at(world: &World, cell: Cell) -> Option<usize> {
    world.yard.placed.iter().position(|decor| decor.cells().contains(&cell))
}

/// The cell in reach in front of the logger that `a` is for, of a standing
/// decoration or an open gate (D120), the nearest the middle of their feet. One
/// choice for both, so the tap that opened a gate shuts it, and does not go to
/// the fence post beside it. With nothing in reach, an open gate is seen from
/// farther off (`gate::beyond`). Standing in a gateway, a gate is not counted.
pub(crate) fn target(world: &World) -> Option<Cell> {
    if !about(world) {
        return None;
    }
    let under = world.map.cells_in(world.player.body.rect());
    let gateway = under.iter().any(|(_, kind)| gate::is_open_kind(kind));
    let near = felling::nearest_in_reach(&world.player, &world.map, |kind| {
        SOLID_KINDS.contains(&kind) || !gateway && gate::is_open_kind(kind)
    });
    if near.is_some() || gateway { near } else { gate::beyond(world) }
}

/// The index of the standing decoration in reach in front of the logger, if
/// any. None at an open gate, which is `gate::faced_open`'s, and none with
/// empty hands with a cow they could lead ahead of them, which has `a` first
/// (`cow::ahead`); one only beside them does not.
pub fn faced(world: &World) -> Option<usize> {
    let cell = target(world)?;
    if world.map.kind(cell).is_some_and(gate::is_open_kind) || !crate::haul::hands_full(world) && cow::ahead(world) {
        return None;
    }
    at(world, cell)
}

/// The index of the decoration that has a fresh `a` before the vehicles, the
/// cow, the menus and the signs: a standing one faced, or an open gate ready to
/// be shut (D120).
pub fn first(world: &World) -> Option<usize> {
    faced(world).or_else(|| gate::ready(world))
}

/// The index of the path in the cell ahead of the logger, if one is there
/// (D90).
pub fn faced_flat(world: &World) -> Option<usize> {
    if !about(world) {
        return None;
    }
    let cell = planting::ahead(&world.player, &world.map)?;
    if !world.map.kind(cell).is_some_and(crate::garden::is_path) {
        return None;
    }
    at(world, cell)
}

/// The decoration faced, standing, or else an open gate (D120), or a path.
pub fn faced_any(world: &World) -> Option<usize> {
    faced(world).or_else(|| gate::faced_open(world)).or_else(|| faced_flat(world))
}

/// Whether a fresh `a` would add the decoration faced to the armful carried:
/// the same good, with room in the armful.
pub fn can_add(world: &World) -> bool {
    let (Some(arms), Some(index)) = (world.arms, faced_any(world)) else { return false };
    world.yard.placed[index].good == arms.good && arms.count < arms.good.armful()
}

/// Sets the good in the arms down at `spot`, which must take it: its cells
/// solid, one out of the arms.
pub fn place(world: &mut World, spot: &Spot, events: &mut Vec<Event>) {
    let Some(arms) = world.arms else { return };
    let under: Vec<Ground> = (spot.cells.iter())
        .map(|&cell| world.map.kind(cell).and_then(Ground::of).unwrap_or(Ground::Grass))
        .collect();
    for (&cell, &ground) in spot.cells.iter().zip(&under) {
        world.map.set(cell, cell_kind(arms.good, ground));
    }
    let id = world.ids.next_id();
    world.yard.placed.push(Decor {
        id,
        good: arms.good,
        cell: spot.corner,
        under,
        facing: spot.facing,
        open: false,
    });
    // An empty jinker's trail behind it may run where this now stands (D120).
    crate::jinker::forget(world);
    crate::haul::drop_from_arms(world, 1);
    events.push(Event::Placed {
        decor: id,
        good: arms.good,
        cell: spot.corner,
    });
}

/// `b` with goods in the arms at home: one set down where the ghost shows, or
/// refused.
pub fn put_down(world: &mut World, events: &mut Vec<Event>) {
    let (Some(arms), Some(spot)) = (world.arms, spot(world)) else { return };
    match spot.refused {
        Some(why) => events.push(Event::PlaceRefused { good: arms.good, why }),
        None => place(world, &spot, events),
    }
}

/// Picks decoration `index` up into the arms, its cells the ground they were.
pub fn pick_up(world: &mut World, index: usize, events: &mut Vec<Event>) {
    let decor = world.yard.placed.remove(index);
    for (cell, ground) in decor.cells().into_iter().zip(&decor.under) {
        world.map.set(cell, ground.kind());
    }
    world.arms = match world.arms {
        Some(arms) if arms.good == decor.good => Some(Armful { count: arms.count + 1, ..arms }),
        _ => Some(Armful { good: decor.good, count: 1 }),
    };
    events.push(Event::PickedUp {
        decor: decor.id,
        good: decor.good,
    });
}

/// One step with empty hands, after felling and lifting have had the buttons:
/// a fresh `a` at a decoration (`first`) starts a press; let go before `lift_steps` it
/// sits the logger on a seat, or opens or shuts a gate (D120), and held that
/// long it lifts it. Returns whether the logger stands still this step.
pub fn press(world: &mut World, input: &Input, events: &mut Vec<Event>) -> bool {
    let lift = world.tuning.haul.lift_steps;
    if let Some(steps) = world.yard.press {
        if !input.a {
            world.yard.press = None;
            if steps < lift
                && let Some(index) = faced_any(world)
            {
                if world.yard.placed[index].good == Good::Gate {
                    gate::toggle(world, index, events);
                } else if !seats(&world.map, &world.yard.placed[index]).is_empty() {
                    sit(world, index, events);
                }
            }
            return true;
        }
        let steps = steps.saturating_add(1);
        world.yard.press = Some(steps);
        if steps == lift {
            world.yard.press = None;
            // The press began at a standing decoration or, with none faced,
            // an open gate or a path, and the logger has not moved since.
            if let Some(index) = faced_any(world) {
                pick_up(world, index, events);
            }
        }
        return true;
    }
    start_press(world, input, first(world).is_some())
}

/// Starts a press with a fresh `a` at `target`, if it is one. Returns whether
/// the logger stands still this step.
fn start_press(world: &mut World, input: &Input, target: bool) -> bool {
    if world.player.chop.is_some() || !input.newly_pressed(&world.prev_input).a || !target {
        return false;
    }
    world.yard.press = Some(1);
    world.player.walk = 0;
    world.player.idle = 0;
    true
}

/// A fresh `a` at an open gate not `gate::ready` (D120), with empty hands, once
/// nothing nearer and nothing standing in it has had it: the press that shuts
/// it with a tap and lifts it held.
pub fn press_open(world: &mut World, input: &Input) -> bool {
    start_press(world, input, gate::faced_open(world).is_some())
}

/// A fresh `a` at a path ahead (D90), with empty hands, once nothing else has
/// had it: the press that lifts it, as `press` lifts a decoration.
pub fn press_flat(world: &mut World, input: &Input) -> bool {
    start_press(world, input, faced_flat(world).is_some())
}

/// Sits the logger on decoration `index`, on its seat nearest them: on a
/// picnic table, on the bench on their side; of seats as near, the one facing
/// back the way they came, which picks a stool's way (D105).
pub fn sit(world: &mut World, index: usize, events: &mut Vec<Event>) {
    let decor = &world.yard.placed[index];
    let (feet, back) = (world.player.feet(), world.player.facing.back());
    let spots = seats(&world.map, decor);
    let place = (0..spots.len())
        .min_by_key(|&place| {
            let spot = &spots[place];
            (spot.feet.distance(feet).round() as i32, spot.facing != back)
        })
        .unwrap_or(0) as u32;
    world.yard.seat = Some(Seat { decor: decor.id, place });
    world.player.walk = 0;
    world.player.idle = 0;
    events.push(Event::Sat { decor: decor.id });
}

/// Whether the logger sits on a seat.
pub fn seated(world: &World) -> bool {
    world.yard.seat.is_some()
}

/// One step sitting: any button freshly pressed gets the logger up, where
/// they stood. They do nothing else. Returns true: they stand still.
pub fn step_seated(world: &mut World, input: &Input, events: &mut Vec<Event>) -> bool {
    let pressed = input.newly_pressed(&world.prev_input);
    let any = pressed.left || pressed.right || pressed.up || pressed.down || pressed.a || pressed.b;
    if any && let Some(seat) = world.yard.seat.take() {
        events.push(Event::StoodUp { decor: seat.decor });
    }
    true
}

/// The bottom-left of a decoration in the world, where its sprite's origin
/// goes.
pub fn base(map: &Map, decor: &Decor) -> Vec2 {
    let rect = map.cell_rect(decor.cell);
    vec2(rect.x, rect.bottom())
}

/// A place to sit on a decoration (D105): where the logger's feet are drawn,
/// the way they face, and the y they are sorted by among the figures.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SeatSpot {
    pub feet: Vec2,
    pub facing: Facing,
    pub foot: i32,
}

/// The places to sit on `decor`, none for what is not a seat: a stool's one
/// each way; a chair's and a bench's facing its front, drawn behind it seen
/// from behind; a picnic table's on both its benches, facing across, behind
/// it on its far bench.
pub fn seats(map: &Map, decor: &Decor) -> Vec<SeatSpot> {
    let base = base(map, decor);
    let foot = base.y as i32;
    let spot = |x: f32, up: f32, facing: Facing, behind: bool| SeatSpot {
        feet: vec2(base.x + x, base.y - up),
        facing,
        foot: if behind { foot - 1 } else { foot + 1 },
    };
    // Across a cell from its west edge, facing right; mirrored facing left.
    let side = |facing: Facing, x: f32| if facing == Facing::Left { 8.0 - x } else { x };
    let facing = decor.facing;
    match (decor.good, facing.is_across()) {
        (Good::Stool, _) => Facing::ALL.into_iter().map(|way| spot(4.0, 2.0, way, way == Facing::Up)).collect(),
        // Seen from behind, the logger sits up on the seat, over its back.
        (Good::Chair, false) if facing == Facing::Up => vec![spot(4.0, 6.0, facing, true)],
        (Good::Chair, false) => vec![spot(4.0, 2.0, facing, false)],
        (Good::Chair, true) => vec![spot(side(facing, 3.0), 2.0, facing, false)],
        (Good::Bench, false) => {
            (0..2).map(|place| spot(4.0 + 8.0 * place as f32, 3.0, facing, facing == Facing::Up)).collect()
        }
        (Good::Bench, true) => (0..2).map(|place| spot(side(facing, 4.0), 4.0 + 7.0 * place as f32, facing, false)).collect(),
        (Good::Picnic, false) => {
            let far = (0..3).map(|place| spot(4.0 + 8.0 * place as f32, 11.0, Facing::Down, true));
            let near = (0..3).map(|place| spot(4.0 + 8.0 * place as f32, 3.0, Facing::Up, false));
            far.chain(near).collect()
        }
        (Good::Picnic, true) => {
            let west = (0..3).map(|place| spot(2.0, 5.0 + 6.0 * place as f32, Facing::Right, false));
            let east = (0..3).map(|place| spot(14.0, 5.0 + 6.0 * place as f32, Facing::Left, false));
            west.chain(east).collect()
        }
        _ => Vec::new(),
    }
}

/// The place the logger sits on, if they sit.
pub fn sitting(world: &World) -> Option<SeatSpot> {
    let seat = world.yard.seat?;
    let decor = world.yard.placed.iter().find(|decor| decor.id == seat.decor)?;
    seats(&world.map, decor).get(seat.place as usize).copied()
}

/// The visit of the day now: birds come and go on birdhouses visit by visit.
pub fn visit(world: &World) -> u32 {
    world.clock.tick / VISIT_STEPS
}

/// Whether a bird sits on `decor`, a birdhouse, now: by day, one visit in
/// `VISIT_ONE_IN`, by a hash of the day, the visit and its id, until it flies.
pub fn perched(world: &World, decor: &Decor) -> bool {
    if !matches!(decor.good, Good::Birdhouse | Good::BirdBath) || clock::now(world) != clock::Part::Day {
        return false;
    }
    let visit = visit(world);
    let key = world.clock.day.wrapping_mul(97).wrapping_add(visit);
    crate::trees::hash(key, decor.id + 7).is_multiple_of(VISIT_ONE_IN) && !world.yard.flown.contains(&(decor.id, visit))
}

/// Where the bird on a birdhouse or a bird bath's rim (D90) sits.
pub fn perch_at(map: &Map, decor: &Decor) -> Vec2 {
    match decor.good {
        Good::BirdBath => base(map, decor) + BATH_PERCH,
        _ => base(map, decor) + PERCH,
    }
}

/// The decorations' part of a step at home: a bird on a birdhouse flies off
/// as a bird of the wildlife (D36) when the logger, on foot and not sitting,
/// comes within its `shy`. Last visit's flights are forgotten.
pub fn step(world: &mut World, events: &mut Vec<Event>) {
    let visit = visit(world);
    world.yard.flown.retain(|&(_, at)| at == visit);
    if town::here(world) || seated(world) || crate::truck::riding(world) || crate::clock::asleep(world) {
        return;
    }
    let feet = world.player.feet();
    let shy = world.tuning.animals.bird.shy;
    let flushed: Vec<(u32, Vec2)> = (world.yard.placed.iter())
        .filter(|decor| perched(world, decor))
        .map(|decor| (decor.id, perch_at(&world.map, decor)))
        .filter(|&(_, at)| at.distance(feet) < shy)
        .collect();
    for (id, at) in flushed {
        world.yard.flown.push((id, visit));
        crate::animals::flush(world, at, feet, events);
    }
}

/// Where each lamp post's lantern is, for the night's light.
pub fn lamps(world: &World) -> Vec<(u32, Vec2)> {
    (world.yard.placed.iter())
        .filter(|decor| decor.good == Good::Lamp)
        .map(|decor| (decor.id, base(&world.map, decor) + vec2(4.0, -LAMP_UP)))
        .collect()
}

/// Whether `decor` may show in `view`.
pub fn may_show(map: &Map, decor: &Decor, view: Rect) -> bool {
    let base = base(map, decor);
    Rect::new(base.x - 24.0, base.y - 32.0, 64.0, 40.0).overlaps(view)
}

/// A sprite of a decoration: its name, where its origin goes from the base,
/// and whether it is flipped.
pub type Look = (&'static str, Vec2, bool);

/// The sprite of a good with a front, turned to face `facing` (D105): from in
/// front, from behind, or from the side facing right, which mirrored about its
/// origin faces left, the origin then its width east of the base so it keeps
/// to its cells.
fn turned(good: Good, facing: Facing) -> Option<Look> {
    let names = match good {
        Good::Gate => ["gate", "gate", "gate_side"],
        Good::Bench => ["bench", "bench_up", "bench_side"],
        Good::Chair => ["chair", "chair_up", "chair_side"],
        Good::Table => ["table", "table", "table_side"],
        Good::Planter => ["planter", "planter", "planter_side"],
        Good::Picnic => ["picnic", "picnic", "picnic_side"],
        Good::Signpost => ["signpost", "signpost", "signpost_side"],
        Good::Mailbox => ["mailbox", "mailbox", "mailbox_side"],
        _ => return None,
    };
    // Each but the mailbox reads the same from either side. A gate set down
    // from the other side is hung on its other post (D120), so two in a row
    // open away from each other.
    let mirrored = matches!(good, Good::Gate | Good::Bench | Good::Chair | Good::Mailbox);
    let width = 8.0 * size_facing(good, facing).0 as f32;
    let flip = |name| if mirrored { (name, vec2(width, 0.0), true) } else { (name, Vec2::ZERO, false) };
    Some(match facing {
        Facing::Down => (names[0], Vec2::ZERO, false),
        Facing::Up if matches!(good, Good::Mailbox | Good::Gate) => flip(names[1]),
        Facing::Up => (names[1], Vec2::ZERO, false),
        Facing::Right => (names[2], Vec2::ZERO, false),
        Facing::Left => flip(names[2]),
    })
}

/// The sprite of a good set down facing `facing`, where its origin goes from
/// the base, and whether it is flipped.
pub fn sprite(good: Good, facing: Facing) -> Look {
    if let Some(look) = turned(good, facing) {
        return look;
    }
    let (name, at) = match good {
        Good::Birdhouse => ("birdhouse_post", Vec2::ZERO),
        Good::Stool => ("stool", Vec2::ZERO),
        Good::Posts => ("fence_post", Vec2::ZERO),
        Good::Gate => ("gate", Vec2::ZERO),
        Good::Bench => ("bench", Vec2::ZERO),
        Good::Chair => ("chair", Vec2::ZERO),
        Good::Table => ("table", Vec2::ZERO),
        Good::Lamp => ("lamp", vec2(4.0, 0.0)),
        Good::Planter => ("planter", Vec2::ZERO),
        Good::Picnic => ("picnic", Vec2::ZERO),
        Good::Signpost => ("signpost", Vec2::ZERO),
        Good::Mailbox => ("mailbox", Vec2::ZERO),
        // Never set down (`Good::decor`): the bag as carried, should one be.
        Good::Charcoal | Good::Beam => ("ware", Vec2::ZERO),
        // The garden's (D90); a path is its cells' ground, with no sprite.
        Good::Tulips => ("tulips", Vec2::ZERO),
        Good::Daisies => ("daisies", Vec2::ZERO),
        Good::Bluebells => ("bluebells", Vec2::ZERO),
        Good::Shrub => ("shrub", Vec2::ZERO),
        Good::Gnome => ("gnome", Vec2::ZERO),
        Good::BirdBath => ("bird_bath", Vec2::ZERO),
        Good::Fountain => ("fountain", Vec2::ZERO),
        Good::BirdFeeder => ("bird_feeder", Vec2::ZERO),
        Good::SaltLick => ("salt_lick", Vec2::ZERO),
        Good::CornTrough => ("corn_trough", Vec2::ZERO),
        Good::StonePath | Good::BrickPath | Good::GravelPath => (crate::garden::WARE, Vec2::ZERO),
    };
    (name, at, false)
}

/// The frame a decoration shows now: the fountain's water runs (D90), and a
/// gate is shut or open (D120).
fn frame(world: &World, decor: &Decor) -> u32 {
    use crate::garden::{FOUNTAIN_FRAMES, FOUNTAIN_STEPS};
    match decor.good {
        Good::Gate => u32::from(decor.open),
        Good::Fountain => world.clock.tick / FOUNTAIN_STEPS % FOUNTAIN_FRAMES,
        _ => 0,
    }
}

/// Whether fence posts stand in `cell`.
pub(crate) fn posts_in(world: &World, cell: Cell) -> bool {
    (world.yard.placed.iter()).any(|decor| decor.good == Good::Posts && decor.cell == cell)
}

/// A decoration, among the figures: its sprite, the rails to the fence posts
/// east of fence posts and to those south of them (D105), and a bird on a
/// birdhouse it visits.
pub fn draw(world: &World, index: usize, d: &mut DrawList) {
    let decor = &world.yard.placed[index];
    if crate::garden::flat(decor.good) {
        return;
    }
    let base = base(&world.map, decor);
    let (name, at, flip) = sprite(decor.good, decor.facing);
    d.sprite(crate::seasons::sprite_now(world, name), base + at).frame(frame(world, decor)).flip_x(flip).tag(DECOR_TAG, decor.id);
    if decor.good == Good::Posts && posts_in(world, Cell::new(decor.cell.col + 1, decor.cell.row)) {
        d.sprite("fence_rail", base).tag(DECOR_TAG, decor.id);
    }
    if decor.good == Good::Posts && posts_in(world, Cell::new(decor.cell.col, decor.cell.row + 1)) {
        d.sprite("fence_rail_down", base).tag(DECOR_TAG, decor.id);
    }
    gate::draw_rails(world, index, d);
    if perched(world, decor) {
        d.sprite("bird", perch_at(&world.map, decor)).tag(PERCH_TAG, decor.id);
    }
}

/// The logger sitting at `feet`, facing `facing`: from in front, from behind
/// or from the side (D105).
pub fn draw_sitting(feet: Vec2, facing: Facing, d: &mut DrawList) {
    let frame = match facing {
        Facing::Down => SIT_FRAME,
        Facing::Up => SIT_UP_FRAME,
        Facing::Left | Facing::Right => SIT_SIDE_FRAME,
    };
    d.sprite("logger", feet).frame(frame).flip_x(facing == Facing::Left).tag(crate::PLAYER_TAG, 0);
}

/// The decorations' shadows in `view`, drawn with the other shadows.
pub fn draw_shadows(world: &World, view: Rect, d: &mut DrawList) {
    let shown = world.yard.placed.iter().filter(|decor| may_show(&world.map, decor, view));
    for decor in shown.filter(|decor| !crate::garden::flat(decor.good)) {
        let (name, at, flip) = sprite(decor.good, decor.facing);
        d.sprite(name, base(&world.map, decor) + at + SHADOW)
            .frame(u32::from(decor.open))
            .flip_x(flip)
            .blend(Blend::Darker)
            .tag(DECOR_SHADOW_TAG, decor.id);
        gate::draw_leaf_shadow(world, decor, d);
    }
}

/// The ghost of where the armful's good would stand, a shade lighter on the
/// ground, under the figures.
pub fn draw_ground(world: &World, d: &mut DrawList) {
    let Some(spot) = spot(world) else { return };
    for &cell in &spot.cells {
        d.rect(world.map.cell_rect(cell), Color::WHITE).blend(Blend::Lighter).tag(GHOST_TAG, 0);
    }
}

/// The ghost's corners round its cells, cream, or barn red where it may not
/// stand, over the figures, as planting's are.
pub fn draw_ghost(world: &World, d: &mut DrawList) {
    let Some(spot) = spot(world) else { return };
    let first = world.map.cell_rect(spot.cells[0]);
    let last = world.map.cell_rect(spot.cells[spot.cells.len() - 1]);
    let rect = Rect::new(first.x, first.y, last.right() - first.x, last.bottom() - first.y);
    let color = if spot.refused.is_some() { BLOCKED_COLOR } else { CLEAR_COLOR };
    let corner = planting::CORNER;
    let (left, top) = (rect.x, rect.y);
    let (right, bottom) = (rect.right() - 1.0, rect.bottom() - 1.0);
    for (x, y, across, down) in [
        (left, top, 1.0, 1.0),
        (right, top, -1.0, 1.0),
        (left, bottom, 1.0, -1.0),
        (right, bottom, -1.0, -1.0),
    ] {
        let arm_x = if across > 0.0 { x } else { x - corner + 1.0 };
        let arm_y = if down > 0.0 { y } else { y - corner + 1.0 };
        d.rect(Rect::new(arm_x, y, corner, 1.0), color).tag(GHOST_TAG, 0);
        d.rect(Rect::new(x, arm_y, 1.0, corner), color).tag(GHOST_TAG, 0);
    }
}

/// Each decoration stands on its own cells, each of the solid kind of the
/// ground under it, and every such cell of the homestead is one's; a press
/// only with empty hands; and the logger sits only at home with empty hands,
/// on a seat there is.
pub fn check(world: &World) -> Result<(), String> {
    let map = &world.map;
    let mut taken: Vec<Cell> = Vec::new();
    for decor in &world.yard.placed {
        if !decor.good.decor() {
            return Err(format!("decoration {} is {:?}, never set down", decor.id, decor.good));
        }
        let cells = decor.cells();
        if cells.len() != decor.under.len() {
            return Err(format!("decoration {} has {} cells and {} grounds", decor.id, cells.len(), decor.under.len()));
        }
        if decor.open && decor.good != Good::Gate {
            return Err(format!("decoration {} is an open {:?}, no gate", decor.id, decor.good));
        }
        for (cell, kind) in cells.iter().zip(decor.kinds()) {
            if map.kind(*cell) != Some(kind) {
                return Err(format!(
                    "decoration {} is on cell {cell}, which is {:?}, not {kind}",
                    decor.id,
                    map.kind(*cell),
                ));
            }
            if taken.contains(cell) {
                return Err(format!("decoration {} shares cell {cell}", decor.id));
            }
            taken.push(*cell);
        }
    }
    let kinds = SOLID_KINDS.iter().chain(&crate::garden::PATH_KINDS).chain(&gate::OPEN_KINDS);
    let solid = kinds.map(|kind| crate::trees::count_kind(map, kind)).sum::<usize>();
    if solid != taken.len() {
        return Err(format!("the homestead has {solid} decoration cells and its decorations {}", taken.len()));
    }
    if world.yard.press.is_some() && crate::haul::hands_full(world) {
        return Err("a press at a decoration with full hands".to_string());
    }
    if let Some(seat) = world.yard.seat {
        let Some(decor) = world.yard.placed.iter().find(|decor| decor.id == seat.decor) else {
            return Err(format!("sitting on decoration {}, which is not there", seat.decor));
        };
        if seat.place as usize >= seats(map, decor).len() {
            return Err(format!("sitting on seat {} of a {:?}", seat.place, decor.good));
        }
        if crate::haul::hands_full(world) || town::here(world) {
            return Err("sitting with full hands or in town".to_string());
        }
    }
    Ok(())
}
