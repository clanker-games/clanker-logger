//! Sounds (D30): every event's sound is one the assets define and every sound
//! is played by some event, the crossing's bell rings as its lamps change while
//! it warns, and the sounds of one action are heard in a run.

use crate::common;

use common::{held, world_at};
use engine::assets::Assets;
use engine::prelude::*;
use logger::animals::{Kind, Voice};
use logger::music::Tune;
use logger::rail::FLASH_STEPS;
use logger::scenarios::TRAIN_DUE_IN;
use logger::planting::Refusal;
use logger::sound::{self, MOOS};
use logger::town::{Burden, Place};
use logger::{Clock, Event, Facing, Good, Item, Tool, World, workshop};

/// One of every kind of event.
fn every_event() -> Vec<Event> {
    let mut events = vec![
        Event::Chopped { tree: 1, chops: 1, tool: Tool::Axe },
        Event::Chopped { tree: 1, chops: 1, tool: Tool::Chainsaw },
        Event::FellRefused { tree: 1, toward: Facing::Up },
        Event::SaplingChopped { sapling: 5, chops: 1, tool: Tool::Axe },
        Event::SaplingChopped { sapling: 5, chops: 1, tool: Tool::Chainsaw },
        Event::SaplingCleared { sapling: 5, cell: Cell::new(30, 50) },
        Event::StumpGround { stump: 1, bites: 1 },
        Event::StumpCleared { stump: 1, cell: Cell::new(30, 50) },
        Event::TreeFelled { tree: 1, trunk: 2, toward: Facing::Up, meters: 11.0 },
        Event::CutStruck { trunk: 2, bites: 1, tool: Tool::Axe },
        Event::CutStruck { trunk: 2, bites: 1, tool: Tool::BowSaw },
        Event::CutStruck { trunk: 2, bites: 1, tool: Tool::Chainsaw },
        Event::Bucked { trunk: 2, into: [2, 3], meters: [3.0, 8.0] },
        Event::Lifted { trunk: 2, kg: 60 },
        Event::LiftRefused { trunk: 3, kg: 160 },
        Event::PutDown { trunk: 2 },
        Event::PutDownRefused { trunk: 2 },
        Event::Delivered { piece: 2, stock: 1 },
        Event::StockFull { piece: 2 },
        Event::OrderFilled { order: 1, pay: 90, money: 90 },
        Event::OrderRefused { order: 1, short: 1 },
        Event::ScrapSold { piece: 2, pay: 6, money: 6 },
        Event::Bought { item: Item::Cow, price: 500, money: 0 },
        Event::PurchaseRefused { item: Item::Cow, price: 500, money: 0 },
        Event::Worked { good: Good::Stool, strokes: 1, tool: Tool::Axe },
        Event::Worked { good: Good::Stool, strokes: 1, tool: Tool::BowSaw },
        Event::Worked { good: Good::Stool, strokes: 1, tool: Tool::Chainsaw },
        Event::Made { good: Good::Stool, shelf: 1 },
        Event::MakeRefused { good: Good::Stool, why: workshop::Refusal::ShelfFull },
        Event::GoodSold { good: Good::Stool, pay: 30, money: 30 },
        Event::LeadTaken { moo: 1 },
        Event::LeadTaken { moo: 2 },
        Event::LeadTaken { moo: 3 },
        Event::LeadDropped,
        Event::Grazes { moo: 1, x: 40.0, y: 90.0 },
        Event::Loaded { trunk: 3, kg: 160 },
        Event::Boarded,
        Event::GotOut,
        Event::GetOutRefused,
        Event::TruckLoaded { piece: 2, load: 1 },
        Event::TruckFull { piece: 2 },
        Event::Unloaded { pieces: 4, stock: 4 },
        Event::GoodsLoaded { good: Good::Stool, count: 2, load: 1 },
        Event::BedFull { good: Good::Stool },
        Event::GoodsUnloaded { goods: 2, shelf: 2 },
        Event::TookOut { piece: Some(2), good: None, count: 1 },
        Event::TookOut { piece: None, good: Some(Good::Stool), count: 2 },
        Event::TakeRefused { why: logger::warehouse::TakeRefusal::TooHeavy(100) },
        Event::Shelved { good: Good::Stool, count: 2, shelf: 2 },
        Event::ShelfFull { good: Good::Stool },
        Event::SetDownRefused { good: Good::Stool },
        Event::Placed { decor: 9, good: Good::Bench, cell: Cell::new(30, 50) },
        Event::PlaceRefused { good: Good::Bench, why: logger::decor::Refusal::Ground },
        Event::PickedUp { decor: 9, good: Good::Bench },
        Event::Sat { decor: 9 },
        Event::StoodUp { decor: 9 },
        Event::GateOpened { decor: 9 },
        Event::GateShut { decor: 9 },
        Event::GateRefused { decor: 9, why: logger::gate::Refusal::Cow },
        Event::Parked { stop: logger::errand::Stop::Home1 },
        Event::Given { quest: logger::quests::Quest::Fence, count: 1, given: 1 },
        Event::TrainDue { heading: Facing::Down, x: 620.0, y: 380.0 },
        Event::Bell { x: 620.0, y: 380.0 },
        Event::TrainHeld { x: 620.0, y: 300.0 },
        Event::TrainPassed { heading: Facing::Down },
        Event::Slept { day: 1 },
        Event::Morning { day: 2, slept: true },
        Event::OrderRotated { order: 1 },
        Event::Planted { sapling: 5, cell: Cell::new(30, 50), left: 4 },
        Event::PlantRefused { cell: Cell::new(30, 50), why: Refusal::Ground },
        Event::TreeGrown { tree: 5 },
        Event::Startled { animal: 3, kind: Kind::Deer },
        Event::Traveled { to: Place::Town },
        Event::TripRefused { why: Burden::Leading },
        Event::TripRefused { why: Burden::Tractor },
        Event::TripRefused { why: Burden::Truck },
        Event::TripRefused { why: Burden::Mower },
        Event::Talked { who: logger::folk::Who::Mabel, line: 0 },
        Event::ReadBoard,
        Event::VowsLine { line: 0 },
        Event::EndingPage { page: 0 },
        Event::ReadSign { project: logger::projects::Project::Stage },
        Event::QuestTaken { quest: logger::quests::Quest::Fence },
        Event::QuestRefused { quest: logger::quests::Quest::Fence },
        Event::Reminded { who: logger::folk::Who::Mabel, quest: logger::quests::Quest::Fence },
        Event::QuestDone { quest: logger::quests::Quest::Fence, pay: 160, money: 160 },
        Event::TractorStarted,
        Event::MowerStarted,
        Event::MowerTaken,
        Event::MowerLeft,
        Event::Gripped { tree: 4 },
        Event::Attached { end: logger::End::Rear, attachment: Some(logger::Attachment::Trailer) },
        Event::SwapRefused { end: logger::End::Rear, logs: 1 },
        Event::Grappled { piece: 4 },
        Event::BedTooShort { piece: 4, half_meters: 22 },
        Event::Sawing { trunk: 4 },
        Event::Winching { piece: 4 },
        Event::Winched { piece: 4, load: 1 },
        Event::TrailerFull { piece: 4 },
        Event::RolledOff { trunk: 4 },
        Event::BarnBuilt,
        Event::MillLoaded { piece: 4, river: 1 },
        Event::MillFull { piece: 4 },
        Event::CabinLog { piece: 4, left: 7 },
        Event::CabinRefused { piece: 4, half_meters: 6 },
        Event::ProjectTaken { project: logger::projects::Project::Stage },
        Event::ProjectRefused { project: logger::projects::Project::Stage },
        Event::SiteGiven {
            project: logger::projects::Project::Stage,
            piece: Some(4),
            good: None,
            count: 1,
            left: 15,
        },
        Event::SiteRefused { project: logger::projects::Project::Stage },
        Event::ProjectFramed { project: logger::projects::Project::Stage, pay: 500, money: 900 },
        Event::ProjectStood { project: logger::projects::Project::Stage },
        Event::ChurchBell { x: 0.0, y: 0.0 },
        Event::CabinRepaired,
        Event::KilnLoaded { kiln: logger::kiln::Which::Old, pieces: 1, fuel: true, charge: 0 },
        Event::KilnRefused { kiln: logger::kiln::Which::Old, piece: Some(4), why: logger::kiln::Refusal::Length },
        Event::KilnLit { kiln: logger::kiln::Which::Old },
        Event::CharcoalMade { kiln: logger::kiln::Which::Old, bags: 2 },
        Event::CharcoalTaken { kiln: logger::kiln::Which::Old, count: 2 },
        Event::SleepRefused,
        Event::Launched { piece: 4 },
        Event::Cast { x: 100.0, y: 80.0 },
        Event::ReeledIn,
        Event::Bite { fish: logger::fishing::Fish::Perch },
        Event::FishCaught { fish: logger::fishing::Fish::Perch, cm: 20, new: true, best: true },
        Event::FishAway { fish: logger::fishing::Fish::Perch },
        Event::Released { fish: logger::fishing::Fish::Perch },
        Event::Discovered { entry: logger::book::Entry::Owl },
        Event::Landed { pieces: 1, landing: 1 },
        Event::TimberShort { item: Item::Barn, have: 2, need: 8 },
        Event::LotRoped { item: Item::Barn, by: logger::barn::Blocker::Vehicle },
        Event::LotCleared { item: Item::Barn },
    ];
    // Every footfall, the hoof, each engine and the gust (D106).
    for ground in logger::ambient::Ground::ALL {
        events.push(Event::Footstep { ground });
    }
    events.push(Event::Hoof { x: 0.0, y: 0.0 });
    for vehicle in logger::ambient::Vehicle::ALL {
        events.push(Event::Engine { vehicle, moving: true });
    }
    events.push(Event::Gust);
    // Every recording of every animal's call (D37).
    for voice in Voice::ALL {
        for take in 1..=sound::takes(voice) as u32 {
            events.push(Event::Called { animal: None, voice, take, x: 0.0, y: 0.0 });
        }
    }
    events
}

