//! The book (D101): nothing found by walking past, an animal found once it
//! is watched from a seat, each one counted once, one that bolts or leaves
//! the view watched over again, at night only what stands in a light, the
//! owl by its hoot, the wary ones bolting from a seat too, the map screen's
//! two pages and their rows, every line fitting, the first find told above
//! the hint bar, and the book sound and kept in a save.

use crate::common;

use common::{A, B, DOWN, LEFT, RIGHT, UP, draw_list, held, hold, press, tuning_at, world_at};
use engine::prelude::*;
use logger::animals::{self, Doing, Kind, Voice};
use logger::book::{self, ANIMALS, BOOK_ID, Entry, FIND_TAG, Found, ROWS};
use logger::fishing::Fish;
use logger::hud::{self, HUD_TAG};
use logger::overview::{OVERVIEW_ID, PANEL, Page};
use logger::save;
use logger::scenarios::{BOOK, set_down};
use logger::tips::{self, Tip};
use logger::{Event, Good, Tuning, World};

const START: Input = Input { start: true, ..Input::NONE };

fn bar(world: &World) -> String {
    hud::line(&hud::hints(world))
}

/// The world at `start` with no animals but those a test adds, which stay.
fn alone(start: &str) -> World {
    let mut tuning: Tuning = tuning_at(start);
    for kind in Kind::ALL {
        let kind = tuning.animals.of_mut(kind);
        kind.day = 0;
        kind.night = 0;
    }
    let mut world = World::new(1, tuning);
    for kind in Kind::ALL {
        let kind = world.tuning.animals.of_mut(kind);
        kind.day = 99;
        kind.night = 99;
    }
    world.tuning.animals.arrive_every = u32::MAX;
    world
}

/// An animal of `kind` standing calm `offset` from the logger's feet, for a
/// long while.
fn stand(world: &mut World, kind: Kind, offset: Vec2) -> u32 {
    let at = animals::room_near(&world.map, kind, world.player.feet() + offset).expect("room for it");
    let id = animals::add(world, kind, at);
    let animal = world.wildlife.animals.iter_mut().find(|animal| animal.id == id).expect("added");
    animal.doing = Doing::Idle { left: 36_000 };
    id
}

fn animal(world: &World, id: u32) -> &animals::Animal {
    world.wildlife.animals.iter().find(|animal| animal.id == id).expect("the animal")
}

fn animal_mut(world: &mut World, id: u32) -> &mut animals::Animal {
    world.wildlife.animals.iter_mut().find(|animal| animal.id == id).expect("the animal")
}

/// The entries `events` put in the book.
fn discovered(events: &[Event]) -> Vec<Entry> {
    (events.iter())
        .filter_map(|event| match event {
            Event::Discovered { entry } => Some(*entry),
            _ => None,
        })
        .collect()
}

fn watch_steps(world: &World) -> u32 {
    (world.tuning.book.watch * 60.0).round() as u32
}

/// The text the book's page draws, in order.
fn page_texts(world: &World) -> Vec<String> {
    let list = draw_list(world);
    (list.commands().iter())
        .filter(|command| command.tag.is_some_and(|tag| tag.kind == HUD_TAG && tag.id == BOOK_ID))
        .filter_map(|command| match &command.op {
            Op::Text { text, .. } => Some(text.to_string()),
            _ => None,
        })
        .collect()
}

