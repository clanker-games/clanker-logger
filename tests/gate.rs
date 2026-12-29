//! A gate for a fence of posts (D120): made at the bench; set down across or
//! down, facing the logger; opened and shut with a tap of `a` on foot, wherever
//! along it they stand, and lifted by holding it; opened with full hands and
//! from every seat; never shut on what stands in the gateway or has yet to pass
//! it; each vehicle, the cow and the animals through it; its hints; how it is
//! drawn; and kept in a save.

use crate::common;

use std::sync::atomic::{AtomicUsize, Ordering};

use common::{A, B, DOWN, LEFT, RIGHT, SHIFT, UP, draw_list, held, no_calls, press, priced, walk_feet, world_at};
use engine::prelude::*;
use logger::decor::{self, DECOR_TAG, Decor};
use logger::gate::{self, Refusal};
use logger::hud::{COLUMNS, hints, line};
use logger::scenarios::{in_season, set_down_facing};
use logger::seasons::Season;
use logger::{
    Armful, Attachment, Event, Facing, Good, Item, Piece, Player, Species, Tab, Truck, World, animals, cow, jinker, menu, mower,
    planting, save, tractor, trailer, truck, warehouse, workshop,
};

/// Where the gates of `gated` are, in pixels: the one lying across, and the one
/// running down.
const ACROSS: Rect = Rect::new(168.0, 440.0, 16.0, 8.0);
const SIDE: Rect = Rect::new(216.0, 416.0, 8.0, 16.0);

/// `gated` in the open: no train, no animals and no trees for a long way round,
/// so anything drives anywhere but through the fences.
fn field() -> World {
    let mut world = world_at("gated");
    world.rail.until = 1_000_000;
    world.wildlife.animals.clear();
    let near = Rect::new(64.0, 384.0, 256.0, 160.0);
    let (gone, kept) = std::mem::take(&mut world.trees).into_iter().partition(|tree| near.overlaps(world.map.cell_rect(tree.trunk)));
    world.trees = kept;
    let gone: Vec<logger::Tree> = gone;
    for tree in gone {
        world.map.set(tree.trunk, "grass");
    }
    world.check_invariants().expect("the field is sound");
    assert_eq!((gate_of(&world, Facing::Down).rect(&world.map), gate_of(&world, Facing::Right).rect(&world.map)), (ACROSS, SIDE));
    world
}

fn bar(world: &World) -> String {
    line(&hints(world))
}

fn index_facing(world: &World, facing: Facing) -> usize {
    let found = world.yard.placed.iter().position(|decor| decor.good == Good::Gate && decor.facing == facing);
    found.unwrap_or_else(|| panic!("no gate facing {facing:?}"))
}

fn gate_of(world: &World, facing: Facing) -> &Decor {
    &world.yard.placed[index_facing(world, facing)]
}

/// Opens or shuts the gate facing `facing`, past every key, and says what
/// happened.
fn toggle(world: &mut World, facing: Facing) -> Event {
    let index = index_facing(world, facing);
    let mut events = Vec::new();
    gate::toggle(world, index, &mut events);
    world.check_invariants().unwrap_or_else(|problem| panic!("{events:?}: {problem}"));
    events.pop().expect("an event")
}

/// Stands the logger with their feet at `feet`.
fn stand(world: &mut World, feet: (i32, i32), facing: Facing) {
    world.player = Player::standing_at(feet);
    world.player.facing = facing;
    world.prev_input = Input::NONE;
    world.check_invariants().unwrap();
}

/// A tap of `a`: what it did.
fn tap(world: &mut World) -> Vec<Event> {
    no_calls(press(world, A))
}

fn opened(events: &[Event]) -> bool {
    matches!(events, [Event::GateOpened { .. }])
}

fn shut(events: &[Event]) -> bool {
    matches!(events, [Event::GateShut { .. }])
}

/// The refusal of the only event, a gate not shut.
fn refused(event: &Event) -> Option<Refusal> {
    match event {
        Event::GateRefused { why, .. } => Some(*why),
        _ => None,
    }
}

fn pine(world: &mut World, half_meters: u32) -> Piece {
    Piece { id: world.ids.next_id(), species: Species::Pine, tree: 0, half_meters, crown: false }
}

/// Stands a truck, the logger's, there, the logger in it if `driven`.
fn park(world: &mut World, at: (i32, i32), facing: Facing, driven: bool) {
    world.bought.push(Item::Truck);
    world.truck = Some(Truck { facing, ..Truck::standing_at(at) });
    if driven {
        truck::board(world, &mut Vec::new());
    }
    logger::truck_trailer::step(world);
    world.check_invariants().unwrap();
}

/// Stands a tractor there with these ends, the logger in it.
fn seat_in_tractor(world: &mut World, at: (i32, i32), facing: Facing, front: Option<Attachment>, rear: Option<Attachment>) {
    world.bought.extend([Item::Barn, Item::Tractor, Item::Trailer, Item::Grapple, Item::Processor, Item::TractorGrinder, Item::Jinker]);
    logger::barn::raise(world);
    world.barn = Some(logger::Barn { built: true });
    let towed = |on| matches!(on, Some(Attachment::Trailer | Attachment::Jinker));
    world.tractor =
        Some(logger::Tractor { facing, front, rear: rear.filter(|&on| !towed(Some(on))), ..logger::Tractor::standing_at(at) });
    match rear {
        Some(Attachment::Trailer) => {
            let load = (0..3).map(|_| pine(world, 8)).collect();
            trailer::hitch(world, load);
        }
        Some(Attachment::Jinker) => jinker::hitch(world, None),
        _ => {}
    }
    tractor::board(world, &mut Vec::new());
    world.check_invariants().unwrap();
}

/// Stands a riding mower there, the logger on it.
fn seat_on_mower(world: &mut World, at: (i32, i32), facing: Facing) {
    world.bought.extend([Item::PushMower, Item::RidingMower]);
    mower::arrive(world);
    let riding = world.mowers.riding.as_mut().expect("the riding mower");
    (riding.at, riding.facing, riding.driven) = (at, facing, true);
    truck::seat_at(&mut world.player, at, facing);
    world.check_invariants().unwrap();
}

/// Gives the logger the cow, led, straight behind them.
fn lead(world: &mut World, hitch: cow::Hitch) {
    world.bought.extend([Item::Cow, Item::Planter]);
    let feet = cow::feet(world);
    let (dx, dy) = world.player.facing.delta();
    let mut led = logger::Cow::standing_at(feet, &world.tuning.cow);
    let (gap, sled) = (world.tuning.cow.gap as i32, world.tuning.cow.sled_gap as i32);
    led.trail = (0..=gap + sled).rev().map(|k| (feet.0 - dx * k, feet.1 - dy * k)).collect();
    (led.place, led.led, led.hitch, led.facing) = (sled as usize, true, hitch, world.player.facing);
    world.cow = Some(led);
    world.check_invariants().unwrap();
}

