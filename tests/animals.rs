//! The forest's animals (D36): they are there at the start, keep to the grass
//! and cross the dirt and gravel between (D61),
//! bolt from the logger and from a blow of a tool, a bird flying off and coming
//! down further on, never stop the logger, lie down or leave for the night and
//! come back by day, and draw from no `Rng` but their own.

use crate::common;

use common::{A, RIGHT, draw_list, held, index_of, tuning_at, world_at};
use engine::prelude::*;
use logger::animals::{
    ANIMAL_SHADOW_TAG, ANIMAL_TAG, Animal, Doing, FLYING_TAG, Kind, Voice, add, body_rect,
    arrival, clear_way, feet_rect, frame, ground_near, on_ground, room,
};
use logger::camera::view;
use logger::clock::{self, Part};
use logger::planting::ahead;
use logger::scenarios::WILDLIFE;
use logger::{Event, Tuning, World};

fn the(world: &World, kind: Kind) -> Vec<&Animal> {
    (world.wildlife.animals.iter()).filter(|animal| animal.kind == kind).collect()
}

fn animal(world: &World, id: u32) -> &Animal {
    (world.wildlife.animals.iter())
        .find(|animal| animal.id == id)
        .unwrap_or_else(|| panic!("no animal {id}"))
}

/// The id of the one `kind` the `wildlife` start stands near the logger.
fn placed(world: &World, kind: Kind) -> u32 {
    let index = WILDLIFE.iter().position(|(k, _)| *k == kind).expect("a placed kind");
    world.wildlife.animals[index].id
}

/// The tuning at `start` with no animals but those a test adds.
fn empty(start: &str) -> Tuning {
    let mut tuning = tuning_at(start);
    for kind in Kind::ALL {
        let kind = tuning.animals.of_mut(kind);
        kind.day = 0;
        kind.night = 0;
    }
    tuning
}

/// The world at `start` with no animals but those a test adds, which stay: no
/// kind is over its count, and none arrive.
fn alone(start: &str) -> World {
    let mut world = World::new(1, empty(start));
    let animals = &mut world.tuning.animals;
    for kind in [&mut animals.deer, &mut animals.rabbit, &mut animals.fox, &mut animals.bird] {
        kind.day = 99;
        kind.night = 99;
    }
    animals.arrive_every = u32::MAX;
    world
}

fn startled(events: &[Event], id: u32) -> bool {
    (events.iter()).any(|event| matches!(event, Event::Startled { animal, .. } if *animal == id))
}

#[test]
fn the_woods_have_their_animals_from_the_start_on_grass_and_none_near_the_logger() {
    let world = world_at("clearing");
    let tuning = &world.tuning.animals;
    // A new game is in winter (D96), with no duck, heron or bear, and those
    // a feeder brings wait for one (D101).
    for kind in Kind::ALL {
        let want = match kind {
            Kind::Duck | Kind::Heron | Kind::Bear => 0,
            Kind::Cardinal | Kind::Turkey | Kind::Raccoon | Kind::Stag => 0,
            // Winter's own is the snow hare; the other seasons' wait for theirs.
            Kind::Fawn | Kind::Turtle | Kind::Goose => 0,
            _ => tuning.of(kind).day as usize,
        };
        assert_eq!(the(&world, kind).len(), want, "{kind:?} by day");
    }
    let feet = world.player.feet();
    for animal in &world.wildlife.animals {
        assert!(on_ground(&world.map, animal.at), "{animal:?} is on grass");
        assert!(animal.at.distance(feet) > tuning.of(animal.kind).shy, "{animal:?} is calm");
    }
    // At night, no birds; the deer are there, lying down.
    let night = world_at("night");
    assert!(the(&night, Kind::Bird).is_empty());
    assert_eq!(the(&night, Kind::Deer).len(), tuning.deer.night as usize);
    assert_eq!(the(&night, Kind::Fox).len(), tuning.fox.night as usize);
}

#[test]
fn the_animals_leave_the_orders_and_the_ids_of_everything_else_alone() {
    let with = world_at("pieces");
    let without = World::new(1, empty("pieces"));
    assert!(!with.wildlife.animals.is_empty() && without.wildlife.animals.is_empty());
    assert_eq!(with.orders, without.orders, "the orders' draws are the same");
    assert_eq!(with.rng, without.rng);
    assert_eq!(with.ids, without.ids);
    assert_eq!(with.trunks, without.trunks);
}

