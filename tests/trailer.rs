//! The trailer (D58): sold at the garage once the tractor is owned and kept in
//! the barn; swapped onto the tractor's rear with Shift near the barn's apron
//! (D64), the head kept on the front, never off while loaded; towed on the
//! tractor's path, `gap` behind, on open ground; its winch, Shift held at a
//! log beside it, taking whole trunks and pieces up to four; unloaded into
//! stock in the drop zone with Shift, or a log rolled off by hand with `b`;
//! what it blocks; drawn with its logs; and kept in a save.

use crate::common;

use common::{A, B, DOWN, LEFT, RIGHT, SHIFT, UP, draw_list, held, index_of, press};
use engine::prelude::*;
use logger::felling::Blocker;
use logger::hud::{hints, line};
use logger::trailer::{self, DRAWBAR_TAG, POLE_TAG, TRAILER_LOAD_TAG, TRAILER_SHADOW_TAG, TRAILER_TAG};
use logger::{Attachment, End, Event, Facing, Item, Piece, Species, Store, Trailer, Tuning, World, barn, rail, save, shop, tractor, warehouse};

/// The tuning at `start` with the prices these tests count in, the tractor's
/// as `tests/tractor.rs` has them, and the trailer at $1,000, 20 px behind,
/// 4 logs and a pull of 60 steps.
fn tuning(start: &str) -> Tuning {
    let mut tuning = common::priced(start);
    tuning.shop.tractor_price = 3000;
    tuning.shop.trailer_price = 1000;
    tuning.tractor.speed = 60.0;
    tuning.tractor.grip_steps = 30;
    tuning.trailer.gap = 20;
    tuning.trailer.span = 28;
    tuning.trailer.capacity = 4;
    tuning.trailer.winch_steps = 60;
    tuning
}

/// The world at `start`, with no train for a long while.
fn world_at(start: &str) -> World {
    let mut world = World::new(1, tuning(start));
    world.rail.until = 1_000_000;
    world.check_invariants().unwrap();
    world
}

fn bar(world: &World) -> String {
    line(&hints(world))
}

fn the_trailer(world: &World) -> &Trailer {
    world.trailer.as_ref().expect("the trailer is hitched")
}

/// A piece of pine `half_meters` long with a fresh id, a whole trunk with its
/// crown when `crown`.
fn log(world: &mut World, half_meters: u32, crown: bool) -> Piece {
    Piece {
        id: world.ids.next_id(),
        species: Species::Pine,
        tree: 0,
        half_meters,
        crown,
    }
}

/// The tractor, driven, standing at `at` facing `facing`, the trailer hitched
/// straight behind it with `load`.
fn stand(world: &mut World, at: (i32, i32), facing: Facing, load: Vec<Piece>) {
    let tractor = world.tractor.as_mut().expect("a tractor");
    (tractor.at, tractor.facing) = (at, facing);
    logger::truck::seat_at(&mut world.player, at, facing);
    trailer::hitch(world, load);
    world.check_invariants().unwrap();
}

#[test]
fn the_garage_sells_the_trailer_once_the_tractor_is_owned_and_keeps_it_in_the_barn() {
    let mut world = common::at_door(tuning("town"), Store::Garage);
    world.bought.push(Item::Barn);
    barn::raise(&mut world);
    world.barn = Some(logger::Barn { built: true });
    assert_eq!(shop::for_sale(&world, Store::Garage), [Item::Truck, Item::Tractor]);
    world.bought.push(Item::Tractor);
    assert_eq!(
        shop::for_sale(&world, Store::Garage),
        [Item::Truck, Item::Tractor, Item::Trailer, Item::Grapple, Item::Processor, Item::TractorGrinder, Item::Jinker]
    );
    world.money = 1000;
    press(&mut world, A);
    press(&mut world, DOWN);
    press(&mut world, DOWN);
    assert_eq!(logger::menu::about(&world), ["Its winch takes 4 logs, whole ones", "too. Swap it on at the barn."]);
    let events = press(&mut world, A);
    assert_eq!(events, [Event::Bought { item: Item::Trailer, price: 1000, money: 0 }]);
    assert!(shop::owned(&world, Item::Trailer));
    // Kept in the barn: nothing waits at the road's end, and nothing is hitched.
    assert!(world.trailer.is_none());
}

