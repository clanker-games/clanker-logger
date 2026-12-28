//! The mill and the boom (D77): the river running west; the mill bought at
//! the sign in its yard and standing at once, its yard, the boom's landing
//! below the barn and the skid road to it cleared where the woods were, the
//! trees' ids kept; logs put into its zone by hand, from the sled, the truck,
//! the grapple and the trailer, as many as the river and the landing have
//! room for; each sliding down the chute into the river and floating west
//! along it, under the trestle and the bridge, to the boom, where it is
//! hauled onto the landing, or waits for room; sleep landing them all; and
//! the mill and its logs kept in a save.

use crate::common;

use common::{A, SHIFT, held, press, world_at};
use engine::prelude::*;
use logger::hud::{hints, line};
use logger::mill::{self, Float};
use logger::{Event, Facing, Item, Piece, World, boom, save};

/// The hint bar as one line.
fn bar(world: &World) -> String {
    line(&hints(world))
}

/// Whether the frame draws anything tagged `kind`.
fn drawn(world: &World, kind: &str) -> bool {
    let list = common::draw_list(world);
    list.commands().iter().any(|c| c.tag.is_some_and(|tag| tag.kind == kind))
}

/// `start` with the mill bought and standing.
fn with_mill(start: &str) -> World {
    let mut world = world_at(start);
    world.bought.push(Item::Mill);
    mill::build(&mut world);
    world
}

/// `world` driven by a vehicle put down in the mill's zone, facing down, a
/// step later, the logger seated in it.
fn park_in_zone(world: &mut World) {
    let zone = mill::zone(&world.map).center();
    let at = (zone.x as i32, zone.y as i32);
    let in_truck = logger::truck::driving(world);
    if let Some(truck) = world.truck.as_mut().filter(|_| in_truck) {
        (truck.at, truck.facing) = (at, Facing::Down);
    } else if let Some(tractor) = world.tractor.as_mut() {
        (tractor.at, tractor.facing) = (at, Facing::Down);
    }
    held(world, Input::NONE, 1);
}

/// A piece like `like` with the id `id`.
fn like(like: &Piece, id: u32) -> Piece {
    Piece { id, ..like.clone() }
}

#[test]
fn the_mill_is_bought_at_its_sign_and_stands_at_once() {
    let mut world = world_at("mill");
    world.check_invariants().unwrap();
    assert!(!mill::owned(&world));
    assert_eq!(bar(&world), "Z buy mill $1500");
    assert!(drawn(&world, mill::SIGN_TAG));
    assert!(!drawn(&world, mill::MILL_TAG));
    let events = common::no_calls(press(&mut world, A));
    assert_eq!(events, [Event::Bought { item: Item::Mill, price: 1500, money: 0 }]);
    assert!(mill::owned(&world));
    world.check_invariants().unwrap();
    for cell in mill::cells(&world.map, mill::HOUSE) {
        assert!(world.map.is_solid(cell), "{cell:?}");
    }
    assert!(!drawn(&world, mill::SIGN_TAG));
    for kind in [mill::MILL_TAG, mill::MILL_SHADOW_TAG, mill::ZONE_TAG, mill::CHUTE_TAG] {
        assert!(drawn(&world, kind), "{kind}");
    }
    // The chute runs from the zone's foot to the river's edge.
    let (zone, chute) = (mill::zone(&world.map), mill::rect(&world.map, mill::CHUTE));
    assert_eq!(chute.y, zone.bottom());
    let below = world.map.cell_at(vec2(chute.center().x, chute.bottom() + 4.0)).unwrap();
    assert_eq!(world.map.kind(below), Some("water"));

    // Short of the money it is refused.
    let mut world = world_at("mill");
    world.money = 1000;
    assert_eq!(bar(&world), "mill: short $500");
    let events = common::no_calls(press(&mut world, A));
    assert_eq!(events, [Event::PurchaseRefused { item: Item::Mill, price: 1500, money: 1000 }]);
    assert!(!mill::owned(&world));
}

