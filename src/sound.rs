//! The sound each event plays (D30), by its name in `assets/sounds.toml`. The
//! game holds no samples: `play` plays the sound the moment the step runs, and
//! `sim` writes its name beside the event.

use crate::animals::Voice;
use crate::{Clock, Event, Tool, trees};

/// The cow's moos (D35), three recordings of one cow: `LeadTaken`'s `moo` names
/// one, from 1.
pub const MOOS: [&str; 3] = ["moo_1", "moo_2", "moo_3"];

/// The animals' calls (D37), recordings from the engine's library, each
/// `Called`'s `take` naming one, from 1: a blackbird's alarm, a robin's song, a
/// red fox's bark and a tawny owl's hoot.
pub const BIRD_ALARMS: [&str; 3] = ["bird_alarm_1", "bird_alarm_2", "bird_alarm_3"];
pub const BIRD_SONGS: [&str; 4] = ["bird_song_1", "bird_song_2", "bird_song_3", "bird_song_4"];
pub const FOX_BARKS: [&str; 2] = ["fox_bark_1", "fox_bark_2"];
pub const OWL_HOOTS: [&str; 2] = ["owl_hoot_1", "owl_hoot_2"];

/// The recordings of `voice`.
pub fn calls(voice: Voice) -> &'static [&'static str] {
    match voice {
        Voice::Alarm => &BIRD_ALARMS,
        Voice::Song => &BIRD_SONGS,
        Voice::Bark => &FOX_BARKS,
        Voice::Hoot => &OWL_HOOTS,
    }
}

/// How many recordings `voice` has to pick from.
pub fn takes(voice: Voice) -> usize {
    calls(voice).len()
}

/// The moo the cow gives at this step of the day, from 1: one of `MOOS` by a
/// hash of the day and its step, so it changes from one taking of the lead to
/// the next as if at random, the same every run, and drawn from no `Rng`, so
/// the orders' draws are left alone. Each play of it differs a little more by
/// its `vary`. The same moo twice running is one time in three.
pub fn moo(clock: &Clock) -> u32 {
    1 + trees::hash(clock.day, clock.tick) % MOOS.len() as u32
}

/// Where `event`'s sound is in the world (D38), for those whose place is not
/// the logger's: an animal's call, the crossing's bell, the church's bell and
/// the train's whistle, a big animal's hoof (D106), and the cow shut in its
/// pasture (D121).
/// Every other sound is the logger's own, or the warehouse's, or a tone of
/// sleep, at the middle of the view or no place at all, so it has none.
pub fn at(event: &Event) -> Option<(f32, f32)> {
    match *event {
        Event::Called { x, y, .. }
        | Event::TrainDue { x, y, .. }
        | Event::Bell { x, y }
        | Event::ChurchBell { x, y }
        | Event::TrainHeld { x, y }
        | Event::TrainCalled { x, y }
        | Event::Grazes { x, y, .. }
        | Event::Hoof { x, y } => Some((x, y)),
        _ => None,
    }
}

