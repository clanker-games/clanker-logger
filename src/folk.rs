//! The townsfolk (D54): five people of the town, Mabel and Otto, who share a
//! home, June, Hank and Rosa, each in a home of their own on the square. Each
//! keeps a day: at home through the night, out by morning to the spots of
//! their day in turn, a bench, the old tree's shade, the well, the notice
//! board, the pond or a shopfront, and home again at dusk, their windows lit
//! while they are in. They walk the town's cells by the shortest way round
//! what is solid, at a stroll, and wait for the logger rather than walk into
//! them; the logger cannot walk through them either.
//!
//! Facing one, a fresh press of `a` talks: a box over the hint bar with their
//! name and a line, a different one each time, which `a` or `b` closes; they
//! stop and face the logger while it is open. Facing the notice board on the
//! square, `a` opens its menu of the townsfolk's asks (`quests`, D55); the one
//! who asked takes the goods or the logs when talked to with them in the
//! logger's arms (D59), a part at a time.
//!
//! The day's spots are content, here in code; the stroll's speed is
//! `[town] folk_speed`. Nothing of it is saved (D46): a load wakes at home on
//! a morning, when the town is at home too.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::player::{BODY_H, BODY_W, DOWN_FRAMES, IDLE_FRAMES, SIDE_FRAMES, STEPS_PER_S, UP_FRAMES, WALK_FRAMES};
use crate::projects::{self, Project};
use crate::quests::{self, Quest};
use crate::{Event, Facing, Menu, Store, Tab, World, seasons, town, trees};

/// The tag of a person's sprite and of their shadow, by their place in
/// `Who::ALL`.
pub const FOLK_TAG: &str = "folk";
pub const FOLK_SHADOW_TAG: &str = "folk_shadow";
/// The tag of Hank's boat out on the pond, with him in it (D57).
pub const BOAT_TAG: &str = "boat";

/// The frame of a person sitting, facing down, and how far up and right of
/// the seat in front of a bench they are drawn, onto its middle.
pub const SIT_FRAME: u32 = 18;

/// The frames that blink, facing down and facing right (D112).
pub const BLINK_FRAMES: [u32; 2] = [19, 20];
pub const SIT_UP: f32 = 7.0;
pub const SIT_RIGHT: f32 = 4.0;

/// How far ahead of the logger's feet a person may be to be talked to, and
/// how wide to either side.
const REACH: f32 = 12.0;
const REACH_SIDE: f32 = 5.0;

/// Steps a person waits for the logger in their way before they go round.
pub const WAIT: u32 = 60;

/// Steps a person stands looking one way at a spot before they may glance
/// aside, which they do two spells in five.
const GLANCE: u32 = 150;

/// The board's spawn on the town's map, and the spot before it.
pub const BOARD: &str = "board";
pub const BOARD_FRONT: &str = "board_front";


/// A person of the town.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Who {
    Mabel,
    Otto,
    June,
    Hank,
    Rosa,
    /// June's old pupil, back to farm (D88, M18b): in the west home down the
    /// lane the morning after it stands.
    Nell,
    /// Rosa's grandchild, a carpenter: in the east home down the lane.
    Teo,
}

impl Who {
    pub const ALL: [Who; 7] = [Who::Mabel, Who::Otto, Who::June, Who::Hank, Who::Rosa, Who::Nell, Who::Teo];

