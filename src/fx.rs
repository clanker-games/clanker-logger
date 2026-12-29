//! What is seen for a moment and gone (D112): a felled tree coming down, the
//! chips, sawdust, needles, leaves and snow that fly, dust where something heavy
//! lands, an engine's exhaust, and the marks feet and wheels leave in snow and
//! dirt. All of it is a look. The world's rules never read it: a trunk lies on
//! its cells from the step its tree is felled, as it always has (D17), and only
//! its drawing waits for the tree to land. A save keeps none of it.
//!
//! It is fed by the step's events, so no system knows of it, and every number of
//! it comes from a hash of its own count, never from the world's `Rng`, so the
//! orders and the animals draw as they did.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::seasons::{self, Season};
use crate::trees::{self, Look, Species};
use crate::wood::{self, Trunk};
use crate::{Event, Facing, World, bucking, camera, town, truck};

/// The tags of a tree coming down, of what flies and of the marks left.
pub const FALL_TAG: &str = "fall";
pub const BIT_TAG: &str = "bit";
pub const MARK_TAG: &str = "mark";

/// The steps a felled tree stands cracking, and the step it lands on: the beats
/// of the sound `fell`, whose cracks are over by the first and whose crash is on
/// the second.
pub const CRACK_STEPS: u32 = 28;
pub const FALL_STEPS: u32 = 62;

/// The steps of the cracks, each jolting the tree a pixel for `JOLT` steps.
const CRACKS: [u32; 3] = [12, 21, 27];
const JOLT: u32 = 3;

/// The rows of a tree's sprite, and of a giant's.
const TALL: f32 = 28.0;
const GIANT_TALL: f32 = 54.0;

/// The most of each kept, the oldest gone first, so nothing grows without end.
pub const MOST_BITS: usize = 260;
pub const MOST_MARKS: usize = 220;

/// How long a mark shows, in steps: longer in snow.
pub const MARK_STEPS: u32 = 540;
pub const SNOW_MARK_STEPS: u32 = 1500;

/// What a bit is made of, which is how it moves and is drawn.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Stuff {
    /// A chip of wood, a clod or a spray of dust: thrown, it falls and lies.
    Chip,
    /// A needle, a leaf or a flake: it flutters down and lies.
    Flutter,
    /// A puff of dust or exhaust: it swells and thins away.
    Puff,
    /// A breath in the cold: a pixel or two of it, gone soon.
    Breath,
    /// A drop of water: thrown, it falls and is gone.
    Drop,
}

/// One thing in the air or just landed: the point of the ground it is over, its
/// height over it, how both change a step, and its age.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Bit {
    pub stuff: Stuff,
    pub color: Color,
    pub at: Vec2,
    pub up: f32,
    pub way: Vec2,
    pub rise: f32,
    pub age: u32,
    pub life: u32,
}

/// A felled tree coming down (`FALL_STEPS`): the trunk it is, the cell and the
/// look it stood with, and the way it falls.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Fall {
    /// The id of the trunk it lies as, which is not drawn until it lands.
    pub trunk: u32,
    pub tree: u32,
    pub species: Species,
    pub look: Look,
    pub root: Vec2,
    pub giant: bool,
    pub toward: Facing,
    /// The butt of the trunk, and its length in pixels.
    pub butt: Vec2,
    pub long: f32,
    pub age: u32,
}

/// A mark on the ground, a shade darker than what it is on: a foot's or a
/// wheel's, by its box.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Mark {
    pub rect: Rect,
    pub age: u32,
    pub life: u32,
}

/// Money just come in: how much, all of a moment's together, and the steps since.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Pay {
    pub sum: u32,
    pub age: u32,
}

/// A first find for the book, and the steps since.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Find {
    pub entry: crate::book::Entry,
    pub age: u32,
}

/// All of it.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Fx {
    pub falls: Vec<Fall>,
    pub bits: Vec<Bit>,
    pub marks: Vec<Mark>,
    /// How many bits were ever thrown, each one's hash.
    pub thrown: u32,
    /// Where the vehicle driven last left its wheels' marks.
    pub rolled: Option<Vec2>,
    /// Which foot came down last.
    pub left: bool,
    /// The cells of lawn mown a step ago, once counted.
    pub mown: Option<u32>,
    /// The last turn of the truck and of the tractor.
    pub turns: crate::turns::Turns,
    /// The last money that came in, while it shows.
    pub pay: Option<Pay>,
    /// The steps since what is in the arms was picked up, while it comes up.
    pub lift: Option<u32>,
    /// The logger's stoop to the ground: its age and how long it takes (D112).
    pub stoop: Option<(u32, u32)>,
    /// The animals new to the book whose cards are to show, the first's now.
    pub finds: Vec<Find>,
}

/// The palette's colors of what flies.
const WOOD: [Color; 3] = [Color::hex(0xf2c49b), Color::hex(0xa08257), Color::hex(0xd99a73)];
const BARK: [Color; 2] = [Color::hex(0x5c3f2f), Color::hex(0x85603f)];
const NEEDLES: [Color; 3] = [Color::hex(0x3a6b51), Color::hex(0x24493f), Color::hex(0x3a6b51)];
const LEAVES: [Color; 3] = [Color::hex(0x4a7840), Color::hex(0x6f9a4e), Color::hex(0x33593a)];
const FRESH: [Color; 3] = [Color::hex(0x6f9a4e), Color::hex(0xa3b859), Color::hex(0x4a7840)];
const TURNED: [Color; 3] = [Color::hex(0xc4652c), Color::hex(0xe8b83f), Color::hex(0xa3343a)];
const SNOW: [Color; 2] = [Color::hex(0xf2efe0), Color::hex(0xc4cfdc)];
const EARTH: [Color; 2] = [Color::hex(0x7d6449), Color::hex(0x5e4a3c)];
const DUST: Color = Color::hex(0xa08257);
const EXHAUST: Color = Color::hex(0x9a9ba3);
const BREATH: Color = Color::hex(0xf2efe0);
const WATER: [Color; 2] = [Color::hex(0x5289b0), Color::hex(0xf2efe0)];

