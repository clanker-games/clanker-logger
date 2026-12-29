//! Regrowing the giants and the maple (D87, M17f): Otto's ask for oak
//! quarters, 3 m or longer, posted once oak is known, and Hank's for maple;
//! each done, the farm sells acorns or maple saplings, a few a week, refused
//! once the week's are bought until the seventh morning after the first; an
//! acorn planted only at a giant's place, clearing its stump, growing over 30
//! mornings into a giant, a paler dot on the map while it grows and keeping
//! the oak rows on the board; a maple sapling only on the far bank, a maple in
//! 12 mornings; and a save keeping them. The plan's check: from `regrow`,
//! Otto's ask finished, the week's 3 acorns bought and a fourth refused until the 7th
//! morning, one planted on a giant's stump, a save made halfway loading with
//! it still growing, and the grown giant felled.

use crate::common;

use common::{A, held, no_calls, press, world_at};
use engine::prelude::*;
use logger::overview::{self, Mark};
use logger::planting::{self, Plant, Refusal};
use logger::quests::{self, Quest};
use logger::save::{self, Kept};
use logger::shed;
use logger::shop::{self, Item};
use logger::tips::{Note, Tips};
use logger::{Event, Piece, Species, Store, World, clock, giants, orders, river};

fn mornings(world: &mut World, count: u32) -> Vec<Event> {
    let mut events = Vec::new();
    for _ in 0..count {
        clock::morning(world, false, &mut events);
    }
    world.check_invariants().unwrap();
    events
}

fn quarter(world: &mut World, half_meters: u32) -> Piece {
    Piece {
        id: world.ids.next_id(),
        species: Species::Oak,
        tree: 0,
        half_meters,
        crown: false,
    }
}

/// The site of the giant felled at `regrow`, by its stump.
fn stump_site(world: &World) -> (u32, u32) {
    let stump = world.stumps.iter().find(|stump| stump.giant).expect("the giant's stump");
    giants::site_at(stump.cell).expect("a giant's place")
}

/// Hands Otto twelve oak quarters off the truck's bed, six at a time, the
/// last of them 4 m long.
fn finish_otto(world: &mut World) -> Vec<Event> {
    let quarters = (0..12).map(|index| quarter(world, if index % 6 == 5 { 8 } else { 6 })).collect();
    hand_otto(world, quarters)
}

/// Hands Otto `quarters` off the truck's bed, six at a time.
fn hand_otto(world: &mut World, quarters: Vec<Piece>) -> Vec<Event> {
    world.bought.push(Item::Truck);
    logger::truck::arrive(world);
    let mut events = Vec::new();
    for bed in quarters.chunks(6) {
        world.truck.as_mut().unwrap().load = bed.to_vec();
        quests::give_from_bed(world, Quest::Oaks, &mut events);
    }
    events
}

#[test]
fn otto_asks_for_oak_once_it_is_known_and_three_meters_or_longer_will_do() {
    let mut world = world_at("square");
    assert!(!quests::board(&world).contains(&Quest::Oaks));
    world.known.push(Species::Oak);
    assert!(quests::board(&world).contains(&Quest::Oaks));
    assert_eq!(quests::wanted(Quest::Oaks), "12 oak 3m+");
    assert_eq!(Quest::Oaks.giver(), logger::folk::Who::Otto);
    // A short quarter is not wanted, one of 3 m or longer is.
    world.quests.taken.push(Quest::Oaks);
    world.bought.push(Item::Truck);
    logger::truck::arrive(&mut world);
    let (short, long, longer) = (quarter(&mut world, 4), quarter(&mut world, 6), quarter(&mut world, 8));
    world.truck.as_mut().unwrap().load = vec![short, long, longer];
    assert_eq!(quests::on_bed(&world, Quest::Oaks), 2);
}

