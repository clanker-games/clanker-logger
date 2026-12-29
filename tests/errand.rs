//! The truck to town and what is carried (D59): the warehouse's stock taken
//! out a piece or an armful at a time, onto the truck at the door; an armful
//! never set down; the truck driven to town, and there along the street by
//! the arrows (D104), turning round the other way, parked beside a stop with
//! `b` and got into again at its cab; its Bed tab, opened at its bed,
//! handing an ask's goods over at the asker's home, the general store buying
//! off its bed, and the street's east end taking it back; walking home without it refused, the
//! tractor kept at home, the parked truck in the way of the logger and the
//! townsfolk, the truck waiting for them, its bed kept in a save, and the map
//! marking it in town.

use crate::common;

use common::{A, B, DOWN, LEFT, RIGHT, draw_list, drive_in_town, held, no_calls, press, priced, world_at};
use engine::prelude::*;
use logger::errand::{self, Part, Stop};
use logger::hud::{hints, line};
use logger::menu::{Offer, Tab};
use logger::quests::{self, Quest};
use logger::town::{self, Burden, Place};
use logger::warehouse::TakeRefusal;
use logger::{Armful, Event, Facing, Good, Item, Piece, Species, Store, World, overview};

fn bar(world: &World) -> String {
    line(&hints(world))
}

fn offer(world: &World) -> Offer {
    logger::menu::offer(world)
}

fn tab(world: &World) -> Option<(Store, Tab)> {
    world.menu.map(|menu| (menu.store, menu.tab))
}

/// Steps with nothing held until `done`, or panics after `limit`.
fn until(world: &mut World, limit: u32, done: impl Fn(&World, &[Event]) -> bool) -> Vec<Event> {
    let mut all = Vec::new();
    for _ in 0..limit {
        let events = held(world, Input::NONE, 1);
        let stop = done(world, &events);
        all.extend(events);
        if stop {
            return all;
        }
    }
    panic!("not done in {limit} steps: {all:?}");
}

/// The truck driven from `start` in town to `stop`, parked with the logger out.
fn parked_at(start: &str, stop: Stop) -> World {
    let mut world = World::new(1, priced(start));
    drive_in_town(&mut world, stop);
    let events = no_calls(press(&mut world, B));
    assert_eq!(events, [Event::Parked { stop }, Event::GotOut]);
    world
}

fn piece(world: &mut World, species: Species, half_meters: u32) -> Piece {
    Piece { id: world.ids.next_id(), tree: 0, species, half_meters, crown: false }
}

#[test]
fn the_stock_is_taken_out_a_piece_or_an_armful_at_a_time() {
    let mut world = World::new(1, priced("truck_door"));
    world.truck = None;
    world.bought.retain(|item| *item != Item::Truck);
    press(&mut world, A);
    press(&mut world, RIGHT);
    assert_eq!(tab(&world), Some((Store::Warehouse, Tab::Stock)));
    // Wood first, then the shelf's goods, each said how many at a time.
    let rows: Vec<String> = logger::menu::lines(&world)[2..6].to_vec();
    assert_eq!(rows[0], format!("{:<2}{:<14}{:<10}{}", ">", "1 pine 2 m", "40 kg", "wanted"));
    assert!(rows[2].contains("3 Birdhouse") && rows[2].contains("3 at a time"), "{rows:?}");
    assert!(rows[3].contains("2 Stool") && rows[3].contains("2 at a time"), "{rows:?}");
    // A piece of wood is lifted, and the menu shuts.
    assert_eq!(offer(&world), Offer::TakeOut);
    let id = world.stock[0].id;
    let events = no_calls(press(&mut world, A));
    assert_eq!(events, [Event::TookOut { piece: Some(id), good: None, count: 1 }]);
    assert_eq!(World::sound(&events[0]), Some("lift"));
    assert_eq!(world.carry.as_ref().map(|piece| piece.id), Some(id));
    assert_eq!((world.menu, world.stock.len()), (None, 3));
    // Delivered again, then the birdhouses taken out three at once.
    let events = no_calls(press(&mut world, A));
    assert!(matches!(events[..], [Event::Delivered { .. }]), "{events:?}");
    press(&mut world, A);
    press(&mut world, RIGHT);
    for _ in 0..2 {
        press(&mut world, DOWN);
    }
    let events = no_calls(press(&mut world, A));
    assert_eq!(events, [Event::TookOut { piece: None, good: Some(Good::Birdhouse), count: 3 }]);
    assert_eq!(world.arms, Some(Armful { good: Good::Birdhouse, count: 3 }));
    assert_eq!(world.goods, [Good::Stool, Good::Stool]);
    assert_eq!(world.menu, None);
    // Drawn in the arms, one over another.
    assert_eq!(draw_list(&world).commands().iter().filter(|command| is_ware(command)).count(), 3);
    // Not set down in the drop zone, which stays clear: `b` is refused (D70).
    assert_eq!(bar(&world), "Z put back 2/12");
    let events = no_calls(press(&mut world, B));
    assert_eq!(events, [Event::PlaceRefused { good: Good::Birdhouse, why: logger::decor::Refusal::KeepClear }]);
    assert_eq!(World::sound(&events[0]), Some("refused"));
    assert!(world.arms.is_some());
    // Put back on the shelf with `a` in the zone.
    let events = no_calls(press(&mut world, A));
    assert_eq!(events, [Event::Shelved { good: Good::Birdhouse, count: 3, shelf: 5 }]);
    assert_eq!((world.arms, world.goods.len()), (None, 5));
}

