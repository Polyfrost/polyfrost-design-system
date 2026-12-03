use polyfrost_design::themes::{self, ALL, DARK, LIGHT};
use polyfrost_design::{
    Color, Contrast, Scheme, Style, Theme, easing, layer, radius, space, type_scale,
};

#[test]
fn flat_pages_match_the_ladder() {
    assert_eq!(DARK.colors.bg_page, Color::rgb(0x11, 0x17, 0x1C));
    assert_eq!(LIGHT.colors.bg_page, Color::rgb(0xD0, 0xD7, 0xF3));
    assert_eq!(DARK.colors.bg_page.to_hex(), "#11171C");
    assert_eq!(LIGHT.colors.bg_page.to_hex(), "#D0D7F3");
}

#[test]
fn all_twelve_themes_are_reachable_by_their_axes() {
    assert_eq!(ALL.len(), 12);
    for theme in ALL {
        assert_eq!(Theme::of(theme.scheme, theme.style, theme.contrast), theme);
    }
    let mut ids: Vec<&str> = ALL.iter().map(|t| t.id).collect();
    ids.sort_unstable();
    ids.dedup();
    assert_eq!(ids.len(), 12);
    assert_eq!(
        Theme::of(Scheme::Light, Style::Pixel, Contrast::High).id,
        "light-pixel-hc"
    );
}

#[test]
fn pixel_themes_are_square_and_flat() {
    for theme in ALL.iter().filter(|t| t.style == Style::Pixel) {
        assert_eq!(theme.radius_scale, 0.0);
        assert!(!theme.shadows_enabled);
        assert!(theme.shadows.raised.is_empty());
        assert!(theme.shadows.dropdown.is_empty());
        assert!(theme.shadows.dialog.is_empty());
        assert_eq!(theme.font_family, "Minecraft");
    }
    assert_eq!(DARK.shadows.dropdown.len(), 2);
    assert_eq!(DARK.shadows.dropdown[0].y, 4.0);
    assert_eq!(
        DARK.shadows.dropdown[0].color,
        Color::rgba(0x02, 0x04, 0x0A, 0x43)
    );
}

#[test]
fn glass_keeps_its_protected_values() {
    assert_eq!(themes::DARK_GLASS.colors.bg_page.to_hex(), "#16181D8C");
    let translucent: Vec<&str> = ALL.iter().filter(|t| t.translucent).map(|t| t.id).collect();
    assert_eq!(translucent, ["dark-glass", "light-glass"]);
}

#[test]
fn derived_states_darken_fills_and_lift_controls() {
    assert_eq!(DARK.colors.bg_control_hover.to_hex(), "#29313A");
    assert!(DARK.colors.accent_pressed.luminance() < DARK.colors.accent_hover.luminance());
    assert!(DARK.colors.accent_hover.luminance() < DARK.colors.accent_solid.luminance());
    assert_eq!(DARK.colors.bg_control_disabled.a, 255);
}

#[test]
fn foundation_constants_are_exported() {
    assert_eq!(space::S8, 8.0);
    assert_eq!(radius::LG, 12.0);
    assert_eq!(layer::TOOLTIP, 7);
    assert_eq!(easing::STANDARD.x1, 0.33);
    assert_eq!(type_scale::BODY.size, 14.0);
    assert_eq!(polyfrost_design::duration::MODERATE_MS, 240);
    assert_eq!(polyfrost_design::font::family::SANS, "Poppins");
    assert_eq!(polyfrost_design::size::control::MD.height, 32.0);
    assert_eq!(
        polyfrost_design::primitives::ACCENT_DEFAULT.to_hex(),
        "#405DFF"
    );
}
