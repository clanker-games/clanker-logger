//! The forest's animals (D36): deer, rabbits, foxes and small birds, who wander
//! the grass on their own to make the woods feel alive. Nothing about them is a
//! task: they never block the logger, the cow, a fall or a train, and the game
//! keeps none of them in a save.
//!
//! Each walks on grass, dirt and gravel, crossing the roads and the yard from
//! one patch of grass to the next, but never the pond, the rail line or a
//! building; it arrives on grass. It stands a while, grazing, then wanders to a spot near it, and again. Its
//! body, as wide as it is drawn, keeps clear of a tree's trunk, and it sets off
//! only for a spot it can walk to straight, every step of the way its ground: one
//! that meets what it cannot cross on the way stops and stands. They
//! are shy: the logger within an animal's `shy` pixels, a blow of a tool or a
//! tree's crash within `loud` of it, or a train passing near, startles it, and
//! it bolts away at its `run` speed for its `flee` seconds, a bird flying off in
//! an arc to land further on. Deer lie down for the night, and the birds leave
//! at dusk and come back after dawn: each kind has a count by `day` and by
//! `night`, and those over it leave unseen, a bird by flying off the map, while
//! those under it arrive out of view, one every `arrive_every` steps.
//!
//! They are heard where they are (D37, D38): quieter the farther from the
//! middle of the view and to the side they are on, and not at all past the
//! game's `HEARING`, so only an animal within it calls. A bird startled gives
//! an alarm call as it takes off; by day a bird on the ground sings now and
//! then; at dusk and at night a fox barks now and then; and at night an owl,
//! never seen, hoots far off to one side. Each call is one of a few
//! recordings, picked as if at random.
//!
//! They draw from their own `Rng`, and take their ids from their own `Ids`, so
//! the orders' draws and the ids of trees, trunks and pieces are left alone.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::clock::Part;
use crate::seasons::Season;
use crate::{Event, Good, World, camera, clock, map_rect, rail, sound};

/// The tags of an animal on the ground and of a bird in flight, by its id, and
/// of an animal's shadow.
pub const ANIMAL_TAG: &str = "animal";
pub const FLYING_TAG: &str = "flying";
pub const ANIMAL_SHADOW_TAG: &str = "animal_shadow";

/// The grass the animals arrive on.
pub const GRASS: &str = "grass";

/// The ground the animals walk on: grass, and the roads' and the yard's dirt
/// and gravel, and the garden's paths (D90), which they cross to the next
/// grass, and an open gate (D120), which they go through.
pub const GROUND: [&str; 9] =
    [GRASS, "dirt", "gravel", "path_stone", "path_brick", "path_gravel", "gate_grass", "gate_dirt", "gate_gravel"];

/// What an animal may stand on for a moment, such as a sapling planted at its
/// feet, before it steps off: never the rail line, the pond or a building.
const PASSING: [&str; 11] = [
    GRASS, "dirt", "gravel", "path_stone", "path_brick", "path_gravel", "gate_grass", "gate_dirt", "gate_gravel", "trunk", "sapling",
];

/// The water a duck swims: open water, never the ford or under a bridge.
pub const WATER: [&str; 1] = [crate::water::WATER_KIND];

/// The most feeders, troughs or licks that count toward how many of a kind
/// come (D101).
pub const MAX_LURES: usize = 3;

/// Pixels from what draws it that an animal arrives, at least and at most,
/// out of view; pixels within which one that wanders heads for it; and how
/// near it comes.
pub const LURE_RING: [f32; 2] = [100.0, 260.0];
pub const LURE_REACH: f32 = 220.0;
pub const LURE_NEAR: f32 = 18.0;
/// Pixels from it past which a bird flies to it and does not hop there.
const LURE_HOP: f32 = 40.0;

/// Pixels from a giant oak's place that count as the hills, for a bear, and
/// from open water as its edge, for a heron.
pub const HILLS: f32 = 240.0;
pub const SHORE: f32 = 12.0;

/// Pixels past the view in which an animal leaving or arriving counts as seen.
pub const SEEN: f32 = 24.0;

/// Pixels a bird that leaves flies, past the map's edge from anywhere on it.
const AWAY: f32 = 1000.0;

/// Tries at a random spot before one is given up.
const TRIES: u32 = 24;

/// Turns tried, in eighths of a turn, when a bolt runs into what it cannot
/// cross: straight on, then ever further to either side.
const TURNS: [f32; 7] = [0.0, 1.0, -1.0, 2.0, -2.0, 3.0, -3.0];

/// The kinds of animal.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    Deer,
    Rabbit,
    Fox,
    Bird,
    /// The animals of the book (D101): a squirrel in the woods by day, a duck
    /// on the water and a heron at its edge but in winter; a cardinal at a
    /// bird feeder, a turkey by day and a raccoon after dusk at a corn
    /// trough; and the rare ones, wary of the logger even sitting still: a
    /// moose on the far bank, a bear in the hills, and a white stag at dawn.
    Squirrel,
    Duck,
    Heron,
    Cardinal,
    Turkey,
    Raccoon,
    Moose,
    Bear,
    Stag,
    SnowHare,
    Fawn,
    Turtle,
    Goose,
}

/// How a kind's sprite is laid out, frame by frame, as one of the first
/// four's is: a deer's (standing, grazing, a stride of two, lying), a fox's
/// (standing, its other stand, a trot of two), a rabbit's (sitting, nibbling,
/// mid-hop) or a bird's (standing, pecking, its wings up and down).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shape {
    Deer,
    Fox,
    Rabbit,
    Bird,
}

/// Where a kind arrives: anywhere on grass, on open water, on grass at the
/// water's edge, on the far bank, in the hills where the giant oaks stand, or
/// only near what is set down to draw it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Home {
    Anywhere,
    Water,
    Shore,
    FarBank,
    Hills,
    Lure,
}

