//! Mabel and Otto's church at the lane's end (D88, M18d): posted once the
//! second home down the lane stands and maple has reached stock; built from
//! 4 m pine, 3 m maple, four benches and the saw shed's two oak beams, or two
//! maple logs of 6 m while the shed is not built, the heavy logs off the
//! truck at its own stop on the lane; its last part handed over with the
//! $1,000 for its bell; standing the next morning, its bell ringing at dawn
//! and dusk; Mabel and Otto renewing their vows before its door that morning
//! with the town in its yard, and every morning until the logger has been
//! (D113), and the town gathering there every seventh morning after.

mod common;


use common::{A, draw_list, held, no_calls, press, priced, world_at};
use engine::prelude::*;
use logger::errand::Stop;
use logger::folk::{self, Spot, Who};
use logger::hud::{hints, line};
use logger::projects::{self, Project};
use logger::quests::{Quest, Want};
use logger::shed::Shed;
use logger::save;
use logger::{Event, Facing, Good, Piece, Player, Species, World, clock, sound, tips};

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

/// The `church` start, driven to the church's stop and parked.
fn parked_at_church() -> World {
    let mut world = World::new(1, priced("church"));
    assert_eq!(world.projects.taken, Some(Project::Church));
    common::park_in_town(&mut world, Stop::Church);
    world
}

/// `homes_built` with the church taken and the logger in its zone, facing it.
fn in_zone() -> World {
    let mut world = world_at("homes_built");
    world.known.push(Species::Maple);
    world.projects.taken = Some(Project::Church);
    let zone = projects::zone(&world.town.map, Project::Church);
    world.player = logger::Player::standing_at((zone.center().x as i32, zone.bottom() as i32 - 1));
    world.player.facing = Facing::Up;
    world
}

/// Everything the church wants brought but one 4 m pine log.
fn all_but_a_pine(world: &mut World) {
    for &(want, count) in projects::wants(world, Project::Church) {
        let count = if want == Want::Logs(Species::Pine, 8) { count - 1 } else { count };
        match want {
            Want::Goods(good) => world.projects.goods.push((good, count)),
            Want::Logs(species, half_meters) | Want::Longer(species, half_meters) => {
                for _ in 0..count {
                    let piece = log(world, species, half_meters);
                    world.projects.logs.push(piece);
                }
            }
        }
    }
    assert_eq!(projects::left(world), 1);
}

/// `church_built` at `tick`, the townsfolk settled where their day has them.
fn church_at(day_offset: u32, seconds: f32) -> World {
    let mut world = world_at("church_built");
    world.clock.day += day_offset;
    world.clock.tick = (seconds * 60.0) as u32;
    world.town.folk = folk::settle(&world, world.clock.tick);
    world
}

#[test]
fn the_church_is_posted_once_the_homes_stand_and_maple_is_known() {
    let mut world = world_at("homes_built");
    assert!(!projects::posted(&world, Project::Church), "not before maple");
    world.known.push(Species::Maple);
    assert!(projects::posted(&world, Project::Church));
    assert!(projects::board(&world).contains(&Project::Church));
    world.projects.built.retain(|&(project, _)| project != Project::HomeEast);
    assert!(!projects::posted(&world, Project::Church), "not before the second home");
    let tuning = &world.tuning.projects;
    assert_eq!(Project::Church.speaker(), Who::Mabel);
    assert_eq!(Project::Church.stop(), Stop::Church);
    assert_eq!(Project::Church.pay(tuning), tuning.church_pay);
    assert_eq!(Project::Church.fee(tuning), tuning.church_bell);
    assert_eq!(Project::Stage.fee(tuning), 0);
    assert_eq!(projects::total(Project::Church), 38);
    assert!(logger::menu::wrap(Project::Church.note(), logger::menu::COLUMNS).len() <= 2, "the note fits the board's foot");
}

#[test]
fn without_the_saw_shed_two_6_m_maple_logs_stand_in_for_the_oak_beams_until_one_kind_is_brought() {
    let mut world = in_zone();
    let beams = Want::Goods(Good::Beam);
    let maple = Want::Longer(Species::Maple, 12);
    assert_eq!(projects::wants(&world, Project::Church), projects::CHURCH_MAPLE);
    assert!(projects::still(&world).contains(&(maple, 2)));
    // With the shed built, the beams.
    world.shed = Some(Shed { built: true, cradle: None, beams: 0 });
    assert_eq!(projects::wants(&world, Project::Church), projects::CHURCH_BEAMS);
    assert!(projects::still(&world).contains(&(beams, 2)));
    // A 6 m maple brought before the shed was built keeps the maple.
    let long = log(&mut world, Species::Maple, 14);
    world.projects.logs.push(long);
    assert_eq!(projects::wants(&world, Project::Church), projects::CHURCH_MAPLE);
    assert!(projects::still(&world).contains(&(maple, 1)));
    // A beam brought keeps the beams, the shed or no.
    world.projects.logs.clear();
    world.projects.goods.push((Good::Beam, 1));
    world.shed = None;
    assert_eq!(projects::wants(&world, Project::Church), projects::CHURCH_BEAMS);
    world.check_invariants().unwrap();
}

