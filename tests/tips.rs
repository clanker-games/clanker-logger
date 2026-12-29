//! Tips (D89): a line once, above the hint bar, the first time a step of the
//! giant oaks' chain matters, and a notice when a shop puts something new on
//! sale; each tip kept as seen in a save, the clock of a line still under the
//! map screen, and nothing with `[hud] tips` off. With them, the hint bar's
//! near misses: the jinker near a giant's log but not at its butt, and near
//! the shed's bay but not lined up in it.

use crate::common;

use common::{draw_list, hold, world_at};
use engine::prelude::*;
use logger::hud::{COLUMNS, hints, line};
use logger::save::{self, Kept};
use logger::tips::{self, Note, TIP_TAG, Tip};
use logger::{Event, Facing, Item, Store, World};

/// The line shown above the bar, as text.
fn tip(world: &World) -> String {
    tips::shown(world).map(|hints| line(&hints)).unwrap_or_default()
}

/// The steps a tip shows.
fn steps(world: &World) -> u32 {
    (world.tuning.hud.tip_seconds * 60.0).round() as u32
}

fn bought(item: Item) -> Event {
    Event::Bought { item, price: 0, money: 0 }
}

#[test]
fn a_new_game_and_a_load_show_nothing_new() {
    let mut world = world_at("clearing");
    hold(&mut world, Input::NONE, 2);
    assert_eq!(tip(&world), "");
    assert!(world.tips.queue.is_empty());
    // A load with much on sale takes it all as known.
    let kept = Kept {
        bought: vec![Item::BowSaw, Item::Barn, Item::Tractor, Item::Cow],
        ..Kept::default()
    };
    let mut loaded = World::load(1, logger::Tuning::default(), &Save::of(&kept)).expect("the save loads");
    hold(&mut loaded, Input::NONE, 2);
    assert_eq!(tip(&loaded), "");
}

#[test]
fn something_new_on_sale_is_noticed_once_a_shop() {
    let mut world = world_at("clearing");
    hold(&mut world, Input::NONE, 1);
    world.bought.push(Item::BowSaw);
    hold(&mut world, Input::NONE, 1);
    assert_eq!(tip(&world), "New at TOOLS: Chainsaw");
    { let n = steps(&world); hold(&mut world, Input::NONE, n); }
    assert_eq!(tip(&world), "");
    // The tractor puts five things on sale at the garage: one line.
    world.bought.push(Item::Tractor);
    hold(&mut world, Input::NONE, 1);
    assert_eq!(tip(&world), "New at GARAGE: 5 things");
    { let n = steps(&world); hold(&mut world, Input::NONE, n); }
    // The jinker puts the saw shed in the warehouse's menu.
    world.bought.push(Item::Jinker);
    hold(&mut world, Input::NONE, 1);
    assert_eq!(tip(&world), "New at warehouse: Saw shed");
}

#[test]
fn buying_the_chainsaw_and_the_jinker_tips_once_each_in_turn() {
    let mut world = world_at("clearing");
    hold(&mut world, Input::NONE, 1);
    tips::step(&mut world, &[bought(Item::Chainsaw), bought(Item::Jinker)]);
    assert_eq!(tip(&world), "Giant oaks in the hills:  Enter map");
    { let n = steps(&world) - 1; hold(&mut world, Input::NONE, n); }
    assert_eq!(tip(&world), "Giant oaks in the hills:  Enter map", "shown its whole time");
    hold(&mut world, Input::NONE, 1);
    assert_eq!(tip(&world), "Shift at the barn puts the jinker on");
    { let n = steps(&world); hold(&mut world, Input::NONE, n); }
    assert_eq!(tip(&world), "");
    // Seen, never again.
    tips::step(&mut world, &[bought(Item::Chainsaw)]);
    assert_eq!(tip(&world), "");
    assert_eq!(world.tips.seen, [Tip::Giants, Tip::Jinker]);
}

#[test]
fn the_map_screen_holds_a_tip_s_clock() {
    let mut world = world_at("clearing");
    hold(&mut world, Input::NONE, 1);
    tips::step(&mut world, &[bought(Item::Chainsaw)]);
    let start = Input {
        start: true,
        ..Input::NONE
    };
    hold(&mut world, start, 1);
    assert!(logger::overview::open(&world));
    assert_eq!(tip(&world), "", "the map covers the band");
    assert_eq!(draw_list(&world).tagged(TIP_TAG).count(), 0);
    { let n = 3 * steps(&world); hold(&mut world, Input::NONE, n); }
    hold(&mut world, start, 1);
    assert!(!logger::overview::open(&world));
    assert_eq!(tip(&world), "Giant oaks in the hills:  Enter map", "still there once the map closes");
}

#[test]
fn the_jinker_s_steps_tip_at_the_wheel_the_bay_and_the_shed() {
    let mut world = world_at("jinker");
    hold(&mut world, Input::NONE, 1);
    assert_eq!(tip(&world), "hold Shift at a giant's butt to winch");
    let mut world = world_at("shed");
    hold(&mut world, Input::NONE, 1);
    assert_eq!(tip(&world), "Shift by the shed's cradle lays it in");
    let mut world = world_at("saw_shed");
    hold(&mut world, Input::NONE, 1);
    assert_eq!(tip(&world), "Z at the shed's door to saw it");
}

