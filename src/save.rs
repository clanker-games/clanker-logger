//! Saving (D29): the morning that sleep brings saves the game, and a launch
//! loads it (the engine's A115). The save is `Kept`, what a player expects back:
//! the day, the money, the stock, the board, what was bought, the saplings in
//! hand, the woods as they were left (the map's pines felled, the pines grown
//! from saplings, the stumps, the saplings growing, and the trunks and pieces
//! lying on the ground), the log on the cow's sled, the pieces and goods on
//! the truck's bed, the species the board knows (D47), the goods on the
//! warehouse's shelf (D53, D59), the townsfolk's asks taken and done and how
//! much of each is handed over (D55, D59), and where ids go on. The bridge's
//! repair is among what was bought, and a load lays its deck again; so is the
//! barn (D56), which a load raises built, the tractor on its apron with the
//! attachments it carried on each end (D60, D64), the trailer behind it if it
//! was on, with its logs (D58), and the grapple's log in its jaws; the rail
//! station (D66), which a load stands on its site with the logs on its car;
//! the mill (D77), which a load stands with its logs waiting at the boom;
//! and the goods set down on the homestead (D70), standing where they were,
//! with the garden's goods in the warehouse and any carried (D90); the mowers
//! where they were left and the grass mown (D91);
//! which giant oaks still stand, with their ids (D87); and the saw shed,
//! which a load stands built with the giant in its cradle and the beams on
//! its rack (D87).
//!
//! A load wakes the logger at home on that morning: a fresh world, the map's
//! start, not the tuning's, with the kept parts put back. What is not kept starts
//! as a new game does: the logger in front of the warehouse's door, the cow and
//! the truck, if bought, standing in the yard, the tractor at the barn, and the line with its first train
//! due.

use std::collections::BTreeSet;

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::planting::SAPLING_KIND;
use crate::trees::{self, GROUND_KIND, TRUNK_KIND};
use crate::quests::Quests;
use crate::{Attachment, End, Event, Good, Item, Look, Order, Piece, Sapling, Species, Stump, Tree, Trunk, Tuning, World, cow, truck};

/// What a save means. A change to what a field means bumps it, and `load`
/// converts from the old.
///
/// 2: the wider map (D40). Its pines take their ids in reading order over rows
/// of 300 cells, so the homestead's have new ones, and there are more of them.
/// A save of 1 was made on the homestead's 100x70 cells, now the top-left of
/// the map and unchanged: `renumber` converts it.
pub const VERSION: u32 = 2;

/// The homestead's size in cells, the whole map of a save of version 1.
pub const HOMESTEAD: (u32, u32) = (100, 70);

/// The start a load builds its fresh world from: the map's own, whatever the
/// tuning says, so a scenario's setup never mixes with a save.
pub const LOAD_START: &str = "clearing";

