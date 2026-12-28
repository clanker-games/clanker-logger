//! Standing trees on the hidden tree grid (D9): each owns one tree cell of 2 by 2
//! map cells, and its trunk stands on one of those four. The map cell under the
//! trunk is of the solid kind `trunk`, so bodies stop at it (A101), and its tile
//! draws nothing, so the grass shows under the tree's sprite.
//!
//! The map's `pine` and `maple` spawns (D47) are the trees at the start; each
//! spawn's cell is a trunk cell, and they take their ids in reading order over
//! the map's rows, whatever their species, so a species added to the map never
//! renumbers the trees a save names. A tree's look, its frame, flip, nudge and stretch, comes from a
//! hash of its cell, as is the length of its trunk once felled, so the woods
//! look the same on every run and no two neighbors match.
//!
//! A felled tree leaves a stump in its cell, decoration with no collision (D8).
//! Chopping and the fall are `felling`'s.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::Facing;

/// A tree cell is this many map cells on a side.
pub const TREE_CELL: u32 = 2;

/// The kind of the map cell under a standing tree's trunk.
pub const TRUNK_KIND: &str = "trunk";

/// The kind a felled tree's cell is set back to: every tree stands on grass,
/// the map's and the planted ones alike, since only grass takes a sapling (D31).
pub const GROUND_KIND: &str = "grass";

/// The tag of each tree's sprite, with its id.
pub const TREE_TAG: &str = "tree";

/// The tag of each stump's sprite, with the id of the tree it was.
pub const STUMP_TAG: &str = "stump";

/// The tag of each tree's shadow, with its id, and of each stump's.
pub const TREE_SHADOW_TAG: &str = "tree_shadow";
pub const STUMP_SHADOW_TAG: &str = "stump_shadow";

/// The pixels a chopped tree is moved across while it shakes, a step at a time.
const SHAKE: [i32; 4] = [0, 1, 0, -1];

/// Where a tree's sprite origin, the foot of its trunk, sits in its trunk cell
/// before its nudge: the cell's middle across, and this far down.
pub const ROOT_X: f32 = 4.0;
pub const ROOT_Y: f32 = 6.0;

/// The most a look moves a tree from its root, in pixels each way, and stretches
/// it, in rows each way. Its trunk, 4 pixels wide and 5 tall, stays inside its
/// cell.
pub const MAX_NUDGE: i32 = 1;
pub const MAX_STRETCH: i32 = 2;

/// Shapes of each species' sprite: two from the start and two more for a wood
/// that looks less planted (D51).
pub const SHAPES: u32 = 4;

/// One tree in this many is of the light tone, its needles or leaves a shade up
/// their ramp: frames `SHAPES` on, each shape again (D51).
pub const LIGHT_ONE_IN: u32 = 4;

/// Frames of each species' sprite: each shape, then each shape in the light tone.
pub const LOOKS: u32 = 2 * SHAPES;

/// The frames of each species' sprite (D71): its looks, then each look with
/// the top of its crown a pixel left, then a pixel right, written by
/// `scripts/make_sway.py`.
pub const FRAMES: u32 = 3 * LOOKS;

/// The frame a tree is drawn with: its look's, or leaning in the wind its
/// look's leaning west on screen, which for a flipped tree is the frame leaning
/// right.
pub fn frame(tree: &Tree, lean: bool) -> u32 {
    let looks = if tree.giant { crate::giants::LOOKS } else { LOOKS };
    match (lean, tree.look.flip) {
        (false, _) => tree.look.frame,
        (true, false) => looks + tree.look.frame,
        (true, true) => 2 * looks + tree.look.frame,
    }
}

/// The color of trunk cells in the debug layer.
const TRUNK_COLOR: Color = Color::RED;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Species {
    Pine,
    /// The far bank's wood (D47): heavier, longer and better paid than pine.
    Maple,
    /// The giant oaks of the hills (D87), and no other tree yet: never a
    /// spawn of the map, so not in `ALL`.
    Oak,
}

impl Species {
    /// The species the map's spawns are of, in their order.
    pub const ALL: [Species; 2] = [Species::Pine, Species::Maple];

    /// Every wood the orders board may ask for, in its order: the map's, then
    /// oak, once a quarter from the saw shed reaches stock (D87).
    pub const WOODS: [Species; 3] = [Species::Pine, Species::Maple, Species::Oak];