/// The sounds no event plays that go round, each a voice named from the state
/// while it lasts (the engine's A113): the train going by (D109) and the
/// truck's engine (D111).
const VOICES: [&str; 2] = ["train_rumble", "truck_engine"];

/// Whether no event plays the sound `name`: a voice, one of those or a tune
/// (D113, `tests/music.rs`).
fn is_voice(name: &str) -> bool {
    VOICES.contains(&name) || Tune::ALL.iter().any(|tune| tune.sound() == name)
}

#[test]
fn every_voice_goes_round_in_two_seconds() {
    for name in VOICES {
        let sound = assets().sound(name).expect(name);
        let round = sound.sound();
        assert!((round.seconds() - 2.0).abs() < 0.01, "`{name}` goes round in 2 s, {}", round.seconds());
    }
}

fn assets() -> &'static Assets {
    Assets::cached(World::ASSETS).expect("the assets load")
}

#[test]
fn every_sound_an_event_names_is_in_the_assets_and_every_sound_is_played() {
    let events = every_event();
    if let Err(problem) = check_sounds::<World>(&events) {
        panic!("{problem:?}");
    }
    let played: Vec<&str> = events.iter().filter_map(World::sound).collect();
    for sound in assets().sounds() {
        if is_voice(&sound.name) {
            continue;
        }
        assert!(played.contains(&sound.name.as_str()), "no event plays `{}`", sound.name);
    }
    // Only the train leaving, the order rotated off and a pine grown in the
    // night, an animal startled (D36), the trip to town or home (D46), a
    // fade with no sound of its own yet, the barn built at morning (D56),
    // heard under the morning's chime, the truck parked in town (D59),
    // heard as the logger gets out, getting up from a seat (D70), a kiln's
    // charcoal made at morning (D86) and a project of the town standing at
    // morning (D88), under its chime, a lot roped off (D100), heard as the
    // purchase it comes with, and a line reeled in with nothing on it (D101)
    // are silent.
    let silent: Vec<&Event> = events.iter().filter(|e| World::sound(e).is_none()).collect();
    assert_eq!(silent.len(), 12, "{silent:?}");
}

