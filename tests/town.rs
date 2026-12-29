//! The town (D45, D46): the west road from the yard to the map's edge, the
//! trip to town and back by walking into it, on foot only; the three
//! shopfronts, each a menu at its door of what it sells; the cow and the truck
//! bought there waiting at the road's end, and the cow led home from it; the
//! town drawn, lit at night, and out of reach of the homestead's animals.

use crate::common;

use common::{A, B, LEFT, RIGHT, at_door, draw_list, held, index_of, press, priced, walk_to, world_at};
use engine::prelude::*;
use logger::hud::{hints, line};
use logger::menu::lines;
use logger::town::{self, ARRIVE, Burden, COW_ROAD, EAST, FROM_TOWN, Place, SHOP_TAG, SIGN_TAG, TRUCK_ROAD, WEST};
use logger::warehouse::WAREHOUSE_TAG;
use logger::{Event, Facing, Good, Item, Piece, Player, Species, Store, Tab, World, camera, clock, cow};

fn bar(world: &World) -> String {
    line(&hints(world))
}

/// The steps a trip's fade takes, out and then in.
fn trip_steps(world: &World) -> u32 {
    2 * world.tuning.town.fade_steps()
}

/// The first cell of `spawn` on `map`.
fn spawn(map: &Map, spawn: &str) -> Cell {
    map.spawns_of(spawn).next().unwrap_or_else(|| panic!("the map has a `{spawn}`"))
}

/// The logger's feet, as a cell of the map they are on.
fn feet_cell(world: &World) -> Cell {
    town::map(world).cell_at(world.player.body.rect().center()).expect("on the map")
}

#[test]
fn the_west_road_runs_from_the_yard_to_the_edge_open() {
    let mut world = world_at("clearing");
    let map = world.map.clone();
    // Gravel from the yard out the west edge, two cells wide all the way: the
    // map's two pines on it and the five beside it are cleared at a new game
    // (D103), the map file keeping them so no other pine's id moved.
    for col in 0..15 {
        for row in [46, 47] {
            let kind = map.kind(Cell::new(col, row));
            assert_eq!(kind, Some("gravel"), "cell {col},{row}");
        }
    }
    let road: Vec<Cell> = logger::town::road_clear_cells(&map);
    assert!(!world.trees.iter().any(|tree| road.contains(&tree.trunk)), "a pine at the road's end");
    let file = logger::trees::from_map(&map, &mut engine::prelude::Ids::new());
    assert_eq!(file.iter().filter(|tree| road.contains(&tree.trunk)).count(), 7, "the map file keeps them");
    assert_eq!(map.spawns_of(WEST).collect::<Vec<_>>(), [Cell::new(0, 46), Cell::new(0, 47)]);
    // A walk from the door to the road's end, round what is solid, never off it
    // once on it.
    walk_to(&mut world, Cell::new(1, 47), &mut |_| {});
    assert_eq!(feet_cell(&world), Cell::new(1, 47));
    assert!(town::near_exit(&world));
    assert_eq!(bar(&world), "< town");
}

