//! The workshop (D53): bought at the warehouse, its lean-to raised west of it
//! and refused on a spot not clear, its own menu at the bench (D69) and its
//! Make tab, a good worked by holding `a` with the best cutting tool, made
//! from the stock onto the shelf, refused short or full, the maple goods once
//! maple is known, an armful taken to town and sold at the general store, kept
//! in a save, and the lean-to drawn. The offcut rack (D69) is in `rack.rs`.

use crate::common;

use common::{A, B, LEFT, RIGHT, UP, at_door, draw_list, held, index_of, no_calls, press, priced};
use engine::prelude::*;
use logger::hud::{hints, line};
use logger::menu::{self, Offer, lines, offer, open_tabs};
use logger::scenarios::{SELLING_ARMFUL, WORKSHOP_STOCK};
use logger::workshop::{self, Good, LEAN_TO_SHADOW_TAG, LEAN_TO_TAG, Refusal};
use logger::{Event, Item, Piece, Species, Store, Tab, Tool, World, town, warehouse};


fn bar(world: &World) -> String {
    line(&hints(world))
}

/// `start` with the prices the menu's tests count in, after `a` at the bench
/// opens the workshop's menu on its Make tab.
fn at_make(start: &str) -> World {
    let mut world = World::new(1, priced(start));
    press(&mut world, A);
    let menu = world.menu.expect("the workshop's menu is open");
    assert_eq!((menu.store, menu.tab), (Store::Workshop, Tab::Make));
    world
}

/// The events of `world`'s workshop: its strokes, what it made and refused.
fn worked(events: Vec<Event>) -> Vec<Event> {
    no_calls(events)
}

fn piece(world: &mut World, species: Species, half_meters: u32) -> Piece {
    Piece {
        id: world.ids.next_id(),
        species,
        tree: 0,
        half_meters,
        crown: false,
    }
}

#[test]
fn the_workshop_is_bought_at_the_warehouse_and_opens_its_own_menu_at_the_bench() {
    let mut world = World::new(1, priced("at_warehouse"));
    world.money = 500;
    press(&mut world, A);
    assert_eq!(open_tabs(&world), Tab::ALL);
    for _ in 0..3 {
        press(&mut world, RIGHT);
    }
    assert_eq!(world.menu.map(|menu| menu.tab), Some(Tab::Shop));
    // It is the shop's fourth row, after the bigger warehouse and saplings by
    // the bundle and the crate (D73).
    for _ in 0..3 {
        press(&mut world, common::DOWN);
    }
    assert_eq!(menu::about(&world), ["Makes goods from short pieces in", "stock. Sell them in town."]);
    let events = press(&mut world, A);
    assert_eq!(no_calls(events), [Event::Bought { item: Item::Workshop, price: 500, money: 0 }]);
    assert!(workshop::owned(&world));
    // The warehouse's menu keeps its own tabs: Make is the workshop's (D69).
    assert_eq!(open_tabs(&world), Tab::ALL);
    assert!(!Tab::ALL.contains(&Tab::Make));
    // The lean-to stands on its cells west of the warehouse, solid.
    for cell in workshop::cells(&world) {
        assert_eq!(world.map.kind(cell), Some("building"), "{cell:?}");
        assert!(cell.col < world.warehouse.col && cell.row <= world.warehouse.row);
    }
    press(&mut world, B);
    // In the zone at the bench, `a` opens the workshop's menu on Make.
    let bench = workshop::zone(&world).center();
    let cell = world.map.cell_at(bench).expect("the bench's zone is on the map");
    common::walk_to(&mut world, cell, &mut |_| {});
    assert!(workshop::in_zone(&world));
    assert_eq!(bar(&world), "Z workshop");
    press(&mut world, A);
    let menu = world.menu.expect("the workshop's menu is open");
    assert_eq!((menu.store, menu.tab), (Store::Workshop, Tab::Make));
    assert_eq!(open_tabs(&world), [Tab::Make, Tab::Shop]);
    assert_eq!(lines(&world)[0], format!("{:<11}{:<21}{}", "WORKSHOP", "Winter 7", "$0"));
    assert_eq!(lines(&world)[1], format!("{:<6}{}", "Make", "Shop"));
    for line in lines(&world) {
        assert!(line.len() <= menu::COLUMNS, "`{line}`");
    }
    // Its shop sells the offcut rack.
    press(&mut world, RIGHT);
    assert_eq!(lines(&world)[2], format!("{:<2}{:<22}{}", ">", "Offcut rack", "$150"));
}

