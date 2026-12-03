#![cfg(feature = "os-prefs")]

use std::time::Duration;

use polyfrost_design::{OsPrefs, Prefs};

#[test]
fn os_prefs_read_and_merge() {
    let os = OsPrefs::read_within(Duration::from_secs(2)).unwrap_or_default();
    let merged = Prefs::default().merge_os(os);
    assert_eq!(merged.reduced_motion, os.reduced_motion);
    assert_eq!(merged.high_contrast, os.high_contrast);
    assert_eq!(merged.reduce_transparency, os.reduce_transparency);
    drop(OsPrefs::watch(|_| {}));
}
