//! Bucking (D16, D22): cut mode on a trunk lying down, the mark sliding in half
//! meters over cuts already made, swings that cut, and the pieces they make, each
//! with a species and a length that add up to the trunk's.

use crate::common;

use common::{DOWN, LEFT, RIGHT, UP, body_at, draw_list, world_at};
use engine::prelude::*;
use logger::bucking::{CROWN_MIN, CUT_TAG, at_hand, buck, line, meters_text, piece_at, slide};
use logger::player::Aim;
use logger::scenarios::BY_TRUNK_LENGTH;
use logger::wood::{Line, TRUNK_TAG, span_cells};
use logger::{Event, Facing, Player, Trunk, World};

const A: Input = Input {
    a: true,
    ..Input::NONE
};
const B: Input = Input {
    b: true,
    ..Input::NONE
};

/// Steps `world` holding `input`, every step checked, and returns the events.
fn hold(world: &mut World, input: Input, steps: u32) -> Vec<Event> {
    let mut events = Vec::new();
    for step in 0..steps {
        world.step(&input, &mut events);
        if let Err(problem) = world.check_invariants() {
            panic!("step {step} holding {input:?}: {problem}");
        }
    }
    events
}

/// A press of `input` for one step, then a step of nothing.
fn tap(world: &mut World, input: Input) -> Vec<Event> {
    let mut events = hold(world, input, 1);
    events.extend(hold(world, Input::NONE, 1));
    events
}

fn mark(world: &World) -> u32 {
    world.cut.expect("cut mode is open").mark
}

/// Taps the arrow `input` until the mark is at `to`, at most 60 taps.
fn slide_to(world: &mut World, to: u32, toward_tip: Input, toward_stump: Input) {
    for _ in 0..60 {
        let now = mark(world);
        if now == to {
            return;
        }
        tap(world, if now < to { toward_tip } else { toward_stump });
    }
    panic!("the mark stopped at {}, short of {to}", mark(world));
}

/// Holds `a` through the swings of one cut, then lets go.
fn cut(world: &mut World) -> Vec<Event> {
    let steps = world.tuning.tools.axe.steps * world.tuning.bucking.bites;
    let mut events = hold(world, A, steps);
    events.extend(hold(world, Input::NONE, 1));
    events
}

/// The lengths of the pieces of `on` in half meters, in order along it.
fn lengths(world: &World, on: Line) -> Vec<u32> {
    (line(&world.trunks, on).iter())
        .map(|&i| world.trunks[i].half_meters)
        .collect()
}

/// The world at `by_trunk` with cut mode opened by a tap of `a`.
fn cutting() -> World {
    let mut world = world_at("by_trunk");
    tap(&mut world, A);
    assert!(world.cut.is_some(), "a tap of `a` at the trunk opens cut mode");
    world
}

#[test]
fn an_11_m_trunk_cut_at_3_6_and_9_m_gives_three_3_m_pieces_and_a_2_m_one() {
    let mut world = cutting();
    let trunk = world.trunks[0].clone();
    assert_eq!(trunk.half_meters, BY_TRUNK_LENGTH);
    let mut bucked = Vec::new();
    for at in [6, 12, 18] {
        slide_to(&mut world, at, RIGHT, LEFT);
        bucked.extend(
            cut(&mut world)
                .into_iter()
                .filter(|e| matches!(e, Event::Bucked { .. })),
        );
    }
    assert_eq!(lengths(&world, trunk.line()), [6, 6, 6, 4]);
    let meters: Vec<f32> = world.trunks.iter().map(Trunk::meters).collect();
    assert_eq!(meters, [3.0, 3.0, 3.0, 2.0]);
    assert!(world.trunks.iter().all(|piece| piece.species == trunk.species));
    assert_eq!(bucked.len(), 3);
    assert_eq!(
        bucked[0],
        Event::Bucked {
            trunk: trunk.id,
            into: [trunk.id, world.trunks[1].id],
            meters: [3.0, 8.0],
        }
    );
    // End to end along the line from the stump, the crown on the last alone.
    let mut along = 0;
    for piece in &world.trunks {
        assert_eq!(piece.offset, along);
        along = piece.end();
        assert_eq!(piece.crown, along == trunk.half_meters, "piece {}", piece.id);
    }
    assert_eq!(along, trunk.half_meters);
    // The pieces cover the trunk's box, no more and no less.
    let first = world.trunks[0].rect(&world.map);
    let last = world.trunks[3].rect(&world.map);
    assert_eq!((first.x, last.right()), (trunk.rect(&world.map).x, trunk.rect(&world.map).right()));
}

