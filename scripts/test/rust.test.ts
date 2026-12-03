import assert from "node:assert/strict";
import { dirname, join } from "node:path";
import { test } from "node:test";
import { fileURLToPath } from "node:url";
import { composite, parseHex, toHex, toHex8, withAlpha } from "../lib/color.ts";
import { buildThemes, SCHEMES } from "../lib/themes.ts";
import { loadTokens, TokenSet } from "../lib/tokens.ts";
import { launcherThemes, rustSources } from "../emit/rust.ts";
import { resolvedJson } from "../emit/web.ts";
import type { Scheme, Theme } from "../lib/themes.ts";
import type { Token } from "../lib/tokens.ts";

const root = join(dirname(fileURLToPath(import.meta.url)), "..", "..");
const tokenDir = join(root, "tokens");
const baseFiles = ["color", "foundation", "typography", "contrast", "styles/polyglass", "styles/pixel"];
const base = baseFiles.flatMap((f) => loadTokens(join(tokenDir, `${f}.tokens.json`)));
const set = new TokenSet(base);
const roles = Object.fromEntries(SCHEMES.map((s) => [s, loadTokens(join(tokenDir, "themes", `${s}.tokens.json`))])) as Record<Scheme, Token[]>;
const schemeSets = Object.fromEntries(SCHEMES.map((s) => [s, new TokenSet(base, roles[s])])) as Record<Scheme, TokenSet>;
const themes = buildThemes(set, schemeSets, roles);
const resolved = JSON.parse(resolvedJson(themes, set, "test")) as { themes: Record<string, { colors: Record<string, string> }> };

const sources = rustSources(set, themes);
const launcher = launcherThemes(themes);
const themesRs = () => sources["themes.rs"] ?? "";
const constName = (id: string) => id.toUpperCase().replace(/-/g, "_");
const field = (role: string) => role.replace(/[.-]/g, "_");
const rgba = (hex: string) => {
    const digits = hex.slice(1).toUpperCase();
    return digits.length === 6 ? `${digits}FF` : digits;
};

function themeBlock(id: string): string {
    const match = new RegExp(`pub const ${constName(id)}: Theme = Theme \\{([\\s\\S]*?)\\n\\};`).exec(themesRs());
    assert.ok(match, `no const for theme ${id}`);
    return match[1];
}

function colorsOf(id: string): Record<string, string> {
    const block = /colors: Colors \{([\s\S]*?)\n {4}\},/.exec(themeBlock(id));
    assert.ok(block, `no colors block for ${id}`);
    return Object.fromEntries([...block[1].matchAll(/(\w+): Color::from_rgba\(0x([0-9A-F]{8})\)/g)].map((m) => [m[1], m[2]]));
}

function over(top: string, bottom: string): string {
    const t = parseHex(top);
    const b = parseHex(bottom);
    if (b.a >= 1) return toHex(composite(t, b));
    const a = t.a + b.a * (1 - t.a);
    const ch = (x: number, y: number) => (x * t.a + y * b.a * (1 - t.a)) / a;
    return toHex8({ r: ch(t.r, b.r), g: ch(t.g, b.g), b: ch(t.b, b.b), a });
}

function constValue(module: string, name: string): string {
    const body = new RegExp(`pub mod ${module} \\{([\\s\\S]*?)\\n\\}`).exec(Object.values(sources).join("\n"));
    assert.ok(body, `no module ${module}`);
    const value = new RegExp(`pub const ${name}: [^=]+= ([^;]+);`).exec(body[1]);
    assert.ok(value, `no const ${module}::${name}`);
    return value[1];
}

test("rust: writes the generated module files", () => {
    assert.deepEqual(Object.keys(sources).sort(), ["foundation.rs", "mod.rs", "primitives.rs", "themes.rs", "typography.rs"]);
    for (const name of ["foundation", "primitives", "themes", "typography"]) assert.match(sources["mod.rs"], new RegExp(`pub mod ${name};`));
});

test("rust: emits one Theme const per theme, all 12 in ALL and in Theme::of", () => {
    assert.equal(themes.length, 12);
    for (const theme of themes) {
        const block = themeBlock(theme.id);
        assert.match(block, new RegExp(`id: "${theme.id}",`));
        assert.match(block, new RegExp(`radius_scale: ${theme.radiusScale}\\.0,`));
        assert.match(themesRs(), new RegExp(`\\(Scheme::\\w+, Style::\\w+, Contrast::\\w+\\) => &${constName(theme.id)},`));
    }
    const all = /pub const ALL: \[&Theme; (\d+)\] = \[([^\]]+)\];/.exec(themesRs());
    assert.ok(all);
    assert.equal(all[1], "12");
    assert.deepEqual(all[2].split(",").map((s) => s.trim().replace("&", "")), themes.map((t) => constName(t.id)));
});

