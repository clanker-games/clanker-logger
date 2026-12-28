//! The warehouse's menu (D5, D26): `a` opens it in the drop zone with empty
//! hands, and the buttons alone turn its tabs, pick its rows, fill an order, sell
//! scrap, buy at the shop and close it. Its rows are drawn as text in a panel.

use crate::common;

use common::{A, B, DOWN, LEFT, RIGHT, UP, body_at, draw_list, held, press, priced, world_at};
use engine::prelude::*;
use logger::hud::HUD_TAG;
use logger::menu::{ABOUT_LINES, ABOUT_RULE_Y, COLUMNS, MENU_ID, Offer, PANEL, ROW_H, ROWS_Y, SAMPLE, about, lines, offer, row_count, wrap};
use logger::scenarios::STARTS;
use logger::warehouse::in_zone;
use logger::{Event, Item, Menu, Store, Tab, World};

fn at_warehouse() -> World {
    World::new(1, priced("at_warehouse"))
}

fn open() -> World {
    World::new(1, priced("menu"))
}

fn menu(world: &World) -> (Tab, u32) {
    let menu = world.menu.expect("the menu is open");
    (menu.tab, menu.row)
}

#[test]
fn a_in_the_drop_zone_with_empty_hands_opens_the_menu_and_b_closes_it() {
    let mut world = at_warehouse();
    assert!(in_zone(&world) && world.menu.is_none());
    assert!(press(&mut world, A).is_empty());
    assert_eq!(world.menu, Some(Menu { tab: Tab::Orders, row: 0, store: Store::Warehouse, work: 0 }));
    // Open, the logger stands still whatever is held.
    let stood = body_at(&world);
    for way in [LEFT, RIGHT, UP, DOWN] {
        held(&mut world, way, 12);
    }
    assert_eq!(body_at(&world), stood);
    press(&mut world, B);
    assert_eq!(world.menu, None);
    // Shut, they walk again.
    held(&mut world, DOWN, 12);
    assert_eq!(body_at(&world), (stood.0, stood.1 + 12));
}

#[test]
fn the_menu_opens_only_in_the_zone_and_not_while_carrying() {
    // A cell below the zone, `a` opens nothing.
    let mut world = world_at("clearing");
    assert!(!in_zone(&world));
    press(&mut world, A);
    assert_eq!(world.menu, None);
    // Carrying in the zone, `a` delivers; pressed again, it opens the menu.
    let mut world = world_at("carrying");
    held(&mut world, UP, 24);
    assert!(in_zone(&world));
    let events = press(&mut world, A);
    assert!(matches!(events[..], [Event::Delivered { .. }]), "{events:?}");
    assert_eq!(world.menu, None);
    press(&mut world, A);
    assert!(world.menu.is_some());
}

#[test]
fn holding_a_from_a_delivery_does_not_open_the_menu() {
    let mut world = world_at("carrying");
    held(&mut world, UP, 24);
    held(&mut world, A, 40);
    assert_eq!(world.menu, None, "the menu waits for a fresh press");
    assert_eq!(world.stock.len(), 1);
}

#[test]
fn a_piece_at_hand_in_the_zone_keeps_a_for_cutting_and_lifting() {
    let mut world = world_at("carrying");
    held(&mut world, UP, 24);
    held(&mut world, DOWN, 1);
    // Put down in the zone and stepped up to, the piece is at hand: a tap is
    // cut mode's, not the menu's.
    let events = press(&mut world, B);
    assert!(matches!(events[..], [Event::PutDown { .. }]), "{events:?}");
    for _ in 0..16 {
        if logger::haul::piece_at_hand(&world).is_some() {
            break;
        }
        held(&mut world, DOWN, 1);
    }
    assert!(logger::haul::piece_at_hand(&world).is_some() && in_zone(&world));
    press(&mut world, A);
    assert_eq!(world.menu, None);
    assert!(world.cut.is_some());
}

