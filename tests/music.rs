//! The music (D113): a tune for the season, the night and the town, each
//! played once and followed by quiet, fading where the logger or the hour moves
//! on, and the list of them that the player's menu turns down apart.

use crate::common;

use common::{hold, world_at};
use engine::assets::Assets;
use engine::prelude::*;
use logger::music::{self, Tune};
use logger::town::Place;
use logger::{World, clock, save, seasons};

const A: Input = Input { a: true, ..Input::NONE };
const START: Input = Input { start: true, ..Input::NONE };

fn secs(seconds: f32) -> u32 {
    (seconds * 60.0).round() as u32
}

/// One press and let go.
fn tap(world: &mut World, input: Input) {
    hold(world, input, 1);
    hold(world, Input::NONE, 1);
}

/// The music's voices this frame.
fn heard(world: &World) -> Vec<Voice> {
    let mut voices = Voices::new();
    world.voices(0, &mut voices);
    (voices.list().iter()).filter(|voice| voice.sound.starts_with("music_")).copied().collect()
}

/// `world` stepped until a tune begins, and the steps it took.
fn begins(world: &mut World) -> (Tune, u32) {
    for step in 1..=secs(200.0) {
        hold(world, Input::NONE, 1);
        if let Some(tune) = world.music.tune {
            return (tune, step);
        }
    }
    panic!("no tune in 200 s");
}

/// The first tune heard from `start` at home on the first day of `season`.
fn on(season: seasons::Season) -> Tune {
    let mut world = world_at("clearing");
    world.clock.day = seasons::first_day_of(&world.tuning.seasons, season);
    begins(&mut world).0
}

#[test]
fn each_season_the_night_and_the_town_have_their_own() {
    assert_eq!(on(seasons::Season::Winter), Tune::Winter);
    assert_eq!(on(seasons::Season::Spring), Tune::Spring);
    assert_eq!(on(seasons::Season::Summer), Tune::Summer);
    assert_eq!(on(seasons::Season::Fall), Tune::Fall);
    assert_eq!(begins(&mut world_at("night")).0, Tune::Night);
    assert_eq!(begins(&mut world_at("square")).0, Tune::Town);
    assert_eq!(begins(&mut world_at("town_night")).0, Tune::Night, "the town sleeps too");
}

#[test]
fn every_tune_is_a_file_as_long_as_the_game_says_that_ends_in_silence() {
    let assets = Assets::cached(World::ASSETS).expect("the assets load");
    let mut level = Vec::new();
    for tune in Tune::ALL {
        let sound = assets.sound(tune.sound()).expect("the tune is in the assets").sound();
        let steps = (sound.samples.len() as u64 * 60 / u64::from(sound.rate)) as u32;
        assert_eq!(tune.length(), steps, "`{}`: set LENGTHS in src/music.rs", tune.sound());
        // Nothing but a rounding's hiss left where it stops, so it does not click.
        let end = &sound.samples[sound.samples.len() - sound.rate as usize / 20..];
        let last = end.iter().fold(0.0f32, |most, sample| most.max(sample.abs()));
        assert!(last < 0.03, "`{}` ends at {last}", tune.sound());
        let mean = sound.samples.iter().map(|s| s * s).sum::<f32>() / sound.samples.len() as f32;
        level.push(10.0 * mean.log10());
    }
    // As loud as one another, so one `level` does for all.
    let (least, most) = level.iter().fold((0.0f32, -99.0f32), |(l, m), &v| (l.min(v), m.max(v)));
    assert!(most - least < 3.0, "{level:?}");
}

#[test]
fn a_tune_plays_once_through_and_quiet_follows() {
    let mut world = world_at("clearing");
    let tuning = world.tuning.music.clone();
    assert!(heard(&world).is_empty(), "quiet first");
    let (tune, step) = begins(&mut world);
    assert_eq!(step, secs(tuning.morning));
    let first = heard(&world);
    assert_eq!(first.len(), 1);
    assert_eq!((first[0].sound, first[0].level, first[0].since), (tune.sound(), tuning.level, 0));
    hold(&mut world, Input::NONE, 300);
    assert_eq!(heard(&world)[0].since, 300, "it says how far in it is");
    hold(&mut world, Input::NONE, tune.length() - 301);
    assert_eq!(heard(&world)[0].since, u64::from(tune.length()) - 1);
    hold(&mut world, Input::NONE, 1);
    assert!(heard(&world).is_empty(), "over, and it does not go round");
    let (again, quiet) = begins(&mut world);
    assert_eq!((again, quiet), (tune, secs(tuning.rest)));
}

#[test]
fn there_is_more_quiet_in_a_day_than_music() {
    let mut world = world_at("clearing");
    let day = world.tuning.clock.bounds()[0];
    let mut playing = 0;
    for _ in 0..day {
        world.step(&Input::NONE, &mut Vec::new());
        playing += u32::from(!heard(&world).is_empty());
    }
    let share = playing as f32 / day as f32;
    assert!((0.2..0.45).contains(&share), "music {share} of the day");
}