#[test]
fn on_the_barns_apron_shift_swaps_the_trailer_onto_the_rear_and_off() {
    let mut world = world_at("trailer");
    assert!(tractor::at_barn(&world));
    assert_eq!(bar(&world), "Z head off  Shift trailer  X get out");
    assert_eq!(
        common::no_calls(press(&mut world, SHIFT)),
        [Event::Attached { end: End::Rear, attachment: Some(Attachment::Trailer) }]
    );
    let hitched = the_trailer(&world);
    let at = the_tractor_at(&world);
    // Straight behind it, the front bunk `gap` back and the rear `span` more,
    // the head still on the front.
    assert_eq!(hitched.at(), (at.0 - 20, at.1));
    assert_eq!(hitched.rear_at(28), (at.0 - 48, at.1));
    let on = world.tractor.as_ref().map(|tractor| (tractor.front, tractor.rear));
    assert_eq!(on, Some((Some(Attachment::Head), Some(Attachment::Trailer))));
    assert_eq!(bar(&world), "Z head off Shift trailer off X get out");

    // Loaded, it stays on.
    let piece = log(&mut world, 6, false);
    world.trailer.as_mut().unwrap().load.push(piece);
    assert_eq!(bar(&world), "Z head off  unload to swap  X get out");
    assert_eq!(common::no_calls(press(&mut world, SHIFT)), [Event::SwapRefused { end: End::Rear, logs: 1 }]);
    assert!(trailer::hitched(&world));

    // Empty, it comes off and stays in the barn.
    world.trailer.as_mut().unwrap().load.clear();
    assert_eq!(common::no_calls(press(&mut world, SHIFT)), [Event::Attached { end: End::Rear, attachment: None }]);
    assert!(world.trailer.is_none());

    // Off the apron's box, the keys swap nothing.
    held(&mut world, LEFT, 40);
    assert!(!tractor::at_barn(&world));
    assert!(common::no_calls(press(&mut world, SHIFT)).is_empty());
    assert!(common::no_calls(press(&mut world, A)).is_empty());
    assert!(world.trailer.is_none());
}

#[test]
fn the_apron_swaps_within_a_cell_of_it() {
    let mut world = world_at("trailer");
    let apron = barn::apron(&world);
    // A cell off the apron's own cell either way is still at the barn; two
    // cells off is not.
    for (dx, near) in [(-8, true), (8, true), (-24, false)] {
        let tractor = world.tractor.as_mut().unwrap();
        tractor.at = (apron.0 + dx, apron.1);
        logger::truck::seat_at(&mut world.player, tractor.at, tractor.facing);
        world.check_invariants().unwrap();
        assert_eq!(tractor::at_barn(&world), near, "{dx} px off the apron");
    }
}

fn the_tractor_at(world: &World) -> (i32, i32) {
    world.tractor.as_ref().expect("a tractor").at
}

#[test]
fn the_trailer_follows_the_tractors_path_gap_behind_on_open_ground() {
    let mut world = world_at("trailer");
    press(&mut world, SHIFT);
    // West along the road, up into the yard and east again: every step is
    // checked, the trailer's path open ground from it on.
    let each = |world: &mut World, input, steps| {
        for _ in 0..steps {
            held(world, input, 1);
            let trailer = the_trailer(world);
            let tractor = the_tractor_at(world);
            assert_eq!(*trailer.trail.last().unwrap(), tractor);
            assert!(trailer.rope() <= 20);
            for part in trailer.parts(28) {
                assert!(logger::truck::fits(&world.map, part), "{part:?} on open ground");
            }
        }
    };
    each(&mut world, LEFT, 80);
    let trailer = the_trailer(&world);
    let at = the_tractor_at(&world);
    assert_eq!((trailer.at(), trailer.facing), ((at.0 + 20, at.1), Facing::Left));
    assert_eq!((trailer.rear_at(28), trailer.rear_facing(28)), ((at.0 + 48, at.1), Facing::Left));
    each(&mut world, UP, 30);
    // Round the corner the bunks take the tractor's path, not a shortcut
    // across it: the front on the way up, the rear still on the way west.
    let trailer = the_trailer(&world);
    let at = the_tractor_at(&world);
    assert_eq!((trailer.at(), trailer.facing), ((at.0, at.1 + 20), Facing::Up));
    assert_eq!(trailer.rear_facing(28), Facing::Left);
    assert_eq!(trailer.rear_at(28), trailer.trail[trailer.place - 28]);
    each(&mut world, RIGHT, 30);
    let trailer = the_trailer(&world);
    assert_eq!(trailer.rope(), 20);
    assert!(trailer.trail.contains(&trailer.at()));
}

