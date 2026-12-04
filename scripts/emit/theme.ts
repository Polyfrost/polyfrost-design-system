import { deflateSync } from "node:zlib";
import { contrastReport, encodeShareCode, decodeShareCode, importOc1, resolveTheme } from "../lib/theme.ts";
import type { ThemeContext, ThemeFile, ThemeStyle } from "../lib/theme.ts";
import type { Scheme } from "../lib/themes.ts";

export function themeSchemaJson(ctx: ThemeContext): string {
    return JSON.stringify(ctx.schema, null, 4) + "\n";
}

export function schemaProblem(committed: string | undefined, generated: string): string | undefined {
    if (committed === undefined) return "spec/theme.schema.json is missing. Run npm run build to write it.";
    if (committed !== generated) return "spec/theme.schema.json is out of date. Run npm run build to update it.";
    return undefined;
}

const SEEDS: Record<Scheme, Record<string, string>> = {
    dark: {
        background: "#0E1116",
        surface: "#171B22",
        text: "#E6E9EF",
        "text-secondary": "#A9B0BD",
        border: "#2A303A",
        accent: "#4C8DFF",
        danger: "#D93637",
        success: "#30A46C",
        warning: "#F5A524",
        info: "#0091FF",
    },
    light: {
        background: "#F4F5F8",
        surface: "#FFFFFF",
        text: "#15181E",
        "text-secondary": "#4A5160",
        border: "#D5D9E0",
        accent: "#2563EB",
        danger: "#C62A2F",
        success: "#18794E",
        warning: "#AD5700",
        info: "#006ADC",
    },
};

const STYLES: ThemeStyle[] = ["polyfrost", "polyglass", "pixel"];
const MODES: Scheme[] = ["dark", "light"];

const midnight: ThemeFile = {
    $schema: "https://raw.githubusercontent.com/Polyfrost/polyfrost-design-system/main/spec/theme.schema.json",
    format: 1,
    id: "midnight",
    name: "Midnight",
    author: "Deftu",
    style: "polyfrost",
    mode: "dark",
    seeds: { background: "#0E1116", surface: "#171B22", text: "#E6E9EF", accent: "#4C8DFF" },
    tokens: { "border.subtle": "#FFFFFF14" },
    shape: { "radius-scale": 0.5 },
    glass: 60,
    fonts: {
        sans: { family: "Inter", files: ["fonts/Inter.ttf"] },
        mono: { family: "JetBrains Mono" },
    },
    apps: { oneclient: { "pixel-icons": false } },
};

function file(id: string, style: ThemeStyle, mode: Scheme, rest: Partial<ThemeFile> = {}): ThemeFile {
    return { format: 1, id, name: id, style, mode, ...rest };
}

interface Input {
    name: string;
    theme: ThemeFile;
    highContrast: boolean;
    oc1?: { code: string; id: string };
    share?: string;
}

const oc1Code = (value: unknown) => "OC1." + deflateSync(Buffer.from(JSON.stringify(value), "utf8"), { level: 9 }).toString("base64url");

