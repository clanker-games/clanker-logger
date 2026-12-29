//! The achievements (D116): the list, none in a new game, each earned by what
//! its sentence says and not before, all of them in one game, those that go by
//! a whole set missing while one is, and what a save made before still shows.

use crate::common;

use common::{A, held, hold, press, world_at};
use engine::prelude::*;
use logger::achievements::ACHIEVEMENTS;
use logger::animals::Kind;
use logger::book::{self, ANIMALS, Entry};
use logger::fishing::Fish;
use logger::kiln::{self, Which};
use logger::projects::{self, Project};
use logger::quests::{self, Quest};
use logger::save;
use logger::scenarios::tree_to_fell;
use logger::{Facing, Item, Piece, Species, Tuning, World, cabin, clock, felling, planting, seasons, shop};

/// Those that hold in `world`, in the list's order.
fn earned(world: &World) -> Vec<&'static str> {
    Earned::of(world, 0).held().collect()
}

fn has(world: &World, name: &str) -> bool {
    earned(world).contains(&name)
}

/// Does `deed` in `world`, which is to earn `name` and nothing else.
fn earns(name: &str, mut world: World, deed: impl FnOnce(&mut World)) {
    let before = earned(&world);
    assert!(!before.contains(&name), "`{name}` before it was done: {before:?}");
    deed(&mut world);
    let new: Vec<_> = earned(&world).into_iter().filter(|held| !before.contains(held)).collect();
    assert_eq!(new, [name]);
    world.check_invariants().unwrap();
    // A morning on, as the sleep saves it, and loaded: it still holds.
    let back = save::load(1, Tuning::default(), &world.save().expect("the game saves")).expect("the save loads");
    assert!(has(&back, name), "`{name}` from its save");
}

fn log(id: u32, species: Species, half_meters: u32) -> Piece {
    Piece { id: 90_000 + id, species, tree: 0, half_meters, crown: false }
}

fn find(world: &mut World, entry: Entry) {
    book::record(world, entry, if entry.is_fish() { 20 } else { 0 }, &mut Vec::new());
}

/// Every project but `without`, standing since yesterday.
fn stand(world: &mut World, without: Option<Project>) {
    let day = world.clock.day;
    world.projects.built = Project::ALL.into_iter().filter(|&project| Some(project) != without).map(|project| (project, day)).collect();
}

#[test]
fn the_list_is_the_designers_nineteen_the_last_three_hidden() {
    let names: Vec<_> = ACHIEVEMENTS.iter().map(|one| one.name).collect();
    assert_eq!(
        names,
        [
            "timber", "something_back", "good_company", "good_neighbor", "far_bank", "cabin", "old_fires", "all_aboard",
            "gentle_giant", "market_day", "town_again", "every_favor", "quiet_eyes", "naturalist", "angler", "four_seasons",
            "vows", "old_whiskers", "first_light"
        ]
    );
    let hidden: Vec<_> = ACHIEVEMENTS.iter().filter(|one| one.hidden).map(|one| one.name).collect();
    assert_eq!(hidden, ["vows", "old_whiskers", "first_light"]);
}

#[test]
fn a_new_game_has_none_and_standing_about_for_a_week_earns_none() {
    let mut world = world_at("clearing");
    assert_eq!(earned(&world), [""; 0]);
    for _ in 0..7 {
        hold(&mut world, Input::NONE, 60);
        clock::morning(&mut world, false, &mut Vec::new());
        assert_eq!(earned(&world), [""; 0], "day {}", world.clock.day);
    }
}

#[test]
fn the_first_tree_is_earned_as_it_falls_and_kept_with_its_stump_gone() {
    earns("timber", world_at("ready_to_fell"), |world| {
        let index = tree_to_fell(world, Facing::Up, true).expect("a tree to fell north");
        felling::fell(world, index, Facing::Up, &mut Vec::new());
    });
    // Its stump ground away and its log in stock.
    let mut world = world_at("clearing");
    world.known.push(Species::Pine);
    assert_eq!(earned(&world), ["timber"]);
}

#[test]
fn a_sapling_planted_and_the_cow_bought() {
    earns("something_back", world_at("planting"), |world| {
        let ahead = planting::ahead(&world.player, &world.map).expect("the cell ahead");
        planting::plant(world, ahead, &mut Vec::new());
    });
    earns("good_company", world_at("clearing"), |world| {
        world.money = Item::Cow.price(&world.tuning.shop);
        assert!(shop::buy(world, Item::Cow, &mut Vec::new()));
    });
}

#[test]
fn the_bridge_and_the_station_at_their_signs() {
    for (name, start) in [("far_bank", "bridge"), ("all_aboard", "station")] {
        earns(name, world_at(start), |world| {
            press(world, A);
        });
    }
}

