//! The menu Esc opens (D123, the engine's A201), as the designer picked it on
//! 2026-12-31: the cabin's wall, with a calendar whose sheet has the rows, the
//! day and a tree of the season, and beside it a window on the woods with the
//! logger in one of its panes, the money and the asks done under it. The
//! warehouse's and the shops' menu is `menu`.

use engine::prelude::*;

use crate::seasons::{self, Season};
use crate::trees::Species;
use crate::{World, camera, draw, town, town_page};

const INK: Color = Color::hex(0x1a1c2c);
const CREAM: Color = Color::hex(0xf2efe0);
const BARK_DARK: Color = Color::hex(0x36262a);
const BARK: Color = Color::hex(0x5c3f2f);
const BARK_LIGHT: Color = Color::hex(0x85603f);
const DIRT_LIGHT: Color = Color::hex(0xa08257);
const STONE: Color = Color::hex(0x686b7a);
const STONE_LIGHT: Color = Color::hex(0x9a9ba3);
const SNOW_SHADE: Color = Color::hex(0xc4cfdc);
const WATER: Color = Color::hex(0x2f5e86);
const RED_DARK: Color = Color::hex(0x5e1f2e);
const RED: Color = Color::hex(0xa3343a);
const RED_LIGHT: Color = Color::hex(0xd4594a);
const SKIN_LIGHT: Color = Color::hex(0xf2c49b);
const YELLOW_DARK: Color = Color::hex(0xb07a2a);
const YELLOW: Color = Color::hex(0xe8b83f);

/// The window's glass.
pub const GLASS: Rect = Rect::new(16.0, 28.0, 122.0, 84.0);
/// Where the logger's feet are in it, in the lower left of its four panes.
pub const FEET: Vec2 = Vec2 { x: 54.0, y: 102.0 };
/// The calendar's sheet, and its red head.
pub const SHEET: Rect = Rect::new(157.0, 13.0, 146.0, 154.0);
const HEAD: f32 = 34.0;
/// The slip pinned under the window with what the menu says.
pub const SLIP: Rect = Rect::new(13.0, 152.0, 128.0, 24.0);
/// The letters in a line of the slip.
const SLIP_LINE: usize = 15;
/// The middle of what is under the window, and its two lines, each on a plank.
const UNDER: f32 = 77.0;
const MONEY_Y: f32 = 139.0;
const ASKS_Y: f32 = 154.0;
/// The part of the wall those two are on, plain planks with no grain.
const PLAIN: Rect = Rect::new(8.0, 136.0, 138.0, 29.0);
/// The height of a plank of the wall.
const PLANK: f32 = 15.0;

/// The calendar's colors, for the title screen and the controls, and where the
/// rows are on its sheet.
pub const LOOK: MenuLook = MenuLook {
    font: MenuFont::Pixel,
    back: 0xf2efe0,
    row: 0xe3dfcc,
    chosen: 0xf2c49b,
    edge: 0xa3343a,
    ink: 0x1a1c2c,
    dim: 0x45475a,
    warn: 0x8c2430,
    rows: Some(MenuRows { at: (164.0, 66.0), wide: 132.0, pitch: 24.0, gap: 0.0, foot: 165.0 }),
};

fn block(d: &mut DrawList, x: f32, y: f32, w: f32, h: f32, color: Color) {
    if w > 0.0 && h > 0.0 {
        d.rect(Rect::new(x, y, w, h), color);
    }
}

/// `rect` less what of it is in `hole`.
fn around(d: &mut DrawList, rect: Rect, hole: Rect, color: Color) {
    if !rect.overlaps(hole) {
        block(d, rect.x, rect.y, rect.w, rect.h, color);
        return;
    }
    let (top, foot) = (rect.y.max(hole.y), rect.bottom().min(hole.bottom()));
    block(d, rect.x, rect.y, rect.w, top - rect.y, color);
    block(d, rect.x, foot, rect.w, rect.bottom() - foot, color);
    block(d, rect.x, top, hole.x - rect.x, foot - top, color);
    block(d, hole.right(), top, rect.right() - hole.right(), foot - top, color);
}

