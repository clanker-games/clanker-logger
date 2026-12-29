//! The small life of the place (D112): what grows in the grass in its season and
//! bends from the logger's boots, the banks' reeds, pads and ice, fall's leaves,
//! smoke from the hearths, butterflies by day and fireflies by night. All of it
//! is the same every time it is drawn, and none of it is the world's.

use crate::common;

use common::{draw_list, hold, index_of, world_at};
use engine::prelude::*;
use logger::World;
use logger::nature::{self, AIR_TAG, BANK_TAG, BREATH_TAG, FROST_TAG, HEARTH_TAG, LITTER_TAG, SCRAP_TAG, SPRIG_TAG};
use logger::seasons::{self, Season};

fn at(start: &str, season: Season) -> World {
    let mut world = world_at(start);
    logger::scenarios::in_season(&mut world, season);
    world
}

fn count(world: &World, tag: &str) -> usize {
    draw_list(world).tagged(tag).count()
}

/// The sprite, the frame and the place of each command under `tag`.
fn sprites(world: &World, tag: &str) -> Vec<(String, u32, Vec2)> {
    (draw_list(world).tagged(tag))
        .filter_map(|command| match &command.op {
            Op::Sprite { name, frame, pos, .. } => Some((name.to_string(), *frame, *pos)),
            _ => None,
        })
        .collect()
}

#[test]
fn the_grass_grows_its_season_s_own_on_the_ground_under_every_shadow() {
    for (season, looks) in [(Season::Spring, 0..12), (Season::Summer, 12..24), (Season::Fall, 24..36)] {
        let world = at("clearing", season);
        let list = draw_list(&world);
        let sprigs = sprites(&world, SPRIG_TAG);
        assert!((10..=140).contains(&sprigs.len()), "{} sprigs in {season:?}", sprigs.len());
        assert!(sprigs.iter().all(|(_, frame, _)| looks.contains(frame)), "{season:?}");
        let last = list.commands().iter().rposition(|c| c.tag.is_some_and(|t| t.kind == SPRIG_TAG)).expect("one");
        assert!(last < index_of(&list, logger::player::SHADOW_TAG, 0), "under the shadows");
        assert_eq!(sprigs, sprites(&world, SPRIG_TAG), "the same every time");
    }
    assert_eq!(count(&at("clearing", Season::Winter), SPRIG_TAG), 0, "under the snow");
}

#[test]
fn a_sprig_bends_away_from_the_logger_s_boots() {
    let mut world = at("clearing", Season::Summer);
    let (_, _, root) = sprites(&world, SPRIG_TAG)[0].clone();
    let near = |world: &World| sprites(world, SPRIG_TAG).into_iter().find(|(_, _, pos)| *pos == root).expect("it").1 % 3;
    world.player = logger::Player::standing_at((root.x as i32 - 3, root.y as i32));
    assert_eq!(near(&world), 2, "to the right of them it leans right");
    world.player = logger::Player::standing_at((root.x as i32 + 3, root.y as i32));
    assert_eq!(near(&world), 1);
}

#[test]
fn the_banks_have_reeds_and_winter_s_have_ice() {
    let names = |season: Season| -> Vec<String> {
        sprites(&at("fishing", season), BANK_TAG).into_iter().map(|(name, ..)| name).collect()
    };
    for season in [Season::Spring, Season::Summer, Season::Fall] {
        assert!(names(season).iter().any(|name| name == "reed"), "{season:?}");
        assert!(names(season).iter().all(|name| name != "ice"), "{season:?}");
    }
    assert!(names(Season::Winter).iter().filter(|name| *name == "ice").count() > 10);
    assert!(names(Season::Winter).iter().all(|name| name != "pad"));
}

