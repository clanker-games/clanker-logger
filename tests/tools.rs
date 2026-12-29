//! The cutting tools (D34): the hardware store in town (D46) sells the bow
//! saw, then the chainsaw; each
//! job takes the best tool owned; the bow saw cuts in half the axe's time and
//! fells as the axe does, the chainsaw fells and cuts in half again; each is
//! drawn in the logger's hands and heard, and kept in a save.

use crate::common;

use common::{A, DOWN, at_door, held, press, priced};
use engine::prelude::*;
use logger::menu::{lines, row_count};
use logger::shop::{buy, for_sale};
use logger::tools::{Job, Stroke, best};
use logger::{Event, Item, Store, Tab, Tool, Tuning, World, save};

/// The tuning at `start` with the prices the shop's tests count in and the
/// strokes of `tuning.toml` as D34 has them: the axe 24 steps, the bow saw 12 at
/// the mark, the chainsaw 10 at a tree and 6 at the mark; 6 chops a pine and 3
/// bites a cut.
fn timed(start: &str) -> Tuning {
    let mut tuning = priced(start);
    tuning.felling.chops = 6;
    tuning.bucking.bites = 3;
    tuning.tools.axe = Stroke { steps: 24, strike: 14 };
    tuning.tools.saw = Stroke { steps: 12, strike: 8 };
    tuning.tools.chainsaw_fell = Stroke { steps: 10, strike: 6 };
    tuning.tools.chainsaw_cut = Stroke { steps: 6, strike: 4 };
    tuning
}

/// The world at `start` owning `items`.
fn owning(start: &str, items: &[Item]) -> World {
    let mut world = World::new(1, timed(start));
    world.bought.extend_from_slice(items);
    world.check_invariants().unwrap();
    world
}

/// Holds `a` until `done` holds of an event and the stroke under way ends, and
/// says how many steps that took, the step the press lands on among them, with
/// the events.
fn hold_until(world: &mut World, done: fn(&Event) -> bool) -> (u32, Vec<Event>) {
    let mut events = Vec::new();
    for steps in 1..=600 {
        events.extend(held(world, A, 1));
        if events.iter().any(done) && world.player.chop.is_none() {
            return (steps, events);
        }
    }
    panic!("not done in 600 steps: {events:?}");
}

/// Steps from the first press of `a` facing the tree of `ready_to_fell` until it
/// is down and the last stroke over, owning `items`.
fn felling_steps(items: &[Item]) -> (u32, Vec<Event>) {
    let mut world = owning("ready_to_fell", items);
    hold_until(&mut world, |e| matches!(e, Event::TreeFelled { .. }))
}

/// Steps from the first press of `a` in `cutting` until the trunk is in two and
/// the last stroke over, owning `items`.
fn cutting_steps(items: &[Item]) -> (u32, Vec<Event>) {
    let mut world = owning("cutting", items);
    hold_until(&mut world, |e| matches!(e, Event::Bucked { .. }))
}

#[test]
fn the_hardware_store_sells_the_bow_saw_and_then_the_chainsaw() {
    // At the hardware store's door in town with $1,500, its menu open (D46).
    let mut world = at_door(timed("town"), Store::Hardware);
    world.money = 1500;
    press(&mut world, A);
    assert_eq!(world.menu.map(|m| (m.store, m.tab)), Some((Store::Hardware, Tab::Shop)));
    // The chainsaw is not on sale, and asked for it is refused, nothing taken.
    // The stump grinder is, under the bow saw (D49).
    // The garden's packs (D90) after them.
    assert_eq!(for_sale(&world, Store::Hardware)[..2], [Item::BowSaw, Item::Grinder]);
    let before = world.clone();
    assert!(!buy(&mut world, Item::Chainsaw, &mut Vec::new()));
    assert_eq!(world, before);
    // The bow saw is the first row; buy it.
    assert_eq!(lines(&world)[2], format!("{:<2}{:<22}{}", ">", "Bow saw", "$300"));
    let events = press(&mut world, A);
    assert_eq!(events, [Event::Bought { item: Item::BowSaw, price: 300, money: 1200 }]);
    // Now the chainsaw is on sale, below it and above the grinder; buy it with
    // the rest.
    // Three tools, the push mower (D91), the rod and the binoculars (D101),
    // then the garden's six packs (D90).
    assert_eq!(row_count(&world, Tab::Shop), 12);
    press(&mut world, DOWN);
    assert_eq!(lines(&world)[3], format!("{:<2}{:<22}{}", ">", "Chainsaw", "$1200"));
    let events = press(&mut world, A);
    assert_eq!(events, [Event::Bought { item: Item::Chainsaw, price: 1200, money: 0 }]);
    assert_eq!(world.bought, [Item::BowSaw, Item::Chainsaw]);
    world.check_invariants().unwrap();
}

