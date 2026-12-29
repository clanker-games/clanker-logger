//! Decorations on the homestead (D70): the workshop's goods set down with `b`
//! where a ghost shows, refused where they may not stand, solid, picked up
//! again by holding `a` or into an armful of the same good; a seat sat on
//! with a tap and got up from with any button, the animals calm while the
//! logger sits; a bird visiting a birdhouse and flying off as the logger comes;
//! a lamp post lit at night; the new goods made in the workshop; and every
//! decoration kept in a save.

use crate::common;

use common::{A, B, DOWN, UP, draw_list, held, index_of, no_calls, press, world_at};
use engine::prelude::*;
use logger::decor::{
    self, DECOR_TAG, Ground, LAMP_LIGHT_TAG, ON_DIRT, ON_GRASS, PERCH_TAG, Refusal, refusal,
};
use logger::hud::{hints, line};
use logger::scenarios::YARD;
use logger::{Armful, Event, Facing, Good, Tab, World, animals, clock, menu, save, workshop};

fn bar(world: &World) -> String {
    line(&hints(world))
}

/// The decoration of `good` in `world`, the first set down.
fn placed(world: &World, good: Good) -> decor::Decor {
    (world.yard.placed.iter().find(|decor| decor.good == good).cloned()).unwrap_or_else(|| panic!("no {good:?}"))
}

#[test]
fn the_yard_stands_every_good_on_its_own_solid_cells() {
    let world = world_at("yard");
    world.check_invariants().expect("the yard is sound");
    assert_eq!(world.yard.placed.len(), YARD.len());
    let list = draw_list(&world);
    for decor in &world.yard.placed {
        for (cell, ground) in decor.cells().into_iter().zip(&decor.under) {
            assert_eq!(world.map.kind(cell), Some(ground.solid()));
            assert!(world.map.is_solid(cell), "{:?} at {cell}", decor.good);
        }
        // Each is drawn among the figures.
        index_of(&list, DECOR_TAG, decor.id);
    }
    // A picnic table takes three cells by two, a bench two by one.
    assert_eq!(placed(&world, Good::Picnic).cells().len(), 6);
    assert_eq!(placed(&world, Good::Bench).cells().len(), 2);
}

#[test]
fn b_sets_a_good_down_where_its_ghost_shows_and_it_is_solid() {
    let mut world = world_at("decorating");
    let spot = decor::spot(&world).expect("a spot ahead");
    assert_eq!(spot.refused, None);
    assert_eq!(spot.cells.len(), 2, "a bench is two cells wide");
    assert_eq!(bar(&world), "X set down");
    // The ghost: lighter cells on the ground and cream corners over them.
    assert!(draw_list(&world).tagged(decor::GHOST_TAG).count() > 0);
    let events = no_calls(press(&mut world, B));
    let [Event::Placed { decor: id, good: Good::Bench, cell }] = events[..] else { panic!("{events:?}") };
    assert_eq!(cell, spot.corner);
    assert_eq!(World::sound(&events[0]), Some("stack"));
    assert_eq!(world.arms, None);
    assert_eq!(world.yard.placed[0].id, id);
    for &cell in &spot.cells {
        assert!(world.map.is_solid(cell));
    }
    // The logger walks into it and stops.
    let before = world.player.body.y;
    held(&mut world, UP, 30);
    assert_eq!(world.player.body.y, before, "walked into the bench");
    // Facing it, `a` sits or, held, picks it up.
    assert_eq!(bar(&world), "Z sit  hold Z pick up");
}

#[test]
fn a_good_is_set_down_on_dirt_and_gravel_as_their_look_alike() {
    assert_eq!(Ground::of("grass"), Some(Ground::Grass));
    assert_eq!(Ground::of("dirt").map(Ground::solid), Some(ON_DIRT));
    assert_eq!(Ground::of("gravel").map(Ground::solid), Some("decor_gravel"));
    assert_eq!(Ground::of("water"), None);
    assert_eq!(Ground::Grass.solid(), ON_GRASS);
    let world = world_at("decorating");
    // The yard's dirt below the door, out of the drop zone, takes one.
    let zone = logger::warehouse::drop_zone(&world.map, world.warehouse);
    let below = world.map.cell_at(vec2(zone.center().x, zone.bottom() + 20.0)).expect("a cell below the zone");
    assert_eq!(world.map.kind(below), Some("dirt"));
    assert_eq!(refusal(&world, &[below]), None);
}

