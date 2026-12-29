//! The hint bar (D25): one line along the bottom of the screen naming what the
//! keys do right now, such as "Z chop" or "Z cut  hold Z lift", changing as
//! the logger moves. Buttons are the engine's marks, `{a}`, `{b}` and
//! `{start}`, which the window names for the device pressed last (D94): Z, X
//! and Enter at the keyboard, A, B and Start on a pad. Shift and the arrows are
//! written as they are. The bar itself is the engine's `HintBar` (its A149). With saplings in hand
//! it says "Z plant 4", or why the cell ahead takes none. With the warehouse's
//! menu open it names what `a` does on the row picked. Near the west road's
//! end it says "< town", or what to leave first, and in town "> home" and the
//! door at hand, "Z FARM" (D46). It shows whenever
//! there is something to do, unless the tuning's `hints` is off, and never
//! covers the world's middle.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::menu::{self, Offer};
use crate::planting::{self, Refusal};
use crate::{Piece, Tab, World, bucking, cabin, cow, felling, gate, haul, kiln, mill, river, station, town, truck, warehouse};

/// The tag of everything the bar draws.
pub const HUD_TAG: &str = "hud";

/// The band behind the text, the keys' yellow and the words' cream, from the
/// palette.
pub const BAND_COLOR: Color = Color::hex(0x1a1c2c);
pub const KEY_COLOR: Color = Color::hex(0xe8b83f);
pub const TEXT_COLOR: Color = Color::hex(0xf2efe0);

/// The wood of a panel's frame, from its lit edge to the shade inside it.
const FRAME: [Color; 3] = [Color::hex(0xa08257), Color::hex(0x85603f), Color::hex(0x36262a)];
const NAIL: Color = Color::hex(0x9a9ba3);

/// A panel of the menus: the dark board text is read on, in a frame of planed
/// wood with a nail in each corner (D112), all inside `rect`.
pub fn panel(rect: Rect, id: u32, d: &mut DrawList) {
    d.rect(rect, BAND_COLOR).tag(HUD_TAG, id);
    for (index, color) in FRAME.into_iter().enumerate() {
        let by = index as f32;
        let inner = Rect::new(rect.x + by, rect.y + by, rect.w - 2.0 * by, rect.h - 2.0 * by);
        d.rect_outline(inner, color).tag(HUD_TAG, id);
    }
    for (x, y) in [(rect.x, rect.y), (rect.right() - 3.0, rect.y), (rect.x, rect.bottom() - 3.0), (rect.right() - 3.0, rect.bottom() - 3.0)] {
        d.rect(Rect::new(x, y, 3.0, 3.0), FRAME[1]).tag(HUD_TAG, id);
        d.rect(Rect::new(x + 1.0, y + 1.0, 1.0, 1.0), NAIL).tag(HUD_TAG, id);
    }
}

/// The canvas holds 40 glyphs across.
pub const COLUMNS: usize = 40;

/// The bar: a band along the bottom, its text 4 pixels in and 2 down, a line
/// of at most 39 glyphs, its gaps two spaces where they fit (D81), and the
/// menu's `<>` and its `^v` the first to go, since the menu shows them of
/// itself.
pub const BAR: HintBar = HintBar {
    spare: &["<>", "^v"],
    band_color: BAND_COLOR,
    key_color: KEY_COLOR,
    text_color: TEXT_COLOR,
    tag: (HUD_TAG, 0),
    ..HintBar::new(Rect::new(0.0, 169.0, 320.0, 11.0))
};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HudTuning {
    /// Whether the hint bar shows.
    pub hints: bool,
    /// Whether tips show above it (D89), with the bar on.
    pub tips: bool,
    /// Seconds each tip shows.
    pub tip_seconds: f32,
    /// Whether the lessons show (D95), with the bar on.
    pub lessons: bool,
}

/// One hint: the key, in yellow, if it names one, and what it does.
pub use engine::Hint;

fn key(key: &'static str, text: &str) -> Hint {
    Hint::key(key, text)
}

fn note(text: &str) -> Hint {
    Hint::note(text)
}

/// What the keys do right now, in the order shown, and that the track is
/// closed while the logger is held off it (D28).
pub fn hints(world: &World) -> Vec<Hint> {
    if crate::clock::asleep(world) || town::traveling(world) {
        return Vec::new();
    }
    if world.ending.is_some() {
        return crate::ending::hints(world);
    }
    if let Some(open) = world.overview {
        // The asks' list moves where it holds more than fits (D99); the
        // book's pages (D101) are picked from.
        let more = crate::overview::more(world);
        let mut hints = Vec::new();
        if open.page == crate::overview::Page::Map && (more.0 || more.1) {
            hints.push(key("^v", "more asks"));
        }
        hints.push(key("{start}/{b}", "close"));
        hints.push(key("<>", "page"));
        if !open.page.entries().is_empty() {
            hints.push(key("^v", "pick"));
        }
        return hints;
    }
    let mut hints = keys(world);
    if world.menu.is_none() && world.rail.held_back {
        hints.push(note("train passing"));
    }
    // The first day, the bar says where the map is when it says nothing else
    // (D52).
    if hints.is_empty() && world.clock.day == 1 && crate::overview::can_open(world) {
        hints.push(key(buttons::START, "map"));
    }
    fit(hints)
}

/// The hints cut to what fits the bar, its gaps closed to a space first (see
/// `gap`): then the menu's `<>` and its `^v`, which the menu shows of itself,
/// go, then those before the last.
pub fn fit(hints: Vec<Hint>) -> Vec<Hint> {
    BAR.fit(hints)
}

