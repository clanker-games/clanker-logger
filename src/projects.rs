//! The town's projects (D88): building asks for the whole town, beside the
//! townsfolk's own (D55). Each is posted on the notice board under "The
//! town", with one of the townsfolk to speak for it, and asks for several
//! parts at once: logs of a length, and goods of the workshop. One is taken at
//! a time, beside up to three asks of the townsfolk.
//!
//! Each has a lot in town, fenced with a sign from the start, read with `a`
//! in the zone before it until it stands (D99): what the lot is kept for, who
//! wants it once posted, what is still to bring once taken. Once it is
//! taken, a zone before the lot takes its parts as the cabin's does (D79):
//! carried in on foot, `a` in the zone with them in the arms, or off the bed of
//! the truck parked at the lot's stop (`errand`), but only what it still
//! needs; a log of the wrong length, or goods it does not want, are refused
//! out loud. The logs brought lie in a pile beside the lot, and the goods
//! where they will stand. With the last part the lot is a bare frame at once,
//! the one who speaks for it pays and thanks the logger, and the next morning
//! it stands, remembered from then on in a line of their talk.
//!
//! The first is the stage (M18a), on the grass between Rosa's home and the
//! pond, June's, posted once the workshop is owned: eight 3 m pine logs, six
//! of 2 m and two benches. Standing, it has a show night every seventh day,
//! three days after market day, or from the day it stood before the market is
//! back: at dusk June is up on the boards, the others on its benches and
//! before it, and its lanterns are lit from dusk to dawn.
//!
//! Rosa's two homes down the lane follow (M18b), and then Hank's nursery by
//! the pond (M18c), from pine and maple of 4 m and Otto's oak quarters, its
//! door selling the farm's acorns and maple saplings once it stands.
//!
//! The last is the church at the lane's end (M18d), Mabel's and Otto's: pine
//! of 4 m, maple of 3 m, four benches for its pews and two oak beams for its
//! roof, or two maple logs of 6 m while the saw shed is not built, and the
//! $1,000 the town buys its bell with, handed over with its last part. Its
//! bell rings at dawn and dusk, heard in town where it hangs; the morning it
//! stands Mabel and Otto are before its door to renew their vows, with the town
//! in its yard, until noon, and so every morning until the logger has come and
//! taken their place there (D114), which is the game's ending (`ending`,
//! D115); and every seventh day after, two days
//! after show night, the townsfolk gather there in the morning.
//!
//! The projects are content, here in code, as the asks are. What is taken,
//! the parts brought and what stands are kept in a save.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::errand::Stop;
use crate::folk::{Say, Talk, Who};
use crate::quests::{MARKET_EVERY, Want};
use crate::wood::Piece;
use crate::{Event, Good, Species, World, haul, town};

/// A project of the town.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Project {
    /// June's stage on the grass by the pond, for shows.
    Stage,
    /// Rosa's first home for the young, west of the lane (M18b).
    HomeWest,
    /// Rosa's second, east of the lane.
    HomeEast,
    /// Hank's nursery by the pond (M18c), whose door sells the acorns and
    /// maple saplings once it stands.
    Nursery,
    /// Mabel and Otto's church at the lane's end (M18d), with its bell.
    Church,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProjectsTuning {
    /// What the stage pays, all its parts in.
    pub stage_pay: u32,
    /// What each home down the lane pays (M18b).
    pub home_pay: u32,
    /// What the nursery pays (M18c).
    pub nursery_pay: u32,
    /// What the church pays (M18d), and what the town buys its bell with,
    /// handed over with its last part.
    pub church_pay: u32,
    pub church_bell: u32,
}

impl Project {
    /// Every project, in the order the board lists them.
    pub const ALL: [Project; 5] = [Project::Stage, Project::HomeWest, Project::HomeEast, Project::Nursery, Project::Church];

    /// Who speaks for it.
    pub fn speaker(self) -> Who {
        match self {
            Project::Stage => Who::June,
            Project::HomeWest | Project::HomeEast => Who::Rosa,
            Project::Nursery => Who::Hank,
            Project::Church => Who::Mabel,
        }
    }

