//! What the game's tests share: worlds at a start, runs of a script with the
//! per-step checks, and the frame's draw list.

#![allow(dead_code)]

use std::sync::atomic::{AtomicUsize, Ordering};

use engine::prelude::*;
use logger::{Facing, Tuning, World};

/// The tuning with the start `start`.
pub fn tuning_at(start: &str) -> Tuning {
    Tuning {
        start: start.to_string(),
        ..Tuning::default()
    }
}

/// The world at `start`, frame 0.
pub fn world_at(start: &str) -> World {
    World::new(1, tuning_at(start))
}

pub fn run(start: &str, script: &str) -> Run<World> {
    let script = Script::parse_inline(script).expect("a valid inline script");
    Run::new(1, tuning_at(start), script)
}

/// `check` on each of `items`, over all the threads: for a sweep whose items, a
/// start or a seed each, have nothing to do with each other. One that panics fails
/// the test, with its own message.
pub fn each<T: Sync>(items: &[T], check: impl Fn(&T) + Sync) {
    let next = AtomicUsize::new(0);
    let threads = std::thread::available_parallelism().map_or(1, |threads| threads.get()).min(items.len());
    std::thread::scope(|scope| {
        for _ in 0..threads {
            scope.spawn(|| {
                while let Some(item) = items.get(next.fetch_add(1, Ordering::Relaxed)) {
                    check(item);
                }
            });
        }
    });
}

/// The world at the end of `script` from `start`, every step checked against the
/// invariants.
pub fn after(start: &str, script: &str) -> World {
    let run = run(start, script);
    let mut runner = run.runner();
    if let Err(problem) = runner.state().check_invariants() {
        panic!("frame 0 of `{start}`: {problem}");
    }
    while runner.frame() < run.end() {
        runner.step();
        if let Err(problem) = runner.state().check_invariants() {
            panic!("frame {} of `{script}` from `{start}`: {problem}", runner.frame());
        }
    }
    runner.into_state()
}

/// `world` after `steps` steps holding `input`, every step checked.
pub fn hold(world: &mut World, input: Input, steps: u32) {
    let mut events = Vec::new();
    for step in 0..steps {
        world.step(&input, &mut events);
        if let Err(problem) = world.check_invariants() {
            panic!("step {step} holding {input:?}: {problem}");
        }
    }
}

pub fn draw_list(world: &World) -> DrawList {
    let mut list = DrawList::new();
    world.draw(&mut list);
    list
}

/// The index in the draw list of the first command tagged `kind:id`.
pub fn index_of(list: &DrawList, kind: &str, id: u32) -> usize {
    (list.commands().iter())
        .position(|command| command.tag.is_some_and(|tag| tag.kind == kind && tag.id == id))
        .unwrap_or_else(|| panic!("no command tagged {kind}:{id}"))
}

/// The body's top-left.
pub fn body_at(world: &World) -> (i32, i32) {
    (world.player.body.x, world.player.body.y)
}

pub const UP: Input = Input {
    up: true,
    ..Input::NONE
};
pub const DOWN: Input = Input {
    down: true,
    ..Input::NONE
};
pub const LEFT: Input = Input {
    left: true,
    ..Input::NONE
};
pub const RIGHT: Input = Input {
    right: true,
    ..Input::NONE
};
pub const A: Input = Input {
    a: true,
    ..Input::NONE
};
pub const B: Input = Input {
    b: true,
    ..Input::NONE
};
pub const SHIFT: Input = Input {
    shift: true,
    ..Input::NONE
};

/// `world` after `steps` steps holding `input`, every step checked, with the
/// events of those steps.
pub fn held(world: &mut World, input: Input, steps: u32) -> Vec<logger::Event> {
    let mut events = Vec::new();
    for step in 0..steps {
        world.step(&input, &mut events);
        if let Err(problem) = world.check_invariants() {
            panic!("step {step} holding {input:?}: {problem}");
        }
    }
    events
}

/// Whether `event` is an animal's (D36, D37): a call, birdsong, a bird's alarm
/// at a blow nearby, a fox or an owl, heard through whatever else happens, or
/// an animal startled. On the wider map (D40) one is near most things the
/// logger does, so a test of one action's events or sounds leaves them out;
/// and so with the world's small sounds (D106), footfalls, hooves, an engine's
/// chug and a gust, which go on under everything.
pub fn is_call(event: &logger::Event) -> bool {
    use logger::Event;
    matches!(
        event,
        Event::Called { .. } | Event::Startled { .. } | Event::Footstep { .. } | Event::Hoof { .. } | Event::Engine { .. } | Event::Gust
    )
}

