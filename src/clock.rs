//! Days and nights, and sleep (D10, D29). The clock counts the steps of the day
//! from morning: day, dusk, night and dawn, then morning again. The light is
//! the engine's light layer over the world: none by day, a warm evening and the
//! night's dim blue, and a lantern round the logger, the warehouse's windows,
//! the engine's lamp and the signals' lamps from dusk to dawn.
//!
//! Sleep, from the warehouse's menu from dusk until dawn, fades the world out,
//! skips to the next morning and does the morning's bookkeeping, then fades
//! it in. The buttons do nothing while it fades.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::lights::{Spec, put};
use crate::projects::Project;
use crate::{Event, Facing, World, errand, orders, planting, rail, town, tractor, truck};

pub const LANTERN_TAG: &str = "lantern";
pub const WINDOW_TAG: &str = "window";
pub const LAMP_TAG: &str = "train_lamp";
pub const SIGNAL_LAMP_TAG: &str = "signal_lamp";
/// In town (D54): the square's lamps, and the windows of a home with someone in.
pub const STREET_LAMP_TAG: &str = "street_lamp";
pub const HOME_WINDOW_TAG: &str = "home_window";
/// The glass of a lit window (D112), and the light at the cabin's.
pub const PANE_TAG: &str = "lit_pane";
pub const CABIN_WINDOW_TAG: &str = "cabin_window";
/// The light through the church's glass and the nursery's.
pub const GLASS_TAG: &str = "lit_glass";
/// The headlights of the vehicle the logger drives (D80): the truck's, id 0,
/// or the tractor's, id 1.
pub const HEADLIGHT_TAG: &str = "headlights";

/// The middles of the warehouse's two windows, from the bottom-left of its
/// sprite.
pub const WINDOWS: [Vec2; 2] = [vec2(8.0, -14.0), vec2(40.0, -14.0)];

/// The lantern's height over the logger's feet, at their hand.
pub const LANTERN_UP: f32 = 6.0;

/// A lit signal lamp's place from the signal's foot: the left lamp or the right.
pub const SIGNAL_LAMPS: [Vec2; 2] = [vec2(-2.5, -10.5), vec2(2.5, -10.5)];

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ClockTuning {
    /// Seconds of each part of the day, in order from morning.
    pub day: f32,
    pub dusk: f32,
    pub night: f32,
    pub dawn: f32,
    /// The light that falls everywhere: halfway through dusk, at night, and
    /// halfway through dawn. White, by day, changes nothing.
    pub dusk_ambient: Color,
    pub night_ambient: Color,
    pub dawn_ambient: Color,
    /// The lantern round the logger, the warehouse's windows, the engine's lamp
    /// and the signals' lamps, each a radius in pixels and a color.
    pub lantern_radius: f32,
    pub lantern_color: Color,
    pub window_radius: f32,
    pub window_color: Color,
    pub lamp_radius: f32,
    pub lamp_color: Color,
    pub signal_radius: f32,
    pub signal_color: Color,
    /// The headlights of the truck and the tractor (D80): a beam ahead of the
    /// one the logger drives, its reach in pixels, its color, and the half
    /// angle either side of the way it faces, in radians.
    pub headlight_radius: f32,
    pub headlight_color: Color,
    pub headlight_spread: f32,
    /// The most light any pixel gets over the ambient, each channel, however
    /// many lights fall on it (D80, D93): one full light's, the layer's most.
    pub light_max: Color,
    /// Seconds sleep fades the world out, and then in.
    pub fade: f32,
}

impl ClockTuning {
    fn steps(seconds: f32) -> u32 {
        (seconds * 60.0).round().max(1.0) as u32
    }

    /// The steps each part starts on, from morning, and the day's length.
    pub fn bounds(&self) -> [u32; 4] {
        let dusk = Self::steps(self.day);
        let night = dusk + Self::steps(self.dusk);
        let dawn = night + Self::steps(self.night);
        [dusk, night, dawn, dawn + Self::steps(self.dawn)]
    }

    /// Steps from morning to morning.
    pub fn length(&self) -> u32 {
        self.bounds()[3]
    }

    pub fn fade_steps(&self) -> u32 {
        Self::steps(self.fade)
    }
}

/// A part of the day.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Part {
    Day,
    Dusk,
    Night,
    Dawn,
}