    /// Their name, at the top of the talk box.
    pub fn name(self) -> &'static str {
        match self {
            Who::Mabel => "Mabel",
            Who::Otto => "Otto",
            Who::June => "June",
            Who::Hank => "Hank",
            Who::Rosa => "Rosa",
            Who::Nell => "Nell",
            Who::Teo => "Teo",
        }
    }

    /// Their face in `faces.sprites`.
    pub fn face(self) -> &'static str {
        match self {
            Who::Mabel => "face_mabel",
            Who::Otto => "face_otto",
            Who::June => "face_june",
            Who::Hank => "face_hank",
            Who::Rosa => "face_rosa",
            Who::Nell => "face_nell",
            Who::Teo => "face_teo",
        }
    }

    /// Their sprite in `folk.sprites`.
    pub fn sprite(self) -> &'static str {
        match self {
            Who::Mabel => "mabel",
            Who::Otto => "otto",
            Who::June => "june",
            Who::Hank => "hank",
            Who::Rosa => "rosa",
            Who::Nell => "nell",
            Who::Teo => "teo",
        }
    }

    /// Their home, from 0 to 5: the spawn `home_1` to `home_6`. Mabel and Otto
    /// share the first; the last two are down the lane (D88).
    pub fn home(self) -> usize {
        match self {
            Who::Mabel | Who::Otto => 0,
            Who::June => 1,
            Who::Hank => 2,
            Who::Rosa => 3,
            Who::Nell => 4,
            Who::Teo => 5,
        }
    }

    /// Their day on an ordinary day, before anything their asks change: from
    /// each time, in seconds from morning, the spot they go to, until the next.
    /// `day` makes the day they keep.
    pub fn usual(self) -> &'static [(f32, Spot)] {
        match self {
            Who::Mabel => &[
                (0.0, Spot::Home),
                (30.0, Spot::Board),
                (120.0, Spot::Seat(0)),
                (300.0, Spot::Door(Store::Goods)),
                (420.0, Spot::Shade),
                (590.0, Spot::Home),
            ],
            Who::Otto => &[
                (0.0, Spot::Home),
                (45.0, Spot::Well),
                (200.0, Spot::Door(Store::Hardware)),
                (330.0, Spot::Seat(2)),
                (500.0, Spot::Board),
                (595.0, Spot::Home),
            ],
            Who::June => &[
                (0.0, Spot::Home),
                (20.0, Spot::Shade),
                (150.0, Spot::Door(Store::Farm)),
                (280.0, Spot::Seat(1)),
                (480.0, Spot::Well),
                (600.0, Spot::Home),
            ],
            Who::Hank => &[
                (0.0, Spot::Home),
                (10.0, Spot::Pond),
                (360.0, Spot::Well),
                (480.0, Spot::Door(Store::Garage)),
                (610.0, Spot::Home),
            ],
            Who::Rosa => &[
                (0.0, Spot::Home),
                (60.0, Spot::Seat(1)),
                (260.0, Spot::Shade),
                (420.0, Spot::Door(Store::Goods)),
                (560.0, Spot::Seat(1)),
                (620.0, Spot::Home),
            ],
            Who::Nell => &[
                (0.0, Spot::Home),
                (40.0, Spot::Door(Store::Farm)),
                (150.0, Spot::Board),
                (300.0, Spot::Door(Store::Garage)),
                (470.0, Spot::Door(Store::Hardware)),
                (585.0, Spot::Home),
            ],
            Who::Teo => &[
                (0.0, Spot::Home),
                (25.0, Spot::Door(Store::Hardware)),
                (195.0, Spot::Seat(2)),
                (320.0, Spot::Seat(0)),
                (450.0, Spot::Door(Store::Farm)),
                (590.0, Spot::Home),
            ],
        }
    }

    /// Their day on market day (D57), out on the square from morning to dusk.
    pub fn market(self) -> &'static [(f32, Spot)] {
        match self {
            Who::Mabel => &[
                (0.0, Spot::Home),
                (30.0, Spot::Stall(1)),
                (250.0, Spot::Seat(0)),
                (420.0, Spot::Stall(1)),
                (590.0, Spot::Home),
            ],
            Who::Otto => &[
                (0.0, Spot::Home),
                (45.0, Spot::Well),
                (200.0, Spot::Seat(2)),
                (420.0, Spot::Shade),
                (595.0, Spot::Home),
            ],
            Who::June => &[
                (0.0, Spot::Home),
                (20.0, Spot::Shade),
                (250.0, Spot::SquareSeat),
                (420.0, Spot::Well),
                (600.0, Spot::Home),
            ],
            Who::Hank => &[
                (0.0, Spot::Home),
                (10.0, Spot::Board),
                (250.0, Spot::Stall(1)),
                (420.0, Spot::Seat(2)),
                (610.0, Spot::Home),
            ],
            Who::Rosa => &[
                (0.0, Spot::Home),
                (60.0, Spot::Stall(0)),
                (420.0, Spot::Seat(1)),
                (620.0, Spot::Home),
            ],
            Who::Nell => &[
                (0.0, Spot::Home),
                (40.0, Spot::Door(Store::Farm)),
                (250.0, Spot::Board),
                (420.0, Spot::Seat(0)),
                (585.0, Spot::Home),
            ],
            Who::Teo => &[
                (0.0, Spot::Home),
                (25.0, Spot::Door(Store::Hardware)),
                (250.0, Spot::Well),
                (420.0, Spot::Door(Store::Goods)),
                (590.0, Spot::Home),
            ],
        }
    }

    /// What they say, a line a time, round and round (`docs/townsfolk.md`),
    /// each with the ask it hints at, if any: once that ask is done, the line
    /// gives way to the one remembering it.
    pub fn lines(self) -> &'static [(&'static str, Option<Quest>)] {
        match self {
            Who::Mabel => &[
                ("Morning, dear! Otto says you're the one felling pines out east.", None),
                ("My roses want a proper fence. Fence posts, that's what I need.", Some(Quest::Fence)),
                ("Kneeling in the beds is hard on me now. A little stool would do.", Some(Quest::Kneeler)),
                ("I taught every child in this town their letters. June too, bless her.", None),
                ("Are you eating, dear? Felling trees on an empty stomach. Honestly.", None),
                ("Otto and I have lived on this square forty years. It was busier once.", None),
                ("I read the board first thing. Somebody has to know what's going on!", None),
                ("Otto thinks I don't know he's up to something. Forty years, dear.", Some(Quest::Porch)),
            ],
            Who::Otto => &[
                ("A train every three minutes, like clockwork. I drove them once.", None),
                ("Thirty years on the log line. Never late. Not once.", None),
                ("That bridge south over the river? Two thousand to mend, they say.", None),
                ("Maple grows past the river. Twice the pay of pine, and heavy with it.", None),
                ("Mabel keeps on about a fence. Don't tell her I told you.", Some(Quest::Fence)),
                ("Forty years wed come spring. A man ought to mark that, I'd say.", Some(Quest::Porch)),
                ("This square wants a clock. I've the works in a drawer. Need a post.", Some(Quest::Clock)),
                ("Hank says trucks beat trains. Hank says a lot of things.", None),
            ],
            Who::June => &[
                ("The children counted eleven birds this morning!", None),
                ("A birdhouse by every door. That's my dream for this town.", Some(Quest::Doors)),
                ("Mabel taught me my letters. Now I teach the little ones. Funny, that.", None),
                ("Do you hear the owl at night, out in your woods?", None),
                ("Have you seen a fox out there? Red, with a white tip to its tail?", None),
                ("My pupils sit on the floor. Stools would be a luxury. A lovely one!", Some(Quest::School)),
                ("Lessons under the old tree, in summer. Wouldn't that be something?", Some(Quest::School)),
                ("The hardware store has a bow saw. Twice as quick as an axe.", None),
            ],
            Who::Hank => &[
                ("Fish aren't biting. Never are, but I come every morning.", None),
                ("A cow wades the ford fine. A truck won't, mind.", None),
                ("A chainsaw would make short work of those pines of yours.", None),
                ("This pond's deeper than it looks. Don't ask how I know.", None),
                ("Ran the garage thirty years. Miss the grease. Not the hours.", None),
                ("Bank's wet. A man could use a stool out here. Just saying.", Some(Quest::PondStool)),
                ("Had a boat once. Maple, she was. Rowed like a dream.", Some(Quest::Boat)),
                ("Otto and his trains. Never needed a timetable for a truck.", None),
            ],
            Who::Rosa => &[
                ("This square had a market once. Wagons from three valleys.", Some(Quest::Market)),
                (HOPE, None),
                ("Sit a while. The bench is warm in the afternoon.", None),
                ("Three benches for a square that once sat a hundred. Hm.", Some(Quest::Bench)),
                ("My mother sold apples from a maple stall. Forty years, child.", None),
                ("A town is its people and its wood. We've still the people.", None),
                ("Mabel reads that board like scripture. Give her news to read.", None),
                ("Hank was a wild boy. Ask him about the pond. He'll go red.", None),
            ],
            Who::Nell => &[
                ("I went off to the city at eighteen. Came back for the soil.", None),
                ("June taught me to read under that tree. Now look at her.", None),
                ("A farmhouse wants a table. A big one, for the whole lane.", Some(Quest::NellTable)),
                ("I'll keep hens down the lane. Fence posts first, mind.", Some(Quest::NellPosts)),
                ("The farm store sells me seed. I sell it eggs. Fair trade.", None),
                ("Mabel still corrects my letters. I'm thirty-one!", None),
                ("You can hear your saw from the lane, you know. All day.", None),
                ("Teo hums when they work. Badly. I don't mind it.", None),
            ],
            Who::Teo => &[
                ("Gran wrote every week. Come home, she said. So I did.", None),
                ("I make things. Doors, frames, the odd cradle. Wood's wood.", None),
                ("My workshop wants chairs I didn't make. Long story.", Some(Quest::TeoChairs)),
                ("Bring me pine, 4 m, and I'll show you a proper joint.", Some(Quest::TeoLogs)),
                ("Your bench at the square has a wobble. I won't tell.", None),
                ("Gran says I've my grandfather's hands. Never met him.", None),
                ("Otto times my sawing against the train. I'm faster.", None),
                ("Nell's hens woke me at five. I'll build them a coop. Quiet.", None),
            ],
        }
    }

    /// What they say first on a market day (D57).
    pub fn market_line(self) -> &'static str {
        match self {
            Who::Mabel => "Market day, dear! The whole town out on the square. Honestly!",
            Who::Otto => "Market day. Opened at nine sharp. I checked the clock.",
            Who::June => "Market day! The children are selling the eggs they found!",
            Who::Hank => "Market day. Nothing to sell. Came for the company. Don't tell.",
            Who::Rosa => "Market day, child. The store pays half again for goods today.",
            Who::Nell => "Market day! Eggs, two dozen. Mabel bought them all. Of course.",
            Who::Teo => "Market day. I brought a spoon I carved. Sold it in a minute.",
        }
    }
}

