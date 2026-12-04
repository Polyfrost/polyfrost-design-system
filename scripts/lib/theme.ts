import { readFileSync } from "node:fs";
import { join } from "node:path";
import { deflateSync, inflateSync } from "node:zlib";
import { runChecks } from "./checks.ts";
import type { Check } from "./checks.ts";
import { blackOrWhite, fillForLabel, flatten, mixOklch, normalizeHex, parseHex, ratio, readable, toHex, toHex8, withAlpha } from "./color.ts";
import { validateSchema } from "./schema.ts";
import type { JsonSchema } from "./schema.ts";
import { buildThemes, SCHEMES } from "./themes.ts";
import type { Scheme, Theme } from "./themes.ts";
import { loadTokens, TokenSet } from "./tokens.ts";
import type { Token } from "./tokens.ts";

export type ThemeStyle = "polyfrost" | "polyglass" | "pixel";
export type FontSlotName = "sans" | "display" | "mono" | "pixel";

export interface FontSlot {
    family: string;
    files?: string[];
    fallback?: string[];
    "size-adjust"?: number;
    "pixel-size"?: number;
}

export interface ThemeFile {
    $schema?: string;
    format: 1;
    id: string;
    name: string;
    author?: string;
    style: ThemeStyle;
    mode: Scheme;
    seeds?: Record<string, string>;
    tokens?: Record<string, string>;
    "high-contrast"?: Record<string, string>;
    shape?: { "radius-scale"?: number };
    glass?: number;
    fonts?: Partial<Record<FontSlotName, FontSlot>>;
    apps?: Record<string, Record<string, unknown>>;
}

export type ColorExpr =
    | string
    | { seed: string }
    | { token: string }
    | { base: string }
    | { mode: Record<Scheme, ColorExpr> }
    | { op: "mix"; from: ColorExpr; to: ColorExpr; amount: number }
    | { op: "alpha"; color: ColorExpr; amount: NumberExpr }
    | { op: "blackOrWhite"; on: ColorExpr[] }
    | { op: "readable"; color: ColorExpr; on: ColorExpr[]; target: number; fallback: ColorExpr }
    | { op: "flatten"; color: ColorExpr; over: ColorExpr }
    | { op: "fillForLabel"; fill: ColorExpr; label?: ColorExpr; overlays: ColorExpr[]; target: number; fallback: ColorExpr };

export type NumberExpr = number | { alphaOf: ColorExpr };

export type Condition = { hasSeed: string } | { anySeed: string[]; noSeed?: string[] } | { op: "below"; color: ColorExpr; on: ColorExpr; target: number };

export interface Rule {
    if?: Condition;
    styles?: ThemeStyle[];
    set: Record<string, ColorExpr>;
}

export interface Oc1Color {
    seed: string;
    opaque: boolean;
    required: boolean;
}

export interface ThemeRules {
    format: number;
    base: Record<ThemeStyle, Record<Scheme, string>>;
    seeds: Record<string, string>;
    rules: Rule[];
    highContrast: { accent: Rule[]; derive: Rule[]; ringWidth: string; glass: number };
    glass: { styles: ThemeStyle[]; reference: number; tokens: string[]; baseAlpha: Record<string, string[]> };
    color: { achromaticChroma: number; gamutTolerance: number; gamutSteps: number; readableStep: number };
    shareCode: { prefix: string; maxLength: number; compression: string; encoding: string; maxJsonBytes: number };
    oc1: {
        prefix: string;
        maxLength: number;
        maxJsonBytes: number;
        compression: string;
        encoding: string;
        version: number;
        styles: Record<string, ThemeStyle>;
        modes: Record<"true" | "false", Scheme>;
        colorOrder: string;
        colors: Record<string, Oc1Color>;
        corners: Record<string, number>;
        defaultCorners: string;
        font: { native: Record<string, string>; families: Record<string, string>; slots: Record<ThemeStyle, FontSlotName> };
        fonts: { familyMaxLength: number; sizeAdjust: { min: number; max: number }; textSlots: Record<string, FontSlotName>; slots: FontSlotName[] };
        glass: { min: number; max: number; default: number; styles: ThemeStyle[] };
        name: { maxLength: number; default: string; remove: string[]; removeControl: boolean };
    };
}

