//! The clock task: idle hints, the "Next" unlock, and going home to the
//! menu once the celebration has been left alone.

use crate::event::Effects;
use crate::state::{
    Model, Scene, IDLE_RESET_MS, NUDGE_AFTER_MS, NUDGE_EVERY_MS, TRACE_ADMIRE_MS, UNLOCK_AFTER_MS,
};
use crate::story::{full_mask, Story};
use crate::trace;

use super::touch::first_unfound;

pub(crate) fn on_tick<S: Story>(m: &mut Model, story: &S, fx: &mut Effects) {
    let idle = m.now_ms.wrapping_sub(m.last_touch_ms);
    match m.scene {
        Scene::Story { chapter, found, .. } => {
            let n = story.hotspot_count(usize::from(chapter));
            let all = found == full_mask(n);
            if !all
                && idle > NUDGE_AFTER_MS
                && m.now_ms.wrapping_sub(m.last_nudge_ms) > NUDGE_EVERY_MS
            {
                m.last_nudge_ms = m.now_ms;
                fx.nudge = first_unfound(found, n);
            }
            if idle > UNLOCK_AFTER_MS && !m.skip_ok {
                m.skip_ok = true;
                fx.redraw = true;
            }
        }
        Scene::Trace { hit } => {
            if let Some(admired) = m.traced_for(m.now_ms) {
                // The finished heart has had its moment: on to the question.
                if admired >= TRACE_ADMIRE_MS {
                    m.go(super::touch::after_trace(story));
                    fx.scene_changed = true;
                    fx.redraw = true;
                }
                return;
            }
            if idle > NUDGE_AFTER_MS && m.now_ms.wrapping_sub(m.last_nudge_ms) > NUDGE_EVERY_MS {
                m.last_nudge_ms = m.now_ms;
                fx.nudge = trace::first_missing(hit);
            }
            if idle > UNLOCK_AFTER_MS && !m.skip_ok {
                m.skip_ok = true;
                fx.redraw = true;
            }
        }
        Scene::Finale { slide } => {
            // Each slide moves on by itself once it has been read.
            let since = m.now_ms.wrapping_sub(m.scene_start_ms);
            if since >= story.slide_ms(usize::from(slide)) {
                super::touch::next_slide(m, story, slide, fx);
            }
        }
        Scene::Celebration => {
            if idle > IDLE_RESET_MS {
                m.go(Scene::Menu);
                fx.scene_changed = true;
                fx.redraw = true;
            }
        }
        Scene::Menu | Scene::Gallery | Scene::Intro | Scene::Question => {}
    }
}

#[cfg(test)]
mod tests {
    use crate::common::testing::{story_state, Rig};
    use crate::state::{Scene, IDLE_RESET_MS, NUDGE_AFTER_MS, UNLOCK_AFTER_MS};

    #[test]
    fn idle_nudges_every_three_seconds_then_unlocks_next() {
        let mut r = Rig::new();
        r.tap(1, 1);
        assert_eq!(r.tick(NUDGE_AFTER_MS - 1).nudge, None);
        assert_eq!(r.tick(NUDGE_AFTER_MS + 100).nudge, Some(0));
        assert_eq!(
            r.tick(NUDGE_AFTER_MS + 600).nudge,
            None,
            "not again right away"
        );
        assert_eq!(r.tick(2 * NUDGE_AFTER_MS + 200).nudge, Some(0));
        assert!(!r.m.skip_ok);

        let fx = r.tick(UNLOCK_AFTER_MS + 100);
        assert!(r.m.skip_ok && fx.redraw);
        let fx = r.tap_next();
        assert!(fx.scene_changed, "with nothing found, Next now works");
        assert_eq!(story_state(&r.m).0, 1);
    }

    #[test]
    fn touching_resets_the_idle_timer() {
        let mut r = Rig::new();
        r.tap(1, 1);
        r.tick(2_900);
        r.tap(5, 5);
        assert_eq!(r.tick(5_000).nudge, None);
        assert_eq!(r.tick(2_900 + NUDGE_AFTER_MS + 100).nudge, Some(0));
    }

    #[test]
    fn the_intro_and_question_never_nudge() {
        let mut r = Rig::new();
        assert_eq!(r.tick(20_000).nudge, None);
        r.play_to_question();
        let t = r.m.now_ms + 20_000;
        assert_eq!(r.tick(t).nudge, None);
    }

    #[test]
    fn celebration_goes_home_to_the_menu_after_a_minute_idle() {
        let mut r = Rig::new();
        r.play_to_question();
        let yes = r.m.yes_rect();
        r.tap_rect(yes);
        assert_eq!(r.m.scene, Scene::Celebration);
        r.tick(IDLE_RESET_MS - 1);
        assert_eq!(r.m.scene, Scene::Celebration);
        let fx = r.tick(IDLE_RESET_MS + 1);
        assert_eq!(r.m.scene, Scene::Menu);
        assert!(fx.scene_changed);
    }

    #[test]
    fn the_menu_and_the_gallery_never_nudge_or_move_on_by_themselves() {
        let mut r = Rig::at_menu();
        assert_eq!(r.tick(60_000).nudge, None);
        assert_eq!(r.m.scene, Scene::Menu);
        r.open_gallery();
        let t = r.m.now_ms + 600_000;
        let fx = r.tick(t);
        assert!(fx.nudge.is_none() && !fx.scene_changed);
        assert_eq!(r.m.scene, Scene::Gallery);
    }
}