    /// Its name on the board.
    pub fn name(self) -> &'static str {
        match self {
            Project::Stage => "Stage",
            Project::HomeWest => "Home, west",
            Project::HomeEast => "Home, east",
            Project::Nursery => "Nursery",
            Project::Church => "Church",
        }
    }

    /// The home it is, 4 or 5 in `folk::Who::home`'s count, if one; and who
    /// moves in the morning after it stands.
    pub fn home(self) -> Option<(usize, Who)> {
        match self {
            Project::Stage | Project::Nursery | Project::Church => None,
            Project::HomeWest => Some((4, Who::Nell)),
            Project::HomeEast => Some((5, Who::Teo)),
        }
    }

    /// Its parts, each wanted and how many: the church's with the saw
    /// shed's oak beams; `wants` gives the church's while the shed is not
    /// built.
    pub fn parts(self) -> &'static [(Want, u32)] {
        match self {
            Project::Stage => &[
                (Want::Logs(Species::Pine, 6), 8),
                (Want::Logs(Species::Pine, 4), 6),
                (Want::Goods(Good::Bench), 2),
            ],
            Project::HomeWest | Project::HomeEast => &[(Want::Logs(Species::Pine, 8), 10), (Want::Logs(Species::Pine, 4), 4)],
            Project::Nursery => &[
                (Want::Logs(Species::Pine, 8), 12),
                (Want::Logs(Species::Maple, 8), 8),
                (Want::Longer(Species::Oak, 6), 12),
            ],
            Project::Church => &CHURCH_BEAMS,
        }
    }

    /// What it pays, all its parts in.
    pub fn pay(self, tuning: &ProjectsTuning) -> u32 {
        match self {
            Project::Stage => tuning.stage_pay,
            Project::HomeWest | Project::HomeEast => tuning.home_pay,
            Project::Nursery => tuning.nursery_pay,
            Project::Church => tuning.church_pay,
        }
    }

    /// The money handed over with its last part, toward what the town buys:
    /// the church's bell.
    pub fn fee(self, tuning: &ProjectsTuning) -> u32 {
        match self {
            Project::Church => tuning.church_bell,
            _ => 0,
        }
    }

    /// Its name in the hint bar, short.
    pub fn short(self) -> &'static str {
        match self {
            Project::Stage => "stage",
            Project::HomeWest | Project::HomeEast => "home",
            Project::Nursery => "nursery",
            Project::Church => "church",
        }
    }

    /// The spawn of its lot on the town's map: the bottom-left of its
    /// footprint.
    pub fn site(self) -> &'static str {
        match self {
            Project::Stage => "stage",
            Project::HomeWest => "home_5",
            Project::HomeEast => "home_6",
            Project::Nursery => NURSERY,
            Project::Church => CHURCH,
        }
    }

    /// The truck's stop before its lot.
    pub fn stop(self) -> Stop {
        match self {
            Project::Stage => Stop::Stage,
            Project::HomeWest => Stop::LaneWest,
            Project::HomeEast | Project::Nursery => Stop::LaneEast,
            Project::Church => Stop::Church,
        }
    }

    /// The note pinned on the board, at the foot of its menu.
    pub fn note(self) -> &'static str {
        match self {
            Project::Stage => "A stage by the pond: 8 pine 3 m, 6 pine 2 m, 2 benches. - June",
            Project::HomeWest => "A home by the lane: 10 pine 4 m, 4 pine 2 m. - Rosa",
            Project::HomeEast => "A second home: 10 pine 4 m, 4 pine 2 m. - Rosa",
            Project::Nursery => "A nursery: 12 pine 4 m, 8 maple 4 m, 12 oak 3 m+. - Hank",
            Project::Church => "Church: 24 pine 4 m, 8 maple 3 m, 4 benches, 2 beams, $1000. - Mabel",
        }
    }

    /// What its speaker says first while it is taken and not all in.
    pub fn waiting(self) -> &'static str {
        match self {
            Project::Stage => "Pine logs, 3 m and 2 m, and two benches. The children can't wait!",
            Project::HomeWest | Project::HomeEast => "Ten pine logs of 4 m, child, and four of 2 m. For the young.",
            Project::Nursery => "Pine and maple, 4 m, and oak quarters, 3 m or more. Otto's oak.",
            Project::Church => "Pine, maple, the pews, two big beams. Otto's saving for the bell.",
        }
    }

    /// What its speaker says as its last part comes.
    pub fn thanks(self) -> &'static str {
        match self {
            Project::Stage => "That's all of it! It'll stand by morning. Here, from all of us!",
            Project::HomeWest => "A home's worth of pine. It stands by morning. I've someone in mind.",
            Project::HomeEast => "There. Another home. Someone's coming back to us, child. Here.",
            Project::Nursery => "That's the lot. Glass goes in tonight. Otto's sorting the seed.",
            Project::Church => "All of it, and the bell paid for! Come by in the morning, dear.",
        }
    }

    /// A line of its speaker's talk from the morning it stands.
    pub fn remembered(self) -> &'static str {
        match self {
            Project::Stage => "Our own stage! Show night, every week. Come and sit with us at dusk!",
            Project::HomeWest => "Nell's farming again, down the lane. June's old pupil. Good girl.",
            Project::HomeEast => "My grandchild Teo lives down the lane now. Mind their saw, child.",
            Project::Nursery => "Nursery's got acorns and maple in pots. Few a week. Plant them.",
            Project::Church => "Forty years, and we said it all again. In your church, dear.",
        }
    }

    /// The cells it makes solid once it stands, by their spawn: the stage's
    /// benches, two cells each.
    pub fn reshaped(self) -> &'static [&'static str] {
        match self {
            Project::Stage => &[BENCH],
            Project::HomeWest | Project::HomeEast | Project::Nursery | Project::Church => &[],
        }
    }

    /// The zone before its lot, from its site's cell: the two rows below its
    /// footprint, as wide.
    pub fn zone(self) -> Part {
        match self {
            Project::Stage => ((0, 1), (6, 2)),
            Project::HomeWest | Project::HomeEast => ((0, 1), (5, 2)),
            Project::Nursery | Project::Church => ((0, 1), (9, 2)),
        }
    }

    /// Where the logs brought lie, beside the lot away from the lane.
    pub fn pile(self) -> Part {
        match self {
            Project::Stage => ((6, -2), (2, 4)),
            Project::HomeWest => ((-2, -3), (2, 4)),
            Project::HomeEast => ((5, -3), (2, 4)),
            Project::Nursery | Project::Church => ((-2, -3), (2, 4)),
        }
    }
}

/// The church's parts (M18d): its frame of pine, maple for its floor, the
/// benches its pews, and the saw shed's two oak beams for its roof; or, while
/// the shed is not built, two maple logs of 6 m or longer in their place.
pub const CHURCH_BEAMS: [(Want, u32); 4] = [
    (Want::Logs(Species::Pine, 8), 24),
    (Want::Logs(Species::Maple, 6), 8),
    (Want::Goods(Good::Bench), 4),
    (Want::Goods(Good::Beam), 2),
];
pub const CHURCH_MAPLE: [(Want, u32); 4] = [
    (Want::Logs(Species::Pine, 8), 24),
    (Want::Logs(Species::Maple, 6), 8),
    (Want::Goods(Good::Bench), 4),
    (Want::Longer(Species::Maple, 12), 2),
];

/// A part of a lot, `((dc, dr), (w, h))` in cells from its site's cell.
pub type Part = ((i32, i32), (u32, u32));

/// The spawns of the stage's benches, their seats, June's spot before it and
/// where the rest stand, on the town's map.
pub const BENCH: &str = "stage_bench";
pub const SEAT: &str = "stage_seat";
pub const SIDE: &str = "stage_side";
pub const AUDIENCE: &str = "audience";
/// The cells of a bench, along a row.
pub const BENCH_CELLS: usize = 2;

/// The tags of a lot's sprite, its shadow, its zone, the logs piled by it and
/// the goods brought.
pub const LOT_TAG: &str = "lot";
pub const LOT_SHADOW_TAG: &str = "lot_shadow";
pub const ZONE_TAG: &str = "lot_zone";
pub const PILE_TAG: &str = "lot_pile";
pub const GOODS_TAG: &str = "lot_goods";
/// The tag of the light of the stage's lanterns.
pub const LANTERN_TAG: &str = "stage_lantern";