#[test]
fn walking_past_an_animal_finds_nothing_and_watching_it_from_a_seat_does() {
    let mut world = alone("feeders");
    let deer = stand(&mut world, Kind::Deer, vec2(70.0, 30.0));
    // Standing there, however long, is not watching.
    assert!(!book::watching(&world));
    let events = held(&mut world, Input::NONE, 600);
    assert_eq!(discovered(&events), []);
    assert_eq!((animal(&world, deer).watched, animal(&world, deer).logged), (0, false));
    assert!(world.book.found.is_empty());
    // Sitting on the bench is: after a while the deer is in the book.
    let events = press(&mut world, A);
    assert!(events.iter().any(|event| matches!(event, Event::Sat { .. })), "{events:?}");
    assert!(book::watching(&world));
    let need = watch_steps(&world);
    let events = held(&mut world, Input::NONE, need - 3);
    assert_eq!(discovered(&events), [], "not yet");
    let events = held(&mut world, Input::NONE, 3);
    assert_eq!(discovered(&events), [Entry::Animal(Kind::Deer)]);
    let day = world.clock.day;
    assert_eq!(book::found(&world, Entry::Animal(Kind::Deer)), Some(&Found { entry: Entry::Animal(Kind::Deer), day, count: 1, best: 0 }));
    // The same deer is counted once, however long it is watched.
    held(&mut world, Input::NONE, 4 * need);
    assert_eq!(book::found(&world, Entry::Animal(Kind::Deer)).map(|found| found.count), Some(1));
    // Another is one more, and nothing new.
    stand(&mut world, Kind::Deer, vec2(-70.0, 40.0));
    let events = held(&mut world, Input::NONE, need + 1);
    assert_eq!(discovered(&events), []);
    assert_eq!(book::found(&world, Entry::Animal(Kind::Deer)).map(|found| found.count), Some(2));
}

#[test]
fn an_animal_that_bolts_or_leaves_the_view_is_watched_over_again() {
    let mut world = alone("watching");
    let rabbit = stand(&mut world, Kind::Rabbit, vec2(-60.0, 40.0));
    let need = watch_steps(&world);
    held(&mut world, Input::NONE, need / 2);
    assert_eq!(animal(&world, rabbit).watched, need / 2);
    // It runs a moment: the watch starts over.
    animal_mut(&mut world, rabbit).doing = Doing::Flee { away: vec2(0.0, 0.0), left: 9, cornered: true };
    held(&mut world, Input::NONE, 1);
    assert_eq!(animal(&world, rabbit).watched, 0);
    animal_mut(&mut world, rabbit).doing = Doing::Idle { left: 36_000 };
    let events = held(&mut world, Input::NONE, need - 1);
    assert_eq!(discovered(&events), []);
    // Out of the view it is not watched at all.
    let at = animal(&world, rabbit).at;
    let far = animals::room_near(&world.map, Kind::Rabbit, world.player.feet() + vec2(0.0, 160.0)).expect("grass south");
    assert!(!book::sight(&world).contains(far));
    animal_mut(&mut world, rabbit).at = far;
    let events = held(&mut world, Input::NONE, 2 * need);
    assert_eq!((discovered(&events), animal(&world, rabbit).watched), (vec![], 0));
    // Back in view and left alone, it is found.
    animal_mut(&mut world, rabbit).at = at;
    let events = held(&mut world, Input::NONE, need);
    assert_eq!(discovered(&events), [Entry::Animal(Kind::Rabbit)]);
}

#[test]
fn at_night_only_what_stands_in_a_light_is_watched() {
    let mut world = alone("watching");
    let [_, night, dawn, _] = world.tuning.clock.bounds();
    world.clock.tick = (night + dawn) / 2;
    let lantern = world.tuning.clock.lantern_radius;
    // A raccoon inside the lantern's light, a deer in the dark.
    let near = stand(&mut world, Kind::Raccoon, vec2(-20.0, 26.0));
    let far = stand(&mut world, Kind::Deer, vec2(80.0, 36.0));
    let feet = world.player.feet();
    assert!(animal(&world, near).at.distance(feet) < lantern && animal(&world, far).at.distance(feet) > lantern);
    let need = watch_steps(&world);
    let events = held(&mut world, Input::NONE, 3 * need);
    assert_eq!(discovered(&events), [Entry::Animal(Kind::Raccoon)]);
    assert_eq!(animal(&world, far).watched, 0);
    // A lamp post set down by the deer lights it.
    let cell = world.map.cell_at(animal(&world, far).at + vec2(10.0, 0.0)).expect("on the map");
    set_down(&mut world, Good::Lamp, cell);
    let events = held(&mut world, Input::NONE, need + 1);
    assert_eq!(discovered(&events), [Entry::Animal(Kind::Deer)]);
    // By day the dark is no matter.
    let mut world = alone("watching");
    stand(&mut world, Kind::Deer, vec2(80.0, 36.0));
    let events = held(&mut world, Input::NONE, need + 1);
    assert_eq!(discovered(&events), [Entry::Animal(Kind::Deer)]);
}

