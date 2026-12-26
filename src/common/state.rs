//! The application state and its tuning constants. In the firmware the
//! `Model` is an RTIC shared resource: every task reads and writes it, and RTIC
//! makes sure two tasks never do so at the same time.

use geometry::{Point, Rect};

use crate::calendar::Date;
use crate::save::{Progress, Resume};
use crate::story::{full_mask, Story};

/// Logical screen width in pixels (the 4.3" LCD on the STM32H735G-DK).
pub const SCREEN_W: i16 = 480;
/// Logical screen height in pixels.
pub const SCREEN_H: i16 = 272;

/// Idle time before an unfound object pulses as a hint.
pub const NUDGE_AFTER_MS: u32 = 3_000;
/// Minimum time between two hints.
pub const NUDGE_EVERY_MS: u32 = 3_000;
/// Idle time after which "Next" unlocks by itself.
pub const UNLOCK_AFTER_MS: u32 = 9_000;
/// How long both LEDs stay on after a tap on an object.
pub const FLASH_MS: u32 = 350;
/// A touch this close to the NO button makes it jump (pixels).
pub const DODGE_RADIUS: i16 = 40;
/// After this many jumps the NO button gives up.
pub const MAX_DODGES: u8 = 5;
/// Width of the NO button once it has given up.
pub const GIVE_UP_W: i16 = 120;
/// The celebration screen returns to the intro after this much idle time.
pub const IDLE_RESET_MS: u32 = 60_000;
/// Where the "Next" button is on story pages.
pub const NEXT_BUTTON: Rect = Rect::new(356, 214, 100, 40);
/// The "Start again" button on the celebration screen.
pub const RESTART_BUTTON: Rect = Rect::new(260, 206, 160, 48);
/// Where the NO button starts on the question screen.
pub const INITIAL_NO: Rect = Rect::new(300, 110, 96, 44);
/// The part of the screen the NO button may jump around in. It stays below
/// the question text and away from the edges.
pub const NO_AREA: Rect = Rect::new(10, 104, 460, 158);
/// Gap kept between the NO and YES buttons when NO jumps.
pub const YES_PAD: i16 = 24;
/// How many random spots NO tries on each jump.
pub const JUMP_TRIES: usize = 64;
/// How long the dog stays in love after being petted.
pub const PET_MS: u32 = 1_800;
/// After this long untouched on the intro, the dog starts playing to get
/// attention.
pub const ATTRACT_AFTER_MS: u32 = 30_000;
/// Untouched this long while waiting (intro or celebration), the screen dims.
pub const DIM_AFTER_MS: u32 = 120_000;
/// Untouched this long, the screen goes off until a touch wakes it.
pub const SLEEP_AFTER_MS: u32 = 300_000;

/// How awake the screen is.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Power {
    /// On, as usual.
    Awake,
    /// Dimmed, still showing.
    Dim,
    /// Backlight off, nothing drawn.
    Asleep,
}

/// A finale slide can be tapped on to the next once it has been up this long.
pub const SLIDE_MIN_MS: u32 = 1_500;
/// A finished heart stays on screen this long before the question opens.
pub const TRACE_ADMIRE_MS: u32 = 1_400;
/// Where a chapter's polaroid sits once every object is found: over the
/// objects, a white frame round a 128 x 128 photo with room for a caption.
pub const PHOTO_CARD: Rect = Rect::new(286, 24, 144, 172);
/// The dog sprite's size in sprite pixels (see `ui::mascot`).
const DOG_W: i16 = ui::mascot::W as i16;
const DOG_H: i16 = ui::mascot::H as i16;
/// In the gallery the dog hops along the ground: the bottom of its drawing
/// area, standing.
pub const GALLERY_GROUND: i16 = 262;
/// Screen pixels per sprite pixel for the dog in the gallery.
const GALLERY_SCALE: u8 = 2;

