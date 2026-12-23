//! The logger: walking, facing, the frames of the walk and of a swing of the
//! axe, and the box at their feet that solid cells stop. Standing trees are solid
//! cells too (A101), so the map stops the logger at them with no check of its
//! own. What a swing does to a tree is `felling`'s, and to a trunk `bucking`'s.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::tools::{Tool, ToolsTuning};
use crate::{Tuning, map_rect};

/// The tag of the logger's sprite.
pub const PLAYER_TAG: &str = "player";

/// The box the map stops, round the feet, in whole pixels.
pub const BODY_W: i32 = 6;
pub const BODY_H: i32 = 4;

/// The first frame of each way the sprite faces; the right-facing frames, flipped,
/// face left. After each: two idle frames, then the four of the walk.
pub const DOWN_FRAMES: u32 = 0;
pub const UP_FRAMES: u32 = 6;
pub const SIDE_FRAMES: u32 = 12;
pub const IDLE_FRAMES: u32 = 2;
pub const WALK_FRAMES: u32 = 4;

/// How far each frame's head is dropped from the top of the frame: a pixel lower
/// in the second idle frame, a breath, and where a foot lands in the walk.
pub const HEAD_DROP: [i32; 18] = [
    0, 1, 0, 1, 0, 1, // down
    0, 1, 0, 1, 0, 1, // up
    0, 1, 1, 0, 1, 0, // right, and left flipped
];

/// The height of the logger's frame before its outline, and of its head.
pub const FRAME_H: f32 = 14.0;
pub const HEAD_H: f32 = 6.0;

/// The tag of the cap drawn over a tree that hides the logger.
pub const CAP_TAG: &str = "player_cap";

/// The tag of the logger's shadow.
pub const SHADOW_TAG: &str = "player_shadow";

/// The color of the body's outline in the debug layer.
const BODY_COLOR: Color = Color::LIME;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PlayerTuning {
    /// Walking speed along x or y, in whole pixels a second. 60 is one pixel a
    /// step, so the world under the camera scrolls without a hitch.
    pub speed: f32,
    /// Walking speed on a diagonal along each of x and y, in pixels a second. 60
    /// is one pixel a step on both axes, as smooth as a straight line and faster
    /// along the diagonal by the square root of two (D21). Only 60 and 30 keep an
    /// even beat: anything between moves on some steps and not others, and the
    /// world under the camera hitches.
    pub diagonal_speed: f32,
    /// Walking speeds carrying a heavy load (D23), as `speed` and
    /// `diagonal_speed`: 30 is one pixel every other step, the one slower even
    /// beat.
    pub loaded_speed: f32,
    pub loaded_diagonal_speed: f32,
    /// Steps each frame of the walk shows.
    pub walk_frame_steps: u32,
    /// Steps each frame of the idle breath shows.
    pub idle_frame_steps: u32,
}

/// The way the logger faces: the way they last walked. Also the way a tree falls.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Facing {
    Down,
    Up,
    Left,
    Right,
}

impl Facing {
    pub const ALL: [Facing; 4] = [Facing::Down, Facing::Up, Facing::Left, Facing::Right];

    /// A step that way, in columns and rows.
    pub fn delta(self) -> (i32, i32) {
        match self {
            Facing::Down => (0, 1),
            Facing::Up => (0, -1),
            Facing::Left => (-1, 0),
            Facing::Right => (1, 0),
        }
    }

    /// The way behind it.
    pub fn back(self) -> Facing {
        match self {
            Facing::Down => Facing::Up,
            Facing::Up => Facing::Down,
            Facing::Left => Facing::Right,
            Facing::Right => Facing::Left,
        }
    }

    /// Whether it lies along x.
    pub fn is_across(self) -> bool {
        matches!(self, Facing::Left | Facing::Right)
    }
}

/// What a stroke of a tool is at.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Aim {
    /// A standing tree, by its id: felling.
    Tree(u32),
    /// The cut mark on a trunk lying down: bucking.
    Mark,
    /// A sapling, by its id: chopped out (D49).
    Sapling(u32),
    /// A stump, by its id: ground away with the grinder (D49).
    Stump(u32),
}

