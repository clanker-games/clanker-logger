//! Quests (D55, D57): the townsfolk's asks, posted on the notice board on the
//! square. Reading the board (`a` facing it) opens its menu, a row an ask: who
//! asks, what and how many, and the pay; `a` takes one, up to `MAX_TAKEN` at
//! once. Talking to the one who asked, wherever their day has them, with some
//! of what they want in the arms hands it over (D59): a log, or an armful of
//! goods, as much as they still want of it, `given` counting it up; or it is
//! unloaded from the truck's bed at their door (`errand`). With the last of
//! it they pay, more than the general store or an order would, thank the
//! logger, and from then on remember it in a line of their own talk, where it
//! takes the place of the line that hinted at it. Short of it, they say what
//! they are still hoping for.
//!
//! Each person has a short chain of asks (D57), from `docs/townsfolk.md`: each
//! is posted once the one before it is done (`after`), and one for maple once
//! maple has reached stock (D47). Most ask for the workshop's goods (D53),
//! made at home and taken to town in the arms or on the truck (D59); some ask
//! for logs of a species and length, brought the same way, those too heavy to
//! lift on the truck alone. Otto's clock asks for money too, toward its face
//! (`fee`), handed over with the last of it.
//!
//! Every ask done leaves its mark on the town (`town::changes`): a stool by the
//! roses, a fence, a bench, a clock, birdhouses, a jetty and a boat, stalls,
//! and last of all, Rosa's, a market on the square every seventh day
//! (`market_day`), when the townsfolk spend the day there and the general
//! store pays half again for goods.
//!
//! Two asks stand apart from the chains (D87): Otto's for oak quarters, once
//! oak has reached stock, and Hank's for maple, once maple has; each done,
//! the farm sells a few acorns or maple saplings a week (`shop::Seeds`).
//! Once the town's nursery stands (D88, M18c), which sells both, neither is
//! posted any more.
//!
//! The asks are content, here in code, as the townsfolk's lines are. What is
//! taken and done is kept in a save.

use serde::{Deserialize, Serialize};

use crate::folk::Who;
use crate::{Event, Good, Species, World};

/// The most asks taken at once.
pub const MAX_TAKEN: usize = 3;

/// Days from one market day to the next.
pub const MARKET_EVERY: u32 = 7;

/// An ask of one of the townsfolk.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Quest {
    /// Mabel's stool, to kneel on in her rose beds.
    Kneeler,
    /// Mabel's fence posts, for a fence round her roses.
    Fence,
    /// Otto's bench by the roses, on the quiet, for Mabel.
    Garden,
    /// Otto's clock for the square: a post and money toward its face.
    Clock,
    /// Otto's maple chairs for the porch, for forty years wed.
    Porch,
    /// June's birdhouse, for her window.
    Window,
    /// June's birdhouses, one by every door.
    Doors,
    /// June's stools, for a schoolroom under the old tree.
    School,
    /// Hank's stool, somewhere dry to sit by the pond.
    PondStool,
    /// Hank's logs for a jetty.
    Jetty,
    /// Hank's maple logs for a boat.
    Boat,
    /// Rosa's fourth bench for the square.
    Bench,
    /// Rosa's logs for the frames of two market stalls.
    Stalls,
    /// Rosa's maple tables, and the market back on the square.
    Market,
    /// Otto's oak quarters (D87), for the timber he hauled in his day; done,
    /// the farm sells acorns.
    Oaks,
    /// Hank's maple logs for the pond's boathouse (D87); done, the farm sells
    /// maple saplings.
    Maples,
    /// Nell's maple table for her farmhouse down the lane (D88, M18b), once
    /// her hens are fenced.
    NellTable,
    /// Nell's fence posts, for her hens: her first ask.
    NellPosts,
    /// Teo's two maple chairs for their workshop down the lane, after the
    /// logs.
    TeoChairs,
    /// Teo's pine logs, to show their joinery: their first ask.
    TeoLogs,
}

