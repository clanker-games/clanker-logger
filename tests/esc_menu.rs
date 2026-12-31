//! The menu Esc opens, the calendar on the cabin's wall (D123, the engine's
//! A201).

use engine::assets::Assets;
use engine::prelude::*;
use logger::{World, camera, esc_menu, seasons, town, town_page};

use crate::common::{self, world_at};

fn drawn(world: &World, view: &MenuView) -> DrawList {
    let mut d = DrawList::new();
    world.draw_menu(0, view, &mut d);
    d
}

/// Every word drawn over the wall, and the box its letters fill.
fn words(d: &DrawList) -> Vec<(String, Rect)> {
    let wall = d.commands().iter().rposition(|command| matches!(command.op, Op::Camera { .. })).unwrap();
    (d.commands()[wall..].iter())
        .filter_map(|command| match &command.op {
            Op::Text { pos, text, scale, .. } => {
                // The last column of a letter is its gap.
                let scale = *scale as f32;
                let wide = (text.len() as f32 * 8.0 - 1.0) * scale;
                Some((text.clone(), Rect::new(pos.x, pos.y, wide, 7.0 * scale)))
            }
            _ => None,
        })
        .collect()
}

#[test]
fn every_word_is_on_the_sheet_or_under_the_window_with_any_number_of_rows() {
    let mut world = world_at("clearing");
    let rows = World::MENU.rows.unwrap();
    let under = Rect::new(8.0, esc_menu::GLASS.bottom() + 11.0, 142.0, 56.0);
    for (count, day) in (1..=8).flat_map(|count| [1, 43, 117, 1005].map(|day| (count, day))) {
        world.clock.day = day;
        world.money = day * 987;
        for (title, note) in [
            ("Paused", None),
            ("Settings", Some(("Unsaved play is lost".to_string(), true))),
            ("The match goes on", Some(("Saved".to_string(), false))),
        ] {
            let all = (0..count)
                .map(|row| match row {
                    1 => ("Effects".to_string(), Some("off".to_string())),
                    2 => ("Sound".to_string(), Some("100%".to_string())),
                    _ => ("Quit to title".to_string(), None),
                })
                .collect();
            let view = menu_view(&rows, title, all, count - 1, note.clone());
            let all = words(&drawn(&world, &view));
            for (text, at) in &all {
                let on_row = view.rows.iter().any(|row| {
                    let [x, y, w, h] = row.at;
                    Rect::new(x, y + 1.0, w, h - 1.0).contains_rect(*at)
                });
                let head = Rect::new(esc_menu::SHEET.x, esc_menu::SHEET.y, esc_menu::SHEET.w, 53.0);
                let on = on_row || head.contains_rect(*at) || under.contains_rect(*at);
                assert!(on, "{count} rows, day {day}, {title}: `{text}` is off its place at {at:?}");
                for (other, beside) in &all {
                    // A word is over its own shade and no other.
                    assert!(text == other || !at.overlaps(*beside), "{title}: `{text}` is over `{other}`");
                }
            }
            assert!(all.iter().any(|(text, _)| text == title), "no `{title}`");
            if let Some((note, _)) = &note {
                let slip: Vec<&str> = (all.iter())
                    .filter(|(_, at)| esc_menu::SLIP.contains_rect(*at))
                    .map(|(text, _)| text.as_str())
                    .collect();
                assert_eq!(slip.join(" "), *note);
            }
        }
    }
}

#[test]
fn the_wall_has_the_games_own_day_season_money_and_asks() {
    let mut world = world_at("asks");
    world.clock.day = 43;
    world.money = 1240;
    let view = menu_of(&world, 0, false).unwrap();
    let all = words(&drawn(&world, &view));
    let season = seasons::now(&world).name().to_string();
    for text in ["Day 43".to_string(), season, "$1240".to_string(), town_page::asks(&world)] {
        assert!(all.iter().any(|(word, _)| *word == text), "no `{text}` on the wall");
    }
}

/// The window looks out on the logger, clear of its bars, and at the map's
/// ends on nothing past them; the wall covers all the rest of the frame.
#[test]
fn the_window_has_the_logger_in_it_and_the_wall_is_whole() {
    let starts = ["clearing", "driving", "west_road", "river", "asks", "night", "church_built", "station"];
    common::each(&starts, |start| {
        let mut world = world_at(start);
        let map = logger::map_rect(town::map(&world));
        let corners = [
            world.player.feet(),
            vec2(map.x + 4.0, map.y + 24.0),
            vec2(map.right() - 5.0, map.bottom() - 2.0),
        ];
        for (index, feet) in corners.into_iter().enumerate() {
            // The logger is only ever put where a start has them; for the
            // corners the window's camera alone is asked.
            let at = camera::through(feet, esc_menu::FEET, town::map(&world), esc_menu::GLASS);
            let shown = Rect::new(at.x + 16.0, at.y + 28.0, esc_menu::GLASS.w, esc_menu::GLASS.h);
            assert!(map.contains_rect(shown), "{start}, {index}: {shown:?} is past the map");
            assert!(shown.contains(feet), "{start}, {index}: {feet:?} is not in {shown:?}");
        }
        // The woods are drawn over the clear color and the wall over them, so
        // two clear colors make the same picture when neither has a gap.
        let view = menu_of(&world, 0, false).unwrap();
        let mut over = |ground: Color| {
            world.tuning.bg_color = ground;
            let assets = Assets::of::<World>().unwrap();
            rasterize_at(&drawn(&world, &view), assets, World::CANVAS_SIZE, Overlay::Off)
        };
        let (dark, light) = (over(Color::BLACK), over(Color::WHITE));
        for (x, y) in (0..180).flat_map(|y| (0..320).map(move |x| (x, y))) {
            assert_eq!(dark.pixel(x, y), light.pixel(x, y), "{start}: {x},{y} is open");
        }
    });
}
