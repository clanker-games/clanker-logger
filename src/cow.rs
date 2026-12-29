//! The cow and its sled (D12, D27). Bought at the shop, the cow stands in the
//! yard. `a` at it takes its lead, and then it follows the logger: it walks the
//! trail of pixels their feet were on, `gap` of them behind, and the sled is
//! `sled_gap` further back on the same trail. Neither collides with anything,
//! so they cannot snag, and the logger walks through them. `b`, with empty
//! hands and an empty sled, lets go, and the cow stands where it is.
//!
//! The sled takes what the logger cannot lift: leading the cow, holding `a` at a
//! piece over the hand's limit puts it on the sled, a whole trunk too
//! (`haul::lift`). Loaded, the logger walks at the loaded speeds. `b` puts the
//! log down in front of them, where the ghost shows, as a piece carried
//! (`haul::put_down`), and `a` in the drop zone puts it into stock
//! (`warehouse::deliver`).
//!
//! The seed planter (D73) is hitched in the sled's place once bought, swapped
//! for it in the yard (`planter`): the cow's `hitch` says which is on.
//!
//! On ground closed in all round it is unhitched and grazes (`pasture`, D121).

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::player::{BODY_H, BODY_W};
use crate::wood::{PX_PER_M, Piece};
use crate::{Event, Facing, Item, Species, World, felling, haul, map_rect, pasture, planter, shop, sound, warehouse};

/// The tags of the cow, its shadow, the sled, the log on it by the piece's id,
/// and the lead.
pub const COW_TAG: &str = "cow";
pub const COW_SHADOW_TAG: &str = "cow_shadow";
pub const SLED_TAG: &str = "sled";
pub const SLED_LOAD_TAG: &str = "sled_load";
pub const LEAD_TAG: &str = "lead";

/// The map's spawn the cow arrives on, when bought.
pub const SPAWN: &str = "cow";

/// Pixels of trail kept behind the sled: more than the longest log, which trails
/// from the sled toward where it was that far back.
pub const KEEP: usize = 64;

/// The logger's feet more than this many pixels from the trail's end, in a
/// step, is not a walk: the cow is stood at their feet and the trail begins
/// again.
pub const JUMP: usize = 16;

/// A point of the trail: where the logger's feet were, in whole pixels.
pub type Point = (i32, i32);

/// The colors of the lead and the traces.
const ROPE_COLOR: Color = Color::hex(0xa08257);
const TRACE_COLOR: Color = Color::hex(0x36262a);
/// The ink each side of a log on the sled.
const INK: Color = Color::hex(0x1a1c2c);

/// The colors of a log of `species` on the sled across its width: ink, the
/// bark's three shades, ink.
fn log_colors(species: Species) -> [Color; 6] {
    let middle = match species {
        Species::Pine => Color::hex(0x5c3f2f),
        Species::Maple => Color::hex(0x686b7a),
        Species::Oak => Color::hex(0x5a4a3a),
    };
    let [light, dark, ..] = species.colors();
    [INK, light, middle, middle, dark, INK]
}
/// The cut wood of a log's end, the same four rows.
const CUT_COLORS: [Color; 4] = [
    Color::hex(0xa08257),
    Color::hex(0xf2c49b),
    Color::hex(0xd99a73),
    Color::hex(0xa08257),
];
/// Pixels of a crown piece's end that are its tip, the sprite's length.
const TIP: f32 = 8.0;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CowTuning {
    /// Pixels of trail between the logger's feet and the cow's.
    pub gap: u32,
    /// Pixels of trail between the cow's feet and the middle of the sled.
    pub sled_gap: u32,
    /// Steps each frame of the cow's walk shows.
    pub walk_frame_steps: u32,
    /// Tree cells along a row from one sapling the planter plants to the next
    /// (D73).
    pub spacing: u32,
    /// Steps between two looks at whether the cow's ground is closed in (D121).
    pub look_steps: u32,
    /// The fewest and the most cells closed in that make a pasture.
    pub pasture_least: u32,
    pub pasture_most: u32,
    /// How many of the cells nearest it, by steps, it picks its next spot from.
    pub graze_near: u32,
    /// Steps to a pixel as it ambles there.
    pub graze_walk_steps: u32,
    /// Steps it stands at a spot, at least and at most.
    pub graze_rest: [u32; 2],
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Cow {
    /// The trail, oldest first: every point a place the logger's feet were, each
    /// a pixel from the last. It ends at the logger's feet while the cow is led
    /// and at the cow's while it stands.
    pub trail: Vec<Point>,
    /// The cow's place on the trail, an index into it.
    pub place: usize,
    /// The way it last walked.
    pub facing: Facing,
    /// Whether the logger holds its lead.
    pub led: bool,
    /// Steps it has walked, or 0 while it stands.
    pub walk: u32,
    /// The log on the sled, if any.
    pub load: Option<Piece>,
    /// What the cow pulls: the sled, or the seed planter (D73).
    #[serde(default)]
    pub hitch: Hitch,
    /// The row the planter plants, while Shift is held (D73).
    #[serde(default)]
    pub row: Option<planter::Row>,
    /// Whether the ground it is on was closed in when last looked at
    /// (`pasture::look`).
    #[serde(default)]
    pub shut_in: bool,
    /// Unhitched and grazing on closed-in ground (D121).
    #[serde(default)]
    pub graze: Option<pasture::Graze>,
}

/// What the cow pulls (D73).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Hitch {
    /// The sled, which takes a log.
    #[default]
    Sled,
    /// The seed planter, which plants a row of saplings.
    Planter,
}