/// What the game keeps between launches. Every field has a default, so a save
/// that lacks one, written before it was added, still loads.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Kept {
    pub version: u32,
    /// The day the logger wakes to, from 1.
    pub day: u32,
    pub money: u32,
    pub stock: Vec<Piece>,
    /// The board, a row each.
    pub orders: Vec<Order>,
    pub bought: Vec<Item>,
    /// Saplings bought and not yet planted.
    pub saplings: u32,
    /// The trunk cells of the map's pines that no longer stand.
    pub felled: Vec<Cell>,
    /// The pines grown from saplings, in the order they grew.
    pub grown: Vec<Grown>,
    /// Each site's giant oak, its id if it stands, None if felled, in the
    /// sites' order (D87). A save made before the giants has none, and a load
    /// stands every one with a fresh id.
    pub giants: Option<Vec<Option<u32>>>,
    /// The tips seen (D89), each shown once a game.
    pub tips: Vec<crate::tips::Tip>,
    /// The buildings bought whose lots are roped off (D100): paid for, their
    /// timber taken, and not among what was bought until their lots are clear.
    #[serde(default)]
    pub roped: Vec<Item>,
    /// The progress through the lessons (D95): a lesson finished or skipped
    /// is never shown again in the slot. A save made before has none, and is
    /// past the first day, so the first day's lesson never starts.
    pub lessons: Lessons,
    pub stumps: Vec<Stump>,
    /// The saplings growing.
    pub planted: Vec<Sapling>,
    /// The trunks and pieces lying on the ground.
    pub trunks: Vec<Trunk>,
    /// The log on the cow's sled.
    pub sled: Option<Piece>,
    /// What the cow pulls, the sled or the seed planter (D73).
    pub hitch: cow::Hitch,
    /// The cow in its pasture (D121): where it and what it pulled stand. Not in
    /// one, a load stands it in the yard.
    pub pasture: Option<crate::pasture::Pastured>,
    /// The saplings put back in the warehouse (D73).
    pub saplings_kept: u32,
    /// The pieces on the truck's bed (D39).
    pub truck: Vec<Piece>,
    /// The logs on the trailer, if it is hitched to the tractor (D58).
    pub trailer: Option<Vec<Piece>>,
    /// The giant's log on the jinker, if it is hitched and holds one (D87).
    pub jinker: Option<Trunk>,
    /// The giant in the saw shed's cradle, with what is left of it (D87);
    /// the shed itself is among what was bought.
    pub cradle: Option<Trunk>,
    /// The oak beams on the saw shed's rack (D87).
    #[serde(default)]
    pub beams: u32,
    /// Acorns and maple saplings in hand, and the farm's week of them (D87).
    pub acorns: u32,
    pub maples: u32,
    pub seeds: crate::shop::Seeds,
    /// The general store's week of goods bought (D98).
    #[serde(default)]
    pub sales: crate::workshop::Sales,
    /// What the tractor carries on its front, the head if nothing or the
    /// trailer (D60): all a save made before the two ends (D64) has, read
    /// only when `ends` is not there.
    pub attachment: Attachment,
    /// What the tractor carries on each end (D64).
    pub ends: Option<Ends>,
    /// The log in the grapple's jaws (D60).
    pub jaws: Option<Piece>,
    /// The goods on the truck's bed (D59).
    pub truck_goods: Vec<crate::Armful>,
    /// The species that have reached stock, which orders may ask for (D47).
    pub known: Vec<Species>,
    /// The goods the workshop made, on the warehouse's shelf (D53, D59); a save
    /// made before had them in the logger's pack, and they load onto the shelf.
    pub goods: Vec<Good>,
    /// The townsfolk's asks taken and done (D55).
    pub quests: Quests,
    /// The logs on the rail station's flatcar (D66); the station itself is
    /// among what was bought.
    pub station: Vec<Piece>,
    /// The trains the station's coal bin runs (M20); none in a save made
    /// before it, where a station bought gets a new one's bag.
    pub station_coal: Option<u32>,
    /// The mill's logs in its chute and on the river (D77), in the order they
    /// would land; a load has them waiting at the boom. The mill itself is
    /// among what was bought.
    pub mill: Vec<Piece>,
    /// The goods set down on the homestead (D70).
    pub decor: Vec<crate::decor::Decor>,
    /// The garden's goods kept in the warehouse (D90), with any carried.
    pub garden: Vec<Good>,
    /// The mowers where they stand, let go (D91); each is among what was
    /// bought.
    pub mowers: crate::mower::Mowers,
    /// The book (D101): the animals watched and the fish caught.
    pub book: crate::book::Book,
    /// The grass mown, and when (D91).
    pub lawn: crate::lawn::Lawn,
    /// The cabin on the far bank: the logs brought, whether it is whole, and
    /// the bed last slept in, where a load wakes the logger (D79).
    pub cabin: crate::Cabin,
    /// The kilns' fuel, charge and bags, whether they burn, and whether the
    /// old one has fired (D86); the big kiln itself is among what was bought.
    pub kilns: crate::Kilns,
    /// The town's projects (D88): the one taken and what is brought toward
    /// it, the one framed and the ones standing, with the day each stood.
    pub projects: crate::projects::Projects,
    /// The next id to give out, past every id above.
    pub next_id: u32,
}