/// `who`'s day today: on market day their market day (D57); otherwise their
/// usual day with what their asks and others' have changed: June teaches
/// under the old tree once it has its stools, Otto checks the clock against
/// the train once it stands, Hank sits on his stool by the pond, then fishes
/// from his jetty, and some mornings rows out in his boat, and sits on Rosa's
/// fourth bench in the afternoon, and Mabel sits on Otto's bench by the roses
/// on her way home, and with Otto on their porch at dusk once it has its
/// chairs. On a church morning (D88, M18d) everyone is at the church first
/// (`church`). The first is home, at morning; the last home, at dusk. No two
/// people are bound for one spot at once. Someone yet to move in down the lane
/// (D88) keeps to the home that is not yet there, unseen.
pub fn day(world: &World, who: Who) -> Vec<(f32, Spot)> {
    if !projects::moved_in(world, who) {
        return vec![(0.0, Spot::Home)];
    }
    let done = |quest| quests::done(world, quest);
    if quests::market_day(world) {
        let mut day = who.market().to_vec();
        for (_, spot) in &mut day {
            *spot = match *spot {
                Spot::Shade if who == Who::June && done(Quest::School) => Spot::School,
                Spot::Well if who == Who::Otto && done(Quest::Clock) => Spot::ClockSide,
                other => other,
            };
        }
        return show(world, who, church(world, who, day));
    }
    let mut day: Vec<(f32, Spot)> = Vec::new();
    for &(at, spot) in who.usual() {
        let spot = match spot {
            Spot::Shade if who == Who::June && done(Quest::School) => Spot::School,
            Spot::Well if who == Who::Otto && done(Quest::Clock) => Spot::ClockSide,
            Spot::Pond if done(Quest::Boat) && boat_day(world) => Spot::Boat,
            Spot::Pond if done(Quest::Jetty) => Spot::Jetty,
            Spot::Pond if done(Quest::PondStool) => Spot::Stool,
            Spot::Well if who == Who::Hank && done(Quest::Bench) => Spot::SquareSeat,
            Spot::Home if at > 0.0 && matches!(who, Who::Mabel | Who::Otto) => {
                if who == Who::Mabel && done(Quest::Garden) {
                    day.push((if done(Quest::Porch) { 520.0 } else { 540.0 }, Spot::Garden));
                }
                if done(Quest::Porch) {
                    day.push((580.0, Spot::Porch(who as u8)));
                    day.push((PORCH_UNTIL, Spot::Home));
                    continue;
                }
                Spot::Home
            }
            other => other,
        };
        day.push((at, spot));
    }
    show(world, who, church(world, who, day))
}

/// `day` as `who` keeps it on the church's morning (D88, M18d): from
/// `CHURCH_FROM` they stand at its yard, or Mabel and Otto at its door the
/// mornings of their vows, and from `projects::church_until` go where the day
/// would have had them by then.
fn church(world: &World, who: Who, mut day: Vec<(f32, Spot)>) -> Vec<(f32, Spot)> {
    if !projects::church_day(world) {
        return day;
    }
    let (from, until) = (projects::CHURCH_FROM, projects::church_until(world));
    let after = (day.iter().rev()).find(|&&(at, _)| at <= until).map_or(Spot::Home, |&(_, spot)| spot);
    day.retain(|&(at, _)| at < from || at > until);
    day.push((from, projects::church_spot(world, who)));
    day.push((until, after));
    day.sort_by(|a, b| a.0.total_cmp(&b.0));
    day
}

/// `day` as `who` keeps it on a show night at the stage (D88): what they
/// would do from the show's start gives way to their place at it, and home
/// after.
fn show(world: &World, who: Who, mut day: Vec<(f32, Spot)>) -> Vec<(f32, Spot)> {
    if projects::show_night(world) {
        day.retain(|&(at, _)| at < projects::SHOW_FROM);
        day.push((projects::SHOW_FROM, projects::show_spot(who)));
        day.push((projects::SHOW_UNTIL, Spot::Home));
    }
    day
}

/// When Mabel and Otto go in from their porch, well into dusk.
pub const PORCH_UNTIL: f32 = 645.0;

/// Whether this is one of the mornings Hank rows out in his boat (D57), one in
/// three by a hash of the day.
pub fn boat_day(world: &World) -> bool {
    quests::done(world, Quest::Boat) && trees::hash(world.clock.day, 7).is_multiple_of(3)
}

/// Where a person spends part of their day.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Spot {
    /// Their home: in at the door, unseen.
    Home,
    /// On a bench, by its place among the `seat` spawns.
    Seat(u8),
    /// Under the old tree.
    Shade,
    /// By the well.
    Well,
    /// Reading the notice board.
    Board,
    /// On the path into the pond.
    Pond,
    /// Before a shopfront's window, beside its door.
    Door(Store),
    /// On Otto's bench by the roses (D57).
    Garden,
    /// On a porch chair by the red home, Mabel's 0 and Otto's 1.
    Porch(u8),
    /// Teaching amid the stools under the old tree.
    School,
    /// On Hank's stool by the pond.
    Stool,
    /// At the end of the jetty.
    Jetty,
    /// Out in the boat: they board it at the jetty's end and are drawn in it
    /// out on the pond.
    Boat,
    /// On Rosa's fourth bench.
    SquareSeat,
    /// Before the clock.
    ClockSide,
    /// Before a market stall, by its place among the `stall_front` spawns.
    Stall(u8),
    /// Up on the stage, on a show night (D88).
    Stage,
    /// On a bench before the stage, by its place among the `stage_seat`
    /// spawns.
    StageSeat(u8),
    /// Standing before the stage, by its place among the `audience` spawns.
    Audience(u8),
    /// Standing in the church's yard on its morning (M18d), by their place
    /// among the `church_yard` spawns.
    Yard(u8),
    /// Before the church's door the morning of the vows, Mabel's 0 and
    /// Otto's 1, facing each other.
    Vows(u8),
}

impl Spot {
    /// The way they face there.
    pub fn facing(self) -> Facing {
        match self {
            Spot::Seat(_)
            | Spot::Shade
            | Spot::Pond
            | Spot::Garden
            | Spot::Porch(_)
            | Spot::School
            | Spot::Stool
            | Spot::Jetty
            | Spot::Boat
            | Spot::SquareSeat
            | Spot::Stage
            | Spot::StageSeat(_) => Facing::Down,
            Spot::Home
            | Spot::Well
            | Spot::Board
            | Spot::Door(_)
            | Spot::ClockSide
            | Spot::Stall(_)
            | Spot::Audience(_)
            | Spot::Yard(_) => Facing::Up,
            Spot::Vows(0) => Facing::Right,
            Spot::Vows(_) => Facing::Left,
        }
    }

    /// How far right they are drawn sitting there, onto the middle of what
    /// they sit on, if they sit: a bench's two cells, or a chair's or a
    /// stool's one.
    pub fn sits(self) -> Option<f32> {
        match self {
            Spot::Seat(_) | Spot::Garden | Spot::SquareSeat | Spot::StageSeat(_) => Some(SIT_RIGHT),
            Spot::Porch(_) | Spot::Stool => Some(0.0),
            _ => None,
        }
    }
}

