import assert from "node:assert/strict";
import { dirname, join } from "node:path";
import { test } from "node:test";
import type { TestContext } from "node:test";
import { fileURLToPath } from "node:url";
import { tailwindCss } from "../emit/tailwind.ts";
import { tokensCss } from "../emit/web.ts";
import { cascadedValue, cssRules, customVariant, elements, rootStates, variantMatches } from "./css-scheme.ts";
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
const css = tailwindCss(themes, baseSet);
const defined = new Set([...tokens.matchAll(/^\s*(--pf-[a-z0-9-]+):/gm)].map((m) => m[1]));

const expected: [string, string, string][] = [
    ["background-color", "page", "bg-page"],
    ["background-color", "well", "bg-well"],
    ["background-color", "chrome", "bg-chrome"],
    ["background-color", "surface", "bg-surface"],
    ["background-color", "control", "bg-control"],
    ["background-color", "overlay", "bg-overlay"],
    ["text-color", "primary", "text-primary"],
    ["text-color", "secondary", "text-secondary"],
    ["text-color", "link", "text-link"],
    ["text-color", "disabled", "text-disabled"],
    ["border-color", "subtle", "border-subtle"],
    ["border-color", "control", "border-control"],
    ["border-color", "selected", "border-selected"],
    ["background-color", "accent", "accent-solid"],
    ["text-color", "on-accent", "accent-on-solid"],
    ["ring-color", "accent", "accent-ring"],
    ["background-color", "danger", "status-danger-solid"],
    ["background-color", "danger-subtle", "status-danger-subtle"],
    ["text-color", "danger", "status-danger-text"],
    ["text-color", "on-danger", "status-danger-on-solid"],
    ["border-color", "danger", "status-danger-border"],
    ["background-color", "hover", "state-hover"],
    ["background-color", "fill-pressed", "state-fill-pressed"],
    ["background-color", "scrim", "scrim"],
    ["box-shadow-color", "tint", "shadow-color"],
];

test("the owner's short color names map to the right variables", () => {
    for (const [namespace, name, role] of expected) {
        assert.ok(css.includes(`    --${namespace}-${name}: var(--pf-${role});
`), `${namespace}-${name}`);
    }
});

test("bg-control and border-control are separate variables", () => {
    assert.ok(css.includes("--background-color-control: var(--pf-bg-control);"));
    assert.ok(css.includes("--border-color-control: var(--pf-border-control);"));
});

test("every color role of every theme is mapped by at least one utility", () => {
    const mapped = new Set([...css.matchAll(/^\s*--(?:background|text|border|ring|box-shadow)-color-[a-z-]+: var\((--pf-[a-z-]+)\);$/gm)].map((m) => m[1]));
    for (const theme of themes) {
        for (const role of Object.keys(theme.colors)) assert.ok(mapped.has(`--pf-${role.split(".").join("-")}`), role);
    }
    assert.doesNotMatch(css, /^s*--color-/m);
});

test("every referenced variable exists in tokens.css", () => {
    const used = [...css.matchAll(/var\((--pf-[a-z0-9-]+)\)/g)].map((m) => m[1]);
    assert.ok(used.length > 100);
    for (const name of used) assert.ok(defined.has(name), name);
});

test("theme.css declares no --pf value and does not reset the default palette", () => {
    assert.doesNotMatch(css, /^\s*--pf-/m);
    assert.doesNotMatch(css, /--color-\*\s*:/);
    assert.doesNotMatch(css, /@import/);
});

test("it maps radius, shadow, font, easing and every type role", () => {
    const text = baseSet.under("type").filter((t) => t.type === "typography").map((t) => t.path[1]);
    assert.ok(text.length >= 10);
    for (const role of text) {
        assert.ok(css.includes(`    --text-${role}: var(--pf-type-${role}-size);\n`), role);
        assert.ok(css.includes(`    --text-${role}--line-height: var(--pf-type-${role}-line-height);\n`), role);
        assert.ok(css.includes(`    --text-${role}--font-weight: var(--pf-type-${role}-weight);\n`), role);
    }
    for (const line of [
        "--radius-lg: var(--pf-radius-lg);",
        "--radius-pill: var(--pf-radius-pill);",
        "--shadow-dialog: var(--pf-shadow-dialog);",
        "--font-sans: var(--pf-font-family-sans);",
        "--font-mono: var(--pf-font-family-mono);",
        "--font-weight-semibold: var(--pf-font-weight-semibold);",
        "--ease-brand: var(--pf-easing-brand);",
    ]) {
        assert.ok(css.includes(`    ${line}\n`), line);
    }
});

test("it maps every duration and layer so duration and z utilities match UnoCSS", () => {
    const durations = baseSet.under("duration").filter((t) => t.type === "duration");
    const layers = baseSet.under("layer");
    assert.ok(durations.length > 0 && layers.length > 0);
    for (const t of durations) {
        const line = `--transition-duration-${t.path.at(-1)}: var(--pf-${t.path.join("-")});`;
        assert.ok(css.includes(`    ${line}\n`), line);
    }
    for (const t of layers) {
        const line = `--z-index-${t.path.at(-1)}: var(--pf-${t.path.join("-")});`;
        assert.ok(css.includes(`    ${line}\n`), line);
    }
});

