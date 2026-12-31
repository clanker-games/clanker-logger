//! The game: a logger in a clearing of pine woods, with the warehouse, a pond and
//! the rail line (M1 to M11b of `docs/plan.md`). The logger walks, standing trees
//! and buildings stop them, and the camera follows. Facing a tree they chop it
//! down with the axe, or the chainsaw once bought, the way they face, onto the cells a ghost shows; at a
//! trunk lying down they buck it into pieces at a mark they slide along it; and
//! they carry the pieces one at a time to the warehouse's stock. There, a menu
//! fills orders from the stock for money, sells the rest as scrap, and has a
//! shop of saplings, which, planted, grow each morning into pines. A road west
//! leads to a town (D46), where a farm sells the cow, which, led, follows their
//! trail with a sled that takes a whole trunk; a hardware store the bow saw and
//! chainsaw, which cut faster; and a garage the truck, which, driven, takes
//! several pieces home. Over the river to the south, which the logger and the
//! cow wade at the ford and the truck crosses once the bridge is repaired, the
//! far bank grows maple, heavier and better paid (D47). Deer, rabbits, foxes
//! and birds wander the grass and keep away from the logger. A workshop on the
//! warehouse (D53) makes goods from short pieces, sold at a general store in
//! town. A barn built of the logger's own timber (D56) houses the tractor,
//! whose felling head fells a tree while `a` is held, and its trailer (D58),
//! whose winch takes three logs, whole ones too, its grapple, which carries
//! any log, and its processor, which cuts at the mark at once (D60). Logs and
//! goods go to town in the logger's arms, one piece or an armful at a time, or
//! on the truck's bed, which drives there along the town's street to the stop
//! picked (D59, `errand`). A rail station on its site far south on the line
//! (D66) ships the logs loaded on its flatcar home on the northbound train,
//! and a mill on the river's far east (D77) sends them down the river, which
//! runs west, to the boom below the barn.
//! The workshop's goods, and its decorations, a lamp post, a planter, a
//! picnic table, a signpost and a mailbox, are set down on the homestead to
//! stand there (D70, `decor`).
//!
//! Each system is a module with its types, its step and its draw: `animals`, `player`,
//! `trees`, `tools`, `felling`, `wood`, `bucking`, `haul`, `decor`, `cow`, `warehouse`, `orders`,
//! `truck`, `truck_trailer` (its small trailer, D67), `errand` (the truck in town), `barn`, `tractor`, `trailer`, `grapple`, `processor`, `shop`, `station`, `log_deck`, `mill`, `boom`, `workshop`, `town`, `river`, `planting`, `menu`, `overview` (the map screen), `rail`, `smoke`, `clock`, `sound`, `music`, `camera`, `hud`
//! (the hint bar), `save` (what a save keeps, D29), and `scenarios`, the starts
//! that tests and `sim` begin from; `draw` puts their drawing in order. Its
//! tuning is `tuning.toml`, its asset files are in `assets/`, and its tests are
//! in `tests/`. `cargo sim` runs it headless; `cargo play` opens its
//! window.

pub mod achievements;
pub mod ambient;
pub mod animals;
pub mod barn;
pub mod book;
pub mod boom;
pub mod bucking;
pub mod cabin;
pub mod camera;
pub mod clock;
pub mod cow;
pub mod decor;
pub mod draw;
pub mod ending;
pub mod errand;
pub mod esc_menu;
pub mod event;
pub mod felling;
pub mod fishing;
pub mod garden;
pub mod gate;
pub mod glass;
pub mod lawn;
pub mod mower;
pub mod music;
pub mod nature;
pub mod grinding;
pub mod haul;
pub mod log_deck;
pub mod mill;
pub mod hud;
pub mod lessons;
pub mod tips;
pub mod kiln;
pub mod lights;
pub mod marks;
pub mod menu;
pub mod orders;
pub mod overview;
pub mod pasture;
pub mod roped;
pub mod planter;
pub mod planting;
pub mod player;
pub mod rail;
pub mod river;
pub mod save;
pub mod shed;
pub mod scenarios;
pub mod seasons;
pub mod shop;
pub mod station;
pub mod smoke;
pub mod sound;
pub mod tools;
pub mod town;
pub mod town_page;
pub mod folk;
pub mod fx;
pub mod giants;
pub mod icons;
pub mod jinker;
pub mod quests;
pub mod tractor;
pub mod trailer;
pub mod grapple;
pub mod processor;
pub mod projects;
pub mod trees;
pub mod truck;
pub mod truck_trailer;
pub mod warehouse;
pub mod water;
pub mod turns;
pub mod wheels;
pub mod wind;
pub mod wood;
pub mod workshop;