/// What the keys do right now.
fn keys(world: &World) -> Vec<Hint> {
    if let Some(open) = world.menu {
        let mut hints = vec![match menu::offer(world) {
            Offer::Fill => key(buttons::A, "fill"),
            Offer::Short(short) => note(&format!("need {short} more")),
            Offer::Sell(pay) => key(buttons::A, &format!("sell ${pay}")),
            Offer::Buy => key(buttons::A, "buy"),
            Offer::Poor(short) => note(&format!("short ${short}")),
            Offer::Timber(short) => {
                let half = if menu::picked_item(world) == Some(crate::Item::Shed) {
                    world.tuning.shop.shed_half_meters
                } else {
                    world.tuning.shop.barn_half_meters
                };
                let length = crate::bucking::meters_text(half);
                note(&format!("need {short} more {length} m pine"))
            }
            // Bought, its lot roped off: what to clear first (D100).
            Offer::Roped => match menu::picked_item(world) {
                Some(item) => note(&crate::roped::hint(world, item)),
                None => note("lot roped off"),
            },
            Offer::Owned => note("owned"),
            Offer::Sleep => key(buttons::A, "sleep"),
            Offer::NotTired => note("not till dusk"),
            Offer::Make => key(buttons::A, "make (hold)"),
            Offer::ShelfFull => note("shelf full"),
            Offer::Saw => key(buttons::A, "saw (hold)"),
            Offer::RoomFor(_) => note(&format!("room for {}", crate::shed::QUARTERS)),
            Offer::RackFull => note("rack full"),
            Offer::SoldOut(day) => note(&format!("more on day {day}")),
            Offer::TakeOut => key(buttons::A, "take out"),
            Offer::PutBack => key(buttons::A, "put back"),
            Offer::LoadBed => key(buttons::A, "load truck"),
            Offer::LoadGrapple => key(buttons::A, "to grapple"),
            Offer::LoadTrailer => key(buttons::A, "load trailer"),
            Offer::LoadSled => key(buttons::A, "load sled"),
            Offer::SetOut => key(buttons::A, "set outside"),
            Offer::NoRoom => note("no room outside"),
            Offer::TooHeavy(_) => note("too heavy to lift"),
            Offer::BedFull => note("truck full"),
            Offer::Deliver => key(buttons::A, "unload here"),
            Offer::UnloadAt(stop) => note(&format!("unload at {}", stop.name())),
            Offer::Nothing if menu::at_wheel(world) => note("nothing to load"),
            Offer::Nothing if open.tab == Tab::Stock => note("nothing in stock"),
            Offer::Nothing if open.tab == Tab::Scrap => note("no wood in stock"),
            Offer::Nothing if open.tab == Tab::Bed => note("bed empty"),
            Offer::Nothing if open.tab == Tab::Sell => note("no goods"),
            Offer::Nothing if open.tab == Tab::Asks => note("nothing posted"),
            Offer::Nothing if open.tab == Tab::Saw => note("cradle empty"),
            Offer::Take => key(buttons::A, "take"),
            Offer::Taken => note("taken"),
            Offer::TooMany => note(&format!("{} taken", crate::quests::MAX_TAKEN)),
            Offer::OneProject => note("one at a time"),
            Offer::Nothing => note("nothing here"),
        }];
        if menu::row_count(world, open.tab) > 1 {
            hints.push(key("^v", "pick"));
        }
        if menu::open_tabs(world).len() > 1 {
            hints.push(key("<>", "tab"));
        }
        let seated = open.store == crate::Store::Truck && truck::driving(world);
        hints.push(key(buttons::B, if seated { "get out" } else { "close" }));
        return hints;
    }
    // A line cast (D101): the wait, the bite and the catch.
    if let Some(cast) = &world.fishing {
        return match cast.state {
            crate::fishing::State::Waiting { .. } => vec![note("waiting for a bite"), key(buttons::A, "reel in")],
            crate::fishing::State::Bite { .. } => vec![key(buttons::A, "strike!")],
            crate::fishing::State::Card { .. } => vec![key(buttons::A, "let it go")],
        };
    }
    if crate::glass::up(world) {
        return vec![note("binoculars"), key("arrows", "look round")];
    }
    if town::here(world) {
        if crate::folk::talking(world) {
            return vec![key(buttons::A, "ok")];
        }
        if truck::driving(world) {
            return town_wheel(world);
        }
        let mut hints = Vec::new();
        // Whose home they stand before (D104).
        if let Some(name) = town::before(world) {
            hints.push(note(&name));
        }
        if crate::ending::offered(world) {
            return vec![key(buttons::A, "take your place")];
        }
        if let Some(store) = town::door(world) {
            hints.push(key(buttons::A, store.sign()));
        } else {
            match crate::folk::ahead(world) {
                Some(crate::folk::Listener::Folk(who)) => {
                    let give = crate::quests::due(world, who).is_some_and(|quest| crate::quests::ready(world, quest));
                    hints.push(key(buttons::A, if give { "give" } else { "talk" }));
                }
                Some(crate::folk::Listener::Board) => hints.push(key(buttons::A, "read")),
                Some(crate::folk::Listener::Lot(_)) => hints.push(key(buttons::A, "read sign")),
                Some(crate::folk::Listener::Door(_)) => hints.push(key(buttons::A, "leave by door")),
                None if crate::projects::in_zone(world) && haul::hands_full(world) => hints.push(site_hint(world)),
                None if crate::errand::at_hand(world) && haul::hands_full(world) => {
                    hints.push(if truck::full(world) { note("truck full") } else { key(buttons::A, "load truck") });
                }
                None => match crate::errand::part_at_hand(world) {
                    Some(crate::errand::Part::Cab) => hints.push(key(buttons::A, "drive")),
                    Some(crate::errand::Part::Bed) => hints.push(key(buttons::A, "bed")),
                    None => {}
                },
            }
        }
        if let Some(what) = holding(world)
            && hints.len() == usize::from(town::before(world).is_some())
        {
            hints.push(note(&what));
        }
        if hints.len() == usize::from(town::before(world).is_some()) && crate::fishing::spot(world).is_some() {
            hints.push(key(buttons::A, "cast"));
        }
        if town::near_exit(world) {
            match town::burden(world) {
                Some(why) => hints.push(note(why.hint())),
                None => hints.push(key(">", "home")),
            }
        }
        return hints;
    }
    if crate::decor::seated(world) {
        return vec![key(buttons::B, "get up")];
    }
    if let Some(cut) = world.cut {
        let mut hints = Vec::new();
        if bucking::piece_at(&world.trunks, cut.line, cut.mark).is_some() {
            // The processor saws while `a` is held (D60).
            hints.push(if crate::tractor::driving(world) { key("hold {a}", "cut") } else { key(buttons::A, "cut here") });
        }
        let arrows = if cut.line.toward.is_across() { "<>" } else { "^v" };
        hints.push(key(arrows, "move mark"));
        hints.push(key(buttons::B, "done"));
        return hints;
    }
    if let Some(truck) = truck::driven(world) {
        let mut hints = Vec::new();
        // An oak beam stays on the bed, for the general store (D87).
        let light = truck.goods.iter().filter(|load| !load.good.heavy()).count();
        if let Some(gate) = gate::shut_ahead(world) {
            // Before all else `a` does from the seat (D120).
            hints.push(gate_hint(world, gate));
        } else if truck::opens_stock(world) {
            // From the seat (D119).
            hints.push(key(buttons::A, "load truck"));
        } else if warehouse::in_zone(world) {
            hints.push(unload(world, &truck.load, light));
        } else if station::in_zone(world) && !truck.load.is_empty() {
            hints.push(unload_car(world, truck.load.len()));
        } else if station::in_zone(world) && truck::truck_coal(world) > 0 {
            hints.push(coal_bin(world, buttons::A));
        } else if mill::in_zone(world) && !truck.load.is_empty() {
            hints.push(into_river_with(world, truck.load.len(), buttons::A));
        } else if cabin::in_zone(world) && !truck.load.is_empty() {
            hints.push(cabin_with(world, &truck.load, buttons::A));
        } else if let Some(which) = kiln::at(world)
            && !truck.load.is_empty()
        {
            hints.push(kiln_with(world, which, &truck.load, buttons::A));
        } else if let Some(gate) = gate::open_ahead(world, &world.prev_input) {
            hints.push(gate_hint(world, gate));
        }
        if truck::exit_spot(world).is_some() {
            hints.push(key(buttons::B, "get out"));
        } else {
            hints.push(note("no room to get out"));
        }
        let zone = warehouse::in_zone(world)
            || station::in_zone(world)
            || mill::in_zone(world)
            || cabin::in_zone(world)
            || kiln::in_zone(world);
        if !truck.empty() && !zone {
            hints.push(note(&format!("load {}/{}", truck::loads(truck), truck::capacity(world))));
        }
        road(world, &mut hints);
        return hints;
    }
    if crate::tractor::driving(world) {
        let mut hints = Vec::new();
        attachment_hints(world, &mut hints);
        // Two ends' hints and the way out may not all fit: the first that do.
        let way_out = if crate::tractor::exit_spot(world).is_some() { key(buttons::B, "get out") } else { note("no room to get out") };
        while !hints.is_empty() && line(&[hints.clone(), vec![way_out.clone()]].concat()).len() > COLUMNS {
            hints.pop();
        }
        if crate::tractor::exit_spot(world).is_some() {
            hints.push(key(buttons::B, "get out"));
        } else {
            hints.push(note("no room to get out"));
        }
        road(world, &mut hints);
        return hints;
    }
    // The mowers (D91): mowing, or the blades up while Shift is held (D110),
    // and the way off or the way to let go.
    if crate::mower::riding(world) || crate::mower::pushing(world) {
        let mut hints = Vec::new();
        // A gate ahead (D120): shut from the seat, never from behind the push
        // mower, which is held out into the gateway.
        let gate = if crate::mower::pushing(world) {
            gate::faced_shut(world)
        } else {
            gate::shut_ahead(world).or_else(|| gate::open_ahead(world, &world.prev_input))
        };
        if let Some(gate) = gate {
            hints.push(gate_hint(world, gate));
        } else if crate::mower::blades_up(&world.prev_input) {
            hints.push(note("blades up"));
        } else {
            hints.push(note("mowing"));
        }
        if crate::mower::pushing(world) {
            hints.push(key(buttons::B, "let go"));
        } else if crate::mower::exit_spot(world).is_some() {
            hints.push(key(buttons::B, "get off"));
        } else {
            hints.push(note("no room to get off"));
        }
        if !crate::mower::blades_up(&world.prev_input) {
            hints.push(key(buttons::SHIFT, "lift"));
        }
        road(world, &mut hints);
        return hints;
    }
    if let Some(arms) = world.arms {
        let mut hints = Vec::new();
        if warehouse::in_zone(world) && arms.good.garden() {
            // The garden's goods (D90) go back with no limit.
            hints.push(key(buttons::A, "put back"));
        } else if warehouse::in_zone(world) {
            let (shelf, room) = (world.goods.len(), world.tuning.workshop.shelf);
            hints.push(if shelf as u32 >= room {
                note(&format!("shelf full {shelf}/{room}"))
            } else {
                key(buttons::A, &format!("put back {shelf}/{room}"))
            });
        } else if station::fuels_from_arms(world) {
            // Charcoal into the station's coal bin (M20).
            hints.push(coal_bin(world, buttons::A));
        } else if truck::can_load(world) {
            hints.push(load_truck(world));
        } else if let Some(gate) = gate::at_hand(world) {
            hints.push(gate_hint(world, gate));
        } else if crate::decor::can_add(world) {
            hints.push(key(buttons::A, "pick up"));
        }
        // At a gate, why nothing is set down on it goes without saying.
        if let Some(spot) = crate::decor::spot(world)
            && !warehouse::in_zone(world)
            && !crate::decor::can_add(world)
            && (spot.refused.is_none() || gate::at_hand(world).is_none())
        {
            hints.push(match spot.refused {
                None => key(buttons::B, "set down"),
                Some(why) => note(set_down_refused(why)),
            });
        }
        road(world, &mut hints);
        if hints.is_empty() {
            hints.push(note(&format!("carrying {}", arms.good.count_name(arms.count))));
        }
        return hints;
    }
    if let Some(piece) = &world.carry {
        let mut hints = Vec::new();
        if warehouse::in_zone(world) {
            hints.push(deliver(world, piece.half_meters));
        } else if station::in_zone(world) {
            hints.push(load_car(world));
        } else if mill::in_zone(world) {
            hints.push(into_river_with(world, 1, buttons::A));
        } else if cabin::in_zone(world) {
            hints.push(cabin_with(world, std::slice::from_ref(piece), buttons::A));
        } else if let Some(which) = kiln::at(world) {
            hints.push(kiln_with(world, which, std::slice::from_ref(piece), buttons::A));
        } else if truck::can_load(world) {
            let (load, capacity) = (world.truck.as_ref().map_or(0, truck::loads), truck::capacity(world));
            hints.push(if truck::full(world) {
                note(&format!("truck full {load}/{capacity}"))
            } else {
                key(buttons::A, &format!("load truck {load}/{capacity}"))
            });
        } else if let Some(gate) = gate::at_hand(world) {
            hints.push(gate_hint(world, gate));
        }
        let put = haul::put_spot(world).filter(|spot| haul::put_blocker(world, spot).is_none());
        if put.is_some() {
            hints.push(key(buttons::B, "put down"));
        }
        road(world, &mut hints);
        if hints.is_empty() {
            hints.push(note(&format!("carrying {} m", crate::bucking::meters_text(piece.half_meters))));
        }
        return hints;
    }
    if let Some(index) = felling::target(&world.player, &world.map, &world.trees) {
        let tree = &world.trees[index];
        if let Some(why) = felling::refusal(tree, crate::tools::best(world, crate::tools::Job::Fell)) {
            return vec![note(&why.hint_in(world))];
        }
        let last = tree.chops + 1 >= felling::chops(world, tree);
        let ghost = felling::ghost(world);
        if last && ghost.is_some_and(|ghost| ghost.blocked.is_some()) {
            return vec![note("blocked: fell another way")];
        }
        return vec![key(buttons::A, "chop")];
    }
    let mut hints = Vec::new();
    if bucking::at_hand(world).is_some() {
        hints.push(key(buttons::A, "cut"));
    }
    if let Some(index) = haul::piece_at_hand(world) {
        let tuning = &world.tuning.haul;
        let trunk = &world.trunks[index];
        if crate::wood::too_big(trunk) {
            // A giant's log (D87): the jinker moves it, the saw shed cuts it;
            // while either is not owned, the first of them and where it is
            // sold (D89).
            use crate::giants::Refusal;
            if !crate::shop::owned(world, crate::Item::Jinker) {
                hints.push(note(&Refusal::Jinker.hint_in(world)));
            } else if !crate::shop::owned(world, crate::Item::Shed) {
                hints.push(note(&Refusal::Shed.hint_in(world)));
            } else {
                if bucking::at_hand(world).is_none() {
                    hints.push(note(Refusal::Shed.hint()));
                }
                hints.push(note(Refusal::Jinker.hint()));
            }
        } else {
            // Each with the log's length, so it is never guessed (D102).
            let meters = crate::bucking::meters_text(trunk.half_meters);
            if tuning.kg(trunk.species, trunk.half_meters) <= tuning.limit_kg {
                hints.push(key("hold {a}", &format!("lift {meters} m")));
            } else if cow::can_load(world) {
                hints.push(key("hold {a}", &format!("load sled {meters} m")));
            } else {
                hints.push(note(&format!("{meters} m too heavy to lift")));
            }
        }
    }
    let first = crate::decor::first(world);
    if let Some(index) = first {
        if !crate::decor::seats(&world.map, &world.yard.placed[index]).is_empty() {
            hints.push(key(buttons::A, "sit"));
        }
        if world.yard.placed[index].good == crate::Good::Gate {
            hints.push(gate_hint(world, index));
        }
        hints.push(key("hold {a}", LIFT));
    }
    let its = hints.len();
    // A vehicle parked at a gate waits: `a` is the gate's (D120).
    if first.is_none() {
        if truck::can_board(world) || crate::tractor::can_board(world) || crate::mower::can_board(world) {
            hints.push(key(buttons::A, "drive"));
        } else if crate::mower::can_push(world) {
            hints.push(key(buttons::A, "push mower"));
        } else if truck::held_by_lead(world) || crate::tractor::held_by_lead(world) {
            hints.push(note("let go of cow to drive"));
        }
        // A held `a` takes the truck's last load off (D105).
        if truck::can_take(world) {
            hints.push(key("hold {a}", "take off"));
        }
    }
    match cow::offer(world) {
        Some(cow::Offer::Take) => hints.push(key(buttons::A, "lead cow")),
        Some(cow::Offer::Deliver) if station::in_zone(world) => hints.push(load_car(world)),
        Some(cow::Offer::Deliver) if mill::in_zone(world) => hints.push(into_river_with(world, 1, buttons::A)),
        Some(cow::Offer::Deliver) if cabin::in_zone(world) => {
            hints.push(cabin_with(world, cow::led_load(world).into_iter().cloned().collect::<Vec<_>>().as_slice(), buttons::A))
        }
        Some(cow::Offer::Deliver) if kiln::in_zone(world) => {
            if let Some(which) = kiln::at(world) {
                let load: Vec<Piece> = cow::led_load(world).into_iter().cloned().collect();
                hints.push(kiln_with(world, which, &load, buttons::A));
            }
        }
        Some(cow::Offer::Deliver) => hints.push(deliver_put(world)),
        Some(cow::Offer::Swap(_)) if cow::led_load(world).is_some() => hints.push(note("unload sled to swap")),
        Some(cow::Offer::Swap(hitch)) => hints.push(key(buttons::A, &format!("hitch {}", hitch.name()))),
        None => {}
    }
    match river::offer(world) {
        Some(river::Offer::Repair(price)) => hints.push(key(buttons::A, &format!("fix bridge ${price}"))),
        Some(river::Offer::Poor(short)) => hints.push(note(&format!("bridge: short ${short}"))),
        None => {}
    }
    let at_sign = match station::next(world) {
        Some(crate::Item::StationCar2) => "car 2",
        Some(crate::Item::StationCar3) => "car 3",
        _ => "station",
    };
    match station::offer(world) {
        Some(station::Offer::Buy(price)) => hints.push(key(buttons::A, &format!("buy {at_sign} ${price}"))),
        Some(station::Offer::Poor(short)) => hints.push(note(&format!("{at_sign}: short ${short}"))),
        Some(station::Offer::Roped(item)) => hints.push(note(&crate::roped::hint(world, item))),
        None => {}
    }
    if station::in_zone(world) && hints.is_empty() && cow::led_load(world).is_none() {
        hints.push(note(&format!("car {}/{}", station::load(world), station::capacity(world))));
        // No charcoal, no train for the car (M20).
        if station::coal(world) == 0 {
            hints.push(note("no coal"));
        } else {
            hints.push(train_due(world));
            hints.push(note(&format!("coal {}", station::coal(world))));
        }
        if station::load(world) > 0 && station::shippable(world) == 0 {
            hints.push(note("deck full"));
        }
    }
    match mill::offer(world) {
        Some(station::Offer::Buy(price)) => hints.push(key(buttons::A, &format!("buy mill ${price}"))),
        Some(station::Offer::Poor(short)) => hints.push(note(&format!("mill: short ${short}"))),
        Some(station::Offer::Roped(item)) => hints.push(note(&crate::roped::hint(world, item))),
        None => {}
    }
    if mill::in_zone(world) && hints.is_empty() && cow::led_load(world).is_none() {
        hints.push(note(&format!("river {}/{}", mill::river(world) + crate::boom::logs(world), mill::capacity(world))));
    }
    if cabin::in_zone(world) && hints.is_empty() && cow::led_load(world).is_none() {
        hints.push(cabin_needs(world));
    }
    if let Some(which) = kiln::at(world)
        && cow::led_load(world).is_none()
        && hints.is_empty()
    {
        match kiln::offer(world) {
            Some(kiln::Offer::Bags(count)) => hints.push(key(buttons::A, &format!("take charcoal {count}"))),
            Some(kiln::Offer::Stock) if !kiln::from_stock_picks(world, which).is_empty() => {
                hints.push(key(buttons::A, "load from stock"));
            }
            _ => {}
        }
        hints.push(kiln_status(world, which, !hints.is_empty()));
    }
    if cabin::at_door(world) {
        hints.push(if crate::clock::can_sleep(world) { key(buttons::A, "sleep") } else { note("sleep after dusk") });
    }
    if crate::boom::on_landing(world) && hints.is_empty() {
        let landing = crate::boom::logs(world);
        hints.push(note(&format!("landing {landing}/{}", crate::boom::capacity(world))));
        if world.mill.as_ref().is_some_and(|mill| !mill.afloat.is_empty()) {
            hints.push(note(&format!("afloat {}", crate::mill::river(world))));
        }
    }
    if crate::log_deck::on_deck(world) && hints.is_empty() {
        let deck = crate::log_deck::logs(world);
        hints.push(note(&format!("log deck {deck}/{}", crate::log_deck::capacity(world))));
    }
    if let Some(store) = menu::at_hand(world) {
        hints.push(key(buttons::A, store.sign()));
    }
    if planting::chop_target(world).is_some() {
        hints.push(key(buttons::A, "chop sapling"));
    }
    if crate::grinding::target(world).is_some() {
        hints.push(key(buttons::A, "grind stump"));
    }
    // What stands behind a decoration that has `a` first is not named (D120).
    if first.is_some() {
        hints.truncate(its);
    }
    // An open gate farther ahead or not clear (D120), when nothing else wants
    // `a`: a truck parked in the gateway is still boarded, and wood lying in it
    // lifted.
    let at_open = gate::later(world);
    if let Some(gate) = at_open {
        let hint = gate_hint(world, gate);
        let clear = hint.key.is_some();
        hints.push(hint);
        if clear {
            hints.push(key("hold {a}", LIFT));
        }
    }
    // Water ahead with the rod (D101), when nothing else wants `a`.
    let free = at_open.is_none() && !felling::wanted(world);
    let casting = free && hints.iter().all(|hint| hint.key.is_none()) && crate::fishing::spot(world).is_some();
    if casting {
        hints.push(key(buttons::A, "cast"));
    }
    // A path ahead (D90), lifted only when nothing else wants `a`.
    let lifting = free && hints.iter().all(|hint| hint.key.is_none()) && crate::decor::faced_flat(world).is_some();
    if lifting {
        hints.push(key("hold {a}", "pick up path"));
    }
    // A cast and a path take `a` before a sapling does, and water and a path
    // take none anyway.
    if free && !casting && !lifting && let Some(spot) = planting::spot(world) {
        hints.push(match spot.refused {
            None => key(buttons::A, &match spot.plant {
                planting::Plant::Pine => format!("plant {}", world.saplings),
                planting::Plant::Acorn => format!("plant acorn {}", world.acorns),
                planting::Plant::Maple => format!("plant maple {}", world.maples),
            }),
            Some(Refusal::Frozen) => note("ground too hard to plant"),
            Some(Refusal::Hills) => note("acorn: where a giant stood"),
            Some(Refusal::FarBank) => note("maple: on the far bank"),
            Some(Refusal::Standing) => note("step back to plant"),
            Some(Refusal::Ground) => note("plant on grass"),
            Some(Refusal::Roped) => note("roped off for a building"),
            Some(Refusal::Taken { .. }) => note("cell taken"),
            Some(Refusal::Trunk { .. }) => note("wood in the way"),
            Some(Refusal::Cow) => note("cow in the way"),
            Some(Refusal::Truck) if truck::near_cell(world, spot.cell) => note("truck in the way"),
            Some(Refusal::Truck) => note("tractor in the way"),
        });
    }
    if let Some(log) = cow::led_load(world) {
        if haul::put_spot(world).is_some_and(|spot| haul::put_blocker(world, &spot).is_none()) {
            hints.push(key(buttons::B, "put down"));
        }
        if hints.is_empty() {
            hints.push(note(&format!("hauling {} m", crate::bucking::meters_text(log.half_meters))));
        }
    } else if cow::can_let_go(world) {
        // On closed-in ground she grazes (D121).
        let shut_in = world.cow.as_ref().is_some_and(|cow| cow.shut_in);
        hints.push(key(buttons::B, if shut_in { GRAZE } else { "let go" }));
    }
    if crate::trailer::roll_spot(world).is_some() {
        hints.push(if crate::trailer::roll_spots(world).is_empty() { note("no room to roll off") } else { key(buttons::B, "roll off") });
    }
    if let Some((_, clear)) = crate::jinker::roll_spot(world) {
        hints.push(if clear { key(buttons::B, "roll off giant") } else { note("no room to roll off") });
    }
    // At a lot roped off for a building bought (D100): what to clear first.
    if hints.is_empty()
        && let Some(item) = crate::roped::near(world)
    {
        hints.push(note(&crate::roped::hint(world, item)));
    }
    // By a building's site, bought and still going up: when it stands.
    if hints.is_empty() && crate::shed::near_site(world) {
        hints.push(note("shed stands by morning"));
    }
    if hints.is_empty() && crate::barn::near_site(world) {
        hints.push(note("barn stands by morning"));
    }
    planter_hints(world, &mut hints);
    road(world, &mut hints);
    keep_let_go(world, &mut hints);
    hints
}

