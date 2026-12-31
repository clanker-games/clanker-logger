//! The ending (D115): Mabel and Otto's vows at the church the logger built,
//! the town in its yard with a place left open among them. On a morning the
//! town waits (D114), a fresh `a` in the yard, or to Mabel or Otto at the
//! door, takes the place: the picture fades to the logger standing in it, the
//! bell rings three times, and everyone has a word, Rosa the last. Then two
//! pages on black, what the logger has built and the credits, and the picture
//! comes back to the yard, the clock where it stood: the game goes on.
//!
//! `a` goes to the next of it, and `b` past the words to the pages. All else
//! stands still while it plays, the clock too. A game has it once
//! (`Projects::vows`), kept by the next save, as all else is.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::folk::{Listener, Say, Spot, Talk, Who};
use crate::projects::{self, Project};
use crate::{Event, Facing, Player, World, buttons, camera, folk, hud, town};

/// What is said, in turn: each line two of the talk box's at most.
pub const LINES: [(Who, &str); 10] = [
    (Who::Mabel, "Stand with us, dear. We kept you a place by the door."),
    (Who::Otto, "Thirty years of trains. Never late. Not late today."),
    (Who::Mabel, "You were late to the first one, Otto. I waited. I'd wait again."),
    (Who::Otto, "I'd say yes again. That's the speech. That's all of it."),
    (Who::June, "The children want to cheer. Can they cheer? They're cheering!"),
    (Who::Hank, "Good church. Good beams. That's all I'm saying."),
    (Who::Nell, "Breakfast at mine, after. The whole town. Mind the hens."),
    (Who::Teo, "I looked for a bad joint all morning. There isn't one."),
    (Who::Mabel, "You'll stay a while, dear? There's no hurry. There never was."),
    (Who::Rosa, "I said this town needed timber, child. It needed you."),
];

/// The credits, a line each, an empty one a gap.
pub const CREDITS: [&str; 11] = [
    "LOGGER",
    "",
    "Made on Clanker Engine",
    "by Matthew Holmes",
    "",
    "Animal recordings",
    "Joseph Sardin (BigSoundBank)",
    "National Park Service",
    "",
    "The woods are still there.",
    "So is the town.",
];

/// The logger's place among the `church_yard` spawns, between the two at the
/// door, left open on a morning of the vows.
pub const PLACE: usize = 4;

/// The steps the last word fades out in, and the yard back in.
pub const FADE: u32 = 60;
/// The steps from the bell's last stroke to the first word.
const AFTER_BELL: u32 = 60;

/// How far past the map's foot the view goes while the words are said, so the
/// talk box covers none of the yard.
const DOWN: f32 = 56.0;

/// The tag of the pages.
pub const PAGE_TAG: &str = "ending_page";
/// Where the buildings of the first page stand.
const GROUND_Y: f32 = 112.0;

/// Where the ending is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Beat {
    /// Out of the yard as it was, and into it with the logger in their place.
    In,
    /// The bell's strokes.
    Bell,
    /// A line of `LINES`.
    Line(u32),
    /// The yard goes dark.
    Out,
    /// The page of what was built.
    Built,
    /// The credits.
    Credits,
    /// The yard comes back.
    Back,
}

/// The ending while it plays: where it is, the steps it has been there, and
/// the steps it has played.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Ending {
    pub beat: Beat,
    pub steps: u32,
    pub played: u32,
}

/// Whether a fresh `a` takes the logger's place now: on a morning the town
/// waits, Mabel and Otto at the door, the logger on foot in the yard with
/// their hands on nothing else there, or facing one of the two.
pub fn offered(world: &World) -> bool {
    let free = town::here(world)
        && !town::traveling(world)
        && !crate::truck::driving(world)
        && world.menu.is_none()
        && world.glass.is_none()
        && world.town.talk.is_none();
    if !free || !projects::vows_wait(world) || !projects::before_noon(world) {
        return false;
    }
    let there = |who: Who| (world.town.folk.iter()).any(|folk| folk.who == who && matches!(folk.goal, Spot::Vows(_)) && folk.arrived());
    if !there(Who::Mabel) || !there(Who::Otto) {
        return false;
    }
    match folk::ahead(world) {
        Some(Listener::Folk(who)) => matches!(who, Who::Mabel | Who::Otto),
        _ => projects::zone(&world.town.map, Project::Church).contains(world.player.body.rect().center()),
    }
}

/// Begins it.
pub fn begin(world: &mut World) {
    world.player.walk = 0;
    world.player.idle = 0;
    crate::tips::come(world);
    world.ending = Some(Ending { beat: Beat::In, steps: 0, played: 0 });
}

/// Whether one of its two pages waits for a press.
pub fn page_waits(world: &World) -> bool {
    world.ending.is_some_and(|ending| matches!(ending.beat, Beat::Built | Beat::Credits))
}

