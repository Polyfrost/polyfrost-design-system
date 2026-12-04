use std::f64::consts::PI;

use crate::Color;

#[derive(Clone, Copy, Debug)]
pub(super) struct Rgba {
    pub r: f64,
    pub g: f64,
    pub b: f64,
    pub a: f64,
}

#[derive(Clone, Copy, Debug)]
pub(super) struct ColorRules {
    pub achromatic_chroma: f64,
    pub gamut_tolerance: f64,
    pub gamut_steps: u32,
    pub readable_step: f64,
}

pub(super) const WHITE: Color = Color::WHITE;
pub(super) const BLACK: Color = Color::BLACK;

pub(super) fn parse(color: Color) -> Rgba {
    Rgba {
        r: f64::from(color.r),
        g: f64::from(color.g),
        b: f64::from(color.b),
        a: f64::from(color.a) / 255.0,
    }
}

fn byte(value: f64) -> u8 {
    value.round() as u8
}

pub(super) fn to_hex(color: Rgba) -> Color {
    Color::rgb(byte(color.r), byte(color.g), byte(color.b))
}

pub(super) fn to_hex8(color: Rgba) -> Color {
    if color.a >= 1.0 {
        return to_hex(color);
    }
    to_hex(color).with_alpha(byte(color.a * 255.0))
}

pub(super) fn with_alpha(color: Color, alpha: f64) -> Color {
    let base = parse(color);
    to_hex8(Rgba {
        a: base.a * alpha,
        ..base
    })
}

pub(super) fn glassed(color: Color, glass: f64, reference: f64) -> Color {
    let rgba = parse(color);
    let alpha = (rgba.a * 255.0).round();
    if alpha >= 255.0 {
        return color;
    }
    to_hex8(Rgba {
        a: (255.0 - ((255.0 - alpha) * glass) / reference).round() / 255.0,
        ..rgba
    })
}

pub(super) fn composite(top: Rgba, bottom: Rgba) -> Rgba {
    let mix = |t: f64, b: f64| t * top.a + b * (1.0 - top.a);
    Rgba {
        r: mix(top.r, bottom.r),
        g: mix(top.g, bottom.g),
        b: mix(top.b, bottom.b),
        a: 1.0,
    }
}

pub(super) fn flatten(color: Color, backdrop: Color) -> Color {
    to_hex(composite(parse(color), parse(backdrop)))
}

fn channel(value: f64) -> f64 {
    let c = value / 255.0;
    if c <= 0.04045 {
        c / 12.92
    } else {
        ((c + 0.055) / 1.055).powf(2.4)
    }
}

fn unchannel(value: f64) -> f64 {
    let v = value.clamp(0.0, 1.0);
    let encoded = if v <= 0.0031308 {
        12.92 * v
    } else {
        1.055 * v.powf(1.0 / 2.4) - 0.055
    };
    (encoded * 255.0).round()
}

fn luminance(color: Rgba) -> f64 {
    0.2126 * channel(color.r) + 0.7152 * channel(color.g) + 0.0722 * channel(color.b)
}

pub(super) fn contrast(foreground: Rgba, background: Rgba) -> f64 {
    let fg = if foreground.a < 1.0 {
        composite(foreground, background)
    } else {
        foreground
    };
    let (x, y) = (luminance(fg), luminance(background));
    let (hi, lo) = if x >= y { (x, y) } else { (y, x) };
    (hi + 0.05) / (lo + 0.05)
}

pub(super) fn ratio(foreground: Color, background: Color) -> f64 {
    contrast(parse(foreground), parse(background))
}

fn hypot(x: f64, y: f64) -> f64 {
    let values = [x.abs(), y.abs()];
    let max = values[0].max(values[1]);
    if max == 0.0 {
        return 0.0;
    }
    let mut sum = 0.0;
    let mut compensation = 0.0;
    for value in values {
        let n = value / max;
        let summand = n * n - compensation;
        let preliminary = sum + summand;
        compensation = (preliminary - sum) - summand;
        sum = preliminary;
    }
    sum.sqrt() * max
}

fn oklab(color: Rgba) -> [f64; 3] {
    let (lr, lg, lb) = (channel(color.r), channel(color.g), channel(color.b));
    let l = (0.4122214708 * lr + 0.5363325363 * lg + 0.0514459929 * lb).cbrt();
    let m = (0.2119034982 * lr + 0.6806995451 * lg + 0.1073969566 * lb).cbrt();
    let s = (0.0883024619 * lr + 0.2817188376 * lg + 0.6299787005 * lb).cbrt();
    [
        0.2104542553 * l + 0.793617785 * m - 0.0040720468 * s,
        1.9779984951 * l - 2.428592205 * m + 0.4505937099 * s,
        0.0259040371 * l + 0.7827717662 * m - 0.808675766 * s,
    ]
}

fn oklch(color: Rgba) -> [f64; 3] {
    let [l, a, b] = oklab(color);
    [l, hypot(a, b), ((b.atan2(a) * 180.0) / PI + 360.0) % 360.0]
}

