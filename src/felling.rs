//! Felling (D17, D18). Facing a tree in reach, `a` swings the axe, or cuts with
//! the chainsaw once it is owned (D34): each stroke bites once, and holding `a`
//! keeps on. A tree takes the tuning's `chops`, and on the last it falls the
//! way the logger faces, onto the cells the ghost showed, leaving its stump.
//!
//! The ghost is the trunk's box on the ground, shown whenever a tree is in reach.
//! It is red when the fall is blocked: by a cell off the map, a solid cell (a
//! standing tree, a building, water), the rail line, another trunk, the logger,
//! the cow and its sled, the truck, or the tractor and its trailer.
//! Then the last chop is refused; the chops before it still land.
//!
//! The stroke under way goes on here whatever it is at: a tree, a sapling
//! chopped out with the felling tool, or a stump ground away with the grinder
//! (D49). A sapling or a stump is started on a fresh press of `a`, and a held
//! `a` keeps on at the same one, so a press that planted it, or held past
//! one cleared, never goes on to the next.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::trees::{GROUND_KIND, Stump, TRUNK_KIND};
use crate::wood::{self, RAIL_KINDS, Trunk};
use crate::{Event, Facing, Player, Tree, World};
use crate::player::{Aim, BODY_H, BODY_W, Chop};
use crate::tools::{self, Job, Tool};

/// How far in front of the logger's feet a trunk is in reach, in pixels.
pub const REACH: i32 = 3;

/// The tag of the ghost.
pub const GHOST_TAG: &str = "ghost";

/// The ghost's outline: cream when the way is clear, barn red when blocked.
pub const CLEAR_COLOR: Color = Color::hex(0xf2efe0);
pub const BLOCKED_COLOR: Color = Color::hex(0xd4594a);

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FellingTuning {
    /// Chops that fell a pine, a stroke of the tool each; how fast a stroke is
    /// is the tool's (`ToolsTuning`).
    pub chops: u32,
    /// Steps a tree shakes after a chop.
    pub shake_steps: u32,
    /// Chops that clear a sapling (D49).
    pub sapling_chops: u32,
    /// Bites of the stump grinder that clear a stump (D49).
    pub stump_bites: u32,
}

/// What stops a tree falling one way.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(tag = "by", rename_all = "snake_case")]
pub enum Blocker {
    /// The trunk would reach past the map's edge.
    Edge,
    /// A solid cell: a standing tree, a building or water.
    Solid { cell: Cell },
    /// The rail line, its rails or its ballast.
    Rail { cell: Cell },
    /// Another felled trunk.
    Trunk { cell: Cell, trunk: u32 },
    /// The logger's own body.
    Logger { cell: Cell },
    /// The cow or its sled.
    Cow { cell: Cell },
    /// The truck (D39).
    Truck { cell: Cell },
    /// The tractor (D56).
    Tractor { cell: Cell },
    /// The tractor's trailer (D58).
    Trailer { cell: Cell },
}

/// Where a tree would fall one way: the box the trunk would lie in, its cells,
/// and what blocks it, if anything.
#[derive(Clone, Debug, PartialEq)]
pub struct Preview {
    pub tree: u32,
    pub toward: Facing,
    pub rect: Rect,
    pub cells: Vec<Cell>,
    pub blocked: Option<Blocker>,
}

/// Where `tree` would fall `toward`, and whether it may.
pub fn preview(
    tree: &Tree,
    toward: Facing,
    map: &Map,
    trunks: &[Trunk],
    player: &Player,
) -> Preview {
    let (length, base, girth) = (tree.length(), tree.base(toward), tree.girth());
    let cells = wood::wide_cells(map, base, toward, 0, length, girth);
    let count = girth * wood::cell_count(map, toward, length);
    let blocked = blocker(map, &cells, count, trunks, Some(player.body.rect()));
    Preview {
        tree: tree.id,
        toward,
        rect: wood::widen(map, wood::footprint(map, base, toward, length), toward, girth),
        cells,
        blocked,
    }
}

