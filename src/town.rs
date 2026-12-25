//! The town (D45, D46): a small place of its own, off the homestead's west
//! edge. The west road runs from the yard out the edge; walking into the edge
//! there fades the world out, puts the logger in town, on the street by its own
//! way home, and fades it in, as sleep fades. Walking into the town's east
//! edge goes home the same way. The logger goes on foot with what is in their
//! arms (D59), or at the wheel of the truck (`errand`); with the cow's lead in
//! hand or in the tractor, the edge refuses, and so does the town's with the
//! truck parked there.
//!
//! The town is a second map, `town` in `assets/town.map`, far west of the
//! homestead in the world, so nothing at home (the animals, the bell, the
//! train) is near the logger while they are there; the clock runs on. Its
//! shopfronts, a farm, a hardware store and a garage, each open a menu like
//! the warehouse's at their door, of what they sell; the fourth, the general
//! store (D53), buys the goods the workshop makes, from the logger's arms or the truck's bed. The cow and the truck
//! bought there wait on the homestead's side at the west road's end.
//!
//! The town is two screens wide (D54): the shop street on the east, where the
//! logger comes in, and on the west the town square, paved, with an old shade
//! tree, two benches, the well, the notice board and four lamps, and four
//! homes round it, where the townsfolk (`folk`) live.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::folk::{self, Folk, Talk, Who};
use crate::quests::{self, Quest};
use crate::{Event, Facing, Menu, Player, Tab, Tree, World, camera, clock, errand, haul, player, trees, truck, water, wind};

/// The town's map, in `assets/town.map`.
pub const MAP: &str = "town";

/// The homestead's spawns: the west road's last cells, where the logger goes to
/// town; where they come back; and where the cow and the truck bought in town
/// wait.
pub const WEST: &str = "west";
pub const FROM_TOWN: &str = "from_town";
pub const COW_ROAD: &str = "cow_road";
pub const TRUCK_ROAD: &str = "truck_road";

/// The box of cells at the west road's end cleared of the map's pines at a new
/// game (D103), from its first `west` cell: a row above the road to four below
/// it, where their crowns would stand over the gravel, and east to where the
/// road meets the yard's dirt.
pub const ROAD_CLEAR: (i64, i64, i64, i64) = (0, -1, 14, 6);

/// The cells of `ROAD_CLEAR` on `map`.
pub fn road_clear_cells(map: &Map) -> Vec<Cell> {
    let Some(west) = map.spawns_of(WEST).next() else { return Vec::new() };
    let (dc, dr, w, h) = ROAD_CLEAR;
    let (col, row) = (i64::from(west.col) + dc, i64::from(west.row) + dr);
    (row..row + h)
        .flat_map(|r| (col..col + w).map(move |c| (c, r)))
        .filter(|&(c, r)| c >= 0 && r >= 0)
        .map(|(c, r)| Cell::new(c as u32, r as u32))
        .collect()
}

/// Clears the map's pines off the west road's end (D103), so the way to town
/// is open from a new game: their trunk cells the ground round them, gravel on
/// the road and grass beside it, their ids unused, as if felled and their
/// stumps taken away.
pub fn clear_west_road(world: &mut World) {
    let cells: std::collections::BTreeSet<Cell> = road_clear_cells(&world.map).into_iter().collect();
    let out: Vec<Cell> = (world.trees.iter())
        .filter(|tree| !tree.giant && cells.contains(&tree.trunk))
        .map(|tree| tree.trunk)
        .collect();
    world.trees.retain(|tree| tree.giant || !cells.contains(&tree.trunk));
    for &cell in &out {
        world.map.set(cell, trees::GROUND_KIND);
    }
    for cell in out {
        world.map.set(cell, ground_round(&world.map, cell));
    }
}

/// The ground most of the cells beside `cell` are, of grass, dirt and
/// gravel; grass where none is more.
fn ground_round(map: &Map, cell: Cell) -> &'static str {
    let (col, row) = (i64::from(cell.col), i64::from(cell.row));
    let side = |dc: i64, dr: i64| {
        let (c, r) = (col + dc, row + dr);
        (c >= 0 && r >= 0).then(|| map.kind(Cell::new(c as u32, r as u32))).flatten()
    };
    let sides: Vec<&str> = [(1, 0), (-1, 0), (0, 1), (0, -1)].iter().filter_map(|&(dc, dr)| side(dc, dr)).collect();
    ["gravel", "dirt"]
        .into_iter()
        .find(|&kind| sides.iter().filter(|&&each| each == kind).count() > sides.iter().filter(|&&each| each == trees::GROUND_KIND).count())
        .unwrap_or(trees::GROUND_KIND)
}

/// The town's spawns: the street's last cells, where the logger goes home, and
/// where they come in.
pub const EAST: &str = "east";
pub const ARRIVE: &str = "arrive";

/// The tags of a shopfront's sprite, its shadow and its sign, by its place in
/// `Store::TOWN`.
pub const SHOP_TAG: &str = "shop";
pub const SHOP_SHADOW_TAG: &str = "shop_shadow";
pub const SIGN_TAG: &str = "sign";

/// The tag of the town's tiles; the homestead's are `map` 0.
pub const MAP_ID: u32 = 1;

/// A shopfront's size and its shadow, down and right of it (D20), as the
/// warehouse's.
pub const SHOP_W: f32 = 56.0;
pub const SHOP_H: f32 = 48.0;
pub const SHOP_SHADOW: Vec2 = vec2(4.0, 3.0);