/// The words for holding `a` at a good set down.
const LIFT: &str = "pick up";

/// The words for letting go of the cow where she grazes (D121).
const GRAZE: &str = "graze here";

/// What `a` does at gate `index` (D120): opens it, or shuts it, or why not.
fn gate_hint(world: &World, index: usize) -> Hint {
    if !world.yard.placed[index].open {
        return key(buttons::A, "open gate");
    }
    match gate::refusal(world, index) {
        Some(why) => note(why.hint()),
        None => key(buttons::A, "shut gate"),
    }
}

/// Leading the cow where the line would not fit, `graze here` is said shorter
/// (D121). At a gate (D120) every tap is named, and the way to let go of her,
/// which is what the logger led her into the pen for: where the line is too long
/// lifting the gate goes first, and then what is only said.
fn keep_let_go(world: &World, hints: &mut Vec<Hint>) {
    if line(hints).len() >= COLUMNS
        && let Some(graze) = hints.iter_mut().find(|hint| hint.text == GRAZE)
    {
        *graze = key(buttons::B, "let go");
    }
    if gate::at_hand(world).is_none() {
        return;
    }
    if line(hints).len() >= COLUMNS {
        hints.retain(|hint| hint.text != LIFT);
    }
    while line(hints).len() >= COLUMNS
        && let Some(said) = hints.iter().rposition(|hint| hint.key.is_none())
    {
        hints.remove(said);
    }
}

