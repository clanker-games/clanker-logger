//! Quests (D55, D57): the townsfolk's asks on the notice board, taken there, up
//! to three at once; what they ask for handed to the one who asked, who pays,
//! thanks the logger and remembers it in place of the line that hinted at it,
//! or says what they still hope for; each person's chain of asks, the maple
//! ones posted once maple is known; logs taken from stock and the clock's fee;
//! what each ask done puts in the town, the cells it makes solid and the days
//! it changes; market day; and what is taken and done kept in a save.

use crate::common;

use common::{A, DOWN, draw_list, held, no_calls, press, world_at};
use engine::prelude::*;
use logger::folk::{self, BOAT_TAG, Say, Spot, Who};
use logger::hud::{hints, line};
use logger::menu::{self, ABOUT_LINES, COLUMNS, lines};
use logger::quests::{self, MARKET_EVERY, MAX_TAKEN, Quest, Want};
use logger::town::{self, CHANGE_TAG, HANDS_TAG};
use logger::{Event, Facing, Good, Piece, Player, Species, Store, World, workshop};

fn bar(world: &World) -> String {
    line(&hints(world))
}

/// The board's menu open from `asks`, as it is drawn.
fn board_open(world: &mut World) {
    assert_eq!(no_calls(press(world, A)), [Event::ReadBoard]);
    assert_eq!(world.menu.map(|menu| menu.store), Some(Store::Board));
}

/// `world` with `done` done, the town reshaped and the townsfolk settled to
/// the day as it is now.
fn with_done(mut world: World, done: &[Quest]) -> World {
    world.quests.done.extend_from_slice(done);
    if done.contains(&Quest::Market) {
        world.quests.market_from = world.clock.day + 1;
    }
    town::reshape(&mut world);
    world.town.folk = folk::settle(&world, world.clock.tick);
    world.check_invariants().unwrap();
    world
}

/// The logger in `cell` of the town, facing `facing`.
fn stand(world: &mut World, cell: Cell, facing: Facing) {
    world.player = Player::on_cell(&world.town.map, cell);
    world.player.facing = facing;
}

/// A piece of stock: `species`, `half_meters` long.
fn piece(world: &mut World, species: Species, half_meters: u32) -> Piece {
    Piece { id: world.ids.next_id(), species, tree: 0, half_meters, crown: false }
}

#[test]
fn the_board_lists_the_first_ask_of_each_with_their_pay_and_note() {
    let mut world = world_at("asks");
    board_open(&mut world);
    let shown = lines(&world);
    assert_eq!(shown[0].split_whitespace().next(), Some("NOTICES"));
    assert_eq!(shown[1], "Asks, 0/3 taken");
    assert_eq!(quests::board(&world), [Quest::Kneeler, Quest::Window, Quest::PondStool, Quest::Bench, Quest::Garden]);
    assert_eq!(shown[2], "> Mabel 1 Stool       $70");
    assert_eq!(shown[3], "  June  1 Birdhouse   $40");
    // The note of the ask picked at the foot.
    assert_eq!(menu::about(&world), menu::wrap(Quest::Kneeler.note(), COLUMNS));
    assert_eq!(bar(&world), "Z take  ^v pick  X close");
}

#[test]
fn a_takes_an_ask_up_to_three_and_a_fourth_is_refused() {
    let mut world = world_at("asks");
    board_open(&mut world);
    for (row, quest) in [Quest::Kneeler, Quest::Window, Quest::PondStool].into_iter().enumerate() {
        if row > 0 {
            press(&mut world, DOWN);
        }
        assert_eq!(no_calls(press(&mut world, A)), [Event::QuestTaken { quest }]);
    }
    assert_eq!(world.quests.taken, [Quest::Kneeler, Quest::Window, Quest::PondStool]);
    // Taken, a row says how many of its goods the pack holds.
    assert!(lines(&world)[2].ends_with("0/1"), "{:?}", lines(&world));
    assert_eq!(bar(&world), "taken  ^v pick  X close");
    // Pressing again on one taken does nothing.
    assert!(no_calls(press(&mut world, A)).is_empty());
    // The fourth is refused.
    press(&mut world, DOWN);
    assert_eq!(bar(&world), "3 taken  ^v pick  X close");
    assert_eq!(no_calls(press(&mut world, A)), [Event::QuestRefused { quest: Quest::Bench }]);
    assert_eq!(world.quests.taken.len(), MAX_TAKEN);
    assert_eq!(logger::sound::of(&Event::QuestRefused { quest: Quest::Bench }), Some("refused"));
}