    /// Its name in the menu's text.
    pub fn name(self) -> &'static str {
        match self {
            Species::Pine => "pine",
            Species::Maple => "maple",
            Species::Oak => "oak",
        }
    }

    /// The name of its spawns in the map.
    pub fn spawn(self) -> &'static str {
        self.name()
    }

    /// The name of its sprite.
    pub fn sprite(self) -> &'static str {
        match self {
            Species::Oak => "giant_oak",
            _ => self.name(),
        }
    }

    /// The name of its stump's sprite.
    pub fn stump_sprite(self) -> &'static str {
        match self {
            Species::Pine => "pine_stump",
            Species::Maple => "maple_stump",
            Species::Oak => "giant_oak_stump",
        }
    }

    /// The name of its shadow's sprite, and its stump's.
    pub fn shadow_sprite(self) -> &'static str {
        match self {
            Species::Pine => "pine_shadow",
            Species::Maple => "maple_shadow",
            Species::Oak => "giant_oak_shadow",
        }
    }

    pub fn stump_shadow_sprite(self) -> &'static str {
        match self {
            Species::Pine => "pine_stump_shadow",
            Species::Maple => "maple_stump_shadow",
            Species::Oak => "giant_oak_stump_shadow",
        }
    }

    /// The shortest and longest its trunks are, in half meters (D19): pine 8 to
    /// 11 m, maple 10 to 14 (D47), and a giant oak 22 to 28 (D87).
    pub fn lengths(self) -> (u32, u32) {
        match self {
            Species::Pine => (16, 22),
            Species::Maple => (20, 28),
            Species::Oak => (44, 56),
        }
    }

    /// The sprites of a lying log of it, its butt, its bark and its crown's tip,
    /// pointing right (`across`) or down.
    pub fn log_sprites(self, across: bool) -> [&'static str; 3] {
        match (self, across) {
            (Species::Pine, true) => ["log_butt_across", "log_across", "log_tip_across"],
            (Species::Pine, false) => ["log_butt_down", "log_down", "log_tip_down"],
            (Species::Maple, true) => ["maple_log_butt_across", "maple_log_across", "maple_log_tip_across"],
            (Species::Maple, false) => ["maple_log_butt_down", "maple_log_down", "maple_log_tip_down"],
            // A giant's log, 2 cells thick: oak lies on the ground only as a
            // giant in D87.
            (Species::Oak, true) => ["oak_log_butt_across", "oak_log_across", "oak_log_tip_across"],
            (Species::Oak, false) => ["oak_log_butt_down", "oak_log_down", "oak_log_tip_down"],
        }
    }

    /// Its bark's colors, light and dark, and its cut wood's, light and dark,
    /// for a log drawn small: on the sled and on the truck's bed.
    pub fn colors(self) -> [Color; 4] {
        let cut = [Color::hex(0xf2c49b), Color::hex(0xa08257)];
        match self {
            Species::Pine => [Color::hex(0x85603f), Color::hex(0x36262a), cut[0], cut[1]],
            Species::Maple => [Color::hex(0x9a9ba3), Color::hex(0x45475a), cut[0], cut[1]],
            Species::Oak => [Color::hex(0x5c3f2f), Color::hex(0x36262a), cut[0], cut[1]],
        }
    }
}

/// Whether spring puts `tree` in blossom: the maples in the light tone (D112).
pub fn in_blossom(tree: &Tree) -> bool {
    tree.species == Species::Maple && tree.look.frame >= SHAPES
}

/// How one tree is drawn apart from its neighbors.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Look {
    /// The frame of its species' sprite: its shape, plus `SHAPES` in the light
    /// tone.
    pub frame: u32,
    pub flip: bool,
    /// Pixels it is moved from its root, across and down.
    pub nudge: (i32, i32),
    /// Rows it is stretched, or squashed when negative.
    pub stretch: i32,
}

impl Look {
    /// The look of a tree whose trunk is in `cell`.
    pub fn of(cell: Cell) -> Look {
        let h = hash(cell.col, cell.row);
        let span = |shift: u32, most: i32| ((h >> shift) % (2 * most as u32 + 1)) as i32 - most;
        Look {
            frame: h % SHAPES + if (h >> 24).is_multiple_of(LIGHT_ONE_IN) { SHAPES } else { 0 },
            flip: (h >> 4) & 1 == 1,
            nudge: (span(8, MAX_NUDGE), span(12, MAX_NUDGE)),
            stretch: span(16, MAX_STRETCH),
        }
    }
}