export interface ResolvedTheme {
    id: string;
    name: string;
    style: ThemeStyle;
    mode: Scheme;
    contrast: "normal" | "high";
    colors: Record<string, string>;
    radiusScale: number;
    glass: number | null;
    ringWidth: number;
    translucent: boolean;
    fonts: Partial<Record<FontSlotName, FontSlot>>;
}

export interface ThemeContext {
    themes: Theme[];
    set: TokenSet;
    rules: ThemeRules;
    tokens: string[];
    schema: JsonSchema;
}

const COLOR = "^#(?:[0-9A-Fa-f]{6}|[0-9A-Fa-f]{8})$";
const FONT_SLOTS: FontSlotName[] = ["sans", "display", "mono", "pixel"];
const SIZE_ADJUST = { min: 0.75, max: 1.25 };
const BASE_FILES = ["color", "foundation", "typography", "contrast", "styles/polyglass", "styles/pixel"];

const isObject = (value: unknown): value is Record<string, unknown> => !!value && typeof value === "object" && !Array.isArray(value);
const listed = (problems: string[]) => problems.map((p) => `  ${p}`).join("\n");

export function loadRules(file: string): ThemeRules {
    return JSON.parse(readFileSync(file, "utf8")) as ThemeRules;
}

export function themeSchema(tokens: string[], reserved: string[], rules: ThemeRules): JsonSchema {
    const color = { $ref: "#/$defs/color" };
    return {
        $schema: "https://json-schema.org/draft/2020-12/schema",
        $id: "https://raw.githubusercontent.com/Polyfrost/polyfrost-design-system/main/spec/theme.schema.json",
        title: "Polyfrost theme",
        type: "object",
        required: ["format", "id", "name", "style", "mode"],
        additionalProperties: false,
        properties: {
            $schema: { type: "string" },
            format: { const: 1 },
            id: { type: "string", pattern: "^[a-z0-9-]+$", not: { enum: reserved } },
            name: { type: "string", minLength: 1 },
            author: { type: "string" },
            style: { enum: Object.keys(rules.base) },
            mode: { enum: SCHEMES },
            seeds: { type: "object", additionalProperties: false, properties: Object.fromEntries(Object.keys(rules.seeds).map((s) => [s, color])) },
            tokens: { $ref: "#/$defs/tokens" },
            "high-contrast": { $ref: "#/$defs/tokens" },
            shape: { type: "object", additionalProperties: false, properties: { "radius-scale": { type: "number", minimum: 0, maximum: 1.5 } } },
            glass: { type: "number", minimum: 0, maximum: 100 },
            fonts: { type: "object", additionalProperties: false, properties: Object.fromEntries(FONT_SLOTS.map((s) => [s, { $ref: "#/$defs/font" }])) },
            apps: { type: "object", additionalProperties: { type: "object" } },
        },
        $defs: {
            color: { type: "string", pattern: COLOR },
            tokens: { type: "object", propertyNames: { enum: tokens }, additionalProperties: color },
            font: {
                type: "object",
                required: ["family"],
                additionalProperties: false,
                properties: {
                    family: { type: "string", minLength: 1 },
                    files: { type: "array", items: { type: "string", minLength: 1 } },
                    fallback: { type: "array", items: { type: "string", minLength: 1 } },
                    "size-adjust": { type: "number", minimum: SIZE_ADJUST.min, maximum: SIZE_ADJUST.max },
                    "pixel-size": { type: "number", exclusiveMinimum: 0 },
                },
            },
        },
    };
}

export function createThemeContext(themes: Theme[], set: TokenSet, rules: ThemeRules): ThemeContext {
    const tokens = Object.keys(themes[0].colors);
    return { themes, set, rules, tokens, schema: themeSchema(tokens, themes.map((t) => t.id), rules) };
}

