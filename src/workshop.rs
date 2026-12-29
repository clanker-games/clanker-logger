//! The woodworking shop (D53): a lean-to on the warehouse's west wall, bought
//! in the warehouse's own shop. Once it is owned the warehouse's menu has a
//! Make tab, a row for each good it makes, each from a few pieces of one
//! species and set lengths taken from the stock, mostly the short offcuts the
//! orders never ask for. The chair and the table are of maple and listed only
//! once maple has reached stock.
//!
//! Making is work (pillar 1): on a good's row, holding `a` works it, a stroke
//! of the best cutting tool owned at a time, `strokes` of them, so a better saw
//! makes it faster; let go, the work waits; another row, another tab or the
//! menu shut, it is lost. A fresh press with the stock short, or the shelf
//! full, is refused. The last stroke takes the pieces from stock and puts the
//! good on the warehouse's shelf (D59), which holds `shelf` goods. From there
//! the Stock tab takes them out: an armful in the logger's arms (`armful` of
//! the good, `haul`), or a load onto the truck's bed at the door. The general
//! store in town, `Store::Goods`, buys each at its pay, from the arms or from
//! the bed of the truck parked at its door.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::tools::{self, Job};
use crate::{Event, Item, Menu, Species, World, shop, warehouse};

/// The tags of the lean-to's sprite and its shadow.
pub const LEAN_TO_TAG: &str = "workshop";
pub const LEAN_TO_SHADOW_TAG: &str = "workshop_shadow";

/// The tags of the outline of the zone at the bench, of the offcut rack, and of
/// each piece's end in it, by the piece's id (D69).
pub const ZONE_TAG: &str = "workshop_zone";
pub const RACK_TAG: &str = "offcut_rack";
pub const RACK_END_TAG: &str = "offcut_end";

/// The lean-to's footprint against the warehouse's west wall (D69): its
/// bottom-left cell this many cells west of the warehouse's spawn, on its row,
/// and its size, 4 cells wide and 2 deep. Bought, its cells are building.
pub const LOT_WEST: u32 = 4;
pub const SIZE: (u32, u32) = (4, 2);

/// Where the lean-to's sprite goes from the warehouse's base: a pixel east of
/// its footprint, its last column on the warehouse's first, which is open, so
/// the two meet.
pub const LEAN_TO_AT: Vec2 = vec2(-31.0, 0.0);

/// The zone at the bench where `a` opens the workshop's menu (D69): its first
/// cell this many cells west of the warehouse's spawn and down from it, and its
/// size in cells, right below the lean-to's front.
pub const ZONE_CELLS: (u32, u32, u32, u32) = (3, 1, 2, 2);

/// Where the offcut rack's origin goes from the lean-to's, west of the bench,
/// and its slots: rows of ends `RACK_ACROSS` wide, `RACK_END` apart, from its
/// top-left inside its frame.
pub const RACK_AT: Vec2 = vec2(3.0, -1.0);
pub const RACK_ACROSS: usize = 4;
pub const RACK_END: f32 = 3.0;
pub const RACK_INSIDE: Vec2 = vec2(1.0, -11.0);

/// A good's work and pay.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Recipe {
    /// What the general store in town pays for it.
    pub pay: u32,
    /// Strokes of the best cutting tool it takes to make.
    pub strokes: u32,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WorkshopTuning {
    /// Goods the warehouse's shelf holds (D59).
    pub shelf: u32,
    /// Pieces the offcut rack holds (D69), and the longest it takes, in half
    /// meters.
    pub rack: u32,
    pub rack_half_meters: u32,
    /// Goods of each kind the general store buys a week (D98); charcoal and
    /// beams are bought without end.
    pub sell_a_week: u32,
    pub birdhouse: Recipe,
    pub stool: Recipe,
    pub posts: Recipe,
    /// A gate for a fence (D120).
    pub gate: Recipe,
    pub bench: Recipe,
    pub chair: Recipe,
    pub table: Recipe,
    /// The decorations for the homestead (D70).
    pub lamp: Recipe,
    pub planter: Recipe,
    pub picnic: Recipe,
    pub signpost: Recipe,
    pub mailbox: Recipe,
    /// A bag of charcoal (D86), made by the kilns: its pay alone counts.
    pub charcoal: Recipe,
    /// An oak beam (D87), made by the saw shed: its pay alone counts.
    pub beam: Recipe,
}

