//! The tractor (D3, D56), heavy equipment kept at the barn. The garage sells it
//! once the barn stands; bought, it waits at the west road's end past the
//! truck's spot, and a load stands it on the barn's apron. It is driven as the
//! truck is (D41): with empty hands, `a` at it gets in and `b` gets out; its
//! box is long the way it faces and turns only where it fits, so it never gets
//! stuck; it is held off the closed track and out of the ford, and the train
//! waits for it. It goes at the walk's pace.
//!
//! It has two ends, a front and a rear (D64), and carries an `Attachment` on
//! each, or none: any of them on either end but the trailer, which is towed
//! behind, and no attachment on both. `a` works the front's and Shift the
//! rear's (`End::button`), each as that attachment takes its key, the way its
//! end faces. Near the barn's apron (`barn::apron_box`) a fresh `a` puts on
//! the front the next one owned, in the order of `Attachment::ALL` and then
//! none, and a fresh Shift the rear; refused while the trailer is loaded or
//! the grapple holds a log. The felling head: facing a standing tree from its
//! end, the ghost shows where it will fall, the way that end faces; holding
//! its key grips it and fells it in `grip_steps`, the tree shaking all the
//! while, and letting go lets go. A blocked fall is refused as on foot. The
//! trailer (D58, `trailer`), with its own winch; the grapple (`grapple`),
//! which carries a log in its jaws; the processor (`processor`), which cuts at
//! the mark in `saw_steps`; and the stump grinder, which grinds a stump at its
//! end away in `grind_steps` while its key is held.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::player::BEAT_START;
use crate::trees::TRUNK_KIND;
use crate::truck::{self, Size};
use crate::wood::Piece;
use crate::{Event, Facing, Item, World, barn, felling, grinding, shop, town, turns};

/// The tags of the tractor and its shadow, and of an attachment drawn on it
/// and its shadow, by its end (the front 0, the rear 1).
pub const TRACTOR_TAG: &str = "tractor";
pub const TRACTOR_SHADOW_TAG: &str = "tractor_shadow";
pub const ATTACHMENT_TAG: &str = "attachment";
pub const ATTACHMENT_SHADOW_TAG: &str = "attachment_shadow";

/// The footprint, in whole pixels, facing along x and along y: shorter than
/// the truck's and broader, for its wheels.
pub const ACROSS: (i32, i32) = (20, 10);
pub const ALONG: (i32, i32) = (12, 16);
pub const SIZE: Size = Size { across: ACROSS, along: ALONG };

/// How far down and right its shadow, its own sprite drawn darker, falls.
pub const SHADOW: Vec2 = vec2(3.0, 2.0);

/// How far beyond the footprint's end a trunk is in the head's reach, in
/// pixels.
pub const REACH: i32 = 3;

/// How far beyond the footprint's end a stump is in the grinder's reach, in
/// pixels.
pub const GRIND_REACH: i32 = 4;

/// How many cells east of the truck's spot at the west road's end it waits,
/// bought in town.
pub const ROAD_EAST: u32 = 6;

/// How far an attachment's sprite is moved out to stand on the rear, in
/// pixels: from the side, behind the big rear wheel; from the front, over the
/// cab's roof; from behind, below the body. Its sprites are drawn for the
/// front.
pub const REAR_SIDE: f32 = 4.0;
pub const REAR_FAR: f32 = 5.0;
pub const REAR_NEAR: f32 = 7.0;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TractorTuning {
    /// Pixels a second along x or y, and along each on a diagonal: 60 is 1 a
    /// step, the walk's pace and the even beat (D21).
    pub speed: f32,
    /// Steps a key is held at a tree for the felling head to fell it.
    pub grip_steps: u32,
    /// Steps a key is held at the mark for the processor to cut there (D60).
    pub saw_steps: u32,
    /// Steps a key is held at a stump for the grinder to grind it away (D64).
    pub grind_steps: u32,
}

/// What the tractor carries on an end (D56, D60, D64).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Attachment {
    /// The felling head (M13a), which comes with the tractor.
    #[default]
    Head,
    /// The log trailer, with its winch (D58): the rear only.
    Trailer,
    /// The grapple, which carries a log in its jaws (D60).
    Grapple,
    /// The processor, which cuts to length at the mark (D60).
    Processor,
    /// The stump grinder (D64).
    Grinder,
    /// The jinker, which hauls a giant oak's log (D87): the rear only.
    Jinker,
}

impl Attachment {
    /// Every attachment, in the order the apron swaps them.
    pub const ALL: [Attachment; 6] = [
        Attachment::Head,
        Attachment::Trailer,
        Attachment::Grapple,
        Attachment::Processor,
        Attachment::Grinder,
        Attachment::Jinker,
    ];