/// The steps it has played, for what moves by the clock, which stands still.
pub fn played(world: &World) -> u64 {
    world.ending.map_or(0, |ending| u64::from(ending.played))
}

/// One step of it, first in the world's: nothing else of the world steps but
/// the townsfolk where they stand. Returns whether it plays.
pub fn step(world: &mut World, input: &Input, events: &mut Vec<Event>) -> bool {
    let Some(mut now) = world.ending else { return false };
    let fresh = input.newly_pressed(&world.prev_input);
    let trip = world.tuning.town.fade_steps();
    let from = now.beat;
    now.steps += 1;
    now.played += 1;
    match now.beat {
        Beat::In => {
            if now.steps == trip {
                place(world);
            }
            if now.steps >= 2 * trip {
                now.beat = Beat::Bell;
            }
        }
        Beat::Bell => {
            let since = now.steps - 1;
            if since.is_multiple_of(projects::BELL_EVERY)
                && since < projects::BELL_STROKES * projects::BELL_EVERY
                && let Some(at) = projects::bell(&world.town.map)
            {
                events.push(Event::ChurchBell { x: at.x, y: at.y });
            }
            if fresh.b {
                now.beat = Beat::Out;
            } else if fresh.a || now.steps >= (projects::BELL_STROKES - 1) * projects::BELL_EVERY + AFTER_BELL {
                now.beat = Beat::Line(0);
            }
        }
        Beat::Line(line) => {
            if fresh.b || (fresh.a && line as usize + 1 >= LINES.len()) {
                now.beat = Beat::Out;
            } else if fresh.a {
                now.beat = Beat::Line(line + 1);
            }
        }
        Beat::Out if now.steps >= FADE => now.beat = Beat::Built,
        Beat::Built if fresh.a || fresh.b => now.beat = Beat::Credits,
        Beat::Credits if fresh.a || fresh.b => now.beat = Beat::Back,
        Beat::Back if now.steps >= FADE => {
            projects::keep_vows(world);
            world.ending = None;
            world.camera = camera::follow(world.player.feet(), &world.town.map);
            return true;
        }
        _ => {}
    }
    if now.beat != from {
        now.steps = 0;
        world.town.talk = None;
        match now.beat {
            Beat::Line(line) => {
                let who = LINES[line as usize].0;
                world.town.talk = Some(Talk { who, say: Say::Vows(line) });
                events.push(Event::VowsLine { line });
            }
            Beat::Built => events.push(Event::EndingPage { page: 0 }),
            Beat::Credits => events.push(Event::EndingPage { page: 1 }),
            _ => {}
        }
    }
    world.ending = Some(now);
    folk::step(world);
    let (feet, past) = (world.player.feet(), past(world));
    world.camera = camera::follow_past(feet + vec2(0.0, 4.0 * past.y), &world.town.map, past);
    true
}

/// In the dark: everyone at their spot, and the logger in their place, facing
/// the door.
fn place(world: &mut World) {
    world.town.folk = folk::settle(world, world.clock.tick);
    let cell = (world.town.map.spawns_of(projects::YARD).nth(PLACE)).expect("the church's yard has the logger's place");
    world.player = Player {
        facing: Facing::Up,
        ..Player::on_cell(&world.town.map, cell)
    };
}

/// How far the view goes past the map's edge: past its foot from the dark the
/// logger takes their place in to the one the pages come in.
pub fn past(world: &World) -> Vec2 {
    let placed = match world.ending {
        Some(Ending { beat: Beat::In, steps, .. }) => steps >= world.tuning.town.fade_steps(),
        Some(ending) => matches!(ending.beat, Beat::Bell | Beat::Line(_) | Beat::Out),
        None => false,
    };
    if placed { vec2(0.0, DOWN) } else { Vec2::ZERO }
}

/// How bright the world is through its fades, from 0 to 1.
pub fn brightness(world: &World) -> f32 {
    let Some(Ending { beat, steps, .. }) = world.ending else { return 1.0 };
    let through = (steps as f32 / FADE as f32).min(1.0);
    match beat {
        Beat::In => {
            let fade = world.tuning.town.fade_steps() as f32;
            ((steps as f32 - fade).abs() / fade).min(1.0)
        }
        Beat::Bell | Beat::Line(_) => 1.0,
        Beat::Out => 1.0 - through,
        Beat::Built | Beat::Credits => 0.0,
        Beat::Back => through,
    }
}

/// The steps since the bell's last stroke of it, while it rings.
pub fn since_stroke(world: &World) -> Option<u32> {
    let Some(Ending { beat: Beat::Bell, steps, .. }) = world.ending else { return None };
    (steps < projects::BELL_STROKES * projects::BELL_EVERY).then_some(steps % projects::BELL_EVERY)
}

