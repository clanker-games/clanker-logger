//! The cow and its sled (D12, D27): bought, it stands in the yard; led, it
//! follows the logger's trail with the sled behind it, colliding with nothing;
//! the sled takes a log too heavy to lift, and the logger walks slower with it;
//! `b` puts the log down and `a` in the drop zone delivers it.

use crate::common;

use common::{A, B, DOWN, LEFT, RIGHT, draw_list, held, index_of, press, walk_feet, walk_to};
use engine::prelude::*;
use logger::cow::{self, COW_SHADOW_TAG, COW_TAG, LEAD_TAG, Point, SLED_LOAD_TAG, SLED_TAG};
use logger::felling::{self, Blocker};
use logger::hud::{hints, line};
use logger::scenarios::{stand_by, tree_to_fell};
use logger::{Cow, Event, Facing, Good, Item, PLAYER_TAG, Piece, Player, Species, Tuning, World, barn, bucking, gate, shop, warehouse};

/// The tuning at `start` with the numbers these tests count in: the cow 16
/// pixels of trail behind the logger and the sled 14 behind the cow, pine at
/// 20 kg a meter, a lift of up to 80 kg after 18 steps, and a stock of 12.
fn tuning(start: &str) -> Tuning {
    let mut tuning = common::priced(start);
    tuning.cow.gap = 16;
    tuning.cow.sled_gap = 14;
    tuning.haul.pine_kg_per_m = 20;
    tuning.haul.limit_kg = 80;
    tuning.haul.lift_steps = 18;
    tuning.player.speed = 60.0;
    tuning.player.loaded_speed = 30.0;
    tuning
}

fn world_at(start: &str) -> World {
    World::new(1, tuning(start))
}

fn bar(world: &World) -> String {
    line(&hints(world))
}

fn the_cow(world: &World) -> &logger::Cow {
    world.cow.as_ref().expect("a cow")
}

fn feet(world: &World) -> Point {
    cow::feet(world)
}

/// `cow_owned`, the logger walked onto the cow's cell and its lead taken.
fn led_in_the_yard() -> World {
    let mut world = world_at("cow_owned");
    let cell = world.map.spawns_of(cow::SPAWN).next().unwrap();
    walk_to(&mut world, cell, &mut |_| {});
    assert_eq!(bar(&world), "Z lead cow");
    assert!(matches!(press(&mut world, A)[..], [Event::LeadTaken { .. }]));
    world
}

#[test]
fn bought_the_cow_waits_at_the_west_roads_end_with_its_sled_behind_it() {
    let mut world = World::new(1, tuning("at_warehouse"));
    assert!(world.cow.is_none());
    world.money = 500;
    assert!(shop::buy(&mut world, Item::Cow, &mut Vec::new()));
    let feet = |world: &World, spawn: &str| {
        let cell = world.map.spawns_of(spawn).next().unwrap_or_else(|| panic!("the map has a {spawn}"));
        let rect = world.map.cell_rect(cell);
        (rect.center().x as i32, rect.bottom() as i32)
    };
    // Bought in town, it waits on the homestead's side of the road (D46).
    let cow = the_cow(&world);
    assert_eq!(cow.at(), feet(&world, logger::town::COW_ROAD));
    assert_eq!(cow.sled(&world.tuning.cow), (cow.at().0 - 14, cow.at().1));
    assert!(!cow.led && cow.load.is_none());
    world.check_invariants().unwrap();
    // The start `cow_owned`, as a load does, stands it in the yard, clear of
    // the drop zone, so the menu still opens there.
    let owned = world_at("cow_owned");
    let yard = the_cow(&owned);
    assert!(shop::owned(&owned, Item::Cow));
    assert_eq!(yard.at(), feet(&owned, cow::SPAWN));
    assert!(!warehouse::drop_zone(&owned.map, owned.warehouse).overlaps(yard.touch()));
}

