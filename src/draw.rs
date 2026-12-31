//! The world's frame, in the order it is drawn: the ground and the glints on its
//! water (D51); every shadow in one
//! `Blend::Darker` run, so two that overlap darken once (D20); what lies flat on
//! the ground, the trunks, the woodpile and the ghosts' light; then every
//! standing sprite sorted by the y of its foot, so what is nearer the bottom of
//! the screen is in front, and the logger's cap over a tree that hides them;
//! then the ghosts' outlines, the birds in flight, the smoke, the wind's
//! leaves and streaks (D71) and the night's light over the figures;
//! the debug layer; and last, in screen space, the menu, the map screen (D52)
//! and the hint bar.
//! In town (D46) the world is the town's own frame, `town::draw`, under the
//! same light, menu and hint bar, with the talk box (D54) over the menu.
//!
//! Each system draws its own parts; this module only puts them in order.

use engine::prelude::*;

use crate::{
    World, animals, bucking, camera, clock, cow, decor, felling, folk, haul, hud, menu, overview, planting, player, rail, river,
    barn, grapple, smoke, station, town, tractor, trailer, trees, truck, truck_trailer, warehouse, water, wind, wood,
};

/// A sprite of the world, sorted with the rest by the y of its foot.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Thing {
    Warehouse,
    Stump(usize),
    Sapling(usize),
    Tree(usize),
    Cow,
    Truck,
    /// The truck's small trailer (D67).
    TruckTrailer,
    /// The barn or its site (D56).
    Barn,
    /// The saw shed or its site, and its cradle with any giant in it (D87).
    Shed,
    Cradle,
    /// The tractor (D56).
    Tractor,
    /// Its trailer (D58).
    Trailer,
    /// Its jinker, with any giant's log on it (D87).
    Jinker,
    /// An animal on the ground: an index into the wildlife's animals.
    Animal(usize),
    Player,
    /// A car of the train or a signal: an index into `rail::drawables`.
    Rail(usize),
    /// The sign at the broken bridge (D47).
    Sign,
    /// The rail station's sign, depot and car on its siding (D66).
    StationSign,
    StationHouse,
    StationCar(usize),
    MillSign,
    Mill,
    /// The cabin on the far bank, and the logs piled beside it (D79).
    Cabin,
    CabinPile,
    /// A kiln and the bags waiting beside it (D86).
    Kiln(crate::kiln::Which),
    /// A good set down on the homestead (D70): an index into its decorations.
    Decor(usize),
    /// The far post and the swung leaf of a gate open to the side (D120).
    GateLeaf(usize),
    /// A felled tree coming down (D112): an index into `fx.falls`.
    Fall(usize),
    /// The push mower and the riding mower (D91).
    PushMower,
    RidingMower,
}

/// The world where the logger is, at home or in town, seen from its camera with
/// its light on it and nothing in screen space: the frame's, and what the
/// window of the menu Esc opens shows (`esc_menu`).
pub fn outside(world: &World, d: &mut DrawList) {
    d.clear(world.tuning.bg_color);
    d.camera(world.camera);
    if town::here(world) {
        town::draw(world, d);
        crate::fx::draw_over(world, d);
        crate::fishing::draw(world, d);
        crate::nature::draw_air(world, town::map(world), &world.town.pines, d);
        wind::draw(world, town::map(world), &world.town.pines, d);
        crate::seasons::draw_weather(world, d);
        crate::seasons::draw_turn(world, d);
        clock::draw_lights(world, d);
        crate::nature::draw_glows(world, town::map(world), d);
        return;
    }
    let view = camera::view(world.camera);
    ground(world, view, d);
    let things = things(world, view);
    figures(world, &things, d);
    if !decor::seated(world) && hidden(world, &things) {
        crate::seasons::dressed(world, d, |d| player::draw_cap(&world.player, &world.tuning, d));
    }
    felling::draw(world, d);
    bucking::draw(world, d);
    haul::draw(world, d);
    trailer::draw_over(world, d);
    crate::jinker::draw_over(world, d);
    grapple::draw_over(world, d);
    planting::draw_ghost(world, d);
    decor::draw_ghost(world, d);
    crate::fishing::draw(world, d);
    crate::fx::draw_over(world, d);
    animals::draw_flying(world, view, d);
    smoke::draw(world, d);
    crate::kiln::draw_smoke(world, d);
    crate::nature::draw_air(world, &world.map, &world.trees, d);
    wind::draw(world, &world.map, &world.trees, d);
    crate::seasons::draw_weather(world, d);
    crate::seasons::draw_turn(world, d);
    clock::draw_lights(world, d);
    crate::nature::draw_glows(world, &world.map, d);
}

