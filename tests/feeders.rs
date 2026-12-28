//! What draws the animals (D101): the bird feeder, the salt lick and the
//! corn trough sold at the farm and set down, none of their animals without
//! one and so many for each up to three, a cardinal flying to the feeder, a
//! turkey to the trough by day and a raccoon after dusk, all gone once it is
//! picked up, the white stag at first light with a lick, a moose only for
//! one over the river, and the new animals where they live: ducks on the
//! water, herons at its edge, bears in the hills, none of the three in
//! winter.

use crate::common;

use common::{held, world_at};
use engine::prelude::*;
use logger::animals::{self, HILLS, Kind, MAX_LURES, SHORE, STAG_LINGERS};
use logger::book::Entry;
use logger::clock::Part;
use logger::decor;
use logger::scenarios::{FEEDERS, in_season, set_down, yard_block};
use logger::seasons::Season;
use logger::shop::for_sale;
use logger::water::WATER_KIND;
use logger::{Event, Good, Item, Store, World, giants, river};

fn the(world: &World, kind: Kind) -> Vec<&animals::Animal> {
    world.wildlife.animals.iter().filter(|animal| animal.kind == kind).collect()
}

/// The middle of the cells of the `good` set down.
fn lure(world: &World, good: Good) -> Vec2 {
    let decor = world.yard.placed.iter().find(|decor| decor.good == good).expect("set down");
    let cells = decor.cells();
    cells.iter().fold(Vec2::ZERO, |sum, &cell| sum + world.map.cell_rect(cell).center()) / cells.len() as f32
}

/// Whether an animal of `kind` stands calm within `near` pixels of `at`.
fn calm_near(world: &World, kind: Kind, at: Vec2, near: f32) -> bool {
    the(world, kind).iter().any(|animal| animal.calm() && animal.at.distance(at) < near)
}

/// Steps with nothing held until `done`, at most `most`: the steps taken and
/// every event of them.
fn until(world: &mut World, most: u32, done: impl Fn(&World) -> bool) -> (u32, Vec<Event>) {
    let mut events = Vec::new();
    for step in 0..most {
        if done(world) {
            return (step, events);
        }
        events.extend(held(world, Input::NONE, 1));
    }
    panic!("not in {most} steps");
}

fn discovered(events: &[Event], entry: Entry) -> bool {
    events.contains(&Event::Discovered { entry })
}

#[test]
fn the_farm_sells_the_feeder_the_lick_and_the_trough_and_each_is_set_down() {
    let town = world_at("town");
    for good in [Good::BirdFeeder, Good::SaltLick, Good::CornTrough] {
        assert!(for_sale(&town, Store::Farm).contains(&Item::Garden(good)), "{good:?}");
        assert!(logger::garden::GOODS.contains(&good));
    }
    assert_eq!((Good::BirdFeeder.size(), Good::SaltLick.size(), Good::CornTrough.size()), ((1, 1), (1, 1), (2, 1)));
    // Set down, each stands solid on its cells, and is drawn.
    let world = world_at("feeders");
    let block = yard_block(&world_at("decorating")).expect("the yard's block");
    for &(good, col, row) in FEEDERS {
        let corner = Cell::new(block.col + col, block.row + row);
        let placed = world.yard.placed.iter().find(|decor| decor.good == good).expect("set down");
        assert_eq!(placed.cell, corner, "{good:?}");
        for cell in placed.cells() {
            assert!(world.map.is_solid(cell), "{good:?} is solid at {cell}");
        }
    }
    let list = common::draw_list(&world);
    for name in ["bird_feeder", "salt_lick", "corn_trough"] {
        let drawn = list.commands().iter().any(|command| matches!(&command.op, Op::Sprite { name: sprite, .. } if *sprite == name));
        assert!(drawn, "{name} is drawn");
    }
    world.check_invariants().expect("sound");
}