/// The top of a sign's text, up from the shopfront's base, on its board.
pub const SIGN_UP: f32 = 28.0;

/// A door's zone in cells from its shopfront's spawn, the bottom-left cell of
/// its footprint: right below the door, 3 cells wide and 2 deep.
pub const DOOR_CELLS: (u32, u32, u32, u32) = (2, 1, 3, 2);

/// The tags of a home's sprite and its shadow, by its place, 0 to 3, and of
/// the square's things, by their place in `props`.
pub const HOME_TAG: &str = "home";
pub const HOME_SHADOW_TAG: &str = "home_shadow";
pub const PROP_TAG: &str = "prop";
pub const PROP_SHADOW_TAG: &str = "prop_shadow";
/// The tags of what the asks done change in the town (D55), by their place
/// in `changes`.
pub const CHANGE_TAG: &str = "change";
pub const CHANGE_SHADOW_TAG: &str = "change_shadow";

/// The homes, by their spawns, `home_1` to `home_4`; each is a frame of the
/// sprite `home`, 40 by 40 from its bottom-left.
pub const HOMES: usize = 4;
pub const HOME_W: f32 = 40.0;

/// The middles of a home's two windows, from the bottom-left of its sprite,
/// lit while someone is in.
pub const HOME_WINDOWS: [Vec2; 2] = [vec2(8.5, -14.5), vec2(31.5, -14.5)];

/// A lamp's lantern, up from its foot.
pub const LAMP_UP: f32 = 15.5;

/// The ink of the signs' letters.
const SIGN_COLOR: Color = Color::hex(0x1a1c2c);

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TownTuning {
    /// Seconds the trip fades the world out, and then in.
    pub fade: f32,
    /// The townsfolk's stroll (D54), in whole pixels a second: 30 is a pixel
    /// every other step, half the logger's walk.
    pub folk_speed: f32,
}

impl TownTuning {
    pub fn fade_steps(&self) -> u32 {
        (self.fade * 60.0).round().max(1.0) as u32
    }
}

/// Where the logger is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Place {
    Home,
    Town,
}

impl Place {
    pub fn other(self) -> Place {
        match self {
            Place::Home => Place::Town,
            Place::Town => Place::Home,
        }
    }

    /// The spawn of the edge's cells that go to the other place, and the arrow
    /// that walks into it, along x.
    pub fn exit(self) -> (&'static str, i32) {
        match self {
            Place::Home => (WEST, -1),
            Place::Town => (EAST, 1),
        }
    }

    /// Where the logger comes in, and the way they face, into the place.
    pub fn entry(self) -> (&'static str, Facing) {
        match self {
            Place::Home => (FROM_TOWN, Facing::Right),
            Place::Town => (ARRIVE, Facing::Left),
        }
    }
}

/// Who sells (D46): the warehouse at home, and the town's three shopfronts.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Store {
    #[default]
    Warehouse,
    Farm,
    Hardware,
    Garage,
    /// The general store, which buys goods (D53).
    Goods,
    /// The notice board on the square, whose menu is the townsfolk's asks
    /// (D55). Not a shopfront: it is read facing it, not at a door.
    Board,
    /// The truck in town (D59), whose menu is its bed and where it drives.
    Truck,
    /// The workshop at home (D69), whose menu is what it makes and its shop,
    /// opened in the zone at its bench.
    Workshop,
    /// The saw shed at home (D87), whose menu is its head saw, opened in the
    /// zone at its door.
    Shed,
    /// The nursery down the lane (D88, M18c), once it stands: its door sells
    /// the acorns and maple saplings.
    Nursery,
}

impl Store {
    /// The town's shopfronts, from west to east.
    pub const TOWN: [Store; 4] = [Store::Farm, Store::Hardware, Store::Garage, Store::Goods];

    /// Its spawn: the bottom-left cell of its footprint.
    pub fn spawn(self) -> &'static str {
        match self {
            Store::Warehouse => "warehouse",
            Store::Farm => "farm",
            Store::Hardware => "hardware",
            Store::Garage => "garage",
            Store::Goods => "goods",
            Store::Board => crate::folk::BOARD,
            Store::Truck => errand::TRUCK_IN,
            Store::Workshop | Store::Shed => "warehouse",
            Store::Nursery => crate::projects::NURSERY,
        }
    }

    /// Whether it is at home, the warehouse or the workshop, not in town.
    pub fn at_home(self) -> bool {
        matches!(self, Store::Warehouse | Store::Workshop | Store::Shed)
    }

    /// Its name at the top of its menu.
    pub fn title(self) -> &'static str {
        match self {
            Store::Warehouse => "WAREHOUSE",
            Store::Farm => "FARM",
            Store::Hardware => "HARDWARE",
            Store::Garage => "GARAGE",
            Store::Goods => "GOODS",
            Store::Board => "NOTICES",
            Store::Truck => "TRUCK",
            Store::Workshop => "WORKSHOP",
            Store::Shed => "SAW SHED",
            Store::Nursery => "NURSERY",
        }
    }

    /// The word on its sign, which fits the board, and in the hint at its door.
    pub fn sign(self) -> &'static str {
        match self {
            Store::Warehouse => "warehouse",
            Store::Farm => "FARM",
            Store::Hardware => "TOOLS",
            Store::Garage => "GARAGE",
            Store::Goods => "GOODS",
            Store::Board => "read",
            Store::Truck => "truck",
            Store::Workshop => "workshop",
            Store::Shed => "saw shed",
            Store::Nursery => "NURSERY",
        }
    }

    /// Every tab its menu has: the warehouse's; the workshop's, what it makes
    /// and its shop (D69); a shopfront's one, its shop, and the general
    /// store's, what it buys.
    pub fn tabs(self) -> &'static [Tab] {
        match self {
            Store::Warehouse => &Tab::ALL,
            Store::Goods => &[Tab::Sell],
            Store::Board => &[Tab::Asks],
            Store::Truck => &[Tab::Bed],
            Store::Workshop => &[Tab::Make, Tab::Shop],
            Store::Shed => &[Tab::Saw],
            _ => &[Tab::Shop],
        }
    }

    /// Its sprite in `town.sprites`.
    pub fn sprite(self) -> &'static str {
        match self {
            Store::Warehouse => "warehouse",
            Store::Farm => "farm",
            Store::Hardware => "hardware",
            Store::Garage => "garage",
            Store::Goods => "goods",
            Store::Board => "board",
            Store::Truck => "truck_side",
            Store::Workshop => "workshop",
            Store::Shed => "saw_shed",
            Store::Nursery => crate::projects::NURSERY,
        }
    }
}

