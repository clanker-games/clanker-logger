//! The starts that tests and `sim` begin from, named by the tuning's `start`:
//! `cargo sim run --set start=by_tree`. Each sets up a small moment on the map.

use engine::prelude::*;

use crate::seasons::Season;

use crate::player::{BODY_H, BODY_W};
use crate::{
    Facing, Good, Item, Menu, Order, Piece, Player, Species, Tab, World, animals, barn, bucking, cow, felling,
    haul, map_rect, planting, rail, river, station, town, tractor, truck, warehouse, wood,
};

/// Every start there is.
pub const STARTS: [&str; 112] = [
    "clearing",
    "by_tree",
    "behind_tree",
    "ready_to_fell",
    "fell_blocked",
    "tree_felled",
    "grinder",
    "by_trunk",
    "cutting",
    "pieces",
    "carrying",
    "stock_full",
    "at_warehouse",
    "menu",
    "cow_owned",
    "leading",
    "hauling",
    "planter",
    "planter_yard",
    "train_due",
    "on_track",
    "cow_on_track",
    "evening",
    "night",
    "night_train",
    "planting",
    "grove",
    "sawing",
    "chainsaw",
    "wildlife",
    "truck_owned",
    "driving",
    "truck_loaded",
    "truck_trailer",
    "trailer_loaded",
    "stockpile",
    "fork",
    "river",
    "west_road",
    "town",
    "ford",
    "maple",
    "bridge",
    "station",
    "station_built",
    "station_loaded",
    "station_cars",
    "log_deck",
    "mill",
    "mill_built",
    "afloat",
    "cabin",
    "cabin_whole",
    "kiln",
    "kiln_big",
    "workshop",
    "decorating",
    "gated",
    "pasture",
    "yard",
    "yard_turned",
    "bench",
    "rack",
    "selling",
    "square",
    "town_night",
    "asks",
    "delivering",
    "market",
    "stage",
    "stage_built",
    "lane",
    "homes_built",
    "nursery",
    "nursery_built",
    "church",
    "church_built",
    "vows",
    "barn_ready",
    "roped",
    "barn",
    "tractor",
    "trailer",
    "winch",
    "grapple",
    "processor",
    "tractor_grinder",
    "truck_door",
    "truck_at_wheel",
    "truck_west",
    "town_truck",
    "truck_parked",
    "giant",
    "giant_felled",
    "jinker",
    "shed_ready",
    "shed",
    "saw_shed",
    "beams",
    "regrow",
    "winter",
    "spring",
    "summer",
    "fall",
    "fishing",
    "fishing_river",
    "fishing_town",
    "feeders",
    "watching",
    "menagerie",
    "glass",
    "book",
];

/// The landings of the hill road (D87), cells on the dirt where a giant felled
/// beside one is winched onto the jinker: north, east and south.
pub const LANDINGS: [(u32, u32); 3] = [(221, 17), (284, 48), (250, 96)];

/// The open block `decorating` and `yard` find near the start (D70), in
/// cells across and down.
pub const YARD_BLOCK: (u32, u32) = (14, 9);

/// The goods `yard` sets down in that block, each with its bottom-left cell
/// from the block's top-left: a picnic table, a bench, a lamp post and a
/// birdhouse, then a planter, a stool, a chair, a signpost and a mailbox, and
/// a fence of four posts along the bottom.
pub const YARD: &[(Good, u32, u32)] = &[
    (Good::Picnic, 1, 2),
    (Good::Bench, 6, 2),
    (Good::Lamp, 9, 2),
    (Good::Birdhouse, 11, 2),
    (Good::Planter, 1, 5),
    (Good::Stool, 4, 5),
    (Good::Chair, 6, 5),
    (Good::Signpost, 9, 5),
    (Good::Mailbox, 11, 5),
    (Good::Posts, 1, 8),
    (Good::Posts, 2, 8),
    (Good::Posts, 3, 8),
    (Good::Posts, 4, 8),
];

/// The goods `yard_turned` sets down in the block (D105), each with the way it
/// faces and its bottom-left cell from the block's top-left: a picnic table
/// turned, two benches facing each other across the logger's cell, a bench and
/// a chair from behind, two chairs from the side, a planter, a table, a
/// signpost and three mailboxes turned, and fence posts running down the east.
pub const YARD_TURNED: &[(Good, Facing, u32, u32)] = &[
    (Good::Picnic, Facing::Right, 1, 4),
    (Good::Bench, Facing::Right, 4, 3),
    (Good::Bench, Facing::Left, 8, 3),
    (Good::Bench, Facing::Up, 10, 2),
    (Good::Chair, Facing::Up, 13, 2),
    (Good::Chair, Facing::Right, 10, 5),
    (Good::Chair, Facing::Left, 12, 6),
    (Good::Planter, Facing::Right, 1, 8),
    (Good::Table, Facing::Left, 3, 8),
    (Good::Signpost, Facing::Right, 5, 8),
    (Good::Mailbox, Facing::Up, 7, 8),
    (Good::Mailbox, Facing::Right, 9, 8),
    (Good::Mailbox, Facing::Left, 11, 8),
    (Good::Posts, Facing::Down, 13, 3),
    (Good::Posts, Facing::Down, 13, 4),
    (Good::Posts, Facing::Down, 13, 5),
];

/// The cell the logger stands in in `yard_turned`, between the two benches.
pub const TURNED_STAND: (u32, u32) = (6, 5);

/// The goods `gated` sets down in the block (D120), as `YARD_TURNED`: a gate
/// lying across between two fence posts a side, and one running down between
/// two posts above it and one below.
pub const GATED: &[(Good, Facing, u32, u32)] = &[
    (Good::Posts, Facing::Down, 2, 6),
    (Good::Posts, Facing::Down, 3, 6),
    (Good::Gate, Facing::Down, 4, 6),
    (Good::Posts, Facing::Down, 6, 6),
    (Good::Posts, Facing::Down, 7, 6),
    (Good::Posts, Facing::Down, 10, 1),
    (Good::Posts, Facing::Down, 10, 2),
    (Good::Gate, Facing::Right, 10, 4),
    (Good::Posts, Facing::Down, 10, 5),
];

/// The cell the logger stands in, at its top, in `gated`: below the gate lying
/// across.
pub const GATED_STAND: (u32, u32) = (4, 7);

/// The bottom-left of the gate in the fence of `pasture`, and the cell the
/// logger stands in, inside it, from the block's top-left.
pub const PASTURE_GATE: (u32, u32) = (6, 8);
pub const PASTURE_STAND: (u32, u32) = (8, 4);

/// The cell the logger stands in, at its top, in `decorating` and `yard`,
/// from the block's top-left: below the bench.
pub const YARD_STAND: (u32, u32) = (6, 3);

/// The pieces `workshop` puts in stock, as half meters: pine offcuts of 0.5,
/// 0.5, 1, 1.5, 1.5, 2 and 2 m, which make each of the pine goods once (D53).
pub const WORKSHOP_STOCK: [u32; 7] = [1, 1, 2, 3, 3, 4, 4];

/// The goods `selling` has in the arms (D59).
pub const SELLING_ARMFUL: crate::Armful = crate::Armful {
    good: Good::Birdhouse,
    count: 3,
};

/// The goods `truck_door` has on the shelf (D59).
pub const SHELF_GOODS: [Good; 5] = [Good::Stool, Good::Stool, Good::Birdhouse, Good::Birdhouse, Good::Birdhouse];

/// The loads `town_truck` has on the bed (D59): Mabel's three fence posts, and
/// a bench.
pub const TOWN_BED: [crate::Armful; 2] = [
    crate::Armful {
        good: Good::Posts,
        count: 3,
    },
    crate::Armful {
        good: Good::Bench,
        count: 1,
    },
];

/// The lengths in half meters of the pieces `trailer_loaded` has on the
/// truck (D67): twelve, from 2 to 4 m.
pub const TRAILER_LOAD: [u32; 12] = [4, 6, 6, 8, 5, 6, 4, 8, 6, 6, 7, 8];

/// A fresh piece of pine `half_meters` long, from no tree, for a start.
fn pine(world: &mut World, half_meters: u32) -> Piece {
    Piece {
        id: world.ids.next_id(),
        species: Species::Pine,
        tree: 0,
        half_meters,
        crown: false,
    }
}

/// The money `town` starts with: enough for everything the town sells.
pub const TOWN_MONEY: u32 = 3000;

/// The second of the day `square` starts at: Mabel on the west bench, Otto by
/// the well, June at the farm, Hank at the pond and Rosa on the east bench (D54).
pub const SQUARE_SECONDS: u32 = 150;

/// Where `bridge` stands the logger's feet from the bridge's sign's foot.
pub const BRIDGE_SIGN_BESIDE: (i32, i32) = (12, 2);

/// How far below the station's sign's foot the logger stands to buy it (D66).
pub const STATION_SIGN_BELOW: i32 = 8;

/// How far east of the boom the first log of the start `afloat` floats.
pub const AFLOAT_OUT: f32 = 96.0;

/// The orders `at_warehouse` puts on the board, as counts and half meters: 3 of
/// 3 m, which its stock fills, 2 of 2 m, of which it holds one, and 2 of 4 m.
pub const WAREHOUSE_ORDERS: [(u32, u32); 3] = [(3, 6), (2, 4), (2, 8)];

/// Where `pieces` cuts the trunk of `by_trunk`, in half meters from the stump:
/// pieces of 2, 3, 3 and 3 m.
pub const PIECES_CUTS: [u32; 3] = [4, 10, 16];

/// The length of the trunk of `by_trunk`, in half meters: 11 m, the longest a
/// pine grows, as plan.md's check for M3 cuts.
pub const BY_TRUNK_LENGTH: u32 = 22;

