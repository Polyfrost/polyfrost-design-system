import assert from "node:assert/strict";
import { dirname, join } from "node:path";
import { test } from "node:test";
import { fileURLToPath } from "node:url";
import { docsPage } from "../emit/docs.ts";
import { tokensCss } from "../emit/web.ts";
import { runChecks } from "../lib/checks.ts";
import type { Check } from "../lib/checks.ts";
import { loadSpec } from "../lib/spec.ts";
import { loadRules } from "../lib/theme.ts";
import { buildThemes, SCHEMES } from "../lib/themes.ts";
import type { Scheme } from "../lib/themes.ts";
import { loadTokens, TokenSet } from "../lib/tokens.ts";
import type { Token } from "../lib/tokens.ts";

const tokenDir = join(dirname(fileURLToPath(import.meta.url)), "..", "..", "tokens");
const baseFiles = ["color", "foundation", "typography", "contrast", "styles/polyglass", "styles/pixel"];
const set = new TokenSet(baseFiles.flatMap((f) => loadTokens(join(tokenDir, `${f}.tokens.json`))));
const roleTokens = Object.fromEntries(SCHEMES.map((s) => [s, loadTokens(join(tokenDir, "themes", `${s}.tokens.json`))])) as Record<Scheme, Token[]>;
const schemeSets = Object.fromEntries(SCHEMES.map((s) => [s, new TokenSet(set.tokens, roleTokens[s])])) as Record<Scheme, TokenSet>;
const themes = buildThemes(set, schemeSets, roleTokens);
const checks = runChecks(themes, set);
const spec = loadSpec(join(tokenDir, "..", "spec", "interaction.json"));
const html = docsPage(themes, set, checks, "9.8.7", spec);

const checkRows = (page: string) =>
    [...page.matchAll(/<tr class="check" data-theme="([^"]+)">(.*?)<\/tr>/g)].map((m) => ({
        theme: m[1],
        cells: [...m[2].matchAll(/<td[^>]*>(.*?)<\/td>/g)].map((c) => c[1].replace(/<[^>]+>/g, "")),
    }));

test("the theme picker offers every theme", () => {
    const picker = /<select id="theme"[^>]*>(.*?)<\/select>/s.exec(html);
    assert.ok(picker, "no theme picker");
    const values = [...picker[1].matchAll(/<option value="([^"]+)"/g)].map((m) => m[1]);
    assert.deepEqual(values.sort(), themes.map((t) => t.id).sort());
    for (const theme of themes) {
        const style = theme.style === "flat" ? "" : theme.style;
        assert.match(html, new RegExp(`<option value="${theme.id}" data-scheme="${theme.scheme}" data-style="${style}" data-contrast="${theme.contrast}"`));
    }
});

test("every theme has a role table with every role", () => {
    for (const theme of themes) {
        const body = new RegExp(`<tbody data-for="${theme.id}"[^>]*>(.*?)</tbody>`, "s").exec(html);
        assert.ok(body, `no roles for ${theme.id}`);
        for (const [role, hex] of Object.entries(theme.colors)) {
            assert.ok(body[1].includes(`<code>--pf-${role.replaceAll(".", "-")}</code>`), `${theme.id} lacks ${role}`);
            assert.ok(body[1].includes(`<code>${hex}</code>`), `${theme.id} lacks ${hex} for ${role}`);
        }
    }
});

test("every contrast check appears as a row, in order", () => {
    const rows = checkRows(html);
    assert.equal(rows.length, checks.length);
    rows.forEach((row, i) => {
        const c = checks[i];
        assert.deepEqual(row.cells.slice(0, 5), [c.theme, c.fg, c.bg, c.ratio.toFixed(2), String(c.minimum)]);
    });
});

