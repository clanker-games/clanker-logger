//! The world's small sounds (D106): a footfall as each of the logger's feet
//! comes down, by the ground under it, none standing or at a wheel; the
//! tractor's chug at the wheel, faster driven, and the truck's steady purr,
//! opened up driven (D111); a big animal's hooves from where
//! it is, a small one's none; a gust as the wind runs by on a breezy day and
//! none on a calm one; and each one's sound short and quiet.

use crate::common;

use common::{DOWN, LEFT, RIGHT, held, world_at};
use engine::assets::Assets;
use engine::prelude::*;
use logger::ambient::{Ground, Vehicle};
use logger::animals::{self, Doing, Kind};
use logger::seasons::Season;
use logger::{Event, World, scenarios, sound, truck, wind};

fn footsteps(events: &[Event]) -> Vec<Ground> {
    (events.iter())
        .filter_map(|event| match event {
            Event::Footstep { ground } => Some(*ground),
            _ => None,
        })
        .collect()
}

fn engines(events: &[Event]) -> Vec<(Vehicle, bool)> {
    (events.iter())
        .filter_map(|event| match event {
            Event::Engine { vehicle, moving } => Some((*vehicle, *moving)),
            _ => None,
        })
        .collect()
}

fn spring(start: &str) -> World {
    let mut world = world_at(start);
    scenarios::in_season(&mut world, Season::Spring);
    world
}

#[test]
fn a_foot_comes_down_with_the_walk_and_none_standing() {
    let mut world = spring("wildlife");
    world.wildlife.animals.clear();
    let beat = 2 * world.tuning.player.walk_frame_steps;
    assert!(footsteps(&held(&mut world, Input::NONE, 120)).is_empty(), "standing, none");
    let steps = held(&mut world, DOWN, 4 * beat);
    assert_eq!(footsteps(&steps), [Ground::Soft; 4], "a foot down every {beat} steps on grass");
    // Each is one of the soft footfalls, a short, quiet sound of its own.
    assert_eq!(World::sound(&Event::Footstep { ground: Ground::Soft }), Some("step_soft"));
    assert_eq!(sound::at(&Event::Footstep { ground: Ground::Soft }), None, "the logger's own, in the middle");
}

#[test]
fn the_ground_under_the_foot_is_heard() {
    // Gravel on the west road.
    let mut world = spring("west_road");
    let steps = footsteps(&held(&mut world, LEFT, 40));
    assert!(steps.contains(&Ground::Gravel), "{steps:?}");
    // The ford's water, walked down into.
    let mut world = spring("ford");
    let steps = footsteps(&held(&mut world, DOWN, 120));
    assert!(steps.contains(&Ground::Water), "{steps:?}");
    // Grass under winter's snow.
    let mut world = world_at("wildlife");
    scenarios::in_season(&mut world, Season::Winter);
    world.wildlife.animals.clear();
    assert_eq!(footsteps(&held(&mut world, DOWN, 32)), [Ground::Snow; 2]);
    // Every ground has its own sound.
    for ground in Ground::ALL {
        assert_eq!(World::sound(&Event::Footstep { ground }), Some(ground.sound()));
    }
    assert_eq!(Ground::of("paving", Season::Spring), Ground::Stone);
    assert_eq!(Ground::of("bridge", Season::Winter), Ground::Wood);
}

#[test]
fn at_the_tractors_wheel_the_engine_chugs_faster_driven_and_no_feet_fall() {
    let mut world = spring("tractor");
    let ambient = world.tuning.ambient.clone();
    let standing = held(&mut world, Input::NONE, 4 * ambient.idle_steps);
    assert_eq!(engines(&standing), [(Vehicle::Tractor, false); 4]);
    let driven = held(&mut world, LEFT, 4 * ambient.moving_steps);
    assert_eq!(engines(&driven), [(Vehicle::Tractor, true); 4]);
    assert!(footsteps(&driven).is_empty(), "no feet at the wheel");
    assert_eq!(World::sound(&Event::Engine { vehicle: Vehicle::Tractor, moving: false }), Some("tractor_hum"));
    // On foot, none.
    let mut world = spring("clearing");
    assert!(engines(&held(&mut world, RIGHT, 120)).is_empty());
}