#[test]
fn left_and_right_turn_the_tabs_and_up_and_down_pick_rows() {
    let mut world = open();
    assert_eq!(menu(&world), (Tab::Orders, 0));
    // Three orders: down from the last goes round to the first, and up from
    // the first round to the last.
    for row in [1, 2, 0, 1] {
        press(&mut world, DOWN);
        assert_eq!(menu(&world), (Tab::Orders, row));
    }
    for row in [0, 2, 1, 0, 2] {
        press(&mut world, UP);
        assert_eq!(menu(&world), (Tab::Orders, row));
    }
    // Right through the tabs and round, each from its first row.
    press(&mut world, DOWN);
    for tab in [Tab::Stock, Tab::Scrap, Tab::Shop, Tab::Sleep, Tab::Orders] {
        press(&mut world, RIGHT);
        assert_eq!(menu(&world), (tab, 0));
    }
    for tab in [Tab::Sleep, Tab::Shop, Tab::Scrap, Tab::Stock, Tab::Orders] {
        press(&mut world, LEFT);
        assert_eq!(menu(&world), (tab, 0));
    }
    // The stock has two kinds, 2 m and 3 m, and the shop the warehouse's own
    // five: the bigger warehouse, saplings by the bundle and the crate (D73),
    // the workshop (D53) and the barn (D56); the rest are the town's (D46).
    assert_eq!(row_count(&world, Tab::Stock), 2);
    assert_eq!(row_count(&world, Tab::Scrap), 2);
    assert_eq!(row_count(&world, Tab::Shop), 5);
    // A held arrow moves once.
    held(&mut world, DOWN, 30);
    assert_eq!(menu(&world), (Tab::Orders, 1));
}

#[test]
fn the_menu_works_with_the_buttons_alone() {
    // Open, fill the first order, sell the piece left as scrap, buy the bigger
    // warehouse, try the next one (D68), close: the bigger warehouse priced within reach.
    let mut tuning = priced("at_warehouse");
    tuning.shop.capacity_price = 90;
    let start = World::new(1, tuning.clone());
    let (order, butt) = (start.orders[0].id, start.stock[0].id);
    let script = "a wait a wait right wait right wait a wait right wait a wait down wait a wait b wait";
    let run = Run::<World>::new(1, tuning, Script::parse_inline(script).unwrap());
    let mut runner = run.runner();
    while runner.frame() < run.end() {
        runner.step();
        if let Err(problem) = runner.state().check_invariants() {
            panic!("frame {}: {problem}", runner.frame());
        }
    }
    let events: Vec<Event> = runner.events().iter().map(|e| e.event.clone()).collect();
    assert_eq!(
        events,
        [
            Event::OrderFilled { order, pay: 90, money: 90 },
            Event::ScrapSold { piece: butt, pay: 4, money: 94 },
            Event::Bought { item: Item::Capacity, price: 90, money: 4 },
            Event::PurchaseRefused { item: Item::Capacity2, price: 600, money: 4 },
        ]
    );
    let world = runner.into_state();
    assert_eq!(world.menu, None);
    assert_eq!(world.money, 4);
    assert!(world.stock.is_empty());
    assert_eq!(world.bought, [Item::Capacity]);
}

#[test]
fn a_acts_once_a_press_and_names_what_it_would_do() {
    let mut world = open();
    assert_eq!(offer(&world), Offer::Fill);
    press(&mut world, DOWN);
    assert_eq!(offer(&world), Offer::Short(1));
    // A short order is refused, out loud.
    let events = press(&mut world, A);
    assert_eq!(events, [Event::OrderRefused { order: world.orders[1].id, short: 1 }]);
    // The stock takes a piece out (D59); the scrap tab sells.
    press(&mut world, RIGHT);
    assert_eq!(offer(&world), Offer::TakeOut);
    // Held on the scrap's 3 m pieces, `a` sells one of the three.
    press(&mut world, RIGHT);
    press(&mut world, DOWN);
    assert_eq!(offer(&world), Offer::Sell(6));
    let events = held(&mut world, A, 40);
    assert_eq!(events.len(), 1, "{events:?}");
    assert_eq!(world.stock.len(), 3);
    held(&mut world, Input::NONE, 1);
    // Selling the last of a kind, the row picked moves up to one that is there.
    press(&mut world, A);
    press(&mut world, A);
    assert_eq!((world.stock.len(), menu(&world)), (1, (Tab::Scrap, 0)));
    assert_eq!(offer(&world), Offer::Sell(4));
    press(&mut world, A);
    assert_eq!(offer(&world), Offer::Nothing);
    assert!(press(&mut world, A).is_empty(), "nothing to sell");
    // The shop: short of the bigger warehouse by its price less the scrap's $22.
    press(&mut world, RIGHT);
    assert_eq!(world.money, 22);
    assert_eq!(offer(&world), Offer::Poor(128));
    world.money = 150;
    assert_eq!(offer(&world), Offer::Buy);
    press(&mut world, A);
    assert_eq!(offer(&world), Offer::Owned);
    assert!(press(&mut world, A).is_empty(), "owned already");
}