/// The sound `event` plays, or None for an event that is heard as another's:
/// the train leaving, and the order rotated off the board and a sapling grown
/// into a pine in the night, and the barn built (D56), under the morning's chime; and an animal startled,
/// which is silent, a bird's alarm heard as its own `Called` (D36, D37); and
/// the trip to town or home, a fade with no sound of its own yet (D46); and
/// getting up from a seat, which is quiet (D70).
pub fn of(event: &Event) -> Option<&'static str> {
    Some(match event {
        Event::Chopped { tool: Tool::Chainsaw, .. } | Event::SaplingChopped { tool: Tool::Chainsaw, .. } => {
            "chainsaw"
        }
        Event::Chopped { .. } | Event::SaplingChopped { .. } => "chop",
        Event::SaplingCleared { .. } => "plant",
        Event::StumpGround { .. } => "grind",
        Event::StumpCleared { .. } => "split",
        Event::CutStruck { tool: Tool::Axe, .. } => "bite",
        Event::CutStruck { tool: Tool::BowSaw, .. } => "saw",
        Event::CutStruck { tool: Tool::Chainsaw | Tool::Grinder, .. } => "chainsaw",
        Event::Worked { tool: Tool::Axe, .. } => "bite",
        Event::Worked { tool: Tool::BowSaw, .. } => "saw",
        Event::Worked { tool: Tool::Chainsaw | Tool::Grinder, .. } => "chainsaw",
        Event::Made { .. } => "stack",
        Event::TreeFelled { .. } => "fell",
        Event::Bucked { .. } => "split",
        Event::Lifted { .. } | Event::TookOut { .. } => "lift",
        Event::PutDown { .. } | Event::Loaded { .. } => "thud",
        Event::Placed { .. } => "stack",
        Event::PickedUp { .. } => "lift",
        Event::Sat { .. } => "sit",
        Event::Delivered { .. } | Event::Unloaded { .. } | Event::GoodsUnloaded { .. } | Event::Shelved { .. } => "stack",
        Event::Boarded => "truck_start",
        // The mowers (D91) borrow the tractor's start and the lead's let-go.
        Event::MowerStarted | Event::MowerTaken => "tractor_start",
        Event::MowerLeft => "let_go",
        Event::TractorStarted => "tractor_start",
        Event::Gripped { .. } => "head",
        Event::Attached { .. } | Event::Hitched { .. } => "hitch",
        Event::SaplingsStored { .. } | Event::SaplingsTaken { .. } => "plant",
        Event::Grappled { .. } => "head",
        Event::Sawing { .. } => "chainsaw",
        Event::Winching { .. } => "winch",
        Event::Winched { .. } => "bed",
        Event::RolledOff { .. } | Event::LaidIn { .. } => "thud",
        Event::ShedSawing { .. } => "chainsaw",
        Event::Sawn { .. } => "stack",
        Event::BeamCut { .. } | Event::BeamRacked { .. } => "thud",
        Event::BeamGrappled { .. } => "head",
        Event::GotOut => "door",
        Event::GateOpened { .. } | Event::GateShut { .. } => "gate",
        Event::GateRefused { .. } => "refused",
        Event::TruckLoaded { .. } | Event::GoodsLoaded { .. } | Event::CarLoaded { .. } => "bed",
        Event::Shipped { .. } => "thud",
        Event::CoalTipped { .. } => "thud",
        Event::CoalFull => "refused",
        Event::ShipmentIn { .. } => "stack",
        Event::MillLoaded { .. } => "bed",
        Event::CabinLog { .. } => "stack",
        Event::CabinRepaired => "bought",
        Event::KilnLoaded { .. } => "stack",
        Event::KilnLit { .. } => "kiln_lit",
        Event::CharcoalTaken { .. } => "lift",
        Event::Launched { .. } => "splash",
        // Fishing and the book (D101).
        Event::Cast { .. } | Event::FishAway { .. } | Event::Released { .. } => "plop",
        Event::Bite { .. } => "nibble",
        Event::FishCaught { .. } => "splash",
        Event::Discovered { .. } => "paper",
        Event::Landed { .. } => "stack",
        Event::FellRefused { .. }
        | Event::GiantRefused { .. }
        | Event::LiftRefused { .. }
        | Event::PutDownRefused { .. }
        | Event::StockFull { .. }
        | Event::TruckFull { .. }
        | Event::CarFull { .. }
        | Event::MillFull { .. }
        | Event::CabinRefused { .. }
        | Event::KilnRefused { .. }
        | Event::SleepRefused
        | Event::TrailerFull { .. }
        | Event::JinkerFull { .. }
        | Event::CradleFull { .. }
        | Event::SawRefused { .. }
        | Event::SwapRefused { .. }
        | Event::HitchRefused { .. }
        | Event::BedTooShort { .. }
        | Event::BedFull { .. }
        | Event::ShelfFull { .. }
        | Event::TakeRefused { .. }
        | Event::SetDownRefused { .. }
        | Event::PlaceRefused { .. }
        | Event::GetOutRefused
        | Event::OrderRefused { .. }
        | Event::PurchaseRefused { .. }
        | Event::ShelfEmpty { .. }
        | Event::SaleRefused { .. }
        | Event::MakeRefused { .. }
        | Event::TripRefused { .. }
        | Event::TimberShort { .. } => "refused",
        Event::OrderFilled { .. } | Event::GoodSold { .. } => "coin",
        Event::ScrapSold { .. } => "scrap",
        Event::Bought { .. } | Event::LotCleared { .. } => "bought",
        Event::LeadTaken { moo } | Event::Grazes { moo, .. } => MOOS[(*moo as usize).clamp(1, MOOS.len()) - 1],
        Event::LeadDropped => "let_go",
        Event::TrainDue { .. } | Event::Bell { .. } => "bell",
        Event::ChurchBell { .. } => "church_bell",
        Event::TrainHeld { .. } | Event::TrainCalled { .. } => "whistle",
        Event::Slept { .. } => "sleep",
        Event::Talked { .. } | Event::VowsLine { .. } => "talk",
        Event::EndingPage { .. } | Event::ReadBoard | Event::ReadSign { .. } | Event::QuestTaken { .. } => "paper",
        Event::Reminded { .. } | Event::Given { .. } => "talk",
        Event::QuestDone { .. } => "bought",
        Event::QuestRefused { .. } => "refused",
        Event::ProjectTaken { .. } => "paper",
        Event::ProjectRefused { .. } | Event::SiteRefused { .. } => "refused",
        Event::SiteGiven { .. } => "stack",
        Event::ProjectFramed { .. } => "bought",
        Event::Morning { .. } => "morning",
        Event::Planted { .. } => "plant",
        Event::PlantRefused { .. } => "refused",
        Event::Called { voice, take, .. } => {
            let calls = calls(*voice);
            calls[(*take as usize).clamp(1, calls.len()) - 1]
        }
        Event::Footstep { ground } => ground.sound(),
        Event::Hoof { .. } => "hoof",
        Event::Engine { vehicle, .. } => vehicle.sound(),
        Event::Gust => "gust",
        Event::TrainPassed { .. }
        | Event::OrderRotated { .. }
        | Event::TreeGrown { .. }
        | Event::BarnBuilt
        | Event::LotRoped { .. }
        | Event::ProjectStood { .. }
        | Event::ShedBuilt
        | Event::CharcoalMade { .. }
        | Event::Startled { .. }
        | Event::Traveled { .. }
        | Event::StoodUp { .. }
        | Event::ReeledIn
        | Event::Parked { .. } => return None,
    })
}