#[test]
fn what_cannot_take_a_good_is_refused_and_it_stays_in_the_arms() {
    let mut world = world_at("decorating");
    let map = &world.map;
    // The warehouse's wall, the pond and a tree's trunk are not ground.
    let wall = world.warehouse;
    assert_eq!(refusal(&world, &[wall]), Some(Refusal::Ground));
    let tree = world.trees[0].trunk;
    assert_eq!(refusal(&world, &[tree]), Some(Refusal::Ground));
    // The drop zone and the barn's lot stay clear, and the rails are not
    // ground.
    let zone = logger::warehouse::drop_zone(map, world.warehouse);
    let in_zone = map.cell_at(zone.center()).expect("the zone's cell");
    assert_eq!(refusal(&world, &[in_zone]), Some(Refusal::KeepClear));
    let track = logger::rail::track(map);
    let on_track = map.cell_at(track.center()).expect("a cell of the track");
    assert_eq!(refusal(&world, &[on_track]), Some(Refusal::Ground));
    let lot = map.cell_at(logger::barn::lot(&world).center()).expect("the lot's cell");
    assert_eq!(refusal(&world, &[lot]), Some(Refusal::KeepClear));
    // A stump, and wood lying on the cell.
    let spot = decor::spot(&world).expect("a spot");
    world.stumps.push(logger::Stump {
        id: 999,
        species: logger::Species::Pine,
        cell: spot.cells[0],
        look: logger::Look::of(spot.cells[0]),
        ground: 0,
        giant: false,
    });
    assert_eq!(decor::spot(&world).and_then(|spot| spot.refused), Some(Refusal::Stump));
    assert_eq!(bar(&world), "stump in the way");
    let events = no_calls(press(&mut world, B));
    assert_eq!(events, [Event::PlaceRefused { good: Good::Bench, why: Refusal::Stump }]);
    assert_eq!(World::sound(&events[0]), Some("refused"));
    assert_eq!(world.arms, Some(Armful { good: Good::Bench, count: 1 }));
    assert!(world.yard.placed.is_empty());
    // An animal standing there.
    world.stumps.clear();
    let at = world.map.cell_rect(spot.cells[1]).center();
    animals::add(&mut world, animals::Kind::Rabbit, at);
    assert_eq!(decor::spot(&world).and_then(|spot| spot.refused), Some(Refusal::Animal));
}

#[test]
fn held_a_picks_a_good_up_and_its_cells_are_ground_again() {
    let mut world = world_at("yard");
    let bench = placed(&world, Good::Bench);
    let lift = world.tuning.haul.lift_steps;
    let events = no_calls(held(&mut world, A, lift));
    assert_eq!(events, [Event::PickedUp { decor: bench.id, good: Good::Bench }]);
    assert_eq!(World::sound(&events[0]), Some("lift"));
    assert_eq!(world.arms, Some(Armful { good: Good::Bench, count: 1 }));
    for (cell, ground) in bench.cells().into_iter().zip(&bench.under) {
        assert_eq!(world.map.kind(cell), Some(ground.kind()));
    }
    // Let go, nothing more; and `b` sets it down again where it was.
    held(&mut world, Input::NONE, 1);
    let events = no_calls(press(&mut world, B));
    assert!(matches!(events[..], [Event::Placed { good: Good::Bench, cell, .. }] if cell == bench.cell), "{events:?}");
}

#[test]
fn a_fresh_a_adds_a_good_to_an_armful_of_it_with_room() {
    let mut world = world_at("decorating");
    world.arms = Some(Armful { good: Good::Birdhouse, count: 3 });
    press(&mut world, B);
    assert_eq!(world.arms, Some(Armful { good: Good::Birdhouse, count: 2 }));
    assert_eq!(bar(&world), "Z pick up");
    let events = no_calls(press(&mut world, A));
    assert!(matches!(events[..], [Event::PickedUp { good: Good::Birdhouse, .. }]), "{events:?}");
    assert_eq!(world.arms, Some(Armful { good: Good::Birdhouse, count: 3 }));
    // A full armful, or another good, takes none.
    press(&mut world, B);
    world.arms = Some(Armful { good: Good::Stool, count: 1 });
    assert!(!decor::can_add(&world));
    assert!(no_calls(press(&mut world, A)).is_empty());
}

