//! Planting (D9, D31): saplings bought by the bundle, planted in the cell ahead
//! of the logger, refused where a cell is not grass, taken, under wood or
//! the cow, and taken beside a tree as the map's pines stand; a stump cleared by planting; a stage every morning, slept or
//! not, and a pine to fell on the 4th.

use crate::common;

use common::{A, B, DOWN, RIGHT, UP, draw_list, held, press, priced, walk_to, world_at};
use engine::prelude::*;
use logger::clock;
use logger::felling::{BLOCKED_COLOR, CLEAR_COLOR};
use logger::hud::{hints, line};
use logger::planting::{PLANT_GHOST_TAG, Refusal, SAPLING_KIND, ahead, refusal, spot};
use logger::scenarios::{GROVE, plant_spot};
use logger::shop::{buy, owned};
use logger::trees::{TRUNK_KIND, tree_cell};
use logger::{Event, Facing, Item, Look, World};

fn bar(world: &World) -> String {
    line(&hints(world))
}

/// The color of the ghost's corners, if it shows: eight arms of one color, over
/// the logger.
fn ghost(world: &World) -> Option<Color> {
    let list = draw_list(world);
    let colors: Vec<Color> = (list.tagged(PLANT_GHOST_TAG))
        .filter_map(|command| match command.op {
            Op::Rect { color, .. } if color != Color::WHITE => Some(color),
            _ => None,
        })
        .collect();
    if colors.is_empty() {
        return None;
    }
    assert_eq!(colors.len(), 8, "{colors:?}");
    assert!(colors.iter().all(|&color| color == colors[0]));
    let first = (list.commands().iter())
        .rposition(|command| command.tag.is_some_and(|tag| tag.kind == PLANT_GHOST_TAG))
        .expect("the ghost");
    assert!(first > common::index_of(&list, "player", 0), "the corners are over the logger");
    Some(colors[0])
}

/// The map cells round `cell`, the 8 of them that are on the map.
fn round(world: &World, cell: Cell) -> Vec<Cell> {
    let mut cells = Vec::new();
    for row in cell.row.saturating_sub(1)..=cell.row + 1 {
        for col in cell.col.saturating_sub(1)..=cell.col + 1 {
            let near = Cell::new(col, row);
            if near != cell && col < world.map.width() && row < world.map.height() {
                cells.push(near);
            }
        }
    }
    cells
}

#[test]
fn saplings_are_bought_by_the_bundle_again_and_again() {
    let mut world = World::new(1, priced("at_warehouse"));
    world.money = 60;
    let mut events = Vec::new();
    assert!(buy(&mut world, Item::Saplings, &mut events));
    assert!(buy(&mut world, Item::Saplings, &mut events));
    assert_eq!(
        events,
        [
            Event::Bought { item: Item::Saplings, price: 25, money: 35 },
            Event::Bought { item: Item::Saplings, price: 25, money: 10 },
        ]
    );
    assert_eq!(world.saplings, 10);
    assert!(!owned(&world, Item::Saplings) && world.bought.is_empty(), "saplings are never owned");
    // Without the money, refused, as anything is.
    assert!(!buy(&mut world, Item::Saplings, &mut events));
    assert_eq!(events[2], Event::PurchaseRefused { item: Item::Saplings, price: 25, money: 10 });
    assert_eq!(world.saplings, 10);
    world.check_invariants().unwrap();
}

#[test]
fn a_sapling_is_planted_in_the_cell_ahead_and_that_cell_is_then_taken() {
    let mut world = world_at("planting");
    let cell = ahead(&world.player, &world.map).expect("a cell ahead");
    assert_eq!(world.player.facing, Facing::Up);
    let stand = world.map.cell_at(world.player.body.rect().center()).expect("on the map");
    assert_eq!(cell, Cell::new(stand.col, stand.row - 1), "the cell above the logger's");
    assert_eq!(spot(&world).map(|spot| spot.refused), Some(None));
    assert_eq!(bar(&world), "Z plant 5");
    assert_eq!(ghost(&world), Some(CLEAR_COLOR));

    let events = press(&mut world, A);
    let young = world.planted.last().expect("a sapling").clone();
    assert_eq!(events, [Event::Planted { sapling: young.id, cell, left: 4 }]);
    assert_eq!((young.cell, young.stage, young.look), (cell, 0, Look::of(cell)));
    assert_eq!(world.map.kind(cell), Some(SAPLING_KIND));
    assert!(world.map.is_solid(cell));

    // The cell is taken now: the ghost is red, and `a` is refused and changes
    // nothing but the input.
    assert_eq!(spot(&world).and_then(|spot| spot.refused), Some(Refusal::Taken { id: young.id }));
    assert_eq!(bar(&world), "cell taken");
    assert_eq!(ghost(&world), Some(BLOCKED_COLOR));
    let before = world.clone();
    let events = held(&mut world, A, 1);
    assert_eq!(events, [Event::PlantRefused { cell, why: Refusal::Taken { id: young.id } }]);
    world.prev_input = before.prev_input;
    world.clock = before.clock.clone();
    world.rail = before.rail.clone();
    world.wildlife = before.wildlife.clone();
    world.lessons = before.lessons.clone();
    world.fx = before.fx.clone();
    world.music = before.music.clone();
    assert_eq!(world, before);
}

