//! The warehouse's menu (D5, D26), worked with the buttons alone. In the drop
//! zone with empty hands and nothing at hand, `a` opens it and the logger stands
//! still. It has five tabs, which left and right turn through: the orders
//! board, the stock by kind, scrap, the shop, and sleep (D29). Up and down
//! pick a row, and `a` acts on it: fills the order, takes a piece or goods out
//! of stock (D59), sells one piece of that kind as scrap, buys the item, or
//! sleeps till morning. `b` closes it. What `a` would do is `offer`, which the
//! hint bar names.
//!
//! The Stock tab lists the wood by kind and the workshop's goods on the shelf
//! (D59). `a` on a row takes one piece, or an armful of the goods, into the
//! logger's arms and shuts the menu; with the truck at the door it puts it on
//! the bed instead, and the menu stays open for more.
//!
//! At the wheel of the truck in the drop zone with nothing on it to unload,
//! `a` opens the same menu from the seat (D119, `open_at_wheel`): the Stock tab
//! alone, of the wood and the shelf's goods, `a` putting one on the truck and
//! the tabs' line counting its loads.
//!
//! A shopfront in town (D46) opens the same menu at its door, `town::press`,
//! with one tab, its shop, of what it sells, and its name for a title. The
//! general store's one tab (D53) is what it buys: the goods in the arms, and
//! on the bed of the truck at its door (D59), `a` selling one.
//!
//! The truck in town has a menu of its own (D59, `errand`), opened at its
//! bed: the Bed tab, a row a load, `a` taking it into the arms or unloading
//! it to the one who asked for it. It is driven by hand (D104), with no tab.
//!
//! Once the workshop is owned (D53) it has a menu of its own (D69), opened
//! with `a` in the zone at its bench as the warehouse's is at the door: its
//! Make tab, a row for each good, holding `a` on one working it
//! (`workshop::work`), its progress a bar on its row, its foot saying what it
//! takes and how full the shelf is; and its Shop tab, the offcut rack.
//!
//! On the shop's tab, the item picked is described at the panel's foot, under
//! a rule, in a line or two (`about`, D48), so the player knows what it does
//! before buying it.
//!
//! It is drawn in screen space, a panel of ink over the world, as rows of text
//! `rows` lays out, so a test reads the same rows the frame draws.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::bucking::meters_text;
use crate::hud::{HUD_TAG, KEY_COLOR, TEXT_COLOR};
use crate::projects::{self, Project};
use crate::quests::Quest;
use crate::{Event, Item, Store, World, clock, errand, felling, orders, quests, shed, shop, warehouse, workshop};

/// The id of the menu's draw commands under the `hud` tag; the hint bar's is 0.
pub const MENU_ID: u32 = 1;

/// The panel, the left edge of its text, and the columns of text across it.
pub const PANEL: Rect = Rect::new(16.0, 16.0, 288.0, 128.0);
pub const TEXT_LEFT: f32 = 24.0;
pub const COLUMNS: usize = 34;

/// The column of the Make tab's status, where the work's bar is drawn, and the
/// bar's width in glyphs and its height.
pub const STATUS_COL: usize = 22;
pub const BAR_GLYPHS: usize = 10;
pub const BAR_H: f32 = 4.0;

/// The column of an ask's status on the board: taken and how many of its
/// goods are in the pack, or ready (D55).
pub const ASK_STATUS_COL: usize = 28;

/// The tops of the title, the tabs, the rule under them and the first row, and
/// the height of a row.
pub const TITLE_Y: f32 = 22.0;
pub const TABS_Y: f32 = 34.0;
pub const RULE_Y: f32 = 45.0;
pub const ROWS_Y: f32 = 50.0;
pub const ROW_H: f32 = 10.0;

/// The most rows shown at once (D70): above the description's rule when the
/// tab has one, and down the panel when it has none. A tab with more scrolls
/// to keep the row picked in view, a `^` at the end of its first row shown
/// when there are more above and a `v` at the end of its last when there are
/// more below.
pub const ROWS_SHOWN: usize = 6;
pub const ROWS_SHOWN_BARE: usize = 9;

/// The rule over the item's description at the panel's foot, the top of its
/// first line, and the most lines it takes.
pub const ABOUT_RULE_Y: f32 = 117.0;
pub const ABOUT_Y: f32 = 122.0;
pub const ABOUT_LINES: usize = 2;

/// Text that is not the point of its row, and a price out of reach: the
/// palette's light stone and light red.
pub const DIM_COLOR: Color = Color::hex(0x9a9ba3);
pub const SHORT_COLOR: Color = Color::hex(0xd4594a);

/// The left edge of the picture at a row's head (D112), and the band behind the
/// row picked: a shade off the panel's ink.
const ICON_X: f32 = TEXT_LEFT + 5.0;
/// The left edge of the `>` before the row picked, clear of the picture.
const CARET_X: f32 = TEXT_LEFT - 4.0;
pub const BAND_COLOR: Color = Color::hex(0x2a2d42);

/// A tab of the menu.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Tab {
    Orders,
    /// What is kept, wood and goods, to take out (D59).
    Stock,
    /// The wood, to sell as scrap.
    Scrap,
    /// The workshop's goods (D53), in its own menu (D69).
    Make,
    Shop,
    Sleep,
    /// What the general store in town buys (D53).
    Sell,
    /// The townsfolk's asks on the notice board (D55).
    Asks,
    /// The truck's bed in town (D59).
    Bed,
    /// The saw shed's head saw (D87): a row for each cut of the giant in its
    /// cradle.
    Saw,
}

impl Tab {
    /// The warehouse's tabs from left to right.
    pub const ALL: [Tab; 5] = [Tab::Orders, Tab::Stock, Tab::Scrap, Tab::Shop, Tab::Sleep];

    /// The tab `way` to the right of this one among `tabs`, round the ends.
    pub fn turned(self, tabs: &[Tab], way: i32) -> Tab {
        let count = tabs.len().max(1) as i32;
        let index = tabs.iter().position(|&tab| tab == self).unwrap_or(0) as i32;
        tabs.get((index + way).rem_euclid(count) as usize).copied().unwrap_or(self)
    }
}

