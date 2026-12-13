//! Hank's nursery by the pond (D88, M18c): posted once the second home down
//! the lane stands and both maple and oak have reached stock; built from 4 m
//! pine and maple and Otto's oak quarters of 3 m or more, the heavy logs off
//! the truck at the lane's east stop; standing the next morning, when its door
//! sells the acorns and maple saplings in the farm's place, a few a week, its
//! bed of seedlings fuller as the shelf's morning nears; Otto's and Hank's
//! own seed asks gone from the board.

mod common;

use common::{A, DOWN, at_door, draw_list, held, no_calls, press, priced, world_at};
use engine::prelude::*;
use logger::errand::{Dest, Stop};
use logger::folk::Who;
use logger::menu::Tab;
use logger::projects::{self, Project};
use logger::quests::{self, Quest};
use logger::shop::{self, Item};
use logger::{Event, Facing, Piece, Species, Store, World, clock};

fn log(world: &mut World, species: Species, half_meters: u32) -> Piece {
    Piece { id: world.ids.next_id(), species, tree: 0, half_meters, crown: false }
}

fn mornings(world: &mut World, count: u32) -> Vec<Event> {
    let mut events = Vec::new();
    for _ in 0..count {
        clock::morning(world, false, &mut events);
    }
    world.check_invariants().unwrap();
    events
}

/// Picks `dest` on the Drive tab and drives there.
fn drive(world: &mut World, dest: Dest) {
    assert_eq!(world.menu.map(|menu| menu.tab), Some(Tab::Drive));
    let row = Dest::all().iter().position(|&held| held == dest).unwrap();
    while (world.menu.unwrap().row as usize) < row {
        press(world, DOWN);
    }
    no_calls(press(world, A));
}

#[test]
fn the_nursery_is_posted_once_the_homes_stand_and_maple_and_oak_are_known() {
    let mut world = world_at("homes_built");
    assert!(!projects::posted(&world, Project::Nursery));
    world.known.push(Species::Maple);
    assert!(!projects::posted(&world, Project::Nursery), "not before oak");
    world.known.push(Species::Oak);
    assert!(projects::posted(&world, Project::Nursery));
    assert!(projects::board(&world).contains(&Project::Nursery));
    world.projects.built.retain(|&(project, _)| project != Project::HomeEast);
    assert!(!projects::posted(&world, Project::Nursery), "not before the second home");
    assert_eq!(Project::Nursery.speaker(), Who::Hank);
    assert_eq!(Project::Nursery.stop(), Stop::LaneEast);
    assert_eq!(Project::Nursery.pay(&world.tuning.projects), world.tuning.projects.nursery_pay);
    assert_eq!(projects::total(Project::Nursery), 32);
}

#[test]
fn the_truck_brings_the_maple_and_oak_down_the_lane_and_a_short_quarter_stays_on_the_bed() {
    let mut world = World::new(1, priced("nursery"));
    assert_eq!(world.projects.taken, Some(Project::Nursery));
    let short = log(&mut world, Species::Oak, 4);
    world.truck.as_mut().unwrap().load.insert(0, short);
    world.truck.as_mut().unwrap().load.pop();
    drive(&mut world, Dest::Stop(Stop::LaneEast));
    let mut parked = false;
    for _ in 0..8000 {
        let events = held(&mut world, Input::NONE, 1);
        world.check_invariants().unwrap();
        if events.contains(&Event::Parked { stop: Stop::LaneEast }) {
            parked = true;
            break;
        }
    }
    assert!(parked, "parked down the lane");
    assert!(projects::truck_at_lot(&world));
    // Four maple and one oak quarter of 3 m off; the 2 m quarter stays.
    assert_eq!(projects::on_bed(&world), 5);
    assert_eq!(projects::take_from_bed(&mut world, &mut Vec::new()), 5);
    assert_eq!(world.projects.logs.len(), 5);
    let bed = &world.truck.as_ref().unwrap().load;
    assert_eq!(bed.len(), 1);
    assert_eq!((bed[0].species, bed[0].half_meters), (Species::Oak, 4));
    let mut events = Vec::new();
    assert_eq!(projects::take_from_bed(&mut world, &mut events), 0);
    assert_eq!(events, [Event::SiteRefused { project: Project::Nursery }]);
    world.check_invariants().unwrap();
}