#[test]
fn a_refusal_sounds_alike_wherever_it_comes_from_and_unlike_any_success() {
    let refused = [
        "fell_refused",
        "lift_refused",
        "put_down_refused",
        "stock_full",
        "order_refused",
        "purchase_refused",
        "make_refused",
        "plant_refused",
        "truck_full",
        "get_out_refused",
        "trip_refused",
        "quest_refused",
        "timber_short",
        "lot_blocked",
        "swap_refused",
        "trailer_full",
        "bed_too_short",
        "bed_full",
        "shelf_full",
        "take_refused",
        "set_down_refused",
        "place_refused",
        "gate_refused",
        "mill_full",
        "cabin_refused",
        "kiln_refused",
        "sleep_refused",
        "project_refused",
        "site_refused",
    ];
    let events = every_event();
    for event in &events {
        let kind = event_type(event);
        let sound = World::sound(event);
        if refused.contains(&kind.as_str()) {
            assert_eq!(sound, Some("refused"), "{kind}");
        } else {
            assert_ne!(sound, Some("refused"), "{kind}");
        }
    }
}

#[test]
fn every_sound_is_short_and_none_clips() {
    for sound in assets().sounds() {
        let samples = sound.sound();
        let peak = samples.samples.iter().fold(0.0f32, |peak, s| peak.max(s.abs()));
        assert!(peak < 0.95, "`{}` peaks at {peak}", sound.name);
        // The longest an event plays is a tree coming down, 1.8 s; a voice
        // goes round for as long as it is named (D109), and a tune is a
        // minute (D113).
        if is_voice(&sound.name) {
            continue;
        }
        assert!(samples.seconds() < 2.0, "`{}` lasts {} s", sound.name, samples.seconds());
    }
    // The bell rings on under the next strike, as a bell does, but it is down
    // to a tenth before the lamps change and it rings again.
    let bell = assets().sound("bell").expect("a bell").sound().makeup();
    let ring = FLASH_STEPS as f32 / 60.0;
    assert!(bell.rise + bell.fall < ring, "the bell is at a tenth after {} s", bell.rise + bell.fall);
}