/// The tabs of the menu open, or of the warehouse's with none: its store's,
/// and the stock alone from the truck's seat (D119).
pub fn open_tabs(world: &World) -> Vec<Tab> {
    if at_wheel(world) {
        return vec![Tab::Stock];
    }
    store(world).tabs().to_vec()
}

/// The menu, while it is open.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Menu {
    pub tab: Tab,
    /// The row picked, from the top; 0 on a tab with none.
    pub row: u32,
    /// Whose menu it is: the warehouse's, or a shopfront's in town (D46).
    #[serde(default)]
    pub store: Store,
    /// Steps of work on the good picked on the Make tab (D53); 0 with none.
    #[serde(default)]
    pub work: u32,
}

/// The item on the shop's row picked, with the menu open there.
pub fn picked_item(world: &World) -> Option<Item> {
    let menu = world.menu.filter(|menu| menu.tab == Tab::Shop)?;
    shop::for_sale(world, menu.store).get(menu.row as usize).copied()
}

/// Whose menu is open, the warehouse's when none is.
pub fn store(world: &World) -> Store {
    world.menu.map_or(Store::Warehouse, |menu| menu.store)
}

/// Whether the menu open is the warehouse's worked from the truck's seat
/// (D119): its stock alone, to load the truck.
pub fn at_wheel(world: &World) -> bool {
    world.menu.is_some_and(|menu| menu.store == Store::Warehouse) && crate::truck::driving(world)
}

/// What `a` would do on the row picked.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Offer {
    /// Fill the order: the stock holds its count.
    Fill,
    /// The order is this many pieces short.
    Short(u32),
    /// Sell one piece of the kind as scrap, for this much.
    Sell(u32),
    /// Buy the item.
    Buy,
    /// The item costs this much more than the money there is.
    Poor(u32),
    /// The barn wants this many more pieces of its timber in stock (D56).
    Timber(u32),
    /// The building is bought and its lot roped off until it is clear
    /// (D100).
    Roped,
    /// The item is owned already.
    Owned,
    /// Sleep till morning.
    Sleep,
    /// It is day: no sleep till dusk.
    NotTired,
    /// Hold to make the good picked (D53).
    Make,
    /// Hold to saw the cut picked off the giant in the cradle (D87).
    Saw,
    /// The stock has room for only this many of the cut's pieces (D87).
    RoomFor(u32),
    /// The beam rack is full (D87).
    RackFull,
    /// The farm's shelf of it is empty this week, full again on this day
    /// (D87).
    SoldOut(u32),
    /// The shelf holds all it can.
    ShelfFull,
    /// Take what is kept on the row into the arms (D59).
    TakeOut,
    /// Put the saplings in hand back into the warehouse (D73).
    PutBack,
    /// Put what is kept on the row on the truck's bed at the door (D59).
    LoadBed,
    /// Put the log picked, too heavy to lift, in the jaws of the tractor's
    /// grapple at the door (D75).
    LoadGrapple,
    /// Put it on the trailer at the door (D75).
    LoadTrailer,
    /// Put it on the sled of the cow led (D75).
    LoadSled,
    /// Set it out on the ground outside the door (D75).
    SetOut,
    /// It is too heavy to lift and there is no room outside for it (D75).
    NoRoom,
    /// The piece weighs this much, too heavy to lift (D59).
    TooHeavy(u32),
    /// The truck's bed is full (D59).
    BedFull,
    /// Unload the load picked to the one who asked for it (D59).
    Deliver,
    /// The load picked is for someone who lives at this stop, too heavy to
    /// carry to them: it is unloaded there.
    UnloadAt(errand::Stop),
    /// Take the ask picked from the board (D55).
    Take,
    /// The ask picked is taken: hand its goods to its giver.
    Taken,
    /// As many asks are taken as can be.
    TooMany,
    /// Another project of the town is taken: one at a time (D88).
    OneProject,
    /// The tab has no rows.
    Nothing,
}

/// How many rows `tab` has.
pub fn row_count(world: &World, tab: Tab) -> u32 {
    match tab {
        Tab::Orders => world.orders.len() as u32,
        Tab::Stock => warehouse::stored(world).len() as u32,
        Tab::Scrap => orders::kinds(&world.stock).len() as u32,
        Tab::Shop => shop::for_sale(world, store(world)).len() as u32,
        Tab::Sleep => 1,
        Tab::Make => workshop::on_offer(world).len() as u32,
        Tab::Sell => workshop::kinds(&workshop::sellable(world)).len() as u32,
        Tab::Asks => notices(world).len() as u32,
        Tab::Bed => errand::loads(world).len() as u32,
        Tab::Saw => shed::cuts(world).len() as u32,
    }
}