#[test]
fn the_truck_brings_the_maple_to_its_own_stop_at_the_lane_s_end() {
    let mut world = parked_at_church();
    assert!(projects::truck_at_lot(&world));
    assert!(!logger::truck::driving(&world), "got out beside the lane");
    // Four 3 m maple logs and both of 6 m off the bed.
    assert_eq!(projects::on_bed(&world), 6);
    assert_eq!(projects::take_from_bed(&mut world, &mut Vec::new()), 6);
    assert!(world.truck.as_ref().unwrap().load.is_empty());
    assert_eq!(projects::left(&world), 38 - 6);
    world.check_invariants().unwrap();
}

#[test]
fn the_last_part_waits_on_the_bell_s_money_and_frames_it_paid_for_less_the_bell() {
    let mut world = in_zone();
    all_but_a_pine(&mut world);
    world.money = 400;
    world.carry = Some(log(&mut world, Species::Pine, 8));
    assert!(!projects::takes_from_hands(&world));
    assert_eq!(projects::fee_short(&world), Some(600));
    assert_eq!(line(&hints(&world)), "bell: short $600");
    let events = no_calls(press(&mut world, A));
    assert!(events.contains(&Event::SiteRefused { project: Project::Church }), "{events:?}");
    assert!(world.carry.is_some(), "still carried");
    // With the money for the bell, the last log frames it.
    world.money = 1_500;
    assert_eq!(line(&hints(&world)), "Z build church");
    let tuning = world.tuning.projects.clone();
    let events = no_calls(press(&mut world, A));
    let money = 1_500 - tuning.church_bell + tuning.church_pay;
    assert!(events.contains(&Event::ProjectFramed { project: Project::Church, pay: tuning.church_pay, money }), "{events:?}");
    assert_eq!(world.money, money);
    assert_eq!(projects::look(&world, Project::Church), (projects::CHURCH, projects::FRAME_FRAME));
    assert_eq!(world.town.talk.map(|talk| talk.who), Some(Who::Mabel));
    world.check_invariants().unwrap();
    press(&mut world, A);
    let events = mornings(&mut world, 1);
    assert!(events.contains(&Event::ProjectStood { project: Project::Church }), "{events:?}");
    assert_eq!(projects::look(&world, Project::Church), (projects::CHURCH, projects::STANDING_FRAME));
    // Remembered once the logger has been to the vows.
    assert!(!projects::remembered(&world, Who::Mabel).contains(&Project::Church.remembered()));
    projects::keep_vows(&mut world);
    assert!(projects::remembered(&world, Who::Mabel).contains(&Project::Church.remembered()));
}

#[test]
fn off_the_bed_the_last_part_waits_on_the_bell_s_money_too() {
    let mut world = parked_at_church();
    world.truck.as_mut().unwrap().load.clear();
    all_but_a_pine(&mut world);
    world.money = 0;
    let pine = log(&mut world, Species::Pine, 8);
    world.truck.as_mut().unwrap().load.push(pine);
    assert!(projects::truck_at_lot(&world));
    assert_eq!(projects::on_bed(&world), 0);
    assert_eq!(logger::errand::bed_offer(&world, 0), Some(logger::errand::BedOffer::FeeShort(1_000)));
    let mut events = Vec::new();
    assert_eq!(projects::take_from_bed(&mut world, &mut events), 0);
    assert_eq!(events, [Event::SiteRefused { project: Project::Church }]);
    world.money = 1_000;
    assert_eq!(projects::on_bed(&world), 1);
    assert_eq!(projects::take_from_bed(&mut world, &mut Vec::new()), 1);
    assert_eq!(world.projects.framed, Some(Project::Church));
    assert_eq!(world.money, world.tuning.projects.church_pay);
    world.check_invariants().unwrap();
}