/// The town and the trip there and back.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Town {
    /// The town's cells, copied from the assets at the start.
    pub map: Map,
    /// The pines round the town, drawn and never felled.
    pub pines: Vec<Tree>,
    /// Where the logger is.
    pub place: Place,
    /// Steps of the trip's fade, out and then in, while it runs.
    pub trip: Option<u32>,
    /// Whether walking into the edge does anything: not again after a
    /// refusal until the arrow is let go, so it is refused once a push.
    pub ready: bool,
    /// The townsfolk (D54), in the order of `folk::Who::ALL`.
    pub folk: Vec<Folk>,
    /// The day the townsfolk's morning was last, so each morning they are at
    /// home again.
    pub day: u32,
    /// The talk box, while it is open.
    pub talk: Option<Talk>,
}

impl Town {
    pub fn new() -> Town {
        let map = Map::load::<World>(MAP);
        let pines = trees::from_map(&map, &mut Ids::new());
        // The townsfolk come in once the world is made, settled to its day.
        let folk = Vec::new();
        Town {
            map,
            pines,
            place: Place::Home,
            trip: None,
            ready: true,
            folk,
            day: 1,
            talk: None,
        }
    }
}

impl Default for Town {
    fn default() -> Self {
        Town::new()
    }
}

/// What keeps the logger from going: the logger crosses, with what they
/// carry, or the truck with them at the wheel (D46, D59).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Burden {
    /// The cow's lead in hand, and the sled with it.
    Leading,
    /// At the wheel of the tractor, which stays at home.
    Tractor,
    /// On foot in town with the truck parked there, which goes home with them.
    Truck,
    /// Pushing or riding a mower, which stays home (D91).
    Mower,
}

impl Burden {
    /// What the hint bar says.
    pub fn hint(self) -> &'static str {
        match self {
            Burden::Leading => "let go of cow first",
            Burden::Tractor => "tractor stays home",
            Burden::Truck => "drive the truck home",
            Burden::Mower => "mower stays home",
        }
    }
}

/// Whether the logger is in town.
pub fn here(world: &World) -> bool {
    world.town.place == Place::Town
}

/// The map the logger is on.
pub fn map(world: &World) -> &Map {
    if here(world) { &world.town.map } else { &world.map }
}

/// Whether the trip's fade is under way, when the buttons do nothing.
pub fn traveling(world: &World) -> bool {
    world.town.trip.is_some()
}

/// The cell the middle of the logger's feet is in, on the map they are on.
fn feet_cell(world: &World) -> Option<Cell> {
    map(world).cell_at(world.player.body.rect().center())
}

/// Whether the logger's feet are on the edge's way to the other place, or,
/// at home at the wheel, the truck or the tractor is on it.
pub fn at_exit(world: &World) -> bool {
    let (spawn, _) = world.town.place.exit();
    let map = map(world);
    let rect = match (&world.truck, &world.tractor) {
        _ if here(world) => None,
        (Some(truck), _) if truck.driven => Some(truck.rect()),
        (_, Some(tractor)) if tractor.driven => Some(tractor.rect()),
        _ => None,
    };
    if let Some(rect) = rect {
        return map.spawns_of(spawn).any(|exit| map.cell_rect(exit).overlaps(rect));
    }
    feet_cell(world).is_some_and(|cell| map.spawns_of(spawn).any(|exit| exit == cell))
}

/// Whether the logger is within two cells of the way out, where the hint bar
/// names it.
pub fn near_exit(world: &World) -> bool {
    let (spawn, _) = world.town.place.exit();
    let Some(at) = feet_cell(world) else { return false };
    (map(world).spawns_of(spawn)).any(|exit| exit.col.abs_diff(at.col) <= 2 && exit.row.abs_diff(at.row) <= 2)
}

/// What the logger would have to leave behind to go, if anything.
pub fn burden(world: &World) -> Option<Burden> {
    if crate::tractor::driving(world) {
        Some(Burden::Tractor)
    } else if world.cow.as_ref().is_some_and(|cow| cow.led) {
        Some(Burden::Leading)
    } else if crate::mower::pushing(world) || crate::mower::riding(world) {
        Some(Burden::Mower)
    } else if here(world) && errand::parked(world) {
        Some(Burden::Truck)
    } else {
        None
    }
}

