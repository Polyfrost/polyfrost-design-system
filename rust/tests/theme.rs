#![cfg(feature = "serde")]

use std::fs;
use std::path::PathBuf;

use polyfrost_design::Color;
use polyfrost_design::theme::{SeedColor, THEME_TOKENS, ThemeError, ThemeFile};
use serde_json::{Map, Value, from_str, json};

fn cases() -> Value {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../dist/spec/theme-cases.json");
    let text = fs::read_to_string(&path)
        .unwrap_or_else(|err| panic!("{} is missing ({err})", path.display()));
    from_str(&text).unwrap()
}

fn list<'a>(root: &'a Value, key: &str) -> &'a Vec<Value> {
    root[key].as_array().unwrap()
}

fn number(value: &Value) -> Option<f64> {
    value.as_f64()
}

fn check_case(case: &Value) -> Vec<String> {
    let name = case["name"].as_str().unwrap();
    let mut problems = Vec::new();
    let file = match ThemeFile::from_value(&case["theme"]) {
        Ok(file) => file,
        Err(err) => return vec![format!("{name}: does not parse: {err}")],
    };
    let high = case["highContrast"].as_bool().unwrap();
    let resolved = match file.resolve(high) {
        Ok(resolved) => resolved,
        Err(err) => return vec![format!("{name}: does not resolve: {err}")],
    };
    let expected = &case["expected"];

    let colors = expected["colors"].as_object().unwrap();
    if colors.len() != THEME_TOKENS.len() {
        problems.push(format!("{name}: expected {} colors", colors.len()));
    }
    for (token, hex) in colors {
        let actual = resolved.colors.get(token).map(|c| c.to_hex());
        if actual.as_deref() != hex.as_str() {
            problems.push(format!("{name}: {token} is {actual:?}, expected {hex}"));
        }
    }
    let got: Vec<&str> = resolved.colors.iter().map(|(token, _)| token).collect();
    if got != THEME_TOKENS {
        problems.push(format!("{name}: tokens are out of order"));
    }

    if Some(resolved.radius_scale) != number(&expected["radiusScale"]) {
        problems.push(format!("{name}: radius scale {}", resolved.radius_scale));
    }
    if resolved.glass != number(&expected["glass"]) {
        problems.push(format!("{name}: glass {:?}", resolved.glass));
    }
    if Some(resolved.ring_width) != number(&expected["ringWidth"]) {
        problems.push(format!("{name}: ring width {}", resolved.ring_width));
    }
    if Some(resolved.translucent) != expected["translucent"].as_bool() {
        problems.push(format!("{name}: translucent {}", resolved.translucent));
    }
    if resolved.high_contrast != high {
        problems.push(format!(
            "{name}: high contrast flag {}",
            resolved.high_contrast
        ));
    }

    let failing: Vec<Value> = resolved
        .failing_contrast()
        .iter()
        .map(|c| {
            let mut entry = Map::new();
            entry.insert("fg".into(), Value::from(c.fg.as_str()));
            entry.insert("bg".into(), Value::from(c.bg.as_str()));
            entry.insert("minimum".into(), Value::from(c.minimum));
            Value::Object(entry)
        })
        .collect();
    let wanted: Vec<Value> = list(expected, "failing")
        .iter()
        .map(|c| {
            let mut entry = c.as_object().unwrap().clone();
            let minimum = entry["minimum"].as_f64().unwrap();
            entry.insert("minimum".into(), Value::from(minimum));
            Value::Object(entry)
        })
        .collect();
    if failing != wanted {
        problems.push(format!(
            "{name}: failing pairs differ\n  got      {failing:?}\n  expected {wanted:?}"
        ));
    }
    problems
}

#[test]
fn every_case_resolves_to_the_reference_output() {
    let root = cases();
    let cases = list(&root, "cases");
    assert_eq!(cases.len(), 64);
    let problems: Vec<String> = cases.iter().flat_map(check_case).collect();
    assert!(problems.is_empty(), "{}", problems.join("\n"));
}

#[test]
fn every_invalid_theme_is_rejected_at_its_path() {
    let root = cases();
    let invalid = list(&root, "invalid");
    assert_eq!(invalid.len(), 8);
    for case in invalid {
        let name = case["name"].as_str().unwrap();
        let path = case["path"].as_str().unwrap();
        match ThemeFile::from_value(&case["theme"]) {
            Ok(_) => panic!("{name}: was accepted"),
            Err(ThemeError::Invalid(problems)) => assert!(
                problems.iter().any(|p| p.starts_with(&format!("{path}:"))),
                "{name}: no problem at {path}: {problems:?}"
            ),
            Err(other) => panic!("{name}: wrong error {other}"),
        }
    }
}