/// Something the workshop makes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Good {
    Birdhouse,
    Stool,
    Posts,
    Bench,
    Chair,
    Table,
    /// The decorations made for the homestead (D70): a lamp post, lit at
    /// night, a planter of flowers, a picnic table, a signpost and a mailbox.
    Lamp,
    Planter,
    Picnic,
    Signpost,
    Mailbox,
    /// A bag of charcoal (D86), burned in a kiln, never made at the bench.
    Charcoal,
    /// An oak beam (D87), cut in the saw shed, never made at the bench: too
    /// heavy to lift, the grapple takes it from the shed's rack to the truck's
    /// bed, a load of its own, and the general store buys it.
    Beam,
    /// The garden's goods (D90), bought in town and never made or sold:
    /// three kinds of path, walked on; three flowers; a shrub; a gnome; a
    /// bird bath; and a fountain. `garden.rs` has the rest.
    StonePath,
    BrickPath,
    GravelPath,
    Tulips,
    Daisies,
    Bluebells,
    Shrub,
    Gnome,
    BirdBath,
    Fountain,
    /// What draws the animals near (D101), bought at the farm and set down
    /// as the garden's goods are: a bird feeder, a salt lick and a corn
    /// trough.
    BirdFeeder,
    SaltLick,
    CornTrough,
    /// A gate for a fence of posts (D120), made at the bench.
    Gate,
}

impl Good {
    /// Every good, in the order the Make tab lists them.
    pub const ALL: [Good; 12] = [
        Good::Birdhouse,
        Good::Stool,
        Good::Posts,
        Good::Gate,
        Good::Bench,
        Good::Chair,
        Good::Table,
        Good::Lamp,
        Good::Planter,
        Good::Picnic,
        Good::Signpost,
        Good::Mailbox,
    ];

    /// Every good there is, in the order the stock and the store list them:
    /// the Make tab's, then charcoal and the oak beam.
    pub const EVERY: [Good; 14] = [
        Good::Birdhouse,
        Good::Stool,
        Good::Posts,
        Good::Gate,
        Good::Bench,
        Good::Chair,
        Good::Table,
        Good::Lamp,
        Good::Planter,
        Good::Picnic,
        Good::Signpost,
        Good::Mailbox,
        Good::Charcoal,
        Good::Beam,
    ];