#[test]
fn lengths_always_add_up_to_the_trunks_through_any_input() {
    // Mashed buttons from cut mode: whatever is cut, lifted or put down, the
    // pieces of the tree, lying, carried or in stock, add up to the trunk, with
    // the invariants checked each step.
    let seeds: Vec<u64> = (0..24).collect();
    common::each(&seeds, |&seed| {
        let mut world = cutting();
        let tree = world.trunks[0].tree;
        let mut rng = Rng::new(seed);
        let mut events = Vec::new();
        for _ in 0..80 {
            let input = Input {
                left: rng.chance(0.3),
                right: rng.chance(0.3),
                up: rng.chance(0.1),
                down: rng.chance(0.1),
                a: rng.chance(0.6),
                b: rng.chance(0.05),
                ..Input::NONE
            };
            events.extend(hold(&mut world, input, rng.range_i32(1, 40) as u32));
            let lying = (world.trunks.iter()).filter(|t| t.tree == tree).map(|t| t.half_meters);
            let off = (world.carry.iter().chain(&world.stock)).filter(|p| p.tree == tree);
            let off = off.map(|p| p.half_meters);
            assert_eq!(lying.chain(off).sum::<u32>(), BY_TRUNK_LENGTH, "seed {seed}");
        }
        let cuts = events.iter().filter(|e| matches!(e, Event::Bucked { .. })).count();
        // Walking, they may fell another tree: count this one's pieces alone.
        let lying = world.trunks.iter().filter(|t| t.tree == tree).count();
        let off = (world.carry.iter().chain(&world.stock)).filter(|p| p.tree == tree).count();
        let pieces = lying + off;
        assert_eq!(pieces, cuts + 1, "seed {seed}");
    });
}

#[test]
fn any_cuts_leave_pieces_end_to_end_and_none_short() {
    let base = world_at("by_trunk");
    let tree = base.trunks[0].line();
    for seed in 0..200 {
        let mut world = base.clone();
        let mut rng = Rng::new(seed);
        for _ in 0..rng.range_i32(1, 12) {
            let at = rng.range_i32(1, BY_TRUNK_LENGTH as i32) as u32;
            if let Some(index) = piece_at(&world.trunks, tree, at) {
                buck(&mut world, index, at);
            }
        }
        world.check_invariants().unwrap_or_else(|p| panic!("seed {seed}: {p}"));
        let pieces = lengths(&world, tree);
        assert_eq!(pieces.iter().sum::<u32>(), BY_TRUNK_LENGTH, "seed {seed}");
        assert!(pieces.iter().all(|&n| n >= 1), "seed {seed}: {pieces:?}");
        assert!(*pieces.last().unwrap() >= CROWN_MIN, "seed {seed}: {pieces:?}");
    }
}

#[test]
fn a_tap_opens_cut_mode_when_let_go_and_b_leaves() {
    let mut world = world_at("by_trunk");
    let at = body_at(&world);
    // Pressed, nothing opens yet, and nothing swings.
    hold(&mut world, A, 1);
    assert_eq!(world.cut, None);
    assert_eq!(world.player.chop, None);
    // Let go, cut mode opens; pressed again, the axe swings at the mark.
    hold(&mut world, Input::NONE, 1);
    assert!(world.cut.is_some());
    hold(&mut world, A, 1);
    assert_eq!(world.player.chop.map(|chop| chop.at), Some(Aim::Mark));
    // In cut mode the arrows slide the mark and never walk.
    hold(&mut world, Input::NONE, 40);
    hold(&mut world, RIGHT, 30);
    hold(&mut world, UP, 30);
    assert_eq!(body_at(&world), at);
    // `b` leaves, and the arrows walk again.
    tap(&mut world, B);
    assert_eq!(world.cut, None);
    hold(&mut world, DOWN, 10);
    assert_ne!(body_at(&world), at);
}

#[test]
fn a_leaves_mid_swing_and_no_bite_lands() {
    let mut world = cutting();
    hold(&mut world, A, 3);
    assert!(world.player.chop.is_some());
    let mut events = hold(&mut world, B, 1);
    events.extend(hold(&mut world, Input::NONE, 60));
    assert_eq!(world.cut, None);
    assert_eq!(world.player.chop, None);
    assert!(events.is_empty(), "{events:?}");
}

#[test]
fn a_does_not_open_cut_mode_with_a_tree_in_reach_or_held_from_felling() {
    // A tree in reach: `a` chops it.
    let mut world = world_at("ready_to_fell");
    hold(&mut world, A, 1);
    assert_eq!(world.cut, None);
    assert!(matches!(world.player.chop.map(|c| c.at), Some(Aim::Tree(_))));
    // Held through the fall, with the trunk now in front, it still does not open.
    let steps = world.tuning.tools.axe.steps * (world.tuning.felling.chops + 2);
    let events = hold(&mut world, A, steps);
    assert!(events.iter().any(|e| matches!(e, Event::TreeFelled { .. })));
    assert_eq!(world.cut, None);
    // Nothing at hand: nothing opens.
    let mut world = world_at("clearing");
    tap(&mut world, A);
    assert_eq!(world.cut, None);
}

