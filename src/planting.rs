//! Planting (D9, D31). Saplings come from the warehouse's shop by the bundle.
//! With saplings in hand and nothing else for `a` to do, the ghost shows on the
//! map cell just ahead of the logger's feet, cream where a sapling may go and red
//! where it may not, and `a` plants one there.
//!
//! A sapling's trunk cell is of the solid kind `sapling`, whose tile draws
//! nothing, so the grass shows under its sprite and nothing stands or lies on
//! it. It grows a stage every morning, slept or not, and on the last becomes a
//! standing pine of `trees`, its cell `trunk`, keeping its id and look.
//!
//! Only grass takes a sapling. A cell is refused when its tree cell already holds
//! a tree or sapling, when a felled trunk lies on it, or when the cow, its sled,
//! its trail or the truck is on it. A sapling may stand right beside a trunk or
//! another sapling, in the next tree cell, as the map's pines do (D49). A stump
//! does not take its tree cell: planting clears it.
//!
//! Acorns and maple saplings from the farm (D87) are planted the same way, by
//! hand, each only in its own place: an acorn only where one of the giant
//! oaks stands or stood (`giants::SITES`), on its 2 by 2 tree cells clear of
//! trees, saplings, wood, the cow and vehicles, where it clears the giant's
//! stump and any other; a maple sapling only on the far bank
//! (`river::far_bank`). Facing a giant's place with acorns in hand plants an
//! acorn, the far bank with maple saplings a maple, and anywhere else a pine.
//! An acorn grows over `oak_grow_mornings` into a giant at its place, its
//! four trunk cells `sapling` while it grows; a maple over
//! `maple_grow_mornings`. The cow's planter keeps to pine.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::felling::{BLOCKED_COLOR, CLEAR_COLOR};
use crate::trees::{self, GROUND_KIND, TRUNK_KIND};
use crate::tools::Tool;
use crate::{Event, Look, Player, Species, Tree, World, cow, felling, grinding};

/// The kind of the map cell under a sapling.
pub const SAPLING_KIND: &str = "sapling";

/// The tag of each sapling's sprite and shadow, with its id, and of the ghost.
pub const SAPLING_TAG: &str = "sapling";
pub const SAPLING_SHADOW_TAG: &str = "sapling_shadow";
pub const PLANT_GHOST_TAG: &str = "plant_ghost";

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PlantingTuning {
    /// Mornings from planting to a full tree; a stage each morning before it.
    pub grow_mornings: u32,
    /// An acorn's mornings to a giant oak, and a maple sapling's to a maple
    /// (D87).
    pub oak_grow_mornings: u32,
    pub maple_grow_mornings: u32,
}

impl PlantingTuning {
    /// The mornings `species` grows from planting to a tree.
    pub fn mornings(&self, species: Species) -> u32 {
        match species {
            Species::Pine => self.grow_mornings,
            Species::Maple => self.maple_grow_mornings,
            Species::Oak => self.oak_grow_mornings,
        }
        .max(1)
    }
}

/// What `a` plants (D87).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Plant {
    Pine,
    Acorn,
    Maple,
}

impl Plant {
    pub fn species(self) -> Species {
        match self {
            Plant::Pine => Species::Pine,
            Plant::Acorn => Species::Oak,
            Plant::Maple => Species::Maple,
        }
    }

    /// How many are in hand.
    pub fn in_hand(self, world: &World) -> u32 {
        match self {
            Plant::Pine => world.saplings,
            Plant::Acorn => world.acorns,
            Plant::Maple => world.maples,
        }
    }

    fn hand(self, world: &mut World) -> &mut u32 {
        match self {
            Plant::Pine => &mut world.saplings,
            Plant::Acorn => &mut world.acorns,
            Plant::Maple => &mut world.maples,
        }
    }

    /// What plants `species`.
    pub fn of(species: Species) -> Plant {
        match species {
            Species::Pine => Plant::Pine,
            Species::Oak => Plant::Acorn,
            Species::Maple => Plant::Maple,
        }
    }
}

/// A young tree, planted and growing.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Sapling {
    pub id: u32,
    pub species: Species,
    /// The map cell its trunk is in, of the kind `sapling`.
    pub cell: Cell,
    /// The look it will have as a tree; young, only its nudge and flip show.
    pub look: Look,
    /// Mornings it has grown since it was planted, from 0.
    pub stage: u32,
    /// The chops it has taken (D49).
    #[serde(default)]
    pub chops: u32,
}