#[test]
fn a_tap_sits_on_a_seat_any_button_gets_up_and_the_animals_stay_calm() {
    let mut world = world_at("yard");
    let bench = placed(&world, Good::Bench);
    let body = world.player.body;
    let events = no_calls(press(&mut world, A));
    assert_eq!(events, [Event::Sat { decor: bench.id }]);
    assert_eq!(World::sound(&events[0]), Some("sit"));
    assert!(decor::seated(&world));
    assert_eq!(bar(&world), "X get up");
    // Drawn sitting, facing down, over the bench, and no shadow of their own.
    let list = draw_list(&world);
    let sitting = (list.commands().iter())
        .position(|command| command.tag.is_some_and(|tag| tag.kind == logger::PLAYER_TAG))
        .expect("the logger");
    assert!(sitting > index_of(&list, DECOR_TAG, bench.id));
    // A deer beside them is not startled while they sit.
    let feet = world.player.feet();
    let deer = animals::add(&mut world, animals::Kind::Deer, feet + vec2(20.0, 0.0));
    let events = held(&mut world, Input::NONE, 30);
    assert!(!events.iter().any(|event| matches!(event, Event::Startled { animal, .. } if *animal == deer)));
    // Nothing moves them; a fresh arrow gets them up where they stood.
    assert_eq!(world.player.body, body);
    let events = press(&mut world, DOWN);
    assert_eq!(no_calls(events.clone()), [Event::StoodUp { decor: bench.id }]);
    assert!(!decor::seated(&world));
    assert_eq!(world.player.body, body);
    // Up, the deer startles.
    assert!(events.iter().any(|event| matches!(event, Event::Startled { animal, .. } if *animal == deer)));
}

#[test]
fn a_bird_visits_a_birdhouse_by_day_and_flies_off_as_the_logger_comes() {
    let mut world = world_at("yard");
    let house = placed(&world, Good::Birdhouse);
    // A visit with a bird on it, the logger far off.
    world.player = logger::Player::on_cell(&world.map, Cell::new(house.cell.col, house.cell.row + 6));
    assert!(world.player.feet().distance(decor::perch_at(&world.map, &house)) > world.tuning.animals.bird.shy);
    let visit = (1..40).find(|&visit| {
        world.clock.tick = visit * decor::VISIT_STEPS;
        decor::perched(&world, &house)
    });
    assert!(visit.is_some(), "no bird visits in 40 visits");
    assert!(draw_list(&world).tagged(PERCH_TAG).count() == 1);
    held(&mut world, Input::NONE, 1);
    assert!(decor::perched(&world, &house));
    // At night there is none.
    let mut night = world.clone();
    let [_, dark, dawn, _] = night.tuning.clock.bounds();
    night.clock.tick = (dark + dawn) / 2;
    assert_eq!(clock::now(&night), clock::Part::Night);
    assert!(!decor::perched(&night, &house));
    // The logger beside it: the bird is a bird of the wildlife, flying.
    let before: Vec<u32> = world.wildlife.animals.iter().map(|animal| animal.id).collect();
    let cell = house.cell;
    world.player = logger::Player::on_cell(&world.map, Cell::new(cell.col, cell.row + 1));
    let events = held(&mut world, Input::NONE, 1);
    let flown = (events.iter())
        .find_map(|event| match event {
            Event::Startled { animal, kind: animals::Kind::Bird } if !before.contains(animal) => Some(*animal),
            _ => None,
        })
        .expect("a new bird startled");
    let bird = world.wildlife.animals.iter().find(|animal| animal.id == flown).expect("the bird");
    assert!(bird.flying());
    assert!(!decor::perched(&world, &house));
    assert_eq!(draw_list(&world).tagged(PERCH_TAG).count(), 0);
}

#[test]
fn a_lamp_post_is_lit_from_dusk_to_dawn() {
    let mut world = world_at("yard");
    let lamp = placed(&world, Good::Lamp);
    let lit = |world: &World| draw_list(world).tagged(LAMP_LIGHT_TAG).any(|command| command.tag.is_some_and(|tag| tag.id == lamp.id));
    assert!(!lit(&world));
    let [_, night, dawn, _] = world.tuning.clock.bounds();
    world.clock.tick = (night + dawn) / 2;
    assert!(lit(&world));
}

