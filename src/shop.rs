//! The shop (D5, D26): what the money orders and scrap bring buys. Each item
//! has its seller (D46): the warehouse's menu sells the bigger warehouse,
//! which adds to the stock's capacity, and saplings, by the bundle, as often as
//! there is money (D31); in town, the farm sells the cow and its sled, the
//! hardware store the bow saw and the chainsaw (D34), and the garage the small
//! truck (D39), and the hardware store the stump grinder too (D49). The
//! warehouse sells the workshop too (D53), a lean-to that makes goods, raised
//! on its cells against the warehouse's west wall, refused like the barn with
//! something on them (D69); the workshop's own menu sells its offcut rack. All but
//! saplings are bought once. A purchase without the money
//! is refused. The chainsaw is on sale only once the bow saw is owned: till
//! then its seller does not list it. The cow and the truck, bought, wait at the
//! west road's end for the logger to bring home. The barn (D56) takes timber
//! from stock as well as money, and is refused short of it or with its lot not
//! clear; the garage sells the tractor once the barn stands, and the trailer
//! once the tractor is owned (D58), kept in the barn. The rail station (D66)
//! is paid for at the sign on its site, as the bridge's repair is, and
//! refused with anything on its cells; its sign then sells a second
//! flatcar and a third (D85), each refused with anything on its cells. The
//! warehouse sells the big kiln once the old kiln at the cabin has fired
//! (D86), refused like the workshop with something on its lot. The
//! warehouse sells a
//! second and a third bigger warehouse, each once the one before it is owned,
//! and the garage the truck's small trailer once the truck is (D67, D68).
//! The farm sells acorns once Otto's ask for oak is done and maple saplings
//! once Hank's ask for maple is (D87), each a few a week: the shelf holds
//! `acorns_a_week` and `maple_saplings_a_week` and is full again `WEEK`
//! mornings after the first of the week's is bought (`Seeds`); an empty shelf
//! refuses. Once the town's nursery stands (D88, M18c) it sells both in the
//! farm's place, whether or not the asks are done (`seller`). The farm and
//! the hardware store sell the garden's packs too (D90),
//! bought again and again, kept in the warehouse (`garden`).

use serde::{Deserialize, Serialize};

use crate::garden::Pack;
use crate::{Event, Good, Store, Tuning, World, town};

