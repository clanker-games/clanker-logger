//! Fishing (D101): the rod at the hardware store, a cast only facing water
//! with empty hands, the wait, the bite and the strike, a bite missed, the
//! line reeled in, the catch's card and its release, what bites where and
//! when, the town's one fish after dusk, the same catch every run, the rod,
//! the bobber and the card drawn, and the catch kept in the book in a save.

use crate::common;

use common::{A, B, DOWN, LEFT, draw_list, held, index_of, press, world_at};
use engine::prelude::*;
use logger::book::{self, Entry};
use logger::clock::Part;
use logger::fishing::{self, BOBBER_TAG, CARD, CARD_ID, Cast, Fish, ROD_TAG, State, Water};
use logger::hud::{self, HUD_TAG};
use logger::save;
use logger::scenarios::in_season;
use logger::seasons::Season;
use logger::shop::for_sale;
use logger::water::WATER_KIND;
use logger::{Event, Item, Store, World};

fn bar(world: &World) -> String {
    hud::line(&hud::hints(world))
}

/// The line's own events of `events`: the animals call, bolt and are watched
/// meanwhile (D36, D101), and a test of the line leaves those out.
fn mine(events: Vec<Event>) -> Vec<Event> {
    (events.into_iter())
        .filter(|event| match event {
            Event::Cast { .. }
            | Event::ReeledIn
            | Event::Bite { .. }
            | Event::FishCaught { .. }
            | Event::FishAway { .. }
            | Event::Released { .. } => true,
            Event::Discovered { entry } => entry.is_fish(),
            _ => false,
        })
        .collect()
}

/// The fish in the book.
fn caught(world: &World) -> Vec<book::Found> {
    world.book.found.iter().copied().filter(|found| found.entry.is_fish()).collect()
}

/// Steps with nothing held until an event `wanted` comes, at most `most`:
/// every event of those steps.
fn until(world: &mut World, most: u32, wanted: impl Fn(&Event) -> bool) -> Vec<Event> {
    let mut events = Vec::new();
    for _ in 0..most {
        events.extend(held(world, Input::NONE, 1));
        if events.iter().any(&wanted) {
            return events;
        }
    }
    panic!("nothing in {most} steps: {events:?}");
}

/// The longest a bite may take, in steps, and a bite's own length.
fn longest(world: &World) -> u32 {
    let tuning = &world.tuning.fishing;
    ((tuning.wait[1].max(tuning.town_wait[1]) + 1.0) * 60.0) as u32
}

fn bite_steps(world: &World) -> u32 {
    (world.tuning.fishing.bite * 60.0).round() as u32
}

/// The fish and length on the line at a bite.
fn on_line(world: &World) -> (Fish, u32) {
    match world.fishing {
        Some(Cast { state: State::Bite { fish, cm, .. }, .. }) => (fish, cm),
        other => panic!("no bite: {other:?}"),
    }
}

#[test]
fn the_hardware_store_sells_the_rod_and_without_it_nothing_is_cast() {
    let town = world_at("town");
    assert!(for_sale(&town, Store::Hardware).contains(&Item::Rod));
    assert_eq!(Item::Rod.store(), Some(Store::Hardware));
    // By the pond with no rod, `a` casts nothing.
    let mut world = world_at("fishing");
    world.bought.retain(|&item| item != Item::Rod);
    assert_eq!(fishing::spot(&world), None);
    assert!(!bar(&world).contains("cast"));
    let events = press(&mut world, A);
    assert!(world.fishing.is_none(), "{events:?}");
    assert!(!events.iter().any(|event| matches!(event, Event::Cast { .. })));
}