#[test]
fn buying_the_mill_clears_its_yard_and_the_boom_s_landing_and_road() {
    let world = world_at("mill");
    let mut cleared = mill::cells(&world.map, mill::YARD);
    cleared.extend(boom::part(&world, boom::ROAD));
    cleared.extend(boom::cells(&world));
    let trees = world.trees.iter().filter(|tree| cleared.contains(&tree.trunk)).count();
    assert!(trees > 20, "the woods stand there till then: {trees}");
    let ids: Vec<u32> = world.trees.iter().filter(|tree| !cleared.contains(&tree.trunk)).map(|tree| tree.id).collect();
    let mut world = world;
    press(&mut world, A);
    assert!(mill::owned(&world));
    let left: Vec<u32> = world.trees.iter().map(|tree| tree.id).collect();
    assert_eq!(left, ids, "the rest keep their ids");
    // The road and the landing are dirt, the water at the landing's foot
    // still water, and nothing on them is solid.
    for &cell in &cleared {
        let kind = world.map.kind(cell).unwrap();
        assert!(["dirt", "water", "building"].contains(&kind), "{cell:?} {kind}");
    }
    let road = boom::part(&world, boom::ROAD);
    assert!(road.iter().all(|&cell| !world.map.is_solid(cell)), "the road is open");
    // The road runs from the yard to the landing, below the barn.
    let top = world.map.cell_at(vec2(world.map.cell_rect(road[0]).x, world.map.cell_rect(road[0]).y - 4.0)).unwrap();
    assert_eq!(world.map.kind(top), Some("dirt"), "the road starts at the yard");
    let landing = boom::rect(&world);
    assert_eq!(world.map.cell_rect(*road.last().unwrap()).bottom(), landing.y);
    let barn = logger::barn::lot(&world);
    assert!(landing.x < barn.x && landing.right() > barn.right(), "the landing lies below the barn");
    assert!(drawn(&world, boom::LANDING_TAG) && drawn(&world, boom::BOOM_TAG));
    // The logger walks from the yard down the road onto the landing.
    let mut walker = world.clone();
    walker.player = logger::Player::standing_at((road[0].col as i32 * 8 + 4, road[0].row as i32 * 8 - 4));
    let to = walker.map.cell_at(landing.center()).unwrap();
    common::walk_to(&mut walker, to, &mut |_| {});
    assert!(boom::on_landing(&walker));
    // A save keeps it all cleared.
    let loaded = World::load(1, common::tuning_at("clearing"), &Save::of(&save::kept(&world))).unwrap();
    loaded.check_invariants().unwrap();
    assert!(loaded.trees.iter().all(|tree| !cleared.contains(&tree.trunk)));
    assert_eq!(loaded.map.kind(road[0]), Some("dirt"));
}

#[test]
fn the_sign_stands_in_the_open_at_the_landing_and_the_map_marks_the_mill() {
    let mut world = world_at("mill");
    let foot = mill::sign(&world.map).unwrap();
    // On the landing's dirt, where the hill road ends, with no crown over it
    // nor over the logger reading it (D78).
    let cell = world.map.cell_at(foot - vec2(0.0, 1.0)).unwrap();
    assert_eq!(world.map.kind(cell), Some("dirt"), "{cell:?}");
    let landing = mill::site(&world.map).unwrap();
    assert!(cell.col.abs_diff(landing.col) <= 4 && cell.row.abs_diff(landing.row) <= 4, "{cell:?} by {landing:?}");
    let head = world.player.feet() - vec2(0.0, 12.0);
    for tree in &world.trees {
        for dx in -6..=6 {
            for dy in 1..=10 {
                let point = foot + vec2(dx as f32, -dy as f32);
                assert!(!logger::trees::hides(&world.map, tree, point), "tree {} hides the sign at {point:?}", tree.id);
            }
        }
        assert!(!logger::trees::hides(&world.map, tree, head), "tree {} hides the logger", tree.id);
    }
    // The map screen marks it, labeled, at the sign and then at the mill.
    use logger::overview::{self, Mark};
    assert_eq!(overview::mill_at(&world), Some(foot));
    press(&mut world, A);
    assert!(mill::owned(&world));
    assert_eq!(overview::mill_at(&world), Some(mill::rect(&world.map, mill::HOUSE).center()));
    press(&mut world, Input { start: true, ..Input::NONE });
    let list = common::draw_list(&world);
    assert!(list.tagged(logger::hud::HUD_TAG).any(|c| c.tag.is_some_and(|tag| tag.id == Mark::Mill.id())));
    assert!(list.commands().iter().any(|c| format!("{c:?}").contains("\"Mill\"")), "labeled");
}