/// Sets up the start named `name` on a world just made. Panics on a name it does
/// not know, with the names it does.
pub fn build(world: &mut World, name: &str) {
    match name {
        // The map's start, in front of the warehouse door.
        "clearing" => {}
        // Facing a tree from the south, one free cell between them.
        "by_tree" => {
            let trunk = world.trees[tree_near_start(world)].trunk;
            let feet_cell = Cell::new(trunk.col, trunk.row + 2);
            world.player = Player::on_cell(&world.map, feet_cell);
            world.player.facing = crate::Facing::Up;
        }
        // Behind a tree, to its north, one free cell between them.
        "behind_tree" => {
            let trunk = world.trees[tree_near_start(world)].trunk;
            let feet_cell = Cell::new(trunk.col, trunk.row - 2);
            world.player = Player::on_cell(&world.map, feet_cell);
        }
        // In reach of a tree, facing up at it, with the way north clear.
        "ready_to_fell" => {
            let index = tree_to_fell(world, Facing::Up, true).expect("a tree to fell north");
            world.player = stand_by(world, index, Facing::Up);
        }
        // In reach of a tree, facing up at it, with the way north blocked.
        "fell_blocked" => {
            let index = tree_to_fell(world, Facing::Up, false).expect("a blocked tree");
            world.player = stand_by(world, index, Facing::Up);
        }
        // Just after felling that tree of `ready_to_fell`: its trunk lies north
        // of its stump, and the logger stands where they swung.
        "tree_felled" => {
            build(world, "ready_to_fell");
            let index = felling::target(&world.player, &world.map, &world.trees)
                .expect("the tree is in reach");
            felling::fell(world, index, Facing::Up, &mut Vec::new());
        }
        // `tree_felled` with its trunk taken away, the stump bare in reach,
        // and the stump grinder bought (D49).
        "grinder" => {
            build(world, "tree_felled");
            world.trunks.clear();
            world.bought.push(crate::Item::Grinder);
        }
        // Beside an 11 m trunk just felled east, just below its butt, facing up
        // at it, cut mode shut.
        "by_trunk" => {
            let index = trunk_to_buck(world).expect("an 11 m tree to fell east");
            felling::fell(world, index, Facing::Right, &mut Vec::new());
            let trunk = world.trunks.last().expect("the trunk just felled");
            world.player = below_butt(&world.map, trunk);
        }
        // That, with cut mode open, the mark where `a` opens it.
        "cutting" => {
            build(world, "by_trunk");
            let (index, mark) = bucking::at_hand(world).expect("the trunk is at hand");
            world.cut = Some(bucking::Cut {
                line: world.trunks[index].line(),
                mark,
                bites: 0,
                way: 0,
                held: 0,
            });
        }
        // `by_trunk` with the trunk cut into pieces of 2, 3, 3 and 3 m, the
        // logger below the 2 m butt piece, which lifts and is light.
        "pieces" => {
            build(world, "by_trunk");
            for at in PIECES_CUTS {
                let index = bucking::piece_at(&world.trunks, world.trunks[0].line(), at)
                    .expect("a piece to cut");
                bucking::buck(world, index, at);
            }
        }
        // Carrying a 3 m pine piece, heavy, standing on the map's start a cell
        // below the drop zone, facing up at it, the stock empty.
        "carrying" => {
            build(world, "by_trunk");
            bucking::buck(world, 0, 6);
            haul::lift(world, 0, &mut Vec::new());
            assert!(world.carry.is_some(), "the 3 m piece lifts");
            let start = (world.map.spawns_of("start").next()).expect("a start");
            world.player = Player::on_cell(&world.map, start);
            world.player.facing = Facing::Up;
        }
        // Carrying that piece in the drop zone, the stock full of 2 m pieces.
        "stock_full" => {
            build(world, "carrying");
            let carried = world.carry.clone().expect("carrying");
            for _ in 0..warehouse::capacity(world) {
                world.stock.push(Piece {
                    id: world.ids.next_id(),
                    half_meters: 4,
                    crown: false,
                    ..carried.clone()
                });
            }
            let zone = warehouse::drop_zone(&world.map, world.warehouse);
            let feet = zone.center() + vec2(0.0, 2.0);
            world.player = Player::standing_at((feet.x as i32, feet.y as i32));
            world.player.facing = Facing::Up;
        }
        // In the drop zone with empty hands, facing the door, the menu shut: the
        // stock holds the pieces of `pieces`, 2, 3, 3 and 3 m, the board the
        // orders of `WAREHOUSE_ORDERS`, and there is no money.
        "at_warehouse" => {
            build(world, "pieces");
            world.stock = world.trunks.drain(..).map(|trunk| Piece::of(&trunk)).collect();
            let tuning = world.tuning.orders.clone();
            world.orders = (WAREHOUSE_ORDERS.iter())
                .map(|&(count, half_meters)| {
                    Order::new(world.ids.next_id(), Species::Pine, half_meters, count, &tuning)
                })
                .collect();
            let zone = warehouse::drop_zone(&world.map, world.warehouse);
            let feet = zone.center() + vec2(0.0, 2.0);
            world.player = Player::standing_at((feet.x as i32, feet.y as i32));
            world.player.facing = Facing::Up;
        }
        // That, with the menu open on the orders.
        "menu" => {
            build(world, "at_warehouse");
            world.menu = Some(Menu {
                tab: Tab::Orders,
                row: 0,
                store: crate::Store::Warehouse,
                work: 0,
            });
        }
        // `at_warehouse` with the workshop bought (D53) and the stock the
        // pine offcuts of `WORKSHOP_STOCK`, the menu shut.
        "workshop" => {
            build(world, "at_warehouse");
            world.bought.push(Item::Workshop);
            world.stock = (WORKSHOP_STOCK.iter())
                .map(|&half_meters| Piece {
                    id: world.ids.next_id(),
                    species: Species::Pine,
                    tree: 0,
                    half_meters,
                    crown: false,
                })
                .collect();
        }
        // Near the start with the workshop and a bench in the arms, facing up
        // into the open block `yard_block` finds, with room for every good
        // (D70).
        "decorating" => {
            world.bought.push(Item::Workshop);
            let block = yard_block(world).expect("a block of grass for the yard");
            // Their body against the top of the cell, as walking up to the
            // bench leaves them, so it is in reach.
            let cell = world.map.cell_rect(Cell::new(block.col + YARD_STAND.0, block.row + YARD_STAND.1));
            world.player = Player::standing_at((cell.center().x as i32, cell.y as i32 + BODY_H));
            world.player.facing = Facing::Up;
            world.arms = Some(crate::Armful { good: Good::Bench, count: 1 });
        }
        // That with every good set down in the block, `YARD`, the arms empty,
        // the logger in front of the bench, facing it.
        "yard" => {
            build(world, "decorating");
            world.arms = None;
            let block = yard_block(world).expect("a block of grass for the yard");
            for &(good, col, row) in YARD {
                let corner = Cell::new(block.col + col, block.row + row);
                set_down(world, good, corner);
            }
        }
        // `decorating`'s block with the fences and shut gates of `GATED` set
        // down (D120), the arms empty, the logger below the first gate facing
        // it.
        "gated" => {
            build(world, "decorating");
            world.arms = None;
            let block = yard_block(world).expect("a block of grass for the yard");
            for &(good, facing, col, row) in GATED {
                set_down_facing(world, good, facing, Cell::new(block.col + col, block.row + row));
            }
            let cell = world.map.cell_rect(Cell::new(block.col + GATED_STAND.0, block.row + GATED_STAND.1));
            world.player = Player::standing_at((cell.center().x as i32, cell.y as i32 + BODY_H));
            world.player.facing = Facing::Up;
        }
        // `decorating`'s block fenced all round with a shut gate in the south
        // side (D121), in spring, the logger inside leading the cow, facing
        // right.
        "pasture" => {
            build(world, "decorating");
            in_season(world, Season::Spring);
            world.arms = None;
            let block = yard_block(world).expect("a block of grass for the yard");
            let (w, h) = YARD_BLOCK;
            let gate = PASTURE_GATE;
            for (col, row) in (0..h).flat_map(|row| (0..w).map(move |col| (col, row))) {
                let cell = Cell::new(block.col + col, block.row + row);
                if (col, row) == gate {
                    set_down(world, Good::Gate, cell);
                } else if (col == 0 || row == 0 || col == w - 1 || row == h - 1) && (col, row) != (gate.0 + 1, gate.1) {
                    set_down(world, Good::Posts, cell);
                }
            }
            let cell = world.map.cell_rect(Cell::new(block.col + PASTURE_STAND.0, block.row + PASTURE_STAND.1));
            world.player = Player::standing_at((cell.center().x as i32, cell.bottom() as i32));
            world.player.facing = Facing::Right;
            world.bought.push(Item::Cow);
            cow::arrive(world);
            lead_behind(world);
            crate::pasture::look(world);
        }
        // `decorating`'s block with every good of `YARD_TURNED` set down
        // turned (D105), the arms empty, the logger between the benches facing
        // up.
        "yard_turned" => {
            build(world, "decorating");
            world.arms = None;
            let block = yard_block(world).expect("a block of grass for the yard");
            for &(good, facing, col, row) in YARD_TURNED {
                let corner = Cell::new(block.col + col, block.row + row);
                set_down_facing(world, good, facing, corner);
            }
            let cell = world.map.cell_rect(Cell::new(block.col + TURNED_STAND.0, block.row + TURNED_STAND.1));
            world.player = Player::standing_at((cell.center().x as i32, cell.bottom() as i32 - 1));
            world.player.facing = Facing::Up;
        }
        // `workshop` in the zone at the lean-to's bench (D69), facing it.
        "bench" => {
            build(world, "workshop");
            let feet = crate::workshop::zone(world).center() + vec2(0.0, 2.0);
            world.player = Player::standing_at((feet.x as i32, feet.y as i32));
            world.player.facing = Facing::Up;
        }
        // `bench` with the offcut rack bought (D69): `WORKSHOP_STOCK`'s pieces
        // of 1.5 m and less are in it.
        "rack" => {
            build(world, "bench");
            world.bought.push(Item::Rack);
        }
        // `at_warehouse` with the barn's timber (D56) added to the stock, the
        // tuning's `barn_pieces` of 4 m pine, and its price in money.
        "barn_ready" => {
            build(world, "at_warehouse");
            let (count, species, half_meters) = barn::timber(world);
            // As many of `at_warehouse`'s pieces as leave the timber room.
            let room = warehouse::capacity(world).saturating_sub(count) as usize;
            world.stock.truncate(room);
            for _ in 0..count {
                let id = world.ids.next_id();
                world.stock.push(Piece {
                    id,
                    species,
                    tree: 0,
                    half_meters,
                    crown: false,
                });
            }
            world.money = Item::Barn.price(&world.tuning.shop);
        }
        // `barn_ready` with a young pine planted on the barn's lot and the
        // barn bought (D100): its timber and its price gone, the lot roped
        // off until the sapling is chopped out.
        "roped" => {
            build(world, "barn_ready");
            let cell = (barn::cells(world).into_iter())
                .find(|&cell| planting::refusal(world, cell).is_none())
                .expect("a cell of the barn's lot takes a sapling");
            world.saplings += 1;
            planting::plant(world, cell, &mut Vec::new());
            if let Some(young) = world.planted.last_mut() {
                young.stage = world.tuning.planting.grow_mornings.saturating_sub(1);
            }
            crate::shop::buy(world, Item::Barn, &mut Vec::new());
        }
        // The clearing with the barn built and the tractor bought, standing on
        // the barn's apron (D56).
        "barn" => {
            world.bought.extend([Item::Barn, Item::Tractor]);
            barn::raise(world);
            world.barn = Some(crate::Barn { built: true });
            tractor::arrive(world);
        }
        // That, the logger in the tractor, its head facing east at the tree
        // nearest the start whose fall that way is clear.
        "tractor" => {
            build(world, "barn");
            let (_, at) = tractor_by(world, Facing::Right).expect("a tree for the tractor to fell");
            if let Some(tractor) = world.tractor.as_mut() {
                (tractor.at, tractor.facing) = (at, Facing::Right);
            }
            tractor::board(world, &mut Vec::new());
        }
        // `barn` with the trailer bought too (D58), the logger in the tractor
        // on the barn's apron with its head on the front: Shift swaps the
        // trailer onto the rear (D64).
        "trailer" => {
            build(world, "barn");
            world.bought.push(Item::Trailer);
            tractor::board(world, &mut Vec::new());
        }
        // `by_trunk`'s 11 m trunk lying east, the barn, the tractor and the
        // trailer, hitched and standing beside the trunk, the logger in the
        // tractor: holding Shift winches the trunk on (D64).
        "winch" => {
            build(world, "by_trunk");
            world.bought.extend([Item::Barn, Item::Tractor, Item::Trailer]);
            barn::raise(world);
            world.barn = Some(crate::Barn { built: true });
            tractor::arrive(world);
            let index = world.trunks.len() - 1;
            let at = trailer_by(world, index).expect("room for the trailer beside the trunk");
            if let Some(tractor) = world.tractor.as_mut() {
                (tractor.at, tractor.facing) = (at, Facing::Right);
            }
            crate::trailer::hitch(world, Vec::new());
            tractor::board(world, &mut Vec::new());
        }
        // `by_trunk`'s 11 m trunk lying east, the barn, the tractor and the
        // grapple (D60), on, the logger in the tractor facing the trunk from
        // above or below its middle, found by `facing_log`: `a` grips it.
        "grapple" => {
            build(world, "by_trunk");
            at_log_with(world, Item::Grapple, tractor::Attachment::Grapple);
        }
        // That with the processor (D60) on in its place: `a` opens cut mode
        // on the trunk, the mark at its middle.
        "processor" => {
            build(world, "by_trunk");
            at_log_with(world, Item::Processor, tractor::Attachment::Processor);
        }
        // `grinder`'s stump, the barn, the tractor and its stump grinder
        // bought (D64), the grinder on the rear and the head on the front,
        // the logger in the tractor backed up to the stump: holding Shift
        // grinds it away.
        "tractor_grinder" => {
            build(world, "tree_felled");
            world.trunks.clear();
            world.bought.extend([Item::Barn, Item::Tractor, Item::TractorGrinder]);
            barn::raise(world);
            world.barn = Some(crate::Barn { built: true });
            tractor::arrive(world);
            let cell = world.stumps.last().expect("the stump just left").cell;
            let (at, facing) = backed_to(world, cell).expect("room for the tractor backed up to the stump");
            if let Some(tractor) = world.tractor.as_mut() {
                (tractor.at, tractor.facing) = (at, facing);
            }
            tractor::fit(world, tractor::End::Rear, Some(tractor::Attachment::Grinder));
            tractor::board(world, &mut Vec::new());
        }
        // In town at the general store's door (D53), the workshop owned and
        // the goods of `SELLING_PACK` in the pack, with no money.
        "selling" => {
            build(world, "town");
            world.money = 0;
            world.bought.push(Item::Workshop);
            world.arms = Some(SELLING_ARMFUL);
            let zone = town::door_zone(&world.town.map, crate::Store::Goods);
            let feet = zone.center() + vec2(0.0, 2.0);
            world.player = Player::standing_at((feet.x as i32, feet.y as i32));
            world.player.facing = Facing::Up;
        }
        // The clearing with the cow bought: it stands in the yard, left of the
        // door, its lead not taken.
        "cow_owned" => {
            world.bought.push(Item::Cow);
            cow::arrive(world);
        }
        // `by_trunk` leading the cow, which stands behind the logger, its
        // sled empty: holding `a` at the trunk loads it.
        "leading" => {
            build(world, "by_trunk");
            world.bought.push(Item::Cow);
            cow::arrive(world);
            lead_behind(world);
        }
        // That, with the 11 m trunk on the sled.
        "hauling" => {
            build(world, "leading");
            haul::lift(world, 0, &mut Vec::new());
            assert!(cow::hauling(world), "the trunk goes on the sled");
        }
        // Leading the cow with the seed planter hitched (D73) and a crate of
        // saplings in hand, on grass facing east along `ROW` cells of open
        // grass, found by `row_spot`.
        "planter" => {
            in_season(world, Season::Spring);
            world.bought.extend([Item::Cow, Item::Planter]);
            cow::arrive(world);
            world.saplings = world.tuning.shop.sapling_crate;
            world.player = row_spot(world).expect("a row of open grass");
            lead_behind(world);
            if let Some(cow) = world.cow.as_mut() {
                cow.hitch = cow::Hitch::Planter;
            }
        }
        // The cow owned and led and the planter bought, the logger a cell above
        // the planter where it waits in the yard, facing it, the sled hitched.
        "planter_yard" => {
            in_season(world, Season::Spring);
            world.bought.extend([Item::Cow, Item::Planter]);
            cow::arrive(world);
            let spare = crate::planter::spare_point(world).expect("the planter's spot");
            let cell = world.map.cell_at(vec2(spare.0 as f32, spare.1 as f32 - 1.0)).expect("on the map");
            world.player = Player::on_cell(&world.map, Cell::new(cell.col, cell.row - 1));
            world.player.facing = Facing::Down;
            lead_behind(world);
        }
        // On the track east of the yard, four cells west of the rails, facing
        // them, a train running south due in a second.
        "train_due" => {
            let crossing = crossing(world);
            let cell = Cell::new(crossing.col - 4, crossing.row);
            world.player = Player::on_cell(&world.map, cell);
            world.player.facing = Facing::Right;
            world.rail.until = TRAIN_DUE_IN;
            world.rail.next = Facing::Down;
        }
        // Standing on the rails at the crossing, facing up the line, a train
        // running south due in a second: it stops short of them.
        "on_track" => {
            build(world, "train_due");
            let crossing = crossing(world);
            world.player = Player::on_cell(&world.map, crossing);
            world.player.facing = Facing::Up;
        }
        // That, leading the cow, which stands on the rails behind them with its
        // sled.
        "cow_on_track" => {
            build(world, "on_track");
            world.bought.push(Item::Cow);
            cow::arrive(world);
            lead_behind(world);
        }
        // The clearing on the first day of each season (D96), for its look:
        // winter's is a new game's.
        "winter" => in_season(world, Season::Winter),
        "spring" => in_season(world, Season::Spring),
        "summer" => in_season(world, Season::Summer),
        "fall" => in_season(world, Season::Fall),
        // `at_warehouse` as dusk begins: the menu's sleep is offered.
        "evening" => {
            build(world, "at_warehouse");
            world.clock.tick = world.tuning.clock.bounds()[0];
        }
        // The clearing in the middle of the night, the lantern lit.
        "night" => {
            let [_, night, dawn, _] = world.tuning.clock.bounds();
            world.clock.tick = (night + dawn) / 2;
        }
        // `train_due` in the middle of the night: the engine's lamp and the
        // signals' lamps.
        "night_train" => {
            build(world, "train_due");
            build(world, "night");
        }
        // On grass in the clearing with a bundle of saplings, facing up at a
        // cell that takes one, where the pine it grows into could fall north.
        "planting" => {
            in_season(world, Season::Spring);
            world.saplings = world.tuning.shop.saplings_bundle;
            world.player = plant_spot(world, Facing::Up).expect("a spot to plant");
        }
        // That, with a row of four saplings planted east of the cell ahead,
        // every other cell, one at each stage, the youngest nearest.
        "grove" => {
            build(world, "planting");
            let ahead = planting::ahead(&world.player, &world.map).expect("the cell ahead");
            for stage in 0..GROVE {
                let cell = Cell::new(ahead.col + 2 * (stage + 1), ahead.row);
                assert!(planting::refusal(world, cell).is_none(), "the grove's cell {cell} takes no sapling");
                planting::plant(world, cell, &mut Vec::new());
                world.saplings += 1;
                if let Some(young) = world.planted.last_mut() {
                    young.stage = stage.min(world.tuning.planting.grow_mornings.saturating_sub(1));
                }
            }
        }
        // `cutting` with the bow saw bought, which cuts at the mark (D34).
        "sawing" => {
            build(world, "cutting");
            world.bought.push(crate::Item::BowSaw);
        }
        // `ready_to_fell` with the bow saw and the chainsaw bought, which fells
        // and cuts (D34).
        "chainsaw" => {
            build(world, "ready_to_fell");
            world.bought.extend([crate::Item::BowSaw, crate::Item::Chainsaw]);
        }
        // In reach of the giant oak nearest the start (D87), facing it the
        // first way its fall is clear, with the bow saw and the chainsaw
        // bought: the chainsaw fells it.
        "giant" => {
            let (index, toward) = giant_to_fell(world).expect("a giant to fell");
            world.player = stand_by(world, index, toward);
            world.bought.extend([crate::Item::BowSaw, crate::Item::Chainsaw]);
        }
        // Just after felling that giant: its log lies 2 cells wide past its
        // stump, and the logger stands where they swung.
        "giant_felled" => {
            build(world, "giant");
            let index = felling::target(&world.player, &world.map, &world.trees).expect("the giant is in reach");
            let toward = world.player.facing;
            felling::fell(world, index, toward, &mut Vec::new());
        }
        // The giant nearest the north landing felled (D87), the barn, the
        // tractor and the jinker bought, the jinker on its rear and the logger
        // in the seat, the giant's butt in the winch's reach, found by
        // `jinker_by`: holding Shift winches it on.
        "jinker" => {
            let landing = Cell::new(LANDINGS[0].0, LANDINGS[0].1);
            let (index, toward) = giant_to_fell_near(world, landing).expect("a giant by the landing");
            world.player = stand_by(world, index, toward);
            world.bought.extend([Item::BowSaw, Item::Chainsaw, Item::Barn, Item::Tractor, Item::Jinker]);
            felling::fell(world, index, toward, &mut Vec::new());
            barn::raise(world);
            world.barn = Some(crate::Barn { built: true });
            tractor::arrive(world);
            let log = world.trunks.len() - 1;
            let (at, facing) = jinker_by(world, log).expect("room for the jinker at the giant's butt");
            if let Some(tractor) = world.tractor.as_mut() {
                (tractor.at, tractor.facing) = (at, facing);
            }
            crate::jinker::hitch(world, None);
            tractor::board(world, &mut Vec::new());
        }
        // `barn` with the jinker bought too and hitched (D87), and the saw
        // shed's price and timber, the logger at the warehouse's door: its
        // menu sells the shed, and the lot is clear.
        "shed_ready" => {
            build(world, "barn");
            world.bought.extend([Item::Jinker, Item::Capacity]);
            crate::jinker::hitch(world, None);
            let (count, species, half_meters) = crate::shed::timber(world);
            for _ in 0..count {
                let id = world.ids.next_id();
                world.stock.push(Piece {
                    id,
                    species,
                    tree: 0,
                    half_meters,
                    crown: false,
                });
            }
            world.money = world.tuning.shop.shed_price;
            let feet = warehouse::drop_zone(&world.map, world.warehouse).center() + vec2(0.0, 2.0);
            world.player = Player::standing_at((feet.x as i32, feet.y as i32));
            world.player.facing = Facing::Up;
        }
        // The saw shed built (D87), and the tractor driven into the bay on
        // the road below its cradle, facing west, the jinker behind it with a
        // felled giant lying along the cradle: Shift rolls it in.
        "shed" => {
            build(world, "giant_felled");
            let log = world.trunks.pop().expect("the giant's log");
            world.bought.extend([Item::Barn, Item::Tractor, Item::Jinker, Item::Shed, Item::Capacity]);
            barn::raise(world);
            world.barn = Some(crate::Barn { built: true });
            crate::shed::raise(world);
            world.shed = Some(crate::Shed {
                built: true,
                cradle: None,
                beams: 0,
            });
            tractor::arrive(world);
            crate::jinker::hitch(world, Some(log));
            tractor::board(world, &mut Vec::new());
            let at = bay_spot(world).expect("room in the bay for the tractor and the jinker");
            if let Some(tractor) = world.tractor.as_mut() {
                (tractor.at, tractor.facing) = (at, Facing::Left);
            }
            let log = world.jinker.as_mut().and_then(|jinker| jinker.log.take());
            crate::jinker::hitch(world, log);
            tractor::board(world, &mut Vec::new());
        }
        // `shed` with the giant rolled into the cradle and the logger off the
        // tractor in the zone at the shed's door, facing it: `a` opens the
        // Saw tab.
        "saw_shed" => {
            build(world, "shed");
            crate::shed::lay_in(world, &mut Vec::new());
            tractor::get_out(world, &mut Vec::new());
            let feet = crate::shed::zone(world).center() + vec2(0.0, 2.0);
            world.player = Player::standing_at((feet.x as i32, feet.y as i32));
            world.player.facing = Facing::Up;
        }
        // `saw_shed` with 3 oak beams on the rack, the grapple bought and on
        // the tractor's front, the truck bought and at home, and the logger in
        // the tractor below the rack facing it: `a` takes a beam (D87).
        "beams" => {
            build(world, "saw_shed");
            if let Some(shed) = world.shed.as_mut() {
                shed.beams = 3;
            }
            world.bought.extend([Item::Grapple, Item::Truck]);
            truck::arrive(world);
            tractor::put_on(world, tractor::Attachment::Grapple);
            let at = rack_spot(world).expect("room for the tractor below the rack");
            if let Some(tractor) = world.tractor.as_mut() {
                (tractor.at, tractor.facing) = (at, Facing::Up);
            }
            let log = world.jinker.as_mut().and_then(|jinker| jinker.log.take());
            crate::jinker::hitch(world, log);
            tractor::board(world, &mut Vec::new());
        }
        // Regrowing the giants (D87): `giant_felled` with its log hauled off,
        // the stump left at its place and the logger facing it, oak known,
        // Otto's ask for oak quarters taken and $3,000 to spend at the farm.
        "regrow" => {
            build(world, "giant_felled");
            in_season(world, Season::Spring);
            world.trunks.retain(|trunk| trunk.species != crate::Species::Oak);
            world.known.push(crate::Species::Oak);
            world.quests.taken.push(crate::quests::Quest::Oaks);
            world.money = 3000;
        }
        // On grass in the clearing, as `planting` with no saplings, and one of
        // each animal standing calm in view (D36), each further than its `shy`,
        // for a minute, south of them over the clearing's grass.
        "wildlife" => {
            world.player = plant_spot(world, Facing::Down).expect("grass in the clearing");
            let feet = world.player.feet();
            for (kind, offset) in WILDLIFE {
                let at = animals::room_near(&world.map, kind, feet + offset).expect("grass for an animal");
                let id = animals::add(world, kind, at);
                if let Some(animal) = world.wildlife.animals.iter_mut().find(|a| a.id == id) {
                    animal.doing = animals::Doing::Idle { left: 3600 };
                    animal.facing_left = offset.x > 0.0;
                }
            }
        }
        // The clearing with the truck bought: it stands in the yard right of
        // the door, facing east, empty (D39).
        "truck_owned" => {
            world.bought.push(Item::Truck);
            truck::arrive(world);
        }
        // That, the logger in it.
        "driving" => {
            build(world, "truck_owned");
            truck::board(world, &mut Vec::new());
        }
        // That, with the pieces of `pieces` on the bed, 2, 3, 3 and 3 m, and
        // no money.
        "truck_loaded" => {
            build(world, "pieces");
            let pieces: Vec<Piece> = world.trunks.drain(..).map(|trunk| Piece::of(&trunk)).collect();
            world.player = Player::on_cell(&world.map, (world.map.spawns_of("start").next()).expect("a start"));
            build(world, "driving");
            if let Some(truck) = world.truck.as_mut() {
                truck.load = pieces;
            }
        }
        // `driving` with the truck's small trailer bought, hitched behind it
        // (D67).
        "truck_trailer" => {
            build(world, "driving");
            world.bought.push(Item::TruckTrailer);
            crate::truck_trailer::step(world);
        }
        // That, with `TRAILER_LOAD` on the truck: six pieces on the bed and six
        // on the trailer.
        "trailer_loaded" => {
            build(world, "truck_trailer");
            let pieces: Vec<Piece> = (TRAILER_LOAD.into_iter()).map(|half_meters| pine(world, half_meters)).collect();
            if let Some(truck) = world.truck.as_mut() {
                truck.load = pieces;
            }
        }
        // `at_warehouse` with all three bigger warehouses bought (D68), the
        // workshop standing (D69) and the stock full: 48 pieces, from 2 to 4 m.
        "stockpile" => {
            build(world, "at_warehouse");
            world.bought.extend([Item::Capacity, Item::Capacity2, Item::Capacity3, Item::Workshop]);
            crate::workshop::raise(world);
            world.stock.clear();
            for k in 0..warehouse::capacity(world) {
                let piece = pine(world, 4 + k % 5);
                world.stock.push(piece);
            }
        }
        // At the fork of the wider map (D40), east of the near woods, facing
        // east up the hill road.
        "fork" => {
            let fork = (world.map.spawns_of("fork").next()).expect("the map has a fork");
            world.player = Player::on_cell(&world.map, fork);
            world.player.facing = Facing::Right;
        }
        // At the end of the road south, at the broken bridge (D47), facing the
        // river and the trestle downstream of it.
        "river" => {
            let bridge = (world.map.spawns_of("bridge").next()).expect("the map has a bridge site");
            world.player = Player::on_cell(&world.map, bridge);
            world.player.facing = Facing::Down;
        }
        // At the west road's end (D46), a cell in from the edge, facing it:
        // a step left goes to town.
        "west_road" => {
            let cell = (world.map.spawns_of(town::FROM_TOWN).next()).expect("the map has a way back from town");
            world.player = Player::on_cell(&world.map, Cell::new(cell.col - 1, cell.row));
            world.player.facing = Facing::Left;
        }
        // In town, where the logger comes in from the road, with money
        // enough for everything its shopfronts sell.
        "town" => {
            world.town.place = town::Place::Town;
            let cell = (world.town.map.spawns_of(town::ARRIVE).next()).expect("the town has a way in");
            world.player = Player::on_cell(&world.town.map, cell);
            world.player.facing = Facing::Left;
            world.money = TOWN_MONEY;
        }
        // On the town square (D54) mid-morning, below Mabel on her bench,
        // facing her: a press of `a` talks.
        "square" => {
            build(world, "town");
            world.clock.tick = SQUARE_SECONDS * 60;
            let seat = (world.town.map.spawns_of("seat").next()).expect("the town has a seat");
            world.player = Player::on_cell(&world.town.map, Cell::new(seat.col, seat.row + 1));
            world.player.facing = Facing::Up;
        }
        // `square`, before the notice board, facing it (D55): a press of `a`
        // opens its asks.
        "asks" => {
            build(world, "square");
            let front = (world.town.map.spawns_of(crate::folk::BOARD_FRONT).next()).expect("the board has a front");
            world.player = Player::on_cell(&world.town.map, front);
            world.player.facing = Facing::Up;
        }
        // `square` with the workshop owned, Mabel's first ask done, her
        // second taken and its three fence posts in the pack: a press of `a`
        // hands them over (D55, D57).
        "delivering" => {
            build(world, "square");
            world.bought.push(Item::Workshop);
            world.quests.done.push(crate::quests::Quest::Kneeler);
            world.quests.taken.push(crate::quests::Quest::Fence);
            world.arms = Some(crate::Armful {
                good: Good::Posts,
                count: 3,
            });
        }
        // `square` with every ask done, maple known, and today market day
        // (D57): the stalls dressed and the townsfolk out on the square; the
        // logger on the street below the old tree, facing up.
        "market" => {
            build(world, "square");
            world.bought.push(Item::Workshop);
            world.known.push(Species::Maple);
            world.quests.done = crate::quests::Quest::ALL.to_vec();
            world.quests.market_from = world.clock.day;
            let shade = (world.town.map.spawns_of("shade").next()).expect("the town has a shade");
            world.player = Player::on_cell(&world.town.map, Cell::new(shade.col, shade.row + 3));
            world.player.facing = Facing::Up;
        }
        // `at_warehouse` with the workshop, `SHELF_GOODS` on the shelf, and the
        // truck bought and standing at the door, its box over the drop zone's
        // top row, the logger in the zone's east end facing the door (D59).
        "truck_door" => {
            build(world, "at_warehouse");
            world.bought.extend([Item::Workshop, Item::Truck]);
            world.goods = SHELF_GOODS.to_vec();
            let zone = warehouse::drop_zone(&world.map, world.warehouse);
            let middle = (zone.x as i32 + truck::ACROSS.0 / 2, zone.y as i32 + truck::ACROSS.1 / 2);
            world.truck = Some(crate::Truck::standing_at(middle));
            world.player = Player::standing_at((zone.right() as i32 - 4, zone.bottom() as i32 - 1));
            world.player.facing = Facing::Up;
        }
        // That, the logger in the truck with nothing on it: a press of `a`
        // opens the stock from the seat (D119).
        "truck_at_wheel" => {
            build(world, "truck_door");
            truck::board(world, &mut Vec::new());
        }
        // `square` with the workshop owned and the stage taken (D88), the
        // logger in its lot carrying a 3 m pine: a press of `a` brings it.
        "stage" => {
            build(world, "square");
            world.bought.push(Item::Workshop);
            world.projects.taken = Some(crate::projects::Project::Stage);
            let zone = crate::projects::zone(&world.town.map, crate::projects::Project::Stage);
            world.player = Player::standing_at((zone.center().x as i32, zone.bottom() as i32 - 1));
            world.player.facing = Facing::Up;
            world.carry = Some(Piece {
                id: world.ids.next_id(),
                species: Species::Pine,
                tree: 0,
                half_meters: 6,
                crown: false,
            });
        }
        // `square` with the stage standing since this morning, at dusk on its
        // first show night (D88): the townsfolk at the show, the lanterns lit,
        // the logger on the lane below its benches, facing up.
        "stage_built" => {
            build(world, "square");
            world.bought.push(Item::Workshop);
            world.projects.built.push((crate::projects::Project::Stage, world.clock.day));
            world.clock.tick = (crate::projects::SHOW_FROM as u32 + 60) * 60;
            let lane = (world.town.map.spawns_of(crate::projects::AUDIENCE).next()).expect("the town has an audience");
            world.player = Player::on_cell(&world.town.map, Cell::new(lane.col - 4, lane.row + 1));
            world.player.facing = Facing::Up;
        }
        // `town_truck` with the stage standing and Rosa's first home down the
        // lane taken (D88, M18b), six 4 m pines on the bed in place of the
        // goods: the Drive tab's "Lane, west" takes them down the lane.
        "lane" => {
            build(world, "town_truck");
            world.projects.built.push((crate::projects::Project::Stage, world.clock.day));
            world.projects.taken = Some(crate::projects::Project::HomeWest);
            let pines: Vec<Piece> = (0..6)
                .map(|_| Piece {
                    id: world.ids.next_id(),
                    species: Species::Pine,
                    tree: 0,
                    half_meters: 8,
                    crown: false,
                })
                .collect();
            if let Some(truck) = world.truck.as_mut() {
                truck.goods.clear();
                truck.load = pines;
            }
        }
        // `square` at noon on the third day, the stage and both homes down
        // the lane standing since the days before (D88, M18b): Nell and Teo
        // moved in and about the town, the logger on the lane between the
        // homes, facing down.
        "homes_built" => {
            build(world, "square");
            world.bought.push(Item::Workshop);
            let today = world.clock.day.max(2);
            world.clock.day = today;
            world.clock.tick = 300 * 60;
            world.projects.built.extend([
                (crate::projects::Project::Stage, today - 2),
                (crate::projects::Project::HomeWest, today - 2),
                (crate::projects::Project::HomeEast, today - 1),
            ]);
            world.town.folk = crate::folk::settle(world, world.clock.tick);
            world.town.day = today;
            let turn = (world.town.map.spawns_of(crate::errand::LANE_TURN).next()).expect("the town has a lane");
            world.player = Player::on_cell(&world.town.map, Cell::new(turn.col, turn.row + 6));
            world.player.facing = Facing::Down;
        }
        // `town_truck` with the stage and both homes standing, maple and oak
        // known, and Hank's nursery taken (D88, M18c): on the bed, four 4 m
        // maple logs and two oak quarters of 3 m, the goods off it.
        "nursery" => {
            build(world, "town_truck");
            let day = world.clock.day;
            world.projects.built.extend([
                (crate::projects::Project::Stage, day),
                (crate::projects::Project::HomeWest, day),
                (crate::projects::Project::HomeEast, day),
            ]);
            world.known.extend([Species::Maple, Species::Oak]);
            world.projects.taken = Some(crate::projects::Project::Nursery);
            let load: Vec<Piece> = [(Species::Maple, 8); 4]
                .into_iter()
                .chain([(Species::Oak, 6); 2])
                .map(|(species, half_meters)| Piece {
                    id: world.ids.next_id(),
                    species,
                    tree: 0,
                    half_meters,
                    crown: false,
                })
                .collect();
            if let Some(truck) = world.truck.as_mut() {
                truck.goods.clear();
                truck.load = load;
            }
        }
        // `homes_built` with the nursery standing since yesterday (M18c), its
        // bed full, the logger at its door, facing it.
        "nursery_built" => {
            build(world, "homes_built");
            world.known.extend([Species::Maple, Species::Oak]);
            let yesterday = world.clock.day - 1;
            world.projects.built.push((crate::projects::Project::Nursery, yesterday));
            let door = crate::town::door_zone(&world.town.map, crate::Store::Nursery);
            world.player = Player::standing_at((door.center().x as i32, door.bottom() as i32 - 1));
            world.player.facing = Facing::Up;
        }
        // `town_truck` with the stage and both homes standing, maple known, and
        // the church taken (D88, M18d), the saw shed not built: on the bed,
        // four 3 m maple logs and two of 6 m, the goods off it.
        "church" => {
            build(world, "town_truck");
            let day = world.clock.day;
            world.projects.built.extend([
                (crate::projects::Project::Stage, day),
                (crate::projects::Project::HomeWest, day),
                (crate::projects::Project::HomeEast, day),
            ]);
            world.known.push(Species::Maple);
            world.projects.taken = Some(crate::projects::Project::Church);
            let load: Vec<Piece> = [6, 6, 6, 6, 12, 12]
                .into_iter()
                .map(|half_meters| Piece {
                    id: world.ids.next_id(),
                    species: Species::Maple,
                    tree: 0,
                    half_meters,
                    crown: false,
                })
                .collect();
            if let Some(truck) = world.truck.as_mut() {
                truck.goods.clear();
                truck.load = load;
            }
        }
        // `homes_built` with the church standing this morning (M18d), the
        // morning of Mabel and Otto's vows: the town in its yard, settled, a
        // minute in, and the logger on the lane beside it, facing down.
        "church_built" => {
            build(world, "homes_built");
            world.known.push(Species::Maple);
            let today = world.clock.day;
            world.projects.built.push((crate::projects::Project::Church, today));
            world.clock.tick = 60 * 60;
            world.town.folk = crate::folk::settle(world, world.clock.tick);
            let stop = (world.town.map.spawns_of("stop_church").next()).expect("the town has a church stop");
            world.player = Player::on_cell(&world.town.map, Cell::new(stop.col + 1, stop.row - 3));
            world.player.facing = Facing::Down;
        }
        // `church_built` with the nursery standing too, the market back and
        // most asks done, some of the book found, and the logger in the yard
        // before their place (D115): `a` begins the ending.
        "vows" => {
            build(world, "church_built");
            world.known.push(Species::Oak);
            world.bought.push(Item::Truck);
            let today = world.clock.day;
            world.projects.built.insert(3, (crate::projects::Project::Nursery, today));
            world.quests.done = (crate::quests::Quest::ALL.into_iter())
                .filter(|quest| !matches!(quest, crate::quests::Quest::NellTable | crate::quests::Quest::TeoChairs))
                .collect();
            world.quests.market_from = today + 3;
            for entry in crate::book::ANIMALS.into_iter().take(11).chain(crate::book::fishes().into_iter().take(5)) {
                crate::book::record(world, entry, if entry.is_fish() { 20 } else { 0 }, &mut Vec::new());
            }
            crate::town::reshape(world);
            world.town.folk = crate::folk::settle(world, world.clock.tick);
            let place = (world.town.map.spawns_of(crate::projects::YARD).nth(crate::ending::PLACE)).expect("the yard has the logger's place");
            world.player = Player::on_cell(&world.town.map, Cell::new(place.col + 4, place.row));
            world.player.facing = Facing::Up;
        }
        // At the wheel of the truck at the west road's end, a cell south of
        // where it waits, clear of the pine the road bends round, facing the
        // edge: left drives to town (D59).
        "truck_west" => {
            world.bought.push(Item::Truck);
            truck::arrive_at(world, town::TRUCK_ROAD);
            if let Some(truck) = world.truck.as_mut() {
                truck.facing = Facing::Left;
                truck.at = (truck.at.0 - 8, truck.at.1 + 8);
            }
            truck::board(world, &mut Vec::new());
        }
        // `square` with the workshop and the truck, Mabel's first ask done and
        // her second, the fence posts, taken; the truck just come into town at
        // the street's east end with `TOWN_BED` on its bed, the logger at the
        // wheel (D59, D103).
        "town_truck" => {
            build(world, "square");
            world.bought.extend([Item::Workshop, Item::Truck]);
            world.quests.done.push(crate::quests::Quest::Kneeler);
            world.quests.taken.push(crate::quests::Quest::Fence);
            truck::arrive(world);
            if let Some(truck) = world.truck.as_mut() {
                truck.goods = TOWN_BED.to_vec();
            }
            crate::errand::come_in(world);
        }
        // That, parked at Mabel and Otto's, the logger out on its north side.
        "truck_parked" => {
            build(world, "town_truck");
            let at = crate::errand::stop_at(&world.town.map, crate::errand::Stop::Home1);
            if let Some(errand) = world.truck.as_mut().and_then(|truck| truck.errand.as_mut()) {
                errand.at = at;
            }
            crate::errand::get_out(world, &mut Vec::new());
        }
        // On the town square at midnight (D54): the townsfolk at home, the
        // lamps and their windows lit.
        "town_night" => {
            build(world, "town");
            build(world, "night");
            let shade = (world.town.map.spawns_of("shade").next()).expect("the town has a shade");
            world.player = Player::on_cell(&world.town.map, Cell::new(shade.col, shade.row + 3));
            world.player.facing = Facing::Down;
        }
        // At the old foot trail's end on the river's bank, facing the ford
        // (D47): walking down wades it to the far bank.
        "ford" => {
            let ford = (world.map.spawns_of(river::FORD).next()).expect("the map has a ford");
            world.player = Player::on_cell(&world.map, ford);
            world.player.facing = Facing::Down;
        }
        // On the far bank, by the maple nearest the ford that falls east in
        // the open with the way clear, facing it (D47).
        "maple" => {
            let ford = (world.map.spawns_of(river::FORD).next()).expect("the map has a ford");
            let index = tree_to_fell_from(world, ford, Facing::Right, true, Some(Species::Maple))
                .expect("a maple to fell near the ford");
            world.player = stand_by(world, index, Facing::Right);
        }
        // At the broken bridge's sign, beside it on the road's side, facing it,
        // with the repair's price (D47).
        "bridge" => {
            let foot = river::sign(&world.map).expect("the map has the bridge's sign");
            let (dx, dy) = BRIDGE_SIGN_BESIDE;
            world.player = Player::standing_at((foot.x as i32 + dx, foot.y as i32 + dy));
            world.player.facing = Facing::Left;
            world.money = Item::Bridge.price(&world.tuning.shop);
        }
        // Below the rail station's sign on its site, facing up at it, with
        // its price (D66).
        "station" => {
            let foot = station::sign(&world.map).expect("the map has the station's site");
            world.player = Player::standing_at((foot.x as i32, foot.y as i32 + STATION_SIGN_BELOW));
            world.player.facing = Facing::Up;
            world.money = Item::Station.price(&world.tuning.shop);
        }
        // `carrying`'s 3 m piece in the station's loading zone, the station
        // bought, facing the car on its siding.
        "station_built" => {
            build(world, "carrying");
            world.bought.push(Item::Station);
            station::build(world);
            let zone = station::zone(&world.map).center();
            world.player = Player::standing_at((zone.x as i32, zone.y as i32));
            world.player.facing = Facing::Left;
        }
        // The station bought, the four pieces of `pieces` on its car, the
        // logger in the loading zone with empty hands, and a train running
        // north due in a second.
        "station_loaded" => {
            build(world, "pieces");
            world.bought.push(Item::Station);
            station::build(world);
            let pieces: Vec<Piece> = world.trunks.drain(..).map(|trunk| Piece::of(&trunk)).collect();
            if let Some(car) = world.station.as_mut() {
                car.car = pieces;
            }
            let zone = station::zone(&world.map).center();
            world.player = Player::standing_at((zone.x as i32, zone.y as i32));
            world.player.facing = Facing::Left;
            world.rail.until = TRAIN_DUE_IN;
            world.rail.next = Facing::Up;
        }
        // `station_loaded` with the station's second and third flatcars
        // bought (D85) and every car full, 18 logs, the pieces of `pieces`
        // over and over.
        "station_cars" => {
            build(world, "station_loaded");
            world.bought.extend([Item::StationCar2, Item::StationCar3]);
            station::couple(world);
            let capacity = station::capacity(world) as usize;
            let like = world.station.as_ref().map(|station| station.car.clone()).unwrap_or_default();
            let mut car = Vec::new();
            for index in 0..capacity {
                let id = world.ids.next_id();
                car.push(Piece { id, ..like[index % like.len()].clone() });
            }
            if let Some(station) = world.station.as_mut() {
                station.car = car;
            }
        }
        // The station bought and a few trains' loads on the log deck by the
        // crossing (D74): the four pieces of `pieces`, two 11 m pine trunks and
        // a 14 m maple, the logger on the road below it facing up.
        "log_deck" => {
            build(world, "pieces");
            world.bought.push(Item::Station);
            station::build(world);
            let mut pieces: Vec<Piece> = world.trunks.drain(..).map(|trunk| Piece::of(&trunk)).collect();
            let like = pieces[0].clone();
            for (species, half_meters) in [(Species::Pine, 22), (Species::Pine, 22), (Species::Maple, 28)] {
                let id = world.ids.next_id();
                pieces.push(Piece { id, species, half_meters, crown: true, ..like.clone() });
            }
            let spots = crate::log_deck::spots(world, &pieces);
            world.trunks.extend(spots);
            let deck = crate::log_deck::rect(&world.map);
            world.player = Player::standing_at((deck.center().x as i32, deck.bottom() as i32 + 6));
            world.player.facing = Facing::Up;
        }
        // Below the mill's sign in its yard, facing up at it, with its price
        // (D77).
        "mill" => {
            let foot = crate::mill::sign(&world.map).expect("the map has the mill's site");
            world.player = Player::standing_at((foot.x as i32, foot.y as i32 + STATION_SIGN_BELOW));
            world.player.facing = Facing::Up;
            world.money = Item::Mill.price(&world.tuning.shop);
        }
        // `carrying`'s 3 m piece in the mill's loading zone, the mill bought,
        // facing down the chute.
        "mill_built" => {
            build(world, "carrying");
            world.bought.push(Item::Mill);
            crate::mill::build(world);
            let zone = crate::mill::zone(&world.map).center();
            world.player = Player::standing_at((zone.x as i32, zone.y as i32));
            world.player.facing = Facing::Down;
        }
        // The mill bought and the four pieces of `pieces` afloat, in a line
        // coming down to the boom, the first `AFLOAT_OUT` pixels from it, the
        // logger on the landing below the barn facing the river.
        "afloat" => {
            build(world, "pieces");
            world.bought.push(Item::Mill);
            crate::mill::build(world);
            let pieces: Vec<Piece> = world.trunks.drain(..).map(|trunk| Piece::of(&trunk)).collect();
            crate::mill::queue(world, pieces);
            if let Some(mill) = world.mill.as_mut() {
                mill.afloat.iter_mut().for_each(|float| float.x += AFLOAT_OUT);
            }
            let landing = crate::boom::rect(world);
            world.player = Player::standing_at((landing.center().x as i32, landing.bottom() as i32 - 28));
            world.player.facing = Facing::Down;
        }
        // Before the cabin on the far bank, a ruin, in its zone with empty
        // hands, facing it (D79).
        "cabin" => {
            let site = crate::cabin::site(&world.map).expect("the map has the cabin's site");
            world.player = Player::on_cell(&world.map, site);
            world.player.facing = Facing::Up;
        }
        // The cabin whole, at its door as dusk begins.
        "cabin_whole" => {
            build(world, "cabin");
            world.cabin.whole = true;
            world.clock.tick = world.tuning.clock.bounds()[0];
        }
        // The cabin whole, in the old kiln's zone beside it with empty hands,
        // facing it (D86).
        "kiln" => {
            build(world, "cabin");
            world.cabin.whole = true;
            let zone = crate::kiln::zone(world, crate::kiln::Which::Old);
            let feet = zone.center() + vec2(0.0, 2.0);
            world.player = Player::standing_at((feet.x as i32, feet.y as i32));
            world.player.facing = Facing::Up;
        }
        // The old kiln fired and the big kiln bought, the logger in its zone
        // with empty hands, facing it, the three bigger warehouses owned and
        // the stock the pine of `KILN_STOCK` (D86).
        "kiln_big" => {
            world.kilns.fired = true;
            world.bought.extend([Item::Capacity, Item::Capacity2, Item::Capacity3, Item::Kiln]);
            world.stock = (KILN_STOCK.iter())
                .map(|&half_meters| Piece {
                    id: world.ids.next_id(),
                    species: Species::Pine,
                    tree: 0,
                    half_meters,
                    crown: false,
                })
                .collect();
            let zone = crate::kiln::zone(world, crate::kiln::Which::Big);
            let feet = zone.center() + vec2(0.0, 2.0);
            world.player = Player::standing_at((feet.x as i32, feet.y as i32));
            world.player.facing = Facing::Up;
        }
        // By the homestead's pond in spring with the rod bought, facing the
        // water (D101): a press of `a` casts.
        "fishing" => {
            world.bought.push(Item::Rod);
            in_season(world, Season::Spring);
            world.player = water_spot(world, crate::fishing::Water::Pond).expect("a bank of the pond");
        }
        // That on the river's bank.
        "fishing_river" => {
            world.bought.push(Item::Rod);
            in_season(world, Season::Spring);
            world.player = water_spot(world, crate::fishing::Water::River).expect("a bank of the river");
        }
        // That in town as dusk begins, at the pond Hank fishes.
        "fishing_town" => {
            build(world, "town");
            world.bought.push(Item::Rod);
            in_season(world, Season::Spring);
            world.clock.tick = world.tuning.clock.bounds()[0];
            world.player = water_spot(world, crate::fishing::Water::Town).expect("a bank of the town's pond");
        }
        // `decorating`'s block in spring with a bench, a bird feeder, a salt
        // lick and a corn trough set down (`FEEDERS`), the logger below the
        // bench facing it with empty hands (D101): a tap of `a` sits.
        "feeders" => {
            build(world, "decorating");
            in_season(world, Season::Spring);
            world.arms = None;
            let block = yard_block(world).expect("a block of grass for the yard");
            for &(good, col, row) in FEEDERS {
                set_down(world, good, Cell::new(block.col + col, block.row + row));
            }
        }
        // That, sitting on the bench.
        "watching" => {
            build(world, "feeders");
            let bench = (world.yard.placed.iter().position(|decor| decor.good == Good::Bench)).expect("a bench");
            crate::decor::sit(world, bench, &mut Vec::new());
        }
        // `watching` with one of each animal that walks or flies standing
        // calm in view for a minute (`MENAGERIE`), the wary ones at the
        // view's edges (D101).
        "menagerie" => {
            build(world, "watching");
            let feet = world.player.feet();
            for (kind, offset) in MENAGERIE {
                let at = animals::room_near(&world.map, kind, feet + offset).expect("room for an animal");
                let id = animals::add(world, kind, at);
                if let Some(animal) = world.wildlife.animals.iter_mut().find(|a| a.id == id) {
                    animal.doing = animals::Doing::Idle { left: 3600 };
                    animal.facing_left = offset.x > 0.0;
                }
            }
        }
        // The clearing in spring with the binoculars bought (D101): `b` held
        // raises them.
        "glass" => {
            world.bought.push(Item::Binoculars);
            in_season(world, Season::Spring);
        }
        // `fishing` with `BOOK`'s entries found and the map screen open on
        // the animals' page (D101).
        "book" => {
            build(world, "fishing");
            for (index, &entry) in BOOK.iter().enumerate() {
                let cm = if let crate::book::Entry::Fish(fish) = entry { fish.cm()[0] + 3 } else { 0 };
                world.book.found.push(crate::book::Found { entry, day: world.clock.day, count: 1 + index as u32, best: cm });
            }
            world.overview = Some(crate::overview::Overview { steps: 0, page: crate::overview::Page::Animals, row: 0, scroll: 0 });
        }
        other => panic!(
            "no start `{other}`; the starts are {}",
            STARTS.join(", ")
        ),
    }
}