#[test]
fn a_maple_stands_in_its_leaves_in_fall_and_one_in_blossom_in_its_petals_in_spring() {
    let fallen = count(&at("maple", Season::Fall), LITTER_TAG);
    assert!(fallen > 5);
    let spring = at("maple", Season::Spring);
    let petals = count(&spring, LITTER_TAG);
    assert!(petals > 0 && petals < fallen, "{petals} of {fallen}");
    assert!(sprites(&spring, LITTER_TAG).iter().all(|(_, frame, _)| *frame >= 2), "petals, not leaves");
    assert_eq!(count(&at("maple", Season::Summer), LITTER_TAG), 0);
}

#[test]
fn the_hearths_smoke_all_winter_and_never_on_a_summer_s_day() {
    let winter = at("square", Season::Winter);
    assert_eq!(nature::hearths(&winter).len(), logger::town::HOMES);
    assert!(count(&winter, HEARTH_TAG) > 4);
    assert!(nature::hearths(&at("square", Season::Summer)).is_empty());
    assert!(nature::hearths(&at("square", Season::Spring)).is_empty(), "a spring day is warm enough");
    // The cabin's, once it is whole.
    assert!(nature::hearths(&at("cabin", Season::Winter)).is_empty());
    assert_eq!(nature::hearths(&at("cabin_whole", Season::Winter)).len(), 1);
}

#[test]
fn butterflies_come_by_day_and_fireflies_by_night_in_the_warm_seasons_alone() {
    let seen = |mut world: World| {
        (0..12).any(|_| {
            hold(&mut world, Input::NONE, 60);
            count(&world, AIR_TAG) > 0
        })
    };
    assert!(seen(at("clearing", Season::Summer)), "a butterfly");
    assert!(!seen(at("clearing", Season::Winter)));
    let night = |season: Season| {
        let mut world = at("clearing", season);
        let clock = &world.tuning.clock;
        world.clock.tick = ((clock.day + clock.dusk + 10.0) * 60.0) as u32;
        assert_eq!(logger::clock::now(&world), logger::clock::Part::Night);
        world
    };
    assert!(seen(night(Season::Summer)), "a firefly");
    assert!(!seen(night(Season::Spring)));
}

#[test]
fn clouds_shadows_drift_west_by_day_and_never_in_the_rain_or_at_night() {
    let middle = |world: &World| {
        (draw_list(world).tagged(nature::CLOUD_TAG))
            .filter_map(|command| match &command.op {
                Op::Sprite { pos, .. } => command.tag.map(|tag| (tag.id, pos.x)),
                _ => None,
            })
            .next()
    };
    let mut world = at("clearing", Season::Summer);
    // One comes by before long.
    let (id, x) = (0..40)
        .find_map(|_| {
            hold(&mut world, Input::NONE, 120);
            middle(&world)
        })
        .expect("a cloud");
    hold(&mut world, Input::NONE, 90);
    let later = draw_list(&world);
    let now = later.tagged(nature::CLOUD_TAG).find(|command| command.tag.is_some_and(|tag| tag.id == id)).expect("still there");
    assert!(matches!(&now.op, Op::Sprite { pos, .. } if pos.x == x - 10.0), "{x} to {now:?}");
    world.clock.tick = ((world.tuning.clock.day + world.tuning.clock.dusk + 10.0) * 60.0) as u32;
    assert_eq!(middle(&world), None, "at night");
}

#[test]
fn moths_circle_the_town_s_lamps_on_a_dry_night_but_winter_s() {
    let flying = |season: Season| {
        let mut world = world_at("town_night");
        logger::scenarios::in_season(&mut world, season);
        let clock = &world.tuning.clock;
        world.clock.tick = ((clock.day + clock.dusk + 10.0) * 60.0) as u32;
        hold(&mut world, Input::NONE, 30);
        count(&world, AIR_TAG)
    };
    assert!(flying(Season::Spring) >= 2, "a moth to each lamp in view");
    assert_eq!(flying(Season::Winter), 0);
}