#[test]
fn a_at_the_cow_takes_its_lead_and_b_lets_go() {
    let mut world = world_at("cow_owned");
    // Away from it, `a` does nothing with it.
    assert_eq!(cow::offer(&world), None);
    assert_eq!(press(&mut world, A), []);
    assert!(!the_cow(&world).led);
    let mut world = led_in_the_yard();
    assert!(the_cow(&world).led);
    assert_eq!(bar(&world), "X let go");
    assert_eq!(*the_cow(&world).trail.last().unwrap(), feet(&world));
    // Let go, it stands where it is and no longer follows.
    held(&mut world, RIGHT, 40);
    let at = the_cow(&world).at();
    assert_eq!(press(&mut world, B), [Event::LeadDropped]);
    held(&mut world, RIGHT, 30);
    let cow = the_cow(&world);
    assert!(!cow.led);
    assert_eq!((cow.at(), cow.rope(), cow.walk), (at, 0, 0));
    // Nothing to do with the cow; on the first day the bar names the map (D52).
    assert_eq!(bar(&world), "Enter map");
}

#[test]
fn led_the_cow_walks_the_loggers_trail_a_gap_behind_and_the_sled_behind_it() {
    let mut world = led_in_the_yard();
    let mut trail = vec![feet(&world)];
    let legs = [(RIGHT, 60), (DOWN, 30), (LEFT, 30), (Input { right: true, up: true, ..Input::NONE }, 20)];
    for (input, steps) in legs {
        for _ in 0..steps {
            held(&mut world, input, 1);
            trail.push(feet(&world));
            assert_ne!(trail[trail.len() - 1], trail[trail.len() - 2], "the yard is open");
            let cow = the_cow(&world);
            let now = trail.len() - 1;
            // Once the lead is out, the cow is where the logger was 16 steps
            // ago, and the sled where they were 14 before that.
            if now >= 16 {
                assert_eq!(cow.at(), trail[now - 16], "step {now}");
                assert!(cow.walk > 0);
            }
            if now >= 40 {
                assert_eq!(cow.sled(&world.tuning.cow), trail[now - 30], "step {now}");
            }
            assert!(!world.map.blocks(cow.sled_rect(&world.tuning.cow)));
        }
    }
    // It faces the way it walks, along x on a diagonal, and stands when the
    // logger does.
    assert_eq!(the_cow(&world).facing, Facing::Right);
    held(&mut world, Input::NONE, 3);
    assert_eq!(the_cow(&world).walk, 0);
    assert_eq!(the_cow(&world).at(), trail[trail.len() - 17]);
}

#[test]
fn the_cow_and_its_sled_never_stop_the_logger() {
    let mut world = led_in_the_yard();
    held(&mut world, RIGHT, 60);
    // Back along the trail, through the cow and over the sled, a pixel a step.
    for step in 0..60 {
        let before = feet(&world);
        held(&mut world, LEFT, 1);
        assert_eq!(feet(&world), (before.0 - 1, before.1), "step {step}");
    }
    // The cow turned round to follow.
    assert_eq!(the_cow(&world).facing, Facing::Left);
}

#[test]
fn an_empty_sled_costs_no_speed_and_a_loaded_one_halves_it() {
    let mut world = led_in_the_yard();
    let from = feet(&world);
    held(&mut world, RIGHT, 60);
    assert_eq!(feet(&world).0 - from.0, 60);
    assert!(!cow::hauling(&world));
    // The same walk with the 11 m trunk on the sled, in summer: winter's
    // snow lets it slide (D96).
    let mut world = world_at("hauling");
    logger::scenarios::in_season(&mut world, logger::seasons::Season::Summer);
    assert!(cow::hauling(&world) && logger::haul::heavy(&world));
    let from = feet(&world);
    held(&mut world, RIGHT, 60);
    assert_eq!(feet(&world).0 - from.0, 30);
    // Its log put down, the logger walks on at full speed.
    assert!(matches!(press(&mut world, B)[..], [Event::PutDown { .. }]));
    let from = feet(&world);
    held(&mut world, RIGHT, 20);
    assert_eq!(feet(&world).0 - from.0, 20);
}