/// What `a` would do now, with the menu open; `Nothing` with it shut.
pub fn offer(world: &World) -> Offer {
    let Some(menu) = world.menu else { return Offer::Nothing };
    let row = menu.row as usize;
    match menu.tab {
        Tab::Orders => match world.orders.get(row) {
            Some(order) => match order.count - order.have(&world.stock) {
                0 => Offer::Fill,
                short => Offer::Short(short),
            },
            None => Offer::Nothing,
        },
        Tab::Stock => match warehouse::stored(world).get(row) {
            Some(&(warehouse::Stored::SaplingsInHand, _)) => Offer::PutBack,
            Some(&(warehouse::Stored::SaplingsKept, _)) => Offer::TakeOut,
            Some(&(what, _)) => match warehouse::out_to(world, what) {
                Ok(warehouse::Out::Arms) => Offer::TakeOut,
                Ok(warehouse::Out::Truck) => Offer::LoadBed,
                Ok(warehouse::Out::Grapple) => Offer::LoadGrapple,
                Ok(warehouse::Out::Trailer) => Offer::LoadTrailer,
                Ok(warehouse::Out::Sled) => Offer::LoadSled,
                Ok(warehouse::Out::Ground(_)) => Offer::SetOut,
                Err(warehouse::TakeRefusal::TooHeavy(kg)) => Offer::TooHeavy(kg),
                Err(warehouse::TakeRefusal::BedFull) => Offer::BedFull,
                Err(warehouse::TakeRefusal::NoRoom) => Offer::NoRoom,
            },
            None => Offer::Nothing,
        },
        Tab::Scrap => match orders::kinds(&world.stock).get(row) {
            Some(&(species, half_meters, _)) => Offer::Sell(world.tuning.orders.scrap(species, half_meters)),
            None => Offer::Nothing,
        },
        Tab::Shop => match shop::for_sale(world, menu.store).get(row) {
            Some(&item) if shop::owned(world, item) => Offer::Owned,
            Some(&item) if crate::roped::waiting(world, item) => Offer::Roped,
            Some(&item) if shop::left(world, item) == Some(0) => {
                Offer::SoldOut(shop::shelf(world, item).map_or(0, |(shelf, _)| shelf.refill))
            }
            Some(&item) => match item.price(&world.tuning.shop).saturating_sub(world.money) {
                0 if item == Item::Barn && crate::barn::short(world) > 0 => Offer::Timber(crate::barn::short(world)),
                0 if item == Item::Shed && shed::short(world) > 0 => Offer::Timber(shed::short(world)),
                0 => Offer::Buy,
                short => Offer::Poor(short),
            },
            None => Offer::Nothing,
        },
        Tab::Sleep if clock::can_sleep(world) => Offer::Sleep,
        Tab::Sleep => Offer::NotTired,
        Tab::Make => match workshop::on_offer(world).get(row) {
            Some(&good) => match workshop::refusal(world, good) {
                None => Offer::Make,
                Some(workshop::Refusal::ShelfFull) => Offer::ShelfFull,
                Some(workshop::Refusal::Short(short)) => Offer::Short(short),
            },
            None => Offer::Nothing,
        },
        Tab::Sell => match workshop::kinds(&workshop::sellable(world)).get(row) {
            Some(&(good, _)) if workshop::left_to_sell(world, good) == Some(0) => {
                Offer::SoldOut(workshop::sold(world, good).refill)
            }
            Some(&(good, _)) => Offer::Sell(workshop::price(world, good)),
            None => Offer::Nothing,
        },
        Tab::Asks => match notices(world).get(row) {
            Some(&Notice::Quest(quest)) if quests::taken(world, quest) => Offer::Taken,
            Some(Notice::Quest(_)) if world.quests.taken.len() >= quests::MAX_TAKEN => Offer::TooMany,
            Some(&Notice::Project(project)) if projects::taken(world, project) => Offer::Taken,
            Some(Notice::Project(_)) if world.projects.taken.is_some() => Offer::OneProject,
            Some(_) => Offer::Take,
            None => Offer::Nothing,
        },
        Tab::Bed => match errand::bed_offer(world, row) {
            Some(errand::BedOffer::Deliver(_)) => Offer::Deliver,
            Some(errand::BedOffer::Take) => Offer::TakeOut,
            Some(errand::BedOffer::TooHeavy(kg)) => Offer::TooHeavy(kg),
            Some(errand::BedOffer::Fee(_, short)) => Offer::Poor(short),
            Some(errand::BedOffer::Elsewhere(quest)) => Offer::UnloadAt(errand::home_stop(quest.giver())),
            Some(errand::BedOffer::Site) => Offer::Deliver,
            Some(errand::BedOffer::FeeShort(short)) => Offer::Poor(short),
            Some(errand::BedOffer::ToSite) => {
                Offer::UnloadAt(world.projects.taken.map_or(errand::Stop::Stage, |project| project.stop()))
            }
            None => Offer::Nothing,
        },
        Tab::Saw => match shed::cuts(world).get(row) {
            Some(&cut) => match shed::refusal(world, cut) {
                None => Offer::Saw,
                Some(shed::Refusal::Room { room }) => Offer::RoomFor(room),
                Some(shed::Refusal::RackFull) => Offer::RackFull,
            },
            None => Offer::Nothing,
        },
    }
}

/// Whether a fresh press of `a` would open a menu, and whose: the warehouse's
/// in the drop zone, the workshop's in the zone at its bench (D69).
pub fn at_hand(world: &World) -> Option<Store> {
    if !can_open(world) {
        return None;
    }
    if warehouse::in_zone(world) {
        Some(Store::Warehouse)
    } else if workshop::in_zone(world) {
        Some(Store::Workshop)
    } else {
        shed::in_zone(world).then_some(Store::Shed)
    }
}

/// Whether a fresh press of `a` would open a menu: in the drop zone or the
/// zone at the workshop's bench, with empty hands, no tree in reach, no piece
/// at hand, and no cow to lead or sled to unload first.
pub fn can_open(world: &World) -> bool {
    world.menu.is_none()
        && !crate::town::here(world)
        && !crate::haul::hands_full(world)
        && world.cut.is_none()
        && world.press.is_none()
        && world.player.chop.is_none()
        && (warehouse::in_zone(world) || workshop::in_zone(world) || shed::in_zone(world))
        && felling::target(&world.player, &world.map, &world.trees).is_none()
        && crate::haul::piece_at_hand(world).is_none()
        && crate::decor::first(world).is_none()
        && !crate::truck::riding(world)
        && !crate::truck::can_board(world)
        && !crate::tractor::can_board(world)
        && crate::cow::offer(world).is_none()
}

