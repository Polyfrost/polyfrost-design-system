use std::time::Duration;

use mundy::{Interest, Preferences, Subscription};

use crate::OsPrefs;

fn interest() -> Interest {
    Interest::ReducedMotion | Interest::Contrast | Interest::ReducedTransparency
}

impl From<Preferences> for OsPrefs {
    fn from(prefs: Preferences) -> Self {
        Self {
            reduced_motion: prefs.reduced_motion.is_reduce(),
            reduce_transparency: prefs.reduced_transparency.is_reduce(),
            high_contrast: prefs.contrast.is_more(),
        }
    }
}

impl OsPrefs {
    pub const READ_TIMEOUT: Duration = Duration::from_millis(500);

    pub fn read() -> Self {
        Self::read_within(Self::READ_TIMEOUT).unwrap_or_default()
    }

    pub fn read_within(timeout: Duration) -> Option<Self> {
        Preferences::once_blocking(interest(), timeout).map(Self::from)
    }

    pub fn watch(mut callback: impl FnMut(OsPrefs) + Send + Sync + 'static) -> OsWatch {
        OsWatch {
            _subscription: Preferences::subscribe(interest(), move |prefs| {
                callback(OsPrefs::from(prefs))
            }),
        }
    }
}

pub struct OsWatch {
    _subscription: Subscription,
}
