//! The passing train (D7, D28): due on a schedule, north and south by turns;
//! the signals flash and the track is closed from its bells until it has
//! passed; it stops short of the logger, the cow or the sled on the track and
//! waits until they are clear; and its smoke shows from the warehouse door.

use crate::common;

use common::{LEFT, RIGHT, UP, draw_list, held};
use engine::prelude::*;
use logger::hud::{hints, line};
use logger::rail::{self, SIGNAL_TAG, TRAIN_TAG};
use logger::smoke::{Puff, SMOKE_LAYER_TAG, SMOKE_TAG};
use logger::scenarios::TRAIN_DUE_IN;
use logger::{Event, Facing, Tuning, World, cow, map_rect};

/// The tuning at `start` with the numbers these tests count in: the first
/// train in 2 s, after 1 s of bells, and one every 24 s, of 4 cars at 2 px a
/// step, slowing to 1 within 32 px of a stop 12 px short.
fn tuning(start: &str) -> Tuning {
    let mut tuning = common::tuning_at(start);
    let rail = &mut tuning.rail;
    (rail.first, rail.every, rail.warn) = (2.0, 24.0, 1.0);
    (rail.cars, rail.speed, rail.slow_speed) = (4, 120.0, 60.0);
    (rail.slow_within, rail.stop_gap, rail.pull_away) = (32.0, 12.0, 0.5);
    tuning.player.speed = 60.0;
    tuning.player.diagonal_speed = 60.0;
    tuning
}

fn world_at(start: &str) -> World {
    World::new(1, tuning(start))
}

/// Steps the world `steps` times with no input, every step checked, with each
/// event and the frame it came on.
fn wait(world: &mut World, steps: u32, frame: &mut u32) -> Vec<(u32, Event)> {
    let mut out = Vec::new();
    for _ in 0..steps {
        *frame += 1;
        for event in held(world, Input::NONE, 1) {
            out.push((*frame, event));
        }
    }
    out
}

fn train(world: &World) -> &logger::Train {
    world.rail.train.as_ref().expect("a train on the line")
}

fn train_rect(world: &World) -> Rect {
    rail::train_rect(train(world), &world.map, &world.tuning.rail)
}

fn bar(world: &World) -> String {
    line(&hints(world))
}

#[test]
fn the_track_is_the_two_rail_columns_the_whole_height_of_the_map() {
    let world = world_at("clearing");
    let track = rail::track(&world.map);
    assert_eq!((track.w, track.h), (16.0, map_rect(&world.map).h));
    let mut trestle = 0;
    for row in 0..world.map.height() {
        for col in 0..world.map.width() {
            let cell = Cell::new(col, row);
            let inside = track.contains(world.map.cell_rect(cell).center());
            let kind = world.map.kind(cell);
            let rail = kind == Some(rail::RAIL_KIND) || kind == Some(rail::TRESTLE_KIND);
            assert_eq!(rail, inside, "{cell:?} is {kind:?}, in the track {inside}");
            trestle += u32::from(kind == Some(rail::TRESTLE_KIND));
        }
    }
    // Over the river on a trestle (D40), a deck no one walks.
    assert!(trestle >= 12, "{trestle} cells of trestle");
    assert!(world.map.kinds().iter().any(|kind| kind.name == rail::TRESTLE_KIND && kind.solid));
    assert_eq!(world.map.spawns_of(rail::SIGNAL_SPAWN).count(), 2);
}

