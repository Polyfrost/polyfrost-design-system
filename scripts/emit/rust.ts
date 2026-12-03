import { composite, parseHex, toHex, toHex8, withAlpha } from "../lib/color.ts";
import { CONTRASTS, SCHEMES, STATUSES, themeId } from "../lib/themes.ts";
import type { Theme } from "../lib/themes.ts";
import type { ShadowLayer, TokenSet, TypographyValue } from "../lib/tokens.ts";

const words = (parts: string[]) => parts.flatMap((p) => p.split("-")).filter(Boolean);
const screaming = (parts: string[], numericPrefix = "S") => {
    const name = words(parts).join("_").toUpperCase();
    return /^\d/.test(name) ? `${numericPrefix}${name}` : name;
};
const pascal = (value: string) => value[0].toUpperCase() + value.slice(1);
const field = (role: string) => role.replace(/[.-]/g, "_");
const f32 = (n: number) => (Number.isInteger(n) ? `${n}.0` : String(n));
const str = (s: string) => JSON.stringify(s);

function color(hex: string): string {
    const digits = hex.replace("#", "").toUpperCase();
    if (!/^[0-9A-F]{6}([0-9A-F]{2})?$/.test(digits)) throw new Error(`Unsupported color "${hex}".`);
    return `Color::from_rgba(0x${digits.length === 6 ? `${digits}FF` : digits})`;
}

function over(top: string, bottom: string): string {
    const t = parseHex(top);
    const b = parseHex(bottom);
    if (b.a >= 1) return toHex(composite(t, b));
    const a = t.a + b.a * (1 - t.a);
    if (a <= 0) return "#00000000";
    const channel = (x: number, y: number) => (x * t.a + y * b.a * (1 - t.a)) / a;
    return toHex8({ r: channel(t.r, b.r), g: channel(t.g, b.g), b: channel(t.b, b.b), a });
}

function derivedColors(theme: Theme, set: TokenSet): Record<string, string> {
    const c = theme.colors;
    const out: Record<string, string> = {
        "accent.hover": over(c["state.fill-hover"], c["accent.solid"]),
        "accent.pressed": over(c["state.fill-pressed"], c["accent.solid"]),
        "bg.control-hover": over(c["state.hover"], c["bg.control"]),
        "bg.control-pressed": over(c["state.pressed"], c["bg.control"]),
        "bg.control-disabled": over(withAlpha(c["bg.control"], set.number("opacity.disabled")), c["bg.page"]),
        "text.secondary-hover": over(c["state.hover"], c["text.secondary"]),
        "text.secondary-pressed": over(c["state.pressed"], c["text.secondary"]),
    };
    for (const s of STATUSES) {
        out[`status.${s}.hover`] = over(c["state.fill-hover"], c[`status.${s}.solid`]);
        out[`status.${s}.pressed`] = over(c["state.fill-pressed"], c[`status.${s}.solid`]);
    }
    return out;
}

function file(uses: string[], body: string[]): string {
    const head = uses.length ? [`use crate::{${uses.join(", ")}};`, ""] : [];
    return [...head, ...body].join("\n").replace(/\n+$/, "") + "\n";
}

function module(name: string, consts: [string, string, string][], indent = "", uses: string[] = []): string[] {
    return [
        `${indent}pub mod ${name} {`,
        ...(uses.length ? [`${indent}    use crate::${uses.length > 1 ? `{${uses.join(", ")}}` : uses[0]};`, ""] : []),
        ...consts.map(([n, type, value]) => `${indent}    pub const ${n}: ${type} = ${value};`),
        `${indent}}`,
    ];
}

function dims(set: TokenSet, prefix: string, numericPrefix = "S"): [string, string, string][] {
    return set.under(prefix).map((t) => [screaming(t.path.slice(prefix.split(".").length), numericPrefix), "f32", f32(set.dimension(t.path.join(".")))]);
}

function nums(set: TokenSet, prefix: string, type: "f32" | "u8"): [string, string, string][] {
    return set.under(prefix).map((t) => {
        const v = set.number(t.path.join("."));
        return [screaming(t.path.slice(1)), type, type === "u8" ? String(v) : f32(v)];
    });
}