#[test]
fn a_sapling_stops_the_logger_as_a_tree_does() {
    let mut world = world_at("planting");
    let cell = ahead(&world.player, &world.map).expect("a cell ahead");
    press(&mut world, A);
    held(&mut world, UP, 30);
    let rect = world.map.cell_rect(cell);
    assert!(!world.player.body.rect().overlaps(rect));
    assert_eq!(world.player.body.rect().y, rect.bottom(), "flush against it");
}

#[test]
fn with_no_saplings_there_is_no_ghost_and_a_does_nothing() {
    let mut world = world_at("planting");
    world.saplings = 0;
    // Spring, past the first day's "Enter map" (D96).
    assert_eq!((spot(&world), ghost(&world), bar(&world).as_str()), (None, None, ""));
    assert_eq!(press(&mut world, A), []);
    assert!(world.planted.is_empty());
}

#[test]
fn only_grass_takes_a_sapling() {
    let world = world_at("planting");
    let start = world.map.spawns_of("start").next().expect("a start");
    let water = (0..world.map.height())
        .flat_map(|row| (0..world.map.width()).map(move |col| Cell::new(col, row)))
        .find(|&cell| world.map.kind(cell) == Some("water"))
        .expect("the pond");
    assert_eq!(world.map.kind(start), Some("dirt"));
    assert_eq!(refusal(&world, start), Some(Refusal::Ground));
    assert_eq!(refusal(&world, water), Some(Refusal::Ground));
}

#[test]
fn a_tree_cell_is_taken_by_its_tree_and_the_cells_beside_it_take_a_sapling() {
    let mut world = world_at("planting");
    for tree in &world.trees {
        // Every grass cell of a tree's cell is taken by it.
        let (col, row) = tree.grid_cell();
        for cell in [(0, 0), (1, 0), (0, 1), (1, 1)].map(|(dx, dy)| Cell::new(2 * col + dx, 2 * row + dy)) {
            if world.map.kind(cell) == Some("grass") {
                assert_eq!(refusal(&world, cell), Some(Refusal::Taken { id: tree.id }));
            }
        }
    }
    // Right beside the sapling just planted, in a tree cell of no tree, takes
    // one, as the map's pines stand beside each other (D49).
    let cell = ahead(&world.player, &world.map).expect("a cell ahead");
    press(&mut world, A);
    let mut beside = 0;
    for near in round(&world, cell) {
        let grid = tree_cell(near);
        let free = grid != tree_cell(cell) && !world.trees.iter().any(|tree| tree.grid_cell() == grid);
        if free && world.map.kind(near) == Some("grass") {
            assert_eq!(refusal(&world, near), None, "{near} beside the sapling");
            beside += 1;
        }
    }
    assert!(beside > 0, "no free cell beside the sapling");
}

#[test]
fn the_maps_pines_stand_beside_each_other_as_planting_allows() {
    // The rule planting keeps is the one the map was laid out by: one tree to a
    // tree cell, and none kept apart from the next.
    let world = world_at("clearing");
    let trunks: Vec<Cell> = world.trees.iter().map(|tree| tree.trunk).collect();
    let beside = (world.trees.iter())
        .filter(|tree| round(&world, tree.trunk).iter().any(|near| trunks.contains(near)))
        .count();
    assert!(beside > 0, "no two of the map's trees stand side by side");
}

#[test]
fn wood_lying_and_the_cows_trail_take_no_sapling() {
    let world = world_at("by_trunk");
    let trunk = &world.trunks[0];
    let refusals: Vec<Option<Refusal>> =
        trunk.cells(&world.map).iter().map(|&cell| refusal(&world, cell)).collect();
    assert!(refusals.iter().all(Option::is_some), "{refusals:?}");
    assert!(refusals.contains(&Some(Refusal::Trunk { trunk: trunk.id })), "{refusals:?}");

    let world = world_at("leading");
    let cow = world.cow.as_ref().expect("the cow");
    let mut on_trail = 0;
    for &at in &cow.trail {
        let cell = world.map.cell_at(vec2(at.0 as f32, at.1 as f32 - 1.0)).expect("on the map");
        let why = refusal(&world, cell);
        assert!(why.is_some(), "the trail's cell {cell} takes a sapling");
        on_trail += usize::from(why == Some(Refusal::Cow));
    }
    assert!(on_trail > 0, "no cell of the trail was refused for the cow");
}

