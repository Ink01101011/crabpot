// J105-MA1 (C02): `export default <expression>`, `export default function f`,
// `export default class C`, each imported by a default import.
import answer from './expr.js';
import times from './arrow.js';
import hello, { twice } from './fn.js';
import Box from './klass.ts';
import data from './obj.mjs';

export function probe(): string {
  const box = new Box(21);
  return JSON.stringify([answer, times(3, 4), hello('a'), twice('b'), box.doubled(), data]);
}