fn is_ware(command: &Command) -> bool {
    matches!(&command.op, Op::Sprite { name, .. } if *name == "ware")
}

#[test]
fn with_the_truck_at_the_door_the_stock_goes_onto_its_bed() {
    let mut world = World::new(1, priced("truck_door"));
    assert!(logger::warehouse::truck_at_door(&world));
    let post = piece(&mut world, Species::Pine, 10);
    world.stock.push(post);
    press(&mut world, A);
    press(&mut world, RIGHT);
    assert_eq!(logger::menu::about(&world), ["Wood 5/12, goods 5/12.", "Onto the truck at the door."]);
    assert_eq!(offer(&world), Offer::LoadBed);
    assert_eq!(bar(&world), "Z load truck  ^v pick  <> tab  X close");
    // A piece too heavy to lift goes on the bed all the same, the menu open.
    press(&mut world, DOWN);
    press(&mut world, DOWN);
    let events = no_calls(press(&mut world, A));
    assert!(matches!(events[..], [Event::TookOut { .. }, Event::TruckLoaded { .. }]), "{events:?}");
    assert!(world.menu.is_some());
    // And goods, an armful a load.
    while world.menu.unwrap().row < 3 {
        press(&mut world, DOWN);
    }
    let events = no_calls(press(&mut world, A));
    assert!(matches!(events[..], [Event::TookOut { .. }, Event::GoodsLoaded { .. }]), "{events:?}");
    let truck = world.truck.as_ref().unwrap();
    assert_eq!(truck.load.len(), 1);
    assert_eq!(truck.goods.len(), 1);
    assert_eq!(logger::truck::loads(truck), 2);
    assert!(world.carry.is_none() && world.arms.is_none());
}

#[test]
fn the_truck_drives_to_town_at_the_wheel() {
    let mut world = World::new(1, priced("truck_west"));
    assert_eq!(town::burden(&world), None);
    let mut steps = 0;
    while !town::here(&world) || town::traveling(&world) {
        held(&mut world, LEFT, 1);
        steps += 1;
        assert!(steps < 400, "no trip to town");
    }
    assert!(errand::in_town(&world));
    // No menu: the logger drives it (D104).
    assert_eq!(world.menu, None);
    assert!(world.truck.as_ref().unwrap().driven);
    assert_eq!(bar(&world), "<> drive  X get out  > home");
    // `b` gets out where it stands, the truck left at the street's end, at
    // no stop.
    let events = no_calls(press(&mut world, B));
    assert_eq!(events, [Event::GotOut]);
    assert!(errand::parked(&world) && world.menu.is_none());
    assert_eq!(errand::parked_at(&world), None);
    assert_eq!(town::burden(&world), Some(Burden::Truck));
}

