import * as a from './m.mjs';
import * as b from './m.mjs';
export function probe() { const o = a; return String(o === b) + Object.keys(b).length; }
