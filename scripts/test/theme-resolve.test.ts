import assert from "node:assert/strict";
import { dirname, join } from "node:path";
import { test } from "node:test";
import { fileURLToPath } from "node:url";
import { deflateSync } from "node:zlib";
import { themeCases } from "../emit/theme.ts";
import { runChecks } from "../lib/checks.ts";
import { blackOrWhite, fillForLabel, flatten, mixOklch, normalizeHex, parseHex, ratio, readable, withAlpha } from "../lib/color.ts";
import { contrastReport, importOc1, loadThemeContext, resolveTheme } from "../lib/theme.ts";
import type { ThemeFile } from "../lib/theme.ts";
import { BACKGROUNDS, STATUSES } from "../lib/themes.ts";

const root = join(dirname(fileURLToPath(import.meta.url)), "..", "..");
const ctx = loadThemeContext(root);
const mix = (a: string, b: string, t: number) => mixOklch(a, b, t, ctx.rules.color.achromaticChroma);
const builtIn = (id: string) => ctx.themes.find((t) => t.id === id)!;

function theme(over: Partial<ThemeFile> = {}): ThemeFile {
    return { format: 1, id: "test", name: "Test", style: "polyfrost", mode: "dark", ...over } as ThemeFile;
}

function changed(before: Record<string, string>, after: Record<string, string>): string[] {
    return Object.keys(after).filter((k) => before[k] !== after[k]).sort();
}

const REREAD = ["text.primary", "text.secondary", "text.link", "border.control", "accent.ring", ...STATUSES.map((s) => `status.${s}.text`)];

const bases: [ThemeFile["style"], ThemeFile["mode"], string][] = [
    ["polyfrost", "dark", "dark"],
    ["polyfrost", "light", "light"],
    ["polyglass", "dark", "dark-glass"],
    ["polyglass", "light", "light-glass"],
    ["pixel", "dark", "dark-pixel"],
    ["pixel", "light", "light-pixel"],
];

test("a theme with nothing set is its built-in base, unchanged", () => {
    for (const [style, mode, id] of bases) {
        const resolved = resolveTheme(theme({ style, mode }), ctx);
        const base = builtIn(id);
        assert.deepEqual(resolved.colors, base.colors, id);
        assert.equal(resolved.radiusScale, base.radiusScale);
        assert.equal(resolved.ringWidth, base.ringWidth);
        assert.equal(resolved.contrast, "normal");
    }
});

test("an invalid theme is not resolved", () => {
    assert.throws(() => resolveTheme(theme({ id: "dark" }), ctx), /id/);
    assert.throws(() => resolveTheme({ ...theme(), seeds: { accent: "blue" } } as ThemeFile, ctx), /seeds\.accent/);
});

test("background sets the page and mixes the well toward black or white", () => {
    for (const [mode, id, end] of [["dark", "dark", "#000000"], ["light", "light", "#FFFFFF"]] as const) {
        const seeds = { background: "#20304a" };
        const resolved = resolveTheme(theme({ mode, seeds }), ctx);
        assert.equal(resolved.colors["bg.page"], "#20304A");
        assert.equal(resolved.colors["bg.well"], mix("#20304A", end, 0.04));
        assert.deepEqual(changed(builtIn(id).colors, resolved.colors).filter((k) => !REREAD.includes(k)), ["bg.page", "bg.well"]);
    }
});

test("surface sets the surface, chrome, control and overlay", () => {
    const base = builtIn("dark").colors;
    const alone = resolveTheme(theme({ seeds: { surface: "#202833" } }), ctx).colors;
    assert.equal(alone["bg.surface"], "#202833");
    assert.equal(alone["bg.chrome"], mix(base["bg.page"], "#202833", 0.25));
    assert.equal(alone["bg.control"], mix("#202833", base["text.primary"], 0.06));
    assert.equal(alone["bg.overlay"], mix("#202833", base["text.primary"], 0.03));
    assert.deepEqual(changed(base, alone).filter((k) => !REREAD.includes(k)), ["bg.chrome", "bg.control", "bg.overlay", "bg.surface"]);

    const all = resolveTheme(theme({ seeds: { background: "#101010", surface: "#202833", text: "#F0F0F0" } }), ctx).colors;
    assert.equal(all["bg.chrome"], mix("#101010", "#202833", 0.25));
    assert.equal(all["bg.control"], mix("#202833", "#F0F0F0", 0.06));
    assert.equal(all["bg.overlay"], mix("#202833", "#F0F0F0", 0.03));
});

test("text sets the text colors and the state overlays at the base alphas", () => {
    for (const id of ["dark", "light-glass"]) {
        const base = builtIn(id);
        const style = id === "dark" ? "polyfrost" : "polyglass";
        const resolved = resolveTheme(theme({ style, mode: base.scheme, seeds: { text: "#E6E9EF" } }), ctx).colors;
        assert.equal(resolved["text.primary"], "#E6E9EF");
        assert.equal(resolved["text.secondary"], mix("#E6E9EF", base.colors["bg.page"].slice(0, 7), 0.35));
        assert.equal(resolved["text.disabled"], mix("#E6E9EF", base.colors["bg.page"].slice(0, 7), 0.6));
        for (const key of ["state.fill-hover", "state.fill-pressed"]) assert.equal(resolved[key], base.colors[key], key);
        for (const key of ["state.hover", "state.pressed"]) {
            assert.equal(resolved[key], withAlpha("#E6E9EF", parseHex(base.colors[key]).a), key);
            assert.equal(resolved[key].slice(7), base.colors[key].slice(7), `${key} alpha`);
        }
        assert.deepEqual(changed(base.colors, resolved), ["state.hover", "state.pressed", "text.disabled", "text.primary", "text.secondary"]);
    }
});