#[test]
fn trains_pass_on_schedule_north_and_south_by_turns() {
    let mut world = world_at("clearing");
    let mut frame = 0;
    // Each frame the nose first reaches the crossing, and each event.
    let mut reached = Vec::new();
    let mut events = Vec::new();
    while frame < 60 * 52 {
        events.extend(wait(&mut world, 1, &mut frame));
        if let Some(train) = &world.rail.train
            && rail::to_crossing(train, &world.map) <= 0.0
            && reached.last().is_none_or(|(_, heading)| *heading != train.heading)
        {
            reached.push((frame, train.heading));
        }
    }
    let at = logger::rail::crossing(&world.map);
    let rail: Vec<(u32, Event)> = (events.into_iter())
        .filter(|(_, event)| matches!(event, Event::TrainDue { .. } | Event::TrainPassed { .. }))
        .collect();
    let due = |heading| Event::TrainDue { heading, x: at.x, y: at.y };
    // The south train, from the edge nearer the crossing, rings 1 s off the map
    // and enters at 2 s, on frame 120; it runs the map's height and its own 150
    // px at 2 px a step, the last step that many frames on, less one.
    let height = map_rect(&world.map).h as u32;
    let run = (height + 150) / 2 - 1;
    // The north train comes out at 26 s and runs on at once, silent, until its
    // nose is as far from the crossing as the south train's was when it rang.
    let ring = rail::ring_distance(&world.map, &world.tuning.rail) as u32;
    let up_due = 60 + 1440 + (height - at.y as u32 - ring).div_ceil(2);
    let (down, up) = (Facing::Down, Facing::Up);
    assert_eq!(
        rail,
        [
            (60, due(down)),
            (120 + run, Event::TrainPassed { heading: down }),
            (up_due, due(up)),
            (60 + 1440 + run, Event::TrainPassed { heading: up }),
            (60 + 2880, due(down)),
        ]
    );
    // Either way, the bells ring as long before it reaches the crossing.
    let lead = |heading, due: u32| reached.iter().find(|(_, h)| *h == heading).map(|(f, _)| f - due);
    let (south, north) = (lead(down, 60).unwrap(), lead(up, up_due).unwrap());
    assert!(south.abs_diff(north) <= 1, "south {south} frames, north {north}");
    assert!(height - at.y as u32 > ring, "the north train enters silently on this map");
}

#[test]
fn the_train_enters_from_past_the_map_and_runs_two_pixels_a_step_on_the_rails() {
    let mut world = world_at("train_due");
    let mut frame = 0;
    wait(&mut world, TRAIN_DUE_IN, &mut frame);
    let area = map_rect(&world.map);
    let track = rail::track(&world.map);
    assert!(train_rect(&world).bottom() <= area.y, "it is due unseen, past the map's top");
    let mut last = train(&world).nose;
    let mut on_map = 0;
    while world.rail.train.is_some() {
        let rect = train_rect(&world);
        assert!(track.contains_rect(Rect::new(rect.x, track.y, rect.w, track.h)), "{rect:?} is on the rails");
        wait(&mut world, 1, &mut frame);
        if let Some(train) = &world.rail.train {
            assert!(train.nose - last == 0 || train.nose - last == 2, "it moved {}", train.nose - last);
            last = train.nose;
            on_map += u32::from(train_rect(&world).overlaps(area));
        }
    }
    assert!(on_map > 300, "it was on the map {on_map} steps");
}

#[test]
fn the_signals_flash_while_a_train_is_due_or_passing() {
    let mut world = world_at("train_due");
    let frames = |world: &World| -> Vec<u32> {
        (draw_list(world).tagged(SIGNAL_TAG))
            .map(|command| match command.op {
                Op::Sprite { frame, .. } => frame,
                _ => panic!("a signal is a sprite"),
            })
            .collect()
    };
    assert_eq!(frames(&world), [0, 0], "dark while the track is open");
    let mut frame = 0;
    wait(&mut world, TRAIN_DUE_IN + 5, &mut frame);
    let lit = frames(&world);
    assert!(lit.iter().all(|&f| f > 0) && lit[0] != lit[1], "lit by turns: {lit:?}");
    wait(&mut world, rail::FLASH_STEPS, &mut frame);
    assert_eq!(frames(&world), [lit[1], lit[0]], "and the lamps swap");
    while world.rail.train.is_some() {
        wait(&mut world, 1, &mut frame);
    }
    assert_eq!(frames(&world), [0, 0], "dark again once it has passed");
}