#[test]
fn held_at_a_log_too_heavy_to_lift_a_puts_it_on_the_sled() {
    let mut world = world_at("leading");
    let trunk = world.trunks[0].clone();
    assert_eq!(bar(&world), "Z cut  hold Z load sled 11 m  X let go");
    let events = held(&mut world, A, 18);
    assert_eq!(events, [Event::Loaded { trunk: trunk.id, kg: 220 }]);
    assert!(world.trunks.is_empty() && world.carry.is_none());
    let load = the_cow(&world).load.clone().expect("the sled is loaded");
    assert_eq!((load.id, load.half_meters, load.crown), (trunk.id, 22, true));
    held(&mut world, Input::NONE, 1);
    assert!(world.cut.is_none(), "letting go of `a` then opens nothing");
    // The start `hauling` is that.
    assert_eq!(world_at("hauling").cow.unwrap().load, Some(load));
}

#[test]
fn a_full_sled_and_a_cow_not_led_take_nothing() {
    // Two pieces over the limit, 5 m and 6 m: the first goes on the sled. In
    // summer, at the loaded pace (D96).
    let mut world = world_at("leading");
    logger::scenarios::in_season(&mut world, logger::seasons::Season::Summer);
    bucking::buck(&mut world, 0, 10);
    let (butt, tip) = (world.trunks[0].id, world.trunks[1].id);
    assert_eq!(held(&mut world, A, 18), [Event::Loaded { trunk: butt, kg: 100 }]);
    held(&mut world, Input::NONE, 1);
    // Along to the second, at the loaded pace: it is at hand, and the sled is
    // full.
    held(&mut world, RIGHT, 50);
    held(&mut world, common::UP, 1);
    // Facing it, the sled's log has no room to be put down either.
    assert_eq!(bar(&world), "Z cut  6 m too heavy to lift");
    assert_eq!(held(&mut world, A, 18), [Event::LiftRefused { trunk: tip, kg: 120 }]);
    assert_eq!(world.trunks.len(), 1);
    // The lead let go, nothing is loaded.
    let mut world = world_at("leading");
    let trunk = world.trunks[0].id;
    assert_eq!(press(&mut world, B), [Event::LeadDropped]);
    assert_eq!(bar(&world), "Z cut  11 m too heavy to lift");
    assert_eq!(held(&mut world, A, 18), [Event::LiftRefused { trunk, kg: 220 }]);
    assert!(the_cow(&world).load.is_none());
}

#[test]
fn a_piece_the_logger_can_lift_goes_in_their_arms_not_on_the_sled() {
    let mut world = world_at("leading");
    bucking::buck(&mut world, 0, 6);
    let butt = world.trunks[0].id;
    assert_eq!(bar(&world), "Z cut  hold Z lift 3 m  X let go");
    assert_eq!(held(&mut world, A, 18), [Event::Lifted { trunk: butt, kg: 60 }]);
    assert!(world.carry.is_some() && the_cow(&world).load.is_none());
    // Their hands full, `b` puts the piece down and keeps the lead.
    held(&mut world, Input::NONE, 1);
    held(&mut world, RIGHT, 2);
    assert_eq!(press(&mut world, B), [Event::PutDown { trunk: butt }]);
    assert!(the_cow(&world).led);
}