/// The stage's sprite and its frames: the fenced lot, the bare frame, and
/// standing.
pub const SPRITE: &str = "stage";
pub const LOT_FRAME: u32 = 0;
pub const FRAME_FRAME: u32 = 1;
pub const STANDING_FRAME: u32 = 2;

/// A home's lot and its frame (M18b), frames `LOT_FRAME` and `FRAME_FRAME`;
/// standing, a frame of `LANE_HOME`, the west's 0 and the east's 1.
pub const HOME_LOT: &str = "home_lot";
pub const LANE_HOME: &str = "lane_home";

/// The nursery's spawn and its sprite (M18c), frames `LOT_FRAME` and
/// `FRAME_FRAME`, and standing, its bed of seedlings in pots: a few the week
/// a shelf of the nursery's was bought from, more as its morning nears, and
/// full while both shelves are.
pub const NURSERY: &str = "nursery";
pub const BED_FEW: u32 = 2;
pub const BED_SOME: u32 = 3;
pub const BED_FULL: u32 = 4;

/// The church's spawn and its sprite (M18d), frames `LOT_FRAME`,
/// `FRAME_FRAME` and `STANDING_FRAME`; the spawns of its yard, where the
/// townsfolk stand on its day, and of the two places before its door.
pub const CHURCH: &str = "church";
pub const YARD: &str = "church_yard";
pub const VOWS: &str = "vows";
/// Where its bell hangs, from the church's base: in the tower's open top.
pub const BELL: Vec2 = vec2(36.0, -57.0);
/// The bell rings this many strokes at dawn and at dusk, this many steps
/// apart.
pub const BELL_STROKES: u32 = 3;
pub const BELL_EVERY: u32 = 90;
/// Its day (D88): from this many seconds into the morning the townsfolk are
/// in its yard, and back to their day at `CHURCH_UNTIL`; days after market
/// day it falls, two after show night.
pub const CHURCH_FROM: f32 = 8.0;
pub const CHURCH_UNTIL: f32 = 130.0;
/// On a morning of the vows they stay until noon (D114), halfway through the
/// day.
pub const VOWS_UNTIL: f32 = 300.0;
pub const CHURCH_AFTER_MARKET: u32 = 5;

/// How far up June is drawn on show night, standing on the boards from her
/// spot before them.
pub const ON_STAGE: f32 = 10.0;

/// Show night (D88): from this many seconds into the day, a little before
/// dusk, the townsfolk are at the stage, and home again at `SHOW_UNTIL`.
pub const SHOW_FROM: f32 = 560.0;
pub const SHOW_UNTIL: f32 = 700.0;
/// Days after market day that show night falls.
pub const SHOW_AFTER_MARKET: u32 = 3;

/// The lanterns' middles from the stage's base, lit from dusk to dawn once it
/// stands.
pub const LANTERNS: [Vec2; 2] = [vec2(6.5, -26.5), vec2(41.5, -26.5)];

/// The projects: the one taken, the parts brought toward it, the one framed
/// to stand next morning, and those standing, each with the day it stood.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Projects {
    pub taken: Option<Project>,
    /// The logs brought toward the one taken, piled by its lot.
    pub logs: Vec<Piece>,
    /// The goods brought toward it, and how many of each.
    pub goods: Vec<(Good, u32)>,
    /// A bare frame, standing the next morning.
    pub framed: Option<Project>,
    pub built: Vec<(Project, u32)>,
    /// The day the logger was at Mabel and Otto's vows (D114): none while the
    /// town still waits for them, as in a save made before.
    pub vows: Option<u32>,
}

/// Whether `project` stands.
pub fn built(world: &World, project: Project) -> bool {
    world.projects.built.iter().any(|&(held, _)| held == project)
}

/// The day `project` stood, if it does.
pub fn stood(world: &World, project: Project) -> Option<u32> {
    world.projects.built.iter().find(|&&(held, _)| held == project).map(|&(_, day)| day)
}

/// Whether `project` is taken.
pub fn taken(world: &World, project: Project) -> bool {
    world.projects.taken == Some(project)
}

/// Whether `project` is framed or stands: done with.
fn finished(world: &World, project: Project) -> bool {
    world.projects.framed == Some(project) || built(world, project)
}

/// Whether `project` is on the board for the taking: not taken, framed or
/// standing, and what it asks for to hand. The stage once the workshop is
/// owned, for its benches; the homes down the lane each once the one before
/// stands (M18b); the nursery once the second home stands and both maple and
/// oak have reached stock (M18c); the church once the second home stands and
/// maple has (M18d), and last of all, once Rosa's market is back (D115).
pub fn posted(world: &World, project: Project) -> bool {
    !taken(world, project)
        && !finished(world, project)
        && match project {
            Project::Stage => crate::workshop::owned(world),
            Project::HomeWest => built(world, Project::Stage),
            Project::HomeEast => built(world, Project::HomeWest),
            Project::Nursery => {
                built(world, Project::HomeEast) && [Species::Maple, Species::Oak].iter().all(|species| world.known.contains(species))
            }
            Project::Church => {
                built(world, Project::HomeEast)
                    && world.known.contains(&Species::Maple)
                    && crate::quests::done(world, crate::quests::Quest::Market)
            }
        }
}

/// The board's rows for the town: every project posted or taken.
pub fn board(world: &World) -> Vec<Project> {
    (Project::ALL.into_iter()).filter(|&project| posted(world, project) || taken(world, project)).collect()
}

/// Takes `project` from the board, unless another is taken, which is
/// refused. Returns whether it was taken.
pub fn take(world: &mut World, project: Project, events: &mut Vec<Event>) -> bool {
    if !posted(world, project) {
        return false;
    }
    if world.projects.taken.is_some() {
        events.push(Event::ProjectRefused { project });
        return false;
    }
    world.projects.taken = Some(project);
    events.push(Event::ProjectTaken { project });
    true
}

/// How many of what `want` asks for are brought toward the project taken.
fn brought(world: &World, want: Want) -> u32 {
    let projects = &world.projects;
    match want {
        Want::Goods(good) => (projects.goods.iter()).filter(|(held, _)| *held == good).map(|&(_, count)| count).sum(),
        Want::Logs(..) | Want::Longer(..) => projects.logs.iter().filter(|piece| fits(want, piece)).count() as u32,
    }
}