export function loadThemeContext(root: string): ThemeContext {
    const tokenDir = join(root, "tokens");
    const base = BASE_FILES.flatMap((f) => loadTokens(join(tokenDir, `${f}.tokens.json`)));
    const set = new TokenSet(base);
    const roleTokens = Object.fromEntries(SCHEMES.map((s) => [s, loadTokens(join(tokenDir, "themes", `${s}.tokens.json`))])) as Record<Scheme, Token[]>;
    const schemeSets = Object.fromEntries(SCHEMES.map((s) => [s, new TokenSet(base, roleTokens[s])])) as Record<Scheme, TokenSet>;
    return createThemeContext(buildThemes(set, schemeSets, roleTokens), set, loadRules(join(root, "spec", "theme-rules.json")));
}

export function validateTheme(value: unknown, ctx: ThemeContext): string[] {
    return validateSchema(ctx.schema, value);
}

export function validateRules(rules: ThemeRules, tokens: string[], themeIds: string[]): string[] {
    const problems: string[] = [];
    const seeds = Object.keys(rules.seeds ?? {});
    const token = (name: unknown, at: string) => {
        if (!tokens.includes(name as string)) problems.push(`${at}: ${JSON.stringify(name)} is not a semantic color token.`);
    };
    const seed = (name: unknown, at: string) => {
        if (!seeds.includes(name as string)) problems.push(`${at}: ${JSON.stringify(name)} is not a seed.`);
    };
    const number = (value: unknown, at: string) => {
        if (isObject(value) && "alphaOf" in value) color(value.alphaOf, `${at}.alphaOf`);
        else if (typeof value !== "number") problems.push(`${at}: must be a number or {"alphaOf": ...}.`);
    };
    const color = (expr: unknown, at: string): void => {
        if (typeof expr === "string") {
            if (!new RegExp(COLOR).test(expr)) problems.push(`${at}: ${JSON.stringify(expr)} is not a color.`);
            return;
        }
        if (!isObject(expr)) {
            problems.push(`${at}: must be a color or an expression.`);
            return;
        }
        if ("seed" in expr) return seed(expr.seed, at);
        if ("token" in expr) return token(expr.token, at);
        if ("base" in expr) return token(expr.base, at);
        if ("mode" in expr) {
            for (const m of SCHEMES) color(isObject(expr.mode) ? expr.mode[m] : undefined, `${at}.mode.${m}`);
            return;
        }
        switch (expr.op) {
            case "mix":
                color(expr.from, `${at}.from`);
                color(expr.to, `${at}.to`);
                return number(expr.amount, `${at}.amount`);
            case "alpha":
                color(expr.color, `${at}.color`);
                return number(expr.amount, `${at}.amount`);
            case "blackOrWhite":
                if (!Array.isArray(expr.on) || !expr.on.length) problems.push(`${at}.on: must be a list of colors.`);
                else expr.on.forEach((e, i) => color(e, `${at}.on.${i}`));
                return;
            case "readable":
                color(expr.color, `${at}.color`);
                if (!Array.isArray(expr.on) || !expr.on.length) problems.push(`${at}.on: must be a list of colors.`);
                else expr.on.forEach((e, i) => color(e, `${at}.on.${i}`));
                number(expr.target, `${at}.target`);
                return color(expr.fallback, `${at}.fallback`);
            case "flatten":
                color(expr.color, `${at}.color`);
                return color(expr.over, `${at}.over`);
            case "fillForLabel":
                color(expr.fill, `${at}.fill`);
                if (expr.label !== undefined) color(expr.label, `${at}.label`);
                if (!Array.isArray(expr.overlays)) problems.push(`${at}.overlays: must be a list of colors.`);
                else expr.overlays.forEach((e, i) => color(e, `${at}.overlays.${i}`));
                number(expr.target, `${at}.target`);
                return color(expr.fallback, `${at}.fallback`);
            default:
                problems.push(`${at}: unknown operation ${JSON.stringify(expr.op)}.`);
        }
    };
    const steps = (list: unknown, at: string) => {
        if (!Array.isArray(list)) {
            problems.push(`${at}: must be a list of rules.`);
            return;
        }
        list.forEach((step: unknown, i) => {
            const here = `${at}.${i}`;
            if (!isObject(step) || !isObject(step.set)) {
                problems.push(`${here}.set: must be an object.`);
                return;
            }
            if (step.styles !== undefined) {
                if (!Array.isArray(step.styles)) problems.push(`${here}.styles: must be a list of styles.`);
                else for (const st of step.styles) if (!Object.hasOwn(rules.base ?? {}, st)) problems.push(`${here}.styles: ${JSON.stringify(st)} is not a style.`);
            }
            const cond = step.if;
            if (cond !== undefined) {
                if (isObject(cond) && "hasSeed" in cond) seed(cond.hasSeed, `${here}.if.hasSeed`);
                else if (isObject(cond) && "anySeed" in cond) {
                    for (const key of ["anySeed", "noSeed"]) {
                        const list = cond[key];
                        if (list === undefined && key === "noSeed") continue;
                        if (!Array.isArray(list) || !list.length) problems.push(`${here}.if.${key}: must be a list of seeds.`);
                        else list.forEach((name, j) => seed(name, `${here}.if.${key}.${j}`));
                    }
                }
                else if (isObject(cond) && cond.op === "below") {
                    color(cond.color, `${here}.if.color`);
                    color(cond.on, `${here}.if.on`);
                    number(cond.target, `${here}.if.target`);
                } else problems.push(`${here}.if: must be {"hasSeed": ...}, {"anySeed": [...]} or {"op": "below", ...}.`);
            }
            for (const [key, expr] of Object.entries(step.set)) {
                token(key, `${here}.set`);
                color(expr, `${here}.set.${key}`);
            }
        });
    };

    if (rules.format !== 1) problems.push(`format: must be 1.`);
    for (const [style, modes] of Object.entries(rules.base ?? {})) {
        for (const m of SCHEMES) if (!themeIds.includes(modes?.[m])) problems.push(`base.${style}.${m}: ${JSON.stringify(modes?.[m])} is not a built-in theme.`);
    }
    for (const [s, t] of Object.entries(rules.seeds ?? {})) token(t, `seeds.${s}`);
    steps(rules.rules, "rules");
    steps(rules.highContrast?.accent, "highContrast.accent");
    steps(rules.highContrast?.derive, "highContrast.derive");
    const glass = rules.glass;
    if (!isObject(glass) || !Array.isArray(glass.styles) || !Array.isArray(glass.tokens) || !isObject(glass.baseAlpha)) problems.push("glass: must be an object with styles, reference, tokens and baseAlpha.");
    else {
        for (const st of glass.styles) if (!Object.hasOwn(rules.base ?? {}, st)) problems.push(`glass.styles: ${JSON.stringify(st)} is not a style.`);
        if (typeof glass.reference !== "number" || !(glass.reference > 0)) problems.push("glass.reference: must be a number above 0.");
        glass.tokens.forEach((name, i) => token(name, `glass.tokens.${i}`));
        for (const [s, list] of Object.entries(glass.baseAlpha)) {
            seed(s, "glass.baseAlpha");
            if (!Array.isArray(list)) problems.push(`glass.baseAlpha.${s}: must be a list of tokens.`);
            else list.forEach((name, i) => token(name, `glass.baseAlpha.${s}.${i}`));
        }
    }
    const font = rules.oc1?.font;
    if (!isObject(font) || !isObject(font.native) || !isObject(font.families) || !isObject(font.slots)) problems.push("oc1.font: must be an object with native, families and slots.");
    else {
        const known = Object.keys(font.families);
        for (const base of Object.keys(rules.oc1.styles ?? {})) {
            if (!known.includes(font.native[base])) problems.push(`oc1.font.native.${base}: must be one of ${known.join(", ")}.`);
        }
        for (const [name, family] of Object.entries(font.families)) {
            if (typeof family !== "string" || !family) problems.push(`oc1.font.families.${name}: must be a family name.`);
        }
        for (const style of new Set(Object.values(rules.oc1.styles ?? {}))) {
            if (!FONT_SLOTS.includes(font.slots[style])) problems.push(`oc1.font.slots.${style}: must be one of ${FONT_SLOTS.join(", ")}.`);
        }
    }
    const fonts = rules.oc1?.fonts;
    if (!isObject(fonts) || !isObject(fonts.sizeAdjust) || !isObject(fonts.textSlots) || !Array.isArray(fonts.slots)) {
        problems.push("oc1.fonts: must be an object with familyMaxLength, sizeAdjust, textSlots and slots.");
    } else {
        if (!Number.isInteger(fonts.familyMaxLength) || !(fonts.familyMaxLength > 0)) problems.push("oc1.fonts.familyMaxLength: must be a whole number above 0.");
        const { min, max } = fonts.sizeAdjust;
        if (!(typeof min === "number" && typeof max === "number" && SIZE_ADJUST.min <= min && min <= max && max <= SIZE_ADJUST.max)) {
            problems.push(`oc1.fonts.sizeAdjust: must be a range within ${SIZE_ADJUST.min} to ${SIZE_ADJUST.max}.`);
        }
        for (const name of Object.keys(rules.oc1.font?.families ?? {})) {
            if (!FONT_SLOTS.includes(fonts.textSlots[name])) problems.push(`oc1.fonts.textSlots.${name}: must be one of ${FONT_SLOTS.join(", ")}.`);
        }
        fonts.slots.forEach((slot, i) => {
            if (!FONT_SLOTS.includes(slot)) problems.push(`oc1.fonts.slots.${i}: must be one of ${FONT_SLOTS.join(", ")}.`);
        });
    }
    return problems;
}

