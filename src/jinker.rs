//! The jinker (D87, M17b): a pole trailer for one giant oak's log, towed
//! behind the tractor. The garage sells it once the tractor is owned; bought,
//! it is kept in the barn and put on the tractor's rear at the apron with
//! Shift, as the log trailer is (D58, D64), the rear carrying one or the other,
//! never both. A loaded jinker is not unhitched.
//!
//! It has two bunks and no pole: a front bunk on the hitch, and a rear dolly
//! on its own wheels. Empty, the dolly rides folded on the front bunk, so the
//! jinker is short and goes anywhere the tractor goes. Loaded, the giant's log
//! is the reach: the dolly stands under its far end, `span` back along the
//! tractor's path from the front bunk. Both follow the trail of the tractor's
//! middle as the log trailer's bunks do (`trailer::follow`), each box no wider
//! or longer than the tractor's, so the jinker never snags; only the log's
//! drawn span cuts across a bend, and it collides with nothing (D2). Its
//! `parts`, the bunks and boxes along the path between them, block a fall, a
//! piece put down and a sapling, and the train waits for them.
//!
//! Its winch loads it: from the seat, with a lying giant's butt within `REACH`
//! of the front bunk, holding the rear's key, Shift, winches it on in
//! `[jinker] winch_steps`, the tractor standing still; let go early and it
//! lets go. One giant only, and only a giant: a second is refused. On foot,
//! facing the jinker with empty hands, `b` rolls the giant off beside it, 2
//! cells wide, where a ghost shows, refused where a put-down would be (D76).
//! The saw shed's bay takes it into the cradle (M17c).

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::cow::Point;
use crate::felling::{self, BLOCKED_COLOR, CLEAR_COLOR};
use crate::tractor::{Attachment, Button, End};
use crate::trailer::{self, SHADOW, Trailer, Winch};
use crate::truck;
use crate::wood::{PX_PER_M, Trunk};
use crate::{Event, Facing, Item, World, haul, shop, wheels};

/// The tags of the jinker's bunk (0) and dolly (1), their shadows, the giant
/// on it by its id, and the ghost of where it would lie rolled off.
pub const JINKER_TAG: &str = "jinker";
pub const JINKER_SHADOW_TAG: &str = "jinker_shadow";
pub const JINKER_LOAD_TAG: &str = "jinker_load";
pub const DRAWBAR_TAG: &str = "jinker_drawbar";
pub const ROLL_TAG: &str = "jinker_roll_ghost";

/// How far round the front bunk's box a lying giant's butt is in the winch's
/// reach, in pixels.
pub const REACH: i32 = 6;

/// Points of trail kept behind the front bunk: room for the longest giant's
/// log, 28 m of 112 px (D87), twice the log trailer's `trailer::KEEP`.
pub const KEEP: usize = 128;

/// How far the log reaches past each bunk, in pixels: ahead of the front
/// bunk's middle, and behind the dolly's.
pub const OVERHANG: u32 = 4;

/// How far above the bunks' middles the log lies.
pub const BED: f32 = 3.0;

/// The drawbar's color: steel, as the trailer's.
const DRAWBAR_COLOR: Color = Color::hex(0x45475a);

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct JinkerTuning {
    /// Pixels of the tractor's trail between its middle and the front bunk's.
    pub gap: u32,
    /// Steps the rear's key is held at a giant for the winch to pull it on.
    pub winch_steps: u32,
}

/// The jinker hitched behind the tractor.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Jinker {
    /// Where its bunks stand: the trail of the tractor's middle and the front
    /// bunk's place on it, as the log trailer's; its own load stays empty.
    pub path: Trailer,
    /// The giant's log on it, as it lay before it was winched on.
    pub log: Option<Trunk>,
    /// The winch's pull, while the rear's key is held at a giant.
    pub winch: Option<Winch>,
}

impl Jinker {
    /// The pixels of trail between the front bunk and the dolly: none, folded
    /// on the bunk, while empty; under the log's far end while loaded.
    pub fn span(&self) -> u32 {
        self.log.as_ref().map_or(0, span_of)
    }

    /// The boxes it stands in: the front bunk's, the dolly's, and a bunk's box
    /// every few pixels of the path between them, under the log.
    pub fn parts(&self) -> Vec<Rect> {
        self.path.parts(self.span())
    }

    /// The front bunk's middle.
    pub fn middle(&self) -> Vec2 {
        self.path.middle()
    }