/// The stock of `kiln_big`, in half meters: a 4 m log for the fuel and a
/// 2 m one too short for it, 24 of 1 m and 12 of 0.5 m, the 30 m of its charge,
/// and a 1.5 m piece no kiln takes.
pub const KILN_STOCK: [u32; 39] = [
    8, 4, 3, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1,
];

/// What `feeders` sets down in `decorating`'s block, each from its top-left:
/// the bench the logger stands below, and what draws the animals (D101).
pub const FEEDERS: &[(Good, u32, u32)] =
    &[(Good::BirdFeeder, 2, 2), (Good::Bench, 6, 2), (Good::SaltLick, 11, 2), (Good::CornTrough, 2, 7)];

/// Where `menagerie` stands each animal, from the logger's feet: every kind
/// but the duck and the goose, which keep to the water.
pub const MENAGERIE: [(animals::Kind, Vec2); 15] = [
    (animals::Kind::Deer, vec2(64.0, 36.0)),
    (animals::Kind::Fox, vec2(24.0, 60.0)),
    (animals::Kind::Rabbit, vec2(-56.0, 40.0)),
    (animals::Kind::Bird, vec2(-16.0, 34.0)),
    (animals::Kind::Squirrel, vec2(-36.0, 60.0)),
    (animals::Kind::Heron, vec2(70.0, -20.0)),
    (animals::Kind::Cardinal, vec2(16.0, 34.0)),
    (animals::Kind::Turkey, vec2(-70.0, 12.0)),
    (animals::Kind::Raccoon, vec2(-80.0, 56.0)),
    (animals::Kind::Moose, vec2(-132.0, 30.0)),
    (animals::Kind::Bear, vec2(128.0, 50.0)),
    (animals::Kind::Stag, vec2(120.0, -50.0)),
    (animals::Kind::SnowHare, vec2(-24.0, 64.0)),
    (animals::Kind::Fawn, vec2(52.0, 62.0)),
    (animals::Kind::Turtle, vec2(4.0, 50.0)),
];

