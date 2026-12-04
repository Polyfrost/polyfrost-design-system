import type { Check } from "../lib/checks.ts";
import { flatten, ratio } from "../lib/color.ts";
import { resolveSpec } from "../lib/spec.ts";
import type { InteractionSpec } from "../lib/spec.ts";
import type { ColorExpr, ThemeRules, ThemeStyle } from "../lib/theme.ts";
import type { Theme } from "../lib/themes.ts";
import { aliasTarget } from "../lib/tokens.ts";
import type { Token, TokenSet, TypographyValue } from "../lib/tokens.ts";
import { tokensCss } from "./web.ts";

const STYLE_NAMES = { flat: "Polyfrosted", glass: "PolyGlass", pixel: "Pixel" };

const esc = (text: string) => text.replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/>/g, "&gt;").replace(/"/g, "&quot;");
const code = (text: string) => `<code>${esc(text)}</code>`;
const cssVar = (path: string) => "--pf-" + path.replace(/\./g, "-");
const pathOf = (token: Token) => token.path.join(".");
const capital = (text: string) => text[0].toUpperCase() + text.slice(1);

function label(theme: Theme): string {
    return `${capital(theme.scheme)} ${STYLE_NAMES[theme.style]}${theme.contrast === "high" ? ", high contrast" : ""}`;
}

function display(set: TokenSet, token: Token): string {
    const value = set.valueOf(pathOf(token));
    if (token.type === "cubicBezier") return `cubic-bezier(${(value as number[]).join(", ")})`;
    if (Array.isArray(value)) return value.join(", ");
    return String(value);
}

function section(id: string, title: string, intro: string, body: string): string {
    const lead = intro ? `\n<p class="lead">${intro}</p>` : "";
    return `<section id="${id}" aria-labelledby="${id}-title">\n<h2 id="${id}-title">${title}</h2>${lead}\n${body}\n</section>`;
}

function table(id: string, label: string, head: string[], body: string): string {
    return [
        `<div class="scroll" tabindex="0" role="region" aria-label="${esc(label)}">`,
        `<table id="${id}">`,
        `<thead><tr>${head.map((h) => `<th scope="col">${h}</th>`).join("")}</tr></thead>`,
        body,
        "</table>",
        "</div>",
    ].join("\n");
}

function rows(cells: string[][]): string {
    return `<tbody>\n${cells.map((r) => `<tr>${r.map((c) => `<td>${c}</td>`).join("")}</tr>`).join("\n")}\n</tbody>`;
}

const swatch = (background: string) => `<span class="swatch" style="background:${esc(background)}"></span>`;

function tile(name: string, hex: string, extra = ""): string {
    return `<div class="tile">${swatch(hex)}<div>${extra}${code(name)}<br>${code(hex)}</div></div>`;
}

function picker(themes: Theme[]): string {
    const options = themes.map((t) => {
        const style = t.style === "flat" ? "" : t.style;
        const selected = t.id === "dark" ? " selected" : "";
        return `<option value="${t.id}" data-scheme="${t.scheme}" data-style="${style}" data-contrast="${t.contrast}"${selected}>${esc(label(t))}</option>`;
    });
    return `<label class="field"><span>Theme</span><select id="theme" autocomplete="off">\n${options.join("\n")}\n</select></label>`;
}

function rolesSection(themes: Theme[], set: TokenSet): string {
    const bodies = themes.map((theme) => {
        const world = set.color(theme.scheme === "dark" ? "color.black" : "color.white");
        const page = flatten(theme.colors["bg.page"], world);
        const lines = Object.entries(theme.colors).map(([role, hex]) => {
            const name = cssVar(role);
            const cells = [swatch(`var(${name})`), esc(role), code(name), code(hex), ratio(hex, page).toFixed(2)];
            return `<tr>${cells.map((c) => `<td>${c}</td>`).join("")}</tr>`;
        });
        const hidden = theme.id === "dark" ? "" : " hidden";
        return `<tbody data-for="${theme.id}"${hidden}>\n${lines.join("\n")}\n</tbody>`;
    });
    return section(
        "roles",
        "Color roles",
        "Roles for the theme picked above. On page is the contrast ratio against <code>bg.page</code>. See-through PolyGlass pages are measured over black in dark and white in light, as this page draws them.",
        table("role-table", "Color roles", ["Swatch", "Role", "Variable", "Value", "On page"], bodies.join("\n")),
    );
}

function primitivesSection(set: TokenSet): string {
    const colors = set.under("color");
    const group = (title: string, tokens: Token[], extra: (t: Token) => string = () => "") =>
        `<h3>${title}</h3>\n<div class="grid">\n${tokens.map((t) => tile(pathOf(t), set.color(pathOf(t)), extra(t))).join("\n")}\n</div>`;
    const base = colors.filter((t) => !["dark", "light", "status", "mc"].includes(t.path[1]));
    return section(
        "primitives",
        "Primitives",
        "Raw palette values. Themes point at these. They do not change with the theme.",
        [
            group("Base", base),
            group("Dark ladder", colors.filter((t) => t.path[1] === "dark")),
            group("Light ladder", colors.filter((t) => t.path[1] === "light")),
            group("Status", colors.filter((t) => t.path[1] === "status")),
            group("Minecraft", colors.filter((t) => t.path[1] === "mc"), (t) => `<span class="mc">§${esc(t.path[2])}</span> `),
        ].join("\n"),
    );
}

function typeSection(set: TokenSet): string {
    const families = set.under("font.family").map((t) => [code(pathOf(t)), code(cssVar(pathOf(t))), esc(display(set, t))]);
    const weights = set.under("font.weight").map((t) => [code(pathOf(t)), code(cssVar(pathOf(t))), esc(display(set, t))]);
    const scale = set.under("type").map((t) => {
        const v = set.valueOf(pathOf(t)) as TypographyValue;
        const name = cssVar(pathOf(t));
        const style = `font-size:var(${name}-size);line-height:var(${name}-line-height);font-weight:var(${name}-weight)`;
        return [
            `<div class="type-row">`,
            `<p class="meta">${code(pathOf(t))} ${esc(v.fontSize)} / ${esc(v.lineHeight)}, weight ${v.fontWeight}</p>`,
            `<p class="sample" style="${style}">Polyfrost design system</p>`,
            `</div>`,
        ].join("");
    });
    return section(
        "type",
        "Type",
        "This page doesn't embed Poppins or JetBrains Mono, so it uses them only if they're installed, and system fonts otherwise. Pixel style swaps the family and keeps the sizes.",
        [
            table("font-table", "Font families and weights", ["Token", "Variable", "Value"], rows([...families, ...weights])),
            `<h3>Scale</h3>`,
            scale.join("\n"),
        ].join("\n"),
    );
}

function radiusSection(set: TokenSet): string {
    const items = set.under("radius").map(
        (t) => `<div class="tile column"><span class="radius" style="border-radius:var(${cssVar(pathOf(t))})"></span>${code(pathOf(t))}${code(display(set, t))}</div>`,
    );
    return section("radii", "Radii", "Pixel style multiplies every radius by 0.", `<div class="grid">\n${items.join("\n")}\n</div>`);
}

function spacingSection(set: TokenSet): string {
    const space = set.under("space").map((t) => [code(pathOf(t)), code(display(set, t)), `<span class="bar" style="width:var(${cssVar(pathOf(t))})"></span>`]);
    const layout = set.under("layout").map((t) => {
        const raw = String(t.value).replace(/^\{|\}$/g, "");
        return [code(pathOf(t)), code(raw), code(display(set, t))];
    });
    return section(
        "spacing",
        "Spacing",
        "",
        [
            table("space-table", "Space scale", ["Token", "Value", "Size"], rows(space)),
            `<h3>Layout</h3>`,
            table("layout-table", "Layout spacing", ["Token", "Points at", "Value"], rows(layout)),
        ].join("\n"),
    );
}

function sizeSection(set: TokenSet): string {
    const sizes = ["sm", "md", "lg", "xl"].map((s) => {
        const p = `size.control.${s}`;
        const style = `height:var(${cssVar(p + ".height")});padding-inline:var(${cssVar(p + ".padding-x")})`;
        const icon = `<span class="icon" style="width:var(${cssVar(p + ".icon")});height:var(${cssVar(p + ".icon")})"></span>`;
        const facts = `height ${esc(display(set, set.get(p + ".height")))}, padding ${esc(display(set, set.get(p + ".padding-x")))}, icon ${esc(display(set, set.get(p + ".icon")))}`;
        return `<div class="size-row"><span class="fake-button" style="${style}">${icon}Button</span><p class="meta">${code(p)} ${facts}</p></div>`;
    });
    const hit = set.get("size.hit-target");
    return section(
        "sizes",
        "Control sizes",
        `Every control gets a hit area of at least ${esc(display(set, hit))} (${code(pathOf(hit))}), even when it looks smaller.`,
        sizes.join("\n"),
    );
}

function bordersSection(set: TokenSet): string {
    const list = [...set.under("border-width"), ...set.under("focus"), ...set.under("opacity")];
    return section(
        "borders",
        "Borders and focus",
        "The focus ring shows for keyboard focus only. It has a page-colored gap, then the ring in <code>accent.ring</code>. Press Tab to see it on this page.",
        table("border-table", "Borders, focus and opacity", ["Token", "Variable", "Value"], rows(list.map((t) => [code(pathOf(t)), code(cssVar(pathOf(t))), code(display(set, t))]))),
    );
}

function elevationSection(themes: Theme[], set: TokenSet): string {
    const levels = Object.keys(themes[0].shadows);
    const boxes = levels.map((l) => `<div class="shadow-box" style="box-shadow:var(--pf-shadow-${l})">${code("shadow." + l)}</div>`);
    const describe = (theme: Theme) =>
        levels.map((l) => [code(theme.scheme), code("shadow." + l), code(theme.shadows[l].map((s) => `${s.offsetX} ${s.offsetY} ${s.blur} ${s.spread} ${s.color}`).join(", "))]);
    const schemes = themes.filter((t) => t.style === "flat" && t.contrast === "normal");
    const layers = set.under("layer").map((t) => [code(pathOf(t)), code(display(set, t)), code(String((set.valueOf(pathOf(t)) as number) * 100))]);
    return section(
        "elevation",
        "Shadows and layers",
        "Cards at rest have no shadow. Pixel style turns shadows off.",
        [
            `<div class="grid shadows">\n${boxes.join("\n")}\n</div>`,
            table("shadow-table", "Shadow layers", ["Scheme", "Token", "Layers"], rows(schemes.flatMap(describe))),
            `<h3>Layers</h3>`,
            table("layer-table", "Layer order", ["Token", "Order", "CSS z-index"], rows(layers)),
        ].join("\n"),
    );
}

function motionSection(set: TokenSet): string {
    const track = (duration: string, easing: string) =>
        `<span class="track" aria-hidden="true"><span class="dot" style="--docs-duration:var(${cssVar(duration)});--docs-easing:var(${cssVar(easing)})"></span></span>`;
    const durations = set
        .under("duration")
        .filter((t) => t.type === "duration")
        .map((t) => `<div class="motion-row"><span>${code(pathOf(t))} ${esc(display(set, t))}</span>${track(pathOf(t), "easing.standard")}</div>`);
    const easings = set
        .under("easing")
        .map((t) => `<div class="motion-row"><span>${code(pathOf(t))} ${esc(display(set, t))}</span>${track("duration.page", pathOf(t))}</div>`);
    const other = [...set.under("duration").filter((t) => t.type !== "duration"), ...set.under("spring"), ...set.under("motion")];
    return section(
        "motion",
        "Motion",
        "Durations run with <code>easing.standard</code>. Easings run over <code>duration.page</code>. With reduced motion on, nothing moves and the dots fade instead.",
        [
            `<p><button type="button" id="play">Play</button></p>`,
            `<div id="motion">`,
            `<h3>Durations</h3>`,
            durations.join("\n"),
            `<h3>Easings</h3>`,
            easings.join("\n"),
            `</div>`,
            `<h3>Other values</h3>`,
            table("motion-table", "Other motion values", ["Token", "Value"], rows(other.map((t) => [code(pathOf(t)), code(display(set, t))]))),
        ].join("\n"),
    );
}

function glassSection(set: TokenSet): string {
    const g = (scheme: string, key: string) => set.color(`glass.${scheme}.${key}`);
    const backdrop = `linear-gradient(135deg, ${set.color("color.accent.default")}, ${set.color("color.mc.6")} 55%, ${set.color("color.mc.2")})`;
    const panel = (scheme: string) =>
        [
            `<div class="glass-window" style="background:${g(scheme, "page")};color:${g(scheme, "text")};border-color:${g(scheme, "border")}">`,
            `<div class="glass-side" style="background:${g(scheme, "sidebar")}">${capital(scheme)}</div>`,
            `<div class="glass-main">`,
            `<div class="glass-card" style="background:${g(scheme, "card")};border-color:${g(scheme, "border")}">`,
            `<p>Card text</p>`,
            `<p style="color:${g(scheme, "text-secondary")}">Secondary text</p>`,
            `<p><span class="glass-link" style="color:${g(scheme, "link")}">Link</span></p>`,
            `<span class="glass-chip" style="background:${g(scheme, "component")};border-color:${g(scheme, "border-control")}">Control</span>`,
            `</div>`,
            `<div class="glass-popup" style="background:${g(scheme, "popup")};border-color:${g(scheme, "border")}">Popup</div>`,
            `</div>`,
            `</div>`,
        ].join("");
    const values = set.under("glass").map((t) => {
        const value = display(set, t);
        return [t.type === "color" ? swatch(value) : "", code(pathOf(t)), code(value)];
    });
    return section(
        "polyglass",
        "PolyGlass",
        "PolyGlass values are shown exactly as the token files set them. The sample has no blur or lighting, only the fills, borders and text.",
        [
            `<div class="glass-backdrop" style="background:${backdrop}">`,
            panel("dark"),
            panel("light"),
            `</div>`,
            table("glass-table", "PolyGlass values", ["Swatch", "Token", "Value"], rows(values)),
        ].join("\n"),
    );
}

function pairs(entries: [string, unknown][]): string {
    return entries.map(([k, v]) => (v === true ? code(k) : `${code(k)} ${esc(plain(v))}`)).join("<br>");
}

const plain = (value: unknown) => (Array.isArray(value) ? value.join(", ") : String(value));
const isObject = (value: unknown): value is Record<string, unknown> => !!value && typeof value === "object" && !Array.isArray(value);

function settingRows(raw: unknown, value: unknown, path: string[]): string[][] {
    if (path.join(".") === "controller.buttons") return [];
    if (isObject(raw) && isObject(value)) return Object.keys(raw).flatMap((k) => settingRows(raw[k], value[k], [...path, k]));
    const target = aliasTarget(raw);
    return [[code(path.join(".")), code(plain(value)), target ? code(target) : ""]];
}

function interactionSection(spec: InteractionSpec, set: TokenSet): string {
    const resolved = resolveSpec(spec, set);
    const listed = ["role", "states", "keys", "controller", "opensWith"];
    const components = Object.entries(resolved.components).map(([name, c]) => {
        const opens = c.opensWith ?? {};
        const keys: [string, unknown][] = [...Object.entries(c.keys ?? {}), ...(opens.keys ?? []).map((k): [string, unknown] => [k, "open"])];
        const buttons: [string, unknown][] = [...Object.entries(c.controller ?? {}), ...[opens.controller ?? []].flat().map((b): [string, unknown] => [b, "open"])];
        const other: [string, unknown][] = [...Object.entries(c).filter(([k]) => !listed.includes(k)), ...(opens.pointer ? [["opensWith.pointer", opens.pointer] as [string, unknown]] : [])];
        return [code(name), c.role === null ? "None" : code(c.role), (c.states ?? []).map(code).join(" "), pairs(keys), pairs(buttons), pairs(other)];
    });
    const roles = Object.entries(resolved.roles).map(([name, r]) => [code(name), ...[r.aria, r.accesskit, r.compose].map((v) => (v === null ? "None" : code(v))), esc(r.spoken ?? "")]);
    const groups = Object.keys(spec).filter((k) => !["version", "roles", "components"].includes(k));
    const settings = groups.flatMap((g) => settingRows(spec[g], resolved[g], [g]));
    const buttons = Object.entries(resolved.controller.buttons).map(([b, action]) => [code(b), esc(action)]);
    return section(
        "interaction",
        "Interaction",
        `How each component works with a keyboard, a controller and a screen reader. The tables come from version ${esc(String(spec.version))} of the interaction spec, which also ships as <code>interaction.json</code> with every token filled in.`,
        [
            table("component-table", "Components", ["Component", "Role", "States", "Keys", "Controller", "Other"], rows(components)),
            `<h3>Roles</h3>`,
            table("a11y-role-table", "Accessibility roles", ["Role", "ARIA", "AccessKit", "Compose", "Spoken"], rows(roles)),
            `<h3>Settings</h3>`,
            table("setting-table", "Interaction settings", ["Setting", "Value", "Token"], rows(settings)),
            `<h3>Controller buttons</h3>`,
            table("button-table", "Controller buttons", ["Button", "Action"], rows(buttons)),
        ].join("\n"),
    );
}

function formula(expr: ColorExpr): string {
    if (typeof expr === "string") return code(expr);
    if ("seed" in expr) return code(expr.seed);
    if ("token" in expr) return code(expr.token);
    if ("base" in expr) return `base ${code(expr.base)}`;
    if ("mode" in expr) return `${formula(expr.mode.dark)} (dark) or ${formula(expr.mode.light)} (light)`;
    switch (expr.op) {
        case "mix":
            return `mix(${formula(expr.from)}, ${formula(expr.to)}, ${expr.amount})`;
        case "alpha":
            return typeof expr.amount === "number" ? `${formula(expr.color)} at ${Math.round(expr.amount * 100)}%` : `${formula(expr.color)} at the alpha of ${formula(expr.amount.alphaOf)}`;
        case "blackOrWhite":
            return `black or white, whichever reads better on the worst of ${expr.on.map(formula).join(", ")}`;
        case "readable":
            return `${formula(expr.color)} readable on ${expr.on.map(formula).join(", ")} at ${expr.target}:1, else ${formula(expr.fallback)}`;
        case "flatten":
            return `${formula(expr.color)} over ${formula(expr.over)}`;
        case "fillForLabel":
            return `${formula(expr.fill)}, moved away from the better label until black or white reads at ${expr.target}:1 on it and with ${expr.overlays.map(formula).join(" and ")} over it, else ${formula(expr.fallback)}`;
    }
}

function themesSection(rules?: ThemeRules): string {
    const steps = [
        `Start from the built-in theme for <code>style</code> and <code>mode</code>.`,
        `Apply the seeds through the rules below.`,
        `Apply <code>tokens</code>. They always win over seeds.`,
        `Apply <code>shape</code>, <code>glass</code> and fonts.`,
        `If high contrast is on, apply the high contrast step.`,
        `Check contrast and report problems. A theme that fails is still used.`,
    ];
    const seedRows = (rules?.rules ?? []).flatMap((r) => {
        const cond = r.if;
        const seed = !cond ? "" : "hasSeed" in cond ? code(cond.hasSeed) : "anySeed" in cond ? `${cond.anySeed.map(code).join(" or ")}${cond.noSeed?.length ? `, without ${cond.noSeed.map(code).join(" or ")}` : ""}` : "";
        const only = r.styles ? `. Only in ${r.styles.map(code).join(" and ")}; ${Object.keys(rules?.base ?? {}).filter((s) => !r.styles!.includes(s as ThemeStyle)).map(code).join(" and ")} keeps the base value` : "";
        return Object.entries(r.set).map(([token, expr]) => [seed, code(token), formula(expr) + only]);
    });
    const share = rules?.shareCode;
    return section(
        "themes",
        "Themes",
        "A custom theme changes the colors, corners, glass and fonts of any Polyfrost app. Kotlin, Rust and TypeScript resolve it the same way, and shared test cases check that they agree.",
        [
            `<h3>Theme file</h3>`,
            `<p>A theme is a JSON file, <code>&lt;id&gt;.theme.json</code>, checked by <code>theme.schema.json</code>. It needs <code>format</code>, <code>id</code>, <code>name</code>, <code>style</code> (<code>polyfrost</code>, <code>polyglass</code> or <code>pixel</code>) and <code>mode</code> (<code>dark</code> or <code>light</code>). Everything else is optional: a few <code>seeds</code>, direct <code>tokens</code>, a <code>high-contrast</code> set, <code>shape.radius-scale</code>, <code>glass</code>, font slots and per-app settings under <code>apps</code>. Colors are <code>#RRGGBB</code> or <code>#RRGGBBAA</code>.</p>`,
            `<h3>How a theme is resolved</h3>`,
            `<ol>${steps.map((s) => `<li>${s}</li>`).join("")}</ol>`,
            `<p>Built-in themes are never run through the rules. Seeds, <code>tokens</code>, <code>high-contrast</code> colors, <code>shape</code>, <code>glass</code> and font slots can all change a theme. A theme that sets none of them matches its built-in base.</p>`,
            `<h3>Seeds</h3>`,
            `<p>Mixing happens in OKLCH. "Readable on" changes only OKLCH lightness until the color meets the contrast target, and falls back to the base value if it can't. Seeds left out keep the base values. If <code>background</code> or <code>surface</code> is seeded, the text, link, border and ring colors that came from the base theme still go through the same "readable on" step. The rows that name those seeds show this. In the <code>pixel</code> style the accent never changes the focus ring, which stays a white or black ring. When neither black nor white reads at 4.5:1 on an accent or status fill at rest, hovered and pressed, the fill's lightness moves away from the better label until one does.</p>`,
            seedRows.length ? table("theme-seed-table", "Seed rules", ["Seed", "Token", "Value"], rows(seedRows)) : "",
            `<h3>High contrast</h3>`,
            `<p>With high contrast on, the app derives new colors: backgrounds move lighter or darker if text can't reach 7:1 on them, text is pushed to 7:1, borders and the focus ring to 3:1, and accent and status fills until their labels reach 7:1. A theme's own <code>high-contrast</code> colors then go on top. The focus ring gets thicker and glass turns off. A custom accent is kept only if it reads at 3:1 on the page.</p>`,
            `<h3>Share codes</h3>`,
            `<p>A share code is <code>${esc(share?.prefix ?? "PT1.")}</code> followed by the theme as minified JSON, deflated and written in base64url. It holds font family names but never font files. Codes longer than ${share?.maxLength ?? 4096} characters are refused. OneConfig's older <code>OC1.</code> codes still import as a style, a mode, color seeds, a radius scale and glass.</p>`,
        ]
            .filter(Boolean)
            .join("\n"),
    );
}

function result(c: Check): [string, string] {
    if (c.ratio + 1e-9 >= c.minimum) return ["pass", "Pass"];
    return c.gated ? ["fail", "Fail"] : ["reported", "Reported"];
}

function checksSection(themes: Theme[], checks: Check[]): string {
    const lines = checks.map((c) => {
        const [kind, text] = result(c);
        const cells = [esc(c.theme), code(c.fg), code(c.bg), c.ratio.toFixed(2), String(c.minimum)];
        return `<tr class="check" data-theme="${esc(c.theme)}">${cells.map((x) => `<td>${x}</td>`).join("")}<td class="${kind}">${text}</td></tr>`;
    });
    const failed = checks.filter((c) => result(c)[0] === "fail").length;
    const reported = checks.filter((c) => result(c)[0] === "reported").length;
    const options = [`<option value="">All themes</option>`, ...themes.map((t) => `<option value="${t.id}">${esc(label(t))}</option>`)];
    return section(
        "checks",
        "Contrast checks",
        `${checks.length} checks, ${failed} failed, ${reported} reported. PolyGlass at normal contrast is see-through, so its checks run over black and white backdrops with PolyGlass's minimum opacities applied. They are reported and do not fail the build.`,
        [
            `<div class="controls"><label class="field"><span>Show</span><select id="check-filter" autocomplete="off">\n${options.join("\n")}\n</select></label><p id="check-count" aria-live="polite">${checks.length} checks shown.</p></div>`,
            table("check-table", "Contrast checks", ["Theme", "Foreground", "Background", "Ratio", "Minimum", "Result"], `<tbody>\n${lines.join("\n")}\n</tbody>`),
        ].join("\n"),
    );
}

function pageCss(set: TokenSet): string {
    const black = set.color("color.black");
    const white = set.color("color.white");
    return `:root {
    --docs-world: ${black};
    color-scheme: dark;
}
:root[data-theme="light"] {
    --docs-world: ${white};
    color-scheme: light;
}
*, *::before, *::after {
    box-sizing: border-box;
}
[hidden] {
    display: none !important;
}
html {
    background: linear-gradient(var(--pf-bg-page), var(--pf-bg-page)) var(--docs-world);
}
body {
    margin: 0;
    color: var(--pf-text-primary);
    font-family: var(--pf-font-family-ui);
    font-size: var(--pf-type-body-size);
    line-height: var(--pf-type-body-line-height);
    font-weight: var(--pf-type-body-weight);
}
code {
    font-family: var(--pf-font-family-mono);
    font-size: 0.95em;
    overflow-wrap: anywhere;
}
a {
    color: var(--pf-text-link);
    text-decoration: underline;
}
:focus-visible {
    outline: var(--pf-focus-ring-width) solid var(--pf-accent-ring);
    outline-offset: var(--pf-focus-gap);
    box-shadow: 0 0 0 var(--pf-focus-gap) var(--pf-bg-page);
}
.top {
    position: sticky;
    top: 0;
    z-index: var(--pf-layer-sticky);
    background: linear-gradient(var(--pf-bg-chrome), var(--pf-bg-chrome)), linear-gradient(var(--pf-bg-page), var(--pf-bg-page)), var(--docs-world);
    border-bottom: var(--pf-border-width-hairline) solid var(--pf-border-subtle);
}
.wrap {
    max-width: 1120px;
    margin: 0 auto;
    padding: 0 var(--pf-space-16);
}
.top .wrap {
    display: flex;
    flex-wrap: wrap;
    gap: var(--pf-layout-row) var(--pf-layout-section);
    align-items: center;
    justify-content: space-between;
    padding-block: var(--pf-space-12);
}
h1, h2, h3, p {
    margin: 0;
}
h1 {
    font-size: var(--pf-type-title-sm-size);
    line-height: var(--pf-type-title-sm-line-height);
    font-weight: var(--pf-type-title-sm-weight);
}
h2 {
    font-size: var(--pf-type-title-size);
    line-height: var(--pf-type-title-line-height);
    font-weight: var(--pf-type-title-weight);
    margin-bottom: var(--pf-layout-inline);
}
h3 {
    font-size: var(--pf-type-heading-size);
    line-height: var(--pf-type-heading-line-height);
    font-weight: var(--pf-type-heading-weight);
    margin: var(--pf-layout-section) 0 var(--pf-layout-row);
}
.version, .lead, .meta, th {
    color: var(--pf-text-secondary);
}
.version, .meta {
    font-size: var(--pf-type-small-size);
    line-height: var(--pf-type-small-line-height);
}
.lead {
    max-width: 70ch;
    margin-bottom: var(--pf-layout-pad);
}
nav ul {
    display: flex;
    flex-wrap: wrap;
    gap: var(--pf-space-4) var(--pf-layout-pad);
    list-style: none;
    margin: 0;
    padding: var(--pf-layout-pad) 0 0;
}
main section {
    padding: var(--pf-space-40) 0 0;
}
main {
    padding-bottom: var(--pf-space-64);
}
.field {
    display: inline-flex;
    align-items: center;
    gap: var(--pf-layout-inline);
    max-width: 100%;
}
select, button {
    font-family: inherit;
    font-size: var(--pf-type-control-size);
    line-height: var(--pf-type-control-line-height);
    font-weight: var(--pf-type-control-weight);
    min-height: var(--pf-size-control-md-height);
    border-radius: var(--pf-radius-md);
    padding: 0 var(--pf-size-control-md-padding-x);
    max-width: 100%;
}
select {
    min-width: 0;
    background: var(--pf-bg-control);
    color: var(--pf-text-primary);
    border: var(--pf-border-width-control) solid var(--pf-border-control);
}
button, .fake-button {
    background: var(--pf-accent-solid);
    color: var(--pf-accent-on-solid);
    border: 0;
    cursor: pointer;
}
button:hover {
    background-image: linear-gradient(var(--pf-state-fill-hover), var(--pf-state-fill-hover));
}
button:active {
    background-image: linear-gradient(var(--pf-state-fill-pressed), var(--pf-state-fill-pressed));
}
.controls {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--pf-layout-row) var(--pf-layout-pad);
    margin-bottom: var(--pf-layout-row);
}
.scroll {
    overflow-x: auto;
    max-width: 100%;
}
table {
    border-collapse: collapse;
    width: 100%;
    font-size: var(--pf-type-small-size);
    line-height: var(--pf-type-small-line-height);
}
th, td {
    text-align: left;
    padding: var(--pf-space-6) var(--pf-space-8);
    border-bottom: var(--pf-border-width-hairline) solid var(--pf-border-subtle);
    vertical-align: middle;
}
th {
    font-weight: var(--pf-font-weight-semibold);
}
#check-table td, td code, .motion-row code {
    overflow-wrap: normal;
    white-space: nowrap;
}
.pass {
    color: var(--pf-status-success-text);
}
.fail {
    color: var(--pf-status-danger-text);
    font-weight: var(--pf-font-weight-semibold);
}
.reported {
    color: var(--pf-status-warning-text);
}
.grid {
    display: grid;
    gap: var(--pf-layout-row);
    grid-template-columns: repeat(auto-fill, minmax(min(100%, 170px), 1fr));
}
.tile {
    display: flex;
    align-items: center;
    gap: var(--pf-layout-inline);
    min-width: 0;
    font-size: var(--pf-type-small-size);
    line-height: var(--pf-type-small-line-height);
}
.tile.column {
    flex-direction: column;
    align-items: flex-start;
}
.swatch {
    display: inline-block;
    flex: none;
    width: 32px;
    height: 32px;
    vertical-align: middle;
    border-radius: var(--pf-radius-sm);
    border: var(--pf-border-width-hairline) solid var(--pf-border-subtle);
}
.mc {
    font-weight: var(--pf-font-weight-semibold);
}
.type-row {
    padding: var(--pf-layout-row) 0;
    border-bottom: var(--pf-border-width-hairline) solid var(--pf-border-subtle);
}
.sample {
    overflow-wrap: anywhere;
}
.radius {
    width: 64px;
    height: 64px;
    background: var(--pf-bg-surface);
    border: 2px solid var(--pf-border-control);
}
.bar {
    display: block;
    height: 12px;
    background: var(--pf-accent-solid);
}
.size-row {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--pf-layout-row);
    padding: var(--pf-space-8) 0;
}
.fake-button {
    display: inline-flex;
    align-items: center;
    gap: var(--pf-layout-icon);
    border-radius: var(--pf-radius-md);
    font-size: var(--pf-type-control-size);
    line-height: var(--pf-type-control-line-height);
    font-weight: var(--pf-type-control-weight);
    cursor: default;
}
.icon {
    display: inline-block;
    border: 2px solid currentColor;
    border-radius: var(--pf-radius-xs);
}
.shadows {
    margin-bottom: var(--pf-layout-section);
    padding: var(--pf-space-8);
}
.shadow-box {
    display: flex;
    align-items: center;
    justify-content: center;
    min-height: 88px;
    padding: var(--pf-space-8);
    background: var(--pf-bg-surface);
    border: var(--pf-border-width-hairline) solid var(--pf-border-subtle);
    border-radius: var(--pf-radius-lg);
}
.motion-row {
    display: grid;
    grid-template-columns: minmax(10rem, 1fr) minmax(0, 2fr);
    gap: var(--pf-layout-row);
    align-items: center;
    padding: var(--pf-space-4) 0;
    font-size: var(--pf-type-small-size);
    line-height: var(--pf-type-small-line-height);
}
.track {
    position: relative;
    display: block;
    height: 16px;
    background: var(--pf-bg-well);
    border: var(--pf-border-width-hairline) solid var(--pf-border-subtle);
    border-radius: var(--pf-radius-pill);
}
.dot {
    position: absolute;
    top: -1px;
    left: 0;
    width: 16px;
    height: 16px;
    background: var(--pf-accent-solid);
    border-radius: var(--pf-radius-pill);
    transition: left var(--docs-duration) var(--docs-easing);
}
#motion[data-play] .dot {
    left: calc(100% - 16px);
}
@media (prefers-reduced-motion: reduce) {
    .dot {
        transition: opacity var(--pf-duration-standard) linear;
    }
    #motion[data-play] .dot {
        left: 0;
        opacity: var(--pf-opacity-disabled);
    }
}
.glass-backdrop {
    display: grid;
    gap: var(--pf-layout-pad);
    grid-template-columns: repeat(auto-fit, minmax(min(100%, 300px), 1fr));
    padding: var(--pf-layout-pad);
    margin-bottom: var(--pf-layout-section);
    border-radius: var(--pf-radius-xl);
}
.glass-window {
    display: flex;
    min-width: 0;
    border: 1px solid;
    border-radius: var(--pf-radius-xl);
    overflow: hidden;
}
.glass-side {
    flex: none;
    width: 72px;
    padding: var(--pf-space-12) var(--pf-space-8);
    font-weight: var(--pf-font-weight-semibold);
}
.glass-main {
    flex: 1;
    min-width: 0;
    display: grid;
    gap: var(--pf-layout-row);
    padding: var(--pf-space-12);
}
.glass-card, .glass-popup {
    border: 1px solid;
    border-radius: var(--pf-radius-lg);
    padding: var(--pf-space-12);
}
.glass-card {
    display: grid;
    gap: var(--pf-space-6);
}
.glass-link {
    text-decoration: underline;
}
.glass-chip {
    justify-self: start;
    border: 1px solid;
    border-radius: var(--pf-radius-md);
    padding: var(--pf-space-4) var(--pf-space-12);
}
#component-table td {
    vertical-align: top;
}
`;
}

const SCRIPT = `const root = document.documentElement;
const pick = document.getElementById("theme");
const bodies = document.querySelectorAll("[data-for]");
function apply() {
    const o = pick.selectedOptions[0].dataset;
    root.dataset.theme = o.scheme;
    root.dataset.contrast = o.contrast;
    if (o.style) root.dataset.style = o.style;
    else root.removeAttribute("data-style");
    for (const b of bodies) b.hidden = b.dataset.for !== pick.value;
}
pick.addEventListener("change", apply);
pick.value = (matchMedia("(prefers-color-scheme: light)").matches ? "light" : "dark") + (matchMedia("(prefers-contrast: more)").matches ? "-hc" : "");
apply();
const filter = document.getElementById("check-filter");
const checks = document.querySelectorAll("tr.check");
const count = document.getElementById("check-count");
filter.addEventListener("change", () => {
    let shown = 0;
    for (const row of checks) {
        row.hidden = filter.value !== "" && row.dataset.theme !== filter.value;
        if (!row.hidden) shown++;
    }
    count.textContent = shown + " checks shown.";
});
const motion = document.getElementById("motion");
const play = document.getElementById("play");
play.addEventListener("click", () => {
    play.textContent = motion.toggleAttribute("data-play") ? "Reset" : "Play";
});
`;

export function docsPage(themes: Theme[], set: TokenSet, checks: Check[], version: string, spec: InteractionSpec, rules?: ThemeRules): string {
    const nav = [
        ["roles", "Color roles"],
        ["primitives", "Primitives"],
        ["type", "Type"],
        ["radii", "Radii"],
        ["spacing", "Spacing"],
        ["sizes", "Control sizes"],
        ["borders", "Borders and focus"],
        ["elevation", "Shadows and layers"],
        ["motion", "Motion"],
        ["polyglass", "PolyGlass"],
        ["interaction", "Interaction"],
        ["themes", "Themes"],
        ["checks", "Contrast checks"],
    ];
    return [
        `<!doctype html>`,
        `<html lang="en" data-theme="dark" data-contrast="normal">`,
        `<head>`,
        `<meta charset="utf-8">`,
        `<meta name="viewport" content="width=device-width, initial-scale=1">`,
        `<meta name="color-scheme" content="dark light">`,
        `<title>Polyfrost design system</title>`,
        `<style>\n${tokensCss(themes, set)}</style>`,
        `<style>\n${pageCss(set)}</style>`,
        `</head>`,
        `<body>`,
        `<header class="top">`,
        `<div class="wrap">`,
        `<div><h1>Polyfrost design system</h1><p class="version">Version ${esc(version)}</p></div>`,
        picker(themes),
        `</div>`,
        `</header>`,
        `<main class="wrap">`,
        `<nav aria-label="Sections"><ul>${nav.map(([id, text]) => `<li><a href="#${id}">${text}</a></li>`).join("")}</ul></nav>`,
        rolesSection(themes, set),
        primitivesSection(set),
        typeSection(set),
        radiusSection(set),
        spacingSection(set),
        sizeSection(set),
        bordersSection(set),
        elevationSection(themes, set),
        motionSection(set),
        glassSection(set),
        interactionSection(spec, set),
        themesSection(rules),
        checksSection(themes, checks),
        `</main>`,
        `<script>\n${SCRIPT}</script>`,
        `</body>`,
        `</html>`,
        ``,
    ].join("\n");
}