/// Something the shop sells.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Item {
    /// The cow and its sled, which drags a whole log (M6).
    Cow,
    /// A bigger warehouse: `capacity_add` more pieces of stock.
    Capacity,
    /// The second bigger warehouse (D68): `capacity_2_add` more, on sale once
    /// the first is owned.
    Capacity2,
    /// The third (D68): `capacity_3_add` more, on sale once the second is owned.
    Capacity3,
    /// A bundle of `saplings_bundle` pine saplings, to plant (D31).
    Saplings,
    /// The bow saw, which cuts at the mark faster than the axe (D34).
    BowSaw,
    /// The chainsaw, which fells and cuts fastest (D34).
    Chainsaw,
    /// The small truck, which takes several pieces home (D39).
    Truck,
    /// The truck's small trailer (D67), which holds `trailer_capacity` more
    /// loads, towed behind it wherever it goes.
    TruckTrailer,
    /// The broken bridge's repair (D6, D47), paid at its sign, not in a menu.
    Bridge,
    /// The stump grinder (D49), which grinds a stump away.
    Grinder,
    /// The workshop (D53), a lean-to on the warehouse that makes goods.
    Workshop,
    /// The barn (D56), built of timber from stock, which houses the tractor.
    Barn,
    /// The tractor (D56), whose felling head fells a tree while `a` is held.
    Tractor,
    /// The trailer (D58), towed by the tractor, whose winch loads it.
    Trailer,
    /// The grapple (D60), the tractor's, which carries a log in its jaws.
    Grapple,
    /// The processor (D60), the tractor's, which cuts at the mark at once.
    Processor,
    /// The tractor's stump grinder (D64), on either end.
    TractorGrinder,
    /// The jinker (D87), the tractor's, which hauls one giant oak's log.
    Jinker,
    /// The rail station (D66), paid at the sign on its site, not in a menu,
    /// which ships logs home by train.
    Station,
    /// The station's second flatcar (D85), paid at the same sign once the
    /// station stands: `capacity` logs more a train.
    StationCar2,
    /// Its third (D85), once the second is owned.
    StationCar3,
    /// The offcut rack (D69), the workshop's, which holds short pieces apart
    /// from the woodpile.
    Rack,
    /// The cow's seed planter (D73), hitched in the sled's place.
    Planter,
    /// A crate of `sapling_crate` saplings (D73), bought again and again.
    SaplingCrate,
    /// The mill (D77), paid at the sign in its yard, not in a menu, which
    /// sends logs down the river to the boom below the barn.
    Mill,
    /// The big kiln (D86), on sale once the old kiln at the cabin has fired,
    /// which burns short wood from stock into bags of charcoal.
    Kiln,
    /// The saw shed (D87), built of timber from stock once the jinker is
    /// owned, which cuts a giant oak's log into quarters.
    Shed,
    /// An acorn (D87), at the farm once Otto's ask for oak is done, a few a
    /// week, which grows into a giant oak at a giant's place in the hills.
    Acorn,
    /// A maple sapling (D87), at the farm once Hank's ask for maple is done,
    /// a few a week, which grows into a maple on the far bank.
    MapleSapling,
    /// The push mower (D91), at the hardware store, which mows the grass
    /// ahead of the logger.
    PushMower,
    /// The riding mower (D91), at the garage, driven, which mows wider and
    /// faster.
    RidingMower,
    /// The fishing rod (D101), at the hardware store: `a` facing water casts.
    Rod,
    /// The binoculars (D101), at the hardware store: `b` held looks far ahead.
    Binoculars,
    /// A pack of a garden good (D90), bought again and again: paths, flowers
    /// and the like, kept in the warehouse to set down at home.
    Garden(Good),
}

impl Item {
    /// Every item, in the order the shop lists them.
    pub const ALL: [Item; 42] = [
        Item::Cow,
        Item::Planter,
        Item::Acorn,
        Item::MapleSapling,
        Item::Garden(Good::Tulips),
        Item::Garden(Good::Daisies),
        Item::Garden(Good::Bluebells),
        Item::Garden(Good::Shrub),
        Item::Garden(Good::BirdFeeder),
        Item::Garden(Good::SaltLick),
        Item::Garden(Good::CornTrough),
        Item::Capacity,
        Item::Capacity2,
        Item::Capacity3,
        Item::Saplings,
        Item::SaplingCrate,
        Item::Workshop,
        Item::Rack,
        Item::Barn,
        Item::Kiln,
        Item::Shed,
        Item::BowSaw,
        Item::Truck,
        Item::TruckTrailer,
        Item::Tractor,
        Item::Trailer,
        Item::Grapple,
        Item::Processor,
        Item::TractorGrinder,
        Item::Jinker,
        Item::RidingMower,
        Item::Chainsaw,
        Item::Grinder,
        Item::PushMower,
        Item::Rod,
        Item::Binoculars,
        Item::Garden(Good::GravelPath),
        Item::Garden(Good::StonePath),
        Item::Garden(Good::BrickPath),
        Item::Garden(Good::Gnome),
        Item::Garden(Good::BirdBath),
        Item::Garden(Good::Fountain),
    ];