impl Hitch {
    /// The other one.
    pub fn other(self) -> Hitch {
        match self {
            Hitch::Sled => Hitch::Planter,
            Hitch::Planter => Hitch::Sled,
        }
    }

    /// Its name in the hints.
    pub fn name(self) -> &'static str {
        match self {
            Hitch::Sled => "sled",
            Hitch::Planter => "planter",
        }
    }

    /// The sprite it is drawn with, flat on the ground.
    pub fn sprite(self) -> &'static str {
        match self {
            Hitch::Sled => "sled",
            Hitch::Planter => "seed_planter",
        }
    }
}

impl Cow {
    /// The cow standing with its feet at `at`, facing right, the sled behind it
    /// to the left.
    pub fn standing_at(at: Point, tuning: &CowTuning) -> Cow {
        let back = tuning.sled_gap as i32;
        Cow {
            trail: (0..=back).map(|k| (at.0 - back + k, at.1)).collect(),
            place: back as usize,
            facing: Facing::Right,
            led: false,
            walk: 0,
            load: None,
            hitch: Hitch::Sled,
            row: None,
            shut_in: false,
            graze: None,
        }
    }

    /// The point between the cow's feet.
    pub fn at(&self) -> Point {
        self.trail[self.place.min(self.trail.len() - 1)]
    }

    /// The sled's place on the trail, or the planter's.
    pub fn sled_place(&self, tuning: &CowTuning) -> usize {
        self.place.saturating_sub(tuning.sled_gap as usize)
    }

    /// The sled's point on the trail: where the logger's feet were. While the cow
    /// grazes, where its lead was let go (D121).
    pub fn sled(&self, tuning: &CowTuning) -> Point {
        match &self.graze {
            Some(graze) => graze.sled,
            None => self.trail[self.sled_place(tuning)],
        }
    }

    /// The box the cow is touched in, round its feet: where `a` takes its lead
    /// and where no tree falls.
    pub fn touch(&self) -> Rect {
        touch_at(self.at())
    }

    /// The sled's box on the ground: the box the logger's body had there.
    pub fn sled_rect(&self, tuning: &CowTuning) -> Rect {
        body_at(self.sled(tuning))
    }

    /// The pixels of trail between the cow and its end.
    pub fn rope(&self) -> usize {
        self.trail.len() - 1 - self.place
    }

    /// Forgets the first `count` points of the trail, behind the sled.
    fn drop_behind(&mut self, count: usize) {
        self.trail.drain(..count);
        self.place -= count;
        if let Some(row) = self.row.as_mut() {
            row.from = row.from.saturating_sub(count);
        }
    }

    /// The frame of its sprite, eight a facing (D112): walking, a stride of its
    /// near legs, its legs together, a stride of its far ones, and together;
    /// standing on step `time`, now and then a flick of an ear, a swish of its
    /// tail or its head down at the grass, which from in front is chewing.
    pub fn frame(&self, tuning: &CowTuning, time: u64) -> u32 {
        let first = if self.facing == Facing::Up { 8 } else { 0 };
        if self.walk > 0 {
            return first + 1 + (self.walk / tuning.walk_frame_steps.max(1)) % 4;
        }
        let chews = self.facing == Facing::Down;
        first
            + match time % 900 {
                90..96 | 104..110 | 610..616 => 5,
                180..192 | 204..216 | 700..712 => 6,
                // Loose, it is this only where it does not graze (D121).
                300..540 if self.graze.is_none() && (!chews || (time / 14).is_multiple_of(2)) => 7,
                _ => 0,
            }
    }
}

/// The box the logger's body has with their feet at `at`.
pub fn body_at(at: Point) -> Rect {
    Rect::new(
        (at.0 - BODY_W / 2) as f32,
        (at.1 - BODY_H) as f32,
        BODY_W as f32,
        BODY_H as f32,
    )
}

/// The box the cow is touched in with its feet at `at`.
pub fn touch_at((x, y): Point) -> Rect {
    Rect::new(x as f32 - 7.0, y as f32 - 7.0, 14.0, 8.0)
}