/// Whether a log `piece` is what `want` asks for.
fn fits(want: Want, piece: &Piece) -> bool {
    match want {
        Want::Goods(_) => false,
        Want::Logs(species, half_meters) => piece.species == species && piece.half_meters == half_meters,
        Want::Longer(species, half_meters) => piece.species == species && piece.half_meters >= half_meters,
    }
}

/// The parts `project` asks for now: its own, but the church's with two
/// maple logs of 6 m in place of the oak beams while the saw shed is not
/// built, and once one is brought, as they were brought.
pub fn wants(world: &World, project: Project) -> &'static [(Want, u32)] {
    if project != Project::Church {
        return project.parts();
    }
    let projects = &world.projects;
    let toward = projects.taken == Some(Project::Church);
    let beams = toward && projects.goods.iter().any(|&(good, _)| good == Good::Beam);
    let maple = toward && projects.logs.iter().any(|piece| fits(CHURCH_MAPLE[3].0, piece));
    if beams || (!maple && crate::shed::built(world)) { &CHURCH_BEAMS } else { &CHURCH_MAPLE }
}

/// Each part of the project taken with how many of it are still to come.
pub fn still(world: &World) -> Vec<(Want, u32)> {
    let Some(project) = world.projects.taken else { return Vec::new() };
    (wants(world, project).iter()).map(|&(want, count)| (want, count.saturating_sub(brought(world, want)))).collect()
}

/// Whether the project taken waits on the money its last part is handed
/// over with: the church's bell, and the money short of it.
pub fn fee_short(world: &World) -> Option<u32> {
    let fee = world.projects.taken?.fee(&world.tuning.projects);
    (world.money < fee).then(|| fee - world.money)
}

/// How many more parts the project taken takes now: all it still wants, but
/// the last while the money for its fee is short.
fn may_take(world: &World) -> u32 {
    let left = left(world);
    if fee_short(world).is_some() { left.saturating_sub(1) } else { left }
}

/// How many parts the project taken still wants, in all.
pub fn left(world: &World) -> u32 {
    still(world).iter().map(|&(_, count)| count).sum()
}

/// What the project taken still wants, a line each: "5 Pine 3m", "2
/// Benches", and with a fee, the money that goes with the last part,
/// "$1000 bell" (D99). Empty with none taken.
pub fn parts_left(world: &World) -> Vec<String> {
    let Some(project) = world.projects.taken else { return Vec::new() };
    let mut parts: Vec<String> = (still(world).into_iter())
        .filter(|&(_, count)| count > 0)
        .map(|(want, count)| format!("{count} {}", crate::quests::want_name(want, count)))
        .collect();
    let fee = project.fee(&world.tuning.projects);
    if fee > 0 && !parts.is_empty() {
        parts.push(format!("${fee} bell"));
    }
    parts
}

/// The lot whose sign the logger can read, in town (D99): the one in whose
/// zone the middle of their feet is, until it stands.
pub fn lot_at(world: &World) -> Option<Project> {
    if !town::here(world) {
        return None;
    }
    let feet = world.player.body.rect().center();
    let map = &world.town.map;
    (Project::ALL.into_iter()).find(|&project| !built(world, project) && zone(map, project).contains(feet))
}

/// What the sign on `project`'s lot says (D99), in the talk box's lines: what
/// the lot is kept for; once it is posted, who wants it and where to take it
/// up; once taken, what is still to bring, no part broken over two lines; and
/// framed, that it stands by morning.
pub fn sign(world: &World, project: Project) -> Vec<String> {
    let columns = crate::folk::BOX_COLUMNS;
    let what = project.short();
    if world.projects.framed == Some(project) {
        return crate::folk::wrap("Every part is here. It stands by morning.", columns);
    }
    if taken(world, project) {
        let parts = parts_left(world);
        let mut lines = vec!["To bring:".to_string()];
        for (index, part) in parts.iter().enumerate() {
            let end = if index + 1 == parts.len() { "." } else { "," };
            let part = format!("{}{end}", part.to_lowercase());
            match lines.last_mut() {
                Some(line) if line.len() + 1 + part.len() <= columns => {
                    line.push(' ');
                    line.push_str(&part);
                }
                _ => lines.push(part),
            }
        }
        return lines;
    }
    let text = if posted(world, project) {
        format!("{} wants a {what} here. Take it up at the notice board.", project.speaker().name())
    } else {
        format!("Town lot, kept for a {what}. Watch the notice board.")
    };
    crate::folk::wrap(&text, columns)
}

/// How many parts `project` wants, in all: the church's beams or maple the
/// same two.
pub fn total(project: Project) -> u32 {
    project.parts().iter().map(|&(_, count)| count).sum()
}

/// Whether the project taken still wants a log `piece`.
pub fn wants_piece(world: &World, piece: &Piece) -> bool {
    still(world).iter().any(|&(want, count)| count > 0 && fits(want, piece))
}

/// How many more of `good` the project taken still wants.
pub fn wants_good(world: &World, good: Good) -> u32 {
    (still(world).iter()).filter(|(want, _)| *want == Want::Goods(good)).map(|&(_, count)| count).sum()
}

/// The cell of `project`'s site, the bottom-left of its footprint, if the
/// town's map has one.
pub fn site(map: &Map, project: Project) -> Option<Cell> {
    map.spawns_of(project.site()).next()
}

/// The box of a part of `project`'s lot, `((dc, dr), (w, h))` from its site's
/// cell; empty on a map without its site.
pub fn rect(map: &Map, project: Project, ((dc, dr), (w, h)): Part) -> Rect {
    let Some(site) = site(map, project) else { return Rect::new(0.0, 0.0, 0.0, 0.0) };
    let first = map.cell_rect(Cell::new((site.col as i32 + dc) as u32, (site.row as i32 + dr) as u32));
    Rect::new(first.x, first.y, first.w * w as f32, first.h * h as f32)
}

/// The zone before `project`'s lot.
pub fn zone(map: &Map, project: Project) -> Rect {
    rect(map, project, project.zone())
}