#[test]
fn pebbles_chips_and_weeds_lie_on_the_bare_yard_until_the_snow() {
    for season in [Season::Spring, Season::Summer, Season::Fall] {
        let world = at("clearing", season);
        let scraps = sprites(&world, SCRAP_TAG);
        assert!(scraps.len() >= 3, "{} in {season:?}", scraps.len());
        for (_, _, at) in scraps {
            assert_eq!(world.map.cell_at(at).and_then(|cell| world.map.kind(cell)), Some("dirt"));
        }
    }
    assert_eq!(count(&at("clearing", Season::Winter), SCRAP_TAG), 0);
}

#[test]
fn mown_grass_grows_no_flowers() {
    let mut world = at("clearing", Season::Summer);
    let (_, _, root) = sprites(&world, SPRIG_TAG)[0].clone();
    let cell = world.map.cell_at(root - vec2(0.0, 1.0)).expect("on the map");
    let has = |world: &World| sprites(world, SPRIG_TAG).iter().any(|(_, _, pos)| *pos == root);
    assert!(has(&world));
    logger::lawn::mow(&mut world, cell, logger::Facing::Right);
    assert!(!has(&world), "mown at {cell}");
    assert_eq!(seasons::now(&world), Season::Summer);
}

#[test]
fn the_church_s_bell_swings_as_it_rings_and_hangs_still_between() {
    use logger::projects::{BELL_EVERY, BELL_STROKES, bell_frame};
    let mut world = world_at("church_built");
    let [dusk, _, dawn, _] = world.tuning.clock.bounds();
    for from in [dusk, dawn] {
        let mut seen = std::collections::BTreeSet::new();
        for tick in from..from + 32 {
            world.clock.tick = tick;
            seen.insert(bell_frame(&world));
        }
        assert_eq!(seen.into_iter().collect::<Vec<_>>(), [None, Some(0), Some(1)], "out, through the middle and back");
        world.clock.tick = from + BELL_EVERY - 1;
        assert_eq!(bell_frame(&world), None, "still before the next stroke");
        world.clock.tick = from + BELL_STROKES * BELL_EVERY;
        assert_eq!(bell_frame(&world), None);
    }
    let mut none = world_at("square");
    none.clock.tick = dusk;
    assert_eq!(bell_frame(&none), None, "no church, no bell");
}

#[test]
fn a_fish_leaps_from_open_water_now_and_then_and_never_through_the_ice() {
    let leaps = |season: Season| {
        let mut world = at("bridge", season);
        // Leaves and butterflies are drawn over the land; a leap is over water.
        (0..60).any(|_| {
            world.clock.tick += 30;
            draw_list(&world).tagged(AIR_TAG).any(|command| match &command.op {
                Op::Rect { rect, .. } => {
                    let cell = world.map.cell_at(rect.pos());
                    cell.is_some_and(|cell| logger::water::open(&world.map, cell))
                }
                _ => false,
            })
        })
    };
    assert!(leaps(Season::Summer));
    assert!(!leaps(Season::Winter));
}

#[test]
fn everyone_out_of_doors_breathes_in_winter_s_cold_and_in_no_other_season() {
    let seen = |season: Season| {
        let mut world = at("square", season);
        (0..12).map(|_| {
            hold(&mut world, Input::NONE, 15);
            count(&world, BREATH_TAG)
        })
        .sum::<usize>()
    };
    assert!(seen(Season::Winter) > 3);
    assert_eq!(seen(Season::Summer), 0);
}

#[test]
fn frost_lies_on_the_bare_ground_in_winter_alone() {
    for start in ["clearing", "square"] {
        assert!(count(&at(start, Season::Winter), FROST_TAG) > 0, "{start}");
        assert_eq!(count(&at(start, Season::Fall), FROST_TAG), 0, "{start}");
    }
}