/// The gravity of a thrown chip, in pixels a step a step, and how fast a leaf or
/// a flake comes down.
const GRAVITY: f32 = 0.09;
const FLUTTER: f32 = 0.28;

impl Fx {
    /// Whether trunk `id` is still coming down.
    pub fn falling(&self, id: u32) -> bool {
        self.falls.iter().any(|fall| fall.trunk == id)
    }

    /// A number in [-1, 1) for the bit being thrown, its part `part`.
    fn roll(&self, part: u32) -> f32 {
        let h = trees::hash(self.thrown.wrapping_mul(0x9e37), part ^ 0x5bd1);
        (h % 2048) as f32 / 1024.0 - 1.0
    }

    fn pick(&self, colors: &[Color]) -> Color {
        colors[(trees::hash(self.thrown, 0x77) as usize) % colors.len()]
    }

    fn throw(&mut self, bit: Bit) {
        self.thrown = self.thrown.wrapping_add(1);
        self.bits.push(bit);
    }

    /// `count` chips thrown up from `at`, mostly `toward`.
    pub fn chips(&mut self, at: Vec2, up: f32, toward: Vec2, count: u32, force: f32, colors: &[Color]) {
        for _ in 0..count {
            let way = toward * (0.25 + 0.35 * self.roll(1).abs()) + vec2(self.roll(2) * 0.45, self.roll(3) * 0.28);
            self.throw(Bit {
                stuff: Stuff::Chip,
                color: self.pick(colors),
                at: at + vec2(self.roll(4) * 1.5, self.roll(5)),
                up,
                way: way * force,
                rise: (0.75 + 0.55 * self.roll(6).abs()) * force,
                age: 0,
                life: 70 + (self.roll(7).abs() * 60.0) as u32,
            });
        }
    }

    /// `count` needles, leaves or flakes coming loose over `at`, up to `spread`
    /// either way and from `low` to `high` over the ground.
    pub fn shed(&mut self, at: Vec2, spread: Vec2, (low, high): (f32, f32), count: u32, colors: &[Color]) {
        for _ in 0..count {
            let up = low + (high - low) * self.roll(1).abs();
            self.throw(Bit {
                stuff: Stuff::Flutter,
                color: self.pick(colors),
                at: at + vec2(self.roll(2) * spread.x, self.roll(3) * spread.y),
                up,
                way: vec2(self.roll(4) * 0.22 - 0.06, self.roll(5) * 0.05),
                rise: 0.15 + 0.35 * self.roll(6).abs(),
                age: 0,
                life: (up / FLUTTER) as u32 + 60 + (self.roll(7).abs() * 70.0) as u32,
            });
        }
    }

    /// A puff at `at`, `up` over the ground, drifting `way`.
    pub fn puff(&mut self, at: Vec2, up: f32, way: Vec2, rise: f32, life: u32, color: Color) {
        let jitter = vec2(self.roll(1) * 0.08, self.roll(2) * 0.04);
        self.throw(Bit { stuff: Stuff::Puff, color, at, up, way: way + jitter, rise, age: 0, life });
    }

    /// `count` drops thrown up where something meets the water.
    pub fn splash(&mut self, at: Vec2, count: u32, force: f32) {
        for _ in 0..count {
            self.throw(Bit {
                stuff: Stuff::Drop,
                color: self.pick(&WATER),
                at,
                up: 0.0,
                way: vec2(self.roll(1) * 0.5, self.roll(2) * 0.2) * force,
                rise: (0.7 + 0.5 * self.roll(3).abs()) * force,
                age: 0,
                life: 60,
            });
        }
    }

    fn mark(&mut self, rect: Rect, life: u32) {
        self.marks.push(Mark { rect, age: 0, life });
    }
}

/// What comes loose from a tree of `species` in `season` when it is struck.
fn foliage(species: Species, season: Season) -> &'static [Color] {
    match (species, season) {
        (_, Season::Winter) => &SNOW,
        (Species::Pine, _) => &NEEDLES,
        (_, Season::Spring) => &FRESH,
        (_, Season::Fall) => &TURNED,
        (_, Season::Summer) => &LEAVES,
    }
}

/// The dust something heavy raises from the ground at `at`: snow in winter, and
/// earth elsewhere.
fn dust(world: &World) -> Color {
    if seasons::now(world) == Season::Winter { SNOW[0] } else { DUST }
}

/// The kind of the ground at `at`, where the logger is.
fn kind_at(world: &World, at: Vec2) -> Option<&str> {
    let map = town::map(world);
    map.cell_at(at).and_then(|cell| map.kind(cell))
}

/// How long a mark at `at` shows: in winter's snow, on dirt, and on fall's wet
/// grass; none on what is hard.
fn mark_life(world: &World, at: Vec2) -> Option<u32> {
    match (kind_at(world, at)?, seasons::now(world)) {
        ("grass" | "dirt" | "gate_grass" | "gate_dirt", Season::Winter) => Some(SNOW_MARK_STEPS),
        ("dirt" | "gate_dirt", _) | ("grass" | "gate_grass", Season::Fall) => Some(MARK_STEPS),
        _ => None,
    }
}