/// Leading the cow with the seed planter (D73): Shift's row first, with how
/// many saplings are in hand, or that there are none; while a row is planted,
/// that alone.
fn planter_hints(world: &World, hints: &mut Vec<Hint>) {
    let planter = world.cow.as_ref().is_some_and(|cow| cow.led && cow.hitch == cow::Hitch::Planter);
    if !planter || world.carry.is_some() || world.arms.is_some() {
        return;
    }
    let rowing = world.cow.as_ref().is_some_and(|cow| cow.row.is_some());
    if rowing {
        // Planting, only the row: the arrows and the rest wait for Shift.
        hints.clear();
        hints.push(note(&format!("planting, {} left", world.saplings)));
    } else if crate::seasons::frozen(world) {
        say_if_it_fits("ground too hard to plant", hints);
    } else if crate::planter::can_row(world) {
        hints.insert(0, key(buttons::SHIFT, &format!("row {}", world.saplings)));
        keep_let_go(world, hints);
        // The row first; what follows it goes while the bar would overflow.
        while hints.len() > 1 && line(hints).len() >= COLUMNS {
            hints.pop();
        }
    } else {
        say_if_it_fits("no saplings", hints);
    }
}

/// Says `words` after the rest where the bar has room for them: a key, the one
/// that lets go of the cow among them, is never dropped for what is only said
/// (D121).
fn say_if_it_fits(words: &str, hints: &mut Vec<Hint>) {
    hints.push(note(words));
    if hints.len() > 1 && line(hints).len() >= COLUMNS {
        hints.pop();
    }
}

