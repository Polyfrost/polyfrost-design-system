use std::time::{Duration, Instant};

use polyfrost_design::{
    A11yRole, A11yState, Announcer, Check, InputMode, OsPrefs, Prefs, Range, Transition,
    concentric, describe, duration, focus, focus_ring, focus_visible,
};

#[test]
fn describe_matches_the_kotlin_wording() {
    let none = A11yState::new();
    assert_eq!(describe("Save", A11yRole::Button, &none), "Save, button");
    assert_eq!(
        describe("Wi-Fi", A11yRole::Switch, &none.checked(true)),
        "Wi-Fi, switch, checked"
    );
    assert_eq!(
        describe("Wi-Fi", A11yRole::Switch, &none.checked(false)),
        "Wi-Fi, switch, not checked"
    );
    assert_eq!(
        describe("General", A11yRole::Tab, &none.selected(true).checked(true)),
        "General, tab, selected, checked"
    );
    assert_eq!(
        describe("General", A11yRole::Tab, &none.selected(false)),
        "General, tab"
    );
    assert_eq!(
        describe("All", A11yRole::Checkbox, &none.mixed()),
        "All, checkbox, partially checked"
    );
    assert_eq!(
        describe(
            "Volume",
            A11yRole::Slider,
            &none
                .value(Range::new(40.0, 0.0, 100.0).step(5.0))
                .disabled(true)
        ),
        "Volume, slider, 40, disabled"
    );
    assert_eq!(
        describe("Theme", A11yRole::Combobox, &none.expanded(false)),
        "Theme, combo box, collapsed"
    );
    assert_eq!(
        describe(
            "Name",
            A11yRole::TextField,
            &none.invalid(true).read_only(true)
        ),
        "Name, edit box, invalid, read only"
    );
}

#[test]
fn state_builders_set_fields() {
    let state = A11yState::new().checked(Check::Mixed).expanded(true);
    assert_eq!(state.checked, Some(Check::Mixed));
    assert_eq!(state.expanded, Some(true));
    assert_eq!(A11yState::new(), A11yState::default());
    assert!(A11yRole::Button.interactive());
    assert!(!A11yRole::Heading.interactive());
}

#[test]
fn announcer_suppresses_repeats_only_inside_the_window() {
    let mut a = Announcer::with_repeat(Duration::from_millis(100));
    let t = Instant::now();
    assert_eq!(a.current(), None);
    assert!(!a.announce_at("   ", t));
    assert!(a.announce_at("Copied", t));
    assert!(!a.announce_at("Copied", t + Duration::from_millis(99)));
    assert!(a.announce_at("Pasted", t + Duration::from_millis(99)));
    assert!(a.announce_at("Copied", t + Duration::from_millis(100)));
    assert_eq!(a.current(), Some("Copied"));
    assert_eq!(a.serial(), 3);
}

#[test]
fn prefs_or_in_the_os_flags() {
    let app = Prefs {
        high_contrast: true,
        ui_scale: 1.5,
        ..Prefs::default()
    };
    let merged = app.merge_os(OsPrefs {
        reduced_motion: true,
        reduce_transparency: false,
        high_contrast: false,
    });
    assert!(merged.reduced_motion && merged.high_contrast && !merged.reduce_transparency);
    assert_eq!(merged.ui_scale, 1.5);
    assert_eq!(
        Prefs::default().merge_os(OsPrefs::default()),
        Prefs::default()
    );
}

#[test]
fn motion_follows_prefs() {
    let normal = Prefs::default().motion();
    assert_eq!(
        normal.duration(duration::MODERATE_MS),
        duration::MODERATE_MS
    );
    assert_eq!(normal.enter(), Transition::Full);
    let off = Prefs {
        animations_enabled: false,
        ..Prefs::default()
    }
    .motion();
    assert_eq!(off.duration(duration::MODERATE_MS), 0);
    assert_eq!(off.enter(), Transition::Instant);
    assert_eq!(off.exit(), Transition::Instant);
}

#[test]
fn ring_uses_the_tokens() {
    let hc = Prefs {
        high_contrast: true,
        ..Prefs::default()
    };
    assert_eq!(focus_ring(&hc, false).width, focus::RING_HIGH_CONTRAST);
    assert_eq!(
        focus_ring(&hc, false).outset(),
        focus::GAP + focus::RING_HIGH_CONTRAST
    );
    assert_eq!(concentric(8.0, 2.0), 10.0);
    assert_eq!(concentric(0.0, 2.0), 0.0);
    assert!(focus_visible(InputMode::Controller, false));
    assert!(!focus_visible(InputMode::Pointer, false));
}