/// One of the townsfolk.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Folk {
    pub who: Who,
    /// The point between their feet, in whole pixels, as the logger's.
    pub feet: (i32, i32),
    pub facing: Facing,
    /// At home, unseen.
    pub inside: bool,
    /// The spot they are bound for, or at.
    pub goal: Spot,
    /// The cells still to walk through to it, the next first.
    pub path: Vec<Cell>,
    /// Steps walking, or 0 while standing; steps standing, or 0 while walking.
    pub walk: u32,
    pub idle: u32,
    /// How far toward the next pixel the stroll has gone, in sixtieths, as the
    /// logger's beat.
    pub beat: u32,
    /// Times they have been talked to today, which picks the next line.
    pub heard: u32,
    /// Steps they have waited for the logger in their way, until they go
    /// round.
    pub waited: u32,
}

impl Folk {
    /// The box round their feet, the logger's size.
    pub fn body(&self) -> Rect {
        body_at(self.feet)
    }

    /// Whether they are at their spot, out of doors, with nowhere left to
    /// walk.
    pub fn arrived(&self) -> bool {
        self.path.is_empty() && !self.inside
    }

    /// Whether they sit, at a seat with nowhere left to walk.
    pub fn sitting(&self) -> bool {
        self.goal.sits().is_some() && self.arrived()
    }

    /// Whether they are out in the boat (D57): drawn in it out on the pond, and
    /// neither talked to nor in the logger's way.
    pub fn afloat(&self) -> bool {
        self.goal == Spot::Boat && self.arrived()
    }

    /// Whether they are about the town where the logger can meet them: out
    /// of doors and not out in the boat.
    pub fn about(&self) -> bool {
        !self.inside && !self.afloat()
    }

    /// The frame of their sprite, as the logger's: the way they face, then
    /// the idle breath or the walk.
    pub fn frame(&self, walk_steps: u32, idle_steps: u32) -> u32 {
        if self.sitting() {
            return SIT_FRAME;
        }
        let first = match self.facing {
            Facing::Down => DOWN_FRAMES,
            Facing::Up => UP_FRAMES,
            Facing::Left | Facing::Right => SIDE_FRAMES,
        };
        if self.walk > 0 {
            first + IDLE_FRAMES + ((self.walk - 1) / walk_steps.max(1)) % WALK_FRAMES
        } else {
            first + (self.idle / idle_steps.max(1)) % IDLE_FRAMES
        }
    }
}

/// The box round feet at `feet`.
fn body_at(feet: (i32, i32)) -> Rect {
    Rect::new(
        (feet.0 - BODY_W / 2) as f32,
        (feet.1 - BODY_H) as f32,
        BODY_W as f32,
        BODY_H as f32,
    )
}

/// What the logger talks to: a person, the notice board, or the sign on a lot
/// of the town's (D99).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Listener {
    Folk(Who),
    Board,
    Lot(Project),
    /// The door of the home of `who`, the logger before it facing it with
    /// what an ask of theirs taken wants in their hands: it is left there for
    /// them, as the truck's bed is unloaded at it, whether they are in or out.
    Door(Who),
}

/// What someone says in the talk box.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Say {
    /// A line of their talk, an index into `lines`.
    Line(u32),
    /// What they are still hoping for, an ask of theirs taken (D55).
    Waiting(Quest),
    /// Their thanks, taking the goods of an ask.
    Thanks(Quest),
    /// How much of an ask they have now, taking a part of it (D59).
    Given(Quest),
    /// Their thanks, the last part of a project of the town brought (D88).
    Framed(Project),
    /// What the sign on a lot of the town's reads (D99): no one's words, the
    /// box's `who` the one who speaks for it.
    Sign(Project),
    /// What of an ask was left by its giver's door, the box's `who`.
    Left(Quest),
    /// A line of the ending's (D115), an index into `ending::LINES`.
    Vows(u32),
}

/// The talk box, while it is open: who, and what they said.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Talk {
    pub who: Who,
    pub say: Say,
}

impl Talk {
    /// The name at the top of the box.
    pub fn title(self) -> &'static str {
        match self.say {
            Say::Sign(_) => "Sign",
            Say::Left(_) => "By the door",
            _ => self.who.name(),
        }
    }

    /// Whether someone is saying it, and so stands and faces the logger: not
    /// a sign's words.
    pub fn spoken(self) -> bool {
        !matches!(self.say, Say::Sign(_))
    }

    /// What is said, in the box's lines: a sign's as it packs them, anything
    /// else wrapped at spaces.
    pub fn lines(self, world: &World) -> Vec<String> {
        match self.say {
            Say::Sign(project) => projects::sign(world, project),
            _ => wrap(&self.text(world), BOX_COLUMNS),
        }
    }

    /// What is said.
    pub fn text(self, world: &World) -> String {
        match self.say {
            Say::Line(line) => {
                let lines = lines(world, self.who);
                lines[line as usize % lines.len()].to_string()
            }
            Say::Waiting(quest) => quest.waiting().to_string(),
            Say::Thanks(quest) => quest.thanks().to_string(),
            Say::Given(quest) => {
                let (given, count) = (quests::given(world, quest), quest.wants().1);
                format!("Thank you! That's {given} of {count}. The rest when you can.")
            }
            Say::Framed(project) => project.thanks().to_string(),
            Say::Sign(project) => projects::sign(world, project).join(" "),
            Say::Vows(line) => crate::ending::LINES[line as usize].1.to_string(),
            Say::Left(quest) if quests::done(world, quest) => {
                format!("Left for {}, the last of it. The pay was under the mat.", self.who.name())
            }
            Say::Left(quest) => {
                let (given, count) = (quests::given(world, quest), quest.wants().1);
                format!("Left for {}: that's {given} of {count}.", self.who.name())
            }
        }
    }
}

/// The lines of `who`'s talk: on a show night theirs for it first (D88), and
/// on the church's morning theirs for it (M18d), before the show's on the
/// morning of the vows, Mabel's and Otto's that there is another once an
/// afternoon comes the logger was not at them (D114), and
/// what they hope for of a project of the town taken that they speak for, and
/// on market day theirs for it (D57); then their own, but those hinting at an
/// ask done (D57); then one remembering each ask of theirs done (D55) and
/// each project of the town they asked for standing (D88).
pub fn lines(world: &World, who: Who) -> Vec<&'static str> {
    let mut lines = Vec::new();
    if projects::vows_wait(world) && !projects::before_noon(world) {
        lines.extend(projects::waiting_line(who));
    } else if projects::vows_day(world) {
        lines.push(projects::church_line(world, who));
    }
    if projects::show_night(world) {
        lines.push(projects::show_line(who));
    }
    if projects::church_day(world) && !projects::vows_day(world) {
        lines.push(projects::church_line(world, who));
    }
    if let Some(project) = world.projects.taken
        && project.speaker() == who
    {
        lines.push(project.waiting());
    }
    if quests::market_day(world) {
        lines.push(who.market_line());
    }
    for &(line, hint) in who.lines() {
        if !hint.is_some_and(|quest| quests::done(world, quest)) {
            // Rosa's hope for the town, once it has come true (D115).
            let come_true = line == HOPE && world.projects.vows.is_some();
            lines.push(if come_true { HOPE_COME_TRUE } else { line });
        }
    }
    lines.extend(quests::remembered(world, who));
    lines.extend(projects::remembered(world, who));
    lines
}