impl Kind {
    pub const ALL: [Kind; 17] = [
        Kind::Deer,
        Kind::Rabbit,
        Kind::Fox,
        Kind::Bird,
        Kind::Squirrel,
        Kind::Duck,
        Kind::Heron,
        Kind::Cardinal,
        Kind::Turkey,
        Kind::Raccoon,
        Kind::Moose,
        Kind::Bear,
        Kind::Stag,
        Kind::SnowHare,
        Kind::Fawn,
        Kind::Turtle,
        Kind::Goose,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Kind::Deer => "deer",
            Kind::Rabbit => "rabbit",
            Kind::Fox => "fox",
            Kind::Bird => "bird",
            Kind::Squirrel => "squirrel",
            Kind::Duck => "duck",
            Kind::Heron => "heron",
            Kind::Cardinal => "cardinal",
            Kind::Turkey => "turkey",
            Kind::Raccoon => "raccoon",
            Kind::Moose => "moose",
            Kind::Bear => "bear",
            Kind::Stag => "stag",
            Kind::SnowHare => "snow_hare",
            Kind::Fawn => "fawn",
            Kind::Turtle => "turtle",
            Kind::Goose => "goose",
        }
    }

    /// The one season it is about in, if it keeps to one (D101): the snow
    /// hare in winter, the fawn in spring, the turtle in summer, the goose
    /// in fall.
    pub fn season(self) -> Option<Season> {
        match self {
            Kind::SnowHare => Some(Season::Winter),
            Kind::Fawn => Some(Season::Spring),
            Kind::Turtle => Some(Season::Summer),
            Kind::Goose => Some(Season::Fall),
            _ => None,
        }
    }

    /// How its sprite's frames are laid out.
    pub fn shape(self) -> Shape {
        match self {
            Kind::Deer | Kind::Moose | Kind::Stag | Kind::Fawn => Shape::Deer,
            Kind::Fox | Kind::Duck | Kind::Turkey | Kind::Raccoon | Kind::Bear | Kind::Turtle | Kind::Goose => Shape::Fox,
            Kind::Rabbit | Kind::Squirrel | Kind::SnowHare => Shape::Rabbit,
            Kind::Bird | Kind::Cardinal | Kind::Heron => Shape::Bird,
        }
    }

    /// Whether it takes to the air when startled, and leaves by flying off.
    pub fn flies(self) -> bool {
        self.shape() == Shape::Bird
    }

    /// Whether it lives on the water, never the ground.
    pub fn swims(self) -> bool {
        matches!(self, Kind::Duck | Kind::Goose)
    }

    /// Whether the logger startles it even sitting still on a seat (D101):
    /// the rare ones, seen only from far off.
    pub fn wary(self) -> bool {
        matches!(self, Kind::Moose | Kind::Bear | Kind::Stag)
    }

    /// Where it arrives.
    pub fn home(self) -> Home {
        match self {
            Kind::Duck | Kind::Goose => Home::Water,
            Kind::Heron | Kind::Turtle => Home::Shore,
            Kind::Moose => Home::FarBank,
            Kind::Bear => Home::Hills,
            Kind::Cardinal | Kind::Turkey | Kind::Raccoon | Kind::Stag => Home::Lure,
            _ => Home::Anywhere,
        }
    }

    /// The goods set down on the homestead that draw it near (D101): seed in
    /// a bird feeder, corn in a trough, a salt lick.
    pub fn lures(self) -> &'static [Good] {
        match self {
            Kind::Bird | Kind::Cardinal => &[Good::BirdFeeder],
            Kind::Squirrel => &[Good::BirdFeeder, Good::CornTrough],
            Kind::Rabbit | Kind::Turkey | Kind::Raccoon | Kind::SnowHare => &[Good::CornTrough],
            Kind::Deer | Kind::Fawn => &[Good::CornTrough, Good::SaltLick],
            Kind::Moose | Kind::Stag => &[Good::SaltLick],
            Kind::Fox | Kind::Duck | Kind::Heron | Kind::Bear | Kind::Turtle | Kind::Goose => &[],
        }
    }

    /// The ground it walks, or the water it swims.
    pub fn ground(self) -> &'static [&'static str] {
        match self.swims() {
            true => &WATER,
            false => &GROUND,
        }
    }

    /// What it may be on for a moment before it steps off.
    fn passing(self) -> &'static [&'static str] {
        match self.swims() {
            true => &WATER,
            false => &PASSING,
        }
    }

    /// Its sprite, named as the kind is.
    pub fn sprite(self) -> &'static str {
        self.name()
    }

    /// Its frame of `animal_shadow`.
    /// None for a duck or a goose, on the water.
    pub fn shadow_frame(self) -> Option<u32> {
        Some(match self {
            Kind::Deer | Kind::Stag => 0,
            Kind::Fox | Kind::Turkey | Kind::Raccoon | Kind::Fawn => 1,
            Kind::Rabbit | Kind::Squirrel | Kind::Heron | Kind::SnowHare | Kind::Turtle => 2,
            Kind::Bird | Kind::Cardinal => 3,
            Kind::Moose | Kind::Bear => 4,
            Kind::Duck | Kind::Goose => return None,
        })
    }

    /// Whether it moves in hops, standing between them.
    fn hops(self) -> bool {
        matches!(self, Kind::Rabbit | Kind::Bird | Kind::Squirrel | Kind::Cardinal | Kind::SnowHare)
    }

    /// Pixels either side of its feet its body takes, which keeps clear of
    /// all but its ground: a trunk's cell is never under it as it is drawn.
    pub fn half_width(self) -> f32 {
        match self {
            Kind::Deer | Kind::Fox | Kind::Stag => 6.0,
            Kind::Rabbit | Kind::Squirrel | Kind::Heron | Kind::SnowHare => 3.0,
            Kind::Bird | Kind::Cardinal => 2.0,
            Kind::Duck | Kind::Fawn | Kind::Turtle => 4.0,
            Kind::Turkey | Kind::Raccoon | Kind::Goose => 5.0,
            Kind::Moose | Kind::Bear => 8.0,
        }
    }

    /// Whether it lies down at night rather than wander; a duck sleeps on
    /// the water.
    fn rests_at_night(self) -> bool {
        matches!(self, Kind::Deer | Kind::Moose | Kind::Duck | Kind::Fawn | Kind::Goose)
    }
}

/// The numbers of one kind of animal.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct KindTuning {
    /// How many there are by day and at dawn.
    pub day: u32,
    /// How many there are at dusk and at night.
    pub night: u32,
    /// Pixels a second it wanders at, over the time a hop and its pause take.
    pub walk: f32,
    /// Pixels a second it bolts at, or a bird flies at.
    pub run: f32,
    /// Pixels from the logger's feet that startle it.
    pub shy: f32,
    /// Pixels it wanders at most from where it stands.
    pub roam: f32,
    /// Seconds it stands between wanders, at least and at most.
    pub rest: [f32; 2],
    /// Seconds a bolt lasts, or a bird's flight.
    pub flee: f32,
    /// Steps each frame of its stride shows.
    pub frame_steps: u32,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AnimalsTuning {
    /// Steps between arrivals of a kind while there are fewer than its count.
    pub arrive_every: u32,
    /// Pixels round the logger in which a blow of a tool or a tree's crash
    /// startles an animal.
    pub loud: f32,
    /// Pixels from a train that startle an animal.
    pub train: f32,
    /// Pixels a bird's flight rises at its middle.
    pub fly_height: f32,
    /// Steps of each `hop_every` that a hop moves; it stands for the rest.
    pub hop_steps: u32,
    pub hop_every: u32,
    /// Pixels from the middle of the view the owl hoots from, at least and at
    /// most, in a direction at random.
    pub owl: [f32; 2],
    /// Seconds between a bird's songs by day, a fox's barks at dusk and at
    /// night, and the owl's hoots at night, at least and at most.
    pub song: [f32; 2],
    pub bark: [f32; 2],
    pub hoot: [f32; 2],
    pub deer: KindTuning,
    pub rabbit: KindTuning,
    pub fox: KindTuning,
    pub bird: KindTuning,
    /// The book's animals (D101). A cardinal's, a turkey's and a raccoon's
    /// counts are for each feeder or trough set down, up to `MAX_LURES`.
    pub squirrel: KindTuning,
    pub duck: KindTuning,
    pub heron: KindTuning,
    pub cardinal: KindTuning,
    pub turkey: KindTuning,
    pub raccoon: KindTuning,
    pub moose: KindTuning,
    pub bear: KindTuning,
    pub stag: KindTuning,
    /// One for each season, about in that season alone.
    pub snow_hare: KindTuning,
    pub fawn: KindTuning,
    pub turtle: KindTuning,
    pub goose: KindTuning,
}