test("text-secondary wins over the mixed secondary text", () => {
    const resolved = resolveTheme(theme({ seeds: { text: "#E6E9EF", "text-secondary": "#9AA0B0" } }), ctx).colors;
    assert.equal(resolved["text.secondary"], "#9AA0B0");
    const alone = resolveTheme(theme({ seeds: { "text-secondary": "#9AA0B0" } }), ctx).colors;
    assert.deepEqual(changed(builtIn("dark").colors, alone), ["text.secondary"]);
});

test("border sets the subtle border and mixes the control border toward text", () => {
    const base = builtIn("dark").colors;
    const resolved = resolveTheme(theme({ seeds: { border: "#2A3140" } }), ctx).colors;
    assert.equal(resolved["border.subtle"], "#2A3140");
    assert.equal(resolved["border.control"], readable(mix("#2A3140", base["text.primary"], 0.3), BACKGROUNDS.map((k) => base[k]), 3, ctx.rules.color.readableStep));
    for (const bg of BACKGROUNDS) assert.ok(ratio(resolved["border.control"], base[bg]) >= 3, `border.control on ${bg}`);
    assert.deepEqual(changed(base, resolved), ["border.control", "border.subtle"]);
    const light = resolveTheme(theme({ mode: "light", seeds: { border: "#D5D9E0", text: "#15181E", background: "#F4F5F8" } }), ctx).colors;
    for (const bg of BACKGROUNDS) assert.ok(ratio(light["border.control"], light[bg]) >= 3, `light border.control on ${bg}`);
});

test("accent sets the fill, label, ring, selected border and link", () => {
    for (const [mode, id] of [["dark", "dark"], ["light", "light"]] as const) {
        const base = builtIn(id).colors;
        for (const accent of ["#4C8DFF", "#FFD400", "#1B2A8F"]) {
            const resolved = resolveTheme(theme({ mode, seeds: { accent } }), ctx).colors;
            assert.equal(resolved["accent.solid"], accent);
            assert.equal(resolved["border.selected"], accent);
            const fills = [accent, flatten(base["state.fill-hover"], accent), flatten(base["state.fill-pressed"], accent)];
            assert.equal(resolved["accent.on-solid"], blackOrWhite(fills));
            assert.ok(ratio(resolved["accent.ring"], base["bg.page"]) >= 3, `${mode} ${accent} ring`);
            for (const bg of BACKGROUNDS) assert.ok(ratio(resolved["text.link"], base[bg]) >= 4.5, `${mode} ${accent} link on ${bg}`);
            const accentKeys = ["accent.solid", "accent.on-solid", "accent.ring", "border.selected", "text.link"];
            assert.ok(changed(base, resolved).every((k) => accentKeys.includes(k)));
        }
    }
});

test("accent rings and links are measured against the seeded page and surface", () => {
    const resolved = resolveTheme(theme({ mode: "light", seeds: { background: "#0A0A0A", surface: "#141414", accent: "#2630D4" } }), ctx).colors;
    assert.ok(ratio(resolved["accent.ring"], "#0A0A0A") >= 3);
    assert.ok(ratio(resolved["text.link"], "#141414") >= 4.5);
});

test("the pixel style keeps its own focus ring when the accent is seeded", () => {
    for (const [mode, id] of [["dark", "dark-pixel"], ["light", "light-pixel"]] as const) {
        const resolved = resolveTheme(theme({ style: "pixel", mode, seeds: { accent: "#3C8527" } }), ctx).colors;
        assert.equal(resolved["accent.ring"], builtIn(id).colors["accent.ring"]);
        assert.equal(resolved["border.selected"], "#3C8527");
        assert.equal(resolved["accent.solid"], "#3C8527");
    }
});

test("the link reads at 4.5:1 on every background, even when the backgrounds are seeded", () => {
    const resolved = resolveTheme(theme({ mode: "light", seeds: { background: "#D0D7F3", surface: "#FFFFFF", accent: "#4C8DFF" } }), ctx).colors;
    for (const bg of BACKGROUNDS) assert.ok(ratio(resolved["text.link"], resolved[bg]) >= 4.5, `link on ${bg}: ${ratio(resolved["text.link"], resolved[bg])}`);
});

test("a seeded accent label reads on the hovered and pressed fill too", () => {
    const resolved = resolveTheme(theme({ mode: "light", seeds: { accent: "#2563EB" } }), ctx).colors;
    assert.equal(resolved["accent.on-solid"], "#FFFFFF");
});

test("a fill no label reads on moves until one does, and only the fill moves", () => {
    for (const [mode, seeds, fill] of [["light", { accent: "#2F6BFF" }, "accent"], ["dark", { danger: "#E5484D" }, "status.danger"]] as const) {
        const base = builtIn(mode).colors;
        const resolved = resolveTheme(theme({ mode, seeds }), ctx).colors;
        const seed = Object.values(seeds)[0];
        const solid = resolved[`${fill}.solid`];
        assert.equal(solid, fillForLabel(seed, [base["state.fill-hover"], base["state.fill-pressed"]], 4.5, ctx.rules.color.readableStep));
        assert.notEqual(solid, seed);
        const states = [solid, flatten(base["state.fill-hover"], solid), flatten(base["state.fill-pressed"], solid)];
        assert.equal(resolved[`${fill}.on-solid`], blackOrWhite(states));
        for (const s of states) assert.ok(ratio(resolved[`${fill}.on-solid`], s) >= 4.5, `${fill} label on ${s}`);
        if (fill === "accent") assert.equal(resolved["border.selected"], seed);
        else assert.equal(resolved[`${fill}.subtle`], withAlpha(seed, 0.16));
    }
});

test("status text reads at 4.5:1 on every seeded background", () => {
    const resolved = resolveTheme(theme({ mode: "light", seeds: { background: "#C8CFE6", surface: "#FFFFFF", warning: "#F5A524" } }), ctx).colors;
    for (const bg of BACKGROUNDS) assert.ok(ratio(resolved["status.warning.text"], resolved[bg]) >= 4.5, `warning text on ${bg}`);
});

