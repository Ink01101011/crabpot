import { log, attempt } from './log.mjs';
import D, { f, k } from './b.mjs';
log.push(attempt(() => typeof D), attempt(() => f()), attempt(() => k));
export const a = 1;