#[test]
fn b_puts_the_sleds_log_down_in_front_of_the_logger_and_then_lets_go() {
    let mut world = world_at("hauling");
    let log = the_cow(&world).load.clone().unwrap();
    held(&mut world, RIGHT, 2);
    let spot = logger::haul::put_spot(&world).expect("a spot for the sled's log");
    assert_eq!(logger::haul::put_blocker(&world, &spot), None);
    assert_eq!(bar(&world), "X put down");
    assert_eq!(press(&mut world, B), [Event::PutDown { trunk: log.id }]);
    // It lies from the logger's cell the way they face, the whole of it.
    let lying = world.trunks.last().unwrap();
    assert_eq!((lying.id, lying.half_meters, lying.crown, lying.toward), (log.id, 22, true, Facing::Right));
    assert_eq!(*lying, spot);
    assert!(the_cow(&world).load.is_none() && the_cow(&world).led);
    // The next `b` lets go of the lead.
    assert_eq!(press(&mut world, B), [Event::LeadDropped]);
    // Where it would be blocked it is refused, and stays on the sled.
    let mut world = world_at("hauling");
    let spot = logger::haul::put_spot(&world).unwrap();
    if logger::haul::put_blocker(&world, &spot).is_some() {
        assert_eq!(bar(&world), "hauling 11 m");
        assert_eq!(press(&mut world, B), [Event::PutDownRefused { trunk: log.id }]);
        assert!(cow::hauling(&world));
    }
}

/// `hauling`, the logger stood in the drop zone and the cow with them.
fn hauling_in_the_zone() -> World {
    let mut world = world_at("hauling");
    let zone = warehouse::drop_zone(&world.map, world.warehouse);
    let at = zone.center() + vec2(0.0, 2.0);
    world.player = Player::standing_at((at.x as i32, at.y as i32));
    held(&mut world, Input::NONE, 1);
    world
}

#[test]
fn a_in_the_drop_zone_puts_the_sleds_log_into_stock_whole() {
    let mut world = hauling_in_the_zone();
    let log = the_cow(&world).load.clone().unwrap();
    assert!(bar(&world).starts_with("Z deliver 0/12"), "{}", bar(&world));
    assert_eq!(press(&mut world, A), [Event::Delivered { piece: log.id, stock: 1 }]);
    assert_eq!(world.stock, [log]);
    assert!(the_cow(&world).load.is_none() && world.menu.is_none());
    // The sled empty, `a` opens the menu, the lead still in hand.
    assert_eq!(bar(&world), "Z warehouse  X let go");
    press(&mut world, A);
    assert!(world.menu.is_some() && the_cow(&world).led);
}

#[test]
fn a_full_stock_refuses_the_sleds_log() {
    let mut world = hauling_in_the_zone();
    let log = the_cow(&world).load.clone().unwrap();
    for n in 0..12 {
        world.stock.push(logger::Piece { id: 9000 + n, half_meters: 4, crown: false, ..log.clone() });
    }
    assert!(bar(&world).starts_with("stock full 12/12"), "{}", bar(&world));
    assert_eq!(press(&mut world, A), [Event::StockFull { piece: log.id }]);
    assert_eq!(the_cow(&world).load, Some(log));
    assert_eq!(world.stock.len(), 12);
}

#[test]
fn a_logger_who_is_suddenly_elsewhere_has_the_cow_at_their_feet() {
    let world = hauling_in_the_zone();
    let cow = the_cow(&world);
    assert_eq!((cow.at(), cow.trail.len(), cow.led), (feet(&world), 1, true));
    world.check_invariants().unwrap();
}

#[test]
fn no_tree_falls_on_the_cow_or_its_sled() {
    let mut world = world_at("ready_to_fell");
    let ghost = felling::ghost(&world).expect("a tree in reach");
    assert_eq!(ghost.blocked, None);
    // The cow stood in the fall's second cell.
    world.bought.push(Item::Cow);
    let rect = world.map.cell_rect(ghost.cells[1]);
    let at = (rect.center().x as i32, rect.bottom() as i32);
    world.cow = Some(logger::Cow::standing_at(at, &world.tuning.cow));
    let blocked = felling::ghost(&world).unwrap().blocked;
    assert!(matches!(blocked, Some(Blocker::Cow { .. })), "{blocked:?}");
    // The last chop is refused, as for any blocked fall.
    let index = felling::target(&world.player, &world.map, &world.trees).unwrap();
    world.trees[index].chops = world.tuning.felling.chops - 1;
    assert_eq!(bar(&world), "blocked: fell another way");
    let events = held(&mut world, A, 30);
    assert!(matches!(events[..], [Event::FellRefused { .. }]), "{events:?}");
    assert_eq!(world.trunks.len(), 0);
}