interface Env {
    seeds: Record<string, string>;
    base: Record<string, string>;
    tokens: Record<string, string>;
    mode: Scheme;
    style: ThemeStyle;
    rules: ThemeRules;
    rgbSeeds: string[];
}

function evalNumber(expr: NumberExpr, env: Env): number {
    return typeof expr === "number" ? expr : parseHex(evalColor(expr.alphaOf, env)).a;
}

function evalColor(expr: ColorExpr, env: Env): string {
    if (typeof expr === "string") return normalizeHex(expr);
    if ("seed" in expr) {
        const value = env.seeds[expr.seed] !== undefined ? normalizeHex(env.seeds[expr.seed]) : env.base[env.rules.seeds[expr.seed]];
        return env.rgbSeeds.includes(expr.seed) ? toHex(parseHex(value)) : value;
    }
    if ("token" in expr) return env.tokens[expr.token];
    if ("base" in expr) return env.base[expr.base];
    if ("mode" in expr) return evalColor(expr.mode[env.mode], env);
    switch (expr.op) {
        case "mix":
            return mixOklch(evalColor(expr.from, env), evalColor(expr.to, env), expr.amount, env.rules.color.achromaticChroma);
        case "alpha":
            return withAlpha(evalColor(expr.color, env), evalNumber(expr.amount, env));
        case "blackOrWhite":
            return blackOrWhite(expr.on.map((e) => evalColor(e, env)));
        case "readable": {
            const found = readable(evalColor(expr.color, env), expr.on.map((e) => evalColor(e, env)), expr.target, env.rules.color.readableStep);
            return found ?? evalColor(expr.fallback, env);
        }
        case "flatten":
            return flatten(evalColor(expr.color, env), evalColor(expr.over, env));
        case "fillForLabel": {
            const label = expr.label === undefined ? undefined : evalColor(expr.label, env);
            const found = fillForLabel(evalColor(expr.fill, env), expr.overlays.map((e) => evalColor(e, env)), expr.target, env.rules.color.readableStep, label);
            return found ?? evalColor(expr.fallback, env);
        }
    }
}

