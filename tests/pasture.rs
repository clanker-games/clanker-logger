//! A pasture for the cow (D121): what counts as closed-in ground; let go there,
//! or shut in where it stands, it is unhitched and grazes, the sled or the
//! planter standing where it was; it keeps inside the fence, off wood, vehicles
//! and the logger; a gate opened stops it and is never held open by it; its lead
//! taken hitches it again; nothing is set down on it; night and winter; its
//! hints, its sound, how it is drawn; and kept in a save.

use crate::common;

use std::collections::BTreeSet;

use common::{A, B, DOWN, LEFT, RIGHT, draw_list, held, no_calls, press, walk_feet, world_at};
use engine::prelude::*;
use logger::cow::{self, COW_TAG, Hitch, LEAD_TAG, Point, SLED_TAG};
use logger::hud::{COLUMNS, hints, line};
use logger::pasture::{self, enclosure};
use logger::scenarios::{PASTURE_GATE, in_season, yard_block};
use logger::seasons::Season;
use logger::{Event, Facing, Good, Item, Piece, Player, Species, Truck, World, decor, gate, planting, save};

/// `pasture` with no train and no animals.
fn pen() -> World {
    let mut world = world_at("pasture");
    world.rail.until = 1_000_000;
    world.wildlife.animals.clear();
    world.check_invariants().expect("the pen is sound");
    world
}

/// The same, the cow let go in it and grazing.
fn grazing() -> World {
    let mut world = pen();
    press(&mut world, B);
    assert!(the_cow(&world).graze.is_some());
    world
}

fn the_cow(world: &World) -> &logger::Cow {
    world.cow.as_ref().expect("a cow")
}

fn sled(world: &World) -> Point {
    the_cow(world).sled(&world.tuning.cow)
}

fn bar(world: &World) -> String {
    line(&hints(world))
}

/// The top-left of the pen's block, in pixels.
fn corner(world: &World) -> (i32, i32) {
    let good = world.yard.placed.iter().filter(|decor| decor.good == Good::Posts);
    let cell = good.map(|decor| decor.cell).min_by_key(|cell| (cell.row, cell.col)).expect("a fence");
    let rect = world.map.cell_rect(cell);
    (rect.x as i32, rect.y as i32)
}

/// The feet of someone in the middle of the pen's cell (`col`, `row`).
fn spot(world: &World, col: i32, row: i32) -> Point {
    let (x, y) = corner(world);
    (x + col * 8 + 4, y + (row + 1) * 8)
}

/// Whether the cow's feet are inside the fence.
fn inside(world: &World) -> bool {
    let (x, y) = corner(world);
    let pen = Rect::new(x as f32 + 8.0, y as f32 + 8.0, 12.0 * 8.0, 7.0 * 8.0);
    pen.contains_rect(cow::body_at(the_cow(world).at()))
}

fn stand(world: &mut World, feet: Point, facing: Facing) {
    world.player = Player::standing_at(feet);
    world.player.facing = facing;
    world.prev_input = Input::NONE;
}

/// Stands the grazing cow at `at`, at rest for `rest` steps.
fn put_cow(world: &mut World, at: Point, rest: u32) {
    let cow = world.cow.as_mut().expect("a cow");
    cow.trail = vec![at];
    let graze = cow.graze.as_mut().expect("it grazes");
    (graze.to, graze.rest) = (None, rest);
    world.check_invariants().unwrap();
}

fn the_gate(world: &World) -> usize {
    world.yard.placed.iter().position(|decor| decor.good == Good::Gate).expect("a gate")
}

fn toggle(world: &mut World) -> Event {
    let (index, mut events) = (the_gate(world), Vec::new());
    gate::toggle(world, index, &mut events);
    world.check_invariants().unwrap();
    events.pop().expect("an event")
}

/// Steps on with no key held, every step checked, and the points the cow walked.
fn wait(world: &mut World, steps: u32) -> (Vec<Point>, Vec<Event>) {
    let (mut points, mut events) = (vec![the_cow(world).at()], Vec::new());
    for _ in 0..steps {
        let from = the_cow(world).at();
        events.extend(held(world, Input::NONE, 1));
        let at = the_cow(world).at();
        assert!((at.0 - from.0).abs() <= 1 && (at.1 - from.1).abs() <= 1, "{from:?} to {at:?}");
        if at != from {
            points.push(at);
        }
    }
    (points, no_calls(events))
}