/// The logger's feet as a point of the trail.
pub fn feet(world: &World) -> Point {
    let feet = world.player.feet();
    (feet.x as i32, feet.y as i32)
}

/// Whether the logger could stand with their feet at `at`: on the map, on no
/// solid cell. Every point of the trail is such a place.
pub fn free(map: &Map, at: Point) -> bool {
    let body = body_at(at);
    map_rect(map).contains_rect(body) && !map.blocks(body)
}

/// The next pixel from `at` to `to`, by `order`: 0 is both axes at once and then
/// the longer one alone, 1 along x first and 2 along y first.
pub fn toward(at: Point, to: Point, order: u8) -> Point {
    let (dx, dy) = ((to.0 - at.0).signum(), (to.1 - at.1).signum());
    match order {
        1 if dx != 0 => (at.0 + dx, at.1),
        2 if dy != 0 => (at.0, at.1 + dy),
        _ => (at.0 + dx, at.1 + dy),
    }
}

/// The way the cow faces having walked from `from` to `to`, `facing` before.
pub fn facing_along(from: Point, to: Point, facing: Facing) -> Facing {
    match ((to.0 - from.0).signum(), (to.1 - from.1).signum()) {
        (1, _) => Facing::Right,
        (-1, _) => Facing::Left,
        (_, 1) => Facing::Down,
        (_, -1) => Facing::Up,
        _ => facing,
    }
}

/// The pixels from `from` to `to` by `order` (`toward`), `to` the last and
/// `from` left out.
fn pixels(from: Point, to: Point, order: u8) -> Vec<Point> {
    let mut at = from;
    let mut out = Vec::new();
    while at != to {
        at = toward(at, to, order);
        out.push(at);
    }
    out
}

/// A way from `from` to `to` over free points only, no longer than `JUMP`, if
/// one of the three of `pixels` is.
pub fn way(map: &Map, from: Point, to: Point) -> Option<Vec<Point>> {
    (0..3)
        .map(|order| pixels(from, to, order))
        .find(|path| path.len() <= JUMP && path.iter().all(|&at| free(map, at)))
}

/// Stands the cow in the yard, on the map's `cow` spawn, once it is owned.
pub fn arrive(world: &mut World) {
    arrive_at(world, SPAWN);
}

/// Stands the cow on the homestead's spawn `spawn`, once it is owned and not
/// standing already: the yard's, or the west road's end, bought in town (D46).
pub fn arrive_at(world: &mut World, spawn: &str) {
    if world.cow.is_some() || !shop::owned(world, Item::Cow) {
        return;
    }
    let cell = (world.map.spawns_of(spawn).next()).unwrap_or_else(|| panic!("homestead.map has a `{spawn}`"));
    let rect = world.map.cell_rect(cell);
    let at = (rect.center().x as i32, rect.bottom() as i32);
    world.cow = Some(Cow::standing_at(at, &world.tuning.cow));
}

/// The cow led with a log on its sled: the logger walks at the loaded speeds.
pub fn hauling(world: &World) -> bool {
    led_load(world).is_some()
}

/// The log on the sled of a cow being led.
pub fn led_load(world: &World) -> Option<&Piece> {
    world.cow.as_ref().filter(|cow| cow.led).and_then(|cow| cow.load.as_ref())
}

/// Whether the sled of a cow being led is hitched and empty, and so takes a
/// log.
pub fn can_load(world: &World) -> bool {
    world.cow.as_ref().is_some_and(|cow| cow.led && cow.load.is_none() && cow.hitch == Hitch::Sled)
}

/// Whether `b` would let go of the lead: the cow led, the sled and the logger's
/// hands empty.
pub fn can_let_go(world: &World) -> bool {
    world.cow.as_ref().is_some_and(|cow| cow.led && cow.load.is_none()) && world.carry.is_none()
}

/// What `a` does with the cow.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Offer {
    /// Take the lead of the cow at hand.
    Take,
    /// Put the sled's log into stock, from the drop zone.
    Deliver,
    /// Swap what the cow pulls for this one, standing in the yard (D73).
    Swap(Hitch),
}

/// Whether the logger faces a cow they could take the lead of: one not led,
/// its box in reach in front of them, with a way from it to their feet. Such a
/// cow has `a` before the pieces at hand, so one that stands on pieces is never
/// stuck there; turned away from it, `a` is the pieces' again.
pub fn faced(world: &World) -> bool {
    world.cow.as_ref().is_some_and(|cow| {
        !cow.led
            && cow.touch().overlaps(felling::reach(&world.player))
            && way(&world.map, cow.at(), feet(world)).is_some()
    })
}

