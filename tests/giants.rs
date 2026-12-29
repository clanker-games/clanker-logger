//! The giant oaks (D87), M17a: 24 stand in the hills from the first morning,
//! each on 2 by 2 tree cells, with every other tree's id kept; the chainsaw
//! alone fells one, onto the 2 cells wide its ghost shows; the axe and the
//! felling head are refused; nothing yet moves or cuts its log;
//! and a save keeps it lying with its stump, a save made before them standing
//! them with fresh ids.

use crate::common;

use std::collections::BTreeSet;

use common::{A, held, no_calls, press, world_at};
use engine::prelude::*;
use logger::giants::{self, Refusal, SITES};
use logger::hud::{hints, line};
use logger::save::Kept;
use logger::scenarios::{below_butt, facing_log, trailer_by};
use logger::tools::{Job, Tool};
use logger::trees::{GROUND_KIND, TRUNK_KIND};
use logger::{Event, Facing, Item, Species, Tuning, World, barn, bucking, felling, haul, tractor, trees, wood};

/// The index of the giant in reach at `giant`.
fn giant_in_reach(world: &World) -> usize {
    let index = felling::target(&world.player, &world.map, &world.trees).expect("a tree in reach");
    assert!(world.trees[index].giant, "the tree in reach is a giant");
    index
}

/// The giant refusals among `events`.
fn refused(events: &[Event]) -> Vec<Refusal> {
    (events.iter())
        .filter_map(|event| match event {
            Event::GiantRefused { why, .. } => Some(*why),
            _ => None,
        })
        .collect()
}

#[test]
fn twenty_four_giants_stand_in_the_hills_and_every_other_tree_keeps_its_id() {
    let world = world_at("clearing");
    let giants: Vec<&logger::Tree> = world.trees.iter().filter(|tree| tree.giant).collect();
    assert_eq!(giants.len(), 24);
    let sites: BTreeSet<usize> = giants.iter().map(|tree| giants::site_of(tree).expect("at a site")).collect();
    assert_eq!(sites.len(), SITES.len(), "one at each site");
    for tree in &giants {
        assert_eq!(tree.species, Species::Oak);
        assert_eq!(tree.girth(), 2);
        for cell in tree.trunk_cells() {
            assert_eq!(world.map.kind(cell), Some(TRUNK_KIND), "giant {} on {cell}", tree.id);
        }
        // Long, at 11 to 14 cells.
        assert!((44..=56).contains(&tree.length()), "{}", tree.length());
    }
    // Every other tree is the map's own, with the id a game before the giants
    // gave it; those gone stood inside a site, or at the west road's end,
    // cleared at a new game (D103).
    let map_trees = trees::from_map(&world.map, &mut Ids::new());
    let standing: BTreeSet<(u32, Cell)> =
        (world.trees.iter()).filter(|tree| !tree.giant).map(|tree| (tree.id, tree.trunk)).collect();
    let road: BTreeSet<Cell> = logger::town::road_clear_cells(&world.map).into_iter().collect();
    let in_a_site = |cell: Cell| {
        road.contains(&cell)
            || SITES.iter().any(|&(col, row)| (col..col + 4).contains(&cell.col) && (row..row + 4).contains(&cell.row))
    };
    for tree in &map_trees {
        let kept = standing.contains(&(tree.id, tree.trunk));
        assert_eq!(kept, !in_a_site(tree.trunk), "tree {} at {}", tree.id, tree.trunk);
    }
    assert_eq!(standing.len(), map_trees.iter().filter(|tree| !in_a_site(tree.trunk)).count());
    // The giants' ids come after every map tree's.
    assert!(giants.iter().all(|tree| tree.id >= map_trees.len() as u32));
}