#[test]
fn a_theme_file_round_trips_through_json() {
    let root = cases();
    for case in list(&root, "cases") {
        let file = ThemeFile::from_value(&case["theme"]).unwrap();
        assert_eq!(file.to_value(), case["theme"], "{}", case["name"]);
        assert_eq!(ThemeFile::from_json(&file.to_json()).unwrap(), file);
    }
}

#[test]
fn a_seed_resolves_the_same_after_a_save_and_reload() {
    let mut file = ThemeFile::from_json(
        r##"{"format":1,"id":"s","name":"S","style":"polyglass","mode":"dark"}"##,
    )
    .unwrap();
    let color = Color::rgba(0x4C, 0x8D, 0xFF, 0x80);
    assert_eq!(SeedColor::rgb(color).color().a, 255);
    for seed in [
        SeedColor::rgb(color),
        SeedColor::rgba(color),
        SeedColor::rgba(color.with_alpha(255)),
        SeedColor::from(color),
    ] {
        file.seeds.insert("background".into(), seed);
        let reloaded = ThemeFile::from_json(&file.to_json()).unwrap();
        assert_eq!(reloaded, file);
        assert_eq!(
            reloaded.resolve(false).unwrap(),
            file.resolve(false).unwrap()
        );
    }
}

#[test]
fn broken_json_is_rejected() {
    assert!(matches!(
        ThemeFile::from_json("{\"format\": 1,"),
        Err(ThemeError::Json(_))
    ));
}

#[cfg(feature = "share-codes")]
mod share_codes {
    use std::fmt::Debug;

    use super::*;
    use miniz_oxide::deflate::compress_to_vec_zlib;
    use polyfrost_design::theme::FontSlotName;

    const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";

    fn pack(prefix: &str, json: &str) -> String {
        let mut out = prefix.to_owned();
        for chunk in compress_to_vec_zlib(json.as_bytes(), 9).chunks(3) {
            let packed = chunk
                .iter()
                .enumerate()
                .fold(0u32, |acc, (i, b)| acc | (u32::from(*b) << (16 - 8 * i)));
            for i in 0..=chunk.len() {
                out.push(char::from(
                    ALPHABET[(packed >> (18 - 6 * i) & 0x3F) as usize],
                ));
            }
        }
        out
    }

    fn noise(length: usize) -> String {
        let mut state = 0x9E37_79B9_7F4A_7C15u64;
        (0..length)
            .map(|_| {
                state ^= state << 13;
                state ^= state >> 7;
                state ^= state << 17;
                char::from(ALPHABET[(state >> 58) as usize])
            })
            .collect()
    }

    fn authored(length: usize) -> ThemeFile {
        let mut file = ThemeFile::from_json(
            r##"{"format":1,"id":"long","name":"Long","style":"polyfrost","mode":"dark"}"##,
        )
        .unwrap();
        file.author = Some(noise(length));
        file
    }

    fn share_error<T: Debug>(result: Result<T, ThemeError>) -> String {
        match result {
            Err(ThemeError::ShareCode(message)) => message,
            other => panic!("expected a share code error, got {other:?}"),
        }
    }