impl Default for Kept {
    /// A new game's: day 1 and nothing else.
    fn default() -> Self {
        Kept {
            version: VERSION,
            day: 1,
            money: 0,
            stock: Vec::new(),
            orders: Vec::new(),
            bought: Vec::new(),
            saplings: 0,
            felled: Vec::new(),
            grown: Vec::new(),
            giants: None,
            tips: Vec::new(),
            roped: Vec::new(),
            lessons: Lessons::default(),
            stumps: Vec::new(),
            planted: Vec::new(),
            trunks: Vec::new(),
            sled: None,
            hitch: cow::Hitch::Sled,
            pasture: None,
            saplings_kept: 0,
            truck: Vec::new(),
            trailer: None,
            jinker: None,
            cradle: None,
            beams: 0,
            acorns: 0,
            maples: 0,
            seeds: crate::shop::Seeds::default(),
            sales: crate::workshop::Sales::default(),
            attachment: Attachment::Head,
            ends: None,
            jaws: None,
            truck_goods: Vec::new(),
            known: Vec::new(),
            goods: Vec::new(),
            quests: Quests::default(),
            station: Vec::new(),
            station_coal: None,
            mill: Vec::new(),
            decor: Vec::new(),
            garden: Vec::new(),
            mowers: crate::mower::Mowers::default(),
            book: crate::book::Book::default(),
            lawn: crate::lawn::Lawn::default(),
            cabin: crate::Cabin::default(),
            kilns: crate::Kilns::default(),
            projects: crate::projects::Projects::default(),
            next_id: 0,
        }
    }
}

/// What the tractor carries on each end (D64).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Ends {
    pub front: Option<Attachment>,
    pub rear: Option<Attachment>,
}

/// A standing tree that was not on the map: planted and grown.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Grown {
    pub id: u32,
    pub species: Species,
    /// The map cell its trunk stands on.
    pub cell: Cell,
}

/// Whether an event saves: the morning sleep brings, once the night's
/// bookkeeping is done.
pub fn saves(event: &Event) -> bool {
    matches!(event, Event::Morning { slept: true, .. })
}

/// The map's pines as a new game has them, with their ids.
fn map_trees(map: &Map) -> Vec<Tree> {
    trees::from_map(map, &mut Ids::new())
}

/// The mowers to keep (D91): let go and got off, where they stand.
fn let_go(mut mowers: crate::mower::Mowers) -> crate::mower::Mowers {
    if let Some(push) = mowers.push.as_mut() {
        push.held = false;
    }
    if let Some(riding) = mowers.riding.as_mut() {
        riding.driven = false;
    }
    mowers
}

/// The garden's goods to keep (D90): the warehouse's, and an armful of them
/// carried, back in the warehouse.
fn garden(world: &World) -> Vec<Good> {
    let carried = world.arms.filter(|arms| arms.good.garden());
    let carried = carried.into_iter().flat_map(|arms| std::iter::repeat_n(arms.good, arms.count as usize));
    world.garden.iter().copied().chain(carried).collect()
}