test("rust: theme colors match the resolved JSON for every role of every theme", () => {
    for (const theme of themes) {
        const colors = colorsOf(theme.id);
        for (const [role, hex] of Object.entries(resolved.themes[theme.id].colors)) {
            assert.equal(colors[field(role)], rgba(hex), `${theme.id} ${role}`);
        }
    }
    assert.equal(colorsOf("dark").bg_page, "11171CFF");
    assert.equal(colorsOf("light").bg_page, "D0D7F3FF");
});

test("rust: derived state colors come from the overlay tokens", () => {
    const disabled = set.number("opacity.disabled");
    for (const theme of themes) {
        const c = theme.colors;
        const got = colorsOf(theme.id);
        const expect: Record<string, string> = {
            accent_hover: over(c["state.fill-hover"], c["accent.solid"]),
            accent_pressed: over(c["state.fill-pressed"], c["accent.solid"]),
            bg_control_hover: over(c["state.hover"], c["bg.control"]),
            bg_control_pressed: over(c["state.pressed"], c["bg.control"]),
            bg_control_disabled: over(withAlpha(c["bg.control"], disabled), c["bg.page"]),
            text_secondary_hover: over(c["state.hover"], c["text.secondary"]),
            text_secondary_pressed: over(c["state.pressed"], c["text.secondary"]),
        };
        for (const s of ["danger", "success", "warning", "info"]) {
            expect[`status_${s}_hover`] = over(c["state.fill-hover"], c[`status.${s}.solid`]);
            expect[`status_${s}_pressed`] = over(c["state.fill-pressed"], c[`status.${s}.solid`]);
        }
        for (const [name, hex] of Object.entries(expect)) assert.equal(got[name], rgba(hex), `${theme.id} ${name}`);
    }
    assert.equal(colorsOf("dark").bg_control_hover, rgba(toHex(composite(parseHex("#D5DBFF14"), parseHex("#1A2229")))));
});

test("rust: shadows are data, and themes without shadows emit none", () => {
    const dark = themeBlock("dark");
    for (const level of ["raised", "dropdown", "dialog"]) {
        const layers = themes[0].shadows[level];
        const block = new RegExp(`${level}: &\\[([\\s\\S]*?)\\],`).exec(dark);
        assert.ok(block, `no ${level} shadow`);
        const emitted = [...block[1].matchAll(/ShadowLayer \{ x: ([\d.-]+), y: ([\d.-]+), blur: ([\d.-]+), spread: ([\d.-]+), color: Color::from_rgba\(0x([0-9A-F]{8})\) \}/g)];
        assert.equal(emitted.length, layers.length);
        emitted.forEach((m, i) => {
            assert.deepEqual(m.slice(1, 5).map(Number), [layers[i].offsetX, layers[i].offsetY, layers[i].blur, layers[i].spread].map(parseFloat));
            assert.equal(m[5], rgba(layers[i].color));
        });
    }
    for (const theme of themes.filter((t) => !t.shadowsEnabled)) {
        assert.match(themeBlock(theme.id), /raised: &\[\],\n\s+dropdown: &\[\],\n\s+dialog: &\[\],/);
    }
});

test("rust: foundation constants match the tokens", () => {
    assert.equal(constValue("space", "S8"), "8.0");
    assert.equal(constValue("radius", "MD"), "8.0");
    assert.equal(constValue("radius", "PILL"), "9999.0");
    assert.equal(constValue("layer", "TOOLTIP"), String(set.number("layer.tooltip")));
    assert.equal(constValue("opacity", "DISABLED"), "0.5");
    assert.equal(constValue("duration", "MODERATE_MS"), "240");
    assert.equal(constValue("duration", "EXIT_RATIO"), "0.75");
    assert.equal(constValue("easing", "STANDARD"), "CubicBezier { x1: 0.33, y1: 1.0, x2: 0.68, y2: 1.0 }");
    assert.equal(constValue("control", "MD"), "ControlSize { height: 32.0, padding_x: 16.0, icon: 16.0 }");
    assert.equal(constValue("family", "SANS"), '"Poppins"');
    assert.equal(constValue("family", "PIXEL"), '"Minecraft"');
    assert.equal(constValue("weight", "SEMIBOLD"), "600");
    assert.equal(constValue("type_scale", "BODY_LG"), "TypeRole { size: 16.0, line_height: 24.0, weight: 400, letter_spacing: 0.0 }");
    assert.match(sources["primitives.rs"], /^pub const ACCENT_DEFAULT: Color = Color::from_rgba\(0x405DFFFF\);$/m);
    assert.match(sources["primitives.rs"], /^pub const LIGHT_TEXT: Color = Color::from_rgba\(0x1B2236FF\);$/m);
    for (const t of set.under("layer")) assert.ok(set.number(t.path.join(".")) <= 16);
});