fn oklch_to_linear(l: f64, c: f64, h: f64) -> [f64; 3] {
    let rad = (h * PI) / 180.0;
    let a = c * rad.cos();
    let b = c * rad.sin();
    let l_ = (l + 0.3963377774 * a + 0.2158037573 * b).powf(3.0);
    let m_ = (l - 0.1055613458 * a - 0.0638541728 * b).powf(3.0);
    let s_ = (l - 0.0894841775 * a - 1.291485548 * b).powf(3.0);
    [
        4.0767416621 * l_ - 3.3077115913 * m_ + 0.2309699292 * s_,
        -1.2684380046 * l_ + 2.6097574011 * m_ - 0.3413193965 * s_,
        -0.0041960863 * l_ - 0.7034186147 * m_ + 1.707614701 * s_,
    ]
}

fn in_gamut(l: f64, c: f64, h: f64, rules: &ColorRules) -> bool {
    let tolerance = rules.gamut_tolerance;
    oklch_to_linear(l, c, h)
        .iter()
        .all(|v| *v >= -tolerance && *v <= 1.0 + tolerance)
}

fn from_oklch(l: f64, c: f64, h: f64) -> Color {
    let [r, g, b] = oklch_to_linear(l, c, h).map(unchannel);
    to_hex(Rgba { r, g, b, a: 1.0 })
}

fn tone(l: f64, c: f64, h: f64, rules: &ColorRules) -> Color {
    if in_gamut(l, c, h, rules) {
        return from_oklch(l, c, h);
    }
    let mut lo = 0.0;
    let mut hi = c;
    for _ in 0..rules.gamut_steps {
        let mid = (lo + hi) / 2.0;
        if in_gamut(l, mid, h, rules) {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    from_oklch(l, lo, h)
}

pub(super) fn mix_oklch(from: Color, to: Color, amount: f64, rules: &ColorRules) -> Color {
    let a = parse(from);
    let b = parse(to);
    let [l1, c1, h1] = oklch(a);
    let [l2, c2, h2] = oklch(b);
    let achromatic = rules.achromatic_chroma;
    let mut hue = 0.0;
    if c1 < achromatic && c2 >= achromatic {
        hue = h2;
    } else if c2 < achromatic && c1 >= achromatic {
        hue = h1;
    } else if c1 >= achromatic && c2 >= achromatic {
        let mut delta = h2 - h1;
        if delta > 180.0 {
            delta -= 360.0;
        } else if delta < -180.0 {
            delta += 360.0;
        }
        hue = (((h1 + delta * amount) % 360.0) + 360.0) % 360.0;
    }
    let rgb = parse(tone(
        l1 + (l2 - l1) * amount,
        c1 + (c2 - c1) * amount,
        hue,
        rules,
    ));
    to_hex8(Rgba {
        a: a.a + (b.a - a.a) * amount,
        ..rgb
    })
}

fn worst(label: Color, fills: &[Color]) -> f64 {
    fills
        .iter()
        .map(|fill| ratio(label, *fill))
        .fold(f64::INFINITY, f64::min)
}

pub(super) fn black_or_white(fills: &[Color]) -> Color {
    if worst(WHITE, fills) >= worst(BLACK, fills) {
        WHITE
    } else {
        BLACK
    }
}

fn search(
    source: Color,
    up: bool,
    rules: &ColorRules,
    accept: impl Fn(Color) -> bool,
) -> Option<Color> {
    let alpha = parse(source).a;
    let [l, c, h] = oklch(parse(source));
    let step = rules.readable_step;
    let mut i = 1.0;
    loop {
        let next = if up { l + i * step } else { l - i * step }.clamp(0.0, 1.0);
        let candidate = to_hex8(Rgba {
            a: alpha,
            ..parse(tone(next, c, h, rules))
        });
        if accept(candidate) {
            return Some(candidate);
        }
        if next == 0.0 || next == 1.0 {
            return None;
        }
        i += 1.0;
    }
}

pub(super) fn readable(
    color: Color,
    backgrounds: &[Color],
    target: f64,
    rules: &ColorRules,
) -> Option<Color> {
    let passes = |c: Color| backgrounds.iter().all(|bg| ratio(c, *bg) >= target);
    if passes(color) {
        return Some(to_hex8(parse(color)));
    }
    let failing = *backgrounds.iter().find(|bg| ratio(color, **bg) < target)?;
    let up = ratio(WHITE, failing) > ratio(BLACK, failing);
    search(color, up, rules, passes).or_else(|| search(color, !up, rules, passes))
}

pub(super) fn fill_for_label(
    fill: Color,
    label: Option<Color>,
    overlays: &[Color],
    target: f64,
    rules: &ColorRules,
) -> Option<Color> {
    let states = |f: Color| {
        let mut list = vec![f];
        list.extend(overlays.iter().map(|o| flatten(*o, f)));
        list
    };
    if let Some(label) = label {
        let fits = |f: Color| worst(label, &states(f)) >= target;
        if fits(fill) {
            return Some(to_hex8(parse(fill)));
        }
        let up = ratio(WHITE, label) > ratio(BLACK, label);
        return search(fill, up, rules, fits).or_else(|| search(fill, !up, rules, fits));
    }
    let reads = |f: Color| {
        let all = states(f);
        worst(WHITE, &all).max(worst(BLACK, &all)) >= target
    };
    if reads(fill) {
        return Some(to_hex8(parse(fill)));
    }
    let darken = black_or_white(&states(fill)) == WHITE;
    search(fill, !darken, rules, reads)
}