#[test]
fn the_menu_reads_as_its_title_tabs_and_rows() {
    let mut world = open();
    let title = format!("{:<11}{:<21}{}", "WAREHOUSE", "Winter 7", "$0");
    let tabs = format!("{:<8}{:<7}{:<7}{:<6}{}", "Orders", "Stock", "Scrap", "Shop", "Sleep");
    let row = |mark: &str, wood: &str, pay: &str, have: &str| format!("{mark:<2}{wood:<15}{pay:<6}{have}");
    assert_eq!(
        lines(&world),
        [
            title.clone(),
            tabs.clone(),
            row(">", "3 pine 3 m", "$90", "have 3/3"),
            row("", "2 pine 2 m", "$40", "have 1/2"),
            row("", "2 pine 4 m", "$80", "have 0/2"),
        ]
    );
    // The stock: each kind's weight, and what it holds of all it can.
    press(&mut world, RIGHT);
    assert_eq!(
        lines(&world)[2..],
        [
            format!("{:<2}{:<14}{:<10}{}", ">", "1 pine 2 m", "40 kg", "wanted"),
            format!("{:<2}{:<14}{:<10}{}", "", "3 pine 3 m", "60 kg", "wanted"),
            "Wood 4/12.".to_string(),
            "Taken out in your arms.".to_string(),
        ]
    );
    press(&mut world, RIGHT);
    press(&mut world, DOWN);
    assert_eq!(
        lines(&world)[2..],
        [
            format!("{:<2}{:<14}{:<10}{}", "", "1 pine 2 m", "$4 each", "wanted"),
            format!("{:<2}{:<14}{:<10}{}", ">", "3 pine 3 m", "$6 each", "wanted"),
        ]
    );
    press(&mut world, RIGHT);
    world.money = 150;
    press(&mut world, A);
    assert_eq!(
        lines(&world)[2..],
        [
            format!("{:<2}{:<22}{}", ">", "Bigger warehouse +6", "owned"),
            format!("{:<2}{:<22}{}", "", "Warehouse II +12", "$600"),
            format!("{:<2}{:<22}{}", "", "5 pine saplings", "$25"),
            format!("{:<2}{:<22}{}", "", "25 pine saplings", "$110"),
            format!("{:<2}{:<22}{}", "", "Workshop", "$500"),
            format!("{:<2}{:<22}{}", "", "Barn", "$1500"),
            "The stock holds 6 more pieces.".to_string(),
        ]
    );
    assert_eq!(lines(&world)[1], tabs);
    // An empty stock says so.
    world.stock.clear();
    press(&mut world, LEFT);
    assert_eq!(lines(&world)[2..], ["  No wood in stock."]);
    press(&mut world, LEFT);
    assert_eq!(lines(&world)[2..], ["  Nothing in stock.", "Wood 0/18.", "Taken out in your arms."]);
    // Shut, there is nothing to read.
    press(&mut world, B);
    assert!(lines(&world).is_empty());
}

/// The text commands of the menu in the frame, top to bottom then left to right.
fn drawn(world: &World) -> Vec<(Vec2, String)> {
    (draw_list(world).tagged(HUD_TAG))
        .filter(|command| command.tag.is_some_and(|tag| tag.id == MENU_ID))
        .filter_map(|command| match &command.op {
            Op::Text { pos, text, .. } => Some((*pos, text.clone())),
            _ => None,
        })
        .collect()
}

