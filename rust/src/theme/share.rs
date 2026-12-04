use std::collections::BTreeMap;

use miniz_oxide::deflate::compress_to_vec_zlib;
use miniz_oxide::inflate::{TINFLStatus, decompress_to_vec_zlib_with_limit};
use serde_json::{Map, Value, from_str};

use super::rules::{ShareRules, rules};
use super::{
    Color, FONT_SLOTS, FontSlot, FontSlotName, SeedColor, ThemeError, ThemeFile, validate_theme,
};

const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";

fn code_error(message: String) -> ThemeError {
    ThemeError::ShareCode(message)
}

fn encode_base64url(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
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

fn decode_base64url(text: &str) -> Option<Vec<u8>> {
    let mut out = Vec::with_capacity(text.len() * 3 / 4);
    let mut buffer = 0u32;
    let mut bits = 0;
    for b in text.bytes() {
        let value = ALPHABET.iter().position(|a| *a == b)? as u32;
        buffer = (buffer << 6) | value;
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push((buffer >> bits) as u8);
            buffer &= (1 << bits) - 1;
        }
    }
    Some(out)
}

fn trim(code: &str) -> &str {
    code.trim_matches(|c: char| c.is_whitespace() || c == '\u{FEFF}')
}

fn too_long(length: usize, limit: usize) -> ThemeError {
    code_error(format!(
        "The code is {length} characters long. The limit is {limit}."
    ))
}

fn unpack(code: &str, rule: &ShareRules) -> Result<Value, ThemeError> {
    let trimmed = trim(code);
    let Some(body) = trimmed.strip_prefix(rule.prefix.as_str()) else {
        return Err(code_error(format!(
            "The code must start with \"{}\".",
            rule.prefix
        )));
    };
    let length = trimmed.encode_utf16().count();
    if length > rule.max_length {
        return Err(too_long(length, rule.max_length));
    }
    let bytes = decode_base64url(body)
        .ok_or_else(|| code_error("The code is not valid base64url.".into()))?;
    let json = decompress_to_vec_zlib_with_limit(&bytes, rule.max_json_bytes).map_err(|err| {
        if err.status == TINFLStatus::HasMoreOutput {
            code_error(format!(
                "The theme in the code is too large. The limit is {} bytes.",
                rule.max_json_bytes
            ))
        } else {
            code_error("The code is not valid deflate data.".into())
        }
    })?;
    from_str(&String::from_utf8_lossy(&json))
        .map_err(|_| code_error("The code does not hold valid JSON.".into()))
}

fn without_font_files(mut theme: Value) -> Value {
    if let Some(fonts) = theme.get_mut("fonts").and_then(Value::as_object_mut) {
        for font in fonts.values_mut() {
            if let Some(slot) = font.as_object_mut() {
                slot.remove("files");
            }
        }
    }
    theme
}

pub(super) fn encode(theme: &ThemeFile) -> Result<String, ThemeError> {
    theme.validate()?;
    let rule = &rules().share;
    let json = without_font_files(theme.to_value()).to_string();
    if json.len() > rule.max_json_bytes {
        return Err(code_error(format!(
            "The theme is too large to share. The limit is {} bytes.",
            rule.max_json_bytes
        )));
    }
    let code = format!(
        "{}{}",
        rule.prefix,
        encode_base64url(&compress_to_vec_zlib(json.as_bytes(), 9))
    );
    if code.len() > rule.max_length {
        return Err(too_long(code.len(), rule.max_length));
    }
    Ok(code)
}

pub(super) fn decode(code: &str) -> Result<ThemeFile, ThemeError> {
    let theme = without_font_files(unpack(code, &rules().share)?);
    ThemeFile::from_value(&theme)
}

fn is_control(c: char) -> bool {
    let code = c as u32;
    code <= 0x1F || (0x7F..=0x9F).contains(&code)
}

fn cut(text: &str, max_length: usize) -> String {
    let units: Vec<u16> = text.trim().encode_utf16().take(max_length).collect();
    String::from_utf16_lossy(&units).trim().to_owned()
}

fn clean_name(raw: &str) -> String {
    let rule = &rules().oc1;
    let kept: String = raw
        .chars()
        .filter(|c| !rule.name_remove.contains(c) && !(rule.name_remove_control && is_control(*c)))
        .collect();
    let name = cut(&kept, rule.name_max_length);
    if name.is_empty() {
        rule.name_default.clone()
    } else {
        name
    }
}

fn oc1_fonts(raw: Option<&Value>) -> BTreeMap<FontSlotName, FontSlot> {
    let rule = &rules().oc1;
    let Some(raw) = raw.and_then(Value::as_object) else {
        return BTreeMap::new();
    };
    FONT_SLOTS
        .into_iter()
        .filter_map(|slot| {
            let entry = raw.get(slot.name())?.as_object()?;
            let kept: String = entry
                .get("family")?
                .as_str()?
                .chars()
                .filter(|c| !is_control(*c))
                .collect();
            let family = cut(&kept, rule.font_family_max_length);
            if family.is_empty() {
                return None;
            }
            let size_adjust = entry
                .get("size-adjust")
                .and_then(Value::as_f64)
                .filter(|s| s.is_finite())
                .map(|s| {
                    s.min(rule.font_size_adjust_max)
                        .max(rule.font_size_adjust_min)
                });
            Some((
                slot,
                FontSlot {
                    family,
                    size_adjust,
                    ..FontSlot::default()
                },
            ))
        })
        .collect()
}