#[test]
fn the_workshop_makes_a_gate_beside_the_fence_posts() {
    let mut world = World::new(1, priced("bench"));
    press(&mut world, A);
    assert_eq!(world.menu.map(|menu| menu.tab), Some(Tab::Make));
    let posts = workshop::on_offer(&world).iter().position(|&good| good == Good::Posts).expect("posts");
    assert_eq!(workshop::on_offer(&world)[posts + 1], Good::Gate);
    for _ in 0..=posts {
        press(&mut world, DOWN);
    }
    assert_eq!(menu::about(&world)[0], "Takes 2 pine 2 m.");
    let steps = workshop::work_steps(&world, Good::Gate);
    let events = held(&mut world, A, steps);
    assert!(events.contains(&Event::Made { good: Good::Gate, shelf: 1 }), "{events:?}");
    assert_eq!((Good::Gate.count_name(2), Good::Gate.armful()), ("2 Gates".to_string(), 1));
}

#[test]
fn set_down_from_below_it_lies_across_and_from_a_side_it_runs_down() {
    for (facing, size) in [(Facing::Up, (2, 1)), (Facing::Down, (2, 1)), (Facing::Left, (1, 2)), (Facing::Right, (1, 2))] {
        let mut world = field();
        world.arms = Some(Armful { good: Good::Gate, count: 1 });
        stand(&mut world, (140, 424), facing);
        let spot = decor::spot(&world).expect("a spot");
        assert_eq!((spot.refused, spot.cells.len(), spot.facing), (None, 2, facing.back()));
        assert_eq!(bar(&world), "X set down");
        let events = no_calls(press(&mut world, B));
        assert!(matches!(events[..], [Event::Placed { good: Good::Gate, .. }]), "{events:?}");
        let gate = world.yard.placed.last().expect("the gate");
        assert_eq!((gate.size(), gate.open), (size, false));
        assert!(gate.cells().iter().all(|&cell| world.map.is_solid(cell)), "shut, it is solid");
    }
}

#[test]
fn a_tap_opens_it_to_walk_through_and_another_shuts_it() {
    let mut world = field();
    assert_eq!(bar(&world), "Z open gate  hold Z pick up");
    held(&mut world, UP, 20);
    assert_eq!(world.player.feet().y, 452.0, "walked into the gate");
    held(&mut world, Input::NONE, 1);
    let events = tap(&mut world);
    assert!(opened(&events), "{events:?}");
    assert_eq!(World::sound(&events[0]), Some("gate"));
    let cells = gate_of(&world, Facing::Down).cells();
    for &cell in &cells {
        assert_eq!(world.map.kind(cell), Some("gate_grass"));
        // No building goes over it, and no good on it.
        assert!(decor::standing(&world.map, cell) && !world.map.is_solid(cell));
        assert!(matches!(decor::refusal(&world, &[cell]), Some(decor::Refusal::Taken { .. })));
        assert_eq!(planting::refusal(&world, cell), Some(planting::Refusal::Ground));
    }
    assert_eq!(bar(&world), "Z shut gate  hold Z pick up");
    walk_feet(&mut world, (172, 430), &mut |world| {
        // Standing in it, it is not offered.
        if world.player.body.rect().overlaps(ACROSS) {
            assert_eq!(gate::at_hand(world), None);
        }
    });
    walk_feet(&mut world, (172, 440), &mut |_| {});
    held(&mut world, Input::NONE, 1);
    let events = tap(&mut world);
    assert!(shut(&events), "{events:?}");
    assert_eq!(World::sound(&events[0]), Some("gate"));
    assert!(cells.iter().all(|&cell| world.map.kind(cell) == Some("prop")));
    held(&mut world, DOWN, 20);
    assert_eq!(world.player.feet().y, 440.0, "walked into the gate shut again");
}

#[test]
fn in_the_gateway_a_does_not_shut_it_on_the_logger() {
    let mut world = field();
    toggle(&mut world, Facing::Down);
    for facing in Facing::ALL {
        for y in 441..452 {
            for x in 171..=181 {
                stand(&mut world, (x, y), facing);
                assert_eq!(gate::faced_open(&world), None, "({x}, {y}) {facing:?}");
            }
        }
    }
    stand(&mut world, (176, 446), Facing::Up);
    assert!(tap(&mut world).is_empty());
    assert!(gate_of(&world, Facing::Down).open);
}

#[test]
fn wherever_a_tap_opens_it_a_second_tap_shuts_it() {
    let mut found = [0; 4];
    for (side, facing) in Facing::ALL.into_iter().enumerate() {
        let gate = if facing.is_across() { Facing::Right } else { Facing::Down };
        for along in -10..=26 {
            for off in 0..3 {
                let feet = match facing {
                    Facing::Up => (168 + along, 452 + off),
                    Facing::Down => (168 + along, 440 - off),
                    Facing::Right => (213 - off, 418 + along),
                    Facing::Left => (227 + off, 418 + along),
                };
                let mut world = field();
                stand(&mut world, feet, facing);
                if gate::faced_shut(&world).is_none() {
                    // A fence post is nearer: held, it still comes up, with the
                    // gate beside it open too.
                    toggle(&mut world, gate);
                    assert_eq!(gate::faced_open(&world), None, "{feet:?} {facing:?}");
                    if decor::faced(&world).is_some() {
                        let steps = world.tuning.haul.lift_steps;
                        let events = no_calls(held(&mut world, A, steps));
                        assert!(matches!(events[..], [Event::PickedUp { good: Good::Posts, .. }]), "{feet:?} {facing:?} {events:?}");
                    }
                    continue;
                }
                found[side] += 1;
                assert!(bar(&world).starts_with("Z open gate"), "{feet:?} {facing:?}");
                assert!(opened(&tap(&mut world)), "{feet:?} {facing:?}");
                assert_eq!(bar(&world), "Z shut gate  hold Z pick up", "{feet:?} {facing:?}");
                assert!(shut(&tap(&mut world)), "{feet:?} {facing:?}");
            }
        }
    }
    // Along the whole of its two cells, at each distance in reach.
    assert!(found.iter().all(|&count| count >= 3 * 15), "{found:?}");
}

/// Walked through and turned back to, an open gate is offered for long enough to
/// let go of the arrow: nothing stops the logger at it as at a shut one.
#[test]
fn walking_back_to_an_open_gate_there_is_time_to_shut_it() {
    let ways = [
        (Facing::Down, (176, 418), DOWN),
        (Facing::Down, (176, 474), UP),
        (Facing::Right, (194, 426), RIGHT),
        (Facing::Right, (246, 426), LEFT),
    ];
    for (gate, from, back) in ways {
        let mut world = field();
        toggle(&mut world, gate);
        stand(&mut world, from, if back.up { Facing::Up } else { Facing::Down });
        held(&mut world, back, 1);
        assert!(!bar(&world).contains("gate"), "{from:?}: {}", bar(&world));
        let mut seen = 0;
        let mut let_go = None;
        while gate::at_hand(&world).is_some() || seen == 0 {
            held(&mut world, back, 1);
            if bar(&world) == "Z shut gate  hold Z pick up" {
                seen += 1;
            }
            // A fifth of a second after the bar named it.
            if seen == 12 && let_go.is_none() {
                let_go = Some(world.clone());
            }
            assert!(seen < 60);
        }
        assert!(seen >= 15, "{from:?}: {seen} steps");
        let mut world = let_go.expect("still before it");
        held(&mut world, Input::NONE, 1);
        assert!(shut(&tap(&mut world)), "{from:?}");
    }
}