#[test]
fn none_of_their_animals_come_without_one_and_so_many_for_each_up_to_three() {
    let mut bare = world_at("glass");
    for kind in [Kind::Cardinal, Kind::Turkey, Kind::Raccoon, Kind::Stag] {
        for part in [Part::Day, Part::Dusk, Part::Night, Part::Dawn] {
            assert_eq!(animals::want(&bare, kind, part), 0, "{kind:?} at {part:?}");
        }
        assert!(the(&bare, kind).is_empty());
    }
    held(&mut bare, Input::NONE, 600);
    assert!(the(&bare, Kind::Cardinal).is_empty() && the(&bare, Kind::Turkey).is_empty());
    // With one of each set down.
    let mut world = world_at("feeders");
    let tuning = world.tuning.animals.clone();
    assert_eq!(animals::want(&world, Kind::Cardinal, Part::Day), tuning.cardinal.day as usize);
    assert_eq!(animals::want(&world, Kind::Cardinal, Part::Night), 0);
    assert_eq!(animals::want(&world, Kind::Turkey, Part::Day), tuning.turkey.day as usize);
    assert_eq!(animals::want(&world, Kind::Raccoon, Part::Day), 0);
    assert_eq!(animals::want(&world, Kind::Raccoon, Part::Night), tuning.raccoon.night as usize);
    assert!(tuning.cardinal.day > 0 && tuning.turkey.day > 0 && tuning.raccoon.night > 0);
    // They are there from the start.
    assert_eq!(the(&world, Kind::Cardinal).len(), tuning.cardinal.day as usize);
    // More feeders bring more, up to three feeders' worth.
    let block = yard_block(&world_at("decorating")).expect("the yard's block");
    for col in [4, 8, 9, 12] {
        set_down(&mut world, Good::BirdFeeder, Cell::new(block.col + col, block.row + 5));
    }
    assert_eq!(animals::lures(&world, Kind::Cardinal).len(), 5);
    assert_eq!(animals::want(&world, Kind::Cardinal, Part::Day), MAX_LURES * tuning.cardinal.day as usize);
    // What each good draws.
    assert_eq!(Kind::Cardinal.lures(), [Good::BirdFeeder]);
    assert_eq!(Kind::Turkey.lures(), [Good::CornTrough]);
    assert_eq!(Kind::Raccoon.lures(), [Good::CornTrough]);
    assert_eq!(Kind::Stag.lures(), [Good::SaltLick]);
    assert!(Kind::Deer.lures().contains(&Good::SaltLick) && Kind::Bird.lures().contains(&Good::BirdFeeder));
    assert!(Kind::Fox.lures().is_empty());
}

#[test]
fn a_cardinal_flies_to_the_feeder_and_is_watched_from_the_bench() {
    let mut world = world_at("watching");
    let feeder = lure(&world, Good::BirdFeeder);
    let (steps, events) = until(&mut world, 30 * 60, |world| calm_near(world, Kind::Cardinal, feeder, 34.0));
    assert!(steps > 0, "it came from somewhere");
    assert!(events.iter().all(|event| !matches!(event, Event::Startled { kind: Kind::Cardinal, .. })), "sitting frightens none");
    // From the bench, in view, it goes in the book.
    let mut events = events;
    events.extend(until(&mut world, 30 * 60, |world| logger::book::found(world, Entry::Animal(Kind::Cardinal)).is_some()).1);
    assert!(discovered(&events, Entry::Animal(Kind::Cardinal)));
}

#[test]
fn a_turkey_comes_to_the_trough_by_day_and_a_raccoon_after_dusk() {
    let mut world = world_at("watching");
    let trough = lure(&world, Good::CornTrough);
    until(&mut world, 150 * 60, |world| calm_near(world, Kind::Turkey, trough, 34.0));
    assert!(the(&world, Kind::Raccoon).is_empty(), "no raccoon by day");
    // After dusk the raccoons come.
    world.clock.tick = world.tuning.clock.bounds()[0];
    until(&mut world, 30 * 60, |world| !the(world, Kind::Raccoon).is_empty());
    until(&mut world, 150 * 60, |world| calm_near(world, Kind::Raccoon, trough, 34.0));
    world.check_invariants().expect("sound");
}

#[test]
fn picked_up_again_its_animals_leave() {
    let mut world = world_at("feeders");
    assert!(!the(&world, Kind::Cardinal).is_empty());
    let index = world.yard.placed.iter().position(|decor| decor.good == Good::BirdFeeder).expect("the feeder");
    let feeder = world.yard.placed[index].clone();
    decor::pick_up(&mut world, index, &mut Vec::new());
    assert_eq!(world.arms, Some(logger::Armful { good: Good::BirdFeeder, count: 1 }));
    assert!(!feeder.cells().iter().any(|&cell| world.map.is_solid(cell)));
    assert_eq!(animals::want(&world, Kind::Cardinal, Part::Day), 0);
    until(&mut world, 30 * 60, |world| the(world, Kind::Cardinal).is_empty());
    held(&mut world, Input::NONE, 300);
    assert!(the(&world, Kind::Cardinal).is_empty(), "and none come back");
}

