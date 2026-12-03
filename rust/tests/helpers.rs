use polyfrost_design::themes::{ALL, DARK};
use polyfrost_design::{Color, on_color, rounded, with_alpha};

#[test]
fn on_color_picks_the_ink_the_tokens_chose() {
    for theme in ALL {
        let c = &theme.colors;
        assert_eq!(
            on_color(c.accent_solid),
            c.accent_on_solid,
            "{} accent",
            theme.id
        );
        assert_eq!(
            on_color(c.status_danger_solid),
            c.status_danger_on_solid,
            "{} danger",
            theme.id
        );
        assert_eq!(
            on_color(c.status_success_solid),
            c.status_success_on_solid,
            "{} success",
            theme.id
        );
        assert_eq!(
            on_color(c.status_warning_solid),
            c.status_warning_on_solid,
            "{} warning",
            theme.id
        );
        assert_eq!(
            on_color(c.status_info_solid),
            c.status_info_on_solid,
            "{} info",
            theme.id
        );
    }
}

#[test]
fn rounded_scales_by_the_theme_radius() {
    assert_eq!(rounded(8.0, 1.0), 8.0);
    assert_eq!(rounded(8.0, 0.0), 0.0);
}

#[test]
fn with_alpha_replaces_alpha_only() {
    let c = with_alpha(DARK.colors.text_primary, 0x80);
    assert_eq!(c, Color::rgba(0xD5, 0xDB, 0xFF, 0x80));
    assert_eq!(c.to_hex(), "#D5DBFF80");
}

#[test]
fn colors_parse_and_print_launcher_hex() {
    assert_eq!(
        Color::from_hex("#11171C"),
        Some(Color::rgb(0x11, 0x17, 0x1C))
    );
    assert_eq!(
        Color::from_hex("#ffffff1a"),
        Some(Color::rgba(255, 255, 255, 0x1A))
    );
    assert_eq!(
        Color::from_hex(" 405DFF "),
        Some(Color::rgb(0x40, 0x5D, 0xFF))
    );
    assert_eq!(Color::from_hex("#12345"), None);
    assert_eq!(Color::from_hex("#GG0000"), None);
    assert_eq!(Color::from_rgba(0x405DFFFF).argb(), 0xFF405DFF);
    assert!((Color::WHITE.contrast(Color::BLACK) - 21.0).abs() < 1e-9);
}