#[test]
fn dusk_fades_the_day_s_tune_and_the_night_s_follows() {
    let mut world = world_at("clearing");
    let tuning = world.tuning.music.clone();
    let (day, _) = begins(&mut world);
    hold(&mut world, Input::NONE, 60);
    world.clock.tick = world.tuning.clock.bounds()[0];
    let mut last = heard(&world)[0].level;
    for _ in 1..secs(tuning.fade) {
        hold(&mut world, Input::NONE, 1);
        let level = heard(&world)[0].level;
        assert!(level < last, "{level} after {last}");
        last = level;
    }
    hold(&mut world, Input::NONE, 1);
    assert!(heard(&world).is_empty(), "gone");
    assert_eq!(world.music.last, Some(day));
    assert_eq!(begins(&mut world), (Tune::Night, secs(tuning.change)));
}

#[test]
fn sleep_quiets_it_by_the_dark_and_the_morning_has_its_own() {
    let mut world = world_at("night");
    let tuning = world.tuning.music.clone();
    begins(&mut world);
    hold(&mut world, Input::NONE, 60);
    assert!(clock::sleep(&mut world, &mut Vec::new()));
    let dark = world.tuning.clock.fade_steps();
    hold(&mut world, Input::NONE, dark);
    assert!(heard(&world).is_empty(), "silent in the dark");
    while clock::asleep(&world) {
        hold(&mut world, Input::NONE, 1);
    }
    let (tune, step) = begins(&mut world);
    assert_eq!(tune, Tune::Spring, "winter's last night ends in spring");
    assert!(step.abs_diff(secs(tuning.morning)) <= 1, "{step} steps");
}

#[test]
fn coming_into_town_brings_its_tune_soon() {
    let mut world = world_at("clearing");
    let tuning = world.tuning.music.clone();
    begins(&mut world);
    world.town.place = Place::Town;
    hold(&mut world, Input::NONE, 1);
    assert_eq!(music::wanted(&world), Some(Tune::Town));
    let (tune, _) = loop {
        hold(&mut world, Input::NONE, 1);
        if world.music.tune.is_none() {
            break begins(&mut world);
        }
    };
    assert_eq!(tune, Tune::Town);
    assert_eq!(music::wait(&tuning, Some(Tune::Spring), Tune::Town), secs(tuning.town));
    assert_eq!(music::wait(&tuning, Some(Tune::Town), Tune::Spring), secs(tuning.change));
}

#[test]
fn a_tune_plays_on_under_the_map() {
    let mut world = world_at("clearing");
    begins(&mut world);
    tap(&mut world, START);
    let before = heard(&world)[0];
    hold(&mut world, Input::NONE, 60);
    let after = heard(&world)[0];
    assert_eq!((after.level, after.since), (before.level, before.since + 60));
}

#[test]
fn the_tune_fades_under_the_ending_s_bell_and_the_waltz_plays_to_the_credits_and_on() {
    use logger::ending::{Beat, FADE, LINES};
    let mut world = world_at("vows");
    let tuning = world.tuning.music.clone();
    // The tune of the morning already playing fades for the bell.
    assert_eq!(begins(&mut world).0, Tune::Town);
    hold(&mut world, Input::NONE, 60);
    tap(&mut world, A);
    let beat = |world: &World| world.ending.map(|ending| ending.beat);
    assert_eq!(beat(&world), Some(Beat::In));
    while beat(&world) != Some(Beat::Line(0)) {
        hold(&mut world, Input::NONE, 1);
    }
    assert!(heard(&world).is_empty(), "quiet by the first word");
    let tick = world.clock.tick;
    assert_eq!(begins(&mut world), (Tune::Town, secs(tuning.town)));
    // Left to stand at a word past its end, it begins again soon.
    hold(&mut world, Input::NONE, Tune::Town.length());
    assert!(heard(&world).is_empty());
    assert_eq!(begins(&mut world), (Tune::Town, secs(tuning.town)));
    // Through the words, the pages and back to the yard with no break.
    for _ in 0..LINES.len() {
        tap(&mut world, A);
    }
    hold(&mut world, Input::NONE, FADE);
    assert_eq!(beat(&world), Some(Beat::Built));
    assert_eq!(heard(&world)[0].level, tuning.level);
    tap(&mut world, A);
    assert_eq!(beat(&world), Some(Beat::Credits));
    tap(&mut world, A);
    let since = heard(&world)[0].since;
    hold(&mut world, Input::NONE, FADE);
    assert_eq!((beat(&world), world.clock.tick > tick), (None, true));
    assert_eq!(heard(&world)[0].since, since + u64::from(FADE), "it plays on in the yard");
}

/// What the menu's `Music` row turns, and `Sound` alone turns the rest.
#[test]
fn the_music_the_menu_turns_is_every_tune_and_no_other_sound() {
    assert_eq!(World::MUSIC, Tune::ALL.map(Tune::sound));
    let assets = Assets::cached(World::ASSETS).expect("the assets load");
    for sound in assets.sounds() {
        assert_eq!(World::MUSIC.contains(&sound.name.as_str()), sound.name.starts_with("music_"), "{}", sound.name);
    }
}

/// What a save of v0.22 has: all of today's, and the map screen's on, soft or
/// off.
#[derive(serde::Serialize)]
struct Old {
    #[serde(flatten)]
    kept: save::Kept,
    music: &'static str,
}

#[test]
fn a_save_with_the_old_setting_loads_without_it() {
    let world = world_at("clearing");
    let load = |save: &Save| World::load(1, world.tuning.clone(), save).expect("it loads");
    let old = Old { kept: save::kept(&world), music: "off" };
    assert!(load(&Save::of(&old)) == load(&Save::of(&old.kept)));
}
