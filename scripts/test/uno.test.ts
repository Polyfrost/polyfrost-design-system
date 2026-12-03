import assert from "node:assert/strict";
import { existsSync } from "node:fs";
import { dirname, join } from "node:path";
import { test } from "node:test";
import { fileURLToPath, pathToFileURL } from "node:url";
import { unoPreset } from "../emit/uno.ts";
import { tokensCss } from "../emit/web.ts";
import { buildThemes, SCHEMES } from "../lib/themes.ts";
import { loadTokens, TokenSet } from "../lib/tokens.ts";
import type { Scheme } from "../lib/themes.ts";
import type { Token } from "../lib/tokens.ts";

const tokenDir = join(dirname(fileURLToPath(import.meta.url)), "..", "..", "tokens");
const base = ["color", "foundation", "typography", "contrast", "styles/polyglass", "styles/pixel"].flatMap((f) => loadTokens(join(tokenDir, `${f}.tokens.json`)));
const baseSet = new TokenSet(base);
const roleTokens = Object.fromEntries(SCHEMES.map((s) => [s, loadTokens(join(tokenDir, "themes", `${s}.tokens.json`))])) as Record<Scheme, Token[]>;
const schemeSets = Object.fromEntries(SCHEMES.map((s) => [s, new TokenSet(base, roleTokens[s])])) as Record<Scheme, TokenSet>;
const themes = buildThemes(baseSet, schemeSets, roleTokens);

const tokens = tokensCss(themes, baseSet);
const files = unoPreset(themes, baseSet);
const source = files["preset.js"];
const defined = new Set([...tokens.matchAll(/^\s*(--pf-[a-z0-9-]+):/gm)].map((m) => m[1]));
const load = () => import(`data:text/javascript;base64,${Buffer.from(source).toString("base64")}`);

test("it returns preset.js and preset.d.ts", () => {
    assert.deepEqual(Object.keys(files).sort(), ["preset.d.ts", "preset.js"]);
    assert.match(files["preset.d.ts"], /export declare function presetPolyfrost\(\): Preset;/);
    assert.match(files["preset.d.ts"], /export default presetPolyfrost;/);
    assert.doesNotMatch(source, /^import /m);
});

test("the preset is exported by name and as default and has the preset shape", async () => {
    const mod = await load();
    assert.equal(mod.default, mod.presetPolyfrost);
    const preset = mod.presetPolyfrost();
    assert.equal(preset.name, "@polyfrost/design-system");
    for (const key of ["backgroundColor", "textColor", "borderColor", "shadowColor", "borderRadius", "boxShadow", "fontFamily", "fontWeight", "fontSize", "easing", "duration", "spacing", "zIndex"]) {
        assert.ok(Object.keys(preset.theme[key]).length > 0, key);
    }
});

const expected: [string, string, string][] = [
    ["backgroundColor", "page", "bg-page"],
    ["backgroundColor", "well", "bg-well"],
    ["backgroundColor", "chrome", "bg-chrome"],
    ["backgroundColor", "surface", "bg-surface"],
    ["backgroundColor", "control", "bg-control"],
    ["backgroundColor", "overlay", "bg-overlay"],
    ["textColor", "primary", "text-primary"],
    ["textColor", "secondary", "text-secondary"],
    ["textColor", "link", "text-link"],
    ["textColor", "disabled", "text-disabled"],
    ["borderColor", "subtle", "border-subtle"],
    ["borderColor", "control", "border-control"],
    ["borderColor", "selected", "border-selected"],
    ["backgroundColor", "accent", "accent-solid"],
    ["textColor", "on-accent", "accent-on-solid"],
    ["borderColor", "accent", "accent-ring"],
    ["backgroundColor", "danger", "status-danger-solid"],
    ["backgroundColor", "danger-subtle", "status-danger-subtle"],
    ["textColor", "danger", "status-danger-text"],
    ["textColor", "on-danger", "status-danger-on-solid"],
    ["borderColor", "danger", "status-danger-border"],
    ["backgroundColor", "hover", "state-hover"],
    ["backgroundColor", "scrim", "scrim"],
    ["shadowColor", "tint", "shadow-color"],
];