/// Where the dog sits in a scene: its top-left corner and how many screen
/// pixels wide each sprite pixel is. In the gallery, where it hops about,
/// this is where it starts.
pub const fn dog_spot(scene: Scene) -> (i16, i16, u8) {
    match scene {
        Scene::Menu => crate::menu::DOCK_DOG,
        Scene::Intro => (30, 36, 4),
        Scene::Story { .. } => (74, 72, 3),
        Scene::Trace { .. } => (21, 81, 3),
        Scene::Finale { .. } => (9, 178, 2),
        Scene::Question => (391, 4, 2),
        Scene::Celebration => (26, 36, 4),
        Scene::Gallery => (
            40,
            GALLERY_GROUND - DOG_H * GALLERY_SCALE as i16,
            GALLERY_SCALE,
        ),
    }
}

/// The part of the screen the dog covers in a scene: tapping it pets the dog.
pub const fn dog_rect(scene: Scene) -> Rect {
    spot_rect(dog_spot(scene))
}

const fn spot_rect((x, y, scale): (i16, i16, u8)) -> Rect {
    let s = scale as i16;
    Rect::new(x, y, DOG_W * s, DOG_H * s)
}

/// Where the album slideshow's polaroid sits on the celebration, in the
/// dog's usual place; the dog sits smaller at its corner.
pub const SLIDESHOW_CARD: Rect = Rect::new(24, 26, 144, 172);

/// The screen the user is on.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Scene {
    /// The home menu the board starts on: tiles for the story and the
    /// gallery (see `crate::menu`).
    Menu,
    /// The photo gallery: the photos ride by on a little train while the dog
    /// hops about (see `crate::gallery`).
    Gallery,
    /// "For you" with an Open button: where the story starts.
    Intro,
    /// A story chapter with tappable objects.
    Story {
        /// Zero-based chapter number.
        chapter: u8,
        /// Bitmask of objects already tapped.
        found: u8,
        /// The object whose line is currently shown.
        shown: Option<u8>,
    },
    /// Draw a heart over a dotted outline, before the question.
    Trace {
        /// Bitmask of the dots traced so far (see `crate::trace`).
        hit: u32,
    },
    /// The finale: slides of sentences and photos, before the question.
    Finale {
        /// Zero-based slide number.
        slide: u8,
    },
    /// "Will you be my girlfriend?"
    Question,
    /// The happy ending.
    Celebration,
}

/// Everything the logic remembers.
#[derive(Copy, Clone, Debug)]
pub struct Model {
    /// Current screen.
    pub scene: Scene,
    /// Time of the latest tick, milliseconds since boot.
    pub now_ms: u32,
    /// Where the NO button is.
    pub no_rect: Rect,
    /// How many times NO has jumped.
    pub dodges: u8,
    /// "Next" is unlocked even though not every object was found.
    pub skip_ok: bool,
    pub(crate) scene_start_ms: u32,
    pub(crate) last_touch_ms: u32,
    pub(crate) last_nudge_ms: u32,
    pub(crate) flash_until_ms: u32,
    /// When the dog was last petted, while it is still happy about it.
    pub(crate) petted_ms: Option<u32>,
    /// Where the finger was at the last reading while tracing, if it is down.
    pub(crate) pen: Option<Point>,
    /// When the heart was finished.
    pub(crate) traced_ms: Option<u32>,
    /// When the chapter's polaroid came out, while it is showing.
    pub(crate) photo_ms: Option<u32>,
    /// Photos in the album loaded from the external flash (0 for none). The
    /// gallery's train carries them, and the celebration shows them as a
    /// slideshow.
    pub album: u16,
    /// Today, from the real-time clock, once it knows.
    pub today: Option<Date>,
    /// Where the story picks up from the intro: the start, or where it was
    /// when the board lost power.
    pub resume: Resume,
    /// How many times she has said yes, on this board, ever.
    pub yes_count: u32,
    /// The chip's temperature in °C, once it has been read.
    pub celsius: Option<i16>,
}

impl Model {
    /// Starts on the home menu at the given time, as the board does.
    pub const fn new(now_ms: u32) -> Self {
        Self::on(Scene::Menu, now_ms)
    }