/// The cells the cow came to rest in over `steps`.
fn spots(world: &mut World, steps: u32) -> BTreeSet<Point> {
    let mut rests = BTreeSet::new();
    for _ in 0..steps {
        held(world, Input::NONE, 1);
        assert!(inside(world), "at {:?}", the_cow(world).at());
        if the_cow(world).graze.as_ref().expect("it grazes").to.is_none() {
            rests.insert(the_cow(world).at());
        }
    }
    rests
}

#[test]
fn let_go_in_the_pen_it_is_unhitched_and_the_sled_stays() {
    for hitch in [Hitch::Sled, Hitch::Planter] {
        let mut world = pen();
        world.bought.push(Item::Planter);
        world.cow.as_mut().unwrap().hitch = hitch;
        let said = bar(&world);
        assert!(said.starts_with("X graze here"), "{said}");
        let (at, was) = (the_cow(&world).at(), sled(&world));
        let events = no_calls(press(&mut world, B));
        assert!(
            matches!(events[..], [Event::LeadDropped, Event::Grazes { x, y, .. }] if (x as i32, y as i32) == at),
            "{events:?}"
        );
        assert_eq!((the_cow(&world).at(), sled(&world), the_cow(&world).trail.len()), (at, was, 1));
        assert!(World::sound(&events[1]).is_some_and(|name| name.starts_with("moo")));
        assert_eq!(World::sound_at(&events[1]), Some((at.0 as f32, at.1 as f32)));
        // From spot to spot, inside the fence, the sled left alone.
        let rests = spots(&mut world, 60 * 60);
        assert!(rests.len() >= 3, "{rests:?}");
        assert_eq!((sled(&world), the_cow(&world).hitch), (was, hitch));
    }
}

/// The natural way: the gate opened with the cow led, in, let go, out, and shut.
#[test]
fn led_in_by_the_gate_and_shut_in_from_outside_it_grazes() {
    let mut world = pen();
    // Out of the pen first, the cow behind.
    let out = spot(&world, PASTURE_GATE.0 as i32, PASTURE_GATE.1 as i32);
    let through = |y: i32| (out.0 + 4, out.1 + y);
    walk_feet(&mut world, through(-8), &mut |_| {});
    let south = |world: &mut World, facing| {
        let at = cow::feet(world);
        world.player.facing = facing;
        assert_eq!(cow::feet(world), at);
        held(world, Input::NONE, 1);
    };
    south(&mut world, Facing::Down);
    assert!(bar(&world).starts_with("Z open gate"), "{}", bar(&world));
    assert!(matches!(no_calls(press(&mut world, A))[..], [Event::GateOpened { .. }]));
    held(&mut world, Input::NONE, 30);
    assert!(bar(&world).contains("X let go"), "{}", bar(&world));
    walk_feet(&mut world, through(40), &mut |_| {});
    assert!(the_cow(&world).at().1 > out.1, "out of the pen");
    // In again, and let go: the gate is open, so it stands hitched.
    walk_feet(&mut world, through(-40), &mut |_| {});
    let events = no_calls(press(&mut world, B));
    assert_eq!(events, [Event::LeadDropped]);
    let stood = the_cow(&world).at();
    walk_feet(&mut world, (stood.0 + 16, stood.1), &mut |_| {});
    walk_feet(&mut world, (stood.0 + 16, out.1 - 8), &mut |_| {});
    walk_feet(&mut world, through(-8), &mut |_| {});
    walk_feet(&mut world, through(4), &mut |_| {});
    assert_eq!((the_cow(&world).at(), &the_cow(&world).graze), (stood, &None));
    south(&mut world, Facing::Up);
    assert!(bar(&world).starts_with("Z shut gate"), "{}", bar(&world));
    let was = sled(&world);
    assert!(matches!(no_calls(press(&mut world, A))[..], [Event::GateShut { .. }]));
    let steps = world.tuning.cow.look_steps;
    let (_, events) = wait(&mut world, steps);
    assert!(matches!(events[..], [Event::Grazes { .. }]), "{events:?}");
    assert_eq!(sled(&world), was);
    assert!(spots(&mut world, 60 * 60).len() >= 3);
}

