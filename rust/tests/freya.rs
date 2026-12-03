#![cfg(feature = "freya-0_5")]

use accesskit::{Live, Role, Toggled};
use freya_core::prelude::{AccessibilityExt, BorderAlignment, Focus, Focusable, StyleExt, rect};
use polyfrost_design::freya::colors_sheet;
use polyfrost_design::freya::{
    A11yExt, FocusRing, FocusRingExt, input_mode, live_region, ring_visible,
};
use polyfrost_design::themes::{DARK, DARK_PIXEL, LIGHT};
use polyfrost_design::{A11yRole, A11yState, Announcer, InputMode, Prefs, Range, focus};

#[test]
fn colors_sheet_maps_the_roles() {
    let sheet = colors_sheet(&DARK);
    assert_eq!(u32::from(sheet.background), DARK.colors.bg_page.argb());
    assert_eq!(u32::from(sheet.primary), DARK.colors.accent_solid.argb());
    assert_eq!(
        u32::from(sheet.text_inverse),
        DARK.colors.accent_on_solid.argb()
    );
    assert_eq!(
        u32::from(sheet.surface_secondary),
        DARK.colors.bg_control_hover.argb()
    );
    assert_eq!(
        u32::from(sheet.shadow),
        DARK.shadows.dropdown[0].color.argb()
    );
    assert_eq!(u32::from(colors_sheet(&DARK_PIXEL).shadow), 0);
    assert_eq!(
        u32::from(colors_sheet(&LIGHT).background),
        LIGHT.colors.bg_page.argb()
    );
}

#[test]
fn a11y_writes_role_label_and_state() {
    let mut button = rect().a11y("Wi-Fi", A11yRole::Switch, A11yState::new().checked(true));
    let data = button.accessibility_data_mut();
    assert_eq!(data.builder.role(), Role::Switch);
    assert_eq!(data.builder.label(), Some("Wi-Fi"));
    assert_eq!(data.builder.toggled(), Some(Toggled::True));
    assert_eq!(data.a11y_focusable, Focusable::Enabled);

    let mut slider = rect().a11y(
        "Volume",
        A11yRole::Slider,
        A11yState::new()
            .value(Range::new(3.0, 0.0, 10.0).step(1.0))
            .disabled(true),
    );
    let data = slider.accessibility_data_mut();
    assert_eq!(data.builder.numeric_value(), Some(3.0));
    assert_eq!(data.builder.max_numeric_value(), Some(10.0));
    assert_eq!(data.builder.numeric_value_step(), Some(1.0));
    assert!(data.builder.is_disabled());
    assert_eq!(data.a11y_focusable, Focusable::Disabled);

    let mut heading = rect().a11y("Settings", A11yRole::Heading, A11yState::new());
    assert_eq!(
        heading.accessibility_data_mut().a11y_focusable,
        Focusable::Unknown
    );
}

#[test]
fn ring_shows_for_keyboard_only() {
    assert!(ring_visible(Focus::Keyboard, false));
    assert!(!ring_visible(Focus::Pointer, false));
    assert!(ring_visible(Focus::Pointer, true));
    assert!(!ring_visible(Focus::Not, true));
    assert_eq!(
        input_mode(Focus::Keyboard, true),
        Some(InputMode::Controller)
    );

    let ring = FocusRing::of(&DARK, &Prefs::default());
    let mut shown = rect().focus_ring(&ring, true);
    let borders = &shown.style_mut().borders;
    assert_eq!(borders.len(), 2);
    assert!(
        borders
            .iter()
            .all(|b| b.alignment == BorderAlignment::Outer)
    );
    assert_eq!(borders[0].width.top, focus::GAP + focus::RING);
    assert_eq!(borders[1].width.top, focus::GAP);
    assert_eq!(u32::from(borders[0].fill), DARK.colors.accent_ring.argb());
    assert_eq!(u32::from(borders[1].fill), DARK.colors.bg_page.argb());
    assert!(
        rect()
            .focus_ring(&ring, false)
            .style_mut()
            .borders
            .is_empty()
    );

    let hc = FocusRing::of(&polyfrost_design::themes::DARK_HC, &Prefs::default());
    assert_eq!(hc.spec.width, focus::RING_HIGH_CONTRAST);
    assert_eq!(ring.wrapper(true, 8.0).style_mut().borders.len(), 1);
}

#[test]
fn live_region_is_polite() {
    let mut announcer = Announcer::new();
    announcer.announce("Saved");
    let mut region = live_region(&announcer);
    let node = &region.accessibility_data_mut().builder;
    assert_eq!(node.live(), Some(Live::Polite));
    assert_eq!(node.label(), Some("Saved"));
}
