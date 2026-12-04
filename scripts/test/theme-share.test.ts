import assert from "node:assert/strict";
import { dirname, join } from "node:path";
import { test } from "node:test";
import { fileURLToPath } from "node:url";
import { deflateSync, inflateSync } from "node:zlib";
import { decodeShareCode, encodeShareCode, importOc1, loadThemeContext, resolveTheme } from "../lib/theme.ts";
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

test("PT1 encoding refuses a theme too large for any decoder to inflate", () => {
    const limit = ctx.rules.shareCode.maxJsonBytes;
    const wording = `The theme is too large to share. The limit is ${limit} bytes.`;
    assert.throws(() => encodeShareCode({ ...midnight, author: "a".repeat(limit) }, ctx), { message: wording });
    assert.throws(() => encodeShareCode({ ...midnight, apps: { oneclient: { blob: "b".repeat(limit) } } }, ctx), { message: wording });
    const json = (theme: ThemeFile) => Buffer.byteLength(JSON.stringify({ ...theme, fonts: { sans: { family: "Inter", fallback: ["Noto Sans"] }, mono: { family: "JetBrains Mono" } } }), "utf8");
    const fits = { ...midnight, author: "a".repeat(limit - json({ ...midnight, author: "" })) };
    assert.equal(json(fits), limit);
    assert.deepEqual(decodeShareCode(encodeShareCode(fits, ctx), ctx).author, fits.author);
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

test("an OC1 font other than the base's own font goes into the style's text slot", () => {
    const fonts = (base: string, font: string) => importOc1(oc1({ ...oneconfig, base, font }), "x", ctx).fonts;
    assert.deepEqual(fonts("polyfrosted", "minecraft"), { sans: { family: "Minecraft" } });
    assert.deepEqual(fonts("polyglass", "MINECRAFT"), { sans: { family: "Minecraft" } });
    assert.deepEqual(fonts("minecraft", "Poppins"), { pixel: { family: "Poppins" } });
});

test("an OC1 font that is the base's own, missing or unknown adds no fonts, as in OneConfig", () => {
    const cases: [string, unknown][] = [
        ["polyfrosted", "poppins"],
        ["polyglass", "poppins"],
        ["minecraft", "minecraft"],
        ["polyfrosted", undefined],
        ["minecraft", undefined],
        ["polyfrosted", "comic"],
        ["minecraft", "comic"],
        ["minecraft", 3],
        ["minecraft", null],
    ];
    for (const [base, font] of cases) {
        const input: Record<string, unknown> = { ...oneconfig, base, font };
        if (font === undefined) delete input.font;
        assert.equal(importOc1(oc1(input), "x", ctx).fonts, undefined, `${base} ${font}`);
    }
});

test("an imported OC1 font resolves to the family the built-in style uses for it", () => {
    const family = (style: string) => ctx.themes.find((t) => t.style === style && t.contrast === "normal")!.fontFamily[0];
    const resolved = (base: string, font: string) => resolveTheme(importOc1(oc1({ ...oneconfig, base, font }), "x", ctx), ctx).fonts;
    assert.deepEqual(resolved("polyfrosted", "minecraft"), { sans: { family: family("pixel") } });
    assert.deepEqual(resolved("minecraft", "poppins"), { pixel: { family: family("flat") } });
});

test("OC1 fonts go into the theme's font slots, cleaned and clamped as in OneConfig", () => {
    const fonts = {
        pixel: { family: "Big" },
        sans: { family: " \u0007Inter\u009F ", "size-adjust": 1.1 },
        mono: { family: "JetBrains Mono" },
        display: { family: `${"x".repeat(63)} yz`, "size-adjust": 2 },
    };
    assert.deepEqual(importOc1(oc1({ ...oneconfig, fonts }), "x", ctx).fonts, {
        sans: { family: "Inter", "size-adjust": 1.1 },
        display: { family: "x".repeat(63), "size-adjust": 1.25 },
        mono: { family: "JetBrains Mono" },
    });
    const small = importOc1(oc1({ ...oneconfig, fonts: { sans: { family: "Inter", "size-adjust": 0.5 } } }), "x", ctx).fonts;
    assert.deepEqual(small, { sans: { family: "Inter", "size-adjust": 0.75 } });
});

test("OC1 fonts skip unknown slots, broken entries, blank families and non-numeric sizes", () => {
    const fonts = {
        body: { family: "Comic" },
        sans: { family: "Pick", "size-adjust": "1.1" },
        mono: "Fira Code",
        display: { family: " \u0001 " },
    };
    assert.deepEqual(importOc1(oc1({ ...oneconfig, fonts }), "x", ctx).fonts, { sans: { family: "Pick" } });
    for (const bad of [[], "sans", 3, null, { body: { family: "Comic" } }, { display: { family: 3 } }]) {
        assert.equal(importOc1(oc1({ ...oneconfig, fonts: bad }), "x", ctx).fonts, undefined, JSON.stringify(bad));
    }
});

test("OneConfig's active OC1 text pick goes into the style's text slot and wins over the legacy font", () => {
    const fonts = (base: string, font: string | undefined, picks: unknown) => {
        const input: Record<string, unknown> = { ...oneconfig, base, font, fonts: picks };
        if (font === undefined) delete input.font;
        return importOc1(oc1(input), "x", ctx).fonts;
    };
    assert.deepEqual(fonts("polyglass", "minecraft", { pixel: { family: "Inter", "size-adjust": 1.1 }, sans: { family: "Ignored" } }), { sans: { family: "Inter", "size-adjust": 1.1 } });
    assert.deepEqual(fonts("polyglass", "minecraft", { sans: { family: "Inter" } }), { sans: { family: "Minecraft" } });
    assert.deepEqual(fonts("minecraft", "poppins", { sans: { family: "Inter" }, pixel: { family: "Ignored" } }), { pixel: { family: "Inter" } });
    assert.deepEqual(fonts("minecraft", "poppins", { pixel: { family: "Inter" } }), { pixel: { family: "Poppins" } });
    assert.deepEqual(fonts("minecraft", undefined, { pixel: { family: "Inter" } }), { pixel: { family: "Inter" } });
    assert.equal(fonts("minecraft", undefined, { sans: { family: "Inter" } }), undefined);
    assert.deepEqual(fonts("polyfrosted", "minecraft", { mono: { family: "Fira Code" } }), { sans: { family: "Minecraft" }, mono: { family: "Fira Code" } });
    assert.deepEqual(fonts("polyfrosted", "minecraft", { pixel: { family: " " } }), { sans: { family: "Minecraft" } });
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