#[test]
fn the_south_bank_has_no_zone_and_keeps_its_woods() {
    // Maple stacked across the river never goes in there (D83): the south
    // bank, straight across from the chute, keeps its trees and takes no log.
    let world = world_at("carrying");
    let site = mill::site(&world.map).unwrap();
    let across: Vec<Cell> = (25..33)
        .flat_map(|dr| (6..22).map(move |dc| Cell::new((site.col as i32 + dc) as u32, (site.row as i32 + dr) as u32)))
        .collect();
    let standing = |world: &World| world.trees.iter().filter(|tree| across.contains(&tree.trunk)).count();
    let trees = standing(&world);
    assert!(trees > 0, "the south bank is wooded");
    let mut world = with_mill("carrying");
    assert_eq!(standing(&world), trees, "none cleared");
    let chute = mill::chute(&world.map);
    let below = world.map.cell_at(vec2(chute.center().x, chute.bottom() + 12.0)).unwrap();
    assert_eq!(world.map.kind(below), Some("water"), "the river between");
    let open = across.iter().copied().find(|&cell| !world.map.is_solid(cell)).expect("open ground");
    let foot = world.map.cell_rect(open).center();
    world.player = logger::Player::standing_at((foot.x as i32, foot.y as i32));
    assert!(!mill::in_zone(&world));
    let events = common::no_calls(press(&mut world, A));
    assert!(!events.iter().any(|event| matches!(event, Event::MillLoaded { .. })), "{events:?}");
    assert_eq!(mill::river(&world), 0);
}

#[test]
fn the_river_runs_west_from_the_mill_past_the_ford_the_bridge_and_the_trestle_to_the_boom() {
    let world = with_mill("clearing");
    let map = &world.map;
    let course = mill::course(map);
    let (mouth, stop) = (mill::mouth(map), boom::stop_x(&world));
    assert!(mouth > stop + 1500.0, "the mill is far east of the boom: {mouth} {stop}");
    let mut kinds = std::collections::BTreeSet::new();
    let mut x = mouth;
    let mut last = mill::y_at(map, &course, x);
    while x > stop {
        let y = mill::y_at(map, &course, x);
        assert!((y - last).abs() < 1.0, "the course jumps at {x}: {last} to {y}");
        let cell = map.cell_at(vec2(x, y)).unwrap();
        assert!(mill::wet(map, cell), "the course leaves the river at {cell:?}");
        kinds.insert(map.kind(cell).unwrap().to_string());
        (last, x) = (y, x - 1.0);
    }
    // Under the broken bridge's gap, which its repair decks over.
    for kind in ["water", "ford", "bridge_gap", "trestle"] {
        assert!(kinds.contains(kind), "the logs never pass the {kind}: {kinds:?}");
    }
}