/// `events` without the animals' calls and startles, and the world's small
/// sounds (D106): footfalls, hooves, the engine and the wind.
pub fn no_calls(events: Vec<logger::Event>) -> Vec<logger::Event> {
    events.into_iter().filter(|event| !is_call(event)).collect()
}

/// A press of `input` for one step, then a step of nothing, with their events.
pub fn press(world: &mut World, input: Input) -> Vec<logger::Event> {
    let mut events = held(world, input, 1);
    events.extend(held(world, Input::NONE, 1));
    events
}

/// The tuning at `start` with the prices and rates the menu's tests count in:
/// $10 a meter of pine on an order and $2 as scrap, a cow at $500, and a bigger
/// warehouse, 12 pieces to 18, at $150, the second, to 30, at $600, and the
/// third, to 48, at $1,500 (D68), saplings at $25 for 5, the bow saw at $300,
/// the chainsaw at $1,200, the truck at $800, a bed of 6, and its trailer at
/// $800 with 6 more, 24 px behind it (D67).
pub fn priced(start: &str) -> Tuning {
    let mut tuning = tuning_at(start);
    tuning.orders.pine_pay_per_m = 10;
    tuning.orders.pine_scrap_per_m = 2;
    tuning.shop.cow_price = 500;
    tuning.shop.capacity_price = 150;
    tuning.shop.capacity_add = 6;
    tuning.shop.capacity_2_price = 600;
    tuning.shop.capacity_2_add = 12;
    tuning.shop.capacity_3_price = 1500;
    tuning.shop.capacity_3_add = 18;
    tuning.shop.truck_trailer_price = 800;
    tuning.truck.capacity = 6;
    tuning.truck.trailer_capacity = 6;
    tuning.truck.trailer_gap = 24;
    tuning.shop.saplings_price = 25;
    tuning.shop.saplings_bundle = 5;
    tuning.shop.bow_saw_price = 300;
    tuning.shop.chainsaw_price = 1200;
    tuning.shop.truck_price = 800;
    tuning.shop.grinder_price = 1000;
    tuning.shop.workshop_price = 500;
    tuning.workshop.shelf = 12;
    tuning.shop.rack_price = 150;
    tuning.workshop.rack = 12;
    tuning.workshop.rack_half_meters = 3;
    tuning.workshop.birdhouse = logger::workshop::Recipe { pay: 15, strokes: 5 };
    tuning.workshop.stool = logger::workshop::Recipe { pay: 30, strokes: 6 };
    tuning.workshop.posts = logger::workshop::Recipe { pay: 40, strokes: 5 };
    tuning.workshop.gate = logger::workshop::Recipe { pay: 60, strokes: 8 };
    tuning.workshop.bench = logger::workshop::Recipe { pay: 60, strokes: 8 };
    tuning.workshop.chair = logger::workshop::Recipe { pay: 70, strokes: 8 };
    tuning.workshop.table = logger::workshop::Recipe { pay: 150, strokes: 12 };
    tuning.workshop.lamp = logger::workshop::Recipe { pay: 45, strokes: 8 };
    tuning.workshop.planter = logger::workshop::Recipe { pay: 35, strokes: 6 };
    tuning.workshop.picnic = logger::workshop::Recipe { pay: 110, strokes: 12 };
    tuning.workshop.signpost = logger::workshop::Recipe { pay: 35, strokes: 6 };
    tuning.workshop.mailbox = logger::workshop::Recipe { pay: 30, strokes: 5 };
    tuning.warehouse.capacity = 12;
    tuning
}

/// The middle of the logger's feet box, where they stand to be in a cell.
fn stand_in(world: &World, cell: Cell) -> (i32, i32) {
    let rect = world.map.cell_rect(cell);
    (rect.x as i32 + 4, rect.y as i32 + 6)
}