#[test]
fn a_fence_with_a_gap_is_no_pasture_until_it_is_closed() {
    let mut world = pen();
    let (x, y) = corner(&world);
    let corner_cell = world.map.cell_at(vec2(x as f32 + 1.0, y as f32 + 1.0)).unwrap();
    let gap = Cell::new(corner_cell.col, corner_cell.row + 4);
    let taken = world.yard.placed.iter().position(|decor| decor.cell == gap).expect("a post");
    world.yard.placed.remove(taken);
    world.map.set(gap, "grass");
    pasture::look(&mut world);
    assert_eq!(bar(&world), "X let go");
    assert_eq!(no_calls(press(&mut world, B)), [Event::LeadDropped]);
    let (points, events) = wait(&mut world, 20 * 60);
    assert_eq!((points.len(), events, &the_cow(&world).graze), (1, vec![], &None));
    // A cow with a log on its sled waits, shut in or not.
    logger::scenarios::set_down(&mut world, Good::Posts, gap);
    let mut loaded = world.clone();
    let log = Piece { id: loaded.ids.next_id(), species: Species::Pine, tree: 0, half_meters: 12, crown: false };
    loaded.cow.as_mut().unwrap().load = Some(log);
    let (points, _) = wait(&mut loaded, 20 * 60);
    assert_eq!((points.len(), &the_cow(&loaded).graze), (1, &None));
    let steps = world.tuning.cow.look_steps;
    let (_, events) = wait(&mut world, steps);
    assert!(matches!(events[..], [Event::Grazes { .. }]), "{events:?}");
}

#[test]
fn the_gate_opened_stops_it_and_shut_it_goes_on() {
    let mut world = grazing();
    held(&mut world, Input::NONE, 400);
    toggle(&mut world);
    let (points, events) = wait(&mut world, 60 * 60);
    assert_eq!((points.len(), events), (1, vec![]));
    assert!(inside(&world) && the_cow(&world).graze.is_some());
    assert!(matches!(toggle(&mut world), Event::GateShut { .. }));
    assert!(spots(&mut world, 60 * 60).len() >= 3);
    // On its way when the gate is opened, it stops there and then.
    let ambling = |world: &mut World| {
        while the_cow(world).walk < 8 {
            held(world, Input::NONE, 1);
        }
        assert!(the_cow(world).graze.as_ref().unwrap().to.is_some());
    };
    ambling(&mut world);
    toggle(&mut world);
    assert_eq!((wait(&mut world, 400).0.len(), the_cow(&world).walk), (1, 0));
    // A post of the fence lifted, in half a second.
    toggle(&mut world);
    ambling(&mut world);
    // Not a corner one, past which there is no way.
    let post = world.yard.placed.iter().rposition(|decor| decor.good == Good::Posts).expect("a post") - 2;
    let mut open = world.clone();
    logger::decor::pick_up(&mut open, post, &mut Vec::new());
    let steps = open.tuning.cow.look_steps;
    wait(&mut open, steps);
    assert_eq!(wait(&mut open, 400).0.len(), 1);
}

/// With the gate open and its feet in the gateway, by night too and with the
/// logger facing it, the cow steps out of it, so it can be shut.
#[test]
fn it_never_holds_a_gate_open_for_good() {
    let gateway = spot(&pen(), PASTURE_GATE.0 as i32, PASTURE_GATE.1 as i32);
    for night in [false, true] {
        for dx in 0..=8 {
            let mut world = grazing();
            toggle(&mut world);
            if night {
                world.clock.tick = common::world_at("night").clock.tick;
            }
            put_cow(&mut world, (gateway.0 + dx, gateway.1 - 3), 900);
            let south = (gateway.0 + 4, gateway.1 + 6);
            stand(&mut world, south, Facing::Up);
            assert!(matches!(toggle(&mut world), Event::GateRefused { why: gate::Refusal::Cow, .. }));
            wait(&mut world, 120);
            assert!(matches!(toggle(&mut world), Event::GateShut { .. }), "{dx} {night}: at {:?}", the_cow(&world).at());
        }
    }
}