/// A stroke of a tool under way (D34): the tool, what it is at, the steps since
/// it began, and whether it has bitten yet, which shows the strike frame.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Chop {
    pub tool: Tool,
    pub at: Aim,
    pub step: u32,
    pub struck: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Player {
    /// The box round the feet that solid cells stop, with the fraction of a pixel
    /// it has not moved yet.
    pub body: Body,
    pub facing: Facing,
    /// Steps walking, or 0 while standing.
    pub walk: u32,
    /// Steps standing, or 0 while walking.
    pub idle: u32,
    /// The way the arrows pressed on the last step, each -1, 0 or 1.
    pub way: (i32, i32),
    /// How far toward the next pixel the walk has gone, in sixtieths of a pixel,
    /// one count for both axes, so on a diagonal they step on the same frames
    /// whichever way each goes. Half a pixel when standing, so a slow walk moves
    /// on its first step.
    pub beat: u32,
    /// The swing of the axe under way, if any. The logger stands still through it.
    pub chop: Option<Chop>,
}

impl Player {
    /// The logger standing with their feet at `feet`, a whole pixel, facing down.
    pub fn standing_at(feet: (i32, i32)) -> Player {
        Player {
            body: Body::new(feet.0 - BODY_W / 2, feet.1 - BODY_H, BODY_W, BODY_H),
            facing: Facing::Down,
            walk: 0,
            idle: 0,
            way: (0, 0),
            beat: BEAT_START,
            chop: None,
        }
    }

    /// The logger standing in `cell` of `map`, their feet at its bottom middle.
    pub fn on_cell(map: &Map, cell: Cell) -> Player {
        let rect = map.cell_rect(cell);
        Player::standing_at((rect.center().x as i32, rect.bottom() as i32))
    }

    /// The point between the feet, in whole pixels: the origin of the sprite and
    /// the y the world's sprites are drawn in order of.
    pub fn feet(&self) -> Vec2 {
        vec2(
            (self.body.x + BODY_W / 2) as f32,
            (self.body.y + BODY_H) as f32,
        )
    }

    /// The frame of the sprite for the way they face, walking or standing. At
    /// work they are drawn by `pose` instead.
    pub fn frame(&self, tuning: &PlayerTuning) -> u32 {
        let first = match self.facing {
            Facing::Down => DOWN_FRAMES,
            Facing::Up => UP_FRAMES,
            Facing::Left | Facing::Right => SIDE_FRAMES,
        };
        if self.walk > 0 {
            let steps = tuning.walk_frame_steps.max(1);
            first + IDLE_FRAMES + ((self.walk - 1) / steps) % WALK_FRAMES
        } else {
            let steps = tuning.idle_frame_steps.max(1);
            first + (self.idle / steps) % IDLE_FRAMES
        }
    }
}

/// The way to face for a press of `x` and `y`, each -1, 0 or 1. On a diagonal the
/// logger keeps facing one of the two ways pressed if they already do, and
/// otherwise faces along x.
pub fn facing_for(x: f32, y: f32, now: Facing) -> Facing {
    let along_x = if x < 0.0 {
        Some(Facing::Left)
    } else if x > 0.0 {
        Some(Facing::Right)
    } else {
        None
    };
    let along_y = if y < 0.0 {
        Some(Facing::Up)
    } else if y > 0.0 {
        Some(Facing::Down)
    } else {
        None
    };
    match (along_x, along_y) {
        (Some(h), Some(v)) => {
            if now == v {
                v
            } else {
                h
            }
        }
        (Some(h), None) => h,
        (None, Some(v)) => v,
        (None, None) => now,
    }
}

/// Steps a second, so a speed in pixels a second is the sixtieths of a pixel the
/// beat gains a step.
pub const STEPS_PER_S: u32 = 60;

/// The beat standing still: half a pixel.
pub const BEAT_START: u32 = STEPS_PER_S / 2;