#[test]
fn a_piece_carried_into_the_zone_slides_down_the_chute_and_floats_to_the_landing() {
    let mut world = world_at("mill_built");
    world.tuning.mill.drift = 120.0;
    world.check_invariants().unwrap();
    assert!(mill::in_zone(&world));
    assert_eq!(bar(&world), "Z into river  X put down");
    let id = world.carry.as_ref().unwrap().id;
    let events = common::no_calls(press(&mut world, A));
    assert!(events.contains(&Event::MillLoaded { piece: id, river: 1 }), "{events:?}");
    assert!(events.contains(&Event::Launched { piece: id }), "{events:?}");
    assert!(world.carry.is_none());
    assert!(world.stock.is_empty());
    assert_eq!(bar(&world), "river 1/32");
    // It floats west, a little each step, never leaving the river, until it
    // is hauled out at the boom.
    let course = mill::course(&world.map);
    let mut last = f32::MAX;
    let mut landed = None;
    for step in 0..4000 {
        let events = held(&mut world, Input::NONE, 1);
        if let Some(event) = events.iter().find(|event| matches!(event, Event::Landed { .. })) {
            landed = Some((step, event.clone()));
            break;
        }
        let float = &world.mill.as_ref().unwrap().afloat[0];
        assert!(float.x < last, "it floats west: {} then {}", last, float.x);
        let middle = float.x + mill::length(&float.piece) / 2.0;
        let cell = world.map.cell_at(vec2(middle, mill::y_at(&world.map, &course, middle))).unwrap();
        assert!(mill::wet(&world.map, cell), "afloat over {cell:?}");
        last = float.x;
    }
    let (steps, event) = landed.expect("it reaches the boom");
    assert_eq!(event, Event::Landed { pieces: 1, landing: 1 });
    let seconds = (mill::mouth(&world.map) - boom::stop_x(&world)) / 120.0;
    assert!((steps as f32 / 60.0 - seconds).abs() < 1.0, "{steps} steps for {seconds} s");
    // It lies on the landing, along the water, at the boom's end.
    let trunk = world.trunks.iter().find(|trunk| trunk.id == id).expect("on the landing");
    assert_eq!(trunk.toward, Facing::Right);
    let landing = boom::rect(&world);
    let at = trunk.rect(&world.map);
    assert!(landing.contains(at.center()));
    assert!(at.bottom() > landing.bottom() - 40.0, "near the water: {at:?} {landing:?}");
    assert!(world.mill.as_ref().unwrap().afloat.is_empty());
    world.check_invariants().unwrap();
}

#[test]
fn the_sled_the_truck_the_grapple_and_the_trailer_put_logs_into_the_river() {
    // The sled's whole trunk, led into the zone.
    let mut world = with_mill("hauling");
    let zone = mill::zone(&world.map).center();
    world.player = logger::Player::standing_at((zone.x as i32, zone.y as i32));
    assert_eq!(bar(&world), "Z into river");
    let id = world.cow.as_ref().and_then(|cow| cow.load.as_ref()).unwrap().id;
    let events = common::no_calls(press(&mut world, A));
    assert!(events.contains(&Event::MillLoaded { piece: id, river: 1 }), "{events:?}");
    assert!(world.cow.as_ref().unwrap().load.is_none());

    // The truck's pieces, driven into the zone.
    let mut world = with_mill("truck_loaded");
    park_in_zone(&mut world);
    assert!(bar(&world).starts_with("Z into river 4"), "{}", bar(&world));
    let first = world.truck.as_ref().unwrap().load[0].id;
    let events = common::no_calls(press(&mut world, A));
    assert!(events.contains(&Event::MillLoaded { piece: first, river: 4 }), "{events:?}");
    assert!(world.truck.as_ref().unwrap().load.is_empty());
    // They slide in one at a time, each once the one before is clear.
    assert_eq!(world.mill.as_ref().unwrap().afloat.len(), 1);
    held(&mut world, Input::NONE, 600);
    let afloat = &world.mill.as_ref().unwrap().afloat;
    assert_eq!(afloat.len(), 4);
    for pair in afloat.windows(2) {
        assert!(pair[1].x >= pair[0].x + mill::length(&pair[0].piece) + mill::GAP - 0.01);
    }

    // The grapple's log, a whole trunk, carried into the zone.
    let mut world = with_mill("grapple");
    press(&mut world, A);
    let id = logger::grapple::held(&world).expect("the grapple holds the trunk").id;
    park_in_zone(&mut world);
    assert!(bar(&world).starts_with("Z into river"), "{}", bar(&world));
    let events = common::no_calls(press(&mut world, A));
    assert!(events.contains(&Event::MillLoaded { piece: id, river: 1 }), "{events:?}");
    assert!(logger::grapple::held(&world).is_none());

    // The trailer's logs, towed into the zone, as many as there is room for.
    let mut world = with_mill("trailer");
    world.tuning.mill.landing = 2;
    let pieces: Vec<Piece> = world_at("pieces").trunks.iter().map(Piece::of).take(3).collect();
    logger::trailer::hitch(&mut world, pieces.clone());
    park_in_zone(&mut world);
    assert!(logger::trailer::at_mill(&world));
    assert!(bar(&world).starts_with("Shift into river 2"), "{}", bar(&world));
    let events = common::no_calls(press(&mut world, SHIFT));
    assert!(events.contains(&Event::MillLoaded { piece: pieces[0].id, river: 2 }), "{events:?}");
    assert_eq!(world.trailer.as_ref().unwrap().load, pieces[2..]);
    // The river and the landing full, it is refused.
    assert!(bar(&world).starts_with("river full"), "{}", bar(&world));
    let events = common::no_calls(press(&mut world, SHIFT));
    assert_eq!(events, [Event::MillFull { piece: pieces[2].id }]);
}