#[test]
fn the_closed_track_holds_the_logger_back_until_the_train_has_passed() {
    let mut world = world_at("train_due");
    let mut frame = 0;
    wait(&mut world, TRAIN_DUE_IN, &mut frame);
    assert!(world.rail.closed());
    held(&mut world, RIGHT, 60);
    let track = rail::track(&world.map);
    let body = world.player.body.rect();
    assert_eq!(body.right(), track.x, "stopped flush at the track's edge");
    assert_eq!(bar(&world), "train passing");
    // Pressing up and right, they slide north along the edge.
    let y = world.player.body.y;
    held(&mut world, Input { up: true, right: true, ..Input::NONE }, 4);
    assert_eq!((world.player.body.rect().right(), world.player.body.y), (track.x, y - 4));
    held(&mut world, Input { down: true, right: true, ..Input::NONE }, 4);
    while world.rail.closed() {
        held(&mut world, RIGHT, 1);
        assert!(!world.player.body.rect().overlaps(track), "on the track while it is closed");
    }
    // It opens once the tail is past the crossing, the train still on the map.
    let tail = train_rect(&world).y;
    assert!(tail > logger::rail::crossing(&world.map).y + rail::CLEAR - 2.0, "tail at {tail}");
    assert!(train_rect(&world).bottom() < map_rect(&world.map).bottom());
    held(&mut world, Input::NONE, 1);
    assert_eq!(bar(&world), "Enter map");
    held(&mut world, RIGHT, 8);
    assert!(world.player.body.rect().overlaps(track), "open again, they walk onto it");
}

#[test]
fn the_train_stops_short_of_the_logger_and_goes_on_once_they_step_off() {
    let mut world = world_at("on_track");
    let mut frame = 0;
    let events = wait(&mut world, TRAIN_DUE_IN + 600, &mut frame);
    assert!(events.iter().any(|(_, event)| matches!(event, Event::TrainHeld { .. })));
    let body = world.player.body.rect();
    assert_eq!(body.y as i32 - train(&world).nose, 12, "it stands 12 px short of them");
    // Walking along the closed track is allowed, but not into the train.
    held(&mut world, UP, 30);
    assert_eq!(world.player.body.rect().y as i32, train(&world).nose, "they stop at the engine");
    held(&mut world, LEFT, 12);
    assert!(!world.player.body.rect().overlaps(rail::track(&world.map)), "off the track");
    let mut passed = false;
    for _ in 0..1200 {
        passed |= wait(&mut world, 1, &mut frame).iter().any(|(_, e)| matches!(e, Event::TrainPassed { .. }));
        if passed {
            break;
        }
    }
    assert!(passed, "it went on and passed");
}

#[test]
fn the_train_waits_for_the_cow_and_its_sled_on_the_track() {
    let mut world = world_at("cow_on_track");
    let mut frame = 0;
    wait(&mut world, TRAIN_DUE_IN + 600, &mut frame);
    // The logger steps off the track; the cow and sled, behind them on the
    // trail, are still on it, and the train comes on only as they leave it.
    let track = rail::track(&world.map);
    let mut held_for_the_cow = false;
    for _ in 0..80 {
        held(&mut world, LEFT, 1);
        let logger_off = !world.player.body.rect().overlaps(track);
        let train = train(&world);
        held_for_the_cow |= logger_off && train.moved == 0 && !rail::on_track(&world).is_empty();
    }
    assert!(held_for_the_cow, "it waited for the cow and sled after the logger was off");
    let cow = world.cow.as_ref().unwrap();
    assert!(!cow::body_at(cow.at()).overlaps(track) && !cow.sled_rect(&world.tuning.cow).overlaps(track));
    while world.rail.train.is_some() {
        wait(&mut world, 1, &mut frame);
    }
}

#[test]
fn its_smoke_shows_from_the_warehouse_door() {
    let mut world = world_at("clearing");
    let view = logger::camera::view(world.camera);
    let mut frame = 0;
    let (mut smoke, mut train) = (0, 0);
    for _ in 0..60 * 16 {
        wait(&mut world, 1, &mut frame);
        let list = draw_list(&world);
        smoke += u32::from(list.tagged(SMOKE_TAG).next().is_some());
        train += u32::from(list.tagged(TRAIN_TAG).next().is_some());
    }
    assert_eq!(world.camera, view.pos(), "the logger stood at the door");
    assert_eq!(train, 0, "the train itself is out of view");
    assert!(smoke > 60, "smoke was in view on {smoke} frames");
}