#[test]
fn the_owl_is_found_by_its_hoot_heard_from_a_seat_and_not_on_foot() {
    let hoot = |event: &Event| matches!(event, Event::Called { voice: Voice::Hoot, .. });
    let night = |start: &str| {
        let mut world = alone(start);
        let [_, night, dawn, _] = world.tuning.clock.bounds();
        world.clock.tick = night + (dawn - night) / 8;
        world
    };
    // On foot, a hoot is only heard.
    let mut world = night("feeders");
    let most = (world.tuning.animals.hoot[1] * 60.0) as u32 + 60;
    let mut events = Vec::new();
    for _ in 0..most {
        events = held(&mut world, Input::NONE, 1);
        if events.iter().any(hoot) {
            break;
        }
    }
    assert!(events.iter().any(hoot), "the owl hoots at night");
    assert!(book::found(&world, Entry::Owl).is_none());
    // From the bench it goes in the book, in the step it is heard.
    let mut world = night("watching");
    let mut events = Vec::new();
    for _ in 0..most {
        events = held(&mut world, Input::NONE, 1);
        if events.iter().any(hoot) {
            break;
        }
    }
    assert_eq!(discovered(&events), [Entry::Owl]);
    assert_eq!(book::found(&world, Entry::Owl).map(|found| (found.count, found.best)), Some((1, 0)));
}

#[test]
fn the_wary_ones_bolt_from_a_seat_too_and_the_rest_stay_calm() {
    let mut world = alone("watching");
    let deer = stand(&mut world, Kind::Deer, vec2(36.0, 30.0));
    let moose = stand(&mut world, Kind::Moose, vec2(-90.0, 30.0));
    let feet = world.player.feet();
    let tuning = world.tuning.animals.clone();
    assert!(animal(&world, deer).at.distance(feet) < tuning.deer.shy, "the deer is nearer than it is shy");
    assert!(animal(&world, moose).at.distance(feet) < tuning.moose.shy);
    for kind in [Kind::Moose, Kind::Bear, Kind::Stag] {
        assert!(kind.wary() && tuning.of(kind).shy > 100.0, "{kind:?}");
    }
    let events = held(&mut world, Input::NONE, 30);
    assert!(events.contains(&Event::Startled { animal: moose, kind: Kind::Moose }), "{events:?}");
    assert!(!events.contains(&Event::Startled { animal: deer, kind: Kind::Deer }));
    assert!(animal(&world, deer).calm());
    // From far enough the moose stands to be watched.
    let mut world = alone("watching");
    let moose = stand(&mut world, Kind::Moose, vec2(-134.0, 30.0));
    assert!(animal(&world, moose).at.distance(world.player.feet()) > tuning.moose.shy);
    let need = watch_steps(&world);
    let events = held(&mut world, Input::NONE, need + 1);
    assert_eq!(discovered(&events), [Entry::Animal(Kind::Moose)]);
}