/// One step: what is in the air goes on, a tree that has landed raises its dust,
/// and the step's events throw what they throw.
pub fn step(world: &mut World, events: &[Event]) {
    let mut fx = std::mem::take(&mut world.fx);
    age(&mut fx);
    land(world, &mut fx);
    for event in events {
        feed(world, &mut fx, event);
    }
    // The bobber comes down where it was thrown.
    if let Some(cast) = world.fishing.as_ref().filter(|cast| cast.age == crate::fishing::FLY_STEPS) {
        fx.splash(cast.at, 5, 0.7);
    }
    clippings(world, &mut fx);
    vehicle(world, &mut fx);
    crate::turns::step(world, &mut fx.turns);
    breath(world, &mut fx);
    let over = fx.bits.len().saturating_sub(MOST_BITS);
    fx.bits.drain(..over);
    let over = fx.marks.len().saturating_sub(MOST_MARKS);
    fx.marks.drain(..over);
    world.fx = fx;
}

fn age(fx: &mut Fx) {
    if let Some(find) = fx.finds.first_mut() {
        find.age += 1;
        if find.age >= FIND_STEPS {
            fx.finds.remove(0);
        }
    }
    fx.lift = fx.lift.map(|age| age + 1).filter(|&age| age < LIFT_STEPS);
    fx.stoop = fx.stoop.map(|(age, steps)| (age + 1, steps)).filter(|&(age, steps)| age < steps);
    fx.pay = fx.pay.map(|pay| Pay { age: pay.age + 1, ..pay }).filter(|pay| pay.age < PAY_STEPS);
    for bit in &mut fx.bits {
        bit.age += 1;
        let flying = bit.up > 0.0 || bit.rise > 0.0;
        match bit.stuff {
            Stuff::Puff | Stuff::Breath => {
                bit.at += bit.way;
                bit.up = (bit.up + bit.rise).max(0.0);
                bit.way *= 0.96;
                bit.rise *= 0.97;
            }
            _ if !flying => {}
            Stuff::Flutter => {
                // It swings from side to side as it falls.
                let swing = if (bit.age / 9) % 2 == 0 { 0.16 } else { -0.16 };
                bit.at += bit.way + vec2(swing, 0.0);
                bit.up = (bit.up + bit.rise).max(0.0);
                bit.rise = (bit.rise - 0.05).max(-FLUTTER);
            }
            Stuff::Chip | Stuff::Drop => {
                bit.at += bit.way;
                bit.up = (bit.up + bit.rise).max(0.0);
                bit.rise -= GRAVITY;
                if bit.up <= 0.0 {
                    bit.rise = 0.0;
                    if bit.stuff == Stuff::Drop {
                        bit.life = bit.age;
                    }
                }
            }
        }
    }
    fx.bits.retain(|bit| bit.age < bit.life);
    for mark in &mut fx.marks {
        mark.age += 1;
    }
    fx.marks.retain(|mark| mark.age < mark.life);
}

/// The trees coming down: each a step on, landing on its beat, or at once if its
/// trunk is being cut, was cut or was taken before it.
fn land(world: &World, fx: &mut Fx) {
    let mut landed = Vec::new();
    fx.falls.retain_mut(|fall| {
        fall.age += 1;
        let whole = (world.trunks.iter())
            .any(|trunk| trunk.id == fall.trunk && (trunk.half_meters * wood::PX_PER_M / 2) as f32 == fall.long);
        let cut = world.cut.is_some_and(|cut| cut.line.tree == fall.tree);
        let down = fall.age >= FALL_STEPS || !whole || cut;
        if down {
            landed.push(fall.clone());
        }
        !down
    });
    for fall in landed {
        let season = seasons::now(world);
        let (dx, dy) = fall.toward.delta();
        let way = vec2(dx as f32, dy as f32);
        let side = vec2(way.y, way.x);
        // The crown's part of the trunk, its outer half and more, breaks up.
        let crown = fall.butt + way * (fall.long * 0.68);
        let spread = way * (fall.long * 0.34) + side * if fall.giant { 14.0 } else { 7.0 };
        let spread = vec2(spread.x.abs(), spread.y.abs());
        let many = if fall.giant { 3 } else { 1 };
        fx.shed(crown, spread, (0.0, 6.0), 20 * many, foliage(fall.species, season));
        if season == Season::Winter && fall.species == Species::Pine {
            fx.shed(crown, spread, (0.0, 5.0), 10, &NEEDLES);
        }
        fx.chips(crown, 1.0, vec2(0.0, 0.0), 6 * many, 1.0, &BARK);
        // Dust along both its sides.
        let color = dust(world);
        let mut along = 2.0;
        while along < fall.long {
            for over in [-1.0, 1.0] {
                let at = fall.butt + way * along + side * (over * 3.0);
                fx.puff(at, 0.0, side * (over * 0.22), 0.05, 26, color);
            }
            along += if fall.giant { 10.0 } else { 7.0 };
        }
    }
}