function inputs(ctx: ThemeContext): Input[] {
    const list: Input[] = [];
    const add = (name: string, theme: ThemeFile, highContrast = false) => list.push({ name, theme, highContrast });

    for (const style of STYLES) for (const mode of MODES) add(`base-only ${style} ${mode}`, file(`base-${style}-${mode}`, style, mode));
    add("seeds-only midnight", file("midnight", "polyfrost", "dark", { seeds: midnight.seeds }));
    for (const style of STYLES) {
        for (const mode of MODES) {
            const glass = style === "polyglass" ? { glass: 60 } : {};
            const theme = file(`seeds-${style}-${mode}`, style, mode, { seeds: SEEDS[mode], ...glass });
            add(`seeds-only ${style} ${mode}`, theme);
            add(`high-contrast ${style} ${mode}`, theme, true);
        }
    }
    add("tokens-only polyfrost light", file("tokens-light", "polyfrost", "light", { tokens: { "bg.page": "#FAFAFA", "text.primary": "#101010", "accent.solid": "#7C3AED", "status.danger.subtle": "#E5484D33" } }));
    add("tokens-only polyglass dark", file("tokens-glass", "polyglass", "dark", { tokens: { "bg.surface": "#20232A80", "text.link": "#9DB1FF" } }));
    const glassTokens: Record<Scheme, Record<string, string>> = {
        dark: { "bg.surface": "#20232A80", "bg.overlay": "#16181D" },
        light: { "bg.surface": "#FFFFFF80", "bg.overlay": "#F6F8FC" },
    };
    for (const mode of MODES) {
        for (const [label, glass] of [["0", 0], ["50", 50], ["missing", undefined]] as const) {
            const theme = file(`glass-${label}-${mode}`, "polyglass", mode, { seeds: { accent: SEEDS[mode].accent }, tokens: glassTokens[mode], ...(glass === undefined ? {} : { glass }) });
            add(`glass ${label} polyglass ${mode}`, theme);
            if (label === "50") add(`glass ${label} polyglass ${mode} high contrast`, theme, true);
        }
    }
    add("seeds-only polyglass alpha seeds", file("glass-alpha-seeds", "polyglass", "dark", { seeds: { ...SEEDS.dark, background: "#0E1116CC", surface: "#171B22FF" }, glass: 60 }));
    add("seeds-only polyglass translucent seeds", file("glass-translucent-seeds", "polyglass", "dark", { seeds: { background: "#0E1116CC", surface: "#171B2280", text: "#E6E9EF" } }));
    add("seeds-only polyglass text only", file("glass-text-only", "polyglass", "dark", { seeds: { text: "#FFFFFF" } }));
    add("seeds-only polyglass translucent text", file("glass-translucent-text", "polyglass", "dark", { seeds: { text: "#FFFFFF80" } }));
    add("mixed midnight", midnight);
    add("mixed midnight high contrast", midnight, true);
    add("mixed pixel light", file("mixed-pixel", "pixel", "light", { seeds: { background: "#C6C6C6", surface: "#DADADA", accent: "#3C8527" }, tokens: { "accent.ring": "#000000" }, shape: { "radius-scale": 0.25 } }));
    add("mixed text-secondary seed", file("secondary", "polyfrost", "dark", { seeds: { text: "#E6E9EF", "text-secondary": "#8890A0" } }));
    add("seeds-only mid red danger", file("mid-red", "polyfrost", "dark", { seeds: { danger: "#E5484D" } }));
    add("seeds-only mid blue accent", file("mid-blue", "polyfrost", "light", { seeds: { accent: "#2F6BFF" } }));
    add("fallback translucent seeds", file("fallback-alpha", "polyfrost", "dark", { seeds: { accent: "#405DFF26", danger: "#D9363720" } }));
    const grey = file("fallback-grey", "polyfrost", "dark", { seeds: { background: "#767676", surface: "#7A7A7A", text: "#808080", accent: "#7C7C7C" } });
    add("fallback low contrast", grey);
    add("fallback low contrast high contrast", grey, true);
    for (const mode of MODES) add(`fallback low contrast polyglass ${mode} high contrast`, file(`grey-glass-${mode}`, "polyglass", mode, { seeds: { background: "#767676", surface: "#767676" } }), true);
    add("fallback low contrast border both ways", file("border-both-ways", "polyfrost", "dark", { seeds: { background: "#000000", surface: "#777777", border: "#555555" } }));
    const custom = file("custom-hc", "polyglass", "light", { seeds: { accent: "#2563EB" }, "high-contrast": { "text.primary": "#000000", "text.secondary": "#1A1A1A", "border.control": "#000000" } });
    add("high-contrast-object off", custom);
    add("high-contrast-object on", custom, true);
    add("high-contrast accent dropped", file("dim-accent", "polyfrost", "dark", { seeds: { accent: "#1A2030" } }), true);
    add("high-contrast accent kept", file("bright-accent", "polyfrost", "dark", { seeds: { accent: "#4C8DFF" } }), true);
    add("high-contrast pressed label", file("pressed-label", "polyfrost", "dark", { seeds: { accent: "#999999", warning: "#FFA908" } }), true);
    add("high-contrast unreadable label", file("grey-label", "polyfrost", "dark", { tokens: { "status.danger.on-solid": "#777777", "accent.on-solid": "#808080" } }), true);
    add("high-contrast disabled text", file("black-text", "polyfrost", "dark", { seeds: { background: "#000000", surface: "#000000", text: "#000000" } }), true);
    add("contrast report translucent well", file("white-well", "polyglass", "dark", { tokens: { "bg.page": "#000000", "bg.well": "#FFFFFF" } }));
    add("contrast report translucent fill", file("clear-fill", "polyfrost", "dark", { tokens: { "accent.solid": "#00000000", "accent.on-solid": "#FFFFFF", "bg.surface": "#FFFFFF" } }));
    add("contrast report status hover", file("hover-fill", "polyfrost", "dark", { tokens: { "state.fill-hover": "#FFFFFF", "status.danger.solid": "#000000", "status.danger.on-solid": "#FFFFFF" } }));

    const oneconfig = [
        { name: "oc1 polyglass dark", id: "ocean", value: { v: 1, name: "Ocean", base: "polyglass", light: false, c: { bg: "#FF0E1116", surface: "#FF171B22", text: "#FFE6E9EF", text2: "#B3E6E9EF", border: "#1FFFFFFF", accent: "#FF4C8DFF" }, corners: "soft", glass: 40 } },
        { name: "oc1 polyfrosted light", id: "paper", value: { v: 1, name: "Paper", base: "polyfrosted", light: true, c: { bg: "#FFF4F5F8", surface: "#FFFFFFFF", text: "#FF15181E", text2: "#FF4A5160", border: "#FFD5D9E0" }, corners: "rounded", glass: 50 } },
        { name: "oc1 minecraft dark", id: "blocky", value: { v: 1, name: "Blocky", base: "minecraft", light: false, c: { bg: "#FF1E1E1E", surface: "#FF2B2B2B", text: "#FFFFFFFF", text2: "#FFAAAAAA", border: "#FF555555", accent: "#FF55FF55" }, corners: "square", glass: 0 } },
        { name: "oc1 polyfrosted minecraft font", id: "paper-pixel", value: { v: 1, name: "Paper Pixel", base: "polyfrosted", light: true, c: { bg: "#FFF4F5F8", surface: "#FFFFFFFF", text: "#FF15181E", text2: "#FF4A5160", border: "#FFD5D9E0" }, corners: "rounded", glass: 50, font: "minecraft" } },
        { name: "oc1 minecraft poppins font", id: "blocky-smooth", value: { v: 1, name: "Blocky Smooth", base: "minecraft", light: false, c: { bg: "#FF1E1E1E", surface: "#FF2B2B2B", text: "#FFFFFFFF", text2: "#FFAAAAAA", border: "#FF555555" }, corners: "square", glass: 0, font: "Poppins" } },
        { name: "oc1 polyglass picked fonts", id: "ocean-fonts", value: { v: 1, name: "Ocean Fonts", base: "polyglass", light: false, c: { bg: "#FF0E1116", surface: "#FF171B22", text: "#FFE6E9EF", text2: "#B3E6E9EF", border: "#1FFFFFFF" }, corners: "soft", glass: 40, font: "poppins", fonts: { mono: { family: "Fira Code" }, sans: { family: "Inter", "size-adjust": 1.1 }, pixel: { family: "Unused Pixel" }, body: { family: "Comic Sans MS" } } } },
        { name: "oc1 polyfrosted pixel text pick over legacy font", id: "paper-fonts", value: { v: 1, name: "Paper Fonts", base: "polyfrosted", light: true, c: { bg: "#FFF4F5F8", surface: "#FFFFFFFF", text: "#FF15181E", text2: "#FF4A5160", border: "#FFD5D9E0" }, corners: "rounded", glass: 50, font: "minecraft", fonts: { pixel: { family: "Inter" }, sans: { family: "Unused Sans" }, display: { family: "Poppins", "size-adjust": 0.9 } } } },
        { name: "oc1 minecraft sans text pick over legacy font", id: "blocky-fonts", value: { v: 1, name: "Blocky Fonts", base: "minecraft", light: false, c: { bg: "#FF1E1E1E", surface: "#FF2B2B2B", text: "#FFFFFFFF", text2: "#FFAAAAAA", border: "#FF555555" }, corners: "square", glass: 0, font: "poppins", fonts: { sans: { family: "Inter", "size-adjust": 1.2 }, pixel: { family: "Unused Pixel" }, mono: { family: "Fira Code" } } } },
    ];
    for (const o of oneconfig) {
        const code = oc1Code(o.value);
        list.push({ name: o.name, theme: importOc1(code, o.id, ctx), highContrast: false, oc1: { code, id: o.id } });
    }

    const share = encodeShareCode(midnight, ctx);
    list.push({ name: "pt1 midnight", theme: decodeShareCode(share, ctx), highContrast: false, share });
    return list;
}