#[test]
fn the_zone_at_the_bench_is_drawn_and_opens_nothing_before_the_workshop() {
    let world = World::new(1, priced("at_warehouse"));
    assert_eq!(draw_list(&world).tagged(workshop::ZONE_TAG).count(), 0);
    let mut world = World::new(1, priced("bench"));
    assert!(draw_list(&world).tagged(workshop::ZONE_TAG).count() > 0);
    // Right below the lean-to's front, apart from the drop zone.
    let (zone, lot) = (workshop::zone(&world), logger::barn::rect_of(&world, &workshop::cells(&world)));
    assert_eq!(zone.y, lot.bottom());
    assert!(zone.x >= lot.x && zone.right() <= lot.right());
    assert!(!zone.overlaps(warehouse::drop_zone(&world.map, world.warehouse)));
    world.bought.clear();
    assert!(!workshop::in_zone(&world));
    assert!(no_calls(press(&mut world, A)).is_empty());
    assert_eq!(world.menu, None);
}

#[test]
fn the_lean_to_bought_with_its_spot_not_clear_is_roped_off_until_it_is() {
    let mut world = World::new(1, priced("at_warehouse"));
    world.money = 500;
    let cell = workshop::cells(&world)[4];
    let middle = world.map.cell_rect(cell).center();
    world.player = logger::Player::standing_at((middle.x as i32, middle.y as i32 + 3));
    assert_eq!(workshop::blocker(&world), Some(logger::barn::Blocker::Logger));
    let mut events = Vec::new();
    // Bought all the same (D100): paid for, and not there yet.
    assert!(logger::shop::buy(&mut world, Item::Workshop, &mut events));
    let roped = Event::LotRoped { item: Item::Workshop, by: logger::barn::Blocker::Logger };
    assert_eq!(events, [Event::Bought { item: Item::Workshop, price: 500, money: 0 }, roped]);
    assert!(!workshop::owned(&world));
    assert_eq!((world.money, &world.roped[..]), (0, &[Item::Workshop][..]));
    assert_eq!(world.map.kind(cell), Some("dirt"));
    world.check_invariants().unwrap();
    // The logger off its cells, it stands at once.
    let events = no_calls(press(&mut world, Input::NONE));
    assert!(events.is_empty() && !workshop::owned(&world), "{events:?}");
    let zone = warehouse::drop_zone(&world.map, world.warehouse).center();
    world.player = logger::Player::standing_at((zone.x as i32, zone.y as i32));
    let events = no_calls(press(&mut world, Input::NONE));
    assert_eq!(events, [Event::LotCleared { item: Item::Workshop }]);
    assert!(workshop::owned(&world) && world.roped.is_empty());
    assert_eq!(world.map.kind(cell), Some("building"));
    world.check_invariants().unwrap();
}