/// The voices the world names this frame, for the one seat, but the music's
/// (D113, `tests/music.rs`).
fn voices(world: &World) -> Vec<Voice> {
    let mut voices = Voices::new();
    world.voices(0, &mut voices);
    (voices.list().iter()).filter(|voice| !voice.sound.starts_with("music_")).copied().collect()
}

#[test]
fn the_trucks_engine_purrs_on_and_opens_up_driven() {
    // The truck's engine is a steady voice (D111), not chugs on a beat.
    let mut world = spring("driving");
    let standing = held(&mut world, Input::NONE, 60);
    assert!(engines(&standing).is_empty(), "no chugs");
    let named = voices(&world);
    assert_eq!(named.len(), 1, "{named:?}");
    assert_eq!(named[0].sound, "truck_engine");
    assert_eq!((named[0].level, named[0].pitch), (truck::ENGINE_IDLE, 1.0), "idling");
    assert_eq!(named[0].at, None, "the logger's own, in the middle");
    // An arrow opens it up over `REV_STEPS`, louder and higher, and no feet fall.
    let driven = held(&mut world, RIGHT, truck::REV_STEPS / 2);
    assert!(footsteps(&driven).is_empty(), "no feet at the wheel");
    let half = voices(&world)[0];
    assert!(half.level > truck::ENGINE_IDLE && half.level < 1.0, "{half:?}");
    held(&mut world, RIGHT, truck::REV_STEPS);
    let full = voices(&world)[0];
    assert_eq!(full.level, 1.0);
    assert!(full.pitch > half.pitch, "{full:?}");
    // Let go, it falls back to its idle.
    held(&mut world, Input::NONE, truck::REV_STEPS);
    assert_eq!(voices(&world)[0].level, truck::ENGINE_IDLE);
    // Under the map screen the world stands still, and the engine is not heard.
    world.overview = Some(logger::overview::Overview { steps: 0, page: logger::overview::Page::Map, row: 0, scroll: 0 });
    assert!(voices(&world).is_empty(), "none under the map screen");
    // On foot, none.
    let world = spring("truck_owned");
    assert!(voices(&world).is_empty(), "none on foot");
}

#[test]
fn a_big_animal_is_heard_walking_from_where_it_is_and_a_small_one_not() {
    let mut world = spring("wildlife");
    let ambient = world.tuning.ambient.clone();
    // A deer and a rabbit, each walking off.
    let feet = world.player.feet();
    world.wildlife.animals.retain(|animal| matches!(animal.kind, Kind::Deer | Kind::Rabbit) && animal.at.distance(feet) < 120.0);
    let map = world.map.clone();
    for animal in &mut world.wildlife.animals {
        // Walking off along a way that is clear, a long way.
        let ways = [vec2(1.0, 0.0), vec2(-1.0, 0.0), vec2(0.0, 1.0), vec2(0.0, -1.0)];
        let to = ([60.0, 40.0, 24.0].iter())
            .flat_map(|&far| ways.iter().map(move |&way| way * far))
            .map(|way| animal.at + way)
            .find(|&to| animals::clear_way(&map, animal.kind, animal.at, to));
        assert!(to.is_some() || animal.kind != Kind::Deer, "a clear way for the deer");
        if let Some(to) = to {
            animal.doing = Doing::Walk { to };
            animal.age = 0;
        }
    }
    let deer = (world.wildlife.animals.iter()).find(|animal| animal.kind == Kind::Deer).expect("a deer").id;
    let mut hooves = Vec::new();
    for _ in 0..ambient.walk_stride * 3 {
        let at = world.wildlife.animals.iter().find(|animal| animal.id == deer).map(|animal| animal.at);
        for event in held(&mut world, Input::NONE, 1) {
            if let Event::Hoof { x, y } = event {
                hooves.push((vec2(x, y), at));
            }
        }
    }
    assert!(!hooves.is_empty(), "the deer is heard");
    for (heard, at) in &hooves {
        let at = at.expect("the deer");
        assert!(heard.distance(at) < 2.0, "heard at {heard:?}, the deer near {at:?}");
        assert!(heard.distance(feet) < 200.0);
    }
    // Heard from its place, as the calls are.
    assert_eq!(sound::at(&Event::Hoof { x: 3.0, y: 4.0 }), Some((3.0, 4.0)));
    assert!(!logger::ambient::heavy_footed(Kind::Rabbit) && logger::ambient::heavy_footed(Kind::Moose));
}

