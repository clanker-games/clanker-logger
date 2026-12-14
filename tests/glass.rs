//! The binoculars (D101): sold at the hardware store, `b` held raising them
//! after a moment and only from a fresh press, the view starting ahead the
//! way the logger faces while they stand, the arrows panning it any way as
//! far as its reach and turning the logger, the lenses bringing the world
//! nearer, let go and the view back, never in town, at a wheel, on a seat or with full hands,
//! their dark surround drawn over the world, and a wary animal past the
//! view's edge watched through them into the book.

mod common;

use common::{A, B, DOWN, LEFT, RIGHT, UP, draw_list, held, hold, index_of, tuning_at, world_at};
use engine::prelude::*;
use logger::animals::{self, Doing, Kind};
use logger::book::{self, Entry};
use logger::glass::{self, GLASS_TAG, LENSES};
use logger::hud::{self, HUD_TAG};
use logger::shop::for_sale;
use logger::{Event, Facing, Item, Store, World};

fn bar(world: &World) -> String {
    hud::line(&hud::hints(world))
}

fn raise(world: &World) -> u32 {
    (world.tuning.book.glass_raise * 60.0).round() as u32
}

/// `a` with `b`: two buttons held.
fn both(a: Input, b: Input) -> Input {
    Input { left: a.left || b.left, right: a.right || b.right, up: a.up || b.up, down: a.down || b.down, a: a.a || b.a, b: a.b || b.b, ..Input::NONE }
}

#[test]
fn the_hardware_store_sells_them_and_without_them_b_raises_nothing() {
    let town = world_at("town");
    assert!(for_sale(&town, Store::Hardware).contains(&Item::Binoculars));
    let mut world = world_at("clearing");
    let camera = world.camera;
    hold(&mut world, B, 60);
    assert!(world.glass.is_none() && !glass::up(&world));
    assert_eq!(world.camera, camera);
}

#[test]
fn b_held_raises_them_and_the_arrows_pan_the_view_any_way_while_the_logger_stands() {
    let mut world = world_at("glass");
    world.player.facing = Facing::Right;
    hold(&mut world, Input::NONE, 1);
    let (feet, camera) = (world.player.feet(), world.camera);
    let steps = raise(&world);
    let book = world.tuning.book.clone();
    // Not at once; up, the view starts its lead ahead the way faced.
    hold(&mut world, B, steps - 1);
    assert!(!glass::up(&world) && world.camera == camera);
    hold(&mut world, B, 1);
    assert!(glass::up(&world));
    assert_eq!(bar(&world), "binoculars  arrows look round");
    assert_eq!(world.camera, camera + vec2(book.glass_lead, 0.0));
    // With no arrow held it stays.
    hold(&mut world, B, 30);
    assert_eq!(world.camera, camera + vec2(book.glass_lead, 0.0));
    assert_eq!(world.player.feet(), feet);
    // An arrow pans it a little a step, not in a jump, as far as the reach.
    hold(&mut world, both(B, RIGHT), 4);
    let moved = world.camera.x - camera.x - book.glass_lead;
    assert!((moved - 4.0 * book.glass_pan).abs() < 1.0, "panned {moved}");
    let [across, down] = book.glass_reach;
    hold(&mut world, both(B, RIGHT), (across / book.glass_pan) as u32 + 10);
    assert_eq!(world.camera, camera + vec2(across, 0.0));
    // Two arrows pan on a diagonal, the logger turned to its longer way.
    let at = world.camera;
    hold(&mut world, both(B, both(LEFT, DOWN)), 20);
    assert!(world.camera.x < at.x && world.camera.y > at.y, "{:?} from {at:?}", world.camera);
    let step = book.glass_pan / 2f32.sqrt();
    assert!((at.x - world.camera.x - 20.0 * step).abs() < 1.0 && (world.camera.y - at.y - 20.0 * step).abs() < 1.0);
    assert_eq!(world.player.facing, Facing::Right, "still more right than down");
    // The camera stops at the map's edge; the pan, at its reach.
    hold(&mut world, both(B, both(LEFT, DOWN)), 400);
    assert_eq!(glass::offset(&world), vec2(-across, down));
    assert_eq!(world.player.facing, Facing::Left);
    // Back to the middle across, more down than across: facing down; then up.
    hold(&mut world, both(B, RIGHT), (across / book.glass_pan).round() as u32);
    assert_eq!(glass::offset(&world), vec2(0.0, down));
    assert_eq!(world.player.facing, Facing::Down);
    hold(&mut world, both(B, UP), 400);
    assert_eq!(world.player.facing, Facing::Up);
    assert_eq!(world.player.feet(), feet);
    // Let go, they are down and the view is back on the logger.
    hold(&mut world, Input::NONE, 1);
    assert!(world.glass.is_none() && !glass::up(&world));
    assert_eq!(world.camera, camera);
    assert_eq!(bar(&world), "");
}

