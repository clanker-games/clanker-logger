//! The music (D113): six short tunes, one for each season's days, one for the
//! nights and one for the town, each played once through and followed by a
//! stretch of quiet, so there is more quiet in a day than music. `wanted` says
//! which tune suits where the logger is and what hour it is. When that changes
//! while a tune plays, it fades away and the next waits a little before it
//! begins.
//!
//! A tune is a voice (the engine's A113), a WAV file with its last notes dying
//! away at its end, named from `Music`, which counts the steps since it began;
//! so a replay hears the same music. The tunes are written by
//! `scripts/make_music.py`.
//!
//! The player turns the music down apart from the other sounds with `a` on the
//! map screen (`Setting`), kept in the save.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::clock::{self, Part};
use crate::seasons::{self, Season};
use crate::ending::Beat;
use crate::{World, town};

/// The music's tuning: `[music]`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MusicTuning {
    /// How loud a tune plays, times its file's own level.
    pub level: f32,
    /// How loud it is set to soft, times that.
    pub soft: f32,
    /// Seconds of quiet after a tune has played to its end.
    pub rest: f32,
    /// Seconds of quiet before the first tune of a morning, or of a launch.
    pub morning: f32,
    /// Seconds before the town's tune, as the logger comes into town.
    pub town: f32,
    /// Seconds before any other tune that follows a change of hour or place.
    pub change: f32,
    /// Seconds a tune cut short by a change takes to fade away.
    pub fade: f32,
}

/// `seconds` in steps.
fn steps(seconds: f32) -> u32 {
    (seconds * 60.0).round().max(0.0) as u32
}

/// A tune.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Tune {
    Winter,
    Spring,
    Summer,
    Fall,
    /// From dusk until morning, wherever the logger is.
    Night,
    /// The town by day.
    Town,
}

impl Tune {
    pub const ALL: [Tune; 6] = [Tune::Winter, Tune::Spring, Tune::Summer, Tune::Fall, Tune::Night, Tune::Town];

    /// Its sound in the assets.
    pub fn sound(self) -> &'static str {
        match self {
            Tune::Winter => "music_winter",
            Tune::Spring => "music_spring",
            Tune::Summer => "music_summer",
            Tune::Fall => "music_fall",
            Tune::Night => "music_night",
            Tune::Town => "music_town",
        }
    }

    /// Its length in steps, its file's, rounded down: a voice goes round, and
    /// a tune stops before it would. `tests/music.rs` holds each to its file.
    pub fn length(self) -> u32 {
        match self {
            Tune::Winter => LENGTHS[0],
            Tune::Spring => LENGTHS[1],
            Tune::Summer => LENGTHS[2],
            Tune::Fall => LENGTHS[3],
            Tune::Night => LENGTHS[4],
            Tune::Town => LENGTHS[5],
        }
    }
}

/// The tunes' lengths in steps, in the order of `Tune::ALL`, as
/// `scripts/make_music.py` prints them.
const LENGTHS: [u32; 6] = [3268, 3784, 3765, 3603, 3609, 3516];

/// How loud the player wants the music, apart from every other sound.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Setting {
    #[default]
    On,
    Soft,
    Off,
}

impl Setting {
    /// The next of the three, round the end.
    pub fn next(self) -> Setting {
        match self {
            Setting::On => Setting::Soft,
            Setting::Soft => Setting::Off,
            Setting::Off => Setting::On,
        }
    }

    /// Its name on the hint bar.
    pub fn name(self) -> &'static str {
        match self {
            Setting::On => "music on",
            Setting::Soft => "music soft",
            Setting::Off => "music off",
        }
    }
}

/// The music as it plays.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Music {
    pub setting: Setting,
    /// The tune playing, and the steps since it began.
    pub tune: Option<Tune>,
    pub at: u32,
    /// The steps it has faded, counted while another tune, or none, is wanted.
    pub faded: u32,
    /// The steps of quiet since the last tune ended or the morning came.
    pub quiet: u32,
    /// The tune the quiet follows: none after a night's sleep and at a launch.
    pub last: Option<Tune>,
}