/// Why a good carried would not stand where its ghost shows (D70).
fn set_down_refused(why: crate::decor::Refusal) -> &'static str {
    use crate::decor::Refusal;
    match why {
        Refusal::Ground => "not on this ground",
        Refusal::Taken { .. } => "cell taken",
        Refusal::KeepClear => "keep this clear",
        Refusal::Stump => "stump in the way",
        Refusal::Trunk { .. } => "wood in the way",
        Refusal::Cow => "cow in the way",
        Refusal::Truck => "vehicle in the way",
        Refusal::Animal => "animal in the way",
    }
}

/// In the tractor, the keys of what it carries on each end (D58, D60, D64),
/// `a`'s for the front's and Shift's for the rear's: near the barn's apron,
/// the swap to the next attachment owned, or what to let go of first; else
/// the head's, the trailer's, the grapple's, the processor's or the grinder's.
fn attachment_hints(world: &World, hints: &mut Vec<Hint>) {
    use crate::tractor::{self, Attachment, End};
    let Some(tractor) = tractor::driven(world) else { return };
    let barn = tractor::at_barn(world);
    for end in End::BOTH {
        let on = tractor.on(end);
        if barn && let Some(next) = tractor::next(world, end) {
            hints.push(if tractor::holding(world, end) > 0 {
                note(if on.is_some_and(Attachment::towed) { "unload to swap" } else { "let go to swap" })
            } else {
                match (next, on) {
                    (Some(next), _) => key(end.key(), next.name()),
                    (None, Some(on)) => key(end.key(), &format!("{} off", on.name())),
                    (None, None) => continue,
                }
            });
            continue;
        }
        // A shut gate ahead comes before what the front carries, and an open
        // one after it (D120).
        if end == End::Front
            && let Some(gate) = gate::shut_ahead(world)
        {
            hints.push(gate_hint(world, gate));
            continue;
        }
        let before = hints.len();
        match on {
            Some(Attachment::Head) => {
                if tractor::target(world).is_some_and(|index| world.trees[index].giant) {
                    hints.push(note(crate::giants::Refusal::Grip.hint()));
                } else if let Some(ghost) = felling::ghost(world) {
                    hints.push(if ghost.blocked.is_some() { note("blocked: fell another way") } else { key(end.hold(), "fell") });
                }
            }
            Some(Attachment::Trailer) => trailer_hints(world, end, hints),
            Some(Attachment::Jinker) => jinker_hints(world, end, hints),
            Some(Attachment::Grapple) => grapple_hints(world, end, hints),
            Some(Attachment::Processor) if crate::processor::at_hand(world).is_some() => {
                hints.push(key(end.key(), "process"));
            }
            Some(Attachment::Processor) if crate::processor::giant_at_hand(world).is_some() => {
                hints.push(note(&crate::giants::Refusal::Shed.hint_in(world)));
            }
            Some(Attachment::Grinder) if tractor::grind_target(world).is_some() => hints.push(key(end.hold(), "grind")),
            _ => {}
        }
        if end == End::Front
            && hints.len() == before
            && let Some(gate) = gate::open_ahead(world, &world.prev_input)
        {
            hints.push(gate_hint(world, gate));
        }
    }
}

