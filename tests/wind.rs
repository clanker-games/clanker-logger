//! The wind (D71): breezy days by a hash of the day, the first always; gusts
//! that run west over the woods and lean the top of each tree's crown a pixel
//! west as they pass, its trunk staying put; leaves blown west off the crowns;
//! and streaks of air, a step lighter than what is under them with a cream
//! core when long, running west over every figure. A calm day has none of it.

use crate::common;

use std::collections::{BTreeMap, BTreeSet};

use common::{draw_list, hold, index_of, world_at};
use engine::assets::Assets;
use engine::prelude::*;
use logger::trees::{FRAMES, LOOKS, TREE_TAG};
use logger::wind::{self, LEAF_TAG, STREAK_TAG};
use logger::{PLAYER_TAG, Species, World, barn};

/// The first calm day after the first.
fn calm_day(world: &World) -> u32 {
    (2..100).find(|&day| !wind::breezy_day(&world.tuning.wind, day)).expect("a calm day")
}

/// Each tree drawn in `list`: its id, the frame and the place it is drawn at.
fn trees_drawn(list: &DrawList) -> BTreeMap<u32, (u32, Vec2)> {
    (list.commands().iter())
        .filter_map(|command| match (&command.op, command.tag) {
            (Op::Sprite { frame, pos, .. }, Some(tag)) if tag.kind == TREE_TAG => Some((tag.id, (*frame, *pos))),
            _ => None,
        })
        .collect()
}

fn tagged(list: &DrawList, kind: &str) -> Vec<(Rect, Blend, u32)> {
    (list.commands().iter())
        .filter_map(|command| match (&command.op, command.tag) {
            (Op::Rect { rect, .. }, Some(tag)) if tag.kind == kind => Some((*rect, command.blend, tag.id)),
            _ => None,
        })
        .collect()
}

#[test]
fn the_first_day_is_breezy_and_about_one_in_one_in_after_it() {
    let world = world_at("clearing");
    let tuning = world.tuning.wind.clone();
    assert!(wind::breezy_day(&tuning, 1), "the first day shows the wind");
    let breezy = (2..202).filter(|&day| wind::breezy_day(&tuning, day)).count() as f32 / 200.0;
    let share = 1.0 / tuning.one_in as f32;
    assert!((share * 0.75..share * 1.25).contains(&breezy), "{:.0}% of days breezy", breezy * 100.0);
    let mut every = tuning.clone();
    every.one_in = 1;
    let mut none = tuning;
    none.one_in = 0;
    assert!((1..50).all(|day| wind::breezy_day(&every, day)));
    assert!((1..50).all(|day| !wind::breezy_day(&none, day)));
}

#[test]
fn each_look_has_a_lean_frame_each_way_that_moves_only_the_top_of_the_crown() {
    let assets = Assets::of::<World>().expect("the assets load");
    for species in Species::ALL {
        let sprite = assets.sprite(species.sprite()).expect("the species' sprite");
        assert_eq!(sprite.frame_count(), FRAMES as usize, "{}'s frames", species.name());
        let (w, h) = (sprite.width(), sprite.height());
        let row = |frame: u32, y: u32| (0..w).map(|x| sprite.pixel(frame as usize, x, y)).collect::<Vec<_>>();
        for look in 0..LOOKS {
            for (lean, way) in [(LOOKS + look, -1i32), (2 * LOOKS + look, 1)] {
                let moved: Vec<u32> = (0..h).filter(|&y| row(look, y) != row(lean, y)).collect();
                assert!(!moved.is_empty(), "{} frame {lean} leans", species.name());
                assert!(moved.iter().all(|&y| y < h / 2), "{} frame {lean} moves only the crown's top: rows {moved:?}", species.name());
                // A moved row's opaque pixels are the look's a pixel to the side.
                let span = |frame: u32, y: u32| {
                    let xs: Vec<u32> = (0..w).filter(|&x| sprite.pixel(frame as usize, x, y).a > 0).collect();
                    (xs[0] as i32, *xs.last().unwrap() as i32)
                };
                let y = moved[0];
                let (a, b) = (span(look, y), span(lean, y));
                assert!(b.0 - a.0 == way || b.1 - a.1 == way, "{} frame {lean} row {y}: {a:?} to {b:?}", species.name());
            }
        }
    }
}

#[test]
fn gusts_run_west() {
    let world = world_at("clearing");
    let tuning = &world.tuning.wind;
    let x = 400.0;
    let t = (0..2000).find(|&t| wind::gust_at(tuning, t, x, 0.0).is_some_and(|(_, since)| since == 0)).expect("a gust");
    // The same front reaches a place 48 pixels west a second later, at 48
    // pixels a second.
    let later = t + (48.0 / tuning.gust_speed / DT).round() as i64;
    let (here, _) = wind::gust_at(tuning, t, x, 0.0).unwrap();
    let (there, since) = wind::gust_at(tuning, later, x - 48.0, 0.0).expect("the same gust");
    assert_eq!((there, since), (here, 0));
}

