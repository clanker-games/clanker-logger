//! Roped lots (D100): a building bought with something on its lot is paid
//! for and roped off, not refused; it begins of itself once the lot is clear;
//! the rope, the shop's row and the hint bar say so; nothing more goes into
//! the lot; and a save keeps it waiting.

use crate::common;

use common::{A, DOWN, RIGHT, draw_list, held, no_calls, press, world_at};
use engine::prelude::*;
use logger::barn::{self, Blocker};
use logger::hud::{hints, line};
use logger::menu::{self, Offer, Tab};
use logger::planting::{self, Refusal};
use logger::tools::Tool;
use logger::{Barn, Event, Facing, Item, Store, Truck, World, roped, save, shop};

fn bar(world: &World) -> String {
    line(&hints(world))
}

/// The warehouse's menu on the barn's row of its shop.
fn barn_row(world: &mut World) {
    press(world, A);
    while world.menu.map(|menu| menu.tab) != Some(Tab::Shop) {
        press(world, RIGHT);
    }
    let row = shop::for_sale(world, Store::Warehouse).iter().position(|&item| item == Item::Barn).unwrap();
    for _ in 0..row {
        press(world, DOWN);
    }
}

/// The sapling on the barn's lot chopped out, as two chops of the axe do.
fn chop_out(world: &mut World) -> Vec<Event> {
    let id = world.planted.last().expect("the sapling on the lot").id;
    let mut events = Vec::new();
    for _ in 0..world.tuning.felling.sapling_chops {
        planting::chop(world, id, Tool::Axe, &mut events);
    }
    events
}

#[test]
fn a_barn_bought_with_a_sapling_on_its_lot_is_paid_for_and_roped_off() {
    let world = world_at("roped");
    // Paid for, its timber gone, and not owned: no site, no tractor on sale.
    assert_eq!(world.roped, [Item::Barn]);
    assert_eq!((world.money, barn::have(&world), world.barn), (0, 0, None));
    assert!(!shop::owned(&world, Item::Barn) && !barn::owned(&world));
    assert!(!shop::on_sale(&world, Item::Tractor));
    let young = world.planted.last().unwrap().cell;
    assert_eq!(roped::blocker(&world, Item::Barn), Some(Blocker::Solid { cell: young }));
    // The lot is plain ground still, with a rope round it and four stakes.
    assert!(barn::cells(&world).iter().all(|&cell| world.map.kind(cell) != Some("building")));
    let lot = barn::lot(&world);
    let list = draw_list(&world);
    let rope: Vec<Rect> = (list.tagged(roped::ROPE_TAG))
        .filter_map(|command| match command.op {
            Op::Rect { rect, .. } => Some(rect),
            _ => None,
        })
        .collect();
    assert!(rope.len() > 8, "{} pieces of rope", rope.len());
    for piece in &rope {
        let near = Rect::new(lot.x - 2.0, lot.y - 3.0, lot.w + 4.0, lot.h + 5.0);
        assert!(near.contains_rect(*piece), "{piece:?} is on the edge of {lot:?}");
    }
    for corner in [vec2(lot.x, lot.y), vec2(lot.right() - 1.0, lot.bottom() - 1.0)] {
        assert!(rope.iter().any(|piece| piece.contains(corner)), "the rope reaches {corner:?}");
    }
    world.check_invariants().unwrap();
}