test("base text, links, borders and rings stay readable when only the backgrounds are seeded", () => {
    for (const [style, mode, id] of bases.filter(([s]) => s !== "polyglass")) {
        for (const seeds of [{ surface: "#2B2B2B", background: "#1E1E1E" }, { surface: "#A0A0A8" }, { background: "#3A3F4A" }]) {
            const c = resolveTheme(theme({ style, mode, seeds }), ctx).colors;
            const base = builtIn(id).colors;
            const bgs = BACKGROUNDS.map((k) => c[k]);
            const reads = (key: string, on: string[], target: number) => {
                if (readable(base[key], on, target, ctx.rules.color.readableStep) === undefined) return assert.equal(c[key], base[key], `${key} fallback`);
                for (const bg of on) assert.ok(ratio(c[key], bg) >= target, `${id} ${JSON.stringify(seeds)} ${key} on ${bg}: ${ratio(c[key], bg).toFixed(2)}`);
            };
            reads("text.primary", bgs, 7);
            reads("text.secondary", bgs, 4.5);
            reads("text.link", bgs, 4.5);
            reads("border.control", bgs, 3);
            for (const s of STATUSES) reads(`status.${s}.text`, [flatten(c[`status.${s}.subtle`], c["bg.surface"]), ...bgs], 4.5);
            if (style === "pixel") assert.equal(c["accent.ring"], base["accent.ring"]);
            else reads("accent.ring", [c["bg.page"]], 3);
            for (const key of ["accent.solid", "accent.on-solid", "state.fill-hover", "scrim", ...STATUSES.flatMap((s) => [`status.${s}.solid`, `status.${s}.on-solid`, `status.${s}.subtle`])]) {
                assert.equal(c[key], base[key], `${key} changed`);
            }
        }
    }
    const minecraft = resolveTheme(theme({ style: "pixel", seeds: { background: "#1E1E1E", surface: "#2B2B2B" } }), ctx).colors;
    assert.notEqual(minecraft["status.warning.text"], builtIn("dark-pixel").colors["status.warning.text"]);
    assert.ok(ratio(minecraft["status.warning.text"], flatten(minecraft["status.warning.subtle"], "#2B2B2B")) >= 4.5);
});

test("seeded text, links and borders are not pushed again", () => {
    const resolved = resolveTheme(theme({ seeds: { surface: "#A0A0A8", text: "#C0C0C0", accent: "#4C8DFF" } }), ctx).colors;
    assert.equal(resolved["text.primary"], "#C0C0C0");
    assert.equal(resolved["text.link"], readable("#4C8DFF", BACKGROUNDS.map((k) => resolved[k]), 4.5, ctx.rules.color.readableStep) ?? builtIn("dark").colors["text.link"]);
});

test("each status seed sets its whole group", () => {
    for (const s of STATUSES) {
        const base = builtIn("dark").colors;
        const seed = "#C0392B";
        const resolved = resolveTheme(theme({ seeds: { [s]: seed } }), ctx).colors;
        assert.equal(resolved[`status.${s}.solid`], seed);
        assert.equal(resolved[`status.${s}.on-solid`], blackOrWhite([seed, flatten(base["state.fill-hover"], seed), flatten(base["state.fill-pressed"], seed)]));
        for (const bg of BACKGROUNDS) assert.ok(ratio(resolved[`status.${s}.text`], base[bg]) >= 4.5, `${s} text on ${bg}`);
        assert.ok(ratio(resolved[`status.${s}.text`], flatten(resolved[`status.${s}.subtle`], base["bg.surface"])) >= 4.5, `${s} text on its subtle fill`);
        assert.equal(resolved[`status.${s}.subtle`], "#C0392B29");
        assert.equal(resolved[`status.${s}.border`], "#C0392B66");
        assert.ok(changed(base, resolved).every((k) => k.startsWith(`status.${s}.`)), s);
    }
});

test("readable-on falls back to the base value when the target can't be met", () => {
    const base = builtIn("dark").colors;
    const resolved = resolveTheme(theme({ seeds: { accent: "#405DFF26", danger: "#D9363720" } }), ctx).colors;
    assert.equal(resolved["accent.solid"], "#405DFF26");
    assert.equal(resolved["accent.ring"], base["accent.ring"]);
    assert.equal(resolved["text.link"], base["text.link"]);
    assert.equal(resolved["status.danger.text"], base["status.danger.text"]);
});

test("seeds left out, the scrim and the shadow color keep the base values", () => {
    const seeds = Object.fromEntries(Object.keys(ctx.rules.seeds).map((s, i) => [s, `#${(0x203040 + i * 0x0a0a0a).toString(16).toUpperCase()}`]));
    for (const [style, mode, id] of bases) {
        const resolved = resolveTheme(theme({ style, mode, seeds }), ctx).colors;
        assert.equal(resolved.scrim, builtIn(id).colors.scrim);
        assert.equal(resolved["shadow.color"], builtIn(id).colors["shadow.color"]);
    }
    const some = resolveTheme(theme({ seeds: { background: "#101010" } }), ctx).colors;
    assert.equal(some["text.primary"], builtIn("dark").colors["text.primary"]);
});

test("tokens are applied after seeds and always win", () => {
    const resolved = resolveTheme(theme({ seeds: { accent: "#4C8DFF" }, tokens: { "accent.solid": "#ff0000ff", "border.subtle": "#ffffff14", scrim: "#00000080" } }), ctx).colors;
    assert.equal(resolved["accent.solid"], "#FF0000");
    assert.equal(resolved["border.selected"], "#4C8DFF");
    assert.equal(resolved["border.subtle"], "#FFFFFF14");
    assert.equal(resolved.scrim, "#00000080");
});

