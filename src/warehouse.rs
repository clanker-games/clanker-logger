//! The warehouse's stock and its drop zone (D5, D24). The drop zone is a patch of
//! the yard right below the door, outlined on the ground. Carrying a piece in it,
//! `a` puts the piece into stock, which holds up to its `capacity`, the tuning's
//! and what the shop's bigger warehouse adds, in pieces of any length; a full
//! warehouse refuses it. The stock shows as a woodpile beside the warehouse, in
//! stacks of `PILE_ROWS`. With empty hands, `a` in the zone opens the menu
//! (`menu`), where orders take the stock.
//!
//! The workshop's goods are kept on a shelf inside (D59), `goods`, apart from
//! the wood. The menu's Stock tab takes what is kept out again (`take`): a
//! piece or an armful into the logger's arms, or, with the truck standing at
//! the door, its box over the drop zone, a load onto its bed. An armful
//! brought back goes back on the shelf with `a` in the zone. A log too heavy
//! to lift comes out (D75) onto what stands at the door, the first of the
//! truck, the tractor's grapple with its jaws empty, the trailer with room and
//! the sled of the cow led, or else onto the ground outside, lying south from
//! a row below the zone, the nearest spot to the door's middle that is clear
//! (`out_to`, `Out`).

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::wood::{self, Look};
use crate::{Armful, Event, Facing, Good, Item, Piece, Species, World, haul, shop};

/// The tags of the drop zone's outline and of each piece of the woodpile, by
/// the piece's id.
pub const ZONE_TAG: &str = "drop_zone";
pub const PILE_TAG: &str = "stock";

/// The tags of the warehouse's sprite and of its shadow.
pub const WAREHOUSE_TAG: &str = "warehouse";
pub const WAREHOUSE_SHADOW_TAG: &str = "warehouse_shadow";

/// How far down and right of the warehouse its shadow, its own sprite drawn
/// darker, falls (D20).
pub const WAREHOUSE_SHADOW: Vec2 = vec2(4.0, 3.0);

/// The drop zone in cells from the warehouse's spawn, its footprint's
/// bottom-left cell: right below the door, 4 cells wide and 2 deep.
pub const ZONE_CELLS: (u32, u32, u32, u32) = (1, 1, 4, 2);

/// How far round the drop zone a vehicle stands at the door for a log too
/// heavy to lift (D75), in pixels.
pub const DOOR_ROOM: f32 = 8.0;

/// How many columns either side of the drop zone a log too heavy to lift may
/// be set out on the ground (D75).
pub const OUTSIDE_SPREAD: u32 = 6;

/// The zone's outline, the yellow of a painted line.
pub const ZONE_COLOR: Color = Color::hex(0xe8b83f);

/// Pieces in a stack of the woodpile, how far above each other they lie, and
/// where the first stack's bottom piece's butt is from the warehouse's base,
/// right of the building on the yard.
pub const PILE_ROWS: usize = 6;
pub const PILE_STEP: f32 = 4.0;
pub const PILE_AT: Vec2 = vec2(52.0, -4.0);
/// How far right of a stack the next one starts.
pub const PILE_GAP: f32 = 20.0;
/// Stacks east of the warehouse, short of the barn's lot; the stacks past them
/// go on its west side, behind the lean-to, up to `PILE_STACKS` in all (D68,
/// D69).
pub const PILE_EAST: usize = 3;
pub const PILE_STACKS: usize = 6;
/// The butt of the bottom piece of the first stack west of the warehouse,
/// from its base: above the lean-to's roof, which stands 28 px over the
/// warehouse's base on its west wall (D69), on the open ground behind it; the
/// next lies `PILE_GAP` further west.
pub const PILE_WEST_AT: Vec2 = vec2(-28.0, -32.0);

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WarehouseTuning {
    /// Pieces the stock holds, before the shop's bigger warehouse.
    pub capacity: u32,
}

/// Pieces the stock holds now.
pub fn capacity(world: &World) -> u32 {
    let shop = &world.tuning.shop;
    let adds = [
        (Item::Capacity, shop.capacity_add),
        (Item::Capacity2, shop.capacity_2_add),
        (Item::Capacity3, shop.capacity_3_add),
    ];
    let more: u32 = (adds.into_iter()).filter(|&(item, _)| shop::owned(world, item)).map(|(_, add)| add).sum();
    world.tuning.warehouse.capacity + more
}

