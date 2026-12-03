use std::path::PathBuf;
use std::time::{Duration, Instant};

use polyfrost_design::controller::{
    self, CANCEL, CONFIRM, FALLBACK_FAMILY, REPEAT_DELAY_MS, REPEAT_INTERVAL_MS, STICK_DEADZONE,
    TRIGGER_THRESHOLD, VIRTUAL_GAMEPADS, family_from_ids, glyph, product_kind, swap_confirm_cancel,
};
use polyfrost_design::{
    A11yRole, Announcer, ControllerAxis, ControllerButton, ControllerFamily, GlyphSetting,
    InputMode, Prefs, ProductKind, TOOLTIP_DELAY_MS, Transition, duration, focus, focus_ring,
    focus_visible,
};
use serde_json::{Map, Value};

fn spec() -> Value {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../spec/interaction.json");
    let text = std::fs::read_to_string(&path)
        .unwrap_or_else(|err| panic!("{} is missing ({err})", path.display()));
    serde_json::from_str(&text).unwrap()
}

fn ms(value: &Value) -> u64 {
    value
        .as_str()
        .and_then(|s| s.strip_suffix("ms"))
        .and_then(|s| s.parse().ok())
        .unwrap_or_else(|| panic!("{value} is not a duration in ms"))
}

fn object(value: &Value) -> &Map<String, Value> {
    value
        .as_object()
        .unwrap_or_else(|| panic!("{value} is not an object"))
}

fn hex(value: &Value) -> u16 {
    u16::from_str_radix(value.as_str().unwrap(), 16).unwrap()
}

fn family(id: &str) -> ControllerFamily {
    ControllerFamily::ALL
        .into_iter()
        .find(|f| f.id() == id)
        .unwrap_or_else(|| panic!("unknown family {id}"))
}

#[test]
fn roles_match_the_spec() {
    let spec = spec();
    let roles = object(&spec["roles"]);
    assert_eq!(roles.len(), A11yRole::ALL.len());
    for (id, entry) in roles {
        let role = A11yRole::from_id(id).unwrap_or_else(|| panic!("missing role {id}"));
        assert_eq!(role.id(), id);
        assert_eq!(role.aria(), entry["aria"].as_str().unwrap(), "{id} aria");
        assert_eq!(
            role.spoken(),
            entry["spoken"].as_str().unwrap(),
            "{id} spoken"
        );
    }
    for (name, component) in object(&spec["components"]) {
        if let Some(role) = component["role"].as_str() {
            assert!(A11yRole::from_id(role).is_some(), "{name} uses {role}");
        }
    }
}

#[cfg(feature = "freya-0_5")]
#[test]
fn roles_map_to_the_spec_accesskit_roles() {
    let spec = spec();
    for (id, entry) in object(&spec["roles"]) {
        let role = A11yRole::from_id(id).unwrap();
        assert_eq!(
            format!("{:?}", role.accesskit()),
            entry["accesskit"].as_str().unwrap(),
            "{id}"
        );
    }
}

#[test]
fn controller_mapping_matches_the_spec() {
    let spec = spec();
    let c = &spec["controller"];
    let buttons = object(&c["buttons"]);
    for button in ControllerButton::ALL {
        let expected = buttons.get(button.id()).and_then(Value::as_str);
        assert_eq!(button.action().map(|a| a.id()), expected, "{}", button.id());
    }
    for id in buttons.keys() {
        assert!(
            ControllerButton::from_id(id).is_some(),
            "unknown button {id}"
        );
    }
    let axes = object(&c["axes"]);
    assert_eq!(axes.len(), ControllerAxis::ALL.len());
    for axis in ControllerAxis::ALL {
        assert_eq!(
            Some(axis.action().id()),
            axes.get(axis.id()).and_then(Value::as_str),
            "{}",
            axis.id()
        );
    }
    assert_eq!(c["confirm"].as_str(), Some(CONFIRM.id()));
    assert_eq!(c["cancel"].as_str(), Some(CANCEL.id()));
    assert_eq!(c["navigation"].as_str(), Some("spatial"));
    assert_eq!(
        c["stickDeadzone"].as_f64().map(|v| v as f32),
        Some(STICK_DEADZONE)
    );
    assert_eq!(
        c["triggerThreshold"].as_f64().map(|v| v as f32),
        Some(TRIGGER_THRESHOLD)
    );
    assert_eq!(ms(&c["repeatDelay"]), REPEAT_DELAY_MS);
    assert_eq!(ms(&c["repeatInterval"]), REPEAT_INTERVAL_MS);

    for (name, component) in object(&spec["components"]) {
        if let Some(map) = component.get("controller") {
            for id in object(map).keys() {
                assert!(ControllerButton::from_id(id).is_some(), "{name}: {id}");
            }
        }
    }
    let opens = spec["components"]["context-menu"]["opensWith"]["controller"]
        .as_str()
        .unwrap();
    assert!(ControllerButton::from_id(opens).is_some());
}

