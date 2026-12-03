#![cfg(feature = "serde")]

use std::path::PathBuf;

use polyfrost_design::themes::{self, DARK, LIGHT};
use polyfrost_design::{Color, Palette, Theme};
use serde_json::Value;

fn launcher_file(name: &str) -> Value {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../dist/launcher")
        .join(name);
    let text = std::fs::read_to_string(&path).unwrap_or_else(|err| {
        panic!(
            "{} is missing ({err}); run `node scripts/build.ts` first",
            path.display()
        )
    });
    serde_json::from_str(&text).unwrap()
}

#[test]
fn palettes_match_the_launcher_files_and_round_trip() {
    let pairs: [(&str, &Theme); 8] = [
        ("dark.json", &DARK),
        ("light.json", &LIGHT),
        ("minecraft-dark.json", &themes::DARK_PIXEL),
        ("minecraft-light.json", &themes::LIGHT_PIXEL),
        ("dark-hc.json", &themes::DARK_HC),
        ("light-hc.json", &themes::LIGHT_HC),
        ("minecraft-dark-hc.json", &themes::DARK_PIXEL_HC),
        ("minecraft-light-hc.json", &themes::LIGHT_PIXEL_HC),
    ];
    for (name, theme) in pairs {
        let colors = launcher_file(name)["colors"].clone();
        let parsed: Palette = serde_json::from_value(colors.clone()).unwrap();
        assert_eq!(parsed, Palette::from(theme), "{name}");
        assert_eq!(serde_json::to_value(parsed).unwrap(), colors, "{name}");
    }
}

#[test]
fn older_launcher_files_still_load() {
    let old = r##"{
        "light": false,
        "page": "#11171C",
        "page_elevated": "#151C22",
        "card": "#1A2229",
        "component": "#1A2229",
        "border": "#FFFFFF1A",
        "text": "#D5DBFF",
        "text_secondary": "#757883",
        "accent": "#2B4BFF"
    }"##;
    let palette: Palette = serde_json::from_str(old).unwrap();
    assert_eq!(palette.border, Color::rgba(255, 255, 255, 0x1A));
    assert_eq!(palette.danger, None);
    let json = serde_json::to_value(palette).unwrap();
    assert!(json.get("danger").is_none());

    let filled = palette.with_defaults();
    assert_eq!(filled.danger, Some(DARK.colors.status_danger_text));
    assert_eq!(filled.on_accent, Some(DARK.colors.accent_on_solid));
    assert_eq!(filled.page, palette.page);

    let light: Palette =
        serde_json::from_str(&old.replace("\"light\": false", "\"light\": true")).unwrap();
    assert_eq!(
        light.with_defaults().warning,
        Some(LIGHT.colors.status_warning_text)
    );
}

#[test]
fn missing_light_flag_means_dark_and_bad_hex_is_an_error() {
    let mut value = serde_json::to_value(Palette::from(&DARK)).unwrap();
    value.as_object_mut().unwrap().remove("light");
    let palette: Palette = serde_json::from_value(value.clone()).unwrap();
    assert!(!palette.light);

    value["page"] = Value::from("#12345");
    assert!(serde_json::from_value::<Palette>(value).is_err());
}