#[test]
fn old_smoke_breaks_up_as_it_drifts() {
    let mut world = world_at("train_due");
    let life = f64::from(world.tuning.rail.smoke_life) * 60.0;
    let here = logger::camera::view(world.camera).center();
    // Each where it is over the middle of the view at its age, up to its rise.
    let puff = |age: f64| Puff {
        from: here + vec2(world.tuning.rail.smoke_drift, world.tuning.rail.smoke_rise) * (life * age / 6000.0) as f32,
        age: (life * age / 100.0) as u32,
        drift: vec2(1.0, 0.0),
        size: 1.0,
    };
    let gone = |world: &World| -> Vec<f32> {
        (draw_list(world).tagged(SMOKE_LAYER_TAG))
            .filter_map(|command| match &command.op {
                Op::EndLayer { effects } => effects.iter().find_map(|effect| match effect {
                    Effect::Dissolve { t, .. } => Some(*t),
                    _ => None,
                }),
                _ => None,
            })
            .collect()
    };
    let [young, old, spent] = [puff(20.0), puff(45.0), puff(90.0)];
    world.rail.puffs = vec![young];
    assert_eq!(gone(&world), Vec::<f32>::new(), "young smoke is whole");
    world.rail.puffs = vec![spent, old, young];
    let seen = gone(&world);
    assert!(seen.len() == 2 && seen[0] > seen[1] && seen[1] > 0.0, "the oldest under, with the most holes: {seen:?}");
}

/// The voices the world names this frame, for the one seat, but the music's
/// (D113, `tests/music.rs`).
fn voices(world: &World) -> Vec<Voice> {
    let mut voices = Voices::new();
    world.voices(0, &mut voices);
    (voices.list().iter()).filter(|voice| !voice.sound.starts_with("music_")).copied().collect()
}

#[test]
fn a_train_going_by_rumbles_from_where_it_is_and_quieter_stopped() {
    // None before it is on the map, through its bells.
    let mut world = world_at("train_due");
    assert!(voices(&world).is_empty(), "no train, no rumble");
    let mut frame = 0;
    let mut heard = None;
    for _ in 0..TRAIN_DUE_IN + 600 {
        wait(&mut world, 1, &mut frame);
        let named = voices(&world);
        let on_map = world.rail.train.as_ref().is_some_and(|train| train.bells == 0);
        assert_eq!(named.len(), usize::from(on_map), "a rumble while the train is on the map, none else");
        if let Some(voice) = named.first() {
            assert_eq!(voice.sound, "train_rumble");
            // From the point of the train nearest the ear, on it.
            let (x, y) = voice.at.expect("a place");
            let on = train_rect(&world);
            let within = (on.x..=on.right()).contains(&x) && (on.y..=on.bottom()).contains(&y);
            assert!(within, "at ({x}, {y}), the train {on:?}");
            if train(&world).moved == 2 {
                heard = Some(voice.level);
            }
        }
    }
    assert_eq!(heard, Some(1.0), "at full level at full speed");
    // Held short of the logger on the track, it still rumbles, quieter and lower.
    let mut world = world_at("on_track");
    let mut frame = 0;
    let events = wait(&mut world, TRAIN_DUE_IN + 600, &mut frame);
    assert!(events.iter().any(|(_, event)| matches!(event, Event::TrainHeld { .. })));
    let named = voices(&world);
    assert_eq!(named.len(), 1);
    assert_eq!(named[0].level, rail::RUMBLE_STILL, "stopped, quieter");
    assert!(named[0].pitch < 1.0, "and lower");
    // Under the map screen the world stands still, and so is the rumble gone.
    world.overview = Some(logger::overview::Overview { steps: 0, page: logger::overview::Page::Map, row: 0, scroll: 0 });
    assert!(voices(&world).is_empty(), "none under the map screen");
}