#[test]
fn the_farm_sells_acorns_once_otto_has_his_oak_a_few_a_week() {
    let mut world = world_at("regrow");
    assert!(!shop::for_sale(&world, Store::Farm).contains(&Item::Acorn));
    let money = world.money;
    let events = finish_otto(&mut world);
    assert!(events.iter().any(|event| matches!(event, Event::Given { quest: Quest::Oaks, count: 6, given: 6 })), "{events:?}");
    assert!(events.contains(&Event::QuestDone { quest: Quest::Oaks, pay: 1100, money: money + 1100 }), "{events:?}");
    assert!(world.truck.as_ref().unwrap().load.is_empty());
    let farm = shop::for_sale(&world, Store::Farm);
    assert!(farm.contains(&Item::Acorn) && !farm.contains(&Item::MapleSapling), "{farm:?}");

    // The week's few; one more refused until the seventh morning.
    let week = world.tuning.shop.acorns_a_week;
    assert_eq!(week, 3);
    let day = world.clock.day;
    world.money = 5000;
    assert_eq!(shop::left(&world, Item::Acorn), Some(week));
    for left in (0..week).rev() {
        assert!(shop::buy(&mut world, Item::Acorn, &mut Vec::new()));
        assert_eq!(shop::left(&world, Item::Acorn), Some(left));
    }
    assert_eq!(world.acorns, week);
    assert_eq!(world.money, 5000 - 1000 * week);
    let mut events = Vec::new();
    assert!(!shop::buy(&mut world, Item::Acorn, &mut events));
    assert_eq!(events, [Event::ShelfEmpty { item: Item::Acorn, refill: day + 7 }]);
    assert_eq!(logger::sound::of(&events[0]), Some("refused"));
    mornings(&mut world, 6);
    assert_eq!(shop::left(&world, Item::Acorn), Some(0));
    mornings(&mut world, 1);
    assert_eq!(shop::left(&world, Item::Acorn), Some(week));
    assert!(shop::buy(&mut world, Item::Acorn, &mut Vec::new()));
    world.check_invariants().unwrap();
}

/// Takes away every giant still standing, as if felled and hauled off, their
/// trunks' cells grass again.
fn fell_every_giant(world: &mut World) {
    let trunks: Vec<_> = world.trees.iter().filter(|tree| tree.giant).flat_map(|tree| tree.trunk_cells()).collect();
    world.trees.retain(|tree| !tree.giant);
    for cell in trunks {
        world.map.set(cell, logger::trees::GROUND_KIND);
    }
    world.check_invariants().unwrap();
}

#[test]
fn oak_that_has_run_out_is_grown_again_with_neither_otto_nor_the_nursery() {
    let mut world = world_at("regrow");
    world.tuning.seasons.days = 1000;
    logger::scenarios::in_season(&mut world, logger::seasons::Season::Spring);
    // One giant left standing, and the farm still has none.
    let last = world.trees.iter().find(|tree| tree.giant).cloned().expect("a giant");
    fell_every_giant(&mut world);
    let mut one_left = world.clone();
    for cell in last.trunk_cells() {
        one_left.map.set(cell, logger::trees::TRUNK_KIND);
    }
    one_left.trees.push(last);
    one_left.check_invariants().unwrap();
    assert!(!shop::on_sale(&one_left, Item::Acorn));
    one_left.money = 5000;
    assert!(!shop::buy(&mut one_left, Item::Acorn, &mut Vec::new()));

    // None standing and no oak anywhere: what was a dead end is not.
    assert!(!orders::oak_left(&world));
    assert!(!quests::done(&world, Quest::Oaks));
    let farm = shop::for_sale(&world, Store::Farm);
    assert!(farm.contains(&Item::Acorn) && !farm.contains(&Item::MapleSapling), "{farm:?}");

    // A save from such a game loads with them on sale.
    let loaded = World::load(1, common::tuning_at("clearing"), &Save::of(&save::kept(&world))).unwrap();
    assert!(!giants::any_standing(&loaded));
    assert!(shop::for_sale(&loaded, Store::Farm).contains(&Item::Acorn));

    // At the price and by the week as ever.
    let (day, week) = (world.clock.day, world.tuning.shop.acorns_a_week);
    world.money = 10_000;
    for _ in 0..week {
        assert!(shop::buy(&mut world, Item::Acorn, &mut Vec::new()));
    }
    assert_eq!(world.money, 10_000 - 1000 * week);
    let mut events = Vec::new();
    assert!(!shop::buy(&mut world, Item::Acorn, &mut events));
    assert_eq!(events, [Event::ShelfEmpty { item: Item::Acorn, refill: day + 7 }]);

    // Planted and growing they stay on sale; the giant grown, they go, and
    // felled it brings them back, with the oak Otto asks for.
    press(&mut world, A);
    let acorn = world.planted.last().expect("the acorn planted").id;
    mornings(&mut world, 29);
    assert!(shop::on_sale(&world, Item::Acorn) && orders::oak_left(&world));
    mornings(&mut world, 1);
    assert!(giants::any_standing(&world) && !shop::on_sale(&world, Item::Acorn));
    held(&mut world, Input::NONE, 1);
    let new = Note::New(vec![Item::Acorn]);
    world.tips = Tips { seen: world.tips.seen.clone(), listed: world.tips.listed.clone(), ..Tips::default() };
    let events = held(&mut world, A, 48 * 10 + 60);
    assert!(events.iter().any(|event| matches!(event, Event::TreeFelled { tree, .. } if *tree == acorn)), "{events:?}");
    assert!(shop::on_sale(&world, Item::Acorn));
    // The tips' band says so.
    assert_eq!(logger::hud::line(&new.line(&world)), "New at FARM: Acorn");
    let told = world.tips.showing.iter().map(|(note, _)| note).chain(&world.tips.queue).filter(|note| **note == new);
    assert_eq!(told.count(), 1, "{:?}", world.tips);
    world.check_invariants().unwrap();

    // Its log in the saw shed's cradle, as the jinker lays it, three cuts of
    // 3 m are the twelve quarters, and Otto takes them.
    let index = world.trunks.iter().position(|trunk| trunk.tree == acorn).expect("its log");
    let log = world.trunks.remove(index);
    assert_eq!(log.species, Species::Oak);
    shed::begin(&mut world);
    shed::morning(&mut world, &mut Vec::new());
    world.shed.as_mut().unwrap().cradle = Some(log);
    world.stock.clear();
    for _ in 0..3 {
        shed::saw(&mut world, shed::Cut::Quarters { half_meters: 6 }, &mut Vec::new());
    }
    let quarters: Vec<_> = world.stock.drain(..).filter(|piece| piece.species == Species::Oak).collect();
    assert_eq!(quarters.len(), 12);
    hand_otto(&mut world, quarters);
    assert!(quests::done(&world, Quest::Oaks));
}

