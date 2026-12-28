//! Days and nights, and sleep (D10, D29): the day runs morning to morning
//! through dusk, night and dawn; the light dims to a blue night with the
//! lantern and the windows lit; sleep, from the menu from dusk until dawn,
//! fades out, skips to the next morning and rotates the oldest order off the
//! board, and the buttons do nothing while it fades.

use crate::common;

use common::{A, LEFT, RIGHT, draw_list, held, press};
use engine::prelude::*;
use logger::clock::{self, LANTERN_TAG, Part, WINDOW_TAG};
use logger::hud::{hints, line};
use logger::menu::{Offer, Tab, lines, offer};
use logger::{Event, Tuning, World};

/// The tuning at `start` with a short day these tests count in: 10 s of day,
/// 2 of dusk, 4 of night and 2 of dawn, 1080 steps, and half a second of fade
/// each way.
fn tuning(start: &str) -> Tuning {
    let mut tuning = common::tuning_at(start);
    let clock = &mut tuning.clock;
    (clock.day, clock.dusk, clock.night, clock.dawn, clock.fade) = (10.0, 2.0, 4.0, 2.0, 0.5);
    tuning
}

const DUSK: u32 = 600;
const NIGHT: u32 = 720;
const DAWN: u32 = 960;
const LENGTH: u32 = 1080;
const FADE: u32 = 30;

fn world_at(start: &str) -> World {
    World::new(1, tuning(start))
}

fn bar(world: &World) -> String {
    line(&hints(world))
}

/// The light layer's ambient in the frame, if it has one.
fn ambient(world: &World) -> Option<Color> {
    (draw_list(world).commands().iter()).find_map(|command| match command.op {
        Op::Lights { ambient, .. } => Some(ambient),
        _ => None,
    })
}

/// `at_warehouse` or `evening`, the menu opened and turned to its Sleep tab.
fn at_sleep_tab(start: &str) -> World {
    let mut world = world_at(start);
    press(&mut world, A);
    for _ in 0..4 {
        press(&mut world, RIGHT);
    }
    assert_eq!(world.menu.map(|menu| menu.tab), Some(Tab::Sleep));
    world
}

#[test]
fn a_day_runs_from_morning_through_dusk_night_and_dawn_to_morning() {
    let mut world = world_at("clearing");
    assert_eq!((world.clock.day, world.clock.tick), (1, 0));
    assert_eq!(world.tuning.clock.bounds(), [DUSK, NIGHT, DAWN, LENGTH]);
    let board = world.orders.clone();
    let mut parts = Vec::new();
    let mut events = Vec::new();
    for frame in 1..=LENGTH {
        let step = held(&mut world, Input::NONE, 1);
        let part = clock::now(&world);
        if parts.last().map(|(_, last)| *last) != Some(part) {
            parts.push((frame, part));
        }
        events.extend(step.into_iter().filter(|e| matches!(e, Event::Morning { .. })).map(|e| (frame, e)));
    }
    assert_eq!(
        parts,
        [(1, Part::Day), (DUSK, Part::Dusk), (NIGHT, Part::Night), (DAWN, Part::Dawn), (LENGTH, Part::Day)]
    );
    assert_eq!(events, [(LENGTH, Event::Morning { day: 2, slept: false })]);
    assert_eq!((world.clock.day, world.clock.tick), (2, 0));
    assert_eq!(world.orders, board, "no bookkeeping without sleep");
}

#[test]
fn the_light_dims_to_a_blue_night_with_the_lantern_and_windows_lit() {
    let mut world = world_at("clearing");
    let tuning = world.tuning.clock.clone();
    assert_eq!(ambient(&world), None, "no light layer by day");
    world.clock.tick = DUSK + 59;
    assert_eq!(draw_list(&world).tagged(LANTERN_TAG).count(), 0, "the lantern lights halfway through dusk");
    world.clock.tick = DUSK + 60;
    assert_eq!(ambient(&world), Some(tuning.dusk_ambient), "halfway through dusk, the evening's");
    assert!(draw_list(&world).tagged(LANTERN_TAG).count() >= 1);
    world.clock.tick = NIGHT + 10;
    assert_eq!(ambient(&world), Some(tuning.night_ambient));
    let list = draw_list(&world);
    // The lantern, whole (D93): round the logger's hand, reaching 48 px.
    let mut reach = 0.0_f32;
    for lantern in list.tagged(LANTERN_TAG) {
        match lantern.op {
            Op::Light { center, radius, .. } => {
                assert_eq!(center, world.player.feet() - vec2(0.0, clock::LANTERN_UP));
                reach = reach.max(radius);
            }
            _ => panic!("the lantern is a light"),
        }
    }
    assert_eq!(reach, 48.0);
    assert_eq!(list.tagged(WINDOW_TAG).count(), 2, "both windows glow");
    world.clock.tick = DAWN + 60;
    assert_eq!(ambient(&world), Some(tuning.dawn_ambient));
    world.clock.tick = LENGTH - 1;
    let late = ambient(&world).expect("nearly morning");
    assert!(late.r >= 250 && late.g >= 250 && late.b >= 250, "white again by morning: {late:?}");
    // Lit, the frame is darker and bluer than by day.
    world.clock.tick = 0;
    let day = render(&world, Overlay::Off);
    world.clock.tick = NIGHT + 10;
    let night = render(&world, Overlay::Off);
    let (x, y) = (20, 20);
    let (d, n) = (day.pixel(x, y), night.pixel(x, y));
    assert!(n.r < d.r && n.g < d.g && n.b <= d.b, "night {n:?} against day {d:?}");
}

