import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { test } from "node:test";
import { fileURLToPath } from "node:url";
import { schemaProblem, themeSchemaJson } from "../emit/theme.ts";
import { validateSchema } from "../lib/schema.ts";
import { loadThemeContext, validateRules, validateTheme } from "../lib/theme.ts";

const root = join(dirname(fileURLToPath(import.meta.url)), "..", "..");
const ctx = loadThemeContext(root);

const minimal = { format: 1, id: "midnight", name: "Midnight", style: "polyfrost", mode: "dark" };

const example = {
    $schema: "https://raw.githubusercontent.com/Polyfrost/polyfrost-design-system/main/spec/theme.schema.json",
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
        sans: { family: "Inter", files: ["fonts/Inter.ttf"] },
        mono: { family: "JetBrains Mono" },
    },
    apps: { oneclient: { "pixel-icons": false } },
};

function with_(change: (t: any) => void): unknown {
    const copy: any = structuredClone(minimal);
    change(copy);
    return copy;
}

test("the example in spec/theme.md is valid", () => {
    assert.deepEqual(validateTheme(example, ctx), []);
    assert.deepEqual(validateTheme(minimal, ctx), []);
});

test("every field the format allows is accepted", () => {
    const full = with_((t) => {
        t.author = "Someone";
        t.seeds = Object.fromEntries(Object.keys(ctx.rules.seeds).map((s) => [s, "#123456"]));
        t.tokens = { "bg.page": "#123456", scrim: "#000000AA", "shadow.color": "#abcdef" };
        t["high-contrast"] = { "text.primary": "#FFFFFF" };
        t.shape = { "radius-scale": 1.5 };
        t.glass = 0;
        t.fonts = {
            sans: { family: "Inter", files: ["fonts/Inter.ttf"], fallback: ["Noto Sans"], "size-adjust": 0.75 },
            display: { family: "Inter Display", "size-adjust": 1.25 },
            mono: { family: "JetBrains Mono" },
            pixel: { family: "Minecraft", "pixel-size": 10 },
        };
        t.apps = { oneclient: { "pixel-icons": true }, oneconfig: {} };
    });
    assert.deepEqual(validateTheme(full, ctx), []);
    for (const style of ["polyfrost", "polyglass", "pixel"]) {
        for (const mode of ["dark", "light"]) assert.deepEqual(validateTheme({ ...minimal, style, mode }, ctx), []);
    }
});