    /// Its name in the hint bar.
    pub fn name(self) -> &'static str {
        match self {
            Attachment::Head => "head",
            Attachment::Trailer => "trailer",
            Attachment::Grapple => "grapple",
            Attachment::Processor => "processor",
            Attachment::Grinder => "grinder",
            Attachment::Jinker => "jinker",
        }
    }

    /// What buys it: none for the head, which comes with the tractor.
    pub fn item(self) -> Option<Item> {
        match self {
            Attachment::Head => None,
            Attachment::Trailer => Some(Item::Trailer),
            Attachment::Grapple => Some(Item::Grapple),
            Attachment::Processor => Some(Item::Processor),
            Attachment::Grinder => Some(Item::TractorGrinder),
            Attachment::Jinker => Some(Item::Jinker),
        }
    }

    /// Whether it is towed behind on its own wheels: the trailer and the
    /// jinker, the rear only.
    pub fn towed(self) -> bool {
        matches!(self, Attachment::Trailer | Attachment::Jinker)
    }

    /// Whether it goes on `end`: the trailer and the jinker only behind, the
    /// rest on either.
    pub fn fits(self, end: End) -> bool {
        !self.towed() || end == End::Rear
    }

    /// The end it goes on put on alone: the trailer's and the jinker's rear,
    /// the rest's front.
    pub fn home(self) -> End {
        if self.towed() { End::Rear } else { End::Front }
    }

    /// Its sprites, drawn on the front: from the side facing right, from the
    /// front below the body, and from behind above it. The trailer has none:
    /// it draws itself.
    fn views(self) -> Option<[&'static str; 3]> {
        match self {
            Attachment::Head => Some(["head_side", "head_near", "head_far"]),
            Attachment::Trailer | Attachment::Jinker => None,
            Attachment::Grapple => Some(["grapple_side", "grapple_near", "grapple_far"]),
            Attachment::Processor => Some(["processor_side", "processor_near", "processor_far"]),
            Attachment::Grinder => Some(["grinder_side", "grinder_near", "grinder_far"]),
        }
    }
}

/// An end of the tractor (D64), each with its attachment and its key.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum End {
    Front,
    Rear,
}

impl End {
    /// Both, the front first: the order their keys are read in.
    pub const BOTH: [End; 2] = [End::Front, End::Rear];

    /// Its key in the hint bar.
    pub fn key(self) -> &'static str {
        match self {
            End::Front => engine::buttons::A,
            End::Rear => engine::buttons::SHIFT,
        }
    }

    /// Its key held, as `hold {a}`, the mark the window names `hold Z`.
    pub fn hold(self) -> &'static str {
        match self {
            End::Front => "hold {a}",
            End::Rear => "hold {shift}",
        }
    }

    /// The way it faces, the tractor facing `facing`.
    pub fn toward(self, facing: Facing) -> Facing {
        match self {
            End::Front => facing,
            End::Rear => facing.back(),
        }
    }

    /// Its key this step: `a` the front's, Shift the rear's.
    pub fn button(self, input: &Input, prev: &Input) -> Button {
        let fresh = input.newly_pressed(prev);
        match self {
            End::Front => Button { held: input.a, fresh: fresh.a },
            End::Rear => Button { held: input.shift, fresh: fresh.shift },
        }
    }

    /// Its tag's id: the front 0, the rear 1.
    pub fn id(self) -> u32 {
        match self {
            End::Front => 0,
            End::Rear => 1,
        }
    }
}

/// An end's key this step: held, and freshly pressed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Button {
    pub held: bool,
    pub fresh: bool,
}

/// The felling head's grip on a tree.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Grip {
    /// The tree gripped.
    pub tree: u32,
    /// Steps held so far.
    pub step: u32,
}

/// The grinder's work on a stump (D64).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Grind {
    /// The stump ground.
    pub stump: u32,
    /// Steps held so far.
    pub step: u32,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Tractor {
    /// The middle of its footprint, which it turns on, in whole pixels.
    pub at: (i32, i32),
    /// The way it faces, and so drives.
    pub facing: Facing,
    /// Whether the logger is in it, driving.
    pub driven: bool,
    /// How far toward the next pixel it has gone, in sixtieths of a pixel.
    pub beat: u32,
    /// The head's grip on a tree, while its key is held at one.
    pub grip: Option<Grip>,
    /// What it carries on the front, if anything (D64).
    #[serde(default = "head")]
    pub front: Option<Attachment>,
    /// What it carries on the rear, if anything (D64).
    #[serde(default)]
    pub rear: Option<Attachment>,
    /// The log in the grapple's jaws.
    #[serde(default)]
    pub jaws: Option<Piece>,
    /// Steps a key has been held at the mark, the processor cutting.
    #[serde(default)]
    pub saw: u32,
    /// The grinder's work on a stump, while its key is held at one.
    #[serde(default)]
    pub grind: Option<Grind>,
}

fn head() -> Option<Attachment> {
    Some(Attachment::Head)
}

impl Tractor {
    /// The tractor standing with its middle at `at`, facing right, the head on
    /// its front.
    pub fn standing_at(at: (i32, i32)) -> Tractor {
        Tractor {
            at,
            facing: Facing::Right,
            driven: false,
            beat: BEAT_START,
            grip: None,
            front: Some(Attachment::Head),
            rear: None,
            jaws: None,
            saw: 0,
            grind: None,
        }
    }

    /// Its footprint on the ground.
    pub fn rect(&self) -> Rect {
        truck::footprint_of(SIZE, self.at, self.facing)
    }