/// Farther off than a shut gate is in reach, an open one is offered only with
/// nothing between, and lets a menu's zone have `a` first.
#[test]
fn from_farther_off_an_open_gate_waits_for_whatever_else_wants_a() {
    let mut world = field();
    toggle(&mut world, Facing::Down);
    stand(&mut world, (176, 464), Facing::Up);
    assert!(gate::later(&world).is_some() && gate::faced_open(&world).is_none());
    // A post between, itself too far to lift.
    set_down_facing(&mut world, Good::Posts, Facing::Down, Cell::new(21, 56));
    set_down_facing(&mut world, Good::Posts, Facing::Down, Cell::new(22, 56));
    assert_eq!((gate::at_hand(&world), decor::faced(&world)), (None, None));
    // Before the end of the fence beside it, the gate is not offered.
    let mut world = field();
    toggle(&mut world, Facing::Down);
    stand(&mut world, (165, 462), Facing::Up);
    assert_eq!((gate::at_hand(&world), decor::faced(&world)), (None, None));
}

/// An open gate lying across at `cell`, the logger at `feet` more than a shut
/// one's reach off it, with nothing between.
fn gate_before(world: &mut World, cell: Cell, feet: (i32, i32), facing: Facing) {
    world.rail.until = 1_000_000;
    world.wildlife.animals.clear();
    set_down_facing(world, Good::Gate, facing.back(), cell);
    let index = world.yard.placed.len() - 1;
    gate::toggle(world, index, &mut Vec::new());
    stand(world, feet, facing);
    assert!(world.yard.placed[index].open);
}

/// Where a sign, a kiln, the cabin's door or the yard's spare refuses `a`, the
/// bar says so, and names no gate farther ahead that the press does not reach.
#[test]
fn a_gate_farther_ahead_is_not_offered_where_a_sign_or_a_zone_has_a() {
    type Refused = fn(&Event) -> bool;
    let mut hitched = world_at("planter_yard");
    hitched.cow = None;
    hitched.bought.push(Item::Workshop);
    workshop::raise(&mut hitched);
    gate_before(&mut hitched, Cell::new(17, 50), (139, 385), Facing::Down);
    // Led along the yard, a log on her sled.
    let log = pine(&mut hitched, 12);
    let (gap, sled) = (hitched.tuning.cow.gap as i32, hitched.tuning.cow.sled_gap as i32);
    let mut led = logger::Cow::standing_at((139, 385), &hitched.tuning.cow);
    led.trail = (0..=gap + sled).rev().map(|k| (139 + k, 385)).collect();
    (led.place, led.led, led.load) = (sled as usize, true, Some(log));
    hitched.cow = Some(led);
    hitched.check_invariants().expect("the cow led");
    let mut kiln = world_at("kiln_big");
    kiln.stock.clear();
    gate_before(&mut kiln, Cell::new(20, 56), (160, 436), Facing::Down);
    let mut bridge = world_at("bridge");
    bridge.money = 0;
    gate_before(&mut bridge, Cell::new(181, 121), (1441, 975), Facing::Right);
    let at: [(World, &str, Refused); 3] = [
        (hitched, "unload sled to swap  X put down", |event| matches!(event, Event::HitchRefused { .. })),
        (kiln, "kiln: fuel 4 m+, wood 0/30 m", |event| matches!(event, Event::KilnRefused { .. })),
        (bridge, "bridge: short $2000", |event| matches!(event, Event::PurchaseRefused { .. })),
    ];
    for (world, said, refused) in at {
        assert_eq!(bar(&world), said);
        for steps in [1, world.tuning.haul.lift_steps] {
            let mut tried = world.clone();
            let mut events = no_calls(held(&mut tried, A, steps));
            events.extend(no_calls(held(&mut tried, Input::NONE, 1)));
            assert!(matches!(&events[..], [event] if refused(event)), "{said}: {events:?}");
            assert_eq!(tried.yard.placed, world.yard.placed, "{said}");
        }
    }
}

/// From every start on foot, an open gate set down up to three cells ahead each
/// way: named, both its taps are its own, and not named, neither is.
#[test]
fn at_every_start_an_open_gate_ahead_is_named_just_when_a_is_its_own() {
    let seen = [AtomicUsize::new(0), AtomicUsize::new(0)];
    common::each(&logger::scenarios::STARTS, |start| {
        let mut clear = world_at(start);
        if !logger::shop::owned(&clear, Item::Workshop) {
            clear.bought.push(Item::Workshop);
            workshop::raise(&mut clear);
        }
        let on_foot = !truck::riding(&clear) && !mower::pushing(&clear) && !decor::seated(&clear);
        if !on_foot || clear.menu.is_some() || clear.cut.is_some() || logger::town::here(&clear) || logger::clock::asleep(&clear) || clear.check_invariants().is_err() {
            return;
        }
        for (facing, off) in Facing::ALL.into_iter().flat_map(|facing| (0..3).map(move |off| (facing, off))) {
            let mut world = clear.clone();
            world.player.facing = facing;
            world.prev_input = Input::NONE;
            let Some(ahead) = planting::ahead(&world.player, &world.map) else { continue };
            let (dx, dy) = facing.delta();
            let (col, row) = (ahead.col as i32 + dx * off, ahead.row as i32 + dy * off);
            if col < 0 || row < 0 {
                continue;
            }
            let cell = Cell::new(col as u32, row as u32);
            let size = if facing.is_across() { (1, 2) } else { (2, 1) };
            if decor::refusal(&world, &decor::cells_from(cell, size)).is_some() {
                continue;
            }
            set_down_facing(&mut world, Good::Gate, facing.back(), cell);
            let index = world.yard.placed.len() - 1;
            gate::toggle(&mut world, index, &mut Vec::new());
            let id = world.yard.placed[index].id;
            let said = bar(&world);
            let named = said.contains("Z shut gate");
            seen[usize::from(named)].fetch_add(1, Ordering::Relaxed);
            let mut tried = world.clone();
            let mut events = held(&mut tried, A, 1);
            events.extend(held(&mut tried, Input::NONE, 1));
            assert_eq!(events.contains(&Event::GateShut { decor: id }), named, "{start} {facing:?} {off}: {said}: {events:?}");
            let steps = world.tuning.haul.lift_steps;
            let events = held(&mut world, A, steps);
            let lifted = events.contains(&Event::PickedUp { decor: id, good: Good::Gate });
            assert!(!lifted || named, "{start} {facing:?} {off}: {said}: {events:?}");
            assert!(lifted || !said.contains("Z shut gate  hold Z pick up"), "{start} {facing:?} {off}: {said}: {events:?}");
        }
    });
    let seen = seen.map(AtomicUsize::into_inner);
    assert!(seen.iter().all(|&count| count > 60), "{seen:?}");
}