#[test]
fn the_mark_opens_at_the_half_meter_nearest_the_feet() {
    let world = world_at("by_trunk");
    let (index, at) = at_hand(&world).expect("a trunk at hand");
    let trunk = &world.trunks[index];
    let feet = world.player.body.rect().center();
    let off = (trunk.point(&world.map, at).x - feet.x).abs();
    assert!(off <= 1.0, "the mark at {at} is {off} px from the feet");
    let mut world = world;
    tap(&mut world, A);
    assert_eq!(mark(&world), at);
}

#[test]
fn the_mark_slides_a_half_meter_a_tap_and_repeats_when_held() {
    let mut world = cutting();
    let start = mark(&world);
    tap(&mut world, RIGHT);
    assert_eq!(mark(&world), start + 1);
    tap(&mut world, LEFT);
    assert_eq!(mark(&world), start);
    // Arrows across the trunk do nothing.
    tap(&mut world, UP);
    tap(&mut world, DOWN);
    assert_eq!(mark(&world), start);
    // Held: one step at once, then one each `slide_repeat` after `slide_delay`.
    let tuning = world.tuning.bucking.clone();
    let held = tuning.slide_delay + tuning.slide_repeat * 3;
    hold(&mut world, RIGHT, held);
    assert_eq!(mark(&world), start + 4);
}

#[test]
fn the_mark_stops_at_the_ends_and_short_of_the_crowns_tip() {
    let mut world = cutting();
    hold(&mut world, LEFT, 200);
    assert_eq!(mark(&world), 1, "a half meter from the butt");
    hold(&mut world, Input::NONE, 1);
    hold(&mut world, RIGHT, 300);
    assert_eq!(mark(&world), BY_TRUNK_LENGTH - CROWN_MIN, "2 m from the tip");
}

#[test]
fn after_a_cut_the_mark_rests_on_it_and_slides_over_it() {
    let mut world = cutting();
    slide_to(&mut world, 8, RIGHT, LEFT);
    cut(&mut world);
    assert_eq!(world.trunks.len(), 2);
    assert_eq!(mark(&world), 8, "the mark stays on the cut");
    assert_eq!(piece_at(&world.trunks, world.trunks[0].line(), 8), None);
    // `a` there swings nothing.
    let events = hold(&mut world, A, 60);
    assert!(events.is_empty(), "{events:?}");
    assert_eq!(world.player.chop, None);
    hold(&mut world, Input::NONE, 1);
    // Back and forth over it, it never lands on it again.
    tap(&mut world, LEFT);
    assert_eq!(mark(&world), 7);
    tap(&mut world, RIGHT);
    assert_eq!(mark(&world), 9);
    assert_eq!(slide(&world.trunks, world.trunks[0].line(), 9, -1), Some(7));
}

#[test]
fn moving_the_mark_starts_the_bites_again() {
    let mut world = cutting();
    let swing = world.tuning.tools.axe.steps;
    let events = common::no_calls(hold(&mut world, A, swing));
    assert_eq!(events.len(), 1, "{events:?}");
    assert_eq!(world.cut.unwrap().bites, 1);
    hold(&mut world, Input::NONE, 1);
    tap(&mut world, RIGHT);
    assert_eq!(world.cut.unwrap().bites, 0);
    let bites = world.tuning.bucking.bites;
    let events = hold(&mut world, A, swing * (bites - 1));
    assert!(!events.iter().any(|e| matches!(e, Event::Bucked { .. })), "{events:?}");
    let events = hold(&mut world, A, swing);
    assert!(events.iter().any(|e| matches!(e, Event::Bucked { .. })), "{events:?}");
}

#[test]
fn the_arrows_along_a_trunk_lying_up_and_down_slide_the_mark() {
    // The trunk of `tree_felled` lies north of its stump; stand on its middle.
    let mut world = world_at("tree_felled");
    let trunk = world.trunks[0].clone();
    assert_eq!(trunk.toward, Facing::Up);
    let middle = trunk.point(&world.map, 8);
    world.player = Player::standing_at((middle.x as i32, middle.y as i32 + 2));
    tap(&mut world, A);
    let start = mark(&world);
    assert!((7..=9).contains(&start), "{start}");
    // Up is toward the tip of a trunk lying north.
    tap(&mut world, UP);
    assert_eq!(mark(&world), start + 1);
    tap(&mut world, DOWN);
    tap(&mut world, DOWN);
    assert_eq!(mark(&world), start - 1);
    tap(&mut world, RIGHT);
    assert_eq!(mark(&world), start - 1);
    cut(&mut world);
    assert_eq!(lengths(&world, trunk.line()), [start - 1, trunk.half_meters - start + 1]);
}

