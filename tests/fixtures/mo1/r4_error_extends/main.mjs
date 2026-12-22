import { check } from './errs.mjs';
import { log } from './log.mjs';
export function probe() { return log.join(";") + "|" + check(); }
