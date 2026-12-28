//! The town's people and homes (D54): the town two screens wide with its square
//! and four homes; each person's day, at home at night and out to their spots
//! by day, every spot on a way from their door and no two bound for one at
//! once; walking round what is solid, waiting for the logger and never walked
//! through; talking with `a` and the notice board; the homes' windows and the
//! square's lamps at night; and the square drawn in order.

use crate::common;

use common::{A, B, UP, draw_list, held, index_of, no_calls, press, world_at};
use engine::prelude::*;
use logger::clock::{HOME_WINDOW_TAG, PANE_TAG, STREET_LAMP_TAG};
use logger::folk::{
    self, BOX_COLUMNS, FOLK_TAG, Listener, SIT_FRAME, Say, Spot, TALK_ID, Who, feet_in, goal_at, route, spot_cell,
};
use logger::hud::{HUD_TAG, hints, line};
use logger::town::{self, HOME_TAG, HOMES, PROP_TAG};
use logger::{Event, Facing, Player, Store, World};

fn bar(world: &World) -> String {
    line(&hints(world))
}

fn person(world: &World, who: Who) -> &folk::Folk {
    (world.town.folk.iter().find(|folk| folk.who == who)).expect("everyone is in the town")
}

fn steps(seconds: f32) -> u32 {
    (seconds * 60.0).round() as u32
}

#[test]
fn the_town_is_two_screens_wide_with_its_square_four_homes_and_the_shops_east() {
    let world = world_at("town");
    let map = &world.town.map;
    // Two screens wide, and taller since its land grew south (D88).
    assert_eq!((map.width(), map.height()), (80, 41));
    let count = |spawn: &str| map.spawns_of(spawn).count();
    for home in 1..=HOMES {
        assert_eq!(count(&format!("home_{home}")), 1, "home_{home}");
    }
    for (spawn, n) in [("old_tree", 1), ("well", 1), ("board", 1), ("bench", 3), ("seat", 3), ("lamp", 4)] {
        assert_eq!(count(spawn), n, "{spawn}");
    }
    // The shop street keeps the east half, with the way in and out.
    for store in Store::TOWN {
        let cell = map.spawns_of(store.spawn()).next().unwrap();
        assert!(cell.col >= 40, "{store:?} at {cell:?}");
    }
    assert!(map.spawns_of(town::EAST).all(|cell| cell.col == 79));
    // The square's things stand on solid cells, paved like it.
    for spawn in ["old_tree", "well", "board", "bench", "lamp"] {
        for cell in map.spawns_of(spawn) {
            assert_eq!(map.kind(cell), Some("fixture"), "{spawn} at {cell:?}");
            assert!(map.is_solid(cell));
        }
    }
    // The town fits the map screen west of the homestead's map.
    let at = logger::overview::town_at(&world);
    assert!(at.x >= logger::overview::PANEL.x, "the town's box at {at:?}");
}

/// The town as each kind of day finds it (D57): with no ask done; with every
/// ask done, on an ordinary day, on one of Hank's boat days and on market day;
/// and with the stage standing, on its show night (D88).
fn every_kind_of_day() -> Vec<World> {
    let mut market = world_at("market");
    assert!(logger::quests::market_day(&market));
    market.check_invariants().unwrap();
    let mut done = market.clone();
    done.clock.day += 1;
    assert!(!logger::quests::market_day(&done));
    let mut boat = done.clone();
    while !folk::boat_day(&boat) || logger::quests::market_day(&boat) {
        boat.clock.day += 1;
    }
    if folk::boat_day(&done) {
        done.clock.day = boat.clock.day + 1;
        while folk::boat_day(&done) || logger::quests::market_day(&done) {
            done.clock.day += 1;
        }
    }
    market.clock.tick = 0;
    let mut show = world_at("stage_built");
    show.clock.tick = 0;
    assert!(logger::projects::show_night(&show));
    // Down the lane (D88, M18b): Nell and Teo moved in, on an ordinary day,
    // a market day and a show night.
    let lane = world_at("homes_built");
    let mut lane_market = lane.clone();
    lane_market.quests.done.push(logger::quests::Quest::Market);
    lane_market.quests.market_from = lane_market.clock.day;
    let mut lane_show = lane.clone();
    lane_show.projects.built.retain(|(project, _)| *project != logger::projects::Project::Stage);
    lane_show.projects.built.push((logger::projects::Project::Stage, lane_show.clock.day));
    assert!(logger::projects::show_night(&lane_show));
    vec![world_at("town"), done, boat, market, show, lane, lane_market, lane_show]
}