use engine::prelude::*;
use serde::{Deserialize, Serialize};

pub use animals::{Animal, AnimalsTuning, Wildlife};
pub use bucking::{BuckingTuning, Cut};
pub use cabin::{Cabin, CabinTuning};
pub use kiln::{Kilns, KilnTuning};
pub use clock::{Clock, ClockTuning};
pub use cow::{Cow, CowTuning};
pub use event::Event;
pub use felling::FellingTuning;
pub use haul::{Armful, HaulTuning};
pub use hud::HudTuning;
pub use menu::{Menu, Tab};
pub use orders::{Order, OrdersTuning};
pub use overview::Overview;
pub use planting::{PlantingTuning, Sapling};
pub use shop::{Item, ShopTuning};
pub use station::{Station, StationTuning};
pub use mill::{Mill, MillTuning};
pub use player::{Facing, PLAYER_TAG, Player, PlayerTuning};
pub use rail::{Rail, RailTuning, Train};
pub use save::Kept;
pub use barn::Barn;
pub use tools::{Tool, ToolsTuning};
pub use tractor::{Attachment, End, Tractor, TractorTuning};
pub use trailer::{Trailer, TrailerTuning};
pub use jinker::{Jinker, JinkerTuning};
pub use shed::{Shed, ShedTuning};
pub use town::{Place, Store, Town, TownTuning};
pub use trees::{Look, Species, Stump, Tree};
pub use truck::{Truck, TruckTuning};
pub use truck_trailer::TruckTrailer;
pub use warehouse::{WAREHOUSE_SHADOW, WAREHOUSE_SHADOW_TAG, WAREHOUSE_TAG, WarehouseTuning};
pub use wood::{Piece, Trunk};
pub use workshop::{Good, WorkshopTuning};

/// The one map, in `assets/homestead.map`.
pub const MAP: &str = "homestead";

/// The numbers a person tunes while watching.
///
/// `tuning.toml` is the only place the values live. It is embedded here as the
/// default, `play` watches it on disk, and `sim` replaces or overrides it per run.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Tuning {
    /// Where the game starts: a scenario of `scenarios.rs`.
    pub start: String,
    /// The clear color, seen only past the map's edge.
    pub bg_color: Color,
    pub player: PlayerTuning,
    pub felling: FellingTuning,
    /// The giant oaks (D87).
    pub giant: giants::GiantTuning,
    pub bucking: BuckingTuning,
    pub tools: ToolsTuning,
    pub haul: HaulTuning,
    pub warehouse: WarehouseTuning,
    pub orders: OrdersTuning,
    pub shop: ShopTuning,
    pub cow: CowTuning,
    pub truck: TruckTuning,
    pub tractor: TractorTuning,
    /// The lawn and the riding mower (D91).
    pub lawn: lawn::LawnTuning,
    pub trailer: TrailerTuning,
    /// The jinker (D87).
    pub jinker: JinkerTuning,
    /// The saw shed (D87).
    pub shed: ShedTuning,
    pub rail: RailTuning,
    pub clock: ClockTuning,
    pub planting: PlantingTuning,
    pub animals: AnimalsTuning,
    pub hud: HudTuning,
    pub town: TownTuning,
    pub workshop: WorkshopTuning,
    pub station: StationTuning,
    pub mill: MillTuning,
    pub cabin: CabinTuning,
    /// The town's projects (D88).
    pub projects: projects::ProjectsTuning,
    /// The kilns (D86).
    pub kiln: KilnTuning,
    pub wind: wind::WindTuning,
    /// The seasons (D96).
    pub seasons: seasons::SeasonsTuning,
    /// Fishing (D101).
    pub fishing: fishing::FishingTuning,
    /// The book and the binoculars (D101).
    pub book: book::BookTuning,
    /// The world's small sounds (D106).
    pub ambient: ambient::AmbientTuning,
    /// The music (D113): its levels, and the quiet between its tunes.
    pub music: music::MusicTuning,
}

impl Default for Tuning {
    /// The embedded `tuning.toml`. Panics if that file is not a complete tuning,
    /// which any test that makes a world would catch.
    fn default() -> Self {
        match parse_tuning(include_str!("../tuning.toml")) {
            Ok(tuning) => tuning,
            Err(error) => panic!("tuning.toml: {error}"),
        }
    }
}