/// Opens the menu on a fresh press of `a` where it can open, after felling and
/// lifting have had the press. Returns whether it opened.
pub fn open(world: &mut World, input: &Input) -> bool {
    if !input.newly_pressed(&world.prev_input).a {
        return false;
    }
    let Some(store) = at_hand(world) else { return false };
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

/// Opens the warehouse's menu at its stock from the truck's seat (D119);
/// `truck::drive` calls it on a fresh `a` where `truck::opens_stock`. Until
/// the truck next moves, `a` opens it again.
pub fn open_at_wheel(world: &mut World) {
    let Some(truck) = world.truck.as_mut() else { return };
    truck.loading = true;
    world.menu = Some(Menu {
        tab: Tab::Stock,
        row: 0,
        store: Store::Warehouse,
        work: 0,
    });
    world.player.walk = 0;
    world.player.idle = 0;
    world.rail.held_back = false;
}

/// One step with the menu open: `b` closes it, left and right turn the tabs of
/// a menu that has more than one, up and down pick a row, and `a` acts on it.
/// Each on a fresh press, but on the Make tab, where `a` held works the good
/// picked (D53), and a new tab or row loses the work. The logger stands still
/// throughout.
pub fn step(world: &mut World, input: &Input, events: &mut Vec<Event>) {
    let Some(mut menu) = world.menu else { return };
    let pressed = input.newly_pressed(&world.prev_input);
    world.player.idle = world.player.idle.saturating_add(1);
    if pressed.b {
        world.menu = None;
        return;
    }
    let (tab, row) = (menu.tab, menu.row);
    let turn = i32::from(pressed.right) - i32::from(pressed.left);
    let tabs = open_tabs(world);
    if turn != 0 && tabs.len() > 1 {
        menu.tab = menu.tab.turned(&tabs, turn);
        menu.row = 0;
    }
    // Up from the top row goes to the bottom, and down from the bottom to the
    // top.
    let count = row_count(world, menu.tab);
    if pressed.up && count > 0 {
        menu.row = if menu.row == 0 { count - 1 } else { menu.row - 1 };
    }
    if pressed.down && count > 0 {
        menu.row = if menu.row + 1 >= count { 0 } else { menu.row + 1 };
    }
    menu.row = menu.row.min(count.saturating_sub(1));
    if (menu.tab, menu.row) != (tab, row) {
        menu.work = 0;
    }
    if menu.tab == Tab::Make {
        workshop::work(world, &mut menu, input.a, pressed.a, events);
    } else if menu.tab == Tab::Saw {
        shed::work(world, &mut menu, input.a, pressed.a, events);
        menu.row = menu.row.min(row_count(world, menu.tab).saturating_sub(1));
    } else if pressed.a {
        let row = menu.row as usize;
        match menu.tab {
            Tab::Orders => {
                orders::fill(world, row, events);
            }
            Tab::Stock => {
                if let Some(&(what, _)) = warehouse::stored(world).get(row)
                    && warehouse::take(world, what, events)
                {
                    world.menu = None;
                    return;
                }
            }
            Tab::Scrap => {
                if let Some(&(species, half_meters, _)) = orders::kinds(&world.stock).get(row) {
                    orders::sell_scrap(world, species, half_meters, events);
                }
            }
            Tab::Shop => {
                if let Some(&item) = shop::for_sale(world, menu.store).get(row) {
                    shop::buy(world, item, events);
                }
            }
            Tab::Sleep => {
                // Asleep, the menu is shut.
                if clock::sleep(world, events) {
                    // Home is the bed again (D79).
                    world.cabin.bed = crate::cabin::Bed::Home;
                    return;
                }
            }
            Tab::Sell => {
                if let Some(&(good, _)) = workshop::kinds(&workshop::sellable(world)).get(row) {
                    workshop::sell(world, good, events);
                }
            }
            Tab::Bed => {
                if errand::bed_act(world, row, events) {
                    return;
                }
            }
            Tab::Asks => match notices(world).get(row) {
                Some(&Notice::Quest(quest)) => {
                    quests::take(world, quest, events);
                }
                Some(&Notice::Project(project)) => {
                    projects::take(world, project, events);
                }
                None => {}
            },
            Tab::Make | Tab::Saw => {}
        }
        menu.row = menu.row.min(row_count(world, menu.tab).saturating_sub(1));
    }
    world.menu = Some(menu);
}

/// A row of the Asks tab: an ask of one of the townsfolk (D55), or, after
/// them, a project of the town (D88).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Notice {
    Quest(Quest),
    Project(Project),
}

/// The Asks tab's rows: the asks on the board, then the town's projects.
pub fn notices(world: &World) -> Vec<Notice> {
    let asks = quests::board(world).into_iter().map(Notice::Quest);
    asks.chain(projects::board(world).into_iter().map(Notice::Project)).collect()
}

/// A project's row on the Asks tab: the town, what it is, its pay, and how
/// much of it is brought, once taken.
fn project_row(world: &World, project: Project) -> Vec<Part> {
    let pay = project.pay(&world.tuning.projects);
    let mut row = vec![
        part(2, "Town", TEXT_COLOR),
        part(8, project.name(), TEXT_COLOR),
        part(22, format!("${pay}"), TEXT_COLOR),
    ];
    if projects::taken(world, project) {
        let total = projects::total(project);
        let brought = total - projects::left(world);
        row.push(part(ASK_STATUS_COL, format!("{brought}/{total}"), DIM_COLOR));
    }
    row
}

/// A run of text in a row: the column it starts at, and its color.
#[derive(Clone, Debug, PartialEq)]
pub struct Part {
    pub col: usize,
    pub text: String,
    pub color: Color,
}

fn part(col: usize, text: impl Into<String>, color: Color) -> Part {
    Part {
        col,
        text: text.into(),
        color,
    }
}