/// A deer's walk straight across a road (D61): from grass `far` pixels one
/// side of a cell of `road` in the homestead to grass as far the other side,
/// across or up and down, with room all the way.
fn across(world: &World, road: &str, far: f32) -> Option<(Vec2, Vec2)> {
    let map = &world.map;
    (0..70).flat_map(|row| (0..100).map(move |col| Cell { col, row })).find_map(|cell| {
        if map.kind(cell) != Some(road) {
            return None;
        }
        let middle = map.cell_rect(cell).center();
        [vec2(far, 0.0), vec2(0.0, far)].into_iter().find_map(|way| {
            let (from, to) = (middle - way, middle + way);
            let grass = |at| arrival(map, Kind::Deer, at);
            (grass(from) && grass(to) && clear_way(map, Kind::Deer, from, to)).then_some((from, to))
        })
    })
}

#[test]
fn animals_cross_dirt_and_gravel_to_the_next_grass_and_arrive_on_grass() {
    for road in ["dirt", "gravel"] {
        let mut world = alone("clearing");
        let (from, to) = across(&world, road, 28.0).unwrap_or_else(|| panic!("a way across {road}"));
        let deer = add(&mut world, Kind::Deer, from);
        world.wildlife.animals.last_mut().unwrap().doing = Doing::Walk { to };
        for _ in 0..600 {
            held(&mut world, Input::NONE, 1);
            let at = animal(&world, deer).at;
            assert!(room(&world.map, Kind::Deer, at), "the deer has room on {road} at {at:?}");
            if !matches!(animal(&world, deer).doing, Doing::Walk { .. }) {
                break;
            }
        }
        assert_eq!(animal(&world, deer).at, to, "the deer crossed the {road} to the grass");
    }
    let world = world_at("clearing");
    for animal in &world.wildlife.animals {
        let cells = world.map.cells_in(feet_rect(animal.at));
        assert!(cells.iter().all(|(_, kind)| *kind == "grass"), "{animal:?} arrived on grass");
    }
}

#[test]
fn an_animal_left_alone_grazes_and_wanders_on_grass() {
    let mut world = world_at("wildlife");
    let deer = placed(&world, Kind::Deer);
    world.wildlife.animals[0].doing = Doing::Idle { left: 1 };
    let from = animal(&world, deer).at;
    let mut walked = false;
    for _ in 0..600 {
        held(&mut world, Input::NONE, 1);
        let animal = animal(&world, deer);
        assert!(on_ground(&world.map, animal.at), "the deer keeps to grass: {animal:?}");
        walked |= matches!(animal.doing, Doing::Walk { .. });
    }
    assert!(walked, "the deer set off to wander");
    let roam = world.tuning.animals.deer.roam;
    assert!(animal(&world, deer).at != from, "it moved");
    assert!(animal(&world, deer).at.distance(from) <= roam * 10.0, "and kept near");
}

#[test]
fn walking_up_to_a_deer_startles_it_and_it_bolts_away_on_grass() {
    let mut world = world_at("wildlife");
    let deer = placed(&world, Kind::Deer);
    let shy = world.tuning.animals.deer.shy;
    let mut events = Vec::new();
    // Walk toward it until it bolts.
    for _ in 0..240 {
        let toward = animal(&world, deer).at - world.player.feet();
        let input = Input {
            right: toward.x > 2.0,
            left: toward.x < -2.0,
            down: toward.y > 2.0,
            up: toward.y < -2.0,
            ..Input::NONE
        };
        events.extend(held(&mut world, input, 1));
        if startled(&events, deer) {
            break;
        }
    }
    assert!(startled(&events, deer), "the deer was startled");
    let near = animal(&world, deer).at.distance(world.player.feet());
    assert!(near < shy + 2.0, "it was startled as the logger came within its {shy}: {near}");
    assert!(animal(&world, deer).fleeing());
    // Standing still now, the logger watches it bolt away.
    let events = held(&mut world, Input::NONE, 30);
    let far = animal(&world, deer).at.distance(world.player.feet());
    assert!(far > near + 10.0, "it ran off: {near} to {far}");
    assert!(on_ground(&world.map, animal(&world, deer).at));
    assert!(!startled(&events, deer) || far < shy, "one startle a bolt");
}