/// What an ask wants, of which it asks a count.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Want {
    /// Goods of the workshop.
    Goods(Good),
    /// Logs of a species and a length in half meters.
    Logs(Species, u32),
    /// Logs of a species this long in half meters or longer (D87).
    Longer(Species, u32),
}

impl Want {
    /// The species it is of, which must be known for it to be posted.
    pub fn species(self) -> Species {
        match self {
            Want::Goods(good) => good.species(),
            Want::Logs(species, _) | Want::Longer(species, _) => species,
        }
    }
}

impl Quest {
    /// Every ask, in the order the board lists them: the first of each chain,
    /// then the rest roughly as a game reaches them.
    pub const ALL: [Quest; 20] = [
        Quest::Kneeler,
        Quest::Window,
        Quest::PondStool,
        Quest::Bench,
        Quest::Garden,
        Quest::Fence,
        Quest::Doors,
        Quest::Jetty,
        Quest::Clock,
        Quest::School,
        Quest::Stalls,
        Quest::Porch,
        Quest::Boat,
        Quest::Market,
        Quest::Oaks,
        Quest::Maples,
        Quest::NellPosts,
        Quest::TeoLogs,
        Quest::NellTable,
        Quest::TeoChairs,
    ];

    /// Who asks.
    pub fn giver(self) -> Who {
        match self {
            Quest::Kneeler | Quest::Fence => Who::Mabel,
            Quest::Garden | Quest::Clock | Quest::Porch | Quest::Oaks => Who::Otto,
            Quest::Window | Quest::Doors | Quest::School => Who::June,
            Quest::PondStool | Quest::Jetty | Quest::Boat | Quest::Maples => Who::Hank,
            Quest::Bench | Quest::Stalls | Quest::Market => Who::Rosa,
            Quest::NellTable | Quest::NellPosts => Who::Nell,
            Quest::TeoChairs | Quest::TeoLogs => Who::Teo,
        }
    }

    /// What is asked for, and how many.
    pub fn wants(self) -> (Want, u32) {
        match self {
            Quest::Kneeler => (Want::Goods(Good::Stool), 1),
            Quest::Fence => (Want::Goods(Good::Posts), 3),
            Quest::Garden => (Want::Goods(Good::Bench), 1),
            Quest::Clock => (Want::Logs(Species::Pine, 10), 1),
            Quest::Porch => (Want::Goods(Good::Chair), 2),
            Quest::Window => (Want::Goods(Good::Birdhouse), 1),
            Quest::Doors => (Want::Goods(Good::Birdhouse), 4),
            Quest::School => (Want::Goods(Good::Stool), 6),
            Quest::PondStool => (Want::Goods(Good::Stool), 1),
            Quest::Jetty => (Want::Logs(Species::Pine, 6), 4),
            Quest::Boat => (Want::Logs(Species::Maple, 8), 2),
            Quest::Bench => (Want::Goods(Good::Bench), 1),
            Quest::Stalls => (Want::Logs(Species::Pine, 4), 6),
            Quest::Market => (Want::Goods(Good::Table), 2),
            Quest::Oaks => (Want::Longer(Species::Oak, 6), 12),
            Quest::Maples => (Want::Logs(Species::Maple, 8), 8),
            Quest::NellTable => (Want::Goods(Good::Table), 1),
            Quest::NellPosts => (Want::Goods(Good::Posts), 4),
            Quest::TeoChairs => (Want::Goods(Good::Chair), 2),
            Quest::TeoLogs => (Want::Logs(Species::Pine, 8), 6),
        }
    }

    /// What it pays: half again what the general store pays for the goods (D53)
    /// or an order for the logs (D16), rounded. *Chosen to be judged.*
    pub fn pay(self) -> u32 {
        match self {
            Quest::Kneeler => 70,
            Quest::Fence => 340,
            Quest::Garden => 150,
            Quest::Clock => 75,
            Quest::Porch => 600,
            Quest::Window => 40,
            Quest::Doors => 150,
            Quest::School => 405,
            Quest::PondStool => 70,
            Quest::Jetty => 180,
            Quest::Boat => 480,
            Quest::Bench => 150,
            Quest::Stalls => 180,
            Quest::Market => 1500,
            Quest::Oaks => 1100,
            Quest::Maples => 1950,
            Quest::NellTable => 750,
            Quest::NellPosts => 450,
            Quest::TeoChairs => 600,
            Quest::TeoLogs => 360,
        }
    }

