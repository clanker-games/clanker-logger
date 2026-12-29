//! The giant oaks of the hills (D87): 24 trees, the oldest on the map, each
//! on 2 by 2 tree cells, 4 by 4 map cells, its trunk on the middle 2 by 2 of
//! them. They stand from the first morning at sites listed here, not drawn in
//! the map, so no other tree is renumbered: the old oaks under a site are taken
//! out as if felled, with every other tree's id kept, as the log deck's and
//! the mill's yard take theirs (D74, D77). Once felled a giant is gone, but for one
//! grown from an acorn in its place.
//!
//! The chainsaw alone fells one, in `[giant] chops` strokes, onto a fall 2
//! cells wide (`felling`), and its log lies 2 cells wide (`wood`'s girth).
//! Nothing that moves a log or cuts one takes it: each refuses it out loud
//! with a `Refusal`, until the jinker and the saw shed come (M17b, M17c).

use std::collections::BTreeSet;

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::planting::SAPLING_KIND;
use crate::trees::{self, GROUND_KIND, TRUNK_KIND};
use crate::{Item, Look, Species, Tree, World};

/// The top-left map cell of each site's 4 by 4 cells, on an even tree cell, in
/// the open stands of the hills' north half (D40): each has a clear fall of
/// 14 cells by 2 at least two ways from the start, with every other giant
/// standing, and none is nearer another than 10 cells. Picked from the map's
/// 115 such spots, those nearest the hill road's loop first.
pub const SITES: [(u32, u32); 24] = [
    (252, 4),
    (272, 4),
    (216, 8),
    (252, 16),
    (276, 16),
    (264, 20),
    (204, 24),
    (220, 24),
    (288, 24),
    (244, 40),
    (260, 40),
    (292, 40),
    (204, 44),
    (272, 48),
    (248, 52),
    (288, 52),
    (208, 56),
    (260, 56),
    (228, 64),
    (276, 64),
    (296, 64),
    (200, 68),
    (216, 68),
    (264, 68),
];

/// A site is this many map cells on a side.
pub const SIDE: u32 = 4;

/// Shapes of the giant's sprite, and its looks: each shape, then each in the
/// light tone (D51). Its frames are these, then each leaning (D71).
pub const SHAPES: u32 = 2;
pub const LOOKS: u32 = 2 * SHAPES;

/// Where a giant's sprite origin, the foot of its trunk, sits from the top-left
/// of its 2 by 2 trunk cells: the middle across, and this far down.
pub const ROOT_X: f32 = 8.0;
pub const ROOT_Y: f32 = 14.0;

/// The crown's oval over the foot: its middle this far up, and its half width
/// and half height.
const CROWN_UP: f32 = 33.0;
const CROWN_HALF_W: f32 = 16.0;
const CROWN_HALF_H: f32 = 17.0;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GiantTuning {
    /// Chops that fell a giant, a stroke of the chainsaw each: 48 strokes of
    /// its 10 steps is 8 s held.
    pub chops: u32,
}

/// Why a giant, or its log, was refused (D87), each said out loud with the
/// hint bar's words.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Refusal {
    /// Felled with a tool less than the chainsaw.
    Chainsaw,
    /// Felled with the tractor's felling head (D56).
    Grip,
    /// Lifted, loaded on the sled, winched onto the trailer or gripped.
    Jinker,
    /// Cut, on foot or with the processor (D60).
    Shed,
}

impl Refusal {
    pub fn hint(self) -> &'static str {
        match self {
            Refusal::Chainsaw => "needs the chainsaw",
            Refusal::Grip => "too big to grip",
            Refusal::Jinker => "needs the jinker",
            Refusal::Shed => "too thick: saw shed",
        }
    }

    /// The hint with where to buy what it asks for, while that is not owned
    /// (D89): "needs the jinker (GARAGE)", the shopfront's sign as the town
    /// shows it, or "needs saw shed (warehouse)".
    pub fn hint_in(self, world: &World) -> String {
        // The saw shed's says what is missing, not why, to fit beside the
        // tractor's "X get out".
        let (item, needs) = match self {
            Refusal::Chainsaw => (Item::Chainsaw, self.hint()),
            Refusal::Jinker => (Item::Jinker, self.hint()),
            Refusal::Shed => (Item::Shed, "needs saw shed"),
            Refusal::Grip => return self.hint().to_string(),
        };
        match item.store() {
            Some(store) if !crate::shop::owned(world, item) => format!("{needs} ({})", store.sign()),
            _ => self.hint().to_string(),
        }
    }
}

/// The trunk cell, its top-left, of the giant at site `site`.
pub fn trunk_of(site: (u32, u32)) -> Cell {
    Cell::new(site.0 + 1, site.1 + 1)
}

/// The site whose 4 by 4 cells hold `cell`, if any (D87).
pub fn site_at(cell: Cell) -> Option<(u32, u32)> {
    SITES.iter().copied().find(|&(col, row)| {
        (col..col + SIDE).contains(&cell.col) && (row..row + SIDE).contains(&cell.row)
    })
}

/// The map cells of site `site`, 4 by 4.
pub fn site_cells(site: (u32, u32)) -> Vec<Cell> {
    (0..SIDE).flat_map(|row| (0..SIDE).map(move |col| Cell::new(site.0 + col, site.1 + row))).collect()
}