impl AnimalsTuning {
    pub fn of(&self, kind: Kind) -> &KindTuning {
        match kind {
            Kind::Deer => &self.deer,
            Kind::Rabbit => &self.rabbit,
            Kind::Fox => &self.fox,
            Kind::Bird => &self.bird,
            Kind::Squirrel => &self.squirrel,
            Kind::Duck => &self.duck,
            Kind::Heron => &self.heron,
            Kind::Cardinal => &self.cardinal,
            Kind::Turkey => &self.turkey,
            Kind::Raccoon => &self.raccoon,
            Kind::Moose => &self.moose,
            Kind::Bear => &self.bear,
            Kind::Stag => &self.stag,
            Kind::SnowHare => &self.snow_hare,
            Kind::Fawn => &self.fawn,
            Kind::Turtle => &self.turtle,
            Kind::Goose => &self.goose,
        }
    }

    pub fn of_mut(&mut self, kind: Kind) -> &mut KindTuning {
        match kind {
            Kind::Deer => &mut self.deer,
            Kind::Rabbit => &mut self.rabbit,
            Kind::Fox => &mut self.fox,
            Kind::Bird => &mut self.bird,
            Kind::Squirrel => &mut self.squirrel,
            Kind::Duck => &mut self.duck,
            Kind::Heron => &mut self.heron,
            Kind::Cardinal => &mut self.cardinal,
            Kind::Turkey => &mut self.turkey,
            Kind::Raccoon => &mut self.raccoon,
            Kind::Moose => &mut self.moose,
            Kind::Bear => &mut self.bear,
            Kind::Stag => &mut self.stag,
            Kind::SnowHare => &mut self.snow_hare,
            Kind::Fawn => &mut self.fawn,
            Kind::Turtle => &mut self.turtle,
            Kind::Goose => &mut self.goose,
        }
    }

    /// How many of `kind` there are in `part` of the day.
    pub fn count(&self, kind: Kind, part: Part) -> u32 {
        let tuning = self.of(kind);
        match part {
            Part::Day | Part::Dawn => tuning.day,
            Part::Dusk | Part::Night => tuning.night,
        }
    }
}

/// What an animal is doing.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Doing {
    /// Standing, grazing, for `left` steps more.
    Idle { left: u32 },
    /// Wandering to `to`.
    Walk { to: Vec2 },
    /// Bolting along `away`, a unit vector, for `left` steps more; `cornered`
    /// when every way was shut this step, so it stands.
    Flee { away: Vec2, left: u32, cornered: bool },
    /// A bird flying from `from` to `to`, `step` of `steps` along; one `leaving`
    /// is gone when it lands, which is off the map.
    Fly {
        from: Vec2,
        to: Vec2,
        step: u32,
        steps: u32,
        leaving: bool,
    },
}

/// A call an animal gives (D37), each one of a few recordings.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Voice {
    /// A bird's alarm as it is startled and takes off.
    Alarm,
    /// A bird's song by day.
    Song,
    /// A fox's bark at dusk or at night.
    Bark,
    /// An owl's hoot far off at night, from no animal there is.
    Hoot,
}

impl Voice {
    pub const ALL: [Voice; 4] = [Voice::Alarm, Voice::Song, Voice::Bark, Voice::Hoot];
}

/// An animal.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Animal {
    pub id: u32,
    pub kind: Kind,
    /// The point between its feet, with its fraction of a pixel; a bird in
    /// flight's point on the ground under it.
    pub at: Vec2,
    pub facing_left: bool,
    pub doing: Doing,
    /// Steps since it began what it is doing.
    pub age: u32,
    /// Steps the logger has watched it, calm and in view (D101), and whether
    /// the book has counted it.
    #[serde(default)]
    pub watched: u32,
    #[serde(default)]
    pub logged: bool,
}

impl Animal {
    pub fn flying(&self) -> bool {
        matches!(self.doing, Doing::Fly { .. })
    }

    /// Whether it is standing or wandering, neither bolting nor in the air.
    pub fn calm(&self) -> bool {
        matches!(self.doing, Doing::Idle { .. } | Doing::Walk { .. })
    }

    pub fn fleeing(&self) -> bool {
        matches!(self.doing, Doing::Flee { .. })
    }

    pub fn leaving(&self) -> bool {
        matches!(self.doing, Doing::Fly { leaving: true, .. })
    }

    /// How high a bird in flight is above its point on the ground, else 0.
    pub fn height(&self, tuning: &AnimalsTuning) -> f32 {
        match self.doing {
            Doing::Fly { step, steps, .. } => {
                let t = step as f32 / steps.max(1) as f32;
                4.0 * tuning.fly_height * t * (1.0 - t)
            }
            _ => 0.0,
        }
    }
}

/// The animals and what they draw from.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Wildlife {
    pub rng: Rng,
    pub ids: Ids,
    /// In the order they came.
    pub animals: Vec<Animal>,
    /// Steps until a bird sings, a fox barks and the owl hoots, if each can
    /// then; 0 until the first wait is drawn.
    pub song_in: u32,
    pub bark_in: u32,
    pub hoot_in: u32,
}

impl Wildlife {
    /// No animals yet, drawing from a stream of its own for `seed`.
    pub fn new(seed: u64) -> Wildlife {
        Wildlife {
            rng: Rng::new(seed ^ 0xa11e_5eed_d0e5_f0c5),
            ids: Ids::new(),
            animals: Vec::new(),
            song_in: 0,
            bark_in: 0,
            hoot_in: 0,
        }
    }
}

/// The box an animal's feet stand in, which must be on its ground.
pub fn feet_rect(at: Vec2) -> Rect {
    Rect::new((at.x - 2.0).round(), (at.y - 2.0).round(), 4.0, 2.0)
}

/// The box an animal of `kind` takes at its feet, as wide as it is drawn,
/// which must be on its ground for it to go there.
pub fn body_rect(kind: Kind, at: Vec2) -> Rect {
    let half = kind.half_width();
    Rect::new((at.x - half).round(), (at.y - 2.0).round(), 2.0 * half, 2.0)
}

/// Whether every cell under `rect` is the ground of an animal of `kind`, on
/// the map.
fn all_ground(map: &Map, kind: Kind, rect: Rect) -> bool {
    all_of(map, rect, kind.ground())
}

/// Whether every cell under `rect` is one of `kinds`, on the map.
fn all_of(map: &Map, rect: Rect, kinds: &[&str]) -> bool {
    map_rect(map).contains_rect(rect) && map.cells_in(rect).iter().all(|(_, kind)| kinds.contains(kind))
}