#[test]
fn the_white_stag_comes_to_a_lick_at_first_light_only() {
    let mut world = world_at("feeders");
    let [dusk, _, dawn, morning] = world.tuning.clock.bounds();
    // Mid-morning, none, and none comes.
    // The start is first light, and it is there; put the day on without it.
    assert_eq!(the(&world, Kind::Stag).len(), 1);
    world.wildlife.animals.retain(|animal| animal.kind != Kind::Stag);
    world.clock.tick = dusk / 2;
    assert_eq!(animals::want(&world, Kind::Stag, Part::Day), 0);
    held(&mut world, Input::NONE, 300);
    assert!(the(&world, Kind::Stag).is_empty());
    // At dawn, one, however many licks.
    world.clock.tick = dawn;
    assert_eq!(animals::want(&world, Kind::Stag, Part::Dawn), world.tuning.animals.stag.day as usize);
    let block = yard_block(&world_at("decorating")).expect("the yard's block");
    set_down(&mut world, Good::SaltLick, Cell::new(block.col + 12, block.row + 5));
    assert_eq!(animals::want(&world, Kind::Stag, Part::Dawn), 1);
    until(&mut world, 5 * 60, |world| the(world, Kind::Stag).len() == 1);
    let stag = the(&world, Kind::Stag)[0].at;
    let licks = animals::lures(&world, Kind::Stag);
    assert!(licks.iter().any(|lick| lick.distance(stag) <= animals::LURE_RING[1] + 1.0), "it comes in near a lick");
    // It stays into the morning's first minute, and no longer is one wanted.
    assert!(animals::first_light(&world, Part::Dawn));
    world.clock.tick = STAG_LINGERS - 1;
    assert_eq!(animals::want(&world, Kind::Stag, Part::Day), 1);
    world.clock.tick = STAG_LINGERS;
    assert_eq!(animals::want(&world, Kind::Stag, Part::Day), 0);
    assert!(morning > dawn);
    // Without a lick, none at dawn.
    let mut bare = world_at("glass");
    bare.clock.tick = dawn;
    held(&mut bare, Input::NONE, 300);
    assert!(the(&bare, Kind::Stag).is_empty());
}

#[test]
fn a_moose_comes_only_to_a_lick_over_the_river() {
    // A lick on the homestead draws none.
    let world = world_at("feeders");
    assert!(animals::lures(&world, Kind::Moose).is_empty());
    assert_eq!(animals::lures(&world, Kind::Deer).len(), 2, "the deer come to the lick and the trough");
    // On the far bank it does.
    let mut world = world_at("maple");
    in_season(&mut world, Season::Spring);
    world.bought.push(Item::Workshop);
    let feet = world.player.feet();
    let here = world.map.cell_at(feet).expect("on the map");
    assert!(river::far_bank(&world.map, here));
    let cell = (2..12)
        .flat_map(|far| [(far, 0), (-far, 0), (0, far), (0, -far)])
        .map(|(dx, dy)| Cell::new((here.col as i32 + dx) as u32, (here.row as i32 + dy) as u32))
        .find(|&cell| river::far_bank(&world.map, cell) && decor::refusal(&world, &[cell]).is_none())
        .expect("a cell for the lick");
    set_down(&mut world, Good::SaltLick, cell);
    assert_eq!(animals::lures(&world, Kind::Moose).len(), 1);
    // The moose are all over the river, whatever is set down.
    for moose in the(&world, Kind::Moose) {
        let cell = world.map.cell_at(moose.at).expect("on the map");
        assert!(river::far_bank(&world.map, cell), "{moose:?}");
    }
}