#[test]
fn a_bird_flies_off_in_an_arc_and_comes_down_on_grass_further_on() {
    let mut world = alone("wildlife");
    let feet = world.player.feet();
    let spot = ground_near(&world.map, feet + vec2(-10.0, 14.0)).expect("grass");
    let bird = add(&mut world, Kind::Bird, spot);
    let events = held(&mut world, Input::NONE, 1);
    assert_eq!(events[0], Event::Startled { animal: bird, kind: Kind::Bird });
    assert!(
        matches!(events[1..], [Event::Called { animal: Some(id), voice: Voice::Alarm, .. }] if id == bird),
        "and gives its alarm as it goes: {events:?}"
    );
    assert!(animal(&world, bird).flying());
    let tuning = world.tuning.animals.clone();
    let steps = (tuning.bird.flee * 60.0) as u32;
    held(&mut world, Input::NONE, steps / 2);
    let height = animal(&world, bird).height(&tuning);
    assert!((height - tuning.fly_height).abs() < 1.0, "halfway, it is at its height: {height}");
    let list = draw_list(&world);
    let flying = &list.commands()[index_of(&list, FLYING_TAG, bird)];
    let last_figure = (list.commands().iter())
        .rposition(|c| c.tag.is_some_and(|t| t.kind == logger::PLAYER_TAG))
        .expect("the logger");
    assert!(index_of(&list, FLYING_TAG, bird) > last_figure, "drawn over the figures");
    assert!(matches!(flying.op, Op::Sprite { frame: 2 | 3, .. }), "its wings beat");
    held(&mut world, Input::NONE, steps);
    let landed = animal(&world, bird);
    assert!(!landed.flying(), "it came down");
    assert!(on_ground(&world.map, landed.at));
    assert!(landed.at.distance(feet) > spot.distance(feet) + 20.0, "further from the logger");
}

#[test]
fn a_blow_of_the_axe_startles_an_animal_out_of_sight_of_the_logger() {
    let mut world = alone("ready_to_fell");
    let feet = world.player.feet();
    let tuning = world.tuning.animals.clone();
    // A fox beyond its shy but within a blow's reach.
    let at = (1..40)
        .flat_map(|turn| {
            let way = Vec2::from_angle(turn as f32 * 0.16);
            [64.0, 70.0, 76.0].map(|far| feet + way * far)
        })
        .find(|&at| on_ground(&world.map, at) && at.distance(feet) > tuning.fox.shy + 2.0)
        .expect("grass within a blow's reach");
    let fox = add(&mut world, Kind::Fox, at);
    let events = held(&mut world, Input::NONE, 10);
    assert!(!startled(&events, fox), "calm while the logger stands still");
    let events = held(&mut world, A, 30);
    assert!(events.iter().any(|e| matches!(e, Event::Chopped { .. })));
    assert!(startled(&events, fox), "the chop startled it");
}

#[test]
fn the_animals_never_stop_the_logger_and_a_tree_falls_over_one() {
    let mut world = alone("wildlife");
    let feet = world.player.feet();
    // A rabbit whose shy is nothing, right in the logger's way.
    world.tuning.animals.rabbit.shy = 0.0;
    let at = ground_near(&world.map, feet + vec2(6.0, 0.0)).expect("grass ahead");
    let rabbit = add(&mut world, Kind::Rabbit, at);
    let x = world.player.body.x;
    held(&mut world, RIGHT, 12);
    assert_eq!(world.player.body.x, x + 12, "the logger walked on through");
    assert!(world.wildlife.animals.iter().any(|a| a.id == rabbit));

    // A deer that stays put where a tree will fall does not block the fall.
    let mut world = alone("ready_to_fell");
    let ghost = logger::felling::ghost(&world).expect("a fall");
    let cell = *ghost.cells.last().expect("cells");
    world.tuning.animals.deer.shy = 0.0;
    world.tuning.animals.loud = 0.0;
    let at = world.map.cell_rect(cell).center();
    add(&mut world, Kind::Deer, at);
    assert_eq!(logger::felling::ghost(&world).unwrap().blocked, None);
    let events = held(&mut world, A, 400);
    assert!(events.iter().any(|e| matches!(e, Event::TreeFelled { .. })), "the tree fell");
}