#[test]
fn walking_into_the_west_edge_fades_to_town_and_into_its_east_edge_home() {
    let mut world = world_at("west_road");
    let (day, tick) = (world.clock.day, world.clock.tick);
    let fade = world.tuning.town.fade_steps();
    // A step left puts the feet on the edge; the next sets off.
    let mut events = held(&mut world, LEFT, 12);
    assert!(events.contains(&Event::Traveled { to: Place::Town }), "{events:?}");
    assert!(town::traveling(&world) && !town::here(&world));
    // Through the fade the logger stands, whatever is held, and the bar is
    // empty; halfway, it is dark and they are in town.
    let set_off = world.town.trip.expect("the trip is under way");
    events.extend(held(&mut world, LEFT, fade - set_off));
    assert_eq!(clock::brightness(&world), 0.0);
    assert!(town::here(&world));
    assert_eq!(bar(&world), "");
    events.extend(held(&mut world, LEFT, fade + 1));
    assert!(!town::traveling(&world));
    assert_eq!(clock::brightness(&world), 1.0);
    assert_eq!(events.iter().filter(|e| matches!(e, Event::Traveled { .. })).count(), 1);
    // In town at its way in, facing into it, the view on the town's map.
    assert_eq!(feet_cell(&world), spawn(&world.town.map, ARRIVE));
    camera::check(world.camera, &world.town.map, Vec2::ZERO).unwrap();
    // The clock ran on through it.
    assert_eq!((world.clock.day, world.clock.tick), (day, tick + 13 + 2 * fade - set_off));
    // Holding left, the arrow that came, walks on into town, not back.
    held(&mut world, LEFT, 24);
    assert!(town::here(&world) && !town::traveling(&world));
    // Into the east edge, home: at the road's end, facing the yard.
    let mut steps = 0;
    while !town::traveling(&world) {
        steps += 1;
        assert!(steps < 60, "no trip home");
        held(&mut world, RIGHT, 1);
    }
    assert_eq!(world.town.place, Place::Town, "still fading out");
    let steps = trip_steps(&world);
    held(&mut world, Input::NONE, steps);
    assert!(!town::here(&world) && !town::traveling(&world));
    assert_eq!(feet_cell(&world), spawn(&world.map, FROM_TOWN));
    assert_eq!(world.player.facing, Facing::Right);
    camera::check(world.camera, &world.map, Vec2::ZERO).unwrap();
}

#[test]
fn a_piece_carried_goes_to_town_but_the_cow_led_is_refused_once_a_push() {
    // A piece in the arms goes along (D59): it is handed over in town.
    let mut world = World::new(1, priced("west_road"));
    let piece = Piece { id: 9000, tree: 9000, species: Species::Pine, half_meters: 4, crown: false };
    world.carry = Some(piece.clone());
    assert_eq!(town::burden(&world), None);
    let steps = 12 + 2 * world.tuning.town.fade_steps();
    held(&mut world, LEFT, steps);
    assert!(town::here(&world));
    assert_eq!(world.carry, Some(piece));
    // Leading the cow bought in town, from the road's end, is refused.
    let mut world = World::new(1, priced("west_road"));
    world.bought.push(Item::Cow);
    cow::arrive_at(&mut world, COW_ROAD);
    walk_to(&mut world, Cell::new(5, 47), &mut |_| {});
    assert!(matches!(common::no_calls(press(&mut world, A))[..], [Event::LeadTaken { .. }]));
    walk_to(&mut world, Cell::new(1, 47), &mut |_| {});
    assert_eq!(bar(&world), "X let go  let go of cow first");
    let events = held(&mut world, LEFT, 30);
    assert_eq!(common::no_calls(events), [Event::TripRefused { why: Burden::Leading }]);
    // With the lead let go, the logger goes.
    press(&mut world, B);
    let events = held(&mut world, LEFT, 30);
    assert!(events.contains(&Event::Traveled { to: Place::Town }), "{events:?}");
}