#[test]
fn the_arrows_drive_the_truck_along_the_street_and_park_it_at_a_stop() {
    let mut world = World::new(1, priced("town_truck"));
    let start = errand::errand(&world).unwrap().at;
    // Nothing held, it stands.
    held(&mut world, Input::NONE, 30);
    assert_eq!(errand::errand(&world).unwrap().at, start);
    // Left drives it west along the street, the way it faces, 2 px a step.
    held(&mut world, LEFT, 30);
    let at = errand::errand(&world).unwrap().at;
    assert_eq!(at, (start.0 - 60, start.1));
    // Up and down on the street, far from the lane, do nothing.
    held(&mut world, DOWN, 10);
    held(&mut world, logger_up(), 10);
    assert_eq!(errand::errand(&world).unwrap().at, at);
    // Beside a stop, the hint bar names it, by who lives there.
    drive_in_town(&mut world, Stop::Home1);
    assert_eq!(bar(&world), "Mabel & Otto's  <> drive  X get out");
    let events = no_calls(press(&mut world, B));
    assert_eq!(events, [Event::Parked { stop: Stop::Home1 }, Event::GotOut]);
    assert_eq!(World::sound(&events[0]), None);
    assert_eq!(errand::parked_at(&world), Some(Stop::Home1));
    assert!(!world.truck.as_ref().unwrap().driven);
    // Out beside the cab on the side of the house, north, facing it.
    let truck = errand::rect(&world).unwrap();
    assert_eq!(world.player.facing, Facing::Up);
    assert!(world.player.body.rect().bottom() <= truck.y);
    let it = errand::errand(&world).unwrap();
    assert!(errand::cab(it.at, it.facing).contains(vec2(world.player.body.rect().center().x, truck.center().y)));
    world.check_invariants().unwrap();
    // Turned round, the cab is at hand, and `a` gets back in.
    world.player.facing = Facing::Down;
    assert_eq!(errand::part_at_hand(&world), Some(Part::Cab));
    assert!(bar(&world).ends_with("Z drive"), "{}", bar(&world));
    let events = no_calls(press(&mut world, A));
    assert_eq!(events, [Event::Boarded]);
    assert!(logger::truck::driving(&world) && world.menu.is_none());
}

fn logger_up() -> Input {
    Input { up: true, ..Input::NONE }
}

#[test]
fn pressed_the_other_way_the_truck_turns_round_where_it_stands() {
    let mut world = World::new(1, priced("town_truck"));
    held(&mut world, LEFT, 30);
    let at = errand::errand(&world).unwrap().at;
    let steps = world.tuning.truck.town_turn_steps;
    // Right, the way it faces away from: it turns round on the spot.
    held(&mut world, RIGHT, 1);
    assert!(errand::turning(&world));
    assert_eq!(bar(&world), "turning round");
    let mut shown = Vec::new();
    for _ in 0..steps {
        shown.push(errand::shown(&world).unwrap());
        held(&mut world, Input::NONE, 1);
    }
    // The side it faced, then the front, then the other side.
    shown.dedup();
    assert_eq!(shown, [Facing::Left, Facing::Down, Facing::Right]);
    let it = *errand::errand(&world).unwrap();
    assert_eq!((it.at, it.facing, it.turn), (at, Facing::Right, None));
    // `b` waits for the turn, then right drives east.
    held(&mut world, RIGHT, 10);
    assert_eq!(errand::errand(&world).unwrap().at, (at.0 + 20, at.1));
}

#[test]
fn at_the_street_s_west_end_the_truck_turns_round_with_its_trailer_and_without() {
    for trailer in [false, true] {
        let mut world = World::new(1, priced("town_truck"));
        if trailer {
            world.bought.push(Item::TruckTrailer);
        }
        // As far west as the street goes.
        held(&mut world, LEFT, 2000);
        let end = *errand::errand(&world).unwrap();
        assert_eq!(end.facing, Facing::Left);
        held(&mut world, LEFT, 10);
        assert_eq!(errand::errand(&world).unwrap().at, end.at, "no further west");
        // Right turns it round: with the trailer, which has no room straight
        // behind it there, it pulls forward east as it turns.
        held(&mut world, RIGHT, 1);
        assert!(errand::turning(&world), "trailer {trailer}: turning");
        let steps = world.tuning.truck.town_turn_steps;
        held(&mut world, Input::NONE, steps);
        let it = *errand::errand(&world).unwrap();
        assert_eq!((it.facing, it.turn, it.at.1), (Facing::Right, None, end.at.1), "trailer {trailer}");
        if trailer {
            let behind = logger::truck_trailer::town_rect(&world).expect("the trailer behind");
            assert!(logger::truck::fits(&world.town.map, behind), "the trailer on the street");
            assert!(it.at.0 > end.at.0, "pulled forward");
        } else {
            assert_eq!(it.at, end.at, "on the spot");
        }
        // And it drives east.
        held(&mut world, RIGHT, 10);
        assert!(errand::errand(&world).unwrap().at.0 > it.at.0 + 10);
    }
}

