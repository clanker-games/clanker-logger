//! The ending (D115): the logger's place at Mabel and Otto's vows, offered in
//! the church's yard on a morning the town waits; the bell, everyone's word,
//! the page of what was built and the credits; the clock standing still
//! through it all, and the game going on after; once a game, kept in a save.

use crate::common;

use common::{A, B, DOWN, LEFT, draw_list, held, no_calls, press, world_at};
use engine::prelude::*;
use logger::camera::{VIEW_H, VIEW_W};
use logger::ending::{self, Beat, CREDITS, FADE, LINES};
use logger::folk::{self, BOX, BOX_COLUMNS, Listener, Say, Who};
use logger::hud::{hints, line};
use logger::menu::Tab;
use logger::projects::{self, Project};
use logger::quests::Quest;
use logger::{Event, Facing, Player, World, town};

fn beat(world: &World) -> Option<Beat> {
    world.ending.map(|ending| ending.beat)
}

/// Steps with nothing held until the ending is at `to`, and what happened.
fn until(world: &mut World, to: Beat) -> Vec<Event> {
    let mut events = Vec::new();
    for _ in 0..600 {
        if beat(world) == Some(to) {
            return events;
        }
        events.extend(held(world, Input::NONE, 1));
        world.check_invariants().unwrap();
    }
    panic!("never at {to:?}, at {:?}", beat(world));
}

fn strokes(events: &[Event]) -> usize {
    events.iter().filter(|event| matches!(event, Event::ChurchBell { .. })).count()
}

#[test]
fn the_plan_s_check_it_plays_from_the_logger_s_place_to_walking_free_with_the_clock_where_it_was() {
    let mut world = world_at("vows");
    assert_eq!(line(&hints(&world)), "Z take your place");
    held(&mut world, Input::NONE, 2);
    assert!(logger::tips::shown(&world).is_some(), "they wait for you");
    let (tick, day, money) = (world.clock.tick, world.clock.day, world.money);
    press(&mut world, A);
    let tick = tick + 1;
    assert_eq!(world.clock.tick, tick);
    assert_eq!(beat(&world), Some(Beat::In));
    let mut events = until(&mut world, Beat::Bell);
    // In their place, between the two at the door, everyone in sight.
    let place = world.town.map.spawns_of(projects::YARD).nth(ending::PLACE).unwrap();
    let feet = world.town.map.cell_rect(place);
    assert_eq!(world.player.feet(), vec2(feet.center().x, feet.bottom()));
    assert_eq!(world.player.facing, Facing::Up);
    for body in (world.town.folk.iter()).map(|folk| folk.feet).chain([(feet.center().x as i32, feet.bottom() as i32)]) {
        let at = vec2(body.0 as f32, body.1 as f32) - world.camera;
        assert!(at.y < BOX.y && at.y > 24.0 && at.x > 0.0 && at.x < VIEW_W, "{at:?} is hidden by the talk box or off the screen");
    }
    events.extend(until(&mut world, Beat::Line(0)));
    assert_eq!(strokes(&events), projects::BELL_STROKES as usize);
    // Each line in turn, two of the box's at most, by whoever says it.
    for (index, (who, said)) in LINES.into_iter().enumerate() {
        assert_eq!(beat(&world), Some(Beat::Line(index as u32)));
        let talk = world.town.talk.expect("the box is open");
        assert_eq!((talk.who, talk.say), (who, Say::Vows(index as u32)));
        assert_eq!(talk.text(&world), said);
        assert!(talk.lines(&world).len() <= 2, "{said:?} is longer than the box");
        assert_eq!(line(&hints(&world)), "Z next  X skip");
        // It waits to be read.
        held(&mut world, Input::NONE, 40);
        assert_eq!(beat(&world), Some(Beat::Line(index as u32)));
        press(&mut world, A);
    }
    assert_eq!(beat(&world), Some(Beat::Out));
    assert!(world.in_play(0), "the words are play");
    assert_eq!(world.town.talk, None);
    let events = until(&mut world, Beat::Built);
    assert!(events.contains(&Event::EndingPage { page: 0 }));
    // The pages wait for a press, and that is no time played (D122).
    assert!(!world.in_play(0));
    press(&mut world, A);
    assert_eq!(beat(&world), Some(Beat::Credits));
    assert!(!world.in_play(0));
    assert!(projects::vows_wait(&world), "not kept until it is over");
    press(&mut world, A);
    assert_eq!(beat(&world), Some(Beat::Back));
    assert!(world.in_play(0));
    // A press is two steps, the second of them of the fade already.
    held(&mut world, Input::NONE, FADE - 1);
    assert_eq!(world.ending, None);
    assert_eq!(world.projects.vows, Some(day));
    assert_eq!((world.clock.tick, world.clock.day, world.money), (tick, day, money), "all as it was");
    assert_eq!(logger::tips::shown(&world), None, "nobody waits any more");
    // Free to walk, and not asked again that morning.
    let feet = world.player.feet();
    held(&mut world, DOWN, 10);
    assert!(world.player.feet().y > feet.y);
    assert!(!ending::offered(&world));
    world.check_invariants().unwrap();
}

#[test]
fn b_skips_to_the_pages_from_the_bell_and_from_any_word() {
    for word in [None, Some(3)] {
        let mut world = world_at("vows");
        press(&mut world, A);
        until(&mut world, Beat::Bell);
        for _ in 0..word.map_or(0, |word| word + 1) {
            press(&mut world, A);
        }
        assert_eq!(beat(&world), Some(word.map_or(Beat::Bell, Beat::Line)));
        press(&mut world, B);
        assert_eq!(beat(&world), Some(Beat::Out));
        until(&mut world, Beat::Built);
        press(&mut world, B);
        press(&mut world, B);
        held(&mut world, Input::NONE, FADE);
        assert_eq!(world.projects.vows, Some(world.clock.day), "skipped is been to");
    }
}