test("the owner's short color names map to the right variables, with bg-control and border-control apart", async () => {
    const { theme } = (await load()).presetPolyfrost();
    for (const [key, name, role] of expected) assert.equal(theme[key][name], `var(--pf-${role})`, `${key} ${name}`);
    assert.notEqual(theme.backgroundColor.control, theme.borderColor.control);
    assert.equal(theme.colors, undefined);
});

test("every color role of every theme is mapped by at least one key", async () => {
    const { theme } = (await load()).presetPolyfrost();
    const mapped = new Set(["backgroundColor", "textColor", "borderColor", "shadowColor"].flatMap((k) => Object.values(theme[k] as Record<string, string>)));
    for (const t of themes) {
        for (const role of Object.keys(t.colors)) assert.ok(mapped.has(`var(--pf-${role.split(".").join("-")})`), role);
    }
});

test("every type role has a font size with line height and weight", async () => {
    const { theme } = (await load()).presetPolyfrost();
    const roles = baseSet.under("type").filter((t) => t.type === "typography").map((t) => t.path[1]);
    for (const role of roles) {
        assert.deepEqual(theme.fontSize[role], [
            `var(--pf-type-${role}-size)`,
            { "line-height": `var(--pf-type-${role}-line-height)`, "font-weight": `var(--pf-type-${role}-weight)` },
        ]);
    }
});

test("every referenced variable exists in tokens.css and none is redeclared", () => {
    const used = [...source.matchAll(/var\((--pf-[a-z0-9-]+)\)/g)].map((m) => m[1]);
    assert.ok(used.length > 100);
    for (const name of used) assert.ok(defined.has(name), name);
    assert.doesNotMatch(source, /--pf-[a-z0-9-]+\s*:/);
});

test("the light variant strips light: and prefixes the light selector", async () => {
    const { variants } = (await load()).presetPolyfrost();
    const [light] = variants;
    assert.equal(light.match("bg-red"), undefined);
    const handler = light.match("light:bg-page");
    assert.equal(handler.matcher, "bg-page");
    let seen: { prefix: string } | undefined;
    handler.handle({ prefix: "" }, (input: { prefix: string }) => (seen = input));
    assert.equal(seen!.prefix, ':is(.light, [data-theme="light"]) $$ ');
});

test("output is deterministic and leaves tokens.css untouched", () => {
    assert.deepEqual(unoPreset(themes, baseSet), files);
    assert.equal(tokensCss(themes, baseSet), tokens);
    assert.ok(!source.includes("\r"));
});

const pnpm = "D:/Development/Projects/Teams/Polyfrost/website/node_modules/.pnpm/";
const corePath = `${pnpm}@unocss+core@66.6.8/node_modules/@unocss/core/dist/index.mjs`;
const windPath = `${pnpm}@unocss+preset-wind3@66.6.8/node_modules/@unocss/preset-wind3/dist/index.mjs`;
test("UnoCSS generates bg, rounded, text and light utilities from the variables", { skip: !existsSync(corePath) || !existsSync(windPath) }, async () => {
    const { createGenerator } = await import(pathToFileURL(corePath).href);
    const { presetWind3 } = await import(pathToFileURL(windPath).href);
    const generator = await createGenerator({ presets: [presetWind3(), (await load()).presetPolyfrost()] });
    const { css } = await generator.generate("bg-page bg-control border-control text-primary text-on-accent text-danger bg-danger-subtle ring-accent rounded-lg text-body light:bg-surface", { preflights: false });
    for (const rule of [
        ".bg-page{background-color:var(--pf-bg-page);}",
        ".bg-control{background-color:var(--pf-bg-control);}",
        ".border-control{border-color:var(--pf-border-control);}",
        ".text-primary{color:var(--pf-text-primary);}",
        ".text-on-accent{color:var(--pf-accent-on-solid);}",
        ".text-danger{color:var(--pf-status-danger-text);}",
        ".bg-danger-subtle{background-color:var(--pf-status-danger-subtle);}",
        ".ring-accent{--un-ring-color:var(--pf-accent-ring);}",
        ".rounded-lg{border-radius:var(--pf-radius-lg);}",
        ".text-body{font-size:var(--pf-type-body-size);line-height:var(--pf-type-body-line-height);font-weight:var(--pf-type-body-weight);}",
        ':is(.light, [data-theme="light"]) .light\\:bg-surface{background-color:var(--pf-bg-surface);}',
    ]) {
        assert.ok(css.includes(rule), rule);
    }
});