#[test]
fn down_at_the_lane_s_head_the_truck_turns_down_it_and_up_again() {
    let mut world = World::new(1, priced("town_truck"));
    let turn = errand::lane_turn(&world.town.map);
    // West along the street until the lane is near.
    while (errand::errand(&world).unwrap().at.0 - turn.0).abs() > errand::LANE_REACH {
        held(&mut world, LEFT, 1);
    }
    assert!(bar(&world).contains("v lane"), "{}", bar(&world));
    // Down rolls it to the lane's line, then down it.
    held(&mut world, DOWN, 60);
    let it = *errand::errand(&world).unwrap();
    assert_eq!((it.at.0, it.facing), (turn.0, Facing::Down));
    assert!(it.at.1 > turn.1);
    assert!(bar(&world).ends_with("^v drive  X get out"), "{}", bar(&world));
    // Left heads back up: a U-turn, then up the lane to the street, and
    // left along it.
    held(&mut world, LEFT, 200);
    let it = *errand::errand(&world).unwrap();
    assert_eq!((it.at.1, it.facing), (turn.1, Facing::Left));
    assert!(it.at.0 < turn.0);
}

#[test]
fn at_a_house_on_the_south_side_the_logger_gets_out_south() {
    let world = parked_at("town_truck", Stop::Home3);
    let truck = errand::rect(&world).unwrap();
    assert_eq!(world.player.facing, Facing::Down);
    assert!(world.player.body.rect().y >= truck.bottom());
}

/// Otto's oak is asked for by a least length (D87), and is too heavy to carry:
/// the truck's bed is its one way to him.
#[test]
fn the_bed_hands_otto_his_oak_of_three_meters_or_longer_as_the_menu_is_played() {
    let mut world = World::new(1, priced("truck_parked"));
    world.known.push(Species::Oak);
    world.quests.taken = vec![Quest::Oaks];
    let it = *errand::errand(&world).unwrap();
    let bed = errand::bed(it.at, it.facing);
    let feet = world.player.feet();
    // Six with a 4 m quarter among them, five and one too short, and the last.
    for (load, given) in [(vec![6, 6, 8, 6, 6, 6], 6), (vec![6, 6, 6, 6, 6, 5], 11), (vec![6], 12)] {
        let short = load.contains(&5);
        let pieces = load.into_iter().map(|half| piece(&mut world, Species::Oak, half)).collect();
        let truck = world.truck.as_mut().unwrap();
        truck.goods.clear();
        truck.load = pieces;
        world.town.talk = None;
        world.player = logger::Player::standing_at((bed.center().x as i32, feet.y as i32));
        world.player.facing = Facing::Down;
        press(&mut world, A);
        assert_eq!(tab(&world), Some((Store::Truck, Tab::Bed)));
        assert!(logger::menu::lines(&world)[2].contains("for Otto"), "{:?}", logger::menu::lines(&world));
        assert_eq!(offer(&world), Offer::Deliver);
        let events = no_calls(press(&mut world, A));
        match given {
            12 => assert!(matches!(events[..], [Event::QuestDone { quest: Quest::Oaks, .. }]), "{events:?}"),
            _ => assert!(matches!(events[..], [Event::Given { quest: Quest::Oaks, given: so_far, .. }] if so_far == given), "{events:?}"),
        }
        let left: Vec<u32> = world.truck.as_ref().unwrap().load.iter().map(|piece| piece.half_meters).collect();
        assert_eq!(left, if short { vec![5] } else { vec![] }, "only the short one is not his");
    }
    assert!(quests::done(&world, Quest::Oaks));
}

