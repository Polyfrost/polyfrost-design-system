import { parseHex } from "../lib/color.ts";
import type { Theme } from "../lib/themes.ts";
import type { ShadowLayer, Token, TokenSet, TypographyValue } from "../lib/tokens.ts";

const PACKAGE = "org.polyfrost.design.tokens";

const words = (parts: string[]) => parts.flatMap((p) => p.split("-")).filter(Boolean);
const pascal = (parts: string[]) => words(parts).map((w) => w[0].toUpperCase() + w.slice(1)).join("");
const camel = (parts: string[]) => {
    const p = pascal(parts);
    return p[0].toLowerCase() + p.slice(1);
};
const screaming = (parts: string[], numericPrefix = "S") => {
    const name = words(parts).join("_").toUpperCase();
    return /^\d/.test(name) ? `${numericPrefix}${name}` : name;
};

export function argb(hex: string): string {
    const c = parseHex(hex);
    const v = ((Math.round(c.a * 255) << 24) | (c.r << 16) | (c.g << 8) | c.b) >>> 0;
    return `0x${v.toString(16).toUpperCase().padStart(8, "0")}.toInt()`;
}

const float = (n: number) => `${n}f`;
const str = (s: string) => JSON.stringify(s);

function file(body: string[]): string {
    return [`package ${PACKAGE}`, "", ...body].join("\n") + "\n";
}

function valObject(name: string, entries: [string, string, string][]): string[] {
    return [`public object ${name} {`, ...entries.map(([n, type, value]) => `    @JvmField public val ${n}: ${type} = ${value}`), "}", ""];
}

function dims(set: TokenSet, prefix: string, numericPrefix = "S"): [string, string, string][] {
    return set.under(prefix).map((t) => [screaming(t.path.slice(1), numericPrefix), "Float", float(set.dimension(t.path.join(".")))]);
}

function nums(set: TokenSet, prefix: string, type: "Float" | "Int"): [string, string, string][] {
    return set.under(prefix).map((t) => {
        const v = set.number(t.path.join("."));
        return [screaming(t.path.slice(1)), type, type === "Int" ? String(v) : float(v)];
    });
}

function palette(set: TokenSet): string {
    const entries = set.under("color").map((t): [string, string, string] => [screaming(t.path.slice(1), "C"), "Int", argb(set.color(t.path.join(".")))]);
    return file(valObject("Palette", entries));
}

function foundation(set: TokenSet): string {
    const body: string[] = [];
    body.push(...valObject("Space", dims(set, "space")));
    body.push(...valObject("Layout", dims(set, "layout")));
    body.push(...valObject("Radius", dims(set, "radius")));
    const control = ["sm", "md", "lg", "xl"].map((s): [string, string, string] => {
        const d = (k: string) => float(set.dimension(`size.control.${s}.${k}`));
        return [s.toUpperCase(), "ControlMetrics", `ControlMetrics(${d("height")}, ${d("padding-x")}, ${d("icon")})`];
    });
    body.push(...valObject("ControlSizes", control));
    body.push(...valObject("Sizes", [["HIT_TARGET", "Float", float(set.dimension("size.hit-target"))]]));
    body.push(...valObject("BorderWidth", dims(set, "border-width")));
    body.push(...valObject("Focus", dims(set, "focus")));
    body.push(...valObject("Opacity", nums(set, "opacity", "Float")));
    const durations = set.under("duration").map((t): [string, string, string] =>
        t.type === "duration" ? [screaming(t.path.slice(1)), "Int", String(set.duration(t.path.join(".")))] : [screaming(t.path.slice(1)), "Float", float(set.number(t.path.join(".")))],
    );
    body.push(...valObject("Durations", durations));
    const easings = set.under("easing").map((t): [string, string, string] => {
        const [a, b, c, d] = set.valueOf(t.path.join(".")) as number[];
        return [screaming(t.path.slice(1)), "CubicBezier", `CubicBezier(${float(a)}, ${float(b)}, ${float(c)}, ${float(d)})`];
    });
    body.push(...valObject("Easings", easings));
    body.push(...valObject("Spring", nums(set, "spring", "Float")));
    body.push(
        ...valObject(
            "Motion",
            set.under("motion").map((t): [string, string, string] => [screaming(t.path.slice(1)), "Float", float(t.type === "dimension" ? set.dimension(t.path.join(".")) : set.number(t.path.join(".")))]),
        ),
    );
    body.push(...valObject("Layers", nums(set, "layer", "Int")));
    return file(body);
}