/// What blocks a trunk from lying on `cells`, which would be `count` were none
/// off the map: the map's edge, a solid cell, the rail line, another trunk, or
/// `body`, the logger's, if given. The first in the order of `cells`.
pub fn blocker(
    map: &Map,
    cells: &[Cell],
    count: u32,
    trunks: &[Trunk],
    body: Option<Rect>,
) -> Option<Blocker> {
    if cells.len() as u32 != count {
        return Some(Blocker::Edge);
    }
    let lying: Vec<(u32, Vec<Cell>)> = (trunks.iter())
        .map(|trunk| (trunk.id, trunk.cells(map)))
        .collect();
    cells.iter().find_map(|&cell| match map.kind(cell) {
        None => Some(Blocker::Edge),
        Some(_) if map.is_solid(cell) => Some(Blocker::Solid { cell }),
        // The river's ways over stay clear (D47): a trunk in the ford or on the
        // bridge is blocked as one on the water.
        Some(kind) if [crate::river::FORD_KIND, crate::river::BRIDGE_KIND].contains(&kind) => {
            Some(Blocker::Solid { cell })
        }
        Some(kind) if RAIL_KINDS.contains(&kind) => Some(Blocker::Rail { cell }),
        Some(_) => (lying.iter())
            .find(|(_, on)| on.contains(&cell))
            .map(|(trunk, _)| Blocker::Trunk { cell, trunk: *trunk })
            .or_else(|| {
                body.filter(|body| map.cell_rect(cell).overlaps(*body))
                    .map(|_| Blocker::Logger { cell })
            }),
    })
}

/// The box in front of the logger's feet the way they face, `REACH` deep.
pub fn reach(player: &Player) -> Rect {
    reach_to(player, REACH)
}

/// The box in front of the logger's feet the way they face, `depth` deep.
pub fn reach_to(player: &Player, depth: i32) -> Rect {
    let body = player.body;
    let (x, y) = (body.x as f32, body.y as f32);
    let (w, h, r) = (BODY_W as f32, BODY_H as f32, depth as f32);
    match player.facing {
        Facing::Up => Rect::new(x, y - r, w, r),
        Facing::Down => Rect::new(x, y + h, w, r),
        Facing::Left => Rect::new(x - r, y, r, h),
        Facing::Right => Rect::new(x + w, y, r, h),
    }
}

/// The index of the standing tree in reach, if any: of the trunk cells in front
/// of the logger, the one nearest the middle of their feet across the way they
/// face, ties to the first in reading order.
pub fn target(player: &Player, map: &Map, trees: &[Tree]) -> Option<usize> {
    let cell = nearest_in_reach(player, map, |kind| kind == TRUNK_KIND)?;
    trees.iter().position(|tree| tree.stands_on(cell))
}

/// Of the cells in reach in front of the logger whose kind `wanted` takes, the
/// one nearest the middle of their feet across the way they face, ties to the
/// first in reading order.
pub fn nearest_in_reach(player: &Player, map: &Map, wanted: impl Fn(&str) -> bool) -> Option<Cell> {
    nearest_in(map, reach(player), player.body.center(), player.facing, wanted)
}

/// Of the cells in `reach` whose kind `wanted` takes, the one nearest `middle`
/// across `facing`, ties to the first in reading order: the logger's reach, or
/// the tractor's head's (D56).
pub fn nearest_in(map: &Map, reach: Rect, middle: Vec2, facing: Facing, wanted: impl Fn(&str) -> bool) -> Option<Cell> {
    let across = |cell: Cell| {
        let center = map.cell_rect(cell).center();
        if facing.is_across() {
            (center.y - middle.y).abs()
        } else {
            (center.x - middle.x).abs()
        }
    };
    let mut best: Option<(f32, Cell)> = None;
    for (cell, kind) in map.cells_in(reach) {
        if wanted(kind) && best.is_none_or(|(off, _)| across(cell) < off) {
            best = Some((across(cell), cell));
        }
    }
    best.map(|(_, cell)| cell)
}

/// Whether something the logger stands at has a fresh `a`, empty hands, before
/// what lies on the ground ahead and an open gate farther off (D120): a tree, a
/// piece, a decoration, a vehicle, the cow, a kiln, a sign, the cabin's door or
/// a menu's zone. One that would only refuse has it too, and says why.
pub fn wanted(world: &World) -> bool {
    target(&world.player, &world.map, &world.trees).is_some()
        || crate::haul::piece_at_hand(world).is_some()
        || crate::decor::first(world).is_some()
        || crate::truck::can_board(world)
        || crate::truck::can_take(world)
        || crate::tractor::can_board(world)
        || crate::mower::can_board(world)
        || crate::mower::can_push(world)
        || crate::cow::offer(world).is_some()
        || crate::kiln::offer(world).is_some()
        || crate::river::offer(world).is_some()
        || crate::station::offer(world).is_some()
        || crate::mill::offer(world).is_some()
        || crate::cabin::at_door(world)
        || crate::menu::can_open(world)
}

/// Whether `a` is free for a sapling, a stump or planting (D31, D49): empty
/// hands, on foot, no menu, cut mode or press under way, nothing at hand that
/// takes `a` first (`wanted`) and no open gate in reach (D120).
pub fn hands_free(world: &World) -> bool {
    world.menu.is_none()
        && world.carry.is_none()
        && world.cut.is_none()
        && world.press.is_none()
        && world.yard.press.is_none()
        && !crate::truck::riding(world)
        && crate::gate::faced_open(world).is_none()
        && !wanted(world)
}