#[test]
fn the_shops_row_and_the_hint_bar_say_what_is_in_the_way() {
    let mut world = world_at("roped");
    barn_row(&mut world);
    assert_eq!(menu::offer(&world), Offer::Roped);
    let row = menu::lines(&world).into_iter().find(|line| line.contains("Barn")).expect("the barn's row");
    assert!(row.contains("roped off") && !row.contains('$'), "{row}");
    assert!(bar(&world).starts_with("barn: chop the sapling"), "{}", bar(&world));
    // Bought once: `a` again takes nothing and says nothing.
    assert!(press(&mut world, A).is_empty());
    assert_eq!((world.money, &world.roped[..]), (0, &[Item::Barn][..]));
    // On foot at the rope, the same words; away from it, none.
    press(&mut world, Input { b: true, ..Input::NONE });
    assert_eq!(roped::near(&world), None);
    let lot = barn::lot(&world);
    world.player = logger::Player::standing_at((lot.center().x as i32, lot.bottom() as i32 + 6));
    assert_eq!(roped::near(&world), Some(Item::Barn));
    assert_eq!(bar(&world), "barn: chop the sapling");
    // Standing on the lot, the sapling still comes before the logger.
    world.player = logger::Player::standing_at((lot.center().x as i32, lot.center().y as i32));
    assert_eq!(roped::blocker(&world, Item::Barn), Some(Blocker::Logger));
    assert_eq!(roped::hint(&world, Item::Barn), "barn: chop the sapling");
    let mut alone = world.clone();
    alone.planted.clear();
    for cell in barn::cells(&alone) {
        alone.map.set(cell, "grass");
    }
    assert_eq!(roped::hint(&alone, Item::Barn), "barn: step off its lot");
    // Every building's words for everything that can be in its way fit.
    let cell = world.planted.last().unwrap().cell;
    for item in roped::ITEMS {
        for by in [Blocker::Logger, Blocker::Cow, Blocker::Vehicle, Blocker::Wood { trunk: 1 }, Blocker::Solid { cell }] {
            let words = format!("{}: {}", roped::name(item), roped::remedy(&world, by));
            assert!(words.len() < logger::hud::COLUMNS, "{words}");
        }
    }
}

#[test]
fn the_lot_cleared_the_barn_begins_of_itself_and_stands_the_next_morning() {
    let mut world = world_at("roped");
    assert!(no_calls(held(&mut world, Input::NONE, 30)).is_empty(), "nothing while the sapling stands");
    let chopped = chop_out(&mut world);
    assert!(matches!(chopped.last(), Some(Event::SaplingCleared { .. })), "{chopped:?}");
    assert_eq!(roped::blocker(&world, Item::Barn), None);
    assert_eq!(roped::hint(&world, Item::Barn), "barn: lot clear");
    // The next step it begins: owned, a site, the rope gone.
    let events = no_calls(held(&mut world, Input::NONE, 1));
    assert_eq!(events, [Event::LotCleared { item: Item::Barn }]);
    assert!(world.roped.is_empty() && shop::owned(&world, Item::Barn));
    assert_eq!(world.barn, Some(Barn { built: false }));
    assert!(barn::cells(&world).iter().all(|&cell| world.map.kind(cell) == Some("building")));
    assert!(draw_list(&world).tagged(roped::ROPE_TAG).next().is_none());
    world.check_invariants().unwrap();
    let mut events = Vec::new();
    logger::clock::morning(&mut world, true, &mut events);
    assert!(events.contains(&Event::BarnBuilt), "{events:?}");
    assert!(barn::built(&world) && shop::on_sale(&world, Item::Tractor));
}

#[test]
fn a_truck_parked_on_the_lot_ropes_it_off_until_it_is_driven_away() {
    let mut world = world_at("barn_ready");
    world.bought.push(Item::Truck);
    let lot = barn::lot(&world).center();
    world.truck = Some(Truck::standing_at((lot.x as i32, lot.y as i32)));
    barn_row(&mut world);
    let events = press(&mut world, A);
    assert_eq!(events[1], Event::LotRoped { item: Item::Barn, by: Blocker::Vehicle });
    // The tip's band says what to do.
    let tip = logger::tips::shown(&world).map(|hints| line(&hints));
    assert_eq!(tip.as_deref(), Some("Clear the barn's lot and it builds"));
    held(&mut world, Input::NONE, 20);
    assert!(world.barn.is_none());
    // Moved off, the barn begins with the menu still open.
    let yard = logger::warehouse::drop_zone(&world.map, world.warehouse);
    world.truck = Some(Truck::standing_at((yard.center().x as i32 - 60, yard.center().y as i32 + 40)));
    assert_eq!(roped::blocker(&world, Item::Barn), None, "the truck is clear of the lot");
    let events = no_calls(held(&mut world, Input::NONE, 1));
    assert_eq!(events, [Event::LotCleared { item: Item::Barn }]);
    assert_eq!(menu::offer(&world), Offer::Owned);
}