/// What `world` keeps.
pub fn kept(world: &World) -> Kept {
    let originals = map_trees(&world.map);
    let original = |tree: &Tree| originals.iter().any(|map| map.id == tree.id && map.trunk == tree.trunk);
    let standing: BTreeSet<u32> = (world.trees.iter()).filter(|tree| original(tree)).map(|tree| tree.id).collect();
    Kept {
        version: VERSION,
        day: world.clock.day,
        money: world.money,
        stock: world.stock.clone(),
        orders: world.orders.clone(),
        bought: world.bought.clone(),
        saplings: world.saplings,
        felled: (originals.iter()).filter(|tree| !standing.contains(&tree.id)).map(|tree| tree.trunk).collect(),
        grown: (world.trees.iter())
            .filter(|tree| !original(tree) && !tree.giant)
            .map(|tree| Grown {
                id: tree.id,
                species: tree.species,
                cell: tree.trunk,
            })
            .collect(),
        giants: Some(crate::giants::kept(world)),
        tips: world.tips.seen.clone(),
        roped: world.roped.clone(),
        lessons: world.lessons.clone(),
        stumps: world.stumps.clone(),
        planted: world.planted.clone(),
        trunks: world.trunks.clone(),
        sled: world.cow.as_ref().and_then(|cow| cow.load.clone()),
        hitch: world.cow.as_ref().map(|cow| cow.hitch).unwrap_or_default(),
        pasture: crate::pasture::kept(world),
        saplings_kept: world.saplings_kept,
        truck: world.truck.as_ref().map(|truck| truck.load.clone()).unwrap_or_default(),
        trailer: world.trailer.as_ref().map(|trailer| trailer.load.clone()),
        jinker: world.jinker.as_ref().and_then(|jinker| jinker.log.clone()),
        cradle: crate::shed::in_cradle(world).cloned(),
        beams: crate::shed::beams(world),
        acorns: world.acorns,
        maples: world.maples,
        seeds: world.seeds,
        sales: world.sales.clone(),
        attachment: (world.tractor.as_ref())
            .and_then(|tractor| tractor.front)
            .filter(|&on| on != Attachment::Trailer)
            .unwrap_or_default(),
        ends: world.tractor.as_ref().map(|tractor| Ends {
            front: tractor.front,
            rear: tractor.rear,
        }),
        jaws: world.tractor.as_ref().and_then(|tractor| tractor.jaws.clone()),
        truck_goods: world.truck.as_ref().map(|truck| truck.goods.clone()).unwrap_or_default(),
        known: world.known.clone(),
        goods: world.goods.clone(),
        garden: garden(world),
        mowers: let_go(world.mowers),
        book: world.book.clone(),
        lawn: world.lawn.clone(),
        quests: world.quests.clone(),
        station: world.station.as_ref().map(|station| station.car.clone()).unwrap_or_default(),
        station_coal: world.station.as_ref().map(|station| station.coal),
        mill: crate::mill::all(world),
        decor: world.yard.placed.clone(),
        cabin: world.cabin.clone(),
        kilns: world.kilns.clone(),
        projects: world.projects.clone(),
        next_id: world.ids.count(),
    }
}