/// Whether the logger is walking freely, or driving at home: no menu, cut
/// mode, press or stroke, so the arrows walk them; in town, not in the truck,
/// which drives itself.
fn walking(world: &World) -> bool {
    !(here(world) && truck::driving(world))
        && world.menu.is_none()
        && world.town.talk.is_none()
        && world.cut.is_none()
        && world.press.is_none()
        && world.player.chop.is_none()
}

/// The town's part of a step, first after the clock: the trip's fade, which
/// puts the logger in the other place halfway, or the logger walking into the
/// way out, which starts it, or is refused for what they have with them.
/// Returns whether the trip has the buttons this step.
pub fn step(world: &mut World, input: &Input, events: &mut Vec<Event>) -> bool {
    if let Some(trip) = world.town.trip {
        let fade = world.tuning.town.fade_steps();
        let trip = trip + 1;
        world.town.trip = (trip < 2 * fade).then_some(trip);
        if trip == fade {
            arrive(world);
        }
        return true;
    }
    let (_, way) = world.town.place.exit();
    if input.axis_x() as i32 != way {
        world.town.ready = true;
        return false;
    }
    if !world.town.ready || !walking(world) || !at_exit(world) {
        return false;
    }
    world.town.ready = false;
    if let Some(why) = burden(world) {
        events.push(Event::TripRefused { why });
        return false;
    }
    world.town.trip = Some(0);
    events.push(Event::Traveled { to: world.town.place.other() });
    true
}

/// Halfway through the trip, in the dark: the logger stands at the other
/// place's way in, facing into it, and the view follows them there; at the
/// wheel, the truck comes too (`errand`).
fn arrive(world: &mut World) {
    let to = world.town.place.other();
    world.town.place = to;
    if truck::driving(world) {
        match to {
            Place::Town => errand::come_in(world),
            Place::Home => errand::go_home(world),
        }
        world.camera = camera::follow(world.player.feet(), map(world));
        return;
    }
    let (spawn, facing) = to.entry();
    let map = map(world);
    let cell = (map.spawns_of(spawn).next()).unwrap_or_else(|| panic!("the map has a `{spawn}`"));
    let player = Player {
        facing,
        ..Player::on_cell(map, cell)
    };
    let camera = camera::follow(player.feet(), map);
    (world.player, world.camera) = (player, camera);
}

/// How bright the world is through the trip's fade, from 1 down to 0 and back.
pub fn brightness(world: &World) -> f32 {
    let fade = world.tuning.town.fade_steps() as f32;
    match world.town.trip {
        None => 1.0,
        Some(trip) => ((trip as f32 - fade).abs() / fade).min(1.0),
    }
}

/// The bottom-left of a shopfront's footprint in the town, where its sprite's
/// origin goes.
pub fn base(map: &Map, store: Store) -> Vec2 {
    let cell = (map.spawns_of(store.spawn()).next()).unwrap_or_else(|| panic!("town.map has a {store:?}"));
    let rect = map.cell_rect(cell);
    vec2(rect.x, rect.bottom())
}

/// A shopfront's door zone in the world: where `a` opens its menu.
pub fn door_zone(map: &Map, store: Store) -> Rect {
    let (dc, dr, w, h) = DOOR_CELLS;
    let spawn = (map.spawns_of(store.spawn()).next()).unwrap_or_else(|| panic!("town.map has a {store:?}"));
    let first = map.cell_rect(Cell::new(spawn.col + dc, spawn.row + dr));
    Rect::new(first.x, first.y, first.w * w as f32, first.h * h as f32)
}

/// The shopfront at whose door the middle of the logger's feet is, in town,
/// or the nursery's once it stands (M18c).
pub fn door(world: &World) -> Option<Store> {
    if !here(world) {
        return None;
    }
    let feet = world.player.body.rect().center();
    let nursery = crate::projects::built(world, crate::projects::Project::Nursery).then_some(Store::Nursery);
    (Store::TOWN.into_iter().chain(nursery)).find(|&store| door_zone(&world.town.map, store).contains(feet))
}

/// In town, a fresh press of `a` at a door opens that shopfront's menu, and the
/// logger stands still; anywhere else, it talks to whoever they face, or reads
/// the notice board (`folk::press`), or else is the parked truck's
/// (`errand::press`). `b` with something in the arms is refused: nothing is
/// set down in town (D59). Returns whether any of them holds the logger.
pub fn press(world: &mut World, input: &Input, events: &mut Vec<Event>) -> bool {
    if world.menu.is_some() {
        return false;
    }
    let fresh = input.newly_pressed(&world.prev_input);
    // The logger's place at the vows (D115).
    if fresh.a && crate::ending::offered(world) {
        crate::ending::begin(world);
        return true;
    }
    if world.town.talk.is_some() || (door(world).is_none() && folk::ahead(world).is_some()) {
        return folk::press(world, input, events);
    }
    // The parts of the town's project taken, into its zone (D88).
    if fresh.a && haul::hands_full(world) && crate::projects::in_zone(world) && door(world).is_none() {
        crate::projects::bring_from_hands(world, events);
        return false;
    }
    if fresh.b && haul::hands_full(world) {
        match (world.arms, &world.carry) {
            (Some(arms), _) => events.push(Event::SetDownRefused { good: arms.good }),
            (None, Some(piece)) => events.push(Event::PutDownRefused { trunk: piece.id }),
            _ => {}
        }
        return false;
    }
    if door(world).is_none() {
        return errand::press(world, input, events);
    }
    if !fresh.a {
        return false;
    }
    let Some(store) = door(world) else { return false };
    world.menu = Some(Menu {
        tab: store.tabs()[0],
        row: 0,
        store,
        work: 0,
    });
    world.player.walk = 0;
    world.player.idle = 0;
    true
}

