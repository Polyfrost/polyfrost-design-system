import { resolveSpec } from "../lib/spec.ts";
import type { InteractionSpec } from "../lib/spec.ts";
import type { TokenSet } from "../lib/tokens.ts";

export function interactionJson(spec: InteractionSpec, set: TokenSet): string {
    return JSON.stringify(resolveSpec(spec, set), null, 4) + "\n";
}
