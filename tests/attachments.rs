//! The tractor's attachments (D56, D60, D64): the grapple, the processor and
//! the stump grinder sold at the garage once the tractor is owned and kept in
//! the barn; a front and a rear, `a` near the barn's apron putting the next
//! one owned on the front and Shift on the rear, refused while one holds logs;
//! any of them on either end but the trailer, worked by that end's key; the
//! grapple taking any log in its jaws, whole trunks too, and letting it go
//! into stock, onto the truck's bed or down on the ground where its ghost
//! shows; the processor opening cut mode from the seat and cutting at the mark
//! in a quarter second; the grinder grinding a stump away in half a second;
//! each drawn on its end; a save keeping what is on each end and what the
//! grapple holds; and the plan's check.

use crate::common;

use common::{A, B, DOWN, LEFT, RIGHT, SHIFT, UP, draw_list, held, index_of, press};
use engine::prelude::*;
use logger::grapple::{self, GHOST_TAG, HELD_TAG, Offer};
use logger::hud::{hints, line};
use logger::tractor::{self, ATTACHMENT_TAG, End, TRACTOR_TAG};
use logger::{
    Attachment, Event, Facing, Item, Piece, Species, Store, Tuning, World, barn, bucking, processor, save, shop,
    warehouse,
};

/// The tuning at `start` with the prices these tests count in: the tractor's
/// as `tests/tractor.rs` has them, the trailer at $1,000, the grapple at
/// $1,500, the processor at $2,000 and its cut in 15 steps, the grinder at
/// $1,500 and its grind in 30, and the barn's 8 pieces, so `barn_ready` fits
/// the stock.
fn tuning(start: &str) -> Tuning {
    let mut tuning = common::priced(start);
    tuning.shop.tractor_price = 3000;
    tuning.shop.trailer_price = 1000;
    tuning.shop.grapple_price = 1500;
    tuning.shop.processor_price = 2000;
    tuning.shop.tractor_grinder_price = 1500;
    tuning.tractor.speed = 60.0;
    tuning.tractor.grip_steps = 30;
    tuning.tractor.saw_steps = 15;
    tuning.tractor.grind_steps = 30;
    tuning.felling.stump_bites = 4;
    tuning.truck.capacity = 6;
    tuning.truck.bed_half_meters = 12;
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

fn the_tractor(world: &World) -> &logger::Tractor {
    world.tractor.as_ref().expect("a tractor")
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

/// The tractor, driven, standing at `at` facing `facing`.
fn stand(world: &mut World, at: (i32, i32), facing: Facing) {
    let tractor = world.tractor.as_mut().expect("a tractor");
    (tractor.at, tractor.facing) = (at, facing);
    logger::truck::seat_at(&mut world.player, at, facing);
    world.check_invariants().unwrap();
}

/// The grapple holding `piece`, as if it had just taken it.
fn hold_in_jaws(world: &mut World, piece: Piece) {
    world.tractor.as_mut().unwrap().jaws = Some(piece);
    world.check_invariants().unwrap();
}

#[test]
fn the_garage_sells_the_grapple_the_processor_and_the_grinder_once_the_tractor_is_owned() {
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
    world.money = 5000;
    press(&mut world, A);
    for _ in 0..3 {
        press(&mut world, DOWN);
    }
    assert_eq!(logger::menu::about(&world).join(" "), "Carries any log in its jaws, to stock, the truck or the ground.");
    assert_eq!(press(&mut world, A), [Event::Bought { item: Item::Grapple, price: 1500, money: 3500 }]);
    press(&mut world, DOWN);
    assert_eq!(logger::menu::about(&world).join(" "), "Cuts a log at the mark you slide, in a moment.");
    assert_eq!(press(&mut world, A), [Event::Bought { item: Item::Processor, price: 2000, money: 1500 }]);
    press(&mut world, DOWN);
    assert_eq!(logger::menu::about(&world).join(" "), "Grinds a stump away in a moment. Fit it front or rear.");
    assert_eq!(press(&mut world, A), [Event::Bought { item: Item::TractorGrinder, price: 1500, money: 0 }]);
    // Kept in the barn: nothing waits at the road's end.
    assert!(world.tractor.is_none() || the_tractor(&world).front == Some(Attachment::Head));
}

/// What the tractor carries, front and rear.
fn ends(world: &World) -> (Option<Attachment>, Option<Attachment>) {
    let tractor = the_tractor(world);
    (tractor.front, tractor.rear)
}

#[test]
fn near_the_apron_each_key_puts_on_its_ends_next_attachment_in_turn() {
    let mut world = world_at("barn");
    tractor::board(&mut world, &mut Vec::new());
    assert!(tractor::at_barn(&world));
    // With only the head, it comes off the front and goes back on; the rear
    // has nothing to take while the head is on the front.
    assert_eq!(bar(&world), "Z head off  X get out");
    assert_eq!(tractor::next(&world, End::Rear), None);
    assert_eq!(common::no_calls(press(&mut world, A)), [Event::Attached { end: End::Front, attachment: None }]);
    assert_eq!(ends(&world), (None, None));
    // Off the front, the head may go on either end.
    assert_eq!(bar(&world), "Z head  Shift head  X get out");
    press(&mut world, A);
    assert_eq!(ends(&world), (Some(Attachment::Head), None));

    // The front goes round the head, the grapple, the processor, the grinder
    // and none.
    world.bought.extend([Item::Grapple, Item::Processor, Item::TractorGrinder]);
    let order = [Some(Attachment::Grapple), Some(Attachment::Processor), Some(Attachment::Grinder), None, Some(Attachment::Head)];
    for attachment in order {
        assert_eq!(common::no_calls(press(&mut world, A)), [Event::Attached { end: End::Front, attachment }]);
        assert_eq!(ends(&world).0, attachment);
    }

    // The rear goes round what the front does not carry: with the head on the
    // front, the trailer, then the grapple, the processor, the grinder and
    // none; the trailer hitched as it goes on and left as it comes off.
    world.bought.insert(world.bought.len() - 3, Item::Trailer);
    assert_eq!(bar(&world), "Z grapple  Shift trailer  X get out");
    let order = [
        Some(Attachment::Trailer),
        Some(Attachment::Grapple),
        Some(Attachment::Processor),
        Some(Attachment::Grinder),
        None,
    ];
    for attachment in order {
        assert_eq!(common::no_calls(press(&mut world, SHIFT)), [Event::Attached { end: End::Rear, attachment }]);
        assert_eq!(ends(&world), (Some(Attachment::Head), attachment));
        assert_eq!(world.trailer.is_some(), attachment == Some(Attachment::Trailer));
    }

    // The grinder behind, the front skips it.
    press(&mut world, SHIFT);
    for _ in 0..3 {
        press(&mut world, SHIFT);
    }
    assert_eq!(ends(&world), (Some(Attachment::Head), Some(Attachment::Grinder)));
    for _ in 0..4 {
        press(&mut world, A);
        assert_ne!(ends(&world).0, Some(Attachment::Grinder));
        assert_ne!(ends(&world).0, Some(Attachment::Trailer), "the trailer never on the front");
    }

    // A log in the grapple's jaws keeps it on.
    while ends(&world).0 != Some(Attachment::Grapple) {
        press(&mut world, A);
    }
    let piece = log(&mut world, 6, false);
    hold_in_jaws(&mut world, piece);
    assert!(bar(&world).starts_with("let go to swap"), "{}", bar(&world));
    assert_eq!(common::no_calls(press(&mut world, A)), [Event::SwapRefused { end: End::Front, logs: 1 }]);
    assert_eq!(ends(&world).0, Some(Attachment::Grapple));
}

#[test]
fn the_trailer_goes_only_on_the_rear() {
    let mut world = world_at("barn");
    world.bought.push(Item::Trailer);
    tractor::fit(&mut world, End::Front, Some(Attachment::Trailer));
    assert_eq!(ends(&world), (Some(Attachment::Head), None));
    assert!(world.trailer.is_none());
    tractor::put_on(&mut world, Attachment::Trailer);
    assert_eq!(ends(&world), (Some(Attachment::Head), Some(Attachment::Trailer)));
    assert!(world.trailer.is_some());
    world.check_invariants().unwrap();
}

#[test]
fn each_attachment_is_drawn_on_its_end_whichever_way_the_tractor_faces() {
    let mut world = world_at("barn");
    world.bought.extend([Item::Grapple, Item::TractorGrinder]);
    tractor::fit(&mut world, End::Front, Some(Attachment::Grapple));
    tractor::fit(&mut world, End::Rear, Some(Attachment::Grinder));
    let mut tractor = the_tractor(&world).clone();
    let names = |tractor: &logger::Tractor| -> Vec<(&str, f32, f32, bool)> {
        (tractor::parts(tractor).iter())
            .map(|part| (part.sprite, part.offset.x, part.offset.y, part.flip))
            .collect()
    };
    let r = tractor::REAR_SIDE;
    tractor.facing = Facing::Right;
    assert_eq!(names(&tractor), [("tractor_side", 0.0, 0.0, false), ("grapple_side", 0.0, 0.0, false), ("grinder_side", -r, 0.0, true)]);
    tractor.facing = Facing::Left;
    assert_eq!(names(&tractor), [("tractor_side", 0.0, 0.0, true), ("grapple_side", 0.0, 0.0, true), ("grinder_side", r, 0.0, false)]);
    // Facing down the rear is beyond the body, drawn first; facing up the
    // front is.
    tractor.facing = Facing::Down;
    let far = -tractor::REAR_FAR;
    assert_eq!(names(&tractor), [("grinder_far", 0.0, far, false), ("tractor_front", 0.0, 0.0, false), ("grapple_near", 0.0, 0.0, false)]);
    tractor.facing = Facing::Up;
    let near = tractor::REAR_NEAR;
    assert_eq!(names(&tractor), [("grapple_far", 0.0, 0.0, false), ("tractor_back", 0.0, 0.0, false), ("grinder_near", 0.0, near, false)]);

    // In the draw list, each tagged by its end, with its shadow.
    let list = draw_list(&world);
    for end in End::BOTH {
        assert!(index_of(&list, tractor::ATTACHMENT_SHADOW_TAG, end.id()) < index_of(&list, ATTACHMENT_TAG, end.id()));
    }
    // Every attachment's sprites are in the assets.
    let assets = engine::assets::Assets::of::<World>().expect("the assets load");
    for attachment in ["head", "grapple", "processor", "grinder"] {
        for view in ["side", "near", "far"] {
            let name = format!("{attachment}_{view}");
            assert!(assets.sprite(&name).is_some(), "no sprite {name}");
        }
    }
}

#[test]
fn the_grapple_takes_a_whole_trunk_and_sets_it_down_where_its_ghost_shows() {
    let mut world = world_at("grapple");
    let index = grapple::target(&world).expect("the trunk in the grapple's reach");
    let whole = world.trunks[index].clone();
    assert!(whole.crown && whole.offset == 0, "a whole trunk, too heavy to lift by hand");
    assert_eq!(grapple::offer(&world), Some(Offer::Grip(index)));
    assert_eq!(bar(&world), "Z grip  X get out");
    assert_eq!(common::no_calls(press(&mut world, A)), [Event::Grappled { piece: whole.id }]);
    assert!(!world.trunks.iter().any(|trunk| trunk.id == whole.id));
    assert_eq!(grapple::held(&world), Some(&Piece::of(&whole)));

    // Driven with it held out front, it collides with nothing: back up the
    // yard, then a turn and the ghost in front.
    held(&mut world, UP, 20);
    held(&mut world, RIGHT, 30);
    let spot = grapple::drop_spot(&world).expect("a spot to set it down");
    let tractor = the_tractor(&world);
    assert_eq!(spot.toward, Facing::Right);
    assert_eq!(Some(spot.base), world.map.cell_at(tractor::nose(tractor)));
    assert!(!spot.rect(&world.map).overlaps(tractor.rect()), "it lies ahead of the tractor");
    assert_eq!(bar(&world), "Z set down  X get out");
    let list = draw_list(&world);
    assert!(index_of(&list, TRACTOR_TAG, 0) < index_of(&list, HELD_TAG, whole.id), "the log over the tractor");
    assert!(index_of(&list, GHOST_TAG, whole.id) < index_of(&list, TRACTOR_TAG, 0), "the ghost on the ground");
    assert_eq!(common::no_calls(press(&mut world, A)), [Event::PutDown { trunk: whole.id }]);
    assert_eq!(world.trunks.last(), Some(&Piece::of(&whole).lying(spot.base, Facing::Right)));
    assert!(grapple::held(&world).is_none());

    // Taken again, it cannot go down where a log lies.
    assert_eq!(common::no_calls(press(&mut world, A)), [Event::Grappled { piece: whole.id }]);
    let other = log(&mut world, 6, false);
    let base = grapple::drop_spot(&world).unwrap().base;
    world.trunks.push(other.lying(base, Facing::Right));
    assert_eq!(bar(&world), "no room to set down  X get out");
    assert_eq!(common::no_calls(press(&mut world, A)), [Event::PutDownRefused { trunk: whole.id }]);
    assert!(grapple::held(&world).is_some());
}

#[test]
fn the_grapple_puts_a_log_into_stock_in_the_drop_zone() {
    let mut world = world_at("grapple");
    let zone = warehouse::drop_zone(&world.map, world.warehouse).center();
    stand(&mut world, (zone.x as i32, zone.y as i32), Facing::Down);
    let whole = log(&mut world, 22, true);
    hold_in_jaws(&mut world, whole.clone());
    world.stock.clear();
    assert_eq!(grapple::offer(&world), Some(Offer::Stock));
    assert_eq!(bar(&world), "Z deliver 0/12  X get out");
    assert_eq!(common::no_calls(press(&mut world, A)), [Event::Delivered { piece: whole.id, stock: 1 }]);
    assert_eq!(world.stock, [whole]);
    // A full stock refuses.
    let piece = log(&mut world, 6, false);
    hold_in_jaws(&mut world, piece.clone());
    while world.stock.len() < 12 {
        let filler = log(&mut world, 2, false);
        world.stock.push(filler);
    }
    assert_eq!(common::no_calls(press(&mut world, A)), [Event::StockFull { piece: piece.id }]);
    assert_eq!(grapple::held(&world), Some(&piece));
}

#[test]
fn the_grapple_loads_the_truck_with_pieces_no_longer_than_its_bed() {
    let mut world = world_at("grapple");
    world.bought.push(Item::Truck);
    // The truck parked just in front of the tractor.
    let tractor = the_tractor(&world).clone();
    let reach = grapple::reach(&tractor, End::Front);
    let mut truck = logger::Truck::standing_at((reach.center().x as i32, reach.bottom() as i32 + 2));
    truck.facing = Facing::Right;
    world.truck = Some(truck);
    world.trunks.clear();
    world.check_invariants().unwrap();
    assert!(grapple::truck_at(&world));
    // A whole trunk is too long for the bed.
    let whole = log(&mut world, 22, true);
    hold_in_jaws(&mut world, whole.clone());
    assert_eq!(bar(&world), "too long for truck  X get out");
    assert_eq!(common::no_calls(press(&mut world, A)), [Event::BedTooShort { piece: whole.id, half_meters: 22 }]);
    // A 6 m piece, too heavy to lift by hand, goes on.
    let piece = log(&mut world, 12, false);
    hold_in_jaws(&mut world, piece.clone());
    assert_eq!(bar(&world), "Z load truck 0/6  X get out");
    assert_eq!(common::no_calls(press(&mut world, A)), [Event::TruckLoaded { piece: piece.id, load: 1 }]);
    assert_eq!(world.truck.as_ref().unwrap().load, [piece]);
    // A full bed refuses.
    for _ in 0..5 {
        let filler = log(&mut world, 4, false);
        world.truck.as_mut().unwrap().load.push(filler);
    }
    let last = log(&mut world, 4, false);
    hold_in_jaws(&mut world, last.clone());
    assert_eq!(bar(&world), "truck full 6/6  X get out");
    assert_eq!(common::no_calls(press(&mut world, A)), [Event::TruckFull { piece: last.id }]);
}

#[test]
fn the_processor_cuts_at_the_mark_in_a_quarter_second_from_the_seat() {
    let mut world = world_at("processor");
    let (index, mark) = processor::at_hand(&world).expect("the trunk in the processor's reach");
    let trunk = world.trunks[index].clone();
    assert_eq!(bar(&world), "Z process  X get out");
    assert!(common::no_calls(press(&mut world, A)).is_empty());
    let cut = world.cut.expect("cut mode open from the seat");
    assert_eq!((cut.line, cut.mark), (trunk.line(), mark));
    assert!(tractor::driving(&world));
    assert_eq!(bar(&world), "hold Z cut  <> move mark  X done");
    let at = the_tractor(&world).at;

    // Two places east, the tractor still: the mark moves and it does not.
    held(&mut world, RIGHT, 1);
    held(&mut world, Input::NONE, 1);
    held(&mut world, RIGHT, 1);
    held(&mut world, Input::NONE, 1);
    assert_eq!(world.cut.unwrap().mark, mark + 2);
    assert_eq!(the_tractor(&world).at, at);

    // Let go short of the quarter second, nothing is cut, and it starts again.
    let events = common::no_calls(held(&mut world, A, 10));
    assert_eq!(events, [Event::Sawing { trunk: trunk.id }]);
    held(&mut world, Input::NONE, 1);
    assert_eq!(the_tractor(&world).saw, 0);
    let events = common::no_calls(held(&mut world, A, 14));
    assert_eq!(events, [Event::Sawing { trunk: trunk.id }]);
    let events = common::no_calls(held(&mut world, A, 1));
    let tip = world.trunks.iter().find(|piece| piece.line() == trunk.line() && piece.offset == mark + 2).unwrap().id;
    let (near, far) = ((mark + 2) as f32 / 2.0, (trunk.half_meters - mark - 2) as f32 / 2.0);
    assert_eq!(events, [Event::Bucked { trunk: trunk.id, into: [trunk.id, tip], meters: [near, far] }]);
    // On the cut, held on, it cuts nothing more.
    assert!(common::no_calls(held(&mut world, A, 30)).is_empty());
    assert!(bucking::piece_at(&world.trunks, trunk.line(), mark + 2).is_none());

    // `b` closes it, the logger still in the seat, and `b` again gets out.
    held(&mut world, Input::NONE, 1);
    press(&mut world, B);
    assert!(world.cut.is_none() && tractor::driving(&world));
    assert_eq!(common::no_calls(press(&mut world, B)), [Event::GotOut]);

    // The lengths are drawn on the side away from the tractor.
    let mut world = world_at("processor");
    press(&mut world, A);
    assert_eq!(the_tractor(&world).facing, Facing::Down);
    let list = draw_list(&world);
    let label = (list.commands().iter())
        .filter(|command| command.tag.is_some_and(|tag| tag.kind == bucking::CUT_TAG))
        .find_map(|command| match &command.op {
            Op::Text { pos, .. } => Some(*pos),
            _ => None,
        })
        .expect("the lengths");
    let log = world.trunks.last().unwrap().rect(&world.map);
    assert!(label.y > log.bottom(), "the lengths at {label:?}, below the log {log:?}, the tractor above it");
}

#[test]
fn the_processor_does_not_fell_and_the_grapple_lifts_nothing_standing() {
    let mut world = world_at("tractor");
    // Facing a tree with the head, it fells; with the others, nothing.
    world.bought.extend([Item::Grapple, Item::Processor]);
    for attachment in [Attachment::Grapple, Attachment::Processor] {
        tractor::put_on(&mut world, attachment);
        assert!(tractor::target(&world).is_none());
        assert!(logger::felling::ghost(&world).is_none());
        let trees = world.trees.len();
        held(&mut world, A, 60);
        assert_eq!(world.trees.len(), trees, "the {attachment:?} fells nothing");
    }
}

#[test]
fn a_save_keeps_what_is_on_each_end_and_the_grapples_log() {
    let mut world = world_at("grapple");
    world.bought.push(Item::TractorGrinder);
    tractor::fit(&mut world, End::Rear, Some(Attachment::Grinder));
    press(&mut world, A);
    let piece = grapple::held(&world).cloned().expect("the trunk in the jaws");
    let kept = save::kept(&world);
    let on = kept.ends.map(|ends| (ends.front, ends.rear));
    assert_eq!(on, Some((Some(Attachment::Grapple), Some(Attachment::Grinder))));
    assert_eq!((kept.jaws.clone(), kept.trailer.clone()), (Some(piece.clone()), None));
    let loaded = World::load(7, tuning("clearing"), &Save::of(&kept)).expect("the save loads");
    loaded.check_invariants().unwrap();
    let tractor = loaded.tractor.as_ref().unwrap();
    assert_eq!(tractor.at, barn::apron(&loaded));
    assert_eq!(ends(&loaded), (Some(Attachment::Grapple), Some(Attachment::Grinder)));
    assert_eq!(tractor.jaws, Some(piece));

    // The front bare is kept bare.
    let mut world = world_at("processor");
    tractor::fit(&mut world, End::Front, None);
    let loaded = World::load(7, tuning("clearing"), &Save::of(&save::kept(&world))).unwrap();
    assert_eq!(ends(&loaded), (None, None));
    // A save from before the two ends keeps the one on the front; with
    // nothing kept, the head.
    let world = world_at("processor");
    let mut kept = save::kept(&world);
    kept.ends = None;
    let loaded = World::load(7, tuning("clearing"), &Save::of(&kept)).unwrap();
    assert_eq!(ends(&loaded), (Some(Attachment::Processor), None));
    kept.attachment = Attachment::default();
    let loaded = World::load(7, tuning("clearing"), &Save::of(&kept)).unwrap();
    assert_eq!(ends(&loaded), (Some(Attachment::Head), None));
}

/// Drives the tractor toward `to`, the arrows on one axis at a time and the
/// other when it is held up, until its middle is within `near` of it.
fn drive_to(world: &mut World, to: (i32, i32), near: i32) {
    let mut across = true;
    let (mut still, mut boxed) = (0, 0);
    for _ in 0..3000 {
        let at = the_tractor(world).at;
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
        if the_tractor(world).at == at {
            still += 1;
            if still > 4 {
                across = !across;
                still = 0;
                boxed += 1;
            }
        } else {
            boxed = 0;
        }
        // Held up both ways, it steps aside and tries again.
        if boxed >= 2 {
            held(world, if across { DOWN } else { LEFT }, 16);
            boxed = 0;
        }
    }
    panic!("never got near {to:?}: at {:?}", the_tractor(world).at);
}

/// Drives to the barn's apron and presses `a` until `attachment` is on the
/// front.
fn swap_to(world: &mut World, attachment: Attachment) {
    drive_to(world, barn::apron(world), 0);
    for _ in 0..6 {
        if the_tractor(world).front == Some(attachment) {
            return;
        }
        let events = common::no_calls(press(world, A));
        assert!(matches!(events.as_slice(), [Event::Attached { .. }]), "{events:?}");
    }
    assert_eq!(the_tractor(world).front, Some(attachment));
}

#[test]
fn the_plans_check_grapple_and_processor_bought_a_trunk_carried_cut_and_its_pieces_delivered() {
    // The grapple and the processor bought, kept in the barn.
    let mut world = world_at("grapple");
    let index = world.trunks.len() - 1;
    let whole = world.trunks[index].clone();
    let beside = the_tractor(&world).at;
    tractor::put_on(&mut world, Attachment::Head);
    world.bought.retain(|&item| item != Item::Grapple);
    world.money = 3500;
    assert!(shop::buy(&mut world, Item::Grapple, &mut Vec::new()));
    assert!(shop::buy(&mut world, Item::Processor, &mut Vec::new()));

    // The grapple on at the barn, the whole trunk taken in its jaws and set
    // down in the yard.
    swap_to(&mut world, Attachment::Grapple);
    drive_to(&mut world, beside, 0);
    held(&mut world, DOWN, 1);
    assert_eq!(grapple::offer(&world).map(|offer| matches!(offer, Offer::Grip(_))), Some(true));
    assert_eq!(common::no_calls(press(&mut world, A)), [Event::Grappled { piece: whole.id }]);
    let open = [(beside.0, beside.1 - 24), (beside.0 + 30, beside.1 - 24), (beside.0 - 30, beside.1 - 24)]
        .into_iter()
        .find(|&at| {
            drive_to(&mut world, at, 2);
            held(&mut world, RIGHT, 1);
            grapple::drop_spot(&world).is_some_and(|spot| logger::haul::put_blocker(&world, &spot).is_none())
        });
    assert!(open.is_some(), "somewhere in the yard to set it down");
    let events = common::no_calls(press(&mut world, A));
    assert_eq!(events, [Event::PutDown { trunk: whole.id }], "{}", bar(&world));
    let laid = world.trunks.last().unwrap().clone();

    // Back with the processor, it is cut at 3 m and again at 6 m from its
    // butt, the lengths an order asks for.
    let near = the_tractor(&world).at;
    swap_to(&mut world, Attachment::Processor);
    drive_to(&mut world, (near.0 - 20, near.1), 0);
    held(&mut world, RIGHT, 20);
    assert!(processor::at_hand(&world).is_some(), "the trunk in front: {}", bar(&world));
    press(&mut world, A);
    let mut cuts = 0;
    for target in [6, 12] {
        let mark = world.cut.unwrap().mark;
        let way = if target > mark { RIGHT } else { LEFT };
        for _ in 0..mark.abs_diff(target) {
            held(&mut world, way, 1);
            held(&mut world, Input::NONE, 1);
        }
        assert_eq!(world.cut.unwrap().mark, target);
        let events = common::no_calls(held(&mut world, A, 15));
        cuts += events.iter().filter(|event| matches!(event, Event::Bucked { .. })).count();
        held(&mut world, Input::NONE, 1);
    }
    assert_eq!(cuts, 2);
    let pieces: Vec<u32> = bucking::line(&world.trunks, laid.line()).iter().map(|&i| world.trunks[i].half_meters).collect();
    assert_eq!(pieces, [6, 6, laid.half_meters - 12]);
    press(&mut world, B);

    // The grapple again: the 3 m butt piece into stock at the door.
    swap_to(&mut world, Attachment::Grapple);
    drive_to(&mut world, (near.0 - 20, near.1), 0);
    held(&mut world, RIGHT, 20);
    assert_eq!(grapple::offer(&world).map(|offer| matches!(offer, Offer::Grip(_))), Some(true));
    press(&mut world, A);
    let piece = grapple::held(&world).cloned().unwrap();
    let zone = warehouse::drop_zone(&world.map, world.warehouse).center();
    drive_to(&mut world, (zone.x as i32, zone.y as i32), 4);
    let before = world.stock.len() as u32;
    let events = common::no_calls(press(&mut world, A));
    assert_eq!(events, [Event::Delivered { piece: piece.id, stock: before + 1 }]);

    // A load finds the grapple on at the barn.
    let loaded = World::load(1, tuning("clearing"), &Save::of(&save::kept(&world))).unwrap();
    loaded.check_invariants().unwrap();
    assert_eq!(loaded.tractor.as_ref().unwrap().front, Some(Attachment::Grapple));
}

/// Turns the driven tractor round where it stands, its rear now where its
/// front was: its footprint is the same either way it runs.
fn turn_round(world: &mut World) {
    let tractor = world.tractor.as_mut().unwrap();
    tractor.facing = tractor.facing.back();
    let (at, facing) = (tractor.at, tractor.facing);
    logger::truck::seat_at(&mut world.player, at, facing);
    world.check_invariants().unwrap();
}

#[test]
fn the_tractors_grinder_grinds_a_stump_away_in_half_a_second_held() {
    let mut world = world_at("tractor_grinder");
    let stump = world.stumps.last().unwrap().clone();
    assert_eq!(ends(&world), (Some(Attachment::Head), Some(Attachment::Grinder)));
    assert_eq!(tractor::grind_target(&world), Some(stump.id));
    assert_eq!(bar(&world), "hold Shift grind  X get out");
    // `a` is the head's, and grinds nothing.
    assert!(common::no_calls(held(&mut world, A, 40)).iter().all(|event| !matches!(event, Event::StumpGround { .. })));
    held(&mut world, Input::NONE, 1);

    // Let go after a quarter second, two bites of four are in and the stump
    // stays.
    let at = the_tractor(&world).at;
    let events = common::no_calls(held(&mut world, SHIFT, 15));
    assert_eq!(
        events,
        [Event::StumpGround { stump: stump.id, bites: 1 }, Event::StumpGround { stump: stump.id, bites: 2 }]
    );
    held(&mut world, Input::NONE, 1);
    assert_eq!(the_tractor(&world).grind, None);
    assert!(world.stumps.iter().any(|one| one.id == stump.id && one.ground == 2));

    // A key held from before does not start it.
    world.prev_input = SHIFT;
    assert!(common::no_calls(held(&mut world, SHIFT, 10)).is_empty());
    held(&mut world, Input::NONE, 1);

    // Held again, the tractor still, the last two bites and it is gone.
    let events = common::no_calls(held(&mut world, SHIFT, 15));
    assert_eq!(
        events,
        [
            Event::StumpGround { stump: stump.id, bites: 3 },
            Event::StumpGround { stump: stump.id, bites: 4 },
            Event::StumpCleared { stump: stump.id, cell: stump.cell },
        ]
    );
    assert!(!world.stumps.iter().any(|one| one.id == stump.id));
    assert_eq!(the_tractor(&world).at, at);
    assert_eq!(bar(&world), "X get out");

    // A whole grind takes half a second, and on the front it takes `a`.
    let mut world = world_at("tractor_grinder");
    let stump = world.stumps.last().unwrap().id;
    turn_round(&mut world);
    tractor::fit(&mut world, End::Front, Some(Attachment::Grinder));
    assert_eq!(ends(&world), (Some(Attachment::Grinder), None));
    assert_eq!(tractor::grind_target(&world), Some(stump));
    assert_eq!(bar(&world), "hold Z grind  X get out");
    assert!(common::no_calls(held(&mut world, SHIFT, 30)).is_empty());
    held(&mut world, Input::NONE, 1);
    let events = common::no_calls(held(&mut world, A, 29));
    assert!(!events.iter().any(|event| matches!(event, Event::StumpCleared { .. })));
    let events = common::no_calls(held(&mut world, A, 1));
    assert!(matches!(events.as_slice(), [.., Event::StumpCleared { .. }]), "{events:?}");
}

#[test]
fn the_grapple_and_the_processor_work_from_the_rear_with_shift() {
    // The grapple on the rear, the log behind: Shift grips it, `a` nothing.
    let mut world = world_at("grapple");
    let index = grapple::target(&world).unwrap();
    let whole = world.trunks[index].id;
    turn_round(&mut world);
    tractor::fit(&mut world, End::Rear, Some(Attachment::Grapple));
    assert_eq!(ends(&world), (None, Some(Attachment::Grapple)));
    assert_eq!(grapple::target(&world), Some(index));
    assert_eq!(bar(&world), "Shift grip  X get out");
    assert!(common::no_calls(press(&mut world, A)).is_empty());
    assert_eq!(common::no_calls(press(&mut world, SHIFT)), [Event::Grappled { piece: whole }]);
    // Set down beyond the rear, the way it faces.
    held(&mut world, UP, 20);
    let tractor = the_tractor(&world).clone();
    let spot = grapple::drop_spot(&world).expect("a spot behind");
    assert_eq!(spot.toward, tractor.toward(End::Rear));
    assert_eq!(Some(spot.base), world.map.cell_at(tractor::tip(&tractor, End::Rear)));

    // The processor on the rear: Shift opens cut mode and, held, cuts.
    let mut world = world_at("processor");
    let (index, _) = processor::at_hand(&world).unwrap();
    let trunk = world.trunks[index].id;
    turn_round(&mut world);
    tractor::fit(&mut world, End::Rear, Some(Attachment::Processor));
    assert!(processor::at_hand(&world).is_some());
    assert_eq!(bar(&world), "Shift process  X get out");
    assert!(common::no_calls(press(&mut world, A)).is_empty());
    assert!(world.cut.is_none());
    press(&mut world, SHIFT);
    assert!(world.cut.is_some());
    assert!(common::no_calls(held(&mut world, A, 20)).is_empty(), "`a` does not saw");
    held(&mut world, Input::NONE, 1);
    let events = common::no_calls(held(&mut world, SHIFT, 15));
    assert!(matches!(events.as_slice(), [Event::Sawing { .. }, Event::Bucked { trunk: cut, .. }] if *cut == trunk), "{events:?}");
}

#[test]
fn the_head_on_the_rear_fells_away_from_the_tractors_back() {
    let mut world = world_at("tractor");
    let index = tractor::target(&world).expect("a tree in the head's reach");
    let id = world.trees[index].id;
    turn_round(&mut world);
    tractor::fit(&mut world, End::Rear, Some(Attachment::Head));
    assert_eq!(ends(&world), (None, Some(Attachment::Head)));
    assert_eq!(tractor::target(&world), Some(index));
    let ghost = logger::felling::ghost(&world).expect("the fall's ghost");
    assert_eq!(ghost.toward, Facing::Right);
    assert_eq!(bar(&world), "hold Shift fell  X get out");
    let events = common::no_calls(held(&mut world, SHIFT, 30));
    assert!(events.iter().any(|event| matches!(event, Event::TreeFelled { tree, .. } if *tree == id)), "{events:?}");
    let trunk = world.trunks.last().unwrap();
    assert_eq!(trunk.toward, Facing::Right);
}

#[test]
fn the_grapple_ahead_and_the_trailer_behind_work_at_once() {
    let mut world = world_at("winch");
    world.bought.push(Item::Grapple);
    tractor::fit(&mut world, End::Front, Some(Attachment::Grapple));
    assert_eq!(ends(&world), (Some(Attachment::Grapple), Some(Attachment::Trailer)));
    let index = logger::trailer::target(&world).expect("the trunk beside the trailer");
    let trunk = world.trunks[index].id;
    let piece = log(&mut world, 6, false);
    hold_in_jaws(&mut world, piece.clone());
    // Both keys' hints, as many as fit before the way out.
    let line = bar(&world);
    assert!(line.len() <= logger::hud::COLUMNS, "{line}");
    assert!(line.starts_with("Z set down") && line.ends_with("X get out"), "{line}");
    // Shift winches the trunk on while the grapple holds its log.
    let events = common::no_calls(held(&mut world, SHIFT, 60));
    assert!(events.contains(&Event::Winched { piece: trunk, load: 1 }), "{events:?}");
    assert_eq!(grapple::held(&world), Some(&piece));
    // And `a` lets the grapple's log go, the trailer's load kept.
    held(&mut world, Input::NONE, 1);
    let events = common::no_calls(press(&mut world, A));
    assert!(matches!(events.as_slice(), [Event::PutDown { .. } | Event::PutDownRefused { .. }]), "{events:?}");
    assert_eq!(world.trailer.as_ref().unwrap().load.len(), 1);
}