#[test]
fn the_workshop_makes_the_decorations_and_its_tab_scrolls() {
    let mut world = world_at("bench");
    for good in [Good::Lamp, Good::Planter, Good::Picnic, Good::Signpost, Good::Mailbox] {
        assert!(workshop::on_offer(&world).contains(&good), "{good:?}");
        assert!(good.recipe(&world.tuning.workshop).pay > 0);
    }
    // The workshop's menu at its bench opens on the Make tab (D69); the last
    // row is the mailbox, from 1 m and 0.5 m.
    press(&mut world, A);
    assert_eq!(world.menu.map(|menu| menu.tab), Some(Tab::Make));
    let rows = workshop::on_offer(&world).len();
    assert!(rows > menu::ROWS_SHOWN);
    for _ in 1..rows {
        press(&mut world, DOWN);
    }
    assert_eq!(workshop::picked(&world), Some(Good::Mailbox));
    // Six rows show, the picked one last, a `^` beside the first for those above.
    let lines = menu::lines(&world);
    let shown: Vec<&String> = lines[2..2 + menu::ROWS_SHOWN].iter().collect();
    assert!(shown[0].ends_with('^'), "{lines:?}");
    assert!(shown[menu::ROWS_SHOWN - 1].starts_with('>') && shown[menu::ROWS_SHOWN - 1].contains("Mailbox"), "{lines:?}");
    assert_eq!(lines.len(), 2 + menu::ROWS_SHOWN + 2, "{lines:?}");
    // Back at the top, a `v` beside the last row shown.
    for _ in 1..rows {
        press(&mut world, UP);
    }
    let lines = menu::lines(&world);
    assert!(lines[2].starts_with('>') && lines[1 + menu::ROWS_SHOWN].ends_with('v'), "{lines:?}");
    for _ in 1..rows {
        press(&mut world, DOWN);
    }
    let steps = workshop::work_steps(&world, Good::Mailbox);
    let events = held(&mut world, A, steps);
    assert!(events.contains(&Event::Made { good: Good::Mailbox, shelf: 1 }), "{events:?}");
    // Each is made from just its pieces of pine.
    for good in [Good::Lamp, Good::Planter, Good::Picnic, Good::Signpost, Good::Mailbox] {
        world.stock = (good.parts().iter())
            .flat_map(|&(half, count)| std::iter::repeat_n(half, count as usize))
            .map(|half_meters| logger::Piece {
                id: world.ids.next_id(),
                species: logger::Species::Pine,
                tree: 0,
                half_meters,
                crown: false,
            })
            .collect();
        assert_eq!(workshop::short(&world, good), 0, "{good:?}");
        workshop::make(&mut world, good);
        assert!(world.stock.is_empty(), "{good:?}");
    }
}

#[test]
fn every_decoration_is_kept_in_a_save_and_stands_again_on_load() {
    let world = world_at("yard");
    let kept = save::kept(&world);
    assert_eq!(kept.decor, world.yard.placed);
    let loaded = World::load(3, logger::Tuning::default(), &Save::of(&kept)).expect("the save loads");
    loaded.check_invariants().expect("the loaded yard is sound");
    assert_eq!(loaded.yard.placed, world.yard.placed);
    for decor in &loaded.yard.placed {
        for (cell, ground) in decor.cells().into_iter().zip(&decor.under) {
            assert_eq!(loaded.map.kind(cell), Some(ground.solid()));
        }
    }
    // A save from before decorations loads with none.
    let mut old = kept.clone();
    old.decor.clear();
    let loaded = World::load(3, logger::Tuning::default(), &Save::of(&old)).expect("an older save loads");
    assert!(loaded.yard.placed.is_empty());
    loaded.check_invariants().expect("no decoration cells");
}