/// The cells from the logger's to `to`, over cells that are not solid, the
/// fewest there are: the logger's cell left out, `to` the last.
pub fn path(world: &World, to: Cell) -> Vec<Cell> {
    let map = &world.map;
    let from = map.cell_at(world.player.body.rect().center()).expect("the logger is on the map");
    let index = |cell: Cell| (cell.row * map.width() + cell.col) as usize;
    let mut came: Vec<Option<Cell>> = vec![None; (map.width() * map.height()) as usize];
    let mut queue = std::collections::VecDeque::from([from]);
    came[index(from)] = Some(from);
    while let Some(cell) = queue.pop_front() {
        if cell == to {
            break;
        }
        for (dx, dy) in [(1i64, 0i64), (-1, 0), (0, 1), (0, -1)] {
            let (col, row) = (i64::from(cell.col) + dx, i64::from(cell.row) + dy);
            if col < 0 || row < 0 || col >= i64::from(map.width()) || row >= i64::from(map.height()) {
                continue;
            }
            let next = Cell::new(col as u32, row as u32);
            if !map.is_solid(next) && came[index(next)].is_none() {
                came[index(next)] = Some(cell);
                queue.push_back(next);
            }
        }
    }
    assert!(came[index(to)].is_some(), "no way from {from} to {to}");
    let mut cells = vec![to];
    while *cells.last().unwrap() != from {
        cells.push(came[index(*cells.last().unwrap())].unwrap());
    }
    cells.pop();
    cells.reverse();
    cells
}

/// Walks the logger with the arrows until their feet are at `feet`, a straight
/// or diagonal way that must be free; every step checked, and `each` called
/// after it. Returns the events.
pub fn walk_feet(world: &mut World, feet: (i32, i32), each: &mut dyn FnMut(&World)) -> Vec<logger::Event> {
    let mut events = Vec::new();
    for _ in 0..400 {
        let now = world.player.feet();
        let (dx, dy) = (feet.0 - now.x as i32, feet.1 - now.y as i32);
        if (dx, dy) == (0, 0) {
            return events;
        }
        let input = Input {
            left: dx < 0,
            right: dx > 0,
            up: dy < 0,
            down: dy > 0,
            ..Input::NONE
        };
        world.step(&input, &mut events);
        if let Err(problem) = world.check_invariants() {
            panic!("walking to {feet:?}: {problem}");
        }
        each(world);
    }
    panic!("the logger did not reach {feet:?}; they are at {:?}", world.player.feet());
}

/// Walks the logger to the middle of `to`, cell by cell round what is solid,
/// then stands a step. Returns the events.
pub fn walk_to(world: &mut World, to: Cell, each: &mut dyn FnMut(&World)) -> Vec<logger::Event> {
    let here = world.map.cell_at(world.player.body.rect().center()).expect("on the map");
    let mut events = walk_feet(world, stand_in(world, here), each);
    for cell in path(world, to) {
        events.extend(walk_feet(world, stand_in(world, cell), each));
    }
    events.extend(held(world, Input::NONE, 1));
    each(world);
    events
}

/// The logger at the door of `store` in town, from `tuning`'s start, which is
/// in town, with every step to come checked by the caller.
pub fn at_door(tuning: Tuning, store: logger::Store) -> World {
    let mut world = World::new(1, tuning);
    assert!(logger::town::here(&world), "the start is in town");
    let zone = logger::town::door_zone(&world.town.map, store);
    let cell = world.town.map.cell_at(zone.center()).expect("the door is on the map");
    world.player = logger::Player::on_cell(&world.town.map, cell);
    world.player.facing = logger::Facing::Up;
    assert_eq!(logger::town::door(&world), Some(store));
    world.check_invariants().unwrap();
    world
}

