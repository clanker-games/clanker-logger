//! The hint bar (D25): what the keys do right now, named along the bottom of the
//! screen, and nothing when there is nothing to do.

use crate::common;

use common::{UP, draw_list, hold, world_at};
use engine::prelude::*;
use logger::World;
use logger::hud::{COLUMNS, HUD_TAG, hints, line};

fn bar(world: &World) -> String {
    line(&hints(world))
}

/// The bar's words as drawn at the keyboard.
fn drawn(world: &World) -> Vec<String> {
    drawn_for(world, Device::Keyboard)
}

/// The bar's words as drawn: every text command tagged `hud`, its buttons
/// named for `device` as the window names them (D94).
fn drawn_for(world: &World, device: Device) -> Vec<String> {
    let mut list = draw_list(world);
    list.name_buttons(device);
    (list.tagged(HUD_TAG))
        .filter_map(|c| match &c.op {
            Op::Text { text, .. } => Some(text.clone()),
            _ => None,
        })
        .collect()
}

#[test]
fn nothing_to_do_shows_no_bar() {
    // On the first day, the bar names the map when it has nothing else (D52).
    let mut world = world_at("clearing");
    assert_eq!(bar(&world), "Enter map");
    world.clock.day = 2;
    assert_eq!(bar(&world), "");
    assert_eq!(draw_list(&world).tagged(HUD_TAG).count(), 0);
}

#[test]
fn a_tree_in_reach_says_chop_or_that_its_way_is_blocked() {
    assert_eq!(bar(&world_at("ready_to_fell")), "Z chop");
    // Before the last chop a blocked tree still chops.
    let mut world = world_at("fell_blocked");
    assert_eq!(bar(&world), "Z chop");
    let index = logger::felling::target(&world.player, &world.map, &world.trees).unwrap();
    world.trees[index].chops = world.tuning.felling.chops - 1;
    assert_eq!(bar(&world), "blocked: fell another way");
}

#[test]
fn a_piece_at_hand_says_tap_to_cut_and_hold_to_lift() {
    assert_eq!(bar(&world_at("pieces")), "Z cut  hold Z lift 2 m");
    assert_eq!(bar(&world_at("by_trunk")), "Z cut  11 m too heavy to lift");
}

#[test]
fn cut_mode_names_the_cut_the_mark_and_leaving() {
    let mut world = world_at("cutting");
    assert_eq!(bar(&world), "Z cut here  <> move mark  X done");
    // On a cut already made, `a` does nothing, so it is not offered.
    let mark = world.cut.unwrap().mark;
    logger::bucking::buck(&mut world, 0, mark);
    assert_eq!(bar(&world), "<> move mark  X done");
    // A trunk lying north to south slides with up and down.
    let mut world = world_at("tree_felled");
    let trunk = world.trunks[0].clone();
    world.cut = Some(logger::Cut {
        line: trunk.line(),
        mark: 4,
        bites: 0,
        way: 0,
        held: 0,
    });
    assert_eq!(bar(&world), "Z cut here  ^v move mark  X done");
}

#[test]
fn carrying_names_putting_down_and_in_the_zone_delivering() {
    let mut world = world_at("carrying");
    assert_eq!(bar(&world), "X put down");
    hold(&mut world, UP, 24);
    // Facing the warehouse, the wall blocks putting down, so it is not offered.
    assert_eq!(bar(&world), "Z deliver 0/12");
    hold(&mut world, common::DOWN, 1);
    assert_eq!(bar(&world), "Z deliver 0/12  X put down");
    // Full, and facing the warehouse where it cannot be put down.
    assert_eq!(bar(&world_at("stock_full")), "stock full 12/12");
}

#[test]
fn the_bar_is_drawn_along_the_bottom_with_the_keys_apart() {
    let world = world_at("pieces");
    assert_eq!(drawn(&world), ["Z", "cut", "hold Z", "lift 2 m"]);
    // On a pad the window names the same buttons A, and nothing moves (D94).
    assert_eq!(drawn_for(&world, Device::Pad), ["A", "cut", "hold A", "lift 2 m"]);
    assert_eq!(logger::hud::BAR.line(&hints(&world), Device::Pad), "A cut  hold A lift 2 m");
    let list = draw_list(&world);
    for command in list.tagged(HUD_TAG) {
        if let Op::Text { pos, .. } = &command.op {
            assert!(pos.y >= 169.0 && pos.y + 8.0 <= 180.0, "{pos:?}");
        }
    }
    // The last commands of the frame: drawn over everything, in screen space.
    let last = list.commands().last().unwrap();
    assert!(last.tag.is_some_and(|t| t.kind == HUD_TAG) || last.debug);
}

#[test]
fn hints_off_hide_the_bar() {
    let mut world = world_at("pieces");
    world.tuning.hud.hints = false;
    assert_eq!(draw_list(&world).tagged(HUD_TAG).count(), 0);
}