function holds(cond: Condition, env: Env): boolean {
    if ("hasSeed" in cond) return env.seeds[cond.hasSeed] !== undefined;
    if ("anySeed" in cond) return cond.anySeed.some((s) => env.seeds[s] !== undefined) && !(cond.noSeed ?? []).some((s) => env.seeds[s] !== undefined);
    return ratio(evalColor(cond.color, env), evalColor(cond.on, env)) < cond.target;
}

function apply(steps: Rule[], env: Env): void {
    for (const step of steps) {
        if (step.styles && !step.styles.includes(env.style)) continue;
        if (step.if && !holds(step.if, env)) continue;
        const values = Object.entries(step.set).map(([key, expr]) => [key, evalColor(expr, env)] as const);
        for (const [key, value] of values) env.tokens[key] = value;
    }
}

function glassed(hex: string, glass: number, reference: number): string {
    const color = parseHex(hex);
    const alpha = Math.round(color.a * 255);
    if (alpha >= 255) return hex;
    return toHex8({ ...color, a: Math.round(255 - ((255 - alpha) * glass) / reference) / 255 });
}

function baseOf(style: ThemeStyle, mode: Scheme, ctx: ThemeContext): Theme {
    const id = ctx.rules.base[style][mode];
    return ctx.themes.find((t) => t.id === id)!;
}

