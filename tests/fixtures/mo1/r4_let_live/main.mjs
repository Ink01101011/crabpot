import { run } from './a.mjs';
import { log } from './log.mjs';
export function probe() { return log.join(";") + "|" + run(); }
