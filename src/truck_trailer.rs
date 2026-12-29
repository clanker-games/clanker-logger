//! The truck's small trailer (D67). The garage sells it once the truck is
//! owned; bought, it is hitched behind the truck for good, and the truck holds
//! `trailer_capacity` more loads, pieces or armfuls of goods: the loads past
//! the bed's `capacity` ride on it. There is no unhitching, and nothing is
//! loaded onto it apart from the truck: it is the truck's bed made longer.
//!
//! At home it follows the trail of the truck's middle, `trailer_gap` pixels
//! behind, colliding with nothing, as the tractor's trailer follows the
//! tractor's (D58). Its box is no wider or longer than the truck's whichever
//! way either faces, so on a point of the truck's path it is always on open
//! ground, and it never snags. It blocks a fall, a piece put down and a
//! sapling, and the train waits for it. Carrying a piece or goods, `a` at it
//! loads them onto the truck as `a` at the truck does.
//!
//! In town the truck keeps to the street (D59), so the trailer stands
//! `trailer_gap` straight behind it along the street, and is solid there as
//! the parked truck is: the logger and the townsfolk walk round it. Its loads
//! are the truck's, so a save keeps them with the truck's bed, and a load
//! hitches it behind the truck again.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::cow::Point;
use crate::trailer::{KEEP, edge, free_for, heading, way_for};
use crate::truck::{self, Bed, Size, Truck};
use crate::{Facing, Item, World, felling, shop, turns};

/// The tags of the trailer, its shadow, a load on it by the piece's id, and
/// the drawbar to the truck.
pub const TRUCK_TRAILER_TAG: &str = "truck_trailer";
pub const TRUCK_TRAILER_SHADOW_TAG: &str = "truck_trailer_shadow";
pub const TRUCK_TRAILER_LOAD_TAG: &str = "truck_trailer_load";
pub const HITCH_TAG: &str = "truck_hitch";

/// Its footprint, in whole pixels, running along x and along y: inside the
/// truck's whichever way it faced (its `ACROSS` and `ALONG` overlap in 12 by
/// 8), so its box on any point of the truck's path is on open ground.
pub const ACROSS: (i32, i32) = (12, 8);
pub const ALONG: (i32, i32) = (8, 8);
pub const SIZE: Size = Size { across: ACROSS, along: ALONG };

/// How far down and right its shadow, its own sprite drawn darker, falls: the
/// truck's.
pub const SHADOW: Vec2 = truck::SHADOW;

/// Its bed: 16 px long from the side, as the truck's, between its walls.
pub const TRAILER_BED: Bed = Bed {
    side: (-8.0, -3.0, 16.0),
    front: Rect::new(-5.0, -4.0, 10.0, 4.0),
    back: Rect::new(-5.0, -5.0, 10.0, 4.0),
    goods_from: -6.0,
    goods_step: 3.0,
    tag: TRUCK_TRAILER_LOAD_TAG,
};

/// The drawbar's color: steel, as the tractor's trailer's.
const DRAWBAR_COLOR: Color = Color::hex(0x45475a);

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TruckTrailer {
    /// The trail, oldest first: every point a place the truck's middle was,
    /// each a pixel from the last, ending at the truck's middle.
    pub trail: Vec<Point>,
    /// Its place on the trail, an index into it.
    pub place: usize,
    /// The way it runs, toward the truck.
    pub facing: Facing,
}

impl TruckTrailer {
    /// The trailer straight behind a truck with its middle at `at` facing
    /// `facing`, `gap` pixels back, as far back as that is open ground; where
    /// it is not, closer, or under the truck, to come out behind it as it
    /// drives.
    pub fn behind(map: &Map, at: Point, facing: Facing, gap: u32) -> TruckTrailer {
        let (dx, dy) = facing.delta();
        let mut trail: Vec<Point> = (0..=gap as i32)
            .map(|k| (at.0 - dx * k, at.1 - dy * k))
            .take_while(|&point| point == at || free_for(map, SIZE, point))
            .collect();
        trail.reverse();
        TruckTrailer { trail, place: 0, facing }
    }

    /// The point of the trail it stands on, its middle.
    pub fn at(&self) -> Point {
        self.trail[self.place.min(self.trail.len() - 1)]
    }

    /// Its middle.
    pub fn middle(&self) -> Vec2 {
        let (x, y) = self.at();
        vec2(x as f32, y as f32)
    }

    /// Its box on the ground.
    pub fn rect(&self) -> Rect {
        truck::footprint_of(SIZE, self.at(), self.facing)
    }

    /// The pixels of trail between it and the truck.
    pub fn rope(&self) -> usize {
        self.trail.len() - 1 - self.place
    }
}

/// Whether the truck's trailer has been bought.
pub fn owned(world: &World) -> bool {
    shop::owned(world, Item::TruckTrailer)
}