impl Part {
    pub fn name(self) -> &'static str {
        match self {
            Part::Day => "day",
            Part::Dusk => "dusk",
            Part::Night => "night",
            Part::Dawn => "dawn",
        }
    }
}

/// The clock.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Clock {
    /// The day's count, from 1.
    pub day: u32,
    /// Steps since this morning.
    pub tick: u32,
    /// Steps of sleep's fade, out and then in, while the logger sleeps.
    pub sleep: Option<u32>,
}

impl Clock {
    pub fn new() -> Clock {
        Clock {
            day: 1,
            tick: 0,
            sleep: None,
        }
    }
}

impl Default for Clock {
    fn default() -> Self {
        Clock::new()
    }
}

/// The part of the day at `tick`, and how far through it, from 0 to 1.
pub fn part(tuning: &ClockTuning, tick: u32) -> (Part, f32) {
    let [dusk, night, dawn, end] = tuning.bounds();
    let (part, from, to) = if tick < dusk {
        (Part::Day, 0, dusk)
    } else if tick < night {
        (Part::Dusk, dusk, night)
    } else if tick < dawn {
        (Part::Night, night, dawn)
    } else {
        (Part::Dawn, dawn, end)
    };
    (part, (tick - from) as f32 / (to - from).max(1) as f32)
}

/// The hour on a clock's face at `tick` (D57), from 0 to 24: morning comes at
/// six, the day runs to six in the evening, dusk to seven, the night to five
/// and dawn to six again.
pub fn hour(tuning: &ClockTuning, tick: u32) -> f32 {
    let (part, through) = part(tuning, tick);
    let (from, hours) = match part {
        Part::Day => (6.0, 12.0),
        Part::Dusk => (18.0, 1.0),
        Part::Night => (19.0, 10.0),
        Part::Dawn => (5.0, 1.0),
    };
    (from + hours * through) % 24.0
}

/// The part of the day now.
pub fn now(world: &World) -> Part {
    part(&world.tuning.clock, world.clock.tick).0
}

/// The season's day and, after it, its part, as the menu's title shows them:
/// "Winter 2", "Winter 2 dusk" (D96).
pub fn label(world: &World) -> String {
    let day = crate::seasons::label(world);
    match now(world) {
        Part::Day => day,
        part => format!("{day} {}", part.name()),
    }
}

/// Whether the logger may sleep now: from dusk until dawn, not already asleep.
pub fn can_sleep(world: &World) -> bool {
    world.clock.sleep.is_none() && now(world) != Part::Day
}

/// Goes to sleep where it may: the menu closes and the world fades out.
/// Returns whether it did.
pub fn sleep(world: &mut World, events: &mut Vec<Event>) -> bool {
    if !can_sleep(world) {
        return false;
    }
    world.menu = None;
    world.clock.sleep = Some(0);
    events.push(Event::Slept { day: world.clock.day });
    true
}

/// Whether the logger is asleep, when the buttons do nothing.
pub fn asleep(world: &World) -> bool {
    world.clock.sleep.is_some()
}

/// One step of the clock, first in the world's step: the day goes on, or the
/// sleep's fade, which wakes to the morning's bookkeeping halfway.
pub fn step(world: &mut World, events: &mut Vec<Event>) {
    let fade = world.tuning.clock.fade_steps();
    if let Some(sleep) = world.clock.sleep {
        let sleep = sleep + 1;
        world.clock.sleep = (sleep < 2 * fade).then_some(sleep);
        if sleep == fade {
            morning(world, true, events);
        }
        return;
    }
    world.clock.tick += 1;
    if world.clock.tick >= world.tuning.clock.length() {
        morning(world, false, events);
    }
}