fn grown(rect: Rect, by: f32) -> Rect {
    Rect::new(rect.x - by, rect.y - by, rect.w + by * 2.0, rect.h + by * 2.0)
}

/// `text` with its shade, a dark one a pixel down and right.
fn shaded(d: &mut DrawList, at: Vec2, text: &str, scale: u32, color: Color, shade: Color) {
    d.text_scaled(at + vec2(scale as f32, scale as f32), text, scale, shade);
    d.text_scaled(at, text, scale, color);
}

/// The planks of the wall, all but the window.
fn wall(d: &mut DrawList) {
    let hole = grown(GLASS, 1.0);
    around(d, Rect::new(0.0, 0.0, camera::VIEW_W, camera::VIEW_H), hole, BARK);
    for plank in 0..(camera::VIEW_H / PLANK) as i32 {
        let y = plank as f32 * PLANK;
        around(d, Rect::new(0.0, y, camera::VIEW_W, 1.0), hole, BARK_DARK);
        around(d, Rect::new(0.0, y + 1.0, camera::VIEW_W, 1.0), hole, BARK_LIGHT);
        // The grain.
        for k in 0..5 {
            let x = (k * 83 + plank * 195) % 320;
            let down = 5 + (k * 3 + plank * 15) % 7;
            let grain = Rect::new(x as f32, y + down as f32, 14.0, 1.0);
            if !grain.overlaps(PLAIN) {
                around(d, grain, hole, BARK_DARK);
            }
        }
    }
}

/// The window's frame, its bars, its curtains and its sill.
fn window(d: &mut DrawList) {
    let Rect { x, y, w, h } = GLASS;
    around(d, grown(GLASS, 6.0), GLASS, BARK_DARK);
    around(d, grown(GLASS, 5.0), GLASS, DIRT_LIGHT);
    around(d, grown(GLASS, 1.0), GLASS, BARK_DARK);
    block(d, x + (w / 2.0) - 1.0, y, 3.0, h, DIRT_LIGHT);
    block(d, x, y + (h / 2.0) - 1.0, w, 3.0, DIRT_LIGHT);
    for fold in 0..15 {
        let color = if fold % 4 == 0 { RED_DARK } else { RED };
        let (in_from, long) = (fold as f32, h - fold as f32 * 3.0);
        block(d, x + in_from, y, 1.0, long, color);
        block(d, x + w - 1.0 - in_from, y, 1.0, long, color);
    }
    block(d, x - 7.0, y - 8.0, w + 14.0, 3.0, YELLOW_DARK);
    block(d, x - 9.0, y + h + 5.0, w + 18.0, 5.0, BARK_LIGHT);
    block(d, x - 9.0, y + h + 10.0, w + 18.0, 1.0, BARK_DARK);
}

/// Under the window: the money, and the town's asks done or, in their place, a
/// slip with what the menu says.
fn under_window(world: &World, menu: &MenuView, d: &mut DrawList) {
    let money = format!("${}", world.money);
    let wide = money.len() as f32 * 8.0 + 11.0;
    let left = (UNDER - wide / 2.0).round();
    d.sprite("coin", vec2(left + 3.0, MONEY_Y + 4.0));
    shaded(d, vec2(left + 11.0, MONEY_Y), &money, 1, YELLOW, BARK_DARK);

    let Some((note, warns)) = &menu.note else {
        let asks = town_page::asks(world);
        let left = (UNDER - asks.len() as f32 * 4.0).round();
        shaded(d, vec2(left, ASKS_Y), &asks, 1, CREAM, BARK_DARK);
        return;
    };
    let Rect { x, y, w, h } = SLIP;
    block(d, x + 2.0, y + 2.0, w, h, BARK_DARK);
    block(d, x, y, w, h, if *warns { YELLOW } else { CREAM });
    block(d, x + w / 2.0 - 2.0, y - 2.0, 4.0, 4.0, RED_DARK);
    block(d, x + w / 2.0 - 2.0, y - 2.0, 3.0, 3.0, RED_LIGHT);
    let lines = crate::menu::wrap(note, SLIP_LINE);
    let top = y + ((h + 2.0 - lines.len() as f32 * 9.0) / 2.0).ceil();
    for (row, line) in lines.iter().enumerate() {
        let left = (x + w / 2.0 - line.len() as f32 * 4.0).round();
        d.text(vec2(left, top + row as f32 * 9.0), line, INK);
    }
}