/// Whether the cow they face (`faced`) is ahead of the logger and not beside
/// them: only then does she have `a` before a fence or a gate in reach (D120).
/// The box she is touched in is wide, and beside them at a gate it is in reach
/// though they look past her.
pub fn ahead(world: &World) -> bool {
    faced(world)
        && world.cow.as_ref().is_some_and(|cow| {
            let ((x, y), (to_x, to_y)) = (feet(world), cow.at());
            let (along, across) = match world.player.facing {
                Facing::Up => (y - to_y, to_x - x),
                Facing::Down => (to_y - y, to_x - x),
                Facing::Left => (x - to_x, to_y - y),
                Facing::Right => (to_x - x, to_y - y),
            };
            along > 0 && along >= across.abs()
        })
}

/// What a fresh press of `a` would do with the cow, if anything: with empty
/// hands, no tree in reach and no piece at hand, which have the press first,
/// but for a cow faced (`faced`), and no decoration that has it before her
/// (`decor::first`).
pub fn offer(world: &World) -> Option<Offer> {
    let cow = world.cow.as_ref()?;
    let idle = world.menu.is_none()
        && world.carry.is_none()
        && world.cut.is_none()
        && world.press.is_none()
        && world.player.chop.is_none()
        && felling::target(&world.player, &world.map, &world.trees).is_none()
        && haul::piece_at_hand(world).is_none()
        && crate::decor::first(world).is_none()
        && !crate::truck::riding(world)
        && !crate::truck::can_board(world)
        && !crate::tractor::can_board(world);
    if !idle {
        return None;
    }
    if cow.led {
        let zone = warehouse::in_zone(world)
            || crate::station::in_zone(world)
            || crate::mill::in_zone(world)
            || crate::cabin::in_zone(world)
            || crate::kiln::in_zone(world);
        if cow.load.is_some() && zone {
            return Some(Offer::Deliver);
        }
        return planter::at_spare(world).then_some(Offer::Swap(cow.hitch.other()));
    }
    let touch = cow.touch();
    let at_hand = touch.overlaps(world.player.body.rect()) || touch.overlaps(felling::reach(&world.player));
    (at_hand && way(&world.map, cow.at(), feet(world)).is_some()).then_some(Offer::Take)
}

/// The cow's part of a step with empty hands, after felling and lifting have
/// had the buttons: a fresh `a` takes the lead of the cow at hand, or in the
/// drop zone delivers the sled's log; a fresh `b`, leading, puts the log down,
/// or lets go with the sled empty. Returns whether it used `a`.
pub fn press(world: &mut World, input: &Input, events: &mut Vec<Event>) -> bool {
    let pressed = input.newly_pressed(&world.prev_input);
    if pressed.a {
        match offer(world) {
            Some(Offer::Deliver) if crate::station::in_zone(world) => {
                crate::station::load_piece(world, events);
                return true;
            }
            Some(Offer::Deliver) if crate::mill::in_zone(world) => {
                crate::mill::load_piece(world, events);
                return true;
            }
            Some(Offer::Deliver) if crate::cabin::in_zone(world) => {
                crate::cabin::load_piece(world, events);
                return true;
            }
            Some(Offer::Deliver) if crate::kiln::in_zone(world) => {
                crate::kiln::load_piece(world, events);
                return true;
            }
            Some(Offer::Deliver) => {
                warehouse::deliver(world, events);
                return true;
            }
            Some(Offer::Take) => {
                take(world, events);
                return true;
            }
            Some(Offer::Swap(_)) => {
                planter::swap(world, events);
                return true;
            }
            None => {}
        }
    }
    if pressed.b && hauling(world) {
        haul::put_down(world, events);
    } else if pressed.b && can_let_go(world) {
        let_go(world, events);
    }
    false
}

/// Takes the lead: the trail runs on from the cow to the logger's feet. A cow
/// grazing is hitched again (D121).
pub fn take(world: &mut World, events: &mut Vec<Event>) {
    let to = feet(world);
    let moo = sound::moo(&world.clock);
    let Some(cow) = world.cow.as_mut() else { return };
    let Some(path) = way(&world.map, cow.at(), to) else { return };
    let hitched = pasture::hitch_up(world);
    let Some(cow) = world.cow.as_mut() else { return };
    cow.trail.truncate(cow.place + 1);
    cow.trail.extend(path);
    cow.led = true;
    events.push(Event::LeadTaken { moo });
    if hitched {
        events.push(Event::Hitched { hitch: cow.hitch });
    }
    pasture::look(world);
}

/// Lets go of the lead: the cow stands where it is, and the trail ends there and
/// begins at the sled, since nothing trails from an empty one. On ground closed
/// in it is unhitched and grazes (D121).
pub fn let_go(world: &mut World, events: &mut Vec<Event>) {
    let Some(cow) = world.cow.as_mut() else { return };
    cow.trail.truncate(cow.place + 1);
    cow.drop_behind(cow.sled_place(&world.tuning.cow));
    cow.led = false;
    cow.walk = 0;
    cow.row = None;
    events.push(Event::LeadDropped);
    pasture::look(world);
    if world.cow.as_ref().is_some_and(|cow| cow.shut_in) {
        pasture::begin(world, events);
    }
}

