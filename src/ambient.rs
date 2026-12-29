//! The world's small sounds (D106): the logger's footfalls on what is under
//! their feet, the big animals' hooves as they walk or bolt, the engine of the
//! tractor or the riding mower the logger drives, and the wind's gusts on a
//! breezy day. The truck's engine is a voice, `truck::engine` (D111). The engine
//! plays a sound once for an event and holds none, so each is a short sound
//! played over and over on a beat: a footfall as each foot comes down, a chug
//! of the engine every few steps, faster while it moves, and a gust as each
//! front of the wind runs by.
//!
//! Nothing of it is kept: each beat is read off the walk, an animal's age or
//! the clock's steps.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::animals::{Doing, Kind};
use crate::{Event, World, camera, clock, seasons, town, water, wind};

/// The ambient tuning: `[ambient]`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AmbientTuning {
    /// Steps between chugs of an engine while the vehicle stands.
    pub idle_steps: u32,
    /// Steps between them while an arrow drives it.
    pub moving_steps: u32,
    /// Steps between an animal's hooves walking, and bolting.
    pub walk_stride: u32,
    pub flee_stride: u32,
    /// Pixels past the view an animal's hooves are still heard from.
    pub hoof_reach: f32,
}

/// What a foot comes down on.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Ground {
    /// Grass and dirt: a soft pat.
    Soft,
    /// Gravel, ballast and a gravel path: a crunch.
    Gravel,
    /// Paving and the stone and brick paths: a click.
    Stone,
    /// The bridge's deck, the jetty and the rails' sleepers: a knock.
    Wood,
    /// The ford: a splash.
    Water,
    /// Grass and dirt under winter's snow: a squeak and crunch.
    Snow,
}

impl Ground {
    /// Every ground, for the sounds' tests.
    pub const ALL: [Ground; 6] = [Ground::Soft, Ground::Gravel, Ground::Stone, Ground::Wood, Ground::Water, Ground::Snow];

    /// Its footfall's sound in `assets/sounds.toml`.
    pub fn sound(self) -> &'static str {
        match self {
            Ground::Soft => "step_soft",
            Ground::Gravel => "step_gravel",
            Ground::Stone => "step_stone",
            Ground::Wood => "step_wood",
            Ground::Water => "step_water",
            Ground::Snow => "step_snow",
        }
    }

    /// The ground of a map's kind, in `season`.
    pub fn of(kind: &str, season: seasons::Season) -> Ground {
        match kind {
            "gravel" | "ballast" | "path_gravel" | "decor_gravel" | "gate_gravel" => Ground::Gravel,
            "paving" | "path_stone" | "path_brick" | "fixture" => Ground::Stone,
            "bridge" | "jetty" | "rail" | "trestle" => Ground::Wood,
            "ford" | "water" => Ground::Water,
            _ if season == seasons::Season::Winter => Ground::Snow,
            _ => Ground::Soft,
        }
    }
}

/// The vehicle an engine is heard of.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Vehicle {
    /// The tractor, and the riding mower, a small diesel too.
    Tractor,
}

impl Vehicle {
    pub const ALL: [Vehicle; 1] = [Vehicle::Tractor];

    /// Its engine's sound.
    pub fn sound(self) -> &'static str {
        match self {
            Vehicle::Tractor => "tractor_hum",
        }
    }
}

/// Whether `kind` is big enough that its hooves are heard: the deer, the
/// moose, the stag, the fawn and the bear.
pub fn heavy_footed(kind: Kind) -> bool {
    matches!(kind, Kind::Deer | Kind::Moose | Kind::Stag | Kind::Fawn | Kind::Bear)
}

/// Whether a foot of the walk comes down at its `walk`th step: the first
/// step, then every second frame of the walk, as the walk's frames put a foot
/// down.
pub fn footfall(walk: u32, frame_steps: u32) -> bool {
    walk > 0 && (walk - 1).is_multiple_of(2 * frame_steps.max(1))
}

/// One step of the world's small sounds. `walked` is the logger's walk count
/// before the step, so a footfall comes only from a step that walked.
pub fn step(world: &World, input: &Input, walked: u32, events: &mut Vec<Event>) {
    if clock::asleep(world) || town::traveling(world) || world.overview.is_some() {
        return;
    }
    let tuning = &world.tuning.ambient;
    let time = water::time(world);
    // The logger's footfalls.
    let walk = world.player.walk;
    if walk != walked && !crate::truck::riding(world) && footfall(walk, world.tuning.player.walk_frame_steps) {
        let map = town::map(world);
        let feet = world.player.feet();
        let kind = map.cell_at(feet - vec2(0.0, 1.0)).and_then(|cell| map.kind(cell)).unwrap_or("grass");
        events.push(Event::Footstep { ground: Ground::of(kind, seasons::now(world)) });
    }
    // The engine of the tractor or the riding mower, at the wheel; the
    // truck's is a voice (D111).
    let vehicle = if crate::tractor::driving(world) || crate::mower::riding(world) {
        Some(Vehicle::Tractor)
    } else {
        None
    };
    if let Some(vehicle) = vehicle {
        let moving = input.axis_x() != 0.0 || input.axis_y() != 0.0;
        let every = if moving { tuning.moving_steps } else { tuning.idle_steps }.max(1);
        if time.is_multiple_of(u64::from(every)) {
            events.push(Event::Engine { vehicle, moving });
        }
    }
    // The big animals' hooves, at home, near the view.
    if !town::here(world) {
        let (view, reach) = (camera::view(world.camera), tuning.hoof_reach);
        let near = Rect::new(view.x - reach, view.y - reach, view.w + 2.0 * reach, view.h + 2.0 * reach);
        for animal in &world.wildlife.animals {
            let stride = match animal.doing {
                Doing::Walk { .. } => tuning.walk_stride,
                Doing::Flee { cornered: false, .. } => tuning.flee_stride,
                _ => continue,
            };
            if heavy_footed(animal.kind) && near.contains(animal.at) && animal.age.is_multiple_of(stride.max(1)) {
                events.push(Event::Hoof { x: animal.at.x, y: animal.at.y });
            }
        }
    }
    // A gust's front running by, on a breezy day, at home and in town.
    if wind::breezy(world)
        && let Some((_, 0)) = wind::gust_at(&world.tuning.wind, time as i64, 0.0, 0.0)
    {
        events.push(Event::Gust);
    }
}
