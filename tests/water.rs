//! The water's glints (D51): they show on the river and the pond and keep off
//! the banks, come and go in under a second, drift west on the river (D77) and
//! stay put on the pond, run on with the clock from day to day, are drawn flat
//! under every shadow, and show on the town's pond too. The river's swells ride west
//! and rise and fall with the wave, and splashes break where it meets the ford,
//! the bridge and the trestle; the pond has neither (D65).

use crate::common;

use std::collections::BTreeMap;

use common::{draw_list, world_at};
use engine::prelude::*;
use logger::camera::view;
use logger::water::{
    BEAT, CROSSINGS, GLINT_TAG, Glint, LIFT_PERIOD, SPLASH, SPLASH_BEAT, SPLASH_TAG, SWELL_BEAT, SWELL_LENGTHS,
    SWELL_TAG, Swell, WIDTHS, glints, lifted, on_river, open, splashes, swells, time,
};

/// The glints of `map` in `view` at each step from `from` for `steps` steps.
fn over(map: &Map, view: Rect, from: u64, steps: u64) -> Vec<Vec<Glint>> {
    (from..from + steps).map(|t| glints(map, view, t)).collect()
}

/// The box round the homestead's pond, in the world.
fn pond() -> Rect {
    Rect::new(38.0 * 8.0, 55.0 * 8.0, 15.0 * 8.0, 9.0 * 8.0)
}

/// The pixels a glint covers: its crest and, under it, its trough.
fn pixels(glint: &Glint) -> Vec<Vec2> {
    let mut at = Vec::new();
    for dx in 0..glint.width as i32 {
        at.push(vec2((glint.x + dx) as f32 + 0.5, glint.y as f32 + 0.5));
        if dx > 0 && dx < glint.width as i32 - 1 {
            at.push(vec2((glint.x + dx) as f32 + 0.5, glint.y as f32 + 1.5));
        }
    }
    at
}

#[test]
fn glints_show_on_the_river_all_the_time_and_keep_off_its_banks() {
    let world = world_at("river");
    let frames = over(&world.map, view(world.camera), 0, 600);
    let counts: Vec<usize> = frames.iter().map(Vec::len).collect();
    let mean = counts.iter().sum::<usize>() as f32 / counts.len() as f32;
    assert!(counts.iter().all(|&n| n >= 2), "a moment with almost none: {:?}", counts.iter().min());
    assert!((6.0..40.0).contains(&mean), "{mean:.1} glints at a time on the river");
    for glint in frames.iter().flatten() {
        assert!(glint.river, "glint {} by the bridge is the river's", glint.id);
        for at in pixels(glint) {
            let cell = world.map.cell_at(at).expect("on the map");
            assert!(open(&world.map, cell), "glint {} reaches {cell}, by the bank", glint.id);
        }
    }
}

#[test]
fn a_glint_comes_and_goes_in_under_a_second_widening_and_narrowing() {
    let world = world_at("river");
    let frames = over(&world.map, view(world.camera), 0, 900);
    // Each glint's widths step by step while it shows, a run at a time.
    let mut runs: BTreeMap<u32, Vec<Vec<u32>>> = BTreeMap::new();
    let mut last: BTreeMap<u32, usize> = BTreeMap::new();
    for (step, glints) in frames.iter().enumerate() {
        for glint in glints {
            let list = runs.entry(glint.id).or_default();
            if last.get(&glint.id) != Some(&(step.wrapping_sub(1))) {
                list.push(Vec::new());
            }
            list.last_mut().unwrap().push(glint.width);
            last.insert(glint.id, step);
        }
    }
    let whole: Vec<&Vec<u32>> = (runs.values().flatten())
        .filter(|widths| widths.len() as u64 == BEAT * WIDTHS.len() as u64)
        .collect();
    assert!(whole.len() > 20, "{} glints seen whole", whole.len());
    for widths in &whole {
        let beats: Vec<u32> = widths.chunks(BEAT as usize).map(|beat| beat[0]).collect();
        assert_eq!(beats, WIDTHS, "a glint widens and narrows");
    }
    // None shows longer than its life, under a second.
    for widths in runs.values().flatten() {
        assert!(widths.len() as u64 <= BEAT * WIDTHS.len() as u64);
        assert!(widths.len() < 60);
    }
}