#[test]
fn it_is_offered_in_the_yard_and_by_the_two_at_the_door_on_a_morning_the_town_waits() {
    let mut world = world_at("church_built");
    assert!(!ending::offered(&world), "not from the lane");
    // Walked to from the lane, Otto.
    held(&mut world, DOWN, 24);
    held(&mut world, LEFT, 90);
    assert_eq!(folk::ahead(&world), Some(Listener::Folk(Who::Otto)));
    assert_eq!(line(&hints(&world)), "Z take your place");
    // An ask of his taken is for later.
    world.quests.taken.push(Quest::Garden);
    let events = no_calls(press(&mut world, A));
    assert!(!events.iter().any(|event| matches!(event, Event::Reminded { .. })), "{events:?}");
    assert_eq!(beat(&world), Some(Beat::In));
    // Someone else in the yard is talked to.
    let mut world = world_at("church_built");
    let teo = folk::spot_cell(&world.town.map, Who::Teo, projects::church_spot(&world, Who::Teo));
    world.player = Player::on_cell(&world.town.map, Cell::new(teo.col + 1, teo.row));
    world.player.facing = Facing::Left;
    assert_eq!(folk::ahead(&world), Some(Listener::Folk(Who::Teo)));
    assert!(!ending::offered(&world));
    // Not after noon, nor once they have been, nor with the two on their way.
    let at = |change: &dyn Fn(&mut World)| {
        let mut world = world_at("vows");
        change(&mut world);
        ending::offered(&world)
    };
    assert!(at(&|_| ()));
    assert!(!at(&|world| world.clock.tick = (projects::VOWS_UNTIL * 60.0) as u32));
    assert!(!at(&projects::keep_vows));
    assert!(!at(&|world| world.town.folk = folk::settle(world, 0)));
}

#[test]
fn a_game_has_it_once_and_a_save_keeps_that() {
    let mut world = world_at("vows");
    press(&mut world, A);
    until(&mut world, Beat::Bell);
    press(&mut world, B);
    until(&mut world, Beat::Built);
    press(&mut world, A);
    press(&mut world, A);
    held(&mut world, Input::NONE, FADE);
    let save = world.save().expect("the game saves");
    let loaded = World::load(1, common::tuning_at("clearing"), &save).unwrap();
    assert!(!projects::vows_wait(&loaded));
    assert_eq!(loaded.ending, None);
    // Rosa's hope has come true, and the rest of her talk is as it was.
    let lines = folk::lines(&loaded, Who::Rosa);
    assert!(lines.contains(&folk::HOPE_COME_TRUE) && !lines.contains(&folk::HOPE));
    let before = folk::lines(&world_at("vows"), Who::Rosa);
    assert!(before.contains(&folk::HOPE) && !before.contains(&folk::HOPE_COME_TRUE));
    assert!(folk::wrap(folk::HOPE_COME_TRUE, BOX_COLUMNS).len() <= 2);
}

#[test]
fn the_pages_fit_the_screen_and_count_what_is_in_the_save() {
    let mut world = world_at("vows");
    // The two asks the nursery took off the board are not counted against it.
    assert_eq!(ending::counts(&world).map(|(_, have, of)| (have, of)), [(18, 20), (11, 18), (5, 12)]);
    world.quests.done.retain(|quest| !matches!(quest, Quest::Oaks | Quest::Maples));
    assert_eq!(ending::counts(&world)[0], ("Asks done", 16, 18));
    press(&mut world, A);
    until(&mut world, Beat::Bell);
    press(&mut world, B);
    for page in [Beat::Built, Beat::Credits] {
        if page == Beat::Built {
            until(&mut world, page);
        } else {
            press(&mut world, A);
        }
        assert_eq!(beat(&world), Some(page));
        let list = draw_list(&world);
        let screen = Rect::new(0.0, 0.0, VIEW_W, VIEW_H - 11.0);
        let mut words = 0;
        for command in list.tagged(ending::PAGE_TAG) {
            if let Op::Text { pos, text, .. } = &command.op {
                let bounds = Rect::new(pos.x, pos.y, 8.0 * text.len() as f32, 8.0);
                assert!(screen.contains_rect(bounds), "{text:?} at {pos:?} is off the page");
                words += 1;
            }
        }
        assert!(words >= 5, "{words} lines on the page");
    }
    assert!(CREDITS.contains(&"Made on Clanker Engine") && CREDITS.contains(&"by Matthew Holmes"));
}

#[test]
fn the_credits_name_everyone_whose_recordings_the_game_plays() {
    let credits = include_str!("../CREDITS.txt");
    for entry in credits.lines().filter(|entry| entry.starts_with("assets/")) {
        let by = entry.split(" by ").nth(1).and_then(|rest| rest.split([',']).next()).expect("an entry says who by");
        assert!(CREDITS.contains(&by), "the credits leave out {by:?}");
    }
}

#[test]
fn with_nothing_left_to_ask_the_board_says_thank_you() {
    let mut world = world_at("vows");
    let bare = |world: &World| logger::menu::line(&logger::menu::rows(world, Tab::Asks)[0]);
    world.quests.done = Quest::ALL.to_vec();
    assert!(town::here(&world) && logger::menu::notices(&world).is_empty());
    assert!(bare(&world).contains("Nothing posted yet."), "not before the ending");
    projects::keep_vows(&mut world);
    assert!(bare(&world).contains("Nothing to ask. Only thank you."));
    world.projects.built.retain(|&(project, _)| project != Project::Nursery);
    assert!(!ending::nothing_to_ask(&world));
}