#[test]
fn nothing_stands_on_the_station_or_under_the_trucks_trailer() {
    // The station's depot, car and loading zone stay clear (D66).
    let world = world_at("station_built");
    let zone = logger::station::zone(&world.map).center();
    let cell = world.map.cell_at(zone).expect("the zone is on the map");
    assert_eq!(refusal(&world, &[cell]), Some(Refusal::KeepClear));
    for cell in logger::station::solid(&world.map) {
        assert!(refusal(&world, &[cell]).is_some(), "{cell:?}");
    }
    // The truck's small trailer stands in the way as the truck does (D67).
    let mut world = world_at("truck_trailer");
    held(&mut world, DOWN, 150);
    let rect = world.truck_trailer.as_ref().expect("the trailer is on").rect();
    let cell = world.map.cell_at(rect.center()).expect("the trailer is on the map");
    let clear = decor::kept_clear(&world);
    assert!(!clear.iter().any(|keep| keep.overlaps(world.map.cell_rect(cell))), "{cell:?} is kept clear anyway");
    assert!(!logger::truck::near_cell(&world, cell), "{cell:?} is by the truck itself");
    assert_eq!(refusal(&world, &[cell]), Some(Refusal::Truck));
}

/// The sprite name, flip and frame of the first command tagged `kind:id`.
fn sprite_of(world: &World, kind: &str, id: u32) -> (&'static str, bool, u32) {
    let list = draw_list(world);
    let command = &list.commands()[index_of(&list, kind, id)];
    match command.op {
        engine::Op::Sprite { name, flip_x, frame, .. } => (name, flip_x, frame),
        _ => panic!("{kind}:{id} is not a sprite"),
    }
}

/// The decoration of `good` facing `facing` in `world`.
fn turned(world: &World, good: Good, facing: Facing) -> decor::Decor {
    (world.yard.placed.iter().find(|decor| decor.good == good && decor.facing == facing).cloned())
        .unwrap_or_else(|| panic!("no {good:?} facing {facing:?}"))
}

#[test]
fn a_good_with_a_front_is_set_down_facing_the_logger_its_cells_turned() {
    let mut world = world_at("decorating");
    // Facing up at the spot, the bench faces down at them, two cells across.
    let spot = decor::spot(&world).expect("a spot ahead");
    assert_eq!((spot.facing, spot.cells.len()), (Facing::Down, 2));
    assert_eq!(spot.cells[0].row, spot.cells[1].row);
    // Facing right, it faces left at them, two cells down.
    world.player.facing = Facing::Right;
    let spot = decor::spot(&world).expect("a spot ahead");
    assert_eq!(spot.facing, Facing::Left);
    assert_eq!(spot.cells.len(), 2);
    assert_eq!(spot.cells[0].col, spot.cells[1].col, "a bench turned stands one above the other");
    assert_eq!(spot.refused, None);
    let events = no_calls(press(&mut world, B));
    assert!(matches!(events[..], [Event::Placed { good: Good::Bench, .. }]), "{events:?}");
    let bench = placed(&world, Good::Bench);
    assert_eq!((bench.facing, bench.size(), bench.cells()), (Facing::Left, (1, 2), spot.cells));
    world.check_invariants().expect("the turned bench is sound");
    // Drawn from the side, mirrored to face left.
    assert_eq!(sprite_of(&world, DECOR_TAG, bench.id), ("bench_side", true, 0));
    // Picked up and set down from below, it faces down again.
    let lift = world.tuning.haul.lift_steps;
    world.player.facing = Facing::Right;
    held(&mut world, A, lift);
    assert_eq!(world.arms, Some(Armful { good: Good::Bench, count: 1 }));
    world.player.facing = Facing::Up;
    assert_eq!(decor::spot(&world).map(|spot| spot.facing), Some(Facing::Down));
}

#[test]
fn a_good_without_a_front_faces_down_whichever_way_it_is_set_down() {
    for good in [Good::Stool, Good::Birdhouse, Good::Posts, Good::Lamp, Good::Fountain] {
        assert!(!decor::turns(good), "{good:?}");
        for facing in Facing::ALL {
            assert_eq!(decor::facing_for(good, facing), Facing::Down, "{good:?}");
            assert_eq!(decor::size_facing(good, decor::facing_for(good, facing)), good.size());
        }
    }
    for good in [Good::Gate, Good::Bench, Good::Chair, Good::Table, Good::Planter, Good::Picnic, Good::Signpost, Good::Mailbox] {
        assert!(decor::turns(good), "{good:?}");
        let (w, h) = good.size();
        assert_eq!(decor::size_facing(good, Facing::Left), (h, w));
        assert_eq!(decor::size_facing(good, Facing::Up), (w, h));
    }
}