/// What `event` throws.
fn feed(world: &World, fx: &mut Fx, event: &Event) {
    let season = seasons::now(world);
    let facing = world.player.facing;
    let (dx, dy) = facing.delta();
    let ahead = vec2(dx as f32, dy as f32);
    match event {
        Event::Chopped { tree, tool, .. } => {
            let (at, species, giant) = if let Some(tree) = world.trees.iter().find(|each| each.id == *tree) {
                (trees::root(&world.map, tree), tree.species, tree.giant)
            } else if let Some(stump) = world.stumps.iter().find(|stump| stump.id == *tree) {
                (trees::stump_root(&world.map, stump), stump.species, stump.giant)
            } else {
                return;
            };
            // Out of the cut, back past the logger and to the sides.
            let saw = *tool == crate::tools::Tool::Chainsaw;
            let (count, force) = if saw { (5, 0.8) } else { (4, 1.0) };
            let from = at - ahead * if giant { 6.0 } else { 2.0 };
            fx.chips(from, 4.0, ahead * -1.0, count, force, &WOOD);
            let (low, high, wide) = if giant { (20.0, 44.0, 15.0) } else { (9.0, 22.0, 6.0) };
            fx.shed(at + vec2(0.0, 1.0), vec2(wide, 2.0), (low, high), if giant { 7 } else { 4 }, foliage(species, season));
        }
        Event::TreeFelled { tree, trunk, toward, .. } => {
            let Some(stump) = world.stumps.iter().find(|stump| stump.id == *tree) else { return };
            let Some(lying) = world.trunks.iter().find(|each| each.id == *trunk) else { return };
            fx.falls.push(Fall {
                trunk: *trunk,
                tree: *tree,
                species: stump.species,
                look: stump.look,
                root: trees::stump_root(&world.map, stump),
                giant: stump.giant,
                toward: *toward,
                butt: lying.point(&world.map, lying.offset),
                long: (lying.half_meters * wood::PX_PER_M / 2) as f32,
                age: 0,
            });
        }
        Event::SaplingChopped { sapling, .. } => {
            if let Some(young) = world.planted.iter().find(|young| young.id == *sapling) {
                let at = crate::planting::root(&world.map, young);
                fx.shed(at, vec2(3.0, 1.0), (2.0, 8.0), 3, foliage(young.species, season));
            }
        }
        Event::SaplingCleared { cell, .. } => {
            let at = world.map.cell_rect(*cell).center();
            fx.chips(at, 1.0, vec2(0.0, 0.0), 4, 0.8, &EARTH);
            fx.puff(at, 0.0, vec2(0.0, 0.0), 0.05, 20, dust(world));
        }
        Event::StumpGround { stump, .. } => {
            if let Some(stump) = world.stumps.iter().find(|each| each.id == *stump) {
                let at = trees::stump_root(&world.map, stump);
                fx.chips(at, 3.0, vec2(0.0, -0.4), 8, 1.1, &WOOD);
            }
        }
        Event::StumpCleared { cell, .. } => {
            let at = world.map.cell_rect(*cell).center();
            fx.chips(at, 2.0, vec2(0.0, 0.0), 10, 1.1, &WOOD);
            fx.chips(at, 1.0, vec2(0.0, 0.0), 5, 0.8, &EARTH);
        }
        Event::CutStruck { tool, .. } => {
            let Some(at) = mark_point(world) else { return };
            // To the sides of the cut, clear of the logger bent over it.
            let count = if *tool == crate::tools::Tool::Axe { 2 } else { 3 };
            for side in [-1.0, 1.0] {
                fx.chips(at + ahead * 2.0, 2.0, vec2(ahead.y, ahead.x) * (1.6 * side), count, 0.7, &WOOD);
            }
        }
        Event::Bucked { into, .. } => {
            if let Some(piece) = world.trunks.iter().find(|trunk| trunk.id == into[1]) {
                let at = piece.point(&world.map, piece.offset);
                fx.chips(at, 2.0, vec2(0.0, 0.0), 8, 0.9, &WOOD);
                fx.puff(at + vec2(0.0, 2.0), 0.0, vec2(0.0, 0.0), 0.05, 18, dust(world));
            }
        }
        Event::PutDown { trunk } | Event::RolledOff { trunk } => {
            if matches!(event, Event::PutDown { .. }) && world.tractor.as_ref().is_none_or(|tractor| !tractor.driven) {
                fx.stoop = Some((0, STOOP_STEPS - 8));
            }
            if let Some(trunk) = world.trunks.iter().find(|each| each.id == *trunk) {
                settle(world, fx, trunk);
            }
        }
        Event::Planted { cell, .. } => {
            let at = world.map.cell_rect(*cell).center() + vec2(0.0, 2.0);
            fx.chips(at, 1.0, vec2(0.0, 0.0), 6, 0.7, &EARTH);
            fx.stoop = Some((0, STOOP_STEPS));
        }
        Event::Placed { cell, .. } => {
            fx.stoop = Some((0, STOOP_STEPS - 6));
            let at = world.map.cell_rect(*cell).center() + vec2(0.0, 3.0);
            for over in [-1.0, 1.0] {
                fx.puff(at + vec2(over * 3.0, 0.0), 0.0, vec2(over * 0.2, 0.0), 0.04, 20, dust(world));
            }
        }
        Event::Bite { .. } => {
            if let Some(cast) = &world.fishing {
                fx.splash(cast.at, 4, 0.7);
            }
        }
        Event::FishCaught { .. } => {
            if let Some(cast) = &world.fishing {
                fx.splash(cast.at, 14, 1.1);
            }
        }
        Event::Launched { .. } => {
            let chute = crate::mill::chute(&world.map);
            fx.splash(vec2(chute.center().x, chute.bottom() + 2.0), 18, 1.3);
        }
        Event::Footstep { .. } => footprint(world, fx),
        Event::Hoof { x, y } => {
            let at = vec2(x.round(), y.round());
            if let Some(life) = mark_life(world, at) {
                let step = if fx.left { 1.0 } else { -2.0 };
                fx.mark(Rect::new(at.x + step, at.y - 1.0, 1.0, 1.0), life);
            }
        }
        Event::Boarded | Event::TractorStarted | Event::MowerStarted => {
            if let Some((at, up, way)) = exhaust(world) {
                for i in 0..4 {
                    fx.puff(at, up, way * (1.0 + 0.4 * i as f32), 0.14, 40 + 6 * i, EXHAUST);
                }
            }
        }
        // A fish has the card of its catch (`fishing`).
        Event::Discovered { entry } if !matches!(entry, crate::book::Entry::Fish(_)) => {
            fx.finds.push(Find { entry: *entry, age: 0 });
        }
        Event::Lifted { .. } | Event::PickedUp { .. } => {
            fx.lift = Some(0);
            fx.stoop = Some((0, LIFT_STEPS));
            let feet = world.player.feet();
            for side in [-1.0, 1.0] {
                fx.puff(feet + vec2(side * 5.0, 1.0), 0.0, vec2(side * 0.18, 0.0), 0.04, 16, dust(world));
            }
        }
        Event::TookOut { .. } | Event::CharcoalTaken { .. } => fx.lift = Some(0),
        Event::OrderFilled { pay, .. }
        | Event::ScrapSold { pay, .. }
        | Event::GoodSold { pay, .. }
        | Event::QuestDone { pay, .. }
        | Event::ProjectFramed { pay, .. }
            if *pay > 0 =>
        {
            // One soon after another adds to it.
            let before = fx.pay.filter(|before| before.age < PAY_JOIN).map_or(0, |before| before.sum);
            fx.pay = Some(Pay { sum: before + pay, age: 0 });
        }
        _ => {}
    }
}