#[test]
fn a_casts_the_line_onto_the_water_ahead_and_the_logger_waits() {
    let mut world = world_at("fishing");
    assert_eq!(bar(&world), "Z cast");
    let feet = world.player.feet();
    let (at, water) = fishing::spot(&world).expect("water ahead");
    assert_eq!(water, Water::Pond);
    let events = mine(held(&mut world, A, 1));
    assert_eq!(events, [Event::Cast { x: at.x, y: at.y }]);
    let cast = world.fishing.expect("a line out");
    assert_eq!((cast.at, cast.water), (at, Water::Pond));
    assert!(matches!(cast.state, State::Waiting { .. }));
    // The bobber is on water, straight ahead, no further than the cast.
    let cell = world.map.cell_at(at).expect("on the map");
    assert_eq!(world.map.kind(cell), Some(WATER_KIND));
    let reach = 8.0 * (world.tuning.fishing.cast + 2) as f32;
    let straight = (at.x - feet.x).abs() < 8.0 || (at.y - feet.y).abs() < 8.0;
    assert!(at.distance(feet) <= reach && straight, "{at:?} from {feet:?}");
    assert!(fishing::waiting(&world));
    assert_eq!(bar(&world), "waiting for a bite  Z reel in");
    // Saplings in hand change nothing: the water takes the line, not a tree.
    let mut planter = world_at("fishing");
    planter.saplings = 5;
    assert_eq!(bar(&planter), "Z cast");
    assert!(mine(held(&mut planter, A, 1)).iter().any(|event| matches!(event, Event::Cast { .. })));
    // They stand: `a` held on casts nothing more and the feet stay.
    held(&mut world, A, 30);
    assert_eq!(world.player.feet(), feet);
    assert!(fishing::waiting(&world));
}

#[test]
fn a_b_or_an_arrow_reels_the_line_in() {
    for input in [A, B, LEFT, DOWN] {
        let mut world = world_at("fishing");
        press(&mut world, A);
        let feet = world.player.feet();
        let events = mine(held(&mut world, input, 1));
        assert_eq!(events, [Event::ReeledIn], "{input:?}");
        assert!(world.fishing.is_none());
        assert_eq!(world.player.feet(), feet, "the press only reels in");
        world.check_invariants().expect("sound");
    }
}

#[test]
fn a_bite_struck_lands_the_fish_shows_its_card_and_lets_it_go() {
    let mut world = world_at("fishing");
    press(&mut world, A);
    let most = longest(&world);
    let events = mine(until(&mut world, most, |event| matches!(event, Event::Bite { .. })));
    let (fish, cm) = on_line(&world);
    assert_eq!(events, [Event::Bite { fish }]);
    assert!(fishing::biting(&world, Water::Pond).iter().any(|&(biting, _)| biting == fish), "{fish:?} bites here now");
    let [lo, hi] = fish.cm();
    assert!((lo..=hi).contains(&cm), "{fish:?} of {cm} cm");
    assert_eq!(bar(&world), "Z strike!");
    // The strike: the first of its kind is new to the book, and its longest.
    let events = mine(held(&mut world, A, 1));
    assert_eq!(
        events,
        [Event::Discovered { entry: Entry::Fish(fish) }, Event::FishCaught { fish, cm, new: true, best: true }]
    );
    let found = *book::found(&world, Entry::Fish(fish)).expect("in the book");
    assert_eq!((found.count, found.best, found.day), (1, cm, world.clock.day));
    assert_eq!(bar(&world), "Z let it go");
    // The card, in screen space over the world and under the hint bar.
    held(&mut world, Input::NONE, 1);
    let list = draw_list(&world);
    let card = index_of(&list, HUD_TAG, CARD_ID);
    let commands = list.commands();
    assert!(card > index_of(&list, ROD_TAG, 0), "the card over the rod");
    let texts: Vec<&str> = (commands.iter())
        .filter(|command| command.tag.is_some_and(|tag| tag.kind == HUD_TAG && tag.id == CARD_ID))
        .filter_map(|command| match &command.op {
            Op::Text { text, .. } => Some(text.as_str()),
            _ => None,
        })
        .collect();
    assert_eq!(texts, [fish.name(), &format!("{cm} cm"), "New in the book"]);
    for command in commands.iter().filter(|c| c.tag.is_some_and(|tag| tag.kind == HUD_TAG && tag.id == CARD_ID)) {
        if let Op::Text { pos, text, .. } = &command.op {
            assert!(CARD.contains_rect(Rect::new(pos.x, pos.y, 8.0 * text.len() as f32, 8.0)), "`{text}` in the card");
        }
    }
    assert!(!commands.iter().any(|c| c.tag.is_some_and(|tag| tag.kind == BOBBER_TAG)), "the line is in");
    // `a` lets it go: nothing is kept but the book's line.
    let before = (world.money, world.stock.clone(), world.arms);
    let events = mine(held(&mut world, A, 1));
    assert_eq!(events, [Event::Released { fish }]);
    assert!(world.fishing.is_none());
    assert_eq!((world.money, world.stock.clone(), world.arms), before);
    assert_eq!(bar(&world), "Z cast");
}