#[test]
fn the_menu_is_drawn_in_its_panel_in_screen_space_under_the_hint_bar() {
    let world = open();
    let list = draw_list(&world);
    let texts = drawn(&world);
    assert!(texts.iter().any(|(_, text)| text == "3 pine 3 m"), "{texts:?}");
    assert_eq!(texts.iter().filter(|(_, text)| text == ">").count(), 1);
    for (pos, text) in &texts {
        let glyphs = Rect::new(pos.x, pos.y, 8.0 * text.len() as f32, 8.0);
        assert!(PANEL.contains_rect(glyphs), "`{text}` at {pos:?} leaves the panel");
    }
    // After the world, with the camera put back; the bar's commands come last.
    let commands = list.commands();
    let first = (commands.iter())
        .position(|c| c.tag.is_some_and(|tag| tag.kind == HUD_TAG && tag.id == MENU_ID))
        .expect("the menu is drawn");
    let bar = (commands.iter())
        .position(|c| c.tag.is_some_and(|tag| tag.kind == HUD_TAG && tag.id == 0))
        .expect("the hint bar is drawn");
    assert!(first < bar);
    assert!(commands[first..].iter().all(|c| c.debug || c.tag.is_some_and(|tag| tag.kind == HUD_TAG)));
    // Shut, nothing of it is drawn.
    let shut = at_warehouse();
    assert!(drawn(&shut).is_empty());
}

#[test]
fn every_row_fits_the_panel_over_mashed_runs() {
    common::each(&STARTS, |start| {
        let mut world = World::new(5, priced(start));
        // Money enough to buy, and a stock of every length, so every row shows.
        world.money = 99_999;
        let mut rng = Rng::new(11);
        for _ in 0..300 {
            let input = Input {
                left: rng.chance(0.2),
                right: rng.chance(0.2),
                up: rng.chance(0.2),
                down: rng.chance(0.2),
                a: rng.chance(0.5),
                b: rng.chance(0.05),
                ..Input::NONE
            };
            held(&mut world, input, rng.range_i32(1, 6) as u32);
            for line in lines(&world) {
                assert!(line.len() <= COLUMNS, "{start}: `{line}` is {} glyphs", line.len());
            }
            for (pos, text) in drawn(&world) {
                let glyphs = Rect::new(pos.x, pos.y, 8.0 * text.len() as f32, 8.0);
                assert!(PANEL.contains_rect(glyphs), "{start}: `{text}` at {pos:?} leaves the panel");
            }
        }
    });
}

#[test]
fn the_shop_describes_the_item_picked_under_its_rows() {
    let mut world = open();
    // The orders and the scrap have no description, the stock how full it is.
    assert!(about(&world).is_empty());
    press(&mut world, RIGHT);
    assert_eq!(about(&world), ["Wood 4/12.", "Taken out in your arms."]);
    press(&mut world, RIGHT);
    assert!(about(&world).is_empty());
    press(&mut world, RIGHT);
    assert_eq!(about(&world), ["The stock holds 6 more pieces."]);
    press(&mut world, DOWN);
    assert_eq!(about(&world), ["Plant them on grass. Each grows", "into a pine in 4 mornings."]);
    // Drawn at the panel's foot, under every row and inside the panel.
    let texts = drawn(&world);
    let foot: Vec<_> = texts.iter().filter(|(pos, _)| pos.y > ABOUT_RULE_Y).collect();
    assert_eq!(foot.iter().map(|(_, text)| text.as_str()).collect::<Vec<_>>(), about(&world));
    let last_row = ROWS_Y + ROW_H * (row_count(&world, Tab::Shop) - 1) as f32 + 8.0;
    assert!(last_row < ABOUT_RULE_Y);
    for (pos, text) in foot {
        let glyphs = Rect::new(pos.x, pos.y, 8.0 * text.len() as f32, 8.0);
        assert!(PANEL.contains_rect(glyphs), "`{text}` at {pos:?} leaves the panel");
    }
    // Shut, nothing is described.
    press(&mut world, B);
    assert!(about(&world).is_empty());
}

