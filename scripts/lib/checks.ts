import { composite, contrast, parseHex, toHex } from "./color.ts";
import { BACKGROUNDS, STATUSES } from "./themes.ts";
import type { Theme } from "./themes.ts";
import type { TokenSet } from "./tokens.ts";

export interface Check {
    theme: string;
    fg: string;
    bg: string;
    ratio: number;
    minimum: number;
    gated: boolean;
}

function pairs(theme: Theme): [string, string, number][] {
    const text = theme.contrast === "high" ? 7 : 4.5;
    const list: [string, string, number][] = [];
    for (const bg of BACKGROUNDS) {
        list.push(["text.primary", bg, 7]);
        list.push(["text.secondary", bg, text]);
        list.push(["text.link", bg, text]);
        list.push(["border.control", bg, 3]);
        for (const s of STATUSES) list.push([`status.${s}.text`, bg, text]);
    }
    for (const s of STATUSES) {
        list.push([`status.${s}.text`, `status.${s}.subtle`, text]);
        list.push([`status.${s}.on-solid`, `status.${s}.solid`, text]);
        list.push([`status.${s}.on-solid`, `status.${s}.solid+fill-hover`, 4.5]);
        list.push([`status.${s}.on-solid`, `status.${s}.solid+fill-pressed`, 4.5]);
    }
    list.push(["accent.on-solid", "accent.solid", text]);
    list.push(["accent.on-solid", "accent.solid+fill-hover", 4.5]);
    list.push(["accent.on-solid", "accent.solid+fill-pressed", 4.5]);
    list.push(["accent.ring", "bg.page", 3]);
    if (theme.contrast === "high") {
        list.push(["border.subtle", "bg.surface", 3]);
        list.push(["border.subtle", "bg.control", 3]);
        list.push(["accent.ring", "bg.surface", 3]);
    }
    return list;
}

function backdrops(theme: Theme, set: TokenSet): Record<string, string>[] {
    if (!theme.translucent) {
        const flat = (key: string) => toHex(parseHex(theme.colors[key]));
        return [Object.fromEntries(BACKGROUNDS.map((k) => [k, flat(k)]))];
    }

    const floor = (key: string, minimum: number) => {
        const c = parseHex(theme.colors[key]);
        return { ...c, a: Math.max(c.a, minimum) };
    };
    const s = theme.scheme;
    return ["#000000", "#FFFFFF"].map((world) => {
        const back = parseHex(world);
        const page = composite(floor("bg.page", set.number(`glass.${s}.floor.window`)), back);
        const on = (key: string) => toHex(composite(parseHex(theme.colors[key]), page));
        return {
            "bg.well": toHex(composite(floor("bg.well", set.number(`glass.${s}.floor.window`)), back)),
            "bg.page": toHex(page),
            "bg.chrome": toHex(composite(floor("bg.chrome", set.number(`glass.${s}.floor.sidebar`)), page)),
            "bg.surface": on("bg.surface"),
            "bg.control": on("bg.control"),
            "bg.overlay": toHex(composite(floor("bg.overlay", set.number(`glass.${s}.floor.popup`)), back)),
        };
    });
}

function backgrounds(theme: Theme, key: string, surfaces: Record<string, string>): string[] {
    if (key in surfaces) return [surfaces[key]];
    const [base, overlay] = key.split("+");
    const color = parseHex(theme.colors[base]);
    const unders = key.endsWith(".subtle") ? ["bg.surface"] : BACKGROUNDS;
    const fills = color.a < 1 ? unders.map((k) => composite(color, parseHex(surfaces[k]))) : [color];
    return fills.map((fill) => toHex(overlay ? composite(parseHex(theme.colors[`state.${overlay}`]), fill) : fill));
}

export function runChecks(themes: Theme[], set: TokenSet): Check[] {
    const results: Check[] = [];
    for (const theme of themes) {
        const worlds = backdrops(theme, set);
        for (const [fg, bg, minimum] of pairs(theme)) {
            const ratio = Math.min(
                ...worlds.flatMap((surfaces) => backgrounds(theme, bg, surfaces).map((back) => contrast(parseHex(theme.colors[fg]), parseHex(back)))),
            );
            results.push({ theme: theme.id, fg, bg, ratio, minimum, gated: !theme.translucent });
        }
    }
    return results;
}
