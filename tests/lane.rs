//! The lane south and its homes (D88, M18b): the truck turns off the street
//! at the lane's head and drives down it to a home's lot and back; Rosa's two
//! homes are posted one after the other once the stage stands, framed with
//! their last logs and standing by morning; the morning after, their
//! neighbours move in, Nell west and Teo east, out about the town by day,
//! their asks on the board, and home at dusk with their windows lit.

use crate::common;

use common::{A, draw_list, held, no_calls, press, priced, world_at};
use engine::prelude::*;
use logger::clock::HOME_WINDOW_TAG;
use logger::errand::{self, Part, Stop};
use logger::folk::{self, Spot, Who};
use logger::projects::{self, Project};
use logger::quests::Quest;
use logger::{Event, Facing, Item, Piece, Species, World, town};

fn pine(world: &mut World, half_meters: u32) -> Piece {
    Piece { id: world.ids.next_id(), species: Species::Pine, tree: 0, half_meters, crown: false }
}

#[test]
fn the_lane_has_its_head_on_the_street_and_two_stops_below() {
    let world = world_at("town");
    let map = &world.town.map;
    let (turn_x, turn_y) = errand::lane_turn(map);
    assert_eq!(turn_y, errand::stop_at(map, Stop::Goods).1, "the lane's head is on the street");
    for stop in [Stop::LaneWest, Stop::LaneEast] {
        let at = errand::stop_at(map, stop);
        assert_eq!(at.0, turn_x, "{stop:?} is on the lane");
        assert!(at.1 > turn_y, "{stop:?} is below the street");
        assert!(stop.on_lane());
    }
    assert_eq!(Stop::LaneWest.home(), Some(4));
    assert_eq!(Stop::LaneEast.home(), Some(5));
    assert!(Stop::LaneWest.lives(Who::Nell) && Stop::LaneEast.lives(Who::Teo));
}

#[test]
fn the_truck_drives_down_the_lane_to_a_home_s_lot_and_back_to_the_street() {
    let mut world = World::new(1, priced("lane"));
    assert_eq!(world.projects.taken, Some(Project::HomeWest));
    // Driven down the lane at its head, facing down (D104).
    common::park_in_town(&mut world, Stop::LaneWest);
    assert_eq!(errand::errand(&world).unwrap().facing, Facing::Down);
    assert_eq!(errand::parked_at(&world), Some(Stop::LaneWest));
    let (at, spot) = (errand::errand(&world).unwrap().at, errand::stop_at(&world.town.map, Stop::LaneWest));
    assert!(at.0 == spot.0 && (at.1 - spot.1).abs() <= 1, "{at:?} at {spot:?}");
    // Out beside it, clear of anything solid; the lot takes the pine off the
    // bed.
    assert!(!world.town.map.blocks(world.player.body.rect()));
    assert!(projects::truck_at_lot(&world));
    assert_eq!(projects::on_bed(&world), 6);
    assert_eq!(projects::take_from_bed(&mut world, &mut Vec::new()), 6);
    assert_eq!(world.projects.logs.len(), 6);
    world.check_invariants().unwrap();
    // Back at the wheel, the truck drives up the lane and along the street to
    // the goods store.
    let facing = [Facing::Right, Facing::Left, Facing::Up, Facing::Down].into_iter().find(|&facing| {
        world.player.facing = facing;
        errand::part_at_hand(&world) == Some(Part::Cab)
    });
    assert!(facing.is_some(), "the cab is at hand");
    press(&mut world, A);
    assert!(logger::truck::driving(&world) && world.menu.is_none());
    common::park_in_town(&mut world, Stop::Goods);
    let (at, spot) = (errand::errand(&world).unwrap().at, errand::stop_at(&world.town.map, Stop::Goods));
    assert!(at.1 == spot.1 && (at.0 - spot.0).abs() <= 1, "{at:?} at {spot:?}");
}