#[test]
fn confirm_cancel_swap_matches_the_spec() {
    let spec = spec();
    let swap = &spec["controller"]["swapConfirmCancel"];
    assert_eq!(swap["userSetting"].as_bool(), Some(true));
    let default_on: Vec<&str> = swap["defaultOnFor"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v.as_str().unwrap())
        .collect();
    for f in ControllerFamily::ALL {
        assert_eq!(
            f.swaps_by_default(),
            default_on.contains(&f.id()),
            "{}",
            f.id()
        );
        let swapped = swap_confirm_cancel(f, None);
        assert_eq!(controller::confirm_button(swapped) == CANCEL, swapped);
        assert!(!swap_confirm_cancel(f, Some(false)));
        assert!(swap_confirm_cancel(f, Some(true)));
    }
}

#[test]
fn families_and_glyphs_match_the_spec() {
    let spec = spec();
    let c = &spec["controller"];
    let families = object(&c["families"]);
    assert_eq!(families.len(), ControllerFamily::ALL.len());
    for (id, entry) in families {
        let f = family(id);
        let vendors: Vec<u16> = entry["vendors"]
            .as_array()
            .unwrap()
            .iter()
            .map(hex)
            .collect();
        assert_eq!(f.vendors(), vendors.as_slice(), "{id} vendors");

        let products = entry.get("products").map(object);
        for kind in ProductKind::ALL.into_iter().filter(|k| k.family() == f) {
            let listed: Vec<u16> = products
                .and_then(|p| p.get(kind.id()))
                .unwrap_or_else(|| panic!("{id} lacks {}", kind.id()))
                .as_array()
                .unwrap()
                .iter()
                .map(hex)
                .collect();
            assert_eq!(kind.products(), listed.as_slice(), "{}", kind.id());
        }
        if let Some(products) = products {
            for (kind_id, ids) in products {
                let kind = ProductKind::ALL
                    .into_iter()
                    .find(|k| k.id() == kind_id)
                    .unwrap_or_else(|| panic!("unknown product {kind_id}"));
                for product in ids.as_array().unwrap().iter().map(hex) {
                    for vendor in &vendors {
                        assert_eq!(family_from_ids(*vendor, product), Some(f));
                        assert_eq!(product_kind(*vendor, product), Some(kind));
                    }
                }
            }
        }
        for vendor in &vendors {
            assert_eq!(family_from_ids(*vendor, 0x0001), Some(f));
            assert_eq!(product_kind(*vendor, 0x0001), None);
        }

        let glyphs = object(&entry["glyphs"]);
        for (button_id, text) in glyphs {
            let button = ControllerButton::from_id(button_id).unwrap();
            assert_eq!(
                glyph(button, f, None),
                text.as_str().unwrap(),
                "{id} {button_id}"
            );
        }
        for button in ControllerButton::ALL
            .into_iter()
            .filter(|b| b.axis().is_none())
        {
            assert!(
                glyphs.contains_key(button.id()),
                "{id} lacks {}",
                button.id()
            );
        }
        for kind in ProductKind::ALL.into_iter().filter(|k| k.family() == f) {
            let overrides = entry
                .get("glyphOverrides")
                .and_then(|o| o.get(kind.id()))
                .map(object);
            for button in ControllerButton::ALL
                .into_iter()
                .filter(|b| b.axis().is_none())
            {
                let expected = overrides
                    .and_then(|o| o.get(button.id()))
                    .or_else(|| glyphs.get(button.id()))
                    .and_then(Value::as_str)
                    .unwrap();
                assert_eq!(
                    glyph(button, f, Some(kind)),
                    expected,
                    "{} {}",
                    kind.id(),
                    button.id()
                );
            }
        }
    }

    assert_eq!(c["fallbackFamily"].as_str(), Some(FALLBACK_FAMILY.id()));
    let virtuals = c["virtualGamepads"].as_array().unwrap();
    assert_eq!(virtuals.len(), VIRTUAL_GAMEPADS.len());
    for pad in virtuals {
        let (vendor, product) = (hex(&pad["vendor"]), hex(&pad["product"]));
        assert!(VIRTUAL_GAMEPADS.contains(&(vendor, product)));
        assert_eq!(pad["family"].as_str(), Some("from-setting"));
        assert_eq!(family_from_ids(vendor, product), None);
        for setting in GlyphSetting::ALL {
            let expected = setting.family().unwrap_or(FALLBACK_FAMILY);
            assert_eq!(setting.resolve(family_from_ids(vendor, product)), expected);
        }
    }

    let settings: Vec<&str> = c["glyphSetting"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v.as_str().unwrap())
        .collect();
    let ours: Vec<&str> = GlyphSetting::ALL.iter().map(|s| s.id()).collect();
    assert_eq!(settings, ours);
}

