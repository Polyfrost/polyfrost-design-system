import assert from "node:assert/strict";
import { dirname, join } from "node:path";
import { test } from "node:test";
import { fileURLToPath } from "node:url";
import { docsPage } from "../emit/docs.ts";
import { runChecks } from "../lib/checks.ts";
import { loadSpec } from "../lib/spec.ts";
import { buildThemes, SCHEMES } from "../lib/themes.ts";
import type { Scheme } from "../lib/themes.ts";
import { loadTokens, TokenSet } from "../lib/tokens.ts";
import type { Token } from "../lib/tokens.ts";

const tokenDir = join(dirname(fileURLToPath(import.meta.url)), "..", "..", "tokens");
const set = new TokenSet(["color", "foundation", "typography", "contrast", "styles/polyglass", "styles/pixel"].flatMap((f) => loadTokens(join(tokenDir, `${f}.tokens.json`))));
const roleTokens = Object.fromEntries(SCHEMES.map((s) => [s, loadTokens(join(tokenDir, "themes", `${s}.tokens.json`))])) as Record<Scheme, Token[]>;
const schemeSets = Object.fromEntries(SCHEMES.map((s) => [s, new TokenSet(set.tokens, roleTokens[s])])) as Record<Scheme, TokenSet>;
const themes = buildThemes(set, schemeSets, roleTokens);
const html = docsPage(themes, set, runChecks(themes, set), "9.8.7", loadSpec(join(tokenDir, "..", "spec", "interaction.json")));

test("the docs only call a theme equal to its base when nothing that changes it is set", () => {
    assert.ok(!html.includes("no seeds and no tokens is exactly its built-in base"));
    const sentence = /<p>Built-in themes are never run through the rules\.(.*?)<\/p>/.exec(html)?.[1].replace(/<[^>]+>/g, "").toLowerCase() ?? assert.fail("missing sentence");
    for (const field of ["seeds", "tokens", "high-contrast", "shape", "glass", "font"]) assert.ok(sentence.includes(field), field);
});
