//! The map screen's page of the town (D118, M16c): what the town has lost and
//! gets back with the logger's timber, from the first day on. Six plots, the
//! stage, Rosa's two homes, the market, the nursery and the church, each drawn
//! as it will stand and in the dark until it does, then lit, with the day it
//! first stood. In the page's corner, the asks done of those there are.
//!
//! It reads the world and changes nothing: every day on it is in a save
//! already, so a game under way shows its own.

use engine::prelude::*;

use crate::hud::{HUD_TAG, TEXT_COLOR};
use crate::menu::DIM_COLOR;
use crate::projects::{self, Project};
use crate::{World, seasons};

/// The id its draw commands are tagged with, under the HUD's tag.
pub const TOWN_ID: u32 = 7;
/// The first id of the darks over the plots not standing yet, each under the
/// HUD's tag at this plus its place in `Lot::ALL`.
pub const DARK_ID: u32 = 40;

/// What the town gets back, in the order it can.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lot {
    Stage,
    HomeWest,
    HomeEast,
    Market,
    Nursery,
    Church,
}

impl Lot {
    pub const ALL: [Lot; 6] = [Lot::Stage, Lot::HomeWest, Lot::HomeEast, Lot::Market, Lot::Nursery, Lot::Church];

    /// Its name on the page, short enough for its plot.
    pub fn name(self) -> &'static str {
        match self {
            Lot::Stage => "Stage",
            Lot::HomeWest | Lot::HomeEast => "Home",
            Lot::Market => "Market",
            Lot::Nursery => "Nursery",
            Lot::Church => "Church",
        }
    }

    /// The project it is, but for the market, which is Rosa's last ask.
    pub fn project(self) -> Option<Project> {
        match self {
            Lot::Stage => Some(Project::Stage),
            Lot::HomeWest => Some(Project::HomeWest),
            Lot::HomeEast => Some(Project::HomeEast),
            Lot::Market => None,
            Lot::Nursery => Some(Project::Nursery),
            Lot::Church => Some(Project::Church),
        }
    }

    /// Its plot on the screen: four along the top, and the two big ones under
    /// them.
    pub fn plot(self) -> Rect {
        let small = |index: f32| Rect::new(12.0 + 76.0 * index, 20.0, 68.0, 44.0);
        match self {
            Lot::Stage => small(0.0),
            Lot::HomeWest => small(1.0),
            Lot::HomeEast => small(2.0),
            Lot::Market => small(3.0),
            Lot::Nursery => Rect::new(12.0, 85.0, 80.0, 69.0),
            Lot::Church => Rect::new(164.0, 85.0, 80.0, 69.0),
        }
    }

    /// Where its name goes, its day on the line under: below a small plot, and
    /// to the right of a big one.
    pub fn words_at(self) -> Vec2 {
        let plot = self.plot();
        match self {
            Lot::Nursery | Lot::Church => vec2(plot.right() + 4.0, plot.y + 26.0),
            _ => vec2(plot.x, plot.bottom() + 2.0),
        }
    }
}

/// The day `lot` first stood, the market's its first market day; none before.
pub fn since(world: &World, lot: Lot) -> Option<u32> {
    match lot.project() {
        Some(project) => (world.projects.built.iter()).find(|(built, _)| *built == project).map(|&(_, day)| day),
        None => Some(world.quests.market_from).filter(|&day| day > 0 && day <= world.clock.day),
    }
}

/// What is written by `lot`: its name, and the day it first stood.
pub fn words(world: &World, lot: Lot) -> [String; 2] {
    let day = since(world, lot).map_or("Not yet".to_string(), |day| format!("Day {day}"));
    [lot.name().to_string(), day]
}

/// The page's corner: the asks done of those there are.
pub fn asks(world: &World) -> String {
    let [(_, done, of), ..] = crate::ending::counts(world);
    format!("Asks {done}/{of}")
}

/// The line along its foot.
pub fn foot(world: &World) -> &'static str {
    if Lot::ALL.into_iter().all(|lot| since(world, lot).is_some()) {
        "All of it stands on your timber."
    } else {
        "What your timber brings back to town."
    }
}

/// The sprites of `lot` as it stands, each with its frame and its left side
/// from the middle of the plot.
fn sprites(world: &World, lot: Lot) -> Vec<(&'static str, u32, f32)> {
    match lot {
        Lot::Stage => vec![(projects::SPRITE, projects::STANDING_FRAME, -24.0)],
        Lot::HomeWest => vec![(projects::LANE_HOME, 0, -20.0)],
        Lot::HomeEast => vec![(projects::LANE_HOME, 1, -20.0)],
        Lot::Market => vec![("stall", 1, -28.0), ("stall", 1, 4.0)],
        Lot::Nursery => vec![(projects::NURSERY, projects::bed(world), -36.0)],
        Lot::Church => vec![(projects::CHURCH, projects::STANDING_FRAME, -36.0)],
    }
}

/// The dark over a plot whose building does not stand yet, multiplied.
const DARK_COLOR: Color = Color::hex(0x4a5070);

/// The page, in the map screen's panel, in screen space.
pub fn draw(world: &World, d: &mut DrawList) {
    let ground = crate::overview::grass(seasons::now(world));
    for (index, lot) in Lot::ALL.into_iter().enumerate() {
        let plot = lot.plot();
        d.rect(plot, ground).tag(HUD_TAG, TOWN_ID);
        for (sprite, frame, left) in sprites(world, lot) {
            let base = vec2((plot.center().x + left).floor(), plot.bottom() - 3.0);
            d.sprite(seasons::sprite_now(world, sprite), base).frame(frame).tag(HUD_TAG, TOWN_ID);
        }
        let stands = since(world, lot).is_some();
        if !stands {
            d.rect(plot, DARK_COLOR).blend(Blend::Multiply).tag(HUD_TAG, DARK_ID + index as u32);
        }
        d.rect_outline(plot, DIM_COLOR).tag(HUD_TAG, TOWN_ID);
        for (row, line) in words(world, lot).into_iter().enumerate() {
            let color = if stands && row == 0 { TEXT_COLOR } else { DIM_COLOR };
            d.text(lot.words_at() + vec2(0.0, 9.0 * row as f32), line, color).tag(HUD_TAG, TOWN_ID);
        }
    }
    d.text(vec2(12.0, 156.0), foot(world), DIM_COLOR).tag(HUD_TAG, TOWN_ID);
}
