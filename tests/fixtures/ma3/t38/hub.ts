// An indirect export of an imported `let`.
import { alphabet } from "./alphabet.ts";

export { alphabet };

export function pick(i: number): string {
  return alphabet[i];
}