/// Pieces the offcut rack holds (D69): none till it is bought.
pub fn rack_slots(world: &World) -> u32 {
    if shop::owned(world, Item::Rack) { world.tuning.workshop.rack } else { 0 }
}

/// Whether a piece this long is short enough for the offcut rack.
pub fn rackable(world: &World, half_meters: u32) -> bool {
    half_meters <= world.tuning.workshop.rack_half_meters
}

/// The pieces in the offcut rack: the first short pieces in stock, as many as
/// it holds. The rest of the stock is the woodpile.
pub fn racked(world: &World) -> Vec<&Piece> {
    let slots = rack_slots(world) as usize;
    (world.stock.iter()).filter(|piece| rackable(world, piece.half_meters)).take(slots).collect()
}

/// How many pieces lie on the woodpile, the stock but what is racked; its
/// `capacity` is what it holds.
pub fn piled(world: &World) -> u32 {
    world.stock.len() as u32 - racked(world).len() as u32
}

/// The room left in stock: in the offcut rack, for short pieces, and on the
/// woodpile, for any (D69). A short piece takes the rack's room first.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Room {
    pub rack: u32,
    pub pile: u32,
}

impl Room {
    /// Takes room for a piece this long, if there is any; returns whether
    /// there was.
    pub fn admit(&mut self, world: &World, half_meters: u32) -> bool {
        if self.rack > 0 && rackable(world, half_meters) {
            self.rack -= 1;
        } else if self.pile > 0 {
            self.pile -= 1;
        } else {
            return false;
        }
        true
    }
}

/// The room left in stock now.
pub fn room(world: &World) -> Room {
    Room {
        rack: rack_slots(world) - racked(world).len() as u32,
        pile: capacity(world).saturating_sub(piled(world)),
    }
}

/// Whether the stock takes a piece this long.
pub fn fits(world: &World, half_meters: u32) -> bool {
    room(world).admit(world, half_meters)
}

/// How many of `pieces` the stock would take, in order, each where it fits.
pub fn would_take(world: &World, pieces: &[Piece]) -> usize {
    let mut room = room(world);
    pieces.iter().filter(|piece| room.admit(world, piece.half_meters)).count()
}

/// Puts `pieces` into stock in order, each that fits; returns those that do
/// not, in order.
pub fn take_in(world: &mut World, pieces: Vec<Piece>) -> Vec<Piece> {
    let mut room = room(world);
    let (taken, left): (Vec<Piece>, Vec<Piece>) =
        pieces.into_iter().partition(|piece| room.admit(world, piece.half_meters));
    world.stock.extend(taken);
    left
}

/// The drop zone's box in the world.
pub fn drop_zone(map: &Map, warehouse: Cell) -> Rect {
    let (dc, dr, w, h) = ZONE_CELLS;
    let first = map.cell_rect(Cell::new(warehouse.col + dc, warehouse.row + dr));
    Rect::new(first.x, first.y, first.w * w as f32, first.h * h as f32)
}

/// Whether the middle of the logger's feet is in the drop zone.
pub fn in_zone(world: &World) -> bool {
    drop_zone(&world.map, world.warehouse).contains(world.player.body.rect().center())
}

/// Whether the truck stands at the door, the logger in it or not: its
/// footprint over the drop zone, at home.
pub fn truck_at_door(world: &World) -> bool {
    let zone = drop_zone(&world.map, world.warehouse);
    (world.truck.as_ref()).is_some_and(|truck| truck.errand.is_none() && truck.rect().overlaps(zone))
}

/// What the Stock tab takes out: a piece of a kind, or goods; or the
/// saplings, kept or in hand (D73).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stored {
    /// A piece of a species and length in half meters.
    Wood(Species, u32),
    /// Goods off the shelf.
    Goods(Good),
    /// The garden's goods (D90), kept apart from the shelf.
    Garden(Good),
    /// The saplings kept in the warehouse, all taken out into the hands.
    SaplingsKept,
    /// The saplings in the logger's hands, all put back into the warehouse.
    SaplingsInHand,
}