function foundation(set: TokenSet): string {
    const body: string[] = [];
    const add = (lines: string[]) => body.push(...lines, "");

    add(module("space", dims(set, "space")));
    add(module("layout", dims(set, "layout")));
    add(module("radius", dims(set, "radius")));

    const control = ["sm", "md", "lg", "xl"].map((s): [string, string, string] => {
        const d = (k: string) => f32(set.dimension(`size.control.${s}.${k}`));
        return [s.toUpperCase(), "ControlSize", `ControlSize { height: ${d("height")}, padding_x: ${d("padding-x")}, icon: ${d("icon")} }`];
    });
    add(["pub mod size {", `    pub const HIT_TARGET: f32 = ${f32(set.dimension("size.hit-target"))};`, "", ...module("control", control, "    ", ["ControlSize"]), "}"]);

    add(module("border_width", dims(set, "border-width")));
    add(module("focus", dims(set, "focus")));
    add(module("opacity", nums(set, "opacity", "f32")));

    const durations = set.under("duration").map((t): [string, string, string] =>
        t.type === "duration" ? [`${screaming(t.path.slice(1))}_MS`, "u64", String(set.duration(t.path.join(".")))] : [screaming(t.path.slice(1)), "f32", f32(set.number(t.path.join(".")))],
    );
    add(module("duration", durations));

    const easings = set.under("easing").map((t): [string, string, string] => {
        const [x1, y1, x2, y2] = (set.valueOf(t.path.join(".")) as number[]).map(f32);
        return [screaming(t.path.slice(1)), "CubicBezier", `CubicBezier { x1: ${x1}, y1: ${y1}, x2: ${x2}, y2: ${y2} }`];
    });
    add(module("easing", easings, "", ["CubicBezier"]));
    add(module("spring", nums(set, "spring", "f32")));

    const motion = set.under("motion").map((t): [string, string, string] => [
        screaming(t.path.slice(1)),
        "f32",
        f32(t.type === "dimension" ? set.dimension(t.path.join(".")) : set.number(t.path.join("."))),
    ]);
    add(module("motion", motion));

    const layers = nums(set, "layer", "u8");
    for (const [name, , value] of layers) {
        if (Number(value) > 16) throw new Error(`layer.${name.toLowerCase()} is ${value}; Freya layers must be at most 16.`);
    }
    add(module("layer", layers));
    return file([], body);
}

function typography(set: TokenSet): string {
    const families = set.under("font.family").map((t): [string, string, string] => [screaming(t.path.slice(2)), "&str", str((set.valueOf(t.path.join(".")) as string[])[0])]);
    const weights = set.under("font.weight").map((t): [string, string, string] => [screaming(t.path.slice(2)), "u16", String(set.valueOf(t.path.join(".")))]);
    const roles = set.under("type").map((t): [string, string, string] => {
        const v = set.valueOf(t.path.join(".")) as TypographyValue;
        const n = (s: string) => f32(parseFloat(s));
        return [screaming(t.path.slice(1)), "TypeRole", `TypeRole { size: ${n(v.fontSize)}, line_height: ${n(v.lineHeight)}, weight: ${v.fontWeight}, letter_spacing: ${n(v.letterSpacing)} }`];
    });
    return file([], ["pub mod font {", ...module("family", families, "    "), "", ...module("weight", weights, "    "), "}", "", ...module("type_scale", roles, "", ["TypeRole"])]);
}

function primitives(set: TokenSet): string {
    const entries = set.under("color").map((t) => `pub const ${screaming(t.path.slice(1), "C")}: Color = ${color(set.color(t.path.join(".")))};`);
    return file(["Color"], entries);
}

function shadowLayers(layers: ShadowLayer[], enabled: boolean, indent: string): string {
    if (!enabled || layers.length === 0) return "&[]";
    const px = (s: string) => f32(parseFloat(s));
    const items = layers.map((l) => `${indent}    ShadowLayer { x: ${px(l.offsetX)}, y: ${px(l.offsetY)}, blur: ${px(l.blur)}, spread: ${px(l.spread)}, color: ${color(l.color)} },`);
    return ["&[", ...items, `${indent}]`].join("\n");
}