#[test]
fn a_sapling_planted_at_an_animal_s_feet_moves_it_onto_grass() {
    let mut world = alone("planting");
    let cell = ahead(&world.player, &world.map).expect("a cell ahead");
    // A rabbit whose shy is nothing, in the cell ahead.
    world.tuning.animals.rabbit.shy = 0.0;
    let at = world.map.cell_rect(cell).center();
    let rabbit = add(&mut world, Kind::Rabbit, at);
    common::press(&mut world, A);
    assert_eq!(world.map.kind(cell), Some("sapling"));
    assert!(on_ground(&world.map, animal(&world, rabbit).at), "it stepped off");
}

#[test]
fn a_passing_train_startles_an_animal_by_the_line() {
    let mut world = alone("train_due");
    let mut events = Vec::new();
    while world.rail.train.is_none() {
        events.extend(held(&mut world, Input::NONE, 1));
    }
    let train = &world.rail.train.clone().unwrap();
    let rect = logger::rail::train_rect(train, &world.map, &world.tuning.rail);
    let beside = vec2(rect.right() + 20.0, rect.bottom().min(world.map_rect().bottom() - 8.0));
    let at = ground_near(&world.map, beside).expect("grass by the line");
    let deer = add(&mut world, Kind::Deer, at);
    let events = held(&mut world, Input::NONE, 240);
    assert!(startled(&events, deer), "the train startled the deer");
}

/// A tuning with a day of a minute: 30 s of day, 10 of dusk, 10 of night and
/// 10 of dawn, and arrivals twelve a second, so the wider map's birds (D40)
/// are back within the 10 s the test waits into the day.
fn quick_days(start: &str) -> Tuning {
    let mut tuning = tuning_at(start);
    tuning.clock.day = 30.0;
    tuning.clock.dusk = 10.0;
    tuning.clock.night = 10.0;
    tuning.clock.dawn = 10.0;
    tuning.animals.arrive_every = 5;
    tuning
}

#[test]
fn deer_lie_down_at_night_birds_leave_at_dusk_and_all_come_back_by_day() {
    let mut world = World::new(1, quick_days("clearing"));
    let [dusk, night, dawn, end] = world.tuning.clock.bounds();
    let birds = world.tuning.animals.bird.day as usize;
    assert_eq!(the(&world, Kind::Bird).len(), birds);
    held(&mut world, Input::NONE, dusk + 1);
    assert_eq!(clock::now(&world), Part::Dusk);
    // At dusk every bird leaves, flying off if it is in view, or just past it,
    // and gone if not.
    let near = view(world.camera);
    let margin = logger::animals::SEEN;
    let seen = Rect::new(near.x - margin, near.y - margin, near.w + 2.0 * margin, near.h + 2.0 * margin);
    for bird in the(&world, Kind::Bird) {
        assert!(bird.leaving() && seen.contains(bird.at), "{bird:?} leaves where it is seen");
    }
    held(&mut world, Input::NONE, night - dusk);
    assert!(the(&world, Kind::Bird).is_empty(), "no birds at night");
    // The deer lie down, and stay put.
    held(&mut world, Input::NONE, 60);
    let deer: Vec<Animal> = the(&world, Kind::Deer).into_iter().cloned().collect();
    held(&mut world, Input::NONE, (dawn - night) / 2);
    for before in &deer {
        let after = animal(&world, before.id);
        assert_eq!(after.at, before.at, "deer {} rests", before.id);
        assert_eq!(frame(after, &world.tuning.animals, true), 4, "lying down");
    }
    let list = draw_list(&world);
    for command in list.tagged(ANIMAL_TAG) {
        let id = command.tag.unwrap().id;
        if animal(&world, id).kind == Kind::Deer {
            assert!(matches!(command.op, Op::Sprite { frame: 4, .. }));
        }
    }
    // By the next day, the birds have come back, out of view, one at a time.
    let mut seen = Vec::new();
    for _ in 0..(end - world.clock.tick + 600) {
        held(&mut world, Input::NONE, 1);
        let shown = view(world.camera);
        for bird in the(&world, Kind::Bird) {
            if !seen.contains(&bird.id) {
                assert!(!shown.contains(bird.at), "bird {} arrived out of view", bird.id);
                seen.push(bird.id);
            }
        }
    }
    assert_eq!(the(&world, Kind::Bird).len(), birds, "the birds are back");
}