/// Whether an animal may stand at `at`: on the map, every cell under its feet
/// its ground.
pub fn on_ground(map: &Map, at: Vec2) -> bool {
    all_of(map, feet_rect(at), &GROUND)
}

/// Whether an animal of `kind` has room at `at`: every cell under its body
/// its ground, so it goes there.
pub fn room(map: &Map, kind: Kind, at: Vec2) -> bool {
    all_ground(map, kind, body_rect(kind, at))
}

/// Whether an animal of `kind` can walk from `from` to `to` in a straight
/// line, with room at every half pixel of the way.
pub fn clear_way(map: &Map, kind: Kind, from: Vec2, to: Vec2) -> bool {
    let samples = (from.distance(to) * 2.0).ceil().max(1.0) as u32;
    (1..=samples).all(|i| room(map, kind, from + (to - from) * (i as f32 / samples as f32)))
}

/// The point with room for an animal of `kind` nearest `at`, within four
/// cells, if any.
pub fn room_near(map: &Map, kind: Kind, at: Vec2) -> Option<Vec2> {
    let at = px(at);
    (0..=32).find_map(|far| {
        (0..8).find_map(|turn| {
            let to = px(at + Vec2::from_angle(turn as f32 * std::f32::consts::FRAC_PI_4) * far as f32);
            room(map, kind, to).then_some(to)
        })
    })
}

/// The point on an animal's ground nearest `at`, within four cells, if any.
pub fn ground_near(map: &Map, at: Vec2) -> Option<Vec2> {
    let at = px(at);
    (0..=32).find_map(|far| {
        (0..8).find_map(|turn| {
            let to = px(at + Vec2::from_angle(turn as f32 * std::f32::consts::FRAC_PI_4) * far as f32);
            on_ground(map, to).then_some(to)
        })
    })
}

/// Fills each kind up to its count for the part of the day, anywhere on its
/// ground but near the logger: the animals there are at the start.
pub fn populate(world: &mut World) {
    let part = clock::now(world);
    let feet = world.player.feet();
    for kind in Kind::ALL {
        let shy = world.tuning.animals.of(kind).shy * 1.5;
        let want = want(world, kind, part);
        while count(&world.wildlife, kind) < want {
            let Some(at) = spot(world, kind, |at| at.distance(feet) > shy) else { break };
            add(world, kind, at);
        }
    }
}

/// How many of `kind` there are, leaving birds left out.
fn count(wildlife: &Wildlife, kind: Kind) -> usize {
    (wildlife.animals.iter())
        .filter(|animal| animal.kind == kind && !animal.leaving())
        .count()
}

/// Whether an animal of `kind` may arrive at `at`: room for it, all grass,
/// or for a duck all water.
pub fn arrival(map: &Map, kind: Kind, at: Vec2) -> bool {
    match kind.swims() {
        true => room(map, kind, at),
        false => all_of(map, body_rect(kind, at), &[GRASS]),
    }
}

/// How many of `kind` there should be in `part` of the day (D101): its
/// tuning's count, but none of a duck, a heron or a bear in winter; a
/// cardinal's, a turkey's and a raccoon's for each feeder or trough set down;
/// the white stag only at dawn; and a season's own animal in its season.
pub fn want(world: &World, kind: Kind, part: Part) -> usize {
    let base = world.tuning.animals.count(kind, part) as usize;
    let season = crate::seasons::now(world);
    let winter = season == Season::Winter;
    match kind {
        // Each season has one of its own.
        _ if kind.season().is_some_and(|its| its != season) => 0,
        Kind::Duck | Kind::Heron | Kind::Bear if winter => 0,
        // One white stag, however many licks, at dawn and the morning's
        // first minute.
        Kind::Stag if !first_light(world, part) || lures(world, kind).is_empty() => 0,
        Kind::Stag => base,
        _ if kind.home() == Home::Lure => base * lures(world, kind).len().min(MAX_LURES),
        _ => base,
    }
}

/// Steps into the morning the white stag stays.
pub const STAG_LINGERS: u32 = 3600;

/// Whether it is dawn or the morning has only begun: the white stag's hour.
pub fn first_light(world: &World, part: Part) -> bool {
    part == Part::Dawn || (part == Part::Day && world.clock.tick < STAG_LINGERS)
}

/// Where the goods that draw `kind` stand on the homestead: the middle of
/// each one's cells.
pub fn lures(world: &World, kind: Kind) -> Vec<Vec2> {
    let wanted = kind.lures();
    if wanted.is_empty() {
        return Vec::new();
    }
    (world.yard.placed.iter())
        .filter(|decor| wanted.contains(&decor.good))
        .map(|decor| lure_at(&world.map, decor))
        .filter(|&at| kind != Kind::Moose || far_bank(&world.map, at))
        .collect()
}

/// The middle of a decoration's cells.
fn lure_at(map: &Map, decor: &crate::decor::Decor) -> Vec2 {
    let cells = decor.cells();
    let sum = cells.iter().fold(Vec2::ZERO, |sum, &cell| sum + map.cell_rect(cell).center());
    sum / cells.len().max(1) as f32
}

/// Whether `at` is over the river from the homestead.
fn far_bank(map: &Map, at: Vec2) -> bool {
    map.cell_at(at).is_some_and(|cell| crate::river::far_bank(map, cell))
}

/// Whether `at` is where an animal of `kind` lives: a moose over the river,
/// a bear near a giant oak's place, a heron by open water.
fn at_home(map: &Map, kind: Kind, at: Vec2) -> bool {
    match kind.home() {
        Home::FarBank => far_bank(map, at),
        Home::Hills => crate::giants::SITES.iter().any(|&site| {
            map.cell_rect(crate::giants::trunk_of(site)).center().distance(at) < HILLS
        }),
        Home::Shore => {
            let reach = Rect::new(at.x - SHORE, at.y - SHORE, 2.0 * SHORE, 2.0 * SHORE);
            map.cells_in(reach).iter().any(|(_, kind)| WATER.contains(kind))
        }
        Home::Anywhere | Home::Water | Home::Lure => true,
    }
}

/// A random point with room for `kind` to arrive that `ok` takes, if one is
/// found: near what draws it, if anything set down does, and else anywhere it
/// lives, but for those that come only to what draws them.
fn spot(world: &mut World, kind: Kind, ok: impl Fn(Vec2) -> bool) -> Option<Vec2> {
    let area = map_rect(&world.map);
    let lures = match kind.home() {
        Home::Lure | Home::FarBank => lures(world, kind),
        Home::Anywhere if kind.wary() => lures(world, kind),
        _ => Vec::new(),
    };
    if lures.is_empty() && kind.home() == Home::Lure {
        return None;
    }
    // A bear's hills are a small part of the map, and the water and its
    // shore smaller still.
    let tries = match kind.home() {
        Home::Water | Home::Shore => 40 * TRIES,
        Home::Hills => 4 * TRIES,
        _ => TRIES,
    };
    let mut fallback = None;
    for _ in 0..tries {
        let rng = &mut world.wildlife.rng;
        let at = if lures.is_empty() {
            vec2(
                rng.range_f32(area.x + 4.0, area.right() - 4.0).round(),
                rng.range_f32(area.y + 4.0, area.bottom() - 4.0).round(),
            )
        } else {
            let lure = lures[rng.index(lures.len())];
            let way = Vec2::from_angle(rng.range_f32(-std::f32::consts::PI, std::f32::consts::PI));
            let at = lure + way * rng.range_f32(LURE_RING[0], LURE_RING[1]);
            vec2(at.x.round(), at.y.round())
        };
        if arrival(&world.map, kind, at) && at_home(&world.map, kind, at) && ok(at) {
            // One that comes for a lure arrives where its first steps to it
            // are open, when there is such a spot.
            let open = lures.iter().any(|&lure| {
                let leg = (lure - at).normalized() * 48.0_f32.min(lure.distance(at));
                clear_way(&world.map, kind, at, at + leg)
            });
            if open || lures.is_empty() || kind.flies() {
                return Some(at);
            }
            fallback = fallback.or(Some(at));
        }
    }
    fallback
}