#[test]
fn by_day_the_menu_offers_no_sleep() {
    let mut world = at_sleep_tab("at_warehouse");
    assert_eq!(offer(&world), Offer::NotTired);
    assert_eq!(bar(&world), "not till dusk  <> tab  X close");
    assert_eq!(lines(&world)[2], "> Sleep after dusk");
    assert!(press(&mut world, A).is_empty());
    assert!(world.menu.is_some() && world.clock.sleep.is_none());
}

#[test]
fn sleep_skips_to_morning_and_rotates_the_oldest_order_off_the_board() {
    let mut world = at_sleep_tab("evening");
    assert_eq!(lines(&world)[0], format!("{:<11}{:<21}{}", "WAREHOUSE", "Winter 7 dusk", "$0"));
    assert_eq!(offer(&world), Offer::Sleep);
    assert_eq!(bar(&world), "Z sleep  <> tab  X close");
    let (money, stock) = (world.money, world.stock.clone());
    let board = world.orders.clone();
    let oldest = board.iter().min_by_key(|order| order.id).unwrap().clone();
    let row = board.iter().position(|order| order.id == oldest.id).unwrap();

    let mut events = held(&mut world, A, 1);
    assert_eq!(events, [Event::Slept { day: 1 }]);
    assert!(world.menu.is_none(), "the menu shuts");
    assert_eq!(bar(&world), "", "no hints while asleep");
    // The buttons do nothing through the fade, out and in.
    let feet = world.player.feet();
    events.extend(held(&mut world, LEFT, 2 * FADE));
    assert_eq!(world.player.feet(), feet);
    assert!(world.clock.sleep.is_none(), "awake");
    let rotated = Event::OrderRotated { order: oldest.id };
    assert!(events.contains(&rotated), "{events:?}");
    assert!(events.contains(&Event::Morning { day: 2, slept: true }));
    assert_eq!((world.clock.day, world.clock.tick), (2, 0));
    // The oldest order's row holds a new one; the others stay, in their rows.
    assert_eq!(world.orders.len(), board.len());
    for (index, order) in world.orders.iter().enumerate() {
        if index == row {
            assert!(order.id > oldest.id && order.half_meters != oldest.half_meters, "{order:?}");
        } else {
            assert_eq!(*order, board[index]);
        }
    }
    assert_eq!((world.money, &world.stock), (money, &stock), "sleep costs nothing");
    held(&mut world, LEFT, 4);
    assert_ne!(world.player.feet(), feet, "and the buttons work again");
}

#[test]
fn the_world_fades_out_and_in_through_sleep() {
    let mut world = at_sleep_tab("evening");
    held(&mut world, A, 1);
    let mut darkest = 255;
    // The moon and the stars pass over the dark (D112), gone by morning.
    let sky = |world: &World| draw_list(world).tagged(clock::NIGHT_SKY_TAG).count();
    let mut stars = 0;
    for _ in 0..2 * FADE {
        held(&mut world, Input::NONE, 1);
        stars = stars.max(sky(&world));
        let light = ambient(&world).map_or(255, |color| color.r.max(color.g).max(color.b));
        darkest = darkest.min(light);
    }
    assert_eq!(darkest, 0, "black at the turn of the night");
    assert_eq!(ambient(&world), None, "morning, in full light");
    assert!(stars > 20 && sky(&world) == 0, "{stars} at the darkest");
}

#[test]
fn a_held_button_is_not_pressed_anew_on_waking() {
    let mut world = at_sleep_tab("evening");
    let events = held(&mut world, A, 2 * FADE + 10);
    assert_eq!(events.iter().filter(|e| matches!(e, Event::Slept { .. })).count(), 1);
    assert!(world.menu.is_none(), "holding `a` from the menu through sleep opens nothing");
}

#[test]
fn after_sleep_the_night_train_is_gone_and_the_next_is_due_at_the_first_time() {
    let mut world = at_sleep_tab("evening");
    world.rail.until = 1;
    held(&mut world, Input::NONE, 400);
    assert!(world.rail.train.is_some() && !world.rail.puffs.is_empty(), "a train out, puffing");
    world.clock.tick = DUSK;
    // The menu is still open on Sleep.
    held(&mut world, A, 1);
    held(&mut world, Input::NONE, 2 * FADE);
    assert!(world.rail.train.is_none() && world.rail.puffs.is_empty());
    // The line stands still while the logger sleeps, so its times keep to the clock.
    assert_eq!((world.clock.tick, world.rail.until), (0, world.tuning.rail.first_due()));
}

#[test]
fn a_lamp_shows_less_the_lighter_it_is() {
    let tuning = common::tuning_at("night").clock;
    let [_, night, dawn, end] = tuning.bounds();
    let strength = |tick: u32| logger::clock::lamp_strength(&tuning, tick);
    assert_eq!(strength((night + dawn) / 2), 1.0, "whole at night");
    let middle = strength((dawn + end) / 2);
    assert!(middle > 0.2 && middle < 0.7, "a glow at dawn: {middle}");
    assert!(strength(end - 1) < 0.1, "out by morning");
}