#[test]
fn the_cow_the_sled_its_log_and_the_lead_are_drawn() {
    let world = world_at("hauling");
    let log = the_cow(&world).load.clone().unwrap();
    let list = draw_list(&world);
    for tag in [COW_TAG, COW_SHADOW_TAG, SLED_TAG, LEAD_TAG] {
        assert!(list.tagged(tag).count() > 0, "nothing tagged {tag}");
    }
    assert!(list.tagged(SLED_LOAD_TAG).all(|c| c.tag.unwrap().id == log.id));
    assert!(list.tagged(SLED_LOAD_TAG).count() >= 6);
    // The sled and its log lie on the ground, under the cow and the logger, and
    // the shadow under them.
    let (shadow, sled, load) =
        (index_of(&list, COW_SHADOW_TAG, 0), index_of(&list, SLED_TAG, 0), index_of(&list, SLED_LOAD_TAG, log.id));
    let (cow, player) = (index_of(&list, COW_TAG, 0), index_of(&list, PLAYER_TAG, 0));
    assert!(shadow < sled && sled < load && load < cow.min(player));
    // A cow not led has no lead drawn, and an empty sled no log.
    let list = draw_list(&world_at("cow_owned"));
    assert_eq!(list.tagged(LEAD_TAG).count() + list.tagged(SLED_LOAD_TAG).count(), 0);
    assert!(list.tagged(COW_TAG).count() == 1);
}

#[test]
fn the_cow_is_drawn_by_the_y_of_its_feet_among_the_figures() {
    let mut world = led_in_the_yard();
    // Walking down, the cow is above the logger, behind them.
    held(&mut world, DOWN, 40);
    assert!(the_cow(&world).at().1 < feet(&world).1);
    let list = draw_list(&world);
    assert!(index_of(&list, COW_TAG, 0) < index_of(&list, PLAYER_TAG, 0));
    // Walking up, it is below them, in front.
    held(&mut world, common::UP, 50);
    assert!(the_cow(&world).at().1 > feet(&world).1);
    let list = draw_list(&world);
    assert!(index_of(&list, COW_TAG, 0) > index_of(&list, PLAYER_TAG, 0));
}

#[test]
fn a_log_on_the_sled_trails_toward_where_the_sled_was() {
    let mut world = world_at("hauling");
    let log = the_cow(&world).load.clone().unwrap();
    // A long walk right: the log lies straight back, to the left.
    held(&mut world, RIGHT, 200);
    let way = cow::load_way(the_cow(&world), &log, &world.tuning.cow);
    assert_eq!(way, vec2(-1.0, 0.0));
    // Turned down, it swings round behind the sled as the sled goes.
    held(&mut world, DOWN, 80);
    let way = cow::load_way(the_cow(&world), &log, &world.tuning.cow);
    assert!(way.x < 0.0 && way.y < 0.0, "{way:?}");
    assert!((way.length() - 1.0).abs() < 0.001);
}