/// Morning: the next day begins, and every sapling grows a stage. After sleep,
/// the bookkeeping: the oldest
/// unfilled order leaves the board for a new one, the night's train and its
/// smoke are gone, and the next is due at the first of the day's times.
pub fn morning(world: &mut World, slept: bool, events: &mut Vec<Event>) {
    world.clock.tick = 0;
    world.clock.day += 1;
    if slept {
        orders::rotate(world, events);
        // The logs the night's train took from the station lie on the log
        // deck at morning (D66, D74).
        crate::station::arrive(world, events);
        // The mill's logs on the river land at the boom (D77).
        crate::mill::morning(world, events);
        world.rail.train = None;
        world.rail.puffs.clear();
        world.rail.until = world.tuning.rail.first_due();
    }
    events.push(Event::Morning {
        day: world.clock.day,
        slept,
    });
    // Saplings grow every morning, slept or not (D31).
    planting::grow(world, events);
    // The farm's acorns and maple saplings come back each week (D87).
    crate::shop::morning(world);
    // And the general store buys goods again each week (D98).
    crate::workshop::morning(world);
    // The barn's site stands as a barn, slept or not (D56).
    crate::barn::morning(world, events);
    // And the saw shed's (D87).
    crate::shed::morning(world, events);
    // A kiln burning is charcoal by morning, slept or not (D86).
    crate::kiln::morning(world, events);
    // A project of the town framed stands, slept or not (D88).
    crate::projects::morning(world, events);
    // Mown grass grows back after a week, slept or not (D91).
    crate::lawn::morning(world);
}

fn mix(a: Color, b: Color, t: f32) -> Color {
    let t = t.clamp(0.0, 1.0);
    let channel = |a: u8, b: u8| (f32::from(a) + (f32::from(b) - f32::from(a)) * t).round() as u8;
    Color::rgb(channel(a.r, b.r), channel(a.g, b.g), channel(a.b, b.b))
}

/// `color` under a light of `by`, channel by channel: the day's grey under
/// rain (D96).
fn tint(color: Color, by: Color) -> Color {
    let channel = |a: u8, b: u8| ((u16::from(a) * u16::from(b) + 127) / 255) as u8;
    Color::rgb(channel(color.r, by.r), channel(color.g, by.g), channel(color.b, by.b))
}

fn scale(color: Color, by: f32) -> Color {
    mix(Color::BLACK, color, by)
}

/// The light that falls everywhere at `tick`, before sleep's fade: white by day.
pub fn ambient(tuning: &ClockTuning, tick: u32) -> Color {
    let (part, t) = part(tuning, tick);
    let halves = |a: Color, mid: Color, b: Color| {
        if t < 0.5 { mix(a, mid, t * 2.0) } else { mix(mid, b, t * 2.0 - 1.0) }
    };
    match part {
        Part::Day => Color::WHITE,
        Part::Dusk => halves(Color::WHITE, tuning.dusk_ambient, tuning.night_ambient),
        Part::Night => tuning.night_ambient,
        Part::Dawn => halves(tuning.night_ambient, tuning.dawn_ambient, Color::WHITE),
    }
}

/// Whether the lamps are lit at `tick`: from halfway through dusk to halfway
/// through dawn.
pub fn lamps_lit(tuning: &ClockTuning, tick: u32) -> bool {
    match part(tuning, tick) {
        (Part::Day, _) => false,
        (Part::Dusk, t) => t >= 0.5,
        (Part::Night, _) => true,
        (Part::Dawn, t) => t < 0.5,
    }
}

/// How bright the world is through sleep's fade, from 1 down to 0 and back,
/// or the trip's to town or home (D46).
pub fn brightness(world: &World) -> f32 {
    let fade = world.tuning.clock.fade_steps() as f32;
    let sleep = match world.clock.sleep {
        None => 1.0,
        Some(sleep) => ((sleep as f32 - fade).abs() / fade).min(1.0),
    };
    sleep.min(town::brightness(world)).min(crate::ending::brightness(world))
}

/// The tag of the moon and the stars over the dark of sleep's fade.
pub const NIGHT_SKY_TAG: &str = "night_sky";

/// The stars over the dark, at most.
const STARS: u32 = 46;