const explicitLight = ':root:is(.light, [data-theme="light"])';
const systemLight = ":root:not(.dark):not([data-theme])";
const notLight = ':root:not(.light):not([data-theme="light"])';
const explicitDark = `${notLight}:is(.dark, [data-theme])`;
const scoped = (root: string) => `&:where(${root}, ${root} *)`;

test("it declares the light and dark variants with @slot blocks that follow the system scheme", () => {
    assert.ok(
        css.startsWith(
            [
                "@custom-variant light {",
                `    ${scoped(explicitLight)} {`,
                "        @slot;",
                "    }",
                "    @media (prefers-color-scheme: light) {",
                `        ${scoped(systemLight)} {`,
                "            @slot;",
                "        }",
                "    }",
                "}",
                "@custom-variant dark {",
                `    ${scoped(explicitDark)} {`,
                "        @slot;",
                "    }",
                "    @media not all and (prefers-color-scheme: light) {",
                `        ${scoped(notLight)} {`,
                "            @slot;",
                "        }",
                "    }",
                "}",
                "",
                "@theme inline {",
            ].join("\n"),
        ),
        css.slice(0, 800),
    );
});

test("the light and dark variants agree with the scheme tokens.css picks for every root state", () => {
    const tokenRules = cssRules(tokens);
    const light = customVariant(css, "light");
    const dark = customVariant(css, "dark");
    const darkPage = themes.find((t) => t.id === "dark")!.colors["bg.page"].toLowerCase();
    const lightPage = themes.find((t) => t.id === "light")!.colors["bg.page"].toLowerCase();
    assert.notEqual(darkPage, lightPage);
    for (const state of rootStates()) {
        const [root, child] = elements(state);
        const page = cascadedValue(tokenRules, "--pf-bg-page", state, root)?.toLowerCase();
        assert.ok(page === darkPage || page === lightPage, `${state.label}: ${page}`);
        const isLight = page === lightPage;
        for (const el of [root, child]) {
            const where = `${state.label} ${el.root ? "root" : "child"}`;
            assert.equal(variantMatches(light, state, el), isLight, `light: ${where}`);
            assert.equal(variantMatches(dark, state, el), !isLight, `dark: ${where}`);
        }
    }
});

test("output is deterministic and leaves tokens.css untouched", () => {
    assert.equal(tailwindCss(themes, baseSet), css);
    assert.equal(tokensCss(themes, baseSet), tokens);
    assert.ok(!css.includes("\r"));
    assert.ok(css.endsWith("}\n"));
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

test("Tailwind compiles the short color, rounded, text and light utilities to the variables", async (t) => {
    const tailwind = await importOptional(t, "tailwindcss");
    if (!tailwind) return;
    const { compile } = tailwind;
    const compiler = await compile(`@tailwind utilities;\n${css}`, { loadStylesheet: async (id: string, b: string) => ({ path: id, base: b, content: "" }) });
    const out: string = compiler.build([
        "bg-page",
        "bg-control",
        "border-control",
        "border-subtle",
        "text-primary",
        "text-on-accent",
        "text-danger",
        "bg-danger-subtle",
        "ring-accent",
        "rounded-lg",
        "text-body",
        "light:bg-surface",
        "dark:bg-page",
    ]);
    const flat = out.replace(/\s+/g, " ");
    for (const rule of [
        ".bg-page { background-color: var(--pf-bg-page); }",
        ".bg-control { background-color: var(--pf-bg-control); }",
        ".border-control { border-color: var(--pf-border-control); }",
        ".border-subtle { border-color: var(--pf-border-subtle); }",
        ".text-primary { color: var(--pf-text-primary); }",
        ".text-on-accent { color: var(--pf-accent-on-solid); }",
        ".text-danger { color: var(--pf-status-danger-text); }",
        ".bg-danger-subtle { background-color: var(--pf-status-danger-subtle);",
        ".ring-accent { --tw-ring-color: var(--pf-accent-ring); }",
        ".rounded-lg { border-radius: var(--pf-radius-lg); }",
        "font-size: var(--pf-type-body-size); line-height: var(--tw-leading, var(--pf-type-body-line-height));",
        `${scoped(explicitLight).slice(1)} { background-color: var(--pf-bg-surface); }`,
        `${scoped(systemLight).slice(1)} { background-color: var(--pf-bg-surface); }`,
        `${scoped(explicitDark).slice(1)} { background-color: var(--pf-bg-page); }`,
        `${scoped(notLight).slice(1)} { background-color: var(--pf-bg-page); }`,
        "@media (prefers-color-scheme: light) {",
        "@media not all and (prefers-color-scheme: light) {",
    ]) {
        assert.ok(flat.includes(rule), rule);
    }
});