/// Something solid come to stand on the way a loaded sled has come, a building
/// or a gate shut, leaves the log lying as it lay: it swings only as the sled
/// goes.
#[test]
fn a_log_on_the_sled_does_not_swing_as_a_barn_or_a_gate_stands_behind_it() {
    let lies = |world: &World| {
        let cow = the_cow(world);
        cow::load_way(cow, cow.load.as_ref().expect("the log"), &world.tuning.cow)
    };
    let turn = |a: Vec2, b: Vec2| (a.x * b.x + a.y * b.y).clamp(-1.0, 1.0).acos().to_degrees();
    // Up the middle of the barn's lot, roped off, and off it to the west.
    let mut world = world_at("hauling");
    world.wildlife.animals.clear();
    let lot = barn::lot(&world);
    let (x, y) = (lot.center().x as i32, lot.center().y as i32);
    let trail: Vec<(i32, i32)> = (0..60).map(|k| (x, y - 2 + 60 - k)).chain((0..=30).map(|k| (x - k, y - 2))).collect();
    let (gap, feet) = (world.tuning.cow.gap as usize, *trail.last().unwrap());
    world.player = Player::standing_at(feet);
    world.player.facing = Facing::Left;
    let place = trail.len() - 1 - gap;
    let cow = world.cow.as_mut().unwrap();
    (cow.trail, cow.place, cow.facing, cow.led) = (trail, place, Facing::Left, true);
    world.roped.push(Item::Barn);
    world.check_invariants().expect("the cow led over the lot");
    let (mut before, mut raised) = (lies(&world), false);
    for step in 0..60 {
        let events = held(&mut world, LEFT, 1);
        raised |= events.iter().any(|event| matches!(event, Event::LotCleared { .. }));
        let now = lies(&world);
        assert!(turn(before, now) < 12.0, "step {step}, raised {raised}: {before:?} to {now:?}");
        before = now;
    }
    assert!(raised, "the barn never began");
    // A gate shut across the way it came through.
    let mut world = world_at("gated");
    world.rail.until = 1_000_000;
    world.wildlife.animals.clear();
    let index = world.yard.placed.iter().position(|decor| decor.good == Good::Gate && decor.facing == Facing::Down).unwrap();
    gate::toggle(&mut world, index, &mut Vec::new());
    let trail: Vec<(i32, i32)> = (0..50).map(|k| (176, 460 - k)).chain((0..=20).map(|k| (176 + k, 410))).collect();
    let feet = *trail.last().unwrap();
    world.bought.push(Item::Cow);
    world.player = Player::standing_at(feet);
    let mut cow = Cow::standing_at(feet, &world.tuning.cow);
    let log = Piece { id: 9000, species: Species::Pine, tree: 0, half_meters: 22, crown: false };
    (cow.place, cow.trail, cow.led, cow.load) = (trail.len() - 1 - gap, trail, true, Some(log));
    world.cow = Some(cow);
    world.check_invariants().expect("the cow led through the gate");
    let before = lies(&world);
    gate::toggle(&mut world, index, &mut Vec::new());
    assert!(!world.yard.placed[index].open, "{:?}", gate::refusal(&world, index));
    world.check_invariants().expect("the gate shut behind it");
    assert_eq!(lies(&world), before);
    held(&mut world, RIGHT, 40);
}