/// A new animal of `kind` standing at `at`, for a while.
pub fn add(world: &mut World, kind: Kind, at: Vec2) -> u32 {
    let wildlife = &mut world.wildlife;
    let id = wildlife.ids.next_id();
    let left = rest(&mut wildlife.rng, world.tuning.animals.of(kind));
    let facing_left = wildlife.rng.chance(0.5);
    wildlife.animals.push(Animal {
        id,
        kind,
        at,
        facing_left,
        doing: Doing::Idle { left },
        age: 0,
        watched: 0,
        logged: false,
    });
    id
}

/// A bird that sat on a birdhouse at `at` (D70), startled into the air by
/// the logger at `from`: a bird of the wildlife from now on, heard as any
/// startled bird is.
pub fn flush(world: &mut World, at: Vec2, from: Vec2, events: &mut Vec<Event>) {
    let id = add(world, Kind::Bird, at);
    let ear = ear(world);
    events.push(Event::Startled { animal: id, kind: Kind::Bird });
    let World { wildlife, map, tuning, .. } = world;
    let Wildlife { rng, animals, .. } = wildlife;
    let Some(animal) = animals.iter_mut().find(|animal| animal.id == id) else { return };
    if in_hearing(ear, at) {
        events.push(call(Some(id), Voice::Alarm, at, rng));
    }
    startle(animal, from, tuning.animals.of(Kind::Bird), map, rng);
}

/// Steps of a stand between wanders.
fn rest(rng: &mut Rng, tuning: &KindTuning) -> u32 {
    let [lo, hi] = tuning.rest;
    let seconds = if hi > lo { rng.range_f32(lo, hi) } else { lo };
    (seconds * 60.0).round().max(1.0) as u32
}

/// What startles: the logger, where their feet are, and a loud blow there.
#[derive(Clone, Copy, Debug)]
struct Fright {
    from: Vec2,
    /// Pixels it reaches, or None for the logger, whose reach is each animal's
    /// own `shy`.
    reach: Option<f32>,
    /// The logger sitting still on a seat (D70), who startles only the wary
    /// (D101).
    seated: bool,
}

/// The things that may startle an animal this step: the logger, but sitting
/// still on a seat (D70), a blow of a tool or a crash at their feet among the
/// step's `fresh` events, and the train's nearest point to each animal.
fn frights(world: &World, fresh: &[Event]) -> Vec<Fright> {
    let feet = world.player.feet();
    let loud = world.tuning.animals.loud;
    let mut frights = Vec::new();
    // In town the logger is a world away.
    if !crate::town::here(world) {
        frights.push(Fright { from: feet, reach: None, seated: crate::decor::seated(world) });
    }
    for event in fresh {
        let reach = match event {
            Event::TreeFelled { .. } => loud * 1.5,
            Event::Chopped { .. }
            | Event::SaplingChopped { .. }
            | Event::StumpGround { .. }
            | Event::CutStruck { .. }
            | Event::Bucked { .. } => loud,
            _ => continue,
        };
        frights.push(Fright { from: feet, reach: Some(reach), seated: false });
    }
    frights
}

/// Where the train is, if one is out.
fn train(world: &World) -> Option<Rect> {
    (world.rail.train.as_ref()).map(|train| rail::train_rect(train, &world.map, &world.tuning.rail))
}

/// The point of `rect` nearest `at`.
fn nearest(rect: Rect, at: Vec2) -> Vec2 {
    vec2(at.x.clamp(rect.x, rect.right()), at.y.clamp(rect.y, rect.bottom()))
}

/// What startles the animal at `at`, of `kind`, if anything: the point it runs
/// from.
fn startled_by(
    at: Vec2,
    wary: bool,
    kind: &KindTuning,
    frights: &[Fright],
    train: Option<Rect>,
    from_train: f32,
) -> Option<Vec2> {
    for fright in frights {
        if fright.seated && !wary {
            continue;
        }
        if at.distance(fright.from) < fright.reach.unwrap_or(kind.shy) {
            return Some(fright.from);
        }
    }
    let point = nearest(train?, at);
    (at.distance(point) < from_train).then_some(point)
}

/// One step of every animal, and arrivals and leavings. `fresh` are the events
/// of this step so far.
pub fn step(world: &mut World, fresh: &[Event], events: &mut Vec<Event>) {
    let frights = frights(world, fresh);
    let train = train(world);
    let ear = ear(world);
    let part = clock::now(world);
    let tick = world.clock.tick;
    // What is set down that draws each kind (D101).
    let drawn: Vec<Vec<Vec2>> = Kind::ALL.into_iter().map(|kind| lures(world, kind)).collect();
    let World { wildlife, map, tuning, .. } = world;
    let tuning = &tuning.animals;
    let Wildlife { rng, animals, .. } = wildlife;
    for animal in animals.iter_mut() {
        let kind = tuning.of(animal.kind);
        let lures = &drawn[Kind::ALL.iter().position(|&kind| kind == animal.kind).unwrap_or(0)];
        animal.age = animal.age.saturating_add(1);
        if let Doing::Fly { .. } = animal.doing {
            fly(animal, tuning, rng);
            continue;
        }
        if !room(map, animal.kind, animal.at) {
            step_off(animal, map);
        }
        if let Some(from) = startled_by(animal.at, animal.kind.wary(), kind, &frights, train, tuning.train) {
            if !animal.fleeing() {
                events.push(Event::Startled { animal: animal.id, kind: animal.kind });
                if animal.kind == Kind::Bird && in_hearing(ear, animal.at) {
                    events.push(call(Some(animal.id), Voice::Alarm, animal.at, rng));
                }
            }
            startle(animal, from, kind, map, rng);
            if animal.flying() {
                continue;
            }
        }
        let resting = animal.kind.rests_at_night() && part == Part::Night;
        // Night ends a wander where it is, and it lies down there.
        if resting && matches!(animal.doing, Doing::Walk { .. }) {
            idle(animal, kind, rng);
        }
        match animal.doing.clone() {
            Doing::Idle { left } => {
                if resting {
                    continue;
                }
                if left > 1 {
                    animal.doing = Doing::Idle { left: left - 1 };
                } else {
                    wander(animal, kind, lures, map, rng);
                }
            }
            Doing::Walk { to } => {
                let gap = to - animal.at;
                let speed = if animal.kind.hops() {
                    hop_speed(animal.age, kind.walk, tuning)
                } else {
                    kind.walk
                };
                let reach = speed * DT;
                if gap.length() <= reach.max(0.01) {
                    if room(map, animal.kind, to) {
                        animal.at = to;
                    }
                    idle(animal, kind, rng);
                } else if speed > 0.0 && !walk(animal, gap.normalized() * reach, map) {
                    // Something stands in the way since it set off, such as a
                    // sapling: it stops there rather than walk on the spot.
                    idle(animal, kind, rng);
                }
            }
            Doing::Flee { away, left, .. } => {
                let speed = if animal.kind.hops() {
                    hop_speed(animal.age, kind.run, tuning)
                } else {
                    kind.run
                };
                // Cornered, it stands where it is until the bolt is over.
                if speed > 0.0 {
                    bolt(animal, away, speed * DT, map);
                }
                if left <= 1 {
                    idle(animal, kind, rng);
                } else if let Doing::Flee { left: l, .. } = &mut animal.doing {
                    *l = left - 1;
                }
            }
            Doing::Fly { .. } => {}
        }
    }
    comings_and_goings(world, part, tick);
    calls(world, part, ear, events);
}