/// The point of the cut mark, on the trunk it is on.
fn mark_point(world: &World) -> Option<Vec2> {
    let cut = world.cut?;
    let first = *bucking::line(&world.trunks, cut.line).first()?;
    Some(world.trunks[first].point(&world.map, cut.mark))
}

/// The dust of a log set down: a puff under each end and one between.
fn settle(world: &World, fx: &mut Fx, trunk: &Trunk) {
    let rect = trunk.rect(&world.map);
    let color = dust(world);
    let middle = rect.center();
    // Beside the log and not over it, where dust on dirt would seem to eat it.
    let ends = if trunk.toward.is_across() {
        [vec2(rect.x - 1.0, rect.bottom() - 1.0), vec2(rect.right() + 1.0, rect.bottom() - 1.0)]
    } else {
        [vec2(rect.x - 3.0, rect.bottom() - 3.0), vec2(rect.right() + 3.0, rect.bottom() - 3.0)]
    };
    for at in ends {
        let out = if at.x < middle.x { -0.15 } else { 0.15 };
        fx.puff(at, 0.0, vec2(out, 0.0), 0.05, 20, color);
    }
}

/// A foot's mark where the logger steps, one foot then the other: a pixel or two
/// to its side of the line they walk, and in snow a little of it kicked up.
fn footprint(world: &World, fx: &mut Fx) {
    let feet = world.player.feet();
    if seasons::in_puddle(world, crate::town::map(world), feet - vec2(0.0, 1.0)) {
        fx.splash(feet, 4, 0.55);
        return;
    }
    let Some(life) = mark_life(world, feet - vec2(0.0, 1.0)) else { return };
    let step = if fx.left { -2.0 } else { 1.0 };
    fx.left = !fx.left;
    let rect = if world.player.facing.is_across() {
        Rect::new(feet.x - 1.0, feet.y - 2.0 + if step < 0.0 { 0.0 } else { 2.0 }, 2.0, 1.0)
    } else {
        Rect::new(feet.x + step, feet.y - 2.0, 1.0, 2.0)
    };
    fx.mark(rect, life);
    if seasons::now(world) == Season::Winter {
        let (dx, dy) = world.player.facing.delta();
        fx.chips(feet, 0.0, vec2(dx as f32, dy as f32) * -0.3, 1, 0.45, &SNOW);
    }
}

/// Where the exhaust of the vehicle driven comes out: the ground under it, its
/// height, and the way it blows.
fn exhaust(world: &World) -> Option<(Vec2, f32, Vec2)> {
    if town::here(world) {
        return None;
    }
    let back = |facing: Facing| {
        let (dx, dy) = facing.back().delta();
        vec2(dx as f32, dy as f32)
    };
    if let Some(truck) = truck::driven(world) {
        // Its pipe, low behind.
        let rect = truck.rect();
        let way = back(truck.facing);
        let at = rect.center() + vec2(way.x * rect.w / 2.0, way.y * rect.h / 2.0 + if way.y == 0.0 { 3.0 } else { 0.0 });
        return Some((at, 2.0, way * 0.25));
    }
    if let Some(tractor) = crate::tractor::driven(world) {
        // Its stack, standing up out of the hood.
        let ahead = back(tractor.facing) * -1.0;
        return Some((tractor.middle() + ahead * 5.0, 14.0, vec2(-0.12, 0.0)));
    }
    if crate::mower::riding(world)
        && let Some(riding) = &world.mowers.riding
    {
        let way = back(riding.facing);
        return Some((riding.rect().center() + way * 6.0, 4.0, way * 0.12));
    }
    None
}

/// Grass thrown up by a mower from each cell it has just cut.
fn clippings(world: &World, fx: &mut Fx) {
    let cut = world.lawn.cells.len() as u32;
    let before = fx.mown.replace(cut).unwrap_or(cut);
    for mown in world.lawn.cells.iter().skip(before as usize).take(4) {
        let at = world.map.cell_rect(mown.cell()).center();
        fx.chips(at, 1.0, vec2(0.0, 0.0), 3, 0.7, &FRESH);
    }
}

