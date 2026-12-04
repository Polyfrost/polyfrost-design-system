import { SHADOW_LEVELS } from "../lib/themes.ts";
import type { Theme } from "../lib/themes.ts";
import type { TokenSet } from "../lib/tokens.ts";

export interface TextRole {
    name: string;
    size: string;
    lineHeight: string;
    weight: string;
}

export type ColorGroup = "background" | "text" | "border" | "ring" | "shadow";

export interface ColorEntry {
    role: string;
    group: ColorGroup;
    name: string;
    value: string;
}

export interface FrameworkMap {
    colors: ColorEntry[];
    radius: [string, string][];
    shadows: [string, string][];
    fonts: [string, string][];
    fontWeights: [string, string][];
    easings: [string, string][];
    durations: [string, string][];
    spacing: [string, string][];
    layers: [string, string][];
    texts: TextRole[];
}

export interface SchemeBranch {
    media?: string;
    root: string;
}

const NOT_LIGHT = ':root:not(.light):not([data-theme="light"])';

export const SCHEME_VARIANTS: Record<"light" | "dark", SchemeBranch[]> = {
    light: [{ root: ':root:is(.light, [data-theme="light"])' }, { media: "(prefers-color-scheme: light)", root: ":root:not(.dark):not([data-theme])" }],
    dark: [{ root: `${NOT_LIGHT}:is(.dark, [data-theme])` }, { media: "not all and (prefers-color-scheme: light)", root: NOT_LIGHT }],
};

export const schemeScope = (root: string) => `:where(${root}, ${root} *)`;

function customVariant(name: string, branches: SchemeBranch[]): string[] {
    const lines = [`@custom-variant ${name} {`];
    for (const { media, root } of branches) {
        const indent = media ? "        " : "    ";
        if (media) lines.push(`    @media ${media} {`);
        lines.push(`${indent}&${schemeScope(root)} {`, `${indent}    @slot;`, `${indent}}`);
        if (media) lines.push("    }");
    }
    lines.push("}");
    return lines;
}

const pf = (...path: string[]) => `var(--pf-${path.join("-")})`;
const last = (path: string[]) => path[path.length - 1];

const STATUSES = ["danger", "success", "warning", "info"];

function shortColors(role: string): [ColorGroup, string][] {
    const [head, second, third] = role.split(".");
    switch (head) {
        case "bg":
            return [["background", second]];
        case "text":
            return [["text", second]];
        case "border":
            return [["border", second]];
        case "state":
            return [["background", second]];
        case "scrim":
            return [["background", "scrim"]];
        case "shadow":
            if (second === "color") return [["shadow", "tint"]];
            break;
        case "accent":
            if (second === "solid") return [["background", "accent"]];
            if (second === "on-solid") return [["text", "on-accent"]];
            if (second === "ring") return [["ring", "accent"]];
            break;
        case "status":
            if (STATUSES.includes(second)) {
                if (third === "solid") return [["background", second]];
                if (third === "on-solid") return [["text", `on-${second}`]];
                if (third === "text") return [["text", second]];
                if (third === "subtle") return [["background", `${second}-subtle`]];
                if (third === "border") return [["border", second]];
            }
            break;
    }
    throw new Error(`No short color name for role "${role}".`);
}

export function frameworkMap(themes: Theme[], set: TokenSet): FrameworkMap {
    const dark = themes.find((t) => t.id === "dark")!;
    const typeRoles = set.under("type").filter((t) => t.type === "typography");
    return {
        colors: Object.keys(dark.colors).flatMap((role) =>
            shortColors(role).map(([group, name]): ColorEntry => ({ role, group, name, value: pf(...role.split(".")) })),
        ),
        radius: set.under("radius").map((t) => [last(t.path), pf(...t.path)]),
        shadows: SHADOW_LEVELS.map((l) => [l, pf("shadow", l)]),
        fonts: [...set.under("font.family").map((t) => [last(t.path), pf(...t.path)] as [string, string]), ["ui", pf("font", "family", "ui")]],
        fontWeights: set.under("font.weight").map((t) => [last(t.path), pf(...t.path)]),
        easings: set.under("easing").map((t) => [last(t.path), pf(...t.path)]),
        durations: set.under("duration").filter((t) => t.type === "duration").map((t) => [last(t.path), pf(...t.path)]),
        spacing: set.under("layout").map((t) => [`layout-${last(t.path)}`, pf(...t.path)]),
        layers: set.under("layer").map((t) => [last(t.path), pf(...t.path)]),
        texts: typeRoles.map((t) => ({
            name: last(t.path),
            size: pf(...t.path, "size"),
            lineHeight: pf(...t.path, "line-height"),
            weight: pf(...t.path, "weight"),
        })),
    };
}

export function tailwindCss(themes: Theme[], set: TokenSet): string {
    const map = frameworkMap(themes, set);
    const lines: string[] = [];
    const add = (prefix: string, entries: [string, string][]) => {
        for (const [name, value] of entries) lines.push(`    --${prefix}-${name}: ${value};`);
    };

    const groups: [ColorGroup, string][] = [
        ["background", "background-color"],
        ["text", "text-color"],
        ["border", "border-color"],
        ["ring", "ring-color"],
        ["shadow", "box-shadow-color"],
    ];
    for (const [group, namespace] of groups) {
        add(namespace, map.colors.filter((c) => c.group === group).map((c) => [c.name, c.value]));
    }
    add("radius", map.radius);
    add("shadow", map.shadows);
    add("font", map.fonts);
    add("font-weight", map.fontWeights);
    add("ease", map.easings);
    add("transition-duration", map.durations);
    add("z-index", map.layers);
    add("spacing", map.spacing);
    for (const t of map.texts) {
        lines.push(`    --text-${t.name}: ${t.size};`);
        lines.push(`    --text-${t.name}--line-height: ${t.lineHeight};`);
        lines.push(`    --text-${t.name}--font-weight: ${t.weight};`);
    }

    return [
        ...customVariant("light", SCHEME_VARIANTS.light),
        ...customVariant("dark", SCHEME_VARIANTS.dark),
        "",
        "@theme inline {",
        ...lines,
        "}",
        "",
    ].join("\n");
}