    /// Its name in the menus.
    pub fn name(self) -> &'static str {
        match self {
            Good::Birdhouse => "Birdhouse",
            Good::Stool => "Stool",
            Good::Posts => "Fence posts",
            Good::Gate => "Gate",
            Good::Bench => "Bench",
            Good::Chair => "Chair",
            Good::Table => "Table",
            Good::Lamp => "Lamp post",
            Good::Planter => "Planter",
            Good::Picnic => "Picnic table",
            Good::Signpost => "Signpost",
            Good::Mailbox => "Mailbox",
            Good::Charcoal => "Charcoal bag",
            Good::Beam => "Oak beam",
            Good::StonePath => "Stone path",
            Good::BrickPath => "Brick path",
            Good::GravelPath => "Gravel path",
            Good::Tulips => "Tulips",
            Good::Daisies => "Daisies",
            Good::Bluebells => "Bluebells",
            Good::Shrub => "Shrub",
            Good::Gnome => "Garden gnome",
            Good::BirdBath => "Bird bath",
            Good::Fountain => "Fountain",
            Good::BirdFeeder => "Bird feeder",
            Good::SaltLick => "Salt lick",
            Good::CornTrough => "Corn trough",
        }
    }

    /// The wood it is made of.
    pub fn species(self) -> Species {
        match self {
            Good::Chair | Good::Table => Species::Maple,
            Good::Beam => Species::Oak,
            _ => Species::Pine,
        }
    }

    /// The pieces it takes: each a length in half meters and how many of it,
    /// longest first, no length twice.
    pub fn parts(self) -> &'static [(u32, u32)] {
        match self {
            Good::Birdhouse => &[(1, 1)],
            Good::Stool => &[(2, 1), (1, 1)],
            Good::Posts => &[(3, 2)],
            Good::Bench | Good::Gate => &[(4, 2)],
            Good::Chair => &[(2, 2)],
            Good::Table => &[(4, 2), (2, 1)],
            Good::Lamp => &[(4, 1), (1, 1)],
            Good::Planter => &[(2, 2)],
            Good::Picnic => &[(4, 3)],
            Good::Signpost => &[(3, 1), (1, 1)],
            Good::Mailbox => &[(2, 1), (1, 1)],
            _ => &[],
        }
    }

    /// How many the logger carries at once, an armful (D59): small goods
    /// stack, and chairs, benches and tables go one at a time.
    pub fn armful(self) -> u32 {
        match self {
            Good::Birdhouse | Good::Posts => 3,
            Good::Stool | Good::Signpost | Good::Mailbox | Good::Charcoal => 2,
            Good::Gate | Good::Bench | Good::Chair | Good::Table | Good::Lamp | Good::Planter | Good::Picnic | Good::Beam => 1,
            garden => crate::garden::armful(garden),
        }
    }

    /// Whether it may be set down on the homestead (D70): all but charcoal
    /// (D86) and the oak beam (D87).
    pub fn decor(self) -> bool {
        !matches!(self, Good::Charcoal | Good::Beam)
    }

    /// Whether it is too heavy to lift (D87): the oak beam, which the grapple
    /// moves and never the arms.
    pub fn heavy(self) -> bool {
        self == Good::Beam
    }

    /// The cells it takes set down on the homestead (D70), across and down.
    pub fn size(self) -> (u32, u32) {
        match self {
            Good::Bench | Good::Table | Good::Planter | Good::CornTrough | Good::Gate => (2, 1),
            Good::Picnic => (3, 2),
            Good::Fountain => (2, 2),
            Good::Tulips | Good::Daisies | Good::Bluebells => (2, 1),
            _ => (1, 1),
        }
    }

    /// How many sit on it at once, side by side; 0 for what is not a seat.
    pub fn seats(self) -> u32 {
        match self {
            Good::Stool | Good::Chair => 1,
            Good::Bench => 2,
            Good::Picnic => 3,
            _ => 0,
        }
    }

    /// Its frame of the sprite `ware`, drawn in the arms and on the truck's bed.
    pub fn frame(self) -> u32 {
        match crate::garden::GOODS.iter().position(|&good| good == self) {
            Some(index) => index as u32,
            None => Good::EVERY.iter().position(|&good| good == self).unwrap_or(0) as u32,
        }
    }

    /// The sprite its `frame` is of, drawn in the arms: `ware`, or for the
    /// garden's goods (D90) `garden_ware`.
    pub fn ware(self) -> &'static str {
        match self.garden() {
            true => crate::garden::WARE,
            false => "ware",
        }
    }

    /// Whether it is one of the garden's goods (D90): bought in town, kept in
    /// the warehouse apart from the shelf, never made or sold.
    pub fn garden(self) -> bool {
        crate::garden::GOODS.contains(&self)
    }

    /// Its name for `count` of it: "Stool", "2 Stools", "3 Fence posts".
    pub fn count_name(self, count: u32) -> String {
        let name = self.name();
        let plural = match () {
            _ if count == 1 || name.ends_with('s') => "",
            _ if name.ends_with("ch") => "es",
            _ => "s",
        };
        match count {
            1 => name.to_string(),
            _ => format!("{count} {name}{plural}"),
        }
    }

    /// Its work and pay.
    pub fn recipe(self, tuning: &WorkshopTuning) -> Recipe {
        match self {
            Good::Birdhouse => tuning.birdhouse,
            Good::Stool => tuning.stool,
            Good::Posts => tuning.posts,
            Good::Gate => tuning.gate,
            Good::Bench => tuning.bench,
            Good::Chair => tuning.chair,
            Good::Table => tuning.table,
            Good::Lamp => tuning.lamp,
            Good::Planter => tuning.planter,
            Good::Picnic => tuning.picnic,
            Good::Signpost => tuning.signpost,
            Good::Mailbox => tuning.mailbox,
            Good::Charcoal => tuning.charcoal,
            Good::Beam => tuning.beam,
            // Never sold (D90).
            _ => Recipe { pay: 0, strokes: 0 },
        }
    }

    /// What it takes, as the Make tab's foot says it: "2 maple 2 m, 1 maple 1 m".
    pub fn takes(self) -> String {
        let species = self.species().name();
        (self.parts().iter())
            .map(|&(half, count)| format!("{count} {species} {} m", crate::bucking::meters_text(half)))
            .collect::<Vec<_>>()
            .join(", ")
    }
}

