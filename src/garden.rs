//! The garden's goods (D90): things bought in town only to make the homestead
//! the logger's own, never made at the bench and never sold, so the money
//! spent on them stays spent. Three paths are set down flat and walked on:
//! stone, brick and gravel. Three beds of flowers, tulips, daisies and
//! bluebells, a shrub, a garden gnome and a bird bath each take a cell, and a
//! fountain two by two, solid as the workshop's decorations (D70). A bird
//! feeder, a salt lick and a corn trough (D101) are set down the same way and
//! draw the animals near (`animals::Kind::lures`).
//!
//! The farm sells the flowers and the shrub, the hardware store the paths,
//! the gnome, the bird bath and the fountain, each a pack of `Pack::count` at
//! a time for `Pack::price`, bought again and again. A pack bought goes to the
//! warehouse, kept apart from the shelf (`World::garden`), with no limit, and
//! the Stock tab takes it out an armful at a time, into the arms and never
//! onto the truck's bed. Set down, picked up and put back as the decorations
//! are (`decor`).
//!
//! A path's cell is a walkable kind of its own, `path_stone`, `path_brick` or
//! `path_gravel`, drawn by the map's ground lines, whatever ground it was set
//! down on; picked up, the cell is that ground again. Facing a path, a fresh
//! `a` held lifts it only once nothing else ahead wants `a`, so a path laid at
//! the truck's door never stops the logger getting in. Nothing else is set
//! down on a path, and a building is not raised over one.

use serde::{Deserialize, Serialize};

use crate::{Good, Store, World};

/// The garden's goods, in the order the Stock tab lists them, each its frame
/// of `WARE`.
pub const GOODS: [Good; 13] = [
    Good::StonePath,
    Good::BrickPath,
    Good::GravelPath,
    Good::Tulips,
    Good::Daisies,
    Good::Bluebells,
    Good::Shrub,
    Good::Gnome,
    Good::BirdBath,
    Good::Fountain,
    Good::BirdFeeder,
    Good::SaltLick,
    Good::CornTrough,
];

/// The sprite of the garden's goods carried, a frame each.
pub const WARE: &str = "garden_ware";

/// The kinds of a path's cell, walked on.
pub const PATH_STONE: &str = "path_stone";
pub const PATH_BRICK: &str = "path_brick";
pub const PATH_GRAVEL: &str = "path_gravel";
pub const PATH_KINDS: [&str; 3] = [PATH_STONE, PATH_BRICK, PATH_GRAVEL];

/// The fountain's frames, and the steps each shows.
pub const FOUNTAIN_FRAMES: u32 = 2;
pub const FOUNTAIN_STEPS: u32 = 20;

/// A pack of a garden good the shop sells: how many come in it, and its price.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Pack {
    pub count: u32,
    pub price: u32,
}

/// Whether `good` is set down flat and walked on: a path.
pub fn flat(good: Good) -> bool {
    path_kind(good).is_some()
}

/// The kind of a path's cell.
pub fn path_kind(good: Good) -> Option<&'static str> {
    match good {
        Good::StonePath => Some(PATH_STONE),
        Good::BrickPath => Some(PATH_BRICK),
        Good::GravelPath => Some(PATH_GRAVEL),
        _ => None,
    }
}

/// Whether a cell of `kind` is a path.
pub fn is_path(kind: &str) -> bool {
    PATH_KINDS.contains(&kind)
}

/// How many of a garden good the logger carries at once: the paths stack
/// high, the flowers by four, the shrubs by two, the rest one at a time.
pub fn armful(good: Good) -> u32 {
    match good {
        Good::StonePath | Good::BrickPath | Good::GravelPath => 8,
        Good::Tulips | Good::Daisies | Good::Bluebells => 4,
        Good::Shrub => 2,
        _ => 1,
    }
}

/// Who sells `good`: the farm what grows, the hardware store the rest.
pub fn store(good: Good) -> Store {
    match good {
        Good::Tulips | Good::Daisies | Good::Bluebells | Good::Shrub => Store::Farm,
        // What draws the animals (D101).
        Good::BirdFeeder | Good::SaltLick | Good::CornTrough => Store::Farm,
        _ => Store::Hardware,
    }
}

