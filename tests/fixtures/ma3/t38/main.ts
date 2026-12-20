// J105-MA3: an exported `let` that its module never assigns is imported as a `const` is: directly,
// through an indirect export, renamed, and as a namespace member.
import { alphabet, pick } from "./hub.ts";
import { shown } from "./alphabet.ts";
import * as letters from "./alphabet.ts";

export function probe(): string {
  return JSON.stringify([alphabet.length, pick(10), shown, letters.alphabet.slice(0, 3)]);
}