#[test]
fn with_no_room_behind_the_bunks_stand_closer_and_spread_out_as_it_drives() {
    // Hitched with a pine 30 px behind the tractor, the trailer stands only
    // as far back as the ground is open, and once the tractor drives away
    // from it the bunks come out to their gap and span.
    let mut world = world_at("trailer");
    let apron = the_tractor_at(&world);
    let short = Trailer::behind(&world.map, apron, Facing::Right, (20, 28));
    assert_eq!(short.trail.len(), 49, "the apron has room behind");
    // A place 26 px east of a pine's trunk where the tractor fits, facing
    // east with open ground ahead.
    let fits = |at: (i32, i32)| {
        let mut probe = logger::Tractor::standing_at(at);
        probe.facing = Facing::Right;
        logger::truck::fits(&world.map, probe.rect())
    };
    let at = (world.trees.iter())
        .map(|tree| world.map.cell_rect(tree.trunk))
        .map(|rect| ((rect.right() + 26.0) as i32, rect.center().y as i32))
        .find(|&(x, y)| (0..80).all(|dx| fits((x + dx, y))) && Trailer::behind(&world.map, (x, y), Facing::Right, (20, 28)).trail.len() > 1)
        .expect("a pine with open ground east of it");
    let behind = Trailer::behind(&world.map, at, Facing::Right, (20, 28));
    assert!(behind.trail.len() < 49, "{}", behind.trail.len());
    assert!(behind.trail.iter().all(|&point| trailer::free(&world.map, point)));
    assert_eq!(behind.rear(28), 0, "the rear at the last open point");

    let tractor = world.tractor.as_mut().unwrap();
    (tractor.at, tractor.facing) = (at, Facing::Right);
    logger::truck::seat_at(&mut world.player, at, Facing::Right);
    world.trailer = Some(behind);
    tractor.rear = Some(Attachment::Trailer);
    world.check_invariants().unwrap();
    held(&mut world, RIGHT, 60);
    let (start, at) = (at, the_tractor_at(&world));
    assert!(at.0 - start.0 >= 48, "it drove from {start:?} to {at:?}");
    let trailer = the_trailer(&world);
    assert_eq!((trailer.at(), trailer.rear_at(28)), ((at.0 - 20, at.1), (at.0 - 48, at.1)));
}

#[test]
fn holding_shift_winches_a_whole_trunk_on_in_a_second_and_letting_go_lets_go() {
    let mut world = world_at("winch");
    let index = trailer::target(&world).expect("the trunk is in the winch's reach");
    let id = world.trunks[index].id;
    let whole = world.trunks[index].clone();
    assert!(whole.crown && whole.offset == 0, "a whole trunk, too heavy to lift");
    assert_eq!(bar(&world), "hold Shift winch 0/4  X get out");
    let at = the_tractor_at(&world);
    // `a` is the front's, the head's, and winches nothing.
    assert!(common::no_calls(held(&mut world, A, 10)).is_empty());
    held(&mut world, Input::NONE, 1);

    // Let go early, it lets go, and the trunk lies.
    let events = common::no_calls(held(&mut world, SHIFT, 30));
    assert_eq!(events, [Event::Winching { piece: id }]);
    held(&mut world, Input::NONE, 1);
    assert_eq!(the_trailer(&world).winch, None);
    assert!(world.trunks.iter().any(|trunk| trunk.id == id));

    // Held a second, it is on, the tractor never moving; arrows held too.
    let both = Input { shift: true, right: true, ..Input::NONE };
    let events = common::no_calls(held(&mut world, both, 59));
    assert_eq!(events, [Event::Winching { piece: id }]);
    let events = common::no_calls(held(&mut world, both, 1));
    assert_eq!(events, [Event::Winched { piece: id, load: 1 }]);
    assert_eq!(the_tractor_at(&world), at);
    assert!(!world.trunks.iter().any(|trunk| trunk.id == id));
    assert_eq!(the_trailer(&world).load, [Piece::of(&whole)]);
    assert_eq!(bar(&world), "load 1/4  X get out");
}