#[test]
fn the_bed_hands_an_ask_s_goods_to_the_one_who_asked_at_their_home() {
    let mut world = World::new(1, priced("truck_parked"));
    assert_eq!(errand::parked_at(&world), Some(Stop::Home1));
    // `a` at the truck's bed opens its Bed tab.
    let it = *errand::errand(&world).unwrap();
    let bed = errand::bed(it.at, it.facing);
    let feet = world.player.feet();
    world.player = logger::Player::standing_at((bed.center().x as i32, feet.y as i32));
    world.player.facing = Facing::Down;
    assert_eq!(errand::part_at_hand(&world), Some(Part::Bed));
    assert!(bar(&world).ends_with("Z bed"), "{}", bar(&world));
    press(&mut world, A);
    assert_eq!(tab(&world), Some((Store::Truck, Tab::Bed)));
    let rows = logger::menu::lines(&world);
    assert!(rows[2].contains("3 Fence posts") && rows[2].contains("for Mabel"), "{rows:?}");
    assert!(rows[3].contains("Bench") && !rows[3].contains("for"), "{rows:?}");
    assert_eq!(offer(&world), Offer::Deliver);
    let money = world.money;
    let events = no_calls(press(&mut world, A));
    let pay = Quest::Fence.pay();
    assert_eq!(events, [Event::QuestDone { quest: Quest::Fence, pay, money: money + pay }]);
    assert_eq!(world.menu, None);
    assert_eq!(world.town.talk.map(|talk| talk.say), Some(logger::folk::Say::Thanks(Quest::Fence)));
    assert_eq!(world.truck.as_ref().unwrap().goods, [Armful { good: Good::Bench, count: 1 }]);
    // The bench is not hers: it is taken into the arms.
    press(&mut world, A);
    press(&mut world, A);
    assert_eq!(offer(&world), Offer::TakeOut);
    let events = no_calls(press(&mut world, A));
    assert_eq!(events, [Event::TookOut { piece: None, good: Some(Good::Bench), count: 1 }]);
    assert_eq!(world.arms, Some(Armful { good: Good::Bench, count: 1 }));
    assert!(world.truck.as_ref().unwrap().empty());
    // And loaded again with `a` at the truck.
    let events = no_calls(press(&mut world, A));
    assert!(matches!(events[..], [Event::GoodsLoaded { .. }]), "{events:?}");
    assert_eq!(world.arms, None);
}

#[test]
fn the_general_store_buys_off_the_bed_of_the_truck_parked_at_it() {
    let mut world = parked_at("town_truck", Stop::Goods);
    let zone = town::door_zone(&world.town.map, Store::Goods);
    let cell = world.town.map.cell_at(zone.center()).unwrap();
    world.player = logger::Player::on_cell(&world.town.map, cell);
    world.player.facing = Facing::Up;
    world.check_invariants().unwrap();
    press(&mut world, A);
    assert_eq!(tab(&world), Some((Store::Goods, Tab::Sell)));
    let rows = logger::menu::lines(&world);
    assert!(rows[2].contains("3 Fence posts"), "{rows:?}");
    assert!(rows[3].contains("1 Bench"), "{rows:?}");
    press(&mut world, DOWN);
    let events = no_calls(press(&mut world, A));
    assert!(matches!(events[..], [Event::GoodSold { good: Good::Bench, .. }]), "{events:?}");
    assert_eq!(world.truck.as_ref().unwrap().goods, [Armful { good: Good::Posts, count: 3 }]);
}

#[test]
fn home_at_the_wheel_the_truck_comes_back_to_the_west_road() {
    let mut world = World::new(1, priced("town_truck"));
    // It stands at the street's east end facing west: right turns it round
    // and drives it off the end.
    let mut events = Vec::new();
    for _ in 0..200 {
        events.extend(held(&mut world, RIGHT, 1));
        if town::traveling(&world) {
            break;
        }
    }
    events.extend(until(&mut world, 3000, |world, _| !town::here(world) && !town::traveling(world)));
    assert!(events.contains(&Event::Traveled { to: Place::Home }), "{events:?}");
    let truck = world.truck.as_ref().unwrap();
    assert!(truck.errand.is_none() && truck.driven);
    assert_eq!(truck.facing, Facing::Right);
    assert_eq!(truck.goods.len(), 2, "its bed came home");
    let road = world.map.spawns_of(town::TRUCK_ROAD).next().unwrap();
    assert_eq!(world.map.cell_at(truck.middle()), Some(road));
    assert_eq!(world.menu, None);
    world.check_invariants().unwrap();
    // Driven on, as ever.
    held(&mut world, RIGHT, 30);
    assert!(world.truck.as_ref().unwrap().middle().x > world.map.cell_rect(road).center().x);
}