    /// The dolly's middle.
    pub fn rear_middle(&self) -> Vec2 {
        self.path.rear_middle(self.span())
    }
}

/// The span between the bunks for a log of `log`'s length: its length less an
/// overhang at each end.
pub fn span_of(log: &Trunk) -> u32 {
    (log.half_meters * PX_PER_M / 2).saturating_sub(2 * OVERHANG)
}

/// The tuning's gap and the span of `log`, as `Trailer::behind` takes them.
fn lengths(world: &World, log: Option<&Trunk>) -> (u32, u32) {
    (world.tuning.jinker.gap, log.map_or(0, span_of))
}

/// Whether the jinker is hitched to the tractor.
pub fn hitched(world: &World) -> bool {
    world.jinker.is_some()
}

/// Hitches the jinker behind the tractor, on its rear in place of what it
/// carried there, with `log` on it: a swap's, a load's and a start's.
pub fn hitch(world: &mut World, log: Option<Trunk>) {
    if !shop::owned(world, Item::Jinker) {
        return;
    }
    let lengths = lengths(world, log.as_ref());
    let Some(tractor) = world.tractor.as_mut() else { return };
    if tractor.rear.is_some_and(|on| on != Attachment::Jinker) {
        crate::tractor::fit(world, End::Rear, None);
    }
    let Some(tractor) = world.tractor.as_mut() else { return };
    tractor.rear = Some(Attachment::Jinker);
    if tractor.front == tractor.rear {
        tractor.front = None;
    }
    let path = Trailer::behind(&world.map, tractor.at, tractor.facing, lengths);
    world.jinker = Some(Jinker { path, log, winch: None });
}

/// Whether the jinker holds a giant.
pub fn loaded(world: &World) -> bool {
    world.jinker.as_ref().is_some_and(|jinker| jinker.log.is_some())
}

/// The box round the giant's butt end, its first `girth` cells.
pub fn butt_rect(map: &Map, log: &Trunk) -> Rect {
    let cells = log.cells(map);
    let mut rect = map.cell_rect(cells[0]);
    for &cell in cells.iter().take(log.girth as usize).skip(1) {
        let next = map.cell_rect(cell);
        let (left, top) = (rect.x.min(next.x), rect.y.min(next.y));
        let (right, bottom) = (rect.right().max(next.right()), rect.bottom().max(next.bottom()));
        rect = Rect::new(left, top, right - left, bottom - top);
    }
    rect
}

/// The box round the front bunk that the winch reaches.
pub fn reach(jinker: &Jinker) -> Rect {
    let rect = jinker.path.rect();
    let r = REACH as f32;
    Rect::new(rect.x - r, rect.y - r, rect.w + 2.0 * r, rect.h + 2.0 * r)
}

/// How far past the winch's reach a giant's log counts as near (D89): the
/// jinker backed up beside it, but not to its butt.
pub const NEAR: f32 = 24.0;

/// Whether the empty jinker is near a giant's log with its butt out of the
/// winch's reach (D89): the hint bar then says to back up to the butt.
pub fn near_log(world: &World) -> bool {
    let Some(jinker) = world.jinker.as_ref() else { return false };
    if jinker.log.is_some() || target(world).is_some() {
        return false;
    }
    let reach = reach(jinker);
    let near = Rect::new(reach.x - NEAR, reach.y - NEAR, reach.w + 2.0 * NEAR, reach.h + 2.0 * NEAR);
    (world.trunks.iter()).any(|trunk| crate::wood::too_big(trunk) && trunk.rect(&world.map).overlaps(near))
}

/// The index of the giant's log whose butt lies in the winch's reach, if any:
/// the nearest the front bunk, ties to the first.
pub fn target(world: &World) -> Option<usize> {
    let jinker = world.jinker.as_ref()?;
    let near = reach(jinker);
    let middle = jinker.middle();
    let mut best: Option<(f32, usize)> = None;
    for (index, trunk) in world.trunks.iter().enumerate() {
        if !crate::wood::too_big(trunk) {
            continue;
        }
        let rect = butt_rect(&world.map, trunk);
        if !rect.overlaps(near) {
            continue;
        }
        let nearest = vec2(middle.x.clamp(rect.x, rect.right()), middle.y.clamp(rect.y, rect.bottom()));
        let off = (nearest - middle).length();
        if best.is_none_or(|(least, _)| off < least) {
            best = Some((off, index));
        }
    }
    best.map(|(_, index)| index)
}

