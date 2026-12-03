use freya_core::prelude::AnimationClock;

use crate::{Motion, Prefs};

pub fn sync_clock(clock: &AnimationClock, motion: Motion) {
    let disabled = clock.speed() > AnimationClock::MAX_SPEED;
    if motion.snaps() && !disabled {
        clock.disable();
    } else if !motion.snaps() && disabled {
        clock.enable();
    }
}

pub fn apply_motion(prefs: &Prefs) {
    sync_clock(&AnimationClock::get(), prefs.motion());
}