/// What `book` has found (D101).
pub const BOOK: [crate::book::Entry; 6] = [
    crate::book::Entry::Animal(animals::Kind::Deer),
    crate::book::Entry::Animal(animals::Kind::Bird),
    crate::book::Entry::Owl,
    crate::book::Entry::Animal(animals::Kind::Cardinal),
    crate::book::Entry::Fish(crate::fishing::Fish::Perch),
    crate::book::Entry::Fish(crate::fishing::Fish::Bass),
];

/// The logger on the cell nearest the start of the map they are on, facing
/// water a cast from there lands in, `water` (D101). The rod is owned.
pub fn water_spot(world: &World, water: crate::fishing::Water) -> Option<Player> {
    let map = town::map(world);
    let from = match water {
        crate::fishing::Water::Town => (map.spawns_of("pond_side").next())?,
        crate::fishing::Water::Pond => (map.spawns_of("start").next())?,
        crate::fishing::Water::River => (map.spawns_of(river::FORD).next())?,
    };
    let distance = |cell: Cell| {
        let dx = i64::from(cell.col) - i64::from(from.col);
        let dy = i64::from(cell.row) - i64::from(from.row);
        dx * dx + dy * dy
    };
    let mut cells: Vec<Cell> =
        (0..map.height()).flat_map(|row| (0..map.width()).map(move |col| Cell::new(col, row))).collect();
    cells.sort_by_key(|&cell| (distance(cell), cell.row, cell.col));
    let mut trial = world.clone();
    cells.into_iter().find_map(|cell| {
        [Facing::Down, Facing::Left, Facing::Right, Facing::Up].into_iter().find_map(|toward| {
            let mut player = Player::on_cell(map, cell);
            player.facing = toward;
            let rect = player.body.rect();
            if !map_rect(map).contains_rect(rect) || map.blocks(rect) {
                return None;
            }
            trial.player = player.clone();
            // The whole cast over open water, clear of a ford or a bridge.
            let (at, found) = crate::fishing::spot(&trial)?;
            let far = at.distance(player.feet()) >= 8.0 * trial.tuning.fishing.cast.min(3) as f32;
            (found == water && far).then_some(player)
        })
    })
}