/// The jinker's part of a step in the tractor, with the rear's key: hitched,
/// the key held at a giant's butt in reach winches it on, and a fresh press in
/// the saw shed's bay rolls the giant into its cradle. Returns whether the
/// tractor stands still this step.
pub fn drive(world: &mut World, key: Button, events: &mut Vec<Event>) -> bool {
    if !hitched(world) {
        return false;
    }
    if key.fresh && loaded(world) && crate::shed::in_bay(world) {
        crate::shed::lay_in(world, events);
        return true;
    }
    let winching = world.jinker.as_ref().is_some_and(|jinker| jinker.winch.is_some());
    if key.held
        && (key.fresh || winching)
        && let Some(index) = target(world)
    {
        winch(world, index, key.fresh, events);
        return true;
    }
    if let Some(jinker) = world.jinker.as_mut() {
        jinker.winch = None;
    }
    false
}

/// A step of the winch's pull on the giant at `index`: started on a fresh
/// press at it, kept while the key is held, and on the last step the giant is
/// on the jinker, the dolly standing under its far end. A loaded jinker is
/// refused out loud on a fresh press.
fn winch(world: &mut World, index: usize, fresh: bool, events: &mut Vec<Event>) {
    let id = world.trunks[index].id;
    if loaded(world) {
        if fresh {
            events.push(Event::JinkerFull { log: id });
        }
        return;
    }
    let steps = world.tuning.jinker.winch_steps;
    let Some(jinker) = world.jinker.as_mut() else { return };
    let step = match jinker.winch {
        Some(pull) if pull.piece == id => pull.step + 1,
        _ => {
            events.push(Event::Winching { piece: id });
            1
        }
    };
    if step < steps {
        jinker.winch = Some(Winch { piece: id, step });
        return;
    }
    // Whatever came to stand on the old trail, a sapling or a building too.
    forget(world);
    let Some(jinker) = world.jinker.as_mut() else { return };
    jinker.winch = None;
    let log = world.trunks.remove(index);
    // The dolly rolls back under the far end: along the trail the tractor
    // drove, and straight on back past its start where that is too short.
    reach_back(&mut jinker.path, &world.map, span_of(&log));
    jinker.log = Some(log);
    events.push(Event::Winched { piece: id, load: 1 });
}

/// Lengthens the trail behind the front bunk to `span` points where it is
/// shorter: straight on back from its first point, the way its first points
/// run, over open ground only, as `Trailer::behind` lays one.
fn reach_back(path: &mut Trailer, map: &Map, span: u32) {
    let short = (span as usize).saturating_sub(path.place);
    if short == 0 {
        return;
    }
    let first = path.trail[0];
    let (dx, dy) = match path.trail.get(1) {
        Some(&next) if next != first => ((first.0 - next.0).signum(), (first.1 - next.1).signum()),
        _ => {
            let (dx, dy) = path.facing.delta();
            (-dx, -dy)
        }
    };
    let mut back: Vec<Point> = (1..=short as i32)
        .map(|k| (first.0 + dx * k, first.1 + dy * k))
        .take_while(|&point| trailer::free(map, point))
        .collect();
    back.reverse();
    path.place += back.len();
    back.append(&mut path.trail);
    path.trail = back;
}

/// Forgets the trail behind the dolly as far back as something solid now
/// stands on it (D120): the dolly rolls back along it when a giant is winched
/// on, and must fit there. Done as a gate is shut or a good set down, and again
/// as the giant comes on, for all else that is planted or raised there.
pub fn forget(world: &mut World) {
    let map = &world.map;
    let Some(jinker) = world.jinker.as_mut() else { return };
    let rear = jinker.path.rear(jinker.span());
    let path = &mut jinker.path;
    if let Some(last) = path.trail[..rear].iter().rposition(|&at| !trailer::free(map, at)) {
        path.trail.drain(..=last);
        path.place -= last + 1;
    }
}

/// One step of the jinker, after the tractor's: its bunks follow the trail of
/// the tractor's middle, the dolly `span` behind the front bunk.
pub fn step(world: &mut World) {
    let Some(tractor) = world.tractor.as_ref() else {
        world.jinker = None;
        return;
    };
    let (to, facing) = (tractor.at, tractor.facing);
    let gap = world.tuning.jinker.gap;
    let Some(jinker) = world.jinker.as_mut() else { return };
    let span = jinker.span();
    trailer::follow(&mut jinker.path, &world.map, (to, facing), (gap, span), KEEP);
}