    /// Its price.
    pub fn price(self, tuning: &ShopTuning) -> u32 {
        match self {
            Item::Cow => tuning.cow_price,
            Item::Capacity => tuning.capacity_price,
            Item::Capacity2 => tuning.capacity_2_price,
            Item::Capacity3 => tuning.capacity_3_price,
            Item::Saplings => tuning.saplings_price,
            Item::BowSaw => tuning.bow_saw_price,
            Item::Chainsaw => tuning.chainsaw_price,
            Item::Truck => tuning.truck_price,
            Item::TruckTrailer => tuning.truck_trailer_price,
            Item::Bridge => tuning.bridge_price,
            Item::Grinder => tuning.grinder_price,
            Item::Workshop => tuning.workshop_price,
            Item::Barn => tuning.barn_price,
            Item::Kiln => tuning.kiln_price,
            Item::Tractor => tuning.tractor_price,
            Item::PushMower => tuning.push_mower_price,
            Item::RidingMower => tuning.riding_mower_price,
            Item::Rod => tuning.rod_price,
            Item::Binoculars => tuning.binoculars_price,
            Item::Trailer => tuning.trailer_price,
            Item::Grapple => tuning.grapple_price,
            Item::Processor => tuning.processor_price,
            Item::TractorGrinder => tuning.tractor_grinder_price,
            Item::Jinker => tuning.jinker_price,
            Item::Shed => tuning.shed_price,
            Item::Station => tuning.station_price,
            Item::StationCar2 => tuning.station_car_2_price,
            Item::StationCar3 => tuning.station_car_3_price,
            Item::Rack => tuning.rack_price,
            Item::Planter => tuning.planter_price,
            Item::SaplingCrate => tuning.sapling_crate_price,
            Item::Mill => tuning.mill_price,
            Item::Acorn => tuning.acorn_price,
            Item::MapleSapling => tuning.maple_sapling_price,
            Item::Garden(good) => crate::garden::pack(good, tuning).price,
        }
    }

    /// Its name in the shop's list.
    pub fn name(self, tuning: &ShopTuning) -> String {
        match self {
            Item::Cow => "Cow and sled".to_string(),
            Item::Capacity => format!("Bigger warehouse +{}", tuning.capacity_add),
            Item::Capacity2 => format!("Warehouse II +{}", tuning.capacity_2_add),
            Item::Capacity3 => format!("Warehouse III +{}", tuning.capacity_3_add),
            Item::Saplings => format!("{} pine saplings", tuning.saplings_bundle),
            Item::BowSaw => "Bow saw".to_string(),
            Item::Chainsaw => "Chainsaw".to_string(),
            Item::Truck => "Small truck".to_string(),
            Item::TruckTrailer => "Truck trailer".to_string(),
            Item::Bridge => "Bridge repair".to_string(),
            Item::Grinder => "Stump grinder".to_string(),
            Item::Workshop => "Workshop".to_string(),
            Item::Barn => "Barn".to_string(),
            Item::Kiln => "Big kiln".to_string(),
            Item::Tractor => "Tractor".to_string(),
            Item::Trailer => "Log trailer".to_string(),
            Item::Grapple => "Log grapple".to_string(),
            Item::Processor => "Processor head".to_string(),
            Item::TractorGrinder => "Tractor grinder".to_string(),
            Item::Jinker => "Jinker".to_string(),
            Item::PushMower => "Push mower".to_string(),
            Item::RidingMower => "Riding mower".to_string(),
            Item::Rod => "Fishing rod".to_string(),
            Item::Binoculars => "Binoculars".to_string(),
            Item::Shed => "Saw shed".to_string(),
            Item::Station => "Rail station".to_string(),
            Item::StationCar2 => "Second flatcar".to_string(),
            Item::StationCar3 => "Third flatcar".to_string(),
            Item::Rack => "Offcut rack".to_string(),
            Item::Planter => "Seed planter".to_string(),
            Item::SaplingCrate => format!("{} pine saplings", tuning.sapling_crate),
            Item::Mill => "Mill".to_string(),
            Item::Acorn => "Acorn".to_string(),
            Item::MapleSapling => "Maple sapling".to_string(),
            Item::Garden(good) => crate::garden::pack_name(good, crate::garden::pack(good, tuning).count),
        }
    }