#[test]
fn the_wind_gusts_on_a_breezy_day_and_never_on_a_calm_one() {
    let mut world = spring("clearing");
    let wind = world.tuning.wind.clone();
    world.clock.day = (world.clock.day..world.clock.day + 60).find(|&day| wind::breezy_day(&wind, day)).expect("a breezy day");
    assert!(wind::breezy(&world));
    let seconds = 60;
    let gusts = |events: Vec<Event>| events.iter().filter(|event| **event == Event::Gust).count();
    let heard = gusts(held(&mut world, Input::NONE, seconds * 60));
    let most = (seconds as f32 / wind.gust_every).ceil() as usize;
    assert!(heard >= 2 && heard <= most, "{heard} gusts in {seconds} s, at most {most}");
    // A calm day: none.
    let mut world = spring("clearing");
    let calm = (2..60).find(|&day| !wind::breezy_day(&world.tuning.wind, day)).expect("a calm day");
    world.clock.day = calm;
    assert_eq!(gusts(held(&mut world, Input::NONE, seconds * 60)), 0);
}

#[test]
fn the_small_sounds_are_short_and_quiet_under_what_happens() {
    let assets = Assets::cached(World::ASSETS).expect("the assets load");
    let energy = |name: &str| assets.sound(name).expect(name).energy.expect("an energy");
    let chop = energy("chop");
    for name in ["step_soft", "step_gravel", "step_stone", "step_wood", "step_water", "step_snow", "hoof", "tractor_hum"] {
        let sound = assets.sound(name).expect(name).sound();
        assert!(sound.seconds() < 0.6, "`{name}` lasts {} s", sound.seconds());
        assert!(energy(name) < chop - 15.0, "`{name}` at {} dB, the chop at {chop}", energy(name));
    }
    assert!(energy("gust") < chop - 12.0, "the gust well under a chop");
    // Played over and over, what they add up to in a second, the energy of a
    // play and 10 log10 of the plays, stays far under a second of chopping,
    // a chop every 20 steps, so walking and driving are never loud.
    let world = world_at("clearing");
    let tuning = &world.tuning;
    let second = |name: &str, every: u32| energy(name) + 10.0 * (60.0 / f64::from(every.max(1))).log10() as f32;
    let chopping = second("chop", 20);
    let beat = 2 * tuning.player.walk_frame_steps;
    for ground in Ground::ALL {
        let walking = second(ground.sound(), beat);
        assert!(walking < chopping - 15.0, "a second of `{}` at {walking} dB, of chopping {chopping}", ground.sound());
    }
    for vehicle in Vehicle::ALL {
        let driving = second(vehicle.sound(), tuning.ambient.moving_steps);
        assert!(driving < chopping - 12.0, "a second of `{}` at {driving} dB, of chopping {chopping}", vehicle.sound());
    }
    // The truck's engine, a voice, at its full level a second (D111): under
    // the tractor's chugs driven, and far under chopping.
    let round = assets.sound("truck_engine").expect("truck_engine").sound().seconds();
    let purring = energy("truck_engine") - 10.0 * round.log10();
    assert!(purring < chopping - 15.0, "a second of the truck's engine at {purring} dB, of chopping {chopping}");
    assert!(purring < second("tractor_hum", tuning.ambient.moving_steps), "the truck under the tractor");
    // The bright footfalls, their weight up where the ear hears best, are set
    // under the grass's dull pat so each ground is heard about alike: the snow
    // of every winter's walk, gravel, paving and the ford.
    for bright in [Ground::Snow, Ground::Gravel, Ground::Stone, Ground::Water] {
        let (at, soft) = (energy(bright.sound()), energy(Ground::Soft.sound()));
        assert!(at < soft - 5.0, "`{}` at {at} dB, the grass's at {soft}", bright.sound());
    }
    let bolting = second("hoof", tuning.ambient.flee_stride);
    assert!(bolting < chopping - 15.0, "a second of a bolting deer's hooves at {bolting} dB, of chopping {chopping}");
}