/// The bottom-left of home `home`'s footprint, where its sprite's origin goes.
pub fn home_base(map: &Map, home: usize) -> Vec2 {
    let spawn = format!("home_{}", home + 1);
    let cell = (map.spawns_of(&spawn).next()).unwrap_or_else(|| panic!("town.map has a `{spawn}`"));
    let rect = map.cell_rect(cell);
    vec2(rect.x, rect.bottom())
}

/// Who lives in `home`, as the hint bar names it: "Mabel & Otto's", "June's";
/// one down the lane only once they have moved in (D88), and none before.
pub fn owners(world: &World, home: usize) -> Option<String> {
    let names: Vec<&str> = (Who::ALL.into_iter())
        .filter(|&who| who.home() == home && crate::projects::moved_in(world, who))
        .map(Who::name)
        .collect();
    (!names.is_empty()).then(|| format!("{}'s", names.join(" & ")))
}

/// The front of home `home`: the two rows of cells below it, as wide as it
/// is, where its door is.
pub fn home_front(map: &Map, home: usize) -> Rect {
    let base = home_base(map, home);
    let (_, h) = map.cell_size();
    Rect::new(base.x, base.y, HOME_W, (2 * h) as f32)
}

/// The place the logger stands before on foot in town, as the hint bar names
/// it (D104): a home, by who lives there, or the stage or the church once it
/// stands.
pub fn before(world: &World) -> Option<String> {
    if !here(world) || truck::driving(world) {
        return None;
    }
    let map = &world.town.map;
    let feet = world.player.body.rect().center();
    if let Some(home) = (0..HOMES + 2).find(|&home| home_front(map, home).contains(feet)) {
        return owners(world, home);
    }
    use crate::projects::Project;
    ([Project::Stage, Project::Church].into_iter())
        .find(|&project| crate::projects::built(world, project) && crate::projects::zone(map, project).contains(feet))
        .map(|project| format!("The {}", project.name().to_lowercase()))
}

/// Whether someone is at home in `home`, so its windows are lit at night: one
/// down the lane only once they have moved in (D88).
pub fn home_lit(world: &World, home: usize) -> bool {
    (world.town.folk.iter()).any(|folk| {
        folk.inside && folk.who.home() == home && crate::projects::moved_in(world, folk.who)
    })
}

/// A thing on the square (D54) or one an ask done has put in the town (D57):
/// its sprite and frame, where its origin goes, the offset of its shadow, if
/// it casts one, and the y it is sorted by among the figures: its origin's,
/// or for what hangs on a home's wall, the home's foot.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Prop {
    pub sprite: &'static str,
    pub frame: u32,
    pub at: Vec2,
    pub shadow: Option<Vec2>,
    pub foot: f32,
}

impl Prop {
    fn new(sprite: &'static str, at: Vec2, shadow: Option<Vec2>) -> Prop {
        Prop { sprite, frame: 0, at, shadow, foot: at.y }
    }

    /// A thing standing with its origin `at`, sorted by its origin's y.
    pub fn at(sprite: &'static str, at: Vec2, shadow: Option<Vec2>) -> Prop {
        Prop::new(sprite, at, shadow)
    }
}

/// The bottom-left of `cell`, where a prop's origin goes.
fn corner(map: &Map, cell: Cell) -> Vec2 {
    let rect = map.cell_rect(cell);
    vec2(rect.x, rect.bottom())
}

/// The square's things, each at a spawn of the town's map: the old tree, the
/// well, the board and the benches at the bottom-left of their cells, the lamps
/// at the middle of their cell's foot.
pub fn props(map: &Map) -> Vec<Prop> {
    let mut props = Vec::new();
    for (spawn, sprite, shadow) in [
        ("old_tree", "old_tree", Some(vec2(4.0, 3.0))),
        ("well", "well", Some(vec2(3.0, 2.0))),
        (folk::BOARD, "board", Some(vec2(3.0, 2.0))),
        ("bench", "bench", Some(vec2(2.0, 1.0))),
        ("roses", "roses", None),
    ] {
        for cell in map.spawns_of(spawn) {
            props.push(Prop::new(sprite, corner(map, cell), shadow));
        }
    }
    for cell in map.spawns_of("lamp") {
        props.push(Prop::new("lamp", corner(map, cell) + vec2(4.0, 0.0), Some(vec2(2.0, 1.0))));
    }
    props
}

/// Where a birdhouse hangs on a home's wall, from its bottom-left (D57): by
/// the left window, and right of the door.
pub const BIRDHOUSE_WINDOW: Vec2 = vec2(11.0, -14.0);
pub const BIRDHOUSE_DOOR: Vec2 = vec2(23.0, -14.0);

/// The cells each ask done makes solid, or walkable over water, by their
/// spawn on the town's map (D57).
pub fn reshaped(quest: Quest) -> &'static [&'static str] {
    match quest {
        Quest::Kneeler => &["kneeler"],
        Quest::Garden => &["garden_bench"],
        Quest::Porch => &["porch_chair"],
        Quest::School => &["school_stool"],
        Quest::PondStool => &["pond_stool"],
        Quest::Jetty => &["jetty"],
        Quest::Bench => &["square_bench"],
        Quest::Clock => &["clock"],
        Quest::Stalls => &["stall"],
        _ => &[],
    }
}