#[test]
fn talked_to_with_the_goods_the_one_who_asked_takes_them_pays_and_thanks() {
    let mut world = world_at("delivering");
    let money = world.money;
    assert_eq!(folk::ahead(&world), Some(folk::Listener::Folk(Who::Mabel)));
    assert_eq!(bar(&world), "Z give");
    let hint = "My roses want a proper fence. Fence posts, that's what I need.";
    assert!(folk::lines(&world, Who::Mabel).contains(&hint));
    let events = no_calls(press(&mut world, A));
    assert_eq!(events, [Event::QuestDone { quest: Quest::Fence, pay: 340, money: money + 340 }]);
    assert_eq!(logger::sound::of(&events[0]), Some("bought"));
    assert_eq!(world.money, money + 340);
    assert!(!world.goods.contains(&Good::Posts), "the posts left the pack");
    assert_eq!(world.quests.taken, []);
    assert_eq!(world.quests.done, [Quest::Kneeler, Quest::Fence]);
    let talk = world.town.talk.expect("she says something");
    assert_eq!(talk.say, Say::Thanks(Quest::Fence));
    assert_eq!(talk.text(&world), Quest::Fence.thanks());
    // She remembers it among her lines from now on, in place of the hint.
    let said = folk::lines(&world, Who::Mabel);
    assert_eq!(said.last(), Some(&Quest::Fence.remembered()));
    assert!(!said.contains(&hint));
    // The fence stands round her roses, by the stool of her first ask.
    let fences = |world: &World| town::changes(world).iter().filter(|prop| prop.sprite == "rose_fence").count();
    assert_eq!(fences(&world), 1);
    assert!(draw_list(&world).tagged(CHANGE_TAG).count() >= 2, "the stool and the fence are drawn");
    // Closed, a talk again is her next line, not the thanks again.
    press(&mut world, A);
    press(&mut world, A);
    assert!(matches!(world.town.talk.map(|talk| talk.say), Some(Say::Line(_))));
}

#[test]
fn short_of_the_goods_they_take_what_is_brought_and_hope_for_the_rest() {
    let mut world = world_at("delivering");
    let posts = |count| Some(logger::Armful { good: Good::Posts, count });
    world.arms = posts(2);
    assert_eq!(bar(&world), "Z give");
    let money = world.money;
    let events = no_calls(press(&mut world, A));
    assert_eq!(events, [Event::Given { quest: Quest::Fence, count: 2, given: 2 }]);
    let talk = world.town.talk.expect("she says something");
    assert_eq!(talk.say, Say::Given(Quest::Fence));
    assert_eq!(talk.text(&world), "Thank you! That's 2 of 3. The rest when you can.");
    assert_eq!((world.money, world.arms), (money, None));
    press(&mut world, A);
    // With none in the arms, she says what she still hopes for.
    assert_eq!(bar(&world), "Z talk");
    let events = no_calls(press(&mut world, A));
    assert_eq!(events, [Event::Reminded { who: Who::Mabel, quest: Quest::Fence }]);
    let talk = world.town.talk.expect("she says something");
    assert_eq!(talk.say, Say::Waiting(Quest::Fence));
    assert_eq!(talk.text(&world), Quest::Fence.waiting());
    assert_eq!(world.quests.taken, [Quest::Fence]);
    press(&mut world, A);
    // The last post finishes it.
    world.arms = posts(1);
    let events = no_calls(press(&mut world, A));
    assert!(matches!(events[..], [Event::QuestDone { quest: Quest::Fence, .. }]), "{events:?}");
    assert!(quests::done(&world, Quest::Fence));
}