/// The night going by while the logger sleeps (D112), over the dark of the
/// fade: stars coming out and going in, and the moon crossing the sky.
pub fn draw_sky(world: &World, d: &mut DrawList) {
    let Some(sleep) = world.clock.sleep else { return };
    let fade = world.tuning.clock.fade_steps().max(1) as f32;
    // From 1 where the world is wholly dark down to 0 where it is wholly seen.
    let dark = 1.0 - (sleep as f32 - fade).abs() / fade;
    for star in 0..STARS {
        let h = crate::trees::hash(star, 0x57a2);
        if dark < 0.45 + (h % 100) as f32 * 0.004 {
            continue;
        }
        let at = vec2(((h >> 7) % 320) as f32, ((h >> 16) % 150) as f32);
        let bright = (sleep / 9 + star).is_multiple_of(4);
        let color = Color::hex(if h.is_multiple_of(3) { 0xf2efe0 } else { 0x5289b0 });
        if bright && h.is_multiple_of(3) {
            d.rect(Rect::new(at.x - 1.0, at.y, 3.0, 1.0), Color::hex(0x5289b0)).tag(NIGHT_SKY_TAG, star);
            d.rect(Rect::new(at.x, at.y - 1.0, 1.0, 3.0), Color::hex(0x5289b0)).tag(NIGHT_SKY_TAG, star);
        }
        d.rect(Rect::new(at.x, at.y, 1.0, 1.0), color).tag(NIGHT_SKY_TAG, star);
    }
    if dark > 0.5 {
        // Half the fade out to half the fade in, across the middle of the screen.
        let across = (sleep as f32 / fade - 0.5).clamp(0.0, 1.0);
        let up = (across * std::f32::consts::PI).sin();
        let at = vec2(100.0 + 120.0 * across, 92.0 - 34.0 * up);
        d.sprite("moon", vec2(at.x.round(), at.y.round())).tag(NIGHT_SKY_TAG, STARS);
    }
}

/// The angle, clockwise from +x on screen, of the way `facing` points.
pub fn angle(facing: Facing) -> f32 {
    match facing {
        Facing::Right => 0.0,
        Facing::Down => std::f32::consts::FRAC_PI_2,
        Facing::Left => std::f32::consts::PI,
        Facing::Up => -std::f32::consts::FRAC_PI_2,
    }
}

/// The middle of the end of a vehicle's footprint `rect` that faces `facing`.
fn nose(rect: Rect, facing: Facing) -> Vec2 {
    let middle = rect.center();
    match facing {
        Facing::Right => vec2(rect.right(), middle.y),
        Facing::Left => vec2(rect.x, middle.y),
        Facing::Down => vec2(middle.x, rect.bottom()),
        Facing::Up => vec2(middle.x, rect.y),
    }
}

/// The headlights of the vehicle the logger drives (D80): where the beam
/// starts, the front of its footprint, the way it points, and its tag's id,
/// 0 the truck's, at home or in town (D59), and 1 the tractor's. None on foot.
pub fn headlights(world: &World) -> Option<(Vec2, f32, u32)> {
    if let Some(truck) = truck::driven(world) {
        let (at, facing) = errand::errand(world).map_or((truck.at, truck.facing), |errand| (errand.at, errand.facing));
        return Some((nose(truck::footprint(at, facing), facing), angle(facing), 0));
    }
    let tractor = tractor::driven(world)?;
    Some((nose(tractor.rect(), tractor.facing), angle(tractor.facing), 1))
}

/// Panes of glass, from the bottom-left of their building's sprite: a home's
/// two windows of four, the warehouse's of two and the cabin's of two.
pub const HOME_PANES: [Rect; 8] = panes([6.0, 9.0, 29.0, 32.0]);
pub const WAREHOUSE_PANES: [Rect; 4] =
    [Rect::new(6.0, -16.0, 2.0, 3.0), Rect::new(9.0, -16.0, 1.0, 3.0), Rect::new(38.0, -16.0, 2.0, 3.0), Rect::new(41.0, -16.0, 1.0, 3.0)];
pub const CABIN_PANES: [Rect; 4] =
    [Rect::new(6.0, -18.0, 3.0, 6.0), Rect::new(10.0, -18.0, 3.0, 6.0), Rect::new(27.0, -18.0, 3.0, 6.0), Rect::new(31.0, -18.0, 3.0, 6.0)];

const fn panes(x: [f32; 4]) -> [Rect; 8] {
    let mut all = [Rect::new(0.0, 0.0, 2.0, 2.0); 8];
    let mut at = 0;
    while at < 8 {
        all[at] = Rect::new(x[at % 4], if at < 4 { -17.0 } else { -14.0 }, 2.0, 2.0);
        at += 1;
    }
    all
}

/// How often someone passes the window indoors, and the steps it takes them to
/// cross the front.
const PASS_TURN: u64 = 840;
const PASS_STEPS: u64 = 110;