#[test]
fn the_winch_takes_pieces_up_to_four_and_refuses_a_fifth() {
    let mut world = world_at("winch");
    let index = trailer::target(&world).unwrap();
    let trunk = world.trunks[index].clone();
    let pieces: Vec<Piece> = (0..3).map(|_| log(&mut world, 6, false)).collect();
    world.trailer.as_mut().unwrap().load = pieces;
    assert_eq!(bar(&world), "hold Shift winch 3/4  X get out");
    let events = common::no_calls(held(&mut world, SHIFT, 60));
    assert_eq!(events, [Event::Winching { piece: trunk.id }, Event::Winched { piece: trunk.id, load: 4 }]);
    held(&mut world, Input::NONE, 1);
    // A fifth where the trunk lay.
    let fifth = log(&mut world, 6, false);
    let lying = fifth.lying(trunk.cells(&world.map)[0], Facing::Right);
    world.trunks.push(lying.clone());
    assert_eq!(trailer::target(&world), Some(world.trunks.len() - 1), "the fifth in the winch's reach");
    assert_eq!(bar(&world), "trailer full 4/4  X get out");
    let events = common::no_calls(held(&mut world, SHIFT, 70));
    assert_eq!(events, [Event::TrailerFull { piece: lying.id }]);
    assert!(world.trunks.contains(&lying));
    assert_eq!(the_trailer(&world).load.len(), 4);
}

#[test]
fn in_the_drop_zone_shift_unloads_the_trailer_into_stock() {
    let mut world = world_at("trailer");
    press(&mut world, SHIFT);
    let zone = warehouse::drop_zone(&world.map, world.warehouse);
    let middle = zone.center();
    let load = vec![log(&mut world, 22, true), log(&mut world, 6, false), log(&mut world, 8, false)];
    stand(&mut world, (middle.x as i32, middle.y as i32), Facing::Right, load.clone());
    world.stock.clear();
    assert!(trailer::in_zone(&world));
    assert_eq!(bar(&world), "Shift unload 3  X get out");
    let events = common::no_calls(press(&mut world, SHIFT));
    assert_eq!(events, [Event::Unloaded { pieces: 3, stock: 3 }]);
    assert_eq!(world.stock, load);
    assert!(the_trailer(&world).load.is_empty());

    // With room for one, one goes in, the oldest first.
    let load = vec![log(&mut world, 22, true), log(&mut world, 6, false)];
    world.trailer.as_mut().unwrap().load = load.clone();
    while world.stock.len() < 11 {
        let piece = log(&mut world, 2, false);
        world.stock.push(piece);
    }
    let events = common::no_calls(press(&mut world, SHIFT));
    assert_eq!(events, [Event::Unloaded { pieces: 1, stock: 12 }]);
    assert_eq!(the_trailer(&world).load, [load[1].clone()]);
    let events = common::no_calls(press(&mut world, SHIFT));
    assert_eq!(events, [Event::StockFull { piece: load[1].id }]);
}

#[test]
fn on_foot_b_rolls_the_last_log_off_beside_the_trailer() {
    let mut world = world_at("winch");
    held(&mut world, SHIFT, 60);
    assert_eq!(the_trailer(&world).load.len(), 1);
    let piece = the_trailer(&world).load[0].clone();
    held(&mut world, Input::NONE, 1);
    common::no_calls(press(&mut world, B));
    assert!(!tractor::driving(&world));
    // Above the trailer, facing down at it.
    let rect = the_trailer(&world).rect();
    world.player = logger::Player::standing_at((rect.center().x as i32, rect.y as i32 - 1));
    world.player.facing = Facing::Down;
    world.check_invariants().unwrap();
    assert!(trailer::can_roll(&world));
    let spot = trailer::roll_spot(&world).expect("a spot to roll it to");
    // Toward the trailer's back, from the cell under the logger's feet, or,
    // that cell touching a bunk's box as here, from the one behind them.
    assert_eq!(spot.toward, Facing::Left);
    let feet = world.map.cell_at(world.player.body.rect().center()).unwrap();
    assert!(trailer::in_the_way(&world, &[feet]).is_some(), "the bunk's box reaches into the logger's cell");
    assert_eq!(spot.base, Cell::new(feet.col, feet.row - 1));
    assert!(trailer::in_the_way(&world, &spot.cells(&world.map)).is_none());
    assert!(bar(&world).contains("X roll off"), "{}", bar(&world));
    let events = common::no_calls(press(&mut world, B));
    assert_eq!(events, [Event::RolledOff { trunk: piece.id }]);
    assert!(the_trailer(&world).load.is_empty());
    assert_eq!(world.trunks.last(), Some(&piece.lying(spot.base, Facing::Left)));
    // Its row taken by the log just rolled off, the next goes in the row
    // beyond it, away from the trailer (D76).
    let other = log(&mut world, 6, false);
    world.trailer.as_mut().unwrap().load.push(other.clone());
    let spot = trailer::roll_spot(&world).unwrap();
    assert!(logger::haul::put_blocker(&world, &spot).is_some(), "the log rolled off lies there");
    let spots = trailer::roll_spots(&world);
    assert_eq!(spots.len(), 1);
    assert_eq!(spots[0].base, Cell::new(spot.base.col, spot.base.row - 1));
    // With every row it would look at blocked, it is refused, the log kept.
    for row in 1..=(1 + trailer::ROLL_SKIP) as u32 {
        let filler = log(&mut world, 6, false);
        world.trunks.push(filler.lying(Cell::new(spot.base.col, spot.base.row - row), Facing::Left));
    }
    assert!(trailer::roll_spots(&world).is_empty());
    assert!(bar(&world).contains("no room to roll off"), "{}", bar(&world));
    let events = common::no_calls(press(&mut world, B));
    assert_eq!(events, [Event::PutDownRefused { trunk: other.id }]);
    assert_eq!(the_trailer(&world).load, [other]);
}

