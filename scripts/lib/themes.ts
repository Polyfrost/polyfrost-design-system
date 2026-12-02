import { alphaFor, lift, mix, parseHex, toHex, withAlpha } from "./color.ts";
import type { ShadowLayer, Token, TokenSet } from "./tokens.ts";

export type Scheme = "dark" | "light";
export type Style = "flat" | "glass" | "pixel";
export type Contrast = "normal" | "high";

export const SCHEMES: Scheme[] = ["dark", "light"];
export const STYLES: Style[] = ["flat", "glass", "pixel"];
export const CONTRASTS: Contrast[] = ["normal", "high"];
export const STATUSES = ["danger", "success", "warning", "info"] as const;
export const BACKGROUNDS = ["bg.well", "bg.page", "bg.chrome", "bg.surface", "bg.control", "bg.overlay"];
export const SHADOW_LEVELS = ["raised", "dropdown", "dialog"] as const;

export interface Theme {
    id: string;
    scheme: Scheme;
    style: Style;
    contrast: Contrast;
    colors: Record<string, string>;
    shadows: Record<string, ShadowLayer[]>;
    ringWidth: number;
    radiusScale: number;
    shadowsEnabled: boolean;
    fontFamily: string[];
    translucent: boolean;
}

export function themeId(scheme: Scheme, style: Style, contrast: Contrast): string {
    return [scheme, style === "flat" ? undefined : style, contrast === "high" ? "hc" : undefined].filter(Boolean).join("-");
}

function solid(hex: string): string {
    return toHex(parseHex(hex));
}

function alpha(hex: string): number {
    return parseHex(hex).a;
}

function flatColors(set: TokenSet, roles: Token[]): Record<string, string> {
    return Object.fromEntries(roles.filter((t) => t.type === "color").map((t) => [t.path.join("."), set.color(t.path.join("."))]));
}

function glassColors(set: TokenSet, scheme: Scheme, base: Record<string, string>): Record<string, string> {
    const g = (key: string) => set.color(`glass.${scheme}.${key}`);
    const text = g("text");
    return {
        ...base,
        "bg.well": g("page"),
        "bg.page": g("page"),
        "bg.chrome": g("sidebar"),
        "bg.surface": g("card"),
        "bg.control": g("component"),
        "bg.overlay": g("popup"),
        "text.primary": text,
        "text.secondary": g("text-secondary"),
        "text.link": g("link"),
        "text.disabled": withAlpha(text, 0.5),
        "border.subtle": g("border"),
        "border.control": g("border-control"),
        "state.hover": withAlpha(text, set.number(`glass.${scheme}.hover`)),
        "state.pressed": withAlpha(text, set.number(`glass.${scheme}.pressed`)),
        scrim: g("scrim"),
    };
}

function opaqueGlass(colors: Record<string, string>): Record<string, string> {
    const page = solid(colors["bg.page"]);
    const over = (key: string) => mix(solid(colors[key]), page, alpha(colors[key]));
    return {
        ...colors,
        "bg.well": page,
        "bg.page": page,
        "bg.chrome": solid(colors["bg.chrome"]),
        "bg.surface": over("bg.surface"),
        "bg.control": over("bg.control"),
        "bg.overlay": solid(colors["bg.overlay"]),
        "text.secondary": mix(solid(colors["text.secondary"]), page, alpha(colors["text.secondary"])),
    };
}

function highContrast(set: TokenSet, scheme: Scheme, colors: Record<string, string>): Record<string, string> {
    const textTarget = set.number("high-contrast.text");
    const nonText = set.number("high-contrast.non-text");
    const multiplier = set.number("high-contrast.overlay-multiplier");
    const bgs = BACKGROUNDS.map((k) => colors[k]);
    const out = { ...colors };

    const t1 = lift(colors["text.primary"], bgs, textTarget);
    const t2 = lift(colors["text.secondary"], bgs, textTarget);
    out["text.primary"] = t1;
    out["text.secondary"] = t2;
    out["text.link"] = lift(colors["text.link"], bgs, textTarget);
    out["text.disabled"] = withAlpha(t1, set.number("opacity.disabled"));

    out["border.subtle"] = withAlpha(t1, alphaFor(t1, [colors["bg.surface"], colors["bg.control"]], set.number("high-contrast.border-hairline")));
    out["border.control"] = t2;

    const accent = lift(colors["accent.solid"], [colors["accent.on-solid"]], textTarget);
    const line = lift(accent, [colors["bg.page"], colors["bg.surface"]], nonText);
    out["accent.solid"] = accent;
    out["accent.ring"] = line;
    out["border.selected"] = line;

    for (const s of STATUSES) {
        const subtle = solid(mix(solid(colors[`status.${s}.subtle`]), colors["bg.surface"], alpha(colors[`status.${s}.subtle`])));
        const text = lift(colors[`status.${s}.text`], [subtle, ...bgs], textTarget);
        out[`status.${s}.text`] = text;
        out[`status.${s}.border`] = text;
        out[`status.${s}.solid`] = lift(colors[`status.${s}.solid`], [colors[`status.${s}.on-solid`]], textTarget);
    }

    for (const key of ["state.hover", "state.pressed"]) {
        out[key] = withAlpha(t1, Math.min(1, +(parseHex(colors[key]).a * multiplier).toFixed(2)));
    }
    return out;
}

export function buildThemes(base: TokenSet, schemeSets: Record<Scheme, TokenSet>, roleTokens: Record<Scheme, Token[]>): Theme[] {
    const themes: Theme[] = [];
    for (const scheme of SCHEMES) {
        const set = schemeSets[scheme];
        const flat = flatColors(set, roleTokens[scheme]);
        const shadows = Object.fromEntries(SHADOW_LEVELS.map((l) => [l, set.valueOf(`shadow.${l}`) as ShadowLayer[]]));

        for (const style of STYLES) {
            for (const contrast of CONTRASTS) {
                let colors = style === "glass" ? glassColors(set, scheme, flat) : { ...flat };
                if (contrast === "high") {
                    if (style === "glass") colors = opaqueGlass(colors);
                    colors = highContrast(set, scheme, colors);
                }
                if (style === "pixel") colors["accent.ring"] = base.color(`pixel.ring.${scheme}`);

                themes.push({
                    id: themeId(scheme, style, contrast),
                    scheme,
                    style,
                    contrast,
                    colors,
                    shadows,
                    ringWidth: base.dimension(contrast === "high" ? "focus.ring-high-contrast" : "focus.ring"),
                    radiusScale: style === "pixel" ? base.number("pixel.radius-scale") : 1,
                    shadowsEnabled: style !== "pixel",
                    fontFamily: base.valueOf(style === "pixel" ? "pixel.font" : "font.family.sans") as string[],
                    translucent: style === "glass" && contrast === "normal",
                });
            }
        }
    }
    return themes;
}