test("shape and glass", () => {
    assert.equal(resolveTheme(theme({ shape: { "radius-scale": 0.5 } }), ctx).radiusScale, 0.5);
    assert.equal(resolveTheme(theme(), ctx).radiusScale, 1);
    assert.equal(resolveTheme(theme({ style: "pixel" }), ctx).radiusScale, 0);
    assert.equal(resolveTheme(theme({ style: "pixel", shape: { "radius-scale": 1 } }), ctx).radiusScale, 1);
    assert.equal(resolveTheme(theme({ style: "polyglass", glass: 60 }), ctx).glass, 60);
    assert.equal(resolveTheme(theme({ style: "polyglass" }), ctx).glass, null);
    assert.equal(resolveTheme(theme({ style: "polyfrost", glass: 60 }), ctx).glass, 0);
    assert.equal(resolveTheme(theme({ style: "polyglass", glass: 60 }), ctx).translucent, true);
    assert.equal(resolveTheme(theme({ style: "polyglass", glass: 0 }), ctx).translucent, false);
    const fonts = { sans: { family: "Inter" } };
    assert.deepEqual(resolveTheme(theme({ fonts }), ctx).fonts, fonts);
});

const alphaByte = (hex: string) => Math.round(parseHex(hex).a * 255);
const glassBases = bases.filter(([s]) => s === "polyglass");

test("the rules data scales every background token for PolyGlass from a reference of 100", () => {
    assert.deepEqual(ctx.rules.glass, {
        styles: ["polyglass"],
        reference: 100,
        tokens: BACKGROUNDS,
        baseAlpha: { background: ["bg.page", "bg.well"], surface: ["bg.surface", "bg.chrome", "bg.control", "bg.overlay"] },
    });
});

test("a PolyGlass theme without glass is the same as glass 100 and the built-in theme", () => {
    for (const [style, mode, id] of glassBases) {
        const missing = resolveTheme(theme({ style, mode }), ctx);
        const full = resolveTheme(theme({ style, mode, glass: 100 }), ctx);
        assert.deepEqual(missing.colors, builtIn(id).colors, id);
        assert.deepEqual(full.colors, missing.colors, id);
    }
});

test("glass 50 halves the transparency of each translucent background", () => {
    assert.equal(resolveTheme(theme({ style: "polyglass", glass: 50 }), ctx).colors["bg.page"], "#16181DC6");
    for (const [style, mode, id] of glassBases) {
        const base = builtIn(id).colors;
        const half = resolveTheme(theme({ style, mode, glass: 50 }), ctx).colors;
        for (const key of BACKGROUNDS) {
            assert.ok(alphaByte(base[key]) < 255, `${id} ${key} is translucent`);
            assert.equal(half[key].slice(0, 7), base[key].slice(0, 7), `${id} ${key} color`);
            assert.equal(alphaByte(half[key]), Math.round(255 - (255 - alphaByte(base[key])) * 0.5), `${id} ${key} alpha`);
        }
        assert.deepEqual(changed(base, half), [...BACKGROUNDS].sort(), id);
    }
});

test("glass 0 makes the translucent backgrounds opaque", () => {
    for (const [style, mode, id] of glassBases) {
        const base = builtIn(id).colors;
        const solid = resolveTheme(theme({ style, mode, glass: 0 }), ctx);
        for (const key of BACKGROUNDS) assert.equal(solid.colors[key], base[key].slice(0, 7), `${id} ${key}`);
        assert.deepEqual(changed(base, solid.colors), [...BACKGROUNDS].sort(), id);
        assert.equal(solid.translucent, false);
    }
});

test("glass scales translucent token overrides and leaves opaque backgrounds alone", () => {
    const tokens = { "bg.surface": "#20232A80", "bg.overlay": "#16181D" };
    const resolved = resolveTheme(theme({ style: "polyglass", tokens, glass: 30 }), ctx).colors;
    assert.equal(resolved["bg.surface"], "#20232AD9");
    assert.equal(resolved["bg.overlay"], "#16181D");
    const opaqueSeeds = { background: "#0E1116FF", surface: "#171B22FF", text: "#E6E9EF" };
    const seeded = resolveTheme(theme({ style: "polyglass", seeds: opaqueSeeds, glass: 20 }), ctx).colors;
    for (const key of BACKGROUNDS) assert.equal(alphaByte(seeded[key]), 255, key);
    assert.deepEqual(seeded, resolveTheme(theme({ style: "polyglass", seeds: opaqueSeeds }), ctx).colors);
});

test("on PolyGlass, background and surface seeds without alpha take the base alpha of each background they set", () => {
    for (const [style, mode, id] of glassBases) {
        const base = builtIn(id).colors;
        const resolved = resolveTheme(theme({ style, mode, seeds: { background: "#0E1116", surface: "#171B22", text: "#E6E9EF" } }), ctx).colors;
        assert.equal(resolved["bg.page"], "#0E1116" + base["bg.page"].slice(7), id);
        assert.equal(resolved["bg.surface"], "#171B22" + base["bg.surface"].slice(7), id);
        for (const key of BACKGROUNDS) assert.equal(alphaByte(resolved[key]), alphaByte(base[key]), `${id} ${key}`);
    }
    const background = resolveTheme(theme({ style: "polyglass", seeds: { background: "#0E1116" } }), ctx).colors;
    assert.equal(background["bg.page"], "#0E11168C");
    assert.equal(alphaByte(background["bg.well"]), 0x8c);
    const half = resolveTheme(theme({ style: "polyglass", seeds: { background: "#0E1116" }, glass: 50 }), ctx).colors;
    assert.equal(half["bg.page"], "#0E1116C6");
});

