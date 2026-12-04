use std::collections::BTreeMap;
use std::sync::OnceLock;

use serde_json::{Map, Value, from_str};

#[cfg(feature = "share-codes")]
use super::FontSlotName;
use super::math::{self, ColorRules};
use super::{SeedColor, ThemeStyle, is_color, token_index};
use crate::{Color, Colors, Scheme, Theme, themes};

const RULES: &str = include_str!("../../../spec/theme-rules.json");
const TOKEN_FILES: [&str; 2] = [
    include_str!("../../../tokens/foundation.tokens.json"),
    include_str!("../../../tokens/styles/polyglass.tokens.json"),
];

#[derive(Debug)]
pub(super) enum Expr {
    Literal(Color),
    Seed(String, usize),
    Token(usize),
    Base(usize),
    Mode(Box<Expr>, Box<Expr>),
    Mix(Box<Expr>, Box<Expr>, f64),
    Alpha(Box<Expr>, Num),
    BlackOrWhite(Vec<Expr>),
    Readable(Box<Expr>, Vec<Expr>, f64, Box<Expr>),
    Flatten(Box<Expr>, Box<Expr>),
    FillForLabel(Box<Expr>, Option<Box<Expr>>, Vec<Expr>, f64, Box<Expr>),
}

#[derive(Debug)]
pub(super) enum Num {
    Value(f64),
    AlphaOf(Box<Expr>),
}

#[derive(Debug)]
pub(super) enum Condition {
    HasSeed(String),
    AnySeed(Vec<String>, Vec<String>),
    Below(Expr, Expr, f64),
}

#[derive(Debug)]
pub(super) struct Step {
    styles: Option<Vec<ThemeStyle>>,
    condition: Option<Condition>,
    set: Vec<(usize, Expr)>,
}

#[cfg(feature = "share-codes")]
#[derive(Debug)]
pub(super) struct ShareRules {
    pub prefix: String,
    pub max_length: usize,
    pub max_json_bytes: usize,
}

#[cfg(feature = "share-codes")]
#[derive(Debug)]
pub(super) struct Oc1Color {
    pub seed: String,
    pub opaque: bool,
    pub required: bool,
}

#[cfg(feature = "share-codes")]
#[derive(Debug)]
pub(super) struct Oc1Rules {
    pub code: ShareRules,
    pub version: f64,
    pub styles: BTreeMap<String, ThemeStyle>,
    pub light: Scheme,
    pub dark: Scheme,
    pub colors: BTreeMap<String, Oc1Color>,
    pub corners: BTreeMap<String, f64>,
    pub default_corners: String,
    pub font_native: BTreeMap<String, String>,
    pub font_families: BTreeMap<String, String>,
    pub font_slots: BTreeMap<ThemeStyle, FontSlotName>,
    pub font_family_max_length: usize,
    pub font_size_adjust_min: f64,
    pub font_size_adjust_max: f64,
    pub font_text_slots: BTreeMap<String, FontSlotName>,
    pub font_keep_slots: Vec<FontSlotName>,
    pub glass_min: f64,
    pub glass_max: f64,
    pub glass_default: f64,
    pub glass_styles: Vec<ThemeStyle>,
    pub name_max_length: usize,
    pub name_default: String,
    pub name_remove: Vec<char>,
    pub name_remove_control: bool,
}

#[derive(Debug)]
pub(super) struct GlassRules {
    pub styles: Vec<ThemeStyle>,
    pub reference: f64,
    pub tokens: Vec<usize>,
    pub base_alpha: Vec<(String, Vec<usize>)>,
}

#[derive(Debug)]
pub(super) struct Rules {
    base: BTreeMap<ThemeStyle, [&'static Theme; 2]>,
    pub seeds: BTreeMap<String, usize>,
    rules: Vec<Step>,
    hc_accent: Vec<Step>,
    hc_derive: Vec<Step>,
    pub hc_ring_width: f64,
    pub hc_glass: f64,
    pub color: ColorRules,
    pub glass_floors: [[f64; 3]; 2],
    pub glass: GlassRules,
    #[cfg(feature = "share-codes")]
    pub share: ShareRules,
    #[cfg(feature = "share-codes")]
    pub oc1: Oc1Rules,
}

pub(super) fn rules() -> &'static Rules {
    static RULES_CELL: OnceLock<Rules> = OnceLock::new();
    RULES_CELL.get_or_init(|| {
        let value: Value = from_str(RULES).expect("theme-rules.json is valid JSON");
        parse_rules(&value).unwrap_or_else(|err| panic!("theme-rules.json: {err}"))
    })
}