/// It never picks a gateway to stand in, though one joins two pastures.
#[test]
fn it_goes_through_a_gate_between_two_pastures_and_stops_in_neither_way() {
    let mut world = grazing();
    // The gate open, and a fence round the ground south of it.
    toggle(&mut world);
    let block = yard_block_of(&world);
    let (gate_col, south) = (block.col + PASTURE_GATE.0, block.row + PASTURE_GATE.1);
    for tree in std::mem::take(&mut world.trees) {
        if (block.row..block.row + 20).contains(&tree.trunk.row) && (block.col..block.col + 16).contains(&tree.trunk.col) {
            world.map.set(tree.trunk, "grass");
        } else {
            world.trees.push(tree);
        }
    }
    for row in south + 1..=south + 4 {
        for col in gate_col - 2..=gate_col + 3 {
            let cell = Cell::new(col, row);
            if row == south + 4 || col == gate_col - 2 || col == gate_col + 3 {
                logger::scenarios::set_down(&mut world, Good::Posts, cell);
            }
        }
    }
    let cells = enclosure(&world.map, the_cow(&world).at(), &world.tuning.cow).expect("both are closed in");
    assert!(cells.iter().any(|cell| cell.row > south));
    let edge = world.map.cell_rect(Cell::new(gate_col, south)).bottom() as i32;
    let by_it = spot(&world, PASTURE_GATE.0 as i32, PASTURE_GATE.1 as i32 - 1);
    let mut south_of_it = false;
    for step in 0..60 * 200 {
        if step % 300 == 0 {
            put_cow(&mut world, by_it, 0);
        }
        held(&mut world, Input::NONE, 1);
        let cow = the_cow(&world);
        south_of_it |= cow.at().1 > edge + 4;
        if cow.graze.as_ref().unwrap().to.is_none() {
            let feet = cow::body_at(cow.at());
            assert!(world.map.cells_in(feet).iter().all(|(_, kind)| !gate::is_open_kind(kind)), "at {:?}", cow.at());
        }
    }
    assert!(south_of_it, "never went through");
}

fn yard_block_of(world: &World) -> Cell {
    let (x, y) = corner(world);
    let cell = world.map.cell_at(vec2(x as f32 + 1.0, y as f32 + 1.0)).unwrap();
    // It is where the start looks for it on bare ground.
    assert_eq!(yard_block(&world_at("decorating")), Some(cell));
    cell
}

#[test]
fn its_lead_taken_across_the_pen_hitches_it_again() {
    let mut planted = 0;
    for hitch in [Hitch::Sled, Hitch::Planter] {
        for (cow_at, facing) in [((2, 2), Facing::Left), ((11, 6), Facing::Down), ((1, 1), Facing::Right), ((6, 1), Facing::Down)] {
            let mut world = pen();
            world.bought.push(Item::Planter);
            world.saplings = 6;
            world.cow.as_mut().unwrap().hitch = hitch;
            press(&mut world, B);
            let at = spot(&world, cow_at.0, cow_at.1);
            put_cow(&mut world, at, 600);
            world.cow.as_mut().unwrap().facing = facing;
            let side = if cow_at.0 > 6 { (at.0 - 10, Facing::Right) } else { (at.0 + 10, Facing::Left) };
            stand(&mut world, (side.0, at.1), side.1);
            assert_eq!(bar(&world), "Z lead cow");
            let events = no_calls(press(&mut world, A));
            assert!(matches!(events[..], [Event::LeadTaken { .. }, Event::Hitched { hitch: on }] if on == hitch), "{events:?}");
            let cow = the_cow(&world);
            assert!(cow.led && cow.graze.is_none() && cow.shut_in);
            assert!(cow.place <= world.tuning.cow.sled_gap as usize);
            // It follows, the sled its whole gap behind once there is trail.
            held(&mut world, if side.1 == Facing::Right { LEFT } else { RIGHT }, 50);
            assert_eq!(the_cow(&world).place - the_cow(&world).sled_place(&world.tuning.cow), 14);
            if hitch == Hitch::Planter {
                let row = Input { shift: true, ..Input::NONE };
                world.player.facing = side.1;
                let events = held(&mut world, row, 90);
                planted += events.iter().filter(|event| matches!(event, Event::Planted { .. })).count();
            }
        }
    }
    assert!(planted > 0, "the planter plants again");
}

#[test]
fn it_waits_for_a_logger_who_faces_it() {
    let mut world = grazing();
    let at = spot(&world, 5, 3);
    put_cow(&mut world, at, 0);
    stand(&mut world, (at.0 + 10, at.1), Facing::Left);
    let (points, _) = wait(&mut world, 30 * 60);
    assert_eq!(points.len(), 1);
    // Turned away, it goes on.
    world.player.facing = Facing::Right;
    assert!(wait(&mut world, 30 * 60).0.len() > 1);
}

