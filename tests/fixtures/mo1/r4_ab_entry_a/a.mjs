import { log, attempt } from './log.mjs';
import { B, bf } from './b.mjs';
log.push("a:start");
export function af() { return "af"; }
export class A {}
function readB() { return typeof B; }
export const fromB = attempt(readB);
log.push("a:bf=" + bf());