/// The feet of someone standing in `cell`, as `Player::on_cell` puts them.
pub fn feet_in(map: &Map, cell: Cell) -> (i32, i32) {
    let rect = map.cell_rect(cell);
    (rect.center().x as i32, rect.bottom() as i32)
}

/// The cell feet at `feet` stand in.
fn cell_of(map: &Map, feet: (i32, i32)) -> Option<Cell> {
    map.cell_at(vec2(feet.0 as f32, feet.1 as f32 - 1.0))
}

/// The cell before a home's door: its spawn is the bottom-left of its
/// footprint, 5 cells wide, and its door is in the middle of its front.
pub fn home_door(map: &Map, home: usize) -> Cell {
    let spawn = format!("home_{}", home + 1);
    let cell = (map.spawns_of(&spawn).next()).unwrap_or_else(|| panic!("town.map has a `{spawn}`"));
    Cell::new(cell.col + 2, cell.row + 1)
}

/// The cell of a spot on the town's map, for `who`.
pub fn spot_cell(map: &Map, who: Who, spot: Spot) -> Cell {
    let first = |name: &str, nth: usize| {
        (map.spawns_of(name).nth(nth)).unwrap_or_else(|| panic!("town.map has a `{name}` {nth}"))
    };
    match spot {
        Spot::Home => home_door(map, who.home()),
        Spot::Seat(index) => first("seat", index as usize),
        Spot::Shade => first("shade", 0),
        Spot::Well => first("well_side", 0),
        Spot::Board => first(BOARD_FRONT, 0),
        Spot::Pond => first("pond_side", 0),
        Spot::Garden => first("garden_seat", 0),
        Spot::Porch(index) => first("porch", index as usize),
        Spot::School => first("school", 0),
        Spot::Stool => first("stool_side", 0),
        Spot::Jetty | Spot::Boat => (map.spawns_of("jetty").last()).expect("town.map has a `jetty`"),
        Spot::SquareSeat => first("square_seat", 0),
        Spot::ClockSide => first("clock_side", 0),
        Spot::Stall(index) => first("stall_front", index as usize),
        Spot::Stage => first(projects::SIDE, 0),
        Spot::StageSeat(index) => first(projects::SEAT, index as usize),
        Spot::Audience(index) => first(projects::AUDIENCE, index as usize),
        Spot::Yard(index) => first(projects::YARD, index as usize),
        Spot::Vows(index) => first(projects::VOWS, index as usize),
        Spot::Door(store) => {
            // Before the shopfront's first window, a cell left of its door.
            let cell = first(store.spawn(), 0);
            Cell::new(cell.col + 1, cell.row + 1)
        }
    }
}

/// Where `who` is bound at `tick` of today.
pub fn goal_at(world: &World, who: Who, tick: u32) -> Spot {
    let seconds = tick as f32 / STEPS_PER_S as f32;
    let mut goal = Spot::Home;
    for (from, spot) in day(world, who) {
        if seconds >= from {
            goal = spot;
        }
    }
    goal
}

/// The shortest way over the cells that are not solid from `from` to `to`,
/// both included, each a neighbor of the last; empty if there is none. The
/// neighbors are tried in one order, so the way is the same every time.
pub fn route(map: &Map, from: Cell, to: Cell) -> Vec<Cell> {
    route_round(map, from, to, &[])
}

/// `route`, kept off the cells `avoid` overlaps, such as the logger's and the
/// truck's.
pub fn route_round(map: &Map, from: Cell, to: Cell, avoid: &[Rect]) -> Vec<Cell> {
    let (w, h) = (map.width(), map.height());
    let index = |cell: Cell| (cell.row * w + cell.col) as usize;
    let mut came: Vec<Option<Cell>> = vec![None; (w * h) as usize];
    let mut seen = vec![false; (w * h) as usize];
    let mut queue = std::collections::VecDeque::new();
    seen[index(from)] = true;
    queue.push_back(from);
    while let Some(cell) = queue.pop_front() {
        if cell == to {
            let mut way = vec![cell];
            let mut at = cell;
            while let Some(back) = came[index(at)] {
                way.push(back);
                at = back;
            }
            way.reverse();
            return way;
        }
        let (col, row) = (cell.col as i64, cell.row as i64);
        for (dc, dr) in [(0, -1), (1, 0), (0, 1), (-1, 0)] {
            let (c, r) = (col + dc, row + dr);
            if c < 0 || r < 0 || c >= w as i64 || r >= h as i64 {
                continue;
            }
            let next = Cell::new(c as u32, r as u32);
            let kept_off = avoid.iter().any(|&rect| map.cell_rect(next).overlaps(rect));
            if seen[index(next)] || map.is_solid(next) || kept_off {
                continue;
            }
            seen[index(next)] = true;
            came[index(next)] = Some(cell);
            queue.push_back(next);
        }
    }
    Vec::new()
}

/// The town's people as the day has them at `tick`: at home, or already at
/// the spot they are bound for. For a new world, and each morning.
pub fn settle(world: &World, tick: u32) -> Vec<Folk> {
    let map = &world.town.map;
    (Who::ALL.into_iter())
        .map(|who| {
            let goal = goal_at(world, who, tick);
            let cell = spot_cell(map, who, goal);
            Folk {
                who,
                feet: feet_in(map, cell),
                facing: goal.facing(),
                inside: goal == Spot::Home,
                goal,
                path: Vec::new(),
                walk: 0,
                idle: 0,
                beat: STEPS_PER_S / 2,
                heard: 0,
                waited: 0,
            }
        })
        .collect()
}

/// Rosa's line of what the town needs, and what it is after the ending (D115).
pub const HOPE: &str = "The town needs timber to grow again. Maybe you're the one.";
pub const HOPE_COME_TRUE: &str = "The town needed timber, child. It needed you more.";

/// The box ahead of the logger's feet that a person must be in to be talked to.
fn reach(world: &World) -> Rect {
    let feet = world.player.feet();
    let (w, h) = (2.0 * REACH_SIDE, REACH);
    match world.player.facing {
        Facing::Up => Rect::new(feet.x - REACH_SIDE, feet.y - BODY_H as f32 - h, w, h),
        Facing::Down => Rect::new(feet.x - REACH_SIDE, feet.y, w, h),
        Facing::Left => Rect::new(feet.x - BODY_W as f32 / 2.0 - h, feet.y - BODY_H as f32 - REACH_SIDE + 2.0, h, w),
        Facing::Right => Rect::new(feet.x + BODY_W as f32 / 2.0, feet.y - BODY_H as f32 - REACH_SIDE + 2.0, h, w),
    }
}

/// The board's front, where the logger reads it facing up: the two cells
/// below it.
pub fn board_front(map: &Map) -> Rect {
    let cell = (map.spawns_of(BOARD).next()).expect("town.map has a board");
    let rect = map.cell_rect(Cell::new(cell.col, cell.row + 1));
    Rect::new(rect.x, rect.y, 2.0 * rect.w, rect.h)
}