pub(super) fn scheme_index(mode: Scheme) -> usize {
    match mode {
        Scheme::Dark => 0,
        Scheme::Light => 1,
    }
}

impl Rules {
    pub fn base(&self, style: ThemeStyle, mode: Scheme) -> &'static Theme {
        self.base[&style][scheme_index(mode)]
    }

    pub fn styles(&self) -> impl Iterator<Item = ThemeStyle> + '_ {
        self.base.keys().copied()
    }
}

pub(super) struct Env<'a> {
    pub seeds: &'a BTreeMap<String, SeedColor>,
    pub base: [Color; 42],
    pub tokens: [Color; 42],
    pub mode: Scheme,
    pub style: ThemeStyle,
    pub color: &'a ColorRules,
    pub rgb_seeds: Vec<&'a str>,
}

impl Env<'_> {
    fn number(&self, num: &Num) -> f64 {
        match num {
            Num::Value(v) => *v,
            Num::AlphaOf(expr) => math::parse(self.eval(expr)).a,
        }
    }

    fn all(&self, list: &[Expr]) -> Vec<Color> {
        list.iter().map(|e| self.eval(e)).collect()
    }

    fn eval(&self, expr: &Expr) -> Color {
        match expr {
            Expr::Literal(c) => *c,
            Expr::Seed(name, token) => {
                let color = self
                    .seeds
                    .get(name)
                    .map_or(self.base[*token], |seed| seed.color());
                if self.rgb_seeds.contains(&name.as_str()) {
                    color.with_alpha(255)
                } else {
                    color
                }
            }
            Expr::Token(i) => self.tokens[*i],
            Expr::Base(i) => self.base[*i],
            Expr::Mode(dark, light) => match self.mode {
                Scheme::Dark => self.eval(dark),
                Scheme::Light => self.eval(light),
            },
            Expr::Mix(from, to, amount) => {
                math::mix_oklch(self.eval(from), self.eval(to), *amount, self.color)
            }
            Expr::Alpha(color, amount) => math::with_alpha(self.eval(color), self.number(amount)),
            Expr::BlackOrWhite(on) => math::black_or_white(&self.all(on)),
            Expr::Readable(color, on, target, fallback) => {
                math::readable(self.eval(color), &self.all(on), *target, self.color)
                    .unwrap_or_else(|| self.eval(fallback))
            }
            Expr::Flatten(color, over) => math::flatten(self.eval(color), self.eval(over)),
            Expr::FillForLabel(fill, label, overlays, target, fallback) => math::fill_for_label(
                self.eval(fill),
                label.as_ref().map(|label| self.eval(label)),
                &self.all(overlays),
                *target,
                self.color,
            )
            .unwrap_or_else(|| self.eval(fallback)),
        }
    }

    fn holds(&self, condition: &Condition) -> bool {
        match condition {
            Condition::HasSeed(seed) => self.seeds.contains_key(seed),
            Condition::AnySeed(any, none) => {
                any.iter().any(|s| self.seeds.contains_key(s))
                    && !none.iter().any(|s| self.seeds.contains_key(s))
            }
            Condition::Below(color, on, target) => {
                math::ratio(self.eval(color), self.eval(on)) < *target
            }
        }
    }

    fn apply(&mut self, steps: &[Step]) {
        for step in steps {
            if step
                .styles
                .as_ref()
                .is_some_and(|styles| !styles.contains(&self.style))
            {
                continue;
            }
            if step
                .condition
                .as_ref()
                .is_some_and(|condition| !self.holds(condition))
            {
                continue;
            }
            let values: Vec<(usize, Color)> =
                step.set.iter().map(|(i, e)| (*i, self.eval(e))).collect();
            for (i, value) in values {
                self.tokens[i] = value;
            }
        }
    }

    pub fn apply_rules(&mut self, rules: &Rules) {
        self.apply(&rules.rules);
    }

    pub fn apply_high_contrast(&mut self, rules: &Rules) {
        self.apply(&rules.hc_accent);
        self.apply(&rules.hc_derive);
    }
}

