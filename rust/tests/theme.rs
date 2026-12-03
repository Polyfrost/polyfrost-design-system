#![cfg(feature = "serde")]

use std::path::PathBuf;

use polyfrost_design::theme::{THEME_TOKENS, ThemeError, ThemeFile};
use serde_json::{Map, Value};

fn cases() -> Value {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../dist/spec/theme-cases.json");
    let text = std::fs::read_to_string(&path)
        .unwrap_or_else(|err| panic!("{} is missing ({err})", path.display()));
    serde_json::from_str(&text).unwrap()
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
    assert_eq!(cases.len(), 47);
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
fn broken_json_is_rejected() {
    assert!(matches!(
        ThemeFile::from_json("{\"format\": 1,"),
        Err(ThemeError::Json(_))
    ));
}

#[cfg(feature = "share-codes")]
mod share_codes {
    use super::*;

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
            .get_mut(&polyfrost_design::theme::FontSlotName::Sans)
            .unwrap()
            .files
            .clear();
        assert_eq!(decoded, file);
    }

    #[test]
    fn pt1_codes_over_the_limit_are_rejected() {
        let long = format!("PT1.{}", "A".repeat(4093));
        assert!(matches!(
            ThemeFile::from_share_code(&long),
            Err(ThemeError::ShareCode(_))
        ));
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
        assert_eq!(imported.len(), 3);
        for case in imported {
            let oc1 = &case["oc1"];
            let file =
                ThemeFile::from_oc1(oc1["code"].as_str().unwrap(), oc1["id"].as_str().unwrap())
                    .unwrap();
            assert_eq!(file.to_value(), case["theme"], "{}", case["name"]);
        }
    }

    #[test]
    fn oc1_codes_with_a_bad_version_are_rejected() {
        assert!(matches!(
            ThemeFile::from_oc1("OC1.", "x"),
            Err(ThemeError::ShareCode(_))
        ));
    }
}