#[test]
fn the_plan_s_check_the_church_stands_and_its_bell_rings_at_dawn_and_dusk() {
    let mut world = in_zone();
    all_but_a_pine(&mut world);
    world.money = 1_000;
    world.carry = Some(log(&mut world, Species::Pine, 8));
    no_calls(press(&mut world, A));
    press(&mut world, A);
    assert_eq!(world.projects.framed, Some(Project::Church));
    // Framed, no bell yet.
    let [dusk, _, dawn, _] = world.tuning.clock.bounds();
    world.clock.tick = dusk - 1;
    let rung = |events: &[Event]| events.iter().filter(|event| matches!(event, Event::ChurchBell { .. })).count();
    assert_eq!(rung(&held(&mut world, Input::NONE, 300)), 0);
    mornings(&mut world, 1);
    assert!(projects::built(&world, Project::Church));
    // Dawn: three strokes, where it hangs, heard from there.
    world.clock.tick = dawn - 1;
    let events = held(&mut world, Input::NONE, projects::BELL_STROKES * projects::BELL_EVERY + 10);
    assert_eq!(rung(&events), projects::BELL_STROKES as usize, "{events:?}");
    let bell = projects::bell(&world.town.map).unwrap();
    let stroke = events.iter().find(|event| matches!(event, Event::ChurchBell { .. })).unwrap();
    assert_eq!(*stroke, Event::ChurchBell { x: bell.x, y: bell.y });
    assert_eq!(sound::of(stroke), Some("church_bell"));
    assert_eq!(sound::at(stroke), Some((bell.x, bell.y)));
    // And dusk the next day; none through the day between.
    world.clock.tick = 60 * 60;
    assert_eq!(rung(&held(&mut world, Input::NONE, 600)), 0);
    world.clock.tick = dusk - 1;
    assert_eq!(rung(&held(&mut world, Input::NONE, 300)), projects::BELL_STROKES as usize);
    world.check_invariants().unwrap();
}

#[test]
fn the_morning_it_stands_mabel_and_otto_renew_their_vows_before_its_door_with_the_town_in_its_yard() {
    let world = church_at(0, 60.0);
    assert!(projects::vows_day(&world) && projects::church_day(&world));
    let mut cells = Vec::new();
    for folk in &world.town.folk {
        let want = match folk.who {
            Who::Mabel => Spot::Vows(0),
            Who::Otto => Spot::Vows(1),
            Who::June => Spot::Yard(0),
            Who::Hank => Spot::Yard(1),
            Who::Rosa => Spot::Yard(3),
            Who::Nell => Spot::Yard(5),
            Who::Teo => Spot::Yard(6),
        };
        assert_eq!(folk.goal, want, "{:?}", folk.who);
        assert!(!folk.inside, "{:?} out", folk.who);
        let cell = folk::spot_cell(&world.town.map, folk.who, folk.goal);
        assert!(!world.town.map.is_solid(cell), "{:?} stands on open ground", folk.who);
        assert!(!cells.contains(&cell), "{:?} alone in their place", folk.who);
        cells.push(cell);
        assert!(folk::lines(&world, folk.who).first() == Some(&projects::church_line(&world, folk.who)));
    }
    // No one stands right before the two of them, who are seen over the rest.
    let cell_of = |who: Who| folk::spot_cell(&world.town.map, who, projects::church_spot(&world, who));
    for couple in [Who::Mabel, Who::Otto] {
        assert!(Who::ALL.into_iter().all(|who| who == couple || cell_of(who).col != cell_of(couple).col), "before {couple:?}");
    }
    assert_eq!(Spot::Vows(0).facing(), Facing::Right);
    assert_eq!(Spot::Vows(1).facing(), Facing::Left);
    // Each walks there from their door.
    for who in Who::ALL {
        let home = folk::home_door(&world.town.map, who.home());
        let spot = folk::spot_cell(&world.town.map, who, projects::church_spot(&world, who));
        assert!(!folk::route(&world.town.map, home, spot).is_empty(), "{who:?} reaches the church");
    }
    // They stay past an ordinary church morning's end, until noon, and then
    // go back to their day.
    let late = church_at(0, projects::VOWS_UNTIL - 1.0);
    assert!(late.town.folk.iter().all(|folk| matches!(folk.goal, Spot::Yard(_) | Spot::Vows(_))));
    let after = church_at(0, projects::VOWS_UNTIL + 1.0);
    for folk in &after.town.folk {
        assert!(!matches!(folk.goal, Spot::Yard(_) | Spot::Vows(_)), "{:?}", folk.who);
    }
}