#[test]
fn someone_else_with_the_goods_in_the_arms_just_talks() {
    let mut world = world_at("delivering");
    world.quests.taken.clear();
    let events = no_calls(press(&mut world, A));
    assert!(matches!(events[..], [Event::Talked { who: Who::Mabel, .. }]), "{events:?}");
    assert_eq!(world.arms.map(|arms| arms.count), Some(3));
}

#[test]
fn each_person_has_a_chain_of_asks_posted_one_after_another_and_maple_once_known() {
    for who in Who::ALL {
        // Otto's and Hank's asks for oak and maple (D87) stand apart.
        let apart = [Quest::Oaks, Quest::Maples];
        let chain: Vec<Quest> = Quest::ALL.into_iter().filter(|quest| quest.giver() == who && !apart.contains(quest)).collect();
        assert!((2..=3).contains(&chain.len()), "{who:?}: {chain:?}");
        // The first stands alone, each next follows the one before.
        let mut order = vec![chain.iter().copied().find(|quest| quest.after().is_none()).expect("a first")];
        while let Some(next) = chain.iter().copied().find(|quest| quest.after() == order.last().copied()) {
            order.push(next);
        }
        assert_eq!(order.len(), chain.len(), "{who:?}'s asks are one chain: {order:?}");
    }
    let mut world = world_at("square");
    world.bought.push(logger::Item::Workshop);
    // Done one at a time, each posts the next of its chain, but those of maple.
    let mut posted = quests::board(&world);
    while let Some(&quest) = posted.first() {
        world.quests.done.push(quest);
        world.check_invariants().unwrap();
        assert!(!quests::board(&world).contains(&quest), "{quest:?} is off the board once done");
        posted = quests::board(&world);
    }
    let left: Vec<Quest> = Quest::ALL.into_iter().filter(|quest| !quests::done(&world, *quest)).collect();
    // And the asks of the neighbours down the lane (D88), not posted until
    // they move in.
    let lane = [Quest::NellPosts, Quest::TeoLogs, Quest::NellTable, Quest::TeoChairs];
    assert_eq!(left[..5], [Quest::Porch, Quest::Boat, Quest::Market, Quest::Oaks, Quest::Maples]);
    assert_eq!(left[5..], lane);
    // Known, maple's are posted, and oak's once oak is.
    world.known.push(Species::Maple);
    let maple = [Quest::Porch, Quest::Boat, Quest::Market, Quest::Maples];
    assert!(maple.iter().all(|quest| quest.wants().0.species() == Species::Maple));
    assert_eq!(quests::board(&world), maple);
    world.known.push(Species::Oak);
    assert_eq!(quests::board(&world), left[..5]);
    // The homes down the lane standing since yesterday, their neighbours
    // moved in, the first of each of their chains is posted.
    world.clock.day += 1;
    world.projects.built.extend([
        (logger::projects::Project::Stage, world.clock.day - 1),
        (logger::projects::Project::HomeWest, world.clock.day - 1),
        (logger::projects::Project::HomeEast, world.clock.day - 1),
    ]);
    assert_eq!(quests::board(&world)[5..], [Quest::NellPosts, Quest::TeoLogs]);
}