test("on PolyGlass, background and surface seeds with alpha keep their own", () => {
    const resolved = resolveTheme(theme({ style: "polyglass", seeds: { background: "#0E1116CC", surface: "#171B22FF", text: "#E6E9EF" } }), ctx).colors;
    assert.equal(resolved["bg.page"], "#0E1116CC");
    assert.equal(resolved["bg.surface"], "#171B22");
    assert.equal(alphaByte(resolved["bg.control"]), 255);
    assert.equal(alphaByte(resolved["bg.overlay"]), 255);
    const mixed = resolveTheme(theme({ style: "polyglass", seeds: { background: "#0E1116", surface: "#171B2280" } }), ctx).colors;
    assert.equal(mixed["bg.page"], "#0E11168C");
    assert.equal(mixed["bg.surface"], "#171B2280");
});

test("the alpha of seeded PolyGlass backgrounds changes only the backgrounds", () => {
    for (const [style, mode] of glassBases) {
        const seeds = { ...{ background: "#0E1116", surface: "#171B22", accent: "#4C8DFF", danger: "#D93637" }, ...(mode === "light" ? { background: "#F4F5F8", surface: "#FFFFFF" } : {}) };
        const opaque = Object.fromEntries(Object.entries(seeds).map(([k, v]) => [k, k === "background" || k === "surface" ? `${v}FF` : v]));
        for (const highContrast of [false, true]) {
            const rgb = resolveTheme(theme({ style, mode, seeds }), ctx, { highContrast }).colors;
            const rgba = resolveTheme(theme({ style, mode, seeds: opaque }), ctx, { highContrast }).colors;
            assert.deepEqual(changed(rgba, rgb), highContrast ? [] : [...BACKGROUNDS].sort(), `${mode} ${highContrast}`);
        }
    }
});

test("on PolyGlass, every background a seed with alpha sets takes that alpha before glass", () => {
    for (const [style, mode] of glassBases) {
        const resolved = resolveTheme(theme({ style, mode, seeds: { background: "#0E1116CC", surface: "#171B2280", text: "#E6E9EF" } }), ctx).colors;
        for (const key of ctx.rules.glass.baseAlpha.background) assert.equal(alphaByte(resolved[key]), 0xcc, `${mode} ${key}`);
        for (const key of ctx.rules.glass.baseAlpha.surface) assert.equal(alphaByte(resolved[key]), 0x80, `${mode} ${key}`);
        const half = resolveTheme(theme({ style, mode, seeds: { surface: "#171B2280" }, glass: 50 }), ctx).colors;
        for (const key of ctx.rules.glass.baseAlpha.surface) assert.equal(alphaByte(half[key]), 0xc0, `${mode} ${key} at glass 50`);
    }
});

test("on PolyGlass, text made from the background is opaque whether the background is seeded or not", () => {
    for (const [style, mode] of glassBases) {
        for (const seeds of [{ text: "#FFFFFF" }, { text: "#FFFFFF", background: "#0E1116CC" }, { text: "#FFFFFF", background: "#0E1116" }]) {
            const resolved = resolveTheme(theme({ style, mode, seeds }), ctx).colors;
            for (const key of ["text.secondary", "text.disabled"]) assert.equal(alphaByte(resolved[key]), 255, `${mode} ${JSON.stringify(seeds)} ${key}`);
        }
    }
});

test("a translucent text seed keeps the base alpha of the state overlays", () => {
    for (const [style, mode, id] of bases) {
        const base = builtIn(id).colors;
        const resolved = resolveTheme(theme({ style, mode, seeds: { text: "#FFFFFF80" } }), ctx).colors;
        assert.equal(resolved["text.primary"], "#FFFFFF80");
        for (const key of ["state.hover", "state.pressed"]) assert.equal(alphaByte(resolved[key]), alphaByte(base[key]), `${id} ${key}`);
    }
});

test("background and surface seeds outside PolyGlass stay as written", () => {
    for (const [style, mode] of bases.filter(([s]) => s !== "polyglass")) {
        const resolved = resolveTheme(theme({ style, mode, seeds: { background: "#0E1116", surface: "#171B22" } }), ctx).colors;
        assert.equal(resolved["bg.page"], "#0E1116");
        assert.equal(resolved["bg.surface"], "#171B22");
    }
});

test("an OC1 PolyGlass import stays translucent", () => {
    const value = { v: 1, name: "Ocean", base: "polyglass", light: false, c: { bg: "#FF0E1116", surface: "#FF171B22", text: "#FFE6E9EF", text2: "#B3E6E9EF", border: "#1FFFFFFF" }, corners: "soft", glass: 40 };
    const code = "OC1." + deflateSync(Buffer.from(JSON.stringify(value), "utf8")).toString("base64url");
    const resolved = resolveTheme(importOc1(code, "ocean", ctx), ctx).colors;
    for (const key of BACKGROUNDS) assert.ok(alphaByte(resolved[key]) < 255, key);
    assert.equal(resolved["bg.page"], "#0E1116D1");
});

test("glass changes nothing outside PolyGlass", () => {
    const tokens = { "bg.surface": "#20232A80" };
    for (const [style, mode] of bases.filter(([s]) => s !== "polyglass")) {
        const missing = resolveTheme(theme({ style, mode, tokens }), ctx).colors;
        for (const glass of [0, 50]) assert.deepEqual(resolveTheme(theme({ style, mode, tokens, glass }), ctx).colors, missing, `${style} ${mode} ${glass}`);
        assert.equal(missing["bg.surface"], "#20232A80");
    }
});

test("high contrast uses opaque backgrounds, the same as glass 0", () => {
    for (const [style, mode] of glassBases) {
        for (const glass of [undefined, 50, 100]) {
            const file = theme(glass === undefined ? { style, mode } : { style, mode, glass });
            const hc = resolveTheme(file, ctx, { highContrast: true }).colors;
            const solid = resolveTheme(theme({ style, mode, glass: 0 }), ctx).colors;
            for (const key of BACKGROUNDS) {
                assert.equal(alphaByte(hc[key]), 255, `${mode} ${glass} ${key} opaque`);
                assert.equal(hc[key], solid[key], `${mode} ${glass} ${key}`);
            }
        }
    }
});