#[test]
fn the_make_tab_lists_each_good_its_pay_and_whether_the_stock_has_it() {
    let world = at_make("bench");
    // The pine goods, the decorations for the homestead among them (D70); the
    // maple ones wait for maple.
    assert_eq!(
        workshop::on_offer(&world),
        [
            Good::Birdhouse,
            Good::Stool,
            Good::Posts,
            Good::Gate,
            Good::Bench,
            Good::Lamp,
            Good::Planter,
            Good::Picnic,
            Good::Signpost,
            Good::Mailbox
        ]
    );
    let row = |mark: &str, name: &str, pay: &str, status: &str| format!("{mark:<2}{name:<13}{pay:<7}{status}");
    assert_eq!(
        lines(&world)[2..],
        [
            row(">", "Birdhouse", "$15", "ready"),
            row("", "Stool", "$30", "ready"),
            row("", "Fence posts", "$40", "ready"),
            row("", "Gate", "$60", "ready"),
            row("", "Bench", "$60", "ready"),
            format!("{:<33}v", row("", "Lamp post", "$45", "ready")),
            "Takes 1 pine 0.5 m.".to_string(),
            "Shelf 0/12, sold in town.".to_string(),
        ]
    );
    assert_eq!(offer(&world), Offer::Make);
    assert_eq!(bar(&world), "Z make (hold)  ^v pick  <> tab  X close");
    // The foot says what the row picked takes.
    let mut world = world;
    press(&mut world, common::DOWN);
    assert_eq!(menu::about(&world)[0], "Takes 1 pine 1 m, 1 pine 0.5 m.");
}

#[test]
fn holding_a_works_a_birdhouse_a_stroke_at_a_time_and_makes_it_from_stock() {
    let mut world = at_make("bench");
    let axe = world.tuning.tools.axe;
    let steps = workshop::work_steps(&world, Good::Birdhouse);
    assert_eq!(steps, 5 * axe.steps);
    // Held all but the last step: each stroke heard as the axe's, not made yet.
    let events = worked(held(&mut world, A, steps - 1));
    let strokes = events.iter().filter(|event| matches!(event, Event::Worked { .. })).count() as u32;
    assert_eq!(strokes, if axe.strike == axe.steps { 4 } else { 5 });
    assert!(events.contains(&Event::Worked { good: Good::Birdhouse, strokes: 1, tool: Tool::Axe }));
    assert_eq!(World::sound(&events[0]), Some("bite"));
    assert_eq!(world.goods, []);
    let share = workshop::progress(&world).expect("work is under way");
    assert!((share - (steps - 1) as f32 / steps as f32).abs() < 1e-6);
    // The last step makes it: the 0.5 m piece leaves the stock for the pack.
    let events = worked(held(&mut world, A, 1));
    assert!(events.contains(&Event::Made { good: Good::Birdhouse, shelf: 1 }), "{events:?}");
    assert_eq!(World::sound(&Event::Made { good: Good::Birdhouse, shelf: 1 }), Some("stack"));
    assert_eq!(world.goods, [Good::Birdhouse]);
    assert_eq!(world.stock.len(), WORKSHOP_STOCK.len() - 1);
    assert_eq!(workshop::progress(&world), None);
    // Held on, it makes another from the second half meter, and then, with
    // none left, nothing more, and no refusal without a fresh press.
    let events = worked(held(&mut world, A, steps));
    assert!(events.contains(&Event::Made { good: Good::Birdhouse, shelf: 2 }), "{events:?}");
    assert!(world.stock.iter().all(|piece| piece.half_meters != 1));
    assert!(worked(held(&mut world, A, steps)).is_empty());
    assert_eq!(offer(&world), Offer::Short(1));
    assert_eq!(world.goods, [Good::Birdhouse, Good::Birdhouse]);
}

#[test]
fn let_go_the_work_waits_and_another_row_or_tab_loses_it() {
    let mut world = at_make("bench");
    held(&mut world, A, 30);
    held(&mut world, Input::NONE, 60);
    assert_eq!(world.menu.map(|menu| menu.work), Some(30));
    held(&mut world, A, 10);
    assert_eq!(world.menu.map(|menu| menu.work), Some(40));
    // Down a row and back: the work is gone.
    press(&mut world, common::DOWN);
    press(&mut world, UP);
    assert_eq!(world.menu.map(|menu| menu.work), Some(0));
    // A tab away and back, and shut and opened, the same.
    held(&mut world, A, 30);
    press(&mut world, RIGHT);
    press(&mut world, LEFT);
    assert_eq!(world.menu.map(|menu| menu.work), Some(0));
    held(&mut world, A, 30);
    press(&mut world, B);
    assert_eq!(world.menu, None);
    assert_eq!(world.goods, []);
    assert_eq!(world.stock.len(), WORKSHOP_STOCK.len());
}