/// The exhaust of the vehicle driven, quicker as it moves, and its wheels' marks
/// where the ground takes them.
fn vehicle(world: &World, fx: &mut Fx) {
    let Some((at, up, way)) = exhaust(world) else {
        fx.rolled = None;
        return;
    };
    let rect = if let Some(truck) = truck::driven(world) {
        truck.rect()
    } else if let Some(tractor) = crate::tractor::driven(world) {
        tractor.rect()
    } else if let Some(riding) = &world.mowers.riding {
        riding.rect()
    } else {
        return;
    };
    let middle = rect.center();
    let last = *fx.rolled.get_or_insert(middle);
    let went = middle - last;
    let moving = went != Vec2::ZERO;
    let time = crate::water::time(world);
    if time.is_multiple_of(if moving { 9 } else { 26 }) {
        fx.puff(at, up, way, 0.12, if moving { 26 } else { 38 }, EXHAUST);
    }
    if went.x.abs().max(went.y.abs()) < 4.0 {
        return;
    }
    fx.rolled = Some(middle);
    if went.x.abs().max(went.y.abs()) > 12.0 {
        return;
    }
    let across = went.x.abs() >= went.y.abs();
    let wheels = if across {
        [vec2(middle.x, rect.bottom() - 7.0), vec2(middle.x, rect.bottom() - 2.0)]
    } else {
        [vec2(rect.x + 2.0, middle.y), vec2(rect.right() - 3.0, middle.y)]
    };
    for wheel in wheels {
        let wheel = vec2(wheel.x.round(), wheel.y.round());
        if seasons::in_puddle(world, &world.map, wheel) {
            fx.splash(wheel, 5, 0.8);
        } else if let Some(life) = mark_life(world, wheel) {
            let mark = if across {
                Rect::new(wheel.x - 2.0, wheel.y, went.x.abs().max(3.0), 1.0)
            } else {
                Rect::new(wheel.x, wheel.y - 2.0, 1.0, went.y.abs().max(3.0))
            };
            fx.mark(mark, life);
        }
    }
}

/// The logger's breath in the winter's cold, now and then.
fn breath(world: &World, fx: &mut Fx) {
    if seasons::now(world) != Season::Winter || truck::riding(world) || crate::clock::asleep(world) {
        return;
    }
    // Quicker at work.
    let every = if world.player.chop.is_some() || crate::haul::heavy(world) { 70 } else { 150 };
    if world.player.facing == Facing::Up || !crate::water::time(world).is_multiple_of(every) {
        return;
    }
    // Clear of the face: ahead of the mouth, or off to a side of it.
    let (dx, _) = world.player.facing.delta();
    let out = if dx == 0 { 1.0 } else { dx as f32 };
    for i in 0..2 {
        fx.throw(Bit {
            stuff: Stuff::Breath,
            color: BREATH,
            at: world.player.feet() + vec2(out * (5.0 + i as f32), 1.0),
            up: 9.0,
            way: vec2(out * (0.1 + 0.05 * i as f32), 0.0),
            rise: 0.05,
            age: 0,
            life: 26 + 8 * i,
        });
    }
}

/// The marks, a shade darker than the ground: drawn with the shadows, before
/// them, so where one lies on another the ground darkens once.
pub fn draw_marks(world: &World, view: Rect, d: &mut DrawList) {
    for (index, mark) in world.fx.marks.iter().enumerate() {
        if !mark.rect.overlaps(view) {
            continue;
        }
        // It fills in as it goes: first it is shorter, then half of them show.
        let left = 1.0 - mark.age as f32 / mark.life.max(1) as f32;
        if left < 0.15 && index % 2 == 0 {
            continue;
        }
        let Rect { x, y, w, h } = mark.rect;
        let rect = if left < 0.35 { Rect::new(x, y, (w - 1.0).max(1.0), (h - 1.0).max(1.0)) } else { mark.rect };
        d.rect(rect, Color::BLACK).blend(Blend::Darker).tag(MARK_TAG, index as u32);
    }
}

/// The steps the card of a first find shows, sliding in and out among them.
pub const FIND_STEPS: u32 = 230;

/// The steps a load takes up into the arms, and how far it comes.
pub const LIFT_STEPS: u32 = 10;
const LIFT_UP: f32 = 8.0;

/// How far under its place in the arms the load still is: fast off the ground,
/// then slower.
pub fn lift(world: &World) -> f32 {
    let Some(age) = world.fx.lift else { return 0.0 };
    let left = 1.0 - (age + 1) as f32 / LIFT_STEPS as f32;
    (LIFT_UP * left * left).round()
}

/// The steps the logger takes to stoop, plant a sapling and stand up again, and
/// those of them that go on the way down and on the way up.
pub const STOOP_STEPS: u32 = 24;
const STOOP_EASE: u32 = 4;

/// How far the logger stoops now: 0 not at all, 1 half way, 2 right down.
pub fn stoop(world: &World) -> u32 {
    let Some((age, steps)) = world.fx.stoop else { return 0 };
    if age < STOOP_EASE || age + STOOP_EASE >= steps { 1 } else { 2 }
}

/// The steps money come in shows, those within which the next adds to it, and
/// those its card takes to slide out and back.
pub const PAY_STEPS: u32 = 100;
const PAY_JOIN: u32 = 70;
const PAY_SLIDE: u32 = 10;
/// The tag of its card and its coins.
pub const PAY_TAG: &str = "pay";

/// Where the money's card stands, in screen space: over the open menu's money,
/// or over the logger's head.
fn pay_at(world: &World, wide: f32) -> Vec2 {
    if world.menu.is_some() {
        return vec2(crate::menu::PANEL.right() - wide - 6.0, crate::menu::PANEL.y - 1.0);
    }
    let head = world.player.feet() - world.camera - vec2(wide / 2.0, 34.0);
    vec2(head.x.round().clamp(2.0, 318.0 - wide), head.y.round().max(16.0))
}

