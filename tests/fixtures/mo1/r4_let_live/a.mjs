import { log, attempt } from './log.mjs';
import { n, inc } from './b.mjs';
log.push(attempt(() => n));
export const a = "a";
export function run() { inc(); inc(); return n; }