#[test]
fn b_rolls_all_four_logs_off_side_by_side() {
    let mut world = world_at("winch");
    held(&mut world, Input::NONE, 1);
    world.trunks.clear();
    let load: Vec<Piece> = (0..4).map(|k| log(&mut world, 16 + 2 * k, k == 0)).collect();
    world.trailer.as_mut().unwrap().load = load.clone();
    common::no_calls(press(&mut world, B));
    assert!(!tractor::driving(&world));
    // Above the trailer, facing down at it.
    let rect = the_trailer(&world).rect();
    world.player = logger::Player::standing_at((rect.center().x as i32, rect.y as i32 - 1));
    world.player.facing = Facing::Down;
    let first = trailer::roll_spot(&world).unwrap();
    let spots = trailer::roll_spots(&world);
    assert_eq!(spots.len(), 4);
    assert!(common::draw_list(&world).commands().iter().filter(|c| c.tag.is_some_and(|tag| tag.kind == trailer::ROLL_TAG)).count() >= 4);
    assert!(bar(&world).contains("X roll off"), "{}", bar(&world));
    let events = common::no_calls(press(&mut world, B));
    // All at once, the last loaded first, each a row further up, away from
    // the trailer, all lying its way toward its back.
    let rolled: Vec<Event> = load.iter().rev().map(|piece| Event::RolledOff { trunk: piece.id }).collect();
    assert_eq!(events, rolled);
    assert!(the_trailer(&world).load.is_empty());
    for (row, piece) in load.iter().rev().enumerate() {
        let lying = world.trunks.iter().find(|trunk| trunk.id == piece.id).unwrap();
        assert_eq!(lying.toward, first.toward);
        assert_eq!(lying.base, Cell::new(first.base.col, first.base.row - row as u32));
    }
    world.check_invariants().unwrap();
}