export function resolveTheme(file: ThemeFile, ctx: ThemeContext, options: { highContrast?: boolean } = {}): ResolvedTheme {
    const problems = validateTheme(file, ctx);
    if (problems.length) throw new Error(`The theme is invalid:\n${listed(problems)}`);

    const base = baseOf(file.style, file.mode, ctx);
    const scale = ctx.rules.glass;
    const glassStyle = scale.styles.includes(file.style);
    const rgbSeeds = glassStyle ? Object.keys(scale.baseAlpha) : [];
    const env: Env = { seeds: file.seeds ?? {}, base: base.colors, tokens: { ...base.colors }, mode: file.mode, style: file.style, rules: ctx.rules, rgbSeeds };
    apply(ctx.rules.rules, env);
    if (glassStyle) {
        for (const [s, keys] of Object.entries(scale.baseAlpha)) {
            const seed = env.seeds[s];
            if (seed === undefined) continue;
            for (const key of keys) env.tokens[key] = toHex8({ ...parseHex(env.tokens[key]), a: parseHex(seed.length === 9 ? seed : base.colors[key]).a });
        }
    }
    for (const [key, value] of Object.entries(file.tokens ?? {})) env.tokens[key] = normalizeHex(value);

    const high = !!options.highContrast;
    let glass: number | null = file.style === "polyglass" ? (file.glass ?? null) : 0;
    if (glassStyle) {
        const amount = high ? ctx.rules.highContrast.glass : (file.glass ?? scale.reference);
        for (const key of scale.tokens) env.tokens[key] = glassed(env.tokens[key], amount, scale.reference);
    }
    let ringWidth = base.ringWidth;
    if (high) {
        const hc = ctx.rules.highContrast;
        apply(hc.accent, env);
        apply(hc.derive, env);
        for (const [key, value] of Object.entries(file["high-contrast"] ?? {})) env.tokens[key] = normalizeHex(value);
        ringWidth = ctx.set.dimension(hc.ringWidth);
        glass = hc.glass;
    }

    return {
        id: file.id,
        name: file.name,
        style: file.style,
        mode: file.mode,
        contrast: high ? "high" : "normal",
        colors: Object.fromEntries(ctx.tokens.map((k) => [k, env.tokens[k]])),
        radiusScale: file.shape?.["radius-scale"] ?? base.radiusScale,
        glass,
        ringWidth,
        translucent: file.style === "polyglass" && glass !== 0,
        fonts: file.fonts ?? {},
    };
}