/// Where `wildlife` stands each animal, from the logger's feet.
pub const WILDLIFE: [(animals::Kind, Vec2); 4] = [
    (animals::Kind::Deer, vec2(64.0, 32.0)),
    (animals::Kind::Fox, vec2(16.0, 72.0)),
    (animals::Kind::Rabbit, vec2(-56.0, 32.0)),
    (animals::Kind::Bird, vec2(-16.0, 32.0)),
];

/// The saplings `grove` plants, one at each stage.
pub const GROVE: u32 = 4;

/// The logger standing on a cell nearest the map's start, facing `toward` at
/// the cell ahead of them, which takes a sapling, in the open, where a pine
/// grown there could fall `toward`; and, for `grove`, with the four cells every
/// other one east of it taking saplings too. Ties go to reading order.
/// Cells of open grass east of the logger in the `planter` start (D73).
pub const ROW: u32 = 14;

/// The logger on the cell nearest the map's start with both rows of its tree
/// cells grass from 5 cells west of it to `ROW` east, facing east: room for the
/// cow behind and a row ahead with nothing taken.
pub fn row_spot(world: &World) -> Option<Player> {
    let start = (world.map.spawns_of("start").next()).expect("homestead.map has a start");
    let grass = |col: u32, row: u32| world.map.kind(Cell::new(col, row)) == Some(crate::trees::GROUND_KIND);
    let open = |cell: Cell| {
        let top = cell.row - cell.row % crate::trees::TREE_CELL;
        cell.col >= 5
            && (cell.col - 5..=cell.col + ROW)
                .all(|col| (top..top + crate::trees::TREE_CELL).all(|row| grass(col, row)))
    };
    let mut cells: Vec<Cell> = (0..world.map.height().min(80))
        .flat_map(|row| (0..world.map.width().min(80)).map(move |col| Cell::new(col, row)))
        .collect();
    let distance = |cell: Cell| {
        let dx = i64::from(cell.col) - i64::from(start.col);
        let dy = i64::from(cell.row) - i64::from(start.row);
        dx * dx + dy * dy
    };
    cells.sort_by_key(|&cell| (distance(cell), cell.row, cell.col));
    let cell = cells.into_iter().find(|&cell| open(cell))?;
    let mut player = Player::on_cell(&world.map, cell);
    player.facing = Facing::Right;
    Some(player)
}