pub(super) fn token_colors(c: &Colors) -> [Color; 42] {
    [
        c.bg_well,
        c.bg_page,
        c.bg_chrome,
        c.bg_surface,
        c.bg_control,
        c.bg_overlay,
        c.text_primary,
        c.text_secondary,
        c.text_link,
        c.text_disabled,
        c.border_subtle,
        c.border_control,
        c.border_selected,
        c.accent_solid,
        c.accent_on_solid,
        c.accent_ring,
        c.status_danger_solid,
        c.status_danger_on_solid,
        c.status_danger_text,
        c.status_danger_subtle,
        c.status_danger_border,
        c.status_success_solid,
        c.status_success_on_solid,
        c.status_success_text,
        c.status_success_subtle,
        c.status_success_border,
        c.status_warning_solid,
        c.status_warning_on_solid,
        c.status_warning_text,
        c.status_warning_subtle,
        c.status_warning_border,
        c.status_info_solid,
        c.status_info_on_solid,
        c.status_info_text,
        c.status_info_subtle,
        c.status_info_border,
        c.state_hover,
        c.state_pressed,
        c.state_fill_hover,
        c.state_fill_pressed,
        c.scrim,
        c.shadow_color,
    ]
}

type Parsed<T> = Result<T, String>;

fn object<'a>(value: &'a Value, at: &str) -> Parsed<&'a Map<String, Value>> {
    value
        .as_object()
        .ok_or_else(|| format!("{at}: must be an object"))
}

fn field<'a>(value: &'a Value, key: &str, at: &str) -> Parsed<&'a Value> {
    object(value, at)?
        .get(key)
        .ok_or_else(|| format!("{at}.{key}: is missing"))
}

fn string(value: &Value, at: &str) -> Parsed<String> {
    value
        .as_str()
        .map(str::to_owned)
        .ok_or_else(|| format!("{at}: must be a string"))
}

fn number(value: &Value, at: &str) -> Parsed<f64> {
    value
        .as_f64()
        .ok_or_else(|| format!("{at}: must be a number"))
}

#[cfg(feature = "share-codes")]
fn boolean(value: &Value, at: &str) -> Parsed<bool> {
    value
        .as_bool()
        .ok_or_else(|| format!("{at}: must be true or false"))
}

fn array<'a>(value: &'a Value, at: &str) -> Parsed<&'a Vec<Value>> {
    value
        .as_array()
        .ok_or_else(|| format!("{at}: must be a list"))
}

fn style(value: &Value, at: &str) -> Parsed<ThemeStyle> {
    let name = string(value, at)?;
    ThemeStyle::from_name(&name).ok_or_else(|| format!("{at}: {name} is not a style"))
}

#[cfg(feature = "share-codes")]
fn scheme(value: &Value, at: &str) -> Parsed<Scheme> {
    match value.as_str() {
        Some("dark") => Ok(Scheme::Dark),
        Some("light") => Ok(Scheme::Light),
        _ => Err(format!("{at}: must be dark or light")),
    }
}

fn tokens(value: &Value, at: &str) -> Parsed<Vec<usize>> {
    array(value, at)?
        .iter()
        .enumerate()
        .map(|(i, t)| token(t, &format!("{at}.{i}")))
        .collect()
}

fn token(value: &Value, at: &str) -> Parsed<usize> {
    let name = string(value, at)?;
    token_index(&name).ok_or_else(|| format!("{at}: {name} is not a token"))
}

struct Parser<'a> {
    seeds: &'a BTreeMap<String, usize>,
}