/// Money come in, before the menu: a card with the sum that slides up from
/// behind its panel, stays a moment and slides back.
pub fn draw_pay(world: &World, d: &mut DrawList) {
    let Some(pay) = world.fx.pay else { return };
    let text = format!("+${}", pay.sum);
    let wide = 8.0 * text.len() as f32 + 7.0;
    let out = pay.age.min(PAY_STEPS - 1 - pay.age).min(PAY_SLIDE) as f32 / PAY_SLIDE as f32;
    let foot = pay_at(world, wide);
    let top = foot.y - (13.0 * out).round();
    d.rect(Rect::new(foot.x, top, wide, 14.0), Color::hex(0xb07a2a)).tag(PAY_TAG, 0);
    d.rect(Rect::new(foot.x + 1.0, top + 1.0, wide - 2.0, 13.0), Color::hex(0x1a1c2c)).tag(PAY_TAG, 0);
    d.text(vec2(foot.x + 4.0, top + 3.0), &text, Color::hex(0xe8b83f)).tag(PAY_TAG, 0);
}

/// The coins of money come in, over the menu: up out of the card in an arc,
/// turning over as they go.
pub fn draw_coins(world: &World, d: &mut DrawList) {
    let Some(pay) = world.fx.pay else { return };
    let wide = 8.0 * format!("+${}", pay.sum).len() as f32 + 7.0;
    let from = pay_at(world, wide) + vec2(wide / 2.0, -8.0);
    // More of them for more money.
    let coins = (3 + pay.sum / 60).min(9);
    for coin in 0..coins {
        let h = trees::hash(coin, pay.sum);
        let age = pay.age as f32 - 3.0 * coin as f32;
        if !(0.0..46.0).contains(&age) {
            continue;
        }
        // To one side and the other in turn.
        let way = (0.15 + (h % 100) as f32 / 130.0) * if coin % 2 == 0 { 1.0 } else { -1.0 };
        let rise = 0.5 + ((h >> 9) % 100) as f32 / 140.0;
        let at = from + vec2(way * age, -rise * age + 0.045 * age * age);
        d.sprite("coin", vec2(at.x.round(), at.y.round()))
            .frame((pay.age / 4 + coin) % 4)
            .tag(PAY_TAG, 1 + coin);
    }
}

/// How far down a tree is on step `age` of its fall, from 0 standing to 1 lying:
/// slow at first, then faster to the ground.
pub fn down(age: u32) -> f32 {
    let t = age.saturating_sub(CRACK_STEPS) as f32 / (FALL_STEPS - CRACK_STEPS) as f32;
    let t = t.clamp(0.0, 1.0);
    t * t * (0.35 + 0.65 * t)
}

/// The y of the foot a tree coming down is sorted by among the figures: its
/// root's, and falling down the screen its lowest part's.
pub fn foot(fall: &Fall) -> i32 {
    let p = down(fall.age);
    if fall.toward == Facing::Down && p > 0.5 {
        (fall.butt.y + fall.long * (2.0 * p - 1.0)) as i32
    } else {
        fall.root.y as i32
    }
}

/// The name of the sprite of a tree falling down the screen.
fn down_sprite(species: Species, season: Season) -> &'static str {
    match (species, season) {
        (Species::Pine, Season::Winter) => "pine_winter_down",
        (Species::Pine, _) => "pine_down",
        (Species::Maple, Season::Winter) => "maple_winter_down",
        (Species::Maple, Season::Spring) => "maple_spring_down",
        (Species::Maple, Season::Summer) => "maple_down",
        (Species::Maple, Season::Fall) => "maple_fall_down",
        (Species::Oak, Season::Winter) => "giant_oak_winter_down",
        (Species::Oak, Season::Spring) => "giant_oak_spring_down",
        (Species::Oak, Season::Summer) => "giant_oak_down",
        (Species::Oak, Season::Fall) => "giant_oak_fall_down",
    }
}

/// A tree coming down: it cracks, a pixel's jolt at each, then turns about its
/// foot to a side, or away up the screen or down it, its sprite drawn out from
/// the height it stood to the length it lies; its trunk shows out from under the
/// crown as it nears the ground.
pub fn draw_fall(world: &World, index: usize, d: &mut DrawList) {
    let fall = &world.fx.falls[index];
    let season = seasons::now(world);
    let p = down(fall.age);
    let tall = if fall.giant { GIANT_TALL } else { TALL };
    let (dx, dy) = fall.toward.delta();
    let way = vec2(dx as f32, dy as f32);
    let name = seasons::tree_sprite(fall.species, season);
    let at = fall.root + (fall.butt - fall.root) * p;
    if p == 0.0 {
        let jolt = CRACKS.iter().position(|&crack| (crack..crack + JOLT).contains(&fall.age));
        let shift = match jolt {
            Some(n) if n % 2 == 0 => 1.0,
            Some(_) => -1.0,
            None => 0.0,
        };
        d.sprite(name, at + vec2(shift, 0.0))
            .frame(fall.look.frame)
            .stretch(0, fall.look.stretch)
            .flip_x(fall.look.flip)
            .tag(FALL_TAG, fall.tree);
        return;
    }
    // Its trunk, drawn out behind the crown over the last of the way.
    let late = ((p - 0.55) / 0.45).max(0.0);
    match fall.toward {
        Facing::Left | Facing::Right => {
            let out = (fall.long - tall).max(0.0) * late;
            if late > 0.0 {
                let look = wood::Look {
                    species: fall.species,
                    tree: fall.tree,
                    offset: 0,
                    half_meters: (fall.long * 2.0 / wood::PX_PER_M as f32) as u32,
                    crown: true,
                };
                if late > 0.75 {
                    wood::draw_log(&look, fall.butt, fall.toward, (FALL_TAG, fall.tree), d);
                }
            }
            let turn = std::f32::consts::FRAC_PI_2 * p * way.x;
            d.sprite(name, at + way * out)
                .frame(fall.look.frame)
                .flip_x(fall.look.flip)
                .rotate(turn)
                .tag(FALL_TAG, fall.tree);
        }
        Facing::Up => {
            let more = (fall.long - tall) * p + fall.look.stretch as f32 * (1.0 - p);
            d.sprite(name, at)
                .frame(fall.look.frame)
                .stretch(0, more as i32)
                .flip_x(fall.look.flip)
                .tag(FALL_TAG, fall.tree);
        }
        Facing::Down => {
            let (name, long) = if p < 0.5 {
                (name, tall * (1.0 - 2.0 * p))
            } else {
                (down_sprite(fall.species, season), fall.long * (2.0 * p - 1.0))
            };
            let more = (long.max(5.0) - tall) as i32;
            d.sprite(name, at)
                .frame(fall.look.frame)
                .stretch(0, more)
                .flip_x(fall.look.flip)
                .tag(FALL_TAG, fall.tree);
        }
    }
}