/// The kind a cell of what an ask puts in the town becomes: solid over grass
/// (`prop`, the grass showing) and paving (`fixture`, paved alike), and a
/// jetty's deck over water; none if it already is one of them.
fn reshape_kind(kind: &str) -> Option<&'static str> {
    match kind {
        "grass" => Some("prop"),
        "paving" => Some("fixture"),
        "water" => Some("jetty"),
        _ => None,
    }
}

/// Makes the cells of every ask done, and of every project of the town
/// standing (D88), what they become (D57), but those the
/// logger or anyone out of doors stands on, which wait until they step off;
/// and anyone whose way crosses a cell made solid finds another. Run each
/// step, and on a load.
pub fn reshape(world: &mut World) {
    let logger = here(world).then(|| world.player.body.rect());
    let bodies: Vec<Rect> = (world.town.folk.iter()).filter(|folk| !folk.inside).map(Folk::body).collect();
    let map = &mut world.town.map;
    let mut solid = false;
    let standing = world.projects.built.iter().flat_map(|&(project, _)| project.reshaped());
    for &spawn in world.quests.done.iter().flat_map(|&quest| reshaped(quest)).chain(standing) {
        let cells: Vec<Cell> = map.spawns_of(spawn).collect();
        for cell in cells {
            let Some(kind) = map.kind(cell).and_then(reshape_kind) else { continue };
            let rect = map.cell_rect(cell);
            if logger.is_some_and(|me| me.overlaps(rect)) || bodies.iter().any(|body| body.overlaps(rect)) {
                continue;
            }
            map.set(cell, kind);
            solid |= kind != "jetty";
        }
    }
    if !solid {
        return;
    }
    let map = &world.town.map;
    for folk in &mut world.town.folk {
        if folk.path.iter().any(|&cell| map.is_solid(cell))
            && let Some(at) = map.cell_at(vec2(folk.feet.0 as f32, folk.feet.1 as f32 - 1.0))
        {
            folk.path = folk::route(map, at, folk::spot_cell(map, folk.who, folk.goal));
        }
    }
}

/// What the asks done have put in the town (D55, D57): Mabel's stool by the
/// roses and their fence; Otto's bench behind them, the clock on the square
/// and the porch's maple chairs; June's birdhouses on the walls, a bird on one
/// some mornings, and the stools round the old tree; Hank's stool by the pond
/// and his boat by the jetty, unless he is out in it; Rosa's fourth bench, and
/// the stalls, dressed on market day.
pub fn changes(world: &World) -> Vec<Prop> {
    let map = &world.town.map;
    let done = |quest| quests::done(world, quest);
    let mut props = Vec::new();
    let at_each = |spawn: &str, sprite: &'static str, shadow: Option<Vec2>, props: &mut Vec<Prop>| {
        for cell in map.spawns_of(spawn) {
            props.push(Prop::new(sprite, corner(map, cell), shadow));
        }
    };
    if done(Quest::Kneeler) {
        at_each("kneeler", "stool", Some(vec2(1.0, 1.0)), &mut props);
    }
    if done(Quest::Fence) {
        for cell in map.spawns_of("roses") {
            props.push(Prop::new("rose_fence", corner(map, cell) + vec2(0.0, 5.0), Some(vec2(1.0, 1.0))));
        }
    }
    if done(Quest::Garden)
        && let Some(cell) = map.spawns_of("garden_bench").next()
    {
        props.push(Prop::new("bench", corner(map, cell), Some(vec2(2.0, 1.0))));
    }
    if done(Quest::Porch) {
        at_each("porch_chair", "chair", Some(vec2(2.0, 1.0)), &mut props);
    }
    if done(Quest::School) {
        at_each("school_stool", "stool", Some(vec2(1.0, 1.0)), &mut props);
    }
    if done(Quest::PondStool) {
        at_each("pond_stool", "stool", Some(vec2(1.0, 1.0)), &mut props);
    }
    if done(Quest::Bench)
        && let Some(cell) = map.spawns_of("square_bench").next()
    {
        props.push(Prop::new("bench", corner(map, cell), Some(vec2(2.0, 1.0))));
    }
    if done(Quest::Clock)
        && let Some(cell) = map.spawns_of("clock").next()
    {
        props.push(Prop::new("clock", corner(map, cell) + vec2(4.0, 0.0), Some(vec2(3.0, 1.0))));
    }
    if done(Quest::Stalls) {
        let frame = u32::from(quests::market_day(world));
        for cell in map.spawns_of("stall").step_by(STALL_CELLS) {
            props.push(Prop { frame, ..Prop::new("stall", corner(map, cell), Some(vec2(3.0, 2.0))) });
        }
    }
    let afloat = world.town.folk.iter().any(|folk| folk.afloat());
    if done(Quest::Boat)
        && !afloat
        && let Some(cell) = map.spawns_of("mooring").next()
    {
        props.push(Prop::new("rowboat", map.cell_rect(cell).center(), None));
    }
    // The stage's benches (D88), brought or standing.
    props.extend(crate::projects::benches(world));
    let mut birdhouses = Vec::new();
    if done(Quest::Window) {
        birdhouses.push((home_base(map, Who::June.home()), BIRDHOUSE_WINDOW));
    }
    if done(Quest::Doors) {
        birdhouses.extend((0..HOMES).map(|home| (home_base(map, home), BIRDHOUSE_DOOR)));
    }
    let morning = world.clock.tick < BIRD_UNTIL;
    for (index, &(home, on)) in birdhouses.iter().enumerate() {
        props.push(Prop { foot: home.y, ..Prop::new("birdhouse", home + on, None) });
        if morning && trees::hash(world.clock.day, index as u32 + 11).is_multiple_of(BIRD_ONE_IN) {
            props.push(Prop { foot: home.y, ..Prop::new("bird", home + on + BIRD_ON_ROOF, None) });
        }
    }
    props
}