#[test]
fn timings_match_the_spec() {
    let spec = spec();
    assert_eq!(ms(&spec["tooltip"]["showDelay"]), TOOLTIP_DELAY_MS);
    assert_eq!(
        ms(&spec["announce"]["repeatSuppress"]),
        Announcer::REPEAT_MS
    );
    assert_eq!(spec["announce"]["politeness"].as_str(), Some("polite"));
    assert_eq!(
        Announcer::new().repeat(),
        Duration::from_millis(Announcer::REPEAT_MS)
    );

    let mut announcer = Announcer::new();
    let start = Instant::now();
    let window = Duration::from_millis(ms(&spec["announce"]["repeatSuppress"]));
    assert!(announcer.announce_at("Saved", start));
    assert!(!announcer.announce_at("Saved", start + window - Duration::from_millis(1)));
    assert!(announcer.announce_at("Saved", start + window));
}

#[test]
fn focus_and_motion_match_the_spec() {
    let spec = spec();
    let f = &spec["focus"];
    assert_eq!(f["ringWidth"].as_str(), Some("{focus.ring}"));
    assert_eq!(f["ringGap"].as_str(), Some("{focus.gap}"));
    assert_eq!(
        f["ringWidthHighContrast"].as_str(),
        Some("{focus.ring-high-contrast}")
    );
    let ring = focus_ring(&Prefs::default(), false);
    assert_eq!((ring.width, ring.gap), (focus::RING, focus::GAP));
    assert_eq!(
        focus_ring(&Prefs::default(), true).width,
        focus::RING_HIGH_CONTRAST
    );
    assert_eq!(
        spec["pointer"]["minHitTarget"].as_str(),
        Some("{size.hit-target}")
    );

    let shows: Vec<&str> = f["showRingOn"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v.as_str().unwrap())
        .collect();
    for mode in [
        InputMode::Keyboard,
        InputMode::Controller,
        InputMode::Pointer,
    ] {
        assert_eq!(
            focus_visible(mode, false),
            shows.contains(&mode.id()),
            "{}",
            mode.id()
        );
    }
    assert_eq!(
        focus_visible(InputMode::Pointer, false),
        f["pointerShowsRing"].as_bool().unwrap()
    );
    assert_eq!(
        focus_visible(InputMode::Pointer, true),
        f["textFieldsShowRingOnPointer"].as_bool().unwrap()
    );

    let m = &spec["motion"];
    assert_eq!(m["reducedBehavior"].as_str(), Some("snap"));
    assert_eq!(m["reducedEnterExit"].as_str(), Some("fade"));
    assert_eq!(
        m["reducedEnterExitDuration"].as_str(),
        Some("{duration.standard}")
    );
    let reduced = Prefs {
        reduced_motion: true,
        ..Prefs::default()
    }
    .motion();
    assert_eq!(reduced.duration(duration::SLOW_MS), 0);
    assert_eq!(reduced.enter(), Transition::Fade(duration::STANDARD_MS));
    assert_eq!(reduced.exit(), Transition::Fade(duration::STANDARD_MS));
    for key in ["motion", "contrast", "transparency"] {
        let sources = spec[key]
            .get("reducedSources")
            .or_else(|| spec[key].get("highSources"))
            .unwrap();
        assert_eq!(sources, &serde_json::json!(["app", "os"]), "{key}");
    }
}

#[cfg(feature = "serde")]
#[test]
fn serde_names_match_the_spec_ids() {
    let spec = spec();
    for id in object(&spec["roles"]).keys() {
        let role: A11yRole = serde_json::from_value(Value::String(id.clone())).unwrap();
        assert_eq!(role.id(), id);
    }
    for id in object(&spec["controller"]["families"]).keys() {
        let f: ControllerFamily = serde_json::from_value(Value::String(id.clone())).unwrap();
        assert_eq!(f.id(), id);
    }
    for id in spec["controller"]["glyphSetting"].as_array().unwrap() {
        let s: GlyphSetting = serde_json::from_value(id.clone()).unwrap();
        assert_eq!(Value::String(s.id().into()), *id);
    }
    for kind in ProductKind::ALL {
        assert_eq!(
            serde_json::to_value(kind).unwrap(),
            Value::String(kind.id().into())
        );
    }
    for (id, action) in object(&spec["controller"]["buttons"]) {
        let button: ControllerButton = serde_json::from_value(Value::String(id.clone())).unwrap();
        assert_eq!(serde_json::to_value(button.action()).unwrap(), *action);
    }
}