    /// The money handed over with it, toward what the town buys: Otto's $200
    /// for the clock's face.
    pub fn fee(self) -> u32 {
        match self {
            Quest::Clock => 200,
            _ => 0,
        }
    }

    /// The ask that must be done before this one is posted, if any: the one
    /// before it in its giver's chain.
    pub fn after(self) -> Option<Quest> {
        match self {
            Quest::Fence => Some(Quest::Kneeler),
            Quest::Clock => Some(Quest::Garden),
            Quest::Porch => Some(Quest::Clock),
            Quest::Doors => Some(Quest::Window),
            Quest::School => Some(Quest::Doors),
            Quest::Jetty => Some(Quest::PondStool),
            Quest::Boat => Some(Quest::Jetty),
            Quest::Stalls => Some(Quest::Bench),
            Quest::Market => Some(Quest::Stalls),
            Quest::NellTable => Some(Quest::NellPosts),
            Quest::TeoChairs => Some(Quest::TeoLogs),
            _ => None,
        }
    }

    /// The note pinned on the board, at the foot of its menu.
    pub fn note(self) -> &'static str {
        match self {
            Quest::Kneeler => "A little stool to kneel on in my rose beds. - Mabel",
            Quest::Fence => "Three fence posts, for a fence round my roses. - Mabel",
            Quest::Garden => "A bench by the roses. On the quiet. Not a word to Mabel. - Otto",
            Quest::Clock => "A 5 m pine post for a clock, and $200 for its face. - Otto",
            Quest::Porch => "Two maple chairs for the porch. Forty years wed. - Otto",
            Quest::Window => "A birdhouse for my window, for the children! - June",
            Quest::Doors => "Four birdhouses, one by every door on the square! - June",
            Quest::School => "Six stools, for lessons under the old tree! - June",
            Quest::PondStool => "Stool. For the pond. Bank's wet. - Hank",
            Quest::Jetty => "Four 3 m pine logs for a jetty. Bring them by. - Hank",
            Quest::Boat => "Two 4 m maple logs, for a boat. Had one once. - Hank",
            Quest::Bench => "A fourth bench for the square. Three is too few. - Rosa",
            Quest::Stalls => "Six 2 m pine logs, for the frames of two stalls. - Rosa",
            Quest::Market => "Two maple tables for the stalls. Bring the market back. - Rosa",
            Quest::Oaks => "Twelve oak quarters, 3 m or more. Hauled oak in my day. - Otto",
            Quest::Maples => "Eight 4 m maple logs, for a boathouse. Bring them by. - Hank",
            Quest::NellTable => "A table for my farmhouse, big enough for the lane. - Nell",
            Quest::NellPosts => "Four fence posts, for a run for my hens. - Nell",
            Quest::TeoChairs => "Two chairs for my workshop. Not my own make. - Teo",
            Quest::TeoLogs => "Six 4 m pine logs. I'll show you a proper joint. - Teo",
        }
    }

    /// What they say while it is taken and the logger is short of it.
    pub fn waiting(self) -> &'static str {
        match self {
            Quest::Kneeler => "A little stool, dear, when you can. My knees will thank you.",
            Quest::Fence => "Three fence posts, dear, when you have them. The roses can wait.",
            Quest::Garden => "The bench. One. By the roses. Not a word to Mabel, mind.",
            Quest::Clock => "A post of five meters, pine. And two hundred for the face.",
            Quest::Porch => "Two chairs, maple. Spring's coming. So is forty years.",
            Quest::Window => "One birdhouse! The children check my window every morning.",
            Quest::Doors => "Four birdhouses, one for every door! Are they coming along?",
            Quest::School => "Six stools for my pupils! They're so tired of the floor.",
            Quest::PondStool => "That stool. Bank's no drier, mind. Just saying.",
            Quest::Jetty => "Four logs, pine, three meters. Leave them by my door.",
            Quest::Boat => "Two maple logs, four meters. No hurry. Some hurry.",
            Quest::Bench => "A bench, child, when you can. The square's waited this long.",
            Quest::Stalls => "Six logs of pine, child, two meters each. For the frames.",
            Quest::Market => "Two maple tables, child, and the stalls are ready.",
            Quest::Oaks => "Twelve quarters, oak, three meters or better. On the truck's fine.",
            Quest::Maples => "Eight maple logs, four meters. Boat wants a roof.",
            Quest::NellTable => "A table, maple, when you can. We eat off a crate just now.",
            Quest::NellPosts => "Four posts for the hens. They're in the kitchen. Hurry!",
            Quest::TeoChairs => "Two chairs. I sit on the sawhorse. It's not good for me.",
            Quest::TeoLogs => "Six pine, four meters. Truck them down the lane, easy.",
        }
    }

    /// What they say as they take it.
    pub fn thanks(self) -> &'static str {
        match self {
            Quest::Kneeler => "Oh, it's just right! I'll be in those beds all day now, dear.",
            Quest::Fence => "Oh, they're perfect! Otto, come and see! Here, for your trouble.",
            Quest::Garden => "Good weight to it. She'll sit there forty years more, I'd say.",
            Quest::Clock => "Five meters exactly. The face goes up today. Here, for the post.",
            Quest::Porch => "Maple. They'll last. Like us. Don't tell Mabel I said that.",
            Quest::Window => "It's lovely! We'll count who moves in. Here, with our thanks!",
            Quest::Doors => "Four! A bird by every door, at last. My dream, come true!",
            Quest::School => "Six! A schoolroom under the old tree! Wait till they see!",
            Quest::PondStool => "Dry seat. Fish still won't bite. Not the stool's fault.",
            Quest::Jetty => "Good logs. I'll have that jetty up by morning. Here.",
            Quest::Boat => "Maple. She'll row like a dream. Don't tell Otto I said that.",
            Quest::Bench => "There. Four benches. A start, child. Sit with me a while.",
            Quest::Stalls => "Frames for two stalls. My mother would know them. Thank you.",
            Quest::Market => "Maple tables, like my mother's. Market day, every week.",
            Quest::Oaks => "Real oak. Haven't seen the like in years. The farm has acorns now.",
            Quest::Maples => "Boathouse'll be dry by spring. Farm's got maple saplings now. Plant some.",
            Quest::NellTable => "A table for the whole lane! Supper at mine. Bring Teo.",
            Quest::NellPosts => "The hens are out of my kitchen. My kettle thanks you. Here.",
            Quest::TeoChairs => "Someone else's chairs. Good ones, too. I'll learn from these.",
            Quest::TeoLogs => "Straight and true. Come by, I'll cut you a dovetail.",
        }
    }

    /// A line of their talk from then on, remembering it.
    pub fn remembered(self) -> &'static str {
        match self {
            Quest::Kneeler => "My knees are much happier with that stool, dear. So am I.",
            Quest::Fence => "Have you seen my roses behind their fence? Not one trampled since.",
            Quest::Garden => "Mabel sits on that bench every evening. Thinks it was her idea.",
            Quest::Clock => "Clock's two minutes behind the train. Train's right, of course.",
            Quest::Porch => "We sit out at dusk now, Mabel and I. Count the trains home.",
            Quest::Window => "A wren lives in my birdhouse now! The children named her Pip.",
            Quest::Doors => "Birds by every door! The children count them every morning.",
            Quest::School => "Lessons under the old tree every morning now. Come and listen!",
            Quest::PondStool => "Good stool, that. Dry as a bone. Fish still won't bite.",
            Quest::Jetty => "Fish from the end of my jetty now. Still nothing. Deeper, mind.",
            Quest::Boat => "Rowed out at dawn. Caught nothing. Best morning in years.",
            Quest::Bench => "Four benches now. Somebody sits on every one, most days.",
            Quest::Stalls => "Those stall frames stand there waiting. Like I used to.",
            Quest::Market => "Market day each week, child. The square's alive again.",
            Quest::Oaks => "Plant an acorn where a giant stood. Your grandchildren will thank you.",
            Quest::Maples => "Boat sleeps dry now. Plant maple, mind. Someone has to.",
            Quest::NellTable => "Supper at my table Sundays. Teo brings the bread. Badly.",
            Quest::NellPosts => "Hens in their run, eggs on the table. Farming, at last.",
            Quest::TeoChairs => "I sit in your chairs and think about joints. Good thinking.",
            Quest::TeoLogs => "Made Gran a rocking chair from your pine. She cried. Don't tell.",
        }
    }
}