/// The bottom-left of `project`'s footprint, where its sprite's origin goes.
pub fn base(map: &Map, project: Project) -> Option<Vec2> {
    let rect = map.cell_rect(site(map, project)?);
    Some(vec2(rect.x, rect.bottom()))
}

/// Whether the middle of the logger's feet is in the zone of the project
/// taken, in town.
pub fn in_zone(world: &World) -> bool {
    let Some(project) = world.projects.taken else { return false };
    town::here(world) && zone(&world.town.map, project).contains(world.player.body.rect().center())
}

/// Whether `a` in the zone would take what is in the arms: some of it is
/// wanted.
pub fn takes_from_hands(world: &World) -> bool {
    if may_take(world) == 0 {
        return false;
    }
    match (&world.carry, world.arms) {
        (Some(piece), _) => wants_piece(world, piece),
        (None, Some(arms)) => wants_good(world, arms.good) > 0,
        _ => false,
    }
}

/// A fresh `a` in the zone of the project taken with full hands: the log
/// carried onto the pile, or as many of the goods in the arms as it still
/// wants set by the lot; refused, out loud, with none of it wanted.
pub fn bring_from_hands(world: &mut World, events: &mut Vec<Event>) {
    let Some(project) = world.projects.taken else { return };
    if !takes_from_hands(world) {
        events.push(Event::SiteRefused { project });
        return;
    }
    if let Some(piece) = world.carry.take() {
        bring_log(world, project, piece, events);
    } else if let Some(arms) = world.arms {
        let count = wants_good(world, arms.good).min(arms.count).min(may_take(world));
        haul::drop_from_arms(world, count);
        bring_goods(world, project, arms.good, count, events);
    }
}

/// Whether the truck stands parked at the stop of the project taken.
pub fn truck_at_lot(world: &World) -> bool {
    world.projects.taken.is_some_and(|project| crate::errand::parked_at(world) == Some(project.stop()))
}

/// How many of the truck's loads the project taken would take off its bed,
/// parked at its stop.
pub fn on_bed(world: &World) -> u32 {
    if !truck_at_lot(world) {
        return 0;
    }
    let Some(truck) = &world.truck else { return 0 };
    still(world)
        .iter()
        .map(|&(want, count)| {
            let held = match want {
                Want::Goods(good) => (truck.goods.iter()).filter(|load| load.good == good).map(|load| load.count).sum(),
                Want::Logs(..) | Want::Longer(..) => truck.load.iter().filter(|piece| fits(want, piece)).count() as u32,
            };
            held.min(count)
        })
        .sum::<u32>()
        .min(may_take(world))
}

/// Unloads what the project taken still wants off the bed of the truck parked
/// at its stop, the logs onto the pile and the goods by the lot. Returns how
/// many it took; with none wanted, refused out loud.
pub fn take_from_bed(world: &mut World, events: &mut Vec<Event>) -> u32 {
    let Some(project) = world.projects.taken else { return 0 };
    if on_bed(world) == 0 {
        events.push(Event::SiteRefused { project });
        return 0;
    }
    let mut moved = 0;
    let mut allowed = may_take(world);
    for (want, count) in still(world) {
        let mut count = count.min(allowed);
        let before = moved;
        let Some(truck) = world.truck.as_mut() else { return moved };
        match want {
            Want::Goods(good) => {
                let mut off_bed = 0;
                for load in truck.goods.iter_mut().rev().filter(|load| load.good == good) {
                    let off = load.count.min(count);
                    load.count -= off;
                    count -= off;
                    off_bed += off;
                }
                truck.goods.retain(|load| load.count > 0);
                if off_bed > 0 {
                    moved += off_bed;
                    bring_goods(world, project, good, off_bed, events);
                }
            }
            Want::Logs(..) | Want::Longer(..) => {
                let mut pieces = Vec::new();
                truck.load.retain(|piece| {
                    let off = count > 0 && fits(want, piece);
                    if off {
                        count -= 1;
                        pieces.push(piece.clone());
                    }
                    !off
                });
                for piece in pieces {
                    moved += 1;
                    bring_log(world, project, piece, events);
                }
            }
        }
        allowed -= moved - before;
        if world.projects.taken.is_none() {
            break;
        }
    }
    moved
}

/// One log onto the pile; the last part frames the project.
fn bring_log(world: &mut World, project: Project, piece: Piece, events: &mut Vec<Event>) {
    let id = piece.id;
    world.projects.logs.push(piece);
    events.push(Event::SiteGiven {
        project,
        piece: Some(id),
        good: None,
        count: 1,
        left: left(world),
    });
    frame_if_whole(world, project, events);
}

/// Goods set by the lot; the last part frames the project.
fn bring_goods(world: &mut World, project: Project, good: Good, count: u32, events: &mut Vec<Event>) {
    if count == 0 {
        return;
    }
    match world.projects.goods.iter_mut().find(|(held, _)| *held == good) {
        Some((_, held)) => *held += count,
        None => world.projects.goods.push((good, count)),
    }
    events.push(Event::SiteGiven {
        project,
        piece: None,
        good: Some(good),
        count,
        left: left(world),
    });
    frame_if_whole(world, project, events);
}

/// With every part in, the project is a bare frame, the parts used up; its
/// fee leaves the money, its speaker pays and thanks the logger, come to see
/// it.
fn frame_if_whole(world: &mut World, project: Project, events: &mut Vec<Event>) {
    if left(world) > 0 {
        return;
    }
    let projects = &mut world.projects;
    projects.taken = None;
    projects.logs.clear();
    projects.goods.clear();
    projects.framed = Some(project);
    let pay = project.pay(&world.tuning.projects);
    let fee = project.fee(&world.tuning.projects);
    world.money = world.money.saturating_sub(fee).saturating_add(pay);
    events.push(Event::ProjectFramed {
        project,
        pay,
        money: world.money,
    });
    world.menu = None;
    world.town.talk = Some(Talk {
        who: project.speaker(),
        say: Say::Framed(project),
    });
}

/// Morning: the project framed stands, slept or not, and what it makes solid
/// is made so.
pub fn morning(world: &mut World, events: &mut Vec<Event>) {
    let Some(project) = world.projects.framed.take() else { return };
    world.projects.built.push((project, world.clock.day));
    events.push(Event::ProjectStood { project });
    town::reshape(world);
}