#[test]
fn the_map_screen_turns_to_the_books_pages_and_picks_their_rows() {
    let mut world = world_at("fishing");
    hold(&mut world, START, 1);
    hold(&mut world, Input::NONE, 1);
    let open = world.overview.expect("the map screen");
    assert_eq!((open.page, open.row), (Page::Map, 0));
    assert_eq!(bar(&world), "Enter/X close  <> page");
    assert!(page_texts(&world).is_empty(), "the map has no page of the book");
    let tick = world.clock.tick;
    // Right: the animals.
    press(&mut world, RIGHT);
    assert_eq!(world.overview.map(|open| (open.page, open.row)), Some((Page::Animals, 0)));
    assert_eq!(bar(&world), "Enter/X close  <> page  ^v pick");
    // Up and down pick a row, round the ends.
    press(&mut world, DOWN);
    press(&mut world, DOWN);
    assert_eq!(world.overview.map(|open| open.row), Some(2));
    press(&mut world, UP);
    press(&mut world, UP);
    press(&mut world, UP);
    assert_eq!(world.overview.map(|open| open.row), Some(ANIMALS.len() as u32 - 1));
    press(&mut world, DOWN);
    assert_eq!(world.overview.map(|open| open.row), Some(0));
    // Right again: the fish, from its first row.
    press(&mut world, DOWN);
    press(&mut world, RIGHT);
    assert_eq!(world.overview.map(|open| (open.page, open.row)), Some((Page::Fish, 0)));
    for _ in 0..Fish::ALL.len() {
        press(&mut world, DOWN);
    }
    assert_eq!(world.overview.map(|open| open.row), Some(0));
    // The town's page (D118) is past the fish, and past it the map.
    press(&mut world, RIGHT);
    assert_eq!(world.overview.map(|open| (open.page, open.row)), Some((Page::Town, 0)));
    press(&mut world, RIGHT);
    assert_eq!(world.overview.map(|open| open.page), Some(Page::Map));
    press(&mut world, LEFT);
    press(&mut world, LEFT);
    assert_eq!(world.overview.map(|open| open.page), Some(Page::Fish));
    world.check_invariants().expect("sound");
    // The world stood still under it, and `b` closes it.
    assert_eq!(world.clock.tick, tick);
    press(&mut world, B);
    assert!(world.overview.is_none());
    // It opens on the map again.
    hold(&mut world, START, 1);
    assert_eq!(world.overview.map(|open| open.page), Some(Page::Map));
}

#[test]
fn a_page_lists_what_is_found_by_name_and_the_rest_as_unknown() {
    let mut world = world_at("book");
    assert_eq!(world.overview.map(|open| open.page), Some(Page::Animals));
    let found: Vec<Entry> = BOOK.to_vec();
    let texts = page_texts(&world);
    // The mark, then each row in view: a name or ???; then that there are
    // more below.
    assert!(ANIMALS.len() > ROWS, "the animals' page scrolls");
    assert_eq!(texts[0], ">");
    let rows: Vec<&str> = texts[1..=ROWS].iter().map(String::as_str).collect();
    let expected: Vec<&str> =
        ANIMALS[..ROWS].iter().map(|entry| if found.contains(entry) { entry.name() } else { "???" }).collect();
    assert_eq!(rows, expected);
    assert_eq!(rows.iter().filter(|&&row| row != "???").count(), 4);
    assert_eq!(texts[ROWS + 1], "v");
    // The first row, the deer, is found: its name, where to look, its count.
    let detail: Vec<&str> = texts[ROWS + 2..].iter().map(String::as_str).collect();
    let day = format!("First on day {}", world.clock.day);
    assert_eq!(detail, ["Deer", "Woods and clearings,", "day and night.", day.as_str(), "Watched 1", "Watch from a seat or with binoculars."]);
    // The top line counts them.
    let list = draw_list(&world);
    let top: Vec<String> = (list.commands().iter())
        .filter(|command| command.tag.is_some_and(|tag| tag.kind == HUD_TAG && tag.id == OVERVIEW_ID))
        .filter_map(|command| match &command.op {
            Op::Text { text, .. } => Some(text.to_string()),
            _ => None,
        })
        .collect();
    assert_eq!(top, ["Map", "Animals", "Fish", "Town", "4/18"]);
    // The second row is not: a hint of where to look, and no name.
    press(&mut world, DOWN);
    let texts = page_texts(&world);
    let detail: Vec<&str> = texts[ROWS + 2..].iter().map(String::as_str).collect();
    assert_eq!(detail, ["?", "???", "Grass anywhere, in", "hops.", "Not watched yet", "Watch from a seat or with binoculars."]);
    // Up from the first row is the last: the list has scrolled to its foot,
    // with more above and none below.
    press(&mut world, UP);
    press(&mut world, UP);
    assert_eq!(world.overview.map(|open| open.row), Some(ANIMALS.len() as u32 - 1));
    let texts = page_texts(&world);
    let shown: Vec<&str> = texts[..=ROWS].iter().map(String::as_str).filter(|&text| text != ">").collect();
    assert_eq!(shown.len(), ROWS);
    assert_eq!(texts[ROWS + 1], "^");
    assert_eq!(texts[ROWS + 2], "?", "the goose is not found");
    assert_eq!(book::top(ANIMALS.len(), ANIMALS.len() - 1), ANIMALS.len() - ROWS);
    assert_eq!((book::top(ANIMALS.len(), 0), book::top(ANIMALS.len(), ROWS - 2), book::top(ANIMALS.len(), ROWS - 1)), (0, 0, 1));
    assert_eq!(book::top(Fish::ALL.len(), Fish::ALL.len() - 1), 0, "the fish all fit");
    press(&mut world, DOWN);
    press(&mut world, DOWN);
    // The fish: a caught one has its longest.
    press(&mut world, RIGHT);
    press(&mut world, DOWN);
    press(&mut world, DOWN);
    let texts = page_texts(&world);
    let detail: Vec<&str> = texts[Fish::ALL.len() + 1..].iter().map(String::as_str).collect();
    let cm = format!("Longest {} cm", Fish::Perch.cm()[0] + 3);
    assert_eq!(detail, ["Perch", "The pond, all year.", day.as_str(), "Caught 5", cm.as_str(), "Cast the rod facing water."]);
}