#[test]
fn the_chainsaw_fells_a_giant_in_its_strokes_onto_the_cells_its_ghost_shows() {
    let mut world = world_at("giant");
    let index = giant_in_reach(&world);
    let tree = world.trees[index].clone();
    let toward = world.player.facing;
    let ghost = felling::preview(&tree, toward, &world.map, &world.trunks, &world.player);
    assert_eq!(ghost.blocked, None, "the start's fall is clear");
    assert_eq!(ghost.cells.len() as u32, 2 * wood::cell_count(&world.map, toward, tree.length()), "2 cells wide");
    assert_eq!(line(&hints(&world)), "Z chop");

    let chops = world.tuning.giant.chops;
    let stroke = world.tuning.tools.stroke(Tool::Chainsaw, Job::Fell);
    let events = no_calls(held(&mut world, A, stroke.steps * chops + 1));
    let strokes = events.iter().filter(|event| matches!(event, Event::Chopped { tool: Tool::Chainsaw, .. })).count();
    assert_eq!(strokes as u32, chops);
    assert!(events.iter().any(|event| matches!(event, Event::TreeFelled { tree: felled, .. } if *felled == tree.id)));

    assert!(world.trees.iter().all(|standing| standing.id != tree.id), "the giant is down");
    for cell in tree.trunk_cells() {
        assert_eq!(world.map.kind(cell), Some(GROUND_KIND), "{cell} is open ground again");
    }
    let log = world.trunks.iter().find(|trunk| trunk.tree == tree.id).expect("its log");
    assert_eq!((log.girth, log.species, log.half_meters), (2, Species::Oak, tree.length()));
    let lying: BTreeSet<Cell> = log.cells(&world.map).into_iter().collect();
    let shown: BTreeSet<Cell> = ghost.cells.into_iter().collect();
    assert_eq!(lying, shown, "the log lies on the ghost's cells");
    let stump = world.stumps.iter().find(|stump| stump.id == tree.id).expect("its stump");
    assert!(stump.giant && stump.cell == tree.trunk);
}

#[test]
fn the_axe_is_refused_out_loud_with_or_without_the_bow_saw() {
    for without in [vec![Item::Chainsaw], vec![Item::Chainsaw, Item::BowSaw]] {
        let mut world = world_at("giant");
        world.bought.retain(|item| !without.contains(item));
        let index = giant_in_reach(&world);
        let tool = logger::tools::best(&world, Job::Fell);
        assert_eq!(tool, Tool::Axe, "the bow saw cuts and does not fell (D34)");
        assert_eq!(line(&hints(&world)), "needs the chainsaw (TOOLS)", "where it is sold (D89)");
        let events = held(&mut world, A, 60);
        assert_eq!(refused(&events), [Refusal::Chainsaw], "once, on the fresh press, with the {tool:?}");
        assert!(!events.iter().any(|event| matches!(event, Event::Chopped { .. })));
        assert_eq!(world.trees[index].chops, 0);
    }
}

/// `clearing` with the barn and the tractor bought, the logger in the tractor
/// with the felling head facing the giant nearest the start.
fn head_at_giant() -> (World, usize) {
    let mut world = world_at("clearing");
    world.bought.extend([Item::Barn, Item::Tractor]);
    barn::raise(&mut world);
    world.barn = Some(logger::Barn { built: true });
    tractor::arrive(&mut world);
    let (index, _) = logger::scenarios::giant_to_fell(&world).expect("a giant");
    let trunk = world.map.cell_rect(world.trees[index].trunk);
    for toward in Facing::ALL {
        for dx in -40..56 {
            for dy in -40..56 {
                let at = (trunk.x as i32 + dx, trunk.y as i32 + dy);
                let mut probe = logger::Tractor::standing_at(at);
                probe.facing = toward;
                if !logger::truck::fits(&world.map, probe.rect()) {
                    continue;
                }
                if let Some(tractor) = world.tractor.as_mut() {
                    (tractor.at, tractor.facing) = (at, toward);
                }
                if tractor::target(&world) == Some(index) {
                    tractor::board(&mut world, &mut Vec::new());
                    return (world, index);
                }
            }
        }
    }
    panic!("no place for the tractor's head at the giant");
}