/// The chops that fell `tree`: a giant's own (D87), every other tree's the
/// tuning's.
pub fn chops(world: &World, tree: &Tree) -> u32 {
    if tree.giant { world.tuning.giant.chops } else { world.tuning.felling.chops }
}

/// Why `tool`, the best owned for felling, may not fell `tree`: only the
/// chainsaw fells a giant (D87).
pub fn refusal(tree: &Tree, tool: Tool) -> Option<crate::giants::Refusal> {
    (tree.giant && tool != Tool::Chainsaw).then_some(crate::giants::Refusal::Chainsaw)
}

/// The job a stroke at `aim` does.
pub fn job(aim: Aim) -> Job {
    match aim {
        Aim::Mark => Job::Cut,
        Aim::Stump(_) => Job::Grind,
        Aim::Tree(_) | Aim::Sapling(_) => Job::Fell,
    }
}

/// Where `tree` would fall `toward` in `world`: its `preview`, which the cow
/// and its sled block too, and the truck.
pub fn fall(world: &World, tree: &Tree, toward: Facing) -> Preview {
    let mut fall = preview(tree, toward, &world.map, &world.trunks, &world.player);
    if fall.blocked.is_none() {
        fall.blocked = (crate::cow::in_the_way(world, &fall.cells).map(|cell| Blocker::Cow { cell }))
            .or_else(|| crate::truck::in_the_way(world, &fall.cells).map(|cell| Blocker::Truck { cell }))
            .or_else(|| crate::truck_trailer::in_the_way(world, &fall.cells).map(|cell| Blocker::Truck { cell }))
            .or_else(|| crate::tractor::in_the_way(world, &fall.cells).map(|cell| Blocker::Tractor { cell }))
            .or_else(|| crate::trailer::in_the_way(world, &fall.cells).map(|cell| Blocker::Trailer { cell }))
            .or_else(|| crate::jinker::in_the_way(world, &fall.cells).map(|cell| Blocker::Trailer { cell }))
            .or_else(|| crate::mower::in_the_way(world, &fall.cells).map(|cell| Blocker::Tractor { cell }));
    }
    fall
}

/// The preview of the tree in reach, the way the logger faces; in the
/// tractor, of the tree in its head's reach, the way it faces (D56).
pub fn ghost(world: &World) -> Option<Preview> {
    if crate::tractor::driving(world) {
        return crate::tractor::ghost(world);
    }
    if crate::truck::driving(world) {
        return None;
    }
    let index = target(&world.player, &world.map, &world.trees)?;
    Some(fall(world, &world.trees[index], world.player.facing))
}

/// One step of felling: the stroke under way goes on, its bite lands on its
/// strike step, and a held `a` facing a tree starts the next, with the best
/// tool owned for felling; facing a sapling or a stump, a fresh press starts
/// one and a held `a` keeps on at it (D49). Returns whether the logger is at
/// work with a tool, and so stands still, this step.
pub fn step(world: &mut World, input: &Input, events: &mut Vec<Event>) -> bool {
    let tuning = world.tuning.felling.clone();
    let mut last = None;
    if let Some(chop) = world.player.chop.as_mut() {
        let stroke = world.tuning.tools.stroke(chop.tool, job(chop.at));
        let (tool, at) = (chop.tool, chop.at);
        chop.step += 1;
        if chop.step == stroke.strike {
            chop.struck = true;
            match at {
                Aim::Tree(tree) => strike(world, tree, tool, &tuning, events),
                Aim::Sapling(id) => crate::planting::chop(world, id, tool, events),
                Aim::Stump(id) => crate::grinding::bite(world, id, events),
                Aim::Mark => {}
            }
        }
        let chop = world.player.chop.as_mut().expect("the stroke goes on");
        if chop.step < stroke.steps.max(1) {
            return true;
        }
        world.player.chop = None;
        last = Some(at);
    }
    if !input.a {
        return false;
    }
    let Some(index) = target(&world.player, &world.map, &world.trees) else {
        let fresh = input.newly_pressed(&world.prev_input).a;
        let aim = (crate::planting::chop_target(world).map(Aim::Sapling))
            .or_else(|| crate::grinding::target(world).map(Aim::Stump))
            .filter(|&aim| fresh || last == Some(aim));
        let Some(aim) = aim else { return false };
        world.player.chop = Some(Chop {
            tool: tools::best(world, job(aim)),
            at: aim,
            step: 0,
            struck: false,
        });
        world.player.walk = 0;
        world.player.idle = 0;
        return true;
    };
    let tree = &world.trees[index];
    let tool = tools::best(world, Job::Fell);
    if let Some(why) = refusal(tree, tool) {
        if input.newly_pressed(&world.prev_input).a {
            events.push(Event::GiantRefused { id: tree.id, why });
        }
        return false;
    }
    if tree.chops + 1 >= chops(world, tree) && fall(world, tree, world.player.facing).blocked.is_some() {
        if input.newly_pressed(&world.prev_input).a {
            events.push(Event::FellRefused { tree: tree.id, toward: world.player.facing });
        }
        return false;
    }
    world.player.chop = Some(Chop {
        tool,
        at: Aim::Tree(tree.id),
        step: 0,
        struck: false,
    });
    world.player.walk = 0;
    world.player.idle = 0;
    true
}