/// Puts everything `project` asks for in at once, as if brought, with the
/// money for its fee: for a test or a start that has it framed.
pub fn deliver(world: &mut World, project: Project, events: &mut Vec<Event>) {
    world.projects.taken = Some(project);
    world.projects.logs.clear();
    world.projects.goods.clear();
    world.money = world.money.max(project.fee(&world.tuning.projects));
    for &(want, count) in wants(world, project) {
        if let Want::Goods(good) = want {
            world.projects.goods.push((good, count));
        } else if let Want::Logs(species, half_meters) | Want::Longer(species, half_meters) = want {
            for _ in 0..count {
                let id = world.ids.next_id();
                world.projects.logs.push(Piece {
                    id,
                    species,
                    tree: id,
                    half_meters,
                    crown: false,
                });
            }
        }
    }
    frame_if_whole(world, project, events);
    world.town.talk = None;
}

/// Whether tonight is show night (D88): the stage stands, and it is
/// `SHOW_AFTER_MARKET` days after a market day, or before the market is back,
/// every `MARKET_EVERY` days from the day it stood.
pub fn show_night(world: &World) -> bool {
    let Some(from) = stood(world, Project::Stage) else { return false };
    let day = world.clock.day;
    if day < from {
        return false;
    }
    let market = world.quests.market_from;
    let anchor = if crate::quests::done(world, crate::quests::Quest::Market) && market > 0 {
        market + SHOW_AFTER_MARKET
    } else {
        from
    };
    (day + MARKET_EVERY - anchor % MARKET_EVERY).is_multiple_of(MARKET_EVERY)
}

/// Where each spot of show night is for `who`: June up on the stage, Mabel
/// and Otto on its benches, Hank and Rosa standing before it, and the
/// neighbours down the lane beside them.
pub fn show_spot(who: Who) -> crate::folk::Spot {
    use crate::folk::Spot;
    match who {
        Who::June => Spot::Stage,
        Who::Mabel => Spot::StageSeat(0),
        Who::Otto => Spot::StageSeat(1),
        Who::Hank => Spot::Audience(0),
        Who::Rosa => Spot::Audience(1),
        Who::Nell => Spot::Audience(2),
        Who::Teo => Spot::Audience(3),
    }
}

/// What each of the townsfolk says first on show night.
pub fn show_line(who: Who) -> &'static str {
    match who {
        Who::Mabel => "Show night, dear! Otto saved us the good bench. Sit by us!",
        Who::Otto => "Show night. Starts at dusk. Dusk by the clock, mind.",
        Who::June => "Show night! The children have a play tonight. Stay for it!",
        Who::Hank => "Show night. I'm here for the singing. Don't spread it about.",
        Who::Rosa => "Show night, child. My mother sang on a stage like this one.",
        Who::Nell => "Show night! June made us do a play every spring. I was a turnip.",
        Who::Teo => "Show night. Gran says I built this. You built it. I just watch.",
    }
}

/// Whether this morning is the church's (D88, M18d): a morning of Mabel and
/// Otto's vows, and every `MARKET_EVERY` days after the one the logger came
/// to, or `CHURCH_AFTER_MARKET` days after a market day once the market is
/// back.
pub fn church_day(world: &World) -> bool {
    if vows_day(world) {
        return true;
    }
    let Some(from) = world.projects.vows else { return false };
    let day = world.clock.day;
    if day < from {
        return false;
    }
    let market = world.quests.market_from;
    let anchor = if crate::quests::done(world, crate::quests::Quest::Market) && market > 0 {
        market + CHURCH_AFTER_MARKET
    } else {
        from
    };
    (day + MARKET_EVERY - anchor % MARKET_EVERY).is_multiple_of(MARKET_EVERY)
}

/// Whether the town still waits for the logger to be at Mabel and Otto's vows
/// (D114): the church stands, and they have not been.
pub fn vows_wait(world: &World) -> bool {
    built(world, Project::Church) && world.projects.vows.is_none()
}

/// Whether today is a day of Mabel and Otto's vows: every day from the one the
/// church stood until the logger has been, and that day whole (D114).
pub fn vows_day(world: &World) -> bool {
    vows_wait(world) || world.projects.vows == Some(world.clock.day)
}

/// Whether it is before noon, when the vows are over for the day.
pub fn before_noon(world: &World) -> bool {
    world.clock.tick < (VOWS_UNTIL * crate::player::STEPS_PER_S as f32) as u32
}

/// Until how many seconds into the church's morning the townsfolk stay in its
/// yard: longer on a morning of the vows.
pub fn church_until(world: &World) -> f32 {
    if vows_day(world) { VOWS_UNTIL } else { CHURCH_UNTIL }
}

/// The logger was at the vows: the town need not wait another morning, and
/// its mornings at the church go by the week from today.
pub fn keep_vows(world: &mut World) {
    world.projects.vows = Some(world.clock.day);
}

/// Where `who` stands on the church's morning: in its yard, but Mabel and
/// Otto before its door the morning of their vows, when the rest leave the
/// ground before the two of them open, and the logger's place in the middle
/// (D115).
pub fn church_spot(world: &World, who: Who) -> crate::folk::Spot {
    use crate::folk::Spot;
    match who {
        Who::Mabel if vows_day(world) => Spot::Vows(0),
        Who::Otto if vows_day(world) => Spot::Vows(1),
        Who::June if vows_day(world) => Spot::Yard(0),
        Who::Hank if vows_day(world) => Spot::Yard(1),
        Who::Rosa if vows_day(world) => Spot::Yard(2),
        Who::Nell if vows_day(world) => Spot::Yard(6),
        Who::Teo if vows_day(world) => Spot::Yard(7),
        _ => Spot::Yard(who as u8 + 1),
    }
}

/// What Mabel and Otto say first of an afternoon the logger has not been to
/// their vows (D114): that there is another morning.
pub fn waiting_line(who: Who) -> Option<&'static str> {
    match who {
        Who::Mabel => Some("We waited for you, dear. We'll be at the church again tomorrow."),
        Who::Otto => Some("Not without you. Tomorrow morning, the church. I'll be on time."),
        _ => None,
    }
}