/// The grapple's key (D60): what a fresh press of `end`'s does with it.
fn grapple_hints(world: &World, end: crate::tractor::End, hints: &mut Vec<Hint>) {
    use crate::grapple::{self, Offer};
    let Some(offer) = grapple::offer(world) else {
        // A beam held, away from the truck and the rack (D87).
        if grapple::on(world) && grapple::held(world).is_some_and(crate::shed::is_beam) {
            hints.push(note("beam: truck or rack"));
        }
        return;
    };
    let held = grapple::held(world).map_or(0, |piece| piece.half_meters);
    hints.push(match offer {
        Offer::Grip(index) if crate::wood::too_big(&world.trunks[index]) => note(&crate::giants::Refusal::Jinker.hint_in(world)),
        Offer::Grip(_) => key(end.key(), "grip"),
        Offer::Stock => deliver_with(world, held, end.key()),
        Offer::Car => load_car_with(world, end.key()),
        Offer::Mill => into_river_with(world, 1, end.key()),
        Offer::Cabin => cabin_with(world, grapple::held(world).into_iter().cloned().collect::<Vec<_>>().as_slice(), end.key()),
        Offer::Kiln => match kiln::at(world) {
            Some(which) => kiln_with(world, which, grapple::held(world).into_iter().cloned().collect::<Vec<_>>().as_slice(), end.key()),
            None => return,
        },
        Offer::Truck if held > world.tuning.truck.bed_half_meters => note("too long for truck"),
        Offer::Truck => {
            let (load, capacity) = (world.truck.as_ref().map_or(0, truck::loads), truck::capacity(world));
            if truck::full(world) {
                note(&format!("truck full {load}/{capacity}"))
            } else {
                key(end.key(), &format!("load truck {load}/{capacity}"))
            }
        }
        Offer::SetDown if grapple::drop_spot(world).is_some_and(|spot| haul::put_blocker(world, &spot).is_none()) => {
            key(end.key(), "set down")
        }
        Offer::SetDown => note("no room to set down"),
        Offer::Rack if grapple::held(world).is_none() => key(end.key(), "take beam"),
        Offer::Rack if crate::shed::beams(world) >= crate::shed::RACK => note("rack full"),
        Offer::Rack => key(end.key(), "rack beam"),
    });
}

/// The trailer's keys (D58), on `end`: unloading in the drop zone, the winch
/// at a log, and the load.
fn trailer_hints(world: &World, end: crate::tractor::End, hints: &mut Vec<Hint>) {
    let trailer = world.trailer.as_ref();
    let count = trailer.map_or(0, |trailer| trailer.load.len());
    let capacity = world.tuning.trailer.capacity;
    if trailer.is_none() {
        return;
    }
    if count > 0 && crate::trailer::at_car(world) {
        hints.push(unload_car_with(world, count, end.key()));
    } else if count > 0 && crate::trailer::at_mill(world) {
        hints.push(into_river_with(world, count, end.key()));
    } else if count > 0 && crate::trailer::at_cabin(world) {
        let load = trailer.map_or(&[][..], |trailer| &trailer.load[..]);
        hints.push(cabin_with(world, load, end.key()));
    } else if count > 0
        && let Some(which) = crate::trailer::at_kiln(world)
    {
        let load = trailer.map_or(&[][..], |trailer| &trailer.load[..]);
        hints.push(kiln_with(world, which, load, end.key()));
    } else if count > 0 && crate::trailer::in_zone(world) {
        let load = trailer.map_or(&[][..], |trailer| &trailer.load[..]);
        hints.push(unload_with(world, load, 0, end.key()));
    } else if let Some(index) = crate::trailer::target(world) {
        hints.push(if crate::wood::too_big(&world.trunks[index]) {
            note(&crate::giants::Refusal::Jinker.hint_in(world))
        } else if crate::trailer::full(world) {
            note(&format!("trailer full {count}/{capacity}"))
        } else {
            key(end.hold(), &format!("winch {count}/{capacity}"))
        });
    } else if count > 0 {
        hints.push(note(&format!("load {count}/{capacity}")));
    }
}