/// The Stock tab's rows: the wood by kind, then the goods by kind, then the
/// garden's goods (D90), then the saplings kept and in hand, each with how
/// many. From the truck's seat (D119) only the wood and the goods: the rest
/// never goes on it.
pub fn stored(world: &World) -> Vec<(Stored, u32)> {
    let wood = (crate::orders::kinds(&world.stock).into_iter())
        .map(|(species, half_meters, count)| (Stored::Wood(species, half_meters), count));
    let goods = (crate::workshop::kinds(&world.goods).into_iter()).map(|(good, count)| (Stored::Goods(good), count));
    let garden = (crate::garden::kinds(world).into_iter()).map(|(good, count)| (Stored::Garden(good), count));
    let saplings = [
        (Stored::SaplingsKept, world.saplings_kept),
        (Stored::SaplingsInHand, world.saplings),
    ]
    .into_iter()
    .filter(|&(_, count)| count > 0);
    let on_foot = !crate::menu::at_wheel(world);
    wood.chain(goods).chain(garden.chain(saplings).filter(|_| on_foot)).collect()
}

/// Puts the saplings in hand back into the warehouse, or takes those kept out
/// into the hands, all of them (D73).
pub fn move_saplings(world: &mut World, what: Stored, events: &mut Vec<Event>) {
    match what {
        Stored::SaplingsKept if world.saplings_kept > 0 => {
            let count = world.saplings_kept;
            world.saplings += count;
            world.saplings_kept = 0;
            events.push(Event::SaplingsTaken { count });
        }
        Stored::SaplingsInHand if world.saplings > 0 => {
            let count = world.saplings;
            world.saplings_kept += count;
            world.saplings = 0;
            events.push(Event::SaplingsStored { count });
        }
        _ => {}
    }
}

/// Why `what` would not come out now, if it would not.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum TakeRefusal {
    /// The piece weighs this much, over what the logger lifts; the truck at
    /// the door would take it.
    TooHeavy(u32),
    /// The truck at the door has no room on its bed.
    BedFull,
    /// A log too heavy to lift, with nothing at the door to take it and no
    /// room outside to set it out (D75).
    NoRoom,
}

/// Where taking something out of the warehouse puts it (D59, D75).
#[derive(Clone, Debug, PartialEq)]
pub enum Out {
    /// Into the logger's arms.
    Arms,
    /// Onto the bed of the truck at the door.
    Truck,
    /// A log too heavy to lift, in the jaws of the tractor's grapple at the door.
    Grapple,
    /// Onto the trailer at the door.
    Trailer,
    /// Onto the sled of the cow led.
    Sled,
    /// Onto the ground outside, lying there.
    Ground(wood::Trunk),
}

/// The box round the drop zone a vehicle at the door stands in.
fn door(world: &World) -> Rect {
    let zone = drop_zone(&world.map, world.warehouse);
    Rect::new(zone.x - DOOR_ROOM, zone.y - DOOR_ROOM, zone.w + 2.0 * DOOR_ROOM, zone.h + 2.0 * DOOR_ROOM)
}

/// Whether the tractor stands at the door, unridden, with its grapple's jaws
/// empty and reaching round the drop zone.
pub fn grapple_at_door(world: &World) -> bool {
    let Some(tractor) = &world.tractor else { return false };
    !crate::truck::riding(world)
        && tractor.jaws.is_none()
        && crate::grapple::end(tractor).is_some_and(|end| crate::grapple::reach(tractor, end).overlaps(door(world)))
}

/// Whether the trailer stands at the door with room on it, a part of it round
/// the drop zone.
pub fn trailer_at_door(world: &World) -> bool {
    let Some(trailer) = &world.trailer else { return false };
    let door = door(world);
    !crate::trailer::full(world) && trailer.parts(world.tuning.trailer.span).iter().any(|part| part.overlaps(door))
}

/// The piece the Stock tab takes out of a kind: the last of it to come in.
fn last_of(world: &World, species: Species, half_meters: u32) -> Option<usize> {
    (world.stock.iter()).rposition(|piece| piece.species == species && piece.half_meters == half_meters)
}

