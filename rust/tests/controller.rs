use std::time::Duration;

use polyfrost_design::controller::input::Device;
use polyfrost_design::controller::{
    Glyphs, PromptButton, cancel_button, confirm_button, family_from_ids, glyph, product_kind,
    repeat_count, stick_direction,
};
use polyfrost_design::spatial::Direction;
use polyfrost_design::{ControllerButton, ControllerFamily, GlyphSetting, ProductKind};

#[test]
fn ids_detect_dualsense_and_dualshock() {
    assert_eq!(
        family_from_ids(0x054c, 0x0ce6),
        Some(ControllerFamily::PlayStation)
    );
    assert_eq!(product_kind(0x054c, 0x0ce6), Some(ProductKind::DualSense));
    assert_eq!(product_kind(0x054c, 0x09cc), Some(ProductKind::DualShock4));
    assert_eq!(product_kind(0x045e, 0x0ce6), None);
    assert_eq!(family_from_ids(0x28de, 0x11ff), None);
    assert_eq!(family_from_ids(0x1234, 0x0001), None);
    let ds4 = product_kind(0x054c, 0x05c4);
    assert_eq!(
        glyph(ControllerButton::Back, ControllerFamily::PlayStation, ds4),
        "Share"
    );
    assert_eq!(
        glyph(
            ControllerButton::Back,
            ControllerFamily::PlayStation,
            Some(ProductKind::DualSense)
        ),
        "Create"
    );
}

#[test]
fn glyph_setting_overrides_detection() {
    assert_eq!(
        GlyphSetting::Auto.resolve(Some(ControllerFamily::Nintendo)),
        ControllerFamily::Nintendo
    );
    assert_eq!(GlyphSetting::Auto.resolve(None), ControllerFamily::Xbox);
    assert_eq!(
        GlyphSetting::PlayStation.resolve(Some(ControllerFamily::Xbox)),
        ControllerFamily::PlayStation
    );
}

#[test]
fn swap_trades_confirm_and_cancel() {
    assert_eq!(confirm_button(false), ControllerButton::South);
    assert_eq!(cancel_button(false), ControllerButton::East);
    assert_eq!(confirm_button(true), ControllerButton::East);
    assert_eq!(cancel_button(true), ControllerButton::South);
}

#[test]
fn stick_respects_the_deadzone() {
    assert_eq!(stick_direction(0.08, 0.05), None);
    assert_eq!(stick_direction(0.9, 0.3), Some(Direction::Right));
    assert_eq!(stick_direction(-0.9, 0.3), Some(Direction::Left));
    assert_eq!(stick_direction(0.1, -0.5), Some(Direction::Up));
    assert_eq!(stick_direction(0.1, 0.5), Some(Direction::Down));
}

#[test]
fn repeat_waits_then_ticks() {
    assert_eq!(repeat_count(Duration::from_millis(499)), 0);
    assert_eq!(repeat_count(Duration::from_millis(500)), 1);
    assert_eq!(repeat_count(Duration::from_millis(649)), 1);
    assert_eq!(repeat_count(Duration::from_millis(650)), 2);
}

fn device(family: ControllerFamily, kind: Option<ProductKind>) -> Option<Device> {
    Some(Device {
        family: Some(family),
        kind,
    })
}

#[test]
fn glyph_settings_round_trip_their_ids() {
    for setting in GlyphSetting::ALL {
        assert_eq!(GlyphSetting::from_id(setting.id()), Some(setting));
    }
    assert_eq!(GlyphSetting::from_id("bogus"), None);
}

#[test]
fn auto_uses_the_detected_family() {
    let glyphs = Glyphs::resolve(
        GlyphSetting::Auto,
        None,
        device(ControllerFamily::PlayStation, Some(ProductKind::DualSense)),
    );
    assert_eq!(glyphs.family, ControllerFamily::PlayStation);
    assert_eq!(glyphs.kind, Some(ProductKind::DualSense));
    assert_eq!(glyphs.label(PromptButton::Confirm), "Cross");
}

#[test]
fn auto_without_a_known_pad_falls_back() {
    let glyphs = Glyphs::resolve(GlyphSetting::Auto, None, None);
    assert_eq!(glyphs.family, ControllerFamily::Xbox);
    let steam = Glyphs::resolve(GlyphSetting::Auto, None, Some(Device::default()));
    assert_eq!(steam.family, ControllerFamily::Xbox);
    let unknown = Glyphs::resolve(
        GlyphSetting::from_id("bogus").unwrap_or_default(),
        None,
        None,
    );
    assert_eq!(unknown.family, ControllerFamily::Xbox);
}

#[test]
fn explicit_setting_wins_and_drops_foreign_product() {
    let glyphs = Glyphs::resolve(
        GlyphSetting::Xbox,
        None,
        device(ControllerFamily::PlayStation, Some(ProductKind::DualShock4)),
    );
    assert_eq!(glyphs.family, ControllerFamily::Xbox);
    assert_eq!(glyphs.kind, None);
    assert_eq!(
        glyphs.label(PromptButton::Button(ControllerButton::Back)),
        "View"
    );
}

#[test]
fn nintendo_swaps_by_default_unless_overridden() {
    let nintendo = device(ControllerFamily::Nintendo, None);
    let glyphs = Glyphs::resolve(GlyphSetting::Auto, None, nintendo);
    assert!(glyphs.swap);
    assert_eq!(glyphs.button(PromptButton::Confirm), ControllerButton::East);
    assert_eq!(glyphs.label(PromptButton::Confirm), "A");
    let kept = Glyphs::resolve(GlyphSetting::Auto, Some(false), nintendo);
    assert!(!kept.swap);
    assert_eq!(kept.button(PromptButton::Cancel), ControllerButton::East);
    let forced = Glyphs::resolve(GlyphSetting::Xbox, Some(true), None);
    assert_eq!(forced.label(PromptButton::Confirm), "B");
}

#[test]
fn the_default_swap_follows_the_pad_not_the_glyphs() {
    let xbox = device(ControllerFamily::Xbox, None);
    let nintendo = device(ControllerFamily::Nintendo, None);
    let shown_nintendo = Glyphs::resolve(GlyphSetting::Nintendo, None, xbox);
    assert_eq!(shown_nintendo.family, ControllerFamily::Nintendo);
    assert!(!shown_nintendo.swap);
    assert_eq!(
        shown_nintendo.button(PromptButton::Confirm),
        ControllerButton::South
    );
    assert!(Glyphs::resolve(GlyphSetting::Xbox, None, nintendo).swap);
    assert!(Glyphs::resolve(GlyphSetting::Nintendo, None, None).swap);
    assert!(Glyphs::resolve(GlyphSetting::Nintendo, None, Some(Device::default())).swap);
    assert!(!Glyphs::resolve(GlyphSetting::Xbox, None, Some(Device::default())).swap);
}