/// One step: walk the way the arrows press, as far as solid cells and the map's
/// edge let them, at the loaded speeds when `heavy`.
///
/// The body moves in whole pixels and the camera with it, so the speeds are set
/// for an even beat: one pixel every step along x or y, or every other step
/// loaded, and on a diagonal the same on both axes at once (D21). The walk keeps
/// its own beat, `beat`, in whole sixtieths of a pixel, and gives the map whole
/// pixels only, the same count on each axis pressed. The map's own fractions
/// round halves up, so a half-pixel step going up or left lands a frame later
/// than one going down or right: kept there, a slow diagonal up and right
/// stepped x and y on alternate frames, a staircase that shook the camera.
pub fn step(player: &mut Player, map: &Map, input: &Input, tuning: &PlayerTuning, heavy: bool) {
    let (x, y) = (input.axis_x(), input.axis_y());
    let way = (x as i32, y as i32);
    let diagonal = way.0 != 0 && way.1 != 0;
    player.way = way;
    let speed = match (diagonal, heavy) {
        (false, false) => tuning.speed,
        (true, false) => tuning.diagonal_speed,
        (false, true) => tuning.loaded_speed,
        (true, true) => tuning.loaded_diagonal_speed,
    };
    if way == (0, 0) {
        player.beat = BEAT_START;
    } else {
        player.beat += speed.round().max(0.0) as u32;
        let whole = player.beat / STEPS_PER_S;
        player.beat %= STEPS_PER_S;
        if whole > 0 {
            map.move_body(&mut player.body, vec2(x, y) * whole as f32);
        }
    }
    keep_on_map(&mut player.body, map);
    player.facing = facing_for(x, y, player.facing);
    if way == (0, 0) {
        player.walk = 0;
        player.idle = player.idle.saturating_add(1);
    } else {
        player.walk = player.walk.saturating_add(1);
        player.idle = 0;
    }
}

/// Off the map nothing is solid, so the map's edge is held here: a body pushed
/// past it is put back on it, with no fraction of a pixel left over on that axis.
pub fn keep_on_map(body: &mut Body, map: &Map) {
    let area = map_rect(map);
    let (left, top) = (area.x as i32, area.y as i32);
    let (right, bottom) = (area.right() as i32 - body.w, area.bottom() as i32 - body.h);
    if body.x < left || body.x > right {
        body.x = body.x.clamp(left, right);
        body.rem.x = 0.0;
    }
    if body.y < top || body.y > bottom {
        body.y = body.y.clamp(top, bottom);
        body.rem.y = 0.0;
    }
}

/// The poses of the logger at work, in the order of `scripts/make_work.py`
/// (D112): the first four are the axe's, the last two a saw's.
const RAISING: u32 = 0;
const RAISED: u32 = 1;
const SWINGING: u32 = 2;
const STRUCK: u32 = 3;
const HOLDING: u32 = 4;
const PUSHING: u32 = 5;
const WORK_POSES: u32 = 6;

/// How far over, the way they face to a side, and down from standing the head is
/// in each pose, facing down, up and to a side.
const WORK_HEAD: [[(i32, i32); WORK_POSES as usize]; 3] = [
    [(0, 0), (0, 0), (0, 1), (0, 2), (0, 0), (0, 1)],
    [(0, 0), (0, 0), (0, 1), (0, 2), (0, 0), (0, 0)],
    [(0, 0), (0, 0), (1, 1), (2, 2), (1, 1), (2, 1)],
];

/// The steps before its bite that the axe is on its way down, and after it that
/// it stays in the wood.
const SWING_STEPS: u32 = 3;
const BITTEN_STEPS: u32 = 6;

/// Which of down, up and to a side `facing` is, in `work.sprites`' order.
fn way(facing: Facing) -> u32 {
    match facing {
        Facing::Down => 0,
        Facing::Up => 1,
        Facing::Left | Facing::Right => 2,
    }
}