/// What lies on the ground or in reach before a gate farther ahead has `a`: a
/// path to lift or to add to an armful, a stump to grind, grass to plant.
#[test]
fn a_gate_farther_ahead_waits_for_the_path_the_stump_and_the_grass_before_it() {
    let mut open = field();
    toggle(&mut open, Facing::Down);
    let mut paved = open.clone();
    for (col, row) in [(21, 56), (22, 56), (21, 57)] {
        set_down_facing(&mut paved, Good::StonePath, Facing::Down, Cell::new(col, row));
    }
    stand(&mut paved, (172, 464), Facing::Up);
    assert_eq!(bar(&paved), "hold Z pick up path");
    let mut world = paved.clone();
    let steps = world.tuning.haul.lift_steps;
    let events = no_calls(held(&mut world, A, steps));
    assert!(matches!(events[..], [Event::PickedUp { good: Good::StonePath, .. }]), "{events:?}");
    let mut world = paved;
    world.arms = Some(Armful { good: Good::StonePath, count: 1 });
    assert!(bar(&world).starts_with("Z pick up"), "{}", bar(&world));
    let events = tap(&mut world);
    assert!(matches!(events[..], [Event::PickedUp { good: Good::StonePath, .. }]), "{events:?}");

    let mut world = open.clone();
    world.bought.push(Item::Grinder);
    let id = world.ids.next_id();
    let cell = Cell::new(21, 57);
    world.stumps.push(logger::Stump { id, species: Species::Pine, cell, look: logger::Look::of(cell), ground: 0, giant: false });
    stand(&mut world, (172, 468), Facing::Up);
    assert_eq!(bar(&world), "Z grind stump");
    tap(&mut world);
    assert!(world.player.chop.is_some());

    // Out of the gate's own cells' reach the grass is planted; with the gate the
    // very next cell there is nothing before it, and it is shut.
    let mut offered = [0; 2];
    for off in 4..=15 {
        let mut world = open.clone();
        in_season(&mut world, Season::Spring);
        world.saplings = 3;
        stand(&mut world, (172, 452 + off), Facing::Up);
        let (said, events) = (bar(&world), tap(&mut world));
        if said.contains("Z plant 3") {
            assert!(!said.contains("gate"), "{off}: {said}");
            assert!(world.saplings == 2 && !shut(&events), "{off}: {events:?}");
            offered[0] += 1;
        } else {
            assert_eq!(said, "Z shut gate  hold Z pick up", "{off}");
            assert!(shut(&events), "{off}: {events:?}");
            offered[1] += 1;
        }
    }
    assert!(offered[0] >= 6 && offered[1] >= 4, "{offered:?}");
}

/// Wood at hand has both taps before a gate in reach, shut or open, and the bar
/// names the wood's alone.
#[test]
fn wood_at_hand_beside_a_gate_has_the_only_tap_on_the_bar() {
    for open in [false, true] {
        let mut world = world_at("hauling");
        world.rail.until = 1_000_000;
        world.wildlife.animals.clear();
        world.cow = None;
        set_down_facing(&mut world, Good::Gate, Facing::Left, Cell::new(15, 49));
        let index = world.yard.placed.len() - 1;
        if open {
            gate::toggle(&mut world, index, &mut Vec::new());
        }
        let piece = pine(&mut world, 5);
        world.trunks.push(piece.lying(Cell::new(14, 48), Facing::Down));
        stand(&mut world, (115, 403), Facing::Right);
        assert_eq!(bar(&world), "Z cut  hold Z lift 2.5 m", "open: {open}");
        let mut tried = world.clone();
        tap(&mut tried);
        assert!(tried.cut.is_some() && tried.yard.placed == world.yard.placed);
        let steps = world.tuning.haul.lift_steps;
        let events = no_calls(held(&mut world, A, steps));
        assert!(matches!(events[..], [Event::Lifted { .. }]), "{events:?}");
    }
}

/// A gate at the edge of the drop zone, from in it: one meaning to a tap.
#[test]
fn beside_the_drop_zone_the_tap_that_opens_it_shuts_it() {
    let mut world = field();
    let zone = warehouse::drop_zone(&world.map, world.warehouse);
    let (x, y) = (zone.right() as i32, zone.center().y as i32);
    let cell = world.map.cell_at(vec2(x as f32 + 1.0, y as f32)).expect("on the map");
    assert_eq!(decor::refusal(&world, &decor::cells_from(cell, (1, 2))), None);
    set_down_facing(&mut world, Good::Gate, Facing::Left, cell);
    let feet = (x - 3, y + 2);
    stand(&mut world, feet, Facing::Right);
    assert!(warehouse::in_zone(&world));
    assert_eq!(bar(&world), "Z open gate  hold Z pick up");
    assert!(!menu::can_open(&world));
    assert!(opened(&tap(&mut world)));
    assert_eq!(bar(&world), "Z shut gate  hold Z pick up");
    assert!(shut(&tap(&mut world)));
    assert!(world.menu.is_none());
    // A pixel or two farther off than that the zone's own menu has it.
    assert!(opened(&tap(&mut world)));
    stand(&mut world, (feet.0 - 6, feet.1), Facing::Right);
    assert!(warehouse::in_zone(&world) && gate::at_hand(&world).is_none());
    assert!(bar(&world).contains("Z warehouse") && !bar(&world).contains("gate"), "{}", bar(&world));
    tap(&mut world);
    assert!(world.menu.is_some());
}

#[test]
fn a_held_lifts_it_open_or_shut_and_it_is_set_down_shut() {
    for open in [false, true] {
        let mut world = field();
        let (index, gate) = (index_facing(&world, Facing::Down), gate_of(&world, Facing::Down).clone());
        if open {
            assert!(opened(&tap(&mut world)));
        }
        let steps = world.tuning.haul.lift_steps;
        let events = no_calls(held(&mut world, A, steps));
        assert_eq!(events, [Event::PickedUp { decor: gate.id, good: Good::Gate }]);
        assert!(world.yard.placed.get(index).is_none_or(|other| other.id != gate.id));
        assert!(gate.cells().iter().all(|&cell| world.map.kind(cell) == Some("grass")));
        held(&mut world, Input::NONE, 1);
        press(&mut world, B);
        let again = gate_of(&world, Facing::Down);
        assert_eq!((again.cell, again.open), (gate.cell, false));
    }
}

#[test]
fn it_stands_open_on_dirt_and_gravel_as_their_look_alike() {
    for (ground, open, solid) in [("dirt", "gate_dirt", "decor_dirt"), ("gravel", "gate_gravel", "decor_gravel")] {
        let mut world = field();
        let corner = Cell::new(15, 60);
        for col in 15..17 {
            world.map.set(Cell::new(col, 60), ground);
        }
        set_down_facing(&mut world, Good::Gate, Facing::Up, corner);
        for kind in [open, solid] {
            toggle(&mut world, Facing::Up);
            assert_eq!(world.map.kind(corner), Some(kind));
        }
    }
}

#[test]
fn it_is_not_shut_on_what_lies_or_stands_in_the_gateway() {
    let mut world = field();
    toggle(&mut world, Facing::Down);
    let clear = world.clone();
    let check = |world: &mut World, why: Refusal, words: &str| {
        assert_eq!(refused(&toggle(world, Facing::Down)), Some(why));
        assert!(gate_of(world, Facing::Down).open);
        assert_eq!(why.hint(), words);
    };
    // Wood.
    let mut world = clear.clone();
    let log = pine(&mut world, 4);
    world.trunks.push(log.lying(Cell::new(21, 54), Facing::Down));
    check(&mut world, Refusal::Trunk { trunk: log.id }, "wood in the way");
    // A truck, a mower and an animal.
    let mut world = clear.clone();
    park(&mut world, (176, 446), Facing::Up, false);
    check(&mut world, Refusal::Vehicle, "vehicle in the way");
    let mut world = clear.clone();
    seat_on_mower(&mut world, (176, 446), Facing::Up);
    check(&mut world, Refusal::Vehicle, "vehicle in the way");
    let mut world = clear.clone();
    animals::add(&mut world, animals::Kind::Rabbit, vec2(176.0, 445.0));
    check(&mut world, Refusal::Animal, "animal in the way");
    // The tap at it says so, and the bar, and it is lifted all the same.
    stand(&mut world, (176, 452), Facing::Up);
    world.wildlife.animals[0].at = vec2(176.0, 443.0);
    assert_eq!(bar(&world), "animal in the way");
    let mut events = Vec::new();
    let index = index_facing(&world, Facing::Down);
    gate::toggle(&mut world, index, &mut events);
    assert_eq!(World::sound(&events[0]), Some("refused"));
}

