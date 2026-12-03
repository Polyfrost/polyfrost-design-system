import { readFileSync } from "node:fs";
import { aliasTarget } from "./tokens.ts";
import type { TokenSet } from "./tokens.ts";

export interface RoleMapping {
    accesskit: string | null;
    compose: string | null;
    aria: string | null;
    spoken: string | null;
}

export interface OpensWith {
    keys?: string[];
    controller?: string | string[];
    pointer?: string;
}

export interface ComponentSpec {
    role: string | null;
    states?: string[];
    keys?: Record<string, string>;
    controller?: Record<string, string>;
    opensWith?: OpensWith;
    [key: string]: unknown;
}

export interface InteractionSpec {
    version: number;
    roles: Record<string, RoleMapping>;
    components: Record<string, ComponentSpec>;
    controller: { buttons: Record<string, string>; [key: string]: unknown };
    [group: string]: unknown;
}

export const STATES = ["disabled", "checked", "mixed", "selected", "expanded", "value", "invalid", "read-only"];
export const CONTROLLER_KEYS = [
    "South",
    "East",
    "West",
    "North",
    "LeftBumper",
    "RightBumper",
    "LeftTrigger",
    "RightTrigger",
    "Start",
    "Back",
    "LeftStick",
    "RightStick",
    "Dpad",
    "DpadUp",
    "DpadDown",
    "DpadLeft",
    "DpadRight",
];
export const SOURCES = ["app", "os"];

const DURATION_KEY = /(duration|delay|interval|suppress)$/i;
const DURATION = /^\d+ms$/;

const isObject = (value: unknown): value is Record<string, unknown> => !!value && typeof value === "object" && !Array.isArray(value);
const list = (values: string[]) => values.map((v) => `"${v}"`).join(", ");

export function loadSpec(file: string): InteractionSpec {
    return JSON.parse(readFileSync(file, "utf8")) as InteractionSpec;
}

export function validateSpec(spec: InteractionSpec, set: TokenSet): string[] {
    const problems: string[] = [];

    const walk = (value: unknown, path: string[]) => {
        const at = path.join(".");
        const key = path[path.length - 1] ?? "";
        if (typeof value === "string") {
            const target = aliasTarget(value);
            if (target) {
                if (!set.has(target)) {
                    problems.push(`${at}: alias "${value}" does not match a token in foundation.tokens.json.`);
                } else {
                    try {
                        set.resolve(value);
                    } catch (error) {
                        problems.push(`${at}: alias "${value}" does not resolve. ${(error as Error).message}`);
                    }
                }
            } else if (/[{}]/.test(value)) {
                problems.push(`${at}: "${value}" is not a valid alias; write it as "{group.token}".`);
            }
        }
        if (DURATION_KEY.test(key) && !isObject(value)) {
            const target = aliasTarget(value);
            if (target) {
                if (set.has(target) && set.get(target).type !== "duration") problems.push(`${at}: alias "${value}" points at a ${set.get(target).type} token, not a duration.`);
            } else if (typeof value !== "string" || !DURATION.test(value)) {
                problems.push(`${at}: duration ${JSON.stringify(value)} must be whole milliseconds like "150ms" or an alias like "{duration.standard}".`);
            }
        }
        if (key.endsWith("Sources")) {
            if (!Array.isArray(value)) {
                problems.push(`${at}: must be an array of ${list(SOURCES)}.`);
            } else {
                for (const source of value) {
                    if (!SOURCES.includes(source as string)) problems.push(`${at}: source ${JSON.stringify(source)} is not one of ${list(SOURCES)}.`);
                }
            }
        }
        if (Array.isArray(value)) value.forEach((v, i) => walk(v, [...path, String(i)]));
        else if (isObject(value)) for (const [k, v] of Object.entries(value)) walk(v, [...path, k]);
    };

    const button = (name: unknown, at: string) => {
        if (!CONTROLLER_KEYS.includes(name as string)) problems.push(`${at}: controller key ${JSON.stringify(name)} is not one of ${list(CONTROLLER_KEYS)}.`);
    };

    if (!Number.isInteger(spec.version) || spec.version < 1) problems.push(`version: must be a positive whole number, not ${JSON.stringify(spec.version)}.`);
    if (!isObject(spec.roles)) problems.push("roles: must be an object.");
    if (!isObject(spec.components)) problems.push("components: must be an object.");
    if (!isObject(spec.controller) || !isObject(spec.controller.buttons)) problems.push("controller.buttons: must be an object.");

    walk(spec, []);

    const roles = isObject(spec.roles) ? Object.keys(spec.roles) : [];
    for (const [name, component] of Object.entries(isObject(spec.components) ? spec.components : {})) {
        const at = `components.${name}`;
        if (!isObject(component)) {
            problems.push(`${at}: must be an object.`);
            continue;
        }
        if (!("role" in component)) problems.push(`${at}.role: missing; use null for a component with no role.`);
        else if (component.role !== null && !roles.includes(component.role as string)) problems.push(`${at}.role: ${JSON.stringify(component.role)} is not a key of roles.`);

        if (component.states !== undefined) {
            if (!Array.isArray(component.states)) problems.push(`${at}.states: must be an array.`);
            else for (const state of component.states) if (!STATES.includes(state)) problems.push(`${at}.states: ${JSON.stringify(state)} is not one of ${list(STATES)}.`);
        }

        if (component.controller !== undefined) {
            if (!isObject(component.controller)) problems.push(`${at}.controller: must be an object.`);
            else for (const key of Object.keys(component.controller)) button(key, `${at}.controller`);
        }

        const opens = component.opensWith;
        if (isObject(opens) && opens.controller !== undefined) {
            for (const key of Array.isArray(opens.controller) ? opens.controller : [opens.controller]) button(key, `${at}.opensWith.controller`);
        }
    }

    if (isObject(spec.controller) && isObject(spec.controller.buttons)) {
        for (const key of Object.keys(spec.controller.buttons)) button(key, "controller.buttons");
    }

    return problems;
}

export function resolveSpec(spec: InteractionSpec, set: TokenSet): InteractionSpec {
    const problems = validateSpec(spec, set);
    if (problems.length) throw new Error(`The interaction spec is invalid:\n${problems.map((p) => `  ${p}`).join("\n")}`);

    const resolve = (value: unknown): unknown => {
        if (aliasTarget(value)) return set.resolve(value);
        if (Array.isArray(value)) return value.map(resolve);
        if (isObject(value)) return Object.fromEntries(Object.entries(value).map(([k, v]) => [k, resolve(v)]));
        return value;
    };
    return resolve(spec) as InteractionSpec;
}