#[test]
fn the_farm_menu_shows_what_is_left_this_week() {
    let mut world = common::at_door(common::priced("town"), Store::Farm);
    world.known.push(Species::Oak);
    world.quests.done.push(Quest::Oaks);
    world.money = 5000;
    press(&mut world, A);
    assert_eq!(world.menu.map(|menu| menu.store), Some(Store::Farm));
    let rows = logger::menu::lines(&world);
    assert!(rows.iter().any(|row| row.contains("Acorn") && row.contains("3 left") && row.contains("$1000")), "{rows:?}");
    world.seeds.acorns = shop::Shelf { bought: 3, refill: world.clock.day + 7 };
    let rows = logger::menu::lines(&world);
    assert!(rows.iter().any(|row| row.contains("Acorn") && row.contains("0 left")), "{rows:?}");
}

#[test]
fn an_acorn_grows_only_where_a_giant_stood_clearing_its_stump() {
    let mut world = world_at("regrow");
    world.acorns = 1;
    let site = stump_site(&world);
    let spot = planting::spot(&world).expect("planting offered");
    assert_eq!(spot.plant, Plant::Acorn);
    assert_eq!(spot.cell, giants::trunk_of(site));
    assert_eq!(spot.refused, None);
    assert_eq!(logger::hud::line(&logger::hud::hints(&world)), "Z plant acorn 1");

    // A giant still standing at its place takes none.
    let standing = world.trees.iter().find(|tree| tree.giant).unwrap();
    let other = giants::SITES[giants::site_of(standing).unwrap()];
    assert_eq!(planting::acorn_refusal(&world, other), Some(Refusal::Taken { id: standing.id }));

    // Away from a giant's place, with only acorns in hand, it is refused.
    let mut away = world.clone();
    away.player.body.y -= 10 * 8;
    assert_eq!(giants::site_at(planting::ahead(&away.player, &away.map).unwrap()), None);
    assert_eq!(planting::spot(&away).and_then(|spot| spot.refused), Some(Refusal::Hills));

    let events = no_calls(press(&mut world, A));
    assert!(matches!(events[..], [Event::Planted { left: 0, .. }]), "{events:?}");
    assert_eq!(world.acorns, 0);
    assert!(!world.stumps.iter().any(|stump| stump.giant), "the stump is cleared");
    let young = world.planted.last().unwrap().clone();
    assert_eq!((young.species, young.cell), (Species::Oak, giants::trunk_of(site)));
    for cell in young.cells() {
        assert_eq!(world.map.kind(cell), Some(planting::SAPLING_KIND));
    }
    world.check_invariants().unwrap();
}