/// What each of the townsfolk says first on the church's morning, and on the
/// morning of the vows.
pub fn church_line(world: &World, who: Who) -> &'static str {
    if vows_day(world) {
        return match who {
            Who::Mabel => "Forty years today, dear. And a church to say it in. Stay for it!",
            Who::Otto => "Forty years. Thought I'd built the surprise. You built the church.",
            Who::June => "Mabel and Otto, at the door! I haven't cried at a wedding in years.",
            Who::Hank => "Otto's got a collar on. Never seen it. Don't tell him I said.",
            Who::Rosa => "The whole town in one yard, child. Like it was. Like it was.",
            Who::Nell => "Mum said everyone came to the last one. Now I see why.",
            Who::Teo => "Gran's crying. I'm not. It's the sawdust. From your beams.",
        };
    }
    match who {
        Who::Mabel => "Church this morning, dear. Otto rang the bell himself. Twice.",
        Who::Otto => "Bell's sound. Rang it at dawn. Mabel says I rang it too long.",
        Who::June => "The children sing at church now. Badly. Lovely, though.",
        Who::Hank => "Church. I stand at the back. Near the door. Old habit.",
        Who::Rosa => "My mother was married here. Well, where it stands now.",
        Who::Nell => "Church in the morning, the farm after. Like at home.",
        Who::Teo => "I check the pews every week. They don't creak. Good benches.",
    }
}

/// The church's bell, rung `BELL_STROKES` times at the start of dusk and of
/// dawn once the church stands, heard in town where it hangs (D38).
pub fn step(world: &World, events: &mut Vec<Event>) {
    if !built(world, Project::Church) {
        return;
    }
    let tick = world.clock.tick;
    let [dusk, _, dawn, _] = world.tuning.clock.bounds();
    let rings = [dusk, dawn].iter().any(|&from| {
        tick >= from && tick - from < BELL_STROKES * BELL_EVERY && (tick - from).is_multiple_of(BELL_EVERY)
    });
    if rings && let Some(at) = bell(&world.town.map) {
        events.push(Event::ChurchBell { x: at.x, y: at.y });
    }
}

/// The steps the bell swings after a stroke, and those it takes each way.
const SWING_STEPS: u32 = 64;
const SWING_BEAT: u32 = 8;

/// The frame of the church's bell while it swings (D112), from a stroke of it
/// until it hangs still; none between.
pub fn bell_frame(world: &World) -> Option<u32> {
    if !built(world, Project::Church) {
        return None;
    }
    if world.ending.is_some() {
        return crate::ending::since_stroke(world).and_then(swing);
    }
    let tick = world.clock.tick;
    let [dusk, _, dawn, _] = world.tuning.clock.bounds();
    let since = [dusk, dawn].into_iter().filter_map(|from| tick.checked_sub(from)).find(|&since| since < BELL_STROKES * BELL_EVERY)?;
    swing(since % BELL_EVERY)
}

/// The bell's frame `since` steps after a stroke: out, back through the
/// middle, and out the other way.
fn swing(since: u32) -> Option<u32> {
    match since / SWING_BEAT % 4 {
        _ if since >= SWING_STEPS => None,
        0 => Some(0),
        2 => Some(1),
        _ => None,
    }
}

/// Where the church's bell hangs, in the world.
pub fn bell(map: &Map) -> Option<Vec2> {
    base(map, Project::Church).map(|at| at + BELL)
}

/// The lines of `who`'s talk remembering projects they spoke for, standing;
/// the church's, which is of the vows, once the logger has been to them.
pub fn remembered(world: &World, who: Who) -> Vec<&'static str> {
    (world.projects.built.iter())
        .filter(|&&(project, _)| project.speaker() == who && !(project == Project::Church && vows_wait(world)))
        .map(|(project, _)| project.remembered())
        .collect()
}

/// The stage's lanterns, lit from dusk to dawn once it stands.
pub fn lamps(world: &World) -> Vec<Vec2> {
    if !built(world, Project::Stage) {
        return Vec::new();
    }
    let Some(at) = base(&world.town.map, Project::Stage) else { return Vec::new() };
    LANTERNS.iter().map(|&lantern| at + lantern).collect()
}

/// The frame of `project`'s sprite now.
pub fn frame(world: &World, project: Project) -> u32 {
    if built(world, project) {
        STANDING_FRAME
    } else if world.projects.framed == Some(project) {
        FRAME_FRAME
    } else {
        LOT_FRAME
    }
}

/// The sprite and frame `project`'s lot is drawn with now: the stage's own,
/// or a home's lot and frame, and standing, its own of `LANE_HOME`; the
/// nursery's own, standing with its bed as the shelves are; the church's own.
pub fn look(world: &World, project: Project) -> (&'static str, u32) {
    if project == Project::Church {
        return (CHURCH, frame(world, project));
    }
    if project == Project::Nursery {
        return match frame(world, project) {
            STANDING_FRAME => (NURSERY, bed(world)),
            frame => (NURSERY, frame),
        };
    }
    match (project.home(), frame(world, project)) {
        (None, frame) => (SPRITE, frame),
        (Some((home, _)), STANDING_FRAME) => (LANE_HOME, (home - town::HOMES) as u32),
        (Some(_), frame) => (HOME_LOT, frame),
    }
}

/// The frame of the nursery's bed standing: full while neither of its
/// shelves waits for its morning, a few pots while one has more than half
/// its week to wait, and more after.
pub fn bed(world: &World) -> u32 {
    let day = world.clock.day;
    let shelves = [world.seeds.acorns, world.seeds.maples];
    let wait = (shelves.iter()).filter(|shelf| shelf.refill > 0).map(|shelf| shelf.refill.saturating_sub(day)).max();
    match wait {
        None => BED_FULL,
        Some(days) if days > crate::shop::WEEK / 2 => BED_FEW,
        Some(_) => BED_SOME,
    }
}

/// Whether `who` lives in a home down the lane yet: it stood before today
/// (M18b). The five of the square always have.
pub fn moved_in(world: &World, who: Who) -> bool {
    match Project::ALL.into_iter().find(|project| project.home().is_some_and(|(_, held)| held == who)) {
        None => true,
        Some(project) => stood(world, project).is_some_and(|day| day < world.clock.day),
    }
}