    /// The middle of its footprint.
    pub fn middle(&self) -> Vec2 {
        vec2(self.at.0 as f32, self.at.1 as f32)
    }

    /// What it carries on `end`.
    pub fn on(&self, end: End) -> Option<Attachment> {
        match end {
            End::Front => self.front,
            End::Rear => self.rear,
        }
    }

    /// The end `attachment` is on, if it is.
    pub fn end_of(&self, attachment: Attachment) -> Option<End> {
        End::BOTH.into_iter().find(|&end| self.on(end) == Some(attachment))
    }

    /// Whether it carries `attachment` on either end.
    pub fn has(&self, attachment: Attachment) -> bool {
        self.end_of(attachment).is_some()
    }

    /// The way `end` faces.
    pub fn toward(&self, end: End) -> Facing {
        end.toward(self.facing)
    }

    fn set(&mut self, end: End, attachment: Option<Attachment>) {
        match end {
            End::Front => self.front = attachment,
            End::Rear => self.rear = attachment,
        }
    }
}

/// The tractor, if the logger is driving it.
pub fn driven(world: &World) -> Option<&Tractor> {
    world.tractor.as_ref().filter(|tractor| tractor.driven)
}

/// Whether the logger is in the tractor.
pub fn driving(world: &World) -> bool {
    driven(world).is_some()
}

/// Whether the tractor is driven with `attachment` on an end.
pub fn working(world: &World, attachment: Attachment) -> bool {
    driven(world).is_some_and(|tractor| tractor.has(attachment))
}

/// The end of the driven tractor `attachment` is on, if it is.
pub fn working_end(world: &World, attachment: Attachment) -> Option<End> {
    driven(world)?.end_of(attachment)
}

/// Whether `attachment` is owned: the head with the tractor, the rest once
/// bought.
pub fn owned(world: &World, attachment: Attachment) -> bool {
    attachment.item().is_none_or(|item| shop::owned(world, item))
}

/// What a swap on `end` would put on: the next owned after the one on, in the
/// order of `Attachment::ALL` and then none, that fits the end and is not on
/// the other. None when there is nothing else to put on.
pub fn next(world: &World, end: End) -> Option<Option<Attachment>> {
    let tractor = world.tractor.as_ref()?;
    let other = match end {
        End::Front => tractor.rear,
        End::Rear => tractor.front,
    };
    let mut cycle: Vec<Option<Attachment>> = (Attachment::ALL.into_iter())
        .filter(|&one| one.fits(end) && owned(world, one) && other != Some(one))
        .map(Some)
        .collect();
    cycle.push(None);
    let on = tractor.on(end);
    let at = cycle.iter().position(|&one| one == on).unwrap_or(cycle.len() - 1);
    let next = cycle[(at + 1) % cycle.len()];
    (next != on).then_some(next)
}

/// Whether the tractor, driven, stands near the barn's apron, the barn built:
/// its footprint in `barn::apron_box`, where a fresh key swaps its end.
pub fn at_barn(world: &World) -> bool {
    let Some(tractor) = driven(world) else { return false };
    barn::built(world) && tractor.rect().overlaps(barn::apron_box(world))
}

/// What keeps the attachment on `end` from coming off, as the logs it holds:
/// the trailer's load, or the log in the grapple's jaws.
pub fn holding(world: &World, end: End) -> u32 {
    let Some(tractor) = &world.tractor else { return 0 };
    match tractor.on(end) {
        Some(Attachment::Trailer) => world.trailer.as_ref().map_or(0, |trailer| trailer.load.len() as u32),
        Some(Attachment::Grapple) => u32::from(tractor.jaws.is_some()),
        Some(Attachment::Jinker) => u32::from(crate::jinker::loaded(world)),
        _ => 0,
    }
}

/// Swaps what the tractor carries on `end` for the next one owned, or none:
/// the trailer hitched behind it or left in the barn as it comes or goes.
/// Refused while the trailer is loaded or the grapple holds a log.
pub fn swap(world: &mut World, end: End, events: &mut Vec<Event>) {
    let logs = holding(world, end);
    if logs > 0 {
        events.push(Event::SwapRefused { end, logs });
        return;
    }
    let Some(next) = next(world, end) else { return };
    fit(world, end, next);
    events.push(Event::Attached { end, attachment: next });
}

/// Puts `attachment` on `end` of the tractor, or nothing, taking off what was
/// there: the trailer hitched behind it or left in the barn; a swap's and a
/// load's. One on the other end comes off it.
pub fn fit(world: &mut World, end: End, attachment: Option<Attachment>) {
    if attachment.is_some_and(|one| !one.fits(end)) {
        return;
    }
    let Some(tractor) = world.tractor.as_mut() else { return };
    let off = tractor.on(end);
    for other in End::BOTH {
        if other != end && attachment.is_some() && tractor.on(other) == attachment {
            tractor.set(other, None);
        }
    }
    tractor.set(end, attachment);
    for gone in [off, attachment].into_iter().flatten() {
        match gone {
            Attachment::Head => tractor.grip = None,
            Attachment::Processor => tractor.saw = 0,
            Attachment::Grinder => tractor.grind = None,
            Attachment::Grapple if !tractor.has(Attachment::Grapple) => tractor.jaws = None,
            _ => {}
        }
    }
    if !tractor.has(Attachment::Trailer) {
        world.trailer = None;
    } else if world.trailer.is_none() {
        crate::trailer::hitch(world, Vec::new());
    }
    let Some(tractor) = world.tractor.as_ref() else { return };
    if !tractor.has(Attachment::Jinker) {
        world.jinker = None;
    } else if world.jinker.is_none() {
        crate::jinker::hitch(world, None);
    }
}