/// Where the game hears from: the middle of the view (D38).
pub fn ear(world: &World) -> Vec2 {
    camera::view(world.camera).center()
}

/// Whether a call at `at` is heard from `ear` at all.
pub fn in_hearing(ear: Vec2, at: Vec2) -> bool {
    ear.distance(at) < <World as Game>::HEARING
}

/// A call of `voice` at `at`, one of its recordings picked from `rng`.
fn call(animal: Option<u32>, voice: Voice, at: Vec2, rng: &mut Rng) -> Event {
    let take = 1 + rng.index(sound::takes(voice)) as u32;
    Event::Called { animal, voice, take, x: at.x, y: at.y }
}

/// Counts a wait down; true as it runs out. A wait of 0 is drawn anew from
/// `seconds`, without a call.
fn due(wait: &mut u32, seconds: [f32; 2], rng: &mut Rng) -> bool {
    if *wait == 0 {
        let [lo, hi] = seconds;
        let s = if hi > lo { rng.range_f32(lo, hi) } else { lo };
        *wait = (s * 60.0).round().max(1.0) as u32;
        return false;
    }
    *wait -= 1;
    *wait == 0
}

/// The animals of `kind` on the ground that would be heard, by id and place.
fn callers(animals: &[Animal], kind: Kind, ear: Vec2) -> Vec<(u32, Vec2)> {
    (animals.iter())
        .filter(|a| a.kind == kind && !a.flying() && in_hearing(ear, a.at))
        .map(|a| (a.id, a.at))
        .collect()
}

/// The songs by day, the barks at dusk and at night and the hoots at night,
/// each when its wait runs out and, but for the owl, from an animal of its
/// kind on the ground that would be heard, picked at random; with none, the
/// wait begins again. The owl hoots from `owl` pixels off, any way.
fn calls(world: &mut World, part: Part, ear: Vec2, events: &mut Vec<Event>) {
    let tuning = &world.tuning.animals;
    let wildlife = &mut world.wildlife;
    let rng = &mut wildlife.rng;
    let day = matches!(part, Part::Day | Part::Dawn);
    if day && due(&mut wildlife.song_in, tuning.song, rng) {
        let birds = callers(&wildlife.animals, Kind::Bird, ear);
        if !birds.is_empty() {
            let (bird, at) = birds[rng.index(birds.len())];
            events.push(call(Some(bird), Voice::Song, at, rng));
        }
    }
    if !day && due(&mut wildlife.bark_in, tuning.bark, rng) {
        let foxes = callers(&wildlife.animals, Kind::Fox, ear);
        if !foxes.is_empty() {
            let (fox, at) = foxes[rng.index(foxes.len())];
            events.push(call(Some(fox), Voice::Bark, at, rng));
        }
    }
    if part == Part::Night && due(&mut wildlife.hoot_in, tuning.hoot, rng) {
        let [near, far] = tuning.owl;
        let off = if far > near { rng.range_f32(near, far) } else { near };
        let way = Vec2::from_angle(rng.range_f32(-std::f32::consts::PI, std::f32::consts::PI));
        events.push(call(None, Voice::Hoot, ear + way * off, rng));
    }
}

/// Whether a flight has come down.
fn landed(animal: &Animal) -> bool {
    matches!(animal.doing, Doing::Fly { step, steps, .. } if step >= steps)
}

/// Steps of a flight of `far` pixels at a bird's speed.
fn flight_steps(far: f32, kind: &KindTuning) -> u32 {
    (far / kind.run.max(1.0) * 60.0).round().max(1.0) as u32
}

/// The speed through a hop: still between hops, and quicker while one moves,
/// so the hops together go at `speed`.
fn hop_speed(age: u32, speed: f32, tuning: &AnimalsTuning) -> f32 {
    let every = tuning.hop_every.max(1);
    let steps = tuning.hop_steps.clamp(1, every);
    if age % every < steps {
        speed * every as f32 / steps as f32
    } else {
        0.0
    }
}

/// Stands still for a rest.
fn idle(animal: &mut Animal, kind: &KindTuning, rng: &mut Rng) {
    animal.doing = Doing::Idle { left: rest(rng, kind) };
    animal.age = 0;
}

/// Wanders tried before it stands a while longer.
const WANDERS: u32 = 4;

