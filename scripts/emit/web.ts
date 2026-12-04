import type { Theme } from "../lib/themes.ts";
import { aliasTarget } from "../lib/tokens.ts";
import type { ShadowLayer, Token, TokenSet, TypographyValue } from "../lib/tokens.ts";

const PREFIX = "--pf-";
const FOUNDATION_GROUPS = ["space", "layout", "radius", "size", "border-width", "focus", "opacity", "duration", "easing", "spring", "motion", "layer", "font", "type"];

const UI_FAMILY = "font.family.sans";

const varName = (path: string[]) => PREFIX + path.join("-");

function shadowCss(layers: ShadowLayer[]): string {
    return layers.map((l) => `${l.offsetX} ${l.offsetY} ${l.blur} ${l.spread} ${l.color}`).join(", ");
}

function fontStack(families: string[]): string {
    return families.map((f) => (/\s/.test(f) ? `"${f}"` : f)).join(", ");
}

function rawValue(set: TokenSet, value: unknown): unknown {
    for (let target = aliasTarget(value); target; target = aliasTarget(value)) value = set.get(target).value;
    return value;
}

function usesUiFamily(set: TokenSet, token: Token): boolean {
    let family = (rawValue(set, token.value) as { fontFamily?: unknown }).fontFamily;
    for (let target = aliasTarget(family); target; target = aliasTarget(family)) {
        if (target === UI_FAMILY) return true;
        family = set.get(target).value;
    }
    return false;
}

function foundationVars(set: TokenSet): [string, string][] {
    const out: [string, string][] = [];
    for (const token of set.tokens.filter((t) => FOUNDATION_GROUPS.includes(t.path[0]))) {
        const value = set.valueOf(token.path.join("."));
        switch (token.type) {
            case "cubicBezier":
                out.push([varName(token.path), `cubic-bezier(${(value as number[]).join(", ")})`]);
                break;
            case "fontFamily":
                out.push([varName(token.path), fontStack(value as string[])]);
                break;
            case "typography": {
                const t = value as TypographyValue;
                out.push([varName([...token.path, "font"]), usesUiFamily(set, token) ? `var(${varName(["font", "family", "ui"])})` : fontStack(t.fontFamily)]);
                out.push([varName([...token.path, "size"]), t.fontSize]);
                out.push([varName([...token.path, "line-height"]), t.lineHeight]);
                out.push([varName([...token.path, "weight"]), String(t.fontWeight)]);
                break;
            }
            default:
                out.push([varName(token.path), token.path[0] === "layer" ? String((value as number) * 100) : String(value)]);
        }
    }
    return out;
}

function themeVars(theme: Theme, set: TokenSet): [string, string][] {
    const out: [string, string][] = Object.entries(theme.colors).map(([k, v]) => [varName(k.split(".")), v]);
    for (const [level, layers] of Object.entries(theme.shadows)) {
        out.push([varName(["shadow", level]), theme.shadowsEnabled ? shadowCss(layers) : "none"]);
    }
    out.push([varName(["focus", "ring-width"]), `${theme.ringWidth}px`]);
    out.push([varName(["font", "family", "ui"]), fontStack(theme.fontFamily)]);
    for (const t of set.under("radius")) {
        out.push([varName(t.path), `${set.dimension(t.path.join(".")) * theme.radiusScale}px`]);
    }
    return out;
}

function block(selector: string, vars: [string, string][], indent = ""): string {
    return `${indent}${selector} {\n${vars.map(([k, v]) => `${indent}    ${k}: ${v};`).join("\n")}\n${indent}}\n`;
}

function diff(vars: [string, string][], base: [string, string][]): [string, string][] {
    const known = new Map(base);
    return vars.filter(([k, v]) => known.get(k) !== v);
}

export function tokensCss(themes: Theme[], set: TokenSet): string {
    const find = (id: string) => themes.find((t) => t.id === id)!;
    const dark = themeVars(find("dark"), set);
    const light = themeVars(find("light"), set);
    const parts: string[] = [];

    parts.push(block(":root", [...foundationVars(set), ...dark]));
    parts.push(block(':root.light, :root[data-theme="light"]', diff(light, dark)));
    parts.push(`@media (prefers-color-scheme: light) {\n${block(":root:not(.dark):not([data-theme])", diff(light, dark), "    ")}}\n`);

    const schemeSelector = { dark: ':root:not(.light):not([data-theme="light"])', light: ':root:is(.light, [data-theme="light"])' };
    for (const theme of themes.filter((t) => t.style !== "flat" || t.contrast === "high")) {
        const base = theme.scheme === "dark" ? dark : light;
        const vars = diff(themeVars(theme, set), base);
        const style = theme.style === "flat" ? "" : `[data-style="${theme.style}"]`;
        const own = theme.style === "flat" ? ':not([data-style="glass"]):not([data-style="pixel"])' : "";
        if (theme.contrast === "normal") {
            parts.push(block(`${schemeSelector[theme.scheme]}${style}`, vars));
        } else {
            parts.push(block(`${schemeSelector[theme.scheme]}${style}${own}[data-contrast="high"]`, vars));
            parts.push(`@media (prefers-contrast: more) {\n${block(`${schemeSelector[theme.scheme]}${style}${own}:not([data-contrast="normal"])`, vars, "    ")}}\n`);
        }
    }
    return parts.join("\n");
}

export function resolvedJson(themes: Theme[], set: TokenSet, version: string): string {
    const foundation: Record<string, unknown> = {};
    for (const token of set.tokens.filter((t: Token) => FOUNDATION_GROUPS.includes(t.path[0]) || ["color", "glass", "pixel", "high-contrast"].includes(t.path[0]))) {
        foundation[token.path.join(".")] = set.valueOf(token.path.join("."));
    }
    const out = {
        version,
        tokens: foundation,
        themes: Object.fromEntries(
            themes.map((t) => [
                t.id,
                {
                    scheme: t.scheme,
                    style: t.style,
                    contrast: t.contrast,
                    translucent: t.translucent,
                    ringWidth: t.ringWidth,
                    radiusScale: t.radiusScale,
                    shadowsEnabled: t.shadowsEnabled,
                    fontFamily: t.fontFamily,
                    colors: t.colors,
                    shadows: t.shadows,
                },
            ]),
        ),
    };
    return JSON.stringify(out, null, 4) + "\n";
}

export function dtcgTheme(theme: Theme): string {
    const root: Record<string, unknown> = {
        $description: `Generated ${theme.scheme} theme, ${theme.style} style, ${theme.contrast} contrast.`,
    };
    const put = (path: string[], token: unknown) => {
        let node = root;
        for (const key of path.slice(0, -1)) node = (node[key] ??= {}) as Record<string, unknown>;
        node[path[path.length - 1]] = token;
    };
    for (const [k, v] of Object.entries(theme.colors)) put(k.split("."), { $type: "color", $value: v });
    for (const [k, v] of Object.entries(theme.shadows)) put(["shadow", k], { $type: "shadow", $value: theme.shadowsEnabled ? v : [] });
    return JSON.stringify(root, null, 4) + "\n";
}

export function typographyCss(set: TokenSet): string {
    return set
        .under("type")
        .filter((t) => t.type === "typography")
        .map((t) => {
            const v = (suffix: string) => `var(${varName([...t.path, suffix])})`;
            return block(`.pf-${t.path.join("-")}`, [
                ["font-family", v("font")],
                ["font-size", v("size")],
                ["line-height", v("line-height")],
                ["font-weight", v("weight")],
            ]);
        })
        .join("\n");
}