#[test]
fn every_entry_has_its_own_name_and_fits_its_page() {
    let mut world = world_at("book");
    let all: Vec<Entry> = ANIMALS.into_iter().chain(book::fishes()).collect();
    assert_eq!(all.len(), 30);
    // Every kind of animal has its place, and the owl.
    for kind in Kind::ALL {
        assert!(ANIMALS.contains(&Entry::Animal(kind)), "{kind:?}");
    }
    assert!(ANIMALS.contains(&Entry::Owl));
    for &entry in &all {
        assert_eq!(all.iter().filter(|other| other.name() == entry.name()).count(), 1, "{entry:?}");
        assert!(entry.name().len() <= 13, "{entry:?}");
        let hint: Vec<&str> = entry.hint().split('\n').collect();
        assert!(hint.len() <= 3 && hint.iter().all(|line| line.len() <= 21 && !line.is_empty()), "{entry:?}: {hint:?}");
    }
    // With everything found, every row of both pages is drawn inside the panel.
    world.book.found = all.iter().map(|&entry| Found { entry, day: 1, count: 12, best: if entry.is_fish() { 126 } else { 0 } }).collect();
    world.check_invariants().expect("sound");
    for page in [Page::Animals, Page::Fish] {
        for row in 0..page.entries().len() as u32 {
            world.overview = Some(logger::overview::Overview { steps: 0, page, row, scroll: 0 });
            let list = draw_list(&world);
            let mut texts = 0;
            for command in list.commands().iter().filter(|c| c.tag.is_some_and(|tag| tag.kind == HUD_TAG && tag.id == BOOK_ID)) {
                match &command.op {
                    Op::Text { pos, text, .. } => {
                        texts += 1;
                        let glyphs = Rect::new(pos.x, pos.y, 8.0 * text.len() as f32, 8.0);
                        assert!(PANEL.contains_rect(glyphs), "`{text}` at {pos:?} on {page:?}");
                    }
                    Op::Rect { rect, .. } => assert!(PANEL.contains_rect(*rect), "{rect:?}"),
                    _ => {}
                }
            }
            assert!(texts > page.entries().len().min(ROWS), "{page:?} row {row}");
        }
    }
}