#[test]
fn an_ask_for_logs_takes_them_a_piece_at_a_time_and_thanks_for_each() {
    let mut world = with_done(world_at("square"), &[Quest::PondStool]);
    world.quests.taken.push(Quest::Jetty);
    assert_eq!(quests::wanted(Quest::Jetty), "4 pine 3m");
    // Hank on his stool by the pond, the logger beside him on the path.
    let hank = folk::spot_cell(&world.town.map, Who::Hank, Spot::Stool);
    assert_eq!(world.town.folk[Who::Hank as usize].goal, Spot::Stool);
    assert!(world.town.folk[Who::Hank as usize].sitting());
    stand(&mut world, Cell::new(hank.col - 1, hank.row), Facing::Right);
    assert_eq!(folk::ahead(&world), Some(folk::Listener::Folk(Who::Hank)));
    // A piece of 3.5 m is not what he asked for.
    world.carry = Some(piece(&mut world, Species::Pine, 7));
    assert_eq!(bar(&world), "Z talk");
    assert_eq!(no_calls(press(&mut world, A)), [Event::Reminded { who: Who::Hank, quest: Quest::Jetty }]);
    press(&mut world, A);
    // One of 3 m he takes, and waits for the rest.
    world.carry = Some(piece(&mut world, Species::Pine, 6));
    assert_eq!(bar(&world), "Z give");
    assert_eq!(
        no_calls(press(&mut world, A)),
        [Event::Given { quest: Quest::Jetty, count: 1, given: 1 }]
    );
    assert_eq!(world.carry, None);
    assert_eq!(quests::still(&world, Quest::Jetty), 3);
    assert!(world.town.talk.as_ref().unwrap().text(&world).contains("That's 1 of 4."));
    press(&mut world, A);
    for given in 2..=3 {
        world.carry = Some(piece(&mut world, Species::Pine, 6));
        assert_eq!(
            no_calls(press(&mut world, A)),
            [Event::Given { quest: Quest::Jetty, count: 1, given }]
        );
        press(&mut world, A);
    }
    // The fourth finishes it.
    world.carry = Some(piece(&mut world, Species::Pine, 6));
    let money = world.money;
    assert_eq!(
        no_calls(press(&mut world, A)),
        [Event::QuestDone { quest: Quest::Jetty, pay: 180, money: money + 180 }]
    );
    assert!(quests::done(&world, Quest::Jetty));
    assert!(world.quests.given.is_empty());
}

#[test]
fn an_ask_is_left_by_its_givers_door_when_they_are_out() {
    let mut world = with_done(world_at("square"), &[Quest::PondStool]);
    world.quests.taken.push(Quest::Jetty);
    // Hank is out by the pond; the logger stands before his home's door,
    // facing it, a log of what he asked for in their arms.
    assert!(world.town.folk[Who::Hank as usize].about());
    let front = town::home_front(&world.town.map, Who::Hank.home());
    let feet = front.center();
    world.player = Player::standing_at((feet.x as i32, feet.y as i32));
    world.player.facing = Facing::Up;
    world.carry = Some(piece(&mut world, Species::Pine, 6));
    assert_eq!(folk::ahead(&world), Some(folk::Listener::Door(Who::Hank)));
    assert_eq!(bar(&world), "Hank's  Z leave by door");
    assert_eq!(no_calls(press(&mut world, A)), [Event::Given { quest: Quest::Jetty, count: 1, given: 1 }]);
    assert_eq!(world.carry, None);
    let talk = world.town.talk.expect("a note of it");
    assert_eq!((talk.title(), talk.text(&world).as_str()), ("By the door", "Left for Hank: that's 1 of 4."));
    press(&mut world, A);
    // Facing away, or with the wrong length, the door takes nothing.
    world.carry = Some(piece(&mut world, Species::Pine, 7));
    assert_eq!(folk::ahead(&world), None);
    world.carry = Some(piece(&mut world, Species::Pine, 6));
    world.player.facing = Facing::Down;
    assert_eq!(folk::ahead(&world), None);
    world.player.facing = Facing::Up;
    // The rest left, the last of it pays.
    for given in 2..=3 {
        assert_eq!(no_calls(press(&mut world, A)), [Event::Given { quest: Quest::Jetty, count: 1, given }]);
        press(&mut world, A);
        world.carry = Some(piece(&mut world, Species::Pine, 6));
    }
    let money = world.money;
    assert_eq!(no_calls(press(&mut world, A)), [Event::QuestDone { quest: Quest::Jetty, pay: 180, money: money + 180 }]);
    assert!(quests::done(&world, Quest::Jetty));
    let talk = world.town.talk.expect("a note of it");
    assert!(talk.text(&world).contains("the last of it"), "{}", talk.text(&world));
    for row in talk.lines(&world) {
        assert!(row.chars().count() <= folk::BOX_COLUMNS, "{row}");
    }
    // With empty hands it is only Hank's.
    press(&mut world, A);
    assert_eq!(folk::ahead(&world), None);
    assert_eq!(bar(&world), "Hank's");
}