    /// What it does, in a line or two of plain words, shown under the shop's
    /// rows for the row picked (D48). The numbers are the tuning's.
    pub fn about(self, tuning: &Tuning) -> String {
        match self {
            Item::Cow => "Its sled drags logs too heavy to carry, even a whole trunk.".to_string(),
            Item::Capacity => format!("The stock holds {} more pieces.", tuning.shop.capacity_add),
            Item::Capacity2 => format!("The stock holds {} more pieces.", tuning.shop.capacity_2_add),
            Item::Capacity3 => format!("The stock holds {} more pieces.", tuning.shop.capacity_3_add),
            Item::Saplings | Item::SaplingCrate => format!(
                "Plant them on grass. Each grows into a pine in {} mornings.",
                tuning.planting.grow_mornings
            ),
            Item::Planter => "The cow pulls it. Hold Shift to plant a row as you walk.".to_string(),
            Item::Acorn => format!(
                "Plant it where a giant oak stood. A giant in {} mornings.",
                tuning.planting.oak_grow_mornings
            ),
            Item::MapleSapling => format!(
                "Plant it on the far bank. A maple in {} mornings.",
                tuning.planting.maple_grow_mornings
            ),
            Item::BowSaw => "Cuts logs twice as fast as the axe. Trees still need the axe.".to_string(),
            Item::Chainsaw => "Fells trees and cuts logs, both faster than any other tool.".to_string(),
            Item::Truck => format!(
                "Carries up to {} pieces. Unload them at the warehouse door.",
                tuning.truck.capacity
            ),
            Item::TruckTrailer => format!(
                "Hitched behind the truck: {} more loads, to town too.",
                tuning.truck.trailer_capacity
            ),
            Item::Bridge => "Mends the broken bridge, so the road south crosses the river.".to_string(),
            Item::Grinder => "Grinds a stump away, leaving clean grass.".to_string(),
            Item::PushMower => "Mows the grass ahead of you, neat for a week. Waits at home.".to_string(),
            Item::RidingMower => "Mows a wider strip, faster than a walk. Waits at home.".to_string(),
            Item::Rod => "{a} casts facing water, and again when it bites. Fish go back.".to_string(),
            Item::Binoculars => "Hold {b} at home to look far. What you watch goes in the book.".to_string(),
            Item::Workshop => "Makes goods from short pieces in stock. Sell them in town.".to_string(),
            Item::Barn => format!(
                "Takes {} pieces of {} m pine from stock. Stands by next morning.",
                tuning.shop.barn_pieces,
                crate::bucking::meters_text(tuning.shop.barn_half_meters)
            ),
            Item::Tractor => {
                "Hold {a} at a tree to fell it in a moment. Slow, and no ford.".to_string()
            }
            Item::Trailer => format!(
                "Its winch takes {} logs, whole ones too. Swap it on at the barn.",
                tuning.trailer.capacity
            ),
            Item::Grapple => "Carries any log in its jaws, to stock, the truck or the ground.".to_string(),
            Item::Processor => "Cuts a log at the mark you slide, in a moment.".to_string(),
            Item::TractorGrinder => "Grinds a stump away in a moment. Fit it front or rear.".to_string(),
            Item::Jinker => "Hauls one giant oak's log. Swap it on at the barn.".to_string(),
            Item::Shed => format!(
                "Takes {} pieces of {} m pine. Saws giant oaks into quarters.",
                tuning.shop.shed_pieces,
                crate::bucking::meters_text(tuning.shop.shed_half_meters)
            ),
            Item::Station => format!(
                "Load {} logs on its flatcar. The train north takes them home.",
                tuning.station.capacity
            ),
            Item::StationCar2 | Item::StationCar3 => format!(
                "Couples on the siding: {} logs more for the train north.",
                tuning.station.capacity
            ),
            Item::Mill => "Logs put in float down the river to the boom below the barn.".to_string(),
            Item::Kiln => format!(
                "Burns a {} m log and {} m of short wood into {} bags.",
                crate::bucking::meters_text((tuning.kiln.big_fuel * 2.0).round() as u32),
                crate::bucking::meters_text((tuning.kiln.big_charge * 2.0).round() as u32),
                tuning.kiln.big_bags
            ),
            Item::Rack => format!(
                "Holds {} pieces of {} m or less, besides the woodpile.",
                tuning.workshop.rack,
                crate::bucking::meters_text(tuning.workshop.rack_half_meters)
            ),
            Item::Garden(good) => crate::garden::about(good).to_string(),
        }
    }