#[test]
fn planting_where_a_tree_was_felled_clears_its_stump() {
    let mut world = world_at("tree_felled");
    let stump = world.stumps[0].clone();
    let grid = tree_cell(stump.cell);
    let cells = [(0, 0), (1, 0), (0, 1), (1, 1)].map(|(dx, dy)| Cell::new(2 * grid.0 + dx, 2 * grid.1 + dy));
    let cell = (cells.into_iter())
        .find(|&cell| refusal(&world, cell).is_none())
        .expect("a cell of the stump's tree cell takes a sapling");
    world.saplings = 1;
    let mut events = Vec::new();
    logger::planting::plant(&mut world, cell, &mut events);
    assert!(world.stumps.is_empty(), "the stump is cleared");
    assert_eq!(world.saplings, 0);
    world.check_invariants().unwrap();
}

#[test]
fn saplings_grow_a_stage_every_morning_slept_or_not_and_stand_as_pines_on_the_last() {
    let mut world = world_at("grove");
    assert_eq!(world.tuning.planting.grow_mornings, 4);
    let stages: Vec<u32> = world.planted.iter().map(|young| young.stage).collect();
    assert_eq!(stages, (0..GROVE).collect::<Vec<u32>>());
    let oldest = world.planted[3].clone();
    let trees = world.trees.len();

    // A morning without sleep: each grows, and the oldest is a pine.
    let mut events = Vec::new();
    let day = world.clock.day + 1;
    clock::morning(&mut world, false, &mut events);
    assert_eq!(events, [Event::Morning { day, slept: false }, Event::TreeGrown { tree: oldest.id }]);
    let stages: Vec<u32> = world.planted.iter().map(|young| young.stage).collect();
    assert_eq!(stages, [1, 2, 3]);
    let pine = world.trees.last().expect("the pine it grew");
    assert_eq!((pine.id, pine.trunk, pine.look, pine.chops), (oldest.id, oldest.cell, oldest.look, 0));
    assert_eq!(world.trees.len(), trees + 1);
    assert_eq!(world.map.kind(oldest.cell), Some(TRUNK_KIND));
    world.check_invariants().unwrap();

    // After sleep, the same.
    let mut events = Vec::new();
    clock::morning(&mut world, true, &mut events);
    assert!(events.contains(&Event::TreeGrown { tree: world.trees.last().unwrap().id }));
    assert_eq!(world.planted.len(), 2);
    world.check_invariants().unwrap();
}

#[test]
fn a_sapling_grows_as_the_days_pass_on_their_own() {
    let mut tuning = common::tuning_at("grove");
    let clock = &mut tuning.clock;
    (clock.day, clock.dusk, clock.night, clock.dawn) = (2.0, 1.0, 1.0, 1.0);
    let mut world = World::new(1, tuning);
    let day = world.tuning.clock.length();
    let events = held(&mut world, Input::NONE, day);
    assert!(events.iter().any(|event| matches!(event, Event::TreeGrown { .. })));
    assert_eq!(world.planted.iter().map(|young| young.stage).collect::<Vec<_>>(), [1, 2, 3]);
}

#[test]
fn the_young_pines_are_drawn_at_their_stage_with_their_shadows() {
    let world = world_at("grove");
    let list = draw_list(&world);
    for young in &world.planted {
        let sprite = (list.tagged("sapling"))
            .find(|command| command.tag.is_some_and(|tag| tag.id == young.id))
            .unwrap_or_else(|| panic!("sapling {} is not drawn", young.id));
        match &sprite.op {
            Op::Sprite { name, frame, .. } => assert_eq!((&**name, *frame), ("pine_young", young.stage)),
            other => panic!("sapling {} is drawn as {other:?}", young.id),
        }
        let shadow = common::index_of(&list, "sapling_shadow", young.id);
        assert!(shadow < common::index_of(&list, "sapling", young.id));
    }
}

