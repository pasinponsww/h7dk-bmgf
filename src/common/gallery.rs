//! The photo gallery: a little engine pulls the photos across the screen as
//! polaroid carriages, round and round, while the dog hops about in front.
//!
//! As everywhere else on the screen, where everything is comes from the time
//! alone, so nothing has to be remembered from one frame to the next.

/// Width of a carriage: a polaroid round a 128 x 128 photo.
pub const CAR_W: i32 = 144;
/// Height of a carriage, with room under the photo for its number.
pub const CAR_H: i32 = 160;
/// The photo's gap from the carriage's top and sides.
pub const PHOTO_INSET: i32 = 8;
/// Width and height of the photo in a carriage.
pub const PHOTO_SIDE: u16 = 128;
/// From the front of one carriage to the front of the next.
pub const PITCH: i32 = 166;
/// How fast the train goes, in pixels a second.
pub const SPEED: u32 = 30;
/// The top edge of the rail.
pub const RAIL_Y: i32 = 216;
/// The bottom edge of the carriages, which ride on wheels above the rail.
pub const CAR_BOTTOM: i32 = 196;
/// A train has at least this many carriages, so it always fills the screen.
pub const MIN_CARS: usize = 4;
/// Where the engine's left edge is when the gallery opens.
const START_X: i32 = 24;

/// How far the train has gone `since_ms` after the gallery opened, in pixels.
pub fn travelled(since_ms: u32) -> i32 {
    i32::try_from(u64::from(since_ms) * u64::from(SPEED) / 1_000).unwrap_or(i32::MAX)
}

/// How many carriages the engine pulls for `photos` photos: one each, and
/// the photos over again if there are fewer than [`MIN_CARS`].
pub fn cars(photos: usize) -> usize {
    photos.max(MIN_CARS)
}

/// What rides in slot `j` of the train: the engine, a carriage (with its
/// number, from 0), or nothing (the gap of empty track before the engine,
/// so the last carriage never looks pushed by it).
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Slot {
    /// The engine, at the front.
    Engine,
    /// Carriage `n`, counted from the engine.
    Car(usize),
    /// Empty track.
    Gap,
}

/// The slots of a train of `cars` carriages: the engine, the carriages, the gap.
pub fn slots(cars: usize) -> usize {
    cars + 2
}

/// What is in slot `j` of a train of `cars` carriages.
pub fn slot(j: usize, cars: usize) -> Slot {
    match j {
        0 => Slot::Engine,
        j if j <= cars => Slot::Car(j - 1),
        _ => Slot::Gap,
    }
}

/// The left edge on the screen of slot `j` of a train of `cars` carriages
/// that has gone `travelled` pixels. The train runs right to left and round
/// again: a slot that leaves on the left comes back on the right once the
/// whole train has gone by.
pub fn slot_x(j: usize, cars: usize, travelled: i32) -> i32 {
    let ring = i32::try_from(slots(cars)).unwrap_or(i32::MAX / PITCH) * PITCH;
    let j = i32::try_from(j).unwrap_or(0);
    (START_X + j * PITCH - travelled + PITCH).rem_euclid(ring) - PITCH
}

/// Where the dog is in its hopping, at one moment.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct Hop {
    /// The left edge of its drawing area on the screen.
    pub x: i32,
    /// How high it is off the ground, in pixels.
    pub lift: i32,
    /// Mid-hop, rather than resting between hops.
    pub airborne: bool,
}

/// How long the dog rests between hops.
const REST_MS: u32 = 900;
/// How long one hop takes.
const HOP_MS: u32 = 560;
/// How high a hop goes, in pixels.
pub const HOP_PX: i32 = 44;
/// The left edge of the dog's leftmost resting spot.
const SPOT_LEFT: i32 = 40;
/// How far apart its resting spots are.
const SPOT_STEP: i32 = 70;

fn hash(mut v: u32) -> u32 {
    v ^= v >> 16;
    v = v.wrapping_mul(0x7feb_352d);
    v ^= v >> 15;
    v = v.wrapping_mul(0x846c_a68b);
    v ^ (v >> 16)
}