export function contrastReport(resolved: ResolvedTheme, ctx: ThemeContext): Check[] {
    const base = baseOf(resolved.style, resolved.mode, ctx);
    const theme: Theme = {
        ...base,
        id: resolved.id,
        contrast: resolved.contrast,
        colors: resolved.colors,
        ringWidth: resolved.ringWidth,
        radiusScale: resolved.radiusScale,
        translucent: resolved.translucent,
    };
    return runChecks([theme], ctx.set).map((c) => ({ ...c, gated: false }));
}

function unpack(code: string, prefix: string, maxLength: number, maxJsonBytes: number): unknown {
    const trimmed = code.trim();
    if (!trimmed.startsWith(prefix)) throw new Error(`The code must start with "${prefix}".`);
    if (trimmed.length > maxLength) throw new Error(`The code is ${trimmed.length} characters long. The limit is ${maxLength}.`);
    const body = trimmed.slice(prefix.length);
    if (!/^[A-Za-z0-9_-]*$/.test(body)) throw new Error("The code is not valid base64url.");
    let bytes: Buffer;
    try {
        bytes = inflateSync(Buffer.from(body, "base64url"), { maxOutputLength: maxJsonBytes });
    } catch (error) {
        if ((error as { code?: string }).code === "ERR_BUFFER_TOO_LARGE") throw new Error(`The theme in the code is too large. The limit is ${maxJsonBytes} bytes.`);
        throw new Error(`The code is not valid deflate data: ${(error as Error).message}`);
    }
    try {
        return JSON.parse(bytes.toString("utf8"));
    } catch {
        throw new Error("The code does not hold valid JSON.");
    }
}

function withoutFontFiles<T>(theme: T): T {
    if (!isObject(theme) || !isObject(theme.fonts)) return theme;
    const fonts = Object.fromEntries(
        Object.entries(theme.fonts).map(([slot, font]) => {
            if (!isObject(font)) return [slot, font];
            const { files: _files, ...rest } = font;
            return [slot, rest];
        }),
    );
    return { ...theme, fonts };
}

export function encodeShareCode(theme: ThemeFile, ctx: ThemeContext): string {
    const problems = validateTheme(theme, ctx);
    if (problems.length) throw new Error(`The theme is invalid:\n${listed(problems)}`);
    const { prefix, maxLength, maxJsonBytes } = ctx.rules.shareCode;
    const json = JSON.stringify(withoutFontFiles(theme));
    if (Buffer.byteLength(json, "utf8") > maxJsonBytes) throw new Error(`The theme is too large to share. The limit is ${maxJsonBytes} bytes.`);
    const code = prefix + deflateSync(Buffer.from(json, "utf8"), { level: 9 }).toString("base64url");
    if (code.length > maxLength) throw new Error(`The code is ${code.length} characters long. The limit is ${maxLength}.`);
    return code;
}

export function decodeShareCode(code: string, ctx: ThemeContext): ThemeFile {
    const { prefix, maxLength, maxJsonBytes } = ctx.rules.shareCode;
    const theme = withoutFontFiles(unpack(code, prefix, maxLength, maxJsonBytes));
    const problems = validateTheme(theme, ctx);
    if (problems.length) throw new Error(`The code holds an invalid theme:\n${listed(problems)}`);
    return theme as ThemeFile;
}

function isControl(ch: string): boolean {
    const c = ch.charCodeAt(0);
    return c <= 0x1f || (c >= 0x7f && c <= 0x9f);
}

function cleanName(raw: string, rule: ThemeRules["oc1"]["name"]): string {
    const kept = [...raw].filter((ch) => !rule.remove.includes(ch) && !(rule.removeControl && isControl(ch))).join("");
    return kept.trim().slice(0, rule.maxLength).trim() || rule.default;
}

function oc1Fonts(raw: unknown, rule: ThemeRules["oc1"]["fonts"]): Partial<Record<FontSlotName, FontSlot>> {
    const picks: Partial<Record<FontSlotName, FontSlot>> = {};
    if (!isObject(raw)) return picks;
    for (const slot of FONT_SLOTS) {
        const entry = Object.hasOwn(raw, slot) ? raw[slot] : undefined;
        if (!isObject(entry) || typeof entry.family !== "string") continue;
        const family = [...entry.family].filter((ch) => !isControl(ch)).join("").trim().slice(0, rule.familyMaxLength).trim();
        if (!family) continue;
        const size = entry["size-adjust"];
        picks[slot] = typeof size === "number" && Number.isFinite(size)
            ? { family, "size-adjust": Math.max(rule.sizeAdjust.min, Math.min(rule.sizeAdjust.max, size)) }
            : { family };
    }
    return picks;
}