#[test]
fn the_felling_head_will_not_grip_a_giant() {
    let (mut world, index) = head_at_giant();
    assert!(tractor::driving(&world));
    assert_eq!(felling::ghost(&world), None, "no fall shown");
    assert!(line(&hints(&world)).contains("too big to grip"), "{}", line(&hints(&world)));
    let events = held(&mut world, A, 90);
    assert_eq!(refused(&events), [Refusal::Grip]);
    assert!(!events.iter().any(|event| matches!(event, Event::Gripped { .. } | Event::TreeFelled { .. })));
    assert!(world.trees[index].giant, "the giant stands");
}

/// `giant_felled` with the logger below the giant's log near its butt,
/// facing it, and the log's index.
fn by_the_log() -> (World, usize) {
    let mut world = world_at("giant_felled");
    let index = world.trunks.iter().position(wood::too_big).expect("the giant's log");
    world.player = below_butt(&world.map, &world.trunks[index]);
    assert_eq!(haul::piece_at_hand(&world), Some(index), "the log is at hand");
    (world, index)
}

#[test]
fn on_foot_the_giants_log_is_neither_lifted_nor_cut() {
    let (mut world, index) = by_the_log();
    let id = world.trunks[index].id;
    assert_eq!(bucking::cuttable(&world.trunks[index]), None);
    assert_eq!(bucking::at_hand(&world), None);
    // The first of the jinker and the saw shed not owned, and where it is
    // sold (D89); with both, what each does.
    assert_eq!(line(&hints(&world)), "needs the jinker (GARAGE)");
    world.bought.push(Item::Jinker);
    assert_eq!(line(&hints(&world)), "needs saw shed (warehouse)");
    world.bought.push(Item::Shed);
    let bar = line(&hints(&world));
    assert!(bar.contains("needs the jinker") && bar.contains("too thick: saw shed"), "{bar}");
    world.bought.retain(|item| ![Item::Jinker, Item::Shed].contains(item));
    // A tap would open cut mode, and is refused.
    let events = press(&mut world, A);
    assert_eq!(refused(&events), [Refusal::Shed]);
    assert!(world.cut.is_none());
    // Held, it would lift, or load the sled, and is refused.
    let steps = world.tuning.haul.lift_steps;
    let events = held(&mut world, A, steps + 1);
    assert_eq!(refused(&events), [Refusal::Jinker]);
    assert!(world.carry.is_none() && world.trunks.iter().any(|trunk| trunk.id == id));
}

/// The barn, the tractor and `item` bought, `attachment` on, and the logger
/// in the tractor facing the giant's log, as the grapple's and the
/// processor's starts face a pine's.
fn tractor_at_log(item: Item, attachment: tractor::Attachment) -> (World, u32) {
    let mut world = world_at("giant_felled");
    world.bought.extend([Item::Barn, Item::Tractor, item]);
    barn::raise(&mut world);
    world.barn = Some(logger::Barn { built: true });
    tractor::arrive(&mut world);
    let index = world.trunks.iter().position(wood::too_big).expect("the giant's log");
    let (at, facing) = facing_log(&world, index).expect("room for the tractor facing the log");
    if let Some(tractor) = world.tractor.as_mut() {
        (tractor.at, tractor.facing) = (at, facing);
    }
    tractor::put_on(&mut world, attachment);
    tractor::board(&mut world, &mut Vec::new());
    let id = world.trunks[index].id;
    (world, id)
}

#[test]
fn the_grapple_and_the_processor_refuse_the_giants_log() {
    let (mut world, id) = tractor_at_log(Item::Grapple, tractor::Attachment::Grapple);
    assert!(line(&hints(&world)).contains("needs the jinker"), "{}", line(&hints(&world)));
    let events = press(&mut world, A);
    assert_eq!(refused(&events), [Refusal::Jinker]);
    assert!(world.tractor.as_ref().is_some_and(|tractor| tractor.jaws.is_none()));
    assert!(world.trunks.iter().any(|trunk| trunk.id == id));

    let (mut world, id) = tractor_at_log(Item::Processor, tractor::Attachment::Processor);
    assert_eq!(line(&hints(&world)), "needs saw shed (warehouse)  X get out", "where it is sold (D89)");
    let events = press(&mut world, A);
    assert_eq!(refused(&events), [Refusal::Shed]);
    assert!(world.cut.is_none());
    assert!(world.trunks.iter().any(|trunk| trunk.id == id));
}