/// What `quest` asks for in words: "3 Fence posts", "2 Birdhouses", "4 Pine
/// 3m", and Otto's post with its fee, "Pine 5m +$200".
pub fn wanted(quest: Quest) -> String {
    let (want, count) = quest.wants();
    let what = want_name(want, count);
    match quest.fee() {
        0 => format!("{count} {what}"),
        fee => format!("{what} +${fee}"),
    }
}

/// What `count` of `want` are called: "Fence posts", "Bench", "Benches",
/// "Pine 3m", "Oak 3m+".
pub fn want_name(want: Want, count: u32) -> String {
    match want {
        Want::Goods(good) => {
            let name = good.name();
            let plural = match () {
                _ if count == 1 || name.ends_with('s') => "",
                _ if name.ends_with("ch") => "es",
                _ => "s",
            };
            format!("{name}{plural}")
        }
        Want::Logs(species, half_meters) => format!("{} {}m", species.name(), meters(half_meters)),
        Want::Longer(species, half_meters) => format!("{} {}m+", species.name(), meters(half_meters)),
    }
}

/// Half meters as meters, "3" or "3.5".
fn meters(half_meters: u32) -> String {
    match half_meters % 2 {
        0 => format!("{}", half_meters / 2),
        _ => format!("{}.5", half_meters / 2),
    }
}

