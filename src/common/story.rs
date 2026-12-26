//! The story: what the logic needs to know about it, and the story itself.
use geometry::Rect;
use ui::icon::Icon;
use ui::photo::Photo;
use ui::places::Place;

use crate::moment::Moment;

/// Read-only view of the story.
pub trait Story {
    /// Number of chapters.
    fn chapter_count(&self) -> usize;
    /// Number of tappable objects in a chapter (at most 8).
    fn hotspot_count(&self, chapter: usize) -> usize;
    /// Where an object sits on the screen.
    fn hotspot_rect(&self, chapter: usize, index: usize) -> Rect;
    /// True if she draws a heart (see `crate::trace`) between the last
    /// chapter and the question.
    fn trace_heart(&self) -> bool {
        false
    }
    /// True if a chapter has a photo that shows once every object is found.
    fn has_photo(&self, chapter: usize) -> bool {
        let _ = chapter;
        false
    }
    /// Slides in the finale, between the drawn heart and the question.
    fn finale_count(&self) -> usize {
        0
    }
    /// How long finale slide `i` stays before the next one comes by itself.
    fn slide_ms(&self, i: usize) -> u32 {
        let _ = i;
        0
    }
}

/// One slide of the finale: a sentence, with or without a photo.
#[derive(Copy, Clone, Debug)]
pub struct Slide {
    /// The sentence, typed out on the slide.
    pub line: &'static str,
    /// A photo shown as a polaroid next to it.
    pub photo: Option<&'static Photo>,
    /// The background (dreamy unless the story says otherwise).
    pub place: Place,
    /// Props floating round the words.
    pub props: &'static [crate::moment::Prop],
}

/// How long a slide with `line` stays: time to type it (28 ms a character),
/// then to read it (about 60 ms a character, and three and a half seconds
/// more to take it in), plus three seconds for a photo to develop.
pub fn slide_ms(line: &str, photo: bool) -> u32 {
    let chars = u32::try_from(line.chars().count()).unwrap_or(u32::MAX / 100);
    3_500 + chars * 90 + if photo { 3_000 } else { 0 }
}

/// Mask with one bit set for each of `n` objects.
pub fn full_mask(n: usize) -> u8 {
    if n >= 8 {
        u8::MAX
    } else {
        (1u8 << n) - 1
    }
}

/// Size of every tappable object, in pixels.
pub const OBJECT_SIZE: i16 = 64;

/// One tappable object on a story page.
#[derive(Copy, Clone, Debug)]
pub struct Hotspot {
    /// Where it sits on the 480 x 272 screen.
    pub rect: Rect,
    /// Name of its icon in `assets/icons/phosphor/duotone`.
    pub icon: &'static str,
    /// That icon, baked into pixels at build time. Shown once it is found.
    pub art: &'static Icon,
    /// The line revealed when it is tapped.
    pub line: &'static str,
    /// The same moment in Chinese, or empty.
    pub zh: &'static str,
    /// Pinyin for `zh`, or empty.
    pub pinyin: &'static str,
    /// What the dogs do while its line is up.
    pub moment: Moment,
}

/// One chapter of the story.
#[derive(Copy, Clone, Debug)]
pub struct Chapter {
    /// Big title at the top of the page.
    pub title: &'static str,
    /// Name of the mascot mood on this page, or empty for the default.
    pub mood: &'static str,
    /// Where the page happens, until an object's moment says otherwise.
    pub place: Place,
    /// What the dogs do on the page before any object's line is up.
    pub act: crate::moment::Act,
    /// A photo that develops as a polaroid once every object is found.
    pub photo: Option<&'static Photo>,
    /// Written under the photo, or empty.
    pub caption: &'static str,
    /// Its tappable objects.
    pub hotspots: &'static [Hotspot],
}

/// Where object `index` goes when the chapter has `count` objects.
/// Positions come from the layout, not from the story file.
const fn slot(count: usize, index: usize) -> (i16, i16) {
    const TWO: [(i16, i16); 2] = [(286, 52), (366, 128)];
    const THREE: [(i16, i16); 3] = [(268, 36), (372, 66), (304, 134)];
    const FOUR: [(i16, i16); 4] = [(262, 30), (372, 52), (290, 112), (384, 138)];
    match count {
        2 => TWO[index],
        3 => THREE[index],
        _ => FOUR[index],
    }
}