#[test]
fn it_keeps_off_wood_a_truck_the_sled_and_the_logger() {
    let mut world = grazing();
    let lie = |world: &mut World, col: i32, row: i32| {
        let (x, y) = spot(world, col, row);
        let cell = world.map.cell_at(vec2(x as f32, y as f32 - 1.0)).unwrap();
        let log = Piece { id: world.ids.next_id(), species: Species::Pine, tree: 0, half_meters: 6, crown: false };
        world.trunks.push(log.lying(cell, Facing::Right));
    };
    lie(&mut world, 2, 5);
    world.bought.push(Item::Truck);
    let at = spot(&world, 10, 3);
    world.truck = Some(Truck::standing_at(at));
    let stand_at = spot(&world, 7, 6);
    stand(&mut world, stand_at, Facing::Down);
    let start = spot(&world, 7, 2);
    put_cow(&mut world, start, 0);
    let off = [world.trunks.last().unwrap().rect(&world.map), world.truck.as_ref().unwrap().rect(), the_cow(&world).sled_rect(&world.tuning.cow), world.player.body.rect()];
    assert!(off.iter().all(|rect| !rect.overlaps(the_cow(&world).touch())), "it starts clear");
    let mut walked = 0;
    for _ in 0..3 * 60 * 60 {
        let from = the_cow(&world).at();
        held(&mut world, Input::NONE, 1);
        walked += u32::from(the_cow(&world).at() != from);
        assert!(inside(&world));
        for rect in off {
            assert!(!rect.overlaps(the_cow(&world).touch()), "at {:?} on {rect:?}", the_cow(&world).at());
        }
    }
    assert!(walked > 100, "{walked}");
    // Let go on wood, it walks off it and stays off.
    let on = spot(&world, 3, 5);
    put_cow(&mut world, on, 0);
    assert!(off[0].overlaps(the_cow(&world).touch()));
    held(&mut world, Input::NONE, 60 * 60);
    assert!(!off[0].overlaps(the_cow(&world).touch()));
}

/// A map of nothing but grass and posts, by rows, `#` a post.
fn ground(rows: &[&str]) -> Map {
    let mut map = world_at("clearing").map;
    for row in 0..map.height() {
        for col in 0..map.width() {
            map.set(Cell::new(col, row), "grass");
        }
    }
    for (row, line) in rows.iter().enumerate() {
        for (col, glyph) in line.chars().enumerate() {
            if glyph == '#' {
                map.set(Cell::new(col as u32, row as u32), "prop");
            }
        }
    }
    map
}

#[test]
fn closed_in_ground_is_of_a_size_off_the_rails_and_walled_by_anything_solid() {
    let tuning = world_at("clearing").tuning.cow;
    let within = |map: &Map, col: i32, row: i32| enclosure(map, (col * 8 + 4, row * 8 + 8), &tuning).map(|cells| cells.len());
    let map = ground(&["#####", "#...#", "#...#", "#...#", "#####"]);
    assert_eq!(within(&map, 2, 2), Some(9));
    // One fewer is a pocket and no pasture.
    assert_eq!(within(&ground(&["#####", "#...#", "#...#", "#..##", "#####"]), 2, 2), None);
    // Through a corner between two posts there is no way.
    assert_eq!(within(&ground(&["####.", "#...#", "#...#", "#...#", "#####"]), 2, 2), Some(9));
    assert_eq!(within(&ground(&["####", "#...#", "#....", "#...#", "#####"]), 2, 2), None, "open");
    // The map's edge is a wall.
    assert_eq!(within(&ground(&["....#", "....#", "....#", "#####"]), 1, 1), Some(12));
    // Over the most it is the open country, whatever is far round it.
    let fenced = |cols: u32, rows: u32| {
        let mut map = map.clone();
        for row in 0..=rows + 1 {
            for col in 0..=cols + 1 {
                let edge = row == 0 || col == 0 || row == rows + 1 || col == cols + 1;
                map.set(Cell::new(col, row), if edge { "prop" } else { "grass" });
            }
        }
        within(&map, 1, 1)
    };
    assert_eq!((fenced(40, 20), fenced(41, 20)), (Some(800), None));
    // Ground that reaches the rails.
    let world = world_at("clearing");
    let track = logger::rail::track(&world.map);
    let mut map = world.map.clone();
    let cell = map.cell_at(vec2(track.x - 4.0, 200.0)).unwrap();
    for row in cell.row - 3..=cell.row + 3 {
        for col in cell.col - 5..=cell.col + 6 {
            if row.abs_diff(cell.row) == 3 || col == cell.col - 5 || col == cell.col + 6 {
                map.set(Cell::new(col, row), "prop");
            } else if map.is_solid(Cell::new(col, row)) {
                map.set(Cell::new(col, row), "grass");
            }
        }
    }
    let at = (cell.col as i32 * 8 + 4, cell.row as i32 * 8 + 8);
    assert_eq!(enclosure(&map, at, &tuning), None);
    // Walled off from them, it is one.
    for row in cell.row - 3..=cell.row + 3 {
        map.set(Cell::new(cell.col + 1, row), "prop");
    }
    assert!(enclosure(&map, at, &tuning).is_some());
}