/// The rows of `tab`, each a few runs of text, without the mark on the row
/// picked. A tab with nothing in it has one row saying so.
pub fn rows(world: &World, tab: Tab) -> Vec<Vec<Part>> {
    let rows: Vec<Vec<Part>> = match tab {
        Tab::Orders => (world.orders.iter())
            .map(|order| {
                let have = order.have(&world.stock);
                let wood = format!(
                    "{} {} {} m",
                    order.count,
                    order.species.name(),
                    meters_text(order.half_meters)
                );
                let ready = if have >= order.count { KEY_COLOR } else { DIM_COLOR };
                vec![
                    part(2, wood, TEXT_COLOR),
                    part(17, format!("${}", order.pay), TEXT_COLOR),
                    part(23, format!("have {have}/{}", order.count), ready),
                ]
            })
            .collect(),
        Tab::Stock => (warehouse::stored(world).into_iter())
            .map(|(what, count)| match what {
                warehouse::Stored::Wood(species, half_meters) => {
                    let wood = format!("{count} {} {} m", species.name(), meters_text(half_meters));
                    let kg = world.tuning.haul.kg(species, half_meters);
                    let mut row = vec![part(2, wood, TEXT_COLOR), part(16, format!("{kg} kg"), DIM_COLOR)];
                    if orders::wanted(&world.orders, species, half_meters) {
                        row.push(part(26, "wanted", KEY_COLOR));
                    }
                    row
                }
                warehouse::Stored::Goods(good) | warehouse::Stored::Garden(good) => {
                    let armful = format!("{} at a time", good.armful());
                    vec![part(2, format!("{count} {}", good.name()), TEXT_COLOR), part(16, armful, DIM_COLOR)]
                }
                warehouse::Stored::SaplingsKept => {
                    vec![part(2, format!("{count} saplings"), TEXT_COLOR), part(16, "kept", DIM_COLOR)]
                }
                warehouse::Stored::SaplingsInHand => {
                    vec![part(2, format!("{count} saplings"), TEXT_COLOR), part(16, "in hand", DIM_COLOR)]
                }
            })
            .collect(),
        Tab::Scrap => (orders::kinds(&world.stock).into_iter())
            .map(|(species, half_meters, count)| {
                let wood = format!("{count} {} {} m", species.name(), meters_text(half_meters));
                let scrap = world.tuning.orders.scrap(species, half_meters);
                let mut row = vec![
                    part(2, wood, TEXT_COLOR),
                    part(16, format!("${scrap} each"), TEXT_COLOR),
                ];
                if orders::wanted(&world.orders, species, half_meters) {
                    row.push(part(26, "wanted", KEY_COLOR));
                }
                row
            })
            .collect(),
        Tab::Shop => (shop::for_sale(world, store(world)).into_iter())
            .map(|item| {
                let price = item.price(&world.tuning.shop);
                let cost = if shop::owned(world, item) {
                    part(24, "owned", DIM_COLOR)
                } else if crate::roped::waiting(world, item) {
                    part(24, "roped off", DIM_COLOR)
                } else if world.money >= price {
                    part(24, format!("${price}"), TEXT_COLOR)
                } else {
                    part(24, format!("${price}"), SHORT_COLOR)
                };
                let mut row = vec![part(2, item.name(&world.tuning.shop), TEXT_COLOR)];
                // A few a week (D87): how many are left on the shelf.
                if let Some(left) = shop::left(world, item) {
                    let color = if left > 0 { DIM_COLOR } else { SHORT_COLOR };
                    row.push(part(16, format!("{left} left"), color));
                }
                row.push(cost);
                row
            })
            .collect(),
        Tab::Sleep if clock::can_sleep(world) => vec![vec![part(2, "Sleep till morning", TEXT_COLOR)]],
        Tab::Sleep => vec![vec![part(2, "Sleep after dusk", DIM_COLOR)]],
        Tab::Make => (workshop::on_offer(world).into_iter())
            .map(|good| {
                let pay = good.recipe(&world.tuning.workshop).pay;
                let mut row = vec![part(2, good.name(), TEXT_COLOR), part(15, format!("${pay}"), TEXT_COLOR)];
                // The good under way shows its bar in place of its status.
                let working = workshop::picked(world) == Some(good) && workshop::progress(world).is_some();
                if !working {
                    row.push(match workshop::refusal(world, good) {
                        None => part(STATUS_COL, "ready", KEY_COLOR),
                        Some(workshop::Refusal::Short(short)) => part(STATUS_COL, format!("need {short}"), DIM_COLOR),
                        Some(workshop::Refusal::ShelfFull) => part(STATUS_COL, "shelf full", DIM_COLOR),
                    });
                }
                row
            })
            .collect(),
        Tab::Sell => (workshop::kinds(&workshop::sellable(world)).into_iter())
            .map(|(good, count)| {
                let pay = workshop::price(world, good);
                let mut row = vec![
                    part(2, format!("{count} {}", good.name()), TEXT_COLOR),
                    part(18, format!("${pay} each"), TEXT_COLOR),
                ];
                // The store buys a few of each a week (D98).
                row.extend(workshop::left_to_sell(world, good).map(|left| part(ASK_STATUS_COL, format!("{left} left"), DIM_COLOR)));
                row
            })
            .collect(),
        Tab::Asks => (notices(world).into_iter())
            .map(|notice| {
                let quest = match notice {
                    Notice::Quest(quest) => quest,
                    Notice::Project(project) => return project_row(world, project),
                };
                let mut row = vec![
                    part(2, quest.giver().name(), TEXT_COLOR),
                    part(8, quests::wanted(quest), TEXT_COLOR),
                    part(22, format!("${}", quest.pay()), TEXT_COLOR),
                ];
                // Taken, how much of it is handed over, or ready in the arms.
                if quests::ready(world, quest) {
                    row.push(part(ASK_STATUS_COL, "ready", KEY_COLOR));
                } else if quests::taken(world, quest) {
                    let given = format!("{}/{}", quests::given(world, quest), quest.wants().1);
                    row.push(part(ASK_STATUS_COL, given, DIM_COLOR));
                }
                row
            })
            .collect(),
        Tab::Bed => (errand::loads(world).into_iter())
            .map(|load| {
                let mut row = vec![part(2, errand::load_name(world, load), TEXT_COLOR)];
                // Whose it is, bright if it is unloaded to them here.
                if let Some(quest) = errand::asked_for(world, load) {
                    let color = if errand::delivers(world, load).is_some() { KEY_COLOR } else { DIM_COLOR };
                    row.push(part(20, format!("for {}", quest.giver().name()), color));
                } else if errand::site_wants(world, load) {
                    let color = if crate::projects::truck_at_lot(world) { KEY_COLOR } else { DIM_COLOR };
                    let short = world.projects.taken.map_or("stage", |project| project.short());
                    // "for the nursery" would run past the panel's edge.
                    let text = format!("for the {short}");
                    let text = if 20 + text.len() <= COLUMNS { text } else { format!("for {short}") };
                    row.push(part(20, text, color));
                }
                row
            })
            .collect(),
        Tab::Saw => (shed::cuts(world).into_iter())
            .map(|cut| {
                let mut row = match cut {
                    shed::Cut::Quarters { half_meters } => {
                        let wood = format!("{} oak {} m", shed::QUARTERS, meters_text(half_meters));
                        let mut row = vec![part(2, wood, TEXT_COLOR)];
                        if orders::wanted(&world.orders, crate::Species::Oak, half_meters) {
                            row.push(part(14, "wanted", KEY_COLOR));
                        }
                        row
                    }
                    shed::Cut::Ends => {
                        let wood = format!("Ends, {} oak {} m", shed::QUARTERS, meters_text(shed::END_HALF_METERS));
                        vec![part(2, wood, TEXT_COLOR)]
                    }
                    shed::Cut::Beam => {
                        let wood = format!("Beam, oak {} m", meters_text(shed::BEAM_HALF_METERS));
                        vec![part(2, wood, TEXT_COLOR)]
                    }
                };
                // The cut under way shows its bar in place of its status.
                let working = shed::picked(world) == Some(cut) && shed::progress(world).is_some();
                if !working {
                    row.push(match shed::refusal(world, cut) {
                        None => part(STATUS_COL, "ready", KEY_COLOR),
                        Some(shed::Refusal::Room { .. }) => part(STATUS_COL, "stock full", DIM_COLOR),
                        Some(shed::Refusal::RackFull) => part(STATUS_COL, "rack full", DIM_COLOR),
                    });
                }
                row
            })
            .collect(),
    };
    if !rows.is_empty() {
        return rows;
    }
    let empty = match tab {
        Tab::Orders => "No orders.",
        Tab::Stock if at_wheel(world) => "Nothing to load.",
        Tab::Stock => "Nothing in stock.",
        Tab::Scrap => "No wood in stock.",
        Tab::Shop => "Nothing for sale.",
        Tab::Sleep | Tab::Make => "",
        Tab::Sell => "Bring goods to sell.",
        Tab::Asks if crate::ending::nothing_to_ask(world) => "Nothing to ask. Only thank you.",
        Tab::Asks => "Nothing posted yet.",
        Tab::Bed => "Nothing on the bed.",
        Tab::Saw => "The cradle is empty.",
    };
    vec![vec![part(2, empty, DIM_COLOR)]]
}

