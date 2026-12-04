export interface Element {
    root: boolean;
    classes: Set<string>;
    attrs: Map<string, string>;
    parent?: Element;
}

export interface RootState {
    label: string;
    classes: string[];
    theme?: string;
    media: string[];
}

export interface CssRule {
    selector: string;
    media?: string;
    body: string[];
}

export function rootStates(): RootState[] {
    const states: RootState[] = [];
    for (const classes of [[], ["light"], ["dark"], ["light", "dark"]]) {
        for (const theme of [undefined, "light", "dark", "glass", "pixel", "high-contrast"]) {
            for (const scheme of ["light", "dark"]) {
                const label = `class="${classes.join(" ")}" data-theme=${theme ?? "unset"} system ${scheme}`;
                states.push({ label, classes, theme, media: [`(prefers-color-scheme: ${scheme})`] });
            }
        }
    }
    return states;
}

export function elements(state: RootState): Element[] {
    const attrs = new Map<string, string>();
    if (state.theme !== undefined) attrs.set("data-theme", state.theme);
    const root: Element = { root: true, classes: new Set(state.classes), attrs };
    const child: Element = { root: false, classes: new Set(), attrs: new Map(), parent: root };
    return [root, child];
}

function closing(s: string, open: number): number {
    let depth = 0;
    for (let i = open; i < s.length; i++) {
        if (s[i] === "(") depth++;
        else if (s[i] === ")" && --depth === 0) return i;
    }
    throw new Error(`Unbalanced selector ${s}`);
}

function splitTop(s: string, sep: string): string[] {
    const parts: string[] = [];
    let depth = 0;
    let quoted = false;
    let start = 0;
    for (let i = 0; i < s.length; i++) {
        const c = s[i];
        if (c === '"') quoted = !quoted;
        else if (quoted) continue;
        else if (c === "(" || c === "[") depth++;
        else if (c === ")" || c === "]") depth--;
        else if (c === sep && depth === 0) {
            parts.push(s.slice(start, i));
            start = i + 1;
        }
    }
    parts.push(s.slice(start));
    return parts.map((p) => p.trim()).filter((p) => p.length > 0);
}

interface Compound {
    matches: (el: Element) => boolean;
    specificity: (el: Element) => number;
}

function compound(s: string): Compound {
    const checks: Compound[] = [];
    let i = 0;
    while (i < s.length) {
        const rest = s.slice(i);
        if (rest[0] === "*" || rest[0] === "&") {
            i++;
            continue;
        }
        const cls = /^\.([\w-]+)/.exec(rest);
        if (cls) {
            checks.push({ matches: (el) => el.classes.has(cls[1]), specificity: () => 1 });
            i += cls[0].length;
            continue;
        }
        const attr = /^\[([\w-]+)(?:="([^"]*)")?\]/.exec(rest);
        if (attr) {
            const [, name, value] = attr;
            checks.push({ matches: (el) => el.attrs.has(name) && (value === undefined || el.attrs.get(name) === value), specificity: () => 1 });
            i += attr[0].length;
            continue;
        }
        const root = /^:root(?![\w-])/.exec(rest);
        if (root) {
            checks.push({ matches: (el) => el.root, specificity: () => 1 });
            i += root[0].length;
            continue;
        }
        const fn = /^:(is|not|where)\(/.exec(rest);
        if (fn) {
            const end = closing(s, i + fn[0].length - 1);
            const list = splitTop(s.slice(i + fn[0].length, end), ",").map(complex);
            const any = (el: Element) => list.some((c) => c.matches(el));
            const most = (el: Element) => Math.max(...list.map((c) => c.specificity(el)));
            if (fn[1] === "not") checks.push({ matches: (el) => !any(el), specificity: most });
            else checks.push({ matches: any, specificity: fn[1] === "where" ? () => 0 : most });
            i = end + 1;
            continue;
        }
        throw new Error(`Unsupported selector "${rest}"`);
    }
    return {
        matches: (el) => checks.every((c) => c.matches(el)),
        specificity: (el) => checks.reduce((sum, c) => sum + c.specificity(el), 0),
    };
}

function complex(s: string): Compound {
    const parts = splitTop(s, " ").map(compound);
    const matchFrom = (index: number, el: Element | undefined): boolean => {
        if (index < 0) return true;
        for (let at = el; at; at = at.parent) if (parts[index].matches(at) && matchFrom(index - 1, at.parent)) return true;
        return false;
    };
    const last = parts[parts.length - 1];
    return {
        matches: (el) => last.matches(el) && matchFrom(parts.length - 2, el.parent),
        specificity: (el) => parts.reduce((sum, p) => sum + p.specificity(el), 0),
    };
}

export function selectorMatches(selectorList: string, el: Element): boolean {
    return splitTop(selectorList, ",").some((s) => complex(s).matches(el));
}

function specificity(selectorList: string, el: Element): number {
    const matching = splitTop(selectorList, ",").map(complex).filter((c) => c.matches(el));
    return Math.max(...matching.map((c) => c.specificity(el)));
}

export function mediaMatches(media: string | undefined, state: RootState): boolean {
    if (media === undefined) return true;
    const negated = /^not all and (\(.+\))$/.exec(media);
    if (negated) return !state.media.includes(negated[1]);
    return state.media.includes(media);
}

export function cssRules(css: string): CssRule[] {
    const rules: CssRule[] = [];
    let media: string | undefined;
    let open: CssRule | undefined;
    for (const raw of css.split("\n")) {
        const line = raw.trim();
        if (!line) continue;
        const at = /^@media (.+) \{$/.exec(line);
        if (at) {
            media = at[1];
            continue;
        }
        if (line.endsWith(" {")) {
            open = { selector: line.slice(0, -2), media, body: [] };
            rules.push(open);
            continue;
        }
        if (line === "}") {
            if (open) open = undefined;
            else media = undefined;
            continue;
        }
        if (!open) throw new Error(`Unexpected line "${line}"`);
        open.body.push(line);
    }
    return rules;
}

export function customVariant(css: string, name: string): CssRule[] {
    const start = css.indexOf(`@custom-variant ${name} {\n`);
    if (start < 0) throw new Error(`No @custom-variant ${name} block`);
    const end = css.indexOf("\n}\n", start);
    return cssRules(css.slice(css.indexOf("\n", start) + 1, end));
}

export function variantMatches(rules: CssRule[], state: RootState, el: Element): boolean {
    return rules.some((r) => mediaMatches(r.media, state) && selectorMatches(r.selector, el));
}

export function cascadedValue(rules: CssRule[], property: string, state: RootState, el: Element): string | undefined {
    let best: { spec: number; value: string } | undefined;
    for (const rule of rules) {
        const decl = rule.body.find((l) => l.startsWith(`${property}:`));
        if (!decl || !mediaMatches(rule.media, state) || !selectorMatches(rule.selector, el)) continue;
        const spec = specificity(rule.selector, el);
        if (!best || spec >= best.spec) best = { spec, value: decl.slice(property.length + 1, -1).trim() };
    }
    return best?.value;
}