/// The pose of the stroke under way, if any. An axe goes up over the first of
/// its stroke, hangs, comes down to land on its strike step, stays in the wood
/// and is worked loose; a saw goes in to its strike and back.
pub fn pose(player: &Player, tools: &ToolsTuning) -> Option<u32> {
    let chop = player.chop?;
    let stroke = tools.stroke(chop.tool, crate::felling::job(chop.at));
    Some(match chop.tool {
        Tool::Axe => {
            let left = stroke.strike.saturating_sub(chop.step);
            if chop.struck {
                if chop.step < stroke.strike + BITTEN_STEPS { STRUCK } else { RAISING }
            } else if left <= SWING_STEPS {
                SWINGING
            } else if chop.step * 5 < stroke.strike * 2 {
                RAISING
            } else {
                RAISED
            }
        }
        _ if chop.step * 2 >= stroke.strike && chop.step < stroke.strike + (stroke.steps - stroke.strike) / 2 => PUSHING,
        _ => HOLDING,
    })
}

/// The frames that blink, facing down and facing right (D112).
pub const BLINK_FRAMES: [u32; 2] = [21, 22];

/// `frame` with its eyes shut on the steps a figure standing for `idle` steps
/// blinks: a tenth of a second every three or four, `who` putting one out of
/// step with the next. Only a standing frame facing down or to a side blinks.
pub fn blink(frame: u32, idle: u32, who: u32, shut: [u32; 2]) -> u32 {
    let beat = (idle + who * 160) % 560;
    if !(250..256).contains(&beat) && !(418..424).contains(&beat) {
        return frame;
    }
    match frame {
        DOWN_FRAMES => shut[0],
        SIDE_FRAMES => shut[1],
        _ => frame,
    }
}

/// The frames of the logger at ease, facing down (D112): the arms halfway up and
/// up in a stretch, and the brow wiped to and fro.
pub const STRETCH_FRAMES: [u32; 2] = [23, 24];
pub const BROW_FRAMES: [u32; 2] = [25, 26];

/// The steps from one stretch or wipe to the next while the logger stands idle.
pub const EASE_TURN: u32 = 900;

/// The frame of the logger at ease after standing `idle` steps with nothing in
/// hand, if they stretch or wipe their brow now: one, then the other.
pub fn ease(idle: u32) -> Option<u32> {
    let (turn, since) = (idle / EASE_TURN, idle % EASE_TURN);
    if turn == 0 {
        return None;
    }
    if turn % 2 == 1 {
        return match since {
            0..8 | 62..70 => Some(STRETCH_FRAMES[0]),
            8..62 => Some(STRETCH_FRAMES[1]),
            _ => None,
        };
    }
    (since < 64).then(|| BROW_FRAMES[(since / 11 % 2) as usize])
}

/// Whether the logger has nothing in hand and nothing under way, at ease.
pub fn at_ease(world: &crate::World) -> bool {
    !(crate::haul::hands_full(world)
        || world.menu.is_some()
        || world.fishing.is_some()
        || world.town.talk.is_some()
        || crate::glass::up(world)
        || world.cow.as_ref().is_some_and(|cow| cow.led))
}

/// The first frame of the logger stooping (D112): half way and right down, facing
/// down, up and right.
pub const STOOP_FRAMES: u32 = 27;

/// The logger, `free` if they are at ease, stooping by `stoop` (`fx::stoop`)
/// while they stand.
pub fn draw(player: &Player, tuning: &Tuning, free: bool, stoop: u32, d: &mut DrawList) {
    if let Some(pose) = pose(player, &tuning.tools) {
        d.sprite("logger_work", player.feet())
            .frame(way(player.facing) * WORK_POSES + pose)
            .flip_x(player.facing == Facing::Left)
            .tag(PLAYER_TAG, 0);
        return;
    }
    let tuning = &tuning.player;
    let standing = player.facing == Facing::Down && player.walk == 0;
    let eased = match stoop {
        1.. if player.walk == 0 => Some(STOOP_FRAMES + way(player.facing) * 2 + stoop - 1),
        _ if free && standing => ease(player.idle),
        _ => None,
    };
    d.sprite("logger", player.feet())
        .frame(eased.unwrap_or_else(|| blink(player.frame(tuning), player.idle, 0, BLINK_FRAMES)))
        .flip_x(player.facing == Facing::Left)
        .tag(PLAYER_TAG, 0);
}