/// The tune for where the logger is and the hour: none asleep or on the trip,
/// whose fades the music goes with. In the ending (D115) a tune fades as the
/// bell rings, and from the first word to the credits the town's waltz plays.
pub fn wanted(world: &World) -> Option<Tune> {
    if let Some(ending) = world.ending {
        return (!matches!(ending.beat, Beat::In | Beat::Bell)).then_some(Tune::Town);
    }
    if clock::asleep(world) || town::traveling(world) {
        return None;
    }
    Some(if clock::now(world) != Part::Day {
        Tune::Night
    } else if town::here(world) {
        Tune::Town
    } else {
        match seasons::now(world) {
            Season::Winter => Tune::Winter,
            Season::Spring => Tune::Spring,
            Season::Summer => Tune::Summer,
            Season::Fall => Tune::Fall,
        }
    })
}

/// The steps of quiet before `next` begins, after `last`.
pub fn wait(tuning: &MusicTuning, last: Option<Tune>, next: Tune) -> u32 {
    steps(match last {
        None => tuning.morning,
        Some(last) if last == next => tuning.rest,
        Some(_) if next == Tune::Town => tuning.town,
        Some(_) => tuning.change,
    })
}

/// One step of the music, under the map screen and through the ending too,
/// where the world stands still and the tune plays on.
pub fn step(world: &mut World) {
    let wanted = wanted(world);
    let ending = world.ending.is_some();
    let asleep = clock::asleep(world);
    let sleep = world.tuning.clock.fade_steps();
    let tuning = &world.tuning.music;
    let music = &mut world.music;
    let Some(tune) = music.tune else {
        if asleep {
            music.last = None;
            music.quiet = 0;
        } else if let Some(next) = wanted {
            music.quiet = music.quiet.saturating_add(1);
            // The ending goes at the player's pace, so it has no long quiet.
            let wait = if ending { steps(tuning.town) } else { wait(tuning, music.last, next) };
            if music.quiet >= wait {
                (music.tune, music.at, music.faded, music.quiet) = (Some(next), 0, 0, 0);
            }
        }
        return;
    };
    music.at += 1;
    if wanted == Some(tune) {
        // A trip turned back, or an hour set back, brings it up again.
        music.faded = music.faded.saturating_sub(1);
    } else if asleep {
        // Gone by the time the world is dark, so the morning starts anew.
        music.faded += steps(tuning.fade).div_ceil(sleep.max(1)).max(1);
    } else {
        music.faded += 1;
    }
    if music.at >= tune.length() || music.faded >= steps(tuning.fade) {
        (music.tune, music.at, music.faded, music.quiet) = (None, 0, 0, 0);
        music.last = Some(tune);
    }
}

/// Turns the music to its next setting. Turned on in a stretch of quiet, a
/// tune begins at once, so the player hears that it is.
pub fn turn(world: &mut World) {
    world.music.setting = world.music.setting.next();
    if world.music.setting == Setting::On && world.music.tune.is_none() {
        world.music.quiet = u32::MAX;
    }
}

/// The tune sounding now, its level and the steps since it began; none in the
/// quiet or turned off.
pub fn playing(world: &World) -> Option<(Tune, f32, u32)> {
    let (tuning, music) = (&world.tuning.music, &world.music);
    let tune = music.tune?;
    let setting = match music.setting {
        Setting::On => 1.0,
        Setting::Soft => tuning.soft,
        Setting::Off => return None,
    };
    let left = 1.0 - music.faded as f32 / steps(tuning.fade).max(1) as f32;
    Some((tune, tuning.level * setting * left * left, music.at))
}

/// Names the tune as a voice, `at` steps into its file.
pub fn voice(world: &World, voices: &mut Voices) {
    if let Some((tune, level, at)) = playing(world) {
        voices.play(tune.sound()).level(level).since(u64::from(at));
    }
}

/// Levels from 0 to 1, times that are times, and a tune within its length.
pub fn check(world: &World) -> Result<(), String> {
    let (tuning, music) = (&world.tuning.music, &world.music);
    for (name, value) in [("level", tuning.level), ("soft", tuning.soft)] {
        if !(0.0..=1.0).contains(&value) {
            return Err(format!("[music] {name} is {value}, a level from 0 to 1"));
        }
    }
    let times = [tuning.rest, tuning.morning, tuning.town, tuning.change, tuning.fade];
    if let Some(time) = times.iter().find(|time| !(0.0..=3600.0).contains(*time)) {
        return Err(format!("a time of [music] is {time}, seconds from 0 to 3600"));
    }
    match music.tune {
        Some(tune) if music.at >= tune.length() => {
            Err(format!("{} is at step {}, past its {}", tune.sound(), music.at, tune.length()))
        }
        _ => Ok(()),
    }
}