const rejected: [string, (t: any) => void, string][] = [
    ["no format", (t) => delete t.format, "format"],
    ["no id", (t) => delete t.id, "id"],
    ["no name", (t) => delete t.name, "name"],
    ["no style", (t) => delete t.style, "style"],
    ["no mode", (t) => delete t.mode, "mode"],
    ["format 2", (t) => (t.format = 2), "format"],
    ["an uppercase id", (t) => (t.id = "Midnight"), "id"],
    ["an id with a space", (t) => (t.id = "mid night"), "id"],
    ["a built-in id", (t) => (t.id = "dark"), "id"],
    ["another built-in id", (t) => (t.id = "light-glass-hc"), "id"],
    ["an empty name", (t) => (t.name = ""), "name"],
    ["an unknown style", (t) => (t.style = "glass"), "style"],
    ["an unknown mode", (t) => (t.mode = "auto"), "mode"],
    ["a short color", (t) => (t.seeds = { accent: "#12345" }), "seeds.accent"],
    ["a three digit color", (t) => (t.seeds = { accent: "#FFF" }), "seeds.accent"],
    ["a named color", (t) => (t.seeds = { accent: "red" }), "seeds.accent"],
    ["an unknown seed", (t) => (t.seeds = { primary: "#123456" }), "seeds"],
    ["an unknown token", (t) => (t.tokens = { "bg.nope": "#123456" }), "tokens"],
    ["a shadow token", (t) => (t.tokens = { "shadow.raised": "#123456" }), "tokens"],
    ["a bad high contrast color", (t) => (t["high-contrast"] = { "bg.page": "#GGGGGG" }), "high-contrast.bg.page"],
    ["an unknown high contrast token", (t) => (t["high-contrast"] = { primary: "#FFFFFF" }), "high-contrast"],
    ["a radius scale over 1.5", (t) => (t.shape = { "radius-scale": 1.6 }), "shape.radius-scale"],
    ["a negative radius scale", (t) => (t.shape = { "radius-scale": -0.1 }), "shape.radius-scale"],
    ["an unknown shape field", (t) => (t.shape = { corners: "soft" }), "shape"],
    ["glass over 100", (t) => (t.glass = 101), "glass"],
    ["negative glass", (t) => (t.glass = -1), "glass"],
    ["glass as a string", (t) => (t.glass = "60"), "glass"],
    ["a font without a family", (t) => (t.fonts = { sans: { files: ["a.ttf"] } }), "fonts.sans.family"],
    ["an unknown font slot", (t) => (t.fonts = { serif: { family: "Georgia" } }), "fonts"],
    ["a size adjust under 0.75", (t) => (t.fonts = { sans: { family: "Inter", "size-adjust": 0.7 } }), "fonts.sans.size-adjust"],
    ["a size adjust over 1.25", (t) => (t.fonts = { sans: { family: "Inter", "size-adjust": 1.3 } }), "fonts.sans.size-adjust"],
    ["a zero pixel size", (t) => (t.fonts = { pixel: { family: "Minecraft", "pixel-size": 0 } }), "fonts.pixel.pixel-size"],
    ["files that are not a list", (t) => (t.fonts = { sans: { family: "Inter", files: "a.ttf" } }), "fonts.sans.files"],
    ["app settings that are not an object", (t) => (t.apps = { oneclient: 5 }), "apps.oneclient"],
    ["an unknown top-level field", (t) => (t.colors = {}), "(root)"],
];

for (const [name, change, path] of rejected) {
    test(`the schema rejects ${name}`, () => {
        const problems = validateTheme(with_(change), ctx);
        assert.ok(problems.length > 0, "no problem reported");
        assert.ok(problems.some((p) => p.startsWith(`${path}: `)), `expected a problem at ${path}, got ${JSON.stringify(problems)}`);
    });
}

test("the schema rejects values that are not objects", () => {
    for (const value of [null, [], "theme", 1]) assert.ok(validateTheme(value, ctx).length > 0);
});

test("the schema rejects keys that only exist on Object.prototype", () => {
    for (const key of ["constructor", "toString", "hasOwnProperty"]) {
        assert.ok(validateTheme({ ...minimal, [key]: 1 }, ctx).length > 0, key);
        assert.ok(validateTheme({ ...minimal, seeds: { [key]: "#000000" } }, ctx).length > 0, `seeds.${key}`);
    }
});

test("tokens and high-contrast take exactly the semantic color tokens", () => {
    const schema = JSON.parse(themeSchemaJson(ctx));
    const names = schema.$defs.tokens.propertyNames.enum;
    const fromFiles = Object.keys(ctx.themes.find((t) => t.id === "dark")!.colors);
    assert.deepEqual(names, fromFiles);
    assert.equal(names.length, 42);
    assert.ok(names.includes("scrim") && names.includes("shadow.color") && names.includes("status.info.border"));
    assert.ok(!names.includes("shadow.raised"));
    assert.deepEqual(schema.properties["high-contrast"], schema.properties.tokens);
});

test("the schema takes its seeds from the rules and reserves every built-in id", () => {
    const schema = JSON.parse(themeSchemaJson(ctx));
    assert.deepEqual(Object.keys(schema.properties.seeds.properties), Object.keys(ctx.rules.seeds));
    assert.deepEqual(Object.keys(ctx.rules.seeds), ["background", "surface", "text", "text-secondary", "border", "accent", "danger", "success", "warning", "info"]);
    assert.deepEqual([...schema.properties.id.not.enum].sort(), ctx.themes.map((t) => t.id).sort());
    assert.equal(schema.$schema, "https://json-schema.org/draft/2020-12/schema");
});