#[test]
fn the_cow_holds_it_only_with_her_feet_her_sled_or_the_way_she_has_to_walk() {
    let clear = {
        let mut world = field();
        toggle(&mut world, Facing::Down);
        world
    };
    for hitch in [cow::Hitch::Sled, cow::Hitch::Planter] {
        let mut seen = Vec::new();
        // The logger walked up through it, the cow behind them, a pixel at a
        // time: nothing yet, the lead, the cow, the sled, and clear again.
        for y in (380..=460).rev() {
            let mut world = clear.clone();
            stand(&mut world, (176, y), Facing::Up);
            lead(&mut world, hitch);
            let index = index_facing(&world, Facing::Down);
            let why = gate::refusal(&world, index);
            if seen.last() != Some(&why) {
                seen.push(why);
            }
            // Clear, it shuts, and the game is sound.
            if why.is_none() && !world.player.body.rect().overlaps(ACROSS) {
                assert!(matches!(toggle(&mut world, Facing::Down), Event::GateShut { .. }), "{y}");
            }
        }
        assert_eq!(seen, [None, Some(Refusal::Cow), Some(Refusal::Hitch { hitch }), None], "{hitch:?}");
    }
    let words = [cow::Hitch::Sled, cow::Hitch::Planter].map(|hitch| Refusal::Hitch { hitch }.hint());
    assert_eq!(words, ["sled in the way", "planter in the way"]);
    // Standing in any cell round either gate, she never holds it.
    let mut world = clear;
    toggle(&mut world, Facing::Right);
    world.bought.push(Item::Cow);
    stand(&mut world, (140, 480), Facing::Up);
    for (facing, cells) in [
        (Facing::Down, (19..25).flat_map(|col| [(col, 54), (col, 56)]).collect::<Vec<_>>()),
        (Facing::Right, (50..56).flat_map(|row| [(25, row), (30, row)]).collect()),
    ] {
        for (col, row) in cells {
            let cell = world.map.cell_rect(Cell::new(col, row));
            let feet = (cell.center().x as i32, cell.bottom() as i32);
            world.cow = Some(logger::Cow::standing_at(feet, &world.tuning.cow));
            if world.check_invariants().is_err() {
                // Her sled would stand in a fence.
                continue;
            }
            assert!(matches!(toggle(&mut world, facing), Event::GateShut { .. }), "at ({col}, {row})");
            toggle(&mut world, facing);
        }
    }
}

#[test]
fn the_cow_led_into_a_pen_is_let_go_and_the_gate_shut_behind_her() {
    for hitch in [cow::Hitch::Sled, cow::Hitch::Planter] {
        for loaded in [false, true] {
            if loaded && hitch == cow::Hitch::Planter {
                continue;
            }
            let mut world = field();
            stand(&mut world, (176, 500), Facing::Up);
            lead(&mut world, hitch);
            if loaded {
                let log = pine(&mut world, 12);
                world.cow.as_mut().expect("the cow").load = Some(log);
            }
            walk_feet(&mut world, (176, 452), &mut |_| {});
            held(&mut world, Input::NONE, 1);
            assert!(opened(&tap(&mut world)));
            walk_feet(&mut world, (176, 404), &mut |_| {});
            held(&mut world, Input::NONE, 1);
            if !loaded {
                assert!(no_calls(press(&mut world, B)).contains(&Event::LeadDropped));
            }
            // Round her and back to the gate from inside, and shut it. With a
            // log on the sled she is led still, and shut in from outside it.
            if loaded {
                assert!(matches!(toggle(&mut world, Facing::Down), Event::GateShut { .. }));
            } else {
                walk_feet(&mut world, (200, 404), &mut |_| {});
                walk_feet(&mut world, (200, 440), &mut |_| {});
                walk_feet(&mut world, (180, 440), &mut |_| {});
                stand(&mut world, (180, 440), Facing::Down);
                assert!(bar(&world).starts_with("Z shut gate"), "{}", bar(&world));
                assert!(shut(&tap(&mut world)));
            }
            // Led on, all is well.
            if !loaded {
                walk_feet(&mut world, (200, 440), &mut |_| {});
                walk_feet(&mut world, (200, 420), &mut |_| {});
                walk_feet(&mut world, (185, 420), &mut |_| {});
                stand(&mut world, (185, 420), Facing::Left);
                let events = tap(&mut world);
                assert!(matches!(events[..], [Event::LeadTaken { .. }]), "{events:?}");
            }
            held(&mut world, UP, 60);
            held(&mut world, RIGHT, 60);
        }
    }
}

#[test]
fn an_empty_jinkers_old_trail_is_forgotten_behind_a_gate_shut_a_post_set_down_or_a_sapling() {
    for good in [Some(Good::Gate), Some(Good::Posts), None] {
        let mut world = world_at("jinker");
        world.rail.until = 1_000_000;
        world.wildlife.animals.clear();
        // The jinker came to the giant's butt from the side, over open ground.
        let path = &world.jinker.as_ref().expect("the jinker").path;
        let (bunk, place, rope) = (path.trail[path.place], path.place, path.trail[path.place..].to_vec());
        assert_eq!(place, 0);
        let step = if path.facing.is_across() { [(0, 1), (0, -1)] } else { [(1, 0), (-1, 0)] };
        let back = |(dx, dy): (i32, i32), k: i32| (bunk.0 + dx * k, bunk.1 + dy * k);
        let way = (step.into_iter())
            .find(|&way| (1..=80).all(|k| trailer::free(&world.map, back(way, k))))
            .expect("open ground beside the jinker");
        let (x, y) = back(way, 50);
        let cell = world.map.cell_at(vec2(x as f32, y as f32)).expect("on the map");
        if good == Some(Good::Gate) {
            // Open as it drove through, along its way.
            set_down_facing(&mut world, Good::Gate, if way.0 == 0 { Facing::Down } else { Facing::Right }, cell);
            let index = world.yard.placed.len() - 1;
            gate::toggle(&mut world, index, &mut Vec::new());
            assert!(world.yard.placed[index].open);
        }
        let mut trail: Vec<_> = (1..=80).rev().map(|k| back(way, k)).collect();
        trail.extend(rope);
        let path = &mut world.jinker.as_mut().expect("the jinker").path;
        (path.trail, path.place) = (trail, 80);
        world.check_invariants().expect("the jinker drove in from the side");
        if good == Some(Good::Gate) {
            let index = world.yard.placed.len() - 1;
            let mut events = Vec::new();
            gate::toggle(&mut world, index, &mut events);
            assert!(shut(&events), "{events:?}");
        } else if let Some(good) = good {
            set_down_facing(&mut world, good, Facing::Down, cell);
        } else {
            world.saplings = 1;
            assert_eq!(planting::refusal(&world, cell), None);
            planting::plant(&mut world, cell, &mut Vec::new());
        }
        let place = |world: &World| world.jinker.as_ref().expect("the jinker").path.place;
        assert!(good.is_none() || place(&world) < 60, "{good:?}");
        // The dolly rolls back only as far as there is room.
        let steps = world.tuning.jinker.winch_steps;
        let events = held(&mut world, SHIFT, steps);
        assert!(events.iter().any(|event| matches!(event, Event::Winched { .. })), "{good:?}");
        world.check_invariants().expect("the giant on");
        assert!(place(&world) < 60, "{good:?}");
    }
}

