//! The jinker (D87, M17b): sold at the garage once the tractor is owned and
//! kept in the barn; swapped onto the rear at the apron with Shift, never off
//! while loaded; its winch, Shift held at a giant's butt, pulling one giant on
//! and refusing a second; towed on the tractor's path with the dolly under the
//! log's far end, the log drawn twice as wide; rolled off by hand with `b`;
//! what it blocks; and kept in a save. The plan's checks: a giant winched on
//! at the north landing and hauled home by the hill road and the road east,
//! and the hill road's loop driven loaded, every frame the log is drawn over a
//! tree's crown reported.

use crate::common;

use common::{B, SHIFT, draw_list, drive_route, held, no_calls, press, tractor_route, walk_feet, walk_to};
use engine::prelude::*;
use logger::hud::{hints, line};
use logger::jinker::{self, JINKER_LOAD_TAG, JINKER_TAG};
use logger::save::{self, Kept};
use logger::scenarios::LANDINGS;
use logger::{Attachment, End, Event, Item, Store, Trunk, Tuning, World, barn, rail, shop, tractor, trees};

/// The tuning at `start`: the jinker at $7,500 and a pull of 180 steps, the
/// tractor at 60 px/s.
fn tuning(start: &str) -> Tuning {
    let mut tuning = common::tuning_at(start);
    tuning.shop.jinker_price = 7500;
    tuning.jinker.winch_steps = 180;
    tuning.tractor.speed = 60.0;
    tuning
}

/// The world at `start`, with no train for a long while.
fn world_at(start: &str) -> World {
    let mut world = World::new(1, tuning(start));
    world.rail.until = 1_000_000;
    world.check_invariants().unwrap();
    world
}

/// The hint bar's line.
fn bar(world: &World) -> String {
    line(&hints(world))
}

/// The giant lying in reach of the winch at `jinker`.
fn the_giant(world: &World) -> Trunk {
    let index = jinker::target(world).expect("a giant in the winch's reach");
    world.trunks[index].clone()
}

/// Holds Shift for the winch's whole pull, then lets go.
fn winch_on(world: &mut World) -> Vec<Event> {
    let steps = world.tuning.jinker.winch_steps;
    let mut events = no_calls(held(world, SHIFT, steps));
    events.extend(no_calls(held(world, Input::NONE, 1)));
    events
}

/// The giant's points as drawn, the bed's height above the bunks, and whether
/// a standing tree drawn before the jinker hides any of them: the log drawn
/// over its crown.
fn over_a_crown(world: &World) -> Option<u32> {
    let jinker = world.jinker.as_ref()?;
    let foot = jinker::foot(jinker) as f32;
    let points: Vec<Vec2> = (jinker::load_points(jinker).into_iter()).map(|point| point - vec2(0.0, jinker::BED)).collect();
    (world.trees.iter())
        .find(|tree| {
            trees::root(&world.map, tree).y < foot
                && points.iter().any(|&point| trees::hides(&world.map, tree, point))
        })
        .map(|tree| tree.id)
}

#[test]
fn the_garage_sells_the_jinker_once_the_tractor_is_owned() {
    let mut world = world_at("barn");
    world.bought.retain(|&item| item != Item::Tractor);
    world.tractor = None;
    assert!(!shop::on_sale(&world, Item::Jinker));
    world.bought.push(Item::Tractor);
    tractor::arrive(&mut world);
    assert!(shop::on_sale(&world, Item::Jinker));
    assert_eq!(Item::Jinker.store(), Some(Store::Garage));
    assert_eq!(Item::Jinker.price(&world.tuning.shop), 7500);
    world.money = 7499;
    assert!(!shop::buy(&mut world, Item::Jinker, &mut Vec::new()));
    world.money = 7500;
    assert!(shop::buy(&mut world, Item::Jinker, &mut Vec::new()));
    assert_eq!(world.money, 0);
    assert!(shop::owned(&world, Item::Jinker));
    // Bought, it waits in the barn: nothing is hitched.
    assert!(world.jinker.is_none());
    world.check_invariants().unwrap();
}