/// The homes down the lane standing, by their place in `folk::Who::home`'s
/// count.
pub fn homes(world: &World) -> Vec<usize> {
    (Project::ALL.into_iter()).filter(|&project| built(world, project)).filter_map(|project| project.home()).map(|(home, _)| home).collect()
}

/// The feet of each lot in town, for the figures' order: its base's y.
pub fn feet(world: &World) -> Vec<(i32, Project)> {
    (Project::ALL.into_iter())
        .filter_map(|project| base(&world.town.map, project).map(|at| (at.y as i32, project)))
        .collect()
}

/// The feet of the pile of the project taken, while it has logs on it.
pub fn pile_feet(world: &World) -> Option<i32> {
    let project = world.projects.taken?;
    (!world.projects.logs.is_empty()).then(|| pile_rect(&world.town.map, project).bottom() as i32)
}

/// The pile's box: 12 by 28 in the middle of its cells, as the cabin's.
pub fn pile_rect(map: &Map, project: Project) -> Rect {
    let cells = rect(map, project, project.pile());
    let (w, h) = (crate::rail::WIDTH as f32, crate::rail::CAR_LEN as f32);
    Rect::new(cells.center().x - w / 2.0, cells.center().y - h / 2.0, w, h)
}

/// The zone of the project taken, flat on the ground.
pub fn draw_ground(world: &World, d: &mut DrawList) {
    let Some(project) = world.projects.taken else { return };
    crate::marks::zone(world, zone(&world.town.map, project), (ZONE_TAG, 0), d);
}

/// Each lot's shadow, and the shadows of the benches brought or standing.
pub fn draw_shadows(world: &World, d: &mut DrawList) {
    let map = &world.town.map;
    for (index, project) in Project::ALL.into_iter().enumerate() {
        let Some(at) = base(map, project) else { continue };
        let (sprite, frame) = look(world, project);
        d.sprite(sprite, at + town::SHOP_SHADOW)
            .frame(frame)
            .blend(Blend::Darker)
            .tag(LOT_SHADOW_TAG, index as u32);
    }
}

/// A lot as it stands now, among the figures.
pub fn draw_lot(world: &World, project: Project, d: &mut DrawList) {
    let Some(at) = base(&world.town.map, project) else { return };
    let index = Project::ALL.iter().position(|&held| held == project).unwrap_or(0);
    let (sprite, frame) = look(world, project);
    d.sprite(crate::seasons::sprite_now(world, sprite), at).frame(frame).tag(LOT_TAG, index as u32);
    if built(world, project)
        && let Some((home, _)) = project.home()
        && town::home_lit(world, home)
    {
        crate::clock::draw_panes(world, at, &crate::clock::HOME_PANES, home as u32, d);
    }
    if project == Project::Church
        && let Some(swing) = bell_frame(world)
    {
        d.sprite("church_bell", at + BELL).frame(swing).tag(LOT_TAG, index as u32);
    }
}

/// The logs brought, lying in a pile by the lot of the project taken.
pub fn draw_pile(world: &World, d: &mut DrawList) {
    let Some(project) = world.projects.taken else { return };
    let pile = pile_rect(&world.town.map, project);
    for (index, piece) in world.projects.logs.iter().enumerate() {
        let layer = (index / 2) as f32;
        let x = pile.x + if index % 2 == 0 { 3.0 } else { 9.0 };
        let long = (piece.half_meters * crate::wood::PX_PER_M / 2) as f32;
        let butt = vec2(x, (pile.bottom() - long - layer * 2.0).round());
        crate::cow::draw_log(butt, vec2(0.0, 1.0), piece, (PILE_TAG, piece.id), d);
    }
}

/// The benches of the stage, as props of the town: where each will stand, once
/// brought toward it or once it stands.
pub fn benches(world: &World) -> Vec<town::Prop> {
    let map = &world.town.map;
    let count = if built(world, Project::Stage) || world.projects.framed == Some(Project::Stage) {
        map.spawns_of(BENCH).count() / BENCH_CELLS
    } else if taken(world, Project::Stage) {
        brought(world, Want::Goods(Good::Bench)) as usize
    } else {
        0
    };
    (map.spawns_of(BENCH).step_by(BENCH_CELLS).take(count))
        .map(|cell| {
            let rect = map.cell_rect(cell);
            town::Prop::at("bench", vec2(rect.x, rect.bottom()), Some(vec2(2.0, 1.0)))
        })
        .collect()
}

/// At most one project taken, none of it framed or standing; the parts
/// brought only toward the one taken and no more than it wants, and none left
/// to want; none framed and standing, nor standing twice; and the vows only
/// once the church stands.
pub fn check(world: &World) -> Result<(), String> {
    let projects = &world.projects;
    match projects.taken {
        None if !projects.logs.is_empty() || !projects.goods.is_empty() => {
            return Err(format!(
                "{} logs and {} goods brought with no project taken",
                projects.logs.len(),
                projects.goods.len()
            ));
        }
        None => {}
        Some(project) => {
            if finished(world, project) {
                return Err(format!("{project:?} is taken and framed or standing"));
            }
            for piece in &projects.logs {
                if !wants(world, project).iter().any(|&(want, _)| fits(want, piece)) {
                    return Err(format!("log {} of {} half meters by the {project:?}'s lot is not wanted", piece.id, piece.half_meters));
                }
            }
            for &(want, count) in wants(world, project) {
                if brought(world, want) > count {
                    return Err(format!("{} of {want:?} brought toward the {project:?}, more than {count}", brought(world, want)));
                }
            }
            if left(world) == 0 {
                return Err(format!("every part of the {project:?} is in and it is still taken"));
            }
        }
    }
    if let Some(project) = projects.framed
        && built(world, project)
    {
        return Err(format!("{project:?} is framed and standing"));
    }
    for (index, (project, _)) in projects.built.iter().enumerate() {
        if projects.built[index + 1..].iter().any(|(held, _)| held == project) {
            return Err(format!("{project:?} stands twice"));
        }
    }
    if let Some(day) = projects.vows
        && stood(world, Project::Church).is_none_or(|from| day < from)
    {
        return Err(format!("the vows on day {day} with the church standing {:?}", stood(world, Project::Church)));
    }
    Ok(())
}