/// The calendar: its rings, the day over a tree of the season, the title and
/// the season's name.
fn calendar(world: &World, menu: &MenuView, d: &mut DrawList) {
    let Rect { x, y, w, h } = grown(SHEET, 1.0);
    block(d, x + 3.0, y + 4.0, w, h, BARK_DARK);
    block(d, x, y, w, h, INK);
    d.rect(SHEET, CREAM);
    block(d, SHEET.x, SHEET.y, SHEET.w, HEAD - 2.0, RED);
    block(d, SHEET.x, SHEET.y + HEAD - 2.0, SHEET.w, 2.0, RED_DARK);
    for ring in 0..9 {
        let at = x + 12.0 + ring as f32 * 15.0;
        block(d, at, y - 3.0, 3.0, 7.0, STONE_LIGHT);
        block(d, at, y + 3.0, 3.0, 1.0, INK);
    }
    let season = seasons::now(world);
    let day = format!("Day {}", world.clock.day);
    let wide = day.len() as f32 * 16.0;
    // A day of four figures takes the tree's place.
    let tree = wide < 120.0;
    shaded(d, vec2(x + if wide < 110.0 { 10.0 } else { 6.0 }, y + 11.0), &day, 2, CREAM, RED_DARK);
    if tree {
        // The maple is the tree that shows the season, but for the pine's snow.
        let species = if season == Season::Winter { Species::Pine } else { Species::Maple };
        d.sprite(seasons::tree_sprite(species, season), vec2(x + w - 20.0, y + 32.0));
    }

    let (title, name) = (menu.title.as_str(), season.name());
    let beside = (title.len() + name.len()) as f32 * 8.0 + 24.0 <= w;
    d.text(vec2(x + if beside { 10.0 } else { 6.0 }, y + 41.0), title, WATER);
    if beside {
        d.text(vec2(x + w - 7.0 - name.len() as f32 * 8.0, y + 41.0), name, STONE);
    }
    // The sheet's corner, curled up.
    for k in 0..5 {
        let fold = k as f32;
        d.line(vec2(x + w - 10.0 + fold, y + h - 2.0), vec2(x + w - 2.0, y + h - 10.0 + fold), SNOW_SHADE);
    }
}

/// A row of the sheet, ruled off from the one over it.
fn entry(d: &mut DrawList, row: &MenuRow) {
    let [x, y, w, h] = row.at;
    let inset = (h / 8.0).floor().max(1.0);
    let words = y + ((h - 7.0) / 2.0).ceil();
    block(d, x, y, w, 1.0, SNOW_SHADE);
    if row.chosen {
        block(d, x, y + inset, w, h - inset * 2.0 + 1.0, SKIN_LIGHT);
        for (across, wide, up) in [(5.0, 2.0, 0.0), (7.0, 2.0, 1.0), (9.0, 1.0, 3.0)] {
            block(d, x + across, words + up, wide, 7.0 - up * 2.0, RED_LIGHT);
        }
    }
    let ink = if row.chosen { RED } else { INK };
    d.text(vec2(x + 14.0, words), &row.words, ink);
    if let Some(value) = &row.value {
        let value = format!("<{value}>");
        d.text(vec2(x + w - 3.0 - value.len() as f32 * 8.0, words), value, ink);
    }
}

/// The world as the window shows it, the logger clear of its bars.
pub fn seen(world: &World) -> World {
    let mut seen = world.clone();
    seen.camera = camera::through(world.player.feet(), FEET, town::map(world), GLASS);
    seen
}

pub fn draw(world: &World, menu: &MenuView, d: &mut DrawList) {
    draw::outside(&seen(world), d);
    d.camera(vec2(0.0, 0.0));
    wall(d);
    window(d);
    under_window(world, menu, d);
    calendar(world, menu, d);
    for row in &menu.rows {
        entry(d, row);
    }
}