/// One step of the cow, after the logger's: led, the trail grows to their feet
/// and the cow walks along it until it is `gap` behind them, the sled after it.
/// Not led, it stands, or grazes (`pasture`).
pub fn step(world: &mut World, events: &mut Vec<Event>) {
    arrive(world);
    let to = feet(world);
    let walking = world.player.walk > 0;
    let tuning = world.tuning.cow.clone();
    let Some(cow) = world.cow.as_mut() else { return };
    if !cow.led {
        pasture::step(world, events);
        return;
    }
    let last = *cow.trail.last().expect("a trail has a point");
    if to != last {
        match way(&world.map, last, to) {
            Some(path) => cow.trail.extend(path),
            // Not a walk: the cow is where the logger is, and the trail begins.
            None => {
                cow.trail = vec![to];
                cow.place = 0;
                cow.row = None;
            }
        }
    }
    let mut moved = false;
    while cow.rope() > tuning.gap as usize {
        let from = cow.at();
        cow.place += 1;
        cow.facing = facing_along(from, cow.at(), cow.facing);
        moved = true;
    }
    cow.walk = if moved || (walking && cow.rope() >= tuning.gap as usize) {
        cow.walk.saturating_add(1)
    } else {
        0
    };
    // The planter keeps no trail behind it, which would stand on the cells it
    // plants (D73); the sled keeps enough for its longest log.
    let keep = tuning.sled_gap as usize + if cow.hitch == Hitch::Planter { 0 } else { KEEP };
    if cow.place > keep {
        cow.drop_behind(cow.place - keep);
    }
    // What the hint bar says of letting go (D121).
    if pasture::looks(world) {
        pasture::look(world);
    }
}

/// What of the cow's holds a gate open (D120).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Holds {
    /// The cow, or the way it has yet to walk.
    Cow,
    /// What it pulls alone.
    Hitch(Hitch),
}

/// What of the cow's truly stands in `cells`, a gateway to be shut: its feet,
/// and not the wide box it is touched in; its sled or planter; or the trail
/// from there to the logger, which it is still to walk. Its older trail does
/// not count: `forget` drops that.
pub fn holds(world: &World, cells: &[Cell]) -> Option<Holds> {
    let cow = world.cow.as_ref()?;
    let tuning = &world.tuning.cow;
    let on = |rect: Rect| cells.iter().any(|&cell| world.map.cell_rect(cell).overlaps(rect));
    let crossed = |trail: &[Point]| trail.iter().any(|&at| on(body_at(at)));
    if crossed(&cow.trail[cow.place..]) {
        Some(Holds::Cow)
    } else if on(cow.sled_rect(tuning)) {
        Some(Holds::Hitch(cow.hitch))
    } else {
        crossed(&cow.trail[cow.sled_place(tuning)..cow.place]).then_some(Holds::Cow)
    }
}

/// Forgets the cow's trail behind the sled as far as it ran over `cells`, now
/// solid (D120): nothing walks it again.
pub fn forget(world: &mut World, cells: &[Cell]) {
    let sled = world.cow.as_ref().map_or(0, |cow| cow.sled_place(&world.tuning.cow));
    let map = &world.map;
    let Some(cow) = world.cow.as_mut() else { return };
    let on = |at: &Point| cells.iter().any(|&cell| map.cell_rect(cell).overlaps(body_at(*at)));
    if let Some(last) = cow.trail[..sled].iter().rposition(on) {
        cow.drop_behind(last + 1);
    }
}

/// The first of `cells` the cow or its sled is on: no tree falls there.
pub fn in_the_way(world: &World, cells: &[Cell]) -> Option<Cell> {
    let cow = world.cow.as_ref()?;
    let boxes = [cow.touch(), cow.sled_rect(&world.tuning.cow)];
    (cells.iter().copied()).find(|&cell| boxes.iter().any(|rect| world.map.cell_rect(cell).overlaps(*rect)))
}

/// Whether the cow, its sled or the trail it walks is on `cell`: no sapling
/// goes there, which would stand where the cow must pass (D31).
pub fn on_cell(world: &World, cell: Cell) -> bool {
    let Some(cow) = world.cow.as_ref() else { return false };
    let rect = world.map.cell_rect(cell);
    in_the_way(world, &[cell]).is_some() || cow.trail.iter().any(|&at| body_at(at).overlaps(rect))
}

/// The middle of the sled on the ground.
fn sled_middle(cow: &Cow, tuning: &CowTuning) -> Vec2 {
    cow.sled_rect(tuning).center()
}