#[test]
fn otto_s_clock_takes_its_post_and_money_toward_its_face() {
    let mut world = with_done(world_at("square"), &[Quest::Garden]);
    world.quests.taken.push(Quest::Clock);
    assert_eq!(quests::wanted(Quest::Clock), "pine 5m +$200");
    let post = piece(&mut world, Species::Pine, 10);
    world.carry = Some(post);
    world.money = 199;
    assert!(!quests::ready(&world, Quest::Clock), "short of the face's money");
    world.money = 250;
    assert!(quests::ready(&world, Quest::Clock));
    let mut events = Vec::new();
    assert!(quests::give(&mut world, Quest::Clock, &mut events));
    assert_eq!(world.money, 250 - 200 + 75);
    assert_eq!(world.carry, None);
    // The clock stands on the square, its cell solid, its hands at the hour.
    let clock = world.town.map.spawns_of("clock").next().unwrap();
    assert!(world.town.map.is_solid(clock));
    assert_eq!(town::hands(logger::clock::hour(&world.tuning.clock, 0)), (6, 0));
    assert_eq!(town::hands(logger::clock::hour(&world.tuning.clock, 300 * 60)), (0, 0));
    assert_eq!(town::hands(logger::clock::hour(&world.tuning.clock, 600 * 60)), (6, 0));
    world.player = Player::on_cell(&world.town.map, Cell::new(clock.col, clock.row + 2));
    world.camera = logger::camera::follow(world.player.feet(), town::map(&world));
    assert_eq!(draw_list(&world).tagged(HANDS_TAG).count(), 2);
    // Otto checks it of a morning, by the well no more.
    assert!(folk::day(&world, Who::Otto).contains(&(45.0, Spot::ClockSide)));
}

#[test]
fn every_ask_done_puts_its_mark_in_the_town_its_cells_made_solid() {
    let world = world_at("market");
    let changes = town::changes(&world);
    let count = |sprite: &str| changes.iter().filter(|prop| prop.sprite == sprite).count();
    // Mabel's, Hank's and June's six stools; Otto's and Rosa's benches; two
    // chairs; a birdhouse by June's window and one by every door; two stalls;
    // the boat at its mooring.
    assert_eq!(count("stool"), 8);
    assert_eq!((count("bench"), count("chair"), count("rose_fence")), (2, 2, 1));
    assert_eq!((count("birdhouse"), count("stall"), count("clock"), count("rowboat")), (5, 2, 1, 1));
    let map = &world.town.map;
    for quest in Quest::ALL {
        for &spawn in town::reshaped(quest) {
            for cell in map.spawns_of(spawn) {
                let kind = map.kind(cell).unwrap();
                match spawn {
                    "jetty" => assert_eq!(kind, "jetty", "{quest:?}'s {cell:?}"),
                    _ => assert!(map.is_solid(cell), "{quest:?}'s {cell:?} is {kind}"),
                }
            }
        }
    }
    // Their shadows first, then each drawn.
    let list = draw_list(&world);
    assert!(list.tagged(CHANGE_TAG).count() > 0);
}

#[test]
fn a_cell_an_ask_makes_solid_waits_for_the_logger_to_step_off_it() {
    let mut world = world_at("square");
    let stool = world.town.map.spawns_of("kneeler").next().unwrap();
    stand(&mut world, stool, Facing::Down);
    world.quests.done.push(Quest::Kneeler);
    town::reshape(&mut world);
    assert!(!world.town.map.is_solid(stool), "not under the logger's feet");
    stand(&mut world, Cell::new(stool.col, stool.row + 2), Facing::Down);
    held(&mut world, Input::NONE, 1);
    assert!(world.town.map.is_solid(stool));
}