/// Where `piece`, too heavy to lift, would lie set out on the ground: south
/// from the row below the drop zone, a row clear of it, in the column
/// nearest the zone's middle that is clear, `OUTSIDE_SPREAD` either side at
/// most.
pub fn outside(world: &World, piece: &Piece) -> Option<wood::Trunk> {
    let (dc, dr, w, h) = ZONE_CELLS;
    let (left, row) = (world.warehouse.col + dc, world.warehouse.row + dr + h);
    let middle = 2 * left as i32 + w as i32 - 1;
    let mut cols: Vec<u32> = (left.saturating_sub(OUTSIDE_SPREAD)..left + w + OUTSIDE_SPREAD).collect();
    cols.sort_by_key(|&col| ((2 * col as i32 - middle).abs(), col));
    (cols.into_iter())
        .map(|col| piece.lying(Cell::new(col, row), Facing::Down))
        .find(|trunk| haul::put_blocker(world, trunk).is_none())
}

/// Where taking `what` out would put it now, or why it would be refused.
pub fn out_to(world: &World, what: Stored) -> Result<Out, TakeRefusal> {
    // The garden's goods (D90) are set down at home, never taken to town.
    if matches!(what, Stored::SaplingsKept | Stored::SaplingsInHand | Stored::Garden(_)) {
        return Ok(Out::Arms);
    }
    if truck_at_door(world) {
        return if crate::truck::full(world) { Err(TakeRefusal::BedFull) } else { Ok(Out::Truck) };
    }
    let Stored::Wood(species, half_meters) = what else { return Ok(Out::Arms) };
    let tuning = &world.tuning.haul;
    if tuning.kg(species, half_meters) <= tuning.limit_kg {
        return Ok(Out::Arms);
    }
    if grapple_at_door(world) {
        Ok(Out::Grapple)
    } else if trailer_at_door(world) {
        Ok(Out::Trailer)
    } else if crate::cow::can_load(world) {
        Ok(Out::Sled)
    } else {
        let piece = last_of(world, species, half_meters).map(|index| &world.stock[index]);
        piece.and_then(|piece| outside(world, piece)).map(Out::Ground).ok_or(TakeRefusal::NoRoom)
    }
}

/// Why taking `what` out would be refused, if it would.
pub fn take_refusal(world: &World, what: Stored) -> Option<TakeRefusal> {
    out_to(world, what).err()
}

/// Takes `what` out of the warehouse to where `out_to` says: into the
/// logger's arms, a piece or as many of the goods as an armful holds; onto the
/// truck's bed at the door; a log too heavy to lift onto the grapple, the
/// trailer or the sled at the door, or onto the ground outside (D75); or
/// refuses. The saplings move between the hands and the warehouse, the menu
/// staying open (D73). Returns whether it came out into the arms, which shuts
/// the menu.
pub fn take(world: &mut World, what: Stored, events: &mut Vec<Event>) -> bool {
    if matches!(what, Stored::SaplingsKept | Stored::SaplingsInHand) {
        move_saplings(world, what, events);
        return false;
    }
    let out = match out_to(world, what) {
        Ok(out) => out,
        Err(why) => {
            events.push(Event::TakeRefused { why });
            return false;
        }
    };
    let to_bed = out == Out::Truck;
    match what {
        Stored::Wood(species, half_meters) => {
            let Some(index) = last_of(world, species, half_meters) else { return false };
            let piece = world.stock.remove(index);
            events.push(Event::TookOut {
                piece: Some(piece.id),
                good: None,
                count: 1,
            });
            let kg = world.tuning.haul.kg(species, half_meters);
            put_out(world, piece, out.clone(), kg, events);
        }
        Stored::Goods(good) => {
            let have = world.goods.iter().filter(|&&held| held == good).count() as u32;
            let count = have.min(good.armful());
            if count == 0 {
                return false;
            }
            for _ in 0..count {
                if let Some(index) = world.goods.iter().rposition(|&held| held == good) {
                    world.goods.remove(index);
                }
            }
            events.push(Event::TookOut {
                piece: None,
                good: Some(good),
                count,
            });
            let armful = Armful { good, count };
            match (to_bed, world.truck.as_mut()) {
                (true, Some(truck)) => {
                    truck.goods.push(armful);
                    let load = crate::truck::loads(truck);
                    events.push(Event::GoodsLoaded { good, count, load });
                }
                _ => world.arms = Some(armful),
            }
        }
        Stored::Garden(good) => {
            let have = world.garden.iter().filter(|&&held| held == good).count() as u32;
            let count = have.min(good.armful());
            if count == 0 {
                return false;
            }
            for _ in 0..count {
                if let Some(index) = world.garden.iter().rposition(|&held| held == good) {
                    world.garden.remove(index);
                }
            }
            events.push(Event::TookOut {
                piece: None,
                good: Some(good),
                count,
            });
            world.arms = Some(Armful { good, count });
        }
        Stored::SaplingsKept | Stored::SaplingsInHand => return false,
    }
    out == Out::Arms
}