#[test]
fn each_shopfront_sells_its_own_and_the_warehouse_keeps_its_five() {
    let world = world_at("town");
    use logger::shop::for_sale;
    // The farm and the hardware store sell the garden's packs too (D90), and
    // the hardware store the push mower (D91).
    // The farm sells what draws the animals, and the hardware store the rod
    // and the binoculars (D101).
    assert_eq!(for_sale(&world, Store::Farm), [Item::Cow, Item::Garden(Good::Tulips), Item::Garden(Good::Daisies), Item::Garden(Good::Bluebells), Item::Garden(Good::Shrub), Item::Garden(Good::BirdFeeder), Item::Garden(Good::SaltLick), Item::Garden(Good::CornTrough)]);
    assert_eq!(for_sale(&world, Store::Hardware), [Item::BowSaw, Item::Grinder, Item::PushMower, Item::Rod, Item::Binoculars, Item::Garden(Good::GravelPath), Item::Garden(Good::StonePath), Item::Garden(Good::BrickPath), Item::Garden(Good::Gnome), Item::Garden(Good::BirdBath), Item::Garden(Good::Fountain)]);
    assert_eq!(for_sale(&world, Store::Garage), [Item::Truck]);
    assert_eq!(
        for_sale(&world, Store::Warehouse),
        [Item::Capacity, Item::Saplings, Item::SaplingCrate, Item::Workshop, Item::Barn]
    );
    // The general store sells nothing: it buys goods (D53).
    assert!(for_sale(&world, Store::Goods).is_empty());
    // Every item is sold by one of them, the chainsaw once the bow saw is
    // owned, the tractor once the barn stands (D56) and the trailer once the
    // tractor is owned (D58), each bigger warehouse once the one before it
    // is, the truck's trailer once the truck is (D67, D68), the rack once
    // the workshop is (D69), the seed planter once the cow is (D73), the
    // big kiln once the old kiln has fired (D86), the saw shed once the
    // jinker is owned, and acorns and maple saplings once Otto's and Hank's
    // asks are done (D87).
    let mut owner = world.clone();
    owner.quests.done.extend([logger::quests::Quest::Oaks, logger::quests::Quest::Maples]);
    owner.kilns.fired = true;
    owner.bought.extend([Item::BowSaw, Item::Tractor, Item::Capacity, Item::Capacity2, Item::Truck, Item::Workshop, Item::Cow, Item::Jinker, Item::PushMower]);
    owner.barn = Some(logger::Barn { built: true });
    // The workshop's own menu sells its offcut rack (D69).
    assert_eq!(for_sale(&owner, Store::Workshop), [Item::Rack]);
    let sold: usize = [Store::Warehouse, Store::Workshop, Store::Farm, Store::Hardware, Store::Garage]
        .into_iter()
        .map(|store| for_sale(&owner, store).len())
        .sum();
    // The tractor owned is still listed, as an owned item is.
    assert_eq!(sold, Item::ALL.len());
}

#[test]
fn a_at_the_farms_door_opens_its_menu_and_buys_the_cow_which_waits_at_the_roads_end() {
    let mut world = at_door(priced("town"), Store::Farm);
    assert_eq!(bar(&world), "Z FARM");
    press(&mut world, A);
    let menu = world.menu.expect("the farm's menu is open");
    assert_eq!((menu.store, menu.tab), (Store::Farm, Tab::Shop));
    assert_eq!(
        lines(&world),
        [
            format!("{:<11}{:<18}{}", "FARM", "Winter 7", "$3000"),
            "For sale".to_string(),
            format!("{:<2}{:<22}{}", ">", "Cow and sled", "$500"),
            // The garden's packs (D90).
            format!("{:<2}{:<22}{}", "", "4 beds of tulips", "$80"),
            format!("{:<2}{:<22}{}", "", "4 beds of daisies", "$80"),
            format!("{:<2}{:<22}{}", "", "4 beds of bluebells", "$80"),
            format!("{:<2}{:<22}{}", "", "2 shrubs", "$150"),
            // What draws the animals (D101), the rest a scroll down.
            format!("{:<2}{:<22}{:<9}{}", "", "Bird feeder", "$120", "v"),
            "Its sled drags logs too heavy to".to_string(),
            "carry, even a whole trunk.".to_string(),
        ]
    );
    // One tab: the arrows across do nothing.
    assert_eq!(bar(&world), "Z buy  ^v pick  X close");
    press(&mut world, RIGHT);
    assert_eq!(world.menu.map(|m| m.tab), Some(Tab::Shop));
    let events = press(&mut world, A);
    assert_eq!(events, [Event::Bought { item: Item::Cow, price: 500, money: 2500 }]);
    // The seed planter is on sale now the cow is owned (D73).
    assert_eq!(bar(&world), "owned  ^v pick  X close");
    // The cow stands at the west road's end on the homestead, not in town.
    let cell = spawn(&world.map, COW_ROAD);
    let rect = world.map.cell_rect(cell);
    let cow = world.cow.as_ref().expect("the cow");
    assert_eq!(cow.at(), (rect.center().x as i32, rect.bottom() as i32));
    press(&mut world, B);
    assert_eq!(world.menu, None);
    // In town, the warehouse's menu never opens.
    assert!(!logger::menu::can_open(&world));
}