#[test]
fn with_full_hands_a_opens_and_shuts_it_and_nothing_is_dropped() {
    let mut world = field();
    let log = pine(&mut world, 4);
    world.carry = Some(log.clone());
    assert_eq!(bar(&world), "Z open gate");
    assert!(opened(&tap(&mut world)));
    assert!(bar(&world).starts_with("Z shut gate"), "{}", bar(&world));
    assert!(shut(&tap(&mut world)));
    assert_eq!(world.carry, Some(log));
    // Fence posts in the arms: the gate, wherever a post is in reach too.
    world.carry = None;
    let arms = Some(Armful { good: Good::Posts, count: 1 });
    for x in 160..=192 {
        world.arms = arms;
        stand(&mut world, (x, 452), Facing::Up);
        let (said, at_hand) = (bar(&world), gate::at_hand(&world));
        let events = tap(&mut world);
        match at_hand {
            Some(_) => {
                assert_eq!(said, "Z open gate", "{x}");
                assert!(opened(&events), "{x}: {events:?}");
                assert_eq!(bar(&world), "Z shut gate", "{x}");
                assert!(shut(&tap(&mut world)), "{x}");
                assert_eq!(world.arms, arms);
            }
            None => assert!(!said.contains("gate"), "{x}: {said}"),
        }
        if world.arms != arms {
            world = field();
        }
    }
}

/// Drives with `input` until `there`, at most `steps` steps.
fn drive_until(world: &mut World, what: &str, input: Input, there: impl Fn(&World) -> bool) {
    for _ in 0..400 {
        if there(world) {
            return;
        }
        held(world, input, 1);
    }
    panic!("{what} did not get through, holding {input:?}, from {:?}", world.player.feet());
}

/// The arrows of `facing`, and with them the arrow that slides toward higher
/// (`1`) or lower (`-1`) x or y, or neither.
fn arrows(facing: Facing, slide: i32) -> Input {
    let mut input = match facing {
        Facing::Up => UP,
        Facing::Down => DOWN,
        Facing::Left => LEFT,
        Facing::Right => RIGHT,
    };
    if facing.is_across() {
        (input.down, input.up) = (slide > 0, slide < 0);
    } else {
        (input.right, input.left) = (slide > 0, slide < 0);
    }
    input
}

#[test]
fn every_vehicle_drives_through_both_gates_both_ways_straight_and_along_the_fence() {
    type Ends = (Option<Attachment>, Option<Attachment>);
    #[derive(Clone, Copy, Debug)]
    enum Vehicle {
        Truck,
        Tractor(Ends),
        Mower,
    }
    let all = [
        Vehicle::Truck,
        Vehicle::Tractor((Some(Attachment::Head), None)),
        Vehicle::Tractor((Some(Attachment::Grapple), Some(Attachment::Trailer))),
        Vehicle::Tractor((Some(Attachment::Processor), Some(Attachment::Jinker))),
        Vehicle::Tractor((None, Some(Attachment::Grinder))),
        Vehicle::Mower,
    ];
    common::each(&all, |&vehicle| {
        for facing in Facing::ALL {
            let gate = if facing.is_across() { SIDE.center() } else { ACROSS.center() };
            let (dx, dy) = facing.delta();
            for slide in [0, 1, -1] {
                // In front of the fence, off to a side to slide in from it.
                let off = -slide * 9;
                let at = if facing.is_across() {
                    (gate.x as i32 - dx * 40, gate.y as i32 + off)
                } else {
                    (gate.x as i32 + off, gate.y as i32 - dy * 40)
                };
                let mut world = field();
                world.tuning.truck.speed = 120.0;
                match vehicle {
                    Vehicle::Truck => {
                        world.bought.push(Item::TruckTrailer);
                        park(&mut world, at, facing, true);
                    }
                    Vehicle::Tractor((front, rear)) => seat_in_tractor(&mut world, at, facing, front, rear),
                    Vehicle::Mower => seat_on_mower(&mut world, at, facing),
                }
                let what = format!("{vehicle:?} {facing:?} sliding {slide}");
                // Up to it, and `a` opens it.
                drive_until(&mut world, &what, arrows(facing, 0), |world| gate::shut_ahead(world).is_some());
                held(&mut world, Input::NONE, 1);
                assert!(bar(&world).starts_with("Z open gate"), "{what}: {}", bar(&world));
                assert!(line(&hints(&world)).len() < COLUMNS, "{what}: {}", bar(&world));
                assert!(opened(&tap(&mut world)), "{what}");
                let past = |world: &World| {
                    let feet = world.player.body.rect().center() - gate;
                    feet.x * dx as f32 + feet.y * dy as f32 > 60.0
                };
                // While the arrows are held no gate is offered to shut.
                drive_until(&mut world, &what, arrows(facing, slide), |world| {
                    let still = world.prev_input == Input::NONE;
                    assert!(still || !bar(world).contains("shut gate"), "{what}: {}", bar(world));
                    let feet = world.player.body.rect().center() - gate;
                    feet.x * dx as f32 + feet.y * dy as f32 > 0.0
                });
                drive_until(&mut world, &what, arrows(facing, 0), past);
                // Whatever it tows is through too, or it is refused.
                let _ = toggle(&mut world, if facing.is_across() { Facing::Right } else { Facing::Down });
                held(&mut world, arrows(facing, 0), 20);
            }
        }
    });
}

#[test]
fn from_the_seat_a_shuts_an_open_gate_ahead_while_no_arrow_is_held() {
    let seats: [&dyn Fn(&mut World); 3] = [
        &|world| park(world, (176, 459), Facing::Up, true),
        &|world| seat_in_tractor(world, (176, 459), Facing::Up, Some(Attachment::Head), None),
        &|world| seat_on_mower(world, (176, 459), Facing::Up),
    ];
    for (index, seat) in seats.iter().enumerate() {
        let mut world = field();
        seat(&mut world);
        assert!(opened(&tap(&mut world)), "{index}");
        assert!(bar(&world).starts_with("Z shut gate"), "{index}: {}", bar(&world));
        // An arrow held: neither said nor done.
        held(&mut world, RIGHT, 1);
        assert!(!bar(&world).contains("gate"), "{index}: {}", bar(&world));
        let events = held(&mut world, Input { a: true, ..RIGHT }, 1);
        assert!(!events.iter().any(|event| matches!(event, Event::GateShut { .. })), "{index}");
        let mut world = field();
        seat(&mut world);
        tap(&mut world);
        assert!(shut(&tap(&mut world)), "{index}");
        // With wood in it, nothing is offered.
        assert!(opened(&tap(&mut world)));
        let log = pine(&mut world, 4);
        world.trunks.push(log.lying(Cell::new(21, 54), Facing::Down));
        assert!(!bar(&world).contains("gate"), "{index}: {}", bar(&world));
        assert!(tap(&mut world).iter().all(|event| !matches!(event, Event::GateRefused { .. } | Event::GateShut { .. })));
    }
}

