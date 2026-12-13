//! The seasons (D96): the year from winter, what winter stops and fall slows,
//! the sled on the snow, the lawn, the weather and the looks.

mod common;

use common::{A, RIGHT, draw_list, held, press, world_at};
use engine::prelude::*;
use logger::hud::{hints, line};
use logger::planting::{Refusal, spot};
use logger::scenarios::{in_season, plant_spot};
use logger::seasons::{self, OUTFIT_TAG, PUDDLE_TAG, RAIN_TAG, SNOW_TAG, Season, Weather};
use logger::tips::Note;
use logger::{Event, Facing, Player, World, clock, cow, haul, lawn};

fn bar(world: &World) -> String {
    line(&hints(world))
}

/// The names of the sprites drawn with `tag`'s kind.
fn sprites(list: &DrawList, kind: &str) -> Vec<&'static str> {
    (list.commands().iter())
        .filter_map(|command| match (&command.op, command.tag) {
            (Op::Sprite { name, .. }, Some(tag)) if tag.kind == kind => Some(*name),
            _ => None,
        })
        .collect()
}

fn count(list: &DrawList, kind: &str) -> usize {
    (list.commands().iter()).filter(|command| command.tag.is_some_and(|tag| tag.kind == kind)).count()
}

/// The world at the first day of `season`, at `start`.
fn at(start: &str, season: Season) -> World {
    let mut world = world_at(start);
    in_season(&mut world, season);
    world
}

#[test]
fn a_new_game_starts_on_the_first_day_of_winter_and_the_year_turns_every_week() {
    let mut world = world_at("clearing");
    assert_eq!((world.clock.day, seasons::now(&world)), (1, Season::Winter));
    assert_eq!(clock::label(&world), "Winter 1");
    assert_eq!(seasons::left_label(&world), "Winter, 6 days left");
    let mut turns = Vec::new();
    for _ in 0..35 {
        let mut events = Vec::new();
        clock::morning(&mut world, true, &mut events);
        world.tips.queue.clear();
        logger::tips::step(&mut world, &events);
        let noticed = world.tips.queue.iter().chain(world.tips.showing.as_ref().map(|(note, _)| note));
        for note in noticed {
            if let Note::Season(season) = note {
                turns.push((world.clock.day, *season));
            }
        }
        world.tips.showing = None;
    }
    assert_eq!(
        turns,
        [(8, Season::Spring), (15, Season::Summer), (22, Season::Fall), (29, Season::Winter), (36, Season::Spring)],
        "each season's notice on its first morning"
    );
    assert_eq!((world.clock.day, clock::label(&world)), (36, "Spring 1".to_string()));
    assert_eq!(seasons::left_label(&world), "Spring, 6 days left");
}

#[test]
fn winter_ground_is_too_hard_to_plant_and_spring_takes_a_sapling() {
    let mut world = at("planting", Season::Winter);
    let here = spot(&world).expect("planting offered");
    assert_eq!(here.refused, Some(Refusal::Frozen));
    assert_eq!(bar(&world), "ground too hard to plant");
    let events = press(&mut world, A);
    assert!(matches!(events[..], [Event::PlantRefused { why: Refusal::Frozen, .. }]), "{events:?}");
    assert!(world.planted.is_empty());
    let saplings = world.saplings;
    in_season(&mut world, Season::Spring);
    let events = press(&mut world, A);
    assert!(matches!(events[..], [Event::Planted { .. }]), "{events:?}");
    assert_eq!(world.saplings, saplings - 1);
}