/// A well-mixed 32-bit hash of a cell.
pub(crate) fn hash(col: u32, row: u32) -> u32 {
    let mut h = col.wrapping_mul(0x9e37_79b1) ^ row.wrapping_mul(0x85eb_ca77);
    h ^= h >> 15;
    h = h.wrapping_mul(0x2c1b_3c6d);
    h ^= h >> 12;
    h = h.wrapping_mul(0x297a_2d39);
    h ^ (h >> 15)
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Tree {
    pub id: u32,
    pub species: Species,
    /// The map cell its trunk stands on, of the kind `trunk`.
    pub trunk: Cell,
    pub look: Look,
    /// The chops of the axe it has taken.
    pub chops: u32,
    /// Steps it has left to shake from the last chop, or 0.
    pub shake: u32,
    /// Whether it is a giant oak (D87): its trunk on 2 by 2 map cells from
    /// `trunk`, its top-left, one in each of the 2 by 2 tree cells it owns.
    #[serde(default)]
    pub giant: bool,
}

impl Tree {
    /// The cell of the tree grid that holds its trunk's top-left.
    pub fn grid_cell(&self) -> (u32, u32) {
        tree_cell(self.trunk)
    }

    /// The map cells its trunk stands on: one, or a giant's four.
    pub fn trunk_cells(&self) -> impl Iterator<Item = Cell> + use<> {
        let Cell { col, row } = self.trunk;
        let cells = if self.giant { 4 } else { 1 };
        (0..cells).map(move |nth| Cell::new(col + nth % 2, row + nth / 2))
    }

    /// Whether its trunk stands on `cell`.
    pub fn stands_on(&self, cell: Cell) -> bool {
        self.trunk_cells().any(|trunk| trunk == cell)
    }

    /// Whether it owns the tree cell `grid`.
    pub fn owns(&self, grid: (u32, u32)) -> bool {
        self.trunk_cells().any(|cell| tree_cell(cell) == grid)
    }

    /// How many map cells across its log lies: a giant's 2 (D87), every
    /// other tree's 1.
    pub fn girth(&self) -> u32 {
        if self.giant { 2 } else { 1 }
    }

    /// The map cell whose edge the line of its log starts at, falling
    /// `toward`: its trunk's, or for a giant the one of its four on that side
    /// and nearest the top-left, whose log lies `girth` cells across from it.
    pub fn base(&self, toward: Facing) -> Cell {
        let Cell { col, row } = self.trunk;
        match (self.giant, toward) {
            (true, Facing::Right) => Cell::new(col + 1, row),
            (true, Facing::Down) => Cell::new(col, row + 1),
            _ => self.trunk,
        }
    }

    /// The length of its trunk once felled, in half meters: one of its species'
    /// lengths, by a hash of its cell.
    pub fn length(&self) -> u32 {
        let (shortest, longest) = self.species.lengths();
        shortest + (hash(self.trunk.col, self.trunk.row) >> 20) % (longest - shortest + 1)
    }
}

/// What a felled tree leaves in its cell: decoration, never solid (D8). It keeps
/// the tree's id, species and look.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Stump {
    /// The id of the tree it was.
    pub id: u32,
    pub species: Species,
    /// The map cell the tree's trunk stood on.
    pub cell: Cell,
    pub look: Look,
    /// The bites of the stump grinder it has taken (D49).
    #[serde(default)]
    pub ground: u32,
    /// Whether it is a giant's, on the 2 by 2 map cells from `cell` (D87).
    #[serde(default)]
    pub giant: bool,
}

impl Stump {
    pub fn of(tree: &Tree) -> Stump {
        Stump {
            id: tree.id,
            species: tree.species,
            cell: tree.trunk,
            look: tree.look,
            ground: 0,
            giant: tree.giant,
        }
    }

    /// Whether it stands in the tree cell `grid`: a giant's in each of its
    /// 2 by 2.
    pub fn owns(&self, grid: (u32, u32)) -> bool {
        let Cell { col, row } = self.cell;
        let reach = if self.giant { 1 } else { 0 };
        (0..=reach).any(|down| (0..=reach).any(|across| tree_cell(Cell::new(col + across, row + down)) == grid))
    }
}

/// The cell of the tree grid that holds map cell `cell`.
pub fn tree_cell(cell: Cell) -> (u32, u32) {
    (cell.col / TREE_CELL, cell.row / TREE_CELL)
}