/// Puts the clock on the first day of `season` (D96): the starts that plant
/// begin in spring, since winter's ground takes no sapling.
pub fn in_season(world: &mut World, season: Season) {
    world.clock.day = crate::seasons::first_day_of(&world.tuning.seasons, season);
}

pub fn plant_spot(world: &World, toward: Facing) -> Option<Player> {
    let start = (world.map.spawns_of("start").next()).expect("homestead.map has a start");
    let distance = |cell: Cell| {
        let dx = i64::from(cell.col) - i64::from(start.col);
        let dy = i64::from(cell.row) - i64::from(start.row);
        dx * dx + dy * dy
    };
    let mut cells: Vec<Cell> = (0..world.map.height())
        .flat_map(|row| (0..world.map.width()).map(move |col| Cell::new(col, row)))
        .collect();
    cells.sort_by_key(|&cell| (distance(cell), cell.row, cell.col));
    let mut trial = world.clone();
    trial.saplings = trial.saplings.max(1);
    // Grass to plant on, whatever the season: winter refuses every cell (D96).
    in_season(&mut trial, Season::Spring);
    cells.into_iter().find_map(|cell| {
        let mut player = Player::on_cell(&world.map, cell);
        player.facing = toward;
        if !can_stand(world, &player) || !in_the_open(world, &player, Cell::new(u32::MAX, u32::MAX)) {
            return None;
        }
        trial.player = player.clone();
        let spot = planting::spot(&trial).filter(|spot| spot.refused.is_none())?;
        let tree = crate::Tree {
            id: 0,
            species: Species::Pine,
            trunk: spot.cell,
            look: crate::Look::of(spot.cell),
            chops: 0,
            shake: 0,
            giant: false,
        };
        let fall = felling::preview(&tree, toward, &world.map, &world.trunks, &player);
        let row = (0..GROVE).all(|k| {
            let at = Cell::new(spot.cell.col + 2 * (k + 1), spot.cell.row);
            at.col < world.map.width() && planting::refusal(world, at).is_none()
        });
        (fall.blocked.is_none() && row).then_some(player)
    })
}