test("check results read pass, fail or reported", () => {
    const sample: Check[] = [
        { theme: "dark", fg: "a", bg: "b", ratio: 5, minimum: 4.5, gated: true },
        { theme: "dark", fg: "a", bg: "b", ratio: 2, minimum: 4.5, gated: true },
        { theme: "dark-glass", fg: "a", bg: "b", ratio: 2, minimum: 4.5, gated: false },
        { theme: "dark-glass", fg: "a", bg: "b", ratio: 9, minimum: 4.5, gated: false },
    ];
    const results = checkRows(docsPage(themes, set, sample, "1.0.0", spec)).map((r) => r.cells[5]);
    assert.deepEqual(results, ["Pass", "Fail", "Reported", "Pass"]);
});

test("the check table can be filtered by every theme", () => {
    const filter = /<select id="check-filter"[^>]*>(.*?)<\/select>/s.exec(html);
    assert.ok(filter, "no check filter");
    const values = [...filter[1].matchAll(/<option value="([^"]*)"/g)].map((m) => m[1]);
    assert.deepEqual(values, ["", ...themes.map((t) => t.id)]);
});

test("the page is standalone", () => {
    assert.ok(!/https?:\/\//.test(html), "page refers to a URL");
    assert.ok(!/<link\b|<img\b|<iframe\b|\bsrc=|@import|@font-face|url\(/i.test(html), "page loads a resource");
    assert.ok(!html.includes("<!--"), "page has an HTML comment");
    assert.ok(html.includes(tokensCss(themes, set)), "token CSS is not inlined");
});

test("the page shows the version and honours reduced motion", () => {
    assert.match(html, /^<!doctype html>/);
    assert.ok(html.includes("9.8.7"));
    assert.ok(html.includes("@media (prefers-reduced-motion: reduce)"));
});

test("output is deterministic", () => {
    assert.equal(docsPage(themes, set, checks, "9.8.7", spec), html);
});

test("the docs page explains themes and lists every seed rule", () => {
    const rules = loadRules(join(tokenDir, "..", "spec", "theme-rules.json"));
    const page = docsPage(themes, set, checks, "9.8.7", spec, rules);
    assert.ok(page.includes('<a href="#themes">'));
    const section = /<section id="themes"[^>]*>(.*?)<\/section>/s.exec(page)?.[1] ?? "";
    for (const phrase of ["PT1.", "OC1.", "4096", "high contrast", "theme.schema.json"]) assert.ok(section.includes(phrase), `no ${phrase}`);
    const table = /<table id="theme-seed-table">(.*?)<\/table>/s.exec(section)?.[1] ?? "";
    const plainText = (html: string) => html.replace(/<[^>]+>/g, "");
    const rows = [...table.matchAll(/<tr><td>(.*?)<\/td><td><code>([^<]+)<\/code><\/td>/g)].map((m) => [plainText(m[1]), m[2]]);
    assert.deepEqual(rows.map((r) => r[1]), rules.rules.flatMap((r) => Object.keys(r.set)));
    rules.rules.flatMap((r) => Object.keys(r.set).map(() => r.if)).forEach((cond, i) => {
        const cell = rows[i][0];
        const named = cond && "hasSeed" in cond ? [cond.hasSeed] : cond && "anySeed" in cond ? [...cond.anySeed, ...(cond.noSeed ?? [])] : [];
        assert.ok(named.length > 0, `row ${i} has no seed condition`);
        for (const seed of named) assert.ok(cell.includes(seed), `row ${i} (${rows[i][1]}) does not name ${seed}: ${cell}`);
    });
    assert.ok(section.includes("came from the base theme"), "no prose for base tokens on seeded backgrounds");
    assert.ok(section.includes("white or black ring"), "no pixel ring exception");
    assert.ok(section.includes("moves away from the better label"), "no fill rule");
    const ring = /<tr><td><code>accent<\/code><\/td><td><code>accent\.ring<\/code><\/td><td>(.*?)<\/td><\/tr>/.exec(table)?.[1] ?? "";
    assert.ok(ring.includes("pixel"), `accent.ring row does not mention pixel: ${ring}`);
    assert.ok(!/undefined/.test(section), "a formula rendered as undefined");
    assert.ok(!/https?:\/\//.test(page));
});