/// The description of the item picked on the shop's tab, wrapped to the
/// panel's columns; on the Make tab, what the good picked takes and how full
/// the shelf is (D53); on the Stock tab, how full the woodpile, the offcut
/// rack (D69) and the shelf are (D59); none on another tab or with the menu shut.
pub fn about(world: &World) -> Vec<String> {
    let Some(menu) = world.menu else { return Vec::new() };
    if let Some(good) = workshop::picked(world) {
        let shelf = format!("Shelf {}/{}, sold in town.", world.goods.len(), world.tuning.workshop.shelf);
        return vec![format!("Takes {}.", good.takes()), shelf];
    }
    if menu.tab == Tab::Stock {
        let to = if warehouse::truck_at_door(world) { "Onto the truck at the door." } else { "Taken out in your arms." };
        let wood = format!("Wood {}/{}", warehouse::piled(world), warehouse::capacity(world));
        // With the offcut rack (D69), the goods go to the second line.
        let slots = warehouse::rack_slots(world);
        if slots > 0 {
            let rack = format!("{wood}, rack {}/{slots}.", warehouse::racked(world).len());
            let to = if warehouse::truck_at_door(world) { "onto the truck." } else { "out in your arms." };
            let goods = format!("Goods {}/{}, {to}", world.goods.len(), world.tuning.workshop.shelf);
            return vec![rack, goods];
        }
        let mut about = wood;
        if workshop::owned(world) {
            about = format!("{about}, goods {}/{}", world.goods.len(), world.tuning.workshop.shelf);
        }
        return vec![format!("{about}."), to.to_string()];
    }
    if menu.tab == Tab::Saw {
        let stock = format!(
            "Stock {}/{}, rack {}/{}.",
            warehouse::piled(world),
            warehouse::capacity(world),
            shed::beams(world),
            shed::RACK
        );
        return match shed::in_cradle(world) {
            Some(log) => vec![format!("Cradle: giant {} m.", meters_text(log.half_meters)), stock],
            None => vec!["Bring a giant on the jinker.".to_string(), stock],
        };
    }
    if menu.tab == Tab::Asks {
        return match notices(world).get(menu.row as usize) {
            Some(Notice::Quest(quest)) => wrap(quest.note(), COLUMNS),
            Some(Notice::Project(project)) => wrap(project.note(), COLUMNS),
            None => Vec::new(),
        };
    }
    if menu.tab != Tab::Shop {
        return Vec::new();
    }
    let Some(&item) = shop::for_sale(world, menu.store).get(menu.row as usize) else {
        return Vec::new();
    };
    wrap(&item.about(&world.tuning), COLUMNS)
}

/// `text` broken into lines of at most `columns` glyphs, at spaces, a button's
/// mark counted as the name it is drawn as (D94).
pub fn wrap(text: &str, columns: usize) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    for word in text.split_whitespace() {
        match lines.last_mut() {
            Some(line) if buttons::shown_len(line) + 1 + buttons::shown_len(word) <= columns => {
                line.push(' ');
                line.push_str(word);
            }
            _ => lines.push(word.to_string()),
        }
    }
    lines
}

/// The title's runs: the name, the day and its part, and the money at the
/// right edge.
pub fn title(world: &World) -> Vec<Part> {
    let money = format!("${}", world.money);
    vec![
        part(0, store(world).title(), TEXT_COLOR),
        part(11, clock::label(world), DIM_COLOR),
        part(COLUMNS.saturating_sub(money.len()), money, KEY_COLOR),
    ]
}

