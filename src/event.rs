//! The facts the game emits during a step, which `sim` writes out, tests read,
//! and `sound` and `save` answer to.

use engine::prelude::*;
use serde::Serialize;

use crate::{Facing, Good, Item, Tool, animals, book, fishing, errand, folk, giants, kiln, planting, projects, quests, town, warehouse, workshop};

/// A fact the game emits during a step.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Event {
    /// `tool` bit tree `tree`, which has now taken `chops`.
    Chopped { tree: u32, chops: u32, tool: Tool },
    /// The last chop of tree `tree` was refused: its fall `toward` is blocked.
    FellRefused { tree: u32, toward: Facing },
    /// Giant `id`, a tree or its log, was refused `why` (D87).
    GiantRefused { id: u32, why: giants::Refusal },
    /// Tree `tree` fell `toward` and is now trunk `trunk`, `meters` long, and a
    /// stump.
    TreeFelled {
        tree: u32,
        trunk: u32,
        toward: Facing,
        meters: f32,
    },
    /// `tool` chopped sapling `sapling`, which has now taken `chops` (D49).
    SaplingChopped { sapling: u32, chops: u32, tool: Tool },
    /// Sapling `sapling` was chopped out of `cell`, grass again (D49).
    SaplingCleared { sapling: u32, cell: Cell },
    /// The stump grinder bit stump `stump`, `bites` times now (D49).
    StumpGround { stump: u32, bites: u32 },
    /// Stump `stump` was ground away from `cell` (D49).
    StumpCleared { stump: u32, cell: Cell },
    /// `tool` bit at the cut mark on trunk `trunk`, `bites` times now.
    CutStruck { trunk: u32, bites: u32, tool: Tool },
    /// Trunk `trunk` was cut in two: `into` the butt side, which keeps its id,
    /// and the tip side, `meters` long each.
    Bucked {
        trunk: u32,
        into: [u32; 2],
        meters: [f32; 2],
    },
    /// The line was cast, the bobber landing at `x`, `y` (D101).
    Cast { x: f32, y: f32 },
    /// The line was reeled in with nothing on it.
    ReeledIn,
    /// `fish` took the bait: the bobber is down.
    Bite { fish: fishing::Fish },
    /// `fish`, `cm` long, was landed: `new` to the book, `best` the longest
    /// of its kind yet.
    FishCaught { fish: fishing::Fish, cm: u32, new: bool, best: bool },
    /// The bite was missed, and `fish` got away.
    FishAway { fish: fishing::Fish },
    /// `fish` was let go, back into the water.
    Released { fish: fishing::Fish },
    /// `entry` went into the book for the first time (D101).
    Discovered { entry: book::Entry },
    /// The logger lifted piece `trunk`, which weighs `kg`.
    Lifted { trunk: u32, kg: u32 },
    /// Piece `trunk`, which weighs `kg`, is over the limit and stays down.
    LiftRefused { trunk: u32, kg: u32 },
    /// The logger put piece `trunk` down on the ground.
    PutDown { trunk: u32 },
    /// Piece `trunk` would lie where it is blocked, and stays carried.
    PutDownRefused { trunk: u32 },
    /// Piece `piece` went into stock, which now holds `stock` pieces.
    Delivered { piece: u32, stock: u32 },
    /// The stock is full, and piece `piece` stays carried.
    StockFull { piece: u32 },
    /// Order `order` was filled from stock and paid `pay`; there is `money` now.
    OrderFilled { order: u32, pay: u32, money: u32 },
    /// The stock is `short` pieces of what order `order` asks for.
    OrderRefused { order: u32, short: u32 },
    /// Piece `piece` was sold from stock as scrap for `pay`; there is `money` now.
    ScrapSold { piece: u32, pay: u32, money: u32 },
    /// `item` was bought for `price`, leaving `money`.
    Bought { item: Item, price: u32, money: u32 },
    /// `item` costs `price`, more than the `money` there is.
    PurchaseRefused { item: Item, price: u32, money: u32 },
    /// The farm's shelf of `item` is empty this week, full again on day
    /// `refill` (D87).
    ShelfEmpty { item: Item, refill: u32 },
    /// `tool` worked `good` at the workshop's bench, `strokes` strokes now (D53).
    Worked { good: workshop::Good, strokes: u32, tool: Tool },
    /// `good` was made from stock and went into the pack, which now holds
    /// `pack` goods.
    Made { good: workshop::Good, shelf: u32 },
    /// `good` was not made, `why`.
    MakeRefused { good: workshop::Good, why: workshop::Refusal },
    /// `good` was sold from the pack at the general store in town for `pay`;
    /// there is `money` now.
    GoodSold { good: workshop::Good, pay: u32, money: u32 },
    /// The general store has bought its week's of `good` (D98), and buys
    /// again on day `refill`.
    SaleRefused { good: workshop::Good, refill: u32 },
    /// The logger took the cow's lead, and it mooed: `moo`, from 1, is which of
    /// its moos (`sound::MOOS`, D35).
    LeadTaken { moo: u32 },
    /// The logger let go of the cow's lead.
    LeadDropped,
    /// The cow, on ground closed in, was unhitched to graze (D121), and it mooed
    /// at `x`, `y`: `moo` as `LeadTaken`'s.
    Grazes { moo: u32, x: f32, y: f32 },
    /// The cow pulls `hitch` now, swapped in the yard (D73), or hitched again as
    /// its lead was taken in a pasture (D121).
    Hitched { hitch: crate::cow::Hitch },
    /// The swap was refused: log `log` is on the sled.
    HitchRefused { log: u32 },
    /// `count` saplings went from the hands into the warehouse (D73).
    SaplingsStored { count: u32 },
    /// `count` saplings came out of the warehouse into the hands.
    SaplingsTaken { count: u32 },
    /// Piece `trunk`, which weighs `kg`, went onto the cow's sled.
    Loaded { trunk: u32, kg: u32 },
    /// The logger got into the truck (D39).
    Boarded,
    /// The logger got out of the truck.
    GotOut,
    /// There is no room beside the truck to get out, and the logger stays in.
    GetOutRefused,
    /// The logger got into the tractor, and its engine started (D56).
    TractorStarted,
    /// The logger took the push mower's handle (D91).
    MowerTaken,
    /// The logger let go of the push mower (D91).
    MowerLeft,
    /// The logger got on the riding mower, and its engine started (D91).
    MowerStarted,
    /// The tractor's felling head gripped tree `tree`, `a` held at it (D56).
    Gripped { tree: u32 },
    /// At the barn, the tractor swapped what it carries on `end` for
    /// `attachment`, or for none (D58, D60, D64).
    Attached {
        end: crate::tractor::End,
        attachment: Option<crate::tractor::Attachment>,
    },
    /// The attachment on `end` was not swapped off, holding `logs`: the
    /// trailer's load or the grapple's log (D58, D60, D64).
    SwapRefused { end: crate::tractor::End, logs: u32 },
    /// The grapple took log `piece` in its jaws (D60).
    Grappled { piece: u32 },
    /// The grapple's log `piece`, `half_meters` long, is longer than the
    /// truck's bed, and stays in its jaws (D60).
    BedTooShort { piece: u32, half_meters: u32 },
    /// The processor began sawing trunk `trunk` at the mark, `a` held (D60).
    Sawing { trunk: u32 },
    /// The trailer's winch began pulling log `piece` on, `a` held (D58).
    Winching { piece: u32 },
    /// Log `piece` went onto the trailer, which now holds `load` (D58).
    Winched { piece: u32, load: u32 },
    /// The trailer is full, and log `piece` stays where it lies (D58).
    TrailerFull { piece: u32 },
    /// The jinker holds a giant already, and giant `log` stays where it lies
    /// (D87).
    JinkerFull { log: u32 },
    /// The jinker in the saw shed's bay rolled giant `log` into its cradle
    /// (D87).
    LaidIn { log: u32 },
    /// The cradle holds giant `log` already, and the jinker's stays on it.
    CradleFull { log: u32 },
    /// A stroke of the saw shed's head saw through giant `log`.
    ShedSawing { log: u32 },
    /// The head saw cut `pieces` pieces `half_meters` long off giant `log`
    /// into stock, leaving `left` half meters of it in the cradle.
    Sawn { log: u32, pieces: u32, half_meters: u32, left: u32 },
    /// The head saw cut an oak beam off giant `log` onto the rack, which now
    /// holds `rack`, leaving `left` half meters of it in the cradle (D87).
    BeamCut { log: u32, rack: u32, left: u32 },
    /// The grapple took a beam off the rack, leaving `rack` (D87).
    BeamGrappled { rack: u32 },
    /// The grapple laid its beam back on the rack, which now holds `rack`.
    BeamRacked { rack: u32 },
    /// A cut of giant `log` was refused, `why`: the stock's room, or the
    /// beam rack full.
    SawRefused { log: u32, why: crate::shed::Refusal },
    /// The saw shed's site stood as a shed at morning (D87).
    ShedBuilt,
    /// The last log on the trailer was rolled off onto the ground (D58).
    RolledOff { trunk: u32 },
    /// The barn's site stood as a barn at morning (D56).
    BarnBuilt,
    /// `item`, the barn, was refused: the stock holds `have` of the `need`
    /// pieces of timber it takes (D56).
    TimberShort { item: Item, have: u32, need: u32 },
    /// `item`, a building, was bought with `by` on its lot, which is roped
    /// off until it is clear (D100; once a refusal, D56).
    LotRoped { item: Item, by: crate::barn::Blocker },
    /// The lot roped off for `item` is clear, and it begins (D100).
    LotCleared { item: Item },
    /// Piece `piece` went onto the truck's bed, which now holds `load`.
    TruckLoaded { piece: u32, load: u32 },
    /// An armful of goods went onto the truck's bed as one load; `load` is the
    /// bed's loads now (D59).
    GoodsLoaded { good: workshop::Good, count: u32, load: u32 },
    /// The truck's bed had no room for the goods (D59).
    BedFull { good: workshop::Good },
    /// The goods on the truck's bed went onto the warehouse's shelf (D59).
    GoodsUnloaded { goods: u32, shelf: u32 },
    /// A piece or goods came out of the warehouse's stock, or off the truck's
    /// bed in town, into the arms or onto the bed (D59).
    TookOut {
        piece: Option<u32>,
        good: Option<workshop::Good>,
        count: u32,
    },
    /// Taking a piece out was refused (D59).
    TakeRefused { why: warehouse::TakeRefusal },
    /// An armful went back on the warehouse's shelf (D59).
    Shelved { good: workshop::Good, count: u32, shelf: u32 },
    /// The shelf had no room for the goods (D59).
    ShelfFull { good: workshop::Good },
    /// `b` with goods in the arms in town, which are not set down there (D59).
    SetDownRefused { good: workshop::Good },
    /// A good set down on the homestead as decoration `decor`, its cells from
    /// `cell` (D70).
    Placed { decor: u32, good: workshop::Good, cell: Cell },
    /// `b` with goods in the arms where the ghost shows they may not stand.
    PlaceRefused { good: workshop::Good, why: crate::decor::Refusal },
    /// Decoration `decor` picked up into the arms.
    PickedUp { decor: u32, good: workshop::Good },
    /// The logger sat on decoration `decor`, and got up from it.
    Sat { decor: u32 },
    StoodUp { decor: u32 },
    /// Gate `decor` opened, or shut (D120).
    GateOpened { decor: u32 },
    GateShut { decor: u32 },
    /// Gate `decor` stays open: something is in the gateway.
    GateRefused { decor: u32, why: crate::gate::Refusal },
    /// The truck parked at a stop in town (D59).
    Parked { stop: errand::Stop },
    /// The truck's bed is full, and piece `piece` stays carried.
    TruckFull { piece: u32 },
    /// `pieces` went from the truck's bed into stock, which now holds `stock`.
    Unloaded { pieces: u32, stock: u32 },
    /// Logs went onto the station's flatcar, `piece` the first of them; it
    /// holds `load` now (D66).
    CarLoaded { piece: u32, load: u32 },
    /// The station's flatcar is full, and log `piece` stays where it was.
    CarFull { piece: u32 },
    /// Logs went into the mill's chute, `piece` the first of them; the river
    /// has `river` of the mill's logs on it and in the chute now (D77).
    MillLoaded { piece: u32, river: u32 },
    /// The river and the boom's landing have no room, and log `piece` stays
    /// where it was.
    MillFull { piece: u32 },
    /// Log `piece` went onto the cabin's pile, which needs `left` more to be
    /// whole (D79).
    CabinLog { piece: u32, left: u32 },
    /// The cabin needs no log of `half_meters`, and log `piece` stays where
    /// it was.
    CabinRefused { piece: u32, half_meters: u32 },
    /// The last log it needed made the cabin whole.
    CabinRepaired,
    /// `pieces` went into kiln `kiln` (D86), which has its fuel in or not and
    /// `charge` half meters of its charge now.
    KilnLoaded { kiln: kiln::Which, pieces: u32, fuel: bool, charge: u32 },
    /// Kiln `kiln` took nothing, `why`: piece `piece`, or from stock.
    KilnRefused { kiln: kiln::Which, piece: Option<u32>, why: kiln::Refusal },
    /// Kiln `kiln`, full, lit, to burn till morning.
    KilnLit { kiln: kiln::Which },
    /// Kiln `kiln` burned through the night into `bags` bags of charcoal.
    CharcoalMade { kiln: kiln::Which, bags: u32 },
    /// The logger took `count` bags of charcoal from beside kiln `kiln`.
    CharcoalTaken { kiln: kiln::Which, count: u32 },
    /// `a` at the cabin's door by day: sleep comes only from dusk to dawn.
    SleepRefused,
    /// Log `piece` slid down the mill's chute into the river.
    Launched { piece: u32 },
    /// `pieces` logs were hauled out at the boom onto its landing, which holds
    /// `landing` now.
    Landed { pieces: u32, landing: u32 },
    /// A northbound train stopped at the station for the logs on its car,
    /// its nose at `x`, `y`, and whistled.
    TrainCalled { x: f32, y: f32 },
    /// The train took `pieces` logs off the station's car.
    Shipped { pieces: u32 },
    /// Bags of charcoal tipped into the station's coal bin, and the trains
    /// the bin then runs (M20).
    CoalTipped { bags: u32, trips: u32 },
    /// The coal bin is full.
    CoalFull,
    /// The train's `pieces` logs came home: laid on the log deck, which holds
    /// `deck` now (D74), and `scrapped` of them, with no room, sold as scrap
    /// for `pay`, leaving `money`.
    ShipmentIn {
        pieces: u32,
        /// The logs lying on the log deck now (D74).
        deck: u32,
        scrapped: u32,
        pay: u32,
        money: u32,
    },
    /// A train running `heading` is due: the signals flash and the track closes,
    /// and the bell rings at the crossing, at `x`, `y` (D38).
    TrainDue { heading: Facing, x: f32, y: f32 },
    /// The crossing's lamps changed while it warns of a train: the bell rings
    /// there, at `x`, `y`.
    Bell { x: f32, y: f32 },
    /// A stroke of the church's bell at dawn or dusk (D88, M18d), where it
    /// hangs, at `x`, `y`.
    ChurchBell { x: f32, y: f32 },
    /// The train stopped short of something on the track, its nose at `x`, `y`,
    /// and whistled.
    TrainHeld { x: f32, y: f32 },
    /// The train running `heading` has left the map, and the track is open.
    TrainPassed { heading: Facing },
    /// The logger went to sleep on day `day`.
    Slept { day: u32 },
    /// Day `day` began, after sleep or not.
    Morning { day: u32, slept: bool },
    /// Order `order`, the one that had waited longest, left the board in the
    /// morning's bookkeeping.
    OrderRotated { order: u32 },
    /// Sapling `sapling` was planted in `cell`, leaving `left` in hand.
    Planted { sapling: u32, cell: Cell, left: u32 },
    /// `cell` takes no sapling, `why`, and none was planted.
    PlantRefused { cell: Cell, why: planting::Refusal },
    /// Sapling `tree` grew into a standing tree, with the same id, in the
    /// morning.
    TreeGrown { tree: u32 },
    /// The logger set off for `to`, the town or home, by the road's end, and
    /// the world fades (D46).
    Traveled { to: town::Place },
    /// The logger walked into the road's end with `why` and stays (D46).
    TripRefused { why: town::Burden },
    /// The logger talked to `who` in town, who said their line `line` (D54).
    Talked { who: folk::Who, line: u32 },
    /// Line `line` of the ending is said (D115).
    VowsLine { line: u32 },
    /// Page `page` of the ending opened: what was built, then the credits.
    EndingPage { page: u32 },
    /// The logger read the notice board on the town square (D54), which opens
    /// its menu of asks (D55).
    ReadBoard,
    /// The logger read the sign on the lot of `project` in town (D99).
    ReadSign { project: crate::projects::Project },
    /// The logger took `quest` from the board (D55).
    QuestTaken { quest: quests::Quest },
    /// `quest` stays on the board: as many asks are taken as can be.
    QuestRefused { quest: quests::Quest },
    /// `who` was talked to with `quest` taken and the pack short of its goods.
    Reminded { who: folk::Who, quest: quests::Quest },
    /// `quest`'s goods were handed over and paid `pay`; there is `money` now.
    QuestDone { quest: quests::Quest, pay: u32, money: u32 },
    /// Some of what an ask wants was handed over, not yet all (D59): `given`
    /// of it so far.
    Given { quest: quests::Quest, count: u32, given: u32 },
    /// The logger took the town's `project` from the board (D88).
    ProjectTaken { project: projects::Project },
    /// `project` stays on the board: another of the town's is taken.
    ProjectRefused { project: projects::Project },
    /// A part of `project` was brought to its lot, a log `piece` or `count` of
    /// `good`; `left` parts are still to come.
    SiteGiven {
        project: projects::Project,
        piece: Option<u32>,
        good: Option<Good>,
        count: u32,
        left: u32,
    },
    /// What was brought to `project`'s lot is nothing it still wants.
    SiteRefused { project: projects::Project },
    /// `project`'s last part came: it is a bare frame, and it paid `pay`;
    /// there is `money` now.
    ProjectFramed { project: projects::Project, pay: u32, money: u32 },
    /// `project` stands, the morning after it was framed.
    ProjectStood { project: projects::Project },
    /// Animal `animal`, a `kind`, was startled and bolted or flew off (D36).
    Startled { animal: u32, kind: animals::Kind },
    /// Animal `animal`, or an owl never seen, gave a call of `voice` at `x`, `y`:
    /// `take`, from 1, is which of its recordings (D37, D38).
    Called {
        animal: Option<u32>,
        voice: animals::Voice,
        take: u32,
        x: f32,
        y: f32,
    },
    /// A foot of the logger's came down on `ground` (D106).
    Footstep { ground: crate::ambient::Ground },
    /// A big animal's hoof came down at `x`, `y` as it walked or bolted.
    Hoof { x: f32, y: f32 },
    /// A chug of the engine of the `vehicle` the logger drives, `moving` while
    /// an arrow drives it.
    Engine { vehicle: crate::ambient::Vehicle, moving: bool },
    /// A front of the wind ran by on a breezy day.
    Gust,
}