/// The whole frame.
pub fn world(world: &World, d: &mut DrawList) {
    outside(world, d);
    if town::here(world) {
        player::draw_debug(&world.player, d);
        d.camera(vec2(0.0, 0.0));
        clock::draw_sky(world, d);
        crate::fishing::draw_card(world, d);
        crate::fx::draw_pay(world, d);
        menu::draw(world, d);
        crate::fx::draw_coins(world, d);
        crate::ending::draw_foot(world, d);
        folk::draw_talk(world, d);
        crate::book::draw_find(world, d);
        overview::draw(world, d);
        crate::ending::draw(world, d);
        hud::draw(world, d);
        return;
    }
    crate::lessons::draw_marker(world, d);
    debug(world, camera::view(world.camera), d);
    d.camera(vec2(0.0, 0.0));
    clock::draw_sky(world, d);
    crate::glass::draw(world, d);
    crate::fishing::draw_card(world, d);
    crate::fx::draw_pay(world, d);
    menu::draw(world, d);
    crate::fx::draw_coins(world, d);
    crate::book::draw_find(world, d);
    overview::draw(world, d);
    hud::draw(world, d);
}

/// The map, the glints on its water (D51), the drop zone, the shadows, and what
/// lies flat on the ground under every figure.
fn ground(world: &World, view: Rect, d: &mut DrawList) {
    // The ground in its season's colors (D96), and fall's puddles on it.
    let season = crate::seasons::now(world);
    crate::seasons::graded(d, crate::seasons::ground_grade(season), crate::seasons::GROUND_LAYER_TAG, |d| {
        d.tiles(&world.map).tag("map", 0);
        water::draw(world, &world.map, view, d);
        crate::lawn::draw(world, view, d);
    });
    crate::seasons::draw_puddles(world, &world.map, view, d);
    crate::seasons::draw_tufts(world, &world.map, view, d);
    crate::nature::draw_ground(world, &world.map, &world.trees, view, d);
    warehouse::draw_zone(world, d);
    crate::workshop::draw_zone(world, d);
    crate::shed::draw_zone(world, d);
    crate::roped::draw(world, d);
    crate::fx::draw_marks(world, view, d);
    warehouse::draw_shadow(world, d);
    barn::draw_shadow(world, d);
    crate::shed::draw_shadow(world, d);
    station::draw_shadow(world, d);
    crate::mill::draw_shadow(world, d);
    crate::cabin::draw_shadow(world, d);
    crate::kiln::draw_shadow(world, d);
    trees::draw_shadows(&world.trees, &world.stumps, &world.map, view, d);
    planting::draw_shadows(world, view, d);
    decor::draw_shadows(world, view, d);
    wood::draw_shadows(&world.trunks, &world.fx, &world.map, view, d);
    cow::draw_shadow(world, d);
    truck::draw_shadow(world, d);
    truck_trailer::draw_shadow(world, d);
    tractor::draw_shadow(world, d);
    trailer::draw_shadow(world, d);
    crate::jinker::draw_shadow(world, d);
    crate::mower::draw_shadow(world, d);
    animals::draw_shadows(world, view, d);
    rail::draw_shadows(world, view, d);
    if !truck::riding(world) && !decor::seated(world) {
        player::draw_shadow(&world.player, d);
    }
    wood::draw(&world.trunks, &world.fx, &world.map, view, d);
    crate::fx::draw_ground(world, view, d);
    warehouse::draw_pile(world, d);
    station::draw_ground(world, d);
    crate::log_deck::draw_ground(world, d);
    crate::mill::draw_ground(world, view, d);
    crate::boom::draw_ground(world, d);
    crate::cabin::draw_ground(world, d);
    crate::kiln::draw_ground(world, d);
    cow::draw_ground(world, d);
    trailer::draw_ground(world, d);
    crate::jinker::draw_ground(world, d);
    truck_trailer::draw_ground(world, d);
    grapple::draw_ground(world, d);
    felling::draw_ground(world, d);
    haul::draw_ground(world, d);
    planting::draw_ground(world, d);
    decor::draw_ground(world, d);
}