#[test]
fn nothing_more_goes_into_a_lot_roped_off() {
    let mut world = world_at("roped");
    let lot = barn::cells(&world);
    let young = world.planted.last().unwrap().cells();
    // No sapling.
    world.saplings = 3;
    let free: Vec<Cell> = lot.iter().copied().filter(|cell| !young.contains(cell)).collect();
    let refused = free.iter().filter(|&&cell| planting::refusal(&world, cell) == Some(Refusal::Roped)).count();
    assert!(refused > 0, "cells of the lot refuse a sapling for the rope");
    assert!(free.iter().all(|&cell| planting::refusal(&world, cell).is_some()));
    // Nothing set down: its box is among those kept clear.
    assert!(logger::decor::kept_clear(&world).contains(&barn::lot(&world)));
    // No log put down across it.
    let mut trunk = world_at("by_trunk").trunks.remove(0);
    trunk.base = *free.last().unwrap();
    trunk.toward = logger::Facing::Left;
    trunk.offset = 0;
    trunk.half_meters = 8;
    assert!(trunk.cells(&world.map).iter().any(|&cell| roped::on_cell(&world, cell)));
    assert!(logger::haul::put_blocker(&world, &trunk).is_some());
    world.roped.clear();
    assert_eq!(logger::haul::put_blocker(&world, &trunk), None, "the rope alone kept it off");
    world.roped.push(Item::Barn);
    // Off the lot none of it is refused for the rope.
    assert!(!roped::on_cell(&world, Cell::new(lot[0].col, lot[0].row.saturating_sub(4))));
    // Begun, the rope's refusals are gone with it.
    chop_out(&mut world);
    held(&mut world, Input::NONE, 1);
    assert!(roped::lots(&world).is_empty());
}

#[test]
fn a_save_keeps_the_lot_roped_off_and_the_barn_begins_after_the_load() {
    let world = world_at("roped");
    let kept = save::kept(&world);
    assert_eq!(kept.roped, [Item::Barn]);
    assert!(!kept.bought.contains(&Item::Barn));
    let mut loaded = World::load(1, common::tuning_at("clearing"), &Save::of(&kept)).expect("the save loads");
    assert_eq!(loaded.roped, [Item::Barn]);
    assert_eq!((loaded.money, barn::have(&loaded), loaded.barn), (0, 0, None));
    assert_eq!(loaded.planted.len(), 1, "the sapling in its way is kept");
    loaded.check_invariants().unwrap();
    chop_out(&mut loaded);
    let events = no_calls(held(&mut loaded, Input::NONE, 1));
    assert!(events.contains(&Event::LotCleared { item: Item::Barn }), "{events:?}");
    assert_eq!(loaded.barn, Some(Barn { built: false }));
    // A save from before D100 has no lots roped off.
    let old = World::load(1, common::tuning_at("clearing"), &Save::of(&MoneyOnly { money: 120 })).expect("an old save loads");
    assert!(old.roped.is_empty());
}

/// A save written before most of `Kept`'s fields: only its money.
#[derive(serde::Serialize)]
struct MoneyOnly {
    money: u32,
}

/// The way the led cow came across a lot is forgotten as a building goes up on
/// it, and the way she has yet to walk keeps it roped off.
#[test]
fn a_lot_the_led_cow_has_just_crossed_is_built_on() {
    let led = |from: i32, to: i32| {
        let mut world = world_at("barn_ready");
        world.bought.push(Item::Cow);
        let lot = barn::lot(&world);
        let y = lot.center().y as i32 + 2;
        let (from, to) = (lot.x as i32 + from, lot.x as i32 + to);
        let step = (to - from).signum();
        let trail: Vec<(i32, i32)> = (0..=(to - from).abs()).map(|k| (from + k * step, y)).collect();
        world.player = logger::Player::standing_at((to, y));
        world.player.facing = if step < 0 { Facing::Left } else { Facing::Right };
        let mut cow = logger::Cow::standing_at((to, y), &world.tuning.cow);
        cow.place = trail.len() - 1 - world.tuning.cow.gap as usize;
        (cow.trail, cow.led, cow.facing) = (trail, true, world.player.facing);
        world.cow = Some(cow);
        world.check_invariants().expect("the cow led over the lot");
        world
    };
    let mut world = led(40, -34);
    assert!(world.cow.as_ref().unwrap().trail.iter().any(|&at| logger::cow::body_at(at).overlaps(barn::lot(&world))));
    assert_eq!(barn::blocker(&world), None);
    assert!(shop::buy(&mut world, Item::Barn, &mut Vec::new()));
    assert!(world.barn.is_some());
    world.check_invariants().expect("the barn begun behind her");
    // Her sled still on it, she keeps it off.
    let world = led(40, -20);
    assert_eq!(barn::blocker(&world), Some(Blocker::Cow));
}
