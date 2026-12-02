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
            "bg.well": toHex(page),
            "bg.page": toHex(page),
            "bg.chrome": toHex(composite(floor("bg.chrome", set.number(`glass.${s}.floor.sidebar`)), page)),
            "bg.surface": on("bg.surface"),
            "bg.control": on("bg.control"),
            "bg.overlay": toHex(composite(floor("bg.overlay", set.number(`glass.${s}.floor.popup`)), back)),
        };
    });
}

function background(theme: Theme, key: string, surfaces: Record<string, string>): string {
    if (key in surfaces) return surfaces[key];
    const [base, overlay] = key.split("+");
    const under = key.endsWith(".subtle") ? parseHex(surfaces["bg.surface"]) : parseHex("#000000");
    let color = parseHex(theme.colors[base]);
    if (color.a < 1) color = composite(color, under);
    if (overlay) color = composite(parseHex(theme.colors[`state.${overlay}`]), color);
    return toHex(color);
}

export function runChecks(themes: Theme[], set: TokenSet): Check[] {
    const results: Check[] = [];
    for (const theme of themes) {
        const worlds = backdrops(theme, set);
        for (const [fg, bg, minimum] of pairs(theme)) {
            const ratio = Math.min(
                ...worlds.map((surfaces) => {
                    const back = parseHex(background(theme, bg, surfaces));
                    return contrast(parseHex(theme.colors[fg]), back);
                }),
            );
            results.push({ theme: theme.id, fg, bg, ratio, minimum, gated: !theme.translucent });
        }
    }
    return results;
}