#[test]
fn the_trailer_blocks_a_fall_a_put_down_and_a_sapling_and_the_train_waits_for_it() {
    let mut world = world_at("trailer");
    press(&mut world, SHIFT);
    let rect = the_trailer(&world).rect();
    let cells: Vec<Cell> = world.map.cells_in(rect).into_iter().map(|(cell, _)| cell).collect();
    assert_eq!(trailer::in_the_way(&world, &cells), Some(cells[0]));
    let piece = log(&mut world, 6, false);
    let lying = piece.lying(cells[0], Facing::Right);
    assert!(matches!(logger::haul::put_blocker(&world, &lying), Some(Blocker::Trailer { .. } | Blocker::Tractor { .. })));
    assert!(trailer::near_cell(&world, cells[0]));
    assert!(logger::planting::refusal(&world, cells[0]).is_some());
    // The rear bunk and the path under the pole between them block as well,
    // and nothing off them.
    let trailer = the_trailer(&world);
    let (front, rear) = (trailer.middle(), trailer.rear_middle(28));
    for x in [rear.x, (front.x + rear.x) / 2.0] {
        let cell = world.map.cell_at(vec2(x, rear.y)).unwrap();
        assert!(trailer::in_the_way(&world, &[cell]).is_some(), "{cell:?} under the trailer");
        assert!(trailer::near_cell(&world, cell));
    }
    let past = world.map.cell_at(vec2(rear.x - 16.0, rear.y)).unwrap();
    assert!(trailer::in_the_way(&world, &[past]).is_none(), "{past:?} behind the rear bunk");

    // On the rails, it is among what the train stops short of.
    let mut world = world_at("on_track");
    world.bought.extend([Item::Barn, Item::Tractor, Item::Trailer]);
    barn::raise(&mut world);
    world.barn = Some(logger::Barn { built: true });
    let feet = world.player.feet();
    world.player = logger::Player::standing_at((feet.x as i32 - 60, feet.y as i32));
    world.tractor = Some(logger::Tractor::standing_at((feet.x as i32 + 20, feet.y as i32 - 4)));
    trailer::hitch(&mut world, Vec::new());
    world.check_invariants().unwrap();
    let rect = the_trailer(&world).rect();
    assert!(rect.overlaps(rail::track(&world.map)));
    assert!(rail::on_track(&world).contains(&rect));
    // Driven on over the rails, the rear bunk on them still holds the train.
    let tractor = world.tractor.as_mut().unwrap();
    tractor.at.0 += 30;
    world.player = logger::Player::standing_at((feet.x as i32 - 60, feet.y as i32));
    trailer::step(&mut world);
    let trailer = the_trailer(&world);
    let track = rail::track(&world.map);
    assert!(!trailer.rect().overlaps(track), "the front bunk over the rails");
    assert!(rail::on_track(&world).contains(&trailer.rear_rect(28)));
}

#[test]
fn the_trailer_its_logs_and_the_tractor_are_drawn_in_order() {
    let mut world = world_at("winch");
    held(&mut world, SHIFT, 60);
    let id = the_trailer(&world).load[0].id;
    let list = draw_list(&world);
    let (shadow, body, load) = (
        index_of(&list, TRAILER_SHADOW_TAG, 0),
        index_of(&list, TRAILER_TAG, 0),
        index_of(&list, TRAILER_LOAD_TAG, id),
    );
    let (rear, pole) = (index_of(&list, TRAILER_TAG, 1), index_of(&list, POLE_TAG, 0));
    let shadows = shadow.max(index_of(&list, TRAILER_SHADOW_TAG, 1));
    assert!(shadows < index_of(&list, DRAWBAR_TAG, 0) && shadows < pole, "the shadows on the ground first");
    assert!(index_of(&list, DRAWBAR_TAG, 0) < body && pole < rear && rear < load && body < load, "the bars flat, the logs over the bunks");
    // An 11 m trunk lies across both bunks, from just ahead of the front one
    // straight back over the rear and out past it.
    let trailer = the_trailer(&world);
    let piece = &trailer.load[0];
    let (butt, way) = trailer::load_line(trailer, 28, piece);
    let (front, back) = (trailer.middle(), trailer.rear_middle(28));
    assert_eq!(way, vec2(-1.0, 0.0));
    assert_eq!(butt, front + vec2(trailer::LEAD, 0.0));
    let long = (piece.half_meters * logger::wood::PX_PER_M / 2) as f32;
    assert!(butt.x - long < back.x - 8.0, "out past the rear bunk");
    // A 2 m piece lies centered between them.
    let short = log(&mut world, 4, false);
    let trailer = the_trailer(&world);
    let (butt, _) = trailer::load_line(trailer, 28, &short);
    assert_eq!(butt.x - 4.0, (front.x + back.x) / 2.0);
    // The tractor's body, and the head on its front only: the trailer is
    // the rear's.
    assert!(index_of(&list, tractor::TRACTOR_TAG, 0) < index_of(&list, tractor::ATTACHMENT_TAG, 0));
    let rear = list.commands().iter().any(|command| {
        command.tag.is_some_and(|tag| tag.kind == tractor::ATTACHMENT_TAG && tag.id == 1)
    });
    assert!(!rear, "nothing drawn on the rear but the trailer");
}