#[test]
fn every_pine_good_is_made_from_the_offcuts_and_each_takes_its_pieces() {
    let mut world = at_make("bench");
    // The offcuts make each of the four goods for town once; the gate, which
    // wants the bench's two pieces (D120), and the decorations are made in
    // tests/gate.rs and tests/decor.rs.
    let offered = workshop::on_offer(&world);
    for (shelf, good) in [Good::Birdhouse, Good::Stool, Good::Posts, Good::Bench].into_iter().enumerate() {
        let row = offered.iter().position(|&other| other == good).expect("a row");
        while world.menu.is_some_and(|menu| menu.row < row as u32) {
            press(&mut world, common::DOWN);
        }
        let before = world.stock.clone();
        let steps = workshop::work_steps(&world, good);
        let events = worked(held(&mut world, A, steps));
        assert!(events.contains(&Event::Made { good, shelf: shelf as u32 + 1 }), "{good:?}: {events:?}");
        held(&mut world, Input::NONE, 1);
        let taken: Vec<u32> = (before.iter())
            .filter(|piece| !world.stock.contains(piece))
            .map(|piece| piece.half_meters)
            .collect();
        let mut wanted: Vec<u32> = (good.parts().iter())
            .flat_map(|&(half, count)| std::iter::repeat_n(half, count as usize))
            .collect();
        wanted.sort();
        let mut taken = taken;
        taken.sort();
        assert_eq!(taken, wanted, "{good:?}");
    }
    // The offcuts make one of each, and nothing is left.
    assert_eq!(world.goods, [Good::Birdhouse, Good::Stool, Good::Posts, Good::Bench]);
    assert!(world.stock.is_empty());
}

#[test]
fn a_fresh_press_short_of_wood_or_with_the_shelf_full_is_refused() {
    let mut world = at_make("bench");
    world.stock.clear();
    let events = worked(press(&mut world, A));
    let refused = Event::MakeRefused { good: Good::Birdhouse, why: Refusal::Short(1) };
    assert_eq!(events, std::slice::from_ref(&refused));
    assert_eq!(World::sound(&refused), Some("refused"));
    assert_eq!(lines(&world)[2], format!("{:<2}{:<13}{:<7}{}", ">", "Birdhouse", "$15", "need 1"));
    assert_eq!(bar(&world), "need 1 more  ^v pick  <> tab  X close");
    // A full shelf refuses whatever the stock holds.
    world.stock = vec![piece(&mut world, Species::Pine, 1)];
    world.goods = vec![Good::Bench; 12];
    let events = worked(press(&mut world, A));
    assert_eq!(events, [Event::MakeRefused { good: Good::Birdhouse, why: Refusal::ShelfFull }]);
    assert_eq!(offer(&world), Offer::ShelfFull);
    assert_eq!(bar(&world), "shelf full  ^v pick  <> tab  X close");
    assert_eq!(world.stock.len(), 1);
}

#[test]
fn a_better_saw_makes_a_good_faster_and_is_heard() {
    let mut world = World::new(1, priced("workshop"));
    let axe = workshop::work_steps(&world, Good::Table);
    world.bought.push(Item::BowSaw);
    let saw = workshop::work_steps(&world, Good::Table);
    world.bought.push(Item::Chainsaw);
    let chainsaw = workshop::work_steps(&world, Good::Table);
    // 12 strokes: 4.8 s with the axe, half that with the bow saw, a quarter
    // with the chainsaw (D34).
    assert_eq!((axe, saw, chainsaw), (12 * 24, 12 * 12, 12 * 6));
    let mut world = at_make("bench");
    world.bought.push(Item::BowSaw);
    let events = worked(held(&mut world, A, 20));
    assert!(events.iter().any(|event| World::sound(event) == Some("saw")), "{events:?}");
    world.bought.push(Item::Chainsaw);
    let events = worked(held(&mut world, A, 20));
    assert!(events.iter().any(|event| World::sound(event) == Some("chainsaw")), "{events:?}");
}

