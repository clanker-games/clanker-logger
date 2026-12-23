//! The little pictures at the head of a menu's rows (D112): the wood, the
//! good, the thing for sale, or the face of who asks. Drawing alone.

use crate::menu::{self, Notice, Tab};
use engine::prelude::*;
use crate::warehouse::Stored;
use crate::{Item, Species, World, clock, errand, orders, quests, shed, shop, warehouse, workshop};

/// The id of the pictures' draw commands under the `hud` tag.
pub const ICON_ID: u32 = 6;

/// A picture: its sprite in `icons.sprites` and its frame.
pub type Icon = (&'static str, u32);

/// A picture's width and height.
pub const SIZE: f32 = 9.0;

fn wood(species: Species) -> Icon {
    let frame = match species {
        Species::Pine => 0,
        Species::Maple => 1,
        Species::Oak => 2,
    };
    ("icon_wood", frame)
}

fn good(good: workshop::Good) -> Icon {
    ("icon_good", good as u32)
}

/// What the shops sell.
pub fn item(item: Item) -> Icon {
    let name = match item {
        Item::Cow => "icon_cow",
        Item::Capacity | Item::Capacity2 | Item::Capacity3 | Item::Workshop | Item::Station => "icon_house",
        Item::Barn => "icon_barn",
        Item::Saplings => "icon_pine",
        Item::SaplingCrate => "icon_crate",
        Item::MapleSapling => "icon_maple",
        Item::Acorn => "icon_acorn",
        Item::BowSaw => "icon_bow_saw",
        Item::Chainsaw => "icon_chainsaw",
        Item::Truck => "icon_truck",
        Item::Trailer | Item::TruckTrailer => "icon_trailer",
        Item::Tractor => "icon_tractor",
        Item::Grapple | Item::Processor => "icon_claw",
        Item::Grinder | Item::TractorGrinder => "icon_grinder",
        Item::Jinker => "icon_wheel",
        Item::StationCar2 | Item::StationCar3 => "icon_car",
        Item::Rack => "icon_rack",
        Item::Bridge => "icon_bridge",
        Item::Planter => "icon_planter_tool",
        Item::Mill | Item::Shed => "icon_mill",
        Item::Kiln => "icon_kiln",
        Item::PushMower => "icon_mower",
        Item::RidingMower => "icon_rider",
        Item::Rod => "icon_rod",
        Item::Binoculars => "icon_glasses",
        Item::Garden(kind) => return good(kind),
    };
    (name, 0)
}

/// The picture of row `row` of `tab`; none on a row that only says the tab is
/// empty.
pub fn icon(world: &World, tab: Tab, row: usize) -> Option<Icon> {
    match tab {
        Tab::Orders => world.orders.get(row).map(|order| wood(order.species)),
        Tab::Stock => warehouse::stored(world).get(row).map(|&(what, _)| match what {
            Stored::Wood(species, _) => wood(species),
            Stored::Goods(kind) | Stored::Garden(kind) => good(kind),
            Stored::SaplingsKept | Stored::SaplingsInHand => ("icon_pine", 0),
        }),
        Tab::Scrap => orders::kinds(&world.stock).get(row).map(|&(species, ..)| wood(species)),
        Tab::Make => workshop::on_offer(world).get(row).map(|&kind| good(kind)),
        Tab::Shop => shop::for_sale(world, menu::store(world)).get(row).map(|&kind| item(kind)),
        Tab::Sleep => clock::can_sleep(world).then_some(("icon_moon", 0)),
        Tab::Sell => workshop::kinds(&workshop::sellable(world)).get(row).map(|&(kind, _)| good(kind)),
        Tab::Asks => menu::notices(world).get(row).map(|notice| match notice {
            Notice::Quest(quest) => face(*quest),
            Notice::Project(_) => ("icon_town", 0),
        }),
        Tab::Bed => {
            let truck = world.truck.as_ref()?;
            errand::loads(world).get(row).map(|&load| match load {
                errand::Load::Piece(index) => wood(truck.load[index].species),
                errand::Load::Goods(index) => good(truck.goods[index].good),
            })
        }
        Tab::Saw => shed::cuts(world).get(row).map(|cut| match cut {
            shed::Cut::Beam => good(workshop::Good::Beam),
            shed::Cut::Quarters { .. } | shed::Cut::Ends => wood(Species::Oak),
        }),
    }
}

/// The face of who asks for `quest`.
fn face(quest: quests::Quest) -> Icon {
    ("icon_face", quest.giver() as u32)
}

/// The picture, its top left at `at`.
pub fn draw(icon: Icon, at: Vec2, d: &mut DrawList) {
    d.sprite(icon.0, at).frame(icon.1).tag(crate::hud::HUD_TAG, ICON_ID);
}