    /// Starts on `scene` at the given time.
    pub const fn on(scene: Scene, now_ms: u32) -> Self {
        Self {
            scene,
            now_ms,
            no_rect: INITIAL_NO,
            dodges: 0,
            skip_ok: false,
            scene_start_ms: now_ms,
            last_touch_ms: now_ms,
            last_nudge_ms: now_ms,
            flash_until_ms: 0,
            petted_ms: None,
            pen: None,
            traced_ms: None,
            photo_ms: None,
            album: 0,
            today: None,
            resume: Resume::Start,
            yes_count: 0,
            celsius: None,
        }
    }

    /// What is saved across a power-off.
    pub fn progress(&self) -> Progress {
        Progress {
            resume: self.resume,
            yes_count: self.yes_count,
        }
    }

    /// Picks up saved progress, at start-up.
    pub fn restore(&mut self, p: Progress) {
        self.resume = p.resume;
        self.yes_count = p.yes_count;
    }

    /// Switches scene and resets the per-scene timers.
    pub(crate) fn go(&mut self, scene: Scene) {
        // Remember the place, in case the power goes.
        match scene {
            Scene::Story { chapter, .. } => self.resume = Resume::Chapter(chapter),
            Scene::Trace { .. } | Scene::Question => self.resume = Resume::Question,
            Scene::Finale { slide } => self.resume = Resume::Finale(slide),
            Scene::Celebration => self.resume = Resume::Start,
            Scene::Menu | Scene::Gallery | Scene::Intro => {}
        }
        self.scene = scene;
        self.scene_start_ms = self.now_ms;
        self.last_touch_ms = self.now_ms;
        self.last_nudge_ms = self.now_ms;
        self.skip_ok = false;
        self.flash_until_ms = 0;
        self.petted_ms = None;
        self.pen = None;
        self.traced_ms = None;
        self.photo_ms = None;
        if scene == Scene::Question {
            self.dodges = 0;
            self.no_rect = INITIAL_NO;
        }
    }

    /// Where the YES button is. It grows 6% per dodge, up to 150%.
    pub fn yes_rect(&self) -> Rect {
        yes_rect(self.dodges)
    }

    /// Milliseconds since the dog was petted, while it is still in love
    /// (less than [`PET_MS`] ago).
    pub fn petted_for(&self, now_ms: u32) -> Option<u32> {
        let since = now_ms.wrapping_sub(self.petted_ms?);
        (since < PET_MS).then_some(since)
    }

    /// Where the dog sits at `t_ms`: as [`dog_spot`] says, except on a
    /// celebration with a slideshow, where it sits smaller at the corner of
    /// the polaroid, and in the gallery, where it hops about.
    pub fn dog_spot_at(&self, t_ms: u32) -> (i16, i16, u8) {
        match self.scene {
            Scene::Celebration if self.album > 0 => (145, 150, 2),
            Scene::Gallery => {
                let (_, y, scale) = dog_spot(Scene::Gallery);
                let hop = crate::gallery::hop(t_ms.wrapping_sub(self.scene_start_ms));
                let x = i16::try_from(hop.x).unwrap_or(0);
                let lift = i16::try_from(hop.lift).unwrap_or(0);
                (x, y - lift, scale)
            }
            scene => dog_spot(scene),
        }
    }

    /// Where the dog sits at the latest tick.
    pub fn dog_spot(&self) -> (i16, i16, u8) {
        self.dog_spot_at(self.now_ms)
    }

    /// The part of the screen the dog covers at `t_ms`. On story pages the
    /// dogs are busy acting out the moment, so they cannot be petted there.
    pub fn dog_rect_at(&self, t_ms: u32) -> Rect {
        if matches!(self.scene, Scene::Story { .. }) {
            return Rect::new(0, 0, 0, 0);
        }
        spot_rect(self.dog_spot_at(t_ms))
    }

    /// The part of the screen the dog covers at the latest tick.
    pub fn dog_rect(&self) -> Rect {
        self.dog_rect_at(self.now_ms)
    }

    /// Milliseconds since the scene started, at `t_ms`.
    pub fn since(&self, t_ms: u32) -> u32 {
        t_ms.wrapping_sub(self.scene_start_ms)
    }