/// What a fresh `a` would talk to in town, if anything: the nearest person
/// out of doors ahead of the logger, or the board they face, or else the sign
/// of the lot in whose zone they stand (D99), unless `a` there is the parked
/// truck's or would bring what they hold to the project taken.
pub fn ahead(world: &World) -> Option<Listener> {
    if !town::here(world) || town::traveling(world) {
        return None;
    }
    let zone = reach(world);
    let feet = world.player.feet();
    let near = (world.town.folk.iter())
        .filter(|folk| folk.about() && folk.body().overlaps(zone))
        .min_by_key(|folk| {
            let d = vec2(folk.feet.0 as f32, folk.feet.1 as f32).distance(feet);
            ((d * 16.0) as u32, folk.who)
        });
    if let Some(folk) = near {
        return Some(Listener::Folk(folk.who));
    }
    let front = board_front(&world.town.map);
    if world.player.facing == Facing::Up && front.contains(world.player.body.rect().center()) {
        return Some(Listener::Board);
    }
    if let Some(who) = door(world) {
        return Some(Listener::Door(who));
    }
    let lot = projects::lot_at(world)?;
    let brings = crate::haul::hands_full(world) && projects::taken(world, lot);
    let busy = brings || crate::errand::at_hand(world) || crate::truck::driving(world);
    (!busy).then_some(Listener::Lot(lot))
}

/// Whose door the logger stands before facing it, holding what an ask of
/// theirs taken wants (D59): the front of their home, as `town::before` names
/// it, facing up to it.
fn door(world: &World) -> Option<Who> {
    if world.player.facing != Facing::Up || !crate::haul::hands_full(world) {
        return None;
    }
    let (map, feet) = (&world.town.map, world.player.body.rect().center());
    let home = (0..town::HOMES + 2).find(|&home| town::home_front(map, home).contains(feet))?;
    (Who::ALL.into_iter()).find(|&who| {
        who.home() == home
            && projects::moved_in(world, who)
            && quests::due(world, who).is_some_and(|quest| quests::ready(world, quest))
    })
}

/// Whether the talk box is open.
pub fn talking(world: &World) -> bool {
    world.town.talk.is_some()
}

/// In town, with no menu open: a fresh `a` or `b` closes the talk box, and a
/// fresh `a` facing someone opens it, or facing the board opens its menu
/// (D55). Talking to someone with an ask of theirs taken, they take what of it
/// the logger holds (D59), and thank them for it all or say how much they have,
/// or say what they still hope
/// for; otherwise they say their next line. Returns whether the box or the
/// board's menu is open, which holds the logger still.
pub fn press(world: &mut World, input: &Input, events: &mut Vec<Event>) -> bool {
    let fresh = input.newly_pressed(&world.prev_input);
    if world.town.talk.is_some() {
        if fresh.a || fresh.b {
            world.town.talk = None;
            return false;
        }
        world.player.walk = 0;
        return true;
    }
    if !fresh.a {
        return false;
    }
    let Some(to) = ahead(world) else { return false };
    let who = match to {
        Listener::Folk(who) => who,
        Listener::Board => {
            events.push(Event::ReadBoard);
            world.menu = Some(Menu {
                tab: Tab::Asks,
                row: 0,
                store: Store::Board,
                work: 0,
            });
            world.player.walk = 0;
            world.player.idle = 0;
            return true;
        }
        Listener::Door(who) => {
            let Some(quest) = quests::due(world, who) else { return false };
            quests::give(world, quest, events);
            world.town.talk = Some(Talk { who, say: Say::Left(quest) });
            world.player.walk = 0;
            world.player.idle = 0;
            return true;
        }
        Listener::Lot(project) => {
            events.push(Event::ReadSign { project });
            world.town.talk = Some(Talk {
                who: project.speaker(),
                say: Say::Sign(project),
            });
            world.player.walk = 0;
            world.player.idle = 0;
            return true;
        }
    };
    let say = match quests::due(world, who) {
        Some(quest) if quests::ready(world, quest) => match quests::give(world, quest, events) {
            true => Say::Thanks(quest),
            false => Say::Given(quest),
        },
        Some(quest) => {
            events.push(Event::Reminded { who, quest });
            Say::Waiting(quest)
        }
        None => {
            // From a line a day on, or on market day and the day of the vows
            // from its own.
            let own = quests::market_day(world) || projects::vows_day(world);
            let day = if own { 0 } else { world.clock.day };
            let count = lines(world, who).len() as u32;
            let folk = (world.town.folk.iter_mut().find(|folk| folk.who == who)).expect("everyone is in the town");
            let line = (day + folk.heard) % count;
            folk.heard += 1;
            events.push(Event::Talked { who, line });
            Say::Line(line)
        }
    };
    world.town.talk = Some(Talk { who, say });
    world.player.walk = 0;
    world.player.idle = 0;
    true
}

/// The boxes of the people about the town, and of the truck there (D59),
/// which the logger's walk is gated by.
pub fn fences(world: &World) -> Vec<Rect> {
    let mut fences: Vec<Rect> = (world.town.folk.iter()).filter(|folk| folk.about()).map(Folk::body).collect();
    fences.extend(crate::errand::rect(world));
    fences.extend(crate::truck_trailer::town_rect(world));
    fences
}

/// The way from `from` to `to`, a neighbor away.
fn toward(from: (i32, i32), to: (i32, i32)) -> Facing {
    if to.0 > from.0 {
        Facing::Right
    } else if to.0 < from.0 {
        Facing::Left
    } else if to.1 < from.1 {
        Facing::Up
    } else {
        Facing::Down
    }
}

