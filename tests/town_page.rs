//! The map screen's page of the town (D118): what the town gets back, dark
//! until it stands and then with its day, from the first day on; the asks done
//! in its corner; everything on the page inside its panel and off its
//! neighbours; and the map page's season beside the four pages' names.

use crate::common;

use common::{LEFT, draw_list, hold, press, world_at};
use engine::prelude::*;
use logger::hud::{HUD_TAG, hints, line};
use logger::overview::{self, PANEL, Page};
use logger::projects::Project;
use logger::quests::Quest;
use logger::town_page::{self, DARK_ID, Lot, TOWN_ID};
use logger::{World, seasons};

const START: Input = Input { start: true, ..Input::NONE };

/// `start` with the map screen turned to the town.
fn at_page(start: &str) -> World {
    let mut world = world_at(start);
    hold(&mut world, START, 1);
    hold(&mut world, Input::NONE, 1);
    press(&mut world, LEFT);
    assert_eq!(world.overview.map(|open| open.page), Some(Page::Town), "one press left of the map");
    world
}

/// The lots drawn in the dark.
fn dark(world: &World) -> Vec<Lot> {
    let list = draw_list(world);
    (Lot::ALL.into_iter().enumerate())
        .filter(|&(index, _)| list.tagged(HUD_TAG).any(|command| command.tag.is_some_and(|tag| tag.id == DARK_ID + index as u32)))
        .map(|(_, lot)| lot)
        .collect()
}

/// The text drawn on the page, where each line lies on the screen.
fn texts(world: &World) -> Vec<(String, Rect)> {
    let list = draw_list(world);
    list.tagged(HUD_TAG)
        .filter(|command| command.tag.is_some_and(|tag| tag.id == TOWN_ID || tag.id == overview::OVERVIEW_ID))
        .filter_map(|command| match &command.op {
            Op::Text { pos, text, .. } => Some((text.to_string(), Rect::new(pos.x, pos.y, 8.0 * text.len() as f32, 8.0))),
            _ => None,
        })
        .collect()
}

#[test]
fn from_the_first_day_it_shows_all_the_town_may_get_back_in_the_dark() {
    let world = at_page("clearing");
    assert_eq!(dark(&world), Lot::ALL);
    for lot in Lot::ALL {
        assert_eq!(town_page::words(&world, lot), [lot.name().to_string(), "Not yet".to_string()]);
    }
    assert_eq!(town_page::asks(&world), "Asks 0/20");
    assert_eq!(line(&hints(&world)), "Enter/X close  <> page", "nothing on it to pick");
}

#[test]
fn each_is_lit_with_its_day_once_it_stands() {
    let mut world = at_page("clearing");
    world.clock.day = 40;
    let days = [(Project::Stage, 12), (Project::HomeWest, 20), (Project::HomeEast, 31)];
    for (count, (project, day)) in days.into_iter().enumerate() {
        // Taken or framed is not standing.
        world.projects.framed = Some(project);
        assert_eq!(dark(&world).len(), 6 - count);
        world.projects.framed = None;
        world.projects.built.push((project, day));
        let lot = Lot::ALL[count];
        assert_eq!(lot.project(), Some(project));
        assert_eq!(town_page::words(&world, lot)[1], format!("Day {day}"));
        assert_eq!(dark(&world), Lot::ALL[count + 1..]);
    }
    // The market from its first day, not from the evening its tables came.
    world.quests.done.push(Quest::Market);
    world.quests.market_from = 41;
    assert!(dark(&world).contains(&Lot::Market));
    world.clock.day = 41;
    assert_eq!(town_page::words(&world, Lot::Market)[1], "Day 41");
    assert_eq!(dark(&world), [Lot::Nursery, Lot::Church]);
    assert_eq!(town_page::asks(&world), "Asks 1/20");
    let unfinished = town_page::foot(&world);
    world.projects.built.extend([(Project::Nursery, 41), (Project::Church, 41)]);
    assert!(dark(&world).is_empty());
    assert_ne!(town_page::foot(&world), unfinished);
}

#[test]
fn a_projects_day_is_the_morning_it_stands_and_a_save_keeps_it() {
    let world = world_at("homes_built");
    let days: Vec<Option<u32>> = Lot::ALL.map(|lot| town_page::since(&world, lot)).to_vec();
    assert!(days[..3].iter().all(Option::is_some) && days[3..].iter().all(Option::is_none), "{days:?}");
    let loaded = World::load(1, common::tuning_at("clearing"), &world.save().expect("it saves")).unwrap();
    assert_eq!(Lot::ALL.map(|lot| town_page::since(&loaded, lot)).to_vec(), days);
}

#[test]
fn everything_on_it_keeps_inside_the_panel_and_off_its_neighbours() {
    for start in ["clearing", "vows"] {
        let mut world = at_page(start);
        // The widest days a long game shows.
        world.clock.day = 1234;
        for built in &mut world.projects.built {
            built.1 = 1234;
        }
        if world.quests.market_from > 0 {
            world.quests.market_from = 1234;
        }
        let inside = Rect::new(PANEL.x + 4.0, PANEL.y + 4.0, PANEL.w - 8.0, PANEL.h - 6.0);
        let texts = texts(&world);
        // The pages' names, the asks, two lines a plot and the foot.
        assert!(texts.len() >= 18, "{texts:?}");
        let plots = Lot::ALL.map(Lot::plot);
        for (index, (text, at)) in texts.iter().enumerate() {
            assert!(inside.contains_rect(*at), "{text:?} at {at:?} leaves the panel");
            assert!(plots.iter().all(|plot| !plot.overlaps(*at)), "{text:?} is over a plot");
            for (other, there) in &texts[index + 1..] {
                assert!(!at.overlaps(*there), "{text:?} is over {other:?}");
            }
        }
        for (index, plot) in plots.iter().enumerate() {
            assert!(inside.contains_rect(*plot));
            assert!(plots[index + 1..].iter().all(|other| !plot.overlaps(*other)));
        }
    }
}

#[test]
fn the_maps_season_goes_beside_the_four_pages_names() {
    let mut world = world_at("clearing");
    hold(&mut world, START, 1);
    let tabs: usize = Page::ALL.iter().map(|page| page.name().len() + 1).sum();
    let names_end = 12.0 + 8.0 * tabs as f32;
    for day in 1..=28 {
        world.clock.day = day;
        let label = seasons::of_label(&world);
        assert!(texts(&world).iter().any(|(text, at)| *text == label && at.x >= names_end), "{label:?} runs into the pages' names");
    }
}