/// Picks a spot within `roam` that it can walk to straight, with room all the
/// way, and sets off to it; or stands a while longer if none of a few it
/// picks is.
fn wander(animal: &mut Animal, kind: &KindTuning, lures: &[Vec2], map: &Map, rng: &mut Rng) {
    // What draws it, if it is near: more often than not it heads that way,
    // and stops short of it.
    let lure = (lures.iter().copied())
        .filter(|lure| lure.distance(animal.at) < LURE_REACH)
        .min_by(|a, b| a.distance(animal.at).total_cmp(&b.distance(animal.at)));
    // One that comes only for it heads there nearly every time.
    let keen = if animal.kind.home() == Home::Lure { 0.9 } else { 0.6 };
    if let Some(lure) = lure
        && lure.distance(animal.at) > LURE_NEAR + 2.0
        && rng.chance(keen)
    {
        let gap = lure - animal.at;
        // A bird flies there and lands beside it.
        if animal.kind.flies() && gap.length() > LURE_HOP {
            for _ in 0..WANDERS {
                let way = Vec2::from_angle(rng.range_f32(-std::f32::consts::PI, std::f32::consts::PI));
                let to = lure + way * rng.range_f32(LURE_NEAR, LURE_NEAR + 10.0);
                let to = vec2(to.x.round(), to.y.round());
                if room(map, animal.kind, to) {
                    take_off(animal, to, flight_steps(to.distance(animal.at), kind), false);
                    return;
                }
            }
        }
        // The rest walk: straight, or turned to a side where that way is shut.
        // A shorter leg where a whole one finds no way.
        let far = (gap.length() - LURE_NEAR).min(kind.roam);
        for (turn, part) in [(0.0, 1.0), (0.6, 1.0), (-0.6, 1.0), (0.0, 0.5), (1.2, 1.0), (-1.2, 1.0), (0.6, 0.5), (-0.6, 0.5)] {
            let way = Vec2::from_angle(gap.angle() + turn);
            let to = animal.at + way * far * part + vec2(rng.range_f32(-4.0, 4.0), rng.range_f32(-4.0, 4.0));
            let to = vec2(to.x.round(), to.y.round());
            if to.distance(animal.at) > 2.0 && clear_way(map, animal.kind, animal.at, to) {
                face(animal, to - animal.at);
                animal.doing = Doing::Walk { to };
                animal.age = 0;
                return;
            }
        }
    }
    for _ in 0..WANDERS {
        let way = Vec2::from_angle(rng.range_f32(-std::f32::consts::PI, std::f32::consts::PI));
        let far = if kind.roam > 4.0 { rng.range_f32(4.0, kind.roam) } else { kind.roam };
        let to = animal.at + way * far;
        let to = vec2(to.x.round(), to.y.round());
        if clear_way(map, animal.kind, animal.at, to) {
            face(animal, to - animal.at);
            animal.doing = Doing::Walk { to };
            animal.age = 0;
            return;
        }
    }
    animal.doing = Doing::Idle { left: 30 };
}

/// Turns to face along `way` when it goes sideways enough to see.
fn face(animal: &mut Animal, way: Vec2) {
    if way.x.abs() > way.length() * 0.25 {
        animal.facing_left = way.x < 0.0;
    }
}

/// Moves by `delta` if it has room there. False if not: it never slides
/// along what is in its way, which would leave it treading on the spot.
fn walk(animal: &mut Animal, delta: Vec2, map: &Map) -> bool {
    let to = animal.at + delta;
    let moved = room(map, animal.kind, to);
    if moved {
        animal.at = to;
    }
    moved
}

/// Runs `far` pixels along `away`, or turned to either side when that way is
/// shut, keeping the way it found. It stands, cornered, if every way is shut.
fn bolt(animal: &mut Animal, away: Vec2, far: f32, map: &Map) {
    let found = TURNS.into_iter().find_map(|turn| {
        let way = Vec2::from_angle(away.angle() + turn * std::f32::consts::FRAC_PI_4);
        room(map, animal.kind, animal.at + way * far).then_some(way)
    });
    if let Some(way) = found {
        animal.at += way * far;
        face(animal, way);
    }
    if let Doing::Flee { away, cornered, .. } = &mut animal.doing {
        *cornered = found.is_none();
        if let Some(way) = found {
            *away = way;
        }
    }
}

/// Startled by something at `from`: a bird takes flight away from it, as far
/// as its `flee` at its `run`, and any other animal bolts, or keeps bolting,
/// away from it.
fn startle(animal: &mut Animal, from: Vec2, kind: &KindTuning, map: &Map, rng: &mut Rng) {
    let away = (animal.at - from).normalized();
    let away = if away == Vec2::ZERO { vec2(0.0, 1.0) } else { away };
    let left = (kind.flee * 60.0).round().max(1.0) as u32;
    if !animal.kind.flies() {
        if !animal.fleeing() {
            animal.age = 0;
        }
        animal.doing = Doing::Flee { away, left, cornered: false };
        face(animal, away);
        return;
    }
    let far = kind.run * kind.flee;
    for turn in TURNS {
        let way = Vec2::from_angle(away.angle() + turn * 0.4 + rng.range_f32(-0.2, 0.2));
        let to = animal.at + way * far;
        let to = vec2(to.x.round(), to.y.round());
        if room(map, animal.kind, to) {
            take_off(animal, to, left, false);
            return;
        }
    }
    // Nowhere to land that way: it flies off for good.
    take_off(animal, animal.at + away * AWAY, (AWAY / kind.run.max(1.0) * 60.0) as u32, true);
}

/// Sets a bird flying from where it stands to `to`, over `steps`.
fn take_off(animal: &mut Animal, to: Vec2, steps: u32, leaving: bool) {
    face(animal, to - animal.at);
    animal.doing = Doing::Fly {
        from: animal.at,
        to,
        step: 0,
        steps: steps.max(1),
        leaving,
    };
    animal.age = 0;
}

/// A step of a bird's flight; on landing it stands a while.
fn fly(animal: &mut Animal, tuning: &AnimalsTuning, rng: &mut Rng) {
    let Doing::Fly { from, to, step, steps, leaving } = &mut animal.doing else { return };
    *step = (*step + 1).min(*steps);
    let t = *step as f32 / *steps as f32;
    animal.at = *from + (*to - *from) * t;
    if *step >= *steps && !*leaving {
        animal.at = *to;
        idle(animal, tuning.of(animal.kind), rng);
    }
}

/// Steps off a cell that is not its ground, such as a sapling planted where it
/// stood: to the nearest point with room for it within a cell or two.
fn step_off(animal: &mut Animal, map: &Map) {
    if let Some(to) = room_near(map, animal.kind, animal.at) {
        animal.at = to;
    }
}

/// Those over their kind's count leave where no one sees, a bird by flying off,
/// and one of a kind under its count arrives out of view every `arrive_every`
/// steps.
fn comings_and_goings(world: &mut World, part: Part, tick: u32) {
    let view = seen(world);
    let tuning = world.tuning.animals.clone();
    // A bird that left is gone once it is out of sight, or down off the map.
    (world.wildlife.animals)
        .retain(|animal| !(animal.leaving() && (landed(animal) || !view.contains(animal.at))));
    for kind in Kind::ALL {
        let want = want(world, kind, part);
        let mut over = count(&world.wildlife, kind).saturating_sub(want);
        // The newest leave first, those out of view at once.
        let mut index = world.wildlife.animals.len();
        while over > 0 && index > 0 {
            index -= 1;
            let animal = &world.wildlife.animals[index];
            if animal.kind != kind || animal.leaving() {
                continue;
            }
            if !view.contains(animal.at) {
                world.wildlife.animals.remove(index);
                over -= 1;
            } else if kind.flies() && !animal.flying() {
                let animal = &mut world.wildlife.animals[index];
                let away = (animal.at - world.player.feet()).normalized();
                let away = if away == Vec2::ZERO { vec2(0.0, -1.0) } else { away };
                take_off(animal, animal.at + away * AWAY, flight_steps(AWAY, tuning.of(kind)), true);
                over -= 1;
            }
        }
        if tick.is_multiple_of(tuning.arrive_every.max(1))
            && count(&world.wildlife, kind) < want
            && let Some(at) = spot(world, kind, |at| !view.contains(at))
        {
            add(world, kind, at);
        }
    }
}

/// The view and a margin round it: where an animal coming or going is seen.
fn seen(world: &World) -> Rect {
    let view = camera::view(world.camera);
    Rect::new(view.x - SEEN, view.y - SEEN, view.w + 2.0 * SEEN, view.h + 2.0 * SEEN)
}

