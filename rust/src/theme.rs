mod math;
mod rules;
#[cfg(feature = "share-codes")]
mod share;

use std::collections::BTreeMap;
use std::error::Error;
use std::fmt;

use serde::de::Error as DeError;
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use serde_json::{Map, Value, from_str};

use crate::{Color, Scheme, themes};
use math::Rgba;
use rules::{Env, rules, scheme_index, token_colors};

pub const THEME_TOKENS: [&str; 42] = [
    "bg.well",
    "bg.page",
    "bg.chrome",
    "bg.surface",
    "bg.control",
    "bg.overlay",
    "text.primary",
    "text.secondary",
    "text.link",
    "text.disabled",
    "border.subtle",
    "border.control",
    "border.selected",
    "accent.solid",
    "accent.on-solid",
    "accent.ring",
    "status.danger.solid",
    "status.danger.on-solid",
    "status.danger.text",
    "status.danger.subtle",
    "status.danger.border",
    "status.success.solid",
    "status.success.on-solid",
    "status.success.text",
    "status.success.subtle",
    "status.success.border",
    "status.warning.solid",
    "status.warning.on-solid",
    "status.warning.text",
    "status.warning.subtle",
    "status.warning.border",
    "status.info.solid",
    "status.info.on-solid",
    "status.info.text",
    "status.info.subtle",
    "status.info.border",
    "state.hover",
    "state.pressed",
    "state.fill-hover",
    "state.fill-pressed",
    "scrim",
    "shadow.color",
];

const BACKGROUNDS: [&str; 6] = [
    "bg.well",
    "bg.page",
    "bg.chrome",
    "bg.surface",
    "bg.control",
    "bg.overlay",
];
const STATUSES: [&str; 4] = ["danger", "success", "warning", "info"];
const FONT_SLOTS: [FontSlotName; 4] = [
    FontSlotName::Sans,
    FontSlotName::Display,
    FontSlotName::Mono,
    FontSlotName::Pixel,
];
const SCHEMES: [Scheme; 2] = [Scheme::Dark, Scheme::Light];

fn token_index(name: &str) -> Option<usize> {
    THEME_TOKENS.iter().position(|t| *t == name)
}

fn is_color(text: &str) -> bool {
    text.strip_prefix('#').is_some_and(|digits| {
        matches!(digits.len(), 6 | 8) && digits.bytes().all(|b| b.is_ascii_hexdigit())
    })
}

fn scheme_name(mode: Scheme) -> &'static str {
    match mode {
        Scheme::Dark => "dark",
        Scheme::Light => "light",
    }
}

fn scheme_from_name(name: &str) -> Option<Scheme> {
    SCHEMES.into_iter().find(|s| scheme_name(*s) == name)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum ThemeStyle {
    Polyfrost,
    Polyglass,
    Pixel,
}

impl ThemeStyle {
    pub const ALL: [ThemeStyle; 3] = [Self::Polyfrost, Self::Polyglass, Self::Pixel];

    pub const fn name(self) -> &'static str {
        match self {
            Self::Polyfrost => "polyfrost",
            Self::Polyglass => "polyglass",
            Self::Pixel => "pixel",
        }
    }

    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|s| s.name() == name)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum FontSlotName {
    Sans,
    Display,
    Mono,
    Pixel,
}