#[test]
fn a_save_keeps_the_trailer_on_and_its_logs() {
    let mut world = world_at("winch");
    held(&mut world, SHIFT, 60);
    let load = the_trailer(&world).load.clone();
    let kept = save::kept(&world);
    assert_eq!(kept.trailer, Some(load.clone()));
    let loaded = World::load(7, tuning("clearing"), &Save::of(&kept)).expect("the save loads");
    loaded.check_invariants().unwrap();
    let tractor = loaded.tractor.as_ref().unwrap();
    assert_eq!(tractor.at, barn::apron(&loaded));
    let trailer = loaded.trailer.as_ref().expect("hitched after the load");
    assert_eq!(trailer.load, load);
    assert_eq!(*trailer.trail.last().unwrap(), tractor.at);

    // Left in the barn, it stays there.
    let mut world = world_at("trailer");
    held(&mut world, Input::NONE, 1);
    let loaded = World::load(7, tuning("clearing"), &Save::of(&save::kept(&world))).unwrap();
    assert!(loaded.trailer.is_none());
    assert!(shop::owned(&loaded, Item::Trailer));
}

/// Drives the tractor toward `to`, the arrows on one axis at a time and the
/// other when it is held up, until its middle is within `near` of it.
fn drive_to(world: &mut World, to: (i32, i32), near: i32) {
    let mut across = true;
    let mut still = 0;
    for _ in 0..3000 {
        let at = the_tractor_at(world);
        let (dx, dy) = (to.0 - at.0, to.1 - at.1);
        if dx.abs() <= near && dy.abs() <= near {
            return;
        }
        if (across && dx.abs() <= near) || (!across && dy.abs() <= near) {
            across = !across;
        }
        let input = match (across, dx > 0, dy > 0) {
            (true, true, _) => RIGHT,
            (true, false, _) => LEFT,
            (false, _, true) => DOWN,
            (false, _, false) => UP,
        };
        held(world, input, 1);
        if the_tractor_at(world) == at {
            still += 1;
            if still > 4 {
                across = !across;
                still = 0;
            }
        }
    }
    panic!("never got near {to:?}: at {:?}", the_tractor_at(world));
}

#[test]
fn the_plans_check_trailer_bought_swapped_on_a_trunk_winched_home_and_unloaded() {
    // The trailer bought, kept in the barn, swapped on at the apron.
    let mut world = world_at("winch");
    tractor::fit(&mut world, End::Rear, None);
    world.bought.retain(|&item| item != Item::Trailer);
    let (trunk_index, beside) = (world.trunks.len() - 1, the_tractor_at(&world));
    let trunk = world.trunks[trunk_index].clone();
    world.money = 1000;
    assert!(shop::buy(&mut world, Item::Trailer, &mut Vec::new()));
    let apron = barn::apron(&world);
    drive_to(&mut world, apron, 0);
    assert!(tractor::at_barn(&world));
    assert_eq!(
        common::no_calls(press(&mut world, SHIFT)),
        [Event::Attached { end: End::Rear, attachment: Some(Attachment::Trailer) }]
    );
    // Out past the trunk and back east along it, the trailer straight behind
    // and beside it, the whole trunk winched on.
    drive_to(&mut world, (beside.0 - 50, beside.1), 2);
    drive_to(&mut world, (beside.0 - 50, beside.1), 0);
    drive_to(&mut world, beside, 0);
    let target = trailer::target(&world).map(|index| world.trunks[index].id);
    assert_eq!(target, Some(trunk.id), "the trunk beside the trailer");
    let events = common::no_calls(held(&mut world, SHIFT, 60));
    assert!(events.contains(&Event::Winched { piece: trunk.id, load: 1 }), "{events:?}");
    held(&mut world, Input::NONE, 1);
    // Home to the drop zone, and into stock whole.
    let zone = warehouse::drop_zone(&world.map, world.warehouse).center();
    drive_to(&mut world, (zone.x as i32, zone.y as i32), 6);
    assert!(trailer::in_zone(&world));
    let before = world.stock.len() as u32;
    let events = common::no_calls(press(&mut world, SHIFT));
    assert_eq!(events, [Event::Unloaded { pieces: 1, stock: before + 1 }]);
    assert!(world.stock.contains(&Piece::of(&trunk)));
    // A load finds the trailer on behind the tractor at the barn.
    let loaded = World::load(1, tuning("clearing"), &Save::of(&save::kept(&world))).unwrap();
    loaded.check_invariants().unwrap();
    assert!(loaded.trailer.is_some());
}