#[test]
fn the_turned_yard_stands_each_good_on_its_cells_drawn_each_way() {
    let world = world_at("yard_turned");
    world.check_invariants().expect("the turned yard is sound");
    assert_eq!(world.yard.placed.len(), logger::scenarios::YARD_TURNED.len());
    let picnic = turned(&world, Good::Picnic, Facing::Right);
    assert_eq!(picnic.size(), (2, 3));
    assert_eq!(picnic.cells().len(), 6);
    for decor in &world.yard.placed {
        for cell in decor.cells() {
            assert!(world.map.is_solid(cell), "{:?} at {cell}", decor.good);
        }
    }
    let cases = [
        (Good::Picnic, Facing::Right, "picnic_side", false),
        (Good::Bench, Facing::Right, "bench_side", false),
        (Good::Bench, Facing::Left, "bench_side", true),
        (Good::Bench, Facing::Up, "bench_up", false),
        (Good::Chair, Facing::Up, "chair_up", false),
        (Good::Chair, Facing::Right, "chair_side", false),
        (Good::Chair, Facing::Left, "chair_side", true),
        (Good::Planter, Facing::Right, "planter_side", false),
        (Good::Table, Facing::Left, "table_side", false),
        (Good::Signpost, Facing::Right, "signpost_side", false),
        (Good::Mailbox, Facing::Up, "mailbox", true),
        (Good::Mailbox, Facing::Right, "mailbox_side", false),
        (Good::Mailbox, Facing::Left, "mailbox_side", true),
    ];
    for (good, facing, name, flip) in cases {
        let decor = turned(&world, good, facing);
        let (drawn, flipped, _) = sprite_of(&world, DECOR_TAG, decor.id);
        // Winter lays snow on some of them (D112).
        let name = logger::seasons::sprite_now(&world, name);
        assert_eq!((drawn, flipped), (name, flip), "{good:?} facing {facing:?}");
    }
    // A mirrored good keeps to its own cells: its pixels lie in them.
    let left = turned(&world, Good::Bench, Facing::Left);
    let rect = world.map.cell_rect(left.cell);
    let list = draw_list(&world);
    let command = &list.commands()[index_of(&list, DECOR_TAG, left.id)];
    let engine::Op::Sprite { pos, .. } = command.op else { panic!("a sprite") };
    assert_eq!(pos.x, rect.x + 8.0, "mirrored about its origin, the origin goes its width east");
    // Fence posts running down are joined by rails, the lowest by none.
    let posts: Vec<_> = world.yard.placed.iter().filter(|decor| decor.good == Good::Posts).collect();
    assert_eq!(posts.len(), 3);
    let rails_down = list.commands().iter().filter(|command| matches!(command.op, engine::Op::Sprite { name: "fence_rail_down", .. }));
    assert_eq!(rails_down.count(), 2);
}

/// Stands the logger with their feet at `feet`, facing `facing`.
fn stand(world: &mut World, feet: Vec2, facing: Facing) {
    world.player = logger::Player::standing_at((feet.x as i32, feet.y as i32));
    world.player.facing = facing;
}

/// Sits the logger on `decor`, from where they stand, and the seat taken.
fn sit_on(world: &mut World, decor: &decor::Decor) -> decor::SeatSpot {
    let index = world.yard.placed.iter().position(|placed| placed.id == decor.id).expect("placed");
    let mut events = Vec::new();
    decor::sit(world, index, &mut events);
    assert_eq!(events, [Event::Sat { decor: decor.id }]);
    world.check_invariants().expect("seated");
    decor::sitting(world).expect("sitting")
}