#[test]
fn at_the_apron_shift_swaps_the_jinker_onto_the_rear_never_with_a_giant_on() {
    let mut world = world_at("barn");
    world.bought.extend([Item::Trailer, Item::Jinker]);
    tractor::board(&mut world, &mut Vec::new());
    assert!(tractor::at_barn(&world));
    // The rear takes the trailer, then the jinker in its place, then nothing.
    assert_eq!(no_calls(press(&mut world, SHIFT)), [Event::Attached { end: End::Rear, attachment: Some(Attachment::Trailer) }]);
    assert_eq!(no_calls(press(&mut world, SHIFT)), [Event::Attached { end: End::Rear, attachment: Some(Attachment::Jinker) }]);
    assert!(world.trailer.is_none(), "one or the other on the rear");
    assert!(jinker::hitched(&world));
    let on = world.tractor.as_ref().map(|tractor| tractor.rear);
    assert_eq!(on, Some(Some(Attachment::Jinker)));
    // Empty, the dolly is folded on the front bunk: one box, gap behind.
    let jinker = world.jinker.as_ref().unwrap();
    assert_eq!(jinker.span(), 0);
    let at = world.tractor.as_ref().unwrap().at;
    assert_eq!(jinker.path.at(), (at.0 - world.tuning.jinker.gap as i32, at.1));
    assert!(jinker.parts().iter().all(|&part| part == jinker.path.rect()));

    // With a giant on it, it stays on.
    let mut giant = common::world_at("giant_felled").trunks.pop().expect("the felled giant");
    giant.id = world.ids.next_id();
    world.jinker.as_mut().unwrap().log = Some(giant);
    assert_eq!(bar(&world), "Z head off  unload to swap  X get out");
    assert_eq!(no_calls(press(&mut world, SHIFT)), [Event::SwapRefused { end: End::Rear, logs: 1 }]);
    assert!(jinker::hitched(&world));

    // Empty again, it comes off and stays in the barn.
    world.jinker.as_mut().unwrap().log = None;
    assert_eq!(no_calls(press(&mut world, SHIFT)), [Event::Attached { end: End::Rear, attachment: None }]);
    assert!(world.jinker.is_none());
    world.check_invariants().unwrap();
}

#[test]
fn the_winch_pulls_a_giant_on_while_shift_is_held_and_lets_go_when_it_is_not() {
    let mut world = world_at("jinker");
    let giant = the_giant(&world);
    assert!(jinker::hitched(&world) && !jinker::loaded(&world));
    assert_eq!(bar(&world), "hold Shift winch giant  X get out");

    // Let go a step short, and it lets go: the giant still lies there.
    let steps = world.tuning.jinker.winch_steps;
    let events = no_calls(held(&mut world, SHIFT, steps - 1));
    assert_eq!(events, [Event::Winching { piece: giant.id }]);
    held(&mut world, Input::NONE, 1);
    assert!(world.jinker.as_ref().unwrap().winch.is_none());
    assert!(world.trunks.contains(&giant));
    // The tractor stands still while it pulls.
    let at = world.tractor.as_ref().unwrap().at;

    // Held the whole pull, it is on, the dolly back under its far end.
    let events = winch_on(&mut world);
    assert_eq!(events, [Event::Winching { piece: giant.id }, Event::Winched { piece: giant.id, load: 1 }]);
    assert_eq!(world.tractor.as_ref().unwrap().at, at);
    assert!(!world.trunks.contains(&giant));
    let jinker = world.jinker.as_ref().unwrap();
    assert_eq!(jinker.log.as_ref(), Some(&giant));
    assert_eq!(jinker.span(), jinker::span_of(&giant));
    assert!(jinker.parts().len() > 2, "boxes under the log between the bunks");
    let meters = if giant.half_meters.is_multiple_of(2) { format!("{}", giant.half_meters / 2) } else { format!("{}.5", giant.half_meters / 2) };
    assert_eq!(bar(&world), format!("giant {meters} m  X get out"));

    // A second giant at its butt is refused out loud.
    let mut second = giant.clone();
    second.id = world.ids.next_id();
    world.trunks.push(second.clone());
    assert_eq!(bar(&world), "jinker full  X get out");
    assert_eq!(no_calls(press(&mut world, SHIFT)), [Event::JinkerFull { log: second.id }]);
    assert!(world.trunks.contains(&second));
}

#[test]
fn nothing_but_a_giant_is_winched_on() {
    let mut world = world_at("jinker");
    let giant = the_giant(&world);
    // A pine's log lying where the giant's butt is: the winch leaves it.
    let index = world.trunks.iter().position(|trunk| trunk.id == giant.id).unwrap();
    world.trunks[index].girth = 1;
    assert_eq!(jinker::target(&world), None);
    assert!(no_calls(press(&mut world, SHIFT)).is_empty());
    assert!(!jinker::loaded(&world));
}