#[test]
fn the_lenses_bring_the_world_nearer() {
    let mut world = world_at("glass");
    let steps = raise(&world);
    hold(&mut world, B, steps);
    let list = draw_list(&world);
    let zoom = world.tuning.book.glass_zoom;
    let ring = (list.commands().iter())
        .filter(|command| command.tag.is_some_and(|tag| tag.kind == GLASS_TAG))
        .find_map(|command| match &command.op {
            Op::EndLayer { effects } => effects.iter().find_map(|effect| match effect {
                Effect::Displace(Displace::Ring { center, radius, width, amplitude }) => Some((*center, *radius, *width, *amplitude)),
                _ => None,
            }),
            _ => None,
        })
        .expect("a ring displacement over the lenses");
    let (center, radius, width, amplitude) = ring;
    assert_eq!(center, glass::MIDDLE);
    // Inside the ring each pixel reads from its distance over the zoom.
    assert_eq!(width, radius);
    assert!((amplitude / radius - (1.0 - 1.0 / zoom)).abs() < 1e-4);
    assert!(radius >= LENSES[1].x - glass::MIDDLE.x, "the lenses' middles are magnified evenly");
    assert!(amplitude <= engine::MAX_DISPLACE);
    // What counts as in view is what the lenses show: smaller than the screen.
    let sight = book::sight(&world);
    assert!(sight.w < 320.0 / zoom && sight.h <= 180.0 / zoom, "{sight:?}");
    // Down, none.
    hold(&mut world, Input::NONE, 1);
    let list = draw_list(&world);
    assert!(!list.commands().iter().any(|command| command.tag.is_some_and(|tag| tag.kind == GLASS_TAG)));
}

#[test]
fn a_tap_of_b_or_a_b_held_with_a_raises_nothing() {
    let mut world = world_at("glass");
    let steps = raise(&world);
    hold(&mut world, B, steps - 2);
    hold(&mut world, Input::NONE, 1);
    assert!(world.glass.is_none());
    hold(&mut world, both(A, B), 4 * steps);
    assert!(!glass::up(&world));
    // A `b` still held from something else begins nothing: a fresh press does.
    let mut world = world_at("glass");
    world.prev_input = B;
    hold(&mut world, B, 4 * steps);
    assert!(!glass::up(&world));
    hold(&mut world, Input::NONE, 1);
    hold(&mut world, B, steps);
    assert!(glass::up(&world));
}

#[test]
fn they_stay_down_in_town_at_a_wheel_on_a_seat_and_with_full_hands() {
    let with = |start: &str| {
        let mut tuning = tuning_at(start);
        tuning.start = start.to_string();
        let mut world = World::new(1, tuning);
        world.bought.push(Item::Binoculars);
        world
    };
    for start in ["town", "driving", "watching", "carrying", "fishing", "menu"] {
        let mut world = with(start);
        if start == "fishing" {
            hold(&mut world, A, 1);
            hold(&mut world, Input::NONE, 1);
            assert!(world.fishing.is_some());
        }
        assert!(!glass::can(&world), "{start}");
        hold(&mut world, B, 60);
        assert!(!glass::up(&world), "{start}");
        world.check_invariants().expect("sound");
    }
    // An armful set down with `b` held on raises nothing either.
    let mut world = with("decorating");
    hold(&mut world, B, 60);
    assert!(world.arms.is_none(), "the bench is set down");
    assert!(!glass::up(&world));
}