/// The world from a save: a new game at the map's start with the kept parts put
/// back, waking on the morning of the kept day.
pub fn load(seed: u64, tuning: Tuning, save: &Save) -> Result<World, String> {
    let kept: Kept = save.read()?;
    if kept.version > VERSION {
        return Err(format!(
            "the save is of version {}, newer than this game's {VERSION}",
            kept.version
        ));
    }
    let kept = if kept.version < 2 { renumber(kept, &Map::load::<World>(crate::MAP)) } else { kept };
    let start = tuning.start.clone();
    let mut world = World::new(
        seed,
        Tuning {
            start: LOAD_START.to_string(),
            ..tuning
        },
    );
    world.tuning.start = start;

    // The woods: clear every tree and sapling off the map, then stand the kept ones.
    for cell in (world.trees.iter().flat_map(Tree::trunk_cells)).chain(world.planted.iter().flat_map(Sapling::cells)) {
        world.map.set(cell, GROUND_KIND);
    }
    let felled: BTreeSet<Cell> = kept.felled.iter().copied().collect();
    world.trees = (map_trees(&world.map).into_iter())
        .filter(|tree| !felled.contains(&tree.trunk))
        .collect();
    for tree in &world.trees {
        world.map.set(tree.trunk, TRUNK_KIND);
    }
    // The west road's end open in a save made before it was (D103).
    crate::town::clear_west_road(&mut world);
    for cell in kept.planted.iter().flat_map(Sapling::cells) {
        world.map.set(cell, SAPLING_KIND);
    }
    world.planted = kept.planted;
    world.stumps = kept.stumps;
    world.trunks = kept.trunks;
    // The goods set down, on their cells again (D70).
    for decor in &kept.decor {
        for (cell, kind) in decor.cells().into_iter().zip(decor.kinds()) {
            world.map.set(cell, kind);
        }
    }
    world.yard.placed = kept.decor;

    world.clock.day = kept.day.max(1);
    world.money = kept.money;
    world.stock = kept.stock;
    world.orders = kept.orders;
    world.bought = kept.bought;
    world.roped = (kept.roped.into_iter()).filter(|&item| crate::roped::building(item) && !world.bought.contains(&item)).collect();
    world.tips.seen = kept.tips;
    world.lessons = kept.lessons;
    world.known = kept.known;
    world.goods = kept.goods;
    world.garden = kept.garden;
    world.quests = kept.quests;
    world.projects = kept.projects;
    // What the asks done and the projects standing put in the town (D57,
    // D88), and the townsfolk at home on the kept day's morning.
    crate::town::reshape(&mut world);
    world.town.folk = crate::folk::settle(&world, 0);
    world.town.day = world.clock.day;
    if crate::river::repaired(&world) {
        crate::river::repair(&mut world);
    }
    // The rail station stands with the logs on its car (D66).
    if crate::station::owned(&world) {
        crate::station::build(&mut world);
        if let Some(station) = world.station.as_mut() {
            station.car = kept.station;
            if let Some(coal) = kept.station_coal {
                station.coal = coal;
            }
        }
    }
    // The mill stands, the boom's landing laid, and its logs wait at the boom
    // (D77).
    if crate::mill::owned(&world) {
        crate::mill::build(&mut world);
        crate::mill::queue(&mut world, kept.mill);
    }
    // The workshop's lean-to, on its cells (D69), and the big kiln on its lot
    // (D86), with the kilns as they were left.
    crate::workshop::raise(&mut world);
    crate::kiln::raise(&mut world);
    world.kilns = kept.kilns;
    // A save is made at a morning, so a barn bought stands built (D56).
    if crate::barn::owned(&world) {
        crate::barn::raise(&mut world);
        world.barn = Some(crate::Barn { built: true });
    }
    // And so does a saw shed, with the giant in its cradle and the beams on
    // its rack (D87).
    if crate::shed::owned(&world) {
        crate::shed::raise(&mut world);
        world.shed = Some(crate::Shed {
            built: true,
            cradle: kept.cradle,
            beams: kept.beams.min(crate::shed::RACK),
        });
    }
    world.saplings = kept.saplings;
    world.saplings_kept = kept.saplings_kept;
    world.acorns = kept.acorns;
    world.maples = kept.maples;
    world.seeds = kept.seeds;
    world.sales = kept.sales;
    world.cow = None;
    cow::arrive(&mut world);
    let planter = crate::planter::owned(&world);
    if let Some(cow) = &mut world.cow {
        cow.load = kept.sled;
        if planter && cow.load.is_none() {
            cow.hitch = kept.hitch;
        }
    }
    world.truck = None;
    truck::arrive(&mut world);
    if let Some(truck) = &mut world.truck {
        truck.load = kept.truck;
        truck.goods = kept.truck_goods;
    }
    // Its small trailer, if bought, hitched behind it again (D67).
    world.truck_trailer = None;
    crate::truck_trailer::step(&mut world);
    world.tractor = None;
    crate::tractor::arrive(&mut world);
    // The mowers where they were left, or at their spots (D91).
    world.mowers = let_go(kept.mowers);
    world.book = kept.book;
    crate::mower::arrive(&mut world);
    world.lawn = kept.lawn;
    if let Some(ends) = kept.ends {
        for (end, on) in [(End::Front, ends.front), (End::Rear, ends.rear)] {
            if on.is_none_or(|on| crate::tractor::owned(&world, on)) {
                crate::tractor::fit(&mut world, end, on);
            }
        }
        if let (Some(load), Some(trailer)) = (kept.trailer, world.trailer.as_mut()) {
            trailer.load = load;
        }
        if let Some(log) = kept.jinker
            && crate::jinker::hitched(&world)
        {
            crate::jinker::hitch(&mut world, Some(log));
        }
    } else if let Some(load) = kept.trailer {
        crate::trailer::hitch(&mut world, load);
    } else if crate::tractor::owned(&world, kept.attachment) {
        crate::tractor::put_on(&mut world, kept.attachment);
    }
    if let Some(tractor) = world.tractor.as_mut()
        && tractor.has(Attachment::Grapple)
    {
        tractor.jaws = kept.jaws;
    }
    while world.ids.count() < kept.next_id {
        world.ids.next_id();
    }
    // The giant oaks that stand (D87), now that ids go on past the save's, so
    // a save made before them gives them fresh ones; then the trees grown
    // from saplings, in the order a game has them. One a save made before the
    // giants grew where a giant now stands is a sapling in hand again.
    crate::giants::stand(&mut world, kept.giants.as_deref());
    // An acorn growing at a giant's place, which `stand` may have laid bare
    // under the map's old trees there (D87).
    for cell in world.planted.iter().flat_map(Sapling::cells).collect::<Vec<_>>() {
        world.map.set(cell, SAPLING_KIND);
    }
    for grown in &kept.grown {
        let grid = trees::tree_cell(grown.cell);
        if world.trees.iter().any(|tree| tree.owns(grid)) {
            world.saplings += 1;
            continue;
        }
        world.map.set(grown.cell, TRUNK_KIND);
        world.trees.push(Tree {
            id: grown.id,
            species: grown.species,
            trunk: grown.cell,
            look: Look::of(grown.cell),
            chops: 0,
            shake: 0,
            giant: false,
        });
    }
    // The cabin as it was left, and the logger at its door if they slept
    // there (D79).
    world.cabin = kept.cabin;
    crate::cabin::wake(&mut world);
    // The cow back in its pasture (D121), now that everything stands.
    crate::pasture::settle(&mut world, kept.pasture);
    world.camera = crate::camera::follow(world.player.feet(), &world.map);
    Ok(world)
}