#[test]
fn every_animal_casts_a_shadow_and_stands_among_the_figures_by_its_feet() {
    let world = world_at("wildlife");
    let list = draw_list(&world);
    let commands = list.commands();
    for (kind, _) in WILDLIFE {
        let id = placed(&world, kind);
        let shadow = index_of(&list, ANIMAL_SHADOW_TAG, id);
        assert_eq!(commands[shadow].blend, Blend::Darker);
        let body = index_of(&list, ANIMAL_TAG, id);
        assert!(shadow < body);
        match &commands[body].op {
            Op::Sprite { name, pos, .. } => {
                assert_eq!(*name, kind.sprite());
                assert_eq!(*pos, logger::animals::px(animal(&world, id).at));
            }
            _ => panic!("an animal is a sprite"),
        }
    }
}

#[test]
fn a_long_run_with_the_logger_about_keeps_every_animal_on_grass() {
    // The checks run every step: every animal on grass, its own id, a flight
    // within itself.
    common::after("wildlife", "right:200 down:300 left:400 up:200 a:60 right+down:600 wait:600");
}


#[test]
fn a_walking_animal_always_gets_somewhere_and_its_body_keeps_off_the_trunks() {
    // A minute of every animal on the map: one walking moves at least a pixel
    // in any 30 steps, the pause of a hop included, and none stands with its
    // body, as wide as it is drawn, over a trunk or anything but grass.
    let mut world = world_at("wildlife");
    let mut still: std::collections::BTreeMap<u32, (Vec2, u32)> = Default::default();
    for step in 0..3600 {
        held(&mut world, Input::NONE, 1);
        for animal in world.wildlife.animals.iter().filter(|animal| !animal.flying()) {
            assert!(room(&world.map, animal.kind, animal.at), "step {step}: {animal:?} has room");
            let (at, steps) = still.entry(animal.id).or_insert((animal.at, 0));
            if matches!(animal.doing, Doing::Walk { .. }) && animal.at.distance(*at) < 1.0 {
                *steps += 1;
                assert!(*steps <= 30, "step {step}: {animal:?} walks on the spot");
            } else {
                *at = animal.at;
                *steps = 0;
            }
        }
    }
}

#[test]
fn a_deer_walking_into_a_trunk_stops_and_stands_rather_than_tread_on_the_spot() {
    let mut world = alone("wildlife");
    let feet = world.player.feet();
    // A trunk near the logger with room for a deer either side of it, on a
    // line through its cell that is not quite straight across.
    let mut trees: Vec<_> = world.trees.iter().map(|tree| tree.trunk).collect();
    trees.sort_by(|a, b| {
        let far = |cell| world.map.cell_rect(cell).center().distance(feet);
        far(*a).total_cmp(&far(*b))
    });
    let (from, to) = (trees.into_iter())
        .map(|trunk| {
            let cell = world.map.cell_rect(trunk);
            let y = cell.y + 6.0;
            (vec2(cell.x - 10.0, y), vec2(cell.right() + 10.0, y + 1.0))
        })
        .find(|&(from, to)| {
            room(&world.map, Kind::Deer, from)
                && room(&world.map, Kind::Deer, to)
                && from.distance(feet) > world.tuning.animals.deer.shy * 2.0
        })
        .expect("a trunk with grass either side");
    assert!(!clear_way(&world.map, Kind::Deer, from, to), "the trunk is in the way");
    let deer = add(&mut world, Kind::Deer, from);
    let index = world.wildlife.animals.len() - 1;
    world.wildlife.animals[index].doing = Doing::Walk { to };
    let mut steps = 0;
    while matches!(animal(&world, deer).doing, Doing::Walk { .. }) {
        held(&mut world, Input::NONE, 1);
        steps += 1;
        assert!(steps < 120, "the deer stops at the trunk: {:?}", animal(&world, deer));
    }
    let stopped = animal(&world, deer);
    assert!(matches!(stopped.doing, Doing::Idle { .. }), "it stands: {stopped:?}");
    assert!(stopped.at.x < to.x, "on its own side of the trunk");
    let body = body_rect(Kind::Deer, stopped.at);
    let trunk = world.map.cell_rect(world.map.cell_at(vec2(from.x + 10.0, from.y)).unwrap());
    assert!(!body.overlaps(trunk), "its body is off the trunk: {body:?}");
    // From where it stands, its next wander goes only where the way is clear.
    let mut walks = 0;
    for _ in 0..1200 {
        let before = animal(&world, deer).at;
        held(&mut world, Input::NONE, 1);
        let now = animal(&world, deer);
        if let Doing::Walk { to } = now.doing
            && now.age == 0
        {
            walks += 1;
            assert!(clear_way(&world.map, Kind::Deer, before, to), "a clear way to {to:?}");
        }
    }
    assert!(walks > 0, "it wandered off again");
}