#[test]
fn the_new_animals_live_where_they_belong_and_three_of_them_not_in_winter() {
    // A new game is in winter: no duck, heron or bear.
    let winter = world_at("clearing");
    assert_eq!(logger::seasons::now(&winter), Season::Winter);
    for kind in [Kind::Duck, Kind::Heron, Kind::Bear] {
        assert!(the(&winter, kind).is_empty(), "{kind:?} in winter");
        assert_eq!(animals::want(&winter, kind, Part::Day), 0);
    }
    assert_eq!(the(&winter, Kind::Squirrel).len(), winter.tuning.animals.squirrel.day as usize);
    assert_eq!(the(&winter, Kind::Moose).len(), winter.tuning.animals.moose.day as usize);
    // In spring they are back, each where it lives.
    let mut world = world_at("glass");
    let tuning = world.tuning.animals.clone();
    assert_eq!(the(&world, Kind::Duck).len(), tuning.duck.day as usize);
    assert!(!the(&world, Kind::Heron).is_empty() && !the(&world, Kind::Bear).is_empty());
    let on_water = |world: &World, at: Vec2| world.map.cell_at(at).and_then(|cell| world.map.kind(cell)) == Some(WATER_KIND);
    for duck in the(&world, Kind::Duck) {
        assert!(on_water(&world, duck.at), "{duck:?} is on the water");
    }
    for heron in the(&world, Kind::Heron) {
        let reach = Rect::new(heron.at.x - SHORE, heron.at.y - SHORE, 2.0 * SHORE, 2.0 * SHORE);
        assert!(world.map.cells_in(reach).iter().any(|(_, kind)| *kind == WATER_KIND), "{heron:?} is by the water");
        assert!(animals::room(&world.map, Kind::Heron, heron.at), "{heron:?} stands on the bank");
    }
    for bear in the(&world, Kind::Bear) {
        let near = giants::SITES.iter().any(|&site| world.map.cell_rect(giants::trunk_of(site)).center().distance(bear.at) < HILLS);
        assert!(near, "{bear:?} is in the hills");
    }
    for moose in the(&world, Kind::Moose) {
        let cell = world.map.cell_at(moose.at).expect("on the map");
        assert!(river::far_bank(&world.map, cell), "{moose:?}");
    }
    // A minute on, the ducks are still on the water, and paddle about it.
    let before: Vec<Vec2> = the(&world, Kind::Duck).iter().map(|duck| duck.at).collect();
    held(&mut world, Input::NONE, 60 * 60);
    let after: Vec<Vec2> = the(&world, Kind::Duck).iter().map(|duck| duck.at).collect();
    for &at in &after {
        assert!(on_water(&world, at), "a duck at {at:?} left the water");
    }
    assert!(before != after, "they swim");
    // Every kind has its sprite, and only the duck no shadow.
    let list = common::draw_list(&world);
    assert!(list.commands().iter().any(|command| matches!(&command.op, Op::Sprite { .. })));
    for kind in Kind::ALL {
        assert!(!kind.sprite().is_empty());
        assert_eq!(kind.shadow_frame().is_none(), kind.swims(), "{kind:?}");
    }
}

#[test]
fn each_season_has_an_animal_of_its_own() {
    let own = [
        ("winter", Season::Winter, Kind::SnowHare),
        ("spring", Season::Spring, Kind::Fawn),
        ("summer", Season::Summer, Kind::Turtle),
        ("fall", Season::Fall, Kind::Goose),
    ];
    for (start, season, kind) in own {
        let world = world_at(start);
        assert_eq!(logger::seasons::now(&world), season);
        assert_eq!(kind.season(), Some(season));
        for (_, _, other) in own {
            let count = the(&world, other).len();
            let want = if other == kind { world.tuning.animals.of(other).day as usize } else { 0 };
            assert_eq!(count, want, "{other:?} in {season:?}");
            assert_eq!(animals::want(&world, other, Part::Day), want);
        }
        assert!(world.tuning.animals.of(kind).day > 0);
    }
    // Every other kind keeps to no one season.
    assert_eq!(Kind::ALL.iter().filter(|kind| kind.season().is_some()).count(), 4);
    // The geese are on the water and the turtles at its edge.
    let fall = world_at("fall");
    for goose in the(&fall, Kind::Goose) {
        let cell = fall.map.cell_at(goose.at).expect("on the map");
        assert_eq!(fall.map.kind(cell), Some(WATER_KIND), "{goose:?}");
    }
    let summer = world_at("summer");
    for turtle in the(&summer, Kind::Turtle) {
        let reach = Rect::new(turtle.at.x - SHORE, turtle.at.y - SHORE, 2.0 * SHORE, 2.0 * SHORE);
        assert!(summer.map.cells_in(reach).iter().any(|(_, kind)| *kind == WATER_KIND), "{turtle:?}");
    }
    // The season turns: winter's hares go where no one sees, and the fawns come.
    let mut world = world_at("winter");
    let hares = the(&world, Kind::SnowHare).len();
    in_season(&mut world, Season::Spring);
    held(&mut world, Input::NONE, 20 * 60);
    assert!(the(&world, Kind::SnowHare).len() < hares / 2, "the hares out of view are gone");
    assert!(the(&world, Kind::Fawn).len() >= 8, "a fawn a second comes in");
    assert!(the(&world, Kind::Duck).len() >= 8, "and the ducks are back");
    world.check_invariants().expect("sound");
}
