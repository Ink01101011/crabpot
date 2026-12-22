import { af } from './a.mjs';
import { log } from './log.mjs';
import { fromA } from './b.mjs';
import { fromB } from './a.mjs';
export function probe() { return log.join(",") + "|" + fromA + "|" + fromB + "|" + af(); }