/// The asks taken and done, in the order they were, how much of each ask
/// taken has been handed over, and the first market day once Rosa's tables
/// are in.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Quests {
    pub taken: Vec<Quest>,
    pub done: Vec<Quest>,
    /// How many of what each ask taken wants are handed over already (D59),
    /// for those with any.
    pub given: Vec<(Quest, u32)>,
    /// The day of the first market, the morning after the tables are handed
    /// over; 0 before.
    pub market_from: u32,
}

/// Whether `quest` is done.
pub fn done(world: &World, quest: Quest) -> bool {
    world.quests.done.contains(&quest)
}

/// Whether `quest` is taken and not yet done.
pub fn taken(world: &World, quest: Quest) -> bool {
    world.quests.taken.contains(&quest)
}

/// Whether `quest` is on the board for the taking: not taken or done, its
/// giver living in the town (D88), the ask before it done, and what it wants
/// of a species the logger knows; Otto's oak and Hank's maple not once the
/// nursery stands (M18c), which sells what they would open.
pub fn posted(world: &World, quest: Quest) -> bool {
    let species = quest.wants().0.species();
    !taken(world, quest)
        && !done(world, quest)
        && crate::projects::moved_in(world, quest.giver())
        && quest.after().is_none_or(|before| done(world, before))
        && (species == Species::Pine || world.known.contains(&species))
        && !closed(world, quest)
}

/// Whether `quest` is one the town no longer asks and never will: Otto's oak
/// or Hank's maple, not taken by the time the nursery stood (M18c).
pub fn closed(world: &World, quest: Quest) -> bool {
    matches!(quest, Quest::Oaks | Quest::Maples)
        && !taken(world, quest)
        && !done(world, quest)
        && crate::projects::built(world, crate::projects::Project::Nursery)
}

/// The board's rows: every ask posted or taken, in the board's order.
pub fn board(world: &World) -> Vec<Quest> {
    (Quest::ALL.into_iter()).filter(|&quest| posted(world, quest) || taken(world, quest)).collect()
}