/// Puts `attachment` on the end it goes on alone (`Attachment::home`), the
/// other end as it was: a start's and a test's.
pub fn put_on(world: &mut World, attachment: Attachment) {
    fit(world, attachment.home(), Some(attachment));
}

/// Whether the tractor stands within the logger's reach: its footprint under
/// their feet or in front of them.
pub fn at_hand(world: &World) -> bool {
    let Some(tractor) = &world.tractor else { return false };
    let rect = tractor.rect();
    !tractor.driven && (rect.overlaps(world.player.body.rect()) || rect.overlaps(felling::reach(&world.player)))
}

/// Whether a fresh `a` would get into the tractor: at it, idle, the cow not
/// led, and the truck not at hand first.
pub fn can_board(world: &World) -> bool {
    at_hand(world) && truck::idle(world) && !truck::leading(world) && !truck::can_board(world)
}

/// Whether the tractor is at hand but the cow's lead keeps the logger out.
pub fn held_by_lead(world: &World) -> bool {
    at_hand(world) && truck::idle(world) && truck::leading(world)
}

/// Stands the tractor on the barn's apron, once it is owned and not standing
/// already: where a load and a new game find it.
pub fn arrive(world: &mut World) {
    if world.tractor.is_some() || !shop::owned(world, Item::Tractor) {
        return;
    }
    world.tractor = Some(Tractor::standing_at(barn::apron(world)));
}

/// Stands the tractor at the west road's end, `ROAD_EAST` cells past the
/// truck's spot, facing east: bought in town (D46).
pub fn arrive_at_road(world: &mut World) {
    if world.tractor.is_some() || !shop::owned(world, Item::Tractor) {
        return;
    }
    let cell = (world.map.spawns_of(town::TRUCK_ROAD).next()).expect("homestead.map has a `truck_road`");
    let center = world.map.cell_rect(Cell::new(cell.col + ROAD_EAST, cell.row)).center();
    world.tractor = Some(Tractor::standing_at((center.x as i32, center.y as i32)));
}

/// The tractor's part of a step with empty hands: a fresh `a` at it gets in.
/// Returns whether it used `a`.
pub fn press(world: &mut World, input: &Input, events: &mut Vec<Event>) -> bool {
    if !input.newly_pressed(&world.prev_input).a || !can_board(world) {
        return false;
    }
    board(world, events);
    true
}

/// Lets go of all under way: the head's grip, the processor's saw, the
/// grinder's work and the winch's pull.
fn let_go(world: &mut World) {
    if let Some(tractor) = world.tractor.as_mut() {
        (tractor.grip, tractor.saw, tractor.grind) = (None, 0, None);
    }
    if let Some(trailer) = world.trailer.as_mut() {
        trailer.winch = None;
    }
    if let Some(jinker) = world.jinker.as_mut() {
        jinker.winch = None;
    }
}

/// Gets the logger into the tractor, and its engine starts.
pub fn board(world: &mut World, events: &mut Vec<Event>) {
    let_go(world);
    let Some(tractor) = world.tractor.as_mut() else { return };
    tractor.driven = true;
    tractor.beat = BEAT_START;
    let (at, facing) = (tractor.at, tractor.facing);
    truck::seat_at(&mut world.player, at, facing);
    events.push(Event::TractorStarted);
}

/// Where the logger would stand, got out: as the truck's `exit_spot`.
pub fn exit_spot(world: &World) -> Option<((i32, i32), Facing)> {
    let tractor = world.tractor.as_ref()?;
    truck::exit_from(world, tractor.rect(), tractor.at)
}

/// Gets the logger out at `exit_spot`, or refuses where there is no room.
pub fn get_out(world: &mut World, events: &mut Vec<Event>) {
    let Some((feet, facing)) = exit_spot(world) else {
        events.push(Event::GetOutRefused);
        return;
    };
    let_go(world);
    let Some(tractor) = world.tractor.as_mut() else { return };
    tractor.driven = false;
    tractor.beat = BEAT_START;
    world.player = crate::Player::standing_at(feet);
    world.player.facing = facing;
    events.push(Event::GotOut);
}

/// The box beyond the footprint's `end`, the head's reach, `REACH` deep.
pub fn reach(tractor: &Tractor, end: End) -> Rect {
    edge(tractor, end, REACH)
}

