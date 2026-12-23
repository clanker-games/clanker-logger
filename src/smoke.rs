//! The train's smoke (D28): a puff from the funnel every few steps while the
//! engine is on the map, each drifting west and up at its own pace and growing
//! as it goes, kept in the state and drawn over every figure of the world, so
//! the plume shows over the woods from the warehouse door.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::rail::{RailTuning, funnel};
use crate::{World, camera, map_rect};

pub const SMOKE_TAG: &str = "smoke";
/// The tag of the old smoke's layers, and the seed of the holes in it.
pub const SMOKE_LAYER_TAG: &str = "smoke_thin";
const SMOKE_SEED: u32 = 28;

/// The colors of a puff of smoke: its body in shade, its paler side and its lit
/// top.
pub const SMOKE: Color = Color::hex(0x9a9ba3);
pub const SMOKE_MID: Color = Color::hex(0xc4cfdc);
pub const SMOKE_LIGHT: Color = Color::hex(0xf2efe0);

/// A puff of smoke: where it left the funnel, its age in steps, and its own
/// share of the drift west, from 0.85 to 1.15, of a drift up or down, from -1
/// to 1, and of the size, from 0.5 to 1.5, so the plume
/// billows rather than running in a straight line.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Puff {
    pub from: Vec2,
    pub age: u32,
    pub drift: Vec2,
    pub size: f32,
}

/// A number from 0.5 to 1.5 for puff `serial`'s part `part`, by a hash: the same
/// every run, and drawn from no `Rng`, so the smoke leaves the orders' draws
/// alone.
pub fn share(serial: u32, part: u32) -> f32 {
    let mut h = serial.wrapping_mul(0x9e37_79b9) ^ part.wrapping_mul(0x85eb_ca6b);
    h ^= h >> 15;
    h = h.wrapping_mul(0x2c1b_3c6d);
    h ^= h >> 12;
    0.5 + (h % 1001) as f32 / 1000.0
}

/// Ages the puffs, drops the spent ones, and puffs from the funnel while it is
/// on the map.
pub fn step(world: &mut World, tuning: &RailTuning) {
    let life = RailTuning::steps(tuning.smoke_life);
    let rail = &mut world.rail;
    for puff in &mut rail.puffs {
        puff.age += 1;
    }
    rail.puffs.retain(|puff| puff.age < life);
    let Some(train) = &rail.train else { return };
    let Some(at) = funnel(train, &world.map) else { return };
    if map_rect(&world.map).contains(at) && train.age.is_multiple_of(tuning.smoke_every.max(1)) {
        let serial = rail.puffed;
        rail.puffed = rail.puffed.wrapping_add(1);
        rail.puffs.push(Puff {
            from: at,
            age: 0,
            drift: vec2(1.0 + (share(serial, 0) - 1.0) * 0.3, (share(serial, 1) - 1.0) * 2.0),
            size: share(serial, 2),
        });
    }
}

/// Where a puff is now, and its radius: it swells to `smoke_size` over the
/// first third of its life and thins away over the last third.
pub fn puff_at(puff: &Puff, tuning: &RailTuning) -> (Vec2, f32) {
    let t = puff.age as f32 * DT;
    let drift = vec2(-tuning.smoke_drift * puff.drift.x, -tuning.smoke_rise + tuning.smoke_drift * 0.1 * puff.drift.y);
    let at = puff.from + drift * t;
    let life = (puff.age as f32 / RailTuning::steps(tuning.smoke_life).max(1) as f32).min(1.0);
    let swell = (life * 3.0).min(1.0) * ((1.0 - life) * 3.0).min(1.0);
    (at, 1.5 + (tuning.smoke_size * puff.size - 1.5).max(0.0) * swell)
}

/// The circles a puff is drawn as, each its middle and its radius.
type Lobes = [(Vec2, f32); 2];

/// The two lobes a puff is made of, so none is a disc: the second to a side its
/// `seed` picks, and smaller.
fn lobes(at: Vec2, r: f32, seed: u32) -> Lobes {
    let way = (share(seed, 7) - 0.5) * std::f32::consts::TAU;
    [(at, r * 0.86), (at + vec2(way.cos(), way.sin() * 0.7) * (r * 0.55), r * 0.66)]
}

/// One small puff alone, a kiln's: its body, its lit side and its top,
/// so it shows on snow as well as on grass.
pub fn billow(at: Vec2, r: f32, seed: u32, tag: (&'static str, u32), d: &mut DrawList) {
    for (at, r) in lobes(at, r, seed) {
        d.circle(at, r, SMOKE).tag(tag.0, tag.1);
    }
    if r > 2.0 {
        d.circle(at - vec2(0.8, 0.8), r * 0.6, SMOKE_MID).tag(tag.0, tag.1);
        d.circle(at - vec2(1.4, 1.4), r * 0.3, SMOKE_LIGHT).tag(tag.0, tag.1);
    }
}

/// The ages smoke breaks up at, oldest first, each the share of a puff's life it
/// has come to and how much of it is gone by then.
const THINNING: [(f32, f32); 6] = [(0.9, 0.55), (0.8, 0.4), (0.66, 0.32), (0.5, 0.26), (0.36, 0.16), (0.0, 0.0)];

/// The smoke, over every figure of the world: each puff's body in shade, over
/// them all the paler side of each, and last their lit tops, so
/// the plume is one cloud and not a string of discs (D112). The older it is the
/// more holes there are in it, so it thins away over the woods.
pub fn draw(world: &World, d: &mut DrawList) {
    let tuning = &world.tuning.rail;
    let view = camera::view(world.camera);
    let life = RailTuning::steps(tuning.smoke_life).max(1);
    let puffs: Vec<(u32, Lobes, f32, f32)> = (world.rail.puffs.iter().enumerate())
        .map(|(index, puff)| {
            let (at, r) = puff_at(puff, tuning);
            (index as u32, at, r, puff)
        })
        .filter(|(_, at, r, _)| at.x + r >= view.x && at.x - r <= view.right() && at.y + r >= view.y && at.y - r <= view.bottom())
        .map(|(index, at, r, puff)| (index, lobes(at, r, (puff.drift.y * 1000.0) as i32 as u32), r, puff.age as f32 / life as f32))
        .collect();
    let mut younger = f32::MAX;
    for (from, gone) in THINNING {
        let these: Vec<_> = puffs.iter().filter(|(_, _, _, age)| (from..younger).contains(age)).collect();
        younger = from;
        if these.is_empty() {
            continue;
        }
        if gone > 0.0 {
            d.layer();
        }
        for (inset, up, color) in [(0.0, 0.0, SMOKE), (1.0, 0.8, SMOKE_MID), (2.2, 1.6, SMOKE_LIGHT)] {
            for (index, lobes, _, _) in these.iter().filter(|(_, _, r, _)| *r > 1.0 + inset) {
                for &(at, r) in lobes.iter().filter(|(_, r)| *r > inset + 0.6) {
                    d.circle(at - vec2(up, up), r - inset, color).tag(SMOKE_TAG, *index);
                }
            }
        }
        if gone > 0.0 {
            d.end_layer().dissolve(gone, SMOKE_SEED).tag(SMOKE_LAYER_TAG, 0);
        }
    }
}

pub fn check(world: &World) -> Result<(), String> {
    let life = RailTuning::steps(world.tuning.rail.smoke_life);
    if let Some(puff) = world.rail.puffs.iter().find(|puff| puff.age >= life) {
        return Err(format!("a puff of smoke {} steps old outlived its {life}", puff.age));
    }
    Ok(())
}