/// Why a good was not made.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Refusal {
    /// The stock is this many pieces short of what it takes.
    Short(u32),
    /// The shelf holds all it can.
    ShelfFull,
}

/// Whether the workshop is the logger's.
pub fn owned(world: &World) -> bool {
    shop::owned(world, Item::Workshop)
}

/// The goods the Make tab lists: the pine ones, and the maple ones once maple
/// has reached stock (D47).
pub fn on_offer(world: &World) -> Vec<Good> {
    (Good::ALL.into_iter())
        .filter(|good| good.species() == Species::Pine || world.known.contains(&good.species()))
        .collect()
}

/// How many pieces the stock is short of what `good` takes.
pub fn short(world: &World, good: Good) -> u32 {
    let species = good.species();
    (good.parts().iter())
        .map(|&(half, count)| {
            let have = (world.stock.iter())
                .filter(|piece| piece.species == species && piece.half_meters == half)
                .count() as u32;
            count.saturating_sub(have)
        })
        .sum()
}

/// Whether the shelf holds all it can.
pub fn shelf_full(world: &World) -> bool {
    world.goods.len() as u32 >= world.tuning.workshop.shelf
}

/// Why `good` cannot be made now, if it cannot.
pub fn refusal(world: &World, good: Good) -> Option<Refusal> {
    if shelf_full(world) {
        return Some(Refusal::ShelfFull);
    }
    match short(world, good) {
        0 => None,
        short => Some(Refusal::Short(short)),
    }
}

/// Steps of holding `a` it takes to make `good` with the best cutting tool
/// owned.
pub fn work_steps(world: &World, good: Good) -> u32 {
    let stroke = world.tuning.tools.stroke(tools::best(world, Job::Cut), Job::Cut);
    good.recipe(&world.tuning.workshop).strokes.max(1) * stroke.steps.max(1)
}

/// The good on the Make tab's row picked, with the menu open there.
pub fn picked(world: &World) -> Option<Good> {
    let menu = world.menu?;
    (menu.tab == crate::Tab::Make).then(|| on_offer(world).get(menu.row as usize).copied())?
}

/// How far the good picked is made, from 0 to 1; None with no work on it.
pub fn progress(world: &World) -> Option<f32> {
    let menu = world.menu?;
    let good = picked(world)?;
    (menu.work > 0).then(|| menu.work as f32 / work_steps(world, good) as f32)
}

/// One step of the Make tab, with `a` held or freshly pressed on the row
/// picked: a fresh press that cannot make is refused, and `a` held where it
/// can works the good a step, a stroke of the tool heard on its strike, and
/// makes it on the last.
pub fn work(world: &mut World, menu: &mut Menu, held: bool, fresh: bool, events: &mut Vec<Event>) {
    let Some(&good) = on_offer(world).get(menu.row as usize) else { return };
    if let Some(why) = refusal(world, good) {
        if fresh {
            events.push(Event::MakeRefused { good, why });
        }
        menu.work = 0;
        return;
    }
    if !held {
        return;
    }
    let tool = tools::best(world, Job::Cut);
    let stroke = world.tuning.tools.stroke(tool, Job::Cut);
    menu.work += 1;
    let steps = stroke.steps.max(1);
    if (menu.work - 1) % steps + 1 == stroke.strike {
        events.push(Event::Worked {
            good,
            strokes: menu.work.div_ceil(steps),
            tool,
        });
    }
    if menu.work >= work_steps(world, good) {
        menu.work = 0;
        make(world, good);
        events.push(Event::Made {
            good,
            shelf: world.goods.len() as u32,
        });
    }
}

/// Takes what `good` takes from the stock, the first such pieces, and puts it
/// on the shelf.
pub fn make(world: &mut World, good: Good) {
    let species = good.species();
    for &(half, count) in good.parts() {
        let mut left = count;
        world.stock.retain(|piece| {
            let take = left > 0 && piece.species == species && piece.half_meters == half;
            left -= u32::from(take);
            !take
        });
    }
    world.goods.push(good);
}

/// Goods by kind: each good among `goods`, in the Make tab's order, with how
/// many.
pub fn kinds(goods: &[Good]) -> Vec<(Good, u32)> {
    (Good::EVERY.into_iter())
        .map(|good| (good, goods.iter().filter(|&&had| had == good).count() as u32))
        .filter(|&(_, count)| count > 0)
        .collect()
}