/// The town's part of a step: each morning everyone is at home again; then
/// each person, unless being talked to, sets off when their day moves them on,
/// walks a pixel at a time at the stroll's beat along their way, waiting
/// where a step would walk into the logger, and at the end of it goes in or
/// stands at their spot, glancing aside now and then.
pub fn step(world: &mut World) {
    if world.town.day != world.clock.day {
        world.town.day = world.clock.day;
        world.town.folk = settle(world, 0);
    }
    town::reshape(world);
    let tick = world.clock.tick;
    let goals: Vec<Spot> = Who::ALL.iter().map(|&who| goal_at(world, who, tick)).collect();
    let speed = world.tuning.town.folk_speed.round().max(0.0) as u32;
    let logger = (town::here(world) && !town::traveling(world) && !crate::truck::driving(world))
        .then(|| world.player.body.rect());
    // What they wait for and go round: the logger, and the truck (D59) and
    // its trailer (D67).
    let truck = crate::errand::rect(world).into_iter().chain(crate::truck_trailer::town_rect(world));
    let blockers: Vec<Rect> = logger.into_iter().chain(truck).collect();
    let listening = world.town.talk.filter(|talk| talk.spoken()).map(|talk| talk.who);
    let me = world.player.feet();
    let map = &world.town.map;
    for folk in &mut world.town.folk {
        if listening == Some(folk.who) {
            folk.facing = toward(folk.feet, (me.x as i32, me.y as i32));
            folk.walk = 0;
            folk.idle += 1;
            continue;
        }
        let goal = goals[folk.who as usize];
        if goal != folk.goal {
            folk.goal = goal;
            let at = if folk.inside {
                folk.inside = false;
                folk.facing = Facing::Down;
                spot_cell(map, folk.who, Spot::Home)
            } else {
                cell_of(map, folk.feet).unwrap_or_else(|| spot_cell(map, folk.who, Spot::Home))
            };
            folk.path = route(map, at, spot_cell(map, folk.who, goal));
        }
        if folk.inside {
            continue;
        }
        let Some(&next) = folk.path.first() else {
            if folk.goal == Spot::Home {
                folk.inside = true;
                folk.walk = 0;
                folk.idle = 0;
                continue;
            }
            folk.walk = 0;
            folk.idle += 1;
            let glance = trees::hash(folk.who as u32 + 1, folk.idle / GLANCE);
            folk.facing = match (folk.sitting(), glance % 5) {
                (false, 0) => Facing::Left,
                (false, 1) => Facing::Right,
                _ => folk.goal.facing(),
            };
            continue;
        };
        let target = feet_in(map, next);
        if folk.feet == target {
            folk.path.remove(0);
            continue;
        }
        folk.facing = toward(folk.feet, target);
        folk.beat += speed;
        let whole = folk.beat / STEPS_PER_S;
        folk.beat %= STEPS_PER_S;
        if whole == 0 {
            folk.walk += 1;
            folk.idle = 0;
            continue;
        }
        let way = match folk.facing {
            Facing::Right => (1, 0),
            Facing::Left => (-1, 0),
            Facing::Up => (0, -1),
            Facing::Down => (0, 1),
        };
        let moved = (folk.feet.0 + way.0, folk.feet.1 + way.1);
        let blocked = (blockers.iter()).any(|&rect| body_at(moved).overlaps(rect) && !folk.body().overlaps(rect));
        if blocked {
            folk.walk = 0;
            folk.idle += 1;
            folk.waited += 1;
            // Waited long enough, they go round the logger if there is a way
            // that does not pass their cells, from the cell they are in.
            if folk.waited >= WAIT
                && let Some(at) = cell_of(map, folk.feet)
            {
                folk.waited = 0;
                let round = route_round(map, at, spot_cell(map, folk.who, folk.goal), &blockers);
                if !round.is_empty() {
                    folk.path = round;
                }
            }
        } else {
            folk.feet = moved;
            folk.walk += 1;
            folk.idle = 0;
            folk.waited = 0;
        }
    }
}

/// Each person out of doors, with the y of their feet, for the town's sort;
/// out in the boat, the boat's waterline.
pub fn standing(world: &World) -> Vec<(i32, usize)> {
    (world.town.folk.iter().enumerate())
        .filter(|(_, folk)| !folk.inside)
        .map(|(index, folk)| match folk.afloat() {
            true => (boat_out(&world.town.map).y as i32, index),
            false => (folk.feet.1, index),
        })
        .collect()
}

/// Where the boat is out on the pond (D57), the middle of its waterline.
pub fn boat_out(map: &Map) -> Vec2 {
    let cell = (map.spawns_of("boat_out").next()).expect("town.map has a `boat_out`");
    map.cell_rect(cell).center()
}

/// How far up of the boat's waterline someone sits in it.
pub const BOAT_SIT_UP: f32 = 1.0;

/// The shadows of the people out of doors, the logger's shadow under each.
pub fn draw_shadows(world: &World, d: &mut DrawList) {
    for (index, folk) in world.town.folk.iter().enumerate() {
        if !folk.about() {
            continue;
        }
        d.sprite("logger_shadow", vec2(folk.feet.0 as f32, folk.feet.1 as f32))
            .blend(Blend::Darker)
            .tag(FOLK_SHADOW_TAG, index as u32);
    }
}

/// Whether `folk` is the one the talk box is open with.
fn speaking(world: &World, folk: &Folk) -> bool {
    world.town.talk.is_some_and(|talk| talk.who == folk.who && !matches!(talk.say, Say::Sign(_) | Say::Left(_)))
}

/// The person at `index` as they are drawn: with a rod out, a class or a crowd
/// before them, they never glance aside from it (D112).
fn seen(world: &World, index: usize) -> Folk {
    let mut folk = world.town.folk[index].clone();
    let busy = matches!(folk.goal, Spot::Pond | Spot::Jetty | Spot::School | Spot::Stage);
    if busy && folk.arrived() && !speaking(world, &folk) {
        folk.facing = folk.goal.facing();
    }
    folk
}

/// A person, by their place in the list.
pub fn draw(world: &World, index: usize, d: &mut DrawList) {
    let folk = &seen(world, index);
    let tuning = &world.tuning.player;
    let mut at = vec2(folk.feet.0 as f32, folk.feet.1 as f32);
    if folk.afloat() {
        // It rides the pond: a pixel up and down again, slowly (D112).
        let ride = if (crate::water::time(world) / 55).is_multiple_of(2) { 0.0 } else { 1.0 };
        let boat = boat_out(&world.town.map) + vec2(0.0, ride);
        d.sprite("rowboat", boat).tag(BOAT_TAG, 0);
        let sat = boat - vec2(0.0, BOAT_SIT_UP);
        d.sprite(folk.who.sprite(), sat).frame(SIT_FRAME).tag(FOLK_TAG, index as u32);
        draw_prop(world, index, sat, d);
        return;
    }
    if let (true, Some(right)) = (folk.sitting(), folk.goal.sits()) {
        at += vec2(right, -SIT_UP);
    }
    if folk.goal == Spot::Stage && folk.arrived() {
        at -= vec2(0.0, projects::ON_STAGE);
    }
    d.sprite(folk.who.sprite(), at)
        .frame(crate::player::blink(
            // Talking, they nod along with it, a few beats at a time (D112).
            if speaking(world, folk) && crate::water::time(world) % 100 < 54 {
                folk.frame(2 * tuning.walk_frame_steps, 9)
            } else {
                folk.frame(2 * tuning.walk_frame_steps, tuning.idle_frame_steps)
            },
            folk.idle,
            index as u32,
            BLINK_FRAMES,
        ))
        .flip_x(folk.facing == Facing::Left)
        .tag(FOLK_TAG, index as u32);
    draw_prop(world, index, at, d);
}

/// The tag of what the townsfolk have in hand.
pub const PROP_TAG: &str = "folk_prop";
/// The hole in winter's ice that a townsperson fishes through (D112).
pub const HOLE_TAG: &str = "ice_hole";