/// How many of what `quest` asks for are handed over already.
pub fn given(world: &World, quest: Quest) -> u32 {
    (world.quests.given.iter()).find(|(held, _)| *held == quest).map_or(0, |&(_, count)| count)
}

/// How many more of what `quest` asks for it still wants.
pub fn still(world: &World, quest: Quest) -> u32 {
    quest.wants().1.saturating_sub(given(world, quest))
}

/// Whether `want` is a log `piece`.
pub fn wants_piece(want: Want, piece: &crate::Piece) -> bool {
    match want {
        Want::Goods(_) => false,
        Want::Logs(species, half_meters) => piece.species == species && piece.half_meters == half_meters,
        Want::Longer(species, half_meters) => piece.species == species && piece.half_meters >= half_meters,
    }
}

/// How many of what `quest` still wants the logger has in their arms: an
/// armful of its goods, or its log, at most what it still wants.
pub fn in_arms(world: &World, quest: Quest) -> u32 {
    let (want, _) = quest.wants();
    let held = match want {
        Want::Goods(good) => world.arms.filter(|arms| arms.good == good).map_or(0, |arms| arms.count),
        Want::Logs(..) | Want::Longer(..) => u32::from(world.carry.as_ref().is_some_and(|piece| wants_piece(want, piece))),
    };
    held.min(still(world, quest))
}

/// How many of what `quest` still wants is on the truck's bed, at most what it
/// still wants.
pub fn on_bed(world: &World, quest: Quest) -> u32 {
    let (want, _) = quest.wants();
    let Some(truck) = &world.truck else { return 0 };
    let held = match want {
        Want::Goods(good) => (truck.goods.iter()).filter(|load| load.good == good).map(|load| load.count).sum::<u32>(),
        Want::Logs(..) | Want::Longer(..) => truck.load.iter().filter(|piece| wants_piece(want, piece)).count() as u32,
    };
    held.min(still(world, quest))
}

/// Whether handing over `count` more of `quest` would be taken: some, and if it
/// is the last of it, the money for its fee.
pub fn takes(world: &World, quest: Quest, count: u32) -> bool {
    count > 0 && (count < still(world, quest) || world.money >= quest.fee())
}

/// Whether the logger can hand over some of what `quest` wants from their
/// arms now.
pub fn ready(world: &World, quest: Quest) -> bool {
    taken(world, quest) && takes(world, quest, in_arms(world, quest))
}

/// The first ask of `who` taken and not done, if any.
pub fn due(world: &World, who: Who) -> Option<Quest> {
    (world.quests.taken.iter().copied()).find(|quest| quest.giver() == who)
}

/// The lines of `who`'s talk that remember asks of theirs done, in the order
/// they were done.
pub fn remembered(world: &World, who: Who) -> Vec<&'static str> {
    (world.quests.done.iter()).filter(|quest| quest.giver() == who).map(|quest| quest.remembered()).collect()
}

/// Whether today is a market day: every `MARKET_EVERY` days from the morning
/// after Rosa's tables were handed over.
pub fn market_day(world: &World) -> bool {
    let from = world.quests.market_from;
    done(world, Quest::Market) && from > 0 && world.clock.day >= from && (world.clock.day - from).is_multiple_of(MARKET_EVERY)
}

/// Takes `quest` from the board, unless `MAX_TAKEN` are taken already, which is
/// refused. Returns whether it was taken.
pub fn take(world: &mut World, quest: Quest, events: &mut Vec<Event>) -> bool {
    if !posted(world, quest) {
        return false;
    }
    if world.quests.taken.len() >= MAX_TAKEN {
        events.push(Event::QuestRefused { quest });
        return false;
    }
    world.quests.taken.push(quest);
    events.push(Event::QuestTaken { quest });
    true
}

/// Hands over what of `quest` the logger has in their arms, as much as it
/// still wants, which must be taken (`ready`). Returns whether that was the
/// last of it, and the ask is done.
pub fn give(world: &mut World, quest: Quest, events: &mut Vec<Event>) -> bool {
    let count = in_arms(world, quest);
    match quest.wants().0 {
        Want::Goods(_) => crate::haul::drop_from_arms(world, count),
        Want::Logs(..) | Want::Longer(..) => world.carry = None,
    }
    hand_over(world, quest, count, events)
}