/// The middle of the footprint's `end` edge, a pixel inside it: where the
/// grapple holds a log and the processor's mark starts.
pub fn tip(tractor: &Tractor, end: End) -> Vec2 {
    let (rect, middle) = (tractor.rect(), tractor.middle());
    match tractor.toward(end) {
        Facing::Right => vec2(rect.right() - 1.0, middle.y),
        Facing::Left => vec2(rect.x, middle.y),
        Facing::Down => vec2(middle.x, rect.bottom() - 1.0),
        Facing::Up => vec2(middle.x, rect.y),
    }
}

/// The front's tip.
pub fn nose(tractor: &Tractor) -> Vec2 {
    tip(tractor, End::Front)
}

/// The box beyond the footprint's `end`, the way that end faces, `depth`
/// deep.
pub fn edge(tractor: &Tractor, end: End, depth: i32) -> Rect {
    let rect = tractor.rect();
    let r = depth as f32;
    match tractor.toward(end) {
        Facing::Up => Rect::new(rect.x, rect.y - r, rect.w, r),
        Facing::Down => Rect::new(rect.x, rect.bottom(), rect.w, r),
        Facing::Left => Rect::new(rect.x - r, rect.y, r, rect.h),
        Facing::Right => Rect::new(rect.right(), rect.y, r, rect.h),
    }
}

/// The box in front of the footprint, `depth` deep.
pub fn front(tractor: &Tractor, depth: i32) -> Rect {
    edge(tractor, End::Front, depth)
}

/// The index of the standing tree in the head's reach, if any: of the trunk
/// cells beyond its end, the one nearest the tractor's middle across the way
/// it faces. None without the head on.
pub fn target(world: &World) -> Option<usize> {
    let tractor = world.tractor.as_ref()?;
    let end = tractor.end_of(Attachment::Head)?;
    let cell = felling::nearest_in(&world.map, reach(tractor, end), tractor.middle(), tractor.toward(end), |kind| {
        kind == TRUNK_KIND
    })?;
    world.trees.iter().position(|tree| tree.stands_on(cell))
}

/// The preview of the tree in the head's reach, the way its end faces.
pub fn ghost(world: &World) -> Option<felling::Preview> {
    let tractor = driven(world)?;
    let end = tractor.end_of(Attachment::Head)?;
    let index = target(world).filter(|&index| !world.trees[index].giant)?;
    Some(felling::fall(world, &world.trees[index], tractor.toward(end)))
}

/// The id of the stump in the grinder's reach, if any: of the stumps beyond
/// its end, `GRIND_REACH` deep, the one nearest the tractor's middle across
/// the way it faces.
pub fn grind_target(world: &World) -> Option<u32> {
    let tractor = world.tractor.as_ref()?;
    let end = tractor.end_of(Attachment::Grinder)?;
    let near = edge(tractor, end, GRIND_REACH);
    let middle = tractor.middle();
    let across = |cell: Cell| {
        let center = world.map.cell_rect(cell).center();
        if tractor.facing.is_across() { (center.y - middle.y).abs() } else { (center.x - middle.x).abs() }
    };
    (world.stumps.iter())
        .filter(|stump| world.map.cell_rect(stump.cell).overlaps(near))
        .min_by(|a, b| across(a.cell).total_cmp(&across(b.cell)))
        .map(|stump| stump.id)
}

/// One step in the tractor: a fresh `b` gets out; near the barn's apron a
/// fresh `a` or Shift swaps its end; a fresh `a` opens a shut gate right ahead
/// (D120); each end's attachment has its key (the head's grip, the trailer's
/// winch, the grapple's jaws, the processor opening on a log, the grinder's
/// work); an `a` none of them took shuts an open gate ahead; and otherwise the
/// arrows drive it as the truck is driven, at the tractor's speed.
pub fn drive(world: &mut World, input: &Input, events: &mut Vec<Event>) {
    let pressed = input.newly_pressed(&world.prev_input);
    if pressed.b {
        get_out(world, events);
        return;
    }
    world.player.idle = world.player.idle.saturating_add(1);
    let mut still = false;
    if at_barn(world) {
        for end in End::BOTH {
            if end.button(input, &world.prev_input).fresh && next(world, end).is_some() {
                swap(world, end, events);
                still = true;
            }
        }
    }
    if !still
        && pressed.a
        && let Some(gate) = crate::gate::shut_ahead(world)
    {
        crate::gate::toggle(world, gate, events);
        still = true;
    }
    if !still {
        for end in End::BOTH {
            if world.cut.is_some() {
                break;
            }
            let worked = work(world, end, input, events);
            if !worked {
                settle(world, end);
            }
            still |= worked;
        }
    }
    if !still
        && pressed.a
        && !front_busy(world)
        && let Some(gate) = crate::gate::open_ahead(world, input)
    {
        crate::gate::toggle(world, gate, events);
        still = true;
    }
    if still {
        world.rail.held_back = false;
        return;
    }
    let Some(tractor) = world.tractor.clone() else { return };
    let mut others: Vec<Rect> = world.ford.into_iter().collect();
    others.extend(world.truck.as_ref().map(|truck| truck.rect()));
    others.extend(world.mowers.riding.map(|riding| riding.rect()));
    let (at, facing, beat, held_back) = truck::travel(
        world,
        SIZE,
        &others,
        (tractor.at, tractor.facing, tractor.beat),
        world.tuning.tractor.speed,
        input,
    );
    world.rail.held_back = held_back;
    world.tractor = Some(Tractor {
        at,
        facing,
        beat,
        grip: None,
        grind: None,
        ..tractor
    });
    truck::seat_at(&mut world.player, at, facing);
}