#[test]
fn nothing_grows_through_winter_and_spring_grows_it_again() {
    // Planted on the last day of fall, a sprout through winter's mornings.
    let mut world = at("planting", Season::Fall);
    world.clock.day += 6;
    assert_eq!(seasons::now(&world), Season::Fall);
    let events = press(&mut world, A);
    assert!(matches!(events[..], [Event::Planted { .. }]), "{events:?}");
    for _ in 0..7 {
        let mut events = Vec::new();
        clock::morning(&mut world, false, &mut events);
        assert_eq!(seasons::now(&world), Season::Winter);
        assert_eq!(world.planted[0].stage, 0, "resting on day {}", world.clock.day);
    }
    let mut events = Vec::new();
    clock::morning(&mut world, false, &mut events);
    assert_eq!(seasons::now(&world), Season::Spring);
    assert_eq!(world.planted[0].stage, 1, "a stage on spring's first morning");
}

#[test]
fn the_seed_planter_makes_no_row_in_winter() {
    let mut world = world_at("planter");
    assert!(logger::planter::can_row(&world));
    in_season(&mut world, Season::Winter);
    assert!(!logger::planter::can_row(&world));
    assert!(bar(&world).contains("ground too hard to plant"), "{}", bar(&world));
    let mut shift = RIGHT;
    shift.shift = true;
    held(&mut world, shift, 120);
    assert!(world.planted.is_empty(), "nothing planted on frozen ground");
}

#[test]
fn mown_grass_stays_mown_in_winter_and_grows_back_fast_in_summer() {
    let mut world = world_at("clearing");
    let feet = world.player.feet();
    let grass = (0..40)
        .flat_map(|dr| (0..40).map(move |dc| (dc, dr)))
        .map(|(dc, dr)| Cell::new((feet.x / 8.0) as u32 + dc, (feet.y / 8.0) as u32 + dr))
        .find(|&cell| world.map.kind(cell) == Some("grass"))
        .expect("grass near the start");
    let mown = |day| lawn::Mown { col: grass.col, row: grass.row, day, light: true };
    // Mown on winter's first day, still mown on its last morning.
    world.lawn.cells.push(mown(1));
    for _ in 0..6 {
        lawn::morning(&mut world);
        world.clock.day += 1;
    }
    lawn::morning(&mut world);
    assert_eq!(world.lawn.cells.len(), 1, "mown under the snow");
    // In summer, back on the fourth morning after.
    in_season(&mut world, Season::Summer);
    world.lawn.cells = vec![mown(world.clock.day)];
    for after in 1..=4 {
        world.clock.day += 1;
        lawn::morning(&mut world);
        assert_eq!(world.lawn.cells.is_empty(), after == 4, "{after} mornings after");
    }
}

#[test]
fn the_sled_slides_on_winter_snow_at_the_walk_s_pace() {
    let mut world = world_at("hauling");
    assert_eq!(seasons::now(&world), Season::Winter);
    assert!(cow::hauling(&world) && !haul::heavy(&world), "led loaded at the walk's pace");
    in_season(&mut world, Season::Summer);
    assert!(haul::heavy(&world), "the loaded pace off the snow");
}

/// A spot on the homestead with `kind` under ten cells running east.
fn standing_on(world: &World, kind: &str) -> Player {
    let map = &world.map;
    let cell = (2..70)
        .flat_map(|row| (2..90).map(move |col| Cell::new(col, row)))
        .find(|cell| (0..10).all(|dc| map.kind(Cell::new(cell.col + dc, cell.row)) == Some(kind)))
        .unwrap_or_else(|| panic!("ten cells of {kind}"));
    let mut player = Player::on_cell(map, cell);
    player.facing = Facing::Right;
    player
}

#[test]
fn in_fall_wet_ground_slows_the_walk_to_two_steps_in_three_and_the_road_does_not() {
    for (kind, season, moved) in [
        ("dirt", Season::Fall, 40),
        ("grass", Season::Fall, 40),
        ("gravel", Season::Fall, 60),
        ("dirt", Season::Summer, 60),
        ("dirt", Season::Winter, 60),
    ] {
        let mut world = at("clearing", season);
        world.player = standing_on(&world, kind);
        let from = world.player.body.x;
        held(&mut world, RIGHT, 60);
        assert_eq!(world.player.body.x - from, moved, "a second on {kind} in {season:?}");
    }
}