impl Sapling {
    /// The map cells it stands on, of the kind `sapling`: its one, or an
    /// acorn's four, where its giant's trunk will stand (D87).
    pub fn cells(&self) -> Vec<Cell> {
        if self.species != Species::Oak {
            return vec![self.cell];
        }
        let Cell { col, row } = self.cell;
        vec![self.cell, Cell::new(col + 1, row), Cell::new(col, row + 1), Cell::new(col + 1, row + 1)]
    }

    /// Whether it owns the tree cell `grid`.
    pub fn owns(&self, grid: (u32, u32)) -> bool {
        self.cells().into_iter().any(|cell| trees::tree_cell(cell) == grid)
    }
}

/// Puts `young`, taken out of the ground, back in hand.
pub fn back_in_hand(world: &mut World, young: &Sapling) {
    *Plant::of(young.species).hand(world) += 1;
}

/// Why a cell takes no sapling.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(tag = "by", rename_all = "snake_case")]
pub enum Refusal {
    /// Winter: the ground is frozen too hard to plant (D96).
    Frozen,
    /// It is not grass, or off the map.
    Ground,
    /// Its tree cell holds tree or sapling `id`.
    Taken { id: u32 },
    /// Felled trunk or piece `trunk` lies on it.
    Trunk { trunk: u32 },
    /// The cow, its sled or its trail is on it.
    Cow,
    /// The truck or the tractor stands on it or beside it, or the trailer on
    /// its way after the tractor (D39, D56, D58).
    Truck,
    /// Acorns in hand, and it is not where a giant oak stands or stood (D87).
    Hills,
    /// Maple saplings in hand, and it is not on the far bank (D87).
    FarBank,
    /// The logger stands where an acorn's trunk would be (D87).
    Standing,
    /// It is in a lot roped off for a building (D100).
    Roped,
}

/// The cell ahead, what would be planted there and, if it takes none, why.
/// An acorn's cell is the top-left of its giant's trunk (D87).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Spot {
    pub cell: Cell,
    pub plant: Plant,
    pub refused: Option<Refusal>,
}

impl Spot {
    /// The map cells it would take: an acorn's four, or one.
    pub fn cells(&self) -> Vec<Cell> {
        Sapling {
            id: 0,
            species: self.plant.species(),
            cell: self.cell,
            look: Look::of(self.cell),
            stage: 0,
            chops: 0,
        }
        .cells()
    }
}

/// The map cell a sapling would go in: the first ahead of the logger's feet,
/// the way they face, that their feet do not overlap, in line with the middle
/// of their feet. None off the map.
pub fn ahead(player: &Player, map: &Map) -> Option<Cell> {
    let body = player.body.rect();
    let middle = body.center();
    let front = match player.facing {
        crate::Facing::Right => vec2(body.right(), middle.y),
        crate::Facing::Left => vec2(body.x - 1.0, middle.y),
        crate::Facing::Down => vec2(middle.x, body.bottom()),
        crate::Facing::Up => vec2(middle.x, body.y - 1.0),
    };
    let cell = map.cell_at(front)?;
    if !map.cell_rect(cell).overlaps(body) {
        return Some(cell);
    }
    let (dx, dy) = player.facing.delta();
    let (w, h) = map.cell_size();
    map.cell_at(front + vec2((dx * w as i32) as f32, (dy * h as i32) as f32))
}

/// Why `cell` takes no sapling, if it does not: the first of its tree cell
/// taken, its ground, wood lying on it, the cow and the truck.
pub fn refusal(world: &World, cell: Cell) -> Option<Refusal> {
    let map = &world.map;
    let grid = trees::tree_cell(cell);
    let taken = (world.trees.iter().find(|tree| tree.owns(grid)).map(|tree| tree.id))
        .or_else(|| (world.planted.iter().find(|young| young.owns(grid))).map(|young| young.id));
    if let Some(id) = taken {
        return Some(Refusal::Taken { id });
    }
    if map.kind(cell) != Some(GROUND_KIND) {
        return Some(Refusal::Ground);
    }
    if crate::roped::on_cell(world, cell) {
        return Some(Refusal::Roped);
    }
    if let Some(trunk) = (world.trunks.iter()).find(|trunk| trunk.cells(map).contains(&cell)) {
        return Some(Refusal::Trunk { trunk: trunk.id });
    }
    if cow::on_cell(world, cell) {
        return Some(Refusal::Cow);
    }
    if crate::truck::near_cell(world, cell)
        || crate::tractor::near_cell(world, cell)
        || crate::mower::near_cell(world, cell)
        || crate::trailer::near_cell(world, cell)
        || crate::jinker::near_cell(world, cell)
        || crate::truck_trailer::near_cell(world, cell)
    {
        return Some(Refusal::Truck);
    }
    None
}