#[test]
fn the_cabin_whole_with_its_last_log_and_its_kiln_as_it_is_lit() {
    let mut world = world_at("cabin");
    let mut needs = cabin::needed(&world);
    let last = needs.pop().expect("the cabin needs logs");
    let mut most: Vec<Piece> = (0..).zip(needs).map(|(id, need)| log(id, Species::Pine, need)).collect();
    cabin::take(&mut world, &mut most, &mut Vec::new());
    assert_eq!(cabin::needed(&world), [last], "one log short of whole");
    earns("cabin", world, |world| {
        cabin::take(world, &mut vec![log(50, Species::Pine, last)], &mut Vec::new());
    });

    let light = |world: &mut World| {
        let charge = kiln::spec(world, Which::Old).charge;
        let mut wood = vec![log(0, Species::Pine, 6)];
        wood.extend((1..=charge).map(|id| log(id, Species::Pine, 1)));
        kiln::take_into(world, Which::Old, &mut wood, &mut Vec::new());
        assert!(world.kilns.old.burning);
    };
    earns("old_fires", world_at("kiln"), light);
    // Burned out by morning, it is still earned.
    let mut world = world_at("kiln");
    light(&mut world);
    clock::morning(&mut world, true, &mut Vec::new());
    assert!(!world.kilns.old.burning && has(&world, "old_fires"));
}

#[test]
fn a_giant_and_no_other_tree() {
    let mut world = world_at("ready_to_fell");
    let index = tree_to_fell(&world, Facing::Up, true).expect("a tree to fell north");
    felling::fell(&mut world, index, Facing::Up, &mut Vec::new());
    assert!(!has(&world, "gentle_giant"));
    // A game that has only felled other trees before it.
    let mut world = world_at("giant");
    world.known.extend([Species::Pine, Species::Maple]);
    earns("gentle_giant", world, |world| {
        let index = felling::target(&world.player, &world.map, &world.trees).expect("the giant is in reach");
        let toward = world.player.facing;
        felling::fell(world, index, toward, &mut Vec::new());
    });
    // Its stump ground away, its log on the ground, on the jinker, in the
    // cradle or all cut to beams, none of it in stock yet.
    for start in ["giant_felled", "shed", "saw_shed", "beams"] {
        let mut world = world_at(start);
        if start == "beams" {
            world.shed.as_mut().expect("the shed").cradle = None;
        }
        world.stumps.clear();
        world.known.clear();
        assert!(has(&world, "gentle_giant"), "at `{start}`");
        let back = save::load(1, Tuning::default(), &world.save().expect("the game saves")).expect("the save loads");
        assert!(has(&back, "gentle_giant"), "from a save at `{start}`");
    }
    // Its stump gone, an acorn grown in its place, its quarters in stock.
    let mut world = world_at("clearing");
    world.known.extend([Species::Pine, Species::Oak]);
    assert_eq!(earned(&world), ["timber", "gentle_giant"]);
}

#[test]
fn a_favor_done_and_not_one_taken() {
    let mut world = world_at("asks");
    assert!(quests::take(&mut world, Quest::Kneeler, &mut Vec::new()));
    earns("good_neighbor", world, |world| quests::deliver(world, Quest::Kneeler, &mut Vec::new()));
}

#[test]
fn the_market_back_with_its_tables() {
    let mut world = world_at("square");
    world.known.push(Species::Maple);
    for quest in [Quest::Bench, Quest::Stalls] {
        quests::deliver(&mut world, quest, &mut Vec::new());
    }
    earns("market_day", world, |world| quests::deliver(world, Quest::Market, &mut Vec::new()));
}

#[test]
fn every_favor_takes_them_all_but_the_two_the_nursery_ended() {
    let all_but = |without: &[Quest]| {
        let mut world = world_at("market");
        world.known.push(Species::Oak);
        stand(&mut world, Some(Project::Nursery));
        world.quests.done = Quest::ALL.into_iter().filter(|quest| !without.contains(quest)).collect();
        world
    };
    // One short, whichever it is that no other waits for.
    for quest in Quest::ALL {
        assert!(!has(&all_but(&[quest]), "every_favor"), "without {quest:?}");
    }
    earns("every_favor", all_but(&[Quest::Oaks]), |world| quests::deliver(world, Quest::Oaks, &mut Vec::new()));

    // The nursery sells what the two would open, so the board has neither.
    let day = 1;
    let mut world = all_but(&[Quest::Oaks, Quest::Maples]);
    assert!(!has(&world, "every_favor"));
    world.projects.built.push((Project::Nursery, day));
    assert_eq!(quests::board(&world), []);
    assert!(has(&world, "every_favor"));
    // But one taken before it stood is still asked.
    let mut world = all_but(&[Quest::Oaks, Quest::Maples]);
    world.quests.taken.push(Quest::Oaks);
    world.projects.built.push((Project::Nursery, day));
    assert_eq!(quests::board(&world), [Quest::Oaks]);
    assert!(!has(&world, "every_favor"));
    quests::deliver(&mut world, Quest::Oaks, &mut Vec::new());
    assert!(has(&world, "every_favor"));
}

