//! The train on charcoal (M20): the station's coal bin, a bag in it when the
//! station is bought, a trip burnt by each train that takes the car's logs,
//! no train stopping for the car with the bin empty, charcoal tipped in from
//! the arms and off the truck's bed, a full bin refused, the hint bar, the
//! tip, the bags drawn and the bin kept in a save.

use crate::common;

use common::{A, draw_list, held, press, world_at};
use engine::prelude::*;
use logger::hud::{hints, line};
use logger::tips::Tip;
use logger::{Armful, Event, Facing, Good, World, save, station};

fn bar(world: &World) -> String {
    line(&hints(world))
}

/// Steps with no buttons until the train has passed, at most `steps`; the
/// events, the animals' calls left out.
fn until_passed(world: &mut World, steps: u32) -> Vec<Event> {
    let mut events = Vec::new();
    for _ in 0..steps {
        events.extend(held(world, Input::NONE, 1));
        if events.iter().any(|event| matches!(event, Event::TrainPassed { .. })) {
            return common::no_calls(events);
        }
    }
    panic!("the train never passed: {:?}", common::no_calls(events));
}

/// The logger standing in the station's zone, empty-handed, facing up.
fn in_zone(world: &mut World) {
    let zone = station::zone(&world.map).center();
    world.player = logger::Player::standing_at((zone.x as i32, zone.y as i32 + 4));
    world.player.facing = Facing::Up;
    held(world, Input::NONE, 1);
    assert!(station::in_zone(world));
}

#[test]
fn a_new_station_has_a_bag_and_each_train_that_takes_logs_burns_a_trip() {
    let mut world = world_at("station_loaded");
    let trips = world.tuning.station.coal_trips;
    assert_eq!((trips, world.tuning.station.coal_bags), (10, 6));
    assert_eq!(station::coal(&world), trips, "a bag in the bin");
    assert_eq!(station::coal_bags(&world), 1);
    let events = until_passed(&mut world, 3000);
    assert!(events.iter().any(|event| matches!(event, Event::Shipped { pieces: 4 })), "{events:?}");
    assert_eq!(station::coal(&world), trips - 1);
    assert_eq!(station::coal_bags(&world), 1, "a bag partly burnt shows whole");
}

#[test]
fn with_the_bin_empty_no_train_stops_and_the_logs_wait() {
    let mut world = world_at("station_loaded");
    world.station.as_mut().unwrap().coal = 0;
    let events = until_passed(&mut world, 3000);
    assert!(
        !events.iter().any(|event| matches!(event, Event::TrainCalled { .. } | Event::Shipped { .. })),
        "{events:?}"
    );
    assert_eq!(station::load(&world), 4, "the logs wait on the car");
    assert!(world.tips.seen.contains(&Tip::Coal), "the tip says why");
    // Charcoal in the bin, the next train north takes them.
    world.station.as_mut().unwrap().coal = 1;
    world.rail.next = Facing::Up;
    world.rail.until = 1;
    let events = until_passed(&mut world, 3000);
    assert!(events.iter().any(|event| matches!(event, Event::Shipped { pieces: 4 })), "{events:?}");
    assert_eq!(station::coal(&world), 0);
}

#[test]
fn charcoal_in_the_arms_goes_into_the_bin_and_a_full_bin_is_refused() {
    let mut world = world_at("station_built");
    world.carry = None;
    world.station.as_mut().unwrap().coal = 0;
    in_zone(&mut world);
    assert!(bar(&world).starts_with("car 0/6  no coal"), "{}", bar(&world));
    world.arms = Some(Armful { good: Good::Charcoal, count: 2 });
    assert_eq!(bar(&world), "Z coal bin 0/6");
    let events = press(&mut world, A);
    assert_eq!(common::no_calls(events), [Event::CoalTipped { bags: 2, trips: 20 }]);
    assert_eq!((world.arms, station::coal_bags(&world)), (None, 2));
    // The bags show by the depot, one sprite each.
    let list = draw_list(&world);
    let bags = list.commands().iter().filter(|command| command.tag.is_some_and(|tag| tag.kind == station::COAL_TAG)).count();
    assert_eq!(bags, 2);
    // Room for one of two: it takes one and the other stays in the arms.
    world.station.as_mut().unwrap().coal = 50;
    world.arms = Some(Armful { good: Good::Charcoal, count: 2 });
    let events = press(&mut world, A);
    assert_eq!(common::no_calls(events), [Event::CoalTipped { bags: 1, trips: 60 }]);
    assert_eq!(world.arms, Some(Armful { good: Good::Charcoal, count: 1 }));
    assert_eq!(bar(&world), "coal bin full 6/6");
    let events = press(&mut world, A);
    assert_eq!(common::no_calls(events), [Event::CoalFull]);
    assert_eq!(world.arms, Some(Armful { good: Good::Charcoal, count: 1 }));
}

#[test]
fn the_truck_unloads_its_charcoal_into_the_bin() {
    let mut world = world_at("station_built");
    world.carry = None;
    world.station.as_mut().unwrap().coal = 0;
    world.bought.extend([logger::Item::Truck, logger::Item::Workshop]);
    logger::truck::arrive(&mut world);
    let truck = world.truck.as_mut().unwrap();
    truck.goods.push(Armful { good: Good::Charcoal, count: 2 });
    truck.goods.push(Armful { good: Good::Charcoal, count: 1 });
    truck.goods.push(Armful { good: Good::Birdhouse, count: 1 });
    let truck = world.truck.clone().unwrap();
    // Seated, put down in the zone.
    logger::truck::board(&mut world, &mut Vec::new());
    let zone = station::zone(&world.map).center();
    if let Some(truck) = world.truck.as_mut() {
        (truck.at, truck.facing) = ((zone.x as i32, zone.y as i32), Facing::Down);
    }
    held(&mut world, Input::NONE, 1);
    assert!(station::in_zone(&world) && logger::truck::driving(&world), "{:?}", truck.at);
    assert!(bar(&world).starts_with("Z coal bin 0/6"), "{}", bar(&world));
    let events = press(&mut world, A);
    assert!(events.contains(&Event::CoalTipped { bags: 3, trips: 30 }), "{events:?}");
    let goods = &world.truck.as_ref().unwrap().goods;
    assert_eq!(goods, &[Armful { good: Good::Birdhouse, count: 1 }], "the rest stays on the bed");
}

#[test]
fn a_save_keeps_the_bin_and_an_older_save_gets_a_bag() {
    let mut world = world_at("station_built");
    world.station.as_mut().unwrap().coal = 37;
    let kept = save::kept(&world);
    assert_eq!(kept.station_coal, Some(37));
    let loaded = World::load(1, common::tuning_at("clearing"), &Save::of(&kept)).unwrap();
    loaded.check_invariants().unwrap();
    assert_eq!(station::coal(&loaded), 37);
    // A save from before the bin, with the station bought.
    let older = save::Kept { station_coal: None, ..kept };
    let loaded = World::load(1, common::tuning_at("clearing"), &Save::of(&older)).unwrap();
    assert_eq!(station::coal(&loaded), loaded.tuning.station.coal_trips);
}