#[test]
fn a_glint_on_the_river_drifts_west_and_one_on_the_pond_stays_put() {
    let world = world_at("river");
    let mut drifts = Vec::new();
    for (map, view, river) in [(&world.map, view(world.camera), true), (&world.map, pond(), false)] {
        let frames = over(map, view, 0, 900);
        // Each show of each glint, a run of steps in a row: its middle each step.
        let mut shows: BTreeMap<u32, Vec<Vec<i32>>> = BTreeMap::new();
        let mut last: BTreeMap<u32, usize> = BTreeMap::new();
        for (step, glints) in frames.iter().enumerate() {
            for glint in glints {
                assert_eq!(glint.river, river, "glint {} at step {step}", glint.id);
                let list = shows.entry(glint.id).or_default();
                if last.get(&glint.id) != Some(&step.wrapping_sub(1)) {
                    list.push(Vec::new());
                }
                list.last_mut().unwrap().push(glint.x + glint.width as i32 / 2);
                last.insert(glint.id, step);
            }
        }
        let place = if river { "river" } else { "pond" };
        assert!(shows.len() > 5, "{} glints seen on the {place}", shows.len());
        for (id, path) in shows.iter().flat_map(|(id, list)| list.iter().map(move |path| (id, path))) {
            for pair in path.windows(2) {
                let step = pair[1] - pair[0];
                if river {
                    assert!((-1..=0).contains(&step), "glint {id} on the river: {path:?}");
                } else {
                    assert_eq!(step, 0, "glint {id} on the pond moves: {path:?}");
                }
            }
            if river {
                drifts.push(path[0] - path[path.len() - 1]);
            }
        }
    }
    assert!(drifts.iter().any(|&drift| drift >= 8), "the river's glints drift: {drifts:?}");
}

#[test]
fn the_glints_run_on_with_the_clock_into_the_next_day() {
    let mut world = world_at("river");
    let length = world.tuning.clock.length();
    world.clock.tick = length - 1;
    let evening = time(&world);
    world.clock.day += 1;
    world.clock.tick = 0;
    assert_eq!(time(&world), evening + 1, "the morning goes on from the night before");
}

#[test]
fn the_frame_draws_the_glints_flat_on_the_water_under_every_shadow() {
    let mut world = world_at("river");
    let at = (0..600).find(|&t| glints(&world.map, view(world.camera), t).len() >= 3).expect("glints");
    world.clock.tick = at as u32;
    let list = draw_list(&world);
    let commands = list.commands();
    let drawn: Vec<usize> = (0..commands.len())
        .filter(|&i| commands[i].tag.is_some_and(|tag| tag.kind == GLINT_TAG))
        .collect();
    assert!(drawn.len() >= 3, "{} glint commands", drawn.len());
    let map = common::index_of(&list, "map", 0);
    let first_shadow = (commands.iter()).position(|c| c.blend == Blend::Darker).expect("shadows");
    for &i in &drawn {
        assert!(matches!(commands[i].op, Op::Rect { .. }), "a glint is a flat rect");
        assert!(map < i && i < first_shadow, "a glint lies on the water, under every shadow");
    }
}

#[test]
fn the_town_s_pond_glints_too() {
    let world = world_at("town");
    let frames = over(&world.town.map, view(world.camera), 0, 600);
    let seen = frames.iter().flatten().count();
    assert!(seen > 0, "no glint on the town's pond");
    assert!(frames.iter().flatten().all(|glint| !glint.river));
    let mut world = world;
    let at = frames.iter().position(|glints| !glints.is_empty()).unwrap();
    world.clock.tick = at as u32;
    let list = draw_list(&world);
    assert!(list.tagged(GLINT_TAG).count() > 0, "the town's frame draws them");
}

