import assert from "node:assert/strict";
import { dirname, join } from "node:path";
import { test } from "node:test";
import { fileURLToPath } from "node:url";
import { tokensCss, typographyCss } from "../emit/web.ts";
import { buildThemes, SCHEMES } from "../lib/themes.ts";
import type { Scheme } from "../lib/themes.ts";
import { loadTokens, TokenSet } from "../lib/tokens.ts";
import type { Token } from "../lib/tokens.ts";

const tokenDir = join(dirname(fileURLToPath(import.meta.url)), "..", "..", "tokens");
const base = ["color", "foundation", "typography", "contrast", "styles/polyglass", "styles/pixel"].flatMap((f) => loadTokens(join(tokenDir, `${f}.tokens.json`)));
const baseSet = new TokenSet(base);
const roleTokens = Object.fromEntries(SCHEMES.map((s) => [s, loadTokens(join(tokenDir, "themes", `${s}.tokens.json`))])) as Record<Scheme, Token[]>;
const schemeSets = Object.fromEntries(SCHEMES.map((s) => [s, new TokenSet(base, roleTokens[s])])) as Record<Scheme, TokenSet>;
const themes = buildThemes(baseSet, schemeSets, roleTokens);

const codeRole: Token = {
    path: ["type", "code"],
    type: "typography",
    value: { fontFamily: "{font.family.mono}", fontSize: "13px", lineHeight: "20px", fontWeight: 400, letterSpacing: "0px" },
};
const withCode = new TokenSet(base, [codeRole]);

const DARK_PIXEL = ':root:not(.light):not([data-theme="light"])[data-style="pixel"]';
const DARK_GLASS = ':root:not(.light):not([data-theme="light"])[data-style="glass"]';
const LIGHT_PIXEL = ':root:is(.light, [data-theme="light"])[data-style="pixel"]';

function blockVars(css: string, selector: string): Map<string, string> {
    const start = css.indexOf(`\n${selector} {\n`);
    if (selector !== ":root") assert.ok(start >= 0, selector);
    const from = selector === ":root" ? css.indexOf(":root {\n") : start + 1;
    const body = css.slice(from, css.indexOf("}", from));
    return new Map([...body.matchAll(/^\s*(--pf-[a-z0-9-]+): (.+);$/gm)].map((m) => [m[1], m[2]]));
}

function resolve(value: string, vars: Map<string, string>): string {
    return value.replace(/var\((--pf-[a-z0-9-]+)\)/g, (_, name: string) => resolve(vars.get(name) ?? assert.fail(name), vars));
}

function fontOf(tokens: string, typography: string, role: string, ...selectors: string[]): string {
    const vars = new Map(blockVars(tokens, ":root"));
    for (const selector of selectors) for (const [k, v] of blockVars(tokens, selector)) vars.set(k, v);
    const family = new RegExp(`^\\.pf-type-${role} \\{\\n\\s*font-family: (.+);$`, "m").exec(typography)![1];
    return resolve(family, vars);
}

test("UI type classes use the Minecraft font under the pixel style", () => {
    const tokens = tokensCss(themes, baseSet);
    const typography = typographyCss(baseSet);
    for (const role of ["body", "caption", "control", "title", "hero"]) {
        assert.equal(fontOf(tokens, typography, role, DARK_PIXEL), "Minecraft, monospace", role);
        assert.equal(fontOf(tokens, typography, role, ":root.light, :root[data-theme=\"light\"]", LIGHT_PIXEL), "Minecraft, monospace", role);
    }
});

test("UI type classes keep Poppins in the polyfrost and glass styles", () => {
    const tokens = tokensCss(themes, baseSet);
    const typography = typographyCss(baseSet);
    assert.equal(fontOf(tokens, typography, "body"), "Poppins, sans-serif");
    assert.equal(fontOf(tokens, typography, "body", DARK_GLASS), "Poppins, sans-serif");
});

test("a mono type role keeps the mono family under the pixel style", () => {
    const tokens = tokensCss(themes, withCode);
    const typography = typographyCss(withCode);
    assert.equal(fontOf(tokens, typography, "code"), '"JetBrains Mono", monospace');
    assert.equal(fontOf(tokens, typography, "code", DARK_PIXEL), '"JetBrains Mono", monospace');
    assert.equal(fontOf(tokens, typography, "body", DARK_PIXEL), "Minecraft, monospace");
});