#[test]
fn the_moos_are_a_cow_heard_on_small_speakers_and_as_loud_as_one_another() {
    // `moo_1.wav` to `moo_3.wav`, recordings of one cow cut by
    // `scripts/cut_moos.py` (D35): each over a second, swelling out of a quiet
    // start to its loudest near its end, half its energy between 200 and 600 Hz,
    // which small speakers play, and each at the energy the made moo had.
    for name in MOOS {
        let moo = assets().sound(name).expect("a moo").sound();
        assert!(moo.seconds() > 1.0, "`{name}` lasts {} s", moo.seconds());
        let makeup = moo.makeup();
        let half = makeup.half_hz.expect("a pitch");
        assert!((200.0..600.0).contains(&half), "`{name}`: {makeup}");
        assert!(makeup.rise > 0.5, "`{name}` swells: {makeup}");
        let energy = moo.energy_db().expect("an energy");
        assert!((energy + 18.5).abs() < 0.5, "`{name}` at {energy} dB");
    }
}

#[test]
fn taking_the_lead_moos_one_of_three_as_if_at_random() {
    // `sound::moo` picks by a hash of the day and its step (D35): over a minute
    // of steps each moo comes about a third of the time, the moo changes from
    // step to step, and the same step of the same day gives the same moo.
    let mut clock = Clock::new();
    let mut count = [0; 3];
    let mut changes = 0;
    let mut last = 0;
    for tick in 0..3600 {
        clock.tick = tick;
        let moo = sound::moo(&clock);
        assert!((1..=3).contains(&moo), "moo {moo}");
        count[moo as usize - 1] += 1;
        changes += usize::from(moo != last);
        last = moo;
        assert_eq!(moo, sound::moo(&clock));
    }
    for n in count {
        assert!((1000..1400).contains(&n), "{count:?}");
    }
    assert!(changes > 2000, "the moo changes {changes} times in 3600 steps");
    let event = Event::LeadTaken { moo: 2 };
    assert_eq!(World::sound(&event), Some("moo_2"));
}

#[test]
fn the_blows_on_wood_sound_of_wood_and_not_of_hiss() {
    // What the owner heard as a blow on wood, of the chop (the engine's
    // docs/sound-design.md): half the energy between 200 and 600 Hz, no third
    // of an octave holding near half, which rings hollow, and quickly down.
    for name in ["chop", "bite", "thud", "stack"] {
        let makeup = assets().sound(name).expect(name).sound().makeup();
        let half = makeup.half_hz.expect("a pitch");
        assert!((200.0..600.0).contains(&half), "`{name}`: half under {half} Hz");
        assert!(makeup.bands[0].0 < 0.45, "`{name}`: {makeup}");
        assert!(makeup.fall < 0.1, "`{name}`: {makeup}");
    }
}

#[test]
fn the_bell_rings_as_the_lamps_change_while_the_crossing_warns() {
    let mut world = world_at("train_due");
    let warn = (world.tuning.rail.warn * 60.0).round() as u32;
    let mut rings = Vec::new();
    for frame in 1..=TRAIN_DUE_IN + warn + 120 {
        for event in held(&mut world, Input::NONE, 1) {
            if World::sound(&event) == Some("bell") {
                rings.push(frame);
            }
        }
    }
    // `TrainDue` rings the first, then each change of the lamps until the
    // train enters: three times a second over the 5 s of warning.
    let due = TRAIN_DUE_IN;
    let mut want = vec![due];
    want.extend((1..warn / FLASH_STEPS).map(|n| due + n * FLASH_STEPS - 1));
    assert_eq!(rings, want);
    assert_eq!(rings.len() as u32, warn / FLASH_STEPS);
}

#[test]
fn felling_a_tree_is_heard_chop_by_chop_and_then_its_crash() {
    let run = common::run("ready_to_fell", "a:400");
    let mut runner = run.runner();
    while runner.frame() < run.end() {
        runner.step();
    }
    let sounds: Vec<&str> = (runner.events().iter())
        .filter(|e| !common::is_call(&e.event))
        .filter_map(|e| World::sound(&e.event))
        .collect();
    assert_eq!(sounds, ["chop", "chop", "chop", "chop", "chop", "chop", "fell"]);
}