#[test]
fn each_job_takes_the_best_tool_owned() {
    let cases = [
        (vec![], Tool::Axe, Tool::Axe),
        (vec![Item::BowSaw], Tool::Axe, Tool::BowSaw),
        (vec![Item::BowSaw, Item::Chainsaw], Tool::Chainsaw, Tool::Chainsaw),
    ];
    for (items, fell, cut) in cases {
        let world = owning("clearing", &items);
        assert_eq!((best(&world, Job::Fell), best(&world, Job::Cut)), (fell, cut), "owning {items:?}");
    }
}

#[test]
fn the_bow_saw_cuts_in_half_the_axes_time_and_the_chainsaw_in_half_again() {
    let (axe, axe_events) = cutting_steps(&[]);
    let (saw, saw_events) = cutting_steps(&[Item::BowSaw]);
    let (chainsaw, chainsaw_events) = cutting_steps(&[Item::BowSaw, Item::Chainsaw]);
    // The step the press lands on, then 3 strokes of 24, 12 and 6 steps.
    assert_eq!((axe, saw, chainsaw), (1 + 72, 1 + 36, 1 + 18));
    // Each cut is the same cut, 3 bites, by its tool.
    for (events, tool) in [(axe_events, Tool::Axe), (saw_events, Tool::BowSaw), (chainsaw_events, Tool::Chainsaw)] {
        let bites: Vec<Tool> = (events.iter())
            .filter_map(|e| match e {
                Event::CutStruck { tool, .. } => Some(*tool),
                _ => None,
            })
            .collect();
        assert_eq!(bites, [tool; 3]);
        assert_eq!(events.iter().filter(|e| matches!(e, Event::Bucked { .. })).count(), 1);
    }
}

#[test]
fn the_bow_saw_fells_as_the_axe_does_and_the_chainsaw_in_under_half_its_time() {
    let (axe, _) = felling_steps(&[]);
    let (saw, saw_events) = felling_steps(&[Item::BowSaw]);
    let (chainsaw, chainsaw_events) = felling_steps(&[Item::BowSaw, Item::Chainsaw]);
    // The step the press lands on, then 6 swings of the axe of 24 steps, with
    // the bow saw owned or not.
    assert_eq!((axe, saw), (1 + 144, 1 + 144));
    assert!(chainsaw * 2 <= axe, "the chainsaw fells in {chainsaw} steps, the axe in {axe}");
    assert_eq!(chainsaw, 1 + 60, "6 cuts of 10 steps: 1 s");
    let chops = |events: &[Event]| -> Vec<Tool> {
        (events.iter())
            .filter_map(|e| match e {
                Event::Chopped { tool, .. } => Some(*tool),
                _ => None,
            })
            .collect()
    };
    assert_eq!(chops(&saw_events), [Tool::Axe; 6]);
    assert_eq!(chops(&chainsaw_events), [Tool::Chainsaw; 6]);
}

#[test]
fn the_tool_at_work_is_drawn_in_the_loggers_hands() {
    for (start, items, sprite) in [
        ("ready_to_fell", vec![], "axe"),
        ("cutting", vec![], "axe"),
        ("cutting", vec![Item::BowSaw], "bow_saw"),
        ("ready_to_fell", vec![Item::BowSaw, Item::Chainsaw], "chainsaw"),
        ("cutting", vec![Item::BowSaw, Item::Chainsaw], "chainsaw"),
    ] {
        let mut world = owning(start, &items);
        held(&mut world, A, 1);
        let list = common::draw_list(&world);
        for tool in ["axe", "bow_saw", "chainsaw"] {
            let drawn = list.tagged(tool).count();
            assert_eq!(drawn, usize::from(tool == sprite), "{tool} drawn {drawn} times in `{start}` owning {items:?}");
        }
        // Between strokes, with `a` let go, no tool is drawn.
        held(&mut world, Input::NONE, 30);
        assert_eq!(common::draw_list(&world).tagged(sprite).count(), 0);
    }
}

#[test]
fn the_saw_and_the_chainsaw_are_heard() {
    let sounds = |events: &[Event]| -> Vec<&'static str> {
        events.iter().filter(|e| !common::is_call(e)).filter_map(World::sound).collect()
    };
    let (_, events) = cutting_steps(&[Item::BowSaw]);
    assert_eq!(sounds(&events), ["saw", "saw", "saw", "split"]);
    let (_, events) = cutting_steps(&[Item::BowSaw, Item::Chainsaw]);
    assert_eq!(sounds(&events), ["chainsaw", "chainsaw", "chainsaw", "split"]);
    let (_, events) = felling_steps(&[Item::BowSaw, Item::Chainsaw]);
    assert_eq!(sounds(&events), ["chainsaw", "chainsaw", "chainsaw", "chainsaw", "chainsaw", "chainsaw", "fell"]);
}

#[test]
fn the_tools_bought_are_kept_in_a_save() {
    let world = owning("clearing", &[Item::BowSaw, Item::Chainsaw]);
    let loaded = World::load(1, Tuning::default(), &Save::of(&save::kept(&world))).expect("the save loads");
    assert_eq!(loaded.bought, [Item::BowSaw, Item::Chainsaw]);
    assert_eq!(best(&loaded, Job::Fell), Tool::Chainsaw);
}
