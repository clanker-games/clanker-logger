//! Lessons (D95): the first day's lesson, the engine's lessons (its A150) tried
//! here first. A new game asks for one thing at a time in the tips' band, with
//! an arrow over where to go: fell a pine, cut the trunk, lift a piece, carry
//! it to the warehouse's door and fill an order there. Each step is done when
//! the world shows it, so a player who knows the way is never held back, and
//! one who does a step out of order skips the ones before.
//!
//! The progress is `World::lessons`, kept in a save (`Kept::lessons`), so a
//! lesson finished is never shown again in that slot. A tip that shows takes
//! the band first, and the lesson comes back after it. The hint bar still says
//! what the buttons do where the logger stands; the lesson says what to do
//! next. `[hud] lessons` off, nothing starts and nothing shows.

use engine::lessons::Now;
use engine::prelude::*;

use crate::tips::TIP_BAR;
use crate::{World, camera, warehouse};

/// The tag of the lesson's line and its marker.
pub const LESSON_TAG: &str = "lesson";

type Step = LessonStep<World>;

/// The first day: from felling a pine to the first money.
pub const FIRST_DAY: Lesson<World> = Lesson::new(
    "first_day",
    fresh,
    &[
        Step::new("first_day_fell", "at a pine to chop it down", |w| {
            !w.stumps.is_empty() || !w.trunks.is_empty()
        })
        .key(buttons::A)
        .marker(|w| nearest_pine(w).map(Marker::Over)),
        Step::new("first_day_buck", "at the trunk to cut it in two", |w| {
            w.trunks.iter().any(|trunk| trunk.offset > 0 || !trunk.crown)
        })
        .key(buttons::A)
        .marker(|w| nearest_piece(w).map(Marker::Over)),
        Step::new("first_day_lift", "at a piece to lift it", |w| w.carry.is_some())
            .key("hold {a}")
            .marker(|w| nearest_piece(w).map(Marker::Over)),
        Step::new("first_day_stock", "Carry it to the warehouse door", |w| !w.stock.is_empty())
            .marker(|w| Some(Marker::Over(door(w)))),
        Step::new("first_day_sell", "at the door, then fill an order", |w| w.money > 0)
            .key(buttons::A)
            .marker(|w| w.menu.is_none().then(|| Marker::Over(door(w)))),
    ],
);

/// Every lesson, the one shown first first.
pub const LESSONS: &[Lesson<World>] = &[FIRST_DAY];

/// The arrow's look: the hint bar's yellow on its ink.
pub const MARKER: MarkerStyle = MarkerStyle {
    color: crate::hud::KEY_COLOR,
    shadow: crate::hud::BAND_COLOR,
    tag: (LESSON_TAG, 0),
    ..MarkerStyle::DEFAULT
};

/// A new game: the first day, nothing felled, carried, stocked, earned or
/// bought. A save from before lessons is past its first day and starts none.
fn fresh(world: &World) -> bool {
    world.clock.day == 1
        && world.money == 0
        && world.bought.is_empty()
        && world.stock.is_empty()
        && world.trunks.is_empty()
        && world.stumps.is_empty()
        && world.carry.is_none()
}

/// Whether lessons are on: the hint bar's and their own switch.
pub fn on(world: &World) -> bool {
    world.tuning.hud.hints && world.tuning.hud.lessons
}

/// Over the middle of the drop zone at the warehouse's door.
fn door(world: &World) -> Vec2 {
    let zone = warehouse::drop_zone(&world.map, world.warehouse);
    vec2(zone.center().x, zone.y)
}

/// Over the trunk of the standing pine nearest the logger, giants left out.
fn nearest_pine(world: &World) -> Option<Vec2> {
    let feet = world.player.feet();
    world
        .trees
        .iter()
        .filter(|tree| !tree.giant)
        .map(|tree| {
            let cell = world.map.cell_rect(tree.trunk);
            vec2(cell.center().x, cell.y)
        })
        .min_by(|a, b| a.distance(feet).total_cmp(&b.distance(feet)))
}

/// Over the middle of the trunk or piece lying nearest the logger, a giant's
/// log left out.
fn nearest_piece(world: &World) -> Option<Vec2> {
    let feet = world.player.feet();
    world
        .trunks
        .iter()
        .filter(|trunk| !crate::wood::too_big(trunk))
        .map(|trunk| {
            let rect = trunk.rect(&world.map);
            vec2(rect.center().x, rect.y)
        })
        .min_by(|a, b| a.distance(feet).total_cmp(&b.distance(feet)))
}

/// A step's lessons, after everything else has moved.
pub fn step(world: &mut World) {
    if !on(world) {
        return;
    }
    Lessons::step_in(world, LESSONS, |w| &mut w.lessons);
}

/// Whether something covers the band or the world: the map screen, the talk
/// box, sleep, the trip, or the town, where no lesson's step is.
fn covered(world: &World) -> bool {
    crate::overview::open(world)
        || crate::folk::talking(world)
        || crate::clock::asleep(world)
        || crate::town::traveling(world)
        || crate::town::here(world)
}

/// The step shown now, if lessons are on and nothing covers it.
pub fn now(world: &World) -> Option<Now<'static, World>> {
    if !on(world) || covered(world) {
        return None;
    }
    world.lessons.now(LESSONS)
}

/// The line shown now: the step's, unless a tip has the band.
pub fn line(world: &World) -> Option<Vec<Hint>> {
    if crate::tips::shown(world).is_some() {
        return None;
    }
    now(world).map(|now| vec![now.step.hint()])
}

/// Checks the progress and that the line fits the band.
pub fn check(world: &World) -> Result<(), String> {
    world.lessons.check(LESSONS)?;
    for lesson in LESSONS {
        for step in lesson.steps {
            let width = TIP_BAR.width_of(&[step.hint()]);
            if width > TIP_BAR.max_glyphs {
                return Err(format!("the lesson's step {:?} is wider than the band", step.name));
            }
        }
    }
    Ok(())
}

/// The marker, in the world with the camera on.
pub fn draw_marker(world: &World, d: &mut DrawList) {
    let Some(now) = now(world) else { return };
    if let Some(marker) = (now.step.marker)(world) {
        marker.draw(camera::view(world.camera), now.age, &MARKER, d);
    }
}

/// The line, in the tips' band, in screen space.
pub fn draw_line(world: &World, d: &mut DrawList) {
    let Some(hints) = line(world) else { return };
    let bar = HintBar {
        tag: (LESSON_TAG, 0),
        ..TIP_BAR
    };
    bar.draw(&hints, d);
}
