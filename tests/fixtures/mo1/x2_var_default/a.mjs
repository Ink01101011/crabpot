import { log, attempt } from './log.mjs';
import D, { v, f } from './b.mjs';
log.push(attempt(() => v), attempt(() => D), attempt(() => f()));
export const a = 1;