test("high contrast off changes nothing", () => {
    const file = theme({ seeds: { background: "#1A1A1A", text: "#A0A0A0" } });
    assert.deepEqual(resolveTheme(file, ctx, { highContrast: false }), resolveTheme(file, ctx));
});

test("high contrast derives readable text, borders, ring width and turns glass off", () => {
    const ringHc = ctx.set.dimension("focus.ring-high-contrast");
    for (const [style, mode] of bases) {
        const file = theme(style === "polyglass" ? { style, mode, glass: 80 } : { style, mode });
        const normal = resolveTheme(file, ctx);
        const hc = resolveTheme(file, ctx, { highContrast: true });
        const c = hc.colors;
        const bgs = BACKGROUNDS.map((k) => c[k]);
        for (const key of ["text.primary", "text.secondary", "text.link"]) {
            for (const bg of bgs) assert.ok(ratio(c[key], bg) >= 7, `${style} ${mode} ${key} on ${bg}: ${ratio(c[key], bg)}`);
        }
        for (const s of STATUSES) {
            const subtle = flatten(c[`status.${s}.subtle`], c["bg.surface"]);
            for (const bg of [subtle, ...bgs]) assert.ok(ratio(c[`status.${s}.text`], bg) >= 7, `${style} ${mode} ${s} text`);
        }
        for (const bg of bgs) assert.ok(ratio(c["border.control"], bg) >= 3, `${style} ${mode} border.control`);
        for (const bg of [c["bg.surface"], c["bg.control"]]) assert.ok(ratio(c["border.subtle"], bg) >= 3, `${style} ${mode} border.subtle`);
        for (const key of ["border.selected", "accent.ring"]) {
            for (const bg of [c["bg.page"], c["bg.surface"]]) assert.ok(ratio(c[key], bg) >= 3, `${style} ${mode} ${key}`);
        }
        for (const fill of ["accent", ...STATUSES.map((x) => `status.${x}`)]) {
            assert.ok(ratio(c[`${fill}.on-solid`], c[`${fill}.solid`]) >= 7, `${style} ${mode} ${fill} label: ${ratio(c[`${fill}.on-solid`], c[`${fill}.solid`])}`);
        }
        if (style === "pixel") assert.equal(c["accent.ring"], normal.colors["accent.ring"]);
        assert.equal(hc.ringWidth, ringHc);
        assert.equal(hc.glass, 0);
        assert.equal(hc.translucent, false);
        assert.equal(hc.contrast, "high");
        const opaque = style === "polyglass" ? resolveTheme({ ...file, glass: 0 }, ctx) : normal;
        for (const key of BACKGROUNDS) assert.equal(c[key], opaque.colors[key]);
    }
});

test("high contrast falls back to the base value when 7:1 can't be met", () => {
    const resolved = resolveTheme(theme({ seeds: { background: "#767676", surface: "#767676", text: "#FFFFFF" } }), ctx, { highContrast: true });
    assert.equal(resolved.colors["text.primary"], builtIn("dark").colors["text.primary"]);
});

test("high contrast moves backgrounds no text reads on until the text reaches 7:1", () => {
    for (const [style, mode] of bases) {
        for (const seeds of [{ background: "#767676", surface: "#767676" }, { background: "#767676", surface: "#767676", text: "#FFFFFF" }, { background: "#777777", surface: "#757575", text: "#808080" }]) {
            const c = resolveTheme(theme({ style, mode, seeds }), ctx, { highContrast: true }).colors;
            const bgs = BACKGROUNDS.map((k) => c[k]);
            for (const key of ["text.primary", "text.secondary", "text.link"]) {
                for (const bg of bgs) assert.ok(ratio(c[key], bg) >= 7, `${style} ${mode} ${JSON.stringify(seeds)} ${key} on ${bg}: ${ratio(c[key], bg)}`);
            }
            for (const s of STATUSES) for (const bg of bgs) assert.ok(ratio(c[`status.${s}.text`], bg) >= 7, `${style} ${mode} ${s} text on ${bg}`);
            for (const bg of bgs) assert.ok(ratio(c["border.control"], bg) >= 3, `${style} ${mode} border.control on ${bg}`);
        }
    }
});

test("high contrast leaves backgrounds alone when the text already reads on them", () => {
    for (const [style, mode] of bases) {
        const file = theme({ style, mode, seeds: { background: mode === "dark" ? "#0E1116" : "#F4F5F8", surface: mode === "dark" ? "#171B22" : "#FFFFFF" } });
        const hc = resolveTheme(file, ctx, { highContrast: true }).colors;
        const solid = resolveTheme(style === "polyglass" ? { ...file, glass: 0 } : file, ctx).colors;
        for (const key of BACKGROUNDS) assert.equal(hc[key], solid[key], `${style} ${mode} ${key}`);
    }
});

test("a custom high-contrast object goes on top of the derived colors", () => {
    const file = theme({ seeds: { text: "#A0A0A0" }, "high-contrast": { "text.primary": "#ffffff", "border.control": "#FFFFFF" } });
    const normal = resolveTheme(file, ctx);
    const hc = resolveTheme(file, ctx, { highContrast: true });
    assert.equal(hc.colors["text.primary"], "#FFFFFF");
    assert.equal(hc.colors["border.control"], "#FFFFFF");
    const { "high-contrast": _object, ...plainFile } = file;
    const derived = resolveTheme(plainFile as ThemeFile, ctx, { highContrast: true });
    assert.notEqual(derived.colors["text.secondary"], normal.colors["text.secondary"]);
    assert.deepEqual(hc.colors, { ...derived.colors, "text.primary": "#FFFFFF", "border.control": "#FFFFFF" });
    assert.equal(hc.ringWidth, ctx.set.dimension("focus.ring-high-contrast"));
    assert.equal(hc.glass, 0);
});