/// A sentence, with an optional Chinese version and its pinyin (both empty if absent).
#[derive(Copy, Clone, Debug)]
pub struct Phrase {
    /// English text.
    pub en: &'static str,
    /// Chinese text, or empty.
    pub zh: &'static str,
    /// Pinyin for `zh`, or empty.
    pub pinyin: &'static str,
}

/// What the menu's tiles say (`[menu]` in the story file).
#[derive(Copy, Clone, Debug)]
pub struct Menu {
    /// The tile that opens the story.
    pub story: &'static str,
    /// The tile that opens the photo gallery.
    pub photos: &'static str,
}

/// The trace-a-heart game before the question.
#[derive(Copy, Clone, Debug)]
pub struct Trace {
    /// False to go straight from the last chapter to the question.
    pub enabled: bool,
    /// What the screen asks her to do.
    pub prompt: &'static str,
}

/// The question screen and the celebration after it.
#[derive(Copy, Clone, Debug)]
pub struct Ending {
    /// The question that is asked.
    pub question: Phrase,
    /// Text on the YES button.
    pub yes: &'static str,
    /// Text on the NO button after 0, 1, 2... jumps; the last one is shown once it gives up.
    pub no_labels: [&'static str; 6],
    /// Big title of the celebration.
    pub title: &'static str,
    /// The final message under the title.
    pub message: Phrase,
}

// Only build.rs calls this, once per object, with every field spelled out.
#[allow(clippy::too_many_arguments)]
const fn hs(
    count: usize,
    index: usize,
    icon: &'static str,
    art: &'static Icon,
    line: &'static str,
    zh: &'static str,
    pinyin: &'static str,
    moment: Moment,
) -> Hotspot {
    let (x, y) = slot(count, index);
    Hotspot {
        rect: Rect::new(x, y, OBJECT_SIZE, OBJECT_SIZE),
        icon,
        art,
        line,
        zh,
        pinyin,
        moment,
    }
}

include!(concat!(env!("OUT_DIR"), "/chapters.rs"));

/// The real story, ready to hand to [`crate::update`].
#[derive(Copy, Clone, Debug, Default)]
pub struct Content;

impl Story for Content {
    fn chapter_count(&self) -> usize {
        CHAPTERS.len()
    }
    fn hotspot_count(&self, chapter: usize) -> usize {
        CHAPTERS.get(chapter).map_or(0, |c| c.hotspots.len())
    }
    fn hotspot_rect(&self, chapter: usize, index: usize) -> Rect {
        CHAPTERS
            .get(chapter)
            .and_then(|c| c.hotspots.get(index))
            .map_or(Rect::new(0, 0, 0, 0), |h| h.rect)
    }
    fn trace_heart(&self) -> bool {
        TRACE.enabled
    }
    fn has_photo(&self, chapter: usize) -> bool {
        CHAPTERS.get(chapter).is_some_and(|c| c.photo.is_some())
    }
    fn finale_count(&self) -> usize {
        FINALE.len()
    }
    fn slide_ms(&self, i: usize) -> u32 {
        FINALE
            .get(i)
            .map_or(0, |s| slide_ms(s.line, s.photo.is_some()))
    }
}

#[cfg(test)]
mod tests {
    use super::{full_mask, Content, Story, CHAPTERS, ENDING, FINALE, GALLERY, MENU};
    use crate::state::{NEXT_BUTTON, SCREEN_H, SCREEN_W};
    use crate::{update, Event, Model, Point, Scene, TouchEvent, XorShift32};

    #[test]
    fn the_gallery_has_the_story_photos_each_once() {
        let baked = |p: &ui::photo::Photo| {
            CHAPTERS
                .iter()
                .filter_map(|c| c.photo)
                .any(|c| core::ptr::eq(c, p))
                || FINALE
                    .iter()
                    .filter_map(|s| s.photo)
                    .any(|s| core::ptr::eq(s, p))
        };
        for (i, p) in GALLERY.iter().enumerate() {
            assert!(baked(p), "photo {i} is one the story bakes in");
            assert!(
                GALLERY[i + 1..].iter().all(|q| !core::ptr::eq(*p, *q)),
                "photo {i} is there once"
            );
        }
        let any =
            CHAPTERS.iter().any(|c| c.photo.is_some()) || FINALE.iter().any(|s| s.photo.is_some());
        assert_eq!(GALLERY.is_empty(), !any);
        if let Some(first) = CHAPTERS.iter().find_map(|c| c.photo) {
            assert!(
                core::ptr::eq(GALLERY[0], first),
                "chapter photos come first"
            );
        }
    }