    /// How awake the screen should be at `now_ms`. Only the waiting scenes
    /// (the menu, the intro and the celebration) ever dim or sleep: never
    /// the story, the heart or the question, nor the gallery, which is for
    /// watching.
    pub fn power(&self, now_ms: u32) -> Power {
        if !matches!(self.scene, Scene::Menu | Scene::Intro | Scene::Celebration) {
            return Power::Awake;
        }
        match now_ms.wrapping_sub(self.last_touch_ms) {
            idle if idle >= SLEEP_AFTER_MS => Power::Asleep,
            idle if idle >= DIM_AFTER_MS => Power::Dim,
            _ => Power::Awake,
        }
    }

    /// Milliseconds since the chapter's polaroid came out, while it shows.
    pub fn photo_for(&self, now_ms: u32) -> Option<u32> {
        Some(now_ms.wrapping_sub(self.photo_ms?))
    }

    /// Milliseconds since the heart was finished, if it has been.
    pub fn traced_for(&self, now_ms: u32) -> Option<u32> {
        Some(now_ms.wrapping_sub(self.traced_ms?))
    }

    /// Milliseconds the dog has been playing for attention at `now_ms`: the
    /// intro has gone untouched for [`ATTRACT_AFTER_MS`] or more.
    pub fn attracting_for(&self, now_ms: u32) -> Option<u32> {
        if self.scene != Scene::Intro {
            return None;
        }
        now_ms
            .wrapping_sub(self.last_touch_ms)
            .checked_sub(ATTRACT_AFTER_MS)
    }

    /// True once the NO button has stopped running away.
    pub fn no_gave_up(&self) -> bool {
        self.dodges >= MAX_DODGES
    }

    /// True if the "Next" button works on the current story page: every
    /// object is found, or the page has been idle long enough.
    pub fn next_unlocked<S: Story>(&self, story: &S) -> bool {
        match self.scene {
            Scene::Story { chapter, found, .. } => {
                self.skip_ok || found == full_mask(story.hotspot_count(usize::from(chapter)))
            }
            Scene::Trace { .. } => self.skip_ok,
            _ => false,
        }
    }
}

/// Position and size of the YES button after `dodges` jumps by NO.
pub fn yes_rect(dodges: u8) -> Rect {
    let pct = (100 + 6 * i32::from(dodges)).min(150);
    let w = i16::try_from(150 * pct / 100).unwrap_or(150);
    let h = i16::try_from(56 * pct / 100).unwrap_or(56);
    Rect::new(60 + 75 - w / 2, 176 + 28 - h / 2, w, h)
}

#[cfg(test)]
mod tests {
    use super::yes_rect;
    use crate::common::testing::{Fake, Rig, CH0};
    use geometry::Rect;

    #[test]
    fn yes_grows_six_percent_per_dodge_up_to_150() {
        assert_eq!(yes_rect(0), Rect::new(60, 176, 150, 56));
        assert_eq!(yes_rect(5).w, 195);
        assert_eq!(yes_rect(200).w, 225);
    }

    #[test]
    fn yes_grows_around_its_centre() {
        let center = |r: Rect| (r.x + r.w / 2, r.y + r.h / 2);
        assert_eq!(center(yes_rect(0)), center(yes_rect(5)));
    }

    #[test]
    fn next_unlocked_follows_found_objects_and_resets_each_chapter() {
        let mut r = Rig::new();
        r.tap(1, 1);
        assert!(!r.m.next_unlocked(&Fake));
        r.tap_rect(CH0[0]);
        assert!(!r.m.next_unlocked(&Fake));
        r.tap_rect(CH0[1]);
        assert!(r.m.next_unlocked(&Fake));
        r.tap_next();
        assert!(!r.m.next_unlocked(&Fake), "next chapter is locked again");
    }

    #[test]
    fn next_is_never_unlocked_outside_the_story() {
        let r = Rig::new();
        assert!(!r.m.next_unlocked(&Fake));
    }
}