/// Who lives in the town in `world`: everyone but the neighbours down the
/// lane yet to move in (D88).
fn living(world: &logger::World) -> Vec<Who> {
    (Who::ALL.into_iter()).filter(|&who| logger::projects::moved_in(world, who)).collect()
}

#[test]
fn every_spot_of_each_day_is_on_a_way_from_their_door() {
    for world in every_kind_of_day() {
        let map = &world.town.map;
        for who in living(&world) {
            let door = spot_cell(map, who, Spot::Home);
            assert!(!map.is_solid(door), "{who:?}'s door {door:?}");
            let day = folk::day(&world, who);
            assert_eq!(day.first().map(|(at, spot)| (*at, *spot)), Some((0.0, Spot::Home)), "{who:?} wakes at home");
            assert_eq!(day.last().map(|(_, spot)| *spot), Some(Spot::Home), "{who:?} ends the day at home");
            let dusk = world.tuning.clock.day;
            assert!(day.last().unwrap().0 >= dusk - 15.0, "{who:?} goes home at dusk");
            for &(_, spot) in &day {
                let to = spot_cell(map, who, spot);
                assert!(!map.is_solid(to), "{who:?}'s {spot:?} at {to:?}");
                let way = route(map, door, to);
                assert_eq!(way.first(), Some(&door));
                assert_eq!(way.last(), Some(&to), "no way from {who:?}'s door to {spot:?}");
                for pair in way.windows(2) {
                    let (a, b) = (pair[0], pair[1]);
                    assert_eq!(a.col.abs_diff(b.col) + a.row.abs_diff(b.row), 1);
                    assert!(!map.is_solid(b));
                }
            }
        }
    }
}

#[test]
fn no_two_are_bound_for_one_spot_at_once_but_home() {
    for world in every_kind_of_day() {
        for tick in (0..world.tuning.clock.length()).step_by(60) {
            let goals: Vec<(Who, Cell)> = (Who::ALL.into_iter())
                .filter(|&who| goal_at(&world, who, tick) != Spot::Home)
                .map(|who| (who, spot_cell(&world.town.map, who, goal_at(&world, who, tick))))
                .collect();
            for (index, (who, cell)) in goals.iter().enumerate() {
                for (other, theirs) in &goals[index + 1..] {
                    assert_ne!(cell, theirs, "{who:?} and {other:?} at {tick}");
                }
            }
        }
    }
}

#[test]
fn at_morning_all_are_home_and_by_mid_morning_each_is_at_their_first_spot() {
    let mut world = world_at("town");
    assert_eq!(world.clock.tick, 0);
    assert!(world.town.folk.iter().all(|folk| folk.inside), "all at home at morning");
    assert!(world.town.folk.iter().all(|folk| folk.inside));
    // Out of their doors in turn, and at their spots by 90 s.
    held(&mut world, Input::NONE, steps(90.0));
    for folk in world.town.folk.iter().filter(|folk| living(&world).contains(&folk.who)) {
        let goal = goal_at(&world, folk.who, world.clock.tick);
        assert_ne!(goal, Spot::Home);
        assert!(!folk.inside, "{:?} is out", folk.who);
        assert_eq!(folk.goal, goal);
        assert!(folk.path.is_empty(), "{:?} still walking", folk.who);
        assert_eq!(folk.feet, feet_in(&world.town.map, spot_cell(&world.town.map, folk.who, goal)));
    }
    // Mabel at the board faces it; Rosa sits on her bench.
    assert_eq!(person(&world, Who::Mabel).goal, Spot::Board);
    assert!(person(&world, Who::Rosa).sitting());
    assert_eq!(person(&world, Who::Rosa).frame(16, 30), SIT_FRAME);
}