#[test]
fn the_mill_takes_no_more_than_the_landing_has_room_for() {
    let mut world = world_at("mill_built");
    let piece = world.carry.clone().unwrap();
    // Logs on the landing count, and those afloat.
    let spots = boom::spots(&world, &(0..31).map(|id| like(&piece, 80_000 + id)).collect::<Vec<_>>());
    assert_eq!(spots.len(), 31, "the landing holds 31 short pieces besides");
    world.trunks.extend(spots);
    assert_eq!(mill::room(&world), 1);
    let events = common::no_calls(press(&mut world, A));
    assert!(events.contains(&Event::MillLoaded { piece: piece.id, river: 1 }), "{events:?}");
    assert_eq!(mill::room(&world), 0);
    world.carry = Some(like(&piece, 90_000));
    assert_eq!(bar(&world), "river full  X put down");
    let events = common::no_calls(press(&mut world, A));
    assert_eq!(events, [Event::MillFull { piece: 90_000 }]);
    assert!(world.carry.is_some());
}

#[test]
fn a_log_with_no_room_on_the_landing_waits_at_the_boom_and_lands_once_there_is() {
    let mut world = world_at("afloat");
    world.tuning.mill.landing = 1;
    let piece = world.mill.as_ref().unwrap().afloat[0].piece.clone();
    let mut filler = boom::spots(&world, &[like(&piece, 70_000)]);
    world.trunks.append(&mut filler);
    assert!(drawn(&world, mill::AFLOAT_TAG));
    held(&mut world, Input::NONE, 1200);
    // The first waits at the boom, the rest behind it, none landing.
    let afloat = world.mill.as_ref().unwrap().afloat.clone();
    assert_eq!(afloat.len(), 4);
    assert_eq!(afloat[0].x, boom::stop_x(&world));
    assert!((afloat[1].x - (afloat[0].x + mill::length(&afloat[0].piece) + mill::GAP)).abs() < 0.01);
    // The landing's log taken away, the first lands.
    world.trunks.retain(|trunk| trunk.id != 70_000);
    let events = held(&mut world, Input::NONE, 2);
    assert!(events.contains(&Event::Landed { pieces: 1, landing: 1 }), "{events:?}");
    assert_eq!(world.mill.as_ref().unwrap().afloat.len(), 3);
    world.check_invariants().unwrap();
}

#[test]
fn the_logs_afloat_are_drawn_on_the_water_and_hidden_under_the_trestle() {
    let mut world = with_mill("clearing");
    let piece = world_at("carrying").carry.unwrap();
    let course = mill::course(&world.map);
    let trestle = logger::rail::track(&world.map).center().x;
    let float = |x: f32| Float { piece: piece.clone(), x: x - mill::length(&piece) / 2.0 };
    world.mill.as_mut().unwrap().afloat = vec![float(trestle)];
    world.player = logger::Player::standing_at((trestle as i32, mill::y_at(&world.map, &course, trestle) as i32 - 40));
    held(&mut world, Input::NONE, 1);
    world.tuning.mill.drift = 0.0;
    world.mill.as_mut().unwrap().afloat = vec![float(trestle)];
    assert!(!drawn(&world, mill::AFLOAT_TAG), "under the trestle");
    world.mill.as_mut().unwrap().afloat = vec![float(trestle - 40.0)];
    assert!(drawn(&world, mill::AFLOAT_TAG), "west of the trestle");
}