#[test]
fn the_first_find_is_told_above_the_hint_bar_with_where_the_book_is() {
    let tip = |world: &World| tips::shown(world).map(|hints| hud::line(&hints)).unwrap_or_default();
    let mut world = alone("watching");
    stand(&mut world, Kind::Deer, vec2(70.0, 30.0));
    let need = watch_steps(&world);
    assert_eq!(tip(&world), "");
    held(&mut world, Input::NONE, need + 1);
    assert_eq!(tip(&world), "New in the book: Deer");
    assert!(world.tips.seen.contains(&Tip::Book));
    // Then, once, where the book is.
    let shows = (world.tuning.hud.tip_seconds * 60.0).round() as u32;
    held(&mut world, Input::NONE, shows + 2);
    assert_eq!(tip(&world), "Enter then > for the book");
    held(&mut world, Input::NONE, shows + 2);
    assert_eq!(tip(&world), "");
    // The next find is told, the book's place not again.
    stand(&mut world, Kind::Rabbit, vec2(-60.0, 40.0));
    held(&mut world, Input::NONE, need + 1);
    assert_eq!(tip(&world), "New in the book: Rabbit");
    held(&mut world, Input::NONE, shows + 2);
    assert_eq!(tip(&world), "");
    // A second deer is nothing new.
    stand(&mut world, Kind::Deer, vec2(-70.0, 30.0));
    held(&mut world, Input::NONE, need + 1);
    assert_eq!(tip(&world), "");
}

#[test]
fn the_book_is_sound_and_kept_in_a_save() {
    let mut world = alone("watching");
    stand(&mut world, Kind::Deer, vec2(70.0, 30.0));
    stand(&mut world, Kind::Turkey, vec2(-60.0, 40.0));
    let need = watch_steps(&world);
    held(&mut world, Input::NONE, need + 1);
    assert_eq!(world.book.found.len(), 2);
    let kept = save::kept(&world);
    assert_eq!(kept.book, world.book);
    let loaded = World::load(3, logger::Tuning::default(), &Save::of(&kept)).expect("the save loads");
    loaded.check_invariants().expect("sound");
    assert_eq!(loaded.book, world.book);
    // Found twice, found on a day to come, or an animal with a length: none is sound.
    let mut twice = world.clone();
    twice.book.found.push(world.book.found[0]);
    assert!(twice.check_invariants().is_err());
    let mut early = world.clone();
    early.book.found[0].day = world.clock.day + 1;
    assert!(early.check_invariants().is_err());
    let mut long = world.clone();
    long.book.found[0].best = 30;
    assert!(long.check_invariants().is_err());
}

#[test]
fn a_first_find_slides_in_a_card_with_its_picture_and_the_next_waits_its_turn() {
    let mut world = world_at("menagerie");
    let shown = |world: &World| {
        let list = draw_list(world);
        list.tagged(FIND_TAG).find_map(|command| match &command.op {
            Op::Sprite { name, .. } => Some(name.to_string()),
            _ => None,
        })
    };
    assert_eq!(shown(&world), None);
    let mut found = Vec::new();
    for _ in 0..200 {
        found.extend(discovered(&held(&mut world, Input::NONE, 1)));
        if !found.is_empty() {
            break;
        }
    }
    held(&mut world, Input::NONE, 60);
    let kinds: Vec<String> = (found.iter())
        .filter_map(|entry| match entry {
            Entry::Animal(kind) => Some(kind.sprite().to_string()),
            _ => None,
        })
        .collect();
    assert_eq!(shown(&world), Some(kinds[0].clone()));
    held(&mut world, Input::NONE, logger::fx::FIND_STEPS);
    assert_eq!(shown(&world), Some(kinds[1].clone()), "then the next of {kinds:?}");
}