/// The cells of a market stall, along a row.
pub const STALL_CELLS: usize = 3;

/// A bird sits on a birdhouse's roof (D57) one morning in `BIRD_ONE_IN`, until
/// `BIRD_UNTIL` steps in, at `BIRD_ON_ROOF` from the birdhouse's origin.
pub const BIRD_ONE_IN: u32 = 2;
pub const BIRD_UNTIL: u32 = 240 * 60;
pub const BIRD_ON_ROOF: Vec2 = vec2(2.0, -6.0);

/// The middle of the clock's face from its origin, and its hands' lengths.
pub const CLOCK_FACE: Vec2 = vec2(0.5, -25.5);
const HOUR_HAND: f32 = 2.0;
const MINUTE_HAND: f32 = 3.0;
const HANDS_COLOR: Color = Color::hex(0x1a1c2c);
/// The tag of the clock's hands.
pub const HANDS_TAG: &str = "clock_hands";

/// The twelve ways a hand points round the face, from twelve o'clock.
const DIAL: [Vec2; 12] = [
    vec2(0.0, -1.0),
    vec2(0.5, -0.866),
    vec2(0.866, -0.5),
    vec2(1.0, 0.0),
    vec2(0.866, 0.5),
    vec2(0.5, 0.866),
    vec2(0.0, 1.0),
    vec2(-0.5, 0.866),
    vec2(-0.866, 0.5),
    vec2(-1.0, 0.0),
    vec2(-0.866, -0.5),
    vec2(-0.5, -0.866),
];

/// Which of the twelve ways the hour and the minute hands point at `hour`.
pub fn hands(hour: f32) -> (usize, usize) {
    let whole = hour.floor();
    ((whole as usize) % 12, ((hour - whole) * 12.0).round() as usize % 12)
}

/// The clock's hands on its face, its origin at `at`, at the hour now.
fn draw_hands(world: &World, at: Vec2, d: &mut DrawList) {
    let (hour, minute) = hands(clock::hour(&world.tuning.clock, world.clock.tick));
    let middle = at + CLOCK_FACE;
    d.line(middle, middle + DIAL[minute] * MINUTE_HAND, HANDS_COLOR).tag(HANDS_TAG, 1);
    d.line(middle, middle + DIAL[hour] * HOUR_HAND, HANDS_COLOR).tag(HANDS_TAG, 0);
}

/// Where each lamp's lantern is, lit from dusk to dawn.
pub fn lamps(map: &Map) -> Vec<Vec2> {
    (props(map).into_iter()).filter(|prop| prop.sprite == "lamp").map(|prop| prop.at - vec2(0.0, LAMP_UP)).collect()
}

/// A shopfront of the town, a home, a thing on the square, a pine there, one of
/// the townsfolk or the logger, sorted by the y of its foot.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Thing {
    Shop(usize),
    Home(usize),
    Prop(usize),
    Change(usize),
    /// A project's lot (D88), by its place in `Project::ALL`, and the logs
    /// piled by the one taken.
    Lot(usize),
    LotPile,
    Pine(usize),
    Folk(usize),
    /// The truck in town (D59).
    Truck,
    /// Its small trailer, behind it on the street (D67).
    TruckTrailer,
    Player,
}

