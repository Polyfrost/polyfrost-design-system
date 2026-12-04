export interface Rgba {
    r: number;
    g: number;
    b: number;
    a: number;
}

export function parseHex(hex: string): Rgba {
    const value = hex.replace("#", "");
    if (value.length !== 6 && value.length !== 8) {
        throw new Error(`Unsupported color "${hex}"; use #RRGGBB or #RRGGBBAA.`);
    }

    return {
        r: parseInt(value.slice(0, 2), 16),
        g: parseInt(value.slice(2, 4), 16),
        b: parseInt(value.slice(4, 6), 16),
        a: value.length === 8 ? parseInt(value.slice(6, 8), 16) / 255 : 1,
    };
}

export function toHex({ r, g, b }: Rgba): string {
    return "#" + [r, g, b].map((v) => Math.round(v).toString(16).padStart(2, "0")).join("").toUpperCase();
}

export function toHex8(color: Rgba): string {
    if (color.a >= 1) return toHex(color);
    return toHex(color) + Math.round(color.a * 255).toString(16).padStart(2, "0").toUpperCase();
}

export function withAlpha(hex: string, alpha: number): string {
    const base = parseHex(hex);
    return toHex8({ ...base, a: base.a * alpha });
}

export function composite(top: Rgba, bottom: Rgba): Rgba {
    const mix = (t: number, b: number) => t * top.a + b * (1 - top.a);
    return { r: mix(top.r, bottom.r), g: mix(top.g, bottom.g), b: mix(top.b, bottom.b), a: 1 };
}

export function flatten(hex: string, backdrop: string): string {
    return toHex(composite(parseHex(hex), parseHex(backdrop)));
}

export function mix(top: string, bottom: string, amount: number): string {
    const t = parseHex(top);
    const b = parseHex(bottom);
    const blend = (x: number, y: number) => Math.round(x * amount + y * (1 - amount));
    return toHex({ r: blend(t.r, b.r), g: blend(t.g, b.g), b: blend(t.b, b.b), a: 1 });
}

function channel(value: number): number {
    const c = value / 255;
    return c <= 0.04045 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4;
}

function unchannel(value: number): number {
    const v = Math.max(0, Math.min(1, value));
    return Math.round((v <= 0.0031308 ? 12.92 * v : 1.055 * v ** (1 / 2.4) - 0.055) * 255);
}

export function luminance({ r, g, b }: Rgba): number {
    return 0.2126 * channel(r) + 0.7152 * channel(g) + 0.0722 * channel(b);
}

export function contrast(foreground: Rgba, background: Rgba): number {
    const fg = foreground.a < 1 ? composite(foreground, background) : foreground;
    const [hi, lo] = [luminance(fg), luminance(background)].sort((x, y) => y - x);
    return (hi + 0.05) / (lo + 0.05);
}

export function ratio(foreground: string, background: string): number {
    return contrast(parseHex(foreground), parseHex(background));
}

export function oklab({ r, g, b }: Rgba): [number, number, number] {
    const [lr, lg, lb] = [r, g, b].map(channel);
    const l = Math.cbrt(0.4122214708 * lr + 0.5363325363 * lg + 0.0514459929 * lb);
    const m = Math.cbrt(0.2119034982 * lr + 0.6806995451 * lg + 0.1073969566 * lb);
    const s = Math.cbrt(0.0883024619 * lr + 0.2817188376 * lg + 0.6299787005 * lb);
    return [
        0.2104542553 * l + 0.793617785 * m - 0.0040720468 * s,
        1.9779984951 * l - 2.428592205 * m + 0.4505937099 * s,
        0.0259040371 * l + 0.7827717662 * m - 0.808675766 * s,
    ];
}

export function oklch(color: Rgba): [number, number, number] {
    const [l, a, b] = oklab(color);
    return [l, Math.hypot(a, b), ((Math.atan2(b, a) * 180) / Math.PI + 360) % 360];
}

export function distance(x: Rgba, y: Rgba): number {
    const [a, b] = [oklab(x), oklab(y)];
    return Math.hypot(a[0] - b[0], a[1] - b[1], a[2] - b[2]);
}

function oklchToLinear(l: number, c: number, h: number): [number, number, number] {
    const rad = (h * Math.PI) / 180;
    const a = c * Math.cos(rad);
    const b = c * Math.sin(rad);
    const l_ = (l + 0.3963377774 * a + 0.2158037573 * b) ** 3;
    const m_ = (l - 0.1055613458 * a - 0.0638541728 * b) ** 3;
    const s_ = (l - 0.0894841775 * a - 1.291485548 * b) ** 3;
    return [
        4.0767416621 * l_ - 3.3077115913 * m_ + 0.2309699292 * s_,
        -1.2684380046 * l_ + 2.6097574011 * m_ - 0.3413193965 * s_,
        -0.0041960863 * l_ - 0.7034186147 * m_ + 1.707614701 * s_,
    ];
}

export const GAMUT_TOLERANCE = 0.0005;
export const GAMUT_STEPS = 20;