#[test]
fn a_shut_gate_ahead_comes_before_the_drop_zone_and_an_open_one_never_there() {
    let mut world = World::new(1, priced("gated"));
    world.rail.until = 1_000_000;
    world.wildlife.animals.clear();
    let zone = warehouse::drop_zone(&world.map, world.warehouse);
    // A gate just off the zone's side, the truck in the zone facing it.
    let row = world.map.cell_at(zone.center()).expect("the zone's row").row;
    let (corner, at) = (row - 3..=row + 3)
        .flat_map(|row| (15..40).map(move |col| Cell::new(col, row)))
        .find_map(|corner| {
            let gate = decor::cells_from(corner, (1, 2));
            let rect = world.map.cell_rect(corner);
            let at = (rect.x as i32 - 14, rect.y as i32);
            let there = zone.contains(vec2(at.0 as f32, at.1 as f32)) && decor::refusal(&world, &gate).is_none();
            there.then_some((corner, at))
        })
        .expect("room for a gate by the zone");
    set_down_facing(&mut world, Good::Gate, Facing::Left, corner);
    park(&mut world, at, Facing::Right, true);
    assert!(warehouse::in_zone(&world));
    assert!(bar(&world).starts_with("Z open gate"), "{}", bar(&world));
    assert!(opened(&tap(&mut world)));
    assert_eq!(world.menu, None);
    assert!(bar(&world).starts_with("Z load truck"), "{}", bar(&world));
    assert!(tap(&mut world).is_empty());
    assert!(world.menu.is_some());
}

#[test]
fn a_grapple_with_a_log_opens_a_gate_and_a_truck_in_the_gateway_is_boarded() {
    let mut world = field();
    seat_in_tractor(&mut world, (176, 460), Facing::Up, Some(Attachment::Grapple), None);
    let log = pine(&mut world, 8);
    world.tractor.as_mut().expect("the tractor").jaws = Some(log.clone());
    assert!(opened(&tap(&mut world)));
    assert_eq!(world.tractor.as_ref().and_then(|tractor| tractor.jaws.clone()), Some(log));
    assert!(!bar(&world).contains("gate"), "{}", bar(&world));
    // A truck in the gateway, from beside the open gate.
    let mut world = field();
    toggle(&mut world, Facing::Down);
    park(&mut world, (176, 443), Facing::Up, false);
    stand(&mut world, (176, 454), Facing::Up);
    assert_eq!(bar(&world), "Z drive");
    assert!(tap(&mut world).contains(&Event::Boarded));
    // One parked at a shut gate waits: the bar names the gate alone.
    let mut world = field();
    park(&mut world, (187, 457), Facing::Up, false);
    stand(&mut world, (179, 452), Facing::Up);
    assert!(truck::can_board(&world));
    assert_eq!(bar(&world), "Z open gate  hold Z pick up");
    assert!(opened(&tap(&mut world)));
}

#[test]
fn pushing_the_mower_a_opens_a_gate_and_does_not_shut_it() {
    let mut world = field();
    world.bought.push(Item::PushMower);
    mower::arrive(&mut world);
    stand(&mut world, (176, 480), Facing::Up);
    world.mowers.push = Some(logger::mower::PushMower { at: (176, 469), facing: Facing::Up, held: true });
    held(&mut world, UP, 80);
    held(&mut world, Input::NONE, 1);
    assert_eq!(bar(&world), "Z open gate  X let go  Shift lift");
    assert!(opened(&tap(&mut world)));
    assert!(!bar(&world).contains("gate"), "{}", bar(&world));
    assert!(tap(&mut world).is_empty());
    held(&mut world, UP, 120);
    assert!(world.player.feet().y < 430.0, "pushed through");
}

#[test]
fn a_cow_beside_a_fence_or_a_gate_never_shares_a_tap_with_it() {
    for (feet, facing) in [((176, 452), Facing::Up), ((160, 452), Facing::Up), ((213, 424), Facing::Right), ((213, 440), Facing::Right)] {
        let mut world = field();
        world.bought.push(Item::Cow);
        let mut seen = [false; 2];
        for dx in -14..=14 {
            for dy in -8..=10 {
                world.cow = None;
                stand(&mut world, feet, facing);
                world.cow = Some(logger::Cow::standing_at((feet.0 + dx, feet.1 + dy), &world.tuning.cow));
                if world.check_invariants().is_err() {
                    continue;
                }
                let said = bar(&world);
                assert!(said.matches("Z ").count() - said.matches("hold Z ").count() <= 1, "{said}");
                assert!(!(said.contains("lead cow") && said.contains("pick up")), "{said}");
                let mut tried = world.clone();
                let events = tap(&mut tried);
                let led = events.iter().any(|event| matches!(event, Event::LeadTaken { .. }));
                assert_eq!(led, said.contains("lead cow"), "{said}: {events:?}");
                seen[usize::from(led)] = true;
            }
        }
        assert!(seen[0], "at {feet:?} the fence never had it");
        // Turned to her, away from the fence, she has it.
        world.cow = None;
        stand(&mut world, feet, facing.back());
        let (dx, dy) = facing.back().delta();
        world.cow = Some(logger::Cow::standing_at((feet.0 + dx * 12, feet.1 + dy * 9), &world.tuning.cow));
        assert_eq!(bar(&world), "Z lead cow");
    }
}

/// The cow stands in the logger's own row at a gate, as she does grazing just
/// inside it, or behind them: facing the gate, both taps are the gate's.
#[test]
fn a_cow_beside_the_logger_at_a_gate_leaves_it_both_taps() {
    for (cow_at, y, facing) in [((172, 440), 440, Facing::Down), ((177, 462), 452, Facing::Up)] {
        for x in 169..=183 {
            let mut world = field();
            world.bought.push(Item::Cow);
            stand(&mut world, (x, y), facing);
            world.cow = Some(logger::Cow::standing_at(cow_at, &world.tuning.cow));
            world.check_invariants().unwrap();
            assert_eq!(bar(&world), "Z open gate  hold Z pick up", "{x} {facing:?}");
            assert!(opened(&tap(&mut world)), "{x} {facing:?}");
            assert_eq!(bar(&world), "Z shut gate  hold Z pick up", "{x} {facing:?}");
            assert!(shut(&tap(&mut world)), "{x} {facing:?}");
        }
    }
}