/// The trees at the start: one at each of the map's spawns of each species, in
/// reading order over the map's rows, whatever their species.
pub fn from_map(map: &Map, ids: &mut Ids) -> Vec<Tree> {
    let mut trunks: Vec<(Cell, Species)> = (Species::ALL.into_iter())
        .flat_map(|species| map.spawns_of(species.spawn()).map(move |trunk| (trunk, species)))
        .collect();
    trunks.sort_by_key(|(trunk, _)| (trunk.row, trunk.col));
    (trunks.into_iter())
        .map(|(trunk, species)| Tree {
            id: ids.next_id(),
            species,
            trunk,
            look: Look::of(trunk),
            chops: 0,
            shake: 0,
            giant: false,
        })
        .collect()
}

/// Where the tree's sprite origin goes: the foot of its trunk.
pub fn root(map: &Map, tree: &Tree) -> Vec2 {
    if tree.giant {
        return crate::giants::root_in(map, tree.trunk, tree.look);
    }
    root_in(map, tree.trunk, tree.look)
}

/// Where the stump's sprite origin goes: where its tree's root was.
pub fn stump_root(map: &Map, stump: &Stump) -> Vec2 {
    if stump.giant {
        return crate::giants::root_in(map, stump.cell, stump.look);
    }
    root_in(map, stump.cell, stump.look)
}

/// Where a sprite origin with `look` goes in map cell `cell`.
pub fn root_in(map: &Map, cell: Cell, look: Look) -> Vec2 {
    let rect = map.cell_rect(cell);
    vec2(
        rect.x + ROOT_X + look.nudge.0 as f32,
        rect.y + ROOT_Y + look.nudge.1 as f32,
    )
}

/// Each tree shakes a step less.
pub fn step(trees: &mut [Tree]) {
    for tree in trees {
        tree.shake = tree.shake.saturating_sub(1);
    }
}

/// Whether the tree's canopy hides `point`: for a pine, whether it is inside the
/// triangle of needles from the tip, a pixel either side of the trunk's line,
/// down to the lowest tier, 8 either side; for a maple, inside the oval of its
/// crown, 8 either side of the trunk's line.
pub fn hides(map: &Map, tree: &Tree, point: Vec2) -> bool {
    if tree.giant {
        return crate::giants::hides(map, tree, point);
    }
    let foot = root(map, tree);
    let top = foot.y - 27.0 - tree.look.stretch as f32;
    match tree.species {
        Species::Pine => {
            let bottom = foot.y - 5.0;
            if point.y < top || point.y > bottom {
                return false;
            }
            let half = 1.0 + 7.0 * (point.y - top) / (bottom - top);
            (point.x - foot.x).abs() <= half
        }
        Species::Maple | Species::Oak => {
            let bottom = foot.y - 8.0;
            let (middle, tall) = ((top + bottom) / 2.0, (bottom - top) / 2.0);
            let (dx, dy) = ((point.x - foot.x) / 8.0, (point.y - middle) / tall);
            dx * dx + dy * dy <= 1.0
        }
    }
}

/// Whether a tree rooted at `root` may show in `view`: its sprite, at its widest
/// and tallest, overlaps it.
pub fn may_show(root: Vec2, view: Rect) -> bool {
    Rect::new(root.x - 10.0, root.y - 32.0, 20.0, 36.0).overlaps(view)
}

/// Whether `tree`, rooted at `root`, may show in `view`: a giant's sprite is
/// larger (D87).
pub fn tree_may_show(tree: &Tree, root: Vec2, view: Rect) -> bool {
    if tree.giant { crate::giants::may_show(root, view) } else { may_show(root, view) }
}

/// A tree, shaken by a blow, or leaning west in the wind (D71): its lean frame,
/// the top of its crown a pixel west, a flipped tree's frame leaning east
/// before it is flipped.
pub fn draw(tree: &Tree, map: &Map, lean: bool, season: crate::seasons::Season, d: &mut DrawList) {
    let shake = SHAKE[tree.shake as usize % SHAKE.len()] as f32;
    d.sprite(crate::seasons::tree_sprite(tree.species, season), root(map, tree) + vec2(shake, 0.0))
        .frame(frame(tree, lean))
        .stretch(0, tree.look.stretch)
        .flip_x(tree.look.flip)
        .tag(TREE_TAG, tree.id);
}