/// Unloads what of `quest` is on the truck's bed at its giver's door, as much
/// as it still wants, which must be taken. Returns whether that was the last
/// of it, and the ask is done.
pub fn give_from_bed(world: &mut World, quest: Quest, events: &mut Vec<Event>) -> bool {
    let mut count = on_bed(world, quest);
    let want = quest.wants().0;
    let Some(truck) = world.truck.as_mut() else { return false };
    let given = count;
    match want {
        Want::Goods(good) => {
            for load in truck.goods.iter_mut().rev().filter(|load| load.good == good) {
                let off = load.count.min(count);
                load.count -= off;
                count -= off;
            }
            truck.goods.retain(|load| load.count > 0);
        }
        Want::Logs(..) | Want::Longer(..) => truck.load.retain(|piece| {
            let off = count > 0 && wants_piece(want, piece);
            count -= u32::from(off);
            !off
        }),
    }
    hand_over(world, quest, given, events)
}

/// Counts `count` more of `quest` handed over, and with the last of it, done.
fn hand_over(world: &mut World, quest: Quest, count: u32, events: &mut Vec<Event>) -> bool {
    let so_far = given(world, quest) + count;
    world.quests.given.retain(|(held, _)| *held != quest);
    if so_far < quest.wants().1 {
        world.quests.given.push((quest, so_far));
        events.push(Event::Given {
            quest,
            count,
            given: so_far,
        });
        return false;
    }
    finish(world, quest, events);
    true
}

/// The ask done: the fee leaves the money and the pay is added to it, and its
/// mark is made on the town.
fn finish(world: &mut World, quest: Quest, events: &mut Vec<Event>) {
    world.money = world.money.saturating_sub(quest.fee()).saturating_add(quest.pay());
    world.quests.taken.retain(|&held| held != quest);
    world.quests.done.push(quest);
    if quest == Quest::Market {
        world.quests.market_from = world.clock.day + 1;
    }
    events.push(Event::QuestDone {
        quest,
        pay: quest.pay(),
        money: world.money,
    });
    crate::town::reshape(world);
}

/// Hands over everything `quest` asks for at once, as if brought: for a test
/// or a start that has the ask done.
pub fn deliver(world: &mut World, quest: Quest, events: &mut Vec<Event>) {
    world.quests.given.retain(|(held, _)| *held != quest);
    finish(world, quest, events);
}

/// No ask both taken and done, nor twice in either; no more than `MAX_TAKEN`
/// taken; every ask taken or done had the one before it done; and a first
/// market day once the market is back, and only then.
pub fn check(world: &World) -> Result<(), String> {
    let quests = &world.quests;
    if quests.taken.len() > MAX_TAKEN {
        return Err(format!("{} asks taken, more than {MAX_TAKEN}", quests.taken.len()));
    }
    for (index, quest) in quests.taken.iter().enumerate() {
        if quests.taken[index + 1..].contains(quest) || quests.done.contains(quest) {
            return Err(format!("{quest:?} is taken twice, or taken and done"));
        }
    }
    for (index, quest) in quests.done.iter().enumerate() {
        if quests.done[index + 1..].contains(quest) {
            return Err(format!("{quest:?} is done twice"));
        }
    }
    for quest in quests.taken.iter().chain(&quests.done) {
        if let Some(before) = quest.after()
            && !quests.done.contains(&before)
        {
            return Err(format!("{quest:?} is under way before {before:?} is done"));
        }
    }
    for &(quest, count) in &quests.given {
        if !quests.taken.contains(&quest) || count == 0 || count >= quest.wants().1 {
            return Err(format!("{count} of {quest:?} handed over, taken {}", quests.taken.contains(&quest)));
        }
    }
    if quests.done.contains(&Quest::Market) != (quests.market_from > 0) {
        return Err(format!("the market's first day is {} with its tables {:?}", quests.market_from, quests.done));
    }
    Ok(())
}