/// Whether the trail runs along x at the sled, which the sled lies along.
pub fn sled_across(cow: &Cow, tuning: &CowTuning) -> bool {
    if let Some(graze) = &cow.graze {
        return graze.across;
    }
    let place = cow.sled_place(tuning);
    let ahead = cow.trail[(place + 4).min(cow.place)];
    let here = cow.trail[place];
    if ahead == here {
        return cow.facing.is_across();
    }
    (ahead.0 - here.0).abs() >= (ahead.1 - here.1).abs()
}

/// The way a log on the sled lies from its butt, on the sled, to its tip:
/// toward where the sled was the log's length ago, so it swings round a turn
/// behind the sled. A unit vector.
pub fn load_way(cow: &Cow, piece: &Piece, tuning: &CowTuning) -> Vec2 {
    let place = cow.sled_place(tuning);
    let long = (piece.half_meters * PX_PER_M / 2) as usize;
    let (here, back) = (cow.trail[place], cow.trail[place.saturating_sub(long)]);
    let way = vec2((back.0 - here.0) as f32, (back.1 - here.1) as f32);
    if way == Vec2::ZERO {
        let (dx, dy) = cow.facing.delta();
        return vec2(-dx as f32, -dy as f32);
    }
    way.normalized()
}

/// The cow's shadow, with the others.
pub fn draw_shadow(world: &World, d: &mut DrawList) {
    let Some(cow) = &world.cow else { return };
    let (x, y) = cow.at();
    d.sprite("cow_shadow", vec2(x as f32, y as f32))
        .frame(u32::from(!cow.facing.is_across()))
        .blend(Blend::Darker)
        .tag(COW_SHADOW_TAG, 0);
}

/// What lies on the ground: the lead from the logger's hand to the cow's head,
/// the traces from the cow back to the sled, the sled, and the log on it. Every
/// figure stands over them.
pub fn draw_ground(world: &World, d: &mut DrawList) {
    let Some(cow) = &world.cow else { return };
    let tuning = &world.tuning.cow;
    let (x, y) = cow.at();
    let at = vec2(x as f32, y as f32);
    planter::draw_spare(world, d);
    let sled = sled_middle(cow, tuning);
    // Unhitched, no traces run to it (D121).
    if cow.graze.is_none() {
        d.line(sled, at - vec2(0.0, 2.0), TRACE_COLOR).tag(SLED_TAG, 0);
    }
    d.sprite(cow.hitch.sprite(), sled)
        .frame(u32::from(!sled_across(cow, tuning)))
        .tag(SLED_TAG, 0);
    if let Some(piece) = &cow.load {
        draw_log(sled, load_way(cow, piece, tuning), piece, (SLED_LOAD_TAG, piece.id), d);
    }
    if cow.led {
        let (dx, dy) = cow.facing.delta();
        let head = at + vec2(dx as f32 * 7.0, dy as f32 * 3.0 - 6.0);
        d.line(head, world.player.feet() - vec2(0.0, 6.0), ROPE_COLOR).tag(LEAD_TAG, 0);
    }
}