#[test]
fn every_seventh_morning_after_the_town_gathers_in_the_yard_and_two_days_after_show_night_once_the_market_is_back() {
    // Once the logger has been to the vows, the day the church stood here.
    let been = |offset: u32, seconds: f32| {
        let mut world = church_at(0, seconds);
        projects::keep_vows(&mut world);
        world.clock.day += offset;
        world.town.folk = folk::settle(&world, world.clock.tick);
        world.check_invariants().unwrap();
        world
    };
    let world = been(7, 60.0);
    assert!(projects::church_day(&world) && !projects::vows_day(&world));
    assert!(world.town.folk.iter().all(|folk| folk.goal == Spot::Yard(folk.who as u8)));
    let after = been(7, projects::CHURCH_UNTIL + 1.0);
    assert!(!after.town.folk.iter().any(|folk| matches!(folk.goal, Spot::Yard(_))), "an ordinary morning ends sooner");
    for offset in 1..7 {
        assert!(!projects::church_day(&been(offset, 60.0)), "not {offset} days after");
    }
    // The market back: five days after market day, never on it nor on show
    // night.
    let mut world = church_at(0, 60.0);
    world.quests.done.push(Quest::Market);
    world.quests.market_from = world.clock.day + 1;
    world.projects.built.retain(|&(project, _)| project != Project::Church);
    world.projects.built.push((Project::Church, world.clock.day - 1));
    world.projects.vows = Some(world.clock.day - 1);
    let market = world.quests.market_from;
    for day in market..market + 21 {
        world.clock.day = day;
        let church = projects::church_day(&world);
        assert_eq!(church, (day - market) % 7 == projects::CHURCH_AFTER_MARKET, "day {day}");
        assert!(!(church && logger::quests::market_day(&world)), "day {day}");
        assert!(!(church && projects::show_night(&world)), "day {day}");
    }
}

#[test]
fn the_church_is_drawn_as_its_fenced_lot_until_it_stands_and_kept_in_a_save() {
    let mut world = world_at("homes_built");
    assert_eq!(projects::look(&world, Project::Church), (projects::CHURCH, projects::LOT_FRAME));
    assert_eq!(draw_list(&world).tagged(projects::LOT_TAG).count(), Project::ALL.len());
    world.projects.built.push((Project::Church, world.clock.day));
    let save = world.save().expect("the game saves");
    let loaded = World::load(1, common::tuning_at("homes_built"), &save).unwrap();
    assert_eq!(loaded.projects, world.projects);
    assert_eq!(projects::look(&loaded, Project::Church), (projects::CHURCH, projects::STANDING_FRAME));
}

/// The logger before Mabel at the church's door, facing her, on the morning
/// of the vows.
fn before_mabel(world: &mut World) {
    let at = folk::spot_cell(&world.town.map, Who::Mabel, Spot::Vows(0));
    world.player = Player::on_cell(&world.town.map, Cell::new(at.col - 1, at.row));
    world.player.facing = Facing::Right;
    assert_eq!(folk::ahead(world), Some(folk::Listener::Folk(Who::Mabel)));
}

/// What the talk box says, in one line.
fn said(world: &World) -> String {
    world.town.talk.expect("the talk box is open").text(world)
}

#[test]
fn the_town_waits_every_morning_until_the_logger_has_been_to_the_vows() {
    // The last part in, Mabel asks the logger to come.
    let mut world = in_zone();
    all_but_a_pine(&mut world);
    world.money = 1_000;
    world.carry = Some(log(&mut world, Species::Pine, 8));
    no_calls(press(&mut world, A));
    assert_eq!(said(&world), "All of it, and the bell paid for! Come by in the morning, dear.");
    press(&mut world, A);
    assert!(!projects::vows_wait(&world), "not before it stands");
    // Two mornings gone by elsewhere, and the third they are there again.
    for morning in 1..=3 {
        mornings(&mut world, 1);
        assert!(projects::vows_wait(&world) && projects::vows_day(&world), "morning {morning}");
        world.clock.tick = 60 * 60;
        world.town.folk = folk::settle(&world, world.clock.tick);
        assert!(world.town.folk.iter().all(|folk| matches!(folk.goal, Spot::Yard(_) | Spot::Vows(_))), "morning {morning}");
        if morning < 3 {
            // Of an afternoon they say that there is another.
            world.clock.tick = (projects::VOWS_UNTIL * 60.0) as u32 + 60;
            assert!(!projects::before_noon(&world));
            for who in [Who::Mabel, Who::Otto] {
                assert_eq!(folk::lines(&world, who).first().copied(), projects::waiting_line(who));
            }
            assert!(!folk::lines(&world, Who::June).contains(&projects::church_line(&world, Who::June)));
        }
    }
    // Someone else in the yard is not the vows; Mabel at the door is, an ask
    // of hers taken or not.
    world.quests.taken.push(Quest::Kneeler);
    assert!(!projects::at_vows(&world, Who::June));
    world.town.day = world.clock.day;
    before_mabel(&mut world);
    let events = no_calls(press(&mut world, A));
    assert!(events.contains(&Event::Talked { who: Who::Mabel, line: 0 }), "{events:?}");
    assert_eq!(said(&world), "Forty years today, dear. And a church to say it in. Stay for it!");
    assert_eq!(world.projects.vows, Some(world.clock.day));
    assert!(projects::vows_day(&world) && !projects::vows_wait(&world), "the rest of the morning is theirs still");
    world.check_invariants().unwrap();
    // Asked again, she speaks of her stool.
    press(&mut world, A);
    press(&mut world, A);
    assert_eq!(said(&world), Quest::Kneeler.waiting());
    press(&mut world, A);
    // The next morning is an ordinary one.
    mornings(&mut world, 1);
    assert!(!projects::vows_day(&world) && !projects::church_day(&world));
    world.clock.tick = 60 * 60;
    world.town.folk = folk::settle(&world, world.clock.tick);
    assert!(!world.town.folk.iter().any(|folk| matches!(folk.goal, Spot::Yard(_) | Spot::Vows(_))));
}