impl Parser<'_> {
    fn seed(&self, value: &Value, at: &str) -> Parsed<String> {
        let name = string(value, at)?;
        if self.seeds.contains_key(&name) {
            Ok(name)
        } else {
            Err(format!("{at}: {name} is not a seed"))
        }
    }

    fn boxed(&self, value: &Value, key: &str, at: &str) -> Parsed<Box<Expr>> {
        self.expr(field(value, key, at)?, &format!("{at}.{key}"))
            .map(Box::new)
    }

    fn list(&self, value: &Value, key: &str, at: &str) -> Parsed<Vec<Expr>> {
        array(field(value, key, at)?, &format!("{at}.{key}"))?
            .iter()
            .enumerate()
            .map(|(i, e)| self.expr(e, &format!("{at}.{key}.{i}")))
            .collect()
    }

    fn num(&self, value: &Value, at: &str) -> Parsed<Num> {
        if let Some(v) = value.as_f64() {
            return Ok(Num::Value(v));
        }
        let inner = field(value, "alphaOf", at)?;
        Ok(Num::AlphaOf(Box::new(
            self.expr(inner, &format!("{at}.alphaOf"))?,
        )))
    }

    fn expr(&self, value: &Value, at: &str) -> Parsed<Expr> {
        if let Some(text) = value.as_str() {
            if !is_color(text) {
                return Err(format!("{at}: {text} is not a color"));
            }
            return Color::from_hex(text)
                .map(Expr::Literal)
                .ok_or_else(|| format!("{at}: {text} is not a color"));
        }
        let map = object(value, at)?;
        if let Some(name) = map.get("seed") {
            let name = self.seed(name, &format!("{at}.seed"))?;
            let index = self.seeds[&name];
            return Ok(Expr::Seed(name, index));
        }
        if let Some(name) = map.get("token") {
            return token(name, &format!("{at}.token")).map(Expr::Token);
        }
        if let Some(name) = map.get("base") {
            return token(name, &format!("{at}.base")).map(Expr::Base);
        }
        if let Some(modes) = map.get("mode") {
            let here = format!("{at}.mode");
            return Ok(Expr::Mode(
                self.boxed(modes, "dark", &here)?,
                self.boxed(modes, "light", &here)?,
            ));
        }
        let op = string(field(value, "op", at)?, &format!("{at}.op"))?;
        let target = || number(field(value, "target", at)?, &format!("{at}.target"));
        Ok(match op.as_str() {
            "mix" => Expr::Mix(
                self.boxed(value, "from", at)?,
                self.boxed(value, "to", at)?,
                number(field(value, "amount", at)?, &format!("{at}.amount"))?,
            ),
            "alpha" => Expr::Alpha(
                self.boxed(value, "color", at)?,
                self.num(field(value, "amount", at)?, &format!("{at}.amount"))?,
            ),
            "blackOrWhite" => Expr::BlackOrWhite(self.list(value, "on", at)?),
            "readable" => Expr::Readable(
                self.boxed(value, "color", at)?,
                self.list(value, "on", at)?,
                target()?,
                self.boxed(value, "fallback", at)?,
            ),
            "flatten" => Expr::Flatten(
                self.boxed(value, "color", at)?,
                self.boxed(value, "over", at)?,
            ),
            "fillForLabel" => Expr::FillForLabel(
                self.boxed(value, "fill", at)?,
                map.get("label")
                    .map(|label| self.expr(label, &format!("{at}.label")).map(Box::new))
                    .transpose()?,
                self.list(value, "overlays", at)?,
                target()?,
                self.boxed(value, "fallback", at)?,
            ),
            other => return Err(format!("{at}: unknown operation {other}")),
        })
    }

    fn seed_list(&self, value: Option<&Value>, at: &str) -> Parsed<Vec<String>> {
        match value {
            None => Ok(Vec::new()),
            Some(list) => array(list, at)?
                .iter()
                .enumerate()
                .map(|(i, s)| self.seed(s, &format!("{at}.{i}")))
                .collect(),
        }
    }

    fn condition(&self, value: &Value, at: &str) -> Parsed<Condition> {
        let map = object(value, at)?;
        if let Some(seed) = map.get("hasSeed") {
            return Ok(Condition::HasSeed(
                self.seed(seed, &format!("{at}.hasSeed"))?,
            ));
        }
        if map.contains_key("anySeed") {
            return Ok(Condition::AnySeed(
                self.seed_list(map.get("anySeed"), &format!("{at}.anySeed"))?,
                self.seed_list(map.get("noSeed"), &format!("{at}.noSeed"))?,
            ));
        }
        if map.get("op").and_then(Value::as_str) == Some("below") {
            return Ok(Condition::Below(
                self.expr(field(value, "color", at)?, &format!("{at}.color"))?,
                self.expr(field(value, "on", at)?, &format!("{at}.on"))?,
                number(field(value, "target", at)?, &format!("{at}.target"))?,
            ));
        }
        Err(format!("{at}: unknown condition"))
    }

    fn steps(&self, value: &Value, at: &str) -> Parsed<Vec<Step>> {
        array(value, at)?
            .iter()
            .enumerate()
            .map(|(i, step)| {
                let here = format!("{at}.{i}");
                let map = object(step, &here)?;
                let styles = match map.get("styles") {
                    None => None,
                    Some(list) => Some(
                        array(list, &format!("{here}.styles"))?
                            .iter()
                            .map(|s| style(s, &format!("{here}.styles")))
                            .collect::<Parsed<Vec<_>>>()?,
                    ),
                };
                let condition = match map.get("if") {
                    None => None,
                    Some(c) => Some(self.condition(c, &format!("{here}.if"))?),
                };
                let set = object(field(step, "set", &here)?, &format!("{here}.set"))?
                    .iter()
                    .map(|(key, expr)| {
                        let i = token_index(key)
                            .ok_or_else(|| format!("{here}.set: {key} is not a token"))?;
                        Ok((i, self.expr(expr, &format!("{here}.set.{key}"))?))
                    })
                    .collect::<Parsed<Vec<_>>>()?;
                Ok(Step {
                    styles,
                    condition,
                    set,
                })
            })
            .collect()
    }
}