/// The jinker's key (D87), on `end`: the winch at a giant's butt, refused
/// with one on, and the giant's length while it is on.
fn jinker_hints(world: &World, end: crate::tractor::End, hints: &mut Vec<Hint>) {
    let Some(jinker) = world.jinker.as_ref() else { return };
    let on = jinker.log.as_ref().map(|log| crate::bucking::meters_text(log.half_meters));
    if on.is_some() && crate::shed::in_bay(world) {
        hints.push(if crate::shed::in_cradle(world).is_some() {
            note("cradle full")
        } else {
            key(end.key(), "into cradle")
        });
        return;
    }
    match (crate::jinker::target(world), on) {
        (Some(_), Some(_)) => hints.push(note("jinker full")),
        (Some(_), None) => hints.push(key(end.hold(), "winch giant")),
        // Near the bay but not lined up in it, or near a giant's log but not
        // at its butt (D89).
        (None, Some(_)) if crate::shed::near_bay(world) && !crate::shed::built(world) => {
            hints.push(note("shed stands by morning"));
        }
        (None, Some(_)) if crate::shed::near_bay(world) => hints.push(note("line up along the cradle")),
        (None, Some(meters)) => hints.push(note(&format!("giant {meters} m"))),
        (None, None) if crate::jinker::near_log(world) => hints.push(note("back up to its butt")),
        (None, None) => {}
    }
}

/// At the wheel in town (D104): the stop the truck stands at, by whose home
/// it is; the arrows that drive it, and down the lane near its head; `b`
/// out; and home off the street's east end.
fn town_wheel(world: &World) -> Vec<Hint> {
    let Some(errand) = crate::errand::errand(world) else { return Vec::new() };
    if errand.turn.is_some() {
        return vec![note("turning round")];
    }
    let mut hints = Vec::new();
    if let Some(stop) = crate::errand::stop(world) {
        hints.push(note(&crate::errand::label(world, stop)));
    }
    let map = &world.town.map;
    let turn = crate::errand::lane_turn(map);
    let street = errand.at.1 == turn.1;
    if street {
        hints.push(key("<>", "drive"));
        if (errand.at.0 - turn.0).abs() <= crate::errand::LANE_REACH {
            hints.push(key("v", "lane"));
        }
    } else {
        hints.push(key("^v", "drive"));
    }
    hints.push(key(buttons::B, "get out"));
    if street && errand.at.0 >= crate::errand::way_in(map).0 - HOME_NEAR {
        hints.push(key(">", "home"));
    }
    hints
}

/// How near the street's east end, in pixels, the hint bar at the wheel says
/// right goes home.
const HOME_NEAR: i32 = 24;

/// What the logger holds, in words, if anything: "carrying 3 m", "carrying 2
/// Stools".
fn holding(world: &World) -> Option<String> {
    if let Some(arms) = world.arms {
        return Some(format!("carrying {}", arms.good.count_name(arms.count)));
    }
    let piece = world.carry.as_ref()?;
    Some(format!("carrying {} m", crate::bucking::meters_text(piece.half_meters)))
}

/// The hint for `a` at the truck with full hands: the bed's loads, or that it
/// is full.
fn load_truck(world: &World) -> Hint {
    let (load, capacity) = (world.truck.as_ref().map_or(0, truck::loads), truck::capacity(world));
    if truck::full(world) {
        note(&format!("truck full {load}/{capacity}"))
    } else {
        key(buttons::A, &format!("load truck {load}/{capacity}"))
    }
}

/// Near the west road's end on foot, the way to town, or what to leave first
/// (D46).
fn road(world: &World, hints: &mut Vec<Hint>) {
    if !town::near_exit(world) {
        return;
    }
    match town::burden(world) {
        Some(why) => hints.push(note(why.hint())),
        None => hints.push(key("<", "town")),
    }
}

/// The hint for `a` in the drop zone with wood to deliver: the stock's count,
/// or that it is full.
fn deliver(world: &World, half_meters: u32) -> Hint {
    deliver_with(world, half_meters, buttons::A)
}

/// `deliver`, with `key` for the press.
fn deliver_with(world: &World, half_meters: u32, key_name: &'static str) -> Hint {
    let (piled, capacity) = (warehouse::piled(world), warehouse::capacity(world));
    let (racked, slots) = (warehouse::racked(world).len() as u32, warehouse::rack_slots(world));
    if !warehouse::fits(world, half_meters) {
        note(&format!("stock full {piled}/{capacity}"))
    } else if racked < slots && warehouse::rackable(world, half_meters) {
        key(key_name, &format!("rack {racked}/{slots}"))
    } else {
        key(key_name, &format!("deliver {piled}/{capacity}"))
    }
}

/// The hint for `a` in the drop zone with the piece carried, or the sled's log.
fn deliver_put(world: &World) -> Hint {
    deliver(world, haul::put_piece(world).map_or(0, |piece| piece.half_meters))
}

/// The hint for `a` in the drop zone, driving with `count` pieces on the bed:
/// what the stock takes of them, or that it is full.
fn unload(world: &World, pieces: &[crate::Piece], goods: usize) -> Hint {
    unload_with(world, pieces, goods, buttons::A)
}

/// `unload`, with `key` for the press.
fn unload_with(world: &World, pieces: &[crate::Piece], goods: usize, key_name: &'static str) -> Hint {
    let taken = warehouse::would_take(world, pieces);
    if taken == 0 && goods == 0 {
        let (piled, capacity) = (warehouse::piled(world), warehouse::capacity(world));
        note(&format!("stock full {piled}/{capacity}"))
    } else {
        key(key_name, &format!("unload {}", taken + goods))
    }
}

/// The hint for `a` in the station's loading zone with a log to load: the
/// car's load, or that it is full (D66).
/// Charcoal into the station's coal bin (M20), with the bags in it of the
/// most, or that it is full.
fn coal_bin(world: &World, key_name: &'static str) -> Hint {
    let (bags, most) = (station::coal_bags(world), world.tuning.station.coal_bags);
    if station::coal_room(world) == 0 {
        note(&format!("coal bin full {bags}/{most}"))
    } else {
        key(key_name, &format!("coal bin {bags}/{most}"))
    }
}

fn load_car(world: &World) -> Hint {
    load_car_with(world, buttons::A)
}

/// `load_car`, with `key` for the press.
fn load_car_with(world: &World, key_name: &'static str) -> Hint {
    let (load, capacity) = (station::load(world), station::capacity(world));
    if station::room(world) == 0 {
        note(&format!("car full {load}/{capacity}"))
    } else {
        key(key_name, &format!("load car {load}/{capacity}"))
    }
}

/// The hint for `a` in the station's loading zone, driving with `count` logs:
/// what the car takes of them, or that it is full.
fn unload_car(world: &World, count: usize) -> Hint {
    unload_car_with(world, count, buttons::A)
}