    fn with_key<'a>(root: &'a Value, key: &str) -> Vec<&'a Value> {
        list(root, "cases")
            .iter()
            .filter(|c| c.get(key).is_some())
            .collect()
    }

    #[test]
    fn pt1_codes_decode_to_the_case_theme() {
        let root = cases();
        let shared = with_key(&root, "share");
        assert!(!shared.is_empty());
        for case in shared {
            let decoded = ThemeFile::from_share_code(case["share"].as_str().unwrap()).unwrap();
            assert_eq!(decoded.to_value(), case["theme"]);
        }
    }

    #[test]
    fn pt1_codes_round_trip() {
        let root = cases();
        for case in list(&root, "cases") {
            let file = ThemeFile::from_value(&case["theme"]).unwrap();
            let code = file.to_share_code().unwrap();
            assert!(code.starts_with("PT1."));
            assert!(
                code[4..]
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
            );
            let mut expected = file.clone();
            for font in expected.fonts.values_mut() {
                font.files.clear();
            }
            assert_eq!(ThemeFile::from_share_code(&code).unwrap(), expected);
        }
    }

    #[test]
    fn pt1_codes_drop_font_files() {
        let mut file = ThemeFile::from_json(
            r##"{"format":1,"id":"f","name":"F","style":"polyfrost","mode":"dark","fonts":{"sans":{"family":"Inter","files":["fonts/Inter.ttf"]}}}"##,
        )
        .unwrap();
        let decoded = ThemeFile::from_share_code(&file.to_share_code().unwrap()).unwrap();
        file.fonts
            .get_mut(&FontSlotName::Sans)
            .unwrap()
            .files
            .clear();
        assert_eq!(decoded, file);
    }

    #[test]
    fn pt1_codes_over_the_limit_are_rejected() {
        let code = (3800..4200)
            .map(|n| pack("PT1.", &authored(n).to_json()))
            .find(|code| (4097..=4100).contains(&code.len()))
            .unwrap();
        assert_eq!(
            share_error(ThemeFile::from_share_code(&code)),
            format!(
                "The code is {} characters long. The limit is 4096.",
                code.len()
            )
        );
    }

    #[test]
    fn pt1_codes_at_the_limit_are_accepted() {
        let (file, code) = (3800..4200)
            .map(authored)
            .find_map(|file| {
                let code = file.to_share_code().ok()?;
                (code.len() == 4096).then_some((file, code))
            })
            .unwrap();
        assert_eq!(ThemeFile::from_share_code(&code).unwrap(), file);
    }

    #[test]
    fn themes_too_large_for_any_decoder_are_not_encoded() {
        let wording = "The theme is too large to share. The limit is 65536 bytes.";
        let mut author = authored(0);
        author.author = Some("a".repeat(65_536));
        assert_eq!(share_error(author.to_share_code()), wording);
        let mut apps = authored(0);
        apps.apps
            .insert("oneclient".into(), json!({ "blob": "b".repeat(65_536) }));
        assert_eq!(share_error(apps.to_share_code()), wording);
        let mut fits = authored(0);
        let shell = fits.to_value().to_string().len();
        fits.author = Some("a".repeat(65_536 - shell));
        assert_eq!(fits.to_value().to_string().len(), 65_536);
        assert_eq!(
            ThemeFile::from_share_code(&fits.to_share_code().unwrap()).unwrap(),
            fits
        );
    }

    #[test]
    fn pt1_codes_that_inflate_past_the_cap_are_rejected() {
        let file = ThemeFile::from_json(
            r##"{"format":1,"id":"bomb","name":"Bomb","style":"polyfrost","mode":"dark"}"##,
        )
        .unwrap();
        let mut json = file.to_value();
        json["author"] = Value::from("A".repeat(70_000));
        let code = pack("PT1.", &json.to_string());
        assert!(code.len() < 4096);
        assert_eq!(
            share_error(ThemeFile::from_share_code(&code)),
            "The theme in the code is too large. The limit is 65536 bytes."
        );
    }

    #[test]
    fn malformed_pt1_codes_are_rejected() {
        assert!(matches!(
            ThemeFile::from_share_code("PT2.abc"),
            Err(ThemeError::ShareCode(_))
        ));
        assert!(matches!(
            ThemeFile::from_share_code("PT1.ab+c"),
            Err(ThemeError::ShareCode(_))
        ));
        assert!(matches!(
            ThemeFile::from_share_code("PT1.abcd"),
            Err(ThemeError::ShareCode(_))
        ));
    }

    #[test]
    fn oc1_codes_import_to_the_case_theme() {
        let root = cases();
        let imported = with_key(&root, "oc1");
        assert_eq!(imported.len(), 8);
        for case in imported {
            let oc1 = &case["oc1"];
            let file =
                ThemeFile::from_oc1(oc1["code"].as_str().unwrap(), oc1["id"].as_str().unwrap())
                    .unwrap();
            assert_eq!(file.to_value(), case["theme"], "{}", case["name"]);
        }
    }

    #[test]
    fn oc1_fonts_follow_oneconfig() {
        let fonts = |base: &str, font: &str| {
            let code = pack(
                "OC1.",
                &format!(
                    r##"{{"v":1,"name":"Ocean","base":"{base}","light":false,"c":{{"bg":"#FF0E1116","surface":"#FF171B22","text":"#FFE6E9EF","text2":"#B3E6E9EF","border":"#1FFFFFFF"}},"font":{font}}}"##
                ),
            );
            ThemeFile::from_oc1(&code, "x").unwrap().fonts
        };
        let smooth = fonts("minecraft", r#""POPPINS""#);
        assert_eq!(smooth.len(), 1);
        assert_eq!(smooth[&FontSlotName::Pixel].family, "Poppins");
        let pixel = fonts("polyfrosted", r#""minecraft""#);
        assert_eq!(pixel.len(), 1);
        assert_eq!(pixel[&FontSlotName::Sans].family, "Minecraft");
        for (base, font) in [
            ("minecraft", r#""minecraft""#),
            ("polyglass", r#""poppins""#),
            ("polyfrosted", r#""comic""#),
            ("minecraft", "3"),
            ("minecraft", "null"),
        ] {
            assert!(fonts(base, font).is_empty(), "{base} {font}");
        }
    }

    #[test]
    fn oc1_font_picks_fill_their_slots_like_oneconfig() {
        let fonts = |base: &str, picks: &str, font: &str| {
            let code = pack(
                "OC1.",
                &format!(
                    r##"{{"v":1,"name":"Ocean","base":"{base}","light":false,"c":{{"bg":"#FF0E1116","surface":"#FF171B22","text":"#FFE6E9EF","text2":"#B3E6E9EF","border":"#1FFFFFFF"}},"font":{font},"fonts":{picks}}}"##
                ),
            );
            ThemeFile::from_oc1(&code, "x")
                .unwrap()
                .fonts
                .into_iter()
                .map(|(slot, pick)| (slot, pick.family, pick.size_adjust))
                .collect::<Vec<_>>()
        };
        let long = "x".repeat(63);
        assert_eq!(
            fonts(
                "polyglass",
                &format!(
                    r#"{{"pixel":{{"family":"Big"}},"sans":{{"family":" \u0007Inter\u009F ","size-adjust":1.1}},"mono":{{"family":"JetBrains Mono"}},"display":{{"family":"{long} yz","size-adjust":2}}}}"#
                ),
                "null",
            ),
            [
                (FontSlotName::Sans, "Inter".to_owned(), Some(1.1)),
                (FontSlotName::Display, long.clone(), Some(1.25)),
                (FontSlotName::Mono, "JetBrains Mono".to_owned(), None),
            ]
        );
        assert_eq!(
            fonts(
                "polyglass",
                r#"{"sans":{"family":"Inter","size-adjust":0.5}}"#,
                "null"
            ),
            [(FontSlotName::Sans, "Inter".to_owned(), Some(0.75))]
        );
        assert_eq!(
            fonts(
                "polyglass",
                r#"{"body":{"family":"Comic"},"sans":{"family":"Pick","size-adjust":"1.1"},"mono":"Fira Code","display":{"family":" \u0001 "}}"#,
                "null"
            ),
            [(FontSlotName::Sans, "Pick".to_owned(), None)]
        );
        for bad in [
            "[]",
            r#""sans""#,
            "3",
            "null",
            r#"{"body":{"family":"Comic"}}"#,
            r#"{"display":{"family":3}}"#,
        ] {
            assert!(fonts("polyglass", bad, "null").is_empty(), "{bad}");
        }
        let minecraft = r#""minecraft""#;
        let poppins = r#""poppins""#;
        let text = |base: &str, font: &str, picks: &str| fonts(base, picks, font);
        let one = |slot: FontSlotName, family: &str| vec![(slot, family.to_owned(), None)];
        assert_eq!(
            text(
                "polyglass",
                minecraft,
                r#"{"pixel":{"family":"Inter","size-adjust":1.1},"sans":{"family":"Ignored"}}"#
            ),
            [(FontSlotName::Sans, "Inter".to_owned(), Some(1.1))]
        );
        assert_eq!(
            text("polyglass", minecraft, r#"{"sans":{"family":"Inter"}}"#),
            one(FontSlotName::Sans, "Minecraft")
        );
        assert_eq!(
            text(
                "minecraft",
                poppins,
                r#"{"sans":{"family":"Inter"},"pixel":{"family":"Ignored"}}"#
            ),
            one(FontSlotName::Pixel, "Inter")
        );
        assert_eq!(
            text("minecraft", poppins, r#"{"pixel":{"family":"Inter"}}"#),
            one(FontSlotName::Pixel, "Poppins")
        );
        assert_eq!(
            text("minecraft", "null", r#"{"pixel":{"family":"Inter"}}"#),
            one(FontSlotName::Pixel, "Inter")
        );
        assert!(text("minecraft", "null", r#"{"sans":{"family":"Inter"}}"#).is_empty());
        assert_eq!(
            text(
                "polyfrosted",
                minecraft,
                r#"{"mono":{"family":"Fira Code"}}"#
            ),
            [
                (FontSlotName::Sans, "Minecraft".to_owned(), None),
                (FontSlotName::Mono, "Fira Code".to_owned(), None),
            ]
        );
        assert_eq!(
            text("polyfrosted", minecraft, r#"{"pixel":{"family":" "}}"#),
            one(FontSlotName::Sans, "Minecraft")
        );
    }

    #[test]
    fn oc1_codes_with_a_bad_version_are_rejected() {
        let oc1 = |version: u32| {
            pack(
                "OC1.",
                &format!(
                    r##"{{"v":{version},"name":"Ocean","base":"polyglass","light":false,"c":{{"bg":"#FF0E1116","surface":"#FF171B22","text":"#FFE6E9EF","text2":"#B3E6E9EF","border":"#1FFFFFFF"}}}}"##
                ),
            )
        };
        assert!(ThemeFile::from_oc1(&oc1(1), "x").is_ok());
        assert_eq!(
            share_error(ThemeFile::from_oc1(&oc1(2), "x")),
            "Only OC1 version 1 can be imported."
        );
    }
}
