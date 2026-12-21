import { zv, setZ } from './z.mjs';
import { av, setA } from './a.mjs';
import { log } from './log.mjs';
setZ(); setA();
export function probe() { return JSON.stringify([log, zv, av]); }