#[test]
fn the_trailer_s_winch_refuses_the_giants_log() {
    let mut world = world_at("giant_felled");
    world.bought.extend([Item::Barn, Item::Tractor, Item::Trailer]);
    barn::raise(&mut world);
    world.barn = Some(logger::Barn { built: true });
    tractor::arrive(&mut world);
    let index = world.trunks.iter().position(wood::too_big).expect("the giant's log");
    let id = world.trunks[index].id;
    let at = trailer_by(&world, index).expect("room for the trailer beside the log");
    if let Some(tractor) = world.tractor.as_mut() {
        (tractor.at, tractor.facing) = (at, Facing::Right);
    }
    logger::trailer::hitch(&mut world, Vec::new());
    tractor::board(&mut world, &mut Vec::new());
    assert_eq!(logger::trailer::target(&world), Some(index));
    let shift = Input {
        shift: true,
        ..Input::NONE
    };
    assert!(line(&hints(&world)).contains("needs the jinker"), "{}", line(&hints(&world)));
    let steps = world.tuning.trailer.winch_steps;
    let events = held(&mut world, shift, steps + 5);
    assert_eq!(refused(&events), [Refusal::Jinker]);
    assert!(!events.iter().any(|event| matches!(event, Event::Winching { .. } | Event::Winched { .. })));
    assert!(world.trunks.iter().any(|trunk| trunk.id == id));
}

#[test]
fn a_save_keeps_the_felled_giant_lying_with_its_stump_and_every_id() {
    let world = world_at("giant_felled");
    let save = world.save().expect("the game saves");
    let kept: Kept = save.read().unwrap();
    let giants = kept.giants.as_ref().expect("the giants kept");
    assert_eq!((giants.len(), giants.iter().filter(|id| id.is_none()).count()), (24, 1));

    let loaded = World::load(1, Tuning::default(), &save).expect("the save loads");
    loaded.check_invariants().unwrap();
    let standing = |world: &World| -> Vec<_> {
        (world.trees.iter()).map(|tree| (tree.id, tree.species, tree.trunk, tree.giant)).collect()
    };
    assert_eq!(standing(&loaded), standing(&world), "the same trees, the same ids, in the same order");
    assert_eq!(loaded.trunks, world.trunks, "the giant's log lying, 2 cells wide");
    assert_eq!(loaded.stumps, world.stumps, "and its stump");
    assert_eq!(loaded.ids.count(), world.ids.count());
    assert_eq!(loaded.save(), Some(save), "a load saves what it loaded");
}

#[test]
fn a_save_made_before_the_giants_stands_them_with_fresh_ids() {
    let world = world_at("clearing");
    let mut kept: Kept = world.save().expect("the game saves").read().unwrap();
    kept.giants = None;
    kept.next_id += 100;
    let loaded = World::load(1, Tuning::default(), &Save::of(&kept)).expect("the old save loads");
    loaded.check_invariants().unwrap();
    let giants: Vec<u32> = (loaded.trees.iter()).filter(|tree| tree.giant).map(|tree| tree.id).collect();
    assert_eq!(giants.len(), 24);
    assert!(giants.iter().all(|&id| id >= kept.next_id), "past every id the save gave out: {giants:?}");

    // The first save of all, made on the homestead's map (D40), loads with them.
    let text = include_str!("saves/v1_homestead.json");
    let save = read_save::<World>(text).expect("a save file of this game");
    let loaded = World::load(1, Tuning::default(), &save).expect("the v1 save loads");
    loaded.check_invariants().unwrap();
    assert_eq!(loaded.trees.iter().filter(|tree| tree.giant).count(), 24);
}
