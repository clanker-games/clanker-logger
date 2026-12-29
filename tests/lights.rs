//! The night's lights (D80, D93): headlights ahead of the vehicle the logger
//! drives and no lantern while they drive it, and the cap: however many lights
//! fall on a pixel, it gets no more than `light_max` over the ambient, and a
//! light that crosses another's pool keeps its whole reach.

use crate::common;

use common::{B, draw_list, press, walk_to};
use engine::assets::Assets;
use engine::prelude::*;
use engine::{Cone, pixel_lights_at};
use logger::clock::{self, HEADLIGHT_TAG, LANTERN_TAG, STREET_LAMP_TAG};
use logger::decor::{self, Decor, Ground, LAMP_LIGHT_TAG};
use logger::workshop::Good;
use logger::{Facing, World};

const WAYS: [Facing; 4] = [Facing::Right, Facing::Down, Facing::Left, Facing::Up];

fn world_at(start: &str) -> World {
    common::world_at(start)
}

/// Midnight, or near it: the middle of the night.
fn night(world: &mut World) {
    let [_, night, dawn, _] = world.tuning.clock.bounds();
    world.clock.tick = (night + dawn) / 2;
}

/// The camera and the light layer of `world`'s frame alone, the camera first:
/// what lights a pixel, and nothing else to draw, so a pixel's lights are
/// quick to read.
fn light_layer(world: &World) -> DrawList {
    let mut layer = DrawList::new();
    for command in draw_list(world).commands() {
        let tag = command.tag;
        match command.op {
            Op::Camera { pos } => layer.camera(pos),
            Op::Lights { ambient, max: None, .. } => layer.lights(ambient),
            Op::Lights { ambient, max: Some(max), room: None } => layer.lights_max(ambient, max),
            Op::Lights { ambient, max: Some(max), room: Some(room) } => layer.lights_soft(ambient, max, room),
            Op::Light { center, radius, color, bands, dither, cone, .. } => {
                let light = layer.light(center, radius, color).bands(bands);
                let light = if dither { light.dither() } else { light };
                let light = match cone {
                    Some(Cone { direction, half_angle }) => light.cone(direction, half_angle),
                    None => light,
                };
                let tag = tag.expect("every light is tagged");
                light.tag(tag.kind, tag.id);
            }
            _ => {}
        }
    }
    layer
}

/// The snapped camera of `list`, its last.
fn camera(list: &DrawList) -> (i32, i32) {
    let pos = (list.commands().iter())
        .filter_map(|command| match command.op {
            Op::Camera { pos } => Some(pos),
            _ => None,
        })
        .find(|pos| *pos != Vec2::ZERO)
        .unwrap_or(Vec2::ZERO);
    ((pos.x + 0.5).floor() as i32, (pos.y + 0.5).floor() as i32)
}

fn assets() -> &'static Assets {
    Assets::cached(World::ASSETS).expect("the assets load")
}

/// What lights the world pixel `at` in `layer`: the factor, each channel, and
/// the tags of the lights that added to it. None off the canvas.
fn lit_at(layer: &DrawList, at: (i32, i32)) -> Option<([u32; 3], Vec<&'static str>)> {
    let (cx, cy) = camera(layer);
    let (x, y) = (at.0 - cx, at.1 - cy);
    let (w, h) = World::CANVAS_SIZE;
    if x < 0 || y < 0 || x >= w as i32 || y >= h as i32 {
        return None;
    }
    let traces = pixel_lights_at(layer, assets(), World::CANVAS_SIZE, Overlay::Off, x as u32, y as u32);
    let trace = traces.last()?;
    let tags = (trace.lights.iter())
        .filter(|reach| reach.added != [0; 3])
        .filter_map(|reach| reach.tag.map(|tag| tag.kind))
        .collect();
    Some((trace.factor, tags))
}

fn pixel(v: Vec2) -> (i32, i32) {
    (v.x.floor() as i32, v.y.floor() as i32)
}