#[test]
fn at_dusk_they_go_home_and_their_windows_light_with_the_lamps() {
    let mut world = world_at("square");
    // By day no lamp or window is lit.
    let list = draw_list(&world);
    assert!(list.tagged(HOME_WINDOW_TAG).next().is_none() && list.tagged(PANE_TAG).next().is_none() && list.tagged(STREET_LAMP_TAG).next().is_none());
    // A little before the first goes home, then well into the night.
    world.clock.tick = steps(585.0);
    held(&mut world, Input::NONE, steps(80.0));
    assert!(world.town.folk.iter().all(|folk| folk.inside), "everyone is in at night");
    for home in 0..HOMES {
        assert!(town::home_lit(&world, home), "home {home}");
    }
    let list = draw_list(&world);
    assert_eq!(list.tagged(HOME_WINDOW_TAG).count(), 2 * HOMES);
    assert!(list.tagged(PANE_TAG).count() >= 16 * HOMES, "eight panes a home, each with its gleam");
    assert_eq!(list.tagged(STREET_LAMP_TAG).count(), 4);
    assert!(list.tagged(FOLK_TAG).next().is_none(), "no one out at night");
    // The next morning, slept or not, they are at home and come out again.
    let length = world.tuning.clock.length();
    let left = length - world.clock.tick;
    held(&mut world, Input::NONE, left + steps(90.0));
    assert_eq!(world.clock.day, 2);
    assert!(world.town.folk.iter().filter(|folk| living(&world).contains(&folk.who)).all(|folk| !folk.inside));
}

#[test]
fn a_person_waits_a_moment_for_the_logger_in_their_way_then_goes_round() {
    let mut world = world_at("town");
    let map = world.town.map.clone();
    let door = spot_cell(&map, Who::Hank, Spot::Home);
    let pond = spot_cell(&map, Who::Hank, Spot::Pond);
    let way = route(&map, door, pond);
    let block = way[6];
    world.player = Player::on_cell(&map, block);
    let me = world.player.body.rect();
    let (mut waited, mut most) = (0, 0);
    for _ in 0..steps(70.0) {
        held(&mut world, Input::NONE, 1);
        let hank = person(&world, Who::Hank);
        assert!(hank.inside || !hank.body().overlaps(me), "Hank walked into the logger");
        if hank.waited > 0 {
            waited += 1;
        }
        most = most.max(hank.waited);
    }
    assert!(waited > 0, "Hank never waited");
    assert!(most <= folk::WAIT, "Hank waited {most} steps at once");
    // Round the logger, still standing there, to the pond.
    let hank = person(&world, Who::Hank);
    assert!(hank.path.is_empty(), "Hank is still on his way: {:?}", hank.path);
    assert_eq!(hank.feet, feet_in(&map, pond));
}

#[test]
fn the_logger_cannot_walk_through_a_person() {
    let mut world = world_at("square");
    let mabel = person(&world, Who::Mabel).body();
    assert!(!mabel.overlaps(world.player.body.rect()));
    held(&mut world, UP, 30);
    assert!(!mabel.overlaps(world.player.body.rect()), "walked into Mabel");
    assert!(world.player.body.rect().y - mabel.bottom() < 2.0, "the logger stands right below her");
}