    #[test]
    fn the_menu_tiles_have_short_labels() {
        for label in [MENU.story, MENU.photos] {
            assert!((1..=16).contains(&label.chars().count()), "{label}");
            assert!(!label.trim().is_empty());
        }
    }

    #[test]
    fn mask_has_one_bit_per_object() {
        assert_eq!(full_mask(0), 0);
        assert_eq!(full_mask(2), 0b11);
        assert_eq!(full_mask(3), 0b111);
        assert_eq!(full_mask(8), 0xFF);
        assert_eq!(full_mask(20), 0xFF);
    }

    // Checks that hold for any story, so they also guard a personal one:
    // run them with `cargo proj common test --story <name>`.
    #[test]
    fn there_is_at_least_one_chapter() {
        assert!(!CHAPTERS.is_empty());
        assert!(
            CHAPTERS.len() <= 32,
            "the progress trail has room for 32 chapters at most"
        );
    }

    #[test]
    fn every_chapter_has_two_to_four_objects() {
        for c in &CHAPTERS {
            assert!((2..=4).contains(&c.hotspots.len()), "{}", c.title);
        }
    }

    #[test]
    fn objects_fit_on_screen_and_do_not_overlap_each_other_or_next() {
        for c in &CHAPTERS {
            for (i, a) in c.hotspots.iter().enumerate() {
                let r = a.rect;
                assert!(
                    r.x >= 0 && r.y >= 0 && r.x + r.w <= SCREEN_W && r.y + r.h <= SCREEN_H,
                    "{}",
                    c.title
                );
                assert!(
                    !r.overlaps(&NEXT_BUTTON, 0),
                    "{} object {i} covers Next",
                    c.title
                );
                for b in &c.hotspots[i + 1..] {
                    assert!(!r.overlaps(&b.rect, 0), "{}: objects overlap", c.title);
                }
            }
        }
    }

    #[test]
    fn titles_and_lines_are_filled_in_and_not_too_long() {
        for c in &CHAPTERS {
            assert!(!c.title.trim().is_empty());
            for h in c.hotspots {
                assert!(!h.line.trim().is_empty(), "{}: empty line", c.title);
                assert!(h.line.chars().count() <= 160, "{}: line too long", c.title);
                assert!(!h.icon.is_empty());
            }
        }
    }

    #[test]
    fn every_object_has_its_icon_baked_in() {
        for c in &CHAPTERS {
            for h in c.hotspots {
                let size = usize::from(h.art.size);
                assert!(size > 16, "{}: icon {} is tiny", c.title, h.icon);
                assert_eq!(h.art.px.len(), size * size, "{}: {}", c.title, h.icon);
                let outline = h.art.px.iter().filter(|&&b| b >> 4 == 15).count();
                let fill = h.art.px.iter().filter(|&&b| b & 15 == 15).count();
                assert!(outline > size, "{}: {} has no outline", c.title, h.icon);
                assert!(fill > size, "{}: {} has no fill", c.title, h.icon);
            }
        }
    }

    #[test]
    fn the_default_finale_takes_three_to_four_minutes() {
        let story = Content;
        let total: u32 = (0..story.finale_count()).map(|i| story.slide_ms(i)).sum();
        assert!((180_000..=240_000).contains(&total), "{} s", total / 1_000);
    }

    #[test]
    fn every_photo_is_baked_at_its_size() {
        let photos = CHAPTERS
            .iter()
            .filter_map(|c| c.photo)
            .map(|p| (p, 128))
            .chain(FINALE.iter().filter_map(|s| s.photo).map(|p| (p, 160)));
        for (p, side) in photos {
            assert_eq!(p.size, side);
            assert_eq!(p.px.len(), usize::from(side) * usize::from(side) * 2);
        }
    }

    #[test]
    fn the_story_files_names_match_the_places_and_acts() {
        // build.rs keeps its own lists to check story files with; they
        // must match the real ones.
        let build = include_str!("../../build.rs");
        let quoted = |name: &str| {
            build
                .match_indices(name)
                .any(|(i, _)| build[..i].ends_with('"') && build[i + name.len()..].starts_with('"'))
        };
        for name in ui::places::Place::NAMES
            .iter()
            .chain(crate::moment::Act::NAMES.iter())
        {
            assert!(quoted(name), "{name} is missing from build.rs");
        }
    }