/// The shadows of the trees and stumps in `view`, round their feet, never
/// flipped or shaken, since the light stays where it is (D20): drawn with the
/// other shadows, darker over the ground (A100).
pub fn draw_shadows(trees: &[Tree], stumps: &[Stump], map: &Map, view: Rect, d: &mut DrawList) {
    for tree in trees {
        let root = root(map, tree);
        if shadow_may_show(root, view) || tree.giant && crate::giants::shadow_may_show(root, view) {
            d.sprite(tree.species.shadow_sprite(), root)
                .blend(Blend::Darker)
                .tag(TREE_SHADOW_TAG, tree.id);
        }
    }
    for stump in stumps {
        let root = stump_root(map, stump);
        if shadow_may_show(root, view) || stump.giant && crate::giants::shadow_may_show(root, view) {
            d.sprite(stump.species.stump_shadow_sprite(), root)
                .blend(Blend::Darker)
                .tag(STUMP_SHADOW_TAG, stump.id);
        }
    }
}

/// Whether a shadow round a foot at `root` may fall in `view`: it reaches 5
/// pixels left of the foot, 11 right and 3 above and below.
pub fn shadow_may_show(root: Vec2, view: Rect) -> bool {
    Rect::new(root.x - 6.0, root.y - 4.0, 18.0, 8.0).overlaps(view)
}

pub fn draw_stump(stump: &Stump, map: &Map, d: &mut DrawList) {
    d.sprite(stump.species.stump_sprite(), stump_root(map, stump))
        .flip_x(stump.look.flip)
        .tag(STUMP_TAG, stump.id);
}

/// The trunk cells in `view`, outlined in the debug layer.
pub fn draw_debug(trees: &[Tree], map: &Map, view: Rect, d: &mut DrawList) {
    for cell in trees.iter().flat_map(Tree::trunk_cells) {
        let cell = map.cell_rect(cell);
        if cell.overlaps(view) {
            d.debug().rect_outline(cell, TRUNK_COLOR);
        }
    }
}

/// No stump is on a solid cell, a standing tree's among them.
pub fn check_stumps(stumps: &[Stump], map: &Map) -> Result<(), String> {
    match stumps.iter().find(|stump| map.is_solid(stump.cell)) {
        Some(stump) => Err(format!(
            "the stump of tree {} is on cell {}, which is solid {:?}",
            stump.id,
            stump.cell,
            map.kind(stump.cell)
        )),
        None => Ok(()),
    }
}

/// Each tree stands on a trunk cell, no two share a cell of the tree grid, and
/// every trunk cell has its tree.
pub fn check(trees: &[Tree], map: &Map) -> Result<(), String> {
    // The tree grid's owners, a slot each: a list, not a map, as the grid is
    // dense and this runs every step a test checks.
    let across = map.width().div_ceil(TREE_CELL);
    let mut owners: Vec<Option<u32>> = vec![None; (across * map.height().div_ceil(TREE_CELL)) as usize];
    let mut cells = 0;
    for tree in trees {
        for trunk in tree.trunk_cells() {
            cells += 1;
            if map.kind(trunk) != Some(TRUNK_KIND) {
                return Err(format!(
                    "tree {} stands on cell {trunk}, which is {:?}, not a trunk",
                    tree.id,
                    map.kind(trunk)
                ));
            }
            let (col, row) = tree_cell(trunk);
            let Some(slot) = owners.get_mut((row * across + col) as usize) else {
                return Err(format!("tree {} is off the map's tree grid at ({col}, {row})", tree.id));
            };
            if let Some(other) = slot.replace(tree.id) {
                return Err(format!(
                    "trees {other} and {} share the tree cell ({col}, {row})",
                    tree.id
                ));
            }
        }
    }
    let trunks = count_kind(map, TRUNK_KIND);
    if trunks != cells {
        return Err(format!(
            "the map has {trunks} trunk cells and the {} trees stand on {cells}",
            trees.len()
        ));
    }
    Ok(())
}

/// How many cells of the map are of `kind`, counted in its rows, which hold each
/// cell as its kind's key: a search of the text for the key, which steps over what
/// is not it many cells at a time. The checks count kinds after every step of a
/// test, and a look at each cell in turn was most of what the tests took.
pub fn count_kind(map: &Map, kind: &str) -> usize {
    let Some(key) = map.kinds().iter().find(|known| known.name == kind).map(|known| known.key) else {
        return 0;
    };
    map.rows().iter().map(|row| row.matches(key).count()).sum()
}
