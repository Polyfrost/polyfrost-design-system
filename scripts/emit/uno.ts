import { frameworkMap, SCHEME_VARIANTS, schemeScope } from "./tailwind.ts";
import type { ColorEntry } from "./tailwind.ts";
import type { Theme } from "../lib/themes.ts";
import type { TokenSet } from "../lib/tokens.ts";

const record = (entries: [string, string][]) => Object.fromEntries(entries);
const colorKeys = { background: "backgroundColor", text: "textColor", border: "borderColor", ring: "borderColor", shadow: "shadowColor" } as const;

function colors(entries: ColorEntry[], key: string): Record<string, string> {
    return record(entries.filter((c) => colorKeys[c.group] === key).map((c) => [c.name, c.value]));
}

export function unoPreset(themes: Theme[], set: TokenSet): Record<string, string> {
    const map = frameworkMap(themes, set);
    const theme = {
        backgroundColor: colors(map.colors, "backgroundColor"),
        textColor: colors(map.colors, "textColor"),
        borderColor: colors(map.colors, "borderColor"),
        shadowColor: colors(map.colors, "shadowColor"),
        borderRadius: record(map.radius),
        boxShadow: record(map.shadows),
        fontFamily: record(map.fonts),
        fontWeight: record(map.fontWeights),
        fontSize: Object.fromEntries(
            map.texts.map((t) => [t.name, [t.size, { "line-height": t.lineHeight, "font-weight": t.weight }]]),
        ),
        easing: record(map.easings),
        duration: record(map.durations),
        spacing: record(map.spacing),
        zIndex: record(map.layers),
    };

    const schemes = Object.fromEntries(
        Object.entries(SCHEME_VARIANTS).map(([name, branches]) => [
            name,
            branches.map(({ media, root }) => ({ ...(media ? { parent: `@media ${media}` } : {}), selector: schemeScope(root) })),
        ]),
    );

    const js = `const theme = ${JSON.stringify(theme, null, 4)};

const schemes = ${JSON.stringify(schemes, null, 4)};

function schemeVariant(name) {
    const prefix = new RegExp(\`^\${name}[:-]\`);
    return {
        name,
        order: -1,
        match(input) {
            const match = prefix.exec(input);
            if (!match) return undefined;
            const matcher = input.slice(match[0].length);
            return schemes[name].map(({ parent, selector }) => ({
                matcher,
                handle: (context, next) =>
                    next({
                        ...context,
                        selector: \`\${context.selector}\${selector}\`,
                        ...(parent ? { parent: context.parent ? \`\${context.parent} $$ \${parent}\` : parent } : {}),
                    }),
            }));
        },
        autocomplete: \`\${name}:\`,
    };
}

export function presetPolyfrost() {
    return {
        name: "@polyfrost/design-system",
        enforce: "post",
        theme,
        variants: [schemeVariant("light"), schemeVariant("dark")],
    };
}

export default presetPolyfrost;
`;

    const dts = `import type { Preset } from "unocss";

export declare function presetPolyfrost(): Preset;

export default presetPolyfrost;
`;

    return { "preset.js": js, "preset.d.ts": dts };
}
