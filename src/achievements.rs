//! The achievements (D116), the engine's (its A206): what a player may earn,
//! once and for good, whichever slot it is in. The engine says each over the
//! picture as it is earned and keeps it beside the saves, and the launcher
//! shows it to the player and their friends. Nothing in the game comes of one.
//!
//! Each is said from what the world holds and a save keeps, so a game played
//! before there were any earns, once loaded, those it can still show. A name
//! is for good, since players have it under it; the words may change, and then
//! `cargo ship achievements` writes them to `achievements.json`.

use engine::prelude::*;

use crate::animals::Kind;
use crate::book::{self, ANIMALS, Entry};
use crate::fishing::Fish;
use crate::projects::{self, Project};
use crate::quests::{self, Quest};
use crate::{Item, Species, World, seasons, shed, shop};

/// Every one, in the order the launcher lists them: roughly as a game reaches
/// them, those hidden until earned last.
pub const ACHIEVEMENTS: &[Achievement] = &[
    Achievement::of("timber", "Timber!", "Fell your first tree"),
    Achievement::of("something_back", "Something back", "Plant a sapling"),
    Achievement::of("good_company", "Good company", "Buy the cow"),
    Achievement::of("good_neighbor", "Good neighbor", "Do a favor for someone in town"),
    Achievement::of("far_bank", "The far bank", "Mend the broken bridge"),
    Achievement::of("cabin", "A roof out there", "Make the old cabin whole"),
    Achievement::of("old_fires", "Old fires", "Fire the kiln at the cabin"),
    Achievement::of("all_aboard", "All aboard", "Open the rail station"),
    Achievement::of("gentle_giant", "Gentle giant", "Fell a giant oak"),
    Achievement::of("market_day", "Market day", "Bring the market back to the square"),
    Achievement::of("town_again", "A town again", "Build every one of the town's projects"),
    Achievement::of("every_favor", "Friend to everyone", "Do every favor the town asks"),
    Achievement::of("quiet_eyes", "Quiet eyes", "Find an animal for the book"),
    Achievement::of("naturalist", "Naturalist", "Find every animal in the book"),
    Achievement::of("angler", "Angler", "Catch every fish in the book"),
    Achievement::of("four_seasons", "Four seasons", "Work a whole year"),
    Achievement::of("vows", "Forty years wed", "Be there for Mabel and Otto's vows").hidden(),
    Achievement::of("old_whiskers", "Old Whiskers", "Catch the old one in Hank's pond").hidden(),
    Achievement::of("first_light", "First light", "See the white stag").hidden(),
];

/// Says which hold in `world`, every one on every call. It runs on every step
/// of a game played, so nothing here goes through the trees.
pub fn say(world: &World, earned: &mut Earned) {
    let found = |entry| book::found(world, entry).is_some();
    let built = |project| projects::built(world, project);

    // A stump can be ground away and a trunk sold, but the wood that has
    // reached the warehouse is known for good.
    earned.when("timber", !world.stumps.is_empty() || !world.known.is_empty());
    earned.when("something_back", !world.planted.is_empty());
    earned.when("good_company", shop::owned(world, Item::Cow));
    earned.when("good_neighbor", !world.quests.done.is_empty());
    earned.when("far_bank", shop::owned(world, Item::Bridge));
    earned.when("cabin", world.cabin.whole);
    earned.when("old_fires", world.kilns.old.burning || world.kilns.fired);
    earned.when("all_aboard", shop::owned(world, Item::Station));
    earned.when("gentle_giant", giant_felled(world));
    earned.when("market_day", quests::done(world, Quest::Market));
    earned.when("town_again", Project::ALL.into_iter().all(built));
    earned.when("every_favor", Quest::ALL.into_iter().all(|quest| quests::done(world, quest) || quests::closed(world, quest)));
    earned.when("quiet_eyes", ANIMALS.into_iter().any(found));
    earned.when("naturalist", ANIMALS.into_iter().all(found));
    earned.when("angler", Fish::ALL.into_iter().all(|fish| found(Entry::Fish(fish))));
    earned.when("four_seasons", world.clock.day > seasons::year(&world.tuning.seasons));
    earned.when("vows", world.projects.vows.is_some());
    earned.when("old_whiskers", found(Entry::Fish(Fish::OldWhiskers)));
    earned.when("first_light", found(Entry::Animal(Kind::Stag)));
}

/// Whether the world shows a giant oak felled: its stump, its log wherever it
/// lies, or its wood, for only a giant is oak.
fn giant_felled(world: &World) -> bool {
    world.stumps.iter().any(|stump| stump.giant)
        || world.known.contains(&Species::Oak)
        || world.trunks.iter().any(|trunk| trunk.species == Species::Oak)
        || world.jinker.as_ref().is_some_and(|jinker| jinker.log.is_some())
        || shed::in_cradle(world).is_some()
        || shed::beams(world) > 0
}