/// Whether the jinker stands within the logger's reach, on foot: a part of it
/// under their feet or in front of them.
pub fn at_hand(world: &World) -> bool {
    let Some(jinker) = &world.jinker else { return false };
    let (body, reach) = (world.player.body.rect(), felling::reach(&world.player));
    !truck::riding(world) && (jinker.parts().iter()).any(|part| part.overlaps(body) || part.overlaps(reach))
}

/// Whether `b` would roll the giant off the jinker: on foot at it, hands
/// empty, nothing else under way, the cow not led, and a giant on it.
pub fn can_roll(world: &World) -> bool {
    at_hand(world)
        && world.carry.is_none()
        && world.cut.is_none()
        && world.menu.is_none()
        && world.press.is_none()
        && world.player.chop.is_none()
        && !truck::leading(world)
        && loaded(world)
}

/// The giant lying from `base` `toward`, 2 cells wide, whole as it came off
/// its stump: its butt at the base's edge.
fn lying(log: &Trunk, base: Cell, toward: Facing) -> Trunk {
    Trunk {
        base,
        toward,
        offset: 0,
        ..log.clone()
    }
}

/// How many rows past the first a roll looks for a clear one (D76).
pub const ROLL_SKIP: i32 = 3;

/// Where the giant would lie rolled off now, if a row is clear: beside the
/// jinker, toward its back, its butt level with the butt on the bunks, in the
/// row of the cell under the middle of the logger's feet or the next row
/// further from the jinker that is clear, `ROLL_SKIP` rows at most; or else
/// the first row, blocked, for its ghost. The second of the pair says whether
/// it is clear.
pub fn roll_spot(world: &World) -> Option<(Trunk, bool)> {
    if !can_roll(world) {
        return None;
    }
    let jinker = world.jinker.as_ref()?;
    let log = jinker.log.as_ref()?;
    let toward = jinker.path.facing.back();
    let feet = world.map.cell_at(world.player.body.rect().center())?;
    let butt = world.map.cell_at(load_line(jinker).0)?;
    let base = if toward.is_across() { Cell::new(butt.col, feet.row) } else { Cell::new(feet.col, butt.row) };
    let first = lying(log, base, toward);
    let from = world.map.cell_rect(base).center();
    let middle = jinker.middle();
    let away = if toward.is_across() {
        if from.y < middle.y { Facing::Up } else { Facing::Down }
    } else if from.x < middle.x {
        Facing::Left
    } else {
        Facing::Right
    };
    let (dx, dy) = away.delta();
    let (cols, rows) = (world.map.width() as i32, world.map.height() as i32);
    for row in 0..=ROLL_SKIP {
        let (col, line) = (base.col as i32 + dx * row, base.row as i32 + dy * row);
        if col < 0 || line < 0 || col >= cols || line >= rows {
            break;
        }
        let spot = lying(log, Cell::new(col as u32, line as u32), toward);
        if haul::put_blocker(world, &spot).is_none() && in_the_way(world, &spot.cells(&world.map)).is_none() {
            return Some((spot, true));
        }
    }
    Some((first, false))
}

/// Rolls the giant off where `roll_spot` finds a clear row, or refuses.
pub fn roll(world: &mut World, events: &mut Vec<Event>) {
    let Some((spot, clear)) = roll_spot(world) else { return };
    if !clear {
        events.push(Event::PutDownRefused { trunk: spot.id });
        return;
    }
    if let Some(jinker) = world.jinker.as_mut() {
        jinker.log = None;
    }
    events.push(Event::RolledOff { trunk: spot.id });
    world.trunks.push(spot);
}

/// The jinker's part of a step on foot with empty hands: a fresh `b` at it
/// rolls the giant off. It never takes `a`, so it returns false.
pub fn press(world: &mut World, input: &Input, events: &mut Vec<Event>) -> bool {
    if input.newly_pressed(&world.prev_input).b && can_roll(world) {
        roll(world, events);
    }
    false
}

/// The first of `cells` a part of the jinker stands on: no tree falls and no
/// piece is put down there.
pub fn in_the_way(world: &World, cells: &[Cell]) -> Option<Cell> {
    let parts = world.jinker.as_ref()?.parts();
    (cells.iter().copied()).find(|&cell| parts.iter().any(|part| world.map.cell_rect(cell).overlaps(*part)))
}