fn glass_rules(value: &Value, parser: &Parser) -> Parsed<GlassRules> {
    let at = "glass";
    let reference = number(field(value, "reference", at)?, "glass.reference")?;
    if reference <= 0.0 {
        return Err("glass.reference: must be above 0".into());
    }
    Ok(GlassRules {
        styles: array(field(value, "styles", at)?, "glass.styles")?
            .iter()
            .map(|s| style(s, "glass.styles"))
            .collect::<Parsed<_>>()?,
        reference,
        tokens: tokens(field(value, "tokens", at)?, "glass.tokens")?,
        base_alpha: object(field(value, "baseAlpha", at)?, "glass.baseAlpha")?
            .iter()
            .map(|(seed, list)| {
                let here = format!("glass.baseAlpha.{seed}");
                let name = parser.seed(&Value::from(seed.as_str()), "glass.baseAlpha")?;
                Ok((name, tokens(list, &here)?))
            })
            .collect::<Parsed<_>>()?,
    })
}

fn token_value(path: &str) -> Parsed<Value> {
    for file in TOKEN_FILES {
        let root: Value = from_str(file).map_err(|e| e.to_string())?;
        let mut node = &root;
        let mut found = true;
        for part in path.split('.') {
            match node.get(part) {
                Some(next) => node = next,
                None => {
                    found = false;
                    break;
                }
            }
        }
        if !found {
            continue;
        }
        let value = node
            .get("$value")
            .ok_or_else(|| format!("token {path} has no value"))?;
        if let Some(alias) = value
            .as_str()
            .and_then(|s| s.strip_prefix('{'))
            .and_then(|s| s.strip_suffix('}'))
        {
            return token_value(alias);
        }
        return Ok(value.clone());
    }
    Err(format!("token {path} does not exist"))
}

fn token_number(path: &str) -> Parsed<f64> {
    number(&token_value(path)?, path)
}

fn token_dimension(path: &str) -> Parsed<f64> {
    let value = token_value(path)?;
    let text = string(&value, path)?;
    let digits: String = text
        .chars()
        .take_while(|c| c.is_ascii_digit() || matches!(c, '.' | '-' | '+'))
        .collect();
    digits
        .parse()
        .map_err(|_| format!("{path}: {text} is not a dimension"))
}

#[cfg(feature = "share-codes")]
fn share_rules(value: &Value, at: &str) -> Parsed<ShareRules> {
    let count = |key: &str| -> Parsed<usize> {
        Ok(number(field(value, key, at)?, &format!("{at}.{key}"))? as usize)
    };
    Ok(ShareRules {
        prefix: string(field(value, "prefix", at)?, &format!("{at}.prefix"))?,
        max_length: count("maxLength")?,
        max_json_bytes: count("maxJsonBytes")?,
    })
}