#[test]
fn nothing_is_set_down_on_it_or_its_sled_but_where_it_walked_before() {
    let mut world = pen();
    // Led round, so there is a trail.
    for (col, row) in [(11, 4), (11, 6), (3, 6)] {
        let to = spot(&world, col, row);
        walk_feet(&mut world, to, &mut |_| {});
    }
    press(&mut world, B);
    let cell_at = |world: &World, (x, y): Point| world.map.cell_at(vec2(x as f32, y as f32 - 1.0)).unwrap();
    let away = spot(&world, 11, 2);
    stand(&mut world, away, Facing::Up);
    for at in [the_cow(&world).at(), sled(&world)] {
        let cell = cell_at(&world, at);
        assert_eq!(decor::refusal(&world, &[cell]), Some(decor::Refusal::Cow));
        assert_eq!(planting::refusal(&world, cell), Some(planting::Refusal::Cow));
    }
    let walked = cell_at(&world, spot(&world, 11, 6));
    assert_eq!(decor::refusal(&world, &[walked]), None);
    // And in the open too, an empty sled let go leaves no trail behind it.
    let mut world = pen();
    toggle(&mut world);
    let to = spot(&world, 11, 4);
    walk_feet(&mut world, to, &mut |_| {});
    let to = spot(&world, 11, 6);
    walk_feet(&mut world, to, &mut |_| {});
    let was = sled(&world);
    press(&mut world, B);
    assert!(the_cow(&world).graze.is_none());
    assert_eq!((sled(&world), the_cow(&world).trail.len()), (was, 15));
}

#[test]
fn at_night_it_stands_and_in_winter_it_ambles_with_its_head_up() {
    let mut world = grazing();
    world.clock.tick = world_at("night").clock.tick;
    let at = spot(&world, 5, 3);
    put_cow(&mut world, at, 0);
    let head = |world: &World| frame_of(world) % 8 == 7;
    // Longer than the cow standing in its traces takes to put its head down.
    for _ in 0..900 {
        held(&mut world, Input::NONE, 1);
        assert_eq!(the_cow(&world).at(), at);
        assert_eq!(pasture::frame(&world, 100), None);
        assert!(!head(&world));
    }
    let mut world = grazing();
    in_season(&mut world, Season::Winter);
    let mut rests = 0;
    for _ in 0..30 * 60 {
        held(&mut world, Input::NONE, 1);
        assert_eq!(pasture::frame(&world, 100), None);
        rests += u32::from(the_cow(&world).walk == 0);
        assert!(!head(&world), "head down in the snow");
    }
    assert!(rests < 30 * 60, "it walked");
}

/// The frame the cow is drawn with.
fn frame_of(world: &World) -> u32 {
    let list = draw_list(world);
    let mut frames = list.commands().iter().filter(|command| command.tag.is_some_and(|tag| tag.kind == COW_TAG));
    match frames.next().expect("the cow").op {
        engine::Op::Sprite { frame, .. } => frame,
        _ => panic!("the cow is a sprite"),
    }
}