#[test]
fn the_jinker_and_its_giant_block_a_fall_a_put_down_and_a_sapling() {
    let mut world = world_at("jinker");
    winch_on(&mut world);
    let jinker = world.jinker.clone().unwrap();
    let under = world.map.cell_at(jinker.rear_middle()).expect("the dolly is on the map");
    assert_eq!(jinker::in_the_way(&world, &[under]), Some(under));
    assert!(jinker::near_cell(&world, under), "no sapling by it");
    let mut piece = world.jinker.as_ref().unwrap().log.clone().unwrap();
    piece.base = under;
    assert!(logger::haul::put_blocker(&world, &piece).is_some(), "no log put down on it");
}

#[test]
fn the_giant_is_drawn_twice_as_wide_across_the_bunks() {
    let mut world = world_at("jinker");
    let giant = the_giant(&world);
    let empty = draw_list(&world);
    let bunks = |list: &DrawList| (list.commands().iter()).filter(|command| command.tag.is_some_and(|tag| tag.kind == JINKER_TAG)).count();
    // Empty: the front bunk, its wheels, and the dolly folded on it.
    assert!(bunks(&empty) >= 2);
    winch_on(&mut world);
    let list = draw_list(&world);
    // Lying square it is the log that lay on the ground, bark and all (D112).
    let names: Vec<&str> = (list.commands().iter())
        .filter(|command| command.tag.is_some_and(|tag| tag.kind == JINKER_LOAD_TAG && tag.id == giant.id))
        .map(|command| match command.op {
            Op::Sprite { name, .. } => name,
            _ => panic!("{command:?}"),
        })
        .collect();
    let slices = names.iter().filter(|name| name.starts_with("oak_log_down") || name.starts_with("oak_log_across")).count();
    assert!(names.iter().all(|name| name.starts_with("oak_log")), "{names:?}");
    assert!(slices as u32 * 2 + 10 >= giant.half_meters * logger::wood::PX_PER_M / 2, "{slices} slices of bark");
    // At a slant, its rows of bark are lines side by side, fourteen of them.
    let mut slant = DrawList::new();
    logger::cow::draw_wide_log(vec2(50.0, 50.0), vec2(0.96, 0.28), &logger::wood::Piece::of(&giant), 2, (JINKER_LOAD_TAG, giant.id), &mut slant);
    let lines: Vec<(Vec2, Vec2)> = (slant.commands().iter())
        .filter_map(|command| match command.op {
            Op::Line { a, b, .. } => Some((a, b)),
            _ => None,
        })
        .collect();
    let longest = lines.iter().map(|(from, to)| from.distance(*to)).fold(0.0, f32::max);
    let bark: Vec<(Vec2, Vec2)> = lines.iter().copied().filter(|(from, to)| from.distance(*to) > longest - 0.01).collect();
    assert_eq!(bark.len(), 14);
    let rows = bark.iter().map(|line| line.0.y);
    assert_eq!(rows.clone().fold(f32::MIN, f32::max) - rows.fold(f32::MAX, f32::min), 13.0);
}

#[test]
fn a_save_keeps_the_jinker_on_and_the_giant_on_it() {
    let mut world = world_at("jinker");
    let giant = the_giant(&world);
    winch_on(&mut world);
    let kept = save::kept(&world);
    assert_eq!(kept.jinker.as_ref(), Some(&giant));
    let loaded = World::load(1, tuning("clearing"), &Save::of(&kept)).unwrap();
    loaded.check_invariants().unwrap();
    let on = loaded.tractor.as_ref().map(|tractor| tractor.rear);
    assert_eq!(on, Some(Some(Attachment::Jinker)));
    assert_eq!(loaded.jinker.as_ref().and_then(|jinker| jinker.log.as_ref()), Some(&giant));
    // A save from before the jinker has none.
    let old: Kept = Kept::default();
    assert_eq!(old.jinker, None);
}