/// The tabs' runs, the open one in the keys' yellow. A shopfront's one tab is what it has for sale, and the general store's what
/// it buys. From the truck's seat (D119) it is the loads on the truck.
pub fn tabs(world: &World, open: Tab) -> Vec<Part> {
    let loads = || format!("{}/{}", world.truck.as_ref().map_or(0, crate::truck::loads), crate::truck::capacity(world));
    if at_wheel(world) {
        return vec![part(0, format!("Load truck {}", loads()), KEY_COLOR)];
    }
    match store(world) {
        Store::Warehouse => {}
        Store::Goods => return vec![part(0, "We buy", KEY_COLOR)],
        Store::Board => {
            let taken = format!("Asks, {}/{} taken", world.quests.taken.len(), quests::MAX_TAKEN);
            return vec![part(0, taken, KEY_COLOR)];
        }
        Store::Workshop => {
            let color = |tab: Tab| if tab == open { KEY_COLOR } else { DIM_COLOR };
            return vec![part(0, "Make", color(Tab::Make)), part(6, "Shop", color(Tab::Shop))];
        }
        Store::Shed => return vec![part(0, "Saw", KEY_COLOR)],
        Store::Truck => return vec![part(0, format!("Bed {}", loads()), KEY_COLOR)],
        _ => return vec![part(0, "For sale", KEY_COLOR)],
    }
    let color = |tab: Tab| if tab == open { KEY_COLOR } else { DIM_COLOR };
    vec![
        part(0, "Orders", color(Tab::Orders)),
        part(8, "Stock", color(Tab::Stock)),
        part(15, "Scrap", color(Tab::Scrap)),
        part(22, "Shop", color(Tab::Shop)),
        part(28, "Sleep", color(Tab::Sleep)),
    ]
}

/// A row's runs as one line of plain text, each at its column.
pub fn line(parts: &[Part]) -> String {
    let mut line = String::new();
    for part in parts {
        while line.len() < part.col {
            line.push(' ');
        }
        line.push_str(&part.text);
    }
    line
}

/// The open tab's rows in view, each with its index among them all: a window
/// of at most `ROWS_SHOWN` of them, or `ROWS_SHOWN_BARE` with no description
/// under them, that keeps the row picked in view, marked `^` and `v` where
/// there are more.
pub fn shown(world: &World) -> Vec<(usize, Vec<Part>)> {
    let Some(menu) = world.menu else { return Vec::new() };
    let all = rows(world, menu.tab);
    let room = if about(world).is_empty() { ROWS_SHOWN_BARE } else { ROWS_SHOWN };
    let first = (menu.row as usize + 1).saturating_sub(room).min(all.len().saturating_sub(room));
    let last = (first + room).min(all.len());
    let mut shown: Vec<(usize, Vec<Part>)> = all.into_iter().enumerate().skip(first).take(last - first).collect();
    let total = row_count(world, menu.tab) as usize;
    let mark = |row: &mut Vec<Part>, text: &str| {
        if line(row).len() < COLUMNS - 1 {
            row.push(part(COLUMNS - 1, text, DIM_COLOR));
        }
    };
    if first > 0
        && let Some((_, row)) = shown.first_mut()
    {
        mark(row, "^");
    }
    if last < total
        && let Some((_, row)) = shown.last_mut()
    {
        mark(row, "v");
    }
    shown
}

/// The open menu as plain text, as it is drawn: the title, the tabs, the open
/// tab's rows in view, the one picked marked `>`, and on the shop's tab the
/// item picked described. Empty with the menu shut.
pub fn lines(world: &World) -> Vec<String> {
    let Some(menu) = world.menu else { return Vec::new() };
    let mut lines = vec![line(&title(world)), line(&tabs(world, menu.tab))];
    let picked = (row_count(world, menu.tab) > 0).then_some(menu.row as usize);
    for (index, row) in &shown(world) {
        let index = *index;
        let mark = if picked == Some(index) { ">" } else { "" };
        lines.push(format!("{mark}{}", &line(row)[mark.len()..]));
    }
    lines.extend(about(world));
    lines
}

/// A board hung under the panel's right end with a picture of what is picked
/// (D112), clear of every row and of the hint bar.
pub const SAMPLE: Rect = Rect::new(236.0, 143.0, 60.0, 27.0);
/// The ground it stands on, a summer's grass.
const SAMPLE_BACK: Color = Color::hex(0x4a7840);

/// The pictures of `item`: each a sprite, its frame, and where its origin goes
/// from the middle of the board's ground. None for what has no size to show
/// there: a building, or room in one.
fn sample_of(item: Item) -> &'static [(&'static str, u32, f32, f32)] {
    match item {
        Item::Cow => &[("cow_side", 0, 0.0, 0.0)],
        Item::Saplings => &[("pine_young", 1, -7.0, 0.0), ("pine_young", 1, 6.0, 0.0)],
        Item::SaplingCrate => &[("pine_young", 0, -14.0, 0.0), ("pine_young", 1, 0.0, 0.0), ("pine_young", 2, 14.0, 0.0)],
        Item::MapleSapling => &[("maple_young", 2, 0.0, 0.0)],
        Item::Acorn => &[("oak_young", 1, 0.0, 0.0)],
        Item::BowSaw => &[("bow_saw", 4, -4.0, -1.0)],
        Item::Chainsaw => &[("chainsaw", 4, -4.0, -1.0)],
        Item::Grinder => &[("maple_stump", 0, 6.0, 0.0), ("grinder", 4, -4.0, 0.0)],
        Item::Truck => &[("truck_side", 0, 0.0, -4.0), ("truck_side_wheels", 0, 0.0, -4.0)],
        Item::TruckTrailer => &[("truck_trailer_side", 0, 0.0, -4.0), ("truck_trailer_side_wheels", 0, 0.0, -4.0)],
        Item::Tractor => &TRACTOR_SAMPLE,
        Item::Trailer => &[("bunk", 0, -10.0, -5.0), ("bunk", 0, 10.0, -5.0)],
        Item::PushMower => &[("push_mower_side", 0, 0.0, -4.0)],
        Item::RidingMower => &[("riding_mower_side", 0, 0.0, -4.0)],
        Item::Planter => &[("seed_planter", 0, 0.0, -2.0)],
        _ => &[],
    }
}

const TRACTOR_SAMPLE: [(&str, u32, f32, f32); 3] =
    [("tractor_side", 0, 0.0, -4.0), ("tractor_side_rear_wheel", 0, 0.0, -4.0), ("tractor_side_front_wheel", 0, 0.0, -4.0)];