/// Why giant site `site` takes no acorn, if it does not (D87): a giant
/// standing there, a tree or sapling in its tree cells, its cells not grass,
/// wood lying on them, the cow or a vehicle.
pub fn acorn_refusal(world: &World, site: (u32, u32)) -> Option<Refusal> {
    let cells = crate::giants::site_cells(site);
    for &cell in &cells {
        let grid = trees::tree_cell(cell);
        let taken = (world.trees.iter().find(|tree| tree.owns(grid)).map(|tree| tree.id))
            .or_else(|| (world.planted.iter().find(|young| young.owns(grid))).map(|young| young.id));
        if let Some(id) = taken {
            return Some(Refusal::Taken { id });
        }
    }
    for &cell in &cells {
        if let Some(why) = refusal(world, cell) {
            return Some(why);
        }
    }
    let body = world.player.body.rect();
    let trunk = crate::giants::trunk_of(site);
    let trunk = [trunk, Cell::new(trunk.col + 1, trunk.row + 1)].map(|cell| world.map.cell_rect(cell));
    let trunk = Rect::new(trunk[0].x, trunk[0].y, trunk[1].right() - trunk[0].x, trunk[1].bottom() - trunk[0].y);
    if body.overlaps(trunk) {
        return Some(Refusal::Standing);
    }
    None
}

/// Whether `a` would plant, or be refused planting, now: saplings, acorns or
/// maple saplings in hand, empty hands, and nothing else at hand that takes
/// the press first, a tree, a piece, the cow or the menu.
pub fn offered(world: &World) -> bool {
    world.saplings + world.acorns + world.maples > 0
        && world.player.chop.is_none()
        && felling::hands_free(world)
        && chop_target(world).is_none()
        && grinding::target(world).is_none()
}

/// The id of the sapling `a` would chop out (D49): one in reach in front of
/// the logger, with nothing else at hand that takes the press first.
pub fn chop_target(world: &World) -> Option<u32> {
    if !felling::hands_free(world) {
        return None;
    }
    let cell = felling::nearest_in_reach(&world.player, &world.map, |kind| kind == SAPLING_KIND)?;
    world.planted.iter().find(|young| young.cells().contains(&cell)).map(|young| young.id)
}

/// `tool` chops sapling `id` (D49); on its last chop it is gone and its cell
/// is grass again, with no stump and no wood.
pub fn chop(world: &mut World, id: u32, tool: Tool, events: &mut Vec<Event>) {
    let Some(index) = world.planted.iter().position(|young| young.id == id) else {
        return;
    };
    let young = &mut world.planted[index];
    young.chops += 1;
    events.push(Event::SaplingChopped {
        sapling: id,
        chops: young.chops,
        tool,
    });
    if young.chops >= world.tuning.felling.sapling_chops.max(1) {
        let young = world.planted.remove(index);
        for cell in young.cells() {
            world.map.set(cell, GROUND_KIND);
        }
        events.push(Event::SaplingCleared { sapling: id, cell: young.cell });
    }
}

/// The cell ahead, what `a` would plant there and whether it takes it, when
/// planting is offered: an acorn at a giant's place with acorns in hand, a
/// maple on the far bank with maple saplings, else a pine with pine
/// saplings; with none of those, what is in hand, refused for the place.
pub fn spot(world: &World) -> Option<Spot> {
    if !offered(world) {
        return None;
    }
    let cell = ahead(&world.player, &world.map)?;
    if crate::seasons::frozen(world) {
        let plant = if world.saplings > 0 {
            Plant::Pine
        } else if world.maples > 0 {
            Plant::Maple
        } else {
            Plant::Acorn
        };
        return Some(Spot { cell, plant, refused: Some(Refusal::Frozen) });
    }
    let site = crate::giants::site_at(cell);
    let far = crate::river::far_bank(&world.map, cell);
    let spot = |plant, refused| Some(Spot { cell, plant, refused });
    match site {
        Some(site) if world.acorns > 0 => {
            return Some(Spot {
                cell: crate::giants::trunk_of(site),
                plant: Plant::Acorn,
                refused: acorn_refusal(world, site),
            });
        }
        _ => {}
    }
    if far && world.maples > 0 {
        return spot(Plant::Maple, refusal(world, cell));
    }
    if world.saplings > 0 {
        return spot(Plant::Pine, refusal(world, cell));
    }
    if world.maples > 0 {
        return spot(Plant::Maple, Some(Refusal::FarBank));
    }
    spot(Plant::Acorn, Some(Refusal::Hills))
}