/// `unload_car`, with `key` for the press.
fn unload_car_with(world: &World, count: usize, key_name: &'static str) -> Hint {
    let room = station::room(world);
    if room == 0 {
        let (load, capacity) = (station::load(world), station::capacity(world));
        note(&format!("car full {load}/{capacity}"))
    } else {
        key(key_name, &format!("load car {}", count.min(room)))
    }
}

/// The hint for `key_name` in the mill's loading zone with `count` logs to
/// send down the river: how many it takes, or that the river and the boom's
/// landing are full (D77).
fn into_river_with(world: &World, count: usize, key_name: &'static str) -> Hint {
    let room = mill::room(world);
    if room == 0 {
        note("river full")
    } else if count == 1 {
        key(key_name, "into river")
    } else {
        key(key_name, &format!("into river {}", count.min(room)))
    }
}

/// What `key_name` does with `pieces` in the cabin's zone (D79): how many of
/// them it takes, or that it needs none of their lengths.
fn cabin_with(world: &World, pieces: &[Piece], key_name: &'static str) -> Hint {
    let mut needed = cabin::needed(world);
    let mut count = 0;
    for piece in pieces {
        if let Some(index) = needed.iter().position(|&need| need == piece.half_meters) {
            needed.remove(index);
            count += 1;
        }
    }
    match (count, pieces) {
        (0, [piece]) => note(&format!("cabin needs no {} m", bucking::meters_text(piece.half_meters))),
        (0, _) => note("cabin needs none of these"),
        (1, _) => key(key_name, "fix cabin"),
        (count, _) => key(key_name, &format!("fix cabin {count}")),
    }
}

/// What `a` does with what is in the arms in the zone of the town's project
/// taken (D88): brings it, with how many parts are left, or that the project
/// needs none of it.
fn site_hint(world: &World) -> Hint {
    let name = world.projects.taken.map_or("stage", |project| project.short());
    if crate::projects::takes_from_hands(world) {
        let left = crate::projects::left(world);
        let what = if left <= 1 { format!("build {name}") } else { format!("build {name} {left} left") };
        return key(buttons::A, &what);
    }
    // The last part waits on the money for the church's bell (M18d).
    let wanted = match (&world.carry, world.arms) {
        (Some(piece), _) => crate::projects::wants_piece(world, piece),
        (None, Some(arms)) => crate::projects::wants_good(world, arms.good) > 0,
        _ => false,
    };
    if let Some(short) = crate::projects::fee_short(world)
        && wanted
    {
        return note(&format!("bell: short ${short}"));
    }
    match &world.carry {
        Some(piece) => note(&format!("{name} needs no {} m", bucking::meters_text(piece.half_meters))),
        None => note(&format!("{name} needs none")),
    }
}

/// What `key_name` does with `pieces` in kiln `which`'s zone (D86): how many
/// it takes, and whether that lights it, or why it takes none.
fn kiln_with(world: &World, which: kiln::Which, pieces: &[Piece], key_name: &'static str) -> Hint {
    let (count, lit) = kiln::would_take(world, which, pieces);
    if count == 0 {
        let why = pieces.first().and_then(|piece| kiln::fits(world, which, piece.half_meters).err());
        return note(&kiln_refused(world, which, why.unwrap_or(kiln::Refusal::Full)));
    }
    let what = if lit { "light kiln" } else { "load kiln" };
    match count {
        1 => key(key_name, what),
        count => key(key_name, &format!("{what} {count}")),
    }
}

/// Why kiln `which` takes nothing, as the bar says it.
pub fn kiln_refused(world: &World, which: kiln::Which, why: kiln::Refusal) -> String {
    let spec = kiln::spec(world, which);
    match why {
        kiln::Refusal::Cabin => "kiln: fix the cabin first".to_string(),
        kiln::Refusal::Burning => "kiln burning till dawn".to_string(),
        kiln::Refusal::Length => format!(
            "kiln: {} m or less, fuel {} m+",
            bucking::meters_text(spec.short),
            bucking::meters_text(spec.fuel)
        ),
        kiln::Refusal::Fuelled => format!("kiln has its fuel: {} m or less", bucking::meters_text(spec.short)),
        kiln::Refusal::Full => "kiln wood full: fuel it".to_string(),
        kiln::Refusal::Nothing => "nothing in stock fits".to_string(),
    }
}

/// What kiln `which` holds and still takes: "kiln: fuel 2 m+, wood 1.5/4 m",
/// or `short`, after a key's hint, "no fuel, wood 1.5/4 m".
pub fn kiln_status(world: &World, which: kiln::Which, short: bool) -> Hint {
    let kiln = world.kilns.of(which);
    if !kiln::works(world, which) {
        return note(&kiln_refused(world, which, kiln::Refusal::Cabin));
    }
    if kiln.burning {
        return note(&kiln_refused(world, which, kiln::Refusal::Burning));
    }
    let spec = kiln::spec(world, which);
    let wood = format!("wood {}/{} m", bucking::meters_text(kiln.charged()), bucking::meters_text(spec.charge));
    match (kiln.fuel.is_some(), short) {
        (true, true) => note(&wood),
        (true, false) => note(&format!("kiln: {wood}")),
        (false, true) => note(&format!("no fuel, {wood}")),
        (false, false) => note(&format!("kiln: fuel {} m+, {wood}", bucking::meters_text(spec.fuel))),
    }
}

/// What the cabin still needs, by length: "cabin 2x4 3x2.5 3x1.5 m".
pub fn cabin_needs(world: &World) -> Hint {
    let mut text = String::from("cabin");
    let needed = cabin::needed(world);
    let mut index = 0;
    while index < needed.len() {
        let length = needed[index];
        let count = needed[index..].iter().take_while(|&&need| need == length).count();
        text.push_str(&format!(" {count}x{}", bucking::meters_text(length)));
        index += count;
    }
    text.push_str(" m");
    note(&text)
}

/// When the next train north comes for the car's logs.
fn train_due(world: &World) -> Hint {
    match station::due(world) {
        0 => note("train coming"),
        steps => note(&format!("train {}", station::clock_text(steps))),
    }
}

/// The gap between hints: two spaces, or a single space when that is too
/// long for the bar (D81).
pub fn gap(hints: &[Hint]) -> &'static str {
    BAR.gap_of(hints)
}

/// The bar's line as plain text, keys and words, as it is drawn at the
/// keyboard.
pub fn line(hints: &[Hint]) -> String {
    BAR.line(hints, Device::Keyboard)
}

/// The bar, in screen space after the camera is put back: a band of ink and the
/// hints on it, each key in yellow and its words in cream. Nothing when there is
/// nothing to do or the hints are off.
pub fn draw(world: &World, d: &mut DrawList) {
    crate::tips::draw(world, d);
    crate::lessons::draw_line(world, d);
    if !world.tuning.hud.hints {
        return;
    }
    BAR.draw(&hints(world), d);
}