#[test]
fn the_garage_sells_the_truck_which_waits_at_the_roads_end() {
    let mut world = at_door(priced("town"), Store::Garage);
    press(&mut world, A);
    let events = press(&mut world, A);
    assert_eq!(events, [Event::Bought { item: Item::Truck, price: 800, money: 2200 }]);
    let truck = world.truck.as_ref().expect("the truck");
    let middle = world.map.cell_rect(spawn(&world.map, TRUCK_ROAD)).center();
    assert_eq!(truck.at, (middle.x as i32, middle.y as i32));
    world.check_invariants().unwrap();
}

#[test]
fn bought_in_town_the_cow_is_led_home_from_the_roads_end() {
    // The plan's check for the town's first slice: buy the cow at the farm,
    // go home by the road, take its lead where it waits, and lead it into the
    // yard.
    let mut world = at_door(priced("town"), Store::Farm);
    press(&mut world, A);
    press(&mut world, A);
    press(&mut world, B);
    assert!(logger::shop::owned(&world, Item::Cow));
    let exit = spawn(&world.town.map, EAST);
    world.player = Player::on_cell(&world.town.map, Cell::new(exit.col - 1, exit.row));
    held(&mut world, RIGHT, 12);
    let steps = trip_steps(&world);
    held(&mut world, Input::NONE, steps);
    assert!(!town::here(&world));
    assert!(town::near_exit(&world));
    walk_to(&mut world, Cell::new(5, 47), &mut |_| {});
    assert_eq!(bar(&world), "Z lead cow");
    assert!(matches!(common::no_calls(press(&mut world, A))[..], [Event::LeadTaken { .. }]));
    let yard = spawn(&world.map, cow::SPAWN);
    walk_to(&mut world, yard, &mut |_| {});
    let cow = world.cow.as_ref().expect("the cow");
    assert!(cow.led);
    let (x, y) = cow.at();
    let feet = world.player.feet();
    assert!(vec2(x as f32, y as f32).distance(feet) < 40.0, "the cow at {:?}, the logger at {feet:?}", cow.at());
}

#[test]
fn the_town_is_drawn_with_its_shopfronts_signs_pines_and_the_logger() {
    let world = world_at("town");
    let list = draw_list(&world);
    for index in 0..4 {
        index_of(&list, SHOP_TAG, index);
    }
    let signs: Vec<String> = (list.tagged(SIGN_TAG))
        .filter_map(|command| match &command.op {
            Op::Text { text, .. } => Some(text.clone()),
            _ => None,
        })
        .collect();
    assert_eq!(signs, ["FARM", "TOOLS", "GARAGE", "GOODS"]);
    let logger = index_of(&list, logger::PLAYER_TAG, 0);
    let pines = list.tagged(logger::trees::TREE_TAG).count();
    assert!(pines > 10, "{pines} pines");
    assert!(index_of(&list, SHOP_TAG, 0) < logger, "the shopfronts stand behind the street");
    assert!(list.tagged(WAREHOUSE_TAG).next().is_none(), "nothing of the homestead");
    // At night, the lantern is lit and the homestead's lamps are not drawn.
    let mut night = world_at("town");
    let [_, at_night, ..] = night.tuning.clock.bounds();
    night.clock.tick = at_night + 60;
    let list = draw_list(&night);
    index_of(&list, logger::clock::LANTERN_TAG, 0);
    assert!(list.tagged(logger::clock::WINDOW_TAG).next().is_none());
}

#[test]
fn in_town_the_homesteads_animals_neither_hear_nor_see_the_logger() {
    let mut world = world_at("town");
    let events = held(&mut world, Input { left: true, ..Input::NONE }, 600);
    assert!(
        !events.iter().any(|e| matches!(e, Event::Called { animal: Some(_), .. } | Event::Startled { .. })),
        "{events:?}"
    );
    assert!(town::here(&world));
}