#[test]
fn the_tips_seen_are_kept_in_a_save() {
    let mut world = world_at("jinker");
    hold(&mut world, Input::NONE, 1);
    let kept = save::kept(&world);
    assert_eq!(kept.tips, [Tip::Winch]);
    let mut loaded = World::load(1, logger::Tuning::default(), &Save::of(&kept)).expect("the save loads");
    assert_eq!(loaded.tips.seen, [Tip::Winch]);
    // Back at the wheel with the jinker, no tip again.
    let mut jinker = world_at("jinker");
    jinker.tips.seen = loaded.tips.seen.clone();
    hold(&mut jinker, Input::NONE, 1);
    assert_eq!(tip(&jinker), "");
    hold(&mut loaded, Input::NONE, 1);
    loaded.check_invariants().unwrap();
    // A save from before has seen none.
    let old = Kept {
        money: 5,
        ..Kept::default()
    };
    let loaded = World::load(1, logger::Tuning::default(), &Save::of(&old)).expect("the save loads");
    assert!(loaded.tips.seen.is_empty());
}

#[test]
fn tips_off_show_and_keep_nothing() {
    let mut tuning = common::tuning_at("jinker");
    tuning.hud.tips = false;
    let mut world = World::new(1, tuning);
    hold(&mut world, Input::NONE, 1);
    world.bought.push(Item::Capacity);
    hold(&mut world, Input::NONE, 1);
    assert_eq!(tip(&world), "");
    assert!(world.tips.seen.is_empty() && world.tips.queue.is_empty());
    assert_eq!(draw_list(&world).tagged(TIP_TAG).count(), 0);
    // The hint bar off takes the tips with it.
    let mut world = world_at("jinker");
    world.tuning.hud.hints = false;
    hold(&mut world, Input::NONE, 1);
    assert_eq!(tip(&world), "");
}

#[test]
fn a_tip_is_drawn_in_its_band_above_the_bar() {
    let mut world = world_at("jinker");
    hold(&mut world, Input::NONE, 1);
    let list = draw_list(&world);
    let texts: Vec<String> = (list.tagged(TIP_TAG))
        .filter_map(|c| match &c.op {
            Op::Text { pos, text, .. } => {
                assert!(pos.y >= tips::BAND.y && pos.y + 8.0 <= tips::BAND.bottom(), "{pos:?}");
                Some(text.clone())
            }
            _ => None,
        })
        .collect();
    assert_eq!(texts, ["hold {shift}", "at a giant's butt to winch"]);
    assert!(tips::BAND.bottom() <= logger::hud::BAR.band.y, "clear of the bar");
    assert!(tips::BAND.y >= logger::menu::PANEL.bottom(), "clear of the menu");
}

#[test]
fn every_tip_and_notice_fits_its_band() {
    let world = world_at("clearing");
    for tip in Tip::ALL {
        let text = line(&tip.line());
        assert!(text.len() < COLUMNS, "{text:?}");
    }
    let stores = [Store::Warehouse, Store::Workshop, Store::Farm, Store::Hardware, Store::Garage];
    for store in stores {
        let items: Vec<Item> = Item::ALL.into_iter().filter(|item| item.store() == Some(store)).collect();
        for &item in &items {
            let text = line(&Note::New(vec![item]).line(&world));
            assert!(text.len() < COLUMNS, "{text:?}");
        }
        let text = line(&Note::New(items).line(&world));
        assert!(text.len() < COLUMNS, "{text:?}");
    }
}

#[test]
fn the_jinker_near_a_giant_s_log_but_not_its_butt_says_back_up() {
    let mut world = world_at("jinker");
    assert!(logger::jinker::target(&world).is_some());
    assert!(!line(&hints(&world)).contains("back up"), "{}", line(&hints(&world)));
    // The log a few cells further off, its butt out of the winch's reach.
    let log = world.trunks.last_mut().expect("the giant's log");
    let (dx, dy) = match log.toward {
        Facing::Left => (-1, 0),
        Facing::Right => (1, 0),
        Facing::Up => (0, -1),
        Facing::Down => (0, 1),
    };
    log.base = Cell::new((log.base.col as i32 + 4 * dx) as u32, (log.base.row as i32 + 4 * dy) as u32);
    assert!(logger::jinker::target(&world).is_none());
    assert!(logger::jinker::near_log(&world));
    assert!(line(&hints(&world)).contains("back up to its butt"), "{}", line(&hints(&world)));
    // Far off, nothing.
    world.trunks.clear();
    assert!(!logger::jinker::near_log(&world));
}

#[test]
fn the_loaded_jinker_near_the_bay_says_line_up() {
    let mut world = world_at("shed");
    assert!(logger::shed::in_bay(&world));
    assert!(line(&hints(&world)).contains("into cradle"), "{}", line(&hints(&world)));
    let log = world.jinker.as_mut().and_then(|jinker| jinker.log.take());
    if let Some(tractor) = world.tractor.as_mut() {
        tractor.at.1 -= 24;
    }
    logger::jinker::hitch(&mut world, log);
    assert!(!logger::shed::in_bay(&world));
    assert!(logger::shed::near_bay(&world));
    assert!(line(&hints(&world)).contains("line up along the cradle"), "{}", line(&hints(&world)));
}

#[test]
fn seeds_new_on_sale_once_the_nursery_stands_name_the_nursery() {
    // The nursery (D88) sells the acorns and maple saplings once it stands,
    // so their notice names it, not the farm.
    let world = world_at("nursery_built");
    assert_eq!(logger::shop::seller(&world, Item::Acorn), Some(Store::Nursery));
    let text = line(&Note::New(vec![Item::Acorn, Item::MapleSapling]).line(&world));
    assert!(text.contains("NURSERY"), "{text:?}");
    assert!(text.len() < COLUMNS, "{text:?}");
}