/// The town's frame in the world, under the light layer: the ground, the
/// shadows, and the shopfronts, the homes, the square's things, the pines, the
/// townsfolk and the logger sorted by the y of their feet, each shopfront with
/// its sign.
pub fn draw(world: &World, d: &mut DrawList) {
    let map = &world.town.map;
    let view = camera::view(world.camera);
    let props = props(map);
    let changes = changes(world);
    // The ground in its season's colors (D96), and fall's puddles on it.
    let season = crate::seasons::now(world);
    crate::seasons::graded(d, crate::seasons::ground_grade(season), crate::seasons::GROUND_LAYER_TAG, |d| {
        d.tiles(map).tag("map", MAP_ID);
        water::draw(world, map, view, d);
    });
    crate::seasons::draw_puddles(world, map, view, d);
    crate::seasons::draw_tufts(world, map, view, d);
    crate::nature::draw_ground(world, map, &world.town.pines, view, d);
    crate::fx::draw_marks(world, view, d);
    crate::projects::draw_ground(world, d);
    for (index, store) in Store::TOWN.into_iter().enumerate() {
        d.sprite(store.sprite(), base(map, store) + SHOP_SHADOW)
            .blend(Blend::Darker)
            .tag(SHOP_SHADOW_TAG, index as u32);
    }
    for home in 0..HOMES {
        d.sprite("home", home_base(map, home) + SHOP_SHADOW)
            .frame(home as u32)
            .blend(Blend::Darker)
            .tag(HOME_SHADOW_TAG, home as u32);
    }
    for (index, prop) in props.iter().enumerate() {
        if let Some(offset) = prop.shadow {
            d.sprite(crate::seasons::dressed_sprite(prop.sprite, season), prop.at + offset).frame(prop.frame).blend(Blend::Darker).tag(PROP_SHADOW_TAG, index as u32);
        }
    }
    for (index, prop) in changes.iter().enumerate() {
        if let Some(offset) = prop.shadow {
            d.sprite(crate::seasons::dressed_sprite(prop.sprite, season), prop.at + offset)
                .frame(prop.frame)
                .blend(Blend::Darker)
                .tag(CHANGE_SHADOW_TAG, index as u32);
        }
    }
    crate::projects::draw_shadows(world, d);
    trees::draw_shadows(&world.town.pines, &[], map, view, d);
    folk::draw_shadows(world, d);
    errand::draw_shadow(world, d);
    let riding = truck::driving(world);
    if !riding {
        player::draw_shadow(&world.player, d);
    }
    let mut things: Vec<(i32, Thing)> = Vec::new();
    if let Some(foot) = errand::foot(world) {
        things.push((foot, Thing::Truck));
    }
    if let Some(rect) = crate::truck_trailer::town_rect(world) {
        things.push((rect.bottom() as i32, Thing::TruckTrailer));
    }
    for (index, store) in Store::TOWN.into_iter().enumerate() {
        things.push((base(map, store).y as i32, Thing::Shop(index)));
    }
    for home in 0..HOMES {
        things.push((home_base(map, home).y as i32, Thing::Home(home)));
    }
    for (index, prop) in props.iter().enumerate() {
        things.push((prop.at.y as i32, Thing::Prop(index)));
    }
    for (index, prop) in changes.iter().enumerate() {
        things.push((prop.foot as i32, Thing::Change(index)));
    }
    for (foot, project) in crate::projects::feet(world) {
        let index = crate::projects::Project::ALL.iter().position(|&held| held == project).unwrap_or(0);
        things.push((foot, Thing::Lot(index)));
    }
    if let Some(foot) = crate::projects::pile_feet(world) {
        things.push((foot, Thing::LotPile));
    }
    for (foot, index) in folk::standing(world) {
        things.push((foot, Thing::Folk(index)));
    }
    for (index, pine) in world.town.pines.iter().enumerate() {
        let root = trees::root(map, pine);
        if trees::may_show(root, view) {
            things.push((root.y as i32, Thing::Pine(index)));
        }
    }
    if !riding {
        things.push((world.player.feet().y as i32, Thing::Player));
    }
    things.sort();
    for (_, thing) in things {
        match thing {
            Thing::Shop(index) => {
                let store = Store::TOWN[index];
                let at = base(map, store);
                d.sprite(crate::seasons::sprite_now(world, store.sprite()), at).tag(SHOP_TAG, index as u32);
                let sign = store.sign();
                let left = at.x + (SHOP_W - 8.0 * sign.len() as f32) / 2.0;
                d.text(vec2(left, at.y - SIGN_UP), sign, SIGN_COLOR).tag(SIGN_TAG, index as u32);
            }
            Thing::Home(home) => {
                d.sprite(crate::seasons::sprite_now(world, "home"), home_base(map, home)).frame(home as u32).tag(HOME_TAG, home as u32);
                if home_lit(world, home) {
                    crate::clock::draw_panes(world, home_base(map, home), &crate::clock::HOME_PANES, home as u32, d);
                }
            }
            Thing::Prop(index) => {
                d.sprite(crate::seasons::dressed_sprite(props[index].sprite, season), props[index].at).tag(PROP_TAG, index as u32);
            }
            Thing::Change(index) => {
                let prop = changes[index];
                d.sprite(prop.sprite, prop.at).frame(prop.frame).tag(CHANGE_TAG, index as u32);
                if prop.sprite == "clock" {
                    draw_hands(world, prop.at, d);
                }
            }
            Thing::Lot(index) => crate::projects::draw_lot(world, crate::projects::Project::ALL[index], d),
            Thing::LotPile => crate::projects::draw_pile(world, d),
            Thing::Folk(index) => folk::draw(world, index, d),
            Thing::Pine(index) => {
                let pine = &world.town.pines[index];
                trees::draw(pine, map, wind::leans(world, map, pine), crate::seasons::now(world), d)
            }
            Thing::Truck => errand::draw(world, d),
            Thing::TruckTrailer => errand::draw_trailer(world, d),
            Thing::Player => {
                haul::draw_load(world, true, d);
                crate::seasons::dressed(world, d, |d| player::draw(&world.player, &world.tuning, player::at_ease(world), crate::fx::stoop(world), d));
                haul::draw_load(world, false, d);
            }
        }
    }
}

/// The trip's fade runs no longer than its two halves; a shopfront's menu is
/// open only in town, on its one tab, and the warehouse's only at home; no
/// cow is led and no truck driven in town.
pub fn check(world: &World) -> Result<(), String> {
    if let Some(trip) = world.town.trip
        && trip >= 2 * world.tuning.town.fade_steps()
    {
        return Err(format!("the trip's fade is at {trip}, past its {}", 2 * world.tuning.town.fade_steps()));
    }
    if let Some(menu) = world.menu {
        if menu.store.at_home() == here(world) {
            return Err(format!("the {:?}'s menu is open with the logger at {:?}", menu.store, world.town.place));
        }
        if !menu.store.tabs().contains(&menu.tab) {
            return Err(format!("the {:?}'s menu is on its tab {:?}", menu.store, menu.tab));
        }
    }
    if here(world) && matches!(burden(world), Some(Burden::Leading | Burden::Tractor)) {
        return Err(format!("in town with {:?}", burden(world)));
    }
    if world.town.talk.is_some() && world.menu.is_some() {
        return Err("the talk box and a menu are open at once".to_string());
    }
    folk::check(world)
}