#[test]
fn the_asks_done_change_the_townsfolk_s_days() {
    let all: Vec<Quest> = Quest::ALL.to_vec();
    let mut world = with_done(world_at("square"), &all);
    world.clock.day = world.quests.market_from + 1;
    while folk::boat_day(&world) {
        world.clock.day += 1;
    }
    // June teaches among her stools, Hank fishes from his jetty and sits on
    // Rosa's bench, Mabel sits on Otto's on her way home, and with him on the
    // porch at dusk.
    assert!(folk::day(&world, Who::June).contains(&(20.0, Spot::School)));
    assert!(folk::day(&world, Who::Hank).contains(&(10.0, Spot::Jetty)));
    assert!(folk::day(&world, Who::Hank).contains(&(360.0, Spot::SquareSeat)));
    assert!(folk::day(&world, Who::Mabel).contains(&(520.0, Spot::Garden)));
    for (who, seat) in [(Who::Mabel, 0), (Who::Otto, 1)] {
        let day = folk::day(&world, who);
        assert!(day.contains(&(580.0, Spot::Porch(seat))), "{who:?}");
        assert_eq!(day.last(), Some(&(folk::PORCH_UNTIL, Spot::Home)));
    }
    // At dusk the two sit on their chairs, and are in by night.
    world.clock.tick = 590 * 60;
    world.town.day = world.clock.day;
    world.town.folk = folk::settle(&world, world.clock.tick);
    held(&mut world, Input::NONE, 60);
    for who in [Who::Mabel, Who::Otto] {
        let folk = &world.town.folk[who as usize];
        assert!(matches!(folk.goal, Spot::Porch(_)) && folk.sitting(), "{who:?}");
    }
    held(&mut world, Input::NONE, 60 * 60);
    assert!(world.town.folk.iter().all(|folk| folk.inside), "everyone is in at night");
}

#[test]
fn some_mornings_hank_rows_out_in_his_boat_where_no_one_talks_to_him() {
    let all: Vec<Quest> = Quest::ALL.to_vec();
    let mut world = with_done(world_at("square"), &all);
    world.clock.day = world.quests.market_from + 1;
    while !folk::boat_day(&world) || quests::market_day(&world) {
        world.clock.day += 1;
    }
    world.town.folk = folk::settle(&world, world.clock.tick);
    let hank = &world.town.folk[Who::Hank as usize];
    assert_eq!(hank.goal, Spot::Boat);
    assert!(hank.afloat());
    // Drawn in the boat out on the pond, which is not at its mooring.
    let jetty = folk::spot_cell(&world.town.map, Who::Hank, Spot::Jetty);
    stand(&mut world, Cell::new(jetty.col, jetty.row - 1), Facing::Down);
    world.camera = logger::camera::follow(world.player.feet(), town::map(&world));
    let list = draw_list(&world);
    assert_eq!(list.tagged(BOAT_TAG).count(), 1);
    assert!(town::changes(&world).iter().all(|prop| prop.sprite != "rowboat"));
    assert_eq!(folk::ahead(&world), None, "not to be talked to out on the pond");
    // Over the days, one morning in about three.
    let days = (1..=300).filter(|&day| {
        world.clock.day = day;
        folk::boat_day(&world)
    });
    assert!((70..130).contains(&days.count()));
}