/// Steps until the train of `train_due` and `on_track` is due.
pub const TRAIN_DUE_IN: u32 = 60;

/// The crossing's top-left rail cell: the first row where the track has the
/// road beside it, gravel (D44) or dirt.
pub fn crossing(world: &World) -> Cell {
    let (w, _) = world.map.cell_size();
    let col = (rail::track(&world.map).x / w as f32) as u32;
    (0..world.map.height())
        .map(|row| Cell::new(col, row))
        .find(|cell| matches!(world.map.kind(Cell::new(cell.col - 1, cell.row)), Some("gravel" | "dirt")))
        .expect("the track crosses the rails")
}

/// Puts the cow's lead in the logger's hand, the cow `gap` behind them and the
/// sled behind it, on a straight trail of free points: behind the way they
/// face if there is room, or else to a side. With no room any way, the cow
/// stands at their feet.
pub fn lead_behind(world: &mut World) {
    let tuning = world.tuning.cow.clone();
    let feet = cow::feet(world);
    let long = (tuning.gap + tuning.sled_gap) as i32;
    let behind = world.player.facing.back();
    let trail = ([behind].into_iter().chain(Facing::ALL))
        .map(|way| {
            let (dx, dy) = way.delta();
            let trail: Vec<cow::Point> =
                (0..=long).rev().map(|k| (feet.0 + dx * k, feet.1 + dy * k)).collect();
            (way, trail)
        })
        .find(|(_, trail)| trail.iter().all(|&at| cow::free(&world.map, at)));
    let Some(cow) = world.cow.as_mut() else { return };
    cow.led = true;
    match trail {
        Some((way, trail)) => {
            cow.place = tuning.sled_gap as usize;
            cow.trail = trail;
            cow.facing = way.back();
        }
        None => {
            cow.place = 0;
            cow.trail = vec![feet];
        }
    }
}

/// The index of the standing tree nearest the map's start with two free cells
/// above and below its trunk, so the logger can stand there; ties go to the
/// lower id. Panics if no tree has them.
pub fn tree_near_start(world: &World) -> usize {
    let start = (world.map.spawns_of("start").next()).expect("homestead.map has a start");
    let free = |col: u32, row: u32| !world.map.is_solid(Cell::new(col, row));
    let distance = |cell: Cell| {
        let dx = i64::from(cell.col) - i64::from(start.col);
        let dy = i64::from(cell.row) - i64::from(start.row);
        dx * dx + dy * dy
    };
    (world.trees.iter().enumerate())
        .filter(|(_, tree)| {
            let Cell { col, row } = tree.trunk;
            !tree.giant
                && row >= 2
                && row + 2 < world.map.height()
                && [row - 2, row - 1, row + 1, row + 2]
                    .iter()
                    .all(|&r| free(col, r))
        })
        .min_by_key(|(_, tree)| (distance(tree.trunk), tree.id))
        .map(|(index, _)| index)
        .expect("a tree with room round it")
}

/// The logger standing flush against the trunk of tree `index`, on its far side
/// from `toward`, facing `toward`, so the tree is in reach: a giant's 2 by 2
/// trunk across its middle (D87).
pub fn stand_by(world: &World, index: usize, toward: Facing) -> Player {
    let tree = &world.trees[index];
    let first = world.map.cell_rect(tree.trunk);
    let side = first.w * tree.girth() as f32;
    let trunk = Rect::new(first.x, first.y, side, side);
    let (cx, bottom) = (trunk.center().x as i32, trunk.bottom() as i32);
    let feet = match toward {
        Facing::Up => (cx, bottom + BODY_H),
        Facing::Down => (cx, trunk.y as i32),
        Facing::Left => (trunk.right() as i32 + BODY_W / 2, bottom - 2),
        Facing::Right => (trunk.x as i32 - BODY_W + BODY_W / 2, bottom - 2),
    };
    let mut player = Player::standing_at(feet);
    player.facing = toward;
    player
}

/// Whether the logger could stand at `player`: on the map, on no solid cell.
pub fn can_stand(world: &World, player: &Player) -> bool {
    let rect = player.body.rect();
    map_rect(&world.map).contains_rect(rect) && !world.map.blocks(rect)
}

/// The top-left of the block of `YARD_BLOCK` cells nearest the start whose
/// every cell, and the row above it, takes a decoration (D70).
pub fn yard_block(world: &World) -> Option<Cell> {
    let start = (world.map.spawns_of("start").next()).expect("homestead.map has a start");
    let (w, h) = YARD_BLOCK;
    let distance = |cell: Cell| {
        let dx = i64::from(cell.col) - i64::from(start.col);
        let dy = i64::from(cell.row) - i64::from(start.row);
        dx * dx + dy * dy
    };
    let mut corners: Vec<Cell> = (1..world.map.height().saturating_sub(h))
        .flat_map(|row| (0..world.map.width().saturating_sub(w)).map(move |col| Cell::new(col, row)))
        .filter(|cell| distance(*cell) < 40 * 40)
        .collect();
    corners.sort_by_key(|&cell| (distance(cell), cell.row, cell.col));
    corners.into_iter().find(|&corner| {
        let cells: Vec<Cell> = (corner.row - 1..corner.row + h)
            .flat_map(|row| (corner.col..corner.col + w).map(move |col| Cell::new(col, row)))
            .collect();
        crate::decor::refusal(world, &cells).is_none()
    })
}

/// Sets `good` down with its bottom-left at `corner`, which must take it, as
/// if from the arms.
pub fn set_down(world: &mut World, good: Good, corner: Cell) {
    set_down_facing(world, good, Facing::Down, corner);
}

/// Sets `good` down facing `facing` (D105) with its bottom-left at `corner`,
/// which must take it, as if from the arms.
pub fn set_down_facing(world: &mut World, good: Good, facing: Facing, corner: Cell) {
    let held = world.arms.replace(crate::Armful { good, count: 1 });
    let cells = crate::decor::cells_from(corner, crate::decor::size_facing(good, facing));
    let refused = crate::decor::refusal(world, &cells);
    assert!(refused.is_none(), "{good:?} at {corner}: {refused:?}");
    let spot = crate::decor::Spot { corner, cells, facing, refused };
    crate::decor::place(world, &spot, &mut Vec::new());
    world.arms = held;
}

/// Whether no standing tree but the one at `trunk`, within 2 rows below their
/// feet and a column either side, would hide `player`, so a shot shows the
/// swing. Felling down, the tree being felled hides them all the same, and their
/// cap shows.
fn in_the_open(world: &World, player: &Player, trunk: Cell) -> bool {
    let feet = player.feet();
    let below = Rect::new(feet.x - 8.0, feet.y, 16.0, 16.0);
    (world.map.cells_in(below).iter())
        .all(|(cell, kind)| *kind != crate::trees::TRUNK_KIND || *cell == trunk)
}

/// The index of the standing tree nearest the map's start that the logger can
/// stand by in the open to fell `toward`, and whose fall that way is clear, or blocked when
/// `clear` is false; ties go to the lower id.
pub fn tree_to_fell(world: &World, toward: Facing, clear: bool) -> Option<usize> {
    let start = (world.map.spawns_of("start").next()).expect("homestead.map has a start");
    tree_to_fell_from(world, start, toward, clear, None)
}

/// The same, nearest `from` and of `species` if given.
pub fn tree_to_fell_from(
    world: &World,
    from: Cell,
    toward: Facing,
    clear: bool,
    species: Option<Species>,
) -> Option<usize> {
    let distance = |cell: Cell| {
        let dx = i64::from(cell.col) - i64::from(from.col);
        let dy = i64::from(cell.row) - i64::from(from.row);
        dx * dx + dy * dy
    };
    (0..world.trees.len())
        .filter(|&index| {
            let tree = &world.trees[index];
            if tree.giant || species.is_some_and(|species| species != tree.species) {
                return false;
            }
            let player = stand_by(world, index, toward);
            can_stand(world, &player)
                && in_the_open(world, &player, tree.trunk)
                && felling::target(&player, &world.map, &world.trees) == Some(index)
                && felling::preview(tree, toward, &world.map, &world.trunks, &player)
                    .blocked
                    .is_none()
                    == clear
        })
        .min_by_key(|&index| (distance(world.trees[index].trunk), world.trees[index].id))
}

/// The tree nearest the map's start that the tractor, its head flush against
/// the trunk facing `toward`, would fell with the way clear, and the middle the
/// tractor stands at for it.
pub fn tractor_by(world: &World, toward: Facing) -> Option<(usize, (i32, i32))> {
    let start = (world.map.spawns_of("start").next()).expect("homestead.map has a start");
    let distance = |cell: Cell| {
        let dx = i64::from(cell.col) - i64::from(start.col);
        let dy = i64::from(cell.row) - i64::from(start.row);
        dx * dx + dy * dy
    };
    let (w, h) = tractor::SIZE.facing(toward);
    let mut found: Vec<(i64, u32, usize, (i32, i32))> = Vec::new();
    for (index, tree) in world.trees.iter().enumerate() {
        if tree.giant {
            continue;
        }
        let trunk = world.map.cell_rect(tree.trunk);
        let (cx, cy) = (trunk.center().x as i32, trunk.center().y as i32);
        let at = match toward {
            Facing::Right => (trunk.x as i32 - w / 2, cy),
            Facing::Left => (trunk.right() as i32 + w / 2, cy),
            Facing::Down => (cx, trunk.y as i32 - h / 2),
            Facing::Up => (cx, trunk.bottom() as i32 + h / 2),
        };
        let mut probe = crate::Tractor::standing_at(at);
        probe.facing = toward;
        if !truck::fits(&world.map, probe.rect()) || probe.rect().overlaps(rail::track(&world.map)) {
            continue;
        }
        let mut seated = world.player.clone();
        truck::seat_at(&mut seated, at, toward);
        let reach = tractor::reach(&probe, tractor::End::Front);
        let cell = felling::nearest_in(&world.map, reach, probe.middle(), toward, |kind| {
            kind == crate::trees::TRUNK_KIND
        });
        if cell != Some(tree.trunk)
            || felling::preview(tree, toward, &world.map, &world.trunks, &seated).blocked.is_some()
        {
            continue;
        }
        found.push((distance(tree.trunk), tree.id, index, at));
    }
    found.into_iter().min().map(|(_, _, index, at)| (index, at))
}

/// The giant oak nearest the map's start that the logger can stand by and
/// fell with the way clear (D87), and the first way, of up, left, right and
/// down, that its fall is clear.
pub fn giant_to_fell(world: &World) -> Option<(usize, Facing)> {
    let start = (world.map.spawns_of("start").next()).expect("homestead.map has a start");
    giant_to_fell_near(world, start)
}

/// The giant oak nearest `near` that the logger can stand by and fell with
/// the way clear, and the first way its fall is clear, as `giant_to_fell`.
pub fn giant_to_fell_near(world: &World, start: Cell) -> Option<(usize, Facing)> {
    let distance = |cell: Cell| {
        let dx = i64::from(cell.col) - i64::from(start.col);
        let dy = i64::from(cell.row) - i64::from(start.row);
        dx * dx + dy * dy
    };
    let mut giants: Vec<usize> = (0..world.trees.len()).filter(|&index| world.trees[index].giant).collect();
    giants.sort_by_key(|&index| (distance(world.trees[index].trunk), world.trees[index].id));
    giants.into_iter().find_map(|index| {
        let tree = &world.trees[index];
        [Facing::Up, Facing::Left, Facing::Right, Facing::Down].into_iter().find_map(|toward| {
            let player = stand_by(world, index, toward);
            (can_stand(world, &player)
                && felling::target(&player, &world.map, &world.trees) == Some(index)
                && felling::preview(tree, toward, &world.map, &world.trunks, &player).blocked.is_none())
            .then_some((index, toward))
        })
    })
}

