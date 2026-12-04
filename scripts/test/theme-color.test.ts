import assert from "node:assert/strict";
import { dirname, join } from "node:path";
import { test } from "node:test";
import { fileURLToPath } from "node:url";
import { blackOrWhite, fillForLabel, flatten, GAMUT_STEPS, GAMUT_TOLERANCE, mixOklch, normalizeHex, oklch, parseHex, ratio, readable } from "../lib/color.ts";
import { loadRules } from "../lib/theme.ts";

const rules = loadRules(join(dirname(fileURLToPath(import.meta.url)), "..", "..", "spec", "theme-rules.json"));
const { achromaticChroma, readableStep } = rules.color;
const mix = (a: string, b: string, t: number) => mixOklch(a, b, t, achromaticChroma);
const lch = (hex: string) => oklch(parseHex(hex));
const hueGap = (a: number, b: number) => Math.min(Math.abs(a - b), 360 - Math.abs(a - b));

test("the rules data uses the same gamut settings as the generator", () => {
    assert.equal(rules.color.gamutTolerance, GAMUT_TOLERANCE);
    assert.equal(rules.color.gamutSteps, GAMUT_STEPS);
});

test("OKLCH of known colors", () => {
    const [l, c, h] = lch("#FF0000");
    assert.ok(Math.abs(l - 0.62796) < 1e-4 && Math.abs(c - 0.25768) < 1e-4 && Math.abs(h - 29.234) < 1e-2);
    const [wl, wc] = lch("#FFFFFF");
    assert.ok(Math.abs(wl - 1) < 1e-6 && wc < 1e-6);
});

test("normalizeHex uppercases and drops a full alpha", () => {
    assert.equal(normalizeHex("#abcdef"), "#ABCDEF");
    assert.equal(normalizeHex("#abcdefff"), "#ABCDEF");
    assert.equal(normalizeHex("#abcdef80"), "#ABCDEF80");
});

test("mix at 0 and 1 returns the ends", () => {
    for (const [a, b] of [["#405DFF", "#11171C"], ["#D93637", "#FFFFFF"], ["#000000", "#00864F"], ["#FFA90880", "#007DAF"]]) {
        assert.equal(mix(a, b, 0), normalizeHex(a));
        assert.equal(mix(a, b, 1), normalizeHex(b));
    }
});

test("mix of black and white halfway is OKLCH lightness 0.5", () => {
    assert.equal(mix("#000000", "#FFFFFF", 0.5), "#636363");
    assert.equal(mix("#FFFFFF", "#000000", 0.5), "#636363");
});

test("mixing toward black or white keeps the hue", () => {
    for (const color of ["#405DFF", "#D93637", "#00864F", "#11171C"]) {
        const [l, , h] = lch(color);
        const darker = lch(mix(color, "#000000", 0.04));
        assert.ok(hueGap(darker[2], h) < 2, `${color} changed hue toward black`);
        assert.ok(Math.abs(darker[0] - l * 0.96) < 0.006, `${color} lightness toward black`);
        const lighter = lch(mix(color, "#FFFFFF", 0.04));
        assert.ok(hueGap(lighter[2], h) < 2, `${color} changed hue toward white`);
    }
});

test("mix takes the short way round the hue circle", () => {
    const [, , h] = lch(mix("#FF0000", "#FF00AA", 0.5));
    const [, , a] = lch("#FF0000");
    const [, , b] = lch("#FF00AA");
    assert.ok(b > 300 && a < 40);
    assert.ok(h > b || h < a, `hue ${h} went the long way`);
});

test("mix interpolates alpha", () => {
    assert.equal(mix("#FF000000", "#FF0000", 0.5), "#FF000080");
    assert.equal(mix("#FF0000", "#FF0000", 0.5), "#FF0000");
});

test("black or white picks the label that reads better", () => {
    assert.equal(blackOrWhite("#FFFF00"), "#000000");
    assert.equal(blackOrWhite("#FFA908"), "#000000");
    assert.equal(blackOrWhite("#00008B"), "#FFFFFF");
    assert.equal(blackOrWhite("#405DFF"), "#FFFFFF");
    assert.equal(blackOrWhite("#405DFF40"), "#FFFFFF");
});