#[test]
fn the_plans_check_a_giant_winched_on_at_a_landing_hauled_home_and_rolled_off() {
    let mut world = world_at("jinker");
    let giant = the_giant(&world);
    let landing = Cell::new(LANDINGS[0].0, LANDINGS[0].1);
    let at = world.tractor.as_ref().unwrap().at;
    let here = world.map.cell_at(vec2(at.0 as f32, at.1 as f32)).unwrap();
    let off = (here.col.abs_diff(landing.col), here.row.abs_diff(landing.row));
    assert!(off.0 <= 14 && off.1 <= 14, "the giant lies by the north landing: {here} from {landing}");
    let events = winch_on(&mut world);
    assert!(events.contains(&Event::Winched { piece: giant.id, load: 1 }), "{events:?}");

    // Down the hill road and west along the road east, past the barn's apron
    // onto the yard's dirt: 27 to 37 s at 60 px/s (D87).
    let apron = barn::apron(&world);
    let yard = world.map.cell_at(vec2(apron.0 as f32 - 80.0, apron.1 as f32 + 8.0)).unwrap();
    assert_eq!(world.map.kind(yard), Some("dirt"));
    let route = tractor_route(&world, yard, 20);
    let mut steps = 0u32;
    let mut crossed = false;
    drive_route(&mut world, &route, &mut |world: &World| {
        steps += 1;
        assert!(jinker::loaded(world), "the giant stays on");
        // Over the crossing, the train waits for every part on the track.
        let track = rail::track(&world.map);
        for part in world.jinker.as_ref().unwrap().parts().into_iter().filter(|part| part.overlaps(track)) {
            crossed = true;
            assert!(rail::on_track(world).contains(&part), "the train waits for {part:?}");
        }
    });
    assert!(crossed, "the road east crosses the track");
    assert!((25 * 60..=40 * 60).contains(&steps), "home in {} s", steps / 60);

    // Out, and round to its side, facing it: `b` rolls it off, 2 cells wide.
    assert!(no_calls(press(&mut world, B)).contains(&Event::GotOut));
    let jinker = world.jinker.clone().unwrap();
    let middle = (jinker.middle() + jinker.rear_middle()) * 0.5;
    let below = jinker.parts().iter().map(|part| part.bottom()).fold(0.0f32, f32::max);
    let side = (middle.x as i32, below as i32 + logger::player::BODY_H);
    let cell = world.map.cell_at(vec2(side.0 as f32, side.1 as f32 + 8.0)).unwrap();
    walk_to(&mut world, cell, &mut |_| {});
    let feet = world.player.feet();
    walk_feet(&mut world, (side.0, feet.y as i32), &mut |_| {});
    walk_feet(&mut world, side, &mut |_| {});
    assert_eq!(world.player.facing, logger::Facing::Up);
    let (spot, clear) = jinker::roll_spot(&world).expect("the giant in reach");
    assert!(clear, "room to roll it off");
    assert_eq!(bar(&world), "X roll off giant");
    let events = no_calls(press(&mut world, B));
    assert_eq!(events, [Event::RolledOff { trunk: giant.id }]);
    assert!(!jinker::loaded(&world));
    let rolled = world.trunks.iter().find(|trunk| trunk.id == giant.id).expect("the giant on the ground");
    assert_eq!(rolled, &spot);
    assert_eq!(rolled.girth, 2);
    assert_eq!(rolled.half_meters, giant.half_meters);
}

#[test]
fn the_plans_check_the_hill_roads_loop_driven_loaded_reports_every_frame_the_log_is_over_a_crown() {
    let mut world = world_at("jinker");
    winch_on(&mut world);
    let mut frames = 0u32;
    let mut over: Vec<(u32, u32)> = Vec::new();
    for (col, row) in [LANDINGS[1], LANDINGS[2], LANDINGS[0]] {
        let route = tractor_route(&world, Cell::new(col, row), 20);
        drive_route(&mut world, &route, &mut |world: &World| {
            frames += 1;
            if let Some(tree) = over_a_crown(world) {
                over.push((frames, tree));
            }
        });
    }
    let trees: std::collections::BTreeSet<u32> = over.iter().map(|&(_, tree)| tree).collect();
    println!(
        "the hill road's loop, loaded: {frames} frames, the log over a crown on {} ({:.1}%), over trees {trees:?}; frames {:?}",
        over.len(),
        100.0 * over.len() as f32 / frames as f32,
        over.iter().map(|&(frame, _)| frame).collect::<Vec<_>>()
    );
    assert!(frames > 0);
    // The report is the check; a guard against a regression that drapes the
    // log over the woods.
    assert!(over.len() * 10 < frames as usize, "the log over a crown on {} of {frames} frames", over.len());
}