#[test]
fn a_cornered_animal_stands_rather_than_run_on_the_spot() {
    let tuning = tuning_at("wildlife").animals;
    for kind in Kind::ALL {
        let bolting = Animal {
            id: 1,
            kind,
            at: Vec2::ZERO,
            facing_left: false,
            doing: Doing::Flee { away: vec2(1.0, 0.0), left: 60, cornered: true },
            age: 13,
            watched: 0,
            logged: false,
        };
        assert_eq!(frame(&bolting, &tuning, false), 0, "{kind:?} stands");
    }
}

/// The calls of `events`: each voice, the animal that gave it, and its take.
fn calls(events: &[Event]) -> Vec<(Voice, Option<u32>, u32)> {
    (events.iter())
        .filter_map(|event| match event {
            Event::Called { animal, voice, take, .. } => Some((*voice, *animal, *take)),
            _ => None,
        })
        .collect()
}

#[test]
fn by_day_the_birds_sing_now_and_then_and_only_birds_call() {
    let mut world = world_at("wildlife");
    let seconds = 120;
    let events = held(&mut world, Input::NONE, seconds * 60);
    let calls = calls(&events);
    let [lo, hi] = world.tuning.animals.song;
    let songs = calls.iter().filter(|c| c.0 == Voice::Song).count();
    assert!(songs as f32 >= seconds as f32 / hi * 0.5, "a song every {lo} to {hi} s: {calls:?}");
    assert!(songs as f32 <= seconds as f32 / lo + 1.0);
    let mut takes = Vec::new();
    for (voice, animal, take) in calls {
        // Birds sing, and give their alarm when the passing train startles them.
        assert!(matches!(voice, Voice::Song | Voice::Alarm), "only birds by day: {voice:?}");
        if voice == Voice::Alarm {
            continue;
        }
        let bird = animal.expect("a bird sings");
        assert_eq!(world.wildlife.animals.iter().find(|a| a.id == bird).map(|a| a.kind), Some(Kind::Bird));
        if !takes.contains(&take) {
            takes.push(take);
        }
    }
    assert!(takes.len() >= 3, "the songs vary among the recordings: {takes:?}");
}

#[test]
fn no_bird_sings_out_of_hearing() {
    let mut world = alone("clearing");
    // The map's far corner from the yard, past the game's hearing.
    let corner = vec2(world.map_rect().right() - 20.0, 20.0);
    let far = ground_near(&world.map, corner).expect("grass in the far corner");
    assert!(far.distance(logger::animals::ear(&world)) > <World as Game>::HEARING);
    add(&mut world, Kind::Bird, far);
    let events = held(&mut world, Input::NONE, 60 * 60);
    assert!(calls(&events).is_empty(), "a bird far off is not heard: {:?}", calls(&events));
}