#[test]
fn every_item_is_described_in_the_lines_the_panel_has() {
    let tuning = priced("clearing");
    for item in Item::ALL.into_iter().chain([Item::Bridge]) {
        let lines = wrap(&item.about(&tuning), COLUMNS);
        assert!(!lines.is_empty(), "{item:?} has no description");
        assert!(lines.len() <= ABOUT_LINES, "{item:?}: {lines:?}");
        assert!(lines.iter().all(|line| line.len() <= COLUMNS), "{item:?}: {lines:?}");
    }
}

#[test]
fn every_shop_tab_fits_the_rows_it_shows_over_the_description() {
    // The most rows any store's shop shows at once, with everything on sale,
    // stay above the rule; the rest scroll (D70).
    for store in [Store::Warehouse, Store::Farm, Store::Hardware, Store::Garage] {
        let rows = Item::ALL.iter().filter(|item| item.store() == Some(store)).count().min(logger::menu::ROWS_SHOWN);
        let bottom = ROWS_Y + ROW_H * (rows - 1) as f32 + 8.0;
        assert!(bottom < ABOUT_RULE_Y, "{store:?}'s {rows} rows reach {bottom}");
    }
}

#[test]
fn a_picture_of_what_is_picked_hangs_under_the_panel_and_stays_on_its_board() {
    let mut world = open();
    let board = |world: &World| draw_list(world).commands().iter().any(|c| matches!(c.op, Op::Rect { rect, .. } if rect == SAMPLE));
    assert!(!board(&world), "an order has none");
    let shop = Menu { tab: Tab::Shop, row: 0, store: Store::Warehouse, work: 0 };
    world.menu = Some(shop);
    let items = logger::shop::for_sale(&world, Store::Warehouse);
    for (row, item) in items.iter().enumerate() {
        world.menu = Some(Menu { row: row as u32, ..shop });
        assert_eq!(board(&world), matches!(item, Item::Saplings | Item::SaplingCrate | Item::Acorn), "{item:?}");
        for command in draw_list(&world).commands() {
            if let Op::Sprite { name, pos, .. } = &command.op
                && command.tag.is_some_and(|tag| tag.kind == HUD_TAG && tag.id == MENU_ID)
            {
                assert!(SAMPLE.contains(*pos), "{item:?}'s {name} at {pos:?}");
            }
        }
    }
    assert!(SAMPLE.bottom() <= 170.0, "over the hint bar");
}

#[test]
fn every_row_of_a_menu_has_a_picture_that_is_in_the_assets_and_clear_of_its_text() {
    use logger::icons::{self, ICON_ID, SIZE};
    let assets = engine::assets::Assets::of::<World>().expect("the assets load");
    let there = |(name, frame): icons::Icon| {
        let sprite = assets.sprite(name).unwrap_or_else(|| panic!("no {name}"));
        assert!((frame as usize) < sprite.frame_count(), "{name} has no frame {frame}");
        assert_eq!((sprite.width() as f32, sprite.height() as f32), (SIZE, SIZE), "{name}");
    };
    Item::ALL.into_iter().for_each(|item| there(icons::item(item)));
    let mut world = open();
    for tab in [Tab::Orders, Tab::Stock, Tab::Scrap, Tab::Shop] {
        world.menu = Some(Menu { tab, row: 0, store: Store::Warehouse, work: 0 });
        let count = row_count(&world, tab) as usize;
        assert!((0..count).all(|row| icons::icon(&world, tab, row).is_some_and(|icon| {
            there(icon);
            true
        })));
        assert_eq!(icons::icon(&world, tab, count), None);
        let list = draw_list(&world);
        let drawn: Vec<Vec2> = (list.tagged(HUD_TAG))
            .filter(|command| command.tag.is_some_and(|tag| tag.id == ICON_ID))
            .filter_map(|command| match &command.op {
                Op::Sprite { pos, .. } => Some(*pos),
                _ => None,
            })
            .collect();
        assert_eq!(drawn.len(), count);
        assert!(drawn.iter().all(|at| at.x + SIZE <= logger::menu::TEXT_LEFT + 16.0 && PANEL.contains(*at)));
    }
}