/// What a save made before D113 has of the town's projects.
#[derive(serde::Serialize)]
struct OldProjects {
    built: Vec<(Project, u32)>,
}

#[derive(serde::Serialize)]
struct Old {
    day: u32,
    projects: OldProjects,
}

#[test]
fn a_save_with_the_church_standing_finds_the_town_waiting_and_one_kept_after_the_vows_does_not() {
    // A save made before the vows were kept has no word of them.
    let mut world = world_at("church_built");
    world.clock.day += 9;
    let built = world.projects.built.clone();
    let old = Old { day: world.clock.day, projects: OldProjects { built } };
    let mut loaded = World::load(1, common::tuning_at("clearing"), &Save::of(&old)).unwrap();
    assert!(projects::vows_wait(&loaded) && projects::vows_day(&loaded));
    held(&mut loaded, Input::NONE, 2);
    let shown = tips::shown(&loaded).map(|hints| line(&hints)).unwrap_or_default();
    assert_eq!(shown, "The church stands: they wait for you");
    // Said once that morning.
    let steps = (loaded.tuning.hud.tip_seconds * 60.0) as u32;
    held(&mut loaded, Input::NONE, steps + 2);
    assert_eq!(tips::shown(&loaded), None);
    // After the vows, a save keeps that they were.
    projects::keep_vows(&mut world);
    let kept = save::kept(&world);
    let loaded = World::load(1, common::tuning_at("clearing"), &Save::of(&kept)).unwrap();
    assert_eq!(loaded.projects.vows, Some(world.clock.day));
    assert!(!projects::vows_wait(&loaded));
}

#[test]
fn walked_to_from_the_lane_otto_is_talked_to_past_the_others() {
    let mut world = world_at("church_built");
    held(&mut world, common::DOWN, 24);
    held(&mut world, common::LEFT, 90);
    let events = no_calls(press(&mut world, A));
    assert!(events.contains(&Event::Talked { who: Who::Otto, line: 0 }), "{:?} {events:?}", world.player.feet());
    assert_eq!(said(&world), "Forty years. Thought I'd built the surprise. You built the church.");
    assert!(!projects::vows_wait(&world));
}

#[test]
fn no_pine_stands_before_the_churchs_door() {
    let world = world_at("church_built");
    let yard: Vec<Rect> = (Who::ALL.into_iter())
        .map(|who| world.town.map.cell_rect(folk::spot_cell(&world.town.map, who, projects::church_spot(&world, who))))
        .collect();
    // A pine's crown is 27 pixels up from its trunk's cell and 8 to each side
    // of its middle.
    for pine in world.town.map.spawns_of("pine") {
        let trunk = world.town.map.cell_rect(pine);
        let crown = Rect::new(trunk.center().x - 8.0, trunk.bottom() - 27.0, 16.0, 27.0);
        for cell in &yard {
            // Their face, over the feet in the middle of their cell.
            let face = Rect::new(cell.center().x - 4.0, cell.bottom() - 16.0, 8.0, 8.0);
            assert!(!(crown.overlaps(face) && trunk.bottom() > cell.bottom()), "the pine at {pine:?} hides a face at {cell:?}");
        }
    }
}