#[test]
fn at_a_gate_the_way_to_let_go_of_the_cow_is_always_named() {
    let mut lines = Vec::new();
    for open in [false, true] {
        for hitch in [cow::Hitch::Sled, cow::Hitch::Planter] {
            for (saplings, day) in [(0, 9), (88, 9), (0, 1), (88, 1)] {
                let mut world = field();
                world.clock.day = day;
                world.saplings = saplings;
                if open {
                    toggle(&mut world, Facing::Down);
                }
                lead(&mut world, hitch);
                let said = bar(&world);
                let gate = if open { "Z shut gate" } else { "Z open gate" };
                assert!(said.contains(gate) && said.contains("X let go"), "{said}");
                assert!(said.len() < COLUMNS, "{said}");
                lines.push(said);
                if hitch == cow::Hitch::Sled {
                    let log = pine(&mut world, 12);
                    world.cow.as_mut().expect("the cow").load = Some(log);
                    let said = bar(&world);
                    assert!(said.contains(gate) && said.len() < COLUMNS, "{said}");
                }
            }
        }
    }
    assert_eq!(lines[0], "Z open gate  hold Z pick up  X let go");
}

#[test]
fn water_and_a_path_by_an_open_gate_do_not_take_its_tap() {
    let mut world = field();
    toggle(&mut world, Facing::Down);
    // Saplings in hand and a rod: the bar and the tap are the gate's.
    world.saplings = 4;
    world.bought.push(Item::Rod);
    assert_eq!(bar(&world), "Z shut gate  hold Z pick up");
    assert!(shut(&tap(&mut world)));
    assert_eq!(world.saplings, 4);
    // With an animal in the gateway nothing on the bar has a key, and still no
    // cast over the gate is offered; farther off, the path before it is lifted.
    let blocked = || {
        let mut world = field();
        toggle(&mut world, Facing::Down);
        world.saplings = 4;
        world.bought.push(Item::Rod);
        animals::add(&mut world, animals::Kind::Rabbit, vec2(176.0, 443.0));
        world
    };
    let mut world = blocked();
    for col in 21..=22 {
        world.map.set(Cell::new(col, 54), "water");
    }
    assert!(logger::fishing::spot(&world).is_some(), "water within a cast");
    assert_eq!(bar(&world), "animal in the way");
    assert!(matches!(tap(&mut world)[..], [Event::GateRefused { why: Refusal::Animal, .. }]));
    assert!(world.fishing.is_none());
    let mut world = blocked();
    set_down_facing(&mut world, Good::StonePath, Facing::Down, Cell::new(21, 56));
    stand(&mut world, (172, 462), Facing::Up);
    assert!(decor::faced_flat(&world).is_some(), "a path ahead");
    assert_eq!(bar(&world), "hold Z pick up path");
    let steps = world.tuning.haul.lift_steps;
    let events = no_calls(held(&mut world, A, steps));
    assert!(matches!(events[..], [Event::PickedUp { good: Good::StonePath, .. }]), "{events:?}");
}

#[test]
fn the_animals_cross_an_open_gate_and_not_a_shut_one() {
    let mut world = field();
    let ways = [(vec2(176.0, 432.0), vec2(176.0, 456.0)), (vec2(204.0, 426.0), vec2(236.0, 426.0))];
    for (gate, (from, to)) in [Facing::Down, Facing::Right].into_iter().zip(ways) {
        for kind in [animals::Kind::Rabbit, animals::Kind::Fox] {
            assert!(!animals::clear_way(&world.map, kind, from, to), "{kind:?} through a shut gate");
        }
        toggle(&mut world, gate);
        for kind in [animals::Kind::Rabbit, animals::Kind::Fox] {
            assert!(animals::clear_way(&world.map, kind, from, to), "{kind:?} through an open gate");
        }
    }
}

/// The names, flips and tops of the sprites drawn for decoration `id`, each
/// with its place in the draw list.
fn sprites_of(world: &World, id: u32) -> Vec<(usize, &'static str, bool, u32)> {
    (draw_list(world).commands().iter().enumerate())
        .filter(|(_, command)| command.tag.is_some_and(|tag| tag.kind == DECOR_TAG && tag.id == id))
        .filter_map(|(at, command)| match command.op {
            engine::Op::Sprite { name, flip_x, frame, .. } => Some((at, name, flip_x, frame)),
            _ => None,
        })
        .collect()
}

#[test]
fn it_is_drawn_shut_and_open_each_way_joined_to_its_fence() {
    let looks = |world: &World, facing| -> Vec<_> {
        let id = gate_of(world, facing).id;
        sprites_of(world, id).into_iter().map(|(_, name, flip, frame)| (name, flip, frame)).collect()
    };
    let mut world = field();
    let rails = [("gate_rail", false, 0); 2];
    assert_eq!(looks(&world, Facing::Down), [&[("gate", false, 0)], &rails[..]].concat());
    assert_eq!(looks(&world, Facing::Right), [("gate_side", false, 0), ("fence_rail_down", false, 0)]);
    toggle(&mut world, Facing::Down);
    toggle(&mut world, Facing::Right);
    assert_eq!(looks(&world, Facing::Down), [&[("gate_leaf", false, 0), ("gate", false, 1)], &rails[..]].concat());
    assert_eq!(looks(&world, Facing::Right), [("gate_leaf_side", false, 0), ("gate_side", false, 1), ("fence_rail_down", false, 0)]);
    // Turned the other way each hangs on its other end, and with no fence it
    // has no rails.
    for (facing, open, look) in [
        (Facing::Up, false, vec![("gate", true, 0)]),
        (Facing::Up, true, vec![("gate_leaf", true, 0), ("gate", true, 1)]),
        (Facing::Left, false, vec![("gate_side", true, 0)]),
        (Facing::Left, true, vec![("gate_leaf_side", true, 0), ("gate_side", true, 1)]),
    ] {
        let mut world = field();
        set_down_facing(&mut world, Good::Gate, facing, Cell::new(18, 52));
        if open {
            toggle(&mut world, facing);
        }
        assert_eq!(looks(&world, facing), look, "{facing:?} {open}");
    }
}

#[test]
fn a_truck_in_the_gateway_is_between_its_posts() {
    let truck_at = |world: &World| common::index_of(&draw_list(world), truck::TRUCK_TAG, 0);
    let mut world = field();
    toggle(&mut world, Facing::Right);
    park(&mut world, (220, 425), Facing::Right, true);
    let sprites = sprites_of(&world, gate_of(&world, Facing::Right).id);
    let (leaf, near) = (sprites[0], sprites[1]);
    assert_eq!((leaf.1, near.1), ("gate_leaf_side", "gate_side"));
    assert!(leaf.0 < truck_at(&world) && truck_at(&world) < near.0);
}

#[test]
fn a_save_keeps_a_gate_open_or_shut_and_an_older_one_loads_it_shut() {
    let mut world = field();
    toggle(&mut world, Facing::Down);
    let kept = save::kept(&world);
    let loaded = World::load(3, logger::Tuning::default(), &Save::of(&kept)).expect("the save loads");
    loaded.check_invariants().expect("the loaded fences are sound");
    assert_eq!(loaded.yard.placed, world.yard.placed);
    assert!(gate_of(&loaded, Facing::Down).open && !gate_of(&loaded, Facing::Right).open);
    // One saved before a good could stand open reads shut.
    #[derive(serde::Serialize)]
    struct Before {
        id: u32,
        good: Good,
        cell: Cell,
        under: Vec<decor::Ground>,
        facing: Facing,
    }
    let gate = gate_of(&loaded, Facing::Right).clone();
    let before = Before { id: gate.id, good: gate.good, cell: gate.cell, under: gate.under.clone(), facing: gate.facing };
    let read: Decor = Save::of(&before).read().expect("an older decoration reads");
    assert_eq!(read, gate);
}