#[test]
fn a_log_afloat_passes_under_the_bridge_and_the_trestle_never_over_them() {
    let mut world = with_mill("clearing");
    world.bought.push(Item::Bridge);
    logger::river::repair(&mut world);
    world.tuning.mill.drift = 0.0;
    let course = mill::course(&world.map);
    let trunk = |crown: bool| Piece {
        id: 9_000,
        species: logger::Species::Pine,
        tree: 0,
        half_meters: 22,
        crown,
    };
    let bridge = logger::river::cells_of(&world.map, logger::river::BRIDGE_KIND);
    let bridge_x = bridge.iter().map(|cell| world.map.cell_rect(*cell).x).fold(f32::MAX, f32::min);
    let trestle = logger::rail::track(&world.map).x;
    for deck in [bridge_x, trestle] {
        // The 11 m log's middle off the deck, half of it under it: each edge,
        // whole and with its crown.
        for (x, crown) in [(deck - 30.0, false), (deck - 30.0, true), (deck - 14.0, true), (deck - 14.0, false)] {
            let mut world = world.clone();
            world.player = logger::Player::standing_at((deck as i32, mill::y_at(&world.map, &course, deck) as i32 - 40));
            held(&mut world, Input::NONE, 1);
            world.mill.as_mut().unwrap().afloat = vec![Float { piece: trunk(crown), x }];
            let with = render(&world, Overlay::Off);
            world.mill.as_mut().unwrap().afloat.clear();
            let without = render(&world, Overlay::Off);
            let mut shown = 0;
            for py in 0..180 {
                for px in 0..320 {
                    if with.pixel(px, py) == without.pixel(px, py) {
                        continue;
                    }
                    shown += 1;
                    let at = vec2(px as f32 + 0.5, py as f32 + 0.5) + world.camera;
                    assert!(!mill::decked(&world.map, at), "the log at {x} (crown {crown}) drawn over the deck at {at:?}");
                }
            }
            assert!(shown > 20, "the log at {x} shows off the deck: {shown} pixels");
        }
    }
}

#[test]
fn sleep_lands_the_river_s_logs_and_a_save_keeps_the_rest_at_the_boom() {
    let mut world = with_mill("truck_loaded");
    park_in_zone(&mut world);
    press(&mut world, A);
    assert_eq!(mill::river(&world), 4);
    let mut events = Vec::new();
    logger::clock::morning(&mut world, true, &mut events);
    assert!(events.contains(&Event::Landed { pieces: 4, landing: 4 }), "{events:?}");
    assert_eq!(mill::river(&world), 0);
    assert_eq!(boom::logs(&world), 4);
    world.check_invariants().unwrap();
    // With no room left, the rest wait at the boom; a save keeps them there.
    let mut world = with_mill("truck_loaded");
    park_in_zone(&mut world);
    press(&mut world, A);
    world.tuning.mill.landing = 1;
    let mut events = Vec::new();
    logger::clock::morning(&mut world, true, &mut events);
    assert!(events.contains(&Event::Landed { pieces: 1, landing: 1 }), "{events:?}");
    assert_eq!(mill::river(&world), 3);
    let waiting: Vec<Piece> = mill::all(&world);
    assert_eq!(world.mill.as_ref().unwrap().afloat[0].x, boom::stop_x(&world));
    let loaded = World::load(1, common::tuning_at("clearing"), &Save::of(&save::kept(&world))).unwrap();
    loaded.check_invariants().unwrap();
    assert!(mill::owned(&loaded));
    assert_eq!(mill::all(&loaded), waiting);
    assert_eq!(loaded.mill.as_ref().unwrap().afloat[0].x, boom::stop_x(&loaded));
    for cell in mill::cells(&loaded.map, mill::HOUSE) {
        assert!(loaded.map.is_solid(cell), "{cell:?}");
    }
    // A save without the mill loads without it.
    let bare = World::load(1, common::tuning_at("clearing"), &Save::of(&save::kept(&world_at("clearing")))).unwrap();
    assert!(bare.mill.is_none());
}

#[test]
fn the_landing_says_what_lies_on_it_and_what_is_afloat() {
    let world = world_at("afloat");
    assert!(boom::on_landing(&world));
    assert_eq!(bar(&world), "landing 0/32  afloat 4");
}