#[test]
fn their_dark_surround_is_drawn_over_the_world_and_under_the_hint_bar() {
    let mut world = world_at("glass");
    assert!(!draw_list(&world).commands().iter().any(|c| c.tag.is_some_and(|tag| tag.kind == GLASS_TAG)));
    let steps = raise(&world);
    hold(&mut world, B, steps);
    let list = draw_list(&world);
    let commands = list.commands();
    let first = index_of(&list, GLASS_TAG, 0);
    let bar = index_of(&list, HUD_TAG, 0);
    let player = index_of(&list, logger::player::PLAYER_TAG, 0);
    assert!(player < first && first < bar);
    let dark: Vec<Rect> = (commands.iter())
        .filter(|command| command.tag.is_some_and(|tag| tag.kind == GLASS_TAG))
        .filter_map(|command| match command.op {
            Op::Rect { rect, .. } => Some(rect),
            _ => None,
        })
        .collect();
    let covered = |at: Vec2| dark.iter().any(|rect| rect.contains(at));
    // The corners are dark, each lens clear, and the two lenses meet.
    for corner in [vec2(1.0, 1.0), vec2(318.0, 1.0), vec2(1.0, 160.0), vec2(318.0, 160.0), vec2(160.0, 2.0)] {
        assert!(covered(corner), "{corner:?}");
    }
    for lens in LENSES {
        assert!(!covered(lens) && !covered(lens + vec2(60.0, 0.0)) && !covered(lens + vec2(0.0, 60.0)), "{lens:?}");
    }
    assert!(!covered(vec2(160.0, 82.0)), "the lenses meet in the middle");
}

#[test]
fn a_wary_animal_past_the_views_edge_is_watched_through_them() {
    let mut tuning = tuning_at("glass");
    for kind in Kind::ALL {
        let kind = tuning.animals.of_mut(kind);
        kind.day = 0;
        kind.night = 0;
    }
    let mut world = World::new(1, tuning);
    for kind in Kind::ALL {
        world.tuning.animals.of_mut(kind).day = 99;
    }
    world.tuning.animals.arrive_every = u32::MAX;
    world.player.facing = Facing::Right;
    // A moose well past the view's east edge, and past how shy it is.
    let feet = world.player.feet();
    let at = animals::room_near(&world.map, Kind::Moose, feet + vec2(230.0, 0.0)).expect("room for a moose");
    let id = animals::add(&mut world, Kind::Moose, at);
    world.wildlife.animals.iter_mut().find(|animal| animal.id == id).expect("added").doing = Doing::Idle { left: 36_000 };
    hold(&mut world, Input::NONE, 1);
    assert!(at.distance(feet) > world.tuning.animals.moose.shy);
    assert!(!book::sight(&world).contains(at), "out of view");
    // Standing there finds nothing.
    let events = held(&mut world, Input::NONE, 300);
    assert!(!events.iter().any(|event| matches!(event, Event::Discovered { .. })));
    // Through the binoculars, panned east to it, it is in view and goes in
    // the book.
    let book = world.tuning.book.clone();
    let pan = ((230.0 - book.glass_lead) / book.glass_pan).ceil() as u32;
    let steps = raise(&world);
    let mut events = held(&mut world, B, steps);
    events.extend(held(&mut world, both(B, RIGHT), pan + 30 + (book.watch * 60.0) as u32));
    assert!(glass::up(&world) && book::watching(&world));
    assert!(book::sight(&world).contains(at));
    assert!(events.contains(&Event::Discovered { entry: Entry::Animal(Kind::Moose) }), "{events:?}");
    assert!(!events.iter().any(|event| matches!(event, Event::Startled { .. })), "it never knew");
    assert_eq!(world.player.feet(), feet);
}
