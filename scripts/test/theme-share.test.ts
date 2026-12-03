import assert from "node:assert/strict";
import { dirname, join } from "node:path";
import { test } from "node:test";
import { fileURLToPath } from "node:url";
import { deflateSync, inflateSync } from "node:zlib";
import { decodeShareCode, encodeShareCode, importOc1, loadThemeContext } from "../lib/theme.ts";
import type { ThemeFile } from "../lib/theme.ts";

const root = join(dirname(fileURLToPath(import.meta.url)), "..", "..");
const ctx = loadThemeContext(root);

const midnight: ThemeFile = {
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
        sans: { family: "Inter", files: ["fonts/Inter.ttf"], fallback: ["Noto Sans"] },
        mono: { family: "JetBrains Mono" },
    },
    apps: { oneclient: { "pixel-icons": false } },
};

const pack = (prefix: string, json: string) => prefix + deflateSync(Buffer.from(json, "utf8")).toString("base64url");
const oc1 = (value: unknown) => pack("OC1.", JSON.stringify(value));

const oneconfig = {
    v: 1,
    name: "Ocean",
    base: "polyglass",
    light: false,
    c: { bg: "#FF0E1116", surface: "#FF171B22", text: "#FFE6E9EF", text2: "#B3E6E9EF", border: "#1FFFFFFF", accent: "#FF4C8DFF" },
    corners: "soft",
    glass: 40,
};

test("a PT1 code round-trips without font files", () => {
    const code = encodeShareCode(midnight, ctx);
    assert.ok(code.startsWith("PT1."));
    assert.match(code.slice(4), /^[A-Za-z0-9_-]+$/);
    const back = decodeShareCode(code, ctx);
    const expected = structuredClone(midnight);
    delete expected.fonts!.sans!.files;
    assert.deepEqual(back, expected);
    assert.deepEqual(midnight.fonts!.sans!.files, ["fonts/Inter.ttf"]);
});

test("a PT1 code is zlib-deflated minified JSON in base64url", () => {
    const code = encodeShareCode(midnight, ctx);
    const json = inflateSync(Buffer.from(code.slice(4), "base64url")).toString("utf8");
    assert.ok(!json.includes("\n") && !json.includes(": "));
    assert.ok(!json.includes("Inter.ttf"));
    assert.equal(JSON.parse(json).id, "midnight");
    assert.ok(!code.includes("="));
});

test("PT1 codes over 4096 characters are rejected", () => {
    const random = (n: number) => Array.from({ length: n }, (_, i) => ((i * 2654435761) >>> 0).toString(36)).join("");
    const big = { ...midnight, apps: { oneclient: { blob: random(1200) } } };
    assert.throws(() => encodeShareCode(big, ctx), /4096/);
    const fits = { ...midnight, apps: { oneclient: { blob: random(200) } } };
    const code = encodeShareCode(fits, ctx);
    assert.ok(code.length <= 4096);
    assert.throws(() => decodeShareCode(code + "A".repeat(4097 - code.length), ctx), /4096/);
    assert.throws(() => decodeShareCode(pack("PT1.", JSON.stringify(big)), ctx), /4096/);
});

test("broken PT1 codes are rejected", () => {
    assert.throws(() => decodeShareCode("PT2.abc", ctx), /PT1\./);
    assert.throws(() => decodeShareCode("PT1.@@@", ctx), /base64url/);
    assert.throws(() => decodeShareCode("PT1." + Buffer.from("not deflate").toString("base64url"), ctx), /deflate/i);
    assert.throws(() => decodeShareCode(pack("PT1.", "{not json"), ctx), /JSON/);
    assert.throws(() => decodeShareCode(pack("PT1.", JSON.stringify({ ...midnight, id: "dark" })), ctx), /id/);
    assert.throws(() => decodeShareCode(pack("PT1.", "{}".padEnd(70000, " ")), ctx), /too large/);
});

test("PT1 decoding drops font files that slipped in", () => {
    const code = pack("PT1.", JSON.stringify(midnight));
    assert.equal(decodeShareCode(code, ctx).fonts!.sans!.files, undefined);
});

test("PT1 codes are trimmed", () => {
    assert.deepEqual(decodeShareCode(`  ${encodeShareCode(midnight, ctx)}\n`, ctx).id, "midnight");
});

test("an OC1 code imports as style, mode, seeds, radius scale and glass", () => {
    const theme = importOc1(oc1(oneconfig), "ocean", ctx);
    assert.deepEqual(theme, {
        format: 1,
        id: "ocean",
        name: "Ocean",
        style: "polyglass",
        mode: "dark",
        seeds: { background: "#0E1116", surface: "#171B22", text: "#E6E9EF", "text-secondary": "#E6E9EFB3", border: "#FFFFFF1F", accent: "#4C8DFF" },
        shape: { "radius-scale": 0.5 },
        glass: 40,
    });
});