#[test]
fn market_day_comes_every_seventh_day_the_town_out_on_the_square() {
    let mut world = with_done(world_at("market"), &[]);
    assert!(quests::market_day(&world));
    // The stalls dressed.
    let stalls: Vec<u32> =
        (town::changes(&world).iter()).filter(|prop| prop.sprite == "stall").map(|prop| prop.frame).collect();
    assert_eq!(stalls, [1, 1]);
    // Everyone out on the square by mid-morning, Rosa at her stall; no one
    // down the lane yet (D88).
    for folk in world.town.folk.iter().filter(|folk| logger::projects::moved_in(&world, folk.who)) {
        assert!(!folk.inside, "{:?}", folk.who);
        assert!(matches!(
            folk.goal,
            Spot::Stall(_)
                | Spot::Seat(_)
                | Spot::Shade
                | Spot::School
                | Spot::Well
                | Spot::ClockSide
                | Spot::Board
                | Spot::SquareSeat
        ));
    }
    assert_eq!(world.town.folk[Who::Rosa as usize].goal, Spot::Stall(0));
    // They say so first.
    assert_eq!(folk::lines(&world, Who::Rosa)[0], Who::Rosa.market_line());
    // The general store pays half again.
    let usual = Good::Stool.recipe(&world.tuning.workshop).pay;
    assert_eq!(workshop::price(&world, Good::Stool), usual * 3 / 2);
    // The next six days are not market days, the seventh is.
    let from = world.clock.day;
    for day in from + 1..from + MARKET_EVERY {
        world.clock.day = day;
        assert!(!quests::market_day(&world), "day {day}");
        assert_eq!(workshop::price(&world, Good::Stool), usual);
        assert!(town::changes(&world).iter().filter(|prop| prop.sprite == "stall").all(|prop| prop.frame == 0));
    }
    world.clock.day = from + MARKET_EVERY;
    assert!(quests::market_day(&world));
}

#[test]
fn rosa_s_tables_bring_the_market_back_the_next_morning() {
    let mut world = with_done(world_at("square"), &[Quest::Bench, Quest::Stalls]);
    world.known.push(Species::Maple);
    world.bought.push(logger::Item::Workshop);
    world.quests.taken.push(Quest::Market);
    world.goods.extend([Good::Table; 2]);
    let day = world.clock.day;
    let mut events = Vec::new();
    quests::deliver(&mut world, Quest::Market, &mut events);
    assert_eq!(world.quests.market_from, day + 1);
    assert!(!quests::market_day(&world), "not today");
    world.clock.day += 1;
    assert!(quests::market_day(&world));
}

#[test]
fn every_note_fits_the_board_every_row_its_columns_and_every_ask_pays_more() {
    let mut world = world_at("asks");
    world.known.push(Species::Maple);
    let tuning = world.tuning.clone();
    for quest in Quest::ALL {
        assert!(menu::wrap(quest.note(), COLUMNS).len() <= ABOUT_LINES, "{quest:?}");
        let (want, count) = quest.wants();
        let worth = match want {
            Want::Goods(good) => count * good.recipe(&tuning.workshop).pay,
            Want::Logs(species, half_meters) | Want::Longer(species, half_meters) => tuning.orders.pay(species, half_meters, count),
        };
        assert!(quest.pay() > worth, "{quest:?} pays {} for {worth}", quest.pay());
        assert!(quests::wanted(quest).len() <= 14, "{quest:?}: {}", quests::wanted(quest));
    }
    // With every ask posted at once, as none is.
    world.quests.done = vec![Quest::Kneeler, Quest::Garden, Quest::Clock, Quest::Window, Quest::Doors];
    world.quests.done.extend([Quest::PondStool, Quest::Jetty, Quest::Bench, Quest::Stalls]);
    board_open(&mut world);
    for row in lines(&world) {
        assert!(row.len() <= COLUMNS, "{row}");
    }
}

#[test]
fn what_is_taken_and_done_is_kept_in_a_save_and_the_town_with_it() {
    let mut world = world_at("delivering");
    press(&mut world, A);
    world.quests.taken.push(Quest::Window);
    world.quests.done.extend([Quest::PondStool, Quest::Jetty]);
    let kept = logger::save::kept(&world);
    assert_eq!(kept.quests, world.quests);
    let loaded = World::load(1, world.tuning.clone(), &Save::of(&kept)).expect("it loads");
    assert_eq!(loaded.quests, world.quests);
    let map = &loaded.town.map;
    assert!(map.is_solid(map.spawns_of("kneeler").next().unwrap()));
    assert!(map.spawns_of("jetty").all(|cell| map.kind(cell) == Some("jetty")));
    loaded.check_invariants().unwrap();
}