function inGamut(l: number, c: number, h: number): boolean {
    return oklchToLinear(l, c, h).every((v) => v >= -GAMUT_TOLERANCE && v <= 1 + GAMUT_TOLERANCE);
}

export function fromOklch(l: number, c: number, h: number): string {
    const [r, g, b] = oklchToLinear(l, c, h).map(unchannel);
    return toHex({ r, g, b, a: 1 });
}

export function tone(l: number, c: number, h: number): string {
    if (inGamut(l, c, h)) return fromOklch(l, c, h);
    let lo = 0;
    let hi = c;
    for (let i = 0; i < GAMUT_STEPS; i++) {
        const mid = (lo + hi) / 2;
        if (inGamut(l, mid, h)) lo = mid;
        else hi = mid;
    }
    return fromOklch(l, lo, h);
}

export function lift(hex: string, backgrounds: string[], target: number): string {
    let current = hex;
    for (const bg of backgrounds) {
        if (ratio(current, bg) >= target) continue;
        const [l, c, h] = oklch(parseHex(current));
        const up = ratio("#FFFFFF", bg) > ratio("#000000", bg);
        let found = up ? "#FFFFFF" : "#000000";
        for (let step = l; up ? step <= 1 : step >= 0; step += up ? 0.003 : -0.003) {
            const candidate = tone(Math.max(0, Math.min(1, step)), c, h);
            if (ratio(candidate, bg) >= target) {
                found = candidate;
                break;
            }
        }
        current = found;
    }
    return current;
}

export function alphaFor(hex: string, backgrounds: string[], target: number): number {
    for (let a = 0.05; a <= 1.001; a += 0.01) {
        if (backgrounds.every((bg) => ratio(mix(hex, bg, a), bg) >= target)) return +a.toFixed(2);
    }
    return 1;
}

export function normalizeHex(hex: string): string {
    return toHex8(parseHex(hex));
}

export function mixOklch(from: string, to: string, amount: number, achromatic: number): string {
    const a = parseHex(from);
    const b = parseHex(to);
    const [l1, c1, h1] = oklch(a);
    const [l2, c2, h2] = oklch(b);
    let hue = 0;
    if (c1 < achromatic && c2 >= achromatic) hue = h2;
    else if (c2 < achromatic && c1 >= achromatic) hue = h1;
    else if (c1 >= achromatic && c2 >= achromatic) {
        let delta = h2 - h1;
        if (delta > 180) delta -= 360;
        else if (delta < -180) delta += 360;
        hue = (((h1 + delta * amount) % 360) + 360) % 360;
    }
    const rgb = parseHex(tone(l1 + (l2 - l1) * amount, c1 + (c2 - c1) * amount, hue));
    return toHex8({ ...rgb, a: a.a + (b.a - a.a) * amount });
}

export function blackOrWhite(fills: string | string[]): string {
    const list = Array.isArray(fills) ? fills : [fills];
    const worst = (label: string) => Math.min(...list.map((fill) => ratio(label, fill)));
    return worst("#FFFFFF") >= worst("#000000") ? "#FFFFFF" : "#000000";
}

export function readable(hex: string, backgrounds: string[], target: number, step: number): string | undefined {
    const passes = (color: string) => backgrounds.every((bg) => ratio(color, bg) >= target);
    const source = parseHex(hex);
    if (passes(hex)) return toHex8(source);
    const failing = backgrounds.find((bg) => ratio(hex, bg) < target)!;
    const up = ratio("#FFFFFF", failing) > ratio("#000000", failing);
    return search(source, up, step, passes) ?? search(source, !up, step, passes);
}

function search(source: Rgba, up: boolean, step: number, accept: (color: string) => boolean): string | undefined {
    const [l, c, h] = oklch(source);
    for (let i = 1; ; i++) {
        const next = Math.max(0, Math.min(1, up ? l + i * step : l - i * step));
        const candidate = toHex8({ ...parseHex(tone(next, c, h)), a: source.a });
        if (accept(candidate)) return candidate;
        if (next === 0 || next === 1) return undefined;
    }
}

export function fillForLabel(fill: string, overlays: string[], target: number, step: number, label?: string): string | undefined {
    const states = (f: string) => [f, ...overlays.map((o) => flatten(o, f))];
    const worst = (label: string, f: string) => Math.min(...states(f).map((s) => ratio(label, s)));
    const source = parseHex(fill);
    if (label !== undefined) {
        const fits = (f: string) => worst(label, f) >= target;
        if (fits(fill)) return toHex8(source);
        const up = ratio("#FFFFFF", label) > ratio("#000000", label);
        return search(source, up, step, fits) ?? search(source, !up, step, fits);
    }
    const reads = (f: string) => Math.max(worst("#FFFFFF", f), worst("#000000", f)) >= target;
    if (reads(fill)) return toHex8(source);
    const darken = blackOrWhite(states(fill)) === "#FFFFFF";
    return search(source, !darken, step, reads);
}