impl FontSlotName {
    pub const fn name(self) -> &'static str {
        match self {
            Self::Sans => "sans",
            Self::Display => "display",
            Self::Mono => "mono",
            Self::Pixel => "pixel",
        }
    }

    pub fn from_name(name: &str) -> Option<Self> {
        FONT_SLOTS.into_iter().find(|s| s.name() == name)
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct FontSlot {
    pub family: String,
    pub files: Vec<String>,
    pub fallback: Vec<String>,
    pub size_adjust: Option<f64>,
    pub pixel_size: Option<f64>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct SeedColor {
    color: Color,
    has_alpha: bool,
}

impl SeedColor {
    pub const fn rgb(color: Color) -> Self {
        Self {
            color: color.with_alpha(255),
            has_alpha: false,
        }
    }

    pub const fn rgba(color: Color) -> Self {
        Self {
            color,
            has_alpha: true,
        }
    }

    pub const fn color(self) -> Color {
        self.color
    }

    pub const fn has_alpha(self) -> bool {
        self.has_alpha
    }

    pub fn from_hex(value: &str) -> Option<Self> {
        if !is_color(value) {
            return None;
        }
        let color = Color::from_hex(value)?;
        Some(if value.len() == 9 {
            Self::rgba(color)
        } else {
            Self::rgb(color)
        })
    }

    pub fn to_hex(self) -> String {
        let c = self.color;
        if self.has_alpha {
            format!("#{:02X}{:02X}{:02X}{:02X}", c.r, c.g, c.b, c.a)
        } else {
            c.to_hex()
        }
    }
}

impl From<Color> for SeedColor {
    fn from(color: Color) -> Self {
        if color.a == 255 {
            Self::rgb(color)
        } else {
            Self::rgba(color)
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct ThemeFile {
    pub schema: Option<String>,
    pub id: String,
    pub name: String,
    pub author: Option<String>,
    pub style: ThemeStyle,
    pub mode: Scheme,
    pub seeds: BTreeMap<String, SeedColor>,
    pub tokens: BTreeMap<String, Color>,
    pub high_contrast: BTreeMap<String, Color>,
    pub radius_scale: Option<f64>,
    pub glass: Option<f64>,
    pub fonts: BTreeMap<FontSlotName, FontSlot>,
    pub apps: Map<String, Value>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum ThemeError {
    Json(String),
    Invalid(Vec<String>),
    ShareCode(String),
}

impl fmt::Display for ThemeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Json(message) => write!(f, "The theme is not valid JSON: {message}"),
            Self::Invalid(problems) => {
                write!(f, "The theme is invalid:")?;
                for problem in problems {
                    write!(f, "\n  {problem}")?;
                }
                Ok(())
            }
            Self::ShareCode(message) => f.write_str(message),
        }
    }
}

impl Error for ThemeError {}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ThemeColors {
    values: [Color; 42],
}

impl ThemeColors {
    pub fn get(&self, token: &str) -> Option<Color> {
        token_index(token).map(|i| self.values[i])
    }

    pub fn iter(&self) -> impl Iterator<Item = (&'static str, Color)> + '_ {
        THEME_TOKENS
            .iter()
            .copied()
            .zip(self.values.iter().copied())
    }

    fn at(&self, token: &str) -> Color {
        self.get(token).unwrap_or(Color::TRANSPARENT)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct ContrastCheck {
    pub fg: String,
    pub bg: String,
    pub ratio: f64,
    pub minimum: f64,
}

impl ContrastCheck {
    pub fn passes(&self) -> bool {
        self.ratio + 1e-9 >= self.minimum
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct ResolvedTheme {
    pub id: String,
    pub name: String,
    pub style: ThemeStyle,
    pub mode: Scheme,
    pub high_contrast: bool,
    pub colors: ThemeColors,
    pub radius_scale: f64,
    pub glass: Option<f64>,
    pub ring_width: f64,
    pub translucent: bool,
    pub fonts: BTreeMap<FontSlotName, FontSlot>,
}

impl ResolvedTheme {
    fn pairs(&self) -> Vec<(String, String, f64)> {
        let text = if self.high_contrast { 7.0 } else { 4.5 };
        let mut list = Vec::new();
        let mut push =
            |fg: &str, bg: &str, minimum: f64| list.push((fg.into(), bg.into(), minimum));
        for bg in BACKGROUNDS {
            push("text.primary", bg, 7.0);
            push("text.secondary", bg, text);
            push("text.link", bg, text);
            push("border.control", bg, 3.0);
            for s in STATUSES {
                push(&format!("status.{s}.text"), bg, text);
            }
        }
        for s in STATUSES {
            push(
                &format!("status.{s}.text"),
                &format!("status.{s}.subtle"),
                text,
            );
            push(
                &format!("status.{s}.on-solid"),
                &format!("status.{s}.solid"),
                text,
            );
            push(
                &format!("status.{s}.on-solid"),
                &format!("status.{s}.solid+fill-hover"),
                4.5,
            );
            push(
                &format!("status.{s}.on-solid"),
                &format!("status.{s}.solid+fill-pressed"),
                4.5,
            );
        }
        push("accent.on-solid", "accent.solid", text);
        push("accent.on-solid", "accent.solid+fill-hover", 4.5);
        push("accent.on-solid", "accent.solid+fill-pressed", 4.5);
        push("accent.ring", "bg.page", 3.0);
        if self.high_contrast {
            push("border.subtle", "bg.surface", 3.0);
            push("border.subtle", "bg.control", 3.0);
            push("accent.ring", "bg.surface", 3.0);
        }
        list
    }

    fn backdrops(&self) -> Vec<BTreeMap<&'static str, Color>> {
        let colors = &self.colors;
        if !self.translucent {
            return vec![
                BACKGROUNDS
                    .iter()
                    .map(|k| (*k, math::to_hex(math::parse(colors.at(k)))))
                    .collect(),
            ];
        }
        let [window, sidebar, popup] = rules().glass_floors[scheme_index(self.mode)];
        let floor = |key: &str, minimum: f64| {
            let c = math::parse(colors.at(key));
            Rgba {
                a: c.a.max(minimum),
                ..c
            }
        };
        [Color::BLACK, Color::WHITE]
            .into_iter()
            .map(|world| {
                let back = math::parse(world);
                let page = math::composite(floor("bg.page", window), back);
                let on =
                    |key: &str| math::to_hex(math::composite(math::parse(colors.at(key)), page));
                BTreeMap::from([
                    (
                        "bg.well",
                        math::to_hex(math::composite(floor("bg.well", window), back)),
                    ),
                    ("bg.page", math::to_hex(page)),
                    (
                        "bg.chrome",
                        math::to_hex(math::composite(floor("bg.chrome", sidebar), page)),
                    ),
                    ("bg.surface", on("bg.surface")),
                    ("bg.control", on("bg.control")),
                    (
                        "bg.overlay",
                        math::to_hex(math::composite(floor("bg.overlay", popup), back)),
                    ),
                ])
            })
            .collect()
    }

    fn backgrounds(&self, key: &str, surfaces: &BTreeMap<&'static str, Color>) -> Vec<Color> {
        if let Some(color) = surfaces.get(key) {
            return vec![*color];
        }
        let (base, overlay) = match key.split_once('+') {
            Some((base, overlay)) => (base, Some(overlay)),
            None => (key, None),
        };
        let color = math::parse(self.colors.at(base));
        let unders: &[&str] = if key.ends_with(".subtle") {
            &["bg.surface"]
        } else {
            &BACKGROUNDS
        };
        let fills: Vec<Rgba> = if color.a < 1.0 {
            unders
                .iter()
                .map(|k| math::composite(color, math::parse(surfaces[k])))
                .collect()
        } else {
            vec![color]
        };
        let state = overlay.map(|o| math::parse(self.colors.at(&format!("state.{o}"))));
        fills
            .into_iter()
            .map(|fill| math::to_hex(state.map_or(fill, |s| math::composite(s, fill))))
            .collect()
    }

    pub fn contrast_report(&self) -> Vec<ContrastCheck> {
        let worlds = self.backdrops();
        self.pairs()
            .into_iter()
            .map(|(fg, bg, minimum)| {
                let ratio = worlds
                    .iter()
                    .flat_map(|surfaces| self.backgrounds(&bg, surfaces))
                    .map(|back| math::contrast(math::parse(self.colors.at(&fg)), math::parse(back)))
                    .fold(f64::INFINITY, f64::min);
                ContrastCheck {
                    fg,
                    bg,
                    ratio,
                    minimum,
                }
            })
            .collect()
    }

    pub fn failing_contrast(&self) -> Vec<ContrastCheck> {
        self.contrast_report()
            .into_iter()
            .filter(|c| !c.passes())
            .collect()
    }
}

fn json(value: &Value) -> String {
    value.to_string()
}

fn type_name(value: &Value) -> &'static str {
    match value {
        Value::Null => "null",
        Value::Bool(_) => "boolean",
        Value::Number(_) => "number",
        Value::String(_) => "string",
        Value::Array(_) => "array",
        Value::Object(_) => "object",
    }
}

fn display_number(value: f64) -> String {
    format!("{value}")
}

struct Validator {
    problems: Vec<String>,
}

impl Validator {
    fn at(path: &[String]) -> String {
        if path.is_empty() {
            "(root)".into()
        } else {
            path.join(".")
        }
    }

    fn push(&mut self, path: &[String], message: String) {
        let at = Self::at(path);
        self.problems.push(format!("{at}: {message}"));
    }

    fn typed(&mut self, value: &Value, wanted: &str, path: &[String]) -> bool {
        let ok = match wanted {
            "number" => value.as_f64().is_some_and(f64::is_finite),
            other => type_name(value) == other,
        };
        if !ok {
            let article = if matches!(wanted, "object" | "array") {
                "an"
            } else {
                "a"
            };
            self.push(
                path,
                format!("must be {article} {wanted}, not {}.", type_name(value)),
            );
        }
        ok
    }

    fn one_of(&mut self, value: &Value, options: &[&str], path: &[String]) {
        if !value.as_str().is_some_and(|v| options.contains(&v)) {
            let listed: Vec<String> = options.iter().map(|o| json(&Value::from(*o))).collect();
            self.push(
                path,
                format!("{} is not one of {}.", json(value), listed.join(", ")),
            );
        }
    }

    fn min_length(&mut self, value: &str, path: &[String]) {
        if value.chars().count() < 1 {
            self.push(path, "must have at least 1 character.".into());
        }
    }

    fn range(&mut self, value: &Value, min: f64, max: f64, path: &[String]) {
        if !self.typed(value, "number", path) {
            return;
        }
        let v = value.as_f64().unwrap_or_default();
        if v < min {
            self.push(
                path,
                format!(
                    "{} is below the minimum of {}.",
                    display_number(v),
                    display_number(min)
                ),
            );
        }
        if v > max {
            self.push(
                path,
                format!(
                    "{} is above the maximum of {}.",
                    display_number(v),
                    display_number(max)
                ),
            );
        }
    }

    fn color(&mut self, value: &Value, path: &[String]) {
        if !self.typed(value, "string", path) {
            return;
        }
        if !value.as_str().is_some_and(is_color) {
            self.push(
                path,
                format!(
                    "{} must match ^#(?:[0-9A-Fa-f]{{6}}|[0-9A-Fa-f]{{8}})$.",
                    json(value)
                ),
            );
        }
    }

    fn object<'a>(&mut self, value: &'a Value, path: &[String]) -> Option<&'a Map<String, Value>> {
        if self.typed(value, "object", path) {
            value.as_object()
        } else {
            None
        }
    }

    fn strings(&mut self, value: &Value, path: &[String]) {
        if !self.typed(value, "array", path) {
            return;
        }
        for (i, item) in value.as_array().into_iter().flatten().enumerate() {
            let here = child(path, &i.to_string());
            if self.typed(item, "string", &here) {
                self.min_length(item.as_str().unwrap_or_default(), &here);
            }
        }
    }

    fn tokens(&mut self, value: &Value, path: &[String]) {
        let Some(map) = self.object(value, path) else {
            return;
        };
        for (key, item) in map {
            if token_index(key).is_none() {
                self.push(path, format!("\"{key}\" is not an allowed name."));
                continue;
            }
            self.color(item, &child(path, key));
        }
    }

    fn font(&mut self, value: &Value, path: &[String]) {
        let Some(map) = self.object(value, path) else {
            return;
        };
        if !map.contains_key("family") {
            self.push(&child(path, "family"), "is required.".into());
        }
        for (key, item) in map {
            let here = child(path, key);
            match key.as_str() {
                "family" => {
                    if self.typed(item, "string", &here) {
                        self.min_length(item.as_str().unwrap_or_default(), &here);
                    }
                }
                "files" | "fallback" => self.strings(item, &here),
                "size-adjust" => self.range(item, 0.75, 1.25, &here),
                "pixel-size" => {
                    if self.typed(item, "number", &here) {
                        let v = item.as_f64().unwrap_or_default();
                        if v <= 0.0 {
                            self.push(&here, format!("{} must be above 0.", display_number(v)));
                        }
                    }
                }
                _ => self.push(path, format!("\"{key}\" is not allowed.")),
            }
        }
    }

    fn theme(&mut self, value: &Value) {
        let root: Vec<String> = Vec::new();
        let Some(map) = self.object(value, &root) else {
            return;
        };
        for key in ["format", "id", "name", "style", "mode"] {
            if !map.contains_key(key) {
                self.push(&child(&root, key), "is required.".into());
            }
        }
        let rules = rules();
        for (key, item) in map {
            let here = child(&root, key);
            match key.as_str() {
                "$schema" | "author" => {
                    self.typed(item, "string", &here);
                }
                "format" => {
                    if item.as_f64() != Some(1.0) {
                        self.push(&here, "must be 1.".into());
                    }
                }
                "id" => self.id(item, &here),
                "name" => {
                    if self.typed(item, "string", &here) {
                        self.min_length(item.as_str().unwrap_or_default(), &here);
                    }
                }
                "style" => {
                    let names: Vec<&str> = rules.styles().map(ThemeStyle::name).collect();
                    self.one_of(item, &names, &here);
                }
                "mode" => self.one_of(item, &SCHEMES.map(scheme_name), &here),
                "seeds" => {
                    if let Some(seeds) = self.object(item, &here) {
                        for (seed, color) in seeds {
                            if rules.seeds.contains_key(seed) {
                                self.color(color, &child(&here, seed));
                            } else {
                                self.push(&here, format!("\"{seed}\" is not allowed."));
                            }
                        }
                    }
                }
                "tokens" | "high-contrast" => self.tokens(item, &here),
                "shape" => {
                    if let Some(shape) = self.object(item, &here) {
                        for (name, scale) in shape {
                            if name == "radius-scale" {
                                self.range(scale, 0.0, 1.5, &child(&here, name));
                            } else {
                                self.push(&here, format!("\"{name}\" is not allowed."));
                            }
                        }
                    }
                }
                "glass" => self.range(item, 0.0, 100.0, &here),
                "fonts" => {
                    if let Some(fonts) = self.object(item, &here) {
                        for (slot, font) in fonts {
                            if FontSlotName::from_name(slot).is_some() {
                                self.font(font, &child(&here, slot));
                            } else {
                                self.push(&here, format!("\"{slot}\" is not allowed."));
                            }
                        }
                    }
                }
                "apps" => {
                    if let Some(apps) = self.object(item, &here) {
                        for (app, settings) in apps {
                            self.typed(settings, "object", &child(&here, app));
                        }
                    }
                }
                _ => self.push(&root, format!("\"{key}\" is not allowed.")),
            }
        }
    }

    fn id(&mut self, value: &Value, path: &[String]) {
        if !self.typed(value, "string", path) {
            return;
        }
        let id = value.as_str().unwrap_or_default();
        if id.is_empty()
            || !id
                .bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
        {
            self.push(path, format!("{} must match ^[a-z0-9-]+$.", json(value)));
        }
        if themes::ALL.iter().any(|t| t.id == id) {
            self.push(path, format!("{} is not allowed.", json(value)));
        }
    }
}

fn child(path: &[String], key: &str) -> Vec<String> {
    let mut next = path.to_vec();
    next.push(key.into());
    next
}

pub fn validate_theme(value: &Value) -> Vec<String> {
    let mut validator = Validator {
        problems: Vec::new(),
    };
    validator.theme(value);
    validator.problems
}

fn number_value(value: f64) -> Value {
    if value.fract() == 0.0 && value.abs() < 9_007_199_254_740_992.0 {
        Value::from(value as i64)
    } else {
        Value::from(value)
    }
}

fn color_map(value: Option<&Value>) -> BTreeMap<String, Color> {
    value
        .and_then(Value::as_object)
        .into_iter()
        .flatten()
        .filter_map(|(k, v)| Some((k.clone(), Color::from_hex(v.as_str()?)?)))
        .collect()
}

fn color_object(map: &BTreeMap<String, Color>) -> Value {
    Value::Object(
        map.iter()
            .map(|(k, c)| (k.clone(), Value::from(c.to_hex())))
            .collect(),
    )
}

fn string_list(value: Option<&Value>) -> Vec<String> {
    value
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|v| v.as_str().map(str::to_owned))
        .collect()
}

impl FontSlot {
    fn from_value(value: &Value) -> Self {
        Self {
            family: value["family"].as_str().unwrap_or_default().to_owned(),
            files: string_list(value.get("files")),
            fallback: string_list(value.get("fallback")),
            size_adjust: value.get("size-adjust").and_then(Value::as_f64),
            pixel_size: value.get("pixel-size").and_then(Value::as_f64),
        }
    }

    fn to_value(&self) -> Value {
        let mut map = Map::new();
        map.insert("family".into(), Value::from(self.family.as_str()));
        if !self.files.is_empty() {
            map.insert("files".into(), Value::from(self.files.clone()));
        }
        if !self.fallback.is_empty() {
            map.insert("fallback".into(), Value::from(self.fallback.clone()));
        }
        if let Some(v) = self.size_adjust {
            map.insert("size-adjust".into(), number_value(v));
        }
        if let Some(v) = self.pixel_size {
            map.insert("pixel-size".into(), number_value(v));
        }
        Value::Object(map)
    }
}

impl ThemeFile {
    pub fn from_json(text: &str) -> Result<Self, ThemeError> {
        let value: Value = from_str(text).map_err(|err| ThemeError::Json(err.to_string()))?;
        Self::from_value(&value)
    }

    pub fn from_value(value: &Value) -> Result<Self, ThemeError> {
        let problems = validate_theme(value);
        if !problems.is_empty() {
            return Err(ThemeError::Invalid(problems));
        }
        let text = |key: &str| value[key].as_str().unwrap_or_default().to_owned();
        Ok(Self {
            schema: value
                .get("$schema")
                .and_then(Value::as_str)
                .map(str::to_owned),
            id: text("id"),
            name: text("name"),
            author: value
                .get("author")
                .and_then(Value::as_str)
                .map(str::to_owned),
            style: ThemeStyle::from_name(&text("style")).unwrap_or(ThemeStyle::Polyfrost),
            mode: scheme_from_name(&text("mode")).unwrap_or(Scheme::Dark),
            seeds: value
                .get("seeds")
                .and_then(Value::as_object)
                .into_iter()
                .flatten()
                .filter_map(|(k, v)| Some((k.clone(), SeedColor::from_hex(v.as_str()?)?)))
                .collect(),
            tokens: color_map(value.get("tokens")),
            high_contrast: color_map(value.get("high-contrast")),
            radius_scale: value
                .get("shape")
                .and_then(|s| s.get("radius-scale"))
                .and_then(Value::as_f64),
            glass: value.get("glass").and_then(Value::as_f64),
            fonts: value
                .get("fonts")
                .and_then(Value::as_object)
                .into_iter()
                .flatten()
                .filter_map(|(slot, font)| {
                    Some((FontSlotName::from_name(slot)?, FontSlot::from_value(font)))
                })
                .collect(),
            apps: value
                .get("apps")
                .and_then(Value::as_object)
                .cloned()
                .unwrap_or_default(),
        })
    }

    pub fn to_value(&self) -> Value {
        let mut map = Map::new();
        if let Some(schema) = &self.schema {
            map.insert("$schema".into(), Value::from(schema.as_str()));
        }
        map.insert("format".into(), Value::from(1));
        map.insert("id".into(), Value::from(self.id.as_str()));
        map.insert("name".into(), Value::from(self.name.as_str()));
        if let Some(author) = &self.author {
            map.insert("author".into(), Value::from(author.as_str()));
        }
        map.insert("style".into(), Value::from(self.style.name()));
        map.insert("mode".into(), Value::from(scheme_name(self.mode)));
        if !self.seeds.is_empty() {
            map.insert(
                "seeds".into(),
                Value::Object(
                    self.seeds
                        .iter()
                        .map(|(k, c)| (k.clone(), Value::from(c.to_hex())))
                        .collect(),
                ),
            );
        }
        if !self.tokens.is_empty() {
            map.insert("tokens".into(), color_object(&self.tokens));
        }
        if !self.high_contrast.is_empty() {
            map.insert("high-contrast".into(), color_object(&self.high_contrast));
        }
        if let Some(scale) = self.radius_scale {
            let mut shape = Map::new();
            shape.insert("radius-scale".into(), number_value(scale));
            map.insert("shape".into(), Value::Object(shape));
        }
        if let Some(glass) = self.glass {
            map.insert("glass".into(), number_value(glass));
        }
        if !self.fonts.is_empty() {
            map.insert(
                "fonts".into(),
                Value::Object(
                    self.fonts
                        .iter()
                        .map(|(slot, font)| (slot.name().to_owned(), font.to_value()))
                        .collect(),
                ),
            );
        }
        if !self.apps.is_empty() {
            map.insert("apps".into(), Value::Object(self.apps.clone()));
        }
        Value::Object(map)
    }

    pub fn to_json(&self) -> String {
        self.to_value().to_string()
    }

    pub fn validate(&self) -> Result<(), ThemeError> {
        let problems = validate_theme(&self.to_value());
        if problems.is_empty() {
            Ok(())
        } else {
            Err(ThemeError::Invalid(problems))
        }
    }

    pub fn resolve(&self, high_contrast: bool) -> Result<ResolvedTheme, ThemeError> {
        self.validate()?;
        let rules = rules();
        let base = rules.base(self.style, self.mode);
        let base_colors = token_colors(&base.colors);
        let glass_style = rules.glass.styles.contains(&self.style);
        let mut env = Env {
            seeds: &self.seeds,
            base: base_colors,
            tokens: base_colors,
            mode: self.mode,
            style: self.style,
            color: &rules.color,
            rgb_seeds: if glass_style {
                rules
                    .glass
                    .base_alpha
                    .iter()
                    .map(|(seed, _)| seed.as_str())
                    .collect()
            } else {
                Vec::new()
            },
        };
        env.apply_rules(rules);
        let set = |tokens: &mut [Color; 42], map: &BTreeMap<String, Color>| {
            for (key, color) in map {
                if let Some(i) = token_index(key) {
                    tokens[i] = *color;
                }
            }
        };
        if glass_style {
            for (seed, keys) in &rules.glass.base_alpha {
                let Some(seed) = self.seeds.get(seed) else {
                    continue;
                };
                for key in keys {
                    let alpha = if seed.has_alpha() {
                        seed.color().a
                    } else {
                        base_colors[*key].a
                    };
                    env.tokens[*key] = env.tokens[*key].with_alpha(alpha);
                }
            }
        }
        set(&mut env.tokens, &self.tokens);

        let mut glass = if self.style == ThemeStyle::Polyglass {
            self.glass
        } else {
            Some(0.0)
        };
        if glass_style {
            let amount = if high_contrast {
                rules.hc_glass
            } else {
                self.glass.unwrap_or(rules.glass.reference)
            };
            for key in &rules.glass.tokens {
                env.tokens[*key] = math::glassed(env.tokens[*key], amount, rules.glass.reference);
            }
        }
        let mut ring_width = f64::from(base.ring_width);
        if high_contrast {
            env.apply_high_contrast(rules);
            set(&mut env.tokens, &self.high_contrast);
            ring_width = rules.hc_ring_width;
            glass = Some(rules.hc_glass);
        }

        Ok(ResolvedTheme {
            id: self.id.clone(),
            name: self.name.clone(),
            style: self.style,
            mode: self.mode,
            high_contrast,
            colors: ThemeColors { values: env.tokens },
            radius_scale: self.radius_scale.unwrap_or(f64::from(base.radius_scale)),
            glass,
            ring_width,
            translucent: self.style == ThemeStyle::Polyglass && glass != Some(0.0),
            fonts: self.fonts.clone(),
        })
    }

    #[cfg(feature = "share-codes")]
    pub fn to_share_code(&self) -> Result<String, ThemeError> {
        share::encode(self)
    }

    #[cfg(feature = "share-codes")]
    pub fn from_share_code(code: &str) -> Result<Self, ThemeError> {
        share::decode(code)
    }

    #[cfg(feature = "share-codes")]
    pub fn from_oc1(code: &str, id: &str) -> Result<Self, ThemeError> {
        share::import_oc1(code, id)
    }
}

impl Serialize for ThemeFile {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        self.to_value().serialize(serializer)
    }
}

impl<'de> Deserialize<'de> for ThemeFile {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(deserializer)?;
        Self::from_value(&value).map_err(DeError::custom)
    }
}