/// The standing sprites that may show in `view`, each with the y of its foot,
/// in the order they are drawn.
fn things(world: &World, view: Rect) -> Vec<(i32, Thing)> {
    let mut things: Vec<(i32, Thing)> = Vec::new();
    things.push((world.warehouse_base().y as i32, Thing::Warehouse));
    for (index, tree) in world.trees.iter().enumerate() {
        let root = trees::root(&world.map, tree);
        if trees::tree_may_show(tree, root, view) {
            things.push((root.y as i32, Thing::Tree(index)));
        }
    }
    for (index, fall) in world.fx.falls.iter().enumerate() {
        if crate::fx::may_show(fall, view) {
            things.push((crate::fx::foot(fall), Thing::Fall(index)));
        }
    }
    for (index, stump) in world.stumps.iter().enumerate() {
        let root = trees::stump_root(&world.map, stump);
        if trees::may_show(root, view) {
            things.push((root.y as i32, Thing::Stump(index)));
        }
    }
    for (index, young) in world.planted.iter().enumerate() {
        let root = planting::root(&world.map, young);
        if trees::may_show(root, view) {
            things.push((root.y as i32, Thing::Sapling(index)));
        }
    }
    if let Some(cow) = &world.cow {
        things.push((cow.at().1, Thing::Cow));
    }
    for (foot, index) in animals::standing(world, view) {
        things.push((foot, Thing::Animal(index)));
    }
    if let Some(truck) = &world.truck {
        things.push((truck::foot(truck), Thing::Truck));
    }
    if let Some(trailer) = &world.truck_trailer {
        things.push((truck_trailer::foot(trailer), Thing::TruckTrailer));
    }
    if let Some(tractor) = &world.tractor {
        things.push((tractor::foot(tractor), Thing::Tractor));
    }
    if let Some(trailer) = &world.trailer {
        things.push((trailer::foot(trailer, world.tuning.trailer.span), Thing::Trailer));
    }
    if let Some(jinker) = &world.jinker {
        things.push((crate::jinker::foot(jinker), Thing::Jinker));
    }
    if let Some(push) = &world.mowers.push {
        things.push((crate::mower::push_foot(push), Thing::PushMower));
    }
    if let Some(riding) = &world.mowers.riding {
        things.push((crate::mower::riding_foot(riding), Thing::RidingMower));
    }
    if let Some(foot) = barn::foot(world) {
        things.push((foot, Thing::Barn));
    }
    if let Some(foot) = crate::shed::foot(world) {
        things.push((foot, Thing::Shed));
    }
    if let Some(foot) = crate::shed::cradle_foot(world) {
        things.push((foot, Thing::Cradle));
    }
    if let Some(foot) = river::sign_foot(world) {
        things.push((foot, Thing::Sign));
    }
    if let Some(foot) = station::sign_foot(world) {
        things.push((foot, Thing::StationSign));
    }
    if let Some(foot) = crate::mill::sign_foot(world) {
        things.push((foot, Thing::MillSign));
    }
    if let Some(foot) = crate::mill::foot(world) {
        things.push((foot, Thing::Mill));
    }
    if let Some((house, pile)) = crate::cabin::feet(world) {
        things.push((house, Thing::Cabin));
        if let Some(pile) = pile {
            things.push((pile, Thing::CabinPile));
        }
    }
    for (foot, which) in crate::kiln::feet(world) {
        things.push((foot, Thing::Kiln(which)));
    }
    if let Some((house, cars)) = station::feet(world) {
        things.push((house, Thing::StationHouse));
        for (index, car) in cars.into_iter().enumerate() {
            things.push((car, Thing::StationCar(index)));
        }
    }
    for (index, placed) in world.yard.placed.iter().enumerate() {
        // A path (D90) is its cells' ground, drawn with the map.
        if decor::may_show(&world.map, placed, view) && !crate::garden::flat(placed.good) {
            things.push((decor::base(&world.map, placed).y as i32, Thing::Decor(index)));
            if let Some(foot) = crate::gate::leaf_foot(&world.map, placed) {
                things.push((foot, Thing::GateLeaf(index)));
            }
        }
    }
    if let Some(seat) = decor::sitting(world) {
        things.push((seat.foot, Thing::Player));
    } else if !truck::riding(world) {
        things.push((world.player.feet().y as i32, Thing::Player));
    }
    for (index, (foot, at, ..)) in rail::drawables(world).into_iter().enumerate() {
        let tall = (foot as f32 - at.y).max(0.0);
        if Rect::new(at.x - 10.0, foot as f32 - tall - 32.0, 30.0, tall + 36.0).overlaps(view) {
            things.push((foot, Thing::Rail(index)));
        }
    }
    things.sort();
    things
}