/// Whether the front's key is spoken for though it does nothing now, so it
/// shuts no gate (D120): the grapple holding a log or a beam, or the processor
/// at a giant it does not cut.
fn front_busy(world: &World) -> bool {
    match world.tractor.as_ref().and_then(|tractor| tractor.on(End::Front)) {
        Some(Attachment::Grapple) => crate::grapple::held(world).is_some(),
        Some(Attachment::Processor) => crate::processor::giant_at_hand(world).is_some(),
        _ => false,
    }
}

/// The part of a step of the attachment on `end`, with that end's key.
/// Returns whether it worked, the tractor standing still.
fn work(world: &mut World, end: End, input: &Input, events: &mut Vec<Event>) -> bool {
    let button = end.button(input, &world.prev_input);
    match world.tractor.as_ref().and_then(|tractor| tractor.on(end)) {
        Some(Attachment::Head) => {
            let Some(index) = target(world).filter(|_| button.held) else { return false };
            grip(world, index, button.fresh, events);
            true
        }
        Some(Attachment::Trailer) => crate::trailer::drive(world, button, events),
        Some(Attachment::Grapple) => crate::grapple::drive(world, button, events),
        Some(Attachment::Processor) => crate::processor::press(world, button, events),
        Some(Attachment::Grinder) => grind(world, button, events),
        Some(Attachment::Jinker) => crate::jinker::drive(world, button, events),
        None => false,
    }
}

/// Lets go of what the attachment on `end` had under way, its key let go.
fn settle(world: &mut World, end: End) {
    let Some(tractor) = world.tractor.as_mut() else { return };
    match tractor.on(end) {
        Some(Attachment::Head) => tractor.grip = None,
        Some(Attachment::Grinder) => tractor.grind = None,
        Some(Attachment::Trailer) => {
            if let Some(trailer) = world.trailer.as_mut() {
                trailer.winch = None;
            }
        }
        Some(Attachment::Jinker) => {
            if let Some(jinker) = world.jinker.as_mut() {
                jinker.winch = None;
            }
        }
        _ => {}
    }
}

/// A step of the head's grip on the tree at `index`: started on the first step
/// its key is held at it, kept while it is held, and on the last step the tree
/// falls the way the head's end faces. A blocked fall lets go, and a fresh
/// press at it is refused out loud.
fn grip(world: &mut World, index: usize, fresh: bool, events: &mut Vec<Event>) {
    let Some(tractor) = world.tractor.as_ref() else { return };
    let Some(end) = tractor.end_of(Attachment::Head) else { return };
    let (toward, held) = (tractor.toward(end), tractor.grip);
    let tree = &world.trees[index];
    let id = tree.id;
    // A giant is too big for the head to grip (D87).
    if tree.giant {
        if fresh {
            events.push(Event::GiantRefused { id, why: crate::giants::Refusal::Grip });
        }
        if let Some(tractor) = world.tractor.as_mut() {
            tractor.grip = None;
        }
        return;
    }
    if felling::fall(world, tree, toward).blocked.is_some() {
        if fresh {
            events.push(Event::FellRefused { tree: id, toward });
        }
        if let Some(tractor) = world.tractor.as_mut() {
            tractor.grip = None;
        }
        return;
    }
    let step = match held {
        Some(grip) if grip.tree == id => grip.step + 1,
        _ => {
            events.push(Event::Gripped { tree: id });
            1
        }
    };
    world.trees[index].shake = world.tuning.felling.shake_steps;
    let done = step >= world.tuning.tractor.grip_steps;
    if let Some(tractor) = world.tractor.as_mut() {
        tractor.grip = (!done).then_some(Grip { tree: id, step });
    }
    if done {
        felling::fell(world, index, toward, events);
    }
}

/// A step of the grinder at the stump in its reach: started on a fresh press
/// of its key, kept while it is held, it bites the stump `felling.stump_bites`
/// times over `grind_steps`, and with the last bite the stump is gone. Returns
/// whether it worked.
fn grind(world: &mut World, button: Button, events: &mut Vec<Event>) -> bool {
    let Some(id) = grind_target(world) else { return false };
    let Some(tractor) = world.tractor.as_ref() else { return false };
    let going = tractor.grind.filter(|grind| grind.stump == id);
    if !button.held || (going.is_none() && !button.fresh) {
        return false;
    }
    let step = going.map_or(1, |grind| grind.step + 1);
    let steps = world.tuning.tractor.grind_steps.max(1);
    let bites = world.tuning.felling.stump_bites.max(1);
    let bitten = |step: u32| step * bites / steps;
    if bitten(step) > bitten(step - 1) {
        grinding::bite(world, id, events);
    }
    let gone = !world.stumps.iter().any(|stump| stump.id == id);
    if let Some(tractor) = world.tractor.as_mut() {
        tractor.grind = (!gone && step < steps).then_some(Grind { stump: id, step });
    }
    true
}