test("black or white can pick the label for the worst of several fills", () => {
    const states = (fill: string, hover: string, pressed: string) => [fill, flatten(hover, fill), flatten(pressed, fill)];
    assert.equal(blackOrWhite("#2F6BFF"), "#000000");
    assert.equal(blackOrWhite(states("#2F6BFF", "#0000000F", "#0000001F")), "#FFFFFF");
    assert.equal(blackOrWhite(["#FFFF00"]), "#000000");
    assert.equal(blackOrWhite(states("#E5484D", "#00000014", "#00000024")), "#000000");
});

test("fillForLabel keeps a fill that one label already reads on", () => {
    assert.equal(fillForLabel("#C62A2F", ["#00000014", "#00000024"], 4.5, readableStep), "#C62A2F");
    assert.equal(fillForLabel("#ffa908", ["#00000014", "#00000024"], 4.5, readableStep), "#FFA908");
});

test("fillForLabel moves the fill away from the better label until a label reads in every state", () => {
    const cases: [string, string[], number][] = [
        ["#E5484D", ["#00000014", "#00000024"], 1],
        ["#2F6BFF", ["#0000000F", "#0000001F"], -1],
    ];
    for (const [fill, overlays, direction] of cases) {
        const moved = fillForLabel(fill, overlays, 4.5, readableStep);
        assert.ok(moved && moved !== fill, `${fill} did not move`);
        const states = [moved, ...overlays.map((o) => flatten(o, moved))];
        const label = blackOrWhite(states);
        for (const s of states) assert.ok(ratio(label, s) >= 4.5, `${fill} -> ${moved}: ${label} on ${s}`);
        const [l, c, h] = lch(fill);
        const [ml, mc, mh] = lch(moved);
        assert.equal(Math.sign(ml - l), direction, `${fill} moved the wrong way`);
        assert.ok(hueGap(h, mh) < 3 && mc <= c + 0.002, `${fill} changed hue or gained chroma`);
        assert.ok(Math.abs(ml - l) < 0.15, `${fill} moved too far`);
    }
});

test("readable keeps a color that already passes", () => {
    assert.equal(readable("#FFFFFF", ["#11171C"], 7, readableStep), "#FFFFFF");
    assert.equal(readable("#d5dbff", ["#11171C"], 7, readableStep), "#D5DBFF");
});

test("readable moves only lightness, just far enough", () => {
    const cases: [string, string[], number][] = [
        ["#405DFF", ["#11171C"], 4.5],
        ["#405DFF", ["#E2E6F8"], 4.5],
        ["#D93637", ["#171F24"], 7],
        ["#00864F", ["#11171C", "#1F262C", "#1A2229"], 4.5],
    ];
    for (const [color, backgrounds, target] of cases) {
        const result = readable(color, backgrounds, target, readableStep);
        assert.ok(result, `${color} found nothing`);
        for (const bg of backgrounds) assert.ok(ratio(result, bg) >= target, `${result} on ${bg}`);
        const [, c, h] = lch(color);
        const [, rc, rh] = lch(result);
        assert.ok(hueGap(h, rh) < 3, `${color} -> ${result} changed hue`);
        assert.ok(rc <= c + 0.002, `${color} -> ${result} gained chroma`);
        assert.ok(Math.min(...backgrounds.map((bg) => ratio(result, bg))) < target * 1.05, `${result} went further than needed`);
    }
});

test("readable keeps the alpha of the color", () => {
    const result = readable("#405DFFE6", ["#11171C"], 4.5, readableStep);
    assert.ok(result && result.endsWith("E6"));
    assert.ok(ratio(result, "#11171C") >= 4.5);
});

test("readable tries the other direction before giving up", () => {
    const result = readable("#555555", ["#777777", "#000000"], 3, readableStep);
    assert.ok(result, "found nothing");
    for (const bg of ["#777777", "#000000"]) assert.ok(ratio(result, bg) >= 3, `${result} on ${bg}`);
});

test("readable gives up when the target can't be met", () => {
    assert.equal(readable("#405DFF", ["#767676"], 7, readableStep), undefined);
    assert.equal(readable("#405DFF26", ["#11171C"], 4.5, readableStep), undefined);
    assert.equal(readable("#FFFFFF", ["#000000", "#FFFFFF"], 5, readableStep), undefined);
});
