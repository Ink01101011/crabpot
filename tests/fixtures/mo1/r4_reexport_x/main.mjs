import { X } from './x.mjs';
import { YY } from './barrel.mjs';
import { log } from './log.mjs';
export function probe() { return log.join(";") + "|" + X + YY; }