/// M9's check (plan.md): from the warehouse with $25, buy a bundle at the
/// menu, walk out to grass, plant, and four mornings later fell the pine.
#[test]
fn a_bundle_bought_planted_and_grown_is_a_pine_to_fell() {
    let mut world = World::new(1, priced("at_warehouse"));
    // In spring: winter's ground takes no sapling (D96).
    logger::scenarios::in_season(&mut world, logger::seasons::Season::Spring);
    world.money = 25;
    press(&mut world, A);
    for _ in 0..3 {
        press(&mut world, RIGHT);
    }
    press(&mut world, DOWN);
    assert_eq!(bar(&world), "Z buy  ^v pick  <> tab  X close");
    let events = press(&mut world, A);
    assert_eq!(events, [Event::Bought { item: Item::Saplings, price: 25, money: 0 }]);
    press(&mut world, B);
    assert_eq!((world.menu, world.saplings), (None, 5));

    let stand = plant_spot(&world, Facing::Up).expect("a spot to plant");
    let cell = world.map.cell_at(stand.body.rect().center()).expect("on the map");
    walk_to(&mut world, cell, &mut |_| {});
    press(&mut world, UP);
    assert_eq!(bar(&world), "Z plant 5");
    let events = press(&mut world, A);
    let Some(Event::Planted { sapling, cell: planted, left: 4 }) = events.first().cloned() else {
        panic!("not planted: {events:?}");
    };
    assert_eq!(planted, Cell::new(cell.col, cell.row - 1));

    for _ in 0..4 {
        assert!(!world.trees.iter().any(|tree| tree.id == sapling));
        clock::morning(&mut world, false, &mut Vec::new());
    }
    assert!(world.planted.is_empty());
    held(&mut world, UP, 10);
    assert_eq!(bar(&world), "Z chop");
    let events = held(&mut world, A, 400);
    assert!(
        events.iter().any(|event| matches!(event, Event::TreeFelled { tree, toward: Facing::Up, .. } if *tree == sapling)),
        "the pine was not felled: {events:?}"
    );
}

#[test]
fn a_sapling_planted_badly_is_chopped_out_with_two_presses_and_leaves_grass() {
    let mut world = world_at("planting");
    let cell = ahead(&world.player, &world.map).expect("a cell ahead");
    // The press that plants, held on, chops nothing.
    let events = held(&mut world, A, 90);
    assert!(events.iter().any(|e| matches!(e, Event::Planted { .. })), "{events:?}");
    assert!(!events.iter().any(|e| matches!(e, Event::SaplingChopped { .. })), "{events:?}");
    held(&mut world, Input::NONE, 1);
    let id = world.planted[0].id;
    // Planted a cell ahead, it is out of reach till the logger steps up to it.
    assert_eq!(logger::planting::chop_target(&world), None);
    held(&mut world, UP, 20);
    held(&mut world, Input::NONE, 1);
    assert_eq!(logger::planting::chop_target(&world), Some(id));
    assert!(bar(&world).contains("chop sapling"), "{}", bar(&world));
    // Facing it, planting is not offered: `a` is the sapling's.
    assert_eq!(spot(&world), None);
    // One press chops it once and stops; it stands.
    let stroke = world.tuning.tools.axe;
    let events = held(&mut world, A, 1);
    let events = [events, held(&mut world, Input::NONE, stroke.steps)].concat();
    assert!(events.contains(&Event::SaplingChopped { sapling: id, chops: 1, tool: logger::Tool::Axe }), "{events:?}");
    assert_eq!(world.planted.len(), 1);
    assert!(world.player.chop.is_none());
    // A second press, held, takes it out: grass again, no stump, no wood, and
    // the sapling back neither.
    let saplings = world.saplings;
    let events = held(&mut world, A, 1 + stroke.steps * 2);
    assert!(events.contains(&Event::SaplingCleared { sapling: id, cell }), "{events:?}");
    assert!(world.planted.is_empty());
    assert_eq!(world.map.kind(cell), Some("grass"));
    assert!(world.stumps.iter().all(|stump| stump.cell != cell));
    assert!(world.trunks.is_empty());
    assert_eq!(world.saplings, saplings);
    // Held on past it, nothing more is chopped, and the cell takes a sapling.
    assert!(!events.iter().any(|e| matches!(e, Event::SaplingChopped { chops: 3, .. })));
    assert_eq!(refusal(&world, cell), None);
    world.check_invariants().unwrap();
}

#[test]
fn a_sapling_is_chopped_with_the_best_felling_tool_and_heard() {
    let mut world = world_at("planting");
    world.bought.extend([Item::BowSaw, Item::Chainsaw]);
    press(&mut world, A);
    held(&mut world, UP, 20);
    held(&mut world, Input::NONE, 1);
    let strike = world.tuning.tools.chainsaw_fell.strike;
    let events = held(&mut world, A, 1 + strike);
    let chop = (events.iter()).find(|e| matches!(e, Event::SaplingChopped { .. })).expect("a chop");
    assert!(matches!(chop, Event::SaplingChopped { tool: logger::Tool::Chainsaw, .. }));
    assert_eq!(logger::sound::of(chop), Some("chainsaw"));
}