#[test]
fn at_night_a_fox_in_view_barks_and_an_owl_hoots_far_off_and_no_bird_sings() {
    let mut world = alone("night");
    let feet = world.player.feet();
    let at = ground_near(&world.map, feet + vec2(-80.0, 40.0)).expect("grass for a fox");
    let fox = add(&mut world, Kind::Fox, at);
    let events = held(&mut world, Input::NONE, 150 * 60);
    let calls = calls(&events);
    let barks: Vec<_> = calls.iter().filter(|c| c.0 == Voice::Bark).collect();
    let hoots: Vec<_> = calls.iter().filter(|c| c.0 == Voice::Hoot).collect();
    assert!(barks.len() >= 2, "the fox barked: {calls:?}");
    assert!(barks.iter().all(|c| c.1 == Some(fox)));
    assert!(hoots.len() >= 2, "the owl hooted: {calls:?}");
    assert!(hoots.iter().all(|c| c.1.is_none()), "no owl is seen");
    assert_eq!(barks.len() + hoots.len(), calls.len(), "nothing else calls at night");
}

#[test]
fn asleep_nothing_calls() {
    let mut world = world_at("evening");
    world.clock.tick = world.tuning.clock.bounds()[1] + 60;
    world.clock.sleep = Some(0);
    let mut events = Vec::new();
    for _ in 0..30 {
        world.step(&Input::NONE, &mut events);
    }
    assert!(calls(&events).is_empty());
}

#[test]
fn each_call_is_heard_from_where_it_is_and_the_owl_from_off_to_a_side() {
    use engine::sound::heard_by;
    let ear = logger::animals::ear(&world_at("night"));
    // By day, a song is placed at its bird, quieter and to its side.
    let mut world = world_at("wildlife");
    let mut heard = 0;
    // Each song checked on its step, the bird where it sang.
    for _ in 0..60 * 60 {
        for event in &held(&mut world, Input::NONE, 1) {
            if let Event::Called { animal: Some(id), voice: Voice::Song, x, y, .. } = *event {
                let bird = animal(&world, id);
                assert!(vec2(x, y).distance(bird.at) < 40.0, "the song is at its bird");
                let at = heard_by(&world, event, 0);
                assert!(at.level > 0.0 && at.level < 1.0, "a bird off the middle is quieter: {at:?}");
                assert_eq!(at.pan.signum(), (x - logger::animals::ear(&world).x).signum(), "and to its side");
                heard += 1;
            }
        }
    }
    assert!(heard > 0);
    // At night the owl hoots `owl` pixels off the middle, any way.
    let mut world = alone("night");
    let [near, far] = world.tuning.animals.owl;
    let events = held(&mut world, Input::NONE, 120 * 60);
    let hoots: Vec<Vec2> = (events.iter())
        .filter_map(|event| match *event {
            Event::Called { voice: Voice::Hoot, x, y, .. } => Some(vec2(x, y)),
            _ => None,
        })
        .collect();
    assert!(hoots.len() >= 2);
    for at in &hoots {
        let off = at.distance(ear);
        assert!(off >= near - 0.5 && off <= far + 0.5, "the owl {off} px off");
    }
    assert!(hoots.iter().any(|at| at.x < ear.x) || hoots.len() < 4, "from either side: {hoots:?}");
}

#[test]
fn the_crossing_s_bell_is_heard_from_the_crossing_and_the_logger_s_own_work_in_the_middle() {
    use engine::sound::heard_by;
    let mut world = world_at("train_due");
    let events = held(&mut world, Input::NONE, 120);
    let crossing = logger::rail::crossing(&world.map);
    let bell = (events.iter())
        .find(|event| matches!(event, Event::Bell { .. } | Event::TrainDue { .. }))
        .expect("the bell rang");
    assert_eq!(logger::sound::at(bell), Some((crossing.x, crossing.y)));
    let at = heard_by(&world, bell, 0);
    assert!(at.level > 0.0, "heard from four cells off: {at:?}");
    assert!(at.pan > 0.0, "to the right of the logger, west of the rails: {at:?}");
    // A chop is the logger's own, in the middle at its level.
    let chop = Event::Chopped { tree: 1, chops: 1, tool: logger::Tool::Axe };
    assert_eq!(logger::sound::at(&chop), None);
    assert_eq!(heard_by(&world, &chop, 0).level, 1.0);
}