#[test]
fn walking_home_with_the_truck_in_town_is_refused() {
    let mut world = World::new(1, priced("truck_parked"));
    assert_eq!(town::burden(&world), Some(Burden::Truck));
    let arrive = world.town.map.spawns_of("arrive").next().unwrap();
    world.player = logger::Player::on_cell(&world.town.map, arrive);
    world.camera = logger::camera::follow(world.player.feet(), &world.town.map);
    let events = no_calls(held(&mut world, RIGHT, 60));
    assert!(events.contains(&Event::TripRefused { why: Burden::Truck }), "{events:?}");
    assert!(town::here(&world) && !town::traveling(&world));
    assert!(bar(&world).contains("drive the truck home"), "{}", bar(&world));
}

#[test]
fn the_tractor_stays_home() {
    let mut world = World::new(1, priced("barn"));
    // At the west road's end, where the truck starts for town, facing it.
    let truck_west = World::new(1, priced("truck_west"));
    let at = truck_west.truck.as_ref().unwrap().at;
    let tractor = world.tractor.as_mut().unwrap();
    (tractor.at, tractor.facing) = (at, Facing::Left);
    logger::tractor::board(&mut world, &mut Vec::new());
    world.camera = logger::camera::follow(world.player.feet(), &world.map);
    world.check_invariants().unwrap();
    assert!(logger::tractor::driving(&world));
    assert_eq!(town::burden(&world), Some(Burden::Tractor));
    // The road's end is open (D103): the tractor drives onto the edge, which
    // refuses it, and it never goes.
    let events = no_calls(held(&mut world, LEFT, 300));
    assert!(!events.iter().any(|event| matches!(event, Event::Traveled { .. })), "{events:?}");
    assert!(!town::here(&world) && !town::traveling(&world));
    let rect = world.tractor.as_ref().unwrap().rect();
    let west = world.map.spawns_of("west").map(|cell| world.map.cell_rect(cell)).collect::<Vec<_>>();
    assert!(west.iter().any(|cell| cell.overlaps(rect)), "{rect:?}");
    assert!(logger::tractor::driving(&world));
    assert_eq!(town::burden(&world), Some(Burden::Tractor));
    assert_eq!(Burden::Tractor.hint(), "tractor stays home");
}

#[test]
fn the_parked_truck_is_in_the_way_of_the_logger_and_the_townsfolk() {
    let mut world = World::new(1, priced("truck_parked"));
    let truck = errand::rect(&world).unwrap();
    // Walking down into it, they stop at its edge.
    world.player.facing = Facing::Down;
    held(&mut world, DOWN, 60);
    assert!(!world.player.body.rect().overlaps(truck));
    // A walk across its middle goes round it.
    for folk in &world.town.folk {
        assert!(!folk.body().overlaps(truck), "{:?}", folk.who);
    }
    let fences = logger::folk::fences(&world);
    assert!(fences.iter().any(|fence| fence.overlaps(truck)));
    let map = &world.town.map;
    let from = map.cell_at(vec2(truck.x - 12.0, truck.center().y)).unwrap();
    let to = map.cell_at(vec2(truck.right() + 12.0, truck.center().y)).unwrap();
    let route = logger::folk::route_round(map, from, to, &[truck]);
    assert!(!route.is_empty(), "a way round");
    assert!(route.iter().all(|cell| !map.cell_rect(*cell).overlaps(truck)));
}

#[test]
fn the_truck_waits_for_someone_in_its_way() {
    let mut world = World::new(1, priced("town_truck"));
    held(&mut world, LEFT, 10);
    let at = errand::errand(&world).unwrap().at;
    // June stands a few pixels ahead on the street.
    let june = logger::folk::Who::June as usize;
    world.town.folk[june].inside = false;
    let mut before = at;
    for _ in 0..120 {
        world.town.folk[june].feet = (at.0 - 20, at.1 + 2);
        world.town.folk[june].path.clear();
        held(&mut world, LEFT, 1);
        before = errand::errand(&world).unwrap().at;
    }
    let front = logger::truck::footprint(before, Facing::Left);
    assert!(front.x >= (at.0 - 20 + 4) as f32 - 1.0, "stopped short: {front:?}");
    assert!(before.0 < at.0, "it came up to her");
}

#[test]
fn the_truck_s_bed_is_kept_in_a_save() {
    let mut world = World::new(1, priced("truck_door"));
    let bed = [Armful { good: Good::Stool, count: 2 }];
    world.truck.as_mut().unwrap().goods = bed.to_vec();
    let save = world.save().expect("the game saves");
    let loaded = World::load(1, priced("truck_door"), &save).unwrap();
    assert_eq!(loaded.truck.as_ref().unwrap().goods, bed);
    assert_eq!(loaded.goods, world.goods);
}