/// Whether `cell` is next to a bunk's box on any point of its trail still
/// ahead of the dolly: no sapling goes there.
pub fn near_cell(world: &World, cell: Cell) -> bool {
    passes(world, trailer::beside(&world.map, cell))
}

/// Whether a bunk still has to pass over `cell`, or stands on it (D120).
pub fn on_trail(world: &World, cell: Cell) -> bool {
    passes(world, world.map.cell_rect(cell))
}

/// Whether a bunk on any point of the trail from the dolly on is on `rect`.
fn passes(world: &World, rect: Rect) -> bool {
    let Some(jinker) = &world.jinker else { return false };
    trailer::crosses(&jinker.path.trail[jinker.path.rear(jinker.span())..], trailer::SIZE, rect)
}

/// The y of the jinker's foot, for the world's sort: the lower bunk's.
pub fn foot(jinker: &Jinker) -> i32 {
    let span = jinker.span();
    jinker.path.rect().bottom().max(jinker.path.rear_rect(span).bottom()) as i32
}

/// Where the giant on the jinker lies: its butt and the way from it to its
/// tip, a unit vector, straight from the front bunk toward the dolly, from
/// `OVERHANG` ahead of the front bunk. With the trail too short behind for
/// the whole span, it lies the jinker's way back from the front bunk.
pub fn load_line(jinker: &Jinker) -> (Vec2, Vec2) {
    let (front, rear) = (jinker.middle(), jinker.rear_middle());
    let way = if (rear - front).length() < 1.0 {
        let (dx, dy) = jinker.path.facing.delta();
        vec2(-dx as f32, -dy as f32)
    } else {
        (rear - front).normalized()
    };
    (front - way * OVERHANG as f32, way)
}

/// The points along the giant's line on the jinker, a pixel apart, butt to
/// tip: where it is drawn.
pub fn load_points(jinker: &Jinker) -> Vec<Vec2> {
    let Some(log) = &jinker.log else { return Vec::new() };
    let (butt, way) = load_line(jinker);
    let long = log.half_meters * PX_PER_M / 2;
    (0..long).map(|k| butt + way * k as f32).collect()
}

/// The bunks' shadows, with the others.
pub fn draw_shadow(world: &World, d: &mut DrawList) {
    let Some(jinker) = &world.jinker else { return };
    let span = jinker.span();
    let mut bunks = vec![(jinker.middle(), jinker.path.facing)];
    if jinker.log.is_some() {
        bunks.push((jinker.rear_middle(), jinker.path.rear_facing(span)));
    }
    for (id, (middle, facing)) in bunks.into_iter().enumerate() {
        d.sprite("bunk", middle + SHADOW)
            .frame(trailer::frame(facing))
            .blend(Blend::Darker)
            .tag(JINKER_SHADOW_TAG, id as u32);
    }
}

/// The drawbar from the front bunk to the tractor's back, and the ghost of
/// where the giant would lie rolled off, low on the ground.
pub fn draw_ground(world: &World, d: &mut DrawList) {
    let (Some(jinker), Some(tractor)) = (&world.jinker, &world.tractor) else { return };
    let front = trailer::edge(jinker.path.rect(), jinker.path.facing, jinker.middle());
    let back = trailer::edge(tractor.rect(), tractor.facing.back(), tractor.middle());
    d.line(front, back, DRAWBAR_COLOR).tag(DRAWBAR_TAG, 0);
    if let Some((spot, _)) = roll_spot(world) {
        d.rect(spot.rect(&world.map), Color::WHITE).blend(Blend::Lighter).tag(ROLL_TAG, spot.id);
    }
}