#[test]
fn rosa_s_homes_are_posted_one_after_another_and_stand_by_morning() {
    let mut world = world_at("square");
    world.bought.push(Item::Workshop);
    assert!(!projects::posted(&world, Project::HomeWest), "not before the stage");
    world.projects.built.push((Project::Stage, world.clock.day));
    assert!(projects::posted(&world, Project::HomeWest));
    assert!(!projects::posted(&world, Project::HomeEast), "not before the first home");
    assert_eq!(Project::HomeWest.speaker(), Who::Rosa);
    // Every log in but one 4 m; the last frames it, paid for.
    world.projects.taken = Some(Project::HomeWest);
    for half_meters in [8; 9].into_iter().chain([4; 4]) {
        let piece = pine(&mut world, half_meters);
        world.projects.logs.push(piece);
    }
    let zone = projects::zone(&world.town.map, Project::HomeWest);
    world.player = logger::Player::standing_at((zone.center().x as i32, zone.bottom() as i32 - 1));
    world.player.facing = Facing::Up;
    world.carry = Some(pine(&mut world, 8));
    let money = world.money;
    let events = no_calls(press(&mut world, A));
    assert!(events.contains(&Event::ProjectFramed { project: Project::HomeWest, pay: 500, money: money + 500 }), "{events:?}");
    assert_eq!(projects::look(&world, Project::HomeWest), (projects::HOME_LOT, projects::FRAME_FRAME));
    world.check_invariants().unwrap();
    press(&mut world, A);
    // By morning it stands, and the second is posted; Nell moves in the
    // morning after.
    let left = world.tuning.clock.length() - world.clock.tick;
    let events = held(&mut world, Input::NONE, left + 1);
    assert!(events.contains(&Event::ProjectStood { project: Project::HomeWest }), "{events:?}");
    assert_eq!(projects::look(&world, Project::HomeWest), (projects::LANE_HOME, 0));
    assert!(projects::posted(&world, Project::HomeEast));
    assert!(!projects::moved_in(&world, Who::Nell));
    assert!(projects::moved_in(&world, Who::Rosa));
    assert_eq!(folk::day(&world, Who::Nell), [(0.0, Spot::Home)]);
    let left = world.tuning.clock.length() - world.clock.tick;
    held(&mut world, Input::NONE, left + 1);
    assert!(projects::moved_in(&world, Who::Nell));
    assert!(!projects::moved_in(&world, Who::Teo));
    assert!(logger::quests::board(&world).contains(&Quest::NellPosts));
    assert!(!logger::quests::board(&world).contains(&Quest::TeoLogs));
    world.check_invariants().unwrap();
}

#[test]
fn the_neighbours_are_about_the_town_by_day_and_home_at_dusk_their_windows_lit() {
    let mut world = world_at("homes_built");
    for who in [Who::Nell, Who::Teo] {
        assert!(projects::moved_in(&world, who));
        let folk = &world.town.folk[who as usize];
        assert!(!folk.inside, "{who:?} is out by day");
        assert_ne!(folk.goal, Spot::Home);
    }
    assert_eq!(draw_list(&world).tagged(folk::FOLK_TAG).count(), Who::ALL.len());
    assert!(logger::quests::board(&world).contains(&Quest::NellPosts));
    assert!(logger::quests::board(&world).contains(&Quest::TeoLogs));
    // Their homes drawn standing.
    for project in [Project::HomeWest, Project::HomeEast] {
        assert_eq!(projects::look(&world, project).0, projects::LANE_HOME);
    }
    // Well into the night, everyone in, all six homes lit.
    world.clock.tick = world.tuning.clock.day as u32 * 60 - 15 * 60;
    held(&mut world, Input::NONE, 120 * 60);
    assert!(world.town.folk.iter().all(|folk| folk.inside), "everyone is in at night");
    for home in 0..town::HOMES + 2 {
        assert!(town::home_lit(&world, home), "home {home}");
    }
    assert_eq!(draw_list(&world).tagged(HOME_WINDOW_TAG).count(), 2 * (town::HOMES + 2));
    world.check_invariants().unwrap();
}

#[test]
fn every_line_down_the_lane_fits_the_talk_box() {
    let quests = [Quest::NellTable, Quest::NellPosts, Quest::TeoChairs, Quest::TeoLogs];
    let texts = quests.into_iter().flat_map(|quest| [quest.waiting(), quest.thanks(), quest.remembered()]);
    let lines = [Who::Nell, Who::Teo].into_iter().flat_map(|who| who.lines().iter().map(|&(line, _)| line).chain([who.market_line()]));
    for text in texts.chain(lines) {
        let wrapped = folk::wrap(text, folk::BOX_COLUMNS);
        assert!(wrapped.len() <= 2, "{text}");
    }
}