/// The barn, the tractor and `item` bought, `attachment` on, and the logger
/// in the tractor facing the last trunk lying, found by `facing_log`.
fn at_log_with(world: &mut World, item: Item, attachment: tractor::Attachment) {
    world.bought.extend([Item::Barn, Item::Tractor, item]);
    barn::raise(world);
    world.barn = Some(crate::Barn { built: true });
    tractor::arrive(world);
    let index = world.trunks.len() - 1;
    let (at, facing) = facing_log(world, index).expect("room for the tractor facing the trunk");
    if let Some(tractor) = world.tractor.as_mut() {
        (tractor.at, tractor.facing) = (at, facing);
    }
    tractor::put_on(world, attachment);
    tractor::board(world, &mut Vec::new());
}

/// Where the tractor stands with its rear to the stump at `cell`, in the
/// grinder's reach (D64): of the places where it fits off the track and off
/// the stump, facing any way, the one whose rear tip is nearest the stump's
/// middle.
pub fn backed_to(world: &World, cell: Cell) -> Option<((i32, i32), Facing)> {
    let rect = world.map.cell_rect(cell);
    let middle = rect.center();
    let track = rail::track(&world.map);
    let mut best: Option<(i64, (i32, i32), Facing)> = None;
    for facing in [Facing::Down, Facing::Up, Facing::Left, Facing::Right] {
        for x in rect.x as i32 - 24..rect.right() as i32 + 24 {
            for y in rect.y as i32 - 24..rect.bottom() as i32 + 24 {
                let mut probe = crate::Tractor::standing_at((x, y));
                probe.facing = facing;
                let body = probe.rect();
                if !truck::fits(&world.map, body)
                    || body.overlaps(track)
                    || body.overlaps(rect)
                    || !tractor::edge(&probe, tractor::End::Rear, tractor::GRIND_REACH).overlaps(rect)
                {
                    continue;
                }
                let off = (tractor::tip(&probe, tractor::End::Rear) - middle).length() as i64;
                if best.is_none_or(|(least, _, _)| off < least) {
                    best = Some((off, (x, y), facing));
                }
            }
        }
    }
    best.map(|(_, at, facing)| (at, facing))
}

/// Where the tractor stands facing the trunk or piece at `index` across it,
/// down at it from above or up at it from below, with the log in the `REACH`
/// of the grapple and the processor: of the places where it fits off the
/// track and off the log, the one whose nose is nearest the log's middle,
/// above it if there is one there (D60).
pub fn facing_log(world: &World, index: usize) -> Option<((i32, i32), Facing)> {
    let rect = world.trunks[index].rect(&world.map);
    let middle = rect.center();
    let track = rail::track(&world.map);
    let mut best: Option<(i64, (i32, i32), Facing)> = None;
    for facing in [Facing::Down, Facing::Up] {
        if best.is_some() {
            break;
        }
        for x in rect.x as i32..rect.right() as i32 {
            for y in rect.y as i32 - 20..rect.bottom() as i32 + 20 {
                let mut probe = crate::Tractor::standing_at((x, y));
                probe.facing = facing;
                let body = probe.rect();
                if !truck::fits(&world.map, body)
                    || body.overlaps(track)
                    || body.overlaps(rect)
                    || !tractor::front(&probe, crate::grapple::REACH).overlaps(rect)
                {
                    continue;
                }
                let off = (tractor::nose(&probe) - middle).length() as i64;
                if best.is_none_or(|(least, _, _)| off < least) {
                    best = Some((off, (x, y), facing));
                }
            }
        }
    }
    best.map(|(_, at, facing)| (at, facing))
}

/// Where the tractor, facing east, stands so the trailer straight behind it
/// has the trunk or piece at `index` in its winch's reach: of the places
/// beside it above and below where the tractor and its trailer fit off the
/// track and off the log, and the logger is not, the one nearest the log's
/// middle (D58).
pub fn trailer_by(world: &World, index: usize) -> Option<(i32, i32)> {
    let rect = world.trunks[index].rect(&world.map);
    let middle = rect.center();
    let (gap, span) = crate::trailer::lengths(world);
    let track = rail::track(&world.map);
    let mut best: Option<(i64, (i32, i32))> = None;
    let rows = (4..14).flat_map(|dy| [rect.y as i32 - dy, rect.bottom() as i32 + dy]);
    for y in rows {
        for x in rect.x as i32..rect.right() as i32 + (gap + span) as i32 {
            let mut probe = crate::Tractor::standing_at((x, y));
            probe.facing = Facing::Right;
            let body = probe.rect();
            if !truck::fits(&world.map, body) || body.overlaps(track) || body.overlaps(world.player.body.rect()) {
                continue;
            }
            let trailer = crate::Trailer::behind(&world.map, (x, y), Facing::Right, (gap, span));
            let parts = trailer.parts(span);
            if trailer.trail.len() as u32 != gap + span + 1
                || parts.iter().any(|part| part.overlaps(track) || part.overlaps(rect))
                || body.overlaps(rect)
                || !crate::trailer::reach(&trailer, span).overlaps(rect)
            {
                continue;
            }
            let off = (middle - (trailer.middle() + trailer.rear_middle(span)) * 0.5).length() as i64;
            if best.is_none_or(|(least, _)| off < least) {
                best = Some((off, (x, y)));
            }
        }
    }
    best.map(|(_, at)| at)
}

/// Where the tractor stands on the road below the saw shed's cradle, facing
/// west, so the giant on the jinker behind it lies in the bay (D87): the
/// westmost spot, along the road's middle, there is one.
pub fn bay_spot(world: &mut World) -> Option<(i32, i32)> {
    let bay = crate::shed::bay(world);
    let (keep, log) = (world.tractor.clone(), world.jinker.as_ref().and_then(|jinker| jinker.log.clone()));
    let mut found = None;
    'search: for y in [bay.y as i32 + 12, bay.y as i32 + 16, bay.y as i32 + 20] {
        for x in (bay.x as i32..bay.right() as i32).step_by(2) {
            if let Some(tractor) = world.tractor.as_mut() {
                (tractor.at, tractor.facing) = ((x, y), Facing::Left);
            }
            crate::jinker::hitch(world, log.clone());
            let body = world.tractor.as_ref().map(|tractor| tractor.rect());
            if body.is_some_and(|body| truck::fits(&world.map, body)) && crate::shed::in_bay(world) {
                found = Some((x, y));
                break 'search;
            }
        }
    }
    world.tractor = keep;
    crate::jinker::hitch(world, log);
    found
}

/// Where the tractor stands facing up below the saw shed's beam rack, the
/// grapple on its front reaching it (D87): the first place, from the left on
/// the nearest row, where it and the jinker behind it fit off the truck.
pub fn rack_spot(world: &mut World) -> Option<(i32, i32)> {
    let rack = crate::shed::rack_rect(world);
    let keep = world.tractor.clone();
    let log = world.jinker.as_ref().and_then(|jinker| jinker.log.clone());
    let truck = world.truck.as_ref().map(|truck| truck.rect());
    let mut found = None;
    'search: for y in rack.bottom() as i32..rack.bottom() as i32 + 40 {
        for x in (rack.x as i32 - 8..rack.right() as i32 + 8).step_by(2) {
            if let Some(tractor) = world.tractor.as_mut() {
                (tractor.at, tractor.facing) = ((x, y), Facing::Up);
            }
            crate::jinker::hitch(world, log.clone());
            let body = world.tractor.as_ref().map(|tractor| tractor.rect());
            let fits = body.is_some_and(|body| truck::fits(&world.map, body) && !truck.is_some_and(|truck| truck.overlaps(body)));
            if fits && crate::grapple::rack_at(world) && crate::jinker::check(world).is_ok() {
                found = Some((x, y));
                break 'search;
            }
        }
    }
    world.tractor = keep;
    crate::jinker::hitch(world, log);
    found
}

/// Where the tractor stands, and which way it faces, so the jinker's front
/// bunk behind it has the butt of the giant's log at `index` in its winch's
/// reach (D87): of the cells' middles round the butt where the tractor and
/// the bunk fit off the track and off the log, the one whose bunk is nearest
/// the butt's middle.
pub fn jinker_by(world: &World, index: usize) -> Option<((i32, i32), Facing)> {
    let log = &world.trunks[index];
    let butt = crate::jinker::butt_rect(&world.map, log);
    let whole = log.rect(&world.map);
    let middle = butt.center();
    let gap = world.tuning.jinker.gap;
    let track = rail::track(&world.map);
    let mut best: Option<(i64, (i32, i32), Facing)> = None;
    let (w, h) = world.map.cell_size();
    let (w, h) = (w as i32, h as i32);
    for facing in [Facing::Up, Facing::Down, Facing::Left, Facing::Right] {
        for x in (butt.x as i32 - 48..butt.right() as i32 + 48).filter(|x| x.rem_euclid(w) == w / 2) {
            for y in (butt.y as i32 - 48..butt.bottom() as i32 + 48).filter(|y| y.rem_euclid(h) == h / 2) {
                let mut probe = crate::Tractor::standing_at((x, y));
                probe.facing = facing;
                let body = probe.rect();
                if !truck::fits(&world.map, body) || body.overlaps(track) || body.overlaps(whole) {
                    continue;
                }
                let path = crate::Trailer::behind(&world.map, (x, y), facing, (gap, 0));
                if path.trail.len() as u32 != gap + 1 || path.rect().overlaps(whole) || path.rect().overlaps(track) {
                    continue;
                }
                let jinker = crate::Jinker { path, log: None, winch: None };
                if !crate::jinker::reach(&jinker).overlaps(butt) {
                    continue;
                }
                let off = (jinker.middle() - middle).length() as i64;
                if best.is_none_or(|(least, _, _)| off < least) {
                    best = Some((off, (x, y), facing));
                }
            }
        }
    }
    best.map(|(_, at, facing)| (at, facing))
}

/// The logger just below the butt of `trunk`, lying across, facing up at it:
/// their body under the trunk's first pixels, the trunk in reach.
pub fn below_butt(map: &Map, trunk: &crate::Trunk) -> Player {
    let rect = trunk.rect(map);
    let x = if trunk.toward == Facing::Right { rect.x + 3.0 } else { rect.right() - 3.0 };
    let mut player = Player::standing_at((x as i32, rect.bottom() as i32 + BODY_H));
    player.facing = Facing::Up;
    player
}

/// The index of the standing tree nearest the map's start that grows an 11 m
/// trunk, that the logger can fell east in the open with the way clear, and
/// below whose trunk's butt, once felled, they can stand; ties go to the lower
/// id.
pub fn trunk_to_buck(world: &World) -> Option<usize> {
    let start = (world.map.spawns_of("start").next()).expect("homestead.map has a start");
    let distance = |cell: Cell| {
        let dx = i64::from(cell.col) - i64::from(start.col);
        let dy = i64::from(cell.row) - i64::from(start.row);
        dx * dx + dy * dy
    };
    (0..world.trees.len())
        .filter(|&index| {
            let tree = &world.trees[index];
            if tree.giant {
                return false;
            }
            let player = stand_by(world, index, Facing::Right);
            let lying = crate::Trunk {
                id: 0,
                species: tree.species,
                tree: tree.id,
                base: tree.trunk,
                toward: Facing::Right,
                offset: 0,
                half_meters: tree.length(),
                crown: true,
                girth: 1,
            };
            tree.length() == BY_TRUNK_LENGTH
                && can_stand(world, &player)
                && felling::target(&player, &world.map, &world.trees) == Some(index)
                && felling::preview(tree, Facing::Right, &world.map, &world.trunks, &player)
                    .blocked
                    .is_none()
                && can_stand(world, &below_butt(&world.map, &lying))
                && wood::footprint(&world.map, tree.trunk, Facing::Right, tree.length())
                    .overlaps(felling::reach(&below_butt(&world.map, &lying)))
        })
        .min_by_key(|&index| (distance(world.trees[index].trunk), world.trees[index].id))
}