/// The cells the tractor drives from the cell under it to `to`, from one
/// cell's middle to the next where it fits facing that way at both: the
/// cheapest way, a dirt or gravel cell costing 1 and any other `off_road`, so
/// it keeps to the roads (D87). The tractor's cell left out, `to` the last.
pub fn tractor_route(world: &World, to: Cell, off_road: u32) -> Vec<Cell> {
    use std::cmp::Reverse;
    use std::collections::BinaryHeap;
    let map = &world.map;
    let at = world.tractor.as_ref().expect("a tractor").at;
    let from = map.cell_at(vec2(at.0 as f32, at.1 as f32)).expect("the tractor is on the map");
    let fits = |cell: Cell, facing: Facing| {
        let middle = map.cell_rect(cell).center();
        let mut probe = logger::Tractor::standing_at((middle.x as i32, middle.y as i32));
        probe.facing = facing;
        logger::truck::fits(map, probe.rect())
    };
    let index = |cell: Cell| (cell.row * map.width() + cell.col) as usize;
    let mut cost = vec![u32::MAX; (map.width() * map.height()) as usize];
    let mut came: Vec<Option<Cell>> = vec![None; cost.len()];
    let mut queue = BinaryHeap::from([Reverse((0u32, from.row, from.col))]);
    cost[index(from)] = 0;
    while let Some(Reverse((spent, row, col))) = queue.pop() {
        let cell = Cell::new(col, row);
        if cell == to {
            break;
        }
        if spent > cost[index(cell)] {
            continue;
        }
        for (dx, dy) in [(1i64, 0i64), (-1, 0), (0, 1), (0, -1)] {
            let (col, row) = (i64::from(cell.col) + dx, i64::from(cell.row) + dy);
            if col < 0 || row < 0 || col >= i64::from(map.width()) || row >= i64::from(map.height()) {
                continue;
            }
            let next = Cell::new(col as u32, row as u32);
            let facing = if dx == 0 { Facing::Down } else { Facing::Right };
            if (cell != from && !fits(cell, facing)) || !fits(next, facing) {
                continue;
            }
            let step = if matches!(map.kind(next), Some("dirt" | "gravel")) { 1 } else { off_road };
            if spent + step < cost[index(next)] {
                cost[index(next)] = spent + step;
                came[index(next)] = Some(cell);
                queue.push(Reverse((spent + step, next.row, next.col)));
            }
        }
    }
    assert!(came[index(to)].is_some(), "no way for the tractor from {from} to {to}");
    let mut cells = vec![to];
    while *cells.last().unwrap() != from {
        cells.push(came[index(*cells.last().unwrap())].unwrap());
    }
    cells.pop();
    cells.reverse();
    cells
}

/// Drives the tractor along `route`, from cell middle to cell middle, the
/// arrows on one axis at a time, every step checked and `each` called after
/// it.
pub fn drive_route(world: &mut World, route: &[Cell], each: &mut dyn FnMut(&World)) {
    for &cell in route {
        let middle = world.map.cell_rect(cell).center();
        let to = (middle.x as i32, middle.y as i32);
        let mut still = 0;
        for _ in 0..200 {
            let at = world.tractor.as_ref().expect("a tractor").at;
            let (dx, dy) = (to.0 - at.0, to.1 - at.1);
            if dx == 0 && dy == 0 {
                break;
            }
            let input = if dx.abs() >= dy.abs() {
                if dx > 0 { RIGHT } else { LEFT }
            } else if dy > 0 {
                DOWN
            } else {
                UP
            };
            held(world, input, 1);
            each(world);
            still = if world.tractor.as_ref().expect("a tractor").at == at { still + 1 } else { 0 };
            assert!(still < 8, "the tractor held up at {at:?} on its way to {cell}");
        }
    }
}

/// The truck in town, the logger at the wheel, driven by the arrows to `stop`
/// (D104): along the street, down the lane to a stop on it, or up the lane
/// first to one on the street, until its middle is within a pixel of the
/// stop's spot, the logger still in it. Returns the events of the drive.
pub fn drive_in_town(world: &mut World, stop: logger::errand::Stop) -> Vec<logger::Event> {
    use logger::errand;
    let (spot, turn) = (errand::stop_at(&world.town.map, stop), errand::lane_turn(&world.town.map));
    let mut events = Vec::new();
    for _ in 0..4000 {
        let it = *errand::errand(world).expect("the truck in town");
        assert!(logger::truck::driving(world), "at the wheel");
        let toward = |from: i32, to: i32| if to > from { RIGHT } else { LEFT };
        let input = if it.turn.is_some() {
            Input::NONE
        } else if stop.on_lane() {
            if it.at.1 == turn.1 && (it.at.0 - turn.0).abs() > errand::LANE_REACH {
                toward(it.at.0, turn.0)
            } else if (it.at.1 - spot.1).abs() <= 1 {
                return events;
            } else if it.at.1 < spot.1 {
                DOWN
            } else {
                UP
            }
        } else if it.at.1 != turn.1 {
            UP
        } else if (it.at.0 - spot.0).abs() <= 1 {
            return events;
        } else {
            toward(it.at.0, spot.0)
        };
        events.extend(held(world, input, 1));
    }
    panic!("the truck never reached {stop:?}: {events:?}");
}

/// That, and `b` parks it there with the logger out; the events of both.
pub fn park_in_town(world: &mut World, stop: logger::errand::Stop) -> Vec<logger::Event> {
    let mut events = drive_in_town(world, stop);
    let out = press(world, B);
    assert!(out.contains(&logger::Event::Parked { stop }), "not parked at {stop:?}: {out:?}");
    events.extend(out);
    events
}