#[cfg(feature = "share-codes")]
fn oc1_rules(value: &Value) -> Parsed<Oc1Rules> {
    let at = "oc1";
    let get = |key: &str| field(value, key, at);
    let styles = object(get("styles")?, "oc1.styles")?
        .iter()
        .map(|(k, v)| Ok((k.clone(), style(v, &format!("oc1.styles.{k}"))?)))
        .collect::<Parsed<_>>()?;
    let modes = get("modes")?;
    let colors = object(get("colors")?, "oc1.colors")?
        .iter()
        .map(|(k, v)| {
            let here = format!("oc1.colors.{k}");
            Ok((
                k.clone(),
                Oc1Color {
                    seed: string(field(v, "seed", &here)?, &here)?,
                    opaque: boolean(field(v, "opaque", &here)?, &here)?,
                    required: boolean(field(v, "required", &here)?, &here)?,
                },
            ))
        })
        .collect::<Parsed<_>>()?;
    let corners = object(get("corners")?, "oc1.corners")?
        .iter()
        .map(|(k, v)| Ok((k.clone(), number(v, &format!("oc1.corners.{k}"))?)))
        .collect::<Parsed<_>>()?;
    let font = get("font")?;
    let font_map = |key: &str| -> Parsed<BTreeMap<String, String>> {
        let here = format!("oc1.font.{key}");
        object(field(font, key, "oc1.font")?, &here)?
            .iter()
            .map(|(k, v)| Ok((k.clone(), string(v, &format!("{here}.{k}"))?)))
            .collect()
    };
    let font_native = font_map("native")?;
    let font_families = font_map("families")?;
    for (base, native) in &font_native {
        if !font_families.contains_key(native) {
            return Err(format!("oc1.font.native.{base}: {native} is not a font"));
        }
    }
    let font_slots = font_map("slots")?
        .into_iter()
        .map(|(k, v)| {
            let here = format!("oc1.font.slots.{k}");
            let style =
                ThemeStyle::from_name(&k).ok_or_else(|| format!("{here}: {k} is not a style"))?;
            let slot = FontSlotName::from_name(&v)
                .ok_or_else(|| format!("{here}: {v} is not a font slot"))?;
            Ok((style, slot))
        })
        .collect::<Parsed<_>>()?;
    let fonts = get("fonts")?;
    let size_adjust = field(fonts, "sizeAdjust", "oc1.fonts")?;
    let font_slot = |value: &Value, here: &str| -> Parsed<FontSlotName> {
        let name = string(value, here)?;
        FontSlotName::from_name(&name).ok_or_else(|| format!("{here}: {name} is not a font slot"))
    };
    let font_text_slots = object(
        field(fonts, "textSlots", "oc1.fonts")?,
        "oc1.fonts.textSlots",
    )?
    .iter()
    .map(|(k, v)| {
        Ok((
            k.clone(),
            font_slot(v, &format!("oc1.fonts.textSlots.{k}"))?,
        ))
    })
    .collect::<Parsed<BTreeMap<_, _>>>()?;
    for name in font_families.keys() {
        if !font_text_slots.contains_key(name) {
            return Err(format!("oc1.fonts.textSlots.{name}: missing"));
        }
    }
    let font_keep_slots = array(field(fonts, "slots", "oc1.fonts")?, "oc1.fonts.slots")?
        .iter()
        .map(|v| font_slot(v, "oc1.fonts.slots"))
        .collect::<Parsed<_>>()?;
    let glass = get("glass")?;
    let name = get("name")?;
    Ok(Oc1Rules {
        code: share_rules(value, at)?,
        version: number(get("version")?, "oc1.version")?,
        styles,
        light: scheme(field(modes, "true", "oc1.modes")?, "oc1.modes.true")?,
        dark: scheme(field(modes, "false", "oc1.modes")?, "oc1.modes.false")?,
        colors,
        corners,
        default_corners: string(get("defaultCorners")?, "oc1.defaultCorners")?,
        font_native,
        font_families,
        font_slots,
        font_family_max_length: number(
            field(fonts, "familyMaxLength", "oc1.fonts")?,
            "oc1.fonts.familyMaxLength",
        )? as usize,
        font_size_adjust_min: number(
            field(size_adjust, "min", "oc1.fonts.sizeAdjust")?,
            "oc1.fonts.sizeAdjust.min",
        )?,
        font_size_adjust_max: number(
            field(size_adjust, "max", "oc1.fonts.sizeAdjust")?,
            "oc1.fonts.sizeAdjust.max",
        )?,
        font_text_slots,
        font_keep_slots,
        glass_min: number(field(glass, "min", "oc1.glass")?, "oc1.glass.min")?,
        glass_max: number(field(glass, "max", "oc1.glass")?, "oc1.glass.max")?,
        glass_default: number(field(glass, "default", "oc1.glass")?, "oc1.glass.default")?,
        glass_styles: array(field(glass, "styles", "oc1.glass")?, "oc1.glass.styles")?
            .iter()
            .map(|s| style(s, "oc1.glass.styles"))
            .collect::<Parsed<_>>()?,
        name_max_length: number(field(name, "maxLength", "oc1.name")?, "oc1.name.maxLength")?
            as usize,
        name_default: string(field(name, "default", "oc1.name")?, "oc1.name.default")?,
        name_remove: array(field(name, "remove", "oc1.name")?, "oc1.name.remove")?
            .iter()
            .map(|s| string(s, "oc1.name.remove"))
            .collect::<Parsed<Vec<_>>>()?
            .iter()
            .flat_map(|s| s.chars())
            .collect(),
        name_remove_control: boolean(
            field(name, "removeControl", "oc1.name")?,
            "oc1.name.removeControl",
        )?,
    })
}