test("rust: output is deterministic", () => {
    assert.deepEqual(rustSources(set, themes), sources);
    assert.deepEqual(launcherThemes(themes), launcher);
});

const launcherKeys = ["light", "page", "page_elevated", "card", "component", "border", "text", "text_secondary", "accent", "danger", "success", "warning", "info", "border_control", "on_accent", "focus_ring"];

function launcherFile(name: string): { name: string; radius_scale: number; font: string; mono_font: string; pixel_font_size?: number; pixel_icons?: boolean; colors: Record<string, unknown> } {
    assert.ok(launcher[name], `no launcher file ${name}`);
    assert.ok(launcher[name].endsWith("}\n"));
    return JSON.parse(launcher[name]);
}

test("launcher: writes the built-in theme files with high-contrast twins", () => {
    assert.deepEqual(Object.keys(launcher).sort(), [
        "dark-hc.json",
        "dark.json",
        "light-hc.json",
        "light.json",
        "minecraft-dark-hc.json",
        "minecraft-dark.json",
        "minecraft-light-hc.json",
        "minecraft-light.json",
    ]);
});

test("launcher: files use the launcher's 8 keys plus the optional keys, from the right roles", () => {
    const pairs: [string, Theme][] = [
        ["dark.json", themes.find((t) => t.id === "dark")!],
        ["light.json", themes.find((t) => t.id === "light")!],
        ["minecraft-dark.json", themes.find((t) => t.id === "dark-pixel")!],
        ["minecraft-light.json", themes.find((t) => t.id === "light-pixel")!],
        ["dark-hc.json", themes.find((t) => t.id === "dark-hc")!],
        ["minecraft-light-hc.json", themes.find((t) => t.id === "light-pixel-hc")!],
    ];
    for (const [name, theme] of pairs) {
        const file = launcherFile(name);
        const c = theme.colors;
        assert.deepEqual(Object.keys(file.colors), launcherKeys, name);
        assert.deepEqual(file.colors, {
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
        }, name);
        for (const v of Object.values(file.colors)) if (typeof v === "string") assert.match(v, /^#[0-9A-F]{6}([0-9A-F]{2})?$/);
    }
    assert.equal(launcherFile("dark.json").colors.page, "#11171C");
    assert.equal(launcherFile("light.json").colors.page, "#D0D7F3");
});

test("launcher: names pair dark and light by family, and pixel files carry the Minecraft settings", () => {
    assert.equal(launcherFile("dark.json").name, "Polyfrosted Dark");
    assert.equal(launcherFile("light.json").name, "Polyfrosted Light");
    assert.equal(launcherFile("minecraft-dark.json").name, "Minecraft Dark");
    assert.equal(launcherFile("minecraft-light-hc.json").name, "Minecraft High Contrast Light");
    assert.equal(launcherFile("dark-hc.json").name, "Polyfrosted High Contrast Dark");

    const flat = launcherFile("dark.json");
    assert.deepEqual(Object.keys(flat), ["name", "radius_scale", "font", "colors"]);
    assert.equal(flat.radius_scale, 1);
    assert.equal(flat.font, "Poppins");

    const pixel = launcherFile("minecraft-dark.json");
    assert.deepEqual(Object.keys(pixel), ["name", "radius_scale", "font", "mono_font", "pixel_font_size", "pixel_icons", "colors"]);
    assert.equal(pixel.radius_scale, 0);
    assert.equal(pixel.font, "Minecraft");
    assert.equal(pixel.mono_font, "Minecraft");
    assert.equal(pixel.pixel_icons, true);
    assert.ok((pixel.pixel_font_size ?? 0) > 0);
    assert.match(launcher["dark.json"], /^\{\n {2}"name"/);
});