#[test]
fn a_bench_or_a_chair_is_sat_on_facing_its_front_whichever_way_it_was_turned() {
    let mut world = world_at("yard_turned");
    for (good, facing) in [
        (Good::Bench, Facing::Right),
        (Good::Bench, Facing::Left),
        (Good::Bench, Facing::Up),
        (Good::Chair, Facing::Up),
        (Good::Chair, Facing::Right),
        (Good::Chair, Facing::Left),
    ] {
        let decor = turned(&world, good, facing);
        // From wherever the logger stands, here the yard's middle.
        let seat = sit_on(&mut world, &decor);
        assert_eq!(seat.facing, facing, "{good:?} facing {facing:?}");
        let (_, flipped, frame) = sprite_of(&world, logger::PLAYER_TAG, 0);
        let want = match facing {
            Facing::Down => decor::SIT_FRAME,
            Facing::Up => decor::SIT_UP_FRAME,
            _ => decor::SIT_SIDE_FRAME,
        };
        assert_eq!((frame, flipped), (want, facing == Facing::Left), "{good:?} facing {facing:?}");
        // Seen from behind, the seat's back is drawn over them.
        let list = draw_list(&world);
        let (logger_at, decor_at) = (index_of(&list, logger::PLAYER_TAG, 0), index_of(&list, DECOR_TAG, decor.id));
        assert_eq!(logger_at < decor_at, facing == Facing::Up, "{good:?} facing {facing:?}");
        world.yard.seat = None;
    }
}

#[test]
fn a_picnic_table_is_sat_on_from_either_side_facing_across_it() {
    // Turned: from the west, its west bench facing east, and from the east the
    // other way.
    let mut world = world_at("yard_turned");
    let picnic = turned(&world, Good::Picnic, Facing::Right);
    let rect = world.map.cell_rect(picnic.cell);
    stand(&mut world, vec2(rect.x - 4.0, rect.y), Facing::Right);
    assert_eq!(sit_on(&mut world, &picnic).facing, Facing::Right);
    world.yard.seat = None;
    stand(&mut world, vec2(rect.x + 20.0, rect.y), Facing::Left);
    assert_eq!(sit_on(&mut world, &picnic).facing, Facing::Left);
    // Facing down: from above, its far bench facing down behind the table,
    // and from below its near bench facing up, in front of it.
    let mut world = world_at("yard");
    let picnic = placed(&world, Good::Picnic);
    let rect = world.map.cell_rect(picnic.cell);
    stand(&mut world, vec2(rect.x + 12.0, rect.bottom() + 6.0), Facing::Up);
    let near = sit_on(&mut world, &picnic);
    assert_eq!(near.facing, Facing::Up);
    let list = draw_list(&world);
    assert!(index_of(&list, logger::PLAYER_TAG, 0) > index_of(&list, DECOR_TAG, picnic.id));
    world.yard.seat = None;
    stand(&mut world, vec2(rect.x + 12.0, rect.y - 14.0), Facing::Down);
    let far = sit_on(&mut world, &picnic);
    assert_eq!(far.facing, Facing::Down);
    let list = draw_list(&world);
    assert!(index_of(&list, logger::PLAYER_TAG, 0) < index_of(&list, DECOR_TAG, picnic.id));
}

#[test]
fn on_a_stool_the_logger_turns_round_and_faces_back_the_way_they_came() {
    let mut world = world_at("yard");
    let stool = placed(&world, Good::Stool);
    let feet = world.player.feet();
    for facing in Facing::ALL {
        stand(&mut world, feet, facing);
        assert_eq!(sit_on(&mut world, &stool).facing, facing.back(), "came facing {facing:?}");
        world.yard.seat = None;
    }
}

#[test]
fn a_turned_good_keeps_its_way_in_a_save_and_an_older_one_faces_down() {
    let world = world_at("yard_turned");
    let kept = save::kept(&world);
    let loaded = World::load(3, logger::Tuning::default(), &Save::of(&kept)).expect("the save loads");
    loaded.check_invariants().expect("the loaded yard is sound");
    assert_eq!(loaded.yard.placed, world.yard.placed);
    // A decoration saved before it had a way faces down.
    #[derive(serde::Serialize)]
    struct Before {
        id: u32,
        good: Good,
        cell: Cell,
        under: Vec<Ground>,
    }
    let bench = placed(&world_at("yard"), Good::Bench);
    let before = Before { id: bench.id, good: bench.good, cell: bench.cell, under: bench.under.clone() };
    let read: decor::Decor = Save::of(&before).read().expect("an older decoration reads");
    assert_eq!(read, bench);
    assert_eq!(read.facing, Facing::Down);
}