/// A building's panes at `base`, lit from within while the lamps are (D112),
/// and now and then a shadow going past them, in the building's own time.
pub fn draw_panes(world: &World, base: Vec2, panes: &[Rect], id: u32, d: &mut DrawList) {
    if !lamps_lit(&world.tuning.clock, world.clock.tick) {
        return;
    }
    let age = (crate::water::time(world) + u64::from(id) * 317) % PASS_TURN;
    // They cross 40 pixels, the width of a home, and turn back the next time.
    let shadow = (age < PASS_STEPS).then(|| (age * 40 / PASS_STEPS) as f32);
    for pane in panes {
        let glass = Rect::new(base.x + pane.x, base.y + pane.y, pane.w, pane.h);
        d.rect(glass, Color::hex(0xe8b83f)).tag(PANE_TAG, id);
        d.rect(Rect::new(glass.x, glass.y, 1.0, 1.0), Color::hex(0xf2efe0)).tag(PANE_TAG, id);
        if let Some(x) = shadow {
            let (left, right) = (x.max(pane.x), (x + 3.0).min(pane.x + pane.w));
            if right > left {
                d.rect(Rect::new(base.x + left, glass.y, right - left, glass.h), Color::hex(0x85603f)).tag(PANE_TAG, id);
            }
        }
    }
}

/// How much a lamp shows at `tick`, 1 at night and less the lighter it is, so a
/// lantern at dawn is a glow and not a glare (D112).
pub fn lamp_strength(tuning: &ClockTuning, tick: u32) -> f32 {
    let day = |color: Color| f32::from(color.g) / 255.0;
    let dark = (1.0 - day(ambient(tuning, tick))) / (1.0 - day(tuning.night_ambient)).max(0.01);
    (dark * 1.5).clamp(0.0, 1.0)
}

/// What winter's lamps keep of their light, over the snow.
const SNOW_LIGHT: Color = Color::hex(0xffc878);