#[test]
fn the_maple_goods_are_listed_once_maple_has_reached_stock() {
    let mut world = at_make("bench");
    assert_eq!(menu::row_count(&world, Tab::Make), 10);
    world.known.push(Species::Maple);
    assert_eq!(menu::row_count(&world, Tab::Make), 12);
    assert_eq!(workshop::on_offer(&world)[5..7], [Good::Chair, Good::Table]);
    // The table takes two maple of 2 m and one of 1 m.
    let stock = [4, 4, 2].map(|half| piece(&mut world, Species::Maple, half));
    world.stock = stock.to_vec();
    for _ in 0..6 {
        press(&mut world, common::DOWN);
    }
    assert_eq!(menu::about(&world)[0], "Takes 2 maple 2 m, 1 maple 1 m.");
    assert_eq!(offer(&world), Offer::Make);
    // Pine of the same lengths does not do.
    let pine = workshop::short(&world, Good::Bench);
    assert_eq!(pine, 2);
    let steps = workshop::work_steps(&world, Good::Table);
    let events = worked(held(&mut world, A, steps));
    assert!(events.contains(&Event::Made { good: Good::Table, shelf: 1 }), "{events:?}");
    assert!(world.stock.is_empty());
    // Every row of six fits above the foot.
    let bottom = menu::ROWS_Y + menu::ROW_H * 5.0 + 8.0;
    assert!(bottom < menu::ABOUT_RULE_Y);
}

#[test]
fn the_work_is_a_bar_on_its_row_in_the_panel() {
    let mut world = at_make("bench");
    let half = workshop::work_steps(&world, Good::Birdhouse) / 2;
    held(&mut world, A, half);
    // The row under way shows its bar in place of its status.
    assert_eq!(lines(&world)[2], format!("{:<2}{:<13}{}", ">", "Birdhouse", "$15"));
    let list = draw_list(&world);
    let rects: Vec<Rect> = (list.commands().iter())
        .filter(|command| command.tag.is_some_and(|tag| tag.kind == logger::hud::HUD_TAG && tag.id == menu::MENU_ID))
        .filter_map(|command| match &command.op {
            Op::Rect { rect, .. } => Some(*rect),
            _ => None,
        })
        .collect();
    let x = menu::TEXT_LEFT + 8.0 * menu::STATUS_COL as f32;
    let fill = (rects.iter())
        .find(|rect| rect.x == x && rect.h == menu::BAR_H)
        .expect("the bar is drawn");
    assert_eq!(fill.w, 8.0 * menu::BAR_GLYPHS as f32 / 2.0);
    assert!(menu::PANEL.contains_rect(Rect::new(x, fill.y, 8.0 * menu::BAR_GLYPHS as f32, menu::BAR_H)));
}

#[test]
fn the_general_store_buys_the_goods_in_the_arms() {
    let mut world = at_door(priced("selling"), Store::Goods);
    assert_eq!(world.arms, Some(SELLING_ARMFUL));
    assert_eq!(bar(&world), "Z GOODS");
    press(&mut world, A);
    let menu = world.menu.expect("the general store's menu is open");
    assert_eq!((menu.store, menu.tab), (Store::Goods, Tab::Sell));
    assert_eq!(open_tabs(&world), [Tab::Sell]);
    assert_eq!(
        lines(&world),
        [
            format!("{:<11}{:<21}{}", "GOODS", "Winter 7", "$0"),
            "We buy".to_string(),
            format!("{:<2}{:<16}{:<10}{}", ">", "3 Birdhouse", "$15 each", "5 left"),
        ]
    );
    assert_eq!(bar(&world), "Z sell $15  X close");
    let events = no_calls(press(&mut world, A));
    let sold = Event::GoodSold { good: Good::Birdhouse, pay: 15, money: 15 };
    assert_eq!(events, std::slice::from_ref(&sold));
    assert_eq!(World::sound(&sold), Some("coin"));
    assert_eq!(world.arms.map(|arms| arms.count), Some(2));
    press(&mut world, A);
    press(&mut world, A);
    assert_eq!((world.money, world.arms), (45, None));
    assert_eq!(lines(&world)[2], "  Bring goods to sell.");
    assert_eq!(bar(&world), "no goods  X close");
    assert!(no_calls(press(&mut world, A)).is_empty());
}