/// What has come to rest, flat on the ground.
pub fn draw_ground(world: &World, view: Rect, d: &mut DrawList) {
    draw_bits(world, view, false, d);
}

/// What is in the air, over the figures.
pub fn draw_over(world: &World, d: &mut DrawList) {
    draw_bits(world, camera::view(world.camera), true, d);
}

fn draw_bits(world: &World, view: Rect, flying: bool, d: &mut DrawList) {
    for (index, bit) in world.fx.bits.iter().enumerate() {
        // Dust stays low, under the figures; exhaust and breath go over them.
        let air = match bit.stuff {
            Stuff::Puff => bit.up >= 4.0,
            Stuff::Breath => true,
            _ => bit.up > 0.0 || bit.rise > 0.0,
        };
        if air != flying {
            continue;
        }
        let at = vec2(bit.at.x.round(), (bit.at.y - bit.up).round());
        if !view.contains(at) {
            continue;
        }
        let id = index as u32;
        if bit.stuff == Stuff::Puff {
            draw_puff(bit, at, id, d);
            continue;
        }
        // A chip and a leaf turn over as they fly: now wide, now a pixel.
        let wide = match bit.stuff {
            Stuff::Drop => 1.0,
            Stuff::Breath if (8..bit.life - 8).contains(&bit.age) => 2.0,
            Stuff::Breath => 1.0,
            _ if !air => 1.0 + (id % 2) as f32,
            _ if (bit.age / 5 + id).is_multiple_of(2) => 2.0,
            _ => 1.0,
        };
        d.rect(Rect::new(at.x, at.y, wide, 1.0), bit.color).tag(BIT_TAG, id);
    }
}

/// A puff: a round with a smaller one at its shoulder, swelling over most of its
/// life and then coming apart into wisps.
fn draw_puff(bit: &Bit, at: Vec2, id: u32, d: &mut DrawList) {
    let life = bit.age as f32 / bit.life.max(1) as f32;
    let mut put = |x: f32, y: f32, w: f32, h: f32| {
        d.rect(Rect::new(at.x + x, at.y + y, w, h), bit.color).tag(BIT_TAG, id);
    };
    let side = if id.is_multiple_of(2) { 1.0 } else { -1.0 };
    if life < 0.15 {
        put(0.0, 0.0, 1.0, 1.0);
    } else if life < 0.35 {
        put(-1.0, 0.0, 3.0, 1.0);
        put(0.0, -1.0, 1.0, 3.0);
    } else if life < 0.7 {
        put(-2.0, -1.0, 5.0, 3.0);
        put(-1.0, -2.0, 3.0, 5.0);
        put(2.0 * side - 0.5 + 0.5 * side, -2.0, 1.0, 2.0);
        // Dust and snow catch the light on top.
        if bit.color == DUST || bit.color == SNOW[0] {
            let lit = if bit.color == DUST { WOOD[0] } else { Color::hex(0xf2efe0) };
            d.rect(Rect::new(at.x - 1.0, at.y - 2.0, 2.0, 1.0), lit).tag(BIT_TAG, id);
        }
    } else if life < 0.85 {
        put(-2.0, -1.0, 2.0, 1.0);
        put(1.0, -2.0, 2.0, 1.0);
        put(side, 1.0, 2.0, 1.0);
    } else {
        put(-2.0 * side, -2.0, 1.0, 1.0);
        put(2.0 * side, 0.0, 1.0, 1.0);
    }
}

/// Nothing here grows without end.
pub fn check(world: &World) -> Result<(), String> {
    let fx = &world.fx;
    if fx.bits.len() > MOST_BITS || fx.marks.len() > MOST_MARKS {
        return Err(format!("{} bits and {} marks at once", fx.bits.len(), fx.marks.len()));
    }
    if let Some(fall) = fx.falls.iter().find(|fall| fall.age >= FALL_STEPS) {
        return Err(format!("tree {} is still coming down on step {}", fall.tree, fall.age));
    }
    Ok(())
}

/// Whether a tree coming down may show in `view`.
pub fn may_show(fall: &Fall, view: Rect) -> bool {
    let reach = fall.long.max(GIANT_TALL) + 20.0;
    Rect::new(fall.root.x - reach, fall.root.y - reach, 2.0 * reach, 2.0 * reach).overlaps(view)
}