#[test]
fn a_piece_lies_on_the_cells_its_span_touches() {
    let world = world_at("by_trunk");
    let trunk = &world.trunks[0];
    let col = trunk.base.col;
    let row = trunk.base.row;
    // 3 m to 6 m is 12 to 24 px past the stump's edge: the 2nd and 3rd cells.
    let cells = span_cells(&world.map, trunk.base, Facing::Right, 6, 6);
    assert_eq!(cells, [Cell::new(col + 2, row), Cell::new(col + 3, row)]);
    // A half meter in a cell's middle touches that cell alone.
    let cells = span_cells(&world.map, trunk.base, Facing::Right, 1, 1);
    assert_eq!(cells, [Cell::new(col + 1, row)]);
}

#[test]
fn the_mark_and_lengths_show_in_cut_mode_only() {
    let world = world_at("by_trunk");
    assert_eq!(draw_list(&world).tagged(CUT_TAG).count(), 0);
    let world = world_at("cutting");
    let list = draw_list(&world);
    assert!(list.tagged(CUT_TAG).count() > 3);
    let cut = world.cut.unwrap();
    let texts: Vec<&str> = (list.tagged(CUT_TAG))
        .filter_map(|command| match &command.op {
            Op::Text { text, .. } => Some(text.as_str()),
            _ => None,
        })
        .collect();
    let want = format!(
        "{}|{}",
        meters_text(cut.mark),
        meters_text(BY_TRUNK_LENGTH - cut.mark)
    );
    assert_eq!(texts, [want.as_str()]);
    assert_eq!(meters_text(7), "3.5");
    assert_eq!(meters_text(6), "3");
}

#[test]
fn each_piece_is_drawn_and_the_crown_only_on_the_last() {
    let mut world = cutting();
    slide_to(&mut world, 10, RIGHT, LEFT);
    cut(&mut world);
    let list = draw_list(&world);
    for piece in &world.trunks {
        let sprites: Vec<&str> = (list.tagged(TRUNK_TAG))
            .filter(|c| c.tag.is_some_and(|t| t.id == piece.id))
            .filter_map(|c| match &c.op {
                Op::Sprite { name, .. } => Some(&**name),
                _ => None,
            })
            .collect();
        let tips = sprites.iter().filter(|s| s.starts_with("log_tip")).count();
        let butts = sprites.iter().filter(|s| s.starts_with("log_butt")).count();
        assert_eq!(tips, usize::from(piece.crown), "piece {}", piece.id);
        assert_eq!(butts, if piece.crown { 1 } else { 2 }, "piece {}: {sprites:?}", piece.id);
    }
}

#[test]
fn cut_mode_ticks_where_a_cut_would_make_a_piece_an_order_asks_for() {
    use logger::bucking::{ORDER_TICK_TAG, order_lengths};
    use logger::{Order, Species};
    let mut world = world_at("cutting");
    let tuning = world.tuning.orders.clone();
    let order = |id: u32, half_meters: u32| Order::new(id, Species::Pine, half_meters, 2, &tuning);
    // Orders for 3 m, twice, 4 m, and 10 m, which would leave the crown under 2 m.
    world.orders = vec![order(9001, 6), order(9002, 8), order(9003, 6), order(9004, 20)];
    assert_eq!(order_lengths(&world, Species::Pine), [6, 8, 20]);
    let trunk = world.trunks[0].clone();
    let ticks = |world: &World| -> Vec<(u32, f32)> {
        (draw_list(world).tagged(ORDER_TICK_TAG))
            .map(|command| match &command.op {
                Op::Rect { rect, .. } => (command.tag.unwrap().id, rect.x + 1.0),
                other => panic!("an order's tick is a rect, not {other:?}"),
            })
            .collect()
    };
    // A tick above and below the trunk at 3 m and at 4 m from its butt.
    let (at_3, at_4) = (trunk.point(&world.map, 6).x, trunk.point(&world.map, 8).x);
    assert_eq!(ticks(&world), [(6, at_3), (6, at_3), (8, at_4), (8, at_4)]);
    // Cut at 3 m with the mark beyond the cut, they are measured from the cut.
    buck(&mut world, 0, 6);
    let mut cut = world.cut.unwrap();
    cut.mark = 8;
    world.cut = Some(cut);
    let (at_6, at_7) = (trunk.point(&world.map, 12).x, trunk.point(&world.map, 14).x);
    assert_eq!(ticks(&world), [(6, at_6), (6, at_6), (8, at_7), (8, at_7)]);
    // With the mark on the 3 m piece, a cut would only make shorter ones.
    cut.mark = 2;
    world.cut = Some(cut);
    assert!(ticks(&world).is_empty());
    // No orders, no ticks.
    world.orders.clear();
    cut.mark = 8;
    world.cut = Some(cut);
    assert!(ticks(&world).is_empty());
}
