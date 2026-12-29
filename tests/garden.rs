//! The garden's goods (D90): packs of paths, flowers, a shrub, a gnome, a
//! bird bath and a fountain sold at the farm and the hardware store, again and
//! again, never sold back; kept in the warehouse apart from the shelf and
//! taken out into the arms, never onto the truck; set down and picked up as a
//! decoration; a path flat and walked on, nothing set down on it and no
//! building raised over it; a bird at the bird bath; the fountain running; and
//! all of it kept in a save.

use crate::common;

use common::{A, B, UP, draw_list, held, index_of, no_calls, press, priced, world_at};
use engine::prelude::*;
use logger::decor::{self, DECOR_TAG, Refusal, refusal};
use logger::garden::{self, PATH_STONE};
use logger::hud::{hints, line};
use logger::shop::{self, Item, for_sale};
use logger::warehouse::{self, Out, Stored};
use logger::{Armful, Event, Good, Store, World, save, workshop};

fn bar(world: &World) -> String {
    line(&hints(world))
}

/// The decorating scenario with an armful of `count` of `good` in place of
/// the bench, the logger facing open grass.
fn carrying(good: Good, count: u32) -> World {
    let mut world = world_at("decorating");
    world.arms = Some(Armful { good, count });
    world
}

#[test]
fn the_farm_and_the_hardware_store_sell_the_garden_packs_again_and_again() {
    let mut world = World::new(1, priced("town"));
    let farm: Vec<Item> = for_sale(&world, Store::Farm).into_iter().filter(|item| matches!(item, Item::Garden(_))).collect();
    let hardware: Vec<Item> =
        (for_sale(&world, Store::Hardware).into_iter()).filter(|item| matches!(item, Item::Garden(_))).collect();
    // The flowers, and what draws the animals (D101).
    let flowers =
        [Good::Tulips, Good::Daisies, Good::Bluebells, Good::Shrub, Good::BirdFeeder, Good::SaltLick, Good::CornTrough];
    assert_eq!(farm, flowers.map(Item::Garden));
    let hard = [Good::GravelPath, Good::StonePath, Good::BrickPath, Good::Gnome, Good::BirdBath, Good::Fountain];
    assert_eq!(hardware, hard.map(Item::Garden));
    // Every garden good is sold, by one of the two.
    assert_eq!(farm.len() + hardware.len(), garden::GOODS.len());
    // The first guesses at the packs, from tuning.toml.
    let tuning = &world.tuning.shop;
    let packs: Vec<(String, u32)> =
        (garden::GOODS.into_iter()).map(|good| (Item::Garden(good).name(tuning), Item::Garden(good).price(tuning))).collect();
    let expected = [
        ("8 stone paths", 160),
        ("8 brick paths", 240),
        ("8 gravel paths", 40),
        ("4 beds of tulips", 80),
        ("4 beds of daisies", 80),
        ("4 beds of bluebells", 80),
        ("2 shrubs", 150),
        ("Garden gnome", 250),
        ("Bird bath", 600),
        ("Fountain", 6000),
        ("Bird feeder", 120),
        ("Salt lick", 90),
        ("Corn trough", 150),
    ];
    assert_eq!(packs, expected.map(|(name, price)| (name.to_string(), price)));
    // Bought, a pack goes to the warehouse, and the same pack again; never owned.
    world.money = 500;
    let mut events = Vec::new();
    assert!(shop::buy(&mut world, Item::Garden(Good::StonePath), &mut events));
    assert!(shop::buy(&mut world, Item::Garden(Good::StonePath), &mut events));
    assert_eq!(world.money, 180);
    assert_eq!(world.garden, vec![Good::StonePath; 16]);
    assert!(world.bought.is_empty());
    assert!(world.goods.is_empty(), "the shelf holds none");
    assert_eq!(
        events[0],
        Event::Bought { item: Item::Garden(Good::StonePath), price: 160, money: 340 }
    );
    // Short of the money, refused.
    let before = world.clone();
    let mut events = Vec::new();
    assert!(!shop::buy(&mut world, Item::Garden(Good::BirdBath), &mut events));
    assert_eq!(events, [Event::PurchaseRefused { item: Item::Garden(Good::BirdBath), price: 600, money: 180 }]);
    assert_eq!(world, before);
    world.check_invariants().expect("sound");
}