/// `tool` bites tree `id`: a chop, and on the last the fall, unless the way it
/// would fall has been blocked since the stroke began.
fn strike(
    world: &mut World,
    id: u32,
    tool: Tool,
    tuning: &FellingTuning,
    events: &mut Vec<Event>,
) {
    let Some(index) = world.trees.iter().position(|tree| tree.id == id) else {
        return;
    };
    let toward = world.player.facing;
    let tree = &world.trees[index];
    let needed = chops(world, tree);
    if tree.chops + 1 >= needed && fall(world, tree, toward).blocked.is_some() {
        events.push(Event::FellRefused { tree: id, toward });
        return;
    }
    let tree = &mut world.trees[index];
    tree.chops += 1;
    tree.shake = tuning.shake_steps;
    events.push(Event::Chopped { tree: id, chops: tree.chops, tool });
    if tree.chops >= needed {
        fell(world, index, toward, events);
    }
}

/// Fells the tree at `index` `toward`, whatever its chops: it becomes a trunk
/// lying that way and a stump in its cell, whose map cell is ground again. The
/// way must be clear.
pub fn fell(world: &mut World, index: usize, toward: Facing, events: &mut Vec<Event>) {
    let tree = world.trees.remove(index);
    for cell in tree.trunk_cells() {
        world.map.set(cell, GROUND_KIND);
    }
    world.stumps.push(Stump::of(&tree));
    let trunk = Trunk {
        id: world.ids.next_id(),
        species: tree.species,
        tree: tree.id,
        base: tree.base(toward),
        toward,
        offset: 0,
        half_meters: tree.length(),
        crown: true,
        girth: tree.girth(),
    };
    events.push(Event::TreeFelled {
        tree: tree.id,
        trunk: trunk.id,
        toward,
        meters: trunk.meters(),
    });
    world.trunks.push(trunk);
}

/// The ghost of the fall of the tree in reach, on the ground: the trunk's box a
/// shade lighter on what is under it. Drawn under the figures, so the tree being
/// chopped stands over it.
pub fn draw_ground(world: &World, d: &mut DrawList) {
    let Some(ghost) = ghost(world) else { return };
    d.rect(ghost.rect, Color::WHITE)
        .blend(Blend::Lighter)
        .tag(GHOST_TAG, ghost.tree);
}

/// The ghost's outline, cream, or barn red when the way is blocked: drawn over
/// the figures, so it shows through the canopies.
pub fn draw(world: &World, d: &mut DrawList) {
    let Some(ghost) = ghost(world) else { return };
    let color = if ghost.blocked.is_some() { BLOCKED_COLOR } else { CLEAR_COLOR };
    crate::marks::ghost(world, ghost.rect, color, Some(ghost.toward), (GHOST_TAG, ghost.tree), d);
}

/// The box of reach, in the debug layer.
pub fn draw_debug(player: &Player, d: &mut DrawList) {
    d.debug().rect_outline(reach(player), Color::YELLOW);
}

/// A stroke is on a step of its tool's stroke, with a tool owned, and one at a
/// tree is at a standing tree.
pub fn check(world: &World) -> Result<(), String> {
    let Some(chop) = world.player.chop else { return Ok(()) };
    let job = job(chop.at);
    if (job == Job::Grind) != (chop.tool == Tool::Grinder) {
        return Err(format!("a stroke of the {:?} at {:?}", chop.tool, chop.at));
    }
    let steps = world.tuning.tools.stroke(chop.tool, job).steps;
    if chop.step > steps {
        return Err(format!(
            "the stroke of the {:?} at {:?} is at step {}, past its {steps}",
            chop.tool, chop.at, chop.step
        ));
    }
    if !tools::owned(world, chop.tool) {
        return Err(format!("a stroke of the {:?}, which is not owned", chop.tool));
    }
    if let Aim::Tree(id) = chop.at
        && !chop.struck
        && !world.trees.iter().any(|tree| tree.id == id)
    {
        return Err(format!("the swing is at tree {id}, which is not standing"));
    }
    Ok(())
}