/// A fresh press of `a` where planting is offered plants a sapling ahead, or is
/// refused. Returns whether it used the press.
pub fn press(world: &mut World, input: &Input, events: &mut Vec<Event>) -> bool {
    if !input.newly_pressed(&world.prev_input).a {
        return false;
    }
    let Some(spot) = spot(world) else { return false };
    if let Some(why) = spot.refused {
        events.push(Event::PlantRefused { cell: spot.cell, why });
        return true;
    }
    plant_as(world, spot.plant, spot.cell, events);
    world.player.walk = 0;
    world.player.idle = 0;
    true
}

/// Plants a pine sapling in `cell`, which must take one, from the saplings in
/// hand, clearing any stump in its tree cell.
pub fn plant(world: &mut World, cell: Cell, events: &mut Vec<Event>) {
    plant_as(world, Plant::Pine, cell, events);
}

/// Plants `plant` in `cell`, which must take it, from those in hand,
/// clearing any stump in its tree cells: an acorn's `cell` is its giant's
/// trunk, and it clears its whole place (D87).
pub fn plant_as(world: &mut World, plant: Plant, cell: Cell, events: &mut Vec<Event>) {
    let id = world.ids.next_id();
    let species = plant.species();
    let young = Sapling {
        id,
        species,
        cell,
        look: if plant == Plant::Acorn { crate::giants::look(cell) } else { Look::of(cell) },
        stage: 0,
        chops: 0,
    };
    let clears: Vec<Cell> = match crate::giants::site_at(cell).filter(|_| plant == Plant::Acorn) {
        Some(site) => crate::giants::site_cells(site),
        None => young.cells(),
    };
    for clear in clears {
        let grid = trees::tree_cell(clear);
        world.stumps.retain(|stump| !stump.owns(grid));
    }
    for at in young.cells() {
        world.map.set(at, SAPLING_KIND);
    }
    let hand = plant.hand(world);
    *hand = hand.saturating_sub(1);
    let left = *hand;
    world.planted.push(young);
    events.push(Event::Planted { sapling: id, cell, left });
}

/// The morning's growth, slept or not: each sapling grows a stage, and one that
/// has grown its mornings stands as a tree, with its id, in its cell.
pub fn grow(world: &mut World, events: &mut Vec<Event>) {
    // Nothing grows in winter: what is planted rests until spring (D96).
    if !crate::seasons::grows(world) {
        return;
    }
    for young in &mut world.planted {
        young.stage += 1;
    }
    let tuning = world.tuning.planting.clone();
    let (grown, young): (Vec<Sapling>, Vec<Sapling>) =
        world.planted.drain(..).partition(|young| young.stage >= tuning.mornings(young.species));
    world.planted = young;
    for young in grown {
        for cell in young.cells() {
            world.map.set(cell, TRUNK_KIND);
        }
        world.trees.push(Tree {
            id: young.id,
            species: young.species,
            trunk: young.cell,
            look: young.look,
            chops: 0,
            shake: 0,
            giant: young.species == Species::Oak,
        });
        events.push(Event::TreeGrown { tree: young.id });
    }
}

/// The frame of the young tree's sprite for a sapling, as far through its
/// mornings as it has grown: a pine's one a stage, the last frame for every
/// stage past them.
pub fn frame(young: &Sapling, tuning: &PlantingTuning) -> u32 {
    (young.stage * YOUNG_FRAMES / tuning.mornings(young.species)).min(YOUNG_FRAMES - 1)
}

/// The young tree's sprite for `species`: a young pine, oak or maple.
pub fn sprite(species: Species) -> &'static str {
    match species {
        Species::Pine => "pine_young",
        Species::Oak => "oak_young",
        Species::Maple => "maple_young",
    }
}

/// Frames of the young pine's sprite and its shadow.
pub const YOUNG_FRAMES: u32 = 4;

/// Where a sapling's sprite origin goes: where its tree's root will be.
pub fn root(map: &Map, young: &Sapling) -> Vec2 {
    if young.species == Species::Oak {
        return crate::giants::root_in(map, young.cell, young.look);
    }
    trees::root_in(map, young.cell, young.look)
}

pub fn draw(young: &Sapling, world: &World, d: &mut DrawList) {
    d.sprite(crate::seasons::young_sprite(young.species, crate::seasons::now(world)), root(&world.map, young))
        .frame(frame(young, &world.tuning.planting))
        .flip_x(young.look.flip)
        .tag(SAPLING_TAG, young.id);
}