/// The light layer over the world, after the smoke and before the hint bar: the
/// ambient, then the lamps while they are lit: the homestead's at home, or in
/// town the square's lamps and the windows of the homes with someone in (D54),
/// then the headlights of the vehicle the logger drives, or else the lantern
/// round them (D80). The layer holds every pixel at `light_max` over the
/// ambient at most, by the engine's own most (D93), and every light goes down
/// whole. Nothing by day, awake and not on the road.
pub fn draw_lights(world: &World, d: &mut DrawList) {
    let tuning = &world.tuning.clock;
    let bright = brightness(world);
    let ambient = scale(tint(ambient(tuning, world.clock.tick), crate::seasons::day_ambient(world)), bright);
    if ambient == Color::WHITE {
        return;
    }
    d.lights_max(ambient, scale(tuning.light_max, bright));
    if !lamps_lit(tuning, world.clock.tick) {
        return;
    }
    // Snow throws back all the light there is, so winter's lamps are warmer, or a
    // lantern on it would only be white (D112).
    let warmth = if crate::seasons::now(world) == crate::seasons::Season::Winter { SNOW_LIGHT } else { Color::WHITE };
    let strength = lamp_strength(tuning, world.clock.tick);
    let scale = |color: Color, by: f32| tint(scale(color, by * strength), warmth);
    let lamp = scale(tuning.window_color, bright);
    if town::here(world) {
        let map = &world.town.map;
        for (index, at) in town::lamps(map).into_iter().enumerate() {
            put(d, Spec::round(at, tuning.window_radius * 1.5, lamp, 3, STREET_LAMP_TAG, index as u32));
        }
        let homes = (0..town::HOMES).chain(crate::projects::homes(world));
        for home in homes.filter(|&home| town::home_lit(world, home)) {
            for (index, window) in town::HOME_WINDOWS.iter().enumerate() {
                let at = town::home_base(map, home) + *window;
                put(d, Spec::round(at, tuning.window_radius, lamp, 3, HOME_WINDOW_TAG, (2 * home + index) as u32));
            }
        }
        // A lamp left on in the church, through its colored glass, and one over
        // the nursery's seedlings (D112).
        let warm = [
            (Project::Church, &[(12.0, -18.0, 1.1), (59.0, -18.0, 1.1), (36.0, -39.0, 0.7), (36.0, -57.0, 0.6)][..]),
            (Project::Nursery, &[(16.0, -14.0, 1.1), (40.0, -14.0, 1.1)][..]),
        ];
        for (nth, (project, spots)) in warm.into_iter().enumerate() {
            let Some(base) = crate::projects::base(map, project).filter(|_| crate::projects::built(world, project)) else { continue };
            for (index, &(x, y, share)) in spots.iter().enumerate() {
                let at = base + vec2(x, y);
                put(d, Spec::round(at, tuning.window_radius * share, lamp, 3, GLASS_TAG, (4 * nth + index) as u32));
            }
        }
        // The stage's lanterns, once it stands (D88).
        for (index, at) in crate::projects::lamps(world).into_iter().enumerate() {
            put(d, Spec::round(at, tuning.window_radius, lamp, 3, crate::projects::LANTERN_TAG, index as u32));
        }
    } else {
        // The lamp posts set down on the homestead (D70), as the square's lamps.
        for (id, at) in crate::decor::lamps(world) {
            put(d, Spec::round(at, tuning.window_radius * 1.5, lamp, 3, crate::decor::LAMP_LIGHT_TAG, id));
        }
        // The glow at a burning kiln's firebox (D86).
        for (id, at) in crate::kiln::glows(world) {
            let color = scale(tuning.lantern_color, bright);
            put(d, Spec::round(at, tuning.window_radius, color, 3, crate::kiln::GLOW_TAG, id));
        }
        // The cabin's own windows, once it is whole and slept in (D112).
        if world.cabin.whole {
            for (index, x) in [9.5, 30.5].into_iter().enumerate() {
                let at = crate::cabin::base(&world.map) + vec2(x, -15.0);
                put(d, Spec::round(at, tuning.window_radius, lamp, 3, CABIN_WINDOW_TAG, index as u32));
            }
        }
        for (index, window) in WINDOWS.iter().enumerate() {
            let at = world.warehouse_base() + *window;
            put(d, Spec::round(at, tuning.window_radius, lamp, 3, WINDOW_TAG, index as u32));
        }
        if let Some(train) = &world.rail.train
            && train.bells == 0
        {
            let x = rail::track(&world.map).center().x;
            let way = match train.heading {
                Facing::Up => -std::f32::consts::FRAC_PI_2,
                _ => std::f32::consts::FRAC_PI_2,
            };
            let color = scale(tuning.lamp_color, bright);
            put(d, Spec::round(vec2(x, train.nose as f32), tuning.lamp_radius, color, 4, LAMP_TAG, 0).beam(way, 0.45));
        }
        for (index, cell) in world.map.spawns_of(rail::SIGNAL_SPAWN).enumerate() {
            let frame = rail::signal_frame(&world.rail, index);
            if frame == 0 {
                continue;
            }
            let rect = world.map.cell_rect(cell);
            let foot = vec2(rect.center().x, rect.bottom() - 1.0);
            let at = foot + SIGNAL_LAMPS[frame as usize - 1];
            let color = scale(tuning.signal_color, bright);
            put(d, Spec::round(at, tuning.signal_radius, color, 2, SIGNAL_LAMP_TAG, index as u32).plain());
        }
    }
    if let Some((at, way, id)) = headlights(world) {
        let color = scale(tuning.headlight_color, bright);
        put(d, Spec::round(at, tuning.headlight_radius, color, 4, HEADLIGHT_TAG, id).beam(way, tuning.headlight_spread));
    } else {
        let at = world.player.feet() - vec2(0.0, LANTERN_UP);
        let color = scale(tuning.lantern_color, bright);
        put(d, Spec::round(at, tuning.lantern_radius, color, 4, LANTERN_TAG, 0));
    }
}

pub fn check(world: &World) -> Result<(), String> {
    let clock = &world.clock;
    let tuning = &world.tuning.clock;
    if clock.day == 0 {
        return Err("the clock is on day 0; days count from 1".to_string());
    }
    if clock.tick >= tuning.length() {
        return Err(format!("the clock's tick {} is past the day's {}", clock.tick, tuning.length()));
    }
    if let Some(sleep) = clock.sleep
        && sleep >= 2 * tuning.fade_steps()
    {
        return Err(format!("sleep's fade is at {sleep}, past its {}", 2 * tuning.fade_steps()));
    }
    if clock.sleep.is_some() && world.menu.is_some() {
        return Err("the menu is open while the logger sleeps".to_string());
    }
    Ok(())
}