#[test]
fn mist_lies_on_the_water_of_a_dry_morning_and_thins_away() {
    let thick = |world: &World| {
        (draw_list(world).tagged(nature::MIST_TAG))
            .find_map(|command| match &command.op {
                Op::Rect { color, .. } => Some(color.a),
                _ => None,
            })
            .unwrap_or(0)
    };
    let mut world = at("river", Season::Summer);
    let dawn = world.tuning.clock.bounds()[2];
    let seen = [dawn + 600, dawn + 1800, 0, 1400, 2000, 2600, 9000].map(|tick| {
        world.clock.tick = tick;
        thick(&world)
    });
    let [first, more, most, less, little, none, day] = seen;
    assert!(0 < first && first < more && more <= most, "it gathers: {seen:?}");
    assert!(most > less && less > little && little > 0, "it thins: {seen:?}");
    assert_eq!((none, day), (0, 0));
    assert!(most < 128, "the water shows through it");
}

#[test]
fn the_moon_lies_on_the_water_at_night_alone() {
    let mut world = at("river", Season::Summer);
    let sparks = |world: &World| count(world, nature::MOON_TAG);
    assert_eq!(sparks(&world), 0, "by day");
    world.clock.tick = world.tuning.clock.bounds()[1] + 600;
    assert!(sparks(&world) > 3);
}

#[test]
fn wild_geese_go_over_south_in_fall_and_north_in_spring_and_at_no_other_time() {
    let lead = |world: &World| {
        (draw_list(world).tagged(nature::SKEIN_TAG))
            .filter(|command| command.tag.is_some_and(|tag| tag.id == 0))
            .find_map(|command| match &command.op {
                Op::Sprite { pos, .. } => Some(pos.y),
                _ => None,
            })
    };
    for (season, south) in [(Season::Fall, true), (Season::Spring, false)] {
        let mut world = at("clearing", season);
        let first = (0..360).map(|step| step * 100).find(|&tick| {
            world.clock.tick = tick;
            lead(&world).is_some()
        });
        let y = lead(&world).unwrap_or_else(|| panic!("geese in {season:?}, not {first:?}"));
        world.clock.tick += 30;
        let later = lead(&world).expect("still going over");
        assert_eq!(later > y, south, "{season:?}: {y} to {later}");
    }
    for season in [Season::Summer, Season::Winter] {
        let mut world = at("clearing", season);
        for step in 0..360 {
            world.clock.tick = step * 100;
            assert_eq!(count(&world, nature::SKEIN_TAG), 0);
        }
    }
}

#[test]
fn wheels_leave_two_tracks_in_the_snow_on_the_road() {
    for start in ["clearing", "town"] {
        let world = at(start, Season::Winter);
        let mut across: std::collections::BTreeMap<i32, Vec<f32>> = Default::default();
        for command in draw_list(&world).tagged(nature::RUT_TAG) {
            let Op::Rect { rect, .. } = &command.op else { panic!("{command:?}") };
            across.entry(rect.x as i32).or_default().push(rect.y);
        }
        assert!(across.len() > 10, "{start}: {}", across.len());
        for (x, tracks) in across {
            assert!(tracks.len() == 2 && (4.0..=12.0).contains(&(tracks[1] - tracks[0])), "{start} at {x}: {tracks:?}");
        }
        assert_eq!(count(&at(start, Season::Summer), nature::RUT_TAG), 0, "{start}");
    }
}

#[test]
fn the_ice_is_open_where_the_mill_s_logs_go_in() {
    let world = at("mill_built", Season::Winter);
    let chute = logger::mill::chute(&world.map);
    let foot = Rect::new(chute.x, chute.y, chute.w, chute.h + 8.0);
    let ice: Vec<Vec2> = (draw_list(&world).tagged(BANK_TAG))
        .filter_map(|command| match &command.op {
            Op::Circle { center, .. } => Some(*center),
            _ => None,
        })
        .collect();
    assert!(!ice.iter().any(|&at| foot.contains(at)));
    assert!(ice.iter().any(|at| at.x < chute.x) && ice.iter().any(|at| at.x > chute.right()), "ice on both sides of it");
}