/// What the general store pays for one `good`: its pay, and on market day
/// half again (D57), rounded down.
pub fn price(world: &World, good: Good) -> u32 {
    let pay = good.recipe(&world.tuning.workshop).pay;
    match crate::quests::market_day(world) {
        true => pay * 3 / 2,
        false => pay,
    }
}

/// The goods the general store can buy now (D59): those in the logger's arms,
/// then those on the bed of the truck parked at its door.
pub fn sellable(world: &World) -> Vec<Good> {
    // The garden's goods (D90) are never sold.
    let arms = world.arms.iter().filter(|arms| !arms.good.garden());
    let mut goods: Vec<Good> = arms.flat_map(|arms| vec![arms.good; arms.count as usize]).collect();
    if let Some(bed) = crate::errand::bed_at(world, crate::Store::Goods) {
        goods.extend(bed.iter().flat_map(|load| vec![load.good; load.count as usize]));
    }
    goods
}

/// The goods of each kind the general store has bought this week (D98), each
/// kind's week begun by its first sale and over `shop::WEEK` mornings later,
/// as the farm's shelf of seeds.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Sales {
    pub sold: Vec<(Good, crate::shop::Shelf)>,
}

/// Whether the general store buys only `sell_a_week` of `good` a week
/// (D98): every workshop good, but not charcoal or beams.
pub fn weekly(good: Good) -> bool {
    !matches!(good, Good::Charcoal | Good::Beam) && !good.garden()
}

/// This week's sales of `good` at the general store.
pub fn sold(world: &World, good: Good) -> crate::shop::Shelf {
    (world.sales.sold.iter())
        .find(|&&(kind, _)| kind == good)
        .map_or_else(Default::default, |&(_, shelf)| shelf)
}

/// How many more of `good` the general store buys this week, if it buys only
/// a few a week (D98).
pub fn left_to_sell(world: &World, good: Good) -> Option<u32> {
    weekly(good).then(|| world.tuning.workshop.sell_a_week.saturating_sub(sold(world, good).bought))
}

/// The morning's new week for each good whose week is out (D98).
pub fn morning(world: &mut World) {
    let day = world.clock.day;
    world.sales.sold.retain(|&(_, shelf)| shelf.refill == 0 || day < shelf.refill);
}

/// Sells one `good` at the general store, for its `price`: from the arms, or
/// else from the bed of the truck at its door, the last load of it first.
/// Refused once the store has bought its week's of it (D98). Returns whether
/// one was sold.
pub fn sell(world: &mut World, good: Good, events: &mut Vec<Event>) -> bool {
    if left_to_sell(world, good) == Some(0) {
        let refill = sold(world, good).refill;
        events.push(Event::SaleRefused { good, refill });
        return false;
    }
    let from_arms = world.arms.is_some_and(|arms| arms.good == good);
    if from_arms {
        crate::haul::drop_from_arms(world, 1);
    } else if !crate::errand::take_from_bed(world, crate::Store::Goods, good, 1) {
        return false;
    }
    if weekly(good) {
        let day = world.clock.day;
        let at = match world.sales.sold.iter().position(|&(kind, _)| kind == good) {
            Some(at) => at,
            None => {
                world.sales.sold.push((good, crate::shop::Shelf { bought: 0, refill: day + crate::shop::WEEK }));
                world.sales.sold.len() - 1
            }
        };
        world.sales.sold[at].1.bought += 1;
    }
    let pay = price(world, good);
    world.money = world.money.saturating_add(pay);
    events.push(Event::GoodSold {
        good,
        pay,
        money: world.money,
    });
    true
}

/// The lean-to's base in the world, where its sprite's origin goes.
pub fn base(world: &World) -> Vec2 {
    world.warehouse_base() + LEAN_TO_AT
}

/// The lean-to's cells, in reading order.
pub fn cells(world: &World) -> Vec<Cell> {
    let corner = Cell::new(world.warehouse.col - LOT_WEST, world.warehouse.row);
    let (w, h) = SIZE;
    let top = corner.row + 1 - h;
    (top..=corner.row)
        .flat_map(|row| (corner.col..corner.col + w).map(move |col| Cell::new(col, row)))
        .collect()
}

/// What keeps the lean-to off its cells when it is bought, if anything: the
/// logger, the cow, a vehicle, wood lying there or something solid, as the
/// barn's lot.
pub fn blocker(world: &World) -> Option<crate::barn::Blocker> {
    crate::barn::lot_blocker(world, &cells(world))
}