#[test]
fn a_facing_someone_talks_a_line_at_a_time_and_a_or_b_closes_it() {
    let mut world = world_at("square");
    assert_eq!(folk::ahead(&world), Some(Listener::Folk(Who::Mabel)));
    assert_eq!(bar(&world), "Z talk");
    let events = no_calls(press(&mut world, A));
    let first = world.town.talk.expect("the talk box is open");
    let face = |world: &World| {
        draw_list(world).commands().iter().any(|c| matches!(&c.op, Op::Sprite { name, .. } if **name == *Who::Mabel.face()))
    };
    assert!(face(&world), "her face is on the box");
    let Say::Line(line) = first.say else { panic!("{first:?} is not a line") };
    assert_eq!(events, [Event::Talked { who: Who::Mabel, line }]);
    assert_eq!(first.title(), "Mabel");
    assert_eq!(first.text(&world), folk::lines(&world, Who::Mabel)[line as usize]);
    assert_eq!(bar(&world), "Z ok");
    // The box over the hint bar, with her name and the line.
    let list = draw_list(&world);
    let texts: Vec<String> = (list.commands().iter())
        .filter(|command| command.tag.is_some_and(|tag| tag.kind == HUD_TAG && tag.id == TALK_ID))
        .filter_map(|command| match &command.op {
            Op::Text { text, .. } => Some(text.clone()),
            _ => None,
        })
        .collect();
    assert_eq!(texts[0], "Mabel");
    assert_eq!(texts[1..].join(" "), first.text(&world));
    // While it is open the logger stands, whatever is held.
    let feet = world.player.feet();
    held(&mut world, UP, 20);
    assert_eq!(world.player.feet(), feet);
    // `a` closes it, and the next talk is her next line.
    held(&mut world, Input::NONE, 1);
    assert!(no_calls(press(&mut world, A)).is_empty());
    assert!(world.town.talk.is_none());
    let events = no_calls(press(&mut world, A));
    let second = world.town.talk.expect("open again");
    let next = (line + 1) % folk::lines(&world, Who::Mabel).len() as u32;
    assert_eq!(second.say, Say::Line(next));
    assert_eq!(events, [Event::Talked { who: Who::Mabel, line: next }]);
    // And `b` closes it too.
    press(&mut world, B);
    assert!(world.town.talk.is_none());
    assert_eq!(bar(&world), "Z talk");
}

#[test]
fn someone_talked_to_stops_and_faces_the_logger_then_turns_back() {
    let mut world = world_at("square");
    let map = world.town.map.clone();
    let well = spot_cell(&map, Who::Otto, Spot::Well);
    assert_eq!(person(&world, Who::Otto).feet, feet_in(&map, well));
    world.player = Player::on_cell(&map, Cell::new(well.col, well.row + 1));
    world.player.facing = Facing::Up;
    held(&mut world, Input::NONE, 1);
    assert_eq!(folk::ahead(&world), Some(Listener::Folk(Who::Otto)));
    press(&mut world, A);
    held(&mut world, Input::NONE, 30);
    assert_eq!(person(&world, Who::Otto).facing, Facing::Down);
    press(&mut world, A);
    held(&mut world, Input::NONE, 2);
    assert_ne!(person(&world, Who::Otto).facing, Facing::Down);
}

#[test]
fn facing_the_notice_board_a_opens_its_asks() {
    let mut world = world_at("square");
    let front = (world.town.map.spawns_of(folk::BOARD_FRONT).next()).expect("the board has a front");
    world.player = Player::on_cell(&world.town.map, front);
    world.player.facing = Facing::Up;
    // Nobody is at the board mid-morning (Mabel has gone to her bench).
    assert_eq!(folk::ahead(&world), Some(Listener::Board));
    assert_eq!(bar(&world), "Z read");
    assert_eq!(no_calls(press(&mut world, A)), [Event::ReadBoard]);
    assert_eq!(world.menu.map(|menu| menu.store), Some(logger::Store::Board));
    assert!(world.town.talk.is_none());
    // Facing away, it is not read.
    press(&mut world, B);
    assert!(world.menu.is_none());
    world.player.facing = Facing::Down;
    assert_eq!(folk::ahead(&world), None);
}

#[test]
fn every_line_fits_the_talk_box() {
    for who in Who::ALL {
        for text in who.lines().iter().map(|(text, _)| *text).chain([who.market_line()]) {
            let lines = folk::wrap(text, BOX_COLUMNS);
            assert!(lines.len() <= 2 && lines.iter().all(|l| l.len() <= BOX_COLUMNS), "{who:?}: {text}");
        }
    }
    for quest in logger::quests::Quest::ALL {
        for text in [quest.waiting(), quest.thanks(), quest.remembered()] {
            let lines = folk::wrap(text, BOX_COLUMNS);
            assert!(lines.len() <= 2 && lines.iter().all(|l| l.len() <= BOX_COLUMNS), "{quest:?}: {text}");
        }
    }
}