#[test]
fn every_line_fits_the_screen() {
    // From each start, every line the bar shows over a mashed run fits.
    common::each(&logger::scenarios::STARTS, |start| {
        let mut world = world_at(start);
        let mut rng = Rng::new(7);
        for _ in 0..200 {
            let input = Input {
                left: rng.chance(0.2),
                right: rng.chance(0.2),
                up: rng.chance(0.2),
                down: rng.chance(0.2),
                a: rng.chance(0.4),
                b: rng.chance(0.1),
                ..Input::NONE
            };
            hold(&mut world, input, rng.range_i32(1, 20) as u32);
            let text = bar(&world);
            assert!(text.len() < COLUMNS, "{start}: `{text}` is {} glyphs", text.len());
        }
    });
}

#[test]
fn in_the_drop_zone_with_empty_hands_the_bar_offers_the_warehouse() {
    assert_eq!(bar(&world_at("at_warehouse")), "Z warehouse");
    // A step below the zone, it does not.
    let mut world = world_at("at_warehouse");
    hold(&mut world, common::DOWN, 16);
    assert_eq!(bar(&world), "Enter map");
}

#[test]
fn the_open_menu_names_what_a_does_on_the_row_picked() {
    let mut world = World::new(1, common::priced("menu"));
    // An order the stock fills, then one it is a piece short of.
    assert_eq!(bar(&world), "Z fill  ^v pick  <> tab  X close");
    common::press(&mut world, common::DOWN);
    assert_eq!(bar(&world), "need 1 more  ^v pick  <> tab  X close");
    // The stock: a 2 m piece is taken out, and on the scrap tab sells for $4.
    common::press(&mut world, common::RIGHT);
    assert_eq!(bar(&world), "Z take out  ^v pick  <> tab  X close");
    common::press(&mut world, common::RIGHT);
    assert_eq!(bar(&world), "Z sell $4  ^v pick  <> tab  X close");
    // The shop: the bigger warehouse out of reach, in reach, owned.
    common::press(&mut world, common::RIGHT);
    assert_eq!(bar(&world), "short $150  ^v pick  <> tab  X close");
    world.money = 150;
    assert_eq!(bar(&world), "Z buy  ^v pick  <> tab  X close");
    common::press(&mut world, common::A);
    assert_eq!(bar(&world), "owned  ^v pick  <> tab  X close");
    // An empty stock has no row to pick.
    world.stock.clear();
    common::press(&mut world, common::LEFT);
    assert_eq!(bar(&world), "no wood in stock  <> tab  X close");
    // Shut, the bar is the world's again.
    common::press(&mut world, common::B);
    assert_eq!(bar(&world), "Z warehouse");
}

#[test]
fn a_line_too_long_closes_its_gaps_and_then_drops_the_menu_s_arrows() {
    // The warehouse's menu with a long first hint would run past the
    // screen's edge: its gaps close to a space, and every hint stays.
    let world = World::new(1, common::priced("menu"));
    assert_eq!(bar(&world), "Z fill  ^v pick  <> tab  X close");
    let mut long = hints(&world);
    long[0].text = "fill the order".to_string();
    let fitted = logger::hud::fit(long.clone());
    assert_eq!(line(&fitted), "Z fill the order ^v pick <> tab X close");
    assert!(line(&fitted).len() <= COLUMNS);
    // Longer still, `<> tab` goes first and then `^v pick`; the way out stays.
    long[0].text = "fill the order for them all".to_string();
    let fitted = logger::hud::fit(long);
    assert_eq!(line(&fitted), "Z fill the order for them all  X close");
}

#[test]
fn walking_up_to_a_home_in_town_the_bar_says_whose_it_is() {
    // D104: on foot before a home's door, who lives there.
    let mut world = world_at("town");
    let map = world.town.map.clone();
    let stand = |world: &mut World, home: usize| {
        let front = logger::town::home_front(&map, home);
        world.player = logger::Player::standing_at((front.center().x as i32, front.y as i32 + 6));
        world.player.facing = logger::Facing::Up;
    };
    for (home, name) in [(0, "Mabel & Otto's"), (1, "June's"), (2, "Hank's"), (3, "Rosa's")] {
        stand(&mut world, home);
        assert!(bar(&world).starts_with(name), "home {home}: {}", bar(&world));
    }
    // Down the lane, no one's until someone moves in.
    stand(&mut world, 4);
    assert!(!bar(&world).contains("Nell"), "{}", bar(&world));
    let mut world = world_at("homes_built");
    stand(&mut world, 4);
    assert!(bar(&world).starts_with("Nell's"), "{}", bar(&world));
    // Away from the homes, no name.
    let arrive = world.town.map.spawns_of("arrive").next().unwrap();
    world.player = logger::Player::on_cell(&world.town.map, arrive);
    assert!(!bar(&world).contains("'s"), "{}", bar(&world));
}