/// Raises the lean-to on its cells, once it is owned.
pub fn raise(world: &mut World) {
    if owned(world) {
        crate::barn::raise_on(world, &cells(world));
    }
}

/// The zone at the bench's box in the world.
pub fn zone(world: &World) -> Rect {
    let (west, down, w, h) = ZONE_CELLS;
    let cell = Cell::new(world.warehouse.col - west, world.warehouse.row + down);
    let first = world.map.cell_rect(cell);
    Rect::new(first.x, first.y, first.w * w as f32, first.h * h as f32)
}

/// Whether the middle of the logger's feet is in the zone at the bench of a
/// workshop that is owned.
pub fn in_zone(world: &World) -> bool {
    owned(world) && zone(world).contains(world.player.body.rect().center())
}

/// The zone's outline on the ground, as the drop zone's, once owned.
pub fn draw_zone(world: &World, d: &mut DrawList) {
    if owned(world) {
        let zone = zone(world);
        let inset = warehouse::ZONE_INSET;
        let outline = Rect::new(zone.x, zone.y + inset, zone.w, zone.h - inset);
        crate::marks::zone(world, outline, (ZONE_TAG, 0), d);
    }
}

/// The lean-to against the warehouse's west wall, once owned, drawn with the
/// warehouse; and the offcut rack under its roof once that is owned, an end
/// for each piece racked, filling from the bottom row.
pub fn draw(world: &World, d: &mut DrawList) {
    if !owned(world) {
        return;
    }
    d.sprite(crate::seasons::sprite_now(world, "workshop"), base(world)).tag(LEAN_TO_TAG, 0);
    if !shop::owned(world, Item::Rack) {
        return;
    }
    let rack = base(world) + RACK_AT;
    d.sprite("offcut_rack", rack).tag(RACK_TAG, 0);
    let rows = (warehouse::rack_slots(world) as usize).div_ceil(RACK_ACROSS);
    for (slot, piece) in warehouse::racked(world).into_iter().enumerate() {
        let (col, row) = (slot % RACK_ACROSS, rows - 1 - slot / RACK_ACROSS);
        let at = rack + RACK_INSIDE + vec2(col as f32, row as f32) * RACK_END;
        let frame = u32::from(piece.species == Species::Maple);
        d.sprite("offcut_end", at).frame(frame).tag(RACK_END_TAG, piece.id);
    }
}

/// The lean-to's shadow, drawn darker with the warehouse's.
pub fn draw_shadow(world: &World, d: &mut DrawList) {
    if owned(world) {
        d.sprite("workshop", base(world) + warehouse::WAREHOUSE_SHADOW)
            .blend(Blend::Darker)
            .tag(LEAN_TO_SHADOW_TAG, 0);
    }
}

/// The shelf holds no more than it can, goods but charcoal (D86) and beams
/// (D87) only once the workshop is owned, no beam on the shelf or in the
/// arms, and work goes on only on the Make tab.
pub fn check(world: &World) -> Result<(), String> {
    if world.goods.len() as u32 > world.tuning.workshop.shelf {
        return Err(format!("{} goods on a shelf of {}", world.goods.len(), world.tuning.workshop.shelf));
    }
    let made = |good: &Good| !matches!(good, Good::Charcoal | Good::Beam) && !good.garden();
    let bed = world.truck.as_ref().is_some_and(|truck| truck.goods.iter().any(|load| made(&load.good)));
    let arms = world.arms.is_some_and(|arms| made(&arms.good));
    if (world.goods.iter().any(made) || arms || bed) && !owned(world) {
        return Err("goods without the workshop".to_string());
    }
    if world.goods.iter().any(|good| good.heavy()) || world.arms.is_some_and(|arms| arms.good.heavy()) {
        return Err("an oak beam on the shelf or in the arms".to_string());
    }
    if let Some(menu) = world.menu
        && menu.work > 0
        && menu.tab != crate::Tab::Saw
    {
        let Some(good) = picked(world) else {
            return Err(format!("work under way on the {:?} tab", menu.tab));
        };
        if menu.work >= work_steps(world, good) {
            return Err(format!("work at {} of the {:?}'s {}", menu.work, good, work_steps(world, good)));
        }
    }
    Ok(())
}