#[test]
fn the_map_marks_the_truck_in_town() {
    let mut world = world_at("truck_parked");
    held(&mut world, Input { start: true, ..Input::NONE }, 1);
    held(&mut world, Input::NONE, 1);
    assert!(world.overview.is_some());
    let list = draw_list(&world);
    let mark = (list.tagged(logger::hud::HUD_TAG))
        .filter(|command| command.tag.is_some_and(|tag| tag.id == overview::Mark::Truck.id()))
        .filter_map(|command| match command.op {
            Op::Rect { rect, .. } => Some(rect),
            _ => None,
        })
        .last()
        .expect("the truck marked");
    assert!(mark.right() < overview::MAP_AT.x, "in the town's box: {mark:?}");
}

/// The logger, got out of the parked truck, stood beside its bed facing it.
fn face_bed(world: &mut World) {
    let it = *errand::errand(world).unwrap();
    let (bed, truck) = (errand::bed(it.at, it.facing), errand::rect(world).unwrap());
    let feet = world.player.feet();
    let above = feet.y <= truck.y;
    world.player = logger::Player::standing_at((bed.center().x as i32, feet.y as i32));
    world.player.facing = if above { Facing::Down } else { Facing::Up };
    assert_eq!(errand::part_at_hand(world), Some(Part::Bed));
}

/// `start`'s truck with a 5 m post for Otto's clock on its bed, the clock
/// taken, `money` to hand, and its Bed tab open on the post.
fn post_on_bed(mut world: World, money: u32) -> World {
    world.quests.done.push(Quest::Garden);
    world.quests.taken = vec![Quest::Clock];
    let post = piece(&mut world, Species::Pine, 10);
    world.truck.as_mut().unwrap().load.insert(0, post);
    world.money = money;
    face_bed(&mut world);
    press(&mut world, A);
    assert_eq!(tab(&world), Some((Store::Truck, Tab::Bed)));
    assert_eq!(world.menu.unwrap().row, 0);
    world
}

#[test]
fn a_log_too_heavy_to_lift_is_unloaded_off_the_bed_at_the_asker_s_home() {
    let mut world = post_on_bed(World::new(1, priced("truck_parked")), 250);
    let rows = logger::menu::lines(&world);
    assert!(rows[2].contains("pine 5 m") && rows[2].contains("for Otto"), "{rows:?}");
    assert_eq!(offer(&world), Offer::Deliver);
    let events = no_calls(press(&mut world, A));
    let pay = Quest::Clock.pay();
    assert_eq!(events, [Event::QuestDone { quest: Quest::Clock, pay, money: 250 - 200 + pay }]);
    assert!(world.truck.as_ref().unwrap().load.is_empty());
    assert_eq!(world.carry, None);
}

#[test]
fn short_of_the_clock_s_fee_otto_comes_to_the_door_to_say_so() {
    let mut world = post_on_bed(World::new(1, priced("truck_parked")), 120);
    let rows = logger::menu::lines(&world);
    assert!(rows[2].contains("for Otto"), "{rows:?}");
    assert_eq!(offer(&world), Offer::Poor(80));
    assert!(bar(&world).contains("short $80"), "{}", bar(&world));
    let events = no_calls(press(&mut world, A));
    assert_eq!(events, [Event::Reminded { who: logger::folk::Who::Otto, quest: Quest::Clock }]);
    assert_eq!(world.menu, None);
    assert_eq!(world.town.talk.map(|talk| talk.say), Some(logger::folk::Say::Waiting(Quest::Clock)));
    assert_eq!(world.truck.as_ref().unwrap().load.len(), 1, "the post stays on the bed");
}

#[test]
fn a_log_too_heavy_to_lift_parked_elsewhere_names_where_it_goes() {
    let mut world = post_on_bed(parked_at("town_truck", Stop::Square), 250);
    let rows = logger::menu::lines(&world);
    assert!(rows[2].contains("for Otto"), "{rows:?}");
    assert_eq!(offer(&world), Offer::UnloadAt(Stop::Home1));
    assert!(bar(&world).contains("unload at Mabel & Otto's"), "{}", bar(&world));
    let events = no_calls(press(&mut world, A));
    assert!(matches!(events[..], [Event::TakeRefused { why: TakeRefusal::TooHeavy(100) }]), "{events:?}");
    assert_eq!(world.truck.as_ref().unwrap().load.len(), 1);
}
