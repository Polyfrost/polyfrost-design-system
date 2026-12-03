import { cpSync, existsSync, mkdirSync, readdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { docsPage } from "./emit/docs.ts";
import { interactionJson } from "./emit/spec.ts";
import { schemaProblem, themeCases, themeSchemaJson } from "./emit/theme.ts";
import { kotlinSources } from "./emit/kotlin.ts";
import { launcherThemes, rustSources } from "./emit/rust.ts";
import { tailwindCss } from "./emit/tailwind.ts";
import { unoPreset } from "./emit/uno.ts";
import { dtcgTheme, resolvedJson, tokensCss, typographyCss } from "./emit/web.ts";
import { runChecks } from "./lib/checks.ts";
import { loadSpec, validateSpec } from "./lib/spec.ts";
import { createThemeContext, loadRules, validateRules } from "./lib/theme.ts";
import { buildThemes, SCHEMES } from "./lib/themes.ts";
import { loadTokens, TokenSet } from "./lib/tokens.ts";
import type { Scheme } from "./lib/themes.ts";
import type { Token } from "./lib/tokens.ts";

const root = join(dirname(fileURLToPath(import.meta.url)), "..");
const tokenDir = join(root, "tokens");
const dist = join(root, "dist");
const kotlinDir = join(root, "jvm", "design-tokens", "src", "generated", "kotlin", "org", "polyfrost", "design", "tokens");
const rustDir = join(root, "rust", "src", "generated");
const version = JSON.parse(readFileSync(join(root, "package.json"), "utf8")).version as string;

const args = new Set(process.argv.slice(2));
const checkOnly = args.has("--check");
const kotlinOnly = args.has("--kotlin");
const verbose = args.has("--verbose");

const baseFiles = ["color", "foundation", "typography", "contrast", "styles/polyglass", "styles/pixel"];
const base = baseFiles.flatMap((f) => loadTokens(join(tokenDir, `${f}.tokens.json`)));
const baseSet = new TokenSet(base);

const roleTokens = Object.fromEntries(SCHEMES.map((s) => [s, loadTokens(join(tokenDir, "themes", `${s}.tokens.json`))])) as Record<Scheme, Token[]>;
const keysOf = (tokens: Token[]) => tokens.map((t) => t.path.join(".")).sort().join();
if (keysOf(roleTokens.dark) !== keysOf(roleTokens.light)) throw new Error("The dark and light themes must define the same roles.");
const schemeSets = Object.fromEntries(SCHEMES.map((s) => [s, new TokenSet(base, roleTokens[s])])) as Record<Scheme, TokenSet>;

const themes = buildThemes(baseSet, schemeSets, roleTokens);

const foundationSet = new TokenSet(loadTokens(join(tokenDir, "foundation.tokens.json")));
const spec = loadSpec(join(root, "spec", "interaction.json"));
const specProblems = validateSpec(spec, foundationSet);

const rulesPath = join(root, "spec", "theme-rules.json");
const schemaPath = join(root, "spec", "theme.schema.json");
const themeContext = createThemeContext(themes, baseSet, loadRules(rulesPath));
const ruleProblems = validateRules(themeContext.rules, themeContext.tokens, themes.map((t) => t.id));
const schemaText = themeSchemaJson(themeContext);
const staleSchema = checkOnly ? schemaProblem(existsSync(schemaPath) ? readFileSync(schemaPath, "utf8") : undefined, schemaText) : undefined;

const checks = runChecks(themes, baseSet);
const failures = checks.filter((c) => c.ratio + 1e-9 < c.minimum);
const gated = failures.filter((c) => c.gated);
const reported = failures.filter((c) => !c.gated);
const line = (c: (typeof checks)[number]) => `  ${c.theme.padEnd(16)} ${c.fg} on ${c.bg}: ${c.ratio.toFixed(2)} (needs ${c.minimum})`;

console.log(`${themes.length} themes, ${checks.length} contrast checks, ${gated.length} failed, ${reported.length} reported.`);
if (reported.length) console.log(`Reported for translucent themes, measured over black and white backdrops with the glass opacity floor applied:\n${reported.map(line).join("\n")}`);
if (verbose) console.log(checks.map(line).join("\n"));
if (specProblems.length) {
    console.error(`spec/interaction.json is invalid:\n${specProblems.map((p) => `  ${p}`).join("\n")}`);
    process.exitCode = 1;
}
if (ruleProblems.length) {
    console.error(`spec/theme-rules.json is invalid:\n${ruleProblems.map((p) => `  ${p}`).join("\n")}`);
    process.exitCode = 1;
}
if (staleSchema) {
    console.error(staleSchema);
    process.exitCode = 1;
}
if (gated.length) {
    console.error(`Contrast checks failed:\n${gated.map(line).join("\n")}`);
    process.exitCode = 1;
} else if (!checkOnly && !specProblems.length && !ruleProblems.length) {
    emit();
}

function emit() {
    const write = (path: string, content: string) => {
        mkdirSync(dirname(path), { recursive: true });
        writeFileSync(path, content);
    };

    write(schemaPath, schemaText);

    rmSync(kotlinDir, { recursive: true, force: true });
    for (const [name, content] of Object.entries(kotlinSources(baseSet, themes))) write(join(kotlinDir, name), content);
    if (kotlinOnly) return;

    rmSync(dist, { recursive: true, force: true });
    write(join(dist, "json", "tokens.json"), resolvedJson(themes, baseSet, version));
    write(join(dist, "css", "tokens.css"), tokensCss(themes, baseSet));
    write(join(dist, "css", "typography.css"), typographyCss(baseSet));
    write(join(dist, "tailwind", "theme.css"), tailwindCss(themes, baseSet));
    for (const [name, content] of Object.entries(unoPreset(themes, baseSet))) write(join(dist, "uno", name), content);
    write(join(dist, "docs", "index.html"), docsPage(themes, baseSet, checks, version, spec, themeContext.rules));
    write(join(dist, "spec", "interaction.json"), interactionJson(spec, foundationSet));
    write(join(dist, "spec", "theme.schema.json"), schemaText);
    write(join(dist, "spec", "theme-rules.json"), readFileSync(rulesPath, "utf8"));
    write(join(dist, "spec", "theme-cases.json"), themeCases(themeContext));
    cpSync(tokenDir, join(dist, "dtcg"), { recursive: true });
    for (const theme of themes) write(join(dist, "dtcg", "resolved", `${theme.id}.tokens.json`), dtcgTheme(theme));

    rmSync(rustDir, { recursive: true, force: true });
    for (const [name, content] of Object.entries(rustSources(baseSet, themes))) write(join(rustDir, name), content);
    for (const [name, content] of Object.entries(launcherThemes(themes))) write(join(dist, "launcher", name), content);

    console.log(`Wrote ${readdirSync(dist).join(", ")}, the Kotlin sources and the Rust sources.`);
}
