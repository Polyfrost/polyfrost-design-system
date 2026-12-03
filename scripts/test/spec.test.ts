import assert from "node:assert/strict";
import { dirname, join } from "node:path";
import { test } from "node:test";
import { fileURLToPath } from "node:url";
import { docsPage } from "../emit/docs.ts";
import { interactionJson } from "../emit/spec.ts";
import { runChecks } from "../lib/checks.ts";
import { CONTROLLER_KEYS, loadSpec, resolveSpec, SOURCES, STATES, validateSpec } from "../lib/spec.ts";
import type { InteractionSpec } from "../lib/spec.ts";
import { buildThemes, SCHEMES } from "../lib/themes.ts";
import type { Scheme } from "../lib/themes.ts";
import { loadTokens, TokenSet } from "../lib/tokens.ts";
import type { Token } from "../lib/tokens.ts";

const root = join(dirname(fileURLToPath(import.meta.url)), "..", "..");
const tokenDir = join(root, "tokens");
const set = new TokenSet(loadTokens(join(tokenDir, "foundation.tokens.json")));
const spec = loadSpec(join(root, "spec", "interaction.json"));

const quoted = (values: string[]) => values.map((v) => `"${v}"`).join(", ");
const durationRule = 'must be whole milliseconds like "150ms" or an alias like "{duration.standard}".';

function mutated(change: (s: any) => void): InteractionSpec {
    const copy = structuredClone(spec);
    change(copy);
    return copy;
}

function fails(change: (s: any) => void, expected: string) {
    assert.deepEqual(validateSpec(mutated(change), set), [expected]);
}

test("the spec is valid and resolves", () => {
    assert.deepEqual(validateSpec(spec, set), []);
    assert.doesNotThrow(() => resolveSpec(spec, set));
});

test("an alias must point at a foundation token", () => {
    fails((s) => (s.focus.ringWidth = "{focus.missing}"), 'focus.ringWidth: alias "{focus.missing}" does not match a token in foundation.tokens.json.');
    fails((s) => (s.focus.ringWidth = "{color.black}"), 'focus.ringWidth: alias "{color.black}" does not match a token in foundation.tokens.json.');
    fails((s) => (s.focus.ringWidth = "{focus.ring"), 'focus.ringWidth: "{focus.ring" is not a valid alias; write it as "{group.token}".');
});

test("a component role must be null or a key of roles", () => {
    fails((s) => (s.components.button.role = "spinner"), 'components.button.role: "spinner" is not a key of roles.');
    fails((s) => delete s.components.link.role, "components.link.role: missing; use null for a component with no role.");
    assert.deepEqual(validateSpec(mutated((s) => (s.components.button.role = null)), set), []);
});

test("component states come from the known list", () => {
    fails((s) => s.components.button.states.push("pressed"), `components.button.states: "pressed" is not one of ${quoted(STATES)}.`);
});

test("controller keys come from the known list", () => {
    const rule = `is not one of ${quoted(CONTROLLER_KEYS)}.`;
    fails((s) => (s.components.button.controller.Z = "activate"), `components.button.controller: controller key "Z" ${rule}`);
    fails((s) => (s.controller.buttons.Home = "home"), `controller.buttons: controller key "Home" ${rule}`);
    fails((s) => (s.components["context-menu"].opensWith.controller = "Guide"), `components.context-menu.opensWith.controller: controller key "Guide" ${rule}`);
});

test("durations are whole milliseconds or a duration alias", () => {
    fails((s) => (s.tooltip.showDelay = "0.3s"), `tooltip.showDelay: duration "0.3s" ${durationRule}`);
    fails((s) => (s.controller.repeatInterval = "1.5ms"), `controller.repeatInterval: duration "1.5ms" ${durationRule}`);
    fails((s) => (s.announce.repeatSuppress = 1500), `announce.repeatSuppress: duration 1500 ${durationRule}`);
    fails((s) => (s.motion.reducedEnterExitDuration = "{focus.ring}"), 'motion.reducedEnterExitDuration: alias "{focus.ring}" points at a dimension token, not a duration.');
});

test("sources are app or os", () => {
    fails((s) => s.motion.reducedSources.push("system"), `motion.reducedSources: source "system" is not one of ${quoted(SOURCES)}.`);
    fails((s) => (s.transparency.reducedSources = "os"), `transparency.reducedSources: must be an array of ${quoted(SOURCES)}.`);
});

test("resolving an invalid spec throws with every problem", () => {
    const broken = mutated((s) => {
        s.components.button.role = "spinner";
        s.tooltip.showDelay = "soon";
    });
    assert.throws(() => resolveSpec(broken, set), (error: Error) => error.message.includes("components.button.role") && error.message.includes("tooltip.showDelay"));
});

test("the resolved spec has no aliases and keeps the version", () => {
    const json = interactionJson(spec, set);
    const resolved = JSON.parse(json);
    const strings: string[] = [];
    const walk = (value: unknown) => {
        if (typeof value === "string") strings.push(value);
        else if (value && typeof value === "object") Object.values(value).forEach(walk);
    };
    walk(resolved);
    assert.ok(strings.every((v) => !v.includes("{")), "an alias is left");
    assert.equal(resolved.version, spec.version);
    assert.equal(resolved.focus.ringWidth, set.valueOf("focus.ring"));
    assert.equal(resolved.pointer.minHitTarget, set.valueOf("size.hit-target"));
    assert.equal(resolved.motion.reducedEnterExitDuration, set.valueOf("duration.standard"));
    assert.equal((spec.focus as { ringWidth: string }).ringWidth, "{focus.ring}");
    assert.ok(json.endsWith("}\n") && !json.includes("\r"));
    assert.equal(interactionJson(spec, set), json);
});

test("the docs page lists every component, role and controller button", () => {
    const base = ["color", "foundation", "typography", "contrast", "styles/polyglass", "styles/pixel"].flatMap((f) => loadTokens(join(tokenDir, `${f}.tokens.json`)));
    const baseSet = new TokenSet(base);
    const roleTokens = Object.fromEntries(SCHEMES.map((s) => [s, loadTokens(join(tokenDir, "themes", `${s}.tokens.json`))])) as Record<Scheme, Token[]>;
    const schemeSets = Object.fromEntries(SCHEMES.map((s) => [s, new TokenSet(base, roleTokens[s])])) as Record<Scheme, TokenSet>;
    const themes = buildThemes(baseSet, schemeSets, roleTokens);
    const html = docsPage(themes, baseSet, runChecks(themes, baseSet), "1.0.0", spec);
    const tableOf = (id: string) => new RegExp(`<table id="${id}">(.*?)</table>`, "s").exec(html)?.[1] ?? "";
    const firstCells = (id: string) => [...tableOf(id).matchAll(/<tr><td><code>([^<]+)<\/code><\/td>/g)].map((m) => m[1]);
    assert.ok(html.includes('<a href="#interaction">'));
    assert.deepEqual(firstCells("component-table"), Object.keys(spec.components));
    assert.deepEqual(firstCells("a11y-role-table"), Object.keys(spec.roles));
    assert.deepEqual(firstCells("button-table"), Object.keys(spec.controller.buttons));
    for (const setting of ["focus.ringWidth", "motion.reducedSources", "contrast.textMin", "tooltip.showDelay", "announce.repeatSuppress", "controller.repeatDelay"]) {
        assert.ok(firstCells("setting-table").includes(setting), `no ${setting} setting`);
    }
    assert.ok(!/\{[a-z-]+\.[a-z.-]+\}/.test(tableOf("setting-table")), "an alias is shown unresolved");
});