/// Resting spot `k`: the dog hops four spots to the right and four back,
/// a little off the even steps each time.
fn spot(k: u32) -> i32 {
    let along = [0, 1, 2, 3, 4, 3, 2, 1][(k % 8) as usize];
    let jitter = i32::try_from(hash(k) % 25).unwrap_or(0) - 12;
    SPOT_LEFT + along * SPOT_STEP + jitter
}

/// Where the dog is `since_ms` after the gallery opened: it rests, then hops
/// on to the next spot in a high arc, again and again.
pub fn hop(since_ms: u32) -> Hop {
    let period = REST_MS + HOP_MS;
    let k = since_ms / period;
    let phase = since_ms % period;
    let from = spot(k);
    let Some(air) = phase.checked_sub(REST_MS) else {
        return Hop {
            x: from,
            lift: 0,
            airborne: false,
        };
    };
    let p = i32::try_from(air * 1_000 / HOP_MS).unwrap_or(1_000);
    let to = spot(k + 1);
    Hop {
        x: from + (to - from) * p / 1_000,
        lift: 4 * HOP_PX * p * (1_000 - p) / 1_000_000,
        airborne: true,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::SCREEN_W;

    #[test]
    fn the_train_moves_left_at_its_speed() {
        assert_eq!(travelled(0), 0);
        assert_eq!(travelled(1_000), 30);
        let (a, b) = (slot_x(1, 6, travelled(0)), slot_x(1, 6, travelled(2_000)));
        assert_eq!(a - b, 60);
    }

    #[test]
    fn the_engine_leads_and_the_carriages_follow_in_order() {
        let cars = 6;
        assert_eq!(slot(0, cars), Slot::Engine);
        assert_eq!(slot(1, cars), Slot::Car(0));
        assert_eq!(slot(6, cars), Slot::Car(5));
        assert_eq!(slot(7, cars), Slot::Gap);
        // At the start, the engine is on the left and carriage 0 behind it.
        assert_eq!(slot_x(0, cars, 0), START_X);
        assert_eq!(slot_x(1, cars, 0), START_X + PITCH);
        // Nothing but empty track in front of the engine.
        assert!(slot_x(cars + 1, cars, 0) + CAR_W <= START_X);
    }

    #[test]
    fn every_slot_comes_round_again() {
        let cars = 5;
        let ring = i32::try_from(slots(cars)).unwrap() * PITCH;
        for j in 0..slots(cars) {
            for t in [0, 17, 400, 1_234] {
                assert_eq!(slot_x(j, cars, t), slot_x(j, cars, t + ring));
                let x = slot_x(j, cars, t);
                assert!((-PITCH..ring - PITCH).contains(&x), "{x}");
            }
        }
    }

    #[test]
    fn a_short_album_still_fills_the_screen_with_no_slot_shown_twice() {
        for photos in 0..3 {
            let cars = cars(photos);
            assert_eq!(cars, MIN_CARS);
            let ring = i32::try_from(slots(cars)).unwrap() * PITCH;
            assert!(ring >= i32::from(SCREEN_W) + 2 * PITCH);
        }
        assert_eq!(cars(21), 21);
    }

    #[test]
    fn the_dog_rests_then_hops_in_an_arc_and_stays_on_screen() {
        let rest = hop(100);
        assert!(!rest.airborne && rest.lift == 0);
        let top = hop(REST_MS + HOP_MS / 2);
        assert!(top.airborne);
        assert!((HOP_PX - 2..=HOP_PX).contains(&top.lift), "{}", top.lift);
        let landed = hop(REST_MS + HOP_MS);
        assert_eq!(landed.lift, 0);
        assert_eq!(landed.x, spot(1), "it lands on the next spot");
        let dog_w = i32::try_from(ui::mascot::W).unwrap() * 2;
        for t in (0..60_000).step_by(37) {
            let h = hop(t);
            assert!(
                h.x >= 0 && h.x + dog_w <= i32::from(SCREEN_W),
                "{t}: {}",
                h.x
            );
            assert!((0..=HOP_PX).contains(&h.lift));
        }
    }

    #[test]
    fn the_dog_goes_back_and_forth_across_the_screen() {
        let xs: [i32; 8] = core::array::from_fn(|k| spot(u32::try_from(k).unwrap()));
        let (lo, hi) = (*xs.iter().min().unwrap(), *xs.iter().max().unwrap());
        assert!(hi - lo > 200, "{xs:?}");
    }
}