test("high contrast keeps a custom accent only if it reads at 3:1 on the page", () => {
    const base = builtIn("dark").colors;
    const kept = resolveTheme(theme({ seeds: { accent: "#4C8DFF" } }), ctx, { highContrast: true }).colors;
    assert.notEqual(kept["accent.solid"], base["accent.solid"]);
    assert.equal(kept["accent.solid"], fillForLabel("#4C8DFF", [base["state.fill-hover"], base["state.fill-pressed"]], 7, ctx.rules.color.readableStep, kept["accent.on-solid"]));
    const dropped = resolveTheme(theme({ seeds: { accent: "#1A2030" } }), ctx, { highContrast: true }).colors;
    assert.equal(dropped["accent.solid"], builtIn("dark-hc").colors["accent.solid"]);
    assert.equal(dropped["accent.on-solid"], base["accent.on-solid"]);
    const object = resolveTheme(theme({ seeds: { accent: "#1A2030" }, "high-contrast": { "accent.solid": "#FFFFFF" } }), ctx, { highContrast: true }).colors;
    assert.equal(object["accent.solid"], "#FFFFFF");
});

test("the contrast report runs the built-in checks", () => {
    for (const [style, mode, id] of bases) {
        const report = contrastReport(resolveTheme(theme({ style, mode }), ctx), ctx);
        const expected = runChecks([builtIn(id)], ctx.set).map((c) => ({ ...c, theme: "test", gated: false }));
        assert.deepEqual(report, expected, id);
    }
    const hc = contrastReport(resolveTheme(theme(), ctx, { highContrast: true }), ctx);
    assert.equal(hc.length, runChecks([builtIn("dark-hc")], ctx.set).length);
});

test("the contrast report flags unreadable text and still resolves", () => {
    const resolved = resolveTheme(theme({ seeds: { background: "#303030", surface: "#383838", text: "#505050" } }), ctx);
    const failing = contrastReport(resolved, ctx).filter((c) => c.ratio < c.minimum);
    assert.ok(failing.some((c) => c.fg === "text.primary" && c.bg === "bg.page"));
    assert.equal(resolved.colors["text.primary"], "#505050");
});

const fails = (resolved: ReturnType<typeof resolveTheme>, fg: string, bg: string) =>
    contrastReport(resolved, ctx).some((c) => c.fg === fg && c.bg === bg && c.ratio + 1e-9 < c.minimum);

test("the contrast report measures text on a translucent theme's well against the well", () => {
    const resolved = resolveTheme(theme({ style: "polyglass", mode: "dark", tokens: { "bg.page": "#000000", "bg.well": "#FFFFFF" } }), ctx);
    assert.equal(resolved.translucent, true);
    assert.ok(fails(resolved, "text.primary", "bg.well"));
    assert.ok(!fails(resolved, "text.primary", "bg.page"));
});

test("the contrast report measures a translucent fill over the backgrounds it sits on", () => {
    const resolved = resolveTheme(theme({ tokens: { "accent.solid": "#00000000", "accent.on-solid": "#FFFFFF", "bg.surface": "#FFFFFF" } }), ctx);
    assert.ok(fails(resolved, "accent.on-solid", "accent.solid"));
    assert.ok(fails(resolved, "accent.on-solid", "accent.solid+fill-pressed"));
});

const fillStates = (c: Record<string, string>, fill: string) => [c[`${fill}.solid`], ...["fill-hover", "fill-pressed"].map((o) => flatten(c[`state.${o}`], c[`${fill}.solid`]))];

test("high contrast makes a label readable on the resting, hovered and pressed fill", () => {
    for (const [style, mode] of bases) {
        for (const seed of ["#999999", "#FFA908", "#30A46C"]) {
            const c = resolveTheme(theme({ style, mode, seeds: { accent: seed, warning: seed } }), ctx, { highContrast: true }).colors;
            for (const fill of ["accent", "status.warning"]) {
                for (const state of fillStates(c, fill)) assert.ok(ratio(c[`${fill}.on-solid`], state) >= 7, `${style} ${mode} ${seed} ${fill} on ${state}: ${ratio(c[`${fill}.on-solid`], state)}`);
            }
        }
    }
});

test("high contrast replaces a label no fill can make readable", () => {
    for (const [style, mode] of bases) {
        const c = resolveTheme(theme({ style, mode, tokens: { "status.danger.on-solid": "#777777", "accent.on-solid": "#808080" } }), ctx, { highContrast: true }).colors;
        for (const fill of ["accent", "status.danger"]) {
            for (const state of fillStates(c, fill)) assert.ok(ratio(c[`${fill}.on-solid`], state) >= 7, `${style} ${mode} ${fill} on ${state}: ${ratio(c[`${fill}.on-solid`], state)}`);
        }
    }
});

test("high contrast keeps a label that already reads on every state of its fill", () => {
    const c = resolveTheme(theme({ tokens: { "status.danger.on-solid": "#FFFFFE" } }), ctx, { highContrast: true }).colors;
    assert.equal(c["status.danger.on-solid"], "#FFFFFE");
});

test("high contrast derives disabled text from the corrected primary text", () => {
    for (const [style, mode] of bases) {
        const file = theme({ style, mode, seeds: { background: "#000000", surface: "#000000", text: "#000000" } });
        const c = resolveTheme(file, ctx, { highContrast: true }).colors;
        const base = resolveTheme(theme({ style, mode }), ctx).colors;
        assert.equal(c["text.disabled"], withAlpha(c["text.primary"], parseHex(base["text.disabled"]).a), `${style} ${mode}`);
        assert.notEqual(c["text.disabled"], resolveTheme(file, ctx).colors["text.disabled"]);
    }
});