test("OC1 styles, modes and corners map across", () => {
    const styles: [string, string][] = [["POLYFROSTED", "polyfrost"], ["polyglass", "polyglass"], ["Minecraft", "pixel"]];
    for (const [base, style] of styles) assert.equal(importOc1(oc1({ ...oneconfig, base }), "x", ctx).style, style);
    assert.equal(importOc1(oc1({ ...oneconfig, light: true }), "x", ctx).mode, "light");
    const corners: [string | undefined, number][] = [["rounded", 1], ["SOFT", 0.5], ["square", 0], [undefined, 1]];
    for (const [value, scale] of corners) {
        const input: Record<string, unknown> = { ...oneconfig, corners: value };
        if (value === undefined) delete input.corners;
        assert.equal(importOc1(oc1(input), "x", ctx).shape!["radius-scale"], scale);
    }
});

test("OC1 glass is kept for PolyGlass only and clamped", () => {
    assert.equal(importOc1(oc1({ ...oneconfig, base: "polyfrosted", glass: 50 }), "x", ctx).glass, undefined);
    assert.equal(importOc1(oc1({ ...oneconfig, glass: 250 }), "x", ctx).glass, 100);
    assert.equal(importOc1(oc1({ ...oneconfig, glass: -3 }), "x", ctx).glass, 0);
    assert.equal(importOc1(oc1({ ...oneconfig, glass: 41.9 }), "x", ctx).glass, 41);
    const none: Record<string, unknown> = { ...oneconfig };
    delete none.glass;
    assert.equal(importOc1(oc1(none), "x", ctx).glass, 0);
});

test("OC1 colors drop alpha where OneConfig does and keep it where it doesn't", () => {
    const c = { bg: "#800E1116", surface: "#80171B22", text: "#80E6E9EF", text2: "#80E6E9EF", border: "#80FFFFFF", accent: "#804C8DFF" };
    const seeds = importOc1(oc1({ ...oneconfig, c }), "x", ctx).seeds!;
    assert.deepEqual(seeds, { background: "#0E1116", surface: "#171B22", text: "#E6E9EF", "text-secondary": "#E6E9EF80", border: "#FFFFFF80", accent: "#4C8DFF" });
});

test("an OC1 code without an accent leaves the accent seed out", () => {
    const { accent, ...rest } = oneconfig.c;
    assert.ok(accent);
    assert.equal(importOc1(oc1({ ...oneconfig, c: rest }), "x", ctx).seeds!.accent, undefined);
    assert.equal(importOc1(oc1({ ...oneconfig, c: { ...rest, accent: null } }), "x", ctx).seeds!.accent, undefined);
});

test("OC1 names are cleaned the way OneConfig cleans them", () => {
    assert.equal(importOc1(oc1({ ...oneconfig, name: "  §aGreen\u0007 " }), "x", ctx).name, "aGreen");
    assert.equal(importOc1(oc1({ ...oneconfig, name: "" }), "x", ctx).name, "Custom");
    assert.equal(importOc1(oc1({ ...oneconfig, name: "A very long theme name that goes on" }), "x", ctx).name, "A very long theme name t");
});

test("broken OC1 codes are rejected", () => {
    const bad: [unknown, RegExp][] = [
        [{ ...oneconfig, v: 2 }, /version/],
        [{ ...oneconfig, base: "glass" }, /base/],
        [{ ...oneconfig, light: "no" }, /light/],
        [{ ...oneconfig, c: undefined }, /c/],
        [{ ...oneconfig, c: { ...oneconfig.c, bg: "#0E1116" } }, /bg/],
        [{ ...oneconfig, c: { ...oneconfig.c, text2: undefined } }, /text2/],
        [{ ...oneconfig, corners: "pointy" }, /corners/],
    ];
    for (const [value, message] of bad) assert.throws(() => importOc1(oc1(value), "x", ctx), message);
    assert.throws(() => importOc1("PT1.abc", "x", ctx), /OC1\./);
    assert.throws(() => importOc1("OC1." + "A".repeat(1030), "x", ctx), /1024/);
    assert.throws(() => importOc1(oc1({ ...oneconfig, name: "x".repeat(5000) }), "x", ctx), /too large/);
    assert.throws(() => importOc1(oc1(oneconfig), "Bad Id", ctx), /id/);
});