    /// Who sells it (D46); none for the bridge, the station and its flatcars,
    /// paid for at their signs (D47, D66, D85).
    pub fn store(self) -> Option<Store> {
        match self {
            Item::Capacity
            | Item::Capacity2
            | Item::Capacity3
            | Item::Saplings
            | Item::SaplingCrate
            | Item::Workshop
            | Item::Barn
            | Item::Kiln
            | Item::Shed => Some(Store::Warehouse),
            Item::Cow | Item::Planter | Item::Acorn | Item::MapleSapling => Some(Store::Farm),
            Item::BowSaw | Item::Chainsaw | Item::Grinder | Item::PushMower | Item::Rod | Item::Binoculars => {
                Some(Store::Hardware)
            }
            Item::Truck
            | Item::TruckTrailer
            | Item::Tractor
            | Item::Trailer
            | Item::Grapple
            | Item::Processor
            | Item::TractorGrinder
            | Item::Jinker
            | Item::RidingMower => Some(Store::Garage),
            Item::Rack => Some(Store::Workshop),
            Item::Bridge | Item::Station | Item::StationCar2 | Item::StationCar3 | Item::Mill => None,
            Item::Garden(good) => Some(crate::garden::store(good)),
        }
    }

    /// Whether it is bought once and owned, or bought again and again.
    pub fn once(self) -> bool {
        !matches!(
            self,
            Item::Saplings | Item::SaplingCrate | Item::Acorn | Item::MapleSapling | Item::Garden(_)
        )
    }