#[test]
fn the_stock_tab_takes_garden_goods_out_into_the_arms_never_onto_the_truck() {
    let mut world = world_at("truck_door");
    let shelf = world.goods.clone();
    world.garden = [vec![Good::GravelPath; 10], vec![Good::Gnome]].concat();
    let rows = warehouse::stored(&world);
    assert!(rows.contains(&(Stored::Garden(Good::GravelPath), 10)), "{rows:?}");
    assert!(rows.contains(&(Stored::Garden(Good::Gnome), 1)), "{rows:?}");
    // The truck waits at the door, but the garden's goods go into the arms.
    assert!(warehouse::truck_at_door(&world));
    assert_eq!(warehouse::out_to(&world, Stored::Garden(Good::GravelPath)), Ok(Out::Arms));
    let mut events = Vec::new();
    assert!(warehouse::take(&mut world, Stored::Garden(Good::GravelPath), &mut events));
    assert_eq!(world.arms, Some(Armful { good: Good::GravelPath, count: 8 }));
    assert_eq!(world.garden.iter().filter(|&&good| good == Good::GravelPath).count(), 2);
    assert!(world.truck.as_ref().is_some_and(|truck| truck.goods.is_empty()));
    // Not onto the truck from the arms either, nor sold in town.
    assert!(!logger::truck::can_load(&world));
    assert!(workshop::sellable(&world).is_empty());
    // Back in the zone, `a` puts them back with the garden's, the shelf not
    // counting them.
    assert!(warehouse::in_zone(&world));
    assert_eq!(bar(&world).split("  ").next(), Some("Z put back"));
    let mut events = Vec::new();
    warehouse::deliver(&mut world, &mut events);
    assert_eq!(world.arms, None);
    assert_eq!(world.garden.iter().filter(|&&good| good == Good::GravelPath).count(), 10);
    assert_eq!(world.goods, shelf, "the shelf as it was");
    world.check_invariants().expect("sound");
}

#[test]
fn a_path_is_laid_flat_walked_on_and_picked_up() {
    let mut world = carrying(Good::StonePath, 8);
    let spot = decor::spot(&world).expect("a spot ahead");
    assert_eq!(spot.refused, None);
    assert_eq!(spot.cells.len(), 1);
    assert_eq!(bar(&world), "X set down");
    let cell = spot.cells[0];
    let events = no_calls(press(&mut world, B));
    assert!(matches!(events[..], [Event::Placed { good: Good::StonePath, .. }]), "{events:?}");
    assert_eq!(world.map.kind(cell), Some(PATH_STONE));
    assert!(!world.map.is_solid(cell));
    assert_eq!(world.arms, Some(Armful { good: Good::StonePath, count: 7 }));
    // The tile is the path's; no sprite stands on it among the figures.
    assert_eq!(draw_list(&world).tagged(DECOR_TAG).count(), 0);
    // Nothing else goes down on it: the next is refused while facing it.
    assert_eq!(refusal(&world, &[cell]), Some(Refusal::Taken { decor: world.yard.placed[0].id }));
    // A fresh `a` facing it adds it back to the armful.
    assert!(decor::can_add(&world));
    no_calls(press(&mut world, A));
    assert_eq!(world.arms, Some(Armful { good: Good::StonePath, count: 8 }));
    assert_ne!(world.map.kind(cell), Some(PATH_STONE));
    // Laid again, the logger walks onto it.
    press(&mut world, B);
    world.arms = None;
    let before = world.player.body.y;
    held(&mut world, UP, 12);
    assert!(world.player.body.y < before, "stopped at the path");
    assert_eq!(world.map.cell_at(world.player.feet()), Some(cell));
    world.check_invariants().expect("sound");
}

#[test]
fn a_held_a_lifts_a_path_ahead_with_empty_hands() {
    let mut world = carrying(Good::BrickPath, 1);
    let cell = decor::spot(&world).expect("a spot").cells[0];
    let ground = world.map.kind(cell).map(str::to_string);
    press(&mut world, B);
    assert_eq!(world.arms, None);
    assert_eq!(world.map.kind(cell), Some(garden::PATH_BRICK));
    assert!(decor::faced(&world).is_none(), "a path is not a standing decoration");
    assert_eq!(decor::faced_flat(&world), Some(0));
    assert_eq!(bar(&world), "hold Z pick up path");
    // A tap does nothing; held, it comes up.
    no_calls(press(&mut world, A));
    assert_eq!(world.yard.placed.len(), 1);
    let lift = world.tuning.haul.lift_steps;
    let events = no_calls(held(&mut world, A, lift + 1));
    assert!(events.iter().any(|event| matches!(event, Event::PickedUp { good: Good::BrickPath, .. })), "{events:?}");
    assert_eq!(world.arms, Some(Armful { good: Good::BrickPath, count: 1 }));
    assert_eq!(world.map.kind(cell).map(str::to_string), ground, "the ground it was laid on");
    world.check_invariants().expect("sound");
}