test("the validator refuses keywords it does not know", () => {
    assert.throws(() => validateSchema({ type: "array", uniqueItems: true }, []), /uniqueItems/);
});

test("the validator follows local references", () => {
    const schema = { $defs: { n: { type: "integer", minimum: 2 } }, type: "object", properties: { a: { $ref: "#/$defs/n" } } };
    assert.deepEqual(validateSchema(schema, { a: 3 }), []);
    assert.equal(validateSchema(schema, { a: 1 }).length, 1);
    assert.equal(validateSchema(schema, { a: 2.5 }).length, 1);
});

test("a stale or missing schema is reported", () => {
    const generated = themeSchemaJson(ctx);
    assert.equal(schemaProblem(generated, generated), undefined);
    assert.match(schemaProblem(undefined, generated) ?? "", /spec\/theme\.schema\.json is missing/);
    assert.match(schemaProblem(generated.replace('"scrim",', ""), generated) ?? "", /spec\/theme\.schema\.json is out of date/);
    assert.match(schemaProblem(generated.replace(/\n/g, "\r\n"), generated) ?? "", /out of date/);
});

test("the committed schema is current", () => {
    const committed = readFileSync(join(root, "spec", "theme.schema.json"), "utf8");
    assert.equal(schemaProblem(committed, themeSchemaJson(ctx)), undefined);
});

test("the schema output is deterministic", () => {
    const json = themeSchemaJson(ctx);
    assert.equal(themeSchemaJson(ctx), json);
    assert.ok(json.endsWith("}\n") && !json.includes("\r"));
});

test("the rules data only names real tokens, seeds and operations", () => {
    const ids = ctx.themes.map((t) => t.id);
    assert.deepEqual(validateRules(ctx.rules, ctx.tokens, ids), []);
    const broken = structuredClone(ctx.rules) as any;
    broken.rules[0].set["bg.nope"] = { seed: "background" };
    broken.rules[1].set["bg.chrome"] = { op: "blend", from: "#000000", to: "#FFFFFF" };
    broken.rules[2].if = { hasSeed: "primary" };
    broken.base.pixel.dark = "dark-pixel-old";
    assert.deepEqual(validateRules(broken, ctx.tokens, ids), [
        'base.pixel.dark: "dark-pixel-old" is not a built-in theme.',
        'rules.0.set: "bg.nope" is not a semantic color token.',
        'rules.1.set.bg.chrome: unknown operation "blend".',
        'rules.2.if.hasSeed: "primary" is not a seed.',
    ]);
});

test("the glass section names real styles and tokens and a positive reference", () => {
    const ids = ctx.themes.map((t) => t.id);
    const broken = structuredClone(ctx.rules) as any;
    broken.glass = { styles: ["glass"], reference: 0, tokens: ["bg.nope"], baseAlpha: { primary: ["bg.page"], surface: ["bg.nope"] } };
    assert.deepEqual(validateRules(broken, ctx.tokens, ids), [
        'glass.styles: "glass" is not a style.',
        "glass.reference: must be a number above 0.",
        'glass.tokens.0: "bg.nope" is not a semantic color token.',
        'glass.baseAlpha: "primary" is not a seed.',
        'glass.baseAlpha.surface.0: "bg.nope" is not a semantic color token.',
    ]);
    broken.glass = { styles: ["polyglass"], reference: 100, tokens: [], baseAlpha: { surface: "bg.surface" } };
    assert.deepEqual(validateRules(broken, ctx.tokens, ids), ["glass.baseAlpha.surface: must be a list of tokens."]);
    delete broken.glass;
    assert.deepEqual(validateRules(broken, ctx.tokens, ids), ["glass: must be an object with styles, reference, tokens and baseAlpha."]);
});