/// Asserts that the headlights light ahead of their start the way `way`
/// faces and nothing behind it, and that no lantern is lit.
fn shines(world: &World, way: Facing, id: u32) {
    let (start, angle, at_id) = clock::headlights(world).expect("headlights while driving");
    assert_eq!((angle, at_id), (clock::angle(way), id));
    let list = draw_list(world);
    assert!(list.tagged(HEADLIGHT_TAG).count() >= 1, "the headlights are drawn facing {way:?}");
    assert_eq!(list.tagged(LANTERN_TAG).count(), 0, "no lantern at the wheel");
    let (dx, dy) = way.delta();
    let step = vec2(dx as f32, dy as f32);
    let layer = light_layer(world);
    for ahead in [8.0, 24.0, 40.0] {
        let (_, tags) = lit_at(&layer, pixel(start + step * ahead)).expect("ahead on screen");
        assert!(tags.contains(&HEADLIGHT_TAG), "lit {ahead} px ahead facing {way:?}: {tags:?}");
    }
    for behind in [6.0, 20.0] {
        if let Some((_, tags)) = lit_at(&layer, pixel(start - step * behind)) {
            assert!(!tags.contains(&HEADLIGHT_TAG), "unlit {behind} px behind facing {way:?}");
        }
    }
}

#[test]
fn the_trucks_headlights_shine_ahead_each_way_at_night_and_not_by_day() {
    let mut world = world_at("driving");
    assert!(draw_list(&world).tagged(HEADLIGHT_TAG).next().is_none(), "no headlights by day");
    night(&mut world);
    for way in WAYS {
        world.truck.as_mut().expect("the truck").facing = way;
        shines(&world, way, 0);
    }
}

#[test]
fn the_tractors_headlights_shine_ahead_each_way_at_night_and_not_by_day() {
    let mut world = world_at("tractor");
    assert!(draw_list(&world).tagged(HEADLIGHT_TAG).next().is_none(), "no headlights by day");
    night(&mut world);
    for way in WAYS {
        world.tractor.as_mut().expect("the tractor").facing = way;
        shines(&world, way, 1);
    }
}

#[test]
fn the_truck_driven_in_town_has_its_headlights_too() {
    let mut world = world_at("town_truck");
    night(&mut world);
    let way = world.truck.as_ref().and_then(|truck| truck.errand.as_ref()).expect("in town").facing;
    shines(&world, way, 0);
}

#[test]
fn the_lantern_is_off_at_the_wheel_and_back_on_getting_out() {
    for start in ["driving", "tractor"] {
        let mut world = world_at(start);
        night(&mut world);
        assert_eq!(draw_list(&world).tagged(LANTERN_TAG).count(), 0, "{start}: no lantern at the wheel");
        press(&mut world, B);
        assert!(!logger::truck::riding(&world), "{start}: out");
        let list = draw_list(&world);
        assert!(list.tagged(LANTERN_TAG).count() >= 1, "{start}: the lantern back on foot");
        assert_eq!(list.tagged(HEADLIGHT_TAG).count(), 0, "{start}: the headlights off with no one at the wheel");
    }
}

/// The logger standing a cell below the lamp post set down in `yard`, at
/// midnight.
fn under_the_lamp() -> (World, Vec2) {
    let mut world = world_at("yard");
    let lamp = (world.yard.placed.iter()).find(|decor| decor.good == Good::Lamp).expect("a lamp post in the yard").clone();
    let below = Cell::new(lamp.cell.col, lamp.cell.row + 1);
    walk_to(&mut world, below, &mut |_| {});
    night(&mut world);
    let (_, at) = decor::lamps(&world).into_iter().find(|(id, _)| *id == lamp.id).expect("lit");
    (world, at)
}

#[test]
fn under_a_lamp_post_no_pixel_is_lit_past_one_full_light() {
    let (world, lamp) = under_the_lamp();
    let tuning = &world.tuning.clock;
    let (ambient, max) = (tuning.night_ambient, tuning.light_max);
    let cap = [ambient.r, ambient.g, ambient.b].map(u32::from);
    let cap = [cap[0] + u32::from(max.r), cap[1] + u32::from(max.g), cap[2] + u32::from(max.b)];
    let layer = light_layer(&world);
    let lantern = world.player.feet() - vec2(0.0, clock::LANTERN_UP);
    let middle = (lamp + lantern) * 0.5;
    let (mut seen, mut both) = (0, 0);
    for y in (-48..=48).step_by(2) {
        for x in (-48..=48).step_by(2) {
            let at = (middle.x as i32 + x, middle.y as i32 + y);
            let Some((factor, tags)) = lit_at(&layer, at) else { continue };
            seen += 1;
            assert!((0..3).all(|c| factor[c] <= cap[c]), "{at:?} lit {factor:?} past the cap {cap:?} by {tags:?}");
            both += usize::from(tags.contains(&LANTERN_TAG) && tags.contains(&LAMP_LIGHT_TAG));
        }
    }
    assert!(seen > 1000, "the pixels round the lamp were read: {seen}");
    // The lamp lights its pool in full, and the lantern still lights the side
    // away from it.
    let (at_lamp, tags) = lit_at(&layer, pixel(lamp)).expect("the lamp on screen");
    assert_eq!(at_lamp[0], cap[0], "the lamp's middle full, at the cap's red: {tags:?}");
    let away = lantern + (lantern - lamp).normalized() * 24.0;
    let (_, tags) = lit_at(&layer, pixel(away)).expect("away on screen");
    assert!(tags.contains(&LANTERN_TAG), "the lantern lights the side away from the lamp: {tags:?}");
    assert!(both > 0, "the lantern still reaches into the lamp's pool where there is room");
}

