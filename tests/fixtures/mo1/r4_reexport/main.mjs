import { X, YY } from './barrel.mjs';
import { log } from './log.mjs';
export function probe() { return log.join(";") + "|" + X + YY; }