/// Each show of each swell in `view` of `map` from step 0 for `steps` steps: a
/// run of the swell as it was at each step in a row.
fn swell_shows(map: &Map, view: Rect, steps: u64) -> Vec<Vec<Swell>> {
    let mut shows: BTreeMap<u32, Vec<Vec<Swell>>> = BTreeMap::new();
    let mut last: BTreeMap<u32, u64> = BTreeMap::new();
    for t in 0..steps {
        for swell in swells(map, view, t) {
            let list = shows.entry(swell.id).or_default();
            if last.get(&swell.id) != Some(&t.wrapping_sub(1)) {
                list.push(Vec::new());
            }
            list.last_mut().unwrap().push(swell);
            last.insert(swell.id, t);
        }
    }
    shows.into_values().flatten().collect()
}

#[test]
fn swells_ride_west_on_the_river_s_open_water_and_never_on_the_pond() {
    let world = world_at("river");
    let map = &world.map;
    let frames: Vec<Vec<Swell>> = (0..600).map(|t| swells(map, view(world.camera), t)).collect();
    assert!(frames.iter().all(|swells| !swells.is_empty()), "a moment with no swell on the river");
    for swell in frames.iter().flatten() {
        assert!(on_river(map, Cell::new(swell.id % map.width(), swell.id / map.width())));
        for dx in 0..swell.length as i32 {
            for dy in 0..2 {
                let cell = map.cell_at(vec2((swell.x + dx) as f32 + 0.5, (swell.y + dy) as f32 + 0.5)).unwrap();
                assert!(open(map, cell), "swell {} reaches {cell}, by the bank", swell.id);
            }
        }
    }
    assert!((0..600).all(|t| swells(map, pond(), t).is_empty()), "a swell on the pond");
    // Each one seen whole builds and settles, and its middle only goes west.
    let shows = swell_shows(map, view(world.camera), 900);
    let whole: Vec<&Vec<Swell>> =
        shows.iter().filter(|show| show.len() as u64 == SWELL_BEAT * SWELL_LENGTHS.len() as u64).collect();
    assert!(whole.len() > 10, "{} swells seen whole", whole.len());
    for show in &whole {
        let beats: Vec<u32> = show.chunks(SWELL_BEAT as usize).map(|beat| beat[0].length).collect();
        assert_eq!(beats, SWELL_LENGTHS, "a swell builds and settles");
        let middles: Vec<i32> = show.iter().map(|swell| swell.x + swell.length as i32 / 2).collect();
        assert!(middles.windows(2).all(|pair| (0..=2).contains(&(pair[0] - pair[1]))), "{middles:?}");
        assert!(middles[0] - middles[middles.len() - 1] >= 20, "it rides west: {middles:?}");
    }
}

#[test]
fn the_wave_lifts_each_swell_a_pixel_and_lets_it_down_again() {
    let world = world_at("river");
    let shows = swell_shows(&world.map, view(world.camera), 900);
    let mut rose_and_fell = 0;
    for show in &shows {
        let ys: Vec<i32> = show.iter().map(|swell| swell.y).collect();
        let rest: Vec<i32> = show.iter().map(|swell| swell.y + i32::from(swell.lifted)).collect();
        assert!(rest.iter().all(|&y| y == rest[0]), "only the lift moves a swell up and down: {ys:?}");
        let (low, high) = (ys.iter().min().unwrap(), ys.iter().max().unwrap());
        assert!(high - low <= 1, "a swell moves a pixel at most: {ys:?}");
        let changes = ys.windows(2).filter(|pair| pair[0] != pair[1]).count();
        if changes >= 2 {
            rose_and_fell += 1;
        }
    }
    assert!(rose_and_fell > 10, "{rose_and_fell} swells seen to rise and fall");
    // The lift runs down the river: half the period up, and later further west.
    let ups = (0..LIFT_PERIOD).filter(|&t| lifted(100, t)).count() as u64;
    assert_eq!(ups, LIFT_PERIOD / 2);
    let first_up = |x: i32| (0..LIFT_PERIOD * 2).find(|&t| !lifted(x, t) && lifted(x, t + 1)).unwrap();
    assert!(first_up(112) != first_up(100), "the wave is not one beat for the whole river");
    assert!(first_up(100) > first_up(112), "the wave runs west, downstream (D77)");
}