#[test]
fn the_general_store_buys_five_of_each_good_a_week() {
    let mut world = at_door(priced("selling"), Store::Goods);
    let week = world.tuning.workshop.sell_a_week;
    assert_eq!(week, 5);
    let day = world.clock.day;
    // Five birdhouses sell, an armful at a time.
    for sold in 0..week {
        world.arms = Some(logger::Armful { good: Good::Birdhouse, count: 1 });
        assert_eq!(workshop::left_to_sell(&world, Good::Birdhouse), Some(week - sold));
        assert!(workshop::sell(&mut world, Good::Birdhouse, &mut Vec::new()));
    }
    assert_eq!(workshop::left_to_sell(&world, Good::Birdhouse), Some(0));
    // The sixth is refused, kept in the arms, and the menu says when.
    world.arms = Some(logger::Armful { good: Good::Birdhouse, count: 2 });
    let money = world.money;
    let mut events = Vec::new();
    assert!(!workshop::sell(&mut world, Good::Birdhouse, &mut events));
    let refused = Event::SaleRefused { good: Good::Birdhouse, refill: day + 7 };
    assert_eq!(events, std::slice::from_ref(&refused));
    assert_eq!(World::sound(&refused), Some("refused"));
    assert_eq!((world.money, world.arms.map(|arms| arms.count)), (money, Some(2)));
    press(&mut world, A);
    assert_eq!(offer(&world), Offer::SoldOut(day + 7));
    assert_eq!(lines(&world)[2], format!("{:<2}{:<16}{:<10}{}", ">", "2 Birdhouse", "$15 each", "0 left"));
    assert_eq!(bar(&world), format!("more on day {}  X close", day + 7));
    assert!(no_calls(press(&mut world, A)).iter().all(|event| matches!(event, Event::SaleRefused { .. })));
    world.menu = None;
    // Another kind has its own five, and charcoal and beams no limit.
    world.arms = Some(logger::Armful { good: Good::Stool, count: 1 });
    assert!(workshop::sell(&mut world, Good::Stool, &mut Vec::new()));
    assert_eq!(workshop::left_to_sell(&world, Good::Stool), Some(week - 1));
    assert_eq!(workshop::left_to_sell(&world, Good::Charcoal), None);
    assert_eq!(workshop::left_to_sell(&world, Good::Beam), None);
    // The week is kept in a save.
    let save = world.save().expect("the game saves");
    let loaded = World::load(1, priced("clearing"), &save).expect("the save loads");
    assert_eq!(workshop::left_to_sell(&loaded, Good::Birdhouse), Some(0));
    assert_eq!(workshop::left_to_sell(&loaded, Good::Stool), Some(week - 1));
    // Seven mornings after the week's first sale, the store buys again.
    let mut events = Vec::new();
    for _ in 0..6 {
        logger::clock::morning(&mut world, false, &mut events);
    }
    assert_eq!(workshop::left_to_sell(&world, Good::Birdhouse), Some(0));
    logger::clock::morning(&mut world, false, &mut events);
    assert_eq!(workshop::left_to_sell(&world, Good::Birdhouse), Some(week));
    world.arms = Some(logger::Armful { good: Good::Birdhouse, count: 1 });
    assert!(workshop::sell(&mut world, Good::Birdhouse, &mut Vec::new()));
    world.check_invariants().unwrap();
}