#[test]
fn fall_rains_with_puddles_winter_snows_and_summer_is_clear() {
    let tuning = world_at("clearing").tuning.seasons;
    assert_eq!(seasons::weather_on(&tuning, 1), Weather::Snow, "the first day of winter snows");
    assert_eq!(seasons::weather_on(&tuning, 22), Weather::Rain, "the first day of fall rains");
    assert!((8..22).all(|day| seasons::weather_on(&tuning, day) == Weather::Clear));
    let snowy = (1..8).filter(|&day| seasons::weather_on(&tuning, day) == Weather::Snow).count();
    assert!((2..=6).contains(&snowy), "{snowy} snowy days of winter's 7");

    let mut fall = at("clearing", Season::Fall);
    held(&mut fall, Input::NONE, 20);
    let list = draw_list(&fall);
    assert!(count(&list, RAIN_TAG) > 10, "rain falls");
    assert!(count(&list, PUDDLE_TAG) > 10, "puddles in the yard");
    assert_eq!(count(&list, SNOW_TAG), 0);
    // Under the rain, the day's light is a grey, not white.
    assert_ne!(seasons::day_ambient(&fall), Color::WHITE);

    let mut winter = at("clearing", Season::Winter);
    held(&mut winter, Input::NONE, 20);
    let list = draw_list(&winter);
    assert!(count(&list, SNOW_TAG) > 10, "snow falls");
    assert_eq!((count(&list, RAIN_TAG), count(&list, PUDDLE_TAG)), (0, 0));

    let mut summer = at("clearing", Season::Summer);
    held(&mut summer, Input::NONE, 20);
    let list = draw_list(&summer);
    assert_eq!((count(&list, RAIN_TAG), count(&list, SNOW_TAG), count(&list, PUDDLE_TAG)), (0, 0, 0));
    assert_eq!(seasons::day_ambient(&summer), Color::WHITE);
}

#[test]
fn the_trees_the_ground_and_the_logger_s_clothes_follow_the_season() {
    for season in Season::ALL {
        let world = at("maple", season);
        let list = draw_list(&world);
        let trees = sprites(&list, logger::trees::TREE_TAG);
        let (pine, maple) = match season {
            Season::Winter => ("pine_winter", "maple_winter"),
            Season::Spring => ("pine", "maple_spring"),
            Season::Summer => ("pine", "maple"),
            Season::Fall => ("pine", "maple_fall"),
        };
        assert!(trees.contains(&pine) && trees.contains(&maple), "{season:?}: {trees:?}");
        // The ground is graded and the logger dressed, but for summer, which
        // is the art as drawn.
        let graded = |kind| count(&list, kind) > 0;
        let summer = season == Season::Summer;
        assert_eq!(graded(seasons::GROUND_LAYER_TAG), !summer, "{season:?}'s ground");
        assert_eq!(graded(OUTFIT_TAG), !summer, "{season:?}'s clothes");
        assert_eq!(seasons::outfit(season).is_empty(), summer);
    }
    // Every season's outfit differs from every other's.
    for (i, a) in Season::ALL.iter().enumerate() {
        for b in &Season::ALL[i + 1..] {
            assert_ne!(seasons::outfit(*a), seasons::outfit(*b), "{a:?} and {b:?}");
        }
    }
}

#[test]
fn the_logger_is_dressed_in_town_too() {
    let world = world_at("town");
    let list = draw_list(&world);
    assert!(count(&list, OUTFIT_TAG) > 0, "winter's clothes in town");
    assert!(count(&list, SNOW_TAG) > 0, "and the snow falls there");
}

#[test]
fn the_planting_spot_is_found_in_any_season() {
    let world = world_at("clearing");
    assert!(plant_spot(&world, Facing::Up).is_some());
}
