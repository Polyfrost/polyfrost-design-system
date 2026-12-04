import assert from "node:assert/strict";
import { dirname, join } from "node:path";
import { test } from "node:test";
import type { TestContext } from "node:test";
import { fileURLToPath } from "node:url";
import { unoPreset } from "../emit/uno.ts";
import { tokensCss } from "../emit/web.ts";
import { cascadedValue, cssRules, elements, rootStates, variantMatches } from "./css-scheme.ts";
import type { CssRule } from "./css-scheme.ts";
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

const explicitLight = ':root:is(.light, [data-theme="light"])';
const systemLight = ":root:not(.dark):not([data-theme])";
const notLight = ':root:not(.light):not([data-theme="light"])';
const explicitDark = `${notLight}:is(.dark, [data-theme])`;
const scoped = (root: string) => `:where(${root}, ${root} *)`;

type Context = { prefix: string; selector: string; parent?: string };
type Handler = { matcher: string; handle: (c: Context, next: (c: Context) => Context) => Context };

async function branches(name: string, utility: string, context: Context = { prefix: "", selector: ".x" }): Promise<Context[]> {
    const { variants } = (await load()).presetPolyfrost();
    const variant = variants.find((v: { name: string }) => v.name === name);
    assert.ok(variant, name);
    assert.equal(variant.order, -1);
    assert.equal(variant.match("bg-red"), undefined);
    const handlers: Handler[] = variant.match(utility);
    assert.ok(Array.isArray(handlers));
    return handlers.map((h) => {
        assert.equal(h.matcher, "bg-page");
        return h.handle(context, (input) => input);
    });
}

test("the light variant matches an explicit light root and a light system with no theme set", async () => {
    assert.deepEqual(await branches("light", "light:bg-page"), [
        { prefix: "", selector: `.x${scoped(explicitLight)}` },
        { prefix: "", selector: `.x${scoped(systemLight)}`, parent: "@media (prefers-color-scheme: light)" },
    ]);
});

test("the dark variant matches an explicit dark root and a non-light system with no light theme set", async () => {
    assert.deepEqual(await branches("dark", "dark:bg-page"), [
        { prefix: "", selector: `.x${scoped(explicitDark)}` },
        { prefix: "", selector: `.x${scoped(notLight)}`, parent: "@media not all and (prefers-color-scheme: light)" },
    ]);
});

test("the scheme variants nest inside an outer media parent", async () => {
    const [, nested] = await branches("light", "light-bg-page", { prefix: "", selector: ".x", parent: "@media (min-width: 640px)" });
    assert.equal(nested.parent, "@media (min-width: 640px) $$ @media (prefers-color-scheme: light)");
});

test("the light and dark variants agree with the scheme tokens.css picks for every root state", async () => {
    const tokenRules = cssRules(tokens);
    const rules = async (name: string): Promise<CssRule[]> =>
        (await branches(name, `${name}:bg-page`)).map((c) => ({ selector: `&${c.selector.slice(2)}`, media: c.parent?.replace(/^@media /, ""), body: [] }));
    const light = await rules("light");
    const dark = await rules("dark");
    const lightPage = themes.find((t) => t.id === "light")!.colors["bg.page"].toLowerCase();
    for (const state of rootStates()) {
        const [root, child] = elements(state);
        const isLight = cascadedValue(tokenRules, "--pf-bg-page", state, root)?.toLowerCase() === lightPage;
        for (const el of [root, child]) {
            const where = `${state.label} ${el.root ? "root" : "child"}`;
            assert.equal(variantMatches(light, state, el), isLight, `light: ${where}`);
            assert.equal(variantMatches(dark, state, el), !isLight, `dark: ${where}`);
        }
    }
});

test("output is deterministic and leaves tokens.css untouched", () => {
    assert.deepEqual(unoPreset(themes, baseSet), files);
    assert.equal(tokensCss(themes, baseSet), tokens);
    assert.ok(!source.includes("\r"));
});

async function importOptional(t: TestContext, name: string) {
    try {
        return await import(name);
    } catch (error) {
        if ((error as { code?: string }).code !== "ERR_MODULE_NOT_FOUND" || !String(error).includes(`'${name}'`)) throw error;
        t.skip(`${name} is not installed. Add it as a devDependency to run this test.`);
        return undefined;
    }
}

test("UnoCSS generates bg, rounded, text and light utilities from the variables", async (t) => {
    const unocss = await importOptional(t, "unocss");
    if (!unocss) return;
    const { createGenerator, presetWind3 } = unocss;
    const generator = await createGenerator({ presets: [presetWind3(), (await load()).presetPolyfrost()] });
    const { css } = await generator.generate("bg-page bg-control border-control text-primary text-on-accent text-danger bg-danger-subtle ring-accent rounded-lg text-body light:bg-surface dark:bg-page", { preflights: false });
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
        `.light\\:bg-surface${scoped(explicitLight)}{background-color:var(--pf-bg-surface);}`,
        `.light\\:bg-surface${scoped(systemLight)}{background-color:var(--pf-bg-surface);}`,
        `.dark\\:bg-page${scoped(explicitDark)}{background-color:var(--pf-bg-page);}`,
        `.dark\\:bg-page${scoped(notLight)}{background-color:var(--pf-bg-page);}`,
        "@media (prefers-color-scheme: light){",
        "@media not all and (prefers-color-scheme: light){",
    ]) {
        assert.ok(css.includes(rule), rule);
    }
});
