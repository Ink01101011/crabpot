import { useA } from './b.mjs';
import { log } from './log.mjs';
export function probe() { return log.join(";") + "|" + useA(); }