#[test]
fn a_growing_acorn_is_a_paler_dot_on_the_map_and_keeps_oak_on_the_board() {
    let mut world = world_at("regrow");
    world.acorns = 1;
    press(&mut world, A);
    // Every other giant gone, the acorn alone keeps oak coming.
    let site = stump_site_or_planted(&world);
    world.trees.retain(|tree| !tree.giant);
    for &other in &giants::SITES {
        if other != site {
            for cell in giants::site_cells(other) {
                if world.map.kind(cell) == Some(logger::trees::TRUNK_KIND) {
                    world.map.set(cell, logger::trees::GROUND_KIND);
                }
            }
        }
    }
    world.stumps.clear();
    world.check_invariants().unwrap();
    assert!(orders::oak_left(&world));
    assert!(orders::on_board(&world).contains(&Species::Oak));
    let start = Input { start: true, ..Input::NONE };
    common::hold(&mut world, start, 1);
    common::hold(&mut world, Input::NONE, 1);
    assert!(overview::open(&world));
    let list = common::draw_list(&world);
    let marks: Vec<_> = (list.tagged(logger::hud::HUD_TAG))
        .filter(|command| command.tag.is_some_and(|tag| tag.id == Mark::Acorn.id()))
        .collect();
    assert_eq!(marks.len(), 2, "one ringed dot");
    assert!(marks.iter().any(|command| matches!(command.op, Op::Rect { color, .. } if color == overview::ACORN_COLOR)));
    assert!(overview::key_at(&world).iter().any(|&(.., text)| text == "Young oak"));
}

fn stump_site_or_planted(world: &World) -> (u32, u32) {
    let young = world.planted.iter().find(|young| young.species == Species::Oak).unwrap();
    giants::site_at(young.cell).unwrap()
}

#[test]
fn hank_asks_for_maple_and_a_maple_sapling_grows_only_on_the_far_bank() {
    let mut world = world_at("regrow");
    assert!(!quests::board(&world).contains(&Quest::Maples));
    world.known.push(Species::Maple);
    assert!(quests::board(&world).contains(&Quest::Maples));
    assert_eq!(quests::wanted(Quest::Maples), "8 maple 4m");
    quests::deliver(&mut world, Quest::Maples, &mut Vec::new());
    assert!(shop::for_sale(&world, Store::Farm).contains(&Item::MapleSapling));
    let week = world.tuning.shop.maple_saplings_a_week;
    assert_eq!(week, 8);
    world.money = 1000;
    for left in (0..week).rev() {
        assert!(shop::buy(&mut world, Item::MapleSapling, &mut Vec::new()));
        assert_eq!(shop::left(&world, Item::MapleSapling), Some(left));
    }
    assert!(!shop::buy(&mut world, Item::MapleSapling, &mut Vec::new()));
    assert_eq!((world.maples, world.money), (week, 1000 - 100 * week));

    // In the hills, maple saplings are refused.
    assert_eq!(planting::spot(&world).map(|spot| (spot.plant, spot.refused)), Some((Plant::Maple, Some(Refusal::FarBank))));
    // On the far bank's grass, one is planted and is a maple in 12 mornings.
    let cell = far_bank_grass(&world);
    assert!(river::far_bank(&world.map, cell));
    assert_eq!(planting::refusal(&world, cell), None);
    planting::plant_as(&mut world, Plant::Maple, cell, &mut Vec::new());
    assert_eq!(world.maples, week - 1);
    world.check_invariants().unwrap();
    let id = world.planted.last().unwrap().id;
    assert!(mornings(&mut world, 11).iter().all(|event| !matches!(event, Event::TreeGrown { .. })));
    let events = mornings(&mut world, 1);
    assert!(events.contains(&Event::TreeGrown { tree: id }), "{events:?}");
    let tree = world.trees.iter().find(|tree| tree.id == id).unwrap();
    assert_eq!((tree.species, tree.giant, tree.trunk), (Species::Maple, false, cell));
    // The homestead is no far bank.
    assert!(!river::far_bank(&world.map, Cell::new(20, 20)));
}