#[test]
fn splashes_break_where_the_river_meets_the_ford_the_bridge_and_the_trestle() {
    let world = world_at("river");
    let map = &world.map;
    let whole = Rect::new(0.0, 0.0, map.width() as f32 * 8.0, map.height() as f32 * 8.0);
    let mut kinds = std::collections::BTreeSet::new();
    let mut ids = std::collections::BTreeSet::new();
    for t in 0..(SPLASH_BEAT * 60) {
        for splash in splashes(map, whole, t) {
            let cell = Cell::new(splash.id % map.width(), splash.id / map.width());
            assert_eq!(map.kind(cell), Some("water"));
            // The river runs west (D77): it breaks on the east face.
            let west = map.kind(Cell::new(cell.col - 1, cell.row)).unwrap();
            assert!(CROSSINGS.contains(&west), "a splash at {cell} after {west}");
            kinds.insert(west);
            ids.insert(splash.id);
            let rect = map.cell_rect(cell);
            for &(x, y, _) in &splash.drops {
                assert!(rect.contains(vec2(x as f32 + 0.5, y as f32 + 0.5)), "a drop out of its cell {cell}");
            }
            assert!(SPLASH.iter().any(|frame| frame.len() == splash.drops.len()));
        }
    }
    for kind in CROSSINGS {
        assert!(kinds.contains(kind), "no splash before the {kind}: {kinds:?}");
    }
    assert!((0..300).all(|t| splashes(map, pond(), t).is_empty()), "a splash on the pond");
    // Each breaks now and then, not all the time.
    let id = *ids.first().unwrap();
    let showing = (0..600).filter(|&t| splashes(map, whole, t).iter().any(|s| s.id == id)).count() as u64;
    assert!(showing > 0 && showing < 600 / 2, "one splash shows {showing} steps of 600");
}

#[test]
fn the_frame_draws_the_swells_and_splashes_flat_on_the_water_under_every_shadow() {
    let mut world = world_at("ford");
    let camera = view(world.camera);
    let at = (0..600)
        .find(|&t| swells(&world.map, camera, t).len() >= 2 && !splashes(&world.map, camera, t).is_empty())
        .expect("swells and a splash in view at the ford");
    world.clock.tick = at as u32;
    let list = draw_list(&world);
    let commands = list.commands();
    let map = common::index_of(&list, "map", 0);
    let first_shadow = (commands.iter()).position(|c| c.blend == Blend::Darker).expect("shadows");
    for tag in [SWELL_TAG, SPLASH_TAG] {
        let drawn: Vec<usize> =
            (0..commands.len()).filter(|&i| commands[i].tag.is_some_and(|t| t.kind == tag)).collect();
        assert!(!drawn.is_empty(), "no {tag} drawn");
        for &i in &drawn {
            assert!(matches!(commands[i].op, Op::Rect { .. }), "a {tag} is a flat rect");
            assert!(map < i && i < first_shadow, "a {tag} lies on the water, under every shadow");
        }
    }
}

#[test]
fn the_town_s_pond_has_no_swells_or_splashes() {
    let world = world_at("town");
    let camera = view(world.camera);
    assert!((0..600).all(|t| swells(&world.town.map, camera, t).is_empty()));
    assert!((0..600).all(|t| splashes(&world.town.map, camera, t).is_empty()));
}