#[test]
fn the_general_store_stands_by_the_square_past_the_other_shops() {
    let world = World::new(1, priced("town"));
    let map = &world.town.map;
    let door = |store| town::door_zone(map, store).center().x;
    for other in [Store::Farm, Store::Hardware, Store::Garage] {
        assert!(door(Store::Goods) < door(other), "the general store is west of {other:?}");
    }
    let x = |spawn| map.cell_rect(map.spawns_of(spawn).next().expect("on the map")).center().x;
    let (arrive, square) = (x("arrive"), x("board"));
    assert!(door(Store::Goods) - square < arrive - door(Store::Goods), "nearer the square than the way in");
    // The truck's stops run east to west along the street.
    use logger::errand::{Stop, stop_at};
    let street = [Stop::Garage, Stop::Hardware, Stop::Farm, Stop::Goods, Stop::Stage];
    assert_eq!(Stop::ALL[..5], street);
    for pair in street.windows(2) {
        assert!(stop_at(map, pair[0]).0 > stop_at(map, pair[1]).0, "{pair:?}");
    }
}

#[test]
fn an_armful_goes_to_town_with_the_logger() {
    let mut world = World::new(1, priced("west_road"));
    world.bought.push(Item::Workshop);
    let stools = logger::Armful { good: Good::Stool, count: 2 };
    world.arms = Some(stools);
    assert_eq!(town::burden(&world), None);
    let steps = 12 + 2 * world.tuning.town.fade_steps();
    held(&mut world, LEFT, steps);
    assert!(town::here(&world));
    assert_eq!(world.arms, Some(stools));
}

#[test]
fn the_shelf_is_kept_in_a_save() {
    let mut world = World::new(1, priced("workshop"));
    world.goods = vec![Good::Bench, Good::Birdhouse];
    let save = world.save().expect("the game saves");
    let loaded = World::load(1, priced("clearing"), &save).expect("the save loads");
    assert_eq!(loaded.goods, [Good::Bench, Good::Birdhouse]);
    assert!(workshop::owned(&loaded));
    loaded.check_invariants().unwrap();
}

#[test]
fn the_lean_to_is_drawn_against_the_warehouse_once_owned() {
    let world = World::new(1, priced("at_warehouse"));
    let list = draw_list(&world);
    assert_eq!(list.tagged(LEAN_TO_TAG).count(), 0);
    let world = World::new(1, priced("workshop"));
    let list = draw_list(&world);
    // Its shadow with the others, after the ground; the lean-to right after
    // the warehouse, among the figures.
    let shadow = index_of(&list, LEAN_TO_SHADOW_TAG, 0);
    let lean_to = index_of(&list, LEAN_TO_TAG, 0);
    let building = index_of(&list, warehouse::WAREHOUSE_TAG, 0);
    assert!(shadow < building && building < lean_to);
    assert_eq!(lean_to, building + 1);
    // West of the warehouse, its last column on the warehouse's first, its
    // base on the warehouse's (D69).
    assert_eq!(workshop::base(&world), world.warehouse_base() + workshop::LEAN_TO_AT);
    let at = (list.tagged(LEAN_TO_TAG))
        .find_map(|command| match command.op {
            Op::Sprite { pos, .. } => Some(pos),
            _ => None,
        })
        .expect("the lean-to is drawn");
    // Its sprite is 32 wide, its origin its bottom-left corner.
    assert_eq!(at.x + 32.0, world.warehouse_base().x + 1.0);
    assert_eq!(at.y, world.warehouse_base().y);
    let lot = logger::barn::rect_of(&world, &workshop::cells(&world));
    assert_eq!(lot.right(), world.warehouse_base().x);
}

#[test]
fn a_save_raises_the_lean_to_again() {
    let world = World::new(1, priced("workshop"));
    let save = world.save().expect("the game saves");
    let loaded = World::load(1, priced("clearing"), &save).expect("the save loads");
    for cell in workshop::cells(&loaded) {
        assert_eq!(loaded.map.kind(cell), Some("building"));
    }
    loaded.check_invariants().unwrap();
}