#[test]
fn the_card_lets_the_fish_go_by_itself_after_a_while() {
    let mut world = world_at("fishing");
    press(&mut world, A);
    let most = longest(&world);
    until(&mut world, most, |event| matches!(event, Event::Bite { .. }));
    let (fish, _) = on_line(&world);
    held(&mut world, A, 1);
    let card = (world.tuning.fishing.card * 60.0).round() as u32;
    let events = mine(held(&mut world, Input::NONE, card - 1));
    assert_eq!(events, [], "the card stays its while");
    assert_eq!(mine(held(&mut world, Input::NONE, 1)), [Event::Released { fish }]);
}

#[test]
fn a_bite_missed_gets_away_and_the_line_stays_out_for_the_next() {
    let mut world = world_at("fishing");
    press(&mut world, A);
    let most = longest(&world);
    until(&mut world, most, |event| matches!(event, Event::Bite { .. }));
    let (fish, _) = on_line(&world);
    let bite = bite_steps(&world);
    assert_eq!(mine(held(&mut world, Input::NONE, bite - 1)), []);
    assert_eq!(mine(held(&mut world, Input::NONE, 1)), [Event::FishAway { fish }]);
    assert!(fishing::waiting(&world) && caught(&world).is_empty());
    // Another comes to the same cast.
    until(&mut world, most, |event| matches!(event, Event::Bite { .. }));
    let (next, cm) = on_line(&world);
    assert_eq!(mine(held(&mut world, A, 1)).last(), Some(&Event::FishCaught { fish: next, cm, new: true, best: true }));
}

#[test]
fn a_second_of_a_kind_counts_and_only_a_longer_one_is_the_best() {
    let mut world = world_at("fishing");
    let mut events = Vec::new();
    assert_eq!(book::record(&mut world, Entry::Fish(Fish::Perch), 20, &mut events), (true, true));
    assert_eq!(book::record(&mut world, Entry::Fish(Fish::Perch), 18, &mut events), (false, false));
    assert_eq!(book::record(&mut world, Entry::Fish(Fish::Perch), 27, &mut events), (false, true));
    assert_eq!(events, [Event::Discovered { entry: Entry::Fish(Fish::Perch) }], "found once");
    let found = book::found(&world, Entry::Fish(Fish::Perch)).expect("in the book");
    assert_eq!((found.count, found.best), (3, 27));
    world.check_invariants().expect("the book is sound");
}

#[test]
fn every_fish_bites_somewhere_sometime_and_only_there() {
    let seasons = Season::ALL;
    let parts = [Part::Day, Part::Dusk, Part::Night, Part::Dawn];
    let waters = [Water::Pond, Water::River, Water::Town];
    let bites = |fish: Fish, water: Water| {
        seasons.iter().any(|&season| parts.iter().any(|&part| [false, true].iter().any(|&rain| fish.weight(water, season, part, rain) > 0)))
    };
    for fish in Fish::ALL {
        assert!(waters.iter().any(|&water| bites(fish, water)), "{fish:?} bites nowhere");
        let [lo, hi] = fish.cm();
        assert!(lo > 0 && lo < hi, "{fish:?}");
    }
    // Each water has its own.
    for fish in [Fish::Bluegill, Fish::Perch, Fish::Bass, Fish::Catfish, Fish::Carp] {
        assert!(bites(fish, Water::Pond) && !bites(fish, Water::River) && !bites(fish, Water::Town), "{fish:?}");
    }
    for fish in [Fish::BrookTrout, Fish::RainbowTrout, Fish::Salmon, Fish::Pike, Fish::Eel] {
        assert!(bites(fish, Water::River) && !bites(fish, Water::Pond) && !bites(fish, Water::Town), "{fish:?}");
    }
    assert!(bites(Fish::Minnow, Water::Pond) && bites(Fish::Minnow, Water::River));
    assert!(bites(Fish::OldWhiskers, Water::Town) && !bites(Fish::OldWhiskers, Water::Pond));
    // The season, the hour and the rain matter.
    assert_eq!(Fish::Salmon.weight(Water::River, Season::Summer, Part::Day, false), 0);
    assert!(Fish::Salmon.weight(Water::River, Season::Fall, Part::Day, false) > 0);
    assert_eq!(Fish::Catfish.weight(Water::Pond, Season::Summer, Part::Day, false), 0);
    assert!(Fish::Catfish.weight(Water::Pond, Season::Summer, Part::Night, false) > 0);
    assert_eq!(Fish::Eel.weight(Water::River, Season::Fall, Part::Day, false), 0);
    assert!(Fish::Eel.weight(Water::River, Season::Fall, Part::Day, true) > 0);
    assert_eq!(Fish::OldWhiskers.weight(Water::Town, Season::Summer, Part::Day, false), 0);
    // Whatever the water at home, the season and the hour, something bites.
    for water in [Water::Pond, Water::River] {
        for season in seasons {
            for part in parts {
                assert!(Fish::ALL.iter().any(|fish| fish.weight(water, season, part, false) > 0), "{water:?} {season:?} {part:?}");
            }
        }
    }
    // Names and frames are each fish's own.
    for (index, fish) in Fish::ALL.into_iter().enumerate() {
        assert_eq!(fish.frame(), index as u32);
        assert!(Fish::ALL.iter().filter(|other| other.name() == fish.name()).count() == 1);
    }
}