/// The look of a giant whose trunk's top-left is `cell`: one of its shapes,
/// in the light tone one in `LIGHT_ONE_IN`, flipped, nudged and stretched by a
/// hash of its cell, as every tree's is.
pub fn look(cell: Cell) -> Look {
    let pine = Look::of(cell);
    let h = trees::hash(cell.col, cell.row);
    let light = (h >> 24).is_multiple_of(trees::LIGHT_ONE_IN);
    Look {
        frame: h % SHAPES + if light { SHAPES } else { 0 },
        ..pine
    }
}

/// The giant at site `site`, with id `id`.
pub fn giant(site: (u32, u32), id: u32) -> Tree {
    let trunk = trunk_of(site);
    Tree {
        id,
        species: Species::Oak,
        trunk,
        look: look(trunk),
        chops: 0,
        shake: 0,
        giant: true,
    }
}

/// Stands the giants at their sites: `kept`, a save's, gives each site's id,
/// or None where it was felled; without it each stands with a fresh id, in
/// the sites' order. The old trees under a site are taken out, and where one
/// stands its stumps and saplings too, a sapling back in hand. A site with a
/// log lying on its trunk's cells, which only a save made before the giants
/// can have, stays empty.
pub fn stand(world: &mut World, kept: Option<&[Option<u32>]>) {
    for (index, &site) in SITES.iter().enumerate() {
        let cells: BTreeSet<Cell> = site_cells(site).into_iter().collect();
        let under: Vec<Cell> = (world.trees.iter())
            .filter(|tree| !tree.giant && cells.contains(&tree.trunk))
            .map(|tree| tree.trunk)
            .collect();
        world.trees.retain(|tree| tree.giant || !cells.contains(&tree.trunk));
        for cell in under {
            world.map.set(cell, GROUND_KIND);
        }
        let id = match kept {
            Some(kept) => match kept.get(index) {
                Some(&id) => id,
                None => Some(world.ids.next_id()),
            },
            None => Some(world.ids.next_id()),
        };
        let Some(id) = id else { continue };
        let tree = giant(site, id);
        let trunk: Vec<Cell> = tree.trunk_cells().collect();
        let lying = (world.trunks.iter()).any(|log| log.cells(&world.map).iter().any(|cell| trunk.contains(cell)));
        if lying {
            continue;
        }
        world.stumps.retain(|stump| !cells.contains(&stump.cell));
        let (out, kept_young): (Vec<_>, Vec<_>) =
            world.planted.drain(..).partition(|young| young.cells().iter().any(|cell| cells.contains(cell)));
        world.planted = kept_young;
        for young in &out {
            crate::planting::back_in_hand(world, young);
        }
        for &cell in &cells {
            if [TRUNK_KIND, SAPLING_KIND].contains(&world.map.kind(cell).unwrap_or(GROUND_KIND)) {
                world.map.set(cell, GROUND_KIND);
            }
        }
        for cell in trunk {
            world.map.set(cell, TRUNK_KIND);
        }
        world.trees.push(tree);
    }
}

/// Whether any giant stands, one of the first 24 or one grown since. While
/// none does the farm sells acorns, so oak can always be grown again (D117).
pub fn any_standing(world: &World) -> bool {
    world.trees.iter().any(|tree| tree.giant)
}

/// The site of `tree`, if it is a giant standing at one.
pub fn site_of(tree: &Tree) -> Option<usize> {
    if !tree.giant {
        return None;
    }
    SITES.iter().position(|&site| trunk_of(site) == tree.trunk)
}

/// Each site's giant as a save keeps it: its id if it stands, None if felled.
pub fn kept(world: &World) -> Vec<Option<u32>> {
    SITES
        .iter()
        .map(|&site| {
            let trunk = trunk_of(site);
            (world.trees.iter()).find(|tree| tree.giant && tree.trunk == trunk).map(|tree| tree.id)
        })
        .collect()
}

/// Where a giant's sprite origin goes: the foot of its trunk, in the middle
/// of its 2 by 2 trunk cells from `trunk`, nudged by its look.
pub fn root_in(map: &Map, trunk: Cell, look: Look) -> Vec2 {
    let rect = map.cell_rect(trunk);
    vec2(rect.x + ROOT_X + look.nudge.0 as f32, rect.y + ROOT_Y + look.nudge.1 as f32)
}

/// Whether the giant's crown hides `point`: inside the oval of its crown.
pub fn hides(map: &Map, tree: &Tree, point: Vec2) -> bool {
    let foot = trees::root(map, tree);
    let middle = vec2(foot.x, foot.y - CROWN_UP - tree.look.stretch as f32 / 2.0);
    let (dx, dy) = ((point.x - middle.x) / CROWN_HALF_W, (point.y - middle.y) / CROWN_HALF_H);
    dx * dx + dy * dy <= 1.0
}

/// Whether a giant rooted at `root` may show in `view`: its sprite, at its
/// widest and tallest, overlaps it.
pub fn may_show(root: Vec2, view: Rect) -> bool {
    Rect::new(root.x - 20.0, root.y - 58.0, 40.0, 62.0).overlaps(view)
}

/// Whether a giant's shadow round a foot at `root` may fall in `view`.
pub fn shadow_may_show(root: Vec2, view: Rect) -> bool {
    Rect::new(root.x - 13.0, root.y - 7.0, 40.0, 14.0).overlaps(view)
}

/// Every giant stands at its site, on its own cells.
pub fn check(trees: &[Tree]) -> Result<(), String> {
    match (trees.iter()).find(|tree| tree.giant && site_of(tree).is_none()) {
        Some(tree) => Err(format!("giant {} stands at {}, which is no site", tree.id, tree.trunk)),
        None => Ok(()),
    }
}