#[test]
fn on_a_breezy_day_the_trees_in_view_lean_west_in_gusts_and_stand_again() {
    let mut world = world_at("clearing");
    assert!(wind::breezy(&world));
    let first = trees_drawn(&draw_list(&world));
    let mut leaned: BTreeSet<u32> = BTreeSet::new();
    let mut stood_after: BTreeSet<u32> = BTreeSet::new();
    let mut lean_steps = Vec::new();
    for _ in 0..900 {
        hold(&mut world, Input::default(), 1);
        let drawn = trees_drawn(&draw_list(&world));
        lean_steps.push(drawn.values().filter(|(frame, _)| *frame >= LOOKS).count());
        for (id, (frame, pos)) in &drawn {
            let tree = world.trees.iter().find(|tree| tree.id == *id).unwrap();
            // The trunk stays where it stands.
            if let Some((_, at)) = first.get(id) {
                assert_eq!(pos, at, "tree {id} stays rooted");
            }
            if *frame >= LOOKS {
                // West on screen: the left lean, or the right one flipped.
                let want = if tree.look.flip { 2 * LOOKS } else { LOOKS } + tree.look.frame;
                assert_eq!(*frame, want, "tree {id} leans west");
                leaned.insert(*id);
            } else {
                assert_eq!(*frame, tree.look.frame);
                if leaned.contains(id) {
                    stood_after.insert(*id);
                }
            }
        }
    }
    assert!(leaned.len() * 2 > first.len(), "most trees in view lean in 15 s: {} of {}", leaned.len(), first.len());
    assert!(stood_after.len() * 2 > leaned.len(), "and stand again");
    let most = *lean_steps.iter().max().unwrap();
    assert!(most * 3 < first.len(), "only those a gust is passing lean at once: {most} of {}", first.len());
    assert!(lean_steps.contains(&0) || lean_steps.iter().min().unwrap() * 4 < first.len());
}

#[test]
fn streaks_of_air_run_west_over_every_figure_a_step_lighter() {
    let mut world = world_at("clearing");
    let mut seen = 0;
    let mut west = 0;
    let mut last: BTreeMap<u32, f32> = BTreeMap::new();
    for _ in 0..300 {
        hold(&mut world, Input::default(), 1);
        let list = draw_list(&world);
        let streaks = tagged(&list, STREAK_TAG);
        if let Some((_, _, id)) = streaks.first() {
            let player = index_of(&list, PLAYER_TAG, 0);
            assert!(index_of(&list, STREAK_TAG, *id) > player, "over the figures");
        }
        let mut now = BTreeMap::new();
        for (rect, blend, id) in streaks {
            assert!(blend == Blend::Lighter || rect.w >= 3.0, "a wisp a step lighter, or a long one's core");
            assert_eq!(rect.h, 1.0, "a pixel high");
            now.entry(id).or_insert(rect.x);
        }
        for (id, x) in &now {
            if let Some(before) = last.get(id) {
                assert!(x <= before, "streak {id} runs west: {before} to {x}");
                west += usize::from(x < before);
            }
        }
        seen += now.len();
        last = now;
    }
    assert!(seen > 300, "streaks in the air: {seen} over 5 s");
    assert!(west > 100);
}

#[test]
fn gusts_take_a_leaf_now_and_then_and_carry_it_west_as_it_falls() {
    let mut world = world_at("clearing");
    let mut paths: BTreeMap<u32, Vec<Vec2>> = BTreeMap::new();
    for _ in 0..900 {
        hold(&mut world, Input::default(), 1);
        for (rect, _, id) in tagged(&draw_list(&world), LEAF_TAG) {
            let path = paths.entry(id).or_default();
            if path.last() != Some(&rect.pos()) {
                path.push(rect.pos());
            }
        }
    }
    assert!(paths.len() >= 3, "leaves blown: {}", paths.len());
    for (id, path) in &paths {
        let (first, last) = (path[0], *path.last().unwrap());
        assert!(last.x < first.x, "tree {id}'s leaf blows west: {first:?} to {last:?}");
        assert!(last.y >= first.y, "and falls");
    }
}

#[test]
fn a_calm_day_is_still() {
    let mut world = world_at("clearing");
    world.clock.day = calm_day(&world);
    for _ in 0..600 {
        hold(&mut world, Input::default(), 1);
        let list = draw_list(&world);
        assert!(trees_drawn(&list).values().all(|(frame, _)| *frame < LOOKS));
        assert!(tagged(&list, STREAK_TAG).is_empty() && tagged(&list, LEAF_TAG).is_empty());
    }
}

#[test]
fn the_town_pines_sway_too() {
    let mut world = world_at("town");
    assert!(logger::town::here(&world));
    let mut leaned = false;
    let mut streaks = false;
    for _ in 0..600 {
        hold(&mut world, Input::default(), 1);
        let list = draw_list(&world);
        leaned |= trees_drawn(&list).values().any(|(frame, _)| *frame >= LOOKS);
        streaks |= !tagged(&list, STREAK_TAG).is_empty();
    }
    assert!(leaned && streaks);
}

#[test]
fn the_barns_weathervane_stands_on_its_roof_and_swings_in_a_gust() {
    let mut world = world_at("barn");
    assert!(draw_list(&world).tagged(barn::VANE_TAG).count() == 1);
    // A breezy day, some gusts on: the first is (`breezy_day`).
    let mut seen = std::collections::BTreeSet::new();
    for tick in (0..4000).step_by(10) {
        world.clock.tick = tick;
        seen.insert(barn::vane(&world));
    }
    assert_eq!(seen.into_iter().collect::<Vec<_>>(), [0, 1, 2]);
    let before = world_at("clearing");
    assert_eq!(draw_list(&before).tagged(barn::VANE_TAG).count(), 0, "no barn, no vane");
}