#[test]
fn it_is_drawn_loose_with_its_head_down_and_the_sled_where_it_stood() {
    let count = |world: &World, kind: &str| {
        draw_list(world).commands().iter().filter(|command| command.tag.is_some_and(|tag| tag.kind == kind)).count()
    };
    let mut world = pen();
    assert_eq!((count(&world, LEAD_TAG), count(&world, SLED_TAG)), (1, 2));
    let mut frames = BTreeSet::new();
    press(&mut world, B);
    assert_eq!((count(&world, LEAD_TAG), count(&world, SLED_TAG)), (0, 1));
    for _ in 0..60 * 60 {
        held(&mut world, Input::NONE, 1);
        frames.insert(frame_of(&world) % 8);
    }
    // Standing, the four of the walk, and grazing.
    assert!([0, 1, 2, 3, 4, 7].iter().all(|frame| frames.contains(frame)), "{frames:?}");
}

#[test]
fn a_save_keeps_it_in_its_pasture_while_that_is_closed_in() {
    let mut world = grazing();
    held(&mut world, Input::NONE, 1000);
    let load = |save: Save| World::load(1, logger::Tuning::default(), &save).expect("the save loads");
    let keep = |world: &World| Save::of(&save::kept(world));
    let again = load(keep(&world));
    again.check_invariants().unwrap();
    let (was, now) = (the_cow(&world), the_cow(&again));
    assert_eq!((now.at(), now.facing, sled(&again), now.hitch), (was.at(), was.facing, sled(&world), was.hitch));
    assert!(now.graze.is_some() && now.shut_in);
    // With the gate open it is in the yard, and so with a truck on its spot.
    let mut open = world.clone();
    toggle(&mut open);
    let again = load(keep(&open));
    let cell = again.map.spawns_of(cow::SPAWN).next().unwrap();
    let rect = again.map.cell_rect(cell);
    assert_eq!(the_cow(&again).at(), (rect.center().x as i32, rect.bottom() as i32));
    assert!(the_cow(&again).graze.is_none());
    let mut parked = load(keep(&world));
    let kept = pasture::kept(&parked);
    let stood = the_cow(&parked).at();
    parked.cow = None;
    cow::arrive(&mut parked);
    parked.bought.push(Item::Truck);
    parked.truck = Some(Truck::standing_at(stood));
    pasture::settle(&mut parked, kept);
    assert!(the_cow(&parked).graze.is_none());
}

#[test]
fn a_run_with_it_is_the_same_every_time_and_restores_halfway() {
    let script = "wait:5 b wait:200 right:10 wait:60";
    let run = common::run("pasture", script);
    if let Err(divergence) = check_determinism(&run) {
        panic!("{divergence:?}");
    }
    if let Err(failure) = check_restore(&run) {
        panic!("{failure:?}");
    }
}

#[test]
fn letting_go_there_is_always_named_and_the_bar_is_never_too_long() {
    let mut said = Vec::new();
    for season in [Season::Spring, Season::Winter] {
        for hitch in [Hitch::Sled, Hitch::Planter] {
            for saplings in [0, 88] {
                for wood in [0, 6, 22] {
                    for at_gate in [false, true] {
                        let mut world = pen();
                        in_season(&mut world, season);
                        world.bought.push(Item::Planter);
                        world.saplings = saplings;
                        world.cow.as_mut().unwrap().hitch = hitch;
                        if at_gate {
                            let to = spot(&world, PASTURE_GATE.0 as i32, PASTURE_GATE.1 as i32 - 1);
                            walk_feet(&mut world, to, &mut |_| {});
                            held(&mut world, DOWN, 2);
                        } else if wood > 0 {
                            let cell = world.map.cell_at(world.player.feet() + vec2(4.0, -17.0)).unwrap();
                            let log = Piece { id: world.ids.next_id(), species: Species::Pine, tree: 0, half_meters: wood, crown: false };
                            world.trunks.push(log.lying(cell, Facing::Down));
                        }
                        let bar = bar(&world);
                        assert!(bar.len() < COLUMNS, "{bar}");
                        if !(hitch == Hitch::Planter && saplings > 0 && season == Season::Spring && wood > 0) {
                            assert!(bar.contains("X graze here") || bar.contains("X let go"), "{bar}");
                        }
                        said.push(bar);
                    }
                }
            }
        }
    }
    // The longest at a log says it the short way.
    assert!(said.iter().any(|bar| bar == "Z cut  hold Z load sled 11 m  X let go"), "{said:#?}");
    assert!(said.iter().any(|bar| bar == "X graze here  ground too hard to plant"), "{said:#?}");
}
