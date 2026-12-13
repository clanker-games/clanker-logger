//! The map screen (D52): `start` opens it and stops the world, `start` or `b`
//! closes it, it opens only where it can, it draws the map's cells as they are
//! now, and it marks the logger on the map or in the town's box.

mod common;

use common::{draw_list, hold, index_of, world_at};
use engine::prelude::*;
use logger::hud::{self, HUD_TAG};
use logger::overview::{self, MAP_AT, Mark};
use logger::quests::Quest;
use logger::{World, river, town};

const START: Input = Input { start: true, ..Input::NONE };
const BACK: Input = Input { b: true, ..Input::NONE };
const RIGHT: Input = Input { right: true, ..Input::NONE };

/// A fresh press of `input`, then a step with nothing held.
fn tap(world: &mut World, input: Input) {
    hold(world, input, 1);
    hold(world, Input::NONE, 1);
}

/// The rect of the first command tagged with a mark's id.
fn mark_rect(world: &World, mark: Mark) -> Rect {
    let list = draw_list(world);
    let mut rects = (list.tagged(HUD_TAG))
        .filter(|command| command.tag.is_some_and(|tag| tag.id == mark.id()))
        .filter_map(|command| match command.op {
            Op::Rect { rect, .. } => Some(rect),
            _ => None,
        });
    // The ring first, then the mark inside it.
    rects.next().expect("a ring");
    rects.next().expect("a mark")
}

/// The hint bar's line.
fn line(world: &World) -> String {
    hud::line(&hud::hints(world))
}

#[test]
fn start_opens_the_map_and_start_or_b_closes_it() {
    let mut world = world_at("clearing");
    assert!(!overview::open(&world));
    hold(&mut world, START, 1);
    assert!(overview::open(&world));
    // Held on, `start` does not close it again.
    hold(&mut world, START, 30);
    assert!(overview::open(&world));
    hold(&mut world, Input::NONE, 1);
    tap(&mut world, START);
    assert!(!overview::open(&world));
    tap(&mut world, START);
    tap(&mut world, BACK);
    assert!(!overview::open(&world));
}

#[test]
fn the_world_stands_still_while_it_is_open() {
    let mut world = world_at("train_due");
    tap(&mut world, START);
    let (clock, rail, wildlife, body) = (
        world.clock.clone(),
        world.rail.clone(),
        world.wildlife.clone(),
        world.player.body,
    );
    hold(&mut world, RIGHT, 300);
    assert_eq!(world.clock, clock, "the clock stopped");
    assert_eq!(world.rail, rail, "the train stopped");
    assert_eq!(world.wildlife, wildlife, "the animals stopped");
    assert_eq!(world.player.body, body, "the logger stood still");
    // Closed, all of it goes on.
    hold(&mut world, Input::NONE, 1);
    tap(&mut world, START);
    hold(&mut world, RIGHT, 60);
    assert_ne!(world.clock, clock);
    assert_ne!(world.player.body, body);
}

#[test]
fn it_opens_only_with_no_menu_and_not_asleep() {
    let mut world = world_at("menu");
    tap(&mut world, START);
    assert!(!overview::open(&world), "not over the warehouse's menu");
    assert!(world.menu.is_some(), "and the menu is left as it was");

    // On the trip to town, the buttons do nothing.
    let mut world = world_at("west_road");
    let left = Input { left: true, ..Input::NONE };
    for _ in 0..120 {
        if town::traveling(&world) {
            break;
        }
        hold(&mut world, left, 1);
    }
    assert!(town::traveling(&world), "the trip began");
    hold(&mut world, Input { start: true, left: true, ..Input::NONE }, 1);
    assert!(!overview::open(&world), "not on the trip to town");
}

#[test]
fn the_logger_is_marked_where_they_stand() {
    let mut world = world_at("clearing");
    tap(&mut world, START);
    let feet = world.player.feet();
    let expected = MAP_AT + vec2((feet.x / 16.0).floor(), (feet.y / 16.0).floor());
    let mark = mark_rect(&world, Mark::You);
    assert!(mark.contains(expected), "{mark:?} round {expected:?}");

    // In town, the mark is in the town's box, west of the map.
    let mut world = world_at("town");
    tap(&mut world, START);
    let at = overview::town_at(&world);
    let size = vec2(world.town.map.width() as f32 / 2.0, world.town.map.height() as f32 / 2.0);
    let town_box = Rect::new(at.x, at.y, size.x, size.y);
    let mark = mark_rect(&world, Mark::You);
    assert!(town_box.contains(mark.center()), "{mark:?} in {town_box:?}");
    assert!(town_box.right() < MAP_AT.x, "the town is west of the map");
}

#[test]
fn the_cow_and_the_truck_are_marked_once_bought() {
    let mut world = world_at("clearing");
    tap(&mut world, START);
    let list = draw_list(&world);
    for mark in [Mark::Cow, Mark::Truck] {
        let tagged = list.tagged(HUD_TAG).any(|command| command.tag.is_some_and(|tag| tag.id == mark.id()));
        assert!(!tagged, "no {mark:?} before it is bought");
    }
    for (start, mark) in [("cow_owned", Mark::Cow), ("truck_owned", Mark::Truck)] {
        let mut world = world_at(start);
        tap(&mut world, START);
        mark_rect(&world, mark);
    }
}