#[test]
fn the_square_at_night_stays_under_the_cap_too() {
    let mut world = world_at("square");
    night(&mut world);
    let tuning = &world.tuning.clock;
    let (ambient, max) = (tuning.night_ambient, tuning.light_max);
    let cap = [u32::from(ambient.r) + u32::from(max.r), u32::from(ambient.g) + u32::from(max.g), u32::from(ambient.b) + u32::from(max.b)];
    assert!(draw_list(&world).tagged(STREET_LAMP_TAG).count() >= 4, "the square's lamps lit");
    let layer = light_layer(&world);
    let feet = world.player.feet();
    for y in (-56..=56).step_by(4) {
        for x in (-56..=56).step_by(4) {
            let at = (feet.x as i32 + x, feet.y as i32 + y);
            let Some((factor, tags)) = lit_at(&layer, at) else { continue };
            assert!((0..3).all(|c| factor[c] <= cap[c]), "{at:?} lit {factor:?} past the cap {cap:?} by {tags:?}");
        }
    }
}

/// The tractor at midnight facing up, driven, with a lamp post set down a
/// little ahead of it on each side and one beside it on each side, as a player
/// had them along a road: their pools reach into the beam.
fn tractor_between_lamps(lamps: bool) -> World {
    let mut world = world_at("tractor");
    night(&mut world);
    world.tractor.as_mut().expect("the tractor").facing = Facing::Up;
    if lamps {
        let middle = world.tractor.as_ref().expect("the tractor").middle();
        let here = world.map.cell_at(middle).expect("on the map");
        for (index, (dc, dr)) in [(-3_i32, -5_i32), (3, -5), (-3, 1), (3, 1)].into_iter().enumerate() {
            let cell = Cell::new((here.col as i32 + dc) as _, (here.row as i32 + dr) as _);
            let mut lamp = Decor { id: 900 + index as u32, good: Good::Lamp, cell, under: vec![], facing: logger::Facing::Down, open: false };
            lamp.under = vec![Ground::Grass; lamp.cells().len()];
            world.yard.placed.push(lamp);
        }
        assert_eq!(decor::lamps(&world).len(), 4 + decor::lamps(&tractor_between_lamps(false)).len());
    }
    world
}

/// The player's report: the tractor's beam cut short where lamp posts' pools
/// met it. Every pixel the headlights light alone they still light between the
/// lamps, and none of those is darker than with no lamps.
#[test]
fn the_headlights_keep_their_whole_beam_between_lamp_posts() {
    let alone = tractor_between_lamps(false);
    let between = tractor_between_lamps(true);
    let (start, _, _) = clock::headlights(&between).expect("headlights while driving");
    let (bare, lit) = (light_layer(&alone), light_layer(&between));
    let mut seen = 0;
    for y in -80..=0 {
        for x in -40..=40 {
            let at = (start.x as i32 + x, start.y as i32 + y);
            let Some((was, tags)) = lit_at(&bare, at) else { continue };
            if !tags.contains(&HEADLIGHT_TAG) {
                continue;
            }
            seen += 1;
            let (now, tags) = lit_at(&lit, at).expect("on screen");
            assert!(tags.contains(&HEADLIGHT_TAG), "{at:?} lost the beam between the lamps: {tags:?}");
            assert!((0..3).all(|c| now[c] >= was[c]), "{at:?} darker between the lamps: {now:?} from {was:?}");
        }
    }
    assert!(seen > 500, "the beam's pixels were read: {seen}");
    assert!(lit.tagged(LAMP_LIGHT_TAG).count() >= 4, "the lamps are lit");
}