test("the shared cases cover every kind of input and match the resolver", () => {
    const json = themeCases(ctx);
    assert.equal(themeCases(ctx), json);
    assert.ok(json.endsWith("}\n") && !json.includes("\r"));
    const data = JSON.parse(json);
    assert.equal(data.format, 1);
    const names: string[] = data.cases.map((c: { name: string }) => c.name);
    assert.equal(new Set(names).size, names.length);
    for (const kind of ["seeds-only", "tokens-only", "mixed", "fallback", "high-contrast", "high-contrast-object", "oc1", "pt1"]) {
        assert.ok(names.some((n) => n.startsWith(kind)), `no ${kind} case`);
    }
    for (const slot of ["sans", "pixel"]) assert.ok(data.cases.some((c: any) => c.oc1 && c.theme.fonts?.[slot]), `no OC1 case with a ${slot} font`);
    assert.ok(data.cases.some((c: any) => c.oc1 && Object.values(c.theme.fonts ?? {}).some((f: any) => f["size-adjust"] !== undefined)), "no OC1 case with a font size adjust");
    const alphaSeeds = data.cases.find((c: any) => c.name === "seeds-only polyglass alpha seeds");
    assert.ok(alphaSeeds && alphaSeeds.theme.seeds.background.length === 9 && alphaSeeds.theme.seeds.surface.length === 9, "no PolyGlass case with alpha seeds");
    for (const mode of ["dark", "light"]) {
        const rgb = data.cases.find((c: any) => c.name === `seeds-only polyglass ${mode}`);
        assert.ok(rgb.theme.seeds.background.length === 7 && parseHex(rgb.expected.colors["bg.page"]).a < 1, `seeds-only polyglass ${mode} has an opaque page`);
        for (const [label, glass] of [["0", 0], ["50", 50], ["missing", undefined]] as const) {
            const found = data.cases.find((c: any) => c.name === `glass ${label} polyglass ${mode}`);
            assert.ok(found, `no glass ${label} polyglass ${mode} case`);
            assert.equal(found.theme.style, "polyglass");
            assert.equal(found.theme.glass, glass);
            assert.equal(found.highContrast, false);
            if (glass !== 0) assert.ok(BACKGROUNDS.some((k) => parseHex(found.expected.colors[k]).a < 1), `glass ${label} polyglass ${mode} has no translucent background`);
        }
    }
    for (const [style, mode] of bases) {
        assert.ok(data.cases.some((c: any) => c.theme.style === style && c.theme.mode === mode && !c.highContrast), `${style} ${mode} normal`);
        assert.ok(data.cases.some((c: any) => c.theme.style === style && c.theme.mode === mode && c.highContrast), `${style} ${mode} high contrast`);
    }
    for (const c of data.cases) {
        const resolved = resolveTheme(c.theme, ctx, { highContrast: c.highContrast });
        assert.deepEqual(c.expected.colors, resolved.colors, c.name);
        assert.equal(c.expected.radiusScale, resolved.radiusScale);
        assert.equal(c.expected.glass, resolved.glass);
        assert.equal(c.expected.ringWidth, resolved.ringWidth);
        const failing = contrastReport(resolved, ctx).filter((x) => x.ratio + 1e-9 < x.minimum).map((x) => ({ fg: x.fg, bg: x.bg, minimum: x.minimum }));
        assert.deepEqual(c.expected.failing, failing, c.name);
        for (const v of Object.values(c.expected.colors) as string[]) assert.equal(v, normalizeHex(v));
    }
    assert.ok(data.cases.some((c: any) => c.expected.failing.length > 0), "no case fails a contrast check");
    assert.ok(Array.isArray(data.invalid) && data.invalid.length > 0);
    const failingIn = (filter: (c: any) => boolean, pair: (f: { fg: string; bg: string; minimum: number }) => boolean) =>
        data.cases.filter(filter).flatMap((c: any) => c.expected.failing.filter(pair).map((f: any) => `${c.name}: ${f.fg} on ${f.bg}`));
    const plain = (c: any) => !c.name.startsWith("fallback");
    const seeded = (mode: string) => (c: any) => c.theme.mode === mode && c.theme.seeds && plain(c);
    assert.deepEqual(failingIn((c) => c.theme.seeds && plain(c) && !c.highContrast, (f) => f.fg.endsWith("on-solid")), []);

    const opaqueDerived = (c: any) => !c.expected.translucent && !(c.highContrast && c.theme["high-contrast"]);
    assert.deepEqual(failingIn((c) => seeded("light")(c) && opaqueDerived(c), (f) => f.fg === "text.link"), []);
    const derived = (c: any) => c.highContrast && !c.theme["high-contrast"] && plain(c);
    assert.ok(!names.some((n) => n.startsWith("limit")), "a limit case is left");
    assert.ok(names.includes("seeds-only mid red danger") && names.includes("seeds-only mid blue accent"));
    for (const name of ["seeds-only polyglass translucent seeds", "seeds-only polyglass text only", "seeds-only polyglass translucent text", "fallback low contrast polyglass dark high contrast", "fallback low contrast polyglass light high contrast", "fallback low contrast border both ways", "contrast report translucent well", "contrast report translucent fill", "contrast report status hover", "high-contrast pressed label", "high-contrast unreadable label", "high-contrast disabled text"]) {
        assert.ok(names.includes(name), `no ${name} case`);
    }
    assert.deepEqual(failingIn((c) => !c.expected.translucent && !c.name.startsWith("fallback low contrast") && !c.name.startsWith("contrast report"), () => true), []);
    for (const [name, fg, bg] of [["contrast report translucent well", "text.primary", "bg.well"], ["contrast report translucent fill", "accent.on-solid", "accent.solid"], ["contrast report status hover", "status.danger.on-solid", "status.danger.solid+fill-hover"]]) {
        assert.ok(failingIn((c) => c.name === name, (f) => f.fg === fg && f.bg === bg).length > 0, `${name} does not flag ${fg} on ${bg}`);
    }
    assert.deepEqual(failingIn(derived, (f) => f.fg.endsWith("on-solid") && f.minimum === 7), []);
});
