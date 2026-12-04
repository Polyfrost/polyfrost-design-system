export type JsonSchema = Record<string, unknown>;

const KNOWN = new Set([
    "$schema",
    "$id",
    "$defs",
    "$ref",
    "title",
    "type",
    "const",
    "enum",
    "not",
    "pattern",
    "minLength",
    "minimum",
    "maximum",
    "exclusiveMinimum",
    "required",
    "properties",
    "additionalProperties",
    "propertyNames",
    "items",
]);

const isObject = (value: unknown): value is Record<string, unknown> => !!value && typeof value === "object" && !Array.isArray(value);
const same = (a: unknown, b: unknown) => JSON.stringify(a) === JSON.stringify(b);

function typeOf(value: unknown): string {
    if (value === null) return "null";
    if (Array.isArray(value)) return "array";
    return typeof value;
}

function hasType(value: unknown, type: string): boolean {
    if (type === "integer") return Number.isInteger(value);
    if (type === "number") return typeof value === "number" && Number.isFinite(value);
    return typeOf(value) === type;
}

export function validateSchema(schema: JsonSchema, value: unknown): string[] {
    const problems: string[] = [];
    const where = (path: string[]) => (path.length ? path.join(".") : "(root)");

    const lookup = (ref: string): JsonSchema => {
        if (!ref.startsWith("#/")) throw new Error(`Only local references are supported, not "${ref}".`);
        let node: unknown = schema;
        for (const part of ref.slice(2).split("/")) node = isObject(node) ? node[part] : undefined;
        if (!isObject(node)) throw new Error(`Reference "${ref}" points at nothing.`);
        return node;
    };

    const check = (node: JsonSchema, v: unknown, path: string[], out: string[]) => {
        for (const key of Object.keys(node)) if (!KNOWN.has(key)) throw new Error(`The schema keyword "${key}" is not supported.`);
        const at = where(path);

        if (typeof node.$ref === "string") check(lookup(node.$ref), v, path, out);
        if (typeof node.type === "string" && !hasType(v, node.type)) {
            out.push(`${at}: must be ${node.type === "integer" || node.type === "object" || node.type === "array" ? "an" : "a"} ${node.type}, not ${typeOf(v)}.`);
            return;
        }
        if ("const" in node && !same(node.const, v)) out.push(`${at}: must be ${JSON.stringify(node.const)}.`);
        if (Array.isArray(node.enum) && !node.enum.some((e) => same(e, v))) out.push(`${at}: ${JSON.stringify(v)} is not one of ${node.enum.map((e) => JSON.stringify(e)).join(", ")}.`);
        if (isObject(node.not)) {
            const inner: string[] = [];
            check(node.not, v, path, inner);
            if (!inner.length) out.push(`${at}: ${JSON.stringify(v)} is not allowed.`);
        }
        if (typeof v === "string") {
            if (typeof node.pattern === "string" && !new RegExp(node.pattern, "u").test(v)) out.push(`${at}: ${JSON.stringify(v)} must match ${node.pattern}.`);
            if (typeof node.minLength === "number" && [...v].length < node.minLength) out.push(`${at}: must have at least ${node.minLength} character${node.minLength === 1 ? "" : "s"}.`);
        }
        if (typeof v === "number") {
            if (typeof node.minimum === "number" && v < node.minimum) out.push(`${at}: ${v} is below the minimum of ${node.minimum}.`);
            if (typeof node.maximum === "number" && v > node.maximum) out.push(`${at}: ${v} is above the maximum of ${node.maximum}.`);
            if (typeof node.exclusiveMinimum === "number" && v <= node.exclusiveMinimum) out.push(`${at}: ${v} must be above ${node.exclusiveMinimum}.`);
        }
        if (Array.isArray(v) && isObject(node.items)) {
            v.forEach((item, i) => check(node.items as JsonSchema, item, [...path, String(i)], out));
        }
        if (isObject(v)) {
            const properties = isObject(node.properties) ? node.properties : {};
            if (Array.isArray(node.required)) {
                for (const key of node.required as string[]) if (!Object.hasOwn(v, key)) out.push(`${where([...path, key])}: is required.`);
            }
            for (const [key, item] of Object.entries(v)) {
                if (isObject(node.propertyNames)) {
                    const inner: string[] = [];
                    check(node.propertyNames, key, path, inner);
                    if (inner.length) {
                        out.push(`${at}: "${key}" is not an allowed name.`);
                        continue;
                    }
                }
                if (Object.hasOwn(properties, key)) check(properties[key] as JsonSchema, item, [...path, key], out);
                else if (node.additionalProperties === false) out.push(`${at}: "${key}" is not allowed.`);
                else if (isObject(node.additionalProperties)) check(node.additionalProperties, item, [...path, key], out);
            }
        }
    };

    check(schema, value, [], problems);
    return problems;
}
