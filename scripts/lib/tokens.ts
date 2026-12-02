import { readFileSync } from "node:fs";
import { withAlpha } from "./color.ts";

export interface Token {
    path: string[];
    type: string;
    value: unknown;
    description?: string;
    extensions?: Record<string, unknown>;
}

export interface ShadowLayer {
    color: string;
    offsetX: string;
    offsetY: string;
    blur: string;
    spread: string;
}

export interface TypographyValue {
    fontFamily: string[];
    fontSize: string;
    lineHeight: string;
    fontWeight: number;
    letterSpacing: string;
}

const ALIAS = /^\{([^}]+)\}$/;
export const EXTENSION = "org.polyfrost.design";

export function alphaOf(token: Token): number | undefined {
    return (token.extensions?.[EXTENSION] as { alpha?: number } | undefined)?.alpha;
}

export function loadTokens(file: string): Token[] {
    const tokens: Token[] = [];
    const root = JSON.parse(readFileSync(file, "utf8"));

    const walk = (node: Record<string, unknown>, path: string[], inheritedType?: string) => {
        const type = (node.$type as string | undefined) ?? inheritedType;
        if ("$value" in node) {
            if (!type) throw new Error(`Token ${path.join(".")} in ${file} has no $type.`);
            tokens.push({
                path,
                type,
                value: node.$value,
                description: node.$description as string | undefined,
                extensions: node.$extensions as Record<string, unknown> | undefined,
            });
            return;
        }

        for (const [key, child] of Object.entries(node)) {
            if (!key.startsWith("$")) walk(child as Record<string, unknown>, [...path, key], type);
        }
    };

    walk(root, []);
    return tokens;
}

export function aliasTarget(value: unknown): string | undefined {
    return typeof value === "string" ? ALIAS.exec(value)?.[1] : undefined;
}

export class TokenSet {
    readonly tokens: Token[];
    private readonly byPath = new Map<string, Token>();

    constructor(...groups: Token[][]) {
        this.tokens = groups.flat();
        for (const token of this.tokens) {
            const key = token.path.join(".");
            if (this.byPath.has(key)) throw new Error(`Token "${key}" is defined twice.`);
            this.byPath.set(key, token);
        }
    }

    get(path: string): Token {
        const token = this.byPath.get(path);
        if (!token) throw new Error(`Unknown token "${path}".`);
        return token;
    }

    has(path: string): boolean {
        return this.byPath.has(path);
    }

    resolve(value: unknown, seen: string[] = []): unknown {
        const target = aliasTarget(value);
        if (target) {
            if (seen.includes(target)) throw new Error(`Alias cycle: ${[...seen, target].join(" -> ")}`);
            const token = this.get(target);
            const resolved = this.resolve(token.value, [...seen, target]);
            const alpha = alphaOf(token);
            return alpha === undefined ? resolved : withAlpha(resolved as string, alpha);
        }

        if (Array.isArray(value)) return value.map((v) => this.resolve(v, seen));
        if (value && typeof value === "object") {
            return Object.fromEntries(Object.entries(value).map(([k, v]) => [k, this.resolve(v, seen)]));
        }

        return value;
    }

    valueOf(path: string): unknown {
        return this.resolve(`{${path}}`);
    }

    color(path: string): string {
        return this.valueOf(path) as string;
    }

    number(path: string): number {
        return this.valueOf(path) as number;
    }

    dimension(path: string): number {
        return parseFloat(this.valueOf(path) as string);
    }

    duration(path: string): number {
        return parseFloat(this.valueOf(path) as string);
    }

    under(prefix: string): Token[] {
        const head = prefix + ".";
        return this.tokens.filter((t) => t.path.join(".").startsWith(head));
    }
}