/// The check that ends M6 (plan.md): from `cow_owned`, a tree is felled, the
/// cow led to it, the whole trunk loaded and brought home through the woods
/// and delivered, and at no step is the sled or the cow on a standing tree or
/// any solid cell.
#[test]
fn a_full_log_is_delivered_with_the_cow_from_cow_owned() {
    let mut world = world_at("cow_owned");
    let clear = &mut |world: &World| {
        let cow = world.cow.as_ref().unwrap();
        let tuning = &world.tuning.cow;
        assert!(!world.map.blocks(cow.sled_rect(tuning)), "the sled is on a solid cell");
        assert!(!world.map.blocks(cow::body_at(cow.at())), "the cow is on a solid cell");
    };
    // Fell the nearest tree that falls east.
    let index = tree_to_fell(&world, Facing::Right, true).expect("a tree to fell east");
    let tree = world.trees[index].clone();
    let spot = stand_by(&world, index, Facing::Right);
    let cell = world.map.cell_at(spot.body.rect().center()).unwrap();
    walk_to(&mut world, cell, clear);
    let to = spot.feet();
    common::walk_feet(&mut world, (to.x as i32, to.y as i32), clear);
    held(&mut world, RIGHT, 1);
    let mut events = Vec::new();
    for _ in 0..400 {
        events.extend(held(&mut world, A, 1));
        if world.trunks.len() == 1 {
            break;
        }
    }
    let trunk = world.trunks.first().expect("the tree fell").clone();
    assert_eq!(trunk.half_meters, tree.length());
    held(&mut world, Input::NONE, 30);
    // Fetch the cow.
    let yard = world.map.spawns_of(cow::SPAWN).next().unwrap();
    walk_to(&mut world, yard, clear);
    assert!(matches!(press(&mut world, A)[..], [Event::LeadTaken { .. }]));
    // Lead it onto the trunk's first cell and load the whole trunk.
    let first = trunk.cells(&world.map)[0];
    walk_to(&mut world, first, clear);
    assert_eq!(logger::haul::piece_at_hand(&world), Some(0));
    let kg = world.tuning.haul.kg(trunk.species, trunk.half_meters);
    let events = common::no_calls(held(&mut world, A, 18));
    assert_eq!(events, [Event::Loaded { trunk: trunk.id, kg }], "{}", bar(&world));
    held(&mut world, Input::NONE, 1);
    // Home, at the loaded pace, the sled on the trail the whole way.
    let zone = Cell::new(world.warehouse.col + 2, world.warehouse.row + 1);
    let mut steps = 0;
    walk_to(&mut world, zone, &mut |world: &World| {
        steps += 1;
        clear(world);
    });
    assert!(warehouse::in_zone(&world));
    let cells = common::path(&world_at("cow_owned"), zone).len();
    assert!(steps > 100, "{steps} steps for a walk home past {cells} cells");
    let delivered = press(&mut world, A);
    assert_eq!(delivered, [Event::Delivered { piece: trunk.id, stock: 1 }]);
    assert_eq!((world.stock[0].id, world.stock[0].half_meters, world.stock[0].crown), (trunk.id, tree.length(), true));
    assert!(the_cow(&world).load.is_none());
}

#[test]
fn a_haul_with_the_cow_is_the_same_every_time_and_restores_halfway() {
    let script = "a:20 wait right:40 down:30 b wait left:20 b wait:3 right:30 a:20 wait up:20 a wait left:30";
    let script = Script::parse_inline(script).unwrap();
    let run = Run::<World>::new(5, tuning("leading"), script);
    if let Err(divergence) = check_determinism(&run) {
        panic!("{divergence:?}");
    }
    if let Err(failure) = check_restore(&run) {
        panic!("{failure:?}");
    }
}

#[test]
fn a_cow_let_go_on_the_pieces_is_led_again_facing_it() {
    // Led along the trunk and let go on it, the cow stands on a piece.
    let mut world = world_at("leading");
    let rect = world.trunks[0].rect(&world.map);
    let y = rect.bottom() as i32 - 1;
    walk_feet(&mut world, (rect.x as i32 + 4, y), &mut |_| {});
    walk_feet(&mut world, (rect.right() as i32 - 4, y), &mut |_| {});
    assert_eq!(press(&mut world, B), [Event::LeadDropped]);
    let on = the_cow(&world).touch();
    assert!(on.overlaps(rect), "the cow stands on the trunk");
    // Walked back to face it, `a` is the cow's, though the trunk is at hand.
    for _ in 0..60 {
        if cow::faced(&world) {
            break;
        }
        held(&mut world, LEFT, 1);
    }
    assert_eq!(world.player.facing, Facing::Left);
    assert!(rect.overlaps(world.player.body.rect()) && cow::faced(&world));
    assert_eq!(bar(&world), "Z lead cow");
    assert!(matches!(press(&mut world, A)[..], [Event::LeadTaken { .. }]));
    assert!(the_cow(&world).led && world.press.is_none() && world.cut.is_none());
    // Let go again and turned away from it, `a` is the trunk's again.
    assert_eq!(press(&mut world, B), [Event::LeadDropped]);
    held(&mut world, RIGHT, 1);
    assert!(!cow::faced(&world));
    assert_eq!(bar(&world), "Z cut  11 m too heavy to lift");
}