/// The first of `cells` the tractor stands on: no tree falls and no piece is
/// put down there.
pub fn in_the_way(world: &World, cells: &[Cell]) -> Option<Cell> {
    let rect = world.tractor.as_ref()?.rect();
    (cells.iter().copied()).find(|&cell| world.map.cell_rect(cell).overlaps(rect))
}

/// Whether `cell` is under the tractor or next to its footprint: no sapling
/// goes there, so it always has room to leave the way it came.
pub fn near_cell(world: &World, cell: Cell) -> bool {
    let Some(tractor) = &world.tractor else { return false };
    let (w, h) = world.map.cell_size();
    let rect = tractor.rect();
    let round = Rect::new(rect.x - w as f32, rect.y - h as f32, rect.w + 2.0 * w as f32, rect.h + 2.0 * h as f32);
    world.map.cell_rect(cell).overlaps(round)
}

/// The sprite of the tractor's body facing `facing`: from the side, flipped to
/// face left, from the front, or from behind.
pub fn sprite(facing: Facing) -> &'static str {
    match facing {
        Facing::Left | Facing::Right => "tractor_side",
        Facing::Down => "tractor_front",
        Facing::Up => "tractor_back",
    }
}

/// A sprite of the tractor as drawn: its name, how far from the tractor's
/// middle its origin goes, whether it is flipped, and the end it is on, none
/// for the body.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Part {
    pub sprite: &'static str,
    pub offset: Vec2,
    pub flip: bool,
    pub end: Option<End>,
}

/// The sprites the tractor is drawn in, in order: an attachment beyond the
/// body first, the body, then the attachments in front of it. An attachment's
/// sprites are drawn for the front of a tractor facing right or down, or for
/// the front of one facing up seen beyond it; on the rear the same is flipped
/// or moved out past the body (`REAR_SIDE`, `REAR_FAR`, `REAR_NEAR`).
pub fn parts(tractor: &Tractor) -> Vec<Part> {
    let left = tractor.facing == Facing::Left;
    let body = Part {
        sprite: sprite(tractor.facing),
        offset: Vec2::ZERO,
        flip: left,
        end: None,
    };
    let (mut beyond, mut over) = (Vec::new(), Vec::new());
    for end in End::BOTH {
        let Some([side, near, far]) = tractor.on(end).and_then(Attachment::views) else { continue };
        let rear = end == End::Rear;
        let part = |sprite, offset, flip| Part { sprite, offset, flip, end: Some(end) };
        match tractor.facing {
            Facing::Right | Facing::Left => {
                let out = if left { REAR_SIDE } else { -REAR_SIDE };
                let offset = if rear { vec2(out, 0.0) } else { Vec2::ZERO };
                over.push(part(side, offset, left != rear));
            }
            Facing::Down if rear => beyond.push(part(far, vec2(0.0, -REAR_FAR), false)),
            Facing::Down => over.push(part(near, Vec2::ZERO, false)),
            Facing::Up if rear => over.push(part(near, vec2(0.0, REAR_NEAR), false)),
            Facing::Up => beyond.push(part(far, Vec2::ZERO, false)),
        }
    }
    beyond.into_iter().chain([body]).chain(over).collect()
}

/// The y of the tractor's foot, for the world's sort.
pub fn foot(tractor: &Tractor) -> i32 {
    tractor.rect().bottom() as i32
}

/// The tractor's shadow and its attachments', with the others.
pub fn draw_shadow(world: &World, d: &mut DrawList) {
    let Some(tractor) = &world.tractor else { return };
    if let Some(corner) = turns::seen(world, turns::TRACTOR) {
        turns::draw_shadow("tractor_turn", corner_pair(tractor), corner, tractor.middle() + SHADOW, TRACTOR_SHADOW_TAG, d);
        return;
    }
    for part in parts(tractor) {
        let (tag, id) = match part.end {
            None => (TRACTOR_SHADOW_TAG, 0),
            Some(end) => (ATTACHMENT_SHADOW_TAG, end.id()),
        };
        d.sprite(part.sprite, tractor.middle() + part.offset + SHADOW)
            .flip_x(part.flip)
            .blend(Blend::Darker)
            .tag(tag, id);
    }
}

/// The tractor among the figures with its attachments, shaking a pixel while
/// its head grips, its processor cuts or its grinder grinds, and the log in
/// the grapple's jaws over it.
pub fn draw(world: &World, d: &mut DrawList) {
    let Some(tractor) = &world.tractor else { return };
    let working = (tractor.grip.map(|grip| grip.step))
        .or(tractor.grind.map(|grind| grind.step))
        .or((tractor.saw > 0).then_some(tractor.saw));
    let shake = match working {
        Some(step) if step % 4 < 2 => vec2(0.0, -1.0),
        _ => Vec2::ZERO,
    };
    if let Some(corner) = turns::seen(world, turns::TRACTOR) {
        turns::draw("tractor_turn", corner_pair(tractor), corner, tractor.middle() + shake, TRACTOR_TAG, d);
        crate::grapple::draw_held(tractor, d);
        return;
    }
    for part in parts(tractor) {
        let (tag, id) = match part.end {
            None => (TRACTOR_TAG, 0),
            Some(end) => (ATTACHMENT_TAG, end.id()),
        };
        d.sprite(part.sprite, tractor.middle() + part.offset + shake)
            .flip_x(part.flip)
            .tag(tag, id);
        if part.end.is_none() {
            let wheels = crate::wheels::tractor(tractor.facing);
            crate::wheels::draw(wheels, tractor.middle() + shake, tractor.facing, crate::wheels::TRACTOR, d);
            if tractor.driven {
                truck::draw_driver(world, "tractor_driver", tractor.middle() + shake, tractor.facing, d);
            }
        }
    }
    crate::grapple::draw_held(tractor, d);
}