/// The whole state of the game.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct World {
    pub rng: Rng,
    pub tuning: Tuning,
    /// The homestead, copied from the assets at the start. Standing trees set
    /// their trunk's cell to the solid kind `trunk` (A101).
    pub map: Map,
    pub ids: Ids,
    pub player: Player,
    /// The standing trees, in the order they came, each owning one cell of the
    /// hidden tree grid.
    pub trees: Vec<Tree>,
    /// The stumps of felled trees, in the order they fell.
    pub stumps: Vec<Stump>,
    /// The saplings planted and growing, in the order they were planted, each
    /// owning one cell of the tree grid as a tree does.
    pub planted: Vec<Sapling>,
    /// Saplings bought and not yet planted, in the logger's hands.
    pub saplings: u32,
    /// Saplings put back in the warehouse (D73), which offer no planting.
    #[serde(default)]
    pub saplings_kept: u32,
    /// Acorns and maple saplings bought at the farm and not yet planted, in
    /// the logger's hands (D87).
    #[serde(default)]
    pub acorns: u32,
    #[serde(default)]
    pub maples: u32,
    /// The farm's acorns and maple saplings bought this week (D87).
    #[serde(default)]
    pub seeds: shop::Seeds,
    /// The goods the general store has bought this week (D98).
    #[serde(default)]
    pub sales: workshop::Sales,
    /// The felled trunks and the pieces bucked from them, lying on the ground:
    /// in the order the trees fell, each trunk's pieces in order along it.
    pub trunks: Vec<Trunk>,
    /// Cut mode, while it is open.
    pub cut: Option<Cut>,
    /// Steps `a` has been held at a piece, until it is let go as a tap or held
    /// long enough to lift.
    pub press: Option<u32>,
    /// The piece the logger carries, if any.
    pub carry: Option<Piece>,
    /// The goods in the logger's arms, if any (D59): never with a piece.
    #[serde(default)]
    pub arms: Option<Armful>,
    /// The pieces in the warehouse's stock, in the order they came.
    pub stock: Vec<Piece>,
    /// The orders on the board, a row each.
    pub orders: Vec<Order>,
    /// The species that have reached stock, which orders may ask for beyond
    /// pine (D47), in the order they came.
    pub known: Vec<Species>,
    /// Dollars, from orders and scrap.
    pub money: u32,
    /// What has been bought at the shop, in the order it was.
    pub bought: Vec<Item>,
    /// The goods the workshop made, on the warehouse's shelf (D53, D59), in
    /// the order they were made.
    #[serde(default)]
    pub goods: Vec<Good>,
    /// The garden's goods bought (D90), kept in the warehouse apart from the
    /// shelf, with no limit.
    #[serde(default)]
    pub garden: Vec<Good>,
    /// The grass mown (D91).
    #[serde(default)]
    pub lawn: lawn::Lawn,
    /// The mowers owned (D91).
    #[serde(default)]
    pub mowers: mower::Mowers,
    /// The townsfolk's asks taken and done (D55).
    #[serde(default)]
    pub quests: quests::Quests,
    /// The town's projects taken, brought toward and standing (D88).
    #[serde(default)]
    pub projects: projects::Projects,
    /// The goods set down on the homestead, and the logger sitting on one
    /// (D70).
    #[serde(default)]
    pub yard: decor::Yard,
    /// The warehouse's menu, while it is open.
    pub menu: Option<Menu>,
    /// The map screen, while it is open (D52); the world stands still.
    #[serde(default)]
    pub overview: Option<Overview>,
    /// The music as it plays (D113).
    #[serde(default)]
    pub music: music::Music,
    /// The buildings bought whose lots are roped off, waiting to be clear
    /// (D100), in the order they were bought.
    #[serde(default)]
    pub roped: Vec<Item>,
    /// The tips seen and the line shown above the hint bar (D89).
    #[serde(default)]
    pub tips: tips::Tips,
    /// The ending while it plays (D115).
    pub ending: Option<ending::Ending>,
    /// The progress through the lessons (D95), the engine's (its A150).
    #[serde(default)]
    pub lessons: Lessons,
    /// The cow and its sled, once bought.
    pub cow: Option<Cow>,
    /// The small truck, once bought (D39).
    pub truck: Option<Truck>,
    /// The truck's small trailer, once bought, while the truck is at home
    /// (D67); in town it stands behind the truck on the street.
    #[serde(default)]
    pub truck_trailer: Option<TruckTrailer>,
    /// The barn, once bought: a site till the next morning (D56).
    #[serde(default)]
    pub barn: Option<Barn>,
    /// The tractor, once bought (D56).
    #[serde(default)]
    pub tractor: Option<Tractor>,
    /// The trailer, while it is hitched to the tractor (D58); unhitched, it is
    /// in the barn, empty.
    #[serde(default)]
    pub trailer: Option<Trailer>,
    /// The jinker, while it is hitched to the tractor (D87); unhitched, it is
    /// in the barn, empty.
    #[serde(default)]
    pub jinker: Option<Jinker>,
    /// The saw shed, once bought, and the giant in its cradle (D87).
    #[serde(default)]
    pub shed: Option<Shed>,
    /// The rail station, once bought, and the logs on its car (D66).
    #[serde(default)]
    pub station: Option<Station>,
    /// The mill, once bought, and the logs it sends down the river (D77).
    #[serde(default)]
    pub mill: Option<Mill>,
    /// The cabin on the far bank: the logs brought, whether it is whole, and
    /// the bed last slept in (D79).
    #[serde(default)]
    pub cabin: Cabin,
    /// The old kiln at the cabin and the big one at home, and their charcoal
    /// (D86).
    #[serde(default)]
    pub kilns: Kilns,
    /// The book (D101): the animals watched and the fish caught.
    #[serde(default)]
    pub book: book::Book,
    /// The line cast, while the logger fishes (D101).
    #[serde(default)]
    pub fishing: Option<fishing::Cast>,
    /// The binoculars, while `b` is held (D101).
    #[serde(default)]
    pub glass: Option<glass::Glass>,
    /// The rail line: the schedule, the train out on it, and its smoke.
    pub rail: Rail,
    /// The day's count, the step of the day, and sleep.
    pub clock: Clock,
    /// The forest's animals, wandering the grass (D36).
    pub wildlife: Wildlife,
    /// The warehouse's spawn: the bottom-left cell of its footprint.
    pub warehouse: Cell,
    /// The town off the west edge, and whether the logger is there (D46).
    pub town: Town,
    /// The box round the ford's cells, which the truck cannot enter (D47).
    pub ford: Option<Rect>,
    /// What is seen for a moment and gone: trees coming down, chips, dust and
    /// tracks (D112). A look alone, which no rule reads and no save keeps.
    #[serde(default)]
    pub fx: fx::Fx,
    /// The top-left of the view in the world, in whole pixels.
    pub camera: Vec2,
    /// The input of the last step, for the buttons newly pressed.
    pub prev_input: Input,
}