#[test]
fn the_places_are_marked() {
    let mut world = world_at("clearing");
    tap(&mut world, START);
    for mark in [Mark::Home, Mark::Town, Mark::Fork, Mark::Landing, Mark::Ford, Mark::Bridge, Mark::Station, Mark::Cabin, Mark::Mill] {
        mark_rect(&world, mark);
    }
}

#[test]
fn the_map_is_drawn_from_its_cells_as_they_are() {
    let mut world = world_at("bridge");
    let gap = Color::hex(0x1e3658);
    let deck = Color::hex(0x85603f);
    let colors = |world: &World| -> Vec<Color> { overview::runs(&world.map).iter().map(|run| run.3).collect() };
    let before = colors(&world);
    assert!(before.contains(&gap), "the broken bridge's gap shows");
    let decks = before.iter().filter(|&&color| color == deck).count();
    river::repair(&mut world);
    let after = colors(&world);
    assert!(!after.contains(&gap), "repaired, the gap is gone");
    assert!(after.iter().filter(|&&color| color == deck).count() >= decks);
    // Grass is the map's ground, under the runs, and no run is grass.
    assert!(!after.contains(&Color::hex(0x4a7840)));
    // Small enough to draw each frame.
    assert!(after.len() < 8000, "{} runs", after.len());
}

#[test]
fn it_is_drawn_after_the_world_and_under_the_hint_bar() {
    let mut world = world_at("clearing");
    tap(&mut world, START);
    let list = draw_list(&world);
    let screen = index_of(&list, HUD_TAG, overview::OVERVIEW_ID);
    let bar = index_of(&list, HUD_TAG, 0);
    assert!(screen < bar, "the hint bar is drawn over the map screen");
    let commands = list.commands();
    assert!(commands[screen..].iter().all(|c| c.debug || c.tag.is_some_and(|tag| tag.kind == HUD_TAG)));
}

#[test]
fn the_hint_bar_names_the_map() {
    let mut world = world_at("clearing");
    assert_eq!(line(&world), "Enter map", "on the first day, with nothing else to do");
    tap(&mut world, START);
    assert_eq!(line(&world), "Enter/X close  <> page");
    tap(&mut world, START);
    world.clock.day = 2;
    assert_eq!(line(&world), "", "not after the first day");
}

/// Every text the map screen draws, with its place.
fn texts(world: &World) -> Vec<(Vec2, String, u32)> {
    (draw_list(world).tagged(HUD_TAG))
        .filter_map(|command| match &command.op {
            Op::Text { pos, text, .. } => Some((*pos, text.clone(), command.tag.map_or(0, |tag| tag.id))),
            _ => None,
        })
        .collect()
}

#[test]
fn the_asks_taken_are_listed_under_the_town() {
    // None taken, no list.
    let mut world = world_at("square");
    tap(&mut world, START);
    assert!(overview::asks(&world).is_empty());
    assert!(texts(&world).iter().all(|(_, _, id)| *id != overview::ASKS_ID));
    // Mabel's fence taken with its three posts in the arms: ready.
    let mut world = world_at("delivering");
    world.quests.taken.push(Quest::Window);
    tap(&mut world, START);
    let lines: Vec<String> = overview::asks(&world).into_iter().map(|(text, _)| text).collect();
    assert_eq!(lines[0], "Asks");
    assert_eq!(lines[1], "Mabel      ready");
    assert_eq!(lines[2], " 3 Fence posts");
    assert!(lines[3].starts_with("June") && lines[3].ends_with("0/1"), "{lines:?}");
    assert_eq!(lines.len(), 5);
    // Drawn under the town's box, west of the map, each line inside the panel.
    let town_bottom = overview::town_at(&world).y + world.town.map.height().div_ceil(overview::CELLS) as f32;
    let asks: Vec<(Vec2, String, u32)> = texts(&world).into_iter().filter(|(_, _, id)| *id == overview::ASKS_ID).collect();
    assert_eq!(asks.len(), lines.len());
    for (pos, text, _) in &asks {
        let glyphs = Rect::new(pos.x, pos.y, 8.0 * text.len() as f32, 8.0);
        assert!(pos.y > town_bottom, "`{text}` is under the town's box");
        assert!(glyphs.right() < MAP_AT.x - 1.0, "`{text}` is west of the map");
        assert!(overview::PANEL.contains_rect(glyphs), "`{text}` is inside the panel");
    }
    assert!(lines.iter().all(|line| line.len() <= overview::ASKS_COLUMNS));
}

#[test]
fn the_key_keeps_inside_the_panel_with_everything_owned() {
    // The cow, the truck and the tractor, the giant oaks (D87) and the
    // bridge out: two rows.
    let mut world = world_at("barn");
    let cow = world_at("cow_owned").cow;
    let truck = world_at("truck_owned").truck;
    world.cow = cow;
    world.truck = truck;
    world.bought.extend([logger::Item::Cow, logger::Item::Truck]);
    tap(&mut world, START);
    let key = overview::key_at(&world);
    assert_eq!(key.len(), 7);
    for (x, y, _, text) in &key {
        let glyphs = Rect::new(x + 8.0, *y, 8.0 * text.len() as f32, 8.0);
        assert!(overview::PANEL.contains_rect(glyphs), "`{text}` at {x},{y} leaves the panel");
    }
    let mut rows: Vec<f32> = key.iter().map(|(_, y, _, _)| *y).collect();
    rows.dedup();
    assert_eq!(rows.len(), 2);
}