#[test]
fn a_pine_carried_in_goes_on_the_pile_and_the_last_part_frames_it_paid_for() {
    let mut world = world_at("homes_built");
    world.known.extend([Species::Maple, Species::Oak]);
    world.projects.taken = Some(Project::Nursery);
    let zone = projects::zone(&world.town.map, Project::Nursery);
    world.player = logger::Player::standing_at((zone.center().x as i32, zone.bottom() as i32 - 1));
    world.player.facing = Facing::Up;
    // A 2 m pine is refused out loud.
    world.carry = Some(log(&mut world, Species::Pine, 4));
    let events = no_calls(press(&mut world, A));
    assert!(events.contains(&Event::SiteRefused { project: Project::Nursery }), "{events:?}");
    assert!(world.carry.is_some());
    // Everything in but one 4 m pine; the last, carried in, frames it.
    world.carry = None;
    let parts = [(Species::Pine, 8, 11), (Species::Maple, 8, 8), (Species::Oak, 7, 12)];
    for (species, half_meters, count) in parts {
        for _ in 0..count {
            let piece = log(&mut world, species, half_meters);
            world.projects.logs.push(piece);
        }
    }
    assert_eq!(projects::left(&world), 1);
    world.carry = Some(log(&mut world, Species::Pine, 8));
    let money = world.money;
    let pay = world.tuning.projects.nursery_pay;
    let events = no_calls(press(&mut world, A));
    assert!(events.contains(&Event::ProjectFramed { project: Project::Nursery, pay, money: money + pay }), "{events:?}");
    assert_eq!(projects::look(&world, Project::Nursery), (projects::NURSERY, projects::FRAME_FRAME));
    assert_eq!(world.town.talk.map(|talk| talk.who), Some(Who::Hank));
    world.check_invariants().unwrap();
    press(&mut world, A);
    // By morning it stands, its bed full, and its door opens.
    let events = mornings(&mut world, 1);
    assert!(events.contains(&Event::ProjectStood { project: Project::Nursery }), "{events:?}");
    assert_eq!(projects::look(&world, Project::Nursery), (projects::NURSERY, projects::BED_FULL));
    assert!(projects::remembered(&world, Who::Hank).contains(&Project::Nursery.remembered()));
}

#[test]
fn the_plan_s_check_the_nursery_sells_its_week_of_acorns_at_its_door_and_fills_again() {
    let mut world = at_door(priced("nursery_built"), Store::Nursery);
    world.money = 10_000;
    // Its door sells both, though neither seed ask was done; the farm none.
    assert!(!quests::done(&world, Quest::Oaks) && !quests::done(&world, Quest::Maples));
    assert_eq!(shop::for_sale(&world, Store::Nursery), [Item::Acorn, Item::MapleSapling]);
    let farm = shop::for_sale(&world, Store::Farm);
    assert!(!farm.contains(&Item::Acorn) && !farm.contains(&Item::MapleSapling), "{farm:?}");
    assert_eq!(shop::seller(&world, Item::Acorn), Some(Store::Nursery));
    press(&mut world, A);
    assert_eq!(world.menu.map(|menu| menu.store), Some(Store::Nursery));
    let rows = logger::menu::lines(&world);
    assert!(rows.iter().any(|line| line.contains("NURSERY")), "{rows:?}");
    let week = world.tuning.shop.acorns_a_week;
    assert_eq!(week, 3);
    assert!(rows.iter().any(|row| row.contains("Acorn") && row.contains(&format!("{week} left"))), "{rows:?}");
    // The first row bought at the door, then the rest of the week's; one
    // more refused until the seventh morning.
    let day = world.clock.day;
    let events = no_calls(press(&mut world, A));
    assert!(events.iter().any(|event| matches!(event, Event::Bought { item: Item::Acorn, .. })), "{events:?}");
    for _ in 1..week {
        assert!(shop::buy(&mut world, Item::Acorn, &mut Vec::new()));
    }
    assert_eq!(world.acorns, week);
    let mut events = Vec::new();
    assert!(!shop::buy(&mut world, Item::Acorn, &mut events));
    assert_eq!(events, [Event::ShelfEmpty { item: Item::Acorn, refill: day + 7 }]);
    world.menu = None;
    // The bed thins, and fills again as the shelf's morning nears.
    assert_eq!(projects::bed(&world), projects::BED_FEW);
    mornings(&mut world, 4);
    assert_eq!(projects::bed(&world), projects::BED_SOME);
    assert_eq!(shop::left(&world, Item::Acorn), Some(0));
    mornings(&mut world, 3);
    assert_eq!(projects::bed(&world), projects::BED_FULL);
    assert_eq!(shop::left(&world, Item::Acorn), Some(week));
    assert!(shop::buy(&mut world, Item::Acorn, &mut Vec::new()));
    world.check_invariants().unwrap();
}

#[test]
fn otto_s_and_hank_s_seed_asks_leave_the_board_once_the_nursery_stands() {
    let mut world = world_at("homes_built");
    world.known.extend([Species::Maple, Species::Oak]);
    assert!(quests::posted(&world, Quest::Oaks) && quests::posted(&world, Quest::Maples));
    world.projects.built.push((Project::Nursery, world.clock.day));
    for quest in [Quest::Oaks, Quest::Maples] {
        assert!(!quests::posted(&world, quest), "{quest:?}");
        assert!(!quests::board(&world).contains(&quest), "{quest:?}");
    }
    assert!(shop::on_sale(&world, Item::Acorn) && shop::on_sale(&world, Item::MapleSapling));
}

#[test]
fn the_nursery_is_drawn_as_its_fenced_lot_until_it_stands_and_kept_in_a_save() {
    let mut world = world_at("homes_built");
    assert_eq!(projects::look(&world, Project::Nursery), (projects::NURSERY, projects::LOT_FRAME));
    assert_eq!(draw_list(&world).tagged(projects::LOT_TAG).count(), Project::ALL.len());
    world.projects.built.push((Project::Nursery, world.clock.day));
    let save = world.save().expect("the game saves");
    let loaded = World::load(1, common::tuning_at("homes_built"), &save).unwrap();
    assert_eq!(loaded.projects, world.projects);
    assert_eq!(projects::look(&loaded, Project::Nursery).0, projects::NURSERY);
    assert!(logger::menu::wrap(Project::Nursery.note(), logger::menu::COLUMNS).len() <= 2, "the note fits the board's foot");
}