#[test]
fn the_square_is_drawn_its_homes_things_and_folk_sorted_by_their_feet() {
    let world = world_at("square");
    let list = draw_list(&world);
    for home in 0..HOMES as u32 {
        index_of(&list, HOME_TAG, home);
    }
    assert_eq!(list.tagged(PROP_TAG).count(), town::props(&world.town.map).len());
    assert_eq!(town::props(&world.town.map).len(), 11);
    // Everyone is out mid-morning, each drawn once, after every shadow.
    assert_eq!(list.tagged(FOLK_TAG).count(), living(&world).len());
    assert_eq!(living(&world).len(), 5, "no one down the lane yet");
    let last_shadow = (list.commands().iter())
        .rposition(|command| command.tag.is_some_and(|tag| tag.kind.ends_with("shadow")))
        .unwrap();
    let mabel = index_of(&list, FOLK_TAG, 0);
    assert!(last_shadow < mabel);
    // Mabel sits on her bench, drawn over it; the logger, below her, after her.
    let bench = (town::props(&world.town.map).iter()).position(|prop| prop.sprite == "bench").unwrap();
    assert!(index_of(&list, PROP_TAG, bench as u32) < mabel);
    assert!(mabel < index_of(&list, logger::PLAYER_TAG, 0));
}

#[test]
fn the_townsfolk_keep_their_day_while_the_logger_is_at_home() {
    let mut world = world_at("west_road");
    held(&mut world, Input::NONE, steps(90.0));
    assert!(!town::here(&world));
    for folk in world.town.folk.iter().filter(|folk| living(&world).contains(&folk.who)) {
        assert!(!folk.inside && folk.path.is_empty(), "{:?}", folk.who);
    }
}

#[test]
fn at_their_spots_they_have_something_in_hand_and_on_the_way_nothing() {
    let shown = |world: &World, who: Who| {
        let index = world.town.folk.iter().position(|folk| folk.who == who).expect("one of them") as u32;
        let list = draw_list(world);
        let found = (list.commands().iter())
            .find(|command| command.tag.is_some_and(|tag| tag.kind == folk::PROP_TAG && tag.id == index))
            .map(|command| command.op.clone());
        found.map(|op| match op {
            Op::Sprite { name, .. } => name,
            _ => panic!("it is a sprite"),
        })
    };
    let mut world = world_at("square");
    assert_eq!(person(&world, Who::Hank).goal, Spot::Pond);
    for _ in 0..steps(8.0) {
        held(&mut world, Input::NONE, 1);
        assert_eq!(shown(&world, Who::Hank), Some("prop_rod"), "his eyes stay on the float");
    }
    let holes = |world: &World| draw_list(world).tagged(folk::HOLE_TAG).count();
    assert!(holes(&world) > 0, "winter's, down a hole in the ice");
    let mut summer = world.clone();
    logger::scenarios::in_season(&mut summer, logger::seasons::Season::Summer);
    assert_eq!(holes(&summer), 0, "summer's in the water");
    assert_eq!(shown(&world, Who::Rosa), Some("prop_whittle"), "on her bench");
    assert_eq!(shown(&world, Who::Otto), Some("prop_pail"), "at the well");
    let hank = world.town.folk.iter_mut().find(|folk| folk.who == Who::Hank).expect("Hank");
    hank.path = vec![Cell::new(0, 0)];
    assert_eq!(shown(&world, Who::Hank), None, "walking off, the rod is put away");
    // In fall's rain everyone about keeps under an umbrella but whoever fishes.
    let mut world = world_at("square");
    world.clock.day = 16;
    assert_eq!(logger::seasons::weather(&world), logger::seasons::Weather::Rain);
    held(&mut world, Input::NONE, 2);
    for folk in world.town.folk.iter().filter(|folk| folk.about() && folk.who != Who::Hank) {
        assert_eq!(shown(&world, folk.who), Some("prop_umbrella"), "{:?}", folk.who);
    }
}