/// A deer's shape's other stride, its flick, and the first of its run (D112).
const STRIDE_FAR_FRAME: u32 = 5;
const FLICK_FRAME: u32 = 6;
const BOUND_FRAME: u32 = 7;

/// The frame of an animal's sprite: see `animals.sprites`.
pub fn frame(animal: &Animal, tuning: &AnimalsTuning, night: bool) -> u32 {
    let kind = tuning.of(animal.kind);
    let beat = animal.age / kind.frame_steps.max(1);
    let hopping = animal.kind.hops() && hop_speed(animal.age, 1.0, tuning) > 0.0;
    match (&animal.doing, animal.kind.shape()) {
        (Doing::Fly { .. }, _) => 2 + (animal.age / 4) % 2,
        // Cornered, it stands, its head up.
        (Doing::Flee { cornered: true, .. }, _) => 0,
        (Doing::Idle { .. }, Shape::Deer) if night => 4,
        // Standing, its head down most of the time, up a third of it.
        (Doing::Idle { .. }, Shape::Fox) => u32::from((animal.age / 90) % 3 == 2),
        // Its ears and tail flick, twice, in the middle of looking up (D112).
        (Doing::Idle { .. }, Shape::Deer) if (animal.age / 90).is_multiple_of(3) => {
            if matches!(animal.age % 90, 40..46 | 52..58) { FLICK_FRAME } else { 0 }
        }
        (Doing::Idle { .. }, _) => u32::from(!(animal.age / 90).is_multiple_of(3)),
        (_, Shape::Rabbit) => if hopping { 2 } else { 0 },
        (_, Shape::Bird) => u32::from(!hopping),
        // Fleeing, a deer bounds and a fox runs, stretched out and gathered in.
        (Doing::Flee { .. }, Shape::Deer) => BOUND_FRAME + beat % 2,
        (Doing::Flee { .. }, _) if animal.kind == Kind::Fox => 5 + beat % 2,
        // Walking, the near legs, the legs together, the far legs, and together.
        (_, Shape::Deer) => [2, 3, STRIDE_FAR_FRAME, 3][beat as usize % 4],
        (_, _) if matches!(animal.kind, Kind::Fox | Kind::Raccoon | Kind::Bear) => [2, 3, 4, 3][beat as usize % 4],
        (_, _) => 2 + beat % 2,
    }
}

/// How high a hop has it over the ground, in pixels: up and down again over
/// the steps it moves in.
fn hop_height(animal: &Animal, tuning: &AnimalsTuning) -> f32 {
    if !animal.kind.hops() || animal.flying() || matches!(animal.doing, Doing::Idle { .. } | Doing::Flee { cornered: true, .. }) {
        return 0.0;
    }
    let step = animal.age % tuning.hop_every.max(1);
    let along = step as f32 / tuning.hop_steps.max(1) as f32;
    if along >= 1.0 {
        return 0.0;
    }
    let most = if animal.kind.shape() == Shape::Rabbit { 3.0 } else { 2.0 };
    (most * 4.0 * along * (1.0 - along)).round()
}

/// `at` in whole pixels, as the rasterizer snaps it.
pub fn px(at: Vec2) -> Vec2 {
    vec2((at.x + 0.5).floor(), (at.y + 0.5).floor())
}

/// Whether an animal at `at` may show in `view`.
pub fn may_show(at: Vec2, height: f32, view: Rect) -> bool {
    Rect::new(at.x - 12.0, at.y - 18.0 - height, 24.0, 22.0 + height).overlaps(view)
}

/// Each animal's shadow, with the others, under it on the ground.
pub fn draw_shadows(world: &World, view: Rect, d: &mut DrawList) {
    for animal in &world.wildlife.animals {
        if may_show(animal.at, 0.0, view)
            && let Some(frame) = animal.kind.shadow_frame()
        {
            d.sprite("animal_shadow", px(animal.at))
                .frame(frame)
                .blend(Blend::Darker)
                .tag(ANIMAL_SHADOW_TAG, animal.id);
        }
    }
}

/// The animals on the ground that may show, by index, with the y of their feet.
pub fn standing(world: &World, view: Rect) -> Vec<(i32, usize)> {
    (world.wildlife.animals.iter().enumerate())
        .filter(|(_, animal)| !animal.flying() && may_show(animal.at, 0.0, view))
        .map(|(index, animal)| (px(animal.at).y as i32, index))
        .collect()
}

/// An animal on the ground, among the figures by the y of its feet.
pub fn draw(world: &World, index: usize, d: &mut DrawList) {
    let animal = &world.wildlife.animals[index];
    let night = clock::now(world) == Part::Night;
    let up = hop_height(animal, &world.tuning.animals);
    d.sprite(animal.kind.sprite(), px(animal.at) - vec2(0.0, up))
        .frame(frame(animal, &world.tuning.animals, night))
        .flip_x(animal.facing_left)
        .tag(ANIMAL_TAG, animal.id);
}

/// The birds in flight, over every figure.
pub fn draw_flying(world: &World, view: Rect, d: &mut DrawList) {
    let tuning = &world.tuning.animals;
    for animal in world.wildlife.animals.iter().filter(|animal| animal.flying()) {
        let height = animal.height(tuning);
        if may_show(animal.at, height, view) {
            d.sprite(animal.kind.sprite(), px(animal.at - vec2(0.0, height)))
                .frame(frame(animal, tuning, false))
                .flip_x(animal.facing_left)
                .tag(FLYING_TAG, animal.id);
        }
    }
}

/// Each animal's feet box, in the debug layer.
pub fn draw_debug(world: &World, d: &mut DrawList) {
    for animal in &world.wildlife.animals {
        d.debug().rect_outline(feet_rect(animal.at), Color::hex(0xe8b83f));
    }
}

/// Every animal has its own id; one on the ground is on the map, on grass or
/// for a moment on a sapling or a trunk planted at its feet, never on the rail
/// line, the pond or a building; and a flight's step is within it.
pub fn check(world: &World) -> Result<(), String> {
    let animals = &world.wildlife.animals;
    for (index, animal) in animals.iter().enumerate() {
        if animals[..index].iter().any(|other| other.id == animal.id) {
            return Err(format!("two animals have the id {}", animal.id));
        }
        let name = animal.kind.name();
        if let Doing::Fly { step, steps, .. } = animal.doing {
            if steps == 0 || step > steps {
                return Err(format!("{name} {} is at step {step} of a flight of {steps}", animal.id));
            }
            continue;
        }
        let feet = feet_rect(animal.at);
        if !map_rect(&world.map).contains_rect(feet) {
            return Err(format!("{name} {} stands off the map at {:?}", animal.id, animal.at));
        }
        if let Some((cell, kind)) = (world.map.cells_in(feet).into_iter())
            .find(|(_, kind)| !animal.kind.passing().contains(kind))
        {
            return Err(format!(
                "{name} {} stands on {kind} at ({}, {}), not its ground",
                animal.id, cell.col, cell.row
            ));
        }
    }
    Ok(())
}