/// A save of version 1, made on the homestead's 100x70 cells, with its ids as
/// the wider map (D40) gives them: each of the homestead's pines, which had the
/// ids 0 up in reading order over its rows, the id of the pine in the same cell
/// now, and every later id, a sapling's, a piece's, an order's, moved up past
/// the map's pines, as many more as there are now. A trunk, a piece and a stump
/// keep the id of the tree they came from, so they follow it.
pub fn renumber(mut kept: Kept, map: &Map) -> Kept {
    let now = map_trees(map);
    let mut before: Vec<&Tree> = (now.iter())
        .filter(|tree| tree.trunk.col < HOMESTEAD.0 && tree.trunk.row < HOMESTEAD.1)
        .collect();
    before.sort_by_key(|tree| (tree.trunk.row, tree.trunk.col));
    let old = before.len() as u32;
    let later = now.len() as u32 - old;
    let id = |id: u32| match before.get(id as usize) {
        Some(tree) => tree.id,
        None => id + later,
    };
    let piece = |piece: &mut Piece| (piece.id, piece.tree) = (id(piece.id), id(piece.tree));
    kept.stock.iter_mut().for_each(piece);
    kept.sled.iter_mut().for_each(piece);
    kept.truck.iter_mut().for_each(piece);
    kept.trailer.iter_mut().flatten().for_each(piece);
    kept.jaws.iter_mut().for_each(piece);
    kept.station.iter_mut().for_each(piece);
    kept.mill.iter_mut().for_each(piece);
    kept.cabin.logs.iter_mut().for_each(piece);
    for kiln in [&mut kept.kilns.old, &mut kept.kilns.big] {
        kiln.fuel.iter_mut().for_each(piece);
        kiln.charge.iter_mut().for_each(piece);
    }
    for order in &mut kept.orders {
        order.id = id(order.id);
    }
    for grown in &mut kept.grown {
        grown.id = id(grown.id);
    }
    for stump in &mut kept.stumps {
        stump.id = id(stump.id);
    }
    for young in &mut kept.planted {
        young.id = id(young.id);
    }
    for trunk in kept.trunks.iter_mut().chain(kept.jinker.iter_mut()).chain(kept.cradle.iter_mut()) {
        (trunk.id, trunk.tree) = (id(trunk.id), id(trunk.tree));
    }
    kept.next_id = kept.next_id.max(old) + later;
    kept.version = VERSION;
    kept
}
