//! The warehouse's stock (D24): carrying a piece in the drop zone, `a` puts it
//! into stock, up to the capacity; a full warehouse refuses it. The zone's
//! outline and the woodpile are drawn.

use crate::common;

use common::{UP, draw_list, world_at};
use engine::prelude::*;
use logger::warehouse::{PILE_TAG, ZONE_TAG, drop_zone, in_zone};
use logger::{Event, World};

const A: Input = Input {
    a: true,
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

fn tap(world: &mut World, input: Input) -> Vec<Event> {
    let mut events = hold(world, input, 1);
    events.extend(hold(world, Input::NONE, 1));
    events
}

#[test]
fn a_piece_delivered_in_the_drop_zone_moves_into_stock() {
    let mut world = world_at("carrying");
    let piece = world.carry.clone().expect("carrying");
    // A cell below the zone, `a` does nothing.
    assert!(!in_zone(&world));
    let events = tap(&mut world, A);
    assert!(events.is_empty(), "{events:?}");
    assert!(world.carry.is_some());
    // Walked up into it, `a` delivers.
    hold(&mut world, UP, 24);
    assert!(in_zone(&world));
    let events = tap(&mut world, A);
    assert_eq!(events, [Event::Delivered { piece: piece.id, stock: 1 }]);
    assert_eq!(world.carry, None);
    assert_eq!(world.stock, std::slice::from_ref(&piece));
    // In stock, it is drawn on the woodpile.
    let list = draw_list(&world);
    assert!(list.tagged(PILE_TAG).all(|c| c.tag.is_some_and(|t| t.id == piece.id)));
    assert!(list.tagged(PILE_TAG).count() > 2);
}

#[test]
fn a_full_warehouse_refuses_more() {
    let mut world = world_at("stock_full");
    let capacity = world.tuning.warehouse.capacity as usize;
    assert_eq!(world.stock.len(), capacity);
    assert!(in_zone(&world));
    let piece = world.carry.clone().expect("carrying");
    let events = tap(&mut world, A);
    assert_eq!(events, [Event::StockFull { piece: piece.id }]);
    assert_eq!(world.carry, Some(piece));
    assert_eq!(world.stock.len(), capacity);
    // One fewer in stock, it goes in.
    world.stock.pop();
    let events = tap(&mut world, A);
    assert!(matches!(events[..], [Event::Delivered { stock, .. }] if stock as usize == capacity));
}

#[test]
fn the_drop_zone_is_below_the_door_and_outlined() {
    let world = world_at("clearing");
    let zone = drop_zone(&world.map, world.warehouse);
    let base = world.warehouse_base();
    assert_eq!(zone.y, base.y, "it starts at the warehouse's front");
    assert_eq!((zone.w, zone.h), (32.0, 16.0));
    // Every cell of it is open ground.
    for (cell, kind) in world.map.cells_in(Rect::new(zone.x + 1.0, zone.y + 1.0, zone.w - 2.0, zone.h - 2.0)) {
        assert!(!world.map.is_solid(cell), "{cell} is {kind}");
    }
    assert!(draw_list(&world).tagged(ZONE_TAG).count() > 0);
    // The start is just below it.
    assert!(!in_zone(&world));
}