/// The saplings' shadows in `view`, drawn with the other shadows (D20).
pub fn draw_shadows(world: &World, view: Rect, d: &mut DrawList) {
    for young in &world.planted {
        let root = root(&world.map, young);
        if trees::shadow_may_show(root, view) {
            d.sprite("pine_young_shadow", root)
                .frame(frame(young, &world.tuning.planting))
                .blend(Blend::Darker)
                .tag(SAPLING_SHADOW_TAG, young.id);
        }
    }
}

/// The ghost of the cell ahead on the ground, a shade lighter, under the
/// figures.
pub fn draw_ground(world: &World, d: &mut DrawList) {
    let Some(spot) = spot(world) else { return };
    let rect = ghost_rect(world, &spot);
    d.rect(rect, Color::WHITE).blend(Blend::Lighter).tag(PLANT_GHOST_TAG, 0);
}

/// The ghost's rect: the cell, or an acorn's four.
pub fn ghost_rect(world: &World, spot: &Spot) -> Rect {
    let cells = spot.cells();
    let first = world.map.cell_rect(cells[0]);
    let last = world.map.cell_rect(cells[cells.len() - 1]);
    Rect::new(first.x, first.y, last.right() - first.x, last.bottom() - first.y)
}

/// The length of each arm of the ghost's corners, in pixels.
pub const CORNER: f32 = 3.0;

/// The ghost's four corners, cream, or barn red where the cell is refused,
/// drawn over the figures. Corners and not a whole outline: the cell is at the
/// logger's feet, and facing up their body covers it, so an outline over them
/// would box their head and one under them would not show.
pub fn draw_ghost(world: &World, d: &mut DrawList) {
    let Some(spot) = spot(world) else { return };
    let rect = ghost_rect(world, &spot);
    let color = if spot.refused.is_some() { BLOCKED_COLOR } else { CLEAR_COLOR };
    let (left, top) = (rect.x, rect.y);
    let (right, bottom) = (rect.right() - 1.0, rect.bottom() - 1.0);
    for (x, y, across, down) in [
        (left, top, 1.0, 1.0),
        (right, top, -1.0, 1.0),
        (left, bottom, 1.0, -1.0),
        (right, bottom, -1.0, -1.0),
    ] {
        let arm_x = if across > 0.0 { x } else { x - CORNER + 1.0 };
        let arm_y = if down > 0.0 { y } else { y - CORNER + 1.0 };
        d.rect(Rect::new(arm_x, y, CORNER, 1.0), color).tag(PLANT_GHOST_TAG, 0);
        d.rect(Rect::new(x, arm_y, 1.0, CORNER), color).tag(PLANT_GHOST_TAG, 0);
    }
}

/// Each sapling stands on a sapling cell, alone in its tree cell, short of its
/// mornings, and every sapling cell has its sapling.
pub fn check(world: &World) -> Result<(), String> {
    for (index, young) in world.planted.iter().enumerate() {
        let mornings = world.tuning.planting.mornings(young.species);
        for cell in young.cells() {
            if world.map.kind(cell) != Some(SAPLING_KIND) {
                return Err(format!(
                    "sapling {} is on cell {}, which is {:?}",
                    young.id,
                    cell,
                    world.map.kind(cell)
                ));
            }
        }
        if young.species == Species::Oak && crate::giants::site_at(young.cell).map(crate::giants::trunk_of) != Some(young.cell) {
            return Err(format!("acorn {} grows at {}, which is no giant's place", young.id, young.cell));
        }
        if young.chops >= world.tuning.felling.sapling_chops.max(1) {
            return Err(format!("sapling {} has taken {} chops and still stands", young.id, young.chops));
        }
        if young.stage >= mornings {
            return Err(format!("sapling {} is at stage {}, past its {mornings} mornings", young.id, young.stage));
        }
        for cell in young.cells() {
            let grid = trees::tree_cell(cell);
            let shared = (world.planted[..index].iter().find(|other| other.owns(grid)))
                .map(|other| other.id)
                .or_else(|| world.trees.iter().find(|tree| tree.owns(grid)).map(|tree| tree.id));
            if let Some(other) = shared {
                return Err(format!("sapling {} shares its tree cell with {other}", young.id));
            }
        }
    }
    let cells = trees::count_kind(&world.map, SAPLING_KIND);
    let owned: usize = world.planted.iter().map(|young| young.cells().len()).sum();
    if cells != owned {
        return Err(format!("the map has {cells} sapling cells and the saplings stand on {owned}"));
    }
    Ok(())
}