/// The pack the shop sells of `good`.
pub fn pack(good: Good, tuning: &crate::shop::ShopTuning) -> Pack {
    match good {
        Good::StonePath => tuning.stone_path,
        Good::BrickPath => tuning.brick_path,
        Good::GravelPath => tuning.gravel_path,
        Good::Tulips => tuning.tulips,
        Good::Daisies => tuning.daisies,
        Good::Bluebells => tuning.bluebells,
        Good::Shrub => tuning.shrub,
        Good::Gnome => tuning.gnome,
        Good::BirdBath => tuning.bird_bath,
        Good::Fountain => tuning.fountain,
        Good::BirdFeeder => tuning.bird_feeder,
        Good::SaltLick => tuning.salt_lick,
        Good::CornTrough => tuning.corn_trough,
        _ => Pack { count: 0, price: 0 },
    }
}

/// A pack's name in the shop's list: "8 stone paths", "Fountain".
pub fn pack_name(good: Good, count: u32) -> String {
    let plural = match good {
        Good::StonePath => "stone paths",
        Good::BrickPath => "brick paths",
        Good::GravelPath => "gravel paths",
        Good::Tulips => "beds of tulips",
        Good::Daisies => "beds of daisies",
        Good::Bluebells => "beds of bluebells",
        Good::Shrub => "shrubs",
        Good::Gnome => "garden gnomes",
        Good::BirdBath => "bird baths",
        Good::Fountain => "fountains",
        Good::BirdFeeder => "bird feeders",
        Good::SaltLick => "salt licks",
        Good::CornTrough => "corn troughs",
        _ => "",
    };
    match count {
        1 => good.name().to_string(),
        _ => format!("{count} {plural}"),
    }
}

/// What a pack of `good` is, under the shop's rows.
pub fn about(good: Good) -> &'static str {
    match good {
        Good::StonePath | Good::BrickPath | Good::GravelPath => {
            "Lay it with X on open ground and walk on it. Kept in stock."
        }
        Good::Tulips | Good::Daisies | Good::Bluebells => "A bed of flowers to set down with X. Kept in stock.",
        Good::Shrub => "A low green shrub to set down with X. Kept in stock.",
        Good::Gnome => "Keeps an eye on the place. Set down with X.",
        Good::BirdBath => "Birds stop by to drink by day. Set down with X.",
        Good::Fountain => "Two cells square, its water always running. Set with X.",
        Good::BirdFeeder => "Seed for songbirds. Sit near and watch who comes.",
        Good::SaltLick => "Deer come to lick it. So do rarer, warier things.",
        Good::CornTrough => "Corn for turkeys by day, and who knows after dusk.",
        _ => "",
    }
}

/// How many of the garden's goods the warehouse keeps, of each, in `GOODS`'s
/// order, leaving out those it has none of.
pub fn kinds(world: &World) -> Vec<(Good, u32)> {
    (GOODS.into_iter())
        .map(|good| (good, world.garden.iter().filter(|&&had| had == good).count() as u32))
        .filter(|&(_, count)| count > 0)
        .collect()
}

/// Every good the warehouse keeps for the garden is a garden good, none of
/// them on the shelf or the truck's bed, and none of the shelf's goods in the
/// garden's keeping.
pub fn check(world: &World) -> Result<(), String> {
    if let Some(good) = world.garden.iter().find(|good| !good.garden()) {
        return Err(format!("{good:?} kept with the garden's goods"));
    }
    if let Some(good) = world.goods.iter().find(|good| good.garden()) {
        return Err(format!("{good:?} on the workshop's shelf"));
    }
    let bed = world.truck.as_ref().into_iter().flat_map(|truck| truck.goods.iter());
    if let Some(load) = bed.into_iter().find(|load| load.good.garden()) {
        return Err(format!("{:?} on the truck's bed", load.good));
    }
    Ok(())
}