/// The board with the picture of the item, the good or the log picked.
fn draw_sample(world: &World, tab: Tab, d: &mut DrawList) {
    let ground = vec2(SAMPLE.center().x, SAMPLE.bottom() - 6.0);
    let good = match tab {
        Tab::Make => workshop::picked(world),
        Tab::Sell => {
            let row = world.menu.map_or(0, |menu| menu.row as usize);
            workshop::kinds(&workshop::sellable(world)).get(row).map(|&(good, _)| good)
        }
        _ => match picked_item(world) {
            Some(Item::Garden(good)) => Some(good),
            _ => None,
        },
    };
    let things = picked_item(world).map_or(&[][..], sample_of);
    if good.is_none() && things.is_empty() {
        return;
    }
    crate::hud::panel(SAMPLE, MENU_ID, d);
    let back = Rect::new(SAMPLE.x + 3.0, SAMPLE.y + 3.0, SAMPLE.w - 6.0, SAMPLE.h - 6.0);
    d.rect(back, SAMPLE_BACK).tag(HUD_TAG, MENU_ID);
    for (frame, x, y) in [(12, -22.0, 1.0), (21, 21.0, 2.0), (15, 14.0, -7.0)] {
        d.sprite("sprig", ground + vec2(x, y)).frame(frame).tag(HUD_TAG, MENU_ID);
    }
    for &(name, frame, x, y) in things {
        d.sprite(name, ground + vec2(x, y)).frame(frame).tag(HUD_TAG, MENU_ID);
    }
    if let Some(good) = good {
        let (name, at, _) = crate::decor::sprite(good, crate::Facing::Down);
        let (frame, at) = if name == good.ware() { (good.frame(), at) } else { (0, at - vec2(4.0, 0.0)) };
        d.sprite(name, ground + at).frame(frame).tag(HUD_TAG, MENU_ID);
    }
}

/// The menu, in screen space, under the hint bar: the panel, the title with the
/// money, the tabs, the open tab's rows, a `>` before the one picked, and the
/// item picked described at the foot under a rule.
pub fn draw(world: &World, d: &mut DrawList) {
    let Some(menu) = world.menu else { return };
    crate::hud::panel(PANEL, MENU_ID, d);
    let put = |d: &mut DrawList, y: f32, parts: &[Part]| {
        for part in parts {
            let at = vec2(TEXT_LEFT + 8.0 * part.col as f32, y);
            d.text(at, part.text.as_str(), part.color).tag(HUD_TAG, MENU_ID);
        }
    };
    put(d, TITLE_Y, &title(world));
    put(d, TABS_Y, &tabs(world, menu.tab));
    let rule = Rect::new(TEXT_LEFT, RULE_Y, 8.0 * COLUMNS as f32, 1.0);
    d.rect(rule, DIM_COLOR).tag(HUD_TAG, MENU_ID);
    // The open tab stands on the rule, and a band lies behind the row picked.
    if let Some(open) = tabs(world, menu.tab).iter().find(|part| part.color == KEY_COLOR) {
        let under = Rect::new(TEXT_LEFT + 8.0 * open.col as f32, RULE_Y - 1.0, 8.0 * open.text.len() as f32 - 1.0, 2.0);
        d.rect(under, KEY_COLOR).tag(HUD_TAG, MENU_ID);
    }
    let picked = (row_count(world, menu.tab) > 0).then_some(menu.row as usize);
    if let Some(place) = shown(world).iter().position(|(index, _)| picked == Some(*index)) {
        let y = ROWS_Y + ROW_H * place as f32 - 1.0;
        d.rect(Rect::new(PANEL.x + 3.0, y, PANEL.w - 6.0, ROW_H), BAND_COLOR).tag(HUD_TAG, MENU_ID);
    }
    for (place, (index, row)) in shown(world).iter().enumerate() {
        let (index, y) = (*index, ROWS_Y + ROW_H * place as f32);
        if let Some(icon) = crate::icons::icon(world, menu.tab, index) {
            crate::icons::draw(icon, vec2(ICON_X, y - 1.0), d);
        }
        if picked == Some(index) {
            d.text(vec2(CARET_X, y), ">", KEY_COLOR).tag(HUD_TAG, MENU_ID);
            if let Some(share) = workshop::progress(world).or_else(|| shed::progress(world)) {
                let (x, w) = (TEXT_LEFT + 8.0 * STATUS_COL as f32, 8.0 * BAR_GLYPHS as f32);
                let top = y + (8.0 - BAR_H) / 2.0;
                d.rect_outline(Rect::new(x, top, w, BAR_H), DIM_COLOR).tag(HUD_TAG, MENU_ID);
                let done = (w * share.clamp(0.0, 1.0)).round();
                d.rect(Rect::new(x, top, done, BAR_H), KEY_COLOR).tag(HUD_TAG, MENU_ID);
            }
        }
        put(d, y, row);
    }
    draw_sample(world, menu.tab, d);
    let about = about(world);
    if !about.is_empty() {
        let rule = Rect::new(TEXT_LEFT, ABOUT_RULE_Y, 8.0 * COLUMNS as f32, 1.0);
        d.rect(rule, DIM_COLOR).tag(HUD_TAG, MENU_ID);
        for (index, text) in about.iter().enumerate() {
            put(d, ABOUT_Y + ROW_H * index as f32, &[part(0, text.as_str(), DIM_COLOR)]);
        }
    }
}

/// The menu is open only with empty hands, cut mode shut, no press and no swing
/// under way, and its row is one its tab has.
pub fn check(world: &World) -> Result<(), String> {
    let Some(menu) = world.menu else { return Ok(()) };
    let carrying = menu.store.at_home() && crate::haul::hands_full(world);
    if carrying || world.cut.is_some() || world.press.is_some() {
        return Err("the menu is open while carrying, cutting or pressing at a piece".to_string());
    }
    if world.player.chop.is_some() {
        return Err("the menu is open during a swing".to_string());
    }
    if !open_tabs(world).contains(&menu.tab) {
        return Err(format!("the {:?}'s menu is on its tab {:?}", menu.store, menu.tab));
    }
    let rows = row_count(world, menu.tab);
    if menu.row > rows.saturating_sub(1) {
        return Err(format!(
            "the menu's row {} is past the {rows} rows of {:?}",
            menu.row, menu.tab
        ));
    }
    Ok(())
}