/// Puts `piece`, just taken out of stock, where `out` says.
fn put_out(world: &mut World, piece: Piece, out: Out, kg: u32, events: &mut Vec<Event>) {
    let id = piece.id;
    match out {
        Out::Arms => world.carry = Some(piece),
        Out::Truck => {
            let Some(truck) = world.truck.as_mut() else { return };
            truck.load.push(piece);
            let load = crate::truck::loads(truck);
            events.push(Event::TruckLoaded { piece: piece_id(truck), load });
        }
        Out::Grapple => {
            if let Some(tractor) = world.tractor.as_mut() {
                tractor.jaws = Some(piece);
            }
            events.push(Event::Grappled { piece: id });
        }
        Out::Trailer => {
            let Some(trailer) = world.trailer.as_mut() else { return };
            trailer.load.push(piece);
            let load = trailer.load.len() as u32;
            events.push(Event::Winched { piece: id, load });
        }
        Out::Sled => {
            if let Some(cow) = world.cow.as_mut() {
                cow.load = Some(piece);
            }
            events.push(Event::Loaded { trunk: id, kg });
        }
        Out::Ground(trunk) => {
            events.push(Event::PutDown { trunk: id });
            world.trunks.push(trunk);
        }
    }
}

/// The id of the last piece put on the truck's bed.
fn piece_id(truck: &crate::Truck) -> u32 {
    truck.load.last().map_or(0, |piece| piece.id)
}

/// Puts the armful in the logger's arms back on the shelf, as many as it has
/// room for, or refuses with the shelf full. The garden's goods (D90) go back
/// with the garden's, all of them.
pub fn shelve(world: &mut World, events: &mut Vec<Event>) {
    let Some(arms) = world.arms else { return };
    if arms.good.garden() {
        world.garden.extend(std::iter::repeat_n(arms.good, arms.count as usize));
        haul::drop_from_arms(world, arms.count);
        events.push(Event::Shelved {
            good: arms.good,
            count: arms.count,
            shelf: world.goods.len() as u32,
        });
        return;
    }
    let room = world.tuning.workshop.shelf.saturating_sub(world.goods.len() as u32);
    if room == 0 {
        events.push(Event::ShelfFull { good: arms.good });
        return;
    }
    let count = room.min(arms.count);
    world.goods.extend(std::iter::repeat_n(arms.good, count as usize));
    haul::drop_from_arms(world, count);
    events.push(Event::Shelved {
        good: arms.good,
        count,
        shelf: world.goods.len() as u32,
    });
}

/// Puts the piece carried, or else the log on the sled of a cow being led, into
/// stock, or refuses it when it has no room for it (`fits`); goods in the arms go back on
/// the shelf.
pub fn deliver(world: &mut World, events: &mut Vec<Event>) {
    if world.arms.is_some() {
        shelve(world, events);
        return;
    }
    let Some((id, half_meters)) = crate::haul::put_piece(world).map(|piece| (piece.id, piece.half_meters)) else {
        return;
    };
    if !fits(world, half_meters) {
        events.push(Event::StockFull { piece: id });
        return;
    }
    let carried = world.carry.take();
    let sled = if carried.is_some() { None } else { world.cow.as_mut().and_then(|cow| cow.load.take()) };
    let Some(piece) = carried.or(sled) else { return };
    events.push(Event::Delivered {
        piece: piece.id,
        stock: world.stock.len() as u32 + 1,
    });
    world.stock.push(piece);
}