/// One step of the trailer, after the truck's: with the truck at home, the
/// trail grows to its middle and the trailer goes along it until it is `gap`
/// behind; a jump that is no drive, such as the trip home from town, starts
/// the trail again behind the truck. With the truck in town, or not owned,
/// there is none at home.
pub fn step(world: &mut World) {
    let truck = world.truck.as_ref().filter(|truck| truck.errand.is_none());
    let Some(truck) = truck.filter(|_| owned(world)) else {
        world.truck_trailer = None;
        return;
    };
    let (to, facing) = (truck.at, truck.facing);
    let gap = world.tuning.truck.trailer_gap;
    let trailer = world
        .truck_trailer
        .get_or_insert_with(|| TruckTrailer::behind(&world.map, to, facing, gap));
    let last = *trailer.trail.last().expect("a trail has a point");
    if to != last {
        match way_for(&world.map, SIZE, last, to) {
            Some(path) => trailer.trail.extend(path),
            None => *trailer = TruckTrailer::behind(&world.map, to, facing, gap),
        }
    }
    while trailer.rope() > gap as usize {
        trailer.place += 1;
    }
    trailer.facing = heading(&trailer.trail, trailer.place, trailer.facing);
    if trailer.place > KEEP {
        trailer.trail.drain(..trailer.place - KEEP);
        trailer.place = KEEP;
    }
}

/// Where the trailer stands in town, behind the truck along the street: its
/// middle and the way it faces.
pub fn in_town(world: &World) -> Option<(Point, Facing)> {
    if !owned(world) {
        return None;
    }
    let errand = crate::errand::errand(world)?;
    let (dx, dy) = errand.facing.delta();
    let gap = world.tuning.truck.trailer_gap as i32;
    Some(((errand.at.0 - dx * gap, errand.at.1 - dy * gap), errand.facing))
}

/// Its box in town, with the truck there.
pub fn town_rect(world: &World) -> Option<Rect> {
    in_town(world).map(|(at, facing)| truck::footprint_of(SIZE, at, facing))
}

/// Its box in town were the truck's middle at `at`, facing `facing`.
pub fn town_rect_at(world: &World, at: Point, facing: Facing) -> Option<Rect> {
    if !owned(world) {
        return None;
    }
    let (dx, dy) = facing.delta();
    let gap = world.tuning.truck.trailer_gap as i32;
    Some(truck::footprint_of(SIZE, (at.0 - dx * gap, at.1 - dy * gap), facing))
}

/// Whether the trailer at home stands within the logger's reach, on foot: its
/// box under their feet or in front of them.
pub fn at_hand(world: &World) -> bool {
    let Some(trailer) = &world.truck_trailer else { return false };
    let rect = trailer.rect();
    !truck::riding(world) && (rect.overlaps(world.player.body.rect()) || rect.overlaps(felling::reach(&world.player)))
}

/// The first of `cells` the trailer stands on at home: no tree falls and no
/// piece is put down there.
pub fn in_the_way(world: &World, cells: &[Cell]) -> Option<Cell> {
    let rect = world.truck_trailer.as_ref()?.rect();
    (cells.iter().copied()).find(|&cell| world.map.cell_rect(cell).overlaps(rect))
}

/// Whether `cell` is next to its box on any point of its trail still ahead of
/// it: no sapling goes there, which would stand where the trailer must pass.
pub fn near_cell(world: &World, cell: Cell) -> bool {
    passes(world, crate::trailer::beside(&world.map, cell))
}

/// Whether it still has to pass over `cell`, or stands on it (D120).
pub fn on_trail(world: &World, cell: Cell) -> bool {
    passes(world, world.map.cell_rect(cell))
}

/// Whether its box on any point of its trail still ahead of it is on `rect`.
fn passes(world: &World, rect: Rect) -> bool {
    let Some(trailer) = &world.truck_trailer else { return false };
    crate::trailer::crosses(&trailer.trail[trailer.place.min(trailer.trail.len() - 1)..], SIZE, rect)
}

/// The sprite it shows facing `facing`: from the side, flipped to face left,
/// from the front, or from behind.
pub fn sprite(facing: Facing) -> &'static str {
    match facing {
        Facing::Left | Facing::Right => "truck_trailer_side",
        Facing::Down => "truck_trailer_front",
        Facing::Up => "truck_trailer_back",
    }
}

/// The y of its foot, for the world's sort: the bottom of its box.
pub fn foot(trailer: &TruckTrailer) -> i32 {
    trailer.rect().bottom() as i32
}