    /// The saplings it brings into the hands, if it is saplings.
    pub fn saplings(self, tuning: &ShopTuning) -> u32 {
        match self {
            Item::Saplings => tuning.saplings_bundle,
            Item::SaplingCrate => tuning.sapling_crate,
            _ => 0,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ShopTuning {
    /// The price of the cow and its sled.
    pub cow_price: u32,
    /// The price of the bigger warehouse, and the pieces of stock it adds.
    pub capacity_price: u32,
    pub capacity_add: u32,
    /// The second's and the third's (D68).
    pub capacity_2_price: u32,
    pub capacity_2_add: u32,
    pub capacity_3_price: u32,
    pub capacity_3_add: u32,
    /// The price of a bundle of saplings, and the saplings in it.
    pub saplings_price: u32,
    pub saplings_bundle: u32,
    /// The price of the bow saw, and of the chainsaw (D34).
    pub bow_saw_price: u32,
    pub chainsaw_price: u32,
    /// The price of the small truck (D39).
    pub truck_price: u32,
    /// The price of the bridge's repair (D47).
    pub bridge_price: u32,
    /// The price of the stump grinder (D49).
    pub grinder_price: u32,
    /// The price of the workshop (D53), and of its offcut rack (D69).
    pub workshop_price: u32,
    pub rack_price: u32,
    /// The barn's price, and the timber it takes from stock: pieces of pine,
    /// and their length in half meters (D56).
    pub barn_price: u32,
    pub barn_pieces: u32,
    pub barn_half_meters: u32,
    /// The price of the tractor, on sale once the barn stands (D56).
    pub tractor_price: u32,
    /// The mowers' prices (D91).
    pub push_mower_price: u32,
    pub riding_mower_price: u32,
    /// The price of the trailer, on sale once the tractor is owned (D58).
    pub trailer_price: u32,
    /// The prices of the grapple and the processor, on sale once the
    /// tractor is owned (D60).
    pub grapple_price: u32,
    pub processor_price: u32,
    /// The tractor's stump grinder (D64), at the garage once the tractor is
    /// owned.
    pub tractor_grinder_price: u32,
    /// The price of the jinker, at the garage once the tractor is owned (D87).
    pub jinker_price: u32,
    /// The saw shed (D87): its price, and the pieces of pine and their
    /// length in half meters it takes from stock.
    pub shed_price: u32,
    pub shed_pieces: u32,
    pub shed_half_meters: u32,
    /// The price of the rail station, paid at its sign (D66).
    pub station_price: u32,
    /// The prices of its second and third flatcars, paid at the same sign
    /// (D85).
    pub station_car_2_price: u32,
    pub station_car_3_price: u32,
    /// The price of the mill, paid at its sign (D77).
    pub mill_price: u32,
    /// The price of the big kiln (D86).
    pub kiln_price: u32,
    /// The price of the truck's small trailer, on sale once the truck is owned
    /// (D67).
    pub truck_trailer_price: u32,
    /// The price of the cow's seed planter, at the farm once the cow is owned
    /// (D73).
    pub planter_price: u32,
    /// The price of a crate of saplings, and the saplings in it (D73).
    pub sapling_crate_price: u32,
    pub sapling_crate: u32,
    /// The price of an acorn and how many the farm holds a week (D87).
    pub acorn_price: u32,
    pub acorns_a_week: u32,
    /// The price of a maple sapling and how many the farm holds a week.
    pub maple_sapling_price: u32,
    pub maple_saplings_a_week: u32,
    /// The garden's packs (D90): how many come in each, and its price.
    pub gravel_path: Pack,
    pub stone_path: Pack,
    pub brick_path: Pack,
    pub tulips: Pack,
    pub daisies: Pack,
    pub bluebells: Pack,
    pub shrub: Pack,
    pub gnome: Pack,
    pub bird_bath: Pack,
    pub fountain: Pack,
    /// What draws the animals near (D101), at the farm, each a pack of one.
    pub bird_feeder: Pack,
    pub salt_lick: Pack,
    pub corn_trough: Pack,
    /// The fishing rod and the binoculars (D101), at the hardware store.
    pub rod_price: u32,
    pub binoculars_price: u32,
}

/// Days from the first of a week's acorns or maple saplings bought to the
/// morning the farm's shelf holds its full count again (D87).
pub const WEEK: u32 = 7;

/// A row of the farm's that sells only a few a week (D87): how many are bought
/// this week, and the day the shelf is full again, 0 while none are bought.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Shelf {
    pub bought: u32,
    pub refill: u32,
}

/// The farm's acorns and maple saplings this week.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Seeds {
    pub acorns: Shelf,
    pub maples: Shelf,
}

/// The weekly shelf of `item`, if it sells a few a week, and its count a week.
pub fn shelf(world: &World, item: Item) -> Option<(Shelf, u32)> {
    match item {
        Item::Acorn => Some((world.seeds.acorns, world.tuning.shop.acorns_a_week)),
        Item::MapleSapling => Some((world.seeds.maples, world.tuning.shop.maple_saplings_a_week)),
        _ => None,
    }
}

/// How many of `item` are left on the farm's shelf this week, if it sells a
/// few a week.
pub fn left(world: &World, item: Item) -> Option<u32> {
    shelf(world, item).map(|(shelf, week)| week.saturating_sub(shelf.bought))
}

/// The morning's refill of the farm's shelf, slept or not: a row whose week
/// is out holds its full count again.
pub fn morning(world: &mut World) {
    let day = world.clock.day;
    for shelf in [&mut world.seeds.acorns, &mut world.seeds.maples] {
        if shelf.refill > 0 && day >= shelf.refill {
            *shelf = Shelf::default();
        }
    }
}

/// Whether `item` has been bought.
pub fn owned(world: &World, item: Item) -> bool {
    world.bought.contains(&item)
}

/// Whether `item` is on sale: the chainsaw once the bow saw is owned, the
/// tractor once the barn stands (D56), the trailer, the grapple and the
/// processor once the tractor is owned (D58, D60), each bigger warehouse once
/// the one before it is owned and the truck's trailer once the truck is
/// (D67, D68), the rest always.
pub fn on_sale(world: &World, item: Item) -> bool {
    match item {
        Item::Chainsaw => owned(world, Item::BowSaw),
        Item::Capacity2 => owned(world, Item::Capacity),
        Item::Capacity3 => owned(world, Item::Capacity2),
        Item::TruckTrailer => owned(world, Item::Truck),
        Item::Tractor => crate::barn::built(world),
        Item::Trailer | Item::Grapple | Item::Processor | Item::TractorGrinder | Item::Jinker => {
            owned(world, Item::Tractor)
        }
        Item::Rack => owned(world, Item::Workshop),
        Item::Planter => owned(world, Item::Cow),
        Item::StationCar2 => owned(world, Item::Station),
        Item::StationCar3 => owned(world, Item::StationCar2),
        Item::Kiln => world.kilns.fired,
        Item::Shed => owned(world, Item::Jinker),
        Item::RidingMower => owned(world, Item::PushMower),
        Item::Acorn => crate::quests::done(world, crate::quests::Quest::Oaks) || nursery(world),
        Item::MapleSapling => crate::quests::done(world, crate::quests::Quest::Maples) || nursery(world),
        _ => true,
    }
}

/// Whether the nursery stands (D88, M18c), which sells the acorns and maple
/// saplings in the farm's place.
fn nursery(world: &World) -> bool {
    crate::projects::built(world, crate::projects::Project::Nursery)
}

/// Who sells `item` now: its store, but the nursery for the acorns and maple
/// saplings once it stands.
pub fn seller(world: &World, item: Item) -> Option<Store> {
    match item {
        Item::Acorn | Item::MapleSapling if nursery(world) => Some(Store::Nursery),
        _ => item.store(),
    }
}

/// What `store` lists, in its order.
pub fn for_sale(world: &World, store: Store) -> Vec<Item> {
    (Item::ALL.into_iter())
        .filter(|&item| seller(world, item) == Some(store) && on_sale(world, item))
        .collect()
}

/// Buys `item`, taking its price from the money, or refuses for want of it.
/// Nothing happens to one already owned or not on sale. Saplings go into the logger's hands,
/// the others into what is owned; the cow and the truck stand at the west
/// road's end (D46), and the bridge is repaired (D47). Returns whether it was
/// bought.
pub fn buy(world: &mut World, item: Item, events: &mut Vec<Event>) -> bool {
    if owned(world, item) || !on_sale(world, item) {
        return false;
    }
    let price = item.price(&world.tuning.shop);
    if world.money < price {
        events.push(Event::PurchaseRefused {
            item,
            price,
            money: world.money,
        });
        return false;
    }
    if left(world, item) == Some(0) {
        let refill = shelf(world, item).map_or(0, |(shelf, _)| shelf.refill);
        events.push(Event::ShelfEmpty { item, refill });
        return false;
    }
    if item == Item::Barn {
        let (need, have) = (crate::barn::timber(world).0, crate::barn::have(world));
        if have < need {
            events.push(Event::TimberShort { item, have, need });
            return false;
        }
        if let Some(by) = crate::barn::blocker(world) {
            events.push(Event::LotBlocked { item, by });
            return false;
        }
    }
    if item == Item::Shed {
        let (need, have) = (crate::shed::timber(world).0, crate::shed::have(world));
        if have < need {
            events.push(Event::TimberShort { item, have, need });
            return false;
        }
        if let Some(by) = crate::shed::blocker(world) {
            events.push(Event::LotBlocked { item, by });
            return false;
        }
    }
    if item == Item::Station
        && let Some(by) = crate::station::blocker(world)
    {
        events.push(Event::LotBlocked { item, by });
        return false;
    }
    if let Some(index) = [Item::StationCar2, Item::StationCar3].iter().position(|&car| car == item)
        && let Some(by) = crate::station::car_blocker(world, index + 1)
    {
        events.push(Event::LotBlocked { item, by });
        return false;
    }
    if item == Item::Mill
        && let Some(by) = crate::mill::blocker(world)
    {
        events.push(Event::LotBlocked { item, by });
        return false;
    }
    if item == Item::Workshop
        && let Some(by) = crate::workshop::blocker(world)
    {
        events.push(Event::LotBlocked { item, by });
        return false;
    }
    if item == Item::Kiln
        && let Some(by) = crate::kiln::blocker(world)
    {
        events.push(Event::LotBlocked { item, by });
        return false;
    }
    world.money -= price;
    if item.once() {
        world.bought.push(item);
    } else if let Item::Garden(good) = item {
        let count = crate::garden::pack(good, &world.tuning.shop).count;
        world.garden.extend(std::iter::repeat_n(good, count as usize));
    } else {
        world.saplings += item.saplings(&world.tuning.shop);
    }
    let day = world.clock.day;
    let week = match item {
        Item::Acorn => {
            world.acorns += 1;
            Some(&mut world.seeds.acorns)
        }
        Item::MapleSapling => {
            world.maples += 1;
            Some(&mut world.seeds.maples)
        }
        _ => None,
    };
    if let Some(shelf) = week {
        if shelf.bought == 0 {
            shelf.refill = day + WEEK;
        }
        shelf.bought += 1;
    }
    match item {
        Item::Cow => crate::cow::arrive_at(world, town::COW_ROAD),
        Item::Truck => crate::truck::arrive_at(world, town::TRUCK_ROAD),
        Item::Bridge => crate::river::repair(world),
        Item::Station => crate::station::build(world),
        Item::StationCar2 | Item::StationCar3 => crate::station::couple(world),
        Item::Mill => crate::mill::build(world),
        Item::Barn => crate::barn::start(world),
        Item::Shed => crate::shed::start(world),
        Item::Workshop => crate::workshop::raise(world),
        Item::Kiln => crate::kiln::raise(world),
        Item::Tractor => crate::tractor::arrive_at_road(world),
        Item::PushMower | Item::RidingMower => crate::mower::arrive(world),
        _ => {}
    }
    events.push(Event::Bought {
        item,
        price,
        money: world.money,
    });
    true
}

/// Nothing is owned twice, only what is bought once is owned, the chainsaw
/// only with the bow saw, and each item only with what puts it on sale.
pub fn check(world: &World) -> Result<(), String> {
    if owned(world, Item::Chainsaw) && !owned(world, Item::BowSaw) {
        return Err("the chainsaw is owned without the bow saw".to_string());
    }
    for item in [Item::Trailer, Item::Grapple, Item::Processor, Item::TractorGrinder, Item::Jinker] {
        if owned(world, item) && !owned(world, Item::Tractor) {
            return Err(format!("{item:?} is owned without the tractor"));
        }
    }
    for (item, before) in [
        (Item::Capacity2, Item::Capacity),
        (Item::Capacity3, Item::Capacity2),
        (Item::TruckTrailer, Item::Truck),
        (Item::Planter, Item::Cow),
        (Item::StationCar2, Item::Station),
        (Item::StationCar3, Item::StationCar2),
        (Item::Shed, Item::Jinker),
        (Item::RidingMower, Item::PushMower),
    ] {
        if owned(world, item) && !owned(world, before) {
            return Err(format!("{item:?} is owned without {before:?}"));
        }
    }
    for item in [Item::Acorn, Item::MapleSapling] {
        let (shelf, week) = shelf(world, item).unwrap_or_default();
        if shelf.bought > week || (shelf.bought > 0) != (shelf.refill > 0) {
            return Err(format!("{item:?}: {} bought this week of {week}, full again on day {}", shelf.bought, shelf.refill));
        }
    }
    for (index, item) in world.bought.iter().enumerate() {
        if !item.once() {
            return Err(format!("{item:?} is among what is owned"));
        }
        if world.bought[..index].contains(item) {
            return Err(format!("{item:?} was bought twice"));
        }
    }
    Ok(())
}