/// What the keys do while it plays.
pub fn hints(world: &World) -> Vec<Hint> {
    let Some(ending) = world.ending else { return Vec::new() };
    let key = Hint::key;
    match ending.beat {
        Beat::In | Beat::Out | Beat::Back => Vec::new(),
        Beat::Bell => vec![key(buttons::B, "skip")],
        Beat::Line(_) => vec![key(buttons::A, "next"), key(buttons::B, "skip")],
        Beat::Built => vec![key(buttons::A, "next")],
        Beat::Credits => vec![key(buttons::A, "back to town")],
    }
}

/// Whether the town has nothing left to ask: the ending seen, every building
/// standing and the board bare.
pub fn nothing_to_ask(world: &World) -> bool {
    world.projects.vows.is_some()
        && Project::ALL.iter().all(|&project| projects::built(world, project))
        && crate::menu::notices(world).is_empty()
}

/// What the page of what was built counts, each with how many there are: the
/// asks done, but for the two the nursery took off the board undone, and what
/// is in the book.
pub fn counts(world: &World) -> [(&'static str, usize, usize); 3] {
    use crate::quests::Quest;
    let done = world.quests.done.len();
    let asks = Quest::ALL.into_iter().filter(|&quest| !crate::quests::closed(world, quest)).count();
    let (animals, fish) = (&crate::book::ANIMALS[..], crate::book::fishes());
    [
        ("Asks done", done, asks),
        ("Animals in the book", crate::book::count(world, animals), animals.len()),
        ("Fish in the book", crate::book::count(world, &fish), fish.len()),
    ]
}

/// `text` across the middle of the screen at `y`.
fn centered(text: &str, y: f32, color: Color, d: &mut DrawList) {
    let x = (camera::VIEW_W - 8.0 * text.len() as f32) / 2.0;
    d.text(vec2(x.round(), y), text, color).tag(PAGE_TAG, 0);
}

/// The dark under the map's foot while the view is past it, in screen space.
pub fn draw_foot(world: &World, d: &mut DrawList) {
    if past(world) == Vec2::ZERO {
        return;
    }
    let y = crate::map_rect(&world.town.map).bottom() - world.camera.y;
    d.rect(Rect::new(0.0, y, camera::VIEW_W, camera::VIEW_H - y), Color::BLACK).tag(PAGE_TAG, 1);
}

/// The page open, in screen space, under the hint bar.
pub fn draw(world: &World, d: &mut DrawList) {
    let Some(ending) = world.ending else { return };
    if !matches!(ending.beat, Beat::Built | Beat::Credits) {
        return;
    }
    d.rect(Rect::new(0.0, 0.0, camera::VIEW_W, camera::VIEW_H), Color::BLACK).tag(PAGE_TAG, 1);
    if ending.beat == Beat::Built {
        centered("WHAT YOU BUILT", 10.0, hud::KEY_COLOR, d);
        let day = format!("Day {}, {}", world.clock.day, crate::seasons::label(world));
        centered(&day, 24.0, hud::TEXT_COLOR, d);
        draw_buildings(world, d);
        for (index, (what, have, of)) in counts(world).into_iter().enumerate() {
            let line = format!("{what:<21}{have:>2} of {of}");
            d.text(vec2(48.0, 126.0 + 12.0 * index as f32), line, hud::TEXT_COLOR).tag(PAGE_TAG, 0);
        }
        return;
    }
    for (index, line) in CREDITS.iter().enumerate() {
        let color = if index == 0 || index + 2 >= CREDITS.len() { hud::KEY_COLOR } else { hud::TEXT_COLOR };
        centered(line, 12.0 + 13.0 * index as f32, color, d);
    }
}

/// The town's buildings side by side as they stand, in the order they were
/// built.
fn draw_buildings(world: &World, d: &mut DrawList) {
    let wide = |project: Project| project.zone().1.0 as f32 * 8.0;
    let gap = 8.0;
    let built: Vec<Project> = world.projects.built.iter().map(|&(project, _)| project).collect();
    let all: f32 = built.iter().map(|&project| wide(project)).sum::<f32>() + gap * built.len().saturating_sub(1) as f32;
    let mut x = ((camera::VIEW_W - all) / 2.0).round();
    d.rect(Rect::new(x - 4.0, GROUND_Y, all + 8.0, 1.0), hud::KEY_COLOR).tag(PAGE_TAG, 1);
    for project in built {
        let (sprite, frame) = projects::look(world, project);
        d.sprite(crate::seasons::sprite_now(world, sprite), vec2(x, GROUND_Y)).frame(frame).tag(PAGE_TAG, 2);
        x += wide(project) + gap;
    }
}

/// It plays only in town, with the church standing and the vows not yet kept.
pub fn check(world: &World) -> Result<(), String> {
    match world.ending {
        Some(_) if !town::here(world) => Err("the ending plays with the logger at home".to_string()),
        Some(_) if !projects::vows_wait(world) => Err("the ending plays with no vows to keep".to_string()),
        _ => Ok(()),
    }
}