export function importOc1(code: string, id: string, ctx: ThemeContext): ThemeFile {
    const rule = ctx.rules.oc1;
    const root = unpack(code, rule.prefix, rule.maxLength, rule.maxJsonBytes);
    if (!isObject(root)) throw new Error("The OC1 code does not hold an object.");
    if (typeof root.v !== "number" || Math.trunc(root.v) !== rule.version) throw new Error(`Only OC1 version ${rule.version} can be imported.`);
    const base = typeof root.base === "string" ? root.base.toLowerCase() : undefined;
    if (!base || !Object.hasOwn(rule.styles, base)) throw new Error(`The OC1 base ${JSON.stringify(root.base)} is not one of ${Object.keys(rule.styles).join(", ")}.`);
    if (typeof root.light !== "boolean") throw new Error("The OC1 light flag must be true or false.");
    if (!isObject(root.c)) throw new Error("The OC1 colors (c) are missing.");

    const seeds: Record<string, string> = {};
    for (const [key, target] of Object.entries(rule.colors)) {
        const raw = root.c[key];
        if (raw === undefined || raw === null) {
            if (target.required) throw new Error(`The OC1 color ${key} is missing.`);
            continue;
        }
        if (typeof raw !== "string" || !/^#[0-9A-Fa-f]{8}$/.test(raw)) throw new Error(`The OC1 color ${key} must be #AARRGGBB.`);
        seeds[target.seed] = normalizeHex(`#${raw.slice(3)}${target.opaque ? "FF" : raw.slice(1, 3)}`);
    }

    let corners = rule.defaultCorners;
    if (typeof root.corners === "string") {
        const value = root.corners.toLowerCase();
        if (!Object.hasOwn(rule.corners, value)) throw new Error(`The OC1 corners ${JSON.stringify(root.corners)} are not one of ${Object.keys(rule.corners).join(", ")}.`);
        corners = value;
    }

    const style = rule.styles[base];
    const theme: ThemeFile = {
        format: 1,
        id,
        name: cleanName(typeof root.name === "string" ? root.name : "", rule.name),
        style,
        mode: rule.modes[String(root.light) as "true" | "false"],
        seeds,
        shape: { "radius-scale": rule.corners[corners] },
    };
    if (rule.glass.styles.includes(style)) {
        const raw = typeof root.glass === "number" && Number.isFinite(root.glass) ? Math.trunc(root.glass) : rule.glass.default;
        theme.glass = Math.max(rule.glass.min, Math.min(rule.glass.max, raw));
    }
    const native = rule.font.native[base];
    const named = typeof root.font === "string" ? root.font.toLowerCase() : undefined;
    const font = named && Object.hasOwn(rule.font.families, named) ? named : native;
    const picked = oc1Fonts(root.fonts, rule.fonts);
    const chosen: Partial<Record<FontSlotName, FontSlot>> = {};
    for (const slot of rule.fonts.slots) if (picked[slot]) chosen[slot] = picked[slot];
    const text = picked[rule.fonts.textSlots[font]] ?? (font !== native ? { family: rule.font.families[font] } : undefined);
    if (text) chosen[rule.font.slots[style]] = text;
    const fonts = Object.fromEntries(FONT_SLOTS.flatMap((slot) => (chosen[slot] ? [[slot, chosen[slot]]] : [])));
    if (Object.keys(fonts).length) theme.fonts = fonts;
    const problems = validateTheme(theme, ctx);
    if (problems.length) throw new Error(`The imported theme is invalid:\n${listed(problems)}`);
    return theme;
}
