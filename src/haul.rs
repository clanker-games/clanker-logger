//! Carrying by hand (D23). The logger carries one piece at a time. A piece weighs
//! its length times its species' weight a meter, and one over the tuning's limit
//! will not lift. Carrying one over `heavy_kg`, they walk at the loaded speeds.
//!
//! At a piece, with no tree in reach, `a` is a tap or a hold: let go before
//! `lift_steps` it opens cut mode (`bucking::open`), held that long it lifts the
//! piece, or is refused if it is too heavy. The logger stands still while `a` is
//! down. Carrying, `b` puts the piece down from the edge of the cell under their
//! feet, the way they face, where a ghost shows it will lie, refused where a fall
//! would be (`felling::blocker`); `a` in the drop zone delivers it
//! (`warehouse`), and `a` at the truck loads it onto the bed (`truck`, D39).
//! Their hands full, they neither chop nor cut.
//!
//! Or they carry an armful of one of the workshop's goods (D59), `Armful`,
//! taken off the warehouse's shelf on the Stock tab: up to the good's
//! `armful`, light, so they walk at the usual pace. `a` in the drop zone puts
//! it back on the shelf, `a` at the truck loads it onto the bed as one load,
//! and in town it is sold at the general store or handed to whoever asked for
//! it. At home `b` sets one down to stand there (D70, `decor`), and `a` at
//! one of the same good picks it up into the armful; in town `b` is refused.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::felling::{self, BLOCKED_COLOR, Blocker, CLEAR_COLOR};
use crate::wood::{self, Look, Piece, Trunk};
use crate::{Event, Facing, Good, Species, World, bucking, cow, giants, truck, warehouse};

/// The tag of the piece being carried, and of the ghost of where it would lie.
pub const LOAD_TAG: &str = "load";
pub const PUT_TAG: &str = "put_ghost";

/// How far above the feet the middle of a carried piece is, in the arms.
pub const LOAD_HEIGHT: f32 = 6.0;

/// How far above each other the goods of an armful are drawn.
pub const ARMFUL_STEP: f32 = 3.0;

/// Some of one of the workshop's goods, held together: an armful in the
/// logger's arms, or a load on the truck's bed (D59).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Armful {
    pub good: Good,
    pub count: u32,
}

/// Whether the logger's hands are full: a piece, or an armful of goods.
pub fn hands_full(world: &World) -> bool {
    world.carry.is_some() || world.arms.is_some()
}