function typography(set: TokenSet): string {
    const body: string[] = [];
    const families = set.under("font.family").map((t): [string, string, string] => [screaming(t.path.slice(2)), "String", str((set.valueOf(t.path.join(".")) as string[])[0])]);
    const weights = set.under("font.weight").map((t): [string, string, string] => [`WEIGHT_${screaming(t.path.slice(2))}`, "Int", String(set.valueOf(t.path.join(".")))]);
    body.push(...valObject("Fonts", [...families, ...weights]));
    const roles = set.under("type").map((t): [string, string, string] => {
        const v = set.valueOf(t.path.join(".")) as TypographyValue;
        return [screaming(t.path.slice(1)), "TypeRole", `TypeRole(${float(parseFloat(v.fontSize))}, ${float(parseFloat(v.lineHeight))}, ${v.fontWeight})`];
    });
    body.push(...valObject("TypeScale", roles));
    return file(body);
}

function glass(set: TokenSet): string {
    const body = ["public object PolyGlass {"];
    const entry = (t: Token, depth: number): string => {
        const name = screaming(t.path.slice(depth));
        const path = t.path.join(".");
        if (t.type === "color") return `        @JvmField public val ${name}: Int = ${argb(set.color(path))}`;
        if (t.type === "dimension") return `        @JvmField public val ${name}: Float = ${float(set.dimension(path))}`;
        if (t.type === "duration") return `        @JvmField public val ${name}: Int = ${set.duration(path)}`;
        return `        @JvmField public val ${name}: Float = ${float(set.number(path))}`;
    };
    for (const group of ["dark", "light", "effect"]) {
        body.push(`    public object ${pascal([group])} {`);
        body.push(...set.under(`glass.${group}`).map((t) => entry(t, 2)));
        body.push("    }", "");
    }
    body.pop();
    body.push("}");
    return file(body);
}

function shadowList(layers: ShadowLayer[], enabled: boolean): string {
    if (!enabled) return "emptyList()";
    const items = layers.map((l) => `ShadowLayer(${float(parseFloat(l.offsetX))}, ${float(parseFloat(l.offsetY))}, ${float(parseFloat(l.blur))}, ${float(parseFloat(l.spread))}, ${argb(l.color)})`);
    return `listOf(${items.join(", ")})`;
}

function themes(list: Theme[]): string {
    const roles = Object.keys(list[0].colors);
    const levels = Object.keys(list[0].shadows);
    const props: [string, string][] = [
        ["scheme", "Scheme"],
        ["style", "Style"],
        ["contrast", "Contrast"],
        ["translucent", "Boolean"],
        ["ringWidth", "Float"],
        ["radiusScale", "Float"],
        ["shadowsEnabled", "Boolean"],
        ["fontFamily", "String"],
        ...roles.map((r): [string, string] => [camel(r.split(".")), "Int"]),
        ...levels.map((l): [string, string] => [camel(["shadow", l]), "List<ShadowLayer>"]),
    ];
    const body = ["public class Theme internal constructor(", ...props.map(([n, t]) => `    public val ${n}: ${t},`), ")", "", "public object Themes {"];
    const enumOf = (v: string) => v[0].toUpperCase() + v.slice(1);
    for (const t of list) {
        const args = [
            `Scheme.${enumOf(t.scheme)}`,
            `Style.${enumOf(t.style)}`,
            `Contrast.${enumOf(t.contrast)}`,
            String(t.translucent),
            float(t.ringWidth),
            float(t.radiusScale),
            String(t.shadowsEnabled),
            str(t.fontFamily[0]),
            ...roles.map((r) => argb(t.colors[r])),
            ...levels.map((l) => shadowList(t.shadows[l], t.shadowsEnabled)),
        ];
        body.push(`    @JvmField public val ${screaming(t.id.split("-"))}: Theme = Theme(`, ...args.map((a) => `        ${a},`), "    )", "");
    }
    body.push(`    @JvmField public val ALL: List<Theme> = listOf(${list.map((t) => screaming(t.id.split("-"))).join(", ")})`, "");
    body.push("    @JvmStatic public fun of(scheme: Scheme, style: Style, contrast: Contrast): Theme =");
    body.push("        ALL.first { it.scheme == scheme && it.style == style && it.contrast == contrast }");
    body.push("}");
    return file(body);
}

export function kotlinSources(set: TokenSet, list: Theme[]): Record<string, string> {
    return {
        "Palette.kt": palette(set),
        "Foundation.kt": foundation(set),
        "Typography.kt": typography(set),
        "PolyGlass.kt": glass(set),
        "Themes.kt": themes(list),
    };
}