/// Its shadow, with the others, its middle at `middle` facing `facing`.
pub fn draw_shadow_at(middle: Vec2, facing: Facing, truck: Vec2, d: &mut DrawList) {
    if let Some(corner) = turns::pulled(middle, truck) {
        turns::draw_shadow("truck_trailer_turn", 0, corner, middle + SHADOW, TRUCK_TRAILER_SHADOW_TAG, d);
        return;
    }
    let facing = turns::squared(middle, truck, facing);
    d.sprite(sprite(facing), middle + SHADOW)
        .flip_x(facing == Facing::Left)
        .blend(Blend::Darker)
        .tag(TRUCK_TRAILER_SHADOW_TAG, 0);
}

/// Its shadow at home.
pub fn draw_shadow(world: &World, d: &mut DrawList) {
    let Some(trailer) = &world.truck_trailer else { return };
    let truck = world.truck.as_ref().map_or(trailer.middle(), |truck| truck.middle());
    draw_shadow_at(trailer.middle(), trailer.facing, truck, d);
}

/// The drawbar from its front to the truck's back, low on the ground, from
/// its box `rect` facing `facing` to the truck's box `truck_rect` facing
/// `truck_facing`.
pub fn draw_hitch(rect: Rect, facing: Facing, truck_rect: Rect, truck_facing: Facing, d: &mut DrawList) {
    let front = edge(rect, facing, rect.center());
    let back = edge(truck_rect, truck_facing.back(), truck_rect.center());
    d.line(front, back, DRAWBAR_COLOR).tag(HITCH_TAG, 0);
}

/// What lies low on the ground at home: the drawbar.
pub fn draw_ground(world: &World, d: &mut DrawList) {
    let (Some(trailer), Some(truck)) = (&world.truck_trailer, &world.truck) else { return };
    draw_hitch(trailer.rect(), trailer.facing, truck.rect(), truck.facing, d);
}

/// The trailer among the figures, its middle at `middle` facing `facing`, and
/// the truck's loads past its bed's over it.
pub fn draw_at(world: &World, truck: &Truck, middle: Vec2, facing: Facing, truck_at: Vec2, d: &mut DrawList) {
    if let Some(corner) = turns::pulled(middle, truck_at) {
        let on = truck::on_trailer(world, truck);
        turns::draw("truck_trailer_turn", u32::from(!on.load.is_empty()), corner, middle, TRUCK_TRAILER_TAG, d);
        truck::draw_heap(&on, middle, vec2(0.0, 0.0), d);
        return;
    }
    let facing = turns::squared(middle, truck_at, facing);
    d.sprite(sprite(facing), middle)
        .flip_x(facing == Facing::Left)
        .tag(TRUCK_TRAILER_TAG, 0);
    crate::wheels::draw(crate::wheels::truck_trailer(facing), middle, facing, crate::wheels::TRUCK_TRAILER, d);
    let shown = Truck {
        facing,
        ..truck::on_trailer(world, truck)
    };
    truck::draw_bed(&shown, middle, &TRAILER_BED, d);
}

/// The trailer at home among the figures.
pub fn draw(world: &World, d: &mut DrawList) {
    let (Some(trailer), Some(truck)) = (&world.truck_trailer, &world.truck) else { return };
    draw_at(world, truck, trailer.middle(), trailer.facing, truck.middle(), d);
}

/// Its box, in the debug layer.
pub fn draw_debug(world: &World, d: &mut DrawList) {
    let Some(trailer) = &world.truck_trailer else { return };
    d.debug().rect_outline(trailer.rect(), Color::CYAN);
}

/// A trailer at home has been bought, with the truck at home; its trail ends
/// at the truck's middle, a pixel a point, and is open ground from it on.
pub fn check(world: &World) -> Result<(), String> {
    let Some(trailer) = &world.truck_trailer else { return Ok(()) };
    let Some(truck) = &world.truck else {
        return Err("a truck's trailer with no truck".to_string());
    };
    if !owned(world) {
        return Err("a truck's trailer that was never bought".to_string());
    }
    if truck.errand.is_some() {
        return Err("the truck's trailer at home with the truck in town".to_string());
    }
    if trailer.trail.is_empty() || trailer.place >= trailer.trail.len() {
        return Err(format!("the truck's trailer is at {} of a trail of {}", trailer.place, trailer.trail.len()));
    }
    let last = *trailer.trail.last().expect("the trail has a point");
    if last != truck.at {
        return Err(format!("the truck's trailer's trail ends at {last:?}, not at the truck's middle {:?}", truck.at));
    }
    if let Some(pair) = (trailer.trail.windows(2))
        .find(|pair| (pair[1].0 - pair[0].0).abs() > 1 || (pair[1].1 - pair[0].1).abs() > 1)
    {
        return Err(format!("the truck's trailer's trail jumps from {:?} to {:?}", pair[0], pair[1]));
    }
    if let Some(at) = trailer.trail[trailer.place..].iter().find(|&&at| !free_for(&world.map, SIZE, at)) {
        return Err(format!("the truck's trailer's trail crosses ({}, {}), where it does not fit", at.0, at.1));
    }
    Ok(())
}