/// Takes `count` of the good in the arms out of them, emptying them with the
/// last.
pub fn drop_from_arms(world: &mut World, count: u32) {
    if let Some(arms) = world.arms.as_mut() {
        arms.count = arms.count.saturating_sub(count);
        if arms.count == 0 {
            world.arms = None;
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HaulTuning {
    /// What a meter of pine weighs, and of maple (D47).
    pub pine_kg_per_m: u32,
    pub maple_kg_per_m: u32,
    /// And of a giant's oak (D87).
    pub oak_kg_per_m: u32,
    /// The most the logger lifts.
    pub limit_kg: u32,
    /// Carrying more than this, they walk at the loaded speeds.
    pub heavy_kg: u32,
    /// Steps `a` is held at a piece to lift it, counting the press; let go
    /// sooner, it is a tap. At least 2.
    pub lift_steps: u32,
}

impl HaulTuning {
    /// What a meter of `species` weighs.
    pub fn kg_per_m(&self, species: Species) -> u32 {
        match species {
            Species::Pine => self.pine_kg_per_m,
            Species::Maple => self.maple_kg_per_m,
            Species::Oak => self.oak_kg_per_m,
        }
    }

    /// What `half_meters` of `species` weighs, rounded down to a kilogram.
    pub fn kg(&self, species: Species, half_meters: u32) -> u32 {
        half_meters * self.kg_per_m(species) / 2
    }
}

/// Whether the logger walks at the loaded speeds: carrying a heavy piece, or
/// leading the cow with a log on its sled (D27).
pub fn heavy(world: &World) -> bool {
    let tuning = &world.tuning.haul;
    (world.carry.as_ref()).is_some_and(|piece| tuning.kg(piece.species, piece.half_meters) > tuning.heavy_kg)
        // In winter the sled slides on the snow, led at the walk's pace (D96).
        || cow::hauling(world) && !crate::seasons::sled_slides(world)
}

/// The index of the piece at hand, under the logger's feet or in reach in front
/// of them: of those, the one nearest the middle of their feet, ties to the
/// first. None while they face a cow they could lead, which has `a` first.
pub fn piece_at_hand(world: &World) -> Option<usize> {
    if cow::faced(world) {
        return None;
    }
    let body = world.player.body.rect();
    let near = felling::reach(&world.player);
    let feet = body.center();
    let mut best: Option<(f32, usize)> = None;
    for (index, trunk) in world.trunks.iter().enumerate() {
        let rect = trunk.rect(&world.map);
        if !rect.overlaps(body) && !rect.overlaps(near) {
            continue;
        }
        let nearest = vec2(
            feet.x.clamp(rect.x, rect.right()),
            feet.y.clamp(rect.y, rect.bottom()),
        );
        let off = (nearest - feet).length();
        if best.is_none_or(|(least, _)| off < least) {
            best = Some((off, index));
        }
    }
    best.map(|(_, index)| index)
}

/// One step with empty hands, after felling has had it: a fresh press of `a`
/// at a piece, with no tree in reach and no swing under way, starts a press;
/// held to `lift_steps` it lifts the piece, and let go sooner it opens cut mode.
/// Returns whether the logger stands still this step.
pub fn step(world: &mut World, input: &Input, events: &mut Vec<Event>) -> bool {
    let tuning = world.tuning.haul.clone();
    if let Some(steps) = world.press {
        if !input.a {
            world.press = None;
            if steps < tuning.lift_steps && !bucking::open(world) {
                // A giant's log refuses the axe and the saw (D87).
                if let Some(trunk) = piece_at_hand(world).map(|index| &world.trunks[index])
                    && wood::too_big(trunk)
                {
                    events.push(Event::GiantRefused { id: trunk.id, why: giants::Refusal::Shed });
                }
            }
            return true;
        }
        let steps = steps.saturating_add(1);
        world.press = Some(steps);
        if steps == tuning.lift_steps
            && let Some(index) = piece_at_hand(world)
        {
            lift(world, index, events);
        }
        return true;
    }
    if world.player.chop.is_some() || !input.newly_pressed(&world.prev_input).a {
        return false;
    }
    if felling::target(&world.player, &world.map, &world.trees).is_some() {
        return false;
    }
    if piece_at_hand(world).is_none() {
        return false;
    }
    world.press = Some(1);
    world.player.walk = 0;
    world.player.idle = 0;
    true
}

/// Lifts the piece at `index` onto the logger. One over the limit goes onto the
/// sled of a cow they lead, if it is empty (D27), and otherwise stays down.
pub fn lift(world: &mut World, index: usize, events: &mut Vec<Event>) {
    let tuning = &world.tuning.haul;
    let trunk = &world.trunks[index];
    // Nothing but the jinker moves a giant's log (D87).
    if wood::too_big(trunk) {
        events.push(Event::GiantRefused { id: trunk.id, why: giants::Refusal::Jinker });
        return;
    }
    let kg = tuning.kg(trunk.species, trunk.half_meters);
    if kg > tuning.limit_kg {
        if !cow::can_load(world) {
            events.push(Event::LiftRefused { trunk: trunk.id, kg });
            return;
        }
        let trunk = world.trunks.remove(index);
        events.push(Event::Loaded { trunk: trunk.id, kg });
        if let Some(cow) = world.cow.as_mut() {
            cow.load = Some(Piece::of(&trunk));
        }
        world.press = None;
        return;
    }
    let trunk = world.trunks.remove(index);
    events.push(Event::Lifted { trunk: trunk.id, kg });
    world.carry = Some(Piece::of(&trunk));
    world.press = None;
}

/// One step with full hands: a fresh `a` in the drop zone delivers the piece
/// or puts the goods back on the shelf, `a` at the truck loads them onto its
/// bed, `a` at a gate opens or shuts it (D120), `a` at a decoration of the good
/// carried adds it to the armful, and a
/// fresh `b` puts the piece down, or sets a good down (D70). The logger walks
/// on either way.
pub fn step_loaded(world: &mut World, input: &Input, events: &mut Vec<Event>) {
    let pressed = input.newly_pressed(&world.prev_input);
    if pressed.a && warehouse::in_zone(world) {
        warehouse::deliver(world, events);
    } else if pressed.a && crate::station::in_zone(world) && world.carry.is_some() {
        crate::station::load_piece(world, events);
    } else if pressed.a && crate::station::fuels_from_arms(world) {
        crate::station::fuel_from_arms(world, events);
    } else if pressed.a && crate::mill::in_zone(world) && world.carry.is_some() {
        crate::mill::load_piece(world, events);
    } else if pressed.a && crate::cabin::in_zone(world) && world.carry.is_some() {
        crate::cabin::load_piece(world, events);
    } else if pressed.a && crate::kiln::in_zone(world) && world.carry.is_some() {
        crate::kiln::load_piece(world, events);
    } else if pressed.a && truck::can_load(world) {
        truck::load(world, events);
    } else if pressed.a
        && let Some(gate) = crate::gate::at_hand(world)
    {
        // Its hands full, the logger still opens and shuts a gate (D120).
        crate::gate::toggle(world, gate, events);
    } else if pressed.a && crate::decor::can_add(world) {
        if let Some(index) = crate::decor::faced_any(world) {
            crate::decor::pick_up(world, index, events);
        }
    } else if pressed.b {
        match world.arms {
            Some(_) => crate::decor::put_down(world, events),
            None => put_down(world, events),
        }
    }
}

/// The piece `b` would put down: the one carried, or else the log on the sled
/// of a cow being led.
pub fn put_piece(world: &World) -> Option<&Piece> {
    world.carry.as_ref().or_else(|| cow::led_load(world))
}

/// Where that piece would lie, put down now: from the edge of the cell under
/// the middle of the logger's feet, the way they face.
pub fn put_spot(world: &World) -> Option<Trunk> {
    let piece = put_piece(world)?;
    let base = world.map.cell_at(world.player.body.rect().center())?;
    Some(piece.lying(base, world.player.facing))
}

/// What keeps the piece carried from lying at `put_spot`, if anything: what
/// would block a fall there, but for the logger, who walks over it, and the
/// truck and its trailer (D39, D67), the tractor and its trailer (D56, D58).
pub fn put_blocker(world: &World, trunk: &Trunk) -> Option<Blocker> {
    // A giant's log lies `girth` cells wide, each cell of its line as many times.
    let count = wood::span_cell_count(&world.map, trunk.toward, trunk.offset, trunk.half_meters) * trunk.girth.max(1);
    let cells = trunk.cells(&world.map);
    (felling::blocker(&world.map, &cells, count, &world.trunks, None))
        .or_else(|| truck::in_the_way(world, &cells).map(|cell| Blocker::Truck { cell }))
        .or_else(|| crate::truck_trailer::in_the_way(world, &cells).map(|cell| Blocker::Truck { cell }))
        .or_else(|| crate::tractor::in_the_way(world, &cells).map(|cell| Blocker::Tractor { cell }))
        .or_else(|| crate::trailer::in_the_way(world, &cells).map(|cell| Blocker::Trailer { cell }))
        .or_else(|| crate::jinker::in_the_way(world, &cells).map(|cell| Blocker::Trailer { cell }))
        .or_else(|| crate::mower::in_the_way(world, &cells).map(|cell| Blocker::Tractor { cell }))
        // Nothing more goes into a lot roped off for a building (D100).
        .or_else(|| cells.iter().copied().find(|&cell| crate::roped::on_cell(world, cell)).map(|cell| Blocker::Solid { cell }))
        // Nor into the saw shed's cradle, kept for the giant the jinker lays in.
        .or_else(|| cells.iter().copied().find(|&cell| crate::shed::on_cradle(world, cell)).map(|cell| Blocker::Solid { cell }))
}

/// Puts the piece carried, or else the sled's log, down at `put_spot`, or
/// refuses where it is blocked.
pub fn put_down(world: &mut World, events: &mut Vec<Event>) {
    let Some(trunk) = put_spot(world) else { return };
    if put_blocker(world, &trunk).is_some() {
        events.push(Event::PutDownRefused { trunk: trunk.id });
        return;
    }
    events.push(Event::PutDown { trunk: trunk.id });
    world.trunks.push(trunk);
    if world.carry.take().is_none()
        && let Some(cow) = world.cow.as_mut()
    {
        cow.load = None;
    }
}

/// The piece carried, in the logger's arms, lying across them the way they face
/// (along x facing up or down). Facing up it is in front of them, so it is drawn
/// before them; otherwise after. `before` says which of the two calls this is.
pub fn draw_load(world: &World, before: bool, d: &mut DrawList) {
    if before != (world.player.facing == Facing::Up) {
        return;
    }
    // It goes down and up with the body in the walk, and comes up off the ground
    // when it is picked up (D112).
    let drop = crate::player::drop(&world.player, &world.tuning) + crate::fx::lift(world);
    let feet = world.player.feet() + vec2(0.0, drop);
    if let Some(arms) = world.arms {
        draw_armful(arms, feet - vec2(0.0, LOAD_HEIGHT - 4.0), LOAD_TAG, d);
    }
    let Some(piece) = &world.carry else { return };
    let long = (piece.half_meters * wood::PX_PER_M / 2) as f32;
    let middle = feet - vec2(0.0, LOAD_HEIGHT);
    let toward = if world.player.facing == Facing::Left { Facing::Left } else { Facing::Right };
    let butt = match toward {
        Facing::Left => middle + vec2(long / 2.0, 0.0),
        _ => middle - vec2(long / 2.0, 0.0),
    };
    wood::draw_log(&Look::of(piece), butt, toward, (LOAD_TAG, piece.id), d);
    // Their hands round it, from in front.
    if !before && long >= 8.0 {
        for side in [-4.0, 2.0] {
            d.rect(Rect::new(middle.x + side, middle.y, 2.0, 2.0), HAND).tag(LOAD_TAG, piece.id);
        }
    }
}

/// The logger's hands, their skin.
const HAND: Color = Color::hex(0xd99a73);

/// An armful of goods, each a frame of `ware`, or of the garden's own sprite
/// (D90), a little above the last, the first's foot at `foot`, tagged `tag` by
/// the good's frame, a garden good's past `GARDEN_TAGS`.
pub fn draw_armful(arms: Armful, foot: Vec2, tag: &'static str, d: &mut DrawList) {
    let id = arms.good.frame() + if arms.good.garden() { GARDEN_TAGS } else { 0 };
    // Paths stack thin, so a pack of eight stays in the arms' reach.
    let step = if crate::garden::flat(arms.good) { ARMFUL_STEP / 2.0 } else { ARMFUL_STEP };
    for k in 0..arms.count {
        d.sprite(arms.good.ware(), foot - vec2(0.0, step * k as f32))
            .frame(arms.good.frame())
            .tag(tag, id);
    }
}

/// Where the garden's goods' tags in an armful start, past the workshop's.
pub const GARDEN_TAGS: u32 = 100;

/// The ghost of where the piece carried would lie put down, on the ground: its
/// box a shade lighter, as a felling's ghost. Drawn under the figures.
pub fn draw_ground(world: &World, d: &mut DrawList) {
    let Some(trunk) = put_spot(world) else { return };
    d.rect(trunk.rect(&world.map), Color::WHITE)
        .blend(Blend::Lighter)
        .tag(PUT_TAG, trunk.id);
}

/// That ghost's outline, cream, or barn red where it is blocked: over the
/// figures.
pub fn draw(world: &World, d: &mut DrawList) {
    let Some(trunk) = put_spot(world) else { return };
    let color = if put_blocker(world, &trunk).is_some() { BLOCKED_COLOR } else { CLEAR_COLOR };
    crate::marks::ghost(world, trunk.rect(&world.map), color, None, (PUT_TAG, trunk.id), d);
}

/// A press of `a` only with empty hands and cut mode shut; nothing carried
/// over the limit; no swing with full hands; and every piece, lying, carried or
/// in stock or on the sled, has an id of its own.
pub fn check(world: &World) -> Result<(), String> {
    if world.carry.is_some() && world.arms.is_some() {
        return Err("a piece and goods in the arms at once".to_string());
    }
    if let Some(arms) = world.arms
        && (arms.count == 0 || arms.count > arms.good.armful())
    {
        return Err(format!("{} of {:?} in the arms, an armful being {}", arms.count, arms.good, arms.good.armful()));
    }
    if world.press.is_some() && (hands_full(world) || world.cut.is_some()) {
        return Err("a press of `a` at a piece with full hands or in cut mode".to_string());
    }
    if let Some(piece) = &world.carry {
        let tuning = &world.tuning.haul;
        let kg = tuning.kg(piece.species, piece.half_meters);
        if kg > tuning.limit_kg {
            return Err(format!("carrying piece {}, {kg} kg, over the limit", piece.id));
        }
        if world.player.chop.is_some() || world.cut.is_some() {
            return Err(format!("chopping or cutting while carrying piece {}", piece.id));
        }
    }
    let mut ids: Vec<u32> = world.trunks.iter().map(|trunk| trunk.id).collect();
    ids.extend(world.carry.iter().map(|piece| piece.id));
    ids.extend(world.stock.iter().map(|piece| piece.id));
    ids.extend(world.cow.iter().filter_map(|cow| cow.load.as_ref()).map(|piece| piece.id));
    ids.extend(world.truck.iter().flat_map(|truck| truck.load.iter()).map(|piece| piece.id));
    ids.extend(world.trailer.iter().flat_map(|trailer| trailer.load.iter()).map(|piece| piece.id));
    ids.extend(world.jinker.iter().filter_map(|jinker| jinker.log.as_ref()).map(|log| log.id));
    ids.extend(crate::shed::in_cradle(world).map(|log| log.id));
    ids.extend(world.tractor.iter().filter_map(|tractor| tractor.jaws.as_ref()).map(|piece| piece.id));
    ids.extend(world.station.iter().flat_map(|station| station.car.iter()).map(|piece| piece.id));
    ids.extend(world.rail.train.iter().flat_map(|train| train.cargo.iter()).map(|piece| piece.id));
    ids.sort_unstable();
    if let Some(pair) = ids.windows(2).find(|pair| pair[0] == pair[1]) {
        return Err(format!("two pieces have the id {}", pair[0]));
    }
    Ok(())
}