const invalid: { name: string; path: string; theme: unknown }[] = [
    { name: "built-in id", path: "id", theme: { format: 1, id: "dark", name: "Dark", style: "polyfrost", mode: "dark" } },
    { name: "short color", path: "seeds.accent", theme: { format: 1, id: "x", name: "X", style: "polyfrost", mode: "dark", seeds: { accent: "#FFF" } } },
    { name: "unknown token", path: "tokens", theme: { format: 1, id: "x", name: "X", style: "polyfrost", mode: "dark", tokens: { "shadow.raised": "#000000" } } },
    { name: "radius scale too large", path: "shape.radius-scale", theme: { format: 1, id: "x", name: "X", style: "pixel", mode: "light", shape: { "radius-scale": 2 } } },
    { name: "glass too large", path: "glass", theme: { format: 1, id: "x", name: "X", style: "polyglass", mode: "dark", glass: 120 } },
    { name: "size adjust too small", path: "fonts.sans.size-adjust", theme: { format: 1, id: "x", name: "X", style: "polyfrost", mode: "dark", fonts: { sans: { family: "Inter", "size-adjust": 0.5 } } } },
    { name: "missing mode", path: "mode", theme: { format: 1, id: "x", name: "X", style: "polyfrost" } },
    { name: "format 2", path: "format", theme: { format: 2, id: "x", name: "X", style: "polyfrost", mode: "dark" } },
];

export function themeCases(ctx: ThemeContext): string {
    const cases = inputs(ctx).map((input) => {
        const resolved = resolveTheme(input.theme, ctx, { highContrast: input.highContrast });
        const failing = contrastReport(resolved, ctx)
            .filter((c) => c.ratio + 1e-9 < c.minimum)
            .map((c) => ({ fg: c.fg, bg: c.bg, minimum: c.minimum }));
        return {
            name: input.name,
            ...(input.oc1 ? { oc1: input.oc1 } : {}),
            ...(input.share ? { share: input.share } : {}),
            theme: input.theme,
            highContrast: input.highContrast,
            expected: {
                colors: resolved.colors,
                radiusScale: resolved.radiusScale,
                glass: resolved.glass,
                ringWidth: resolved.ringWidth,
                translucent: resolved.translucent,
                failing,
            },
        };
    });
    return JSON.stringify({ format: 1, cases, invalid }, null, 4) + "\n";
}
