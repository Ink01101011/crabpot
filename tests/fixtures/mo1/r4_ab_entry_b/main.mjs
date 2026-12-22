import { bf } from './b.mjs';
import { log } from './log.mjs';
import { fromA } from './b.mjs';
import { fromB } from './a.mjs';
export function probe() { return log.join(",") + "|" + fromA + "|" + fromB + "|" + bf(); }