/// The frames of the tractor from a corner (D112) with what is on it: nothing,
/// something ahead, behind, or both.
fn corner_pair(tractor: &Tractor) -> u32 {
    let on = |end| u32::from(tractor.on(end).and_then(Attachment::views).is_some());
    on(End::Front) + 2 * on(End::Rear)
}

/// The footprint and each end's reach, in the debug layer.
pub fn draw_debug(world: &World, d: &mut DrawList) {
    let Some(tractor) = &world.tractor else { return };
    d.debug().rect_outline(tractor.rect(), Color::CYAN);
    for end in End::BOTH {
        d.debug().rect_outline(reach(tractor, end), Color::YELLOW);
    }
}

/// A tractor there is has been bought, with the barn; its footprint fits; each
/// end's attachment is owned and fits it, none on both; the trailer is hitched
/// just when it is on; it grips only while driven, a standing tree, short of
/// its last step, and grinds likewise; and driving, the logger sits at its
/// middle with nothing else under way.
pub fn check(world: &World) -> Result<(), String> {
    let Some(tractor) = &world.tractor else { return Ok(()) };
    if !shop::owned(world, Item::Tractor) || !barn::owned(world) {
        return Err("a tractor that was never bought, or with no barn".to_string());
    }
    if !truck::fits(&world.map, tractor.rect()) {
        return Err(format!(
            "the tractor at {:?} facing {:?} is off the map or on a solid cell",
            tractor.at, tractor.facing
        ));
    }
    for end in End::BOTH {
        let Some(on) = tractor.on(end) else { continue };
        if !owned(world, on) {
            return Err(format!("the {} on the {end:?}, never bought", on.name()));
        }
        if !on.fits(end) {
            return Err(format!("the {} on the {end:?}, where it does not go", on.name()));
        }
    }
    if tractor.front.is_some() && tractor.front == tractor.rear {
        return Err(format!("the {:?} on both ends", tractor.front));
    }
    if tractor.has(Attachment::Trailer) != world.trailer.is_some() {
        return Err(format!("the rear's {:?}, and the trailer hitched {}", tractor.rear, world.trailer.is_some()));
    }
    if tractor.has(Attachment::Jinker) != world.jinker.is_some() {
        return Err(format!("the rear's {:?}, and the jinker hitched {}", tractor.rear, world.jinker.is_some()));
    }
    if tractor.jaws.is_some() && !tractor.has(Attachment::Grapple) {
        return Err("a log in the grapple's jaws with no grapple on".to_string());
    }
    if tractor.grip.is_some() && !tractor.has(Attachment::Head) {
        return Err("the head grips with no head on".to_string());
    }
    let cutting = tractor.driven && world.cut.is_some();
    if cutting && !tractor.has(Attachment::Processor) {
        return Err("cut mode open in the tractor with no processor on".to_string());
    }
    if tractor.saw > 0 && (!cutting || tractor.saw >= world.tuning.tractor.saw_steps) {
        return Err(format!("the processor saws {} steps, in cut mode {cutting}", tractor.saw));
    }
    if let Some(grip) = tractor.grip {
        if !tractor.driven || grip.step >= world.tuning.tractor.grip_steps {
            return Err(format!("the head grips {grip:?}, driven {}", tractor.driven));
        }
        if !world.trees.iter().any(|tree| tree.id == grip.tree) {
            return Err(format!("the head grips tree {}, which is not standing", grip.tree));
        }
    }
    if let Some(grind) = tractor.grind {
        if !tractor.driven || !tractor.has(Attachment::Grinder) || grind.step >= world.tuning.tractor.grind_steps {
            return Err(format!("the grinder grinds {grind:?}, driven {}", tractor.driven));
        }
        if !world.stumps.iter().any(|stump| stump.id == grind.stump) {
            return Err(format!("the grinder grinds stump {}, which is not there", grind.stump));
        }
    }
    if tractor.driven {
        if truck::driving(world) {
            return Err("driving the tractor and the truck at once".to_string());
        }
        let seat = world.player.body.rect().center();
        if seat != tractor.middle() {
            return Err(format!("driving with the logger at {seat:?}, not the tractor's middle {:?}", tractor.middle()));
        }
        if world.carry.is_some() || world.menu.is_some() || world.player.chop.is_some() {
            return Err("driving while carrying, in the menu or swinging".to_string());
        }
    }
    Ok(())
}