test("the OC1 font section covers every base and names real slots", () => {
    const ids = ctx.themes.map((t) => t.id);
    const broken = structuredClone(ctx.rules) as any;
    delete broken.oc1.font.native.minecraft;
    broken.oc1.font.native.polyglass = "comic";
    broken.oc1.font.slots.pixel = "body";
    delete broken.oc1.font.slots.polyglass;
    broken.oc1.font.families.poppins = "";
    assert.deepEqual(validateRules(broken, ctx.tokens, ids), [
        'oc1.font.native.polyglass: must be one of poppins, minecraft.',
        'oc1.font.native.minecraft: must be one of poppins, minecraft.',
        "oc1.font.families.poppins: must be a family name.",
        'oc1.font.slots.polyglass: must be one of sans, display, mono, pixel.',
        'oc1.font.slots.pixel: must be one of sans, display, mono, pixel.',
    ]);
    delete broken.oc1.font;
    assert.deepEqual(validateRules(broken, ctx.tokens, ids), ["oc1.font: must be an object with native, families and slots."]);
});

test("the OC1 fonts limits fit the theme schema", () => {
    const ids = ctx.themes.map((t) => t.id);
    const broken = structuredClone(ctx.rules) as any;
    broken.oc1.fonts.familyMaxLength = 0;
    broken.oc1.fonts.sizeAdjust = { min: 0.5, max: 1.25 };
    assert.deepEqual(validateRules(broken, ctx.tokens, ids), [
        "oc1.fonts.familyMaxLength: must be a whole number above 0.",
        "oc1.fonts.sizeAdjust: must be a range within 0.75 to 1.25.",
    ]);
    broken.oc1.fonts.sizeAdjust = { min: 1.2, max: 0.8 };
    assert.deepEqual(validateRules(broken, ctx.tokens, ids).slice(1), ["oc1.fonts.sizeAdjust: must be a range within 0.75 to 1.25."]);
    delete broken.oc1.fonts;
    assert.deepEqual(validateRules(broken, ctx.tokens, ids), ["oc1.fonts: must be an object with familyMaxLength, sizeAdjust, textSlots and slots."]);
});

test("the OC1 fonts slots name real font slots for every OC1 font", () => {
    const ids = ctx.themes.map((t) => t.id);
    const broken = structuredClone(ctx.rules) as any;
    delete broken.oc1.fonts.textSlots.poppins;
    broken.oc1.fonts.textSlots.minecraft = "body";
    broken.oc1.fonts.slots = ["display", "body"];
    assert.deepEqual(validateRules(broken, ctx.tokens, ids), [
        "oc1.fonts.textSlots.poppins: must be one of sans, display, mono, pixel.",
        "oc1.fonts.textSlots.minecraft: must be one of sans, display, mono, pixel.",
        "oc1.fonts.slots.1: must be one of sans, display, mono, pixel.",
    ]);
    broken.oc1.fonts.slots = "display";
    assert.deepEqual(validateRules(broken, ctx.tokens, ids), ["oc1.fonts: must be an object with familyMaxLength, sizeAdjust, textSlots and slots."]);
});

test("a rule's styles filter only names real styles", () => {
    const ids = ctx.themes.map((t) => t.id);
    const broken = structuredClone(ctx.rules) as any;
    broken.rules[0].styles = ["polyfrost", "glass"];
    broken.rules[1].styles = "pixel";
    assert.deepEqual(validateRules(broken, ctx.tokens, ids), ['rules.0.styles: "glass" is not a style.', "rules.1.styles: must be a list of styles."]);
    assert.ok(ctx.rules.rules.some((r: any) => Array.isArray(r.styles) && !r.styles.includes("pixel")), "no rule skips the pixel style");
});