fn parse_rules(value: &Value) -> Parsed<Rules> {
    if number(field(value, "format", "(root)")?, "format")? != 1.0 {
        return Err("format: must be 1".into());
    }
    let mut base = BTreeMap::new();
    for (name, modes) in object(field(value, "base", "(root)")?, "base")? {
        let style =
            ThemeStyle::from_name(name).ok_or_else(|| format!("base.{name}: not a style"))?;
        let theme = |mode: &str| -> Parsed<&'static Theme> {
            let at = format!("base.{name}.{mode}");
            let id = string(field(modes, mode, &format!("base.{name}"))?, &at)?;
            themes::ALL
                .iter()
                .copied()
                .find(|t| t.id == id)
                .ok_or_else(|| format!("{at}: {id} is not a built-in theme"))
        };
        base.insert(style, [theme("dark")?, theme("light")?]);
    }
    let seeds = object(field(value, "seeds", "(root)")?, "seeds")?
        .iter()
        .map(|(k, v)| Ok((k.clone(), token(v, &format!("seeds.{k}"))?)))
        .collect::<Parsed<BTreeMap<_, _>>>()?;
    let parser = Parser { seeds: &seeds };
    let hc = field(value, "highContrast", "(root)")?;
    let color = field(value, "color", "(root)")?;
    let color_number = |key: &str| number(field(color, key, "color")?, &format!("color.{key}"));
    let floors = |mode: &str| -> Parsed<[f64; 3]> {
        let floor = |kind: &str| token_number(&format!("glass.{mode}.floor.{kind}"));
        Ok([floor("window")?, floor("sidebar")?, floor("popup")?])
    };
    Ok(Rules {
        rules: parser.steps(field(value, "rules", "(root)")?, "rules")?,
        hc_accent: parser.steps(field(hc, "accent", "highContrast")?, "highContrast.accent")?,
        hc_derive: parser.steps(field(hc, "derive", "highContrast")?, "highContrast.derive")?,
        hc_ring_width: token_dimension(&string(
            field(hc, "ringWidth", "highContrast")?,
            "highContrast.ringWidth",
        )?)?,
        hc_glass: number(field(hc, "glass", "highContrast")?, "highContrast.glass")?,
        color: ColorRules {
            achromatic_chroma: color_number("achromaticChroma")?,
            gamut_tolerance: color_number("gamutTolerance")?,
            gamut_steps: color_number("gamutSteps")? as u32,
            readable_step: color_number("readableStep")?,
        },
        glass_floors: [floors("dark")?, floors("light")?],
        glass: glass_rules(field(value, "glass", "(root)")?, &parser)?,
        #[cfg(feature = "share-codes")]
        share: share_rules(field(value, "shareCode", "(root)")?, "shareCode")?,
        #[cfg(feature = "share-codes")]
        oc1: oc1_rules(field(value, "oc1", "(root)")?)?,
        base,
        seeds,
    })
}