#[test]
fn winter_leaves_the_pond_its_perch_and_minnows() {
    // A new game is in winter (D96).
    let mut world = world_at("fishing");
    in_season(&mut world, Season::Winter);
    let biting: Vec<Fish> = fishing::biting(&world, Water::Pond).into_iter().map(|(fish, _)| fish).collect();
    assert_eq!(biting, [Fish::Minnow, Fish::Perch]);
    in_season(&mut world, Season::Spring);
    let biting: Vec<Fish> = fishing::biting(&world, Water::Pond).into_iter().map(|(fish, _)| fish).collect();
    assert_eq!(biting, [Fish::Minnow, Fish::Bluegill, Fish::Perch]);
}

#[test]
fn the_river_has_its_own_fish() {
    let mut world = world_at("fishing_river");
    let (_, water) = fishing::spot(&world).expect("water ahead");
    assert_eq!(water, Water::River);
    press(&mut world, A);
    let most = longest(&world);
    until(&mut world, most, |event| matches!(event, Event::Bite { .. }));
    let (fish, _) = on_line(&world);
    assert!(fish.weight(Water::River, Season::Spring, Part::Day, false) > 0, "{fish:?}");
    assert!(matches!(fish, Fish::Minnow | Fish::BrookTrout | Fish::Pike), "{fish:?}");
}

#[test]
fn the_towns_pond_holds_old_whiskers_who_bites_only_after_dusk() {
    // At dusk, a long wait and then the one fish.
    let mut world = world_at("fishing_town");
    assert_eq!(bar(&world), "Z cast");
    assert_eq!(fishing::spot(&world).map(|(_, water)| water), Some(Water::Town));
    press(&mut world, A);
    let most = longest(&world);
    until(&mut world, most, |event| matches!(event, Event::Bite { .. }));
    let (fish, cm) = on_line(&world);
    assert_eq!(fish, Fish::OldWhiskers);
    let events = held(&mut world, A, 1);
    assert!(events.contains(&Event::FishCaught { fish, cm, new: true, best: true }), "{events:?}");
    // By day nothing bites there, however long the line is out.
    let mut world = world_at("fishing_town");
    world.clock.tick = 60 * 60;
    world.town.folk = logger::folk::settle(&world, world.clock.tick);
    assert!(fishing::biting(&world, Water::Town).is_empty());
    press(&mut world, A);
    let events = held(&mut world, Input::NONE, 2 * most);
    assert!(!events.iter().any(|event| matches!(event, Event::Bite { .. })), "{events:?}");
    assert!(fishing::waiting(&world), "the line waits on");
}

#[test]
fn nothing_is_cast_with_full_hands_from_a_seat_or_away_from_water() {
    // Away from the water.
    let world = {
        let mut world = world_at("clearing");
        world.bought.push(Item::Rod);
        world
    };
    assert_eq!(fishing::spot(&world), None);
    // With a piece in the arms, by the pond.
    let mut world = world_at("fishing");
    world.bought.push(Item::Workshop);
    world.arms = Some(logger::Armful { good: logger::Good::Stool, count: 1 });
    assert_eq!(fishing::spot(&world), None);
    let events = press(&mut world, A);
    assert!(world.fishing.is_none(), "{events:?}");
    // Turned from the water.
    let mut world = world_at("fishing");
    world.player.facing = match world.player.facing {
        logger::Facing::Left => logger::Facing::Right,
        logger::Facing::Right => logger::Facing::Left,
        logger::Facing::Up => logger::Facing::Down,
        logger::Facing::Down => logger::Facing::Up,
    };
    assert_eq!(fishing::spot(&world), None);
}