fn is_argb(text: &str) -> bool {
    text.strip_prefix('#')
        .is_some_and(|d| d.len() == 8 && d.bytes().all(|b| b.is_ascii_hexdigit()))
}

pub(super) fn import_oc1(code: &str, id: &str) -> Result<ThemeFile, ThemeError> {
    let rule = &rules().oc1;
    let root = unpack(code, &rule.code)?;
    let Some(root) = root.as_object() else {
        return Err(code_error("The OC1 code does not hold an object.".into()));
    };
    if root.get("v").and_then(Value::as_f64).map(f64::trunc) != Some(rule.version) {
        return Err(code_error(format!(
            "Only OC1 version {} can be imported.",
            rule.version
        )));
    }
    let base = root
        .get("base")
        .and_then(Value::as_str)
        .map(str::to_lowercase);
    let Some(style) = base.as_ref().and_then(|b| rule.styles.get(b)).copied() else {
        let names: Vec<&str> = rule.styles.keys().map(String::as_str).collect();
        return Err(code_error(format!(
            "The OC1 base {} is not one of {}.",
            root.get("base")
                .map_or("undefined".into(), Value::to_string),
            names.join(", ")
        )));
    };
    let Some(light) = root.get("light").and_then(Value::as_bool) else {
        return Err(code_error(
            "The OC1 light flag must be true or false.".into(),
        ));
    };
    let Some(colors) = root.get("c").and_then(Value::as_object) else {
        return Err(code_error("The OC1 colors (c) are missing.".into()));
    };

    let mut seeds = BTreeMap::new();
    for (key, target) in &rule.colors {
        let raw = match colors.get(key) {
            None | Some(Value::Null) => {
                if target.required {
                    return Err(code_error(format!("The OC1 color {key} is missing.")));
                }
                continue;
            }
            Some(raw) => raw,
        };
        let Some(raw) = raw.as_str().filter(|r| is_argb(r)) else {
            return Err(code_error(format!(
                "The OC1 color {key} must be #AARRGGBB."
            )));
        };
        let alpha = if target.opaque { "FF" } else { &raw[1..3] };
        let color = Color::from_hex(&format!("#{}{alpha}", &raw[3..]))
            .ok_or_else(|| code_error(format!("The OC1 color {key} must be #AARRGGBB.")))?;
        seeds.insert(target.seed.clone(), SeedColor::from(color));
    }

    let corners = match root.get("corners").and_then(Value::as_str) {
        Some(raw) => {
            let value = raw.to_lowercase();
            if !rule.corners.contains_key(&value) {
                let names: Vec<&str> = rule.corners.keys().map(String::as_str).collect();
                return Err(code_error(format!(
                    "The OC1 corners \"{raw}\" are not one of {}.",
                    names.join(", ")
                )));
            }
            value
        }
        None => rule.default_corners.clone(),
    };

    let glass = rule.glass_styles.contains(&style).then(|| {
        let raw = root
            .get("glass")
            .and_then(Value::as_f64)
            .map_or(rule.glass_default, f64::trunc);
        raw.min(rule.glass_max).max(rule.glass_min)
    });

    let native = base.as_deref().and_then(|b| rule.font_native.get(b));
    let font = root
        .get("font")
        .and_then(Value::as_str)
        .map(str::to_lowercase)
        .filter(|f| rule.font_families.contains_key(f))
        .or_else(|| native.cloned());
    let picked = oc1_fonts(root.get("fonts"));
    let mut fonts: BTreeMap<FontSlotName, FontSlot> = rule
        .font_keep_slots
        .iter()
        .filter_map(|slot| Some((*slot, picked.get(slot)?.clone())))
        .collect();
    let legacy = font
        .as_ref()
        .filter(|f| Some(*f) != native)
        .and_then(|f| rule.font_families.get(f))
        .map(|family| FontSlot {
            family: family.clone(),
            ..FontSlot::default()
        });
    let text = font
        .as_ref()
        .and_then(|f| rule.font_text_slots.get(f))
        .and_then(|slot| picked.get(slot).cloned())
        .or(legacy);
    if let (Some(text), Some(slot)) = (text, rule.font_slots.get(&style)) {
        fonts.insert(*slot, text);
    }

    let theme = ThemeFile {
        schema: None,
        id: id.to_owned(),
        name: clean_name(root.get("name").and_then(Value::as_str).unwrap_or_default()),
        author: None,
        style,
        mode: if light { rule.light } else { rule.dark },
        seeds,
        tokens: BTreeMap::new(),
        high_contrast: BTreeMap::new(),
        radius_scale: rule.corners.get(&corners).copied(),
        glass,
        fonts,
        apps: Map::new(),
    };
    let problems = validate_theme(&theme.to_value());
    if problems.is_empty() {
        Ok(theme)
    } else {
        Err(ThemeError::Invalid(problems))
    }
}