    #[test]
    fn chinese_comes_with_pinyin_and_never_alone() {
        for c in &CHAPTERS {
            for h in c.hotspots {
                assert_eq!(h.zh.is_empty(), h.pinyin.is_empty(), "{}", c.title);
            }
        }
        let q = ENDING.question;
        assert_eq!(q.zh.is_empty(), q.pinyin.is_empty());
        let m = ENDING.message;
        assert_eq!(m.zh.is_empty(), m.pinyin.is_empty());
    }

    #[test]
    fn ending_texts_are_filled_in_and_fit_the_buttons() {
        assert!(!ENDING.question.en.trim().is_empty());
        assert!(!ENDING.title.trim().is_empty());
        assert!(!ENDING.message.en.trim().is_empty());
        assert!((1..=8).contains(&ENDING.yes.chars().count()));
        for label in ENDING.no_labels {
            assert!((1..=14).contains(&label.chars().count()), "{label}");
        }
    }

    #[test]
    fn every_chapter_mood_is_a_known_mascot_mood() {
        for c in &CHAPTERS {
            assert!(
                c.mood.is_empty() || ui::mascot::Mood::from_name(c.mood).is_some(),
                "{}: unknown mood \"{}\", use one of {:?}",
                c.title,
                c.mood,
                ui::mascot::Mood::NAMES
            );
        }
    }

    #[test]
    fn story_trait_matches_the_data() {
        let s = Content;
        assert_eq!(s.chapter_count(), CHAPTERS.len());
        for (ch, c) in CHAPTERS.iter().enumerate() {
            assert_eq!(s.hotspot_count(ch), c.hotspots.len());
            for (i, h) in c.hotspots.iter().enumerate() {
                assert_eq!(s.hotspot_rect(ch, i), h.rect);
            }
        }
        assert_eq!(s.hotspot_count(usize::MAX), 0, "out of range is safe");
    }

    #[test]
    fn full_playthrough_reaches_the_celebration() {
        let story = Content;
        let mut m = Model::new(0);
        let mut rng = XorShift32::new(99);
        let mut send = |m: &mut Model, ev: Event| {
            update(m, &story, &mut rng, ev);
        };
        let tap = |send: &mut dyn FnMut(&mut Model, Event), m: &mut Model, p: Point| {
            send(m, Event::Touch(TouchEvent::Down(p)));
        };
        // From the menu, the story's tile, then Open on its intro.
        assert_eq!(m.scene, Scene::Menu);
        let tile = crate::menu::tile_rect(crate::menu::index_of(crate::menu::Tile::Story).unwrap());
        tap(&mut send, &mut m, Point::new(tile.x + 5, tile.y + 5));
        assert_eq!(m.scene, Scene::Intro);
        tap(&mut send, &mut m, Point::new(300, 30));
        for ch in 0..story.chapter_count() {
            for i in 0..story.hotspot_count(ch) {
                let r = story.hotspot_rect(ch, i);
                tap(&mut send, &mut m, Point::new(r.x + 5, r.y + 5));
            }
            tap(
                &mut send,
                &mut m,
                Point::new(NEXT_BUTTON.x + 5, NEXT_BUTTON.y + 5),
            );
        }
        if story.trace_heart() {
            // Draw the heart, then let it be admired.
            let (x, y) = crate::trace::DOT_AT[0];
            tap(&mut send, &mut m, Point::new(x, y));
            for &(x, y) in crate::trace::DOT_AT
                .iter()
                .chain([&crate::trace::DOT_AT[0]])
            {
                send(&mut m, Event::Touch(TouchEvent::Move(Point::new(x, y))));
            }
            let now = m.now_ms + crate::state::TRACE_ADMIRE_MS;
            send(&mut m, Event::Tick { now_ms: now });
        }
        // Let the finale play to its end, slide by slide.
        for i in 0..story.finale_count() {
            assert_eq!(
                m.scene,
                Scene::Finale {
                    slide: u8::try_from(i).unwrap()
                }
            );
            let now = m.now_ms + story.slide_ms(i);
            send(&mut m, Event::Tick { now_ms: now });
        }
        assert_eq!(m.scene, Scene::Question);
        let yes = m.yes_rect();
        tap(&mut send, &mut m, Point::new(yes.x + 5, yes.y + 5));
        assert_eq!(m.scene, Scene::Celebration);
    }
}