#[test]
fn the_same_cast_lands_the_same_fish_every_run() {
    let run = || {
        let mut world = world_at("fishing");
        press(&mut world, A);
        let most = longest(&world);
        until(&mut world, most, |event| matches!(event, Event::Bite { .. }));
        held(&mut world, A, 1);
        world
    };
    let (first, second) = (run(), run());
    assert_eq!(first, second);
    // And the cast takes nothing from the orders' draws or the animals'.
    let mut fished = world_at("fishing");
    let mut idle = world_at("fishing");
    press(&mut fished, A);
    held(&mut fished, Input::NONE, 120);
    held(&mut idle, Input::NONE, 122);
    assert_eq!(fished.rng, idle.rng);
    assert_eq!(fished.orders, idle.orders);
}

#[test]
fn the_rod_the_line_and_the_bobber_are_drawn_and_the_bobber_dips_at_a_bite() {
    let mut world = world_at("fishing");
    assert!(!draw_list(&world).commands().iter().any(|c| c.tag.is_some_and(|tag| tag.kind == ROD_TAG)));
    press(&mut world, A);
    // Thrown, it flies out over the logger, then lies on the water (D112).
    let list = draw_list(&world);
    let Op::Sprite { pos, .. } = &list.commands()[index_of(&list, BOBBER_TAG, 0)].op else { panic!() };
    assert!(pos.distance(world.fishing.expect("a line out").at) > 8.0, "in the air");
    held(&mut world, Input::NONE, fishing::FLY_STEPS);
    let list = draw_list(&world);
    let (rod, line, bobber) = (index_of(&list, ROD_TAG, 0), index_of(&list, ROD_TAG, 1), index_of(&list, BOBBER_TAG, 0));
    let player = index_of(&list, logger::player::PLAYER_TAG, 0);
    assert!(player < rod && rod < line && line < bobber, "over the logger");
    let cast = world.fishing.expect("a line out");
    let Op::Sprite { name, frame, pos, .. } = &list.commands()[bobber].op else { panic!("the bobber is a sprite") };
    assert_eq!((*name, *frame), ("bobber", 0));
    assert!(pos.distance(cast.at) <= 1.0);
    // At a bite it is under.
    let most = longest(&world);
    until(&mut world, most, |event| matches!(event, Event::Bite { .. }));
    let list = draw_list(&world);
    let Op::Sprite { frame, pos, .. } = &list.commands()[index_of(&list, BOBBER_TAG, 0)].op else { panic!() };
    assert_eq!((*frame, *pos), (1, cast.at + vec2(0.0, 1.0)));
}

#[test]
fn the_book_keeps_a_catch_in_a_save_and_a_line_out_is_let_go() {
    let mut world = world_at("fishing");
    press(&mut world, A);
    let most = longest(&world);
    until(&mut world, most, |event| matches!(event, Event::Bite { .. }));
    let (fish, cm) = on_line(&world);
    press(&mut world, A);
    press(&mut world, A);
    // A line out as the save is made.
    press(&mut world, A);
    assert!(fishing::waiting(&world));
    let kept = save::kept(&world);
    assert_eq!(kept.book, world.book);
    assert_eq!(caught(&world).len(), 1);
    let loaded = World::load(3, logger::Tuning::default(), &Save::of(&kept)).expect("the save loads");
    loaded.check_invariants().expect("sound");
    assert!(loaded.fishing.is_none());
    let found = book::found(&loaded, Entry::Fish(fish)).expect("kept");
    assert_eq!((found.count, found.best), (1, cm));
    assert!(logger::shop::owned(&loaded, Item::Rod));
    // A save from before the book loads with it empty.
    let mut old = kept.clone();
    old.book = book::Book::default();
    let loaded = World::load(3, logger::Tuning::default(), &Save::of(&old)).expect("an older save loads");
    assert!(loaded.book.found.is_empty());
}