/// The drop zone's outline on the ground, its top edge `ZONE_INSET` lower than
/// the zone's, clear of the warehouse's bottom rows, which are drawn over it.
pub fn draw_zone(world: &World, d: &mut DrawList) {
    let zone = drop_zone(&world.map, world.warehouse);
    let outline = Rect::new(zone.x, zone.y + ZONE_INSET, zone.w, zone.h - ZONE_INSET);
    crate::marks::zone(world, outline, (ZONE_TAG, 0), d);
}

/// How far below the zone's top its outline's top edge is drawn.
pub const ZONE_INSET: f32 = 3.0;

/// The warehouse's sprite, its origin at its base, and the workshop's lean-to
/// against it once owned (D53).
pub fn draw(world: &World, d: &mut DrawList) {
    d.sprite(crate::seasons::sprite_now(world, "warehouse"), world.warehouse_base()).tag(WAREHOUSE_TAG, 0);
    crate::clock::draw_panes(world, world.warehouse_base(), &crate::clock::WAREHOUSE_PANES, 21, d);
    crate::workshop::draw(world, d);
}

/// The warehouse's shadow: its own sprite, `WAREHOUSE_SHADOW` down and right,
/// drawn darker with the other shadows.
pub fn draw_shadow(world: &World, d: &mut DrawList) {
    d.sprite("warehouse", world.warehouse_base() + WAREHOUSE_SHADOW)
        .blend(Blend::Darker)
        .tag(WAREHOUSE_SHADOW_TAG, 0);
    crate::workshop::draw_shadow(world, d);
}

/// Pieces in a stack of the woodpile: `PILE_ROWS`, or more where the stock
/// holds more than `PILE_STACKS` of them (D68).
pub fn pile_rows(world: &World) -> usize {
    PILE_ROWS.max((capacity(world) as usize).div_ceil(PILE_STACKS))
}

/// Where the piece at `index` of the stock lies in the woodpile, its butt
/// from the warehouse's base: up the stacks east of the warehouse, then those
/// west of it.
pub fn pile_spot(world: &World, index: usize) -> Vec2 {
    let rows = pile_rows(world);
    let (stack, row) = (index / rows, (index % rows) as f32);
    let up = vec2(0.0, -row * PILE_STEP);
    if stack < PILE_EAST {
        PILE_AT + vec2(stack as f32 * PILE_GAP, 0.0) + up
    } else {
        PILE_WEST_AT - vec2((stack - PILE_EAST) as f32 * PILE_GAP, 0.0) + up
    }
}

/// The stock as a woodpile beside the warehouse, flat on the ground: each piece
/// lying across, butts to the left, stacked upward, at `pile_spot`.
pub fn draw_pile(world: &World, d: &mut DrawList) {
    let base = world.warehouse_base();
    let racked: Vec<u32> = racked(world).iter().map(|piece| piece.id).collect();
    let mut pile: Vec<&Piece> = world.stock.iter().filter(|piece| !racked.contains(&piece.id)).collect();
    // Each stack with its longest at the bottom, so it stands as one (D112).
    for stack in pile.chunks_mut(pile_rows(world)) {
        stack.sort_by(|a, b| b.half_meters.cmp(&a.half_meters).then(a.id.cmp(&b.id)));
    }
    for (index, piece) in pile.into_iter().enumerate() {
        let butt = base + pile_spot(world, index);
        wood::draw_log(&Look::of(piece), butt, Facing::Right, (PILE_TAG, piece.id), d);
    }
}

/// The woodpile holds no more than its capacity, besides what the offcut rack
/// holds.
pub fn check(world: &World) -> Result<(), String> {
    let (capacity, piled) = (capacity(world), piled(world));
    if piled > capacity {
        return Err(format!("{piled} pieces on the woodpile, over its {capacity}"));
    }
    Ok(())
}
