import assert from "node:assert/strict";
import { dirname, join } from "node:path";
import { test } from "node:test";
import { fileURLToPath } from "node:url";
import { dtcgTheme, resolvedJson, tokensCss, typographyCss } from "../emit/web.ts";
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
const css = typographyCss(baseSet);
const roles = baseSet.under("type").filter((t) => t.type === "typography").map((t) => t.path[1]);

test("there is one class per type role, from caption to hero", () => {
    assert.ok(roles.includes("caption") && roles.includes("hero"));
    const classes = [...css.matchAll(/^\.(pf-type-[a-z-]+) \{$/gm)].map((m) => m[1]);
    assert.deepEqual(classes, roles.map((r) => `pf-type-${r}`));
});

test("each class sets family, size, line height and weight from variables", () => {
    for (const role of roles) {
        const body = new RegExp(`^\\.pf-type-${role} \\{\\n([^}]*)\\}`, "m").exec(css)![1];
        assert.equal(
            body,
            [
                `    font-family: var(--pf-type-${role}-font);`,
                `    font-size: var(--pf-type-${role}-size);`,
                `    line-height: var(--pf-type-${role}-line-height);`,
                `    font-weight: var(--pf-type-${role}-weight);`,
                "",
            ].join("\n"),
        );
    }
});

test("every referenced variable exists in tokens.css and none is redeclared", () => {
    const defined = new Set([...tokens.matchAll(/^\s*(--pf-[a-z0-9-]+):/gm)].map((m) => m[1]));
    const used = [...css.matchAll(/var\((--pf-[a-z0-9-]+)\)/g)].map((m) => m[1]);
    assert.equal(used.length, roles.length * 4);
    for (const name of used) assert.ok(defined.has(name), name);
    assert.doesNotMatch(css, /^\s*--pf-/m);
});

test("output is deterministic and the other web outputs are not affected", () => {
    assert.equal(typographyCss(baseSet), css);
    assert.equal(tokensCss(themes, baseSet), tokens);
    assert.doesNotMatch(tokens, /\.pf-type-/);
    assert.equal(resolvedJson(themes, baseSet, "0.0.0"), resolvedJson(themes, baseSet, "0.0.0"));
    assert.equal(dtcgTheme(themes[0]), dtcgTheme(themes[0]));
    assert.ok(!css.includes("\r") && css.endsWith("}\n"));
});