/// Whether a tree drawn after the logger covers the middle row of their head
/// from side to side, which hides them, so their cap is drawn over it. A head
/// only partly behind a tree shows itself, so it gets no cap.
fn hidden(world: &World, things: &[(i32, Thing)]) -> bool {
    let head = player::head(&world.player, &world.tuning).center();
    let across = [head - vec2(3.0, 0.0), head, head + vec2(3.0, 0.0)];
    let mut behind = false;
    let mut hidden = false;
    for (_, thing) in things {
        match thing {
            Thing::Player => behind = true,
            Thing::Tree(index) if behind => {
                let tree = &world.trees[*index];
                hidden |= across.iter().all(|&at| trees::hides(&world.map, tree, at));
            }
            _ => {}
        }
    }
    hidden
}

/// The standing sprites, in order.
fn figures(world: &World, things: &[(i32, Thing)], d: &mut DrawList) {
    for &(_, thing) in things {
        match thing {
            Thing::Warehouse => warehouse::draw(world, d),
            Thing::Stump(index) => trees::draw_stump(&world.stumps[index], &world.map, d),
            Thing::Sapling(index) => planting::draw(&world.planted[index], world, d),
            Thing::Tree(index) => {
                let tree = &world.trees[index];
                trees::draw(tree, &world.map, wind::leans(world, &world.map, tree), crate::seasons::now(world), d)
            }
            Thing::Fall(index) => crate::fx::draw_fall(world, index, d),
            Thing::Cow => cow::draw(world, d),
            Thing::Truck => truck::draw(world, d),
            Thing::TruckTrailer => truck_trailer::draw(world, d),
            Thing::Tractor => tractor::draw(world, d),
            Thing::PushMower => crate::mower::draw_push(world, d),
            Thing::RidingMower => crate::mower::draw_riding(world, d),
            Thing::Trailer => trailer::draw(world, d),
            Thing::Jinker => crate::jinker::draw(world, d),
            Thing::Barn => barn::draw(world, d),
            Thing::Shed => crate::shed::draw(world, d),
            Thing::Cradle => crate::shed::draw_cradle(world, d),
            Thing::Animal(index) => animals::draw(world, index, d),
            Thing::Rail(index) => rail::draw_one(world, index, d),
            Thing::Sign => river::draw_sign(world, d),
            Thing::StationSign => station::draw_sign(world, d),
            Thing::StationHouse => station::draw_house(world, d),
            Thing::StationCar(index) => station::draw_car(world, index, d),
            Thing::MillSign => crate::mill::draw_sign(world, d),
            Thing::Mill => crate::mill::draw_house(world, d),
            Thing::Cabin => crate::cabin::draw_house(world, d),
            Thing::CabinPile => crate::cabin::draw_pile(world, d),
            Thing::Kiln(which) => crate::kiln::draw(world, which, d),
            Thing::Decor(index) => decor::draw(world, index, d),
            Thing::GateLeaf(index) => crate::gate::draw_leaf(world, index, d),
            Thing::Player if decor::seated(world) => {
                if let Some(seat) = decor::sitting(world) {
                    decor::draw_sitting(seat.feet, seat.facing, d);
                }
            }
            Thing::Player => {
                player::draw_tool(&world.player, &world.tuning.tools, true, d);
                haul::draw_load(world, true, d);
                crate::seasons::dressed(world, d, |d| player::draw(&world.player, &world.tuning, player::at_ease(world), crate::fx::stoop(world), d));
                player::draw_tool(&world.player, &world.tuning.tools, false, d);
                haul::draw_load(world, false, d);
            }
        }
    }
}

/// The boxes the debug layer shows.
fn debug(world: &World, view: Rect, d: &mut DrawList) {
    player::draw_debug(&world.player, d);
    felling::draw_debug(&world.player, d);
    trees::draw_debug(&world.trees, &world.map, view, d);
    cow::draw_debug(world, d);
    truck::draw_debug(world, d);
    truck_trailer::draw_debug(world, d);
    tractor::draw_debug(world, d);
    trailer::draw_debug(world, d);
    crate::jinker::draw_debug(world, d);
    animals::draw_debug(world, d);
    rail::draw_debug(world, d);
}