/// The bunks among the figures, and the giant over them; empty, the dolly
/// rides folded on the front bunk.
pub fn draw(world: &World, d: &mut DrawList) {
    let Some(jinker) = &world.jinker else { return };
    let span = jinker.span();
    let facing = jinker.path.facing;
    if jinker.log.is_some() {
        let rear_facing = jinker.path.rear_facing(span);
        d.sprite("bunk", jinker.rear_middle()).frame(trailer::frame(rear_facing)).tag(JINKER_TAG, 1);
        wheels::draw_bunk(jinker.rear_middle(), rear_facing, wheels::BUNK_REAR, d);
    }
    d.sprite("bunk", jinker.middle()).frame(trailer::frame(facing)).tag(JINKER_TAG, 0);
    wheels::draw_bunk(jinker.middle(), facing, wheels::BUNK_FRONT, d);
    if jinker.log.is_none() {
        // The dolly folded up on the bunk.
        d.sprite("bunk", jinker.middle() - vec2(0.0, 3.0)).frame(trailer::frame(facing)).tag(JINKER_TAG, 1);
    }
    if let Some(log) = &jinker.log {
        let (butt, way) = load_line(jinker);
        crate::cow::draw_wide_log(butt - vec2(0.0, BED), way, &crate::wood::Piece::of(log), log.girth, (JINKER_LOAD_TAG, log.id), d);
    }
}

/// The roll's ghost outline, cream, or barn red where it is blocked: over the
/// figures.
pub fn draw_over(world: &World, d: &mut DrawList) {
    if let Some((spot, clear)) = roll_spot(world) {
        let color = if clear { CLEAR_COLOR } else { BLOCKED_COLOR };
        crate::marks::ghost(world, spot.rect(&world.map), color, None, (ROLL_TAG, spot.id), d);
    }
}

/// The parts and the winch's reach, in the debug layer.
pub fn draw_debug(world: &World, d: &mut DrawList) {
    let Some(jinker) = &world.jinker else { return };
    for part in jinker.parts() {
        d.debug().rect_outline(part, Color::LIME);
    }
    d.debug().rect_outline(reach(jinker), Color::YELLOW);
}

/// A jinker hitched has been bought, with the tractor, and is on its rear;
/// its trail ends at the tractor's middle, a pixel a point, and is open ground
/// from the dolly on; it holds only a giant; and the winch pulls only while
/// the tractor is driven, a giant lying on the ground, short of its last step.
pub fn check(world: &World) -> Result<(), String> {
    let on = world.tractor.as_ref().is_some_and(|tractor| tractor.rear == Some(Attachment::Jinker));
    let Some(jinker) = &world.jinker else {
        return if on { Err("the jinker on the rear, not hitched".to_string()) } else { Ok(()) };
    };
    let Some(tractor) = &world.tractor else {
        return Err("a jinker with no tractor".to_string());
    };
    if !on {
        return Err(format!("the jinker hitched with the rear's {:?}", tractor.rear));
    }
    if !shop::owned(world, Item::Jinker) {
        return Err("a jinker that was never bought".to_string());
    }
    let trail = &jinker.path.trail;
    if trail.is_empty() || jinker.path.place >= trail.len() {
        return Err(format!("the jinker is at {} of a trail of {}", jinker.path.place, trail.len()));
    }
    let last = *trail.last().expect("the trail has a point");
    if last != tractor.at {
        return Err(format!("the jinker's trail ends at {last:?}, not at the tractor's middle {:?}", tractor.at));
    }
    if let Some(pair) = trail.windows(2).find(|pair| (pair[1].0 - pair[0].0).abs() > 1 || (pair[1].1 - pair[0].1).abs() > 1) {
        return Err(format!("the jinker's trail jumps from {:?} to {:?}", pair[0], pair[1]));
    }
    let span = jinker.span();
    if span as usize > KEEP {
        return Err(format!("a span of {span}, over the {KEEP} points of trail kept"));
    }
    let rear = jinker.path.rear(span);
    if let Some(at) = trail[rear..].iter().find(|&&at| !trailer::free(&world.map, at)) {
        return Err(format!("the jinker's trail crosses ({}, {}), where it does not fit", at.0, at.1));
    }
    if let Some(log) = &jinker.log
        && !crate::wood::too_big(log)
    {
        return Err(format!("log {} on the jinker, which is no giant's", log.id));
    }
    if !jinker.path.load.is_empty() || jinker.path.winch.is_some() {
        return Err("the jinker's path holds a load of its own".to_string());
    }
    if let Some(pull) = jinker.winch {
        if !tractor.driven || pull.step >= world.tuning.jinker.winch_steps {
            return Err(format!("the jinker's winch pulls {pull:?}, driven {}", tractor.driven));
        }
        if !world.trunks.iter().any(|trunk| trunk.id == pull.piece && crate::wood::too_big(trunk)) {
            return Err(format!("the jinker's winch pulls log {}, which is no giant lying", pull.piece));
        }
    }
    Ok(())
}