impl World {
    /// The bottom-left corner of the warehouse's footprint, where its sprite's
    /// origin goes.
    pub fn warehouse_base(&self) -> Vec2 {
        let cell = self.map.cell_rect(self.warehouse);
        vec2(cell.x, cell.bottom())
    }

    /// The map's area in the world.
    pub fn map_rect(&self) -> Rect {
        map_rect(&self.map)
    }
}

/// A map's area in the world.
pub fn map_rect(map: &Map) -> Rect {
    let (x, y) = map.at();
    let (w, h) = map.cell_size();
    Rect::new(
        x as f32,
        y as f32,
        (map.width() * w) as f32,
        (map.height() * h) as f32,
    )
}

impl Game for World {
    const NAME: &'static str = "logger";
    const TITLE: &'static str = "Logger";
    const MENU: MenuLook = esc_menu::LOOK;
    const ICON: Option<&'static [u8]> = Some(include_bytes!("../icon.png"));

    /// Every file in `assets/`, by its path from that folder, embedded with
    /// `include_bytes!`. A test fails on a file there that this list leaves out.
    const ASSETS: &'static [AssetFile<'static>] = &[
        AssetFile {
            name: "palette.txt",
            bytes: include_bytes!("../assets/palette.txt"),
        },
        AssetFile {
            name: "logger.sprites",
            bytes: include_bytes!("../assets/logger.sprites"),
        },
        AssetFile {
            name: "world.sprites",
            bytes: include_bytes!("../assets/world.sprites"),
        },
        AssetFile {
            name: "seasons.sprites",
            bytes: include_bytes!("../assets/seasons.sprites"),
        },
        AssetFile {
            name: "winter.sprites",
            bytes: include_bytes!("../assets/winter.sprites"),
        },
        AssetFile {
            name: "work.sprites",
            bytes: include_bytes!("../assets/work.sprites"),
        },
        AssetFile {
            name: "snow.sprites",
            bytes: include_bytes!("../assets/snow.sprites"),
        },
        AssetFile {
            name: "nature.sprites",
            bytes: include_bytes!("../assets/nature.sprites"),
        },
        AssetFile {
            name: "props.sprites",
            bytes: include_bytes!("../assets/props.sprites"),
        },
        AssetFile {
            name: "clouds.sprites",
            bytes: include_bytes!("../assets/clouds.sprites"),
        },
        AssetFile {
            name: "turns.sprites",
            bytes: include_bytes!("../assets/turns.sprites"),
        },
        AssetFile {
            name: "faces.sprites",
            bytes: include_bytes!("../assets/faces.sprites"),
        },
        AssetFile {
            name: "icons.sprites",
            bytes: include_bytes!("../assets/icons.sprites"),
        },
        AssetFile {
            name: "falling.sprites",
            bytes: include_bytes!("../assets/falling.sprites"),
        },
        AssetFile {
            name: "giants.sprites",
            bytes: include_bytes!("../assets/giants.sprites"),
        },
        AssetFile {
            name: "cow.sprites",
            bytes: include_bytes!("../assets/cow.sprites"),
        },
        AssetFile {
            name: "train.sprites",
            bytes: include_bytes!("../assets/train.sprites"),
        },
        AssetFile {
            name: "truck.sprites",
            bytes: include_bytes!("../assets/truck.sprites"),
        },
        AssetFile {
            name: "tractor.sprites",
            bytes: include_bytes!("../assets/tractor.sprites"),
        },
        AssetFile {
            name: "shed.sprites",
            bytes: include_bytes!("../assets/shed.sprites"),
        },
        AssetFile {
            name: "stage.sprites",
            bytes: include_bytes!("../assets/stage.sprites"),
        },
        AssetFile {
            name: "animals.sprites",
            bytes: include_bytes!("../assets/animals.sprites"),
        },
        AssetFile {
            name: "book.sprites",
            bytes: include_bytes!("../assets/book.sprites"),
        },
        AssetFile {
            name: "homestead.map",
            bytes: include_bytes!("../assets/homestead.map"),
        },
        AssetFile {
            name: "town.map",
            bytes: include_bytes!("../assets/town.map"),
        },
        AssetFile {
            name: "town.sprites",
            bytes: include_bytes!("../assets/town.sprites"),
        },
        AssetFile {
            name: "decor.sprites",
            bytes: include_bytes!("../assets/decor.sprites"),
        },
        AssetFile {
            name: "garden.sprites",
            bytes: include_bytes!("../assets/garden.sprites"),
        },
        AssetFile {
            name: "mower.sprites",
            bytes: include_bytes!("../assets/mower.sprites"),
        },
        AssetFile {
            name: "folk.sprites",
            bytes: include_bytes!("../assets/folk.sprites"),
        },
        AssetFile {
            name: "sounds.toml",
            bytes: include_bytes!("../assets/sounds.toml"),
        },
        AssetFile {
            name: "moo_1.wav",
            bytes: include_bytes!("../assets/moo_1.wav"),
        },
        AssetFile {
            name: "moo_2.wav",
            bytes: include_bytes!("../assets/moo_2.wav"),
        },
        AssetFile {
            name: "moo_3.wav",
            bytes: include_bytes!("../assets/moo_3.wav"),
        },
        AssetFile {
            name: "bird_alarm_1.wav",
            bytes: include_bytes!("../assets/bird_alarm_1.wav"),
        },
        AssetFile {
            name: "bird_alarm_2.wav",
            bytes: include_bytes!("../assets/bird_alarm_2.wav"),
        },
        AssetFile {
            name: "bird_alarm_3.wav",
            bytes: include_bytes!("../assets/bird_alarm_3.wav"),
        },
        AssetFile {
            name: "bird_song_1.wav",
            bytes: include_bytes!("../assets/bird_song_1.wav"),
        },
        AssetFile {
            name: "bird_song_2.wav",
            bytes: include_bytes!("../assets/bird_song_2.wav"),
        },
        AssetFile {
            name: "bird_song_3.wav",
            bytes: include_bytes!("../assets/bird_song_3.wav"),
        },
        AssetFile {
            name: "bird_song_4.wav",
            bytes: include_bytes!("../assets/bird_song_4.wav"),
        },
        AssetFile {
            name: "fox_bark_1.wav",
            bytes: include_bytes!("../assets/fox_bark_1.wav"),
        },
        AssetFile {
            name: "fox_bark_2.wav",
            bytes: include_bytes!("../assets/fox_bark_2.wav"),
        },
        AssetFile {
            name: "owl_hoot_1.wav",
            bytes: include_bytes!("../assets/owl_hoot_1.wav"),
        },
        AssetFile {
            name: "owl_hoot_2.wav",
            bytes: include_bytes!("../assets/owl_hoot_2.wav"),
        },
        AssetFile {
            name: "music_winter.wav",
            bytes: include_bytes!("../assets/music_winter.wav"),
        },
        AssetFile {
            name: "music_spring.wav",
            bytes: include_bytes!("../assets/music_spring.wav"),
        },
        AssetFile {
            name: "music_summer.wav",
            bytes: include_bytes!("../assets/music_summer.wav"),
        },
        AssetFile {
            name: "music_fall.wav",
            bytes: include_bytes!("../assets/music_fall.wav"),
        },
        AssetFile {
            name: "music_night.wav",
            bytes: include_bytes!("../assets/music_night.wav"),
        },
        AssetFile {
            name: "music_town.wav",
            bytes: include_bytes!("../assets/music_town.wav"),
        },
    ];

    type Tuning = Tuning;
    type Event = Event;
    type Frame = DrawList;

    fn new(seed: u64, tuning: Tuning) -> Self {
        let map = Map::load::<World>(MAP);
        let mut ids = Ids::new();
        let trees = trees::from_map(&map, &mut ids);
        let start = map.spawns_of("start").next().expect("homestead.map has a start");
        let warehouse = (map.spawns_of("warehouse").next())
            .expect("homestead.map has a warehouse");
        let player = Player::on_cell(&map, start);
        let rail = Rail::new(&tuning.rail);
        let ford = river::ford(&map);
        let mut world = World {
            rng: Rng::new(seed),
            camera: camera::follow(player.feet(), &map),
            tuning,
            map,
            ids,
            player,
            trees,
            stumps: Vec::new(),
            planted: Vec::new(),
            saplings: 0,
            saplings_kept: 0,
            acorns: 0,
            maples: 0,
            seeds: shop::Seeds::default(),
            sales: workshop::Sales::default(),
            trunks: Vec::new(),
            cut: None,
            press: None,
            carry: None,
            arms: None,
            stock: Vec::new(),
            orders: Vec::new(),
            known: Vec::new(),
            money: 0,
            bought: Vec::new(),
            goods: Vec::new(),
            garden: Vec::new(),
            lawn: lawn::Lawn::default(),
            mowers: mower::Mowers::default(),
            quests: quests::Quests::default(),
            projects: projects::Projects::default(),
            yard: decor::Yard::default(),
            menu: None,
            overview: None,
            music: music::Music::default(),
            roped: Vec::new(),
            tips: tips::Tips::default(),
            ending: None,
            lessons: Lessons::default(),
            cow: None,
            truck: None,
            truck_trailer: None,
            barn: None,
            tractor: None,
            trailer: None,
            jinker: None,
            shed: None,
            station: None,
            mill: None,
            cabin: Cabin::default(),
            kilns: Kilns::default(),
            book: book::Book::default(),
            fishing: None,
            glass: None,
            rail,
            clock: Clock::new(),
            wildlife: Wildlife::new(seed),
            warehouse,
            town: Town::new(),
            ford,
            fx: fx::Fx::default(),
            prev_input: Input::NONE,
        };
        giants::stand(&mut world, None);
        cabin::stand(&mut world);
        kiln::stand(&mut world);
        let start = world.tuning.start.clone();
        scenarios::build(&mut world, &start);
        workshop::raise(&mut world);
        kiln::raise(&mut world);
        cow::arrive(&mut world);
        truck::arrive(&mut world);
        truck_trailer::step(&mut world);
        tractor::arrive(&mut world);
        mower::arrive(&mut world);
        orders::top_up(&mut world);
        world.camera = camera::follow(world.player.feet(), town::map(&world));
        town::reshape(&mut world);
        world.town.folk = folk::settle(&world, world.clock.tick);
        world.town.day = world.clock.day;
        animals::populate(&mut world);
        // The west road's end open (D103), after the animals are placed so
        // they start where they always have.
        town::clear_west_road(&mut world);
        world
    }

    fn step(&mut self, input: &Input, events: &mut Vec<Event>) {
        // Asleep, the buttons do nothing; the last step's buttons are still the
        // ones held, so a button held through sleep is not pressed anew after it.
        let held = *input;
        let first = events.len();
        let asleep = clock::asleep(self);
        let input = if asleep { &Input::NONE } else { input };
        // The music plays on under the ending and the map screen (D113).
        music::step(self);
        // The ending stops the world while it plays (D115).
        if ending::step(self, input, events) {
            self.prev_input = held;
            return;
        }
        // The map screen stops the world while it is open (D52).
        if overview::step(self, input) {
            self.prev_input = held;
            return;
        }
        clock::step(self, events);
        trees::step(&mut self.trees);
        orders::top_up(self);
        // Through the trip's fade the buttons do nothing.
        let input = if town::step(self, input, events) { &Input::NONE } else { input };
        let in_town = town::here(self);
        let walked = self.player.walk;
        // The binoculars are up while `b` is held with nothing else for it
        // (D101).
        let glassing = glass::step(self, input);
        let busy = if self.menu.is_some() {
            menu::step(self, input, events);
            true
        } else if self.fishing.is_some() {
            fishing::step(self, input, events)
        } else if glassing {
            true
        } else if in_town && truck::driving(self) {
            errand::step(self, input, events);
            true
        } else if in_town {
            town::press(self, input, events) || fishing::press(self, input, events)
        } else if decor::seated(self) {
            decor::step_seated(self, input, events)
        } else if self.cut.is_some() && tractor::driving(self) {
            processor::step(self, input, events)
        } else if self.cut.is_some() {
            bucking::step(self, input, events)
        } else if truck::driving(self) {
            truck::drive(self, input, events);
            true
        } else if tractor::driving(self) {
            tractor::drive(self, input, events);
            true
        } else if mower::riding(self) {
            mower::drive(self, input, events);
            true
        } else if mower::pushing(self) {
            mower::step_push(self, input, events)
        } else if haul::hands_full(self) {
            haul::step_loaded(self, input, events);
            false
        } else {
            felling::step(self, input, events)
                || haul::step(self, input, events)
                || decor::press(self, input, events)
                || truck::press(self, input, events)
                || tractor::press(self, input, events)
                || mower::press(self, input, events)
                || trailer::press(self, input, events)
                || jinker::press(self, input, events)
                || cow::press(self, input, events)
                || kiln::press(self, input, events)
                || river::press(self, input, events)
                || station::press(self, input, events)
                || mill::press(self, input, events)
                || cabin::press(self, input, events)
                || menu::open(self, input)
                || decor::press_open(self, input)
                || fishing::press(self, input, events)
                || decor::press_flat(self, input)
                || planting::press(self, input, events)
        };
        if !truck::riding(self) {
            self.rail.held_back = false;
        }
        if !busy && in_town {
            let (before, fences) = (self.player.body, folk::fences(self));
            let heavy = haul::heavy(self);
            // Fall's wet ground slows the walk (D96).
            let walk = seasons::walk(self, &self.town.map);
            player::step(&mut self.player, &self.town.map, input, &walk, heavy);
            rail::gate(&mut self.player.body, before, &self.town.map, &fences);
        } else if !busy {
            // Pushing the mower walks at the loaded pace (D91).
            let heavy = haul::heavy(self) || mower::pushing(self);
            let (before, fences) = (self.player.body, rail::fences(self));
            // Shift held with the planter walks straight on (D73).
            let input = &planter::steer(self, input);
            let walk = seasons::walk(self, &self.map);
            player::step(&mut self.player, &self.map, input, &walk, heavy);
            self.rail.held_back = rail::gate(&mut self.player.body, before, &self.map, &fences);
        }
        mower::follow(self, input);
        cow::step(self, events);
        planter::step(self, events);
        trailer::step(self);
        jinker::step(self);
        truck_trailer::step(self);
        folk::step(self);
        // The line keeps to the clock, which stands still through sleep's fade.
        if !asleep {
            decor::step(self, events);
            // A lot roped off begins once it is clear (D100).
            roped::step(self, events);
            rail::step(self, events);
            mill::step(self, events);
            // The church's bell at dawn and dusk (D88, M18d).
            projects::step(self, events);
            let fresh = events[first..].to_vec();
            animals::step(self, &fresh, events);
            // What the logger watches goes in the book (D101).
            let fresh = events[first..].to_vec();
            book::step(self, &fresh, events);
        }
        // Footfalls, hooves, the tractor's engine and the wind (D106), and
        // the truck's engine opened up or let back (D111).
        truck::rev(self, input);
        ambient::step(self, input, walked, events);
        fx::step(self, &events[first..]);
        tips::step(self, &events[first..]);
        lessons::step(self);
        self.camera = camera::follow_past(self.player.feet() + glass::offset(self), town::map(self), glass::past(self));
        self.prev_input = held;
    }

    fn draw(&self, d: &mut DrawList) {
        draw::world(self, d);
    }

    fn draw_menu(&self, _seat: u32, menu: &MenuView, d: &mut DrawList) {
        esc_menu::draw(self, menu, d);
    }

    fn set_tuning(&mut self, tuning: Tuning) {
        self.tuning = tuning;
    }

    fn check_invariants(&self) -> Result<(), String> {
        player::check(&self.player, town::map(self))?;
        town::check(self)?;
        trees::check(&self.trees, &self.map)?;
        giants::check(&self.trees)?;
        trees::check_stumps(&self.stumps, &self.map)?;
        planting::check(self)?;
        decor::check(self)?;
        garden::check(self)?;
        lawn::check(self)?;
        mower::check(self)?;
        grinding::check(self)?;
        wood::check(&self.trunks, &self.map)?;
        tools::check(&self.tuning.tools)?;
        felling::check(self)?;
        bucking::check(self)?;
        haul::check(self)?;
        warehouse::check(self)?;
        orders::check(self)?;
        shop::check(self)?;
        workshop::check(self)?;
        quests::check(self)?;
        menu::check(self)?;
        overview::check(self)?;
        music::check(self)?;
        roped::check(self)?;
        tips::check(self)?;
        lessons::check(self)?;
        cow::check(self)?;
        truck::check(self)?;
        truck_trailer::check(self)?;
        barn::check(self)?;
        tractor::check(self)?;
        trailer::check(self)?;
        jinker::check(self)?;
        shed::check(self)?;
        rail::check(self)?;
        river::check(self)?;
        station::check(self)?;
        log_deck::check(self)?;
        mill::check(self)?;
        cabin::check(self)?;
        projects::check(self)?;
        kiln::check(self)?;
        boom::check(self)?;
        clock::check(self)?;
        seasons::check(self)?;
        fx::check(self)?;
        animals::check(self)?;
        book::check(self)?;
        fishing::check(self)?;
        glass::check(self)?;
        ending::check(self)?;
        camera::check(self.camera, town::map(self), glass::past(self) + ending::past(self))
    }

    fn sound(event: &Event) -> Option<&'static str> {
        sound::of(event)
    }

    /// Where an event's sound is (D38): an animal's call, the crossing's bell
    /// and the train's whistle; the rest are the logger's, in the middle.
    fn sound_at(event: &Event) -> Option<(f32, f32)> {
        sound::at(event)
    }

    /// The game hears from the middle of the view, where the logger is but at
    /// the map's edges.
    fn ear(&self, _seat: u32) -> Option<(f32, f32)> {
        let at = animals::ear(self);
        Some((at.x, at.y))
    }

    /// The sounds that last while the world says so (the engine's A113): a
    /// train going by rumbles from where it is (D109), the truck's engine purrs
    /// (D111), and a tune plays (D113).
    fn voices(&self, _seat: u32, voices: &mut Voices) {
        if let Some(rumble) = rail::rumble(self) {
            voices.play("train_rumble").level(rumble.level).pitch(rumble.pitch).at(rumble.at.x, rumble.at.y);
        }
        if let Some(engine) = truck::engine(self) {
            voices.play("truck_engine").level(engine.level).pitch(engine.pitch);
        }
        music::voice(self, voices);
    }

    fn saves(event: &Event) -> bool {
        save::saves(event)
    }

    /// The tunes, whose volume the shipped player's menu has a row for, `Music`
    /// under `Sound`, and keeps (the engine's A208, D113).
    const MUSIC: &'static [&'static str] = music::NAMES;

    /// The shipped player's Esc menu (the engine's A138) has `Resume`, `Sound`,
    /// `Music` and `Exit`, and no `Save` (D50): the game saves only at the morning sleep
    /// brings, since a load wakes at home on the saved morning and a save mid-day
    /// would give back the day's hours and lose what is in the logger's arms.
    const SAVE_ANYWHERE: bool = false;

    /// Shift reaches the game (the engine's A94): it works the tractor's rear
    /// attachment, as `a` its front's (D64).
    const KEYS: bool = true;

    /// A phone's controller has a Shift button above A (the engine's A156),
    /// since the tractor's rear and the planter's row need Shift and B is the
    /// way off the seat.
    const TOUCH_SHIFT: bool = true;

    /// Played on a phone with the engine's controller (its A152) and that
    /// Shift (D108), so the web build's page says it plays by touch.
    const TOUCH: Touch = Touch::Controller;

    /// Three save slots and the engine's title screen (its A147, D92).
    const SLOTS: u32 = 3;

    fn save(&self) -> Option<Save> {
        Some(Save::of(&save::kept(self)))
    }

    /// Each step of the lessons and each lesson finished (D95), so fuzz names
    /// the ones no run got to.
    fn goals(&self, goals: &mut Goals) {
        self.lessons.goals(lessons::LESSONS, goals);
    }

    /// What a player may earn, once and for good (D116).
    const ACHIEVEMENTS: &'static [Achievement] = achievements::ACHIEVEMENTS;

    fn achievements(&self, _seat: u32, earned: &mut Earned) {
        achievements::say(self, earned);
    }

    /// The launcher's time played leaves out the ending's pages, which wait
    /// for a press with nothing played (D122).
    fn in_play(&self, _seat: u32) -> bool {
        !ending::page_waits(self)
    }

    /// A slot's line on the title screen (D92): the day the save wakes to and
    /// the money.
    fn summary(&self) -> Option<String> {
        Some(format!("Day {}, ${}", self.clock.day, self.money))
    }

    fn load(seed: u64, tuning: Tuning, save: &Save) -> Result<Self, String> {
        save::load(seed, tuning, save)
    }
}