/// The tag of the axe while it swings; the saw's and the chainsaw's are their
/// sprites' names, `Tool::sprite`.
pub const AXE_TAG: &str = "axe";

/// The tool, while a stroke is under way, with the logger's hands on it, posed as
/// they are (`pose`). Facing up the tool is behind the logger, so it is drawn
/// before them; facing down or to a side, after. `before` says which of the two
/// calls this is.
pub fn draw_tool(player: &Player, tools: &ToolsTuning, before: bool, d: &mut DrawList) {
    let (Some(chop), Some(pose)) = (player.chop, pose(player, tools)) else { return };
    if before != (player.facing == Facing::Up) {
        return;
    }
    // The axe has four poses a facing, and the rest the two of a saw.
    let (poses, frame) = if chop.tool == Tool::Axe { (4, pose) } else { (2, pose - HOLDING) };
    let sprite = chop.tool.sprite();
    d.sprite(sprite, player.feet())
        .frame(way(player.facing) * poses + frame)
        .flip_x(player.facing == Facing::Left)
        .tag(sprite, 0);
    if pose == SWINGING {
        d.sprite("axe_sweep", player.feet())
            .frame(way(player.facing))
            .flip_x(player.facing == Facing::Left)
            .tag(sprite, 1);
    }
}

/// How many pixels lower than standing tall the body is in the frame shown: one
/// in a breath and where a foot lands.
pub fn drop(player: &Player, tuning: &Tuning) -> f32 {
    HEAD_DROP[player.frame(&tuning.player) as usize % HEAD_DROP.len()] as f32
}

/// The box the logger's head is drawn in.
pub fn head(player: &Player, tuning: &Tuning) -> Rect {
    let feet = player.feet();
    if let Some(pose) = pose(player, &tuning.tools) {
        let (over, down) = WORK_HEAD[way(player.facing) as usize][pose as usize];
        let over = if player.facing == Facing::Left { -over } else { over };
        return Rect::new(feet.x - 4.0 + over as f32, feet.y - FRAME_H + down as f32, 8.0, HEAD_H);
    }
    Rect::new(feet.x - 4.0, feet.y - FRAME_H + drop(player, tuning), 8.0, HEAD_H)
}

/// The cap alone, where it is in the logger's frame: drawn over a tree that
/// hides the logger's head.
pub fn draw_cap(player: &Player, tuning: &Tuning, d: &mut DrawList) {
    let top = head(player, tuning);
    let side = matches!(player.facing, Facing::Left | Facing::Right);
    d.sprite("logger_cap", vec2(top.center().x, top.y + 2.0))
        .frame(u32::from(side))
        .flip_x(player.facing == Facing::Left)
        .tag(CAP_TAG, 0);
}

/// The logger's shadow on the ground under their feet: each pixel under it one
/// shade darker along its ground's ramp (A100), so it stays in the palette on
/// grass, dirt and gravel alike.
pub fn draw_shadow(player: &Player, d: &mut DrawList) {
    d.sprite("logger_shadow", player.feet())
        .blend(Blend::Darker)
        .tag(SHADOW_TAG, 0);
}

/// The body's box, in the debug layer.
pub fn draw_debug(player: &Player, d: &mut DrawList) {
    d.debug().rect_outline(player.body.rect(), BODY_COLOR);
}

/// The body is on the map and overlaps no solid cell.
pub fn check(player: &Player, map: &Map) -> Result<(), String> {
    let body = player.body;
    if let Some((cell, kind)) = (map.cells_in(body.rect()).iter())
        .find(|(cell, _)| map.is_solid(*cell))
    {
        return Err(format!(
            "the player's body at ({}, {}) overlaps the {kind} cell {cell}",
            body.x, body.y
        ));
    }
    if !map_rect(map).contains_rect(body.rect()) {
        return Err(format!(
            "the player's body at ({}, {}) is off the map",
            body.x, body.y
        ));
    }
    Ok(())
}