/// A cell of grass on the far bank that takes a sapling, by the maples.
fn far_bank_grass(world: &World) -> Cell {
    let maple = world.trees.iter().find(|tree| tree.species == Species::Maple).unwrap().trunk;
    (0..20)
        .flat_map(|dy| (0..20).map(move |dx| Cell::new(maple.col + dx, maple.row + dy)))
        .find(|&cell| planting::refusal(world, cell).is_none() && river::far_bank(&world.map, cell))
        .expect("grass by a maple")
}

#[test]
fn the_plan_s_check_acorns_bought_planted_on_a_stump_and_the_grown_giant_felled() {
    let mut world = world_at("regrow");
    // A year with no winter in its thirty mornings: winter's rest is
    // `tests/seasons.rs`'s (D96).
    world.tuning.seasons.days = 1000;
    logger::scenarios::in_season(&mut world, logger::seasons::Season::Spring);
    finish_otto(&mut world);
    assert!(quests::done(&world, Quest::Oaks));
    let day = world.clock.day;
    let week = world.tuning.shop.acorns_a_week;
    world.money = 10_000;
    for _ in 0..week {
        assert!(shop::buy(&mut world, Item::Acorn, &mut Vec::new()));
    }
    let mut events = Vec::new();
    assert!(!shop::buy(&mut world, Item::Acorn, &mut events));
    assert_eq!(events, [Event::ShelfEmpty { item: Item::Acorn, refill: day + 7 }]);

    // Planted on the giant's stump.
    let site = stump_site(&world);
    let events = no_calls(press(&mut world, A));
    assert!(matches!(events[..], [Event::Planted { left, .. }] if left == week - 1), "{events:?}");
    let acorn = world.planted.last().unwrap().id;
    assert!(mornings(&mut world, 6).iter().all(|event| !matches!(event, Event::TreeGrown { .. })));
    assert!(!shop::buy(&mut world, Item::Acorn, &mut Vec::new()), "not before the seventh morning");
    mornings(&mut world, 1);
    assert!(shop::buy(&mut world, Item::Acorn, &mut Vec::new()));
    mornings(&mut world, 8);

    // A save made halfway loads with the acorn still growing.
    let kept = save::kept(&world);
    assert_eq!((kept.acorns, kept.seeds.acorns.bought), (week, 0), "the shelf full again");
    let loaded = World::load(1, common::tuning_at("clearing"), &Save::of(&kept)).unwrap();
    loaded.check_invariants().unwrap();
    let young = loaded.planted.iter().find(|young| young.id == acorn).expect("the acorn growing");
    assert_eq!((young.species, young.stage, young.cell), (Species::Oak, 15, giants::trunk_of(site)));
    assert_eq!(loaded.acorns, week);
    assert_eq!(loaded.seeds, world.seeds);
    assert_eq!(Kept::default().acorns, 0);

    // Thirty mornings in, a giant stands at its place, to fell.
    assert!(mornings(&mut world, 14).iter().all(|event| !matches!(event, Event::TreeGrown { .. })));
    let events = mornings(&mut world, 1);
    assert!(events.contains(&Event::TreeGrown { tree: acorn }), "{events:?}");
    let tree = world.trees.iter().find(|tree| tree.id == acorn).unwrap();
    assert!(tree.giant);
    assert_eq!(giants::site_of(tree), Some(giants::SITES.iter().position(|&s| s == site).unwrap()));
    let events = held(&mut world, A, 48 * 10 + 60);
    assert!(events.iter().any(|event| matches!(event, Event::TreeFelled { tree, .. } if *tree == acorn)), "{events:?}");
    assert!(world.trunks.iter().any(|trunk| trunk.tree == acorn && trunk.species == Species::Oak));
    world.check_invariants().unwrap();
}

#[test]
fn a_save_from_before_the_farm_sold_seeds_has_none() {
    let kept = Kept::default();
    assert_eq!((kept.acorns, kept.maples, kept.seeds), (0, 0, shop::Seeds::default()));
    let world = world_at("regrow");
    assert_eq!(save::kept(&world).acorns, 0);
    assert!(Plant::Acorn.in_hand(&world) == 0);
}