function themesFile(list: Theme[], set: TokenSet): string {
    const colorsOf = (t: Theme) => ({ ...t.colors, ...derivedColors(t, set) });
    const roles = Object.keys(colorsOf(list[0]));
    const levels = Object.keys(list[0].shadows);
    for (const t of list) {
        if (Object.keys(colorsOf(t)).join() !== roles.join()) throw new Error(`Theme ${t.id} has different color roles from ${list[0].id}.`);
        if (Object.keys(t.shadows).join() !== levels.join()) throw new Error(`Theme ${t.id} has different shadow levels from ${list[0].id}.`);
    }
    const constName = (t: Theme) => screaming(t.id.split("-"));
    const variants = (name: string, values: string[]) => [
        "#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]",
        `pub enum ${name} {`,
        ...values.map((v) => `    ${pascal(v)},`),
        "}",
        "",
    ];

    const body: string[] = [
        ...variants("Scheme", SCHEMES),
        ...variants("Style", [...new Set(list.map((t) => t.style))]),
        ...variants("Contrast", CONTRASTS),
        "#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]",
        "pub struct Colors {",
        ...roles.map((r) => `    pub ${field(r)}: Color,`),
        "}",
        "",
        "#[derive(Clone, Copy, Debug, PartialEq)]",
        "pub struct Shadows {",
        ...levels.map((l) => `    pub ${field(l)}: &'static [ShadowLayer],`),
        "}",
        "",
        "#[derive(Clone, Copy, Debug, PartialEq)]",
        "pub struct Theme {",
        "    pub id: &'static str,",
        "    pub scheme: Scheme,",
        "    pub style: Style,",
        "    pub contrast: Contrast,",
        "    pub translucent: bool,",
        "    pub ring_width: f32,",
        "    pub radius_scale: f32,",
        "    pub shadows_enabled: bool,",
        "    pub font_family: &'static str,",
        "    pub colors: Colors,",
        "    pub shadows: Shadows,",
        "}",
        "",
        "impl Theme {",
        "    pub const fn of(scheme: Scheme, style: Style, contrast: Contrast) -> &'static Theme {",
        "        match (scheme, style, contrast) {",
        ...list.map((t) => `            (Scheme::${pascal(t.scheme)}, Style::${pascal(t.style)}, Contrast::${pascal(t.contrast)}) => &${constName(t)},`),
        "        }",
        "    }",
        "}",
        "",
    ];

    for (const t of list) {
        const colors = colorsOf(t);
        body.push(
            `pub const ${constName(t)}: Theme = Theme {`,
            `    id: ${str(t.id)},`,
            `    scheme: Scheme::${pascal(t.scheme)},`,
            `    style: Style::${pascal(t.style)},`,
            `    contrast: Contrast::${pascal(t.contrast)},`,
            `    translucent: ${t.translucent},`,
            `    ring_width: ${f32(t.ringWidth)},`,
            `    radius_scale: ${f32(t.radiusScale)},`,
            `    shadows_enabled: ${t.shadowsEnabled},`,
            `    font_family: ${str(t.fontFamily[0])},`,
            "    colors: Colors {",
            ...roles.map((r) => `        ${field(r)}: ${color(colors[r])},`),
            "    },",
            "    shadows: Shadows {",
            ...levels.map((l) => `        ${field(l)}: ${shadowLayers(t.shadows[l], t.shadowsEnabled, "        ")},`),
            "    },",
            "};",
            "",
        );
    }
    body.push(`pub const ALL: [&Theme; ${list.length}] = [${list.map((t) => `&${constName(t)}`).join(", ")}];`);
    return file(["Color", "ShadowLayer"], body);
}

export function rustSources(set: TokenSet, themes: Theme[]): Record<string, string> {
    return {
        "mod.rs": ["pub mod foundation;", "pub mod primitives;", "pub mod themes;", "pub mod typography;", ""].join("\n"),
        "foundation.rs": foundation(set),
        "primitives.rs": primitives(set),
        "themes.rs": themesFile(themes, set),
        "typography.rs": typography(set),
    };
}

const PIXEL_FONT_SIZE = 10;

function launcherTheme(theme: Theme, name: string): string {
    const c = theme.colors;
    const pixel = theme.style === "pixel";
    const out: Record<string, unknown> = {
        name,
        radius_scale: theme.radiusScale,
        font: theme.fontFamily[0],
    };
    if (pixel) {
        out.mono_font = theme.fontFamily[0];
        out.pixel_font_size = PIXEL_FONT_SIZE;
        out.pixel_icons = true;
    }
    out.colors = {
        light: theme.scheme === "light",
        page: c["bg.page"],
        page_elevated: c["bg.chrome"],
        card: c["bg.surface"],
        component: c["bg.control"],
        border: c["border.subtle"],
        text: c["text.primary"],
        text_secondary: c["text.secondary"],
        accent: c["accent.solid"],
        danger: c["status.danger.text"],
        success: c["status.success.text"],
        warning: c["status.warning.text"],
        info: c["status.info.text"],
        border_control: c["border.control"],
        on_accent: c["accent.on-solid"],
        focus_ring: c["accent.ring"],
    };
    return JSON.stringify(out, null, 2) + "\n";
}

export function launcherThemes(themes: Theme[]): Record<string, string> {
    const out: Record<string, string> = {};
    for (const style of ["flat", "pixel"] as const) {
        for (const scheme of SCHEMES) {
            for (const contrast of CONTRASTS) {
                const id = themeId(scheme, style, contrast);
                const theme = themes.find((t) => t.id === id);
                if (!theme) throw new Error(`No theme ${id} for the launcher.`);
                const family = style === "pixel" ? "Minecraft" : "Polyfrosted";
                const name = [family, contrast === "high" ? "High Contrast" : undefined, pascal(scheme)].filter(Boolean).join(" ");
                const fileName = [style === "pixel" ? "minecraft" : undefined, scheme, contrast === "high" ? "hc" : undefined].filter(Boolean).join("-");
                out[`${fileName}.json`] = launcherTheme(theme, name);
            }
        }
    }
    return out;
}