/// A log towed flat, its butt at `butt`, lying `way`, tagged `tag`: the
/// sled's (its butt on the sled's middle) or the trailer's (D58). Its width in
/// lines a pixel apart, a cut end's light wood on each end, or the crown's
/// tip, turned, on the last.
pub fn draw_log(butt: Vec2, way: Vec2, piece: &Piece, tag: (&'static str, u32), d: &mut DrawList) {
    draw_wide_log(butt, way, piece, 1, tag, d);
}

/// A giant's rows of bark across its width, as `oak_log_across` has them, and of
/// the rings of its cut end.
const GIANT_BARK: [u32; 14] = [
    0x1a1c2c, 0x85603f, 0x85603f, 0x5c3f2f, 0x36262a, 0x85603f, 0x5c3f2f, 0x5c3f2f, 0x36262a, 0x5c3f2f, 0x85603f, 0x36262a, 0x36262a, 0x1a1c2c,
];
const GIANT_CUT: [u32; 12] =
    [0xa08257, 0xf2c49b, 0xf2c49b, 0xd99a73, 0xf2c49b, 0xa3644f, 0xf2c49b, 0xa3644f, 0xf2c49b, 0xd99a73, 0xf2c49b, 0xa08257];

/// A giant lying at a slant: its rows of bark as lines along it, broken here and
/// there by the row beside them, in the colors it has lying square (D112).
fn draw_giant_askew(butt: Vec2, way: Vec2, piece: &Piece, (kind, id): (&'static str, u32), d: &mut DrawList) {
    let long = (piece.half_meters * PX_PER_M / 2) as f32;
    let bark = if piece.crown { (long - TIP + 2.0).max(1.0) } else { long };
    let across = way.x.abs() >= way.y.abs();
    let side = |row: usize| {
        let off = row as f32 - 7.0;
        if across { vec2(0.0, off) } else { vec2(off, 0.0) }
    };
    for (row, color) in GIANT_BARK.into_iter().enumerate() {
        d.line(butt + side(row), butt + way * (bark - 1.0) + side(row), Color::hex(color)).tag(kind, id);
    }
    for row in 1..13 {
        let mut from = 2.0 + (row * 5 % 7) as f32;
        for k in 0.. {
            let h = crate::trees::hash(piece.tree ^ (row as u32) << 8, k);
            let to = from + 1.0 + (h % 4) as f32;
            if to > bark - 2.0 {
                break;
            }
            let color = Color::hex(GIANT_BARK[if h & 0x100 == 0 { row - 1 } else { row + 1 }.clamp(1, 12)]);
            d.line(butt + way * from + side(row), butt + way * to + side(row), color).tag(kind, id);
            from = to + 4.0 + ((h >> 10) % 8) as f32;
        }
    }
    let ends = [Some(0.0), (!piece.crown).then_some(bark - 1.0)];
    for along in ends.into_iter().flatten() {
        for (row, color) in GIANT_CUT.into_iter().enumerate() {
            let at = butt + way * along + side(row + 1);
            d.rect(Rect::new(at.x.round(), at.y.round(), 1.0, 1.0), Color::hex(color)).tag(kind, id);
        }
    }
    if piece.crown {
        d.sprite(piece.species.log_sprites(true)[2], butt + way * (long - TIP).max(0.0)).rotate(way.angle()).tag(kind, id);
    }
}

/// A log as `draw_log` draws it, `girth` times as wide: each of its lines
/// drawn `girth` times side by side. A giant's log on the jinker is twice as
/// wide (D87).
pub fn draw_wide_log(butt: Vec2, way: Vec2, piece: &Piece, girth: u32, (kind, id): (&'static str, u32), d: &mut DrawList) {
    let girth = girth.max(1) as usize;
    // A giant lying square is the one that lay on the ground, bark and all (D112).
    if girth > 1 && way.x.abs().min(way.y.abs()) < 0.02 {
        let toward = match (way.x.abs() > way.y.abs(), way.x > 0.0, way.y > 0.0) {
            (true, true, _) => Facing::Right,
            (true, false, _) => Facing::Left,
            (false, _, true) => Facing::Down,
            (false, _, false) => Facing::Up,
        };
        let at = vec2(butt.x.round(), butt.y.round());
        crate::wood::draw_log(&crate::wood::Look::of(piece), at, toward, (kind, id), d);
        return;
    }
    if girth > 1 {
        draw_giant_askew(butt, way, piece, (kind, id), d);
        return;
    }
    let long = (piece.half_meters * PX_PER_M / 2) as f32;
    let bark = if piece.crown { (long - TIP + 2.0).max(1.0) } else { long };
    let end = butt + way * (bark - 1.0);
    // Lines side by side fill the width with no gap when they are a pixel apart
    // across the log's shorter axis.
    let across = way.x.abs() >= way.y.abs();
    let middle = (6 * girth / 2) as f32;
    let side = |row: usize| {
        let off = row as f32 - middle;
        if across { vec2(0.0, off) } else { vec2(off, 0.0) }
    };
    for (row, color) in log_colors(piece.species).iter().enumerate() {
        for k in 0..girth {
            let line = row * girth + k;
            d.line(butt + side(line), end + side(line), *color).tag(kind, id);
        }
    }
    for (row, color) in CUT_COLORS.iter().enumerate() {
        for k in 0..girth {
            let line = (row + 1) * girth + k;
            let at = butt + side(line);
            d.rect(Rect::new(at.x.round(), at.y.round(), 1.0, 1.0), *color)
                .tag(kind, id);
            if !piece.crown {
                let at = end + side(line);
                d.rect(Rect::new(at.x.round(), at.y.round(), 1.0, 1.0), *color)
                    .tag(kind, id);
            }
        }
    }
    if piece.crown {
        d.sprite(piece.species.log_sprites(true)[2], butt + way * (long - TIP).max(0.0))
            .rotate(way.angle())
            .tag(kind, id);
    }
}

/// A log lying east from `butt`, as `draw_log` draws it, but only on the
/// columns `shows` keeps: a log afloat passing under a deck (D77). Each run of
/// kept columns takes its share of the bark's lines and of the cut ends, and
/// the crown's tip shows whole only with every column of it kept, and
/// otherwise as the bark's middle two lines on its kept columns.
pub fn draw_log_east(butt: Vec2, piece: &Piece, shows: &dyn Fn(i32) -> bool, (kind, id): (&'static str, u32), d: &mut DrawList) {
    let (x0, y) = (butt.x.round() as i32, butt.y.round());
    let long = piece.half_meters * PX_PER_M / 2;
    if (x0..x0 + long as i32).all(shows) {
        draw_log(butt, vec2(1.0, 0.0), piece, (kind, id), d);
        return;
    }
    let bark = if piece.crown { (long as i32 - TIP as i32 + 2).max(1) } else { long as i32 };
    let tip_from = if piece.crown { x0 + (long as i32 - TIP as i32).max(0) } else { x0 + long as i32 };
    let tip_whole = piece.crown && (tip_from..x0 + long as i32).all(shows);
    // The runs of kept columns between `from` and `to`, inclusive, and the
    // lines of `rows` along each.
    let runs = |from: i32, to: i32, rows: &[(usize, Color)], d: &mut DrawList| {
        let mut x = from;
        while x <= to {
            if !shows(x) {
                x += 1;
                continue;
            }
            let start = x;
            while x < to && shows(x + 1) {
                x += 1;
            }
            for &(row, color) in rows {
                let off = row as f32 - 3.0;
                d.line(vec2(start as f32, y + off), vec2(x as f32, y + off), color).tag(kind, id);
            }
            x += 1;
        }
    };
    let colors: Vec<(usize, Color)> = log_colors(piece.species).into_iter().enumerate().collect();
    runs(x0, x0 + bark - 1, &colors, d);
    let mut ends = vec![x0];
    if !piece.crown {
        ends.push(x0 + bark - 1);
    }
    for end in ends.into_iter().filter(|&end| shows(end)) {
        for (row, color) in CUT_COLORS.iter().enumerate() {
            d.rect(Rect::new(end as f32, y + row as f32 - 2.0, 1.0, 1.0), *color).tag(kind, id);
        }
    }
    if tip_whole {
        d.sprite(piece.species.log_sprites(true)[2], vec2(tip_from as f32, y)).tag(kind, id);
    } else if piece.crown {
        runs(x0 + bark, x0 + long as i32 - 3, &colors[2..4], d);
    }
}

/// The cow, standing among the figures by the y of its feet.
pub fn draw(world: &World, d: &mut DrawList) {
    let Some(cow) = &world.cow else { return };
    let (x, y) = cow.at();
    let name = if cow.facing.is_across() { "cow_side" } else { "cow_front" };
    let time = crate::water::time(world);
    d.sprite(name, vec2(x as f32, y as f32))
        .frame(pasture::frame(world, time).unwrap_or_else(|| cow.frame(&world.tuning.cow, time)))
        .flip_x(cow.facing == Facing::Left)
        .tag(COW_TAG, 0);
}

/// The trail and the sled's box, in the debug layer.
pub fn draw_debug(world: &World, d: &mut DrawList) {
    let Some(cow) = &world.cow else { return };
    d.debug().rect_outline(cow.touch(), Color::YELLOW);
    d.debug().rect_outline(cow.sled_rect(&world.tuning.cow), Color::LIME);
}

/// A cow there is has been bought; its place is on its trail, whose every point
/// is a place the logger could stand, so the cow and the sled are on no solid
/// cell; the trail ends at the logger's feet when led and at the cow's when not.
pub fn check(world: &World) -> Result<(), String> {
    let Some(cow) = &world.cow else { return Ok(()) };
    if !shop::owned(world, Item::Cow) {
        return Err("a cow that was never bought".to_string());
    }
    if cow.trail.is_empty() || cow.place >= cow.trail.len() {
        return Err(format!("the cow is at {} of a trail of {}", cow.place, cow.trail.len()));
    }
    if let Some(at) = cow.trail.iter().find(|&&at| !free(&world.map, at)) {
        return Err(format!("the cow's trail crosses ({}, {}), where nothing can stand", at.0, at.1));
    }
    if let Some(pair) = (cow.trail.windows(2))
        .find(|pair| (pair[1].0 - pair[0].0).abs() > 1 || (pair[1].1 - pair[0].1).abs() > 1)
    {
        return Err(format!("the cow's trail jumps from {:?} to {:?}", pair[0], pair[1]));
    }
    let last = *cow.trail.last().expect("the trail has a point");
    if cow.led && last != feet(world) {
        return Err(format!("the lead ends at {last:?}, not at the logger's feet"));
    }
    if !cow.led && cow.rope() != 0 {
        return Err(format!("a cow standing with {} pixels of lead out", cow.rope()));
    }
    if cow.hitch == Hitch::Planter && !shop::owned(world, Item::Planter) {
        return Err("the cow pulls a planter that was never bought".to_string());
    }
    if cow.hitch == Hitch::Planter && cow.load.is_some() {
        return Err("a log on the sled while the planter is hitched".to_string());
    }
    if cow.row.is_some() && (!cow.led || cow.hitch != Hitch::Planter) {
        return Err("a row planted with no planter led".to_string());
    }
    pasture::check(world)
}