#[test]
fn the_town_whole_once_the_last_of_its_projects_stands() {
    for project in Project::ALL {
        let mut world = world_at("market");
        stand(&mut world, Some(project));
        world.projects.framed = Some(project);
        assert!(!has(&world, "town_again"), "{project:?} a bare frame");
        clock::morning(&mut world, true, &mut Vec::new());
        assert!(projects::built(&world, project) && has(&world, "town_again"), "{project:?}");
    }
}

#[test]
fn the_book_by_its_first_animal_its_animals_and_its_fish() {
    let mut world = world_at("clearing");
    find(&mut world, Entry::Fish(Fish::Minnow));
    assert_eq!(earned(&world), [""; 0], "a fish is no animal");
    earns("quiet_eyes", world, |world| find(world, Entry::Owl));

    // Each page is whole only with the last of it, whichever that is.
    let page = |entries: &[Entry], without: Entry| {
        let mut world = world_at("clearing");
        for &entry in entries.iter().filter(|&&entry| entry != without) {
            find(&mut world, entry);
        }
        world
    };
    for (name, entries) in [("naturalist", ANIMALS.to_vec()), ("angler", book::fishes())] {
        for &last in &entries {
            let mut world = page(&entries, last);
            assert!(!has(&world, name), "`{name}` without {last:?}");
            find(&mut world, last);
            assert!(has(&world, name), "`{name}` with {last:?}");
        }
    }
    earns("naturalist", page(&ANIMALS, Entry::Owl), |world| find(world, Entry::Owl));
    let minnow = Entry::Fish(Fish::Minnow);
    earns("angler", page(&book::fishes(), minnow), |world| find(world, minnow));

    // The two that are hidden.
    let mut world = world_at("clearing");
    find(&mut world, Entry::Animal(Kind::Deer));
    earns("first_light", world, |world| find(world, Entry::Animal(Kind::Stag)));
    earns("old_whiskers", world_at("clearing"), |world| find(world, Entry::Fish(Fish::OldWhiskers)));
}

#[test]
fn a_year_is_the_season_it_began_in_come_round() {
    let mut world = world_at("clearing");
    let began = seasons::now(&world);
    let year = seasons::year(&world.tuning.seasons);
    while world.clock.day < year {
        clock::morning(&mut world, true, &mut Vec::new());
        assert!(!has(&world, "four_seasons"), "day {}", world.clock.day);
    }
    earns("four_seasons", world, |world| {
        clock::morning(world, true, &mut Vec::new());
        assert_eq!((world.clock.day, seasons::now(world)), (year + 1, began));
    });
}

#[test]
fn the_vows_once_the_yard_is_back_and_not_at_their_first_word() {
    let mut world = world_at("vows");
    press(&mut world, A);
    assert!(world.ending.is_some() && !has(&world, "vows"));
    // `b` past the words, and `a` past the two pages.
    let mut steps = 0;
    while world.ending.is_some() {
        assert!(!has(&world, "vows"), "while it plays, step {steps}");
        held(&mut world, if steps % 60 == 0 { common::B } else { Input::NONE }, 1);
        steps += 1;
        assert!(steps < 6000, "the ending ends");
    }
    assert!(has(&world, "vows"));
}

#[test]
fn one_game_can_earn_all_of_them() {
    let mut world = world_at("vows");
    projects::keep_vows(&mut world);
    world.bought.extend([Item::Cow, Item::Bridge, Item::Station]);
    world.known.push(Species::Pine);
    world.planted = world_at("grove").planted;
    world.cabin.whole = true;
    world.kilns.fired = true;
    world.quests.done = Quest::ALL.into_iter().filter(|quest| !matches!(quest, Quest::Oaks | Quest::Maples)).collect();
    world.clock.day = seasons::year(&world.tuning.seasons) + 1;
    for entry in ANIMALS.into_iter().chain(book::fishes()) {
        find(&mut world, entry);
    }
    let all: Vec<_> = ACHIEVEMENTS.iter().map(|one| one.name).collect();
    assert_eq!(earned(&world), all);
}

/// A save of version 1, made before the river, the town and the book: a pine
/// felled, saplings growing and the cow bought.
#[test]
fn an_old_save_earns_what_it_shows() {
    let save = read_save::<World>(include_str!("saves/v1_homestead.json")).expect("a save file of this game");
    let world = save::load(1, Tuning::default(), &save).expect("the old save loads");
    assert_eq!(earned(&world), ["timber", "something_back", "good_company"]);
}