/// What `folk` has in hand at their spot (D112), none on the way there, and no
/// rod or book while they stand turned from it to talk: its sprite, the steps a frame of it
/// stays, and its frames in turn.
fn prop(folk: &Folk) -> Option<(&'static str, u64, &'static [u32])> {
    let turned = folk.facing != folk.goal.facing() && !folk.sitting();
    if !folk.arrived() || (turned && folk.goal.facing() == Facing::Down) {
        return None;
    }
    const READ: &[u32] = &[0, 0, 0, 0, 0, 0, 1, 2, 0, 0, 0, 0, 0, 0, 0, 0, 1, 2];
    const SIP: &[u32] = &[0, 1, 2, 0, 1, 2, 0, 1, 2, 3, 3, 0, 1, 2, 0, 1];
    Some(match folk.goal {
        Spot::Pond | Spot::Jetty | Spot::Stool | Spot::Boat => ("prop_rod", 34, &[0, 0, 0, 1, 0, 1, 0, 0]),
        Spot::Seat(_) | Spot::SquareSeat | Spot::Garden | Spot::Porch(_) => match folk.who {
            Who::Mabel => ("prop_knitting", 22, &[0, 1]),
            Who::Otto | Who::Hank => ("prop_mug", 16, SIP),
            Who::June => ("prop_book", 14, READ),
            Who::Nell => ("prop_book_blue", 14, READ),
            Who::Rosa => ("prop_whittle", 13, &[0, 1, 2, 3]),
            Who::Teo => ("prop_guitar", 11, &[0, 1]),
        },
        Spot::Stage => ("prop_guitar", 11, &[0, 1]),
        Spot::School => ("prop_book", 14, READ),
        Spot::Door(_) | Spot::Stall(_) => ("prop_basket", 1, &[0]),
        Spot::Well => ("prop_pail", 1, &[0]),
        _ => return None,
    })
}

/// It drawn over them, their feet drawn at `at`, and a guitar's notes going up.
/// In the rain they keep under an umbrella instead, on the way as well, all but
/// whoever is fishing.
fn draw_prop(world: &World, index: usize, at: Vec2, d: &mut DrawList) {
    let folk = &world.town.folk[index];
    let fishing = folk.arrived() && matches!(folk.goal, Spot::Pond | Spot::Jetty | Spot::Stool | Spot::Boat);
    if seasons::weather(world) == seasons::Weather::Rain && !fishing {
        // It rides their step.
        let step = f32::from(u8::from(folk.walk > 0 && (folk.walk / 14).is_multiple_of(2)));
        let hand = match folk.facing {
            Facing::Left => vec2(-1.0, step),
            _ => vec2(1.0, step),
        };
        d.sprite("prop_umbrella", at + hand).frame(folk.who as u32).tag(PROP_TAG, index as u32);
        return;
    }
    let Some((sprite, steps, turns)) = prop(&seen(world, index)) else { return };
    let time = crate::water::time(world) + 37 * index as u64;
    let frame = turns[(time / steps) as usize % turns.len()];
    if sprite == "prop_rod" && folk.goal != Spot::Boat && seasons::now(world) == seasons::Season::Winter {
        // The pond is ice at the edge, so they fish through a hole in it.
        let hole = at + vec2(11.0, 3.0);
        for (wide, tall, color) in [(11.0, 5.0, 0x9a9ba3), (13.0, 3.0, 0x9a9ba3), (9.0, 3.0, 0x1e3658), (5.0, 1.0, 0x2f5e86)] {
            let rect = Rect::new(hole.x - (wide - 1.0) / 2.0, hole.y - (tall - 1.0) / 2.0, wide, tall);
            d.rect(rect, Color::hex(color)).tag(HOLE_TAG, index as u32);
        }
    }
    d.sprite(sprite, at).frame(frame).tag(PROP_TAG, index as u32);
    if sprite == "prop_guitar" {
        let (beat, note) = (time % 64, time / 64);
        if beat < 44 {
            let up = vec2(7.0 + ((beat / 11) % 2) as f32, -11.0 - (beat / 5) as f32);
            d.sprite("prop_notes", at + up)
                .frame((note % 2) as u32)
                .tag(PROP_TAG, index as u32);
        }
    }
}

/// The talk box's place on the screen: over the hint bar, the width of it.
pub const BOX: Rect = Rect::new(4.0, 124.0, 312.0, 42.0);

/// The frame of the speaker's face (D112), standing on the box's left end, and
/// the face's place in it.
pub const FACE: Rect = Rect::new(4.0, 83.0, 42.0, 42.0);
const FACE_IN: f32 = 3.0;
/// The columns of a line of the box's text.
pub const BOX_COLUMNS: usize = 37;
/// The tag of the talk box, under the HUD's tag.
pub const TALK_ID: u32 = 3;

/// `text` cut at spaces into lines of at most `columns`.
pub fn wrap(text: &str, columns: usize) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    let mut line = String::new();
    for word in text.split(' ') {
        if !line.is_empty() && line.len() + 1 + word.len() > columns {
            lines.push(std::mem::take(&mut line));
        }
        if !line.is_empty() {
            line.push(' ');
        }
        line.push_str(word);
    }
    if !line.is_empty() {
        lines.push(line);
    }
    lines
}

/// The talk box, in screen space, over the menu and under the hint bar.
pub fn draw_talk(world: &World, d: &mut DrawList) {
    use crate::hud::{HUD_TAG, KEY_COLOR, TEXT_COLOR};
    let Some(talk) = world.town.talk else { return };
    crate::hud::panel(BOX, TALK_ID, d);
    let left = BOX.x + 6.0;
    d.text(vec2(left, BOX.y + 4.0), talk.title(), KEY_COLOR).tag(HUD_TAG, TALK_ID);
    for (index, line) in talk.lines(world).iter().enumerate() {
        d.text(vec2(left, BOX.y + 16.0 + 10.0 * index as f32), line, TEXT_COLOR).tag(HUD_TAG, TALK_ID);
    }
    // Whoever is speaking, in a frame of their own on the box's corner (D112).
    if !matches!(talk.say, Say::Sign(_) | Say::Left(_)) {
        let time = crate::water::time(world);
        let look = if time % 190 < 8 {
            2
        } else {
            u32::from(time % 100 < 54 && (time / 7) % 2 == 1)
        };
        crate::hud::panel(FACE, TALK_ID, d);
        d.sprite(talk.who.face(), FACE.pos() + vec2(FACE_IN, FACE_IN)).frame(look).tag(HUD_TAG, TALK_ID);
    }
}

/// Everyone in the town once, at home or out on a cell that is not solid,
/// walking only to a neighbor of the cell they are in; the talk box open only
/// in town, and to someone out of doors.
pub fn check(world: &World) -> Result<(), String> {
    let map = &world.town.map;
    if world.town.folk.len() != Who::ALL.len() {
        return Err(format!("{} townsfolk, not {}", world.town.folk.len(), Who::ALL.len()));
    }
    for (folk, who) in world.town.folk.iter().zip(Who::ALL) {
        if folk.who != who {
            return Err(format!("{:?} is where {who:?} should be", folk.who));
        }
        if folk.inside {
            continue;
        }
        let Some(cell) = cell_of(map, folk.feet) else {
            return Err(format!("{who:?} at {:?} is off the town's map", folk.feet));
        };
        if map.blocks(folk.body()) {
            return Err(format!("{who:?} at {:?} stands in something solid", folk.feet));
        }
        if let Some(next) = folk.path.first() {
            let (dc, dr) = (next.col.abs_diff(cell.col), next.row.abs_diff(cell.row));
            if dc + dr > 1 {
                return Err(format!("{who:?} in {cell:?} walks to {next:?}, not a neighbor"));
            }
        }
    }
    if let Some(talk) = world.town.talk {
        if !town::here(world) {
            return Err("the talk box is open with the logger at home".to_string());
        }
        if talk.spoken() && (world.town.folk.iter()).any(|folk| folk.who == talk.who && folk.inside) {
            return Err(format!("talking to {:?}, who is at home", talk.who));
        }
    }
    Ok(())
}
