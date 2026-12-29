//! The stump grinder (D49): bought at the hardware store, it grinds a stump in
//! reach away in its bites, a fresh press to start and a hold to keep on,
//! leaving grass; refused nothing, offered only where nothing else takes `a`.

use crate::common;

use common::{A, at_door, draw_list, held, press, priced, world_at};
use engine::prelude::*;
use logger::grinding::target;
use logger::hud::{hints, line};
use logger::shop::{buy, for_sale};
use logger::tools::{Job, Tool, best};
use logger::{Event, Item, Store, World};

fn bar(world: &World) -> String {
    line(&hints(world))
}

#[test]
fn the_hardware_store_sells_the_grinder_for_a_thousand() {
    let mut world = at_door(priced("town"), Store::Hardware);
    assert!(for_sale(&world, Store::Hardware).contains(&Item::Grinder));
    world.money = 999;
    assert!(!buy(&mut world, Item::Grinder, &mut Vec::new()));
    world.money = 1000;
    assert!(buy(&mut world, Item::Grinder, &mut Vec::new()));
    assert_eq!(world.money, 0);
    assert!(logger::shop::owned(&world, Item::Grinder));
    assert!(!buy(&mut world, Item::Grinder, &mut Vec::new()), "bought once");
    // It is no tool for felling or cutting.
    assert_eq!(best(&world, Job::Fell), Tool::Axe);
    assert_eq!(best(&world, Job::Cut), Tool::Axe);
    world.check_invariants().unwrap();
}

#[test]
fn held_the_grinder_takes_a_stump_away_in_its_bites_and_leaves_grass() {
    let mut world = world_at("grinder");
    let stump = target(&world).expect("the stump in reach");
    let cell = world.stumps.iter().find(|s| s.id == stump).expect("the stump").cell;
    assert!(bar(&world).contains("grind stump"), "{}", bar(&world));
    let bites = world.tuning.felling.stump_bites;
    let stroke = world.tuning.tools.grinder;
    // The first step starts the first bite; each bite's stroke is its steps.
    let events = held(&mut world, A, 1 + bites * stroke.steps);
    let ground: Vec<u32> = (events.iter())
        .filter_map(|event| match event {
            Event::StumpGround { stump: id, bites } if *id == stump => Some(*bites),
            _ => None,
        })
        .collect();
    assert_eq!(ground, (1..=bites).collect::<Vec<_>>());
    assert!(events.contains(&Event::StumpCleared { stump, cell }), "{events:?}");
    assert!(world.stumps.iter().all(|s| s.id != stump));
    assert_eq!(world.map.kind(cell), Some("grass"));
    // About two seconds, as the designer asked.
    let seconds = (bites * stroke.steps) as f32 / 60.0;
    assert!((1.5..=3.0).contains(&seconds), "{seconds} s");
    // Nothing more to grind, so `a` held does nothing more.
    assert_eq!(target(&world), None);
    assert!(world.player.chop.is_none());
    world.check_invariants().unwrap();
}

#[test]
fn the_grinder_is_drawn_and_heard_while_it_bites() {
    let mut world = world_at("grinder");
    let stroke = world.tuning.tools.grinder;
    let events = held(&mut world, A, 1 + stroke.strike);
    let bite = (events.iter()).find(|e| matches!(e, Event::StumpGround { bites: 1, .. })).expect("a bite");
    assert_eq!(logger::sound::of(bite), Some("grind"));
    assert_eq!(world.player.chop.map(|chop| chop.tool), Some(Tool::Grinder));
    assert!(draw_list(&world).tagged(Tool::Grinder.sprite()).count() == 1);
}

#[test]
fn a_held_press_never_starts_the_grinder_and_a_let_go_stops_it() {
    // `a` held from before the stump was in reach starts nothing.
    let mut world = world_at("grinder");
    world.prev_input = A;
    let events = held(&mut world, A, 60);
    assert!(events.iter().all(|e| !matches!(e, Event::StumpGround { .. })), "{events:?}");
    // A tap grinds one bite and stops, the stump still there.
    let mut world = world_at("grinder");
    let stump = target(&world).expect("the stump");
    let events = press(&mut world, A);
    held(&mut world, Input::NONE, 60);
    let _ = events;
    let left = world.stumps.iter().find(|s| s.id == stump).expect("the stump stays");
    assert_eq!(left.ground, 1);
    assert!(world.player.chop.is_none());
}

#[test]
fn without_the_grinder_or_with_wood_on_it_a_stump_is_not_offered() {
    let mut world = world_at("grinder");
    world.bought.clear();
    assert_eq!(target(&world), None);
    assert!(!bar(&world).contains("grind"));
    // Just felled, the trunk lies past its stump, which is ground.
    let mut world = world_at("tree_felled");
    world.bought.push(Item::Grinder);
    assert!(target(&world).is_some());
    // A piece lying over the stump takes `a` first, to lift or cut.
    let stump = world.stumps[0].cell;
    let trunk = &mut world.trunks[0];
    trunk.base = Cell::new(stump.col, stump.row + 1);
    assert!(logger::haul::piece_at_hand(&world).is_some());
    assert_eq!(target(&world), None);
}

#[test]
fn a_stump_half_ground_and_the_grinder_are_kept_in_a_save() {
    let mut world = world_at("grinder");
    press(&mut world, A);
    held(&mut world, Input::NONE, 60);
    let kept = logger::save::kept(&world);
    let loaded = World::load(1, logger::Tuning::default(), &Save::of(&kept)).expect("the save loads");
    assert_eq!(loaded.stumps, world.stumps);
    assert!(loaded.stumps.iter().any(|stump| stump.ground == 1));
    assert!(loaded.bought.contains(&Item::Grinder));
}