#[test]
fn flowers_the_gnome_and_the_fountain_stand_solid_and_the_fountain_runs() {
    for (good, cells) in [(Good::Tulips, 2), (Good::Shrub, 1), (Good::Gnome, 1), (Good::Fountain, 4)] {
        let mut world = carrying(good, 1);
        let spot = decor::spot(&world).expect("a spot");
        assert_eq!(spot.refused, None, "{good:?}");
        assert_eq!(spot.cells.len(), cells, "{good:?}");
        press(&mut world, B);
        for &cell in &spot.cells {
            assert!(world.map.is_solid(cell), "{good:?} at {cell}");
        }
        let id = world.yard.placed[0].id;
        index_of(&draw_list(&world), DECOR_TAG, id);
        world.check_invariants().expect("sound");
        if good == Good::Fountain {
            let frame = |world: &World| {
                let list = draw_list(world);
                let at = index_of(&list, DECOR_TAG, id);
                match list.commands()[at].op {
                    Op::Sprite { frame, .. } => frame,
                    _ => panic!("not a sprite"),
                }
            };
            let first = frame(&world);
            held(&mut world, Input::NONE, garden::FOUNTAIN_STEPS);
            assert_ne!(frame(&world), first, "the water runs");
        }
    }
}

#[test]
fn a_bird_stops_at_the_bird_bath_by_day() {
    let mut world = carrying(Good::BirdBath, 1);
    press(&mut world, B);
    let bath = world.yard.placed[0].clone();
    world.player = logger::Player::on_cell(&world.map, Cell::new(bath.cell.col, bath.cell.row + 6));
    let visit = (1..40).find(|&visit| {
        world.clock.tick = visit * decor::VISIT_STEPS;
        decor::perched(&world, &bath)
    });
    assert!(visit.is_some(), "no bird visits in 40 visits");
    assert_eq!(draw_list(&world).tagged(decor::PERCH_TAG).count(), 1);
}

#[test]
fn no_building_is_raised_over_a_path() {
    let mut world = world_at("decorating");
    // A path on the big kiln's lot, which takes decorations until it is
    // bought (D86), keeps the kiln off it.
    let lot = logger::kiln::cells(&world, logger::kiln::Which::Big, logger::kiln::BIG_LOT);
    let cell = *lot.iter().find(|&&cell| world.map.kind(cell) == Some("grass")).expect("grass on the lot");
    world.map.set(cell, PATH_STONE);
    world.yard.placed.push(decor::Decor { id: 999, good: Good::StonePath, cell, under: vec![decor::Ground::Grass], facing: logger::Facing::Down, open: false });
    // The logger off the lot, at the warehouse's door.
    let start = world.map.spawns_of("start").next().expect("the start");
    world.player = logger::Player::on_cell(&world.map, start);
    assert!(decor::standing(&world.map, cell));
    assert_eq!(logger::kiln::blocker(&world), Some(logger::barn::Blocker::Solid { cell }));
}

#[test]
fn the_garden_is_kept_in_a_save_with_an_armful_carried() {
    let mut world = carrying(Good::StonePath, 3);
    press(&mut world, B);
    world.garden = vec![Good::Fountain, Good::Tulips];
    let kept = save::kept(&world);
    assert_eq!(kept.garden, [Good::Fountain, Good::Tulips, Good::StonePath, Good::StonePath]);
    let loaded = World::load(3, logger::Tuning::default(), &Save::of(&kept)).expect("the save loads");
    loaded.check_invariants().expect("the loaded garden is sound");
    assert_eq!(loaded.yard.placed, world.yard.placed);
    let cell = world.yard.placed[0].cell;
    assert_eq!(loaded.map.kind(cell), Some(PATH_STONE));
    assert_eq!(loaded.garden, kept.garden);
    // A save from before the garden loads with none.
    let mut old = kept.clone();
    old.garden.clear();
    old.decor.clear();
    let loaded = World::load(3, logger::Tuning::default(), &Save::of(&old)).expect("an older save loads");
    assert!(loaded.garden.is_empty());
}
